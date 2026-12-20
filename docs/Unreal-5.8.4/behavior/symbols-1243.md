# Записи 1242001–1243000

[По модулям](README.md) · [Предыдущий том](symbols-1242.md) · [Следующий том](symbols-1244.md)

<a id="sym-1242001"></a>

## UE::StructUtils::FStructReinstancerScope::FStructReinstancerScope

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 231 · function

```
UE::StructUtils::FStructReinstancerScope::FStructReinstancerScope()
```

AST · строки 231–235

```
233 Записывает в OldStructReinstancer значение Private::CurrentReinstancer
234 Записывает в Private::CurrentReinstancer значение new FStructReinstancer()
```

<a id="sym-1242002"></a>

## UE::StructUtils::FStructReinstancerScope::~FStructReinstancerScope

Source/Runtime/CoreUObject/Private/StructUtils/StructReinstancer.cpp, строка 237 · function

```
UE::StructUtils::FStructReinstancerScope::~FStructReinstancerScope()
```

AST · строки 237–241

```
239 Операция — delete Private::CurrentReinstancer
240 Записывает в Private::CurrentReinstancer значение OldStructReinstancer
```

<a id="sym-1242003"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStructUtils,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1242004"></a>

## FBitSetSerializationDictionary::RegisterHash

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 14 · function

```
void FBitSetSerializationDictionary::RegisterHash(const uint32 SerializationHash,const FStructTracker & Tracker)
```

AST · строки 14–27

```
16 Если (const FStructTracker** StoredTracer = TrackerMap.Find(SerializationHash))
18   Вызывает CA_SUPPRESS(6269)
23   Вызывает ensureMsgf(((*StoredTracer) == nullptr) || ((*StoredTracer) == &Tracker) , TEXT("Hash conflict when registering a FStructTracker instance"))
26 Вызывает TrackerMap.Add(SerializationHash, &Tracker)
```

<a id="sym-1242005"></a>

## FBitSetSerializationDictionary::GetTracker

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 29 · function

```
const FStructTracker ** FBitSetSerializationDictionary::GetTracker(const uint32 SerializationHash)
```

Возвращает результат TrackerMap.Find с аргументами SerializationHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TrackerMap.Find(SerializationHash)
```

<a id="sym-1242006"></a>

## FBitSetSerializationDictionary::GetOrCreateBitMapping

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 34 · function

```
TArray<int32> & FBitSetSerializationDictionary::GetOrCreateBitMapping(const uint32 SerializationHash)
```

Возвращает результат BitMappings.FindOrAdd с аргументами SerializationHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает BitMappings.FindOrAdd(SerializationHash)
```

<a id="sym-1242007"></a>

## FBitSetSerializationDictionary::UnregisterTracker

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 39 · function

```
void FBitSetSerializationDictionary::UnregisterTracker(const FStructTracker & Tracker)
```

AST · строки 39–51

```
41 Цикл — for (auto It = TrackerMap.CreateIterator(); It; ++It)
43   Если (It->Value == &Tracker)
48     Вызывает It.RemoveCurrent()
```

<a id="sym-1242008"></a>

## __anon4f6fa2ee0102

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 61 · function

```
__anon4f6fa2ee0102(const UStruct* InStruct)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [this]
62 Возвращает InStruct != nullptr && InStruct->IsChildOf(GetBaseType())
```

<a id="sym-1242009"></a>

## FStructTracker::FStructTracker

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 58 · function

```
FStructTracker::FStructTracker(const FBaseStructGetter & InBaseStructGetter)
```

AST · строки 58–65

```
59 Инициализирует — : BaseStructGetter(InBaseStructGetter) , TypeVerification([this](const UStruct* InStruct) { return InStruct != nullptr && InStruct->IsChildOf(GetBaseType()); })
64 Пустое тело функции.
```

<a id="sym-1242010"></a>

## __anon4f6fa2ee0202

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 71 · function

```
__anon4f6fa2ee0202(const UStruct* Struct)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Возвращает Struct && this->GetBaseType() && Struct->IsChildOf(this->BaseType)
```

<a id="sym-1242011"></a>

## FStructTracker::FStructTracker

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 67 · function

```
FStructTracker::FStructTracker(const UStruct * InBaseType,const FTypeValidation & InTypeVerification)
```

AST · строки 67–76

```
68 Инициализирует — : TypeVerification(InTypeVerification ? InTypeVerification : [this](const UStruct* Struct) { return Struct && this->GetBaseType() && Struct->IsChildOf(this->BaseType); }) , BaseType(InBaseType)
75 Пустое тело функции.
```

<a id="sym-1242012"></a>

## FStructTracker::~FStructTracker

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 78 · function

```
FStructTracker::~FStructTracker()
```

Передаёт управление FBitSetSerializationDictionary::UnregisterTracker с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает FBitSetSerializationDictionary::UnregisterTracker(*this)
```

<a id="sym-1242013"></a>

## FStructTracker::GetBaseType

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 83 · function

```
const UStruct * FStructTracker::GetBaseType() const
```

AST · строки 83–86

```
85 Возвращает BaseType ? BaseType : (BaseStructGetter ? (BaseType = BaseStructGetter()) : nullptr)
```

<a id="sym-1242014"></a>

## FStructTracker::FindOrAddStructTypeIndex

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 88 · function

```
int32 FStructTracker::FindOrAddStructTypeIndex(TNotNull<const UStruct * > InStructType)
```

AST · строки 88–99

```
91 Объявляет — const uint32 Hash = PointerHash(InStructType);
92 Объявляет — const FSetElementId ElementId = StructTypeToIndexSet.FindIdByHash(Hash, Hash);
94 Если (LIKELY(ElementId.IsValidId()))
96   Возвращает ElementId.AsInteger()
98 Возвращает RegisterImplementation(InStructType, /*bCheckExisting=*/false)
```

<a id="sym-1242015"></a>

## FStructTracker::RegisterImplementation

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 101 · function

```
int32 FStructTracker::RegisterImplementation(TNotNull<const UStruct * > InStructType,const bool bCheckExisting)
```

AST · строки 101–153

```
103 Если (!ensureMsgf(TypeVerification(InStructType) , TEXT("Unable to register %s singe it fails the validation test.") , *InStructType->GetName()))
107   Возвращает INDEX_NONE
110 Объявляет — const uint32 Hash = PointerHash(InStructType);
111 Если (bCheckExisting)
113   Объявляет — const FSetElementId ElementId = StructTypeToIndexSet.FindIdByHash(Hash, Hash);
114   Если (ElementId.IsValidId())
116     Возвращает ElementId.AsInteger()
121 Объявляет — const FSetElementId ElementId = StructTypeToIndexSet.AddByHash(Hash, Hash);
122 Вызывает check(ElementId.IsValidId())
124 Объявляет — const int32 NewIndex = ElementId.AsInteger();
125 Вызывает check(StructTypesList.Num() == NewIndex)
126 Вызывает StructTypesList.Add(InStructType)
128 Вызывает OnTypeRegistered.Broadcast(InStructType, NewIndex)
130 Если (bIsSerializable)
133   Если (SerializationHash == 0)
135     Вызывает ensure(StructTypesList.Num() == 1)
136     Объявляет — const UStruct* LocalBaseType = GetBaseType();
137     Вызывает CA_ASSUME(LocalBaseType)
138     Записывает в SerializationHash значение GetTypeHash(LocalBaseType->GetFullName())
140   Записывает в SerializationHash значение HashCombine(SerializationHash, GetTypeHash(InStructType->GetFullName()))
144   Вызывает FBitSetSerializationDictionary::RegisterHash(SerializationHash, *this)
147 Ветка препроцессора — #if WITH_STRUCTUTILS_DEBUG
148   Вызывает DebugStructTypeNamesList.Add(InStructType->GetFName())
149   Вызывает ensure(StructTypeToIndexSet.Num() == DebugStructTypeNamesList.Num())
152 Возвращает NewIndex
```

<a id="sym-1242016"></a>

## FStructTracker::FindStructTypeIndex

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 156 · function

```
int32 FStructTracker::FindStructTypeIndex(TNotNull<const UStruct * > InStructType) const
```

AST · строки 156–162

```
158 Объявляет — const uint32 Hash = PointerHash(InStructType);
159 Объявляет — const FSetElementId ElementId = StructTypeToIndexSet.FindIdByHash(Hash, Hash);
161 Возвращает ElementId.IsValidId() ? ElementId.AsInteger() : INDEX_NONE
```

<a id="sym-1242017"></a>

## FStructTracker::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 164 · function

```
void FStructTracker::Serialize(FArchive & Ar,FStructTypeBitSet::FBitSetContainer & StructTypesBitArray)
```

AST · строки 164–295

```
166 Операция — enum class EVersion : uint8 { Initial, Last, Current = Last - 1 }
173 Если (!bIsSerializable && Ar.IsSaving())
176   Завершает вызов без значения
179 Объявляет — uint8 Version = static_cast<uint8>(EVersion::Current);
180 Операция — Ar << Version
182 Если (Ar.IsSaving())
184   Операция — Ar << SerializationHash
186   Объявляет — const int64 SizeOffset = Ar.Tell();
187   Объявляет — int32 SerialSize = 0;
188   Операция — Ar << SerialSize
191   Объявляет — const int64 InitialDataOffset = Ar.Tell();
194   Объявляет — FTopLevelAssetPath BaseStructPath(GetBaseType());
195   Операция — Ar << BaseStructPath
197   Объявляет — int32 StructTypesListNum = StructTypesList.Num();
198   Операция — Ar << StructTypesListNum
200   Перебор — for (const TWeakObjectPtr<const UStruct>& StructType : StructTypesList)
202     Объявляет — FTopLevelAssetPath StructPath(StructType.Get());
203     Операция — Ar << StructPath
206   Объявляет — const int64 FinalDataOffset = Ar.Tell();
209   Вызывает Ar.Seek(SizeOffset)
210   Записывает в SerialSize значение static_cast<int32>(FinalDataOffset - InitialDataOffset)
211   Операция — Ar << SerialSize
213   Вызывает Ar.Seek(FinalDataOffset)
216   Операция — Ar << StructTypesBitArray
218 Иначе
218   Если (Ar.IsLoading())
220     Объявляет — uint32 LoadedSerializationHash = 0;
221     Операция — Ar << LoadedSerializationHash
223     Объявляет — int32 SerialSize = 0;
224     Операция — Ar << SerialSize
226     Объявляет — const FStructTracker** KnownTracker = FBitSetSerializationDictionary::GetTracker(LoadedSerializationHash);
228     Если (KnownTracker && *KnownTracker == this)
231       Вызывает Ar.Seek(Ar.Tell() + SerialSize)
232       Операция — Ar << StructTypesBitArray
234     Иначе
236       Объявляет — FTopLevelAssetPath BaseStructPath;
237       Операция — Ar << BaseStructPath
240       Объявляет — UStruct* SerializedBaseStructType = FindObject<UStruct>(BaseStructPath);
242       Если (SerializedBaseStructType == GetBaseType())
245         Объявляет — TArray<int32>& BitMapping = FBitSetSerializationDictionary::GetOrCreateBitMapping(LoadedSerializationHash);
246         Если (BitMapping.Num() == 0)
248           Объявляет — int32 StructTypesListNum = 0;
249           Операция — Ar << StructTypesListNum
251           Вызывает BitMapping.AddUninitialized(StructTypesListNum)
253           Цикл — for (int32 Index = 0; Index < StructTypesListNum; ++Index)
255             Объявляет — FTopLevelAssetPath TypePath;
256             Операция — Ar << TypePath
258             Если (UStruct* StructType = FindObject<UStruct>(TypePath))
260               Вызывает checkSlow(StructType->IsChildOf(GetBaseType()))
261               Записывает в BitMapping[Index] значение FindOrAddStructTypeIndex(StructType)
263             Иначе
265               Записывает в BitMapping[Index] значение INDEX_NONE
269         Иначе
271           Вызывает Ar.Seek(Ar.Tell() + SerialSize)
275         Объявляет — TBitArray<> TempStructTypesBitArray;
276         Операция — Ar << TempStructTypesBitArray
278         Вызывает StructTypesBitArray.Init(false, StructTypeToIndexSet.Num())
279         Цикл — for (TBitArray<>::FConstIterator It(TempStructTypesBitArray); It; ++It)
281           Если (It.GetValue())
283             Объявляет — const int32 TranslatedIndex = BitMapping[It.GetIndex()];
284             Вызывает StructTypesBitArray.AddAtIndex(TranslatedIndex)
288       Иначе
290         Вызывает UE_LOGF(LogStructUtils, Error, "Trying to load mismatching BitSet data. Current base class: %ls, read base class: %ls" , *GetNameSafe(GetBaseType()), *BaseStructPath.ToString())
```

<a id="sym-1242018"></a>

## FStructTracker::DebugFindTypeByPartialName

Source/Runtime/CoreUObject/Private/StructUtils/StructTypeBitSet.cpp, строка 298 · function

```
const UStruct * FStructTracker::DebugFindTypeByPartialName(const FString & PartialName) const
```

AST · строки 298–308

```
300 Цикл — for (int32 TypeIndex = 0; TypeIndex < DebugStructTypeNamesList.Num(); ++TypeIndex)
302   Если (DebugStructTypeNamesList[TypeIndex].ToString().Contains(PartialName))
304     Возвращает StructTypesList[TypeIndex].Get()
307 Возвращает nullptr
```

<a id="sym-1242019"></a>

## UE::StructUtils::Private::AppendPathName

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 11 · function

```
void UE::StructUtils::Private::AppendPathName(FStringBuilderBase & StringBuilder,const UObject * Object)
```

AST · строки 11–17

```
13 Если (Object)
15   Вызывает Object->GetPathName(nullptr, StringBuilder)
```

<a id="sym-1242020"></a>

## UE::StructUtils::Private::AppendValueObjectHash

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 19 · function

```
void UE::StructUtils::Private::AppendValueObjectHash(FXxHash64Builder & HashBuilder,FStringBuilderBase & StringBuilder,const UObject * InValueObject)
```

AST · строки 19–50

```
21 Вызывает AppendPathName(StringBuilder, InValueObject)
22 Ветка препроцессора — #if WITH_EDITOR
26   Если (const UUserDefinedStruct* UserDefinedStruct = Cast<UUserDefinedStruct>(InValueObject))
28     Цикл — for(const FField* Property = UserDefinedStruct->ChildProperties; Property != nullptr; Property = Property->Next)
30       Объявляет — const uint32 FieldHash = GetTypeHash(Property);
31       Вызывает HashBuilder.Update(&FieldHash, sizeof(FieldHash))
32       Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
34         Если (StructProperty->Struct)
36           Вызывает AppendValueObjectHash(HashBuilder, StringBuilder, StructProperty->Struct)
42   Иначе
42     Если (const UPropertyBag* PropertyBag = Cast<UPropertyBag>(InValueObject))
44       Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
46         Вызывает UE::StructUtils::AppendPropertyDescs(HashBuilder, Desc)
```

<a id="sym-1242021"></a>

## UE::StructUtils::AppendPropertyDescs

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 53 · function

```
void UE::StructUtils::AppendPropertyDescs(FXxHash64Builder & HashBuilder,const FPropertyBagPropertyDesc & Desc)
```

Границы Ctags · строки 53–72

```
55 Объявляет — TStringBuilder<256> StringBuilder;
56 Вызывает HashBuilder.Update(&Desc.ID, sizeof(Desc.ID))
57 Операция — StringBuilder << Desc.Name
58 Вызывает HashBuilder.Update(&Desc.ValueType, sizeof(Desc.ValueType))
59 Вызывает HashBuilder.Update(&Desc.ContainerTypes, sizeof(Desc.ContainerTypes))
60 Вызывает HashBuilder.Update(&Desc.PropertyFlags, sizeof(Desc.PropertyFlags))
61 Вызывает HashBuilder.Update(&Desc.KeyType, sizeof(Desc.KeyType))
62 Ветка препроцессора — #if WITH_EDITORONLY_DATA
63   Перебор — for (const FPropertyBagPropertyDescMetaData& MetaData : Desc.MetaData)
65     Операция — StringBuilder << MetaData.Key
66     Вызывает HashBuilder.Update(*MetaData.Value, MetaData.Value.Len() * sizeof(FString::ElementType))
69 Вызывает Private::AppendValueObjectHash(HashBuilder, StringBuilder, Desc.ValueTypeObject)
70 Вызывает Private::AppendValueObjectHash(HashBuilder, StringBuilder, Desc.KeyTypeObject)
71 Вызывает HashBuilder.Update(StringBuilder.ToString(), StringBuilder.Len() * sizeof(TStringBuilder<256>::ElementType))
```

<a id="sym-1242022"></a>

## UE::StructUtils::CalcPropertyDescArrayHash

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 74 · function

```
uint64 UE::StructUtils::CalcPropertyDescArrayHash(const TConstArrayView<FPropertyBagPropertyDesc> Descs)
```

Границы Ctags · строки 74–82

```
76 Объявляет — FXxHash64Builder HashBuilder;
77 Перебор — for (const FPropertyBagPropertyDesc& Desc : Descs)
79   Вызывает AppendPropertyDescs(HashBuilder, Desc)
81 Возвращает HashBuilder.Finalize().Hash
```

<a id="sym-1242023"></a>

## UE::StructUtils::GetPropertyValueAsInt64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 84 · function

```
TValueOrError<int64,void> UE::StructUtils::GetPropertyValueAsInt64(TNotNull<const FProperty * > InProperty,TNotNull<const void * > Address)
```

Границы Ctags · строки 84–112

```
86 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(InProperty))
88   Если (NumericProperty->IsInteger())
90     Возвращает MakeValue(NumericProperty->GetSignedIntPropertyValue(Address))
92   Иначе
92     Если (NumericProperty->IsFloatingPoint())
94       Возвращает MakeValue((int64)NumericProperty->GetFloatingPointPropertyValue(Address))
98 Иначе
98   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
100     Объявляет — const int64 Value = BoolProperty->GetPropertyValue(Address) ? 1 : 0;
101     Возвращает MakeValue(Value)
103   Иначе
103     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
105       Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
106       Если (UnderlyingProperty->IsInteger())
108         Возвращает MakeValue(UnderlyingProperty->GetSignedIntPropertyValue(Address))
111 Возвращает MakeError()
```

<a id="sym-1242024"></a>

## UE::StructUtils::GetPropertyValueAsUInt64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 114 · function

```
TValueOrError<uint64,void> UE::StructUtils::GetPropertyValueAsUInt64(TNotNull<const FProperty * > InProperty,TNotNull<const void * > Address)
```

Границы Ctags · строки 114–141

```
116 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(InProperty))
118   Если (NumericProperty->IsInteger())
120     Возвращает MakeValue(NumericProperty->GetUnsignedIntPropertyValue(Address))
122   Иначе
122     Если (NumericProperty->IsFloatingPoint())
124       Возвращает MakeValue((uint64)NumericProperty->GetFloatingPointPropertyValue(Address))
127 Иначе
127   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
129     Объявляет — const uint64 Value = BoolProperty->GetPropertyValue(Address) ? 1 : 0;
130     Возвращает MakeValue(Value)
132   Иначе
132     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
134       Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
135       Если (UnderlyingProperty->IsInteger())
137         Возвращает MakeValue(UnderlyingProperty->GetUnsignedIntPropertyValue(Address))
140 Возвращает MakeError()
```

<a id="sym-1242025"></a>

## UE::StructUtils::GetPropertyValueAsDouble

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 143 · function

```
TValueOrError<double,void> UE::StructUtils::GetPropertyValueAsDouble(TNotNull<const FProperty * > InProperty,TNotNull<const void * > Address)
```

Границы Ctags · строки 143–170

```
145 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(InProperty))
147   Если (NumericProperty->IsInteger())
149     Возвращает MakeValue((double)NumericProperty->GetSignedIntPropertyValue(Address))
151   Иначе
151     Если (NumericProperty->IsFloatingPoint())
153       Возвращает MakeValue(NumericProperty->GetFloatingPointPropertyValue(Address))
156 Иначе
156   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
158     Объявляет — const double Value = BoolProperty->GetPropertyValue(Address) ? 1.0 : 0.0;
159     Возвращает MakeValue(Value)
161   Иначе
161     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
163       Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
164       Если (UnderlyingProperty->IsInteger())
166         Возвращает MakeValue((double)UnderlyingProperty->GetSignedIntPropertyValue(Address))
169 Возвращает MakeError()
```

<a id="sym-1242026"></a>

## UE::StructUtils::SetPropertyValueFromInt64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 172 · function

```
bool UE::StructUtils::SetPropertyValueFromInt64(TNotNull<const FProperty * > InProperty,TNotNull<void * > Address,const int64 Value)
```

Границы Ctags · строки 172–203

```
174 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(InProperty))
176   Если (NumericProperty->IsInteger())
178     Вызывает NumericProperty->SetIntPropertyValue(Address, Value)
179     Возвращает true
181   Иначе
181     Если (NumericProperty->IsFloatingPoint())
183       Вызывает NumericProperty->SetFloatingPointPropertyValue(Address, (double)Value)
184       Возвращает true
187 Иначе
187   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
189     Объявляет — const bool bValue = Value != 0;
190     Вызывает BoolProperty->SetPropertyValue(Address, bValue)
191     Возвращает true
193   Иначе
193     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
195       Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
196       Если (UnderlyingProperty->IsInteger())
198         Вызывает UnderlyingProperty->SetIntPropertyValue(Address, Value)
199         Возвращает true
202 Возвращает false
```

<a id="sym-1242027"></a>

## UE::StructUtils::SetPropertyValueFromUInt64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 205 · function

```
bool UE::StructUtils::SetPropertyValueFromUInt64(TNotNull<const FProperty * > InProperty,TNotNull<void * > Address,uint64 Value)
```

Границы Ctags · строки 205–236

```
207 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(InProperty))
209   Если (NumericProperty->IsInteger())
211     Вызывает NumericProperty->SetIntPropertyValue(Address, Value)
212     Возвращает true
214   Иначе
214     Если (NumericProperty->IsFloatingPoint())
216       Вызывает NumericProperty->SetFloatingPointPropertyValue(Address, (double)Value)
217       Возвращает true
220 Иначе
220   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
222     Объявляет — const bool bValue = Value != 0;
223     Вызывает BoolProperty->SetPropertyValue(Address, bValue)
224     Возвращает true
226   Иначе
226     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
228       Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
229       Если (UnderlyingProperty->IsInteger())
231         Вызывает UnderlyingProperty->SetIntPropertyValue(Address, Value)
232         Возвращает true
235 Возвращает false
```

<a id="sym-1242028"></a>

## UE::StructUtils::SetPropertyValueFromDouble

Source/Runtime/CoreUObject/Private/StructUtils/StructUtils.cpp, строка 238 · function

```
bool UE::StructUtils::SetPropertyValueFromDouble(TNotNull<const FProperty * > InProperty,TNotNull<void * > Address,double Value)
```

Границы Ctags · строки 238–269

```
240 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(InProperty))
242   Если (NumericProperty->IsInteger())
244     Вызывает NumericProperty->SetIntPropertyValue(Address, FMath::RoundToInt64(Value))
245     Возвращает true
247   Иначе
247     Если (NumericProperty->IsFloatingPoint())
249       Вызывает NumericProperty->SetFloatingPointPropertyValue(Address, Value)
250       Возвращает true
253 Иначе
253   Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(InProperty))
255     Объявляет — const bool bValue = !(FMath::IsNearlyZero(Value));
256     Вызывает BoolProperty->SetPropertyValue(Address, bValue)
257     Возвращает true
259   Иначе
259     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
261       Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
262       Если (UnderlyingProperty->IsInteger())
264         Вызывает UnderlyingProperty->SetIntPropertyValue(Address, FMath::RoundToInt64(Value))
265         Возвращает true
268 Возвращает false
```

<a id="sym-1242029"></a>

## UE::StructUtils::FHashBuilder::FHashBuilder

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 31 · function

```
UE::StructUtils::FHashBuilder::FHashBuilder(uint32 InCRC,EObjectHashingMode ObjectHashingMode)
```

AST · строки 31–35

```
32 Инициализирует — : FArchiveCrc32(InCRC, /*RootObject*/nullptr) , ObjectHashingMode(ObjectHashingMode)
34 Пустое тело функции.
```

<a id="sym-1242030"></a>

## UE::StructUtils::FHashBuilder::operator <<

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 38 · function

```
FArchive & UE::StructUtils::FHashBuilder::operator <<(UObject * & Object)
```

Границы Ctags · строки 38–48

```
40 Если (ObjectHashingMode == EObjectHashingMode::ObjectPtrBasedCRC)
42   Объявляет — uint32 ObjectKeyHash = GetTypeHash(FObjectKey(Object));
43   Вызывает Serialize(&ObjectKeyHash, sizeof(ObjectKeyHash))
44   Возвращает *this
47 Возвращает FArchiveCrc32::operator<<(Object)
```

<a id="sym-1242031"></a>

## UE::StructUtils::FHashBuilder::GetArchiveName

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 50 · function

```
FString UE::StructUtils::FHashBuilder::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "StructUtils_FHashBuilder". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает TEXT("StructUtils_FHashBuilder")
```

<a id="sym-1242032"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 59 · function

```
uint32 UE::StructUtils::GetStructInstanceCrc32(const UScriptStruct & ScriptStruct,const uint8 * StructMemory,const uint32 CRC)
```

AST · строки 59–68

```
61 Объявляет — FHashBuilder Ar(HashCombine(CRC, PointerHash(&ScriptStruct)), FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC);
62 Если (StructMemory)
64   Объявляет — UScriptStruct& NonConstScriptStruct = const_cast<UScriptStruct&>(ScriptStruct);
65   Вызывает NonConstScriptStruct.SerializeItem(Ar, const_cast<uint8*>(StructMemory), nullptr)
67 Возвращает Ar.GetCrc()
```

<a id="sym-1242033"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 70 · function

```
uint32 UE::StructUtils::GetStructCrc32(const UScriptStruct & ScriptStruct,const uint8 * StructMemory,const uint32 CRC)
```

AST · строки 70–79

```
72 Объявляет — FHashBuilder Ar(HashCombine(CRC, PointerHash(&ScriptStruct)), FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC);
73 Если (StructMemory)
75   Объявляет — UScriptStruct& NonConstScriptStruct = const_cast<UScriptStruct&>(ScriptStruct);
76   Вызывает NonConstScriptStruct.SerializeItem(Ar, const_cast<uint8*>(StructMemory), nullptr)
78 Возвращает Ar.GetCrc()
```

<a id="sym-1242034"></a>

## UE::StructUtils::GetStructCrc32Helper

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 82 · function

```
uint32 UE::StructUtils::GetStructCrc32Helper(const T & Struct,const FHashBuilder::EObjectHashingMode ObjectHashingMode,const uint32 CRC)
```

AST · строки 82–94

```
84 Если (const UScriptStruct* ScriptStruct = Struct.GetScriptStruct())
86   Если (ObjectHashingMode == FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC)
88     Возвращает GetStructCrc32(*ScriptStruct, Struct.GetMemory(), CRC)
91   Возвращает GetStructInstanceCrc32(*ScriptStruct, Struct.GetMemory(), CRC)
93 Возвращает 0
```

<a id="sym-1242035"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 96 · function

```
uint32 UE::StructUtils::GetStructCrc32(const FStructView & StructView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами StructView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает GetStructCrc32Helper(StructView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC)
```

<a id="sym-1242036"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 101 · function

```
uint32 UE::StructUtils::GetStructCrc32(const FConstStructView & StructView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами StructView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает GetStructCrc32Helper(StructView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC)
```

<a id="sym-1242037"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 106 · function

```
uint32 UE::StructUtils::GetStructCrc32(const FSharedStruct & SharedView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами SharedView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает GetStructCrc32Helper(SharedView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC)
```

<a id="sym-1242038"></a>

## UE::StructUtils::GetStructCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 111 · function

```
uint32 UE::StructUtils::GetStructCrc32(const FConstSharedStruct & SharedView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами SharedView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает GetStructCrc32Helper(SharedView, FHashBuilder::EObjectHashingMode::ObjectPathBasedCRC, CRC)
```

<a id="sym-1242039"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 116 · function

```
uint32 UE::StructUtils::GetStructInstanceCrc32(const FStructView & StructView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами StructView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает GetStructCrc32Helper(StructView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC)
```

<a id="sym-1242040"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 121 · function

```
uint32 UE::StructUtils::GetStructInstanceCrc32(const FConstStructView & StructView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами StructView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает GetStructCrc32Helper(StructView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC)
```

<a id="sym-1242041"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 126 · function

```
uint32 UE::StructUtils::GetStructInstanceCrc32(const FSharedStruct & SharedView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами SharedView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает GetStructCrc32Helper(SharedView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC)
```

<a id="sym-1242042"></a>

## UE::StructUtils::GetStructInstanceCrc32

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 131 · function

```
uint32 UE::StructUtils::GetStructInstanceCrc32(const FConstSharedStruct & SharedView,const uint32 CRC)
```

Возвращает результат GetStructCrc32Helper с аргументами SharedView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает GetStructCrc32Helper(SharedView, FHashBuilder::EObjectHashingMode::ObjectPtrBasedCRC, CRC)
```

<a id="sym-1242043"></a>

## UE::StructUtils::FArchiveCityHash64::FArchiveCityHash64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 139 · function

```
UE::StructUtils::FArchiveCityHash64::FArchiveCityHash64(const uint64 InHash=0)
```

AST · строки 139–141

```
140 Инициализирует — : Hash(InHash)
141 Пустое тело функции.
```

<a id="sym-1242044"></a>

## UE::StructUtils::FArchiveCityHash64::GetHash

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 146 · function

```
uint64 UE::StructUtils::FArchiveCityHash64::GetHash() const
```

AST · строки 146–146

```
146 Возвращает Hash
```

<a id="sym-1242045"></a>

## UE::StructUtils::FArchiveCityHash64::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 149 · function

```
void UE::StructUtils::FArchiveCityHash64::Serialize(void * Data,int64 Num)
```

AST · строки 149–161

```
151 Объявляет — const char* BytePointer = static_cast<const char*>(Data);
152 Цикл с условием — while (Num > 0)
154   Объявляет — const int32 BytesToHash = static_cast<int32>(FMath::Min(Num, static_cast<int64>(MAX_int32)));
156   Записывает в Hash значение CityHash64WithSeed(BytePointer, BytesToHash, Hash)
158   Обновляет Num операцией -= с BytesToHash
159   Обновляет BytePointer операцией += с BytesToHash
```

<a id="sym-1242046"></a>

## UE::StructUtils::FArchiveCityHash64::operator <<

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 163 · function

```
FArchive & UE::StructUtils::FArchiveCityHash64::operator <<(class FName & Name)
```

Границы Ctags · строки 163–167

```
165 Записывает в Hash значение HashString(Name.ToString(), Hash)
166 Возвращает *this
```

<a id="sym-1242047"></a>

## UE::StructUtils::FArchiveCityHash64::operator <<

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 169 · function

```
FArchive & UE::StructUtils::FArchiveCityHash64::operator <<(class UObject * & Object)
```

Границы Ctags · строки 169–173

```
171 Записывает в Hash значение HashString(GetPathNameSafe(Object), Hash)
172 Возвращает *this
```

<a id="sym-1242048"></a>

## UE::StructUtils::FArchiveCityHash64::GetArchiveName

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 175 · function

```
FString UE::StructUtils::FArchiveCityHash64::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArchiveCityHash64". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает TEXT("FArchiveCityHash64")
```

<a id="sym-1242049"></a>

## UE::StructUtils::FArchiveCityHash64::HashString

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 178 · function

```
uint64 UE::StructUtils::FArchiveCityHash64::HashString(const FString & InString,const uint64 InHash=0)
```

AST · строки 178–181

```
180 Возвращает CityHash64WithSeed(reinterpret_cast<const char*>(*InString), static_cast<uint32>(InString.GetAllocatedSize()), InHash)
```

<a id="sym-1242050"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 187 · function

```
uint64 UE::StructUtils::GetStructHash64(const UScriptStruct & ScriptStruct,const uint8 * StructMemory)
```

AST · строки 187–207

```
189 Объявляет — const uint64 BaseHash = FArchiveCityHash64::HashString(ScriptStruct.GetPathName());
191 Объявляет — const UScriptStruct::ICppStructOps* CppStructOps = ScriptStruct.GetCppStructOps();
192 Если (CppStructOps && CppStructOps->HasGetTypeHash())
194   Объявляет — const uint32 StructHash = ScriptStruct.GetStructTypeHash(StructMemory);
195   Возвращает CityHash128to64(Uint128_64(BaseHash, StructHash))
197 Иначе
197   Если (StructMemory)
199     Объявляет — FArchiveCityHash64 Ar(BaseHash);
200     Объявляет — UScriptStruct& NonConstScriptStruct = const_cast<UScriptStruct&>(ScriptStruct);
201     Вызывает NonConstScriptStruct.SerializeItem(Ar, const_cast<uint8*>(StructMemory), nullptr)
203     Возвращает Ar.GetHash()
206 Возвращает BaseHash
```

<a id="sym-1242051"></a>

## UE::StructUtils::GetStructHash64Helper

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 210 · function

```
uint64 UE::StructUtils::GetStructHash64Helper(const T & Struct)
```

AST · строки 210–217

```
212 Если (const UScriptStruct* ScriptStruct = Struct.GetScriptStruct())
214   Возвращает GetStructHash64(*ScriptStruct, Struct.GetMemory())
216 Возвращает 0
```

<a id="sym-1242052"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 219 · function

```
uint64 UE::StructUtils::GetStructHash64(const FStructView & StructView)
```

Возвращает результат GetStructHash64Helper с аргументами StructView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает GetStructHash64Helper(StructView)
```

<a id="sym-1242053"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 224 · function

```
uint64 UE::StructUtils::GetStructHash64(const FConstStructView & StructView)
```

Возвращает результат GetStructHash64Helper с аргументами StructView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GetStructHash64Helper(StructView)
```

<a id="sym-1242054"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 229 · function

```
uint64 UE::StructUtils::GetStructHash64(const FSharedStruct & SharedView)
```

Возвращает результат GetStructHash64Helper с аргументами SharedView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает GetStructHash64Helper(SharedView)
```

<a id="sym-1242055"></a>

## UE::StructUtils::GetStructHash64

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 234 · function

```
uint64 UE::StructUtils::GetStructHash64(const FConstSharedStruct & SharedView)
```

Возвращает результат GetStructHash64Helper с аргументами SharedView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает GetStructHash64Helper(SharedView)
```

<a id="sym-1242056"></a>

## UE::StructUtils::TheSameLayout

Source/Runtime/CoreUObject/Private/StructUtils/StructUtilsTypes.cpp, строка 239 · function

```
bool UE::StructUtils::TheSameLayout(const FInstancedPropertyBag & A,const UScriptStruct * B,bool bCheckPropertiesNames)
```

AST · строки 239–248

```
242 Если (!A.IsValid())
244   Возвращает B == nullptr || B->PropertyLink == nullptr
247 Возвращает FStructUtils::TheSameLayout(A.GetPropertyBagStruct(), B, bCheckPropertiesNames)
```

<a id="sym-1242057"></a>

## FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 22 · function

```
FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults(const UUserDefinedStruct * InUserStruct)
```

AST · строки 22–29

```
25 Записывает в ScriptStruct значение InUserStruct
26 Записывает в SampleStructMemory значение nullptr
27 Записывает в OwnsMemory значение false
28 Вызывает Initialize()
```

<a id="sym-1242058"></a>

## FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 31 · function

```
FUserStructOnScopeIgnoreDefaults::FUserStructOnScopeIgnoreDefaults(const UUserDefinedStruct * InUserStruct,uint8 * InData)
```

AST · строки 31–33

```
31 Инициализирует — : FStructOnScope(InUserStruct, InData)
32 Пустое тело функции.
```

<a id="sym-1242059"></a>

## FUserStructOnScopeIgnoreDefaults::Recreate

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 35 · function

```
void FUserStructOnScopeIgnoreDefaults::Recreate(const UUserDefinedStruct * InUserStruct)
```

AST · строки 35–40

```
37 Вызывает Destroy()
38 Записывает в ScriptStruct значение InUserStruct
39 Вызывает Initialize()
```

<a id="sym-1242060"></a>

## FUserStructOnScopeIgnoreDefaults::Initialize

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 42 · function

```
void FUserStructOnScopeIgnoreDefaults::Initialize()
```

AST · строки 42–50

```
44 Если (const UStruct* ScriptStructPtr = ScriptStruct.Get())
46   Записывает в SampleStructMemory значение (uint8*)FMemory::Malloc(ScriptStructPtr->GetStructureSize() ? ScriptStructPtr->GetStructureSize() : 1)
47   Вызывает ((UUserDefinedStruct*)ScriptStruct.Get())->InitializeStructIgnoreDefaults(SampleStructMemory)
48   Записывает в OwnsMemory значение true
```

<a id="sym-1242061"></a>

## UUserDefinedStruct::UUserDefinedStruct

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 52 · function

```
UUserDefinedStruct::UUserDefinedStruct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–56

```
53 Инициализирует — : Super(ObjectInitializer)
55 Вызывает DefaultStructInstance.SetPackage(GetOutermost())
```

<a id="sym-1242062"></a>

## UUserDefinedStruct::PrepareCppStructOps

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 58 · function

```
void UUserDefinedStruct::PrepareCppStructOps()
```

AST · строки 58–63

```
61 Записывает в CppStructOps значение nullptr
62 Записывает в bPrepareCppStructOpsCompleted значение true
```

<a id="sym-1242063"></a>

## UUserDefinedStruct::FindPropertyNameFromGuid

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 65 · function

```
FName UUserDefinedStruct::FindPropertyNameFromGuid(const FGuid & PropertyID) const
```

AST · строки 65–75

```
67 Перебор — for (const UE::StructUtils::FUserDefinedPropertyID& Property : PropertyIDs)
69   Если (Property.ID == PropertyID)
71     Возвращает Property.Name
74 Возвращает FName()
```

<a id="sym-1242064"></a>

## UUserDefinedStruct::FindPropertyGuidFromName

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 77 · function

```
FGuid UUserDefinedStruct::FindPropertyGuidFromName(const FName PropertyName) const
```

AST · строки 77–87

```
79 Перебор — for (const UE::StructUtils::FUserDefinedPropertyID& Property : PropertyIDs)
81   Если (Property.Name == PropertyName)
83     Возвращает Property.ID
86 Возвращает FGuid()
```

<a id="sym-1242065"></a>

## UUserDefinedStruct::Serialize

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 89 · function

```
void UUserDefinedStruct::Serialize(FStructuredArchive::FRecord Record)
```

AST · строки 89–172

```
91 Вызывает Super::Serialize(Record)
92 Объявляет — FArchive& UnderlyingArchive = Record.GetUnderlyingArchive();
94 Если (HasAnyFlags(RF_ClassDefaultObject))
96   Завершает вызов без значения
99 Вызывает UnderlyingArchive.UsingCustomVersion(FFrameworkObjectVersion::GUID)
101 Если (UnderlyingArchive.CustomVer(FFrameworkObjectVersion::GUID) >= FFrameworkObjectVersion::UserDefinedStructsStoreDefaultInstance)
103   Если (EUserDefinedStructureStatus::UDSS_UpToDate == Status && !(UnderlyingArchive.GetPortFlags() & PPF_Duplicate))
106     Если (!DefaultStructInstance.IsValid() && UnderlyingArchive.IsLoading())
108       Вызывает DefaultStructInstance.Recreate(this)
111     Объявляет — uint8* StructData = DefaultStructInstance.GetStructMemory();
113     Объявляет — FScopedPlaceholderRawContainerTracker TrackStruct(StructData);
114     Вызывает SerializeItem(Record.EnterField(TEXT("Data")), StructData, nullptr)
118     Если (UnderlyingArchive.IsLoading())
120       Вызывает UpdateStructFlags()
125 Ветка препроцессора — #if WITH_EDITOR
126   Если (UnderlyingArchive.IsLoading())
128     Если (UnderlyingArchive.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::UserDefinedStructsBlueprintVisible)
130       Цикл — for (TFieldIterator<FProperty> PropIt(this); PropIt; ++PropIt)
132         Обновляет PropIt->PropertyFlags операцией |= с CPF_BlueprintVisible
136     Если (EUserDefinedStructureStatus::UDSS_UpToDate == Status)
140       Если (EditorData != nullptr)
142         Вызывает UnderlyingArchive.Preload(EditorData)
143         Если (!(UnderlyingArchive.GetPortFlags() & PPF_Duplicate))
145           Если (UUserDefinedStructEditorDataBase* UDSEditorData = Cast<UUserDefinedStructEditorDataBase>(EditorData))
147             Если (!DefaultStructInstance.IsValid())
149               Вызывает UDSEditorData->RecreateDefaultInstance()
151             Иначе
153               Вызывает UDSEditorData->ReinitializeDefaultInstance()
160       Если (!(UnderlyingArchive.GetPortFlags() & PPF_Duplicate))
162         Объявляет — const FUserDefinedStructEditorUtils::EStructureError Result = FUserDefinedStructEditorUtils::IsStructureValid(this, NULL, &ErrorMessage);
163         Если (FUserDefinedStructEditorUtils::EStructureError::Ok != Result)
165           Записывает в Status значение EUserDefinedStructureStatus::UDSS_Error
166           Вызывает UE_LOGF(LogClass, Log, "UUserDefinedStruct.Serialize '%ls' validation: %ls", *GetName(), *ErrorMessage)
```

<a id="sym-1242066"></a>

## UUserDefinedStruct::PostDuplicate

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 176 · function

```
void UUserDefinedStruct::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 176–187

```
178 Вызывает Super::PostDuplicate(bDuplicateForPIE)
179 Если (!bDuplicateForPIE)
181   Записывает в Guid значение FGuid::NewGuid()
183 Если (!bDuplicateForPIE && (GetOuter() != GetTransientPackage()))
185   Вызывает FUserDefinedStructEditorUtils::OnStructureChanged(this)
```

<a id="sym-1242067"></a>

## UUserDefinedStruct::PostLoad

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 189 · function

```
void UUserDefinedStruct::PostLoad()
```

AST · строки 189–194

```
191 Вызывает Super::PostLoad()
193 Вызывает ValidateGuid()
```

<a id="sym-1242068"></a>

## UUserDefinedStruct::PreSaveRoot

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 196 · function

```
void UUserDefinedStruct::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

AST · строки 196–214

```
198 Вызывает Super::PreSaveRoot(ObjectSaveContext)
200 Если (ObjectSaveContext.IsCooking() && (ObjectSaveContext.GetSaveFlags() & SAVE_Optional))
202   Объявляет — UStructCookedMetaData* CookedMetaData = NewCookedMetaData();
203   Вызывает CookedMetaData->CacheMetaData(this)
205   Если (!CookedMetaData->HasMetaData())
207     Вызывает PurgeCookedMetaData()
210 Иначе
212   Вызывает PurgeCookedMetaData()
```

<a id="sym-1242069"></a>

## UUserDefinedStruct::PostSaveRoot

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 216 · function

```
void UUserDefinedStruct::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 216–221

```
218 Вызывает Super::PostSaveRoot(ObjectSaveContext)
220 Вызывает PurgeCookedMetaData()
```

<a id="sym-1242070"></a>

## UUserDefinedStruct::GetAssetRegistryTags

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 223 · function

```
void UUserDefinedStruct::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 223–231

```
225 Вызывает Super::GetAssetRegistryTags(Context)
227 Если (const UUserDefinedStructEditorDataBase* StructEditorData = Cast<const UUserDefinedStructEditorDataBase>(EditorData))
229   Вызывает Context.AddTag(FAssetRegistryTag(TEXT("Tooltip"), StructEditorData->GetTooltip(), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1242071"></a>

## UUserDefinedStruct::ValidateGuid

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 233 · function

```
void UUserDefinedStruct::ValidateGuid()
```

AST · строки 233–247

```
237 Если (!Guid.IsValid() && (GetFName() != NAME_None))
239   Объявляет — const FString HashString = GetFName().ToString();
240   Вызывает ensure(HashString.Len())
242   Объявляет — const uint32 BufferLength = HashString.Len() * sizeof(HashString[0]);
243   Объявляет — uint32 HashBuffer[5];
244   Вызывает FSHA1::HashBuffer(*HashString, BufferLength, reinterpret_cast<uint8*>(HashBuffer))
245   Записывает в Guid значение FGuid(HashBuffer[1], HashBuffer[2], HashBuffer[3], HashBuffer[4])
```

<a id="sym-1242072"></a>

## UUserDefinedStruct::OnChanged

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 249 · function

```
void UUserDefinedStruct::OnChanged()
```

Передаёт управление ChangedEvent.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает ChangedEvent.Broadcast(this)
```

<a id="sym-1242073"></a>

## UUserDefinedStruct::CustomFindProperty

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 256 · function

```
FProperty * UUserDefinedStruct::CustomFindProperty(const FName Name) const
```

AST · строки 256–279

```
258 Ветка препроцессора — #if WITH_EDITOR
260   Если (const UUserDefinedStructEditorDataBase* StructEditorData = Cast<const UUserDefinedStructEditorDataBase>(EditorData))
262     Если (FProperty* EditorProperty = StructEditorData->FindProperty(this, Name))
264       Возвращает EditorProperty
270 Объявляет — FString NameString = Name.ToString();
271 Перебор — for (FProperty* CurrentProp : TFieldRange<FProperty>(this))
273   Если (GetAuthoredNameForField(CurrentProp) == NameString)
275     Возвращает CurrentProp
278 Возвращает nullptr
```

<a id="sym-1242074"></a>

## UUserDefinedStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 281 · function

```
FString UUserDefinedStruct::GetAuthoredNameForField(const FField * Field) const
```

AST · строки 281–314

```
283 Объявляет — const FProperty* Property = CastField<FProperty>(Field);
284 Если (!Property)
286   Возвращает Super::GetAuthoredNameForField(Field)
289 Ветка препроцессора — #if WITH_EDITOR
290   Если (const UUserDefinedStructEditorDataBase* StructEditorData = Cast<const UUserDefinedStructEditorDataBase>(EditorData))
292     Объявляет — const FString EditorName = StructEditorData->GetFriendlyNameForProperty(this, Property);
293     Если (!EditorName.IsEmpty())
295       Возвращает EditorName
300 Объявляет — const int32 GuidStrLen = 32;
301 Объявляет — const int32 MinimalPostfixlen = GuidStrLen + 3;
302 Объявляет — const FString OriginalName = Property->GetName();
303 Если (OriginalName.Len() > MinimalPostfixlen)
305   Объявляет — FString DisplayName = OriginalName.LeftChop(GuidStrLen + 1);
306   Объявляет — int FirstCharToRemove = -1;
307   Объявляет — const bool bCharFound = DisplayName.FindLastChar(TCHAR('_'), FirstCharToRemove);
308   Если (bCharFound && (FirstCharToRemove > 0))
310     Возвращает DisplayName.Mid(0, FirstCharToRemove)
313 Возвращает OriginalName
```

<a id="sym-1242075"></a>

## UUserDefinedStruct::InitializeStructIgnoreDefaults

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 316 · function

```
void UUserDefinedStruct::InitializeStructIgnoreDefaults(void * Dest,int32 ArrayDim) const
```

Передаёт управление Super::InitializeStruct с аргументами Dest, ArrayDim. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает Super::InitializeStruct(Dest, ArrayDim)
```

<a id="sym-1242076"></a>

## UUserDefinedStruct::InitializeStruct

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 321 · function

```
void UUserDefinedStruct::InitializeStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 321–347

```
323 Вызывает check(Dest)
325 Объявляет — const uint8* DefaultInstance = GetDefaultInstance();
326 Если ((StructFlags & STRUCT_IsPlainOldData) == 0 || !DefaultInstance)
328   Вызывает InitializeStructIgnoreDefaults(Dest, ArrayDim)
331 Если (DefaultInstance)
333   Объявляет — int32 Stride = GetStructureSize();
335   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++)
337     Объявляет — void* DestStruct = (uint8*)Dest + (Stride * ArrayIndex);
338     Вызывает CopyScriptStruct(DestStruct, DefaultInstance)
340     Ветка препроцессора — #if WITH_EDITOR
342       Объявляет — FScopedPlaceholderRawContainerTracker TrackStruct(DestStruct);
343       Вызывает FBlueprintSupport::RegisterDeferredDependenciesInStruct(this, DestStruct)
```

<a id="sym-1242077"></a>

## UUserDefinedStruct::SerializeTaggedProperties

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 349 · function

```
void UUserDefinedStruct::SerializeTaggedProperties(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad) const
```

AST · строки 349–388

```
351 Объявляет — bool bTemporarilyEnableDelta = false;
352 Объявляет — FArchive& Ar = Slot.GetUnderlyingArchive();
354 Ветка препроцессора — #if WITH_EDITOR
356   Объявляет — const UUserDefinedStruct* UDDefaultsStruct = Cast<UUserDefinedStruct>(DefaultsStruct);
358   Объявляет — const bool bDuplicate = (0 != (Ar.GetPortFlags() & PPF_Duplicate));
362   Объявляет — const bool bUseNewDefaults = !Defaults && UDDefaultsStruct && (UDDefaultsStruct->GetDefaultInstance() != Data) && !bDuplicate && (Ar.IsSaving() || Ar.IsLoading()) && !Ar.IsCooking();
369   Если (bUseNewDefaults)
371     Записывает в Defaults значение UDDefaultsStruct->GetDefaultInstance()
375   Записывает в bTemporarilyEnableDelta значение bUseNewDefaults && Ar.IsIgnoringArchetypeRef() && Ar.IsIgnoringClassRef() && !Ar.DoDelta()
376   Если (bTemporarilyEnableDelta)
378     Записывает в Ar.ArNoDelta значение false
382 Вызывает Super::SerializeTaggedProperties(Slot, Data, DefaultsStruct, Defaults, BreakRecursionIfFullyLoad)
384 Если (bTemporarilyEnableDelta)
386   Записывает в Ar.ArNoDelta значение true
```

<a id="sym-1242078"></a>

## UUserDefinedStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 390 · function

```
uint32 UUserDefinedStruct::GetStructTypeHash(const void * Src) const
```

Возвращает результат GetUserDefinedStructTypeHash с аргументами Src, this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает GetUserDefinedStructTypeHash(Src, this)
```

<a id="sym-1242079"></a>

## UUserDefinedStruct::RecursivelyPreload

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 395 · function

```
void UUserDefinedStruct::RecursivelyPreload()
```

AST · строки 395–414

```
397 Объявляет — FLinkerLoad* Linker = GetLinker();
398 Если ( Linker && (nullptr == PropertyLink) )
400   Объявляет — TArray<UObject*> AllChildMembers;
401   Вызывает GetObjectsWithOuter(this, AllChildMembers)
402   Цикл — for (int32 Index = 0; Index < AllChildMembers.Num(); ++Index)
404     Объявляет — UObject* Member = AllChildMembers[Index];
405     Вызывает Linker->Preload(Member)
408   Вызывает Linker->Preload(this)
409   Если (nullptr == PropertyLink)
411     Вызывает StaticLink(true)
```

<a id="sym-1242080"></a>

## UUserDefinedStruct::GetCustomGuid

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 416 · function

```
FGuid UUserDefinedStruct::GetCustomGuid() const
```

AST · строки 416–419

```
418 Возвращает Guid
```

<a id="sym-1242081"></a>

## GetPathPostfix

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 421 · function

```
FString GetPathPostfix(const UObject * ForObject)
```

AST · строки 421–428

```
423 Объявляет — FString FullAssetName = ForObject->GetOutermost()->GetPathName();
424 Объявляет — FString AssetName = FPackageName::GetLongPackageAssetName(FullAssetName);
426 Вызывает FullAssetName.RemoveFromEnd(AssetName)
427 Возвращает FString::Printf(TEXT("%u"), GetTypeHash(FullAssetName))
```

<a id="sym-1242082"></a>

## UUserDefinedStruct::GetStructCPPName

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 430 · function

```
FString UUserDefinedStruct::GetStructCPPName(uint32 CPPExportFlags) const
```

AST · строки 430–440

```
432 Если (CPPExportFlags & CPPF_BlueprintCppBackend)
434   Возвращает ::UnicodeToCPPIdentifier(*GetName(), false, GetPrefixCPP()) + GetPathPostfix(this)
436 Иначе
438   Возвращает Super::GetStructCPPName(CPPExportFlags)
```

<a id="sym-1242083"></a>

## UUserDefinedStruct::GetUserDefinedStructTypeHash

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 442 · function

```
uint32 UUserDefinedStruct::GetUserDefinedStructTypeHash(const void * Src,const UScriptStruct * Type)
```

AST · строки 442–494

```
446 Объявляет — const auto ConditionalCombineHash = [](uint32 AccumulatedHash, uint32 CurrentHash) -> uint32 { if (AccumulatedHash != 0) { return HashCombine(AccumulatedHash, CurrentHash); } else { return CurrentHash; } };
458 Объявляет — uint32 ValueHash = 0;
463 Объявляет — bool bHasBoolValues = false;
464 Объявляет — uint64 BoolValues = 0;
466 Цикл — for (TFieldIterator<const FProperty> It(Type); It; ++It)
468   Объявляет — uint32 CurrentHash = 0;
469   Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(*It))
471     Цикл — for (int32 I = 0; I < It->ArrayDim; ++I)
473       Записывает в BoolValues значение (BoolValues << 1) + ( BoolProperty->GetPropertyValue_InContainer(Src, I) ? 1 : 0 )
476   Иначе
476     Если (It->HasAllPropertyFlags(CPF_HasGetValueTypeHash))
478       Цикл — for (int32 I = 0; I < It->ArrayDim; ++I)
480         Объявляет — uint32 Hash = It->GetValueTypeHash(It->ContainerPtrToValuePtr<void>(Src, I));
481         Записывает в CurrentHash значение ConditionalCombineHash(CurrentHash, Hash)
485   Записывает в ValueHash значение ConditionalCombineHash(ValueHash, CurrentHash)
488 Если (bHasBoolValues)
490   Записывает в ValueHash значение ConditionalCombineHash(ValueHash, GetTypeHash(BoolValues))
493 Возвращает ValueHash
```

<a id="sym-1242084"></a>

## UUserDefinedStruct::GetUserDefinedStructTypeHash::__anon9cf38a8f0102

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 447 · function

```
uint32 UUserDefinedStruct::GetUserDefinedStructTypeHash::__anon9cf38a8f0102(uint32 AccumulatedHash, uint32 CurrentHash)
```

Лямбда AST · строки 447–456

```
446 Захват лямбды — []
448 Если (AccumulatedHash != 0)
450   Возвращает HashCombine(AccumulatedHash, CurrentHash)
452 Иначе
454   Возвращает CurrentHash
```

<a id="sym-1242085"></a>

## UUserDefinedStruct::GetDefaultInstance

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 496 · function

```
const uint8 * UUserDefinedStruct::GetDefaultInstance() const
```

AST · строки 496–505

```
498 Если (ensureMsgf(DefaultStructInstance.IsValid(), TEXT("DefaultStructInstance is invalid for '%s'."), *GetPathName()))
500   Объявляет — const UStruct* DefaultStruct = DefaultStructInstance.GetStruct();
501   Вызывает ensureMsgf(DefaultStruct == this, TEXT("DefaultStructInstance struct mismatch: '%s' vs. '%s'"), *GetPathNameSafe(DefaultStruct), *GetPathName())
504 Возвращает DefaultStructInstance.GetStructMemory()
```

<a id="sym-1242086"></a>

## UUserDefinedStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 507 · function

```
void UUserDefinedStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 507–518

```
509 Объявляет — UUserDefinedStruct* This = CastChecked<UUserDefinedStruct>(InThis);
510 Вызывает ensure(!This->DefaultStructInstance.IsValid() || This->DefaultStructInstance.GetStruct() == This)
512 Если (uint8* StructData = This->DefaultStructInstance.GetStructMemory())
514   Вызывает Collector.AddPropertyReferences(This, StructData, This)
517 Вызывает Super::AddReferencedObjects(This, Collector)
```

<a id="sym-1242087"></a>

## UUserDefinedStruct::UpdateStructFlags

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 519 · function

```
void UUserDefinedStruct::UpdateStructFlags()
```

AST · строки 519–600

```
523 Объявляет — bool bIsZeroConstruct = true;
525 Объявляет — uint8* StructData = DefaultStructInstance.GetStructMemory();
526 Если (StructData)
528   Объявляет — int32 Size = GetStructureSize();
529   Цикл — for (int32 Index = 0; Index < Size; Index++)
531     Если (StructData[Index])
533       Записывает в bIsZeroConstruct значение false
534       Выходит из ближайшего цикла или switch — break;
539 Если (bIsZeroConstruct)
541   Цикл — for (TFieldIterator<FProperty> It(this); It; ++It)
543     Объявляет — FProperty* Property = *It;
544     Если (Property && !Property->HasAnyPropertyFlags(CPF_ZeroConstructor))
546       Записывает в bIsZeroConstruct значение false
547       Выходит из ближайшего цикла или switch — break;
555 Объявляет — bool bIsPOD = true;
557 Цикл — for (TFieldIterator<FProperty> It(this); It; ++It)
559   Объявляет — FProperty* Property = *It;
560   Если (Property && !Property->HasAnyPropertyFlags(CPF_IsPlainOldData))
562     Записывает в bIsPOD значение false
563     Выходит из ближайшего цикла или switch — break;
568 Объявляет — bool bHasNoDtor = bIsPOD;
570 Если (!bHasNoDtor)
573   Записывает в bHasNoDtor значение true
574   Цикл — for (TFieldIterator<FProperty> It(this); It; ++It)
576     Объявляет — FProperty* Property = *It;
577     Если (Property && !Property->HasAnyPropertyFlags(CPF_NoDestructor))
579       Записывает в bHasNoDtor значение false
580       Выходит из ближайшего цикла или switch — break;
586 Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_ZeroConstructor | STRUCT_IsPlainOldData | STRUCT_NoDestructor)
587 Если (!bIsZeroConstruct)
589   Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_ZeroConstructor)
591 Если (!bIsPOD)
593   Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_IsPlainOldData)
595 Если (!bHasNoDtor)
597   Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_NoDestructor)
```

<a id="sym-1242088"></a>

## UUserDefinedStruct::GetCookedMetaDataClass

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 603 · function

```
TSubclassOf<UStructCookedMetaData> UUserDefinedStruct::GetCookedMetaDataClass() const
```

Возвращает результат UStructCookedMetaData::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–606

```
605 Возвращает UStructCookedMetaData::StaticClass()
```

<a id="sym-1242089"></a>

## UUserDefinedStruct::NewCookedMetaData

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 608 · function

```
UStructCookedMetaData * UUserDefinedStruct::NewCookedMetaData()
```

AST · строки 608–615

```
610 Если (!CachedCookedMetaDataPtr)
612   Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::NewCookedMetaData<UStructCookedMetaData>(this, "CookedStructMetaData", GetCookedMetaDataClass())
614 Возвращает CachedCookedMetaDataPtr
```

<a id="sym-1242090"></a>

## UUserDefinedStruct::FindCookedMetaData

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 617 · function

```
const UStructCookedMetaData * UUserDefinedStruct::FindCookedMetaData()
```

AST · строки 617–624

```
619 Если (!CachedCookedMetaDataPtr)
621   Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::FindCookedMetaData<UStructCookedMetaData>(this, TEXT("CookedStructMetaData"))
623 Возвращает CachedCookedMetaDataPtr
```

<a id="sym-1242091"></a>

## UUserDefinedStruct::PurgeCookedMetaData

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStruct.cpp, строка 626 · function

```
void UUserDefinedStruct::PurgeCookedMetaData()
```

AST · строки 626–632

```
628 Если (CachedCookedMetaDataPtr)
630   Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UStructCookedMetaData>(CachedCookedMetaDataPtr)
```

<a id="sym-1242092"></a>

## __anonb812edc70111::IsObjPropertyValid

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStructEditorUtils.cpp, строка 18 · function

```
bool __anonb812edc70111::IsObjPropertyValid(const FProperty * Property)
```

AST · строки 18–35

```
20 Если (const FInterfaceProperty* InterfaceProperty = CastField<const FInterfaceProperty>(Property))
22   Возвращает InterfaceProperty->InterfaceClass != nullptr
25 Если (const FArrayProperty* ArrayProperty = CastField<const FArrayProperty>(Property))
27   Возвращает ArrayProperty->Inner && IsObjPropertyValid(ArrayProperty->Inner)
30 Если (const FObjectProperty* ObjectProperty = CastField<const FObjectProperty>(Property))
32   Возвращает ObjectProperty->PropertyClass != nullptr
34 Возвращает true
```

<a id="sym-1242093"></a>

## FUserDefinedStructEditorUtils::OnStructureChanged

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStructEditorUtils.cpp, строка 39 · function

```
void FUserDefinedStructEditorUtils::OnStructureChanged(UUserDefinedStruct * Struct)
```

AST · строки 39–45

```
41 Если (Struct)
43   Вызывает OnUserDefinedStructChanged.ExecuteIfBound(Struct)
```

<a id="sym-1242094"></a>

## FUserDefinedStructEditorUtils::IsStructureValid

Source/Runtime/CoreUObject/Private/StructUtils/UserDefinedStructEditorUtils.cpp, строка 47 · function

```
FUserDefinedStructEditorUtils::EStructureError FUserDefinedStructEditorUtils::IsStructureValid(const UScriptStruct * Struct,const UStruct * RecursionParent,FString * OutMsg)
```

AST · строки 47–153

```
49 Вызывает check(Struct)
50 Если (Struct == RecursionParent)
52   Если (OutMsg)
54     Записывает в *OutMsg значение FText::Format(LOCTEXT("StructureRecursionFmt", "Recursion: Recursion: Struct cannot have itself or a nested struct member referencing itself as a member variable. Struct '{0}', recursive parent '{1}'"), FText::FromString(Struct->GetFullName()), FText::FromString(RecursionParent->GetFullName())).ToString()
57   Возвращает EStructureError::Recursion
60 Объявляет — const UScriptStruct* FallbackStruct = GetFallbackStruct();
61 Если (Struct == FallbackStruct)
63   Если (OutMsg)
65     Записывает в *OutMsg значение LOCTEXT("StructureUnknown", "Struct unknown (deleted?)").ToString()
67   Возвращает EStructureError::FallbackStruct
70 Если (Struct->GetStructureSize() <= 0)
72   Если (OutMsg)
74     Записывает в *OutMsg значение FText::Format(LOCTEXT("StructureSizeIsZeroFmt", "Struct '{0}' is empty"), FText::FromString(Struct->GetFullName())).ToString()
76   Возвращает EStructureError::EmptyStructure
79 Если (const UUserDefinedStruct* UDStruct = Cast<const UUserDefinedStruct>(Struct))
81   Если (UDStruct->Status != EUserDefinedStructureStatus::UDSS_UpToDate)
83     Если (OutMsg)
85       Записывает в *OutMsg значение FText::Format(LOCTEXT("StructureNotCompiledFmt", "Struct '{0}' is not compiled"), FText::FromString(Struct->GetFullName())).ToString()
87     Возвращает EStructureError::NotCompiled
90   Цикл — for (const FProperty* P = Struct->PropertyLink; P; P = P->PropertyLinkNext)
92     Объявляет — const FStructProperty* StructProp = CastField<const FStructProperty>(P);
93     Если (nullptr == StructProp)
95       Если (const FArrayProperty* ArrayProp = CastField<const FArrayProperty>(P))
97         Записывает в StructProp значение CastField<const FStructProperty>(ArrayProp->Inner)
101     Если (StructProp)
103       Если ((NULL == StructProp->Struct) || (FallbackStruct == StructProp->Struct))
105         Если (OutMsg)
107           Записывает в *OutMsg значение FText::Format( LOCTEXT("StructureUnknownPropertyFmt", "Struct unknown (deleted?). Parent '{0}' Property: '{1}'"), FText::FromString(Struct->GetFullName()), FText::FromString(StructProp->GetName()) ).ToString()
113         Возвращает EStructureError::FallbackStruct
116       Объявляет — FString OutMsgInner;
117       Объявляет — const EStructureError Result = IsStructureValid( StructProp->Struct, RecursionParent ? RecursionParent : Struct, OutMsg ? &OutMsgInner : nullptr);
121       Если (EStructureError::Ok != Result)
123         Если (OutMsg)
125           Записывает в *OutMsg значение FText::Format( LOCTEXT("StructurePropertyErrorTemplateFmt", "Struct '{0}' Property '{1}' Error ( {2} )"), FText::FromString(Struct->GetFullName()), FText::FromString(StructProp->GetName()), FText::FromString(OutMsgInner) ).ToString()
132         Возвращает Result
137     Если (!IsObjPropertyValid(P))
139       Если (OutMsg)
141         Записывает в *OutMsg значение FText::Format( LOCTEXT("StructureUnknownObjectPropertyFmt", "Invalid object property. Structure '{0}' Property: '{1}'"), FText::FromString(Struct->GetFullName()), FText::FromString(P->GetName()) ).ToString()
147       Возвращает EStructureError::NotCompiled
152 Возвращает EStructureError::Ok
```

<a id="sym-1242095"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/Templates/Casts.cpp, строка 5 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCasts,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1242096"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/Templates/Casts.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogCasts)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1242097"></a>

## CastLogError

Source/Runtime/CoreUObject/Private/Templates/Casts.cpp, строка 8 · function

```
void CastLogError(const TCHAR * FromType,const TCHAR * ToType)
```

AST · строки 8–12

```
10 Вызывает UE_LOGF(LogCasts, Fatal, "Cast of %ls to %ls failed", FromType, ToType)
11 Цикл — for(;;)
11   Операция — ;
```

<a id="sym-1242098"></a>

## FAssetRegistryTagsContextData::FAssetRegistryTagsContextData

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 9 · function

```
FAssetRegistryTagsContextData::FAssetRegistryTagsContextData(const UObject * CallTarget,EAssetRegistryTagsCaller InCaller)
```

AST · строки 9–14

```
11 Инициализирует — : Object(CallTarget) , Caller(InCaller)
13 Пустое тело функции.
```

<a id="sym-1242099"></a>

## FAssetRegistryTagsContext::FAssetRegistryTagsContext

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 16 · function

```
FAssetRegistryTagsContext::FAssetRegistryTagsContext(FAssetRegistryTagsContextData & InData)
```

AST · строки 16–19

```
17 Инициализирует — : Data(InData)
18 Пустое тело функции.
```

<a id="sym-1242100"></a>

## FAssetRegistryTagsContext::FAssetRegistryTagsContext

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 21 · function

```
FAssetRegistryTagsContext::FAssetRegistryTagsContext(const FAssetRegistryTagsContext & Other)
```

AST · строки 21–24

```
22 Инициализирует — : Data(Other.Data)
23 Пустое тело функции.
```

<a id="sym-1242101"></a>

## FAssetRegistryTagsContext::GetObject

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 26 · function

```
const UObject * FAssetRegistryTagsContext::GetObject() const
```

AST · строки 26–29

```
28 Возвращает Data.Object
```

<a id="sym-1242102"></a>

## FAssetRegistryTagsContext::GetCaller

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 31 · function

```
EAssetRegistryTagsCaller FAssetRegistryTagsContext::GetCaller() const
```

AST · строки 31–34

```
33 Возвращает Data.Caller
```

<a id="sym-1242103"></a>

## FAssetRegistryTagsContext::IsFullUpdate

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 36 · function

```
bool FAssetRegistryTagsContext::IsFullUpdate() const
```

AST · строки 36–39

```
38 Возвращает Data.Caller == EAssetRegistryTagsCaller::FullUpdate || Data.bFullUpdateRequested
```

<a id="sym-1242104"></a>

## FAssetRegistryTagsContext::IsSaving

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 41 · function

```
bool FAssetRegistryTagsContext::IsSaving() const
```

Результат определяет оператор == для левого операнда Data.Caller и правого операнда EAssetRegistryTagsCaller::SavePackage.

AST · строки 41–44

```
43 Возвращает Data.Caller == EAssetRegistryTagsCaller::SavePackage
```

<a id="sym-1242105"></a>

## FAssetRegistryTagsContext::IsProceduralSave

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 46 · function

```
bool FAssetRegistryTagsContext::IsProceduralSave() const
```

AST · строки 46–49

```
48 Возвращает Data.bProceduralSave
```

<a id="sym-1242106"></a>

## FAssetRegistryTagsContext::IsCooking

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 51 · function

```
bool FAssetRegistryTagsContext::IsCooking() const
```

Результат определяет оператор != для левого операнда Data.TargetPlatform и правого операнда nullptr.

AST · строки 51–54

```
53 Возвращает Data.TargetPlatform != nullptr
```

<a id="sym-1242107"></a>

## FAssetRegistryTagsContext::GetTargetPlatform

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 56 · function

```
const ITargetPlatform * FAssetRegistryTagsContext::GetTargetPlatform() const
```

AST · строки 56–59

```
58 Возвращает Data.TargetPlatform
```

<a id="sym-1242108"></a>

## FAssetRegistryTagsContext::IsCookByTheBook

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 61 · function

```
bool FAssetRegistryTagsContext::IsCookByTheBook() const
```

Результат определяет оператор == для левого операнда Data.CookType и правого операнда UE::Cook::ECookType::ByTheBook.

AST · строки 61–64

```
63 Возвращает Data.CookType == UE::Cook::ECookType::ByTheBook
```

<a id="sym-1242109"></a>

## FAssetRegistryTagsContext::IsCookOnTheFly

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 66 · function

```
bool FAssetRegistryTagsContext::IsCookOnTheFly() const
```

Результат определяет оператор == для левого операнда Data.CookType и правого операнда UE::Cook::ECookType::OnTheFly.

AST · строки 66–69

```
68 Возвращает Data.CookType == UE::Cook::ECookType::OnTheFly
```

<a id="sym-1242110"></a>

## FAssetRegistryTagsContext::IsCookTypeUnknown

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 71 · function

```
bool FAssetRegistryTagsContext::IsCookTypeUnknown() const
```

Результат определяет оператор == для левого операнда Data.CookType и правого операнда UE::Cook::ECookType::Unknown.

AST · строки 71–74

```
73 Возвращает Data.CookType == UE::Cook::ECookType::Unknown
```

<a id="sym-1242111"></a>

## FAssetRegistryTagsContext::GetCookType

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 76 · function

```
UE::Cook::ECookType FAssetRegistryTagsContext::GetCookType() const
```

AST · строки 76–79

```
78 Возвращает Data.CookType
```

<a id="sym-1242112"></a>

## FAssetRegistryTagsContext::GetCookingDLC

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 81 · function

```
UE::Cook::ECookingDLC FAssetRegistryTagsContext::GetCookingDLC() const
```

AST · строки 81–84

```
83 Возвращает Data.CookingDLC
```

<a id="sym-1242113"></a>

## FAssetRegistryTagsContext::FindOrAddTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 86 · function

```
UObject::FAssetRegistryTag & FAssetRegistryTagsContext::FindOrAddTag(FName TagName,bool * bOutAlreadyExists)
```

Границы Ctags · строки 86–89

```
88 Возвращает FindOrAddTagInternal(TagName, FStringView(), bOutAlreadyExists)
```

<a id="sym-1242114"></a>

## FAssetRegistryTagsContext::FindTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 91 · function

```
UObject::FAssetRegistryTag * FAssetRegistryTagsContext::FindTag(FName TagName)
```

AST · строки 91–94

```
93 Возвращает FindTagInternal(TagName, FStringView())
```

<a id="sym-1242115"></a>

## FAssetRegistryTagsContext::ContainsTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 96 · function

```
bool FAssetRegistryTagsContext::ContainsTag(FName TagName) const
```

AST · строки 96–99

```
98 Возвращает ContainsTagInternal(TagName, FStringView())
```

<a id="sym-1242116"></a>

## FAssetRegistryTagsContext::AddTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 101 · function

```
void FAssetRegistryTagsContext::AddTag(UObject::FAssetRegistryTag TagResult)
```

AST · строки 101–104

```
103 Вызывает AddTagInternal(MoveTemp(TagResult), FStringView())
```

<a id="sym-1242117"></a>

## FAssetRegistryTagsContext::RemoveTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 106 · function

```
void FAssetRegistryTagsContext::RemoveTag(FName TagName)
```

AST · строки 106–109

```
108 Вызывает RemoveTagInternal(TagName, FStringView())
```

<a id="sym-1242118"></a>

## FAssetRegistryTagsContext::GetNumTags

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 111 · function

```
int32 FAssetRegistryTagsContext::GetNumTags() const
```

Возвращает результат Data.Tags.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Data.Tags.Num()
```

<a id="sym-1242119"></a>

## FAssetRegistryTagsContext::EnumerateTags

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 116 · function

```
void FAssetRegistryTagsContext::EnumerateTags(TFunctionRef<void (const UObject::FAssetRegistryTag &)> Visitor) const
```

AST · строки 116–122

```
118 Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& Pair : Data.Tags)
120   Вызывает Visitor(Pair.Value)
```

<a id="sym-1242120"></a>

## FAssetRegistryTagsContext::WantsBundleResult

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 124 · function

```
bool FAssetRegistryTagsContext::WantsBundleResult() const
```

AST · строки 124–127

```
126 Возвращает Data.bWantsBundleResult
```

<a id="sym-1242121"></a>

## FAssetRegistryTagsContext::GetBundleResult

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 129 · function

```
const FAssetBundleData * FAssetRegistryTagsContext::GetBundleResult()
```

AST · строки 129–132

```
131 Возвращает Data.BundleResult
```

<a id="sym-1242122"></a>

## FAssetRegistryTagsContext::SetBundleResult

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 134 · function

```
void FAssetRegistryTagsContext::SetBundleResult(const FAssetBundleData * InBundleResult)
```

Выполняет присваивание Data.BundleResult из InBundleResult. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в Data.BundleResult значение InBundleResult
```

<a id="sym-1242123"></a>

## FAssetRegistryTagsContext::WantsCookTags

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 139 · function

```
bool FAssetRegistryTagsContext::WantsCookTags() const
```

AST · строки 139–142

```
141 Возвращает Data.bWantsCookTags
```

<a id="sym-1242124"></a>

## FAssetRegistryTagsContext::FindOrAddCookTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 144 · function

```
UObject::FAssetRegistryTag & FAssetRegistryTagsContext::FindOrAddCookTag(FName TagName,bool * bOutAlreadyExists)
```

Границы Ctags · строки 144–153

```
146 Если (!WantsCookTags())
148   Объявляет — static UObject::FAssetRegistryTag PlaceholderTag;
149   Записывает в PlaceholderTag.Name значение TagName
150   Возвращает PlaceholderTag
152 Возвращает FindOrAddTagInternal(TagName, UE::AssetRegistry::CookTagPrefix, bOutAlreadyExists)
```

<a id="sym-1242125"></a>

## FAssetRegistryTagsContext::FindCookTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 155 · function

```
UObject::FAssetRegistryTag * FAssetRegistryTagsContext::FindCookTag(FName TagName)
```

AST · строки 155–162

```
157 Если (!WantsCookTags())
159   Возвращает nullptr
161 Возвращает FindTagInternal(TagName, UE::AssetRegistry::CookTagPrefix)
```

<a id="sym-1242126"></a>

## FAssetRegistryTagsContext::ContainsCookTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 164 · function

```
bool FAssetRegistryTagsContext::ContainsCookTag(FName TagName) const
```

AST · строки 164–171

```
166 Если (!WantsCookTags())
168   Возвращает false
170 Возвращает ContainsTagInternal(TagName, UE::AssetRegistry::CookTagPrefix)
```

<a id="sym-1242127"></a>

## FAssetRegistryTagsContext::AddCookTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 173 · function

```
void FAssetRegistryTagsContext::AddCookTag(UObject::FAssetRegistryTag TagResult)
```

AST · строки 173–180

```
175 Если (!WantsCookTags())
177   Завершает вызов без значения
179 Вызывает AddTagInternal(MoveTemp(TagResult), UE::AssetRegistry::CookTagPrefix)
```

<a id="sym-1242128"></a>

## FAssetRegistryTagsContext::RemoveCookTag

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 182 · function

```
void FAssetRegistryTagsContext::RemoveCookTag(FName TagName)
```

AST · строки 182–189

```
184 Если (!WantsCookTags())
186   Завершает вызов без значения
188 Вызывает RemoveTagInternal(TagName, UE::AssetRegistry::CookTagPrefix)
```

<a id="sym-1242129"></a>

## FAssetRegistryTagsContext::TryValidateTagName

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 191 · function

```
bool FAssetRegistryTagsContext::TryValidateTagName(FName TagName) const
```

AST · строки 191–208

```
193 Объявляет — using namespace UE::AssetRegistry;
195 Если (!ensureMsgf(!TagName.IsNone(), TEXT("Invalid empty TagName passed to FAssetRegistryTagsContext.")))
197   Возвращает false
199 Объявляет — TStringBuilder<64> TagNameStr(InPlace, TagName);
200 Объявляет — bool bProtectedKeyword = FStringView(TagNameStr).StartsWith(CookTagPrefix, ESearchCase::IgnoreCase);
201 Если (!ensureMsgf(!bProtectedKeyword, TEXT("Invalid TagName %s that starts with protected keyword %.*s passed to FAssetRegistryTagsContext."), *TagNameStr, CookTagPrefix.Len(), CookTagPrefix.GetData()))
205   Возвращает false
207 Возвращает true
```

<a id="sym-1242130"></a>

## FAssetRegistryTagsContext::TransformTagName

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 210 · function

```
FName FAssetRegistryTagsContext::TransformTagName(FName TagName,FStringView PrefixToAdd,bool bCreateNameIfDoesNotExist) const
```

AST · строки 210–222

```
212 Если (!TryValidateTagName(TagName))
214   Возвращает NAME_None
216 Если (!PrefixToAdd.IsEmpty())
218   Объявляет — TStringBuilder<64> TagNameStr(InPlace, PrefixToAdd, TagName);
219   Записывает в TagName значение FName(TagNameStr, bCreateNameIfDoesNotExist ? FNAME_Add : FNAME_Find)
221 Возвращает TagName
```

<a id="sym-1242131"></a>

## FAssetRegistryTagsContext::FindOrAddTagInternal

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 224 · function

```
UObject::FAssetRegistryTag & FAssetRegistryTagsContext::FindOrAddTagInternal(FName TagName,FStringView PrefixToAdd,bool * bOutAlreadyExists)
```

Границы Ctags · строки 224–255

```
226 Записывает в TagName значение TransformTagName(TagName, PrefixToAdd)
227 Если (TagName.IsNone())
229   Объявляет — static UObject::FAssetRegistryTag ErrorResult;
230   Записывает в ErrorResult.Name значение TagName
231   Если (bOutAlreadyExists)
233     Записывает в *bOutAlreadyExists значение false
235   Возвращает ErrorResult
238 Объявляет — UObject::FAssetRegistryTag& Result = Data.Tags.FindOrAdd(TagName);
239 Если (Result.Name != TagName)
241   Записывает в Result.Name значение TagName
242   Если (bOutAlreadyExists)
244     Записывает в *bOutAlreadyExists значение false
247 Иначе
249   Если (bOutAlreadyExists)
251     Записывает в *bOutAlreadyExists значение true
254 Возвращает Result
```

<a id="sym-1242132"></a>

## FAssetRegistryTagsContext::FindTagInternal

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 257 · function

```
UObject::FAssetRegistryTag * FAssetRegistryTagsContext::FindTagInternal(FName TagName,FStringView PrefixToAdd)
```

AST · строки 257–266

```
259 Записывает в TagName значение TransformTagName(TagName, PrefixToAdd, false)
260 Если (TagName.IsNone())
262   Возвращает nullptr
265 Возвращает Data.Tags.Find(TagName)
```

<a id="sym-1242133"></a>

## FAssetRegistryTagsContext::ContainsTagInternal

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 268 · function

```
bool FAssetRegistryTagsContext::ContainsTagInternal(FName TagName,FStringView PrefixToAdd) const
```

AST · строки 268–277

```
270 Записывает в TagName значение TransformTagName(TagName, PrefixToAdd, false)
271 Если (TagName.IsNone())
273   Возвращает false
276 Возвращает Data.Tags.Contains(TagName)
```

<a id="sym-1242134"></a>

## FAssetRegistryTagsContext::AddTagInternal

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 279 · function

```
void FAssetRegistryTagsContext::AddTagInternal(UObject::FAssetRegistryTag && TagResult,FStringView PrefixToAdd)
```

AST · строки 279–289

```
281 Объявляет — FName TagName = TransformTagName(TagResult.Name, PrefixToAdd);
282 Если (TagName.IsNone())
284   Завершает вызов без значения
286 Объявляет — UObject::FAssetRegistryTag& AddedTag = Data.Tags.FindOrAdd(TagName);
287 Записывает в AddedTag значение MoveTemp(TagResult)
288 Записывает в AddedTag.Name значение TagName
```

<a id="sym-1242135"></a>

## FAssetRegistryTagsContext::RemoveTagInternal

Source/Runtime/CoreUObject/Private/UObject/AssetRegistryTagsContext.cpp, строка 291 · function

```
void FAssetRegistryTagsContext::RemoveTagInternal(FName TagName,FStringView PrefixToAdd)
```

AST · строки 291–299

```
293 Записывает в TagName значение TransformTagName(TagName, PrefixToAdd, false)
294 Если (TagName.IsNone())
296   Завершает вызов без значения
298 Вызывает Data.Tags.Remove(TagName)
```

<a id="sym-1242136"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 92 · prototype

```
DEFINE_LOG_CATEGORY(LogScriptSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1242137"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 93 · prototype

```
DEFINE_LOG_CATEGORY(LogClass)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1242138"></a>

## LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 95 · prototype

```
LLM_DEFINE_TAG(UObject_UClass)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1242139"></a>

## __underlying_type

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 105 · prototype

```
PRAGMA_DISABLE_SHADOW_VARIABLE_WARNINGS static_assert (sizeof ()==sizeof (uint32),"expecting ClassFlags enum to fit in a uint32") __underlying_type(EClassFlags)
```

Комментарий исходника

```
If we end up pushing class flags out beyond a uint32, there are various places
casting it to uint32 that need to be fixed up (mostly printfs but also some serialization code)
```

<a id="sym-1242140"></a>

## InternalSafeGetTokenStreamDirtyFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 119 · function

```
FThreadSafeBool & InternalSafeGetTokenStreamDirtyFlag()
```

Границы Ctags · строки 119–123

```
121 Объявляет — static FThreadSafeBool TokenStreamDirty(true);
122 Возвращает TokenStreamDirty
```

<a id="sym-1242141"></a>

## InitializePrivateStaticClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 129 · function

```
void InitializePrivateStaticClass(class UClass * (* TClass_StaticClassFn)(),class UClass * TClass_Super_StaticClass,class UClass * TClass_PrivateStaticClass,class UClass * TClass_WithinClass_StaticClass,const TCHAR * PackageName,const TCHAR * Name)
```

AST · строки 129–157

```
138 Вызывает TRACE_LOADTIME_CLASS_INFO(TClass_PrivateStaticClass, Name)
141 Если (TClass_Super_StaticClass != TClass_PrivateStaticClass)
143   Вызывает TClass_PrivateStaticClass->SetSuperStruct(TClass_Super_StaticClass)
145 Иначе
147   Вызывает TClass_PrivateStaticClass->SetSuperStruct(NULL)
149 Записывает в TClass_PrivateStaticClass->ClassWithin значение TClass_WithinClass_StaticClass
152 Вызывает TClass_PrivateStaticClass->RegisterDependencies()
155 Вызывает TClass_PrivateStaticClass->Register(TClass_StaticClassFn, PackageName, Name)
```

<a id="sym-1242142"></a>

## FNativeFunctionRegistrar::RegisterFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 160 · function

```
void FNativeFunctionRegistrar::RegisterFunction(class UClass * Class,const ANSICHAR * InName,FNativeFuncPtr InPointer)
```

Передаёт управление Class->AddNativeFunction с аргументами InName, InPointer. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Class->AddNativeFunction(InName, InPointer)
```

<a id="sym-1242143"></a>

## FNativeFunctionRegistrar::RegisterFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 165 · function

```
void FNativeFunctionRegistrar::RegisterFunction(class UClass * Class,const WIDECHAR * InName,FNativeFuncPtr InPointer)
```

Передаёт управление Class->AddNativeFunction с аргументами InName, InPointer. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает Class->AddNativeFunction(InName, InPointer)
```

<a id="sym-1242144"></a>

## FNativeFunctionRegistrar::RegisterFunctions

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 171 · function

```
void FNativeFunctionRegistrar::RegisterFunctions(class UClass * Class,TConstArrayView<UE::CodeGen::FClassNativeFunction> InFunctions)
```

AST · строки 171–178

```
173 Перебор — for (const UE::CodeGen::FClassNativeFunction& Function : InFunctions)
175   Вызывает Class->AddNativeFunction(UTF8_TO_TCHAR(Function.NameUTF8), Function.Pointer)
```

<a id="sym-1242145"></a>

## FNativeFunctionRegistrar::RegisterFunctions

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 179 · function

```
void FNativeFunctionRegistrar::RegisterFunctions(class UClass * Class,const FNameNativePtrPair * InArray,int32 NumFunctions)
```

AST · строки 179–185

```
181 Цикл — for (; NumFunctions; ++InArray, --NumFunctions)
183   Вызывает Class->AddNativeFunction(UTF8_TO_TCHAR(InArray->NameUTF8), InArray->Pointer)
```

<a id="sym-1242146"></a>

## UField::UField

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 192 · function

```
UField::UField(EStaticConstructor,EObjectFlags InFlags)
```

AST · строки 192–195

```
193 Инициализирует — : UObject( EC_StaticConstructor, InFlags ) , Next( NULL )
195 Пустое тело функции.
```

<a id="sym-1242147"></a>

## UField::GetOwnerClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 197 · function

```
UClass * UField::GetOwnerClass() const
```

AST · строки 197–209

```
199 Объявляет — UClass* OwnerClass = NULL;
200 Объявляет — UObject* TestObject = const_cast<UField*>(this);
202 Цикл с условием — while ((TestObject != NULL) && (OwnerClass == NULL))
204   Записывает в OwnerClass значение dynamic_cast<UClass*>(TestObject)
205   Записывает в TestObject значение TestObject->GetOuter()
208 Возвращает OwnerClass
```

<a id="sym-1242148"></a>

## UField::GetOwnerStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 211 · function

```
UStruct * UField::GetOwnerStruct() const
```

AST · строки 211–226

```
213 Объявляет — const UObject* Obj = this;
214 Тело цикла — do
216   Если (const UStruct* Result = dynamic_cast<const UStruct*>(Obj))
218     Возвращает const_cast<UStruct*>(Result)
221   Записывает в Obj значение Obj->GetOuter()
214 Условие продолжения — (Obj)
225 Возвращает nullptr
```

<a id="sym-1242149"></a>

## UField::GetAuthoredName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 228 · function

```
FString UField::GetAuthoredName() const
```

AST · строки 228–236

```
230 Объявляет — UStruct* Struct = GetOwnerStruct();
231 Если (Struct)
233   Возвращает Struct->GetAuthoredNameForField(this)
235 Возвращает FString()
```

<a id="sym-1242150"></a>

## UField::Bind

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 238 · function

```
void UField::Bind()
```

AST · строки 238–240

```
239 Пустое тело функции.
```

<a id="sym-1242151"></a>

## UField::PostLoad

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 242 · function

```
void UField::PostLoad()
```

AST · строки 242–246

```
244 Вызывает Super::PostLoad()
245 Вызывает Bind()
```

<a id="sym-1242152"></a>

## UField::NeedsLoadForClient

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 248 · function

```
bool UField::NeedsLoadForClient() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–252

```
251 Возвращает true
```

<a id="sym-1242153"></a>

## UField::NeedsLoadForServer

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 254 · function

```
bool UField::NeedsLoadForServer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 254–257

```
256 Возвращает true
```

<a id="sym-1242154"></a>

## UField::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 259 · function

```
void UField::Serialize(FArchive & Ar)
```

AST · строки 259–267

```
261 Вызывает Super::Serialize( Ar )
262 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
263 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::RemoveUField_Next)
265   Операция — Ar << Next
```

<a id="sym-1242155"></a>

## UField::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 269 · function

```
void UField::AddCppProperty(FProperty * Property)
```

Передаёт управление UE_LOGF с аргументами LogClass, Fatal,"UField::AddCppProperty". Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает UE_LOGF(LogClass, Fatal,"UField::AddCppProperty")
```

<a id="sym-1242156"></a>

## FDisplayNameHelper::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 278 · function

```
FString FDisplayNameHelper::Get(const UObject & Object)
```

AST · строки 278–295

```
280 Объявляет — const UClass* Class = Cast<const UClass>(&Object);
281 Если (Class && !Class->HasAnyClassFlags(CLASS_Native))
283   Объявляет — FString Name = Object.GetName();
284   Вызывает Name.RemoveFromEnd(TEXT("_C"))
285   Вызывает Name.RemoveFromStart(TEXT("SKEL_"))
286   Возвращает Name
294 Возвращает Object.GetName()
```

<a id="sym-1242157"></a>

## UField::GetDisplayNameText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 303 · function

```
FText UField::GetDisplayNameText() const
```

AST · строки 303–317

```
305 Объявляет — static const FTextKey Namespace = TEXT("UObjectDisplayNames");
306 Объявляет — static const FName NAME_DisplayName("DisplayName");
308 Объявляет — const FString Key = GetFullGroupName(false);
310 Объявляет — FString NativeDisplayName = GetMetaData(NAME_DisplayName);
311 Если (NativeDisplayName.IsEmpty())
313   Записывает в NativeDisplayName значение FName::NameToDisplayString(FDisplayNameHelper::Get(*this), false)
316 Возвращает FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(NativeDisplayName))
```

<a id="sym-1242158"></a>

## UField::GetToolTipText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 324 · function

```
FText UField::GetToolTipText(bool bShortTooltip) const
```

AST · строки 324–365

```
326 Объявляет — bool bFoundShortTooltip = false;
327 Объявляет — static const FName NAME_Tooltip("Tooltip");
328 Объявляет — static const FName NAME_ShortTooltip("ShortTooltip");
329 Объявляет — FText LocalizedToolTip;
330 Объявляет — FString NativeToolTip;
332 Если (bShortTooltip)
334   Записывает в NativeToolTip значение GetMetaData(NAME_ShortTooltip)
335   Если (NativeToolTip.IsEmpty())
337     Записывает в NativeToolTip значение GetMetaData(NAME_Tooltip)
339   Иначе
341     Записывает в bFoundShortTooltip значение true
344 Иначе
346   Записывает в NativeToolTip значение GetMetaData(NAME_Tooltip)
349 Объявляет — const FString Namespace = bFoundShortTooltip ? TEXT("UObjectShortTooltips") : TEXT("UObjectToolTips");
350 Объявляет — const FString Key = GetFullGroupName(false);
351 Если ( !FText::FindTextInLiveTable_Advanced( Namespace, Key, /*OUT*/LocalizedToolTip, &NativeToolTip ) )
353   Если (NativeToolTip.IsEmpty())
355     Возвращает GetDisplayNameText()
357   Иначе
357     Если (!bShortTooltip && IsNative())
359       Вызывает FormatNativeToolTip(NativeToolTip, true)
361   Записывает в LocalizedToolTip значение FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(NativeToolTip))
364 Возвращает LocalizedToolTip
```

<a id="sym-1242159"></a>

## UField::FormatNativeToolTip

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 367 · function

```
void UField::FormatNativeToolTip(FString & ToolTipString,bool bRemoveExtraSections)
```

AST · строки 367–426

```
370 Объявляет — static const FString DoxygenSee("@see");
371 Объявляет — static const FString TooltipSee("See:");
372 Вызывает ToolTipString.ReplaceInline(*DoxygenSee, *TooltipSee)
374 Объявляет — bool bCurrentLineIsEmpty = true;
375 Объявляет — int32 EmptyLineCount = 0;
376 Объявляет — int32 LastContentIndex = INDEX_NONE;
377 Объявляет — const int32 ToolTipLength = ToolTipString.Len();
380 Цикл — for (int32 StrIndex = 0; StrIndex < ToolTipLength; StrIndex++)
382   Объявляет — TCHAR CurrentChar = ToolTipString[StrIndex];
384   Если (!FChar::IsWhitespace(CurrentChar))
386     Если (FChar::IsPunct(CurrentChar))
389       Если (!bCurrentLineIsEmpty)
391         Записывает в LastContentIndex значение StrIndex
394     Иначе
397       Записывает в bCurrentLineIsEmpty значение false
398       Записывает в LastContentIndex значение StrIndex
401   Иначе
401     Если (CurrentChar == TEXT('\n'))
403       Если (bCurrentLineIsEmpty)
405         Операция — EmptyLineCount++
406         Если (bRemoveExtraSections && EmptyLineCount >= 2)
409           Выходит из ближайшего цикла или switch — break;
412       Иначе
414         Записывает в EmptyLineCount значение 0
417       Записывает в bCurrentLineIsEmpty значение true
422 Если (LastContentIndex >= 0 && LastContentIndex != ToolTipLength - 1)
424   Вызывает ToolTipString.RemoveAt(LastContentIndex + 1, ToolTipLength - (LastContentIndex + 1))
```

<a id="sym-1242160"></a>

## UField::FindMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 438 · function

```
const FString * UField::FindMetaData(const TCHAR * Key) const
```

AST · строки 438–446

```
440 Объявляет — UPackage* Package = GetOutermost();
441 Вызывает check(Package)
443 Объявляет — FMetaData& MetaData = Package->GetMetaData();
445 Возвращает MetaData.FindValue(this, Key)
```

<a id="sym-1242161"></a>

## UField::FindMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 448 · function

```
const FString * UField::FindMetaData(const FName & Key) const
```

AST · строки 448–456

```
450 Объявляет — UPackage* Package = GetOutermost();
451 Вызывает check(Package)
453 Объявляет — FMetaData& MetaData = Package->GetMetaData();
455 Возвращает MetaData.FindValue(this, Key)
```

<a id="sym-1242162"></a>

## UField::GetMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 464 · function

```
const FString & UField::GetMetaData(const TCHAR * Key) const
```

Границы Ctags · строки 464–474

```
466 Объявляет — UPackage* Package = GetOutermost();
467 Вызывает check(Package)
469 Объявляет — FMetaData& MetaData = Package->GetMetaData();
471 Объявляет — const FString& MetaDataString = MetaData.GetValue(this, Key);
473 Возвращает MetaDataString
```

<a id="sym-1242163"></a>

## UField::GetMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 476 · function

```
const FString & UField::GetMetaData(const FName & Key) const
```

Границы Ctags · строки 476–486

```
478 Объявляет — UPackage* Package = GetOutermost();
479 Вызывает check(Package)
481 Объявляет — FMetaData& MetaData = Package->GetMetaData();
483 Объявляет — const FString& MetaDataString = MetaData.GetValue(this, Key);
485 Возвращает MetaDataString
```

<a id="sym-1242164"></a>

## UField::GetMetaDataText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 488 · function

```
FText UField::GetMetaDataText(const TCHAR * MetaDataKey,const FTextKey LocalizationNamespace,const FTextKey LocalizationKey) const
```

AST · строки 488–509

```
490 Объявляет — FString DefaultMetaData;
492 Если (const FString* FoundMetaData = FindMetaData( MetaDataKey ))
494   Записывает в DefaultMetaData значение *FoundMetaData
498 Если ( DefaultMetaData.IsEmpty() && FCString::Stricmp(MetaDataKey, TEXT("DisplayName")) == 0 )
500   Записывает в DefaultMetaData значение FName::NameToDisplayString(GetAuthoredName(), false)
503 Объявляет — FText LocalizedMetaData;
504 Если (!DefaultMetaData.IsEmpty())
506   Записывает в LocalizedMetaData значение FText::AsLocalizable_Advanced(LocalizationNamespace, LocalizationKey, MoveTemp(DefaultMetaData))
508 Возвращает LocalizedMetaData
```

<a id="sym-1242165"></a>

## UField::GetMetaDataText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 511 · function

```
FText UField::GetMetaDataText(const FName & MetaDataKey,const FTextKey LocalizationNamespace,const FTextKey LocalizationKey) const
```

AST · строки 511–532

```
513 Объявляет — FString DefaultMetaData;
515 Если (const FString* FoundMetaData = FindMetaData( MetaDataKey ))
517   Записывает в DefaultMetaData значение *FoundMetaData
521 Если ( DefaultMetaData.IsEmpty() && MetaDataKey == TEXT("DisplayName") )
523   Записывает в DefaultMetaData значение FName::NameToDisplayString(GetAuthoredName(), false)
526 Объявляет — FText LocalizedMetaData;
527 Если (!DefaultMetaData.IsEmpty())
529   Записывает в LocalizedMetaData значение FText::AsLocalizable_Advanced(LocalizationNamespace, LocalizationKey, MoveTemp(DefaultMetaData))
531 Возвращает LocalizedMetaData
```

<a id="sym-1242166"></a>

## UField::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 540 · function

```
void UField::SetMetaData(const TCHAR * Key,const TCHAR * InValue)
```

AST · строки 540–546

```
542 Объявляет — UPackage* Package = GetOutermost();
543 Вызывает check(Package)
545 Вызывает Package->GetMetaData().SetValue(this, Key, InValue)
```

<a id="sym-1242167"></a>

## UField::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 548 · function

```
void UField::SetMetaData(const FName & Key,const TCHAR * InValue)
```

AST · строки 548–554

```
550 Объявляет — UPackage* Package = GetOutermost();
551 Вызывает check(Package)
553 Вызывает Package->GetMetaData().SetValue(this, Key, InValue)
```

<a id="sym-1242168"></a>

## UField::GetClassMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 556 · function

```
UClass * UField::GetClassMetaData(const TCHAR * Key) const
```

AST · строки 556–561

```
558 Объявляет — const FString& ClassName = GetMetaData(Key);
559 Объявляет — UClass* const FoundObject = UClass::TryFindTypeSlow<UClass>(ClassName);
560 Возвращает FoundObject
```

<a id="sym-1242169"></a>

## UField::GetClassMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 563 · function

```
UClass * UField::GetClassMetaData(const FName & Key) const
```

AST · строки 563–568

```
565 Объявляет — const FString& ClassName = GetMetaData(Key);
566 Объявляет — UClass* const FoundObject = UClass::TryFindTypeSlow<UClass>(ClassName);
567 Возвращает FoundObject
```

<a id="sym-1242170"></a>

## UField::RemoveMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 570 · function

```
void UField::RemoveMetaData(const TCHAR * Key)
```

AST · строки 570–575

```
572 Объявляет — UPackage* Package = GetOutermost();
573 Вызывает check(Package)
574 Возвращает Package->GetMetaData().RemoveValue(this, Key)
```

<a id="sym-1242171"></a>

## UField::RemoveMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 577 · function

```
void UField::RemoveMetaData(const FName & Key)
```

AST · строки 577–582

```
579 Объявляет — UPackage* Package = GetOutermost();
580 Вызывает check(Package)
581 Возвращает Package->GetMetaData().RemoveValue(this, Key)
```

<a id="sym-1242172"></a>

## UField::HasAnyCastFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 586 · function

```
bool UField::HasAnyCastFlags(const uint64 InCastFlags) const
```

AST · строки 586–589

```
588 Возвращает !!(GetClass()->ClassCastFlags & InCastFlags)
```

<a id="sym-1242173"></a>

## UField::HasAllCastFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 591 · function

```
bool UField::HasAllCastFlags(const uint64 InCastFlags) const
```

AST · строки 591–594

```
593 Возвращает (GetClass()->ClassCastFlags & InCastFlags) == InCastFlags
```

<a id="sym-1242174"></a>

## UField::GetAssociatedFField

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 597 · function

```
FField * UField::GetAssociatedFField()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 597–600

```
599 Возвращает nullptr
```

<a id="sym-1242175"></a>

## UField::SetAssociatedFField

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 602 · function

```
void UField::SetAssociatedFField(FField * InField)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 602–605

```
604 Вызывает check(false)
```

<a id="sym-1242176"></a>

## PropertyTypeContainsStructOrEnum

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 614 · function

```
bool PropertyTypeContainsStructOrEnum(UE::FPropertyTypeName Type)
```

AST · строки 614–633

```
616 Объявляет — const FName Name = Type.GetName();
617 Если ((Name == NAME_StructProperty) || (Name == NAME_EnumProperty) || (Name == NAME_ByteProperty && Type.GetParameterCount() > 0))
621   Возвращает true
623 Объявляет — const int32 Count = Type.GetParameterCount();
624 Цикл — for (int32 Index = 1; Index < Count; ++Index)
626   Если (PropertyTypeContainsStructOrEnum(Type.GetParameter(Index)))
628     Возвращает true
632 Возвращает Count > 0 && PropertyTypeContainsStructOrEnum(Type.GetParameter(0))
```

<a id="sym-1242177"></a>

## GetNextFieldPathSerialNumber

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 636 · function

```
int32 GetNextFieldPathSerialNumber()
```

AST · строки 636–640

```
638 Объявляет — static FThreadSafeCounter GlobalSerialNumberCounter;
639 Возвращает GlobalSerialNumberCounter.Increment()
```

<a id="sym-1242178"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 646 · function

```
UStruct::UStruct(EStaticConstructor,int32 InSize,int32 InMinAlignment,EObjectFlags InFlags)
```

AST · строки 646–663

```
647 Инициализирует — : UField(EC_StaticConstructor, InFlags) , SuperStruct(nullptr) , Children(nullptr) , ChildProperties(nullptr) , PropertiesSize(InSize) , MinAlignment(IntCastChecked<int16>(InMinAlignment)) , PropertyLink(nullptr) , RefLink(nullptr) , DestructorLink(nullptr) , PostConstructLink(nullptr) , UnresolvedScriptProperties(nullptr)
659 Ветка препроцессора — #if WITH_EDITORONLY_DATA
660   Записывает в FieldPathSerialNumber значение GetNextFieldPathSerialNumber()
661   Записывает в bHasAssetRegistrySearchableProperties значение false
```

<a id="sym-1242179"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 665 · function

```
UStruct::UStruct(UStruct * InSuperStruct,SIZE_T ParamsSize,SIZE_T Alignment)
```

AST · строки 665–685

```
666 Инициализирует — : UField(FObjectInitializer::Get()) , SuperStruct(InSuperStruct) , Children(nullptr) , ChildProperties(nullptr) , PropertiesSize(ParamsSize ? IntCastChecked<int32>(ParamsSize) : (InSuperStruct ? InSuperStruct->GetPropertiesSize() : 0)) , MinAlignment(IntCastChecked<int16>(Alignment ? Alignment : (FMath::Max(InSuperStruct ? InSuperStruct->GetMinAlignment() : 1, 1)))) , PropertyLink(nullptr) , RefLink(nullptr) , DestructorLink(nullptr) , PostConstructLink(nullptr) , UnresolvedScriptProperties(nullptr)
678 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
679   Вызывает this->ReinitializeBaseChainArray()
681 Ветка препроцессора — #if WITH_EDITORONLY_DATA
682   Записывает в FieldPathSerialNumber значение GetNextFieldPathSerialNumber()
683   Записывает в bHasAssetRegistrySearchableProperties значение false
```

<a id="sym-1242180"></a>

## UStruct::UStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 687 · function

```
UStruct::UStruct(const FObjectInitializer & ObjectInitializer,UStruct * InSuperStruct,SIZE_T ParamsSize,SIZE_T Alignment)
```

AST · строки 687–707

```
688 Инициализирует — : UField(ObjectInitializer) , SuperStruct(InSuperStruct) , Children(nullptr) , ChildProperties(nullptr) , PropertiesSize(ParamsSize ? IntCastChecked<int32>(ParamsSize) : (InSuperStruct ? InSuperStruct->GetPropertiesSize() : 0)) , MinAlignment(IntCastChecked<int16>(Alignment ? Alignment : (FMath::Max(InSuperStruct ? InSuperStruct->GetMinAlignment() : 1, 1)))) , PropertyLink(nullptr) , RefLink(nullptr) , DestructorLink(nullptr) , PostConstructLink(nullptr) , UnresolvedScriptProperties(nullptr)
700 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
701   Вызывает this->ReinitializeBaseChainArray()
703 Ветка препроцессора — #if WITH_EDITORONLY_DATA
704   Записывает в FieldPathSerialNumber значение GetNextFieldPathSerialNumber()
705   Записывает в bHasAssetRegistrySearchableProperties значение false
```

<a id="sym-1242181"></a>

## UStruct::RegisterDependencies

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 713 · function

```
void UStruct::RegisterDependencies()
```

AST · строки 713–720

```
715 Вызывает Super::RegisterDependencies()
716 Если (SuperStruct != NULL)
718   Вызывает SuperStruct->RegisterDependencies()
```

<a id="sym-1242182"></a>

## UStruct::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 723 · function

```
void UStruct::AddCppProperty(FProperty * Property)
```

AST · строки 723–727

```
725 Записывает в Property->Next значение ChildProperties
726 Записывает в ChildProperties значение Property
```

<a id="sym-1242183"></a>

## UStruct::StaticLink

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 729 · function

```
void UStruct::StaticLink(bool bRelinkExistingProperties)
```

AST · строки 729–733

```
731 Объявляет — FNullArchive ArDummy;
732 Вызывает Link(ArDummy, bRelinkExistingProperties)
```

<a id="sym-1242184"></a>

## UStruct::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 735 · function

```
void UStruct::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 735–752

```
737 Вызывает Super::GetPreloadDependencies(OutDeps)
738 Вызывает OutDeps.Add(SuperStruct)
740 Цикл — for (UField* Field = Children; Field; Field = Field->Next)
742   Если (!Cast<UFunction>(Field))
744     Вызывает OutDeps.Add(Field)
748 Цикл — for (FField* Field = ChildProperties; Field; Field = Field->Next)
750   Вызывает Field->GetPreloadDependencies(OutDeps)
```

<a id="sym-1242185"></a>

## UStruct::CollectBytecodeReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 754 · function

```
void UStruct::CollectBytecodeReferencedObjects(TArray<UObject * > & OutReferencedObjects)
```

AST · строки 754–764

```
757 Объявляет — FArchiveScriptReferenceCollector ObjRefCollector(OutReferencedObjects, this);
759 Объявляет — int32 BytecodeIndex = 0;
760 Цикл с условием — while (BytecodeIndex < Script.Num())
762   Вызывает SerializeExpr(BytecodeIndex, ObjRefCollector)
```

<a id="sym-1242186"></a>

## UStruct::CollectPropertyReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 766 · function

```
void UStruct::CollectPropertyReferencedObjects(TArray<UObject * > & OutReferencedObjects)
```

AST · строки 766–773

```
768 Объявляет — FPropertyReferenceCollector PropertyReferenceCollector(this, OutReferencedObjects);
769 Цикл — for (FField* CurrentField = ChildProperties; CurrentField; CurrentField = CurrentField->Next)
771   Вызывает CurrentField->AddReferencedObjects(PropertyReferenceCollector)
```

<a id="sym-1242187"></a>

## UStruct::CollectBytecodeAndPropertyReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 775 · function

```
void UStruct::CollectBytecodeAndPropertyReferencedObjects()
```

AST · строки 775–780

```
777 Вызывает ScriptAndPropertyObjectReferences.Empty()
778 Вызывает CollectBytecodeReferencedObjects(MutableView(ScriptAndPropertyObjectReferences))
779 Вызывает CollectPropertyReferencedObjects(MutableView(ScriptAndPropertyObjectReferences))
```

<a id="sym-1242188"></a>

## UStruct::CollectBytecodeAndPropertyReferencedObjectsRecursively

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 782 · function

```
void UStruct::CollectBytecodeAndPropertyReferencedObjectsRecursively()
```

AST · строки 782–793

```
784 Вызывает CollectBytecodeAndPropertyReferencedObjects()
786 Цикл — for (UField* Field = Children; Field; Field = Field->Next)
788   Если (UStruct* ChildStruct = Cast<UStruct>(Field))
790     Вызывает ChildStruct->CollectBytecodeAndPropertyReferencedObjectsRecursively()
```

<a id="sym-1242189"></a>

## UStruct::Visit

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 796 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPropertyVisitorControlFlow UStruct::Visit(void * InData,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorPath &,const FPropertyVisitorData &)> InFunc) const
```

AST · строки 796–802

```
798 Возвращает Visit(InData, [&InFunc](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { return InFunc(Context.Path, Context.Data); })
```

<a id="sym-1242190"></a>

## UStruct::Visit::__anonc217fc880202

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 799 · function

```
EPropertyVisitorControlFlow UStruct::Visit::__anonc217fc880202(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 799–801

```
798 Захват лямбды — [&InFunc]
800 Возвращает InFunc(Context.Path, Context.Data)
```

<a id="sym-1242191"></a>

## UStruct::Visit

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 805 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EPropertyVisitorControlFlow UStruct::Visit(void * InData,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc,FPropertyVisitorContext::EScope InScope) const
```

AST · строки 805–811

```
807 Объявляет — FPropertyVisitorPath Path;
808 Объявляет — FPropertyVisitorData Data(InData, /*ParentStructData*/nullptr);
809 Объявляет — FPropertyVisitorContext Context(Path, Data, InScope);
810 Возвращает Visit(Context, InFunc)
```

<a id="sym-1242192"></a>

## UStruct::Visit

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 813 · function

```
EPropertyVisitorControlFlow UStruct::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 813–830

```
815 Объявляет — EPropertyVisitorControlFlow RetVal = EPropertyVisitorControlFlow::StepOver;
816 Объявляет — const bool bObjectRefsOnly = Context.Scope == FPropertyVisitorContext::EScope::ObjectRefs;
817 Цикл — for (const FProperty* Property = bObjectRefsOnly ? RefLink : PropertyLink; Property; Property = bObjectRefsOnly ? Property->NextRef : Property->PropertyLinkNext)
819   Записывает в RetVal значение PropertyVisitorHelpers::VisitProperty(this, Property, Context, InFunc)
820   Если (RetVal == EPropertyVisitorControlFlow::Stop)
822     Возвращает EPropertyVisitorControlFlow::Stop
824   Если (RetVal == EPropertyVisitorControlFlow::StepOut)
826     Возвращает EPropertyVisitorControlFlow::StepOver
829 Возвращает RetVal
```

<a id="sym-1242193"></a>

## UStruct::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 832 · function

```
void * UStruct::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 832–844

```
834 Если (Info.ParentStructType)
836   Если (const UStruct* PropertyOwnerStruct = Info.Property->GetOwnerStruct(); PropertyOwnerStruct && IsChildOf(PropertyOwnerStruct))
839     Возвращает Info.Property->ContainerPtrToValuePtr<void>(Data, Info.PropertyInfo == EPropertyVisitorInfoType::StaticArrayIndex ? Info.Index : 0)
843 Возвращает nullptr
```

<a id="sym-1242194"></a>

## UStruct::PreloadChildren

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 846 · function

```
void UStruct::PreloadChildren(FArchive & Ar)
```

AST · строки 846–852

```
848 Цикл — for (UField* Field = Children; Field; Field = Field->Next)
850   Вызывает Ar.Preload(Field)
```

<a id="sym-1242195"></a>

## UStruct::Link

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 854 · function

```
void UStruct::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 854–1146

```
856 Ветка препроцессора — #if WITH_EDITORONLY_DATA
860   Вызывает DestroyUnversionedSchema(this)
863 Если (bRelinkExistingProperties)
866   Объявляет — UStruct* InheritanceSuper = GetInheritanceSuper();
867   Если (Ar.IsLoading())
869     Если (InheritanceSuper)
871       Вызывает Ar.Preload(InheritanceSuper)
874     Вызывает PreloadChildren(Ar)
876     Ветка препроцессора — #if WITH_EDITORONLY_DATA
877       Вызывает ConvertUFieldsToFFields()
881   Ветка препроцессора — #if WITH_EDITORONLY_DATA
882     Записывает в TotalFieldCount значение 0
884   Записывает в PropertiesSize значение 0
885   Записывает в MinAlignment значение 1
887   Если (InheritanceSuper)
889     Ветка препроцессора — #if WITH_EDITORONLY_DATA
890       Записывает в TotalFieldCount значение InheritanceSuper->TotalFieldCount
892     Записывает в PropertiesSize значение InheritanceSuper->GetPropertiesSize()
893     Записывает в MinAlignment значение IntCastChecked<int16>(InheritanceSuper->GetMinAlignment())
896   Цикл — for (FField* Field = ChildProperties; Field; Field = Field->Next)
898     Если (Field->GetOwner<UObject>() != this)
900       Выходит из ближайшего цикла или switch — break;
903     Если (FProperty* Property = CastField<FProperty>(Field))
905       Ветка препроцессора — #if !WITH_EDITORONLY_DATA
907         Вызывает check(!Property->IsEditorOnlyProperty())
909       Вызывает ensureMsgf(Property->GetOwner<UObject>() == this, TEXT("Linking '%s'. Property '%s' has outer '%s'"), *GetFullName(), *Property->GetName(), *Property->GetOwnerVariant().GetFullName())
912       Записывает в PropertiesSize значение Property->Link(Ar)
914       Ветка препроцессора — #if WITH_EDITORONLY_DATA
915         Вызывает Property->SetIndexInOwner(TotalFieldCount)
916         Обновляет TotalFieldCount операцией += с Property->ArrayDim
919       Записывает в MinAlignment значение IntCastChecked<int16>(FMath::Max(MinAlignment, Property->GetMinAlignment()))
923   Объявляет — bool bHandledWithCppStructOps = false;
924   Если (GetClass()->IsChildOf(UScriptStruct::StaticClass()))
927     Цикл — for (FField* Field = ChildProperties; Field; Field = Field->Next)
929       Объявляет — FArrayProperty* ArrayProp = CastField<FArrayProperty>(Field);
930       Если (ArrayProp != NULL)
932         Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(ArrayProp->Inner);
933         Если (StructProp != NULL && StructProp->Struct == this)
936           Вызывает UE_LOGF(LogClass, Fatal, "'Struct recursion via arrays is unsupported for properties.")
941     Объявляет — UScriptStruct& ScriptStruct = dynamic_cast<UScriptStruct&>(*this);
942     Вызывает ScriptStruct.PrepareCppStructOps()
944     Если (UScriptStruct::ICppStructOps* CppStructOps = ScriptStruct.GetCppStructOps())
946       Записывает в MinAlignment значение IntCastChecked<int16>(CppStructOps->GetAlignment())
947       Записывает в PropertiesSize значение CppStructOps->GetSize()
948       Записывает в bHandledWithCppStructOps значение true
952 Иначе
954   Ветка препроцессора — #if WITH_EDITORONLY_DATA
955     Записывает в TotalFieldCount значение 0
956     Если (UStruct* InheritanceSuper = GetInheritanceSuper())
958       Записывает в TotalFieldCount значение InheritanceSuper->TotalFieldCount
962   Цикл — for (FField* Field = ChildProperties; (Field != NULL) && (Field->GetOwner<UObject>() == this); Field = Field->Next)
964     Если (FProperty* Property = CastField<FProperty>(Field))
966       Вызывает Property->LinkWithoutChangingOffset(Ar)
968       Ветка препроцессора — #if WITH_EDITORONLY_DATA
969         Вызывает Property->SetIndexInOwner(TotalFieldCount)
970         Обновляет TotalFieldCount операцией += с Property->ArrayDim
976 Если (GetOutermost()->GetFName() == GLongCoreUObjectPackageName)
978   Объявляет — FName ToTest = GetFName();
979   Если ( ToTest == NAME_Matrix )
981     Вызывает check(MinAlignment == alignof(FMatrix))
982     Вызывает check(PropertiesSize == sizeof(FMatrix))
984   Иначе
984     Если ( ToTest == NAME_Plane )
986       Вызывает check(MinAlignment == alignof(FPlane))
987       Вызывает check(PropertiesSize == sizeof(FPlane))
989     Иначе
989       Если ( ToTest == NAME_Vector4 )
991         Вызывает check(MinAlignment == alignof(FVector4))
992         Вызывает check(PropertiesSize == sizeof(FVector4))
994       Иначе
994         Если ( ToTest == NAME_Quat )
996           Вызывает check(MinAlignment == alignof(FQuat))
997           Вызывает check(PropertiesSize == sizeof(FQuat))
999         Иначе
999           Если ( ToTest == NAME_Double )
1001             Вызывает check(MinAlignment == alignof(double))
1002             Вызывает check(PropertiesSize == sizeof(double))
1004           Иначе
1004             Если ( ToTest == NAME_Color )
1006               Вызывает check(MinAlignment == alignof(FColor))
1007               Вызывает check(PropertiesSize == sizeof(FColor))
1008               Ветка препроцессора — #if !PLATFORM_LITTLE_ENDIAN
1015                 Объявляет — FProperty* ColorComponentEntries[4];
1016                 Объявляет — uint32 ColorComponentIndex = 0;
1018                 Цикл — for( UField* Field=Children; Field && Field->GetOuter()==this; Field=Field->Next )
1020                   Объявляет — FProperty* Property = CastFieldChecked<FProperty>( Field );
1021                   Записывает в ColorComponentEntries[ColorComponentIndex++] значение Property
1023                 Вызывает check( ColorComponentIndex == 4 )
1025                 Вызывает Exchange( ColorComponentEntries[0]->Offset, ColorComponentEntries[3]->Offset )
1026                 Вызывает Exchange( ColorComponentEntries[1]->Offset, ColorComponentEntries[2]->Offset )
1036 Объявляет — UEProperty_Private::FPropertyListBuilderPropertyLink PropertyLinkBuilder(&PropertyLink);
1037 Объявляет — UEProperty_Private::FPropertyListBuilderDestructorLink DestructorLinkBuilder(&DestructorLink);
1038 Объявляет — UEProperty_Private::FPropertyListBuilderRefLink RefLinkBuilder(&RefLink);
1039 Объявляет — UEProperty_Private::FPropertyListBuilderPostConstructLink PostConstructLinkBuilder(&PostConstructLink);
1041 Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
1042 Цикл — for (TFieldIterator<FProperty> It(this); It; ++It)
1044   Объявляет — FProperty* Property = *It;
1054   Объявляет — EStructPropertyLinkFlags PropertyLinkFlags = EStructPropertyLinkFlags::LinkDestructor;
1056   Если (UClass* OwnerClass = Property->GetOwnerClass())
1058     Записывает в PropertyLinkFlags значение OwnerClass->GetPropertyLinkFlags(this, Property)
1060   Если (Property->ContainsFinishDestroy(EncounteredStructProps))
1062     Обновляет PropertyLinkFlags операцией |= с EStructPropertyLinkFlags::LinkDestructor
1064   Иначе
1064     Если (Property->HasAnyPropertyFlags(CPF_IsPlainOldData | CPF_NoDestructor))
1066       Обновляет PropertyLinkFlags операцией &= с ~EStructPropertyLinkFlags::LinkDestructor
1072   Если (Property->ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType_Any))
1074     Вызывает RefLinkBuilder.AppendNoTerminate(*Property)
1079   Если ((PropertyLinkFlags & (EStructPropertyLinkFlags::LinkDestructor | EStructPropertyLinkFlags::NeverLinkDestructor_Internal)) == EStructPropertyLinkFlags::LinkDestructor)
1081     Вызывает DestructorLinkBuilder.AppendNoTerminate(*Property)
1085   Если (EnumHasAnyFlags(PropertyLinkFlags, EStructPropertyLinkFlags::LinkPostConstruct))
1087     Вызывает PostConstructLinkBuilder.AppendNoTerminate(*Property)
1090   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1093     Обновляет bHasAssetRegistrySearchableProperties операцией |= с Property->HasAnyPropertyFlags(CPF_AssetRegistrySearchable)
1096   Вызывает PropertyLinkBuilder.AppendNoTerminate(*Property)
1099 Вызывает PropertyLinkBuilder.NullTerminate()
1100 Вызывает DestructorLinkBuilder.NullTerminate()
1101 Вызывает RefLinkBuilder.NullTerminate()
1102 Вызывает PostConstructLinkBuilder.NullTerminate()
1106 Вызывает CollectPropertyReferencedObjects(MutableView(ScriptAndPropertyObjectReferences))
1108 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
1113   Цикл — for(int32 ReferenceIndex = ScriptAndPropertyObjectReferences.Num() - 1; ReferenceIndex >= 0; --ReferenceIndex)
1115     Если (ScriptAndPropertyObjectReferences[ReferenceIndex])
1117       Если (ULinkerPlaceholderClass* PlaceholderObj = Cast<ULinkerPlaceholderClass>(ScriptAndPropertyObjectReferences[ReferenceIndex]))
1120         Вызывает PlaceholderObj->AddReferencingScriptExpr(reinterpret_cast<UClass**>(&ScriptAndPropertyObjectReferences[ReferenceIndex]))
1124       Вызывает ensure(!(ScriptAndPropertyObjectReferences[ReferenceIndex]->IsA<ULinkerPlaceholderFunction>()))
1126     Иначе
1129       Вызывает ScriptAndPropertyObjectReferences.RemoveAt(ReferenceIndex)
1135 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1137   Перебор — for (UPropertyWrapper* Wrapper : PropertyWrappers)
1139     Вызывает Wrapper->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional| REN_AllowPackageLinkerMismatch)
1140     Вызывает Wrapper->RemoveFromRoot()
1142   Вызывает PropertyWrappers.Empty()
1145 Вызывает StructStateFlags.fetch_or(static_cast<uint16>(EStructStateFlags::PropertyDataAvailable), std::memory_order_release)
```

<a id="sym-1242196"></a>

## UStruct::InitializeStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1148 · function

```
void UStruct::InitializeStruct(void * InDest,int32 ArrayDim) const
```

AST · строки 1148–1172

```
1150 Объявляет — uint8 *Dest = (uint8*)InDest;
1151 Вызывает check(Dest)
1153 Объявляет — int32 Stride = GetStructureSize();
1156 Вызывает FMemory::Memzero(Dest, 1 * Stride)
1158 Цикл — for (FProperty* Property = PropertyLink; Property; Property = Property->PropertyLinkNext)
1160   Если (ensure(Property->IsInContainer(Stride)))
1162     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++)
1164       Вызывает Property->InitializeValue_InContainer(Dest + ArrayIndex * Stride)
1167   Иначе
1169     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1242197"></a>

## UStruct::DestroyStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1174 · function

```
void UStruct::DestroyStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 1174–1197

```
1176 Объявляет — uint8 *Data = (uint8*)Dest;
1177 Объявляет — int32 Stride = GetStructureSize();
1179 Объявляет — bool bHitBase = false;
1180 Цикл — for (FProperty* P = DestructorLink; P && !bHitBase; P = P->DestructorLinkNext)
1182   Если (!P->HasAnyPropertyFlags(CPF_NoDestructor))
1184     Если (P->IsInContainer(Stride))
1186       Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++ )
1188         Вызывает P->DestroyValue_InContainer(Data + ArrayIndex * Stride)
1192   Иначе
1194     Записывает в bHitBase значение true
```

<a id="sym-1242198"></a>

## UStruct::DebugIsPropertyChainReady

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1201 · function

```
bool UStruct::DebugIsPropertyChainReady() const
```

Возвращает результат HasAllStructStateFlags с аргументами EStructStateFlags::PropertyDataAvailable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1201–1204

```
1203 Возвращает HasAllStructStateFlags(EStructStateFlags::PropertyDataAvailable)
```

<a id="sym-1242199"></a>

## UStruct::SerializeBin

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1212 · function

```
void UStruct::SerializeBin(FStructuredArchive::FSlot Slot,TNotNull<void * > Data) const
```

AST · строки 1212–1277

```
1214 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1215   Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1216   Объявляет — const bool bSaveSerializedPropertyPath = IsA<UClass>() && SerializeContext && !SerializeContext->SerializedPropertyPath.IsEmpty();
1217   Объявляет — UE::FPropertyPathName PrevSerializedPropertyPath;
1219   Если (bSaveSerializedPropertyPath)
1221     Записывает в PrevSerializedPropertyPath значение MoveTemp(SerializeContext->SerializedPropertyPath)
1222     Вызывает SerializeContext->SerializedPropertyPath.Reset()
1226 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1228 Объявляет — FStructuredArchive::FStream PropertyStream = Slot.EnterStream();
1232 Если (UnderlyingArchive.IsObjectReferenceCollector())
1235   Объявляет — static constexpr uint32 ExtraPrefetchBytes = PLATFORM_CACHE_LINE_SIZE - /* min alignment */ 16;
1237   Объявляет — static constexpr uint32 PropertyPrefetchBytes = offsetof(FProperty, NextRef) + ExtraPrefetchBytes;
1238   Вызывает FPlatformMisc::PrefetchBlock(RefLink, PropertyPrefetchBytes)
1239   Цикл — for( FProperty* RefLinkProperty=RefLink; RefLinkProperty!=NULL; RefLinkProperty=RefLinkProperty->NextRef )
1241     Вызывает FPlatformMisc::PrefetchBlock(RefLinkProperty->NextRef, PropertyPrefetchBytes)
1242     Вызывает RefLinkProperty->SerializeBinProperty(PropertyStream.EnterElement(), Data )
1245 Иначе
1245   Если ( UnderlyingArchive.ArUseCustomPropertyList )
1247     Объявляет — const FCustomPropertyListNode* CustomPropertyList = UnderlyingArchive.ArCustomPropertyList;
1248     Цикл — for (auto PropertyNode = CustomPropertyList; PropertyNode; PropertyNode = PropertyNode->PropertyListNext)
1250       Объявляет — FProperty* Property = PropertyNode->Property;
1251       Если ( Property )
1254         Записывает в UnderlyingArchive.ArCustomPropertyList значение PropertyNode->SubPropertyList
1256         Вызывает Property->SerializeBinProperty(PropertyStream.EnterElement(), Data, PropertyNode->ArrayIndex)
1259         Записывает в UnderlyingArchive.ArCustomPropertyList значение CustomPropertyList
1263   Иначе
1265     Цикл — for (FProperty* Property = PropertyLink; Property != NULL; Property = Property->PropertyLinkNext)
1267       Вызывает Property->SerializeBinProperty(PropertyStream.EnterElement(), Data)
1271 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1272   Если (bSaveSerializedPropertyPath)
1274     Записывает в SerializeContext->SerializedPropertyPath значение MoveTemp(PrevSerializedPropertyPath)
```

<a id="sym-1242200"></a>

## UStruct::SerializeBinEx

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1279 · function

```
void UStruct::SerializeBinEx(FStructuredArchive::FSlot Slot,TNotNull<void * > Data,void const * DefaultData,UStruct * DefaultStruct) const
```

AST · строки 1279–1310

```
1281 Если ( !DefaultData || !DefaultStruct )
1283   Вызывает SerializeBin(Slot, Data)
1284   Завершает вызов без значения
1287 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1288   Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1289   Объявляет — const bool bSaveSerializedPropertyPath = IsA<UClass>() && SerializeContext && !SerializeContext->SerializedPropertyPath.IsEmpty();
1290   Объявляет — UE::FPropertyPathName PrevSerializedPropertyPath;
1292   Если (bSaveSerializedPropertyPath)
1294     Записывает в PrevSerializedPropertyPath значение MoveTemp(SerializeContext->SerializedPropertyPath)
1295     Вызывает SerializeContext->SerializedPropertyPath.Reset()
1299 Цикл — for( TFieldIterator<FProperty> It(this); It; ++It )
1301   Вызывает It->SerializeNonMatchingBinProperty(Slot, Data, DefaultData, DefaultStruct)
1304 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1305   Если (bSaveSerializedPropertyPath)
1307     Записывает в SerializeContext->SerializedPropertyPath значение MoveTemp(PrevSerializedPropertyPath)
```

<a id="sym-1242201"></a>

## UStruct::LoadTaggedPropertiesFromText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1312 · function

```
void UStruct::LoadTaggedPropertiesFromText(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad) const
```

AST · строки 1312–1474

```
1314 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1315 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1316 Объявляет — const bool bUseRedirects = !FPlatformProperties::RequiresCookedData() || UnderlyingArchive.IsSaveGame();
1317 Объявляет — int32 NumProperties = 0;
1318 Объявляет — FStructuredArchiveMap PropertiesMap = Slot.EnterMap(NumProperties);
1320 Цикл — for (int32 PropertyIndex = 0; PropertyIndex < NumProperties; ++PropertyIndex)
1322   Объявляет — FString PropertyNameString;
1323   Объявляет — FStructuredArchiveSlot PropertySlot = PropertiesMap.EnterElement(PropertyNameString);
1324   Объявляет — FName PropertyName = *PropertyNameString;
1327   Объявляет — TOptional<FStructuredArchiveSlot> PropertyGuidSlot = PropertySlot.TryEnterAttribute(TEXT("PropertyGuid"), false);
1328   Если (PropertyGuidSlot.IsSet())
1330     Объявляет — FGuid PropertyGuid;
1331     Операция — PropertyGuidSlot.GetValue() << PropertyGuid
1332     Если (PropertyGuid.IsValid())
1334       Объявляет — FName NewName = FindPropertyNameFromGuid(PropertyGuid);
1335       Если (NewName != NAME_None)
1337         Записывает в PropertyName значение NewName
1343   Если (bUseRedirects && !UnderlyingArchive.HasAnyPortFlags(PPF_DuplicateForPIE | PPF_Duplicate))
1345     Перебор — for (UStruct* CheckStruct : GetOwnerStruct()->GetSuperStructIterator())
1347       Объявляет — FName NewTagName = FProperty::FindRedirectedPropertyName(CheckStruct, PropertyName);
1348       Если (!NewTagName.IsNone())
1350         Записывает в PropertyName значение NewTagName
1351         Выходит из ближайшего цикла или switch — break;
1357   Объявляет — FProperty* Property = FindPropertyByName(PropertyName);
1359   Если (Property == nullptr)
1361     Записывает в Property значение CustomFindProperty(PropertyName)
1364   Если (Property && Property->ShouldSerializeValue(UnderlyingArchive))
1369     Объявляет — TOptional<FStructuredArchiveArray> SlotArray;
1370     Объявляет — int32 NumItems = Property->ArrayDim;
1371     Если (Property->ArrayDim > 1)
1373       Объявляет — int32 NumAvailableItems = 0;
1374       Вызывает SlotArray.Emplace(PropertySlot.EnterArray(NumAvailableItems))
1375       Записывает в NumItems значение FMath::Min(Property->ArrayDim, NumAvailableItems)
1378     Цикл — for (int32 ItemIndex = 0; ItemIndex < NumItems; ++ItemIndex)
1380       Объявляет — TOptional<FStructuredArchiveSlot> ItemSlot;
1381       Если (SlotArray.IsSet())
1383         Вызывает ItemSlot.Emplace(SlotArray->EnterElement())
1385       Иначе
1387         Вызывает ItemSlot.Emplace(PropertySlot)
1390       Объявляет — FPropertyTag Tag;
1391       Операция — ItemSlot.GetValue() << Tag
1392       Вызывает Tag.SetProperty(Property)
1393       Записывает в Tag.ArrayIndex значение ItemIndex
1394       Записывает в Tag.Name значение PropertyName
1396       Если (Tag.SerializeType == EPropertyTagSerializeType::Skipped)
1398         Ветка препроцессора — #if WITH_EDITORONLY_DATA
1399           Если (SerializeContext->bTrackInitializedProperties && (Tag.OverrideOperation != EOverriddenPropertyOperation::SubObjectsShadowing))
1401             Вызывает UE::FInitializedPropertyValueState(this, Data).Set(Property, ItemIndex)
1404         Переходит к следующей итерации — continue;
1407       Если (bUseRedirects)
1409         Если (UE::FPropertyTypeName NewTypeName = ApplyRedirectsToPropertyType(Tag.GetType(), Property); !NewTypeName.IsEmpty())
1411           Вызывает Tag.SetType(NewTypeName)
1415       Если (BreakRecursionIfFullyLoad && BreakRecursionIfFullyLoad->HasAllFlags(RF_LoadCompleted))
1417         Переходит к следующей итерации — continue;
1420       Объявляет — bool bSerialized = false;
1422       Выбор ветви — switch (Property->ConvertFromType(Tag, ItemSlot.GetValue(), Data, DefaultsStruct, Defaults))
1424         Ветка EConvertFromTypeResult::Converted
1425         Ветка EConvertFromTypeResult::Serialized
1426           Записывает в bSerialized значение true
1427           Выходит из ближайшего цикла или switch — break;
1429         Ветка EConvertFromTypeResult::UseSerializeItem
1430           Если (const FName PropID = Property->GetID(); Tag.Type != PropID)
1432             Вызывает UE_LOGF(LogClass, Warning, "Type mismatch in %ls of %ls - Previous (%ls) Current(%ls) in package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(GetFName()), *WriteToString<32>(Tag.Type), *WriteToString<32>(PropID), *UnderlyingArchive.GetArchiveName())
1437           Иначе
1439             Объявляет — uint8* DestAddress = Property->ContainerPtrToValuePtr<uint8>(Data, Tag.ArrayIndex);
1440             Объявляет — const uint8* DefaultsFromParent = Property->ContainerPtrToValuePtrForDefaults<uint8>(DefaultsStruct, Defaults, Tag.ArrayIndex);
1443             Вызывает Tag.SerializeTaggedProperty(ItemSlot.GetValue(), Property, DestAddress, DefaultsFromParent)
1444             Записывает в bSerialized значение true
1446           Выходит из ближайшего цикла или switch — break;
1448         Ветка EConvertFromTypeResult::CannotConvert
1449           Выходит из ближайшего цикла или switch — break;
1451         Ветка default
1452           Вызывает check(false)
1455       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1456         Если (bSerialized)
1458           Если ((Tag.OverrideOperation != EOverriddenPropertyOperation::SubObjectsShadowing))
1460             Если (SerializeContext->bTrackInitializedProperties)
1462               Вызывает UE::FInitializedPropertyValueState(this, Data).Set(Property, ItemIndex)
1464             Если (SerializeContext->bTrackSerializedProperties)
1466               Вызывает UE::FSerializedPropertyValueState(this, Data).Set(Property, ItemIndex)
```

<a id="sym-1242202"></a>

## UStruct::SerializeTaggedProperties

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1476 · function

```
void UStruct::SerializeTaggedProperties(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad) const
```

AST · строки 1476–1505

```
1478 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1479   Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1480   Объявляет — const bool bSaveSerializedPropertyPath = IsA<UClass>() && SerializeContext && !SerializeContext->SerializedPropertyPath.IsEmpty();
1481   Объявляет — UE::FPropertyPathName PrevSerializedPropertyPath;
1483   Если (bSaveSerializedPropertyPath)
1485     Записывает в PrevSerializedPropertyPath значение MoveTemp(SerializeContext->SerializedPropertyPath)
1486     Вызывает SerializeContext->SerializedPropertyPath.Reset()
1490 Если (Slot.GetArchiveState().UseUnversionedPropertySerialization())
1492   Вызывает SerializeUnversionedProperties(this, Slot, Data, DefaultsStruct, Defaults)
1494 Иначе
1496   Вызывает SerializeVersionedTaggedProperties(Slot, Data, DefaultsStruct, Defaults, BreakRecursionIfFullyLoad)
1499 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1500   Если (bSaveSerializedPropertyPath)
1502     Записывает в SerializeContext->SerializedPropertyPath значение MoveTemp(PrevSerializedPropertyPath)
```

<a id="sym-1242203"></a>

## UStruct::GetSchemaHash

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1508 · function

```
const FBlake3Hash & UStruct::GetSchemaHash(bool bSkipEditorOnly) const
```

Границы Ctags · строки 1508–1511

```
1510 Возвращает ::GetSchemaHash(this, bSkipEditorOnly)
```

<a id="sym-1242204"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1534 · prototype

```
ENUM_CLASS_FLAGS(EClassSerializationControlExtension)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1242205"></a>

## FSerializationControlExtensionContext::InitializeSerializationControlExtensions

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1549 · function

```
EClassSerializationControlExtension FSerializationControlExtensionContext::InitializeSerializationControlExtensions()
```

AST · строки 1549–1569

```
1551 Объявляет — EClassSerializationControlExtension SerializationExtension = EClassSerializationControlExtension::NoExtension;
1557 Если (UE::OS::GUseForCooking || !UnderlyingArchive.IsCooking())
1560   Если (FOverriddenPropertySet* ObjectOverriddenProperties = FOverridableManager::Get().GetOverriddenProperties((UObject*)Data))
1562     Обновляет SerializationExtension операцией |= с EClassSerializationControlExtension::OverridableSerializationInformation
1563     Записывает в bEnableOverridableSerialization значение true
1564     Записывает в OverriddenProperties значение ObjectOverriddenProperties
1568 Возвращает SerializationExtension
```

<a id="sym-1242206"></a>

## UStruct::HasAllStructStateFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1572 · function

```
bool UStruct::HasAllStructStateFlags(EStructStateFlags TestStructStateFlags) const
```

AST · строки 1572–1575

```
1574 Возвращает EnumHasAllFlags(static_cast<EStructStateFlags>(StructStateFlags.load(std::memory_order_acquire)), TestStructStateFlags)
```

<a id="sym-1242207"></a>

## UStruct::SerializeVersionedTaggedProperties

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 1577 · function

```
void UStruct::SerializeVersionedTaggedProperties(FStructuredArchive::FSlot Slot,TNotNull<uint8 * > Data,const UStruct * DefaultsStruct,const uint8 * Defaults,const UObject * BreakRecursionIfFullyLoad) const
```

AST с фрагментами · строки 1577–2108

```
1579 Объявляет — using namespace UE;
1581 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
1582 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
1586 Объявляет — const bool bIsUClass = IsA<UClass>();
1587 Объявляет — FSerializationControlExtensionContext ControlContext{ UnderlyingArchive, Data };
1588 Если (bIsUClass && UnderlyingArchive.UEVer() >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_EXTENSION_AND_OVERRIDABLE_SERIALIZATION)
1590   Объявляет — EClassSerializationControlExtension SerializationControl = EClassSerializationControlExtension::NoExtension;
1591   Если (UnderlyingArchive.IsSaving())
1593     Записывает в SerializationControl значение ControlContext.InitializeSerializationControlExtensions()
1596   Операция — Slot << SA_ATTRIBUTE(TEXT("SerializationControlExtensions"), SerializationControl)
1599   Если (EnumHasAnyFlags(SerializationControl, EClassSerializationControlExtension::OverridableSerializationInformation))
1601     Вызывает checkf(!UnderlyingArchive.ArUseCustomPropertyList, TEXT("Overridable serialization does not support custom property list"))
1602     Объявляет — EOverriddenPropertyOperation Operation = UnderlyingArchive.IsSaving() ? ControlContext.OverriddenProperties->GetOverriddenPropertyOperation((FArchiveSerializedPropertyChain*)nullptr, (FProperty*)nullptr) : EOverriddenPropertyOperation::None;
1603     Операция — Slot << SA_ATTRIBUTE(TEXT("OverridableOperation"), Operation)
1605     Если (UnderlyingArchive.IsLoading())
1607       Записывает в ControlContext.bEnableOverridableSerialization значение true
1609       Если (!UnderlyingArchive.IsTransacting())
1611         Записывает в ControlContext.OverriddenProperties значение FOverridableManager::Get().RestoreOverrideOperation((UObject*)NotNullGet(Data), Operation, /*bNeedsSubobjectTemplateInstantiation*/true, UnderlyingArchive.ArMergeOverrides)
1618 Объявляет — FEnableOverridableSerializationScope OverridableSerializationScope(ControlContext.bEnableOverridableSerialization, ControlContext.OverriddenProperties);
1621 Объявляет — const bool bArePropertyGuidsAvailable = (UnderlyingArchive.UEVer() >= VER_UE4_PROPERTY_GUID_IN_PROPERTY_TAG) && (!FPlatformProperties::RequiresCookedData() || UnderlyingArchive.IsSaveGame()) && ArePropertyGuidsAvailable();
1622 Объявляет — const bool bUseRedirects = (!FPlatformProperties::RequiresCookedData() || UnderlyingArchive.IsSaveGame()) && !UnderlyingArchive.IsLoadingFromCookedPackage();
1624 Если (UnderlyingArchive.IsLoading())
1626   Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
1627     Если (UnderlyingArchive.IsTextFormat())
1629       Вызывает LoadTaggedPropertiesFromText(Slot, Data, DefaultsStruct, Defaults, BreakRecursionIfFullyLoad)
1631     Фрагмент с неоднозначным синтаксисом — else
1635   Объявляет — TSharedPtr<FPropertyPathNameTree> UnknownPropertyTree;
1636   Объявляет — bool bSearchedForUnknownPropertyTree = false;
1639   Объявляет — FStructuredArchive::FStream PropertiesStream = Slot.EnterStream();
1644   Объявляет — FProperty* Property = PropertyLink;
1645   Объявляет — bool bAdvanceProperty = false;
1646   Объявляет — int32 RemainingArrayDim = Property ? Property->ArrayDim : 0;
1649   Цикл с условием — while (!UnderlyingArchive.IsCriticalError())
1651     Объявляет — FStructuredArchive::FRecord PropertyRecord = PropertiesStream.EnterElement().EnterRecord();
1653     Объявляет — FPropertyTag Tag;
1654     Операция — PropertyRecord << SA_VALUE(TEXT("Tag"), Tag)
1656     Если (Tag.Name.IsNone())
1658       Выходит из ближайшего цикла или switch — break;
1662     Если (bAdvanceProperty && --RemainingArrayDim <= 0)
1664       Записывает в Property значение Property->PropertyLinkNext
1666       Цикл с условием — while (Property && !Property->ShouldSerializeValue(UnderlyingArchive))
1668         Записывает в Property значение Property->PropertyLinkNext
1670       Записывает в RemainingArrayDim значение Property ? Property->ArrayDim : 0
1672     Записывает в bAdvanceProperty значение false
1675     Если (bArePropertyGuidsAvailable && Tag.HasPropertyGuid)
1678       Объявляет — FName Result = FindPropertyNameFromGuid(Tag.PropertyGuid);
1679       Если (Result != NAME_None && Tag.Name != Result)
1681         Записывает в Tag.Name значение Result
1685     Если (Property == nullptr || Property->GetFName() != Tag.Name)
1688       Если (bUseRedirects && !UnderlyingArchive.HasAnyPortFlags(PPF_DuplicateForPIE | PPF_Duplicate))
1690         Перебор — for (UStruct* CheckStruct : GetOwnerStruct()->GetSuperStructIterator())
1692           Объявляет — FName NewTagName = FProperty::FindRedirectedPropertyName(CheckStruct, Tag.Name);
1693           Если (!NewTagName.IsNone())
1695             Записывает в Tag.Name значение NewTagName
1696             Выходит из ближайшего цикла или switch — break;
1701       Объявляет — FProperty* CurrentProperty = Property;
1703       Цикл — for (; Property; Property = Property->PropertyLinkNext)
1705         Если (Property->GetFName() == Tag.Name)
1707           Выходит из ближайшего цикла или switch — break;
1711       Если (Property == nullptr)
1713         Цикл — for (Property = PropertyLink; Property && Property != CurrentProperty; Property = Property->PropertyLinkNext)
1715           Если (Property->GetFName() == Tag.Name)
1717             Выходит из ближайшего цикла или switch — break;
1721         Если (Property == CurrentProperty)
1724           Записывает в Property значение nullptr
1728       Записывает в RemainingArrayDim значение Property ? Property->ArrayDim : 0
1731     Объявляет — const int64 StartOfProperty = UnderlyingArchive.Tell();
1733     Если (!Property)
1735       Записывает в Property значение CustomFindProperty(Tag.Name)
1738     Если (Tag.SerializeType == EPropertyTagSerializeType::Skipped)
1740       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1741         Если (SerializeContext->bTrackInitializedProperties && Property && (Tag.OverrideOperation != EOverriddenPropertyOperation::SubObjectsShadowing))
1743           Вызывает UE::FInitializedPropertyValueState(this, Data).Set(Property, Tag.ArrayIndex)
1746       Переходит к следующей итерации — continue;
1749     Если (bUseRedirects)
1751       Если (UE::FPropertyTypeName NewTypeName = ApplyRedirectsToPropertyType(Tag.GetType(), Property); !NewTypeName.IsEmpty())
1753         Вызывает Tag.SetType(NewTypeName)
1757     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1759       Если (UNLIKELY(SerializeContext->bImpersonateProperties && Property && !Property->CanSerializeFromTypeName(Tag.GetType())))
1761         Цикл — for (FProperty* PropertyMatch = PropertyLink; PropertyMatch; PropertyMatch = PropertyMatch->PropertyLinkNext)
1763           Если (PropertyMatch->GetFName() == Tag.Name && PropertyMatch->CanSerializeFromTypeName(Tag.GetType()))
1765             Записывает в Property значение PropertyMatch
1766             Выходит из ближайшего цикла или switch — break;
1771       Объявляет — TOptional<UE::FSerializedPropertyPathScope> SerializedPropertyPath;
1772       Если (SerializeContext->bTrackSerializedPropertyPath)
1774         Объявляет — const FName Name = Property ? Property->GetFName() : Tag.Name;
1775         Объявляет — const int32 Index = Tag.ArrayIndex > 0 || (Property && Property->ArrayDim > 1) ? Tag.ArrayIndex : INDEX_NONE;
1776         Объявляет — const UE::FPropertyPathNameSegment Segment{Name, Tag.GetType(), Index};
1777         Вызывает SerializedPropertyPath.Emplace(SerializeContext, Segment)
1781     Вызывает Tag.SetProperty(Property)
1783     Объявляет — bool bTryStoreUnknownPropertyPath = false;
1785     Если (Property)
1787       Ветка препроцессора — #if WITH_EDITOR
1788         Если (BreakRecursionIfFullyLoad && BreakRecursionIfFullyLoad->HasAllFlags(RF_LoadCompleted))
1791         Фрагмент с неоднозначным синтаксисом — else
1794       Если ((Property->PropertyFlags & CPF_EditorOnly) && !FPlatformProperties::HasEditorOnlyData() && !GForceLoadEditorOnly)
1798       Иначе
1798         Если (Tag.ArrayIndex >= Property->ArrayDim || Tag.ArrayIndex < 0)
1800           Вызывает UE_LOGF(LogClass, Warning, "Array bound exceeded in %ls of %ls - %d exceeds [0-%d] in package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(GetFName()), Tag.ArrayIndex, Property->ArrayDim - 1, *UnderlyingArchive.GetArchiveName())
1803         Иначе
1803           Если (!Property->ShouldSerializeValue(UnderlyingArchive))
1805             Вызывает UE_CLOGF((UnderlyingArchive.IsPersistent() && FPlatformProperties::RequiresCookedData()), LogClass, Warning, "Skipping saved property %ls of %ls since it is no longer serializable for asset:  %ls. (Maybe resave asset?)", *Tag.Name.ToString(), *GetName(), *UnderlyingArchive.GetArchiveName())
1807       Ветка препроцессора — #if WITH_EDITORONLY_DATA
1810         Объявляет — else if (Tag.OverrideOperation == EOverriddenPropertyOperation::SubObjectsShadowing && (!SerializeContext->bImpersonateProperties ))
1813         Вызывает UnderlyingArchive.Seek(StartOfProperty + Tag.Size)
1814         Записывает в bAdvanceProperty значение true
1817       Операция — else { FStructuredArchive::FSlot ValueSlot = PropertyRecord.EnterField(TEXT("Value"))
1821       Выбор ветви — switch (Property->ConvertFromType(Tag, ValueSlot, Data, DefaultsStruct, Defaults))
1823         Ветка EConvertFromTypeResult::Converted
1824           Записывает в bAdvanceProperty значение true
1825           Записывает в bTryStoreUnknownPropertyPath значение true
1826           Выходит из ближайшего цикла или switch — break;
1828         Ветка EConvertFromTypeResult::Serialized
1829           Записывает в bAdvanceProperty значение !UnderlyingArchive.IsCriticalError()
1830           Выходит из ближайшего цикла или switch — break;
1832         Ветка EConvertFromTypeResult::UseSerializeItem
1833           Если (const FName PropID = Property->GetID(); Tag.Type != PropID)
1835             Вызывает UE_LOGF(LogClass, Warning, "Type mismatch in %ls of %ls - Previous (%ls) Current(%ls) in package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(GetFName()), *WriteToString<32>(Tag.Type), *WriteToString<32>(PropID), *UnderlyingArchive.GetArchiveName())
1839             Записывает в bTryStoreUnknownPropertyPath значение true
1841           Иначе
1843             Объявляет — uint8* DestAddress = Property->ContainerPtrToValuePtr<uint8>(Data, Tag.ArrayIndex);
1844             Объявляет — const uint8* DefaultsFromParent = Property->ContainerPtrToValuePtrForDefaults<uint8>(DefaultsStruct, Defaults, Tag.ArrayIndex);
1847             Вызывает Tag.SerializeTaggedProperty(ValueSlot, Property, DestAddress, DefaultsFromParent)
1848             Записывает в bAdvanceProperty значение !UnderlyingArchive.IsCriticalError()
1850           Выходит из ближайшего цикла или switch — break;
1852         Ветка EConvertFromTypeResult::CannotConvert
1853           Записывает в bTryStoreUnknownPropertyPath значение true
1854           Выходит из ближайшего цикла или switch — break;
1856         Ветка default
1857           Вызывает checkNoEntry()
1858           Выходит из ближайшего цикла или switch — break;
1862   Операция — else { bTryStoreUnknownPropertyPath = true
1867   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1869     Если (UNLIKELY(bTryStoreUnknownPropertyPath))
1871       Если (!bSearchedForUnknownPropertyTree)
1873         Записывает в bSearchedForUnknownPropertyTree значение true
1874         Если (SerializeContext->bTrackUnknownProperties)
1876           Если (UObject* Object = SerializeContext->SerializedObject)
1878             Записывает в UnknownPropertyTree значение FUnknownPropertyTree(Object).FindOrCreate()
1883       Если (UnknownPropertyTree)
1885         Вызывает UnknownPropertyTree->Add(SerializeContext->SerializedPropertyPath).SetTag(Tag)
1887         Объявляет — const bool bSerializeValue = PropertyTypeContainsStructOrEnum(Tag.GetType());
1888         Объявляет — const bool bRestoreOverrideOperation = Tag.OverrideOperation != EOverriddenPropertyOperation:: None && !Property && !UnderlyingArchive.IsTransacting();
1891         Если (bSerializeValue || bRestoreOverrideOperation)
1893           Объявляет — TUniquePtr<FField> TempField(FField::TryConstruct(Tag.Type, {}, Tag.Name));
1894           Если (FProperty* TempProperty = CastField<FProperty>(TempField.Get()); TempProperty && TempProperty->LoadTypeName(Tag.GetType(), &Tag))
1896             Вызывает TempProperty->Link(UnderlyingArchive)
1899             Если (bSerializeValue)
1901               Объявляет — TGuardValue<bool> ScopedLoadingUnknownPropertyTree(SerializeContext->bIsLoadingToUnknownPropertyTree, true);
1902               Вызывает UnderlyingArchive.Seek(StartOfProperty)
1903               Объявляет — FStructuredArchive::FSlot ValueSlotCopy = PropertyRecord.EnterField(TEXT("Value"));
1904               Объявляет — void* TempData = TempProperty->AllocateAndInitializeValue();
1905               Вызывает Tag.SerializeTaggedProperty(ValueSlotCopy, TempProperty, (uint8*)TempData, nullptr)
1906               Вызывает TempProperty->DestroyAndFreeValue(TempData)
1910             Если (bRestoreOverrideOperation)
1912               Если (FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties())
1914                 Вызывает OverriddenProperties->ConditionallyRestoreOverriddenPropertyOperation(Tag.OverrideOperation, UnderlyingArchive.GetSerializedPropertyChain(), TempProperty)
1923   Объявляет — int64 Loaded = UnderlyingArchive.Tell() - StartOfProperty;
1925   Если (bAdvanceProperty)
1927     Вызывает checkf(Tag.Size == Loaded, TEXT("Size mismatch in %s of %s of type %s. Loaded %" INT64_FMT " bytes but expected %d. Package: %s. Property: '%s'. Type: '%s'."), *Tag.Name.ToString(), *GetName(), *WriteToString<64>(Tag.GetType()), Loaded, Tag.Size, *UnderlyingArchive.GetArchiveName(), Property ? *Property->GetName() : TEXT(""), *GetFullName())
1934     Если (!UnderlyingArchive.IsTransacting())
1936       Если (FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties())
1938         Вызывает OverriddenProperties->ConditionallyRestoreOverriddenPropertyOperation(Tag.OverrideOperation, UnderlyingArchive.GetSerializedPropertyChain(), Property)
1942     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1943       Если ((Tag.OverrideOperation != EOverriddenPropertyOperation::SubObjectsShadowing))
1945         Если (SerializeContext->bTrackInitializedProperties && Property)
1947           Вызывает UE::FInitializedPropertyValueState(this, Data).Set(Property, Tag.ArrayIndex)
1949         Если (SerializeContext->bTrackSerializedProperties && Property)
1951           Вызывает UE::FSerializedPropertyValueState(this, Data).Set(Property, Tag.ArrayIndex)
1956   Иначе
1956     Если (Tag.Size != Loaded)
1958       Ветка препроцессора — #if UE_INTERNAL_LINKER_BOUNDS
1959         Если (!UnderlyingArchive.IsCriticalError())
1959           Операция — 
1962       Вызывает checkf(Tag.Size > 0, TEXT("Invalid property tag size %d in %s of %s of type %s. Package: %s. Property: '%s'. Type: '%s'."), Tag.Size, *Tag.Name.ToString(), *GetName(), *WriteToString<64>(Tag.GetType()), *UnderlyingArchive.GetArchiveName(), Property ? *Property->GetName() : TEXT(""), *GetFullName())
1965       Вызывает UnderlyingArchive.Seek(StartOfProperty + Tag.Size)
```

<a id="sym-1242208"></a>

## UStruct::FinishDestroy

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2109 · function

```
void UStruct::FinishDestroy()
```

AST · строки 2109–2114

```
2111 Вызывает DestroyUnversionedSchema(this)
2112 Вызывает Script.Empty()
2113 Вызывает Super::FinishDestroy()
```

<a id="sym-1242209"></a>

## DestroyPropertyLinkedList

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2117 · function

```
void DestroyPropertyLinkedList(FField * & PropertiesToDestroy)
```

AST · строки 2117–2126

```
2119 Цикл — for (FField* FieldToDestroy = PropertiesToDestroy; FieldToDestroy; )
2121   Объявляет — FField* NextField = FieldToDestroy->Next;
2122   Операция — delete FieldToDestroy
2123   Записывает в FieldToDestroy значение NextField
2125 Записывает в PropertiesToDestroy значение nullptr
```

<a id="sym-1242210"></a>

## UStruct::DestroyChildPropertiesAndResetPropertyLinks

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2128 · function

```
void UStruct::DestroyChildPropertiesAndResetPropertyLinks()
```

AST · строки 2128–2140

```
2130 Вызывает DestroyPropertyLinkedList(ChildProperties)
2131 Записывает в PropertyLink значение nullptr
2132 Записывает в RefLink значение nullptr
2133 Записывает в DestructorLink значение nullptr
2134 Записывает в PostConstructLink значение nullptr
2135 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2136   Записывает в FieldPathSerialNumber значение GetNextFieldPathSerialNumber()
2137   Записывает в bHasAssetRegistrySearchableProperties значение false
2139 Вызывает DestroyUnversionedSchema(this)
```

<a id="sym-1242211"></a>

## UStruct::~UStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2142 · function

```
UStruct::~UStruct()
```

AST · строки 2142–2152

```
2148 Вызывает DestroyPropertyLinkedList(ChildProperties)
2149 Вызывает DeleteUnresolvedScriptProperties()
2151 Вызывает DestructItem(&Script)
```

<a id="sym-1242212"></a>

## IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2154 · prototype

```
IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER(UStruct)
```

[Одноимённые определения макроса](macros.md#macro-642)

<a id="sym-1242213"></a>

## UStruct::ConvertUFieldsToFFields

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2157 · function

```
void UStruct::ConvertUFieldsToFFields()
```

AST · строки 2157–2215

```
2159 Объявляет — TArray<FField*> NewChildProperties;
2160 Объявляет — UField* OldField = Children;
2161 Объявляет — UField* PreviousUnconvertedField = nullptr;
2164 Цикл с условием — while (OldField)
2166   Если (OldField->IsA<UProperty>())
2168     Объявляет — FField* NewField = OldField->GetAssociatedFField();
2169     Если (!NewField)
2171       Записывает в NewField значение FField::CreateFromUField(OldField)
2172       Вызывает OldField->SetAssociatedFField(NewField)
2173       Вызывает check(NewField)
2175     Вызывает NewChildProperties.Add(NewField)
2177     Если (PreviousUnconvertedField)
2179       Записывает в PreviousUnconvertedField->Next значение OldField->Next
2181     Иначе
2183       Записывает в Children значение OldField->Next
2187     Вызывает FLinkerLoad::InvalidateExport(OldField)
2189     Вызывает OldField->Rename(*MakeUniqueObjectName(GetTransientPackage(), OldField->GetClass()).ToString(), GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
2190     Вызывает OldField->RemoveFromRoot()
2192   Иначе
2195     Если (PreviousUnconvertedField)
2197       Записывает в PreviousUnconvertedField->Next значение OldField
2199     Иначе
2201       Записывает в Children значение OldField
2203     Записывает в PreviousUnconvertedField значение OldField
2205   Записывает в OldField значение OldField->Next
2208 Цикл — for (int32 ChildPropertyIndex = NewChildProperties.Num() - 1; ChildPropertyIndex >= 0; --ChildPropertyIndex)
2210   Объявляет — FField* NewField = NewChildProperties[ChildPropertyIndex];
2211   Вызывает check(NewField->Next == nullptr)
2212   Записывает в NewField->Next значение ChildProperties
2213   Записывает в ChildProperties значение NewField
```

<a id="sym-1242214"></a>

## UStruct::SerializeProperties

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2218 · function

```
void UStruct::SerializeProperties(FArchive & Ar)
```

AST · строки 2218–2288

```
2220 Объявляет — int32 PropertyCount = 0;
2222 Если (Ar.IsSaving())
2225   Цикл — for (FField* Field = ChildProperties; Field; Field = Field->Next)
2227     Объявляет — bool bSaveProperty = true;
2228     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2229       Объявляет — FProperty* Property = CastField<FProperty>(Field);
2230       Если (Property)
2232         Записывает в bSaveProperty значение !(Ar.IsFilterEditorOnly() && Property->IsEditorOnlyProperty())
2235     Если (bSaveProperty)
2237       Операция — PropertyCount++
2242 Операция — Ar << PropertyCount
2244 Если (Ar.IsLoading())
2247   Объявляет — TArray<FField*> LoadedProperties;
2248   Вызывает LoadedProperties.Reserve(PropertyCount)
2249   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < PropertyCount; ++PropertyIndex)
2251     Объявляет — FName PropertyTypeName;
2252     Операция — Ar << PropertyTypeName
2253     Объявляет — FField* Prop = FField::Construct(PropertyTypeName, this, NAME_None);
2254     Вызывает check(Prop)
2255     Вызывает Prop->Serialize(Ar)
2256     Вызывает LoadedProperties.Add(Prop)
2258   Цикл — for (int32 PropertyIndex = LoadedProperties.Num() - 1; PropertyIndex >= 0; --PropertyIndex)
2260     Объявляет — FField* Prop = LoadedProperties[PropertyIndex];
2261     Записывает в Prop->Next значение ChildProperties
2262     Записывает в ChildProperties значение Prop
2265 Иначе
2267   Объявляет — int32 VerifySerializedFieldsCount = 0;
2268   Цикл — for (FField* Field = ChildProperties; Field; Field = Field->Next)
2270     Объявляет — bool bSaveProperty = true;
2271     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2272       Объявляет — FProperty* Property = CastField<FProperty>(Field);
2273       Если (Property)
2275         Записывает в bSaveProperty значение !(Ar.IsFilterEditorOnly() && Property->IsEditorOnlyProperty())
2278     Если (bSaveProperty)
2280       Объявляет — FName PropertyTypeName = Field->GetClass()->GetFName();
2281       Операция — Ar << PropertyTypeName
2282       Вызывает Field->Serialize(Ar)
2283       Операция — VerifySerializedFieldsCount++
2286   Вызывает check(!Ar.IsSaving() || VerifySerializedFieldsCount == PropertyCount)
```

<a id="sym-1242215"></a>

## UStruct::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2290 · function

```
void UStruct::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 2290–2489

```
2292 Вызывает Super::Serialize(Ar)
2294 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
2295   Объявляет — UStruct* SuperStructBefore = GetSuperStruct();
2298 Операция — Ar << SuperStruct
2300 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
2301   Если (Ar.IsLoading())
2303     Вызывает this->ReinitializeBaseChainArray()
2307   Иначе
2307     Если (SuperStructBefore)
2309       Объявляет — UStruct* SuperStructAfter = GetSuperStruct();
2310       Если (SuperStructBefore != SuperStructAfter)
2312         Вызывает this->ReinitializeBaseChainArray()
2317 Вызывает Ar.UsingCustomVersion(FFrameworkObjectVersion::GUID)
2318 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
2320 Если (Ar.CustomVer(FFrameworkObjectVersion::GUID) < FFrameworkObjectVersion::RemoveUField_Next)
2322   Операция — Ar << Children
2324 Иначе
2326   Объявляет — TArray<UField*> ChildArray;
2327   Если (Ar.IsLoading())
2329     Операция — Ar << ChildArray
2332     Записывает в Children значение nullptr
2333     Если (ChildArray.Num() > 0)
2335       Объявляет — UField* CurrentChild = nullptr;
2336       Объявляет — int32 Index = 0;
2337       Цикл — for (; Index < ChildArray.Num(); ++Index)
2339         Если (ChildArray[Index])
2341           Записывает в Children значение ChildArray[Index]
2342           Записывает в CurrentChild значение Children
2343           Выходит из ближайшего цикла или switch — break;
2346       Если (CurrentChild)
2348         Цикл — for (Index+=1; Index < ChildArray.Num(); ++Index)
2350           Если (ChildArray[Index])
2352             Записывает в CurrentChild->Next значение ChildArray[Index]
2353             Записывает в CurrentChild значение ChildArray[Index]
2357         Записывает в CurrentChild->Next значение nullptr
2361   Иначе
2363     Объявляет — UField* Child = Children;
2364     Цикл с условием — while (Child)
2366       Вызывает ChildArray.Add(Child)
2367       Записывает в Child значение Child->Next
2369     Операция — Ar << ChildArray
2373 Если (Ar.CustomVer(FCoreObjectVersion::GUID) >= FCoreObjectVersion::FProperties)
2375   Вызывает SerializeProperties(Ar)
2378 Если (Ar.IsLoading())
2380   Объявляет — FStructScriptLoader ScriptLoadHelper(/*TargetScriptContainer =*/this, Ar);
2381   Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2382     Объявляет — bool const bAllowDeferredScriptSerialization = true;
2383     Ветка препроцессора — #else // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
2384       Объявляет — bool const bAllowDeferredScriptSerialization = false;
2390   Вызывает ScriptLoadHelper.LoadStructWithScript(this, Ar, bAllowDeferredScriptSerialization)
2392   Если (!dynamic_cast<UClass*>(this) && !(Ar.GetPortFlags() & PPF_Duplicate))
2395     Вызывает Link(Ar, true)
2398 Иначе
2400   Объявляет — int32 ScriptBytecodeSize = Script.Num();
2401   Объявляет — int64 ScriptStorageSizeOffset = INDEX_NONE;
2403   Если (Ar.IsSaving())
2405     Операция — Ar << ScriptBytecodeSize
2407     Объявляет — int32 ScriptStorageSize = 0;
2409     Записывает в ScriptStorageSizeOffset значение Ar.Tell()
2410     Операция — Ar << ScriptStorageSize
2414   Если (!GIsDuplicatingClassForReinstancing)
2418     Объявляет — int32 iCode = 0;
2419     Объявляет — int64 const BytecodeStartOffset = Ar.Tell();
2421     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // ScriptSHAHash is no longer supported; delete this if block when deleting it. if (Ar.IsPersistent() && Ar.GetLinker())
2426     Объявляет — FLinkerSave* LinkerSave = CastChecked<FLinkerSave>(Ar.GetLinker());
2429     Объявляет — FArchive* SavedSaver = LinkerSave->Saver;
2432     Объявляет — TArray<uint8> TempScript;
2433     Объявляет — FMemoryWriter MemWriter(TempScript, Ar.IsPersistent());
2434     Записывает в LinkerSave->Saver значение &MemWriter
2437     Объявляет — FPropertyProxyArchive PropertyAr(Ar, iCode, this);
2439     Цикл с условием — while (iCode < ScriptBytecodeSize)
2441       Вызывает SerializeExpr(iCode, PropertyAr)
2446     Записывает в LinkerSave->Saver значение SavedSaver
2449     Вызывает Ar.Serialize(TempScript.GetData(), TempScript.Num())
2452     Вызывает LinkerSave->UpdateScriptSHAKey(TempScript)
2454     Вложенное определение — else
2464     Если (iCode != ScriptBytecodeSize)
2466       Вызывает UE_LOGF(LogClass, Fatal, "Script serialization mismatch: Got %i, expected %i", iCode, ScriptBytecodeSize)
2469     Если (Ar.IsSaving())
2471       Объявляет — int64 const BytecodeEndOffset = Ar.Tell();
2474       Вызывает Ar.Seek(ScriptStorageSizeOffset)
2475       Объявляет — int32 ScriptStorageSize = IntCastChecked<int32>(BytecodeEndOffset - BytecodeStartOffset);
2476       Операция — Ar << ScriptStorageSize
2479       Вызывает Ar.Seek(BytecodeEndOffset)
2485 Если (Ar.IsObjectReferenceCollector() && !Ar.IsPersistent())
2487   Операция — Ar << ScriptAndPropertyObjectReferences
```

<a id="sym-1242216"></a>

## UStruct::PostLoad

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2491 · function

```
void UStruct::PostLoad()
```

AST · строки 2491–2521

```
2493 Вызывает Super::PostLoad()
2496 Если (UnresolvedScriptProperties)
2498   Перебор — for (TPair<TFieldPath<FField>, int32>& MissingProperty : *UnresolvedScriptProperties)
2500     Объявляет — FField* ResolvedProperty = MissingProperty.Key.Get(this);
2501     Если (ResolvedProperty)
2503       Вызывает check((int32)Script.Num() >= (int32)(MissingProperty.Value + sizeof(FField*)))
2504       Объявляет — FField** TargetScriptPropertyPtr = (FField**)(Script.GetData() + MissingProperty.Value);
2505       Записывает в *TargetScriptPropertyPtr значение ResolvedProperty
2509       Объявляет — auto ScriptAndPropertyObjectReferencesView = MutableView(ScriptAndPropertyObjectReferences);
2510       Объявляет — FPropertyReferenceCollector Collector(this, ScriptAndPropertyObjectReferencesView);
2511       Вызывает ResolvedProperty->AddReferencedObjects(Collector)
2514     Иначе
2514       Если (!MissingProperty.Key.IsPathToFieldEmpty())
2516         Вызывает UE_LOGF(LogClass, Warning, "Failed to resolve bytecode referenced field from path: %ls when loading %ls", *MissingProperty.Key.ToString(), *GetFullName())
2519   Вызывает DeleteUnresolvedScriptProperties()
```

<a id="sym-1242217"></a>

## UStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2523 · function

```
void UStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 2523–2539

```
2525 Объявляет — UStruct* This = CastChecked<UStruct>(InThis);
2526 Ветка препроцессора — #if WITH_EDITOR
2527   Если ( GIsEditor )
2530     Вызывает Collector.AddReferencedObject( This->SuperStruct, This )
2531     Вызывает Collector.AddReferencedObject( This->Children, This )
2532     Вызывает Collector.AddReferencedObjects(This->ScriptAndPropertyObjectReferences, This)
2535 Ветка препроцессора — #if WITH_EDITORONLY_DATA
2536   Вызывает Collector.AddReferencedObjects(This->PropertyWrappers, This)
2538 Вызывает Super::AddReferencedObjects( This, Collector )
```

<a id="sym-1242218"></a>

## UStruct::SetSuperStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2541 · function

```
void UStruct::SetSuperStruct(UStruct * NewSuperStruct)
```

AST · строки 2541–2547

```
2543 Записывает в SuperStruct значение NewSuperStruct
2544 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
2545   Вызывает this->ReinitializeBaseChainArray()
```

<a id="sym-1242219"></a>

## UStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2549 · function

```
FString UStruct::GetAuthoredNameForField(const UField * Field) const
```

AST · строки 2549–2556

```
2551 Если (Field)
2553   Возвращает Field->GetName()
2555 Возвращает FString()
```

<a id="sym-1242220"></a>

## UStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2558 · function

```
FString UStruct::GetAuthoredNameForField(const FField * Field) const
```

AST · строки 2558–2565

```
2560 Если (Field)
2562   Возвращает Field->GetName()
2564 Возвращает FString()
```

<a id="sym-1242221"></a>

## UStruct::GetBoolMetaDataHierarchical

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2568 · function

```
bool UStruct::GetBoolMetaDataHierarchical(const FName & Key) const
```

AST · строки 2568–2580

```
2570 Объявляет — bool bResult = false;
2571 Перебор — for(const UStruct* TestStruct : GetSuperStructIterator())
2573   Если ( TestStruct->HasMetaData(Key) )
2575     Записывает в bResult значение TestStruct->GetBoolMetaData(Key)
2576     Выходит из ближайшего цикла или switch — break;
2579 Возвращает bResult
```

<a id="sym-1242222"></a>

## UStruct::GetStringMetaDataHierarchical

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2582 · function

```
bool UStruct::GetStringMetaDataHierarchical(const FName & Key,FString * OutValue) const
```

AST · строки 2582–2598

```
2584 Перебор — for (const UStruct* TestStruct : GetSuperStructIterator())
2586   Если (const FString* FoundMetaData = TestStruct->FindMetaData(Key))
2588     Если (OutValue != nullptr)
2590       Записывает в *OutValue значение *FoundMetaData
2593     Возвращает true
2597 Возвращает false
```

<a id="sym-1242223"></a>

## UStruct::HasMetaDataHierarchical

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2600 · function

```
const UStruct * UStruct::HasMetaDataHierarchical(const FName & Key) const
```

AST · строки 2600–2611

```
2602 Перебор — for (const UStruct* TestStruct : GetSuperStructIterator())
2604   Если (TestStruct->HasMetaData(Key))
2606     Возвращает TestStruct
2610 Возвращает nullptr
```

<a id="sym-1242224"></a>

## UStruct::ActivateTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2617 · function

```
bool UStruct::ActivateTrackingPropertyValueFlag(EPropertyValueFlags Flags,void * Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2617–2620

```
2619 Возвращает false
```

<a id="sym-1242225"></a>

## UStruct::IsTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2622 · function

```
bool UStruct::IsTrackingPropertyValueFlag(EPropertyValueFlags Flags,const void * Data) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2622–2625

```
2624 Возвращает false
```

<a id="sym-1242226"></a>

## UStruct::HasPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2627 · function

```
bool UStruct::HasPropertyValueFlag(EPropertyValueFlags Flags,const void * Data,const FProperty * Property,int32 ArrayIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2627–2630

```
2629 Возвращает true
```

<a id="sym-1242227"></a>

## UStruct::SetPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2632 · function

```
void UStruct::SetPropertyValueFlag(EPropertyValueFlags Flags,bool bValue,void * Data,const FProperty * Property,int32 ArrayIndex) const
```

AST · строки 2632–2634

```
2633 Пустое тело функции.
```

<a id="sym-1242228"></a>

## UStruct::ResetPropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2636 · function

```
void UStruct::ResetPropertyValueFlags(EPropertyValueFlags Flags,void * Data) const
```

AST · строки 2636–2638

```
2637 Пустое тело функции.
```

<a id="sym-1242229"></a>

## UStruct::SerializePropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2640 · function

```
void UStruct::SerializePropertyValueFlags(EPropertyValueFlags Flags,void * Data,FStructuredArchiveRecord Record,FArchiveFieldName Name) const
```

AST · строки 2640–2642

```
2641 Пустое тело функции.
```

<a id="sym-1242230"></a>

## HandlePlaceholderScriptRef

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2656 · function

```
void HandlePlaceholderScriptRef(void * ScriptPtr)
```

AST · строки 2656–2674

```
2658 Объявляет — ScriptPointerType Temp = FPlatformMemory::ReadUnaligned<ScriptPointerType>(ScriptPtr);
2659 Объявляет — UObject*& ExprPtrRef = (UObject*&)Temp;
2661 Объявляет — TObjectPtr<UObject> ObjPtr(ExprPtrRef);
2662 Если (!ObjPtr.IsResolved())
2664   Завершает вызов без значения
2666 Иначе
2666   Если (ULinkerPlaceholderClass* PlaceholderObj = Cast<ULinkerPlaceholderClass>(ExprPtrRef))
2668     Вызывает PlaceholderObj->AddReferencingScriptExpr((UClass**)(&ExprPtrRef))
2670   Иначе
2670     Если (ULinkerPlaceholderFunction* PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(ExprPtrRef))
2672       Вызывает PlaceholderFunc->AddReferencingScriptExpr((UFunction**)(&ExprPtrRef))
```

<a id="sym-1242231"></a>

## UStruct::SerializeExpr

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2686 · function

```
EExprToken UStruct::SerializeExpr(int32 & iCode,FArchive & Ar)
```

AST · строки 2686–2694

```
2688 Операция — #define SERIALIZEEXPR_INC
2689 Операция — #define SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
2690 Операция — #include "UObject/ScriptSerialization.inl"
2691 Возвращает Expr
2692 Операция — #undef SERIALIZEEXPR_INC
2693 Операция — #undef SERIALIZEEXPR_AUTO_UNDEF_XFER_MACROS
```

<a id="sym-1242232"></a>

## UStruct::GetStructPathName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2696 · function

```
FTopLevelAssetPath UStruct::GetStructPathName() const
```

AST · строки 2696–2701

```
2699 Вызывает checkf(GetOuter() == GetPackage(), TEXT("Only top level objects are supported by FTopLevelAssetPath. This object is a subobject: \"%s\""), *GetPathName())
2700 Возвращает FTopLevelAssetPath(GetOuter()->GetFName(), GetFName())
```

<a id="sym-1242233"></a>

## UStruct::InstanceSubobjectTemplates

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2703 · function

```
void UStruct::InstanceSubobjectTemplates(TNotNull<void * > Data,const void * DefaultData,const UStruct * DefaultStruct,TNotNull<UObject * > Owner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 2703–2729

```
2705 Объявляет — const FObjectInitializer* ObjInitializer = FUObjectThreadContext::Get().TopInitializer();
2710 Объявляет — const bool bUsesDynamicInstancing = Owner->GetClass()->ShouldUseDynamicSubobjectInstancing();
2711 Цикл — for (FProperty* Property = RefLink; Property != nullptr; Property = Property->NextRef)
2713   Объявляет — const bool bPropertySupportsInstancing = bUsesDynamicInstancing || Property->ContainsInstancedObjectProperty() || Property->HasAnyPropertyFlags(CPF_AllowSelfReference) ;
2719   Объявляет — const bool bPropertyInExclusionList = (InstanceGraph && InstanceGraph->IsPropertyInSubobjectExclusionList(Property)) || (ObjInitializer && ObjInitializer->IsPropertyInSubobjectExclusionList(Property)) ;
2724   Если (bPropertySupportsInstancing && !bPropertyInExclusionList)
2726     Вызывает Property->InstanceSubobjects(Property->ContainerPtrToValuePtr<uint8>(Data), Property->ContainerPtrToValuePtrForDefaults<uint8>(DefaultStruct, DefaultData), Owner, InstanceGraph)
```

<a id="sym-1242234"></a>

## UStruct::IsChildOf

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2735 · function

```
bool UStruct::IsChildOf(const UStruct * SomeBase) const
```

AST · строки 2735–2762

```
2737 Если (SomeBase == nullptr)
2739   Возвращает false
2742 Объявляет — bool bOldResult = false;
2744 Перебор — for (const UStruct* TempStruct : GetSuperStructIterator())
2746   Если ( TempStruct == SomeBase )
2748     Записывает в bOldResult значение true
2749     Выходит из ближайшего цикла или switch — break;
2753 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
2754   Объявляет — const bool bNewResult = IsChildOfUsingStructArray(*SomeBase);
2757 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_COMPARE_WITH_OUTERWALK
2758   Вызывает ensureMsgf(bOldResult == bNewResult, TEXT("New cast code failed"))
2761 Возвращает bOldResult
```

<a id="sym-1242235"></a>

## GetDeferredCppStructOps

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2905 · function

```
TMap<FTopLevelAssetPath,UScriptStruct::ICppStructOps * > & GetDeferredCppStructOps()
```

Границы Ctags · строки 2905–2919

```
2907 Объявляет — static struct TMapWithAutoCleanup : public TMap<FTopLevelAssetPath, UScriptStruct::ICppStructOps*> { ~TMapWithAutoCleanup() { for (ElementSetType::TConstIterator It(Pairs); It; ++It) { delete It->Value; } } } DeferredCppStructOps;
2918 Возвращает DeferredCppStructOps
```

<a id="sym-1242236"></a>

## GetDeferredCppStructOps::TMapWithAutoCleanup::~TMapWithAutoCleanup

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2909 · function

```
GetDeferredCppStructOps::TMapWithAutoCleanup::~TMapWithAutoCleanup()
```

AST · строки 2909–2915

```
2911 Цикл — for (ElementSetType::TConstIterator It(Pairs); It; ++It)
2913   Операция — delete It->Value
```

<a id="sym-1242237"></a>

## FindConstructorUninitialized

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 2922 · function

```
bool FindConstructorUninitialized(UStruct * BaseClass,uint8 * Data,uint8 * Defaults)
```

AST · строки 2922–3010

```
2924 Объявляет — bool bAnyProblem = false;
2925 Объявляет — static TSet<FString> PrintedWarnings;
2926 Цикл — for(FProperty* P=BaseClass->PropertyLink; P; P=P->PropertyLinkNext )
2928   Объявляет — int32 Size = P->GetSize();
2929   Объявляет — bool bProblem = false;
2930   Вызывает check(Size)
2931   Объявляет — FBoolProperty* PB = CastField<FBoolProperty>(P);
2932   Объявляет — FStructProperty* PS = CastField<FStructProperty>(P);
2933   Объявляет — FStrProperty* PStr = CastField<FStrProperty>(P);
2934   Объявляет — FArrayProperty* PArray = CastField<FArrayProperty>(P);
2935   Объявляет — FOptionalProperty* POptional = CastField<FOptionalProperty>(P);
2936   Если (PStr)
2941   Иначе
2941     Если (PB)
2943       Вызывает check(Size == PB->GetElementSize())
2944       Если ( PB->GetPropertyValue_InContainer(Data) && !PB->GetPropertyValue_InContainer(Defaults) )
2946         Записывает в bProblem значение true
2949     Иначе
2949       Если (PS)
2952         Если (PS->Struct->GetName() != TEXT("BitArray") && PS->Struct->GetName() != TEXT("SparseArray") && PS->Struct->GetName() != TEXT("Set") && PS->Struct->GetName() != TEXT("Map") && PS->Struct->GetName() != TEXT("MultiMap") && PS->Struct->GetName() != TEXT("ShowFlags_Mirror") && PS->Struct->GetName() != TEXT("Pointer") )
2961           Записывает в bProblem значение FindConstructorUninitialized(PS->Struct, P->ContainerPtrToValuePtr<uint8>(Data), P->ContainerPtrToValuePtr<uint8>(Defaults))
2964       Иначе
2964         Если (PArray)
2966           Записывает в bProblem значение !PArray->Identical_InContainer(Data, Defaults)
2968         Иначе
2968           Если (POptional)
2970             Записывает в bProblem значение !POptional->Identical_InContainer(Data, Defaults)
2972           Иначе
2974             Если (FMemory::Memcmp(P->ContainerPtrToValuePtr<uint8>(Data), P->ContainerPtrToValuePtr<uint8>(Defaults), Size) != 0)
2977               Записывает в bProblem значение true
2980   Если (bProblem)
2982     Объявляет — FString Issue;
2983     Если (PS)
2985       Записывает в Issue значение TEXT("     From ")
2986       Обновляет Issue операцией += с P->GetFullName()
2988     Иначе
2990       Записывает в Issue значение BaseClass->GetPathName() + TEXT(",") + P->GetFullName()
2992     Если (!PrintedWarnings.Contains(Issue))
2994       Записывает в bAnyProblem значение true
2995       Вызывает PrintedWarnings.Add(Issue)
2996       Если (PS)
2998         Вызывает UE_LOGF(LogClass, Warning,"%ls",*Issue)
3001       Иначе
3003         Вызывает UE_LOGF(LogClass, Warning,"Native constructor does not initialize all properties %ls (may need to recompile excutable with new headers)",*Issue)
3009 Возвращает bAnyProblem
```

<a id="sym-1242238"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3014 · function

```
UScriptStruct::UScriptStruct(EStaticConstructor,int32 InSize,int32 InAlignment,EObjectFlags InFlags)
```

AST · строки 3014–3020

```
3015 Инициализирует — : UStruct( EC_StaticConstructor, InSize, InAlignment, InFlags ) , StructFlags(STRUCT_NoFlags) , bPrepareCppStructOpsCompleted(false) , CppStructOps(NULL)
3019 Пустое тело функции.
```

<a id="sym-1242239"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3022 · function

```
UScriptStruct::UScriptStruct(const FObjectInitializer & ObjectInitializer,UScriptStruct * InSuperStruct,ICppStructOps * InCppStructOps,EStructFlags InStructFlags,SIZE_T ExplicitSize,SIZE_T ExplicitAlignment)
```

AST · строки 3022–3029

```
3023 Инициализирует — : UStruct(ObjectInitializer, InSuperStruct, InCppStructOps ? InCppStructOps->GetSize() : ExplicitSize, InCppStructOps ? InCppStructOps->GetAlignment() : ExplicitAlignment ) , StructFlags(EStructFlags(InStructFlags | (InCppStructOps ? STRUCT_Native : STRUCT_NoFlags))) , bPrepareCppStructOpsCompleted(false) , CppStructOps(InCppStructOps)
3028 Вызывает PrepareCppStructOps()
```

<a id="sym-1242240"></a>

## UScriptStruct::UScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3031 · function

```
UScriptStruct::UScriptStruct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 3031–3037

```
3032 Инициализирует — : UStruct(ObjectInitializer) , StructFlags(STRUCT_NoFlags) , bPrepareCppStructOpsCompleted(false) , CppStructOps(NULL)
3036 Пустое тело функции.
```

<a id="sym-1242241"></a>

## UScriptStruct::DeferCppStructOps

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3043 · function

```
void UScriptStruct::DeferCppStructOps(FTopLevelAssetPath Target,ICppStructOps * InCppStructOps)
```

AST · строки 3043–3074

```
3045 Объявляет — TMap<FTopLevelAssetPath, UScriptStruct::ICppStructOps*>& DeferredStructOps = GetDeferredCppStructOps();
3047 Если (UScriptStruct::ICppStructOps* ExistingOps = DeferredStructOps.FindRef(Target))
3049   Ветка препроцессора — #if UE_MERGED_MODULES
3053     Операция — delete InCppStructOps
3054     Завершает вызов без значения
3056     Ветка препроцессора — #else
3058       Объявляет — IReload* Reload = GetActiveReloadInterface();
3059       Если (Reload == nullptr)
3061         Вызывает check(ExistingOps != InCppStructOps)
3062         Операция — delete ExistingOps
3064       Иначе
3064         Если (!Reload->GetEnableReinstancing(false))
3066           Операция — delete InCppStructOps
3067           Завершает вызов без значения
3073 Вызывает DeferredStructOps.Add(Target, InCppStructOps)
```

<a id="sym-1242242"></a>

## UScriptStruct::RemoveDeferredCppStructOps

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3080 · function

```
void UScriptStruct::RemoveDeferredCppStructOps(FTopLevelAssetPath Target)
```

AST · строки 3080–3089

```
3082 Объявляет — TMap<FTopLevelAssetPath, UScriptStruct::ICppStructOps*>& DeferredStructOps = GetDeferredCppStructOps();
3084 Объявляет — UScriptStruct::ICppStructOps* ExistingOps = nullptr;
3085 Если (DeferredStructOps.RemoveAndCopyValue(Target, ExistingOps))
3087   Операция — delete ExistingOps
```

<a id="sym-1242243"></a>

## UScriptStruct::RemoveAllDeferredCppStructOps

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3096 · function

```
void UScriptStruct::RemoveAllDeferredCppStructOps(FName PackageName)
```

AST · строки 3096–3112

```
3098 Вызывает UE_LOGF(LogClass, Verbose, "RemoveAllDeferredCppStructOps: %ls", *PackageName.ToString())
3100 Объявляет — TMap<FTopLevelAssetPath, UScriptStruct::ICppStructOps*>& DeferredStructOps = GetDeferredCppStructOps();
3102 Цикл — for (auto DeferredStructOpsIt = DeferredStructOps.CreateIterator(); DeferredStructOpsIt; ++DeferredStructOpsIt)
3104   Если (DeferredStructOpsIt->Key.GetPackageName() == PackageName)
3106     Объявляет — UScriptStruct::ICppStructOps* ExistingOps = DeferredStructOpsIt->Value;
3107     Вызывает check(ExistingOps)
3108     Операция — delete ExistingOps
3109     Вызывает DeferredStructOpsIt.RemoveCurrent()
```

<a id="sym-1242244"></a>

## UScriptStruct::GetFlattenedStructPathName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3114 · function

```
FTopLevelAssetPath UScriptStruct::GetFlattenedStructPathName() const
```

AST · строки 3114–3117

```
3116 Возвращает FTopLevelAssetPath(GetPackage()->GetFName(), GetFName())
```

<a id="sym-1242245"></a>

## UScriptStruct::PrepareCppStructOps

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3120 · function

```
void UScriptStruct::PrepareCppStructOps()
```

AST · строки 3120–3309

```
3122 Если (bPrepareCppStructOpsCompleted)
3124   Завершает вызов без значения
3126 Если (!CppStructOps)
3133   Записывает в CppStructOps значение GetDeferredCppStructOps().FindRef(GetFlattenedStructPathName())
3134   Если (!CppStructOps)
3136     Если (StructFlags&STRUCT_Native)
3138       Вызывает UE_LOGF(LogClass, Fatal, "Couldn't bind to native struct %ls. Headers need to be rebuilt, or a noexport class is missing a IMPLEMENT_STRUCT.",*GetName())
3140     Вызывает check(!bPrepareCppStructOpsCompleted)
3141     Записывает в bPrepareCppStructOpsCompleted значение true
3142     Завершает вызов без значения
3144   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_Native)
3146   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
3148     Если (!CppStructOps->HasZeroConstructor() && !IsReloadActive())
3150       Объявляет — int32 Size = CppStructOps->GetSize();
3151       Объявляет — uint8* TestData00 = (uint8*)FMemory::Malloc(Size);
3152       Вызывает FMemory::Memzero(TestData00,Size)
3153       Вызывает CppStructOps->Construct(TestData00)
3154       Объявляет — uint8* TestDataFF = (uint8*)FMemory::Malloc(Size);
3155       Вызывает FMemory::Memset(TestDataFF,0xff,Size)
3156       Вызывает CppStructOps->Construct(TestDataFF)
3158       Если (FMemory::Memcmp(TestData00,TestDataFF, Size) != 0)
3160         Вызывает FindConstructorUninitialized(this,TestData00,TestDataFF)
3162       Если (CppStructOps->HasDestructor())
3164         Вызывает CppStructOps->Destruct(TestData00)
3165         Вызывает CppStructOps->Destruct(TestDataFF)
3167       Вызывает FMemory::Free(TestData00)
3168       Вызывает FMemory::Free(TestDataFF)
3173 Вызывает check(!(StructFlags & STRUCT_ComputedFlags))
3174 Если (CppStructOps->HasSerializer() || CppStructOps->HasStructuredSerializer())
3176   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has a custom serializer.",*GetName())
3177   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_SerializeNative )
3179 Если (CppStructOps->HasPostSerialize())
3181   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls wants post serialize.",*GetName())
3182   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_PostSerializeNative )
3184 Если (CppStructOps->HasPostScriptConstruct())
3186   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls wants post script construct.",*GetName())
3187   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_PostScriptConstruct)
3189 Если (CppStructOps->HasNetSerializer())
3191   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has a custom net serializer.",*GetName())
3192   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_NetSerializeNative)
3194   Если (CppStructOps->HasNetSharedSerialization())
3196     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls can share net serialization.",*GetName())
3197     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_NetSharedSerialization)
3200 Если (CppStructOps->HasNetDeltaSerializer())
3202   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has a custom net delta serializer.",*GetName())
3203   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_NetDeltaSerializeNative)
3206 Если (CppStructOps->IsPlainOldData())
3208   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls is plain old data.",*GetName())
3209   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_IsPlainOldData | STRUCT_NoDestructor)
3211 Иначе
3213   Если (CppStructOps->HasCopy())
3215     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has a native copy.",*GetName())
3216     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_CopyNative)
3218   Если (CppStructOps->HasMoveAssign())
3220     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has a native move assign.",*GetName())
3221     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_MoveAssignNative)
3226     Вызывает checkf(CppStructOps->HasCopy(), TEXT("Native struct %s has WithMoveAssign but not WithCopy. " "Move-only types are not yet supported; WithCopy must also be set."), *GetName())
3229   Если (!CppStructOps->HasDestructor())
3231     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has no destructor.",*GetName())
3232     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_NoDestructor)
3235 Если (CppStructOps->HasZeroConstructor())
3237   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has zero construction.",*GetName())
3238   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_ZeroConstructor)
3240 Если (CppStructOps->IsPlainOldData() && !CppStructOps->HasZeroConstructor())
3243   Объявляет — int32 Size = CppStructOps->GetSize();
3244   Объявляет — uint8* TestData00 = (uint8*)FMemory::Malloc(Size);
3245   Вызывает FMemory::Memzero(TestData00,Size)
3246   Вызывает CppStructOps->Construct(TestData00)
3247   Вызывает CppStructOps->Construct(TestData00)
3248   Объявляет — bool IsZeroConstruct = true;
3249   Цикл — for (int32 Index = 0; Index < Size && IsZeroConstruct; Index++)
3251     Если (TestData00[Index])
3253       Записывает в IsZeroConstruct значение false
3256   Вызывает FMemory::Free(TestData00)
3257   Если (IsZeroConstruct)
3259     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has DISCOVERED zero construction. Size = %d",*GetName(), Size)
3260     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_ZeroConstructor)
3263 Если (CppStructOps->HasIdentical())
3265   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native identical.",*GetName())
3266   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_IdenticalNative)
3268 Если (CppStructOps->HasAddStructReferencedObjects())
3270   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native AddStructReferencedObjects.",*GetName())
3271   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_AddStructReferencedObjects)
3273 Если (CppStructOps->HasExportTextItem())
3275   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native ExportTextItem.",*GetName())
3276   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_ExportTextItemNative)
3278 Если (CppStructOps->HasImportTextItem())
3280   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native ImportTextItem.",*GetName())
3281   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_ImportTextItemNative)
3283 Если (CppStructOps->HasSerializeFromMismatchedTag() || CppStructOps->HasStructuredSerializeFromMismatchedTag())
3285   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native SerializeFromMismatchedTag.",*GetName())
3286   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_SerializeFromMismatchedTag)
3288 Ветка препроцессора — #if WITH_EDITOR
3289   Если (CppStructOps->HasCanEditChange())
3291     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native CanEditChange.", *GetName())
3292     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_CanEditChange)
3294   Если (CppStructOps->HasPostLoad())
3296     Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native PostLoad.", *GetName())
3297     Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_PostLoad)
3301 Если (CppStructOps->HasVisitor())
3303   Вызывает UE_LOGF(LogClass, Verbose, "Native struct %ls has native property Visit.", *GetName())
3304   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_Visitor)
3307 Вызывает check(!bPrepareCppStructOpsCompleted)
3308 Записывает в bPrepareCppStructOpsCompleted значение true
```

<a id="sym-1242246"></a>

## IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3311 · prototype

```
IMPLEMENT_FSTRUCTUREDARCHIVE_SERIALIZER(UScriptStruct)
```

[Одноимённые определения макроса](macros.md#macro-642)

<a id="sym-1242247"></a>

## UScriptStruct::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3313 · function

```
void UScriptStruct::Serialize(FArchive & Ar)
```

AST · строки 3313–3336

```
3315 Вызывает Super::Serialize(Ar)
3318 Объявляет — const uint32 ComputedStructFlags = uint32(StructFlags) & STRUCT_ComputedFlags;
3319 Объявляет — const uint32 NonComputedStructFlags = uint32(StructFlags) & ~STRUCT_ComputedFlags;
3320 Объявляет — uint32 SavedStructFlags = NonComputedStructFlags;
3321 Операция — Ar << SavedStructFlags
3323 Если (Ar.IsLoading())
3325   Записывает в StructFlags значение EStructFlags(SavedStructFlags)
3327   Вызывает ClearCppStructOps()
3328   Вызывает PrepareCppStructOps()
3331   Если (!CppStructOps)
3333     Записывает в StructFlags значение EStructFlags((uint32(StructFlags) & ~STRUCT_ComputedFlags) | ComputedStructFlags)
```

<a id="sym-1242248"></a>

## UScriptStruct::UseBinarySerialization

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3338 · function

```
bool UScriptStruct::UseBinarySerialization(const FArchive & Ar) const
```

AST · строки 3338–3343

```
3340 Возвращает !(Ar.IsLoading() || Ar.IsSaving()) || Ar.WantBinaryPropertySerialization() || (0 != (StructFlags & STRUCT_Immutable))
```

<a id="sym-1242249"></a>

## UScriptStruct::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3345 · function

```
void UScriptStruct::SerializeItem(FArchive & Ar,TNotNull<void * > Value,void const * Defaults)
```

AST · строки 3345–3348

```
3347 Вызывает SerializeItem(FStructuredArchiveFromArchive(Ar).GetSlot(), Value, Defaults)
```

<a id="sym-1242250"></a>

## UScriptStruct::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3350 · function

```
void UScriptStruct::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults)
```

AST с фрагментами · строки 3350–3430

```
3352 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
3354 Объявляет — const bool bUseBinarySerialization = UseBinarySerialization(UnderlyingArchive);
3355 Объявляет — const bool bUseNativeSerialization = UseNativeSerialization();
3358 Если (bUseBinarySerialization || bUseNativeSerialization)
3360   Вызывает UnderlyingArchive.Preload(this)
3363 Объявляет — bool bItemSerialized = false;
3364 Если (bUseNativeSerialization)
3367   Вызывает FGuardValue_Bitfield(Slot.GetUnderlyingArchive().ArUseCustomPropertyList, false)
3369   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3370   Вызывает check(TheCppStructOps)
3372   Если (TheCppStructOps->HasStructuredSerializer())
3374     Записывает в bItemSerialized значение TheCppStructOps->Serialize(Slot, Value, this, Defaults)
3376   Иначе
3378     Ветка препроцессора — #if WITH_TEXT_ARCHIVE_SUPPORT
3379       Если (Slot.GetUnderlyingArchive().IsTextFormat())
3381         Объявляет — FArchiveUObjectFromStructuredArchive Adapter(Slot);
3382         Объявляет — FArchive& Ar = Adapter.GetArchive();
3383         Записывает в bItemSerialized значение TheCppStructOps->Serialize(Ar, Value, this, Defaults)
3384         Если (bItemSerialized && !Slot.IsFilled())
3387           Вызывает Slot.EnterRecord()
3389         Вызывает Adapter.Close()
3391       Фрагмент с неоднозначным синтаксисом — else
3394     Записывает в bItemSerialized значение TheCppStructOps->Serialize(Slot.GetUnderlyingArchive(), Value, this, Defaults)
3395     Если (bItemSerialized && !Slot.IsFilled())
3398       Вызывает Slot.EnterRecord()
3404 Если (!bItemSerialized)
3406   Если (bUseBinarySerialization)
3409     Если (!UnderlyingArchive.IsPersistent() && UnderlyingArchive.GetPortFlags() != 0 && !ShouldSerializeAtomically(UnderlyingArchive) && !UnderlyingArchive.ArUseCustomPropertyList)
3411       Вызывает SerializeBinEx(Slot, Value, Defaults, this)
3413     Иначе
3415       Вызывает SerializeBin(Slot, Value)
3418   Иначе
3420     Вызывает SerializeTaggedProperties(Slot, (uint8*)NotNullGet(Value), this, (uint8*)Defaults)
3424 Если (StructFlags & STRUCT_PostSerializeNative)
3426   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3427   Вызывает check(TheCppStructOps)
3428   Вызывает TheCppStructOps->PostSerialize(UnderlyingArchive, Value)
```

<a id="sym-1242251"></a>

## UScriptStruct::ImportText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3432 · function

```
const TCHAR * UScriptStruct::ImportText(const TCHAR * InBuffer,TNotNull<void * > Value,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText,const FString & StructName,bool bAllowNativeOverride) const
```

AST · строки 3432–3435

```
3434 Возвращает ImportText(InBuffer, Value, OwnerObject, PortFlags, ErrorText, [&StructName](){return StructName;}, bAllowNativeOverride)
```

<a id="sym-1242252"></a>

## UScriptStruct::ImportText::__anonc217fc880302

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3434 · function

```
UScriptStruct::ImportText::__anonc217fc880302()
```

Лямбда AST · строки 3434–3434

```
3434 Захват лямбды — [&StructName]
3434 Возвращает StructName
```

<a id="sym-1242253"></a>

## UScriptStruct::ImportText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3437 · function

```
const TCHAR * UScriptStruct::ImportText(const TCHAR * InBuffer,TNotNull<void * > Value,UObject * OwnerObject,int32 PortFlags,FOutputDevice * ErrorText,const TFunctionRef<FString ()> & StructNameGetter,bool bAllowNativeOverride) const
```

AST · строки 3437–3532

```
3439 Объявляет — FOutputDeviceNull NullErrorText;
3440 Если (!ErrorText)
3442   Записывает в ErrorText значение &NullErrorText
3445 Если (bAllowNativeOverride && StructFlags & STRUCT_ImportTextItemNative)
3447   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3448   Вызывает check(TheCppStructOps)
3449   Если (TheCppStructOps->ImportTextItem(InBuffer, Value, PortFlags, OwnerObject, ErrorText))
3451     Возвращает InBuffer
3455 Объявляет — TArray<FDefinedProperty> DefinedProperties;
3457 Объявляет — int32 ErrorCount = 0;
3458 Объявляет — const TCHAR* Buffer = InBuffer;
3459 Если (*Buffer++ == TCHAR('('))
3462   Цикл с условием — while (*Buffer != TCHAR(')'))
3465     Записывает в Buffer значение FProperty::ImportSingleProperty(Buffer, Value, this, OwnerObject, PortFlags | PPF_Delimited, ErrorText, DefinedProperties)
3468     Вызывает SkipWhitespace(Buffer)
3469     Объявляет — int32 SubCount = 0;
3470     Цикл с условием — while (*Buffer && *Buffer != TCHAR('\r') && *Buffer != TCHAR('\n') && (SubCount > 0 || *Buffer != TCHAR(')')) && (SubCount > 0 || *Buffer != TCHAR(',')))
3473       Вызывает SkipWhitespace(Buffer)
3474       Если (*Buffer == TCHAR('\"'))
3476         Тело цикла — do
3478           Операция — Buffer++
3476         Условие продолжения — (*Buffer && *Buffer != TCHAR('\"') && *Buffer != TCHAR('\n') && *Buffer != TCHAR('\r'))
3481         Если (*Buffer != TCHAR('\"'))
3483           Вызывает ErrorText->Logf(TEXT("%sImportText (%s): Bad quoted string at: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), *StructNameGetter(), Buffer)
3484           Возвращает nullptr
3487       Иначе
3487         Если (*Buffer == TCHAR('('))
3489           Операция — SubCount++
3491         Иначе
3491           Если (*Buffer == TCHAR(')'))
3493             Операция — SubCount--
3494             Если (SubCount < 0)
3496               Вызывает ErrorText->Logf(TEXT("%sImportText (%s): Too many closing parenthesis in: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), *StructNameGetter(), InBuffer)
3497               Возвращает nullptr
3500       Операция — Buffer++
3502     Если (SubCount > 0)
3504       Вызывает ErrorText->Logf(TEXT("%sImportText(%s): Not enough closing parenthesis in: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), *StructNameGetter(), InBuffer)
3505       Возвращает nullptr
3509     Если (*Buffer == TCHAR(','))
3512       Операция — Buffer++
3514     Иначе
3514       Если (*Buffer != TCHAR(')'))
3516         Вызывает ErrorText->Logf(TEXT("%sImportText (%s): Missing closing parenthesis: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), *StructNameGetter(), InBuffer)
3517         Возвращает nullptr
3520     Вызывает SkipWhitespace(Buffer)
3524   Операция — Buffer++
3526 Иначе
3528   Вызывает ErrorText->Logf(TEXT("%sImportText (%s): Missing opening parenthesis: %s"), ErrorCount++ > 0 ? LINE_TERMINATOR : TEXT(""), *StructNameGetter(), InBuffer)
3529   Возвращает nullptr
3531 Возвращает Buffer
```

<a id="sym-1242254"></a>

## UScriptStruct::ExportText

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3534 · function

```
void UScriptStruct::ExportText(FString & ValueStr,TNotNull<const void * > Value,const void * Defaults,UObject * OwnerObject,int32 PortFlags,UObject * ExportRootScope,bool bAllowNativeOverride) const
```

AST · строки 3534–3624

```
3536 Если (bAllowNativeOverride && StructFlags & STRUCT_ExportTextItemNative)
3538   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3539   Вызывает check(TheCppStructOps)
3540   Если (TheCppStructOps->ExportTextItem(ValueStr, Value, Defaults, OwnerObject, PortFlags, ExportRootScope))
3542     Завершает вызов без значения
3546 Объявляет — int32 Count = 0;
3549 Если ((StructFlags & STRUCT_Atomic) != 0)
3552   Записывает в Defaults значение Value
3555 Объявляет — const bool bT3DOverrideEnabled = FOverridableSerializationLogic::HasCapabilities(FOverridableSerializationLogic::ECapabilities::T3DSerialization);
3557 Объявляет — FString InnerValue;
3558 Вызывает InnerValue.Reserve(512)
3559 Цикл — for (TFieldIterator<FProperty> It(this); It; ++It)
3561   Если (It->ShouldPort(PortFlags))
3563     Цикл — for (int32 Index = 0; Index < It->ArrayDim; Index++)
3565       Объявляет — const bool bStaticArray = It->ArrayDim > 1;
3566       Объявляет — FOverridableTextPortPropertyPathScope ScopePath(*It, bStaticArray ? Index : INDEX_NONE, bStaticArray ? EPropertyVisitorInfoType::StaticArrayIndex : EPropertyVisitorInfoType::None);
3568       Если (It->ExportText_InContainer(Index, InnerValue, Value, Defaults, OwnerObject, PPF_Delimited | PortFlags, ExportRootScope))
3570         Операция — Count++
3571         Если (Count == 1)
3573           Обновляет ValueStr операцией += с TCHAR('(')
3575         Иначе
3575           Если ((PortFlags & PPF_BlueprintDebugView) == 0)
3577             Обновляет ValueStr операцией += с TCHAR(',')
3579           Иначе
3581             Обновляет ValueStr операцией += с TEXT(",\n")
3585         Обновляет ValueStr операцией += с (PortFlags & (PPF_ExternalEditor | PPF_BlueprintDebugView)) != 0 ? It->GetAuthoredName() : It->GetName()
3587         Если (bStaticArray)
3589           Обновляет ValueStr операцией += с FString::Printf(TEXT("[%i]"), Index)
3592         Если (bT3DOverrideEnabled)
3594           Если (const FOverriddenPropertySet* OverriddenProperties = FOverridableSerializationLogic::GetOverriddenProperties())
3596             Объявляет — const FPropertyVisitorPath* Path = FOverridableSerializationLogic::GetOverriddenPortTextPropertyPath();
3597             Вызывает checkf(Path, TEXT("Expecting a path"))
3598             Объявляет — FArchiveSerializedPropertyChain Chain = Path->ToSerializedPropertyChain();
3600             Объявляет — const EOverriddenPropertyOperation Operation = OverriddenProperties->GetOverriddenPropertyOperation(&Chain, /*Property*/nullptr);
3601             Если (Operation != EOverriddenPropertyOperation::None)
3603               Обновляет ValueStr операцией += с FString::Printf(TEXT("<%s>"), *GetOverriddenOperationString(Operation))
3608         Обновляет ValueStr операцией += с TCHAR('=')
3608         Операция — ;
3609         Обновляет ValueStr операцией += с InnerValue
3611       Вызывает InnerValue.Reset()
3616 Если (Count > 0)
3618   Обновляет ValueStr операцией += с TEXT(")")
3620 Иначе
3622   Обновляет ValueStr операцией += с TEXT("()")
```

<a id="sym-1242255"></a>

## UScriptStruct::Link

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3626 · function

```
void UScriptStruct::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 3626–3661

```
3628 Вызывает Super::Link(Ar, bRelinkExistingProperties)
3629 Вызывает SetStructTrashed(false)
3630 Если (!HasDefaults())
3632   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_ZeroConstructor | STRUCT_NoDestructor | STRUCT_IsPlainOldData)
3633   Цикл — for( FProperty* Property = PropertyLink; Property; Property = Property->PropertyLinkNext )
3635     Если (!Property->HasAnyPropertyFlags(CPF_ZeroConstructor))
3637       Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_ZeroConstructor)
3639     Если (!Property->HasAnyPropertyFlags(CPF_NoDestructor))
3641       Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_NoDestructor)
3643     Если (!Property->HasAnyPropertyFlags(CPF_IsPlainOldData))
3645       Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_IsPlainOldData)
3648   Если (StructFlags & STRUCT_IsPlainOldData)
3650     Вызывает UE_LOGF(LogClass, Verbose, "Non-Native struct %ls is plain old data.",*GetName())
3652   Если (StructFlags & STRUCT_NoDestructor)
3654     Вызывает UE_LOGF(LogClass, Verbose, "Non-Native struct %ls has no destructor.",*GetName())
3656   Если (StructFlags & STRUCT_ZeroConstructor)
3658     Вызывает UE_LOGF(LogClass, Verbose, "Non-Native struct %ls has zero construction.",*GetName())
```

<a id="sym-1242256"></a>

## UScriptStruct::CompareScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3663 · function

```
bool UScriptStruct::CompareScriptStruct(const void * A,const void * B,uint32 PortFlags) const
```

AST · строки 3663–3694

```
3665 Вызывает check(A)
3667 Если (nullptr == B)
3669   Возвращает false
3672 Если (StructFlags & STRUCT_IdenticalNative)
3674   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3675   Вызывает check(TheCppStructOps)
3676   Объявляет — bool bResult = false;
3677   Если (TheCppStructOps->Identical(A, B, PortFlags, bResult))
3679     Возвращает bResult
3683 Цикл — for( TFieldIterator<FProperty> It(this); It; ++It )
3685   Цикл — for( int32 i=0; i<It->ArrayDim; i++ )
3687     Если ( !It->Identical_InContainer(A,B,i,PortFlags) )
3689       Возвращает false
3693 Возвращает true
```

<a id="sym-1242257"></a>

## UScriptStruct::CopyScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3697 · function

```
void UScriptStruct::CopyScriptStruct(void * InDest,void const * InSrc,int32 ArrayDim) const
```

AST · строки 3697–3731

```
3699 Объявляет — uint8 *Dest = (uint8*)InDest;
3700 Вызывает check(Dest)
3701 Объявляет — uint8 const* Src = (uint8 const*)InSrc;
3702 Вызывает check(Src)
3704 Объявляет — int32 Stride = GetStructureSize();
3706 Если (StructFlags & STRUCT_CopyNative)
3708   Вызывает check(!(StructFlags & STRUCT_IsPlainOldData))
3709   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3710   Вызывает check(TheCppStructOps)
3711   Вызывает check(Stride == TheCppStructOps->GetSize() && PropertiesSize <= Stride)
3712   Если (TheCppStructOps->Copy(Dest, Src, ArrayDim))
3714     Завершает вызов без значения
3717 Если (StructFlags & STRUCT_IsPlainOldData)
3719   Вызывает FMemory::Memcpy(Dest, Src, ArrayDim * Stride)
3721 Иначе
3723   Цикл — for( TFieldIterator<FProperty> It(this); It; ++It )
3725     Цикл — for (int32 Index = 0; Index < ArrayDim; Index++)
3727       Вызывает It->CopyCompleteValue_InContainer((uint8*)Dest + Index * Stride,(uint8*)Src + Index * Stride)
```

<a id="sym-1242258"></a>

## UScriptStruct::MoveAssignScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3733 · function

```
void UScriptStruct::MoveAssignScriptStruct(void * InDest,void * InSrc,int32 ArrayDim) const
```

AST · строки 3733–3757

```
3735 Объявляет — uint8* Dest = (uint8*)InDest;
3736 Вызывает check(Dest)
3737 Объявляет — uint8* Src = (uint8*)InSrc;
3738 Вызывает check(Src)
3740 Объявляет — int32 Stride = GetStructureSize();
3742 Если (StructFlags & STRUCT_MoveAssignNative)
3744   Вызывает check(!(StructFlags & STRUCT_IsPlainOldData))
3745   Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3746   Вызывает check(TheCppStructOps)
3747   Вызывает check(Stride == TheCppStructOps->GetSize() && PropertiesSize == Stride)
3748   Если (TheCppStructOps->MoveAssign(Dest, Src, ArrayDim))
3750     Завершает вызов без значения
3756 Вызывает CopyScriptStruct(Dest, Src, ArrayDim)
```

<a id="sym-1242259"></a>

## UScriptStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3759 · function

```
uint32 UScriptStruct::GetStructTypeHash(const void * Src) const
```

AST · строки 3759–3773

```
3771 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3772 Возвращает TheCppStructOps->GetStructTypeHash(Src)
```

<a id="sym-1242260"></a>

## UScriptStruct::InitializeStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3775 · function

```
void UScriptStruct::InitializeStruct(void * InDest,int32 ArrayDim) const
```

AST · строки 3775–3825

```
3777 Объявляет — uint8 *Dest = (uint8*)InDest;
3778 Вызывает check(Dest)
3780 Объявляет — int32 Stride = GetStructureSize();
3783 Вызывает FMemory::Memzero(Dest, ArrayDim * Stride)
3785 Объявляет — int32 InitializedSize = 0;
3786 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3787 Если (TheCppStructOps != NULL)
3789   Если (!TheCppStructOps->HasZeroConstructor())
3791     Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++)
3793       Объявляет — void* PropertyDest = Dest + ArrayIndex * Stride;
3794       Вызывает checkf(IsAligned(PropertyDest, TheCppStructOps->GetAlignment()), TEXT("Destination address for property does not match requirement of %d byte alignment for %s"), TheCppStructOps->GetAlignment(), *GetPathNameSafe(this))
3798       Вызывает TheCppStructOps->Construct(PropertyDest)
3802   Записывает в InitializedSize значение TheCppStructOps->GetSize()
3804   Вызывает check(Stride == InitializedSize && PropertiesSize <= InitializedSize)
3807 Если (PropertiesSize > InitializedSize)
3809   Объявляет — bool bHitBase = false;
3810   Цикл — for (FProperty* Property = PropertyLink; Property && !bHitBase; Property = Property->PropertyLinkNext)
3812     Если (!Property->IsInContainer(InitializedSize))
3814       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++)
3816         Вызывает Property->InitializeValue_InContainer(Dest + ArrayIndex * Stride)
3819     Иначе
3821       Записывает в bHitBase значение true
```

<a id="sym-1242261"></a>

## UScriptStruct::InitializeDefaultValue

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3827 · function

```
void UScriptStruct::InitializeDefaultValue(uint8 * InStructData) const
```

Передаёт управление InitializeStruct с аргументами InStructData. Сам вызов записан как отдельная инструкция.

AST · строки 3827–3830

```
3829 Вызывает InitializeStruct(InStructData)
```

<a id="sym-1242262"></a>

## UScriptStruct::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3832 · function

```
bool UScriptStruct::FindInnerPropertyInstance(FName PropertyName,const void * Data,const FProperty * & OutProp,const void * & OutData) const
```

AST · строки 3832–3843

```
3834 Если (const UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps())
3836   Если (TheCppStructOps->HasFindInnerPropertyInstance())
3838     Возвращает TheCppStructOps->FindInnerPropertyInstance(PropertyName, Data, OutProp, OutData)
3842 Возвращает false
```

<a id="sym-1242263"></a>

## UScriptStruct::Visit

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3845 · function

```
EPropertyVisitorControlFlow UScriptStruct::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 3845–3862

```
3847 Объявляет — const EPropertyVisitorControlFlow RetVal = UStruct::Visit(Context, InFunc);
3848 Если (RetVal == EPropertyVisitorControlFlow::Stop)
3850   Возвращает EPropertyVisitorControlFlow::Stop
3852 Если (RetVal == EPropertyVisitorControlFlow::StepOut)
3854   Возвращает EPropertyVisitorControlFlow::StepOver
3856 Если (StructFlags & STRUCT_Visitor)
3858   Вызывает checkf(CppStructOps && CppStructOps->HasVisitor(), TEXT("Expecting to have a visitor implementation when STRUCT_Visitor is set"))
3859   Возвращает CppStructOps->Visit(Context, InFunc)
3861 Возвращает RetVal
```

<a id="sym-1242264"></a>

## UScriptStruct::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3864 · function

```
void * UScriptStruct::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 3864–3878

```
3866 Если (void* InnerData = Super::ResolveVisitedPathInfo(Data, Info))
3868   Возвращает InnerData
3871 Если (StructFlags & STRUCT_Visitor)
3873   Вызывает checkf(CppStructOps && CppStructOps->HasVisitor(), TEXT("Expecting to have a visitor implementation when STRUCT_Visitor is set"))
3874   Возвращает CppStructOps->ResolveVisitedPathInfo(Data, Info)
3877 Возвращает nullptr
```

<a id="sym-1242265"></a>

## UScriptStruct::ClearScriptStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3880 · function

```
void UScriptStruct::ClearScriptStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 3880–3931

```
3882 Объявляет — uint8 *Data = (uint8*)Dest;
3883 Объявляет — int32 Stride = GetStructureSize();
3885 Объявляет — int32 ClearedSize = 0;
3886 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3887 Если (TheCppStructOps)
3889   Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++ )
3891     Объявляет — uint8* PropertyData = Data + ArrayIndex * Stride;
3892     Если (TheCppStructOps->HasDestructor())
3894       Вызывает TheCppStructOps->Destruct(PropertyData)
3896     Если (TheCppStructOps->HasZeroConstructor())
3898       Вызывает FMemory::Memzero(PropertyData, Stride)
3900     Иначе
3902       Вызывает TheCppStructOps->Construct(PropertyData)
3905   Записывает в ClearedSize значение TheCppStructOps->GetSize()
3907   Вызывает check(Stride == ClearedSize && PropertiesSize <= ClearedSize)
3909 Если ( PropertiesSize > ClearedSize )
3911   Объявляет — bool bHitBase = false;
3912   Цикл — for ( FProperty* Property = PropertyLink; Property && !bHitBase; Property = Property->PropertyLinkNext )
3914     Если (!Property->IsInContainer(ClearedSize))
3916       Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++ )
3918         Цикл — for ( int32 PropArrayIndex = 0; PropArrayIndex < Property->ArrayDim; PropArrayIndex++ )
3920           Вызывает Property->ClearValue_InContainer(Data + ArrayIndex * Stride, PropArrayIndex)
3924     Иначе
3926       Записывает в bHitBase значение true
```

<a id="sym-1242266"></a>

## UScriptStruct::DestroyStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3933 · function

```
void UScriptStruct::DestroyStruct(void * Dest,int32 ArrayDim) const
```

AST · строки 3933–3981

```
3935 Если (StructFlags & (STRUCT_IsPlainOldData | STRUCT_NoDestructor))
3937   Завершает вызов без значения
3939 Объявляет — uint8 *Data = (uint8*)Dest;
3940 Объявляет — int32 Stride = GetStructureSize();
3941 Объявляет — int32 ClearedSize = 0;
3943 Объявляет — UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps();
3944 Если (TheCppStructOps)
3946   Если (TheCppStructOps->HasDestructor())
3948     Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++ )
3950       Объявляет — uint8* PropertyData = (uint8*)Dest + ArrayIndex * Stride;
3951       Вызывает TheCppStructOps->Destruct(PropertyData)
3954   Записывает в ClearedSize значение TheCppStructOps->GetSize()
3956   Вызывает checkf(Stride == ClearedSize && PropertiesSize <= ClearedSize, TEXT("C++ and the property system struct size mismatch for %s (C++ Size: %d, Aligned Property Size: %d, Unaligned Property Size: %d)"), *GetPathName(), ClearedSize, Stride, PropertiesSize)
3960 Если (PropertiesSize > ClearedSize)
3962   Объявляет — bool bHitBase = false;
3963   Цикл — for (FProperty* P = DestructorLink; P && !bHitBase; P = P->DestructorLinkNext)
3965     Если (!P->IsInContainer(ClearedSize))
3967       Если (!P->HasAnyPropertyFlags(CPF_NoDestructor))
3969         Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++ )
3971           Вызывает P->DestroyValue_InContainer(Data + ArrayIndex * Stride)
3975     Иначе
3977       Записывает в bHitBase значение true
```

<a id="sym-1242267"></a>

## UScriptStruct::IsStructTrashed

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3983 · function

```
bool UScriptStruct::IsStructTrashed() const
```

AST · строки 3983–3986

```
3985 Возвращает !!(StructFlags & STRUCT_Trashed)
```

<a id="sym-1242268"></a>

## UScriptStruct::SetStructTrashed

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 3988 · function

```
void UScriptStruct::SetStructTrashed(bool bIsTrash)
```

AST · строки 3988–3998

```
3990 Если (bIsTrash)
3992   Записывает в StructFlags значение EStructFlags(StructFlags | STRUCT_Trashed)
3994 Иначе
3996   Записывает в StructFlags значение EStructFlags(StructFlags & ~STRUCT_Trashed)
```

<a id="sym-1242269"></a>

## UScriptStruct::RecursivelyPreload

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4000 · function

```
void UScriptStruct::RecursivelyPreload()
```

AST · строки 4000–4000

```
4000 Пустое тело функции.
```

<a id="sym-1242270"></a>

## UScriptStruct::GetCustomGuid

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4002 · function

```
FGuid UScriptStruct::GetCustomGuid() const
```

Возвращает результат FGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4002–4005

```
4004 Возвращает FGuid()
```

<a id="sym-1242271"></a>

## UScriptStruct::GetStructCPPName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4007 · function

```
FString UScriptStruct::GetStructCPPName(uint32 CPPExportFlags) const
```

AST · строки 4007–4010

```
4009 Возвращает FString::Printf(TEXT("F%s"), *GetName())
```

<a id="sym-1242272"></a>

## FScriptStructTestWrapper::FScriptStructTestWrapper

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4024 · function

```
FScriptStructTestWrapper::FScriptStructTestWrapper(UScriptStruct * InStruct,uint8 InInitValue=0xFD,EScriptStructTestCtorSyntax InConstrutorSyntax=EScriptStructTestCtorSyntax::NoInit)
```

AST · строки 4024–4031

```
4025 Инициализирует — : ScriptStruct(InStruct) , TempBuffer(nullptr) , InitValue(InInitValue) , ConstrutorSyntax(InConstrutorSyntax) , bTempBufferAttemptedCreate(false)
4030 Пустое тело функции.
```

<a id="sym-1242273"></a>

## FScriptStructTestWrapper::~FScriptStructTestWrapper

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4033 · function

```
FScriptStructTestWrapper::~FScriptStructTestWrapper()
```

AST · строки 4033–4041

```
4035 Если (TempBuffer != nullptr)
4038   Вызывает ScriptStruct->DestroyStruct(TempBuffer)
4039   Вызывает FMemory::Free(TempBuffer)
```

<a id="sym-1242274"></a>

## FScriptStructTestWrapper::CanRunTests

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4043 · function

```
bool FScriptStructTestWrapper::CanRunTests(UScriptStruct * Struct)
```

AST · строки 4043–4046

```
4045 Возвращает (Struct != nullptr) && Struct->IsNative() && (!Struct->GetCppStructOps() || !Struct->GetCppStructOps()->HasZeroConstructor())
```

<a id="sym-1242275"></a>

## FScriptStructTestWrapper::GetData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4048 · function

```
uint8 * FScriptStructTestWrapper::GetData()
```

AST · строки 4048–4055

```
4050 Если (!bTempBufferAttemptedCreate)
4052   Вызывает AttemptCreateTempBuffer()
4054 Возвращает TempBuffer
```

<a id="sym-1242276"></a>

## FScriptStructTestWrapper::AttemptCreateTempBuffer

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4058 · function

```
void FScriptStructTestWrapper::AttemptCreateTempBuffer()
```

AST · строки 4058–4128

```
4060 Если (ScriptStruct->IsNative())
4062   Объявляет — UScriptStruct::ICppStructOps* StructOps = ScriptStruct->GetCppStructOps();
4065   Если ((StructOps != nullptr) && StructOps->HasZeroConstructor())
4069   Иначе
4072     Объявляет — int32 RequiredAllocSize = ScriptStruct->GetStructureSize();
4073     Если (StructOps)
4075       Объявляет — const int32 CppAllocSize = Align(StructOps->GetSize(), ScriptStruct->GetMinAlignment());
4076       Если (!ensure(RequiredAllocSize >= CppAllocSize))
4078         Вызывает UE_LOGF(LogClass, Warning, "Struct %ls%ls has Cpp alloc size = %d > ScriptStruct->GetStructureSize() = %d, this could result in allocations that are too small to fit the structure.", ScriptStruct->GetPrefixCPP(), *ScriptStruct->GetName(), CppAllocSize, RequiredAllocSize)
4081         Записывает в RequiredAllocSize значение StructOps->GetSize()
4084     Записывает в TempBuffer значение (uint8*)FMemory::Malloc(RequiredAllocSize, ScriptStruct->GetMinAlignment())
4087     Вызывает FMemory::Memset(TempBuffer, InitValue, RequiredAllocSize)
4089     Объявляет — int32 InitializedSize = 0;
4090     Если (StructOps != nullptr)
4092       Если (ConstrutorSyntax == EScriptStructTestCtorSyntax::NoInit)
4094         Вызывает StructOps->ConstructForTests(TempBuffer)
4096       Иначе
4098         Вызывает StructOps->Construct(TempBuffer)
4100       Записывает в InitializedSize значение StructOps->GetSize()
4103     Если (ScriptStruct->PropertiesSize > InitializedSize)
4105       Объявляет — bool bHitBase = false;
4106       Цикл — for (FProperty* Property = ScriptStruct->PropertyLink; Property && !bHitBase; Property = Property->PropertyLinkNext)
4108         Если (!Property->IsInContainer(InitializedSize))
4110           Вызывает Property->InitializeValue_InContainer(TempBuffer)
4112         Иначе
4114           Записывает в bHitBase значение true
4119     Если (ScriptStruct->StructFlags & STRUCT_PostScriptConstruct)
4121       Вызывает check(StructOps)
4122       Вызывает StructOps->PostScriptConstruct(TempBuffer)
4127 Записывает в bTempBufferAttemptedCreate значение true
```

<a id="sym-1242277"></a>

## FindUninitializedScriptStructMembers

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4137 · function

```
void FindUninitializedScriptStructMembers(UScriptStruct * ScriptStruct,EScriptStructTestCtorSyntax ConstructorSyntax,TSet<const FProperty * > & OutUninitializedProperties)
```

AST · строки 4137–4215

```
4139 Объявляет — FScriptStructTestWrapper WrapperFE(ScriptStruct, 0xFE, ConstructorSyntax);
4140 Объявляет — FScriptStructTestWrapper Wrapper00(ScriptStruct, 0x00, ConstructorSyntax);
4141 Объявляет — FScriptStructTestWrapper WrapperAA(ScriptStruct, 0xAA, ConstructorSyntax);
4142 Объявляет — FScriptStructTestWrapper Wrapper55(ScriptStruct, 0x55, ConstructorSyntax);
4144 Объявляет — const void* BadPointer = (void*)0xFEFEFEFEFEFEFEFEull;
4146 Перебор — for (const FProperty* Property : TFieldRange<FProperty>(ScriptStruct, EFieldIteratorFlags::ExcludeSuper))
4148   Ветка препроцессора — #if WITH_EDITORONLY_DATA
4149     Объявляет — static const FName NAME_IgnoreForMemberInitializationTest("IgnoreForMemberInitializationTest");
4150     Если (Property->HasMetaData(NAME_IgnoreForMemberInitializationTest))
4152       Переходит к следующей итерации — continue;
4156   Если (const FObjectProperty* ObjectPtrProperty = CastField<const FObjectProperty>(Property))
4159     Объявляет — const TObjectPtr<UObject>* PropValue = ObjectPtrProperty->GetPropertyValuePtr_InContainer(WrapperFE.GetData());
4160     Объявляет — const void* const* RawValue = reinterpret_cast<const void* const*>(PropValue);
4161     Если (*RawValue == BadPointer)
4163       Вызывает OutUninitializedProperties.Add(Property)
4166   Иначе
4166     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
4169       Объявляет — const UObject* PropValue = ObjectProperty->GetObjectPropertyValue_InContainer(WrapperFE.GetData());
4170       Если (PropValue == BadPointer)
4172         Вызывает OutUninitializedProperties.Add(Property)
4175     Иначе
4175       Если (const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property))
4178         Объявляет — const bool bValue0 = BoolProperty->GetPropertyValue_InContainer(Wrapper00.GetData());
4179         Объявляет — const bool bValue1 = BoolProperty->GetPropertyValue_InContainer(WrapperFE.GetData());
4181         Если (bValue0 != bValue1)
4183           Вызывает OutUninitializedProperties.Add(Property)
4186       Иначе
4186         Если (Property->IsA(FNameProperty::StaticClass()))
4191         Иначе
4193           Объявляет — bool bShouldInspect = true;
4194           Если (Property->IsA(FStructProperty::StaticClass()))
4198             Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
4199             Записывает в bShouldInspect значение (StructProperty->Struct->StructFlags & STRUCT_NoExport) != 0
4202           Если (bShouldInspect)
4208             Если (!Property->Identical_InContainer(WrapperAA.GetData(), Wrapper55.GetData()))
4210               Вызывает OutUninitializedProperties.Add(Property)
```

<a id="sym-1242278"></a>

## GetFieldLocation

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4217 · function

```
FString GetFieldLocation(const UField * Field)
```

AST · строки 4217–4231

```
4219 Вызывает check(Field)
4220 Объявляет — UPackage* ScriptPackage = Field->GetOutermost();
4221 Объявляет — FString StructLocation = FString::Printf(TEXT(" Module:%s"), *FPackageName::GetShortName(ScriptPackage->GetName()));
4222 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4223   Объявляет — static const FName NAME_ModuleRelativePath("ModuleRelativePath");
4224   Объявляет — const FString& ModuleRelativeIncludePath = Field->GetMetaData(NAME_ModuleRelativePath);
4225   Если (!ModuleRelativeIncludePath.IsEmpty())
4227     Обновляет StructLocation операцией += с FString::Printf(TEXT(" File:%s"), *ModuleRelativeIncludePath)
4230 Возвращает StructLocation
```

<a id="sym-1242279"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4233 · function

```
int32 FStructUtils::AttemptToFindUninitializedScriptStructMembers()
```

AST · строки 4233–4428

```
4235 Операция — struct FExecuteIfExceedsTimeLimit { FExecuteIfExceedsTimeLimit(double InTimeLimit, TFunction<void(double)> InFunc) : StartTime(FPlatformTime::Seconds()), TimeLimit(InTimeLimit), Func(InFunc) {} ~FExecuteIfExceedsTimeLimit() { double Time = FPlatformTime::Seconds() - StartTime; if (Time > TimeLimit) { Func(Time); } } double StartTime; double TimeLimit; TFunction<void(double)> Func; }
4253 Объявляет — FExecuteIfExceedsTimeLimit TotalTimeLimit(2.0, [](double Time) { UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 2s to complete. Time: %.2f", Time); });
4257 Объявляет — auto DetermineIfModuleIsEngine = [](const UScriptStruct* ScriptStruct) -> bool { UPackage* ScriptPackage = ScriptStruct->GetOutermost(); const FName ScriptModuleName = FPackageName::GetShortFName(ScriptPackage->GetName()); FModuleStatus ScriptModuleStatus; if (FModuleManager::Get().QueryModule(ScriptModuleName, /*out*/ ScriptModuleStatus)) { const bool bIsProjectModule = ScriptModuleStatus.FilePath.StartsWith(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())); return !bIsProjectModule; } else { // Default to project if we can't determine it (shouldn't ever happen tho) return false; } };
4275 Операция — struct FScriptStructSettings { ELogVerbosity::Type ProjectVerbosity = ELogVerbosity::Display; ELogVerbosity::Type EngineVerbosity = ELogVerbosity::Display; ELogVerbosity::Type PointerVerbosity = ELogVerbosity::Warning; FScriptStructSettings() { FExecuteIfExceedsTimeLimit SettingsTimeLimit(0.05, [](double Time) { UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 50ms to construct the FScriptStructSettings. Time: %.1f", Time * 1000); }); { FString ProjectSettingString; if (GConfig->GetString(TEXT("CoreUObject.UninitializedScriptStructMembersCheck"), TEXT("ProjectModuleReflectedUninitializedPropertyVerbosity"), ProjectSettingString, GEngineIni)) { ProjectVerbosity = ParseLogVerbosityFromString(ProjectSettingString); } } { FString EngineSettingString; if (GConfig->GetString(TEXT("CoreUObject.UninitializedScriptStructMembersCheck"), TEXT("EngineModuleReflectedUninitializedPropertyVerbosity"), EngineSettingString, GEngineIni)) { EngineVerbosity = ParseLogVerbosityFromString(EngineSettingString); } } //@TODO: Remove this eventually and change the default to Error (or maybe even Fatal) { FString PointerSettingString; if (GConfig->GetString(TEXT("CoreUObject.UninitializedScriptStructMembersCheck"), TEXT("ObjectReferenceReflectedUninitializedPropertyVerbosity"), PointerSettingString, GEngineIni)) { PointerVerbosity = ParseLogVerbosityFromString(PointerSettingString); } } } }
4313 Объявляет — static FScriptStructSettings Settings;
4315 Объявляет — int32 UninitializedScriptStructMemberCount = 0;
4316 Объявляет — int32 UninitializedObjectPropertyCount = 0;
4317 Объявляет — UScriptStruct* TestUninitializedScriptStructMembersTestStruct = StaticStruct<FTestUninitializedScriptStructMembersTest>();
4318 Вызывает check(TestUninitializedScriptStructMembersTestStruct != nullptr)
4321 Объявляет — const void* BadPointer = (void*)0xFEFEFEFEFEFEFEFEull;
4324 Объявляет — FScriptStructTestWrapper WrapperFE(TestUninitializedScriptStructMembersTestStruct, 0xFE);
4325 Объявляет — const FObjectProperty* UninitializedProperty = CastFieldChecked<const FObjectProperty>(TestUninitializedScriptStructMembersTestStruct->FindPropertyByName(TEXT("UninitializedObjectReference")));
4326 Объявляет — const FObjectProperty* InitializedProperty = CastFieldChecked<const FObjectProperty>(TestUninitializedScriptStructMembersTestStruct->FindPropertyByName(TEXT("InitializedObjectReference")));
4329 Объявляет — const TObjectPtr<UObject>* UninitializedPropValue = UninitializedProperty->GetPropertyValuePtr_InContainer(WrapperFE.GetData());
4330 Объявляет — const void* const* RawValue = reinterpret_cast<const void* const*>(UninitializedPropValue);
4331 Если (*RawValue != BadPointer)
4333   Вызывает UE_LOGF(LogClass, Error, "ObjectProperty %ls%ls::%ls seems to be initialized properly but it shouldn't be. Verify that AttemptToFindUninitializedScriptStructMembers() is working properly", TestUninitializedScriptStructMembersTestStruct->GetPrefixCPP(), *TestUninitializedScriptStructMembersTestStruct->GetName(), *UninitializedProperty->GetNameCPP())
4336 Объявляет — const TObjectPtr<UObject>* InitializedPropValue = InitializedProperty->GetPropertyValuePtr_InContainer(WrapperFE.GetData());
4337 Записывает в RawValue значение reinterpret_cast<const void* const*>(InitializedPropValue)
4338 Если (*RawValue != nullptr)
4340   Вызывает UE_LOGF(LogClass, Error, "ObjectProperty %ls%ls::%ls seems to be not initialized properly but it should be. Verify that AttemptToFindUninitializedScriptStructMembers() is working properly", TestUninitializedScriptStructMembersTestStruct->GetPrefixCPP(), *TestUninitializedScriptStructMembersTestStruct->GetName(), *InitializedProperty->GetNameCPP())
4345 Объявляет — double PreScriptStructTime = FPlatformTime::Seconds() - TotalTimeLimit.StartTime;
4346 Если (PreScriptStructTime > 0.05)
4348   Вызывает UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 50ms before starting to check ScriptStructs. Time(ms):%.1f", PreScriptStructTime * 1000)
4351 Объявляет — TSet<const FProperty*> UninitializedPropertiesNoInit;
4352 Объявляет — TSet<const FProperty*> UninitializedPropertiesZeroed;
4353 Цикл — for (TObjectIterator<UScriptStruct> ScriptIt; ScriptIt; ++ScriptIt)
4355   Объявляет — UScriptStruct* ScriptStruct = *ScriptIt;
4356   Объявляет — FExecuteIfExceedsTimeLimit StructTimeLimit(0.001, [ScriptStruct](double Time) { UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 1ms to process ScriptStruct %ls. Time(ms): %.1f", ScriptStruct ? *ScriptStruct->GetPathName() : TEXT("None"), Time * 1000); });
4360   Если (!FScriptStructTestWrapper::CanRunTests(ScriptStruct) || ScriptStruct == TestUninitializedScriptStructMembersTestStruct)
4362     Переходит к следующей итерации — continue;
4365   Вызывает UninitializedPropertiesNoInit.Reset()
4366   Вызывает UninitializedPropertiesZeroed.Reset()
4370   Вызывает FindUninitializedScriptStructMembers(ScriptStruct, EScriptStructTestCtorSyntax::CompilerZeroed, UninitializedPropertiesZeroed)
4372   Вызывает FindUninitializedScriptStructMembers(ScriptStruct, EScriptStructTestCtorSyntax::NoInit, UninitializedPropertiesNoInit)
4374   Если (UninitializedPropertiesNoInit.Num() == 0 && UninitializedPropertiesZeroed.Num() == 0)
4376     Переходит к следующей итерации — continue;
4379   Объявляет — ELogVerbosity::Type StructVerbosity = DetermineIfModuleIsEngine(ScriptStruct) ? Settings.EngineVerbosity : Settings.ProjectVerbosity;
4380   Объявляет — ELogVerbosity::Type PointerVerbosity = FMath::Min(StructVerbosity, Settings.PointerVerbosity);
4381   Объявляет — auto LogUninitializedProperty = [&UninitializedScriptStructMemberCount, &UninitializedObjectPropertyCount, ScriptStruct, StructVerbosity, PointerVerbosity] (const FProperty* Property, const TCHAR* MessageText) { ++UninitializedScriptStructMemberCount; ELogVerbosity::Type Verbosity = StructVerbosity; if (Property->IsA<FObjectPropertyBase>()) { ++UninitializedObjectPropertyCount; Verbosity = PointerVerbosity; } #if !NO_LOGGING // LogClass: Error: SetProperty FStructSerializerSetTestStruct::StructSet is not initialized properly even though its struct probably has a custom default constructor. Module:Serialization FMsg::Logf(__FILE__, __LINE__, LogClass.GetCategoryName(), Verbosity, TEXT("%s %s%s::%s %s.%s"), *Property->GetClass()->GetName(), ScriptStruct->GetPrefixCPP(), *ScriptStruct->GetName(), *Property->GetNameCPP(), MessageText, *GetFieldLocation(ScriptStruct)); #endif };
4404   Перебор — for (const FProperty* Property : UninitializedPropertiesZeroed)
4406     Вызывает LogUninitializedProperty( Property, TEXT("is not initialized properly even though its struct probably has a custom default constructor. " "Non deterministic fields should use UPROPERTY(Meta = (IgnoreForMemberInitializationTest)) to avoid errors from this test"))
4412   Перебор — for (const FProperty* Property : UninitializedPropertiesNoInit)
4414     Если (UninitializedPropertiesZeroed.Contains(Property))
4416       Переходит к следующей итерации — continue;
4418     Вызывает LogUninitializedProperty(Property, TEXT("is not initialized properly"))
4422 Если (UninitializedScriptStructMemberCount > 0)
4424   Вызывает UE_LOGF(LogClass, Display, "%i Uninitialized script struct members found including %d object properties", UninitializedScriptStructMemberCount, UninitializedObjectPropertyCount)
4427 Возвращает UninitializedScriptStructMemberCount
```

<a id="sym-1242280"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::FExecuteIfExceedsTimeLimit::FExecuteIfExceedsTimeLimit

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4237 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::FExecuteIfExceedsTimeLimit::FExecuteIfExceedsTimeLimit(double InTimeLimit,TFunction<void (double)> InFunc)
```

AST · строки 4237–4238

```
4238 Инициализирует — : StartTime(FPlatformTime::Seconds()), TimeLimit(InTimeLimit), Func(InFunc)
4238 Пустое тело функции.
```

<a id="sym-1242281"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::FExecuteIfExceedsTimeLimit::~FExecuteIfExceedsTimeLimit

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4240 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::FExecuteIfExceedsTimeLimit::~FExecuteIfExceedsTimeLimit()
```

AST · строки 4240–4247

```
4242 Объявляет — double Time = FPlatformTime::Seconds() - StartTime;
4243 Если (Time > TimeLimit)
4245   Вызывает Func(Time)
```

<a id="sym-1242282"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880402

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4253 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880402(double Time)
```

Лямбда AST · строки 4253–4255

```
4253 Захват лямбды — []
4254 Вызывает UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 2s to complete. Time: %.2f", Time)
```

<a id="sym-1242283"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880502

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4258 · function

```
bool FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880502(const UScriptStruct* ScriptStruct)
```

Лямбда AST · строки 4258–4273

```
4257 Захват лямбды — []
4259 Объявляет — UPackage* ScriptPackage = ScriptStruct->GetOutermost();
4260 Объявляет — const FName ScriptModuleName = FPackageName::GetShortFName(ScriptPackage->GetName());
4262 Объявляет — FModuleStatus ScriptModuleStatus;
4263 Если (FModuleManager::Get().QueryModule(ScriptModuleName, /*out*/ ScriptModuleStatus))
4265   Объявляет — const bool bIsProjectModule = ScriptModuleStatus.FilePath.StartsWith(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir()));
4266   Возвращает !bIsProjectModule
4268 Иначе
4271   Возвращает false
```

<a id="sym-1242284"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::FScriptStructSettings::FScriptStructSettings

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4281 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::FScriptStructSettings::FScriptStructSettings()
```

AST · строки 4281–4310

```
4283 Объявляет — FExecuteIfExceedsTimeLimit SettingsTimeLimit(0.05, [](double Time) { UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 50ms to construct the FScriptStructSettings. Time: %.1f", Time * 1000); });
4287 Объявляет — FString ProjectSettingString;
4288 Если (GConfig->GetString(TEXT("CoreUObject.UninitializedScriptStructMembersCheck"), TEXT("ProjectModuleReflectedUninitializedPropertyVerbosity"), ProjectSettingString, GEngineIni))
4290   Записывает в ProjectVerbosity значение ParseLogVerbosityFromString(ProjectSettingString)
4295 Объявляет — FString EngineSettingString;
4296 Если (GConfig->GetString(TEXT("CoreUObject.UninitializedScriptStructMembersCheck"), TEXT("EngineModuleReflectedUninitializedPropertyVerbosity"), EngineSettingString, GEngineIni))
4298   Записывает в EngineVerbosity значение ParseLogVerbosityFromString(EngineSettingString)
4304 Объявляет — FString PointerSettingString;
4305 Если (GConfig->GetString(TEXT("CoreUObject.UninitializedScriptStructMembersCheck"), TEXT("ObjectReferenceReflectedUninitializedPropertyVerbosity"), PointerSettingString, GEngineIni))
4307   Записывает в PointerVerbosity значение ParseLogVerbosityFromString(PointerSettingString)
```

<a id="sym-1242285"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::FScriptStructSettings::FScriptStructSettings::__anonc217fc880602

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4283 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::FScriptStructSettings::FScriptStructSettings::__anonc217fc880602(double Time)
```

Лямбда AST · строки 4283–4285

```
4283 Захват лямбды — []
4284 Вызывает UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 50ms to construct the FScriptStructSettings. Time: %.1f", Time * 1000)
```

<a id="sym-1242286"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880702

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4356 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880702(double Time)
```

Лямбда AST · строки 4356–4358

```
4356 Захват лямбды — [ScriptStruct]
4357 Вызывает UE_LOGF(LogClass, Display, "AttemptToFindUninitializedScriptStructMembers took more than 1ms to process ScriptStruct %ls. Time(ms): %.1f", ScriptStruct ? *ScriptStruct->GetPathName() : TEXT("None"), Time * 1000)
```

<a id="sym-1242287"></a>

## FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880802

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4384 · function

```
FStructUtils::AttemptToFindUninitializedScriptStructMembers::__anonc217fc880802(const FProperty* Property, const TCHAR* MessageText)
```

Лямбда AST · строки 4384–4402

```
4382 Захват лямбды — [&UninitializedScriptStructMemberCount, &UninitializedObjectPropertyCount, ScriptStruct, StructVerbosity, PointerVerbosity]
4385 Операция — ++UninitializedScriptStructMemberCount
4386 Объявляет — ELogVerbosity::Type Verbosity = StructVerbosity;
4387 Если (Property->IsA<FObjectPropertyBase>())
4389   Операция — ++UninitializedObjectPropertyCount
4390   Записывает в Verbosity значение PointerVerbosity
4392 Ветка препроцессора — #if !NO_LOGGING
4394   Вызывает FMsg::Logf(__FILE__, __LINE__, LogClass.GetCategoryName(), Verbosity, TEXT("%s %s%s::%s %s.%s"), *Property->GetClass()->GetName(), ScriptStruct->GetPrefixCPP(), *ScriptStruct->GetName(), *Property->GetNameCPP(), MessageText, *GetFieldLocation(ScriptStruct))
```

<a id="sym-1242288"></a>

## __anonc217fc880902

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4437 · function

```
__anonc217fc880902(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 4437–4439

```
4436 Захват лямбды — []
4438 Вызывает FStructUtils::AttemptToFindUninitializedScriptStructMembers()
```

<a id="sym-1242289"></a>

## FAutomationTestAttemptToFindUninitializedScriptStructMembers::RunTest

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4442 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FAutomationTestAttemptToFindUninitializedScriptStructMembers,FAutomationTestUObjectClassBase,"UObject.Class AttemptToFindUninitializedScriptStructMembers",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool FAutomationTestAttemptToFindUninitializedScriptStructMembers::RunTest(const FString & Parameters)
```

AST · строки 4442–4454

```
4445 Если (UObjectInitialized())
4447   Вызывает FStructUtils::AttemptToFindUninitializedScriptStructMembers()
4448   Возвращает !HasAnyErrors()
4450 Иначе
4452   Возвращает true
```

<a id="sym-1242290"></a>

## CheckIfMetaDataValueIsShortTypeName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4491 · function

```
bool CheckIfMetaDataValueIsShortTypeName(FName MetaDataKey,const FString & MetaDataValue,FString & OutParsedMetaDataValue)
```

AST · строки 4491–4521

```
4494 Объявляет — static const FName NAME_RequiredAssetDataTags("RequiredAssetDataTags");
4496 Если (MetaDataKey == NAME_RequiredAssetDataTags)
4498   Объявляет — TArray<FString> RequiredAssetDataTagsAndValues;
4499   Вызывает MetaDataValue.ParseIntoArray(RequiredAssetDataTagsAndValues, TEXT(","), true)
4501   Перебор — for (const FString& TagAndOptionalValueString : RequiredAssetDataTagsAndValues)
4503     Объявляет — TArray<FString> TagAndOptionalValue;
4504     Вызывает TagAndOptionalValueString.ParseIntoArray(TagAndOptionalValue, TEXT("="), true)
4505     Если (TagAndOptionalValue.Num() == 2 && TagAndOptionalValue[0] == TEXT("RowStructure"))
4507       Если (FPackageName::IsShortPackageName(TagAndOptionalValue[1]))
4509         Записывает в OutParsedMetaDataValue значение TagAndOptionalValue[1]
4510         Возвращает true
4515 Иначе
4515   Если (FPackageName::IsShortPackageName(MetaDataValue))
4517     Записывает в OutParsedMetaDataValue значение MetaDataValue
4518     Возвращает true
4520 Возвращает false
```

<a id="sym-1242291"></a>

## GetSuggestedPathNameForTypeShortName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4524 · function

```
FString GetSuggestedPathNameForTypeShortName(const FString & ShortName)
```

AST · строки 4524–4535

```
4526 Объявляет — UField* FoundType = FindFirstObject<UField>(*ShortName);
4527 Если (FoundType)
4529   Возвращает FString::Printf(TEXT("Suggested pathname: \"%s\"."), *FoundType->GetPathName())
4531 Иначе
4533   Возвращает FString("No valid type found in memory.")
```

<a id="sym-1242292"></a>

## LogMetaDataShortTypeName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4539 · function

```
void LogMetaDataShortTypeName(const T * Field,FName MetaDataKey,const FString & MetaDataValue)
```

AST · строки 4539–4598

```
4541 Ветка препроцессора — #if !NO_LOGGING
4542   Объявляет — static struct FLogShortTypeNameInMetaDataCheckSettings { ELogVerbosity::Type LogVerbosity = ELogVerbosity::Warning; FLogShortTypeNameInMetaDataCheckSettings() { { FString VerbositySettingString; if (GConfig->GetString(TEXT("CoreUObject.ShortTypeNameInMetaDataCheck"), TEXT("LogVerbosity"), VerbositySettingString, GEngineIni)) { LogVerbosity = ParseLogVerbosityFromString(VerbositySettingString); } } } } Settings;
4558   Если (std::is_base_of_v<T, UField>)
4560     Если (const UFunction* Func = Cast<UFunction>(Field))
4562       Объявляет — UStruct* FuncOwner = CastChecked<UStruct>(Func->GetOuter());
4563       Вызывает FMsg::Logf(__FILE__, __LINE__, LogClass.GetCategoryName(), Settings.LogVerbosity, TEXT("Function %s%s::%s defines MetaData key \"%s\" which contains short type name \"%s\". %s%s"), FuncOwner->GetPrefixCPP(), *FuncOwner->GetName(), *Func->GetName(), *MetaDataKey.ToString(), *MetaDataValue, *GetSuggestedPathNameForTypeShortName(MetaDataValue), *GetFieldLocation(Func))
4572     Иначе
4574       Вызывает FMsg::Logf(__FILE__, __LINE__, LogClass.GetCategoryName(), Settings.LogVerbosity, TEXT("%s %s%s defines MetaData key \"%s\" which contains short type name \"%s\". %s%s"), *Field->GetClass()->GetName(), Field->template IsA<UStruct>() ? CastChecked<UStruct>(Field)->GetPrefixCPP() : TEXT(""), *Field->GetName(), *MetaDataKey.ToString(), *MetaDataValue, *GetSuggestedPathNameForTypeShortName(MetaDataValue), *GetFieldLocation(Field))
4584   Иначе
4584     Если (std::is_same_v<T, FProperty>)
4586       Объявляет — UStruct* OwnerStruct = Field->GetOwnerStruct();
4587       Вызывает FMsg::Logf(__FILE__, __LINE__, LogClass.GetCategoryName(), Settings.LogVerbosity, TEXT("Property %s %s%s::%s defines MetaData key \"%s\" which contains short type name \"%s\". %s%s"), *Field->GetClass()->GetName(), OwnerStruct->GetPrefixCPP(), *OwnerStruct->GetName(), *Field->GetName(), *MetaDataKey.ToString(), *MetaDataValue, *GetSuggestedPathNameForTypeShortName(MetaDataValue), *GetFieldLocation(OwnerStruct))
```

<a id="sym-1242293"></a>

## LogMetaDataShortTypeName::FLogShortTypeNameInMetaDataCheckSettings::FLogShortTypeNameInMetaDataCheckSettings

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4546 · function

```
LogMetaDataShortTypeName::FLogShortTypeNameInMetaDataCheckSettings::FLogShortTypeNameInMetaDataCheckSettings()
```

AST · строки 4546–4555

```
4549 Объявляет — FString VerbositySettingString;
4550 Если (GConfig->GetString(TEXT("CoreUObject.ShortTypeNameInMetaDataCheck"), TEXT("LogVerbosity"), VerbositySettingString, GEngineIni))
4552   Записывает в LogVerbosity значение ParseLogVerbosityFromString(VerbositySettingString)
```

<a id="sym-1242294"></a>

## FindFieldMetaDataShortTypeNames

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4602 · function

```
int32 FindFieldMetaDataShortTypeNames(const T * Field,const TArray<FName> & MetaDataKeys)
```

AST · строки 4602–4634

```
4604 Объявляет — int32 ShortTypeNameCount = 0;
4605 Перебор — for (FName MetaDataKey : MetaDataKeys)
4607   Объявляет — const FString* MetaData = Field->FindMetaData(MetaDataKey);
4608   Если (MetaData && !MetaData->IsEmpty())
4610     Объявляет — FString ParsedMetaDataValue;
4611     Объявляет — int32 CommaIndex = -1;
4613     Если (MetaData->FindChar(TCHAR(','), CommaIndex))
4615       Объявляет — TArray<FString> MetaDataValues;
4616       Вызывает MetaData->ParseIntoArrayWS(MetaDataValues, TEXT(","), true)
4617       Перебор — for (const FString& MetaDataValue : MetaDataValues)
4619         Если (CheckIfMetaDataValueIsShortTypeName(MetaDataKey, MetaDataValue, ParsedMetaDataValue))
4621           Вызывает LogMetaDataShortTypeName(Field, MetaDataKey, ParsedMetaDataValue)
4622           Операция — ShortTypeNameCount++
4626     Иначе
4626       Если (CheckIfMetaDataValueIsShortTypeName(MetaDataKey, *MetaData, ParsedMetaDataValue))
4628         Вызывает LogMetaDataShortTypeName(Field, MetaDataKey, ParsedMetaDataValue)
4629         Операция — ShortTypeNameCount++
4633 Возвращает ShortTypeNameCount
```

<a id="sym-1242295"></a>

## FStructUtils::AttemptToFindShortTypeNamesInMetaData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4636 · function

```
int32 FStructUtils::AttemptToFindShortTypeNamesInMetaData()
```

AST · строки 4636–4682

```
4638 Объявляет — static struct FShortTypeNameMetaDataSettings { TArray<FName> MetaDataKeys; FShortTypeNameMetaDataSettings() { TArray<FString> ConfigMetaDataKeys; if (GConfig->GetArray(TEXT("CoreUObject.ShortTypeNameInMetaDataCheck"), TEXT("MetaDataKeys"), ConfigMetaDataKeys, GEngineIni)) { MetaDataKeys.Reserve(ConfigMetaDataKeys.Num()); for (const FString& Key : ConfigMetaDataKeys) { MetaDataKeys.Add(FName(*Key)); } } } } Settings;
4655 Объявляет — int32 ShortTypeNamesCount = 0;
4657 Если (Settings.MetaDataKeys.Num())
4659   Цикл — for (TObjectIterator<UField> FieldIt; FieldIt; ++FieldIt)
4662     Обновляет ShortTypeNamesCount операцией += с FindFieldMetaDataShortTypeNames(*FieldIt, Settings.MetaDataKeys)
4665     Объявляет — UStruct* StructWithMembers = Cast<UStruct>(*FieldIt);
4666     Если (StructWithMembers && !StructWithMembers->IsA<UFunction>())
4668       Цикл — for (TFieldIterator<FProperty> PropertyIt(StructWithMembers, EFieldIterationFlags::None); PropertyIt; ++PropertyIt)
4670         Обновляет ShortTypeNamesCount операцией += с FindFieldMetaDataShortTypeNames(*PropertyIt, Settings.MetaDataKeys)
4676 Если (ShortTypeNamesCount > 0)
4678   Вызывает UE_LOGF(LogClass, Display, "%i short type names in reflected types' MetaData", ShortTypeNamesCount)
4681 Возвращает ShortTypeNamesCount
```

<a id="sym-1242296"></a>

## FStructUtils::AttemptToFindShortTypeNamesInMetaData::FShortTypeNameMetaDataSettings::FShortTypeNameMetaDataSettings

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4641 · function

```
FStructUtils::AttemptToFindShortTypeNamesInMetaData::FShortTypeNameMetaDataSettings::FShortTypeNameMetaDataSettings()
```

AST · строки 4641–4652

```
4643 Объявляет — TArray<FString> ConfigMetaDataKeys;
4644 Если (GConfig->GetArray(TEXT("CoreUObject.ShortTypeNameInMetaDataCheck"), TEXT("MetaDataKeys"), ConfigMetaDataKeys, GEngineIni))
4646   Вызывает MetaDataKeys.Reserve(ConfigMetaDataKeys.Num())
4647   Перебор — for (const FString& Key : ConfigMetaDataKeys)
4649     Вызывает MetaDataKeys.Add(FName(*Key))
```

<a id="sym-1242297"></a>

## __anonc217fc880a02

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4689 · function

```
__anonc217fc880a02(const TArray<FString>& Params, UWorld* World)
```

Лямбда AST · строки 4689–4691

```
4688 Захват лямбды — []
4690 Вызывает FStructUtils::AttemptToFindShortTypeNamesInMetaData()
```

<a id="sym-1242298"></a>

## FAutomationTestAttemptToFindShortTypeNamesInMetaData::RunTest

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4694 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FAutomationTestAttemptToFindShortTypeNamesInMetaData,FAutomationTestUObjectClassBase,"UObject.Class AttemptToFindShortTypeNamesInMetaData",EAutomationTestFlags::EditorContext|EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::ServerContext|EAutomationTestFlags::EngineFilter)bool FAutomationTestAttemptToFindShortTypeNamesInMetaData::RunTest(const FString & Parameters)
```

AST · строки 4694–4698

```
4697 Возвращает FStructUtils::AttemptToFindShortTypeNamesInMetaData() == 0
```

<a id="sym-1242299"></a>

## FindUndeclaredObjectReferencesInStructSerializers

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4704 · function

```
bool FindUndeclaredObjectReferencesInStructSerializers(FAutomationTestBase & Test,bool bExactCheck)
```

AST · строки 4704–4839

```
4706 Операция — struct FTestArchive : public FArchiveUObject { FTestArchive() { // Not persistent, loading, saving, etc ArIsObjectReferenceCollector = true; } EPropertyObjectReferenceType References = EPropertyObjectReferenceType::None; virtual FArchive& operator<<(FLazyObjectPtr& Value) override { References |= EPropertyObjectReferenceType::Weak; return *this; } virtual FArchive& operator<<(FObjectPtr& Value) override { References |= EPropertyObjectReferenceType::Strong; return *this; } virtual FArchive& operator<<(FSoftObjectPtr& Value) override { References |= EPropertyObjectReferenceType::Weak | EPropertyObjectReferenceType::Soft; return *this; } virtual FArchive& operator<<(FSoftObjectPath& Value) override { References |= EPropertyObjectReferenceType::Soft; return *this; } virtual FArchive& operator<<(FWeakObjectPtr& Value) override { References |= EPropertyObjectReferenceType::Weak; return *this; } }
4743 Объявляет — bool bFoundProblems = false;
4745 Цикл — for (TObjectIterator<UScriptStruct> ScriptIt; ScriptIt; ++ScriptIt)
4747   Объявляет — UScriptStruct* Struct = *ScriptIt;
4748   Если ((Struct->StructFlags & STRUCT_SerializeNative) == 0)
4750     Переходит к следующей итерации — continue;
4753   Объявляет — auto LogUndeclaredObjectReference = [&bFoundProblems, &Test, Struct](ELogVerbosity::Type Verbosity, const TCHAR* RefType) { Test.AddError(FString::Printf(TEXT("Struct %s%s serializes an object reference of type EPropertyObjectReferenceType::%s but does not declare it"), Struct->GetPrefixCPP(), *Struct->GetName(), RefType )); bFoundProblems = true; };
4762   Объявляет — auto LogOverdeclaredObjectReference = [&bFoundProblems, &Test, Struct](ELogVerbosity::Type Verbosity, const TCHAR* RefType) { Test.AddError(FString::Printf(TEXT("Struct %s%s declares an object reference of type EPropertyObjectReferenceType::%s but does not serialize it"), Struct->GetPrefixCPP(), *Struct->GetName(), RefType )); bFoundProblems = true; };
4771   Объявляет — EPropertyObjectReferenceType DeclaredReferences = Struct->GetCppStructOps()->GetCapabilities().HasSerializerObjectReferences;
4772   Объявляет — EPropertyObjectReferenceType PropertyReferences = EPropertyObjectReferenceType::None;
4773   Перебор — for (EPropertyObjectReferenceType Type : { EPropertyObjectReferenceType::Strong, EPropertyObjectReferenceType::Weak, EPropertyObjectReferenceType::Soft })
4775     Объявляет — FProperty* Property = Struct->PropertyLink;
4776     Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
4777     Цикл с условием — while (Property && !EnumHasAllFlags(PropertyReferences, Type))
4779       Если (Property->ContainsObjectReference(EncounteredStructProps, Type))
4781         Обновляет PropertyReferences операцией |= с Type
4783       Записывает в Property значение Property->PropertyLinkNext
4787   Объявляет — FStructOnScope TempStruct(Struct);
4789   Объявляет — FTestArchive Ar;
4790   Вызывает Struct->SerializeItem(Ar, TempStruct.GetStructMemory(), nullptr)
4792   Если (!bExactCheck && !EnumHasAllFlags(DeclaredReferences, EPropertyObjectReferenceType::Conservative))
4794     Перебор — for (EPropertyObjectReferenceType Type : { EPropertyObjectReferenceType::Strong, EPropertyObjectReferenceType::Weak, EPropertyObjectReferenceType::Soft })
4796       Если (EnumHasAllFlags(Ar.References, Type) && !EnumHasAllFlags(DeclaredReferences | PropertyReferences, Type))
4798         Вызывает LogUndeclaredObjectReference(ELogVerbosity::Warning, LexToString(Type))
4802   Если (bExactCheck && EnumHasAllFlags(DeclaredReferences, EPropertyObjectReferenceType::Conservative))
4804     Объявляет — FString SerializedTypes;
4805     Перебор — for (EPropertyObjectReferenceType TypedFlag : MakeFlagsRange(Ar.References))
4807       Если (SerializedTypes.IsEmpty())
4809         Записывает в SerializedTypes значение LexToString(TypedFlag)
4811       Иначе
4813         Вызывает SerializedTypes.Appendf(TEXT(" | %s"),LexToString(TypedFlag))
4816     Если (SerializedTypes.IsEmpty())
4818       Записывает в SerializedTypes значение LexToString(EPropertyObjectReferenceType::None)
4820     Вызывает Test.AddError(FString::Printf(TEXT("Struct %s%s declares its object references as EPropertyObjectReferenceType::Conservative which is never exact. Actual types serialized: %s"), Struct->GetPrefixCPP(), *Struct->GetName(), *SerializedTypes ))
4825     Записывает в bFoundProblems значение true
4827   Иначе
4827     Если (bExactCheck)
4829       Перебор — for (EPropertyObjectReferenceType Type : { EPropertyObjectReferenceType::Strong, EPropertyObjectReferenceType::Weak, EPropertyObjectReferenceType::Soft })
4831         Если (EnumHasAllFlags(DeclaredReferences, Type) && !EnumHasAllFlags(Ar.References, Type))
4833           Вызывает LogOverdeclaredObjectReference(ELogVerbosity::Warning, LexToString(Type))
4838 Возвращает !bFoundProblems
```

<a id="sym-1242300"></a>

## FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::FTestArchive

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4708 · function

```
FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::FTestArchive()
```

Выполняет присваивание ArIsObjectReferenceCollector из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4708–4712

```
4711 Записывает в ArIsObjectReferenceCollector значение true
```

<a id="sym-1242301"></a>

## FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4716 · function

```
FArchive & FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 4716–4720

```
4718 Обновляет References операцией |= с EPropertyObjectReferenceType::Weak
4719 Возвращает *this
```

<a id="sym-1242302"></a>

## FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4721 · function

```
FArchive & FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 4721–4725

```
4723 Обновляет References операцией |= с EPropertyObjectReferenceType::Strong
4724 Возвращает *this
```

<a id="sym-1242303"></a>

## FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4726 · function

```
FArchive & FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 4726–4730

```
4728 Обновляет References операцией |= с EPropertyObjectReferenceType::Weak | EPropertyObjectReferenceType::Soft
4729 Возвращает *this
```

<a id="sym-1242304"></a>

## FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4731 · function

```
FArchive & FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 4731–4735

```
4733 Обновляет References операцией |= с EPropertyObjectReferenceType::Soft
4734 Возвращает *this
```

<a id="sym-1242305"></a>

## FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4736 · function

```
FArchive & FindUndeclaredObjectReferencesInStructSerializers::FTestArchive::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 4736–4740

```
4738 Обновляет References операцией |= с EPropertyObjectReferenceType::Weak
4739 Возвращает *this
```

<a id="sym-1242306"></a>

## FindUndeclaredObjectReferencesInStructSerializers::__anonc217fc880b02

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4754 · function

```
FindUndeclaredObjectReferencesInStructSerializers::__anonc217fc880b02(ELogVerbosity::Type Verbosity, const TCHAR* RefType)
```

Лямбда AST · строки 4754–4761

```
4753 Захват лямбды — [&bFoundProblems, &Test, Struct]
4755 Вызывает Test.AddError(FString::Printf(TEXT("Struct %s%s serializes an object reference of type EPropertyObjectReferenceType::%s but does not declare it"), Struct->GetPrefixCPP(), *Struct->GetName(), RefType ))
4760 Записывает в bFoundProblems значение true
```

<a id="sym-1242307"></a>

## FindUndeclaredObjectReferencesInStructSerializers::__anonc217fc880c02

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4763 · function

```
FindUndeclaredObjectReferencesInStructSerializers::__anonc217fc880c02(ELogVerbosity::Type Verbosity, const TCHAR* RefType)
```

Лямбда AST · строки 4763–4770

```
4762 Захват лямбды — [&bFoundProblems, &Test, Struct]
4764 Вызывает Test.AddError(FString::Printf(TEXT("Struct %s%s declares an object reference of type EPropertyObjectReferenceType::%s but does not serialize it"), Struct->GetPrefixCPP(), *Struct->GetName(), RefType ))
4769 Записывает в bFoundProblems значение true
```

<a id="sym-1242308"></a>

## FAutomationTestFindUndeclaredObjectReferencesInStructSerializers::RunTest

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4843 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FAutomationTestFindUndeclaredObjectReferencesInStructSerializers,FAutomationTestUObjectClassBase,"UObject.Class FindUndeclaredObjectReferencesInStructSerializers",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::SmokeFilter)bool FAutomationTestFindUndeclaredObjectReferencesInStructSerializers::RunTest(const FString & Parameters)
```

Возвращает результат FindUndeclaredObjectReferencesInStructSerializers с аргументами *this, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4843–4846

```
4845 Возвращает FindUndeclaredObjectReferencesInStructSerializers(*this, false)
```

<a id="sym-1242309"></a>

## FAutomationTestFindInexactObjectReferencesInStructSerializers::RunTest

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4851 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FAutomationTestFindInexactObjectReferencesInStructSerializers,FAutomationTestUObjectClassBase,"UObject.Class FindInexactObjectReferencesInStructSerializers",EAutomationTestFlags::EditorContext|EAutomationTestFlags::ClientContext|EAutomationTestFlags::ServerContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags::RequiresUser)bool FAutomationTestFindInexactObjectReferencesInStructSerializers::RunTest(const FString & Parameters)
```

Возвращает результат FindUndeclaredObjectReferencesInStructSerializers с аргументами *this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4851–4854

```
4853 Возвращает FindUndeclaredObjectReferencesInStructSerializers(*this, true)
```

<a id="sym-1242310"></a>

## FTestUndeclaredScriptStructObjectReferencesTest::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4858 · function

```
bool FTestUndeclaredScriptStructObjectReferencesTest::Serialize(FArchive & Ar)
```

AST · строки 4858–4862

```
4860 Операция — Ar << StrongObjectPointer << SoftObjectPointer << SoftObjectPath << WeakObjectPointer
4861 Возвращает true
```

<a id="sym-1242311"></a>

## UClass::PostInitProperties

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4872 · function

```
void UClass::PostInitProperties()
```

AST · строки 4872–4882

```
4874 Вызывает Super::PostInitProperties()
4875 Если (HasAnyFlags(RF_ClassDefaultObject))
4877   Если (!CppClassStaticFunctions.IsInitialized())
4879     Записывает в CppClassStaticFunctions значение UOBJECT_CPPCLASS_STATICFUNCTIONS_FORCLASS(UClass)
```

<a id="sym-1242312"></a>

## UClass::GetDefaultSubobjectByName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4884 · function

```
UObject * UClass::GetDefaultSubobjectByName(FName ToFind)
```

AST · строки 4884–4893

```
4886 Объявляет — UObject* DefaultObj = GetDefaultObject();
4887 Объявляет — UObject* DefaultSubobject = nullptr;
4888 Если (DefaultObj)
4890   Записывает в DefaultSubobject значение DefaultObj->GetDefaultSubobjectByName(ToFind)
4892 Возвращает DefaultSubobject
```

<a id="sym-1242313"></a>

## UClass::GetDefaultObjectSubobjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4895 · function

```
void UClass::GetDefaultObjectSubobjects(TArray<UObject * > & OutDefaultSubobjects)
```

AST · строки 4895–4906

```
4897 Объявляет — UObject* DefaultObj = GetDefaultObject();
4898 Если (DefaultObj)
4900   Вызывает DefaultObj->GetDefaultSubobjects(OutDefaultSubobjects)
4902 Иначе
4904   Вызывает OutDefaultSubobjects.Empty()
```

<a id="sym-1242314"></a>

## UClass::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4914 · function

```
void UClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST с фрагментами · строки 4914–4958

```
4916 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UClass* This = CastChecked<UClass>(InThis);
4918 Перебор — for (FImplementedInterface& Inter : This->Interfaces)
4920   Вызывает Collector.AddStableReference( &Inter.Class )
4923 Перебор — for (auto& Pair : This->FuncMap)
4925   Вызывает Collector.AddStableReference( &Pair.Value )
4928 Вызывает Collector.AddStableReference( &This->ClassWithin )
4930 Ветка препроцессора — #if WITH_EDITORONLY_DATA
4931   Вызывает Collector.AddStableReference( &This->ClassGeneratedBy )
4934 Если ( !Collector.IsIgnoringArchetypeRef() )
4936   Вызывает Collector.AddStableReference( &This->ClassDefaultObject )
4938 Иначе
4938   Если ( This->ClassDefaultObject != NULL)
4941     Вызывает This->CallAddReferencedObjects(This->ClassDefaultObject, Collector)
4944 Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
4945   Вызывает Collector.AddStableReference(&This->ImmutableDefaultObject)
4948 Вызывает Collector.AddStableReference( &This->SparseClassDataStruct )
4951 Если (This->SparseClassDataStruct && This->SparseClassData)
4953   Вызывает Collector.AddPropertyReferencesWithStructARO(This->SparseClassDataStruct, This->SparseClassData, This)
4956 Вызывает Super::AddReferencedObjects( This, Collector )
4957 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242315"></a>

## FRestoreClassInfo::FRestoreClassInfo

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 4994 · function

```
FRestoreClassInfo::FRestoreClassInfo(UClass * Save)
```

AST · строки 4994–5008

```
4994 Инициализирует — : Target(Save), Within(Save->ClassWithin), #if WITH_EDITORONLY_DATA GeneratedBy(Save->ClassGeneratedBy), #endif DefaultObject(Save->GetDefaultsCount() ? Save->GetDefaultObject() : NULL), Flags(Save->ClassFlags & CLASS_Abstract), CastFlags(Save->ClassCastFlags), Constructor(Save->ClassConstructor), ClassVTableHelperCtorCaller(Save->ClassVTableHelperCtorCaller), CppClassStaticFunctions(Save->CppClassStaticFunctions), NativeFunctionLookupTable(Save->NativeFunctionLookupTable)
5007 Пустое тело функции.
```

<a id="sym-1242316"></a>

## FRestoreClassInfo::Restore

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5011 · function

```
void FRestoreClassInfo::Restore() const
```

AST с фрагментами · строки 5011–5026

```
5013 Записывает в Target->ClassWithin значение Within
5014 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5015   Записывает в Target->ClassGeneratedBy значение GeneratedBy
5017 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Target->ClassDefaultObject = DefaultObject;
5019 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Target->ClassFlags |= Flags;
5021 Обновляет Target->ClassCastFlags операцией |= с CastFlags
5022 Записывает в Target->ClassConstructor значение Constructor
5023 Записывает в Target->ClassVTableHelperCtorCaller значение ClassVTableHelperCtorCaller
5024 Записывает в Target->CppClassStaticFunctions значение CppClassStaticFunctions
5025 Записывает в Target->NativeFunctionLookupTable значение NativeFunctionLookupTable
```

<a id="sym-1242317"></a>

## UClass::GetRestoreForUObjectOverwrite

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5035 · function

```
FRestoreForUObjectOverwrite * UClass::GetRestoreForUObjectOverwrite()
```

AST · строки 5035–5038

```
5037 Возвращает new FRestoreClassInfo(this)
```

<a id="sym-1242318"></a>

## UClass::CreateDefaultObject

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5044 · function

```
UObject * UClass::CreateDefaultObject()
```

AST с фрагментами · строки 5044–5127

```
5046 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ( ClassDefaultObject == NULL )
5049 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
5050   Вызывает checkfSlow(!HasAnyFlags(RF_NeedInitialization), TEXT("Class %s trying to create its default object when it still needs initialization"), *GetPathName())
5052 Вызывает ensureMsgf(!bLayoutChanging, TEXT("Class named %s creating its CDO while changing its layout"), *GetName())
5054 Объявляет — UClass* ParentClass = GetSuperClass();
5055 Объявляет — UObject* ParentDefaultObject = NULL;
5056 Если ( ParentClass != NULL )
5058   Вызывает UObjectForceRegistration(ParentClass)
5059   Записывает в ParentDefaultObject значение ParentClass->GetDefaultObject()
5060   Вызывает check(GConfig)
5063 Если ( (ParentDefaultObject != NULL) || (this == UObject::StaticClass()) )
5066   Если ( HasAnyClassFlags(CLASS_CompiledFromBlueprint) && (PropertyLink == NULL) && !GIsDuplicatingClassForReinstancing)
5068     Объявляет — auto ClassLinker = GetLinker();
5069     Если (ClassLinker)
5071       Объявляет — UField* FieldIt = Children;
5072       Цикл с условием — while (FieldIt && (FieldIt->GetOuter() == this))
5075         Вызывает FieldIt->ConditionalPreload()
5076         Записывает в FieldIt значение FieldIt->Next
5079       Вызывает StaticLink(true)
5087   Если (ClassDefaultObject == NULL)
5091     Объявляет — UObject* NewClassDefaultObject = StaticAllocateObject(this, GetOuter(), NAME_None, EObjectFlags(RF_Public | RF_ClassDefaultObject | RF_ArchetypeObject));
5096     Вызывает std::atomic_thread_fence(std::memory_order_release)
5100     Вызывает TSAN_BEFORE(NewClassDefaultObject)
5101     Записывает в ClassDefaultObject значение NewClassDefaultObject
5102     Вызывает check(ClassDefaultObject)
5104     Цикл — for (TFieldIterator<FMulticastSparseDelegateProperty> SparseDelegateIt(this, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated); SparseDelegateIt; ++SparseDelegateIt)
5106       Объявляет — const FSparseDelegate& SparseDelegate = SparseDelegateIt->GetPropertyValue_InContainer(ClassDefaultObject);
5107       Объявляет — USparseDelegateFunction* SparseDelegateFunction = CastChecked<USparseDelegateFunction>(SparseDelegateIt->SignatureFunction);
5108       Вызывает FSparseDelegateStorage::RegisterDelegateOffset(ClassDefaultObject, SparseDelegateFunction->DelegateName, (size_t)&SparseDelegate - (size_t)ClassDefaultObject.Get())
5110     Объявляет — EObjectInitializerOptions InitOptions = EObjectInitializerOptions::None;
5111     Если (!HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
5114       Обновляет InitOptions операцией |= с EObjectInitializerOptions::InitializeProperties
5116     Вызывает (*ClassConstructor)(FObjectInitializer(ClassDefaultObject, ParentDefaultObject, InitOptions))
5117     Если (GetOutermost()->HasAnyPackageFlags(PKG_CompiledIn) && !GetOutermost()->HasAnyPackageFlags(PKG_RuntimeGenerated))
5119       Вызывает NotifyRegistrationEvent(GetOutermost()->GetFName(), GetDefaultObjectName(), ENotifyRegistrationType::NRT_ClassCDO, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, ClassDefaultObject)
5121     Вызывает ClassDefaultObject->PostCDOContruct()
5125 Возвращает ClassDefaultObject
5126 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242319"></a>

## FFeedbackContextImportDefaults::GetContext

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5135 · function

```
FContextSupplier * FFeedbackContextImportDefaults::GetContext() const
```

AST · строки 5135–5135

```
5135 Возвращает Context
```

<a id="sym-1242320"></a>

## FFeedbackContextImportDefaults::SetContext

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5136 · function

```
void FFeedbackContextImportDefaults::SetContext(FContextSupplier * InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5136–5136

```
5136 Записывает в Context значение InContext
```

<a id="sym-1242321"></a>

## UClass::GetDefaultPropertiesFeedbackContext

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5139 · function

```
FFeedbackContext & UClass::GetDefaultPropertiesFeedbackContext()
```

Границы Ctags · строки 5139–5143

```
5141 Объявляет — static FFeedbackContextImportDefaults FeedbackContextImportDefaults;
5142 Возвращает FeedbackContextImportDefaults
```

<a id="sym-1242322"></a>

## UClass::GetDefaultObjectName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5149 · function

```
FName UClass::GetDefaultObjectName() const
```

AST · строки 5149–5156

```
5151 Объявляет — FNameBuilder DefaultNameBuilder;
5152 Вызывает DefaultNameBuilder.Append(DEFAULT_OBJECT_PREFIX)
5153 Вызывает GetFName().AppendString(DefaultNameBuilder)
5155 Возвращает FName(*DefaultNameBuilder)
```

<a id="sym-1242323"></a>

## UClass::DeferredRegister

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5161 · function

```
void UClass::DeferredRegister(UClass * UClassStaticClass,const TCHAR * PackageName,const TCHAR * Name,FRemoteObjectId RemoteId)
```

AST с фрагментами · строки 5161–5180

```
5167 Вызывает Super::DeferredRegister(UClassStaticClass, PackageName, Name #if UE_WITH_REMOTE_OBJECT_HANDLE , RemoteId #endif )
5174 Объявляет — UClass* SuperClass = GetSuperClass();
5175 Если (SuperClass != NULL)
5177   Обновляет ClassFlags операцией |= с (SuperClass->ClassFlags & CLASS_Inherit)
5178   Обновляет ClassCastFlags операцией |= с SuperClass->ClassCastFlags
```

<a id="sym-1242324"></a>

## UClass::Rename

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5182 · function

```
bool UClass::Rename(const TCHAR * InName,UObject * NewOuter,ERenameFlags Flags)
```

AST с фрагментами · строки 5182–5196

```
5184 Объявляет — bool bSuccess = Super::Rename( InName, NewOuter, Flags );
5186 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If we have a default object, rename that to the same package as the class, and rename so it still matches the class name (Default__ClassName) if(bSuccess && (ClassDefaultObject != nullptr))
5190 Обновляет bSuccess операцией &= с ClassDefaultObject->Rename(*GetDefaultObjectName().ToString(), NewOuter, Flags)
5192 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Now actually rename the class return bSuccess;
```

<a id="sym-1242325"></a>

## UClass::TagSubobjects

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5198 · function

```
void UClass::TagSubobjects(EObjectFlags NewFlags)
```

AST с фрагментами · строки 5198–5208

```
5200 Вызывает Super::TagSubobjects(NewFlags)
5201 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ClassDefaultObject && !ClassDefaultObject->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS) && !ClassDefaultObject->IsRooted())
5204 Вызывает ClassDefaultObject->SetFlags(NewFlags)
5205 Вызывает ClassDefaultObject->TagSubobjects(NewFlags)
5207 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242326"></a>

## UClass::Bind

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5213 · function

```
void UClass::Bind()
```

AST · строки 5213–5253

```
5215 Вызывает UStruct::Bind()
5217 Если ( !ClassConstructor && IsNative() )
5219   Вызывает UE_LOGF(LogClass, Fatal, "Can't bind to native class %ls", *GetPathName() )
5222 Объявляет — UClass* SuperClass = GetSuperClass();
5223 Если (SuperClass && (ClassConstructor == nullptr || !CppClassStaticFunctions.IsInitialized() || ClassVTableHelperCtorCaller == nullptr ))
5228   Вызывает SuperClass->Bind()
5229   Если (!ClassConstructor)
5231     Записывает в ClassConstructor значение SuperClass->ClassConstructor
5233   Если (!ClassVTableHelperCtorCaller)
5235     Записывает в ClassVTableHelperCtorCaller значение SuperClass->ClassVTableHelperCtorCaller
5237   Если (!CppClassStaticFunctions.IsInitialized())
5239     Записывает в CppClassStaticFunctions значение SuperClass->CppClassStaticFunctions
5244   Обновляет ClassCastFlags операцией |= с SuperClass->ClassCastFlags
5249 Если ( !ClassConstructor )
5251   Вызывает UE_LOGF(LogClass, Fatal, "Can't find ClassConstructor for class %ls", *GetPathName() )
```

<a id="sym-1242327"></a>

## UClass::GetPrefixCPP

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5262 · function

```
const TCHAR * UClass::GetPrefixCPP() const
```

AST · строки 5262–5295

```
5264 Объявляет — const UClass* TheClass = this;
5265 Объявляет — bool bIsActorClass = false;
5266 Объявляет — bool bIsDeprecated = TheClass->HasAnyClassFlags(CLASS_Deprecated);
5267 Цикл с условием — while( TheClass && !bIsActorClass )
5269   Записывает в bIsActorClass значение TheClass->GetFName() == NAME_Actor
5270   Записывает в TheClass значение TheClass->GetSuperClass()
5273 Если ( bIsActorClass )
5275   Если ( bIsDeprecated )
5277     Возвращает TEXT("ADEPRECATED_")
5279   Иначе
5281     Возвращает TEXT("A")
5284 Иначе
5286   Если ( bIsDeprecated )
5288     Возвращает TEXT("UDEPRECATED_")
5290   Иначе
5292     Возвращает TEXT("U")
```

<a id="sym-1242328"></a>

## UClass::GetDescription

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5297 · function

```
FString UClass::GetDescription() const
```

AST · строки 5297–5319

```
5299 Объявляет — FString Description;
5301 Ветка препроцессора — #if WITH_EDITOR
5303   Записывает в Description значение GetDisplayNameText().ToString()
5304   Если (Description.Len())
5306     Возвращает Description
5318 Возвращает FString( GetName() )
```

<a id="sym-1242329"></a>

## UClass::FinishDestroy

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5323 · function

```
void UClass::FinishDestroy()
```

AST · строки 5323–5344

```
5328 Вызывает NetFields.Empty()
5329 Вызывает ClassReps.Empty()
5331 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClassDefaultObject = nullptr;
5333 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CleanupSparseClassData();
5336 Записывает в SparseClassDataStruct значение nullptr
5338 Ветка препроцессора — #if WITH_EDITORONLY_DATA
5340   Вызывает DestroyPropertiesPendingDestruction()
5343 Вызывает Super::FinishDestroy()
```

<a id="sym-1242330"></a>

## UClass::PostLoad

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5346 · function

```
void UClass::PostLoad()
```

AST · строки 5346–5361

```
5348 Вызывает check(ClassWithin)
5349 Вызывает Super::PostLoad()
5352 Если ( GetSuperClass() )
5354   Вызывает GetSuperClass()->ConditionalPostLoad()
5357 Если (!HasAnyClassFlags(CLASS_Native))
5359   Обновляет ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
```

<a id="sym-1242331"></a>

## UClass::GetDesc

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5363 · function

```
FString UClass::GetDesc()
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5363–5366

```
5365 Возвращает GetName()
```

<a id="sym-1242332"></a>

## UClass::GetAssetRegistryTags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5368 · function

```
void UClass::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 5368–5373

```
5370 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5371 Вызывает Super::GetAssetRegistryTags(OutTags)
5372 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242333"></a>

## UClass::GetAssetRegistryTags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5384 · function

```
void UClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 5384–5400

```
5386 Объявляет — using namespace UE::CoreUObject::Private;
5388 Вызывает Super::GetAssetRegistryTags(Context)
5390 Ветка препроцессора — #if WITH_EDITOR
5391   Объявляет — const UClass* const ParentClass = GetSuperClass();
5392   Вызывает Context.AddTag( FAssetRegistryTag(AssetRegistryTags::ParentClassName, ((ParentClass) ? ParentClass->GetPathName() : FString()), FAssetRegistryTag::TT_Alphabetical) )
5394   Объявляет — const UPackage* const ClassPackage = GetOuterUPackage();
5395   Вызывает Context.AddTag( FAssetRegistryTag(AssetRegistryTags::ModuleNameName, ((ClassPackage) ? FPackageName::GetShortFName(ClassPackage->GetFName()) : NAME_None).ToString(), FAssetRegistryTag::TT_Alphabetical) )
5397   Объявляет — const FString& ClassModuleRelativeIncludePath = GetMetaData(AssetRegistryTags::ModuleRelativePathName);
5398   Вызывает Context.AddTag( FAssetRegistryTag(AssetRegistryTags::ModuleRelativePathName, ClassModuleRelativeIncludePath, FAssetRegistryTag::TT_Alphabetical) )
```

<a id="sym-1242334"></a>

## UClass::GetAssetRegistryTagMetadata

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5404 · function

```
void UClass::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 5404–5424

```
5406 Объявляет — using namespace UE::CoreUObject::Private;
5408 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
5410 Вызывает OutMetadata.Emplace(AssetRegistryTags::ParentClassName, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UClass", "ParentClass", "Parent Class")) .SetTooltip(NSLOCTEXT("UClass", "ParentClassTooltip", "The parent class of this type.")) )
5415 Вызывает OutMetadata.Emplace(AssetRegistryTags::ModuleNameName, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UClass", "ModuleName", "Module Name")) .SetTooltip(NSLOCTEXT("UClass", "ModuleNameTooltip", "The module name of this type.")) )
5420 Вызывает OutMetadata.Emplace(AssetRegistryTags::ModuleRelativePathName, FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("UClass", "ModuleRelativePath", "Relative Module Path")) .SetTooltip(NSLOCTEXT("UClass", "ModuleRelativePathTooltip", "The relative module path of this type.")) )
```

<a id="sym-1242335"></a>

## UClass::ThreadedPostLoadAssetRegistryTagsOverride

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5426 · function

```
void UClass::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 5426–5446

```
5432 Вызывает ensure(!bLayoutChanging)
5434 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
5436 Объявляет — static const FName ParentClassFName("ParentClass");
5437 Объявляет — FString ParentClassTagValue = Context.GetAssetData().GetTagValueRef<FString>(ParentClassFName);
5438 Если (!ParentClassTagValue.IsEmpty() && FPackageName::IsShortPackageName(ParentClassTagValue))
5440   Объявляет — FTopLevelAssetPath ParentClassPathName = UClass::TryConvertShortTypeNameToPathName<UStruct>(ParentClassTagValue, ELogVerbosity::Warning, TEXT("UClass::ThreadedPostLoadAssetRegistryTagsOverride"));
5441   Если (!ParentClassPathName.IsNull())
5443     Вызывает Context.AddTagToUpdate(FAssetRegistryTag(ParentClassFName, ParentClassPathName.ToString(), FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-1242336"></a>

## UClass::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5449 · function

```
void UClass::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 5449–5473

```
5451 Вызывает Super::GetPreloadDependencies(OutDeps)
5453 Если (SparseClassDataStruct)
5455   Вызывает OutDeps.Add(SparseClassDataStruct)
5457   Объявляет — const void* SparseClassDataToUse = GetSparseClassData(EGetSparseClassDataMethod::ArchetypeIfNull);
5458   Если (UScriptStruct::ICppStructOps* CppStructOps = SparseClassDataStruct->GetCppStructOps())
5460     Вызывает CppStructOps->GetPreloadDependencies(const_cast<void*>(SparseClassDataToUse), OutDeps)
5463   Цикл — for (TPropertyValueIterator<FStructProperty> It(SparseClassDataStruct, SparseClassDataToUse); It; ++It)
5465     Объявляет — const UScriptStruct* StructType = It.Key()->Struct;
5466     Если (UScriptStruct::ICppStructOps* CppStructOps = StructType->GetCppStructOps())
5468       Объявляет — void* StructDataPtr = const_cast<void*>(It.Value());
5469       Вызывает CppStructOps->GetPreloadDependencies(StructDataPtr, OutDeps)
```

<a id="sym-1242337"></a>

## UClass::Link

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5475 · function

```
void UClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 5475–5479

```
5477 Вызывает check(!bRelinkExistingProperties || !(ClassFlags & CLASS_Intrinsic))
5478 Вызывает Super::Link(Ar, bRelinkExistingProperties)
```

<a id="sym-1242338"></a>

## UClass::GetPropertyLinkFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5481 · function

```
EStructPropertyLinkFlags UClass::GetPropertyLinkFlags(UStruct * ContainerStruct,FProperty * Property) const
```

AST · строки 5481–5497

```
5484 Если (!ContainerStruct->Script.IsEmpty() || !HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic) || Property->HasAnyPropertyFlags(CPF_ForcePostConstructLink))
5486   Возвращает EStructPropertyLinkFlags::LinkDestructor | EStructPropertyLinkFlags::LinkPostConstruct
5490 Если (Property->HasAnyPropertyFlags(CPF_Config) && !HasAnyClassFlags(CLASS_PerObjectConfig))
5492   Возвращает EStructPropertyLinkFlags::LinkPostConstruct
5496 Возвращает EStructPropertyLinkFlags::None
```

<a id="sym-1242339"></a>

## UE::Net::Private::ValidateNetDeltaSerializeProperties

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5505 · function

```
void UE::Net::Private::ValidateNetDeltaSerializeProperties(const TArray<FRepRecord> & ClassReps)
```

AST · строки 5505–5604

```
5508 Перебор — for (const FRepRecord& RepRecord : ClassReps)
5510   Объявляет — const FProperty* BaseProp = RepRecord.Property;
5511   Объявляет — TArray<const UStruct*, TInlineAllocator<16>> RecursiveStructList;
5513   Операция — enum class ECheckStructType : uint8 { TopLevel, // Parent/top-level - NetDeltaSerialize is valid Recursive // Recursive (within other structs/arrays) - NetDeltaSerialize is not valid }
5519   Объявляет — auto CheckStructRecursive = [&BaseProp, &RecursiveStructList] (auto CheckStructRecursive, const FProperty* InProp, ECheckStructType CheckType) -> void { auto BadStruct = [&BaseProp](const FStructProperty* StructProp) { UE_LOGF(LogClass, Warning, "Property %ls contained nested NetDeltaSerialize struct '%ls', " "when this is not supported. Only use NetDeltaSerialize structs at class level. " "Struct will replicate using non-delta serialization.", ToCStr(BaseProp->GetPathName()), ToCStr(StructProp->GetPathName())); }; const FStructProperty* ParamStructProp = nullptr; bool bNonDeltaArrayStruct = false; if (!EnumHasAnyFlags(InProp->PropertyFlags, CPF_RepSkip)) { if (const FStructProperty* StructProp = CastField<FStructProperty>(InProp)) { ParamStructProp = StructProp; } else if (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(InProp)) { if (const FStructProperty* ArrayStructProp = CastField<FStructProperty>(ArrayProp->Inner)) { if (EnumHasAnyFlags(ArrayStructProp->Struct->StructFlags, STRUCT_NetDeltaSerializeNative)) { BadStruct(ArrayStructProp); } else { ParamStructProp = ArrayStructProp; bNonDeltaArrayStruct = true; } } } } const bool bTopLevelNonDeltaStruct = ParamStructProp != nullptr && CheckType == ECheckStructType::TopLevel && (bNonDeltaArrayStruct || !EnumHasAnyFlags(ParamStructProp->Struct->StructFlags, STRUCT_NetDeltaSerializeNative)); const bool bFreshRecursiveStruct = ParamStructProp != nullptr && CheckType == ECheckStructType::Recursive && !RecursiveStructList.Contains(ParamStructProp->Struct); if (bTopLevelNonDeltaStruct || bFreshRecursiveStruct || bNonDeltaArrayStruct) { RecursiveStructList.Add(ParamStructProp->Struct); for (TFieldIterator<FProperty> It(ParamStructProp->Struct); It; ++It) { if (!EnumHasAnyFlags(It->PropertyFlags, CPF_RepSkip)) { const FStructProperty* CurLevelStructProp = nullptr; if (const FStructProperty* StructProp = CastField<FStructProperty>(*It)) { CurLevelStructProp = StructProp; } else if (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(*It)) { if (const FStructProperty* ArrayStructProp = CastField<FStructProperty>(ArrayProp->Inner)) { CurLevelStructProp = ArrayStructProp; } } if (CurLevelStructProp != nullptr) { if (EnumHasAnyFlags(CurLevelStructProp->Struct->StructFlags, STRUCT_NetDeltaSerializeNative)) { BadStruct(CurLevelStructProp); } else { CheckStructRecursive(CheckStructRecursive, CurLevelStructProp, ECheckStructType::Recursive); } } } } } };
5602   Вызывает CheckStructRecursive(CheckStructRecursive, BaseProp, ECheckStructType::TopLevel)
```

<a id="sym-1242340"></a>

## UE::Net::Private::ValidateNetDeltaSerializeProperties::__anonc217fc880d02

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5522 · function

```
void UE::Net::Private::ValidateNetDeltaSerializeProperties::__anonc217fc880d02(auto CheckStructRecursive, const FProperty* InProp, ECheckStructType CheckType)
```

Лямбда AST · строки 5522–5600

```
5519 Захват лямбды — [&BaseProp, &RecursiveStructList]
5523 Объявляет — auto BadStruct = [&BaseProp](const FStructProperty* StructProp) { UE_LOGF(LogClass, Warning, "Property %ls contained nested NetDeltaSerialize struct '%ls', " "when this is not supported. Only use NetDeltaSerialize structs at class level. " "Struct will replicate using non-delta serialization.", ToCStr(BaseProp->GetPathName()), ToCStr(StructProp->GetPathName())); };
5531 Объявляет — const FStructProperty* ParamStructProp = nullptr;
5532 Объявляет — bool bNonDeltaArrayStruct = false;
5534 Если (!EnumHasAnyFlags(InProp->PropertyFlags, CPF_RepSkip))
5536   Если (const FStructProperty* StructProp = CastField<FStructProperty>(InProp))
5538     Записывает в ParamStructProp значение StructProp
5540   Иначе
5540     Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(InProp))
5542       Если (const FStructProperty* ArrayStructProp = CastField<FStructProperty>(ArrayProp->Inner))
5544         Если (EnumHasAnyFlags(ArrayStructProp->Struct->StructFlags, STRUCT_NetDeltaSerializeNative))
5546           Вызывает BadStruct(ArrayStructProp)
5548         Иначе
5550           Записывает в ParamStructProp значение ArrayStructProp
5551           Записывает в bNonDeltaArrayStruct значение true
5558 Объявляет — const bool bTopLevelNonDeltaStruct = ParamStructProp != nullptr && CheckType == ECheckStructType::TopLevel && (bNonDeltaArrayStruct || !EnumHasAnyFlags(ParamStructProp->Struct->StructFlags, STRUCT_NetDeltaSerializeNative));
5561 Объявляет — const bool bFreshRecursiveStruct = ParamStructProp != nullptr && CheckType == ECheckStructType::Recursive && !RecursiveStructList.Contains(ParamStructProp->Struct);
5564 Если (bTopLevelNonDeltaStruct || bFreshRecursiveStruct || bNonDeltaArrayStruct)
5566   Вызывает RecursiveStructList.Add(ParamStructProp->Struct)
5568   Цикл — for (TFieldIterator<FProperty> It(ParamStructProp->Struct); It; ++It)
5570     Если (!EnumHasAnyFlags(It->PropertyFlags, CPF_RepSkip))
5572       Объявляет — const FStructProperty* CurLevelStructProp = nullptr;
5574       Если (const FStructProperty* StructProp = CastField<FStructProperty>(*It))
5576         Записывает в CurLevelStructProp значение StructProp
5578       Иначе
5578         Если (const FArrayProperty* ArrayProp = CastField<FArrayProperty>(*It))
5580           Если (const FStructProperty* ArrayStructProp = CastField<FStructProperty>(ArrayProp->Inner))
5582             Записывает в CurLevelStructProp значение ArrayStructProp
5586       Если (CurLevelStructProp != nullptr)
5588         Если (EnumHasAnyFlags(CurLevelStructProp->Struct->StructFlags, STRUCT_NetDeltaSerializeNative))
5590           Вызывает BadStruct(CurLevelStructProp)
5592         Иначе
5594           Вызывает CheckStructRecursive(CheckStructRecursive, CurLevelStructProp, ECheckStructType::Recursive)
```

<a id="sym-1242341"></a>

## UE::Net::Private::ValidateNetDeltaSerializeProperties::__anonc217fc880d02::__anonc217fc880e02

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5524 · function

```
UE::Net::Private::ValidateNetDeltaSerializeProperties::__anonc217fc880d02::__anonc217fc880e02(const FStructProperty* StructProp)
```

Лямбда AST · строки 5524–5529

```
5523 Захват лямбды — [&BaseProp]
5525 Вызывает UE_LOGF(LogClass, Warning, "Property %ls contained nested NetDeltaSerialize struct '%ls', " "when this is not supported. Only use NetDeltaSerialize structs at class level. " "Struct will replicate using non-delta serialization.", ToCStr(BaseProp->GetPathName()), ToCStr(StructProp->GetPathName()))
```

<a id="sym-1242342"></a>

## UClass::SetUpRuntimeReplicationData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5609 · function

```
void UClass::SetUpRuntimeReplicationData()
```

AST с фрагментами · строки 5609–5708

```
5612 Если (HasAnyClassFlags(CLASS_ReplicationDataIsSetUp))
5614   Завершает вызов без значения
5617 Вызывает NetFields.Empty()
5619 Если (UClass* SuperClass = GetSuperClass())
5621   Вызывает SuperClass->SetUpRuntimeReplicationData()
5622   Записывает в ClassReps значение SuperClass->ClassReps
5623   Записывает в FirstOwnedClassRep значение ClassReps.Num()
5625 Иначе
5627   Вызывает ClassReps.Empty()
5628   Записывает в FirstOwnedClassRep значение 0
5632 Объявляет — TArray<FProperty*> NetProperties;
5633 Цикл — for (TFieldIterator<FField> It(this, EFieldIteratorFlags::ExcludeSuper); It; ++It)
5635   Если (FProperty* Prop = CastField<FProperty>(*It))
5637     Если ((Prop->PropertyFlags & CPF_Net) && Prop->GetOwner<UObject>() == this)
5639       Вызывает NetProperties.Add(Prop)
5644 Цикл — for(TFieldIterator<UField> It(this,EFieldIteratorFlags::ExcludeSuper); It; ++It)
5646   Если (UFunction * Func = Cast<UFunction>(*It))
5651     Объявляет — const bool bCanCheck = (!GIsEditor && !IsRunningCommandlet()) || !Func->HasAnyFlags(RF_WasLoaded);
5652     Вызывает check(!bCanCheck || (!Func->GetSuperFunction() || (Func->GetSuperFunction()->FunctionFlags&FUNC_NetFuncFlags) == (Func->FunctionFlags&FUNC_NetFuncFlags)))
5653     Если ((Func->FunctionFlags&FUNC_Net) && !Func->GetSuperFunction())
5655       Вызывает NetFields.Add(Func)
5660 Объявляет — const bool bIsNativeClass = HasAnyClassFlags(CLASS_Native);
5661 Если (!bIsNativeClass)
5664   Операция — struct FComparePropertyOffsets { FORCEINLINE bool operator()(FProperty* A, FProperty* B) const { // Ensure stable sort if (A->GetOffset_ForGC() == B->GetOffset_ForGC()) { return A->GetName() < B->GetName(); } return A->GetOffset_ForGC() < B->GetOffset_ForGC(); } }
5678   Вызывает Algo::Sort(NetProperties, FComparePropertyOffsets())
5681 Вызывает ClassReps.Reserve(ClassReps.Num() + NetProperties.Num())
5682 Цикл — for (int32 i = 0; i < NetProperties.Num(); i++)
5684   Записывает в NetProperties[i]->RepIndex значение (uint16)ClassReps.Num()
5685   Цикл — for (int32 j = 0; j < NetProperties[i]->ArrayDim; j++)
5687     Вызывает ClassReps.Emplace(NetProperties[i], j)
5690 Вызывает check(ClassReps.Num() <= 65535)
5692 Вызывает NetFields.Shrink()
5694 Вызывает Algo::SortBy(NetFields, &UField::GetFName, FNameLexicalLess())
5696 Обновляет ClassFlags операцией |= с CLASS_ReplicationDataIsSetUp
5698 Ветка препроцессора — #if VALIDATE_CLASS_REPS
5699   Если (UE::Net::Private::GValidateReplicatedProperties)
5701     Если (bIsNativeClass)
5703       Вызывает GetDefaultObject()->ValidateGeneratedRepEnums(ClassReps)
5705     Вызывает UE::Net::Private::ValidateNetDeltaSerializeProperties(ClassReps)
```

<a id="sym-1242343"></a>

## UClass::SetUpRuntimeReplicationData::FComparePropertyOffsets::operator ()

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5666 · function

```
bool UClass::SetUpRuntimeReplicationData::FComparePropertyOffsets::operator ()(FProperty * A,FProperty * B) const
```

AST · строки 5666–5675

```
5669 Если (A->GetOffset_ForGC() == B->GetOffset_ForGC())
5671   Возвращает A->GetName() < B->GetName()
5674 Возвращает A->GetOffset_ForGC() < B->GetOffset_ForGC()
```

<a id="sym-1242344"></a>

## UClass::InternalCreateDefaultObjectWrapper

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5710 · function

```
void UClass::InternalCreateDefaultObjectWrapper() const
```

AST · строки 5710–5714

```
5712 Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(this, PackageAccessTrackingOps::NAME_CreateDefaultObject)
5713 Вызывает const_cast<UClass*>(this)->CreateDefaultObject()
```

<a id="sym-1242345"></a>

## UClass::InternalCreateImmutableDefaultObject

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5717 · function

```
void UClass::InternalCreateImmutableDefaultObject() const
```

AST · строки 5717–5751

```
5719 Объявляет — UObject* DefaultObject = GetDefaultObject();
5720 Вызывает checkf(DefaultObject, TEXT("Unable to create immutable default object because the default object couldn't be created for class %s"), *GetPathName())
5721 Вызывает checkf(ImmutableDefaultObject == nullptr, TEXT("Attempting to create another instance of mutable default object for %s"), *GetPathName())
5723 Объявляет — UObject* ImmutableDefault = nullptr;
5724 Объявляет — const bool bIsClassNative = HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic);
5726 Вызывает checkf(DefaultObject->GetClass() != DefaultObject->GetOuter(), TEXT("Attempting to create an immutable CDO on top of the original CDO"))
5727 Объявляет — FStaticConstructObjectParameters ConstructParams(DefaultObject->GetClass());
5728 Записывает в ConstructParams.Outer значение DefaultObject->GetClass()
5729 Записывает в ConstructParams.Name значение DefaultObject->GetFName()
5730 Записывает в ConstructParams.SetFlags значение RF_ClassDefaultObject | RF_ImmutableDefaultObject | RF_ArchetypeObject | RF_Transient
5731 Записывает в ImmutableDefault значение StaticConstructObject_Internal(ConstructParams)
5733 Если (!HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
5736   Вызывает check(DefaultObject->GetClass() != DefaultObject->GetOuter())
5737   Объявляет — FObjectDuplicationParameters DuplicationParameters(DefaultObject, DefaultObject->GetClass());
5738   Записывает в DuplicationParameters.DestName значение DefaultObject->GetFName()
5739   Записывает в DuplicationParameters.ApplyFlags значение RF_ArchetypeObject | RF_Transient
5740   Вызывает DuplicationParameters.DuplicationSeed.Add(DefaultObject, ImmutableDefault)
5741   Записывает в ImmutableDefault значение StaticDuplicateObjectEx(DuplicationParameters)
5743 Вызывает checkf(ImmutableDefault, TEXT("Unable to create immutable default object for %s"), *GetPathName())
5744 Вызывает ImmutableDefault->PostCDOContruct()
5745 Объявляет — FPermanentObjectPoolExtents PermanentPool;
5746 Если (GUObjectArray.IsDisregardForGC(this) || PermanentPool.Contains(this))
5748   Вызывает ImmutableDefault->AddToRoot()
5750 Записывает в const_cast<UClass*>(this)->ImmutableDefaultObject значение ImmutableDefault
```

<a id="sym-1242346"></a>

## UClass::SetDefaultObject

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5754 · function

```
void UClass::SetDefaultObject(UObject * InClassDefaultObject)
```

AST с фрагментами · строки 5754–5768

```
5756 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
5757 Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
5758   Если (InClassDefaultObject != ClassDefaultObject && ImmutableDefaultObject)
5760     Вызывает ImmutableDefaultObject->ClearFlags(RF_ClassDefaultObject | RF_ImmutableDefaultObject | RF_ArchetypeObject)
5761     Вызывает ImmutableDefaultObject->RemoveFromRoot()
5762     Вызывает ImmutableDefaultObject->Rename(*MakeUniqueObjectName(GetTransientPackage(), this).ToString(), GetTransientPackage(), REN_DoNotDirty | REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
5763     Записывает в ImmutableDefaultObject значение nullptr
5766 Записывает в ClassDefaultObject значение InClassDefaultObject
5767 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242347"></a>

## UClass::PostLoadDefaultObject

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5770 · function

```
void UClass::PostLoadDefaultObject(UObject * Object)
```

AST · строки 5770–5777

```
5772 Вызывает Object->PostLoad()
5773 Ветка препроцессора — #if UE_WITH_IMMUTABLE_CDO
5775   Вызывает GetImmutableDefaultObject()
```

<a id="sym-1242348"></a>

## UClass::IsSafeToSerializeToStructuredArchives

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5781 · function

```
bool UClass::IsSafeToSerializeToStructuredArchives(UClass * InClass)
```

AST · строки 5781–5792

```
5783 Цикл с условием — while (InClass)
5785   Если (!InClass->HasAnyClassFlags(CLASS_MatchedSerializers))
5787     Возвращает false
5789   Записывает в InClass значение InClass->GetSuperClass()
5791 Возвращает true
```

<a id="sym-1242349"></a>

## UClass::GetReinstancedClassPathName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5795 · function

```
FTopLevelAssetPath UClass::GetReinstancedClassPathName() const
```

AST · строки 5795–5803

```
5797 Если (HasAnyClassFlags(CLASS_NewerVersionExists))
5799   Возвращает GetReinstancedClassPathName_Impl()
5802 Возвращает nullptr
```

<a id="sym-1242350"></a>

## FStructBaseChain::~FStructBaseChain

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5808 · function

```
FStructBaseChain::~FStructBaseChain()
```

AST · строки 5808–5811

```
5810 Операция — delete [] StructBaseChainArray
```

<a id="sym-1242351"></a>

## FStructBaseChain::ReinitializeBaseChainArray

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5813 · function

```
void FStructBaseChain::ReinitializeBaseChainArray()
```

AST с фрагментами · строки 5813–5834

```
5815 Операция — delete [] StructBaseChainArray
5817 Объявляет — int32 Depth = 0;
5818 Перебор — for (UStruct* Ptr : static_cast<UStruct*>(this)->GetSuperStructIterator())
5820   Операция — ++Depth
5823 Объявляет — const FStructBaseChain** Bases = new const FStructBaseChain*[Depth]; { const FStructBaseChain** Base = Bases + Depth; for (UStruct* Ptr : static_cast<UStruct*>(this)->GetSuperStructIterator()) { *--Base = Ptr; } }
5832 Записывает в StructBaseChainArray значение Bases
5833 Записывает в NumStructBasesInChainMinusOne значение Depth - 1
```

<a id="sym-1242352"></a>

## UClass::SetSuperStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5838 · function

```
void UClass::SetSuperStruct(UStruct * NewSuperStruct)
```

AST · строки 5838–5853

```
5840 Вызывает UnhashObject(this)
5841 Вызывает ClearFunctionMapsCaches()
5842 Вызывает Super::SetSuperStruct(NewSuperStruct)
5844 Если (!GetSparseClassDataStruct())
5846   Если (UScriptStruct* SparseClassDataStructArchetype = GetSparseClassDataArchetypeStruct())
5848     Вызывает SetSparseClassDataStruct(SparseClassDataStructArchetype)
5852 Вызывает HashObject(this)
```

<a id="sym-1242353"></a>

## UClass::IsStructTrashed

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5855 · function

```
bool UClass::IsStructTrashed() const
```

AST с фрагментами · строки 5855–5860

```
5857 Фрагмент с неоднозначным синтаксисом — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Children == nullptr && ChildProperties == nullptr && ClassDefaultObject == nullptr; PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242354"></a>

## CalculatePropertyIndex

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5864 · function

```
int32 CalculatePropertyIndex(const UStruct * Struct,const FProperty * Property,int32 ArrayIndex)
```

AST · строки 5864–5880

```
5866 Вызывает checkf(Struct->IsChildOf(Property->GetOwnerStruct()), TEXT("Property %s in %s is not related to the provided type %s."), *Property->GetAuthoredName(), *Property->GetOwnerStruct()->GetPathName(), *Struct->GetPathName())
5870 Объявляет — const int32 IndexInOwner = Property->GetIndexInOwner();
5871 Вызывает checkf(IndexInOwner >= 0, TEXT("Property %s in %s does not have an index within its owner."), *Property->GetAuthoredName(), *Struct->GetPathName())
5875 Вызывает checkf(ArrayIndex < Property->ArrayDim, TEXT("Property %s in %s has out of range array index %d with capacity %d."), *Property->GetAuthoredName(), *Struct->GetPathName(), ArrayIndex, Property->ArrayDim)
5879 Возвращает IndexInOwner + ArrayIndex
```

<a id="sym-1242355"></a>

## FPropertyValueFlagsAnnotation::IsDefault

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5889 · function

```
bool FPropertyValueFlagsAnnotation::IsDefault() const
```

AST · строки 5889–5892

```
5891 Возвращает !Data.IsValid()
```

<a id="sym-1242356"></a>

## GetPropertyValueFlagsAnnotations

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5900 · function

```
UE_AUTORTFM_ALWAYS_OPEN FPropertyValueFlagsAnnotationStore & GetPropertyValueFlagsAnnotations()
```

Границы Ctags · строки 5900–5904

```
5902 Объявляет — static FPropertyValueFlagsAnnotationStore Annotations;
5903 Возвращает Annotations
```

<a id="sym-1242357"></a>

## GetPropertyValueFlagsAnnotations

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5906 · function

```
FPropertyValueFlagsAnnotationStore & GetPropertyValueFlagsAnnotations(EPropertyValueFlags Flags)
```

Границы Ctags · строки 5906–5918

```
5908 Выбор ветви — switch (Flags)
5910   Ветка default
5911     Вызывает checkNoEntry()
5912     Операция — [[fallthrough]];
5913   Ветка EPropertyValueFlags::Initialized
5914     Возвращает GetPropertyValueFlagsAnnotations<EPropertyValueFlags::Initialized>()
5915   Ветка EPropertyValueFlags::Serialized
5916     Возвращает GetPropertyValueFlagsAnnotations<EPropertyValueFlags::Serialized>()
```

<a id="sym-1242358"></a>

## UClass::ActivateTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5920 · function

```
bool UClass::ActivateTrackingPropertyValueFlag(EPropertyValueFlags Flags,void * Data) const
```

AST · строки 5920–5931

```
5922 Объявляет — UObjectBase* Object = static_cast<UObjectBase*>(Data);
5923 Объявляет — FPropertyValueFlagsAnnotationStore& Store = GetPropertyValueFlagsAnnotations(Flags);
5924 Объявляет — TSharedPtr<FPropertyValueFlagsAnnotationData> AnnotationData = Store.GetAnnotation(Object).Data;
5925 Если (!AnnotationData)
5927   Записывает в AnnotationData значение MakeShared<FPropertyValueFlagsAnnotationData>()
5928   Вызывает Store.AddAnnotation(Object, {AnnotationData})
5930 Возвращает true
```

<a id="sym-1242359"></a>

## UClass::IsTrackingPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5933 · function

```
bool UClass::IsTrackingPropertyValueFlag(EPropertyValueFlags Flags,const void * Data) const
```

AST · строки 5933–5937

```
5935 Объявляет — const UObjectBase* Object = static_cast<const UObjectBase*>(Data);
5936 Возвращает GetPropertyValueFlagsAnnotations(Flags).GetAnnotation(Object).Data.IsValid()
```

<a id="sym-1242360"></a>

## UClass::HasPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5939 · function

```
bool UClass::HasPropertyValueFlag(EPropertyValueFlags Flags,const void * Data,const FProperty * Property,int32 ArrayIndex) const
```

AST · строки 5939–5954

```
5941 Объявляет — const UObjectBase* Object = static_cast<const UObjectBase*>(Data);
5942 Если (TSharedPtr<FPropertyValueFlagsAnnotationData> AnnotationData = GetPropertyValueFlagsAnnotations(Flags).GetAnnotation(Object).Data)
5944   Объявляет — const int32 PropertyIndex = CalculatePropertyIndex(this, Property, ArrayIndex);
5945   Если (AnnotationData->FlagByIndex.IsValidIndex(PropertyIndex))
5947     Возвращает AnnotationData->FlagByIndex[PropertyIndex]
5950   Возвращает false
5953 Возвращает true
```

<a id="sym-1242361"></a>

## UClass::SetPropertyValueFlag

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5956 · function

```
void UClass::SetPropertyValueFlag(EPropertyValueFlags Flags,bool bValue,void * Data,const FProperty * Property,int32 ArrayIndex) const
```

AST · строки 5956–5971

```
5958 Объявляет — UObjectBase* Object = static_cast<UObjectBase*>(Data);
5959 Если (TSharedPtr<FPropertyValueFlagsAnnotationData> AnnotationData = GetPropertyValueFlagsAnnotations(Flags).GetAnnotation(Object).Data)
5961   Объявляет — const int32 PropertyIndex = CalculatePropertyIndex(this, Property, ArrayIndex);
5962   Если (AnnotationData->FlagByIndex.Num() <= PropertyIndex)
5964     Вызывает checkf(PropertyIndex < TotalFieldCount, TEXT("Property %s in %s has out of range index %d with capacity for %d."), *Property->GetAuthoredName(), *GetPathName(), PropertyIndex, TotalFieldCount)
5967     Вызывает AnnotationData->FlagByIndex.SetNum(TotalFieldCount, /*bValue*/ false)
5969   Записывает в AnnotationData->FlagByIndex[PropertyIndex] значение bValue
```

<a id="sym-1242362"></a>

## UClass::ResetPropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5973 · function

```
void UClass::ResetPropertyValueFlags(EPropertyValueFlags Flags,void * Data) const
```

AST · строки 5973–5980

```
5975 Объявляет — UObjectBase* Object = static_cast<UObjectBase*>(Data);
5976 Если (TSharedPtr<FPropertyValueFlagsAnnotationData> AnnotationData = GetPropertyValueFlagsAnnotations(Flags).GetAnnotation(Object).Data)
5978   Вызывает AnnotationData->FlagByIndex.SetRange(0, AnnotationData->FlagByIndex.Num(), /*bValue*/ false)
```

<a id="sym-1242363"></a>

## UClass::SerializePropertyValueFlags

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 5982 · function

```
void UClass::SerializePropertyValueFlags(EPropertyValueFlags Flags,void * Data,FStructuredArchiveRecord Record,FArchiveFieldName Name) const
```

AST · строки 5982–5996

```
5984 Объявляет — UObjectBase* Object = static_cast<UObjectBase*>(Data);
5985 Объявляет — FPropertyValueFlagsAnnotationStore& Store = GetPropertyValueFlagsAnnotations(Flags);
5986 Объявляет — TSharedPtr<FPropertyValueFlagsAnnotationData> AnnotationData = Store.GetAnnotation(Object).Data;
5987 Если (TOptional<FStructuredArchiveSlot> Slot = Record.TryEnterField(Name, AnnotationData.IsValid()))
5989   Если (!AnnotationData)
5991     Записывает в AnnotationData значение MakeShared<FPropertyValueFlagsAnnotationData>()
5992     Вызывает Store.AddAnnotation(Object, {AnnotationData})
5994   Операция — *Slot << AnnotationData->FlagByIndex
```

<a id="sym-1242364"></a>

## UClass::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6000 · function

```
void UClass::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 6000–6273

```
6002 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ( Ar.IsLoading() || (Ar.IsModifyingWeakAndStrongReferences() && !Ar.IsSaving()) )
6007 Вызывает UnhashObject(this)
6010 Вызывает Super::Serialize( Ar )
6012 Если ( Ar.IsLoading() || (Ar.IsModifyingWeakAndStrongReferences() && !Ar.IsSaving()) )
6014   Вызывает HashObject(this)
6017 Вызывает Ar.ThisContainsCode()
6022 Объявляет — FUClassFuncScopeWriteLock ScopeLock(FuncMapLock);
6023 Операция — Ar << FuncMap
6027 Если (Ar.IsSaving())
6029   Объявляет — uint32 SavedClassFlags = ClassFlags;
6030   Обновляет SavedClassFlags операцией &= с ~CLASS_ShouldNeverBeLoaded
6031   Операция — Ar << SavedClassFlags
6033 Иначе
6033   Если (Ar.IsLoading())
6035     Операция — Ar << (uint32&)ClassFlags
6036     Обновляет ClassFlags операцией &= с ~CLASS_ShouldNeverBeLoaded
6038     Вызывает checkf(!HasAnyClassFlags(CLASS_Native), TEXT("Class %s loaded with CLASS_Native....we should not be loading any native classes."), *GetFullName())
6039     Вызывает checkf(!HasAnyClassFlags(CLASS_Intrinsic), TEXT("Class %s loaded with CLASS_Intrinsic....we should not be loading any intrinsic classes."), *GetFullName())
6041   Иначе
6043     Операция — Ar << (uint32&)ClassFlags
6045 Если (Ar.UEVer() < VER_UE4_CLASS_NOTPLACEABLE_ADDED)
6048   Обновляет ClassFlags операцией ^= с CLASS_NotPlaceable
6051   Если (ensure(HasAnyClassFlags(CLASS_NotPlaceable) || !GetSuperClass()->HasAnyClassFlags(CLASS_NotPlaceable)))
6055   Иначе
6058     Обновляет ClassFlags операцией |= с CLASS_NotPlaceable
6063 Операция — Ar << ClassWithin
6064 Операция — Ar << ClassConfigName
6066 Объявляет — int32 NumInterfaces = 0;
6067 Объявляет — int64 InterfacesStart = 0L;
6068 Если (Ar.IsLoading())
6071   Вызывает Interfaces.Empty()
6074   Если (Ar.UEVer() < VER_UE4_UCLASS_SERIALIZE_INTERFACES_AFTER_LINKING && !GIsDuplicatingClassForReinstancing)
6077     Записывает в InterfacesStart значение Ar.Tell()
6080     Операция — Ar << NumInterfaces
6083     Операция — struct FSerializedInterfaceReference { FPackageIndex Class; int32 PointerOffset; bool bImplementedByK2; }
6089     Вызывает Ar.Seek(InterfacesStart + sizeof(NumInterfaces) + NumInterfaces * sizeof(FSerializedInterfaceReference))
6093 Если (!Ar.IsIgnoringClassGeneratedByRef())
6095   Ветка препроцессора — #if !WITH_EDITORONLY_DATA
6097     Объявляет — UObject* ClassGeneratedBy = nullptr;
6099   Операция — Ar << ClassGeneratedBy
6102 Если (Ar.IsLoading() && !(Ar.GetPortFlags() & PPF_Duplicate))
6104   Вызывает Link(Ar, true)
6107 Если (Ar.IsLoading())
6110   Объявляет — int64 CurrentOffset = Ar.Tell();
6113   Если (Ar.UEVer() < VER_UE4_UCLASS_SERIALIZE_INTERFACES_AFTER_LINKING && !GIsDuplicatingClassForReinstancing)
6115     Вызывает Ar.Seek(InterfacesStart)
6119   Объявляет — TArray<FImplementedInterface> SerializedInterfaces;
6120   Операция — Ar << SerializedInterfaces
6123   Если (Interfaces.Num() == 0 && SerializedInterfaces.Num() > 0)
6125     Записывает в Interfaces значение SerializedInterfaces
6129   Если (Ar.UEVer() < VER_UE4_UCLASS_SERIALIZE_INTERFACES_AFTER_LINKING && !GIsDuplicatingClassForReinstancing)
6131     Вызывает Ar.Seek(CurrentOffset)
6134 Иначе
6136   Операция — Ar << Interfaces
6139 Объявляет — bool bDeprecatedForceScriptOrder = false;
6140 Операция — Ar << bDeprecatedForceScriptOrder
6142 Объявляет — FName Dummy = NAME_None;
6143 Операция — Ar << Dummy
6145 Если (Ar.UEVer() >= VER_UE4_ADD_COOKED_TO_UCLASS)
6147   Если (Ar.IsSaving())
6149     Объявляет — bool bCookedAsBool = bCooked || Ar.IsCooking();
6150     Операция — Ar << bCookedAsBool
6152   Если (Ar.IsLoading())
6154     Объявляет — bool bCookedAsBool = false;
6155     Операция — Ar << bCookedAsBool
6156     Записывает в bCooked значение bCookedAsBool
6163 Вызывает Ar.StartSerializingDefaults()
6165 Если ( Ar.IsLoading() )
6167   Вызывает check((Ar.GetPortFlags() & PPF_Duplicate) || (GetStructureSize() >= sizeof(UObject)))
6168   Вызывает check(!GetSuperClass() || !GetSuperClass()->HasAnyFlags(RF_NeedLoad))
6173   Объявляет — UObject* const OldCDO = ClassDefaultObject;
6182   Объявляет — UObject* PerspectiveNewCDO = NULL;
6183   Операция — Ar << PerspectiveNewCDO
6191   Если (ClassDefaultObject == OldCDO)
6193     Записывает в ClassDefaultObject значение PerspectiveNewCDO
6199   Иначе
6199     Если (PerspectiveNewCDO != ClassDefaultObject)
6201       Вызывает UE_LOGF(LogClass, Log, "CDO was changed while class serialization.\n\tOld: '%ls'\n\tSerialized: '%ls'\n\tActual: '%ls'" , OldCDO ? *OldCDO->GetFullName() : TEXT("NULL") , PerspectiveNewCDO ? *PerspectiveNewCDO->GetFullName() : TEXT("NULL") , ClassDefaultObject ? *ClassDefaultObject->GetFullName() : TEXT("NULL"))
6206   Записывает в ClassUnique значение 0
6208 Иначе
6210   Вызывает check(!ClassDefaultObject || GetDefaultsCount()==GetPropertiesSize())
6219   Если ( !Ar.IsIgnoringArchetypeRef() )
6221     Операция — Ar << ClassDefaultObject
6223   Иначе
6223     Если ( (ClassDefaultObject != nullptr && !Ar.HasAnyPortFlags(PPF_DuplicateForPIE|PPF_Duplicate)) || ClassDefaultObject != nullptr )
6225       Вызывает ClassDefaultObject->Serialize(Ar)
6229 Если (!Ar.IsLoading() && !Ar.IsSaving())
6231   Операция — Ar << SparseClassDataStruct
6233   Если (SparseClassDataStruct && SparseClassData)
6235     Вызывает SerializeSparseClassData(FStructuredArchiveFromArchive(Ar).GetSlot())
6240 Вызывает Ar.StopSerializingDefaults()
6242 Если ( Ar.IsLoading() )
6244   Если (ClassDefaultObject == nullptr)
6246     Вызывает check(GConfig)
6247     Если (Ar.IsLoadingFromCookedPackage())
6249       Записывает в ClassDefaultObject значение GetDefaultObject()
6253     Иначе
6253       Если ( !Ar.HasAnyPortFlags(PPF_DuplicateForPIE|PPF_Duplicate) )
6255         Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
6257           Объявляет — const FLinkerLoad* LinkerLoad = Cast<FLinkerLoad>(Ar.GetLinker());
6258           Объявляет — const bool bHasDeferredCDOSerialization = HasAnyClassFlags(CLASS_CompiledFromBlueprint) && GetClass()->HasAnyClassFlags(CLASS_NeedsDeferredDependencyLoading) && LinkerLoad && LinkerLoad->IsBlueprintFinalizationPending();
6261           Если (!bHasDeferredCDOSerialization)
6261             Операция — 
6264         Вызывает UE_LOGF(LogClass, Error, "CDO for class %ls did not load!", *GetPathName())
6265         Вызывает ensure(ClassDefaultObject != nullptr)
6266         Записывает в ClassDefaultObject значение GetDefaultObject()
6267         Вызывает Ar.ForceBlueprintFinalization()
6272 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1242365"></a>

## UClass::ImplementsInterface

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6275 · function

```
bool UClass::ImplementsInterface(const class UClass * SomeInterface) const
```

AST · строки 6275–6294

```
6277 Если (SomeInterface != NULL && SomeInterface->HasAnyClassFlags(CLASS_Interface) && SomeInterface != UInterface::StaticClass())
6279   Цикл — for (const UClass* CurrentClass = this; CurrentClass; CurrentClass = CurrentClass->GetSuperClass())
6282     Цикл — for (TArray<FImplementedInterface>::TConstIterator It(CurrentClass->Interfaces); It; ++It)
6284       Объявляет — const UClass* InterfaceClass = It->Class;
6285       Если (InterfaceClass && InterfaceClass->IsChildOf(SomeInterface))
6287         Возвращает true
6293 Возвращает false
```

<a id="sym-1242366"></a>

## UClass::SerializeDefaultObject

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6300 · function

```
void UClass::SerializeDefaultObject(UObject * Object,FStructuredArchive::FSlot Slot)
```

AST · строки 6300–6337

```
6302 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
6303 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
6305 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6306   Если (SerializeContext->SerializedObject == Object)
6308     Записывает в SerializeContext->SerializedObjectScriptStartOffset значение UnderlyingArchive.Tell()
6311 Вызывает UnderlyingArchive.MarkScriptSerializationStart(Object)
6312 Вызывает UnderlyingArchive.StartSerializingDefaults()
6314 Если ( ((UnderlyingArchive.IsLoading() || UnderlyingArchive.IsSaving()) && !UnderlyingArchive.WantBinaryPropertySerialization()) )
6319   Вызывает SerializeTaggedProperties(Slot, (uint8*)Object, GetSuperClass(), (uint8*)Object->GetArchetype())
6321 Иначе
6321   Если (UnderlyingArchive.GetPortFlags() != 0 )
6323     Вызывает SerializeBinEx(Slot, Object, Object->GetArchetype(), GetSuperClass() )
6325   Иначе
6327     Вызывает SerializeBin(Slot, Object)
6329 Вызывает UnderlyingArchive.StopSerializingDefaults()
6330 Вызывает UnderlyingArchive.MarkScriptSerializationEnd(Object)
6331 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6332   Если (SerializeContext->SerializedObject == Object)
6334     Записывает в SerializeContext->SerializedObjectScriptEndOffset значение UnderlyingArchive.Tell()
```

<a id="sym-1242367"></a>

## UClass::SerializeSparseClassData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6339 · function

```
void UClass::SerializeSparseClassData(FStructuredArchive::FSlot Slot)
```

AST · строки 6339–6374

```
6341 Если (!SparseClassDataStruct)
6343   Вызывает Slot.EnterRecord()
6344   Завершает вызов без значения
6348 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
6351 Если (SparseClassDataStruct->HasAnyFlags(RF_NeedLoad))
6353   Вызывает UnderlyingArchive.Preload(SparseClassDataStruct)
6357 Вызывает GetOrCreateSparseClassData()
6359 Если (((UnderlyingArchive.IsLoading() || UnderlyingArchive.IsSaving()) && !UnderlyingArchive.WantBinaryPropertySerialization()))
6364   Вызывает SparseClassDataStruct->SerializeItem(Slot, SparseClassData, GetArchetypeForSparseClassData())
6366 Иначе
6366   Если (UnderlyingArchive.GetPortFlags() != 0)
6368     Вызывает SparseClassDataStruct->SerializeBinEx(Slot, SparseClassData, GetArchetypeForSparseClassData(), GetSparseClassDataArchetypeStruct())
6370   Иначе
6372     Вызывает SparseClassDataStruct->SerializeBin(Slot, SparseClassData)
```

<a id="sym-1242368"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6377 · function

```
FArchive & operator <<(FArchive & Ar,FImplementedInterface & A)
```

Границы Ctags · строки 6377–6384

```
6379 Операция — Ar << A.Class
6380 Операция — Ar << A.PointerOffset
6381 Операция — Ar << A.bImplementedByK2
6383 Возвращает Ar
```

<a id="sym-1242369"></a>

## UClass::GetArchetypeForSparseClassData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6386 · function

```
const void * UClass::GetArchetypeForSparseClassData(EGetSparseClassDataMethod GetMethod) const
```

AST · строки 6386–6390

```
6388 Объявляет — UClass* SuperClass = GetSuperClass();
6389 Возвращает SuperClass ? SuperClass->GetSparseClassData(GetMethod) : nullptr
```

<a id="sym-1242370"></a>

## UClass::GetSparseClassDataArchetypeStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6392 · function

```
UScriptStruct * UClass::GetSparseClassDataArchetypeStruct() const
```

AST · строки 6392–6396

```
6394 Объявляет — UClass* SuperClass = GetSuperClass();
6395 Возвращает SuperClass ? SuperClass->GetSparseClassDataStruct() : nullptr
```

<a id="sym-1242371"></a>

## UClass::GetArchetypeForCDO

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6398 · function

```
UObject * UClass::GetArchetypeForCDO() const
```

AST · строки 6398–6402

```
6400 Объявляет — UClass* SuperClass = GetSuperClass();
6401 Возвращает SuperClass ? SuperClass->GetDefaultObject() : nullptr
```

<a id="sym-1242372"></a>

## UClass::PurgeClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6404 · function

```
void UClass::PurgeClass(bool bRecompilingOnLoad)
```

AST с фрагментами · строки 6404–6488

```
6406 Записывает в ClassConstructor значение nullptr
6407 Записывает в ClassVTableHelperCtorCaller значение nullptr
6408 Записывает в ClassFlags значение CLASS_None
6409 Записывает в ClassCastFlags значение CASTCLASS_None
6410 Записывает в ClassUnique значение 0
6411 Вызывает ClassReps.Empty()
6412 Вызывает NetFields.Empty()
6414 Ветка препроцессора — #if WITH_EDITOR
6415   Если (!bRecompilingOnLoad)
6418     Вызывает RemoveMetaData("HideCategories")
6419     Вызывает RemoveMetaData("ShowCategories")
6420     Вызывает RemoveMetaData("HideFunctions")
6421     Вызывает RemoveMetaData("AutoExpandCategories")
6422     Вызывает RemoveMetaData("AutoCollapseCategories")
6423     Вызывает RemoveMetaData("PrioritizeCategories")
6424     Вызывает RemoveMetaData("ClassGroupNames")
6428 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ClassDefaultObject = nullptr;
6430 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Interfaces.Empty();
6433 Вызывает NativeFunctionLookupTable.Empty()
6434 Вызывает SetSuperStruct(nullptr)
6435 Записывает в Children значение nullptr
6436 Вызывает Script.Empty()
6437 Записывает в MinAlignment значение 0
6438 Записывает в RefLink значение nullptr
6439 Записывает в PropertyLink значение nullptr
6440 Записывает в DestructorLink значение nullptr
6441 Вызывает CppClassStaticFunctions.Reset()
6442 Записывает в Partials значение nullptr
6443 Вызывает ScriptAndPropertyObjectReferences.Empty()
6444 Вызывает DeleteUnresolvedScriptProperties()
6447 Объявляет — FUClassFuncScopeWriteLock ScopeLock(FuncMapLock);
6448 Вызывает FuncMap.Empty()
6450 Вызывает ClearFunctionMapsCaches()
6451 Записывает в PropertyLink значение nullptr
6453 Ветка препроцессора — #if WITH_EDITORONLY_DATA
6455   Перебор — for (UPropertyWrapper* Wrapper : PropertyWrappers)
6457     Вызывает Wrapper->SetProperty(nullptr)
6459   Вызывает PropertyWrappers.Empty()
6465   Объявляет — FField* LastField = ChildProperties;
6466   Если (LastField)
6468     Цикл с условием — while (LastField->Next)
6470       Записывает в LastField значение LastField->Next
6472     Вызывает check(LastField->Next == nullptr)
6473     Записывает в LastField->Next значение PropertiesPendingDestruction
6474     Записывает в PropertiesPendingDestruction значение ChildProperties
6475     Записывает в ChildProperties значение nullptr
6478   Записывает в FieldPathSerialNumber значение GetNextFieldPathSerialNumber()
6479   Записывает в bHasAssetRegistrySearchableProperties значение false
6480   Ветка препроцессора — #else
6483     Вызывает DestroyPropertyLinkedList(ChildProperties)
6487 Вызывает DestroyUnversionedSchema(this)
```

<a id="sym-1242373"></a>

## UClass::DestroyPropertiesPendingDestruction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6491 · function

```
void UClass::DestroyPropertiesPendingDestruction()
```

Передаёт управление DestroyPropertyLinkedList с аргументами PropertiesPendingDestruction. Сам вызов записан как отдельная инструкция.

AST · строки 6491–6494

```
6493 Вызывает DestroyPropertyLinkedList(PropertiesPendingDestruction)
```

<a id="sym-1242374"></a>

## UClass::FindCommonBase

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6497 · function

```
UClass * UClass::FindCommonBase(UClass * InClassA,UClass * InClassB)
```

AST · строки 6497–6509

```
6499 Вызывает check(InClassA)
6500 Объявляет — UClass* CommonClass = InClassA;
6501 Цикл с условием — while (InClassB && !InClassB->IsChildOf(CommonClass))
6503   Записывает в CommonClass значение CommonClass->GetSuperClass()
6505   Если ( !CommonClass )
6506     Выходит из ближайшего цикла или switch — break;
6508 Возвращает CommonClass
```

<a id="sym-1242375"></a>

## UClass::FindCommonBase

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6511 · function

```
UClass * UClass::FindCommonBase(const TArray<UClass * > & InClasses)
```

AST · строки 6511–6523

```
6513 Вызывает check(InClasses.Num() > 0)
6514 Объявляет — auto ClassIter = InClasses.CreateConstIterator();
6515 Объявляет — UClass* CommonClass = *ClassIter;
6516 Операция — ClassIter++
6518 Цикл — for (; ClassIter; ++ClassIter)
6520   Записывает в CommonClass значение UClass::FindCommonBase(CommonClass, *ClassIter)
6522 Возвращает CommonClass
```

<a id="sym-1242376"></a>

## UClass::IsFunctionImplementedInScript

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6525 · function

```
bool UClass::IsFunctionImplementedInScript(FName InFunctionName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 6525–6529

```
6528 Возвращает false
```

<a id="sym-1242377"></a>

## UClass::HasProperty

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6531 · function

```
bool UClass::HasProperty(const FProperty * InProperty) const
```

AST · строки 6531–6543

```
6533 Если (InProperty->GetOwner<UObject>())
6535   Объявляет — UClass* PropertiesClass = InProperty->GetOwner<UClass>();
6536   Если (PropertiesClass)
6538     Возвращает IsChildOf(PropertiesClass)
6542 Возвращает false
```

<a id="sym-1242378"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6553 · function

```
UClass::UClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6553–6575

```
6554 Инициализирует — : UStruct( ObjectInitializer ) , ClassUnique(0) , bCooked(false) , bLayoutChanging(false) , ClassFlags(CLASS_None) , ClassCastFlags(CASTCLASS_None) , ClassWithin( UObject::StaticClass() ) #if WITH_EDITORONLY_DATA , ClassGeneratedBy(nullptr) , PropertiesPendingDestruction(nullptr) #endif PRAGMA_DISABLE_DEPRECATION_WARNINGS , ClassDefaultObject(nullptr) PRAGMA_ENABLE_DEPRECATION_WARNINGS , SparseClassData(nullptr) , SparseClassDataStruct(nullptr)
6573 Вызывает SetCppTypeInfoStatic(&DefaultCppClassTypeInfoStatic)
6574 Вызывает TRACE_LOADTIME_CLASS_INFO(this, GetFName())
```

<a id="sym-1242379"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6580 · function

```
UClass::UClass(const FObjectInitializer & ObjectInitializer,UClass * InBaseClass)
```

AST · строки 6580–6620

```
6581 Инициализирует — : UStruct(ObjectInitializer, InBaseClass) , ClassUnique(0) , bCooked(false) , bLayoutChanging(false) , ClassFlags(CLASS_None) , ClassCastFlags(CASTCLASS_None) , ClassWithin(UObject::StaticClass()) #if WITH_EDITORONLY_DATA , ClassGeneratedBy(nullptr) , PropertiesPendingDestruction(nullptr) #endif PRAGMA_DISABLE_DEPRECATION_WARNINGS , ClassDefaultObject(nullptr) PRAGMA_ENABLE_DEPRECATION_WARNINGS , SparseClassData(nullptr) , SparseClassDataStruct(nullptr)
6600 Вызывает SetCppTypeInfoStatic(&DefaultCppClassTypeInfoStatic)
6602 Объявляет — UClass* ParentClass = GetSuperClass();
6603 Если (ParentClass)
6605   Записывает в ClassWithin значение ParentClass->ClassWithin
6606   Вызывает Bind()
6610   Если (IsNative())
6612     Записывает в ClassConfigName значение StaticConfigName()
6614   Иначе
6617     Записывает в ClassConfigName значение ParentClass->ClassConfigName
```

<a id="sym-1242380"></a>

## UClass::UClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6625 · function

```
UClass::UClass(EStaticConstructor,FName InName,uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,EObjectFlags InFlags,ClassConstructorType InClassConstructor,ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions)
```

AST · строки 6625–6664

```
6639 Инициализирует — : UStruct ( EC_StaticConstructor, InSize, InAlignment, InFlags ) , ClassConstructor ( InClassConstructor ) , ClassVTableHelperCtorCaller(InClassVTableHelperCtorCaller) , CppClassStaticFunctions(MoveTemp(InCppClassStaticFunctions)) , ClassUnique ( 0 ) , bCooked ( false ) , bLayoutChanging ( false ) , ClassFlags ( InClassFlags | CLASS_Native ) , ClassCastFlags ( InClassCastFlags ) , ClassWithin ( nullptr ) #if WITH_EDITORONLY_DATA , ClassGeneratedBy ( nullptr ) , PropertiesPendingDestruction( nullptr ) #endif , ClassConfigName (InConfigName) , NetFields () PRAGMA_DISABLE_DEPRECATION_WARNINGS , ClassDefaultObject ( nullptr ) PRAGMA_ENABLE_DEPRECATION_WARNINGS , SparseClassData ( nullptr ) , SparseClassDataStruct ( nullptr )
6663 Вызывает SetCppTypeInfoStatic(&DefaultCppClassTypeInfoStatic)
```

<a id="sym-1242381"></a>

## UClass::~UClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6666 · function

```
UClass::~UClass()
```

AST · строки 6666–6670

```
6668 Вызывает DestructItem(&Interfaces)
6669 Вызывает DestructItem(&NativeFunctionLookupTable)
```

<a id="sym-1242382"></a>

## UClass::CreateSparseClassData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6672 · function

```
void * UClass::CreateSparseClassData()
```

AST · строки 6672–6714

```
6674 Вызывает check(SparseClassData == nullptr)
6676 Если (SparseClassDataStruct)
6678   Записывает в SparseClassData значение FMemory::Malloc(SparseClassDataStruct->GetStructureSize(), SparseClassDataStruct->GetMinAlignment())
6679   Вызывает SparseClassDataStruct->InitializeStruct(SparseClassData)
6681 Если (SparseClassData)
6684   Объявляет — const void* SparseArchetypeData = GetArchetypeForSparseClassData();
6685   Объявляет — UScriptStruct* SparseClassDataArchetypeStruct = GetSparseClassDataArchetypeStruct();
6687   Если (SparseArchetypeData)
6693     Если (SparseClassDataStruct->IsChildOf(SparseClassDataArchetypeStruct))
6695       Вызывает SparseClassDataArchetypeStruct->CopyScriptStruct(SparseClassData, SparseArchetypeData)
6697     Иначе
6697       Если (SparseClassDataArchetypeStruct->IsChildOf(SparseClassDataStruct))
6699         Вызывает SparseClassDataStruct->CopyScriptStruct(SparseClassData, SparseArchetypeData)
6701       Иначе
6703         Вызывает UE_LOGF(LogClass, Warning, "SparseClassData %ls for class %ls archetype is of unrelated type %ls", *SparseClassDataStruct->GetPathName(), *GetPathName(), *SparseClassDataArchetypeStruct->GetPathName())
6710   Вызывает FCoreUObjectDelegates::OnPostInitSparseClassData.Broadcast(this, SparseClassDataStruct, SparseClassData)
6713 Возвращает SparseClassData
```

<a id="sym-1242383"></a>

## UClass::CleanupSparseClassData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6716 · function

```
void UClass::CleanupSparseClassData()
```

AST · строки 6716–6724

```
6718 Если (SparseClassData)
6720   Вызывает SparseClassDataStruct->DestroyStruct(SparseClassData)
6721   Вызывает FMemory::Free(SparseClassData)
6722   Записывает в SparseClassData значение nullptr
```

<a id="sym-1242384"></a>

## UClass::GetSparseClassData

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6726 · function

```
const void * UClass::GetSparseClassData(const EGetSparseClassDataMethod GetMethod)
```

AST · строки 6726–6757

```
6728 Если (SparseClassData)
6730   Возвращает SparseClassData
6733 Выбор ветви — switch (GetMethod)
6735   Ветка EGetSparseClassDataMethod::CreateIfNull
6736     Возвращает CreateSparseClassData()
6738   Ветка EGetSparseClassDataMethod::ArchetypeIfNull
6740     Возвращает SparseClassDataStruct == GetSparseClassDataArchetypeStruct() ? GetArchetypeForSparseClassData(GetMethod) : CreateSparseClassData()
6744   Ветка EGetSparseClassDataMethod::DeferIfNull
6746     Возвращает SparseClassDataStruct == GetSparseClassDataArchetypeStruct() ? GetArchetypeForSparseClassData(GetMethod) : nullptr
6750   Ветка EGetSparseClassDataMethod::ReturnIfNull
6751     Возвращает nullptr
6753   Ветка default
6754     Вызывает checkNoEntry()
6755     Возвращает nullptr
```

<a id="sym-1242385"></a>

## UClass::GetSparseClassDataStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6759 · function

```
UScriptStruct * UClass::GetSparseClassDataStruct() const
```

AST · строки 6759–6763

```
6762 Возвращает SparseClassDataStruct
```

<a id="sym-1242386"></a>

## UClass::SetSparseClassDataStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6765 · function

```
void UClass::SetSparseClassDataStruct(UScriptStruct * InSparseClassDataStruct)
```

AST · строки 6765–6797

```
6767 Если (SparseClassDataStruct != InSparseClassDataStruct)
6770   Если (SparseClassDataStruct)
6778     Объявляет — TArray<UClass*> SubClasses;
6779     Вызывает GetDerivedClasses(this, SubClasses, true /* bRecursive */)
6780     Перебор — for (UClass* SubClass : SubClasses)
6782       Объявляет — UScriptStruct* SubClassSparseClassDataStruct = SubClass->GetSparseClassDataStruct();
6783       Если (SubClassSparseClassDataStruct && SubClassSparseClassDataStruct->GetSuperStruct() == SparseClassDataStruct)
6787         Вызывает SubClass->CleanupSparseClassData()
6788         Вызывает SubClassSparseClassDataStruct->SetSuperStruct(InSparseClassDataStruct)
6793   Вызывает CleanupSparseClassData()
6795   Записывает в SparseClassDataStruct значение InSparseClassDataStruct
```

<a id="sym-1242387"></a>

## UClass::ClearSparseClassDataStruct

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6799 · function

```
void UClass::ClearSparseClassDataStruct(bool bInRecomplingOnLoad)
```

AST · строки 6799–6806

```
6801 Если (SparseClassDataStruct != nullptr)
6803   Вызывает CleanupSparseClassData()
6804   Записывает в SparseClassDataStruct значение nullptr
```

<a id="sym-1242388"></a>

## UClass::HotReloadPrivateStaticClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6811 · function

```
bool UClass::HotReloadPrivateStaticClass(uint32 InSize,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,ClassConstructorType InClassConstructor,ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,class UClass * TClass_Super_StaticClass,class UClass * TClass_WithinClass_StaticClass)
```

AST · строки 6811–6924

```
6823 Если (InSize != PropertiesSize)
6825   Вызывает UClass::GetDefaultPropertiesFeedbackContext().Logf(ELogVerbosity::Warning, TEXT("Property size mismatch. Will not update class %s (was %d, new %d)."), *GetName(), PropertiesSize, InSize)
6826   Возвращает false
6829 Объявляет — UObject* CDO = GetDefaultObject();
6830 Объявляет — void* OldVTable = *(void**)CDO;
6836 Объявляет — ClassConstructorType OldClassConstructor = ClassConstructor;
6837 Записывает в ClassConstructor значение InClassConstructor
6838 Записывает в ClassVTableHelperCtorCaller значение InClassVTableHelperCtorCaller
6839 Записывает в CppClassStaticFunctions значение InCppClassStaticFunctions
6853 Вызывает UE_LOGF(LogClass, Verbose, "Attempting to change VTable for class %ls.",*GetName())
6854 Записывает в ClassWithin значение UPackage::StaticClass()
6856 Объявляет — static struct FUseVTableConstructorsCache { FUseVTableConstructorsCache() { bUseVTableConstructors = false; GConfig->GetBool(TEXT("Core.System"), TEXT("UseVTableConstructors"), bUseVTableConstructors, GEngineIni); } bool bUseVTableConstructors; } UseVTableConstructorsCache;
6867 Объявляет — UObject* TempObjectForVTable = nullptr;
6869 Объявляет — TGuardValue<bool> Guard(GIsRetrievingVTablePtr, true);
6872 Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
6873 Объявляет — TScopeCounter<int32> InConstructor(ThreadContext.IsInConstructor);
6875 Объявляет — FVTableHelper Helper;
6876 Записывает в TempObjectForVTable значение ClassVTableHelperCtorCaller(Helper)
6877 Вызывает TempObjectForVTable->AtomicallyClearInternalFlags(EInternalObjectFlags::PendingConstruction)
6880 Если ( !TempObjectForVTable->IsRooted() )
6882   Вызывает TempObjectForVTable->MarkAsGarbage()
6884 Иначе
6886   Вызывает UE_LOGF(LogClass, Warning, "Reload:  Was not expecting temporary object '%ls' for class '%ls' to become rooted during construction.  This object cannot be marked pending kill.", *TempObjectForVTable->GetFName().ToString(), *this->GetName() )
6889 Записывает в ClassWithin значение TClass_WithinClass_StaticClass
6891 Объявляет — void* NewVTable = *(void**)TempObjectForVTable;
6892 Если (NewVTable != OldVTable)
6894   Объявляет — int32 Count = 0;
6895   Объявляет — int32 CountClass = 0;
6896   Цикл — for ( FRawObjectIterator It; It; ++It )
6898     Объявляет — UObject* Target = static_cast<UObject*>(It->GetObject());
6899     Если (OldVTable == *(void**)Target)
6901       Записывает в *(void**)Target значение NewVTable
6902       Операция — Count++
6904     Иначе
6904       Если (dynamic_cast<UClass*>(Target))
6906         Объявляет — UClass *Class = CastChecked<UClass>(Target);
6907         Если (Class->ClassConstructor == OldClassConstructor)
6909           Записывает в Class->ClassConstructor значение ClassConstructor
6910           Записывает в Class->ClassVTableHelperCtorCaller значение ClassVTableHelperCtorCaller
6911           Записывает в Class->CppClassStaticFunctions значение InCppClassStaticFunctions
6912           Операция — CountClass++
6916   Вызывает UE_LOGF(LogClass, Verbose, "Updated the vtable for %d live objects and %d blueprint classes.  %016llx -> %016llx", Count, CountClass, PTRINT(OldVTable), PTRINT(NewVTable))
6918 Иначе
6920   Вызывает UE_LOGF(LogClass, Error, "VTable for class %ls did not change?",*GetName())
6923 Возвращает true
```

<a id="sym-1242389"></a>

## UClass::HotReloadPrivateStaticClass::FUseVTableConstructorsCache::FUseVTableConstructorsCache

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6858 · function

```
UClass::HotReloadPrivateStaticClass::FUseVTableConstructorsCache::FUseVTableConstructorsCache()
```

AST · строки 6858–6862

```
6860 Записывает в bUseVTableConstructors значение false
6861 Вызывает GConfig->GetBool(TEXT("Core.System"), TEXT("UseVTableConstructors"), bUseVTableConstructors, GEngineIni)
```

<a id="sym-1242390"></a>

## UClass::ReplaceNativeFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6926 · function

```
bool UClass::ReplaceNativeFunction(FName InFName,FNativeFuncPtr InPointer,bool bAddToFunctionRemapTable)
```

AST · строки 6926–6943

```
6929 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < NativeFunctionLookupTable.Num(); ++FunctionIndex)
6931   Объявляет — FNativeFunctionLookup& NativeFunctionLookup = NativeFunctionLookupTable[FunctionIndex];
6932   Если (NativeFunctionLookup.Name == InFName)
6934     Если (bAddToFunctionRemapTable)
6936       Вызывает ReloadNotifyFunctionRemap(InPointer, NativeFunctionLookup.Pointer)
6938     Записывает в NativeFunctionLookup.Pointer значение InPointer
6939     Возвращает true
6942 Возвращает false
```

<a id="sym-1242391"></a>

## UClass::GetAuthoritativeClass

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6947 · function

```
UClass * UClass::GetAuthoritativeClass()
```

AST · строки 6947–6961

```
6949 Ветка препроцессора — #if WITH_RELOAD && WITH_ENGINE
6950   Если (IsReloadActive())
6952     Объявляет — const TMap<UClass*, UClass*>& ReinstancedClasses = GetClassesToReinstanceForHotReload();
6953     Если (UClass* const* FoundMapping = ReinstancedClasses.Find(this))
6955       Возвращает *FoundMapping ? *FoundMapping : this
6960 Возвращает this
```

<a id="sym-1242392"></a>

## UClass::AddNativeFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6963 · function

```
void UClass::AddNativeFunction(const ANSICHAR * InName,FNativeFuncPtr InPointer)
```

AST · строки 6963–6982

```
6965 Объявляет — FName InFName(InName);
6966 Ветка препроцессора — #if WITH_RELOAD
6967   Если (IsReloadActive())
6970     Если (ReplaceNativeFunction(InFName, InPointer, true))
6972       Завершает вызов без значения
6974     Иначе
6977       Вызывает UE_LOGF(LogClass, Log, "Function %ls is new or belongs to a modified class.", *InFName.ToString())
6981 Вызывает NativeFunctionLookupTable.Emplace(InFName,InPointer)
```

<a id="sym-1242393"></a>

## UClass::AddNativeFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 6984 · function

```
void UClass::AddNativeFunction(const WIDECHAR * InName,FNativeFuncPtr InPointer)
```

AST · строки 6984–7003

```
6986 Объявляет — FName InFName(InName);
6987 Ветка препроцессора — #if WITH_RELOAD
6988   Если (IsReloadActive())
6991     Если (ReplaceNativeFunction(InFName, InPointer, true))
6993       Завершает вызов без значения
6995     Иначе
6998       Вызывает UE_LOGF(LogClass, Log, "Function %ls is new or belongs to a modified class.", *InFName.ToString())
7002 Вызывает NativeFunctionLookupTable.Emplace(InFName, InPointer)
```

<a id="sym-1242394"></a>

## UClass::CreateLinkAndAddChildFunctionsToMap

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7006 · function

```
void UClass::CreateLinkAndAddChildFunctionsToMap(const FClassFunctionLinkInfo * Functions,uint32 NumFunctions)
```

AST · строки 7006–7018

```
7008 Цикл — for (; NumFunctions; --NumFunctions, ++Functions)
7010   Объявляет — const char* FuncNameUTF8 = Functions->FuncNameUTF8;
7011   Объявляет — UFunction* Func = Functions->CreateFuncPtr(ETypeConstructPhase::Outer);
7013   Записывает в Func->Next значение Children
7014   Записывает в Children значение Func
7016   Вызывает AddFunctionToFunctionMap(Func, FName((const UTF8CHAR*)FuncNameUTF8))
```

<a id="sym-1242395"></a>

## UClass::ClearFunctionMapsCaches

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7021 · function

```
void UClass::ClearFunctionMapsCaches()
```

AST · строки 7021–7025

```
7023 Объявляет — FUClassFuncScopeWriteLock ScopeLock(AllFunctionsCacheLock);
7024 Вызывает AllFunctionsCache.Empty()
```

<a id="sym-1242396"></a>

## UClass::FindFunctionByName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7027 · function

```
UFunction * UClass::FindFunctionByName(FName InName,EIncludeSuperFlag::Type IncludeSuper) const
```

AST с фрагментами · строки 7027–7114

```
7029 Вызывает LLM_SCOPE(ELLMTag::UObject)
7030 Вызывает LLM_SCOPE_BYTAG(UObject_UClass)
7032 Объявляет — UFunction* Result = nullptr;
7034 Операция — UE_AUTORTFM_OPEN { UClass* SuperClass = GetSuperClass()
7037 Если (IncludeSuper == EIncludeSuperFlag::ExcludeSuper || ( Interfaces.Num() == 0 && SuperClass == nullptr ) )
7040   Объявляет — FUClassFuncScopeReadLock ScopeLock(FuncMapLock);
7041   Записывает в Result значение FuncMap.FindRef(InName)
7043 Иначе
7046   Объявляет — bool bFoundInCache = false;
7048   Объявляет — FUClassFuncScopeReadLock ScopeLock(AllFunctionsCacheLock);
7049   Если (UFunction** SuperResult = AllFunctionsCache.Find(InName))
7051     Записывает в Result значение *SuperResult
7052     Записывает в bFoundInCache значение true
7056   Если (!bFoundInCache)
7060     Объявляет — FUClassFuncScopeReadLock ScopeLock(FuncMapLock);
7061     Записывает в Result значение FuncMap.FindRef(InName)
7064     Если (Result)
7067       Объявляет — FUClassFuncScopeWriteLock ScopeLock(AllFunctionsCacheLock);
7068       Вызывает AllFunctionsCache.Add(InName, Result)
7070     Иначе
7073       Если (Interfaces.Num() > 0)
7075         Перебор — for (const FImplementedInterface& Inter : Interfaces)
7077           Записывает в Result значение Inter.Class ? Inter.Class->FindFunctionByName(InName) : nullptr
7078           Если (Result)
7080             Выходит из ближайшего цикла или switch — break;
7085       Объявляет — UFunction* SuperResult = nullptr;
7086       Если (SuperClass != nullptr)
7088         Записывает в SuperResult значение SuperClass->FindFunctionByName(InName)
7092       Если (!Result || (SuperResult && SuperResult->GetOwnerClass()->ImplementsInterface(Result->GetOwnerClass())))
7094         Записывает в Result значение SuperResult
7100       Объявляет — FUClassFuncScopeReadLock ScopeLockFuncMap(FuncMapLock);
7101       Если (FuncMap.FindRef(InName) == nullptr)
7104         Объявляет — FUClassFuncScopeWriteLock ScopeLock(AllFunctionsCacheLock);
7105         Вызывает AllFunctionsCache.Add(InName, Result)
```

<a id="sym-1242397"></a>

## UClass::AssembleReferenceTokenStreams

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7116 · function

```
void UClass::AssembleReferenceTokenStreams()
```

AST · строки 7116–7142

```
7118 Вызывает SCOPED_BOOT_TIMING("AssembleReferenceTokenStreams (can be optimized)")
7122 Цикл — for (FRawObjectIterator It(false); It; ++It) // GetDefaultObject can create a new class, that need to be handled as well, so we cannot use TObjectIterator
7124   Если (UClass* Class = Cast<UClass>((UObject*)(It->GetObject())))
7131     Если (!GExitPurge && !Class->HasAnyFlags(RF_BeingRegenerated))
7133       Вызывает Class->GetDefaultObject()
7136     Если (!Class->HasAnyFlags(RF_ClassDefaultObject) && !Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
7138       Вызывает Class->AssembleReferenceTokenStream()
```

<a id="sym-1242398"></a>

## UClass::GetConfigName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7144 · function

```
const FString UClass::GetConfigName() const
```

AST · строки 7144–7186

```
7147 Если (GConfig->IsKnownConfigName(ClassConfigName))
7149   Возвращает ClassConfigName.ToString()
7151 Иначе
7151   Если ( ClassConfigName == NAME_Editor )
7153     Возвращает GEditorIni
7155   Иначе
7155     Если ( ClassConfigName == NAME_EditorSettings )
7157       Возвращает GEditorSettingsIni
7159     Иначе
7159       Если ( ClassConfigName == NAME_EditorLayout )
7161         Возвращает GEditorLayoutIni
7163       Иначе
7163         Если ( ClassConfigName == NAME_EditorKeyBindings )
7165           Возвращает GEditorKeyBindingsIni
7167         Иначе
7167           Если ( ClassConfigName == NAME_None )
7169             Вызывает UE_LOGF(LogClass, Fatal,"UObject::GetConfigName() called on class with config name 'None'. Class flags = 0x%08X", (uint32)ClassFlags )
7170             Возвращает TEXT("")
7172           Иначе
7175             Объявляет — FConfigBranch* Branch = GConfig->FindBranch(*ClassConfigName.ToString(), FString());
7176             Если (Branch != nullptr)
7178               Возвращает Branch->IniPath
7182             Объявляет — FString ConfigGameName;
7183             Вызывает FConfigContext::ReadIntoGConfig().Load(*ClassConfigName.ToString(), ConfigGameName)
7184             Возвращает ConfigGameName
```

<a id="sym-1242399"></a>

## UClass::TryFindTypeSlow

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7188 · function

```
UField * UClass::TryFindTypeSlow(UClass * TypeClass,FStringView InPathNameOrShortName,EFindFirstObjectOptions InOptions)
```

AST · строки 7188–7234

```
7190 Вызывает checkf(TypeClass && TypeClass->IsChildOf(UField::StaticClass()), TEXT("TryFindType requires a valid TypeClass parameter which is a subclass of UField. \"%s\" provided."), *GetFullNameSafe(TypeClass))
7192 Объявляет — UField* FoundType = nullptr;
7194 Если (!InPathNameOrShortName.IsEmpty() && InPathNameOrShortName != TEXT("None"))
7196   Если (!FPackageName::IsShortPackageName(InPathNameOrShortName))
7198     Записывает в FoundType значение (UField*)StaticFindObject(TypeClass, nullptr, InPathNameOrShortName, !!(InOptions & EFindFirstObjectOptions::ExactClass) ? EFindObjectFlags::ExactClass : EFindObjectFlags::None)
7200   Иначе
7203     Объявляет — TStringBuilder<1024> Callstack;
7204     Объявляет — ANSICHAR Buffer[1024];
7205     Объявляет — uint64 StackFrames[10];
7206     Объявляет — uint32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTrace(StackFrames, UE_ARRAY_COUNT(StackFrames));
7207     Объявляет — const uint32 IgnoreStackCount = 1;
7208     Цикл — for (uint32 Idx = IgnoreStackCount; Idx < NumStackFrames && Idx < UE_ARRAY_COUNT(StackFrames); Idx++)
7210       Записывает в Buffer[0] значение '\0'
7211       Объявляет — const ANSICHAR* TrimmedBuffer = Buffer;
7214       Объявляет — const bool bFoundSymbol = FPlatformStackWalk::ProgramCounterToHumanReadableString(Idx, StackFrames[Idx], Buffer, sizeof(Buffer));
7215       Если (bFoundSymbol)
7217         Объявляет — const ANSICHAR* BufferAfterModuleAndAddress = FCStringAnsi::Strstr(Buffer, "!");
7218         Если (BufferAfterModuleAndAddress)
7220           Записывает в TrimmedBuffer значение BufferAfterModuleAndAddress + 1
7224       Вызывает Callstack.Append(TrimmedBuffer)
7225       Вызывает Callstack.Append(TEXT("\r\n"))
7228     Записывает в FoundType значение (UField*)StaticFindFirstObject(TypeClass, InPathNameOrShortName, InOptions | EFindFirstObjectOptions::EnsureIfAmbiguous | EFindFirstObjectOptions::NativeFirst, ELogVerbosity::Error, TEXT("TryFindType"))
7230     Вызывает UE_LOGF(LogClass, Warning, "Short type name \"%.*ls\" provided for TryFindType. Please convert it to a path name (suggested: \"%ls\"). Callstack:\r\n\r\n%ls", InPathNameOrShortName.Len(), InPathNameOrShortName.GetData(), *GetPathNameSafe(FoundType), Callstack.ToString())
7233 Возвращает FoundType
```

<a id="sym-1242400"></a>

## UClass::TryFindTypeSlowSafe

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7236 · function

```
UField * UClass::TryFindTypeSlowSafe(UClass * TypeClass,FStringView InPathNameOrShortName,EFindFirstObjectOptions InOptions)
```

AST · строки 7236–7243

```
7238 Если (!UE::IsSavingPackage(nullptr) && !IsGarbageCollectingAndLockingUObjectHashTables())
7240   Возвращает TryFindTypeSlow(TypeClass, InPathNameOrShortName, InOptions)
7242 Возвращает nullptr
```

<a id="sym-1242401"></a>

## UClass::TryConvertShortTypeNameToPathName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7245 · function

```
FTopLevelAssetPath UClass::TryConvertShortTypeNameToPathName(UClass * TypeClass,FStringView InShortTypeName,ELogVerbosity::Type AmbiguousMessageVerbosity,const TCHAR * AmbiguousClassMessage)
```

AST · строки 7245–7274

```
7247 Вызывает checkf(TypeClass && TypeClass->IsChildOf(UField::StaticClass()), TEXT("TryConvertShortTypeNameToPathName requires a valid TypeClass parameter which is a subclass of UField. \"%s\" provided."), *GetFullNameSafe(TypeClass))
7249 Если (InShortTypeName.IsEmpty())
7251   Возвращает FTopLevelAssetPath()
7253 Иначе
7253   Если (!FPackageName::IsShortPackageName(InShortTypeName))
7255     Возвращает FTopLevelAssetPath(InShortTypeName)
7257   Иначе
7259     Объявляет — FTopLevelAssetPath Result;
7260     Объявляет — EFindFirstObjectOptions Options = EFindFirstObjectOptions::NativeFirst;
7261     Если (AmbiguousMessageVerbosity != ELogVerbosity::NoLogging && AmbiguousMessageVerbosity <= ELogVerbosity::Error)
7263       Обновляет Options операцией |= с EFindFirstObjectOptions::EnsureIfAmbiguous
7265     Объявляет — UField* FoundType = (UField*)StaticFindFirstObject(TypeClass, InShortTypeName, Options, AmbiguousMessageVerbosity, AmbiguousClassMessage);
7266     Если (FoundType)
7269       Вызывает checkf(FoundType->GetOuter() == FoundType->GetOutermost(), TEXT("Trying to construct FTopLevelAssetPath for nested type: \"%s\""), *FoundType->GetPathName())
7270       Записывает в Result значение FTopLevelAssetPath(FoundType->GetOuter()->GetFName(), FoundType->GetFName())
7272     Возвращает Result
```

<a id="sym-1242402"></a>

## UClass::TryFixShortClassNameExportPath

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7276 · function

```
bool UClass::TryFixShortClassNameExportPath(FString & InOutExportPathToFix,ELogVerbosity::Type AmbiguousMessageVerbosity,const TCHAR * AmbiguousClassMessage,bool bClearOnError)
```

AST · строки 7276–7295

```
7280 Объявляет — FString ClassName;
7281 Объявляет — FString ObjectPath;
7282 Если (FPackageName::ParseExportTextPath(*InOutExportPathToFix, &ClassName, &ObjectPath))
7284   Если (FPackageName::IsShortPackageName(ClassName))
7286     Объявляет — FTopLevelAssetPath ClassPathName = UClass::TryConvertShortTypeNameToPathName<UClass>(ClassName, AmbiguousMessageVerbosity, AmbiguousClassMessage);
7287     Если (!ClassPathName.IsNull() || bClearOnError)
7289       Записывает в InOutExportPathToFix значение !ClassPathName.IsNull() ? FObjectPropertyBase::GetExportPath(ClassPathName, ObjectPath) : FString()
7290       Возвращает true
7294 Возвращает false
```

<a id="sym-1242403"></a>

## UClass::ConvertPathNameToShortTypeName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7297 · function

```
FString UClass::ConvertPathNameToShortTypeName(FStringView InPathName)
```

AST · строки 7297–7300

```
7299 Возвращает FString(FPackageName::ObjectPathToObjectName(InPathName))
```

<a id="sym-1242404"></a>

## UClass::ConvertFullNameToShortTypeFullName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7302 · function

```
FString UClass::ConvertFullNameToShortTypeFullName(FStringView InFullName)
```

AST · строки 7302–7334

```
7304 Объявляет — FStringView ClassPath, PackageName, ObjectName, SubObjectName;
7305 Вызывает FPackageName::SplitFullObjectPath(InFullName, ClassPath, PackageName, ObjectName, SubObjectName)
7306 Если (ClassPath.IsEmpty() || PackageName.IsEmpty())
7309   Возвращает FString(InFullName)
7311 Объявляет — FStringView ClassObjectName = FPackageName::ObjectPathToObjectName(ClassPath);
7312 Если (ClassObjectName.Len() == ClassPath.Len())
7315   Возвращает FString(InFullName)
7318 Объявляет — FString Result;
7319 Вызывает Result.Reserve(InFullName.Len())
7320 Обновляет Result операцией += с ClassObjectName
7321 Обновляет Result операцией += с TEXT(" ")
7322 Обновляет Result операцией += с PackageName
7323 Если (ObjectName.Len())
7325   Обновляет Result операцией += с TEXT(".")
7326   Обновляет Result операцией += с ObjectName
7327   Если (SubObjectName.Len())
7329     Обновляет Result операцией += с SUBOBJECT_DELIMITER
7330     Обновляет Result операцией += с SubObjectName
7333 Возвращает Result
```

<a id="sym-1242405"></a>

## UClass::IsShortTypeName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7336 · function

```
bool UClass::IsShortTypeName(FStringView InClassPath)
```

AST с фрагментами · строки 7336–7350

```
7338 Если (InClassPath.Len() == 0)
7341   Возвращает true
7345 Если (InClassPath[0] == '/')
7347   Возвращает false
7349 Возвращает UE::String::FindFirstOfAnyChar(InClassPath, TEXT("./\\" SUBOBJECT_DELIMITER_ANSI)) == INDEX_NONE
```

<a id="sym-1242406"></a>

## UClass::GetHideFunctions

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7354 · function

```
void UClass::GetHideFunctions(TArray<FString> & OutHideFunctions) const
```

AST · строки 7354–7361

```
7356 Объявляет — static const FName NAME_HideFunctions("HideFunctions");
7357 Если (const FString* HideFunctions = FindMetaData(NAME_HideFunctions))
7359   Вызывает HideFunctions->ParseIntoArray(OutHideFunctions, TEXT(" "), true)
```

<a id="sym-1242407"></a>

## UClass::IsFunctionHidden

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7363 · function

```
bool UClass::IsFunctionHidden(const TCHAR * InFunction) const
```

AST · строки 7363–7371

```
7365 Объявляет — static const FName NAME_HideFunctions("HideFunctions");
7366 Если (const FString* HideFunctions = FindMetaData(NAME_HideFunctions))
7368   Возвращает !!FCString::StrfindDelim(**HideFunctions, InFunction, TEXT(" "))
7370 Возвращает false
```

<a id="sym-1242408"></a>

## UClass::GetAutoExpandCategories

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7373 · function

```
void UClass::GetAutoExpandCategories(TArray<FString> & OutAutoExpandCategories) const
```

AST · строки 7373–7380

```
7375 Объявляет — static const FName NAME_AutoExpandCategories("AutoExpandCategories");
7376 Если (const FString* AutoExpandCategories = FindMetaData(NAME_AutoExpandCategories))
7378   Вызывает AutoExpandCategories->ParseIntoArray(OutAutoExpandCategories, TEXT(" "), true)
```

<a id="sym-1242409"></a>

## UClass::IsAutoExpandCategory

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7382 · function

```
bool UClass::IsAutoExpandCategory(const TCHAR * InCategory) const
```

AST · строки 7382–7390

```
7384 Объявляет — static const FName NAME_AutoExpandCategories("AutoExpandCategories");
7385 Если (const FString* AutoExpandCategories = FindMetaData(NAME_AutoExpandCategories))
7387   Возвращает !!FCString::StrfindDelim(**AutoExpandCategories, InCategory, TEXT(" "))
7389 Возвращает false
```

<a id="sym-1242410"></a>

## UClass::GetPrioritizeCategories

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7392 · function

```
void UClass::GetPrioritizeCategories(TArray<FString> & OutPrioritizedCategories) const
```

AST · строки 7392–7399

```
7394 Объявляет — static const FName NAME_PrioritizeCategories("PrioritizeCategories");
7395 Если (const FString* PrioritizeCategories = FindMetaData(NAME_PrioritizeCategories))
7397   Вызывает PrioritizeCategories->ParseIntoArray(OutPrioritizedCategories, TEXT(" "), true)
```

<a id="sym-1242411"></a>

## UClass::IsPrioritizeCategory

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7401 · function

```
bool UClass::IsPrioritizeCategory(const TCHAR * InCategory) const
```

AST · строки 7401–7409

```
7403 Объявляет — static const FName NAME_PrioritizeCategories("PrioritizeCategories");
7404 Если (const FString* PrioritizeCategories = FindMetaData(NAME_PrioritizeCategories))
7406   Возвращает !!FCString::StrfindDelim(**PrioritizeCategories, InCategory, TEXT(" "))
7408 Возвращает false
```

<a id="sym-1242412"></a>

## UClass::GetAutoCollapseCategories

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7411 · function

```
void UClass::GetAutoCollapseCategories(TArray<FString> & OutAutoCollapseCategories) const
```

AST · строки 7411–7418

```
7413 Объявляет — static const FName NAME_AutoCollapseCategories("AutoCollapseCategories");
7414 Если (const FString* AutoCollapseCategories = FindMetaData(NAME_AutoCollapseCategories))
7416   Вызывает AutoCollapseCategories->ParseIntoArray(OutAutoCollapseCategories, TEXT(" "), true)
```

<a id="sym-1242413"></a>

## UClass::IsAutoCollapseCategory

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7420 · function

```
bool UClass::IsAutoCollapseCategory(const TCHAR * InCategory) const
```

AST · строки 7420–7428

```
7422 Объявляет — static const FName NAME_AutoCollapseCategories("AutoCollapseCategories");
7423 Если (const FString* AutoCollapseCategories = FindMetaData(NAME_AutoCollapseCategories))
7425   Возвращает !!FCString::StrfindDelim(**AutoCollapseCategories, InCategory, TEXT(" "))
7427 Возвращает false
```

<a id="sym-1242414"></a>

## UClass::GetClassGroupNames

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7430 · function

```
void UClass::GetClassGroupNames(TArray<FString> & OutClassGroupNames) const
```

AST · строки 7430–7437

```
7432 Объявляет — static const FName NAME_ClassGroupNames("ClassGroupNames");
7433 Если (const FString* ClassGroupNames = FindMetaData(NAME_ClassGroupNames))
7435   Вызывает ClassGroupNames->ParseIntoArray(OutClassGroupNames, TEXT(" "), true)
```

<a id="sym-1242415"></a>

## UClass::IsClassGroupName

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7439 · function

```
bool UClass::IsClassGroupName(const TCHAR * InGroupName) const
```

AST · строки 7439–7447

```
7441 Объявляет — static const FName NAME_ClassGroupNames("ClassGroupNames");
7442 Если (const FString* ClassGroupNames = FindMetaData(NAME_ClassGroupNames))
7444   Возвращает !!FCString::StrfindDelim(**ClassGroupNames, InGroupName, TEXT(" "))
7446 Возвращает false
```

<a id="sym-1242416"></a>

## UClass::CallAppendToClassSchema

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7452 · function

```
void UClass::CallAppendToClassSchema(FAppendToClassSchemaContext & Context) const
```

AST · строки 7452–7475

```
7455 Вызывает check(CppClassStaticFunctions.GetAppendToClassSchema())
7456 Вызывает CppClassStaticFunctions.GetAppendToClassSchema()(Context)
7459 Объявляет — FString AppendText;
7460 Объявляет — const UClass* SuperClassIterator = this;
7461 Вызывает check(GConfig)
7462 Цикл с условием — while (SuperClassIterator != nullptr)
7464   Если (GConfig->GetString(TEXT("AppendToClassSchema"), *SuperClassIterator->GetPathName(), AppendText, GEditorIni))
7467     Вызывает AppendText.TrimStartAndEndInline()
7468     Если (!AppendText.IsEmpty())
7470       Вызывает Context.Update(*AppendText, sizeof(**AppendText) * AppendText.Len())
7473   Записывает в SuperClassIterator значение SuperClassIterator->GetSuperClass()
```

<a id="sym-1242417"></a>

## UClass::CanCreateInstanceDataObject

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7477 · function

```
bool UClass::CanCreateInstanceDataObject() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7477–7480

```
7479 Возвращает false
```

<a id="sym-1242418"></a>

## GetPrivateStaticClassBody

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7484 · function

```
void GetPrivateStaticClassBody(const TCHAR * PackageName,const TCHAR * Name,UClass * & ReturnClass,void (* RegisterNativeFunc)(),uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,UClass::ClassConstructorType InClassConstructor,UClass::ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,UClass::StaticClassFunctionType InSuperClassFn,UClass::StaticClassFunctionType InWithinClassFn)
```

AST · строки 7484–7517

```
7501 Вызывает UECodeGen_Private::ConstructUClassNoInitHelper<UClass>( PackageName, Name, ReturnClass, RegisterNativeFunc, InSize, InAlignment, InClassFlags, InClassCastFlags, InConfigName, InClassConstructor, InClassVTableHelperCtorCaller, MoveTemp(InCppClassStaticFunctions), InSuperClassFn, InWithinClassFn, [](UClass*) {})
```

<a id="sym-1242419"></a>

## GetPrivateStaticClassBody::__anonc217fc880f02

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7516 · function

```
GetPrivateStaticClassBody::__anonc217fc880f02(UClass*)
```

Лямбда AST · строки 7516–7516

```
7516 Захват лямбды — []
7516 Пустое тело функции.
```

<a id="sym-1242420"></a>

## UFunction::UFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7524 · function

```
UFunction::UFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 7524–7538

```
7525 Инициализирует — : UStruct( ObjectInitializer, InSuperFunction, ParamsSize ) , FunctionFlags(InFunctionFlags) , RPCId(0) , RPCResponseId(0) , FirstPropertyToInit(nullptr) #if UE_BLUEPRINT_EVENTGRAPH_FASTCALLS , EventGraphFunction(nullptr) , EventGraphCallOffset(0) #endif #if WITH_LIVE_CODING , SingletonPtr(nullptr)
7537 Пустое тело функции.
```

<a id="sym-1242421"></a>

## UFunction::UFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7540 · function

```
UFunction::UFunction(UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 7540–7550

```
7541 Инициализирует — : UStruct(InSuperFunction, ParamsSize) , FunctionFlags(InFunctionFlags) , RPCId(0) , RPCResponseId(0) , FirstPropertyToInit(NULL) #if WITH_LIVE_CODING , SingletonPtr(nullptr)
7549 Пустое тело функции.
```

<a id="sym-1242422"></a>

## UFunction::InitializeDerivedMembers

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7553 · function

```
void UFunction::InitializeDerivedMembers()
```

AST · строки 7553–7582

```
7555 Записывает в NumParms значение 0
7556 Записывает в ParmsSize значение 0
7557 Записывает в ReturnValueOffset значение MAX_uint16
7559 Объявляет — UEProperty_Private::FPropertyListBuilderPostConstructLink ConstructLink(&FirstPropertyToInit);
7560 Цикл — for (FProperty* Property = CastField<FProperty>(ChildProperties); Property; Property = CastField<FProperty>(Property->Next))
7562   Если (Property->PropertyFlags & CPF_Parm)
7564     Операция — NumParms++
7565     Записывает в ParmsSize значение IntCastChecked<uint16>(Property->GetOffset_ForUFunction() + Property->GetSize())
7566     Если (Property->PropertyFlags & CPF_ReturnParm)
7568       Записывает в ReturnValueOffset значение IntCastChecked<uint16>(Property->GetOffset_ForUFunction())
7571   Иначе
7571     Если ((FunctionFlags & FUNC_HasDefaults) == 0)
7575       Выходит из ближайшего цикла или switch — break;
7577     Иначе
7577       Если (!Property->HasAnyPropertyFlags(CPF_ZeroConstructor))
7579         Вызывает ConstructLink.AppendTerminated(*Property)
```

<a id="sym-1242423"></a>

## UFunction::Invoke

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7584 · function

```
void UFunction::Invoke(UObject * Obj,FFrame & Stack,RESULT_DECL)
```

AST · строки 7584–7596

```
7586 Вызывает checkSlow(Func)
7588 Объявляет — UClass* OuterClass = (UClass*)GetOuter();
7589 Если (OuterClass->IsChildOf(UInterface::StaticClass()))
7591   Записывает в Obj значение (UObject*)Obj->GetInterfaceAddress(OuterClass)
7594 Объявляет — TGuardValue<UFunction*> NativeFuncGuard(Stack.CurrentNativeFunction, this);
7595 Возвращает (*Func)(Obj, Stack, RESULT_PARAM)
```

<a id="sym-1242424"></a>

## UFunction::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7598 · function

```
void UFunction::Serialize(FArchive & Ar)
```

AST · строки 7598–7647

```
7600 Ветка препроцессора — #if WITH_EDITOR
7601   Объявляет — const static FName NAME_UFunction("UFunction");
7602   Объявляет — FArchive::FScopeAddDebugData S(Ar, NAME_UFunction);
7603   Объявляет — FArchive::FScopeAddDebugData Q(Ar, GetFName());
7606 Вызывает Super::Serialize( Ar )
7608 Вызывает Ar.ThisContainsCode()
7610 Операция — Ar << FunctionFlags
7613 Если (FunctionFlags & FUNC_Net)
7616   Объявляет — int16 RepOffset = 0;
7617   Операция — Ar << RepOffset
7620 Ветка препроцессора — #if !UE_BLUEPRINT_EVENTGRAPH_FASTCALLS
7622   Объявляет — UFunction* EventGraphFunction = nullptr;
7623   Объявляет — int32 EventGraphCallOffset = 0;
7626 Если (Ar.UEVer() >= VER_UE4_SERIALIZE_BLUEPRINT_EVENTGRAPH_FASTCALLS_IN_UFUNCTION)
7628   Операция — Ar << EventGraphFunction
7629   Операция — Ar << EventGraphCallOffset
7633 Если ((Ar.GetPortFlags() & PPF_Duplicate) != 0)
7635   Операция — Ar << NumParms
7636   Операция — Ar << ParmsSize
7637   Операция — Ar << ReturnValueOffset
7638   Операция — Ar << FirstPropertyToInit
7640 Иначе
7642   Если (Ar.IsLoading())
7644     Вызывает InitializeDerivedMembers()
```

<a id="sym-1242425"></a>

## UFunction::PostLoad

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7649 · function

```
void UFunction::PostLoad()
```

AST · строки 7649–7665

```
7651 Вызывает Super::PostLoad()
7653 Объявляет — UClass* const OwningClass = GetOuterUClass();
7654 Если (OwningClass && HasAnyFunctionFlags(FUNC_Net))
7656   Обновляет OwningClass->ClassFlags операцией &= с ~CLASS_ReplicationDataIsSetUp
7660 Если (HasAllFunctionFlags(FUNC_Const | FUNC_Static))
7663   Обновляет FunctionFlags операцией &= с ~FUNC_Const
```

<a id="sym-1242426"></a>

## UFunction::GetReturnProperty

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7667 · function

```
FProperty * UFunction::GetReturnProperty() const
```

AST · строки 7667–7677

```
7669 Цикл — for( TFieldIterator<FProperty> It(this); It && (It->PropertyFlags & CPF_Parm); ++It )
7671   Если ( It->PropertyFlags & CPF_ReturnParm )
7673     Возвращает *It
7676 Возвращает NULL
```

<a id="sym-1242427"></a>

## UFunction::Bind

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7679 · function

```
void UFunction::Bind()
```

AST с фрагментами · строки 7679–7716

```
7681 Объявляет — UClass* OwnerClass = GetOwnerClass();
7685 Если (!HasAnyFunctionFlags(FUNC_Native))
7688   Записывает в Func значение &UObject::ProcessInternal
7690 Иначе
7692   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
7693     Объявляет — decltype(Func) OldFunc = Func;
7697   Объявляет — FName Name = GetFName();
7698   Объявляет — FNativeFunctionLookup* Found = OwnerClass->NativeFunctionLookupTable.FindByPredicate([=](const FNativeFunctionLookup& NativeFunctionLookup){ return Name == NativeFunctionLookup.Name; });
7699   Если (Found)
7701     Записывает в Func значение Found->Pointer
7703   Ветка препроцессора — #if USE_COMPILED_IN_NATIVES
7704     Объявляет — else if (!HasAnyFunctionFlags(FUNC_NetRequest))
7706     Вызывает UE_LOGF(LogClass, Warning,"Failed to bind native function %ls.%ls",*OwnerClass->GetName(),*GetName())
7709   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
7710     Если (HasAnyInternalFlags(EInternalObjectFlags::Native))
7712       Вызывает check(Func == OldFunc)
```

<a id="sym-1242428"></a>

## UFunction::Bind::__anonc217fc881002

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7698 · function

```
UFunction::Bind::__anonc217fc881002(const FNativeFunctionLookup& NativeFunctionLookup)
```

Лямбда AST · строки 7698–7698

```
7698 Захват лямбды — [=]
7698 Возвращает Name == NativeFunctionLookup.Name
```

<a id="sym-1242429"></a>

## UFunction::Link

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7718 · function

```
void UFunction::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 7718–7723

```
7720 Вызывает Super::Link(Ar, bRelinkExistingProperties)
7722 Вызывает InitializeDerivedMembers()
```

<a id="sym-1242430"></a>

## UFunction::IsSignatureCompatibleWith

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7725 · function

```
bool UFunction::IsSignatureCompatibleWith(const UFunction * OtherFunction) const
```

AST · строки 7725–7730

```
7727 Объявляет — const uint64 IgnoreFlags = UFunction::GetDefaultIgnoredSignatureCompatibilityFlags();
7729 Возвращает IsSignatureCompatibleWith(OtherFunction, IgnoreFlags)
```

<a id="sym-1242431"></a>

## FStructUtils::ArePropertiesTheSame

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7732 · function

```
bool FStructUtils::ArePropertiesTheSame(const FProperty * A,const FProperty * B,bool bCheckPropertiesNames)
```

AST · строки 7732–7765

```
7734 Если (A == B)
7736   Возвращает true
7739 Если (!A || !B)
7741   Возвращает false
7744 Если (bCheckPropertiesNames && (A->GetFName() != B->GetFName()))
7746   Возвращает false
7749 Если (A->GetSize() != B->GetSize())
7751   Возвращает false
7754 Если (A->GetOffset_ForGC() != B->GetOffset_ForGC())
7756   Возвращает false
7759 Если (!A->SameType(B))
7761   Возвращает false
7764 Возвращает true
```

<a id="sym-1242432"></a>

## FStructUtils::TheSameLayout

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7767 · function

```
bool FStructUtils::TheSameLayout(const UStruct * StructA,const UStruct * StructB,bool bCheckPropertiesNames)
```

AST · строки 7767–7803

```
7769 Если (StructA == StructB)
7771   Возвращает true
7774 Объявляет — bool bResult = false;
7775 Если (StructA && StructB && (StructA->GetPropertiesSize() == StructB->GetPropertiesSize()) && (StructA->GetMinAlignment() == StructB->GetMinAlignment()))
7780   Объявляет — const FProperty* PropertyA = StructA->PropertyLink;
7781   Объявляет — const FProperty* PropertyB = StructB->PropertyLink;
7783   Записывает в bResult значение true
7784   Цикл с условием — while (bResult && (PropertyA != PropertyB))
7786     Записывает в bResult значение ArePropertiesTheSame(PropertyA, PropertyB, bCheckPropertiesNames)
7787     Записывает в PropertyA значение PropertyA ? PropertyA->PropertyLinkNext : NULL
7788     Записывает в PropertyB значение PropertyB ? PropertyB->PropertyLinkNext : NULL
7791   Если (bResult)
7794     Объявляет — const UClass* ClassA = Cast<UClass>(StructA);
7795     Объявляет — const UClass* ClassB = Cast<UClass>(StructB);
7796     Если (ClassA && ClassB)
7798       Записывает в bResult значение TheSameLayout(ClassA->GetSparseClassDataStruct(), ClassB->GetSparseClassDataStruct(), bCheckPropertiesNames)
7802 Возвращает bResult
```

<a id="sym-1242433"></a>

## FStructUtils::FindStructureInPackageChecked

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7805 · function

```
UStruct * FStructUtils::FindStructureInPackageChecked(const TCHAR * StructName,const TCHAR * PackageName)
```

AST · строки 7805–7829

```
7807 Объявляет — const FName StructPackageFName(PackageName);
7808 Если (StructPackageFName != NAME_None)
7810   Объявляет — static TMap<FName, UPackage*> StaticStructPackageMap;
7812   Объявляет — UPackage* StructPackage;
7813   Объявляет — UPackage** StructPackagePtr = StaticStructPackageMap.Find(StructPackageFName);
7814   Если (StructPackagePtr != nullptr)
7816     Записывает в StructPackage значение *StructPackagePtr
7818   Иначе
7820     Записывает в StructPackage значение StaticStructPackageMap.Add(StructPackageFName, FindObjectChecked<UPackage>(nullptr, PackageName))
7823   Возвращает FindObjectChecked<UStruct>(StructPackage, StructName)
7825 Иначе
7827   Возвращает CastChecked<UStruct>(UClass::TryFindTypeSlow<UStruct>(StructName))
```

<a id="sym-1242434"></a>

## UFunction::IsSignatureCompatibleWith

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7831 · function

```
bool UFunction::IsSignatureCompatibleWith(const UFunction * OtherFunction,uint64 IgnoreFlags) const
```

AST · строки 7831–7872

```
7834 Если (this == OtherFunction)
7836   Возвращает true
7840 Объявляет — TFieldIterator<FProperty> IteratorA(this);
7841 Объявляет — TFieldIterator<FProperty> IteratorB(OtherFunction);
7843 Цикл с условием — while (IteratorA && (IteratorA->PropertyFlags & CPF_Parm))
7845   Если (IteratorB && (IteratorB->PropertyFlags & CPF_Parm))
7850     Объявляет — FProperty* PropA = *IteratorA;
7851     Объявляет — FProperty* PropB = *IteratorB;
7854     Объявляет — const uint64 PropertyMash = PropA->PropertyFlags ^ PropB->PropertyFlags;
7855     Если (!FStructUtils::ArePropertiesTheSame(PropA, PropB, false) || ((PropertyMash & ~IgnoreFlags) != 0))
7858       Возвращает false
7861   Иначе
7864     Возвращает false
7866   Операция — ++IteratorA
7867   Операция — ++IteratorB
7871 Возвращает !(IteratorB && (IteratorB->PropertyFlags & CPF_Parm))
```

<a id="sym-1242435"></a>

## StaticGetBaseStructureInternal

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7874 · function

```
UScriptStruct * StaticGetBaseStructureInternal(FName Name)
```

AST · строки 7874–7887

```
7876 Объявляет — static UPackage* CoreUObjectPkg = FindObjectChecked<UPackage>(nullptr, TEXT("/Script/CoreUObject"));
7878 Объявляет — UScriptStruct* Result = (UScriptStruct*)StaticFindObjectFastInternal(UScriptStruct::StaticClass(), CoreUObjectPkg, Name, EFindObjectFlags::None, RF_NoFlags, EInternalObjectFlags::None);
7880 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
7881   Если (!Result)
7883     Вызывает UE_LOGF(LogClass, Fatal, "Failed to find native struct '%ls.%ls'", *CoreUObjectPkg->GetName(), *Name.ToString())
7886 Возвращает Result
```

<a id="sym-1242436"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7889 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7889–7893

```
7891 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("IntPoint"));
7892 Возвращает ScriptStruct
```

<a id="sym-1242437"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7895 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7895–7899

```
7897 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("IntVector"));
7898 Возвращает ScriptStruct
```

<a id="sym-1242438"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7901 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7901–7905

```
7903 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("Int64Vector2"));
7904 Возвращает ScriptStruct
```

<a id="sym-1242439"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7907 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7907–7911

```
7909 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("IntVector4"));
7910 Возвращает ScriptStruct
```

<a id="sym-1242440"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7913 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7913–7917

```
7915 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("LinearColor"));
7916 Возвращает ScriptStruct
```

<a id="sym-1242441"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7919 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7919–7923

```
7921 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("Color"));
7922 Возвращает ScriptStruct
```

<a id="sym-1242442"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7925 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7925–7929

```
7927 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RandomStream"));
7928 Возвращает ScriptStruct
```

<a id="sym-1242443"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7931 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7931–7935

```
7933 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("Guid"));
7934 Возвращает ScriptStruct
```

<a id="sym-1242444"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7937 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7937–7941

```
7939 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FallbackStruct"));
7940 Возвращает ScriptStruct
```

<a id="sym-1242445"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7943 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7943–7947

```
7945 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurveFloat"));
7946 Возвращает ScriptStruct
```

<a id="sym-1242446"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7949 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7949–7953

```
7951 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurveVector2D"));
7952 Возвращает ScriptStruct
```

<a id="sym-1242447"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7955 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7955–7959

```
7957 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurveVector"));
7958 Возвращает ScriptStruct
```

<a id="sym-1242448"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7961 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7961–7965

```
7963 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurveQuat"));
7964 Возвращает ScriptStruct
```

<a id="sym-1242449"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7967 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7967–7971

```
7969 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurveTwoVectors"));
7970 Возвращает ScriptStruct
```

<a id="sym-1242450"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7973 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7973–7977

```
7975 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurveLinearColor"));
7976 Возвращает ScriptStruct
```

<a id="sym-1242451"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7979 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7979–7983

```
7981 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurvePointFloat"));
7982 Возвращает ScriptStruct
```

<a id="sym-1242452"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7985 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7985–7989

```
7987 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurvePointVector2D"));
7988 Возвращает ScriptStruct
```

<a id="sym-1242453"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7991 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7991–7995

```
7993 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurvePointVector"));
7994 Возвращает ScriptStruct
```

<a id="sym-1242454"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 7997 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 7997–8001

```
7999 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurvePointQuat"));
8000 Возвращает ScriptStruct
```

<a id="sym-1242455"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8003 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8003–8007

```
8005 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurvePointTwoVectors"));
8006 Возвращает ScriptStruct
```

<a id="sym-1242456"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8009 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8009–8013

```
8011 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("InterpCurvePointLinearColor"));
8012 Возвращает ScriptStruct
```

<a id="sym-1242457"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8015 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8015–8019

```
8017 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FloatRangeBound"));
8018 Возвращает ScriptStruct
```

<a id="sym-1242458"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8021 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8021–8025

```
8023 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FloatRange"));
8024 Возвращает ScriptStruct
```

<a id="sym-1242459"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8027 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8027–8031

```
8029 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("DoubleRangeBound"));
8030 Возвращает ScriptStruct
```

<a id="sym-1242460"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8033 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8033–8037

```
8035 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("DoubleRange"));
8036 Возвращает ScriptStruct
```

<a id="sym-1242461"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8039 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8039–8043

```
8041 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("Int32RangeBound"));
8042 Возвращает ScriptStruct
```

<a id="sym-1242462"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8045 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8045–8049

```
8047 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("Int32Range"));
8048 Возвращает ScriptStruct
```

<a id="sym-1242463"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8051 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8051–8055

```
8053 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FloatInterval"));
8054 Возвращает ScriptStruct
```

<a id="sym-1242464"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8057 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8057–8061

```
8059 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("DoubleInterval"));
8060 Возвращает ScriptStruct
```

<a id="sym-1242465"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8063 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8063–8067

```
8065 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("Int32Interval"));
8066 Возвращает ScriptStruct
```

<a id="sym-1242466"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8069 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8069–8073

```
8071 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("PolyglotTextData"));
8072 Возвращает ScriptStruct
```

<a id="sym-1242467"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8075 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8075–8079

```
8077 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("DateTime"));
8078 Возвращает ScriptStruct
```

<a id="sym-1242468"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8081 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8081–8085

```
8083 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FrameNumber"));
8084 Возвращает ScriptStruct
```

<a id="sym-1242469"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8087 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8087–8091

```
8089 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FrameTime"));
8090 Возвращает ScriptStruct
```

<a id="sym-1242470"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8093 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8093–8097

```
8095 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("FrameRate"));
8096 Возвращает ScriptStruct
```

<a id="sym-1242471"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8099 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8099–8103

```
8101 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteObjectId"));
8102 Возвращает ScriptStruct
```

<a id="sym-1242472"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8106 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8106–8110

```
8108 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteObjectTables"));
8109 Возвращает ScriptStruct
```

<a id="sym-1242473"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8112 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8112–8116

```
8114 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteObjectPathName"));
8115 Возвращает ScriptStruct
```

<a id="sym-1242474"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8118 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8118–8122

```
8120 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("PackedRemoteObjectPathName"));
8121 Возвращает ScriptStruct
```

<a id="sym-1242475"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8124 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8124–8128

```
8126 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteObjectBytes"));
8127 Возвращает ScriptStruct
```

<a id="sym-1242476"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8130 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8130–8134

```
8132 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("PackedRemoteObjectHeader"));
8133 Возвращает ScriptStruct
```

<a id="sym-1242477"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8136 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8136–8140

```
8138 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteObjectData"));
8139 Возвращает ScriptStruct
```

<a id="sym-1242478"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8142 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8142–8146

```
8144 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteServerId"));
8145 Возвращает ScriptStruct
```

<a id="sym-1242479"></a>

## TBaseStructure::Get

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8149 · function

```
UScriptStruct * TBaseStructure::Get()
```

AST · строки 8149–8153

```
8151 Объявляет — static UScriptStruct* ScriptStruct = StaticGetBaseStructureInternal(TEXT("RemoteObjectReference"));
8152 Возвращает ScriptStruct
```

<a id="sym-1242480"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8173 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Vector2,Vector2D)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242481"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8174 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Vector3,Vector)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242482"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8175 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Vector4,Vector4)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242483"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8176 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Plane4,Plane)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242484"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8177 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Quat4,Quat)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242485"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8178 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Rotator3,Rotator)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242486"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8179 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Transform3,Transform)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242487"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8180 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Matrix44,Matrix)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242488"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8181 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Box2,Box2D)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242489"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8182 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Ray3,Ray)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242490"></a>

## UE_DEFINE_CORE_VARIANT_TYPE

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8183 · prototype

```
UE_DEFINE_CORE_VARIANT_TYPE(Sphere3,Sphere)
```

[Одноимённые определения макроса](macros.md#macro-1929)

<a id="sym-1242491"></a>

## UDelegateFunction::UDelegateFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8187 · function

```
UDelegateFunction::UDelegateFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 8187–8191

```
8188 Инициализирует — : UFunction(ObjectInitializer, InSuperFunction, InFunctionFlags, ParamsSize)
8189 Пустое тело функции.
```

<a id="sym-1242492"></a>

## UDelegateFunction::UDelegateFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8193 · function

```
UDelegateFunction::UDelegateFunction(UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 8193–8197

```
8194 Инициализирует — : UFunction(InSuperFunction, InFunctionFlags, ParamsSize)
8195 Пустое тело функции.
```

<a id="sym-1242493"></a>

## USparseDelegateFunction::USparseDelegateFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8199 · function

```
USparseDelegateFunction::USparseDelegateFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 8199–8203

```
8200 Инициализирует — : UDelegateFunction(ObjectInitializer, InSuperFunction, InFunctionFlags, ParamsSize)
8201 Пустое тело функции.
```

<a id="sym-1242494"></a>

## USparseDelegateFunction::USparseDelegateFunction

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8205 · function

```
USparseDelegateFunction::USparseDelegateFunction(UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 8205–8209

```
8206 Инициализирует — : UDelegateFunction(InSuperFunction, InFunctionFlags, ParamsSize)
8207 Пустое тело функции.
```

<a id="sym-1242495"></a>

## USparseDelegateFunction::Serialize

Source/Runtime/CoreUObject/Private/UObject/Class.cpp, строка 8211 · function

```
void USparseDelegateFunction::Serialize(FArchive & Ar)
```

AST · строки 8211–8217

```
8213 Вызывает Super::Serialize(Ar)
8215 Операция — Ar << OwningClassName
8216 Операция — Ar << DelegateName
```

<a id="sym-1242496"></a>

## FCompiledInObjectRegistry::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 17 · prototype

```
FCompiledInObjectRegistry::UE_NONCOPYABLE(FCompiledInObjectRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1242497"></a>

## FCompiledInObjectRegistry::FCompiledInObjectRegistry

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 18 · prototype

```
FCompiledInObjectRegistry::FCompiledInObjectRegistry()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242498"></a>

## FCompiledInObjectRegistry::~FCompiledInObjectRegistry

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 19 · prototype

```
FCompiledInObjectRegistry::~FCompiledInObjectRegistry()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242499"></a>

## FCompiledInObjectRegistry::TList::EmptyObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 43 · prototype

```
void FCompiledInObjectRegistry::TList::EmptyObjects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242539)

Комментарий исходника

```
Remove all objects after all construction work is complete.
```

<a id="sym-1242500"></a>

## FCompiledInObjectRegistry::TList::AdvanceConstruction

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 45 · function

```
T * FCompiledInObjectRegistry::TList::AdvanceConstruction(EConstructionStep Step)
```

AST · строки 45–65

```
47 Объявляет — T** Link = nullptr;
48 Выбор ветви — switch (Step)
50   Ветка EConstructionStep::AddObjects
51     Записывает в Link значение &AlreadyAdded
52     Выходит из ближайшего цикла или switch — break;
53   Ветка EConstructionStep::ConstructObjects
54     Записывает в Link значение &AlreadyConstructed
55     Выходит из ближайшего цикла или switch — break;
56   Ветка EConstructionStep::ConstructDefaultObjects
57     Записывает в Link значение &AlreadyConstructedDefaultObjects
58     Выходит из ближайшего цикла или switch — break;
59   Ветка default
59     Вызывает check(false)
62 Объявляет — T* Ret = *Link;
63 Записывает в *Link значение Head
64 Возвращает Ret
```

<a id="sym-1242501"></a>

## FCompiledInObjectRegistry::TList::HasObjectsPendingConstruction

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 68 · function

```
bool FCompiledInObjectRegistry::TList::HasObjectsPendingConstruction() const
```

AST · строки 68–71

```
70 Возвращает Head && (Head != AlreadyAdded || Head != AlreadyConstructed)
```

<a id="sym-1242502"></a>

## FCompiledInObjectRegistry::TList::HasPendingObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 74 · function

```
bool FCompiledInObjectRegistry::TList::HasPendingObjects() const
```

AST · строки 74–77

```
76 Возвращает Head && (Head != AlreadyAdded || Head != AlreadyConstructed || Head != AlreadyConstructedDefaultObjects)
```

<a id="sym-1242503"></a>

## FCompiledInObjectRegistry::Get

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 89 · function

```
FCompiledInObjectRegistry & FCompiledInObjectRegistry::Get()
```

Границы Ctags · строки 89–93

```
91 Объявляет — static FCompiledInObjectRegistry Singleton;
92 Возвращает Singleton
```

<a id="sym-1242504"></a>

## FCompiledInObjectRegistry::AddObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 96 · prototype

```
void FCompiledInObjectRegistry::AddObjects(FRegisterCompiledInObjects * Info)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242584)

Комментарий исходника

```
Add the given set of objects to the linked list of items to process.
```

<a id="sym-1242505"></a>

## FCompiledInObjectRegistry::AddIntrinsicClass

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 99 · prototype

```
void FCompiledInObjectRegistry::AddIntrinsicClass(FRegisterIntrinsicClass * Info)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242585)

Комментарий исходника

```
Add the given intrinsic class to the linked list of items to process.
```

<a id="sym-1242506"></a>

## FCompiledInObjectRegistry::EmptyObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 102 · prototype

```
void FCompiledInObjectRegistry::EmptyObjects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242540)

Комментарий исходника

```
Remove all objects after all construction work is complete.
```

<a id="sym-1242507"></a>

## FCompiledInObjectRegistry::HasObjectsPendingConstruction

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 105 · prototype

```
bool FCompiledInObjectRegistry::HasObjectsPendingConstruction() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242541)

Комментарий исходника

```
Return whether there are any registrants that not been processed by AddAndHashObjects or FinishConstructingObjects.
```

<a id="sym-1242508"></a>

## FCompiledInObjectRegistry::HasPendingObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 108 · prototype

```
bool FCompiledInObjectRegistry::HasPendingObjects() const
```

[Разбор связанной реализации](symbols-1243.md#sym-1242542)

Комментарий исходника

```
Return whether there are any registrants that have done all phases of construction.
```

<a id="sym-1242509"></a>

## FCompiledInObjectRegistry::AddAndHashObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 114 · prototype

```
void FCompiledInObjectRegistry::AddAndHashObjects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242555)

Комментарий исходника

```
Initialize the name and index of all pending objects and add them to the object hash.
Also links cross-module pointers if necessary.
```

<a id="sym-1242510"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 119 · prototype

```
void FCompiledInObjectRegistry::FinishConstructingObjects()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242566)

Комментарий исходника

```
Finalize construction of all pending compiled in objects but not class default objects
```

<a id="sym-1242511"></a>

## FCompiledInObjectRegistry::CreateClassDefaultObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 127 · prototype

```
void FCompiledInObjectRegistry::CreateClassDefaultObjects(FName InModuleName)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242577)

Комментарий исходника

```
Create class default objects for all pending classes 
Note that InModuleName does not filter which objects are constructed at this point, it is just forwarded
to FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate. Per-module initialization for modular builds
and hot reload is not yet implemented.
```

<a id="sym-1242512"></a>

## FCompiledInObjectRegistry::AssembleReferenceTokenStream

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 130 · prototype

```
void FCompiledInObjectRegistry::AssembleReferenceTokenStream()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242580)

Комментарий исходника

```
Assemble reference token stream for all registered classes.
```

<a id="sym-1242513"></a>

## FCompiledInObjectRegistry::AdvanceConstruction

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 134 · prototype

```
FIterationMarker FCompiledInObjectRegistry::AdvanceConstruction(EConstructionStep Step)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242543)

Комментарий исходника

```
Get the links in the lists of generated and intrinsic objects which have already completed the given construction step.
```

<a id="sym-1242514"></a>

## FCompiledInObjectRegistry::Iterate

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 138 · prototype

```
void FCompiledInObjectRegistry::Iterate(FIterationMarker Stop,FUNCTORS &&...FS)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242544)

Комментарий исходника

```
Iterate all objects before the given links and call the functors on the FRegisterCompiledInObjects and FRegisterIntrinsicClass structs
```

<a id="sym-1242515"></a>

## FCompiledInObjectRegistry::IterateObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 142 · prototype

```
void FCompiledInObjectRegistry::IterateObjects(FIterationMarker Stop,FUNCTOR && F)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242545)

Комментарий исходника

```
Iterate all objects before the given links, calling the functor on all non-null entries
```

<a id="sym-1242516"></a>

## FCompiledInObjectRegistry::IterateScriptStructs

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 146 · prototype

```
void FCompiledInObjectRegistry::IterateScriptStructs(FIterationMarker Stop,FUNCTOR && F)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242548)

Комментарий исходника

```
Iterate all objects of type UScriptStruct before the given links, calling the functor on all non-null entries
```

<a id="sym-1242517"></a>

## FCompiledInObjectRegistry::IterateClasses

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 150 · prototype

```
void FCompiledInObjectRegistry::IterateClasses(FIterationMarker Stop,FUNCTOR && F)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242550)

Комментарий исходника

```
Iterate all objects of type UClass before the given links, calling the functor on all non-null entries
```

<a id="sym-1242518"></a>

## FCompiledInObjectRegistry::IterateIntrinsicClasses

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 154 · prototype

```
void FCompiledInObjectRegistry::IterateIntrinsicClasses(FIterationMarker Stop,FUNCTOR && F)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242553)

Комментарий исходника

```
Iterate all intrinsic classes before the given links, calling the functor on the intrinsic class and its static constructor function
```

<a id="sym-1242519"></a>

## FCompiledInObjectRegistry::GetCompiledInMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 157 · prototype

```
TConstArrayView<UE::CodeGen::ConstInit::FMetaData> FCompiledInObjectRegistry::GetCompiledInMetaData(UEnum * InEnum)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242563)

<a id="sym-1242520"></a>

## FCompiledInObjectRegistry::GetCompiledInMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 158 · prototype

```
TConstArrayView<UE::CodeGen::ConstInit::FMetaData> FCompiledInObjectRegistry::GetCompiledInMetaData(UStruct * InStruct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242562)

<a id="sym-1242521"></a>

## FCompiledInObjectRegistry::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 159 · prototype

```
void FCompiledInObjectRegistry::AddMetaData(UObject * Object,TConstArrayView<UE::CodeGen::ConstInit::FMetaData> InMetaData)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242561)

<a id="sym-1242522"></a>

## FCompiledInObjectRegistry::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 161 · prototype

```
void FCompiledInObjectRegistry::AddMetaData(UStruct * Object)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242564)

<a id="sym-1242523"></a>

## FCompiledInObjectRegistry::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInObjectRegistry.h, строка 162 · prototype

```
void FCompiledInObjectRegistry::AddMetaData(UEnum * Object)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242565)

<a id="sym-1242524"></a>

## UClassRegisterAllCompiledInClasses

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 32 · prototype

```
void UClassRegisterAllCompiledInClasses()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242526)

<a id="sym-1242525"></a>

## ProcessNewlyLoadedUObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 33 · prototype

```
void ProcessNewlyLoadedUObjects(FName InModuleName,bool bCanProcessNewlyLoadedObjects)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242530)

<a id="sym-1242526"></a>

## UClassRegisterAllCompiledInClasses

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 45 · function

```
void UClassRegisterAllCompiledInClasses()
```

AST · строки 45–53

```
47 Вызывает SCOPED_BOOT_TIMING("UClassRegisterAllCompiledInClasses")
48 Вызывает LLM_SCOPE(ELLMTag::UObject)
49 Вызывает UE_LOGFMT(LogInit, Verbose, "UClassRegisterAllCompiledInClasses")
```

<a id="sym-1242527"></a>

## UObjectForceRegistration

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 55 · function

```
void UObjectForceRegistration(UObjectBase * Object,bool bCheckForModuleRelease)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-1242528"></a>

## UObjectProcessRegistrants

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 60 · function

```
void UObjectProcessRegistrants()
```

AST · строки 60–68

```
62 Вызывает SCOPED_BOOT_TIMING("UObjectProcessRegistrants")
63 Вызывает LLM_SCOPE(ELLMTag::UObject)
64 Вызывает check(UObjectInitialized())
66 Объявляет — FCompiledInObjectRegistry& Registry = FCompiledInObjectRegistry::Get();
67 Вызывает Registry.AddAndHashObjects()
```

<a id="sym-1242529"></a>

## UE::CoreUObject::ConstructCompiledInObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 70 · function

```
void UE::CoreUObject::ConstructCompiledInObjects()
```

Границы Ctags · строки 70–82

```
72 Вызывает SCOPED_BOOT_TIMING("UE::CoreUObject::ConstructCompiledInObjects")
73 Вызывает LLM_SCOPE(ELLMTag::UObject)
74 Вызывает check(UObjectInitialized())
76 Объявляет — FCompiledInObjectRegistry& Registry = FCompiledInObjectRegistry::Get();
77 Цикл с условием — while (Registry.HasObjectsPendingConstruction())
79   Вызывает Registry.AddAndHashObjects()
80   Вызывает Registry.FinishConstructingObjects()
```

<a id="sym-1242530"></a>

## ProcessNewlyLoadedUObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 84 · function

```
void ProcessNewlyLoadedUObjects(FName InModuleName,bool bCanProcessNewlyLoadedObjects)
```

AST · строки 84–119

```
86 Если (!bCanProcessNewlyLoadedObjects)
88   Ветка препроцессора — #if !IS_MONOLITHIC
91     Если (UObjectInitialized())
93       Вызывает FCompiledInObjectRegistry::Get().AddAndHashObjects()
96   Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.Broadcast(InModuleName, ECompiledInUObjectsRegisteredStatus::Delayed)
97   Завершает вызов без значения
99 Вызывает SCOPED_BOOT_TIMING("ProcessNewlyLoadedUObjects")
100 Вызывает LLM_SCOPE(ELLMTag::UObject)
101 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("ProcessNewlyLoadedUObjects"), STAT_ProcessNewlyLoadedUObjects, STATGROUP_ObjectVerbose)
103 Вызывает check(UObjectInitialized())
104 Объявляет — FCompiledInObjectRegistry& Registry = FCompiledInObjectRegistry::Get();
106 Цикл с условием — while (Registry.HasPendingObjects())
108   Вызывает Registry.AddAndHashObjects()
109   Вызывает Registry.FinishConstructingObjects()
110   Вызывает Registry.CreateClassDefaultObjects(InModuleName)
112 Если (!GIsInitialLoad)
114   Вызывает Registry.AssembleReferenceTokenStream()
116 Вызывает Registry.EmptyObjects()
118 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.Broadcast(InModuleName, ECompiledInUObjectsRegisteredStatus::PostCDO)
```

<a id="sym-1242531"></a>

## InitializeConstInitProperties

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 122 · prototype

```
void InitializeConstInitProperties(UStruct * Struct)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242588)

<a id="sym-1242532"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::FCompiledInObjectLinker

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 131 · function

```
UE::CoreUObject::Private::FCompiledInObjectLinker::FCompiledInObjectLinker(TConstArrayView<TConstArrayView<UObject * >> InLinkedModules)
```

AST · строки 131–134

```
132 Инициализирует — : LinkedModules(InLinkedModules)
133 Пустое тело функции.
```

<a id="sym-1242533"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 138 · function

```
void UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer(T & InPtr)
```

AST · строки 138–141

```
140 Вызывает LinkCompiledInObjectPointer(ObjectPtr_Private::Friend::GetHandleRef(InPtr))
```

<a id="sym-1242534"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 143 · function

```
void UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer(FObjectHandle & InHandle)
```

AST · строки 143–151

```
145 Если (InHandle.CompiledInPtr.IsEncodedRef())
147   Объявляет — UObject* Object = FindCompiledInObject(InHandle.CompiledInPtr);
148   Вызывает check(Object)
149   Записывает в InHandle.Pointer значение Object
```

<a id="sym-1242535"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 153 · function

```
void UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer(UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain> & InPtr)
```

AST · строки 153–161

```
155 Если (InPtr.IsEncodedRef())
157   Объявляет — UStruct* Object = FindCompiledInObject<UStruct>(InPtr.CompiledInPtr);
158   Вызывает check(Object)
159   Записывает в InPtr.Pointer значение UE::Private::AsStructBaseChain(Object)
```

<a id="sym-1242536"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 164 · function

```
void UE::CoreUObject::Private::FCompiledInObjectLinker::LinkCompiledInObjectPointer(UE::CodeGen::ConstInit::TCompiledInObjectPtr<T> & InPtr)
```

AST · строки 164–172

```
166 Если (InPtr.IsEncodedRef())
168   Объявляет — T* Object = FindCompiledInObject<T>(InPtr.CompiledInPtr);
169   Вызывает check(Object)
170   Записывает в InPtr.Pointer значение Object
```

<a id="sym-1242537"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::FindCompiledInObject

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 180 · function

```
T * UE::CoreUObject::Private::FCompiledInObjectLinker::FindCompiledInObject(UE::CodeGen::ConstInit::FCompiledInObjectPtr InPtr)
```

AST · строки 180–183

```
182 Возвращает reinterpret_cast<T*>(FindCompiledInObject(InPtr))
```

<a id="sym-1242538"></a>

## UE::CoreUObject::Private::FCompiledInObjectLinker::FindCompiledInObject

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 186 · function

```
UObject * UE::CoreUObject::Private::FCompiledInObjectLinker::FindCompiledInObject(UE::CodeGen::ConstInit::FCompiledInObjectPtr InPtr)
```

AST · строки 186–190

```
188 Объявляет — const UE::CodeGen::ConstInit::FCompiledInObjectReference Decoded = InPtr.GetDecoded();
189 Возвращает LinkedModules[Decoded.ModuleId][Decoded.ObjectId]
```

<a id="sym-1242539"></a>

## FCompiledInObjectRegistry::TList::EmptyObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 196 · function

```
void FCompiledInObjectRegistry::TList::EmptyObjects()
```

Границы Ctags · строки 196–205

```
198 Вызывает checkfSlow(Head == nullptr || (Head == AlreadyAdded && Head == AlreadyConstructed && Head == AlreadyConstructedDefaultObjects), TEXT("Attempting to empty deferred registry when we don't appear to have constructed all objects"))
201 Записывает в Head значение nullptr
202 Записывает в AlreadyAdded значение nullptr
203 Записывает в AlreadyConstructed значение nullptr
204 Записывает в AlreadyConstructedDefaultObjects значение nullptr
```

<a id="sym-1242540"></a>

## FCompiledInObjectRegistry::EmptyObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 207 · function

```
void FCompiledInObjectRegistry::EmptyObjects()
```

AST · строки 207–211

```
209 Вызывает GeneratedObjects.EmptyObjects()
210 Вызывает IntrinsicClasses.EmptyObjects()
```

<a id="sym-1242541"></a>

## FCompiledInObjectRegistry::HasObjectsPendingConstruction

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 213 · function

```
bool FCompiledInObjectRegistry::HasObjectsPendingConstruction() const
```

AST · строки 213–216

```
215 Возвращает GeneratedObjects.HasObjectsPendingConstruction() || IntrinsicClasses.HasObjectsPendingConstruction()
```

<a id="sym-1242542"></a>

## FCompiledInObjectRegistry::HasPendingObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 218 · function

```
bool FCompiledInObjectRegistry::HasPendingObjects() const
```

AST · строки 218–221

```
220 Возвращает GeneratedObjects.HasPendingObjects() || IntrinsicClasses.HasPendingObjects()
```

<a id="sym-1242543"></a>

## FCompiledInObjectRegistry::AdvanceConstruction

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 223 · function

```
FCompiledInObjectRegistry::FIterationMarker FCompiledInObjectRegistry::AdvanceConstruction(EConstructionStep Step)
```

AST · строки 223–226

```
225 Возвращает MakeTuple(GeneratedObjects.AdvanceConstruction(Step), IntrinsicClasses.AdvanceConstruction(Step))
```

<a id="sym-1242544"></a>

## FCompiledInObjectRegistry::Iterate

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 229 · function

```
void FCompiledInObjectRegistry::Iterate(FIterationMarker Stop,FUNCTORS &&...FS)
```

AST · строки 229–248

```
231 Объявляет — auto Dispatch = UE::Overload(Forward<FUNCTORS>(FS)...);
233 Если (std::is_invocable_v<decltype(Dispatch), const FRegisterIntrinsicClass&>)
235   Цикл — for (const FRegisterIntrinsicClass* It = IntrinsicClasses.Head; It != Stop.Get<const FRegisterIntrinsicClass*>(); It = It->ListNext)
237     Вызывает Dispatch(*It)
241 Если (std::is_invocable_v<decltype(Dispatch), const FRegisterCompiledInObjects&>)
243   Цикл — for (const FRegisterCompiledInObjects* It = GeneratedObjects.Head; It != Stop.Get<const FRegisterCompiledInObjects*>(); It = It->ListNext)
245     Вызывает Dispatch(*It)
```

<a id="sym-1242545"></a>

## FCompiledInObjectRegistry::IterateObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 251 · function

```
void FCompiledInObjectRegistry::IterateObjects(FIterationMarker Stop,FUNCTOR && F)
```

AST · строки 251–294

```
253 Вызывает Iterate(Stop, [&F](const FRegisterCompiledInObjects& Generated) { for (UPackage* Package : Generated.Objects.Packages) { F(Package); } for (UClass* Class : Generated.Objects.GetClasses()) { if(Class) { F(Class); } } for (UScriptStruct* Struct : Generated.Objects.GetStructs()) { if (Struct) { F(Struct); } } for (UEnum* Enum : Generated.Objects.GetEnums()) { if (Enum) { F(Enum); } } for (UObject* Obj : Generated.Objects.Others) { if (Obj) { F(Obj); } } }, [&F](const FRegisterIntrinsicClass& Intrinsic) { F(Intrinsic.Class); } )
```

<a id="sym-1242546"></a>

## FCompiledInObjectRegistry::IterateObjects::__anonf11a5f760102

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 255 · function

```
FCompiledInObjectRegistry::IterateObjects::__anonf11a5f760102(const FRegisterCompiledInObjects& Generated)
```

Лямбда AST · строки 255–288

```
254 Захват лямбды — [&F]
256 Перебор — for (UPackage* Package : Generated.Objects.Packages)
258   Вызывает F(Package)
260 Перебор — for (UClass* Class : Generated.Objects.GetClasses())
262   Если (Class)
264     Вызывает F(Class)
267 Перебор — for (UScriptStruct* Struct : Generated.Objects.GetStructs())
269   Если (Struct)
271     Вызывает F(Struct)
274 Перебор — for (UEnum* Enum : Generated.Objects.GetEnums())
276   Если (Enum)
278     Вызывает F(Enum)
281 Перебор — for (UObject* Obj : Generated.Objects.Others)
283   Если (Obj)
285     Вызывает F(Obj)
```

<a id="sym-1242547"></a>

## FCompiledInObjectRegistry::IterateObjects::__anonf11a5f760202

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 290 · function

```
FCompiledInObjectRegistry::IterateObjects::__anonf11a5f760202(const FRegisterIntrinsicClass& Intrinsic)
```

Лямбда AST · строки 290–292

```
289 Захват лямбды — [&F]
291 Вызывает F(Intrinsic.Class)
```

<a id="sym-1242548"></a>

## FCompiledInObjectRegistry::IterateScriptStructs

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 297 · function

```
void FCompiledInObjectRegistry::IterateScriptStructs(FIterationMarker Stop,FUNCTOR && F)
```

AST · строки 297–318

```
299 Вызывает Iterate(Stop, [&F](const FRegisterCompiledInObjects& Generated) { for (UScriptStruct* Struct : Generated.Objects.GetStructs()) { if (Struct) { F(Struct); } } for (UObject* Obj : Generated.Objects.Others) { if(UScriptStruct* Struct = Cast<UScriptStruct>(Obj)) { F(Struct); } } } )
```

<a id="sym-1242549"></a>

## FCompiledInObjectRegistry::IterateScriptStructs::__anonf11a5f760302

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 301 · function

```
FCompiledInObjectRegistry::IterateScriptStructs::__anonf11a5f760302(const FRegisterCompiledInObjects& Generated)
```

Лямбда AST · строки 301–316

```
300 Захват лямбды — [&F]
302 Перебор — for (UScriptStruct* Struct : Generated.Objects.GetStructs())
304   Если (Struct)
306     Вызывает F(Struct)
309 Перебор — for (UObject* Obj : Generated.Objects.Others)
311   Если (UScriptStruct* Struct = Cast<UScriptStruct>(Obj))
313     Вызывает F(Struct)
```

<a id="sym-1242550"></a>

## FCompiledInObjectRegistry::IterateClasses

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 321 · function

```
void FCompiledInObjectRegistry::IterateClasses(FIterationMarker Stop,FUNCTOR && F)
```

AST · строки 321–339

```
323 Вызывает Iterate(Stop, [&F](const FRegisterCompiledInObjects& Generated) { for (UClass* Class : Generated.Objects.GetClasses()) { if (Class) { F(Class); } } }, [&F](const FRegisterIntrinsicClass& Intrinsic) { F(Intrinsic.Class); } )
```

<a id="sym-1242551"></a>

## FCompiledInObjectRegistry::IterateClasses::__anonf11a5f760402

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 325 · function

```
FCompiledInObjectRegistry::IterateClasses::__anonf11a5f760402(const FRegisterCompiledInObjects& Generated)
```

Лямбда AST · строки 325–333

```
324 Захват лямбды — [&F]
326 Перебор — for (UClass* Class : Generated.Objects.GetClasses())
328   Если (Class)
330     Вызывает F(Class)
```

<a id="sym-1242552"></a>

## FCompiledInObjectRegistry::IterateClasses::__anonf11a5f760502

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 335 · function

```
FCompiledInObjectRegistry::IterateClasses::__anonf11a5f760502(const FRegisterIntrinsicClass& Intrinsic)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [&F]
336 Вызывает F(Intrinsic.Class)
```

<a id="sym-1242553"></a>

## FCompiledInObjectRegistry::IterateIntrinsicClasses

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 342 · function

```
void FCompiledInObjectRegistry::IterateIntrinsicClasses(FIterationMarker Stop,FUNCTOR && F)
```

AST · строки 342–349

```
344 Вызывает Iterate(Stop, [&F](const FRegisterIntrinsicClass& Intrinsic) { F(Intrinsic.Class, Intrinsic.Constructor); })
```

<a id="sym-1242554"></a>

## FCompiledInObjectRegistry::IterateIntrinsicClasses::__anonf11a5f760602

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 346 · function

```
FCompiledInObjectRegistry::IterateIntrinsicClasses::__anonf11a5f760602(const FRegisterIntrinsicClass& Intrinsic)
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — [&F]
347 Вызывает F(Intrinsic.Class, Intrinsic.Constructor)
```

<a id="sym-1242555"></a>

## FCompiledInObjectRegistry::AddAndHashObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 352 · function

```
void FCompiledInObjectRegistry::AddAndHashObjects()
```

AST · строки 352–485

```
354 Вызывает SCOPED_BOOT_TIMING("FDeferredRegistry::AddAndHashPendingRegistrants")
355 Объявляет — FIterationMarker Stop = AdvanceConstruction(EConstructionStep::AddObjects);
358 Объявляет — TArray<UClass*> PartialClasses;
359 Вызывает Iterate(Stop, [&](const FRegisterCompiledInObjects& Generated) { for (UE::CoreUObject::Private::FPartialClass* Partial : Generated.Objects.Partials) { UClass* PartialClass = Partial->Class; if (!PartialClass->Partials) { PartialClasses.Add(PartialClass); } Partial->LinkToClass(*PartialClass); } } )
373 Вызывает Algo::Sort(PartialClasses, [](UClass* A, UClass* B) { return B->IsChildOf(A); })
374 Перебор — for (UClass* PartialClass : PartialClasses)
376   Вызывает UE::CoreUObject::Private::ConstructUClassPartials(*PartialClass)
382 Ветка препроцессора — #if !IS_MONOLITHIC
383   Вызывает Iterate(Stop, [this](const FRegisterCompiledInObjects& Reg) { UE::CoreUObject::Private::FCompiledInObjectLinker Linker(Reg.Objects.LinkedModules); for (UPackage* Package : Reg.Objects.Packages) { Package->LinkCompiledInPointerFields(Linker); } for (UClass* Class : Reg.Objects.GetClasses()) { if (Class) { UE::CoreUObject::Private::ConstructUClassPartials(*Class); Class->LinkCompiledInPointerFields(Linker); for (UField* Field = Class->Children; Field; Field = Field->Next) { Field->LinkCompiledInPointerFields(Linker); } } } for (UScriptStruct* Struct: Reg.Objects.GetStructs()) { if (Struct) { Struct->LinkCompiledInPointerFields(Linker); for (UField* Field = Struct->Children; Field; Field = Field->Next) { Field->LinkCompiledInPointerFields(Linker); } } } for (UEnum* Enum : Reg.Objects.GetEnums()) { if (Enum) { Enum->LinkCompiledInPointerFields(Linker); } } for (UObject* Obj : Reg.Objects.Others) { if (Obj) { Obj->LinkCompiledInPointerFields(Linker); } } } )
432 Вызывает IterateObjects(Stop, [](UObject* Obj) { Obj->AddConstInitObject(); // Initialize UStruct and UFunction objects if (UStruct* Struct = Cast<UStruct>(Obj)) { InitializeConstInitProperties(Struct); for (UField* Field = Struct->Children; Field; Field = Field ->Next) { Field->AddConstInitObject(); if (UStruct* InnerStruct = Cast<UStruct>(Field)) { InitializeConstInitProperties(InnerStruct); } } } })
450 Вызывает IterateObjects(Stop, [](UObject* Obj) { // TODO: General purpose interface function for initializing compiled in FNames if (UClass* Class = Cast<UClass>(Obj)) { UE::CoreUObject::Private::ConstructUClassPartials(*Class); // We need to call this again because there might be subclasses to partial classes that has no partials Class->ClassConfigName = FName(Class->CompiledInClassConfigName); // Create TArray of native functions from compiled-in data to maintain API // Note: this needs to be done before native function binding if (Class != UObject::StaticClass()) { TConstArrayView<UE::CodeGen::FClassNativeFunction> CompiledInNativeFunctions = Class->CompiledInNativeFunctions; new (&Class->NativeFunctionLookupTable) TArray<FNativeFunctionLookup>(CompiledInNativeFunctions); // Partials have functions too that needs to be added to the NativeFunctionLookupTable for (UE::CoreUObject::Private::FPartialClass* It = Class->Partials; It ; It = It->NextPartial) { for (UField* Child = It->FirstChild; Child != It->EndChild; Child = Child->Next) { UFunction* Func = (UFunction*)Child; Class->AddNativeFunction(*Func->GetName(), Func->GetNativeFunc()); } } } } else if (USparseDelegateFunction* SparseDelegate = Cast<USparseDelegateFunction>(Obj)) { const UTF8CHAR* OwningClassName = SparseDelegate->CompiledInOwningClassName; const UTF8CHAR* DelegateName = SparseDelegate->CompiledInDelegateName; new (&SparseDelegate->OwningClassName) FName(OwningClassName); // Can this not be inferred from elsewhere...? new (&SparseDelegate->DelegateName) FName(DelegateName); } })
```

<a id="sym-1242556"></a>

## FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760702

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 361 · function

```
FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760702(const FRegisterCompiledInObjects& Generated)
```

Лямбда AST · строки 361–371

```
360 Захват лямбды — [&]
362 Перебор — for (UE::CoreUObject::Private::FPartialClass* Partial : Generated.Objects.Partials)
364   Объявляет — UClass* PartialClass = Partial->Class;
365   Если (!PartialClass->Partials)
367     Вызывает PartialClasses.Add(PartialClass)
369   Вызывает Partial->LinkToClass(*PartialClass)
```

<a id="sym-1242557"></a>

## FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760802

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 373 · function

```
FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760802(UClass* A, UClass* B)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — []
373 Возвращает B->IsChildOf(A)
```

<a id="sym-1242558"></a>

## FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760902

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 385 · function

```
FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760902(const FRegisterCompiledInObjects& Reg)
```

Лямбда AST · строки 385–428

```
384 Захват лямбды — [this]
386 Объявляет — UE::CoreUObject::Private::FCompiledInObjectLinker Linker(Reg.Objects.LinkedModules);
387 Перебор — for (UPackage* Package : Reg.Objects.Packages)
389   Вызывает Package->LinkCompiledInPointerFields(Linker)
391 Перебор — for (UClass* Class : Reg.Objects.GetClasses())
393   Если (Class)
395     Вызывает UE::CoreUObject::Private::ConstructUClassPartials(*Class)
396     Вызывает Class->LinkCompiledInPointerFields(Linker)
397     Цикл — for (UField* Field = Class->Children; Field; Field = Field->Next)
399       Вызывает Field->LinkCompiledInPointerFields(Linker)
403 Перебор — for (UScriptStruct* Struct: Reg.Objects.GetStructs())
405   Если (Struct)
407     Вызывает Struct->LinkCompiledInPointerFields(Linker)
408     Цикл — for (UField* Field = Struct->Children; Field; Field = Field->Next)
410       Вызывает Field->LinkCompiledInPointerFields(Linker)
414 Перебор — for (UEnum* Enum : Reg.Objects.GetEnums())
416   Если (Enum)
418     Вызывает Enum->LinkCompiledInPointerFields(Linker)
421 Перебор — for (UObject* Obj : Reg.Objects.Others)
423   Если (Obj)
425     Вызывает Obj->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242559"></a>

## FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760a02

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 433 · function

```
FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760a02(UObject* Obj)
```

Лямбда AST · строки 433–448

```
432 Захват лямбды — []
434 Вызывает Obj->AddConstInitObject()
436 Если (UStruct* Struct = Cast<UStruct>(Obj))
438   Вызывает InitializeConstInitProperties(Struct)
439   Цикл — for (UField* Field = Struct->Children; Field; Field = Field ->Next)
441     Вызывает Field->AddConstInitObject()
442     Если (UStruct* InnerStruct = Cast<UStruct>(Field))
444       Вызывает InitializeConstInitProperties(InnerStruct)
```

<a id="sym-1242560"></a>

## FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760b02

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 451 · function

```
FCompiledInObjectRegistry::AddAndHashObjects::__anonf11a5f760b02(UObject* Obj)
```

Лямбда AST · строки 451–484

```
450 Захват лямбды — []
453 Если (UClass* Class = Cast<UClass>(Obj))
455   Вызывает UE::CoreUObject::Private::ConstructUClassPartials(*Class)
457   Записывает в Class->ClassConfigName значение FName(Class->CompiledInClassConfigName)
461   Если (Class != UObject::StaticClass())
463     Объявляет — TConstArrayView<UE::CodeGen::FClassNativeFunction> CompiledInNativeFunctions = Class->CompiledInNativeFunctions;
464     Операция — new (&Class->NativeFunctionLookupTable) TArray<FNativeFunctionLookup>(CompiledInNativeFunctions)
467     Цикл — for (UE::CoreUObject::Private::FPartialClass* It = Class->Partials; It ; It = It->NextPartial)
469       Цикл — for (UField* Child = It->FirstChild; Child != It->EndChild; Child = Child->Next)
471         Объявляет — UFunction* Func = (UFunction*)Child;
472         Вызывает Class->AddNativeFunction(*Func->GetName(), Func->GetNativeFunc())
477 Иначе
477   Если (USparseDelegateFunction* SparseDelegate = Cast<USparseDelegateFunction>(Obj))
479     Объявляет — const UTF8CHAR* OwningClassName = SparseDelegate->CompiledInOwningClassName;
480     Объявляет — const UTF8CHAR* DelegateName = SparseDelegate->CompiledInDelegateName;
481     Операция — new (&SparseDelegate->OwningClassName) FName(OwningClassName)
482     Операция — new (&SparseDelegate->DelegateName) FName(DelegateName)
```

<a id="sym-1242561"></a>

## FCompiledInObjectRegistry::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 488 · function

```
void FCompiledInObjectRegistry::AddMetaData(UObject * Object,TConstArrayView<UE::CodeGen::ConstInit::FMetaData> InMetaData)
```

AST · строки 488–498

```
490 Если (InMetaData.Num())
492   Объявляет — FMetaData& MetaData = Object->GetPackage()->GetMetaData();
493   Перебор — for (const UE::CodeGen::ConstInit::FMetaData& MetaDataParam : InMetaData)
495     Вызывает MetaData.SetValue(Object, UTF8_TO_TCHAR(reinterpret_cast<const UTF8CHAR*>(MetaDataParam.NameUTF8)), UTF8_TO_TCHAR(reinterpret_cast<const UTF8CHAR*>(MetaDataParam.ValueUTF8)))
```

<a id="sym-1242562"></a>

## FCompiledInObjectRegistry::GetCompiledInMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 500 · function

```
TConstArrayView<UE::CodeGen::ConstInit::FMetaData> FCompiledInObjectRegistry::GetCompiledInMetaData(UStruct * InStruct)
```

AST · строки 500–506

```
502 Объявляет — TConstArrayView<UE::CodeGen::ConstInit::FMetaData> MetaData = InStruct->CompiledInMetaData;
503 Операция — static_assert(STRUCT_OFFSET(UStruct, CompiledInMetaData) == STRUCT_OFFSET(UStruct, Script));
504 Операция — new (&InStruct->Script) TArray<uint8>()
505 Возвращает MetaData
```

<a id="sym-1242563"></a>

## FCompiledInObjectRegistry::GetCompiledInMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 508 · function

```
TConstArrayView<UE::CodeGen::ConstInit::FMetaData> FCompiledInObjectRegistry::GetCompiledInMetaData(UEnum * InEnum)
```

AST · строки 508–513

```
510 Объявляет — TConstArrayView<UE::CodeGen::ConstInit::FMetaData> MetaData = InEnum->CompiledInMetaData;
511 Записывает в InEnum->CompiledInMetaData значение {}
512 Возвращает MetaData
```

<a id="sym-1242564"></a>

## FCompiledInObjectRegistry::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 516 · function

```
void FCompiledInObjectRegistry::AddMetaData(UStruct * Object)
```

AST · строки 516–521

```
518 Ветка препроцессора — #if WITH_METADATA
519   Вызывает AddMetaData(Object, GetCompiledInMetaData(Object))
```

<a id="sym-1242565"></a>

## FCompiledInObjectRegistry::AddMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 522 · function

```
void FCompiledInObjectRegistry::AddMetaData(UEnum * Object)
```

AST · строки 522–527

```
524 Ветка препроцессора — #if WITH_METADATA
525   Вызывает AddMetaData(Object, GetCompiledInMetaData(Object))
```

<a id="sym-1242566"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 530 · function

```
void FCompiledInObjectRegistry::FinishConstructingObjects()
```

AST · строки 530–711

```
532 Вызывает SCOPED_BOOT_TIMING("FDeferredRegistry::FinishConstructingPendingRegistrants")
533 Объявляет — FIterationMarker Stop = AdvanceConstruction(EConstructionStep::ConstructObjects);
535 Вызывает IterateScriptStructs(Stop, [](UScriptStruct* Struct){ Struct->PrepareCppStructOps(); })
539 Объявляет — auto ConstructScriptStruct = [](UScriptStruct* Struct) { // Get MetaData from union struct fields before linking AddMetaData(Struct); Struct->StaticLink(); if (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Struct)) { VerseStruct->QualifiedName = VerseStruct->CompiledInQualifiedName; } NotifyRegistrationEvent( Struct->GetOutermost()->GetFName(), Struct->GetFName(), ENotifyRegistrationType::NRT_Struct, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Struct ); };
558 Объявляет — auto ConstructDelegate = [](UDelegateFunction* Delegate) { // Get MetaData from union struct fields before linking AddMetaData(Delegate); // ConstructUFunctionInternal Delegate->Bind(); // Bind should no longer be necessary as constinit functions have their native function pointer assigned by UHT Delegate->StaticLink(); if (Delegate->GetOuter() == Delegate->GetPackage()) { // Notify loader of new top level noexport objects like UScriptStruct, UDelegateFunction and USparseDelegateFunction NotifyRegistrationEvent( Delegate->GetPackage()->GetFName(), Delegate->GetFName(), ENotifyRegistrationType::NRT_NoExportObject, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Delegate ); } };
579 Объявляет — auto ConstructFunction = [](UFunction* Function) { // Get MetaData from union struct fields before linking AddMetaData(Function); if (UVerseFunction* VerseFunction = Cast<UVerseFunction>(Function)) { VerseFunction->AlternateName = VerseFunction->CompiledInAlternateNameUTF8; } Function->Bind(); // Bind should no longer be necessary as constinit functions have their native function pointer assigned by UHT Function->StaticLink(); };
590 Объявляет — auto ConstructEnum = [](UEnum* Enum) { // Get MetaData from union struct fields before linking AddMetaData(Enum); Enum->InitializeNames(); if (UVerseEnum* VerseEnum = Cast<UVerseEnum>(Enum)) { VerseEnum->QualifiedName = VerseEnum->CompiledInQualifiedName; } NotifyRegistrationEvent( Enum->GetOutermost()->GetFName(), Enum->GetFName(), ENotifyRegistrationType::NRT_Enum, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Enum ); };
609 Объявляет — auto ConstructObject = [&](UObject* Object) { if (UScriptStruct* Struct = Cast<UScriptStruct>(Object)) { ConstructScriptStruct(Struct); } else if (UDelegateFunction* Delegate = Cast<UDelegateFunction>(Object)) { ConstructDelegate(Delegate); } else if (UFunction* Function = Cast<UFunction>(Object)) { ConstructFunction(Function); } else if (UEnum* Enum = Cast<UEnum>(Object)) { ConstructEnum(Enum); } else { checkf(false, TEXT("Unknown compiled-in object type to construct: %s"), *Object->GetFullName()); } };
633 Вызывает SCOPED_BOOT_TIMING("ConstructNonClassObjects")
634 Вызывает IterateObjects(Stop, UE::Overload( [](UPackage* Package) {}, [](UClass* Class) {}, ConstructObject, ConstructEnum, ConstructFunction, ConstructDelegate, ConstructScriptStruct ))
645 Вызывает SCOPED_BOOT_TIMING("ConstructClasses")
648 Вызывает IterateIntrinsicClasses(Stop, [&](UClass* Class, void (*IntrinsicClassConstructor)()){ IntrinsicClassConstructor(); })
651 Вызывает IterateClasses(Stop ,[&](UClass* Class){ AddMetaData(Class); if (UClass* SuperClass = Class->GetSuperClass()) { checkfSlow(EnumHasAllFlags(Class->ClassFlags, (SuperClass->ClassFlags & CLASS_Inherit)), TEXT("Inheritable flags were not all propagated from %s to %s"), *SuperClass->GetPathName(), *Class->GetPathName()); checkfSlow(EnumHasAllFlags(Class->ClassCastFlags, SuperClass->ClassCastFlags), TEXT("Class cast flags were no tall propagated from %s to %s"), *SuperClass->GetPathName(), *Class->GetPathName()); } Class->ClassFlags |= CLASS_Constructed; // Make sure the reference token stream is empty since it will be reconstructed later on // This should not apply to intrinsic classes since they emit native references before AssembleReferenceTokenStream is called. if ((Class->ClassFlags & CLASS_Intrinsic) != CLASS_Intrinsic) { check((Class->ClassFlags & CLASS_TokenStreamAssembled) != CLASS_TokenStreamAssembled); Class->ReferenceSchema.Reset(); } Class->InitFuncMap(); { TConstArrayView<UE::CodeGen::ConstInit::FClassImplementedInterface> Interfaces = Class->CompiledInInterfaces; if (UVerseClass* VerseClass = Cast<UVerseClass>(Class)) { for (const UE::CodeGen::ConstInit::FClassImplementedInterface& ImplementedInterface : Interfaces) { if (ImplementedInterface.bVerseDirectInterface) { if (UVerseClass* InterfaceClass = CastChecked<UVerseClass>((UClass*)ImplementedInterface.Class, ECastCheckedType::NullAllowed)) { VerseClass->DirectInterfaces.Add(InterfaceClass); } } } } new (&Class->Interfaces) TArray<FImplementedInterface>(); Class->Interfaces.Reserve(Interfaces.Num()); for (const UE::CodeGen::ConstInit::FClassImplementedInterface& Interface : Interfaces) { Class->Interfaces.Emplace(Interface.Class, Interface.PointerOffset, Interface.bImplementedByK2); } } Class->StaticLink(); if (UVerseClass* VerseClass = Cast<UVerseClass>(Class)) { VerseClass->MangledPackageVersePath = VerseClass->CompiledInMangledPackageVersePath; VerseClass->PackageRelativeVersePath = VerseClass->CompiledInPackageRelativeVersePath; } // Initialize functions of classes after the class is constructed for (UField* Field = Class->Children; Field; Field = Field->Next) { ConstructObject(Field); } UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectLoadAllCompiledInDefaultProperties After Registrant %ls %ls", *Class->GetPackage()->GetName(), *Class->GetName()); })
```

<a id="sym-1242567"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760c02

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 535 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760c02(UScriptStruct* Struct)
```

Лямбда AST · строки 535–537

```
535 Захват лямбды — []
536 Вызывает Struct->PrepareCppStructOps()
```

<a id="sym-1242568"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760d02

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 540 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760d02(UScriptStruct* Struct)
```

Лямбда AST · строки 540–557

```
539 Захват лямбды — []
542 Вызывает AddMetaData(Struct)
543 Вызывает Struct->StaticLink()
544 Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Struct))
546   Записывает в VerseStruct->QualifiedName значение VerseStruct->CompiledInQualifiedName
548 Вызывает NotifyRegistrationEvent( Struct->GetOutermost()->GetFName(), Struct->GetFName(), ENotifyRegistrationType::NRT_Struct, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Struct )
```

<a id="sym-1242569"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760e02

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 559 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760e02(UDelegateFunction* Delegate)
```

Лямбда AST · строки 559–578

```
558 Захват лямбды — []
561 Вызывает AddMetaData(Delegate)
563 Вызывает Delegate->Bind()
564 Вызывает Delegate->StaticLink()
565 Если (Delegate->GetOuter() == Delegate->GetPackage())
568   Вызывает NotifyRegistrationEvent( Delegate->GetPackage()->GetFName(), Delegate->GetFName(), ENotifyRegistrationType::NRT_NoExportObject, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Delegate )
```

<a id="sym-1242570"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760f02

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 580 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f760f02(UFunction* Function)
```

Лямбда AST · строки 580–589

```
579 Захват лямбды — []
582 Вызывает AddMetaData(Function)
583 Если (UVerseFunction* VerseFunction = Cast<UVerseFunction>(Function))
585   Записывает в VerseFunction->AlternateName значение VerseFunction->CompiledInAlternateNameUTF8
587 Вызывает Function->Bind()
588 Вызывает Function->StaticLink()
```

<a id="sym-1242571"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761002

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 591 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761002(UEnum* Enum)
```

Лямбда AST · строки 591–608

```
590 Захват лямбды — []
593 Вызывает AddMetaData(Enum)
594 Вызывает Enum->InitializeNames()
595 Если (UVerseEnum* VerseEnum = Cast<UVerseEnum>(Enum))
597   Записывает в VerseEnum->QualifiedName значение VerseEnum->CompiledInQualifiedName
599 Вызывает NotifyRegistrationEvent( Enum->GetOutermost()->GetFName(), Enum->GetFName(), ENotifyRegistrationType::NRT_Enum, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Enum )
```

<a id="sym-1242572"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761102

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 610 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761102(UObject* Object)
```

Лямбда AST · строки 610–631

```
609 Захват лямбды — [&]
611 Если (UScriptStruct* Struct = Cast<UScriptStruct>(Object))
613   Вызывает ConstructScriptStruct(Struct)
615 Иначе
615   Если (UDelegateFunction* Delegate = Cast<UDelegateFunction>(Object))
617     Вызывает ConstructDelegate(Delegate)
619   Иначе
619     Если (UFunction* Function = Cast<UFunction>(Object))
621       Вызывает ConstructFunction(Function)
623     Иначе
623       Если (UEnum* Enum = Cast<UEnum>(Object))
625         Вызывает ConstructEnum(Enum)
627       Иначе
629         Вызывает checkf(false, TEXT("Unknown compiled-in object type to construct: %s"), *Object->GetFullName())
```

<a id="sym-1242573"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761202

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 635 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761202(UPackage* Package)
```

Лямбда AST · строки 635–635

```
635 Захват лямбды — []
635 Пустое тело функции.
```

<a id="sym-1242574"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761302

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 636 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761302(UClass* Class)
```

Лямбда AST · строки 636–636

```
636 Захват лямбды — []
636 Пустое тело функции.
```

<a id="sym-1242575"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761402

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 648 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761402(UClass* Class, void (*IntrinsicClassConstructor)())
```

Лямбда AST · строки 648–650

```
648 Захват лямбды — [&]
649 Вызывает IntrinsicClassConstructor()
```

<a id="sym-1242576"></a>

## FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761502

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 651 · function

```
FCompiledInObjectRegistry::FinishConstructingObjects::__anonf11a5f761502(UClass* Class)
```

Лямбда AST · строки 651–709

```
651 Захват лямбды — [&]
652 Вызывает AddMetaData(Class)
653 Если (UClass* SuperClass = Class->GetSuperClass())
655   Вызывает checkfSlow(EnumHasAllFlags(Class->ClassFlags, (SuperClass->ClassFlags & CLASS_Inherit)), TEXT("Inheritable flags were not all propagated from %s to %s"), *SuperClass->GetPathName(), *Class->GetPathName())
656   Вызывает checkfSlow(EnumHasAllFlags(Class->ClassCastFlags, SuperClass->ClassCastFlags), TEXT("Class cast flags were no tall propagated from %s to %s"), *SuperClass->GetPathName(), *Class->GetPathName())
658 Обновляет Class->ClassFlags операцией |= с CLASS_Constructed
662 Если ((Class->ClassFlags & CLASS_Intrinsic) != CLASS_Intrinsic)
664   Вызывает check((Class->ClassFlags & CLASS_TokenStreamAssembled) != CLASS_TokenStreamAssembled)
665   Вызывает Class->ReferenceSchema.Reset()
668 Вызывает Class->InitFuncMap()
670 Объявляет — TConstArrayView<UE::CodeGen::ConstInit::FClassImplementedInterface> Interfaces = Class->CompiledInInterfaces;
671 Если (UVerseClass* VerseClass = Cast<UVerseClass>(Class))
673   Перебор — for (const UE::CodeGen::ConstInit::FClassImplementedInterface& ImplementedInterface : Interfaces)
675     Если (ImplementedInterface.bVerseDirectInterface)
677       Если (UVerseClass* InterfaceClass = CastChecked<UVerseClass>((UClass*)ImplementedInterface.Class, ECastCheckedType::NullAllowed))
679         Вызывает VerseClass->DirectInterfaces.Add(InterfaceClass)
686 Операция — new (&Class->Interfaces) TArray<FImplementedInterface>()
687 Вызывает Class->Interfaces.Reserve(Interfaces.Num())
688 Перебор — for (const UE::CodeGen::ConstInit::FClassImplementedInterface& Interface : Interfaces)
690   Вызывает Class->Interfaces.Emplace(Interface.Class, Interface.PointerOffset, Interface.bImplementedByK2)
694 Вызывает Class->StaticLink()
696 Если (UVerseClass* VerseClass = Cast<UVerseClass>(Class))
698   Записывает в VerseClass->MangledPackageVersePath значение VerseClass->CompiledInMangledPackageVersePath
699   Записывает в VerseClass->PackageRelativeVersePath значение VerseClass->CompiledInPackageRelativeVersePath
703 Цикл — for (UField* Field = Class->Children; Field; Field = Field->Next)
705   Вызывает ConstructObject(Field)
708 Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "UObjectLoadAllCompiledInDefaultProperties After Registrant %ls %ls", *Class->GetPackage()->GetName(), *Class->GetName())
```

<a id="sym-1242577"></a>

## FCompiledInObjectRegistry::CreateClassDefaultObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 713 · function

```
void FCompiledInObjectRegistry::CreateClassDefaultObjects(FName InModuleName)
```

AST · строки 713–820

```
715 Вызывает TRACE_LOADTIME_REQUEST_GROUP_SCOPE(TEXT("FCompiledInObjectRegistry::CreateClassDefaultObjects"))
716 Вызывает SCOPED_BOOT_TIMING("FCompiledInObjectRegistry::CreateClassDefaultObjects")
718 Объявляет — FIterationMarker Stop = AdvanceConstruction(EConstructionStep::ConstructDefaultObjects);
720 Вызывает FCoreUObjectDelegates::CompiledInUObjectsRegisteredDelegate.Broadcast(InModuleName, ECompiledInUObjectsRegisteredStatus::PreCDO)
722 Объявляет — static FName LongEnginePackageName("/Script/Engine");
724 Объявляет — TArray<UClass*> NewClasses;
725 Объявляет — TArray<UClass*> NewClassesInCoreUObject;
726 Объявляет — TArray<UClass*> NewClassesInEngine;
727 Вызывает IterateClasses(Stop, [&](UClass* Class){ FName PackageName = Class->GetOutermost()->GetFName(); if (PackageName == GLongCoreUObjectPackageName) { NewClassesInCoreUObject.Add(Class); } else if (PackageName == LongEnginePackageName) { NewClassesInEngine.Add(Class); } else { NewClasses.Add(Class); } })
744 Объявляет — auto SortClasses = [](UClass* A, UClass* B) { if (B->IsChildOf(A)) { return true; } return false; };
752 Вызывает Algo::Sort(NewClassesInCoreUObject, SortClasses)
753 Вызывает Algo::Sort(NewClassesInEngine, SortClasses)
754 Вызывает Algo::Sort(NewClasses, SortClasses)
757 Перебор — for (const TArray<UClass*>* Array : {&NewClassesInCoreUObject, &NewClassesInEngine, &NewClasses })
759   Вызывает SCOPED_BOOT_TIMING("NotifyClassFinishedRegistrationEvents")
760   Перебор — for (UClass* Class : *Array)
762     Вызывает NotifyRegistrationEvent( Class->GetPackage()->GetFName(), Class->GetFName(), ENotifyRegistrationType::NRT_Class, ENotifyRegistrationPhase::NRP_Finished, nullptr, false, Class )
774 Если (!NewClassesInCoreUObject.IsEmpty())
776   Вызывает SCOPED_BOOT_TIMING("CoreUObject Classes")
777   Перебор — for (UClass* Class : NewClassesInCoreUObject) // we do these first because we assume these never trigger loads
779     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject Begin %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
780     Вызывает Class->GetDefaultObject()
781     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject End %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
784 Если (!NewClassesInEngine.IsEmpty())
786   Вызывает SCOPED_BOOT_TIMING("Engine Classes")
787   Перебор — for (UClass* Class : NewClassesInEngine) // we do these second because we want to bring the engine up before the game
789     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject Begin %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
790     Вызывает Class->GetDefaultObject()
791     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject End %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
794 Если (!NewClasses.IsEmpty())
796   Вызывает SCOPED_BOOT_TIMING("Other Classes")
797   Перебор — for (UClass* Class : NewClasses)
799     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject Begin %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
800     Вызывает Class->GetDefaultObject()
801     Вызывает UE_LOGF(LogUObjectBootstrap, Verbose, "GetDefaultObject End %ls %ls", *Class->GetOutermost()->GetName(), *Class->GetName())
804 Объявляет — FFeedbackContext& ErrorsFC = UClass::GetDefaultPropertiesFeedbackContext();
805 Если (ErrorsFC.GetNumErrors() || ErrorsFC.GetNumWarnings())
807   Объявляет — TArray<FString> AllErrorsAndWarnings;
808   Вызывает ErrorsFC.GetErrorsAndWarningsAndEmpty(AllErrorsAndWarnings)
810   Объявляет — FString AllInOne;
811   Вызывает UE_LOGF(LogUObjectBootstrap, Warning, "-------------- Default Property warnings and errors:")
812   Перебор — for (const FString& ErrorOrWarning : AllErrorsAndWarnings)
814     Вызывает UE_LOGF(LogUObjectBootstrap, Warning, "%ls", *ErrorOrWarning)
815     Обновляет AllInOne операцией += с ErrorOrWarning
816     Обновляет AllInOne операцией += с TEXT("\n")
818   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( NSLOCTEXT("Core", "DefaultPropertyWarningAndErrors", "Default Property warnings and errors:\n{0}"), FText::FromString( AllInOne ) ) )
```

<a id="sym-1242578"></a>

## FCompiledInObjectRegistry::CreateClassDefaultObjects::__anonf11a5f761602

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 727 · function

```
FCompiledInObjectRegistry::CreateClassDefaultObjects::__anonf11a5f761602(UClass* Class)
```

Лямбда AST · строки 727–741

```
727 Захват лямбды — [&]
728 Объявляет — FName PackageName = Class->GetOutermost()->GetFName();
729 Если (PackageName == GLongCoreUObjectPackageName)
731   Вызывает NewClassesInCoreUObject.Add(Class)
733 Иначе
733   Если (PackageName == LongEnginePackageName)
735     Вызывает NewClassesInEngine.Add(Class)
737   Иначе
739     Вызывает NewClasses.Add(Class)
```

<a id="sym-1242579"></a>

## FCompiledInObjectRegistry::CreateClassDefaultObjects::__anonf11a5f761702

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 745 · function

```
FCompiledInObjectRegistry::CreateClassDefaultObjects::__anonf11a5f761702(UClass* A, UClass* B)
```

Лямбда AST · строки 745–751

```
744 Захват лямбды — []
746 Если (B->IsChildOf(A))
748   Возвращает true
750 Возвращает false
```

<a id="sym-1242580"></a>

## FCompiledInObjectRegistry::AssembleReferenceTokenStream

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 822 · function

```
void FCompiledInObjectRegistry::AssembleReferenceTokenStream()
```

AST · строки 822–832

```
824 Вызывает IterateClasses(FIterationMarker{nullptr, nullptr}, [](UClass* Class) { // Assemble reference token stream for garbage collection/ RTGC. if (!Class->HasAnyFlags(RF_ClassDefaultObject) && !Class->HasAnyClassFlags(CLASS_TokenStreamAssembled)) { Class->AssembleReferenceTokenStream(); } })
```

<a id="sym-1242581"></a>

## FCompiledInObjectRegistry::AssembleReferenceTokenStream::__anonf11a5f761802

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 825 · function

```
FCompiledInObjectRegistry::AssembleReferenceTokenStream::__anonf11a5f761802(UClass* Class)
```

Лямбда AST · строки 825–831

```
824 Захват лямбды — []
827 Если (!Class->HasAnyFlags(RF_ClassDefaultObject) && !Class->HasAnyClassFlags(CLASS_TokenStreamAssembled))
829   Вызывает Class->AssembleReferenceTokenStream()
```

<a id="sym-1242582"></a>

## FRegisterCompiledInObjects::Register

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 838 · function

```
void FRegisterCompiledInObjects::Register()
```

AST · строки 838–841

```
840 Вызывает FCompiledInObjectRegistry::Get().AddObjects(this)
```

<a id="sym-1242583"></a>

## FRegisterIntrinsicClass::Register

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 843 · function

```
void FRegisterIntrinsicClass::Register()
```

AST · строки 843–846

```
845 Вызывает FCompiledInObjectRegistry::Get().AddIntrinsicClass(this)
```

<a id="sym-1242584"></a>

## FCompiledInObjectRegistry::AddObjects

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 848 · function

```
void FCompiledInObjectRegistry::AddObjects(FRegisterCompiledInObjects * Info)
```

AST · строки 848–853

```
851 Записывает в Info->ListNext значение GeneratedObjects.Head
852 Записывает в GeneratedObjects.Head значение Info
```

<a id="sym-1242585"></a>

## FCompiledInObjectRegistry::AddIntrinsicClass

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 855 · function

```
void FCompiledInObjectRegistry::AddIntrinsicClass(FRegisterIntrinsicClass * Info)
```

AST · строки 855–860

```
858 Записывает в Info->ListNext значение IntrinsicClasses.Head
859 Записывает в IntrinsicClasses.Head значение Info
```

<a id="sym-1242586"></a>

## FField::InitializeConstInitField

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 863 · function

```
void FField::InitializeConstInitField(FField * InOwner)
```

AST · строки 863–883

```
865 Ветка препроцессора — #if DO_GUARD_SLOW
866   Объявляет — bool bFound = false;
867   Цикл — for (FField* ExistingOwner = Owner.ToFieldUnsafe(); ExistingOwner; ExistingOwner = ExistingOwner->Owner.ToFieldUnsafe())
869     Если (ExistingOwner == InOwner)
871       Записывает в bFound значение true
872       Выходит из ближайшего цикла или switch — break;
875   Вызывает checkSlow(bFound)
877 Записывает в Owner значение FFieldVariant(Owner.ToFieldUnsafe())
878 Вызывает checkSlow(!Owner.IsUObject())
879 Вызывает checkSlow((void*)NameTempUTF8 != (void*)GetFieldClassPrivate())
880 Записывает в NamePrivate значение NameTempUTF8
881 Записывает в ClassPrivate значение GetFieldClassPrivate()
882 Вызывает checkSlow(ClassPrivate != nullptr)
```

<a id="sym-1242587"></a>

## FField::InitializeConstInitField

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 885 · function

```
void FField::InitializeConstInitField(UObject * InOwner)
```

AST · строки 885–894

```
887 Вызывает checkSlow(Owner.GetRawPointer() == InOwner)
888 Записывает в Owner значение FFieldVariant(Owner.ToUObjectUnsafe())
889 Вызывает checkSlow(Owner.IsUObject())
890 Вызывает checkSlow((void*)NameTempUTF8 != (void*)GetFieldClassPrivate())
891 Записывает в NamePrivate значение NameTempUTF8
892 Записывает в ClassPrivate значение GetFieldClassPrivate()
893 Вызывает checkSlow(ClassPrivate != nullptr)
```

<a id="sym-1242588"></a>

## InitializeConstInitProperties

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 896 · function

```
void InitializeConstInitProperties(UStruct * Struct)
```

AST · строки 896–911

```
898 Вызывает checkSlow(Struct->IsA<UObject>())
899 Объявляет — TArray<FField*> InnerFields;
900 Цикл — for (FProperty* Property = static_cast<FProperty*>(Struct->ChildProperties); Property; Property = static_cast<FProperty*>(Property->Next))
902   Вызывает checkfSlow(Property->InternalGetOwnerAsUObjectUnsafe() == Struct, TEXT("ChildProperties linked list should only contain fields from a single struct in a hierarchy"))
903   Вызывает Property->InitializeConstInitProperty(Struct)
904   Вызывает InnerFields.Reset()
905   Вызывает Property->GetInnerFields(InnerFields)
906   Перебор — for (FField* Inner : InnerFields)
908     Вызывает static_cast<FProperty*>(Inner)->InitializeConstInitProperty(Property)
```

<a id="sym-1242589"></a>

## FProperty::InitializeConstInitProperty

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 913 · function

```
void FProperty::InitializeConstInitProperty(UStruct * InStructOwner)
```

AST · строки 913–924

```
915 Вызывает InitializeConstInitField(InStructOwner)
916 Если (RepNotifyFuncNameUTF8)
918   Записывает в RepNotifyFunc значение FName(RepNotifyFuncNameUTF8)
919   Записывает в DestructorLinkNext значение nullptr
921 Ветка препроцессора — #if WITH_METADATA
922   Вызывает InitializeMetaData()
```

<a id="sym-1242590"></a>

## FProperty::InitializeConstInitProperty

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 926 · function

```
void FProperty::InitializeConstInitProperty(FProperty * InPropertyOwner)
```

AST · строки 926–937

```
928 Вызывает InitializeConstInitField(InPropertyOwner)
929 Если (RepNotifyFuncNameUTF8)
931   Записывает в RepNotifyFunc значение FName(RepNotifyFuncNameUTF8)
932   Записывает в DestructorLinkNext значение nullptr
934 Ветка препроцессора — #if WITH_METADATA
935   Вызывает InitializeMetaData()
```

<a id="sym-1242591"></a>

## FProperty::InitializeMetaData

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 940 · function

```
void FProperty::InitializeMetaData()
```

AST · строки 940–952

```
942 Объявляет — TConstArrayView<UE::CodeGen::ConstInit::FMetaData> MetaDataArray = MakeArrayView(MetaDataParams, NumMetaDataParams);
944 Записывает в PropertyLinkNext значение nullptr
945 Ветка препроцессора — #if WITH_EDITORONLY_DATA
946   Записывает в IndexInOwner значение INDEX_NONE
948 Перебор — for (const UE::CodeGen::ConstInit::FMetaData& MetaDataData : MetaDataArray)
950   Вызывает SetMetaData(FName(MetaDataData.NameUTF8), UTF8_TO_TCHAR(MetaDataData.ValueUTF8))
```

<a id="sym-1242592"></a>

## UObjectBase::AddConstInitObject

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 959 · function

```
void UObjectBase::AddConstInitObject()
```

AST · строки 959–968

```
961 Объявляет — FName Name = GetUninitializedName();
962 Вызывает AddObject(Name, EInternalObjectFlags::None)
963 Обновляет ObjectFlags операцией &= с ~RF_NeedInitialization
964 Вызывает GUObjectArray.IndexToObject(InternalIndex)->ClearFlags(EInternalObjectFlags::PendingConstruction)
965 Вызывает check(!GUObjectArray.IsDisregardForGC(this) || GUObjectArray.IndexToObject(InternalIndex)->IsRootSet())
966 Вызывает checkSlow(ClassPrivate)
967 Вызывает checkSlow(!(OuterPrivate) != !(ClassPrivate->IsChildOf<UPackage>()))
```

<a id="sym-1242593"></a>

## UObjectBase::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 971 · function

```
void UObjectBase::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 971–975

```
973 Вызывает Linker.LinkCompiledInObjectPointer(ClassPrivate)
974 Вызывает Linker.LinkCompiledInObjectPointer(OuterPrivate)
```

<a id="sym-1242594"></a>

## UField::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 977 · function

```
void UField::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 977–981

```
979 Вызывает Super::LinkCompiledInPointerFields(Linker)
980 Вызывает Linker.LinkCompiledInObjectPointer(Next)
```

<a id="sym-1242595"></a>

## UStruct::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 983 · function

```
void UStruct::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 983–998

```
985 Вызывает Super::LinkCompiledInPointerFields(Linker)
986 Вызывает Linker.LinkCompiledInObjectPointer(SuperStruct)
987 Ветка препроцессора — #if USTRUCT_FAST_ISCHILDOF_IMPL == USTRUCT_ISCHILDOF_STRUCTARRAY
988   Цикл — for (int32 i=0; i <= NumStructBasesInChainMinusOne; ++i)
990     Объявляет — UE::CodeGen::ConstInit::TCompiledInObjectPtr<const FStructBaseChain>& CompiledInPtr = CompiledInBases[i];
991     Вызывает Linker.LinkCompiledInObjectPointer(CompiledInPtr)
994 Цикл — for (FField* Prop = ChildProperties; Prop; Prop = Prop->Next)
996   Вызывает Prop->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242596"></a>

## UClass::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1000 · function

```
void UClass::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1000–1009

```
1002 Вызывает Super::LinkCompiledInPointerFields(Linker)
1003 Вызывает Linker.LinkCompiledInObjectPointer(ClassWithin)
1004 Вызывает Linker.LinkCompiledInObjectPointer(SparseClassDataStruct)
1005 Перебор — for (UE::CodeGen::ConstInit::FClassImplementedInterface& Interface : CompiledInInterfaces)
1007   Вызывает Linker.LinkCompiledInObjectPointer(Interface.Class)
```

<a id="sym-1242597"></a>

## FField::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1011 · function

```
void FField::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1011–1013

```
1012 Пустое тело функции.
```

<a id="sym-1242598"></a>

## FByteProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1015 · function

```
void FByteProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1015–1019

```
1017 Вызывает Super::LinkCompiledInPointerFields(Linker)
1018 Вызывает Linker.LinkCompiledInObjectPointer(Enum)
```

<a id="sym-1242599"></a>

## FObjectPropertyBase::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1021 · function

```
void FObjectPropertyBase::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1021–1025

```
1023 Вызывает Super::LinkCompiledInPointerFields(Linker)
1024 Вызывает Linker.LinkCompiledInObjectPointer(PropertyClass)
```

<a id="sym-1242600"></a>

## FClassProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1027 · function

```
void FClassProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1027–1031

```
1029 Вызывает Super::LinkCompiledInPointerFields(Linker)
1030 Вызывает Linker.LinkCompiledInObjectPointer(MetaClass)
```

<a id="sym-1242601"></a>

## FSoftClassProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1033 · function

```
void FSoftClassProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1033–1037

```
1035 Вызывает Super::LinkCompiledInPointerFields(Linker)
1036 Вызывает Linker.LinkCompiledInObjectPointer(MetaClass)
```

<a id="sym-1242602"></a>

## FInterfaceProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1039 · function

```
void FInterfaceProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1039–1043

```
1041 Вызывает Super::LinkCompiledInPointerFields(Linker)
1042 Вызывает Linker.LinkCompiledInObjectPointer(InterfaceClass)
```

<a id="sym-1242603"></a>

## FStructProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1045 · function

```
void FStructProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1045–1049

```
1047 Вызывает Super::LinkCompiledInPointerFields(Linker)
1048 Вызывает Linker.LinkCompiledInObjectPointer(Struct)
```

<a id="sym-1242604"></a>

## FDelegateProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1051 · function

```
void FDelegateProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1051–1055

```
1053 Вызывает Super::LinkCompiledInPointerFields(Linker)
1054 Вызывает Linker.LinkCompiledInObjectPointer(SignatureFunction)
```

<a id="sym-1242605"></a>

## FMulticastDelegateProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1057 · function

```
void FMulticastDelegateProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1057–1061

```
1059 Вызывает Super::LinkCompiledInPointerFields(Linker)
1060 Вызывает Linker.LinkCompiledInObjectPointer(SignatureFunction)
```

<a id="sym-1242606"></a>

## FEnumProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1063 · function

```
void FEnumProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1063–1068

```
1065 Вызывает Super::LinkCompiledInPointerFields(Linker)
1066 Вызывает Linker.LinkCompiledInObjectPointer(Enum)
1067 Вызывает UnderlyingProp->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242607"></a>

## FMapProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1070 · function

```
void FMapProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1070–1075

```
1072 Вызывает Super::LinkCompiledInPointerFields(Linker)
1073 Вызывает KeyProp->LinkCompiledInPointerFields(Linker)
1074 Вызывает ValueProp->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242608"></a>

## FSetProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1077 · function

```
void FSetProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1077–1081

```
1079 Вызывает Super::LinkCompiledInPointerFields(Linker)
1080 Вызывает ElementProp->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242609"></a>

## FArrayProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1083 · function

```
void FArrayProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1083–1087

```
1085 Вызывает Super::LinkCompiledInPointerFields(Linker)
1086 Вызывает Inner->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242610"></a>

## FFieldPathProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1089 · function

```
void FFieldPathProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1089–1094

```
1091 Вызывает Super::LinkCompiledInPointerFields(Linker)
1092 Объявляет — FName FieldClassName(PropertyClassName);
1093 Записывает в PropertyClass значение FFieldClass::GetNameToFieldClassMap().FindRef(FieldClassName)
```

<a id="sym-1242611"></a>

## FOptionalProperty::LinkCompiledInPointerFields

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1096 · function

```
void FOptionalProperty::LinkCompiledInPointerFields(UE::CoreUObject::Private::FCompiledInObjectLinker & Linker)
```

AST · строки 1096–1100

```
1098 Вызывает Super::LinkCompiledInPointerFields(Linker)
1099 Вызывает ValueProperty->LinkCompiledInPointerFields(Linker)
```

<a id="sym-1242612"></a>

## UClass::InitFuncMap

Source/Runtime/CoreUObject/Private/UObject/CompiledInUObjectInit.cpp, строка 1103 · function

```
void UClass::InitFuncMap()
```

AST · строки 1103–1123

```
1107 Объявляет — FUClassFuncScopeWriteLock ScopeLock(FuncMapLock);
1108 Цикл — for (UField* Field = Children; Field; Field = Field->Next)
1110   Если (UFunction* Function = Cast<UFunction>(Field))
1112     Вызывает FuncMap.Add(Function->GetFName(), Function)
1117 Ветка препроцессора — #if DO_CHECK
1119   Объявляет — FUClassFuncScopeWriteLock ScopeLock(AllFunctionsCacheLock);
1120   Вызывает check(AllFunctionsCache.IsEmpty())
```

<a id="sym-1242613"></a>

## ConstructorHelpersInternal::FindOrLoadObject

Source/Runtime/CoreUObject/Private/UObject/ConstructorHelpers.cpp, строка 10 · function

```
UPackage * ConstructorHelpersInternal::FindOrLoadObject(FString & PathName,uint32 LoadFlags)
```

AST · строки 10–32

```
13 Объявляет — int32 PackageDelimPos = INDEX_NONE;
14 Вызывает PathName.FindChar(TCHAR('.'), PackageDelimPos)
15 Если (PackageDelimPos != INDEX_NONE)
17   Вызывает PathName.RemoveAt(PackageDelimPos, EAllowShrinking::No)
21 Объявляет — UPackage* PackagePtr = FindPackage(nullptr, *PathName);
22 Если (!PackagePtr)
25   Записывает в PackagePtr значение LoadPackage(nullptr, *PathName, LoadFlags)
27 Если (PackagePtr)
29   Вызывает PackagePtr->AddToRoot()
31 Возвращает PackagePtr
```

<a id="sym-1242614"></a>

## CookedMetaDataUtil::Internal::PrepareCookedMetaDataForPurge

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 14 · function

```
void CookedMetaDataUtil::Internal::PrepareCookedMetaDataForPurge(UObject * CookedMetaDataPtr)
```

AST · строки 14–25

```
17 Если (!CookedMetaDataPtr->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
19   Объявляет — FNameBuilder BaseMetaDataName(CookedMetaDataPtr->GetFName());
20   Операция — BaseMetaDataName << TEXT("_PURGED")
21   Вызывает CookedMetaDataPtr->Rename(FNameBuilder(MakeUniqueObjectName(CookedMetaDataPtr->GetOuter(), CookedMetaDataPtr->GetClass(), FName(BaseMetaDataName))).ToString(), nullptr, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional | REN_AllowPackageLinkerMismatch)
24 Вызывает CookedMetaDataPtr->ClearFlags(RF_Standalone | RF_Public)
```

<a id="sym-1242615"></a>

## CookedMetaDataUtil::Internal::PreloadCookedMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 28 · function

```
void CookedMetaDataUtil::Internal::PreloadCookedMetaData(CookedMetaDataType * CookedMetaDataPtr)
```

AST · строки 28–40

```
30 Ветка препроцессора — #if WITH_METADATA
31   Вызывает checkf(CookedMetaDataPtr->GetPackage()->HasAnyPackageFlags(PKG_Cooked), TEXT("Cooked meta-data should only be loaded for a cooked package!"))
33   Если (CookedMetaDataOuterType* Owner = CastChecked<CookedMetaDataOuterType>(CookedMetaDataPtr->GetOuter()))
35     Вызывает Owner->ConditionalPreload()
36     Вызывает CookedMetaDataPtr->ApplyMetaData(Owner)
37     Вызывает PrepareCookedMetaDataForPurge(CookedMetaDataPtr)
```

<a id="sym-1242616"></a>

## CookedMetaDataUtil::Internal::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 42 · function

```
void CookedMetaDataUtil::Internal::GetInnerFields(const FField * OuterField,TArray<FField *,TInlineAllocator<2>> & OutInnerFields)
```

AST · строки 42–63

```
44 Вызывает OutInnerFields.Reset()
46 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(OuterField))
48   Вызывает OutInnerFields.Emplace(ArrayProperty->Inner)
50 Иначе
50   Если (const FSetProperty* SetProperty = CastField<FSetProperty>(OuterField))
52     Вызывает OutInnerFields.Emplace(SetProperty->ElementProp)
54   Иначе
54     Если (const FMapProperty* MapProperty = CastField<FMapProperty>(OuterField))
56       Вызывает OutInnerFields.Emplace(MapProperty->KeyProp)
57       Вызывает OutInnerFields.Emplace(MapProperty->ValueProp)
59     Иначе
59       Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(OuterField))
61         Вызывает OutInnerFields.Emplace(OptionalProperty->GetValueProperty())
```

<a id="sym-1242617"></a>

## FFieldCookedMetaDataKey::FFieldCookedMetaDataKey

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 67 · function

```
FFieldCookedMetaDataKey::FFieldCookedMetaDataKey()
```

Передаёт управление FieldPath.Reserve с аргументами 2. Сам вызов записан как отдельная инструкция.

AST · строки 67–72

```
71 Вызывает FieldPath.Reserve(2)
```

<a id="sym-1242618"></a>

## FObjectCookedMetaDataStore::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 74 · function

```
bool FObjectCookedMetaDataStore::HasMetaData() const
```

AST · строки 74–77

```
76 Возвращает ObjectMetaData.Num() > 0
```

<a id="sym-1242619"></a>

## FObjectCookedMetaDataStore::CacheMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 79 · function

```
void FObjectCookedMetaDataStore::CacheMetaData(const UObject * SourceObject)
```

AST · строки 79–93

```
81 Вызывает ObjectMetaData.Reset()
83 Ветка препроцессора — #if WITH_METADATA
84   Если (UPackage* SourcePackage = SourceObject->GetPackage())
86     Объявляет — const FMetaData& SourceMetaData = SourcePackage->GetMetaData();
87     Если (const TMap<FName, FString>* SourceObjectMetaData = SourceMetaData.ObjectMetaDataMap.Find(SourceObject))
89       Записывает в ObjectMetaData значение *SourceObjectMetaData
```

<a id="sym-1242620"></a>

## FObjectCookedMetaDataStore::ApplyMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 95 · function

```
void FObjectCookedMetaDataStore::ApplyMetaData(UObject * TargetObject) const
```

AST · строки 95–104

```
97 Ветка препроцессора — #if WITH_METADATA
98   Если (UPackage* TargetPackage = TargetObject->GetPackage())
100     Объявляет — FMetaData& TargetMetaData = TargetPackage->GetMetaData();
101     Вызывает TargetMetaData.ObjectMetaDataMap.FindOrAdd(TargetObject).Append(ObjectMetaData)
```

<a id="sym-1242621"></a>

## FFieldCookedMetaDataStore::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 107 · function

```
bool FFieldCookedMetaDataStore::HasMetaData() const
```

AST · строки 107–110

```
109 Возвращает FieldMetaData.Num() > 0 || SubFieldMetaData.Num() > 0
```

<a id="sym-1242622"></a>

## FFieldCookedMetaDataStore::CacheMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 112 · function

```
void FFieldCookedMetaDataStore::CacheMetaData(const FField * SourceField)
```

AST · строки 112–121

```
114 Вызывает FieldMetaData.Reset()
115 Вызывает SubFieldMetaData.Reset()
117 Ветка препроцессора — #if WITH_METADATA
118   Объявляет — FFieldCookedMetaDataKey SubFieldMapKey;
119   Вызывает CacheFieldMetaDataInternal(SourceField, FieldMetaData, SubFieldMapKey)
```

<a id="sym-1242623"></a>

## FFieldCookedMetaDataStore::ApplyMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 123 · function

```
void FFieldCookedMetaDataStore::ApplyMetaData(FField * TargetField) const
```

AST · строки 123–129

```
125 Ветка препроцессора — #if WITH_METADATA
126   Объявляет — FFieldCookedMetaDataKey SubFieldMapKey;
127   Вызывает ApplyFieldMetaDataInternal(TargetField, FieldMetaData, SubFieldMapKey)
```

<a id="sym-1242624"></a>

## FFieldCookedMetaDataStore::CacheFieldMetaDataInternal

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 131 · function

```
void FFieldCookedMetaDataStore::CacheFieldMetaDataInternal(const FField * SourceField,TMap<FName,FString> & TargetFieldMetaData,FFieldCookedMetaDataKey & SubFieldMapKey)
```

AST · строки 131–155

```
133 Ветка препроцессора — #if WITH_METADATA
134   Если (const TMap<FName, FString>* SourceFieldMetaData = SourceField->GetMetaDataMap())
136     Записывает в TargetFieldMetaData значение *SourceFieldMetaData
139   Объявляет — TArray<FField*, TInlineAllocator<2>> InnerFields;
140   Вызывает CookedMetaDataUtil::Internal::GetInnerFields(SourceField, InnerFields)
141   Перебор — for (FField* InnerField : InnerFields)
143     Объявляет — const TMap<FName, FString>* InnerFieldMetaData = InnerField->GetMetaDataMap();
144     Если (!InnerFieldMetaData || InnerFieldMetaData->IsEmpty())
147       Переходит к следующей итерации — continue;
150     Объявляет — FFieldCookedMetaDataKey InnerFieldMapKey(SubFieldMapKey);
151     Вызывает InnerFieldMapKey.FieldPath.Emplace(InnerField->GetFName())
152     Вызывает CacheFieldMetaDataInternal(InnerField, SubFieldMetaData.Emplace(InnerFieldMapKey).MetaData, InnerFieldMapKey)
```

<a id="sym-1242625"></a>

## FFieldCookedMetaDataStore::ApplyFieldMetaDataInternal

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 157 · function

```
void FFieldCookedMetaDataStore::ApplyFieldMetaDataInternal(FField * TargetField,const TMap<FName,FString> & SourceFieldMetaData,FFieldCookedMetaDataKey & SubFieldMapKey) const
```

AST · строки 157–174

```
159 Ветка препроцессора — #if WITH_METADATA
160   Вызывает TargetField->AppendMetaData(SourceFieldMetaData)
162   Объявляет — TArray<FField*, TInlineAllocator<2>> InnerFields;
163   Вызывает CookedMetaDataUtil::Internal::GetInnerFields(TargetField, InnerFields)
164   Перебор — for (FField* InnerField : InnerFields)
166     Объявляет — FFieldCookedMetaDataKey InnerFieldMapKey(SubFieldMapKey);
167     Вызывает InnerFieldMapKey.FieldPath.Emplace(InnerField->GetFName())
168     Если (const FFieldCookedMetaDataValue* InnerFieldMetaDataValue = SubFieldMetaData.Find(InnerFieldMapKey))
170       Вызывает ApplyFieldMetaDataInternal(InnerField, InnerFieldMetaDataValue->MetaData, InnerFieldMapKey)
```

<a id="sym-1242626"></a>

## FStructCookedMetaDataStore::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 176 · function

```
bool FStructCookedMetaDataStore::HasMetaData() const
```

AST · строки 176–180

```
178 Возвращает ObjectMetaData.HasMetaData() || PropertiesMetaData.Num() > 0
```

<a id="sym-1242627"></a>

## FStructCookedMetaDataStore::CacheMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 182 · function

```
void FStructCookedMetaDataStore::CacheMetaData(const UStruct * SourceStruct)
```

AST · строки 182–196

```
184 Вызывает ObjectMetaData.CacheMetaData(SourceStruct)
186 Цикл — for (TFieldIterator<const FProperty> SourcePropertyIt(SourceStruct, EFieldIterationFlags::None); SourcePropertyIt; ++SourcePropertyIt)
188   Объявляет — FFieldCookedMetaDataStore SourcePropertyMetaData;
189   Вызывает SourcePropertyMetaData.CacheMetaData(*SourcePropertyIt)
191   Если (SourcePropertyMetaData.HasMetaData())
193     Вызывает PropertiesMetaData.Add(SourcePropertyIt->GetFName(), MoveTemp(SourcePropertyMetaData))
```

<a id="sym-1242628"></a>

## FStructCookedMetaDataStore::ApplyMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 198 · function

```
void FStructCookedMetaDataStore::ApplyMetaData(UStruct * TargetStruct) const
```

AST · строки 198–209

```
200 Вызывает ObjectMetaData.ApplyMetaData(TargetStruct)
202 Цикл — for (TFieldIterator<FProperty> TargetPropertyIt(TargetStruct, EFieldIterationFlags::None); TargetPropertyIt; ++TargetPropertyIt)
204   Если (const FFieldCookedMetaDataStore* TargetPropertyMetaData = PropertiesMetaData.Find(TargetPropertyIt->GetFName()))
206     Вызывает TargetPropertyMetaData->ApplyMetaData(*TargetPropertyIt)
```

<a id="sym-1242629"></a>

## UEnumCookedMetaData::Serialize

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 211 · function

```
void UEnumCookedMetaData::Serialize(FArchive & Ar)
```

AST · строки 211–219

```
213 Вызывает Super::Serialize(Ar)
215 Если (Ar.IsLoading())
217   Вызывает CookedMetaDataUtil::Internal::PreloadCookedMetaData<UEnum, UEnumCookedMetaData>(this)
```

<a id="sym-1242630"></a>

## UEnumCookedMetaData::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 221 · function

```
bool UEnumCookedMetaData::HasMetaData() const
```

Возвращает результат EnumMetaData.HasMetaData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает EnumMetaData.HasMetaData()
```

<a id="sym-1242631"></a>

## UEnumCookedMetaData::CacheMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 226 · function

```
void UEnumCookedMetaData::CacheMetaData(const UEnum * SourceEnum)
```

Передаёт управление EnumMetaData.CacheMetaData с аргументами SourceEnum. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает EnumMetaData.CacheMetaData(SourceEnum)
```

<a id="sym-1242632"></a>

## UEnumCookedMetaData::ApplyMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 231 · function

```
void UEnumCookedMetaData::ApplyMetaData(UEnum * TargetEnum) const
```

Передаёт управление EnumMetaData.ApplyMetaData с аргументами TargetEnum. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает EnumMetaData.ApplyMetaData(TargetEnum)
```

<a id="sym-1242633"></a>

## UStructCookedMetaData::Serialize

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 236 · function

```
void UStructCookedMetaData::Serialize(FArchive & Ar)
```

AST · строки 236–244

```
238 Вызывает Super::Serialize(Ar)
240 Если (Ar.IsLoading())
242   Вызывает CookedMetaDataUtil::Internal::PreloadCookedMetaData<UScriptStruct, UStructCookedMetaData>(this)
```

<a id="sym-1242634"></a>

## UStructCookedMetaData::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 246 · function

```
bool UStructCookedMetaData::HasMetaData() const
```

Возвращает результат StructMetaData.HasMetaData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает StructMetaData.HasMetaData()
```

<a id="sym-1242635"></a>

## UStructCookedMetaData::CacheMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 251 · function

```
void UStructCookedMetaData::CacheMetaData(const UScriptStruct * SourceStruct)
```

Передаёт управление StructMetaData.CacheMetaData с аргументами SourceStruct. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает StructMetaData.CacheMetaData(SourceStruct)
```

<a id="sym-1242636"></a>

## UStructCookedMetaData::ApplyMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 256 · function

```
void UStructCookedMetaData::ApplyMetaData(UScriptStruct * TargetStruct) const
```

Передаёт управление StructMetaData.ApplyMetaData с аргументами TargetStruct. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает StructMetaData.ApplyMetaData(TargetStruct)
```

<a id="sym-1242637"></a>

## UClassCookedMetaData::Serialize

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 262 · function

```
void UClassCookedMetaData::Serialize(FArchive & Ar)
```

AST · строки 262–270

```
264 Вызывает Super::Serialize(Ar)
266 Если (Ar.IsLoading())
268   Вызывает CookedMetaDataUtil::Internal::PreloadCookedMetaData<UClass, UClassCookedMetaData>(this)
```

<a id="sym-1242638"></a>

## UClassCookedMetaData::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 272 · function

```
bool UClassCookedMetaData::HasMetaData() const
```

AST · строки 272–276

```
274 Возвращает ClassMetaData.HasMetaData() || FunctionsMetaData.Num() > 0
```

<a id="sym-1242639"></a>

## UClassCookedMetaData::CacheMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 278 · function

```
void UClassCookedMetaData::CacheMetaData(const UClass * SourceClass)
```

AST · строки 278–292

```
280 Вызывает ClassMetaData.CacheMetaData(SourceClass)
282 Цикл — for (TFieldIterator<const UFunction> SourceFunctionIt(SourceClass, EFieldIterationFlags::None); SourceFunctionIt; ++SourceFunctionIt)
284   Объявляет — FStructCookedMetaDataStore SourceFunctionMetaData;
285   Вызывает SourceFunctionMetaData.CacheMetaData(*SourceFunctionIt)
287   Если (SourceFunctionMetaData.HasMetaData())
289     Вызывает FunctionsMetaData.Add(SourceFunctionIt->GetFName(), MoveTemp(SourceFunctionMetaData))
```

<a id="sym-1242640"></a>

## UClassCookedMetaData::ApplyMetaData

Source/Runtime/CoreUObject/Private/UObject/CookedMetaData.cpp, строка 294 · function

```
void UClassCookedMetaData::ApplyMetaData(UClass * TargetClass) const
```

AST · строки 294–305

```
296 Вызывает ClassMetaData.ApplyMetaData(TargetClass)
298 Цикл — for (TFieldIterator<UFunction> TargetFunctionIt(TargetClass, EFieldIterationFlags::None); TargetFunctionIt; ++TargetFunctionIt)
300   Если (const FStructCookedMetaDataStore* TargetFunctionMetaData = FunctionsMetaData.Find(TargetFunctionIt->GetFName()))
302     Вызывает TargetFunctionMetaData->ApplyMetaData(*TargetFunctionIt)
```

<a id="sym-1242641"></a>

## UClassRegisterAllCompiledInClasses

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 23 · prototype

```
void UClassRegisterAllCompiledInClasses()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1101](symbols-1249.md#sym-1248139)

<a id="sym-1242642"></a>

## IsInAsyncLoadingThreadCoreUObjectInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 24 · prototype

```
bool IsInAsyncLoadingThreadCoreUObjectInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242643"></a>

## IsAsyncLoadingCoreUObjectInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 25 · prototype

```
bool IsAsyncLoadingCoreUObjectInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242644"></a>

## SuspendAsyncLoadingInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 26 · prototype

```
void SuspendAsyncLoadingInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242645"></a>

## ResumeAsyncLoadingInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 27 · prototype

```
void ResumeAsyncLoadingInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242646"></a>

## IsAsyncLoadingSuspendedInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 28 · prototype

```
bool IsAsyncLoadingSuspendedInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242647"></a>

## IsAsyncLoadingMultithreadedCoreUObjectInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 29 · prototype

```
bool IsAsyncLoadingMultithreadedCoreUObjectInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242648"></a>

## GetLoaderTypeInternal

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 30 · prototype

```
ELoaderType GetLoaderTypeInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1242649"></a>

## FCoreUObjectModule::RouteRuntimeMessageToBP

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 36 · function

```
void FCoreUObjectModule::RouteRuntimeMessageToBP(ELogVerbosity::Type Verbosity,const ANSICHAR * FileName,int32 LineNumber,const FText & Message)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if UE_RAISE_RUNTIME_ERRORS && !NO_LOGGING
39   Вызывает check((Verbosity == ELogVerbosity::Error) || (Verbosity == ELogVerbosity::Warning))
40   Вызывает FMsg::Logf_Internal(FileName, LineNumber, LogScript.GetCategoryName(), Verbosity, TEXT("%s(%d): Runtime %s: \"%s\""), ANSI_TO_TCHAR(FileName), LineNumber, (Verbosity == ELogVerbosity::Error) ? TEXT("Error") : TEXT("Warning"), *Message.ToString())
42 Вызывает FFrame::KismetExecutionMessage(*Message.ToString(), Verbosity)
```

<a id="sym-1242650"></a>

## FCoreUObjectModule::HandleEnsureFailed

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 46 · function

```
void FCoreUObjectModule::HandleEnsureFailed(const ANSICHAR *,const ANSICHAR *,int32,const TCHAR *,const TCHAR *)
```

Передаёт управление VerseHangDetection::EndOverheadScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает VerseHangDetection::EndOverheadScope()
```

<a id="sym-1242651"></a>

## FCoreUObjectModule::StartupModule

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 52 · function

```
void FCoreUObjectModule::StartupModule()
```

AST · строки 52–89

```
55 Вызывает UClassRegisterAllCompiledInClasses()
57 Объявляет — void InitUObject();
58 Вызывает FCoreDelegates::OnInit.AddStatic(InitUObject)
61 Записывает в IsInAsyncLoadingThread значение &IsInAsyncLoadingThreadCoreUObjectInternal
62 Записывает в IsAsyncLoading значение &IsAsyncLoadingCoreUObjectInternal
63 Записывает в SuspendAsyncLoading значение &SuspendAsyncLoadingInternal
64 Записывает в ResumeAsyncLoading значение &ResumeAsyncLoadingInternal
65 Записывает в IsAsyncLoadingSuspended значение &IsAsyncLoadingSuspendedInternal
66 Записывает в IsAsyncLoadingMultithreaded значение &IsAsyncLoadingMultithreadedCoreUObjectInternal
67 Записывает в GetLoaderType значение &GetLoaderTypeInternal
69 Ветка препроцессора — #if WITH_EDITORONLY_DATA
70   Вызывает FCoreDelegates::GetOnPostEngineInit().AddStatic(&RegisterCustomLocalizationDataGathering)
73 Ветка препроцессора — #if UE_TRACK_ENSURE_OVERHEAD_DURING_SCRIPTS
75   Вызывает FCoreDelegates::OnEnsureFailed.AddStatic(&FCoreUObjectModule::HandleEnsureFailed)
79 Ветка препроцессора — #if UE_RAISE_RUNTIME_ERRORS
80   Вызывает FRuntimeErrors::OnRuntimeIssueLogged.BindStatic(&FCoreUObjectModule::RouteRuntimeMessageToBP)
84 Вызывает FPackageName::OnCoreUObjectInitialized()
86 Ветка препроцессора — #if DO_BLUEPRINT_GUARD
87   Вызывает FFrame::InitPrintScriptCallstack()
```

<a id="sym-1242652"></a>

## FCoreUObjectModule::RegisterCustomLocalizationDataGathering

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 92 · function

```
void FCoreUObjectModule::RegisterCustomLocalizationDataGathering()
```

AST · строки 92–119

```
95 Объявляет — static const FAutoRegisterLocalizationDataGatheringCallback _(TBaseStructure<FInstancedStruct>::Get(), [](const FString& PathToParent, const UScriptStruct* Struct, const void* StructData, const void* DefaultStructData, FPropertyLocalizationDataGatherer& PropertyLocalizationDataGatherer, const EPropertyLocalizationGathererTextFlags GatherTextFlags) { const FInstancedStruct* ThisInstance = static_cast<const FInstancedStruct*>(StructData); const FInstancedStruct* DefaultInstance = static_cast<const FInstancedStruct*>(DefaultStructData); PropertyLocalizationDataGatherer.GatherLocalizationDataFromStruct(PathToParent, Struct, StructData, DefaultStructData, GatherTextFlags); if (const UScriptStruct* StructTypePtr = ThisInstance->GetScriptStruct()) { const uint8* DefaultInstanceMemory = nullptr; if (DefaultInstance) { // Types must match if (StructTypePtr == DefaultInstance->GetScriptStruct()) { DefaultInstanceMemory = DefaultInstance->GetMemory(); } } PropertyLocalizationDataGatherer.GatherLocalizationDataFromStructWithCallbacks(PathToParent + TEXT(".StructInstance"), StructTypePtr, ThisInstance->GetMemory(), DefaultInstanceMemory, GatherTextFlags); } });
```

<a id="sym-1242653"></a>

## FCoreUObjectModule::RegisterCustomLocalizationDataGathering::__anone6f007220102

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 97 · function

```
FCoreUObjectModule::RegisterCustomLocalizationDataGathering::__anone6f007220102(const FString& PathToParent, const UScriptStruct* Struct, const void* StructData, const void* DefaultStructData, FPropertyLocalizationDataGatherer& PropertyLocalizationDataGatherer, const EPropertyLocalizationGathererTextFlags GatherTextFlags)
```

Лямбда AST · строки 97–117

```
96 Захват лямбды — []
98 Объявляет — const FInstancedStruct* ThisInstance = static_cast<const FInstancedStruct*>(StructData);
99 Объявляет — const FInstancedStruct* DefaultInstance = static_cast<const FInstancedStruct*>(DefaultStructData);
101 Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromStruct(PathToParent, Struct, StructData, DefaultStructData, GatherTextFlags)
103 Если (const UScriptStruct* StructTypePtr = ThisInstance->GetScriptStruct())
105   Объявляет — const uint8* DefaultInstanceMemory = nullptr;
106   Если (DefaultInstance)
109     Если (StructTypePtr == DefaultInstance->GetScriptStruct())
111       Записывает в DefaultInstanceMemory значение DefaultInstance->GetMemory()
115   Вызывает PropertyLocalizationDataGatherer.GatherLocalizationDataFromStructWithCallbacks(PathToParent + TEXT(".StructInstance"), StructTypePtr, ThisInstance->GetMemory(), DefaultInstanceMemory, GatherTextFlags)
```

<a id="sym-1242654"></a>

## IMPLEMENT_MODULE

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 122 · prototype

```
IMPLEMENT_MODULE(FCoreUObjectModule,CoreUObject)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1242655"></a>

## Z_Construct_UClass_UObject

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 126 · prototype

```
UClass * Z_Construct_UClass_UObject(ETypeConstructPhase)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242656)

<a id="sym-1242656"></a>

## Z_Construct_UClass_UObject

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 128 · function

```
UClass * Z_Construct_UClass_UObject(ETypeConstructPhase)
```

AST · строки 128–138

```
130 Если (!Z_Registration_Info_UClass_UObject.OuterSingleton)
132   Записывает в Z_Registration_Info_UClass_UObject.OuterSingleton значение UObject::StaticClass()
133   Вызывает UObjectForceRegistration(Z_Registration_Info_UClass_UObject.OuterSingleton)
134   Вызывает Z_Registration_Info_UClass_UObject.OuterSingleton->StaticLink()
136 Вызывает check(Z_Registration_Info_UClass_UObject.OuterSingleton->GetClass())
137 Возвращает Z_Registration_Info_UClass_UObject.OuterSingleton
```

<a id="sym-1242657"></a>

## FObjectInstancingGraph::FObjectInstancingGraph

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 152 · function

```
FObjectInstancingGraph::FObjectInstancingGraph(bool bDisableInstancing)
```

AST · строки 152–155

```
153 Инициализирует — : FObjectInstancingGraph(bDisableInstancing ? EObjectInstancingGraphOptions::DisableInstancing : EObjectInstancingGraphOptions::None)
154 Пустое тело функции.
```

<a id="sym-1242658"></a>

## FObjectInstancingGraph::FObjectInstancingGraph

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 157 · function

```
FObjectInstancingGraph::FObjectInstancingGraph(EObjectInstancingGraphOptions InOptions)
```

AST · строки 157–160

```
158 Инициализирует — : InstancingOptions(InOptions)
159 Пустое тело функции.
```

<a id="sym-1242659"></a>

## FObjectInstancingGraph::FObjectInstancingGraph

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 162 · function

```
FObjectInstancingGraph::FObjectInstancingGraph(UObject * DestinationSubobjectRoot,EObjectInstancingGraphOptions InOptions)
```

AST · строки 162–166

```
163 Инициализирует — : InstancingOptions(InOptions)
165 Вызывает SetDestinationRoot(DestinationSubobjectRoot)
```

<a id="sym-1242660"></a>

## FObjectInstancingGraph::SetDestinationRoot

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 168 · function

```
void FObjectInstancingGraph::SetDestinationRoot(UObject * DestinationSubobjectRoot,UObject * InSourceRoot)
```

AST · строки 168–204

```
170 Записывает в DestinationRoot значение DestinationSubobjectRoot
171 Вызывает check(DestinationRoot)
173 Записывает в SourceRoot значение InSourceRoot ? InSourceRoot : DestinationRoot->GetArchetype()
174 Вызывает check(SourceRoot)
177 Вызывает SourceToDestinationMap.Add(SourceRoot, DestinationRoot)
178 Вызывает DestinationToSourceMap.Add(DestinationRoot, SourceRoot)
180 Записывает в bCreatingArchetype значение DestinationSubobjectRoot->HasAnyFlags(RF_ArchetypeObject)
181 Если (DestinationSubobjectRoot->GetPackage()->HasAnyPackageFlags(PKG_Cooked))
187   Записывает в bCreatingArchetype значение false
190 Ветка препроцессора — #if WITH_EDITORONLY_DATA
191   Если (UE::IsInstanceDataObject(DestinationRoot))
193     Объявляет — const UClass* DestinationRootClass = DestinationRoot->GetClass();
195     Цикл — for (const FProperty* Property = DestinationRootClass->RefLink; Property; Property = Property->NextRef)
197       Если (UE::IsPropertyLoose(Property))
199         Вызывает AddPropertyToSubobjectExclusionList(Property)
```

<a id="sym-1242661"></a>

## FObjectInstancingGraph::GetDestinationObject

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 206 · function

```
UObject * FObjectInstancingGraph::GetDestinationObject(UObject * SourceObject)
```

AST · строки 206–210

```
208 Вызывает check(SourceObject)
209 Возвращает SourceToDestinationMap.FindRef(SourceObject)
```

<a id="sym-1242662"></a>

## FObjectInstancingGraph::GetInstancedSubobject

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 212 · function

```
UObject * FObjectInstancingGraph::GetInstancedSubobject(UObject * SourceSubobject,UObject * CurrentValue,UObject * CurrentObject,EInstancePropertyValueFlags Flags)
```

AST · строки 212–423

```
214 Вызывает checkSlow(SourceSubobject)
216 Объявляет — const bool bDoNotCreateNewInstance = !!(Flags & EInstancePropertyValueFlags::DoNotCreateNewInstance);
217 Объявляет — const bool bAllowSelfReference = !!(Flags & EInstancePropertyValueFlags::AllowSelfReference);
219 Объявляет — UObject* InstancedSubobject = INVALID_OBJECT;
221 Если ( SourceSubobject != nullptr && CurrentValue != nullptr && !CurrentValue->IsIn(CurrentObject))
223   Объявляет — const bool bAllowedSelfReference = bAllowSelfReference && SourceSubobject == SourceRoot;
225   Объявляет — bool bShouldInstance = bAllowedSelfReference || SourceSubobject->IsIn(SourceRoot);
226   Если ( !bShouldInstance && CurrentValue->GetOuter() == CurrentObject->GetArchetype() )
231     Записывает в bShouldInstance значение true
234     Вызывает check(SourceSubobject == CurrentValue)
237   Если ( bShouldInstance )
240     Объявляет — const bool bIsInstantiatingSubObjectForOverridableSerialization = SourceSubobject && FOverridableManager::Get().NeedSubObjectTemplateInstantiation(SourceSubobject);
241     Если (bIsInstantiatingSubObjectForOverridableSerialization && SourceSubobject != CurrentValue && CurrentValue->IsIn(SourceRoot))
243       Записывает в SourceSubobject значение CurrentValue
247     Записывает в InstancedSubobject значение GetDestinationObject(SourceSubobject)
248     Если ( InstancedSubobject == nullptr )
250       Если (bDoNotCreateNewInstance)
252         Записывает в InstancedSubobject значение INVALID_OBJECT
254       Иначе
263         Объявляет — const bool bIsRuntimeInstance = CurrentValue != SourceSubobject && CurrentValue->GetOuter() == CurrentObject;
264         Если (bIsRuntimeInstance )
266           Записывает в InstancedSubobject значение CurrentValue
268         Иначе
271           Объявляет — const bool bShouldLoadForClient = SourceSubobject->NeedsLoadForClient();
272           Объявляет — const bool bShouldLoadForServer = SourceSubobject->NeedsLoadForServer();
273           Объявляет — const bool bShouldLoadForEditor = ( GIsEditor && ( bShouldLoadForClient || !CurrentObject->RootPackageHasAnyFlags(PKG_PlayInEditor) ) );
274           Объявляет — const bool bShouldLoadForStandalone = (!GIsEditor && !GIsClient && !GIsServer);
276           Если ( (GIsClient && bShouldLoadForClient) || (GIsServer && bShouldLoadForServer) || bShouldLoadForEditor || bShouldLoadForStandalone )
282             Объявляет — UObject* SubobjectOuter = GetDestinationObject(SourceSubobject->GetOuter());
287             Если ( SubobjectOuter == nullptr )
289               Записывает в SubobjectOuter значение GetInstancedSubobject(SourceSubobject->GetOuter(), SourceSubobject->GetOuter(), CurrentObject, Flags)
291               Вызывает checkf(SubobjectOuter && SubobjectOuter != INVALID_OBJECT, TEXT("No corresponding destination object found for '%s' while attempting to instance subobject '%s'"), *SourceSubobject->GetOuter()->GetFullName(), *SourceSubobject->GetFullName())
294               Записывает в InstancedSubobject значение GetDestinationObject(SourceSubobject)
295               Если (InstancedSubobject != nullptr)
297                 Возвращает InstancedSubobject
301             Объявляет — FName SubobjectName = SourceSubobject->GetFName();
306             Объявляет — UObject* ExistingObject = nullptr;
307             Если (IsLoadingObject() && CurrentValue == SourceSubobject && SubobjectOuter->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) && (FOverridableManager::Get().IsEnabled(SubobjectOuter) || SubobjectOuter->GetClass()->ShouldUseDynamicSubobjectInstancing()))
317               Записывает в ExistingObject значение StaticFindObjectFast(nullptr, SubobjectOuter, SubobjectName)
318               Если (ExistingObject)
320                 Если (!ExistingObject->HasAnyFlags(RF_NeedLoad | RF_NeedPostLoad) && SourceSubobject->IsA(ExistingObject->GetClass()))
323                   Если (SourceSubobject->GetClass() == ExistingObject->GetClass())
325                     Записывает в InstancedSubobject значение ExistingObject
327                   Иначе
330                     Записывает в SourceSubobject значение ExistingObject
333                 Иначе
339                   Объявляет — FName NewName = MakeUniqueObjectName(SubobjectOuter, ExistingObject->GetClass(), SubobjectName);
340                   Вызывает ExistingObject->Rename(*NewName.ToString(), nullptr, REN_DoNotDirty | REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
348             Если (!SubobjectOuter->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
350               Записывает в InstancedSubobject значение StaticFindObjectFast(nullptr, SubobjectOuter, SubobjectName)
353             Если (InstancedSubobject && IsCreatingArchetype() && !InstancedSubobject->HasAnyFlags(RF_LoadCompleted))
357               Записывает в InstancedSubobject значение nullptr
360             Если (!InstancedSubobject)
363               Объявляет — FStaticConstructObjectParameters Params(SourceSubobject->GetClass());
364               Записывает в Params.Outer значение SubobjectOuter
365               Записывает в Params.Name значение SubobjectName
368               Объявляет — EObjectFlags SourceFlagsToCopy = SourceSubobject->GetFlags() & (EObjectFlags)(RF_Transient | RF_TextExportTransient);
369               Записывает в Params.SetFlags значение SubobjectOuter->GetMaskedFlags(RF_PropagateToSubObjects) | SourceFlagsToCopy
370               Записывает в Params.Template значение SourceSubobject
371               Записывает в Params.bCopyTransientsFromClassDefaults значение true
372               Записывает в Params.InstanceGraph значение this
373               Записывает в InstancedSubobject значение StaticConstructObject_Internal(Params)
377             Если (IsLoadingObject() && ExistingObject && ExistingObject != InstancedSubobject && CVarEnableLinkerPatchingForReinstancedExports.GetValueOnAnyThread())
381               Если (FLinkerLoad* Linker = ExistingObject->GetLinker())
384                 Вызывает check(IsInGameThread() || (IsInAsyncLoadingThread() && SubobjectOuter->HasAnyInternalFlags(EInternalObjectFlags::AsyncLoadingPhase1)))
387                 Объявляет — UE::TUniqueLock LinkerLock(Linker->Mutex);
388                 Вызывает Linker->PRIVATE_PatchNewObjectIntoExport(ExistingObject->GetLinkerIndex(), InstancedSubobject)
395     Иначе
395       Если ( IsLoadingObject() && InstancedSubobject->GetClass()->HasAnyClassFlags(CLASS_HasInstancedReference) )
417         Вызывает InstancedSubobject->ConditionalPostLoadSubobjects(this)
422 Возвращает InstancedSubobject
```

<a id="sym-1242663"></a>

## FObjectInstancingGraph::InstancePropertyValue

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 426 · function

```
UObject * FObjectInstancingGraph::InstancePropertyValue(UObject * SubObjectTemplate,TNotNull<UObject * > CurrentValue,TNotNull<UObject * > Owner,EInstancePropertyValueFlags Flags)
```

AST · строки 426–532

```
428 Объявляет — bool bCausesInstancing = !!(Flags & EInstancePropertyValueFlags::CausesInstancing);
429 Объявляет — bool bAllowSelfReference = !!(Flags & EInstancePropertyValueFlags::AllowSelfReference);
431 Объявляет — UObject* CurrentSourceRoot = SourceRoot;
433 Если (CurrentValue->GetClass()->HasAnyClassFlags(CLASS_DefaultToInstanced))
435   Записывает в bCausesInstancing значение true
437 Иначе
437   Если (!bCausesInstancing && !bAllowSelfReference && Owner->GetClass()->ShouldUseDynamicSubobjectInstancing())
443     Если (Owner != DestinationRoot || GIsReinstancing)
448       Если (UObject** SourceSubobjectPtr = DestinationToSourceMap.Find(Owner))
452         Объявляет — UObject* SourceSubobject = *SourceSubobjectPtr;
453         Если (!SourceSubobject->IsIn(SourceRoot))
455           Цикл с условием — while (SourceToDestinationMap.Contains(SourceSubobject))
457             Записывает в CurrentSourceRoot значение SourceSubobject
458             Записывает в SourceSubobject значение SourceSubobject->GetOuter()
464     Если (CurrentValue == CurrentSourceRoot)
469       Записывает в bAllowSelfReference значение true
472       Обновляет Flags операцией |= с EInstancePropertyValueFlags::AllowSelfReference
474     Иначе
474       Если (CurrentValue->IsIn(CurrentSourceRoot))
480         Записывает в bCausesInstancing значение true
482       Иначе
482         Если (CurrentValue->HasAllFlags(RF_ArchetypeObject) && SubObjectTemplate && CurrentValue->GetOuter() == SubObjectTemplate->GetOuter()->GetClass()->GetDefaultObject())
489           Записывает в bCausesInstancing значение true
493 Если (!IsSubobjectInstancingEnabled() || // if instancing is off (!bCausesInstancing && // or if this class isn't forced to be instanced and this var did not have the instance keyword !bAllowSelfReference))
497   Возвращает CurrentValue
500 Если (!!(InstancingOptions & EObjectInstancingGraphOptions::InstanceTemplatesOnly) && // if we're allowed to instance templates only !CurrentValue->IsTemplate())
503   Возвращает CurrentValue
506 Объявляет — UObject* NewValue = CurrentValue;
511 Если (SubObjectTemplate == nullptr && Owner->IsBasedOnArchetype(CurrentValue->GetOuter()))
513   Записывает в NewValue значение nullptr
515 Иначе
517   Объявляет — TGuardValue<UObject*> ScopedSourceRoot(SourceRoot, CurrentSourceRoot);
519   Если (SubObjectTemplate == nullptr )
522     Записывает в SubObjectTemplate значение CurrentValue
525   Объявляет — UObject* MaybeNewValue = GetInstancedSubobject(SubObjectTemplate, CurrentValue, Owner, Flags);
526   Если ( MaybeNewValue != INVALID_OBJECT )
528     Записывает в NewValue значение MaybeNewValue
531 Возвращает NewValue
```

<a id="sym-1242664"></a>

## FObjectInstancingGraph::AddNewObject

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 534 · function

```
void FObjectInstancingGraph::AddNewObject(UObject * ObjectInstance,UObject * InArchetype)
```

AST · строки 534–544

```
536 Если (HasDestinationRoot())
538   Вызывает AddNewInstance(ObjectInstance, InArchetype)
540 Иначе
542   Вызывает SetDestinationRoot(ObjectInstance, InArchetype)
```

<a id="sym-1242665"></a>

## FObjectInstancingGraph::AddNewInstance

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 546 · function

```
void FObjectInstancingGraph::AddNewInstance(UObject * ObjectInstance,UObject * InArchetype)
```

AST · строки 546–558

```
548 Вызывает checkf(HasDestinationRoot(), TEXT("Expecting the destination root to be set before calling this method"))
550 Если (ObjectInstance != nullptr)
552   Объявляет — UObject* SourceObject = InArchetype ? InArchetype : ObjectInstance->GetArchetype();
553   Вызывает check(SourceObject)
555   Вызывает SourceToDestinationMap.Add(SourceObject, ObjectInstance)
556   Вызывает DestinationToSourceMap.Add(ObjectInstance, SourceObject)
```

<a id="sym-1242666"></a>

## FObjectInstancingGraph::PrepopulateWithInstance

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 560 · function

```
void FObjectInstancingGraph::PrepopulateWithInstance(TNotNull<UObject * > ObjectInstance,TNotNull<UObject * > InArchetype)
```

AST · строки 560–566

```
562 Вызывает checkf(!HasDestinationRoot(), TEXT("Expecting destination root to NOT be set before calling method"))
564 Вызывает SourceToDestinationMap.Add(InArchetype, ObjectInstance)
565 Вызывает DestinationToSourceMap.Add(ObjectInstance, InArchetype)
```

<a id="sym-1242667"></a>

## FObjectInstancingGraph::RemoveInstanceFromPrepopulate

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 568 · function

```
void FObjectInstancingGraph::RemoveInstanceFromPrepopulate(TNotNull<UObject * > ObjectInstance)
```

AST · строки 568–580

```
570 Вызывает checkf(!HasDestinationRoot(), TEXT("Expecting destination root to NOT be set before calling method"))
572 Объявляет — UObject** FoundArchetype = DestinationToSourceMap.Find(ObjectInstance);
574 Если (FoundArchetype)
576   Вызывает check(*FoundArchetype)
577   Вызывает SourceToDestinationMap.Remove(*FoundArchetype)
578   Вызывает DestinationToSourceMap.Remove(ObjectInstance)
```

<a id="sym-1242668"></a>

## FObjectInstancingGraph::RetrieveObjectInstances

Source/Runtime/CoreUObject/Private/UObject/CoreNative.cpp, строка 582 · function

```
void FObjectInstancingGraph::RetrieveObjectInstances(UObject * SearchOuter,TArray<UObject * > & out_Objects)
```

AST · строки 582–595

```
584 Если ( HasDestinationRoot() && SearchOuter != nullptr && (SearchOuter == DestinationRoot || SearchOuter->IsIn(DestinationRoot)) )
586   Цикл — for ( TMap<UObject*,UObject*>::TIterator It(SourceToDestinationMap); It; ++It )
588     Объявляет — UObject* InstancedObject = It.Value();
589     Если ( InstancedObject->GetOuter() == SearchOuter )
591       Вызывает out_Objects.AddUnique(InstancedObject)
```

<a id="sym-1242669"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCoreNet,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1242670"></a>

## FClassNetCache::FClassNetCache

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 21 · function

```
FClassNetCache::FClassNetCache()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1242671"></a>

## FClassNetCache::FClassNetCache

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 25 · function

```
FClassNetCache::FClassNetCache(const UClass * InClass)
```

AST · строки 25–27

```
25 Инициализирует — : Class( InClass )
26 Пустое тело функции.
```

<a id="sym-1242672"></a>

## FClassNetCacheMgr::SortProperties

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 29 · function

```
void FClassNetCacheMgr::SortProperties(TArray<FProperty * > & Properties) const
```

AST с фрагментами · строки 29–47

```
32 Операция — struct FCompareUFieldOffsets { FORCEINLINE bool operator()(FProperty* A, FProperty* B) const { // Ensure stable sort if (A->GetOffset_ForGC() == B->GetOffset_ForGC()) { return A->GetName() < B->GetName(); } return A->GetOffset_ForGC() < B->GetOffset_ForGC(); } }
46 Вызывает Algo::Sort(Properties, FCompareUFieldOffsets())
```

<a id="sym-1242673"></a>

## FClassNetCacheMgr::SortProperties::FCompareUFieldOffsets::operator ()

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 34 · function

```
bool FClassNetCacheMgr::SortProperties::FCompareUFieldOffsets::operator ()(FProperty * A,FProperty * B) const
```

AST · строки 34–43

```
37 Если (A->GetOffset_ForGC() == B->GetOffset_ForGC())
39   Возвращает A->GetName() < B->GetName()
42 Возвращает A->GetOffset_ForGC() < B->GetOffset_ForGC()
```

<a id="sym-1242674"></a>

## FClassNetCacheMgr::SortedStructFieldsChecksum

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 49 · function

```
uint32 FClassNetCacheMgr::SortedStructFieldsChecksum(const UStruct * Struct,uint32 Checksum) const
```

AST · строки 49–74

```
52 Объявляет — TArray< FProperty * > Fields;
54 Цикл — for ( TFieldIterator< FProperty > It( Struct ); It; ++It )
56   Если ( It->PropertyFlags & CPF_RepSkip )
58     Переходит к следующей итерации — continue;
61   Вызывает Fields.Add( *It )
65 Вызывает SortProperties( Fields )
68 Перебор — for ( auto Field : Fields )
70   Записывает в Checksum значение GetPropertyChecksum( Field, Checksum, true )
73 Возвращает Checksum
```

<a id="sym-1242675"></a>

## FClassNetCacheMgr::GetPropertyChecksum

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 76 · function

```
uint32 FClassNetCacheMgr::GetPropertyChecksum(const FProperty * Property,uint32 Checksum,const bool bIncludeChildren) const
```

AST · строки 76–125

```
78 Если ( bDebugChecksum )
80   Вызывает UE_LOGF( LogCoreNet, Warning, "%ls%ls [%ls] [%u] [%u]", FCString::Spc( 2 * DebugChecksumIndent ), *Property->GetName().ToLower(), *Property->GetClass()->GetName().ToLower(), Property->ArrayDim, Checksum )
83 Записывает в Checksum значение FCrc::StrCrc32( *Property->GetName().ToLower(), Checksum )
84 Записывает в Checksum значение FCrc::StrCrc32( *Property->GetCPPType( nullptr, 0 ).ToLower(), Checksum )
85 Записывает в Checksum значение FCrc::StrCrc32( *FString::Printf( TEXT( "%u" ), Property->ArrayDim ), Checksum )
87 Если ( bIncludeChildren )
89   Объявляет — const FArrayProperty* ArrayProperty = CastField< FArrayProperty >( Property );
92   Если ( ArrayProperty != NULL )
94     Возвращает GetPropertyChecksum( ArrayProperty->Inner, Checksum, bIncludeChildren )
97   Объявляет — const FStructProperty* StructProperty = CastField< FStructProperty >( Property );
100   Если ( StructProperty != NULL )
102     Если ( bDebugChecksum )
104       Вызывает UE_LOGF( LogCoreNet, Warning, "%ls [%ls] [%u]", FCString::Spc( 2 * DebugChecksumIndent ), *StructProperty->Struct->GetName().ToLower(), Checksum )
108     Записывает в Checksum значение FCrc::StrCrc32( *StructProperty->Struct->GetName().ToLower(), Checksum )
110     Операция — const_cast< FClassNetCacheMgr* >( this )->DebugChecksumIndent++
112     Записывает в Checksum значение SortedStructFieldsChecksum( StructProperty->Struct, Checksum )
114     Операция — const_cast< FClassNetCacheMgr* >( this )->DebugChecksumIndent--
118   Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
120     Возвращает GetPropertyChecksum(OptionalProperty->GetValueProperty(), Checksum, bIncludeChildren)
124 Возвращает Checksum
```

<a id="sym-1242676"></a>

## FClassNetCacheMgr::GetFunctionChecksum

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 127 · function

```
uint32 FClassNetCacheMgr::GetFunctionChecksum(const UFunction * Function,uint32 Checksum) const
```

AST · строки 127–154

```
130 Записывает в Checksum значение FCrc::StrCrc32( *Function->GetName().ToLower(), Checksum )
133 Записывает в Checksum значение FCrc::StrCrc32( *FString::Printf( TEXT( "%u" ), (uint32)Function->FunctionFlags ), Checksum )
135 Ветка препроцессора — #if 0 // This is disabled now that we have backwards compatibility for RPC parameters working in replays
136   Объявляет — TArray< FProperty * > Parms;
138   Цикл — for ( TFieldIterator< FProperty > It( Function ); It && ( It->PropertyFlags & ( CPF_Parm | CPF_ReturnParm ) ) == CPF_Parm; ++It )
140     Вызывает Parms.Add( *It )
144   Вызывает SortProperties( Parms )
147   Перебор — for ( FProperty* Parm : Parms )
149     Записывает в Checksum значение GetPropertyChecksum( Parm, Checksum, true )
153 Возвращает Checksum
```

<a id="sym-1242677"></a>

## FClassNetCacheMgr::GetFieldChecksum

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 156 · function

```
uint32 FClassNetCacheMgr::GetFieldChecksum(const UField * Field,uint32 Checksum) const
```

AST · строки 156–166

```
158 Если ( Cast< UFunction >( Field ) != NULL )
160   Возвращает GetFunctionChecksum( (UFunction*)Field, Checksum )
163 Вызывает UE_LOGF( LogCoreNet, Warning, "GetFieldChecksum: Unknown field: %ls", *Field->GetName() )
165 Возвращает Checksum
```

<a id="sym-1242678"></a>

## FClassNetCacheMgr::GetClassNetCache

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 168 · function

```
const FClassNetCache * FClassNetCacheMgr::GetClassNetCache(UClass * Class)
```

AST · строки 168–256

```
170 Объявляет — FClassNetCache* Result = ClassFieldIndices.FindRef( Class );
172 Если ( !Result )
174   Вызывает Class->SetUpRuntimeReplicationData()
176   Записывает в Result значение ClassFieldIndices.Add( Class, new FClassNetCache( Class ) )
177   Записывает в Result->Super значение NULL
178   Записывает в Result->FieldsBase значение 0
179   Записывает в Result->ClassChecksum значение 0
181   Если ( Class->GetSuperClass() )
183     Записывает в Result->Super значение GetClassNetCache( Class->GetSuperClass() )
184     Записывает в Result->FieldsBase значение Result->Super->GetMaxIndex()
185     Записывает в Result->ClassChecksum значение Result->Super->ClassChecksum
188   Вызывает Result->Fields.Empty(Class->NetFields.Num())
190   Объявляет — TArray<FProperty*> Properties;
191   Вызывает Properties.Empty(Class->ClassReps.Num() - Class->FirstOwnedClassRep)
193   Цикл — for (int32 i = Class->FirstOwnedClassRep; i < Class->ClassReps.Num(); i++)
196     Объявляет — FProperty* Property = Class->ClassReps[i].Property;
197     Вызывает check(Property)
198     Вызывает Properties.Add(Property)
201     Объявляет — const uint32 Checksum = GetPropertyChecksum(Property, 0, false);
204     Объявляет — const int32 ThisIndex = Result->GetMaxIndex();
207     Вызывает Result->Fields.Add(FFieldNetCache(Property, ThisIndex, Checksum))
210     Обновляет i операцией += с (Property->ArrayDim - 1)
213   Цикл — for( int32 i = 0; i < Class->NetFields.Num(); i++ )
216     Объявляет — UField* Field = Class->NetFields[i];
219     Объявляет — const uint32 Checksum = GetFieldChecksum( Field, 0 );
222     Объявляет — const int32 ThisIndex = Result->GetMaxIndex();
225     Вызывает Result->Fields.Add( FFieldNetCache( Field, ThisIndex, Checksum ) )
228   Вызывает Result->Fields.Shrink()
231   Цикл — for ( TArray< FFieldNetCache >::TIterator It( Result->Fields ); It; ++It )
233     Вызывает Result->FieldMap.Add( It->Field.GetRawPointer(), &*It )
235     Если ( Result->FieldChecksumMap.Contains( It->FieldChecksum ) )
237       Вызывает UE_LOGF( LogCoreNet, Error, "Duplicate checksum: %ls, %u", *It->Field.GetFullName(), It->FieldChecksum )
240     Вызывает Result->FieldChecksumMap.Add( It->FieldChecksum, &*It )
243   Объявляет — const bool bIsNativeClass = Class->HasAnyClassFlags(CLASS_Native);
244   Если (!bIsNativeClass)
247     Вызывает SortProperties(Properties)
250   Перебор — for ( auto Property : Properties )
252     Записывает в Result->ClassChecksum значение GetPropertyChecksum( Property, Result->ClassChecksum, true )
255 Возвращает Result
```

<a id="sym-1242679"></a>

## FClassNetCacheMgr::ClearClassNetCache

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 258 · function

```
void FClassNetCacheMgr::ClearClassNetCache()
```

AST · строки 258–266

```
260 Цикл — for ( auto It = ClassFieldIndices.CreateIterator(); It; ++It)
262   Операция — delete It.Value()
265 Вызывает ClassFieldIndices.Empty()
```

<a id="sym-1242680"></a>

## FClassNetCacheMgr::CountBytes

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 268 · function

```
void FClassNetCacheMgr::CountBytes(FArchive & Ar) const
```

AST · строки 268–279

```
270 Вызывает ClassFieldIndices.CountBytes(Ar)
271 Перебор — for (const auto& ClassFieldPair : ClassFieldIndices)
273   Если (ClassFieldPair.Value != nullptr)
275     Вызывает Ar.CountBytes(sizeof(FClassNetCache), sizeof(FClassNetCache))
276     Вызывает ClassFieldPair.Value->CountBytes(Ar)
```

<a id="sym-1242681"></a>

## FClassNetCache::CountBytes

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 281 · function

```
void FClassNetCache::CountBytes(FArchive & Ar) const
```

AST · строки 281–286

```
283 Вызывает Fields.CountBytes(Ar)
284 Вызывает FieldMap.CountBytes(Ar)
285 Вызывает FieldChecksumMap.CountBytes(Ar)
```

<a id="sym-1242682"></a>

## UPackageMap::UPackageMap

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 292 · prototype

```
UPackageMap::UPackageMap()
```

Явное объявление · строки 292–292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242683"></a>

## UPackageMap::UPackageMap

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 293 · function

```
UPackageMap::UPackageMap(const FObjectInitializer & ObjectInitializer)
```

AST · строки 293–296

```
294 Инициализирует — : Super(ObjectInitializer)
295 Пустое тело функции.
```

<a id="sym-1242684"></a>

## UPackageMap::~UPackageMap

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 298 · prototype

```
UPackageMap::~UPackageMap()
```

Явное объявление · строки 298–298

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242685"></a>

## UPackageMap::SerializeName

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 301 · function

```
bool UPackageMap::SerializeName(FArchive & Ar,FName & InName)
```

Возвращает результат StaticSerializeName с аргументами Ar, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает StaticSerializeName(Ar, InName)
```

<a id="sym-1242686"></a>

## UPackageMap::StaticSerializeName

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 306 · function

```
bool UPackageMap::StaticSerializeName(FArchive & Ar,FName & InName)
```

AST · строки 306–365

```
308 Если (Ar.IsLoading())
310   Объявляет — uint8 bHardcoded = 0;
311   Вызывает Ar.SerializeBits(&bHardcoded, 1)
312   Если (bHardcoded)
315     Объявляет — uint32 NameIndex;
316     Если (Ar.EngineNetVer() < FEngineNetworkCustomVersion::ChannelNames)
318       Вызывает Ar.SerializeInt(NameIndex, MAX_NETWORKED_HARDCODED_NAME + 1)
320     Иначе
322       Вызывает Ar.SerializeIntPacked(NameIndex)
325     Если (NameIndex < (uint32)EName::MaxHardcodedNameIndex)
327       Записывает в InName значение EName(NameIndex)
330     Иначе
332       Вызывает Ar.SetError()
335   Иначе
338     Объявляет — FString InString;
339     Объявляет — int32 InNumber;
340     Операция — Ar << InString << InNumber
341     Записывает в InName значение FName(*InString, InNumber)
344 Иначе
344   Если (Ar.IsSaving())
346     Объявляет — const EName* InEName = InName.ToEName();
347     Объявляет — uint8 bHardcoded = InEName && ShouldReplicateAsInteger(*InEName, InName);
348     Вызывает Ar.SerializeBits(&bHardcoded, 1)
349     Если (bHardcoded && /* silence static analyzer */ InEName)
352       Вызывает checkSlow(InName.GetNumber() <= 0)
353       Объявляет — uint32 NameIndex = (uint32)*InEName;
354       Вызывает Ar.SerializeIntPacked(NameIndex)
356     Иначе
359       Объявляет — FString OutString = InName.GetPlainNameString();
360       Объявляет — int32 OutNumber = InName.GetNumber();
361       Операция — Ar << OutString << OutNumber
364 Возвращает true
```

<a id="sym-1242687"></a>

## UPackageMap::Serialize

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 367 · function

```
void UPackageMap::Serialize(FArchive & Ar)
```

AST · строки 367–377

```
369 Вызывает Super::Serialize(Ar)
371 Если (Ar.IsCountingMemory())
373   Вызывает TrackedUnmappedNetGuids.CountBytes(Ar)
374   Вызывает TrackedMappedDynamicNetGuids.CountBytes(Ar)
375   Операция — Ar << DebugContextString
```

<a id="sym-1242688"></a>

## SerializeChecksum

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 381 · function

```
void SerializeChecksum(FArchive & Ar,uint32 x,bool ErrorOK)
```

AST · строки 381–398

```
383 Если (Ar.IsLoading() )
385   Объявляет — uint32 Magic = 0;
386   Операция — Ar << Magic
387   Если ((!ErrorOK || !Ar.IsError()) && !ensure(Magic==x))
389     Вызывает UE_LOGF(LogCoreNet, Warning, "%d == %d", Magic, x )
393 Иначе
395   Объявляет — uint32 Magic = x;
396   Операция — Ar << Magic
```

<a id="sym-1242689"></a>

## FPropertyRetirement::CountBytes

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 400 · function

```
void FPropertyRetirement::CountBytes(FArchive & Ar) const
```

AST · строки 400–406

```
402 Цикл — for (const FPropertyRetirement* NextRetirement = Next; NextRetirement; NextRetirement = NextRetirement->Next)
404   Вызывает Ar.CountBytes(sizeof(FPropertyRetirement), sizeof(FPropertyRetirement))
```

<a id="sym-1242690"></a>

## FNetBitWriter::FNetBitWriter

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 411 · function

```
FNetBitWriter::FNetBitWriter()
```

AST · строки 411–414

```
412 Инициализирует — : FBitWriter(0) , PackageMap(nullptr)
414 Пустое тело функции.
```

<a id="sym-1242691"></a>

## FNetBitWriter::FNetBitWriter

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 416 · function

```
FNetBitWriter::FNetBitWriter(int64 InMaxBits)
```

AST · строки 416–421

```
417 Инициализирует — : FBitWriter(InMaxBits, true) , PackageMap(nullptr)
419 Пустое тело функции.
```

<a id="sym-1242692"></a>

## FNetBitWriter::FNetBitWriter

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 423 · function

```
FNetBitWriter::FNetBitWriter(UPackageMap * InPackageMap,int64 InMaxBits)
```

AST · строки 423–428

```
424 Инициализирует — : FBitWriter(InMaxBits, true) , PackageMap(InPackageMap)
426 Пустое тело функции.
```

<a id="sym-1242693"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 430 · function

```
FArchive & FNetBitWriter::operator <<(class FName & N)
```

Границы Ctags · строки 430–442

```
432 Если (PackageMap)
434   Вызывает PackageMap->SerializeName(*this, N)
436 Иначе
438   Вызывает UPackageMap::StaticSerializeName(*this, N)
441 Возвращает *this
```

<a id="sym-1242694"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 444 · function

```
FArchive & FNetBitWriter::operator <<(UObject * & Object)
```

Границы Ctags · строки 444–452

```
446 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
447   Вызывает UE_CLOGF(PackageMap->IsUsingRemoteObjectReferences(), LogCoreNet, Warning, "Sending raw object reference when NetDriver expects remote references (%ls)", *GetFullNameSafe(Object))
450 Вызывает PackageMap->SerializeObject(*this, UObject::StaticClass(), Object)
451 Возвращает *this
```

<a id="sym-1242695"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 454 · function

```
FArchive & FNetBitWriter::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 454–461

```
457 Объявляет — FString Path = Value.ToString();
458 Операция — *this << Path
460 Возвращает *this
```

<a id="sym-1242696"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 463 · function

```
FArchive & FNetBitWriter::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 463–497

```
466 Вызывает UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
468 Если (EngineNetVer() >= FEngineNetworkCustomVersion::SoftObjectPtrNetGuids)
477   Объявляет — UObject* Object = Value.Get();
478   Объявляет — const bool bUsePath = !Object || Object->IsFullNameStableForNetworking();
480   Вызывает WriteBit(bUsePath)
482   Если (bUsePath)
484     Вызывает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
486   Иначе
488     Вызывает PackageMap->SerializeObject(*this, UObject::StaticClass(), Object, nullptr)
491 Иначе
493   Вызывает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
496 Возвращает *this
```

<a id="sym-1242697"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 499 · function

```
FArchive & FNetBitWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 499–511

```
501 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
502   Если (PackageMap->IsUsingRemoteObjectReferences())
504     Объявляет — FRemoteObjectReference RemoteReference(Value);
505     Объявляет — bool bResult = false;
506     Вызывает RemoteReference.NetSerialize(*this, PackageMap, bResult)
507     Возвращает *this
510 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Value)
```

<a id="sym-1242698"></a>

## FNetBitWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 513 · function

```
FArchive & FNetBitWriter::operator <<(struct FWeakObjectPtr & WeakObjectPtr)
```

Границы Ctags · строки 513–525

```
515 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
516   Если (PackageMap->IsUsingRemoteObjectReferences())
518     Объявляет — FRemoteObjectReference RemoteReference(WeakObjectPtr);
519     Объявляет — bool bResult = false;
520     Вызывает RemoteReference.NetSerialize(*this, PackageMap, bResult)
521     Возвращает *this
524 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, WeakObjectPtr)
```

<a id="sym-1242699"></a>

## FNetBitWriter::CountMemory

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 527 · function

```
void FNetBitWriter::CountMemory(FArchive & Ar) const
```

AST · строки 527–532

```
529 Вызывает FBitWriter::CountMemory(Ar)
530 Объявляет — const SIZE_T MemberSize = sizeof(*this) - sizeof(FBitWriter);
531 Вызывает Ar.CountBytes(MemberSize, MemberSize)
```

<a id="sym-1242700"></a>

## FNetBitReader::FNetBitReader

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 537 · function

```
FNetBitReader::FNetBitReader(UPackageMap * InPackageMap,const uint8 * Src,int64 CountBits)
```

AST · строки 537–541

```
538 Инициализирует — : FBitReader(Src, CountBits) , PackageMap( InPackageMap )
540 Пустое тело функции.
```

<a id="sym-1242701"></a>

## FNetBitReader::FNetBitReader

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 543 · prototype

```
FNetBitReader::FNetBitReader(const FNetBitReader &)
```

Явное объявление · строки 543–543

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242702"></a>

## FNetBitReader::operator =

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 544 · prototype

```
FNetBitReader & FNetBitReader::operator =(const FNetBitReader &)
```

Явное объявление · строки 544–544

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1242703"></a>

## FNetBitReader::FNetBitReader

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 545 · prototype

```
FNetBitReader::FNetBitReader(FNetBitReader &&)
```

Явное объявление · строки 545–545

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242704"></a>

## FNetBitReader::operator =

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 546 · prototype

```
FNetBitReader & FNetBitReader::operator =(FNetBitReader &&)
```

Явное объявление · строки 546–546

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1242705"></a>

## FNetBitReader::~FNetBitReader

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 547 · prototype

```
FNetBitReader::~FNetBitReader()
```

Явное объявление · строки 547–547

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1242706"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 549 · function

```
FArchive & FNetBitReader::operator <<(UObject * & Object)
```

Границы Ctags · строки 549–557

```
551 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
552   Вызывает UE_CLOGF(PackageMap->IsUsingRemoteObjectReferences(), LogCoreNet, Warning, "Received raw object reference when NetDriver expects remote references (%ls)", *GetFullNameSafe(Object))
555 Вызывает PackageMap->SerializeObject(*this, UObject::StaticClass(), Object)
556 Возвращает *this
```

<a id="sym-1242707"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 559 · function

```
FArchive & FNetBitReader::operator <<(class FName & N)
```

Границы Ctags · строки 559–571

```
561 Если (PackageMap)
563   Вызывает PackageMap->SerializeName(*this, N)
565 Иначе
567   Вызывает UPackageMap::StaticSerializeName(*this, N)
570 Возвращает *this
```

<a id="sym-1242708"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 573 · function

```
FArchive & FNetBitReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 573–581

```
575 Объявляет — FString Path;
576 Операция — *this << Path
578 Вызывает Value.SetPath(MoveTemp(Path))
580 Возвращает *this
```

<a id="sym-1242709"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 583 · function

```
FArchive & FNetBitReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 583–622

```
586 Вызывает UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
588 Если (EngineNetVer() >= FEngineNetworkCustomVersion::SoftObjectPtrNetGuids)
597   Объявляет — const bool bUsePath = ReadBit() != 0;
599   Объявляет — UObject* Object = nullptr;
601   Если (bUsePath)
603     Вызывает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
605   Иначе
607     Вызывает PackageMap->SerializeObject(*this, UObject::StaticClass(), Object, nullptr)
610   Если (!bUsePath)
612     Записывает в Value значение Object
614   Вызывает Value.GetUniqueID().FixupForPIE()
616 Иначе
618   Вызывает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
621 Возвращает *this
```

<a id="sym-1242710"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 624 · function

```
FArchive & FNetBitReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 624–637

```
626 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
627   Если (PackageMap->IsUsingRemoteObjectReferences())
629     Объявляет — FRemoteObjectReference RemoteReference;
630     Объявляет — bool bResult = false;
631     Вызывает RemoteReference.NetSerialize(*this, PackageMap, bResult)
632     Записывает в Value значение RemoteReference.ToObjectPtr()
633     Возвращает *this
636 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Value)
```

<a id="sym-1242711"></a>

## FNetBitReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 639 · function

```
FArchive & FNetBitReader::operator <<(struct FWeakObjectPtr & WeakObjectPtr)
```

Границы Ctags · строки 639–652

```
641 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
642   Если (PackageMap->IsUsingRemoteObjectReferences())
644     Объявляет — FRemoteObjectReference RemoteReference;
645     Объявляет — bool bResult = false;
646     Вызывает RemoteReference.NetSerialize(*this, PackageMap, bResult)
647     Записывает в WeakObjectPtr значение RemoteReference.ToWeakPtr()
648     Возвращает *this
651 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, WeakObjectPtr)
```

<a id="sym-1242712"></a>

## FNetBitReader::CountMemory

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 654 · function

```
void FNetBitReader::CountMemory(FArchive & Ar) const
```

AST · строки 654–659

```
656 Вызывает FBitReader::CountMemory(Ar)
657 Объявляет — const SIZE_T MemberSize = sizeof(*this) - sizeof(FBitReader);
658 Вызывает Ar.CountBytes(MemberSize, MemberSize)
```

<a id="sym-1242713"></a>

## RPC_ResetLastFailedReason

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 663 · function

```
void RPC_ResetLastFailedReason()
```

Выполняет присваивание GLastRPCFailedReason из NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 663–666

```
665 Записывает в GLastRPCFailedReason значение NULL
```

<a id="sym-1242714"></a>

## RPC_ValidateFailed

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 667 · function

```
void RPC_ValidateFailed(const TCHAR * Reason)
```

Выполняет присваивание GLastRPCFailedReason из Reason. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 667–670

```
669 Записывает в GLastRPCFailedReason значение Reason
```

<a id="sym-1242715"></a>

## RPC_GetLastFailedReason

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 672 · function

```
const TCHAR * RPC_GetLastFailedReason()
```

AST · строки 672–675

```
674 Возвращает GLastRPCFailedReason
```

<a id="sym-1242716"></a>

## LexToString

Source/Runtime/CoreUObject/Private/UObject/CoreNet.cpp, строка 677 · function

```
const TCHAR * LexToString(const EChannelCloseReason Value)
```

AST · строки 677–696

```
679 Выбор ветви — switch (Value)
681   Ветка EChannelCloseReason::Destroyed
682     Возвращает TEXT("Destroyed")
683   Ветка EChannelCloseReason::Dormancy
684     Возвращает TEXT("Dormancy")
685   Ветка EChannelCloseReason::LevelUnloaded
686     Возвращает TEXT("LevelUnloaded")
687   Ветка EChannelCloseReason::Relevancy
688     Возвращает TEXT("Relevancy")
689   Ветка EChannelCloseReason::TearOff
690     Возвращает TEXT("TearOff")
691   Ветка EChannelCloseReason::Migrated
692     Возвращает TEXT("Migrated")
695 Возвращает TEXT("Unknown")
```

<a id="sym-1242717"></a>

## UE::Net::Private::FCoreNetContext::Get

Source/Runtime/CoreUObject/Private/UObject/CoreNetContext.cpp, строка 9 · function

```
FCoreNetContext * UE::Net::Private::FCoreNetContext::Get()
```

AST · строки 9–25

```
11 Объявляет — static FCoreNetContext* InstancePtr;
13 Если (!InstancePtr)
20   Объявляет — static FCoreNetContext Instance;
21   Записывает в InstancePtr значение &Instance
24 Возвращает InstancePtr
```

<a id="sym-1242718"></a>

## UE::Net::Private::FCoreNetContext::GetCurrentRemoteFunctionMode

Source/Runtime/CoreUObject/Private/UObject/CoreNetContext.cpp, строка 27 · function

```
ERemoteFunctionMode UE::Net::Private::FCoreNetContext::GetCurrentRemoteFunctionMode()
```

AST · строки 27–30

```
29 Возвращает RemoteFunctionStack.IsEmpty() ? ERemoteFunctionMode::None : RemoteFunctionStack.Top()
```

<a id="sym-1242719"></a>

## UE::Net::Private::FScopedRemoteRPCMode::FScopedRemoteRPCMode

Source/Runtime/CoreUObject/Private/UObject/CoreNetContext.cpp, строка 32 · function

```
UE::Net::Private::FScopedRemoteRPCMode::FScopedRemoteRPCMode(const UFunction * Function,ERemoteFunctionMode Mode)
```

AST · строки 32–44

```
35 Записывает в bAddToStack значение ((Function->FunctionFlags & FUNC_Net) != 0) && ((Function->FunctionFlags & (FUNC_NetClient | FUNC_NetServer | FUNC_NetMulticast)) == 0)
39 Если (bAddToStack)
41   Вызывает check(FCoreNetContext::Get()->RemoteFunctionStack.Num() < FCoreNetContext::MaxRemoteStackSize)
42   Вызывает FCoreNetContext::Get()->RemoteFunctionStack.Push(Mode)
```

<a id="sym-1242720"></a>

## UE::Net::Private::FScopedRemoteRPCMode::~FScopedRemoteRPCMode

Source/Runtime/CoreUObject/Private/UObject/CoreNetContext.cpp, строка 46 · function

```
UE::Net::Private::FScopedRemoteRPCMode::~FScopedRemoteRPCMode()
```

AST · строки 46–53

```
48 Если (bAddToStack)
50   Вызывает check(!FCoreNetContext::Get()->RemoteFunctionStack.IsEmpty())
51   Вызывает FCoreNetContext::Get()->RemoteFunctionStack.Pop()
```

<a id="sym-1242721"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogCoreRedirects)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1242722"></a>

## __anonb5efe2800102

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 44 · function

```
__anonb5efe2800102()
```

Лямбда AST с фрагментами · строки 44–52

```
43 Захват лямбды — []
45 Вызывает UE_LOGF(LogCoreRedirects, Log, "\n\n" "==========================================\n" "Dumping Wildcard Stats\n\n" "Lookups:\t\t\t\t%d\n" "Prediction Hit:\t\t\t%d\n" "Prediction Miss:\t\t%d\n" "==========================================", sWildcardLookups, sWildcardPredictHit, sWildcardPredictMiss)
```

<a id="sym-1242723"></a>

## UE::CoreRedirects::Private::FNameUtf8String::FNameUtf8String

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 73 · function

```
UE::CoreRedirects::Private::FNameUtf8String::FNameUtf8String()
```

AST · строки 73–73

```
73 Инициализирует — : UTF8()
73 Пустое тело функции.
```

<a id="sym-1242724"></a>

## UE::CoreRedirects::Private::FNameUtf8String::~FNameUtf8String

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 74 · function

```
UE::CoreRedirects::Private::FNameUtf8String::~FNameUtf8String()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1242725"></a>

## UE::CoreRedirects::Private::FNameUtf8String::FNameUtf8String

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 75 · function

```
UE::CoreRedirects::Private::FNameUtf8String::FNameUtf8String(FName Name)
```

AST · строки 75–83

```
76 Инициализирует — : UTF8()
79 Если (!Name.IsNone())
81   Вызывает Name.AppendString(UTF8)
```

<a id="sym-1242726"></a>

## UE::CoreRedirects::Private::FNameUtf8String::operator FUtf8StringView

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 85 · function

```
UE::CoreRedirects::Private::FNameUtf8String::operator FUtf8StringView() const
```

Границы Ctags · строки 85–88

```
87 Возвращает UTF8
```

<a id="sym-1242727"></a>

## UE::CoreRedirects::Private::FNameUtf8String::IsNone

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 90 · function

```
bool UE::CoreRedirects::Private::FNameUtf8String::IsNone() const
```

AST · строки 90–93

```
92 Возвращает Len() == 0
```

<a id="sym-1242728"></a>

## UE::CoreRedirects::Private::FNameUtf8String::GetData

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 95 · function

```
const UTF8CHAR * UE::CoreRedirects::Private::FNameUtf8String::GetData() const
```

Возвращает результат UTF8.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает UTF8.GetData()
```

<a id="sym-1242729"></a>

## UE::CoreRedirects::Private::FNameUtf8String::Len

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 100 · function

```
int32 UE::CoreRedirects::Private::FNameUtf8String::Len() const
```

Возвращает результат UTF8.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает UTF8.Len()
```

<a id="sym-1242730"></a>

## UE::CoreRedirects::Private::FNameUtf8String::ByteLength

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 105 · function

```
int32 UE::CoreRedirects::Private::FNameUtf8String::ByteLength() const
```

AST · строки 105–108

```
107 Возвращает UTF8.Len() * sizeof(UTF8CHAR)
```

<a id="sym-1242731"></a>

## UE::CoreRedirects::Private::FNameUtf8String::StartsWith

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 110 · function

```
bool UE::CoreRedirects::Private::FNameUtf8String::StartsWith(const FUtf8StringView InPrefix,ESearchCase::Type InSearchCase) const
```

AST · строки 110–113

```
112 Возвращает UTF8.ToView().StartsWith(InPrefix, InSearchCase)
```

<a id="sym-1242732"></a>

## UE::CoreRedirects::Private::FNameUtf8String::EndsWith

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 115 · function

```
bool UE::CoreRedirects::Private::FNameUtf8String::EndsWith(const FUtf8StringView InSuffix,ESearchCase::Type InSearchCase) const
```

AST · строки 115–118

```
117 Возвращает UTF8.ToView().EndsWith(InSuffix, InSearchCase)
```

<a id="sym-1242733"></a>

## UE::CoreRedirects::Private::FNameUtf8String::Contains

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 120 · function

```
bool UE::CoreRedirects::Private::FNameUtf8String::Contains(const FUtf8StringView InSubstring,ESearchCase::Type InSearchCase) const
```

AST · строки 120–123

```
122 Возвращает (INDEX_NONE != UE::String::FindFirst(UTF8, InSubstring, InSearchCase))
```

<a id="sym-1242734"></a>

## UE::CoreRedirects::Private::FNameUtf8String::ReplaceAt

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 125 · function

```
void UE::CoreRedirects::Private::FNameUtf8String::ReplaceAt(int32 Pos,int32 RemoveLen,FNameUtf8String & Str)
```

Передаёт управление UTF8.ReplaceAt с аргументами Pos, RemoveLen, Str. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает UTF8.ReplaceAt(Pos, RemoveLen, Str)
```

<a id="sym-1242735"></a>

## UE::CoreRedirects::Private::FNameUtf8String::RightChopInline

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 130 · function

```
void UE::CoreRedirects::Private::FNameUtf8String::RightChopInline(int Len)
```

Передаёт управление UTF8.RemoveAt с аргументами 0, Len. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает UTF8.RemoveAt(0, Len)
```

<a id="sym-1242736"></a>

## UE::CoreRedirects::Private::FCoreRedirectObjectUtf8Name::FCoreRedirectObjectUtf8Name

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 140 · function

```
UE::CoreRedirects::Private::FCoreRedirectObjectUtf8Name::FCoreRedirectObjectUtf8Name(const FCoreRedirectObjectName & InName)
```

AST · строки 140–145

```
141 Инициализирует — : ObjectName(InName.ObjectName) , OuterName(InName.OuterName) , PackageName(InName.PackageName)
144 Пустое тело функции.
```

<a id="sym-1242737"></a>

## UE::CoreRedirects::Private::FSubstringMatcher::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 154 · function

```
bool UE::CoreRedirects::Private::FSubstringMatcher::Matches(const FName LHS,const FNameUtf8String & RHSString,bool bPartialRHS)
```

AST · строки 154–165

```
156 Объявляет — const bool bLHSIsNone = LHS.IsNone();
157 Объявляет — const bool bRHSIsNone = RHSString.IsNone();
158 Если (bLHSIsNone || bRHSIsNone)
160   Возвращает bLHSIsNone == bRHSIsNone || (!bRHSIsNone || bPartialRHS)
163 Объявляет — FNameUtf8String LHSString(LHS);
164 Возвращает RHSString.Contains(LHSString, ESearchCase::IgnoreCase)
```

<a id="sym-1242738"></a>

## UE::CoreRedirects::Private::FPrefixMatcher::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 170 · function

```
bool UE::CoreRedirects::Private::FPrefixMatcher::Matches(const FName LHS,const FNameUtf8String & RHSString,bool bPartialRHS)
```

AST · строки 170–181

```
172 Объявляет — const bool bLHSIsNone = LHS.IsNone();
173 Объявляет — const bool bRHSIsNone = RHSString.IsNone();
174 Если (bLHSIsNone || bRHSIsNone)
176   Возвращает bLHSIsNone == bRHSIsNone || (!bRHSIsNone || bPartialRHS)
179 Объявляет — FNameUtf8String LHSString(LHS);
180 Возвращает RHSString.StartsWith(LHSString, ESearchCase::IgnoreCase)
```

<a id="sym-1242739"></a>

## UE::CoreRedirects::Private::FSuffixMatcher::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 186 · function

```
bool UE::CoreRedirects::Private::FSuffixMatcher::Matches(const FName LHS,const FNameUtf8String & RHSString,bool bPartialRHS)
```

AST · строки 186–197

```
188 Объявляет — const bool bLHSIsNone = LHS.IsNone();
189 Объявляет — const bool bRHSIsNone = RHSString.IsNone();
190 Если (bLHSIsNone || bRHSIsNone)
192   Возвращает bLHSIsNone == bRHSIsNone || (!bRHSIsNone || bPartialRHS)
195 Объявляет — FNameUtf8String LHSString(LHS);
196 Возвращает RHSString.EndsWith(LHSString, ESearchCase::IgnoreCase)
```

<a id="sym-1242740"></a>

## UE::CoreRedirects::Private::MatchWildcardRedirect

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 201 · function

```
bool UE::CoreRedirects::Private::MatchWildcardRedirect(const FCoreRedirectObjectName & InRedirect,const FCoreRedirectObjectUtf8Name & InUtf8Name,bool bPartialRHS)
```

AST · строки 201–217

```
204 Если (!Matcher::Matches(InRedirect.ObjectName, InUtf8Name.ObjectName, bPartialRHS))
206   Возвращает false
208 Если (!Matcher::Matches(InRedirect.OuterName, InUtf8Name.OuterName, bPartialRHS))
210   Возвращает false
212 Если (!Matcher::Matches(InRedirect.PackageName, InUtf8Name.PackageName, bPartialRHS))
214   Возвращает false
216 Возвращает true
```

<a id="sym-1242741"></a>

## UE::CoreRedirects::Private::MatchSubstring

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 219 · function

```
bool UE::CoreRedirects::Private::MatchSubstring(const FCoreRedirectObjectName & InSubstringRedirect,const FCoreRedirectObjectUtf8Name & InUtf8Name,bool bPartialRHS)
```

AST · строки 219–222

```
221 Возвращает MatchWildcardRedirect<FSubstringMatcher>(InSubstringRedirect, InUtf8Name, bPartialRHS)
```

<a id="sym-1242742"></a>

## UE::CoreRedirects::Private::MatchPrefix

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 224 · function

```
bool UE::CoreRedirects::Private::MatchPrefix(const FCoreRedirectObjectName & InPrefixRedirect,const FCoreRedirectObjectUtf8Name & InUtf8Name,bool bPartialRHS)
```

AST · строки 224–227

```
226 Возвращает MatchWildcardRedirect<FPrefixMatcher>(InPrefixRedirect, InUtf8Name, bPartialRHS)
```

<a id="sym-1242743"></a>

## UE::CoreRedirects::Private::MatchSuffix

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 229 · function

```
bool UE::CoreRedirects::Private::MatchSuffix(const FCoreRedirectObjectName & InSuffixRedirect,const FCoreRedirectObjectUtf8Name & InUtf8Name,bool bPartialRHS)
```

AST · строки 229–232

```
231 Возвращает MatchWildcardRedirect<FSuffixMatcher>(InSuffixRedirect, InUtf8Name, bPartialRHS)
```

<a id="sym-1242744"></a>

## UE::CoreRedirects::Private::RunAssetRedirectTests

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 235 · function

```
bool UE::CoreRedirects::Private::RunAssetRedirectTests()
```

AST · строки 235–427

```
237 Объявляет — bool bSuccess = true;
240 Объявляет — TMap<FSoftObjectPath, FSoftObjectPath> Redirects;
242 Операция — struct FTestDefinition { const TCHAR* Origin = nullptr; const TCHAR* Destination = nullptr; const TCHAR* TestDescription = nullptr; ECoreRedirectFlags RedirectFlags = ECoreRedirectFlags::None; bool ExpectTrue = true; }
250 Объявляет — TArray<FTestDefinition> Tests;
254 Объявляет — FTestDefinition& BasicTest = Tests.AddDefaulted_GetRef();
255 Записывает в BasicTest.Origin значение TEXT("/Game/BasicName.BasicName")
256 Записывает в BasicTest.Destination значение TEXT("/Game/BasicNewName.BasicNewName")
257 Записывает в BasicTest.TestDescription значение TEXT("basic asset redirect with Type_Object")
258 Записывает в BasicTest.RedirectFlags значение ECoreRedirectFlags::Type_Object
259 Записывает в BasicTest.ExpectTrue значение true
262 Объявляет — FSoftObjectPath SourcePath(BasicTest.Origin);
263 Объявляет — FSoftObjectPath DestPath(BasicTest.Destination);
264 Вызывает Redirects.Add(SourcePath, DestPath)
270 Объявляет — FTestDefinition& DefaultObjectTest = Tests.AddDefaulted_GetRef();
271 Записывает в DefaultObjectTest.Origin значение TEXT("/Plugin/bp_orig_name.Default__bp_orig_name_C")
272 Записывает в DefaultObjectTest.Destination значение TEXT("/Plugin/bp_new_name.Default__bp_new_name_C")
273 Записывает в DefaultObjectTest.TestDescription значение TEXT("default object asset redirect with Type_Object")
274 Записывает в DefaultObjectTest.RedirectFlags значение ECoreRedirectFlags::Type_Object
275 Записывает в DefaultObjectTest.ExpectTrue значение true
277 Объявляет — FTestDefinition& BPGCTest = Tests.AddDefaulted_GetRef();
278 Записывает в BPGCTest.Origin значение TEXT("/Plugin/bp_orig_name.bp_orig_name_C")
279 Записывает в BPGCTest.Destination значение TEXT("/Plugin/bp_new_name.bp_new_name_C")
280 Записывает в BPGCTest.TestDescription значение TEXT("default BPGC asset redirect with Type_Class")
281 Записывает в BPGCTest.RedirectFlags значение ECoreRedirectFlags::Type_Class
282 Записывает в BPGCTest.ExpectTrue значение true
284 Объявляет — FTestDefinition& InstanceOnlyTest = Tests.AddDefaulted_GetRef();
285 Записывает в InstanceOnlyTest.Origin значение BPGCTest.Origin
286 Записывает в InstanceOnlyTest.Destination значение BPGCTest.Destination
287 Записывает в InstanceOnlyTest.RedirectFlags значение ECoreRedirectFlags::Type_Class | ECoreRedirectFlags::Category_InstanceOnly
288 Записывает в InstanceOnlyTest.TestDescription значение TEXT("category instance only")
289 Записывает в InstanceOnlyTest.ExpectTrue значение false
292 Объявляет — FSoftObjectPath SourcePath(TEXT("/Plugin/bp_orig_name.Default__bp_orig_name_C"));
293 Объявляет — FSoftObjectPath DestPath(TEXT("/Plugin/bp_new_name.Default__bp_new_name_C"));
294 Вызывает Redirects.Add(SourcePath, DestPath)
298 Объявляет — FSoftObjectPath SourcePath(TEXT("/Plugin/bp_orig_name.bp_orig_name_C"));
299 Объявляет — FSoftObjectPath DestPath(TEXT("/Plugin/bp_new_name.bp_new_name_C"));
300 Вызывает Redirects.Add(SourcePath, DestPath)
304 Объявляет — FSoftObjectPath SourcePath(TEXT("/Plugin/bp_orig_name.bp_orig_name"));
305 Объявляет — FSoftObjectPath DestPath(TEXT("/Plugin/bp_new_name.bp_new_name"));
306 Вызывает Redirects.Add(SourcePath, DestPath)
310 Вызывает FCoreRedirects::AddAssetRedirects(Redirects)
312 Если (!FCoreRedirects::ValidateAssetRedirects())
314   Записывает в bSuccess значение false
315   Вызывает UE_LOGF(LogCoreRedirects, Error, "Failed asset redirect validation.")
318 Перебор — for (auto& Test : Tests)
320   Объявляет — FCoreRedirectObjectName OldName(Test.Origin);
321   Объявляет — FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName(Test.RedirectFlags, OldName);
322   Если (NewName.ToString().Equals(Test.Destination) != Test.ExpectTrue)
324     Записывает в bSuccess значение false
325     Вызывает UE_LOGF(LogCoreRedirects, Error, "Failed %ls. Source = %ls was unexpectedly redirected to %ls", Test.TestDescription, Test.Origin, *NewName.ToString())
328   Если (Test.ExpectTrue)
330     Объявляет — TArray<FCoreRedirectObjectName> OldNames;
331     Если (!FCoreRedirects::FindPreviousNames(Test.RedirectFlags, NewName, OldNames))
333       Записывает в bSuccess значение false
334       Вызывает UE_LOGF(LogCoreRedirects, Error, "Failed to FindPreviousNames for %ls", Test.Destination)
336     Иначе
338       Объявляет — bool bContainsName = false;
339       Перебор — for (const FCoreRedirectObjectName& ReverseOldName : OldNames)
341         Если (ReverseOldName.ToString().Compare(Test.Origin))
343           Записывает в bContainsName значение true
344           Выходит из ближайшего цикла или switch — break;
347       Если (!bContainsName)
349         Записывает в bSuccess значение false
350         Вызывает UE_LOGF(LogCoreRedirects, Error, "Failed to find expected previous name for %ls", Test.Destination)
357 Вызывает FCoreRedirects::RemoveAllAssetRedirects()
358 Перебор — for (auto& Test : Tests)
360   Объявляет — FCoreRedirectObjectName OldName(Test.Origin);
361   Объявляет — FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName(Test.RedirectFlags, OldName);
362   Если (!NewName.ToString().Equals(Test.Origin))
364     Записывает в bSuccess значение false
365     Вызывает UE_LOGF(LogCoreRedirects, Error, "Found unexpected redirect from %ls to %ls", Test.Origin, *NewName.ToString())
370 Ветка препроцессора — #if WITH_EDITOR
373   Объявляет — TArray<const FCoreRedirect> RedirectList;
374   Вызывает GRedirectCollector.EnumerateRedirectsUnderLock([&RedirectList](FRedirectCollector::FRedirectionData& Data) { RedirectList.Emplace(ECoreRedirectFlags::Type_Asset, Data.GetSource().ToString(), Data.GetFirstTarget().ToString()); })
381   Вызывает FCoreRedirects::AddRedirectList(RedirectList, TEXT("GRedirectCollector"))
382   Если (!FCoreRedirects::ValidateAssetRedirects())
384     Записывает в bSuccess значение false
385     Вызывает UE_LOGF(LogCoreRedirects, Error, "Failed asset redirect validation.")
388   Вызывает FCoreRedirects::RemoveAllAssetRedirects()
393 Объявляет — TMap<FSoftObjectPath, FSoftObjectPath> ChainRedirects;
396 Объявляет — FSoftObjectPath SourcePath(TEXT("/Game/Chain_FirstName.Chain_FirstName"));
397 Объявляет — FSoftObjectPath DestPath(TEXT("/Game/Chain_SecondName.Chain_SecondName"));
398 Вызывает ChainRedirects.Add(SourcePath, DestPath)
402 Объявляет — FSoftObjectPath SourcePath(TEXT("/Game/Chain_SecondName.Chain_SecondName"));
403 Объявляет — FSoftObjectPath DestPath(TEXT("/Game/Chain_ThirdName.Chain_ThirdName"));
404 Вызывает ChainRedirects.Add(SourcePath, DestPath)
408 Объявляет — FSoftObjectPath SourcePath(TEXT("/Game/Chain_ThirdName.Chain_ThirdName"));
409 Объявляет — FSoftObjectPath DestPath(TEXT("/Game/Chain_FourthName.Chain_FourthName"));
410 Вызывает ChainRedirects.Add(SourcePath, DestPath)
413 Вызывает FCoreRedirects::AddAssetRedirects(ChainRedirects)
414 Если (FCoreRedirects::ValidateAssetRedirects())
416   Записывает в bSuccess значение false
417   Вызывает UE_LOGF(LogCoreRedirects, Error, "Failed to detect erroneous chained redirect in ValidateAssetRedirects()")
419 Вызывает FCoreRedirects::RemoveAllAssetRedirects()
424 Вызывает FCoreRedirects::AddAssetRedirects(Redirects)
426 Возвращает bSuccess
```

<a id="sym-1242745"></a>

## UE::CoreRedirects::Private::RunAssetRedirectTests::__anonb5efe2800202

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 375 · function

```
UE::CoreRedirects::Private::RunAssetRedirectTests::__anonb5efe2800202(FRedirectCollector::FRedirectionData& Data)
```

Лямбда AST · строки 375–379

```
374 Захват лямбды — [&RedirectList]
376 Вызывает RedirectList.Emplace(ECoreRedirectFlags::Type_Asset, Data.GetSource().ToString(), Data.GetFirstTarget().ToString())
```

<a id="sym-1242746"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 430 · function

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const FTopLevelAssetPath & TopLevelAssetPath)
```

AST · строки 430–433

```
431 Инициализирует — : FCoreRedirectObjectName(TopLevelAssetPath.GetAssetName(), NAME_None, TopLevelAssetPath.GetPackageName())
432 Пустое тело функции.
```

<a id="sym-1242747"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 435 · function

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const FSoftObjectPath & SoftObjectPath)
```

AST · строки 435–449

```
437 Если (!SoftObjectPath.IsSubobject())
439   Записывает в PackageName значение SoftObjectPath.GetLongPackageFName()
440   Записывает в ObjectName значение SoftObjectPath.GetAssetFName()
442 Иначе
444   Если (!ExpandNames(SoftObjectPath.ToString(), ObjectName, OuterName, PackageName))
446     Вызывает Reset()
```

<a id="sym-1242748"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 451 · function

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const FString & InString)
```

AST · строки 451–457

```
453 Если (!ExpandNames(InString, ObjectName, OuterName, PackageName))
455   Вызывает Reset()
```

<a id="sym-1242749"></a>

## FCoreRedirectObjectName::FCoreRedirectObjectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 459 · function

```
FCoreRedirectObjectName::FCoreRedirectObjectName(const class UObject * Object)
```

AST · строки 459–496

```
462 Если (Object)
464   Объявляет — UObject* Outer = Object->GetOuter();
466   Если (!Outer)
468     Записывает в PackageName значение Object->GetFName()
471   Иначе
473     Объявляет — FString OuterString;
474     Записывает в ObjectName значение Object->GetFName()
477     Цикл с условием — while (Outer)
479       Объявляет — UObject* NextOuter = Outer->GetOuter();
480       Если (!NextOuter)
482         Записывает в OuterName значение FName(*OuterString)
483         Записывает в PackageName значение Outer->GetFName()
484         Выходит из ближайшего цикла или switch — break;
486       Если (!OuterString.IsEmpty())
488         Вызывает OuterString.AppendChar(TEXT('.'))
490       Вызывает OuterString.Append(Outer->GetName())
492       Записывает в Outer значение NextOuter
```

<a id="sym-1242750"></a>

## FCoreRedirectObjectName::ToString

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 498 · function

```
FString FCoreRedirectObjectName::ToString() const
```

Возвращает результат CombineNames с аргументами ObjectName, OuterName, PackageName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает CombineNames(ObjectName, OuterName, PackageName)
```

<a id="sym-1242751"></a>

## FCoreRedirectObjectName::Reset

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 503 · function

```
void FCoreRedirectObjectName::Reset()
```

AST · строки 503–506

```
505 Записывает в ObjectName значение OuterName = PackageName = NAME_None
```

<a id="sym-1242752"></a>

## FCoreRedirects::FWildcardData::Add

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 508 · function

```
void FCoreRedirects::FWildcardData::Add(const FCoreRedirect & Redirect)
```

Границы Ctags · строки 508–524

```
510 Если (Redirect.IsSubstringMatch())
512   Вызывает Substrings.Add(Redirect)
514 Иначе
514   Если (Redirect.IsPrefixMatch())
516     Вызывает Prefixes.Add(Redirect)
518   Иначе
520     Вызывает check(Redirect.IsSuffixMatch())
521     Вызывает Suffixes.Add(Redirect)
523 Вызывает AddPredictionWords(Redirect)
```

<a id="sym-1242753"></a>

## FCoreRedirects::FWildcardData::AddPredictionWords

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 526 · function

```
void FCoreRedirects::FWildcardData::AddPredictionWords(const FCoreRedirect & Redirect)
```

Границы Ctags · строки 526–563

```
528 Объявляет — using namespace UE::CoreRedirects::Private;
530 Объявляет — const FName Names[3] = { Redirect.OldName.ObjectName, Redirect.OldName.OuterName, Redirect.OldName.PackageName };
531 Перебор — for (const FName& Name : Names)
533   Если (Name.IsNone())
535     Переходит к следующей итерации — continue;
538   Объявляет — FNameUtf8String NameView(Name);
544   Объявляет — FUtf8StringView CommonPrefixes[] = { "/", "Script/", "Temp/", "Extra/", "Memory/", "Config/", "Game/", "Engine/", "Transient/", "Niagara/"};
547   Перебор — for (FUtf8StringView Prefix : CommonPrefixes)
552     Если (NameView.Len() > Prefix.Len() && NameView.StartsWith(Prefix, ESearchCase::IgnoreCase))
554       Вызывает NameView.RightChopInline(Prefix.Len())
561   Вызывает PredictMatch.AddPredictionWord((uint8*) NameView.GetData(), (uint16) NameView.ByteLength())
```

<a id="sym-1242754"></a>

## FCoreRedirects::FWildcardData::MatchSubstringApproximate

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 565 · function

```
bool FCoreRedirects::FWildcardData::MatchSubstringApproximate(const UE::CoreRedirects::Private::FCoreRedirectObjectUtf8Name & InUtf8Name) const
```

Границы Ctags · строки 565–583

```
567 Объявляет — using namespace UE::CoreRedirects::Private;
569 Объявляет — const FNameUtf8String* Names[3] = { &InUtf8Name.ObjectName, &InUtf8Name.OuterName, &InUtf8Name.PackageName };
570 Перебор — for (const FNameUtf8String* Name : Names)
572   Если (Name->IsNone())
574     Переходит к следующей итерации — continue;
577   Если (PredictMatch.MatchApproximate((const uint8*) Name->GetData(), (uint16) Name->ByteLength()))
579     Возвращает true
582 Возвращает false
```

<a id="sym-1242755"></a>

## FCoreRedirects::FWildcardData::Rebuild

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 585 · function

```
void FCoreRedirects::FWildcardData::Rebuild()
```

Границы Ctags · строки 585–603

```
587 Вызывает PredictMatch.Reset()
589 Перебор — for (const FCoreRedirect& Redirect : Prefixes)
591   Вызывает AddPredictionWords(Redirect)
594 Перебор — for (const FCoreRedirect& Redirect : Suffixes)
596   Вызывает AddPredictionWords(Redirect)
599 Перебор — for (const FCoreRedirect& Redirect : Substrings)
601   Вызывает AddPredictionWords(Redirect)
```

<a id="sym-1242756"></a>

## FCoreRedirects::FWildcardData::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 605 · function

```
bool FCoreRedirects::FWildcardData::Matches(ECoreRedirectFlags InFlags,const FCoreRedirectObjectName & InName,ECoreRedirectMatchFlags InMatchFlags,TArray<const FCoreRedirect * > & OutFoundRedirects) const
```

Границы Ctags · строки 605–675

```
608 Объявляет — using namespace UE::CoreRedirects::Private;
610 Объявляет — bool bFound = false;
611 Объявляет — const bool bPartialRHS = EnumHasAnyFlags(InMatchFlags, ECoreRedirectMatchFlags::AllowPartialMatch);
615 Объявляет — const bool bSubstringMatch = EnumHasAllFlags(InFlags, ECoreRedirectFlags::Option_MatchSubstring);
616 Объявляет — const bool bPrefixMatch = EnumHasAllFlags(InFlags, ECoreRedirectFlags::Option_MatchPrefix);
617 Объявляет — const bool bSuffixMatch = EnumHasAllFlags(InFlags, ECoreRedirectFlags::Option_MatchSuffix);
620 Если ((!bSubstringMatch && !bPrefixMatch && !bSuffixMatch) || (Prefixes.IsEmpty() && Suffixes.IsEmpty() && Substrings.IsEmpty()))
623   Возвращает false
626 Объявляет — const FCoreRedirectObjectUtf8Name ObjectUtf8Name(InName);
628 Вызывает COREREDIRECT_STATS_UPDATE_PREDICTION_LOOKUP()
632 Если (MatchSubstringApproximate(ObjectUtf8Name))
635   Если (bPrefixMatch)
637     Перебор — for (const FCoreRedirect& CheckRedirect : Prefixes)
639       Если (MatchPrefix(CheckRedirect.OldName, ObjectUtf8Name, bPartialRHS))
641         Записывает в bFound значение true
642         Вызывает OutFoundRedirects.Add(&CheckRedirect)
647   Если (bSuffixMatch)
649     Перебор — for (const FCoreRedirect& CheckRedirect : Suffixes)
651       Если (MatchSuffix(CheckRedirect.OldName, ObjectUtf8Name, bPartialRHS))
653         Записывает в bFound значение true
654         Вызывает OutFoundRedirects.Add(&CheckRedirect)
659   Если (bSubstringMatch )
661     Перебор — for (const FCoreRedirect& CheckRedirect : Substrings)
663       Если (MatchSubstring(CheckRedirect.OldName, ObjectUtf8Name, bPartialRHS))
665         Записывает в bFound значение true
666         Вызывает OutFoundRedirects.Add(&CheckRedirect)
671   Вызывает COREREDIRECT_STATS_UPDATE_PREDICTION_RESULT(bFound)
674 Возвращает bFound
```

<a id="sym-1242757"></a>

## FCoreRedirectObjectName::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 677 · function

```
bool FCoreRedirectObjectName::Matches(const FCoreRedirectObjectName & Other,EMatchFlags MatchFlags) const
```

AST · строки 677–729

```
679 Объявляет — using namespace UE::CoreRedirects::Private;
681 Объявляет — bool bPartialLHS = !EnumHasAnyFlags(MatchFlags, EMatchFlags::DisallowPartialLHSMatch);
682 Объявляет — bool bPartialRHS = EnumHasAnyFlags(MatchFlags, EMatchFlags::AllowPartialRHSMatch);
683 Объявляет — bool bSubstring = EnumHasAllFlags(MatchFlags, EMatchFlags::CheckSubString);
684 Объявляет — bool bPrefix = EnumHasAllFlags(MatchFlags, EMatchFlags::CheckPrefix);
685 Объявляет — bool bSuffix = EnumHasAllFlags(MatchFlags, EMatchFlags::CheckSuffix);
688 Если (bSubstring)
690   Возвращает MatchSubstring(*this, Other, bPartialRHS)
692 Иначе
692   Если (bPrefix)
694     Возвращает MatchPrefix(*this, Other, bPartialRHS)
696   Иначе
696     Если (bSuffix)
698       Возвращает MatchSuffix(*this, Other, bPartialRHS)
701 Объявляет — auto FieldMatches = [bPartialLHS, bPartialRHS, bSubstring, bPrefix, bSuffix](FName LHS, FName RHS) { if (LHS == RHS) return true; const bool bLHSIsNone = LHS.IsNone(); const bool bRHSIsNone = RHS.IsNone(); if (bLHSIsNone || bRHSIsNone) { return (!bLHSIsNone || bPartialLHS) && (!bRHSIsNone || bPartialRHS); } return false; };
716 Если (!FieldMatches(ObjectName, Other.ObjectName))
718   Возвращает false
720 Если (!FieldMatches(OuterName, Other.OuterName))
722   Возвращает false
724 Если (!FieldMatches(PackageName, Other.PackageName))
726   Возвращает false
728 Возвращает true
```

<a id="sym-1242758"></a>

## FCoreRedirectObjectName::Matches::__anonb5efe2800302

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 702 · function

```
FCoreRedirectObjectName::Matches::__anonb5efe2800302(FName LHS, FName RHS)
```

Лямбда AST · строки 702–714

```
701 Захват лямбды — [bPartialLHS, bPartialRHS, bSubstring, bPrefix, bSuffix]
703 Если (LHS == RHS)
704   Возвращает true
706 Объявляет — const bool bLHSIsNone = LHS.IsNone();
707 Объявляет — const bool bRHSIsNone = RHS.IsNone();
708 Если (bLHSIsNone || bRHSIsNone)
710   Возвращает (!bLHSIsNone || bPartialLHS) && (!bRHSIsNone || bPartialRHS)
713 Возвращает false
```

<a id="sym-1242759"></a>

## WildcardMatchScore

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 732 · function

```
int32 WildcardMatchScore(const FCoreRedirectObjectName Redirect,const FCoreRedirectObjectName & Other,bool bPartialRHS)
```

AST · строки 732–778

```
734 Объявляет — using namespace UE::CoreRedirects::Private;
737 Объявляет — int32 MatchScore = 1;
738 Если (Redirect.ObjectName != NAME_None)
740   Объявляет — FNameUtf8String OtherName(Other.ObjectName);
741   Если (Matcher::Matches(Redirect.ObjectName, OtherName, bPartialRHS))
744     Обновляет MatchScore операцией += с 16
746   Иначе
748     Возвращает 0
752 Если (Redirect.OuterName != NAME_None)
754   Объявляет — FNameUtf8String OtherName(Other.OuterName);
755   Если (Matcher::Matches(Redirect.OuterName, OtherName, bPartialRHS))
757     Обновляет MatchScore операцией += с 8
759   Иначе
761     Возвращает 0
765 Если (Redirect.PackageName != NAME_None)
767   Объявляет — FNameUtf8String OtherName(Other.PackageName);
768   Если (Matcher::Matches(Redirect.PackageName, OtherName, bPartialRHS))
770     Обновляет MatchScore операцией += с 4
772   Иначе
774     Возвращает 0
777 Возвращает MatchScore
```

<a id="sym-1242760"></a>

## FCoreRedirectObjectName::MatchScore

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 780 · function

```
int32 FCoreRedirectObjectName::MatchScore(const FCoreRedirectObjectName & Other,ECoreRedirectFlags RedirectFlags,ECoreRedirectMatchFlags MatchFlags) const
```

AST · строки 780–845

```
782 Объявляет — int32 MatchScore = 2;
783 Если (!EnumHasAnyFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchWildcardMask))
785   Если (ObjectName != NAME_None)
787     Если (ObjectName == Other.ObjectName)
790       Обновляет MatchScore операцией += с 16
792     Иначе
794       Возвращает 0
798   Если (OuterName != NAME_None)
800     Если (OuterName == Other.OuterName)
802       Обновляет MatchScore операцией += с 8
804     Иначе
806       Возвращает 0
810   Если (PackageName != NAME_None)
812     Если (PackageName == Other.PackageName)
814       Обновляет MatchScore операцией += с 4
816     Иначе
818       Возвращает 0
822 Иначе
824   Объявляет — using namespace UE::CoreRedirects::Private;
825   Объявляет — const bool bPartialRHS = EnumHasAnyFlags(MatchFlags, ECoreRedirectMatchFlags::AllowPartialMatch);
826   Если (EnumHasAnyFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchPrefix))
828     Возвращает WildcardMatchScore<FPrefixMatcher>(*this, Other, bPartialRHS)
830   Иначе
830     Если (EnumHasAnyFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchSuffix))
832       Возвращает WildcardMatchScore<FSuffixMatcher>(*this, Other, bPartialRHS)
834     Иначе
834       Если (EnumHasAnyFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchSubstring))
836         Возвращает WildcardMatchScore<FSubstringMatcher>(*this, Other, bPartialRHS)
838       Иначе
840         Вызывает checkNoEntry()
844 Возвращает MatchScore
```

<a id="sym-1242761"></a>

## FCoreRedirectObjectName::UnionFieldsInline

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 847 · function

```
void FCoreRedirectObjectName::UnionFieldsInline(const FCoreRedirectObjectName & Other)
```

AST · строки 847–861

```
849 Если (ObjectName.IsNone())
851   Записывает в ObjectName значение Other.ObjectName
853 Если (OuterName.IsNone())
855   Записывает в OuterName значение Other.OuterName
857 Если (PackageName.IsNone())
859   Записывает в PackageName значение Other.PackageName
```

<a id="sym-1242762"></a>

## FCoreRedirectObjectName::GetSearchKey

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 863 · function

```
FName FCoreRedirectObjectName::GetSearchKey(ECoreRedirectFlags Type) const
```

AST · строки 863–871

```
865 Если (EnumHasAnyFlags(Type, ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Type_Asset))
867   Возвращает PackageName
870 Возвращает ObjectName
```

<a id="sym-1242763"></a>

## FCoreRedirectObjectName::HasValidCharacters

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 873 · function

```
bool FCoreRedirectObjectName::HasValidCharacters(ECoreRedirectFlags Type) const
```

AST · строки 873–896

```
875 Объявляет — static FString InvalidObjectNameCharacters = ".\n\r\t";
876 Если (FPackageName::IsVersePackage(WriteToString<NAME_SIZE>(PackageName)))
883   Объявляет — static FString InvalidVerseCharacters = "\n\r\t";
884   Возвращает ObjectName.IsValidXName(InvalidObjectNameCharacters) && OuterName.IsValidXName(InvalidVerseCharacters) && PackageName.IsValidXName(InvalidVerseCharacters)
889 Объявляет — static FString InvalidRedirectNameCharacters = "\"',|&!~\n\r\t@#(){}[]=;^%$`";
890 Объявляет — const bool bUsePermissiveObjectNames = EnumHasAnyFlags(Type, ECoreRedirectFlags::Type_Object | ECoreRedirectFlags::Type_Property | ECoreRedirectFlags::Type_Function);
893 Возвращает ObjectName.IsValidXName(bUsePermissiveObjectNames ? InvalidObjectNameCharacters : InvalidRedirectNameCharacters) && OuterName.IsValidXName(InvalidRedirectNameCharacters) && PackageName.IsValidXName(InvalidRedirectNameCharacters)
```

<a id="sym-1242764"></a>

## FCoreRedirectObjectName::ExpandNames

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 898 · function

```
bool FCoreRedirectObjectName::ExpandNames(const FStringView InStringView,FName & OutName,FName & OutOuter,FName & OutPackage)
```

AST · строки 898–993

```
900 Объявляет — FStringView FullStringView = InStringView.TrimStartAndEnd();
901 Вызывает FullStringView.TrimStartAndEndInline()
905 Объявляет — int32 SlashIndex = INDEX_NONE;
906 Объявляет — int32 FirstPeriodIndex = INDEX_NONE;
907 Объявляет — int32 LastPeriodIndex = INDEX_NONE;
908 Объявляет — int32 FirstColonIndex = INDEX_NONE;
909 Объявляет — int32 LastColonIndex = INDEX_NONE;
910 Вызывает FullStringView.FindChar(TEXT('/'), SlashIndex)
911 Вызывает FullStringView.FindChar(TEXT('.'), FirstPeriodIndex)
912 Вызывает FullStringView.FindChar(TEXT(':'), FirstColonIndex)
914 Если (FirstColonIndex != INDEX_NONE && (FirstPeriodIndex == INDEX_NONE || FirstColonIndex < FirstPeriodIndex))
917   Записывает в FirstPeriodIndex значение FirstColonIndex
920 Если (FirstPeriodIndex == INDEX_NONE)
923   Если (FullStringView.Len() >= NAME_SIZE)
925     Возвращает false
929   Если (SlashIndex != INDEX_NONE)
931     Записывает в OutPackage значение FName(FullStringView)
933   Иначе
935     Записывает в OutName значение FName(FullStringView)
937   Возвращает true
940 Вызывает FullStringView.FindLastChar(TEXT('.'), LastPeriodIndex)
941 Вызывает FullStringView.FindLastChar(TEXT(':'), LastColonIndex)
943 Если (LastColonIndex != INDEX_NONE && (LastPeriodIndex == INDEX_NONE || LastColonIndex > LastPeriodIndex))
946   Записывает в LastPeriodIndex значение LastColonIndex
949 Если (SlashIndex == INDEX_NONE)
952   Если (LastPeriodIndex >= NAME_SIZE)
954     Возвращает false
958   Записывает в OutOuter значение FName(FullStringView.Mid(0, LastPeriodIndex))
960 Иначе
963   Если (FirstPeriodIndex >= NAME_SIZE)
965     Возвращает false
968   Записывает в OutPackage значение FName(FullStringView.Left(FirstPeriodIndex))
969   Если (FirstPeriodIndex != LastPeriodIndex)
971     Объявляет — const int32 StartPos = FirstPeriodIndex + 1;
972     Объявляет — const int32 Count = LastPeriodIndex - FirstPeriodIndex - 1;
974     Если (Count >= NAME_SIZE)
976       Возвращает false
980     Записывает в OutOuter значение FName(FullStringView.Mid(StartPos, Count))
984 Объявляет — const int32 StartPos = LastPeriodIndex + 1;
986 Если ((FullStringView.Len() - StartPos) >= NAME_SIZE)
988   Возвращает false
990 Записывает в OutName значение FName(FullStringView.Mid(StartPos))
992 Возвращает true
```

<a id="sym-1242765"></a>

## FCoreRedirectObjectName::CombineNames

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 995 · function

```
FString FCoreRedirectObjectName::CombineNames(FName NewName,FName NewOuter,FName NewPackage)
```

AST · строки 995–1037

```
997 Объявляет — TArray<FString> CombineStrings;
999 Если (NewOuter != NAME_None)
1002   Объявляет — FString OuterString = NewOuter.ToString();
1003   Объявляет — int32 DelimIndex = INDEX_NONE;
1005   Если (OuterString.FindChar(TEXT('.'), DelimIndex) || OuterString.FindChar(TEXT(':'), DelimIndex))
1007     Если (NewPackage != NAME_None)
1009       Возвращает FString::Printf(TEXT("%s.%s.%s"), *NewPackage.ToString(), *NewOuter.ToString(), *NewName.ToString())
1011     Иначе
1013       Возвращает FString::Printf(TEXT("%s.%s"), *NewOuter.ToString(), *NewName.ToString())
1016   Иначе
1018     Если (NewPackage != NAME_None)
1020       Возвращает FString::Printf(TEXT("%s.%s:%s"), *NewPackage.ToString(), *NewOuter.ToString(), *NewName.ToString())
1022     Иначе
1024       Возвращает FString::Printf(TEXT("%s:%s"), *NewOuter.ToString(), *NewName.ToString())
1028 Иначе
1028   Если (NewPackage != NAME_None)
1030     Если (NewName != NAME_None)
1032       Возвращает FString::Printf(TEXT("%s.%s"), *NewPackage.ToString(), *NewName.ToString())
1034     Возвращает NewPackage.ToString()
1036 Возвращает NewName.ToString()
```

<a id="sym-1242766"></a>

## UE::CoreRedirects::SplitFirstComponent

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1042 · function

```
void UE::CoreRedirects::SplitFirstComponent(FName Text,FStringBuilderBase & Buffer,FStringView & OutFirst,FStringView & OutRemainder)
```

AST · строки 1042–1073

```
1044 Если (Text.IsNone())
1046   Записывает в OutFirst значение FStringView()
1047   Записывает в OutRemainder значение FStringView()
1048   Завершает вызов без значения
1051 Вызывает Buffer.Reset()
1052 Операция — Buffer << Text
1054 Перебор — for (TCHAR& C : Buffer)
1056   Если (C == SUBOBJECT_DELIMITER_CHAR)
1058     Записывает в C значение '.'
1061 Объявляет — FStringView TextStr(Buffer);
1062 Объявляет — int32 FirstDotIndex;
1063 Если (TextStr.FindChar('.', FirstDotIndex))
1065   Записывает в OutFirst значение TextStr.Left(FirstDotIndex)
1066   Записывает в OutRemainder значение TextStr.RightChop(FirstDotIndex + 1)
1068 Иначе
1070   Записывает в OutFirst значение TextStr
1071   Записывает в OutRemainder значение FStringView()
```

<a id="sym-1242767"></a>

## UE::CoreRedirects::SplitLastComponent

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1075 · function

```
void UE::CoreRedirects::SplitLastComponent(FName Text,FStringBuilderBase & Buffer,FStringView & OutRemainder,FStringView & OutLast)
```

AST · строки 1075–1106

```
1077 Если (Text.IsNone())
1079   Записывает в OutRemainder значение FStringView()
1080   Записывает в OutLast значение FStringView()
1081   Завершает вызов без значения
1084 Вызывает Buffer.Reset()
1085 Операция — Buffer << Text
1087 Перебор — for (TCHAR& C : Buffer)
1089   Если (C == SUBOBJECT_DELIMITER_CHAR)
1091     Записывает в C значение '.'
1094 Объявляет — FStringView TextStr(Buffer);
1095 Объявляет — int32 LastDotIndex;
1096 Если (TextStr.FindLastChar('.', LastDotIndex))
1098   Записывает в OutRemainder значение TextStr.Left(LastDotIndex)
1099   Записывает в OutLast значение TextStr.RightChop(LastDotIndex + 1)
1101 Иначе
1103   Записывает в OutRemainder значение FStringView()
1104   Записывает в OutLast значение TextStr
```

<a id="sym-1242768"></a>

## FCoreRedirectObjectName::AppendObjectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1110 · function

```
FCoreRedirectObjectName FCoreRedirectObjectName::AppendObjectName(const FCoreRedirectObjectName & Parent,FName ObjectName)
```

AST · строки 1110–1181

```
1113 Объявляет — using namespace UE::CoreRedirects;
1115 Если (Parent.ObjectName.IsNone())
1117   Если (Parent.OuterName.IsNone())
1119     Если (Parent.PackageName.IsNone())
1122       Возвращает FCoreRedirectObjectName(NAME_None, NAME_None, ObjectName)
1124     Иначе
1127       Возвращает FCoreRedirectObjectName(ObjectName, NAME_None, Parent.PackageName)
1130   Иначе
1134     Возвращает FCoreRedirectObjectName(ObjectName, Parent.OuterName, Parent.PackageName)
1137 Иначе
1139   Если (Parent.OuterName.IsNone())
1141     Если (Parent.PackageName.IsNone())
1145       Возвращает FCoreRedirectObjectName(ObjectName, NAME_None, Parent.ObjectName)
1147     Иначе
1151       Возвращает FCoreRedirectObjectName(ObjectName, Parent.ObjectName, Parent.PackageName)
1154   Иначе
1156     Если (Parent.PackageName.IsNone())
1160       Объявляет — TStringBuilder<NAME_SIZE> OuterNameBuffer;
1161       Объявляет — FStringView PackageName;
1162       Объявляет — FStringView OuterNameStr;
1163       Вызывает SplitFirstComponent(Parent.OuterName, OuterNameBuffer, PackageName, OuterNameStr)
1164       Если (PackageName.Len() == 0)
1167         Возвращает AppendObjectName(FCoreRedirectObjectName(Parent.ObjectName, NAME_None, NAME_None), ObjectName)
1169       Объявляет — FName OuterName = OuterNameStr.Len() > 0 ? FName(OuterNameStr) : NAME_None;
1170       Возвращает AppendObjectName(FCoreRedirectObjectName(Parent.ObjectName, OuterName, FName(PackageName)), ObjectName)
1172     Иначе
1175       Объявляет — TStringBuilder<NAME_SIZE> NewOuterNameBuffer(InPlace, Parent.OuterName);
1176       Операция — NewOuterNameBuffer << '.' << Parent.ObjectName
1177       Возвращает FCoreRedirectObjectName(ObjectName, FName(NewOuterNameBuffer.ToView()), Parent.PackageName)
```

<a id="sym-1242769"></a>

## FCoreRedirectObjectName::GetParent

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1183 · function

```
FCoreRedirectObjectName FCoreRedirectObjectName::GetParent(const FCoreRedirectObjectName & Child)
```

AST · строки 1183–1273

```
1185 Объявляет — using namespace UE::CoreRedirects;
1187 Если (Child.ObjectName.IsNone())
1189   Если (Child.OuterName.IsNone())
1193     Возвращает FCoreRedirectObjectName()
1195   Иначе
1197     Если (Child.PackageName.IsNone())
1201       Объявляет — TStringBuilder<NAME_SIZE> OuterNameBuffer;
1202       Объявляет — FStringView PackageName;
1203       Объявляет — FStringView OuterName;
1204       Вызывает SplitFirstComponent(Child.OuterName, OuterNameBuffer, PackageName, OuterName)
1205       Если (PackageName.Len() == 0)
1208         Возвращает GetParent(FCoreRedirectObjectName(NAME_None, NAME_None, NAME_None))
1210       Иначе
1212         Объявляет — FName NewOuter = OuterName.Len() > 0 ? FName(OuterName) : NAME_None;
1213         Возвращает GetParent(FCoreRedirectObjectName(NAME_None, NewOuter, FName(PackageName)))
1216     Иначе
1220       Объявляет — TStringBuilder<NAME_SIZE> OuterNameBuffer;
1221       Объявляет — FStringView NewOuterNameStr;
1222       Объявляет — FStringView NewObjectName;
1223       Вызывает SplitLastComponent(Child.OuterName, OuterNameBuffer, NewOuterNameStr, NewObjectName)
1224       Если (NewObjectName.Len() == 0)
1227         Возвращает GetParent(FCoreRedirectObjectName(NAME_None, NAME_None, Child.PackageName))
1229       Иначе
1231         Объявляет — FName NewOuterName = NewOuterNameStr.Len() > 0 ? FName(NewOuterNameStr) : NAME_None;
1232         Возвращает GetParent(FCoreRedirectObjectName(FName(NewObjectName), NewOuterName, Child.PackageName))
1237 Иначе
1239   Если (Child.OuterName.IsNone())
1241     Если (Child.PackageName.IsNone())
1245       Возвращает GetParent(FCoreRedirectObjectName(NAME_None, NAME_None, Child.ObjectName))
1247     Иначе
1250       Возвращает FCoreRedirectObjectName(NAME_None, NAME_None, Child.PackageName)
1253   Иначе
1257     Объявляет — TStringBuilder<NAME_SIZE> OuterNameBuffer;
1258     Объявляет — FStringView NewOuterNameStr;
1259     Объявляет — FStringView NewObjectName;
1260     Вызывает SplitLastComponent(Child.OuterName, OuterNameBuffer, NewOuterNameStr, NewObjectName)
1261     Если (NewObjectName.Len() == 0)
1264       Возвращает GetParent(FCoreRedirectObjectName(Child.ObjectName, NAME_None, Child.PackageName))
1266     Иначе
1268       Объявляет — FName NewOuterName = NewOuterNameStr.Len() > 0 ? FName(NewOuterNameStr) : NAME_None;
1269       Возвращает FCoreRedirectObjectName(FName(NewObjectName), NewOuterName, Child.PackageName)
```

<a id="sym-1242770"></a>

## FCoreRedirect::NormalizeNewName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1275 · function

```
void FCoreRedirect::NormalizeNewName()
```

AST · строки 1275–1290

```
1278 Если (NewName.ObjectName == NAME_None)
1280   Записывает в NewName.ObjectName значение OldName.ObjectName
1282 Если (NewName.OuterName == NAME_None)
1284   Записывает в NewName.OuterName значение OldName.OuterName
1286 Если (NewName.PackageName == NAME_None)
1288   Записывает в NewName.PackageName значение OldName.PackageName
```

<a id="sym-1242771"></a>

## FCoreRedirect::ParseValueChanges

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1292 · function

```
const TCHAR * FCoreRedirect::ParseValueChanges(const TCHAR * Buffer)
```

AST · строки 1292–1357

```
1296 Если (*Buffer++ != TCHAR('('))
1298   Возвращает nullptr
1301 Вызывает SkipWhitespace(Buffer)
1302 Если (*Buffer == TCHAR(')'))
1304   Возвращает Buffer + 1
1307 Цикл — for (;;)
1309   Вызывает SkipWhitespace(Buffer)
1310   Если (*Buffer++ != TCHAR('('))
1312     Возвращает nullptr
1316   Объявляет — FString KeyString, ValueString;
1317   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, KeyString, true)
1318   Если (!Buffer)
1320     Возвращает nullptr
1323   Вызывает SkipWhitespace(Buffer)
1324   Если (*Buffer++ != TCHAR(','))
1326     Возвращает nullptr
1330   Вызывает SkipWhitespace(Buffer)
1331   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, ValueString, true)
1332   Если (!Buffer)
1334     Возвращает nullptr
1337   Вызывает SkipWhitespace(Buffer)
1338   Если (*Buffer++ != TCHAR(')'))
1340     Возвращает nullptr
1343   Вызывает ValueChanges.Add(KeyString, ValueString)
1345   Выбор ветви — switch (*Buffer++)
1347     Ветка TCHAR(')')
1348       Возвращает Buffer
1350     Ветка TCHAR(',')
1351       Выходит из ближайшего цикла или switch — break;
1353     Ветка default
1354       Возвращает nullptr
```

<a id="sym-1242772"></a>

## CheckRedirectFlagsMatch

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1359 · function

```
bool CheckRedirectFlagsMatch(ECoreRedirectFlags FlagsA,ECoreRedirectFlags FlagsB)
```

AST · строки 1359–1369

```
1362 Объявляет — const bool bTypesOverlap = !!((FlagsA & FlagsB) & ECoreRedirectFlags::Type_AllMask);
1365 Объявляет — const bool bCategoriesMatch = (FlagsA & ECoreRedirectFlags::Category_AllMask) == (FlagsB & ECoreRedirectFlags::Category_AllMask);
1368 Возвращает bTypesOverlap && bCategoriesMatch
```

<a id="sym-1242773"></a>

## FCoreRedirect::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1371 · function

```
bool FCoreRedirect::Matches(ECoreRedirectFlags InFlags,const FCoreRedirectObjectName & InName,ECoreRedirectMatchFlags MatchFlags) const
```

AST · строки 1371–1387

```
1375 Если (!CheckRedirectFlagsMatch(InFlags, RedirectFlags))
1377   Возвращает false
1380 Если (EnumHasAnyFlags(InFlags, ECoreRedirectFlags::Type_Asset))
1383   Обновляет MatchFlags операцией |= с ECoreRedirectMatchFlags::DisallowPartialLHSMatch
1386 Возвращает Matches(InName, MatchFlags)
```

<a id="sym-1242774"></a>

## FCoreRedirect::Matches

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1389 · function

```
bool FCoreRedirect::Matches(const FCoreRedirectObjectName & InName,ECoreRedirectMatchFlags MatchFlags) const
```

AST · строки 1389–1416

```
1391 Объявляет — FCoreRedirectObjectName::EMatchFlags NameMatchFlags = FCoreRedirectObjectName::EMatchFlags::None;
1393 Если (EnumHasAllFlags(MatchFlags, ECoreRedirectMatchFlags::AllowPartialMatch))
1395   Обновляет NameMatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::AllowPartialRHSMatch
1398 Если (EnumHasAllFlags(MatchFlags, ECoreRedirectMatchFlags::DisallowPartialLHSMatch))
1400   Обновляет NameMatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::DisallowPartialLHSMatch
1402 Если (IsSubstringMatch())
1404   Обновляет NameMatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::CheckSubString
1406 Иначе
1406   Если (IsPrefixMatch())
1408     Обновляет NameMatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::CheckPrefix
1410   Иначе
1410     Если (IsSuffixMatch())
1412       Обновляет NameMatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::CheckSuffix
1415 Возвращает OldName.Matches(InName, NameMatchFlags)
```

<a id="sym-1242775"></a>

## FCoreRedirect::HasValueChanges

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1418 · function

```
bool FCoreRedirect::HasValueChanges() const
```

AST · строки 1418–1421

```
1420 Возвращает ValueChanges.Num() > 0
```

<a id="sym-1242776"></a>

## FCoreRedirect::IsSubstringMatch

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1423 · function

```
bool FCoreRedirect::IsSubstringMatch() const
```

Возвращает результат EnumHasAllFlags с аргументами RedirectFlags, ECoreRedirectFlags::Option_MatchSubstring. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1423–1426

```
1425 Возвращает EnumHasAllFlags(RedirectFlags, ECoreRedirectFlags::Option_MatchSubstring)
```

<a id="sym-1242777"></a>

## FCoreRedirect::RedirectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1428 · function

```
FCoreRedirectObjectName FCoreRedirect::RedirectName(const FCoreRedirectObjectName & OldObjectName,bool bIsKnownToMatch) const
```

AST · строки 1428–1524

```
1430 Объявляет — using namespace UE::CoreRedirects::Private;
1432 Объявляет — const bool bIsSubstringMatch = IsSubstringMatch();
1433 Объявляет — const bool bIsPrefixMatch = IsPrefixMatch();
1434 Объявляет — const bool bIsSuffixMatch = IsSuffixMatch();
1436 Объявляет — auto ConvertNames = [bIsSubstringMatch, bIsPrefixMatch, bIsSuffixMatch, bIsKnownToMatch](FName CurrentName, FName RedirectOldName, FName RedirectNewName) { if ((RedirectOldName != RedirectNewName) && !CurrentName.IsNone()) { if (RedirectOldName.IsNone()) { return RedirectNewName; } if (bIsSubstringMatch) { FNameUtf8String OutName(CurrentName); FNameUtf8String Substring(RedirectOldName); FNameUtf8String ReplacementName(RedirectNewName); int ReplacePos = UE::String::FindFirst(OutName, Substring, ESearchCase::IgnoreCase); if (!bIsKnownToMatch && ReplacePos == INDEX_NONE) { return CurrentName; } check(ReplacePos != INDEX_NONE); OutName.ReplaceAt(ReplacePos, Substring.Len(), ReplacementName); return FName(OutName); } else if (bIsPrefixMatch) { FNameUtf8String OutName(CurrentName); FNameUtf8String Prefix(RedirectOldName); FNameUtf8String ReplacementName(RedirectNewName); if (!bIsKnownToMatch && !OutName.StartsWith(Prefix, ESearchCase::IgnoreCase)) { return CurrentName; } // bKnownToMatch implies FPrefixMatcher::Matches(CurrentName, RedirectOldName), // so OutName.StartsWith(Prefix) is true, so we skip the stringcompare check(OutName.Len() >= Prefix.Len()); OutName.ReplaceAt(0, Prefix.Len(), ReplacementName); return FName(OutName); } else if (bIsSuffixMatch) { FNameUtf8String OutName(CurrentName); FNameUtf8String Suffix(RedirectOldName); FNameUtf8String ReplacementName(RedirectNewName); if (!bIsKnownToMatch && !OutName.EndsWith(Suffix, ESearchCase::IgnoreCase)) { return CurrentName; } // bKnownToMatch implies FSuffixMatcher::Matches(CurrentName, RedirectOldName), // so OutName.EndsWith(Suffix) is true, so we skip the stringcompare check(OutName.Len() >= Suffix.Len()); OutName.ReplaceAt(OutName.Len() - Suffix.Len(), Suffix.Len(), ReplacementName); return FName(OutName); } else { return RedirectNewName; } } return CurrentName; };
1505 Объявляет — FCoreRedirectObjectName ModifyName(OldObjectName);
1506 Записывает в ModifyName.ObjectName значение ConvertNames(OldObjectName.ObjectName, OldName.ObjectName, NewName.ObjectName)
1508 Если (OldName.OuterName == NewName.OuterName)
1511   Если (OldName.OuterName.IsNone() && !NewName.PackageName.IsNone() && !NewName.ObjectName.IsNone() && !ModifyName.OuterName.IsNone())
1513     Записывает в ModifyName.OuterName значение NewName.OuterName
1516 Иначе
1518   Записывает в ModifyName.OuterName значение ConvertNames(OldObjectName.OuterName, OldName.OuterName, NewName.OuterName)
1521 Записывает в ModifyName.PackageName значение ConvertNames(OldObjectName.PackageName, OldName.PackageName, NewName.PackageName)
1523 Возвращает ModifyName
```

<a id="sym-1242778"></a>

## FCoreRedirect::RedirectName::__anonb5efe2800402

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1438 · function

```
FCoreRedirect::RedirectName::__anonb5efe2800402(FName CurrentName, FName RedirectOldName, FName RedirectNewName)
```

Лямбда AST · строки 1438–1502

```
1436 Захват лямбды — [bIsSubstringMatch, bIsPrefixMatch, bIsSuffixMatch, bIsKnownToMatch]
1439 Если ((RedirectOldName != RedirectNewName) && !CurrentName.IsNone())
1441   Если (RedirectOldName.IsNone())
1443     Возвращает RedirectNewName
1446   Если (bIsSubstringMatch)
1448     Объявляет — FNameUtf8String OutName(CurrentName);
1449     Объявляет — FNameUtf8String Substring(RedirectOldName);
1450     Объявляет — FNameUtf8String ReplacementName(RedirectNewName);
1451     Объявляет — int ReplacePos = UE::String::FindFirst(OutName, Substring, ESearchCase::IgnoreCase);
1453     Если (!bIsKnownToMatch && ReplacePos == INDEX_NONE)
1455       Возвращает CurrentName
1457     Вызывает check(ReplacePos != INDEX_NONE)
1459     Вызывает OutName.ReplaceAt(ReplacePos, Substring.Len(), ReplacementName)
1460     Возвращает FName(OutName)
1462   Иначе
1462     Если (bIsPrefixMatch)
1464       Объявляет — FNameUtf8String OutName(CurrentName);
1465       Объявляет — FNameUtf8String Prefix(RedirectOldName);
1466       Объявляет — FNameUtf8String ReplacementName(RedirectNewName);
1468       Если (!bIsKnownToMatch && !OutName.StartsWith(Prefix, ESearchCase::IgnoreCase))
1470         Возвращает CurrentName
1474       Вызывает check(OutName.Len() >= Prefix.Len())
1476       Вызывает OutName.ReplaceAt(0, Prefix.Len(), ReplacementName)
1477       Возвращает FName(OutName)
1479     Иначе
1479       Если (bIsSuffixMatch)
1481         Объявляет — FNameUtf8String OutName(CurrentName);
1482         Объявляет — FNameUtf8String Suffix(RedirectOldName);
1483         Объявляет — FNameUtf8String ReplacementName(RedirectNewName);
1485         Если (!bIsKnownToMatch && !OutName.EndsWith(Suffix, ESearchCase::IgnoreCase))
1487           Возвращает CurrentName
1491         Вызывает check(OutName.Len() >= Suffix.Len())
1493         Вызывает OutName.ReplaceAt(OutName.Len() - Suffix.Len(), Suffix.Len(), ReplacementName)
1494         Возвращает FName(OutName)
1496       Иначе
1498         Возвращает RedirectNewName
1501 Возвращает CurrentName
```

<a id="sym-1242779"></a>

## FCoreRedirect::RedirectName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1526 · function

```
FCoreRedirectObjectName FCoreRedirect::RedirectName(const FCoreRedirectObjectName & OldObjectName) const
```

Возвращает результат RedirectName с аргументами OldObjectName, false /* bIsKnownToMatch */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1526–1529

```
1528 Возвращает RedirectName(OldObjectName, false /* bIsKnownToMatch */)
```

<a id="sym-1242780"></a>

## FCoreRedirect::IdenticalMatchRules

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1531 · function

```
bool FCoreRedirect::IdenticalMatchRules(const FCoreRedirect & Other) const
```

AST · строки 1531–1535

```
1534 Возвращает RedirectFlags == Other.RedirectFlags && OldName == Other.OldName
```

<a id="sym-1242781"></a>

## FCoreRedirect::AppendHash

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1537 · function

```
void FCoreRedirect::AppendHash(FBlake3 & Hasher) const
```

AST · строки 1537–1550

```
1539 Вызывает Hasher.Update(&RedirectFlags, sizeof(RedirectFlags))
1540 Вызывает OldName.AppendHash(Hasher)
1541 Вызывает NewName.AppendHash(Hasher)
1542 Вызывает OverrideClassName.AppendHash(Hasher)
1543 Объявляет — TArray<TPair<FString, FString>> ValueArray = ValueChanges.Array();
1544 Вызывает Algo::Sort(ValueArray)
1545 Перебор — for (const TPair<FString, FString>& Pair : ValueArray)
1547   Вызывает Hasher.Update(*Pair.Key, Pair.Key.Len() * sizeof((*Pair.Key)[0]))
1548   Вызывает Hasher.Update(*Pair.Value, Pair.Value.Len() * sizeof((*Pair.Value)[0]))
```

<a id="sym-1242782"></a>

## FCoreRedirect::Compare

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1552 · function

```
int FCoreRedirect::Compare(const FCoreRedirect & Other) const
```

AST · строки 1552–1580

```
1554 Если (RedirectFlags != Other.RedirectFlags)
1556   Возвращает RedirectFlags < Other.RedirectFlags ? -1 : 1
1558 Объявляет — int Compare = OldName.Compare(Other.OldName);
1559 Если (Compare != 0)
1561   Возвращает Compare
1563 Записывает в Compare значение NewName.Compare(Other.NewName)
1564 Если (Compare != 0)
1566   Возвращает Compare
1568 Записывает в Compare значение OverrideClassName.Compare(Other.OverrideClassName)
1569 Если (Compare != 0)
1571   Возвращает Compare
1573 Записывает в Compare значение Algo::CompareMap(ValueChanges, Other.ValueChanges)
1574 Если (Compare != 0)
1576   Возвращает Compare
1579 Возвращает 0
```

<a id="sym-1242783"></a>

## FCoreRedirect::GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1582 · function

```
int32 FCoreRedirect::GetTypeHash() const
```

AST · строки 1582–1608

```
1584 Объявляет — uint32 Hashes[] = { GetTypeHashHelper(RedirectFlags), GetTypeHashHelper(OldName), GetTypeHashHelper(NewName), GetTypeHashHelper(OverrideClassName), };
1591 Объявляет — uint32 SmooshedHash = 0;
1593 Перебор — for (const uint32 Hash : Hashes)
1595   Записывает в SmooshedHash значение HashCombineFast(SmooshedHash, Hash)
1598 Объявляет — TArray<TPair<FString, FString>> ValueArray = ValueChanges.Array();
1599 Вызывает Algo::Sort(ValueArray)
1601 Перебор — for (const TPair<FString, FString>& Pair : ValueArray)
1603   Записывает в SmooshedHash значение HashCombineFast(SmooshedHash, GetTypeHashHelper(Pair.Key))
1604   Записывает в SmooshedHash значение HashCombineFast(SmooshedHash, GetTypeHashHelper(Pair.Value))
1607 Возвращает SmooshedHash
```

<a id="sym-1242784"></a>

## FCoreRedirectObjectName::AppendHash

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1610 · function

```
void FCoreRedirectObjectName::AppendHash(FBlake3 & Hasher) const
```

AST · строки 1610–1634

```
1612 Объявляет — FNameBuilder NameStr;
1613 Объявляет — int32 Marker = 0xabacadab;
1614 Если (!PackageName.IsNone())
1616   Операция — NameStr << PackageName
1617   Вызывает Hasher.Update(NameStr.GetData(), NameStr.Len() * sizeof(NameStr.GetData()[0]))
1619 Вызывает Hasher.Update(&Marker, sizeof(Marker))
1620 Если (!OuterName.IsNone())
1622   Вызывает NameStr.Reset()
1623   Операция — NameStr << OuterName
1624   Вызывает Hasher.Update(NameStr.GetData(), NameStr.Len() * sizeof(NameStr.GetData()[0]))
1626 Вызывает Hasher.Update(&Marker, sizeof(Marker))
1627 Если (!ObjectName.IsNone())
1629   Вызывает NameStr.Reset()
1630   Операция — NameStr << ObjectName
1631   Вызывает Hasher.Update(NameStr.GetData(), NameStr.Len() * sizeof(NameStr.GetData()[0]))
1633 Вызывает Hasher.Update(&Marker, sizeof(Marker))
```

<a id="sym-1242785"></a>

## FCoreRedirectObjectName::Compare

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1636 · function

```
int FCoreRedirectObjectName::Compare(const FCoreRedirectObjectName & Other) const
```

AST · строки 1636–1651

```
1638 Если (PackageName != Other.PackageName)
1640   Возвращает PackageName.Compare(Other.PackageName)
1642 Если (OuterName != Other.OuterName)
1644   Возвращает OuterName.Compare(Other.OuterName)
1646 Если (ObjectName != Other.ObjectName)
1648   Возвращает ObjectName.Compare(Other.ObjectName)
1650 Возвращает 0
```

<a id="sym-1242786"></a>

## FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1653 · function

```
FCoreRedirects::FRedirectTypeMap::FRedirectTypeMap(const FRedirectTypeMap & Other)
```

Границы Ctags · строки 1653–1670

```
1655 Вызывает FastIterable.Append(Other.FastIterable)
1657 Вызывает Map.Reserve(FastIterable.Num())
1658 Перебор — for (TPair<ECoreRedirectFlags, FRedirectNameMap>& Pair : FastIterable)
1660   Объявляет — FRedirectNameMap& RedirectNameMap = Pair.Value;
1661   Вызывает Map.Add(Pair.Key, &RedirectNameMap)
1663   Если (RedirectNameMap.Wildcards)
1665     Объявляет — FWildcardData* WildCardCopy = new FWildcardData();
1666     Записывает в *WildCardCopy значение *RedirectNameMap.Wildcards
1667     Записывает в RedirectNameMap.Wildcards значение MakeShareable(WildCardCopy)
```

<a id="sym-1242787"></a>

## FCoreRedirects::FRedirectTypeMap::operator =

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1672 · function

```
FCoreRedirects::FRedirectTypeMap & FCoreRedirects::FRedirectTypeMap::operator =(const FCoreRedirects::FRedirectTypeMap & Other)
```

Границы Ctags · строки 1672–1691

```
1674 Вызывает FastIterable.Empty(Other.FastIterable.Num())
1675 Вызывает FastIterable.Append(Other.FastIterable)
1677 Вызывает Map.Empty(FastIterable.Num())
1678 Перебор — for (TPair<ECoreRedirectFlags, FRedirectNameMap>& Pair : FastIterable)
1680   Объявляет — FRedirectNameMap& RedirectNameMap = Pair.Value;
1681   Вызывает Map.Add(Pair.Key, &RedirectNameMap)
1683   Если (RedirectNameMap.Wildcards)
1685     Объявляет — FWildcardData* WildCardCopy = new FWildcardData();
1686     Записывает в *WildCardCopy значение *RedirectNameMap.Wildcards
1687     Записывает в RedirectNameMap.Wildcards значение MakeShareable(WildCardCopy)
1690 Возвращает *this
```

<a id="sym-1242788"></a>

## FCoreRedirects::FRedirectTypeMap::FindOrAdd

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1693 · function

```
FCoreRedirects::FRedirectNameMap & FCoreRedirects::FRedirectTypeMap::FindOrAdd(ECoreRedirectFlags Key)
```

Границы Ctags · строки 1693–1724

```
1695 Объявляет — FRedirectNameMap*& NameMap = Map.FindOrAdd(Key);
1696 Если (NameMap)
1698   Возвращает *NameMap
1701 Объявляет — TPair<ECoreRedirectFlags, FRedirectNameMap>* OldData = FastIterable.GetData();
1702 Объявляет — TPair<ECoreRedirectFlags, FRedirectNameMap>& NewPair = FastIterable.Emplace_GetRef(Key, FRedirectNameMap());
1705 Если (FastIterable.GetData() == OldData)
1707   Записывает в NameMap значение &NewPair.Value
1709 Иначе
1711   Вызывает Map.Reset()
1712   Перебор — for (TPair<ECoreRedirectFlags, FRedirectNameMap>& Pair : FastIterable)
1714     Вызывает Map.Add(Pair.Key, &Pair.Value)
1718 Если (EnumHasAnyFlags(Key, ECoreRedirectFlags::Option_MatchWildcardMask))
1720   Записывает в NewPair.Value.Wildcards значение MakeShareable<FWildcardData>(new FWildcardData())
1723 Возвращает NewPair.Value
```

<a id="sym-1242789"></a>

## FCoreRedirects::FRedirectTypeMap::Find

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1726 · function

```
FCoreRedirects::FRedirectNameMap * FCoreRedirects::FRedirectTypeMap::Find(ECoreRedirectFlags Key)
```

Возвращает результат Map.FindRef с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1726–1729

```
1728 Возвращает Map.FindRef(Key)
```

<a id="sym-1242790"></a>

## FCoreRedirects::FRedirectTypeMap::Empty

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1731 · function

```
void FCoreRedirects::FRedirectTypeMap::Empty()
```

Границы Ctags · строки 1731–1735

```
1733 Вызывает Map.Empty()
1734 Вызывает FastIterable.Empty()
```

<a id="sym-1242791"></a>

## FCoreRedirects::Initialize

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1737 · function

```
void FCoreRedirects::Initialize()
```

AST · строки 1737–1751

```
1739 Вызывает ensureMsgf(IsInGameThread(), TEXT("FCoreRedirects can only be initialized on the game thread."))
1741 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetGlobalContext();
1742 Вызывает Context.InitializeContext()
1745 Ветка препроцессора — #if 0
1747   Объявляет — FScopeCoreRedirectsContext ScopeContext;
1748   Вызывает ensure(RunTests())
```

<a id="sym-1242792"></a>

## FCoreRedirects::RedirectNameAndValues

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1753 · function

```
bool FCoreRedirects::RedirectNameAndValues(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,FCoreRedirectObjectName & NewObjectName,const FCoreRedirect ** FoundValueRedirect,ECoreRedirectMatchFlags MatchFlags)
```

AST · строки 1753–1758

```
1756 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
1757 Возвращает RedirectNameAndValuesUnderReadLock(Type, OldObjectName, NewObjectName, FoundValueRedirect, MatchFlags, LockedContext)
```

<a id="sym-1242793"></a>

## FCoreRedirects::RedirectNameAndValuesUnderReadLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1760 · function

```
bool FCoreRedirects::RedirectNameAndValuesUnderReadLock(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,FCoreRedirectObjectName & NewObjectName,const FCoreRedirect ** FoundValueRedirect,ECoreRedirectMatchFlags MatchFlags,FScopeCoreRedirectsReadLockedContext & LockedContext)
```

AST · строки 1760–1850

```
1765 Объявляет — FCoreRedirectObjectName ObjectName = OldObjectName;
1766 Цикл — for (int NumIterations = 0;;++NumIterations)
1768   Объявляет — bool bShouldIterate = false;
1769   Объявляет — auto ProcessRedirect = [&FoundValueRedirect, OldObjectName, &bShouldIterate](const FCoreRedirect* Redirect, const FCoreRedirectObjectName& NewObjectName) { if (FoundValueRedirect && (Redirect->HasValueChanges() || Redirect->OverrideClassName.IsValid())) { if (*FoundValueRedirect) { if ((*FoundValueRedirect)->ValueChanges.OrderIndependentCompareEqual(Redirect->ValueChanges) == false) { UE_LOGF(LogCoreRedirects, Error, "RedirectNameAndValues(%ls) found multiple conflicting value redirects, %ls and %ls!", *OldObjectName.ToString(), *(*FoundValueRedirect)->OldName.ToString(), *Redirect->OldName.ToString()); } } else { // Set value redirects for processing outside *FoundValueRedirect = Redirect; } } if (!!(Redirect->RedirectFlags & ECoreRedirectFlags::Option_Iterate)) { bShouldIterate = true; } return Redirect->RedirectName(NewObjectName, true /* bIsKnownToMatch */); };
1796   Записывает в NewObjectName значение ObjectName
1797   Объявляет — TArray<const FCoreRedirect*> FoundRedirects;
1798   Если (GetMatchingRedirectsUnderReadLock(Type, ObjectName, FoundRedirects, MatchFlags, LockedContext))
1800     Если (FoundRedirects.Num() > 1)
1803       Вызывает FoundRedirects.Sort([&ObjectName, MatchFlags](const FCoreRedirect& A, const FCoreRedirect& B) { return A.OldName.MatchScore(ObjectName, A.RedirectFlags, MatchFlags) > B.OldName.MatchScore(ObjectName, B.RedirectFlags, MatchFlags); })
1805       Записывает в NewObjectName значение ProcessRedirect(FoundRedirects[0], NewObjectName)
1808       Цикл — for (int32 i = 1; i < FoundRedirects.Num(); i++)
1810         Объявляет — const FCoreRedirect* Redirect = FoundRedirects[i];
1814         Если (Redirect->Matches(NewObjectName, MatchFlags))
1816           Записывает в NewObjectName значение ProcessRedirect(Redirect, NewObjectName)
1820     Иначе
1822       Объявляет — const FCoreRedirect* Redirect = FoundRedirects[0];
1823       Записывает в NewObjectName значение ProcessRedirect(Redirect, NewObjectName)
1827   Если (NewObjectName != ObjectName)
1829     Вызывает UE_CLOGF(LockedContext.Get().IsInDebugMode(), LogCoreRedirects, Verbose, "RedirectNameAndValues(%ls) replaced by %ls", *ObjectName.ToString(), *NewObjectName.ToString())
1831     Записывает в ObjectName значение NewObjectName
1833   Иначе
1835     Записывает в bShouldIterate значение false
1839   Объявляет — constexpr int MaxIterations = 10;
1840   Если (!ensureMsgf(NumIterations < MaxIterations, TEXT("RedirectNameAndValues stopping after maximum number of iterations: %s -> %s"), *OldObjectName.ToString(), *NewObjectName.ToString()))
1842     Записывает в bShouldIterate значение false
1845   Если (!bShouldIterate)
1847     Возвращает NewObjectName != OldObjectName
1849 Операция — ;
```

<a id="sym-1242794"></a>

## FCoreRedirects::RedirectNameAndValuesUnderReadLock::__anonb5efe2800502

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1770 · function

```
FCoreRedirects::RedirectNameAndValuesUnderReadLock::__anonb5efe2800502(const FCoreRedirect* Redirect, const FCoreRedirectObjectName& NewObjectName)
```

Лямбда AST · строки 1770–1794

```
1769 Захват лямбды — [&FoundValueRedirect, OldObjectName, &bShouldIterate]
1771 Если (FoundValueRedirect && (Redirect->HasValueChanges() || Redirect->OverrideClassName.IsValid()))
1773   Если (*FoundValueRedirect)
1775     Если ((*FoundValueRedirect)->ValueChanges.OrderIndependentCompareEqual(Redirect->ValueChanges) == false)
1777       Вызывает UE_LOGF(LogCoreRedirects, Error, "RedirectNameAndValues(%ls) found multiple conflicting value redirects, %ls and %ls!", *OldObjectName.ToString(), *(*FoundValueRedirect)->OldName.ToString(), *Redirect->OldName.ToString())
1781   Иначе
1784     Записывает в *FoundValueRedirect значение Redirect
1788 Если (!!(Redirect->RedirectFlags & ECoreRedirectFlags::Option_Iterate))
1790   Записывает в bShouldIterate значение true
1793 Возвращает Redirect->RedirectName(NewObjectName, true /* bIsKnownToMatch */)
```

<a id="sym-1242795"></a>

## FCoreRedirects::RedirectNameAndValuesUnderReadLock::__anonb5efe2800602

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1804 · function

```
FCoreRedirects::RedirectNameAndValuesUnderReadLock::__anonb5efe2800602(const FCoreRedirect& A, const FCoreRedirect& B)
```

Лямбда AST · строки 1804–1804

```
1803 Захват лямбды — [&ObjectName, MatchFlags]
1804 Возвращает A.OldName.MatchScore(ObjectName, A.RedirectFlags, MatchFlags) > B.OldName.MatchScore(ObjectName, B.RedirectFlags, MatchFlags)
```

<a id="sym-1242796"></a>

## FCoreRedirects::ValidateAssetRedirectsUnderReadLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1852 · function

```
bool FCoreRedirects::ValidateAssetRedirectsUnderReadLock(FScopeCoreRedirectsReadLockedContext & LockedContext)
```

AST · строки 1852–1881

```
1854 Объявляет — bool bValidationSucceeded = true;
1855 Объявляет — FRedirectNameMap* RedirectNameMap = LockedContext.Get().GetRedirectTypeMap().Find(ECoreRedirectFlags::Type_Asset);
1856 Если (RedirectNameMap != nullptr)
1858   Перебор — for (const TPair<FName, TArray<FCoreRedirect>>& Pair : RedirectNameMap->RedirectMap)
1861     Перебор — for (const FCoreRedirect& Redirect : Pair.Value)
1863       Объявляет — const FCoreRedirectObjectName& SearchName = Redirect.NewName;
1865       Если (!(Redirect.RedirectFlags & ECoreRedirectFlags::Option_Iterate))
1867         Объявляет — TArray<const FCoreRedirect*> MatchingRedirects;
1868         Вызывает GetMatchingRedirects(ECoreRedirectFlags::Type_Asset, SearchName, MatchingRedirects)
1869         Перебор — for (const FCoreRedirect* MatchingRedirect : MatchingRedirects)
1871           Вызывает UE_LOGF(LogCoreRedirects, Warning, "Found redirect from existing redirect. Chained redirects will not be followed. %ls --> %ls --> %ls", *Redirect.OldName.ToString(), *SearchName.ToString(), *MatchingRedirect->NewName.ToString())
1873           Записывает в bValidationSucceeded значение false
1880 Возвращает bValidationSucceeded
```

<a id="sym-1242797"></a>

## FCoreRedirects::GetRedirectedName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1883 · function

```
FCoreRedirectObjectName FCoreRedirects::GetRedirectedName(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,ECoreRedirectMatchFlags MatchFlags)
```

AST · строки 1883–1892

```
1886 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
1887 Объявляет — FCoreRedirectObjectName NewObjectName;
1889 Вызывает RedirectNameAndValuesUnderReadLock(Type, OldObjectName, NewObjectName, nullptr, MatchFlags, LockedContext)
1891 Возвращает NewObjectName
```

<a id="sym-1242798"></a>

## FCoreRedirects::GetValueRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1894 · function

```
const TMap<FString,FString> * FCoreRedirects::GetValueRedirects(ECoreRedirectFlags Type,const FCoreRedirectObjectName & OldObjectName,ECoreRedirectMatchFlags MatchFlags)
```

AST · строки 1894–1912

```
1897 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
1898 Объявляет — FCoreRedirectObjectName NewObjectName;
1899 Объявляет — const FCoreRedirect* FoundRedirect = nullptr;
1901 Вызывает RedirectNameAndValuesUnderReadLock(Type, OldObjectName, NewObjectName, &FoundRedirect, MatchFlags, LockedContext)
1903 Если (FoundRedirect && FoundRedirect->ValueChanges.Num() > 0)
1905   Вызывает UE_CLOGF(LockedContext.Get().IsInDebugMode(), LogCoreRedirects, VeryVerbose, "GetValueRedirects found %d matches for %ls", FoundRedirect->ValueChanges.Num(), *OldObjectName.ToString())
1908   Возвращает &FoundRedirect->ValueChanges
1911 Возвращает nullptr
```

<a id="sym-1242799"></a>

## FCoreRedirects::GetMatchingRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1914 · function

```
bool FCoreRedirects::GetMatchingRedirects(ECoreRedirectFlags SearchFlags,const FCoreRedirectObjectName & OldObjectName,TArray<const FCoreRedirect * > & FoundRedirects,ECoreRedirectMatchFlags MatchFlags)
```

AST · строки 1914–1919

```
1917 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
1918 Возвращает GetMatchingRedirectsUnderReadLock(SearchFlags, OldObjectName, FoundRedirects, MatchFlags, LockedContext)
```

<a id="sym-1242800"></a>

## FCoreRedirects::GetMatchingRedirectsUnderReadLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1921 · function

```
bool FCoreRedirects::GetMatchingRedirectsUnderReadLock(ECoreRedirectFlags SearchFlags,const FCoreRedirectObjectName & OldObjectName,TArray<const FCoreRedirect * > & FoundRedirects,ECoreRedirectMatchFlags MatchFlags,FScopeCoreRedirectsReadLockedContext & LockedContext)
```

AST · строки 1921–1971

```
1925 Объявляет — bool bFound = false;
1929 Обновляет SearchFlags операцией |= с ECoreRedirectFlags::Type_Asset
1933 Объявляет — const bool bSearchPackageRedirects = !(SearchFlags & ECoreRedirectFlags::Type_Package) && !(SearchFlags & ECoreRedirectFlags::Category_Removed) && (!(MatchFlags & ECoreRedirectMatchFlags::AllowPartialMatch) || !OldObjectName.PackageName.IsNone());
1938 Перебор — for (const TPair<ECoreRedirectFlags, FRedirectNameMap>& Pair : LockedContext.Get().GetRedirectTypeMap())
1940   Объявляет — ECoreRedirectFlags PairFlags = Pair.Key;
1943   Если (CheckRedirectFlagsMatch(PairFlags, SearchFlags) || (bSearchPackageRedirects && CheckRedirectFlagsMatch(PairFlags, ECoreRedirectFlags::Type_Package)))
1946     Если (EnumHasAnyFlags(PairFlags, ECoreRedirectFlags::Option_MatchWildcardMask))
1948       Объявляет — const FWildcardData* Wildcards = Pair.Value.Wildcards.Get();
1949       Вызывает check(Wildcards)
1950       Обновляет bFound операцией |= с Wildcards->Matches(PairFlags, OldObjectName, MatchFlags, FoundRedirects)
1952     Иначе
1954       Объявляет — const TArray<FCoreRedirect>* RedirectsForName = Pair.Value.RedirectMap.Find(OldObjectName.GetSearchKey(PairFlags));
1955       Если (RedirectsForName)
1957         Перебор — for (const FCoreRedirect& CheckRedirect : *RedirectsForName)
1959           Если (CheckRedirect.Matches(PairFlags, OldObjectName, MatchFlags))
1961             Записывает в bFound значение true
1962             Вызывает FoundRedirects.Add(&CheckRedirect)
1970 Возвращает bFound
```

<a id="sym-1242801"></a>

## FCoreRedirects::FindPreviousNames

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1973 · function

```
bool FCoreRedirects::FindPreviousNames(ECoreRedirectFlags SearchFlags,const FCoreRedirectObjectName & NewObjectName,TArray<FCoreRedirectObjectName> & PreviousNames)
```

AST · строки 1973–2066

```
1975 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
1978 Объявляет — bool bFound = false;
1981 Объявляет — const bool bSearchPackageRedirects = !(SearchFlags & ECoreRedirectFlags::Type_Package) && !(SearchFlags & ECoreRedirectFlags::Category_Removed);
1985 Обновляет SearchFlags операцией |= с ECoreRedirectFlags::Type_Asset
1987 Объявляет — auto TryReverseRedirect = [](const FCoreRedirect& Redirect, const FCoreRedirectObjectName& NewObjectName, TArray<FCoreRedirectObjectName>& PreviousNames) { FCoreRedirect ReverseRedirect = FCoreRedirect(Redirect); ReverseRedirect.OldName = Redirect.NewName; ReverseRedirect.NewName = Redirect.OldName; FCoreRedirectObjectName OldName = ReverseRedirect.RedirectName(NewObjectName, true /* bIsKnownToMatch */); if (OldName != NewObjectName) { PreviousNames.AddUnique(OldName); return true; } return false; };
2004 Перебор — for (const TPair<ECoreRedirectFlags, FRedirectNameMap>& Pair : LockedContext.Get().GetRedirectTypeMap())
2006   Объявляет — ECoreRedirectFlags PairFlags = Pair.Key;
2009   Если (CheckRedirectFlagsMatch(PairFlags, SearchFlags) || (bSearchPackageRedirects && CheckRedirectFlagsMatch(PairFlags, ECoreRedirectFlags::Type_Package)))
2011     Если (EnumHasAnyFlags(PairFlags, ECoreRedirectFlags::Option_MatchWildcardMask))
2013       Объявляет — const FWildcardData* Wildcards = Pair.Value.Wildcards.Get();
2014       Вызывает check(Wildcards)
2016       Объявляет — FCoreRedirectObjectName::EMatchFlags MatchFlags = FCoreRedirectObjectName::EMatchFlags::None;
2017       Объявляет — const TArray<FCoreRedirect>* WildcardRedirects = nullptr;
2019       Если (EnumHasAllFlags(PairFlags, ECoreRedirectFlags::Option_MatchSubstring))
2021         Записывает в WildcardRedirects значение &Wildcards->Substrings
2022         Обновляет MatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::CheckSubString
2024       Иначе
2024         Если (EnumHasAllFlags(PairFlags, ECoreRedirectFlags::Option_MatchPrefix))
2026           Записывает в WildcardRedirects значение &Wildcards->Prefixes
2027           Обновляет MatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::CheckPrefix
2029         Иначе
2029           Если (EnumHasAllFlags(PairFlags, ECoreRedirectFlags::Option_MatchSuffix))
2031             Записывает в WildcardRedirects значение &Wildcards->Suffixes
2032             Обновляет MatchFlags операцией |= с FCoreRedirectObjectName::EMatchFlags::CheckSuffix
2034       Вызывает check(WildcardRedirects)
2036       Перебор — for (const FCoreRedirect& Redirect : *WildcardRedirects)
2038         Если (Redirect.NewName.Matches(NewObjectName, MatchFlags))
2040           Обновляет bFound операцией |= с TryReverseRedirect(Redirect, NewObjectName, PreviousNames)
2044     Иначе
2046       Объявляет — FCoreRedirectObjectName::EMatchFlags MatchFlags = EnumHasAnyFlags(PairFlags, ECoreRedirectFlags::Type_Asset) ? FCoreRedirectObjectName::EMatchFlags::AllowPartialRHSMatch : FCoreRedirectObjectName::EMatchFlags::None;
2049       Перебор — for (const TPair<FName, TArray<FCoreRedirect>>& RedirectPair : Pair.Value.RedirectMap)
2051         Перебор — for (const FCoreRedirect& Redirect : RedirectPair.Value)
2053           Если (Redirect.NewName.Matches(NewObjectName, MatchFlags))
2055             Обновляет bFound операцией |= с TryReverseRedirect(Redirect, NewObjectName, PreviousNames)
2063 Вызывает UE_CLOGF(bFound && LockedContext.Get().IsInDebugMode(), LogCoreRedirects, VeryVerbose, "FindPreviousNames found %d previous names for %ls", PreviousNames.Num(), *NewObjectName.ToString())
2065 Возвращает bFound
```

<a id="sym-1242802"></a>

## FCoreRedirects::FindPreviousNames::__anonb5efe2800702

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 1988 · function

```
FCoreRedirects::FindPreviousNames::__anonb5efe2800702(const FCoreRedirect& Redirect, const FCoreRedirectObjectName& NewObjectName, TArray<FCoreRedirectObjectName>& PreviousNames)
```

Лямбда AST · строки 1988–2001

```
1987 Захват лямбды — []
1989 Объявляет — FCoreRedirect ReverseRedirect = FCoreRedirect(Redirect);
1990 Записывает в ReverseRedirect.OldName значение Redirect.NewName
1991 Записывает в ReverseRedirect.NewName значение Redirect.OldName
1993 Объявляет — FCoreRedirectObjectName OldName = ReverseRedirect.RedirectName(NewObjectName, true /* bIsKnownToMatch */);
1995 Если (OldName != NewObjectName)
1997   Вызывает PreviousNames.AddUnique(OldName)
1998   Возвращает true
2000 Возвращает false
```

<a id="sym-1242803"></a>

## FCoreRedirects::IsKnownMissing

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2068 · function

```
bool FCoreRedirects::IsKnownMissing(ECoreRedirectFlags Type,const FCoreRedirectObjectName & ObjectName)
```

AST · строки 2068–2073

```
2070 Объявляет — TArray<const FCoreRedirect*> FoundRedirects;
2071 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
2072 Возвращает FCoreRedirects::GetMatchingRedirectsUnderReadLock(Type | ECoreRedirectFlags::Category_Removed, ObjectName, FoundRedirects, ECoreRedirectMatchFlags::None, LockedContext)
```

<a id="sym-1242804"></a>

## FCoreRedirects::AddKnownMissing

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2075 · function

```
bool FCoreRedirects::AddKnownMissing(ECoreRedirectFlags Type,const FCoreRedirectObjectName & ObjectName,ECoreRedirectFlags Channel)
```

AST · строки 2075–2083

```
2077 Вызывает ensureMsgf(IsInitialized(), TEXT("FCoreRedirects must be initialized on the game thread before use."))
2079 Вызывает check((Channel & ~ECoreRedirectFlags::Option_MissingLoad) == ECoreRedirectFlags::None)
2080 Объявляет — FCoreRedirect NewRedirect(Type | ECoreRedirectFlags::Category_Removed | Channel, ObjectName, FCoreRedirectObjectName());
2082 Возвращает AddRedirectList(TArrayView<const FCoreRedirect>(&NewRedirect, 1), TEXT("AddKnownMissing"))
```

<a id="sym-1242805"></a>

## FCoreRedirects::RemoveKnownMissing

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2085 · function

```
bool FCoreRedirects::RemoveKnownMissing(ECoreRedirectFlags Type,const FCoreRedirectObjectName & ObjectName,ECoreRedirectFlags Channel)
```

AST · строки 2085–2091

```
2087 Вызывает check((Channel & ~ECoreRedirectFlags::Option_MissingLoad) == ECoreRedirectFlags::None)
2088 Объявляет — FCoreRedirect RedirectToRemove(Type | ECoreRedirectFlags::Category_Removed | Channel, ObjectName, FCoreRedirectObjectName());
2090 Возвращает RemoveRedirectList(TArrayView<const FCoreRedirect>(&RedirectToRemove, 1), TEXT("RemoveKnownMissing"))
```

<a id="sym-1242806"></a>

## FCoreRedirects::ClearKnownMissing

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2093 · function

```
void FCoreRedirects::ClearKnownMissing(ECoreRedirectFlags Type,ECoreRedirectFlags Channel)
```

AST · строки 2093–2104

```
2095 Вызывает check((Channel & ~ECoreRedirectFlags::Option_MissingLoad) == ECoreRedirectFlags::None)
2096 Объявляет — ECoreRedirectFlags RedirectFlags = Type | ECoreRedirectFlags::Category_Removed | Channel;
2098 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
2099 Объявляет — FRedirectNameMap* RedirectNameMap = LockedContext.Get().GetRedirectTypeMap().Find(RedirectFlags);
2100 Если (RedirectNameMap)
2102   Вызывает RedirectNameMap->RedirectMap.Empty()
```

<a id="sym-1242807"></a>

## FCoreRedirects::GetHashOfRedirectsAffectingPackages

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2107 · function

```
void FCoreRedirects::GetHashOfRedirectsAffectingPackages(const TConstArrayView<FName> & PackageNames,TArray<FBlake3Hash> & Hashes)
```

AST · строки 2107–2114

```
2109 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetThreadContext();
2110 Если (!!(Context.GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
2112   Вызывает Context.GetRedirectionSummary().GetHashAffectingPackages(PackageNames, Hashes)
```

<a id="sym-1242808"></a>

## FCoreRedirects::AppendHashOfGlobalRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2116 · function

```
void FCoreRedirects::AppendHashOfGlobalRedirects(FBlake3 & Hasher)
```

AST · строки 2116–2130

```
2118 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetThreadContext();
2119 Если (!!(Context.GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
2121   Объявляет — FRedirectionSummary& RedirectionSummary = Context.GetRedirectionSummary();
2122   Вызывает RedirectionSummary.AppendHashGlobal(Hasher)
2124   Объявляет — static bool bDebugPrintGlobalCoreRedirects = FParse::Param(FCommandLine::Get(), TEXT("DebugPrintGlobalCoreRedirects"));
2125   Если (bDebugPrintGlobalCoreRedirects)
2127     Вызывает RedirectionSummary.DebugPrintGlobalCoreRedirects()
```

<a id="sym-1242809"></a>

## FCoreRedirects::GetObjectRedirectHashAffectingPackage

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2132 · function

```
void FCoreRedirects::GetObjectRedirectHashAffectingPackage(const FName & PackageName,FBlake3 & Hasher)
```

AST · строки 2132–2140

```
2134 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetThreadContext();
2135 Если (!!(Context.GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
2137   Объявляет — FRedirectionSummary& RedirectionSummary = Context.GetRedirectionSummary();
2138   Вызывает RedirectionSummary.GetObjectRedirectHashAffectingPackage(PackageName, Hasher)
```

<a id="sym-1242810"></a>

## FCoreRedirects::RecordAddedObjectRedirector

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2142 · function

```
void FCoreRedirects::RecordAddedObjectRedirector(const FSoftObjectPath & Source,const FSoftObjectPath & Dest)
```

AST · строки 2142–2151

```
2144 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetThreadContext();
2145 Если (!!(Context.GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
2147   Объявляет — FCoreRedirect ConvertedToCoreRedirect(ECoreRedirectFlags::Type_Object, FCoreRedirectObjectName(Source), FCoreRedirectObjectName(Dest));
2149   Вызывает Context.GetRedirectionSummary().AddObjectRedirector(ConvertedToCoreRedirect)
```

<a id="sym-1242811"></a>

## FCoreRedirects::RecordRemovedObjectRedirector

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2153 · function

```
void FCoreRedirects::RecordRemovedObjectRedirector(const FSoftObjectPath & Source,const FSoftObjectPath & Dest)
```

AST · строки 2153–2162

```
2155 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetThreadContext();
2156 Если (!!(Context.GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
2158   Объявляет — FCoreRedirect ConvertedToCoreRedirect(ECoreRedirectFlags::Type_Object, FCoreRedirectObjectName(Source), FCoreRedirectObjectName(Dest));
2160   Вызывает Context.GetRedirectionSummary().RemoveObjectRedirector(ConvertedToCoreRedirect)
```

<a id="sym-1242812"></a>

## FCoreRedirects::GetOnGlobalCoreRedirectAdded

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2164 · function

```
FCoreRedirects::FGlobalCoreRedirectAddedEvent * FCoreRedirects::GetOnGlobalCoreRedirectAdded()
```

AST · строки 2164–2172

```
2166 Объявляет — FCoreRedirectsContext& Context = FCoreRedirectsContext::GetThreadContext();
2167 Если (!!(Context.GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
2169   Возвращает &Context.GetRedirectionSummary().GetOnGlobalCoreRedirectAdded()
2171 Возвращает nullptr
```

<a id="sym-1242813"></a>

## FCoreRedirects::RunTests

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2176 · function

```
bool FCoreRedirects::RunTests()
```

AST · строки 2176–2527

```
2178 Объявляет — bool bSuccess = true;
2180 Вызывает UE_LOGF(LogCoreRedirects, Log, "Running FCoreRedirect Tests")
2182 Объявляет — TArray<FCoreRedirect> NewRedirects;
2184 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("Property"), TEXT("Property2"))
2185 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("Class.Property"), TEXT("Property3"))
2186 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Game/PackageSpecific.Class.Property"), TEXT("Property4"))
2187 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Property, TEXT("/Game/Package.Class.OtherProperty"), TEXT("/Game/Package.Class.OtherProperty2"))
2188 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Class, TEXT("Class"), TEXT("Class2"))
2189 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Class, TEXT("/Game/Package.Class"), TEXT("Class3"))
2190 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Class | ECoreRedirectFlags::Category_InstanceOnly, TEXT("/Game/Package.Class"), TEXT("/Game/Package.ClassInstance"))
2191 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Game/Package"), TEXT("/Game/Package2"))
2192 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchSubstring, TEXT("/oldgame"), TEXT("/newgame"))
2193 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchSubstring, TEXT("/古いゲーム"), TEXT("/新しいゲーム"))
2194 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchSubstring, TEXT("/混合部分文字列"), TEXT("/mixed_substring"))
2195 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix, TEXT("/oldprefix"), TEXT("/newprefix"))
2196 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix, TEXT("/古いプレフィックス"), TEXT("/新しいプレフィックス"))
2197 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix, TEXT("/混合接頭辞"), TEXT("/mixed_prefix"))
2198 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Object | ECoreRedirectFlags::Option_MatchPrefix, TEXT("/old/object.prefix."), TEXT("/new/superobject.prefix2."))
2199 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix, TEXT("/PrefixOverlappingDirectMatch"), TEXT("/ShouldNeverHappen"))
2200 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/PrefixOverlappingDirectMatch/Path"), TEXT("/DirectMatchIsPreferred/NewPath"))
2201 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchSuffix, TEXT("/oldsuffix"), TEXT("/newsuffix"))
2202 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchSuffix, TEXT("/古い接尾辞"), TEXT("/新しい接尾辞"))
2203 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchSuffix, TEXT("/混合接尾辞"), TEXT("/mixed_suffix"))
2204 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Category_Removed, TEXT("/Game/RemovedPackage"), TEXT("/Game/RemovedPackage"))
2205 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Category_Removed | ECoreRedirectFlags::Option_MissingLoad, TEXT("/Game/MissingLoadPackage"), TEXT("/Game/MissingLoadPackage"))
2206 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix | ECoreRedirectFlags::Option_Iterate, TEXT("/oldoldprefix"), TEXT("/oldprefix"))
2207 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix | ECoreRedirectFlags::Option_Iterate, TEXT("/oldoldoldprefix"), TEXT("/oldoldprefix"))
2208 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Option_MatchPrefix, TEXT("/noiterate_oldprefix"), TEXT("/oldprefix"))
2211 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst_New"))
2212 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst.OldStruct1"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst_New.NewStruct1"))
2213 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Struct, TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast.OldStruct1"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast_New.NewStruct1"))
2214 Вызывает NewRedirects.Emplace(ECoreRedirectFlags::Type_Package, TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast_New"))
2216 Объявляет — FCoreRedirect EnumRedirectWithValues(ECoreRedirectFlags::Type_Enum, TEXT("MaskTarget_PhysMesh"), TEXT("/Script/ClothingSystemRuntimeCommon.EWeightMapTargetCommon"));
2217 Вызывает EnumRedirectWithValues.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::MaxDistance"), TEXT("EWeightMapTargetCommon::MaxDistance"))
2218 Вызывает EnumRedirectWithValues.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::BackstopDistance"), TEXT("EWeightMapTargetCommon::BackstopDistance"))
2219 Вызывает EnumRedirectWithValues.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::BackstopRadius"), TEXT("EWeightMapTargetCommon::BackstopRadius"))
2220 Вызывает EnumRedirectWithValues.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::AnimDriveMultiplier"), TEXT("EWeightMapTargetCommon::AnimDriveStiffness"))
2221 Вызывает NewRedirects.Add(EnumRedirectWithValues)
2224 Объявляет — FCoreRedirect EnumValueRedirect(ECoreRedirectFlags::Type_Enum, TEXT("/Script/ClothingSystemRuntimeCommon.EWeightMapTargetCommon"), TEXT(""));
2225 Вызывает EnumValueRedirect.ValueChanges.Add(TEXT("EWeightMapTargetCommon::AnimDriveMultiplier"), TEXT("EWeightMapTargetCommon::AnimDriveStiffness"))
2226 Вызывает NewRedirects.Add(EnumValueRedirect)
2228 Вызывает AddRedirectList(NewRedirects, TEXT("RunTests"))
2232 Записывает в bSuccess значение bSuccess && UE::CoreRedirects::Private::RunAssetRedirectTests()
2234 Операция — struct FRedirectTest { FCoreRedirect Expected; FRedirectTest(const FString& InOldName, const FString& InNewName, ECoreRedirectFlags InType) : Expected(InType, InOldName, InNewName) {} }
2243 Объявляет — TArray<FRedirectTest> Tests;
2246 Вызывает Tests.Emplace(TEXT("/Game/PackageSpecific.Class:Property"), TEXT("/Game/PackageSpecific.Class:Property4"), ECoreRedirectFlags::Type_Property)
2248 Вызывает Tests.Emplace(TEXT("/Game/PackageSpecific.Class.Property"), TEXT("/Game/PackageSpecific.Class:Property4"), ECoreRedirectFlags::Type_Property)
2250 Вызывает Tests.Emplace(TEXT("/Game/PackageSpecific.Class:Property"), TEXT("/Game/PackageSpecific.Class:Property"), ECoreRedirectFlags::Type_Function)
2252 Вызывает Tests.Emplace(TEXT("/Game/Package.Class:Property"), TEXT("/Game/Package2.Class:Property3"), ECoreRedirectFlags::Type_Property)
2254 Вызывает Tests.Emplace(TEXT("/Game/Package.Class"), TEXT("/Game/Package2.Class3"), ECoreRedirectFlags::Type_Class)
2256 Вызывает Tests.Emplace(TEXT("/Game/PackageOther.Class"), TEXT("/Game/PackageOther.Class2"), ECoreRedirectFlags::Type_Class)
2258 Вызывает Tests.Emplace(TEXT("/Game/Package.Class"), TEXT("/Game/Package2.ClassInstance"), ECoreRedirectFlags::Type_Class | ECoreRedirectFlags::Category_InstanceOnly)
2264 Вызывает Tests.Emplace(TEXT("/oldgame/Package.DefaultClass"), TEXT("/newgame/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2265 Вызывает Tests.Emplace(TEXT("/古いゲーム/Package.DefaultClass"), TEXT("/新しいゲーム/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2266 Вызывает Tests.Emplace(TEXT("/混合部分文字列/Package.DefaultClass"), TEXT("/mixed_substring/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2269 Вызывает Tests.Emplace(TEXT("/oldprefix_SomeGame/Package.DefaultClass"), TEXT("/newprefix_SomeGame/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2270 Вызывает Tests.Emplace(TEXT("/古いプレフィックス_SomeGame/Package.DefaultClass"), TEXT("/新しいプレフィックス_SomeGame/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2271 Вызывает Tests.Emplace(TEXT("/混合接頭辞_SomeGame/Package.DefaultClass"), TEXT("/mixed_prefix_SomeGame/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2272 Вызывает Tests.Emplace(TEXT("/old/object.prefix.subobjects.do.not.change"), TEXT("/new/superobject.prefix2.subobjects.do.not.change"), ECoreRedirectFlags::Type_Object)
2273 Вызывает Tests.Emplace(TEXT("/PrefixOverlappingDirectMatch/Path.Remain.Unchanged"), TEXT("/DirectMatchIsPreferred/NewPath.Remain:Unchanged"), ECoreRedirectFlags::Type_Package)
2276 Вызывает Tests.Emplace(TEXT("/oldoldoldprefix_SomeGame/Package.DefaultClass"), TEXT("/newprefix_SomeGame/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2277 Вызывает Tests.Emplace(TEXT("/noiterate_oldprefix_SomeGame/Package.DefaultClass"), TEXT("/oldprefix_SomeGame/Package.DefaultClass"), ECoreRedirectFlags::Type_Package)
2280 Вызывает Tests.Emplace(TEXT("/Game/Package/oldsuffix"), TEXT("/Game/Package/newsuffix"), ECoreRedirectFlags::Type_Package)
2281 Вызывает Tests.Emplace(TEXT("/Game/Package/古い接尾辞"), TEXT("/Game/Package/新しい接尾辞"), ECoreRedirectFlags::Type_Package)
2282 Вызывает Tests.Emplace(TEXT("/Game/Package/混合接尾辞"), TEXT("/Game/Package/mixed_suffix"), ECoreRedirectFlags::Type_Package)
2285 Вызывает Tests.Emplace(TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst_New"), ECoreRedirectFlags::Type_Package)
2286 Вызывает Tests.Emplace(TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst.OldStruct1"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectFirst_New.NewStruct1"), ECoreRedirectFlags::Type_Struct)
2287 Вызывает Tests.Emplace(TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast.OldStruct1"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast_New.NewStruct1"), ECoreRedirectFlags::Type_Struct)
2288 Вызывает Tests.Emplace(TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast"), TEXT("/Script/PackageRedirectOrderingTest_PackageRedirectLast_New"), ECoreRedirectFlags::Type_Package)
2291 Объявляет — FRedirectTest EnumValueTest(TEXT("/Script/ClothingSystemRuntimeCommon.MaskTarget_PhysMesh"), TEXT("/Script/ClothingSystemRuntimeCommon.EWeightMapTargetCommon"), ECoreRedirectFlags::Type_Enum);
2292 Вызывает EnumValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::MaxDistance"), TEXT("EWeightMapTargetCommon::MaxDistance"))
2293 Вызывает EnumValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::BackstopDistance"), TEXT("EWeightMapTargetCommon::BackstopDistance"))
2294 Вызывает EnumValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::BackstopRadius"), TEXT("EWeightMapTargetCommon::BackstopRadius"))
2295 Вызывает EnumValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::AnimDriveMultiplier"), TEXT("EWeightMapTargetCommon::AnimDriveStiffness"))
2296 Вызывает Tests.Add(EnumValueTest)
2300 Объявляет — FRedirectTest EnumInheritedAndAppendedValueTest(TEXT("/Script/ClothingSystemRuntimeCommon.EWeightMapTargetCommon"), TEXT("/Script/ClothingSystemRuntimeCommon.EWeightMapTargetCommon"), ECoreRedirectFlags::Type_Enum);
2301 Вызывает EnumInheritedAndAppendedValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::MaxDistance"), TEXT("EWeightMapTargetCommon::MaxDistance"))
2302 Вызывает EnumInheritedAndAppendedValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::BackstopDistance"), TEXT("EWeightMapTargetCommon::BackstopDistance"))
2303 Вызывает EnumInheritedAndAppendedValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::BackstopRadius"), TEXT("EWeightMapTargetCommon::BackstopRadius"))
2304 Вызывает EnumInheritedAndAppendedValueTest.Expected.ValueChanges.Add(TEXT("MaskTarget_PhysMesh::AnimDriveMultiplier"), TEXT("EWeightMapTargetCommon::AnimDriveStiffness"))
2305 Вызывает EnumInheritedAndAppendedValueTest.Expected.ValueChanges.Add(TEXT("EWeightMapTargetCommon::AnimDriveMultiplier"), TEXT("EWeightMapTargetCommon::AnimDriveStiffness"))
2306 Вызывает Tests.Add(EnumInheritedAndAppendedValueTest)
2308 Перебор — for (FRedirectTest& Test : Tests)
2310   Объявляет — FCoreRedirectObjectName ActualNewName;
2311   Объявляет — const FCoreRedirect* ValueRedirects = nullptr;
2312   Вызывает RedirectNameAndValues(Test.Expected.RedirectFlags, Test.Expected.OldName, ActualNewName, &ValueRedirects)
2313   Объявляет — bool bTestSuccess = ActualNewName == Test.Expected.NewName;
2314   Если (bTestSuccess && !Test.Expected.ValueChanges.IsEmpty())
2316     Обновляет bTestSuccess операцией &= с ValueRedirects != nullptr
2317     Если (ValueRedirects)
2319       Перебор — for (const TPair<FString, FString>& Pair : Test.Expected.ValueChanges)
2321         Объявляет — const FString* ActualChangeValue = ValueRedirects->ValueChanges.Find(Pair.Key);
2322         Обновляет bTestSuccess операцией &= с ActualChangeValue != nullptr
2323         Если (ActualChangeValue)
2325           Обновляет bTestSuccess операцией &= с Pair.Value == *ActualChangeValue
2327         Если (!bTestSuccess)
2329           Выходит из ближайшего цикла или switch — break;
2334   Если (!bTestSuccess)
2336     Записывает в bSuccess значение false
2337     Объявляет — TStringBuilder<256> ExpectedBuilder;
2338     Объявляет — TStringBuilder<256> ActualBuilder;
2339     Объявляет — auto PrintRedirect = [](FCoreRedirect& Redirect, TStringBuilderBase<TCHAR>& Builder) { Builder.Appendf(TEXT("%s -> %s"), *Redirect.OldName.ToString(), *Redirect.NewName.ToString()); for (TPair<FString, FString>& Pair : Redirect.ValueChanges) { Builder.Appendf(TEXT("\n\t[%s -> %s]"), *Pair.Key, *Pair.Value); } };
2347     Вызывает PrintRedirect(Test.Expected, ExpectedBuilder)
2348     Объявляет — FCoreRedirect ActualRedirect = ValueRedirects ? *ValueRedirects : FCoreRedirect(Test.Expected.RedirectFlags, Test.Expected.OldName, ActualNewName);
2349     Вызывает PrintRedirect(ActualRedirect, ActualBuilder)
2350     Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed:\nExpected:\t%ls,\nActual:\t\t%ls", ExpectedBuilder.ToString(), ActualBuilder.ToString())
2355 Объявляет — TArray<FCoreRedirectObjectName> OldNames;
2357 Вызывает FindPreviousNames(ECoreRedirectFlags::Type_Class, FCoreRedirectObjectName(TEXT("/Game/PackageOther.Class2")), OldNames)
2358 Если (OldNames.Num() != 1 || OldNames[0].ToString() != TEXT("/Game/PackageOther.Class"))
2360   Записывает в bSuccess значение false
2361   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: ReverseLookup (direct matching)!")
2363 Вызывает OldNames.Empty()
2366 Вызывает FindPreviousNames(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/newgame/TestPackage")), OldNames)
2367 Если (OldNames.Num() != 1 || OldNames[0].ToString() != TEXT("/oldgame/TestPackage"))
2369   Записывает в bSuccess значение false
2370   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: ReverseLookup (substring matching)!")
2372 Вызывает OldNames.Empty()
2375 Вызывает FindPreviousNames(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/newprefix_SomeGame/TestPackage")), OldNames)
2376 Если (OldNames.Num() != 1 || OldNames[0].ToString() != TEXT("/oldprefix_SomeGame/TestPackage"))
2378   Записывает в bSuccess значение false
2379   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: ReverseLookup (prefix matching)!")
2381 Вызывает OldNames.Empty()
2384 Вызывает FindPreviousNames(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/TestGame/newsuffix")), OldNames)
2385 Если (OldNames.Num() != 1 || OldNames[0].ToString() != TEXT("/TestGame/oldsuffix"))
2387   Записывает в bSuccess значение false
2388   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: ReverseLookup (suffix matching)!")
2390 Вызывает OldNames.Empty()
2393 Если (FCoreRedirectObjectName(TEXT("/Foo/Foo.Foo:\nNew")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2395   Записывает в bSuccess значение false
2396   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report Object redirects with \\n in the ObjectName as invalid")
2398 Если (FCoreRedirectObjectName(TEXT("/Foo/Foo.\nFoo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2400   Записывает в bSuccess значение false
2401   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report Object redirects with \\n in the OuterName as invalid")
2403 Если (FCoreRedirectObjectName(TEXT("/Foo/\nFoo.Foo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2405   Записывает в bSuccess значение false
2406   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report Object redirects with \\n in the PackageName as invalid")
2408 Если (FCoreRedirectObjectName(TEXT("/Foo/_Verse/Foo.Foo:\nNew")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2410   Записывает в bSuccess значение false
2411   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report verse Object redirects with \\n in the ObjectName as invalid")
2413 Если (FCoreRedirectObjectName(TEXT("/Foo/_Verse/Foo.\nFoo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2415   Записывает в bSuccess значение false
2416   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report verse Object redirects with \\n in the OuterName as invalid")
2418 Если (FCoreRedirectObjectName(TEXT("/Foo/_Verse/\nFoo.Foo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2420   Записывает в bSuccess значение false
2421   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report verse Object redirects with \\n in the PackageName as invalid")
2425 Если (!FCoreRedirectObjectName(TEXT("/Foo/Foo.Foo:$New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2427   Записывает в bSuccess значение false
2428   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report Object redirects with $ in the ObjectName as valid")
2430 Если (FCoreRedirectObjectName(TEXT("/Foo/Foo.$Foo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2432   Записывает в bSuccess значение false
2433   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report Object redirects with $ in the OuterName as invalid")
2435 Если (FCoreRedirectObjectName(TEXT("/Foo/$Foo.Foo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2437   Записывает в bSuccess значение false
2438   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report Object redirects with $ in the PackageName as invalid")
2441 Если (!FCoreRedirectObjectName(TEXT("/Foo/_Verse/Foo.Foo:$New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2443   Записывает в bSuccess значение false
2444   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report verse Object redirects with $ in the ObjectName as valid")
2446 Если (!FCoreRedirectObjectName(TEXT("/Foo/_Verse/Foo.$Foo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2448   Записывает в bSuccess значение false
2449   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report verse Object redirects with $ in the OuterName as valid")
2451 Если (!FCoreRedirectObjectName(TEXT("/Foo/_Verse/$Foo.Foo:New")).HasValidCharacters(ECoreRedirectFlags::Type_Object))
2453   Записывает в bSuccess значение false
2454   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: HasValidCharacters should report verse Object redirects with $ in the PackageName as valid")
2459 Если (!IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/RemovedPackage"))))
2461   Записывает в bSuccess значение false
2462   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/RemovedPackage should be removed!")
2465 Если (!IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/MissingLoadPackage"))))
2467   Записывает в bSuccess значение false
2468   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/MissingLoadPackage should be removed!")
2471 Если (IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage"))))
2473   Записывает в bSuccess значение false
2474   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/NotRemovedPackage should be removed!")
2477 Вызывает AddKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedMissingLoad")), ECoreRedirectFlags::Option_MissingLoad)
2479 Если (!IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedMissingLoad"))))
2481   Записывает в bSuccess значение false
2482   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/NotRemovedMissingLoad should be removed now!")
2485 Вызывает RemoveKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedMissingLoad")), ECoreRedirectFlags::None)
2487 Если (!IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedMissingLoad"))))
2489   Записывает в bSuccess значение false
2490   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: RemoveKnownMissing of /Game/NotRemovedMissingLoad but with bIsMissingLoad=false should not have removed the redirect!")
2493 Вызывает RemoveKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedMissingLoad")), ECoreRedirectFlags::Option_MissingLoad)
2495 Если (IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedMissingLoad"))))
2497   Записывает в bSuccess значение false
2498   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/NotRemovedMissingLoad should no longer be removed!")
2501 Вызывает AddKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage")), ECoreRedirectFlags::None)
2503 Если (!IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage"))))
2505   Записывает в bSuccess значение false
2506   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/NotRemovedPackage should be removed now!")
2509 Вызывает RemoveKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage")), ECoreRedirectFlags::Option_MissingLoad)
2511 Если (!IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage"))))
2513   Записывает в bSuccess значение false
2514   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: RemoveKnownMissing of /Game/NotRemovedPackage but with bIsMissingLoad=true should not have removed the redirect!")
2517 Вызывает RemoveKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage")), ECoreRedirectFlags::None)
2519 Если (IsKnownMissing(ECoreRedirectFlags::Type_Package, FCoreRedirectObjectName(TEXT("/Game/NotRemovedPackage"))))
2521   Записывает в bSuccess значение false
2522   Вызывает UE_LOGF(LogCoreRedirects, Error, "FCoreRedirect Test Failed: /Game/NotRemovedPackage should no longer be removed!")
2525 Вызывает UE_LOGF(LogCoreRedirects, Log, "FCoreRedirect Test %ls!", (bSuccess ? TEXT("Passed") : TEXT("Failed")))
2526 Возвращает bSuccess
```

<a id="sym-1242814"></a>

## FCoreRedirects::RunTests::FRedirectTest::FRedirectTest

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2238 · function

```
FCoreRedirects::RunTests::FRedirectTest::FRedirectTest(const FString & InOldName,const FString & InNewName,ECoreRedirectFlags InType)
```

AST · строки 2238–2240

```
2239 Инициализирует — : Expected(InType, InOldName, InNewName)
2240 Пустое тело функции.
```

<a id="sym-1242815"></a>

## FCoreRedirects::RunTests::__anonb5efe2800802

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2340 · function

```
FCoreRedirects::RunTests::__anonb5efe2800802(FCoreRedirect& Redirect, TStringBuilderBase<TCHAR>& Builder)
```

Лямбда AST · строки 2340–2346

```
2339 Захват лямбды — []
2341 Вызывает Builder.Appendf(TEXT("%s -> %s"), *Redirect.OldName.ToString(), *Redirect.NewName.ToString())
2342 Перебор — for (TPair<FString, FString>& Pair : Redirect.ValueChanges)
2344   Вызывает Builder.Appendf(TEXT("\n\t[%s -> %s]"), *Pair.Key, *Pair.Value)
```

<a id="sym-1242816"></a>

## FCoreRedirectObjectNameTest::RunTest

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2531 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCoreRedirectObjectNameTest,"System.Core.Misc.CoreRedirects.FCoreRedirectObjectName",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCoreRedirectObjectNameTest::RunTest(const FString & Parameters)
```

AST · строки 2531–2641

```
2533 Объявляет — FCoreRedirectObjectName Parent;
2534 Объявляет — FCoreRedirectObjectName Child;
2535 Объявляет — FCoreRedirectObjectName ExpectedChild;
2536 Объявляет — FCoreRedirectObjectName ExpectedParent;
2537 Объявляет — FName NamePackage("/Root/Package");
2538 Объявляет — FName NameA("A");
2539 Объявляет — FName NameB("B");
2540 Объявляет — FName NameC("C");
2541 Объявляет — FName NameD("D");
2542 Объявляет — FName NameADotB("A.B");
2543 Объявляет — FName NameADotBDotC("A.B.C");
2546 Записывает в Parent значение FCoreRedirectObjectName(NAME_None, NAME_None, NAME_None)
2547 Записывает в ExpectedChild значение FCoreRedirectObjectName(NAME_None, NAME_None, NamePackage)
2548 Записывает в Child значение FCoreRedirectObjectName::AppendObjectName(Parent, NamePackage)
2549 Вызывает TestTrue(TEXT("AppendObjectName(Empty + Package)"), Child == ExpectedChild)
2551 Записывает в Parent значение FCoreRedirectObjectName(NAME_None, NAME_None, NamePackage)
2552 Записывает в ExpectedChild значение FCoreRedirectObjectName(NameA, NAME_None, NamePackage)
2553 Записывает в Child значение FCoreRedirectObjectName::AppendObjectName(Parent, NameA)
2554 Вызывает TestTrue(TEXT("AppendObjectName(Package + A)"), Child == ExpectedChild)
2556 Записывает в Parent значение FCoreRedirectObjectName(NameA, NAME_None, NamePackage)
2557 Записывает в ExpectedChild значение FCoreRedirectObjectName(NameB, NameA, NamePackage)
2558 Записывает в Child значение FCoreRedirectObjectName::AppendObjectName(Parent, NameB)
2559 Вызывает TestTrue(TEXT("AppendObjectName(Package.A + B)"), Child == ExpectedChild)
2561 Записывает в Parent значение FCoreRedirectObjectName(NameB, NameA, NamePackage)
2562 Записывает в ExpectedChild значение FCoreRedirectObjectName(NameC, NameADotB, NamePackage)
2563 Записывает в Child значение FCoreRedirectObjectName::AppendObjectName(Parent, NameC)
2564 Вызывает TestTrue(TEXT("AppendObjectName(Package.A.B + C)"), Child == ExpectedChild)
2566 Записывает в Parent значение FCoreRedirectObjectName(NameC, NameADotB, NamePackage)
2567 Записывает в ExpectedChild значение FCoreRedirectObjectName(NameD, NameADotBDotC, NamePackage)
2568 Записывает в Child значение FCoreRedirectObjectName::AppendObjectName(Parent, NameD)
2569 Вызывает TestTrue(TEXT("AppendObjectName(Package.A.B.C + D)"), Child == ExpectedChild)
2573 Записывает в Parent значение FCoreRedirectObjectName(NameA, NAME_None, NAME_None)
2574 Вызывает FCoreRedirectObjectName::AppendObjectName(Parent, NameB)
2577 Записывает в Parent значение FCoreRedirectObjectName(NameB, NameA, NAME_None)
2578 Вызывает FCoreRedirectObjectName::AppendObjectName(Parent, NameC)
2581 Записывает в Parent значение FCoreRedirectObjectName(NAME_None, NameA, NAME_None)
2582 Вызывает FCoreRedirectObjectName::AppendObjectName(Parent, NameB)
2585 Записывает в Parent значение FCoreRedirectObjectName(NameB, NameA, NAME_None)
2586 Вызывает FCoreRedirectObjectName::AppendObjectName(Parent, NameC)
2589 Записывает в Parent значение FCoreRedirectObjectName(NAME_None, NameA, NamePackage)
2590 Вызывает FCoreRedirectObjectName::AppendObjectName(Parent, NameB)
2594 Записывает в Child значение FCoreRedirectObjectName(NAME_None, NAME_None, NAME_None)
2595 Записывает в ExpectedParent значение FCoreRedirectObjectName(NAME_None, NAME_None, NAME_None)
2596 Записывает в Parent значение FCoreRedirectObjectName::GetParent(Child)
2597 Вызывает TestTrue(TEXT("GetParent(Empty)"), Parent == ExpectedParent)
2599 Записывает в Child значение FCoreRedirectObjectName(NAME_None, NAME_None, NamePackage)
2600 Записывает в ExpectedParent значение FCoreRedirectObjectName(NAME_None, NAME_None, NAME_None)
2601 Записывает в Parent значение FCoreRedirectObjectName::GetParent(Child)
2602 Вызывает TestTrue(TEXT("GetParent(Package)"), Parent == ExpectedParent)
2604 Записывает в Child значение FCoreRedirectObjectName(NameA, NAME_None, NamePackage)
2605 Записывает в ExpectedParent значение FCoreRedirectObjectName(NAME_None, NAME_None, NamePackage)
2606 Записывает в Parent значение FCoreRedirectObjectName::GetParent(Child)
2607 Вызывает TestTrue(TEXT("GetParent(Package.A)"), Parent == ExpectedParent)
2609 Записывает в Child значение FCoreRedirectObjectName(NameC, NameADotB, NamePackage)
2610 Записывает в ExpectedParent значение FCoreRedirectObjectName(NameB, NameA, NamePackage)
2611 Записывает в Parent значение FCoreRedirectObjectName::GetParent(Child)
2612 Вызывает TestTrue(TEXT("GetParent(Package.A.B)"), Parent == ExpectedParent)
2614 Записывает в Child значение FCoreRedirectObjectName(NameD, NameADotBDotC, NamePackage)
2615 Записывает в ExpectedParent значение FCoreRedirectObjectName(NameC, NameADotB, NamePackage)
2616 Записывает в Parent значение FCoreRedirectObjectName::GetParent(Child)
2617 Вызывает TestTrue(TEXT("GetParent(Package.A.B.C)"), Parent == ExpectedParent)
2621 Записывает в Child значение FCoreRedirectObjectName(NameA, NAME_None, NAME_None)
2622 Вызывает FCoreRedirectObjectName::GetParent(Child)
2625 Записывает в Child значение FCoreRedirectObjectName(NameB, NameA, NAME_None)
2626 Вызывает FCoreRedirectObjectName::GetParent(Child)
2629 Записывает в Child значение FCoreRedirectObjectName(NAME_None, NameA, NAME_None)
2630 Вызывает FCoreRedirectObjectName::GetParent(Child)
2633 Записывает в Child значение FCoreRedirectObjectName(NameB, NameA, NAME_None)
2634 Вызывает FCoreRedirectObjectName::GetParent(Child)
2637 Записывает в Child значение FCoreRedirectObjectName(NAME_None, NameA, NamePackage)
2638 Вызывает FCoreRedirectObjectName::GetParent(Child)
2640 Возвращает true
```

<a id="sym-1242817"></a>

## FCoreRedirects::AddAssetRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2645 · function

```
void FCoreRedirects::AddAssetRedirects(const TMap<FSoftObjectPath,FSoftObjectPath> & InRedirects)
```

AST · строки 2645–2716

```
2647 Если (InRedirects.IsEmpty())
2649   Завершает вызов без значения
2652 Объявляет — FScopeCoreRedirectsWriteLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
2653 Объявляет — FRedirectNameMap* ExistingMap = &LockedContext.Get().GetRedirectTypeMap().FindOrAdd(ECoreRedirectFlags::Type_Asset);
2654 Объявляет — int32 NumAdded = 0;
2655 Объявляет — int32 NumSkipped = 0;
2656 Перебор — for (const TPair<FSoftObjectPath, FSoftObjectPath>& Pair : InRedirects)
2659   Если (Pair.Key.GetLongPackageFName().IsNone() || Pair.Value.GetAssetFName().IsNone())
2661     Вызывает UE_LOGF(LogCoreRedirects, Warning, "Attempted to register asset redirector that was missing a package or object name. Redirector was from %ls to %ls", *Pair.Key.ToString(), *Pair.Value.ToString())
2663     Операция — NumSkipped++
2664     Переходит к следующей итерации — continue;
2671   Объявляет — FCoreRedirect ObjectRedirector(ECoreRedirectFlags::Type_Asset, Pair.Key.ToString(), Pair.Value.ToString());
2672   Объявляет — TArray<FCoreRedirect>& ExistingRedirects = ExistingMap->RedirectMap.FindOrAdd(ObjectRedirector.GetSearchKey());
2674   Если (ExistingRedirects.Num() == 0)
2677     Объявляет — FCoreRedirect PackageRedirect(ECoreRedirectFlags::Type_Asset, Pair.Key.GetLongPackageName(), Pair.Value.GetLongPackageName());
2680     Вызывает ExistingRedirects.Add(PackageRedirect)
2684   Объявляет — bool bShouldAddRedirect = true;
2685   Цикл — for (int32 RedirectIndex = 1; RedirectIndex < ExistingRedirects.Num(); RedirectIndex++)
2687     Если (Pair.Key.GetLongPackageFName() == ExistingRedirects[RedirectIndex].OldName.PackageName && Pair.Key.GetAssetName() == ExistingRedirects[RedirectIndex].OldName.ObjectName)
2690       Объявляет — const FCoreRedirectObjectName& ExistingTargetName = ExistingRedirects[0].NewName;
2692       Вызывает UE_LOGFMT(LogCoreRedirects, Error, "Skipping new redirect target '{target}' due to existing map from '{source}' to '{dest}'", Pair.Value.ToString(), Pair.Key.ToString(), ExistingTargetName.ToString())
2695       Записывает в bShouldAddRedirect значение false
2696       Операция — NumSkipped++
2697       Выходит из ближайшего цикла или switch — break;
2701   Если (bShouldAddRedirect)
2703     Вызывает ExistingRedirects.Add(ObjectRedirector)
2704     Операция — NumAdded++
2708 Вызывает UE_LOGF(LogCoreRedirects, Display, "Object redirects provided to FCoreRedirects: %d. Redirects add: %d. Redirects skipped: %d", InRedirects.Num(), NumAdded, NumSkipped)
2712 Если (LockedContext.Get().IsInDebugMode())
2714   Вызывает ValidateAssetRedirects()
```

<a id="sym-1242818"></a>

## FCoreRedirects::RemoveAllAssetRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2718 · function

```
void FCoreRedirects::RemoveAllAssetRedirects()
```

AST · строки 2718–2723

```
2720 Объявляет — FScopeCoreRedirectsWriteLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
2721 Объявляет — FRedirectNameMap* ExistingMap = &LockedContext.Get().GetRedirectTypeMap().FindOrAdd(ECoreRedirectFlags::Type_Asset);
2722 Вызывает ExistingMap->RedirectMap.Reset()
```

<a id="sym-1242819"></a>

## FCoreRedirectTest::RunTest

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2726 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FCoreRedirectTest,"System.Core.Misc.CoreRedirects",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FCoreRedirectTest::RunTest(const FString & Parameters)
```

Возвращает результат FCoreRedirects::RunTests без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2726–2729

```
2728 Возвращает FCoreRedirects::RunTests()
```

<a id="sym-1242820"></a>

## FCoreRedirects::ReadRedirectsFromIni

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2731 · function

```
bool FCoreRedirects::ReadRedirectsFromIni(const FString & IniName)
```

AST · строки 2731–2891

```
2733 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FCoreRedirects::ReadRedirectsFromIni")
2734 Объявляет — FScopeCoreRedirectsWriteLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
2735 Вызывает ensureMsgf(IsInitialized(), TEXT("FCoreRedirects must be initialized on the game thread before use."))
2737 Если (GConfig)
2739   Объявляет — const TCHAR* RedirectSectionName = TEXT("CoreRedirects");
2740   Объявляет — const FConfigSection* RedirectSection = GConfig->GetSection(RedirectSectionName, false, IniName);
2741   Если (RedirectSection)
2743     Объявляет — TArray<FCoreRedirect> NewRedirects;
2745     Цикл — for (FConfigSection::TConstIterator It(*RedirectSection); It; ++It)
2747       Объявляет — FString OldName, NewName, OverrideClassName;
2749       Объявляет — bool bInstanceOnly = false;
2750       Объявляет — bool bIterate = false;
2751       Объявляет — bool bRemoved = false;
2752       Объявляет — bool bMatchSubstring = false;
2753       Объявляет — bool bMatchWildcard = false;
2754       Объявляет — bool bSuppressIterateWarning = false;
2756       Объявляет — const FString& ValueString = It.Value().GetValue();
2758       Вызывает FParse::Bool(*ValueString, TEXT("InstanceOnly="), bInstanceOnly)
2759       Вызывает FParse::Bool(*ValueString, TEXT("Iterate="), bIterate)
2760       Вызывает FParse::Bool(*ValueString, TEXT("Removed="), bRemoved)
2761       Вызывает FParse::Bool(*ValueString, TEXT("MatchSubstring="), bMatchSubstring)
2762       Вызывает FParse::Bool(*ValueString, TEXT("MatchWildcard="), bMatchWildcard)
2763       Вызывает FParse::Bool(*ValueString, TEXT("SuppressIterateWarning="), bSuppressIterateWarning)
2765       Вызывает FParse::Value(*ValueString, TEXT("OldName="), OldName)
2766       Вызывает FParse::Value(*ValueString, TEXT("NewName="), NewName)
2768       Вызывает FParse::Value(*ValueString, TEXT("OverrideClassName="), OverrideClassName)
2770       Объявляет — ECoreRedirectFlags* FlagPtr = LockedContext.Get().GetConfigKeyMap().Find(It.Key());
2773       Если (FlagPtr)
2775         Объявляет — ECoreRedirectFlags NewFlags = *FlagPtr;
2777         Если (bInstanceOnly)
2779           Обновляет NewFlags операцией |= с ECoreRedirectFlags::Category_InstanceOnly
2782         Если (bRemoved)
2784           Обновляет NewFlags операцией |= с ECoreRedirectFlags::Category_Removed
2787         Если (bIterate)
2789           Обновляет NewFlags операцией |= с ECoreRedirectFlags::Option_Iterate
2791           Если (!bSuppressIterateWarning)
2793             Вызывает UE_LOGF(LogCoreRedirects, Warning, "ReadRedirectsFromIni(%ls) Redirect %ls is iterative. Iterative redirects are expensive, and should be used with caution.", *IniName, *ValueString)
2799         Если (bMatchWildcard || bMatchSubstring)
2801           Вызывает UE_CLOGF(bMatchSubstring, LogCoreRedirects, Warning, "ReadRedirectsFromIni(%ls) 'MatchSubstring=' is deprecated. " "Please prefer `MatchWildcard=' instead for redirect %ls.\n\t" "For more information refer to the documentation in Engine/Config/BaseEngine.ini.", *IniName, *ValueString)
2805           Объявляет — constexpr FStringView WildcardMarker(TEXTVIEW("..."));
2806           Объявляет — bool bMatchPrefix = OldName.EndsWith(WildcardMarker, ESearchCase::CaseSensitive);
2807           Объявляет — bool bMatchSuffix = OldName.StartsWith(WildcardMarker, ESearchCase::CaseSensitive);
2809           Записывает в bMatchSubstring значение bMatchSubstring || (bMatchPrefix && bMatchSuffix)
2812           Объявляет — int WildcardCount = 0;
2813           Объявляет — int StartPos = 0;
2814           Объявляет — FStringView OldNameView(OldName);
2815           Цикл с условием — while ((StartPos = OldNameView.Find(WildcardMarker, StartPos)) != INDEX_NONE)
2817             Обновляет StartPos операцией += с WildcardMarker.Len()
2818             Операция — WildcardCount++
2821           Если ((!bMatchPrefix && !bMatchSuffix && !bMatchSubstring) // No wildcards found and not handling MatchSubstring (no '...') || (WildcardCount > ((int)bMatchPrefix + (int)bMatchSuffix)))
2824             Вызывает UE_LOGF(LogCoreRedirects, Error, "ReadRedirectsFromIni(%ls) failed to parse OldName for wildcard redirect %ls! " "OldName must be of the form 'PrefixName...', '...SubstringName...' or '...SuffixName'. For more information refer to the documentation in Engine/Config/BaseEngine.ini.", *IniName, *ValueString)
2826             Переходит к следующей итерации — continue;
2829           Если (bMatchPrefix)
2831             Обновляет NewFlags операцией |= с ECoreRedirectFlags::Option_MatchPrefix
2832             Вызывает OldName.LeftChopInline(WildcardMarker.Len(), EAllowShrinking::No)
2835           Если (bMatchSuffix)
2837             Обновляет NewFlags операцией |= с ECoreRedirectFlags::Option_MatchSuffix
2838             Вызывает OldName.RightChopInline(WildcardMarker.Len(), EAllowShrinking::No)
2841           Обновляет NewFlags операцией |= с bMatchSubstring ? ECoreRedirectFlags::Option_MatchSubstring : ECoreRedirectFlags::None
2844         Объявляет — FCoreRedirect* Redirect = &NewRedirects.Emplace_GetRef(NewFlags, FCoreRedirectObjectName(OldName), FCoreRedirectObjectName(NewName));
2846         Если (!OverrideClassName.IsEmpty())
2848           Записывает в Redirect->OverrideClassName значение FCoreRedirectObjectName(OverrideClassName)
2851         Объявляет — int32 ValueChangesIndex = ValueString.Find(TEXT("ValueChanges="));
2852         Если (ValueChangesIndex != INDEX_NONE)
2855           Записывает в ValueChangesIndex значение ValueString.Find(TEXT("("), ESearchCase::CaseSensitive, ESearchDir::FromStart, ValueChangesIndex)
2857           Объявляет — FString ValueChangesString = ValueString.Mid(ValueChangesIndex);
2858           Объявляет — const TCHAR* Buffer = Redirect->ParseValueChanges(GetData(ValueChangesString));
2860           Если (!Buffer)
2862             Вызывает UE_LOGF(LogCoreRedirects, Error, "ReadRedirectsFromIni(%ls) failed to parse ValueChanges for redirect %ls!", *IniName, *ValueString)
2865             Записывает в Redirect значение nullptr
2866             Вызывает NewRedirects.RemoveAt(NewRedirects.Num() - 1)
2870       Иначе
2872         Вызывает UE_LOGF(LogCoreRedirects, Error, "ReadRedirectsFromIni(%ls) failed to parse type for redirect %ls!", *IniName, *ValueString)
2877     Вызывает GConfig->RemoveSectionFromBranch(RedirectSectionName, *IniName)
2879     Возвращает AddRedirectList(NewRedirects, IniName)
2881   Иначе
2883     Вызывает UE_LOGF(LogCoreRedirects, Verbose, "ReadRedirectsFromIni(%ls) did not find any redirects", *IniName)
2886 Иначе
2888   Вызывает UE_LOGF(LogCoreRedirects, Warning, " **** CORE REDIRECTS UNABLE TO INITIALIZE! **** ")
2890 Возвращает false
```

<a id="sym-1242821"></a>

## FCoreRedirects::AddRedirectList

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2893 · function

```
bool FCoreRedirects::AddRedirectList(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString)
```

AST · строки 2893–2898

```
2895 Объявляет — FScopeCoreRedirectsWriteLockedContext ScopeLock(FCoreRedirectsContext::GetThreadContext());
2896 Вызывает ensureMsgf(IsInitialized(), TEXT("FCoreRedirects must be initialized on the game thread before use."))
2897 Возвращает AddRedirectListUnderWriteLock(Redirects, SourceString, ScopeLock)
```

<a id="sym-1242822"></a>

## FCoreRedirects::AddRedirectListUnderWriteLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2900 · function

```
bool FCoreRedirects::AddRedirectListUnderWriteLock(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString,FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

AST · строки 2900–2959

```
2903 Вызывает UE_LOGF(LogCoreRedirects, Verbose, "AddRedirect(%ls) adding %d redirects", *SourceString, Redirects.Num())
2905 Если (LockedContext.Get().IsInDebugMode() && LockedContext.Get().HasValidated())
2908   Вызывает ValidateRedirectList(Redirects, SourceString)
2911 Объявляет — bool bAddedAny = false;
2912 Перебор — for (const FCoreRedirect& NewRedirect : Redirects)
2914   Если (!NewRedirect.OldName.IsValid() || !NewRedirect.NewName.IsValid())
2916     Вызывает UE_LOGF(LogCoreRedirects, Error, "AddRedirect(%ls) failed to add redirect from %ls to %ls with empty name!", *SourceString, *NewRedirect.OldName.ToString(), *NewRedirect.NewName.ToString())
2917     Переходит к следующей итерации — continue;
2927   Если (!!(LockedContext.Get().GetFlags() & FCoreRedirectsContext::EFlags::ValidateAddedRedirects) && !EnumHasAnyFlags(NewRedirect.RedirectFlags, ECoreRedirectFlags::Type_Asset))
2930     Если (!NewRedirect.OldName.HasValidCharacters(NewRedirect.RedirectFlags) || !NewRedirect.NewName.HasValidCharacters(NewRedirect.RedirectFlags))
2933       Вызывает UE_LOGF(LogCoreRedirects, Error, "AddRedirect(%ls) failed to add redirect from %ls to %ls with invalid characters!", *SourceString, *NewRedirect.OldName.ToString(), *NewRedirect.NewName.ToString())
2934       Переходит к следующей итерации — continue;
2938   Если (NewRedirect.IsWildcardMatch())
2940     Вызывает UE_LOGF(LogCoreRedirects, Verbose, "AddRedirect(%ls) has wildcard redirect %ls, these are very slow and should be resolved as soon as possible! Please refer to the documentation in Engine/Config/BaseEngine.ini.", *SourceString, *NewRedirect.OldName.ToString())
2943   Если (AddSingleRedirectUnderWriteLock(NewRedirect, SourceString, LockedContext))
2945     Записывает в bAddedAny значение true
2948     Если (NewRedirect.OldName != NewRedirect.NewName && NewRedirect.HasValueChanges())
2950       Объявляет — FCoreRedirect ValueRedirect = NewRedirect;
2951       Записывает в ValueRedirect.OldName значение ValueRedirect.NewName
2953       Вызывает AddSingleRedirectUnderWriteLock(ValueRedirect, SourceString, LockedContext)
2958 Возвращает bAddedAny
```

<a id="sym-1242823"></a>

## FCoreRedirects::AddSingleRedirectUnderWriteLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 2961 · function

```
bool FCoreRedirects::AddSingleRedirectUnderWriteLock(const FCoreRedirect & NewRedirect,const FString & SourceString,FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

AST · строки 2961–3072

```
2964 Ветка препроцессора — #if WITH_EDITOR
2965   Объявляет — static FString ClassName;
2966   Объявляет — static bool bDebugNullCook = FParse::Value(FCommandLine::Get(), TEXT("-DebugNullCook="), ClassName);
2967   Объявляет — bool bPrintLogsDebugNullCook = bDebugNullCook && NewRedirect.OldName.ObjectName.ToString() == ClassName;
2969   Если (bPrintLogsDebugNullCook)
2971     Вызывает UE_LOGF(LogCoreRedirects, Display, "[DebugNullCook] Adding redirector %ls->%ls from %ls", *NewRedirect.OldName.ToString(), *NewRedirect.NewName.ToString(), *SourceString)
2976 Объявляет — const bool bIsWildcardMatch = NewRedirect.IsWildcardMatch();
2977 Объявляет — FRedirectNameMap* ExistingNameMap;
2979 Записывает в ExistingNameMap значение &LockedContext.Get().GetRedirectTypeMap().FindOrAdd(NewRedirect.RedirectFlags)
2981 Объявляет — TArray<FCoreRedirect>* ExistingRedirects = nullptr;
2982 Если (bIsWildcardMatch)
2984   Если (NewRedirect.IsSubstringMatch())
2986     Записывает в ExistingRedirects значение &ExistingNameMap->Wildcards->Substrings
2988   Иначе
2988     Если (NewRedirect.IsPrefixMatch())
2990       Записывает в ExistingRedirects значение &ExistingNameMap->Wildcards->Prefixes
2992     Иначе
2992       Если (NewRedirect.IsSuffixMatch())
2994         Записывает в ExistingRedirects значение &ExistingNameMap->Wildcards->Suffixes
2996   Вызывает check(ExistingRedirects)
2998 Иначе
3000   Записывает в ExistingRedirects значение &ExistingNameMap->RedirectMap.FindOrAdd(NewRedirect.GetSearchKey())
3004 Объявляет — bool bFoundDuplicate = false;
3005 Перебор — for (FCoreRedirect& ExistingRedirect : *ExistingRedirects)
3007   Если (ExistingRedirect.IdenticalMatchRules(NewRedirect))
3009     Записывает в bFoundDuplicate значение true
3010     Объявляет — bool bIsSameNewName = ExistingRedirect.NewName == NewRedirect.NewName;
3011     Объявляет — bool bOneIsPartialOtherIsFull = false;
3012     Если (!bIsSameNewName && ExistingRedirect.OldName.Matches(NewRedirect.OldName, FCoreRedirectObjectName::EMatchFlags::AllowPartialRHSMatch) && ExistingRedirect.NewName.Matches(NewRedirect.NewName, FCoreRedirectObjectName::EMatchFlags::AllowPartialRHSMatch))
3016       Записывает в bIsSameNewName значение true
3017       Записывает в bOneIsPartialOtherIsFull значение true
3020     Если (bIsSameNewName)
3023       Объявляет — bool bBothHaveValueChanges = ExistingRedirect.HasValueChanges() && NewRedirect.HasValueChanges();
3024       Вызывает ExistingRedirect.OldName.UnionFieldsInline(NewRedirect.OldName)
3025       Вызывает ExistingRedirect.NewName.UnionFieldsInline(NewRedirect.NewName)
3026       Вызывает ExistingRedirect.ValueChanges.Append(NewRedirect.ValueChanges)
3027       Если (bBothHaveValueChanges)
3030         Вызывает UE_LOGF(LogCoreRedirects, Verbose, "AddRedirect(%ls) merging value redirects for %ls", *SourceString, *ExistingRedirect.NewName.ToString())
3032       Иначе
3032         Если (bOneIsPartialOtherIsFull)
3034           Вызывает UE_LOGF(LogCoreRedirects, Warning, "AddRedirect(%ls) found duplicate redirects for %ls to %ls, one a FullPath and the other ObjectName-only." " This used to be required for StructRedirects but now you should remove the ObjectName-only redirect and keep the FullPath.", *SourceString, *ExistingRedirect.OldName.ToString(), *ExistingRedirect.NewName.ToString())
3037         Иначе
3039           Вызывает UE_LOGF(LogCoreRedirects, Verbose, "AddRedirect(%ls) ignoring duplicate redirects for %ls to %ls", *SourceString, *ExistingRedirect.OldName.ToString(), *ExistingRedirect.NewName.ToString())
3042     Иначе
3044       Вызывает UE_LOGF(LogCoreRedirects, Error, "AddRedirect(%ls) found conflicting redirects for %ls! Old: %ls, New: %ls", *SourceString, *ExistingRedirect.OldName.ToString(), *ExistingRedirect.NewName.ToString(), *NewRedirect.NewName.ToString())
3046     Выходит из ближайшего цикла или switch — break;
3050 Если (bFoundDuplicate)
3052   Возвращает false
3055 Если (bIsWildcardMatch)
3057   Вызывает ExistingNameMap->Wildcards->Add(NewRedirect)
3059 Иначе
3061   Вызывает ExistingRedirects->Add(NewRedirect)
3064 Ветка препроцессора — #if WITH_EDITOR
3065   Если (!!(LockedContext.Get().GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
3067     Вызывает LockedContext.Get().GetRedirectionSummary().Add(NewRedirect)
3071 Возвращает true
```

<a id="sym-1242824"></a>

## FCoreRedirects::RemoveRedirectList

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3074 · function

```
bool FCoreRedirects::RemoveRedirectList(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString)
```

AST · строки 3074–3116

```
3076 Объявляет — FScopeCoreRedirectsWriteLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
3077 Вызывает UE_LOGF(LogCoreRedirects, Verbose, "RemoveRedirect(%ls) Removing %d redirects", *SourceString, Redirects.Num())
3079 Объявляет — bool bRemovedAny = false;
3080 Перебор — for (const FCoreRedirect& RedirectToRemove : Redirects)
3082   Если (!RedirectToRemove.OldName.IsValid() || !RedirectToRemove.NewName.IsValid())
3084     Вызывает UE_LOGF(LogCoreRedirects, Error, "RemoveRedirect(%ls) failed to remove redirect from %ls to %ls with empty name!", *SourceString, *RedirectToRemove.OldName.ToString(), *RedirectToRemove.NewName.ToString())
3085     Переходит к следующей итерации — continue;
3088   Если (RedirectToRemove.HasValueChanges())
3090     Вызывает UE_LOGF(LogCoreRedirects, Error, "RemoveRedirect(%ls) failed to remove redirect from %ls to %ls as it contains value changes!", *SourceString, *RedirectToRemove.OldName.ToString(), *RedirectToRemove.NewName.ToString())
3091     Переходит к следующей итерации — continue;
3094   Если (!RedirectToRemove.OldName.HasValidCharacters(RedirectToRemove.RedirectFlags) || !RedirectToRemove.NewName.HasValidCharacters(RedirectToRemove.RedirectFlags))
3097     Вызывает UE_LOGF(LogCoreRedirects, Error, "RemoveRedirect(%ls) failed to remove redirect from %ls to %ls with invalid characters!", *SourceString, *RedirectToRemove.OldName.ToString(), *RedirectToRemove.NewName.ToString())
3098     Переходит к следующей итерации — continue;
3101   Если (RedirectToRemove.NewName.PackageName != RedirectToRemove.OldName.PackageName && RedirectToRemove.OldName.OuterName != NAME_None)
3103     Вызывает UE_LOGF(LogCoreRedirects, Error, "RemoveRedirect(%ls) failed to remove redirect, it's not valid to modify package from %ls to %ls while specifying outer!", *SourceString, *RedirectToRemove.OldName.ToString(), *RedirectToRemove.NewName.ToString())
3104     Переходит к следующей итерации — continue;
3107   Если (RedirectToRemove.IsWildcardMatch())
3109     Вызывает UE_LOGF(LogCoreRedirects, Verbose, "RemoveRedirect(%ls) has wildcard redirect %ls, these are very slow and should be resolved as soon as possible! Please refer to the documentation in Engine/Config/BaseEngine.ini.", *SourceString, *RedirectToRemove.OldName.ToString())
3112   Обновляет bRemovedAny операцией |= с RemoveSingleRedirectUnderWriteLock(RedirectToRemove, SourceString, LockedContext)
3115 Возвращает bRemovedAny
```

<a id="sym-1242825"></a>

## FCoreRedirects::IsInitialized

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3118 · function

```
bool FCoreRedirects::IsInitialized()
```

AST · строки 3118–3121

```
3120 Возвращает FCoreRedirectsContext::GetThreadContext().IsInitialized()
```

<a id="sym-1242826"></a>

## FCoreRedirects::IsInDebugMode

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3123 · function

```
bool FCoreRedirects::IsInDebugMode()
```

AST · строки 3123–3126

```
3125 Возвращает FCoreRedirectsContext::GetThreadContext().IsInDebugMode()
```

<a id="sym-1242827"></a>

## FCoreRedirects::RemoveSingleRedirectUnderWriteLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3128 · function

```
bool FCoreRedirects::RemoveSingleRedirectUnderWriteLock(const FCoreRedirect & RedirectToRemove,const FString & SourceString,FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

AST · строки 3128–3202

```
3131 Объявляет — const bool bIsWildcardMatch = RedirectToRemove.IsWildcardMatch();
3132 Объявляет — FRedirectNameMap* ExistingNameMap = LockedContext.Get().GetRedirectTypeMap().Find(RedirectToRemove.RedirectFlags);
3134 Если (!ExistingNameMap)
3136   Возвращает false
3139 Объявляет — TArray<FCoreRedirect>* ExistingRedirects = nullptr;
3140 Если (bIsWildcardMatch)
3142   Если (RedirectToRemove.IsSubstringMatch())
3144     Записывает в ExistingRedirects значение &ExistingNameMap->Wildcards->Substrings
3146   Иначе
3146     Если (RedirectToRemove.IsPrefixMatch())
3148       Записывает в ExistingRedirects значение &ExistingNameMap->Wildcards->Prefixes
3150     Иначе
3150       Если (RedirectToRemove.IsSuffixMatch())
3152         Записывает в ExistingRedirects значение &ExistingNameMap->Wildcards->Suffixes
3155 Иначе
3157   Записывает в ExistingRedirects значение ExistingNameMap->RedirectMap.Find(RedirectToRemove.GetSearchKey())
3160 Если (!ExistingRedirects)
3162   Возвращает false
3165 Объявляет — bool bRemovedRedirect = false;
3166 Цикл — for (int32 ExistingRedirectIndex = 0; ExistingRedirectIndex < ExistingRedirects->Num(); ++ExistingRedirectIndex)
3168   Объявляет — FCoreRedirect& ExistingRedirect = (*ExistingRedirects)[ExistingRedirectIndex];
3170   Если (ExistingRedirect.IdenticalMatchRules(RedirectToRemove))
3172     Если (ExistingRedirect.NewName != RedirectToRemove.NewName)
3175       Переходит к следующей итерации — continue;
3178     Записывает в bRemovedRedirect значение true
3179     Вызывает ExistingRedirects->RemoveAt(ExistingRedirectIndex)
3180     Выходит из ближайшего цикла или switch — break;
3184 Если (bRemovedRedirect)
3186   Если (bIsWildcardMatch)
3190     Вызывает ExistingNameMap->Wildcards->Rebuild()
3193   Ветка препроцессора — #if WITH_EDITOR
3194     Если (!!(LockedContext.Get().GetFlags() & FCoreRedirectsContext::EFlags::UseRedirectionSummary))
3196       Вызывает LockedContext.Get().GetRedirectionSummary().Remove(RedirectToRemove)
3201 Возвращает bRemovedRedirect
```

<a id="sym-1242828"></a>

## FCoreRedirects::ValidateRedirectList

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3204 · function

```
void FCoreRedirects::ValidateRedirectList(TArrayView<const FCoreRedirect> Redirects,const FString & SourceString)
```

AST · строки 3204–3290

```
3206 Перебор — for (const FCoreRedirect& Redirect : Redirects)
3208   Если (Redirect.NewName.IsValid())
3212     Объявляет — UObject* NewPackage = FindObjectFast<UPackage>(nullptr, Redirect.NewName.PackageName);
3213     Объявляет — FString NewPath = Redirect.NewName.ToString();
3214     Объявляет — FString OldPath = Redirect.OldName.ToString();
3216     Если (CheckRedirectFlagsMatch(Redirect.RedirectFlags, ECoreRedirectFlags::Type_Class))
3218       Если (Redirect.NewName.PackageName.IsNone())
3220         Вызывает UE_LOGF(LogCoreRedirects, Warning, "ValidateRedirect(%ls) has missing package for Class redirect from %ls to %ls!", *SourceString, *OldPath, *NewPath)
3222       Иначе
3224         Объявляет — const UClass* FindClass = FindObject<const UClass>(FTopLevelAssetPath(NewPath));
3225         Если (!FindClass)
3227           Если (NewPackage)
3229             Вызывает UE_LOGF(LogCoreRedirects, Error, "ValidateRedirect(%ls) failed to find destination Class for redirect from %ls to %ls with loaded package!", *SourceString, *OldPath, *NewPath)
3231           Иначе
3233             Вызывает UE_LOGF(LogCoreRedirects, Log, "ValidateRedirect(%ls) can't validate destination Class for redirect from %ls to %ls with unloaded package", *SourceString, *OldPath, *NewPath)
3239     Если (CheckRedirectFlagsMatch(Redirect.RedirectFlags, ECoreRedirectFlags::Type_Struct))
3241       Если (Redirect.NewName.PackageName.IsNone())
3243         Вызывает UE_LOGF(LogCoreRedirects, Warning, "ValidateRedirect(%ls) has missing package for Struct redirect from %ls to %ls!", *SourceString, *OldPath, *NewPath)
3245       Иначе
3247         Объявляет — const UScriptStruct* FindStruct = FindObject<const UScriptStruct>(FTopLevelAssetPath(NewPath));
3248         Если (!FindStruct)
3250           Если (NewPackage)
3252             Вызывает UE_LOGF(LogCoreRedirects, Error, "ValidateRedirect(%ls) failed to find destination Struct for redirect from %ls to %ls with loaded package!", *SourceString, *OldPath, *NewPath)
3254           Иначе
3256             Вызывает UE_LOGF(LogCoreRedirects, Log, "ValidateRedirect(%ls) can't validate destination Struct for redirect from %ls to %ls with unloaded package", *SourceString, *OldPath, *NewPath)
3262     Если (CheckRedirectFlagsMatch(Redirect.RedirectFlags, ECoreRedirectFlags::Type_Enum))
3264       Если (Redirect.NewName.PackageName.IsNone())
3267         Если (Redirect.NewName != Redirect.OldName)
3269           Вызывает UE_LOGF(LogCoreRedirects, Warning, "ValidateRedirect(%ls) has missing package for Enum redirect from %ls to %ls!", *SourceString, *OldPath, *NewPath)
3272       Иначе
3274         Объявляет — const UEnum* FindEnum = FindObject<const UEnum>(FTopLevelAssetPath(NewPath));
3275         Если (!FindEnum)
3277           Если (NewPackage)
3279             Вызывает UE_LOGF(LogCoreRedirects, Error, "ValidateRedirect(%ls) failed to find destination Enum for redirect from %ls to %ls with loaded package!", *SourceString, *OldPath, *NewPath)
3281           Иначе
3283             Вызывает UE_LOGF(LogCoreRedirects, Log, "ValidateRedirect(%ls) can't validate destination Enum for redirect from %ls to %ls with unloaded package", *SourceString, *OldPath, *NewPath)
```

<a id="sym-1242829"></a>

## FCoreRedirects::ValidateAllRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3292 · function

```
void FCoreRedirects::ValidateAllRedirects()
```

AST · строки 3292–3311

```
3294 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
3295 Вызывает LockedContext.Get().SetHasValidated()
3299 Перебор — for (const TPair<ECoreRedirectFlags, FRedirectNameMap>& Pair : LockedContext.Get().GetRedirectTypeMap())
3301   Объявляет — ECoreRedirectFlags PairFlags = Pair.Key;
3302   Объявляет — FString ListName = FString::Printf(TEXT("Type %d"), (int32)PairFlags);
3304   Перебор — for (const TPair<FName, TArray<FCoreRedirect> >& ArrayPair : Pair.Value.RedirectMap)
3306     Вызывает ValidateRedirectList(ArrayPair.Value, ListName)
3310 Вызывает ValidateAssetRedirectsUnderReadLock(LockedContext)
```

<a id="sym-1242830"></a>

## FCoreRedirects::ValidateAssetRedirects

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3313 · function

```
bool FCoreRedirects::ValidateAssetRedirects()
```

AST · строки 3313–3317

```
3315 Объявляет — FScopeCoreRedirectsReadLockedContext LockedContext(FCoreRedirectsContext::GetThreadContext());
3316 Возвращает ValidateAssetRedirectsUnderReadLock(LockedContext)
```

<a id="sym-1242831"></a>

## FCoreRedirects::GetConfigKeyMap

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3319 · function

```
const TMap<FName,ECoreRedirectFlags> & FCoreRedirects::GetConfigKeyMap()
```

Границы Ctags · строки 3319–3324

```
3322 Вызывает ensureMsgf(IsInitialized(), TEXT("It is not legal to read the config key map until after FCoreRedirects has been initialized."))
3323 Возвращает FCoreRedirectsContext::GetThreadContext().GetConfigKeyMap()
```

<a id="sym-1242832"></a>

## FCoreRedirects::GetFlagsForTypeName

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3326 · function

```
ECoreRedirectFlags FCoreRedirects::GetFlagsForTypeName(FName PackageName,FName TypeName)
```

AST · строки 3326–3370

```
3328 Если (PackageName == GLongCoreUObjectPackageName)
3330   Если (TypeName == NAME_Class || TypeName == NAME_VerseClass)
3332     Возвращает ECoreRedirectFlags::Type_Class
3334   Иначе
3334     Если (TypeName == NAME_ScriptStruct || TypeName == NAME_VerseStruct)
3336       Возвращает ECoreRedirectFlags::Type_Struct
3338     Иначе
3338       Если (TypeName == NAME_Enum || TypeName == NAME_VerseEnum)
3340         Возвращает ECoreRedirectFlags::Type_Enum
3342       Иначе
3342         Если (TypeName == NAME_Package)
3344           Возвращает ECoreRedirectFlags::Type_Package
3346         Иначе
3346           Если (TypeName == NAME_Function)
3348             Возвращает ECoreRedirectFlags::Type_Function
3352   Если (TypeName.ToString().EndsWith(TEXT("Property")))
3354     Возвращает ECoreRedirectFlags::Type_Property
3359 Если (TypeName.ToString().EndsWith(TEXT("GeneratedClass")))
3361   Возвращает ECoreRedirectFlags::Type_Class
3364 Если (TypeName == NAME_UserDefinedEnum)
3366   Возвращает ECoreRedirectFlags::Type_Enum
3369 Возвращает ECoreRedirectFlags::Type_Object
```

<a id="sym-1242833"></a>

## FCoreRedirects::GetFlagsForTypeClass

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3372 · function

```
ECoreRedirectFlags FCoreRedirects::GetFlagsForTypeClass(UClass * TypeClass)
```

AST · строки 3372–3376

```
3375 Возвращает GetFlagsForTypeName(TypeClass->GetOutermost()->GetFName(), TypeClass->GetFName())
```

<a id="sym-1242834"></a>

## DiscardNoDiscard

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3385 · function

```
PRAGMA_PUSH_ATTRIBUTE_MINSIZE_FUNCTIONS T & DiscardNoDiscard(T & Ref)
```

Границы Ctags · строки 3385–3388

```
3387 Возвращает Ref
```

<a id="sym-1242835"></a>

## ClassRedirectImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3390 · function

```
FORCENOINLINE FCoreRedirect & ClassRedirectImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3390–3393

```
3392 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Class, OldName, NewName))
```

<a id="sym-1242836"></a>

## ClassRedirectInstancesImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3395 · function

```
FORCENOINLINE FCoreRedirect & ClassRedirectInstancesImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3395–3398

```
3397 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Class | ECoreRedirectFlags::Category_InstanceOnly, OldName, NewName))
```

<a id="sym-1242837"></a>

## StructRedirectImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3400 · function

```
FORCENOINLINE FCoreRedirect & StructRedirectImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3400–3403

```
3402 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Struct, OldName, NewName))
```

<a id="sym-1242838"></a>

## EnumRedirectImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3405 · function

```
FORCENOINLINE FCoreRedirect & EnumRedirectImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3405–3408

```
3407 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Enum, OldName, NewName))
```

<a id="sym-1242839"></a>

## PropertyRedirectImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3410 · function

```
FORCENOINLINE FCoreRedirect & PropertyRedirectImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3410–3413

```
3412 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Property, OldName, NewName))
```

<a id="sym-1242840"></a>

## FunctionRedirectImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3415 · function

```
FORCENOINLINE FCoreRedirect & FunctionRedirectImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3415–3418

```
3417 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Function, OldName, NewName))
```

<a id="sym-1242841"></a>

## PackageRedirectImpl

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3420 · function

```
FORCENOINLINE FCoreRedirect & PackageRedirectImpl(TArray<FCoreRedirect> & Redirects,const TCHAR * OldName,const TCHAR * NewName)
```

Границы Ctags · строки 3420–3423

```
3422 Возвращает DiscardNoDiscard(Redirects.Emplace_GetRef(ECoreRedirectFlags::Type_Package, OldName, NewName))
```

<a id="sym-1242842"></a>

## RegisterNativeRedirects40

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3434 · function

```
void RegisterNativeRedirects40(TArray<FCoreRedirect> & Redirects)
```

AST · строки 3434–3744

```
3437 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm", "/Script/Engine.AnimCompress")
3438 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm_BitwiseCompressOnly", "/Script/Engine.AnimCompress_BitwiseCompressOnly")
3439 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm_LeastDestructive", "/Script/Engine.AnimCompress_LeastDestructive")
3440 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm_PerTrackCompression", "/Script/Engine.AnimCompress_PerTrackCompression")
3441 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm_RemoveEverySecondKey", "/Script/Engine.AnimCompress_RemoveEverySecondKey")
3442 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm_RemoveLinearKeys", "/Script/Engine.AnimCompress_RemoveLinearKeys")
3443 Вызывает CLASS_REDIRECT("AnimationCompressionAlgorithm_RemoveTrivialKeys", "/Script/Engine.AnimCompress_RemoveTrivialKeys")
3445 Вызывает CLASS_REDIRECT("DefaultPawnMovement", "/Script/Engine.FloatingPawnMovement")
3446 Вызывает CLASS_REDIRECT("DirectionalLightMovable", "/Script/Engine.DirectionalLight")
3447 Вызывает CLASS_REDIRECT("DirectionalLightStatic", "/Script/Engine.DirectionalLight")
3448 Вызывает CLASS_REDIRECT("DirectionalLightStationary", "/Script/Engine.DirectionalLight")
3449 Вызывает CLASS_REDIRECT("DynamicBlockingVolume", "/Script/Engine.BlockingVolume")
3450 Вызывает CLASS_REDIRECT("DynamicPhysicsVolume", "/Script/Engine.PhysicsVolume")
3451 Вызывает CLASS_REDIRECT("DynamicTriggerVolume", "/Script/Engine.TriggerVolume")
3454 Вызывает CLASS_REDIRECT("InterpActor", "/Script/Engine.StaticMeshActor")
3455 Вызывает CLASS_REDIRECT("K2Node_CallSuperFunction", "/Script/BlueprintGraph.K2Node_CallParentFunction")
3456 Вызывает CLASS_REDIRECT("MaterialSpriteComponent", "/Script/Engine.MaterialBillboardComponent")
3457 Вызывает CLASS_REDIRECT("MovementComp_Character", "/Script/Engine.CharacterMovementComponent")
3458 Вызывает CLASS_REDIRECT("MovementComp_Projectile", "/Script/Engine.ProjectileMovementComponent")
3459 Вызывает CLASS_REDIRECT("MovementComp_Rotating", "/Script/Engine.RotatingMovementComponent")
3460 Вызывает CLASS_REDIRECT("NavAreaDefault", "/Script/NavigationSystem.NavArea_Default")
3461 Вызывает CLASS_REDIRECT("NavAreaDefinition", "/Script/NavigationSystem.NavArea")
3462 Вызывает CLASS_REDIRECT("NavAreaNull", "/Script/NavigationSystem.NavArea_Null")
3463 Вызывает CLASS_REDIRECT("PhysicsActor", "/Script/Engine.StaticMeshActor")
3464 Вызывает CLASS_REDIRECT("PhysicsBSJointActor", "/Script/Engine.PhysicsConstraintActor")
3465 Вызывает CLASS_REDIRECT("PhysicsHingeActor", "/Script/Engine.PhysicsConstraintActor")
3466 Вызывает CLASS_REDIRECT("PhysicsPrismaticActor", "/Script/Engine.PhysicsConstraintActor")
3469 Вызывает CLASS_REDIRECT("PointLightMovable", "/Script/Engine.PointLight")
3470 Вызывает CLASS_REDIRECT("PointLightStatic", "/Script/Engine.PointLight")
3471 Вызывает CLASS_REDIRECT("PointLightStationary", "/Script/Engine.PointLight")
3472 Вызывает CLASS_REDIRECT("RB_BSJointSetup", "/Script/Engine.PhysicsConstraintTemplate")
3473 Вызывает CLASS_REDIRECT("RB_BodySetup", "/Script/Engine.BodySetup")
3474 Вызывает CLASS_REDIRECT("RB_ConstraintActor", "/Script/Engine.PhysicsConstraintActor")
3475 Вызывает CLASS_REDIRECT("RB_ConstraintComponent", "/Script/Engine.PhysicsConstraintComponent")
3476 Вызывает CLASS_REDIRECT("RB_ConstraintSetup", "/Script/Engine.PhysicsConstraintTemplate")
3477 Вызывает CLASS_REDIRECT("RB_Handle", "/Script/Engine.PhysicsHandleComponent")
3478 Вызывает CLASS_REDIRECT("RB_HingeSetup", "/Script/Engine.PhysicsConstraintTemplate")
3479 Вызывает CLASS_REDIRECT("RB_PrismaticSetup", "/Script/Engine.PhysicsConstraintTemplate")
3480 Вызывает CLASS_REDIRECT("RB_RadialForceComponent", "/Script/Engine.RadialForceComponent")
3481 Вызывает CLASS_REDIRECT("RB_SkelJointSetup", "/Script/Engine.PhysicsConstraintTemplate")
3482 Вызывает CLASS_REDIRECT("RB_Thruster", "/Script/Engine.PhysicsThruster")
3483 Вызывает CLASS_REDIRECT("RB_ThrusterComponent", "/Script/Engine.PhysicsThrusterComponent")
3484 Вызывает CLASS_REDIRECT("SensingComponent", "/Script/AIModule.PawnSensingComponent")
3485 Вызывает CLASS_REDIRECT("SingleAnimSkeletalActor", "/Script/Engine.SkeletalMeshActor")
3486 Вызывает CLASS_REDIRECT("SingleAnimSkeletalComponent", "/Script/Engine.SkeletalMeshComponent")
3487 Вызывает CLASS_REDIRECT("SkeletalMeshReplicatedComponent", "/Script/Engine.SkeletalMeshComponent")
3488 Вызывает CLASS_REDIRECT("SkeletalPhysicsActor", "/Script/Engine.SkeletalMeshActor")
3489 Вызывает CLASS_REDIRECT("SoundMode", "/Script/Engine.SoundMix")
3490 Вызывает CLASS_REDIRECT("SpotLightMovable", "/Script/Engine.SpotLight")
3491 Вызывает CLASS_REDIRECT("SpotLightStatic", "/Script/Engine.SpotLight")
3492 Вызывает CLASS_REDIRECT("SpotLightStationary", "/Script/Engine.SpotLight")
3493 Вызывает CLASS_REDIRECT("SpriteComponent", "/Script/Engine.BillboardComponent")
3494 Вызывает CLASS_REDIRECT("StaticMeshReplicatedComponent", "/Script/Engine.StaticMeshComponent")
3495 Вызывает CLASS_REDIRECT("VimBlueprint", "/Script/Engine.AnimBlueprint")
3496 Вызывает CLASS_REDIRECT("VimGeneratedClass", "/Script/Engine.AnimBlueprintGeneratedClass")
3497 Вызывает CLASS_REDIRECT("VimInstance", "/Script/Engine.AnimInstance")
3498 Вызывает CLASS_REDIRECT("WorldInfo", "/Script/Engine.WorldSettings")
3499 Вызывает CLASS_REDIRECT_INSTANCES("NavAreaMeta", "/Script/NavigationSystem.NavArea_Default")
3501 Вызывает STRUCT_REDIRECT("VimDebugData", "/Script/Engine.AnimBlueprintDebugData")
3503 Вызывает FUNCTION_REDIRECT("Actor.GetController", "Pawn.GetController")
3504 Вызывает FUNCTION_REDIRECT("Actor.GetTouchingActors", "Actor.GetOverlappingActors")
3505 Вызывает PROPERTY_REDIRECT("Actor.GetOverlappingActors.OutTouchingActors", "OverlappingActors")
3506 Вызывает FUNCTION_REDIRECT("Actor.GetTouchingComponents", "Actor.GetOverlappingComponents")
3507 Вызывает PROPERTY_REDIRECT("Actor.GetOverlappingComponents.TouchingComponents", "OverlappingComponents")
3508 Вызывает FUNCTION_REDIRECT("Actor.HasTag", "Actor.ActorHasTag")
3509 Вызывает FUNCTION_REDIRECT("Actor.ReceiveActorTouch", "Actor.ReceiveActorBeginOverlap")
3510 Вызывает PROPERTY_REDIRECT("Actor.ReceiveActorBeginOverlap.Other", "OtherActor")
3511 Вызывает FUNCTION_REDIRECT("Actor.ReceiveActorUntouch", "Actor.ReceiveActorEndOverlap")
3512 Вызывает PROPERTY_REDIRECT("Actor.ReceiveActorEndOverlap.Other", "OtherActor")
3513 Вызывает PROPERTY_REDIRECT("Actor.ReceiveHit.NormalForce", "NormalImpulse")
3514 Вызывает FUNCTION_REDIRECT("Actor.SetActorHidden", "Actor.SetActorHiddenInGame")
3515 Вызывает PROPERTY_REDIRECT("Actor.LifeSpan", "Actor.InitialLifeSpan")
3516 Вызывает PROPERTY_REDIRECT("Actor.OnActorTouch", "OnActorBeginOverlap")
3517 Вызывает PROPERTY_REDIRECT("Actor.OnActorUnTouch", "OnActorEndOverlap")
3519 Вызывает FUNCTION_REDIRECT("AnimInstance.GetSequencePlayerLength", "GetAnimAssetPlayerLength")
3520 Вызывает FUNCTION_REDIRECT("AnimInstance.GetSequencePlayerTimeFraction", "GetAnimAssetPlayerTimeFraction")
3521 Вызывает FUNCTION_REDIRECT("AnimInstance.GetSequencePlayerTimeFromEnd", "GetAnimAssetPlayerTimeFromEnd")
3522 Вызывает FUNCTION_REDIRECT("AnimInstance.GetSequencePlayerTimeFromEndFraction", "GetAnimAssetPlayerTimeFromEndFraction")
3523 Вызывает FUNCTION_REDIRECT("AnimInstance.KismetInitializeAnimation", "AnimInstance.BlueprintInitializeAnimation")
3524 Вызывает FUNCTION_REDIRECT("AnimInstance.KismetUpdateAnimation", "AnimInstance.BlueprintUpdateAnimation")
3525 Вызывает PROPERTY_REDIRECT("AnimInstance.GetAnimAssetPlayerLength.Sequence", "AnimAsset")
3526 Вызывает PROPERTY_REDIRECT("AnimInstance.GetAnimAssetPlayerTimeFraction.Sequence", "AnimAsset")
3527 Вызывает PROPERTY_REDIRECT("AnimInstance.GetAnimAssetPlayerTimeFromEnd.Sequence", "AnimAsset")
3528 Вызывает PROPERTY_REDIRECT("AnimInstance.GetAnimAssetPlayerTimeFromEndFraction.Sequence", "AnimAsset")
3529 Вызывает PROPERTY_REDIRECT("AnimInstance.VimVertexAnims", "AnimInstance.VertexAnims")
3531 Вызывает FUNCTION_REDIRECT("GameplayStatics.ClearSoundMode", "GameplayStatics.ClearSoundMixModifiers")
3532 Вызывает FUNCTION_REDIRECT("GameplayStatics.GetGameInfo", "GetGameMode")
3533 Вызывает FUNCTION_REDIRECT("GameplayStatics.GetGameReplicationInfo", "GetGameState")
3534 Вызывает FUNCTION_REDIRECT("GameplayStatics.GetPlayerCamera", "GameplayStatics.GetPlayerCameraManager")
3535 Вызывает FUNCTION_REDIRECT("GameplayStatics.K2_SetSoundMode", "GameplayStatics.SetBaseSoundMix")
3536 Вызывает FUNCTION_REDIRECT("GameplayStatics.PopSoundMixModifier.InSoundMode", "InSoundMixModifier")
3537 Вызывает FUNCTION_REDIRECT("GameplayStatics.PopSoundMode", "GameplayStatics.PopSoundMixModifier")
3538 Вызывает FUNCTION_REDIRECT("GameplayStatics.PushSoundMixModifier.InSoundMode", "InSoundMixModifier")
3539 Вызывает FUNCTION_REDIRECT("GameplayStatics.PushSoundMode", "GameplayStatics.PushSoundMixModifier")
3540 Вызывает FUNCTION_REDIRECT("GameplayStatics.SetBaseSoundMix.InSoundMode", "InSoundMix")
3541 Вызывает FUNCTION_REDIRECT("GameplayStatics.SetTimeDilation", "GameplayStatics.SetGlobalTimeDilation")
3543 Вызывает FUNCTION_REDIRECT("KismetMaterialLibrary.CreateMaterialInstanceDynamic", "KismetMaterialLibrary.CreateDynamicMaterialInstance")
3544 Вызывает FUNCTION_REDIRECT("KismetMaterialParameterCollectionLibrary.GetScalarParameterValue", "KismetMaterialLibrary.GetScalarParameterValue")
3545 Вызывает FUNCTION_REDIRECT("KismetMaterialParameterCollectionLibrary.GetVectorParameterValue", "KismetMaterialLibrary.GetVectorParameterValue")
3546 Вызывает FUNCTION_REDIRECT("KismetMaterialParameterCollectionLibrary.SetScalarParameterValue", "KismetMaterialLibrary.SetScalarParameterValue")
3547 Вызывает FUNCTION_REDIRECT("KismetMaterialParameterCollectionLibrary.SetVectorParameterValue", "KismetMaterialLibrary.SetVectorParameterValue")
3549 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.BreakTransform.Translation", "Location")
3550 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.Conv_VectorToTransform.InTranslation", "InLocation")
3551 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.FRand", "RandomFloat")
3552 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.FRandFromStream", "RandomFloatFromStream")
3553 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.FRandRange", "RandomFloatInRange")
3554 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.FRandRangeFromStream", "RandomFloatInRangeFromStream")
3555 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.InverseTransformPosition", "KismetMathLibrary.InverseTransformLocation")
3556 Вызывает PROPERTY_REDIRECT("KismetMathLibrary.InverseTransformLocation.Position", "Location")
3557 Вызывает PROPERTY_REDIRECT("KismetMathLibrary.MakeTransform.Translation", "Location")
3558 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.Rand", "RandomInteger")
3559 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RandBool", "RandomBool")
3560 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RandBoolFromStream", "RandomBoolFromStream")
3561 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RandFromStream", "RandomIntegerFromStream")
3562 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RandRange", "RandomIntegerInRange")
3563 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RandRangeFromStream", "RandomIntegerInRangeFromStream")
3564 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RotRand", "RandomRotator")
3565 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.RotRandFromStream", "RandomRotatorFromStream")
3566 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.TransformPosition", "KismetMathLibrary.TransformLocation")
3567 Вызывает PROPERTY_REDIRECT("KismetMathLibrary.TransformLocation.Position", "Location")
3568 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.VRand", "RandomUnitVector")
3569 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.VRandFromStream", "RandomUnitVectorFromStream")
3571 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.CapsuleTraceMultiForObjects.ObjectsToTrace", "ObjectTypes")
3572 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.CapsuleTraceSingleForObjects.ObjectsToTrace", "ObjectTypes")
3573 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.LineTraceMultiForObjects.ObjectsToTrace", "ObjectTypes")
3574 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.LineTraceSingleForObjects.ObjectsToTrace", "ObjectTypes")
3575 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.PrintKismetWarning", "PrintWarning")
3576 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.SphereTraceMultiForObjects.ObjectsToTrace", "ObjectTypes")
3577 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.SphereTraceSingleForObjects.ObjectsToTrace", "ObjectTypes")
3579 Вызывает FUNCTION_REDIRECT("AIController.ClearFocus", "AIController.K2_ClearFocus")
3580 Вызывает FUNCTION_REDIRECT("AIController.SetFocalPoint", "AIController.K2_SetFocalPoint")
3581 Вызывает FUNCTION_REDIRECT("AIController.SetFocus", "AIController.K2_SetFocus")
3582 Вызывает FUNCTION_REDIRECT("ArrowComponent.SetArrowColor_New", "ArrowComponent.SetArrowColor")
3583 Вызывает FUNCTION_REDIRECT("Character.Launch", "Character.LaunchCharacter")
3584 Вызывает FUNCTION_REDIRECT("Controller.K2_GetActorRotation", "Controller.GetControlRotation")
3585 Вызывает FUNCTION_REDIRECT("DecalActor.CreateMIDForDecal", "DecalActor.CreateDynamicMaterialInstance")
3586 Вызывает FUNCTION_REDIRECT("DecalComponent.CreateMIDForDecal", "DecalComponent.CreateDynamicMaterialInstance")
3587 Вызывает PROPERTY_REDIRECT("HUD.AddHitBox.InPos", "Position")
3588 Вызывает PROPERTY_REDIRECT("HUD.AddHitBox.InPriority", "Priority")
3589 Вызывает PROPERTY_REDIRECT("HUD.AddHitBox.InSize", "Size")
3590 Вызывает PROPERTY_REDIRECT("HUD.AddHitBox.bInConsumesInput", "bConsumesInput")
3591 Вызывает FUNCTION_REDIRECT("LevelScriptActor.BeginGame", "Actor.ReceiveBeginPlay")
3592 Вызывает FUNCTION_REDIRECT("LevelScriptActor.LoadStreamLevel", "GameplayStatics.LoadStreamLevel")
3593 Вызывает FUNCTION_REDIRECT("LevelScriptActor.OpenLevel", "GameplayStatics.OpenLevel")
3594 Вызывает FUNCTION_REDIRECT("LevelScriptActor.UnloadStreamLevel", "GameplayStatics.UnloadStreamLevel")
3595 Вызывает FUNCTION_REDIRECT("MovementComponent.ConstrainPositionToPlane", "MovementComponent.ConstrainLocationToPlane")
3596 Вызывает PROPERTY_REDIRECT("MovementComponent.ConstrainLocationToPlane.Position", "Location")
3597 Вызывает FUNCTION_REDIRECT("PlayerCameraManager.KismetUpdateCamera", "BlueprintUpdateCamera")
3598 Вызывает FUNCTION_REDIRECT("PlayerController.AddLookUpInput", "PlayerController.AddPitchInput")
3599 Вызывает FUNCTION_REDIRECT("PlayerController.AddTurnInput", "PlayerController.AddYawInput")
3600 Вызывает PROPERTY_REDIRECT("PlayerController.DeprojectMousePositionToWorld.Direction", "WorldDirection")
3601 Вызывает PROPERTY_REDIRECT("PlayerController.DeprojectMousePositionToWorld.WorldPosition", "WorldLocation")
3602 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.AddForceAtPosition", "PrimitiveComponent.AddForceAtLocation")
3603 Вызывает PROPERTY_REDIRECT("PrimitiveComponent.AddForceAtLocation.Position", "Location")
3604 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.AddImpulseAtPosition", "PrimitiveComponent.AddImpulseAtLocation")
3605 Вызывает PROPERTY_REDIRECT("PrimitiveComponent.AddImpulseAtLocation.Position", "Location")
3606 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.CreateAndSetMaterialInstanceDynamic", "PrimitiveComponent.CreateDynamicMaterialInstance")
3607 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.CreateAndSetMaterialInstanceDynamicFromMaterial", "PrimitiveComponent.CreateDynamicMaterialInstance")
3608 Вызывает PROPERTY_REDIRECT("PrimitiveComponent.CreateDynamicMaterialInstance.Parent", "SourceMaterial")
3609 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.GetRBAngularVelocity", "GetPhysicsAngularVelocity")
3610 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.GetRBLinearVelocity", "GetPhysicsLinearVelocity")
3611 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.GetTouchingActors", "PrimitiveComponent.GetOverlappingActors")
3612 Вызывает PROPERTY_REDIRECT("PrimitiveComponent.GetOverlappingActors.TouchingActors", "OverlappingActors")
3613 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.GetTouchingComponents", "PrimitiveComponent.GetOverlappingComponents")
3614 Вызывает PROPERTY_REDIRECT("PrimitiveComponent.GetOverlappingComponents.TouchingComponents", "OverlappingComponents")
3615 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.KismetTraceComponent", "PrimitiveComponent.K2_LineTraceComponent")
3616 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.SetAllRBLinearVelocity", "SetAllPhysicsLinearVelocity")
3617 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.SetMovementChannel", "PrimitiveComponent.SetCollisionObjectType")
3618 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.SetRBAngularVelocity", "SetPhysicsAngularVelocity")
3619 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.SetRBLinearVelocity", "SetPhysicsLinearVelocity")
3620 Вызывает FUNCTION_REDIRECT("ProjectileMovementComponent.StopMovement", "ProjectileMovementComponent.StopSimulating")
3621 Вызывает FUNCTION_REDIRECT("SceneComponent.GetComponentToWorld", "K2_GetComponentToWorld")
3622 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.GetPlayRate", "SkeletalMeshComponent.GetPlayRate")
3623 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.GetPosition", "SkeletalMeshComponent.GetPosition")
3624 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.IsPlaying", "SkeletalMeshComponent.IsPlaying")
3625 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.Play", "SkeletalMeshComponent.Play")
3626 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.SetAnim", "SkeletalMeshComponent.SetAnimation")
3627 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.SetPlayRate", "SkeletalMeshComponent.SetPlayRate")
3628 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.SetPosition", "SkeletalMeshComponent.SetPosition")
3629 Вызывает FUNCTION_REDIRECT("SingleAnimSkeletalComponent.Stop", "SkeletalMeshComponent.Stop")
3630 Вызывает FUNCTION_REDIRECT("SkinnedMeshComponent.MatchRefBone", "SkinnedMeshComponent.GetBoneIndex")
3632 Вызывает PROPERTY_REDIRECT("AnimNotifyEvent.Time", "AnimNotifyEvent.DisplayTime")
3633 Вызывает PROPERTY_REDIRECT("AnimSequence.BasePose", "AnimSequence.RetargetSource")
3634 Вызывает PROPERTY_REDIRECT("AudioComponent.PitchMultiplierMax", "AudioComponent.PitchModulationMax")
3635 Вызывает PROPERTY_REDIRECT("AudioComponent.PitchMultiplierMin", "AudioComponent.PitchModulationMin")
3636 Вызывает PROPERTY_REDIRECT("AudioComponent.VolumeMultiplierMax", "AudioComponent.VolumeModulationMax")
3637 Вызывает PROPERTY_REDIRECT("AudioComponent.VolumeMultiplierMin", "AudioComponent.VolumeModulationMin")
3638 Вызывает PROPERTY_REDIRECT("BodyInstance.MovementChannel", "BodyInstance.ObjectType")
3639 Вызывает PROPERTY_REDIRECT("BranchingPoint.Time", "BranchingPoint.DisplayTime")
3640 Вызывает PROPERTY_REDIRECT("CapsuleComponent.CapsuleHeight", "CapsuleComponent.CapsuleHalfHeight")
3641 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.AccelRate", "CharacterMovementComponent.MaxAcceleration")
3642 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.BrakingDeceleration", "CharacterMovementComponent.BrakingDecelerationWalking")
3643 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.CrouchHeight", "CharacterMovementComponent.CrouchedHalfHeight")
3644 Вызывает PROPERTY_REDIRECT("CollisionResponseContainer.Dynamic", "CollisionResponseContainer.WorldDynamic")
3645 Вызывает PROPERTY_REDIRECT("CollisionResponseContainer.RigidBody", "CollisionResponseContainer.PhysicsBody")
3646 Вызывает PROPERTY_REDIRECT("CollisionResponseContainer.Static", "CollisionResponseContainer.WorldStatic")
3647 Вызывает PROPERTY_REDIRECT("Controller.PlayerReplicationInfo", "Controller.PlayerState")
3648 Вызывает PROPERTY_REDIRECT("DefaultPawn.DefaultPawnMovement", "DefaultPawn.MovementComponent")
3649 Вызывает PROPERTY_REDIRECT("DirectionalLightComponent.MovableWholeSceneDynamicShadowRadius", "DirectionalLightComponent.DynamicShadowDistanceMovableLight")
3650 Вызывает PROPERTY_REDIRECT("DirectionalLightComponent.StationaryWholeSceneDynamicShadowRadius", "DirectionalLightComponent.DynamicShadowDistanceStationaryLight")
3651 Вызывает PROPERTY_REDIRECT("FloatingPawnMovement.AccelRate", "FloatingPawnMovement.Acceleration")
3652 Вызывает PROPERTY_REDIRECT("FloatingPawnMovement.DecelRate", "FloatingPawnMovement.Deceleration")
3653 Вызывает PROPERTY_REDIRECT("GameMode.GameReplicationInfoClass", "GameMode.GameStateClass")
3654 Вызывает PROPERTY_REDIRECT("GameMode.PlayerReplicationInfoClass", "GameMode.PlayerStateClass")
3655 Вызывает PROPERTY_REDIRECT("GameState.GameClass", "GameState.GameModeClass")
3656 Вызывает PROPERTY_REDIRECT("K2Node_TransitionRuleGetter.AssociatedSequencePlayerNode", "K2Node_TransitionRuleGetter.AssociatedAnimAssetPlayerNode")
3657 Вызывает PROPERTY_REDIRECT("LightComponent.InverseSquaredFalloff", "PointLightComponent.bUseInverseSquaredFalloff")
3658 Вызывает PROPERTY_REDIRECT("LightComponentBase.Brightness", "LightComponentBase.Intensity")
3659 Вызывает PROPERTY_REDIRECT("Material.RefractionBias", "Material.RefractionDepthBias")
3660 Вызывает PROPERTY_REDIRECT("MaterialEditorInstanceConstant.RefractionBias", "MaterialEditorInstanceConstant.RefractionDepthBias")
3661 Вызывает PROPERTY_REDIRECT("NavLinkProxy.NavLinks", "NavLinkProxy.PointLinks")
3662 Вызывает PROPERTY_REDIRECT("NavLinkProxy.NavSegmentLinks", "NavLinkProxy.SegmentLinks")
3663 Вызывает PROPERTY_REDIRECT("Pawn.ControllerClass", "Pawn.AIControllerClass")
3664 Вызывает PROPERTY_REDIRECT("Pawn.PlayerReplicationInfo", "Pawn.PlayerState")
3665 Вызывает PROPERTY_REDIRECT("PawnSensingComponent.SightCounterInterval", "PawnSensingComponent.SensingInterval")
3666 Вызывает PROPERTY_REDIRECT("PawnSensingComponent.bWantsSeePlayerNotify", "PawnSensingComponent.bSeePawns")
3667 Вызывает PROPERTY_REDIRECT("PlayerController.LookRightScale", "PlayerController.InputYawScale")
3668 Вызывает PROPERTY_REDIRECT("PlayerController.LookUpScale", "PlayerController.InputPitchScale")
3669 Вызывает PROPERTY_REDIRECT("PlayerController.InputYawScale", "PlayerController.InputYawScale_DEPRECATED")
3670 Вызывает PROPERTY_REDIRECT("PlayerController.InputPitchScale", "PlayerController.InputPitchScale_DEPRECATED")
3671 Вызывает PROPERTY_REDIRECT("PlayerController.InputRollScale", "PlayerController.InputRollScale_DEPRECATED")
3672 Вызывает PROPERTY_REDIRECT("PlayerController.PlayerCamera", "PlayerController.PlayerCameraManager")
3673 Вызывает PROPERTY_REDIRECT("PlayerController.PlayerCameraClass", "PlayerController.PlayerCameraManagerClass")
3674 Вызывает PROPERTY_REDIRECT("PointLightComponent.Radius", "PointLightComponent.AttenuationRadius")
3675 Вызывает PROPERTY_REDIRECT("PostProcessSettings.ExposureOffset", "PostProcessSettings.AutoExposureBias")
3676 Вызывает PROPERTY_REDIRECT("PostProcessSettings.EyeAdaptationHighPercent", "PostProcessSettings.AutoExposureHighPercent")
3677 Вызывает PROPERTY_REDIRECT("PostProcessSettings.EyeAdaptationLowPercent", "PostProcessSettings.AutoExposureLowPercent")
3678 Вызывает PROPERTY_REDIRECT("PostProcessSettings.EyeAdaptationMaxBrightness", "PostProcessSettings.AutoExposureMaxBrightness")
3679 Вызывает PROPERTY_REDIRECT("PostProcessSettings.EyeAdaptationMinBrightness", "PostProcessSettings.AutoExposureMinBrightness")
3680 Вызывает PROPERTY_REDIRECT("PostProcessSettings.EyeAdaptionSpeedDown", "PostProcessSettings.AutoExposureSpeedDown")
3681 Вызывает PROPERTY_REDIRECT("PostProcessSettings.EyeAdaptionSpeedUp", "PostProcessSettings.AutoExposureSpeedUp")
3682 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_ExposureOffset", "PostProcessSettings.bOverride_AutoExposureBias")
3683 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_EyeAdaptationHighPercent", "PostProcessSettings.bOverride_AutoExposureHighPercent")
3684 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_EyeAdaptationLowPercent", "PostProcessSettings.bOverride_AutoExposureLowPercent")
3685 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_EyeAdaptationMaxBrightness", "PostProcessSettings.bOverride_AutoExposureMaxBrightness")
3686 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_EyeAdaptationMinBrightness", "PostProcessSettings.bOverride_AutoExposureMinBrightness")
3687 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_EyeAdaptionSpeedDown", "PostProcessSettings.bOverride_AutoExposureSpeedDown")
3688 Вызывает PROPERTY_REDIRECT("PostProcessSettings.bOverride_EyeAdaptionSpeedUp", "PostProcessSettings.bOverride_AutoExposureSpeedUp")
3689 Вызывает PROPERTY_REDIRECT("SceneComponent.ModifyFrequency", "SceneComponent.Mobility")
3690 Вызывает PROPERTY_REDIRECT("SceneComponent.RelativeTranslation", "SceneComponent.RelativeLocation")
3691 Вызывает PROPERTY_REDIRECT("SceneComponent.bAbsoluteTranslation", "SceneComponent.bAbsoluteLocation")
3692 Вызывает PROPERTY_REDIRECT("SceneComponent.bComputeBoundsOnceDuringCook", "SceneComponent.bComputeBoundsOnceForGame")
3693 Вызывает PROPERTY_REDIRECT("SkeletalMeshComponent.AnimationBlueprint", "SkeletalMeshComponent.AnimBlueprintGeneratedClass")
3694 Вызывает PROPERTY_REDIRECT("SlateBrush.TextureName", "SlateBrush.ResourceName")
3695 Вызывает PROPERTY_REDIRECT("SlateBrush.TextureObject", "SlateBrush.ResourceObject")
3696 Вызывает PROPERTY_REDIRECT("WorldSettings.DefaultGameType", "WorldSettings.DefaultGameMode")
3698 Объявляет — FCoreRedirect& PointLightComponent = CLASS_REDIRECT("PointLightComponent", "/Script/Engine.PointLightComponent");
3699 Вызывает PointLightComponent.ValueChanges.Add(TEXT("PointLightComponent0"), TEXT("LightComponent0"))
3701 Объявляет — FCoreRedirect& DirectionalLightComponent = CLASS_REDIRECT("DirectionalLightComponent", "/Script/Engine.DirectionalLightComponent");
3702 Вызывает DirectionalLightComponent.ValueChanges.Add(TEXT("DirectionalLightComponent0"), TEXT("LightComponent0"))
3704 Объявляет — FCoreRedirect& SpotLightComponent = CLASS_REDIRECT("SpotLightComponent", "/Script/Engine.SpotLightComponent");
3705 Вызывает SpotLightComponent.ValueChanges.Add(TEXT("SpotLightComponent0"), TEXT("LightComponent0"))
3707 Объявляет — FCoreRedirect& ETransitionGetterType = ENUM_REDIRECT("ETransitionGetterType", "/Script/AnimGraph.ETransitionGetter");
3708 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_ArbitraryState_GetBlendWeight"), TEXT("ETransitionGetter::ArbitraryState_GetBlendWeight"))
3709 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_CurrentState_ElapsedTime"), TEXT("ETransitionGetter::CurrentState_ElapsedTime"))
3710 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_CurrentState_GetBlendWeight"), TEXT("ETransitionGetter::CurrentState_GetBlendWeight"))
3711 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_CurrentTransitionDuration"), TEXT("ETransitionGetter::CurrentTransitionDuration"))
3712 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_SequencePlayer_GetCurrentTime"), TEXT("ETransitionGetter::AnimationAsset_GetCurrentTime"))
3713 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_SequencePlayer_GetCurrentTimeFraction"), TEXT("ETransitionGetter::AnimationAsset_GetCurrentTimeFraction"))
3714 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_SequencePlayer_GetLength"), TEXT("ETransitionGetter::AnimationAsset_GetLength"))
3715 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_SequencePlayer_GetTimeFromEnd"), TEXT("ETransitionGetter::AnimationAsset_GetTimeFromEnd"))
3716 Вызывает ETransitionGetterType.ValueChanges.Add(TEXT("TGT_SequencePlayer_GetTimeFromEndFraction"), TEXT("ETransitionGetter::AnimationAsset_GetTimeFromEndFraction"))
3718 Объявляет — FCoreRedirect& EModifyFrequency = ENUM_REDIRECT("EModifyFrequency", "/Script/Engine.EComponentMobility");
3719 Вызывает EModifyFrequency.ValueChanges.Add(TEXT("MF_Dynamic"), TEXT("EComponentMobility::Movable"))
3720 Вызывает EModifyFrequency.ValueChanges.Add(TEXT("MF_OccasionallyModified"), TEXT("EComponentMobility::Stationary"))
3721 Вызывает EModifyFrequency.ValueChanges.Add(TEXT("MF_Static"), TEXT("EComponentMobility::Static"))
3723 Объявляет — FCoreRedirect& EAttachLocationType = ENUM_REDIRECT("EAttachLocationType", "/Script/Engine.EAttachLocation");
3724 Вызывает EAttachLocationType.ValueChanges.Add(TEXT("EAttachLocationType_AbsoluteWorld"), TEXT("EAttachLocation::KeepWorldPosition"))
3725 Вызывает EAttachLocationType.ValueChanges.Add(TEXT("EAttachLocationType_RelativeOffset"), TEXT("EAttachLocation::KeepRelativeOffset"))
3726 Вызывает EAttachLocationType.ValueChanges.Add(TEXT("EAttachLocationType_SnapTo"), TEXT("EAttachLocation::SnapToTarget"))
3728 Объявляет — FCoreRedirect& EAxis = ENUM_REDIRECT("EAxis", "/Script/CoreUObject.EAxis");
3729 Вызывает EAxis.ValueChanges.Add(TEXT("AXIS_BLANK"), TEXT("EAxis::None"))
3730 Вызывает EAxis.ValueChanges.Add(TEXT("AXIS_NONE"), TEXT("EAxis::None"))
3731 Вызывает EAxis.ValueChanges.Add(TEXT("AXIS_X"), TEXT("EAxis::X"))
3732 Вызывает EAxis.ValueChanges.Add(TEXT("AXIS_Y"), TEXT("EAxis::Y"))
3733 Вызывает EAxis.ValueChanges.Add(TEXT("AXIS_Z"), TEXT("EAxis::Z"))
3735 Объявляет — FCoreRedirect& EMaxConcurrentResolutionRule = ENUM_REDIRECT("EMaxConcurrentResolutionRule", "/Script/Engine.EMaxConcurrentResolutionRule");
3736 Вызывает EMaxConcurrentResolutionRule.ValueChanges.Add(TEXT("EMaxConcurrentResolutionRule::StopFarthest"), TEXT("EMaxConcurrentResolutionRule::StopFarthestThenPreventNew"))
3738 Объявляет — FCoreRedirect& EParticleEventType = ENUM_REDIRECT("EParticleEventType", "/Script/Engine.EParticleEventType");
3739 Вызывает EParticleEventType.ValueChanges.Add(TEXT("EPET_Kismet"), TEXT("EPET_Blueprint"))
3741 Объявляет — FCoreRedirect& ETranslucencyLightingMode = ENUM_REDIRECT("ETranslucencyLightingMode", "/Script/Engine.ETranslucencyLightingMode");
3742 Вызывает ETranslucencyLightingMode.ValueChanges.Add(TEXT("TLM_PerPixel"), TEXT("TLM_VolumetricDirectional"))
3743 Вызывает ETranslucencyLightingMode.ValueChanges.Add(TEXT("TLM_PerPixelNonDirectional"), TEXT("TLM_VolumetricNonDirectional"))
```

<a id="sym-1242843"></a>

## RegisterNativeRedirects46

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3746 · function

```
void RegisterNativeRedirects46(TArray<FCoreRedirect> & Redirects)
```

AST · строки 3746–3997

```
3750 Вызывает CLASS_REDIRECT("K2Node_CastToInterface", "/Script/BlueprintGraph.K2Node_DynamicCast")
3751 Вызывает CLASS_REDIRECT("K2Node_MathExpression", "/Script/BlueprintGraph.K2Node_MathExpression")
3752 Вызывает CLASS_REDIRECT("EmitterSpawnable", "/Script/Engine.Emitter")
3753 Вызывает CLASS_REDIRECT("SlateWidgetStyleAsset", "/Script/SlateCore.SlateWidgetStyleAsset")
3754 Вызывает CLASS_REDIRECT("SlateWidgetStyleContainerBase", "/Script/SlateCore.SlateWidgetStyleContainerBase")
3755 Вызывает CLASS_REDIRECT("SmartNavLinkComponent", "/Script/NavigationSystem.NavLinkCustomComponent")
3756 Вызывает CLASS_REDIRECT("WidgetBlueprint", "/Script/UMGEditor.WidgetBlueprint")
3758 Вызывает PROPERTY_REDIRECT("AnimNotify.Received_Notify.AnimSeq", "Animation")
3759 Вызывает PROPERTY_REDIRECT("AnimNotifyState.Received_NotifyBegin.AnimSeq", "Animation")
3760 Вызывает PROPERTY_REDIRECT("AnimNotifyState.Received_NotifyEnd.AnimSeq", "Animation")
3761 Вызывает PROPERTY_REDIRECT("AnimNotifyState.Received_NotifyTick.AnimSeq", "Animation")
3762 Вызывает FUNCTION_REDIRECT("Character.IsJumping", "Character.IsJumpProvidingForce")
3763 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.AddImpulse.InMomentum", "Impulse")
3764 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.AddImpulse.bMassIndependent", "bVelocityChange")
3765 Вызывает FUNCTION_REDIRECT("CharacterMovementComponent.AddMomentum", "CharacterMovementComponent.AddImpulse")
3766 Вызывает FUNCTION_REDIRECT("Controller.GetControlledPawn", "Controller.K2_GetPawn")
3767 Вызывает FUNCTION_REDIRECT("DefaultPawn.LookUp", "Pawn.AddControllerPitchInput")
3768 Вызывает FUNCTION_REDIRECT("DefaultPawn.Turn", "Pawn.AddControllerYawInput")
3769 Вызывает FUNCTION_REDIRECT("KismetSystemLibrary.EXPERIMENTAL_ShowGameCenterLeaderboard", "KismetSystemLibrary.ShowPlatformSpecificLeaderboardScreen")
3770 Вызывает FUNCTION_REDIRECT("MovementComponent.GetMaxSpeedModifier", "MovementComponent.K2_GetMaxSpeedModifier")
3771 Вызывает FUNCTION_REDIRECT("MovementComponent.GetModifiedMaxSpeed", "MovementComponent.K2_GetModifiedMaxSpeed")
3772 Вызывает FUNCTION_REDIRECT("Pawn.AddLookUpInput", "Pawn.AddControllerPitchInput")
3773 Вызывает FUNCTION_REDIRECT("Pawn.AddPitchInput", "Pawn.AddControllerPitchInput")
3774 Вызывает FUNCTION_REDIRECT("Pawn.AddRollInput", "Pawn.AddControllerRollInput")
3775 Вызывает FUNCTION_REDIRECT("Pawn.AddTurnInput", "Pawn.AddControllerYawInput")
3776 Вызывает FUNCTION_REDIRECT("Pawn.AddYawInput", "Pawn.AddControllerYawInput")
3777 Вызывает FUNCTION_REDIRECT("PawnMovementComponent.StopActiveMovement", "NavMovementComponent.StopActiveMovement")
3778 Вызывает FUNCTION_REDIRECT("PointLightComponent.SetRadius", "PointLightComponent.SetAttenuationRadius")
3779 Вызывает FUNCTION_REDIRECT("SkeletalMeshComponent.SetAnimBlueprint", "SkeletalMeshComponent.SetAnimInstanceClass")
3780 Вызывает FUNCTION_REDIRECT("SkeletalMeshComponent.SetAnimClass", "SkeletalMeshComponent.SetAnimInstanceClass")
3781 Вызывает PROPERTY_REDIRECT("SkeletalMeshComponent.SetAnimInstanceClass.NewBlueprint", "NewClass")
3783 Вызывает PROPERTY_REDIRECT("StringClassReference.ClassName", "StringClassReference.AssetLongPathname")
3784 Вызывает PROPERTY_REDIRECT("Material.LightingModel", "Material.ShadingModel")
3785 Вызывает PROPERTY_REDIRECT("MaterialInstanceBasePropertyOverrides.LightingModel", "MaterialInstanceBasePropertyOverrides.ShadingModel")
3786 Вызывает PROPERTY_REDIRECT("MaterialInstanceBasePropertyOverrides.bOverride_LightingModel", "MaterialInstanceBasePropertyOverrides.bOverride_ShadingModel")
3787 Вызывает PROPERTY_REDIRECT("PassiveSoundMixModifier.VolumeThreshold", "PassiveSoundMixModifier.MinVolumeThreshold")
3788 Вызывает PROPERTY_REDIRECT("PrimitiveComponent.CanBeCharacterBase", "PrimitiveComponent.CanCharacterStepUpOn")
3789 Вызывает PROPERTY_REDIRECT("SkeletalMeshLODInfo.DisplayFactor", "SkeletalMeshLODInfo.ScreenSize")
3790 Вызывает PROPERTY_REDIRECT("SplineMeshComponent.SplineXDir", "SplineMeshComponent.SplineUpDir")
3791 Вызывает PROPERTY_REDIRECT("TextureFactory.LightingModel", "TextureFactory.ShadingModel")
3793 Объявляет — FCoreRedirect& EKinematicBonesUpdateToPhysics = ENUM_REDIRECT("EKinematicBonesUpdateToPhysics", "/Script/Engine.EKinematicBonesUpdateToPhysics");
3794 Вызывает EKinematicBonesUpdateToPhysics.ValueChanges.Add(TEXT("EKinematicBonesUpdateToPhysics::SkipFixedAndSimulatingBones"), TEXT("EKinematicBonesUpdateToPhysics::SkipAllBones"))
3796 Объявляет — FCoreRedirect& EMaterialLightingModel = ENUM_REDIRECT("EMaterialLightingModel", "/Script/Engine.EMaterialShadingModel");
3797 Вызывает EMaterialLightingModel.ValueChanges.Add(TEXT("MLM_DefaultLit"), TEXT("MSM_DefaultLit"))
3798 Вызывает EMaterialLightingModel.ValueChanges.Add(TEXT("MLM_PreintegratedSkin"), TEXT("MSM_PreintegratedSkin"))
3799 Вызывает EMaterialLightingModel.ValueChanges.Add(TEXT("MLM_Subsurface"), TEXT("MSM_Subsurface"))
3800 Вызывает EMaterialLightingModel.ValueChanges.Add(TEXT("MLM_Unlit"), TEXT("MSM_Unlit"))
3802 Объявляет — FCoreRedirect& ESmartNavLinkDir = ENUM_REDIRECT("ESmartNavLinkDir", "/Script/Engine.ENavLinkDirection");
3803 Вызывает ESmartNavLinkDir.ValueChanges.Add(TEXT("ESmartNavLinkDir::BothWays"), TEXT("ENavLinkDirection::BothWays"))
3804 Вызывает ESmartNavLinkDir.ValueChanges.Add(TEXT("ESmartNavLinkDir::OneWay"), TEXT("ENavLinkDirection::LeftToRight"))
3808 Вызывает CLASS_REDIRECT("AIController", "/Script/AIModule.AIController")
3809 Вызывает CLASS_REDIRECT("AIResourceInterface", "/Script/AIModule.AIResourceInterface")
3810 Вызывает CLASS_REDIRECT("AISystem", "/Script/AIModule.AISystem")
3811 Вызывает CLASS_REDIRECT("BTAuxiliaryNode", "/Script/AIModule.BTAuxiliaryNode")
3812 Вызывает CLASS_REDIRECT("BTCompositeNode", "/Script/AIModule.BTCompositeNode")
3813 Вызывает CLASS_REDIRECT("BTComposite_Selector", "/Script/AIModule.BTComposite_Selector")
3814 Вызывает CLASS_REDIRECT("BTComposite_Sequence", "/Script/AIModule.BTComposite_Sequence")
3815 Вызывает CLASS_REDIRECT("BTComposite_SimpleParallel", "/Script/AIModule.BTComposite_SimpleParallel")
3816 Вызывает CLASS_REDIRECT("BTDecorator", "/Script/AIModule.BTDecorator")
3817 Вызывает CLASS_REDIRECT("BTDecorator_Blackboard", "/Script/AIModule.BTDecorator_Blackboard")
3818 Вызывает CLASS_REDIRECT("BTDecorator_BlackboardBase", "/Script/AIModule.BTDecorator_BlackboardBase")
3819 Вызывает CLASS_REDIRECT("BTDecorator_BlueprintBase", "/Script/AIModule.BTDecorator_BlueprintBase")
3820 Вызывает CLASS_REDIRECT("BTDecorator_CompareBBEntries", "/Script/AIModule.BTDecorator_CompareBBEntries")
3821 Вызывает CLASS_REDIRECT("BTDecorator_ConeCheck", "/Script/AIModule.BTDecorator_ConeCheck")
3822 Вызывает CLASS_REDIRECT("BTDecorator_Cooldown", "/Script/AIModule.BTDecorator_Cooldown")
3823 Вызывает CLASS_REDIRECT("BTDecorator_DoesPathExist", "/Script/AIModule.BTDecorator_DoesPathExist")
3824 Вызывает CLASS_REDIRECT("BTDecorator_ForceSuccess", "/Script/AIModule.BTDecorator_ForceSuccess")
3825 Вызывает CLASS_REDIRECT("BTDecorator_KeepInCone", "/Script/AIModule.BTDecorator_KeepInCone")
3826 Вызывает CLASS_REDIRECT("BTDecorator_Loop", "/Script/AIModule.BTDecorator_Loop")
3827 Вызывает CLASS_REDIRECT("BTDecorator_Optional", "/Script/AIModule.BTDecorator_ForceSuccess")
3828 Вызывает CLASS_REDIRECT("BTDecorator_ReachedMoveGoal", "/Script/AIModule.BTDecorator_ReachedMoveGoal")
3829 Вызывает CLASS_REDIRECT("BTDecorator_TimeLimit", "/Script/AIModule.BTDecorator_TimeLimit")
3830 Вызывает CLASS_REDIRECT("BTFunctionLibrary", "/Script/AIModule.BTFunctionLibrary")
3831 Вызывает CLASS_REDIRECT("BTNode", "/Script/AIModule.BTNode")
3832 Вызывает CLASS_REDIRECT("BTService", "/Script/AIModule.BTService")
3833 Вызывает CLASS_REDIRECT("BTService_BlackboardBase", "/Script/AIModule.BTService_BlackboardBase")
3834 Вызывает CLASS_REDIRECT("BTService_BlueprintBase", "/Script/AIModule.BTService_BlueprintBase")
3835 Вызывает CLASS_REDIRECT("BTService_DefaultFocus", "/Script/AIModule.BTService_DefaultFocus")
3836 Вызывает CLASS_REDIRECT("BTTaskNode", "/Script/AIModule.BTTaskNode")
3837 Вызывает CLASS_REDIRECT("BTTask_BlackboardBase", "/Script/AIModule.BTTask_BlackboardBase")
3838 Вызывает CLASS_REDIRECT("BTTask_BlueprintBase", "/Script/AIModule.BTTask_BlueprintBase")
3839 Вызывает CLASS_REDIRECT("BTTask_MakeNoise", "/Script/AIModule.BTTask_MakeNoise")
3840 Вызывает CLASS_REDIRECT("BTTask_MoveDirectlyToward", "/Script/AIModule.BTTask_MoveDirectlyToward")
3841 Вызывает CLASS_REDIRECT("BTTask_MoveTo", "/Script/AIModule.BTTask_MoveTo")
3842 Вызывает CLASS_REDIRECT("BTTask_PlaySound", "/Script/AIModule.BTTask_PlaySound")
3843 Вызывает CLASS_REDIRECT("BTTask_RunBehavior", "/Script/AIModule.BTTask_RunBehavior")
3844 Вызывает CLASS_REDIRECT("BTTask_RunEQSQuery", "/Script/AIModule.BTTask_RunEQSQuery")
3845 Вызывает CLASS_REDIRECT("BTTask_Wait", "/Script/AIModule.BTTask_Wait")
3846 Вызывает CLASS_REDIRECT("BehaviorTree", "/Script/AIModule.BehaviorTree")
3847 Вызывает CLASS_REDIRECT("BehaviorTreeComponent", "/Script/AIModule.BehaviorTreeComponent")
3848 Вызывает CLASS_REDIRECT("BehaviorTreeManager", "/Script/AIModule.BehaviorTreeManager")
3849 Вызывает CLASS_REDIRECT("BehaviorTreeTypes", "/Script/AIModule.BehaviorTreeTypes")
3850 Вызывает CLASS_REDIRECT("BlackboardComponent", "/Script/AIModule.BlackboardComponent")
3851 Вызывает CLASS_REDIRECT("BlackboardData", "/Script/AIModule.BlackboardData")
3852 Вызывает CLASS_REDIRECT("BlackboardKeyType", "/Script/AIModule.BlackboardKeyType")
3853 Вызывает CLASS_REDIRECT("BlackboardKeyType_Bool", "/Script/AIModule.BlackboardKeyType_Bool")
3854 Вызывает CLASS_REDIRECT("BlackboardKeyType_Class", "/Script/AIModule.BlackboardKeyType_Class")
3855 Вызывает CLASS_REDIRECT("BlackboardKeyType_Enum", "/Script/AIModule.BlackboardKeyType_Enum")
3856 Вызывает CLASS_REDIRECT("BlackboardKeyType_Float", "/Script/AIModule.BlackboardKeyType_Float")
3857 Вызывает CLASS_REDIRECT("BlackboardKeyType_Int", "/Script/AIModule.BlackboardKeyType_Int")
3858 Вызывает CLASS_REDIRECT("BlackboardKeyType_Name", "/Script/AIModule.BlackboardKeyType_Name")
3859 Вызывает CLASS_REDIRECT("BlackboardKeyType_NativeEnum", "/Script/AIModule.BlackboardKeyType_NativeEnum")
3860 Вызывает CLASS_REDIRECT("BlackboardKeyType_Object", "/Script/AIModule.BlackboardKeyType_Object")
3861 Вызывает CLASS_REDIRECT("BlackboardKeyType_String", "/Script/AIModule.BlackboardKeyType_String")
3862 Вызывает CLASS_REDIRECT("BlackboardKeyType_Vector", "/Script/AIModule.BlackboardKeyType_Vector")
3863 Вызывает CLASS_REDIRECT("BrainComponent", "/Script/AIModule.BrainComponent")
3864 Вызывает CLASS_REDIRECT("CrowdAgentInterface", "/Script/AIModule.CrowdAgentInterface")
3865 Вызывает CLASS_REDIRECT("CrowdFollowingComponent", "/Script/AIModule.CrowdFollowingComponent")
3866 Вызывает CLASS_REDIRECT("CrowdManager", "/Script/AIModule.CrowdManager")
3867 Вызывает CLASS_REDIRECT("EQSQueryResultSourceInterface", "/Script/AIModule.EQSQueryResultSourceInterface")
3868 Вызывает CLASS_REDIRECT("EQSRenderingComponent", "/Script/AIModule.EQSRenderingComponent")
3869 Вызывает CLASS_REDIRECT("EQSTestingPawn", "/Script/AIModule.EQSTestingPawn")
3870 Вызывает CLASS_REDIRECT("EnvQuery", "/Script/AIModule.EnvQuery")
3871 Вызывает CLASS_REDIRECT("EnvQueryContext", "/Script/AIModule.EnvQueryContext")
3872 Вызывает CLASS_REDIRECT("EnvQueryContext_BlueprintBase", "/Script/AIModule.EnvQueryContext_BlueprintBase")
3873 Вызывает CLASS_REDIRECT("EnvQueryContext_Item", "/Script/AIModule.EnvQueryContext_Item")
3874 Вызывает CLASS_REDIRECT("EnvQueryContext_Querier", "/Script/AIModule.EnvQueryContext_Querier")
3875 Вызывает CLASS_REDIRECT("EnvQueryGenerator", "/Script/AIModule.EnvQueryGenerator")
3876 Вызывает CLASS_REDIRECT("EnvQueryGenerator_Composite", "/Script/AIModule.EnvQueryGenerator_Composite")
3877 Вызывает CLASS_REDIRECT("EnvQueryGenerator_OnCircle", "/Script/AIModule.EnvQueryGenerator_OnCircle")
3878 Вызывает CLASS_REDIRECT("EnvQueryGenerator_PathingGrid", "/Script/AIModule.EnvQueryGenerator_PathingGrid")
3879 Вызывает CLASS_REDIRECT("EnvQueryGenerator_ProjectedPoints", "/Script/AIModule.EnvQueryGenerator_ProjectedPoints")
3880 Вызывает CLASS_REDIRECT("EnvQueryGenerator_SimpleGrid", "/Script/AIModule.EnvQueryGenerator_SimpleGrid")
3881 Вызывает CLASS_REDIRECT("EnvQueryItemType", "/Script/AIModule.EnvQueryItemType")
3882 Вызывает CLASS_REDIRECT("EnvQueryItemType_Actor", "/Script/AIModule.EnvQueryItemType_Actor")
3883 Вызывает CLASS_REDIRECT("EnvQueryItemType_ActorBase", "/Script/AIModule.EnvQueryItemType_ActorBase")
3884 Вызывает CLASS_REDIRECT("EnvQueryItemType_Direction", "/Script/AIModule.EnvQueryItemType_Direction")
3885 Вызывает CLASS_REDIRECT("EnvQueryItemType_Point", "/Script/AIModule.EnvQueryItemType_Point")
3886 Вызывает CLASS_REDIRECT("EnvQueryItemType_VectorBase", "/Script/AIModule.EnvQueryItemType_VectorBase")
3887 Вызывает CLASS_REDIRECT("EnvQueryManager", "/Script/AIModule.EnvQueryManager")
3888 Вызывает CLASS_REDIRECT("EnvQueryOption", "/Script/AIModule.EnvQueryOption")
3889 Вызывает CLASS_REDIRECT("EnvQueryTest", "/Script/AIModule.EnvQueryTest")
3890 Вызывает CLASS_REDIRECT("EnvQueryTest_Distance", "/Script/AIModule.EnvQueryTest_Distance")
3891 Вызывает CLASS_REDIRECT("EnvQueryTest_Dot", "/Script/AIModule.EnvQueryTest_Dot")
3892 Вызывает CLASS_REDIRECT("EnvQueryTest_Pathfinding", "/Script/AIModule.EnvQueryTest_Pathfinding")
3893 Вызывает CLASS_REDIRECT("EnvQueryTest_Trace", "/Script/AIModule.EnvQueryTest_Trace")
3894 Вызывает CLASS_REDIRECT("EnvQueryTypes", "/Script/AIModule.EnvQueryTypes")
3895 Вызывает CLASS_REDIRECT("KismetAIAsyncTaskProxy", "/Script/AIModule.AIAsyncTaskBlueprintProxy")
3896 Вызывает CLASS_REDIRECT("KismetAIHelperLibrary", "/Script/AIModule.AIBlueprintHelperLibrary")
3897 Вызывает CLASS_REDIRECT("PathFollowingComponent", "/Script/AIModule.PathFollowingComponent")
3898 Вызывает CLASS_REDIRECT("PawnSensingComponent", "/Script/AIModule.PawnSensingComponent")
3900 Вызывает STRUCT_REDIRECT("SReply", "/Script/UMG.EventReply")
3902 Вызывает PROPERTY_REDIRECT("Actor.AddTickPrerequisiteActor.DependentActor", "PrerequisiteActor")
3903 Вызывает FUNCTION_REDIRECT("Actor.AttachRootComponentTo", "Actor.K2_AttachRootComponentTo")
3904 Вызывает FUNCTION_REDIRECT("Actor.AttachRootComponentToActor", "Actor.K2_AttachRootComponentToActor")
3905 Вызывает FUNCTION_REDIRECT("Actor.SetTickPrerequisite", "Actor.AddTickPrerequisiteActor")
3906 Вызывает PROPERTY_REDIRECT("BTTask_MoveDirectlyToward.bForceMoveToLocation", "bDisablePathUpdateOnGoalLocationChange")
3907 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.DrawDebugPlane.Loc", "Location")
3908 Вызывает PROPERTY_REDIRECT("KismetSystemLibrary.DrawDebugPlane.P", "PlaneCoordinates")
3909 Вызывает FUNCTION_REDIRECT("KismetSystemLibrary.EXPERIMENTAL_CloseAdBanner", "KismetSystemLibrary.ForceCloseAdBanner")
3910 Вызывает FUNCTION_REDIRECT("KismetSystemLibrary.EXPERIMENTAL_HideAdBanner", "KismetSystemLibrary.HideAdBanner")
3911 Вызывает FUNCTION_REDIRECT("KismetSystemLibrary.EXPERIMENTAL_ShowAdBanner", "KismetSystemLibrary.ShowAdBanner")
3912 Вызывает FUNCTION_REDIRECT("LightComponent.SetBrightness", "LightComponent.SetIntensity")
3913 Вызывает FUNCTION_REDIRECT("NavigationPath.GetPathLenght", "NavigationPath.GetPathLength")
3914 Вызывает FUNCTION_REDIRECT("Pawn.GetMovementInputVector", "Pawn.K2_GetMovementInputVector")
3915 Вызывает FUNCTION_REDIRECT("PawnMovementComponent.GetInputVector", "PawnMovementComponent.GetPendingInputVector")
3916 Вызывает FUNCTION_REDIRECT("SceneComponent.AttachTo", "SceneComponent.K2_AttachTo")
3917 Вызывает FUNCTION_REDIRECT("SkyLightComponent.SetBrightness", "SkyLightComponent.SetIntensity")
3921 Вызывает CLASS_REDIRECT("ControlPointMeshComponent", "/Script/Landscape.ControlPointMeshComponent")
3922 Вызывает CLASS_REDIRECT("Landscape", "/Script/Landscape.Landscape")
3923 Вызывает CLASS_REDIRECT("LandscapeComponent", "/Script/Landscape.LandscapeComponent")
3924 Вызывает CLASS_REDIRECT("LandscapeGizmoActiveActor", "/Script/Landscape.LandscapeGizmoActiveActor")
3925 Вызывает CLASS_REDIRECT("LandscapeGizmoActor", "/Script/Landscape.LandscapeGizmoActor")
3926 Вызывает CLASS_REDIRECT("LandscapeGizmoRenderComponent", "/Script/Landscape.LandscapeGizmoRenderComponent")
3927 Вызывает CLASS_REDIRECT("LandscapeHeightfieldCollisionComponent", "/Script/Landscape.LandscapeHeightfieldCollisionComponent")
3928 Вызывает CLASS_REDIRECT("LandscapeInfo", "/Script/Landscape.LandscapeInfo")
3929 Вызывает CLASS_REDIRECT("LandscapeInfoMap", "/Script/Landscape.LandscapeInfoMap")
3930 Вызывает CLASS_REDIRECT("LandscapeLayerInfoObject", "/Script/Landscape.LandscapeLayerInfoObject")
3931 Вызывает CLASS_REDIRECT("LandscapeMaterialInstanceConstant", "/Script/Landscape.LandscapeMaterialInstanceConstant")
3932 Вызывает CLASS_REDIRECT("LandscapeMeshCollisionComponent", "/Script/Landscape.LandscapeMeshCollisionComponent")
3933 Вызывает CLASS_REDIRECT("LandscapeProxy", "/Script/Landscape.LandscapeProxy")
3934 Вызывает CLASS_REDIRECT("LandscapeSplineControlPoint", "/Script/Landscape.LandscapeSplineControlPoint")
3935 Вызывает CLASS_REDIRECT("LandscapeSplineSegment", "/Script/Landscape.LandscapeSplineSegment")
3936 Вызывает CLASS_REDIRECT("LandscapeSplinesComponent", "/Script/Landscape.LandscapeSplinesComponent")
3937 Вызывает CLASS_REDIRECT("MaterialExpressionLandscapeLayerBlend", "/Script/Landscape.MaterialExpressionLandscapeLayerBlend")
3938 Вызывает CLASS_REDIRECT("MaterialExpressionLandscapeLayerCoords", "/Script/Landscape.MaterialExpressionLandscapeLayerCoords")
3939 Вызывает CLASS_REDIRECT("MaterialExpressionLandscapeLayerSwitch", "/Script/Landscape.MaterialExpressionLandscapeLayerSwitch")
3940 Вызывает CLASS_REDIRECT("MaterialExpressionLandscapeLayerWeight", "/Script/Landscape.MaterialExpressionLandscapeLayerWeight")
3941 Вызывает CLASS_REDIRECT("MaterialExpressionLandscapeVisibilityMask", "/Script/Landscape.MaterialExpressionLandscapeVisibilityMask")
3942 Вызывает CLASS_REDIRECT("MaterialExpressionTerrainLayerCoords", "/Script/Landscape.MaterialExpressionLandscapeLayerCoords")
3943 Вызывает CLASS_REDIRECT("MaterialExpressionTerrainLayerSwitch", "/Script/Landscape.MaterialExpressionLandscapeLayerSwitch")
3944 Вызывает CLASS_REDIRECT("MaterialExpressionTerrainLayerWeight", "/Script/Landscape.MaterialExpressionLandscapeLayerWeight")
3945 Вызывает CLASS_REDIRECT("ReverbVolume", "/Script/Engine.AudioVolume")
3946 Вызывает CLASS_REDIRECT("ReverbVolumeToggleable", "/Script/Engine.AudioVolume")
3948 Вызывает STRUCT_REDIRECT("KeyboardEvent", "/Script/SlateCore.KeyEvent")
3949 Вызывает STRUCT_REDIRECT("KeyboardFocusEvent", "/Script/SlateCore.FocusEvent")
3951 Вызывает FUNCTION_REDIRECT("Actor.AddActorLocalOffset", "Actor.K2_AddActorLocalOffset")
3952 Вызывает FUNCTION_REDIRECT("Actor.AddActorLocalRotation", "Actor.K2_AddActorLocalRotation")
3953 Вызывает FUNCTION_REDIRECT("Actor.AddActorLocalTransform", "Actor.K2_AddActorLocalTransform")
3954 Вызывает FUNCTION_REDIRECT("Actor.AddActorLocalTranslation", "Actor.K2_AddActorLocalOffset")
3955 Вызывает PROPERTY_REDIRECT("Actor.K2_AddActorLocalOffset.DeltaTranslation", "DeltaLocation")
3956 Вызывает FUNCTION_REDIRECT("Actor.AddActorWorldOffset", "Actor.K2_AddActorWorldOffset")
3957 Вызывает FUNCTION_REDIRECT("Actor.AddActorWorldRotation", "Actor.K2_AddActorWorldRotation")
3958 Вызывает FUNCTION_REDIRECT("Actor.AddActorWorldTransform", "Actor.K2_AddActorWorldTransform")
3959 Вызывает FUNCTION_REDIRECT("Actor.SetActorLocation", "Actor.K2_SetActorLocation")
3960 Вызывает FUNCTION_REDIRECT("Actor.SetActorLocationAndRotation", "Actor.K2_SetActorLocationAndRotation")
3961 Вызывает FUNCTION_REDIRECT("Actor.SetActorRelativeLocation", "Actor.K2_SetActorRelativeLocation")
3962 Вызывает PROPERTY_REDIRECT("Actor.K2_SetActorRelativeLocation.NewRelativeTranslation", "NewRelativeLocation")
3963 Вызывает FUNCTION_REDIRECT("Actor.SetActorRelativeRotation", "Actor.K2_SetActorRelativeRotation")
3964 Вызывает FUNCTION_REDIRECT("Actor.SetActorRelativeTransform", "Actor.K2_SetActorRelativeTransform")
3965 Вызывает FUNCTION_REDIRECT("Actor.SetActorRelativeTranslation", "Actor.K2_SetActorRelativeLocation")
3966 Вызывает FUNCTION_REDIRECT("Actor.SetActorTransform", "Actor.K2_SetActorTransform")
3967 Вызывает FUNCTION_REDIRECT("BTFunctionLibrary.GetBlackboard", "BTFunctionLibrary.GetOwnersBlackboard")
3968 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.NearlyEqual_RotatorRotator", "EqualEqual_RotatorRotator")
3969 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.NearlyEqual_VectorVector", "EqualEqual_VectorVector")
3970 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.ProjectOnTo", "ProjectVectorOnToVector")
3971 Вызывает PROPERTY_REDIRECT("KismetMathLibrary.ProjectVectorOnToVector.X", "V")
3972 Вызывает PROPERTY_REDIRECT("KismetMathLibrary.ProjectVectorOnToVector.Y", "Target")
3973 Вызывает PROPERTY_REDIRECT("LightComponent.SetIntensity.NewBrightness", "NewIntensity")
3974 Вызывает FUNCTION_REDIRECT("SceneComponent.AddLocalOffset", "SceneComponent.K2_AddLocalOffset")
3975 Вызывает FUNCTION_REDIRECT("SceneComponent.AddLocalRotation", "SceneComponent.K2_AddLocalRotation")
3976 Вызывает FUNCTION_REDIRECT("SceneComponent.AddLocalTransform", "SceneComponent.K2_AddLocalTransform")
3977 Вызывает FUNCTION_REDIRECT("SceneComponent.AddLocalTranslation", "SceneComponent.K2_AddLocalOffset")
3978 Вызывает PROPERTY_REDIRECT("SceneComponent.K2_AddLocalOffset.DeltaTranslation", "DeltaLocation")
3979 Вызывает FUNCTION_REDIRECT("SceneComponent.AddRelativeLocation", "SceneComponent.K2_AddRelativeLocation")
3980 Вызывает PROPERTY_REDIRECT("SceneComponent.K2_AddRelativeLocation.DeltaTranslation", "DeltaLocation")
3981 Вызывает FUNCTION_REDIRECT("SceneComponent.AddRelativeRotation", "SceneComponent.K2_AddRelativeRotation")
3982 Вызывает FUNCTION_REDIRECT("SceneComponent.AddRelativeTranslation", "SceneComponent.K2_AddRelativeLocation")
3983 Вызывает FUNCTION_REDIRECT("SceneComponent.AddWorldOffset", "SceneComponent.K2_AddWorldOffset")
3984 Вызывает FUNCTION_REDIRECT("SceneComponent.AddWorldRotation", "SceneComponent.K2_AddWorldRotation")
3985 Вызывает FUNCTION_REDIRECT("SceneComponent.AddWorldTransform", "SceneComponent.K2_AddWorldTransform")
3986 Вызывает FUNCTION_REDIRECT("SceneComponent.SetRelativeLocation", "SceneComponent.K2_SetRelativeLocation")
3987 Вызывает PROPERTY_REDIRECT("SceneComponent.K2_SetRelativeLocation.NewTranslation", "NewLocation")
3988 Вызывает FUNCTION_REDIRECT("SceneComponent.SetRelativeRotation", "SceneComponent.K2_SetRelativeRotation")
3989 Вызывает FUNCTION_REDIRECT("SceneComponent.SetRelativeTransform", "SceneComponent.K2_SetRelativeTransform")
3990 Вызывает FUNCTION_REDIRECT("SceneComponent.SetRelativeTranslation", "SceneComponent.K2_SetRelativeLocation")
3991 Вызывает FUNCTION_REDIRECT("SceneComponent.SetWorldLocation", "SceneComponent.K2_SetWorldLocation")
3992 Вызывает PROPERTY_REDIRECT("SceneComponent.K2_SetWorldLocation.NewTranslation", "NewLocation")
3993 Вызывает FUNCTION_REDIRECT("SceneComponent.SetWorldRotation", "SceneComponent.K2_SetWorldRotation")
3994 Вызывает FUNCTION_REDIRECT("SceneComponent.SetWorldTransform", "SceneComponent.K2_SetWorldTransform")
3995 Вызывает FUNCTION_REDIRECT("SceneComponent.SetWorldTranslation", "SceneComponent.K2_SetWorldLocation")
3996 Вызывает PROPERTY_REDIRECT("SkyLightComponent.SetIntensity.NewBrightness", "NewIntensity")
```

<a id="sym-1242844"></a>

## RegisterNativeRedirects49

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 3999 · function

```
void RegisterNativeRedirects49(TArray<FCoreRedirect> & Redirects)
```

AST · строки 3999–4160

```
4003 Вызывает CLASS_REDIRECT("EdGraphNode_Comment", "/Script/UnrealEd.EdGraphNode_Comment")
4004 Вызывает CLASS_REDIRECT("K2Node_Comment", "/Script/UnrealEd.EdGraphNode_Comment")
4005 Вызывает CLASS_REDIRECT("VimBlueprintFactory", "/Script/UnrealEd.AnimBlueprintFactory")
4007 Вызывает FUNCTION_REDIRECT("Actor.SetTickEnabled", "Actor.SetActorTickEnabled")
4008 Вызывает PROPERTY_REDIRECT("UserWidget.OnKeyboardFocusLost.InKeyboardFocusEvent", "InFocusEvent")
4009 Вызывает PROPERTY_REDIRECT("UserWidget.OnControllerAnalogValueChanged.ControllerEvent", "InAnalogInputEvent")
4010 Вызывает PROPERTY_REDIRECT("UserWidget.OnControllerButtonPressed.ControllerEvent", "InKeyEvent")
4011 Вызывает PROPERTY_REDIRECT("UserWidget.OnControllerButtonReleased.ControllerEvent", "InKeyEvent")
4012 Вызывает PROPERTY_REDIRECT("UserWidget.OnKeyDown.InKeyboardEvent", "InKeyEvent")
4013 Вызывает PROPERTY_REDIRECT("UserWidget.OnKeyUp.InKeyboardEvent", "InKeyEvent")
4014 Вызывает PROPERTY_REDIRECT("UserWidget.OnKeyboardFocusReceived.InKeyboardFocusEvent", "InFocusEvent")
4015 Вызывает PROPERTY_REDIRECT("UserWidget.OnPreviewKeyDown.InKeyboardEvent", "InKeyEvent")
4017 Вызывает PROPERTY_REDIRECT("MeshComponent.Materials", "MeshComponent.OverrideMaterials")
4018 Вызывает PROPERTY_REDIRECT("Pawn.AutoPossess", "Pawn.AutoPossessPlayer")
4020 Объявляет — FCoreRedirect& ECollisionChannel = ENUM_REDIRECT("ECollisionChannel", "/Script/Engine.ECollisionChannel");
4021 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_Default"), TEXT("ECC_Visibility"))
4022 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_Dynamic"), TEXT("ECC_WorldDynamic"))
4023 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_OverlapAll"), TEXT("ECC_OverlapAll_Deprecated"))
4024 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_OverlapAllDynamic"), TEXT("ECC_OverlapAll_Deprecated"))
4025 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_OverlapAllDynamic_Deprecated"), TEXT("ECC_OverlapAll_Deprecated"))
4026 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_OverlapAllStatic"), TEXT("ECC_OverlapAll_Deprecated"))
4027 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_OverlapAllStatic_Deprecated"), TEXT("ECC_OverlapAll_Deprecated"))
4028 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_PawnMovement"), TEXT("ECC_Pawn"))
4029 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_RigidBody"), TEXT("ECC_PhysicsBody"))
4030 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_RigidBodyInteractable"), TEXT("ECC_PhysicsBody"))
4031 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_TouchAll"), TEXT("ECC_OverlapAll_Deprecated"))
4032 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_TouchAllDynamic"), TEXT("ECC_OverlapAll_Deprecated"))
4033 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_TouchAllStatic"), TEXT("ECC_OverlapAll_Deprecated"))
4034 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_VehicleMovement"), TEXT("ECC_Vehicle"))
4035 Вызывает ECollisionChannel.ValueChanges.Add(TEXT("ECC_WorldTrace"), TEXT("ECC_WorldStatic"))
4039 Вызывает CLASS_REDIRECT("EditorGameAgnosticSettings", "/Script/UnrealEd.EditorSettings")
4040 Вызывает CLASS_REDIRECT("FoliageType", "/Script/Foliage.FoliageType")
4041 Вызывает CLASS_REDIRECT("FoliageType_InstancedStaticMesh", "/Script/Foliage.FoliageType_InstancedStaticMesh")
4042 Вызывает CLASS_REDIRECT("InstancedFoliageActor", "/Script/Foliage.InstancedFoliageActor")
4043 Вызывает CLASS_REDIRECT("InstancedFoliageSettings", "/Script/Foliage.FoliageType_InstancedStaticMesh")
4044 Вызывает CLASS_REDIRECT("InteractiveFoliageComponent", "/Script/Foliage.InteractiveFoliageComponent")
4045 Вызывает CLASS_REDIRECT("ProceduralFoliage", "/Script/Foliage.ProceduralFoliageSpawner")
4046 Вызывает CLASS_REDIRECT("ProceduralFoliageActor", "/Script/Foliage.ProceduralFoliageVolume")
4048 Вызывает STRUCT_REDIRECT("ProceduralFoliageTypeData", "/Script/Foliage.FoliageTypeObject")
4050 Объявляет — FCoreRedirect& EComponentCreationMethod = ENUM_REDIRECT("EComponentCreationMethod", "/Script/Engine.EComponentCreationMethod");
4051 Вызывает EComponentCreationMethod.ValueChanges.Add(TEXT("EComponentCreationMethod::ConstructionScript"), TEXT("EComponentCreationMethod::SimpleConstructionScript"))
4053 Объявляет — FCoreRedirect& EConstraintTransform = ENUM_REDIRECT("EConstraintTransform", "/Script/Engine.EConstraintTransform");
4054 Вызывает EConstraintTransform.ValueChanges.Add(TEXT("EConstraintTransform::Absoluate"), TEXT("EConstraintTransform::Absolute"))
4056 Объявляет — FCoreRedirect& ELockedAxis = ENUM_REDIRECT("ELockedAxis", "/Script/Engine.EDOFMode");
4057 Вызывает ELockedAxis.ValueChanges.Add(TEXT("Custom"), TEXT("EDOFMode::CustomPlane"))
4058 Вызывает ELockedAxis.ValueChanges.Add(TEXT("X"), TEXT("EDOFMode::YZPlane"))
4059 Вызывает ELockedAxis.ValueChanges.Add(TEXT("Y"), TEXT("EDOFMode::XZPlane"))
4060 Вызывает ELockedAxis.ValueChanges.Add(TEXT("Z"), TEXT("EDOFMode::XYPlane"))
4062 Объявляет — FCoreRedirect& EEndPlayReason = ENUM_REDIRECT("EEndPlayReason", "/Script/Engine.EEndPlayReason");
4063 Вызывает EEndPlayReason.ValueChanges.Add(TEXT("EEndPlayReason::ActorDestroyed"), TEXT("EEndPlayReason::Destroyed"))
4065 Вызывает FUNCTION_REDIRECT("ActorComponent.ReceiveInitializeComponent", "ActorComponent.ReceiveBeginPlay")
4066 Вызывает FUNCTION_REDIRECT("ActorComponent.ReceiveUninitializeComponent", "ActorComponent.ReceiveEndPlay")
4068 Вызывает PROPERTY_REDIRECT("CameraComponent.bUseControllerViewRotation", "CameraComponent.bUsePawnControlRotation")
4069 Вызывает PROPERTY_REDIRECT("CameraComponent.bUsePawnViewRotation", "CameraComponent.bUsePawnControlRotation")
4070 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.AirSpeed", "CharacterMovementComponent.MaxFlySpeed")
4071 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.CrouchedSpeedPercent", "CharacterMovementComponent.CrouchedSpeedMultiplier")
4072 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.GroundSpeed", "CharacterMovementComponent.MaxWalkSpeed")
4073 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.JumpZ", "CharacterMovementComponent.JumpZVelocity")
4074 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.WaterSpeed", "CharacterMovementComponent.MaxSwimSpeed")
4075 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.bCrouchMovesCharacterDown", "CharacterMovementComponent.bCrouchMaintainsBaseLocation")
4076 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.bOrientToMovement", "CharacterMovementComponent.bOrientRotationToMovement")
4077 Вызывает PROPERTY_REDIRECT("FunctionalTest.GetAdditionalTestFinishedMessage", "FunctionalTest.OnAdditionalTestFinishedMessageRequest")
4078 Вызывает PROPERTY_REDIRECT("FunctionalTest.WantsToRunAgain", "FunctionalTest.OnWantsReRunCheck")
4079 Вызывает PROPERTY_REDIRECT("ProjectileMovementComponent.Speed", "ProjectileMovementComponent.InitialSpeed")
4080 Вызывает PROPERTY_REDIRECT("SpringArmComponent.bUseControllerViewRotation", "SpringArmComponent.bUsePawnControlRotation")
4081 Вызывает PROPERTY_REDIRECT("SpringArmComponent.bUsePawnViewRotation", "SpringArmComponent.bUsePawnControlRotation")
4082 Вызывает PROPERTY_REDIRECT("BodyInstance.CustomLockedAxis", "BodyInstance.CustomDOFPlaneNormal")
4083 Вызывает PROPERTY_REDIRECT("BodyInstance.LockedAxisMode", "BodyInstance.DOFMode")
4084 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.NavMeshProjectionCapsuleHeightScaleDown", "CharacterMovementComponent.NavMeshProjectionHeightScaleDown")
4085 Вызывает PROPERTY_REDIRECT("CharacterMovementComponent.NavMeshProjectionCapsuleHeightScaleUp", "CharacterMovementComponent.NavMeshProjectionHeightScaleUp")
4086 Вызывает PROPERTY_REDIRECT("LandscapeSplineControlPoint.MeshComponent", "LandscapeSplineControlPoint.LocalMeshComponent")
4087 Вызывает PROPERTY_REDIRECT("LandscapeSplineSegment.MeshComponents", "LandscapeSplineSegment.LocalMeshComponents")
4088 Вызывает PROPERTY_REDIRECT("ProceduralFoliageComponent.Overlap", "ProceduralFoliageComponent.TileOverlap")
4089 Вызывает PROPERTY_REDIRECT("ProceduralFoliageComponent.ProceduralFoliage", "ProceduralFoliageComponent.FoliageSpawner")
4090 Вызывает PROPERTY_REDIRECT("ProceduralFoliageSpawner.Types", "ProceduralFoliageSpawner.FoliageTypes")
4091 Вызывает PROPERTY_REDIRECT("SpriteGeometryCollection.Polygons", "SpriteGeometryCollection.Shapes")
4095 Вызывает CLASS_REDIRECT("EditorUserSettings", "/Script/UnrealEd.EditorPerProjectUserSettings")
4096 Вызывает CLASS_REDIRECT("MovieScene", "/Script/MovieScene.MovieScene")
4097 Вызывает CLASS_REDIRECT("MovieScene3DTransformSection", "/Script/MovieSceneTracks.MovieScene3DTransformSection")
4098 Вызывает CLASS_REDIRECT("MovieScene3DTransformTrack", "/Script/MovieSceneTracks.MovieScene3DTransformTrack")
4099 Вызывает CLASS_REDIRECT("MovieSceneAudioSection", "/Script/MovieSceneTracks.MovieSceneAudioSection")
4100 Вызывает CLASS_REDIRECT("MovieSceneAudioTrack", "/Script/MovieSceneTracks.MovieSceneAudioTrack")
4101 Вызывает CLASS_REDIRECT("MovieSceneBoolTrack", "/Script/MovieSceneTracks.MovieSceneBoolTrack")
4102 Вызывает CLASS_REDIRECT("MovieSceneByteSection", "/Script/MovieSceneTracks.MovieSceneByteSection")
4103 Вызывает CLASS_REDIRECT("MovieSceneByteTrack", "/Script/MovieSceneTracks.MovieSceneByteTrack")
4104 Вызывает CLASS_REDIRECT("MovieSceneColorSection", "/Script/MovieSceneTracks.MovieSceneColorSection")
4105 Вызывает CLASS_REDIRECT("MovieSceneColorTrack", "/Script/MovieSceneTracks.MovieSceneColorTrack")
4106 Вызывает CLASS_REDIRECT("MovieSceneFloatSection", "/Script/MovieSceneTracks.MovieSceneFloatSection")
4107 Вызывает CLASS_REDIRECT("MovieSceneFloatTrack", "/Script/MovieSceneTracks.MovieSceneFloatTrack")
4108 Вызывает CLASS_REDIRECT("MovieSceneParticleSection", "/Script/MovieSceneTracks.MovieSceneParticleSection")
4109 Вызывает CLASS_REDIRECT("MovieSceneParticleTrack", "/Script/MovieSceneTracks.MovieSceneParticleTrack")
4110 Вызывает CLASS_REDIRECT("MovieScenePropertyTrack", "/Script/MovieSceneTracks.MovieScenePropertyTrack")
4111 Вызывает CLASS_REDIRECT("MovieSceneSection", "/Script/MovieScene.MovieSceneSection")
4112 Вызывает CLASS_REDIRECT("MovieSceneTrack", "/Script/MovieScene.MovieSceneTrack")
4114 Вызывает PACKAGE_REDIRECT("/Script/MovieSceneCore", "/Script/MovieScene")
4115 Вызывает PACKAGE_REDIRECT("/Script/MovieSceneCoreTypes", "/Script/MovieSceneTracks")
4117 Вызывает STRUCT_REDIRECT("Anchors", "/Script/Slate.Anchors")
4118 Вызывает STRUCT_REDIRECT("AnimNode_BoneDrivenController", "/Script/AnimGraphRuntime.AnimNode_BoneDrivenController")
4119 Вызывает STRUCT_REDIRECT("AnimNode_CopyBone", "/Script/AnimGraphRuntime.AnimNode_CopyBone")
4120 Вызывает STRUCT_REDIRECT("AnimNode_HandIKRetargeting", "/Script/AnimGraphRuntime.AnimNode_HandIKRetargeting")
4121 Вызывает STRUCT_REDIRECT("AnimNode_LookAt", "/Script/AnimGraphRuntime.AnimNode_LookAt")
4122 Вызывает STRUCT_REDIRECT("AnimNode_ModifyBone", "/Script/AnimGraphRuntime.AnimNode_ModifyBone")
4123 Вызывает STRUCT_REDIRECT("AnimNode_RotationMultiplier", "/Script/AnimGraphRuntime.AnimNode_RotationMultiplier")
4124 Вызывает STRUCT_REDIRECT("AnimNode_SkeletalControlBase", "/Script/AnimGraphRuntime.AnimNode_SkeletalControlBase")
4125 Вызывает STRUCT_REDIRECT("AnimNode_SpringBone", "/Script/AnimGraphRuntime.AnimNode_SpringBone")
4126 Вызывает STRUCT_REDIRECT("AnimNode_Trail", "/Script/AnimGraphRuntime.AnimNode_Trail")
4127 Вызывает STRUCT_REDIRECT("AnimNode_TwoBoneIK", "/Script/AnimGraphRuntime.AnimNode_TwoBoneIK")
4128 Вызывает STRUCT_REDIRECT("MovieSceneEditorData", "/Script/MovieScene.MovieSceneEditorData")
4129 Вызывает STRUCT_REDIRECT("MovieSceneObjectBinding", "/Script/MovieScene.MovieSceneBinding")
4130 Вызывает STRUCT_REDIRECT("MovieScenePossessable", "/Script/MovieScene.MovieScenePossessable")
4131 Вызывает STRUCT_REDIRECT("MovieSceneSpawnable", "/Script/MovieScene.MovieSceneSpawnable")
4132 Вызывает STRUCT_REDIRECT("SpritePolygon", "/Script/Paper2D.SpriteGeometryShape")
4133 Вызывает STRUCT_REDIRECT("SpritePolygonCollection", "/Script/Paper2D.SpriteGeometryCollection")
4135 Вызывает FUNCTION_REDIRECT("GameplayStatics.PlayDialogueAttached", "GameplayStatics.SpawnDialogueAttached")
4136 Вызывает FUNCTION_REDIRECT("GameplayStatics.PlaySoundAttached", "GameplayStatics.SpawnSoundAttached")
4137 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.BreakRot", "KismetMathLibrary.BreakRotator")
4138 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.MakeRot", "KismetMathLibrary.MakeRotator")
4139 Вызывает FUNCTION_REDIRECT("KismetMathLibrary.MapRange", "KismetMathLibrary.MapRangeUnclamped")
4140 Вызывает FUNCTION_REDIRECT("PrimitiveComponent.GetMoveIgnoreActors", "PrimitiveComponent.CopyArrayOfMoveIgnoreActors")
4141 Вызывает FUNCTION_REDIRECT("SplineComponent.GetNumSplinePoints", "SplineComponent.GetNumberOfSplinePoints")
4142 Вызывает FUNCTION_REDIRECT("VerticalBox.AddChildVerticalBox", "VerticalBox.AddChildToVerticalBox")
4144 Вызывает PROPERTY_REDIRECT("ComponentKey.VariableGuid", "ComponentKey.AssociatedGuid")
4145 Вызывает PROPERTY_REDIRECT("ComponentKey.VariableName", "ComponentKey.SCSVariableName")
4146 Вызывает PROPERTY_REDIRECT("FoliageType.InitialMaxAge", "FoliageType.MaxInitialAge")
4147 Вызывает PROPERTY_REDIRECT("FoliageType.bGrowsInShade", "FoliageType.bSpawnsInShade")
4148 Вызывает PROPERTY_REDIRECT("MemberReference.MemberParentClass", "MemberReference.MemberParent")
4149 Вызывает PROPERTY_REDIRECT("SimpleMemberReference.MemberParentClass", "SimpleMemberReference.MemberParent")
4150 Вызывает PROPERTY_REDIRECT("SoundNodeModPlayer.SoundMod", "SoundNodeModPlayer.SoundModAssetPtr")
4151 Вызывает PROPERTY_REDIRECT("SoundNodeWavePlayer.SoundWave", "SoundNodeWavePlayer.SoundWaveAssetPtr")
4153 Вызывает ENUM_REDIRECT("ECheckBoxState", "/Script/SlateCore.ECheckBoxState")
4154 Вызывает ENUM_REDIRECT("ESlateCheckBoxState", "/Script/SlateCore.ECheckBoxState")
4155 Вызывает ENUM_REDIRECT("EAxisOption", "/Script/Engine.EAxisOption")
4156 Вызывает ENUM_REDIRECT("EBoneAxis", "/Script/Engine.EBoneAxis")
4157 Вызывает ENUM_REDIRECT("EBoneModificationMode", "/Script/AnimGraphRuntime.EBoneModificationMode")
4158 Вызывает ENUM_REDIRECT("EComponentType", "/Script/Engine.EComponentType")
4159 Вызывает ENUM_REDIRECT("EInterpolationBlend", "/Script/AnimGraphRuntime.EInterpolationBlend")
```

<a id="sym-1242845"></a>

## FCoreRedirects::RegisterNativeRedirectsUnderWriteLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 4164 · function

```
PRAGMA_POP_ATTRIBUTE_MINSIZE_FUNCTIONS void FCoreRedirects::RegisterNativeRedirectsUnderWriteLock(FScopeCoreRedirectsWriteLockedContext & LockedContext)
```

AST · строки 4164–4176

```
4167 Объявляет — TArray<FCoreRedirect> Redirects;
4169 Вызывает RegisterNativeRedirects40(Redirects)
4170 Вызывает RegisterNativeRedirects46(Redirects)
4171 Вызывает RegisterNativeRedirects49(Redirects)
4175 Вызывает AddRedirectListUnderWriteLock(Redirects, TEXT("RegisterNativeRedirects"), LockedContext)
```

<a id="sym-1242846"></a>

## FCoreRedirects::RegisterNativeRedirectsUnderWriteLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirects.cpp, строка 4178 · function

```
void FCoreRedirects::RegisterNativeRedirectsUnderWriteLock(const FCoreRedirectorScopeLock & HeldLock,FCoreRedirectsContext & Context)
```

AST · строки 4178–4180

```
4179 Пустое тело функции.
```

<a id="sym-1242847"></a>

## FCoreRedirectsContext::FCoreRedirectsContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 15 · function

```
FCoreRedirectsContext::FCoreRedirectsContext()
```

AST · строки 15–20

```
16 Инициализирует — : bInitialized(false) , Flags(EFlags::Default) , bValidatedOnce(false)
19 Пустое тело функции.
```

<a id="sym-1242848"></a>

## FCoreRedirectsContext::FCoreRedirectsContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 22 · function

```
FCoreRedirectsContext::FCoreRedirectsContext(const FCoreRedirectsContext & OtherContext)
```

AST · строки 22–29

```
23 Инициализирует — : bInitialized(OtherContext.bInitialized.load()) , Flags(OtherContext.Flags.load()) , bValidatedOnce(OtherContext.bValidatedOnce) , ConfigKeyMap(OtherContext.ConfigKeyMap) , RedirectTypeMap(OtherContext.RedirectTypeMap)
28 Пустое тело функции.
```

<a id="sym-1242849"></a>

## FCoreRedirectsContext::operator =

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 31 · function

```
FCoreRedirectsContext & FCoreRedirectsContext::operator =(const FCoreRedirectsContext & Other)
```

Границы Ctags · строки 31–40

```
33 Вызывает bInitialized.store(Other.bInitialized.load(std::memory_order_relaxed), std::memory_order_relaxed)
34 Вызывает Flags.store(Other.Flags.load(std::memory_order_relaxed), std::memory_order_relaxed)
35 Записывает в bValidatedOnce значение Other.bValidatedOnce
36 Записывает в ConfigKeyMap значение Other.ConfigKeyMap
37 Записывает в RedirectTypeMap значение Other.RedirectTypeMap
39 Возвращает *this
```

<a id="sym-1242850"></a>

## FCoreRedirectsContext::InitializeContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 42 · function

```
void FCoreRedirectsContext::InitializeContext()
```

AST · строки 42–90

```
44 Если (bInitialized.load(std::memory_order_relaxed))
46   Завершает вызов без значения
50 Объявляет — FScopeCoreRedirectsWriteLockedContext WriteLockedContext(*this);
52 Ветка препроцессора — #if !UE_BUILD_SHIPPING
53   Если (FParse::Param(FCommandLine::Get(), TEXT("FullDebugCoreRedirects")))
56     Вызывает Flags.store(Flags.load(std::memory_order_relaxed) | EFlags::DebugMode, std::memory_order_relaxed)
57     Вызывает UE_SET_LOG_VERBOSITY(LogCoreRedirects, VeryVerbose)
58     Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddStatic(FCoreRedirects::ValidateAllRedirects)
60   Иначе
60     Если (FParse::Param(FCommandLine::Get(), TEXT("DebugCoreRedirects")))
63       Вызывает Flags.store(Flags.load(std::memory_order_relaxed) | EFlags::DebugMode, std::memory_order_relaxed)
64       Вызывает UE_SET_LOG_VERBOSITY(LogCoreRedirects, Verbose)
65       Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddStatic(FCoreRedirects::ValidateAllRedirects)
70 Вызывает ConfigKeyMap.Add(TEXT("ObjectRedirects"), ECoreRedirectFlags::Type_Object)
71 Вызывает ConfigKeyMap.Add(TEXT("ClassRedirects"), ECoreRedirectFlags::Type_Class)
72 Вызывает ConfigKeyMap.Add(TEXT("StructRedirects"), ECoreRedirectFlags::Type_Struct)
73 Вызывает ConfigKeyMap.Add(TEXT("EnumRedirects"), ECoreRedirectFlags::Type_Enum)
74 Вызывает ConfigKeyMap.Add(TEXT("FunctionRedirects"), ECoreRedirectFlags::Type_Function)
75 Вызывает ConfigKeyMap.Add(TEXT("PropertyRedirects"), ECoreRedirectFlags::Type_Property)
76 Вызывает ConfigKeyMap.Add(TEXT("PackageRedirects"), ECoreRedirectFlags::Type_Package)
77 Вызывает ConfigKeyMap.Add(TEXT("AssetRedirects"), ECoreRedirectFlags::Type_Asset)
79 Вызывает FCoreRedirects::RegisterNativeRedirectsUnderWriteLock(WriteLockedContext)
86 Вызывает RedirectTypeMap.FindOrAdd(ECoreRedirectFlags::Type_Package | ECoreRedirectFlags::Category_Removed | ECoreRedirectFlags::Option_MissingLoad)
88 Вызывает bInitialized.store(true, std::memory_order_release)
```

<a id="sym-1242851"></a>

## FCoreRedirectsContext::GetGlobalContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 92 · function

```
FCoreRedirectsContext & FCoreRedirectsContext::GetGlobalContext()
```

Границы Ctags · строки 92–96

```
94 Объявляет — using namespace UE::CoreRedirects::Private;
95 Возвращает GlobalCoreRedirectContext
```

<a id="sym-1242852"></a>

## FCoreRedirectsContext::GetThreadContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 98 · function

```
FCoreRedirectsContext & FCoreRedirectsContext::GetThreadContext()
```

Границы Ctags · строки 98–102

```
100 Объявляет — using namespace UE::CoreRedirects::Private;
101 Возвращает ThreadCoreRedirectContext ? *ThreadCoreRedirectContext : GetGlobalContext()
```

<a id="sym-1242853"></a>

## FCoreRedirectsContext::SetThreadContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 104 · function

```
void FCoreRedirectsContext::SetThreadContext(FCoreRedirectsContext & NewContext)
```

AST · строки 104–108

```
106 Объявляет — using namespace UE::CoreRedirects::Private;
107 Записывает в ThreadCoreRedirectContext значение &NewContext
```

<a id="sym-1242854"></a>

## FScopeCoreRedirectsContext::FScopeCoreRedirectsContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 110 · function

```
FScopeCoreRedirectsContext::FScopeCoreRedirectsContext()
```

AST · строки 110–115

```
111 Инициализирует — : ContextToRestore(FCoreRedirectsContext::GetThreadContext())
113 Вызывает FCoreRedirectsContext::SetThreadContext(ScopeContext)
114 Вызывает ScopeContext.InitializeContext()
```

<a id="sym-1242855"></a>

## FScopeCoreRedirectsContext::FScopeCoreRedirectsContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 117 · function

```
FScopeCoreRedirectsContext::FScopeCoreRedirectsContext(FCoreRedirectsContext & ContextToCopyFrom)
```

AST · строки 117–123

```
118 Инициализирует — : ScopeContext(ContextToCopyFrom) , ContextToRestore(FCoreRedirectsContext::GetThreadContext())
121 Вызывает FCoreRedirectsContext::SetThreadContext(ScopeContext)
122 Вызывает ScopeContext.InitializeContext()
```

<a id="sym-1242856"></a>

## FScopeCoreRedirectsContext::~FScopeCoreRedirectsContext

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 125 · function

```
FScopeCoreRedirectsContext::~FScopeCoreRedirectsContext()
```

Передаёт управление FCoreRedirectsContext::SetThreadContext с аргументами ContextToRestore. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает FCoreRedirectsContext::SetThreadContext(ContextToRestore)
```

<a id="sym-1242857"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::LoadWriteLockOwnerThreadIdRelaxed

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 130 · function

```
uint32 FCoreRedirectsContext::FRWLockWithExclusiveRecursion::LoadWriteLockOwnerThreadIdRelaxed() const
```

Границы Ctags с фрагментами · строки 130–138

```
132 Объявляет — uint32 ThreadId;
133 Операция — UE_AUTORTFM_OPEN { ThreadId = WriteLockOwnerThreadId.load(std::memory_order_relaxed); }
137 Возвращает ThreadId
```

<a id="sym-1242858"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::StoreWriteLockOwnerThreadId

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 140 · function

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::StoreWriteLockOwnerThreadId(uint32 ThreadId,std::memory_order Order)
```

Границы Ctags с фрагментами · строки 140–157

```
142 Если (AutoRTFM::IsClosed())
147   Операция — UE_AUTORTFM_OPEN { AutoRTFM::RecordOpenWrite(&ThreadId)
150   Вызывает WriteLockOwnerThreadId.store(ThreadId, Order)
151 Операция — ;
```

<a id="sym-1242859"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 159 · function

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadLock()
```

Границы Ctags · строки 159–190

```
161 Объявляет — uint32 InitialLockOwner = LoadWriteLockOwnerThreadIdRelaxed();
169 Если (InitialLockOwner != 0)
174   Если (InitialLockOwner == FPlatformTLS::GetCurrentThreadId())
177     Операция — RecursionCount++
179   Иначе
181     Вызывает InternalLock.ReadLock()
184 Иначе
188   Вызывает InternalLock.ReadLock()
```

<a id="sym-1242860"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteLock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 192 · function

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteLock()
```

Границы Ctags · строки 192–201

```
194 Объявляет — uint32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
195 Если (LoadWriteLockOwnerThreadIdRelaxed() != CurrentThreadId)
197   Вызывает InternalLock.WriteLock()
198   Вызывает StoreWriteLockOwnerThreadId(CurrentThreadId)
200 Операция — RecursionCount++
```

<a id="sym-1242861"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteUnlock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 203 · function

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::WriteUnlock()
```

Границы Ctags · строки 203–213

```
205 Вызывает ensure(LoadWriteLockOwnerThreadIdRelaxed() == FPlatformTLS::GetCurrentThreadId())
206 Вызывает ensure(RecursionCount > 0)
207 Операция — RecursionCount--
208 Если (RecursionCount == 0)
210   Вызывает StoreWriteLockOwnerThreadId(0, std::memory_order_relaxed)
211   Вызывает InternalLock.WriteUnlock()
```

<a id="sym-1242862"></a>

## FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadUnlock

Source/Runtime/CoreUObject/Private/UObject/CoreRedirectsContext.cpp, строка 215 · function

```
void FCoreRedirectsContext::FRWLockWithExclusiveRecursion::ReadUnlock()
```

Границы Ctags · строки 215–227

```
217 Если (RecursionCount > 0)
219   Вызывает ensureMsgf(LoadWriteLockOwnerThreadIdRelaxed() == FPlatformTLS::GetCurrentThreadId(), TEXT("Called ReadUnlock() on a lock held exclusively by another thread."))
221   Операция — RecursionCount--
223 Иначе
225   Вызывает InternalLock.ReadUnlock()
```

<a id="sym-1242863"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.cpp, строка 10 · function

```
void ReloadProcessObject(UScriptStruct * ScriptStruct,const TCHAR * RenamePrefix)
```

AST · строки 10–17

```
13 Вызывает ScriptStruct->ClearFlags(RF_Standalone | RF_Public)
14 Вызывает ScriptStruct->RemoveFromRoot()
15 Объявляет — const FName OldRename = MakeUniqueObjectName(GetTransientPackage(), ScriptStruct->GetClass(), *FString::Printf(TEXT("%s_%s"), RenamePrefix, *ScriptStruct->GetName()));
16 Вызывает ScriptStruct->Rename(*OldRename.ToString(), GetTransientPackage())
```

<a id="sym-1242864"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.cpp, строка 19 · function

```
void ReloadProcessObject(UEnum * Enum,const TCHAR * RenamePrefix)
```

AST · строки 19–28

```
22 Вызывает Enum->RemoveNamesFromPrimaryList()
24 Вызывает Enum->ClearFlags(RF_Standalone | RF_Public)
25 Вызывает Enum->RemoveFromRoot()
26 Объявляет — const FName OldRename = MakeUniqueObjectName(GetTransientPackage(), Enum->GetClass(), *FString::Printf(TEXT("%s_%s"), RenamePrefix, *Enum->GetName()));
27 Вызывает Enum->Rename(*OldRename.ToString(), GetTransientPackage())
```

<a id="sym-1242865"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.cpp, строка 30 · function

```
void ReloadProcessObject(UClass * Class,const TCHAR * RenamePrefix)
```

AST · строки 30–65

```
34 Объявляет — TArray<UObject*> ClassSubobjects;
35 Вызывает GetObjectsWithOuter(Class, ClassSubobjects)
36 Перебор — for (auto ClassSubobject : ClassSubobjects)
38   Если (auto Enum = dynamic_cast<UEnum*>(ClassSubobject))
40     Вызывает Enum->RemoveNamesFromPrimaryList()
45 Вызывает Class->RemoveFromRoot()
46 Вызывает Class->ClearFlags(RF_Standalone | RF_Public)
47 Вызывает Class->GetDefaultObject()->RemoveFromRoot()
48 Вызывает Class->GetDefaultObject()->ClearFlags(RF_Standalone | RF_Public)
49 Объявляет — const FName OldClassRename = MakeUniqueObjectName(GetTransientPackage(), Class->GetClass(), *FString::Printf(TEXT("%s_%s"), RenamePrefix, *Class->GetName()));
50 Вызывает Class->Rename(*OldClassRename.ToString(), GetTransientPackage())
51 Вызывает Class->SetFlags(RF_Transient)
52 Вызывает Class->AddToRoot()
55 Ветка препроцессора — #if WITH_LIVE_CODING
56   Цикл — for (UField* Field = Class->Children; Field != nullptr; Field = Field->Next)
58     Объявляет — UFunction* Function = Cast<UFunction>(Field);
59     Если (Function != nullptr && Function->SingletonPtr != nullptr)
61       Записывает в *Function->SingletonPtr значение nullptr
```

<a id="sym-1242866"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.cpp, строка 67 · function

```
void ReloadProcessObject(UPackage * Package,const TCHAR * RenamePrefix)
```

AST · строки 67–78

```
69 Ветка препроцессора — #if WITH_LIVE_CODING
70   Перебор — for (UFunction* Function : Package->GetReloadDelegates())
72     Если (Function->SingletonPtr != nullptr)
74       Записывает в *Function->SingletonPtr значение nullptr
```

<a id="sym-1242867"></a>

## operator !=

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 15 · function

```
bool operator !=(const FClassReloadVersionInfo & lhs,const FClassReloadVersionInfo & rhs)
```

AST · строки 15–18

```
17 Возвращает lhs.Size != rhs.Size || lhs.Hash != rhs.Hash
```

<a id="sym-1242868"></a>

## operator !=

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 20 · function

```
bool operator !=(const FStructReloadVersionInfo & lhs,const FStructReloadVersionInfo & rhs)
```

AST · строки 20–23

```
22 Возвращает lhs.Size != rhs.Size || lhs.Hash != rhs.Hash
```

<a id="sym-1242869"></a>

## operator !=

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 25 · function

```
bool operator !=(const FEnumReloadVersionInfo & lhs,const FEnumReloadVersionInfo & rhs)
```

Результат определяет оператор != для левого операнда lhs.Hash и правого операнда rhs.Hash.

AST · строки 25–28

```
27 Возвращает lhs.Hash != rhs.Hash
```

<a id="sym-1242870"></a>

## operator !=

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 30 · function

```
bool operator !=(const FPackageReloadVersionInfo & lhs,const FPackageReloadVersionInfo & rhs)
```

AST · строки 30–33

```
32 Возвращает lhs.BodyHash != rhs.BodyHash || lhs.DeclarationsHash != rhs.DeclarationsHash
```

<a id="sym-1242871"></a>

## operator !=

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 35 · function

```
bool operator !=(const FPartialReloadVersionInfo & lhs,const FPartialReloadVersionInfo & rhs)
```

AST · строки 35–38

```
37 Возвращает lhs.Size != rhs.Size || lhs.Hash != rhs.Hash
```

<a id="sym-1242872"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 40 · prototype

```
void ReloadProcessObject(UScriptStruct * Object,const TCHAR * RenamePrefix)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242863)

<a id="sym-1242873"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 41 · prototype

```
void ReloadProcessObject(UEnum * Object,const TCHAR * RenamePrefix)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242864)

<a id="sym-1242874"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 42 · prototype

```
void ReloadProcessObject(UClass * Object,const TCHAR * RenamePrefix)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242865)

<a id="sym-1242875"></a>

## ReloadProcessObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 43 · prototype

```
void ReloadProcessObject(UPackage * Object,const TCHAR * RenamePrefix)
```

[Разбор связанной реализации](symbols-1243.md#sym-1242866)

<a id="sym-1242876"></a>

## TDeferredRegistry::AddRegistration

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 95 · function

```
AddResult TDeferredRegistry::AddRegistration(TType * (* InRegister)(ETypeConstructPhase),const TCHAR * InPackageName,const TCHAR * InName,TInfo & InInfo,const TVersion & InVersion)
```

AST · строки 95–136

```
97 Ветка препроцессора — #if WITH_RELOAD
98   Объявляет — const FPackageAndNameKey Key = FPackageAndNameKey{ InPackageName, InName };
99   Объявляет — TInfo** ExistingInfo = InfoMap.Find(Key);
101   Объявляет — bool bHasChanged = !ExistingInfo || (*ExistingInfo)->ReloadVersionInfo != InVersion;
102   Записывает в InInfo.ReloadVersionInfo значение InVersion
103   Объявляет — TType* OldSingleton = ExistingInfo ? ((*ExistingInfo)->InnerSingleton ? (*ExistingInfo)->InnerSingleton : (*ExistingInfo)->OuterSingleton) : nullptr;
105   Объявляет — bool bAdd = true;
106   Если (ExistingInfo)
108     Если (IReload* Reload = GetActiveReloadInterface())
110       Записывает в bAdd значение Reload->GetEnableReinstancing(bHasChanged)
112     Если (bAdd)
114       Если (!bHasChanged)
118         Вызывает UpdateSingletons(InInfo, **ExistingInfo)
120       Записывает в *ExistingInfo значение &InInfo
123   Иначе
125     Вызывает InfoMap.Add(Key, &InInfo)
127   Если (bAdd)
129     Вызывает Registrations.Add(FRegistrant{ InRegister, InPackageName, InName, &InInfo, OldSingleton, bHasChanged })
131   Возвращает ExistingInfo == nullptr ? AddResult::New : (bHasChanged ? AddResult::ExistingChanged : AddResult::ExistingNoChange)
132   Ветка препроцессора — #else
133     Вызывает Registrations.Add(FRegistrant{ InRegister, InPackageName, InName, &InInfo })
134     Возвращает AddResult::New
```

<a id="sym-1242877"></a>

## TDeferredRegistry::FindMatchingObject

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 142 · function

```
TType * TDeferredRegistry::FindMatchingObject(const TCHAR * InPackageName,const TCHAR * InName,const TVersion & InVersion)
```

AST · строки 142–155

```
144 Объявляет — const FPackageAndNameKey Key = FPackageAndNameKey{ InPackageName, InName };
145 Объявляет — TInfo** ExistingInfo = InfoMap.Find(Key);
146 Если (ExistingInfo == nullptr)
148   Возвращает nullptr
150 Если ((*ExistingInfo)->ReloadVersionInfo != InVersion)
152   Возвращает nullptr
154 Возвращает (*ExistingInfo)->InnerSingleton
```

<a id="sym-1242878"></a>

## TDeferredRegistry::GetRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 161 · function

```
TArray<FRegistrant> & TDeferredRegistry::GetRegistrations()
```

Границы Ctags · строки 161–164

```
163 Возвращает Registrations
```

<a id="sym-1242879"></a>

## TDeferredRegistry::HasPendingRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 169 · function

```
bool TDeferredRegistry::HasPendingRegistrations()
```

AST · строки 169–172

```
171 Возвращает ProcessedRegistrations < Registrations.Num()
```

<a id="sym-1242880"></a>

## TDeferredRegistry::DoPendingPackageRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 177 · function

```
void TDeferredRegistry::DoPendingPackageRegistrations()
```

AST · строки 177–183

```
179 Цикл — for (int32 Index = ProcessedRegistrations, Num = Registrations.Num(); Index < Num; ++Index)
181   Вызывает CreatePackage(Registrations[Index].PackageName)
```

<a id="sym-1242881"></a>

## TDeferredRegistry::DoPendingInnerRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 188 · function

```
void TDeferredRegistry::DoPendingInnerRegistrations(bool UpdateCounter)
```

AST · строки 188–200

```
190 Объявляет — int32 Num = Registrations.Num();
191 Цикл — for (int32 Index = ProcessedRegistrations; Index < Num; ++Index)
193   Вызывает InnerRegister(Registrations[Index])
196 Если (UpdateCounter)
198   Записывает в ProcessedRegistrations значение Num
```

<a id="sym-1242882"></a>

## TDeferredRegistry::DoPendingOuterRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 205 · function

```
void TDeferredRegistry::DoPendingOuterRegistrations(bool UpdateCounter)
```

AST · строки 205–217

```
207 Объявляет — int32 Num = Registrations.Num();
208 Цикл — for (int32 Index = ProcessedRegistrations; Index < Num; ++Index)
210   Вызывает OuterRegister(Registrations[Index])
213 Если (UpdateCounter)
215   Записывает в ProcessedRegistrations значение Num
```

<a id="sym-1242883"></a>

## TDeferredRegistry::DoPendingOuterRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 223 · function

```
void TDeferredRegistry::DoPendingOuterRegistrations(bool UpdateCounter,FuncType && InOnRegistration)
```

AST · строки 223–235

```
225 Объявляет — int32 Num = Registrations.Num();
226 Цикл — for (int32 Index = ProcessedRegistrations; Index < Num; ++Index)
228   Объявляет — TType* Object = OuterRegister(Registrations[Index]);
229   Вызывает InOnRegistration(Registrations[Index].PackageName, *Object)
231 Если (UpdateCounter)
233   Записывает в ProcessedRegistrations значение Num
```

<a id="sym-1242884"></a>

## TDeferredRegistry::InnerRegister

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 240 · function

```
TType * TDeferredRegistry::InnerRegister(const FRegistrant & Registrant)
```

Возвращает результат Registrant.RegisterFn с аргументами ETypeConstructPhase::Inner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Registrant.RegisterFn(ETypeConstructPhase::Inner)
```

<a id="sym-1242885"></a>

## TDeferredRegistry::OuterRegister

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 248 · function

```
TType * TDeferredRegistry::OuterRegister(const FRegistrant & Registrant)
```

Возвращает результат Registrant.RegisterFn с аргументами ETypeConstructPhase::Outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает Registrant.RegisterFn(ETypeConstructPhase::Outer)
```

<a id="sym-1242886"></a>

## TDeferredRegistry::ProcessChangedObjects

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 256 · function

```
void TDeferredRegistry::ProcessChangedObjects(bool InvokeOuterRegisterFunction=false)
```

AST · строки 256–285

```
258 Ветка препроцессора — #if WITH_RELOAD
259   Объявляет — IReload* Reload = GetActiveReloadInterface();
260   Если (Reload != nullptr)
262     Объявляет — const TCHAR* Prefix = Reload->GetPrefix();
263     Перебор — for (const FRegistrant& Registrant : Registrations)
265       Если (Registrant.bHasChanged && Registrant.OldSingleton != nullptr)
267         Вызывает UE_LOGF(LogClass, Log, "%ls %ls Reload.", GetRegistryName(), *Registrant.OldSingleton->GetName())
270         Записывает в Registrant.Info->InnerSingleton значение nullptr
271         Записывает в Registrant.Info->OuterSingleton значение nullptr
274         Вызывает ReloadProcessObject(Registrant.OldSingleton, Prefix)
277         Если (InvokeOuterRegisterFunction)
279           Вызывает Registrant.RegisterFn(ETypeConstructPhase::Outer)
```

<a id="sym-1242887"></a>

## TDeferredRegistry::NotifyReload

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 291 · function

```
void TDeferredRegistry::NotifyReload(IReload & Reload)
```

AST · строки 291–299

```
293 Перебор — for (const FRegistrant& Registrant : Registrations)
295   Объявляет — TType* Old = Registrant.OldSingleton;
296   Объявляет — TType* New = Registrant.bHasChanged ? OuterRegister(Registrant) : Old;
297   Вызывает Reload.NotifyChange(New, Old)
```

<a id="sym-1242888"></a>

## TDeferredRegistry::EmptyRegistrations

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 305 · function

```
void TDeferredRegistry::EmptyRegistrations()
```

AST · строки 305–309

```
307 Объявляет — TArray<FRegistrant> Local(MoveTemp(Registrations));
308 Записывает в ProcessedRegistrations значение 0
```

<a id="sym-1242889"></a>

## TDeferredRegistry::UpdateSingletons

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 314 · function

```
void TDeferredRegistry::UpdateSingletons(TInfo & NewInfo,const TInfo & OldInfo)
```

AST · строки 314–318

```
316 Записывает в NewInfo.InnerSingleton значение OldInfo.InnerSingleton
317 Записывает в NewInfo.OuterSingleton значение OldInfo.OuterSingleton
```

<a id="sym-1242890"></a>

## TDeferredRegistry::Get

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 323 · function

```
TDeferredRegistry & TDeferredRegistry::Get()
```

Границы Ctags · строки 323–327

```
325 Объявляет — static TDeferredRegistry Registry;
326 Возвращает Registry
```

<a id="sym-1242891"></a>

## TDeferredRegistry::GetRegistryName

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 330 · prototype

```
const TCHAR * TDeferredRegistry::GetRegistryName()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1243.md#sym-1242894) · [вариант 2](symbols-1243.md#sym-1242895) · [вариант 3](symbols-1243.md#sym-1242896) · [вариант 4](symbols-1243.md#sym-1242897)

<a id="sym-1242892"></a>

## TDeferredRegistry::InnerRegister

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 344 · function

```
TDeferredRegistry<FClassRegistrationInfo>::TType * TDeferredRegistry::InnerRegister(const TDeferredRegistry<FClassRegistrationInfo>::FRegistrant & Registrant)
```

AST · строки 344–350

```
346 Вызывает LLM_DEFINE_STATIC_TAG(UObject_TDeferredRegistry)
347 Вызывает LLM_SCOPE(ELLMTag::UObject)
348 Вызывает LLM_SCOPE_BYTAG(UObject_TDeferredRegistry)
349 Возвращает Registrant.RegisterFn(ETypeConstructPhase::Inner)
```

<a id="sym-1242893"></a>

## TDeferredRegistry::UpdateSingletons

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 355 · function

```
void TDeferredRegistry::UpdateSingletons(FClassRegistrationInfo & NewInfo,const FClassRegistrationInfo & OldInfo)
```

AST · строки 355–359

```
357 Записывает в NewInfo.InnerSingleton значение nullptr
358 Записывает в NewInfo.OuterSingleton значение nullptr
```

<a id="sym-1242894"></a>

## TDeferredRegistry::GetRegistryName

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 362 · function

```
const TCHAR * TDeferredRegistry::GetRegistryName()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_WITH_CONSTINIT_UOBJECT
#if WITH_RELOAD
```

Возвращает результат TEXT с аргументами "UClass". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает TEXT("UClass")
```

<a id="sym-1242895"></a>

## TDeferredRegistry::GetRegistryName

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 363 · function

```
const TCHAR * TDeferredRegistry::GetRegistryName()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_WITH_CONSTINIT_UOBJECT
#if WITH_RELOAD
```

Возвращает результат TEXT с аргументами "UEnum". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает TEXT("UEnum")
```

<a id="sym-1242896"></a>

## TDeferredRegistry::GetRegistryName

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 364 · function

```
const TCHAR * TDeferredRegistry::GetRegistryName()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_WITH_CONSTINIT_UOBJECT
#if WITH_RELOAD
```

Возвращает результат TEXT с аргументами "UScriptStruct". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–364

```
364 Возвращает TEXT("UScriptStruct")
```

<a id="sym-1242897"></a>

## TDeferredRegistry::GetRegistryName

Source/Runtime/CoreUObject/Private/UObject/DeferredRegistry.h, строка 365 · function

```
const TCHAR * TDeferredRegistry::GetRegistryName()
```

Внешние ветви препроцессора по исходному тексту

```
#if !UE_WITH_CONSTINIT_UOBJECT
#if WITH_RELOAD
```

Возвращает результат TEXT с аргументами "UPackage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–365

```
365 Возвращает TEXT("UPackage")
```

<a id="sym-1242898"></a>

## UE::FDynamicallyTypedValue::NullType

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 5 · function

```
UE::FDynamicallyTypedValueType & UE::FDynamicallyTypedValue::NullType()
```

Границы Ctags · строки 5–33

```
7 Операция — struct FNullType : FDynamicallyTypedValueType { FNullType(): FDynamicallyTypedValueType(0, 0, EContainsReferences::DoesNot) {} virtual void MarkReachable(FReferenceCollector& Collector) override {} virtual void MarkValueReachable(void* Data, FReferenceCollector& Collector) const override {} virtual void InitializeValue(void* Data) const override {} virtual void InitializeValueFrom(void* DestData, const void* SourceData, const UE::Verse::FRuntimeType& SourceType) const override {} virtual void InitializeValueFromCopy(void* DestData, const void* SourceData) const override {} virtual void DestroyValue(void* Data) const override {} #if WITH_VERSE_VM virtual ::Verse::VValue ToVValue(::Verse::FAllocationContext Context, const void* Data) const override { return {}; } #endif virtual void SerializeValue(FStructuredArchive::FSlot Slot, void* Data, const void* DefaultData) const override {} virtual uint32 GetValueHash(const void* Data) const override { return 0; } virtual bool AreIdentical(const void* DataA, const void* DataB) const override { return true; } virtual void ForEachSubobject(const void* Data, TFunctionRef<void(const UObject*)> ObjectFunc) const {}; }
31 Объявляет — static FNullType Singleton;
32 Возвращает Singleton
```

<a id="sym-1242899"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::FNullType

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 9 · function

```
UE::FDynamicallyTypedValue::NullType::FNullType::FNullType()
```

AST · строки 9–9

```
9 Инициализирует — : FDynamicallyTypedValueType(0, 0, EContainsReferences::DoesNot)
9 Пустое тело функции.
```

<a id="sym-1242900"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::MarkReachable

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 11 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::MarkReachable(FReferenceCollector & Collector)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1242901"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::MarkValueReachable

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 12 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::MarkValueReachable(void * Data,FReferenceCollector & Collector) const
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1242902"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::InitializeValue

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 14 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::InitializeValue(void * Data) const
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1242903"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::InitializeValueFrom

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 15 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::InitializeValueFrom(void * DestData,const void * SourceData,const UE::Verse::FRuntimeType & SourceType) const
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1242904"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::InitializeValueFromCopy

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 16 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::InitializeValueFromCopy(void * DestData,const void * SourceData) const
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1242905"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::DestroyValue

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 17 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::DestroyValue(void * Data) const
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1242906"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::ToVValue

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 20 · function

```
::Verse::VValue UE::FDynamicallyTypedValue::NullType::FNullType::ToVValue(::Verse::FAllocationContext Context,const void * Data) const
```

AST · строки 20–20

```
20 Возвращает {}
```

<a id="sym-1242907"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::SerializeValue

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 23 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::SerializeValue(FStructuredArchive::FSlot Slot,void * Data,const void * DefaultData) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1242908"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::GetValueHash

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 25 · function

```
uint32 UE::FDynamicallyTypedValue::NullType::FNullType::GetValueHash(const void * Data) const
```

AST · строки 25–25

```
25 Возвращает 0
```

<a id="sym-1242909"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::AreIdentical

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 26 · function

```
bool UE::FDynamicallyTypedValue::NullType::FNullType::AreIdentical(const void * DataA,const void * DataB) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1242910"></a>

## UE::FDynamicallyTypedValue::NullType::FNullType::ForEachSubobject

Source/Runtime/CoreUObject/Private/UObject/DynamicallyTypedValue.cpp, строка 28 · function

```
void UE::FDynamicallyTypedValue::NullType::FNullType::ForEachSubobject(const void * Data,TFunctionRef<void (const UObject *)> ObjectFunc) const
```

Границы Ctags · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1242911"></a>

## FEditPropertyChain::SetActivePropertyNode

Source/Runtime/CoreUObject/Private/UObject/EditPropertyChain.cpp, строка 19 · function

```
bool FEditPropertyChain::SetActivePropertyNode(FProperty * NewActiveProperty)
```

AST · строки 19–31

```
21 Объявляет — bool bResult = false;
23 Объявляет — TDoubleLinkedListNode* PropertyNode = FindNode(NewActiveProperty);
24 Если ( PropertyNode != NULL )
26   Записывает в ActivePropertyNode значение PropertyNode
27   Записывает в bResult значение true
30 Возвращает bResult
```

<a id="sym-1242912"></a>

## FEditPropertyChain::SetActiveMemberPropertyNode

Source/Runtime/CoreUObject/Private/UObject/EditPropertyChain.cpp, строка 42 · function

```
bool FEditPropertyChain::SetActiveMemberPropertyNode(FProperty * NewActiveMemberProperty)
```

AST · строки 42–54

```
44 Объявляет — bool bResult = false;
46 Объявляет — TDoubleLinkedListNode* PropertyNode = FindNode(NewActiveMemberProperty);
47 Если ( PropertyNode != NULL )
49   Записывает в ActiveMemberPropertyNode значение PropertyNode
50   Записывает в bResult значение true
53 Возвращает bResult
```

<a id="sym-1242913"></a>

## FEditPropertyChain::IsArchetypeInstanceAffected

Source/Runtime/CoreUObject/Private/UObject/EditPropertyChain.cpp, строка 56 · function

```
bool FEditPropertyChain::IsArchetypeInstanceAffected(UObject * InInstance) const
```

AST · строки 56–59

```
58 Возвращает !bFilterAffectedInstances || AffectedInstances.Contains(InInstance)
```

<a id="sym-1242914"></a>

## FEditPropertyChain::GetActiveNode

Source/Runtime/CoreUObject/Private/UObject/EditPropertyChain.cpp, строка 64 · function

```
FEditPropertyChain::TDoubleLinkedListNode * FEditPropertyChain::GetActiveNode() const
```

AST · строки 64–67

```
66 Возвращает ActivePropertyNode
```

<a id="sym-1242915"></a>

## FEditPropertyChain::GetActiveMemberNode

Source/Runtime/CoreUObject/Private/UObject/EditPropertyChain.cpp, строка 74 · function

```
FEditPropertyChain::TDoubleLinkedListNode * FEditPropertyChain::GetActiveMemberNode() const
```

AST · строки 74–77

```
76 Возвращает ActiveMemberPropertyNode
```

<a id="sym-1242916"></a>

## FEditPropertyChain::SetListSize

Source/Runtime/CoreUObject/Private/UObject/EditPropertyChain.cpp, строка 87 · function

```
void FEditPropertyChain::SetListSize(int32 NewListSize)
```

AST · строки 87–126

```
89 Объявляет — int32 PreviousListSize = Num();
90 Вызывает TDoubleLinkedList<FProperty*>::SetListSize(NewListSize)
92 Если ( Num() == 0 )
94   Записывает в ActivePropertyNode значение ActiveMemberPropertyNode = NULL
96 Иначе
96   Если ( PreviousListSize != NewListSize )
101     Если ( ActivePropertyNode == NULL )
103       Записывает в ActivePropertyNode значение GetTail()
107     Если ( ActivePropertyNode != NULL )
110       Объявляет — TDoubleLinkedListNode* PropertyNode = ActivePropertyNode;
113       Цикл — for ( TIterator It(PropertyNode); It; --It )
116         Если (It->GetOwner<UClass>() != nullptr)
118           Записывает в PropertyNode значение It.GetNode()
119           Выходит из ближайшего цикла или switch — break;
123       Записывает в ActiveMemberPropertyNode значение PropertyNode
```

<a id="sym-1242917"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY(LogEnum)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1242918"></a>

## UEnum::FNameData::~FNameData

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 28 · function

```
UEnum::FNameData::~FNameData()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 28–31

```
30 Вызывает Empty()
```

<a id="sym-1242919"></a>

## UEnum::FNameData::DeleteNames

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 33 · function

```
void UEnum::FNameData::DeleteNames()
```

Границы Ctags · строки 33–41

```
35 Объявляет — const bool bDeleteNames = (TaggedNames & TagDynamic) == TagDynamic;
36 Если (bDeleteNames)
38   Вызывает FMemory::Free(reinterpret_cast<void*>(TaggedNames & MaskPointer))
40 Записывает в TaggedNames значение 0
```

<a id="sym-1242920"></a>

## UEnum::FNameData::DeleteValues

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 43 · function

```
void UEnum::FNameData::DeleteValues()
```

Границы Ctags · строки 43–51

```
45 Объявляет — const bool bDeleteValues = (TaggedValues & TagDynamic) == TagDynamic;
46 Если (bDeleteValues)
48   Вызывает FMemory::Free(reinterpret_cast<void*>(TaggedValues & MaskPointer))
50 Записывает в TaggedValues значение 0
```

<a id="sym-1242921"></a>

## UEnum::FNameData::AllocateNames

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 53 · function

```
FName * UEnum::FNameData::AllocateNames(int32 InNum)
```

Границы Ctags · строки 53–59

```
55 Вызывает checkfSlow(TaggedNames == 0 || ((TaggedNames & MaskPointer) != TagDynamic), TEXT("AllocateNames should only be called when names are unallocated or statically allocated"))
56 Объявляет — FName* TmpNames = (FName*)FMemory::Malloc(sizeof(FName) * InNum);
57 Записывает в TaggedNames значение (UPTRINT)TmpNames | TagDynamic
58 Возвращает TmpNames
```

<a id="sym-1242922"></a>

## UEnum::FNameData::AllocateValues

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 60 · function

```
int64 * UEnum::FNameData::AllocateValues(int32 InNum)
```

Границы Ctags · строки 60–66

```
62 Вызывает checkfSlow(TaggedValues == 0 || ((TaggedValues & MaskPointer) != TagDynamic), TEXT("AllocateValues should only be called when values are unallocated or statically allocated"))
63 Объявляет — int64* Values = (int64*)FMemory::Malloc(sizeof(int64) * InNum);
64 Записывает в TaggedValues значение (UPTRINT)Values | TagDynamic
65 Возвращает Values
```

<a id="sym-1242923"></a>

## UEnum::FNameData::Empty

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 68 · function

```
void UEnum::FNameData::Empty()
```

Границы Ctags · строки 68–73

```
70 Вызывает DeleteNames()
71 Вызывает DeleteValues()
72 Записывает в NumValues значение 0
```

<a id="sym-1242924"></a>

## UEnum::FNameData::InitializeFromCompiledInData

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 76 · function

```
void UEnum::FNameData::InitializeFromCompiledInData()
```

Границы Ctags · строки 76–86

```
78 Вызывает checkfSlow((TaggedNames & MaskPointer) == TaggedNames, TEXT("InitializeFromCompiledInData should only be called when names are statically allocated"))
79 Объявляет — const UTF8CHAR* const* StaticNames = StaticNamesUTF8;
80 Объявляет — FName* TmpNames = AllocateNames(NumValues);
82 Цикл — for (int32 i=0; i < NumValues; ++i)
84   Записывает в TmpNames[i] значение FName(StaticNames[i])
```

<a id="sym-1242925"></a>

## UEnum::FNameData::Initialize

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 90 · function

```
void UEnum::FNameData::Initialize(const TArray<FName> & InNames)
```

Границы Ctags · строки 90–101

```
92 Вызывает check(NumValues == 0)
93 Записывает в NumValues значение InNames.Num()
94 Объявляет — FName* TmpNames = AllocateNames(InNames.Num());
95 Объявляет — int64* TmpValues = AllocateValues(InNames.Num());
96 Цикл — for (int32 i=0; i < NumValues; ++i)
98   Записывает в TmpNames[i] значение InNames[i]
99   Записывает в TmpValues[i] значение i
```

<a id="sym-1242926"></a>

## UEnum::FNameData::Initialize

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 104 · function

```
void UEnum::FNameData::Initialize(const TArray<TPair<FName,uint8>> & InNames)
```

Границы Ctags · строки 104–115

```
106 Вызывает check(NumValues == 0)
107 Записывает в NumValues значение InNames.Num()
108 Объявляет — FName* TmpNames = AllocateNames(InNames.Num());
109 Объявляет — int64* TmpValues = AllocateValues(InNames.Num());
110 Цикл — for (int32 i=0; i < NumValues; ++i)
112   Записывает в TmpNames[i] значение InNames[i].Key
113   Записывает в TmpValues[i] значение InNames[i].Value
```

<a id="sym-1242927"></a>

## UEnum::FNameData::Initialize

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 118 · function

```
void UEnum::FNameData::Initialize(const TArray<TPair<FName,int64>> & InNames)
```

Границы Ctags · строки 118–129

```
120 Вызывает check(NumValues == 0)
121 Записывает в NumValues значение InNames.Num()
122 Объявляет — FName* TmpNames = AllocateNames(InNames.Num());
123 Объявляет — int64* TmpValues = AllocateValues(InNames.Num());
124 Цикл — for (int32 i=0; i < NumValues; ++i)
126   Записывает в TmpNames[i] значение InNames[i].Key
127   Записывает в TmpValues[i] значение InNames[i].Value
```

<a id="sym-1242928"></a>

## UEnum::FNameData::InitializeWithPlaceholder

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 132 · function

```
void UEnum::FNameData::InitializeWithPlaceholder(const TArray<TPair<FName,int64>> & InNames,int64 MaxValue)
```

Границы Ctags · строки 132–145

```
134 Вызывает check(NumValues == 0)
135 Записывает в NumValues значение InNames.Num()
136 Объявляет — FName* TmpNames = AllocateNames(InNames.Num() + 1);
137 Объявляет — int64* TmpValues = AllocateValues(InNames.Num() + 1);
138 Цикл — for (int32 i=0; i < NumValues; ++i)
140   Записывает в TmpNames[i] значение InNames[i].Key
141   Записывает в TmpValues[i] значение InNames[i].Value
143 Записывает в TmpNames[NumValues] значение FName()
144 Записывает в TmpValues[NumValues] значение MaxValue
```

<a id="sym-1242929"></a>

## UEnum::FNameData::MakeValuesSequentialFromZero

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 148 · function

```
void UEnum::FNameData::MakeValuesSequentialFromZero()
```

Границы Ctags · строки 148–179

```
150 Объявляет — bool bChange = false;
151 Объявляет — TConstArrayView<int64> Values = GetValues();
152 Цикл — for (int32 i=0; i < NumValues; ++i)
154   Если (Values[i] != i)
156     Записывает в bChange значение true
157     Выходит из ближайшего цикла или switch — break;
161 Если (bChange)
163   Объявляет — int64* TmpValues = nullptr;
164   Если ((TaggedValues & TagDynamic) == 0)
167     Записывает в TmpValues значение AllocateValues(NumValues)
169   Иначе
172     Записывает в TmpValues значение reinterpret_cast<int64*>(TaggedValues & MaskPointer)
174   Цикл — for (int32 i=0; i < NumValues; ++i)
176     Записывает в TmpValues[i] значение i
```

<a id="sym-1242930"></a>

## UEnum::FNameData::UsePlaceholder

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 181 · function

```
void UEnum::FNameData::UsePlaceholder(FName InName,int64 InValue)
```

Границы Ctags · строки 181–187

```
183 Объявляет — FName* FNames = reinterpret_cast<FName*>(TaggedNames & MaskPointer);
184 Записывает в FNames[NumValues] значение InName
185 Вызывает check(reinterpret_cast<int64*>(TaggedValues & MaskPointer)[NumValues] == InValue)
186 Операция — ++NumValues
```

<a id="sym-1242931"></a>

## UEnum::FNameData::DiscardPlaceholder

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 189 · function

```
void UEnum::FNameData::DiscardPlaceholder()
```

Границы Ctags · строки 189–192

```
191 Обновляет NumValues операцией -= с 1
```

<a id="sym-1242932"></a>

## UEnum::UEnum

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 194 · function

```
UEnum::UEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 194–201

```
195 Инициализирует — : UField(ObjectInitializer) , CppType() , CppForm(ECppForm::Regular) , UnderlyingType(EUnderlyingType::int64) , EnumDisplayNameFn( nullptr )
200 Пустое тело функции.
```

<a id="sym-1242933"></a>

## UEnum::~UEnum

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 203 · function

```
UEnum::~UEnum()
```

Передаёт управление DestructItem с аргументами &CppType. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает DestructItem(&CppType)
```

<a id="sym-1242934"></a>

## UEnum::Serialize

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 208 · function

```
void UEnum::Serialize(FArchive & Ar)
```

AST · строки 208–287

```
210 Вызывает Ar.UsingCustomVersion(FCoreObjectVersion::GUID)
211 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
213 Вызывает Super::Serialize(Ar)
214 Если (Ar.IsLoading())
216   Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
217     Вызывает checkf(!HasAnyInternalFlags(EInternalObjectFlags::Native), TEXT("Shouldn't be loading data into a compiled-in enum %s"), *GetPathName())
219   Если (Ar.UEVer() < VER_UE4_TIGHTLY_PACKED_ENUMS)
221     Объявляет — TArray<FName> TempNames;
222     Операция — Ar << TempNames
223     Вызывает Names.Initialize(TempNames)
225   Иначе
225     Если (Ar.CustomVer(FCoreObjectVersion::GUID) < FCoreObjectVersion::EnumProperties)
227       Объявляет — TArray<TPair<FName, uint8>> OldNames;
228       Операция — Ar << OldNames
229       Вызывает Names.Initialize(OldNames)
231     Иначе
234       Объявляет — TArray<TPair<FName, int64>> TempNames;
235       Объявляет — int32 Num = 0;
236       Операция — Ar << Num
237       Вызывает TempNames.AddZeroed(Num)
238       Перебор — for (TPair<FName, int64>& Pair : TempNames)
240         Операция — Ar << Pair
242       Вызывает Names.Initialize(TempNames)
245 Иначе
247   Объявляет — int32 Num = Names.Num();
248   Операция — Ar << Num
249   Перебор — for (TPair<FName, int64> Pair : Names)
251     Операция — Ar << Pair
255 Если (Ar.UEVer() < VER_UE4_ENUM_CLASS_SUPPORT)
257   Объявляет — bool bIsNamespace;
258   Операция — Ar << bIsNamespace
259   Записывает в CppForm значение bIsNamespace ? ECppForm::Namespaced : ECppForm::Regular
261 Иначе
263   Объявляет — uint8 EnumTypeByte = (uint8)CppForm;
264   Операция — Ar << EnumTypeByte
265   Записывает в CppForm значение (ECppForm)EnumTypeByte
268 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::EnumUnderlyingType)
270   Объявляет — uint8 UnderlyingTypeByte = (uint8)UnderlyingType;
271   Операция — Ar << UnderlyingTypeByte
272   Записывает в UnderlyingType значение (EUnderlyingType)UnderlyingTypeByte
275 Если (Ar.IsLoading() || Ar.IsSaving())
278   Если ((Ar.GetPortFlags() & PPF_Duplicate) // and we're loading it from already serialized base. && Ar.IsLoading())
283     Вызывает RenameNamesAfterDuplication()
285   Вызывает AddNamesToPrimaryList()
```

<a id="sym-1242935"></a>

## UEnum::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 289 · function

```
void UEnum::BeginDestroy()
```

AST · строки 289–294

```
291 Вызывает RemoveNamesFromPrimaryList()
293 Вызывает Super::BeginDestroy()
```

<a id="sym-1242936"></a>

## UEnum::GetBaseEnumNameOnDuplication

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 296 · function

```
FString UEnum::GetBaseEnumNameOnDuplication() const
```

AST · строки 296–309

```
299 Объявляет — FString BaseEnumName = GetNameByIndex(Names.Num() - 1).ToString();
302 Объявляет — const int32 DoubleColonPos = BaseEnumName.Find(TEXT("::"), ESearchCase::CaseSensitive);
303 Вызывает check(DoubleColonPos != INDEX_NONE)
306 Вызывает BaseEnumName.LeftChopInline(BaseEnumName.Len() - DoubleColonPos, EAllowShrinking::No)
308 Возвращает BaseEnumName
```

<a id="sym-1242937"></a>

## UEnum::RenameNamesAfterDuplication

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 311 · function

```
void UEnum::RenameNamesAfterDuplication()
```

AST · строки 311–329

```
313 Если (Names.Num() != 0)
316   Объявляет — FString BaseEnumName = GetBaseEnumNameOnDuplication();
319   Объявляет — FString ThisName = GetName();
322   Перебор — for (FName& Name : Names.GetMutableNames())
324     Объявляет — FString NameString = Name.ToString();
325     Вызывает NameString.ReplaceInline(*BaseEnumName, *ThisName)
326     Записывает в Name значение FName(*NameString)
```

<a id="sym-1242938"></a>

## UEnum::ResolveEnumerator

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 331 · function

```
int64 UEnum::ResolveEnumerator(FArchive & Ar,int64 EnumeratorIndex) const
```

AST · строки 331–334

```
333 Возвращает EnumeratorIndex
```

<a id="sym-1242939"></a>

## UEnum::GenerateFullEnumName

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 336 · function

```
FString UEnum::GenerateFullEnumName(const TCHAR * InEnumName) const
```

AST · строки 336–344

```
338 Если (GetCppForm() == ECppForm::Regular || IsFullEnumName(InEnumName))
340   Возвращает InEnumName
343 Возвращает FString::Printf(TEXT("%s::%s"), *GetName(), InEnumName)
```

<a id="sym-1242940"></a>

## UEnum::GetNameByIndex

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 346 · function

```
FName UEnum::GetNameByIndex(int32 Index) const
```

AST · строки 346–354

```
348 Если (Names.IsValidIndex(Index))
350   Возвращает Names[Index].Key
353 Возвращает NAME_None
```

<a id="sym-1242941"></a>

## UEnum::GetNameByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 356 · function

```
FName UEnum::GetNameByValue(int64 InValue) const
```

AST · строки 356–367

```
358 Перебор — for (const TPair<FName, int64>& Kvp : Names)
360   Если (Kvp.Value == InValue)
362     Возвращает Kvp.Key
366 Возвращает NAME_None
```

<a id="sym-1242942"></a>

## UEnum::GetIndexByName

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 369 · function

```
int32 UEnum::GetIndexByName(const FName InName,EGetByNameFlags Flags) const
```

AST · строки 369–387

```
371 Объявляет — ENameCase ComparisonMethod = !!(Flags & EGetByNameFlags::CaseSensitive) ? ENameCase::CaseSensitive : ENameCase::IgnoreCase;
374 Объявляет — const int32 Count = Names.Num();
375 Цикл — for (int32 Counter = 0; Counter < Count; ++Counter)
377   Если (Names[Counter].Key.IsEqual(InName, ComparisonMethod))
379     Возвращает Counter
384 Объявляет — int32 Result = GetIndexByNameString(InName.ToString(), Flags);
386 Возвращает Result
```

<a id="sym-1242943"></a>

## UEnum::GetValueByName

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 389 · function

```
int64 UEnum::GetValueByName(FName InName,EGetByNameFlags Flags) const
```

AST · строки 389–400

```
392 Объявляет — const int32 EnumIndex = GetIndexByName(InName, Flags);
394 Если (EnumIndex != INDEX_NONE)
396   Возвращает GetValueByIndex(EnumIndex)
399 Возвращает INDEX_NONE
```

<a id="sym-1242944"></a>

## UEnum::GetValueOrBitfieldFromString

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 402 · function

```
int64 UEnum::GetValueOrBitfieldFromString(FStringView InString,EGetByNameFlags LookupFlags) const
```

AST · строки 402–433

```
404 Объявляет — bool bSuccess = true;
405 Объявляет — int64 Result = 0;
407 Вызывает UE::String::ParseTokens( InString, TEXTVIEW("|"), [this, &bSuccess, &Result, LookupFlags](FStringView Flag) { if (!bSuccess) { return; } FName FlagName(Flag); int32 FlagIndex = GetIndexByName(FlagName, LookupFlags); if (FlagIndex != INDEX_NONE) { Result |= GetValueByName(FlagName); } else { bSuccess = false; } }, UE::String::EParseTokensOptions::SkipEmpty | UE::String::EParseTokensOptions::Trim )
432 Возвращает bSuccess ? Result : INDEX_NONE
```

<a id="sym-1242945"></a>

## UEnum::GetValueOrBitfieldFromString::__anon130aa2e70102

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 411 · function

```
UEnum::GetValueOrBitfieldFromString::__anon130aa2e70102(FStringView Flag)
```

Лямбда AST · строки 411–428

```
410 Захват лямбды — [this, &bSuccess, &Result, LookupFlags]
412 Если (!bSuccess)
414   Завершает вызов без значения
417 Объявляет — FName FlagName(Flag);
419 Объявляет — int32 FlagIndex = GetIndexByName(FlagName, LookupFlags);
420 Если (FlagIndex != INDEX_NONE)
422   Обновляет Result операцией |= с GetValueByName(FlagName)
424 Иначе
426   Записывает в bSuccess значение false
```

<a id="sym-1242946"></a>

## UE::GetMaxEnumValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 438 · function

```
int64 UE::GetMaxEnumValue(const NamesCollection & InNamesAndValues,EEnumFlags InFlags)
```

AST · строки 438–476

```
440 Объявляет — int32 NamesNum = InNamesAndValues.Num();
441 Если (NamesNum == 0)
443   Возвращает 0
446 Если (EnumHasAnyFlags(InFlags, EEnumFlags::Flags))
449   Объявляет — int64 MaxFlag = 0;
450   Перебор — for (const TPair<FName, int64>& NameAndValue : InNamesAndValues)
452     Объявляет — int64 EnumeratorValue = NameAndValue.Value;
453     Если (FMath::IsPowerOfTwo(EnumeratorValue))
455       Обновляет MaxFlag операцией |= с EnumeratorValue
459   Возвращает MaxFlag
461 Иначе
463   Объявляет — int64 MaxValue = InNamesAndValues[0].Value;
464   Цикл — for (int32 i = 1; i < NamesNum; ++i)
466     Объявляет — int64 CurrentValue = InNamesAndValues[i].Value;
467     Если (CurrentValue > MaxValue)
469       Записывает в MaxValue значение CurrentValue
473   Возвращает MaxValue
```

<a id="sym-1242947"></a>

## UEnum::GetMaxEnumValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 479 · function

```
int64 UEnum::GetMaxEnumValue(const TArray<TPair<FName,int64>> & InNamesAndValues,EEnumFlags InFlags)
```

Возвращает результат UE::GetMaxEnumValue с аргументами InNamesAndValues, InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–482

```
481 Возвращает UE::GetMaxEnumValue(InNamesAndValues, InFlags)
```

<a id="sym-1242948"></a>

## UEnum::GetMaxEnumValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 484 · function

```
int64 UEnum::GetMaxEnumValue() const
```

Возвращает результат UE::GetMaxEnumValue с аргументами Names, EnumFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает UE::GetMaxEnumValue(Names, EnumFlags)
```

<a id="sym-1242949"></a>

## UEnum::IsValidEnumValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 489 · function

```
bool UEnum::IsValidEnumValue(int64 InValue) const
```

AST · строки 489–502

```
491 Объявляет — int32 NamesNum = Names.Num();
492 Цикл — for (int32 i = 0; i < NamesNum; ++i)
494   Объявляет — int64 CurrentValue = Names[i].Value;
495   Если (CurrentValue == InValue)
497     Возвращает true
501 Возвращает false
```

<a id="sym-1242950"></a>

## UEnum::IsValidEnumValueOrBitfield

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 504 · function

```
bool UEnum::IsValidEnumValueOrBitfield(int64 InValue) const
```

AST · строки 504–538

```
506 Если (!EnumHasAnyFlags(EnumFlags, EEnumFlags::Flags))
508   Возвращает IsValidEnumValue(InValue)
513 Объявляет — int32 NamesNum = Names.Num() - 1;
514 Объявляет — int32 NameIndex = 0;
515 Цикл — for (;;)
518   Если (InValue == 0)
520     Возвращает true
524   Если (NameIndex == NamesNum)
526     Возвращает false
530   Объявляет — int64 EnumeratorValue = Names[NameIndex].Value;
531   Если (FMath::IsPowerOfTwo(EnumeratorValue))
533     Обновляет InValue операцией &= с ~EnumeratorValue
536   Операция — ++NameIndex
```

<a id="sym-1242951"></a>

## UEnum::IsValidEnumName

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 540 · function

```
bool UEnum::IsValidEnumName(FName InName) const
```

AST · строки 540–553

```
542 Объявляет — int32 NamesNum = Names.Num();
543 Цикл — for (int32 i = 0; i < NamesNum; ++i)
545   Объявляет — FName CurrentName = Names[i].Key;
546   Если (CurrentName == InName)
548     Возвращает true
552 Возвращает false
```

<a id="sym-1242952"></a>

## UEnum::AddNamesToPrimaryList

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 555 · function

```
void UEnum::AddNamesToPrimaryList()
```

AST · строки 555–572

```
557 Объявляет — FWriteScopeLock ScopeLock(AllEnumNamesLock);
558 Записывает в EnumPackage значение GetPackage()->GetFName()
559 Объявляет — TMap<FName, UEnum*>& PackageEnumValues = AllEnumNames.FindOrAdd(EnumPackage);
560 Перебор — for (FName Name : Names.GetNames())
562   Объявляет — UEnum* Enum = PackageEnumValues.FindRef(Name);
563   Если (Enum == nullptr || Enum->HasAnyFlags(RF_NewerVersionExists))
565     Вызывает PackageEnumValues.Add(Name, this)
567   Иначе
567     Если (Enum != this && Enum->GetOutermost() != GetTransientPackage())
569       Вызывает UE_LOGF(LogEnum, Warning, "Enum name collision: '%ls' is in both '%ls' and '%ls'", *Name.ToString(), *GetPathName(), *Enum->GetPathName())
```

<a id="sym-1242953"></a>

## UEnum::RemoveNamesFromPrimaryList

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 574 · function

```
void UEnum::RemoveNamesFromPrimaryList()
```

AST · строки 574–593

```
576 Объявляет — FWriteScopeLock ScopeLock(AllEnumNamesLock);
577 Объявляет — TMap<FName, UEnum*>* PackageEnumValues = AllEnumNames.Find(EnumPackage);
578 Если (PackageEnumValues != nullptr)
580   Перебор — for (FName Name : Names.GetNames())
582     Объявляет — UEnum* Enum = PackageEnumValues->FindRef(Name);
583     Если (Enum == this)
585       Вызывает PackageEnumValues->Remove(Name)
588   Если (PackageEnumValues->Num() == 0)
590     Вызывает AllEnumNames.Remove(EnumPackage)
```

<a id="sym-1242954"></a>

## UEnum::LookupAllEnumNamesWithOptions

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 595 · function

```
UEnum * UEnum::LookupAllEnumNamesWithOptions(FName PackageName,EFindFirstObjectOptions Options,TFunctionRef<bool (FName)> CompareNameFunction)
```

AST · строки 595–661

```
597 Объявляет — UEnum* TheEnum = nullptr;
598 Объявляет — bool bLastFoundEnumWasNative = false;
600 Объявляет — auto LookupAllEnumNamesInPackageWithOptions = [Options, &CompareNameFunction, &bLastFoundEnumWasNative](UEnum*& OutEnum, FName CurrentPackageName, const TMap<FName, UEnum*>& EnumNameToUEnumMap) { bool bIsNativePackageOrDontCare = !(Options & EFindFirstObjectOptions::NativeFirst) || FPackageName::IsScriptPackage(FNameBuilder(CurrentPackageName)); for (const TPair<FName, UEnum*>& ValueNameToEnumPair : EnumNameToUEnumMap) { if (CompareNameFunction(ValueNameToEnumPair.Key)) { if (OutEnum) { if (!!(Options & EFindFirstObjectOptions::EnsureIfAmbiguous)) { ensureAlwaysMsgf(false, TEXT("Ambiguous results in LookupAllEnumNamesWithOptions: first enum found \"%s\" but it could also be: \"%s\""), *OutEnum->GetPathName(), *ValueNameToEnumPair.Value->GetPathName()); } if (bIsNativePackageOrDontCare && !bLastFoundEnumWasNative) { OutEnum = ValueNameToEnumPair.Value; bLastFoundEnumWasNative = bIsNativePackageOrDontCare; } } else { OutEnum = ValueNameToEnumPair.Value; bLastFoundEnumWasNative = bIsNativePackageOrDontCare; // If we don't want to check if the search is ambiguous and we don't care if the enum is native or not (or we do care and it's native), abort now if (!(Options & EFindFirstObjectOptions::EnsureIfAmbiguous) && bIsNativePackageOrDontCare) { break; } } } } };
637 Если (!PackageName.IsNone())
640   Объявляет — const TMap<FName, UEnum*>* EnumNameToUEnumMap = AllEnumNames.Find(PackageName);
641   Если (EnumNameToUEnumMap)
643     Вызывает LookupAllEnumNamesInPackageWithOptions(TheEnum, PackageName, *EnumNameToUEnumMap)
646 Иначе
649   Перебор — for (const TPair<FName, TMap<FName, UEnum*>>& PackageToValuesPair : AllEnumNames)
651     Вызывает LookupAllEnumNamesInPackageWithOptions(TheEnum, PackageToValuesPair.Key, PackageToValuesPair.Value)
653     Если (TheEnum && bLastFoundEnumWasNative && !(Options & EFindFirstObjectOptions::EnsureIfAmbiguous))
655       Выходит из ближайшего цикла или switch — break;
660 Возвращает TheEnum
```

<a id="sym-1242955"></a>

## UEnum::LookupAllEnumNamesWithOptions::__anon130aa2e70202

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 601 · function

```
UEnum::LookupAllEnumNamesWithOptions::__anon130aa2e70202(UEnum*& OutEnum, FName CurrentPackageName, const TMap<FName, UEnum*>& EnumNameToUEnumMap)
```

Лямбда AST · строки 601–635

```
600 Захват лямбды — [Options, &CompareNameFunction, &bLastFoundEnumWasNative]
602 Объявляет — bool bIsNativePackageOrDontCare = !(Options & EFindFirstObjectOptions::NativeFirst) || FPackageName::IsScriptPackage(FNameBuilder(CurrentPackageName));
604 Перебор — for (const TPair<FName, UEnum*>& ValueNameToEnumPair : EnumNameToUEnumMap)
606   Если (CompareNameFunction(ValueNameToEnumPair.Key))
608     Если (OutEnum)
610       Если (!!(Options & EFindFirstObjectOptions::EnsureIfAmbiguous))
612         Вызывает ensureAlwaysMsgf(false, TEXT("Ambiguous results in LookupAllEnumNamesWithOptions: first enum found \"%s\" but it could also be: \"%s\""), *OutEnum->GetPathName(), *ValueNameToEnumPair.Value->GetPathName())
616       Если (bIsNativePackageOrDontCare && !bLastFoundEnumWasNative)
618         Записывает в OutEnum значение ValueNameToEnumPair.Value
619         Записывает в bLastFoundEnumWasNative значение bIsNativePackageOrDontCare
622     Иначе
624       Записывает в OutEnum значение ValueNameToEnumPair.Value
625       Записывает в bLastFoundEnumWasNative значение bIsNativePackageOrDontCare
628       Если (!(Options & EFindFirstObjectOptions::EnsureIfAmbiguous) && bIsNativePackageOrDontCare)
630         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1242956"></a>

## UEnum::LookupEnumName

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 663 · function

```
int64 UEnum::LookupEnumName(FName PackageName,FName TestName,EFindFirstObjectOptions Options,UEnum ** OutFoundEnum)
```

AST · строки 663–700

```
665 Объявляет — FReadScopeLock ScopeLock(AllEnumNamesLock);
666 Объявляет — UEnum* TheEnum = nullptr;
667 Если (!PackageName.IsNone() && Options == EFindFirstObjectOptions::None)
669   Объявляет — TMap<FName, UEnum*>* PackageEnumValues = AllEnumNames.Find(PackageName);
670   Если (PackageEnumValues)
672     Записывает в TheEnum значение PackageEnumValues->FindRef(TestName)
675 Иначе
677   Если (Options == EFindFirstObjectOptions::None)
680     Перебор — for (const TPair<FName, TMap<FName, UEnum*>>& PackageToValuesPair : AllEnumNames)
682       Записывает в TheEnum значение PackageToValuesPair.Value.FindRef(TestName)
683       Если (TheEnum)
685         Выходит из ближайшего цикла или switch — break;
689   Иначе
691     Записывает в TheEnum значение LookupAllEnumNamesWithOptions(PackageName, Options, [TestName](FName EnumValueName) { return TestName == EnumValueName; })
695 Если (OutFoundEnum != nullptr)
697   Записывает в *OutFoundEnum значение TheEnum
699 Возвращает (TheEnum != nullptr) ? TheEnum->GetValueByName(TestName) : INDEX_NONE
```

<a id="sym-1242957"></a>

## UEnum::LookupEnumName::__anon130aa2e70302

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 691 · function

```
UEnum::LookupEnumName::__anon130aa2e70302(FName EnumValueName)
```

Лямбда AST · строки 691–691

```
691 Захват лямбды — [TestName]
691 Возвращает TestName == EnumValueName
```

<a id="sym-1242958"></a>

## UEnum::LookupEnumNameSlow

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 702 · function

```
int64 UEnum::LookupEnumNameSlow(FName PackageName,const TCHAR * InTestShortName,EFindFirstObjectOptions Options,UEnum ** OutFoundEnum)
```

AST · строки 702–716

```
704 Объявляет — FReadScopeLock ScopeLock(AllEnumNamesLock);
705 Объявляет — FName TestName(InTestShortName);
706 Объявляет — FString TestShortName(FString("::") + InTestShortName);
707 Объявляет — UEnum* TheEnum = LookupAllEnumNamesWithOptions(PackageName, Options, [TestName, &TestShortName](FName EnumValueName) { return TestName == EnumValueName || EnumValueName.ToString().Contains(TestShortName); });
709 Если (OutFoundEnum != nullptr)
711   Записывает в *OutFoundEnum значение TheEnum
713 Объявляет — int64 Result = (TheEnum != nullptr) ? TheEnum->GetValueByName(InTestShortName) : INDEX_NONE;
715 Возвращает Result
```

<a id="sym-1242959"></a>

## UEnum::LookupEnumNameSlow::__anon130aa2e70402

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 707 · function

```
UEnum::LookupEnumNameSlow::__anon130aa2e70402(FName EnumValueName)
```

Лямбда AST · строки 707–707

```
707 Захват лямбды — [TestName, &TestShortName]
707 Возвращает TestName == EnumValueName || EnumValueName.ToString().Contains(TestShortName)
```

<a id="sym-1242960"></a>

## UEnum::GenerateEnumPrefix

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 718 · function

```
FString UEnum::GenerateEnumPrefix() const
```

AST · строки 718–767

```
720 Объявляет — FString Prefix;
721 Если (Names.Num() > 0)
723   Вызывает Names[0].Key.ToString(Prefix)
728   Цикл — for (int32 NameIdx = 1; NameIdx < Names.Num(); NameIdx++)
730     Объявляет — FString EnumItemName = Names[NameIdx].Key.ToString();
733     Объявляет — int32 PrefixIdx = 0;
734     Цикл с условием — while (PrefixIdx < Prefix.Len() && PrefixIdx < EnumItemName.Len() && Prefix[PrefixIdx] == EnumItemName[PrefixIdx])
736       Операция — PrefixIdx++
740     Вызывает Prefix.LeftInline(PrefixIdx, EAllowShrinking::No)
744   Объявляет — int32 UnderscoreIdx = Prefix.Find(TEXT("_"), ESearchCase::CaseSensitive, ESearchDir::FromEnd);
747   Если (UnderscoreIdx > 0)
749     Вызывает Prefix.LeftInline(UnderscoreIdx, EAllowShrinking::No)
751   Иначе
756     Вызывает Prefix.Empty()
762 Если (Prefix.Len() == 0)
764   Записывает в Prefix значение GetName()
766 Возвращает Prefix
```

<a id="sym-1242961"></a>

## UEnum::GetNameStringByIndex

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 769 · function

```
FString UEnum::GetNameStringByIndex(int32 InIndex) const
```

AST · строки 769–788

```
771 Если (Names.IsValidIndex(InIndex))
773   Объявляет — FName EnumEntryName = GetNameByIndex(InIndex);
774   Если (CppForm == ECppForm::Regular)
776     Возвращает EnumEntryName.ToString()
780   Объявляет — FString EnumNameString(EnumEntryName.ToString());
781   Объявляет — int32 ScopeIndex = EnumNameString.Find(TEXT("::"), ESearchCase::CaseSensitive);
782   Если (ScopeIndex != INDEX_NONE)
784     Возвращает EnumNameString.Mid(ScopeIndex + 2)
787 Возвращает FString()
```

<a id="sym-1242962"></a>

## UEnum::GetNameStringByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 790 · function

```
FString UEnum::GetNameStringByValue(int64 Value) const
```

AST · строки 790–794

```
792 Объявляет — int32 Index = GetIndexByValue(Value);
793 Возвращает GetNameStringByIndex(Index)
```

<a id="sym-1242963"></a>

## __anon130aa2e70511::CreateStringFromValueOrBitfield

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 799 · function

```
FString __anon130aa2e70511::CreateStringFromValueOrBitfield(const UEnum * Enum,int64 InValue,NameGetterType && NameGetter)
```

AST · строки 799–818

```
801 Если (!Enum->HasAnyEnumFlags(EEnumFlags::Flags) || InValue == 0)
803   Возвращает NameGetter(InValue)
806 Объявляет — FString BitfieldString;
807 Объявляет — bool bWroteFirstFlag = false;
808 Цикл с условием — while (InValue != 0)
810   Объявляет — int64 NextValue = 1ll << FMath::CountTrailingZeros64(InValue);
811   Записывает в InValue значение InValue & ~NextValue
814   Вызывает BitfieldString.Appendf(TEXT("%s%s"), bWroteFirstFlag ? TEXT(" | ") : TEXT(""), *NameGetter(NextValue))
815   Записывает в bWroteFirstFlag значение true
817 Возвращает BitfieldString
```

<a id="sym-1242964"></a>

## UEnum::GetValueOrBitfieldAsString

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 821 · function

```
FString UEnum::GetValueOrBitfieldAsString(int64 InValue) const
```

AST · строки 821–831

```
823 Возвращает CreateStringFromValueOrBitfield( this, InValue, [this](int64 Value) { return GetNameStringByValue(Value); } )
```

<a id="sym-1242965"></a>

## UEnum::GetValueOrBitfieldAsString::__anon130aa2e70602

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 827 · function

```
UEnum::GetValueOrBitfieldAsString::__anon130aa2e70602(int64 Value)
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — [this]
828 Возвращает GetNameStringByValue(Value)
```

<a id="sym-1242966"></a>

## UEnum::GetValueOrBitfieldAsAuthoredNameString

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 833 · function

```
FString UEnum::GetValueOrBitfieldAsAuthoredNameString(int64 InValue) const
```

AST · строки 833–843

```
835 Возвращает CreateStringFromValueOrBitfield( this, InValue, [this](int64 Value) { return GetAuthoredNameStringByValue(Value); } )
```

<a id="sym-1242967"></a>

## UEnum::GetValueOrBitfieldAsAuthoredNameString::__anon130aa2e70702

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 839 · function

```
UEnum::GetValueOrBitfieldAsAuthoredNameString::__anon130aa2e70702(int64 Value)
```

Лямбда AST · строки 839–841

```
838 Захват лямбды — [this]
840 Возвращает GetAuthoredNameStringByValue(Value)
```

<a id="sym-1242968"></a>

## UEnum::GetValueOrBitfieldAsDisplayNameText

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 845 · function

```
FText UEnum::GetValueOrBitfieldAsDisplayNameText(int64 InValue) const
```

AST · строки 845–857

```
847 Возвращает FText::FromString( CreateStringFromValueOrBitfield( this, InValue, [this](int64 Value) { return GetDisplayNameTextByValue(Value).ToString(); } ) )
```

<a id="sym-1242969"></a>

## UEnum::GetValueOrBitfieldAsDisplayNameText::__anon130aa2e70802

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 852 · function

```
UEnum::GetValueOrBitfieldAsDisplayNameText::__anon130aa2e70802(int64 Value)
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — [this]
853 Возвращает GetDisplayNameTextByValue(Value).ToString()
```

<a id="sym-1242970"></a>

## UEnum::FindNameStringByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 859 · function

```
bool UEnum::FindNameStringByValue(FString & Out,int64 InValue) const
```

AST · строки 859–869

```
861 Объявляет — int32 Index = GetIndexByValue(InValue);
862 Если (Index == INDEX_NONE)
864   Возвращает false
867 Записывает в Out значение GetNameStringByIndex(Index)
868 Возвращает true
```

<a id="sym-1242971"></a>

## UEnum::GetDisplayNameTextByIndex

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 871 · function

```
FText UEnum::GetDisplayNameTextByIndex(int32 NameIndex) const
```

AST · строки 871–908

```
873 Объявляет — FString RawName = GetNameStringByIndex(NameIndex);
875 Если (RawName.IsEmpty())
877   Возвращает FText::GetEmpty()
880 Ветка препроцессора — #if WITH_EDITOR
882   Объявляет — static const FTextKey Namespace = TEXT("UObjectDisplayNames");
883   Объявляет — const FString Key = GetFullGroupName(false) + TEXT(".") + RawName;
885   Объявляет — FString NativeDisplayName;
886   Если (HasMetaData(TEXT("DisplayName"), NameIndex))
888     Записывает в NativeDisplayName значение GetMetaData(TEXT("DisplayName"), NameIndex)
890   Иначе
892     Объявляет — const FString AuthoredName = GetAuthoredNameStringByIndex(NameIndex);
893     Записывает в NativeDisplayName значение FName::NameToDisplayString(AuthoredName, false)
896   Если (!NativeDisplayName.IsEmpty())
898     Возвращает FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(NativeDisplayName))
902 Если (EnumDisplayNameFn)
904   Возвращает (*EnumDisplayNameFn)(NameIndex)
907 Возвращает FText::FromString(MoveTemp(RawName))
```

<a id="sym-1242972"></a>

## UEnum::GetDisplayNameTextByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 910 · function

```
FText UEnum::GetDisplayNameTextByValue(int64 Value) const
```

AST · строки 910–914

```
912 Объявляет — int32 Index = GetIndexByValue(Value);
913 Возвращает GetDisplayNameTextByIndex(Index)
```

<a id="sym-1242973"></a>

## UEnum::FindDisplayNameTextByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 916 · function

```
bool UEnum::FindDisplayNameTextByValue(FText & Out,int64 Value) const
```

AST · строки 916–926

```
918 Объявляет — int32 Index = GetIndexByValue(Value);
919 Если (Index == INDEX_NONE)
921   Возвращает false
924 Записывает в Out значение GetDisplayNameTextByIndex(Index)
925 Возвращает true
```

<a id="sym-1242974"></a>

## UEnum::GetAuthoredNameStringByIndex

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 928 · function

```
FString UEnum::GetAuthoredNameStringByIndex(int32 InIndex) const
```

Возвращает результат GetNameStringByIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает GetNameStringByIndex(InIndex)
```

<a id="sym-1242975"></a>

## UEnum::GetAuthoredNameStringByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 933 · function

```
FString UEnum::GetAuthoredNameStringByValue(int64 Value) const
```

AST · строки 933–937

```
935 Объявляет — int32 Index = GetIndexByValue(Value);
936 Возвращает GetAuthoredNameStringByIndex(Index)
```

<a id="sym-1242976"></a>

## UEnum::FindAuthoredNameStringByValue

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 939 · function

```
bool UEnum::FindAuthoredNameStringByValue(FString & Out,int64 Value) const
```

AST · строки 939–949

```
941 Объявляет — int32 Index = GetIndexByValue(Value);
942 Если (Index == INDEX_NONE)
944   Возвращает false
947 Записывает в Out значение GetAuthoredNameStringByIndex(Index)
948 Возвращает true
```

<a id="sym-1242977"></a>

## UEnum::GetIndexByNameString

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 951 · function

```
int32 UEnum::GetIndexByNameString(const FString & InSearchString,EGetByNameFlags Flags) const
```

AST · строки 951–1055

```
953 Объявляет — ENameCase NameComparisonMethod = !!(Flags & EGetByNameFlags::CaseSensitive) ? ENameCase ::CaseSensitive : ENameCase ::IgnoreCase;
954 Объявляет — ESearchCase::Type StringComparisonMethod = !!(Flags & EGetByNameFlags::CaseSensitive) ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase;
956 Объявляет — FString SearchEnumEntryString = InSearchString;
957 Объявляет — FString ModifiedEnumEntryString;
960 Объявляет — int32 DoubleColonIndex = SearchEnumEntryString.Find(TEXT("::"), ESearchCase::CaseSensitive);
961 Если (DoubleColonIndex == INDEX_NONE)
963   Записывает в ModifiedEnumEntryString значение GenerateFullEnumName(*SearchEnumEntryString)
965 Иначе
967   Записывает в ModifiedEnumEntryString значение SearchEnumEntryString.RightChop(DoubleColonIndex + 2)
970 Объявляет — const TMap<FString, FString>* ValueChanges = FCoreRedirects::GetValueRedirects(ECoreRedirectFlags::Type_Enum, this);
972 Если (ValueChanges)
974   Объявляет — const FString* FoundNewEnumEntry = ValueChanges->Find(SearchEnumEntryString);
975   Если (FoundNewEnumEntry == nullptr)
977     Записывает в FoundNewEnumEntry значение ValueChanges->Find(ModifiedEnumEntryString)
980   Если (FoundNewEnumEntry)
982     Записывает в SearchEnumEntryString значение **FoundNewEnumEntry
985     Объявляет — int32 NewDoubleColonIndex = SearchEnumEntryString.Find(TEXT("::"), ESearchCase::CaseSensitive);
986     Если (NewDoubleColonIndex == INDEX_NONE)
988       Записывает в ModifiedEnumEntryString значение GenerateFullEnumName(*SearchEnumEntryString)
990     Иначе
992       Записывает в ModifiedEnumEntryString значение SearchEnumEntryString.RightChop(NewDoubleColonIndex + 2)
996 Иначе
996   Если (DoubleColonIndex != INDEX_NONE)
999     Записывает в SearchEnumEntryString значение GenerateFullEnumName(*ModifiedEnumEntryString)
1003 Объявляет — FName SearchName = FName(*SearchEnumEntryString, FNAME_Find);
1004 Объявляет — FName ModifiedName = FName(*ModifiedEnumEntryString, FNAME_Find);
1006 Объявляет — const int32 Count = Names.Num();
1007 Цикл — for (int32 Counter = 0; Counter < Count; ++Counter)
1009   Если (Names[Counter].Key.IsEqual(SearchName, NameComparisonMethod) || Names[Counter].Key.IsEqual(ModifiedName, NameComparisonMethod))
1011     Возвращает Counter
1017 Объявляет — const bool bCheckAuthoredName = !!(Flags & EGetByNameFlags::CheckAuthoredName) && (GetClass() != UEnum::StaticClass());
1019 Если (bCheckAuthoredName)
1021   Цикл — for (int32 Counter = 0; Counter < Count; ++Counter)
1023     Объявляет — FString AuthoredName = GetAuthoredNameStringByIndex(Counter);
1025     Если (AuthoredName.Equals(SearchEnumEntryString, StringComparisonMethod) || AuthoredName.Equals(ModifiedEnumEntryString, StringComparisonMethod))
1027       Возвращает Counter
1032 Если (!InSearchString.Equals(SearchEnumEntryString, StringComparisonMethod))
1035   Вызывает UE_LOGF(LogEnum, Warning, "EnumRedirect for enum %ls maps '%ls' to invalid value '%ls'!", *GetName(), *InSearchString, *SearchEnumEntryString)
1037 Иначе
1037   Если (!!(Flags & EGetByNameFlags::ErrorIfNotFound) && !InSearchString.IsEmpty() && !InSearchString.Equals(FName().ToString(), StringComparisonMethod))
1040     Объявляет — UObject* SerializedObject = nullptr;
1041     Если (FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext())
1043       Записывает в SerializedObject значение LoadContext->SerializedObject
1045     Объявляет — const bool bIsNativeOrLoaded = (!HasAnyFlags(RF_WasLoaded) || HasAnyFlags(RF_LoadCompleted));
1046     Вызывает UE_LOGF(LogEnum, Warning, "UEnum: In asset '%ls', there is an enum property of type '%ls' with an invalid value of '%ls' - %ls - %d", *GetPathNameSafe(SerializedObject ? SerializedObject : FUObjectThreadContext::Get().ConstructedObject), *GetName(), *InSearchString, bIsNativeOrLoaded ? TEXT("loaded") : TEXT("not loaded"), Count)
1054 Возвращает INDEX_NONE
```

<a id="sym-1242978"></a>

## UEnum::GetValueByNameString

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1057 · function

```
int64 UEnum::GetValueByNameString(const FString & SearchString,EGetByNameFlags Flags) const
```

AST · строки 1057–1067

```
1059 Объявляет — int32 Index = GetIndexByNameString(SearchString, Flags);
1061 Если (Index != INDEX_NONE)
1063   Возвращает GetValueByIndex(Index)
1066 Возвращает INDEX_NONE
```

<a id="sym-1242979"></a>

## UEnum::ContainsExistingMax

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1069 · function

```
bool UEnum::ContainsExistingMax() const
```

AST · строки 1069–1083

```
1071 Если (GetIndexByName(*GenerateFullEnumName(TEXT("MAX")), EGetByNameFlags::CaseSensitive) != INDEX_NONE)
1073   Возвращает true
1076 Объявляет — FName MaxEnumItem = *GenerateFullEnumName(*(GenerateEnumPrefix() + TEXT("_MAX")));
1077 Если (GetIndexByName(MaxEnumItem, EGetByNameFlags::CaseSensitive) != INDEX_NONE)
1079   Возвращает true
1082 Возвращает false
```

<a id="sym-1242980"></a>

## UEnum::InitializeNames

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1086 · function

```
void UEnum::InitializeNames()
```

AST · строки 1086–1105

```
1088 Объявляет — const UTF8CHAR* CppTypeCopy = CppTypeStaticUTF8;
1090 Операция — new (&CppType) FString(CppTypeCopy)
1092 Если (Names.Num() == 0)
1094   Завершает вызов без значения
1097 Вызывает Names.InitializeFromCompiledInData()
1099 Вызывает checkfSlow(ContainsExistingMax(), TEXT("Enums from UHT should contain a max value in the code or have one generated by UHT"))
1101 Если (LookupEnumName(GetOutermost()->GetFName(), Names.GetNames().Last()) == INDEX_NONE)
1103   Вызывает AddNamesToPrimaryList()
```

<a id="sym-1242981"></a>

## UEnum::SetEnums

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1109 · function

```
bool UEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,UEnum::ECppForm InCppForm,EEnumFlags InFlags,bool bAddMaxKeyIfMissing)
```

Возвращает результат SetEnums с аргументами InNames, InCppForm, UEnum::EUnderlyingType::int64, InFlags, bAddMaxKeyIfMissing ? EAddMaxKeyIfMissing::Yes : EAddMaxKeyIfMissing::No. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1109–1112

```
1111 Возвращает SetEnums(InNames, InCppForm, UEnum::EUnderlyingType::int64, InFlags, bAddMaxKeyIfMissing ? EAddMaxKeyIfMissing::Yes : EAddMaxKeyIfMissing::No)
```

<a id="sym-1242982"></a>

## UEnum::SetEnums

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1114 · function

```
bool UEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,UEnum::ECppForm InCppForm,UEnum::EUnderlyingType InUnderlyingType,EEnumFlags InFlags,EAddMaxKeyIfMissing AddMaxKeyIfMissing)
```

AST · строки 1114–1155

```
1116 Ветка препроцессора — #if UE_WITH_CONSTINIT_UOBJECT
1117   Вызывает checkf(!HasAnyInternalFlags(EInternalObjectFlags::Native), TEXT("SetEnums should not be called for compiled-in constinit enum %s"), *GetPathName())
1119 Если (Names.Num() > 0)
1121   Вызывает RemoveNamesFromPrimaryList()
1123 Вызывает Names.Empty()
1124 Записывает в CppForm значение InCppForm
1125 Записывает в UnderlyingType значение InUnderlyingType
1126 Записывает в EnumFlags значение InFlags
1128 Если (AddMaxKeyIfMissing == EAddMaxKeyIfMissing::Yes)
1130   Объявляет — const int64 MaxEnumValue = (InNames.Num() == 0) ? 0 : GetMaxEnumValue(InNames, InFlags) + 1;
1131   Вызывает Names.InitializeWithPlaceholder(InNames, MaxEnumValue)
1135   Если (!ContainsExistingMax() /*&& !EnumHasAnyFlags(EnumFlags, EEnumFlags::Flags)*/)
1137     Объявляет — FName MaxEnumItem = *GenerateFullEnumName(*(GenerateEnumPrefix() + TEXT("_MAX")));
1138     Если (LookupEnumName(GetOutermost()->GetFName(), MaxEnumItem) != INDEX_NONE)
1141       Возвращает false
1144     Вызывает Names.UsePlaceholder(MaxEnumItem, MaxEnumValue)
1147 Иначе
1149   Вызывает Names.Initialize(InNames)
1152 Вызывает AddNamesToPrimaryList()
1154 Возвращает true
```

<a id="sym-1242983"></a>

## UEnum::GetToolTipTextByIndex

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1159 · function

```
FText UEnum::GetToolTipTextByIndex(int32 NameIndex) const
```

AST · строки 1159–1180

```
1161 Объявляет — FText LocalizedToolTip;
1162 Объявляет — FString NativeToolTip = GetMetaData( TEXT("ToolTip"), NameIndex );
1164 Объявляет — static const FTextKey Namespace = TEXT("UObjectToolTips");
1165 Объявляет — const FString Key = GetFullGroupName(false) + TEXT(".") + GetNameStringByIndex(NameIndex);
1167 Если ( !FText::FindTextInLiveTable_Advanced( Namespace, Key, /*OUT*/LocalizedToolTip, &NativeToolTip ) )
1169   Объявляет — static const FString DoxygenSee("@see");
1170   Объявляет — static const FString TooltipSee("See:");
1171   Если (NativeToolTip.ReplaceInline(*DoxygenSee, *TooltipSee) > 0)
1173     Вызывает NativeToolTip.TrimEndInline()
1176   Записывает в LocalizedToolTip значение FText::AsLocalizable_Advanced(Namespace, Key, MoveTemp(NativeToolTip))
1179 Возвращает LocalizedToolTip
```

<a id="sym-1242984"></a>

## UEnum::HasMetaData

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1186 · function

```
bool UEnum::HasMetaData(const TCHAR * Key,int32 NameIndex) const
```

AST · строки 1186–1212

```
1188 Объявляет — bool bResult = false;
1190 Объявляет — UPackage* Package = GetOutermost();
1191 Вызывает check(Package)
1193 Объявляет — FMetaData& MetaData = Package->GetMetaData();
1195 Объявляет — FString KeyString;
1198 Если ( NameIndex != INDEX_NONE )
1200   Записывает в KeyString значение GetNameStringByIndex(NameIndex)
1201   Вызывает KeyString.AppendChar(TEXT('.'))
1202   Вызывает KeyString.Append(Key)
1205 Иначе
1207   Записывает в KeyString значение Key
1209 Записывает в bResult значение MetaData.HasValue( this, *KeyString )
1211 Возвращает bResult
```

<a id="sym-1242985"></a>

## UEnum::GetMetaData

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1214 · function

```
FString UEnum::GetMetaData(const TCHAR * Key,int32 NameIndex,bool bAllowRemap) const
```

AST · строки 1214–1248

```
1216 Объявляет — UPackage* Package = GetOutermost();
1217 Вызывает check(Package)
1219 Объявляет — FMetaData& MetaData = Package->GetMetaData();
1221 Объявляет — FString KeyString;
1224 Если ( NameIndex != INDEX_NONE )
1226   Вызывает check(Names.IsValidIndex(NameIndex))
1227   Записывает в KeyString значение GetNameStringByIndex(NameIndex) + TEXT(".") + Key
1230 Иначе
1232   Записывает в KeyString значение Key
1235 Объявляет — FString ResultString = MetaData.GetValue( this, *KeyString );
1238 Если (bAllowRemap && ResultString.StartsWith(TEXT("ini:")))
1240   Если (!GConfig->GetString(TEXT("EnumRemap"), *KeyString, ResultString, GEngineIni))
1243     Вызывает ResultString.MidInline(4, MAX_int32, EAllowShrinking::No)
1247 Возвращает ResultString
```

<a id="sym-1242986"></a>

## UEnum::SetMetaData

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1250 · function

```
void UEnum::SetMetaData(const TCHAR * Key,const TCHAR * InValue,int32 NameIndex) const
```

AST · строки 1250–1272

```
1252 Объявляет — UPackage* Package = GetOutermost();
1253 Вызывает check(Package)
1255 Объявляет — FMetaData& MetaData = Package->GetMetaData();
1257 Объявляет — FString KeyString;
1260 Если ( NameIndex != INDEX_NONE )
1262   Вызывает check(Names.IsValidIndex(NameIndex))
1263   Записывает в KeyString значение GetNameStringByIndex(NameIndex) + TEXT(".") + Key
1266 Иначе
1268   Записывает в KeyString значение Key
1271 Вызывает MetaData.SetValue( this, *KeyString, InValue )
```

<a id="sym-1242987"></a>

## UEnum::RemoveMetaData

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1274 · function

```
void UEnum::RemoveMetaData(const TCHAR * Key,int32 NameIndex) const
```

AST · строки 1274–1296

```
1276 Объявляет — UPackage* Package = GetOutermost();
1277 Вызывает check(Package)
1279 Объявляет — FMetaData& MetaData = Package->GetMetaData();
1281 Объявляет — FString KeyString;
1284 Если ( NameIndex != INDEX_NONE )
1286   Вызывает check(Names.IsValidIndex(NameIndex))
1287   Записывает в KeyString значение GetNameStringByIndex(NameIndex) + TEXT(".") + Key
1290 Иначе
1292   Записывает в KeyString значение Key
1295 Вызывает MetaData.RemoveValue( this, *KeyString )
```

<a id="sym-1242988"></a>

## UEnum::ParseEnum

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1300 · function

```
int64 UEnum::ParseEnum(const TCHAR * & Str)
```

AST · строки 1300–1318

```
1302 Объявляет — FString Token;
1303 Объявляет — const TCHAR* ParsedStr = Str;
1304 Если (FParse::AlnumToken(ParsedStr, Token))
1306   Объявляет — FName TheName = FName(*Token, FNAME_Find);
1307   Объявляет — int64 Result = LookupEnumName(FName(), TheName);
1308   Если (Result != INDEX_NONE)
1310     Записывает в Str значение ParsedStr
1312   Возвращает Result
1314 Иначе
1316   Возвращает 0
```

<a id="sym-1242989"></a>

## FEnumBitfieldTest::RunTest

Source/Runtime/CoreUObject/Private/UObject/Enum.cpp, строка 1325 · function

```
bool FEnumBitfieldTest::RunTest(const FString & Parameters)
```

AST · строки 1325–1391

```
1327 Объявляет — UPackage* NativePackage = CreatePackage(TEXT("/Script/TestEnumBitfieldsPackage"));
1328 Вызывает NativePackage->SetPackageFlags(PKG_CompiledIn)
1331 Объявляет — const FName BitfieldTestEnumName("EBitfieldTestEnum");
1332 Объявляет — TArray<TPair<FName, int64>> BitfieldTestEnumValueNames = { { TEXT("EBitfieldTestEnum::TestValue0"), 0 }, { TEXT("EBitfieldTestEnum::TestValue1"), 1 << 0 }, { TEXT("EBitfieldTestEnum::TestValue2"), 1 << 1 }, { TEXT("EBitfieldTestEnum::TestValue4"), 1 << 2 }, { TEXT("EBitfieldTestEnum::TestValue2to63"), 1ll << 63 }, };
1341 Объявляет — UEnum* NativeEnum = NewObject<UEnum>(NativePackage, BitfieldTestEnumName);
1342 Вызывает NativeEnum->SetEnums(BitfieldTestEnumValueNames, UEnum::ECppForm::EnumClass, UEnum::EUnderlyingType::int64, EEnumFlags::None, UEnum::EAddMaxKeyIfMissing::Yes)
1343 Вызывает NativeEnum->SetEnumFlags(EEnumFlags::Flags)
1345 Объявляет — FString BitfieldTestValueOf3 = NativeEnum->GetValueOrBitfieldAsString(3);
1346 Вызывает TestEqual(TEXT("Test bitfield with value 3"), BitfieldTestValueOf3, FString("TestValue1 | TestValue2"))
1348 Объявляет — FString BitfieldTestValueOf1 = NativeEnum->GetValueOrBitfieldAsString(1);
1349 Вызывает TestEqual(TEXT("Test bitfield with value 1"), BitfieldTestValueOf1, FString("TestValue1"))
1351 Объявляет — FString BitfieldTestValueOf0 = NativeEnum->GetValueOrBitfieldAsString(0);
1352 Вызывает TestEqual(TEXT("Test bitfield with value 0"), BitfieldTestValueOf0, FString("TestValue0"))
1354 Объявляет — FString BitfieldTestValueOf2to63 = NativeEnum->GetValueOrBitfieldAsString(1ll << 63);
1355 Вызывает TestEqual(TEXT("Test bitfield with value 2^63"), BitfieldTestValueOf2to63, FString("TestValue2to63"))
1357 Объявляет — FString BitfieldTestValueOf8 = NativeEnum->GetValueOrBitfieldAsString(1ll << 3);
1358 Вызывает TestEqual(TEXT("Test bitfield with invalid value 8"), BitfieldTestValueOf8, FString())
1362 Объявляет — const FName BitfieldTestStandardEnumName("EBitfieldTestStandardEnum");
1363 Объявляет — TArray<TPair<FName, int64>> BitfieldTestStandardEnumValueNames = { { TEXT("EBitfieldTestStandardEnum::TestValue0"), 0 }, { TEXT("EBitfieldTestStandardEnum::TestValue1"), 1 }, { TEXT("EBitfieldTestStandardEnum::TestValue2"), 2 }, { TEXT("EBitfieldTestStandardEnum::TestValue3"), 3 }, { TEXT("EBitfieldTestStandardEnum::TestValue2to63"), 1ll << 63 }, };
1372 Объявляет — UEnum* NativeEnum = NewObject<UEnum>(NativePackage, BitfieldTestStandardEnumName);
1373 Вызывает NativeEnum->SetEnums(BitfieldTestStandardEnumValueNames, UEnum::ECppForm::EnumClass, UEnum::EUnderlyingType::int64, EEnumFlags::None, UEnum::EAddMaxKeyIfMissing::Yes)
1375 Объявляет — FString BitfieldTestValueOf3 = NativeEnum->GetValueOrBitfieldAsString(3);
1376 Вызывает TestEqual(TEXT("Test non bitfield with value 3"), BitfieldTestValueOf3, FString("TestValue3"))
1378 Объявляет — FString BitfieldTestValueOf1 = NativeEnum->GetValueOrBitfieldAsString(1);
1379 Вызывает TestEqual(TEXT("Test non bitfield with value 1"), BitfieldTestValueOf1, FString("TestValue1"))
1381 Объявляет — FString BitfieldTestValueOf0 = NativeEnum->GetValueOrBitfieldAsString(0);
1382 Вызывает TestEqual(TEXT("Test non bitfield with value 0"), BitfieldTestValueOf0, FString("TestValue0"))
1384 Объявляет — FString BitfieldTestValueOf2to63 = NativeEnum->GetValueOrBitfieldAsString(1ll << 63);
1385 Вызывает TestEqual(TEXT("Test non bitfield with value 2^63"), BitfieldTestValueOf2to63, FString("TestValue2to63"))
1387 Объявляет — FString BitfieldTestValueOf8 = NativeEnum->GetValueOrBitfieldAsString(8);
1388 Вызывает TestEqual(TEXT("Test non bitfield with bad value"), BitfieldTestValueOf8, FString())
1390 Возвращает true
```

<a id="sym-1242990"></a>

## UE::CoreUObject::Private::ConvertIntValueToEnumProperty

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 19 · function

```
void UE::CoreUObject::Private::ConvertIntValueToEnumProperty(OldIntType OldValue,FEnumProperty * EnumProp,FNumericProperty * UnderlyingProp,UEnum * Enum,void * Obj)
```

AST · строки 19–40

```
21 Операция — using LargeIntType = std::conditional_t<TIsSigned<OldIntType>::Value, int64, uint64>;
23 Объявляет — LargeIntType NewValue = OldValue;
24 Если (!UnderlyingProp->CanHoldValue(NewValue) || !Enum->IsValidEnumValueOrBitfield(NewValue))
26   Записывает в NewValue значение Enum->HasAnyEnumFlags(EEnumFlags::Flags) ? 0 : Enum->GetMaxEnumValue()
28   Вызывает UE_LOGF( LogClass, Warning, "Failed to find valid enum value '%ls' for enum type '%ls' when converting property '%ls' during property loading - setting to '%ls'", *LexToString(OldValue), *Enum->GetName(), *EnumProp->GetName(), *Enum->GetNameByValue(NewValue).ToString() )
39 Вызывает UnderlyingProp->SetIntPropertyValue(Obj, NewValue)
```

<a id="sym-1242991"></a>

## UE::CoreUObject::Private::ConvertIntToEnumProperty

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 43 · function

```
void UE::CoreUObject::Private::ConvertIntToEnumProperty(FStructuredArchive::FSlot Slot,FEnumProperty * EnumProp,FNumericProperty * UnderlyingProp,UEnum * Enum,void * Obj)
```

AST · строки 43–49

```
45 Объявляет — OldIntType OldValue;
46 Операция — Slot << OldValue
48 Вызывает ConvertIntValueToEnumProperty(OldValue, EnumProp, UnderlyingProp, Enum, Obj)
```

<a id="sym-1242992"></a>

## UE::CoreUObject::Private::ImportEnumFromBuffer

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 51 · function

```
const TCHAR * UE::CoreUObject::Private::ImportEnumFromBuffer(UEnum * Enum,const FProperty * PropertyToSet,const FNumericProperty * UnderlyingProp,const TCHAR * PropertyClassName,const TCHAR * Buffer,void * ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,FOutputDevice * ErrorText)
```

AST · строки 51–128

```
53 Если (!Buffer)
55   Возвращает nullptr
58 Объявляет — bool bIsEnumOfFlags = Enum->HasAnyEnumFlags(EEnumFlags::Flags);
59 Объявляет — int64 EnumValue = 0;
60 Объявляет — FString Temp;
61 Цикл — for (;;)
63   Вызывает SkipWhitespace(Buffer)
64   Записывает в Buffer значение FPropertyHelpers::ReadToken(Buffer, Temp, /*bDottedNames=*/true)
65   Если (!Buffer)
67     Выходит из ближайшего цикла или switch — break;
70   Объявляет — int32 EnumIndex = Enum->GetIndexByName(*Temp, EGetByNameFlags::CheckAuthoredName);
71   Если (!bIsEnumOfFlags && EnumIndex == INDEX_NONE && (Temp.IsNumeric() && !Algo::Find(Temp, TEXT('.'))))
73     Объявляет — int64 LexedEnumValue = INDEX_NONE;
74     Вызывает LexFromString(LexedEnumValue, *Temp)
75     Записывает в EnumIndex значение Enum->GetIndexByValue(LexedEnumValue)
77   Если (EnumIndex == INDEX_NONE)
79     Записывает в Buffer значение nullptr
80     Выходит из ближайшего цикла или switch — break;
83   Обновляет EnumValue операцией |= с Enum->GetValueByIndex(EnumIndex)
85   Если (!bIsEnumOfFlags)
87     Выходит из ближайшего цикла или switch — break;
90   Вызывает Temp.Reset()
91   Вызывает SkipWhitespace(Buffer)
92   Если (*Buffer != TEXT('|'))
94     Выходит из ближайшего цикла или switch — break;
96   Операция — ++Buffer
99 Если (!Buffer)
104   Объявляет — UObject* SerializedObject = nullptr;
105   Если (FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext())
107     Записывает в SerializedObject значение LoadContext->SerializedObject
109   Объявляет — const bool bIsNativeOrLoaded = (!Enum->HasAnyFlags(RF_WasLoaded) || Enum->HasAnyFlags(RF_LoadCompleted));
110   Вызывает ErrorText->Logf(ELogVerbosity::Warning, TEXT("%s: In asset '%s', there is an enum property of type '%s' with an invalid value of '%s' - %s"), PropertyClassName, *GetPathNameSafe(SerializedObject ? SerializedObject : FUObjectThreadContext::Get().ConstructedObject), *Enum->GetName(), *Temp, bIsNativeOrLoaded ? TEXT("loaded") : TEXT("not loaded"))
116   Возвращает nullptr
119 Если (PropertyPointerType == EPropertyPointerType::Container && PropertyToSet->HasSetter())
121   Вызывает PropertyToSet->SetValue_InContainer(ContainerOrPropertyPtr, &EnumValue)
123 Иначе
125   Вызывает UnderlyingProp->SetIntPropertyValue(PropertyToSet->PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType), EnumValue)
127 Возвращает Buffer
```

<a id="sym-1242993"></a>

## UE::CoreUObject::Private::ExportEnumToBuffer

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 130 · function

```
void UE::CoreUObject::Private::ExportEnumToBuffer(const UEnum * Enum,const FProperty * Prop,const FNumericProperty * NumericProp,FString & ValueStr,const void * PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope)
```

AST · строки 130–178

```
133 Объявляет — alignas(int64) uint8 GetterResult[sizeof(int64)];
134 Объявляет — void* ValuePtr = nullptr;
136 Если (PropertyPointerType == EPropertyPointerType::Container && Prop->HasGetter())
140   Записывает в ValuePtr значение &GetterResult
141   Вызывает Prop->GetValue_InContainer(PropertyValueOrContainer, ValuePtr)
143 Иначе
146   Записывает в ValuePtr значение Prop->PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType)
149 Если (PortFlags & PPF_ConsoleVariable)
151   Вызывает NumericProp->ExportText_Internal(ValueStr, ValuePtr, EPropertyPointerType::Direct, DefaultValue, Parent, PortFlags, ExportRootScope)
152   Завершает вызов без значения
155 Объявляет — int64 Value = NumericProp->GetSignedIntPropertyValue(ValuePtr);
159 Если (!Enum->HasAnyEnumFlags(EEnumFlags::Flags) && (!Enum->IsValidEnumValue(Value) || (!(PortFlags & PPF_Copy) && Value == Enum->GetMaxEnumValue())))
161   Обновляет ValueStr операцией += с TEXT("(INVALID)")
162   Завершает вызов без значения
166 Если (PortFlags & PPF_PropertyWindow)
168   Обновляет ValueStr операцией += с Enum->GetValueOrBitfieldAsDisplayNameText(Value).ToString()
170 Иначе
170   Если (PortFlags & PPF_ExternalEditor)
172     Обновляет ValueStr операцией += с Enum->GetValueOrBitfieldAsAuthoredNameString(Value)
174   Иначе
176     Обновляет ValueStr операцией += с Enum->GetValueOrBitfieldAsString(Value)
```

<a id="sym-1242994"></a>

## TryLoadEnumValueByName

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 181 · function

```
bool TryLoadEnumValueByName(FStructuredArchive::FSlot Slot,FArchive & UnderlyingArchive,UEnum * Enum,FName & OutEnumValueName,int64 & OutEnumValue)
```

AST · строки 181–218

```
183 Операция — Slot << OutEnumValueName
185 Если (Enum)
188   Вызывает Enum->ConditionalPreload()
190   Если (Enum->HasAnyEnumFlags(EEnumFlags::Flags))
192     Если (OutEnumValueName != NAME_None)
194       Записывает в OutEnumValue значение Enum->GetValueOrBitfieldFromString(*OutEnumValueName.ToString())
195       Возвращает OutEnumValue != INDEX_NONE
198   Иначе
202     Объявляет — const int32 EnumIndex = Enum->GetIndexByName(OutEnumValueName, EGetByNameFlags::ErrorIfNotFound);
203     Если (EnumIndex == INDEX_NONE)
205       Записывает в OutEnumValue значение Enum->GetMaxEnumValue()
206       Возвращает false
208     Иначе
210       Записывает в OutEnumValue значение Enum->GetValueByIndex(EnumIndex)
211       Возвращает true
216 Записывает в OutEnumValue значение 0
217 Возвращает false
```

<a id="sym-1242995"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 220 · function

```
IMPLEMENT_FIELD(FEnumProperty)
```

Границы Ctags · строки 220–228

```
226 Пустое тело функции.
```

<a id="sym-1242996"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 230 · function

```
FEnumProperty::FEnumProperty(FFieldVariant InOwner,const UECodeGen_Private::FEnumPropertyParams & Prop)
```

AST · строки 230–237

```
231 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop, CPF_HasGetValueTypeHash)
233 Записывает в Enum значение Prop.EnumFunc ? Prop.EnumFunc(ETypeConstructPhase::Inner) : nullptr
236 Записывает в UnderlyingProp значение nullptr
```

<a id="sym-1242997"></a>

## FEnumProperty::FEnumProperty

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 240 · function

```
FEnumProperty::FEnumProperty(UField * InField)
```

AST · строки 240–252

```
241 Инициализирует — : Super(InField)
243 Объявляет — UEnumProperty* SourceProperty = CastChecked<UEnumProperty>(InField);
244 Записывает в Enum значение SourceProperty->Enum
246 Записывает в UnderlyingProp значение CastField<FNumericProperty>(SourceProperty->UnderlyingProp->GetAssociatedFField())
247 Если (!UnderlyingProp)
249   Записывает в UnderlyingProp значение CastField<FNumericProperty>(CreateFromUField(SourceProperty->UnderlyingProp))
250   Вызывает SourceProperty->UnderlyingProp->SetAssociatedFField(UnderlyingProp)
```

<a id="sym-1242998"></a>

## FEnumProperty::~FEnumProperty

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 255 · function

```
FEnumProperty::~FEnumProperty()
```

AST · строки 255–259

```
257 Операция — delete UnderlyingProp
258 Записывает в UnderlyingProp значение nullptr
```

<a id="sym-1242999"></a>

## FEnumProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 261 · function

```
void FEnumProperty::PostDuplicate(const FField & InField)
```

AST · строки 261–267

```
263 Объявляет — const FEnumProperty& Source = static_cast<const FEnumProperty&>(InField);
264 Записывает в Enum значение Source.Enum
265 Записывает в UnderlyingProp значение CastFieldChecked<FNumericProperty>(FField::Duplicate(Source.UnderlyingProp, this))
266 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1243000"></a>

## FEnumProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/EnumProperty.cpp, строка 269 · function

```
void FEnumProperty::AddCppProperty(FProperty * Inner)
```

AST · строки 269–278

```
271 Вызывает check(!UnderlyingProp)
272 Записывает в UnderlyingProp значение CastFieldChecked<FNumericProperty>(Inner)
273 Вызывает check(UnderlyingProp->GetOwner<FEnumProperty>() == this)
274 Если (UnderlyingProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
276   Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
```

