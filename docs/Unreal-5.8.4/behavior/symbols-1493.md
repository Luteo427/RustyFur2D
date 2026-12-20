# Записи 1492001–1493000

[По модулям](README.md) · [Предыдущий том](symbols-1492.md) · [Следующий том](symbols-1494.md)

<a id="sym-1492001"></a>

## UE::Net::FFieldPathNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 53 · prototype

```
void UE::Net::FFieldPathNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492015)

<a id="sym-1492002"></a>

## UE::Net::FFieldPathNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 55 · prototype

```
void UE::Net::FFieldPathNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492016)

<a id="sym-1492003"></a>

## UE::Net::FFieldPathNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 56 · prototype

```
void UE::Net::FFieldPathNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492017)

<a id="sym-1492004"></a>

## UE::Net::FFieldPathNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 58 · prototype

```
void UE::Net::FFieldPathNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492018)

<a id="sym-1492005"></a>

## UE::Net::FFieldPathNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FFieldPathNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492019)

<a id="sym-1492006"></a>

## UE::Net::FFieldPathNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 61 · prototype

```
bool UE::Net::FFieldPathNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492020)

<a id="sym-1492007"></a>

## UE::Net::FFieldPathNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 62 · prototype

```
bool UE::Net::FFieldPathNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492021)

<a id="sym-1492008"></a>

## UE::Net::FFieldPathNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 64 · prototype

```
void UE::Net::FFieldPathNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492023)

<a id="sym-1492009"></a>

## UE::Net::FFieldPathNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FFieldPathNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492024)

<a id="sym-1492010"></a>

## UE::Net::FFieldPathNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 67 · prototype

```
void UE::Net::FFieldPathNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492022)

<a id="sym-1492011"></a>

## UE::Net::FFieldPathNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FFieldPathNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492026)

<a id="sym-1492012"></a>

## UE::Net::FFieldPathNetSerializer::FieldPathToFieldPathNetSerializerSerializationHelper

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 76 · prototype

```
void UE::Net::FFieldPathNetSerializer::FieldPathToFieldPathNetSerializerSerializationHelper(const SourceType & FieldPath,FFieldPathNetSerializerSerializationHelper & OutStruct)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492025)

<a id="sym-1492013"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 82 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FFieldPathNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492014"></a>

## UE::Net::FFieldPathNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 90 · function

```
void UE::Net::FFieldPathNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 90–95

```
92 Объявляет — FNetSerializeArgs InternalArgs = Args;
93 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
94 Возвращает StructNetSerializer->Serialize(Context, InternalArgs)
```

<a id="sym-1492015"></a>

## UE::Net::FFieldPathNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 97 · function

```
void UE::Net::FFieldPathNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 97–102

```
99 Объявляет — FNetDeserializeArgs InternalArgs = Args;
100 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
101 Возвращает StructNetSerializer->Deserialize(Context, InternalArgs)
```

<a id="sym-1492016"></a>

## UE::Net::FFieldPathNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 104 · function

```
void UE::Net::FFieldPathNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 104–109

```
106 Объявляет — FNetSerializeDeltaArgs InternalArgs = Args;
107 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
108 Возвращает StructNetSerializer->SerializeDelta(Context, InternalArgs)
```

<a id="sym-1492017"></a>

## UE::Net::FFieldPathNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 111 · function

```
void UE::Net::FFieldPathNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 111–116

```
113 Объявляет — FNetDeserializeDeltaArgs InternalArgs = Args;
114 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
115 Возвращает StructNetSerializer->DeserializeDelta(Context, InternalArgs)
```

<a id="sym-1492018"></a>

## UE::Net::FFieldPathNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 118 · function

```
void UE::Net::FFieldPathNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 118–129

```
120 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
122 Объявляет — FFieldPathNetSerializerSerializationHelper IntermediateValue;
123 Вызывает FieldPathToFieldPathNetSerializerSerializationHelper(SourceValue, IntermediateValue)
125 Объявляет — FNetQuantizeArgs InternalArgs = Args;
126 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&IntermediateValue)
127 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
128 Возвращает StructNetSerializer->Quantize(Context, InternalArgs)
```

<a id="sym-1492019"></a>

## UE::Net::FFieldPathNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 131 · function

```
void UE::Net::FFieldPathNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 131–146

```
133 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
135 Объявляет — FFieldPathNetSerializerSerializationHelper IntermediateValue;
137 Объявляет — FNetDequantizeArgs InternalArgs = Args;
138 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&IntermediateValue)
139 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
141 Вызывает StructNetSerializer->Dequantize(Context, InternalArgs)
143 Вызывает TargetValue.SetResolvedOwner(IntermediateValue.Owner)
144 Вызывает TargetValue.SetPath(IntermediateValue.PropertyPath)
145 Вызывает TargetValue.ClearCachedField()
```

<a id="sym-1492020"></a>

## UE::Net::FFieldPathNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 148 · function

```
bool UE::Net::FFieldPathNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 148–173

```
150 Если (Args.bStateIsQuantized)
152   Объявляет — FNetIsEqualArgs InternalArgs = Args;
153   Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
154   Возвращает StructNetSerializer->IsEqual(Context, InternalArgs)
156 Иначе
158   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
159   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
161   Объявляет — FFieldPathNetSerializerSerializationHelper IntermediateValue0;
162   Объявляет — FFieldPathNetSerializerSerializationHelper IntermediateValue1;
164   Вызывает FieldPathToFieldPathNetSerializerSerializationHelper(SourceValue0, IntermediateValue0)
165   Вызывает FieldPathToFieldPathNetSerializerSerializationHelper(SourceValue1, IntermediateValue1)
167   Объявляет — FNetIsEqualArgs InternalArgs = Args;
168   Записывает в InternalArgs.Source0 значение NetSerializerValuePointer(&IntermediateValue0)
169   Записывает в InternalArgs.Source1 значение NetSerializerValuePointer(&IntermediateValue1)
170   Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
171   Возвращает StructNetSerializer->IsEqual(Context, InternalArgs)
```

<a id="sym-1492021"></a>

## UE::Net::FFieldPathNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 175 · function

```
bool UE::Net::FFieldPathNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 175–187

```
177 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
179 Объявляет — FFieldPathNetSerializerSerializationHelper IntermediateValue;
180 Вызывает FieldPathToFieldPathNetSerializerSerializationHelper(SourceValue, IntermediateValue)
182 Объявляет — FNetValidateArgs InternalArgs = Args;
183 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&IntermediateValue)
184 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
186 Возвращает StructNetSerializer->Validate(Context, InternalArgs)
```

<a id="sym-1492022"></a>

## UE::Net::FFieldPathNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 189 · function

```
void UE::Net::FFieldPathNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 189–200

```
191 Объявляет — using namespace Private;
193 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor;
194 Если (Descriptor && EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
196   Объявляет — FNetCollectReferencesArgs InternalArgs = Args;
197   Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
198   Вызывает StructNetSerializer->CollectNetReferences(Context, InternalArgs)
```

<a id="sym-1492023"></a>

## UE::Net::FFieldPathNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 202 · function

```
void UE::Net::FFieldPathNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 202–207

```
204 Объявляет — FNetCloneDynamicStateArgs InternalArgs = Args;
205 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
206 Возвращает StructNetSerializer->CloneDynamicState(Context, InternalArgs)
```

<a id="sym-1492024"></a>

## UE::Net::FFieldPathNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 209 · function

```
void UE::Net::FFieldPathNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 209–214

```
211 Объявляет — FNetFreeDynamicStateArgs InternalArgs = Args;
212 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
213 Возвращает StructNetSerializer->FreeDynamicState(Context, InternalArgs)
```

<a id="sym-1492025"></a>

## UE::Net::FFieldPathNetSerializer::FieldPathToFieldPathNetSerializerSerializationHelper

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 216 · function

```
void UE::Net::FFieldPathNetSerializer::FieldPathToFieldPathNetSerializerSerializationHelper(const SourceType & FieldPath,FFieldPathNetSerializerSerializationHelper & OutStruct)
```

AST · строки 216–225

```
218 Объявляет — const TWeakObjectPtr<UStruct>& Owner = FieldPath.GetResolvedOwner();
220 Если (Owner.IsValid())
222   Записывает в OutStruct.Owner значение Owner
223   Записывает в OutStruct.PropertyPath значение FieldPath.GetPath()
```

<a id="sym-1492026"></a>

## UE::Net::FFieldPathNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/FieldPathNetSerializer.cpp, строка 227 · function

```
void UE::Net::FFieldPathNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 227–240

```
229 Объявляет — UStruct* Struct = FFieldPathNetSerializerSerializationHelper::StaticStruct();
230 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct)
231 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
232 Вызывает check(Descriptor != nullptr)
235 Операция — static_assert(offsetof(FQuantizedType, QuantizedStruct) == 0U, "Expected buffer for struct to be first member of FQuantizedType.");
236 Если (sizeof(FQuantizedType::QuantizedStruct) < Descriptor->InternalSize || alignof(FQuantizedType) < Descriptor->InternalAlignment)
238   Вызывает LowLevelFatalError(TEXT("FQuantizedType::QuantizedStruct has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::QuantizedStruct)), uint32(alignof(FQuantizedType)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
```

<a id="sym-1492027"></a>

## UE::Net::FFloatNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 28 · prototype

```
void UE::Net::FFloatNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492037)

<a id="sym-1492028"></a>

## UE::Net::FFloatNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 29 · prototype

```
void UE::Net::FFloatNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492038)

<a id="sym-1492029"></a>

## UE::Net::FFloatNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 31 · prototype

```
void UE::Net::FFloatNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492039)

<a id="sym-1492030"></a>

## UE::Net::FFloatNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 32 · prototype

```
void UE::Net::FFloatNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492040)

<a id="sym-1492031"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 46 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FFloatNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492032"></a>

## UE::Net::FDoubleNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 57 · prototype

```
void UE::Net::FDoubleNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492041)

<a id="sym-1492033"></a>

## UE::Net::FDoubleNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 58 · prototype

```
void UE::Net::FDoubleNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492042)

<a id="sym-1492034"></a>

## UE::Net::FDoubleNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 60 · prototype

```
void UE::Net::FDoubleNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492043)

<a id="sym-1492035"></a>

## UE::Net::FDoubleNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 61 · prototype

```
void UE::Net::FDoubleNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492044)

<a id="sym-1492036"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 75 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FDoubleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492037"></a>

## UE::Net::FFloatNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 78 · function

```
void UE::Net::FFloatNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 78–87

```
80 Объявляет — const uint32 Value = *reinterpret_cast<const uint32*>(Args.Source);
82 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
83 Если (Writer->WriteBool(Value != 0))
85   Вызывает Writer->WriteBits(Value, 32U)
```

<a id="sym-1492038"></a>

## UE::Net::FFloatNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 89 · function

```
void UE::Net::FFloatNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 89–96

```
91 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
92 Объявляет — const uint32 Value = Reader->ReadBool() ? Reader->ReadBits(32U) : 0U;
94 Объявляет — uint32* Target = reinterpret_cast<uint32*>(Args.Target);
95 Записывает в *Target значение Value
```

<a id="sym-1492039"></a>

## UE::Net::FFloatNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 98 · function

```
void UE::Net::FFloatNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 98–105

```
100 Объявляет — const uint32 Value = *reinterpret_cast<const uint32*>(Args.Source);
101 Объявляет — const uint32 PrevValue = *reinterpret_cast<const uint32*>(Args.Prev);
103 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
104 Вызывает SerializeUintDelta(*Writer, Value, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 32U)
```

<a id="sym-1492040"></a>

## UE::Net::FFloatNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 107 · function

```
void UE::Net::FFloatNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 107–114

```
109 Объявляет — uint32& Target = *reinterpret_cast<uint32*>(Args.Target);
110 Объявляет — const uint32 PrevValue = *reinterpret_cast<const uint32*>(Args.Prev);
112 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
113 Вызывает DeserializeUintDelta(*Reader, Target, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 32U)
```

<a id="sym-1492041"></a>

## UE::Net::FDoubleNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 117 · function

```
void UE::Net::FDoubleNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 117–127

```
119 Объявляет — const uint64 Value = *reinterpret_cast<const uint64*>(Args.Source);
121 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
122 Если (Writer->WriteBool(Value != 0))
124   Вызывает Writer->WriteBits(static_cast<uint32>(Value), 32U)
125   Вызывает Writer->WriteBits(static_cast<uint32>(Value >> 32U), 32U)
```

<a id="sym-1492042"></a>

## UE::Net::FDoubleNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 129 · function

```
void UE::Net::FDoubleNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 129–142

```
131 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
132 Объявляет — uint64 Value = 0;
134 Если (Reader->ReadBool())
136   Записывает в Value значение Reader->ReadBits(32U)
137   Обновляет Value операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
140 Объявляет — uint64* Target = reinterpret_cast<uint64*>(Args.Target);
141 Записывает в *Target значение Value
```

<a id="sym-1492043"></a>

## UE::Net::FDoubleNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 144 · function

```
void UE::Net::FDoubleNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 144–151

```
146 Объявляет — const uint64 Value = *reinterpret_cast<const uint64*>(Args.Source);
147 Объявляет — const uint64 PrevValue = *reinterpret_cast<const uint64*>(Args.Prev);
149 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
150 Вызывает SerializeUintDelta(*Writer, Value, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 64U)
```

<a id="sym-1492044"></a>

## UE::Net::FDoubleNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/FloatNetSerializers.cpp, строка 153 · function

```
void UE::Net::FDoubleNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 153–160

```
155 Объявляет — uint64& Target = *reinterpret_cast<uint64*>(Args.Target);
156 Объявляет — const uint64 PrevValue = *reinterpret_cast<const uint64*>(Args.Prev);
158 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
159 Вызывает DeserializeUintDelta(*Reader, Target, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 64U)
```

<a id="sym-1492045"></a>

## UE::Net::FGuidNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/GuidNetSerializer.cpp, строка 20 · prototype

```
void UE::Net::FGuidNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492048)

<a id="sym-1492046"></a>

## UE::Net::FGuidNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/GuidNetSerializer.cpp, строка 21 · prototype

```
void UE::Net::FGuidNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492049)

<a id="sym-1492047"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/GuidNetSerializer.cpp, строка 23 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGuidNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492048"></a>

## UE::Net::FGuidNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/GuidNetSerializer.cpp, строка 27 · function

```
void UE::Net::FGuidNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 27–39

```
29 Объявляет — const FGuid& Value = *reinterpret_cast<const FGuid*>(Args.Source);
31 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
32 Если (Writer->WriteBool(Value.IsValid()))
34   Вызывает Writer->WriteBits(Value.A, 32U)
35   Вызывает Writer->WriteBits(Value.B, 32U)
36   Вызывает Writer->WriteBits(Value.C, 32U)
37   Вызывает Writer->WriteBits(Value.D, 32U)
```

<a id="sym-1492049"></a>

## UE::Net::FGuidNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/GuidNetSerializer.cpp, строка 41 · function

```
void UE::Net::FGuidNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 41–57

```
43 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
46 Объявляет — FGuid Value(0, 0, 0, 0);
47 Если (Reader->ReadBool())
49   Записывает в Value.A значение Reader->ReadBits(32U)
50   Записывает в Value.B значение Reader->ReadBits(32U)
51   Записывает в Value.C значение Reader->ReadBits(32U)
52   Записывает в Value.D значение Reader->ReadBits(32U)
55 Объявляет — FGuid& Target = *reinterpret_cast<FGuid*>(Args.Target);
56 Записывает в Target значение Value
```

<a id="sym-1492050"></a>

## FInstancedStructNetSerializerConfig::FInstancedStructNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 21 · function

```
FInstancedStructNetSerializerConfig::FInstancedStructNetSerializerConfig()
```

AST · строки 21–25

```
22 Инициализирует — : FNetSerializerConfig()
24 Записывает в ConfigTraits значение ENetSerializerConfigTraits::NeedDestruction
```

<a id="sym-1492051"></a>

## FInstancedStructNetSerializerConfig::~FInstancedStructNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 27 · prototype

```
FInstancedStructNetSerializerConfig::~FInstancedStructNetSerializerConfig()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492052"></a>

## UE::Net::FInstancedStructPropertyNetSerializerInfo::FInstancedStructPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 51 · prototype

```
UE::Net::FInstancedStructPropertyNetSerializerInfo::FInstancedStructPropertyNetSerializerInfo()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492090)

<a id="sym-1492053"></a>

## UE::Net::FInstancedStructPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 54 · prototype

```
bool UE::Net::FInstancedStructPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492091)

<a id="sym-1492054"></a>

## UE::Net::FInstancedStructPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 55 · prototype

```
FNetSerializerConfig * UE::Net::FInstancedStructPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492092)

<a id="sym-1492055"></a>

## UE::Net::FInstancedStructNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 79 · prototype

```
void UE::Net::FInstancedStructNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492074)

<a id="sym-1492056"></a>

## UE::Net::FInstancedStructNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 80 · prototype

```
void UE::Net::FInstancedStructNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492075)

<a id="sym-1492057"></a>

## UE::Net::FInstancedStructNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 82 · prototype

```
void UE::Net::FInstancedStructNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492076)

<a id="sym-1492058"></a>

## UE::Net::FInstancedStructNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 83 · prototype

```
void UE::Net::FInstancedStructNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492077)

<a id="sym-1492059"></a>

## UE::Net::FInstancedStructNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 85 · prototype

```
void UE::Net::FInstancedStructNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492078)

<a id="sym-1492060"></a>

## UE::Net::FInstancedStructNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 86 · prototype

```
void UE::Net::FInstancedStructNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492079)

<a id="sym-1492061"></a>

## UE::Net::FInstancedStructNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 88 · prototype

```
bool UE::Net::FInstancedStructNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492080)

<a id="sym-1492062"></a>

## UE::Net::FInstancedStructNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 89 · prototype

```
bool UE::Net::FInstancedStructNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492081)

<a id="sym-1492063"></a>

## UE::Net::FInstancedStructNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 91 · prototype

```
void UE::Net::FInstancedStructNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492082)

<a id="sym-1492064"></a>

## UE::Net::FInstancedStructNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 92 · prototype

```
void UE::Net::FInstancedStructNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492083)

<a id="sym-1492065"></a>

## UE::Net::FInstancedStructNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 94 · prototype

```
void UE::Net::FInstancedStructNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492084)

<a id="sym-1492066"></a>

## UE::Net::FInstancedStructNetSerializer::Apply

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 96 · prototype

```
void UE::Net::FInstancedStructNetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492085)

<a id="sym-1492067"></a>

## UE::Net::FInstancedStructNetSerializer::FreeStructInstance

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 100 · prototype

```
void UE::Net::FInstancedStructNetSerializer::FreeStructInstance(FNetSerializationContext &,FInstancedStructNetSerializerConfig *,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492086)

Комментарий исходника

```
Frees dynamic memory allocated by the struct instance. Zeros the struct storage. Does not free the struct storage. After the call the Value is ready to be re-purposed for a different type of struct.
```

<a id="sym-1492068"></a>

## UE::Net::FInstancedStructNetSerializer::Reset

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 102 · prototype

```
void UE::Net::FInstancedStructNetSerializer::Reset(FNetSerializationContext &,FInstancedStructNetSerializerConfig *,QuantizedType &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492087)

Комментарий исходника

```
Frees dynamic memory allocated by the struct instance, frees the storage for the struct instance and reset the entire quantized state to default.
```

<a id="sym-1492069"></a>

## UE::Net::FInstancedStructNetSerializer::InternalFreeStructInstance

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 104 · prototype

```
void UE::Net::FInstancedStructNetSerializer::InternalFreeStructInstance(FNetSerializationContext &,FInstancedStructNetSerializerConfig *,QuantizedType &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492088)

<a id="sym-1492070"></a>

## UE::Net::FInstancedStructNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 109 · function

```
UE::Net::FInstancedStructNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами FInstancedStructPropertyNetSerializerInfo. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(FInstancedStructPropertyNetSerializerInfo)
```

<a id="sym-1492071"></a>

## UE::Net::FInstancedStructNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 115 · function

```
void UE::Net::FInstancedStructNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами FInstancedStructPropertyNetSerializerInfo. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(FInstancedStructPropertyNetSerializerInfo)
```

<a id="sym-1492072"></a>

## UE::Net::FInstancedStructNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NETSERIALIZER_INFO

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 120 · prototype

```
UE::Net::FInstancedStructNetSerializer::FNetSerializerRegistryDelegates::UE_NET_IMPLEMENT_NETSERIALIZER_INFO(FInstancedStructPropertyNetSerializerInfo)
```

[Одноимённые определения макроса](macros.md#macro-1961)

<a id="sym-1492073"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 128 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInstancedStructNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492074"></a>

## UE::Net::FInstancedStructNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 130 · function

```
void UE::Net::FInstancedStructNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 130–163

```
132 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
134 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
136 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
138 Объявляет — FStructNetSerializerConfig StructConfig;
139 Если (!Value.StructName.IsNone())
141   Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Value.StructName)
142   Вызывает ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Struct type is no longer resolvable: %s. Sending FInstancedStruct as uninitialized."), ToCStr(Value.StructName.ToString()))
145 Если (Writer->WriteBool(StructConfig.StateDescriptor.IsValid()))
149   Объявляет — FNetSerializeArgs SerializeArgs = Args;
150   Записывает в SerializeArgs.Source значение NetSerializerValuePointer(&Value.StructType)
151   Записывает в SerializeArgs.NetSerializerConfig значение ObjectNetSerializer->DefaultConfig
152   Вызывает ObjectNetSerializer->Serialize(Context, SerializeArgs)
157   Объявляет — FNetSerializeArgs SerializeArgs = Args;
158   Записывает в SerializeArgs.Source значение NetSerializerValuePointer(Value.StructData.GetData())
159   Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
160   Вызывает StructNetSerializer->Serialize(Context, SerializeArgs)
```

<a id="sym-1492075"></a>

## UE::Net::FInstancedStructNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 165 · function

```
void UE::Net::FInstancedStructNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 165–251

```
167 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
169 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
171 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
173 Если (Reader->ReadBool())
175   Объявляет — FQuantizedObjectReference StructType;
176   Объявляет — const UScriptStruct* Struct = nullptr;
180   Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
181   Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&StructType)
182   Записывает в DeserializeArgs.NetSerializerConfig значение ObjectNetSerializer->DefaultConfig
183   Вызывает ObjectNetSerializer->Deserialize(Context, DeserializeArgs)
189   Объявляет — UObject* Object = nullptr;
191   Объявляет — FNetDequantizeArgs DequantizeArgs = {};
192   Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&StructType)
193   Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&Object)
194   Записывает в DequantizeArgs.NetSerializerConfig значение ObjectNetSerializer->DefaultConfig
195   Вызывает ObjectNetSerializer->Dequantize(Context, DequantizeArgs)
197   Если (Object != nullptr)
199     Записывает в Struct значение Cast<UScriptStruct>(Object)
200     Вызывает ensureMsgf(Struct != nullptr, TEXT("Unable to cast object %s to UScriptStruct"), ToCStr(Object->GetPathName()))
201     Если (Struct == nullptr)
203       Вызывает Context.SetError(GNetError_InvalidValue)
204       Завершает вызов без значения
210   Если (Struct != nullptr)
212     Объявляет — FStructNetSerializerConfig StructConfig;
213     Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Struct)
214     Если (!StructConfig.StateDescriptor.IsValid())
216       Вызывает ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Unable to create ReplicationStateDescriptor for struct %s."), ToCStr(Struct->GetPathName()))
217       Вызывает Context.SetError(GNetError_InvalidValue)
218       Завершает вызов без значения
222     Если (StructType != Value.StructType)
224       Вызывает FreeStructInstance(Context, Config, Value)
225       Вызывает Value.StructData.AdjustSize(Context, StructConfig.StateDescriptor->InternalSize, StructConfig.StateDescriptor->InternalAlignment)
226       Записывает в Value.StructType значение StructType
228       Записывает в Value.StructDescriptorTraits значение StructConfig.StateDescriptor->Traits
229       Объявляет — const FString& PathNameString = Struct->GetPathName();
230       Записывает в Value.StructName значение FName(PathNameString)
233     Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
234     Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(Value.StructData.GetData())
235     Записывает в DeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
236     Вызывает StructNetSerializer->Deserialize(Context, DeserializeArgs)
238   Иначе
240     Вызывает UE_LOGF(LogIris, Error, "Unable to find struct using FQuantizedObjectReference %ls when deserializing instanced struct.", ToCStr(StructType.ToString()))
241     Вызывает ensure(Struct != nullptr)
243     Вызывает Context.SetError(GNetError_InvalidValue)
244     Завершает вызов без значения
247 Иначе
249   Вызывает Reset(Context, Config, Value)
```

<a id="sym-1492076"></a>

## UE::Net::FInstancedStructNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 253 · function

```
void UE::Net::FInstancedStructNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 253–288

```
255 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
256 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<const QuantizedType*>(Args.Prev);
258 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
261 Если (Writer->WriteBool(Value.StructName != PrevValue.StructName))
263   Вызывает Serialize(Context, Args)
264   Завершает вызов без значения
268 Если (Value.StructName.IsNone())
270   Завершает вызов без значения
273 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
275 Объявляет — FStructNetSerializerConfig StructConfig;
276 Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Value.StructName)
277 Вызывает ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Struct type is no longer resolvable: %s. Sending FInstancedStruct as uninitialized."), ToCStr(Value.StructName.ToString()))
279 Если (Writer->WriteBool(StructConfig.StateDescriptor.IsValid()))
282   Объявляет — FNetSerializeDeltaArgs DeltaSerializeArgs = Args;
283   Записывает в DeltaSerializeArgs.Source значение NetSerializerValuePointer(Value.StructData.GetData())
284   Записывает в DeltaSerializeArgs.Prev значение NetSerializerValuePointer(PrevValue.StructData.GetData())
285   Записывает в DeltaSerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
286   Вызывает StructNetSerializer->SerializeDelta(Context, DeltaSerializeArgs)
```

<a id="sym-1492077"></a>

## UE::Net::FInstancedStructNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 290 · function

```
void UE::Net::FInstancedStructNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 290–346

```
292 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
293 Если (const bool bTypeDiffers = Reader->ReadBool())
295   Вызывает Deserialize(Context, Args)
296   Завершает вызов без значения
299 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
300 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<const QuantizedType*>(Args.Prev);
302 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
305 Если (PrevValue.StructName.IsNone())
307   Вызывает Reset(Context, Config, Value)
308   Завершает вызов без значения
312 Если (!Reader->ReadBool())
314   Вызывает Reset(Context, Config, Value)
315   Завершает вызов без значения
319 Объявляет — FStructNetSerializerConfig StructConfig;
320 Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(PrevValue.StructName)
321 Если (!StructConfig.StateDescriptor.IsValid())
323   Вызывает ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Unable to create ReplicationStateDescriptor for struct %s."), ToCStr(PrevValue.StructName.ToString()))
324   Вызывает Context.SetError(GNetError_InvalidValue)
325   Завершает вызов без значения
329 Если (Value.StructName != PrevValue.StructName)
331   Вызывает FreeStructInstance(Context, Config, Value)
332   Вызывает Value.StructData.AdjustSize(Context, StructConfig.StateDescriptor->InternalSize, StructConfig.StateDescriptor->InternalAlignment)
333   Записывает в Value.StructType значение PrevValue.StructType
334   Записывает в Value.StructDescriptorTraits значение PrevValue.StructDescriptorTraits
335   Записывает в Value.StructName значение PrevValue.StructName
340 Объявляет — FNetDeserializeDeltaArgs DeltaDeserializeArgs = Args;
341 Записывает в DeltaDeserializeArgs.Target значение NetSerializerValuePointer(Value.StructData.GetData())
342 Записывает в DeltaDeserializeArgs.Prev значение NetSerializerValuePointer(PrevValue.StructData.GetData())
343 Записывает в DeltaDeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
344 Вызывает StructNetSerializer->DeserializeDelta(Context, DeltaDeserializeArgs)
```

<a id="sym-1492078"></a>

## UE::Net::FInstancedStructNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 348 · function

```
void UE::Net::FInstancedStructNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 348–406

```
350 Объявляет — const SourceType& Source = *reinterpret_cast<SourceType*>(Args.Source);
351 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
353 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
355 Если (Source.IsValid() && !Context.IsInitializingDefaultState())
357   Объявляет — const UScriptStruct* Struct = Source.GetScriptStruct();
359   Объявляет — TRefCountPtr<const FReplicationStateDescriptor> DescriptorRef = Config->DescriptorCache.FindOrAddDescriptor(Struct);
360   Если (ensureMsgf(DescriptorRef.IsValid(), TEXT("Unable to create descriptor for struct %s. Unexpected."), ToCStr(Struct->GetFullName())))
362     Объявляет — const FString& PathNameString = Struct->GetPathName();
363     Объявляет — const FName PathName(PathNameString);
365     Если (PathName != Target.StructName)
368       Вызывает FreeStructInstance(Context, Config, Target)
371       Вызывает Target.StructData.AdjustSize(Context, DescriptorRef->InternalSize, DescriptorRef->InternalAlignment)
374       Записывает в Target.StructName значение PathName
375       Записывает в Target.StructDescriptorTraits значение DescriptorRef->Traits
379       Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
380       Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&Struct)
381       Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&Target.StructType)
382       Записывает в QuantizeArgs.NetSerializerConfig значение ObjectNetSerializer->DefaultConfig
383       Вызывает ObjectNetSerializer->Quantize(Context, QuantizeArgs)
388     Если (Target.StructData.Num() > 0)
390       Объявляет — FStructNetSerializerConfig StructConfig;
391       Записывает в StructConfig.StateDescriptor значение DescriptorRef
393       Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
394       Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(Source.GetMemory())
395       Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(Target.StructData.GetData())
396       Записывает в QuantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
397       Вызывает StructNetSerializer->Quantize(Context, QuantizeArgs)
400     Завершает вызов без значения
405 Вызывает Reset(Context, Config, Target)
```

<a id="sym-1492079"></a>

## UE::Net::FInstancedStructNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 408 · function

```
void UE::Net::FInstancedStructNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 408–458

```
410 Объявляет — const QuantizedType& Source = *reinterpret_cast<QuantizedType*>(Args.Source);
411 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
413 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
415 Если (!Source.StructType.IsValid())
417   Вызывает Target.Reset()
418   Завершает вызов без значения
421 Объявляет — const UScriptStruct* Struct = nullptr;
423 Объявляет — UObject* Object = nullptr;
425 Объявляет — FNetDequantizeArgs DequantizeArgs = {};
426 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(&Source.StructType)
427 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&Object)
428 Записывает в DequantizeArgs.NetSerializerConfig значение ObjectNetSerializer->DefaultConfig
429 Вызывает ObjectNetSerializer->Dequantize(Context, DequantizeArgs)
431 Если (Object != nullptr)
433   Записывает в Struct значение Cast<UScriptStruct>(Object)
434   Вызывает ensureMsgf(Struct != nullptr, TEXT("Unable to cast object %s to UScriptStruct"), ToCStr(Object->GetPathName()))
438 Если (ensureMsgf(Struct != nullptr, TEXT("Unable to find struct using FQuantizedObjectReference %s"), ToCStr(Source.StructType.ToString())))
441   Если (Struct != Target.GetScriptStruct())
443     Вызывает Target.InitializeAs(Struct)
446   Объявляет — FStructNetSerializerConfig StructConfig;
447   Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Struct)
449   Если (ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Unable to create ReplicationStateDescriptor for struct %s."), ToCStr(Source.StructName.ToString())))
451     Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
452     Записывает в DequantizeArgs.NetSerializerConfig значение &StructConfig
453     Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(Source.StructData.GetData())
454     Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(Target.GetMutableMemory())
455     Вызывает StructNetSerializer->Dequantize(Context, DequantizeArgs)
```

<a id="sym-1492080"></a>

## UE::Net::FInstancedStructNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 460 · function

```
bool UE::Net::FInstancedStructNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 460–490

```
462 Если (Args.bStateIsQuantized)
464   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
465   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
467   Если (Value0.StructData.Num() != Value1.StructData.Num())
469     Возвращает false
472   Если (Value0.StructType != Value1.StructType)
474     Возвращает false
477   Если (FMemory::Memcmp(Value0.StructData.GetData(), Value1.StructData.GetData(), Value0.StructData.Num()) != 0)
479     Возвращает false
482   Возвращает true
484 Иначе
486   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
487   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
488   Возвращает Value0 == Value1
```

<a id="sym-1492081"></a>

## UE::Net::FInstancedStructNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 492 · function

```
bool UE::Net::FInstancedStructNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 492–497

```
494 Объявляет — const SourceType& Value = *reinterpret_cast<const SourceType*>(Args.Source);
496 Возвращает true
```

<a id="sym-1492082"></a>

## UE::Net::FInstancedStructNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 499 · function

```
void UE::Net::FInstancedStructNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 499–521

```
501 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
502 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
503 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
505 Вызывает Target.StructData.Clone(Context, Source.StructData)
507 Если (EnumHasAnyFlags(Source.StructDescriptorTraits, EReplicationStateTraits::HasDynamicState))
509   Объявляет — FStructNetSerializerConfig StructConfig;
510   Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Source.StructName)
512   Если (ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Unable to create ReplicationStateDescriptor for struct %s."), ToCStr(Source.StructName.ToString())))
514     Объявляет — FNetCloneDynamicStateArgs CloneArgs = Args;
515     Записывает в CloneArgs.NetSerializerConfig значение &StructConfig
516     Записывает в CloneArgs.Source значение NetSerializerValuePointer(Source.StructData.GetData())
517     Записывает в CloneArgs.Target значение NetSerializerValuePointer(Target.StructData.GetData())
518     Вызывает StructNetSerializer->CloneDynamicState(Context, CloneArgs)
```

<a id="sym-1492083"></a>

## UE::Net::FInstancedStructNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 523 · function

```
void UE::Net::FInstancedStructNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 523–530

```
525 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
526 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
528 Вызывает InternalFreeStructInstance(Context, Config, Value)
529 Вызывает Value.StructData.Free(Context)
```

<a id="sym-1492084"></a>

## UE::Net::FInstancedStructNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 532 · function

```
void UE::Net::FInstancedStructNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 532–559

```
534 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
535 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
537 Если (Value.StructType.IsValid())
539   Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<FNetReferenceCollector*>(Args.Collector);
542   Объявляет — const FNetReferenceInfo ReferenceInfo(FNetReferenceInfo::EResolveType::ResolveOnClient);
543   Вызывает Collector.Add(ReferenceInfo, Value.StructType, Args.ChangeMaskInfo)
546 Если (EnumHasAnyFlags(Value.StructDescriptorTraits, EReplicationStateTraits::HasObjectReference))
548   Объявляет — FStructNetSerializerConfig StructConfig;
549   Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Value.StructName)
551   Если (ensureMsgf(StructConfig.StateDescriptor.IsValid(), TEXT("Unable to create ReplicationStateDescriptor for struct %s."), ToCStr(Value.StructName.ToString())))
553     Объявляет — FNetCollectReferencesArgs CollectReferencesArgs = Args;
554     Записывает в CollectReferencesArgs.NetSerializerConfig значение &StructConfig
555     Записывает в CollectReferencesArgs.Source значение NetSerializerValuePointer(Value.StructData.GetData())
556     Вызывает StructNetSerializer->CollectNetReferences(Context, CollectReferencesArgs)
```

<a id="sym-1492085"></a>

## UE::Net::FInstancedStructNetSerializer::Apply

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 561 · function

```
void UE::Net::FInstancedStructNetSerializer::Apply(FNetSerializationContext & Context,const FNetApplyArgs & Args)
```

AST · строки 561–579

```
563 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
564 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
565 Объявляет — FInstancedStructNetSerializerConfig* Config = const_cast<FInstancedStructNetSerializerConfig*>(static_cast<const FInstancedStructNetSerializerConfig*>(Args.NetSerializerConfig));
568 Объявляет — const UScriptStruct* ScriptStruct = Source.GetScriptStruct();
569 Если (ScriptStruct != Target.GetScriptStruct())
571   Вызывает Target.InitializeAs(ScriptStruct)
574 Если (ScriptStruct)
576   Объявляет — const TRefCountPtr<const FReplicationStateDescriptor> Descriptor = Config->DescriptorCache.FindOrAddDescriptor(ScriptStruct);
577   Вызывает FReplicationStateOperations::ApplyStruct(Context, Target.GetMutableMemory(), Source.GetMemory(), Descriptor)
```

<a id="sym-1492086"></a>

## UE::Net::FInstancedStructNetSerializer::FreeStructInstance

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 581 · function

```
void UE::Net::FInstancedStructNetSerializer::FreeStructInstance(FNetSerializationContext & Context,FInstancedStructNetSerializerConfig * Config,QuantizedType & Value)
```

AST · строки 581–588

```
583 Вызывает InternalFreeStructInstance(Context, Config, Value)
584 Если (Value.StructData.Num() > 0)
586   Вызывает FMemory::Memzero(Value.StructData.GetData(), Value.StructData.Num())
```

<a id="sym-1492087"></a>

## UE::Net::FInstancedStructNetSerializer::Reset

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 590 · function

```
void UE::Net::FInstancedStructNetSerializer::Reset(FNetSerializationContext & Context,FInstancedStructNetSerializerConfig * Config,QuantizedType & Value)
```

AST · строки 590–596

```
592 Вызывает InternalFreeStructInstance(Context, Config, Value)
593 Вызывает Value.StructData.Free(Context)
595 Вызывает FMemory::Memzero(&Value, sizeof(QuantizedType))
```

<a id="sym-1492088"></a>

## UE::Net::FInstancedStructNetSerializer::InternalFreeStructInstance

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 598 · function

```
void UE::Net::FInstancedStructNetSerializer::InternalFreeStructInstance(FNetSerializationContext & Context,FInstancedStructNetSerializerConfig * Config,QuantizedType & Value)
```

AST · строки 598–611

```
600 Если (Value.StructData.Num() > 0 && EnumHasAnyFlags(Value.StructDescriptorTraits, EReplicationStateTraits::HasDynamicState))
602   Объявляет — FStructNetSerializerConfig StructConfig;
603   Записывает в StructConfig.StateDescriptor значение Config->DescriptorCache.FindOrAddDescriptor(Value.StructName)
605   Объявляет — FNetFreeDynamicStateArgs FreeArgs;
606   Записывает в FreeArgs.NetSerializerConfig значение &StructConfig
607   Записывает в FreeArgs.Source значение NetSerializerValuePointer(Value.StructData.GetData())
609   Вызывает StructNetSerializer->FreeDynamicState(Context, FreeArgs)
```

<a id="sym-1492089"></a>

## UE::Net::InitInstancedStructNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 618 · function

```
void UE::Net::InitInstancedStructNetSerializerConfig(FInstancedStructNetSerializerConfig * Config,const FProperty * Property)
```

AST · строки 618–649

```
621 Вызывает Config->SupportedTypes.Reset()
624 Объявляет — FString DebugName;
625 Вызывает DebugName.Reserve(256)
627 Объявляет — FFieldVariant Owner = Property->GetOwnerVariant();
628 Если (const UObject* Object = Owner.ToUObject())
630   Вызывает DebugName.Append(Object->GetName()).AppendChar(TEXT('.'))
632 Иначе
632   Если (const FField* Field = Owner.ToField())
634     Вызывает DebugName.Append(Field->GetName()).AppendChar(TEXT('.'))
636 Вызывает DebugName.Append(Property->GetName())
638 Вызывает Config->DescriptorCache.SetDebugName(DebugName)
642 Вызывает Config->DescriptorCache.AddSupportedTypes(TConstArrayView<TSoftObjectPtr<UScriptStruct>>(Config->SupportedTypes))
644 Объявляет — const bool bIsAllowingArbitraryStruct = true;
645 Если (bIsAllowingArbitraryStruct)
647   Вызывает Config->DescriptorCache.SetMaxCachedDescriptorCount(MaxCachedInstancedStructDescriptorCount)
```

<a id="sym-1492090"></a>

## UE::Net::FInstancedStructPropertyNetSerializerInfo::FInstancedStructPropertyNetSerializerInfo

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 651 · function

```
UE::Net::FInstancedStructPropertyNetSerializerInfo::FInstancedStructPropertyNetSerializerInfo()
```

AST · строки 651–654

```
652 Инициализирует — : FNamedStructPropertyNetSerializerInfo(FName("InstancedStruct"), UE_NET_GET_SERIALIZER(FInstancedStructNetSerializer))
653 Пустое тело функции.
```

<a id="sym-1492091"></a>

## UE::Net::FInstancedStructPropertyNetSerializerInfo::CanUseDefaultConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 656 · function

```
bool UE::Net::FInstancedStructPropertyNetSerializerInfo::CanUseDefaultConfig(const FProperty * Property) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 656–660

```
659 Возвращает false
```

<a id="sym-1492092"></a>

## UE::Net::FInstancedStructPropertyNetSerializerInfo::BuildNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 662 · function

```
FNetSerializerConfig * UE::Net::FInstancedStructPropertyNetSerializerInfo::BuildNetSerializerConfig(void * NetSerializerConfigBuffer,const FProperty * Property) const
```

AST · строки 662–667

```
664 Объявляет — FInstancedStructNetSerializerConfig* Config = new (NetSerializerConfigBuffer) FInstancedStructNetSerializerConfig();
665 Вызывает InitInstancedStructNetSerializerConfig(Config, Property)
666 Возвращает Config
```

<a id="sym-1492093"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FInstancedStructDescriptorCache

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 674 · function

```
UE::Net::Private::FInstancedStructDescriptorCache::FInstancedStructDescriptorCache()
```

AST · строки 674–677

```
675 Пустое тело функции.
```

<a id="sym-1492094"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::~FInstancedStructDescriptorCache

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 679 · function

```
UE::Net::Private::FInstancedStructDescriptorCache::~FInstancedStructDescriptorCache()
```

AST · строки 679–682

```
680 Пустое тело функции.
```

<a id="sym-1492095"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::SetDebugName

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 685 · function

```
void UE::Net::Private::FInstancedStructDescriptorCache::SetDebugName(const FString & InDebugName)
```

Выполняет присваивание DebugName из InDebugName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 685–688

```
687 Записывает в DebugName значение InDebugName
```

<a id="sym-1492096"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::SetMaxCachedDescriptorCount

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 690 · function

```
void UE::Net::Private::FInstancedStructDescriptorCache::SetMaxCachedDescriptorCount(int32 MaxCount)
```

AST · строки 690–705

```
692 Если (MaxCount <= 0)
694   Вызывает DescriptorLruCache.Empty(0)
695   Записывает в MaxCachedDescriptorCount значение 0
697 Иначе
700   Вызывает UE_CLOGF(!DescriptorMap.IsEmpty(), LogIris, Warning, "Clearing DescriptorMap from FIstancedStructDescriptorCache %ls", ToCStr(DebugName))
701   Вызывает DescriptorMap.Empty()
702   Вызывает DescriptorLruCache.Empty(MaxCount)
703   Записывает в MaxCachedDescriptorCount значение MaxCount
```

<a id="sym-1492097"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::AddSupportedTypes

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 707 · function

```
void UE::Net::Private::FInstancedStructDescriptorCache::AddSupportedTypes(const TConstArrayView<TSoftObjectPtr<UScriptStruct>> & InSupportedTypes)
```

AST · строки 707–713

```
709 Перебор — for (const TSoftObjectPtr<UScriptStruct>& Type : InSupportedTypes)
711   Вызывает SupportedTypes.Add(Type)
```

<a id="sym-1492098"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::IsSupportedType

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 716 · function

```
bool UE::Net::Private::FInstancedStructDescriptorCache::IsSupportedType(const UScriptStruct * Struct) const
```

AST · строки 716–738

```
718 Если (ensure(Struct != nullptr))
720   Если (SupportedTypes.IsEmpty())
722     Возвращает true
725   Перебор — for (const TSoftObjectPtr<UScriptStruct>& SupportedType : SupportedTypes)
727     Если (const UScriptStruct* SupportedStruct = SupportedType.Get())
729       Если (Struct->IsChildOf(SupportedStruct))
731         Возвращает true
737 Возвращает false
```

<a id="sym-1492099"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 740 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor(FName StructPath)
```

AST · строки 740–751

```
742 Объявляет — UE::TScopeLock Lock(Mutex);
743 Если (MaxCachedDescriptorCount > 0)
745   Возвращает DescriptorLruCache.FindAndTouchRef(StructPath)
747 Иначе
749   Возвращает DescriptorMap.FindRef(StructPath)
```

<a id="sym-1492100"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 753 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindDescriptor(const UScriptStruct * Struct)
```

AST · строки 753–763

```
755 Если (!Struct)
757   Возвращает TRefCountPtr<const FReplicationStateDescriptor>()
760 Объявляет — const FString& PathNameString = Struct->GetPathName();
761 Объявляет — const FName PathName(PathNameString);
762 Возвращает FindDescriptor(PathName)
```

<a id="sym-1492101"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 765 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor(FName StructPath)
```

AST · строки 765–787

```
767 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor;
769 Записывает в Descriptor значение FindDescriptor(StructPath)
770 Если (Descriptor.IsValid())
772   Возвращает Descriptor
775 Объявляет — const UObject* Object = StaticLoadObject(UScriptStruct::StaticClass(), nullptr, ToCStr(StructPath.ToString()), nullptr, LOAD_None);
776 Если (const UScriptStruct* Struct = Cast<UScriptStruct>(Object))
778   Записывает в Descriptor значение CreateAndCacheDescriptor(Struct, StructPath)
780 Иначе
783   Вызывает ensureMsgf(Object == nullptr, TEXT("Unable to cast object %s to UScriptStruct"), ToCStr(Object->GetPathName()))
786 Возвращает Descriptor
```

<a id="sym-1492102"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 789 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::FindOrAddDescriptor(const UScriptStruct * Struct)
```

AST · строки 789–813

```
791 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor;
792 Если (ensure(Struct != nullptr))
794   Объявляет — const FString& PathNameString = Struct->GetPathName();
795   Объявляет — const FName PathName(PathNameString);
797   Записывает в Descriptor значение FindDescriptor(PathName)
798   Если (Descriptor.IsValid())
800     Возвращает Descriptor
803   Если (!IsSupportedType(Struct))
805     Возвращает Descriptor
809   Записывает в Descriptor значение CreateAndCacheDescriptor(Struct, PathName)
812 Возвращает Descriptor
```

<a id="sym-1492103"></a>

## UE::Net::Private::FInstancedStructDescriptorCache::CreateAndCacheDescriptor

Source/Runtime/Net/Iris/Private/Iris/Serialization/InstancedStructNetSerializer.cpp, строка 815 · function

```
TRefCountPtr<const FReplicationStateDescriptor> UE::Net::Private::FInstancedStructDescriptorCache::CreateAndCacheDescriptor(const UScriptStruct * Struct,FName StructPath)
```

AST · строки 815–835

```
817 Объявляет — TRefCountPtr<const FReplicationStateDescriptor> Descriptor;
819 Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
820 Записывает в Descriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct, Params)
823 Объявляет — UE::TScopeLock Lock(Mutex);
824 Если (MaxCachedDescriptorCount > 0)
826   Вызывает DescriptorLruCache.Add(StructPath, Descriptor)
828 Иначе
830   Вызывает DescriptorMap.Add(StructPath, Descriptor)
834 Возвращает Descriptor
```

<a id="sym-1492104"></a>

## UE::Net::Private::FIntNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 28 · function

```
void UE::Net::Private::FIntNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 28–58

```
30 Объявляет — const QuantizedType Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
32 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
34 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
35 Объявляет — const uint32 BitCount = Config->BitCount;
38 Если (BitCount >= ZeroValueOptimizationBitCount)
40   Если (Writer->WriteBool(Value == QuantizedType(0)))
42     Завершает вызов без значения
46 Если (sizeof(SourceType) == 8)
48   Вызывает Writer->WriteBits(static_cast<uint32>(Value), FMath::Min(BitCount, 32U))
49   Если (BitCount > 32U)
51     Вызывает Writer->WriteBits(static_cast<uint32>(Value >> 32U), BitCount - 32U)
54 Иначе
56   Вызывает Writer->WriteBits(Value, BitCount)
```

<a id="sym-1492105"></a>

## UE::Net::Private::FIntNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 60 · function

```
void UE::Net::Private::FIntNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 60–101

```
62 Объявляет — QuantizedType* Target = reinterpret_cast<QuantizedType*>(Args.Target);
64 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
66 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
67 Объявляет — const uint32 BitCount = Config->BitCount;
70 Если (BitCount >= ZeroValueOptimizationBitCount)
72   Если (Reader->ReadBool())
74     Записывает в *Target значение SourceType(0)
75     Завершает вызов без значения
79 Объявляет — QuantizedType Value;
80 Если (sizeof(SourceType) == 8)
82   Записывает в Value значение Reader->ReadBits(FMath::Min(BitCount, 32U))
83   Если (BitCount > 32U)
85     Обновляет Value операцией |= с static_cast<QuantizedType>(Reader->ReadBits(BitCount - 32U)) << 32U
88 Иначе
90   Записывает в Value значение static_cast<QuantizedType>(Reader->ReadBits(BitCount))
94 Если (std::is_signed_v<SourceType>)
96   Объявляет — const QuantizedType SignMask = static_cast<QuantizedType>(QuantizedType(1) << (BitCount - 1U));
97   Записывает в Value значение (Value ^ SignMask) - SignMask
100 Записывает в *Target значение Value
```

<a id="sym-1492106"></a>

## UE::Net::Private::FIntNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 103 · function

```
void UE::Net::Private::FIntNetSerializerBase::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 103–130

```
106 Объявляет — const SourceType Value = *reinterpret_cast<const SourceType*>(Args.Source);
107 Объявляет — const SourceType PrevValue = *reinterpret_cast<const SourceType*>(Args.Prev);
109 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
110 Объявляет — const uint8 MaxBitCount = Config->BitCount;
112 Если (MaxBitCount == 0)
114   Завершает вызов без значения
117 Объявляет — const uint32 IndexToBitCountEntries = GetDeltaBitCountTableIndex(MaxBitCount);
118 Объявляет — const uint8* BitCountTable = DeltaBitCountTable[IndexToBitCountEntries];
119 Объявляет — const uint32 BitCountTableEntryCount = DeltaBitCountTableEntryCount[IndexToBitCountEntries];
121 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
122 Если (std::is_signed_v<SourceType>)
124   Вызывает SerializeIntDelta(*Writer, Value, PrevValue, BitCountTable, BitCountTableEntryCount, MaxBitCount)
126 Иначе
128   Вызывает SerializeUintDelta(*Writer, Value, PrevValue, BitCountTable, BitCountTableEntryCount, MaxBitCount)
```

<a id="sym-1492107"></a>

## UE::Net::Private::FIntNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 132 · function

```
void UE::Net::Private::FIntNetSerializerBase::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 132–159

```
134 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
135 Объявляет — const SourceType PrevValue = *reinterpret_cast<const SourceType*>(Args.Prev);
137 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
138 Объявляет — const uint8 MaxBitCount = Config->BitCount;
140 Если (MaxBitCount == 0)
142   Записывает в Target значение SourceType(0)
143   Завершает вызов без значения
146 Объявляет — const uint32 IndexToBitCountEntries = GetDeltaBitCountTableIndex(MaxBitCount);
147 Объявляет — const uint8* BitCountTable = DeltaBitCountTable[IndexToBitCountEntries];
148 Объявляет — const uint32 BitCountTableEntryCount = DeltaBitCountTableEntryCount[IndexToBitCountEntries];
150 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
151 Если (std::is_signed_v<SourceType>)
153   Вызывает DeserializeIntDelta(*Reader, Target, PrevValue, BitCountTable, BitCountTableEntryCount, MaxBitCount)
155 Иначе
157   Вызывает DeserializeUintDelta(*Reader, Target, PrevValue, BitCountTable, BitCountTableEntryCount, MaxBitCount)
```

<a id="sym-1492108"></a>

## UE::Net::Private::FIntNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 161 · function

```
void UE::Net::Private::FIntNetSerializerBase::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 161–187

```
163 Объявляет — const SourceType Source = *reinterpret_cast<const SourceType*>(Args.Source);
165 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
166 Объявляет — const uint32 BitCount = Config->BitCount;
168 Объявляет — QuantizedType Value;
169 Если (std::is_signed_v<SourceType>)
171   Объявляет — const QuantizedType SignMask = static_cast<QuantizedType>(QuantizedType(1) << (BitCount - 1U));
172   Объявляет — const QuantizedType ValueMask = SignMask | (SignMask - QuantizedType(1));
174   Записывает в Value значение static_cast<QuantizedType>(Source) & ValueMask
176   Записывает в Value значение (Value ^ SignMask) - SignMask
178 Иначе
180   Объявляет — constexpr QuantizedType MaxValueForType = ~QuantizedType(0);
181   Объявляет — const QuantizedType ValueMask = MaxValueForType >> (sizeof(QuantizedType)*8U - BitCount);
182   Записывает в Value значение Source & ValueMask
185 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
186 Записывает в Target значение Value
```

<a id="sym-1492109"></a>

## UE::Net::Private::FIntNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 189 · function

```
void UE::Net::Private::FIntNetSerializerBase::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 189–195

```
191 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
192 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
194 Записывает в Target значение Source
```

<a id="sym-1492110"></a>

## UE::Net::Private::FIntNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 197 · function

```
bool UE::Net::Private::FIntNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 197–220

```
199 Если (Args.bStateIsQuantized)
201   Объявляет — const QuantizedType Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
202   Объявляет — const QuantizedType Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
204   Возвращает Value0 == Value1
206 Иначе
208   Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
209   Объявляет — const uint32 BitCount = Config->BitCount;
211   Объявляет — constexpr QuantizedType MaxValueForType = ~QuantizedType(0);
212   Объявляет — const QuantizedType ValueMask = MaxValueForType >> (sizeof(SourceType)*8U - BitCount);
215   Объявляет — const QuantizedType MaskedValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0) & ValueMask;
216   Объявляет — const QuantizedType MaskedValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1) & ValueMask;
218   Возвращает MaskedValue0 == MaskedValue1
```

<a id="sym-1492111"></a>

## UE::Net::Private::FIntNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 222 · function

```
bool UE::Net::Private::FIntNetSerializerBase::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 222–236

```
224 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
225 Объявляет — const uint32 BitCount = Config->BitCount;
228 Если (BitCount < 1 || BitCount > sizeof(SourceType)*8U)
230   Возвращает false
233 Объявляет — const SourceType Value = *reinterpret_cast<const SourceType*>(Args.Source);
234 Объявляет — const bool bIsValidValue = GetBitsNeeded(Value) <= BitCount;
235 Возвращает bIsValidValue
```

<a id="sym-1492112"></a>

## UE::Net::Private::FIntNetSerializerBase::GetDeltaBitCountTableIndex

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializerBase.h, строка 239 · function

```
uint32 UE::Net::Private::FIntNetSerializerBase::GetDeltaBitCountTableIndex(uint8 BitCount)
```

AST · строки 239–250

```
245 Объявляет — constexpr uint64 TableIndexLUT = 0b1111111110100100U;
246 Объявляет — constexpr uint32 MaxTableIndex = 3U;
247 Объявляет — const uint32 LUTShiftAmount = (uint8(BitCount - 1) >> 3U) << 1U;
248 Объявляет — const uint32 TableIndex = (TableIndexLUT >> LUTShiftAmount) & MaxTableIndex;
249 Возвращает TableIndex
```

<a id="sym-1492113"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializers.cpp, строка 15 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt8NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492114"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializers.cpp, строка 21 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt16NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492115"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializers.cpp, строка 27 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt32NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492116"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntNetSerializers.cpp, строка 33 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt64NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492117"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 20 · function

```
void UE::Net::Private::FIntRangeNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 20–23

```
22 Возвращает FIntNetSerializerBase<QuantizedType, ConfigType>::Serialize(Context, Args)
```

<a id="sym-1492118"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 25 · function

```
void UE::Net::Private::FIntRangeNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 25–28

```
27 Возвращает FIntNetSerializerBase<QuantizedType, ConfigType>::Deserialize(Context, Args)
```

<a id="sym-1492119"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 30 · function

```
void UE::Net::Private::FIntRangeNetSerializerBase::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 30–33

```
32 Возвращает FIntNetSerializerBase<QuantizedType, ConfigType>::SerializeDelta(Context, Args)
```

<a id="sym-1492120"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 35 · function

```
void UE::Net::Private::FIntRangeNetSerializerBase::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 35–38

```
37 Возвращает FIntNetSerializerBase<QuantizedType, ConfigType>::DeserializeDelta(Context, Args)
```

<a id="sym-1492121"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 40 · function

```
void UE::Net::Private::FIntRangeNetSerializerBase::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 40–48

```
42 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
43 Объявляет — const SourceType Value = *reinterpret_cast<const SourceType*>(Args.Source);
44 Объявляет — const SourceType ClampedValue = FMath::Clamp(Value, Config->LowerBound, Config->UpperBound);
45 Объявляет — const QuantizedType RebasedValue = static_cast<QuantizedType>(static_cast<QuantizedType>(ClampedValue) - static_cast<QuantizedType>(Config->LowerBound));
47 Записывает в *reinterpret_cast<QuantizedType*>(Args.Target) значение RebasedValue
```

<a id="sym-1492122"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 50 · function

```
void UE::Net::Private::FIntRangeNetSerializerBase::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 50–63

```
52 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
53 Объявляет — const QuantizedType RebasedValue = *reinterpret_cast<const QuantizedType*>(Args.Source);
54 Объявляет — const SourceType Value = static_cast<SourceType>(static_cast<QuantizedType>(RebasedValue + static_cast<QuantizedType>(Config->LowerBound)));
55 Объявляет — const SourceType ClampedValue = FMath::Clamp(Value, Config->LowerBound, Config->UpperBound);
56 Если (ClampedValue != Value)
58   Вызывает Context.SetError(GNetError_InvalidValue)
59   Завершает вызов без значения
62 Записывает в *reinterpret_cast<SourceType*>(Args.Target) значение ClampedValue
```

<a id="sym-1492123"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 65 · function

```
bool UE::Net::Private::FIntRangeNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 65–85

```
67 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
68 Если (Args.bStateIsQuantized)
70   Объявляет — const QuantizedType Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
71   Объявляет — const QuantizedType Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
73   Возвращает Value0 == Value1
75 Иначе
77   Объявляет — const SourceType Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
78   Объявляет — const SourceType ClampedValue0 = FMath::Clamp(Value0, Config->LowerBound, Config->UpperBound);
80   Объявляет — const SourceType Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
81   Объявляет — const SourceType ClampedValue1 = FMath::Clamp(Value1, Config->LowerBound, Config->UpperBound);
83   Возвращает ClampedValue0 == ClampedValue1
```

<a id="sym-1492124"></a>

## UE::Net::Private::FIntRangeNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializerUtils.h, строка 87 · function

```
bool UE::Net::Private::FIntRangeNetSerializerBase::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 87–103

```
89 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
92 Объявляет — const uint32 BitCount = Config->BitCount;
93 Если (BitCount > sizeof(SourceType)*8U)
95   Возвращает false
99 Объявляет — const SourceType Value = *reinterpret_cast<const SourceType*>(Args.Source);
100 Объявляет — const SourceType ClampedValue = FMath::Clamp(Value, Config->LowerBound, Config->UpperBound);
102 Возвращает Value == ClampedValue
```

<a id="sym-1492125"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializers.cpp, строка 14 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt8RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492126"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializers.cpp, строка 19 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt16RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492127"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializers.cpp, строка 24 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt32RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492128"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/IntRangeNetSerializers.cpp, строка 29 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FInt64RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492129"></a>

## UE::Net::Private::TInitEnumNetSerializerConfig::Init

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 15 · function

```
bool UE::Net::Private::TInitEnumNetSerializerConfig::Init(ConfigType & OutConfig,const UEnum * Enum)
```

AST · строки 15–54

```
18 Объявляет — const int32 EnumValueCount = Enum->NumEnums();
20 Операция — using LargeIntegerType = std::conditional_t<std::is_signed_v<SourceType>, int64, uint64>;
21 Объявляет — constexpr LargeIntegerType MaxSupportedValue = static_cast<LargeIntegerType>(std::numeric_limits<SourceType>::max());
25 Если (EnumValueCount <= 0)
28   Вызывает ensureAlways(EnumValueCount > 0)
29   Записывает в OutConfig.LowerBound значение 0
30   Записывает в OutConfig.UpperBound значение 0
31   Записывает в OutConfig.BitCount значение static_cast<uint8>(GetBitsNeededForRange(OutConfig.LowerBound, OutConfig.UpperBound))
32   Записывает в OutConfig.Enum значение Enum
34 Иначе
37   Объявляет — LargeIntegerType SmallestValue = std::numeric_limits<LargeIntegerType>::max();
38   Объявляет — LargeIntegerType LargestValue = std::numeric_limits<LargeIntegerType>::min();
39   Цикл — for (int32 EnumIt = 0, EnumEndIt = EnumValueCount; EnumIt != EnumEndIt; ++EnumIt)
41     Объявляет — const LargeIntegerType Value = static_cast<LargeIntegerType>(Enum->GetValueByIndex(EnumIt));
42     Записывает в SmallestValue значение FMath::Min(SmallestValue, Value)
44     Записывает в LargestValue значение FMath::Max(LargestValue, FMath::Min(Value, MaxSupportedValue))
47   Записывает в OutConfig.LowerBound значение static_cast<SourceType>(SmallestValue)
48   Записывает в OutConfig.UpperBound значение static_cast<SourceType>(LargestValue)
49   Записывает в OutConfig.BitCount значение static_cast<uint8>(GetBitsNeededForRange(OutConfig.LowerBound, OutConfig.UpperBound))
50   Записывает в OutConfig.Enum значение Enum
53 Возвращает true
```

<a id="sym-1492130"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 57 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt8NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 57–60

```
59 Возвращает TInitEnumNetSerializerConfig<int8, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492131"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 62 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt16NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 62–65

```
64 Возвращает TInitEnumNetSerializerConfig<int16, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492132"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 67 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt32NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 67–70

```
69 Возвращает TInitEnumNetSerializerConfig<int32, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492133"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 72 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt64NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 72–75

```
74 Возвращает TInitEnumNetSerializerConfig<int64, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492134"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 77 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint8NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 77–80

```
79 Возвращает TInitEnumNetSerializerConfig<uint8, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492135"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 82 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint16NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 82–85

```
84 Возвращает TInitEnumNetSerializerConfig<uint16, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492136"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 87 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint32NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 87–90

```
89 Возвращает TInitEnumNetSerializerConfig<uint32, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492137"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.cpp, строка 92 · function

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint64NetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 92–95

```
94 Возвращает TInitEnumNetSerializerConfig<uint64, decltype(OutConfig)>::Init(OutConfig, Enum)
```

<a id="sym-1492138"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 10 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt8NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492130)

<a id="sym-1492139"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 11 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt16NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492131)

<a id="sym-1492140"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 12 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt32NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492132)

<a id="sym-1492141"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 13 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumInt64NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492133)

<a id="sym-1492142"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 15 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint8NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492134)

<a id="sym-1492143"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 16 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint16NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492135)

<a id="sym-1492144"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 17 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint32NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492136)

<a id="sym-1492145"></a>

## UE::Net::Private::InitEnumNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalEnumNetSerializers.h, строка 18 · prototype

```
bool UE::Net::Private::InitEnumNetSerializerConfig(FEnumUint64NetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492137)

<a id="sym-1492146"></a>

## UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.cpp, строка 11 · function

```
UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext(UReplicationSystem * InReplicationSystem)
```

AST · строки 11–21

```
12 Инициализирует — : ReplicationSystem(InReplicationSystem) , ObjectReferenceCache(&InReplicationSystem->GetReplicationSystemInternal()->GetObjectReferenceCache()) , PackageMap(InReplicationSystem->GetReplicationSystemInternal()->GetIrisObjectReferencePackageMap()) , bDowngradeAutonomousProxyRole(0) , bInlineObjectReferenceExports(0) , bSerializeObjectReferencesAsRemoteIds(InReplicationSystem->IsUsingRemoteObjectReferences() ? 1 : 0) , bAlwaysSwapRolesOnReplication(InReplicationSystem->AlwaysSwapRolesOnReplication() ? 1 : 0) , bAllowExecuteRepNotify(ReplicationSystem->AllowExecuteRepNotify() ? 1 : 0)
20 Пустое тело функции.
```

<a id="sym-1492147"></a>

## UE::Net::Private::FInternalNetSerializationContext::Alloc

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.cpp, строка 23 · function

```
void * UE::Net::Private::FInternalNetSerializationContext::Alloc(SIZE_T Size,SIZE_T Alignment)
```

AST · строки 23–26

```
25 Возвращает FMemory::Malloc(Size, static_cast<uint32>(Alignment))
```

<a id="sym-1492148"></a>

## UE::Net::Private::FInternalNetSerializationContext::Free

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.cpp, строка 28 · function

```
void UE::Net::Private::FInternalNetSerializationContext::Free(void * Ptr)
```

Возвращает результат FMemory::Free с аргументами Ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FMemory::Free(Ptr)
```

<a id="sym-1492149"></a>

## UE::Net::Private::FInternalNetSerializationContext::Realloc

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.cpp, строка 33 · function

```
void * UE::Net::Private::FInternalNetSerializationContext::Realloc(void * PrevAddress,SIZE_T NewSize,uint32 Alignment)
```

Возвращает результат FMemory::Realloc с аргументами PrevAddress, NewSize, Alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FMemory::Realloc(PrevAddress, NewSize, Alignment)
```

<a id="sym-1492150"></a>

## UE::Net::Private::FInternalNetSerializationContext::Init

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.cpp, строка 38 · function

```
void UE::Net::Private::FInternalNetSerializationContext::Init(const FInitParameters & InitParams)
```

AST · строки 38–44

```
40 Записывает в *this значение FInternalNetSerializationContext(InitParams.ReplicationSystem)
41 Записывает в PackageMap значение InitParams.PackageMap
42 Записывает в ResolveContext значение InitParams.ObjectResolveContext
43 Записывает в ResolveContext.ReplicationSystem значение InitParams.ReplicationSystem
```

<a id="sym-1492151"></a>

## UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 32 · prototype

```
UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492157)

<a id="sym-1492152"></a>

## UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 33 · prototype

```
UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext(UReplicationSystem * InReplicationSystem)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492146)

<a id="sym-1492153"></a>

## UE::Net::Private::FInternalNetSerializationContext::Init

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 35 · prototype

```
void UE::Net::Private::FInternalNetSerializationContext::Init(const FInitParameters & Params)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492150)

<a id="sym-1492154"></a>

## UE::Net::Private::FInternalNetSerializationContext::Alloc

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 38 · prototype

```
void * UE::Net::Private::FInternalNetSerializationContext::Alloc(SIZE_T Size,SIZE_T Alignment)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492147)

Комментарий исходника

```
We allow memory allocations for dynamic states
```

<a id="sym-1492155"></a>

## UE::Net::Private::FInternalNetSerializationContext::Free

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 39 · prototype

```
void UE::Net::Private::FInternalNetSerializationContext::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492148)

<a id="sym-1492156"></a>

## UE::Net::Private::FInternalNetSerializationContext::Realloc

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 40 · prototype

```
void * UE::Net::Private::FInternalNetSerializationContext::Realloc(void * PrevAddress,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492149)

<a id="sym-1492157"></a>

## UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 73 · function

```
UE::Net::Private::FInternalNetSerializationContext::FInternalNetSerializationContext()
```

AST · строки 73–82

```
74 Инициализирует — : ReplicationSystem(nullptr) , ObjectReferenceCache(nullptr) , PackageMap(nullptr) , bDowngradeAutonomousProxyRole(0) , bInlineObjectReferenceExports(0) , bSerializeObjectReferencesAsRemoteIds(0) , bAlwaysSwapRolesOnReplication(0) , bAllowExecuteRepNotify(1)
82 Пустое тело функции.
```

<a id="sym-1492158"></a>

## UE::Net::Private::FForceInlineExportScope::FForceInlineExportScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 88 · prototype

```
UE::Net::Private::FForceInlineExportScope::FForceInlineExportScope(FInternalNetSerializationContext * InContext)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492160)

<a id="sym-1492159"></a>

## UE::Net::Private::FForceInlineExportScope::~FForceInlineExportScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 89 · prototype

```
UE::Net::Private::FForceInlineExportScope::~FForceInlineExportScope()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492161)

<a id="sym-1492160"></a>

## UE::Net::Private::FForceInlineExportScope::FForceInlineExportScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 96 · function

```
UE::Net::Private::FForceInlineExportScope::FForceInlineExportScope(FInternalNetSerializationContext * InContext)
```

AST · строки 96–104

```
97 Инициализирует — : InternalContext(InContext)
99 Если (InternalContext)
101   Записывает в bOldInlineObjectReferences значение InternalContext->bInlineObjectReferenceExports
102   Записывает в InternalContext->bInlineObjectReferenceExports значение 1U
```

<a id="sym-1492161"></a>

## UE::Net::Private::FForceInlineExportScope::~FForceInlineExportScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializationContext.h, строка 106 · function

```
UE::Net::Private::FForceInlineExportScope::~FForceInlineExportScope()
```

AST · строки 106–113

```
108 Если (InternalContext)
111   Записывает в InternalContext->bInlineObjectReferenceExports значение bOldInlineObjectReferences
```

<a id="sym-1492162"></a>

## UE::Net::Private::TInternalNetSerializer::ConstructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializer.h, строка 15 · function

```
FNetSerializer UE::Net::Private::TInternalNetSerializer::ConstructNetSerializer(const TCHAR * Name)
```

AST · строки 15–27

```
18 Объявляет — FNetSerializer Serializer = TNetSerializer<NetSerializerImpl>::ConstructNetSerializer(Name);
21 Объявляет — TInternalNetSerializerBuilder<NetSerializerImpl> Builder;
22 Вызывает Builder.Validate()
24 Обновляет Serializer.Traits операцией |= с Builder.GetTraits()
26 Возвращает Serializer
```

<a id="sym-1492163"></a>

## UE::Net::Private::TInternalNetSerializerBuilder::GetTraits

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerBuilder.h, строка 37 · function

```
ENetSerializerTraits UE::Net::Private::TInternalNetSerializerBuilder::GetTraits()
```

AST · строки 37–37

```
37 Возвращает ENetSerializerTraits::None
```

<a id="sym-1492164"></a>

## UE::Net::Private::TInternalNetSerializerBuilder::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerBuilder.h, строка 39 · function

```
void UE::Net::Private::TInternalNetSerializerBuilder::Validate()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1492165"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.cpp, строка 8 · function

```
void UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPreFreezeNetSerializerRegistry()
```

AST · строки 8–13

```
10 Объявляет — FSimpleMulticastDelegate& PreFreezeNetSerializerRegistryDelegate = GetPreFreezeNetSerializerRegistryDelegate();
11 Вызывает PreFreezeNetSerializerRegistryDelegate.Broadcast()
12 Вызывает PreFreezeNetSerializerRegistryDelegate.Clear()
```

<a id="sym-1492166"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.cpp, строка 15 · function

```
void UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPostFreezeNetSerializerRegistry()
```

AST · строки 15–20

```
17 Объявляет — FSimpleMulticastDelegate& PostFreezeNetSerializerRegistryDelegate = GetPostFreezeNetSerializerRegistryDelegate();
18 Вызывает PostFreezeNetSerializerRegistryDelegate.Broadcast()
19 Вызывает PostFreezeNetSerializerRegistryDelegate.Clear()
```

<a id="sym-1492167"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.cpp, строка 22 · function

```
void UE::Net::Private::FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated()
```

AST · строки 22–26

```
24 Объявляет — FSimpleMulticastDelegate& LoadedModulesUpdatedDelegate = GetLoadedModulesUpdatedDelegate();
25 Вызывает LoadedModulesUpdatedDelegate.Broadcast()
```

<a id="sym-1492168"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.cpp, строка 28 · function

```
FSimpleMulticastDelegate & UE::Net::Private::FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate()
```

Границы Ctags · строки 28–32

```
30 Объявляет — static FSimpleMulticastDelegate PreFreezeNetSerializerRegistryDelegate;
31 Возвращает PreFreezeNetSerializerRegistryDelegate
```

<a id="sym-1492169"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.cpp, строка 34 · function

```
FSimpleMulticastDelegate & UE::Net::Private::FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate()
```

Границы Ctags · строки 34–38

```
36 Объявляет — static FSimpleMulticastDelegate PostFreezeNetSerializerRegistryDelegate;
37 Возвращает PostFreezeNetSerializerRegistryDelegate
```

<a id="sym-1492170"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::GetLoadedModulesUpdatedDelegate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.cpp, строка 40 · function

```
FSimpleMulticastDelegate & UE::Net::Private::FInternalNetSerializerDelegates::GetLoadedModulesUpdatedDelegate()
```

Границы Ctags · строки 40–44

```
42 Объявляет — static FSimpleMulticastDelegate LoadedModulesUpdatedDelegate;
43 Возвращает LoadedModulesUpdatedDelegate
```

<a id="sym-1492171"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.h, строка 13 · prototype

```
void UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492165)

<a id="sym-1492172"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.h, строка 14 · prototype

```
void UE::Net::Private::FInternalNetSerializerDelegates::BroadcastPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492166)

<a id="sym-1492173"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.h, строка 15 · prototype

```
void UE::Net::Private::FInternalNetSerializerDelegates::BroadcastLoadedModulesUpdated()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492167)

<a id="sym-1492174"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.h, строка 17 · prototype

```
FSimpleMulticastDelegate & UE::Net::Private::FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492168)

<a id="sym-1492175"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.h, строка 18 · prototype

```
FSimpleMulticastDelegate & UE::Net::Private::FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492169)

<a id="sym-1492176"></a>

## UE::Net::Private::FInternalNetSerializerDelegates::GetLoadedModulesUpdatedDelegate

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerDelegates.h, строка 19 · prototype

```
FSimpleMulticastDelegate & UE::Net::Private::FInternalNetSerializerDelegates::GetLoadedModulesUpdatedDelegate()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492170)

<a id="sym-1492177"></a>

## UE::Net::IsObjectReferenceNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.cpp, строка 8 · function

```
bool UE::Net::IsObjectReferenceNetSerializer(const FNetSerializer * NetSerializer)
```

AST · строки 8–16

```
10 Объявляет — bool bIsObjectReferenceNetSerializer = false;
11 Записывает в bIsObjectReferenceNetSerializer значение bIsObjectReferenceNetSerializer || (NetSerializer == &UE_NET_GET_SERIALIZER(FObjectNetSerializer))
12 Записывает в bIsObjectReferenceNetSerializer значение bIsObjectReferenceNetSerializer || (NetSerializer == &UE_NET_GET_SERIALIZER(FObjectPtrNetSerializer))
13 Записывает в bIsObjectReferenceNetSerializer значение bIsObjectReferenceNetSerializer || (NetSerializer == &UE_NET_GET_SERIALIZER(FWeakObjectNetSerializer))
14 Записывает в bIsObjectReferenceNetSerializer значение bIsObjectReferenceNetSerializer || (NetSerializer == &UE_NET_GET_SERIALIZER(FScriptInterfaceNetSerializer))
15 Возвращает bIsObjectReferenceNetSerializer
```

<a id="sym-1492178"></a>

## UE::Net::IsStructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.h, строка 11 · prototype

```
bool UE::Net::IsStructNetSerializer(const FNetSerializer * Serializer)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492181)

<a id="sym-1492179"></a>

## UE::Net::IsArrayPropertyNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.h, строка 12 · prototype

```
bool UE::Net::IsArrayPropertyNetSerializer(const FNetSerializer * Serializer)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492182)

<a id="sym-1492180"></a>

## UE::Net::IsObjectReferenceNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.h, строка 13 · prototype

```
bool UE::Net::IsObjectReferenceNetSerializer(const FNetSerializer * Serializer)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492177)

<a id="sym-1492181"></a>

## UE::Net::IsStructNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.h, строка 20 · function

```
bool UE::Net::IsStructNetSerializer(const FNetSerializer * Serializer)
```

AST · строки 20–23

```
22 Возвращает Serializer == &UE_NET_GET_SERIALIZER(FStructNetSerializer)
```

<a id="sym-1492182"></a>

## UE::Net::IsArrayPropertyNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.h, строка 25 · function

```
bool UE::Net::IsArrayPropertyNetSerializer(const FNetSerializer * Serializer)
```

AST · строки 25–28

```
27 Возвращает Serializer == &UE_NET_GET_SERIALIZER(FArrayPropertyNetSerializer)
```

<a id="sym-1492183"></a>

## UE::Net::IsOptionalPropertyNetSerializer

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializerUtils.h, строка 30 · function

```
bool UE::Net::IsOptionalPropertyNetSerializer(const FNetSerializer * Serializer)
```

AST · строки 30–33

```
32 Возвращает Serializer == &UE_NET_GET_SERIALIZER(FOptionalPropertyNetSerializer)
```

<a id="sym-1492184"></a>

## FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.cpp, строка 8 · function

```
FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig()
```

AST · строки 8–12

```
9 Инициализирует — : FNetSerializerConfig()
11 Записывает в ConfigTraits значение ENetSerializerConfigTraits::NeedDestruction
```

<a id="sym-1492185"></a>

## FArrayPropertyNetSerializerConfig::~FArrayPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.cpp, строка 14 · prototype

```
FArrayPropertyNetSerializerConfig::~FArrayPropertyNetSerializerConfig()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492186"></a>

## FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.cpp, строка 16 · function

```
FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig()
```

AST · строки 16–21

```
17 Инициализирует — : FNetSerializerConfig()
20 Записывает в ConfigTraits значение ENetSerializerConfigTraits::NeedDestruction
```

<a id="sym-1492187"></a>

## FOptionalPropertyNetSerializerConfig::~FOptionalPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.cpp, строка 23 · prototype

```
FOptionalPropertyNetSerializerConfig::~FOptionalPropertyNetSerializerConfig()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492188"></a>

## FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 32 · prototype

```
FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492184)

<a id="sym-1492189"></a>

## FArrayPropertyNetSerializerConfig::~FArrayPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 33 · prototype

```
FArrayPropertyNetSerializerConfig::~FArrayPropertyNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492185)

<a id="sym-1492190"></a>

## FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 35 · prototype

```
FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig(const FArrayPropertyNetSerializerConfig &)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492191"></a>

## FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 36 · prototype

```
FArrayPropertyNetSerializerConfig::FArrayPropertyNetSerializerConfig(FArrayPropertyNetSerializerConfig &&)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492192"></a>

## FArrayPropertyNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 38 · prototype

```
FArrayPropertyNetSerializerConfig & FArrayPropertyNetSerializerConfig::operator =(const FArrayPropertyNetSerializerConfig &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492193"></a>

## FArrayPropertyNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 39 · prototype

```
FArrayPropertyNetSerializerConfig & FArrayPropertyNetSerializerConfig::operator =(FArrayPropertyNetSerializerConfig &&)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492194"></a>

## FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 91 · prototype

```
FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492186)

<a id="sym-1492195"></a>

## FOptionalPropertyNetSerializerConfig::~FOptionalPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 92 · prototype

```
FOptionalPropertyNetSerializerConfig::~FOptionalPropertyNetSerializerConfig()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492187)

<a id="sym-1492196"></a>

## FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 94 · prototype

```
FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig(const FOptionalPropertyNetSerializerConfig &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492197"></a>

## FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 95 · prototype

```
FOptionalPropertyNetSerializerConfig::FOptionalPropertyNetSerializerConfig(FOptionalPropertyNetSerializerConfig &&)
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492198"></a>

## FOptionalPropertyNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 97 · prototype

```
FOptionalPropertyNetSerializerConfig & FOptionalPropertyNetSerializerConfig::operator =(const FOptionalPropertyNetSerializerConfig &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492199"></a>

## FOptionalPropertyNetSerializerConfig::operator =

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 98 · prototype

```
FOptionalPropertyNetSerializerConfig & FOptionalPropertyNetSerializerConfig::operator =(FOptionalPropertyNetSerializerConfig &&)
```

Явное объявление · строки 98–98

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492200"></a>

## UE::Net::InitBitfieldNetSerializerConfigFromProperty

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 175 · prototype

```
bool UE::Net::InitBitfieldNetSerializerConfigFromProperty(FBitfieldNetSerializerConfig & OutConfig,const FBoolProperty * Bitfield)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491965)

<a id="sym-1492201"></a>

## UE::Net::InitLastResortPropertyNetSerializerConfigFromProperty

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 177 · prototype

```
bool UE::Net::InitLastResortPropertyNetSerializerConfigFromProperty(FLastResortPropertyNetSerializerConfig & OutConfig,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492245)

<a id="sym-1492202"></a>

## UE::Net::GetNetArrayPropertyData

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 179 · prototype

```
uint32 UE::Net::GetNetArrayPropertyData(NetSerializerValuePointer QuantizedArray,NetSerializerValuePointer & OutArrayBuffer)
```

[Разбор связанной реализации](symbols-1492.md#sym-1491922)

<a id="sym-1492203"></a>

## UE::Net::PartialInitNetRoleSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/InternalNetSerializers.h, строка 181 · prototype

```
bool UE::Net::PartialInitNetRoleSerializerConfig(FNetRoleNetSerializerConfig & OutConfig,const UEnum * Enum)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492358)

<a id="sym-1492204"></a>

## UIrisObjectReferencePackageMap::SerializeObject

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 17 · function

```
bool UIrisObjectReferencePackageMap::SerializeObject(FArchive & Ar,UClass * InClass,UObject * & Obj,FNetworkGUID * OutNetGUID)
```

AST · строки 17–54

```
19 Объявляет — UE::Net::FIrisPackageMapExports* PackageMapExports = Ar.IsSaving() ? PackageMapExportsForWriting : PackageMapExportsForReading;
21 Если (!ensure(PackageMapExports))
23   Возвращает false
26 Объявляет — UE::Net::FIrisPackageMapExports::FObjectReferenceArray* References = &PackageMapExports->References;
28 Если (Ar.IsSaving())
30   Объявляет — int32 Index;
31   Если (!References->Find(Obj, Index))
33     Записывает в Index значение References->Add(Obj)
35   Объявляет — uint32 IndexToWrite = static_cast<uint32>(Index);
36   Вызывает Ar.SerializeIntPacked(IndexToWrite)
38 Иначе
40   Объявляет — uint32 ReadIndex;
41   Вызывает Ar.SerializeIntPacked(ReadIndex)
42   Если (References->IsValidIndex(ReadIndex))
44     Записывает в Obj значение (*References)[ReadIndex]
46   Иначе
48     Вызывает ensureMsgf(false, TEXT("UIrisObjectReferencePackageMap::SerializeObject, failed to read object reference index %u is out of bounds. Current ObjectReference num: %u"), ReadIndex, References->Num())
49     Возвращает false
53 Возвращает true
```

<a id="sym-1492205"></a>

## UIrisObjectReferencePackageMap::SerializeName

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 56 · function

```
bool UIrisObjectReferencePackageMap::SerializeName(FArchive & Ar,FName & InName)
```

AST · строки 56–99

```
58 Объявляет — using namespace UE::Net;
60 Объявляет — UE::Net::FIrisPackageMapExports* PackageMapExports = Ar.IsSaving() ? PackageMapExportsForWriting : PackageMapExportsForReading;
62 Если (!bEnableIrisPackageMapNameExports)
64   Возвращает Super::SerializeName(Ar, InName)
67 Если (!ensure(PackageMapExports))
69   Возвращает false
72 Объявляет — FIrisPackageMapExports::FNameArray* Names = &PackageMapExports->Names;
73 Если (Ar.IsSaving())
75   Объявляет — int32 Index;
76   Если (!Names->Find(InName, Index))
78     Записывает в Index значение Names->Add(InName)
80   Объявляет — uint32 IndexToWrite = static_cast<uint32>(Index);
81   Вызывает Ar.SerializeIntPacked(IndexToWrite)
83 Иначе
85   Объявляет — uint32 ReadIndex;
86   Вызывает Ar.SerializeIntPacked(ReadIndex)
87   Если (Names->IsValidIndex(ReadIndex))
89     Записывает в InName значение (*Names)[ReadIndex]
91   Иначе
93     Вызывает ensureMsgf(false, TEXT("UIrisObjectReferencePackageMap::SerializeName, failed to read name index %u is out of bounds. Current Name num: %u"), ReadIndex, Names->Num())
94     Возвращает false
98 Возвращает true
```

<a id="sym-1492206"></a>

## UIrisObjectReferencePackageMap::InitForRead

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 101 · function

```
void UIrisObjectReferencePackageMap::InitForRead(const UE::Net::FIrisPackageMapExports * InPackageMapExports,const UE::Net::FNetTokenResolveContext & InNetTokenResolveContext)
```

AST · строки 101–105

```
103 Записывает в PackageMapExportsForReading значение const_cast<UE::Net::FIrisPackageMapExports*>(InPackageMapExports)
104 Записывает в NetTokenResolveContext значение InNetTokenResolveContext
```

<a id="sym-1492207"></a>

## UIrisObjectReferencePackageMap::InitForWrite

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 107 · function

```
void UIrisObjectReferencePackageMap::InitForWrite(UE::Net::FIrisPackageMapExports * InPackageMapExports)
```

AST · строки 107–114

```
109 Записывает в PackageMapExportsForWriting значение InPackageMapExports
110 Если (ensureMsgf(PackageMapExportsForWriting, TEXT("UIrisObjectReferencePackageMap requires valid PackageMapExports to capture exports.")))
112   Вызывает PackageMapExportsForWriting->Reset()
```

<a id="sym-1492208"></a>

## UE::Net::FIrisObjectReferencePackageMapReadScope::FIrisObjectReferencePackageMapReadScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 119 · function

```
UE::Net::FIrisObjectReferencePackageMapReadScope::FIrisObjectReferencePackageMapReadScope(UIrisObjectReferencePackageMap * InPackageMap,const UE::Net::FIrisPackageMapExports * PackageMapExports,const UE::Net::FNetTokenResolveContext * NetTokenResolveContext)
```

AST · строки 119–126

```
120 Инициализирует — : PackageMap(InPackageMap)
122 Если (PackageMap)
124   Вызывает PackageMap->InitForRead(PackageMapExports, *NetTokenResolveContext)
```

<a id="sym-1492209"></a>

## UE::Net::FIrisObjectReferencePackageMapReadScope::~FIrisObjectReferencePackageMapReadScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 128 · function

```
UE::Net::FIrisObjectReferencePackageMapReadScope::~FIrisObjectReferencePackageMapReadScope()
```

AST · строки 128–134

```
130 Если (PackageMap)
132   Записывает в PackageMap->PackageMapExportsForReading значение nullptr
```

<a id="sym-1492210"></a>

## UE::Net::FIrisObjectReferencePackageMapWriteScope::FIrisObjectReferencePackageMapWriteScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 136 · function

```
UE::Net::FIrisObjectReferencePackageMapWriteScope::FIrisObjectReferencePackageMapWriteScope(UIrisObjectReferencePackageMap * InPackageMap,UE::Net::FIrisPackageMapExports * PackageMapExports)
```

AST · строки 136–153

```
137 Инициализирует — : PackageMap(InPackageMap)
139 Если (!PackageMap)
141   Завершает вызов без значения
144 Если (PackageMapExports && ensureMsgf(PackageMap->PackageMapExportsForReading != PackageMapExports, TEXT("FIrisObjectReferencePackageMapWriteScope cannot read and write from the same FIrisPackageMapExports as we are reading from.")))
146   Вызывает PackageMapExports->Reset()
147   Записывает в PackageMap->PackageMapExportsForWriting значение PackageMapExports
149 Иначе
151   Записывает в PackageMap->PackageMapExportsForWriting значение nullptr
```

<a id="sym-1492211"></a>

## UE::Net::FIrisObjectReferencePackageMapWriteScope::~FIrisObjectReferencePackageMapWriteScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisObjectReferencePackageMap.cpp, строка 155 · function

```
UE::Net::FIrisObjectReferencePackageMapWriteScope::~FIrisObjectReferencePackageMapWriteScope()
```

AST · строки 155–161

```
157 Если (PackageMap)
159   Записывает в PackageMap->PackageMapExportsForWriting значение nullptr
```

<a id="sym-1492212"></a>

## UE::Net::FIrisPackageMapExportsUtil::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 25 · function

```
void UE::Net::FIrisPackageMapExportsUtil::Serialize(FNetSerializationContext & Context,const QuantizedType & Value)
```

AST · строки 25–75

```
27 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
31 Вызывает UE_NET_TRACE_SCOPE(ObjectReferences, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
32 Объявляет — const uint32 NumReferences = Value.ObjectReferenceStorage.Num();
33 Если (Writer->WriteBool(NumReferences != 0))
35   Вызывает UE::Net::WritePackedUint32(Writer, NumReferences)
36   Объявляет — FObjectNetSerializerConfig ObjectSerializerConfig;
37   Перебор — for (const FObjectNetSerializerQuantizedReferenceStorage& Ref : MakeArrayView(Value.ObjectReferenceStorage.GetData(), NumReferences))
39     Объявляет — FNetSerializeArgs ObjectArgs;
40     Записывает в ObjectArgs.NetSerializerConfig значение &ObjectSerializerConfig
41     Записывает в ObjectArgs.Source значение NetSerializerValuePointer(&Ref)
43     Вызывает ObjectNetSerializer->Serialize(Context, ObjectArgs)
50 Вызывает UE_NET_TRACE_SCOPE(Names, *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
51 Объявляет — const uint32 NumNames = Value.NameStorage.Num();
52 Если (Writer->WriteBool(NumNames != 0))
54   Вызывает UE::Net::WritePackedUint32(Writer, NumNames)
55   Объявляет — FNetSerializerConfig NameSerializerConfig;
56   Перебор — for (const QuantizedType::FQuantizedName& QuantizedName : MakeArrayView(Value.NameStorage.GetData(), NumNames))
58     Объявляет — FNetSerializeArgs NameArgs;
59     Записывает в NameArgs.NetSerializerConfig значение &NameSerializerConfig
60     Записывает в NameArgs.Source значение NetSerializerValuePointer(&QuantizedName)
62     Вызывает NameNetSerializer->Serialize(Context, NameArgs)
68 Если (UE::Net::Private::FNetExportContext* ExportContext = Context.GetExportContext())
70   Перебор — for (const FNetToken& NetToken : MakeArrayView(Value.NetTokenStorage.GetData(), Value.NetTokenStorage.Num()))
72     Вызывает ExportContext->AddPendingExport(NetToken)
```

<a id="sym-1492213"></a>

## UE::Net::FIrisPackageMapExportsUtil::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 77 · function

```
void UE::Net::FIrisPackageMapExportsUtil::Deserialize(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 77–148

```
79 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
83 Вызывает UE_NET_TRACE_SCOPE(ObjectReferences, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
84 Объявляет — const bool bHasObjectReferences = Reader->ReadBool();
85 Если (bHasObjectReferences)
87   Объявляет — const uint32 NumReferences = UE::Net::ReadPackedUint32(Reader);
89   Если (NumReferences > MaxExports)
91     Вызывает UE_LOGF(LogIris, Error, "FIrisPackageMapExportsUtil::Received too many object reference exports %u > max:%u", NumReferences, MaxExports)
92     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
93     Завершает вызов без значения
96   Вызывает Value.ObjectReferenceStorage.AdjustSize(Context, NumReferences)
98   Объявляет — FObjectNetSerializerConfig ObjectSerializerConfig;
99   Перебор — for (FObjectNetSerializerQuantizedReferenceStorage& Ref : MakeArrayView(Value.ObjectReferenceStorage.GetData(), Value.ObjectReferenceStorage.Num()))
101     Объявляет — FNetDeserializeArgs ObjectArgs;
102     Записывает в ObjectArgs.NetSerializerConfig значение &ObjectSerializerConfig
103     Записывает в ObjectArgs.Target значение NetSerializerValuePointer(&Ref)
105     Вызывает ObjectNetSerializer->Deserialize(Context, ObjectArgs)
108 Иначе
110   Вызывает Value.ObjectReferenceStorage.Free(Context)
116 Вызывает UE_NET_TRACE_SCOPE(Names, *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
117 Объявляет — const bool bHasNames = Reader->ReadBool();
118 Если (bHasNames)
120   Объявляет — const uint32 NumNames = UE::Net::ReadPackedUint32(Reader);
122   Если (NumNames > MaxExports)
124     Вызывает UE_LOGF(LogIris, Error, "FIrisPackageMapExportsUtil::Received too many name exports %u > max:%u", NumNames, MaxExports)
125     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
126     Завершает вызов без значения
129   Вызывает Value.NameStorage.AdjustSize(Context, NumNames)
131   Объявляет — FNetSerializerConfig NameSerializerConfig;
132   Перебор — for (QuantizedType::FQuantizedName& QuantizedName : MakeArrayView(Value.NameStorage.GetData(), Value.NameStorage.Num()))
134     Объявляет — FNetDeserializeArgs NameArgs;
135     Записывает в NameArgs.NetSerializerConfig значение &NameSerializerConfig
136     Записывает в NameArgs.Target значение NetSerializerValuePointer(&QuantizedName)
138     Вызывает NameNetSerializer->Deserialize(Context, NameArgs)
141 Иначе
143   Вызывает Value.NameStorage.Free(Context)
147 Вызывает Value.NetTokenStorage.Free(Context)
```

<a id="sym-1492214"></a>

## UE::Net::FIrisPackageMapExportsUtil::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 150 · function

```
void UE::Net::FIrisPackageMapExportsUtil::Quantize(FNetSerializationContext & Context,const UE::Net::FIrisPackageMapExports & PackageMapExports,TArrayView<const UE::Net::FNetToken> NetTokensPendingExport,QuantizedType & Value)
```

AST · строки 150–206

```
154 Объявляет — const FIrisPackageMapExports::FObjectReferenceArray& ObjectReferences = PackageMapExports.References;
155 Объявляет — const uint32 NumObjectReferences = ObjectReferences.Num();
156 Вызывает Value.ObjectReferenceStorage.AdjustSize(Context, NumObjectReferences)
157 Если (NumObjectReferences > 0)
159   Объявляет — FObjectNetSerializerConfig ObjectNetSerializerConfig;
160   Объявляет — const TObjectPtr<UObject>* SourceReferences = ObjectReferences.GetData();
161   Объявляет — FObjectNetSerializerQuantizedReferenceStorage* TargetReferences = Value.ObjectReferenceStorage.GetData();
162   Цикл — for (uint32 ReferenceIndex = 0; ReferenceIndex < NumObjectReferences; ++ReferenceIndex)
164     Объявляет — FNetQuantizeArgs ObjectArgs;
165     Записывает в ObjectArgs.NetSerializerConfig значение &ObjectNetSerializerConfig
166     Записывает в ObjectArgs.Source значение NetSerializerValuePointer(SourceReferences + ReferenceIndex)
167     Записывает в ObjectArgs.Target значение NetSerializerValuePointer(TargetReferences + ReferenceIndex)
169     Вызывает ObjectNetSerializer->Quantize(Context, ObjectArgs)
176 Объявляет — const FIrisPackageMapExports::FNameArray& Names = PackageMapExports.Names;
177 Объявляет — const uint32 NumNames = Names.Num();
178 Вызывает Value.NameStorage.AdjustSize(Context, NumNames)
179 Если (NumNames > 0)
181   Объявляет — FNetSerializerConfig NameNetSerializerConfig;
182   Объявляет — const FName* SourceNames = Names.GetData();
183   Объявляет — QuantizedType::FQuantizedName* TargetNames = Value.NameStorage.GetData();
184   Цикл — for (uint32 ReferenceIndex = 0; ReferenceIndex < NumNames; ++ReferenceIndex)
186     Объявляет — FNetQuantizeArgs NameArgs;
187     Записывает в NameArgs.NetSerializerConfig значение &NameNetSerializerConfig
188     Записывает в NameArgs.Source значение NetSerializerValuePointer(SourceNames + ReferenceIndex)
189     Записывает в NameArgs.Target значение NetSerializerValuePointer(TargetNames + ReferenceIndex)
191     Вызывает NameNetSerializer->Quantize(Context, NameArgs)
198 Объявляет — const uint32 NumNetTokens = NetTokensPendingExport.Num();
199 Вызывает Value.NetTokenStorage.AdjustSize(Context, NumNetTokens)
200 Объявляет — FNetToken* TargetTokens = Value.NetTokenStorage.GetData();
201 Цикл — for (uint32 Index = 0; Index < NumNetTokens; ++Index)
203   Записывает в TargetTokens[Index] значение NetTokensPendingExport[Index]
```

<a id="sym-1492215"></a>

## UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 208 · function

```
void UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState(QuantizedType & Value)
```

AST · строки 208–218

```
210 Объявляет — FNetSerializationContext Context;
211 Объявляет — Private::FInternalNetSerializationContext InternalContext;
212 Вызывает Context.SetInternalContext(&InternalContext)
215 Вызывает Value.ObjectReferenceStorage.Free(Context)
216 Вызывает Value.NameStorage.Free(Context)
217 Вызывает Value.NetTokenStorage.Free(Context)
```

<a id="sym-1492216"></a>

## UE::Net::FIrisPackageMapExportsUtil::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 220 · function

```
void UE::Net::FIrisPackageMapExportsUtil::Dequantize(FNetSerializationContext & Context,const QuantizedType & Source,UE::Net::FIrisPackageMapExports & PackageMapExports)
```

AST · строки 220–268

```
224 Объявляет — UE::Net::FIrisPackageMapExports::FObjectReferenceArray& ObjectReferences = PackageMapExports.References;
225 Объявляет — const uint32 NumObjectReferences = Source.ObjectReferenceStorage.Num();
226 Если (NumObjectReferences > 0U)
228   Вызывает ObjectReferences.SetNumUninitialized(NumObjectReferences)
230   Объявляет — FObjectNetSerializerConfig ObjectNetSerializerConfig;
231   Объявляет — const FObjectNetSerializerQuantizedReferenceStorage* SourceReferences = Source.ObjectReferenceStorage.GetData();
232   Объявляет — TObjectPtr<UObject>* TargetReferences = ObjectReferences.GetData();
233   Цикл — for (uint32 ReferenceIndex = 0; ReferenceIndex < NumObjectReferences; ++ReferenceIndex)
235     Объявляет — FNetDequantizeArgs ObjectArgs;
236     Записывает в ObjectArgs.NetSerializerConfig значение &ObjectNetSerializerConfig
237     Записывает в ObjectArgs.Source значение NetSerializerValuePointer(SourceReferences + ReferenceIndex)
238     Записывает в ObjectArgs.Target значение NetSerializerValuePointer(TargetReferences + ReferenceIndex)
240     Вызывает ObjectNetSerializer->Dequantize(Context, ObjectArgs)
247 Объявляет — UE::Net::FIrisPackageMapExports::FNameArray& Names = PackageMapExports.Names;
249 Объявляет — const uint32 NumNames = Source.NameStorage.Num();
250 Если (NumNames > 0U)
252   Вызывает Names.SetNumUninitialized(NumNames)
254   Объявляет — FNetSerializerConfig NameNetSerializerConfig;
255   Объявляет — const QuantizedType::FQuantizedName* SourceNames = Source.NameStorage.GetData();
256   Объявляет — FName* TargetNames = Names.GetData();
257   Цикл — for (uint32 ReferenceIndex = 0; ReferenceIndex < NumNames; ++ReferenceIndex)
259     Объявляет — FNetDequantizeArgs NameArgs;
260     Записывает в NameArgs.NetSerializerConfig значение &NameNetSerializerConfig
261     Записывает в NameArgs.Source значение NetSerializerValuePointer(SourceNames + ReferenceIndex)
262     Записывает в NameArgs.Target значение NetSerializerValuePointer(TargetNames + ReferenceIndex)
264     Вызывает NameNetSerializer->Dequantize(Context, NameArgs)
```

<a id="sym-1492217"></a>

## UE::Net::FIrisPackageMapExportsUtil::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 270 · function

```
bool UE::Net::FIrisPackageMapExportsUtil::IsEqual(FNetSerializationContext & Context,const QuantizedType & Value0,const QuantizedType & Value1)
```

AST · строки 270–288

```
272 Если ((Value0.ObjectReferenceStorage.Num() != Value1.ObjectReferenceStorage.Num()) || (Value0.NameStorage.Num() != Value1.NameStorage.Num()) || (Value0.NetTokenStorage.Num() != Value1.NetTokenStorage.Num()))
274   Возвращает false
277 Если (Value0.ObjectReferenceStorage.Num() > 0 && FMemory::Memcmp(Value0.ObjectReferenceStorage.GetData(), Value1.ObjectReferenceStorage.GetData(), sizeof(FNetObjectReference) * Value0.ObjectReferenceStorage.Num()) != 0)
279   Возвращает false
282 Если (Value0.NameStorage.Num() > 0 && FMemory::Memcmp(Value0.NameStorage.GetData(), Value1.NameStorage.GetData(), sizeof(FName) * Value0.NameStorage.Num()) != 0)
284   Возвращает false
287 Возвращает true
```

<a id="sym-1492218"></a>

## UE::Net::FIrisPackageMapExportsUtil::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 290 · function

```
void UE::Net::FIrisPackageMapExportsUtil::CloneDynamicState(FNetSerializationContext & Context,QuantizedType & Target,const QuantizedType & Source)
```

AST · строки 290–295

```
292 Вызывает Target.ObjectReferenceStorage.Clone(Context, Source.ObjectReferenceStorage)
293 Вызывает Target.NameStorage.Clone(Context, Source.NameStorage)
294 Вызывает Target.NetTokenStorage.Clone(Context, Source.NetTokenStorage)
```

<a id="sym-1492219"></a>

## UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 297 · function

```
void UE::Net::FIrisPackageMapExportsUtil::FreeDynamicState(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 297–303

```
300 Вызывает Value.ObjectReferenceStorage.Free(Context)
301 Вызывает Value.NameStorage.Free(Context)
302 Вызывает Value.NetTokenStorage.Free(Context)
```

<a id="sym-1492220"></a>

## UE::Net::FIrisPackageMapExportsUtil::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 305 · function

```
void UE::Net::FIrisPackageMapExportsUtil::CollectNetReferences(FNetSerializationContext & Context,const QuantizedType & Value,const FNetSerializerChangeMaskParam & ChangeMaskInfo,FNetReferenceCollector & Collector)
```

AST · строки 305–314

```
307 Объявляет — const FNetReferenceInfo ReferenceInfo(FNetReferenceInfo::EResolveType::ResolveOnClient);
308 Перебор — for (const FObjectNetSerializerQuantizedReferenceStorage& Ref : MakeArrayView(Value.ObjectReferenceStorage.GetData(), Value.ObjectReferenceStorage.Num()))
310   Объявляет — const FQuantizedObjectReference& InternalReference = *reinterpret_cast<const FQuantizedObjectReference*>(&Ref.Storage);
312   Вызывает Collector.Add(ReferenceInfo, InternalReference, ChangeMaskInfo)
```

<a id="sym-1492221"></a>

## UE::Net::FIrisPackageMapExportsUtil::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/IrisPackageMapExportUtil.cpp, строка 316 · function

```
bool UE::Net::FIrisPackageMapExportsUtil::Validate(FNetSerializationContext & Context,const QuantizedType & SourceValue)
```

AST · строки 316–323

```
318 Если ((SourceValue.ObjectReferenceStorage.Num() > MaxExports) || (SourceValue.NameStorage.Num() > MaxExports))
320   Возвращает false
322 Возвращает true
```

<a id="sym-1492222"></a>

## UE::Net::FLastResortPropertyNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 56 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492235)

<a id="sym-1492223"></a>

## UE::Net::FLastResortPropertyNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 57 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492236)

<a id="sym-1492224"></a>

## UE::Net::FLastResortPropertyNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492237)

<a id="sym-1492225"></a>

## UE::Net::FLastResortPropertyNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 60 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492238)

<a id="sym-1492226"></a>

## UE::Net::FLastResortPropertyNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 62 · prototype

```
bool UE::Net::FLastResortPropertyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492239)

<a id="sym-1492227"></a>

## UE::Net::FLastResortPropertyNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 64 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492240)

<a id="sym-1492228"></a>

## UE::Net::FLastResortPropertyNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492241)

<a id="sym-1492229"></a>

## UE::Net::FLastResortPropertyNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 67 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492246)

<a id="sym-1492230"></a>

## UE::Net::FLastResortPropertyNetSerializer::FreeDynamicStateInternal

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 72 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::FreeDynamicStateInternal(FNetSerializationContext &,QuantizedType & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492242)

<a id="sym-1492231"></a>

## UE::Net::FLastResortPropertyNetSerializer::GrowDynamicStateInternal

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::GrowDynamicStateInternal(FNetSerializationContext &,QuantizedType & Value,uint32 NewBitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492243)

<a id="sym-1492232"></a>

## UE::Net::FLastResortPropertyNetSerializer::ShrinkDynamicStateInternal

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 74 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::ShrinkDynamicStateInternal(FNetSerializationContext &,QuantizedType & Value,uint32 NewBitCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1492233"></a>

## UE::Net::FLastResortPropertyNetSerializer::AdjustStorageSize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 75 · prototype

```
void UE::Net::FLastResortPropertyNetSerializer::AdjustStorageSize(FNetSerializationContext &,QuantizedType & Value,uint32 NewBitCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492244)

<a id="sym-1492234"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 77 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FLastResortPropertyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492235"></a>

## UE::Net::FLastResortPropertyNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 79 · function

```
void UE::Net::FLastResortPropertyNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 79–111

```
81 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
82 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
83 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
85 Если (Context.IsInitializingDefaultState())
88   Если (Config->bExcludeFromDefaultStateHash)
90     Завершает вызов без значения
94   Если (Value.QuantizedExports.NetTokenStorage.Num() > 0U)
96     Завершает вызов без значения
100 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(Config->Property.Get()->GetName(), *Writer, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
103 Вызывает FIrisPackageMapExportsUtil::Serialize(Context, Value.QuantizedExports)
106 Вызывает WritePackedUint32(Writer, Value.BitCount)
107 Если (Value.BitCount > 0)
109   Вызывает Writer->WriteBitStream(static_cast<uint32*>(Value.Storage), 0U, Value.BitCount)
```

<a id="sym-1492236"></a>

## UE::Net::FLastResortPropertyNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 113 · function

```
void UE::Net::FLastResortPropertyNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 113–145

```
116 Если (Context.IsInitializingDefaultState())
118   Завершает вызов без значения
121 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
122 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
123 Объявляет — const uint32 CurrentBitCount = Value.BitCount;
125 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
127 Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(Config->Property.Get()->GetName(), *Reader, Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
130 Вызывает FIrisPackageMapExportsUtil::Deserialize(Context, Value.QuantizedExports)
133 Объявляет — const uint32 NewBitCount = ReadPackedUint32(Reader);
134 Если (!ensureMsgf(NewBitCount <= Config->MaxQuantizedSizeBits, TEXT("FLastResortPropertyNetSerializer::Deserialize data size of %u bits exceeds maximum of %u bits for property %s."), NewBitCount, Config->MaxQuantizedSizeBits, *Config->Property.Get()->GetName()))
138   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
139   Завершает вызов без значения
142 Вызывает AdjustStorageSize(Context, Value, NewBitCount)
144 Вызывает Reader->ReadBitStream(static_cast<uint32*>(Value.Storage), NewBitCount)
```

<a id="sym-1492237"></a>

## UE::Net::FLastResortPropertyNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 147 · function

```
void UE::Net::FLastResortPropertyNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 147–196

```
149 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
150 Объявляет — const FProperty* Property = Config->Property.Get();
151 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
154 Объявляет — Private::FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
155 Объявляет — UIrisObjectReferencePackageMap* PackageMap = InternalContext ? InternalContext->PackageMap : nullptr;
158 Объявляет — UE::Net::FIrisPackageMapExports PackageMapExports;
159 Объявляет — UE::Net::FNetTokenExportContext::FNetTokenExports NetTokensPendingExport;
161 Если (PackageMap)
163   Вызывает PackageMap->InitForWrite(&PackageMapExports)
167 Объявляет — FNetBitWriter Archive(PackageMap, 8192);
168 Объявляет — FNetTokenExportScope NetTokenExportScope(Archive, Context.GetNetTokenStore(), NetTokensPendingExport);
169 Вызывает Property->NetSerializeItem(Archive, PackageMap, reinterpret_cast<void*>(Args.Source))
171 Объявляет — const uint64 BitCount = Archive.GetNumBits();
173 Если (!ensureMsgf(BitCount <= Config->MaxQuantizedSizeBits, TEXT("FLastResortPropertyNetSerializer::Quantize: data size of %llu bits exceeds maximum of %u bits for property %s."), BitCount, Config->MaxQuantizedSizeBits, *Config->Property.Get()->GetName()))
177   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
178   Завершает вызов без значения
181 Если (!ensureMsgf(!Archive.IsError(), TEXT("FLastResortPropertyNetSerializer::Quantize: NetBitWriter archive error in NetSerializeItem for property %s."), *Config->Property.Get()->GetName()))
183   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
184   Завершает вызов без значения
188 Вызывает FIrisPackageMapExportsUtil::Quantize(Context, PackageMapExports, NetTokensPendingExport, Value.QuantizedExports)
191 Вызывает AdjustStorageSize(Context, Value, static_cast<uint32>(BitCount))
192 Если (BitCount > 0)
194   Вызывает FMemory::Memcpy(Value.Storage, Archive.GetData(), (BitCount + 7U)/8U)
```

<a id="sym-1492238"></a>

## UE::Net::FLastResortPropertyNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 198 · function

```
void UE::Net::FLastResortPropertyNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 198–229

```
200 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
201 Объявляет — const FProperty* Property = Config->Property.Get();
203 Объявляет — QuantizedType& Source = *reinterpret_cast<QuantizedType*>(Args.Source);
206 Объявляет — Private::FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
207 Объявляет — UIrisObjectReferencePackageMap* PackageMap = InternalContext ? InternalContext->PackageMap : nullptr;
208 Объявляет — UE::Net::FIrisPackageMapExports PackageMapExports;
210 Вызывает FIrisPackageMapExportsUtil::Dequantize(Context, Source.QuantizedExports, PackageMapExports)
213 Объявляет — UE::Net::FNetTokenResolveContext ResolveContext;
214 Записывает в ResolveContext.RemoteNetTokenStoreState значение Context.GetRemoteNetTokenStoreState()
215 Записывает в ResolveContext.NetTokenStore значение Context.GetNetTokenStore()
217 Вызывает PackageMap->InitForRead(&PackageMapExports, ResolveContext)
220 Если (Source.BitCount)
222   Объявляет — FNetBitReader Archive(PackageMap, static_cast<uint8*>(Source.Storage), Source.BitCount);
223   Вызывает Property->NetSerializeItem(Archive, PackageMap, reinterpret_cast<void*>(Args.Target))
225 Иначе
227   Вызывает Property->ClearValue(reinterpret_cast<void*>(Args.Target))
```

<a id="sym-1492239"></a>

## UE::Net::FLastResortPropertyNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 231 · function

```
bool UE::Net::FLastResortPropertyNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 231–260

```
233 Если (Args.bStateIsQuantized)
235   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
236   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
237   Если ((Value0.BitCount != Value1.BitCount))
239     Возвращает false
242   Если (!FIrisPackageMapExportsUtil::IsEqual(Context, Value0.QuantizedExports, Value1.QuantizedExports))
244     Возвращает false
247   Объявляет — const bool bIsEqual = (Value0.BitCount == 0U) || FMemory::Memcmp(Value0.Storage, Value1.Storage, Align((Value0.BitCount + 7U)/8U, AllocationAlignment)) == 0;
248   Возвращает bIsEqual
250 Иначе
252   Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
253   Объявляет — const FProperty* Property = Config->Property.Get();
255   Объявляет — const void* Value0 = reinterpret_cast<const void*>(Args.Source0);
256   Объявляет — const void* Value1 = reinterpret_cast<const void*>(Args.Source1);
257   Объявляет — const bool bIsEqual = Property->Identical(Value0, Value1);
258   Возвращает bIsEqual
```

<a id="sym-1492240"></a>

## UE::Net::FLastResortPropertyNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 262 · function

```
void UE::Net::FLastResortPropertyNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 262–282

```
264 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
265 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
268 Вызывает FIrisPackageMapExportsUtil::CloneDynamicState(Context, Target.QuantizedExports, Source.QuantizedExports)
270 Объявляет — const uint16 ByteCount = static_cast<uint16>(Align((Source.BitCount + 7U)/8U, AllocationAlignment));
272 Объявляет — void* Storage = nullptr;
273 Если (ByteCount > 0)
275   Записывает в Storage значение Context.GetInternalContext()->Alloc(ByteCount, AllocationAlignment)
276   Вызывает FMemory::Memcpy(Storage, Source.Storage, ByteCount)
278 Записывает в Target.ByteCapacity значение ByteCount
279 Записывает в Target.BitCount значение Source.BitCount
280 Записывает в Target.Storage значение Storage
```

<a id="sym-1492241"></a>

## UE::Net::FLastResortPropertyNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 284 · function

```
void UE::Net::FLastResortPropertyNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 284–287

```
286 Возвращает FreeDynamicStateInternal(Context, *reinterpret_cast<QuantizedType*>(Args.Source))
```

<a id="sym-1492242"></a>

## UE::Net::FLastResortPropertyNetSerializer::FreeDynamicStateInternal

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 289 · function

```
void UE::Net::FLastResortPropertyNetSerializer::FreeDynamicStateInternal(FNetSerializationContext & Context,QuantizedType & Value)
```

AST · строки 289–301

```
294 Вызывает FIrisPackageMapExportsUtil::FreeDynamicState(Context, Value.QuantizedExports)
296 Вызывает Context.GetInternalContext()->Free(Value.Storage)
298 Записывает в Value.BitCount значение 0
299 Записывает в Value.ByteCapacity значение 0
300 Записывает в Value.Storage значение 0
```

<a id="sym-1492243"></a>

## UE::Net::FLastResortPropertyNetSerializer::GrowDynamicStateInternal

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 303 · function

```
void UE::Net::FLastResortPropertyNetSerializer::GrowDynamicStateInternal(FNetSerializationContext & Context,QuantizedType & Value,uint32 NewBitCount)
```

AST · строки 303–321

```
305 Вызывает checkSlow(NewBitCount > Value.BitCount)
307 Объявляет — const uint32 ByteCount = Align((NewBitCount + 7U)/8U, AllocationAlignment);
310 Вызывает Context.GetInternalContext()->Free(Value.Storage)
312 Объявляет — void* Storage = Context.GetInternalContext()->Alloc(ByteCount, AllocationAlignment);
315 Объявляет — const uint32 LastWordIndex = ByteCount/4U - 1U;
316 Записывает в static_cast<uint32*>(Storage)[LastWordIndex] значение 0U
318 Записывает в Value.ByteCapacity значение ByteCount
319 Записывает в Value.BitCount значение NewBitCount
320 Записывает в Value.Storage значение Storage
```

<a id="sym-1492244"></a>

## UE::Net::FLastResortPropertyNetSerializer::AdjustStorageSize

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 323 · function

```
void UE::Net::FLastResortPropertyNetSerializer::AdjustStorageSize(FNetSerializationContext & Context,QuantizedType & Value,uint32 NewBitCount)
```

AST · строки 323–344

```
325 Объявляет — const uint32 NewByteCapacity = Align((NewBitCount + 7U)/8U, AllocationAlignment);
326 Если (NewByteCapacity == 0)
329   Вызывает FreeDynamicStateInternal(Context, Value)
331 Иначе
331   Если (NewByteCapacity > Value.ByteCapacity)
333     Вызывает GrowDynamicStateInternal(Context, Value, NewBitCount)
336   Иначе
338     Записывает в Value.BitCount значение NewBitCount
341     Объявляет — const uint32 LastWordIndex = NewByteCapacity/4U - 1U;
342     Записывает в static_cast<uint32*>(Value.Storage)[LastWordIndex] значение 0U
```

<a id="sym-1492245"></a>

## UE::Net::InitLastResortPropertyNetSerializerConfigFromProperty

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 346 · function

```
bool UE::Net::InitLastResortPropertyNetSerializerConfigFromProperty(FLastResortPropertyNetSerializerConfig & OutConfig,const FProperty * Property)
```

AST · строки 346–350

```
348 Записывает в OutConfig.Property значение TFieldPath<FProperty>(const_cast<FProperty*>(Property))
349 Возвращает Property != nullptr
```

<a id="sym-1492246"></a>

## UE::Net::FLastResortPropertyNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/LastResortPropertyNetSerializer.cpp, строка 352 · function

```
void UE::Net::FLastResortPropertyNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 352–359

```
354 Объявляет — const ConfigType& Config = *static_cast<const ConfigType*>(Args.NetSerializerConfig);
355 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
356 Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<UE::Net::FNetReferenceCollector*>(Args.Collector);
358 Вызывает FIrisPackageMapExportsUtil::CollectNetReferences(Context, Value.QuantizedExports, Args.ChangeMaskInfo, Collector)
```

<a id="sym-1492247"></a>

## UE::Net::FNetBitStreamReader::FNetBitStreamReader

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 20 · function

```
UE::Net::FNetBitStreamReader::FNetBitStreamReader()
```

AST · строки 20–31

```
21 Инициализирует — : Buffer(nullptr) , BufferBitCapacity(0) , BufferBitStartOffset(0) , BufferBitPosition(0) , PendingWord(0) , OverflowBitCount(0) , bHasSubstream(0) , bIsSubstream(0) , bIsInvalid(0)
30 Пустое тело функции.
```

<a id="sym-1492248"></a>

## UE::Net::FNetBitStreamReader::~FNetBitStreamReader

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 33 · function

```
UE::Net::FNetBitStreamReader::~FNetBitStreamReader()
```

AST · строки 33–36

```
35 Вызывает UE_NETBITSTREAMREADER_CHECKF(!bHasSubstream, TEXT("FNetBitStreamReader is destroyed with active substream. "))
```

<a id="sym-1492249"></a>

## UE::Net::FNetBitStreamReader::InitBits

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 38 · function

```
void UE::Net::FNetBitStreamReader::InitBits(const void * InBuffer,uint32 BitCount)
```

AST · строки 38–52

```
40 Вызывает check(InBuffer != nullptr)
41 Вызывает checkf((UPTRINT(InBuffer) & 3) == 0, TEXT("Buffer needs to be 4-byte aligned."))
43 Вызывает UE_NETBITSTREAMREADER_CHECK(!bHasSubstream && !bIsSubstream)
45 Записывает в Buffer значение static_cast<const uint32*>(InBuffer)
46 Записывает в BufferBitCapacity значение BitCount
47 Записывает в BufferBitPosition значение 0
48 Если (BitCount > 0)
50   Записывает в PendingWord значение INTEL_ORDER32(Buffer[0])
```

<a id="sym-1492250"></a>

## UE::Net::FNetBitStreamReader::ReadBits

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 54 · function

```
uint32 UE::Net::FNetBitStreamReader::ReadBits(uint32 BitCount)
```

AST · строки 54–99

```
57 Вызывает UE_NETBITSTREAMREADER_CHECK((!bIsInvalid) & (!bHasSubstream))
59 Если (OverflowBitCount != 0)
61   Возвращает 0U
64 Если (BufferBitCapacity - BufferBitPosition < BitCount)
66   Записывает в OverflowBitCount значение BitCount - (BufferBitCapacity - BufferBitPosition)
67   Возвращает 0U
70 Объявляет — const uint32 CurrentBufferBitPosition = BufferBitPosition;
71 Объявляет — const uint32 BitCountUsedInWord = BufferBitPosition & 31;
72 Объявляет — const uint32 BitCountLeftInWord = 32 - (BufferBitPosition & 31);
74 Обновляет BufferBitPosition операцией += с BitCount
77 Если (BitCountLeftInWord > BitCount)
79   Объявляет — const uint32 PendingWordMask = ((1U << BitCount) - 1U);
80   Объявляет — const uint32 Value = (PendingWord >> BitCountUsedInWord) & PendingWordMask;
81   Возвращает Value
83 Иначе
85   Объявляет — uint32 Value = PendingWord >> BitCountUsedInWord;
86   Если ((BufferBitPosition & ~31U) < BufferBitCapacity)
89     Объявляет — const uint32 BitCountToRead = BitCount - BitCountLeftInWord;
90     Объявляет — const uint32 Word = INTEL_ORDER32(Buffer[BufferBitPosition >> 5U]);
91     Объявляет — const uint32 WordMask = (1U << BitCountToRead) - 1U;
93     Записывает в Value значение ((Word & WordMask) << (BitCountLeftInWord & 31)) | Value
94     Записывает в PendingWord значение Word
97   Возвращает Value
```

<a id="sym-1492251"></a>

## UE::Net::FNetBitStreamReader::ReadBitStream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 101 · function

```
void UE::Net::FNetBitStreamReader::ReadBitStream(uint32 * InDst,uint32 BitCount)
```

AST с фрагментами · строки 101–174

```
104 Вызывает UE_NETBITSTREAMREADER_CHECK((!bIsInvalid) & (!bHasSubstream))
106 Если (OverflowBitCount != 0)
108   Завершает вызов без значения
111 Если (BufferBitCapacity - BufferBitPosition < BitCount)
113   Записывает в OverflowBitCount значение BitCount - (BufferBitCapacity - BufferBitPosition)
114   Завершает вызов без значения
117 Объявляет — uint32 CurSrcBit = BufferBitPosition;
118 Объявляет — const uint32* RESTRICT Src = Buffer;
119 Операция — uint32* RESTRICT Dst = InDst
120 Объявляет — uint32 DstWordOffset = 0;
121 Объявляет — uint32 BitCountToCopy = BitCount;
124 Обновляет BufferBitPosition операцией += с BitCount
126 Если (BufferBitPosition < BufferBitCapacity)
128   Записывает в PendingWord значение INTEL_ORDER32(Src[BufferBitPosition >> 5U])
132 Если (BitCountToCopy >= 32U)
135   Если ((CurSrcBit & 7) == 0)
137     Объявляет — const uint32 WordCountToCopy = BitCountToCopy >> 5U;
138     Вызывает FPlatformMemory::Memcpy(Dst, reinterpret_cast<const uint8*>(Src) + (CurSrcBit >> 3U), WordCountToCopy*sizeof(uint32))
139     Обновляет DstWordOffset операцией += с WordCountToCopy
141   Иначе
145     Объявляет — const uint32 PrevWordShift = CurSrcBit & 31U;
146     Объявляет — const uint32 NextWordShift = (32U - CurSrcBit) & 31U;
149     Объявляет — uint32 SrcWordOffset = CurSrcBit >> 5U;
150     Объявляет — uint32 PrevWord = INTEL_ORDER32(Src[SrcWordOffset]);
151     Операция — ++SrcWordOffset
152     Цикл — for (uint32 WordIt = 0, WordEndIt = (BitCountToCopy >> 5U); WordIt != WordEndIt; ++WordIt, ++SrcWordOffset, ++DstWordOffset)
154       Объявляет — const uint32 NextWord = INTEL_ORDER32(Src[SrcWordOffset]);
155       Объявляет — const uint32 Word = (NextWord << NextWordShift) | (PrevWord >> PrevWordShift);
156       Записывает в Dst[DstWordOffset] значение INTEL_ORDER32(Word)
157       Записывает в PrevWord значение NextWord
161   Объявляет — const uint32 BitCountCopied = (BitCountToCopy & ~31U);
162   Обновляет CurSrcBit операцией += с BitCountCopied
163   Обновляет BitCountToCopy операцией &= с 31U
166 Если (BitCountToCopy)
168   Объявляет — const uint32 Word = INTEL_ORDER32(Dst[DstWordOffset]);
169   Объявляет — const uint32 SrcWord = BitStreamUtils::GetBits(Src, CurSrcBit, BitCountToCopy);
170   Объявляет — const uint32 SrcMask = (1U << BitCountToCopy) - 1U;
171   Объявляет — const uint32 DstWord = (Word & ~SrcMask) | (SrcWord & SrcMask);
172   Записывает в Dst[DstWordOffset] значение INTEL_ORDER32(DstWord)
```

<a id="sym-1492252"></a>

## UE::Net::FNetBitStreamReader::Seek

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 176 · function

```
void UE::Net::FNetBitStreamReader::Seek(uint32 BitPosition)
```

AST · строки 176–195

```
178 Вызывает UE_NETBITSTREAMREADER_CHECK((!bIsInvalid) & (!bHasSubstream))
180 Объявляет — const uint32 AdjustedBitPosition = BitPosition + BufferBitStartOffset;
182 Если ((AdjustedBitPosition > BufferBitCapacity) | (AdjustedBitPosition < BitPosition))
184   Записывает в OverflowBitCount значение FPlatformMath::Max(AdjustedBitPosition, BufferBitCapacity + 1U) - BufferBitCapacity
185   Завершает вызов без значения
188 Записывает в OverflowBitCount значение 0
190 Записывает в BufferBitPosition значение AdjustedBitPosition
191 Если ((BufferBitPosition & ~31U) < BufferBitCapacity)
193   Записывает в PendingWord значение INTEL_ORDER32(Buffer[BufferBitPosition >> 5U])
```

<a id="sym-1492253"></a>

## UE::Net::FNetBitStreamReader::DoOverflow

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 197 · function

```
void UE::Net::FNetBitStreamReader::DoOverflow()
```

AST · строки 197–203

```
199 Если (OverflowBitCount == 0)
201   Вызывает Seek(BufferBitCapacity + 1)
```

<a id="sym-1492254"></a>

## UE::Net::FNetBitStreamReader::CreateSubstream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 205 · function

```
FNetBitStreamReader UE::Net::FNetBitStreamReader::CreateSubstream(uint32 MaxBitCount)
```

AST · строки 205–233

```
207 Вызывает UE_NETBITSTREAMREADER_CHECK((!bIsInvalid) & (!bHasSubstream))
210 Объявляет — FNetBitStreamReader Substream = *this;
211 Записывает в Substream.BufferBitStartOffset значение BufferBitPosition
212 Записывает в Substream.bHasSubstream значение 0
213 Записывает в Substream.bIsSubstream значение 1
215 Записывает в bHasSubstream значение 1
221 Если (OverflowBitCount)
223   Записывает в Substream.BufferBitCapacity значение Substream.BufferBitStartOffset
225   Записывает в Substream.OverflowBitCount значение OverflowBitCount
227 Иначе
229   Записывает в Substream.BufferBitCapacity значение BufferBitPosition + FPlatformMath::Min(MaxBitCount, BufferBitCapacity - BufferBitPosition)
232 Возвращает Substream
```

<a id="sym-1492255"></a>

## UE::Net::FNetBitStreamReader::CommitSubstream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 235 · function

```
void UE::Net::FNetBitStreamReader::CommitSubstream(FNetBitStreamReader & Substream)
```

AST · строки 235–254

```
238 Если (!ensure(bHasSubstream & (!Substream.bHasSubstream) & (!bIsInvalid) & (!Substream.bIsInvalid) & (Buffer == Substream.Buffer) & (BufferBitPosition == Substream.BufferBitStartOffset)))
240   Завершает вызов без значения
243 Если (!Substream.IsOverflown())
245   Записывает в BufferBitPosition значение Substream.BufferBitPosition
246   Если ((Substream.BufferBitPosition & ~31U) < BufferBitCapacity)
248     Записывает в PendingWord значение INTEL_ORDER32(Buffer[Substream.BufferBitPosition >> 5U])
252 Записывает в bHasSubstream значение 0
253 Записывает в Substream.bIsInvalid значение 1
```

<a id="sym-1492256"></a>

## UE::Net::FNetBitStreamReader::DiscardSubstream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamReader.cpp, строка 256 · function

```
void UE::Net::FNetBitStreamReader::DiscardSubstream(FNetBitStreamReader & Substream)
```

AST · строки 256–266

```
259 Если (!ensure(bHasSubstream & (!Substream.bHasSubstream) & (!bIsInvalid) & (!Substream.bIsInvalid) & (Buffer == Substream.Buffer) & (BufferBitPosition == Substream.BufferBitStartOffset)))
261   Завершает вызов без значения
264 Записывает в bHasSubstream значение 0
265 Записывает в Substream.bIsInvalid значение 1
```

<a id="sym-1492257"></a>

## UE::Net::ContainsASCIIOnly

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 21 · function

```
bool UE::Net::ContainsASCIIOnly(FStringView StringView)
```

AST · строки 21–30

```
23 Возвращает Algo::AllOf( StringView, [](FStringView::ElementType Char) -> bool { return (Char & static_cast<FStringView::ElementType>(0x7FU)) == Char; } )
```

<a id="sym-1492258"></a>

## UE::Net::ContainsASCIIOnly::__anon71cc09320102

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 26 · function

```
bool UE::Net::ContainsASCIIOnly::__anon71cc09320102(FStringView::ElementType Char)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Возвращает (Char & static_cast<FStringView::ElementType>(0x7FU)) == Char
```

<a id="sym-1492259"></a>

## UE::Net::WritePackedUint64

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 32 · function

```
void UE::Net::WritePackedUint64(FNetBitStreamWriter * Writer,uint64 Value)
```

AST · строки 32–49

```
35 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value | 1U);
36 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U) / 8U;
37 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded * 8U;
39 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 3U)
40 Если (BitCountToWrite <= 32U)
42   Вызывает Writer->WriteBits(Value & 0xFFFFFFFFU, BitCountToWrite)
44 Иначе
46   Вызывает Writer->WriteBits(Value & 0xFFFFFFFFU, 32U)
47   Вызывает Writer->WriteBits(static_cast<uint32>(Value >> 32U), BitCountToWrite - 32U)
```

<a id="sym-1492260"></a>

## UE::Net::ReadPackedUint64

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 51 · function

```
uint64 UE::Net::ReadPackedUint64(FNetBitStreamReader * Reader)
```

AST · строки 51–67

```
53 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(3U) + 1U;
54 Объявляет — const uint32 BitCountToRead = ByteCountToRead * 8U;
56 Если (BitCountToRead <= 32)
58   Объявляет — const uint64 Value = Reader->ReadBits(BitCountToRead);
59   Возвращает Value
61 Иначе
63   Объявляет — uint64 Value = Reader->ReadBits(32U);
64   Обновляет Value операцией |= с (static_cast<uint64>(Reader->ReadBits(BitCountToRead - 32U)) << 32U)
65   Возвращает Value
```

<a id="sym-1492261"></a>

## UE::Net::WritePackedInt64

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 69 · function

```
void UE::Net::WritePackedInt64(FNetBitStreamWriter * Writer,int64 Value)
```

AST · строки 69–86

```
71 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value);
72 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U) / 8U;
73 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded * 8U;
75 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 3U)
76 Если (BitCountToWrite <= 32U)
78   Вызывает Writer->WriteBits(static_cast<uint64>(Value) & 0xFFFFFFFFU, BitCountToWrite)
80 Иначе
82   Объявляет — const uint64 UnsignedValue = static_cast<uint64>(Value);
83   Вызывает Writer->WriteBits(UnsignedValue & 0xFFFFFFFFU, 32U)
84   Вызывает Writer->WriteBits(static_cast<uint32>(UnsignedValue >> 32U), BitCountToWrite - 32U)
```

<a id="sym-1492262"></a>

## UE::Net::ReadPackedInt64

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 88 · function

```
int64 UE::Net::ReadPackedInt64(FNetBitStreamReader * Reader)
```

AST · строки 88–109

```
90 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(3U) + 1U;
91 Объявляет — const uint32 BitCountToRead = ByteCountToRead * 8U;
93 Объявляет — uint64 UnsignedValue;
94 Если (BitCountToRead <= 32U)
96   Записывает в UnsignedValue значение Reader->ReadBits(BitCountToRead)
98 Иначе
100   Записывает в UnsignedValue значение Reader->ReadBits(32U)
101   Обновляет UnsignedValue операцией |= с (static_cast<uint64>(Reader->ReadBits(BitCountToRead - 32U)) << 32U)
105 Объявляет — const uint64 Mask = 1ULL << (BitCountToRead - 1U);
106 Записывает в UnsignedValue значение (UnsignedValue ^ Mask) - Mask
107 Объявляет — const int64 Value = static_cast<int64>(UnsignedValue);
108 Возвращает Value
```

<a id="sym-1492263"></a>

## UE::Net::WritePackedUint32

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 111 · function

```
void UE::Net::WritePackedUint32(FNetBitStreamWriter * Writer,uint32 Value)
```

AST · строки 111–120

```
114 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value | 1U);
115 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U) / 8U;
116 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded * 8U;
118 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 2U)
119 Вызывает Writer->WriteBits(Value, BitCountToWrite)
```

<a id="sym-1492264"></a>

## UE::Net::ReadPackedUint32

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 122 · function

```
uint32 UE::Net::ReadPackedUint32(FNetBitStreamReader * Reader)
```

AST · строки 122–129

```
124 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(2U) + 1U;
125 Объявляет — const uint32 BitCountToRead = ByteCountToRead * 8U;
127 Объявляет — const uint32 Value = Reader->ReadBits(BitCountToRead);
128 Возвращает Value
```

<a id="sym-1492265"></a>

## UE::Net::WritePackedInt32

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 131 · function

```
void UE::Net::WritePackedInt32(FNetBitStreamWriter * Writer,int32 Value)
```

AST · строки 131–139

```
133 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value);
134 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U)/8U;
135 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded*8U;
137 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 2U)
138 Вызывает Writer->WriteBits(Value, BitCountToWrite)
```

<a id="sym-1492266"></a>

## UE::Net::ReadPackedInt32

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 141 · function

```
int32 UE::Net::ReadPackedInt32(FNetBitStreamReader * Reader)
```

AST · строки 141–152

```
143 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(2U) + 1U;
144 Объявляет — const uint32 BitCountToRead = ByteCountToRead*8U;
146 Объявляет — uint32 UnsignedValue = Reader->ReadBits(BitCountToRead);
148 Объявляет — const uint32 Mask = 1U << (BitCountToRead - 1U);
149 Записывает в UnsignedValue значение (UnsignedValue ^ Mask) - Mask
150 Объявляет — const int32 Value = static_cast<int32>(UnsignedValue);
151 Возвращает Value
```

<a id="sym-1492267"></a>

## UE::Net::WritePackedUint16

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 154 · function

```
void UE::Net::WritePackedUint16(FNetBitStreamWriter * Writer,uint16 Value)
```

AST · строки 154–163

```
157 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value | 1U);
158 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U) / 8U;
159 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded * 8U;
161 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 1U)
162 Вызывает Writer->WriteBits(Value, BitCountToWrite)
```

<a id="sym-1492268"></a>

## UE::Net::ReadPackedUint16

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 165 · function

```
uint16 UE::Net::ReadPackedUint16(FNetBitStreamReader * Reader)
```

AST · строки 165–172

```
167 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(1U) + 1U;
168 Объявляет — const uint32 BitCountToRead = ByteCountToRead * 8U;
170 Объявляет — const uint16 Value = static_cast<uint16>(Reader->ReadBits(BitCountToRead));
171 Возвращает Value
```

<a id="sym-1492269"></a>

## UE::Net::WriteString

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 174 · function

```
void UE::Net::WriteString(FNetBitStreamWriter * Writer,FStringView StringView)
```

AST · строки 174–227

```
176 Операция — using Codec = Private::FStringNetSerializerUtils::TStringCodec<TCHAR>;
177 Объявляет — constexpr uint32 SizeAlignment = 4;
179 Объявляет — const uint32 StringViewLength = StringView.Len();
180 Если (StringViewLength > 65535)
182   Вызывает UE_LOGF(LogSerialization, Error, "String to write is too long.")
183   Вызывает Writer->WriteBool(false)
184   Вызывает WritePackedUint16(Writer, 0)
185   Завершает вызов без значения
188 Объявляет — constexpr uint32 StackAllocatedBufferSize = 1024;
189 Объявляет — TArray<uint8, TInlineAllocator<StackAllocatedBufferSize>> EncodingBuffer;
190 Объявляет — const bool bIsEncoded = !ContainsASCIIOnly(StringView);
191 Если (Writer->WriteBool(bIsEncoded))
193   Если (Writer->IsOverflown())
195     Завершает вызов без значения
198   Объявляет — const uint32 SafeEncodedLength = Codec::GetSafeEncodedBufferLength(StringViewLength);
199   Вызывает EncodingBuffer.SetNumUninitialized(Align(SafeEncodedLength, SizeAlignment))
201   Объявляет — uint32 OutEncodedLength = 0;
202   Объявляет — const bool bEncodingSuccess = Codec::Encode(EncodingBuffer.GetData(), EncodingBuffer.Num(), StringView.GetData(), StringView.Len(), OutEncodedLength);
204   Если (!bEncodingSuccess || OutEncodedLength > 65535U)
206     Вызывает UE_LOGF(LogSerialization, Error, "String to write is invalid or too long.")
207     Вызывает Writer->WriteBits(0, 16)
208     Завершает вызов без значения
211   Вызывает WritePackedUint16(Writer, static_cast<uint16>(OutEncodedLength))
212   Вызывает Writer->WriteBitStream(reinterpret_cast<uint32*>(EncodingBuffer.GetData()), 0U, OutEncodedLength*8U)
214 Иначе
216   Вызывает WritePackedUint16(Writer, static_cast<uint16>(StringViewLength))
217   Если (Writer->IsOverflown())
219     Завершает вызов без значения
222   Перебор — for (TCHAR Char : StringView)
224     Вызывает Writer->WriteBits(static_cast<uint32>(Char) & 0x7FU, 7)
```

<a id="sym-1492270"></a>

## UE::Net::WriteString

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 229 · function

```
void UE::Net::WriteString(FNetBitStreamWriter * Writer,const FString & String)
```

AST · строки 229–232

```
231 Возвращает WriteString(Writer, FStringView(String))
```

<a id="sym-1492271"></a>

## UE::Net::ReadString

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 234 · function

```
void UE::Net::ReadString(FNetBitStreamReader * Reader,FString & OutString)
```

AST · строки 234–296

```
236 Операция — using Codec = Private::FStringNetSerializerUtils::TStringCodec<TCHAR>;
237 Объявляет — constexpr uint32 SizeAlignment = 4;
238 Объявляет — constexpr uint32 StackAllocatedBufferSize = 1024;
240 Объявляет — const bool bIsEncoded = Reader->ReadBool();
241 Объявляет — const uint32 Length = ReadPackedUint16(Reader);
243 Если (Reader->IsOverflown())
245   Завершает вызов без значения
248 Если (bIsEncoded)
250   Объявляет — TArray<uint8, TInlineAllocator<StackAllocatedBufferSize>> EncodedBuffer;
251   Вызывает EncodedBuffer.SetNumUninitialized(Align(Length + 1, SizeAlignment))
254   Вызывает Reader->ReadBitStream(reinterpret_cast<uint32*>(EncodedBuffer.GetData()), Length*8U)
255   Записывает в EncodedBuffer[Length] значение 0
257   Если (Reader->IsOverflown())
259     Завершает вызов без значения
262   Если (!Codec::IsValidEncoding(EncodedBuffer.GetData(), Length))
264     Вызывает UE_LOGF(LogSerialization, Error, "Received invalid encoded string.")
265     Вызывает Reader->DoOverflow()
266     Завершает вызов без значения
269   Объявляет — const uint32 SafeDestLength = Codec::GetSafeDecodedBufferLength(Length + 1);
270   Вызывает OutString.GetCharArray().Reserve(SafeDestLength)
272   Объявляет — uint32 ConvertedLength = 0;
273   Если (!Codec::Decode(OutString.GetCharArray().GetData(), SafeDestLength, EncodedBuffer.GetData(), Length + 1, ConvertedLength))
275     Вызывает UE_LOGF(LogSerialization, Error, "Received invalid encoded string.")
276     Вызывает Reader->DoOverflow()
277     Завершает вызов без значения
280   Вызывает OutString.GetCharArray().SetNumUninitialized(ConvertedLength, EAllowShrinking::No)
282 Иначе
284   Вызывает OutString.Reset(Length)
285   Цикл — for (uint32 Index = 0; Index < Length; ++Index)
287     Вызывает OutString.AppendChar(static_cast<FString::ElementType>(Reader->ReadBits(7)))
290   Если (Reader->IsOverflown())
292     Вызывает UE_LOGF(LogSerialization, Error, "Received truncated ASCII string.")
293     Завершает вызов без значения
```

<a id="sym-1492272"></a>

## UE::Net::WriteVector

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 298 · function

```
void UE::Net::WriteVector(FNetBitStreamWriter * Writer,const FVector & Vector)
```

AST · строки 298–319

```
300 Объявляет — FNetSerializationContext Context(Writer);
302 Объявляет — const FNetSerializer& Serializer = UE_NET_GET_SERIALIZER(FVectorNetSerializer);
304 Объявляет — alignas(16) uint8 QuantizedState[32] = {};
305 Вызывает checkSlow(sizeof(QuantizedState) >= Serializer.QuantizedTypeSize)
307 Объявляет — FNetQuantizeArgs QuantizeArgs;
308 Записывает в QuantizeArgs.Version значение Serializer.Version
309 Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&Vector)
310 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&QuantizedState[0])
311 Записывает в QuantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
312 Вызывает Serializer.Quantize(Context, QuantizeArgs)
314 Объявляет — FNetSerializeArgs SerializeArgs;
315 Записывает в SerializeArgs.Version значение Serializer.Version
316 Записывает в SerializeArgs.Source значение QuantizeArgs.Target
317 Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
318 Вызывает Serializer.Serialize(Context, SerializeArgs)
```

<a id="sym-1492273"></a>

## UE::Net::ReadVector

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 321 · function

```
void UE::Net::ReadVector(FNetBitStreamReader * Reader,FVector & Vector)
```

AST · строки 321–342

```
323 Объявляет — FNetSerializationContext Context(Reader);
325 Объявляет — const FNetSerializer& Serializer = UE_NET_GET_SERIALIZER(FVectorNetSerializer);
327 Объявляет — alignas(16) uint8 QuantizedState[32] = {};
328 Вызывает checkSlow(sizeof(QuantizedState) >= Serializer.QuantizedTypeSize)
330 Объявляет — FNetDeserializeArgs DeserializeArgs;
331 Записывает в DeserializeArgs.Version значение Serializer.Version
332 Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&QuantizedState[0])
333 Записывает в DeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
334 Вызывает Serializer.Deserialize(Context, DeserializeArgs)
336 Объявляет — FNetDequantizeArgs DequantizeArgs;
337 Записывает в DequantizeArgs.Version значение Serializer.Version
338 Записывает в DequantizeArgs.Source значение DeserializeArgs.Target
339 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&Vector)
340 Записывает в DequantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
341 Вызывает Serializer.Dequantize(Context, DequantizeArgs)
```

<a id="sym-1492274"></a>

## UE::Net::WriteVector

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 344 · function

```
void UE::Net::WriteVector(FNetBitStreamWriter * Writer,const FVector & Vector,const FVector & DefaultValue,float Epsilon)
```

AST · строки 344–353

```
346 Объявляет — FNetSerializationContext Context(Writer);
348 Если (Writer->WriteBool(!Vector.Equals(DefaultValue, Epsilon)))
351   Вызывает WriteVector(Writer, Vector)
```

<a id="sym-1492275"></a>

## UE::Net::ReadVector

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 355 · function

```
void UE::Net::ReadVector(FNetBitStreamReader * Reader,FVector & OutVector,const FVector & DefaultValue)
```

AST · строки 355–365

```
357 Если (Reader->ReadBool())
359   Вызывает ReadVector(Reader, OutVector)
361 Иначе
363   Записывает в OutVector значение DefaultValue
```

<a id="sym-1492276"></a>

## UE::Net::WriteRotator

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 367 · function

```
void UE::Net::WriteRotator(FNetBitStreamWriter * Writer,const FRotator & Rotator)
```

AST · строки 367–388

```
369 Объявляет — FNetSerializationContext Context(Writer);
371 Объявляет — const FNetSerializer& Serializer = UE_NET_GET_SERIALIZER(FRotatorNetSerializer);
373 Объявляет — alignas(16) uint8 QuantizedState[16] = {};
374 Вызывает checkSlow(sizeof(QuantizedState) >= Serializer.QuantizedTypeSize)
376 Объявляет — FNetQuantizeArgs QuantizeArgs;
377 Записывает в QuantizeArgs.Version значение Serializer.Version
378 Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&Rotator)
379 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&QuantizedState[0])
380 Записывает в QuantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
381 Вызывает Serializer.Quantize(Context, QuantizeArgs)
383 Объявляет — FNetSerializeArgs SerializeArgs;
384 Записывает в SerializeArgs.Version значение Serializer.Version
385 Записывает в SerializeArgs.Source значение QuantizeArgs.Target
386 Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
387 Вызывает Serializer.Serialize(Context, SerializeArgs)
```

<a id="sym-1492277"></a>

## UE::Net::ReadRotator

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 390 · function

```
void UE::Net::ReadRotator(FNetBitStreamReader * Reader,FRotator & Rotator)
```

AST · строки 390–411

```
392 Объявляет — FNetSerializationContext Context(Reader);
394 Объявляет — const FNetSerializer& Serializer = UE_NET_GET_SERIALIZER(FRotatorNetSerializer);
396 Объявляет — alignas(16) uint8 QuantizedState[16] = {};
397 Вызывает checkSlow(sizeof(QuantizedState) >= Serializer.QuantizedTypeSize)
399 Объявляет — FNetDeserializeArgs DeserializeArgs;
400 Записывает в DeserializeArgs.Version значение Serializer.Version
401 Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&QuantizedState[0])
402 Записывает в DeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
403 Вызывает Serializer.Deserialize(Context, DeserializeArgs)
405 Объявляет — FNetDequantizeArgs DequantizeArgs;
406 Записывает в DequantizeArgs.Version значение Serializer.Version
407 Записывает в DequantizeArgs.Source значение DeserializeArgs.Target
408 Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&Rotator)
409 Записывает в DequantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
410 Вызывает Serializer.Dequantize(Context, DequantizeArgs)
```

<a id="sym-1492278"></a>

## UE::Net::WriteRotator

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 413 · function

```
void UE::Net::WriteRotator(FNetBitStreamWriter * Writer,const FRotator & Rotator,const FRotator & DefaultValue,float Epsilon)
```

AST · строки 413–422

```
415 Объявляет — FNetSerializationContext Context(Writer);
417 Если (Writer->WriteBool(!Rotator.Equals(DefaultValue, Epsilon)))
420   Вызывает WriteRotator(Writer, Rotator)
```

<a id="sym-1492279"></a>

## UE::Net::ReadRotator

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 424 · function

```
void UE::Net::ReadRotator(FNetBitStreamReader * Reader,FRotator & OutRotator,const FRotator & DefaultValue)
```

AST · строки 424–434

```
426 Если (Reader->ReadBool())
428   Вызывает ReadRotator(Reader, OutRotator)
430 Иначе
432   Записывает в OutRotator значение DefaultValue
```

<a id="sym-1492280"></a>

## UE::Net::Private::WriteSparseUint32UsingByteMask

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 452 · function

```
void UE::Net::Private::WriteSparseUint32UsingByteMask(FNetBitStreamWriter * Writer,uint32 Value,uint32 BitCount=32U)
```

AST · строки 452–480

```
454 Вызывает checkSlow((Value & ~(~uint32(0) >> (uint32(-int32(BitCount)) & (31U)))) == 0U)
456 Объявляет — uint32 Mask = 0U;
457 Объявляет — uint32 ValueToWrite = 0U;
458 Объявляет — uint32 ValueBitsToWrite = 0U;
459 Объявляет — int32 RemainingBits = BitCount;
460 Объявляет — uint32 CurrentMaskBit = 1U;
462 Цикл с условием — while (RemainingBits > 0)
464   Если (const uint32 CurrentByte = Value & 0xffU)
466     Обновляет Mask операцией |= с CurrentMaskBit
467     Обновляет ValueToWrite операцией |= с CurrentByte << ValueBitsToWrite
468     Обновляет ValueBitsToWrite операцией += с FMath::Min(8U, (uint32)RemainingBits)
470   Обновляет RemainingBits операцией -= с 8
471   Обновляет Value операцией >>= с 8U
472   Обновляет CurrentMaskBit операцией += с CurrentMaskBit
476 Объявляет — const uint32 NumMaskBits = (BitCount + 7U) / 8U;
477 Вызывает Writer->WriteBits(Mask, NumMaskBits)
479 Вызывает Writer->WriteBits(ValueToWrite, ValueBitsToWrite)
```

<a id="sym-1492281"></a>

## UE::Net::Private::ReadSparseUint32UsingByteMask

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 482 · function

```
uint32 UE::Net::Private::ReadSparseUint32UsingByteMask(FNetBitStreamReader * Reader,uint32 BitCount=32U)
```

AST · строки 482–514

```
484 Объявляет — const uint32 NumMaskBits = (BitCount + 7U) / 8U;
485 Объявляет — const uint32 HighestBitMask = 1U << (NumMaskBits - 1U);
488 Объявляет — const uint32 Mask = Reader->ReadBits(NumMaskBits);
491 Объявляет — const uint32 ValueBitsToRead = FMath::CountBits(Mask) * 8U - ((Mask & HighestBitMask) ? 8U - BitCount & 7U : 0U);
494 Объявляет — uint32 ValueBits = Reader->ReadBits(ValueBitsToRead);
496 Объявляет — uint32 Value = 0U;
497 Объявляет — uint32 CurrentMaskBit = 1U;
498 Объявляет — uint32 CurrentByteOffset = 0U;
499 Объявляет — uint32 CurrentValueByteMask = 0xffU;
501 Цикл — for (uint32 It = 0U; It < NumMaskBits; ++It)
503   Если (Mask & CurrentMaskBit)
505     Обновляет Value операцией |= с (ValueBits & 0xffU) << CurrentByteOffset
506     Обновляет ValueBits операцией >>= с 8U
509   Обновляет CurrentByteOffset операцией += с 8U
510   Обновляет CurrentMaskBit операцией += с CurrentMaskBit
513 Возвращает Value
```

<a id="sym-1492282"></a>

## UE::Net::Private::WriteSparseUint32UsingIndices

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 523 · function

```
void UE::Net::Private::WriteSparseUint32UsingIndices(FNetBitStreamWriter * Writer,uint32 Value,uint32 BitCount=32U)
```

AST · строки 523–556

```
526 Вызывает checkSlow(BitCount >= 1U)
527 Вызывает checkSlow((Value & ~(~uint32(0) >> (uint32(-int32(BitCount)) & (31U)))) == 0U)
529 Объявляет — const uint32 MaxIndexDeltaBits = BitCount - 1U;
530 Объявляет — const uint32 NumBitsSet = FMath::CountBits(Value);
533 Если (NumBitsSet > 0U && NumBitsSet <= SparseUint32UsingIndices_MaxEncodedIndexBits)
535   Вызывает Writer->WriteBits(NumBitsSet, SparseUint32UsingIndices_EncodedIndexBitsHeaderSize)
536   Объявляет — uint32 LastWrittenBitIndex = 0U;
537   Цикл с условием — while ((Value != 0))
539     Объявляет — const uint32 LeastSignificantBit = Value & uint32(-int32(Value));
540     Обновляет Value операцией ^= с LeastSignificantBit
543     Объявляет — const uint32 RequiredBitCount = GetBitsNeeded(MaxIndexDeltaBits - LastWrittenBitIndex);
544     Объявляет — const uint32 BitIndexDelta = FPlatformMath::CountTrailingZeros(LeastSignificantBit) - LastWrittenBitIndex;
545     Обновляет LastWrittenBitIndex операцией += с BitIndexDelta
547     Вызывает Writer->WriteBits(BitIndexDelta, RequiredBitCount)
550 Иначе
553   Вызывает Writer->WriteBits(0U, SparseUint32UsingIndices_EncodedIndexBitsHeaderSize)
554   Вызывает WriteSparseUint32UsingByteMask(Writer, Value, BitCount)
```

<a id="sym-1492283"></a>

## UE::Net::Private::ReadSparseUint32UsingIndices

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 558 · function

```
uint32 UE::Net::Private::ReadSparseUint32UsingIndices(FNetBitStreamReader * Reader,uint32 BitCount=32U)
```

AST · строки 558–586

```
560 Объявляет — const uint32 EncodedBitCount = Reader->ReadBits(SparseUint32UsingIndices_EncodedIndexBitsHeaderSize);
561 Если (EncodedBitCount > 0U)
563   Объявляет — const uint32 MaxDeltaBitCount = BitCount - 1U;
565   Объявляет — uint32 Value = 0U;
566   Объявляет — uint32 LastReadBitIndex = 0U;
567   Объявляет — uint32 CurrentBitMask = 1U;
569   Цикл — for (uint32 It = 0U; It < EncodedBitCount; ++It)
571     Объявляет — const uint32 RequiredBitCount = GetBitsNeeded(MaxDeltaBitCount - LastReadBitIndex);
572     Объявляет — const uint32 BitIndexDelta = Reader->ReadBits(RequiredBitCount);
573     Обновляет LastReadBitIndex операцией += с BitIndexDelta
574     Обновляет CurrentBitMask операцией <<= с BitIndexDelta
576     Обновляет Value операцией |= с CurrentBitMask
579   Возвращает Value
581 Иначе
584   Возвращает ReadSparseUint32UsingByteMask(Reader, BitCount)
```

<a id="sym-1492284"></a>

## UE::Net::Private::WriteSparseBitArray

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 589 · function

```
void UE::Net::Private::WriteSparseBitArray(FNetBitStreamWriter * Writer,const uint32 * Data,uint32 BitCount,GetDataFunc && GetDataFunction,WriteSparseUint32Func && WriteSparseUint32Function)
```

AST · строки 589–647

```
591 Вызывает ensure(BitCount <= SerializeSparseArrayMaxBitCount)
593 Операция — using StorageWordType = FNetBitArrayBase::StorageWordType;
594 Объявляет — const uint32 WordBitCount = FNetBitArrayBase::WordBitCount;
595 Объявляет — const uint32 WordCount = FNetBitArrayView::CalculateRequiredWordCount(BitCount);
596 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
597 Объявляет — const uint32 LastWordIt = WordCount - 1;
600 Объявляет — uint32 NonZeroWordMask = uint32(0);
602 Объявляет — uint32 InvertedWordMask = uint32(0);
604 Цикл — for (uint32 WordIt = 0, CurrentBitMask = 1U; WordIt < WordCount; ++WordIt, CurrentBitMask <<= 1U)
606   Объявляет — const StorageWordType CurrentWord = Data[WordIt] & ((WordIt == LastWordIt) ? LastWordMask : ~0U);
608   Объявляет — const StorageWordType InvertedWord = ~(CurrentWord | (WordIt == LastWordIt ? ~LastWordMask : 0U));
610   Обновляет NonZeroWordMask операцией |= с (CurrentWord == 0) or (InvertedWord == 0) ? 0U : CurrentBitMask
611   Обновляет InvertedWordMask операцией |= с InvertedWord == 0 ? CurrentBitMask : 0U
616 Вызывает Writer->WriteBits(NonZeroWordMask, WordCount)
618 Если (Writer->WriteBool(InvertedWordMask != 0))
620   Вызывает Writer->WriteBits(InvertedWordMask, WordCount)
626 Объявляет — uint32 CurrentMaskBit = 1U;
627 Объявляет — uint32 WordIt = 0U;
628 Объявляет — uint32 RemainingBits = BitCount;
630 Цикл с условием — while (RemainingBits >= 32U)
632   Если (NonZeroWordMask & CurrentMaskBit)
634     Вызывает WriteSparseUint32Function(Writer, GetDataFunction(Data[WordIt]), 32U)
636   Операция — ++WordIt
637   Обновляет CurrentMaskBit операцией <<= с 1
638   Обновляет RemainingBits операцией -= с 32U
641 Если (RemainingBits && (NonZeroWordMask & CurrentMaskBit))
643   Объявляет — const StorageWordType CurrentWord = GetDataFunction(Data[WordIt]) & LastWordMask;
644   Вызывает WriteSparseUint32Function(Writer, CurrentWord, RemainingBits)
```

<a id="sym-1492285"></a>

## UE::Net::Private::ReadSparseBitArray

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 650 · function

```
void UE::Net::Private::ReadSparseBitArray(FNetBitStreamReader * Reader,uint32 * OutData,uint32 BitCount,GetDataFunc && GetDataFunction,ReadSparseUint32Func && ReadSparseUint32Function)
```

AST · строки 650–708

```
652 Вызывает checkSlow(BitCount <= SerializeSparseArrayMaxBitCount)
654 Операция — using StorageWordType = FNetBitArrayBase::StorageWordType;
656 Объявляет — const uint32 WordBitCount = FNetBitArrayBase::WordBitCount;
657 Объявляет — const uint32 WordCount = FNetBitArrayView::CalculateRequiredWordCount(BitCount);
658 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1U));
659 Объявляет — const uint32 LastWordIt = WordCount - 1U;
662 Объявляет — uint32 NonZeroWordMask = Reader->ReadBits(WordCount);
663 Объявляет — uint32 InvertedWordMask = uint32(0);
664 Если (Reader->ReadBool())
666   Записывает в InvertedWordMask значение Reader->ReadBits(WordCount)
670 Объявляет — uint32 CurrentMaskBit = 1U;
671 Объявляет — uint32 WordIt = 0U;
672 Объявляет — uint32 RemainingBits = BitCount;
674 Цикл с условием — while (RemainingBits >= 32U)
676   Объявляет — StorageWordType ReadValue = 0U;
677   Если (NonZeroWordMask & CurrentMaskBit)
679     Записывает в ReadValue значение ReadSparseUint32Function(Reader, 32U)
680     Записывает в ReadValue значение GetDataFunction(ReadValue)
682   Иначе
682     Если (InvertedWordMask & CurrentMaskBit)
684       Записывает в ReadValue значение ~0U
686   Записывает в OutData[WordIt] значение ReadValue
688   Обновляет CurrentMaskBit операцией += с CurrentMaskBit
689   Обновляет RemainingBits операцией -= с 32U
690   Операция — ++WordIt
694 Если (RemainingBits > 0U)
696   Объявляет — StorageWordType ReadValue = 0U;
697   Если (NonZeroWordMask & CurrentMaskBit)
699     Записывает в ReadValue значение ReadSparseUint32Function(Reader, RemainingBits)
700     Записывает в ReadValue значение GetDataFunction(ReadValue) & LastWordMask
702   Иначе
702     Если (InvertedWordMask & CurrentMaskBit)
704       Записывает в ReadValue значение LastWordMask
706   Записывает в OutData[WordIt] значение (OutData[WordIt] & ~LastWordMask) | ReadValue
```

<a id="sym-1492286"></a>

## UE::Net::Private::WriteSparseBitArrayDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 711 · function

```
void UE::Net::Private::WriteSparseBitArrayDelta(FNetBitStreamWriter * Writer,const uint32 * Data,const uint32 * OldData,uint32 BitCount,WriteSparseUint32Func && WriteSparseUint32Function)
```

AST · строки 711–761

```
713 Вызывает checkSlow(BitCount <= SerializeSparseArrayMaxBitCount)
715 Операция — using StorageWordType = FNetBitArrayBase::StorageWordType;
716 Объявляет — const uint32 WordBitCount = FNetBitArrayBase::WordBitCount;
717 Объявляет — const uint32 WordCount = FNetBitArrayView::CalculateRequiredWordCount(BitCount);
718 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
719 Объявляет — const uint32 LastWordIt = WordCount - 1;
721 Объявляет — StorageWordType DeltaData[Private::SerializeSparseArrayMaxWordCount];
724 Объявляет — uint32 DirtyWordMask = uint32(0);
726 Цикл — for (uint32 WordIt = 0, CurrentBitMask = 1U; WordIt < WordCount; ++WordIt, CurrentBitMask <<= 1)
728   Объявляет — const StorageWordType CurrentWord = (Data[WordIt] ^ OldData[WordIt]) & ((WordIt == LastWordIt) ? LastWordMask : ~0U);
729   Обновляет DirtyWordMask операцией |= с CurrentWord ? CurrentBitMask : 0U
730   Записывает в DeltaData[WordIt] значение CurrentWord
735 Вызывает Writer->WriteBits(DirtyWordMask, WordCount)
740 Объявляет — uint32 CurrentMaskBit = 1U;
741 Объявляет — uint32 WordIt = 0U;
742 Объявляет — uint32 RemainingBits = BitCount;
744 Цикл с условием — while (RemainingBits >= 32U)
746   Если (DirtyWordMask & CurrentMaskBit)
748     Вызывает WriteSparseUint32Function(Writer, DeltaData[WordIt], 32U)
750   Операция — ++WordIt
751   Обновляет CurrentMaskBit операцией <<= с 1
752   Обновляет RemainingBits операцией -= с 32U
755 Если (RemainingBits && (DirtyWordMask & CurrentMaskBit))
757   Объявляет — const StorageWordType CurrentWord = DeltaData[WordIt] & LastWordMask;
758   Вызывает WriteSparseUint32Function(Writer, CurrentWord, RemainingBits)
```

<a id="sym-1492287"></a>

## UE::Net::Private::ReadSparseBitArrayDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 764 · function

```
void UE::Net::Private::ReadSparseBitArrayDelta(FNetBitStreamReader * Reader,uint32 * OutData,const uint32 * OldData,uint32 BitCount,ReadSparseUint32Func && ReadSparseUint32Function)
```

AST · строки 764–799

```
766 Вызывает checkSlow(BitCount <= SerializeSparseArrayMaxBitCount)
768 Операция — using StorageWordType = FNetBitArrayBase::StorageWordType;
770 Объявляет — const uint32 WordBitCount = FNetBitArrayBase::WordBitCount;
771 Объявляет — const uint32 WordCount = FNetBitArrayView::CalculateRequiredWordCount(BitCount);
772 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1U));
773 Объявляет — const uint32 LastWordIt = WordCount - 1U;
776 Объявляет — uint32 DirtyWordMask = Reader->ReadBits(WordCount);
779 Объявляет — uint32 CurrentMaskBit = 1U;
780 Объявляет — uint32 WordIt = 0U;
781 Объявляет — uint32 RemainingBits = BitCount;
783 Цикл с условием — while (RemainingBits >= 32U)
785   Объявляет — const StorageWordType ReadValue = DirtyWordMask & CurrentMaskBit ? ReadSparseUint32Function(Reader, 32U) : 0U;
786   Записывает в OutData[WordIt] значение OldData[WordIt] ^ ReadValue
788   Обновляет CurrentMaskBit операцией += с CurrentMaskBit
789   Обновляет RemainingBits операцией -= с 32U
790   Операция — ++WordIt
794 Если (RemainingBits > 0U)
796   Объявляет — const StorageWordType ReadValue = DirtyWordMask & CurrentMaskBit ? ReadSparseUint32Function(Reader, RemainingBits) : 0U;
797   Записывает в OutData[WordIt] значение (OutData[WordIt] & ~LastWordMask) | ((OldData[WordIt] ^ ReadValue) & LastWordMask)
```

<a id="sym-1492288"></a>

## UE::Net::WriteSparseBitArray

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 803 · function

```
void UE::Net::WriteSparseBitArray(FNetBitStreamWriter * Writer,const uint32 * Data,uint32 BitCount,ESparseBitArraySerializationHint Hint)
```

AST · строки 803–837

```
805 Если (Hint == ESparseBitArraySerializationHint::None)
807   Объявляет — auto GetDataFunc = [](const uint32 Value) { return Value; };
809   Объявляет — uint32 RemainingBits = BitCount;
810   Цикл с условием — while (RemainingBits >= Private::SerializeSparseArrayMaxBitCount)
812     Вызывает Private::WriteSparseBitArray(Writer, Data, Private::SerializeSparseArrayMaxBitCount, GetDataFunc, Private::WriteSparseUint32UsingIndices)
813     Обновляет RemainingBits операцией -= с Private::SerializeSparseArrayMaxBitCount
814     Обновляет Data операцией += с Private::SerializeSparseArrayMaxWordCount
816   Если (RemainingBits)
818     Вызывает Private::WriteSparseBitArray(Writer, Data, RemainingBits, GetDataFunc, Private::WriteSparseUint32UsingIndices)
821 Иначе
823   Объявляет — auto GetDataFunc = [](const uint32 Value) { return ~Value; };
825   Объявляет — uint32 RemainingBits = BitCount;
826   Цикл с условием — while (RemainingBits >= Private::SerializeSparseArrayMaxBitCount)
828     Вызывает Private::WriteSparseBitArray(Writer, Data, Private::SerializeSparseArrayMaxBitCount, GetDataFunc, Private::WriteSparseUint32UsingIndices)
829     Обновляет RemainingBits операцией -= с Private::SerializeSparseArrayMaxBitCount
830     Обновляет Data операцией += с Private::SerializeSparseArrayMaxWordCount
832   Если (RemainingBits)
834     Вызывает Private::WriteSparseBitArray(Writer, Data, RemainingBits, GetDataFunc, Private::WriteSparseUint32UsingIndices)
```

<a id="sym-1492289"></a>

## UE::Net::WriteSparseBitArray::__anon71cc09320202

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 807 · function

```
UE::Net::WriteSparseBitArray::__anon71cc09320202(const uint32 Value)
```

Лямбда AST · строки 807–807

```
807 Захват лямбды — []
807 Возвращает Value
```

<a id="sym-1492290"></a>

## UE::Net::WriteSparseBitArray::__anon71cc09320302

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 823 · function

```
UE::Net::WriteSparseBitArray::__anon71cc09320302(const uint32 Value)
```

Лямбда AST · строки 823–823

```
823 Захват лямбды — []
823 Возвращает ~Value
```

<a id="sym-1492291"></a>

## UE::Net::ReadSparseBitArray

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 839 · function

```
void UE::Net::ReadSparseBitArray(FNetBitStreamReader * Reader,uint32 * OutData,uint32 BitCount,ESparseBitArraySerializationHint Hint)
```

AST · строки 839–873

```
841 Если (Hint == ESparseBitArraySerializationHint::None)
843   Объявляет — auto SetDataFunc = [](const uint32 Value) { return Value; };
845   Объявляет — uint32 RemainingBits = BitCount;
846   Цикл с условием — while (RemainingBits >= Private::SerializeSparseArrayMaxBitCount)
848     Вызывает Private::ReadSparseBitArray(Reader, OutData, Private::SerializeSparseArrayMaxBitCount, SetDataFunc, Private::ReadSparseUint32UsingIndices)
849     Обновляет RemainingBits операцией -= с Private::SerializeSparseArrayMaxBitCount
850     Обновляет OutData операцией += с Private::SerializeSparseArrayMaxWordCount
852   Если (RemainingBits)
854     Вызывает Private::ReadSparseBitArray(Reader, OutData, RemainingBits, SetDataFunc, Private::ReadSparseUint32UsingIndices)
857 Иначе
859   Объявляет — auto SetDataFunc = [](const uint32 Value) { return ~Value; };
861   Объявляет — uint32 RemainingBits = BitCount;
862   Цикл с условием — while (RemainingBits >= Private::SerializeSparseArrayMaxBitCount)
864     Вызывает Private::ReadSparseBitArray(Reader, OutData, Private::SerializeSparseArrayMaxBitCount, SetDataFunc, Private::ReadSparseUint32UsingIndices)
865     Обновляет RemainingBits операцией -= с Private::SerializeSparseArrayMaxBitCount
866     Обновляет OutData операцией += с Private::SerializeSparseArrayMaxWordCount
868   Если (RemainingBits)
870     Вызывает Private::ReadSparseBitArray(Reader, OutData, RemainingBits, SetDataFunc, Private::ReadSparseUint32UsingIndices)
```

<a id="sym-1492292"></a>

## UE::Net::ReadSparseBitArray::__anon71cc09320402

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 843 · function

```
UE::Net::ReadSparseBitArray::__anon71cc09320402(const uint32 Value)
```

Лямбда AST · строки 843–843

```
843 Захват лямбды — []
843 Возвращает Value
```

<a id="sym-1492293"></a>

## UE::Net::ReadSparseBitArray::__anon71cc09320502

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 859 · function

```
UE::Net::ReadSparseBitArray::__anon71cc09320502(const uint32 Value)
```

Лямбда AST · строки 859–859

```
859 Захват лямбды — []
859 Возвращает ~Value
```

<a id="sym-1492294"></a>

## UE::Net::WriteSparseBitArrayDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 875 · function

```
void UE::Net::WriteSparseBitArrayDelta(FNetBitStreamWriter * Writer,const uint32 * Data,const uint32 * OldData,uint32 BitCount)
```

AST · строки 875–890

```
878 Объявляет — uint32 RemainingBits = BitCount;
879 Цикл с условием — while (RemainingBits >= Private::SerializeSparseArrayMaxBitCount)
881   Вызывает Private::WriteSparseBitArrayDelta(Writer, Data, OldData, Private::SerializeSparseArrayMaxBitCount, Private::WriteSparseUint32UsingIndices)
882   Обновляет RemainingBits операцией -= с Private::SerializeSparseArrayMaxBitCount
883   Обновляет Data операцией += с Private::SerializeSparseArrayMaxWordCount
884   Обновляет OldData операцией += с Private::SerializeSparseArrayMaxWordCount
886 Если (RemainingBits)
888   Вызывает Private::WriteSparseBitArrayDelta(Writer, Data, OldData, RemainingBits, Private::WriteSparseUint32UsingIndices)
```

<a id="sym-1492295"></a>

## UE::Net::ReadSparseBitArrayDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 892 · function

```
void UE::Net::ReadSparseBitArrayDelta(FNetBitStreamReader * Reader,uint32 * OutData,const uint32 * OldData,uint32 BitCount)
```

AST · строки 892–907

```
895 Объявляет — uint32 RemainingBits = BitCount;
896 Цикл с условием — while (RemainingBits >= Private::SerializeSparseArrayMaxBitCount)
898   Вызывает Private::ReadSparseBitArrayDelta(Reader, OutData, OldData, Private::SerializeSparseArrayMaxBitCount, Private::ReadSparseUint32UsingIndices)
899   Обновляет RemainingBits операцией -= с Private::SerializeSparseArrayMaxBitCount
900   Обновляет OutData операцией += с Private::SerializeSparseArrayMaxWordCount
901   Обновляет OldData операцией += с Private::SerializeSparseArrayMaxWordCount
903 Если (RemainingBits)
905   Вызывает Private::ReadSparseBitArrayDelta(Reader, OutData, OldData, RemainingBits, Private::ReadSparseUint32UsingIndices)
```

<a id="sym-1492296"></a>

## UE::Net::WriteSentinelBits

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 910 · function

```
void UE::Net::WriteSentinelBits(FNetBitStreamWriter * Writer,uint32 BitCount)
```

Передаёт управление Writer->WriteBits с аргументами NetBitStreamSentinelValue, BitCount. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает Writer->WriteBits(NetBitStreamSentinelValue, BitCount)
```

<a id="sym-1492297"></a>

## UE::Net::ReadAndVerifySentinelBits

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 915 · function

```
bool UE::Net::ReadAndVerifySentinelBits(FNetBitStreamReader * Reader,const TCHAR * ErrorString,uint32 BitCount)
```

AST · строки 915–921

```
917 Объявляет — const uint32 ReadValue = Reader->ReadBits(BitCount);
918 Объявляет — const uint32 CompareMask = ~0U >> (32U - BitCount);
919 Объявляет — const uint32 ExpectedValue = (NetBitStreamSentinelValue & CompareMask);
920 Возвращает ensureAlwaysMsgf(!Reader->IsOverflown() && ExpectedValue == ReadValue, TEXT("ReadAndVerifySentinelBits %s failed OverFlow %u Got 0x%u != 0x%u"), ErrorString, Reader->IsOverflown() ? 1U : 0U, ReadValue, ExpectedValue)
```

<a id="sym-1492298"></a>

## UE::Net::ReadBytes

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 923 · function

```
void UE::Net::ReadBytes(FNetBitStreamReader * Reader,uint8 * Destination,uint32 BytesToRead)
```

AST · строки 923–950

```
925 Если (BytesToRead == 0)
927   Завершает вызов без значения
930 Объявляет — uint8* DstData = Destination;
932 Цикл с условием — while (((uintptr_t)(DstData) & 3) && BytesToRead)
934   Записывает в *(DstData++) значение static_cast<uint8>(Reader->ReadBits(8U))
935   Операция — --BytesToRead
938 Объявляет — const uint32 FullWordsToRead = BytesToRead / 4U;
939 Если (FullWordsToRead)
941   Вызывает Reader->ReadBitStream(reinterpret_cast<uint32*>(DstData), FullWordsToRead * 32U)
942   Обновляет DstData операцией += с FullWordsToRead * 4U
943   Обновляет BytesToRead операцией -= с FullWordsToRead * 4U
945 Цикл с условием — while (BytesToRead)
947   Записывает в *(DstData++) значение static_cast<uint8>(Reader->ReadBits(8U))
948   Операция — --BytesToRead
```

<a id="sym-1492299"></a>

## UE::Net::WriteBytes

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 952 · function

```
void UE::Net::WriteBytes(FNetBitStreamWriter * Writer,const uint8 * Src,uint32 BytesToWrite)
```

AST · строки 952–979

```
954 Если (BytesToWrite == 0)
956   Завершает вызов без значения
959 Объявляет — const uint8* SrcData = Src;
961 Цикл с условием — while (((uintptr_t)(SrcData) & 3) && BytesToWrite)
963   Вызывает Writer->WriteBits(*(SrcData++), 8U)
964   Операция — --BytesToWrite
967 Объявляет — const uint32 FullWordsToWrite = BytesToWrite / 4U;
968 Если (FullWordsToWrite)
970   Вызывает Writer->WriteBitStream(reinterpret_cast<const uint32*>(SrcData), 0U, FullWordsToWrite * 32)
971   Обновляет SrcData операцией += с FullWordsToWrite * 4U
972   Обновляет BytesToWrite операцией -= с FullWordsToWrite * 4U
974 Цикл с условием — while (BytesToWrite)
976   Вызывает Writer->WriteBits(*(SrcData++), 8U)
977   Операция — --BytesToWrite
```

<a id="sym-1492300"></a>

## UE::Net::WriteConditionallyQuantizedVector

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 981 · function

```
void UE::Net::WriteConditionallyQuantizedVector(UE::Net::FNetBitStreamWriter * Writer,const FVector & Vector,const FVector & DefaultValue,bool bQuantize)
```

AST · строки 981–1016

```
983 Объявляет — using namespace UE::Net::Private;
987 Объявляет — static constexpr float Epsilon_Quantized = 0.01f;
990 Объявляет — const float Epsilon = bQuantize ? Epsilon_Quantized : UE_KINDA_SMALL_NUMBER;
992 Если (Writer->WriteBool(!Vector.Equals(DefaultValue, Epsilon)))
994   Вызывает Writer->WriteBool(bQuantize)
996   Объявляет — const FNetSerializer& Serializer = bQuantize ? UE_NET_GET_SERIALIZER(FVectorNetQuantize10NetSerializer) : UE_NET_GET_SERIALIZER(FVectorNetSerializer);
998   Объявляет — FNetSerializationContext Context(Writer);
1000   Объявляет — alignas(16) uint8 QuantizedState[32] = {};
1001   Вызывает checkSlow(sizeof(QuantizedState) >= Serializer.QuantizedTypeSize)
1003   Объявляет — FNetQuantizeArgs QuantizeArgs;
1004   Записывает в QuantizeArgs.Version значение Serializer.Version
1005   Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(&Vector)
1006   Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&QuantizedState[0])
1007   Записывает в QuantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
1008   Вызывает Serializer.Quantize(Context, QuantizeArgs)
1010   Объявляет — FNetSerializeArgs SerializeArgs;
1011   Записывает в SerializeArgs.Version значение Serializer.Version
1012   Записывает в SerializeArgs.Source значение QuantizeArgs.Target
1013   Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
1014   Вызывает Serializer.Serialize(Context, SerializeArgs)
```

<a id="sym-1492301"></a>

## UE::Net::ReadConditionallyQuantizedVector

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtil.cpp, строка 1018 · function

```
void UE::Net::ReadConditionallyQuantizedVector(UE::Net::FNetBitStreamReader * Reader,FVector & OutVector,const FVector & DefaultValue)
```

AST · строки 1018–1050

```
1020 Объявляет — using namespace UE::Net::Private;
1022 Если (Reader->ReadBool())
1024   Объявляет — const bool bIsQuantized = Reader->ReadBool();
1026   Объявляет — const FNetSerializer& Serializer = bIsQuantized ? UE_NET_GET_SERIALIZER(FVectorNetQuantize10NetSerializer) : UE_NET_GET_SERIALIZER(FVectorNetSerializer);
1028   Объявляет — FNetSerializationContext Context(Reader);
1030   Объявляет — alignas(16) uint8 QuantizedState[32] = {};
1031   Вызывает checkSlow(sizeof(QuantizedState) >= Serializer.QuantizedTypeSize)
1033   Объявляет — FNetDeserializeArgs DeserializeArgs;
1034   Записывает в DeserializeArgs.Version значение Serializer.Version
1035   Записывает в DeserializeArgs.Target значение NetSerializerValuePointer(&QuantizedState[0])
1036   Записывает в DeserializeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
1037   Вызывает Serializer.Deserialize(Context, DeserializeArgs)
1039   Объявляет — FNetDequantizeArgs DequantizeArgs;
1040   Записывает в DequantizeArgs.Version значение Serializer.Version
1041   Записывает в DequantizeArgs.Source значение DeserializeArgs.Target
1042   Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&OutVector)
1043   Записывает в DequantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(Serializer.DefaultConfig)
1044   Вызывает Serializer.Dequantize(Context, DequantizeArgs)
1046 Иначе
1048   Записывает в OutVector значение DefaultValue
```

<a id="sym-1492302"></a>

## UE::Net::BitStreamUtils::GetBits

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamUtils.h, строка 13 · function

```
uint32 UE::Net::BitStreamUtils::GetBits(const uint32 * Src,uint32 SrcBit,uint32 BitCount)
```

AST · строки 13–32

```
15 Объявляет — const uint32 ShiftAmount0 = SrcBit & 31U;
17 Объявляет — const uint32 ShiftAmount1 = (32U - SrcBit) & 31U;
19 Объявляет — const uint32 WordOffset0 = SrcBit >> 5U;
20 Объявляет — const uint32 WordOffset1 = (SrcBit + BitCount - 1) >> 5U;
22 Объявляет — const uint32 Word0 = INTEL_ORDER32(Src[WordOffset0]) >> ShiftAmount0;
23 Объявляет — const uint32 Word1 = INTEL_ORDER32(Src[WordOffset1]) << ShiftAmount1;
27 Объявляет — const uint32 Word1Mask = WordOffset0 - WordOffset1;
28 Объявляет — const uint32 WordMask = (1U << BitCount) - 1U;
30 Объявляет — const uint32 Word = ((Word1 & Word1Mask) | Word0) & WordMask;
31 Возвращает Word
```

<a id="sym-1492303"></a>

## UE::Net::FNetBitStreamWriter::FNetBitStreamWriter

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 22 · function

```
UE::Net::FNetBitStreamWriter::FNetBitStreamWriter()
```

AST · строки 22–33

```
23 Инициализирует — : Buffer(nullptr) , BufferBitCapacity(0) , BufferBitStartOffset(0) , BufferBitPosition(0) , PendingWord(0) , OverflowBitCount(0) , bHasSubstream(0) , bIsSubstream(0) , bIsInvalid(0)
32 Пустое тело функции.
```

<a id="sym-1492304"></a>

## UE::Net::FNetBitStreamWriter::~FNetBitStreamWriter

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 35 · function

```
UE::Net::FNetBitStreamWriter::~FNetBitStreamWriter()
```

AST · строки 35–39

```
37 Вызывает UE_NETBITSTREAMWRITER_CHECKF(!bHasSubstream, TEXT("%s"), TEXT("FNetBitStreamWriter is destroyed with active substream. Substreams must be commited or discarded."))
38 Вызывает CommitWrites()
```

<a id="sym-1492305"></a>

## UE::Net::FNetBitStreamWriter::InitBytes

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 41 · function

```
void UE::Net::FNetBitStreamWriter::InitBytes(void * InBuffer,uint32 ByteCount)
```

AST · строки 41–57

```
43 Вызывает UE_NETBITSTREAMWRITER_CHECK(InBuffer != nullptr)
44 Вызывает UE_NETBITSTREAMWRITER_CHECKF((uintptr_t(InBuffer) & 3) == 0, TEXT("Buffer needs to be 4-byte aligned."))
45 Вызывает UE_NETBITSTREAMWRITER_CHECKF((ByteCount & 3) == 0, TEXT("Buffer capacity needs to be a multiple of 4."))
46 Вызывает UE_NETBITSTREAMWRITER_CHECK(!bHasSubstream && !bIsSubstream)
48 Записывает в Buffer значение static_cast<uint32*>(InBuffer)
49 Записывает в BufferBitCapacity значение ByteCount*8U
50 Записывает в BufferBitPosition значение 0U
51 Записывает в OverflowBitCount значение 0U
53 Если (ByteCount >= 4)
55   Записывает в PendingWord значение INTEL_ORDER32(Buffer[0])
```

<a id="sym-1492306"></a>

## UE::Net::FNetBitStreamWriter::WriteBits

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 59 · function

```
void UE::Net::FNetBitStreamWriter::WriteBits(uint32 Value,uint32 BitCount)
```

AST · строки 59–112

```
61 Вызывает UE_NETBITSTREAMWRITER_CHECK((!bIsInvalid) & (!bHasSubstream))
63 Если (OverflowBitCount != 0)
65   Завершает вызов без значения
68 Если (BufferBitCapacity - BufferBitPosition < BitCount)
70   Записывает в OverflowBitCount значение BitCount - (BufferBitCapacity - BufferBitPosition)
71   Завершает вызов без значения
74 Объявляет — const uint32 CurrentBufferBitPosition = BufferBitPosition;
75 Объявляет — const uint32 BitCountUsedInWord = BufferBitPosition & 31;
76 Объявляет — const uint32 BitCountLeftInWord = 32 - (BufferBitPosition & 31);
78 Обновляет BufferBitPosition операцией += с BitCount
81 Если (BitCountLeftInWord > BitCount)
83   Объявляет — const uint32 ValueMask = ((1U << BitCount) - 1U) << BitCountUsedInWord;
84   Записывает в PendingWord значение ((Value << BitCountUsedInWord) & ValueMask) | (PendingWord & ~ValueMask)
86 Иначе
93   Объявляет — const uint32 PendingWordMask = (1U << BitCountUsedInWord) - 1U;
94   Объявляет — const uint32 FirstWord = (Value << BitCountUsedInWord) | (PendingWord & PendingWordMask);
95   Записывает в Buffer[CurrentBufferBitPosition >> 5U] значение INTEL_ORDER32(FirstWord)
102   Если (BufferBitPosition < Align(BufferBitCapacity, 32U))
105     Объявляет — const uint32 BitCountToWrite = BitCount - BitCountLeftInWord;
106     Объявляет — const uint32 ValueMask = (1U << BitCountToWrite) - 1U;
108     Объявляет — const uint32 SecondWord = INTEL_ORDER32(Buffer[BufferBitPosition >> 5U]);
109     Записывает в PendingWord значение (SecondWord & ~ValueMask) | ((Value >> (BitCountLeftInWord & 31U)) & ValueMask)
```

<a id="sym-1492307"></a>

## UE::Net::FNetBitStreamWriter::WriteBitStream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 114 · function

```
void UE::Net::FNetBitStreamWriter::WriteBitStream(const uint32 * InSrc,uint32 SrcBitOffset,uint32 BitCount)
```

AST с фрагментами · строки 114–205

```
116 Вызывает UE_NETBITSTREAMWRITER_CHECK((!bIsInvalid) & (!bHasSubstream))
118 Если ((OverflowBitCount != 0) || (BitCount == 0))
120   Завершает вызов без значения
123 Если (BufferBitCapacity - BufferBitPosition < BitCount)
125   Записывает в OverflowBitCount значение BitCount - (BufferBitCapacity - BufferBitPosition)
126   Завершает вызов без значения
129 Объявляет — const uint32* RESTRICT Src = InSrc;
130 Объявляет — uint32 CurSrcBit = SrcBitOffset;
131 Операция — uint32* RESTRICT Dst = Buffer
132 Объявляет — uint32 CurDstBit = BufferBitPosition;
133 Объявляет — uint32 BitCountToCopy = BitCount;
136 Обновляет BufferBitPosition операцией += с BitCount
139 Если (const uint32 BitCountUsedInWord = (CurDstBit & 31U))
141   Объявляет — const uint32 BitCountToWrite = FPlatformMath::Min(32U - BitCountUsedInWord, BitCount);
142   Объявляет — const uint32 SrcWord = BitStreamUtils::GetBits(Src, CurSrcBit, BitCountToWrite);
144   Объявляет — const uint32 Mask = ((1U << BitCountToWrite) - 1U) << BitCountUsedInWord;
145   Объявляет — const uint32 StoreWord = (SrcWord << BitCountUsedInWord) | (PendingWord & ~Mask);
146   Записывает в Dst[CurDstBit >> 5U] значение INTEL_ORDER32(StoreWord)
148   Обновляет CurSrcBit операцией += с BitCountToWrite
149   Обновляет CurDstBit операцией += с BitCountToWrite
150   Обновляет BitCountToCopy операцией -= с BitCountToWrite
154 Если (BitCountToCopy >= 32U)
157   Если ((CurSrcBit & 7) == 0)
159     Объявляет — const size_t WordCountToCopy = BitCountToCopy >> 5U;
160     Вызывает FPlatformMemory::Memcpy(Dst + (CurDstBit >> 5U), reinterpret_cast<const uint8*>(Src) + (CurSrcBit >> 3U), WordCountToCopy*sizeof(uint32))
162   Иначе
167     Объявляет — const uint32 PrevWordShift = CurSrcBit & 31U;
168     Объявляет — const uint32 NextWordShift = (32U - CurSrcBit) & 31U;
171     Объявляет — uint32 SrcWordOffset = CurSrcBit >> 5U;
172     Объявляет — uint32 PrevWord = INTEL_ORDER32(Src[SrcWordOffset]);
173     Операция — ++SrcWordOffset
174     Объявляет — uint32 DstWordOffset = (CurDstBit >> 5U);
175     Цикл — for (uint32 WordIt = 0, WordEndIt = (BitCountToCopy >> 5U); WordIt != WordEndIt; ++WordIt, ++SrcWordOffset, ++DstWordOffset)
177       Объявляет — const uint32 NextWord = INTEL_ORDER32(Src[SrcWordOffset]);
178       Объявляет — const uint32 Word = (NextWord << NextWordShift) | (PrevWord >> PrevWordShift);
179       Записывает в Dst[DstWordOffset] значение INTEL_ORDER32(Word)
180       Записывает в PrevWord значение NextWord
184   Объявляет — const uint32 BitCountCopied = (BitCountToCopy & ~31U);
185   Обновляет CurSrcBit операцией += с BitCountCopied
186   Обновляет CurDstBit операцией += с BitCountCopied
187   Обновляет BitCountToCopy операцией &= с 31U
190 Если (BitCountToCopy)
193   Объявляет — const uint32 Word = INTEL_ORDER32(Dst[CurDstBit >> 5U]);
194   Объявляет — const uint32 SrcWord = BitStreamUtils::GetBits(Src, CurSrcBit, BitCountToCopy);
195   Объявляет — const uint32 SrcMask = (1U << BitCountToCopy) - 1U;
196   Записывает в PendingWord значение (Word & ~SrcMask) | (SrcWord & SrcMask)
198 Иначе
200   Если (CurDstBit < Align(BufferBitCapacity, 32U))
202     Записывает в PendingWord значение INTEL_ORDER32(Dst[CurDstBit >> 5U])
```

<a id="sym-1492308"></a>

## UE::Net::FNetBitStreamWriter::CommitWrites

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 207 · function

```
void UE::Net::FNetBitStreamWriter::CommitWrites()
```

AST · строки 207–213

```
209 Если ((!bIsInvalid) & (BufferBitPosition < Align(BufferBitCapacity, 32)))
211   Записывает в Buffer[BufferBitPosition >> 5U] значение INTEL_ORDER32(PendingWord)
```

<a id="sym-1492309"></a>

## UE::Net::FNetBitStreamWriter::Seek

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 215 · function

```
void UE::Net::FNetBitStreamWriter::Seek(uint32 BitPosition)
```

AST · строки 215–242

```
217 Вызывает UE_NETBITSTREAMWRITER_CHECK((!bIsInvalid) & (!bHasSubstream))
219 Объявляет — const uint32 AdjustedBitPosition = BitPosition + BufferBitStartOffset;
221 Если ((AdjustedBitPosition > BufferBitCapacity) | (AdjustedBitPosition < BitPosition))
223   Записывает в OverflowBitCount значение FPlatformMath::Max(AdjustedBitPosition, BufferBitCapacity + 1U) - BufferBitCapacity
224   Завершает вызов без значения
227 Записывает в OverflowBitCount значение 0
229 Объявляет — const uint32 AlignedBufferBitCapacity = Align(BufferBitCapacity, 32U);
231 Если (BufferBitPosition < AlignedBufferBitCapacity)
233   Записывает в Buffer[BufferBitPosition >> 5U] значение INTEL_ORDER32(PendingWord)
237 Записывает в BufferBitPosition значение AdjustedBitPosition
238 Если (BufferBitPosition < AlignedBufferBitCapacity)
240   Записывает в PendingWord значение INTEL_ORDER32(Buffer[BufferBitPosition >> 5U])
```

<a id="sym-1492310"></a>

## UE::Net::FNetBitStreamWriter::DoOverflow

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 244 · function

```
void UE::Net::FNetBitStreamWriter::DoOverflow()
```

AST · строки 244–250

```
246 Если (OverflowBitCount == 0)
248   Вызывает Seek(BufferBitCapacity + 1)
```

<a id="sym-1492311"></a>

## UE::Net::FNetBitStreamWriter::CreateSubstream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 253 · function

```
FNetBitStreamWriter UE::Net::FNetBitStreamWriter::CreateSubstream(uint32 MaxBitCount)
```

AST · строки 253–281

```
255 Вызывает UE_NETBITSTREAMWRITER_CHECK((!bIsInvalid) & (!bHasSubstream))
258 Объявляет — FNetBitStreamWriter Substream = *this;
259 Записывает в Substream.BufferBitStartOffset значение BufferBitPosition
260 Записывает в Substream.bHasSubstream значение 0
261 Записывает в Substream.bIsSubstream значение 1
263 Записывает в bHasSubstream значение 1
269 Если (OverflowBitCount)
271   Записывает в Substream.BufferBitCapacity значение Substream.BufferBitStartOffset
273   Записывает в Substream.OverflowBitCount значение OverflowBitCount
275 Иначе
277   Записывает в Substream.BufferBitCapacity значение BufferBitPosition + FPlatformMath::Min(MaxBitCount, BufferBitCapacity - BufferBitPosition)
280 Возвращает Substream
```

<a id="sym-1492312"></a>

## UE::Net::FNetBitStreamWriter::CommitSubstream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 283 · function

```
void UE::Net::FNetBitStreamWriter::CommitSubstream(FNetBitStreamWriter & Substream)
```

AST · строки 283–305

```
288 Если (!ensure(bHasSubstream & (!Substream.bHasSubstream) & (!bIsInvalid) & (!Substream.bIsInvalid) & (Buffer == Substream.Buffer) & (BufferBitPosition == Substream.BufferBitStartOffset)))
290   Завершает вызов без значения
293 Если (!Substream.IsOverflown())
295   Вызывает Substream.CommitWrites()
296   Записывает в BufferBitPosition значение Substream.BufferBitPosition
297   Если (Substream.BufferBitPosition < Align(BufferBitCapacity, 32U))
299     Записывает в PendingWord значение INTEL_ORDER32(Buffer[Substream.BufferBitPosition >> 5U])
303 Записывает в bHasSubstream значение 0
304 Записывает в Substream.bIsInvalid значение 1
```

<a id="sym-1492313"></a>

## UE::Net::FNetBitStreamWriter::DiscardSubstream

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetBitStreamWriter.cpp, строка 307 · function

```
void UE::Net::FNetBitStreamWriter::DiscardSubstream(FNetBitStreamWriter & Substream)
```

AST · строки 307–319

```
312 Если (!ensure(bHasSubstream & (!Substream.bHasSubstream) & (!bIsInvalid) & (!Substream.bIsInvalid) & (Buffer == Substream.Buffer) & (BufferBitPosition == Substream.BufferBitStartOffset)))
314   Завершает вызов без значения
317 Записывает в bHasSubstream значение 0
318 Записывает в Substream.bIsInvalid значение 1
```

<a id="sym-1492314"></a>

## UE::Net::FNetErrorContext::SetError

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetErrorContext.cpp, строка 17 · function

```
void UE::Net::FNetErrorContext::SetError(const FName InError)
```

AST · строки 17–26

```
19 Вызывает ensureMsgf(!InError.IsNone(), TEXT("Clearing an error is not allowed. Error '%s' will remain."), ToCStr(Error.ToString()))
20 Если (HasError())
22   Завершает вызов без значения
25 Записывает в Error значение InError
```

<a id="sym-1492315"></a>

## UE::Net::Private::FNetExportContext::FBatchExports::Reset

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 32 · function

```
void UE::Net::Private::FNetExportContext::FBatchExports::Reset()
```

AST · строки 32–38

```
34 Вызывает HandlesExportedInCurrentBatch.Empty()
35 Вызывает NetTokensExportedInCurrentBatch.Empty()
36 Вызывает ReferencesPendingExportInCurrentBatch.Empty()
37 Вызывает NetTokensPendingExportInCurrentBatch.Empty()
```

<a id="sym-1492316"></a>

## UE::Net::Private::FNetExportContext::FBatchExports::HasPendingExports

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 40 · function

```
bool UE::Net::Private::FNetExportContext::FBatchExports::HasPendingExports() const
```

AST · строки 40–40

```
40 Возвращает (ReferencesPendingExportInCurrentBatch.Num() > 0) || (NetTokensPendingExportInCurrentBatch.Num() > 0)
```

<a id="sym-1492317"></a>

## UE::Net::Private::FNetExportContext::FNetExportContext

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 51 · prototype

```
UE::Net::Private::FNetExportContext::FNetExportContext(const FAcknowledgedExports & InAcknowledgedExports,FBatchExports & BatchExports)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492334)

<a id="sym-1492318"></a>

## UE::Net::Private::FNetExportContext::IsExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 54 · prototype

```
bool UE::Net::Private::FNetExportContext::IsExported(FNetRefHandle Handle) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492335)

Комментарий исходника

```
Returns true if the Handle is acknowledged as delivered or if it is exported in the current batch
```

<a id="sym-1492319"></a>

## UE::Net::Private::FNetExportContext::IsExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 57 · prototype

```
bool UE::Net::Private::FNetExportContext::IsExported(FNetToken Token) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492337)

Комментарий исходника

```
Returns true if the Handle is acknowledged as delivered or if it is exported in the current batch
```

<a id="sym-1492320"></a>

## UE::Net::Private::FNetExportContext::AddExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 60 · prototype

```
void UE::Net::Private::FNetExportContext::AddExported(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492336)

Комментарий исходника

```
Add a Handle to the current export batch
```

<a id="sym-1492321"></a>

## UE::Net::Private::FNetExportContext::AddExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 63 · prototype

```
void UE::Net::Private::FNetExportContext::AddExported(FNetToken Token)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492338)

Комментарий исходника

```
Add a Handle to the current export batch
```

<a id="sym-1492322"></a>

## UE::Net::Private::FNetExportContext::AddPendingExport

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 66 · prototype

```
void UE::Net::Private::FNetExportContext::AddPendingExport(const FNetObjectReference & Ref)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492339)

Комментарий исходника

```
Add a reference to the current pending exports arr.
```

<a id="sym-1492323"></a>

## UE::Net::Private::FNetExportContext::AddPendingExport

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 69 · prototype

```
void UE::Net::Private::FNetExportContext::AddPendingExport(FNetToken Token)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492340)

Комментарий исходника

```
Add a NetToken to the current pending export array
```

<a id="sym-1492324"></a>

## UE::Net::Private::FNetExportContext::AddPendingExports

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 72 · prototype

```
void UE::Net::Private::FNetExportContext::AddPendingExports(TArrayView<const FNetToken> NetTokens)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492341)

Комментарий исходника

```
Add NetTokens to the current pending export array
```

<a id="sym-1492325"></a>

## UE::Net::Private::FNetExportContext::IsPendingExport

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 75 · prototype

```
bool UE::Net::Private::FNetExportContext::IsPendingExport(const FNetObjectReference & Ref) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492342)

Комментарий исходника

```
Returns true if the Reference is in PendingExports array
```

<a id="sym-1492326"></a>

## UE::Net::Private::FNetExportContext::ClearPendingExports

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 78 · function

```
void UE::Net::Private::FNetExportContext::ClearPendingExports()
```

AST · строки 78–82

```
80 Вызывает BatchExports.ReferencesPendingExportInCurrentBatch.Empty()
81 Вызывает BatchExports.NetTokensPendingExportInCurrentBatch.Empty()
```

<a id="sym-1492327"></a>

## UE::Net::Private::FNetExportContext::GetBatchExports

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 85 · function

```
const FNetExportContext::FBatchExports & UE::Net::Private::FNetExportContext::GetBatchExports() const
```

Границы Ctags · строки 85–85

```
85 Возвращает BatchExports
```

<a id="sym-1492328"></a>

## UE::Net::Private::FNetExportRollbackScope::FNetExportRollbackScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 101 · prototype

```
UE::Net::Private::FNetExportRollbackScope::FNetExportRollbackScope(FNetSerializationContext & InContext)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492331)

<a id="sym-1492329"></a>

## UE::Net::Private::FNetExportRollbackScope::~FNetExportRollbackScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 102 · prototype

```
UE::Net::Private::FNetExportRollbackScope::~FNetExportRollbackScope()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492333)

<a id="sym-1492330"></a>

## UE::Net::Private::FNetExportRollbackScope::Rollback

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 104 · prototype

```
void UE::Net::Private::FNetExportRollbackScope::Rollback()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492332)

<a id="sym-1492331"></a>

## UE::Net::Private::FNetExportRollbackScope::FNetExportRollbackScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 114 · function

```
UE::Net::Private::FNetExportRollbackScope::FNetExportRollbackScope(FNetSerializationContext & InContext)
```

AST · строки 114–123

```
115 Инициализирует — : Context(InContext)
117 Объявляет — const FNetExportContext* ExportContext = Context.GetExportContext();
119 Записывает в StartNumNetHandleExports значение ExportContext ? ExportContext->BatchExports.HandlesExportedInCurrentBatch.Num() : 0
120 Записывает в StartNumNetTokenExports значение ExportContext ? ExportContext->BatchExports.NetTokensExportedInCurrentBatch.Num() : 0
121 Записывает в StartNumPendingExports значение ExportContext ? ExportContext->BatchExports.ReferencesPendingExportInCurrentBatch.Num() : 0
122 Записывает в StartNumNetTokensPendingExports значение ExportContext ? ExportContext->BatchExports.NetTokensPendingExportInCurrentBatch.Num() : 0
```

<a id="sym-1492332"></a>

## UE::Net::Private::FNetExportRollbackScope::Rollback

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 125 · function

```
void UE::Net::Private::FNetExportRollbackScope::Rollback()
```

AST · строки 125–134

```
127 Если (const FNetExportContext* ExportContext = Context.GetExportContext())
129   Вызывает ExportContext->BatchExports.HandlesExportedInCurrentBatch.SetNum(StartNumNetHandleExports)
130   Вызывает ExportContext->BatchExports.NetTokensExportedInCurrentBatch.SetNum(StartNumNetTokenExports)
131   Вызывает ExportContext->BatchExports.NetTokensPendingExportInCurrentBatch.SetNum(StartNumNetTokensPendingExports)
132   Вызывает ExportContext->BatchExports.ReferencesPendingExportInCurrentBatch.SetNum(StartNumPendingExports)
```

<a id="sym-1492333"></a>

## UE::Net::Private::FNetExportRollbackScope::~FNetExportRollbackScope

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 136 · function

```
UE::Net::Private::FNetExportRollbackScope::~FNetExportRollbackScope()
```

AST · строки 136–143

```
139 Если (Context.HasErrorOrOverflow())
141   Вызывает Rollback()
```

<a id="sym-1492334"></a>

## UE::Net::Private::FNetExportContext::FNetExportContext

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 145 · function

```
UE::Net::Private::FNetExportContext::FNetExportContext(const FAcknowledgedExports & InAcknowledgedExports,FBatchExports & InBatchExports)
```

AST · строки 145–149

```
146 Инициализирует — : AcknowledgedExports(InAcknowledgedExports) , BatchExports(InBatchExports)
148 Пустое тело функции.
```

<a id="sym-1492335"></a>

## UE::Net::Private::FNetExportContext::IsExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 151 · function

```
bool UE::Net::Private::FNetExportContext::IsExported(FNetRefHandle Handle) const
```

AST · строки 151–154

```
153 Возвращает AcknowledgedExports.AcknowledgedExportedHandles.Contains(Handle) || (BatchExports.HandlesExportedInCurrentBatch.Find(Handle) != INDEX_NONE)
```

<a id="sym-1492336"></a>

## UE::Net::Private::FNetExportContext::AddExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 156 · function

```
void UE::Net::Private::FNetExportContext::AddExported(FNetRefHandle Handle)
```

Передаёт управление BatchExports.HandlesExportedInCurrentBatch.Add с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает BatchExports.HandlesExportedInCurrentBatch.Add(Handle)
```

<a id="sym-1492337"></a>

## UE::Net::Private::FNetExportContext::IsExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 161 · function

```
bool UE::Net::Private::FNetExportContext::IsExported(FNetToken Token) const
```

AST · строки 161–164

```
163 Возвращает AcknowledgedExports.AcknowledgedExportedNetTokens.Contains(Token) || (BatchExports.NetTokensExportedInCurrentBatch.Find(Token) != INDEX_NONE)
```

<a id="sym-1492338"></a>

## UE::Net::Private::FNetExportContext::AddExported

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 166 · function

```
void UE::Net::Private::FNetExportContext::AddExported(FNetToken Token)
```

Передаёт управление BatchExports.NetTokensExportedInCurrentBatch.Add с аргументами Token. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает BatchExports.NetTokensExportedInCurrentBatch.Add(Token)
```

<a id="sym-1492339"></a>

## UE::Net::Private::FNetExportContext::AddPendingExport

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 171 · function

```
void UE::Net::Private::FNetExportContext::AddPendingExport(const FNetObjectReference & Ref)
```

Передаёт управление BatchExports.ReferencesPendingExportInCurrentBatch.AddUnique с аргументами Ref. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает BatchExports.ReferencesPendingExportInCurrentBatch.AddUnique(Ref)
```

<a id="sym-1492340"></a>

## UE::Net::Private::FNetExportContext::AddPendingExport

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 176 · function

```
void UE::Net::Private::FNetExportContext::AddPendingExport(FNetToken NetToken)
```

Передаёт управление BatchExports.NetTokensPendingExportInCurrentBatch.AddUnique с аргументами NetToken. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает BatchExports.NetTokensPendingExportInCurrentBatch.AddUnique(NetToken)
```

<a id="sym-1492341"></a>

## UE::Net::Private::FNetExportContext::AddPendingExports

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 181 · function

```
void UE::Net::Private::FNetExportContext::AddPendingExports(TArrayView<const FNetToken> NetTokens)
```

AST · строки 181–187

```
183 Перебор — for (const FNetToken& NetToken : NetTokens)
185   Вызывает AddPendingExport(NetToken)
```

<a id="sym-1492342"></a>

## UE::Net::Private::FNetExportContext::IsPendingExport

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetExportContext.h, строка 189 · function

```
bool UE::Net::Private::FNetExportContext::IsPendingExport(const FNetObjectReference & Ref) const
```

Возвращает результат BatchExports.ReferencesPendingExportInCurrentBatch.Contains с аргументами Ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает BatchExports.ReferencesPendingExportInCurrentBatch.Contains(Ref)
```

<a id="sym-1492343"></a>

## UE::Net::FNetJournal::Print

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetJournal.cpp, строка 11 · function

```
FString UE::Net::FNetJournal::Print(const UReplicationSystem * ReplicationSystem) const
```

AST · строки 11–34

```
13 Объявляет — using namespace UE::Net::Private;
15 Объявляет — const FNetRefHandleManager* NetRefHandleManager = ReplicationSystem ? &ReplicationSystem->GetReplicationSystemInternal()->GetNetRefHandleManager() : nullptr;
17 Объявляет — FString Result;
18 Объявляет — const uint32 StoredCount = FMath::Min(NumEntries, JournalSize);
19 Объявляет — const uint32 StartIndex = (NumEntries - StoredCount);
20 Вызывает Result.Appendf(TEXT("ErrorContext:\n"))
22 Объявляет — FNetRefHandle LastNetRefHandle;
23 Цикл — for (uint32 EntryIt = 0U; EntryIt < StoredCount; ++EntryIt)
25   Объявляет — const FJournalEntry& Entry = Entries[(StartIndex + EntryIt) & JournalMask];
26   Если (LastNetRefHandle != Entry.NetRefHandle)
28     Вызывает Result.Appendf(TEXT("%s\n"), NetRefHandleManager ? *NetRefHandleManager->PrintObjectFromNetRefHandle(Entry.NetRefHandle) : *Entry.NetRefHandle.ToString())
29     Записывает в LastNetRefHandle значение Entry.NetRefHandle
31   Вызывает Result.Appendf(TEXT("%u: - BitOffset: %u:%s\n"), EntryIt, Entry.BitOffset, Entry.Name)
33 Возвращает Result
```

<a id="sym-1492344"></a>

## UE::Net::FNetReferenceCollector::Add

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetReferenceCollector.cpp, строка 11 · function

```
void UE::Net::FNetReferenceCollector::Add(const FNetReferenceInfo & ReferenceInfo,const FQuantizedObjectReference & Reference,const FNetSerializerChangeMaskParam & ChangeMaskInfo)
```

AST · строки 11–36

```
13 Если (Reference.IsRemoteReference())
15   Завершает вызов без значения
18 Объявляет — const FNetObjectReference& NetReference = Reference.NetReference;
20 Если (!NetReference.IsValid() && !EnumHasAnyFlags(Traits, ENetReferenceCollectorTraits::IncludeInvalidReferences))
22   Завершает вызов без значения
25 Если (!NetReference.CanBeExported() && EnumHasAnyFlags(Traits, ENetReferenceCollectorTraits::OnlyCollectReferencesThatCanBeExported))
27   Завершает вызов без значения
30 Объявляет — FReferenceInfo RefInfo;
31 Записывает в RefInfo.Info значение ReferenceInfo
32 Записывает в RefInfo.Reference значение NetReference
33 Записывает в RefInfo.ChangeMaskInfo значение ChangeMaskInfo
35 Вызывает ReferenceInfos.Add(MoveTemp(RefInfo))
```

<a id="sym-1492345"></a>

## UE::Net::FNetRoleNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 24 · prototype

```
void UE::Net::FNetRoleNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492352)

<a id="sym-1492346"></a>

## UE::Net::FNetRoleNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 25 · prototype

```
void UE::Net::FNetRoleNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492353)

<a id="sym-1492347"></a>

## UE::Net::FNetRoleNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::FNetRoleNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492354)

<a id="sym-1492348"></a>

## UE::Net::FNetRoleNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 28 · prototype

```
void UE::Net::FNetRoleNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492355)

<a id="sym-1492349"></a>

## UE::Net::FNetRoleNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 30 · prototype

```
bool UE::Net::FNetRoleNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492356)

<a id="sym-1492350"></a>

## UE::Net::FNetRoleNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 31 · prototype

```
bool UE::Net::FNetRoleNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492357)

<a id="sym-1492351"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 38 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FNetRoleNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492352"></a>

## UE::Net::FNetRoleNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 41 · function

```
void UE::Net::FNetRoleNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 41–77

```
43 Если (Context.IsInitializingDefaultState())
45   Завершает вызов без значения
48 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
49 Объявляет — const SourceType Value = *reinterpret_cast<const SourceType*>(Args.Source);
50 Если (Context.GetInternalContext()->bAlwaysSwapRolesOnReplication)
52   Объявляет — FNetSerializeArgs SwapArgs = Args;
54   Объявляет — SourceType* OtherRolePtr = reinterpret_cast<SourceType*>(Args.Source + Config->RelativeInternalOffsetToOtherRole);
55   Объявляет — const SourceType OtherRoleValue = *OtherRolePtr;
57   Если (Context.GetInternalContext()->bDowngradeAutonomousProxyRole & (OtherRoleValue == Config->AutonomousProxyValue))
59     Записывает в *OtherRolePtr значение Config->SimulatedProxyValue
62   Записывает в SwapArgs.Source значение NetSerializerValuePointer(OtherRolePtr)
63   Вызывает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::Serialize(Context, SwapArgs)
65   Записывает в *OtherRolePtr значение OtherRoleValue
67 Иначе
67   Если (Context.GetInternalContext()->bDowngradeAutonomousProxyRole & (Value == Config->AutonomousProxyValue))
69     Объявляет — FNetSerializeArgs DowngradedRoleArgs = Args;
70     Записывает в DowngradedRoleArgs.Source значение NetSerializerValuePointer(&Config->SimulatedProxyValue)
71     Вызывает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::Serialize(Context, DowngradedRoleArgs)
73   Иначе
75     Вызывает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::Serialize(Context, Args)
```

<a id="sym-1492353"></a>

## UE::Net::FNetRoleNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 79 · function

```
void UE::Net::FNetRoleNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 79–87

```
81 Если (Context.IsInitializingDefaultState())
83   Завершает вызов без значения
86 Вызывает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::Deserialize(Context, Args)
```

<a id="sym-1492354"></a>

## UE::Net::FNetRoleNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 89 · function

```
void UE::Net::FNetRoleNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 89–92

```
91 Вызывает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::Quantize(Context, Args)
```

<a id="sym-1492355"></a>

## UE::Net::FNetRoleNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 94 · function

```
void UE::Net::FNetRoleNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 94–102

```
96 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
99 Объявляет — FNetDequantizeArgs RoleSwappingArgs = Args;
100 Обновляет RoleSwappingArgs.Target операцией += с Config->RelativeExternalOffsetToOtherRole
101 Вызывает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::Dequantize(Context, RoleSwappingArgs)
```

<a id="sym-1492356"></a>

## UE::Net::FNetRoleNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 104 · function

```
bool UE::Net::FNetRoleNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 104–107

```
106 Возвращает Private::FIntRangeNetSerializerBase<SourceType, ConfigType>::IsEqual(Context, Args)
```

<a id="sym-1492357"></a>

## UE::Net::FNetRoleNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 109 · function

```
bool UE::Net::FNetRoleNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 109–123

```
111 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
113 Объявляет — const SourceType Value = *reinterpret_cast<const SourceType*>(Args.Source);
116 Объявляет — const SourceType ClampedValue = FMath::Clamp(Value, Config->LowerBound, Config->UpperBound);
117 Если (Value != ClampedValue)
119   Возвращает false
122 Возвращает Config->Enum->IsValidEnumValue(Value)
```

<a id="sym-1492358"></a>

## UE::Net::PartialInitNetRoleSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetRoleNetSerializer.cpp, строка 125 · function

```
bool UE::Net::PartialInitNetRoleSerializerConfig(FNetRoleNetSerializerConfig & OutConfig,const UEnum * Enum)
```

AST · строки 125–154

```
127 Если (FNetRoleNetSerializer::CachedConfig.BitCount == 0)
129   Объявляет — FEnumUint8NetSerializerConfig EnumConfig;
130   Если (!Private::InitEnumNetSerializerConfig(EnumConfig, Enum))
132     Вызывает check(false)
133     Возвращает false
137   Вызывает check(EnumConfig.LowerBound == 0)
139   Объявляет — const int64 AutonomousProxyValue = Enum->GetValueByNameString(TEXT("ROLE_AutonomousProxy"), EGetByNameFlags::CaseSensitive);
140   Вызывает check(AutonomousProxyValue > 0 && AutonomousProxyValue < 256)
141   Объявляет — const int64 SimulatedProxyValue = Enum->GetValueByNameString(TEXT("ROLE_SimulatedProxy"), EGetByNameFlags::CaseSensitive);
142   Вызывает check(SimulatedProxyValue > 0 && SimulatedProxyValue < 256)
144   Записывает в FNetRoleNetSerializer::CachedConfig.LowerBound значение EnumConfig.LowerBound
145   Записывает в FNetRoleNetSerializer::CachedConfig.UpperBound значение EnumConfig.UpperBound
146   Записывает в FNetRoleNetSerializer::CachedConfig.BitCount значение EnumConfig.BitCount
147   Записывает в FNetRoleNetSerializer::CachedConfig.AutonomousProxyValue значение static_cast<uint8>(AutonomousProxyValue)
148   Записывает в FNetRoleNetSerializer::CachedConfig.SimulatedProxyValue значение static_cast<uint8>(SimulatedProxyValue)
149   Записывает в FNetRoleNetSerializer::CachedConfig.Enum значение Enum
152 Записывает в OutConfig значение FNetRoleNetSerializer::CachedConfig
153 Возвращает true
```

<a id="sym-1492359"></a>

## UE::Net::FNetSerializationContext::IsBitStreamOverflown

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 12 · function

```
bool UE::Net::FNetSerializationContext::IsBitStreamOverflown() const
```

AST · строки 12–25

```
14 Если (BitStreamReader != nullptr && BitStreamReader->IsOverflown())
16   Возвращает true
19 Если (BitStreamWriter != nullptr && BitStreamWriter->IsOverflown())
21   Возвращает true
24 Возвращает false
```

<a id="sym-1492360"></a>

## UE::Net::FNetSerializationContext::AddReadJournalEntry

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 27 · function

```
void UE::Net::FNetSerializationContext::AddReadJournalEntry(const TCHAR * Name)
```

AST · строки 27–33

```
29 Если (!HasErrorOrOverflow())
31   Вызывает ReadJournal.AddEntry(Name, BitStreamReader->GetPosBits(), ErrorContext.GetObjectHandle())
```

<a id="sym-1492361"></a>

## UE::Net::FNetSerializationContext::AddReadJournalEntry

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 35 · function

```
void UE::Net::FNetSerializationContext::AddReadJournalEntry(const FNetDebugName * DebugName)
```

AST · строки 35–41

```
37 Если (!HasErrorOrOverflow())
39   Вызывает ReadJournal.AddEntry(DebugName->Name, BitStreamReader->GetPosBits(), ErrorContext.GetObjectHandle())
```

<a id="sym-1492362"></a>

## UE::Net::FNetSerializationContext::PrintReadJournal

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 43 · function

```
FString UE::Net::FNetSerializationContext::PrintReadJournal()
```

Возвращает результат ReadJournal.Print с аргументами InternalContext ? InternalContext->ReplicationSystem : nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает ReadJournal.Print(InternalContext ? InternalContext->ReplicationSystem : nullptr)
```

<a id="sym-1492363"></a>

## UE::Net::FNetSerializationContext::SetBitStreamOverflow

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 48 · function

```
void UE::Net::FNetSerializationContext::SetBitStreamOverflow()
```

AST · строки 48–59

```
50 Если (BitStreamReader != nullptr && !BitStreamReader->IsOverflown())
52   Вызывает BitStreamReader->DoOverflow()
55 Если (BitStreamWriter != nullptr && !BitStreamWriter->IsOverflown())
57   Вызывает BitStreamWriter->DoOverflow()
```

<a id="sym-1492364"></a>

## UE::Net::FNetSerializationContext::GetLocalConnectionUserData

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 61 · function

```
UObject * UE::Net::FNetSerializationContext::GetLocalConnectionUserData(uint32 ConnectionId) const
```

AST · строки 61–81

```
63 Если (InternalContext == nullptr)
65   Возвращает nullptr
68 Объявляет — const UReplicationSystem* ReplicationSystem = InternalContext->ReplicationSystem;
69 Если (ReplicationSystem == nullptr)
71   Возвращает nullptr
74 Если (ConnectionId == UE::Net::InvalidConnectionId)
76   Возвращает nullptr
79 Объявляет — UObject* UserData = ReplicationSystem->GetConnectionUserData(ConnectionId);
80 Возвращает UserData
```

<a id="sym-1492365"></a>

## UE::Net::FNetSerializationContext::GetNetTokenStore

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 83 · function

```
const FNetTokenStore * UE::Net::FNetSerializationContext::GetNetTokenStore() const
```

AST · строки 83–93

```
85 Если (InternalContext == nullptr)
87   Возвращает nullptr
90 Объявляет — const UReplicationSystem* ReplicationSystem = InternalContext->ReplicationSystem;
92 Возвращает ReplicationSystem ? ReplicationSystem->GetNetTokenStore() : nullptr
```

<a id="sym-1492366"></a>

## UE::Net::FNetSerializationContext::GetNetTokenStore

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 95 · function

```
FNetTokenStore * UE::Net::FNetSerializationContext::GetNetTokenStore()
```

AST · строки 95–105

```
97 Если (InternalContext == nullptr)
99   Возвращает nullptr
102 Объявляет — UReplicationSystem* ReplicationSystem = InternalContext->ReplicationSystem;
104 Возвращает ReplicationSystem ? ReplicationSystem->GetNetTokenStore() : nullptr
```

<a id="sym-1492367"></a>

## UE::Net::FNetSerializationContext::GetRemoteNetTokenStoreState

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializationContext.cpp, строка 107 · function

```
const UE::Net::FNetTokenStoreState * UE::Net::FNetSerializationContext::GetRemoteNetTokenStoreState() const
```

Выбирает возвращаемое выражение по условию InternalContext. При истинном условии вычисляется InternalContext->ResolveContext.RemoteNetTokenStoreState, при ложном — nullptr.

AST · строки 107–110

```
109 Возвращает InternalContext ? InternalContext->ResolveContext.RemoteNetTokenStoreState : nullptr
```

<a id="sym-1492368"></a>

## FNetSerializerConfig::~FNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializer.cpp, строка 5 · function

```
FNetSerializerConfig::~FNetSerializerConfig()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-1492369"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::Realloc

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerArrayStorage.cpp, строка 10 · function

```
void * UE::Net::AllocationPolicies::FElementAllocationPolicy::Realloc(FNetSerializationContext & Context,void * Original,SIZE_T Size,uint32 Alignment)
```

AST · строки 10–13

```
12 Возвращает Context.GetInternalContext()->Realloc(Original, Size, Alignment)
```

<a id="sym-1492370"></a>

## UE::Net::AllocationPolicies::FElementAllocationPolicy::Free

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerArrayStorage.cpp, строка 15 · function

```
void UE::Net::AllocationPolicies::FElementAllocationPolicy::Free(FNetSerializationContext & Context,void * Ptr)
```

AST · строки 15–18

```
17 Возвращает Context.GetInternalContext()->Free(Ptr)
```

<a id="sym-1492371"></a>

## UE::Net::FNetSerializerAlignedStorage::AdjustSize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerArrayStorage.cpp, строка 26 · function

```
void UE::Net::FNetSerializerAlignedStorage::AdjustSize(FNetSerializationContext & Context,SizeType InNum,SizeType InAlignment)
```

AST · строки 26–63

```
28 Если (!InNum)
30   Вызывает Free(Context)
31   Завершает вызов без значения
35 Если ((InNum > StorageMaxCapacity) || !IsAligned(Data, InAlignment))
37   Объявляет — void* NewData = Context.GetInternalContext()->Alloc(InNum, InAlignment);
38   Вызывает FMemory::Memzero(NewData, InNum)
40   Если (StorageNum > 0)
42     Вызывает FMemory::Memcpy(NewData, Data, StorageNum)
44   Вызывает Context.GetInternalContext()->Free(Data)
46   Записывает в Data значение static_cast<uint8*>(NewData)
47   Записывает в StorageNum значение InNum
48   Записывает в StorageMaxCapacity значение InNum
49   Записывает в StorageAlignment значение InAlignment
52 Иначе
55   Если (InNum < StorageNum)
57     Вызывает FMemory::Memzero(static_cast<void*>(Data + InNum), StorageNum - InNum)
59   Записывает в StorageNum значение InNum
61   Записывает в StorageAlignment значение InAlignment
```

<a id="sym-1492372"></a>

## UE::Net::FNetSerializerAlignedStorage::Free

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerArrayStorage.cpp, строка 65 · function

```
void UE::Net::FNetSerializerAlignedStorage::Free(FNetSerializationContext & Context)
```

AST · строки 65–76

```
67 Если (Data != nullptr)
69   Вызывает Context.GetInternalContext()->Free(Data)
72 Записывает в Data значение nullptr
73 Записывает в StorageNum значение 0
74 Записывает в StorageMaxCapacity значение 0
75 Записывает в StorageAlignment значение 0
```

<a id="sym-1492373"></a>

## UE::Net::FNetSerializerAlignedStorage::Clone

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerArrayStorage.cpp, строка 78 · function

```
void UE::Net::FNetSerializerAlignedStorage::Clone(FNetSerializationContext & Context,const FNetSerializerAlignedStorage & Source)
```

AST · строки 78–96

```
81 Если (Source.StorageNum > 0)
83   Записывает в Data значение static_cast<uint8*>(Context.GetInternalContext()->Alloc(Source.StorageNum, Source.StorageAlignment))
84   Записывает в StorageNum значение Source.StorageNum
85   Записывает в StorageMaxCapacity значение Source.StorageNum
86   Записывает в StorageAlignment значение Source.StorageAlignment
87   Вызывает FMemory::Memcpy(Data, Source.Data, Source.StorageNum)
89 Иначе
91   Записывает в Data значение nullptr
92   Записывает в StorageNum значение 0
93   Записывает в StorageMaxCapacity значение 0
94   Записывает в StorageAlignment значение 0
```

<a id="sym-1492374"></a>

## UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 11 · function

```
UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates(EFlags Flags)
```

AST · строки 11–19

```
12 Инициализирует — : PreFreezeDelegate(FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate().AddRaw(this, &FNetSerializerRegistryDelegates::PreFreezeNetSerializerRegistry)) , PostFreezeDelegate(FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate().AddRaw(this, &FNetSerializerRegistryDelegates::PostFreezeNetSerializerRegistry))
15 Если ((Flags & EFlags::ShouldBindLoadedModulesUpdatedDelegate) != 0U)
17   Записывает в LoadedModulesUpdatedDelegate значение FInternalNetSerializerDelegates::GetLoadedModulesUpdatedDelegate().AddRaw(this, &FNetSerializerRegistryDelegates::LoadedModulesUpdated)
```

<a id="sym-1492375"></a>

## UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 21 · function

```
UE::Net::FNetSerializerRegistryDelegates::FNetSerializerRegistryDelegates()
```

AST · строки 21–24

```
22 Инициализирует — : FNetSerializerRegistryDelegates(EFlags::None)
23 Пустое тело функции.
```

<a id="sym-1492376"></a>

## UE::Net::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 26 · function

```
UE::Net::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

AST · строки 26–40

```
28 Если (PreFreezeDelegate.IsValid())
30   Вызывает FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate().Remove(PreFreezeDelegate)
32 Если (PostFreezeDelegate.IsValid())
34   Вызывает FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate().Remove(PostFreezeDelegate)
36 Если (LoadedModulesUpdatedDelegate.IsValid())
38   Вызывает FInternalNetSerializerDelegates::GetLoadedModulesUpdatedDelegate().Remove(LoadedModulesUpdatedDelegate)
```

<a id="sym-1492377"></a>

## UE::Net::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 42 · function

```
void UE::Net::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1492378"></a>

## UE::Net::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 46 · function

```
void UE::Net::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1492379"></a>

## UE::Net::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 50 · function

```
void UE::Net::FNetSerializerRegistryDelegates::OnLoadedModulesUpdated()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1492380"></a>

## UE::Net::FNetSerializerRegistryDelegates::PreFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 54 · function

```
void UE::Net::FNetSerializerRegistryDelegates::PreFreezeNetSerializerRegistry()
```

AST · строки 54–59

```
56 Вызывает OnPreFreezeNetSerializerRegistry()
57 Вызывает FInternalNetSerializerDelegates::GetPreFreezeNetSerializerRegistryDelegate().Remove(PreFreezeDelegate)
58 Вызывает PreFreezeDelegate.Reset()
```

<a id="sym-1492381"></a>

## UE::Net::FNetSerializerRegistryDelegates::PostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 61 · function

```
void UE::Net::FNetSerializerRegistryDelegates::PostFreezeNetSerializerRegistry()
```

AST · строки 61–66

```
63 Вызывает OnPostFreezeNetSerializerRegistry()
64 Вызывает FInternalNetSerializerDelegates::GetPostFreezeNetSerializerRegistryDelegate().Remove(PostFreezeDelegate)
65 Вызывает PostFreezeDelegate.Reset()
```

<a id="sym-1492382"></a>

## UE::Net::FNetSerializerRegistryDelegates::LoadedModulesUpdated

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializerDelegates.cpp, строка 68 · function

```
void UE::Net::FNetSerializerRegistryDelegates::LoadedModulesUpdated()
```

Передаёт управление OnLoadedModulesUpdated без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает OnLoadedModulesUpdated()
```

<a id="sym-1492383"></a>

## FStructNetSerializerConfig::FStructNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializers.cpp, строка 8 · function

```
FStructNetSerializerConfig::FStructNetSerializerConfig()
```

AST · строки 8–12

```
9 Инициализирует — : FNetSerializerConfig()
11 Записывает в ConfigTraits значение ENetSerializerConfigTraits::NeedDestruction
```

<a id="sym-1492384"></a>

## FStructNetSerializerConfig::~FStructNetSerializerConfig

Source/Runtime/Net/Iris/Private/Iris/Serialization/NetSerializers.cpp, строка 14 · prototype

```
FStructNetSerializerConfig::~FStructNetSerializerConfig()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492385"></a>

## UE::Net::FNopNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 15 · function

```
void UE::Net::FNopNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1492386"></a>

## UE::Net::FNopNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 16 · function

```
void UE::Net::FNopNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1492387"></a>

## UE::Net::FNopNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 18 · function

```
void UE::Net::FNopNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1492388"></a>

## UE::Net::FNopNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 19 · function

```
void UE::Net::FNopNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1492389"></a>

## UE::Net::FNopNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 21 · function

```
void UE::Net::FNopNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1492390"></a>

## UE::Net::FNopNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 22 · function

```
void UE::Net::FNopNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1492391"></a>

## UE::Net::FNopNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 24 · function

```
bool UE::Net::FNopNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1492392"></a>

## UE::Net::FNopNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 25 · function

```
bool UE::Net::FNopNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1492393"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/NopNetSerializer.cpp, строка 32 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FNopNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492394"></a>

## UE::Net::WriteNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 29 · function

```
void UE::Net::WriteNetRefHandle(FNetSerializationContext & Context,const FNetRefHandle Handle)
```

AST · строки 29–42

```
31 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
33 Если (Handle.IsValid())
35   Вызывает Writer->WriteBool(true)
36   Вызывает WritePackedUint64(Writer, Handle.GetId())
38 Иначе
40   Вызывает Writer->WriteBool(false)
```

<a id="sym-1492395"></a>

## UE::Net::ReadNetRefHandle

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 44 · function

```
FNetRefHandle UE::Net::ReadNetRefHandle(FNetSerializationContext & Context)
```

AST · строки 44–57

```
46 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
48 Если (Reader->ReadBool())
50   Объявляет — const uint64 NetId = ReadPackedUint64(Reader);
51   Если (!Reader->IsOverflown())
53     Возвращает Private::FNetRefHandleManager::MakeNetRefHandleFromId(NetId)
56 Возвращает FNetRefHandle()
```

<a id="sym-1492396"></a>

## UE::Net::ReadFullNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 59 · function

```
void UE::Net::ReadFullNetObjectReference(FNetSerializationContext & Context,FNetObjectReference & Reference)
```

AST · строки 59–63

```
62 Вызывает Context.GetInternalContext()->ObjectReferenceCache->ReadFullReference(Context, Reference)
```

<a id="sym-1492397"></a>

## UE::Net::WriteFullNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 65 · function

```
void UE::Net::WriteFullNetObjectReference(FNetSerializationContext & Context,const FNetObjectReference & Reference)
```

AST · строки 65–69

```
68 Вызывает Context.GetInternalContext()->ObjectReferenceCache->WriteFullReference(Context, Reference)
```

<a id="sym-1492398"></a>

## UE::Net::Private::ReadNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 76 · function

```
void UE::Net::Private::ReadNetObjectReference(FNetSerializationContext & Context,FNetObjectReference & Reference)
```

AST · строки 76–88

```
78 Объявляет — FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
80 Если (InternalContext->bInlineObjectReferenceExports == 0U)
82   Вызывает InternalContext->ObjectReferenceCache->ReadReference(Context, Reference)
84 Иначе
86   Вызывает InternalContext->ObjectReferenceCache->ReadFullReference(Context, Reference)
```

<a id="sym-1492399"></a>

## UE::Net::Private::WriteNetObjectReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 90 · function

```
void UE::Net::Private::WriteNetObjectReference(FNetSerializationContext & Context,const FNetObjectReference & Reference)
```

AST · строки 90–102

```
92 Объявляет — FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
94 Если (InternalContext->bInlineObjectReferenceExports == 0U)
96   Вызывает InternalContext->ObjectReferenceCache->WriteReference(Context, Reference)
98 Иначе
100   Вызывает InternalContext->ObjectReferenceCache->WriteFullReference(Context, Reference)
```

<a id="sym-1492400"></a>

## UE::Net::Private::AllocateRemoteReferenceStorage

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 104 · function

```
void UE::Net::Private::AllocateRemoteReferenceStorage(FQuantizedObjectReference & QuantizedReference,FInternalNetSerializationContext & InternalContext)
```

AST · строки 104–108

```
106 Записывает в QuantizedReference.RemoteReferencePtr значение static_cast<FQuantizedRemoteObjectReference*>(InternalContext.Alloc(sizeof(FQuantizedRemoteObjectReference), alignof(FQuantizedRemoteObjectReference)))
107 Вызывает FMemory::Memset(QuantizedReference.RemoteReferencePtr, 0, sizeof(FQuantizedRemoteObjectReference))
```

<a id="sym-1492401"></a>

## UE::Net::Private::FObjectNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 119 · prototype

```
void UE::Net::Private::FObjectNetSerializerBase::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492430)

<a id="sym-1492402"></a>

## UE::Net::Private::FObjectNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 120 · prototype

```
void UE::Net::Private::FObjectNetSerializerBase::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492431)

<a id="sym-1492403"></a>

## UE::Net::Private::FObjectNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 122 · prototype

```
void UE::Net::Private::FObjectNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492432)

<a id="sym-1492404"></a>

## UE::Net::Private::FObjectNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 123 · prototype

```
void UE::Net::Private::FObjectNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492433)

<a id="sym-1492405"></a>

## UE::Net::Private::FObjectNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 125 · prototype

```
bool UE::Net::Private::FObjectNetSerializerBase::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492434)

<a id="sym-1492406"></a>

## UE::Net::Private::FObjectNetSerializerBase::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 127 · prototype

```
void UE::Net::Private::FObjectNetSerializerBase::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492435)

<a id="sym-1492407"></a>

## UE::Net::Private::FObjectNetSerializerBase::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 128 · prototype

```
void UE::Net::Private::FObjectNetSerializerBase::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492436)

<a id="sym-1492408"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 133 · function

```
UObject * UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue(UObject * Value)
```

AST · строки 133–133

```
133 Возвращает Value
```

<a id="sym-1492409"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 134 · function

```
TObjectPtr<UObject> UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue(UObject * Value)
```

AST · строки 134–134

```
134 Возвращает Value
```

<a id="sym-1492410"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetValidatedRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 135 · prototype

```
UObject * UE::Net::Private::FObjectNetSerializerBase::GetValidatedRawPtrValue(UObject * Value,const UClass * PropertyClass)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492437)

<a id="sym-1492411"></a>

## UE::Net::Private::FObjectNetSerializerBase::SetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 137 · function

```
void UE::Net::Private::FObjectNetSerializerBase::SetRawPtrValue(UObject * & Dst,UObject * Value)
```

Выполняет присваивание Dst из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–137

```
137 Записывает в Dst значение Value
```

<a id="sym-1492412"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 140 · function

```
UObject * UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue(const TObjectPtr<UObject> & Value)
```

AST · строки 140–140

```
140 Возвращает Value
```

<a id="sym-1492413"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 141 · function

```
const TObjectPtr<UObject> & UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue(const TObjectPtr<UObject> & Value)
```

Границы Ctags · строки 141–141

```
141 Возвращает Value
```

<a id="sym-1492414"></a>

## UE::Net::Private::FObjectNetSerializerBase::SetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 143 · function

```
void UE::Net::Private::FObjectNetSerializerBase::SetRawPtrValue(TObjectPtr<UObject> & Dst,UObject * Value)
```

Выполняет присваивание Dst из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–143

```
143 Записывает в Dst значение Value
```

<a id="sym-1492415"></a>

## UE::Net::Private::FObjectNetSerializerBase::SetObjectPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 144 · function

```
void UE::Net::Private::FObjectNetSerializerBase::SetObjectPtrValue(TObjectPtr<UObject> & Dst,const FRemoteObjectReference & Value)
```

AST · строки 144–144

```
144 Записывает в Dst значение TObjectPtr<UObject>(Value.ToObjectPtr())
```

<a id="sym-1492416"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 147 · function

```
UObject * UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue(const TWeakObjectPtr<UObject> & Value)
```

Возвращает результат Value.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает Value.Get()
```

<a id="sym-1492417"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 148 · function

```
const TWeakObjectPtr<UObject> & UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue(const TWeakObjectPtr<UObject> & Value)
```

Границы Ctags · строки 148–148

```
148 Возвращает Value
```

<a id="sym-1492418"></a>

## UE::Net::Private::FObjectNetSerializerBase::SetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 150 · function

```
void UE::Net::Private::FObjectNetSerializerBase::SetRawPtrValue(TWeakObjectPtr<UObject> & Dst,UObject * Value)
```

AST · строки 150–150

```
150 Записывает в Dst значение TWeakObjectPtr<UObject>(Value)
```

<a id="sym-1492419"></a>

## UE::Net::Private::FObjectNetSerializerBase::SetObjectPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 152 · function

```
void UE::Net::Private::FObjectNetSerializerBase::SetObjectPtrValue(TWeakObjectPtr<UObject> & Dst,const FRemoteObjectReference & Value)
```

AST · строки 152–152

```
152 Записывает в Dst значение TWeakObjectPtr<UObject>(Value.GetRemoteId())
```

<a id="sym-1492420"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 156 · function

```
UObject * UE::Net::Private::FObjectNetSerializerBase::GetRawPtrValue(const FScriptInterface & Value)
```

Возвращает результат Value.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает Value.GetObject()
```

<a id="sym-1492421"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 157 · function

```
const TObjectPtr<UObject> & UE::Net::Private::FObjectNetSerializerBase::GetObjectPtrValue(FScriptInterface & Value)
```

Возвращает результат Value.GetObjectRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 157–157

```
157 Возвращает Value.GetObjectRef()
```

<a id="sym-1492422"></a>

## UE::Net::Private::FObjectNetSerializerBase::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 159 · prototype

```
UObject * UE::Net::Private::FObjectNetSerializerBase::ResolveObjectReference(FNetSerializationContext &,const FNetObjectReference &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492438)

<a id="sym-1492423"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 178 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FObjectNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492424"></a>

## UE::Net::FObjectPtrNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 187 · prototype

```
bool UE::Net::FObjectPtrNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492439)

<a id="sym-1492425"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 190 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FObjectPtrNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492426"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 200 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FWeakObjectNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492427"></a>

## UE::Net::FScriptInterfaceNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 207 · prototype

```
void UE::Net::FScriptInterfaceNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492440)

<a id="sym-1492428"></a>

## UE::Net::FScriptInterfaceNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 209 · prototype

```
bool UE::Net::FScriptInterfaceNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492441)

<a id="sym-1492429"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 212 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FScriptInterfaceNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492430"></a>

## UE::Net::Private::FObjectNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 241 · function

```
void UE::Net::Private::FObjectNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 241–268

```
243 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
245 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
247 Если (!TObjectNetSerializerTraits<T>::bCanSerializeRemoteReference && Source.IsRemoteReference())
249   Вызывает UE_LOGF(LogIris, Error, "FObjectNetSerializerBase::Serialize: traits disallow remote references but trying to serialize a remote reference: %ls", *Source.ToString())
250   Вызывает Context.SetError(GNetError_InvalidNetHandle)
251   Завершает вызов без значения
254 Если (Source.IsNetReference())
256   Вызывает Writer->WriteBool(true)
257   Вызывает WriteNetObjectReference(Context, Source.NetReference)
259 Иначе
261   Вызывает Writer->WriteBool(false)
263   Объявляет — FNetSerializeArgs SerializeArgs = Args;
264   Записывает в SerializeArgs.NetSerializerConfig значение RemoteObjectReferenceNetSerializerConfig
265   Записывает в SerializeArgs.Source значение NetSerializerValuePointer(Source.RemoteReferencePtr)
266   Вызывает RemoteObjectReferenceNetSerializer->Serialize(Context, SerializeArgs)
```

<a id="sym-1492431"></a>

## UE::Net::Private::FObjectNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 271 · function

```
void UE::Net::Private::FObjectNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 271–306

```
273 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
275 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
277 Объявляет — const bool bIsNetObjectReference = Reader->ReadBool();
279 Если (!TObjectNetSerializerTraits<T>::bCanSerializeRemoteReference && !bIsNetObjectReference)
281   Вызывает UE_LOGF(LogIris, Error, "FObjectNetSerializerBase::Deserialize: traits disallow remote references but trying to deserialize a remote reference")
282   Вызывает Context.SetError(GNetError_InvalidNetHandle)
283   Завершает вызов без значения
286 Если (bIsNetObjectReference)
288   Объявляет — FNetObjectReference Ref;
290   Вызывает ReadNetObjectReference(Context, Ref)
291   Вызывает Target.SetNetReference(Context, Args, Ref)
293 Иначе
296   Если (!Target.RemoteReferencePtr)
298     Вызывает AllocateRemoteReferenceStorage(Target, *Context.GetInternalContext())
301   Объявляет — FNetDeserializeArgs InternalArgs = Args;
302   Записывает в InternalArgs.NetSerializerConfig значение RemoteObjectReferenceNetSerializerConfig
303   Записывает в InternalArgs.Target значение NetSerializerValuePointer(Target.RemoteReferencePtr)
304   Вызывает RemoteObjectReferenceNetSerializer->Deserialize(Context, InternalArgs)
```

<a id="sym-1492432"></a>

## UE::Net::Private::FObjectNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 309 · function

```
void UE::Net::Private::FObjectNetSerializerBase::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 309–355

```
311 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
312 Объявляет — T& Source = *reinterpret_cast<T*>(Args.Source);
319 Объявляет — const FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
320 Если (TObjectNetSerializerTraits<T>::bCanSerializeRemoteReference && InternalContext->bSerializeObjectReferencesAsRemoteIds)
322   Если (!Target.RemoteReferencePtr)
324     Вызывает AllocateRemoteReferenceStorage(Target, *Context.GetInternalContext())
327   Объявляет — FRemoteObjectReference SourceReference = Context.IsInitializingDefaultState() ? FRemoteObjectReference() : FRemoteObjectReference(GetObjectPtrValue(Source));
329   Объявляет — FNetQuantizeArgs InternalArgs = Args;
330   Записывает в InternalArgs.NetSerializerConfig значение RemoteObjectReferenceNetSerializerConfig
331   Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceReference)
332   Записывает в InternalArgs.Target значение NetSerializerValuePointer(Target.RemoteReferencePtr)
333   Вызывает RemoteObjectReferenceNetSerializer->Quantize(Context, InternalArgs)
335 Иначе
337   Объявляет — UObject* SourceObject = GetRawPtrValue(Source);
338   Объявляет — UReplicationSystem* ReplicationSystem = InternalContext->ReplicationSystem;
340   Объявляет — FNetObjectReference Reference;
341   Если (!Context.IsInitializingDefaultState())
343     Если (InternalContext->bForceObjectPathSerialization)
345       Записывает в Reference значение InternalContext->ObjectReferenceCache->GetOrCreateObjectReferenceUsingPath(SourceObject, ReplicationSystem)
347     Иначе
349       Записывает в Reference значение InternalContext->ObjectReferenceCache->GetOrCreateObjectReference(SourceObject, ReplicationSystem)
353   Вызывает Target.SetNetReference(Context, Args, Reference)
```

<a id="sym-1492433"></a>

## UE::Net::Private::FObjectNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 358 · function

```
void UE::Net::Private::FObjectNetSerializerBase::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 358–390

```
360 Объявляет — const FObjectNetSerializerConfig& Config = *static_cast<const FObjectNetSerializerConfig*>(Args.NetSerializerConfig);
361 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
362 Объявляет — T& Target = *reinterpret_cast<T*>(Args.Target);
364 Если (Source.IsNetReference())
366   Объявляет — UObject* DequantizedObject = ResolveObjectReference(Context, Source.NetReference);
367   Вызывает SetRawPtrValue(Target, GetValidatedRawPtrValue(DequantizedObject, Config.PropertyClass))
368   Завершает вызов без значения
372 Если (TObjectNetSerializerTraits<T>::bCanSerializeRemoteReference)
374   Объявляет — FRemoteObjectReference DequantizedRemoteReference;
376   Объявляет — FNetDequantizeArgs InternalArgs = Args;
377   Записывает в InternalArgs.NetSerializerConfig значение RemoteObjectReferenceNetSerializerConfig
378   Записывает в InternalArgs.Source значение NetSerializerValuePointer(Source.RemoteReferencePtr)
379   Записывает в InternalArgs.Target значение NetSerializerValuePointer(&DequantizedRemoteReference)
380   Вызывает RemoteObjectReferenceNetSerializer->Dequantize(Context, InternalArgs)
382   Вызывает SetObjectPtrValue(Target, DequantizedRemoteReference)
384 Иначе
386   Вызывает UE_LOGF(LogIris, Error, "FObjectNetSerializerBase::Dequantize: source is a remote ref but target type doesn't support remote refs.")
387   Вызывает Context.SetError(GNetError_InvalidNetHandle)
388   Завершает вызов без значения
```

<a id="sym-1492434"></a>

## UE::Net::Private::FObjectNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 393 · function

```
bool UE::Net::Private::FObjectNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 393–409

```
395 Если (Args.bStateIsQuantized)
397   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
398   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
400   Возвращает Value0 == Value1
402 Иначе
404   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
405   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
407   Возвращает Value0 == Value1
```

<a id="sym-1492435"></a>

## UE::Net::Private::FObjectNetSerializerBase::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 412 · function

```
void UE::Net::Private::FObjectNetSerializerBase::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 412–428

```
414 Объявляет — QuantizedType& SourceValue = *reinterpret_cast<QuantizedType*>(Args.Source);
415 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
417 Если (SourceValue.IsRemoteReference())
420   Вызывает AllocateRemoteReferenceStorage(TargetValue, *Context.GetInternalContext())
422   Объявляет — FNetCloneDynamicStateArgs InternalArgs = Args;
423   Записывает в InternalArgs.NetSerializerConfig значение RemoteObjectReferenceNetSerializerConfig
424   Записывает в InternalArgs.Source значение NetSerializerValuePointer(SourceValue.RemoteReferencePtr)
425   Записывает в InternalArgs.Target значение NetSerializerValuePointer(TargetValue.RemoteReferencePtr)
426   Вызывает RemoteObjectReferenceNetSerializer->CloneDynamicState(Context, InternalArgs)
```

<a id="sym-1492436"></a>

## UE::Net::Private::FObjectNetSerializerBase::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 431 · function

```
void UE::Net::Private::FObjectNetSerializerBase::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 431–436

```
433 Объявляет — QuantizedType& SourceValue = *reinterpret_cast<QuantizedType*>(Args.Source);
435 Вызывает SourceValue.FreeRemoteReference(Context, Args)
```

<a id="sym-1492437"></a>

## UE::Net::Private::FObjectNetSerializerBase::GetValidatedRawPtrValue

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 439 · function

```
UObject * UE::Net::Private::FObjectNetSerializerBase::GetValidatedRawPtrValue(UObject * Value,const UClass * PropertyClass)
```

AST · строки 439–450

```
441 Если (PropertyClass && Value && !Value->IsA(PropertyClass))
443   Вызывает UE_LOGF(LogIris, Warning, "Forged object: got %ls, expecting %ls", *Value->GetFullName(), *PropertyClass->GetFullName())
444   Возвращает nullptr
446 Иначе
448   Возвращает Value
```

<a id="sym-1492438"></a>

## UE::Net::Private::FObjectNetSerializerBase::ResolveObjectReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 453 · function

```
UObject * UE::Net::Private::FObjectNetSerializerBase::ResolveObjectReference(FNetSerializationContext & Context,const FNetObjectReference & NetObjectReference)
```

AST · строки 453–459

```
455 Объявляет — const FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
457 Объявляет — UObject* Object = InternalContext->ObjectReferenceCache ? InternalContext->ObjectReferenceCache->ResolveObjectReference(NetObjectReference, InternalContext->ResolveContext) : nullptr;
458 Возвращает Object
```

<a id="sym-1492439"></a>

## UE::Net::FObjectPtrNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 467 · function

```
bool UE::Net::FObjectPtrNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 467–485

```
469 Если (Args.bStateIsQuantized)
471   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
472   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
474   Возвращает Value0 == Value1
476 Иначе
478   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
479   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
483   Возвращает Value0.GetHandle() == Value1.GetHandle()
```

<a id="sym-1492440"></a>

## UE::Net::FScriptInterfaceNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 488 · function

```
void UE::Net::FScriptInterfaceNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 488–526

```
490 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
491 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
493 Объявляет — UObject* Object = nullptr;
495 Если (Source.IsNetReference())
497   Записывает в Object значение ResolveObjectReference(Context, Source.NetReference)
499 Иначе
501   Объявляет — FRemoteObjectReference DequantizedRemoteReference;
503   Объявляет — FNetDequantizeArgs InternalArgs = Args;
504   Записывает в InternalArgs.NetSerializerConfig значение RemoteObjectReferenceNetSerializerConfig
505   Записывает в InternalArgs.Source значение NetSerializerValuePointer(Source.RemoteReferencePtr)
506   Записывает в InternalArgs.Target значение NetSerializerValuePointer(&DequantizedRemoteReference)
507   Вызывает RemoteObjectReferenceNetSerializer->Dequantize(Context, InternalArgs)
509   Записывает в Object значение DequantizedRemoteReference.Resolve()
512 Если (Object != nullptr)
514   Объявляет — const FScriptInterfaceNetSerializerConfig& Config = *static_cast<const FScriptInterfaceNetSerializerConfig*>(Args.NetSerializerConfig);
515   Объявляет — UClass* ConfigInterfaceClass = Config.PropertyClass;
516   Объявляет — void* Interface = Object->GetInterfaceAddress(ConfigInterfaceClass);
518   Вызывает Target.SetObject(Object)
519   Вызывает Target.SetInterface(Interface)
521 Иначе
524   Вызывает Target.SetObject(Object)
```

<a id="sym-1492441"></a>

## UE::Net::FScriptInterfaceNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/ObjectNetSerializer.cpp, строка 528 · function

```
bool UE::Net::FScriptInterfaceNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 528–550

```
530 Объявляет — const SourceType& Value = *reinterpret_cast<const SourceType*>(Args.Source);
531 Если (UObject* Object = Value.GetObject())
533   Объявляет — void* Interface = Value.GetInterface();
534   Объявляет — const FScriptInterfaceNetSerializerConfig& Config = *static_cast<const FScriptInterfaceNetSerializerConfig*>(Args.NetSerializerConfig);
535   Объявляет — UClass* ConfigInterfaceClass = Config.PropertyClass;
536   Если (Interface != Object->GetInterfaceAddress(ConfigInterfaceClass))
538     Возвращает false
541 Иначе
543   Если (Value.GetInterface() != nullptr)
545     Возвращает false
549 Возвращает true
```

<a id="sym-1492442"></a>

## UE::Net::FOptionalPropertyNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 42 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492457)

<a id="sym-1492443"></a>

## UE::Net::FOptionalPropertyNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 43 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492458)

<a id="sym-1492444"></a>

## UE::Net::FOptionalPropertyNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 45 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492459)

<a id="sym-1492445"></a>

## UE::Net::FOptionalPropertyNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 46 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492460)

<a id="sym-1492446"></a>

## UE::Net::FOptionalPropertyNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 48 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492463)

<a id="sym-1492447"></a>

## UE::Net::FOptionalPropertyNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 49 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492464)

<a id="sym-1492448"></a>

## UE::Net::FOptionalPropertyNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 51 · prototype

```
bool UE::Net::FOptionalPropertyNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492466)

<a id="sym-1492449"></a>

## UE::Net::FOptionalPropertyNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 52 · prototype

```
bool UE::Net::FOptionalPropertyNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492467)

<a id="sym-1492450"></a>

## UE::Net::FOptionalPropertyNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 54 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492468)

<a id="sym-1492451"></a>

## UE::Net::FOptionalPropertyNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 55 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492469)

<a id="sym-1492452"></a>

## UE::Net::FOptionalPropertyNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 57 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492470)

<a id="sym-1492453"></a>

## UE::Net::FOptionalPropertyNetSerializer::Apply

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::Apply(FNetSerializationContext &,const FNetApplyArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492465)

<a id="sym-1492454"></a>

## UE::Net::FOptionalPropertyNetSerializer::Reset

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 64 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::Reset(FNetSerializationContext &,const ConfigType *,QuantizedType &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492461)

Комментарий исходника

```
Frees dynamic memory allocated and reset the entire quantized state to default.
```

<a id="sym-1492455"></a>

## UE::Net::FOptionalPropertyNetSerializer::InternalFreeOptionalPropertyData

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 65 · prototype

```
void UE::Net::FOptionalPropertyNetSerializer::InternalFreeOptionalPropertyData(FNetSerializationContext &,const ConfigType *,QuantizedType &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492462)

<a id="sym-1492456"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 68 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FOptionalPropertyNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492457"></a>

## UE::Net::FOptionalPropertyNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 70 · function

```
void UE::Net::FOptionalPropertyNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 70–92

```
72 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
73 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
74 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
76 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
78 Объявляет — const bool bIsSet = Source.OptionalPropertyData.GetData() != nullptr;
79 Если (Writer->WriteBool(bIsSet))
81   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
82   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
84   Объявляет — FNetSerializeArgs MemberArgs;
85   Записывает в MemberArgs.Version значение 0
86   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
87   Записывает в MemberArgs.Source значение NetSerializerValuePointer(Source.OptionalPropertyData.GetData())
88   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
90   Вызывает Serializer->Serialize(Context, MemberArgs)
```

<a id="sym-1492458"></a>

## UE::Net::FOptionalPropertyNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 94 · function

```
void UE::Net::FOptionalPropertyNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 94–126

```
96 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
97 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
98 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
100 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
102 Объявляет — const bool bIsSet = Reader->ReadBool();
103 Если (bIsSet)
105   Если (Target.OptionalPropertyData.Num() == 0)
107     Вызывает Target.OptionalPropertyData.AdjustSize(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
110   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
111   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
113   Объявляет — FNetDeserializeArgs MemberArgs;
114   Записывает в MemberArgs.Version значение 0
115   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
116   Записывает в MemberArgs.Target значение NetSerializerValuePointer(Target.OptionalPropertyData.GetData())
117   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
119   Вызывает Serializer->Deserialize(Context, MemberArgs)
121 Иначе
124   Вызывает Reset(Context, Config, Target)
```

<a id="sym-1492459"></a>

## UE::Net::FOptionalPropertyNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 128 · function

```
void UE::Net::FOptionalPropertyNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 128–164

```
130 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
131 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
133 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
135 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
136 Объявляет — const QuantizedType& Prev = *reinterpret_cast<const QuantizedType*>(Args.Prev);
138 Объявляет — const bool bIsSourceSet = Source.OptionalPropertyData.Num() > 0;
139 Объявляет — const bool bIsPrevSet = Prev.OptionalPropertyData.Num() > 0;
142 Если (Writer->WriteBool(bIsSourceSet != bIsPrevSet))
144   Вызывает Serialize(Context, Args)
145   Завершает вызов без значения
148 Если (!bIsSourceSet)
150   Завершает вызов без значения
153 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
154 Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
156 Объявляет — FNetSerializeDeltaArgs MemberArgs;
157 Записывает в MemberArgs.Version значение 0
158 Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
159 Записывает в MemberArgs.Source значение NetSerializerValuePointer(Source.OptionalPropertyData.GetData())
160 Записывает в MemberArgs.Prev значение NetSerializerValuePointer(Prev.OptionalPropertyData.GetData())
161 Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
163 Вызывает Serializer->SerializeDelta(Context, MemberArgs)
```

<a id="sym-1492460"></a>

## UE::Net::FOptionalPropertyNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 166 · function

```
void UE::Net::FOptionalPropertyNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 166–205

```
168 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
169 Если (const bool bIsSetDiffers = Reader->ReadBool())
171   Вызывает Deserialize(Context, Args)
172   Завершает вызов без значения
175 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
176 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
178 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
179 Объявляет — const QuantizedType& Prev = *reinterpret_cast<const QuantizedType*>(Args.Prev);
180 Объявляет — const bool bIsPrevSet = Prev.OptionalPropertyData.Num() > 0;
183 Если (!bIsPrevSet)
185   Вызывает Reset(Context, Config, Target)
186   Завершает вызов без значения
189 Если (Target.OptionalPropertyData.Num() == 0)
191   Вызывает Target.OptionalPropertyData.AdjustSize(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
194 Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
195 Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
197 Объявляет — FNetDeserializeDeltaArgs MemberArgs;
198 Записывает в MemberArgs.Version значение 0
199 Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
200 Записывает в MemberArgs.Target значение NetSerializerValuePointer(Target.OptionalPropertyData.GetData())
201 Записывает в MemberArgs.Prev значение NetSerializerValuePointer(Prev.OptionalPropertyData.GetData())
202 Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
204 Вызывает Serializer->DeserializeDelta(Context, MemberArgs)
```

<a id="sym-1492461"></a>

## UE::Net::FOptionalPropertyNetSerializer::Reset

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 207 · function

```
void UE::Net::FOptionalPropertyNetSerializer::Reset(FNetSerializationContext & Context,const ConfigType * Config,QuantizedType & Value)
```

AST · строки 207–212

```
209 Вызывает InternalFreeOptionalPropertyData(Context, Config, Value)
210 Вызывает Value.OptionalPropertyData.Free(Context)
211 Вызывает FMemory::Memzero(&Value, sizeof(QuantizedType))
```

<a id="sym-1492462"></a>

## UE::Net::FOptionalPropertyNetSerializer::InternalFreeOptionalPropertyData

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 214 · function

```
void UE::Net::FOptionalPropertyNetSerializer::InternalFreeOptionalPropertyData(FNetSerializationContext & Context,const ConfigType * Config,QuantizedType & Value)
```

AST · строки 214–228

```
216 Если (Value.OptionalPropertyData.Num() > 0 && EnumHasAnyFlags(Config->StateDescriptor->Traits, EReplicationStateTraits::HasDynamicState))
218   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Config->StateDescriptor->MemberSerializerDescriptors[0];
219   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
221   Объявляет — FNetFreeDynamicStateArgs MemberArgs;
222   Записывает в MemberArgs.Version значение 0
223   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
224   Записывает в MemberArgs.Source значение NetSerializerValuePointer(Value.OptionalPropertyData.GetData())
226   Вызывает Serializer->FreeDynamicState(Context, MemberArgs)
```

<a id="sym-1492463"></a>

## UE::Net::FOptionalPropertyNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 230 · function

```
void UE::Net::FOptionalPropertyNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 230–264

```
232 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
234 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
235 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
237 Объявляет — const FOptionalProperty* OptionalProperty = Config->Property.Get();
238 Если (OptionalProperty->IsSet(reinterpret_cast<const void*>(Args.Source)))
240   Если (Target.OptionalPropertyData.Num() == 0)
242     Вызывает Target.OptionalPropertyData.AdjustSize(Context, Descriptor->InternalSize, Descriptor->InternalAlignment)
245   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
246   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
248   Объявляет — FNetQuantizeArgs MemberArgs;
249   Записывает в MemberArgs.Version значение 0
250   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
251   Записывает в MemberArgs.Source значение NetSerializerValuePointer(OptionalProperty->GetValuePointerForRead(reinterpret_cast<const void*>(Args.Source)))
252   Записывает в MemberArgs.Target значение NetSerializerValuePointer(Target.OptionalPropertyData.GetData())
253   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
255   Вызывает Serializer->Quantize(Context, MemberArgs)
257   Завершает вызов без значения
259 Иначе
262   Вызывает Reset(Context, Config, Target)
```

<a id="sym-1492464"></a>

## UE::Net::FOptionalPropertyNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 266 · function

```
void UE::Net::FOptionalPropertyNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 266–295

```
268 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
269 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
270 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
272 Объявляет — const FOptionalProperty* OptionalProperty = Config->Property.Get();
274 Если (Source.OptionalPropertyData.Num() > 0)
276   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
277   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
279   Объявляет — FNetDequantizeArgs MemberArgs;
280   Записывает в MemberArgs.Version значение 0
281   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
282   Записывает в MemberArgs.Source значение NetSerializerValuePointer(Source.OptionalPropertyData.GetData())
283   Записывает в MemberArgs.Target значение NetSerializerValuePointer(OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(reinterpret_cast<void*>(Args.Target)))
284   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
286   Вызывает Serializer->Dequantize(Context, MemberArgs)
288   Если (!Context.HasError())
290     Завершает вызов без значения
294 Вызывает OptionalProperty->MarkUnset(reinterpret_cast<void*>(Args.Target))
```

<a id="sym-1492465"></a>

## UE::Net::FOptionalPropertyNetSerializer::Apply

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 297 · function

```
void UE::Net::FOptionalPropertyNetSerializer::Apply(FNetSerializationContext & Context,const FNetApplyArgs & Args)
```

AST · строки 297–314

```
299 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
300 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
302 Объявляет — const FOptionalProperty* OptionalProperty = Config->Property.Get();
303 Если (OptionalProperty->IsSet(reinterpret_cast<const void*>(Args.Source)))
305   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
306   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
308   Вызывает UE::Net::Private::InternalApplyPropertyValue(Descriptor, 0, static_cast<uint8*>(OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(reinterpret_cast<void*>(Args.Target))), static_cast<uint8*>(OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(reinterpret_cast<void*>(Args.Source))))
310 Иначе
312   Вызывает OptionalProperty->MarkUnset(reinterpret_cast<void*>(Args.Target))
```

<a id="sym-1492466"></a>

## UE::Net::FOptionalPropertyNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 317 · function

```
bool UE::Net::FOptionalPropertyNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 317–357

```
319 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
320 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
322 Если (Args.bStateIsQuantized)
324   Объявляет — const QuantizedType& Source0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
325   Объявляет — const QuantizedType& Source1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
327   Объявляет — const bool bIsSource0Set = Source0.OptionalPropertyData.Num() > 0;
328   Объявляет — const bool bIsSource1Set = Source1.OptionalPropertyData.Num() > 0;
330   Если (bIsSource0Set != bIsSource1Set)
332     Возвращает false
334   Если (bIsSource0Set)
336     Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
337     Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
339     Объявляет — FNetIsEqualArgs MemberArgs = Args;
340     Записывает в MemberArgs.Version значение 0
341     Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
342     Записывает в MemberArgs.Source0 значение NetSerializerValuePointer(Source0.OptionalPropertyData.GetData())
343     Записывает в MemberArgs.Source1 значение NetSerializerValuePointer(Source1.OptionalPropertyData.GetData())
344     Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
346     Возвращает Serializer->IsEqual(Context, MemberArgs)
349 Иначе
351   Объявляет — const FOptionalProperty* OptionalProperty = Config->Property.Get();
352   Объявляет — const bool bIsEqual = OptionalProperty->Identical(reinterpret_cast<const void*>(Args.Source0), reinterpret_cast<const void*>(Args.Source1), 0);
354   Возвращает bIsEqual
356 Возвращает true
```

<a id="sym-1492467"></a>

## UE::Net::FOptionalPropertyNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 359 · function

```
bool UE::Net::FOptionalPropertyNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 359–386

```
361 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
362 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
363 Если (Descriptor == nullptr)
365   Возвращает false
368 Объявляет — const FOptionalProperty* OptionalProperty = Config->Property.Get();
369 Если (OptionalProperty->IsSet(reinterpret_cast<const void*>(Args.Source)))
371   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
372   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
374   Объявляет — FNetValidateArgs MemberArgs;
375   Записывает в MemberArgs.Version значение 0
376   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
377   Записывает в MemberArgs.Source значение NetSerializerValuePointer(OptionalProperty->GetValuePointerForReadOrReplace(reinterpret_cast<const void*>(Args.Source)))
379   Если (!Serializer->Validate(Context, MemberArgs))
381     Возвращает false
385 Возвращает true
```

<a id="sym-1492468"></a>

## UE::Net::FOptionalPropertyNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 388 · function

```
void UE::Net::FOptionalPropertyNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 388–413

```
390 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
391 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
393 Вызывает Target.OptionalPropertyData.Clone(Context, Source.OptionalPropertyData)
396 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
397 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
399 Объявляет — const bool bIsSourceSet = Source.OptionalPropertyData.Num() > 0;
400 Если (bIsSourceSet && EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
402   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
403   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
405   Объявляет — FNetCloneDynamicStateArgs MemberArgs;
406   Записывает в MemberArgs.Version значение 0
407   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
408   Записывает в MemberArgs.Source значение NetSerializerValuePointer(Source.OptionalPropertyData.GetData())
409   Записывает в MemberArgs.Target значение NetSerializerValuePointer(Target.OptionalPropertyData.GetData())
411   Вызывает Serializer->CloneDynamicState(Context, MemberArgs)
```

<a id="sym-1492469"></a>

## UE::Net::FOptionalPropertyNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 415 · function

```
void UE::Net::FOptionalPropertyNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 415–441

```
417 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
418 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
420 Если (!Value.OptionalPropertyData.GetData())
422   Завершает вызов без значения
425 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
426 Если (EnumHasAnyFlags(Descriptor->MemberTraitsDescriptors[0].Traits, EReplicationStateMemberTraits::HasDynamicState))
428   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = Descriptor->MemberSerializerDescriptors[0];
430   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
432   Объявляет — FNetFreeDynamicStateArgs MemberArgs;
433   Записывает в MemberArgs.Version значение 0
434   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
435   Записывает в MemberArgs.Source значение NetSerializerValuePointer(Value.OptionalPropertyData.GetData())
437   Вызывает Serializer->FreeDynamicState(Context, MemberArgs)
440 Вызывает Value.OptionalPropertyData.Free(Context)
```

<a id="sym-1492470"></a>

## UE::Net::FOptionalPropertyNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/OptionalPropertyNetSerializer.cpp, строка 443 · function

```
void UE::Net::FOptionalPropertyNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 443–455

```
445 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
446 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
447 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
449 Если (!Descriptor->HasObjectReference() || Value.OptionalPropertyData.Num() == 0)
451   Завершает вызов без значения
454 Вызывает Private::FReplicationStateOperationsInternal::CollectReferences(Context, *reinterpret_cast<FNetReferenceCollector*>(Args.Collector), Args.ChangeMaskInfo, Value.OptionalPropertyData.GetData(), Descriptor)
```

<a id="sym-1492471"></a>

## UE::Net::FPackedInt64NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 30 · prototype

```
void UE::Net::FPackedInt64NetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492491)

<a id="sym-1492472"></a>

## UE::Net::FPackedInt64NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 31 · prototype

```
void UE::Net::FPackedInt64NetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492492)

<a id="sym-1492473"></a>

## UE::Net::FPackedInt64NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 33 · prototype

```
void UE::Net::FPackedInt64NetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492493)

<a id="sym-1492474"></a>

## UE::Net::FPackedInt64NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 34 · prototype

```
void UE::Net::FPackedInt64NetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492494)

<a id="sym-1492475"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 36 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FPackedInt64NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492476"></a>

## UE::Net::FPackedUint64NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 47 · prototype

```
void UE::Net::FPackedUint64NetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492495)

<a id="sym-1492477"></a>

## UE::Net::FPackedUint64NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 48 · prototype

```
void UE::Net::FPackedUint64NetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492496)

<a id="sym-1492478"></a>

## UE::Net::FPackedUint64NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 50 · prototype

```
void UE::Net::FPackedUint64NetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492497)

<a id="sym-1492479"></a>

## UE::Net::FPackedUint64NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 51 · prototype

```
void UE::Net::FPackedUint64NetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492498)

<a id="sym-1492480"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 53 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FPackedUint64NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492481"></a>

## UE::Net::FPackedInt32NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 71 · prototype

```
void UE::Net::FPackedInt32NetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492499)

<a id="sym-1492482"></a>

## UE::Net::FPackedInt32NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 72 · prototype

```
void UE::Net::FPackedInt32NetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492500)

<a id="sym-1492483"></a>

## UE::Net::FPackedInt32NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 74 · prototype

```
void UE::Net::FPackedInt32NetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492501)

<a id="sym-1492484"></a>

## UE::Net::FPackedInt32NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 75 · prototype

```
void UE::Net::FPackedInt32NetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492502)

<a id="sym-1492485"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 77 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FPackedInt32NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492486"></a>

## UE::Net::FPackedUint32NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 88 · prototype

```
void UE::Net::FPackedUint32NetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492503)

<a id="sym-1492487"></a>

## UE::Net::FPackedUint32NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 89 · prototype

```
void UE::Net::FPackedUint32NetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492504)

<a id="sym-1492488"></a>

## UE::Net::FPackedUint32NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 91 · prototype

```
void UE::Net::FPackedUint32NetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492505)

<a id="sym-1492489"></a>

## UE::Net::FPackedUint32NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 92 · prototype

```
void UE::Net::FPackedUint32NetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492506)

<a id="sym-1492490"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 94 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FPackedUint32NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492491"></a>

## UE::Net::FPackedInt64NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 97 · function

```
void UE::Net::FPackedInt64NetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 97–117

```
99 Объявляет — const int64 Value = *reinterpret_cast<const int64*>(Args.Source);
101 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value);
102 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U) / 8U;
103 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded * 8U;
105 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
106 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 3U)
107 Если (BitCountToWrite <= 32U)
109   Вызывает Writer->WriteBits(static_cast<uint64>(Value) & 0xFFFFFFFFU, BitCountToWrite)
111 Иначе
113   Объявляет — const uint64 UnsignedValue = static_cast<uint64>(Value);
114   Вызывает Writer->WriteBits(UnsignedValue & 0xFFFFFFFFU, 32U)
115   Вызывает Writer->WriteBits(static_cast<uint32>(UnsignedValue >> 32U), BitCountToWrite - 32U)
```

<a id="sym-1492492"></a>

## UE::Net::FPackedInt64NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 119 · function

```
void UE::Net::FPackedInt64NetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 119–142

```
121 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
122 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(3U) + 1U;
123 Объявляет — const uint32 BitCountToRead = ByteCountToRead * 8U;
125 Объявляет — uint64 UnsignedValue;
126 Если (BitCountToRead <= 32U)
128   Записывает в UnsignedValue значение Reader->ReadBits(BitCountToRead)
130 Иначе
132   Записывает в UnsignedValue значение Reader->ReadBits(32U)
133   Обновляет UnsignedValue операцией |= с (static_cast<uint64>(Reader->ReadBits(BitCountToRead - 32U)) << 32U)
136 Объявляет — const uint64 Mask = 1ULL << (BitCountToRead - 1U);
137 Записывает в UnsignedValue значение (UnsignedValue ^ Mask) - Mask
138 Объявляет — const int64 Value = static_cast<int64>(UnsignedValue);
140 Объявляет — int64* Target = reinterpret_cast<int64*>(Args.Target);
141 Записывает в *Target значение Value
```

<a id="sym-1492493"></a>

## UE::Net::FPackedInt64NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 144 · function

```
void UE::Net::FPackedInt64NetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 144–151

```
146 Объявляет — const int64 Value = *reinterpret_cast<const int64*>(Args.Source);
147 Объявляет — const int64 PrevValue = *reinterpret_cast<const int64*>(Args.Prev);
149 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
150 Вызывает SerializeIntDelta(*Writer, Value, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 64U)
```

<a id="sym-1492494"></a>

## UE::Net::FPackedInt64NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 153 · function

```
void UE::Net::FPackedInt64NetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 153–160

```
155 Объявляет — int64& Target = *reinterpret_cast<int64*>(Args.Target);
156 Объявляет — const int64 PrevValue = *reinterpret_cast<const int64*>(Args.Prev);
158 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
159 Вызывает DeserializeIntDelta(*Reader, Target, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 64U)
```

<a id="sym-1492495"></a>

## UE::Net::FPackedUint64NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 163 · function

```
void UE::Net::FPackedUint64NetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 163–183

```
165 Объявляет — const uint64 Value = *reinterpret_cast<const uint64*>(Args.Source);
168 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value | 1U);
169 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U) / 8U;
170 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded * 8U;
172 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
173 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 3U)
174 Если (BitCountToWrite <= 32U)
176   Вызывает Writer->WriteBits(Value & 0xFFFFFFFFU, BitCountToWrite)
178 Иначе
180   Вызывает Writer->WriteBits(Value & 0xFFFFFFFFU, 32U)
181   Вызывает Writer->WriteBits(static_cast<uint32>(Value >> 32U), BitCountToWrite - 32U)
```

<a id="sym-1492496"></a>

## UE::Net::FPackedUint64NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 185 · function

```
void UE::Net::FPackedUint64NetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 185–204

```
187 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
188 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(3U) + 1U;
189 Объявляет — const uint32 BitCountToRead = ByteCountToRead * 8U;
191 Объявляет — uint64 Value;
192 Если (BitCountToRead <= 32)
194   Записывает в Value значение Reader->ReadBits(BitCountToRead)
196 Иначе
198   Записывает в Value значение Reader->ReadBits(32U)
199   Обновляет Value операцией |= с (static_cast<uint64>(Reader->ReadBits(BitCountToRead - 32U)) << 32U)
202 Объявляет — uint64* Target = reinterpret_cast<uint64*>(Args.Target);
203 Записывает в *Target значение Value
```

<a id="sym-1492497"></a>

## UE::Net::FPackedUint64NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 206 · function

```
void UE::Net::FPackedUint64NetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 206–213

```
208 Объявляет — const uint64 Value = *reinterpret_cast<const uint64*>(Args.Source);
209 Объявляет — const uint64 PrevValue = *reinterpret_cast<const uint64*>(Args.Prev);
211 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
212 Вызывает SerializeUintDelta(*Writer, Value, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 64U)
```

<a id="sym-1492498"></a>

## UE::Net::FPackedUint64NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 215 · function

```
void UE::Net::FPackedUint64NetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 215–222

```
217 Объявляет — uint64& Target = *reinterpret_cast<uint64*>(Args.Target);
218 Объявляет — const uint64 PrevValue = *reinterpret_cast<const uint64*>(Args.Prev);
220 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
221 Вызывает DeserializeUintDelta(*Reader, Target, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 64U)
```

<a id="sym-1492499"></a>

## UE::Net::FPackedInt32NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 225 · function

```
void UE::Net::FPackedInt32NetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 225–236

```
227 Объявляет — const int32 Value = *reinterpret_cast<const int32*>(Args.Source);
229 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value);
230 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U)/8U;
231 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded*8U;
233 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
234 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 2U)
235 Вызывает Writer->WriteBits(Value, BitCountToWrite)
```

<a id="sym-1492500"></a>

## UE::Net::FPackedInt32NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 238 · function

```
void UE::Net::FPackedInt32NetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 238–251

```
240 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
241 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(2U) + 1U;
242 Объявляет — const uint32 BitCountToRead = ByteCountToRead*8U;
244 Объявляет — uint32 UnsignedValue = Reader->ReadBits(BitCountToRead);
245 Объявляет — const uint32 Mask = 1U << (BitCountToRead - 1U);
246 Записывает в UnsignedValue значение (UnsignedValue ^ Mask) - Mask
247 Объявляет — const int32 Value = static_cast<int32>(UnsignedValue);
249 Объявляет — int32* Target = reinterpret_cast<int32*>(Args.Target);
250 Записывает в *Target значение Value
```

<a id="sym-1492501"></a>

## UE::Net::FPackedInt32NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 253 · function

```
void UE::Net::FPackedInt32NetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 253–260

```
255 Объявляет — const int32 Value = *reinterpret_cast<const int32*>(Args.Source);
256 Объявляет — const int32 PrevValue = *reinterpret_cast<const int32*>(Args.Prev);
258 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
259 Вызывает SerializeIntDelta(*Writer, Value, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 32U)
```

<a id="sym-1492502"></a>

## UE::Net::FPackedInt32NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 262 · function

```
void UE::Net::FPackedInt32NetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 262–269

```
264 Объявляет — int32& Target = *reinterpret_cast<int32*>(Args.Target);
265 Объявляет — const int32 PrevValue = *reinterpret_cast<const int32*>(Args.Prev);
267 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
268 Вызывает DeserializeIntDelta(*Reader, Target, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 32U)
```

<a id="sym-1492503"></a>

## UE::Net::FPackedUint32NetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 272 · function

```
void UE::Net::FPackedUint32NetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 272–284

```
274 Объявляет — const uint32 Value = *reinterpret_cast<const uint32*>(Args.Source);
277 Объявляет — const uint32 BitCountNeeded = GetBitsNeeded(Value | 1U);
278 Объявляет — const uint32 ByteCountNeeded = (BitCountNeeded + 7U)/8U;
279 Объявляет — const uint32 BitCountToWrite = ByteCountNeeded*8U;
281 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
282 Вызывает Writer->WriteBits(ByteCountNeeded - 1U, 2U)
283 Вызывает Writer->WriteBits(Value, BitCountToWrite)
```

<a id="sym-1492504"></a>

## UE::Net::FPackedUint32NetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 286 · function

```
void UE::Net::FPackedUint32NetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 286–296

```
288 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
289 Объявляет — const uint32 ByteCountToRead = Reader->ReadBits(2U) + 1U;
290 Объявляет — const uint32 BitCountToRead = ByteCountToRead*8U;
292 Объявляет — const uint32 Value = Reader->ReadBits(BitCountToRead);
294 Объявляет — uint32* Target = reinterpret_cast<uint32*>(Args.Target);
295 Записывает в *Target значение Value
```

<a id="sym-1492505"></a>

## UE::Net::FPackedUint32NetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 298 · function

```
void UE::Net::FPackedUint32NetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 298–305

```
300 Объявляет — const uint32 Value = *reinterpret_cast<const uint32*>(Args.Source);
301 Объявляет — const uint32 PrevValue = *reinterpret_cast<const uint32*>(Args.Prev);
303 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
304 Вызывает SerializeUintDelta(*Writer, Value, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 32U)
```

<a id="sym-1492506"></a>

## UE::Net::FPackedUint32NetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedIntNetSerializers.cpp, строка 307 · function

```
void UE::Net::FPackedUint32NetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 307–314

```
309 Объявляет — uint32& Target = *reinterpret_cast<uint32*>(Args.Target);
310 Объявляет — const uint32 PrevValue = *reinterpret_cast<const uint32*>(Args.Prev);
312 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
313 Вызывает DeserializeUintDelta(*Reader, Target, PrevValue, DeltaBitCountTable, DeltaBitCountTableEntryCount, 32U)
```

<a id="sym-1492507"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 37 · prototype

```
bool UE::Net::Private::FPackedVectorNetSerializerBase::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492541)

<a id="sym-1492508"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 61 · prototype

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Serialize(uint32 ScaleBitCount,FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492534)

<a id="sym-1492509"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 62 · prototype

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Deserialize(uint32 ScaleBitCount,FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492535)

<a id="sym-1492510"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 64 · prototype

```
void UE::Net::Private::FPackedVectorNetSerializerBase::SerializeDelta(uint32 ScaleBitCount,FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492536)

<a id="sym-1492511"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 65 · prototype

```
void UE::Net::Private::FPackedVectorNetSerializerBase::DeserializeDelta(uint32 ScaleBitCount,FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492537)

<a id="sym-1492512"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 67 · prototype

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Quantize(uint32 ScaleBitCount,FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492538)

<a id="sym-1492513"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 68 · prototype

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Dequantize(uint32 ScaleBitCount,FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492539)

<a id="sym-1492514"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 70 · prototype

```
bool UE::Net::Private::FPackedVectorNetSerializerBase::IsEqual(uint32 ScaleBitCount,FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492540)

<a id="sym-1492515"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::RoundFloatToInt

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 73 · function

```
int32 UE::Net::Private::FPackedVectorNetSerializerBase::RoundFloatToInt(float Value)
```

AST · строки 73–76

```
75 Возвращает int32(Value + FPlatformMath::Sign(Value)*0.5f)
```

<a id="sym-1492516"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::RoundFloatToInt

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 78 · function

```
int64 UE::Net::Private::FPackedVectorNetSerializerBase::RoundFloatToInt(double Value)
```

AST · строки 78–81

```
80 Возвращает int64(Value + FPlatformMath::Sign(Value)*0.5)
```

<a id="sym-1492517"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 94 · prototype

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492542)

<a id="sym-1492518"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 95 · prototype

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492543)

<a id="sym-1492519"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 97 · prototype

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492544)

<a id="sym-1492520"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 98 · prototype

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492545)

<a id="sym-1492521"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 100 · prototype

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492546)

<a id="sym-1492522"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 101 · prototype

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492547)

<a id="sym-1492523"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 103 · prototype

```
bool UE::Net::Private::FVectorNetQuantizeNetSerializerBase::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492548)

<a id="sym-1492524"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 117 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVectorNetQuantizeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492525"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 123 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVectorNetQuantize10NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492526"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 128 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVectorNetQuantize100NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492527"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 148 · prototype

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492549)

<a id="sym-1492528"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 149 · prototype

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492550)

<a id="sym-1492529"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 151 · prototype

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492551)

<a id="sym-1492530"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 152 · prototype

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492552)

<a id="sym-1492531"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 154 · prototype

```
bool UE::Net::FVectorNetQuantizeNormalNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492553)

<a id="sym-1492532"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 155 · prototype

```
bool UE::Net::FVectorNetQuantizeNormalNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492554)

<a id="sym-1492533"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 163 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVectorNetQuantizeNormalNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492534"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 170 · function

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Serialize(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 170–199

```
172 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
174 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
175 Вызывает Writer->WriteBits(Value.ComponentBitCountAndExtraInfo, 7U)
177 Объявляет — uint32 ComponentBitCount = Value.ComponentBitCountAndExtraInfo & ComponentBitCountMask;
178 Если (ComponentBitCount == 0U)
180   Записывает в ComponentBitCount значение Value.ComponentBitCountAndExtraInfo & Is64BitScalarType ? 64U : 32U
183 Если (ComponentBitCount <= 32U)
185   Вызывает Writer->WriteBits(static_cast<uint32>(Value.X), ComponentBitCount)
186   Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y), ComponentBitCount)
187   Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z), ComponentBitCount)
189 Иначе
191   Объявляет — const uint32 BitCountForHighBits = ComponentBitCount - 32U;
192   Вызывает Writer->WriteBits(static_cast<uint32>(Value.X), 32U)
193   Вызывает Writer->WriteBits(static_cast<uint32>(Value.X >> 32U), BitCountForHighBits)
194   Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y), 32U)
195   Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y >> 32U), BitCountForHighBits)
196   Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z), 32U)
197   Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z >> 32U), BitCountForHighBits)
```

<a id="sym-1492535"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 201 · function

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Deserialize(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 201–279

```
203 Объявляет — QuantizedType TempValue = {};
205 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
206 Записывает в TempValue.ComponentBitCountAndExtraInfo значение Reader->ReadBits(7U)
207 Объявляет — const uint32 ComponentBitCount = TempValue.ComponentBitCountAndExtraInfo & ComponentBitCountMask;
208 Если (ComponentBitCount > 0)
210   Если (ComponentBitCount <= 32U)
212     Записывает в TempValue.X значение Reader->ReadBits(ComponentBitCount)
213     Записывает в TempValue.Y значение Reader->ReadBits(ComponentBitCount)
214     Записывает в TempValue.Z значение Reader->ReadBits(ComponentBitCount)
216   Иначе
218     Объявляет — const uint32 BitCountForHighBits = ComponentBitCount - 32U;
219     Записывает в TempValue.X значение Reader->ReadBits(32U)
220     Обновляет TempValue.X операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
221     Записывает в TempValue.Y значение Reader->ReadBits(32U)
222     Обновляет TempValue.Y операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
223     Записывает в TempValue.Z значение Reader->ReadBits(32U)
224     Обновляет TempValue.Z операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
228   Объявляет — const uint64 Mask = (1ULL << (ComponentBitCount - 1U));
229   Записывает в TempValue.X значение (TempValue.X ^ Mask) - Mask
230   Записывает в TempValue.Y значение (TempValue.Y ^ Mask) - Mask
231   Записывает в TempValue.Z значение (TempValue.Z ^ Mask) - Mask
233 Иначе
235   Если (TempValue.ComponentBitCountAndExtraInfo & Is64BitScalarType)
237     Записывает в TempValue.X значение Reader->ReadBits(32U)
238     Обновляет TempValue.X операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
239     Записывает в TempValue.Y значение Reader->ReadBits(32U)
240     Обновляет TempValue.Y операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
241     Записывает в TempValue.Z значение Reader->ReadBits(32U)
242     Обновляет TempValue.Z операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
244     Объявляет — FVector3d Vector;
245     Вызывает memcpy(&Vector, &TempValue.X, 3U*sizeof(double))
246     Если (Vector.ContainsNaN())
250       Вызывает Context.SetError(GNetError_InvalidValue)
251       Завершает вызов без значения
254   Иначе
256     Объявляет — uint32 Components[3];
257     Записывает в Components[0] значение Reader->ReadBits(32U)
258     Записывает в Components[1] значение Reader->ReadBits(32U)
259     Записывает в Components[2] значение Reader->ReadBits(32U)
261     Объявляет — FVector3f Vector;
262     Вызывает memcpy(&Vector, &Components, sizeof(Components))
263     Если (Vector.ContainsNaN())
267       Вызывает Context.SetError(GNetError_InvalidValue)
268       Завершает вызов без значения
271     Записывает в TempValue.X значение Components[0]
272     Записывает в TempValue.Y значение Components[1]
273     Записывает в TempValue.Z значение Components[2]
277 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
278 Записывает в Target значение TempValue
```

<a id="sym-1492536"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 281 · function

```
void UE::Net::Private::FPackedVectorNetSerializerBase::SerializeDelta(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 281–419

```
283 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
284 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
286 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
289 Объявляет — const uint32 ExtraInfo = Value.ComponentBitCountAndExtraInfo & ExtraInfoMask;
290 Объявляет — const uint32 PrevExtraInfo = PrevValue.ComponentBitCountAndExtraInfo & ExtraInfoMask;
292 Если (ExtraInfo == PrevExtraInfo)
294   Объявляет — const uint32 ComponentBitCount = Value.ComponentBitCountAndExtraInfo & ComponentBitCountMask;
295   Объявляет — const uint32 PrevComponentBitCount = PrevValue.ComponentBitCountAndExtraInfo & ComponentBitCountMask;
297   Если (ComponentBitCount > 0U && PrevComponentBitCount > 0U)
299     Объявляет — const int64 DeltaValues[3] = { static_cast<int64>(Value.X - PrevValue.X), static_cast<int64>(Value.Y - PrevValue.Y), static_cast<int64>(Value.Z - PrevValue.Z) };
306     Объявляет — const uint32 XDiffers = (DeltaValues[0] != 0 ? 1U : 0U);
307     Объявляет — const uint32 YDiffers = (DeltaValues[1] != 0 ? 1U : 0U);
308     Объявляет — const uint32 ZDiffers = (DeltaValues[2] != 0 ? 1U : 0U);
309     Объявляет — const uint32 ChangedComponentCount = XDiffers + YDiffers + ZDiffers;
311     Объявляет — const uint32 DeltaComponentBitCount = FPlatformMath::Max(GetBitsNeeded(DeltaValues[0]), FPlatformMath::Max(GetBitsNeeded(DeltaValues[1]), GetBitsNeeded(DeltaValues[2])));
313     Объявляет — constexpr uint32 BitCountForComponent = 6U;
314     Объявляет — constexpr uint32 BitCountForExtraInfo = 1U;
315     Объявляет — constexpr uint32 BitCountForChangedMask = 3U;
316     Объявляет — const uint32 EstimatedStandardBitCount = BitCountForComponent + BitCountForExtraInfo + 3U*ComponentBitCount;
317     Объявляет — const uint32 EstimatedCompressedBitCount = (ChangedComponentCount != 0 ? BitCountForComponent : 0U) + BitCountForChangedMask + ChangedComponentCount*DeltaComponentBitCount;
318     Если (EstimatedCompressedBitCount < EstimatedStandardBitCount)
320       Объявляет — constexpr uint32 IsUsingDeltaCompression = 1U;
321       Объявляет — const uint32 ChangedComponentsMask = ((XDiffers*XDiffersMask) | (YDiffers*YDiffersMask) | (ZDiffers*ZDiffersMask));
323       Вызывает Writer->WriteBits(IsUsingDeltaCompression, 1U)
324       Вызывает Writer->WriteBits(ChangedComponentsMask, 3U)
325       Если (ChangedComponentsMask != 0U)
327         Вызывает Writer->WriteBits(DeltaComponentBitCount, 6U)
328         Если (DeltaComponentBitCount <= 32U)
330           Цикл — for (SIZE_T ValueIndex = 0, ValueEndIndex = 3, ComponentMask = XDiffersMask; ValueIndex != ValueEndIndex; ++ValueIndex, ComponentMask += ComponentMask)
332             Если (ChangedComponentsMask & ComponentMask)
334               Вызывает Writer->WriteBits(static_cast<uint32>(static_cast<int32>(DeltaValues[ValueIndex])), DeltaComponentBitCount)
338         Иначе
340           Объявляет — const uint32 BitCountForHighBits = DeltaComponentBitCount - 32U;
341           Цикл — for (SIZE_T ValueIndex = 0, ValueEndIndex = 3, ComponentMask = XDiffersMask; ValueIndex != ValueEndIndex; ++ValueIndex, ComponentMask += ComponentMask)
343             Если (ChangedComponentsMask & ComponentMask)
345               Объявляет — const uint64 UnsignedValue = static_cast<uint64>(DeltaValues[ValueIndex]);
346               Вызывает Writer->WriteBits(static_cast<uint32>(UnsignedValue), 32U)
347               Вызывает Writer->WriteBits(static_cast<uint32>(UnsignedValue >> 32U), BitCountForHighBits)
354       Завершает вызов без значения
358   Иначе
358     Если (ComponentBitCount == PrevComponentBitCount)
362       Объявляет — const uint32 XDiffers = (Value.X != PrevValue.X ? XDiffersMask : 0U);
363       Объявляет — const uint32 YDiffers = (Value.Y != PrevValue.Y ? YDiffersMask : 0U);
364       Объявляет — const uint32 ZDiffers = (Value.Z != PrevValue.Z ? ZDiffersMask : 0U);
365       Объявляет — const uint32 ChangedComponentsMask = (XDiffers | YDiffers | ZDiffers);
367       Объявляет — constexpr uint32 IsUsingDeltaCompression = 1U;
368       Вызывает Writer->WriteBits(IsUsingDeltaCompression, 1U)
369       Вызывает Writer->WriteBits(ChangedComponentsMask, 3U)
370       Если (ChangedComponentsMask != 0U)
373         Если (ExtraInfo)
375           Если (XDiffers)
377             Вызывает Writer->WriteBits(static_cast<uint32>(Value.X), 32U)
378             Вызывает Writer->WriteBits(static_cast<uint32>(Value.X >> 32U), 32U)
380           Если (YDiffers)
382             Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y), 32U)
383             Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y >> 32U), 32U)
385           Если (ZDiffers)
387             Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z), 32U)
388             Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z >> 32U), 32U)
392         Иначе
394           Если (XDiffers)
396             Вызывает Writer->WriteBits(static_cast<uint32>(Value.X), 32U)
398           Если (YDiffers)
400             Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y), 32U)
402           Если (ZDiffers)
404             Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z), 32U)
410       Завершает вызов без значения
416 Вызывает Writer->WriteBits(0U, 1U)
417 Вызывает Serialize(ScaleBitCount, Context, Args)
```

<a id="sym-1492537"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 421 · function

```
void UE::Net::Private::FPackedVectorNetSerializerBase::DeserializeDelta(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 421–579

```
423 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
424 Если (Reader->ReadBits(1U) == 0)
426   Возвращает Deserialize(ScaleBitCount, Context, Args)
429 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
430 Объявляет — QuantizedType TempValue = PrevValue;
432 Если (PrevValue.ComponentBitCountAndExtraInfo & ComponentBitCountMask)
434   Объявляет — const uint32 ChangedComponentsMask = Reader->ReadBits(3U);
435   Если (ChangedComponentsMask != 0U)
437     Объявляет — const uint32 DeltaComponentBitCount = Reader->ReadBits(6U);
438     Объявляет — const uint64 Mask = (1ULL << (DeltaComponentBitCount - 1U));
439     Если (DeltaComponentBitCount <= 32U)
441       Если (ChangedComponentsMask & XDiffersMask)
443         Объявляет — uint64 DX = Reader->ReadBits(DeltaComponentBitCount);
444         Записывает в DX значение (DX ^ Mask) - Mask
445         Обновляет TempValue.X операцией += с DX
448       Если (ChangedComponentsMask & YDiffersMask)
450         Объявляет — uint64 DY = Reader->ReadBits(DeltaComponentBitCount);
451         Записывает в DY значение (DY ^ Mask) - Mask
452         Обновляет TempValue.Y операцией += с DY
455       Если (ChangedComponentsMask & ZDiffersMask)
457         Объявляет — uint64 DZ = Reader->ReadBits(DeltaComponentBitCount);
458         Записывает в DZ значение (DZ ^ Mask) - Mask
459         Обновляет TempValue.Z операцией += с DZ
462     Иначе
464       Объявляет — const uint32 BitCountForHighBits = DeltaComponentBitCount - 32U;
465       Если (ChangedComponentsMask & XDiffersMask)
467         Объявляет — uint64 DX;
468         Записывает в DX значение Reader->ReadBits(32U)
469         Обновляет DX операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
470         Записывает в DX значение (DX ^ Mask) - Mask
471         Обновляет TempValue.X операцией += с DX
474       Если (ChangedComponentsMask & YDiffersMask)
476         Объявляет — uint64 DY;
477         Записывает в DY значение Reader->ReadBits(32U)
478         Обновляет DY операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
479         Записывает в DY значение (DY ^ Mask) - Mask
480         Обновляет TempValue.Y операцией += с DY
483       Если (ChangedComponentsMask & ZDiffersMask)
485         Объявляет — uint64 DZ;
486         Записывает в DZ значение Reader->ReadBits(32U)
487         Обновляет DZ операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
488         Записывает в DZ значение (DZ ^ Mask) - Mask
489         Обновляет TempValue.Z операцией += с DZ
495     Объявляет — const uint32 NewComponentBitCount = FPlatformMath::Max(GetBitsNeeded(static_cast<int64>(TempValue.X)), FPlatformMath::Max(GetBitsNeeded(static_cast<int64>(TempValue.Y)), GetBitsNeeded(static_cast<int64>(TempValue.Z))));
496     Записывает в TempValue.ComponentBitCountAndExtraInfo значение (TempValue.ComponentBitCountAndExtraInfo & ExtraInfoMask) | NewComponentBitCount
500 Иначе
502   Объявляет — const uint32 ChangedComponentsMask = Reader->ReadBits(3U);
503   Если (PrevValue.ComponentBitCountAndExtraInfo & Is64BitScalarType)
505     Если (ChangedComponentsMask & XDiffersMask)
507       Записывает в TempValue.X значение Reader->ReadBits(32U)
508       Обновляет TempValue.X операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
510     Если (ChangedComponentsMask & YDiffersMask)
512       Записывает в TempValue.Y значение Reader->ReadBits(32U)
513       Обновляет TempValue.Y операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
515     Если (ChangedComponentsMask & ZDiffersMask)
517       Записывает в TempValue.Z значение Reader->ReadBits(32U)
518       Обновляет TempValue.Z операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
521     Объявляет — FVector3d Vector;
522     Вызывает memcpy(&Vector, &TempValue.X, 3U*sizeof(double))
523     Если (Vector.ContainsNaN())
527       Вызывает Context.SetError(GNetError_InvalidValue)
528       Завершает вызов без значения
531   Иначе
533     Объявляет — uint32 Components[3];
534     Если (ChangedComponentsMask & XDiffersMask)
536       Записывает в Components[0] значение Reader->ReadBits(32U)
538     Иначе
540       Записывает в Components[0] значение static_cast<uint32>(TempValue.X)
543     Если (ChangedComponentsMask & YDiffersMask)
545       Записывает в Components[1] значение Reader->ReadBits(32U)
547     Иначе
549       Записывает в Components[1] значение static_cast<uint32>(TempValue.Y)
552     Если (ChangedComponentsMask & ZDiffersMask)
554       Записывает в Components[2] значение Reader->ReadBits(32U)
556     Иначе
558       Записывает в Components[2] значение static_cast<uint32>(TempValue.Z)
561     Объявляет — FVector3f Vector;
562     Вызывает memcpy(&Vector, &Components, sizeof(Components))
563     Если (Vector.ContainsNaN())
567       Вызывает Context.SetError(GNetError_InvalidValue)
568       Завершает вызов без значения
571     Записывает в TempValue.X значение Components[0]
572     Записывает в TempValue.Y значение Components[1]
573     Записывает в TempValue.Z значение Components[2]
577 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
578 Записывает в Target значение TempValue
```

<a id="sym-1492538"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 581 · function

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Quantize(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 581–661

```
583 Операция — using ScalarType = decltype(SourceType::X);
584 Объявляет — constexpr SIZE_T ScalarTypeSize = sizeof(ScalarType);
585 Операция — using IntType = typename TSignedIntType<ScalarTypeSize>::Type;
586 Операция — using UintType = typename TUnsignedIntType<ScalarTypeSize>::Type;
589 Объявляет — constexpr uint32 MaxExponentForScaling = ScalarTypeSize == 4 ? 23U : 52U;
590 Объявляет — constexpr ScalarType MaxValueToScale = ScalarType(IntType(1) << MaxExponentForScaling);
593 Объявляет — constexpr uint32 MaxExponentAfterScaling = ScalarTypeSize == 4 ? 30U : 62U;
594 Объявляет — constexpr ScalarType MaxScaledValue = ScalarType(IntType(1) << MaxExponentAfterScaling);
596 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
597 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
599 Если (Source.ContainsNaN())
601   Вызывает logOrEnsureNanError(TEXT("%s"), TEXT("PackedVectorNetSerializeBase::Quantize Value isn't finite. Clearing for safety."))
603   Объявляет — constexpr uint32 ComponentBitCountForZeroValue = 1U;
605   Объявляет — QuantizedType TempValue = {};
606   Записывает в TempValue.ComponentBitCountAndExtraInfo значение IsScaledValueMask | ComponentBitCountForZeroValue
607   Записывает в Target значение TempValue
609   Завершает вызов без значения
612 Объявляет — const ScalarType Scale = ScalarType(IntType(1) << ScaleBitCount);
614 Объявляет — SourceType ScaledValue;
616 Записывает в ScaledValue.X значение Source.X*Scale
617 Записывает в ScaledValue.Y значение Source.Y*Scale
618 Записывает в ScaledValue.Z значение Source.Z*Scale
620 Если (ScaledValue.GetAbsMax() < MaxScaledValue)
622   Объявляет — const bool bUseScaledValue = Source.GetAbsMin() < MaxValueToScale;
624   Объявляет — IntType X;
625   Объявляет — IntType Y;
626   Объявляет — IntType Z;
627   Если (bUseScaledValue)
629     Записывает в X значение RoundFloatToInt(ScaledValue.X)
630     Записывает в Y значение RoundFloatToInt(ScaledValue.Y)
631     Записывает в Z значение RoundFloatToInt(ScaledValue.Z)
633   Иначе
635     Записывает в X значение RoundFloatToInt(Source.X)
636     Записывает в Y значение RoundFloatToInt(Source.Y)
637     Записывает в Z значение RoundFloatToInt(Source.Z)
640   Объявляет — const uint32 ComponentBitCount = FPlatformMath::Max(GetBitsNeeded(X), FPlatformMath::Max(GetBitsNeeded(Y), GetBitsNeeded(Z)));
642   Объявляет — QuantizedType TempValue = {};
643   Записывает в TempValue.X значение static_cast<uint64>(static_cast<int64>(X))
644   Записывает в TempValue.Y значение static_cast<uint64>(static_cast<int64>(Y))
645   Записывает в TempValue.Z значение static_cast<uint64>(static_cast<int64>(Z))
646   Записывает в TempValue.ComponentBitCountAndExtraInfo значение (bUseScaledValue ? IsScaledValueMask : 0U) | ComponentBitCount
648   Записывает в Target значение TempValue
650 Иначе
653   Объявляет — QuantizedType TempValue = {};
654   Записывает в TempValue.X значение *reinterpret_cast<const UintType*>(&Source.X)
655   Записывает в TempValue.Y значение *reinterpret_cast<const UintType*>(&Source.Y)
656   Записывает в TempValue.Z значение *reinterpret_cast<const UintType*>(&Source.Z)
657   Записывает в TempValue.ComponentBitCountAndExtraInfo значение (ScalarTypeSize == 8U ? Is64BitScalarType : 0U)
659   Записывает в Target значение TempValue
```

<a id="sym-1492539"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 663 · function

```
void UE::Net::Private::FPackedVectorNetSerializerBase::Dequantize(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 663–723

```
665 Операция — using ScalarType = decltype(SourceType::X);
666 Операция — using IntType = typename TSignedIntType<sizeof(ScalarType)>::Type;
668 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
669 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
671 Объявляет — const uint32 ComponentBitCount = Source.ComponentBitCountAndExtraInfo & ComponentBitCountMask;
672 Если (ComponentBitCount > 0)
674   Объявляет — SourceType TempValue;
675   Записывает в TempValue.X значение ScalarType(int64(Source.X))
676   Записывает в TempValue.Y значение ScalarType(int64(Source.Y))
677   Записывает в TempValue.Z значение ScalarType(int64(Source.Z))
679   Если (Source.ComponentBitCountAndExtraInfo & IsScaledValueMask)
681     Объявляет — const ScalarType InvScale = ScalarType(1)/ScalarType(IntType(1) << ScaleBitCount);
682     Записывает в Target значение TempValue*InvScale
684   Иначе
686     Записывает в Target значение TempValue
689 Иначе
691   Если (Source.ComponentBitCountAndExtraInfo & Is64BitScalarType)
693     Если (std::is_same<SourceType, FVector3d>::value)
695       Вызывает memcpy(&Target.X, &Source.X, 3U*sizeof(double))
697     Иначе
699       Объявляет — FVector3d Vector;
700       Вызывает memcpy(&Vector.X, &Source.X, 3U*sizeof(double))
701       Записывает в Target значение SourceType(Vector)
704   Иначе
706     Объявляет — uint32 Components[3];
707     Записывает в Components[0] значение static_cast<uint32>(Source.X)
708     Записывает в Components[1] значение static_cast<uint32>(Source.Y)
709     Записывает в Components[2] значение static_cast<uint32>(Source.Z)
711     Если (std::is_same<SourceType, FVector3f>::value)
713       Вызывает memcpy(&Target.X, &Components[0], 3U*sizeof(float))
715     Иначе
717       Объявляет — FVector3f Vector;
718       Вызывает memcpy(&Vector.X, &Components[0], 3U*sizeof(float))
719       Записывает в Target значение SourceType(Vector)
```

<a id="sym-1492540"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 725 · function

```
bool UE::Net::Private::FPackedVectorNetSerializerBase::IsEqual(uint32 ScaleBitCount,FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 725–750

```
727 Объявляет — QuantizedType QuantizedValue0;
728 Объявляет — QuantizedType QuantizedValue1;
730 Если (Args.bStateIsQuantized)
732   Записывает в QuantizedValue0 значение *reinterpret_cast<const QuantizedType*>(Args.Source0)
733   Записывает в QuantizedValue1 значение *reinterpret_cast<const QuantizedType*>(Args.Source1)
735 Иначе
737   Объявляет — FNetQuantizeArgs QuantizeArgs = {};
738   Записывает в QuantizeArgs.NetSerializerConfig значение Args.NetSerializerConfig
740   Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(Args.Source0)
741   Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&QuantizedValue0)
742   Вызывает Quantize(ScaleBitCount, Context, QuantizeArgs)
744   Записывает в QuantizeArgs.Source значение NetSerializerValuePointer(Args.Source1)
745   Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(&QuantizedValue1)
746   Вызывает Quantize(ScaleBitCount, Context, QuantizeArgs)
749 Возвращает ((QuantizedValue0.X == QuantizedValue1.X) & (QuantizedValue0.Y == QuantizedValue1.Y) & (QuantizedValue0.Z == QuantizedValue1.Z) & (QuantizedValue0.ComponentBitCountAndExtraInfo == QuantizedValue1.ComponentBitCountAndExtraInfo))
```

<a id="sym-1492541"></a>

## UE::Net::Private::FPackedVectorNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 752 · function

```
bool UE::Net::Private::FPackedVectorNetSerializerBase::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 752–757

```
755 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
756 Возвращает !Source.ContainsNaN()
```

<a id="sym-1492542"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 761 · function

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::Serialize с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает FPackedVectorNetSerializerBase::Serialize(ScaleBitCount, Context, Args)
```

<a id="sym-1492543"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 767 · function

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::Deserialize с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает FPackedVectorNetSerializerBase::Deserialize(ScaleBitCount, Context, Args)
```

<a id="sym-1492544"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 773 · function

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::SerializeDelta с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 773–776

```
775 Возвращает FPackedVectorNetSerializerBase::SerializeDelta(ScaleBitCount, Context, Args)
```

<a id="sym-1492545"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 779 · function

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::DeserializeDelta с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–782

```
781 Возвращает FPackedVectorNetSerializerBase::DeserializeDelta(ScaleBitCount, Context, Args)
```

<a id="sym-1492546"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 785 · function

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::Quantize с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает FPackedVectorNetSerializerBase::Quantize(ScaleBitCount, Context, Args)
```

<a id="sym-1492547"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 791 · function

```
void UE::Net::Private::FVectorNetQuantizeNetSerializerBase::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::Dequantize с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает FPackedVectorNetSerializerBase::Dequantize(ScaleBitCount, Context, Args)
```

<a id="sym-1492548"></a>

## UE::Net::Private::FVectorNetQuantizeNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 797 · function

```
bool UE::Net::Private::FVectorNetQuantizeNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

Возвращает результат FPackedVectorNetSerializerBase::IsEqual с аргументами ScaleBitCount, Context, Args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 797–800

```
799 Возвращает FPackedVectorNetSerializerBase::IsEqual(ScaleBitCount, Context, Args)
```

<a id="sym-1492549"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 808 · function

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 808–816

```
810 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
812 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
813 Вызывает SerializeSignedUnitFloat(*Writer, Value.X, PrecisionBitCount)
814 Вызывает SerializeSignedUnitFloat(*Writer, Value.Y, PrecisionBitCount)
815 Вызывает SerializeSignedUnitFloat(*Writer, Value.Z, PrecisionBitCount)
```

<a id="sym-1492550"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 818 · function

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 818–829

```
820 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
822 Объявляет — QuantizedType TempValue = {};
823 Записывает в TempValue.X значение DeserializeSignedUnitFloat(*Reader, PrecisionBitCount)
824 Записывает в TempValue.Y значение DeserializeSignedUnitFloat(*Reader, PrecisionBitCount)
825 Записывает в TempValue.Z значение DeserializeSignedUnitFloat(*Reader, PrecisionBitCount)
827 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
828 Записывает в Target значение TempValue
```

<a id="sym-1492551"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 831 · function

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

AST · строки 831–842

```
833 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
834 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
836 Объявляет — QuantizedType TempValue = {};
837 Записывает в TempValue.X значение QuantizeSignedUnitFloat(static_cast<float>(Source.X), PrecisionBitCount)
838 Записывает в TempValue.Y значение QuantizeSignedUnitFloat(static_cast<float>(Source.Y), PrecisionBitCount)
839 Записывает в TempValue.Z значение QuantizeSignedUnitFloat(static_cast<float>(Source.Z), PrecisionBitCount)
841 Записывает в Target значение TempValue
```

<a id="sym-1492552"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 844 · function

```
void UE::Net::FVectorNetQuantizeNormalNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

AST · строки 844–855

```
846 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
847 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
849 Объявляет — SourceType TempValue;
850 Записывает в TempValue.X значение DequantizeSignedUnitFloat(Source.X, PrecisionBitCount)
851 Записывает в TempValue.Y значение DequantizeSignedUnitFloat(Source.Y, PrecisionBitCount)
852 Записывает в TempValue.Z значение DequantizeSignedUnitFloat(Source.Z, PrecisionBitCount)
854 Записывает в Target значение TempValue
```

<a id="sym-1492553"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 857 · function

```
bool UE::Net::FVectorNetQuantizeNormalNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 857–889

```
859 Если (Args.bStateIsQuantized)
861   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
862   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
865   Возвращает ((Value0.X == Value1.X) & (Value0.Y == Value1.Y) & (Value0.Z == Value1.Z) & (Value0.Unused == Value1.Unused))
867 Иначе
869   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
870   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
872   Если (QuantizeSignedUnitFloat(static_cast<float>(SourceValue0.X), PrecisionBitCount) != QuantizeSignedUnitFloat(static_cast<float>(SourceValue1.X), PrecisionBitCount))
874     Возвращает false
877   Если (QuantizeSignedUnitFloat(static_cast<float>(SourceValue0.Y), PrecisionBitCount) != QuantizeSignedUnitFloat(static_cast<float>(SourceValue1.Y), PrecisionBitCount))
879     Возвращает false
882   Если (QuantizeSignedUnitFloat(static_cast<float>(SourceValue0.Z), PrecisionBitCount) != QuantizeSignedUnitFloat(static_cast<float>(SourceValue1.Z), PrecisionBitCount))
884     Возвращает false
887   Возвращает true
```

<a id="sym-1492554"></a>

## UE::Net::FVectorNetQuantizeNormalNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/PackedVectorNetSerializers.cpp, строка 891 · function

```
bool UE::Net::FVectorNetQuantizeNormalNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 891–905

```
893 Объявляет — const SourceType& Value = *reinterpret_cast<SourceType*>(Args.Source);
894 Если (Value.ContainsNaN())
896   Возвращает false
899 Объявляет — SourceType TempValue;
900 Записывает в TempValue.X значение FMath::Clamp(Value.X, -1.0f, 1.0f)
901 Записывает в TempValue.Y значение FMath::Clamp(Value.Y, -1.0f, 1.0f)
902 Записывает в TempValue.Z значение FMath::Clamp(Value.Z, -1.0f, 1.0f)
904 Возвращает TempValue == Value
```

<a id="sym-1492555"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::MakeStructName

Source/Runtime/Net/Iris/Private/Iris/Serialization/PolymorphicNetSerializer.cpp, строка 28 · function

```
FName UE::Net::FPolymorphicNetSerializerScriptStructCache::MakeStructName(const UScriptStruct * ScriptStruct)
```

AST · строки 28–35

```
30 Если (ScriptStruct == nullptr)
32   Возвращает NAME_None
34 Возвращает FName(*ScriptStruct->GetPathName())
```

<a id="sym-1492556"></a>

## UE::Net::FPolymorphicNetSerializerScriptStructCache::InitForType

Source/Runtime/Net/Iris/Private/Iris/Serialization/PolymorphicNetSerializer.cpp, строка 37 · function

```
void UE::Net::FPolymorphicNetSerializerScriptStructCache::InitForType(const UScriptStruct * InScriptStruct)
```

AST · строки 37–122

```
39 Вызывает IRIS_PROFILER_SCOPE(FPolymorphicNetSerializerScriptStructCache_InitForType)
41 Объявляет — TMap<FName, FTypeInfo> UpdatedRegisteredTypes;
42 Вызывает UpdatedRegisteredTypes.Reserve(RegisteredTypes.Num())
44 Записывает в CommonTraits значение EReplicationStateTraits::None
46 Объявляет — bool bFoundNewScriptStructs = false;
50 Объявляет — TArray<UObject*> Structs;
51 Вызывает Structs.Reserve(EstimatedScriptStructCount)
53 Объявляет — constexpr bool bIncludeDerivedClasses = true;
54 Вызывает GetObjectsOfClass(UScriptStruct::StaticClass(), Structs, bIncludeDerivedClasses, RF_ClassDefaultObject, GetObjectIteratorDefaultInternalExclusionFlags(EInternalObjectFlags::None))
55 Записывает в EstimatedScriptStructCount значение Structs.Max()
56 Перебор — for (const UObject* Object : Structs)
58   Объявляет — const UScriptStruct* Struct = static_cast<const UScriptStruct*>(Object);
59   Если (Struct->IsChildOf(InScriptStruct))
61     Объявляет — FTypeInfo Entry;
62     Объявляет — const FName StructName = MakeStructName(Struct);
63     Записывает в Entry.StructName значение StructName
64     Записывает в Entry.ScriptStruct значение Struct
67     Если (const FTypeInfo* ExistingInfo = RegisteredTypes.Find(StructName))
69       Записывает в Entry.Descriptor значение ExistingInfo->Descriptor
71     Иначе
74       Объявляет — FReplicationStateDescriptorBuilder::FParameters Params;
75       Записывает в Entry.Descriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct, Params)
76       Записывает в bFoundNewScriptStructs значение true
79     Если (Entry.Descriptor.IsValid())
81       Обновляет CommonTraits операцией |= с (Entry.Descriptor->Traits & EReplicationStateTraits::HasObjectReference)
83       Если (FTypeInfo* Existing = UpdatedRegisteredTypes.Find(StructName))
85         Вызывает UE_LOGF(LogIris, Error, "FPolymorphicNetSerializerScriptStructCache::InitForType Duplicate StructName %ls for base %ls (existing %ls, new %ls)", ToCStr(Entry.StructName.ToString()), ToCStr(InScriptStruct->GetName()), ToCStr(Existing->ScriptStruct->GetPathName()), ToCStr(Struct->GetPathName()))
91       Иначе
93         Вызывает UpdatedRegisteredTypes.Add(StructName, MoveTemp(Entry))
96     Иначе
98       Вызывает UE_LOGF(LogIris, Error, "FPolymorphicNetSerializerScriptStructCache::InitForType Failed to create descriptor for type %ls when building cache for base %ls", ToCStr(Struct->GetName()), ToCStr(InScriptStruct->GetName()))
104 Объявляет — const bool bWasUpdated = (UpdatedRegisteredTypes.Num() != RegisteredTypes.Num()) || bFoundNewScriptStructs;
105 Вызывает UE_CLOGF(bWasUpdated, LogIris, Log, "FPolymorphicNetSerializerScriptStructCache::InitForType Updated CachedTypeNames for base %ls, NumCachedTypes: %d", ToCStr(InScriptStruct->GetName()), UpdatedRegisteredTypes.Num())
107 Записывает в RegisteredTypes значение MoveTemp(UpdatedRegisteredTypes)
109 Если (bWasUpdated && bDumpPolymorphicTypeRegistry)
111   Вызывает UE_LOGF(LogIris, Log, "PolymorphicTypeCache for base %ls: %d types registered", ToCStr(InScriptStruct->GetName()), RegisteredTypes.Num())
112   Перебор — for (const TPair<FName, FTypeInfo>& Pair : RegisteredTypes)
114     Объявляет — const FTypeInfo& Info = Pair.Value;
115     Вызывает UE_LOGF(LogIris, Log, "  [%ls] StructName %ls -> %ls (HasObjRef=%ls)", ToCStr(InScriptStruct->GetName()), ToCStr(Info.StructName.ToString()), ToCStr(Info.ScriptStruct->GetName()), EnumHasAnyFlags(Info.Descriptor->Traits, EReplicationStateTraits::HasObjectReference) ? TEXT("Yes") : TEXT("No"))
```

<a id="sym-1492557"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::Alloc

Source/Runtime/Net/Iris/Private/Iris/Serialization/PolymorphicNetSerializer.cpp, строка 129 · function

```
void * UE::Net::Private::FPolymorphicStructNetSerializerInternal::Alloc(FNetSerializationContext & Context,SIZE_T Size,SIZE_T Alignment)
```

AST · строки 129–132

```
131 Возвращает Context.GetInternalContext()->Alloc(Size, Alignment)
```

<a id="sym-1492558"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::Free

Source/Runtime/Net/Iris/Private/Iris/Serialization/PolymorphicNetSerializer.cpp, строка 134 · function

```
void UE::Net::Private::FPolymorphicStructNetSerializerInternal::Free(FNetSerializationContext & Context,void * Ptr)
```

AST · строки 134–137

```
136 Возвращает Context.GetInternalContext()->Free(Ptr)
```

<a id="sym-1492559"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::CollectReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/PolymorphicNetSerializer.cpp, строка 139 · function

```
void UE::Net::Private::FPolymorphicStructNetSerializerInternal::CollectReferences(FNetSerializationContext & Context,FNetReferenceCollector & Collector,const FNetSerializerChangeMaskParam & OuterChangeMaskInfo,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

Возвращает результат FReplicationStateOperationsInternal::CollectReferences с аргументами Context, Collector, OuterChangeMaskInfo, SrcInternalBuffer, Descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FReplicationStateOperationsInternal::CollectReferences(Context, Collector, OuterChangeMaskInfo, SrcInternalBuffer, Descriptor)
```

<a id="sym-1492560"></a>

## UE::Net::Private::FPolymorphicStructNetSerializerInternal::CloneQuantizedState

Source/Runtime/Net/Iris/Private/Iris/Serialization/PolymorphicNetSerializer.cpp, строка 144 · function

```
void UE::Net::Private::FPolymorphicStructNetSerializerInternal::CloneQuantizedState(FNetSerializationContext & Context,uint8 * RESTRICT DstInternalBuffer,const uint8 * RESTRICT SrcInternalBuffer,const FReplicationStateDescriptor * Descriptor)
```

Возвращает результат FReplicationStateOperationsInternal::CloneQuantizedState с аргументами Context, DstInternalBuffer, SrcInternalBuffer, Descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FReplicationStateOperationsInternal::CloneQuantizedState(Context, DstInternalBuffer, SrcInternalBuffer, Descriptor)
```

<a id="sym-1492561"></a>

## UE::Net::FQuantizedObjectReference::operator ==

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.cpp, строка 13 · function

```
bool UE::Net::FQuantizedObjectReference::operator ==(const FQuantizedObjectReference & RHS) const
```

AST · строки 13–25

```
15 Если (!IsRemoteReference() && !RHS.IsRemoteReference())
17   Возвращает NetReference == RHS.NetReference
19 Иначе
19   Если (IsRemoteReference() && RHS.IsRemoteReference())
21     Возвращает *RemoteReferencePtr == *RHS.RemoteReferencePtr
24 Возвращает false
```

<a id="sym-1492562"></a>

## UE::Net::FQuantizedObjectReference::IsValid

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.cpp, строка 27 · function

```
bool UE::Net::FQuantizedObjectReference::IsValid() const
```

AST · строки 27–37

```
29 Если (IsRemoteReference())
31   Возвращает RemoteReferencePtr->IsValid()
33 Иначе
35   Возвращает NetReference.IsValid()
```

<a id="sym-1492563"></a>

## UE::Net::FQuantizedObjectReference::FreeRemoteReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.cpp, строка 39 · function

```
void UE::Net::FQuantizedObjectReference::FreeRemoteReference(FNetSerializationContext & Context,const FNetSerializerBaseArgs & Args)
```

AST · строки 39–53

```
41 Если (RemoteReferencePtr)
43   Объявляет — FNetFreeDynamicStateArgs InternalArgs;
44   Записывает в InternalArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
45   Записывает в InternalArgs.Version значение Args.Version
46   Записывает в InternalArgs.NetSerializerConfig значение UE_NET_GET_SERIALIZER_DEFAULT_CONFIG(FRemoteObjectReferenceNetSerializer)
47   Записывает в InternalArgs.Source значение NetSerializerValuePointer(RemoteReferencePtr)
48   Вызывает UE_NET_GET_SERIALIZER(FRemoteObjectReferenceNetSerializer).FreeDynamicState(Context, InternalArgs)
50   Вызывает Context.GetInternalContext()->Free(RemoteReferencePtr)
51   Записывает в RemoteReferencePtr значение nullptr
```

<a id="sym-1492564"></a>

## UE::Net::FQuantizedObjectReference::ToString

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.cpp, строка 55 · function

```
FString UE::Net::FQuantizedObjectReference::ToString() const
```

AST · строки 55–66

```
57 Если (IsNetReference())
59   Возвращает NetReference.ToString()
61 Иначе
63   Объявляет — const FRemoteObjectId TempId = FRemoteObjectId::CreateFromInt(RemoteReferencePtr->ObjectId);
64   Возвращает FString::Printf(TEXT("Remote: %s"), *TempId.ToString())
```

<a id="sym-1492565"></a>

## UE::Net::FQuantizedObjectReference::SetNetReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 25 · function

```
void UE::Net::FQuantizedObjectReference::SetNetReference(FNetSerializationContext & Context,const FNetSerializerBaseArgs & Args,const FNetObjectReference & InNetReference)
```

AST · строки 25–29

```
27 Вызывает FreeRemoteReference(Context, Args)
28 Записывает в NetReference значение InNetReference
```

<a id="sym-1492566"></a>

## UE::Net::FQuantizedObjectReference::IsNetReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 31 · function

```
bool UE::Net::FQuantizedObjectReference::IsNetReference() const
```

AST · строки 31–34

```
33 Возвращает !IsRemoteReference()
```

<a id="sym-1492567"></a>

## UE::Net::FQuantizedObjectReference::IsRemoteReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 36 · function

```
bool UE::Net::FQuantizedObjectReference::IsRemoteReference() const
```

Результат определяет оператор != для левого операнда RemoteReferencePtr и правого операнда nullptr.

AST · строки 36–39

```
38 Возвращает RemoteReferencePtr != nullptr
```

<a id="sym-1492568"></a>

## UE::Net::FQuantizedObjectReference::operator ==

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 41 · prototype

```
bool UE::Net::FQuantizedObjectReference::operator ==(const FQuantizedObjectReference & RHS) const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492561)

<a id="sym-1492569"></a>

## UE::Net::FQuantizedObjectReference::IsValid

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 42 · prototype

```
bool UE::Net::FQuantizedObjectReference::IsValid() const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492562)

<a id="sym-1492570"></a>

## UE::Net::FQuantizedObjectReference::FreeRemoteReference

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 43 · prototype

```
void UE::Net::FQuantizedObjectReference::FreeRemoteReference(FNetSerializationContext & Context,const FNetSerializerBaseArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492563)

<a id="sym-1492571"></a>

## UE::Net::FQuantizedObjectReference::ToString

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedObjectReference.h, строка 44 · prototype

```
FString UE::Net::FQuantizedObjectReference::ToString() const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492564)

<a id="sym-1492572"></a>

## UE::Net::FQuantizedRemoteObjectReference::IsValid

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedRemoteObjectReference.h, строка 16 · function

```
bool UE::Net::FQuantizedRemoteObjectReference::IsValid() const
```

AST · строки 16–19

```
18 Возвращает ObjectId != 0 && ServerId != 0
```

<a id="sym-1492573"></a>

## UE::Net::FQuantizedRemoteObjectReference::operator ==

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuantizedRemoteObjectReference.h, строка 21 · function

```
bool UE::Net::FQuantizedRemoteObjectReference::operator ==(const FQuantizedRemoteObjectReference & Other) const
```

Результат определяет оператор == для левого операнда ObjectId и правого операнда Other.ObjectId.

AST · строки 21–25

```
24 Возвращает ObjectId == Other.ObjectId
```

<a id="sym-1492574"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 42 · prototype

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492586)

<a id="sym-1492575"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 43 · prototype

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492587)

<a id="sym-1492576"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 45 · prototype

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492588)

<a id="sym-1492577"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 46 · prototype

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492589)

<a id="sym-1492578"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 48 · prototype

```
bool UE::Net::Private::FUnitQuatNetSerializerBase::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492590)

<a id="sym-1492579"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 49 · prototype

```
bool UE::Net::Private::FUnitQuatNetSerializerBase::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492591)

<a id="sym-1492580"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::FloatAsUint

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 52 · prototype

```
UintType UE::Net::Private::FUnitQuatNetSerializerBase::FloatAsUint(FloatType Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492583)

<a id="sym-1492581"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::UintAsFloat

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 53 · prototype

```
FloatType UE::Net::Private::FUnitQuatNetSerializerBase::UintAsFloat(UintType Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492584)

<a id="sym-1492582"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::GetUnitQuat

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 55 · prototype

```
T UE::Net::Private::FUnitQuatNetSerializerBase::GetUnitQuat(const T & Value)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492585)

<a id="sym-1492583"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::FloatAsUint

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 64 · function

```
FUnitQuatNetSerializerBase<T>::UintType UE::Net::Private::FUnitQuatNetSerializerBase::FloatAsUint(FloatType Value)
```

AST · строки 64–75

```
66 Операция — union FFloatAsUint { FloatType Float; UintType Uint; }
72 Объявляет — FFloatAsUint FloatAsUint;
73 Записывает в FloatAsUint.Float значение Value
74 Возвращает FloatAsUint.Uint
```

<a id="sym-1492584"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::UintAsFloat

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 78 · function

```
FUnitQuatNetSerializerBase<T>::FloatType UE::Net::Private::FUnitQuatNetSerializerBase::UintAsFloat(UintType Value)
```

AST · строки 78–89

```
80 Операция — union FFloatAsUint { FloatType Float; UintType Uint; }
86 Объявляет — FFloatAsUint FloatAsUint;
87 Записывает в FloatAsUint.Uint значение Value
88 Возвращает FloatAsUint.Float
```

<a id="sym-1492585"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::GetUnitQuat

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 92 · function

```
T UE::Net::Private::FUnitQuatNetSerializerBase::GetUnitQuat(const T & Value)
```

AST · строки 92–114

```
94 Объявляет — constexpr FloatType SmallNumber = FloatType(UE_SMALL_NUMBER);
95 Объявляет — T UnitQuat = Value;
96 Если (UnitQuat.SizeSquared() <= SmallNumber)
98   Записывает в UnitQuat значение T::Identity
100 Иначе
103   Если (!UnitQuat.IsNormalized())
105     Вызывает UnitQuat.Normalize()
108   Записывает в UnitQuat.X значение FMath::Clamp(UnitQuat.X, -FloatType(1), FloatType(1))
109   Записывает в UnitQuat.Y значение FMath::Clamp(UnitQuat.Y, -FloatType(1), FloatType(1))
110   Записывает в UnitQuat.Z значение FMath::Clamp(UnitQuat.Z, -FloatType(1), FloatType(1))
113 Возвращает UnitQuat
```

<a id="sym-1492586"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 117 · function

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 117–158

```
119 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
121 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
122 Вызывает Writer->WriteBits(Value.Flags, 7U)
123 Если (sizeof(FloatType) == 4U)
125   Если (Value.Flags & EQuantizedFlags::XIsNotZero)
127     Вызывает Writer->WriteBits(Value.X, SignificandBitCount)
129   Если (Value.Flags & EQuantizedFlags::YIsNotZero)
131     Вызывает Writer->WriteBits(Value.Y, SignificandBitCount)
133   Если (Value.Flags & EQuantizedFlags::ZIsNotZero)
135     Вызывает Writer->WriteBits(Value.Z, SignificandBitCount)
138 Иначе
140   Объявляет — constexpr uint32 BitCountForHighBits = SignificandBitCount - 32U;
142   Если (Value.Flags & EQuantizedFlags::XIsNotZero)
144     Вызывает Writer->WriteBits(static_cast<uint32>(Value.X), 32U)
145     Вызывает Writer->WriteBits(static_cast<uint32>(Value.X >> 32U), BitCountForHighBits)
147   Если (Value.Flags & EQuantizedFlags::YIsNotZero)
149     Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y), 32U)
150     Вызывает Writer->WriteBits(static_cast<uint32>(Value.Y >> 32U), BitCountForHighBits)
152   Если (Value.Flags & EQuantizedFlags::ZIsNotZero)
154     Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z), 32U)
155     Вызывает Writer->WriteBits(static_cast<uint32>(Value.Z >> 32U), BitCountForHighBits)
```

<a id="sym-1492587"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 161 · function

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 161–240

```
163 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
165 Объявляет — QuantizedType TempValue = {};
166 Записывает в TempValue.Flags значение Reader->ReadBits(7U)
167 Если (sizeof(FloatType) == 4U)
169   Объявляет — constexpr UintType IncreaseExponent = UintType(1) << SignificandBitCount;
171   Если (TempValue.Flags & EQuantizedFlags::XIsNotZero)
173     Записывает в TempValue.X значение Reader->ReadBits(SignificandBitCount)
174     Если (TempValue.X == 0)
176       Записывает в TempValue.X значение IncreaseExponent
180   Если (TempValue.Flags & EQuantizedFlags::YIsNotZero)
182     Записывает в TempValue.Y значение Reader->ReadBits(SignificandBitCount)
183     Если (TempValue.Y == 0)
185       Записывает в TempValue.Y значение IncreaseExponent
189   Если (TempValue.Flags & EQuantizedFlags::ZIsNotZero)
191     Записывает в TempValue.Z значение Reader->ReadBits(SignificandBitCount)
192     Если (TempValue.Z == 0)
194       Записывает в TempValue.Z значение IncreaseExponent
198 Иначе
200   Объявляет — constexpr UintType IncreaseExponent = UintType(1) << SignificandBitCount;
201   Объявляет — constexpr uint32 BitCountForHighBits = SignificandBitCount - 32U;
202   Если (TempValue.Flags & EQuantizedFlags::XIsNotZero)
204     Записывает в TempValue.X значение Reader->ReadBits(32U)
205     Обновляет TempValue.X операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
206     Если (TempValue.X == 0)
208       Записывает в TempValue.X значение IncreaseExponent
212   Если (TempValue.Flags & EQuantizedFlags::YIsNotZero)
214     Записывает в TempValue.Y значение Reader->ReadBits(32U)
215     Обновляет TempValue.Y операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
216     Если (TempValue.Y == 0)
218       Записывает в TempValue.Y значение IncreaseExponent
222   Если (TempValue.Flags & EQuantizedFlags::ZIsNotZero)
224     Записывает в TempValue.Z значение Reader->ReadBits(32U)
225     Обновляет TempValue.Z операцией |= с static_cast<uint64>(Reader->ReadBits(BitCountForHighBits)) << 32U
226     Если (TempValue.Z == 0)
228       Записывает в TempValue.Z значение IncreaseExponent
234 Обновляет TempValue.X операцией += с FloatOneAsUint
235 Обновляет TempValue.Y операцией += с FloatOneAsUint
236 Обновляет TempValue.Z операцией += с FloatOneAsUint
238 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
239 Записывает в Value значение TempValue
```

<a id="sym-1492588"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 243 · function

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

AST · строки 243–289

```
245 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
246 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
248 Объявляет — SourceType TempSource = Source;
249 Объявляет — QuantizedType TempValue = {};
251 Если (TempSource.SizeSquared() <= SMALL_NUMBER)
253   Записывает в TempSource значение SourceType(FloatType(0), FloatType(0), FloatType(0), FloatType(1))
255 Иначе
258   Если (!TempSource.IsNormalized())
260     Вызывает TempSource.Normalize()
263   Записывает в TempSource.X значение FMath::Clamp(TempSource.X, -FloatType(1), FloatType(1))
264   Записывает в TempSource.Y значение FMath::Clamp(TempSource.Y, -FloatType(1), FloatType(1))
265   Записывает в TempSource.Z значение FMath::Clamp(TempSource.Z, -FloatType(1), FloatType(1))
268 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::XIsNegative*(FloatAsUint(TempSource.X) >> SignBitShiftAmount)
269 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::YIsNegative*(FloatAsUint(TempSource.Y) >> SignBitShiftAmount)
270 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::ZIsNegative*(FloatAsUint(TempSource.Z) >> SignBitShiftAmount)
271 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::WIsNegative*(FloatAsUint(TempSource.W) >> SignBitShiftAmount)
275 Записывает в TempSource.X значение FGenericPlatformMath::Abs(TempSource.X) + FloatType(1)
276 Записывает в TempSource.Y значение FGenericPlatformMath::Abs(TempSource.Y) + FloatType(1)
277 Записывает в TempSource.Z значение FGenericPlatformMath::Abs(TempSource.Z) + FloatType(1)
280 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::XIsNotZero*(FloatAsUint(TempSource.X) != FloatOneAsUint)
281 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::YIsNotZero*(FloatAsUint(TempSource.Y) != FloatOneAsUint)
282 Обновляет TempValue.Flags операцией |= с EQuantizedFlags::ZIsNotZero*(FloatAsUint(TempSource.Z) != FloatOneAsUint)
284 Записывает в TempValue.X значение FloatAsUint(TempSource.X)
285 Записывает в TempValue.Y значение FloatAsUint(TempSource.Y)
286 Записывает в TempValue.Z значение FloatAsUint(TempSource.Z)
288 Записывает в Target значение TempValue
```

<a id="sym-1492589"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 292 · function

```
void UE::Net::Private::FUnitQuatNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

AST · строки 292–318

```
294 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
295 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
298 Объявляет — SourceType TempValue;
299 Записывает в TempValue.X значение UintAsFloat(Source.X) - FloatType(1)
300 Записывает в TempValue.Y значение UintAsFloat(Source.Y) - FloatType(1)
301 Записывает в TempValue.Z значение UintAsFloat(Source.Z) - FloatType(1)
302 Записывает в TempValue.W значение FloatType(0)
304 Записывает в TempValue.W значение FPlatformMath::Sqrt(FMath::Max(FloatType(0), FloatType(1) - TempValue.SizeSquared()))
307 Операция — static_assert((EQuantizedFlags::XIsNegative >> 3U) == 1U, "EQuantizedFlags are broken.");
308 Операция — static_assert((EQuantizedFlags::YIsNegative >> 4U) == 1U, "EQuantizedFlags are broken.");
309 Операция — static_assert((EQuantizedFlags::ZIsNegative >> 5U) == 1U, "EQuantizedFlags are broken.");
310 Операция — static_assert((EQuantizedFlags::WIsNegative >> 6U) == 1U, "EQuantizedFlags are broken.");
312 Записывает в TempValue.X значение UintAsFloat(FloatAsUint(TempValue.X) | (UintType(Source.Flags & EQuantizedFlags::XIsNegative) << (SignBitShiftAmount - 3U)))
313 Записывает в TempValue.Y значение UintAsFloat(FloatAsUint(TempValue.Y) | (UintType(Source.Flags & EQuantizedFlags::YIsNegative) << (SignBitShiftAmount - 4U)))
314 Записывает в TempValue.Z значение UintAsFloat(FloatAsUint(TempValue.Z) | (UintType(Source.Flags & EQuantizedFlags::ZIsNegative) << (SignBitShiftAmount - 5U)))
315 Записывает в TempValue.W значение UintAsFloat(FloatAsUint(TempValue.W) | (UintType(Source.Flags & EQuantizedFlags::WIsNegative) << (SignBitShiftAmount - 6U)))
317 Записывает в Target значение TempValue
```

<a id="sym-1492590"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 321 · function

```
bool UE::Net::Private::FUnitQuatNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 321–342

```
323 Если (Args.bStateIsQuantized)
325   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
326   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
328   Возвращает ((Value0.X == Value1.X) & (Value0.Y == Value1.Y) & (Value0.Z == Value1.Z) & (Value0.Flags == Value1.Flags))
330 Иначе
332   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
333   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
336   Объявляет — SourceType UnitQuat0 = GetUnitQuat(SourceValue0);
337   Объявляет — SourceType UnitQuat1 = GetUnitQuat(SourceValue1);
339   Возвращает ((UnitQuat0.X == UnitQuat1.X) & (UnitQuat0.Y == UnitQuat1.Y) & (UnitQuat0.Z == UnitQuat1.Z) & ((FloatAsUint(UnitQuat0.W) & SignBit) == (FloatAsUint(UnitQuat1.W) & SignBit)))
```

<a id="sym-1492591"></a>

## UE::Net::Private::FUnitQuatNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 345 · function

```
bool UE::Net::Private::FUnitQuatNetSerializerBase::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 345–355

```
347 Объявляет — const SourceType& Value = *reinterpret_cast<SourceType*>(Args.Source);
349 Если (!Value.IsNormalized())
351   Возвращает false
354 Возвращает true
```

<a id="sym-1492592"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 375 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUnitQuatNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492593"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 386 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUnitQuat4fNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492594"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/QuatNetSerializers.cpp, строка 397 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUnitQuat4dNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492595"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::FRemoteObjectIdNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492602)

<a id="sym-1492596"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 28 · prototype

```
void UE::Net::FRemoteObjectIdNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492603)

<a id="sym-1492597"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 30 · prototype

```
void UE::Net::FRemoteObjectIdNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492604)

<a id="sym-1492598"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 31 · prototype

```
void UE::Net::FRemoteObjectIdNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492605)

<a id="sym-1492599"></a>

## UE::Net::FRemoteObjectIdNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 33 · prototype

```
bool UE::Net::FRemoteObjectIdNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492606)

<a id="sym-1492600"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 34 · prototype

```
bool UE::Net::FRemoteObjectIdNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492607)

<a id="sym-1492601"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 36 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FRemoteObjectIdNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492602"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 40 · function

```
void UE::Net::FRemoteObjectIdNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 40–47

```
42 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
44 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
46 Вызывает WriteUint64(Writer, Value)
```

<a id="sym-1492603"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 49 · function

```
void UE::Net::FRemoteObjectIdNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 49–56

```
51 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
53 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
55 Записывает в Value значение ReadUint64(Reader)
```

<a id="sym-1492604"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 58 · function

```
void UE::Net::FRemoteObjectIdNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 58–69

```
60 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
61 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
63 Объявляет — FRemoteObjectId GlobalizedId = SourceValue.GetGlobalized();
64 Записывает в TargetValue значение GlobalizedId.Id
66 Объявляет — FRemoteObjectId LocalizedId;
67 Записывает в LocalizedId.Id значение TargetValue
68 Вызывает checkf(LocalizedId.GetServerId().Id != (uint32)ERemoteServerIdConstants::Local, TEXT("Local server id should never be serialized"))
```

<a id="sym-1492605"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 71 · function

```
void UE::Net::FRemoteObjectIdNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 71–80

```
73 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
74 Объявляет — QuantizedType& QuantizedValue = *reinterpret_cast<QuantizedType*>(Args.Source);
76 Объявляет — FRemoteObjectId LocalizedId;
77 Записывает в LocalizedId.Id значение QuantizedValue
78 Вызывает checkf(LocalizedId.GetServerId().Id != (uint32)ERemoteServerIdConstants::Local, TEXT("Local server id should never be serialized"))
79 Записывает в TargetValue значение LocalizedId.GetLocalized()
```

<a id="sym-1492606"></a>

## UE::Net::FRemoteObjectIdNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 82 · function

```
bool UE::Net::FRemoteObjectIdNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 82–98

```
84 Если (Args.bStateIsQuantized)
86   Объявляет — const QuantizedType& QuantizedValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
87   Объявляет — const QuantizedType& QuantizedValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
89   Возвращает QuantizedValue0 == QuantizedValue1
91 Иначе
93   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
94   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
96   Возвращает SourceValue0 == SourceValue1
```

<a id="sym-1492607"></a>

## UE::Net::FRemoteObjectIdNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectIdNetSerializer.cpp, строка 100 · function

```
bool UE::Net::FRemoteObjectIdNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 100–109

```
102 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
105 Объявляет — const bool bServerIdValid = SourceValue.GetServerId().GetIdNumber() <= MAX_REMOTE_OBJECT_SERVER_ID;
106 Объявляет — const bool bSerialNumberValid = SourceValue.SerialNumber <= MAX_REMOTE_OBJECT_SERIAL_NUMBER;
108 Возвращает bServerIdValid && bSerialNumberValid
```

<a id="sym-1492608"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 34 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492621)

<a id="sym-1492609"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 35 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492622)

<a id="sym-1492610"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 37 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492623)

<a id="sym-1492611"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 38 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492624)

<a id="sym-1492612"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 40 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492625)

<a id="sym-1492613"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 41 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492626)

<a id="sym-1492614"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 43 · prototype

```
bool UE::Net::FRemoteObjectReferenceNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492627)

<a id="sym-1492615"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 44 · prototype

```
bool UE::Net::FRemoteObjectReferenceNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492628)

<a id="sym-1492616"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 46 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492630)

<a id="sym-1492617"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 47 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492631)

<a id="sym-1492618"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 49 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492629)

<a id="sym-1492619"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 55 · prototype

```
void UE::Net::FRemoteObjectReferenceNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492632)

<a id="sym-1492620"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 62 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FRemoteObjectReferenceNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492621"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 70 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 70–87

```
72 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
74 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
76 Операция — static_assert(sizeof(Value.ObjectId) == 8, "Size of ObjectId expected to be 8 bytes");
77 Вызывает Writer->WriteBits(static_cast<uint32>(Value.ObjectId), 32U)
78 Вызывает Writer->WriteBits(static_cast<uint32>(Value.ObjectId >> 32U), 32U)
80 Вызывает Writer->WriteBits(Value.ServerId, REMOTE_OBJECT_SERVER_ID_BIT_SIZE)
83 Объявляет — FNetSerializeArgs InternalArgs = Args;
84 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
85 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&Value.QuantizedPathNameStruct[0])
86 Вызывает RemoteObjectPathNameNetSerializer->Serialize(Context, InternalArgs)
```

<a id="sym-1492622"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 89 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 89–104

```
91 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
93 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
95 Записывает в Value.ObjectId значение Reader->ReadBits(32U)
96 Обновляет Value.ObjectId операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
98 Записывает в Value.ServerId значение static_cast<uint16>(Reader->ReadBits(REMOTE_OBJECT_SERVER_ID_BIT_SIZE))
100 Объявляет — FNetDeserializeArgs InternalArgs = Args;
101 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
102 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&Value.QuantizedPathNameStruct[0])
103 Вызывает RemoteObjectPathNameNetSerializer->Deserialize(Context, InternalArgs)
```

<a id="sym-1492623"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 106 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 106–123

```
108 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
110 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
112 Операция — static_assert(sizeof(Value.ObjectId) == 8, "Size of ObjectId expected to be 8 bytes");
113 Вызывает Writer->WriteBits(static_cast<uint32>(Value.ObjectId), 32U)
114 Вызывает Writer->WriteBits(static_cast<uint32>(Value.ObjectId >> 32U), 32U)
116 Вызывает Writer->WriteBits(Value.ServerId, REMOTE_OBJECT_SERVER_ID_BIT_SIZE)
119 Объявляет — FNetSerializeDeltaArgs InternalArgs = Args;
120 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
121 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&Value.QuantizedPathNameStruct[0])
122 Вызывает RemoteObjectPathNameNetSerializer->SerializeDelta(Context, InternalArgs)
```

<a id="sym-1492624"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 125 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 125–140

```
127 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
129 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
131 Записывает в Value.ObjectId значение Reader->ReadBits(32U)
132 Обновляет Value.ObjectId операцией |= с static_cast<uint64>(Reader->ReadBits(32U)) << 32U
134 Записывает в Value.ServerId значение static_cast<uint16>(Reader->ReadBits(REMOTE_OBJECT_SERVER_ID_BIT_SIZE))
136 Объявляет — FNetDeserializeDeltaArgs InternalArgs = Args;
137 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
138 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&Value.QuantizedPathNameStruct[0])
139 Вызывает RemoteObjectPathNameNetSerializer->DeserializeDelta(Context, InternalArgs)
```

<a id="sym-1492625"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 142 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 142–165

```
144 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
145 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
147 Записывает в TargetValue.ObjectId значение SourceValue.GetRemoteId().GetIdNumber()
148 Записывает в TargetValue.ServerId значение static_cast<uint16>(SourceValue.GetSharingServerId().GetIdNumber())
150 Объявляет — FRemoteObjectPathName PathName;
151 Если (SourceValue.GetRemoteId().IsValid())
153   Если (UObject* ExistingObject = StaticFindObjectFastInternal(SourceValue.GetRemoteId()))
155     Вызывает UE::RemoteObject::Transfer::RegisterSharedObject(ExistingObject)
156     Записывает в PathName значение FRemoteObjectPathName(ExistingObject)
160 Объявляет — FNetQuantizeArgs InternalArgs = Args;
161 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&PathName)
162 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&TargetValue.QuantizedPathNameStruct[0])
163 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
164 Возвращает RemoteObjectPathNameNetSerializer->Quantize(Context, InternalArgs)
```

<a id="sym-1492626"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 167 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 167–185

```
169 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
170 Объявляет — QuantizedType& QuantizedValue = *reinterpret_cast<QuantizedType*>(Args.Source);
172 Объявляет — FRemoteObjectId ObjectId;
173 Записывает в ObjectId.Id значение QuantizedValue.ObjectId
175 Объявляет — FRemoteObjectPathName PathName;
177 Объявляет — FNetDequantizeArgs InternalArgs = Args;
178 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&QuantizedValue.QuantizedPathNameStruct[0])
179 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&PathName)
180 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
182 Вызывает RemoteObjectPathNameNetSerializer->Dequantize(Context, InternalArgs)
184 Вызывает TargetValue.NetDequantize(ObjectId.GetLocalized(), FRemoteServerId::FromIdNumber(QuantizedValue.ServerId).GetLocalized(), PathName)
```

<a id="sym-1492627"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 187 · function

```
bool UE::Net::FRemoteObjectReferenceNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 187–203

```
189 Если (Args.bStateIsQuantized)
191   Объявляет — const QuantizedType& QuantizedValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
192   Объявляет — const QuantizedType& QuantizedValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
194   Возвращает QuantizedValue0 == QuantizedValue1
196 Иначе
198   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
199   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
201   Возвращает SourceValue0 == SourceValue1
```

<a id="sym-1492628"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 205 · function

```
bool UE::Net::FRemoteObjectReferenceNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 205–211

```
207 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
210 Возвращает SourceValue.GetRemoteId().IsValid() == SourceValue.GetSharingServerId().IsValid()
```

<a id="sym-1492629"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 213 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 213–216

```
214 Пустое тело функции.
```

<a id="sym-1492630"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 218 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 218–231

```
220 Объявляет — QuantizedType& SourceValue = *reinterpret_cast<QuantizedType*>(Args.Source);
221 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
223 Записывает в TargetValue.ObjectId значение SourceValue.ObjectId
224 Записывает в TargetValue.ServerId значение SourceValue.ServerId
226 Объявляет — FNetCloneDynamicStateArgs InternalArgs = Args;
227 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
228 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.QuantizedPathNameStruct[0])
229 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&TargetValue.QuantizedPathNameStruct[0])
230 Возвращает RemoteObjectPathNameNetSerializer->CloneDynamicState(Context, InternalArgs)
```

<a id="sym-1492631"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 233 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 233–241

```
235 Объявляет — QuantizedType& SourceValue = *reinterpret_cast<QuantizedType*>(Args.Source);
237 Объявляет — FNetFreeDynamicStateArgs InternalArgs = Args;
238 Записывает в InternalArgs.NetSerializerConfig значение &RemoteObjectPathNameNetSerializerConfig
239 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.QuantizedPathNameStruct[0])
240 Возвращает RemoteObjectPathNameNetSerializer->FreeDynamicState(Context, InternalArgs)
```

<a id="sym-1492632"></a>

## UE::Net::FRemoteObjectReferenceNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteObjectReferenceNetSerializer.cpp, строка 243 · function

```
void UE::Net::FRemoteObjectReferenceNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 243–256

```
245 Объявляет — UStruct* Struct = TBaseStructure<FRemoteObjectPathName>::Get();
246 Записывает в RemoteObjectPathNameNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct)
247 Объявляет — const FReplicationStateDescriptor* Descriptor = RemoteObjectPathNameNetSerializerConfig.StateDescriptor.GetReference();
248 Вызывает check(Descriptor != nullptr)
251 Операция — static_assert(offsetof(QuantizedType, QuantizedPathNameStruct) == 16U, "Expected buffer for struct to be at offset 16 of QuantizedType.");
252 Если (sizeof(QuantizedType::QuantizedPathNameStruct) < Descriptor->InternalSize || alignof(QuantizedType) < Descriptor->InternalAlignment)
254   Вызывает LowLevelFatalError(TEXT("QuantizedType::QuantizedStruct for FRemoteObjectReferenceNetSerializer has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(QuantizedType::QuantizedPathNameStruct)), uint32(alignof(QuantizedType)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
```

<a id="sym-1492633"></a>

## UE::Net::FRemoteServerIdNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::FRemoteServerIdNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492640)

<a id="sym-1492634"></a>

## UE::Net::FRemoteServerIdNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 27 · prototype

```
void UE::Net::FRemoteServerIdNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492641)

<a id="sym-1492635"></a>

## UE::Net::FRemoteServerIdNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::FRemoteServerIdNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492642)

<a id="sym-1492636"></a>

## UE::Net::FRemoteServerIdNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 30 · prototype

```
void UE::Net::FRemoteServerIdNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492643)

<a id="sym-1492637"></a>

## UE::Net::FRemoteServerIdNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 32 · prototype

```
bool UE::Net::FRemoteServerIdNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492644)

<a id="sym-1492638"></a>

## UE::Net::FRemoteServerIdNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 33 · prototype

```
bool UE::Net::FRemoteServerIdNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492645)

<a id="sym-1492639"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 35 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FRemoteServerIdNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492640"></a>

## UE::Net::FRemoteServerIdNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 39 · function

```
void UE::Net::FRemoteServerIdNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 39–46

```
41 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
43 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
45 Вызывает Writer->WriteBits(Value, REMOTE_OBJECT_SERVER_ID_BIT_SIZE)
```

<a id="sym-1492641"></a>

## UE::Net::FRemoteServerIdNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 48 · function

```
void UE::Net::FRemoteServerIdNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 48–55

```
50 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Target);
52 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
54 Записывает в Value значение static_cast<uint16>(Reader->ReadBits(REMOTE_OBJECT_SERVER_ID_BIT_SIZE))
```

<a id="sym-1492642"></a>

## UE::Net::FRemoteServerIdNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 57 · function

```
void UE::Net::FRemoteServerIdNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 57–66

```
59 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
60 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
62 Объявляет — FRemoteServerId GlobalizedId = SourceValue.GetGlobalized();
63 Записывает в TargetValue значение static_cast<QuantizedType>(GlobalizedId.Id)
65 Вызывает checkf(TargetValue != static_cast<QuantizedType>(ERemoteServerIdConstants::Local), TEXT("Local server id should never be serialized"))
```

<a id="sym-1492643"></a>

## UE::Net::FRemoteServerIdNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 68 · function

```
void UE::Net::FRemoteServerIdNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 68–78

```
70 Объявляет — SourceType& TargetValue = *reinterpret_cast<SourceType*>(Args.Target);
71 Объявляет — QuantizedType& QuantizedValue = *reinterpret_cast<QuantizedType*>(Args.Source);
73 Вызывает checkf(QuantizedValue != static_cast<QuantizedType>(ERemoteServerIdConstants::Local), TEXT("Local server id should never be serialized"))
75 Объявляет — FRemoteServerId LocalizedId;
76 Записывает в LocalizedId.Id значение QuantizedValue
77 Записывает в TargetValue значение LocalizedId.GetLocalized()
```

<a id="sym-1492644"></a>

## UE::Net::FRemoteServerIdNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 80 · function

```
bool UE::Net::FRemoteServerIdNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 80–96

```
82 Если (Args.bStateIsQuantized)
84   Объявляет — const QuantizedType& QuantizedValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
85   Объявляет — const QuantizedType& QuantizedValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
87   Возвращает QuantizedValue0 == QuantizedValue1
89 Иначе
91   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
92   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
94   Возвращает SourceValue0 == SourceValue1
```

<a id="sym-1492645"></a>

## UE::Net::FRemoteServerIdNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RemoteServerIdNetSerializer.cpp, строка 98 · function

```
bool UE::Net::FRemoteServerIdNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 98–104

```
100 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
103 Возвращает SourceValue.GetIdNumber() <= MAX_REMOTE_OBJECT_SERVER_ID
```

<a id="sym-1492646"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 28 · prototype

```
void UE::Net::FRotatorAsShortNetSerializerBase::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492662)

<a id="sym-1492647"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 29 · prototype

```
void UE::Net::FRotatorAsShortNetSerializerBase::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492663)

<a id="sym-1492648"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 31 · prototype

```
void UE::Net::FRotatorAsShortNetSerializerBase::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492664)

<a id="sym-1492649"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 32 · prototype

```
void UE::Net::FRotatorAsShortNetSerializerBase::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492665)

<a id="sym-1492650"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 34 · prototype

```
void UE::Net::FRotatorAsShortNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492666)

<a id="sym-1492651"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 35 · prototype

```
void UE::Net::FRotatorAsShortNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492667)

<a id="sym-1492652"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 37 · prototype

```
bool UE::Net::FRotatorAsShortNetSerializerBase::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492668)

<a id="sym-1492653"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 38 · prototype

```
bool UE::Net::FRotatorAsShortNetSerializerBase::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492669)

<a id="sym-1492654"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 68 · prototype

```
void UE::Net::FRotatorAsByteNetSerializerBase::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492670)

<a id="sym-1492655"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 69 · prototype

```
void UE::Net::FRotatorAsByteNetSerializerBase::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492671)

<a id="sym-1492656"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 71 · prototype

```
void UE::Net::FRotatorAsByteNetSerializerBase::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492672)

<a id="sym-1492657"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 72 · prototype

```
void UE::Net::FRotatorAsByteNetSerializerBase::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492673)

<a id="sym-1492658"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 74 · prototype

```
void UE::Net::FRotatorAsByteNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492674)

<a id="sym-1492659"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 75 · prototype

```
void UE::Net::FRotatorAsByteNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492675)

<a id="sym-1492660"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 77 · prototype

```
bool UE::Net::FRotatorAsByteNetSerializerBase::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492676)

<a id="sym-1492661"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 78 · prototype

```
bool UE::Net::FRotatorAsByteNetSerializerBase::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492677)

<a id="sym-1492662"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 95 · function

```
void UE::Net::FRotatorAsShortNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 95–113

```
97 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
99 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
100 Вызывает Writer->WriteBits(Value.XYZIsNotZero, 3U)
101 Если (Value.XYZIsNotZero & XDiffersMask)
103   Вызывает Writer->WriteBits(Value.X, 16U)
105 Если (Value.XYZIsNotZero & YDiffersMask)
107   Вызывает Writer->WriteBits(Value.Y, 16U)
109 Если (Value.XYZIsNotZero & ZDiffersMask)
111   Вызывает Writer->WriteBits(Value.Z, 16U)
```

<a id="sym-1492663"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 116 · function

```
void UE::Net::FRotatorAsShortNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 116–129

```
118 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
120 Объявляет — QuantizedType Value;
121 Объявляет — const uint16 XYZIsNotZero = static_cast<uint16>(Reader->ReadBits(3U));
122 Записывает в Value.XYZIsNotZero значение XYZIsNotZero
123 Записывает в Value.X значение static_cast<uint16>(XYZIsNotZero & XDiffersMask ? Reader->ReadBits(16U) : 0U)
124 Записывает в Value.Y значение static_cast<uint16>(XYZIsNotZero & YDiffersMask ? Reader->ReadBits(16U) : 0U)
125 Записывает в Value.Z значение static_cast<uint16>(XYZIsNotZero & ZDiffersMask ? Reader->ReadBits(16U) : 0U)
127 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
128 Записывает в Target значение Value
```

<a id="sym-1492664"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 132 · function

```
void UE::Net::FRotatorAsShortNetSerializerBase::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 132–164

```
138 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
139 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
141 Объявляет — const uint16 DX = Value.X - PrevValue.X;
142 Объявляет — const uint16 DY = Value.Y - PrevValue.Y;
143 Объявляет — const uint16 DZ = Value.Z - PrevValue.Z;
145 Объявляет — uint32 XYZDiffers = 0;
146 Обновляет XYZDiffers операцией |= с (DX != 0) ? uint32(XDiffersMask) : uint32(0)
147 Обновляет XYZDiffers операцией |= с (DY != 0) ? uint32(YDiffersMask) : uint32(0)
148 Обновляет XYZDiffers операцией |= с (DZ != 0) ? uint32(ZDiffersMask) : uint32(0)
150 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
151 Вызывает Writer->WriteBits(XYZDiffers, 3U)
152 Если (XYZDiffers & XDiffersMask)
154   Вызывает Writer->WriteBits(DX, 16U)
156 Если (XYZDiffers & YDiffersMask)
158   Вызывает Writer->WriteBits(DY, 16U)
160 Если (XYZDiffers & ZDiffersMask)
162   Вызывает Writer->WriteBits(DZ, 16U)
```

<a id="sym-1492665"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 167 · function

```
void UE::Net::FRotatorAsShortNetSerializerBase::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 167–200

```
169 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
171 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
172 Объявляет — QuantizedType TempValue = PrevValue;
174 Объявляет — const uint32 XYZDiffers = Reader->ReadBits(3U);
175 Если (XYZDiffers & XDiffersMask)
177   Объявляет — const uint16 DX = static_cast<uint16>(Reader->ReadBits(16U));
178   Обновляет TempValue.X операцией += с DX
180 Если (XYZDiffers & YDiffersMask)
182   Объявляет — const uint16 DY = static_cast<uint16>(Reader->ReadBits(16U));
183   Обновляет TempValue.Y операцией += с DY
185 Если (XYZDiffers & ZDiffersMask)
187   Объявляет — const uint16 DZ = static_cast<uint16>(Reader->ReadBits(16U));
188   Обновляет TempValue.Z операцией += с DZ
192 Объявляет — uint16 XYZIsNotZero = 0U;
193 Обновляет XYZIsNotZero операцией |= с (TempValue.X != 0 ? XDiffersMask : 0U)
194 Обновляет XYZIsNotZero операцией |= с (TempValue.Y != 0 ? YDiffersMask : 0U)
195 Обновляет XYZIsNotZero операцией |= с (TempValue.Z != 0 ? ZDiffersMask : 0U)
196 Записывает в TempValue.XYZIsNotZero значение XYZIsNotZero
198 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
199 Записывает в Target значение TempValue
```

<a id="sym-1492666"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 203 · function

```
void UE::Net::FRotatorAsShortNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

AST · строки 203–219

```
205 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
206 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
208 Объявляет — QuantizedType TempValue = {};
210 Записывает в TempValue.X значение SourceType::CompressAxisToShort(Source.Pitch)
211 Записывает в TempValue.Y значение SourceType::CompressAxisToShort(Source.Yaw)
212 Записывает в TempValue.Z значение SourceType::CompressAxisToShort(Source.Roll)
214 Обновляет TempValue.XYZIsNotZero операцией |= с (TempValue.X != 0) ? XDiffersMask : uint16(0)
215 Обновляет TempValue.XYZIsNotZero операцией |= с (TempValue.Y != 0) ? YDiffersMask : uint16(0)
216 Обновляет TempValue.XYZIsNotZero операцией |= с (TempValue.Z != 0) ? ZDiffersMask : uint16(0)
218 Записывает в Target значение TempValue
```

<a id="sym-1492667"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 222 · function

```
void UE::Net::FRotatorAsShortNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

AST · строки 222–234

```
224 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
225 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
227 Объявляет — SourceType TempValue;
229 Записывает в TempValue.Pitch значение SourceType::DecompressAxisFromShort(Source.X)
230 Записывает в TempValue.Yaw значение SourceType::DecompressAxisFromShort(Source.Y)
231 Записывает в TempValue.Roll значение SourceType::DecompressAxisFromShort(Source.Z)
233 Записывает в Target значение TempValue
```

<a id="sym-1492668"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 237 · function

```
bool UE::Net::FRotatorAsShortNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 237–260

```
239 Если (Args.bStateIsQuantized)
241   Объявляет — const QuantizedType& SourceValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
242   Объявляет — const QuantizedType& SourceValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
244   Объявляет — const bool bXIsEqual = (SourceValue0.X == SourceValue1.X);
245   Объявляет — const bool bYIsEqual = (SourceValue0.Y == SourceValue1.Y);
246   Объявляет — const bool bZIsEqual = (SourceValue0.Z == SourceValue1.Z);
247   Объявляет — const bool bFlagsAreEqual = (SourceValue0.XYZIsNotZero == SourceValue1.XYZIsNotZero);
248   Возвращает bXIsEqual & bYIsEqual & bZIsEqual & bFlagsAreEqual
250 Иначе
252   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
253   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
255   Объявляет — const bool bPitchIsEqual = (SourceValue0.Pitch == SourceValue1.Pitch);
256   Объявляет — const bool bYawIsEqual = (SourceValue0.Yaw == SourceValue1.Yaw);
257   Объявляет — const bool bRollIsEqual = (SourceValue0.Roll == SourceValue1.Roll);
258   Возвращает bPitchIsEqual & bYawIsEqual & bRollIsEqual
```

<a id="sym-1492669"></a>

## UE::Net::FRotatorAsShortNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 263 · function

```
bool UE::Net::FRotatorAsShortNetSerializerBase::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 263–267

```
265 Объявляет — const SourceType& Value = *reinterpret_cast<SourceType*>(Args.Source);
266 Возвращает !Value.ContainsNaN()
```

<a id="sym-1492670"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 271 · function

```
void UE::Net::FRotatorAsByteNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 271–289

```
273 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
275 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
276 Вызывает Writer->WriteBits(Value.XYZIsNotZero, 3U)
277 Если (Value.XYZIsNotZero & XDiffersMask)
279   Вызывает Writer->WriteBits(Value.X, 8U)
281 Если (Value.XYZIsNotZero & YDiffersMask)
283   Вызывает Writer->WriteBits(Value.Y, 8U)
285 Если (Value.XYZIsNotZero & ZDiffersMask)
287   Вызывает Writer->WriteBits(Value.Z, 8U)
```

<a id="sym-1492671"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 292 · function

```
void UE::Net::FRotatorAsByteNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 292–305

```
294 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
296 Объявляет — QuantizedType Value;
297 Объявляет — const uint8 XYZIsNotZero = static_cast<uint8>(Reader->ReadBits(3U));
298 Записывает в Value.XYZIsNotZero значение XYZIsNotZero
299 Записывает в Value.X значение static_cast<uint8>(XYZIsNotZero & XDiffersMask ? Reader->ReadBits(8U) : 0U)
300 Записывает в Value.Y значение static_cast<uint8>(XYZIsNotZero & YDiffersMask ? Reader->ReadBits(8U) : 0U)
301 Записывает в Value.Z значение static_cast<uint8>(XYZIsNotZero & ZDiffersMask ? Reader->ReadBits(8U) : 0U)
303 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
304 Записывает в Target значение Value
```

<a id="sym-1492672"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 308 · function

```
void UE::Net::FRotatorAsByteNetSerializerBase::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 308–332

```
310 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
311 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
313 Объявляет — uint32 XYZDiffers = 0;
314 Обновляет XYZDiffers операцией |= с (Value.X != PrevValue.X) ? uint32(XDiffersMask) : uint32(0)
315 Обновляет XYZDiffers операцией |= с (Value.Y != PrevValue.Y) ? uint32(YDiffersMask) : uint32(0)
316 Обновляет XYZDiffers операцией |= с (Value.Z != PrevValue.Z) ? uint32(ZDiffersMask) : uint32(0)
318 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
319 Вызывает Writer->WriteBits(XYZDiffers, 3U)
320 Если (XYZDiffers & XDiffersMask)
322   Вызывает Writer->WriteBits(Value.X, 8U)
324 Если (XYZDiffers & YDiffersMask)
326   Вызывает Writer->WriteBits(Value.Y, 8U)
328 Если (XYZDiffers & ZDiffersMask)
330   Вызывает Writer->WriteBits(Value.Z, 8U)
```

<a id="sym-1492673"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 335 · function

```
void UE::Net::FRotatorAsByteNetSerializerBase::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 335–365

```
337 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
339 Объявляет — const QuantizedType& PrevValue = *reinterpret_cast<QuantizedType*>(Args.Prev);
340 Объявляет — QuantizedType TempValue = PrevValue;
342 Объявляет — const uint32 XYZDiffers = Reader->ReadBits(3U);
343 Если (XYZDiffers & XDiffersMask)
345   Записывает в TempValue.X значение static_cast<uint8>(Reader->ReadBits(8U))
347 Если (XYZDiffers & YDiffersMask)
349   Записывает в TempValue.Y значение static_cast<uint8>(Reader->ReadBits(8U))
351 Если (XYZDiffers & ZDiffersMask)
353   Записывает в TempValue.Z значение static_cast<uint8>(Reader->ReadBits(8U))
357 Объявляет — uint8 XYZIsNotZero = 0U;
358 Обновляет XYZIsNotZero операцией |= с static_cast<uint8>(TempValue.X != 0 ? XDiffersMask : 0U)
359 Обновляет XYZIsNotZero операцией |= с static_cast<uint8>(TempValue.Y != 0 ? YDiffersMask : 0U)
360 Обновляет XYZIsNotZero операцией |= с static_cast<uint8>(TempValue.Z != 0 ? ZDiffersMask : 0U)
361 Записывает в TempValue.XYZIsNotZero значение XYZIsNotZero
363 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
364 Записывает в Target значение TempValue
```

<a id="sym-1492674"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 368 · function

```
void UE::Net::FRotatorAsByteNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

AST · строки 368–384

```
370 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
371 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
373 Объявляет — QuantizedType TempValue = {};
375 Записывает в TempValue.X значение SourceType::CompressAxisToByte(Source.Pitch)
376 Записывает в TempValue.Y значение SourceType::CompressAxisToByte(Source.Yaw)
377 Записывает в TempValue.Z значение SourceType::CompressAxisToByte(Source.Roll)
379 Обновляет TempValue.XYZIsNotZero операцией |= с (TempValue.X != 0) ? XDiffersMask : uint8(0)
380 Обновляет TempValue.XYZIsNotZero операцией |= с (TempValue.Y != 0) ? YDiffersMask : uint8(0)
381 Обновляет TempValue.XYZIsNotZero операцией |= с (TempValue.Z != 0) ? ZDiffersMask : uint8(0)
383 Записывает в Target значение TempValue
```

<a id="sym-1492675"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 387 · function

```
void UE::Net::FRotatorAsByteNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

AST · строки 387–398

```
389 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
390 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
392 Объявляет — SourceType TempValue;
393 Записывает в TempValue.Pitch значение SourceType::DecompressAxisFromByte(Source.X)
394 Записывает в TempValue.Yaw значение SourceType::DecompressAxisFromByte(Source.Y)
395 Записывает в TempValue.Roll значение SourceType::DecompressAxisFromByte(Source.Z)
397 Записывает в Target значение TempValue
```

<a id="sym-1492676"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 401 · function

```
bool UE::Net::FRotatorAsByteNetSerializerBase::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 401–424

```
403 Если (Args.bStateIsQuantized)
405   Объявляет — const QuantizedType& SourceValue0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
406   Объявляет — const QuantizedType& SourceValue1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
408   Объявляет — const bool bXIsEqual = (SourceValue0.X == SourceValue1.X);
409   Объявляет — const bool bYIsEqual = (SourceValue0.Y == SourceValue1.Y);
410   Объявляет — const bool bZIsEqual = (SourceValue0.Z == SourceValue1.Z);
411   Объявляет — const bool bFlagsAreEqual = (SourceValue0.XYZIsNotZero == SourceValue1.XYZIsNotZero);
412   Возвращает bXIsEqual & bYIsEqual & bZIsEqual & bFlagsAreEqual
414 Иначе
416   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
417   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
419   Объявляет — const bool bPitchIsEqual = (SourceValue0.Pitch == SourceValue1.Pitch);
420   Объявляет — const bool bYawIsEqual = (SourceValue0.Yaw == SourceValue1.Yaw);
421   Объявляет — const bool bRollIsEqual = (SourceValue0.Roll == SourceValue1.Roll);
422   Возвращает bPitchIsEqual & bYawIsEqual & bRollIsEqual
```

<a id="sym-1492677"></a>

## UE::Net::FRotatorAsByteNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 427 · function

```
bool UE::Net::FRotatorAsByteNetSerializerBase::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 427–431

```
429 Объявляет — const SourceType& Value = *reinterpret_cast<SourceType*>(Args.Source);
430 Возвращает !Value.ContainsNaN()
```

<a id="sym-1492678"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 441 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FRotatorNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492679"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 451 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FRotatorAsByteNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492680"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 461 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FRotatorAsShortNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492681"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 471 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FRotator3fNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492682"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/RotatorNetSerializers.cpp, строка 481 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FRotator3dNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492683"></a>

## UE::Net::FSoftObjectNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 51 · prototype

```
void UE::Net::FSoftObjectNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492705)

Комментарий исходника

```
Implementation
```

<a id="sym-1492684"></a>

## UE::Net::FSoftObjectNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 52 · prototype

```
void UE::Net::FSoftObjectNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492706)

<a id="sym-1492685"></a>

## UE::Net::FSoftObjectNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 54 · prototype

```
void UE::Net::FSoftObjectNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492707)

<a id="sym-1492686"></a>

## UE::Net::FSoftObjectNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 55 · prototype

```
void UE::Net::FSoftObjectNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492708)

<a id="sym-1492687"></a>

## UE::Net::FSoftObjectNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 57 · prototype

```
void UE::Net::FSoftObjectNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492709)

<a id="sym-1492688"></a>

## UE::Net::FSoftObjectNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 58 · prototype

```
void UE::Net::FSoftObjectNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492710)

<a id="sym-1492689"></a>

## UE::Net::FSoftObjectNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 60 · prototype

```
bool UE::Net::FSoftObjectNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492711)

<a id="sym-1492690"></a>

## UE::Net::FSoftObjectNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 61 · prototype

```
bool UE::Net::FSoftObjectNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492712)

<a id="sym-1492691"></a>

## UE::Net::FSoftObjectNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 63 · prototype

```
void UE::Net::FSoftObjectNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492713)

<a id="sym-1492692"></a>

## UE::Net::FSoftObjectNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 64 · prototype

```
void UE::Net::FSoftObjectNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492714)

<a id="sym-1492693"></a>

## UE::Net::FSoftObjectNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 65 · prototype

```
void UE::Net::FSoftObjectNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492715)

<a id="sym-1492694"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 73 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FSoftObjectNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492695"></a>

## UE::Net::FSoftObjectPathNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 87 · prototype

```
void UE::Net::FSoftObjectPathNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492716)

Комментарий исходника

```
Implementation
```

<a id="sym-1492696"></a>

## UE::Net::FSoftObjectPathNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 88 · prototype

```
void UE::Net::FSoftObjectPathNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492717)

<a id="sym-1492697"></a>

## UE::Net::FSoftObjectPathNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 90 · prototype

```
bool UE::Net::FSoftObjectPathNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492718)

<a id="sym-1492698"></a>

## UE::Net::FSoftObjectPathNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 91 · prototype

```
bool UE::Net::FSoftObjectPathNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492719)

<a id="sym-1492699"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 93 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FSoftObjectPathNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492700"></a>

## UE::Net::FSoftClassPathNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 107 · prototype

```
void UE::Net::FSoftClassPathNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492720)

Комментарий исходника

```
Implementation
```

<a id="sym-1492701"></a>

## UE::Net::FSoftClassPathNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 108 · prototype

```
void UE::Net::FSoftClassPathNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492721)

<a id="sym-1492702"></a>

## UE::Net::FSoftClassPathNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 110 · prototype

```
bool UE::Net::FSoftClassPathNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492722)

<a id="sym-1492703"></a>

## UE::Net::FSoftClassPathNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 111 · prototype

```
bool UE::Net::FSoftClassPathNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492723)

<a id="sym-1492704"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 113 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FSoftClassPathNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492705"></a>

## UE::Net::FSoftObjectNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 117 · function

```
void UE::Net::FSoftObjectNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 117–155

```
119 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
120 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
122 Объявляет — QuantizedType TempValue = {};
124 Объявляет — const UObject* Object = Source.Get();
126 Объявляет — const bool bIsObject = Object && !Object->IsFullNameStableForNetworking();
127 Если (bIsObject && !Target.bIsObject)
129   Объявляет — FNetFreeDynamicStateArgs FreeArgs;
130   Записывает в FreeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Target.Path)
131   Вызывает Super::FreeDynamicState(Context, FreeArgs)
134 Записывает в TempValue.bIsObject значение bIsObject
135 Если (bIsObject)
137   Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
138   Записывает в QuantizeArgs.NetSerializerConfig значение reinterpret_cast<NetSerializerConfigParam>(ObjectNetSerializerConfig)
139   Записывает в QuantizeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Object)
140   Записывает в QuantizeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&TempValue.ObjectReference)
141   Вызывает ObjectNetSerializer->Quantize(Context, QuantizeArgs)
143 Иначе
145   Объявляет — const FSoftObjectPath& SoftObjectPath = Source.GetUniqueID();
146   Объявляет — const FString& SoftObjectPathString = SoftObjectPath.ToString();
148   Объявляет — FNetQuantizeArgs QuantizeArgs = Args;
149   Записывает в QuantizeArgs.Source значение 0
150   Записывает в QuantizeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&TempValue.Path)
151   Вызывает FStringNetSerializerBase::Quantize(Context, QuantizeArgs, SoftObjectPathString)
154 Записывает в Target значение TempValue
```

<a id="sym-1492706"></a>

## UE::Net::FSoftObjectNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 157 · function

```
void UE::Net::FSoftObjectNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 157–185

```
159 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
160 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
162 Если (Source.bIsObject)
164   Объявляет — UObject* Object = nullptr;
166   Объявляет — FNetDequantizeArgs DequantizeArgs = Args;
167   Записывает в DequantizeArgs.NetSerializerConfig значение ObjectNetSerializerConfig
168   Записывает в DequantizeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Source.ObjectReference)
169   Записывает в DequantizeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&Object)
170   Вызывает ObjectNetSerializer->Dequantize(Context, DequantizeArgs)
173   Записывает в Target значение Object
175 Иначе
177   Объявляет — FString SoftObjectPathString;
178   Вызывает Super::Dequantize(Context, Args, SoftObjectPathString)
180   Вызывает Target.ResetWeakPtr()
181   Вызывает Target.GetUniqueID().SetPath(MoveTemp(SoftObjectPathString))
184 Вызывает Target.GetUniqueID().FixupForPIE()
```

<a id="sym-1492707"></a>

## UE::Net::FSoftObjectNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 187 · function

```
void UE::Net::FSoftObjectNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 187–206

```
189 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
191 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
192 Если (Writer->WriteBool(Source.bIsObject))
194   Объявляет — FNetSerializeArgs SerializeArgs = Args;
195   Записывает в SerializeArgs.NetSerializerConfig значение ObjectNetSerializerConfig
196   Записывает в SerializeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Source.ObjectReference)
197   Вызывает ObjectNetSerializer->Serialize(Context, SerializeArgs)
199 Иначе
201   Объявляет — FNetSerializeArgs SerializeArgs = Args;
202   Записывает в SerializeArgs.NetSerializerConfig значение 0
203   Записывает в SerializeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Source.Path)
204   Вызывает Super::Serialize(Context, SerializeArgs)
```

<a id="sym-1492708"></a>

## UE::Net::FSoftObjectNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 208 · function

```
void UE::Net::FSoftObjectNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 208–242

```
210 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
212 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
213 Объявляет — QuantizedType TempValue = {};
214 Записывает в TempValue.bIsObject значение Reader->ReadBool()
215 Если (TempValue.bIsObject)
217   Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
218   Записывает в DeserializeArgs.NetSerializerConfig значение ObjectNetSerializerConfig
219   Записывает в DeserializeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&TempValue.ObjectReference)
220   Вызывает ObjectNetSerializer->Deserialize(Context, DeserializeArgs)
223   Если (!Target.bIsObject)
225     Объявляет — FNetFreeDynamicStateArgs FreeArgs = {};
226     Записывает в FreeArgs.Source значение reinterpret_cast<NetSerializerValuePointer>(&Target.Path)
227     Вызывает Super::FreeDynamicState(Context, FreeArgs)
230 Иначе
233   Записывает в TempValue.Path значение Target.Path
235   Объявляет — FNetDeserializeArgs DeserializeArgs = Args;
236   Записывает в DeserializeArgs.NetSerializerConfig значение 0
237   Записывает в DeserializeArgs.Target значение reinterpret_cast<NetSerializerValuePointer>(&TempValue.Path)
238   Вызывает Super::Deserialize(Context, DeserializeArgs)
241 Записывает в Target значение TempValue
```

<a id="sym-1492709"></a>

## UE::Net::FSoftObjectNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 244 · function

```
void UE::Net::FSoftObjectNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 244–247

```
246 Вызывает NetSerializeDeltaDefault<FSoftObjectNetSerializer::Serialize, FSoftObjectNetSerializer::IsEqual>(Context, Args)
```

<a id="sym-1492710"></a>

## UE::Net::FSoftObjectNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 249 · function

```
void UE::Net::FSoftObjectNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 249–252

```
251 Вызывает NetDeserializeDeltaDefault<sizeof(QuantizedType), FSoftObjectNetSerializer::Deserialize, FSoftObjectNetSerializer::FreeDynamicState, FSoftObjectNetSerializer::CloneDynamicState>(Context, Args)
```

<a id="sym-1492711"></a>

## UE::Net::FSoftObjectNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 254 · function

```
bool UE::Net::FSoftObjectNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 254–292

```
256 Если (Args.bStateIsQuantized)
258   Объявляет — const QuantizedType& Source0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
259   Объявляет — const QuantizedType& Source1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
261   Если (Source0.bIsObject != Source1.bIsObject)
263     Возвращает false
266   Если (Source0.bIsObject)
268     Объявляет — FNetIsEqualArgs EqualArgs = Args;
269     Записывает в EqualArgs.NetSerializerConfig значение ObjectNetSerializerConfig
270     Записывает в EqualArgs.Source0 значение reinterpret_cast<NetSerializerValuePointer>(&Source0.Path)
271     Записывает в EqualArgs.Source1 значение reinterpret_cast<NetSerializerValuePointer>(&Source1.Path)
272     Возвращает ObjectNetSerializer->IsEqual(Context, EqualArgs)
274   Иначе
276     Объявляет — FNetIsEqualArgs EqualArgs = Args;
277     Записывает в EqualArgs.Source0 значение reinterpret_cast<NetSerializerValuePointer>(&Source0.Path)
278     Записывает в EqualArgs.Source1 значение reinterpret_cast<NetSerializerValuePointer>(&Source1.Path)
279     Возвращает Super::IsQuantizedEqual(Context, Args)
282 Иначе
284   Объявляет — const SourceType& Source0 = *reinterpret_cast<const SourceType*>(Args.Source0);
285   Объявляет — const SourceType& Source1 = *reinterpret_cast<const SourceType*>(Args.Source1);
286   Объявляет — const FString& SoftObjectPathString0 = Source0.GetUniqueID().ToString();
287   Объявляет — const FString& SoftObjectPathString1 = Source1.GetUniqueID().ToString();
290   Возвращает SoftObjectPathString0.Equals(SoftObjectPathString1, ESearchCase::CaseSensitive)
```

<a id="sym-1492712"></a>

## UE::Net::FSoftObjectNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 294 · function

```
bool UE::Net::FSoftObjectNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 294–300

```
296 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
297 Объявляет — const FSoftObjectPath& SoftObjectPath = Source.GetUniqueID();
298 Объявляет — const FString& SoftObjectPathString = SoftObjectPath.ToString();
299 Возвращает FStringNetSerializerBase::Validate(Context, Args, SoftObjectPathString)
```

<a id="sym-1492713"></a>

## UE::Net::FSoftObjectNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 302 · function

```
void UE::Net::FSoftObjectNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 302–316

```
304 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
305 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
307 Записывает в Target значение Source
308 Если (!Source.bIsObject)
310   Объявляет — FNetCloneDynamicStateArgs CloneArgs = Args;
311   Записывает в CloneArgs.NetSerializerConfig значение 0
312   Записывает в CloneArgs.Source значение NetSerializerValuePointer(&Source.Path)
313   Записывает в CloneArgs.Target значение NetSerializerValuePointer(&Target.Path)
314   Вызывает Super::CloneDynamicState(Context, CloneArgs)
```

<a id="sym-1492714"></a>

## UE::Net::FSoftObjectNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 318 · function

```
void UE::Net::FSoftObjectNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 318–329

```
320 Объявляет — QuantizedType& Source = *reinterpret_cast<QuantizedType*>(Args.Source);
322 Если (!Source.bIsObject)
324   Объявляет — FNetFreeDynamicStateArgs FreeArgs = Args;
325   Записывает в FreeArgs.NetSerializerConfig значение 0
326   Записывает в FreeArgs.Source значение NetSerializerValuePointer(&Source.Path)
327   Вызывает Super::FreeDynamicState(Context, FreeArgs)
```

<a id="sym-1492715"></a>

## UE::Net::FSoftObjectNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 331 · function

```
void UE::Net::FSoftObjectNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs & Args)
```

AST · строки 331–343

```
333 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
335 Если (Source.bIsObject)
337   Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
338   Объявляет — FNetReferenceCollector& Collector = *reinterpret_cast<FNetReferenceCollector*>(Args.Collector);
340   Объявляет — const FNetReferenceInfo ReferenceInfo(FNetReferenceInfo::EResolveType::ResolveOnClient);
341   Вызывает Collector.Add(ReferenceInfo, Value.ObjectReference, Args.ChangeMaskInfo)
```

<a id="sym-1492716"></a>

## UE::Net::FSoftObjectPathNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 346 · function

```
void UE::Net::FSoftObjectPathNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 346–351

```
348 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
349 Объявляет — const FString& SoftObjectPathString = Source.ToString();
350 Возвращает FStringNetSerializerBase::Quantize(Context, Args, SoftObjectPathString)
```

<a id="sym-1492717"></a>

## UE::Net::FSoftObjectPathNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 353 · function

```
void UE::Net::FSoftObjectPathNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 353–360

```
355 Объявляет — FString SoftObjectPathString;
356 Вызывает FStringNetSerializerBase::Dequantize(Context, Args, SoftObjectPathString)
358 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
359 Вызывает Target.SetPath(SoftObjectPathString)
```

<a id="sym-1492718"></a>

## UE::Net::FSoftObjectPathNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 362 · function

```
bool UE::Net::FSoftObjectPathNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 362–376

```
364 Если (Args.bStateIsQuantized)
366   Возвращает IsQuantizedEqual(Context, Args)
368 Иначе
370   Объявляет — const SourceType& Source0 = *reinterpret_cast<const SourceType*>(Args.Source0);
371   Объявляет — const SourceType& Source1 = *reinterpret_cast<const SourceType*>(Args.Source1);
372   Объявляет — const FString& SoftObjectPathString0 = Source0.ToString();
373   Объявляет — const FString& SoftObjectPathString1 = Source1.ToString();
374   Возвращает SoftObjectPathString0.Equals(SoftObjectPathString1, ESearchCase::CaseSensitive)
```

<a id="sym-1492719"></a>

## UE::Net::FSoftObjectPathNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 378 · function

```
bool UE::Net::FSoftObjectPathNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 378–383

```
380 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
381 Объявляет — const FString& SoftObjectPathString = Source.ToString();
382 Возвращает FStringNetSerializerBase::Validate(Context, Args, SoftObjectPathString)
```

<a id="sym-1492720"></a>

## UE::Net::FSoftClassPathNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 386 · function

```
void UE::Net::FSoftClassPathNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 386–391

```
388 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
389 Объявляет — const FString& SoftClassPathString = Source.ToString();
390 Возвращает FStringNetSerializerBase::Quantize(Context, Args, SoftClassPathString)
```

<a id="sym-1492721"></a>

## UE::Net::FSoftClassPathNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 393 · function

```
void UE::Net::FSoftClassPathNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 393–400

```
395 Объявляет — FString SoftClassPathString;
396 Вызывает FStringNetSerializerBase::Dequantize(Context, Args, SoftClassPathString)
398 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
399 Вызывает Target.SetPath(SoftClassPathString)
```

<a id="sym-1492722"></a>

## UE::Net::FSoftClassPathNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 402 · function

```
bool UE::Net::FSoftClassPathNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 402–416

```
404 Если (Args.bStateIsQuantized)
406   Возвращает IsQuantizedEqual(Context, Args)
408 Иначе
410   Объявляет — const SourceType& Source0 = *reinterpret_cast<const SourceType*>(Args.Source0);
411   Объявляет — const SourceType& Source1 = *reinterpret_cast<const SourceType*>(Args.Source1);
412   Объявляет — const FString& SoftClassPathString0 = Source0.ToString();
413   Объявляет — const FString& SoftClassPathString1 = Source1.ToString();
414   Возвращает SoftClassPathString0.Equals(SoftClassPathString1, ESearchCase::CaseSensitive)
```

<a id="sym-1492723"></a>

## UE::Net::FSoftClassPathNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/SoftObjectNetSerializers.cpp, строка 418 · function

```
bool UE::Net::FSoftClassPathNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 418–423

```
420 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
421 Объявляет — const FString& SoftClassPathString0 = Source.ToString();
422 Возвращает Private::FStringNetSerializerBase::Validate(Context, Args, SoftClassPathString0)
```

<a id="sym-1492724"></a>

## UE::Net::Private::FStringNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 22 · function

```
void UE::Net::Private::FStringNetSerializerBase::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 22–33

```
24 Объявляет — const QuantizedType& Value = *reinterpret_cast<const QuantizedType*>(Args.Source);
26 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
27 Вызывает Writer->WriteBits(Value.bIsEncoded, 1U)
28 Вызывает WritePackedUint32(Writer, (Value.ElementCount > 0 ? Value.ElementCount - 1 : 0))
29 Если (Value.ElementCount > 0)
31   Вызывает Writer->WriteBitStream(static_cast<uint32*>(Value.ElementStorage), 0U, (Value.ElementCount - 1U) * 8U)
```

<a id="sym-1492725"></a>

## UE::Net::Private::FStringNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 35 · function

```
void UE::Net::Private::FStringNetSerializerBase::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 35–61

```
37 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
39 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
40 Объявляет — const bool bIsEncoded = Reader->ReadBool();
41 Объявляет — const uint32 NewElementCount = ReadPackedUint32(Reader);
42 Если ((NewElementCount > 65535U) | (bIsEncoded & (NewElementCount == 0)))
44   Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
45   Завершает вызов без значения
48 Записывает в Target.bIsEncoded значение bIsEncoded
49 Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, Target, static_cast<uint16>(NewElementCount > 0 ? NewElementCount + 1 : 0))
50 Если (NewElementCount > 0)
52   Вызывает Reader->ReadBitStream(static_cast<uint32*>(Target.ElementStorage), NewElementCount*8U)
54   Записывает в static_cast<uint8*>(Target.ElementStorage)[NewElementCount] значение 0
55   Если (bIsEncoded && !FStringNetSerializerUtils::TStringCodec<TCHAR>::IsValidEncoding(static_cast<uint8*>(Target.ElementStorage), NewElementCount))
57     Вызывает Context.SetError(GNetError_CorruptString)
58     Завершает вызов без значения
```

<a id="sym-1492726"></a>

## UE::Net::Private::FStringNetSerializerBase::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 63 · function

```
void UE::Net::Private::FStringNetSerializerBase::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 63–68

```
65 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
66 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
67 Вызывает FStringNetSerializerUtils::CloneDynamicState<QuantizedType, ANSICHAR>(Context, Target, Source)
```

<a id="sym-1492727"></a>

## UE::Net::Private::FStringNetSerializerBase::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 70 · function

```
void UE::Net::Private::FStringNetSerializerBase::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 70–74

```
72 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
73 Вызывает FStringNetSerializerUtils::FreeDynamicState<QuantizedType, ANSICHAR>(Context, Value)
```

<a id="sym-1492728"></a>

## UE::Net::Private::FStringNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 76 · function

```
void UE::Net::Private::FStringNetSerializerBase::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args,const FString & Source)
```

AST · строки 76–119

```
78 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
80 Объявляет — const bool bIsEncoded = !FCString::IsPureAnsi(*Source, Source.Len());
81 Если (bIsEncoded)
83   Объявляет — const uint32 StringLength = Source.Len() + 1U;
84   Объявляет — constexpr uint32 MaxStringLength = 65535U/3U;
85   Если (StringLength > MaxStringLength)
87     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
88     Завершает вызов без значения
90   Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, Target, static_cast<uint16>(3U*StringLength))
91   Записывает в Target.bIsEncoded значение true
93   Объявляет — uint32 OutDestLen = 0;
94   Объявляет — uint8* EncodingBuffer = static_cast<uint8*>(Target.ElementStorage);
95   Объявляет — const bool bEncodingSuccess = FStringNetSerializerUtils::TStringCodec<FString::ElementType>::Encode(EncodingBuffer, 3U*StringLength, GetData(Source), StringLength, OutDestLen);
96   Записывает в Target.ElementCount значение static_cast<uint16>(OutDestLen)
98 Иначе
100   Объявляет — const uint32 StringLength = Source.Len();
101   Если (StringLength + 1U > 65535U)
103     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
104     Завершает вызов без значения
106   Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, Target, static_cast<uint16>(StringLength > 0 ? StringLength + 1 : 0))
107   Записывает в Target.bIsEncoded значение false
109   Если (StringLength > 0)
111     Объявляет — const TCHAR* SourceString = GetData(Source);
112     Объявляет — uint8* TargetString = static_cast<uint8*>(Target.ElementStorage);
113     Цикл — for (uint32 It = 0, EndIt = StringLength + 1; It != EndIt; ++It)
115       Записывает в TargetString[It] значение SourceString[It] & 0xFF
```

<a id="sym-1492729"></a>

## UE::Net::Private::FStringNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 121 · function

```
void UE::Net::Private::FStringNetSerializerBase::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args,FString & Target)
```

AST · строки 121–149

```
123 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
124 Если (Source.bIsEncoded)
126   Объявляет — const uint32 SourceLen = Source.ElementCount;
127   Объявляет — TArray<TCHAR, TInlineAllocator<4096U/sizeof(TCHAR)>> TempString;
128   Вызывает TempString.AddUninitialized(FStringNetSerializerUtils::TStringCodec<WIDECHAR>::GetSafeDecodedBufferLength(SourceLen))
130   Объявляет — uint32 OutLength = 0;
131   Если (!FStringNetSerializerUtils::TStringCodec<WIDECHAR>::Decode(TempString.GetData(), TempString.Num(), static_cast<uint8*>(Source.ElementStorage), SourceLen, OutLength))
133     Вызывает Target.Empty()
134     Вызывает Context.SetError(GNetError_CorruptString)
135     Завершает вызов без значения
138   Если (OutLength == 0 || TempString.GetData()[OutLength - 1] != 0)
140     Обновляет OutLength операцией += с 1U
143   Записывает в Target значение FString::ConstructFromPtrSize(TempString.GetData(), int32(OutLength - 1U))
145 Иначе
147   Записывает в Target значение FString::ConstructFromPtrSize(static_cast<ANSICHAR*>(Source.ElementStorage), (Source.ElementCount > 0U ? Source.ElementCount - 1U : 0U))
```

<a id="sym-1492730"></a>

## UE::Net::Private::FStringNetSerializerBase::IsQuantizedEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 151 · function

```
bool UE::Net::Private::FStringNetSerializerBase::IsQuantizedEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

AST · строки 151–162

```
153 Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
154 Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
155 Если ((Value0.bIsEncoded != Value1.bIsEncoded) | (Value0.ElementCount != Value1.ElementCount))
157   Возвращает false
160 Объявляет — const bool bIsEqual = FMemory::Memcmp(Value0.ElementStorage, Value1.ElementStorage, Value0.ElementCount) == 0;
161 Возвращает bIsEqual
```

<a id="sym-1492731"></a>

## UE::Net::Private::FStringNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.cpp, строка 164 · function

```
bool UE::Net::Private::FStringNetSerializerBase::Validate(FNetSerializationContext &,const FNetValidateArgs &,const FString & Source)
```

AST · строки 164–173

```
167 Если (FStringNetSerializerUtils::TStringCodec<TCHAR>::GetSafeEncodedBufferLength(Source.Len() + 1U) > 65535U)
169   Возвращает false
172 Возвращает true
```

<a id="sym-1492732"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::Encode

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 32 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::Encode(EncodeType * Dest,uint32 DestLen,const WideCharType * Source,uint32 SourceLen,uint32 & OutDestLen)
```

Возвращает результат EncodeImpl с аргументами Dest, DestLen, Source, SourceLen, OutDestLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает EncodeImpl(Dest, DestLen, Source, SourceLen, OutDestLen)
```

<a id="sym-1492733"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::Decode

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 38 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::Decode(WideCharType * Dest,uint32 DestLen,const EncodeType * Source,uint32 SourceLen,uint32 & OutDestLen)
```

Возвращает результат DecodeImpl с аргументами Dest, DestLen, Source, SourceLen, OutDestLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает DecodeImpl(Dest, DestLen, Source, SourceLen, OutDestLen)
```

<a id="sym-1492734"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetSafeEncodedBufferLength

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 43 · function

```
uint32 UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetSafeEncodedBufferLength(uint32 DecodedLen)
```

AST · строки 43–46

```
45 Возвращает 3*DecodedLen
```

<a id="sym-1492735"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetSafeDecodedBufferLength

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 49 · function

```
uint32 UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetSafeDecodedBufferLength(uint32 EncodedLen)
```

AST · строки 49–61

```
51 Если (sizeof(WideCharType) == 2)
55   Возвращает (EncodedLen * 4U) / 3U
57 Иначе
59   Возвращает EncodedLen
```

<a id="sym-1492736"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsValidEncoding

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 64 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsValidEncoding(const EncodeType * Encoding,uint32 EncodeLen)
```

AST · строки 64–84

```
66 Объявляет — uint32 Continue = 0;
67 Цикл — for (uint32 EncodeIt = 0, EncodeEndIt = EncodeLen; EncodeIt != EncodeEndIt; ++EncodeIt)
69   Объявляет — uint32 EncodedCount = 0;
70   Тело цикла — do
72     Если ((++EncodedCount > 3U) | (EncodeIt == EncodeEndIt))
74       Возвращает false
77     Объявляет — EncodeType Code = Encoding[EncodeIt];
78     Записывает в Continue значение (Code & 0x80) ? 1U : 0U
79     Обновляет EncodeIt операцией += с Continue
70   Условие продолжения — (Continue)
83 Возвращает true
```

<a id="sym-1492737"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsInvalidCodepoint

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 88 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsInvalidCodepoint(uint32 Codepoint)
```

AST · строки 88–92

```
91 Возвращает (Codepoint > 0x10FFFFU) | ((Codepoint - 0xFFFEU) <= 1U)
```

<a id="sym-1492738"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsSurrogate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 94 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsSurrogate(uint32 Codepoint)
```

AST · строки 94–97

```
96 Возвращает (Codepoint >= 0xD800U) & (Codepoint <= 0xDFFFU)
```

<a id="sym-1492739"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsHighSurrogate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 99 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsHighSurrogate(WideCharType Char)
```

AST · строки 99–102

```
101 Возвращает (Char >= WideCharType(0xD800U)) & (Char <= WideCharType(0xDBFFU))
```

<a id="sym-1492740"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsLowSurrogate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 104 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsLowSurrogate(WideCharType Char)
```

AST · строки 104–107

```
106 Возвращает (Char >= WideCharType(0xDC00U)) & (Char <= WideCharType(0xDFFFU))
```

<a id="sym-1492741"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetCodepointFromSurrogates

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 109 · function

```
uint32 UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetCodepointFromSurrogates(WideCharType HighSurrogate,WideCharType LowSurrogate)
```

AST · строки 109–112

```
111 Возвращает (uint32(uint16(HighSurrogate) - 0xD800U) << 10U) + (uint32(uint16(LowSurrogate) - 0xDC00U) + 0x10000U)
```

<a id="sym-1492742"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsInNeedOfSurrogates

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 114 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::IsInNeedOfSurrogates(uint32 Codepoint)
```

AST · строки 114–117

```
116 Возвращает (Codepoint >= 0x10000U) & (Codepoint <= 0x10FFFFU)
```

<a id="sym-1492743"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetHighSurrogate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 119 · function

```
WideCharType UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetHighSurrogate(uint32 Codepoint)
```

AST · строки 119–122

```
121 Возвращает static_cast<WideCharType>(((Codepoint & 0xFFFFU) >> 10U) + 0xD800U)
```

<a id="sym-1492744"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetLowSurrogate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 124 · function

```
WideCharType UE::Net::Private::FStringNetSerializerUtils::TStringCodec::GetLowSurrogate(uint32 Codepoint)
```

AST · строки 124–127

```
126 Возвращает static_cast<WideCharType>((Codepoint & 0x3FFU) + 0xDC00U)
```

<a id="sym-1492745"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::EncodeImpl

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 134 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::EncodeImpl(EncodeType * Dest,uint32 DestLen,const WideCharType * Source,uint32 SourceLen,uint32 & OutDestLen)
```

AST · строки 134–173

```
136 Объявляет — constexpr WideCharType LastCodePoint = 0x10FFFF;
137 Объявляет — constexpr WideCharType ReplacementCharacter = 0xFFFD;
140 Если (DestLen < 3U*SourceLen)
142   Возвращает false
145 Объявляет — uint32 DestIt = 0;
146 Объявляет — uint32 SourceIt = 0;
147 Цикл — for (const uint32 SourceEndIt = SourceLen; SourceIt < SourceEndIt; ++SourceIt)
149   Объявляет — WideCharType Char = Source[SourceIt];
150   Записывает в Char значение (Char > LastCodePoint ? ReplacementCharacter : Char)
152   Если (Char < WideCharType(0x80))
154     Записывает в Dest[DestIt++] значение static_cast<EncodeType>(Char)
156   Иначе
156     Если (Char < WideCharType(0x400))
158       Записывает в Dest[DestIt + 0] значение EncodeType(0x80) | static_cast<EncodeType>(Char >> 7U)
159       Записывает в Dest[DestIt + 1] значение (Char & 0x7F)
160       Обновляет DestIt операцией += с 2
162     Иначе
164       Записывает в Dest[DestIt + 0] значение EncodeType(0x80) | static_cast<EncodeType>(Char >> 14U)
165       Записывает в Dest[DestIt + 1] значение EncodeType(0x80) | static_cast<EncodeType>((Char >> 7U) & 0x7F)
166       Записывает в Dest[DestIt + 2] значение (Char & 0x7F)
167       Обновляет DestIt операцией += с 3
171 Записывает в OutDestLen значение DestIt
172 Возвращает SourceIt == SourceLen
```

<a id="sym-1492746"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::EncodeImpl

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 180 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::EncodeImpl(EncodeType * Dest,uint32 DestLen,const WideCharType * Source,uint32 SourceLen,uint32 & OutDestLen)
```

AST · строки 180–228

```
183 Если (DestLen < 3U*SourceLen)
185   Возвращает false
188 Объявляет — uint32 DestIt = 0;
189 Объявляет — uint32 SourceIt = 0;
190 Цикл — for (const uint32 SourceEndIt = SourceLen; SourceIt < SourceEndIt; ++SourceIt)
192   Объявляет — const WideCharType Char = Source[SourceIt];
193   Объявляет — const WideCharType NextChar = Source[FMath::Min(SourceIt + 1U, SourceEndIt - 1U)];
198   Если (IsHighSurrogate(Char) && IsLowSurrogate(NextChar))
200     Объявляет — const uint32 Codepoint = GetCodepointFromSurrogates(Char, NextChar);
201     Записывает в Dest[DestIt + 0] значение EncodeType(0x80) | static_cast<EncodeType>(Codepoint >> 14U)
202     Записывает в Dest[DestIt + 1] значение EncodeType(0x80) | static_cast<EncodeType>((Codepoint >> 7U) & 0x7F)
203     Записывает в Dest[DestIt + 2] значение (Codepoint & 0x7F)
204     Обновляет DestIt операцией += с 3
205     Операция — ++SourceIt
207   Иначе
207     Если (Char < WideCharType(0x80))
209       Записывает в Dest[DestIt++] значение static_cast<EncodeType>(Char)
211     Иначе
211       Если (Char < WideCharType(0x400))
213         Записывает в Dest[DestIt + 0] значение EncodeType(0x80) | static_cast<EncodeType>(Char >> 7U)
214         Записывает в Dest[DestIt + 1] значение (Char & 0x7F)
215         Обновляет DestIt операцией += с 2
217       Иначе
219         Записывает в Dest[DestIt + 0] значение EncodeType(0x80) | static_cast<EncodeType>(Char >> 14U)
220         Записывает в Dest[DestIt + 1] значение EncodeType(0x80) | static_cast<EncodeType>((Char >> 7U) & 0x7F)
221         Записывает в Dest[DestIt + 2] значение (Char & 0x7F)
222         Обновляет DestIt операцией += с 3
226 Записывает в OutDestLen значение DestIt
227 Возвращает SourceIt == SourceLen
```

<a id="sym-1492747"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::DecodeImpl

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 232 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::DecodeImpl(WideCharType * Dest,uint32 DestLen,const EncodeType * Source,uint32 SourceLen,uint32 & OutDestLen)
```

AST · строки 232–308

```
234 Если (SourceLen == 0)
236   Записывает в OutDestLen значение 0
237   Возвращает true
240 Если (DestLen < GetSafeDecodedBufferLength(SourceLen))
242   Возвращает false
245 Объявляет — constexpr WideCharType ReplacementCharacter = 0xFFFD;
247 Объявляет — uint32 SurrogateCount = 0;
248 Объявляет — uint32 DestIt = 0;
249 Объявляет — bool bIsErrorDetected = false;
250 Цикл — for (uint32 SourceIt = 0, SourceEndIt = SourceLen, DestEndIt = DestLen; (SourceIt < SourceEndIt) & (DestIt < DestEndIt) & (!bIsErrorDetected); ++SourceIt)
252   Объявляет — EncodeType Byte;
253   Объявляет — uint32 Codepoint;
254   Объявляет — uint8 Mask;
257   Записывает в Byte значение Source[SourceIt]
258   Записывает в Codepoint значение Byte & 0x7FU
261   Записывает в Mask значение int8(Byte) >> 7U
262   Обновляет SourceIt операцией += с 1U & Mask
263   Если (SourceIt >= SourceEndIt)
265     Записывает в bIsErrorDetected значение true
266     Выходит из ближайшего цикла или switch — break;
269   Записывает в Byte значение Source[SourceIt]
270   Записывает в Codepoint значение (Codepoint << (7U & Mask)) | (Byte & 0x7FU)
273   Записывает в Mask значение int8(Byte) >> 7U
274   Обновляет SourceIt операцией += с 1U & Mask
275   Если (SourceIt >= SourceEndIt)
277     Записывает в bIsErrorDetected значение true
278     Выходит из ближайшего цикла или switch — break;
280   Записывает в Byte значение Source[SourceIt]
281   Записывает в Codepoint значение (Codepoint << (7U & Mask)) | (Byte & 0x7FU)
283   Объявляет — const bool bIsInvalidCodepoint = IsInvalidCodepoint(Codepoint);
284   Записывает в bIsErrorDetected значение bIsErrorDetected | bIsInvalidCodepoint
285   Обновляет SurrogateCount операцией += с IsSurrogate(Codepoint)
287   Записывает в Dest[DestIt++] значение bIsInvalidCodepoint ? ReplacementCharacter : static_cast<WideCharType>(Codepoint)
291 Если (Dest[DestIt - 1] != 0)
293   Записывает в bIsErrorDetected значение true
295   Объявляет — uint32 LastIndex = FMath::Min(DestIt, DestLen - 1U);
296   Записывает в Dest[LastIndex] значение 0
297   Записывает в DestIt значение LastIndex + 1U
300 Объявляет — uint32 CurrentLength = DestIt;
301 Если (SurrogateCount > 0)
303   Записывает в bIsErrorDetected значение bIsErrorDetected || !CombineSurrogatesInPlace(SurrogateCount, Dest, DestLen, CurrentLength)
306 Записывает в OutDestLen значение CurrentLength
307 Возвращает !bIsErrorDetected
```

<a id="sym-1492748"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::DecodeImpl

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 312 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::DecodeImpl(WideCharType * Dest,uint32 DestLen,const EncodeType * Source,uint32 SourceLen,uint32 & OutDestLen)
```

AST · строки 312–390

```
314 Если (SourceLen == 0)
316   Записывает в OutDestLen значение 0
317   Возвращает true
320 Если (DestLen < GetSafeDecodedBufferLength(SourceLen))
322   Возвращает false
325 Объявляет — constexpr WideCharType ReplacementCharacter = 0xFFFD;
327 Объявляет — uint32 NeedSurrogatesCount = 0;
328 Объявляет — uint32 DestIt = 0;
329 Объявляет — bool bIsErrorDetected = false;
330 Цикл — for (uint32 SourceIt = 0, SourceEndIt = SourceLen, DestEndIt = DestLen; (SourceIt < SourceEndIt) & (DestIt < DestEndIt) & (!bIsErrorDetected); ++SourceIt)
332   Объявляет — EncodeType Byte;
333   Объявляет — uint32 Codepoint;
334   Объявляет — uint8 Mask;
337   Записывает в Byte значение Source[SourceIt]
338   Записывает в Codepoint значение Byte & 0x7FU
341   Записывает в Mask значение int8(Byte) >> 7U
342   Обновляет SourceIt операцией += с 1U & Mask
343   Если (SourceIt >= SourceEndIt)
345     Записывает в bIsErrorDetected значение true
346     Выходит из ближайшего цикла или switch — break;
348   Записывает в Byte значение Source[SourceIt]
349   Записывает в Codepoint значение (Codepoint << (7U & Mask)) | (Byte & 0x7FU)
352   Записывает в Mask значение int8(Byte) >> 7U
353   Обновляет SourceIt операцией += с 1U & Mask
354   Если (SourceIt >= SourceEndIt)
356     Записывает в bIsErrorDetected значение true
357     Выходит из ближайшего цикла или switch — break;
359   Записывает в Byte значение Source[SourceIt]
360   Записывает в Codepoint значение (Codepoint << (7U & Mask)) | (Byte & 0x7FU)
362   Объявляет — const bool bIsInvalidCodePoint = IsInvalidCodepoint(Codepoint);
363   Объявляет — const bool bIsInNeedOfSurrogates = IsInNeedOfSurrogates(Codepoint);
364   Записывает в bIsErrorDetected значение bIsErrorDetected | bIsInvalidCodePoint
367   Записывает в Codepoint значение bIsInvalidCodePoint ? ReplacementCharacter : Codepoint
370   Если (bIsInNeedOfSurrogates)
373     Если (DestIt + 1U >= DestLen)
375       Записывает в bIsErrorDetected значение true
376       Выходит из ближайшего цикла или switch — break;
378     Записывает в Dest[DestIt + 0] значение GetHighSurrogate(Codepoint)
379     Записывает в Dest[DestIt + 1] значение GetLowSurrogate(Codepoint)
380     Обновляет DestIt операцией += с 2U
382   Иначе
384     Записывает в Dest[DestIt++] значение bIsInvalidCodePoint ? ReplacementCharacter : static_cast<WideCharType>(Codepoint)
388 Записывает в OutDestLen значение DestIt
389 Возвращает !bIsErrorDetected
```

<a id="sym-1492749"></a>

## UE::Net::Private::FStringNetSerializerUtils::TStringCodec::CombineSurrogatesInPlace

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 393 · function

```
bool UE::Net::Private::FStringNetSerializerUtils::TStringCodec::CombineSurrogatesInPlace(uint32 SurrogateCount,WideCharType * Buffer,uint32 BufferCapacity,uint32 & InOutBufferLen)
```

AST · строки 393–403

```
395 Объявляет — const int32 InBufferLen = static_cast<int32>(InOutBufferLen);
396 Объявляет — const int32 NewLength = StringConv::InlineCombineSurrogates_Buffer<WideCharType>(Buffer, InBufferLen);
398 Объявляет — const int32 ExpectedNewLength = InBufferLen - static_cast<int32>(SurrogateCount/2U);
399 Объявляет — const bool bSuccess = (NewLength == ExpectedNewLength) & ((SurrogateCount & 1) == 0);
401 Записывает в InOutBufferLen значение static_cast<uint32>(NewLength)
402 Возвращает bSuccess
```

<a id="sym-1492750"></a>

## UE::Net::Private::FStringNetSerializerUtils::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 408 · function

```
void UE::Net::Private::FStringNetSerializerUtils::CloneDynamicState(FNetSerializationContext & Context,QuantizedType & Target,const QuantizedType & Source)
```

AST · строки 408–425

```
411 Записывает в Target значение Source
413 Объявляет — constexpr SIZE_T ElementSize = sizeof(ElementType);
414 Объявляет — constexpr SIZE_T ElementAlignment = Align(alignof(ElementType), 4U);
416 Объявляет — void* ElementStorage = nullptr;
417 Если (Source.ElementCount > 0)
419   Записывает в ElementStorage значение Context.GetInternalContext()->Alloc(Align(ElementSize*Source.ElementCount, 4U), ElementAlignment)
420   Вызывает FMemory::Memcpy(ElementStorage, Source.ElementStorage, ElementSize*Source.ElementCount)
422 Записывает в Target.ElementCapacityCount значение Source.ElementCount
423 Записывает в Target.ElementCount значение Source.ElementCount
424 Записывает в Target.ElementStorage значение ElementStorage
```

<a id="sym-1492751"></a>

## UE::Net::Private::FStringNetSerializerUtils::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 428 · function

```
void UE::Net::Private::FStringNetSerializerUtils::FreeDynamicState(FNetSerializationContext & Context,QuantizedType & Array)
```

AST · строки 428–434

```
430 Вызывает Context.GetInternalContext()->Free(Array.ElementStorage)
433 Записывает в Array значение QuantizedType()
```

<a id="sym-1492752"></a>

## UE::Net::Private::FStringNetSerializerUtils::GrowDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 437 · function

```
void UE::Net::Private::FStringNetSerializerUtils::GrowDynamicState(FNetSerializationContext & Context,QuantizedType & Array,uint16 NewElementCount)
```

AST · строки 437–454

```
439 Вызывает checkSlow(NewElementCount > Array.ElementCapacityCount)
441 Объявляет — constexpr SIZE_T ElementSize = sizeof(ElementType);
442 Объявляет — constexpr SIZE_T ElementAlignment = Align(alignof(ElementType), 4U);
445 Вызывает Context.GetInternalContext()->Free(Array.ElementStorage)
447 Объявляет — void* NewElementStorage = Context.GetInternalContext()->Alloc(Align(ElementSize*NewElementCount, 4U), ElementAlignment);
451 Записывает в Array.ElementCapacityCount значение NewElementCount
452 Записывает в Array.ElementCount значение NewElementCount
453 Записывает в Array.ElementStorage значение NewElementStorage
```

<a id="sym-1492753"></a>

## UE::Net::Private::FStringNetSerializerUtils::AdjustArraySize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 457 · function

```
void UE::Net::Private::FStringNetSerializerUtils::AdjustArraySize(FNetSerializationContext & Context,QuantizedType & Array,uint16 NewElementCount)
```

AST · строки 457–473

```
459 Если (NewElementCount == 0)
462   Вызывает FreeDynamicState<QuantizedType, ElementType>(Context, Array)
464 Иначе
464   Если (NewElementCount > Array.ElementCapacityCount)
466     Вызывает GrowDynamicState<QuantizedType, ElementType>(Context, Array, NewElementCount)
469   Иначе
471     Записывает в Array.ElementCount значение NewElementCount
```

<a id="sym-1492754"></a>

## UE::Net::Private::FStringNetSerializerBase::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 517 · prototype

```
void UE::Net::Private::FStringNetSerializerBase::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492724)

<a id="sym-1492755"></a>

## UE::Net::Private::FStringNetSerializerBase::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 518 · prototype

```
void UE::Net::Private::FStringNetSerializerBase::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492725)

<a id="sym-1492756"></a>

## UE::Net::Private::FStringNetSerializerBase::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 520 · prototype

```
void UE::Net::Private::FStringNetSerializerBase::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492726)

<a id="sym-1492757"></a>

## UE::Net::Private::FStringNetSerializerBase::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 521 · prototype

```
void UE::Net::Private::FStringNetSerializerBase::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492727)

<a id="sym-1492758"></a>

## UE::Net::Private::FStringNetSerializerBase::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 524 · prototype

```
void UE::Net::Private::FStringNetSerializerBase::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &,const FString & Source)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492728)

<a id="sym-1492759"></a>

## UE::Net::Private::FStringNetSerializerBase::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 525 · prototype

```
void UE::Net::Private::FStringNetSerializerBase::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &,FString & Target)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492729)

<a id="sym-1492760"></a>

## UE::Net::Private::FStringNetSerializerBase::IsQuantizedEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 527 · prototype

```
bool UE::Net::Private::FStringNetSerializerBase::IsQuantizedEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492730)

<a id="sym-1492761"></a>

## UE::Net::Private::FStringNetSerializerBase::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializerUtils.h, строка 528 · prototype

```
bool UE::Net::Private::FStringNetSerializerBase::Validate(FNetSerializationContext &,const FNetValidateArgs &,const FString & Source)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492731)

<a id="sym-1492762"></a>

## UE::Net::FNameNetSerializer::GetNameNetSerializerSafeQuantizedSize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 56 · prototype

```
static_assert (>=sizeof (FQuantizedType)) UE::Net::FNameNetSerializer::GetNameNetSerializerSafeQuantizedSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1492763"></a>

## UE::Net::FNameNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 65 · prototype

```
void UE::Net::FNameNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492777)

<a id="sym-1492764"></a>

## UE::Net::FNameNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 66 · prototype

```
void UE::Net::FNameNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492778)

<a id="sym-1492765"></a>

## UE::Net::FNameNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 68 · prototype

```
void UE::Net::FNameNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492779)

<a id="sym-1492766"></a>

## UE::Net::FNameNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 69 · prototype

```
void UE::Net::FNameNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492780)

<a id="sym-1492767"></a>

## UE::Net::FNameNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 71 · prototype

```
bool UE::Net::FNameNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492781)

<a id="sym-1492768"></a>

## UE::Net::FNameNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 72 · prototype

```
bool UE::Net::FNameNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492782)

<a id="sym-1492769"></a>

## UE::Net::FNameNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 74 · prototype

```
void UE::Net::FNameNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492783)

<a id="sym-1492770"></a>

## UE::Net::FNameNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 75 · prototype

```
void UE::Net::FNameNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492784)

<a id="sym-1492771"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 80 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FNameNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492772"></a>

## UE::Net::FStringNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 95 · prototype

```
void UE::Net::FStringNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492785)

<a id="sym-1492773"></a>

## UE::Net::FStringNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 96 · prototype

```
void UE::Net::FStringNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492786)

<a id="sym-1492774"></a>

## UE::Net::FStringNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 98 · prototype

```
bool UE::Net::FStringNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492787)

<a id="sym-1492775"></a>

## UE::Net::FStringNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 99 · prototype

```
bool UE::Net::FStringNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492788)

<a id="sym-1492776"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 101 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FStringNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492777"></a>

## UE::Net::FNameNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 105 · function

```
void UE::Net::FNameNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 105–131

```
107 Если (Context.IsInitializingDefaultState())
109   Завершает вызов без значения
112 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
114 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
115 Если (Writer->WriteBool(Value.bIsString))
118   Вызывает Writer->WriteBits(Value.bEncodeNumberFromIntMax, 1U)
119   Объявляет — const int32 Number = Value.bEncodeNumberFromIntMax ? (MAX_int32 - Value.ENameOrNumber) : Value.ENameOrNumber;
120   Вызывает WritePackedInt32(Writer, Number)
123   Вызывает Writer->WriteBits(Value.bIsEncoded, 1U)
124   Вызывает WritePackedUint32(Writer, Value.ElementCount - 1U)
125   Вызывает Writer->WriteBitStream(static_cast<uint32*>(Value.ElementStorage), 0U, (Value.ElementCount - 1U)*8U)
127 Иначе
129   Вызывает Writer->WriteBits(static_cast<uint32>(Value.ENameOrNumber), BitCountNeededForEName)
```

<a id="sym-1492778"></a>

## UE::Net::FNameNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 133 · function

```
void UE::Net::FNameNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 133–191

```
135 Объявляет — using namespace Private;
138 Если (Context.IsInitializingDefaultState())
140   Завершает вызов без значения
143 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
144 Объявляет — const uint32 CurrentElementCount = Target.ElementCount;
146 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
147 Если (const bool bIsString = Reader->ReadBool())
149   Объявляет — const bool bEncodeNumberFromIntMax = Reader->ReadBool();
150   Объявляет — int32 Number = ReadPackedInt32(Reader);
151   Записывает в Number значение bEncodeNumberFromIntMax ? (MAX_int32 - Number) : Number
153   Объявляет — const bool bIsEncoded = Reader->ReadBool();
154   Объявляет — const uint32 NewElementCount = ReadPackedUint32(Reader) + 1U;
155   Если (NewElementCount == 0 || NewElementCount > (NAME_SIZE + 1)*3U)
157     Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
158     Завершает вызов без значения
161   Записывает в Target.bIsString значение 1
162   Записывает в Target.bEncodeNumberFromIntMax значение bEncodeNumberFromIntMax
163   Записывает в Target.bIsEncoded значение bIsEncoded
164   Записывает в Target.ENameOrNumber значение Number
165   Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, Target, static_cast<uint16>(NewElementCount))
166   Вызывает Reader->ReadBitStream(static_cast<uint32*>(Target.ElementStorage), (NewElementCount - 1U)*8U)
167   Записывает в static_cast<uint8*>(Target.ElementStorage)[NewElementCount - 1] значение 0
168   Если (bIsEncoded && !FStringNetSerializerUtils::TStringCodec<WIDECHAR>::IsValidEncoding(static_cast<uint8*>(Target.ElementStorage), NewElementCount - 1U))
170     Вызывает Context.SetError(GNetError_CorruptString)
171     Завершает вызов без значения
174 Иначе
176   Объявляет — const uint32 ENameNumber = Reader->ReadBits(BitCountNeededForEName);
177   Если (!ShouldReplicateAsInteger(EName(ENameNumber), FName(EName(ENameNumber))))
179     Вызывает Context.SetError(GNetError_BitStreamError)
180     Завершает вызов без значения
183   Объявляет — constexpr uint32 NewElementCount = 0U;
184   Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, Target, NewElementCount)
186   Записывает в Target.bIsString значение 0U
187   Записывает в Target.bEncodeNumberFromIntMax значение 0
188   Записывает в Target.bIsEncoded значение 0
189   Записывает в Target.ENameOrNumber значение ENameNumber
```

<a id="sym-1492779"></a>

## UE::Net::FNameNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 193 · function

```
void UE::Net::FNameNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 193–271

```
195 Объявляет — using namespace Private;
197 Объявляет — const SourceType SourceName = *reinterpret_cast<const SourceType*>(Args.Source);
198 Объявляет — QuantizedType& TargetName = *reinterpret_cast<QuantizedType*>(Args.Target);
200 Объявляет — const EName* AsEName = (SourceName.GetNumber() == NAME_NO_NUMBER_INTERNAL ? SourceName.ToEName() : nullptr);
201 Объявляет — const bool bIsString = (AsEName == nullptr || !ShouldReplicateAsInteger(*AsEName, SourceName));
202 Если (bIsString)
204   Объявляет — const FNameEntry* DisplayNameEntry = SourceName.GetDisplayNameEntry();
205   Записывает в TargetName.bIsString значение 1
206   Записывает в TargetName.bIsEncoded значение DisplayNameEntry->IsWide()
207   Записывает в TargetName.ENameOrNumber значение SourceName.GetNumber()
208   Записывает в TargetName.bEncodeNumberFromIntMax значение GetBitsNeeded(MAX_int32 - TargetName.ENameOrNumber) < GetBitsNeeded(TargetName.ENameOrNumber)
210   Если (TargetName.bIsEncoded)
212     Объявляет — WIDECHAR TempWideBuffer[NAME_SIZE];
213     Вызывает SourceName.GetPlainWIDEString(TempWideBuffer)
216     Объявляет — const uint32 NameLength = DisplayNameEntry->GetNameLength() + 1U;
217     Объявляет — constexpr uint32 MaxArrayCount = 65536U/3U;
218     Если (NameLength > MaxArrayCount)
220       Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
221       Завершает вызов без значения
223     Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, TargetName, static_cast<uint16>(3U*NameLength))
225     Объявляет — uint32 OutDestLen = 0;
226     Объявляет — uint8* EncodingBuffer = static_cast<uint8*>(TargetName.ElementStorage);
227     Объявляет — const bool bEncodingSuccess = FStringNetSerializerUtils::TStringCodec<WIDECHAR>::Encode(EncodingBuffer, 3U*NameLength, TempWideBuffer, NameLength, OutDestLen);
228     Если (bEncodingSuccess)
230       Записывает в TargetName.ElementCount значение static_cast<uint16>(OutDestLen)
232     Иначе
234       Вызывает ensureMsgf(bEncodingSuccess, TEXT("Failed to encode string '%s'"), TempWideBuffer)
235       Записывает в TargetName.ElementCount значение 1
236       Записывает в EncodingBuffer[0] значение 0
239   Иначе
242     Объявляет — const uint32 NewElementCount = DisplayNameEntry->GetNameLength() + 1U;
243     Объявляет — constexpr uint32 MaxArrayCount = 65536U;
244     Если (NewElementCount > MaxArrayCount)
246       Вызывает Context.SetError(GNetError_ArraySizeTooLarge)
247       Завершает вызов без значения
249     Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, TargetName, static_cast<uint16>(NewElementCount))
252     Объявляет — ANSICHAR TempAnsiBuffer[NAME_SIZE];
253     Вызывает SourceName.GetPlainANSIString(TempAnsiBuffer)
255     Вызывает FMemory::Memcpy(TargetName.ElementStorage, TempAnsiBuffer, NewElementCount*sizeof(ANSICHAR))
258 Иначе
260   Объявляет — constexpr uint16 NewElementCount = 0U;
261   Вызывает FStringNetSerializerUtils::AdjustArraySize<QuantizedType, uint8>(Context, TargetName, NewElementCount)
263   Записывает в TargetName.bIsString значение 0
265   Записывает в TargetName.bIsEncoded значение 0
267   Записывает в TargetName.bEncodeNumberFromIntMax значение 0
269   Записывает в TargetName.ENameOrNumber значение static_cast<int32>(static_cast<uint32>(*AsEName))
```

<a id="sym-1492780"></a>

## UE::Net::FNameNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 273 · function

```
void UE::Net::FNameNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 273–316

```
275 Объявляет — using namespace Private;
277 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
278 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
280 Если (Source.bIsString)
282   Если (Source.bIsEncoded)
284     Объявляет — const uint32 SourceLen = Source.ElementCount;
286     Объявляет — TArray<WIDECHAR, TInlineAllocator<4096U/sizeof(WIDECHAR)>> TempString;
287     Вызывает TempString.AddUninitialized(FStringNetSerializerUtils::TStringCodec<WIDECHAR>::GetSafeDecodedBufferLength(SourceLen))
289     Объявляет — uint32 OutLength = 0;
290     Если (!FStringNetSerializerUtils::TStringCodec<WIDECHAR>::Decode(TempString.GetData(), TempString.Num(), static_cast<uint8*>(Source.ElementStorage), SourceLen, OutLength))
293       Записывает в Target значение FName()
294       Вызывает Context.SetError(GNetError_CorruptString)
295       Завершает вызов без значения
298     Если (OutLength == 0 || TempString.GetData()[OutLength - 1] != 0)
302       Вызывает Context.SetError(GNetError_CorruptString)
303       Завершает вызов без значения
305     Записывает в Target значение FName(int32(OutLength - 1), TempString.GetData(), Source.ENameOrNumber)
307   Иначе
309     Записывает в Target значение FName(int32(Source.ElementCount - 1), static_cast<ANSICHAR*>(Source.ElementStorage), Source.ENameOrNumber)
312 Иначе
314   Записывает в Target значение EName(static_cast<uint32>(Source.ENameOrNumber))
```

<a id="sym-1492781"></a>

## UE::Net::FNameNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 318 · function

```
bool UE::Net::FNameNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 318–372

```
320 Если (Args.bStateIsQuantized)
322   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
323   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
326   Объявляет — const bool bIsEqual = ((Value0.bIsString ^ Value1.bIsString) | (Value0.ENameOrNumber ^ Value1.ENameOrNumber) | (Value0.ElementCount ^ Value1.ElementCount)) == 0;
327   Если (!bIsEqual)
329     Возвращает false
337   Если (Value0.bIsString)
339     Если (Value0.bIsEncoded)
341       Объявляет — SourceType SourceValue0;
342       Объявляет — SourceType SourceValue1;
344       Объявляет — FNetDequantizeArgs DequantizeArgs = {};
345       Записывает в DequantizeArgs.NetSerializerConfig значение Args.NetSerializerConfig
347       Записывает в DequantizeArgs.Source значение Args.Source0
348       Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&SourceValue0)
349       Вызывает Dequantize(Context, DequantizeArgs)
351       Записывает в DequantizeArgs.Source значение Args.Source1
352       Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&SourceValue1)
353       Вызывает Dequantize(Context, DequantizeArgs)
355       Возвращает SourceValue0 == SourceValue1
357     Иначе
359       Возвращает FCStringAnsi::Strnicmp(static_cast<const ANSICHAR*>(Value0.ElementStorage), static_cast<const ANSICHAR*>(Value1.ElementStorage), Value0.ElementCount) == 0
359       Операция — ;
363   Возвращает true
365 Иначе
367   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
368   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
369   Объявляет — const bool bIsEqual = (Value0 == Value1);
370   Возвращает bIsEqual
```

<a id="sym-1492782"></a>

## UE::Net::FNameNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 374 · function

```
bool UE::Net::FNameNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 374–379

```
376 Объявляет — const SourceType& Value = *reinterpret_cast<const SourceType*>(Args.Source);
377 Объявляет — const bool bIsValid = Value.IsValid();
378 Возвращает bIsValid
```

<a id="sym-1492783"></a>

## UE::Net::FNameNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 381 · function

```
void UE::Net::FNameNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 381–386

```
383 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
384 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
385 Возвращает Private::FStringNetSerializerUtils::CloneDynamicState<QuantizedType, ANSICHAR>(Context, Target, Source)
```

<a id="sym-1492784"></a>

## UE::Net::FNameNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 388 · function

```
void UE::Net::FNameNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 388–392

```
390 Объявляет — QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
391 Возвращает Private::FStringNetSerializerUtils::FreeDynamicState<QuantizedType, ANSICHAR>(Context, Value)
```

<a id="sym-1492785"></a>

## UE::Net::FStringNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 395 · function

```
void UE::Net::FStringNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 395–399

```
397 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
398 Возвращает FStringNetSerializerBase::Quantize(Context, Args, Source)
```

<a id="sym-1492786"></a>

## UE::Net::FStringNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 401 · function

```
void UE::Net::FStringNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 401–405

```
403 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
404 Возвращает FStringNetSerializerBase::Dequantize(Context, Args, Target)
```

<a id="sym-1492787"></a>

## UE::Net::FStringNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 407 · function

```
bool UE::Net::FStringNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 407–419

```
409 Если (Args.bStateIsQuantized)
411   Возвращает IsQuantizedEqual(Context, Args)
413 Иначе
415   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
416   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
417   Возвращает Value0.Equals(Value1, ESearchCase::CaseSensitive)
```

<a id="sym-1492788"></a>

## UE::Net::FStringNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 421 · function

```
bool UE::Net::FStringNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 421–425

```
423 Объявляет — const SourceType& Source = *reinterpret_cast<const SourceType*>(Args.Source);
424 Возвращает FStringNetSerializerBase::Validate(Context, Args, Source)
```

<a id="sym-1492789"></a>

## UE::Net::GetNameNetSerializerSafeQuantizedSize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 444 · prototype

```
static_assert (>=sizeof (FNameAsNetTokenNetSerializerQuantizedType)) UE::Net::GetNameNetSerializerSafeQuantizedSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1492790"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 469 · prototype

```
void UE::Net::FNameAsNetTokenNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492798)

<a id="sym-1492791"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 470 · prototype

```
void UE::Net::FNameAsNetTokenNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492799)

<a id="sym-1492792"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 472 · prototype

```
void UE::Net::FNameAsNetTokenNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492800)

<a id="sym-1492793"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 473 · prototype

```
void UE::Net::FNameAsNetTokenNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492802)

<a id="sym-1492794"></a>

## UE::Net::FNameAsNetTokenNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 475 · prototype

```
bool UE::Net::FNameAsNetTokenNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492803)

<a id="sym-1492795"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 476 · prototype

```
bool UE::Net::FNameAsNetTokenNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492804)

<a id="sym-1492796"></a>

## UE::Net::FNameAsNetTokenNetSerializer::ResolveNetToken

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 481 · prototype

```
FName UE::Net::FNameAsNetTokenNetSerializer::ResolveNetToken(FNetSerializationContext &,FNetToken NetToken)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492801)

Комментарий исходника

```
Utility methods, consolidate with other changes to NetTokenStore as next step.
```

<a id="sym-1492797"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 486 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER_INTERNAL(FNameAsNetTokenNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1965)

<a id="sym-1492798"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 490 · function

```
void UE::Net::FNameAsNetTokenNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 490–516

```
492 Объявляет — using namespace UE::Net::Private;
496 Если (Context.IsInitializingDefaultState())
498   Завершает вызов без значения
501 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
503 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
504 Если (Writer->WriteBool(Value.bIsString))
507   Вызывает Context.GetNetTokenStore()->WriteNetTokenWithKnownType<FNameTokenStore>(Context, Value.NetToken)
510   Вызывает FNetTokenStore::AppendExport(Context, Value.NetToken)
512 Иначе
514   Вызывает Writer->WriteBits(static_cast<uint32>(Value.ENameOrNumber), BitCountNeededForEName)
```

<a id="sym-1492799"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 518 · function

```
void UE::Net::FNameAsNetTokenNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 518–560

```
520 Объявляет — using namespace Private;
523 Если (Context.IsInitializingDefaultState())
525   Завершает вызов без значения
528 Объявляет — QuantizedType& Target = *reinterpret_cast<QuantizedType*>(Args.Target);
530 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
531 Если (const bool bIsString = Reader->ReadBool())
533   Записывает в Target.bIsString значение 1
536   Объявляет — FNetToken NetToken = Context.GetNetTokenStore()->ReadNetTokenWithKnownType<FNameTokenStore>(Context);
538   Если (Reader->IsOverflown())
540     Завершает вызов без значения
543   Записывает в Target.NetToken значение NetToken
545 Иначе
547   Объявляет — const uint32 ENameNumber = Reader->ReadBits(BitCountNeededForEName);
548   Если (!ShouldReplicateAsInteger(EName(ENameNumber), FName(EName(ENameNumber))))
550     Вызывает Context.SetError(GNetError_BitStreamError)
551     Завершает вызов без значения
554   Записывает в Target.bIsString значение 0U
555   Записывает в Target.bEncodeNumberFromIntMax значение 0
556   Записывает в Target.ENameOrNumber значение ENameNumber
558   Записывает в Target.NetToken значение FNetToken()
```

<a id="sym-1492800"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 562 · function

```
void UE::Net::FNameAsNetTokenNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 562–591

```
564 Объявляет — using namespace Private;
566 Объявляет — const SourceType SourceName = *reinterpret_cast<const SourceType*>(Args.Source);
567 Объявляет — QuantizedType& TargetName = *reinterpret_cast<QuantizedType*>(Args.Target);
569 Объявляет — const EName* AsEName = (SourceName.GetNumber() == NAME_NO_NUMBER_INTERNAL ? SourceName.ToEName() : nullptr);
570 Объявляет — const bool bIsString = (AsEName == nullptr || !ShouldReplicateAsInteger(*AsEName, SourceName));
571 Если (bIsString)
573   Записывает в TargetName.bIsString значение 1
574   Записывает в TargetName.ENameOrNumber значение 0
575   Записывает в TargetName.bEncodeNumberFromIntMax значение 0
578   Объявляет — FNameTokenStore* NameTokenStore = Context.GetNetTokenStore()->GetDataStore<FNameTokenStore>();
579   Записывает в TargetName.NetToken значение NameTokenStore->GetOrCreateToken(SourceName)
581 Иначе
583   Записывает в TargetName.bIsString значение 0
585   Записывает в TargetName.bEncodeNumberFromIntMax значение 0
587   Записывает в TargetName.ENameOrNumber значение static_cast<int32>(static_cast<uint32>(*AsEName))
589   Записывает в TargetName.NetToken значение FNetToken()
```

<a id="sym-1492801"></a>

## UE::Net::FNameAsNetTokenNetSerializer::ResolveNetToken

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 593 · function

```
FName UE::Net::FNameAsNetTokenNetSerializer::ResolveNetToken(FNetSerializationContext & Context,FNetToken NetToken)
```

AST · строки 593–600

```
595 Объявляет — using namespace UE::Net::Private;
597 Объявляет — FInternalNetSerializationContext* InternalContext = Context.GetInternalContext();
598 Объявляет — FNameTokenStore* NameTokenStore = Context.GetNetTokenStore()->GetDataStore<FNameTokenStore>();
599 Возвращает NameTokenStore->ResolveToken(NetToken, InternalContext->ResolveContext.RemoteNetTokenStoreState)
```

<a id="sym-1492802"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 602 · function

```
void UE::Net::FNameAsNetTokenNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 602–618

```
604 Объявляет — using namespace Private;
606 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
607 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
609 Если (Source.bIsString)
612   Записывает в Target значение FNameAsNetTokenNetSerializer::ResolveNetToken(Context, Source.NetToken)
614 Иначе
616   Записывает в Target значение EName(static_cast<uint32>(Source.ENameOrNumber))
```

<a id="sym-1492803"></a>

## UE::Net::FNameAsNetTokenNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 620 · function

```
bool UE::Net::FNameAsNetTokenNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 620–664

```
622 Объявляет — using namespace Private;
624 Если (Args.bStateIsQuantized)
626   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
627   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
630   Объявляет — const bool bIsEqual = ((Value0.bIsString ^ Value1.bIsString) | (Value0.ENameOrNumber ^ Value1.ENameOrNumber)) == 0;
631   Если (!bIsEqual)
633     Возвращает false
637   Если (Value0.bIsString)
639     Если (Value0.NetToken.IsAssignedByAuthority() != Value1.NetToken.IsAssignedByAuthority())
641       Объявляет — const FName Name0 = FNameAsNetTokenNetSerializer::ResolveNetToken(Context, Value0.NetToken);
642       Объявляет — const FName Name1 = FNameAsNetTokenNetSerializer::ResolveNetToken(Context, Value1.NetToken);
644       Если (Name0 != Name1)
646         Возвращает false
649     Иначе
649       Если (Value0.NetToken != Value1.NetToken)
651         Возвращает false
655   Возвращает true
657 Иначе
659   Объявляет — const SourceType& Value0 = *reinterpret_cast<const SourceType*>(Args.Source0);
660   Объявляет — const SourceType& Value1 = *reinterpret_cast<const SourceType*>(Args.Source1);
661   Объявляет — const bool bIsEqual = (Value0 == Value1);
662   Возвращает bIsEqual
```

<a id="sym-1492804"></a>

## UE::Net::FNameAsNetTokenNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StringNetSerializers.cpp, строка 666 · function

```
bool UE::Net::FNameAsNetTokenNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 666–671

```
668 Объявляет — const SourceType& Value = *reinterpret_cast<const SourceType*>(Args.Source);
669 Объявляет — const bool bIsValid = Value.IsValid();
670 Возвращает bIsValid
```

<a id="sym-1492805"></a>

## UE::Net::FStructNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 25 · prototype

```
void UE::Net::FStructNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492818)

<a id="sym-1492806"></a>

## UE::Net::FStructNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 26 · prototype

```
void UE::Net::FStructNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492819)

<a id="sym-1492807"></a>

## UE::Net::FStructNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 28 · prototype

```
void UE::Net::FStructNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492820)

<a id="sym-1492808"></a>

## UE::Net::FStructNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 29 · prototype

```
void UE::Net::FStructNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492821)

<a id="sym-1492809"></a>

## UE::Net::FStructNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 31 · prototype

```
void UE::Net::FStructNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492822)

<a id="sym-1492810"></a>

## UE::Net::FStructNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 32 · prototype

```
void UE::Net::FStructNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492823)

<a id="sym-1492811"></a>

## UE::Net::FStructNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 34 · prototype

```
bool UE::Net::FStructNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492824)

<a id="sym-1492812"></a>

## UE::Net::FStructNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 35 · prototype

```
bool UE::Net::FStructNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492825)

<a id="sym-1492813"></a>

## UE::Net::FStructNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 37 · prototype

```
void UE::Net::FStructNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492826)

<a id="sym-1492814"></a>

## UE::Net::FStructNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 38 · prototype

```
void UE::Net::FStructNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492827)

<a id="sym-1492815"></a>

## UE::Net::FStructNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 40 · prototype

```
void UE::Net::FStructNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492828)

<a id="sym-1492816"></a>

## UE::Net::FStructNetSerializer::CloneStructMember

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 43 · prototype

```
void UE::Net::FStructNetSerializer::CloneStructMember(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492829)

<a id="sym-1492817"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 46 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FStructNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492818"></a>

## UE::Net::FStructNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 48 · function

```
void UE::Net::FStructNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 48–76

```
50 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
51 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
52 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
53 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
54 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
56 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
58 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
60   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
61   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
62   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
64   Объявляет — FNetSerializeArgs MemberArgs;
65   Записывает в MemberArgs.Version значение 0
66   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
67   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.InternalMemberOffset
69   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
71   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIt].DebugName, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
72   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(Serializer->Name, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
74   Вызывает Serializer->Serialize(Context, MemberArgs)
```

<a id="sym-1492819"></a>

## UE::Net::FStructNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 78 · function

```
void UE::Net::FStructNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 78–110

```
80 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
81 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
82 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
83 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
84 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
85 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
87 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
89   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
90   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
91   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
93   Объявляет — FNetDeserializeArgs MemberArgs;
94   Записывает в MemberArgs.Version значение 0
95   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
96   Записывает в MemberArgs.Target значение Args.Target + MemberDescriptor.InternalMemberOffset
98   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
100   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIt].DebugName, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
101   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(Serializer->Name, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
103   Вызывает Serializer->Deserialize(Context, MemberArgs)
104   Если (Context.HasErrorOrOverflow())
107     Завершает вызов без значения
```

<a id="sym-1492820"></a>

## UE::Net::FStructNetSerializer::SerializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 112 · function

```
void UE::Net::FStructNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 112–166

```
122 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
123 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
124 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
125 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
126 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
128 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
130 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
131 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
133   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
134   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
135   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
137   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIt].DebugName, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
138   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(Serializer->Name, *Context.GetBitStreamWriter(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
140   Если (IsStructNetSerializer(Serializer))
142     Объявляет — FNetIsEqualArgs MemberEqualArgs;
143     Записывает в MemberEqualArgs.bStateIsQuantized значение true
144     Записывает в MemberEqualArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
145     Записывает в MemberEqualArgs.Source0 значение Args.Source + MemberDescriptor.InternalMemberOffset
146     Записывает в MemberEqualArgs.Source1 значение Args.Prev + MemberDescriptor.InternalMemberOffset
147     Записывает в MemberEqualArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
148     Если (Writer->WriteBool(IsEqual(Context, MemberEqualArgs)))
150       Переходит к следующей итерации — continue;
155   Объявляет — FNetSerializeDeltaArgs MemberArgs;
156   Записывает в MemberArgs.Version значение 0
157   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
158   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.InternalMemberOffset
159   Записывает в MemberArgs.Prev значение Args.Prev + MemberDescriptor.InternalMemberOffset
161   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
163   Вызывает Serializer->SerializeDelta(Context, MemberArgs)
```

<a id="sym-1492821"></a>

## UE::Net::FStructNetSerializer::DeserializeDelta

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 168 · function

```
void UE::Net::FStructNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 168–221

```
170 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
171 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
172 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
173 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
174 Объявляет — const FReplicationStateMemberTraitsDescriptor* MemberTraitsDescriptors = Descriptor->MemberTraitsDescriptors;
175 Объявляет — const FReplicationStateMemberDebugDescriptor* MemberDebugDescriptors = Descriptor->MemberDebugDescriptors;
177 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
179 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
181 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
183   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
184   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
185   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
187   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(MemberDebugDescriptors[MemberIt].DebugName, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::Verbose)
188   Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(Serializer->Name, *Context.GetBitStreamReader(), Context.GetTraceCollector(), ENetTraceVerbosity::VeryVerbose)
190   Если (IsStructNetSerializer(Serializer))
192     Если (Reader->ReadBool())
194       Объявляет — FNetCloneDynamicStateArgs CloneArgs;
195       Записывает в CloneArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
196       Записывает в CloneArgs.Version значение Args.Version
197       Записывает в CloneArgs.Source значение Args.Prev + MemberDescriptor.InternalMemberOffset
198       Записывает в CloneArgs.Target значение Args.Target + MemberDescriptor.InternalMemberOffset
199       Вызывает CloneStructMember(Context, CloneArgs)
200       Переходит к следующей итерации — continue;
205   Объявляет — FNetDeserializeDeltaArgs MemberArgs;
206   Записывает в MemberArgs.Version значение 0
207   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
208   Записывает в MemberArgs.Target значение Args.Target + MemberDescriptor.InternalMemberOffset
209   Записывает в MemberArgs.Prev значение Args.Prev + MemberDescriptor.InternalMemberOffset
211   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
213   Вызывает Serializer->DeserializeDelta(Context, MemberArgs)
214   Если (Context.HasErrorOrOverflow())
217     Завершает вызов без значения
```

<a id="sym-1492822"></a>

## UE::Net::FStructNetSerializer::Quantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 223 · function

```
void UE::Net::FStructNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 223–248

```
225 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
226 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
227 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
228 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
229 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
231 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
233   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
234   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
235   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
237   Объявляет — FNetQuantizeArgs MemberArgs;
238   Записывает в MemberArgs.Version значение 0
239   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
240   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.ExternalMemberOffset
241   Записывает в MemberArgs.Target значение Args.Target + MemberDescriptor.InternalMemberOffset
244   Записывает в MemberArgs.ChangeMaskInfo значение Args.ChangeMaskInfo
246   Вызывает Serializer->Quantize(Context, MemberArgs)
```

<a id="sym-1492823"></a>

## UE::Net::FStructNetSerializer::Dequantize

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 250 · function

```
void UE::Net::FStructNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 250–277

```
252 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
253 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
254 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
255 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
256 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
258 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
260   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
261   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
262   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
264   Объявляет — FNetDequantizeArgs MemberArgs;
265   Записывает в MemberArgs.Version значение 0
266   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
267   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.InternalMemberOffset
268   Записывает в MemberArgs.Target значение Args.Target + MemberDescriptor.ExternalMemberOffset
270   Вызывает Serializer->Dequantize(Context, MemberArgs)
271   Если (Context.HasError())
274     Завершает вызов без значения
```

<a id="sym-1492824"></a>

## UE::Net::FStructNetSerializer::IsEqual

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 279 · function

```
bool UE::Net::FStructNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 279–321

```
282 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
283 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
286 Если (Args.bStateIsQuantized && !EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
288   Возвращает !FPlatformMemory::Memcmp(reinterpret_cast<const void*>(Args.Source0), reinterpret_cast<const void*>(Args.Source1), Descriptor->InternalSize)
293 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
294 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
295 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
297 Объявляет — FNetIsEqualArgs MemberArgs;
298 Записывает в MemberArgs.Version значение 0
299 Записывает в MemberArgs.bStateIsQuantized значение Args.bStateIsQuantized
301 Объявляет — const bool bIsQuantized = Args.bStateIsQuantized;
302 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
304   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
305   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
306   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
308   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
309   Объявляет — const uint32 MemberOffset = (bIsQuantized ? MemberDescriptor.InternalMemberOffset : MemberDescriptor.ExternalMemberOffset);
310   Записывает в MemberArgs.Source0 значение Args.Source0 + MemberOffset
311   Записывает в MemberArgs.Source1 значение Args.Source1 + MemberOffset
313   Если (!Serializer->IsEqual(Context, MemberArgs))
315     Возвращает false
320 Возвращает true
```

<a id="sym-1492825"></a>

## UE::Net::FStructNetSerializer::Validate

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 323 · function

```
bool UE::Net::FStructNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 323–354

```
325 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
326 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
327 Если (Descriptor == nullptr)
329   Возвращает false
332 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
333 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
334 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
336 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
338   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
339   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
340   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
342   Объявляет — FNetValidateArgs MemberArgs;
343   Записывает в MemberArgs.Version значение 0
344   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
345   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.ExternalMemberOffset
347   Если (!Serializer->Validate(Context, MemberArgs))
349     Возвращает false
353 Возвращает true
```

<a id="sym-1492826"></a>

## UE::Net::FStructNetSerializer::CloneDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 356 · function

```
void UE::Net::FStructNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 356–391

```
358 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
359 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
361 Если (!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
363   Завершает вызов без значения
366 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
367 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
368 Объявляет — const FReplicationStateMemberTraitsDescriptor* MemberTraitsDescriptors = Descriptor->MemberTraitsDescriptors;
369 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
371 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
373   Объявляет — const FReplicationStateMemberTraitsDescriptor& MemberTraitsDescriptor = MemberTraitsDescriptors[MemberIt];
374   Если (!EnumHasAnyFlags(MemberTraitsDescriptor.Traits, EReplicationStateMemberTraits::HasDynamicState))
376     Переходит к следующей итерации — continue;
379   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
380   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
381   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
383   Объявляет — FNetCloneDynamicStateArgs MemberArgs;
384   Записывает в MemberArgs.Version значение 0
385   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
386   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.InternalMemberOffset
387   Записывает в MemberArgs.Target значение Args.Target + MemberDescriptor.InternalMemberOffset
389   Вызывает Serializer->CloneDynamicState(Context, MemberArgs)
```

<a id="sym-1492827"></a>

## UE::Net::FStructNetSerializer::FreeDynamicState

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 393 · function

```
void UE::Net::FStructNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 393–427

```
395 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
396 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
398 Если (!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasDynamicState))
400   Завершает вызов без значения
403 Объявляет — const FReplicationStateMemberDescriptor* MemberDescriptors = Descriptor->MemberDescriptors;
404 Объявляет — const FReplicationStateMemberSerializerDescriptor* MemberSerializerDescriptors = Descriptor->MemberSerializerDescriptors;
405 Объявляет — const FReplicationStateMemberTraitsDescriptor* MemberTraitsDescriptors = Descriptor->MemberTraitsDescriptors;
406 Объявляет — const uint32 MemberCount = Descriptor->MemberCount;
408 Цикл — for (uint32 MemberIt = 0; MemberIt < MemberCount; ++MemberIt)
410   Объявляет — const FReplicationStateMemberTraitsDescriptor& MemberTraitsDescriptor = MemberTraitsDescriptors[MemberIt];
411   Если (!EnumHasAnyFlags(MemberTraitsDescriptor.Traits, EReplicationStateMemberTraits::HasDynamicState))
413     Переходит к следующей итерации — continue;
416   Объявляет — const FReplicationStateMemberSerializerDescriptor& MemberSerializerDescriptor = MemberSerializerDescriptors[MemberIt];
417   Объявляет — const FNetSerializer* Serializer = MemberSerializerDescriptor.Serializer;
418   Объявляет — const FReplicationStateMemberDescriptor& MemberDescriptor = MemberDescriptors[MemberIt];
420   Объявляет — FNetFreeDynamicStateArgs MemberArgs;
421   Записывает в MemberArgs.Version значение 0
422   Записывает в MemberArgs.NetSerializerConfig значение MemberSerializerDescriptor.SerializerConfig
423   Записывает в MemberArgs.Source значение Args.Source + MemberDescriptor.InternalMemberOffset
425   Вызывает Serializer->FreeDynamicState(Context, MemberArgs)
```

<a id="sym-1492828"></a>

## UE::Net::FStructNetSerializer::CollectNetReferences

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 429 · function

```
void UE::Net::FStructNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 429–435

```
432 Объявляет — const ConfigType* Config = static_cast<const ConfigType*>(Args.NetSerializerConfig);
433 Объявляет — const FReplicationStateDescriptor* Descriptor = Config->StateDescriptor;
434 Вызывает Private::FReplicationStateOperationsInternal::CollectReferences(Context, *reinterpret_cast<FNetReferenceCollector*>(Args.Collector), Args.ChangeMaskInfo, reinterpret_cast<const uint8*>(Args.Source), Descriptor)
```

<a id="sym-1492829"></a>

## UE::Net::FStructNetSerializer::CloneStructMember

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializer.cpp, строка 437 · function

```
void UE::Net::FStructNetSerializer::CloneStructMember(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & CloneArgs)
```

AST · строки 437–457

```
439 Объявляет — const FReplicationStateDescriptor* StateDescriptor = static_cast<const ConfigType*>(CloneArgs.NetSerializerConfig)->StateDescriptor;
440 Объявляет — const bool bNeedFreeingAndCloning = EnumHasAnyFlags(StateDescriptor->Traits, EReplicationStateTraits::HasDynamicState);
442 Если (bNeedFreeingAndCloning)
444   Объявляет — FNetFreeDynamicStateArgs FreeArgs;
445   Записывает в FreeArgs.NetSerializerConfig значение CloneArgs.NetSerializerConfig
446   Записывает в FreeArgs.Version значение CloneArgs.Version
447   Записывает в FreeArgs.Source значение CloneArgs.Target
448   Вызывает FreeDynamicState(Context, FreeArgs)
451 Вызывает FPlatformMemory::Memcpy(reinterpret_cast<void*>(CloneArgs.Target), reinterpret_cast<const void*>(CloneArgs.Source), StateDescriptor->InternalSize)
453 Если (bNeedFreeingAndCloning)
455   Вызывает CloneDynamicState(Context, CloneArgs)
```

<a id="sym-1492830"></a>

## UE::Net::WriteStruct

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializerUtil.cpp, строка 10 · function

```
void UE::Net::WriteStruct(FNetSerializationContext & Context,NetSerializerValuePointer InValue,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 10–38

```
12 Если (!ensureAlwaysMsgf(Descriptor, TEXT("Replication State Descriptor cannot be null")))
14   Завершает вызов без значения
16 Объявляет — const FNetSerializer& Serializer = UE_NET_GET_SERIALIZER(FStructNetSerializer);
17 Объявляет — FStructNetSerializerConfig StructConfig;
18 Записывает в StructConfig.StateDescriptor значение Descriptor
20 Объявляет — FNetSerializerAlignedStorage QuantizedStorage;
21 Вызывает QuantizedStorage.AdjustSize(Context, StructConfig.StateDescriptor->InternalSize, StructConfig.StateDescriptor->InternalAlignment)
23 Объявляет — FNetQuantizeArgs QuantizeArgs;
24 Записывает в QuantizeArgs.Source значение InValue
25 Записывает в QuantizeArgs.Target значение NetSerializerValuePointer(QuantizedStorage.GetData())
26 Записывает в QuantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
27 Вызывает Serializer.Quantize(Context, QuantizeArgs)
31 Объявляет — FNetSerializeArgs SerializeArgs;
32 Записывает в SerializeArgs.Version значение Serializer.Version
33 Записывает в SerializeArgs.Source значение NetSerializerValuePointer(QuantizedStorage.GetData())
34 Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
35 Вызывает Serializer.Serialize(Context, SerializeArgs)
37 Вызывает QuantizedStorage.Free(Context)
```

<a id="sym-1492831"></a>

## UE::Net::ReadStruct

Source/Runtime/Net/Iris/Private/Iris/Serialization/StructNetSerializerUtil.cpp, строка 40 · function

```
void UE::Net::ReadStruct(FNetSerializationContext & Context,NetSerializerValuePointer OutValue,const FReplicationStateDescriptor * Descriptor)
```

AST · строки 40–68

```
42 Если (!ensureAlwaysMsgf(Descriptor, TEXT("Replication State Descriptor cannot be null")))
44   Завершает вызов без значения
46 Объявляет — const FNetSerializer& Serializer = UE_NET_GET_SERIALIZER(FStructNetSerializer);
47 Объявляет — FStructNetSerializerConfig StructConfig;
48 Записывает в StructConfig.StateDescriptor значение Descriptor
49 Объявляет — FNetSerializerAlignedStorage QuantizedStorage;
50 Вызывает QuantizedStorage.AdjustSize(Context, StructConfig.StateDescriptor->InternalSize, StructConfig.StateDescriptor->InternalAlignment)
52 Объявляет — FNetDeserializeArgs SerializeArgs;
53 Записывает в SerializeArgs.Version значение Serializer.Version
54 Записывает в SerializeArgs.Target значение NetSerializerValuePointer(QuantizedStorage.GetData())
55 Записывает в SerializeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
56 Вызывает Serializer.Deserialize(Context, SerializeArgs)
60 Объявляет — FNetDequantizeArgs DequantizeArgs;
61 Записывает в DequantizeArgs.Source значение NetSerializerValuePointer(QuantizedStorage.GetData())
62 Записывает в DequantizeArgs.Target значение OutValue
63 Записывает в DequantizeArgs.NetSerializerConfig значение NetSerializerConfigParam(&StructConfig)
64 Вызывает Serializer.Dequantize(Context, DequantizeArgs)
67 Вызывает QuantizedStorage.Free(Context)
```

<a id="sym-1492832"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintNetSerializers.cpp, строка 15 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint8NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492833"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintNetSerializers.cpp, строка 21 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint16NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492834"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintNetSerializers.cpp, строка 27 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint32NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492835"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintNetSerializers.cpp, строка 33 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint64NetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492836"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintRangeNetSerializers.cpp, строка 14 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint8RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492837"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintRangeNetSerializers.cpp, строка 19 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint16RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492838"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintRangeNetSerializers.cpp, строка 24 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint32RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492839"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/UintRangeNetSerializers.cpp, строка 29 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FUint64RangeNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492840"></a>

## UE::Net::Private::FFloatTripletNetSerializer::FFloatTriplet::operator ==

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 34 · function

```
bool UE::Net::Private::FFloatTripletNetSerializer::FFloatTriplet::operator ==(const FFloatTriplet & Other) const
```

AST · строки 34–34

```
34 Возвращает X == Other.X && Y == Other.Y && Z == Other.Z
```

<a id="sym-1492841"></a>

## UE::Net::Private::FFloatTripletNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 39 · prototype

```
void UE::Net::Private::FFloatTripletNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492843)

<a id="sym-1492842"></a>

## UE::Net::Private::FFloatTripletNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 40 · prototype

```
void UE::Net::Private::FFloatTripletNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492844)

<a id="sym-1492843"></a>

## UE::Net::Private::FFloatTripletNetSerializer::Serialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 44 · function

```
void UE::Net::Private::FFloatTripletNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 44–86

```
46 Объявляет — const FFloatTriplet& Value = *reinterpret_cast<const FFloatTriplet*>(Args.Source);
48 Объявляет — const UintType X = Value.X;
49 Объявляет — const UintType Y = Value.Y;
50 Объявляет — const UintType Z = Value.Z;
52 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
53 Если (sizeof(T) == 4)
55   Если (Writer->WriteBool(X != 0))
57     Вызывает Writer->WriteBits(X, 32U)
59   Если (Writer->WriteBool(Y != 0))
61     Вызывает Writer->WriteBits(Y, 32U)
63   Если (Writer->WriteBool(Z != 0))
65     Вызывает Writer->WriteBits(Z, 32U)
68 Иначе
70   Если (Writer->WriteBool(X != 0))
72     Вызывает Writer->WriteBits(static_cast<uint32>(X), 32U)
73     Вызывает Writer->WriteBits(static_cast<uint32>(X >> 32U), 32U)
75   Если (Writer->WriteBool(Y != 0))
77     Вызывает Writer->WriteBits(static_cast<uint32>(Y), 32U)
78     Вызывает Writer->WriteBits(static_cast<uint32>(Y >> 32U), 32U)
80   Если (Writer->WriteBool(Z != 0))
82     Вызывает Writer->WriteBits(static_cast<uint32>(Z), 32U)
83     Вызывает Writer->WriteBits(static_cast<uint32>(Z >> 32U), 32U)
```

<a id="sym-1492844"></a>

## UE::Net::Private::FFloatTripletNetSerializer::Deserialize

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 89 · function

```
void UE::Net::Private::FFloatTripletNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 89–139

```
91 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
93 Объявляет — UintType X = 0;
94 Объявляет — UintType Y = 0;
95 Объявляет — UintType Z = 0;
97 Если (sizeof(T) == 4U)
99   Если (Reader->ReadBool())
101     Записывает в X значение Reader->ReadBits(32U)
104   Если (Reader->ReadBool())
106     Записывает в Y значение Reader->ReadBits(32U)
109   Если (Reader->ReadBool())
111     Записывает в Z значение Reader->ReadBits(32U)
114 Иначе
116   Если (Reader->ReadBool())
118     Записывает в X значение Reader->ReadBits(32U)
119     Обновляет X операцией |= с static_cast<UintType>(Reader->ReadBits(32U)) << 32U
122   Если (Reader->ReadBool())
124     Записывает в Y значение Reader->ReadBits(32U)
125     Обновляет Y операцией |= с static_cast<UintType>(Reader->ReadBits(32U)) << 32U
128   Если (Reader->ReadBool())
130     Записывает в Z значение Reader->ReadBits(32U)
131     Обновляет Z операцией |= с static_cast<UintType>(Reader->ReadBits(32U)) << 32U
135 Объявляет — FFloatTriplet& Value = *reinterpret_cast<FFloatTriplet*>(Args.Target);
136 Записывает в Value.X значение X
137 Записывает в Value.Y значение Y
138 Записывает в Value.Z значение Z
```

<a id="sym-1492845"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 157 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVectorNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492846"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 168 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVector3fNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492847"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/Net/Iris/Private/Iris/Serialization/VectorNetSerializers.cpp, строка 179 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FVector3dNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1492848"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogNetStats)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1492849"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 25 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisPreUpdateMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

Комментарий исходника

```
Per type stats
```

<a id="sym-1492850"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 26 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisPreUpdateCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492851"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 27 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisPollMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492852"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 28 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisPollCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492853"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 29 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisPollWasteMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492854"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 30 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisPollWasteCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492855"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 31 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisQuantizeMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492856"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 32 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisQuantizeCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492857"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 33 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492858"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 34 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492859"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 35 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteKBytes,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492860"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 36 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteWasteMS,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492861"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 37 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteWasteCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492862"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 38 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteWasteKBytes,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492863"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 39 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteCreationInfoCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492864"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 40 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteCreationInfoKBytes,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492865"></a>

## UE::Net::Private::CSV_DEFINE_CATEGORY

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 41 · prototype

```
UE::Net::Private::CSV_DEFINE_CATEGORY(IrisWriteExportsCount,WITH_SERVER_CODE)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1492866"></a>

## UE::Net::Private::FNetSendStats::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 43 · function

```
void UE::Net::Private::FNetSendStats::Accumulate(const FNetSendStats & Other)
```

AST · строки 43–61

```
45 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
46   Объявляет — UE::TScopeLock Lock(CS);
48   Обновляет Stats.ScheduledForReplicationRootObjectCount операцией += с Other.Stats.ScheduledForReplicationRootObjectCount
49   Обновляет Stats.ReplicatedRootObjectCount операцией += с Other.Stats.ReplicatedRootObjectCount
50   Обновляет Stats.ReplicatedObjectCount операцией += с Other.Stats.ReplicatedObjectCount
51   Обновляет Stats.ReplicatedDestructionInfoCount операцией += с Other.Stats.ReplicatedDestructionInfoCount
52   Обновляет Stats.DeltaCompressedObjectCount операцией += с Other.Stats.DeltaCompressedObjectCount
53   Обновляет Stats.ReplicatedObjectStatesMaskedOut операцией += с Other.Stats.ReplicatedObjectStatesMaskedOut
54   Обновляет Stats.ActiveHugeObjectCount операцией += с Other.Stats.ActiveHugeObjectCount
55   Обновляет Stats.HugeObjectsWaitingForAckCount операцией += с Other.Stats.HugeObjectsWaitingForAckCount
56   Обновляет Stats.HugeObjectsStallingCount операцией += с Other.Stats.HugeObjectsStallingCount
58   Обновляет Stats.HugeObjectWaitingForAckTimeInSeconds операцией += с Other.Stats.HugeObjectWaitingForAckTimeInSeconds
59   Обновляет Stats.HugeObjectStallingTimeInSeconds операцией += с Other.Stats.HugeObjectStallingTimeInSeconds
```

<a id="sym-1492867"></a>

## UE::Net::Private::FNetSendStats::Reset

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 63 · function

```
void UE::Net::Private::FNetSendStats::Reset()
```

AST · строки 63–69

```
65 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
66   Объявляет — UE::TScopeLock Lock(CS);
67   Записывает в Stats значение FStats()
```

<a id="sym-1492868"></a>

## UE::Net::Private::FNetSendStats::ReportCsvStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 71 · function

```
void UE::Net::Private::FNetSendStats::ReportCsvStats()
```

AST · строки 71–107

```
73 Ветка препроцессора — #if CSV_PROFILER_STATS
74   Объявляет — UE::TScopeLock Lock(CS);
77   Если (Stats.ReplicatingConnectionCount > 0)
79     Объявляет — const float ConnectionCountFloat = float(Stats.ReplicatingConnectionCount);
80     Вызывает CSV_CUSTOM_STAT(Iris, AvgScheduledForReplicationRootObjectCount, float(Stats.ScheduledForReplicationRootObjectCount)/ConnectionCountFloat, ECsvCustomStatOp::Set)
81     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedRootObjectCount, float(Stats.ReplicatedRootObjectCount)/ConnectionCountFloat, ECsvCustomStatOp::Set)
82     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedObjectCount, float(Stats.ReplicatedObjectCount)/ConnectionCountFloat, ECsvCustomStatOp::Set)
83     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedDestructionInfoCount, float(Stats.ReplicatedDestructionInfoCount)/ConnectionCountFloat, ECsvCustomStatOp::Set)
84     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedObjectStatesMaskedOut, float(Stats.ReplicatedObjectStatesMaskedOut)/ConnectionCountFloat, ECsvCustomStatOp::Set)
85     Вызывает CSV_CUSTOM_STAT(Iris, AvgDeltaCompressedObjectCount, float(Stats.DeltaCompressedObjectCount)/ConnectionCountFloat, ECsvCustomStatOp::Set)
87   Иначе
89     Вызывает CSV_CUSTOM_STAT(Iris, AvgScheduledForReplicationRootObjectCount, 0.0f, ECsvCustomStatOp::Set)
90     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedRootObjectCount, 0.0f, ECsvCustomStatOp::Set)
91     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedObjectCount, 0.0f, ECsvCustomStatOp::Set)
92     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedDestructionInfoCount, 0.0f, ECsvCustomStatOp::Set)
93     Вызывает CSV_CUSTOM_STAT(Iris, AvgReplicatedHugeObjectCount, 0.0f, ECsvCustomStatOp::Set)
94     Вызывает CSV_CUSTOM_STAT(Iris, AvgDeltaCompressedObjectCount, 0.0f, ECsvCustomStatOp::Set)
98   Вызывает CSV_CUSTOM_STAT(Iris, ActiveHugeObjectCount, Stats.ActiveHugeObjectCount, ECsvCustomStatOp::Set)
99   Вызывает CSV_CUSTOM_STAT(Iris, HugeObjectsWaitingForAckCount, Stats.HugeObjectsWaitingForAckCount, ECsvCustomStatOp::Set)
100   Вызывает CSV_CUSTOM_STAT(Iris, HugeObjectsStallingCount, Stats.HugeObjectsStallingCount, ECsvCustomStatOp::Set)
102   Вызывает CSV_CUSTOM_STAT(Iris, ReplicatingConnectionCount, Stats.ReplicatingConnectionCount, ECsvCustomStatOp::Set)
104   Вызывает CSV_CUSTOM_STAT(Iris, HugeObjectWaitingForAckTimeInSeconds, Stats.HugeObjectWaitingForAckTimeInSeconds, ECsvCustomStatOp::Set)
105   Вызывает CSV_CUSTOM_STAT(Iris, HugeObjectStallingTimeInSeconds, Stats.HugeObjectStallingTimeInSeconds, ECsvCustomStatOp::Set)
```

<a id="sym-1492869"></a>

## UE::Net::Private::FNetStatsContext::FNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 109 · prototype

```
UE::Net::Private::FNetStatsContext::FNetStatsContext()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492870"></a>

## UE::Net::Private::FNetStatsContext::~FNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 110 · prototype

```
UE::Net::Private::FNetStatsContext::~FNetStatsContext()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492871"></a>

## UE::Net::Private::FNetTypeStats::FNetTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 112 · function

```
UE::Net::Private::FNetTypeStats::FNetTypeStats()
```

AST · строки 112–118

```
114 Записывает в ParentStatsContext значение CreateNetStatsContext()
116 Вызывает GetOrCreateTypeStats(TEXT("Undefined"))
117 Вызывает GetOrCreateTypeStats(TEXT("OOBChannel"))
```

<a id="sym-1492872"></a>

## UE::Net::Private::FNetTypeStats::~FNetTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 120 · function

```
UE::Net::Private::FNetTypeStats::~FNetTypeStats()
```

AST · строки 120–125

```
122 Вызывает check(!bIsInParallelPhase)
123 Вызывает CleanupChildNetStatsContexts()
124 Операция — delete ParentStatsContext
```

<a id="sym-1492873"></a>

## UE::Net::Private::FNetTypeStats::Init

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 127 · function

```
void UE::Net::Private::FNetTypeStats::Init(FInitParams & InitParams)
```

AST · строки 127–131

```
129 Записывает в NetRefHandleManager значение InitParams.NetRefHandleManager
130 Вызывает ResetStats()
```

<a id="sym-1492874"></a>

## UE::Net::Private::FNetTypeStats::PreUpdateSetup

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 133 · function

```
void UE::Net::Private::FNetTypeStats::PreUpdateSetup()
```

AST · строки 133–144

```
136 Объявляет — LowLevelTasks::FScheduler& Scheduler = LowLevelTasks::FScheduler::Get();
137 Объявляет — const int32 MaxParallelThreads = Scheduler.GetMaxNumWorkers() + 1;
138 Объявляет — const int32 NewChildCount = MaxParallelThreads - ChildStatsContext.Num();
139 Вызывает UE_CLOGF(NewChildCount > 0, LogNetStats, Log, "FNetTypeStats Creating %i CreateChildNetStatsContexts. Total: %i", NewChildCount, MaxParallelThreads)
140 Цикл — for (int32 i = 0; i < NewChildCount; ++i)
142   Вызывает CreateChildNetStatsContext()
```

<a id="sym-1492875"></a>

## UE::Net::Private::FNetTypeStats::ResetStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 146 · function

```
void UE::Net::Private::FNetTypeStats::ResetStats()
```

AST · строки 146–156

```
148 Вызывает UpdateContext(*ParentStatsContext)
149 Перебор — for (FNetStatsContext* ChildStatsContextPtr : ChildStatsContext)
151   Если (ensure(ChildStatsContextPtr))
153     Вызывает UpdateContext(*ChildStatsContextPtr)
```

<a id="sym-1492876"></a>

## UE::Net::Private::FNetTypeStats::GetOrCreateTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 158 · function

```
int32 UE::Net::Private::FNetTypeStats::GetOrCreateTypeStats(FName Name)
```

AST · строки 158–178

```
160 Объявляет — const int32 ExistingIndex = TypeStatsNames.Find(Name);
161 Если (ExistingIndex != INDEX_NONE)
163   Возвращает ExistingIndex
166 Вызывает checkf(!bIsInParallelPhase, TEXT("Trying to expand TypeStatsNames from within a parallel phase. This is not supported as the net object list should never expand during a parallel phase"))
169 Объявляет — const int32 NewTypeStatsIndex = int32(TypeStatsNames.Num());
170 Вызывает TypeStatsNames.Add(Name)
171 Вызывает ParentStatsContext->TypeStatsData.SetNum(TypeStatsNames.Num())
172 Цикл — for (int32 i = 0; i < ChildStatsContext.Num(); ++i)
174   Вызывает ChildStatsContext[i]->TypeStatsData.SetNum(TypeStatsNames.Num())
177 Возвращает NewTypeStatsIndex
```

<a id="sym-1492877"></a>

## UE::Net::Private::FNetTypeStats::UpdateContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 180 · function

```
void UE::Net::Private::FNetTypeStats::UpdateContext(FNetStatsContext & Context)
```

AST · строки 180–185

```
182 Вызывает Context.ResetStats(TypeStatsNames.Num())
183 Записывает в Context.NetRefHandleManager значение NetRefHandleManager
184 Записывает в Context.bShouldIncludeSubObjectWithRoot значение bCVARShouldIncludeSubObjectWithRoot
```

<a id="sym-1492878"></a>

## UE::Net::Private::FNetTypeStats::CreateNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 187 · function

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::CreateNetStatsContext()
```

AST · строки 187–192

```
189 Объявляет — FNetStatsContext* Context = new FNetStatsContext;
190 Вызывает UpdateContext(*Context)
191 Возвращает Context
```

<a id="sym-1492879"></a>

## UE::Net::Private::FNetTypeStats::CreateChildNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 194 · function

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::CreateChildNetStatsContext()
```

AST · строки 194–208

```
196 Вызывает IRIS_PROFILER_SCOPE(FNetTypeStats_CreateChildNetStatsContext)
198 Объявляет — UE::TScopeLock Lock(ChildStatsContextCS);
201 Объявляет — FNetStatsContext* NewChildStatsContext = new FNetStatsContext;
202 Вызывает NewChildStatsContext->ResetStats(TypeStatsNames.Num())
203 Записывает в NewChildStatsContext->NetRefHandleManager значение ParentStatsContext->NetRefHandleManager
204 Записывает в NewChildStatsContext->bShouldIncludeSubObjectWithRoot значение bCVARShouldIncludeSubObjectWithRoot
206 Вызывает ChildStatsContext.Add(NewChildStatsContext)
207 Возвращает NewChildStatsContext
```

<a id="sym-1492880"></a>

## UE::Net::Private::FNetTypeStats::AcquireChildNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 210 · function

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::AcquireChildNetStatsContext()
```

AST · строки 210–232

```
212 Объявляет — UE::TScopeLock Lock(ChildStatsContextCS);
214 Перебор — for (FNetStatsContext* StatsContext : ChildStatsContext)
216   Если (StatsContext->CanAcquire())
218     Вызывает StatsContext->Acquire()
219     Возвращает StatsContext
224 Вызывает ensureMsgf(false, TEXT("Too many tasks accessing ChildNetStatsContext, creating a new one. This may cause unexpected memory usage. Current count: %i"), ChildStatsContext.Num())
225 Объявляет — FNetStatsContext* NewContext = CreateChildNetStatsContext();
226 Если (ensure(NewContext))
228   Вызывает NewContext->Acquire()
231 Возвращает NewContext
```

<a id="sym-1492881"></a>

## UE::Net::Private::FNetTypeStats::ReleaseChildNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 234 · function

```
void UE::Net::Private::FNetTypeStats::ReleaseChildNetStatsContext(FNetStatsContext * StatsContext)
```

AST · строки 234–242

```
236 Если (ensureMsgf(StatsContext, TEXT("ReleaseChildNetStatsContext was passed a null StatsContext. Possibility of net stats data being lost.")))
238   Объявляет — UE::TScopeLock Lock(ChildStatsContextCS);
239   Вызывает check(!StatsContext->CanAcquire())
240   Вызывает StatsContext->Release()
```

<a id="sym-1492882"></a>

## UE::Net::Private::FNetTypeStats::CleanupChildNetStatsContexts

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 244 · function

```
void UE::Net::Private::FNetTypeStats::CleanupChildNetStatsContexts()
```

AST · строки 244–251

```
246 Цикл — for (int32 i = 0; i < ChildStatsContext.Num(); i++)
248   Операция — delete ChildStatsContext[i]
250 Вызывает ChildStatsContext.Empty()
```

<a id="sym-1492883"></a>

## UE::Net::Private::FNetTypeStats::AccumulateChildrenToParent

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 253 · function

```
void UE::Net::Private::FNetTypeStats::AccumulateChildrenToParent()
```

AST · строки 253–267

```
255 Вызывает IRIS_PROFILER_SCOPE(FNetTypeStats_AccumulateChildrenToParent)
257 Вызывает checkf(!bIsInParallelPhase, TEXT("Trying to expand Accumulate ChildStatsContexts from within a parallel phase. This is not supported as this expects ChildStatsContexts to remain constant."))
259 Цикл — for(TArray<FNetStatsContext*>::TIterator It = ChildStatsContext.CreateIterator(); It; ++It)
261   Объявляет — FNetStatsContext* StatsContext = *It;
262   Если (ensure(StatsContext))
264     Вызывает Accumulate(*StatsContext)
```

<a id="sym-1492884"></a>

## UE::Net::Private::FNetTypeStats::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 269 · function

```
void UE::Net::Private::FNetTypeStats::Accumulate(FNetStatsContext & Context)
```

AST · строки 269–293

```
271 Вызывает IRIS_PROFILER_SCOPE(FNetTypeStats_Accumulate)
274 Если (&Context == ParentStatsContext)
276   Завершает вызов без значения
279 Если (!ensureMsgf(Context.TypeStatsData.Num() <= TypeStatsNames.Num(), TEXT("Invalid Context")))
281   Завершает вызов без значения
285 Объявляет — const FNetTypeStatsData* Src = Context.TypeStatsData.GetData();
286 Объявляет — FNetTypeStatsData* Dst = ParentStatsContext->TypeStatsData.GetData();
287 Цикл — for (int32 StatsIndex = 0, EndIndex = FMath::Min(Context.TypeStatsData.Num(), ParentStatsContext->TypeStatsData.Num()); StatsIndex < EndIndex; ++StatsIndex)
289   Вызывает Dst[StatsIndex].Accumulate(Src[StatsIndex])
292 Вызывает Context.ResetStats(TypeStatsNames.Num())
```

<a id="sym-1492885"></a>

## UE::Net::Private::FNetTypeStats::ReportCSVStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 299 · function

```
void UE::Net::Private::FNetTypeStats::ReportCSVStats()
```

AST · строки 299–352

```
301 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
303   Объявляет — FCsvProfiler* Profiler = FCsvProfiler::Get();
304   Записывает в bIsEnabled значение Profiler->IsCapturing()
306   Если (bIsEnabled)
308     Вызывает IRIS_PROFILER_SCOPE(FNetTypeStats_ReportCSVStats)
311     Вызывает AccumulateChildrenToParent()
314     Объявляет — FNetTypeStatsData* TypeStatsDatas = ParentStatsContext->TypeStatsData.GetData();
315     Цикл — for (int32 StatsIndex = 0; StatsIndex < TypeStatsNames.Num(); ++StatsIndex)
317       Объявляет — const FName StatsName = TypeStatsNames[StatsIndex];
318       Объявляет — FNetTypeStatsData& TypeStatsData = TypeStatsDatas[StatsIndex];
321       Вызывает UE_NET_STATS_RECORD_TYPESTATS_TIME(StatsName, PreUpdate, TypeStatsData)
322       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, PreUpdate, TypeStatsData)
324       Вызывает UE_NET_STATS_RECORD_TYPESTATS_TIME(StatsName, Poll, TypeStatsData)
325       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, Poll, TypeStatsData)
327       Вызывает UE_NET_STATS_RECORD_TYPESTATS_TIME(StatsName, PollWaste, TypeStatsData)
328       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, PollWaste, TypeStatsData)
330       Вызывает UE_NET_STATS_RECORD_TYPESTATS_TIME(StatsName, Quantize, TypeStatsData)
331       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, Quantize, TypeStatsData)
333       Вызывает UE_NET_STATS_RECORD_TYPESTATS_TIME(StatsName, Write, TypeStatsData)
334       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, Write, TypeStatsData)
335       Вызывает UE_NET_STATS_RECORD_TYPESTATS_BITS(StatsName, Write, TypeStatsData)
337       Вызывает UE_NET_STATS_RECORD_TYPESTATS_TIME(StatsName, WriteWaste, TypeStatsData)
338       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, WriteWaste, TypeStatsData)
339       Вызывает UE_NET_STATS_RECORD_TYPESTATS_BITS(StatsName, WriteWaste, TypeStatsData)
341       Вызывает UE_NET_STATS_RECORD_TYPESTATS_BITS(StatsName, WriteCreationInfo, TypeStatsData)
342       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, WriteCreationInfo, TypeStatsData)
344       Вызывает UE_NET_STATS_RECORD_TYPESTATS_COUNT(StatsName, WriteExports, TypeStatsData)
347       Вызывает TypeStatsData.Reset()
```

<a id="sym-1492886"></a>

## UE::Net::Private::FReplicationStats::ReportCSVStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.cpp, строка 358 · function

```
void UE::Net::Private::FReplicationStats::ReportCSVStats()
```

AST · строки 358–381

```
360 Ветка препроцессора — #if UE_NET_IRIS_CSV_STATS
361   Если (SampleCount)
363     Объявляет — const double SampleCountDbl = float(SampleCount);
364     Вызывает CSV_CUSTOM_STAT(Iris, AvgPendingObjectCount, double(PendingObjectCount) / SampleCountDbl, ECsvCustomStatOp::Set)
365     Вызывает CSV_CUSTOM_STAT(Iris, AvgPendingDependentObjectCount, double(PendingDependentObjectCount) / SampleCountDbl, ECsvCustomStatOp::Set)
366     Вызывает CSV_CUSTOM_STAT(Iris, AvgHugeObjectSendQueue, double(HugeObjectSendQueue) / SampleCountDbl, ECsvCustomStatOp::Set)
367     Вызывает CSV_CUSTOM_STAT(Iris, MaxPendingObjectCount, int32(MaxPendingObjectCount), ECsvCustomStatOp::Set)
368     Вызывает CSV_CUSTOM_STAT(Iris, MaxPendingDependentObjectCount, int32(MaxPendingDependentObjectCount), ECsvCustomStatOp::Set)
369     Вызывает CSV_CUSTOM_STAT(Iris, MaxHugeObjectSendQueue, int32(MaxHugeObjectSendQueue), ECsvCustomStatOp::Set)
371   Иначе
373     Вызывает CSV_CUSTOM_STAT(Iris, AvgPendingObjectCount, double(0), ECsvCustomStatOp::Set)
374     Вызывает CSV_CUSTOM_STAT(Iris, AvgPendingDependentObjectCount, double(0), ECsvCustomStatOp::Set)
375     Вызывает CSV_CUSTOM_STAT(Iris, AvgHugeObjectSendQueue, double(0), ECsvCustomStatOp::Set)
376     Вызывает CSV_CUSTOM_STAT(Iris, MaxPendingObjectCount, int32(0), ECsvCustomStatOp::Set)
377     Вызывает CSV_CUSTOM_STAT(Iris, MaxPendingDependentObjectCount, int32(0), ECsvCustomStatOp::Set)
378     Вызывает CSV_CUSTOM_STAT(Iris, MaxHugeObjectSendQueue, int32(0), ECsvCustomStatOp::Set)
```

<a id="sym-1492887"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetStats,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1492888"></a>

## UE::Net::Private::FNetSendStats::FNetSendStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 30 · prototype

```
UE::Net::Private::FNetSendStats::FNetSendStats()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1492889"></a>

## UE::Net::Private::FNetSendStats::FNetSendStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 31 · prototype

```
UE::Net::Private::FNetSendStats::FNetSendStats(const FNetSendStats &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492890"></a>

## UE::Net::Private::FNetSendStats::operator =

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 32 · prototype

```
FNetSendStats & UE::Net::Private::FNetSendStats::operator =(const FNetSendStats &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492891"></a>

## UE::Net::Private::FNetSendStats::SetNumberOfRootObjectsScheduledForReplication

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 35 · prototype

```
void UE::Net::Private::FNetSendStats::SetNumberOfRootObjectsScheduledForReplication(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492906)

Комментарий исходника

```
Set number of objects scheduled for replication.
```

<a id="sym-1492892"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedRootObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 38 · prototype

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedRootObjects(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492907)

Комментарий исходника

```
Add number of replicated root objects.
```

<a id="sym-1492893"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 41 · prototype

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjects(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492908)

Комментарий исходника

```
Add number of replicated objects, including subobjects.
```

<a id="sym-1492894"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedDestructionInfos

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 44 · prototype

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedDestructionInfos(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492911)

Комментарий исходника

```
Add number of replicated destruction infos.
```

<a id="sym-1492895"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfDeltaCompressedReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 47 · prototype

```
void UE::Net::Private::FNetSendStats::AddNumberOfDeltaCompressedReplicatedObjects(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492909)

Комментарий исходника

```
Add number of replicated objects, including subobjects, using delta compression.
```

<a id="sym-1492896"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjectStatesMaskedOut

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 50 · prototype

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjectStatesMaskedOut(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492910)

Комментарий исходника

```
Add number of replicated object states masked out such that no state is replicated for the object. The object may still replicate attachments.
```

<a id="sym-1492897"></a>

## UE::Net::Private::FNetSendStats::GetNumberOfReplicatedRootObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 53 · prototype

```
uint32 UE::Net::Private::FNetSendStats::GetNumberOfReplicatedRootObjects() const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492912)

Комментарий исходника

```
Get the number of replicated root objects.
```

<a id="sym-1492898"></a>

## UE::Net::Private::FNetSendStats::GetNumberOfReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 56 · prototype

```
uint32 UE::Net::Private::FNetSendStats::GetNumberOfReplicatedObjects() const
```

[Разбор связанной реализации](symbols-1493.md#sym-1492913)

Комментарий исходника

```
Get the number of replicated objects, including subobjects.
```

<a id="sym-1492899"></a>

## UE::Net::Private::FNetSendStats::SetNumberOfActiveHugeObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 59 · prototype

```
void UE::Net::Private::FNetSendStats::SetNumberOfActiveHugeObjects(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492914)

Комментарий исходника

```
Set the number of huge objects in sending or waiting to be acked.
```

<a id="sym-1492900"></a>

## UE::Net::Private::FNetSendStats::AddHugeObjectWaitingTime

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 62 · prototype

```
void UE::Net::Private::FNetSendStats::AddHugeObjectWaitingTime(double Seconds)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492915)

Комментарий исходника

```
Add time in seconds waiting for completely sent huge object to be acked.
```

<a id="sym-1492901"></a>

## UE::Net::Private::FNetSendStats::AddHugeObjectStallTime

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 65 · prototype

```
void UE::Net::Private::FNetSendStats::AddHugeObjectStallTime(double Seconds)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492916)

Комментарий исходника

```
Add time in seconds waiting to be able to continue sending huge object.
```

<a id="sym-1492902"></a>

## UE::Net::Private::FNetSendStats::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 68 · prototype

```
void UE::Net::Private::FNetSendStats::Accumulate(const FNetSendStats & Stats)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492866)

Комментарий исходника

```
Add stats from another instance.
```

<a id="sym-1492903"></a>

## UE::Net::Private::FNetSendStats::Reset

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 71 · prototype

```
void UE::Net::Private::FNetSendStats::Reset()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492867)

Комментарий исходника

```
Reset stats.
```

<a id="sym-1492904"></a>

## UE::Net::Private::FNetSendStats::ReportCsvStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 74 · prototype

```
void UE::Net::Private::FNetSendStats::ReportCsvStats()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492868)

Комментарий исходника

```
Report the stats to the CSV profiler. Does nothing if CSV profiler support is compiled out.
```

<a id="sym-1492905"></a>

## UE::Net::Private::FNetSendStats::SetNumberOfReplicatingConnections

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 77 · prototype

```
void UE::Net::Private::FNetSendStats::SetNumberOfReplicatingConnections(uint32 Count)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492917)

Комментарий исходника

```
Set number of replicating connections.
```

<a id="sym-1492906"></a>

## UE::Net::Private::FNetSendStats::SetNumberOfRootObjectsScheduledForReplication

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 102 · function

```
void UE::Net::Private::FNetSendStats::SetNumberOfRootObjectsScheduledForReplication(uint32 Count)
```

Выполняет присваивание Stats.ScheduledForReplicationRootObjectCount из Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в Stats.ScheduledForReplicationRootObjectCount значение Count
```

<a id="sym-1492907"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedRootObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 107 · function

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedRootObjects(uint32 Count)
```

AST · строки 107–110

```
109 Обновляет Stats.ReplicatedRootObjectCount операцией += с Count
```

<a id="sym-1492908"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 112 · function

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjects(uint32 Count)
```

AST · строки 112–115

```
114 Обновляет Stats.ReplicatedObjectCount операцией += с Count
```

<a id="sym-1492909"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfDeltaCompressedReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 117 · function

```
void UE::Net::Private::FNetSendStats::AddNumberOfDeltaCompressedReplicatedObjects(uint32 Count)
```

AST · строки 117–120

```
119 Обновляет Stats.DeltaCompressedObjectCount операцией += с Count
```

<a id="sym-1492910"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjectStatesMaskedOut

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 122 · function

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedObjectStatesMaskedOut(uint32 Count)
```

AST · строки 122–125

```
124 Обновляет Stats.ReplicatedObjectStatesMaskedOut операцией += с Count
```

<a id="sym-1492911"></a>

## UE::Net::Private::FNetSendStats::AddNumberOfReplicatedDestructionInfos

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 127 · function

```
void UE::Net::Private::FNetSendStats::AddNumberOfReplicatedDestructionInfos(uint32 Count)
```

AST · строки 127–130

```
129 Обновляет Stats.ReplicatedDestructionInfoCount операцией += с Count
```

<a id="sym-1492912"></a>

## UE::Net::Private::FNetSendStats::GetNumberOfReplicatedRootObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 132 · function

```
uint32 UE::Net::Private::FNetSendStats::GetNumberOfReplicatedRootObjects() const
```

AST · строки 132–135

```
134 Возвращает Stats.ReplicatedRootObjectCount
```

<a id="sym-1492913"></a>

## UE::Net::Private::FNetSendStats::GetNumberOfReplicatedObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 137 · function

```
uint32 UE::Net::Private::FNetSendStats::GetNumberOfReplicatedObjects() const
```

AST · строки 137–140

```
139 Возвращает Stats.ReplicatedObjectCount
```

<a id="sym-1492914"></a>

## UE::Net::Private::FNetSendStats::SetNumberOfActiveHugeObjects

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 142 · function

```
void UE::Net::Private::FNetSendStats::SetNumberOfActiveHugeObjects(uint32 Count)
```

AST · строки 142–145

```
144 Записывает в Stats.ActiveHugeObjectCount значение static_cast<int32>(Count)
```

<a id="sym-1492915"></a>

## UE::Net::Private::FNetSendStats::AddHugeObjectWaitingTime

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 147 · function

```
void UE::Net::Private::FNetSendStats::AddHugeObjectWaitingTime(double Seconds)
```

AST · строки 147–151

```
149 Операция — ++Stats.HugeObjectsWaitingForAckCount
150 Обновляет Stats.HugeObjectWaitingForAckTimeInSeconds операцией += с Seconds
```

<a id="sym-1492916"></a>

## UE::Net::Private::FNetSendStats::AddHugeObjectStallTime

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 153 · function

```
void UE::Net::Private::FNetSendStats::AddHugeObjectStallTime(double Seconds)
```

AST · строки 153–157

```
155 Операция — ++Stats.HugeObjectsStallingCount
156 Обновляет Stats.HugeObjectStallingTimeInSeconds операцией += с Seconds
```

<a id="sym-1492917"></a>

## UE::Net::Private::FNetSendStats::SetNumberOfReplicatingConnections

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 159 · function

```
void UE::Net::Private::FNetSendStats::SetNumberOfReplicatingConnections(uint32 Count)
```

Выполняет присваивание Stats.ReplicatingConnectionCount из Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в Stats.ReplicatingConnectionCount значение Count
```

<a id="sym-1492918"></a>

## UE::Net::Private::FNetTypeStats::FNetTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 182 · prototype

```
UE::Net::Private::FNetTypeStats::FNetTypeStats()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492871)

<a id="sym-1492919"></a>

## UE::Net::Private::FNetTypeStats::FNetTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 183 · prototype

```
UE::Net::Private::FNetTypeStats::FNetTypeStats(const FNetTypeStats &)
```

Явное объявление · строки 183–183

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492920"></a>

## UE::Net::Private::FNetTypeStats::operator =

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 184 · prototype

```
FNetTypeStats & UE::Net::Private::FNetTypeStats::operator =(const FNetTypeStats &)
```

Явное объявление · строки 184–184

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492921"></a>

## UE::Net::Private::FNetTypeStats::~FNetTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 185 · prototype

```
UE::Net::Private::FNetTypeStats::~FNetTypeStats()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492872)

<a id="sym-1492922"></a>

## UE::Net::Private::FNetTypeStats::Init

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 187 · prototype

```
void UE::Net::Private::FNetTypeStats::Init(FInitParams & InitParams)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492873)

<a id="sym-1492923"></a>

## UE::Net::Private::FNetTypeStats::PreUpdateSetup

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 190 · prototype

```
void UE::Net::Private::FNetTypeStats::PreUpdateSetup()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492874)

Комментарий исходника

```
Called once a frame before stats collection starts in order to set up ChildStatsContexts
```

<a id="sym-1492924"></a>

## UE::Net::Private::FNetTypeStats::ResetStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 193 · prototype

```
void UE::Net::Private::FNetTypeStats::ResetStats()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492875)

Комментарий исходника

```
Reset stats
```

<a id="sym-1492925"></a>

## UE::Net::Private::FNetTypeStats::GetOrCreateTypeStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 196 · prototype

```
int32 UE::Net::Private::FNetTypeStats::GetOrCreateTypeStats(FName Name)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492876)

Комментарий исходника

```
Returns the TypeStatIndex associated with the Name or creates a new one if it does not exist
```

<a id="sym-1492926"></a>

## UE::Net::Private::FNetTypeStats::GetNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 199 · function

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::GetNetStatsContext()
```

AST · строки 199–199

```
199 Вызывает ensure(!bIsInParallelPhase)
199 Возвращает IsEnabled() ? ParentStatsContext : nullptr
```

<a id="sym-1492927"></a>

## UE::Net::Private::FNetTypeStats::IsEnabled

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 202 · function

```
bool UE::Net::Private::FNetTypeStats::IsEnabled() const
```

AST · строки 202–202

```
202 Возвращает bIsEnabled
```

<a id="sym-1492928"></a>

## UE::Net::Private::FNetTypeStats::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 205 · prototype

```
void UE::Net::Private::FNetTypeStats::Accumulate(FNetStatsContext & Context)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492884)

Комментарий исходника

```
Accumulate stats from context to main context
```

<a id="sym-1492929"></a>

## UE::Net::Private::FNetTypeStats::ReportCSVStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 208 · prototype

```
void UE::Net::Private::FNetTypeStats::ReportCSVStats()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492885)

Комментарий исходника

```
ReportCSVStats and reset context
```

<a id="sym-1492930"></a>

## UE::Net::Private::FNetTypeStats::CleanupChildNetStatsContexts

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 211 · prototype

```
void UE::Net::Private::FNetTypeStats::CleanupChildNetStatsContexts()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492882)

Комментарий исходника

```
Wipes the Child NetStatsContext Map, ready for the next frame
```

<a id="sym-1492931"></a>

## UE::Net::Private::FNetTypeStats::AccumulateChildrenToParent

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 214 · prototype

```
void UE::Net::Private::FNetTypeStats::AccumulateChildrenToParent()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492883)

Комментарий исходника

```
For each Child NetStatsContext, accumulate its values into the Parent NetStatsContext
```

<a id="sym-1492932"></a>

## UE::Net::Private::FNetTypeStats::AcquireChildNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 217 · prototype

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::AcquireChildNetStatsContext()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492880)

Комментарий исходника

```
Returns the next available ChildNetStatsContext which isn't being used by another task. (Thread-safe)
```

<a id="sym-1492933"></a>

## UE::Net::Private::FNetTypeStats::ReleaseChildNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 220 · prototype

```
void UE::Net::Private::FNetTypeStats::ReleaseChildNetStatsContext(FNetStatsContext * StatsContext)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492881)

Комментарий исходника

```
Relinquishes a ChildNetStatsContext so it can be used by another task. (Thread-safe)
```

<a id="sym-1492934"></a>

## UE::Net::Private::FNetTypeStats::SetIsInParallelPhase

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 223 · function

```
void UE::Net::Private::FNetTypeStats::SetIsInParallelPhase(const bool InParallelPhase)
```

Выполняет присваивание bIsInParallelPhase из InParallelPhase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в bIsInParallelPhase значение InParallelPhase
```

<a id="sym-1492935"></a>

## UE::Net::Private::FNetTypeStats::CreateNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 226 · prototype

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::CreateNetStatsContext()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492878)

<a id="sym-1492936"></a>

## UE::Net::Private::FNetTypeStats::CreateChildNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 229 · prototype

```
FNetStatsContext * UE::Net::Private::FNetTypeStats::CreateChildNetStatsContext()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492879)

Комментарий исходника

```
Creates a new FNetStatsContext and adds it to ChildStatsContext
```

<a id="sym-1492937"></a>

## UE::Net::Private::FNetTypeStats::UpdateContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 231 · prototype

```
void UE::Net::Private::FNetTypeStats::UpdateContext(FNetStatsContext & Context)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492877)

<a id="sym-1492938"></a>

## UE::Net::Private::FReplicationStats::ReportCSVStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 250 · prototype

```
void UE::Net::Private::FReplicationStats::ReportCSVStats()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492886)

Комментарий исходника

```
Report the stats to the CSV profiler. Does nothing if CSV profiler support is compiled out.
```

<a id="sym-1492939"></a>

## UE::Net::Private::FReplicationStats::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStats.h, строка 252 · function

```
void UE::Net::Private::FReplicationStats::Accumulate(const FReplicationStats & Stats)
```

AST · строки 252–261

```
254 Обновляет PendingObjectCount операцией += с Stats.PendingObjectCount
255 Обновляет PendingDependentObjectCount операцией += с Stats.PendingDependentObjectCount
256 Обновляет HugeObjectSendQueue операцией += с Stats.HugeObjectSendQueue
257 Записывает в MaxPendingObjectCount значение FMath::Max(MaxPendingObjectCount, Stats.MaxPendingObjectCount)
258 Записывает в MaxPendingDependentObjectCount значение FMath::Max(MaxPendingDependentObjectCount, Stats.MaxPendingDependentObjectCount)
259 Записывает в MaxHugeObjectSendQueue значение FMath::Max(MaxHugeObjectSendQueue, Stats.MaxHugeObjectSendQueue)
260 Обновляет SampleCount операцией += с Stats.SampleCount
```

<a id="sym-1492940"></a>

## UE::Net::Private::FNetTypeStatsData::FStatsValue::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 32 · function

```
void UE::Net::Private::FNetTypeStatsData::FStatsValue::Accumulate(const FStatsValue & Other)
```

AST · строки 32–37

```
34 Обновляет Time операцией += с Other.Time
35 Обновляет Bits операцией += с Other.Bits
36 Обновляет Count операцией += с Other.Count
```

<a id="sym-1492941"></a>

## UE::Net::Private::FNetTypeStatsData::Reset

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 44 · function

```
void UE::Net::Private::FNetTypeStatsData::Reset()
```

AST · строки 44–47

```
46 Записывает в *this значение FNetTypeStatsData()
```

<a id="sym-1492942"></a>

## UE::Net::Private::FNetTypeStatsData::Accumulate

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 50 · function

```
void UE::Net::Private::FNetTypeStatsData::Accumulate(const FNetTypeStatsData & Other)
```

AST · строки 50–56

```
52 Цикл — for (int32 Index = 0; Index < EStatsIndex::Count; ++Index)
54   Вызывает Values[Index].Accumulate(Other.Values[Index])
```

<a id="sym-1492943"></a>

## UE::Net::Private::FNetStatsContext::FNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 64 · prototype

```
UE::Net::Private::FNetStatsContext::FNetStatsContext()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492869)

<a id="sym-1492944"></a>

## UE::Net::Private::FNetStatsContext::~FNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 65 · prototype

```
UE::Net::Private::FNetStatsContext::~FNetStatsContext()
```

[Разбор связанной реализации](symbols-1493.md#sym-1492870)

<a id="sym-1492945"></a>

## UE::Net::Private::FNetStatsContext::FNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 66 · prototype

```
UE::Net::Private::FNetStatsContext::FNetStatsContext(const FNetStatsContext &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1492946"></a>

## UE::Net::Private::FNetStatsContext::operator =

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 67 · prototype

```
FNetStatsContext & UE::Net::Private::FNetStatsContext::operator =(const FNetStatsContext &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1492947"></a>

## UE::Net::Private::FNetStatsContext::ResetStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 69 · prototype

```
void UE::Net::Private::FNetStatsContext::ResetStats(int32 NumTypeStats)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492959)

<a id="sym-1492948"></a>

## UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 74 · prototype

```
FNetTypeStatsData & UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject(FNetStatsContext & Context,FInternalNetRefIndex InternalIndex,uint32 & OutUpdateCount)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492958)

Комментарий исходника

```
Helper to lookup TypeStatsIndex from object, we currently store the NetTypeStatsIndex in the ReplicationProtocol but nothing prevents us from storing it elsewhere
Depending on config subobjects report their stats with the root, for those cases we do not bump the count of root objects.
returns the FNetTypeStatsData associated with the protocol used by the object references by the InternalIndex
```

<a id="sym-1492949"></a>

## UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 75 · prototype

```
FNetTypeStatsData & UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject(FNetStatsContext & Context,FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492957)

<a id="sym-1492950"></a>

## UE::Net::Private::FNetStatsContext::GetTypeStatsData

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 76 · prototype

```
FNetTypeStatsData & UE::Net::Private::FNetStatsContext::GetTypeStatsData(FNetStatsContext & Context,const FNetRefHandleManager::FReplicatedObjectData & ObjectData,bool bTreatAsRoot)
```

[Разбор связанной реализации](symbols-1493.md#sym-1492956)

<a id="sym-1492951"></a>

## UE::Net::Private::FNetStatsContext::CanAcquire

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 78 · function

```
bool UE::Net::Private::FNetStatsContext::CanAcquire() const
```

Возвращает результат применения оператора ! к bIsAcquiredByTask.

AST · строки 78–81

```
80 Возвращает !bIsAcquiredByTask
```

<a id="sym-1492952"></a>

## UE::Net::Private::FNetStatsContext::Acquire

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 84 · function

```
void UE::Net::Private::FNetStatsContext::Acquire()
```

AST · строки 84–88

```
86 Вызывает check(!bIsAcquiredByTask)
87 Записывает в bIsAcquiredByTask значение true
```

<a id="sym-1492953"></a>

## UE::Net::Private::FNetStatsContext::Release

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 89 · function

```
void UE::Net::Private::FNetStatsContext::Release()
```

AST · строки 89–93

```
91 Вызывает check(bIsAcquiredByTask)
92 Записывает в bIsAcquiredByTask значение false
```

<a id="sym-1492954"></a>

## UE::Net::Private::FNetStatsTimer::FNetStatsTimer

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 107 · function

```
UE::Net::Private::FNetStatsTimer::FNetStatsTimer(FNetStatsContext * InStatsContext)
```

AST · строки 107–111

```
108 Инициализирует — : FNetTimer(InStatsContext != nullptr) , NetStatsContext(InStatsContext)
110 Пустое тело функции.
```

<a id="sym-1492955"></a>

## UE::Net::Private::FNetStatsTimer::GetNetStatsContext

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 114 · function

```
FNetStatsContext * UE::Net::Private::FNetStatsTimer::GetNetStatsContext() const
```

AST · строки 114–114

```
114 Возвращает NetStatsContext
```

<a id="sym-1492956"></a>

## UE::Net::Private::FNetStatsContext::GetTypeStatsData

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 120 · function

```
FNetTypeStatsData & UE::Net::Private::FNetStatsContext::GetTypeStatsData(FNetStatsContext & Context,const FNetRefHandleManager::FReplicatedObjectData & ObjectData,bool bTreatAsRoot)
```

Границы Ctags · строки 120–134

```
122 Объявляет — int32 TypeStatsIndex = FNetTypeStats::DefaultTypeStatsIndex;
123 Если (bTreatAsRoot)
125   Записывает в TypeStatsIndex значение ObjectData.Protocol ? ObjectData.Protocol->TypeStatsIndex : FNetTypeStats::OOBChannelTypeStatsIndex
127 Иначе
129   Объявляет — const FNetRefHandleManager::FReplicatedObjectData& RootObjectData = Context.NetRefHandleManager->GetReplicatedObjectDataNoCheck(ObjectData.SubObjectRootIndex);
130   Записывает в TypeStatsIndex значение RootObjectData.Protocol ? RootObjectData.Protocol->TypeStatsIndex : FNetTypeStats::OOBChannelTypeStatsIndex
133 Возвращает Context.TypeStatsData[TypeStatsIndex]
```

<a id="sym-1492957"></a>

## UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 136 · function

```
FNetTypeStatsData & UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject(FNetStatsContext & Context,FInternalNetRefIndex InternalIndex)
```

Границы Ctags · строки 136–141

```
138 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = Context.NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalIndex);
139 Объявляет — const bool bTreatAsRoot = !Context.bShouldIncludeSubObjectWithRoot || !ObjectData.IsSubObject();
140 Возвращает GetTypeStatsData(Context, ObjectData, bTreatAsRoot)
```

<a id="sym-1492958"></a>

## UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 144 · function

```
FNetTypeStatsData & UE::Net::Private::FNetStatsContext::GetTypeStatsDataForObject(FNetStatsContext & Context,FInternalNetRefIndex InternalIndex,uint32 & OutUpdateCount)
```

Границы Ctags · строки 144–150

```
146 Объявляет — const FNetRefHandleManager::FReplicatedObjectData& ObjectData = Context.NetRefHandleManager->GetReplicatedObjectDataNoCheck(InternalIndex);
147 Объявляет — const bool bTreatAsRoot = !Context.bShouldIncludeSubObjectWithRoot || !ObjectData.IsSubObject();
148 Записывает в OutUpdateCount значение bTreatAsRoot ? 1U : 0U
149 Возвращает GetTypeStatsData(Context, ObjectData, bTreatAsRoot)
```

<a id="sym-1492959"></a>

## UE::Net::Private::FNetStatsContext::ResetStats

Source/Runtime/Net/Iris/Private/Iris/Stats/NetStatsContext.h, строка 153 · function

```
void UE::Net::Private::FNetStatsContext::ResetStats(int32 NumTypeStats)
```

AST · строки 153–160

```
155 Вызывает TypeStatsData.SetNum(NumTypeStats)
156 Перебор — for (FNetTypeStatsData& TypeStats : TypeStatsData)
158   Вызывает TypeStats.Reset()
```

<a id="sym-1492960"></a>

## UE::Net::FIrisDynamicConfig::RegisterDynamicConfig

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 21 · prototype

```
void UE::Net::FIrisDynamicConfig::RegisterDynamicConfig(FName UniqueConfigName,const FString & FilePath)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488105)

Комментарий исходника

```
Register an Iris config file for dynamically loaded or activated executable code. Make sure to use a unique name so that the config can be unloaded properly. Config must be unregistered via UnregisterDynamicConfig except during app shutdown.
```

<a id="sym-1492961"></a>

## UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 24 · prototype

```
void UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,const FString & ConfigContents)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488106)

Комментарий исходника

```
Register an Iris config buffer for dynamically loaded or activated executable code. Make sure to use a unique name and virtual file path so that the config can be unloaded properly. Config must be unregistered via UnregisterDynamicConfig except during app shutdown.
```

<a id="sym-1492962"></a>

## UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 27 · prototype

```
void UE::Net::FIrisDynamicConfig::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,FUtf8StringView ConfigContents)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488107)

Комментарий исходника

```
Register an Iris config buffer for dynamically loaded or activated executable code. Make sure to use a unique name and virtual file path so that the config can be unloaded properly. The contents will be converted to an FString internally. Config must be unregistered via UnregisterDynamicConfig except during app shutdown.
```

<a id="sym-1492963"></a>

## UE::Net::FIrisDynamicConfig::UnregisterDynamicConfig

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 30 · prototype

```
void UE::Net::FIrisDynamicConfig::UnregisterDynamicConfig(FName UniqueConfigName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488108)

Комментарий исходника

```
Unregister the config file or buffer associated with the name.
```

<a id="sym-1492964"></a>

## UE::Net::FIrisDynamicConfig::OnIrisDynamicConfigChange

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 34 · prototype

```
FOnIrisDynamicConfigChange::RegistrationType & UE::Net::FIrisDynamicConfig::OnIrisDynamicConfigChange()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488109)

Комментарий исходника

```
Dynamic config loaded/unloaded delegate registration/unregistration
```

<a id="sym-1492965"></a>

## UE::Net::FIrisDynamicConfig::GetSection

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 37 · prototype

```
void UE::Net::FIrisDynamicConfig::GetSection(const TCHAR * SectionName,TArray<FString> & OutKeyValuePairs)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488110)

Комментарий исходника

```
Retrieve the contents for a config section.
```

<a id="sym-1492966"></a>

## UE::Net::FIrisDynamicConfig::GetArray

Source/Runtime/Net/Iris/Public/Iris/Config/IrisDynamicConfig.h, строка 40 · prototype

```
void UE::Net::FIrisDynamicConfig::GetArray(const TCHAR * SectionName,const TCHAR * ArrayName,TArray<FString> & OutValues)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488111)

Комментарий исходника

```
Retrieve the values for an array in a config section.
```

<a id="sym-1492967"></a>

## UE::Net::FScopedIrisDynamicConfig::~FScopedIrisDynamicConfig

Source/Runtime/Net/Iris/Public/Iris/Config/ScopedIrisDynamicConfig.h, строка 18 · function

```
UE::Net::FScopedIrisDynamicConfig::~FScopedIrisDynamicConfig()
```

Передаёт управление UnregisterAllDynamicConfigs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает UnregisterAllDynamicConfigs()
```

<a id="sym-1492968"></a>

## UE::Net::FScopedIrisDynamicConfig::RegisterDynamicConfig

Source/Runtime/Net/Iris/Public/Iris/Config/ScopedIrisDynamicConfig.h, строка 23 · function

```
void UE::Net::FScopedIrisDynamicConfig::RegisterDynamicConfig(FName UniqueConfigName,const FString & FilePath)
```

AST с фрагментами · строки 23–29

```
25 Вызывает RegisteredConfigs.Add(UniqueConfigName)
26 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FIrisDynamicConfig::RegisterDynamicConfig(UniqueConfigName, FilePath);
28 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1492969"></a>

## UE::Net::FScopedIrisDynamicConfig::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Public/Iris/Config/ScopedIrisDynamicConfig.h, строка 31 · function

```
void UE::Net::FScopedIrisDynamicConfig::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,const FString & ConfigContents)
```

AST с фрагментами · строки 31–37

```
33 Вызывает RegisteredConfigs.Add(UniqueConfigName)
34 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FIrisDynamicConfig::RegisterDynamicConfigBuffer(UniqueConfigName, VirtualFilePath, ConfigContents);
36 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1492970"></a>

## UE::Net::FScopedIrisDynamicConfig::RegisterDynamicConfigBuffer

Source/Runtime/Net/Iris/Public/Iris/Config/ScopedIrisDynamicConfig.h, строка 39 · function

```
void UE::Net::FScopedIrisDynamicConfig::RegisterDynamicConfigBuffer(FName UniqueConfigName,const FString & VirtualFilePath,FUtf8StringView ConfigContents)
```

AST с фрагментами · строки 39–45

```
41 Вызывает RegisteredConfigs.Add(UniqueConfigName)
42 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FIrisDynamicConfig::RegisterDynamicConfigBuffer(UniqueConfigName, VirtualFilePath, ConfigContents);
44 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1492971"></a>

## UE::Net::FScopedIrisDynamicConfig::UnregisterDynamicConfig

Source/Runtime/Net/Iris/Public/Iris/Config/ScopedIrisDynamicConfig.h, строка 47 · function

```
void UE::Net::FScopedIrisDynamicConfig::UnregisterDynamicConfig(FName UniqueConfigName)
```

AST с фрагментами · строки 47–53

```
49 Вызывает RegisteredConfigs.Remove(UniqueConfigName)
50 Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FIrisDynamicConfig::UnregisterDynamicConfig(UniqueConfigName);
52 Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
```

<a id="sym-1492972"></a>

## UE::Net::FScopedIrisDynamicConfig::UnregisterAllDynamicConfigs

Source/Runtime/Net/Iris/Public/Iris/Config/ScopedIrisDynamicConfig.h, строка 55 · function

```
void UE::Net::FScopedIrisDynamicConfig::UnregisterAllDynamicConfigs()
```

AST с фрагментами · строки 55–64

```
57 Перебор — for (FName ConfigName : RegisteredConfigs)
59   Объявляет — PRAGMA_DISABLE_EXPERIMENTAL_WARNINGS FIrisDynamicConfig::UnregisterDynamicConfig(ConfigName);
61   Операция — PRAGMA_ENABLE_EXPERIMENTAL_WARNINGS
63 Вызывает RegisteredConfigs.Empty()
```

<a id="sym-1492973"></a>

## UE::Net::GetBitsNeeded

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 31 · function

```
uint32 UE::Net::GetBitsNeeded(const T Value)
```

AST · строки 31–47

```
33 Операция — typedef typename TUnsignedIntType<sizeof(T)>::Type SmallUnsignedType;
45 Объявляет — const uint32 MassagedValue = uint32(SmallUnsignedType(T(Value ^ (Value >> (sizeof(T)*8 - 1U)))));
46 Возвращает 33U - static_cast<uint32>(FPlatformMath::CountLeadingZeros(MassagedValue))
```

<a id="sym-1492974"></a>

## UE::Net::GetBitsNeeded

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 50 · function

```
uint32 UE::Net::GetBitsNeeded(const T Value)
```

AST · строки 50–53

```
52 Возвращает 32U - static_cast<uint32>(FPlatformMath::CountLeadingZeros(uint32(Value)))
```

<a id="sym-1492975"></a>

## UE::Net::GetBitsNeeded

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 56 · function

```
uint32 UE::Net::GetBitsNeeded(const T Value)
```

AST · строки 56–60

```
58 Объявляет — const uint64 MassagedValue = uint64(Value ^ (Value >> 63U));
59 Возвращает 65U - static_cast<uint32>(FPlatformMath::CountLeadingZeros64(MassagedValue))
```

<a id="sym-1492976"></a>

## UE::Net::GetBitsNeeded

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 63 · function

```
uint32 UE::Net::GetBitsNeeded(const T Value)
```

AST · строки 63–66

```
65 Возвращает 64U - static_cast<uint32>(FPlatformMath::CountLeadingZeros64(Value))
```

<a id="sym-1492977"></a>

## UE::Net::GetBitsNeededForRange

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 78 · function

```
uint32 UE::Net::GetBitsNeededForRange(const T LowerBound,const T UpperBound)
```

AST · строки 78–83

```
80 Операция — using UnsignedType = typename TUnsignedIntType<sizeof(T)>::Type;
81 Объявляет — const uint32 Range = uint32(UnsignedType(UnsignedType(UpperBound) - UnsignedType(LowerBound)));
82 Возвращает 32U - static_cast<uint32>(FPlatformMath::CountLeadingZeros(Range))
```

<a id="sym-1492978"></a>

## UE::Net::GetBitsNeededForRange

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 86 · function

```
uint32 UE::Net::GetBitsNeededForRange(const T LowerBound,const T UpperBound)
```

AST · строки 86–90

```
88 Объявляет — const uint32 Range = uint32(UpperBound) - uint32(LowerBound);
89 Возвращает 32U - static_cast<uint32>(FPlatformMath::CountLeadingZeros(Range))
```

<a id="sym-1492979"></a>

## UE::Net::GetBitsNeededForRange

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 93 · function

```
uint32 UE::Net::GetBitsNeededForRange(const T LowerBound,const T UpperBound)
```

AST · строки 93–97

```
95 Объявляет — const uint64 Range = uint64(UpperBound) - uint64(LowerBound);
96 Возвращает 64U - static_cast<uint32>(FPlatformMath::CountLeadingZeros64(Range))
```

<a id="sym-1492980"></a>

## UE::Net::GetLeastSignificantBit

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 101 · function

```
T UE::Net::GetLeastSignificantBit(const T Value)
```

AST · строки 101–106

```
103 Операция — using SignedT = typename TSignedIntType<sizeof(T)>::Type;
104 Объявляет — const T LeastSignificantBit = Value & T(-SignedT(Value));
105 Возвращает LeastSignificantBit
```

<a id="sym-1492981"></a>

## UE::Net::LargestBitValueForBits

Source/Runtime/Net/Iris/Public/Iris/Core/BitTwiddling.h, строка 109 · function

```
uint64 UE::Net::LargestBitValueForBits(uint64 BitCount)
```

AST · строки 109–122

```
111 Если (BitCount == 0)
113   Возвращает 0ULL
116 Если (BitCount > 64)
118   Возвращает ~0ULL
121 Возвращает ~0ULL >> (64 - BitCount)
```

<a id="sym-1492982"></a>

## UE::Net::IrisDebugHelper::Init

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 26 · prototype

```
uint64 UE::Net::IrisDebugHelper::Init()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488136)

Комментарий исходника

```
Dummy methods binding pointers to external methods to avoid them from being stripped by compiler
```

<a id="sym-1492983"></a>

## UE::Net::IrisDebugHelper::BreakOnObjectName

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 29 · prototype

```
bool UE::Net::IrisDebugHelper::BreakOnObjectName(UObject * Object)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488122)

Комментарий исходника

```
Trigger a breakpoint and return true if the object contains the current debug name
```

<a id="sym-1492984"></a>

## UE::Net::IrisDebugHelper::BreakOnNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 32 · prototype

```
bool UE::Net::IrisDebugHelper::BreakOnNetRefHandle(FNetRefHandle NetRefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488124)

Комментарий исходника

```
Trigger a breakpoint and return true if the NetRefHandle is the current debug NetRefHandle
```

<a id="sym-1492985"></a>

## UE::Net::IrisDebugHelper::BreakOnRPCName

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 35 · prototype

```
bool UE::Net::IrisDebugHelper::BreakOnRPCName(FName RPCName)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488125)

Комментарий исходника

```
Trigger a breakpoint and return true if the name contains the debug RPC string
```

<a id="sym-1492986"></a>

## UE::Net::IrisDebugHelper::BreakOnInternalNetRefIndex

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 38 · prototype

```
bool UE::Net::IrisDebugHelper::BreakOnInternalNetRefIndex(UE::Net::FInternalNetRefIndex InternalIndex)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488126)

Комментарий исходника

```
Trigger a breakpoint and return true if the index is the current debug index
```

<a id="sym-1492987"></a>

## UE::Net::IrisDebugHelper::FilterDebuggedObject

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 41 · prototype

```
bool UE::Net::IrisDebugHelper::FilterDebuggedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488123)

Комментарий исходника

```
Returns true if the object name contains the current debug name, will return true if no debug name is set
```

<a id="sym-1492988"></a>

## UE::Net::IrisDebugHelper::GetDebugNetInternalIndex

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 44 · prototype

```
UE::Net::FInternalNetRefIndex UE::Net::IrisDebugHelper::GetDebugNetInternalIndex()
```

Комментарий исходника

```
Returns the internal index set via SetIrisDebugInternalIndex
```

<a id="sym-1492989"></a>

## UE::Net::IrisDebugHelper::GetDebugNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 47 · prototype

```
FNetRefHandle UE::Net::IrisDebugHelper::GetDebugNetRefHandle()
```

[Разбор связанной реализации](symbols-1489.md#sym-1488128)

Комментарий исходника

```
Returns the NetRefHandle set via SetIrisDebugNetRefHandle
```

<a id="sym-1492990"></a>

## UE::Net::IrisDebugHelper::NetObjectStateToString

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 50 · prototype

```
void UE::Net::IrisDebugHelper::NetObjectStateToString(FStringBuilderBase & StringBuilder,FNetRefHandle RefHandle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488137)

Комментарий исходника

```
Output state data to StringBuilder for the specified Handle
```

<a id="sym-1492991"></a>

## UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 53 · prototype

```
void UE::Net::IrisDebugHelper::NetObjectProtocolReferencesToString(FStringBuilderBase & StringBuilder,FReplicationProtocolIdentifier ProtocolId,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488145)

Комментарий исходника

```
Find all handles references registered for a protocol and output to StringBuilder
```

<a id="sym-1492992"></a>

## UE::Net::IrisDebugHelper::GetReplicationSystemForDebug

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 58 · prototype

```
UReplicationSystem * UE::Net::IrisDebugHelper::GetReplicationSystemForDebug(uint32 Id)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488135)

Комментарий исходника

```
Get the ReplicationSystem with the Id
```

<a id="sym-1492993"></a>

## UE::Net::IrisDebugHelper::DebugOutputNetObjectState

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 61 · prototype

```
void UE::Net::IrisDebugHelper::DebugOutputNetObjectState(uint64 NetRefHandleId,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488138)

Комментарий исходника

```
DebugOutputObject state for Handle specified by NetRefHandleId and ReplicationSystemId.
```

<a id="sym-1492994"></a>

## UE::Net::IrisDebugHelper::DebugNetObjectStateToString

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 68 · prototype

```
const TCHAR * UE::Net::IrisDebugHelper::DebugNetObjectStateToString(uint32 NetRefHandleId,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488139)

Комментарий исходника

```
$IRIS TODO: Make console command to log these for object X or class X
```

<a id="sym-1492995"></a>

## UE::Net::IrisDebugHelper::DebugOutputNetObjectProtocolReferences

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 71 · prototype

```
void UE::Net::IrisDebugHelper::DebugOutputNetObjectProtocolReferences(FReplicationProtocolIdentifier ProtocolId,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488148)

Комментарий исходника

```
Find all handles references registered for a protocol and output to DebugOutput in debugger
```

<a id="sym-1492996"></a>

## UE::Net::IrisDebugHelper::DebugNetObject

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 85 · prototype

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetObject(UObject * Instance)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488140)

Комментарий исходника

```
Look up replicated handle from Instance pointer and return debug information. This variant searches all active replication systems and returns information for the first one replicating the Instance.
```

<a id="sym-1492997"></a>

## UE::Net::IrisDebugHelper::DebugNetObjectById

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 88 · prototype

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetObjectById(UObject * Instance,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488141)

Комментарий исходника

```
Look up replicated handle from Instance pointer and return debug information. This variant only searches the ReplicationSystem with the specified id.
```

<a id="sym-1492998"></a>

## UE::Net::IrisDebugHelper::DebugNetRefHandle

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 91 · prototype

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetRefHandle(FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488142)

Комментарий исходника

```
Look up replicated handle and return debug information
```

<a id="sym-1492999"></a>

## UE::Net::IrisDebugHelper::DebugNetRefHandleById

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 94 · prototype

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugNetRefHandleById(uint64 NetRefHandleId,uint32 ReplicationSystemId)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488143)

Комментарий исходника

```
Look up replicated handle specified by handle id and replicationsystem id and return debug information
```

<a id="sym-1493000"></a>

## UE::Net::IrisDebugHelper::DebugInternalNetRefIndex

Source/Runtime/Net/Iris/Public/Iris/Core/IrisDebugging.h, строка 97 · prototype

```
FNetReplicatedObjectDebugInfo UE::Net::IrisDebugHelper::DebugInternalNetRefIndex(UE::Net::FInternalNetRefIndex InternalIndex,uint32 ReplicationSystemId)
```

Комментарий исходника

```
Look up replicated handle specified by an internal index and replicationsystem id and return debug information
```

