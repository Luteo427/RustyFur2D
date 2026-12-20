# Записи 337001–338000

[По модулям](README.md) · [Предыдущий том](symbols-0337.md) · [Следующий том](symbols-0339.md)

<a id="sym-337001"></a>

## UE::UAF::FAttributeTypedSet::FindKey::__anon2e1e6d760102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 63 · function

```
UE::UAF::FAttributeTypedSet::FindKey::__anon2e1e6d760102(const TTuple<FName, uint16>& Entry)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Возвращает Entry.Key
```

<a id="sym-337002"></a>

## UE::UAF::FAttributeTypedSet::FindName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 87 · function

```
FName UE::UAF::FAttributeTypedSet::FindName(FAttributeSetKey AttributeKey) const
```

AST · строки 87–97

```
89 Объявляет — const int32 AttributeIndex = Algo::LowerBound(AttributeKeys, AttributeKey);
90 Если (AttributeIndex >= AttributeKeys.Num() || AttributeKeys[AttributeIndex] != AttributeKey)
93   Возвращает NAME_None
96 Возвращает AttributeNames[AttributeIndex]
```

<a id="sym-337003"></a>

## UE::UAF::FAttributeTypedSet::FindIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 99 · function

```
FAttributeSetIndex UE::UAF::FAttributeTypedSet::FindIndex(FName AttributeName) const
```

AST · строки 99–123

```
101 Объявляет — const int32 AttributeNameIndex = Algo::LowerBoundBy(AttributeNameToIndexMap, AttributeName, [](const TTuple<FName, uint16>& Entry) { return Entry.Key; }, FNameFastLess());
102 Если (AttributeNameIndex >= AttributeNameToIndexMap.Num())
105   Возвращает FAttributeSetIndex()
108 Объявляет — const TTuple<FName, uint16>& Entry = AttributeNameToIndexMap[AttributeNameIndex];
109 Если (Entry.Key != AttributeName)
112   Возвращает FAttributeSetIndex()
115 Объявляет — const int32 AttributeIndex = Entry.Value;
116 Если (AttributeIndex >= AttributeKeys.Num())
119   Возвращает FAttributeSetIndex()
122 Возвращает FAttributeSetIndex(AttributeIndex)
```

<a id="sym-337004"></a>

## UE::UAF::FAttributeTypedSet::FindIndex::__anon2e1e6d760202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 101 · function

```
UE::UAF::FAttributeTypedSet::FindIndex::__anon2e1e6d760202(const TTuple<FName, uint16>& Entry)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — []
101 Возвращает Entry.Key
```

<a id="sym-337005"></a>

## UE::UAF::FAttributeTypedSet::FindIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 125 · function

```
FAttributeSetIndex UE::UAF::FAttributeTypedSet::FindIndex(FAttributeSetKey AttributeKey) const
```

AST · строки 125–135

```
127 Объявляет — const int32 AttributeIndex = Algo::LowerBound(AttributeKeys, AttributeKey);
128 Если (AttributeIndex >= AttributeKeys.Num() || AttributeKeys[AttributeIndex] != AttributeKey)
131   Возвращает FAttributeSetIndex()
134 Возвращает FAttributeSetIndex(AttributeIndex)
```

<a id="sym-337006"></a>

## UE::UAF::FAttributeTypedSet::FindBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 137 · function

```
FAttributeBindingIndex UE::UAF::FAttributeTypedSet::FindBindingIndex(FName AttributeName) const
```

Возвращает результат Owner->FindBindingIndex с аргументами AttributeName, Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–141

```
140 Возвращает Owner->FindBindingIndex(AttributeName, Type)
```

<a id="sym-337007"></a>

## UE::UAF::FAttributeTypedSet::GetIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 143 · function

```
FAttributeSetIndex UE::UAF::FAttributeTypedSet::GetIndex(FAttributeBindingIndex BindingIndex) const
```

AST · строки 143–159

```
145 Если (!BindingIndexToSetIndexMap.IsValidIndex(BindingIndex.GetInt()))
148   Возвращает FAttributeSetIndex()
151 Объявляет — const uint16 AttributeIndex = BindingIndexToSetIndexMap[BindingIndex.GetInt()];
152 Если (AttributeIndex == uint16(INDEX_NONE) || AttributeIndex >= AttributeKeys.Num())
155   Возвращает FAttributeSetIndex()
158 Возвращает FAttributeSetIndex(AttributeIndex)
```

<a id="sym-337008"></a>

## UE::UAF::FAttributeTypedSet::GetBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 161 · function

```
FAttributeBindingIndex UE::UAF::FAttributeTypedSet::GetBindingIndex(FAttributeSetIndex AttributeIndex) const
```

AST · строки 161–171

```
163 Если (AttributeIndex.GetInt() < 0 || AttributeIndex.GetInt() >= AttributeKeys.Num())
166   Возвращает FAttributeBindingIndex()
169 Объявляет — const uint16 BindingIndex = BindingIndices[AttributeIndex.GetInt()];
170 Возвращает FAttributeBindingIndex(BindingIndex != uint16(INDEX_NONE) ? BindingIndex : INDEX_NONE)
```

<a id="sym-337009"></a>

## UE::UAF::FAttributeTypedSet::GetParentIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 173 · function

```
FAttributeSetIndex UE::UAF::FAttributeTypedSet::GetParentIndex(FAttributeSetIndex AttributeIndex) const
```

AST · строки 173–183

```
175 Если (AttributeIndex.GetInt() < 0 || AttributeIndex.GetInt() >= AttributeKeys.Num())
178   Возвращает FAttributeSetIndex()
181 Объявляет — const uint16 ParentIndex = ParentAttributeIndices[AttributeIndex.GetInt()];
182 Возвращает FAttributeSetIndex(ParentIndex != uint16(INDEX_NONE) ? ParentIndex : INDEX_NONE)
```

<a id="sym-337010"></a>

## UE::UAF::FAttributeTypedSet::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 185 · function

```
FName UE::UAF::FAttributeTypedSet::GetName(FAttributeSetIndex AttributeIndex) const
```

AST · строки 185–194

```
187 Если (AttributeIndex.GetInt() < 0 || AttributeIndex.GetInt() >= AttributeKeys.Num())
190   Возвращает NAME_None
193 Возвращает AttributeNames[AttributeIndex.GetInt()]
```

<a id="sym-337011"></a>

## UE::UAF::FAttributeTypedSet::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 196 · function

```
FAttributeSetKey UE::UAF::FAttributeTypedSet::GetKey(FAttributeSetIndex AttributeIndex) const
```

AST · строки 196–205

```
198 Если (AttributeIndex.GetInt() < 0 || AttributeIndex.GetInt() >= AttributeKeys.Num())
201   Возвращает FAttributeSetKey()
204 Возвращает AttributeKeys[AttributeIndex.GetInt()]
```

<a id="sym-337012"></a>

## UE::UAF::FAttributeTypedSet::AddRef

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 207 · function

```
void UE::UAF::FAttributeTypedSet::AddRef() const
```

Передаёт управление Owner->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Owner->AddRef()
```

<a id="sym-337013"></a>

## UE::UAF::FAttributeTypedSet::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 212 · function

```
uint32 UE::UAF::FAttributeTypedSet::Release() const
```

Возвращает результат Owner->Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает Owner->Release()
```

<a id="sym-337014"></a>

## UE::UAF::FAttributeTypedSet::GetRefCount

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 217 · function

```
uint32 UE::UAF::FAttributeTypedSet::GetRefCount() const
```

Возвращает результат Owner->GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает Owner->GetRefCount()
```

<a id="sym-337015"></a>

## UE::UAF::FAttributeTypedSet::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 222 · function

```
void UE::UAF::FAttributeTypedSet::Init(TConstArrayView<FAttributeDescription> SetAttributes,TConstArrayView<FName> BindingAttributes)
```

AST · строки 222–331

```
224 Объявляет — const int32 NumAttributes = SetAttributes.Num();
225 Если (NumAttributes == 0)
227   Завершает вызов без значения
230 Записывает в Type значение SetAttributes[0].Type
232 Если (Type == nullptr)
235   Вызывает Reset()
236   Завершает вызов без значения
240 Объявляет — TArray<TTuple<FAttributeSetKey, int32>> AttributeKeyToSourceIndexMap;
241 Вызывает AttributeKeyToSourceIndexMap.Reserve(NumAttributes)
242 Вызывает AttributeKeyToSourceIndexMap.AddUninitialized(NumAttributes)
244 Цикл — for (int32 SourceAttributeIndex = 0; SourceAttributeIndex < NumAttributes; ++SourceAttributeIndex)
246   Объявляет — const FAttributeDescription& Attribute = SetAttributes[SourceAttributeIndex];
248   Если (Attribute.Type != Type)
251     Вызывает Reset()
252     Завершает вызов без значения
255   Если (Attribute.Name.IsNone())
258     Вызывает Reset()
259     Завершает вызов без значения
262   Если (Attribute.LOD < 0 || Attribute.LOD >= 16)
265     Вызывает Reset()
266     Завершает вызов без значения
269   Объявляет — const FAttributeBindingIndex BindingIndex(BindingAttributes.IndexOfByKey(Attribute.Name));
270   Если (!BindingIndex.IsValid())
273     Вызывает Reset()
274     Завершает вызов без значения
277   Объявляет — FAttributeBindingIndex ParentBindingIndex;
278   Если (!Attribute.ParentName.IsNone())
280     Записывает в ParentBindingIndex значение FAttributeBindingIndex(BindingAttributes.IndexOfByKey(Attribute.ParentName))
281     Если (!ParentBindingIndex.IsValid())
284       Вызывает Reset()
285       Завершает вызов без значения
289   Объявляет — const FAttributeSetKey AttributeKey(BindingIndex, ParentBindingIndex, Attribute.LOD);
290   Записывает в AttributeKeyToSourceIndexMap[SourceAttributeIndex] значение MakeTuple(AttributeKey, SourceAttributeIndex)
294 Вызывает AttributeKeyToSourceIndexMap.Sort([](const TTuple<FAttributeSetKey, int32>& EntryA, const TTuple<FAttributeSetKey, int32>& EntryB) { return EntryA.Key < EntryB.Key; })
296 Вызывает AttributeKeys.Reserve(NumAttributes)
297 Вызывает AttributeKeys.AddUninitialized(NumAttributes)
298 Вызывает AttributeNames.Reserve(NumAttributes)
299 Вызывает AttributeNames.AddDefaulted(NumAttributes)
300 Вызывает AttributeNameToIndexMap.Reserve(NumAttributes)
301 Вызывает AttributeNameToIndexMap.AddUninitialized(NumAttributes)
302 Вызывает ParentAttributeIndices.Reserve(NumAttributes)
303 Вызывает ParentAttributeIndices.AddUninitialized(NumAttributes)
304 Вызывает BindingIndices.Reserve(NumAttributes)
305 Вызывает BindingIndices.AddUninitialized(NumAttributes)
306 Вызывает BindingIndexToSetIndexMap.Reserve(BindingAttributes.Num())
307 Вызывает BindingIndexToSetIndexMap.Init(INDEX_NONE, BindingAttributes.Num())
309 Цикл — for (int32 AttributeIndex = 0; AttributeIndex < NumAttributes; ++AttributeIndex)
311   Объявляет — const TTuple<FAttributeSetKey, int32>& Entry = AttributeKeyToSourceIndexMap[AttributeIndex];
312   Объявляет — const FName AttributeName = SetAttributes[Entry.Value].Name;
314   Записывает в AttributeKeys[AttributeIndex] значение Entry.Key
315   Записывает в AttributeNames[AttributeIndex] значение AttributeName
316   Записывает в AttributeNameToIndexMap[AttributeIndex] значение MakeTuple(AttributeName, static_cast<uint16>(AttributeIndex))
318   Объявляет — const int32 BindingIndex = BindingAttributes.IndexOfByKey(AttributeName);
319   Вызывает check(BindingIndex != INDEX_NONE)
321   Записывает в BindingIndexToSetIndexMap[BindingIndex] значение AttributeIndex
322   Записывает в BindingIndices[AttributeIndex] значение BindingIndex
324   Объявляет — const FName ParentAttributeName = SetAttributes[Entry.Value].ParentName;
325   Записывает в ParentAttributeIndices[AttributeIndex] значение !ParentAttributeName.IsNone() ? AttributeNames.IndexOfByKey(ParentAttributeName) : INDEX_NONE
326   Вызывает checkf(ParentAttributeIndices[AttributeIndex] == uint16(INDEX_NONE) || ParentAttributeIndices[AttributeIndex] < AttributeIndex, TEXT("Attributes should be sorted parent first"))
330 Вызывает AttributeNameToIndexMap.Sort([](const TTuple<FName, uint16>& EntryA, const TTuple<FName, uint16>& EntryB) { return EntryA.Key.FastLess(EntryB.Key); })
```

<a id="sym-337016"></a>

## UE::UAF::FAttributeTypedSet::Init::__anon2e1e6d760302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 294 · function

```
UE::UAF::FAttributeTypedSet::Init::__anon2e1e6d760302(const TTuple<FAttributeSetKey, int32>& EntryA, const TTuple<FAttributeSetKey, int32>& EntryB)
```

Лямбда AST · строки 294–294

```
294 Захват лямбды — []
294 Возвращает EntryA.Key < EntryB.Key
```

<a id="sym-337017"></a>

## UE::UAF::FAttributeTypedSet::Init::__anon2e1e6d760402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 330 · function

```
UE::UAF::FAttributeTypedSet::Init::__anon2e1e6d760402(const TTuple<FName, uint16>& EntryA, const TTuple<FName, uint16>& EntryB)
```

Лямбда AST · строки 330–330

```
330 Захват лямбды — []
330 Возвращает EntryA.Key.FastLess(EntryB.Key)
```

<a id="sym-337018"></a>

## UE::UAF::FAttributeTypedSet::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 333 · function

```
void UE::UAF::FAttributeTypedSet::Reset()
```

AST · строки 333–341

```
335 Вызывает AttributeNameToIndexMap.Empty()
336 Вызывает AttributeKeys.Empty()
337 Вызывает AttributeNames.Empty()
338 Вызывает ParentAttributeIndices.Empty()
339 Вызывает BindingIndices.Empty()
340 Вызывает BindingIndexToSetIndexMap.Empty()
```

<a id="sym-337019"></a>

## UE::UAF::RegisterEngineAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/EngineAttributes.cpp, строка 15 · function

```
void UE::UAF::RegisterEngineAttributes()
```

AST · строки 15–83

```
17 Объявляет — FValueRuntimeRegistry& RuntimeRegistry = FValueRuntimeRegistry::Get();
19 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FFloatAnimationAttribute>()
20 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FIntegerAnimationAttribute>()
21 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FStringAnimationAttribute>()
22 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FBoneTransformAnimationAttribute>()
23 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FTransformAnimationAttribute>()
24 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FVectorAnimationAttribute>()
25 Вызывает RuntimeRegistry.RegisterBoundValueMapInitializer<FQuaternionAnimationAttribute>()
27 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FFloatAnimationAttribute>()
28 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FIntegerAnimationAttribute>()
29 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FStringAnimationAttribute>()
30 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FBoneTransformAnimationAttribute>()
31 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FTransformAnimationAttribute>()
32 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FVectorAnimationAttribute>()
33 Вызывает RuntimeRegistry.RegisterUnboundValueMapInitializer<FQuaternionAnimationAttribute>()
35 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FAccumulate_BoneTransformAttribute>()
36 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FAccumulate_FloatAttribute>()
37 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FAccumulate_IntegerAttribute>()
38 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FAccumulate_TransformAttribute>()
39 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FAccumulate_VectorAttribute>()
40 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FAccumulate_QuaternionAttribute>()
42 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FInterpolate_BoneTransformAttribute>()
43 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FInterpolate_FloatAttribute>()
44 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FInterpolate_IntegerAttribute>()
45 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FInterpolate_TransformAttribute>()
46 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FInterpolate_VectorAttribute>()
47 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FInterpolate_QuaternionAttribute>()
49 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FLayer_BoneTransformAttribute>()
50 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FLayer_FloatAttribute>()
51 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FLayer_IntegerAttribute>()
52 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FLayer_TransformAttribute>()
53 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FLayer_VectorAttribute>()
54 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FLayer_QuaternionAttribute>()
56 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute>()
57 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FMakeAdditiveSpace_FloatAttribute>()
58 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FMakeAdditiveSpace_IntegerAttribute>()
59 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FMakeAdditiveSpace_TransformAttribute>()
60 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FMakeAdditiveSpace_VectorAttribute>()
61 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute>()
63 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute>()
64 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FApplyAdditiveSpace_FloatAttribute>()
65 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FApplyAdditiveSpace_IntegerAttribute>()
66 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FApplyAdditiveSpace_TransformAttribute>()
67 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FApplyAdditiveSpace_VectorAttribute>()
68 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute>()
70 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FOverwrite_BoneTransformAttribute>()
71 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FOverwrite_FloatAttribute>()
72 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FOverwrite_IntegerAttribute>()
73 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FOverwrite_TransformAttribute>()
74 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FOverwrite_VectorAttribute>()
75 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FOverwrite_QuaternionAttribute>()
77 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FSanitize_BoneTransformAttribute>()
78 Ветка препроцессора — #if UE_UAF_VALIDATE_MAPPED_VALUES
79   Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FSanitize_FloatAttribute>()
81 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FSanitize_TransformAttribute>()
82 Вызывает RuntimeRegistry.RegisterValueTransformer<Transformers::Private::FSanitize_QuaternionAttribute>()
```

<a id="sym-337020"></a>

## UUAFBlendMask::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 19 · function

```
void UUAFBlendMask::BeginDestroy()
```

AST · строки 19–27

```
21 Если (Skeleton && !IsTemplate())
23   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
26 Вызывает Super::BeginDestroy()
```

<a id="sym-337021"></a>

## UUAFBlendMask::HandleSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 29 · function

```
void UUAFBlendMask::HandleSkeletonHierarchyChanged()
```

AST · строки 29–33

```
31 Вызывает UpdateHierarchy()
32 Вызывает UpdateCachedData()
```

<a id="sym-337022"></a>

## UUAFBlendMask::UpdateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 35 · function

```
void UUAFBlendMask::UpdateHierarchy()
```

AST · строки 35–165

```
47 Если (!Table)
49   Завершает вызов без значения
52 Объявляет — const FHierarchyTable_TableType_Skeleton& Metadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
53 Вызывает SetSkeleton(Metadata.Skeleton)
55 Объявляет — const FReferenceSkeleton& RefSkeleton = GetSkeleton()->GetReferenceSkeleton();
56 Объявляет — const int32 BoneCount = RefSkeleton.GetNum();
58 Операция — struct FCurveAttributeBlendData { bool bIsCurve; FName Identifier; FName ParentIdentifier; TOptional<FInstancedStruct> Payload; }
66 Объявляет — TMap<FName, FInstancedStruct> BoneData;
67 Объявляет — TArray<FCurveAttributeBlendData> CurveAndAttributeData;
69 Перебор — for (const FHierarchyTableEntryData& TableEntry : Table->GetTableData())
71   Объявляет — const auto& EntryMetadata = TableEntry.GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>();
72   Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Bone)
74     Если (TableEntry.IsOverridden())
76       Вызывает BoneData.Add(TableEntry.Identifier, TableEntry.GetPayload().GetValue())
79   Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve)
81     Вызывает check(TableEntry.HasParent())
82     Объявляет — const int32 ParentIndex = TableEntry.Parent;
84     Объявляет — const FHierarchyTableEntryData* ParentEntry = Table->GetTableEntry(ParentIndex);
85     Вызывает check(ParentEntry)
87     Вызывает CurveAndAttributeData.Add({ true, TableEntry.Identifier, ParentEntry->Identifier, TableEntry.GetPayload() })
89   Иначе
89     Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute)
91       Вызывает check(TableEntry.HasParent())
92       Объявляет — const int32 ParentIndex = TableEntry.Parent;
94       Объявляет — const FHierarchyTableEntryData* ParentEntry = Table->GetTableEntry(ParentIndex);
95       Вызывает check(ParentEntry)
97       Вызывает CurveAndAttributeData.Add({ false, TableEntry.Identifier, ParentEntry->Identifier, TableEntry.GetPayload() })
102 Вызывает Table->EmptyTable()
106 Объявляет — FInstancedStruct DefaultTablePayload;
107 Вызывает DefaultTablePayload.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
108 Записывает в DefaultTablePayload.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Bone
110 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
112   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
114   Объявляет — FHierarchyTableEntryData EntryData;
115   Записывает в EntryData.Parent значение RefSkeleton.GetParentIndex(BoneIndex)
116   Записывает в EntryData.Identifier значение BoneName
117   Записывает в EntryData.TablePayload значение DefaultTablePayload
118   Записывает в EntryData.OwnerTable значение Table
120   Если (BoneData.Contains(BoneName))
122     Записывает в EntryData.Payload значение BoneData[BoneName]
124   Иначе
126     Записывает в EntryData.Payload значение (BoneIndex == 0) ? Table->CreateDefaultValue() : TOptional<FInstancedStruct>()
129   Вызывает Table->AddEntry(EntryData)
135 Объявляет — FInstancedStruct DefaultTablePayload_Curve;
136 Вызывает DefaultTablePayload_Curve.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
137 Записывает в DefaultTablePayload_Curve.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Curve
139 Объявляет — FInstancedStruct DefaultTablePayload_Attribute;
140 Вызывает DefaultTablePayload_Attribute.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
141 Записывает в DefaultTablePayload_Attribute.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
143 Перебор — for (const FCurveAttributeBlendData& Entry : CurveAndAttributeData)
145   Объявляет — const FHierarchyTableEntryData* const ParentEntry = Table->GetTableEntry(Entry.ParentIdentifier);
146   Если (ParentEntry)
148     Объявляет — FHierarchyTableEntryData EntryData;
149     Записывает в EntryData.Identifier значение Entry.Identifier
150     Записывает в EntryData.Parent значение Table->GetTableEntryIndex(ParentEntry->Identifier)
151     Записывает в EntryData.TablePayload значение Entry.bIsCurve ? DefaultTablePayload_Curve : DefaultTablePayload_Attribute
152     Записывает в EntryData.OwnerTable значение Table
153     Записывает в EntryData.Payload значение Entry.Payload
155     Вызывает Table->AddEntry(EntryData)
157   Иначе
164 Вызывает Table->RegenerateEntriesGuid()
```

<a id="sym-337023"></a>

## UUAFBlendMask::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 167 · function

```
void UUAFBlendMask::UpdateCachedData()
```

AST · строки 167–178

```
169 Вызывает CachedBlendProfileData.Reset()
171 Если (Table)
173   Вызывает CachedBlendProfileData.Init(Table, EBlendProfileMode::BlendMask)
175   Объявляет — const FHierarchyTable_TableType_Skeleton& Metadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
176   Вызывает SetSkeleton(Metadata.Skeleton)
```

<a id="sym-337024"></a>

## UUAFBlendMask::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 182 · function

```
TObjectPtr<USkeleton> UUAFBlendMask::GetSkeleton() const
```

AST · строки 182–185

```
184 Возвращает Skeleton
```

<a id="sym-337025"></a>

## UUAFBlendMask::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 187 · function

```
void UUAFBlendMask::PostLoad()
```

AST · строки 187–199

```
189 Вызывает Super::PostLoad()
191 Ветка препроцессора — #if WITH_EDITOR
193   Вызывает UpdateHierarchy()
195   Вызывает UpdateCachedData()
198 Вызывает CachedBlendProfileData.UnpackCachedData()
```

<a id="sym-337026"></a>

## UUAFBlendMask::PreSave

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 203 · function

```
void UUAFBlendMask::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 203–208

```
205 Вызывает UpdateCachedData()
207 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-337027"></a>

## UUAFBlendMask::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 210 · function

```
void UUAFBlendMask::SetSkeleton(TObjectPtr<USkeleton> InSkeleton)
```

AST · строки 210–224

```
212 Если (Skeleton)
214   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
217 Если (ensure(InSkeleton))
219   Записывает в Skeleton значение InSkeleton
221   Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged( USkeleton::FOnSkeletonHierarchyChanged::CreateUObject(this, &UUAFBlendMask::HandleSkeletonHierarchyChanged))
```

<a id="sym-337028"></a>

## UUAFBlendMask::GetSkeletonBoneWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 228 · function

```
const UUAFBlendMask::FSkeletonBoneWeightArray & UUAFBlendMask::GetSkeletonBoneWeights() const
```

Возвращает результат CachedBlendProfileData.GetBoneBlendWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 228–231

```
230 Возвращает CachedBlendProfileData.GetBoneBlendWeights()
```

<a id="sym-337029"></a>

## UUAFBlendMask::GetSkeletonCurveWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 233 · function

```
const UUAFBlendMask::FSkeletonCurveWeightArray & UUAFBlendMask::GetSkeletonCurveWeights() const
```

Возвращает результат CachedBlendProfileData.GetCurveBlendWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–236

```
235 Возвращает CachedBlendProfileData.GetCurveBlendWeights()
```

<a id="sym-337030"></a>

## UUAFBlendMask::GetSkeletonAttributeWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendMask/UAFBlendMask.cpp, строка 238 · function

```
const UUAFBlendMask::FSkeletonAttributeWeightArray & UUAFBlendMask::GetSkeletonAttributeWeights() const
```

Возвращает результат CachedBlendProfileData.GetAttributeBlendWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–241

```
240 Возвращает CachedBlendProfileData.GetAttributeBlendWeights()
```

<a id="sym-337031"></a>

## UUAFBlendProfile::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 19 · function

```
void UUAFBlendProfile::BeginDestroy()
```

AST · строки 19–27

```
21 Если (Skeleton && !IsTemplate())
23   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
26 Вызывает Super::BeginDestroy()
```

<a id="sym-337032"></a>

## UUAFBlendProfile::HandleSkeletonHierarchyChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 29 · function

```
void UUAFBlendProfile::HandleSkeletonHierarchyChanged()
```

AST · строки 29–33

```
31 Вызывает UpdateHierarchy()
32 Вызывает UpdateCachedData()
```

<a id="sym-337033"></a>

## UUAFBlendProfile::UpdateHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 35 · function

```
void UUAFBlendProfile::UpdateHierarchy()
```

AST · строки 35–165

```
47 Если (!Table)
49   Завершает вызов без значения
52 Объявляет — const FHierarchyTable_TableType_Skeleton& Metadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
53 Вызывает SetSkeleton(Metadata.Skeleton)
55 Объявляет — const FReferenceSkeleton& RefSkeleton = GetSkeleton()->GetReferenceSkeleton();
56 Объявляет — const int32 BoneCount = RefSkeleton.GetNum();
58 Операция — struct FCurveAttributeBlendData { bool bIsCurve; FName Identifier; FName ParentIdentifier; TOptional<FInstancedStruct> Payload; }
66 Объявляет — TMap<FName, FInstancedStruct> BoneData;
67 Объявляет — TArray<FCurveAttributeBlendData> CurveAndAttributeData;
69 Перебор — for (const FHierarchyTableEntryData& TableEntry : Table->GetTableData())
71   Объявляет — const auto& EntryMetadata = TableEntry.GetMetadata<FHierarchyTable_TablePayloadType_Skeleton>();
72   Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Bone)
74     Если (TableEntry.IsOverridden())
76       Вызывает BoneData.Add(TableEntry.Identifier, TableEntry.GetPayload().GetValue())
79   Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Curve)
81     Вызывает check(TableEntry.HasParent())
82     Объявляет — const int32 ParentIndex = TableEntry.Parent;
84     Объявляет — const FHierarchyTableEntryData* ParentEntry = Table->GetTableEntry(ParentIndex);
85     Вызывает check(ParentEntry)
87     Вызывает CurveAndAttributeData.Add({ true, TableEntry.Identifier, ParentEntry->Identifier, TableEntry.GetPayload() })
89   Иначе
89     Если (EntryMetadata.EntryType == ESkeletonHierarchyTable_TablePayloadEntryType::Attribute)
91       Вызывает check(TableEntry.HasParent())
92       Объявляет — const int32 ParentIndex = TableEntry.Parent;
94       Объявляет — const FHierarchyTableEntryData* ParentEntry = Table->GetTableEntry(ParentIndex);
95       Вызывает check(ParentEntry)
97       Вызывает CurveAndAttributeData.Add({ false, TableEntry.Identifier, ParentEntry->Identifier, TableEntry.GetPayload() })
102 Вызывает Table->EmptyTable()
106 Объявляет — FInstancedStruct DefaultTablePayload;
107 Вызывает DefaultTablePayload.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
108 Записывает в DefaultTablePayload.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Bone
110 Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneCount; ++BoneIndex)
112   Объявляет — const FName BoneName = RefSkeleton.GetBoneName(BoneIndex);
114   Объявляет — FHierarchyTableEntryData EntryData;
115   Записывает в EntryData.Parent значение RefSkeleton.GetParentIndex(BoneIndex)
116   Записывает в EntryData.Identifier значение BoneName
117   Записывает в EntryData.TablePayload значение DefaultTablePayload
118   Записывает в EntryData.OwnerTable значение Table
120   Если (BoneData.Contains(BoneName))
122     Записывает в EntryData.Payload значение BoneData[BoneName]
124   Иначе
126     Записывает в EntryData.Payload значение (BoneIndex == 0) ? Table->CreateDefaultValue() : TOptional<FInstancedStruct>()
129   Вызывает Table->AddEntry(EntryData)
135 Объявляет — FInstancedStruct DefaultTablePayload_Curve;
136 Вызывает DefaultTablePayload_Curve.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
137 Записывает в DefaultTablePayload_Curve.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Curve
139 Объявляет — FInstancedStruct DefaultTablePayload_Attribute;
140 Вызывает DefaultTablePayload_Attribute.InitializeAs<FHierarchyTable_TablePayloadType_Skeleton>()
141 Записывает в DefaultTablePayload_Attribute.GetMutable<FHierarchyTable_TablePayloadType_Skeleton>().EntryType значение ESkeletonHierarchyTable_TablePayloadEntryType::Attribute
143 Перебор — for (const FCurveAttributeBlendData& Entry : CurveAndAttributeData)
145   Объявляет — const FHierarchyTableEntryData* const ParentEntry = Table->GetTableEntry(Entry.ParentIdentifier);
146   Если (ParentEntry)
148     Объявляет — FHierarchyTableEntryData EntryData;
149     Записывает в EntryData.Identifier значение Entry.Identifier
150     Записывает в EntryData.Parent значение Table->GetTableEntryIndex(ParentEntry->Identifier)
151     Записывает в EntryData.TablePayload значение Entry.bIsCurve ? DefaultTablePayload_Curve : DefaultTablePayload_Attribute
152     Записывает в EntryData.OwnerTable значение Table
153     Записывает в EntryData.Payload значение Entry.Payload
155     Вызывает Table->AddEntry(EntryData)
157   Иначе
164 Вызывает Table->RegenerateEntriesGuid()
```

<a id="sym-337034"></a>

## UUAFBlendProfile::UpdateCachedData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 167 · function

```
void UUAFBlendProfile::UpdateCachedData()
```

AST · строки 167–178

```
169 Вызывает CachedBlendProfileData.Reset()
171 Если (Table)
173   Вызывает CachedBlendProfileData.Init(Table, Type == EUAFBlendProfileType::WeightFactor ? EBlendProfileMode::WeightFactor : EBlendProfileMode::TimeFactor)
175   Объявляет — const FHierarchyTable_TableType_Skeleton& Metadata = Table->GetTableMetadata<FHierarchyTable_TableType_Skeleton>();
176   Вызывает SetSkeleton(Metadata.Skeleton)
```

<a id="sym-337035"></a>

## UUAFBlendProfile::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 182 · function

```
TObjectPtr<USkeleton> UUAFBlendProfile::GetSkeleton() const
```

AST · строки 182–185

```
184 Возвращает Skeleton
```

<a id="sym-337036"></a>

## UUAFBlendProfile::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 187 · function

```
EUAFBlendProfileType UUAFBlendProfile::GetType() const
```

AST · строки 187–190

```
189 Возвращает Type
```

<a id="sym-337037"></a>

## UUAFBlendProfile::GetEngineType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 192 · function

```
EBlendProfileMode UUAFBlendProfile::GetEngineType() const
```

AST · строки 192–197

```
194 Возвращает Type == EUAFBlendProfileType::TimeFactor ? EBlendProfileMode::TimeFactor : EBlendProfileMode::WeightFactor
```

<a id="sym-337038"></a>

## UUAFBlendProfile::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 199 · function

```
void UUAFBlendProfile::PostLoad()
```

AST · строки 199–211

```
201 Вызывает Super::PostLoad()
203 Ветка препроцессора — #if WITH_EDITOR
205   Вызывает UpdateHierarchy()
207   Вызывает UpdateCachedData()
210 Вызывает CachedBlendProfileData.UnpackCachedData()
```

<a id="sym-337039"></a>

## UUAFBlendProfile::PreSave

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 215 · function

```
void UUAFBlendProfile::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 215–220

```
217 Вызывает UpdateCachedData()
219 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-337040"></a>

## UUAFBlendProfile::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 222 · function

```
void UUAFBlendProfile::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 222–234

```
224 Вызывает Super::GetAssetRegistryTags(Context)
226 Объявляет — using namespace UE::UAF;
228 Вызывает Context.AddTag(FAssetRegistryTag( AssetRegistryTag_BlendProfileType, Type == EUAFBlendProfileType::TimeFactor ? AssetRegistryTag_BlendProfileType_TimeProfile : AssetRegistryTag_BlendProfileType_WeightProfile, FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-337041"></a>

## UUAFBlendProfile::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 236 · function

```
void UUAFBlendProfile::SetSkeleton(TObjectPtr<USkeleton> InSkeleton)
```

AST · строки 236–250

```
238 Если (Skeleton)
240   Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
243 Если (ensure(InSkeleton))
245   Записывает в Skeleton значение InSkeleton
247   Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged( USkeleton::FOnSkeletonHierarchyChanged::CreateUObject(this, &UUAFBlendProfile::HandleSkeletonHierarchyChanged))
```

<a id="sym-337042"></a>

## UUAFBlendProfile::GetSkeletonBoneWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 254 · function

```
const UUAFBlendProfile::FSkeletonBoneWeightArray & UUAFBlendProfile::GetSkeletonBoneWeights() const
```

Возвращает результат CachedBlendProfileData.GetBoneBlendWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 254–257

```
256 Возвращает CachedBlendProfileData.GetBoneBlendWeights()
```

<a id="sym-337043"></a>

## UUAFBlendProfile::GetSkeletonCurveWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 259 · function

```
const UUAFBlendProfile::FSkeletonCurveWeightArray & UUAFBlendProfile::GetSkeletonCurveWeights() const
```

Возвращает результат CachedBlendProfileData.GetCurveBlendWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 259–262

```
261 Возвращает CachedBlendProfileData.GetCurveBlendWeights()
```

<a id="sym-337044"></a>

## UUAFBlendProfile::GetSkeletonAttributeWeights

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/BlendProfile/UAFBlendProfile.cpp, строка 264 · function

```
const UUAFBlendProfile::FSkeletonAttributeWeightArray & UUAFBlendProfile::GetSkeletonAttributeWeights() const
```

Возвращает результат CachedBlendProfileData.GetAttributeBlendWeights без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–267

```
266 Возвращает CachedBlendProfileData.GetAttributeBlendWeights()
```

<a id="sym-337045"></a>

## FUAFAssetData::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFAssetData.cpp, строка 6 · function

```
FString FUAFAssetData::GetName() const
```

AST · строки 6–11

```
8 Объявляет — TArray<const UObject*> Objects;
9 Вызывает GetObjectReferences(Objects)
10 Возвращает Objects.Num() > 0 ? GetNameSafe(Objects[0]) : FString()
```

<a id="sym-337046"></a>

## UE::UAF::Private::OnDemandUserDataCache_RunGCCleanup

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 39 · function

```
bool UE::UAF::Private::OnDemandUserDataCache_RunGCCleanup(double TimeBudget)
```

AST · строки 39–77

```
41 Вызывает SCOPED_NAMED_EVENT(UAF_DataRegistry_GCCleanup, FColor::Blue)
43 Если (TimeBudget <= 0.0)
46   Записывает в TimeBudget значение UE_DOUBLE_BIG_NUMBER
49 Объявляет — const double StartTime = FPlatformTime::Seconds();
51 Цикл с условием — while (OnDemandUserDataCacheGCKeysProcessedIndex < OnDemandUserDataCacheGCKeysToCleanup.Num())
53   Объявляет — const TObjectKey<USkeleton>& SkeletonKey = OnDemandUserDataCacheGCKeysToCleanup[OnDemandUserDataCacheGCKeysProcessedIndex];
54   Если (SkeletonKey.ResolveObjectPtr() == nullptr)
56     Вызывает OnDemandUserDataCache.Remove(SkeletonKey)
59   Операция — OnDemandUserDataCacheGCKeysProcessedIndex++
61   Если ((FPlatformTime::Seconds() - StartTime) > TimeBudget)
63     Выходит из ближайшего цикла или switch — break;
67 Если (OnDemandUserDataCacheGCKeysProcessedIndex == OnDemandUserDataCacheGCKeysToCleanup.Num())
70   Вызывает OnDemandUserDataCacheGCKeysToCleanup.Empty()
71   Записывает в OnDemandUserDataCacheGCKeysProcessedIndex значение 0
72   Возвращает true
76 Возвращает false
```

<a id="sym-337047"></a>

## UE::UAF::Private::OnDemandUserDataCache_GCCleanupTicker

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 79 · function

```
bool UE::UAF::Private::OnDemandUserDataCache_GCCleanupTicker(float DeltaTime)
```

AST · строки 79–89

```
81 Объявляет — bool bIsDone;
83 Объявляет — FWriteScopeLock Lock(OnDemandUserDataCacheLock);
84 Записывает в bIsDone значение OnDemandUserDataCache_RunGCCleanup(GOnDemandUserDataCacheGCCleanupTimeBudget)
87 Объявляет — const bool bFireTickerAgainAfterDelay = !bIsDone;
88 Возвращает bFireTickerAgainAfterDelay
```

<a id="sym-337048"></a>

## UE::UAF::Private::OnDemandUserDataCache_HandlePostGarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 91 · function

```
void UE::UAF::Private::OnDemandUserDataCache_HandlePostGarbageCollect()
```

AST · строки 91–119

```
93 Объявляет — FWriteScopeLock Lock(OnDemandUserDataCacheLock);
95 Если (OnDemandUserDataCache.IsEmpty())
98   Завершает вызов без значения
103 Если (!OnDemandUserDataCacheGCKeysToCleanup.IsEmpty())
105   Вызывает OnDemandUserDataCache_RunGCCleanup(INDEX_NONE)
108 Если (OnDemandUserDataCacheGCCleanupTickerHandle.IsValid())
110   Вызывает FTSTicker::RemoveTicker(OnDemandUserDataCacheGCCleanupTickerHandle)
114 Вызывает OnDemandUserDataCache.GenerateKeyArray(OnDemandUserDataCacheGCKeysToCleanup)
115 Записывает в OnDemandUserDataCacheGCKeysProcessedIndex значение 0
117 Объявляет — const float TickerDelay = 0.0f;
118 Записывает в OnDemandUserDataCacheGCCleanupTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("UAF Skeleton User Data Post-GC Cleanup"), TickerDelay, OnDemandUserDataCache_GCCleanupTicker)
```

<a id="sym-337049"></a>

## UE::UAF::Private::OnDemandUserDataCache_HandleOnPreExit

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 121 · function

```
void UE::UAF::Private::OnDemandUserDataCache_HandleOnPreExit()
```

AST · строки 121–135

```
123 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(OnDemandUserDataCachePostGarbageCollectHandle)
124 Вызывает OnDemandUserDataCachePostGarbageCollectHandle.Reset()
126 Вызывает FCoreDelegates::OnEnginePreExit.Remove(OnDemandUserDataCachePreExitHandle)
127 Вызывает OnDemandUserDataCachePreExitHandle.Reset()
129 Если (!OnDemandUserDataCacheGCKeysToCleanup.IsEmpty())
131   Вызывает OnDemandUserDataCache_RunGCCleanup(INDEX_NONE)
133   Вызывает FTSTicker::RemoveTicker(OnDemandUserDataCacheGCCleanupTickerHandle)
```

<a id="sym-337050"></a>

## UE::UAF::Private::InitializeGameThread

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 137 · function

```
void UE::UAF::Private::InitializeGameThread()
```

AST · строки 137–143

```
139 Вызывает check(IsInGameThread())
141 Записывает в OnDemandUserDataCachePostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&OnDemandUserDataCache_HandlePostGarbageCollect)
142 Записывает в OnDemandUserDataCachePreExitHandle значение FCoreDelegates::OnEnginePreExit.AddStatic(&OnDemandUserDataCache_HandleOnPreExit)
```

<a id="sym-337051"></a>

## UE::UAF::Private::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 145 · function

```
void UE::UAF::Private::Initialize()
```

AST · строки 145–158

```
147 Если (IsInGameThread())
149   Вызывает InitializeGameThread()
151 Иначе
153   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(InitializeGameThread, TStatId(), nullptr, ENamedThreads::GameThread)
157 Записывает в bOnDemandUserDataCacheInitialized значение true
```

<a id="sym-337052"></a>

## UUAFSkeletonUserData::FromSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 161 · function

```
UUAFSkeletonUserData * UUAFSkeletonUserData::FromSkeleton(TNonNullPtr<USkeleton> Skeleton)
```

AST · строки 161–221

```
163 Объявляет — using namespace UE::UAF::Private;
165 Объявляет — UUAFSkeletonUserData* UserData = Cast<UUAFSkeletonUserData>(Skeleton->GetAssetUserDataOfClass(UUAFSkeletonUserData::StaticClass()));
166 Если (UserData != nullptr && UserData->GetSetBinding() != nullptr)
169   Возвращает UserData
172 Объявляет — const TObjectKey<USkeleton> SkeletonKey(Skeleton);
173 Объявляет — const uint32 SkeletonKeyHash = GetTypeHash(SkeletonKey);
178 Объявляет — FReadScopeLock Lock(OnDemandUserDataCacheLock);
179 Если (const FCachedUAFSkeletonUserData* CachedData = OnDemandUserDataCache.FindByHash(SkeletonKeyHash, SkeletonKey))
182   Возвращает CachedData->UserData.Get()
188 Объявляет — FWriteScopeLock Lock(OnDemandUserDataCacheLock);
190 Если (!bOnDemandUserDataCacheInitialized)
192   Вызывает Initialize()
195 Если (const FCachedUAFSkeletonUserData* CachedData = OnDemandUserDataCache.FindByHash(SkeletonKeyHash, SkeletonKey))
198   Возвращает CachedData->UserData.Get()
201 Объявляет — FCachedUAFSkeletonUserData& CachedData = OnDemandUserDataCache.AddByHash(SkeletonKeyHash, SkeletonKey);
204 Объявляет — FGCScopeGuard GCGuard;
206 Записывает в UserData значение NewObject<UUAFSkeletonUserData>()
207 Операция — (void)UserData->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
209 Записывает в UserData->SetBinding значение NewObject<UAbstractSkeletonSetBinding>()
210 Операция — (void)UserData->SetBinding->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
212 Вызывает UserData->SetBinding->SetSkeleton(Skeleton)
213 Вызывает UserData->SetBinding->AddDefaultAttributes()
215 Записывает в CachedData.Skeleton значение Skeleton
216 Записывает в CachedData.UserData значение TStrongObjectPtr<UUAFSkeletonUserData>(UserData)
219 Возвращает UserData
```

<a id="sym-337053"></a>

## UUAFSkeletonUserData::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 223 · function

```
UAbstractSkeletonLabelBinding * UUAFSkeletonUserData::GetLabelBinding() const
```

AST · строки 223–226

```
225 Возвращает LabelBinding
```

<a id="sym-337054"></a>

## UUAFSkeletonUserData::GetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/UAFSkeletonUserData.cpp, строка 228 · function

```
UAbstractSkeletonSetBinding * UUAFSkeletonUserData::GetSetBinding() const
```

AST · строки 228–231

```
230 Возвращает SetBinding
```

<a id="sym-337055"></a>

## UE::UAF::FBoundMapCollection::FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 10 · function

```
UE::UAF::FBoundMapCollection::FBoundMapCollection(const FBoundMapCollection & Other)
```

AST · строки 10–31

```
11 Инициализирует — : NamedSet(Other.NamedSet) , MapCount(Other.MapCount) , MapCapacity(Other.MapCount) , ReallocFun(Other.ReallocFun)
16 Если (Other.Maps != nullptr)
18   Объявляет — const int32 BufferSize = sizeof(FMapEntry) * Other.MapCount;
19   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*Other.ReallocFun)(nullptr, 0, BufferSize))
20   Вызывает FMemory::Memcpy(Maps, Other.Maps, BufferSize)
22   Цикл — for (int32 MapIndex = 0; MapIndex < Other.MapCount; ++MapIndex)
24     Записывает в Maps[MapIndex].Map значение Other.Maps[MapIndex].Map->Duplicate(Other.ReallocFun)
27 Иначе
29   Записывает в Maps значение nullptr
```

<a id="sym-337056"></a>

## UE::UAF::FBoundMapCollection::FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 33 · function

```
UE::UAF::FBoundMapCollection::FBoundMapCollection(FBoundMapCollection && Other)
```

AST · строки 33–43

```
34 Инициализирует — : NamedSet(MoveTemp(Other.NamedSet)) , Maps(Other.Maps) , MapCount(Other.MapCount) , MapCapacity(Other.MapCapacity) , ReallocFun(Other.ReallocFun)
40 Записывает в Other.Maps значение nullptr
41 Записывает в Other.MapCount значение 0
42 Записывает в Other.MapCapacity значение 0
```

<a id="sym-337057"></a>

## UE::UAF::FBoundMapCollection::FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 45 · function

```
UE::UAF::FBoundMapCollection::FBoundMapCollection(const FAttributeNamedSetPtr & InNamedSet,FReallocFun InReallocFun)
```

AST · строки 45–50

```
46 Инициализирует — : NamedSet(InNamedSet) , ReallocFun(InReallocFun)
49 Вызывает check(InReallocFun != nullptr)
```

<a id="sym-337058"></a>

## UE::UAF::FBoundMapCollection::~FBoundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 52 · function

```
UE::UAF::FBoundMapCollection::~FBoundMapCollection()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Empty()
```

<a id="sym-337059"></a>

## UE::UAF::FBoundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 57 · function

```
FBoundMapCollection & UE::UAF::FBoundMapCollection::operator =(const FBoundMapCollection & Other)
```

Границы Ctags · строки 57–88

```
59 Если (this != &Other)
61   Вызывает checkf(ReallocFun != nullptr, TEXT("When we copy from another collection, we retain our original allocator"))
64   Вызывает Empty()
66   Записывает в NamedSet значение Other.NamedSet
67   Записывает в MapCount значение Other.MapCount
68   Записывает в MapCapacity значение Other.MapCount
70   Если (Other.Maps != nullptr)
72     Объявляет — const int32 BufferSize = sizeof(FMapEntry) * Other.MapCount;
73     Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)(nullptr, 0, BufferSize))
74     Вызывает FMemory::Memcpy(Maps, Other.Maps, BufferSize)
76     Цикл — for (int32 MapIndex = 0; MapIndex < Other.MapCount; ++MapIndex)
78       Записывает в Maps[MapIndex].Map значение Other.Maps[MapIndex].Map->Duplicate(ReallocFun)
81   Иначе
83     Записывает в Maps значение nullptr
87 Возвращает *this
```

<a id="sym-337060"></a>

## UE::UAF::FBoundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 90 · function

```
FBoundMapCollection & UE::UAF::FBoundMapCollection::operator =(FBoundMapCollection && Other)
```

Границы Ctags · строки 90–110

```
92 Если (this != &Other)
94   Вызывает checkf(ReallocFun == Other.ReallocFun, TEXT("When we move from another collection, our allocators must match"))
97   Вызывает Empty()
99   Записывает в NamedSet значение MoveTemp(Other.NamedSet)
100   Записывает в Maps значение Other.Maps
101   Записывает в MapCount значение Other.MapCount
102   Записывает в MapCapacity значение Other.MapCapacity
104   Записывает в Other.Maps значение nullptr
105   Записывает в Other.MapCount значение 0
106   Записывает в Other.MapCapacity значение 0
109 Возвращает *this
```

<a id="sym-337061"></a>

## UE::UAF::FBoundMapCollection::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 112 · function

```
bool UE::UAF::FBoundMapCollection::IsEmpty() const
```

Результат определяет оператор == для левого операнда MapCount и правого операнда 0.

AST · строки 112–115

```
114 Возвращает MapCount == 0
```

<a id="sym-337062"></a>

## UE::UAF::FBoundMapCollection::GetNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 117 · function

```
const FAttributeNamedSetPtr & UE::UAF::FBoundMapCollection::GetNamedSet() const
```

Границы Ctags · строки 117–120

```
119 Возвращает NamedSet
```

<a id="sym-337063"></a>

## UE::UAF::FBoundMapCollection::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 122 · function

```
void UE::UAF::FBoundMapCollection::Reset(const FAttributeNamedSetPtr & InNamedSet)
```

AST · строки 122–132

```
125 Цикл — for (int32 MapIndex = 0; MapIndex < MapCount; ++MapIndex)
127   Вызывает ReleaseBoundValueMap(Maps[MapIndex].Map)
129 Записывает в MapCount значение 0
131 Записывает в NamedSet значение InNamedSet
```

<a id="sym-337064"></a>

## UE::UAF::FBoundMapCollection::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 134 · function

```
void UE::UAF::FBoundMapCollection::Empty()
```

AST · строки 134–150

```
136 Если (Maps != nullptr)
138   Цикл — for (int32 MapIndex = 0; MapIndex < MapCount; ++MapIndex)
140     Вызывает ReleaseBoundValueMap(Maps[MapIndex].Map)
143   Вызывает (*ReallocFun)(reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, 0)
144   Записывает в Maps значение nullptr
145   Записывает в MapCount значение 0
146   Записывает в MapCapacity значение 0
149 Записывает в NamedSet значение nullptr
```

<a id="sym-337065"></a>

## UE::UAF::FBoundMapCollection::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 152 · function

```
FReallocFun UE::UAF::FBoundMapCollection::GetAllocator() const
```

AST · строки 152–155

```
154 Возвращает ReallocFun
```

<a id="sym-337066"></a>

## UE::UAF::FBoundMapCollection::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 157 · function

```
int32 UE::UAF::FBoundMapCollection::Num() const
```

AST · строки 157–160

```
159 Возвращает MapCount
```

<a id="sym-337067"></a>

## UE::UAF::FBoundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 162 · function

```
FBoundValueMap * UE::UAF::FBoundMapCollection::Add(const FAttributeMappingKey & MappingKey)
```

AST · строки 162–184

```
164 Если (!NamedSet)
167   Возвращает nullptr
170 Объявляет — FAttributeTypedSetPtr TypedSet = NamedSet->FindTypedSet(MappingKey.GetAttributeType());
171 Если (!TypedSet)
174   Возвращает nullptr
178 Объявляет — const FBoundValueMap::FConstructArgs Args(TypedSet, MappingKey.GetValueType(), ReallocFun);
181 Объявляет — constexpr bool bConstructMap = true;
182 Объявляет — FBoundValueMap** Map = AddImpl(Args, bConstructMap);
183 Возвращает Map != nullptr ? *Map : nullptr
```

<a id="sym-337068"></a>

## UE::UAF::FBoundMapCollection::AddImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 186 · function

```
FBoundValueMap ** UE::UAF::FBoundMapCollection::AddImpl(const FBoundValueMap::FConstructArgs & Args,bool bConstructMap)
```

AST · строки 186–234

```
188 Объявляет — UScriptStruct* AttributeType = Args.TypedSet->GetType();
189 Объявляет — UScriptStruct* ValueType = Args.ValueType;
191 Объявляет — const FAttributeMappingKey Key(AttributeType, ValueType);
193 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), Key, [](const FMapEntry& Entry) { return Entry.Key; });
194 Если (MapIndex < MapCount && Maps[MapIndex].Key == Key)
197   Возвращает nullptr
200 Объявляет — FBoundValueMap* Map = nullptr;
201 Если (bConstructMap)
203   Записывает в Map значение FValueRuntimeRegistry::Get().ConstructBoundValueMap(Args)
205   Если (Map == nullptr)
208     Возвращает nullptr
212 Если (MapCount >= MapCapacity)
215   Объявляет — const bool bAllowQuantize = true;
216   Объявляет — const int32 DesiredCapacity = MapCapacity == 0 ? (NamedSet->NumTypedSets() + 4) : (MapCapacity + 1);
217   Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(DesiredCapacity, MapCapacity, sizeof(FMapEntry), bAllowQuantize);
219   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)( reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, sizeof(FMapEntry) * NewCapacity))
224   Записывает в MapCapacity значение NewCapacity
227 Объявляет — const int32 NumToMove = MapCount - MapIndex;
228 Вызывает FMemory::Memmove(Maps + MapIndex + 1, Maps + MapIndex, sizeof(FMapEntry) * NumToMove)
229 Записывает в Maps[MapIndex].Key значение Key
230 Записывает в Maps[MapIndex].Map значение Map
231 Операция — MapCount++
233 Возвращает &Maps[MapIndex].Map
```

<a id="sym-337069"></a>

## UE::UAF::FBoundMapCollection::AddImpl::__anondee8c6ac0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 193 · function

```
UE::UAF::FBoundMapCollection::AddImpl::__anondee8c6ac0102(const FMapEntry& Entry)
```

Лямбда AST · строки 193–193

```
193 Захват лямбды — []
193 Возвращает Entry.Key
```

<a id="sym-337070"></a>

## UE::UAF::FBoundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 236 · function

```
bool UE::UAF::FBoundMapCollection::Add(FBoundValueMap * Map)
```

AST · строки 236–280

```
238 Если (Map == nullptr)
241   Возвращает false
243 Иначе
243   Если (Map->GetAllocator() != ReallocFun)
246     Возвращает false
249 Объявляет — const FAttributeMappingKey Key = Map->GetMappingKey();
251 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), Key, [](const FMapEntry& Entry) { return Entry.Key; });
252 Если (MapIndex < MapCount && Maps[MapIndex].Key == Key)
255   Возвращает false
258 Если (MapCount >= MapCapacity)
261   Объявляет — const bool bAllowQuantize = true;
262   Объявляет — const int32 DesiredCapacity = MapCapacity == 0 ? (NamedSet->NumTypedSets() + 4) : (MapCapacity + 1);
263   Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(DesiredCapacity, MapCapacity, sizeof(FMapEntry), bAllowQuantize);
265   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)( reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, sizeof(FMapEntry) * NewCapacity))
270   Записывает в MapCapacity значение NewCapacity
273 Объявляет — const int32 NumToMove = MapCount - MapIndex;
274 Вызывает FMemory::Memmove(Maps + MapIndex + 1, Maps + MapIndex, sizeof(FMapEntry) * NumToMove)
275 Записывает в Maps[MapIndex].Key значение Key
276 Записывает в Maps[MapIndex].Map значение Map
277 Операция — MapCount++
279 Возвращает true
```

<a id="sym-337071"></a>

## UE::UAF::FBoundMapCollection::Add::__anondee8c6ac0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 251 · function

```
UE::UAF::FBoundMapCollection::Add::__anondee8c6ac0202(const FMapEntry& Entry)
```

Лямбда AST · строки 251–251

```
251 Захват лямбды — []
251 Возвращает Entry.Key
```

<a id="sym-337072"></a>

## UE::UAF::FBoundMapCollection::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 282 · function

```
bool UE::UAF::FBoundMapCollection::Append(FBoundValueMap * Map)
```

AST · строки 282–323

```
284 Если (Map == nullptr)
287   Возвращает false
289 Иначе
289   Если (Map->GetAllocator() != ReallocFun)
292     Возвращает false
295 Объявляет — const FAttributeMappingKey Key = Map->GetMappingKey();
297 Если (MapCount != 0 && !(Maps[MapCount - 1].Key < Key))
300   Возвращает false
303 Если (MapCount >= MapCapacity)
306   Объявляет — const bool bAllowQuantize = true;
307   Объявляет — const int32 DesiredCapacity = MapCapacity == 0 ? (NamedSet->NumTypedSets() + 4) : (MapCapacity + 1);
308   Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(DesiredCapacity, MapCapacity, sizeof(FMapEntry), bAllowQuantize);
310   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)( reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, sizeof(FMapEntry) * NewCapacity))
315   Записывает в MapCapacity значение NewCapacity
318 Записывает в Maps[MapCount].Key значение Key
319 Записывает в Maps[MapCount].Map значение Map
320 Операция — MapCount++
322 Возвращает true
```

<a id="sym-337073"></a>

## UE::UAF::FBoundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 325 · function

```
bool UE::UAF::FBoundMapCollection::Remove(FBoundValueMap * Map)
```

AST · строки 325–334

```
327 Если (Map == nullptr)
330   Возвращает false
333 Возвращает Remove(Map->GetMappingKey())
```

<a id="sym-337074"></a>

## UE::UAF::FBoundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 336 · function

```
bool UE::UAF::FBoundMapCollection::Remove(const FAttributeMappingKey & MappingKey)
```

AST · строки 336–354

```
338 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), MappingKey, [](const FMapEntry& Entry) { return Entry.Key; });
339 Если (MapIndex >= MapCount || Maps[MapIndex].Key != MappingKey)
342   Возвращает false
346 Вызывает ReleaseBoundValueMap(Maps[MapIndex].Map)
349 Объявляет — const int32 NumToMove = MapCount - MapIndex - 1;
350 Вызывает FMemory::Memmove(Maps + MapIndex, Maps + MapIndex + 1, sizeof(FMapEntry) * NumToMove)
351 Операция — MapCount--
353 Возвращает true
```

<a id="sym-337075"></a>

## UE::UAF::FBoundMapCollection::Remove::__anondee8c6ac0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 338 · function

```
UE::UAF::FBoundMapCollection::Remove::__anondee8c6ac0302(const FMapEntry& Entry)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает Entry.Key
```

<a id="sym-337076"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 356 · function

```
FBoundValueMap * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey)
```

AST · строки 356–366

```
358 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), MappingKey, [](const FMapEntry& Entry) { return Entry.Key; });
359 Если (MapIndex >= MapCount || Maps[MapIndex].Key != MappingKey)
362   Возвращает nullptr
365 Возвращает Maps[MapIndex].Map
```

<a id="sym-337077"></a>

## UE::UAF::FBoundMapCollection::Find::__anondee8c6ac0402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 358 · function

```
UE::UAF::FBoundMapCollection::Find::__anondee8c6ac0402(const FMapEntry& Entry)
```

Лямбда AST · строки 358–358

```
358 Захват лямбды — []
358 Возвращает Entry.Key
```

<a id="sym-337078"></a>

## UE::UAF::FBoundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 368 · function

```
const FBoundValueMap * UE::UAF::FBoundMapCollection::Find(const FAttributeMappingKey & MappingKey) const
```

AST · строки 368–378

```
370 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), MappingKey, [](const FMapEntry& Entry) { return Entry.Key; });
371 Если (MapIndex >= MapCount || Maps[MapIndex].Key != MappingKey)
374   Возвращает nullptr
377 Возвращает Maps[MapIndex].Map
```

<a id="sym-337079"></a>

## UE::UAF::FBoundMapCollection::Find::__anondee8c6ac0502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 370 · function

```
UE::UAF::FBoundMapCollection::Find::__anondee8c6ac0502(const FMapEntry& Entry)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Возвращает Entry.Key
```

<a id="sym-337080"></a>

## UE::UAF::FBoundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundMapCollection.cpp, строка 380 · function

```
FBoundValueMap * UE::UAF::FBoundMapCollection::FindOrAdd(const FAttributeMappingKey & MappingKey)
```

AST · строки 380–388

```
382 Если (FBoundValueMap* Map = Find(MappingKey))
384   Возвращает Map
387 Возвращает Add(MappingKey)
```

<a id="sym-337081"></a>

## UE::UAF::FBoundValueMap::FBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 7 · prototype

```
UE::UAF::FBoundValueMap::FBoundValueMap()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337082"></a>

## UE::UAF::FBoundValueMap::FBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 9 · function

```
UE::UAF::FBoundValueMap::FBoundValueMap(const FConstructArgs & Args,int32 InAllocatedSize)
```

AST · строки 9–19

```
10 Инициализирует — : TypedSet(Args.TypedSet) , ValueTypeStruct(Args.ValueType) , AllocatedSize(InAllocatedSize) , NumValues(0) , ValuesPtr(nullptr) , ReallocFun(Args.ReallocFun)
17 Вызывает check(Args.TypedSet.IsValid())
18 Вызывает check(Args.ReallocFun != nullptr)
```

<a id="sym-337083"></a>

## UE::UAF::FBoundValueMap::~FBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 21 · function

```
UE::UAF::FBoundValueMap::~FBoundValueMap()
```

AST · строки 21–24

```
23 Вызывает checkf(ValuesPtr == nullptr, TEXT("Derived types should handle destruction"))
```

<a id="sym-337084"></a>

## UE::UAF::FBoundValueMap::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 26 · function

```
bool UE::UAF::FBoundValueMap::IsEmpty() const
```

Результат определяет оператор == для левого операнда ValuesPtr и правого операнда nullptr.

AST · строки 26–29

```
28 Возвращает ValuesPtr == nullptr
```

<a id="sym-337085"></a>

## UE::UAF::FBoundValueMap::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 31 · function

```
int32 UE::UAF::FBoundValueMap::Num() const
```

AST · строки 31–34

```
33 Возвращает NumValues
```

<a id="sym-337086"></a>

## UE::UAF::FBoundValueMap::GetTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 36 · function

```
const FAttributeTypedSetPtr & UE::UAF::FBoundValueMap::GetTypedSet() const
```

Границы Ctags · строки 36–39

```
38 Возвращает TypedSet
```

<a id="sym-337087"></a>

## UE::UAF::FBoundValueMap::GetAttributeType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 41 · function

```
UScriptStruct * UE::UAF::FBoundValueMap::GetAttributeType() const
```

AST · строки 41–44

```
43 Возвращает TypedSet ? TypedSet->GetType() : nullptr
```

<a id="sym-337088"></a>

## UE::UAF::FBoundValueMap::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 46 · function

```
UScriptStruct * UE::UAF::FBoundValueMap::GetValueType() const
```

AST · строки 46–49

```
48 Возвращает ValueTypeStruct
```

<a id="sym-337089"></a>

## UE::UAF::FBoundValueMap::GetMappingKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 51 · function

```
FAttributeMappingKey UE::UAF::FBoundValueMap::GetMappingKey() const
```

AST · строки 51–54

```
53 Возвращает TypedSet ? FAttributeMappingKey(TypedSet->GetType(), ValueTypeStruct) : FAttributeMappingKey()
```

<a id="sym-337090"></a>

## UE::UAF::FBoundValueMap::GetAllocatedSize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 56 · function

```
int32 UE::UAF::FBoundValueMap::GetAllocatedSize() const
```

AST · строки 56–59

```
58 Возвращает AllocatedSize
```

<a id="sym-337091"></a>

## UE::UAF::FBoundValueMap::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/BoundValueMap.cpp, строка 61 · function

```
FReallocFun UE::UAF::FBoundValueMap::GetAllocator() const
```

AST · строки 61–64

```
63 Возвращает ReallocFun
```

<a id="sym-337092"></a>

## UE::UAF::Transformers::FAccumulate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 11 · function

```
void UE::UAF::Transformers::FAccumulate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,float WeightB,FValueBundle & Output)
```

AST · строки 11–27

```
14 Вызывает checkf(InputA.GetNamedSet() == InputB.GetNamedSet(), TEXT("Both input collections must use the same named set"))
15 Вызывает checkf(InputA.GetValueSpace() == InputB.GetValueSpace(), TEXT("Both input collections must have matching value spaces: [%s] != [%s]"), *InputA.GetValueSpace().ToString(), *InputB.GetValueSpace().ToString())
17 Объявляет — const bool bIsOutputA = &InputA == &Output;
18 Если (bIsOutputA && !FAnimWeight::IsRelevant(WeightB))
21   Завершает вызов без значения
25 Объявляет — FValueBundleHeap EmptyCollection(InputA.GetNamedSet());
26 Вызывает FAccumulate::Apply(TransformerMap, InputA, InputB, EmptyCollection, WeightB, Output)
```

<a id="sym-337093"></a>

## UE::UAF::Transformers::FAccumulate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 29 · function

```
void UE::UAF::Transformers::FAccumulate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,const FValueBundle & PerValueWeightsB,float DefaultWeightB,FValueBundle & Output)
```

AST · строки 29–406

```
32 Вызывает checkf(InputA.GetNamedSet() == InputB.GetNamedSet(), TEXT("Both input collections must use the same named set"))
33 Вызывает checkf(InputA.GetNamedSet() == PerValueWeightsB.GetNamedSet(), TEXT("Input and per-value weight collections must use the same named set"))
34 Вызывает checkf(InputA.GetValueSpace() == InputB.GetValueSpace(), TEXT("Both input collections must have matching value spaces: [%s] != [%s]"), *InputA.GetValueSpace().ToString(), *InputB.GetValueSpace().ToString())
36 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
37 Если (TransformerList == nullptr)
40   Завершает вызов без значения
43 Объявляет — UScriptStruct* FloatValueType = FFloatAnimationAttribute::StaticStruct();
45 Объявляет — const bool bIsOutputA = &InputA == &Output;
46 Объявляет — const bool bIsOutputB = &InputB == &Output;
47 Если (bIsOutputA || bIsOutputB)
50   Объявляет — FReallocFun OutputAllocator = Output.GetAllocator();
54   Объявляет — const FBoundMapCollection& PerValueWeightBMaps = PerValueWeightsB.GetBoundValueMaps();
57   Объявляет — TArray<FBoundValueMap*, TInlineAllocator<8>> PendingMaps;
59   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightBMaps, DefaultWeightB, bIsOutputA, FloatValueType, OutputAllocator, &PendingMaps](FRawTransformerFunc Transformer, FBoundValueMap* MapA, FBoundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // A doesn't have a matching pair
								if (bIsOutputA)
								{
									// A is our output, duplicate it
									PendingMaps.Add(MapB->Duplicate(OutputAllocator));
								}
								else
								{
									// B is our output, nothing to do
								}
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// B doesn't have a matching pair if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, duplicate it PendingMaps.Add(MapA->Duplicate(OutputAllocator)); } } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight if (DefaultWeightB >= 0.5f) { // B has more weight if (bIsOutputA) { // A is our output, copy it over MapB->CopyTo(*MapA); } else { // B is our output, nothing to do } } else { // A has more weight if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, copy it over MapA->CopyTo(*MapB); } } } else { // Transform our matching pair in place FBoundValueMap* OutputMap = bIsOutputA ? MapA : MapB; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, nullptr); } } } }, TransformerList->CreateBoundValueMapTransformerIterator(), // Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(InputA).GetBoundValueMaps().CreateIterator(), const_cast<FValueBundle&>(InputB).GetBoundValueMaps().CreateIterator())
151   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
152   Перебор — for (FBoundValueMap* Map : PendingMaps)
154     Вызывает OutputMaps.Add(Map)
161   Объявляет — TArray<FUnboundValueMap*, TInlineAllocator<8>> PendingMaps;
163   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeightB, bIsOutputA, OutputAllocator, &PendingMaps](FRawTransformerFunc Transformer, FUnboundValueMap* MapA, FUnboundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // A doesn't have a matching pair
								if (bIsOutputA)
								{
									// A is our output, duplicate it
									PendingMaps.Add(MapB->Duplicate(OutputAllocator));
								}
								else
								{
									// B is our output, nothing to do
								}
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// B doesn't have a matching pair if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, duplicate it PendingMaps.Add(MapA->Duplicate(OutputAllocator)); } } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight if (DefaultWeightB >= 0.5f) { // B has more weight if (bIsOutputA) { // A is our output, copy it over MapB->CopyTo(*MapA); } else { // B is our output, nothing to do } } else { // A has more weight if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, copy it over MapA->CopyTo(*MapB); } } } else { // Transform our matching pair in a new map FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputAllocator); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator")); // Overwrite our old output OutputMap->MoveTo(bIsOutputA ? *MapA : *MapB); // Destroy our temporary output map ReleaseUnboundValueMap(OutputMap); } } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), // Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(InputA).GetUnboundValueMaps().CreateIterator(), const_cast<FValueBundle&>(InputB).GetUnboundValueMaps().CreateIterator())
260   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
261   Перебор — for (FUnboundValueMap* Map : PendingMaps)
263     Вызывает OutputMaps.Add(Map)
267 Иначе
270   Вызывает Output.Reset(InputA.GetNamedSet())
271   Вызывает Output.SetValueSpace(InputA.GetValueSpace())
275   Объявляет — const FBoundMapCollection& PerValueWeightBMaps = PerValueWeightsB.GetBoundValueMaps();
276   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
278   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightBMaps, DefaultWeightB, FloatValueType, &OutputMaps](FRawTransformerFunc Transformer, const FBoundValueMap* MapA, const FBoundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // This set map doesn't have a matching pair, duplicate it
								OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()));
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// This set map doesn't have a matching pair, duplicate it OutputMaps.Append(MapA->Duplicate(OutputMaps.GetAllocator())); } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FBoundValueMap* MapCopy; if (DefaultWeightB >= 0.5f) { MapCopy = MapB->Duplicate(OutputMaps.GetAllocator()); } else { MapCopy = MapA->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); } else { // Transform our matching pair FBoundValueMap* OutputMap = nullptr; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } } }, TransformerList->CreateBoundValueMapTransformerIterator(), InputA.GetBoundValueMaps().CreateConstIterator(), InputB.GetBoundValueMaps().CreateConstIterator())
344   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
346   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeightB, &OutputMaps](FRawTransformerFunc Transformer, const FUnboundValueMap* MapA, const FUnboundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // This map doesn't have a matching pair, duplicate it
								OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()));
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// This map doesn't have a matching pair // Our output is A and thus already contains this } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FUnboundValueMap* MapCopy; if (DefaultWeightB >= 0.5f) { MapCopy = MapB->Duplicate(OutputMaps.GetAllocator()); } else { MapCopy = MapA->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); } else { // Transform our matching pair in place FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), InputA.GetUnboundValueMaps().CreateConstIterator(), InputB.GetUnboundValueMaps().CreateConstIterator())
```

<a id="sym-337094"></a>

## UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 62 · function

```
UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30102(FRawTransformerFunc Transformer, FBoundValueMap* MapA, FBoundValueMap* MapB)
```

Лямбда AST · строки 62–144

```
61 Захват лямбды — [&PerValueWeightBMaps, DefaultWeightB, bIsOutputA, FloatValueType, OutputAllocator, &PendingMaps]
63 Если (MapA == nullptr)
65   Если (MapB == nullptr)
69   Иначе
72     Если (bIsOutputA)
75       Вызывает PendingMaps.Add(MapB->Duplicate(OutputAllocator))
77     Иначе
83 Иначе
85   Если (MapB == nullptr)
88     Если (bIsOutputA)
92     Иначе
95       Вызывает PendingMaps.Add(MapA->Duplicate(OutputAllocator))
98   Иначе
100     Если (Transformer == nullptr)
103       Если (DefaultWeightB >= 0.5f)
106         Если (bIsOutputA)
109           Вызывает MapB->CopyTo(*MapA)
111         Иначе
116       Иначе
119         Если (bIsOutputA)
123         Иначе
126           Вызывает MapA->CopyTo(*MapB)
130     Иначе
133       Объявляет — FBoundValueMap* OutputMap = bIsOutputA ? MapA : MapB;
136       Объявляет — const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType);
137       Объявляет — const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey);
139       Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
140       Вызывает (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, nullptr)
```

<a id="sym-337095"></a>

## UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 166 · function

```
UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30202(FRawTransformerFunc Transformer, FUnboundValueMap* MapA, FUnboundValueMap* MapB)
```

Лямбда AST · строки 166–253

```
165 Захват лямбды — [DefaultWeightB, bIsOutputA, OutputAllocator, &PendingMaps]
167 Если (MapA == nullptr)
169   Если (MapB == nullptr)
173   Иначе
176     Если (bIsOutputA)
179       Вызывает PendingMaps.Add(MapB->Duplicate(OutputAllocator))
181     Иначе
187 Иначе
189   Если (MapB == nullptr)
192     Если (bIsOutputA)
196     Иначе
199       Вызывает PendingMaps.Add(MapA->Duplicate(OutputAllocator))
202   Иначе
204     Если (Transformer == nullptr)
207       Если (DefaultWeightB >= 0.5f)
210         Если (bIsOutputA)
213           Вызывает MapB->CopyTo(*MapA)
215         Иначе
220       Иначе
223         Если (bIsOutputA)
227         Иначе
230           Вызывает MapA->CopyTo(*MapB)
234     Иначе
237       Объявляет — FUnboundValueMap* OutputMap = nullptr;
239       Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
240       Вызывает (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputAllocator)
242       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
243       Вызывает checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"))
246       Вызывает OutputMap->MoveTo(bIsOutputA ? *MapA : *MapB)
249       Вызывает ReleaseUnboundValueMap(OutputMap)
```

<a id="sym-337096"></a>

## UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 281 · function

```
UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30302(FRawTransformerFunc Transformer, const FBoundValueMap* MapA, const FBoundValueMap* MapB)
```

Лямбда AST · строки 281–336

```
280 Захват лямбды — [&PerValueWeightBMaps, DefaultWeightB, FloatValueType, &OutputMaps]
282 Если (MapA == nullptr)
284   Если (MapB == nullptr)
288   Иначе
291     Вызывает OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()))
294 Иначе
296   Если (MapB == nullptr)
299     Вызывает OutputMaps.Append(MapA->Duplicate(OutputMaps.GetAllocator()))
301   Иначе
303     Если (Transformer == nullptr)
306       Объявляет — FBoundValueMap* MapCopy;
307       Если (DefaultWeightB >= 0.5f)
309         Записывает в MapCopy значение MapB->Duplicate(OutputMaps.GetAllocator())
311       Иначе
313         Записывает в MapCopy значение MapA->Duplicate(OutputMaps.GetAllocator())
316       Вызывает OutputMaps.Append(MapCopy)
318     Иначе
321       Объявляет — FBoundValueMap* OutputMap = nullptr;
324       Объявляет — const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType);
325       Объявляет — const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey);
327       Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
328       Вызывает (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator())
330       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
331       Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
332       Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337097"></a>

## UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 349 · function

```
UE::UAF::Transformers::FAccumulate::Apply::__anon57560ca30402(FRawTransformerFunc Transformer, const FUnboundValueMap* MapA, const FUnboundValueMap* MapB)
```

Лямбда AST · строки 349–400

```
348 Захват лямбды — [DefaultWeightB, &OutputMaps]
350 Если (MapA == nullptr)
352   Если (MapB == nullptr)
356   Иначе
359     Вызывает OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()))
362 Иначе
364   Если (MapB == nullptr)
369   Иначе
371     Если (Transformer == nullptr)
374       Объявляет — FUnboundValueMap* MapCopy;
375       Если (DefaultWeightB >= 0.5f)
377         Записывает в MapCopy значение MapB->Duplicate(OutputMaps.GetAllocator())
379       Иначе
381         Записывает в MapCopy значение MapA->Duplicate(OutputMaps.GetAllocator())
384       Вызывает OutputMaps.Append(MapCopy)
386     Иначе
389       Объявляет — FUnboundValueMap* OutputMap = nullptr;
391       Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
392       Вызывает (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator())
394       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
395       Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
396       Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337098"></a>

## UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 410 · function

```
void UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 410–469

```
412 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
413 Вызывает check(MapA->Num() == MapB->Num())
415 Если (OutputMap == nullptr)
417   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
418   Записывает в OutputMap значение MakeBoundValueMap<FBoneTransformAnimationAttribute>(Args)
421 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
422 Вызывает check(MapA->Num() == OutputMap->Num())
424 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsA = CastChecked<FBoneTransformAnimationAttribute>(MapA);
425 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsB = CastChecked<FBoneTransformAnimationAttribute>(MapB);
426 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(OutputMap);
428 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrA = BoneTransformsA->GetData();
429 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrB = BoneTransformsB->GetData();
430 Объявляет — FBoneTransformAnimationAttribute* OutputTransformPtr = OutputBoneTransforms->GetData();
431 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrAEnd = TransformPtrA + BoneTransformsA->Num();
433 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
435   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
436   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
438   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
440   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
442     Объявляет — FTransform Result = TransformPtrA->Value;
443     Вызывает Result.AccumulateWithShortestRotation(TransformPtrB->Value, ScalarRegister(PerValueWeightsBPtr->Value))
445     Записывает в OutputTransformPtr->Value значение Result
447     Операция — TransformPtrA++
448     Операция — TransformPtrB++
449     Операция — PerValueWeightsBPtr++
450     Операция — OutputTransformPtr++
453 Иначе
455   Объявляет — const ScalarRegister VDefaultWeightB(DefaultWeightB);
457   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
459     Объявляет — FTransform Result = TransformPtrA->Value;
460     Вызывает Result.AccumulateWithShortestRotation(TransformPtrB->Value, VDefaultWeightB)
462     Записывает в OutputTransformPtr->Value значение Result
464     Операция — TransformPtrA++
465     Операция — TransformPtrB++
466     Операция — OutputTransformPtr++
```

<a id="sym-337099"></a>

## UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 471 · function

```
void UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 471–498

```
473 Вызывает check(OutputMap == nullptr)
475 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsA = CastChecked<FBoneTransformAnimationAttribute>(MapA);
476 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsB = CastChecked<FBoneTransformAnimationAttribute>(MapB);
477 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = MakeUnboundValueMap<FBoneTransformAnimationAttribute>(OutputAllocator);
479 Объявляет — const ScalarRegister VWeightB(WeightB);
481 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [VWeightB, OutputBoneTransforms](FName Name, const FBoneTransformAnimationAttribute* InputA, const FBoneTransformAnimationAttribute* InputB) { // Missing values are set to the identity const FTransform& ValueA = InputA != nullptr ? InputA->Value : FTransform::Identity; const FTransform& ValueB = InputB != nullptr ? InputB->Value : FTransform::Identity; FTransform Result = ValueA; Result.AccumulateWithShortestRotation(ValueB, VWeightB); OutputBoneTransforms->Append(Name, FBoneTransformAnimationAttribute{ Result }); }, BoneTransformsA->CreateConstIterator(), BoneTransformsB->CreateConstIterator())
497 Записывает в OutputMap значение OutputBoneTransforms
```

<a id="sym-337100"></a>

## UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformUnboundValueMap::__anon57560ca30502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 484 · function

```
UE::UAF::Transformers::Private::FAccumulate_BoneTransformAttribute::TransformUnboundValueMap::__anon57560ca30502(FName Name, const FBoneTransformAnimationAttribute* InputA, const FBoneTransformAnimationAttribute* InputB)
```

Лямбда AST · строки 484–493

```
483 Захват лямбды — [VWeightB, OutputBoneTransforms]
486 Объявляет — const FTransform& ValueA = InputA != nullptr ? InputA->Value : FTransform::Identity;
487 Объявляет — const FTransform& ValueB = InputB != nullptr ? InputB->Value : FTransform::Identity;
489 Объявляет — FTransform Result = ValueA;
490 Вызывает Result.AccumulateWithShortestRotation(ValueB, VWeightB)
492 Вызывает OutputBoneTransforms->Append(Name, FBoneTransformAnimationAttribute{ Result })
```

<a id="sym-337101"></a>

## UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 500 · function

```
void UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 500–551

```
502 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
503 Вызывает check(MapA->Num() == MapB->Num())
505 Если (OutputMap == nullptr)
507   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
508   Записывает в OutputMap значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
511 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
512 Вызывает check(MapA->Num() == OutputMap->Num())
514 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* FloatsA = CastChecked<FFloatAnimationAttribute>(MapA);
515 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* FloatsB = CastChecked<FFloatAnimationAttribute>(MapB);
516 Объявляет — TBoundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(OutputMap);
518 Объявляет — const FFloatAnimationAttribute* FloatsPtrA = FloatsA->GetData();
519 Объявляет — const FFloatAnimationAttribute* FloatsPtrB = FloatsB->GetData();
520 Объявляет — FFloatAnimationAttribute* OutputFloatsPtr = OutputFloats->GetData();
521 Объявляет — const FFloatAnimationAttribute* FloatsPtrAEnd = FloatsPtrA + FloatsA->Num();
523 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
525   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
526   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
528   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
530   Цикл с условием — while (FloatsPtrA < FloatsPtrAEnd)
532     Записывает в OutputFloatsPtr->Value значение FloatsPtrA->Value + (FloatsPtrB->Value * PerValueWeightsBPtr->Value)
534     Операция — FloatsPtrA++
535     Операция — FloatsPtrB++
536     Операция — PerValueWeightsBPtr++
537     Операция — OutputFloatsPtr++
540 Иначе
542   Цикл с условием — while (FloatsPtrA < FloatsPtrAEnd)
544     Записывает в OutputFloatsPtr->Value значение FloatsPtrA->Value + (FloatsPtrB->Value * DefaultWeightB)
546     Операция — FloatsPtrA++
547     Операция — FloatsPtrB++
548     Операция — OutputFloatsPtr++
```

<a id="sym-337102"></a>

## UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 553 · function

```
void UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 553–578

```
555 Вызывает check(OutputMap == nullptr)
557 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* FloatsA = CastChecked<FFloatAnimationAttribute>(MapA);
558 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* FloatsB = CastChecked<FFloatAnimationAttribute>(MapB);
559 Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* OutputFloats = MakeUnboundValueMap<FFloatAnimationAttribute>(OutputAllocator);
561 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [&WeightB, OutputFloats](FName Name, const FFloatAnimationAttribute* InputA, const FFloatAnimationAttribute* InputB) { // Missing values are set to 0.0 const float ValueA = InputA != nullptr ? InputA->Value : 0.0f; const float ValueB = InputB != nullptr ? InputB->Value : 0.0f; FFloatAnimationAttribute Output; Output.Value = ValueA + (ValueB * WeightB); OutputFloats->Append(Name, Output); }, FloatsA->CreateConstIterator(), FloatsB->CreateConstIterator())
577 Записывает в OutputMap значение OutputFloats
```

<a id="sym-337103"></a>

## UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformUnboundValueMap::__anon57560ca30602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 564 · function

```
UE::UAF::Transformers::Private::FAccumulate_FloatAttribute::TransformUnboundValueMap::__anon57560ca30602(FName Name, const FFloatAnimationAttribute* InputA, const FFloatAnimationAttribute* InputB)
```

Лямбда AST · строки 564–573

```
563 Захват лямбды — [&WeightB, OutputFloats]
566 Объявляет — const float ValueA = InputA != nullptr ? InputA->Value : 0.0f;
567 Объявляет — const float ValueB = InputB != nullptr ? InputB->Value : 0.0f;
569 Объявляет — FFloatAnimationAttribute Output;
570 Записывает в Output.Value значение ValueA + (ValueB * WeightB)
572 Вызывает OutputFloats->Append(Name, Output)
```

<a id="sym-337104"></a>

## UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 580 · function

```
void UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 580–631

```
582 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
583 Вызывает check(MapA->Num() == MapB->Num())
585 Если (OutputMap == nullptr)
587   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
588   Записывает в OutputMap значение MakeBoundValueMap<FIntegerAnimationAttribute>(Args)
591 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
592 Вызывает check(MapA->Num() == OutputMap->Num())
594 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* IntegersA = CastChecked<FIntegerAnimationAttribute>(MapA);
595 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* IntegersB = CastChecked<FIntegerAnimationAttribute>(MapB);
596 Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(OutputMap);
598 Объявляет — const FIntegerAnimationAttribute* IntegerPtrA = IntegersA->GetData();
599 Объявляет — const FIntegerAnimationAttribute* IntegerPtrB = IntegersB->GetData();
600 Объявляет — FIntegerAnimationAttribute* OutputIntegerPtr = OutputIntegers->GetData();
601 Объявляет — const FIntegerAnimationAttribute* IntegerPtrAEnd = IntegerPtrA + IntegersA->Num();
603 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
605   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
606   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
608   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
610   Цикл с условием — while (IntegerPtrA < IntegerPtrAEnd)
612     Записывает в OutputIntegerPtr->Value значение IntegerPtrA->Value + FMath::TruncToInt32(IntegerPtrB->Value * PerValueWeightsBPtr->Value)
614     Операция — IntegerPtrA++
615     Операция — IntegerPtrB++
616     Операция — PerValueWeightsBPtr++
617     Операция — OutputIntegerPtr++
620 Иначе
622   Цикл с условием — while (IntegerPtrA < IntegerPtrAEnd)
624     Записывает в OutputIntegerPtr->Value значение IntegerPtrA->Value + FMath::TruncToInt32(IntegerPtrB->Value * DefaultWeightB)
626     Операция — IntegerPtrA++
627     Операция — IntegerPtrB++
628     Операция — OutputIntegerPtr++
```

<a id="sym-337105"></a>

## UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 633 · function

```
void UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 633–658

```
635 Вызывает check(OutputMap == nullptr)
637 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* IntegersA = CastChecked<FIntegerAnimationAttribute>(MapA);
638 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* IntegersB = CastChecked<FIntegerAnimationAttribute>(MapB);
639 Объявляет — TUnboundValueMap<FIntegerAnimationAttribute>* OutputIntegers = MakeUnboundValueMap<FIntegerAnimationAttribute>(OutputAllocator);
641 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [&WeightB, OutputIntegers](FName Name, const FIntegerAnimationAttribute* InputA, const FIntegerAnimationAttribute* InputB) { // Missing values are set to 0 const int32 ValueA = InputA != nullptr ? InputA->Value : 0; const int32 ValueB = InputB != nullptr ? InputB->Value : 0; FIntegerAnimationAttribute Output; Output.Value = ValueA + FMath::TruncToInt32(ValueB * WeightB); OutputIntegers->Append(Name, Output); }, IntegersA->CreateConstIterator(), IntegersB->CreateConstIterator())
657 Записывает в OutputMap значение OutputIntegers
```

<a id="sym-337106"></a>

## UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformUnboundValueMap::__anon57560ca30702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 644 · function

```
UE::UAF::Transformers::Private::FAccumulate_IntegerAttribute::TransformUnboundValueMap::__anon57560ca30702(FName Name, const FIntegerAnimationAttribute* InputA, const FIntegerAnimationAttribute* InputB)
```

Лямбда AST · строки 644–653

```
643 Захват лямбды — [&WeightB, OutputIntegers]
646 Объявляет — const int32 ValueA = InputA != nullptr ? InputA->Value : 0;
647 Объявляет — const int32 ValueB = InputB != nullptr ? InputB->Value : 0;
649 Объявляет — FIntegerAnimationAttribute Output;
650 Записывает в Output.Value значение ValueA + FMath::TruncToInt32(ValueB * WeightB)
652 Вызывает OutputIntegers->Append(Name, Output)
```

<a id="sym-337107"></a>

## UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 660 · function

```
void UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 660–719

```
662 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
663 Вызывает check(MapA->Num() == MapB->Num())
665 Если (OutputMap == nullptr)
667   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
668   Записывает в OutputMap значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
671 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
672 Вызывает check(MapA->Num() == OutputMap->Num())
674 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* TransformsA = CastChecked<FTransformAnimationAttribute>(MapA);
675 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* TransformsB = CastChecked<FTransformAnimationAttribute>(MapB);
676 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(OutputMap);
678 Объявляет — const FTransformAnimationAttribute* TransformPtrA = TransformsA->GetData();
679 Объявляет — const FTransformAnimationAttribute* TransformPtrB = TransformsB->GetData();
680 Объявляет — FTransformAnimationAttribute* OutputTransformPtr = OutputTransforms->GetData();
681 Объявляет — const FTransformAnimationAttribute* TransformPtrAEnd = TransformPtrA + TransformsA->Num();
683 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
685   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
686   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
688   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
690   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
692     Объявляет — FTransform Result = TransformPtrA->Value;
693     Вызывает Result.AccumulateWithShortestRotation(TransformPtrB->Value, ScalarRegister(PerValueWeightsBPtr->Value))
695     Записывает в OutputTransformPtr->Value значение Result
697     Операция — TransformPtrA++
698     Операция — TransformPtrB++
699     Операция — PerValueWeightsBPtr++
700     Операция — OutputTransformPtr++
703 Иначе
705   Объявляет — const ScalarRegister VDefaultWeightB(DefaultWeightB);
707   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
709     Объявляет — FTransform Result = TransformPtrA->Value;
710     Вызывает Result.AccumulateWithShortestRotation(TransformPtrB->Value, VDefaultWeightB)
712     Записывает в OutputTransformPtr->Value значение Result
714     Операция — TransformPtrA++
715     Операция — TransformPtrB++
716     Операция — OutputTransformPtr++
```

<a id="sym-337108"></a>

## UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 721 · function

```
void UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 721–748

```
723 Вызывает check(OutputMap == nullptr)
725 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* TransformsA = CastChecked<FTransformAnimationAttribute>(MapA);
726 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* TransformsB = CastChecked<FTransformAnimationAttribute>(MapB);
727 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* OutputTransforms = MakeUnboundValueMap<FTransformAnimationAttribute>(OutputAllocator);
729 Объявляет — const ScalarRegister VWeightB(WeightB);
731 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [VWeightB, OutputTransforms](FName Name, const FTransformAnimationAttribute* InputA, const FTransformAnimationAttribute* InputB) { // Missing values are set to the identity const FTransform& ValueA = InputA != nullptr ? InputA->Value : FTransform::Identity; const FTransform& ValueB = InputB != nullptr ? InputB->Value : FTransform::Identity; FTransform Result = ValueA; Result.AccumulateWithShortestRotation(ValueB, VWeightB); OutputTransforms->Append(Name, FTransformAnimationAttribute{ Result }); }, TransformsA->CreateConstIterator(), TransformsB->CreateConstIterator())
747 Записывает в OutputMap значение OutputTransforms
```

<a id="sym-337109"></a>

## UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformUnboundValueMap::__anon57560ca30802

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 734 · function

```
UE::UAF::Transformers::Private::FAccumulate_TransformAttribute::TransformUnboundValueMap::__anon57560ca30802(FName Name, const FTransformAnimationAttribute* InputA, const FTransformAnimationAttribute* InputB)
```

Лямбда AST · строки 734–743

```
733 Захват лямбды — [VWeightB, OutputTransforms]
736 Объявляет — const FTransform& ValueA = InputA != nullptr ? InputA->Value : FTransform::Identity;
737 Объявляет — const FTransform& ValueB = InputB != nullptr ? InputB->Value : FTransform::Identity;
739 Объявляет — FTransform Result = ValueA;
740 Вызывает Result.AccumulateWithShortestRotation(ValueB, VWeightB)
742 Вызывает OutputTransforms->Append(Name, FTransformAnimationAttribute{ Result })
```

<a id="sym-337110"></a>

## UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 750 · function

```
void UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 750–801

```
752 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
753 Вызывает check(MapA->Num() == MapB->Num())
755 Если (OutputMap == nullptr)
757   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
758   Записывает в OutputMap значение MakeBoundValueMap<FVectorAnimationAttribute>(Args)
761 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
762 Вызывает check(MapA->Num() == OutputMap->Num())
764 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* VectorsA = CastChecked<FVectorAnimationAttribute>(MapA);
765 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* VectorsB = CastChecked<FVectorAnimationAttribute>(MapB);
766 Объявляет — TBoundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(OutputMap);
768 Объявляет — const FVectorAnimationAttribute* VectorPtrA = VectorsA->GetData();
769 Объявляет — const FVectorAnimationAttribute* VectorPtrB = VectorsB->GetData();
770 Объявляет — FVectorAnimationAttribute* OutputVectorPtr = OutputVectors->GetData();
771 Объявляет — const FVectorAnimationAttribute* VectorPtrAEnd = VectorPtrA + VectorsA->Num();
773 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
775   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
776   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
778   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
780   Цикл с условием — while (VectorPtrA < VectorPtrAEnd)
782     Записывает в OutputVectorPtr->Value значение VectorPtrA->Value + (VectorPtrB->Value * PerValueWeightsBPtr->Value)
784     Операция — VectorPtrA++
785     Операция — VectorPtrB++
786     Операция — PerValueWeightsBPtr++
787     Операция — OutputVectorPtr++
790 Иначе
792   Цикл с условием — while (VectorPtrA < VectorPtrAEnd)
794     Записывает в OutputVectorPtr->Value значение VectorPtrA->Value + (VectorPtrB->Value * DefaultWeightB)
796     Операция — VectorPtrA++
797     Операция — VectorPtrB++
798     Операция — OutputVectorPtr++
```

<a id="sym-337111"></a>

## UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 803 · function

```
void UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 803–827

```
805 Вызывает check(OutputMap == nullptr)
807 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* VectorsA = CastChecked<FVectorAnimationAttribute>(MapA);
808 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* VectorsB = CastChecked<FVectorAnimationAttribute>(MapB);
809 Объявляет — TUnboundValueMap<FVectorAnimationAttribute>* OutputVectors = MakeUnboundValueMap<FVectorAnimationAttribute>(OutputAllocator);
811 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputVectors](FName Name, const FVectorAnimationAttribute* InputA, const FVectorAnimationAttribute* InputB) { // Missing values are set to the identity const FVector& ValueA = InputA != nullptr ? InputA->Value : FVector::ZeroVector; const FVector& ValueB = InputB != nullptr ? InputB->Value : FVector::ZeroVector; FVector Result = ValueA + (ValueB * WeightB); OutputVectors->Append(Name, FVectorAnimationAttribute{ Result }); }, VectorsA->CreateConstIterator(), VectorsB->CreateConstIterator())
826 Записывает в OutputMap значение OutputVectors
```

<a id="sym-337112"></a>

## UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformUnboundValueMap::__anon57560ca30902

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 814 · function

```
UE::UAF::Transformers::Private::FAccumulate_VectorAttribute::TransformUnboundValueMap::__anon57560ca30902(FName Name, const FVectorAnimationAttribute* InputA, const FVectorAnimationAttribute* InputB)
```

Лямбда AST · строки 814–822

```
813 Захват лямбды — [WeightB, OutputVectors]
816 Объявляет — const FVector& ValueA = InputA != nullptr ? InputA->Value : FVector::ZeroVector;
817 Объявляет — const FVector& ValueB = InputB != nullptr ? InputB->Value : FVector::ZeroVector;
819 Объявляет — FVector Result = ValueA + (ValueB * WeightB);
821 Вызывает OutputVectors->Append(Name, FVectorAnimationAttribute{ Result })
```

<a id="sym-337113"></a>

## UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 829 · function

```
void UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 829–900

```
831 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
832 Вызывает check(MapA->Num() == MapB->Num())
834 Если (OutputMap == nullptr)
836   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
837   Записывает в OutputMap значение MakeBoundValueMap<FQuaternionAnimationAttribute>(Args)
840 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
841 Вызывает check(MapA->Num() == OutputMap->Num())
843 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* QuaternionsA = CastChecked<FQuaternionAnimationAttribute>(MapA);
844 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* QuaternionsB = CastChecked<FQuaternionAnimationAttribute>(MapB);
845 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(OutputMap);
847 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrA = QuaternionsA->GetData();
848 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrB = QuaternionsB->GetData();
849 Объявляет — FQuaternionAnimationAttribute* OutputQuaternionPtr = OutputQuaternions->GetData();
850 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrAEnd = QuaternionPtrA + QuaternionsA->Num();
852 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
854   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
855   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
857   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
859   Цикл с условием — while (QuaternionPtrA < QuaternionPtrAEnd)
861     Объявляет — const FQuat WeightedB = QuaternionPtrB->Value * PerValueWeightsBPtr->Value;
868     Объявляет — const FQuat::FReal DotResult = (QuaternionPtrA->Value | WeightedB);
869     Объявляет — const FQuat::FReal Bias = FMath::FloatSelect(DotResult, FQuat::FReal(1.0f), FQuat::FReal(-1.0f));
871     Записывает в OutputQuaternionPtr->Value значение QuaternionPtrA->Value + (WeightedB * Bias)
873     Операция — QuaternionPtrA++
874     Операция — QuaternionPtrB++
875     Операция — PerValueWeightsBPtr++
876     Операция — OutputQuaternionPtr++
879 Иначе
881   Цикл с условием — while (QuaternionPtrA < QuaternionPtrAEnd)
883     Объявляет — const FQuat WeightedB = QuaternionPtrB->Value * DefaultWeightB;
890     Объявляет — const FQuat::FReal DotResult = (QuaternionPtrA->Value | WeightedB);
891     Объявляет — const FQuat::FReal Bias = FMath::FloatSelect(DotResult, FQuat::FReal(1.0f), FQuat::FReal(-1.0f));
893     Записывает в OutputQuaternionPtr->Value значение QuaternionPtrA->Value + (WeightedB * Bias)
895     Операция — QuaternionPtrA++
896     Операция — QuaternionPtrB++
897     Операция — OutputQuaternionPtr++
```

<a id="sym-337114"></a>

## UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 902 · function

```
void UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 902–936

```
904 Вызывает check(OutputMap == nullptr)
906 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* QuaternionsA = CastChecked<FQuaternionAnimationAttribute>(MapA);
907 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* QuaternionsB = CastChecked<FQuaternionAnimationAttribute>(MapB);
908 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = MakeUnboundValueMap<FQuaternionAnimationAttribute>(OutputAllocator);
910 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputQuaternions](FName Name, const FQuaternionAnimationAttribute* InputA, const FQuaternionAnimationAttribute* InputB) { // Missing values are set to the identity const FQuat& ValueA = InputA != nullptr ? InputA->Value : FQuat::Identity; const FQuat& ValueB = InputB != nullptr ? InputB->Value : FQuat::Identity; const FQuat WeightedB = ValueB * WeightB; // From VectorAccumulateQuaternionShortestPath // Blend rotation // To ensure the 'shortest route', we make sure the dot product between the both rotations is positive. // const float Bias = (|A.B| >= 0 ? 1 : -1) // return A + B * Bias; const FQuat::FReal DotResult = (ValueA | WeightedB); const FQuat::FReal Bias = FMath::FloatSelect(DotResult, FQuat::FReal(1.0f), FQuat::FReal(-1.0f)); const FQuat Result = ValueA + (WeightedB * Bias); OutputQuaternions->Append(Name, FQuaternionAnimationAttribute{ Result }); }, QuaternionsA->CreateConstIterator(), QuaternionsB->CreateConstIterator())
935 Записывает в OutputMap значение OutputQuaternions
```

<a id="sym-337115"></a>

## UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformUnboundValueMap::__anon57560ca30a02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Accumulate.cpp, строка 913 · function

```
UE::UAF::Transformers::Private::FAccumulate_QuaternionAttribute::TransformUnboundValueMap::__anon57560ca30a02(FName Name, const FQuaternionAnimationAttribute* InputA, const FQuaternionAnimationAttribute* InputB)
```

Лямбда AST · строки 913–931

```
912 Захват лямбды — [WeightB, OutputQuaternions]
915 Объявляет — const FQuat& ValueA = InputA != nullptr ? InputA->Value : FQuat::Identity;
916 Объявляет — const FQuat& ValueB = InputB != nullptr ? InputB->Value : FQuat::Identity;
918 Объявляет — const FQuat WeightedB = ValueB * WeightB;
925 Объявляет — const FQuat::FReal DotResult = (ValueA | WeightedB);
926 Объявляет — const FQuat::FReal Bias = FMath::FloatSelect(DotResult, FQuat::FReal(1.0f), FQuat::FReal(-1.0f));
928 Объявляет — const FQuat Result = ValueA + (WeightedB * Bias);
930 Вызывает OutputQuaternions->Append(Name, FQuaternionAnimationAttribute{ Result })
```

<a id="sym-337116"></a>

## UE::UAF::Transformers::FMakeAdditiveSpace::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 13 · function

```
void UE::UAF::Transformers::FMakeAdditiveSpace::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Input,FValueBundle & AdditiveOutput)
```

AST · строки 13–115

```
20 Вызывает checkf(Base.GetNamedSet() == Input.GetNamedSet(), TEXT("Base and Input collections must use the same named set"))
21 Вызывает checkf(&Base != &AdditiveOutput, TEXT("Cannot output to the Base collection when making an additive space collection"))
22 Вызывает checkf(&Input != &AdditiveOutput, TEXT("Cannot output to the Input collection when making an additive space collection"))
24 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
25 Если (TransformerList == nullptr)
28   Завершает вызов без значения
32 Объявляет — FValueSpace OutputSpace = Base.GetValueSpace();
33 Вызывает checkf(OutputSpace.GetType() == EValueSpaceType::Local || (OutputSpace.GetType() == EValueSpaceType::Mixed && OutputSpace.GetMixedSpaceFlags() == EMixedSpaceFlags::MeshRotation), TEXT("We can only create local and mesh space additives"))
36 Вызывает checkf(!OutputSpace.IsAdditive() && !Input.GetValueSpace().IsAdditive(), TEXT("Inputs cannot be additive"))
37 Вызывает OutputSpace.SetIsAdditive(true)
39 Вызывает AdditiveOutput.Reset(Input.GetNamedSet())
40 Вызывает AdditiveOutput.SetValueSpace(OutputSpace)
44 Объявляет — FBoundMapCollection& AdditiveOutputMaps = AdditiveOutput.GetBoundValueMaps();
46 Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&AdditiveOutputMaps](FRawTransformerFunc Transformer, const FBoundValueMap* BaseMap, const FBoundValueMap* InputMap) { if (InputMap == nullptr) { // The base doesn't have a matching pair in our input, nothing to convert return; } if (Transformer == nullptr) { // No transformer was found for this value type, retain the input as-is AdditiveOutputMaps.Append(InputMap->Duplicate(AdditiveOutputMaps.GetAllocator())); return; } // Transform our matching pair, note that the base map might be missing // If it is missing, transformer specializations should use a default value FBoundValueMap* OutputMap = nullptr; FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, InputMap, OutputMap, AdditiveOutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == AdditiveOutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); AdditiveOutputMaps.Append(OutputMap); }, TransformerList->CreateBoundValueMapTransformerIterator(), Base.GetBoundValueMaps().CreateConstIterator(), Input.GetBoundValueMaps().CreateConstIterator())
81 Объявляет — FUnboundMapCollection& AdditiveOutputMaps = AdditiveOutput.GetUnboundValueMaps();
83 Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [&AdditiveOutputMaps](FRawTransformerFunc Transformer, const FUnboundValueMap* BaseMap, const FUnboundValueMap* InputMap) { if (InputMap == nullptr) { // The base doesn't have a matching pair in our input, nothing to convert return; } if (Transformer == nullptr) { // No transformer was found for this value type, retain the input as-is AdditiveOutputMaps.Append(InputMap->Duplicate(AdditiveOutputMaps.GetAllocator())); return; } // Transform our matching pair, note that the base map might be missing // If it is missing, transformer specializations should use a default value FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, InputMap, OutputMap, AdditiveOutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == AdditiveOutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); AdditiveOutputMaps.Append(OutputMap); }, TransformerList->CreateUnboundValueMapTransformerIterator(), Base.GetUnboundValueMaps().CreateConstIterator(), Input.GetUnboundValueMaps().CreateConstIterator())
```

<a id="sym-337117"></a>

## UE::UAF::Transformers::FMakeAdditiveSpace::Apply::__anonacb22d550102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 49 · function

```
UE::UAF::Transformers::FMakeAdditiveSpace::Apply::__anonacb22d550102(FRawTransformerFunc Transformer, const FBoundValueMap* BaseMap, const FBoundValueMap* InputMap)
```

Лямбда AST · строки 49–73

```
48 Захват лямбды — [&AdditiveOutputMaps]
50 Если (InputMap == nullptr)
53   Завершает вызов без значения
56 Если (Transformer == nullptr)
59   Вызывает AdditiveOutputMaps.Append(InputMap->Duplicate(AdditiveOutputMaps.GetAllocator()))
60   Завершает вызов без значения
65 Объявляет — FBoundValueMap* OutputMap = nullptr;
67 Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
68 Вызывает (*TypedTransformer)(BaseMap, InputMap, OutputMap, AdditiveOutputMaps.GetAllocator())
70 Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
71 Вызывает checkf(OutputMap->GetAllocator() == AdditiveOutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
72 Вызывает AdditiveOutputMaps.Append(OutputMap)
```

<a id="sym-337118"></a>

## UE::UAF::Transformers::FMakeAdditiveSpace::Apply::__anonacb22d550202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 86 · function

```
UE::UAF::Transformers::FMakeAdditiveSpace::Apply::__anonacb22d550202(FRawTransformerFunc Transformer, const FUnboundValueMap* BaseMap, const FUnboundValueMap* InputMap)
```

Лямбда AST · строки 86–110

```
85 Захват лямбды — [&AdditiveOutputMaps]
87 Если (InputMap == nullptr)
90   Завершает вызов без значения
93 Если (Transformer == nullptr)
96   Вызывает AdditiveOutputMaps.Append(InputMap->Duplicate(AdditiveOutputMaps.GetAllocator()))
97   Завершает вызов без значения
102 Объявляет — FUnboundValueMap* OutputMap = nullptr;
104 Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
105 Вызывает (*TypedTransformer)(BaseMap, InputMap, OutputMap, AdditiveOutputMaps.GetAllocator())
107 Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
108 Вызывает checkf(OutputMap->GetAllocator() == AdditiveOutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
109 Вызывает AdditiveOutputMaps.Append(OutputMap)
```

<a id="sym-337119"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 117 · function

```
void UE::UAF::Transformers::FApplyAdditiveSpace::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Additive,float AdditiveWeight,FValueBundle & Output)
```

AST · строки 117–134

```
124 Объявляет — const bool bIsOutputBase = &Base == &Output;
125 Если (bIsOutputBase && !FAnimWeight::IsRelevant(AdditiveWeight))
128   Завершает вызов без значения
132 Объявляет — FValueBundleHeap EmptyCollection(Additive.GetNamedSet());
133 Вызывает FApplyAdditiveSpace::Apply(TransformerMap, Base, Additive, EmptyCollection, AdditiveWeight, Output)
```

<a id="sym-337120"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 136 · function

```
void UE::UAF::Transformers::FApplyAdditiveSpace::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Additive,const FValueBundle & PerValueWeights,float DefaultWeight,FValueBundle & Output)
```

AST · строки 136–475

```
145 Вызывает checkf(Base.GetNamedSet() == Additive.GetNamedSet(), TEXT("Base and Additive collections must use the same named set"))
147 Объявляет — const FValueSpace BaseSpace = Base.GetValueSpace();
148 Объявляет — const FValueSpace AdditiveSpace = Additive.GetValueSpace();
149 Вызывает checkf(BaseSpace.GetType() == EValueSpaceType::Local || (BaseSpace.GetType() == EValueSpaceType::Mixed && !!(BaseSpace.GetMixedSpaceFlags() & EMixedSpaceFlags::MeshRotation)), TEXT("Base must be in local or mesh space to apply an additive"))
151 Вызывает checkf(!BaseSpace.IsAdditive(), TEXT("Base input cannot be in additive space"))
152 Вызывает checkf(AdditiveSpace.IsAdditive(), TEXT("Additive input must be in additive space"))
153 Вызывает checkf(BaseSpace.GetType() == AdditiveSpace.GetType(), TEXT("Additive value space must match the base (local or mesh space additive)"))
155 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
156 Если (TransformerList == nullptr)
159   Завершает вызов без значения
162 Объявляет — UScriptStruct* FloatValueType = FFloatAnimationAttribute::StaticStruct();
164 Объявляет — const bool bIsOutputBase = &Base == &Output;
165 Объявляет — const bool bIsOutputAdditive = &Additive == &Output;
166 Если (bIsOutputBase || bIsOutputAdditive)
169   Объявляет — FReallocFun OutputAllocator = Output.GetAllocator();
173   Объявляет — const FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
176   Объявляет — TArray<FBoundValueMap*, TInlineAllocator<8>> PendingMaps;
178   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightMaps, DefaultWeight, bIsOutputBase, FloatValueType, OutputAllocator, &PendingMaps](FRawTransformerFunc Transformer, FBoundValueMap* BaseMap, FBoundValueMap* AdditiveMap) { if (AdditiveMap == nullptr) { // The base doesn't have a matching pair in our input, nothing to apply
							return;
						}

						if (Transformer == nullptr)
						{
							// No transformer was found for this value type, retain the one with the largest weight
							if (BaseMap == nullptr)
							{
								// We have no base, duplicate the additive
								PendingMaps.Add(AdditiveMap->Duplicate(OutputAllocator));
							}
							else if (DefaultWeight >= 0.5f)
							{
								// Additive has more weight
								if (bIsOutputBase)
								{
									// Base is our output, copy it over
									AdditiveMap->CopyTo(*BaseMap);
								}
								else
								{
									// Additive is our output, nothing to do
								}
							}
							else
							{
								// Base has more weight
								if (bIsOutputBase)
								{
									// Base is our output, nothing to do
								}
								else
								{
									// Additive is our output, copy it over
									BaseMap->CopyTo(*AdditiveMap);
								}
							}
							return;
						}

						// Transform our matching pair, note that the base map might be missing
						// If it is missing, transformer specializations should use a default value
						FBoundValueMap* OutputMap = bIsOutputBase ? BaseMap : AdditiveMap;
						const bool bIsOutputMissing = OutputMap == nullptr;

						// We cannot join our weights because their value type differs
						const FAttributeMappingKey MappingKey = AdditiveMap->GetMappingKey().To(FloatValueType);
						const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey);

						FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
						(*TypedTransformer)(BaseMap, AdditiveMap, PerValueWeightMap, DefaultWeight, OutputMap, OutputAllocator);

						if (bIsOutputMissing)
						{
							// Our output was missing, we should have allocated a buffer for it
							checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"));
							checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"));
							PendingMaps.Add(OutputMap);
						}
					},
					TransformerList->CreateBoundValueMapTransformerIterator(),
					// Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(Base).GetBoundValueMaps().CreateIterator(), const_cast<FValueBundle&>(Additive).GetBoundValueMaps().CreateIterator())
251   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
252   Перебор — for (FBoundValueMap* Map : PendingMaps)
254     Вызывает OutputMaps.Add(Map)
261   Объявляет — TArray<FUnboundValueMap*, TInlineAllocator<8>> PendingMaps;
263   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeight, bIsOutputBase, OutputAllocator, &PendingMaps](FRawTransformerFunc Transformer, FUnboundValueMap* BaseMap, FUnboundValueMap* AdditiveMap) { if (AdditiveMap == nullptr) { // The base doesn't have a matching pair in our input, nothing to apply
							return;
						}

						if (Transformer == nullptr)
						{
							// No transformer was found for this value type, retain the one with the largest weight
							if (BaseMap == nullptr)
							{
								// We have no base
								if (bIsOutputBase)
								{
									// Duplicate the additive
									PendingMaps.Add(AdditiveMap->Duplicate(OutputAllocator));
								}
								else
								{
									// Our output is the additive, it already contains it
								}
							}
							else if (DefaultWeight >= 0.5f)
							{
								// Additive has more weight or we have no base
								if (bIsOutputBase)
								{
									// Base is our output, copy it over
									AdditiveMap->CopyTo(*BaseMap);
								}
								else
								{
									// Additive is our output, nothing to do
								}
							}
							else
							{
								// Base has more weight
								if (bIsOutputBase)
								{
									// Base is our output, nothing to do
								}
								else
								{
									// Additive is our output, copy it over
									BaseMap->CopyTo(*AdditiveMap);
								}
							}
							return;
						}

						// Transform our matching pair, note that the base map might be missing
						// If it is missing, transformer specializations should use a default value
						FUnboundValueMap* OutputMap = nullptr;

						FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
						(*TypedTransformer)(BaseMap, AdditiveMap, DefaultWeight, OutputMap, OutputAllocator);

						checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"));
						checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"));

						if (bIsOutputBase)
						{
							if (BaseMap != nullptr)
							{
								// Overwrite our old base
								OutputMap->MoveTo(*BaseMap);

								// Destroy our temporary output map
								ReleaseUnboundValueMap(OutputMap);
							}
							else
							{
								// Keep our new output
								PendingMaps.Add(OutputMap);
							}
						}
						else
						{
							// Overwrite our old additive
							OutputMap->MoveTo(*AdditiveMap);

							// Destroy our temporary output map
							ReleaseUnboundValueMap(OutputMap);
						}
					},
					TransformerList->CreateUnboundValueMapTransformerIterator(),
					// Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(Base).GetUnboundValueMaps().CreateIterator(), const_cast<FValueBundle&>(Additive).GetUnboundValueMaps().CreateIterator())
359   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
360   Перебор — for (FUnboundValueMap* Map : PendingMaps)
362     Вызывает OutputMaps.Add(Map)
366 Иначе
369   Вызывает Output.Reset(Base.GetNamedSet())
370   Вызывает Output.SetValueSpace(BaseSpace)
374   Объявляет — const FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
375   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
377   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightMaps, DefaultWeight, FloatValueType, &OutputMaps](FRawTransformerFunc Transformer, const FBoundValueMap* BaseMap, const FBoundValueMap* AdditiveMap) { if (AdditiveMap == nullptr) { // The base doesn't have a matching pair in our input, nothing to apply return; } if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FBoundValueMap* MapCopy; if (BaseMap == nullptr || DefaultWeight >= 0.5f) { // Additive map has more weight or we have no base MapCopy = AdditiveMap->Duplicate(OutputMaps.GetAllocator()); } else { // Base map has more weight MapCopy = BaseMap->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); return; } // Transform our matching pair, note that the base map might be missing // If it is missing, transformer specializations should use a default value FBoundValueMap* OutputMap = nullptr; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = AdditiveMap->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, AdditiveMap, PerValueWeightMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); }, TransformerList->CreateBoundValueMapTransformerIterator(), Base.GetBoundValueMaps().CreateConstIterator(), Additive.GetBoundValueMaps().CreateConstIterator())
428   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
430   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeight, &OutputMaps](FRawTransformerFunc Transformer, const FUnboundValueMap* BaseMap, const FUnboundValueMap* AdditiveMap) { if (AdditiveMap == nullptr) { // The base doesn't have a matching pair in our input, nothing to apply return; } if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FUnboundValueMap* MapCopy; if (BaseMap == nullptr || DefaultWeight >= 0.5f) { // Additive map has more weight or we have no base MapCopy = AdditiveMap->Duplicate(OutputMaps.GetAllocator()); } else { // Base map has more weight MapCopy = BaseMap->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); return; } // Transform our matching pair, note that the base map might be missing // If it is missing, transformer specializations should use a default value FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, AdditiveMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); }, TransformerList->CreateUnboundValueMapTransformerIterator(), Base.GetUnboundValueMaps().CreateConstIterator(), Additive.GetUnboundValueMaps().CreateConstIterator())
```

<a id="sym-337121"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 181 · function

```
UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550302(FRawTransformerFunc Transformer, FBoundValueMap* BaseMap, FBoundValueMap* AdditiveMap)
```

Лямбда AST · строки 181–244

```
180 Захват лямбды — [&PerValueWeightMaps, DefaultWeight, bIsOutputBase, FloatValueType, OutputAllocator, &PendingMaps]
182 Если (AdditiveMap == nullptr)
185   Завершает вызов без значения
188 Если (Transformer == nullptr)
191   Если (BaseMap == nullptr)
194     Вызывает PendingMaps.Add(AdditiveMap->Duplicate(OutputAllocator))
196   Иначе
196     Если (DefaultWeight >= 0.5f)
199       Если (bIsOutputBase)
202         Вызывает AdditiveMap->CopyTo(*BaseMap)
204       Иначе
209     Иначе
212       Если (bIsOutputBase)
216       Иначе
219         Вызывает BaseMap->CopyTo(*AdditiveMap)
222   Завершает вызов без значения
227 Объявляет — FBoundValueMap* OutputMap = bIsOutputBase ? BaseMap : AdditiveMap;
228 Объявляет — const bool bIsOutputMissing = OutputMap == nullptr;
231 Объявляет — const FAttributeMappingKey MappingKey = AdditiveMap->GetMappingKey().To(FloatValueType);
232 Объявляет — const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey);
234 Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
235 Вызывает (*TypedTransformer)(BaseMap, AdditiveMap, PerValueWeightMap, DefaultWeight, OutputMap, OutputAllocator)
237 Если (bIsOutputMissing)
240   Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
241   Вызывает checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"))
242   Вызывает PendingMaps.Add(OutputMap)
```

<a id="sym-337122"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 266 · function

```
UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550402(FRawTransformerFunc Transformer, FUnboundValueMap* BaseMap, FUnboundValueMap* AdditiveMap)
```

Лямбда AST · строки 266–352

```
265 Захват лямбды — [DefaultWeight, bIsOutputBase, OutputAllocator, &PendingMaps]
267 Если (AdditiveMap == nullptr)
270   Завершает вызов без значения
273 Если (Transformer == nullptr)
276   Если (BaseMap == nullptr)
279     Если (bIsOutputBase)
282       Вызывает PendingMaps.Add(AdditiveMap->Duplicate(OutputAllocator))
284     Иначе
289   Иначе
289     Если (DefaultWeight >= 0.5f)
292       Если (bIsOutputBase)
295         Вызывает AdditiveMap->CopyTo(*BaseMap)
297       Иначе
302     Иначе
305       Если (bIsOutputBase)
309       Иначе
312         Вызывает BaseMap->CopyTo(*AdditiveMap)
315   Завершает вызов без значения
320 Объявляет — FUnboundValueMap* OutputMap = nullptr;
322 Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
323 Вызывает (*TypedTransformer)(BaseMap, AdditiveMap, DefaultWeight, OutputMap, OutputAllocator)
325 Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
326 Вызывает checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"))
328 Если (bIsOutputBase)
330   Если (BaseMap != nullptr)
333     Вызывает OutputMap->MoveTo(*BaseMap)
336     Вызывает ReleaseUnboundValueMap(OutputMap)
338   Иначе
341     Вызывает PendingMaps.Add(OutputMap)
344 Иначе
347   Вызывает OutputMap->MoveTo(*AdditiveMap)
350   Вызывает ReleaseUnboundValueMap(OutputMap)
```

<a id="sym-337123"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 380 · function

```
UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550502(FRawTransformerFunc Transformer, const FBoundValueMap* BaseMap, const FBoundValueMap* AdditiveMap)
```

Лямбда AST · строки 380–420

```
379 Захват лямбды — [&PerValueWeightMaps, DefaultWeight, FloatValueType, &OutputMaps]
381 Если (AdditiveMap == nullptr)
384   Завершает вызов без значения
387 Если (Transformer == nullptr)
390   Объявляет — FBoundValueMap* MapCopy;
391   Если (BaseMap == nullptr || DefaultWeight >= 0.5f)
394     Записывает в MapCopy значение AdditiveMap->Duplicate(OutputMaps.GetAllocator())
396   Иначе
399     Записывает в MapCopy значение BaseMap->Duplicate(OutputMaps.GetAllocator())
402   Вызывает OutputMaps.Append(MapCopy)
403   Завершает вызов без значения
408 Объявляет — FBoundValueMap* OutputMap = nullptr;
411 Объявляет — const FAttributeMappingKey MappingKey = AdditiveMap->GetMappingKey().To(FloatValueType);
412 Объявляет — const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey);
414 Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
415 Вызывает (*TypedTransformer)(BaseMap, AdditiveMap, PerValueWeightMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator())
417 Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
418 Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
419 Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337124"></a>

## UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 433 · function

```
UE::UAF::Transformers::FApplyAdditiveSpace::Apply::__anonacb22d550602(FRawTransformerFunc Transformer, const FUnboundValueMap* BaseMap, const FUnboundValueMap* AdditiveMap)
```

Лямбда AST · строки 433–469

```
432 Захват лямбды — [DefaultWeight, &OutputMaps]
434 Если (AdditiveMap == nullptr)
437   Завершает вызов без значения
440 Если (Transformer == nullptr)
443   Объявляет — FUnboundValueMap* MapCopy;
444   Если (BaseMap == nullptr || DefaultWeight >= 0.5f)
447     Записывает в MapCopy значение AdditiveMap->Duplicate(OutputMaps.GetAllocator())
449   Иначе
452     Записывает в MapCopy значение BaseMap->Duplicate(OutputMaps.GetAllocator())
455   Вызывает OutputMaps.Append(MapCopy)
456   Завершает вызов без значения
461 Объявляет — FUnboundValueMap* OutputMap = nullptr;
463 Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
464 Вызывает (*TypedTransformer)(BaseMap, AdditiveMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator())
466 Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
467 Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
468 Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337125"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 482 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 482–537

```
484 Если (Base == nullptr)
487   Объявляет — const FAttributeTypedSetPtr& TypedSet = Input->GetTypedSet();
488   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
489   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Input->GetMappingKey())
492 Если (Output == nullptr)
494   Объявляет — const FBoundValueMap::FConstructArgs Args(Input->GetTypedSet(), Input->GetValueType(), OutputAllocator);
495   Записывает в Output значение MakeBoundValueMap<FBoneTransformAnimationAttribute>(Args)
498 Если (Base == nullptr)
500   Вызывает UE_LOGF(LogAnimation, Warning, "FMakeAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
501   Вызывает Output->FillWithIdentity(true)
502   Завершает вызов без значения
506 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
507 Вызывает check(Base->Num() == Output->Num())
510 Вызывает check(Base->GetTypedSet() == Input->GetTypedSet())
511 Вызывает check(Base->Num() == Input->Num())
513 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BaseBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Base);
514 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* InputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Input);
515 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Output);
517 Объявляет — const FBoneTransformAnimationAttribute* BaseTransformPtr = BaseBoneTransforms->GetData();
518 Объявляет — const FBoneTransformAnimationAttribute* InputTransformPtr = InputBoneTransforms->GetData();
519 Объявляет — FBoneTransformAnimationAttribute* OutputTransformPtr = OutputBoneTransforms->GetData();
520 Объявляет — const FBoneTransformAnimationAttribute* BaseTransformPtrEnd = BaseTransformPtr + BaseBoneTransforms->Num();
522 Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
524   Вызывает OutputTransformPtr->Value.SetRotation(InputTransformPtr->Value.GetRotation() * BaseTransformPtr->Value.GetRotation().Inverse())
525   Вызывает OutputTransformPtr->Value.SetTranslation(InputTransformPtr->Value.GetTranslation() - BaseTransformPtr->Value.GetTranslation())
530   Вызывает OutputTransformPtr->Value.SetScale3D(InputTransformPtr->Value.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransformPtr->Value.GetScale3D()) - 1.0f)
531   Вызывает OutputTransformPtr->Value.NormalizeRotation()
533   Операция — BaseTransformPtr++
534   Операция — InputTransformPtr++
535   Операция — OutputTransformPtr++
```

<a id="sym-337126"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 539 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 539–577

```
541 Вызывает check(Output == nullptr)
543 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BaseBoneTransforms = Cast<FBoneTransformAnimationAttribute>(Base);
544 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* InputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Input);
546 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = MakeUnboundValueMap<FBoneTransformAnimationAttribute>(OutputAllocator);
548 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [OutputBoneTransforms](FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* InputValue) { if (InputValue == nullptr) { // We have no input to subtract, skip it return; } // Missing values are set to the identity const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity; FBoneTransformAnimationAttribute Output; Output.Value.SetRotation(InputValue->Value.GetRotation() * BaseTransform.GetRotation().Inverse()); Output.Value.SetTranslation(InputValue->Value.GetTranslation() - BaseTransform.GetTranslation()); // additive scale considers how much it grow or lower // in order to support blending between different additive scale, we save [(target scale)/(source scale) - 1.f], and this can blend with // other delta scale value // when we apply to the another scale, we apply scale * (1 + [additive scale]) Output.Value.SetScale3D(InputValue->Value.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransform.GetScale3D()) - 1.0f); Output.Value.NormalizeRotation(); OutputBoneTransforms->Append(Name, Output); }, BaseBoneTransforms != nullptr ? BaseBoneTransforms->CreateConstIterator() : TUnboundValueMap<FBoneTransformAnimationAttribute>::FConstIterator(), InputBoneTransforms->CreateConstIterator())
576 Записывает в Output значение OutputBoneTransforms
```

<a id="sym-337127"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap::__anonacb22d550702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 551 · function

```
UE::UAF::Transformers::Private::FMakeAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap::__anonacb22d550702(FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* InputValue)
```

Лямбда AST · строки 551–572

```
550 Захват лямбды — [OutputBoneTransforms]
552 Если (InputValue == nullptr)
555   Завершает вызов без значения
559 Объявляет — const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity;
561 Объявляет — FBoneTransformAnimationAttribute Output;
562 Вызывает Output.Value.SetRotation(InputValue->Value.GetRotation() * BaseTransform.GetRotation().Inverse())
563 Вызывает Output.Value.SetTranslation(InputValue->Value.GetTranslation() - BaseTransform.GetTranslation())
568 Вызывает Output.Value.SetScale3D(InputValue->Value.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransform.GetScale3D()) - 1.0f)
569 Вызывает Output.Value.NormalizeRotation()
571 Вызывает OutputBoneTransforms->Append(Name, Output)
```

<a id="sym-337128"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 579 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 579–627

```
581 Если (Base == nullptr)
584   Объявляет — const FAttributeTypedSetPtr& TypedSet = Input->GetTypedSet();
585   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
586   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Input->GetMappingKey())
589 Если (Output == nullptr)
591   Объявляет — const FBoundValueMap::FConstructArgs Args(Input->GetTypedSet(), Input->GetValueType(), OutputAllocator);
592   Записывает в Output значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
595 Если (Base == nullptr)
597   Вызывает UE_LOGF(LogAnimation, Warning, "FMakeAdditiveSpace_FloatAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
598   Вызывает Output->FillWithIdentity(true)
599   Завершает вызов без значения
603 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
604 Вызывает check(Base->Num() == Output->Num())
607 Вызывает check(Base->GetTypedSet() == Input->GetTypedSet())
608 Вызывает check(Base->Num() == Input->Num())
610 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* BaseFloats = CastChecked<FFloatAnimationAttribute>(Base);
611 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* InputFloats = CastChecked<FFloatAnimationAttribute>(Input);
612 Объявляет — TBoundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(Output);
614 Объявляет — const FFloatAnimationAttribute* BaseFloatsPtr = BaseFloats->GetData();
615 Объявляет — const FFloatAnimationAttribute* InputFloatsPtr = InputFloats->GetData();
616 Объявляет — FFloatAnimationAttribute* OutputFloatsPtr = OutputFloats->GetData();
617 Объявляет — const FFloatAnimationAttribute* BaseFloatsPtrEnd = BaseFloatsPtr + BaseFloats->Num();
619 Цикл с условием — while (BaseFloatsPtr < BaseFloatsPtrEnd)
621   Записывает в OutputFloatsPtr->Value значение InputFloatsPtr->Value - BaseFloatsPtr->Value
623   Операция — BaseFloatsPtr++
624   Операция — InputFloatsPtr++
625   Операция — OutputFloatsPtr++
```

<a id="sym-337129"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 629 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 629–658

```
631 Вызывает check(Output == nullptr)
633 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* BaseFloats = Cast<FFloatAnimationAttribute>(Base);
634 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* InputFloats = CastChecked<FFloatAnimationAttribute>(Input);
636 Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* OutputFloats = MakeUnboundValueMap<FFloatAnimationAttribute>(OutputAllocator);
638 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [OutputFloats](FName Name, const FFloatAnimationAttribute* BaseValue, const FFloatAnimationAttribute* InputValue) { if (InputValue == nullptr) { // We have no input to subtract, skip it return; } // Missing values are set to 0.0 const float BaseFloat = BaseValue != nullptr ? BaseValue->Value : 0.0f; const FFloatAnimationAttribute Output{ InputValue->Value - BaseFloat }; OutputFloats->Append(Name, Output); }, BaseFloats != nullptr ? BaseFloats->CreateConstIterator() : TUnboundValueMap<FFloatAnimationAttribute>::FConstIterator(), InputFloats->CreateConstIterator())
657 Записывает в Output значение OutputFloats
```

<a id="sym-337130"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformUnboundValueMap::__anonacb22d550802

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 641 · function

```
UE::UAF::Transformers::Private::FMakeAdditiveSpace_FloatAttribute::TransformUnboundValueMap::__anonacb22d550802(FName Name, const FFloatAnimationAttribute* BaseValue, const FFloatAnimationAttribute* InputValue)
```

Лямбда AST · строки 641–653

```
640 Захват лямбды — [OutputFloats]
642 Если (InputValue == nullptr)
645   Завершает вызов без значения
649 Объявляет — const float BaseFloat = BaseValue != nullptr ? BaseValue->Value : 0.0f;
651 Объявляет — const FFloatAnimationAttribute Output{ InputValue->Value - BaseFloat };
652 Вызывает OutputFloats->Append(Name, Output)
```

<a id="sym-337131"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 660 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 660–708

```
662 Если (Base == nullptr)
665   Объявляет — const FAttributeTypedSetPtr& TypedSet = Input->GetTypedSet();
666   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
667   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Input->GetMappingKey())
670 Если (Output == nullptr)
672   Объявляет — const FBoundValueMap::FConstructArgs Args(Input->GetTypedSet(), Input->GetValueType(), OutputAllocator);
673   Записывает в Output значение MakeBoundValueMap<FIntegerAnimationAttribute>(Args)
676 Если (Base == nullptr)
678   Вызывает UE_LOGF(LogAnimation, Warning, "FMakeAdditiveSpace_IntegerAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
679   Вызывает Output->FillWithIdentity(true)
680   Завершает вызов без значения
684 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
685 Вызывает check(Base->Num() == Output->Num())
688 Вызывает check(Base->GetTypedSet() == Input->GetTypedSet())
689 Вызывает check(Base->Num() == Input->Num())
691 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* BaseIntegers = CastChecked<FIntegerAnimationAttribute>(Base);
692 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* InputIntegers = CastChecked<FIntegerAnimationAttribute>(Input);
693 Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(Output);
695 Объявляет — const FIntegerAnimationAttribute* BaseIntegersPtr = BaseIntegers->GetData();
696 Объявляет — const FIntegerAnimationAttribute* InputIntegersPtr = InputIntegers->GetData();
697 Объявляет — FIntegerAnimationAttribute* OutputIntegersPtr = OutputIntegers->GetData();
698 Объявляет — const FIntegerAnimationAttribute* BaseIntegersPtrEnd = BaseIntegersPtr + BaseIntegers->Num();
700 Цикл с условием — while (BaseIntegersPtr < BaseIntegersPtrEnd)
702   Записывает в OutputIntegersPtr->Value значение InputIntegersPtr->Value - BaseIntegersPtr->Value
704   Операция — BaseIntegersPtr++
705   Операция — InputIntegersPtr++
706   Операция — OutputIntegersPtr++
```

<a id="sym-337132"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 710 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 710–739

```
712 Вызывает check(Output == nullptr)
714 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* BaseIntegers = Cast<FIntegerAnimationAttribute>(Base);
715 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* InputIntegers = CastChecked<FIntegerAnimationAttribute>(Input);
717 Объявляет — TUnboundValueMap<FIntegerAnimationAttribute>* OutputInteger = MakeUnboundValueMap<FIntegerAnimationAttribute>(OutputAllocator);
719 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [OutputInteger](FName Name, const FIntegerAnimationAttribute* BaseValue, const FIntegerAnimationAttribute* InputValue) { if (InputValue == nullptr) { // We have no input to subtract, skip it return; } // Missing values are set to 0 const int32 BaseInteger = BaseValue != nullptr ? BaseValue->Value : 0; const FIntegerAnimationAttribute Output{ InputValue->Value - BaseInteger }; OutputInteger->Append(Name, Output); }, BaseIntegers != nullptr ? BaseIntegers->CreateConstIterator() : TUnboundValueMap<FIntegerAnimationAttribute>::FConstIterator(), InputIntegers->CreateConstIterator())
738 Записывает в Output значение OutputInteger
```

<a id="sym-337133"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformUnboundValueMap::__anonacb22d550902

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 722 · function

```
UE::UAF::Transformers::Private::FMakeAdditiveSpace_IntegerAttribute::TransformUnboundValueMap::__anonacb22d550902(FName Name, const FIntegerAnimationAttribute* BaseValue, const FIntegerAnimationAttribute* InputValue)
```

Лямбда AST · строки 722–734

```
721 Захват лямбды — [OutputInteger]
723 Если (InputValue == nullptr)
726   Завершает вызов без значения
730 Объявляет — const int32 BaseInteger = BaseValue != nullptr ? BaseValue->Value : 0;
732 Объявляет — const FIntegerAnimationAttribute Output{ InputValue->Value - BaseInteger };
733 Вызывает OutputInteger->Append(Name, Output)
```

<a id="sym-337134"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 741 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 741–796

```
743 Если (Base == nullptr)
746   Объявляет — const FAttributeTypedSetPtr& TypedSet = Input->GetTypedSet();
747   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
748   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Input->GetMappingKey())
751 Если (Output == nullptr)
753   Объявляет — const FBoundValueMap::FConstructArgs Args(Input->GetTypedSet(), Input->GetValueType(), OutputAllocator);
754   Записывает в Output значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
757 Если (Base == nullptr)
759   Вызывает UE_LOGF(LogAnimation, Warning, "FMakeAdditiveSpace_TransformAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
760   Вызывает Output->FillWithIdentity(true)
761   Завершает вызов без значения
765 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
766 Вызывает check(Base->Num() == Output->Num())
769 Вызывает check(Base->GetTypedSet() == Input->GetTypedSet())
770 Вызывает check(Base->Num() == Input->Num())
772 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* BaseTransforms = CastChecked<FTransformAnimationAttribute>(Base);
773 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* InputTransforms = CastChecked<FTransformAnimationAttribute>(Input);
774 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(Output);
776 Объявляет — const FTransformAnimationAttribute* BaseTransformPtr = BaseTransforms->GetData();
777 Объявляет — const FTransformAnimationAttribute* InputTransformPtr = InputTransforms->GetData();
778 Объявляет — FTransformAnimationAttribute* OutputTransformPtr = OutputTransforms->GetData();
779 Объявляет — const FTransformAnimationAttribute* BaseTransformPtrEnd = BaseTransformPtr + BaseTransforms->Num();
781 Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
783   Вызывает OutputTransformPtr->Value.SetRotation(InputTransformPtr->Value.GetRotation() * BaseTransformPtr->Value.GetRotation().Inverse())
784   Вызывает OutputTransformPtr->Value.SetTranslation(InputTransformPtr->Value.GetTranslation() - BaseTransformPtr->Value.GetTranslation())
789   Вызывает OutputTransformPtr->Value.SetScale3D(InputTransformPtr->Value.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransformPtr->Value.GetScale3D()) - 1.0f)
790   Вызывает OutputTransformPtr->Value.NormalizeRotation()
792   Операция — BaseTransformPtr++
793   Операция — InputTransformPtr++
794   Операция — OutputTransformPtr++
```

<a id="sym-337135"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 798 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 798–836

```
800 Вызывает check(Output == nullptr)
802 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* BaseTransforms = Cast<FTransformAnimationAttribute>(Base);
803 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* InputTransforms = CastChecked<FTransformAnimationAttribute>(Input);
805 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* OutputTransforms = MakeUnboundValueMap<FTransformAnimationAttribute>(OutputAllocator);
807 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [OutputTransforms](FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* InputValue) { if (InputValue == nullptr) { // We have no input to subtract, skip it return; } // Missing values are set to the identity const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity; FTransformAnimationAttribute Output; Output.Value.SetRotation(InputValue->Value.GetRotation() * BaseTransform.GetRotation().Inverse()); Output.Value.SetTranslation(InputValue->Value.GetTranslation() - BaseTransform.GetTranslation()); // additive scale considers how much it grow or lower // in order to support blending between different additive scale, we save [(target scale)/(source scale) - 1.f], and this can blend with // other delta scale value // when we apply to the another scale, we apply scale * (1 + [additive scale]) Output.Value.SetScale3D(InputValue->Value.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransform.GetScale3D()) - 1.0f); Output.Value.NormalizeRotation(); OutputTransforms->Append(Name, Output); }, BaseTransforms != nullptr ? BaseTransforms->CreateConstIterator() : TUnboundValueMap<FTransformAnimationAttribute>::FConstIterator(), InputTransforms->CreateConstIterator())
835 Записывает в Output значение OutputTransforms
```

<a id="sym-337136"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformUnboundValueMap::__anonacb22d550a02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 810 · function

```
UE::UAF::Transformers::Private::FMakeAdditiveSpace_TransformAttribute::TransformUnboundValueMap::__anonacb22d550a02(FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* InputValue)
```

Лямбда AST · строки 810–831

```
809 Захват лямбды — [OutputTransforms]
811 Если (InputValue == nullptr)
814   Завершает вызов без значения
818 Объявляет — const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity;
820 Объявляет — FTransformAnimationAttribute Output;
821 Вызывает Output.Value.SetRotation(InputValue->Value.GetRotation() * BaseTransform.GetRotation().Inverse())
822 Вызывает Output.Value.SetTranslation(InputValue->Value.GetTranslation() - BaseTransform.GetTranslation())
827 Вызывает Output.Value.SetScale3D(InputValue->Value.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransform.GetScale3D()) - 1.0f)
828 Вызывает Output.Value.NormalizeRotation()
830 Вызывает OutputTransforms->Append(Name, Output)
```

<a id="sym-337137"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 838 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 838–886

```
840 Если (Base == nullptr)
843   Объявляет — const FAttributeTypedSetPtr& TypedSet = Input->GetTypedSet();
844   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
845   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Input->GetMappingKey())
848 Если (Output == nullptr)
850   Объявляет — const FBoundValueMap::FConstructArgs Args(Input->GetTypedSet(), Input->GetValueType(), OutputAllocator);
851   Записывает в Output значение MakeBoundValueMap<FVectorAnimationAttribute>(Args)
854 Если (Base == nullptr)
856   Вызывает UE_LOGF(LogAnimation, Warning, "FMakeAdditiveSpace_VectorAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
857   Вызывает Output->FillWithIdentity(true)
858   Завершает вызов без значения
862 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
863 Вызывает check(Base->Num() == Output->Num())
866 Вызывает check(Base->GetTypedSet() == Input->GetTypedSet())
867 Вызывает check(Base->Num() == Input->Num())
869 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* BaseVectors = CastChecked<FVectorAnimationAttribute>(Base);
870 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* InputVectors = CastChecked<FVectorAnimationAttribute>(Input);
871 Объявляет — TBoundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(Output);
873 Объявляет — const FVectorAnimationAttribute* BaseVectorPtr = BaseVectors->GetData();
874 Объявляет — const FVectorAnimationAttribute* InputVectorPtr = InputVectors->GetData();
875 Объявляет — FVectorAnimationAttribute* OutputVectorPtr = OutputVectors->GetData();
876 Объявляет — const FVectorAnimationAttribute* BaseVectorPtrEnd = BaseVectorPtr + BaseVectors->Num();
878 Цикл с условием — while (BaseVectorPtr < BaseVectorPtrEnd)
880   Записывает в OutputVectorPtr->Value значение InputVectorPtr->Value - BaseVectorPtr->Value
882   Операция — BaseVectorPtr++
883   Операция — InputVectorPtr++
884   Операция — OutputVectorPtr++
```

<a id="sym-337138"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 888 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 888–917

```
890 Вызывает check(Output == nullptr)
892 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* BaseVectors = Cast<FVectorAnimationAttribute>(Base);
893 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* InputVectors = CastChecked<FVectorAnimationAttribute>(Input);
895 Объявляет — TUnboundValueMap<FVectorAnimationAttribute>* OutputVectors = MakeUnboundValueMap<FVectorAnimationAttribute>(OutputAllocator);
897 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [OutputVectors](FName Name, const FVectorAnimationAttribute* BaseValue, const FVectorAnimationAttribute* InputValue) { if (InputValue == nullptr) { // We have no input to subtract, skip it return; } // Missing values are set to 0.0 const FVector BaseVector = BaseValue != nullptr ? BaseValue->Value : FVector::ZeroVector; const FVectorAnimationAttribute Output{ InputValue->Value - BaseVector }; OutputVectors->Append(Name, Output); }, BaseVectors != nullptr ? BaseVectors->CreateConstIterator() : TUnboundValueMap<FVectorAnimationAttribute>::FConstIterator(), InputVectors->CreateConstIterator())
916 Записывает в Output значение OutputVectors
```

<a id="sym-337139"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformUnboundValueMap::__anonacb22d550b02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 900 · function

```
UE::UAF::Transformers::Private::FMakeAdditiveSpace_VectorAttribute::TransformUnboundValueMap::__anonacb22d550b02(FName Name, const FVectorAnimationAttribute* BaseValue, const FVectorAnimationAttribute* InputValue)
```

Лямбда AST · строки 900–912

```
899 Захват лямбды — [OutputVectors]
901 Если (InputValue == nullptr)
904   Завершает вызов без значения
908 Объявляет — const FVector BaseVector = BaseValue != nullptr ? BaseValue->Value : FVector::ZeroVector;
910 Объявляет — const FVectorAnimationAttribute Output{ InputValue->Value - BaseVector };
911 Вызывает OutputVectors->Append(Name, Output)
```

<a id="sym-337140"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 919 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Input,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 919–968

```
921 Если (Base == nullptr)
924   Объявляет — const FAttributeTypedSetPtr& TypedSet = Input->GetTypedSet();
925   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
926   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Input->GetMappingKey())
929 Если (Output == nullptr)
931   Объявляет — const FBoundValueMap::FConstructArgs Args(Input->GetTypedSet(), Input->GetValueType(), OutputAllocator);
932   Записывает в Output значение MakeBoundValueMap<FQuaternionAnimationAttribute>(Args)
935 Если (Base == nullptr)
937   Вызывает UE_LOGF(LogAnimation, Warning, "FMakeAdditiveSpace_QuaternionAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
938   Вызывает Output->FillWithIdentity(true)
939   Завершает вызов без значения
943 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
944 Вызывает check(Base->Num() == Output->Num())
947 Вызывает check(Base->GetTypedSet() == Input->GetTypedSet())
948 Вызывает check(Base->Num() == Input->Num())
950 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* BaseQuaternions = CastChecked<FQuaternionAnimationAttribute>(Base);
951 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* InputQuaternions = CastChecked<FQuaternionAnimationAttribute>(Input);
952 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(Output);
954 Объявляет — const FQuaternionAnimationAttribute* BaseQuaternionPtr = BaseQuaternions->GetData();
955 Объявляет — const FQuaternionAnimationAttribute* InputQuaternionPtr = InputQuaternions->GetData();
956 Объявляет — FQuaternionAnimationAttribute* OutputQuaternionPtr = OutputQuaternions->GetData();
957 Объявляет — const FQuaternionAnimationAttribute* BaseQuaternionEndPtr = BaseQuaternionPtr + BaseQuaternions->Num();
959 Цикл с условием — while (BaseQuaternionPtr < BaseQuaternionEndPtr)
961   Записывает в OutputQuaternionPtr->Value значение InputQuaternionPtr->Value * BaseQuaternionPtr->Value.Inverse()
962   Вызывает OutputQuaternionPtr->Value.Normalize()
964   Операция — BaseQuaternionPtr++
965   Операция — InputQuaternionPtr++
966   Операция — OutputQuaternionPtr++
```

<a id="sym-337141"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 970 · function

```
void UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Input,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 970–1001

```
972 Вызывает check(Output == nullptr)
974 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* BaseQuaternions = Cast<FQuaternionAnimationAttribute>(Base);
975 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* InputQuaternions = CastChecked<FQuaternionAnimationAttribute>(Input);
977 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = MakeUnboundValueMap<FQuaternionAnimationAttribute>(OutputAllocator);
979 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [OutputQuaternions](FName Name, const FQuaternionAnimationAttribute* BaseValue, const FQuaternionAnimationAttribute* InputValue) { if (InputValue == nullptr) { // We have no input to subtract, skip it return; } // Missing values are set to identity const FQuat BaseQuaternion = BaseValue != nullptr ? BaseValue->Value : FQuat::Identity; FQuaternionAnimationAttribute Output{ InputValue->Value * BaseQuaternion.Inverse() }; Output.Value.Normalize(); OutputQuaternions->Append(Name, Output); }, BaseQuaternions != nullptr ? BaseQuaternions->CreateConstIterator() : TUnboundValueMap<FQuaternionAnimationAttribute>::FConstIterator(), InputQuaternions->CreateConstIterator())
1000 Записывает в Output значение OutputQuaternions
```

<a id="sym-337142"></a>

## UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap::__anonacb22d550c02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 982 · function

```
UE::UAF::Transformers::Private::FMakeAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap::__anonacb22d550c02(FName Name, const FQuaternionAnimationAttribute* BaseValue, const FQuaternionAnimationAttribute* InputValue)
```

Лямбда AST · строки 982–996

```
981 Захват лямбды — [OutputQuaternions]
983 Если (InputValue == nullptr)
986   Завершает вызов без значения
990 Объявляет — const FQuat BaseQuaternion = BaseValue != nullptr ? BaseValue->Value : FQuat::Identity;
992 Объявляет — FQuaternionAnimationAttribute Output{ InputValue->Value * BaseQuaternion.Inverse() };
993 Вызывает Output.Value.Normalize()
995 Вызывает OutputQuaternions->Append(Name, Output)
```

<a id="sym-337143"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1006 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1006–1102

```
1008 Если (Base == nullptr)
1011   Объявляет — const FAttributeTypedSetPtr& TypedSet = Additive->GetTypedSet();
1012   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
1013   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Additive->GetMappingKey())
1016 Если (Output == nullptr)
1018   Объявляет — const FBoundValueMap::FConstructArgs Args(Additive->GetTypedSet(), Additive->GetValueType(), OutputAllocator);
1019   Записывает в Output значение MakeBoundValueMap<FBoneTransformAnimationAttribute>(Args)
1022 Если (Base == nullptr)
1024   Вызывает UE_LOGF(LogAnimation, Warning, "FApplyAdditiveSpace_BoneTransformAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
1025   Вызывает Output->FillWithIdentity(false)
1026   Завершает вызов без значения
1030 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
1031 Вызывает check(Base->Num() == Output->Num())
1034 Вызывает check(Base->GetTypedSet() == Additive->GetTypedSet())
1035 Вызывает check(Base->Num() == Additive->Num())
1037 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BaseBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Base);
1038 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* AdditiveBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Additive);
1039 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Output);
1041 Объявляет — const FBoneTransformAnimationAttribute* BaseTransformPtr = BaseBoneTransforms->GetData();
1042 Объявляет — const FBoneTransformAnimationAttribute* AdditiveTransformPtr = AdditiveBoneTransforms->GetData();
1043 Объявляет — FBoneTransformAnimationAttribute* OutputTransformPtr = OutputBoneTransforms->GetData();
1044 Объявляет — const FBoneTransformAnimationAttribute* BaseTransformPtrEnd = BaseTransformPtr + BaseBoneTransforms->Num();
1046 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
1048   Вызывает check(Base->GetTypedSet() == PerValueWeights->GetTypedSet())
1049   Вызывает check(Base->Num() == PerValueWeights->Num())
1051   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
1053   Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
1055     Объявляет — FTransform Result = BaseTransformPtr->Value;
1056     Вызывает FTransform::BlendFromIdentityAndAccumulate(Result, AdditiveTransformPtr->Value, ScalarRegister(PerValueWeightsPtr->Value))
1058     Записывает в OutputTransformPtr->Value значение Result
1060     Операция — BaseTransformPtr++
1061     Операция — AdditiveTransformPtr++
1062     Операция — PerValueWeightsPtr++
1063     Операция — OutputTransformPtr++
1066 Иначе
1068   Объявляет — const ScalarRegister VDefaultWeight(DefaultWeight);
1070   Если (FAnimWeight::IsFullWeight(DefaultWeight))
1073     Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
1076       Объявляет — FTransform Result = BaseTransformPtr->Value;
1077       Вызывает Result.AccumulateWithAdditiveScale(AdditiveTransformPtr->Value, VDefaultWeight)
1079       Записывает в OutputTransformPtr->Value значение Result
1081       Операция — BaseTransformPtr++
1082       Операция — AdditiveTransformPtr++
1083       Операция — OutputTransformPtr++
1086   Иначе
1089     Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
1091       Объявляет — FTransform Result = BaseTransformPtr->Value;
1092       Вызывает FTransform::BlendFromIdentityAndAccumulate(Result, AdditiveTransformPtr->Value, VDefaultWeight)
1094       Записывает в OutputTransformPtr->Value значение Result
1096       Операция — BaseTransformPtr++
1097       Операция — AdditiveTransformPtr++
1098       Операция — OutputTransformPtr++
```

<a id="sym-337144"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1104 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1104–1162

```
1106 Вызывает check(Output == nullptr)
1108 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BaseBoneTransforms = Cast<FBoneTransformAnimationAttribute>(Base);
1109 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* AdditiveBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Additive);
1111 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = MakeUnboundValueMap<FBoneTransformAnimationAttribute>(OutputAllocator);
1113 Объявляет — const ScalarRegister VAdditiveWeight(AdditiveWeight);
1115 Если (FAnimWeight::IsFullWeight(AdditiveWeight))
1118   Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [VAdditiveWeight, OutputBoneTransforms](FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* AdditiveValue) { // Missing values are set to the identity const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity; FBoneTransformAnimationAttribute Output{ BaseTransform }; if (AdditiveValue != nullptr) { // TODO: The VAdditiveWeight is practically 1.0, can assume that it is? Output.Value.AccumulateWithAdditiveScale(AdditiveValue->Value, VAdditiveWeight); } OutputBoneTransforms->Append(Name, Output); }, BaseBoneTransforms != nullptr ? BaseBoneTransforms->CreateConstIterator() : TUnboundValueMap<FBoneTransformAnimationAttribute>::FConstIterator(), AdditiveBoneTransforms->CreateConstIterator())
1138 Иначе
1141   Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [VAdditiveWeight, OutputBoneTransforms](FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* AdditiveValue) { // Missing values are set to the identity const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity; FBoneTransformAnimationAttribute Output{ BaseTransform }; if (AdditiveValue != nullptr) { FTransform::BlendFromIdentityAndAccumulate(Output.Value, AdditiveValue->Value, VAdditiveWeight); } OutputBoneTransforms->Append(Name, Output); }, BaseBoneTransforms != nullptr ? BaseBoneTransforms->CreateConstIterator() : TUnboundValueMap<FBoneTransformAnimationAttribute>::FConstIterator(), AdditiveBoneTransforms->CreateConstIterator())
1161 Записывает в Output значение OutputBoneTransforms
```

<a id="sym-337145"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap::__anonacb22d550d02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1121 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap::__anonacb22d550d02(FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1121–1134

```
1120 Захват лямбды — [VAdditiveWeight, OutputBoneTransforms]
1123 Объявляет — const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity;
1125 Объявляет — FBoneTransformAnimationAttribute Output{ BaseTransform };
1127 Если (AdditiveValue != nullptr)
1130   Вызывает Output.Value.AccumulateWithAdditiveScale(AdditiveValue->Value, VAdditiveWeight)
1133 Вызывает OutputBoneTransforms->Append(Name, Output)
```

<a id="sym-337146"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap::__anonacb22d550e02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1144 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_BoneTransformAttribute::TransformUnboundValueMap::__anonacb22d550e02(FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1144–1156

```
1143 Захват лямбды — [VAdditiveWeight, OutputBoneTransforms]
1146 Объявляет — const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity;
1148 Объявляет — FBoneTransformAnimationAttribute Output{ BaseTransform };
1150 Если (AdditiveValue != nullptr)
1152   Вызывает FTransform::BlendFromIdentityAndAccumulate(Output.Value, AdditiveValue->Value, VAdditiveWeight)
1155 Вызывает OutputBoneTransforms->Append(Name, Output)
```

<a id="sym-337147"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1164 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1164–1232

```
1166 Если (Base == nullptr)
1169   Объявляет — const FAttributeTypedSetPtr& TypedSet = Additive->GetTypedSet();
1170   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
1171   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Additive->GetMappingKey())
1174 Если (Output == nullptr)
1176   Объявляет — const FBoundValueMap::FConstructArgs Args(Additive->GetTypedSet(), Additive->GetValueType(), OutputAllocator);
1177   Записывает в Output значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
1180 Если (Base == nullptr)
1182   Вызывает UE_LOGF(LogAnimation, Warning, "FApplyAdditiveSpace_FloatAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
1183   Вызывает Output->FillWithIdentity(false)
1184   Завершает вызов без значения
1188 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
1189 Вызывает check(Base->Num() == Output->Num())
1192 Вызывает check(Base->GetTypedSet() == Additive->GetTypedSet())
1193 Вызывает check(Base->Num() == Additive->Num())
1195 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* BaseFloats = CastChecked<FFloatAnimationAttribute>(Base);
1196 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* AdditiveFloats = CastChecked<FFloatAnimationAttribute>(Additive);
1197 Объявляет — TBoundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(Output);
1199 Объявляет — const FFloatAnimationAttribute* BaseFloatsPtr = BaseFloats->GetData();
1200 Объявляет — const FFloatAnimationAttribute* AdditiveFloatsPtr = AdditiveFloats->GetData();
1201 Объявляет — FFloatAnimationAttribute* OutputFloatsPtr = OutputFloats->GetData();
1202 Объявляет — const FFloatAnimationAttribute* BaseFloatsPtrEnd = BaseFloatsPtr + BaseFloats->Num();
1204 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
1206   Вызывает check(Base->GetTypedSet() == PerValueWeights->GetTypedSet())
1207   Вызывает check(Base->Num() == PerValueWeights->Num())
1209   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
1211   Цикл с условием — while (BaseFloatsPtr < BaseFloatsPtrEnd)
1213     Записывает в OutputFloatsPtr->Value значение BaseFloatsPtr->Value + (PerValueWeightsPtr->Value * AdditiveFloatsPtr->Value)
1215     Операция — BaseFloatsPtr++
1216     Операция — AdditiveFloatsPtr++
1217     Операция — PerValueWeightsPtr++
1218     Операция — OutputFloatsPtr++
1221 Иначе
1223   Цикл с условием — while (BaseFloatsPtr < BaseFloatsPtrEnd)
1225     Записывает в OutputFloatsPtr->Value значение BaseFloatsPtr->Value + (DefaultWeight * AdditiveFloatsPtr->Value)
1227     Операция — BaseFloatsPtr++
1228     Операция — AdditiveFloatsPtr++
1229     Операция — OutputFloatsPtr++
```

<a id="sym-337148"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1234 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1234–1258

```
1236 Вызывает check(Output == nullptr)
1238 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* BaseFloats = Cast<FFloatAnimationAttribute>(Base);
1239 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* AdditiveFloats = CastChecked<FFloatAnimationAttribute>(Additive);
1241 Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* OutputFloats = MakeUnboundValueMap<FFloatAnimationAttribute>(OutputAllocator);
1243 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [AdditiveWeight, OutputFloats](FName Name, const FFloatAnimationAttribute* BaseValue, const FFloatAnimationAttribute* AdditiveValue) { // Missing values are set to 0.0 const float BaseFloat = BaseValue != nullptr ? BaseValue->Value : 0.0f; const float AdditiveFloat = AdditiveValue != nullptr ? AdditiveValue->Value : 0.0f; const FFloatAnimationAttribute Output{ BaseFloat + (AdditiveWeight * AdditiveFloat) }; OutputFloats->Append(Name, Output); }, BaseFloats != nullptr ? BaseFloats->CreateConstIterator() : TUnboundValueMap<FFloatAnimationAttribute>::FConstIterator(), AdditiveFloats->CreateConstIterator())
1257 Записывает в Output значение OutputFloats
```

<a id="sym-337149"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformUnboundValueMap::__anonacb22d550f02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1246 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_FloatAttribute::TransformUnboundValueMap::__anonacb22d550f02(FName Name, const FFloatAnimationAttribute* BaseValue, const FFloatAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1246–1253

```
1245 Захват лямбды — [AdditiveWeight, OutputFloats]
1248 Объявляет — const float BaseFloat = BaseValue != nullptr ? BaseValue->Value : 0.0f;
1249 Объявляет — const float AdditiveFloat = AdditiveValue != nullptr ? AdditiveValue->Value : 0.0f;
1251 Объявляет — const FFloatAnimationAttribute Output{ BaseFloat + (AdditiveWeight * AdditiveFloat) };
1252 Вызывает OutputFloats->Append(Name, Output)
```

<a id="sym-337150"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1260 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1260–1328

```
1262 Если (Base == nullptr)
1265   Объявляет — const FAttributeTypedSetPtr& TypedSet = Additive->GetTypedSet();
1266   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
1267   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Additive->GetMappingKey())
1270 Если (Output == nullptr)
1272   Объявляет — const FBoundValueMap::FConstructArgs Args(Additive->GetTypedSet(), Additive->GetValueType(), OutputAllocator);
1273   Записывает в Output значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
1276 Если (Base == nullptr)
1278   Вызывает UE_LOGF(LogAnimation, Warning, "FApplyAdditiveSpace_IntegerAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
1279   Вызывает Output->FillWithIdentity(false)
1280   Завершает вызов без значения
1284 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
1285 Вызывает check(Base->Num() == Output->Num())
1288 Вызывает check(Base->GetTypedSet() == Additive->GetTypedSet())
1289 Вызывает check(Base->Num() == Additive->Num())
1291 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* BaseIntegers = CastChecked<FIntegerAnimationAttribute>(Base);
1292 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* AdditiveIntegers = CastChecked<FIntegerAnimationAttribute>(Additive);
1293 Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(Output);
1295 Объявляет — const FIntegerAnimationAttribute* BaseIntegerPtr = BaseIntegers->GetData();
1296 Объявляет — const FIntegerAnimationAttribute* AdditiveIntegerPtr = AdditiveIntegers->GetData();
1297 Объявляет — FIntegerAnimationAttribute* OutputIntegerPtr = OutputIntegers->GetData();
1298 Объявляет — const FIntegerAnimationAttribute* BaseIntegerPtrEnd = BaseIntegerPtr + BaseIntegers->Num();
1300 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
1302   Вызывает check(Base->GetTypedSet() == PerValueWeights->GetTypedSet())
1303   Вызывает check(Base->Num() == PerValueWeights->Num())
1305   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
1307   Цикл с условием — while (BaseIntegerPtr < BaseIntegerPtrEnd)
1309     Записывает в OutputIntegerPtr->Value значение BaseIntegerPtr->Value + static_cast<int32>(PerValueWeightsPtr->Value * AdditiveIntegerPtr->Value)
1311     Операция — BaseIntegerPtr++
1312     Операция — AdditiveIntegerPtr++
1313     Операция — PerValueWeightsPtr++
1314     Операция — OutputIntegerPtr++
1317 Иначе
1319   Цикл с условием — while (BaseIntegerPtr < BaseIntegerPtrEnd)
1321     Записывает в OutputIntegerPtr->Value значение BaseIntegerPtr->Value + static_cast<int32>(DefaultWeight * AdditiveIntegerPtr->Value)
1323     Операция — BaseIntegerPtr++
1324     Операция — AdditiveIntegerPtr++
1325     Операция — OutputIntegerPtr++
```

<a id="sym-337151"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1330 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1330–1354

```
1332 Вызывает check(Output == nullptr)
1334 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* BaseIntegers = Cast<FIntegerAnimationAttribute>(Base);
1335 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* AdditiveIntegers = CastChecked<FIntegerAnimationAttribute>(Additive);
1337 Объявляет — TUnboundValueMap<FIntegerAnimationAttribute>* OutputIntegers = MakeUnboundValueMap<FIntegerAnimationAttribute>(OutputAllocator);
1339 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [AdditiveWeight, OutputIntegers](FName Name, const FIntegerAnimationAttribute* BaseValue, const FIntegerAnimationAttribute* AdditiveValue) { // Missing values are set to 0 const int32 BaseInteger = BaseValue != nullptr ? BaseValue->Value : 0; const int32 AdditiveInteger = AdditiveValue != nullptr ? AdditiveValue->Value : 0; const FIntegerAnimationAttribute Output{ BaseInteger + static_cast<int32>(AdditiveWeight * AdditiveInteger) }; OutputIntegers->Append(Name, Output); }, BaseIntegers != nullptr ? BaseIntegers->CreateConstIterator() : TUnboundValueMap<FIntegerAnimationAttribute>::FConstIterator(), AdditiveIntegers->CreateConstIterator())
1353 Записывает в Output значение OutputIntegers
```

<a id="sym-337152"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformUnboundValueMap::__anonacb22d551002

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1342 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_IntegerAttribute::TransformUnboundValueMap::__anonacb22d551002(FName Name, const FIntegerAnimationAttribute* BaseValue, const FIntegerAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1342–1349

```
1341 Захват лямбды — [AdditiveWeight, OutputIntegers]
1344 Объявляет — const int32 BaseInteger = BaseValue != nullptr ? BaseValue->Value : 0;
1345 Объявляет — const int32 AdditiveInteger = AdditiveValue != nullptr ? AdditiveValue->Value : 0;
1347 Объявляет — const FIntegerAnimationAttribute Output{ BaseInteger + static_cast<int32>(AdditiveWeight * AdditiveInteger) };
1348 Вызывает OutputIntegers->Append(Name, Output)
```

<a id="sym-337153"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1356 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1356–1452

```
1358 Если (Base == nullptr)
1361   Объявляет — const FAttributeTypedSetPtr& TypedSet = Additive->GetTypedSet();
1362   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
1363   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Additive->GetMappingKey())
1366 Если (Output == nullptr)
1368   Объявляет — const FBoundValueMap::FConstructArgs Args(Additive->GetTypedSet(), Additive->GetValueType(), OutputAllocator);
1369   Записывает в Output значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
1372 Если (Base == nullptr)
1374   Вызывает UE_LOGF(LogAnimation, Warning, "FApplyAdditiveSpace_TransformAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
1375   Вызывает Output->FillWithIdentity(false)
1376   Завершает вызов без значения
1380 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
1381 Вызывает check(Base->Num() == Output->Num())
1384 Вызывает check(Base->GetTypedSet() == Additive->GetTypedSet())
1385 Вызывает check(Base->Num() == Additive->Num())
1387 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* BaseTransforms = CastChecked<FTransformAnimationAttribute>(Base);
1388 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* AdditiveTransforms = CastChecked<FTransformAnimationAttribute>(Additive);
1389 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(Output);
1391 Объявляет — const FTransformAnimationAttribute* BaseTransformPtr = BaseTransforms->GetData();
1392 Объявляет — const FTransformAnimationAttribute* AdditiveTransformPtr = AdditiveTransforms->GetData();
1393 Объявляет — FTransformAnimationAttribute* OutputTransformPtr = OutputTransforms->GetData();
1394 Объявляет — const FTransformAnimationAttribute* BaseTransformPtrEnd = BaseTransformPtr + BaseTransforms->Num();
1396 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
1398   Вызывает check(Base->GetTypedSet() == PerValueWeights->GetTypedSet())
1399   Вызывает check(Base->Num() == PerValueWeights->Num())
1401   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
1403   Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
1405     Объявляет — FTransform Result = BaseTransformPtr->Value;
1406     Вызывает FTransform::BlendFromIdentityAndAccumulate(Result, AdditiveTransformPtr->Value, ScalarRegister(PerValueWeightsPtr->Value))
1408     Записывает в OutputTransformPtr->Value значение Result
1410     Операция — BaseTransformPtr++
1411     Операция — AdditiveTransformPtr++
1412     Операция — PerValueWeightsPtr++
1413     Операция — OutputTransformPtr++
1416 Иначе
1418   Объявляет — const ScalarRegister VDefaultWeight(DefaultWeight);
1420   Если (FAnimWeight::IsFullWeight(DefaultWeight))
1423     Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
1426       Объявляет — FTransform Result = BaseTransformPtr->Value;
1427       Вызывает Result.AccumulateWithAdditiveScale(AdditiveTransformPtr->Value, VDefaultWeight)
1429       Записывает в OutputTransformPtr->Value значение Result
1431       Операция — BaseTransformPtr++
1432       Операция — AdditiveTransformPtr++
1433       Операция — OutputTransformPtr++
1436   Иначе
1439     Цикл с условием — while (BaseTransformPtr < BaseTransformPtrEnd)
1441       Объявляет — FTransform Result = BaseTransformPtr->Value;
1442       Вызывает FTransform::BlendFromIdentityAndAccumulate(Result, AdditiveTransformPtr->Value, VDefaultWeight)
1444       Записывает в OutputTransformPtr->Value значение Result
1446       Операция — BaseTransformPtr++
1447       Операция — AdditiveTransformPtr++
1448       Операция — OutputTransformPtr++
```

<a id="sym-337154"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1454 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1454–1512

```
1456 Вызывает check(Output == nullptr)
1458 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* BaseTransforms = Cast<FTransformAnimationAttribute>(Base);
1459 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* AdditiveTransforms = CastChecked<FTransformAnimationAttribute>(Additive);
1461 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* OutputTransforms = MakeUnboundValueMap<FTransformAnimationAttribute>(OutputAllocator);
1463 Объявляет — const ScalarRegister VAdditiveWeight(AdditiveWeight);
1465 Если (FAnimWeight::IsFullWeight(AdditiveWeight))
1468   Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [VAdditiveWeight, OutputTransforms](FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* AdditiveValue) { // Missing values are set to the identity const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity; FTransformAnimationAttribute Output{ BaseTransform }; if (AdditiveValue != nullptr) { // TODO: The VAdditiveWeight is practically 1.0, can assume that it is? Output.Value.AccumulateWithAdditiveScale(AdditiveValue->Value, VAdditiveWeight); } OutputTransforms->Append(Name, Output); }, BaseTransforms != nullptr ? BaseTransforms->CreateConstIterator() : TUnboundValueMap<FTransformAnimationAttribute>::FConstIterator(), AdditiveTransforms->CreateConstIterator())
1488 Иначе
1491   Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [VAdditiveWeight, OutputTransforms](FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* AdditiveValue) { // Missing values are set to the identity const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity; FTransformAnimationAttribute Output{ BaseTransform }; if (AdditiveValue != nullptr) { FTransform::BlendFromIdentityAndAccumulate(Output.Value, AdditiveValue->Value, VAdditiveWeight); } OutputTransforms->Append(Name, Output); }, BaseTransforms != nullptr ? BaseTransforms->CreateConstIterator() : TUnboundValueMap<FTransformAnimationAttribute>::FConstIterator(), AdditiveTransforms->CreateConstIterator())
1511 Записывает в Output значение OutputTransforms
```

<a id="sym-337155"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap::__anonacb22d551102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1471 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap::__anonacb22d551102(FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1471–1484

```
1470 Захват лямбды — [VAdditiveWeight, OutputTransforms]
1473 Объявляет — const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity;
1475 Объявляет — FTransformAnimationAttribute Output{ BaseTransform };
1477 Если (AdditiveValue != nullptr)
1480   Вызывает Output.Value.AccumulateWithAdditiveScale(AdditiveValue->Value, VAdditiveWeight)
1483 Вызывает OutputTransforms->Append(Name, Output)
```

<a id="sym-337156"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap::__anonacb22d551202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1494 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_TransformAttribute::TransformUnboundValueMap::__anonacb22d551202(FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1494–1506

```
1493 Захват лямбды — [VAdditiveWeight, OutputTransforms]
1496 Объявляет — const FTransform& BaseTransform = BaseValue != nullptr ? BaseValue->Value : FTransform::Identity;
1498 Объявляет — FTransformAnimationAttribute Output{ BaseTransform };
1500 Если (AdditiveValue != nullptr)
1502   Вызывает FTransform::BlendFromIdentityAndAccumulate(Output.Value, AdditiveValue->Value, VAdditiveWeight)
1505 Вызывает OutputTransforms->Append(Name, Output)
```

<a id="sym-337157"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1514 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1514–1582

```
1516 Если (Base == nullptr)
1519   Объявляет — const FAttributeTypedSetPtr& TypedSet = Additive->GetTypedSet();
1520   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
1521   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Additive->GetMappingKey())
1524 Если (Output == nullptr)
1526   Объявляет — const FBoundValueMap::FConstructArgs Args(Additive->GetTypedSet(), Additive->GetValueType(), OutputAllocator);
1527   Записывает в Output значение MakeBoundValueMap<FVectorAnimationAttribute>(Args)
1530 Если (Base == nullptr)
1532   Вызывает UE_LOGF(LogAnimation, Warning, "FApplyAdditiveSpace_VectorAttribute::TransformBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
1533   Вызывает Output->FillWithIdentity(false)
1534   Завершает вызов без значения
1538 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
1539 Вызывает check(Base->Num() == Output->Num())
1542 Вызывает check(Base->GetTypedSet() == Additive->GetTypedSet())
1543 Вызывает check(Base->Num() == Additive->Num())
1545 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* BaseVectors = CastChecked<FVectorAnimationAttribute>(Base);
1546 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* AdditiveVectors = CastChecked<FVectorAnimationAttribute>(Additive);
1547 Объявляет — TBoundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(Output);
1549 Объявляет — const FVectorAnimationAttribute* BaseVectorPtr = BaseVectors->GetData();
1550 Объявляет — const FVectorAnimationAttribute* AdditiveVectorPtr = AdditiveVectors->GetData();
1551 Объявляет — FVectorAnimationAttribute* OutputVectorPtr = OutputVectors->GetData();
1552 Объявляет — const FVectorAnimationAttribute* BaseVectorPtrEnd = BaseVectorPtr + BaseVectors->Num();
1554 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
1556   Вызывает check(Base->GetTypedSet() == PerValueWeights->GetTypedSet())
1557   Вызывает check(Base->Num() == PerValueWeights->Num())
1559   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
1561   Цикл с условием — while (BaseVectorPtr < BaseVectorPtrEnd)
1563     Записывает в OutputVectorPtr->Value значение BaseVectorPtr->Value + (PerValueWeightsPtr->Value * AdditiveVectorPtr->Value)
1565     Операция — BaseVectorPtr++
1566     Операция — AdditiveVectorPtr++
1567     Операция — PerValueWeightsPtr++
1568     Операция — OutputVectorPtr++
1571 Иначе
1573   Цикл с условием — while (BaseVectorPtr < BaseVectorPtrEnd)
1575     Записывает в OutputVectorPtr->Value значение BaseVectorPtr->Value + (DefaultWeight * AdditiveVectorPtr->Value)
1577     Операция — BaseVectorPtr++
1578     Операция — AdditiveVectorPtr++
1579     Операция — OutputVectorPtr++
```

<a id="sym-337158"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1584 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1584–1608

```
1586 Вызывает check(Output == nullptr)
1588 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* BaseVectors = Cast<FVectorAnimationAttribute>(Base);
1589 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* AdditiveVectors = CastChecked<FVectorAnimationAttribute>(Additive);
1591 Объявляет — TUnboundValueMap<FVectorAnimationAttribute>* OutputVectors = MakeUnboundValueMap<FVectorAnimationAttribute>(OutputAllocator);
1593 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [AdditiveWeight, OutputVectors](FName Name, const FVectorAnimationAttribute* BaseValue, const FVectorAnimationAttribute* AdditiveValue) { // Missing values are set to identity const FVector BaseVector = BaseValue != nullptr ? BaseValue->Value : FVector::ZeroVector; const FVector AdditiveVector = AdditiveValue != nullptr ? AdditiveValue->Value : FVector::ZeroVector; const FVectorAnimationAttribute Output{ BaseVector + (AdditiveWeight * AdditiveVector) }; OutputVectors->Append(Name, Output); }, BaseVectors != nullptr ? BaseVectors->CreateConstIterator() : TUnboundValueMap<FVectorAnimationAttribute>::FConstIterator(), AdditiveVectors->CreateConstIterator())
1607 Записывает в Output значение OutputVectors
```

<a id="sym-337159"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformUnboundValueMap::__anonacb22d551302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1596 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_VectorAttribute::TransformUnboundValueMap::__anonacb22d551302(FName Name, const FVectorAnimationAttribute* BaseValue, const FVectorAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1596–1603

```
1595 Захват лямбды — [AdditiveWeight, OutputVectors]
1598 Объявляет — const FVector BaseVector = BaseValue != nullptr ? BaseValue->Value : FVector::ZeroVector;
1599 Объявляет — const FVector AdditiveVector = AdditiveValue != nullptr ? AdditiveValue->Value : FVector::ZeroVector;
1601 Объявляет — const FVectorAnimationAttribute Output{ BaseVector + (AdditiveWeight * AdditiveVector) };
1602 Вызывает OutputVectors->Append(Name, Output)
```

<a id="sym-337160"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1610 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Additive,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1610–1680

```
1612 Если (Base == nullptr)
1615   Объявляет — const FAttributeTypedSetPtr& TypedSet = Additive->GetTypedSet();
1616   Объявляет — const FValueBundlePtr ReferenceValues = TypedSet->GetBindingData()->GetDefaultAttributeValues(TypedSet->GetNamedSet()->GetName());
1617   Записывает в Base значение ReferenceValues->GetBoundValueMaps().Find(Additive->GetMappingKey())
1620 Если (Output == nullptr)
1622   Объявляет — const FBoundValueMap::FConstructArgs Args(Additive->GetTypedSet(), Additive->GetValueType(), OutputAllocator);
1623   Записывает в Output значение MakeBoundValueMap<FQuaternionAnimationAttribute>(Args)
1626 Если (Base == nullptr)
1628   Вызывает UE_LOGF(LogAnimation, Warning, "FApplyAdditiveSpace_VectorAttribute::QuaternionBoundValueMap: Could not transform bound value map - no base provided and no reference found. Setting to identity instead.")
1629   Вызывает Output->FillWithIdentity(false)
1630   Завершает вызов без значения
1634 Вызывает check(Base->GetTypedSet() == Output->GetTypedSet())
1635 Вызывает check(Base->Num() == Output->Num())
1638 Вызывает check(Base->GetTypedSet() == Additive->GetTypedSet())
1639 Вызывает check(Base->Num() == Additive->Num())
1641 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* BaseQuaternions = CastChecked<FQuaternionAnimationAttribute>(Base);
1642 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* AdditiveQuaternions = CastChecked<FQuaternionAnimationAttribute>(Additive);
1643 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(Output);
1645 Объявляет — const FQuaternionAnimationAttribute* BaseQuaternionPtr = BaseQuaternions->GetData();
1646 Объявляет — const FQuaternionAnimationAttribute* AdditiveQuaternionPtr = AdditiveQuaternions->GetData();
1647 Объявляет — FQuaternionAnimationAttribute* OutputQuaternionPtr = OutputQuaternions->GetData();
1648 Объявляет — const FQuaternionAnimationAttribute* BaseQuaternionPtrEnd = BaseQuaternionPtr + BaseQuaternions->Num();
1650 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
1652   Вызывает check(Base->GetTypedSet() == PerValueWeights->GetTypedSet())
1653   Вызывает check(Base->Num() == PerValueWeights->Num())
1655   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
1657   Цикл с условием — while (BaseQuaternionPtr < BaseQuaternionPtrEnd)
1659     Объявляет — const FQuat WeightedRotation = FQuat::FastLerp(FQuat::Identity, AdditiveQuaternionPtr->Value, PerValueWeightsPtr->Value).GetNormalized();
1660     Записывает в OutputQuaternionPtr->Value значение BaseQuaternionPtr->Value + WeightedRotation
1662     Операция — BaseQuaternionPtr++
1663     Операция — AdditiveQuaternionPtr++
1664     Операция — PerValueWeightsPtr++
1665     Операция — OutputQuaternionPtr++
1668 Иначе
1670   Цикл с условием — while (BaseQuaternionPtr < BaseQuaternionPtrEnd)
1672     Объявляет — const FQuat WeightedRotation = FQuat::FastLerp(FQuat::Identity, AdditiveQuaternionPtr->Value, DefaultWeight).GetNormalized();
1673     Записывает в OutputQuaternionPtr->Value значение BaseQuaternionPtr->Value + WeightedRotation
1675     Операция — BaseQuaternionPtr++
1676     Операция — AdditiveQuaternionPtr++
1677     Операция — OutputQuaternionPtr++
```

<a id="sym-337161"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1682 · function

```
void UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Additive,float AdditiveWeight,FUnboundValueMap * & Output,FReallocFun OutputAllocator)
```

AST · строки 1682–1710

```
1684 Вызывает check(Output == nullptr)
1686 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* BaseQuaternions = Cast<FQuaternionAnimationAttribute>(Base);
1687 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* AdditiveQuaternions = CastChecked<FQuaternionAnimationAttribute>(Additive);
1689 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = MakeUnboundValueMap<FQuaternionAnimationAttribute>(OutputAllocator);
1691 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [AdditiveWeight, OutputQuaternions](FName Name, const FQuaternionAnimationAttribute* BaseValue, const FQuaternionAnimationAttribute* AdditiveValue) { // Missing values are set to identity const FQuat BaseQuaternion = BaseValue != nullptr ? BaseValue->Value : FQuat::Identity; const FQuat AdditiveQuaternion = AdditiveValue != nullptr ? AdditiveValue->Value : FQuat::Identity; const FQuat WeightedRotation = FQuat::FastLerp(FQuat::Identity, AdditiveQuaternion, AdditiveWeight).GetNormalized(); FQuaternionAnimationAttribute Output; Output.Value = BaseQuaternion + WeightedRotation; OutputQuaternions->Append(Name, Output); }, BaseQuaternions != nullptr ? BaseQuaternions->CreateConstIterator() : TUnboundValueMap<FQuaternionAnimationAttribute>::FConstIterator(), AdditiveQuaternions->CreateConstIterator())
1709 Записывает в Output значение OutputQuaternions
```

<a id="sym-337162"></a>

## UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap::__anonacb22d551402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/AdditiveSpace.cpp, строка 1694 · function

```
UE::UAF::Transformers::Private::FApplyAdditiveSpace_QuaternionAttribute::TransformUnboundValueMap::__anonacb22d551402(FName Name, const FQuaternionAnimationAttribute* BaseValue, const FQuaternionAnimationAttribute* AdditiveValue)
```

Лямбда AST · строки 1694–1705

```
1693 Захват лямбды — [AdditiveWeight, OutputQuaternions]
1696 Объявляет — const FQuat BaseQuaternion = BaseValue != nullptr ? BaseValue->Value : FQuat::Identity;
1697 Объявляет — const FQuat AdditiveQuaternion = AdditiveValue != nullptr ? AdditiveValue->Value : FQuat::Identity;
1699 Объявляет — const FQuat WeightedRotation = FQuat::FastLerp(FQuat::Identity, AdditiveQuaternion, AdditiveWeight).GetNormalized();
1701 Объявляет — FQuaternionAnimationAttribute Output;
1702 Записывает в Output.Value значение BaseQuaternion + WeightedRotation
1704 Вызывает OutputQuaternions->Append(Name, Output)
```

<a id="sym-337163"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 10 · function

```
void UE::UAF::Transformers::FBoneSpace::LocalToComponent(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 10–53

```
12 Вызывает checkf(InputValues.GetValueSpace().GetType() == EValueSpaceType::Local, TEXT("Input must be in local space"))
13 Вызывает checkf(!InputValues.GetValueSpace().IsAdditive(), TEXT("Input space cannot be additive"))
15 Если (&InputValues != &OutputValues)
18   Записывает в OutputValues значение InputValues
21 Вызывает OutputValues.SetValueSpace(FValueSpace(EValueSpaceType::Component))
24 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
25 Если (BoneTransforms == nullptr)
28   Завершает вызов без значения
31 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
32 Объявляет — const int32 NumBones = BoneTransforms->Num();
35 Цикл — for (FAttributeSetIndex BoneSetIndex(1); BoneSetIndex < NumBones; ++BoneSetIndex)
37   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
38   Если (ParentBoneSetIndex.IsValid())
40     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = (*BoneTransforms)[ParentBoneSetIndex];
41     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
43     Вызывает FTransform::Multiply(&BoneTransform.Value, &BoneTransform.Value, &ParentBoneTransform.Value)
45     Вызывает BoneTransform.Value.NormalizeRotation()
47   Иначе
50     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Local to Component space"))
```

<a id="sym-337164"></a>

## UE::UAF::Transformers::FBoneSpace::ComponentToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 55 · function

```
void UE::UAF::Transformers::FBoneSpace::ComponentToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 55–98

```
57 Вызывает checkf(InputValues.GetValueSpace().GetType() == EValueSpaceType::Component, TEXT("Input must be in component space"))
58 Вызывает checkf(!InputValues.GetValueSpace().IsAdditive(), TEXT("Input space cannot be additive"))
60 Если (&InputValues != &OutputValues)
63   Записывает в OutputValues значение InputValues
66 Вызывает OutputValues.SetValueSpace(FValueSpace(EValueSpaceType::Local))
69 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
70 Если (BoneTransforms == nullptr)
73   Завершает вызов без значения
76 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
77 Объявляет — const int32 NumBones = BoneTransforms->Num();
81 Цикл — for (FAttributeSetIndex BoneSetIndex(NumBones - 1); BoneSetIndex > 0; --BoneSetIndex)
83   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
84   Если (ParentBoneSetIndex.IsValid())
86     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = (*BoneTransforms)[ParentBoneSetIndex];
87     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
89     Вызывает BoneTransform.Value.SetToRelativeTransform(ParentBoneTransform.Value)
90     Вызывает BoneTransform.Value.NormalizeRotation()
92   Иначе
95     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Component to Local space"))
```

<a id="sym-337165"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToMeshRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 100 · function

```
void UE::UAF::Transformers::FBoneSpace::LocalToMeshRotation(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 100–147

```
102 Объявляет — const FValueSpace InputSpace = InputValues.GetValueSpace();
103 Вызывает checkf(InputSpace.GetType() == EValueSpaceType::Local || InputSpace.GetType() == EValueSpaceType::Mixed, TEXT("Input must be in local or mixed space"))
104 Вызывает checkf(!InputSpace.IsAdditive(), TEXT("Input space cannot be additive"))
106 Если (&InputValues != &OutputValues)
109   Записывает в OutputValues значение InputValues
112 Объявляет — EMixedSpaceFlags MixedSpaceFlags = InputSpace.GetMixedSpaceFlags();
113 Вызывает checkf(!(MixedSpaceFlags & EMixedSpaceFlags::MeshRotation), TEXT("Input is already in mesh rotation space"))
114 Вызывает checkf(!(MixedSpaceFlags & EMixedSpaceFlags::RootRotation), TEXT("Input is already in root rotation space"))
115 Вызывает EnumAddFlags(MixedSpaceFlags, EMixedSpaceFlags::MeshRotation)
116 Вызывает OutputValues.SetValueSpace(FValueSpace(MixedSpaceFlags))
119 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
120 Если (BoneTransforms == nullptr)
123   Завершает вызов без значения
126 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
127 Объявляет — const int32 NumBones = BoneTransforms->Num();
130 Цикл — for (FAttributeSetIndex BoneSetIndex(1); BoneSetIndex < NumBones; ++BoneSetIndex)
132   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
133   Если (ParentBoneSetIndex.IsValid())
135     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = (*BoneTransforms)[ParentBoneSetIndex];
136     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
138     Вызывает BoneTransform.Value.SetRotation(ParentBoneTransform.Value.GetRotation() * BoneTransform.Value.GetRotation())
139     Вызывает BoneTransform.Value.NormalizeRotation()
141   Иначе
144     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Local to Mesh Rotation space"))
```

<a id="sym-337166"></a>

## UE::UAF::Transformers::FBoneSpace::MeshRotationToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 149 · function

```
void UE::UAF::Transformers::FBoneSpace::MeshRotationToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 149–206

```
151 Объявляет — const FValueSpace InputSpace = InputValues.GetValueSpace();
152 Объявляет — EMixedSpaceFlags MixedSpaceFlags = InputSpace.GetMixedSpaceFlags();
153 Вызывает checkf(InputSpace.GetType() == EValueSpaceType::Mixed && !!(MixedSpaceFlags & EMixedSpaceFlags::MeshRotation), TEXT("Input must be in mesh rotation space"))
154 Вызывает checkf(!InputSpace.IsAdditive(), TEXT("Input space cannot be additive"))
156 Если (&InputValues != &OutputValues)
159   Записывает в OutputValues значение InputValues
162 Вызывает EnumRemoveFlags(MixedSpaceFlags, EMixedSpaceFlags::MeshRotation)
164 Объявляет — FValueSpace OutputSpace;
165 Если (MixedSpaceFlags == EMixedSpaceFlags::None)
168   Записывает в OutputSpace значение FValueSpace(EValueSpaceType::Local)
170 Иначе
172   Записывает в OutputSpace значение FValueSpace(MixedSpaceFlags)
174 Вызывает OutputValues.SetValueSpace(OutputSpace)
177 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
178 Если (BoneTransforms == nullptr)
181   Завершает вызов без значения
184 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
185 Объявляет — const int32 NumBones = BoneTransforms->Num();
189 Цикл — for (FAttributeSetIndex BoneSetIndex(NumBones - 1); BoneSetIndex > 0; --BoneSetIndex)
191   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
192   Если (ParentBoneSetIndex.IsValid())
194     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = (*BoneTransforms)[ParentBoneSetIndex];
195     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
197     Вызывает BoneTransform.Value.SetRotation(ParentBoneTransform.Value.GetRotation().Inverse() * BoneTransform.Value.GetRotation())
198     Вызывает BoneTransform.Value.NormalizeRotation()
200   Иначе
203     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Mesh Rotation to Local space"))
```

<a id="sym-337167"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToRootRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 208 · function

```
void UE::UAF::Transformers::FBoneSpace::LocalToRootRotation(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 208–257

```
210 Объявляет — const FValueSpace InputSpace = InputValues.GetValueSpace();
211 Вызывает checkf(InputSpace.GetType() == EValueSpaceType::Local || InputSpace.GetType() == EValueSpaceType::Mixed, TEXT("Input must be in local or mixed space"))
212 Вызывает checkf(!InputSpace.IsAdditive(), TEXT("Input space cannot be additive"))
214 Если (&InputValues != &OutputValues)
217   Записывает в OutputValues значение InputValues
220 Объявляет — EMixedSpaceFlags MixedSpaceFlags = InputSpace.GetMixedSpaceFlags();
221 Вызывает checkf(!(MixedSpaceFlags & EMixedSpaceFlags::MeshRotation), TEXT("Input is already in mesh rotation space"))
222 Вызывает checkf(!(MixedSpaceFlags & EMixedSpaceFlags::RootRotation), TEXT("Input is already in root rotation space"))
223 Вызывает EnumAddFlags(MixedSpaceFlags, EMixedSpaceFlags::RootRotation)
224 Вызывает OutputValues.SetValueSpace(FValueSpace(MixedSpaceFlags))
227 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
228 Если (BoneTransforms == nullptr)
231   Завершает вызов без значения
234 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
235 Объявляет — const int32 NumBones = BoneTransforms->Num();
237 Объявляет — const FBoneTransformAnimationAttribute Identity{ FTransform::Identity };
240 Цикл — for (FAttributeSetIndex BoneSetIndex(1); BoneSetIndex < NumBones; ++BoneSetIndex)
242   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
243   Если (ParentBoneSetIndex.IsValid())
245     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = ParentBoneSetIndex.IsRootBone() ? Identity : (*BoneTransforms)[ParentBoneSetIndex];
246     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
248     Вызывает BoneTransform.Value.SetRotation(ParentBoneTransform.Value.GetRotation() * BoneTransform.Value.GetRotation())
249     Вызывает BoneTransform.Value.NormalizeRotation()
251   Иначе
254     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Local to Root Rotation space"))
```

<a id="sym-337168"></a>

## UE::UAF::Transformers::FBoneSpace::RootRotationToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 259 · function

```
void UE::UAF::Transformers::FBoneSpace::RootRotationToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 259–318

```
261 Объявляет — const FValueSpace InputSpace = InputValues.GetValueSpace();
262 Объявляет — EMixedSpaceFlags MixedSpaceFlags = InputSpace.GetMixedSpaceFlags();
263 Вызывает checkf(InputSpace.GetType() == EValueSpaceType::Mixed && !!(MixedSpaceFlags & EMixedSpaceFlags::RootRotation), TEXT("Input must be in root rotation space"))
264 Вызывает checkf(!InputSpace.IsAdditive(), TEXT("Input space cannot be additive"))
266 Если (&InputValues != &OutputValues)
269   Записывает в OutputValues значение InputValues
272 Вызывает EnumRemoveFlags(MixedSpaceFlags, EMixedSpaceFlags::RootRotation)
274 Объявляет — FValueSpace OutputSpace;
275 Если (MixedSpaceFlags == EMixedSpaceFlags::None)
278   Записывает в OutputSpace значение FValueSpace(EValueSpaceType::Local)
280 Иначе
282   Записывает в OutputSpace значение FValueSpace(MixedSpaceFlags)
284 Вызывает OutputValues.SetValueSpace(OutputSpace)
287 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
288 Если (BoneTransforms == nullptr)
291   Завершает вызов без значения
294 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
295 Объявляет — const int32 NumBones = BoneTransforms->Num();
297 Объявляет — const FBoneTransformAnimationAttribute Identity{ FTransform::Identity };
301 Цикл — for (FAttributeSetIndex BoneSetIndex(NumBones - 1); BoneSetIndex > 0; --BoneSetIndex)
303   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
304   Если (ParentBoneSetIndex.IsValid())
306     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = ParentBoneSetIndex.IsRootBone() ? Identity : (*BoneTransforms)[ParentBoneSetIndex];
307     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
309     Вызывает BoneTransform.Value.SetRotation(ParentBoneTransform.Value.GetRotation().Inverse() * BoneTransform.Value.GetRotation())
310     Вызывает BoneTransform.Value.NormalizeRotation()
312   Иначе
315     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Root Rotation to Local space"))
```

<a id="sym-337169"></a>

## UE::UAF::Transformers::FBoneSpace::LocalToMeshScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 320 · function

```
void UE::UAF::Transformers::FBoneSpace::LocalToMeshScale(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 320–367

```
322 Объявляет — const FValueSpace InputSpace = InputValues.GetValueSpace();
323 Вызывает checkf(InputSpace.GetType() == EValueSpaceType::Local || InputSpace.GetType() == EValueSpaceType::Mixed, TEXT("Input must be in local or mixed space"))
324 Вызывает checkf(!InputSpace.IsAdditive(), TEXT("Input space cannot be additive"))
326 Если (&InputValues != &OutputValues)
329   Записывает в OutputValues значение InputValues
332 Объявляет — EMixedSpaceFlags MixedSpaceFlags = InputSpace.GetMixedSpaceFlags();
333 Вызывает checkf(!(MixedSpaceFlags & EMixedSpaceFlags::MeshScale), TEXT("Input is already in mesh scale space"))
334 Вызывает EnumAddFlags(MixedSpaceFlags, EMixedSpaceFlags::MeshScale)
335 Вызывает OutputValues.SetValueSpace(FValueSpace(MixedSpaceFlags))
338 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
339 Если (BoneTransforms == nullptr)
342   Завершает вызов без значения
345 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
346 Объявляет — const int32 NumBones = BoneTransforms->Num();
348 Объявляет — const FBoneTransformAnimationAttribute Identity{ FTransform::Identity };
351 Цикл — for (FAttributeSetIndex BoneSetIndex(1); BoneSetIndex < NumBones; ++BoneSetIndex)
353   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
354   Если (ParentBoneSetIndex.IsValid())
356     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = ParentBoneSetIndex.IsRootBone() ? Identity : (*BoneTransforms)[ParentBoneSetIndex];
357     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
359     Вызывает BoneTransform.Value.SetScale3D(ParentBoneTransform.Value.GetScale3D() * BoneTransform.Value.GetScale3D())
361   Иначе
364     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Local to Mesh Scale space"))
```

<a id="sym-337170"></a>

## UE::UAF::Transformers::FBoneSpace::MeshScaleToLocal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/BoneSpace.cpp, строка 369 · function

```
void UE::UAF::Transformers::FBoneSpace::MeshScaleToLocal(const FPoseValueBundle & InputValues,FPoseValueBundle & OutputValues)
```

AST · строки 369–428

```
371 Объявляет — const FValueSpace InputSpace = InputValues.GetValueSpace();
372 Объявляет — EMixedSpaceFlags MixedSpaceFlags = InputSpace.GetMixedSpaceFlags();
373 Вызывает checkf(InputSpace.GetType() == EValueSpaceType::Mixed && !!(MixedSpaceFlags & EMixedSpaceFlags::MeshScale), TEXT("Input must be in mesh scale space"))
374 Вызывает checkf(!InputSpace.IsAdditive(), TEXT("Input space cannot be additive"))
376 Если (&InputValues != &OutputValues)
379   Записывает в OutputValues значение InputValues
382 Вызывает EnumRemoveFlags(MixedSpaceFlags, EMixedSpaceFlags::MeshScale)
384 Объявляет — FValueSpace OutputSpace;
385 Если (MixedSpaceFlags == EMixedSpaceFlags::None)
388   Записывает в OutputSpace значение FValueSpace(EValueSpaceType::Local)
390 Иначе
392   Записывает в OutputSpace значение FValueSpace(MixedSpaceFlags)
394 Вызывает OutputValues.SetValueSpace(OutputSpace)
397 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutputValues.FindBoneTransforms();
398 Если (BoneTransforms == nullptr)
401   Завершает вызов без значения
404 Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneTransforms->GetTypedSet();
405 Объявляет — const int32 NumBones = BoneTransforms->Num();
407 Объявляет — const FBoneTransformAnimationAttribute Identity{ FTransform::Identity };
411 Цикл — for (FAttributeSetIndex BoneSetIndex(NumBones - 1); BoneSetIndex > 0; --BoneSetIndex)
413   Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
414   Если (ParentBoneSetIndex.IsValid())
416     Объявляет — const FBoneTransformAnimationAttribute& ParentBoneTransform = ParentBoneSetIndex.IsRootBone() ? Identity : (*BoneTransforms)[ParentBoneSetIndex];
417     Объявляет — FBoneTransformAnimationAttribute& BoneTransform = (*BoneTransforms)[BoneSetIndex];
419     Объявляет — const FVector ParentScaleInv = FTransform::GetSafeScaleReciprocal(ParentBoneTransform.Value.GetScale3D(), UE_SMALL_NUMBER);
420     Вызывает BoneTransform.Value.SetScale3D(ParentScaleInv * BoneTransform.Value.GetScale3D())
422   Иначе
425     Вызывает checkf(false, TEXT("Bones must have their parent within the same set to convert from Local to Mesh Scale space"))
```

<a id="sym-337171"></a>

## UE::UAF::Transformers::FInterpolate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 11 · function

```
void UE::UAF::Transformers::FInterpolate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,float WeightB,FValueBundle & Output)
```

AST · строки 11–39

```
19 Вызывает checkf(InputA.GetNamedSet() == InputB.GetNamedSet(), TEXT("Both input collections must use the same named set"))
20 Вызывает checkf(InputA.GetValueSpace() == InputB.GetValueSpace(), TEXT("Both input collections must have matching value spaces: [%s] != [%s]"), *InputA.GetValueSpace().ToString(), *InputB.GetValueSpace().ToString())
22 Объявляет — const bool bIsOutputA = &InputA == &Output;
23 Если (bIsOutputA && !FAnimWeight::IsRelevant(WeightB))
26   Завершает вызов без значения
29 Объявляет — const bool bIsOutputB = &InputB == &Output;
30 Если (bIsOutputB && FAnimWeight::IsFullWeight(WeightB))
33   Завершает вызов без значения
37 Объявляет — FValueBundleHeap EmptyCollection(InputA.GetNamedSet());
38 Вызывает FInterpolate::Apply(TransformerMap, InputA, InputB, EmptyCollection, WeightB, Output)
```

<a id="sym-337172"></a>

## UE::UAF::Transformers::FInterpolate::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 41 · function

```
void UE::UAF::Transformers::FInterpolate::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & InputA,const FValueBundle & InputB,const FValueBundle & PerValueWeightsB,float DefaultWeightB,FValueBundle & Output)
```

AST · строки 41–424

```
50 Вызывает checkf(InputA.GetNamedSet() == InputB.GetNamedSet(), TEXT("Both input collections must use the same named set"))
51 Вызывает checkf(InputA.GetNamedSet() == PerValueWeightsB.GetNamedSet(), TEXT("Input and per-value weight collections must use the same named set"))
52 Вызывает checkf(InputA.GetValueSpace() == InputB.GetValueSpace(), TEXT("Both input collections must have matching value spaces: [%s] != [%s]"), *InputA.GetValueSpace().ToString(), *InputB.GetValueSpace().ToString())
54 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
55 Если (TransformerList == nullptr)
58   Завершает вызов без значения
61 Объявляет — UScriptStruct* FloatValueType = FFloatAnimationAttribute::StaticStruct();
63 Объявляет — const bool bIsOutputA = &InputA == &Output;
64 Объявляет — const bool bIsOutputB = &InputB == &Output;
65 Если (bIsOutputA || bIsOutputB)
68   Объявляет — FReallocFun OutputAllocator = Output.GetAllocator();
72   Объявляет — const FBoundMapCollection& PerValueWeightBMaps = PerValueWeightsB.GetBoundValueMaps();
75   Объявляет — TArray<FBoundValueMap*, TInlineAllocator<8>> PendingMaps;
77   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightBMaps, DefaultWeightB, bIsOutputA, FloatValueType, OutputAllocator, &PendingMaps](FRawTransformerFunc Transformer, FBoundValueMap* MapA, FBoundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // A doesn't have a matching pair
								if (bIsOutputA)
								{
									// A is our output, duplicate it
									PendingMaps.Add(MapB->Duplicate(OutputAllocator));
								}
								else
								{
									// B is our output, nothing to do
								}
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// B doesn't have a matching pair if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, duplicate it PendingMaps.Add(MapA->Duplicate(OutputAllocator)); } } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight if (DefaultWeightB >= 0.5f) { // B has more weight if (bIsOutputA) { // A is our output, copy it over MapB->CopyTo(*MapA); } else { // B is our output, nothing to do } } else { // A has more weight if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, copy it over MapA->CopyTo(*MapB); } } } else { // Transform our matching pair in place FBoundValueMap* OutputMap = bIsOutputA ? MapA : MapB; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, nullptr); } } } }, TransformerList->CreateBoundValueMapTransformerIterator(), // Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(InputA).GetBoundValueMaps().CreateIterator(), const_cast<FValueBundle&>(InputB).GetBoundValueMaps().CreateIterator())
169   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
170   Перебор — for (FBoundValueMap* Map : PendingMaps)
172     Вызывает OutputMaps.Add(Map)
179   Объявляет — TArray<FUnboundValueMap*, TInlineAllocator<8>> PendingMaps;
181   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeightB, bIsOutputA, OutputAllocator, &PendingMaps](FRawTransformerFunc Transformer, FUnboundValueMap* MapA, FUnboundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // A doesn't have a matching pair
								if (bIsOutputA)
								{
									// A is our output, duplicate it
									PendingMaps.Add(MapB->Duplicate(OutputAllocator));
								}
								else
								{
									// B is our output, nothing to do
								}
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// B doesn't have a matching pair if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, duplicate it PendingMaps.Add(MapA->Duplicate(OutputAllocator)); } } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight if (DefaultWeightB >= 0.5f) { // B has more weight if (bIsOutputA) { // A is our output, copy it over MapB->CopyTo(*MapA); } else { // B is our output, nothing to do } } else { // A has more weight if (bIsOutputA) { // A is our output, nothing to do } else { // B is our output, copy it over MapA->CopyTo(*MapB); } } } else { // Transform our matching pair in a new map FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputAllocator); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator")); // Overwrite our old output OutputMap->MoveTo(bIsOutputA ? *MapA : *MapB); // Destroy our temporary output map ReleaseUnboundValueMap(OutputMap); } } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), // Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(InputA).GetUnboundValueMaps().CreateIterator(), const_cast<FValueBundle&>(InputB).GetUnboundValueMaps().CreateIterator())
278   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
279   Перебор — for (FUnboundValueMap* Map : PendingMaps)
281     Вызывает OutputMaps.Add(Map)
285 Иначе
288   Вызывает Output.Reset(InputA.GetNamedSet())
289   Вызывает Output.SetValueSpace(InputA.GetValueSpace())
293   Объявляет — const FBoundMapCollection& PerValueWeightBMaps = PerValueWeightsB.GetBoundValueMaps();
294   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
296   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightBMaps, DefaultWeightB, FloatValueType, &OutputMaps](FRawTransformerFunc Transformer, const FBoundValueMap* MapA, const FBoundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // This set map doesn't have a matching pair, duplicate it
								OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()));
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// This set map doesn't have a matching pair, duplicate it OutputMaps.Append(MapA->Duplicate(OutputMaps.GetAllocator())); } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FBoundValueMap* MapCopy; if (DefaultWeightB >= 0.5f) { MapCopy = MapB->Duplicate(OutputMaps.GetAllocator()); } else { MapCopy = MapA->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); } else { // Transform our matching pair FBoundValueMap* OutputMap = nullptr; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } } }, TransformerList->CreateBoundValueMapTransformerIterator(), InputA.GetBoundValueMaps().CreateConstIterator(), InputB.GetBoundValueMaps().CreateConstIterator())
362   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
364   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeightB, &OutputMaps](FRawTransformerFunc Transformer, const FUnboundValueMap* MapA, const FUnboundValueMap* MapB) { if (MapA == nullptr) { if (MapB == nullptr) { // No maps found for the transformer type } else { // This map doesn't have a matching pair, duplicate it
								OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()));
							}
						}
						else
						{
							if (MapB == nullptr)
							{
								// This map doesn't have a matching pair // Our output is A and thus already contains this } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FUnboundValueMap* MapCopy; if (DefaultWeightB >= 0.5f) { MapCopy = MapB->Duplicate(OutputMaps.GetAllocator()); } else { MapCopy = MapA->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); } else { // Transform our matching pair in place FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), InputA.GetUnboundValueMaps().CreateConstIterator(), InputB.GetUnboundValueMaps().CreateConstIterator())
```

<a id="sym-337173"></a>

## UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 80 · function

```
UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60102(FRawTransformerFunc Transformer, FBoundValueMap* MapA, FBoundValueMap* MapB)
```

Лямбда AST · строки 80–162

```
79 Захват лямбды — [&PerValueWeightBMaps, DefaultWeightB, bIsOutputA, FloatValueType, OutputAllocator, &PendingMaps]
81 Если (MapA == nullptr)
83   Если (MapB == nullptr)
87   Иначе
90     Если (bIsOutputA)
93       Вызывает PendingMaps.Add(MapB->Duplicate(OutputAllocator))
95     Иначе
101 Иначе
103   Если (MapB == nullptr)
106     Если (bIsOutputA)
110     Иначе
113       Вызывает PendingMaps.Add(MapA->Duplicate(OutputAllocator))
116   Иначе
118     Если (Transformer == nullptr)
121       Если (DefaultWeightB >= 0.5f)
124         Если (bIsOutputA)
127           Вызывает MapB->CopyTo(*MapA)
129         Иначе
134       Иначе
137         Если (bIsOutputA)
141         Иначе
144           Вызывает MapA->CopyTo(*MapB)
148     Иначе
151       Объявляет — FBoundValueMap* OutputMap = bIsOutputA ? MapA : MapB;
154       Объявляет — const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType);
155       Объявляет — const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey);
157       Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
158       Вызывает (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, nullptr)
```

<a id="sym-337174"></a>

## UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 184 · function

```
UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60202(FRawTransformerFunc Transformer, FUnboundValueMap* MapA, FUnboundValueMap* MapB)
```

Лямбда AST · строки 184–271

```
183 Захват лямбды — [DefaultWeightB, bIsOutputA, OutputAllocator, &PendingMaps]
185 Если (MapA == nullptr)
187   Если (MapB == nullptr)
191   Иначе
194     Если (bIsOutputA)
197       Вызывает PendingMaps.Add(MapB->Duplicate(OutputAllocator))
199     Иначе
205 Иначе
207   Если (MapB == nullptr)
210     Если (bIsOutputA)
214     Иначе
217       Вызывает PendingMaps.Add(MapA->Duplicate(OutputAllocator))
220   Иначе
222     Если (Transformer == nullptr)
225       Если (DefaultWeightB >= 0.5f)
228         Если (bIsOutputA)
231           Вызывает MapB->CopyTo(*MapA)
233         Иначе
238       Иначе
241         Если (bIsOutputA)
245         Иначе
248           Вызывает MapA->CopyTo(*MapB)
252     Иначе
255       Объявляет — FUnboundValueMap* OutputMap = nullptr;
257       Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
258       Вызывает (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputAllocator)
260       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
261       Вызывает checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"))
264       Вызывает OutputMap->MoveTo(bIsOutputA ? *MapA : *MapB)
267       Вызывает ReleaseUnboundValueMap(OutputMap)
```

<a id="sym-337175"></a>

## UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 299 · function

```
UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60302(FRawTransformerFunc Transformer, const FBoundValueMap* MapA, const FBoundValueMap* MapB)
```

Лямбда AST · строки 299–354

```
298 Захват лямбды — [&PerValueWeightBMaps, DefaultWeightB, FloatValueType, &OutputMaps]
300 Если (MapA == nullptr)
302   Если (MapB == nullptr)
306   Иначе
309     Вызывает OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()))
312 Иначе
314   Если (MapB == nullptr)
317     Вызывает OutputMaps.Append(MapA->Duplicate(OutputMaps.GetAllocator()))
319   Иначе
321     Если (Transformer == nullptr)
324       Объявляет — FBoundValueMap* MapCopy;
325       Если (DefaultWeightB >= 0.5f)
327         Записывает в MapCopy значение MapB->Duplicate(OutputMaps.GetAllocator())
329       Иначе
331         Записывает в MapCopy значение MapA->Duplicate(OutputMaps.GetAllocator())
334       Вызывает OutputMaps.Append(MapCopy)
336     Иначе
339       Объявляет — FBoundValueMap* OutputMap = nullptr;
342       Объявляет — const FAttributeMappingKey MappingKey = MapA->GetMappingKey().To(FloatValueType);
343       Объявляет — const FBoundValueMap* PerValueWeightMapB = PerValueWeightBMaps.Find(MappingKey);
345       Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
346       Вызывает (*TypedTransformer)(MapA, MapB, PerValueWeightMapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator())
348       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
349       Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
350       Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337176"></a>

## UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 367 · function

```
UE::UAF::Transformers::FInterpolate::Apply::__anon99445da60402(FRawTransformerFunc Transformer, const FUnboundValueMap* MapA, const FUnboundValueMap* MapB)
```

Лямбда AST · строки 367–418

```
366 Захват лямбды — [DefaultWeightB, &OutputMaps]
368 Если (MapA == nullptr)
370   Если (MapB == nullptr)
374   Иначе
377     Вызывает OutputMaps.Append(MapB->Duplicate(OutputMaps.GetAllocator()))
380 Иначе
382   Если (MapB == nullptr)
387   Иначе
389     Если (Transformer == nullptr)
392       Объявляет — FUnboundValueMap* MapCopy;
393       Если (DefaultWeightB >= 0.5f)
395         Записывает в MapCopy значение MapB->Duplicate(OutputMaps.GetAllocator())
397       Иначе
399         Записывает в MapCopy значение MapA->Duplicate(OutputMaps.GetAllocator())
402       Вызывает OutputMaps.Append(MapCopy)
404     Иначе
407       Объявляет — FUnboundValueMap* OutputMap = nullptr;
409       Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
410       Вызывает (*TypedTransformer)(MapA, MapB, DefaultWeightB, OutputMap, OutputMaps.GetAllocator())
412       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
413       Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
414       Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337177"></a>

## UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 428 · function

```
void UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 428–479

```
430 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
431 Вызывает check(MapA->Num() == MapB->Num())
433 Если (OutputMap == nullptr)
435   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
436   Записывает в OutputMap значение MakeBoundValueMap<FBoneTransformAnimationAttribute>(Args)
439 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
440 Вызывает check(MapA->Num() == OutputMap->Num())
442 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsA = CastChecked<FBoneTransformAnimationAttribute>(MapA);
443 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsB = CastChecked<FBoneTransformAnimationAttribute>(MapB);
444 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(OutputMap);
446 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrA = BoneTransformsA->GetData();
447 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrB = BoneTransformsB->GetData();
448 Объявляет — FBoneTransformAnimationAttribute* OutputTransformPtr = OutputBoneTransforms->GetData();
449 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrAEnd = TransformPtrA + BoneTransformsA->Num();
451 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
453   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
454   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
456   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
458   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
460     Вызывает OutputTransformPtr->Value.Blend(TransformPtrA->Value, TransformPtrB->Value, PerValueWeightsBPtr->Value)
462     Операция — TransformPtrA++
463     Операция — TransformPtrB++
464     Операция — PerValueWeightsBPtr++
465     Операция — OutputTransformPtr++
468 Иначе
470   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
472     Вызывает OutputTransformPtr->Value.Blend(TransformPtrA->Value, TransformPtrB->Value, DefaultWeightB)
474     Операция — TransformPtrA++
475     Операция — TransformPtrB++
476     Операция — OutputTransformPtr++
```

<a id="sym-337178"></a>

## UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 481 · function

```
void UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 481–506

```
483 Вызывает check(OutputMap == nullptr)
485 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsA = CastChecked<FBoneTransformAnimationAttribute>(MapA);
486 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BoneTransformsB = CastChecked<FBoneTransformAnimationAttribute>(MapB);
487 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = MakeUnboundValueMap<FBoneTransformAnimationAttribute>(OutputAllocator);
489 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputBoneTransforms](FName Name, const FBoneTransformAnimationAttribute* A, const FBoneTransformAnimationAttribute* B) { // Missing values are set to the identity const FTransform& ValueA = A != nullptr ? A->Value : FTransform::Identity; const FTransform& ValueB = B != nullptr ? B->Value : FTransform::Identity; FBoneTransformAnimationAttribute Output; Output.Value.Blend(ValueA, ValueB, WeightB); OutputBoneTransforms->Append(Name, Output); }, BoneTransformsA->CreateConstIterator(), BoneTransformsB->CreateConstIterator())
505 Записывает в OutputMap значение OutputBoneTransforms
```

<a id="sym-337179"></a>

## UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformUnboundValueMap::__anon99445da60502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 492 · function

```
UE::UAF::Transformers::Private::FInterpolate_BoneTransformAttribute::TransformUnboundValueMap::__anon99445da60502(FName Name, const FBoneTransformAnimationAttribute* A, const FBoneTransformAnimationAttribute* B)
```

Лямбда AST · строки 492–501

```
491 Захват лямбды — [WeightB, OutputBoneTransforms]
494 Объявляет — const FTransform& ValueA = A != nullptr ? A->Value : FTransform::Identity;
495 Объявляет — const FTransform& ValueB = B != nullptr ? B->Value : FTransform::Identity;
497 Объявляет — FBoneTransformAnimationAttribute Output;
498 Вызывает Output.Value.Blend(ValueA, ValueB, WeightB)
500 Вызывает OutputBoneTransforms->Append(Name, Output)
```

<a id="sym-337180"></a>

## UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 508 · function

```
void UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 508–559

```
510 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
511 Вызывает check(MapA->Num() == MapB->Num())
513 Если (OutputMap == nullptr)
515   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
516   Записывает в OutputMap значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
519 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
520 Вызывает check(MapA->Num() == OutputMap->Num())
522 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* FloatsA = CastChecked<FFloatAnimationAttribute>(MapA);
523 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* FloatsB = CastChecked<FFloatAnimationAttribute>(MapB);
524 Объявляет — TBoundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(OutputMap);
526 Объявляет — const FFloatAnimationAttribute* FloatsPtrA = FloatsA->GetData();
527 Объявляет — const FFloatAnimationAttribute* FloatsPtrB = FloatsB->GetData();
528 Объявляет — FFloatAnimationAttribute* OutputFloatsPtr = OutputFloats->GetData();
529 Объявляет — const FFloatAnimationAttribute* FloatsPtrAEnd = FloatsPtrA + FloatsA->Num();
531 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
533   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
534   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
536   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
538   Цикл с условием — while (FloatsPtrA < FloatsPtrAEnd)
540     Записывает в OutputFloatsPtr->Value значение FMath::Lerp(FloatsPtrA->Value, FloatsPtrB->Value, PerValueWeightsBPtr->Value)
542     Операция — FloatsPtrA++
543     Операция — FloatsPtrB++
544     Операция — PerValueWeightsBPtr++
545     Операция — OutputFloatsPtr++
548 Иначе
550   Цикл с условием — while (FloatsPtrA < FloatsPtrAEnd)
552     Записывает в OutputFloatsPtr->Value значение FMath::Lerp(FloatsPtrA->Value, FloatsPtrB->Value, DefaultWeightB)
554     Операция — FloatsPtrA++
555     Операция — FloatsPtrB++
556     Операция — OutputFloatsPtr++
```

<a id="sym-337181"></a>

## UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 561 · function

```
void UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 561–586

```
563 Вызывает check(OutputMap == nullptr)
565 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* FloatsA = CastChecked<FFloatAnimationAttribute>(MapA);
566 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* FloatsB = CastChecked<FFloatAnimationAttribute>(MapB);
567 Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* OutputFloats = MakeUnboundValueMap<FFloatAnimationAttribute>(OutputAllocator);
569 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputFloats](FName Name, const FFloatAnimationAttribute* A, const FFloatAnimationAttribute* B) { // Missing values are set to 0.0 const float ValueA = A != nullptr ? A->Value : 0.0f; const float ValueB = B != nullptr ? B->Value : 0.0f; FFloatAnimationAttribute Output; Output.Value = FMath::Lerp(ValueA, ValueB, WeightB); OutputFloats->Append(Name, Output); }, FloatsA->CreateConstIterator(), FloatsB->CreateConstIterator())
585 Записывает в OutputMap значение OutputFloats
```

<a id="sym-337182"></a>

## UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformUnboundValueMap::__anon99445da60602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 572 · function

```
UE::UAF::Transformers::Private::FInterpolate_FloatAttribute::TransformUnboundValueMap::__anon99445da60602(FName Name, const FFloatAnimationAttribute* A, const FFloatAnimationAttribute* B)
```

Лямбда AST · строки 572–581

```
571 Захват лямбды — [WeightB, OutputFloats]
574 Объявляет — const float ValueA = A != nullptr ? A->Value : 0.0f;
575 Объявляет — const float ValueB = B != nullptr ? B->Value : 0.0f;
577 Объявляет — FFloatAnimationAttribute Output;
578 Записывает в Output.Value значение FMath::Lerp(ValueA, ValueB, WeightB)
580 Вызывает OutputFloats->Append(Name, Output)
```

<a id="sym-337183"></a>

## UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 588 · function

```
void UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 588–643

```
590 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
591 Вызывает check(MapA->Num() == MapB->Num())
593 Если (OutputMap == nullptr)
595   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
596   Записывает в OutputMap значение MakeBoundValueMap<FIntegerAnimationAttribute>(Args)
599 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
600 Вызывает check(MapA->Num() == OutputMap->Num())
602 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* IntegersA = CastChecked<FIntegerAnimationAttribute>(MapA);
603 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* IntegersB = CastChecked<FIntegerAnimationAttribute>(MapB);
604 Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(OutputMap);
606 Объявляет — const FIntegerAnimationAttribute* IntegersPtrA = IntegersA->GetData();
607 Объявляет — const FIntegerAnimationAttribute* IntegersPtrB = IntegersB->GetData();
608 Объявляет — FIntegerAnimationAttribute* OutputIntegersPtr = OutputIntegers->GetData();
609 Объявляет — const FIntegerAnimationAttribute* IntegersPtrAEnd = IntegersPtrA + IntegersA->Num();
611 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
613   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
614   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
616   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
618   Цикл с условием — while (IntegersPtrA < IntegersPtrAEnd)
620     Записывает в OutputIntegersPtr->Value значение FMath::TruncToInt32(IntegersPtrA->Value * (1.0 - PerValueWeightsBPtr->Value) + (IntegersPtrB->Value * PerValueWeightsBPtr->Value))
622     Операция — IntegersPtrA++
623     Операция — IntegersPtrB++
624     Операция — PerValueWeightsBPtr++
625     Операция — OutputIntegersPtr++
628 Иначе
631   Объявляет — const double WeightBDouble = DefaultWeightB;
632   Объявляет — const double WeightADouble = 1.0 - DefaultWeightB;
634   Цикл с условием — while (IntegersPtrA < IntegersPtrAEnd)
636     Записывает в OutputIntegersPtr->Value значение FMath::TruncToInt32(IntegersPtrA->Value * WeightADouble + IntegersPtrB->Value * WeightBDouble)
638     Операция — IntegersPtrA++
639     Операция — IntegersPtrB++
640     Операция — OutputIntegersPtr++
```

<a id="sym-337184"></a>

## UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 645 · function

```
void UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 645–673

```
647 Вызывает check(OutputMap == nullptr)
649 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* IntegersA = CastChecked<FIntegerAnimationAttribute>(MapA);
650 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* IntegersB = CastChecked<FIntegerAnimationAttribute>(MapB);
651 Объявляет — TUnboundValueMap<FIntegerAnimationAttribute>* OutputIntegers = MakeUnboundValueMap<FIntegerAnimationAttribute>(OutputAllocator);
653 Объявляет — const double WeightBDouble = WeightB;
654 Объявляет — const double WeightADouble = 1.0 - WeightB;
656 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightADouble, WeightBDouble, OutputIntegers](FName Name, const FIntegerAnimationAttribute* A, const FIntegerAnimationAttribute* B) { // Missing values are set to 0 const int32 ValueA = A != nullptr ? A->Value : 0; const int32 ValueB = B != nullptr ? B->Value : 0; FIntegerAnimationAttribute Output; Output.Value = FMath::TruncToInt32(ValueA * WeightADouble + ValueB * WeightBDouble); OutputIntegers->Append(Name, Output); }, IntegersA->CreateConstIterator(), IntegersB->CreateConstIterator())
672 Записывает в OutputMap значение OutputIntegers
```

<a id="sym-337185"></a>

## UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformUnboundValueMap::__anon99445da60702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 659 · function

```
UE::UAF::Transformers::Private::FInterpolate_IntegerAttribute::TransformUnboundValueMap::__anon99445da60702(FName Name, const FIntegerAnimationAttribute* A, const FIntegerAnimationAttribute* B)
```

Лямбда AST · строки 659–668

```
658 Захват лямбды — [WeightADouble, WeightBDouble, OutputIntegers]
661 Объявляет — const int32 ValueA = A != nullptr ? A->Value : 0;
662 Объявляет — const int32 ValueB = B != nullptr ? B->Value : 0;
664 Объявляет — FIntegerAnimationAttribute Output;
665 Записывает в Output.Value значение FMath::TruncToInt32(ValueA * WeightADouble + ValueB * WeightBDouble)
667 Вызывает OutputIntegers->Append(Name, Output)
```

<a id="sym-337186"></a>

## UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 675 · function

```
void UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 675–726

```
677 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
678 Вызывает check(MapA->Num() == MapB->Num())
680 Если (OutputMap == nullptr)
682   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
683   Записывает в OutputMap значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
686 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
687 Вызывает check(MapA->Num() == OutputMap->Num())
689 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* TransformsA = CastChecked<FTransformAnimationAttribute>(MapA);
690 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* TransformsB = CastChecked<FTransformAnimationAttribute>(MapB);
691 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(OutputMap);
693 Объявляет — const FTransformAnimationAttribute* TransformPtrA = TransformsA->GetData();
694 Объявляет — const FTransformAnimationAttribute* TransformPtrB = TransformsB->GetData();
695 Объявляет — FTransformAnimationAttribute* OutputTransformPtr = OutputTransforms->GetData();
696 Объявляет — const FTransformAnimationAttribute* TransformPtrAEnd = TransformPtrA + TransformsA->Num();
698 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
700   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
701   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
703   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
705   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
707     Вызывает OutputTransformPtr->Value.Blend(TransformPtrA->Value, TransformPtrB->Value, PerValueWeightsBPtr->Value)
709     Операция — TransformPtrA++
710     Операция — TransformPtrB++
711     Операция — PerValueWeightsBPtr++
712     Операция — OutputTransformPtr++
715 Иначе
717   Цикл с условием — while (TransformPtrA < TransformPtrAEnd)
719     Вызывает OutputTransformPtr->Value.Blend(TransformPtrA->Value, TransformPtrB->Value, DefaultWeightB)
721     Операция — TransformPtrA++
722     Операция — TransformPtrB++
723     Операция — OutputTransformPtr++
```

<a id="sym-337187"></a>

## UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 728 · function

```
void UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 728–753

```
730 Вызывает check(OutputMap == nullptr)
732 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* TransformsA = CastChecked<FTransformAnimationAttribute>(MapA);
733 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* TransformsB = CastChecked<FTransformAnimationAttribute>(MapB);
734 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* OutputTransforms = MakeUnboundValueMap<FTransformAnimationAttribute>(OutputAllocator);
736 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputTransforms](FName Name, const FTransformAnimationAttribute* A, const FTransformAnimationAttribute* B) { // Missing values are set to the identity const FTransform& ValueA = A != nullptr ? A->Value : FTransform::Identity; const FTransform& ValueB = B != nullptr ? B->Value : FTransform::Identity; FTransformAnimationAttribute Output; Output.Value.Blend(ValueA, ValueB, WeightB); OutputTransforms->Append(Name, Output); }, TransformsA->CreateConstIterator(), TransformsB->CreateConstIterator())
752 Записывает в OutputMap значение OutputTransforms
```

<a id="sym-337188"></a>

## UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformUnboundValueMap::__anon99445da60802

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 739 · function

```
UE::UAF::Transformers::Private::FInterpolate_TransformAttribute::TransformUnboundValueMap::__anon99445da60802(FName Name, const FTransformAnimationAttribute* A, const FTransformAnimationAttribute* B)
```

Лямбда AST · строки 739–748

```
738 Захват лямбды — [WeightB, OutputTransforms]
741 Объявляет — const FTransform& ValueA = A != nullptr ? A->Value : FTransform::Identity;
742 Объявляет — const FTransform& ValueB = B != nullptr ? B->Value : FTransform::Identity;
744 Объявляет — FTransformAnimationAttribute Output;
745 Вызывает Output.Value.Blend(ValueA, ValueB, WeightB)
747 Вызывает OutputTransforms->Append(Name, Output)
```

<a id="sym-337189"></a>

## UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 755 · function

```
void UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 755–806

```
757 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
758 Вызывает check(MapA->Num() == MapB->Num())
760 Если (OutputMap == nullptr)
762   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
763   Записывает в OutputMap значение MakeBoundValueMap<FVectorAnimationAttribute>(Args)
766 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
767 Вызывает check(MapA->Num() == OutputMap->Num())
769 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* VectorsA = CastChecked<FVectorAnimationAttribute>(MapA);
770 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* VectorsB = CastChecked<FVectorAnimationAttribute>(MapB);
771 Объявляет — TBoundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(OutputMap);
773 Объявляет — const FVectorAnimationAttribute* VectorPtrA = VectorsA->GetData();
774 Объявляет — const FVectorAnimationAttribute* VectorPtrB = VectorsB->GetData();
775 Объявляет — FVectorAnimationAttribute* OutputVectorPtr = OutputVectors->GetData();
776 Объявляет — const FVectorAnimationAttribute* VectorPtrAEnd = VectorPtrA + VectorsA->Num();
778 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
780   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
781   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
783   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
785   Цикл с условием — while (VectorPtrA < VectorPtrAEnd)
787     Записывает в OutputVectorPtr->Value значение VectorPtrA->Value * (1.0f - PerValueWeightsBPtr->Value) + VectorPtrB->Value * PerValueWeightsBPtr->Value
789     Операция — VectorPtrA++
790     Операция — VectorPtrB++
791     Операция — PerValueWeightsBPtr++
792     Операция — OutputVectorPtr++
795 Иначе
797   Цикл с условием — while (VectorPtrA < VectorPtrAEnd)
799     Записывает в OutputVectorPtr->Value значение VectorPtrA->Value * (1.0f - DefaultWeightB) + VectorPtrB->Value * DefaultWeightB
801     Операция — VectorPtrA++
802     Операция — VectorPtrB++
803     Операция — OutputVectorPtr++
```

<a id="sym-337190"></a>

## UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 808 · function

```
void UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 808–833

```
810 Вызывает check(OutputMap == nullptr)
812 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* VectorsA = CastChecked<FVectorAnimationAttribute>(MapA);
813 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* VectorsB = CastChecked<FVectorAnimationAttribute>(MapB);
814 Объявляет — TUnboundValueMap<FVectorAnimationAttribute>* OutputVectors = MakeUnboundValueMap<FVectorAnimationAttribute>(OutputAllocator);
816 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputVectors](FName Name, const FVectorAnimationAttribute* A, const FVectorAnimationAttribute* B) { // Missing values are set to the identity const FVector& ValueA = A != nullptr ? A->Value : FVector::ZeroVector; const FVector& ValueB = B != nullptr ? B->Value : FVector::ZeroVector; FVectorAnimationAttribute Output; Output.Value = ValueA * (1.0f - WeightB) + ValueB * WeightB; OutputVectors->Append(Name, Output); }, VectorsA->CreateConstIterator(), VectorsB->CreateConstIterator())
832 Записывает в OutputMap значение OutputVectors
```

<a id="sym-337191"></a>

## UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformUnboundValueMap::__anon99445da60902

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 819 · function

```
UE::UAF::Transformers::Private::FInterpolate_VectorAttribute::TransformUnboundValueMap::__anon99445da60902(FName Name, const FVectorAnimationAttribute* A, const FVectorAnimationAttribute* B)
```

Лямбда AST · строки 819–828

```
818 Захват лямбды — [WeightB, OutputVectors]
821 Объявляет — const FVector& ValueA = A != nullptr ? A->Value : FVector::ZeroVector;
822 Объявляет — const FVector& ValueB = B != nullptr ? B->Value : FVector::ZeroVector;
824 Объявляет — FVectorAnimationAttribute Output;
825 Записывает в Output.Value значение ValueA * (1.0f - WeightB) + ValueB * WeightB
827 Вызывает OutputVectors->Append(Name, Output)
```

<a id="sym-337192"></a>

## UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 835 · function

```
void UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * MapA,const FBoundValueMap * MapB,const FBoundValueMap * PerValueWeightMapB,float DefaultWeightB,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 835–886

```
837 Вызывает check(MapA->GetTypedSet() == MapB->GetTypedSet())
838 Вызывает check(MapA->Num() == MapB->Num())
840 Если (OutputMap == nullptr)
842   Объявляет — const FBoundValueMap::FConstructArgs Args(MapA->GetTypedSet(), MapA->GetValueType(), OutputAllocator);
843   Записывает в OutputMap значение MakeBoundValueMap<FQuaternionAnimationAttribute>(Args)
846 Вызывает check(MapA->GetTypedSet() == OutputMap->GetTypedSet())
847 Вызывает check(MapA->Num() == OutputMap->Num())
849 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* QuaternionsA = CastChecked<FQuaternionAnimationAttribute>(MapA);
850 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* QuaternionsB = CastChecked<FQuaternionAnimationAttribute>(MapB);
851 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(OutputMap);
853 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrA = QuaternionsA->GetData();
854 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrB = QuaternionsB->GetData();
855 Объявляет — FQuaternionAnimationAttribute* OutputQuaternionPtr = OutputQuaternions->GetData();
856 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrAEnd = QuaternionPtrA + QuaternionsA->Num();
858 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightsB = Cast<FFloatAnimationAttribute>(PerValueWeightMapB))
860   Вызывает check(MapA->GetTypedSet() == PerValueWeightsB->GetTypedSet())
861   Вызывает check(MapA->Num() == PerValueWeightsB->Num())
863   Объявляет — const FFloatAnimationAttribute* PerValueWeightsBPtr = PerValueWeightsB->GetData();
865   Цикл с условием — while (QuaternionPtrA < QuaternionPtrAEnd)
867     Записывает в OutputQuaternionPtr->Value значение FQuat::FastLerp(QuaternionPtrA->Value, QuaternionPtrB->Value, PerValueWeightsBPtr->Value)
869     Операция — QuaternionPtrA++
870     Операция — QuaternionPtrB++
871     Операция — PerValueWeightsBPtr++
872     Операция — OutputQuaternionPtr++
875 Иначе
877   Цикл с условием — while (QuaternionPtrA < QuaternionPtrAEnd)
879     Записывает в OutputQuaternionPtr->Value значение FQuat::FastLerp(QuaternionPtrA->Value, QuaternionPtrB->Value, DefaultWeightB)
881     Операция — QuaternionPtrA++
882     Операция — QuaternionPtrB++
883     Операция — OutputQuaternionPtr++
```

<a id="sym-337193"></a>

## UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 888 · function

```
void UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * MapA,const FUnboundValueMap * MapB,float WeightB,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 888–913

```
890 Вызывает check(OutputMap == nullptr)
892 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* QuaternionsA = CastChecked<FQuaternionAnimationAttribute>(MapA);
893 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* QuaternionsB = CastChecked<FQuaternionAnimationAttribute>(MapB);
894 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = MakeUnboundValueMap<FQuaternionAnimationAttribute>(OutputAllocator);
896 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [WeightB, OutputQuaternions](FName Name, const FQuaternionAnimationAttribute* A, const FQuaternionAnimationAttribute* B) { // Missing values are set to the identity const FQuat& ValueA = A != nullptr ? A->Value : FQuat::Identity; const FQuat& ValueB = B != nullptr ? B->Value : FQuat::Identity; FQuaternionAnimationAttribute Output; Output.Value = FQuat::FastLerp(ValueA, ValueB, WeightB); OutputQuaternions->Append(Name, Output); }, QuaternionsA->CreateConstIterator(), QuaternionsB->CreateConstIterator())
912 Записывает в OutputMap значение OutputQuaternions
```

<a id="sym-337194"></a>

## UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformUnboundValueMap::__anon99445da60a02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Interpolate.cpp, строка 899 · function

```
UE::UAF::Transformers::Private::FInterpolate_QuaternionAttribute::TransformUnboundValueMap::__anon99445da60a02(FName Name, const FQuaternionAnimationAttribute* A, const FQuaternionAnimationAttribute* B)
```

Лямбда AST · строки 899–908

```
898 Захват лямбды — [WeightB, OutputQuaternions]
901 Объявляет — const FQuat& ValueA = A != nullptr ? A->Value : FQuat::Identity;
902 Объявляет — const FQuat& ValueB = B != nullptr ? B->Value : FQuat::Identity;
904 Объявляет — FQuaternionAnimationAttribute Output;
905 Записывает в Output.Value значение FQuat::FastLerp(ValueA, ValueB, WeightB)
907 Вызывает OutputQuaternions->Append(Name, Output)
```

<a id="sym-337195"></a>

## UE::UAF::Transformers::FLayer::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 11 · function

```
void UE::UAF::Transformers::FLayer::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Layer,float LayerWeight,FValueBundle & Output)
```

AST · строки 11–28

```
18 Объявляет — const bool bIsOutputBase = &Base == &Output;
19 Если (bIsOutputBase && !FAnimWeight::IsRelevant(LayerWeight))
22   Завершает вызов без значения
26 Объявляет — FValueBundleHeap EmptyCollection(Base.GetNamedSet());
27 Вызывает FLayer::Apply(TransformerMap, Base, Layer, EmptyCollection, LayerWeight, Output)
```

<a id="sym-337196"></a>

## UE::UAF::Transformers::FLayer::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 30 · function

```
void UE::UAF::Transformers::FLayer::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Base,const FValueBundle & Layer,const FValueBundle & PerValueLayerWeights,float DefaultLayerWeight,FValueBundle & Output)
```

AST · строки 30–353

```
38 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
39 Если (TransformerList == nullptr)
42   Завершает вызов без значения
45 Объявляет — const float LayerWeight = FMath::Clamp(DefaultLayerWeight, 0.0f, 1.0f);
47 Объявляет — FValueBundleStack LayerCopy;
48 Объявляет — const FValueBundle* LayerPtr = &Layer;
50 Объявляет — const bool bIsOutputBase = &Base == &Output;
51 Объявляет — bool bIsOutputLayer = &Layer == &Output;
52 Если (bIsOutputLayer)
55   Если (Base.GetNamedSet() == Layer.GetNamedSet())
59   Иначе
62     Записывает в LayerCopy значение Layer
63     Записывает в LayerPtr значение &LayerCopy
64     Записывает в bIsOutputLayer значение false
68 Объявляет — UScriptStruct* FloatValueType = FFloatAnimationAttribute::StaticStruct();
70 Если (bIsOutputBase || bIsOutputLayer)
73   Объявляет — FReallocFun OutputAllocator = Output.GetAllocator();
75   Объявляет — const FBoundMapCollection& PerValueLayerWeightMaps = PerValueLayerWeights.GetBoundValueMaps();
78   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueLayerWeightMaps, LayerWeight, bIsOutputBase, FloatValueType, OutputAllocator](FRawTransformerFunc Transformer, FBoundValueMap* BaseMap, FBoundValueMap* LayerMap) { if (BaseMap == nullptr) { if (LayerMap == nullptr) { // No maps found for the transformer type } else { // Base doesn't have a matching pair, there is nothing to layer on
						}
					}
					else
					{
						if (LayerMap == nullptr)
						{
							// Layer doesn't have a matching pair, there is nothing to layer with } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight if (LayerWeight >= 0.5f) { // Layer has more weight if (bIsOutputBase) { // Base is our output, copy it over LayerMap->CopyTo(*BaseMap); } else { // Layer is our output, nothing to do } } else { // Base has more weight if (bIsOutputBase) { // Base is our output, nothing to do } else { // Layer is our output, copy it over BaseMap->CopyTo(*LayerMap); } } } else { // Transform our matching pair in place FBoundValueMap* OutputMap = bIsOutputBase ? BaseMap : LayerMap; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = BaseMap->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMap = PerValueLayerWeightMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, LayerMap, PerValueWeightMap, LayerWeight, OutputMap, nullptr); } } } }, TransformerList->CreateBoundValueMapTransformerIterator(), // Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(Base).GetBoundValueMaps().CreateIterator(), const_cast<FValueBundle&>(Layer).GetBoundValueMaps().CreateIterator())
152   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [LayerWeight, bIsOutputBase, OutputAllocator](FRawTransformerFunc Transformer, FUnboundValueMap* BaseMap, FUnboundValueMap* LayerMap) { if (BaseMap == nullptr) { if (LayerMap == nullptr) { // No maps found for the transformer type } else { // Base doesn't have a matching pair, there is nothing to layer on
						}
					}
					else
					{
						if (LayerMap == nullptr)
						{
							// Layer doesn't have a matching pair, there is nothing to layer with } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight if (LayerWeight >= 0.5f) { // B has more weight if (bIsOutputBase) { // A is our output, copy it over LayerMap->CopyTo(*BaseMap); } else { // B is our output, nothing to do } } else { // A has more weight if (bIsOutputBase) { // A is our output, nothing to do } else { // B is our output, copy it over BaseMap->CopyTo(*LayerMap); } } } else { // Transform our matching pair in a new map FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, LayerMap, LayerWeight, OutputMap, OutputAllocator); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator")); // Overwrite our old output OutputMap->MoveTo(bIsOutputBase ? *BaseMap : *LayerMap); // Destroy our temporary output map ReleaseUnboundValueMap(OutputMap); } } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), // Remove the const qualifier since we'll mutate one in place as our output const_cast<FValueBundle&>(Base).GetUnboundValueMaps().CreateIterator(), const_cast<FValueBundle&>(Layer).GetUnboundValueMaps().CreateIterator())
230 Иначе
233   Вызывает Output.Reset(Base.GetNamedSet())
234   Вызывает Output.SetValueSpace(Base.GetValueSpace())
238   Объявляет — const FBoundMapCollection& PerValueLayerWeightMaps = PerValueLayerWeights.GetBoundValueMaps();
239   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
241   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueLayerWeightMaps, LayerWeight, FloatValueType, &OutputMaps](FRawTransformerFunc Transformer, const FBoundValueMap* BaseMap, const FBoundValueMap* LayerMap) { if (BaseMap == nullptr) { // Nothing to layer into, nothing to do } else { if (LayerMap == nullptr) { // No layer map, nothing to do apart from duplicating unmodified base into output OutputMaps.Append(BaseMap->Duplicate(OutputMaps.GetAllocator())); } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FBoundValueMap* MapCopy; if (LayerWeight >= 0.5f) { MapCopy = LayerMap->Duplicate(OutputMaps.GetAllocator()); } else { MapCopy = BaseMap->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); } else { // Transform our matching pair FBoundValueMap* OutputMap = nullptr; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = BaseMap->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMap = PerValueLayerWeightMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, LayerMap, PerValueWeightMap, LayerWeight, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } } }, TransformerList->CreateBoundValueMapTransformerIterator(), Base.GetBoundValueMaps().CreateConstIterator(), LayerPtr->GetBoundValueMaps().CreateConstIterator())
299   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
301   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [LayerWeight, &OutputMaps](FRawTransformerFunc Transformer, const FUnboundValueMap* BaseMap, const FUnboundValueMap* LayerMap) { if (BaseMap == nullptr) { // Nothing to layer into, nothing to do } else { if (LayerMap == nullptr) { // No layer map, nothing to do apart from duplicating unmodified base into output OutputMaps.Append(BaseMap->Duplicate(OutputMaps.GetAllocator())); } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain the one with the largest weight FUnboundValueMap* MapCopy; if (LayerWeight >= 0.5f) { MapCopy = LayerMap->Duplicate(OutputMaps.GetAllocator()); } else { MapCopy = BaseMap->Duplicate(OutputMaps.GetAllocator()); } OutputMaps.Append(MapCopy); } else { // Transform our matching pair in place FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(BaseMap, LayerMap, LayerWeight, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), Base.GetUnboundValueMaps().CreateConstIterator(), LayerPtr->GetUnboundValueMaps().CreateConstIterator())
```

<a id="sym-337197"></a>

## UE::UAF::Transformers::FLayer::Apply::__anon7384973c0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 81 · function

```
UE::UAF::Transformers::FLayer::Apply::__anon7384973c0102(FRawTransformerFunc Transformer, FBoundValueMap* BaseMap, FBoundValueMap* LayerMap)
```

Лямбда AST · строки 81–145

```
80 Захват лямбды — [&PerValueLayerWeightMaps, LayerWeight, bIsOutputBase, FloatValueType, OutputAllocator]
82 Если (BaseMap == nullptr)
84   Если (LayerMap == nullptr)
88   Иначе
93 Иначе
95   Если (LayerMap == nullptr)
99   Иначе
101     Если (Transformer == nullptr)
104       Если (LayerWeight >= 0.5f)
107         Если (bIsOutputBase)
110           Вызывает LayerMap->CopyTo(*BaseMap)
112         Иначе
117       Иначе
120         Если (bIsOutputBase)
124         Иначе
127           Вызывает BaseMap->CopyTo(*LayerMap)
131     Иначе
134       Объявляет — FBoundValueMap* OutputMap = bIsOutputBase ? BaseMap : LayerMap;
137       Объявляет — const FAttributeMappingKey MappingKey = BaseMap->GetMappingKey().To(FloatValueType);
138       Объявляет — const FBoundValueMap* PerValueWeightMap = PerValueLayerWeightMaps.Find(MappingKey);
140       Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
141       Вызывает (*TypedTransformer)(BaseMap, LayerMap, PerValueWeightMap, LayerWeight, OutputMap, nullptr)
```

<a id="sym-337198"></a>

## UE::UAF::Transformers::FLayer::Apply::__anon7384973c0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 155 · function

```
UE::UAF::Transformers::FLayer::Apply::__anon7384973c0202(FRawTransformerFunc Transformer, FUnboundValueMap* BaseMap, FUnboundValueMap* LayerMap)
```

Лямбда AST · строки 155–224

```
154 Захват лямбды — [LayerWeight, bIsOutputBase, OutputAllocator]
156 Если (BaseMap == nullptr)
158   Если (LayerMap == nullptr)
162   Иначе
167 Иначе
169   Если (LayerMap == nullptr)
173   Иначе
175     Если (Transformer == nullptr)
178       Если (LayerWeight >= 0.5f)
181         Если (bIsOutputBase)
184           Вызывает LayerMap->CopyTo(*BaseMap)
186         Иначе
191       Иначе
194         Если (bIsOutputBase)
198         Иначе
201           Вызывает BaseMap->CopyTo(*LayerMap)
205     Иначе
208       Объявляет — FUnboundValueMap* OutputMap = nullptr;
210       Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
211       Вызывает (*TypedTransformer)(BaseMap, LayerMap, LayerWeight, OutputMap, OutputAllocator)
213       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
214       Вызывает checkf(OutputMap->GetAllocator() == OutputAllocator, TEXT("Transformer function is responsible for allocating using the output allocator"))
217       Вызывает OutputMap->MoveTo(bIsOutputBase ? *BaseMap : *LayerMap)
220       Вызывает ReleaseUnboundValueMap(OutputMap)
```

<a id="sym-337199"></a>

## UE::UAF::Transformers::FLayer::Apply::__anon7384973c0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 244 · function

```
UE::UAF::Transformers::FLayer::Apply::__anon7384973c0302(FRawTransformerFunc Transformer, const FBoundValueMap* BaseMap, const FBoundValueMap* LayerMap)
```

Лямбда AST · строки 244–291

```
243 Захват лямбды — [&PerValueLayerWeightMaps, LayerWeight, FloatValueType, &OutputMaps]
245 Если (BaseMap == nullptr)
249 Иначе
251   Если (LayerMap == nullptr)
254     Вызывает OutputMaps.Append(BaseMap->Duplicate(OutputMaps.GetAllocator()))
256   Иначе
258     Если (Transformer == nullptr)
261       Объявляет — FBoundValueMap* MapCopy;
262       Если (LayerWeight >= 0.5f)
264         Записывает в MapCopy значение LayerMap->Duplicate(OutputMaps.GetAllocator())
266       Иначе
268         Записывает в MapCopy значение BaseMap->Duplicate(OutputMaps.GetAllocator())
271       Вызывает OutputMaps.Append(MapCopy)
273     Иначе
276       Объявляет — FBoundValueMap* OutputMap = nullptr;
279       Объявляет — const FAttributeMappingKey MappingKey = BaseMap->GetMappingKey().To(FloatValueType);
280       Объявляет — const FBoundValueMap* PerValueWeightMap = PerValueLayerWeightMaps.Find(MappingKey);
282       Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
283       Вызывает (*TypedTransformer)(BaseMap, LayerMap, PerValueWeightMap, LayerWeight, OutputMap, OutputMaps.GetAllocator())
285       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
286       Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
287       Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337200"></a>

## UE::UAF::Transformers::FLayer::Apply::__anon7384973c0402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 304 · function

```
UE::UAF::Transformers::FLayer::Apply::__anon7384973c0402(FRawTransformerFunc Transformer, const FUnboundValueMap* BaseMap, const FUnboundValueMap* LayerMap)
```

Лямбда AST · строки 304–347

```
303 Захват лямбды — [LayerWeight, &OutputMaps]
305 Если (BaseMap == nullptr)
309 Иначе
311   Если (LayerMap == nullptr)
314     Вызывает OutputMaps.Append(BaseMap->Duplicate(OutputMaps.GetAllocator()))
316   Иначе
318     Если (Transformer == nullptr)
321       Объявляет — FUnboundValueMap* MapCopy;
322       Если (LayerWeight >= 0.5f)
324         Записывает в MapCopy значение LayerMap->Duplicate(OutputMaps.GetAllocator())
326       Иначе
328         Записывает в MapCopy значение BaseMap->Duplicate(OutputMaps.GetAllocator())
331       Вызывает OutputMaps.Append(MapCopy)
333     Иначе
336       Объявляет — FUnboundValueMap* OutputMap = nullptr;
338       Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
339       Вызывает (*TypedTransformer)(BaseMap, LayerMap, LayerWeight, OutputMap, OutputMaps.GetAllocator())
341       Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
342       Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
343       Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337201"></a>

## UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 357 · function

```
void UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 357–417

```
359 Если (OutputMap == nullptr)
361   Объявляет — const FBoundValueMap::FConstructArgs Args(Base->GetTypedSet(), Base->GetValueType(), OutputAllocator);
362   Записывает в OutputMap значение MakeBoundValueMap<FBoneTransformAnimationAttribute>(Args)
366 Вызывает check(Base->GetTypedSet() == OutputMap->GetTypedSet())
367 Вызывает check(Base->Num() == OutputMap->Num())
370 Вызывает check(PerValueWeights == nullptr || Base->GetTypedSet() == PerValueWeights->GetTypedSet())
371 Вызывает check(PerValueWeights == nullptr || Base->Num() == PerValueWeights->Num())
373 Объявляет — const FAttributeTypedSetPtr& BaseTypedSet = Base->GetTypedSet();
374 Объявляет — const FAttributeTypedSetPtr& LayerTypedSet = Layer->GetTypedSet();
375 Объявляет — const FAttributeTypedSet* PerValueWeightTypedSet = PerValueWeights != nullptr ? PerValueWeights->GetTypedSet().GetReference() : nullptr;
377 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* BaseBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Base);
378 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* LayerBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Layer);
379 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightFloats = PerValueWeights != nullptr ? CastChecked<FFloatAnimationAttribute>(PerValueWeights) : nullptr;
380 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(OutputMap);
390 Объявляет — const int32 NumBaseBones = BaseTypedSet->Num();
391 Цикл — for (FAttributeSetIndex BaseSetIndex(0); BaseSetIndex < NumBaseBones; ++BaseSetIndex)
393   Объявляет — const FAttributeBindingIndex BaseBindingIndex = BaseTypedSet->GetBindingIndex(BaseSetIndex);
394   Вызывает check(BaseBindingIndex.IsValid())
396   Объявляет — FTransform Result = (*BaseBoneTransforms)[BaseSetIndex].Value;
398   Объявляет — const FAttributeSetIndex LayerSetIndex = LayerTypedSet->GetIndex(BaseBindingIndex);
399   Если (LayerSetIndex.IsValid())
401     Объявляет — float ValueWeight = DefaultLayerWeight;
402     Если (PerValueWeightTypedSet != nullptr)
404       Объявляет — const FAttributeSetIndex PerWeightSetIndex = PerValueWeightTypedSet->GetIndex(BaseBindingIndex);
405       Если (PerWeightSetIndex.IsValid())
407         Записывает в ValueWeight значение (*PerValueWeightFloats)[PerWeightSetIndex].Value
408         Записывает в ValueWeight значение FMath::Clamp(ValueWeight, 0.0f, 1.0f)
412     Вызывает Result.BlendWith((*LayerBoneTransforms)[LayerSetIndex].Value, ValueWeight)
415   Записывает в (*OutputBoneTransforms)[BaseSetIndex].Value значение Result
```

<a id="sym-337202"></a>

## UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 419 · function

```
void UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 419–445

```
421 Вызывает check(OutputMap == nullptr)
423 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* BaseBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Base);
424 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* LayerBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Layer);
426 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = MakeUnboundValueMap<FBoneTransformAnimationAttribute>(OutputAllocator);
428 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [LayerWeight, OutputBoneTransforms](FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* LayerValue) { // Mismatched pairs are ignored if (BaseValue != nullptr && LayerValue != nullptr) { FBoneTransformAnimationAttribute Output = *BaseValue; Output.Value.BlendWith(LayerValue->Value, LayerWeight); OutputBoneTransforms->Append(Name, Output); } }, BaseBoneTransforms->CreateConstIterator(), LayerBoneTransforms->CreateConstIterator())
444 Записывает в OutputMap значение OutputBoneTransforms
```

<a id="sym-337203"></a>

## UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformUnboundValueMap::__anon7384973c0502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 431 · function

```
UE::UAF::Transformers::Private::FLayer_BoneTransformAttribute::TransformUnboundValueMap::__anon7384973c0502(FName Name, const FBoneTransformAnimationAttribute* BaseValue, const FBoneTransformAnimationAttribute* LayerValue)
```

Лямбда AST · строки 431–440

```
430 Захват лямбды — [LayerWeight, OutputBoneTransforms]
433 Если (BaseValue != nullptr && LayerValue != nullptr)
435   Объявляет — FBoneTransformAnimationAttribute Output = *BaseValue;
436   Вызывает Output.Value.BlendWith(LayerValue->Value, LayerWeight)
438   Вызывает OutputBoneTransforms->Append(Name, Output)
```

<a id="sym-337204"></a>

## UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 447 · function

```
void UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 447–508

```
449 Если (OutputMap == nullptr)
451   Объявляет — const FBoundValueMap::FConstructArgs Args(Base->GetTypedSet(), Base->GetValueType(), OutputAllocator);
452   Записывает в OutputMap значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
456 Вызывает check(Base->GetTypedSet() == OutputMap->GetTypedSet())
457 Вызывает check(Base->Num() == OutputMap->Num())
460 Вызывает check(PerValueWeights == nullptr || Base->GetTypedSet() == PerValueWeights->GetTypedSet())
461 Вызывает check(PerValueWeights == nullptr || Base->Num() == PerValueWeights->Num())
463 Объявляет — const FAttributeTypedSetPtr& BaseTypedSet = Base->GetTypedSet();
464 Объявляет — const FAttributeTypedSetPtr& LayerTypedSet = Layer->GetTypedSet();
465 Объявляет — const FAttributeTypedSet* PerValueWeightTypedSet = PerValueWeights != nullptr ? PerValueWeights->GetTypedSet().GetReference() : nullptr;
467 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* BaseFloats = CastChecked<FFloatAnimationAttribute>(Base);
468 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* LayerFloats = CastChecked<FFloatAnimationAttribute>(Layer);
469 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightFloats = PerValueWeights != nullptr ? CastChecked<FFloatAnimationAttribute>(PerValueWeights) : nullptr;
470 Объявляет — TBoundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(OutputMap);
480 Объявляет — const int32 NumBaseBones = BaseTypedSet->Num();
481 Цикл — for (FAttributeSetIndex BaseSetIndex(0); BaseSetIndex < NumBaseBones; ++BaseSetIndex)
483   Объявляет — const FAttributeBindingIndex BaseBindingIndex = BaseTypedSet->GetBindingIndex(BaseSetIndex);
484   Вызывает check(BaseBindingIndex.IsValid())
486   Объявляет — float Result = (*BaseFloats)[BaseSetIndex].Value;
488   Объявляет — const FAttributeSetIndex LayerSetIndex = LayerTypedSet->GetIndex(BaseBindingIndex);
489   Если (LayerSetIndex.IsValid())
491     Объявляет — float ValueWeight = DefaultLayerWeight;
492     Если (PerValueWeightTypedSet != nullptr)
494       Объявляет — const FAttributeSetIndex PerWeightSetIndex = PerValueWeightTypedSet->GetIndex(BaseBindingIndex);
495       Если (PerWeightSetIndex.IsValid())
497         Записывает в ValueWeight значение (*PerValueWeightFloats)[PerWeightSetIndex].Value
498         Записывает в ValueWeight значение FMath::Clamp(ValueWeight, 0.0f, 1.0f)
502     Объявляет — const float LayerValue = (*LayerFloats)[LayerSetIndex].Value;
503     Записывает в Result значение FMath::Lerp(Result, LayerValue, ValueWeight)
506   Записывает в (*OutputFloats)[BaseSetIndex].Value значение Result
```

<a id="sym-337205"></a>

## UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 510 · function

```
void UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 510–538

```
512 Вызывает check(OutputMap == nullptr)
514 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* BaseFloats = CastChecked<FFloatAnimationAttribute>(Base);
515 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* LayerFloats = CastChecked<FFloatAnimationAttribute>(Layer);
517 Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* OutputFloats = MakeUnboundValueMap<FFloatAnimationAttribute>(OutputAllocator);
519 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [LayerWeight, OutputFloats](FName Name, const FFloatAnimationAttribute* BaseValue, const FFloatAnimationAttribute* LayerValue) { // Mismatched pairs are ignored if (BaseValue != nullptr && LayerValue != nullptr) { FFloatAnimationAttribute Output{ FMath::Lerp(BaseValue->Value, LayerValue->Value, LayerWeight) }; OutputFloats->Append(Name, Output); } else if (BaseValue != nullptr) { OutputFloats->Append(Name, *BaseValue); } }, BaseFloats->CreateConstIterator(), LayerFloats->CreateConstIterator())
537 Записывает в OutputMap значение OutputFloats
```

<a id="sym-337206"></a>

## UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformUnboundValueMap::__anon7384973c0602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 522 · function

```
UE::UAF::Transformers::Private::FLayer_FloatAttribute::TransformUnboundValueMap::__anon7384973c0602(FName Name, const FFloatAnimationAttribute* BaseValue, const FFloatAnimationAttribute* LayerValue)
```

Лямбда AST · строки 522–533

```
521 Захват лямбды — [LayerWeight, OutputFloats]
524 Если (BaseValue != nullptr && LayerValue != nullptr)
526   Объявляет — FFloatAnimationAttribute Output{ FMath::Lerp(BaseValue->Value, LayerValue->Value, LayerWeight) };
527   Вызывает OutputFloats->Append(Name, Output)
529 Иначе
529   Если (BaseValue != nullptr)
531     Вызывает OutputFloats->Append(Name, *BaseValue)
```

<a id="sym-337207"></a>

## UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 540 · function

```
void UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 540–604

```
542 Если (OutputMap == nullptr)
544   Объявляет — const FBoundValueMap::FConstructArgs Args(Base->GetTypedSet(), Base->GetValueType(), OutputAllocator);
545   Записывает в OutputMap значение MakeBoundValueMap<FIntegerAnimationAttribute>(Args)
549 Вызывает check(Base->GetTypedSet() == OutputMap->GetTypedSet())
550 Вызывает check(Base->Num() == OutputMap->Num())
553 Вызывает check(PerValueWeights == nullptr || Base->GetTypedSet() == PerValueWeights->GetTypedSet())
554 Вызывает check(PerValueWeights == nullptr || Base->Num() == PerValueWeights->Num())
556 Объявляет — const FAttributeTypedSetPtr& BaseTypedSet = Base->GetTypedSet();
557 Объявляет — const FAttributeTypedSetPtr& LayerTypedSet = Layer->GetTypedSet();
558 Объявляет — const FAttributeTypedSet* PerValueWeightTypedSet = PerValueWeights != nullptr ? PerValueWeights->GetTypedSet().GetReference() : nullptr;
560 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* BaseIntegers = CastChecked<FIntegerAnimationAttribute>(Base);
561 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* LayerIntegers = CastChecked<FIntegerAnimationAttribute>(Layer);
562 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightIntegers = PerValueWeights != nullptr ? CastChecked<FFloatAnimationAttribute>(PerValueWeights) : nullptr;
563 Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(OutputMap);
573 Объявляет — const int32 NumBaseBones = BaseTypedSet->Num();
574 Цикл — for (FAttributeSetIndex BaseSetIndex(0); BaseSetIndex < NumBaseBones; ++BaseSetIndex)
576   Объявляет — const FAttributeBindingIndex BaseBindingIndex = BaseTypedSet->GetBindingIndex(BaseSetIndex);
577   Вызывает check(BaseBindingIndex.IsValid())
579   Объявляет — int32 Result = (*BaseIntegers)[BaseSetIndex].Value;
581   Объявляет — const FAttributeSetIndex LayerSetIndex = LayerTypedSet->GetIndex(BaseBindingIndex);
582   Если (LayerSetIndex.IsValid())
584     Объявляет — double LayerWeight = DefaultLayerWeight;
586     Если (PerValueWeightTypedSet != nullptr)
588       Объявляет — const FAttributeSetIndex PerWeightSetIndex = PerValueWeightTypedSet->GetIndex(BaseBindingIndex);
589       Если (PerWeightSetIndex.IsValid())
591         Записывает в LayerWeight значение (*PerValueWeightIntegers)[PerWeightSetIndex].Value
592         Записывает в LayerWeight значение FMath::Clamp(LayerWeight, 0.0, 1.0)
596     Объявляет — double BaseWeight = 1.0 - LayerWeight;
597     Объявляет — const int32 LayerValue = (*LayerIntegers)[LayerSetIndex].Value;
599     Записывает в Result значение FMath::TruncToInt32(Result * BaseWeight + LayerValue * LayerWeight)
602   Записывает в (*OutputIntegers)[BaseSetIndex].Value значение Result
```

<a id="sym-337208"></a>

## UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 606 · function

```
void UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 606–634

```
608 Вызывает check(OutputMap == nullptr)
610 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* BaseIntegers = CastChecked<FIntegerAnimationAttribute>(Base);
611 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* LayerIntegers = CastChecked<FIntegerAnimationAttribute>(Layer);
613 Объявляет — TUnboundValueMap<FIntegerAnimationAttribute>* OutputIntegers = MakeUnboundValueMap<FIntegerAnimationAttribute>(OutputAllocator);
615 Объявляет — const double LayerWeightDouble = LayerWeight;
616 Объявляет — const double BaseWeightDouble = 1.0 - LayerWeight;
618 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [LayerWeightDouble, BaseWeightDouble, OutputIntegers](FName Name, const FIntegerAnimationAttribute* BaseValue, const FIntegerAnimationAttribute* LayerValue) { // Mismatched pairs are ignored if (BaseValue != nullptr && LayerValue != nullptr) { int32 Result = FMath::TruncToInt32(BaseValue->Value * BaseWeightDouble + LayerValue->Value * LayerWeightDouble); OutputIntegers->Append(Name, FIntegerAnimationAttribute { Result }); } }, BaseIntegers->CreateConstIterator(), LayerIntegers->CreateConstIterator())
633 Записывает в OutputMap значение OutputIntegers
```

<a id="sym-337209"></a>

## UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformUnboundValueMap::__anon7384973c0702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 621 · function

```
UE::UAF::Transformers::Private::FLayer_IntegerAttribute::TransformUnboundValueMap::__anon7384973c0702(FName Name, const FIntegerAnimationAttribute* BaseValue, const FIntegerAnimationAttribute* LayerValue)
```

Лямбда AST · строки 621–629

```
620 Захват лямбды — [LayerWeightDouble, BaseWeightDouble, OutputIntegers]
623 Если (BaseValue != nullptr && LayerValue != nullptr)
625   Объявляет — int32 Result = FMath::TruncToInt32(BaseValue->Value * BaseWeightDouble + LayerValue->Value * LayerWeightDouble);
627   Вызывает OutputIntegers->Append(Name, FIntegerAnimationAttribute { Result })
```

<a id="sym-337210"></a>

## UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 636 · function

```
void UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 636–696

```
638 Если (OutputMap == nullptr)
640   Объявляет — const FBoundValueMap::FConstructArgs Args(Base->GetTypedSet(), Base->GetValueType(), OutputAllocator);
641   Записывает в OutputMap значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
645 Вызывает check(Base->GetTypedSet() == OutputMap->GetTypedSet())
646 Вызывает check(Base->Num() == OutputMap->Num())
649 Вызывает check(PerValueWeights == nullptr || Base->GetTypedSet() == PerValueWeights->GetTypedSet())
650 Вызывает check(PerValueWeights == nullptr || Base->Num() == PerValueWeights->Num())
652 Объявляет — const FAttributeTypedSetPtr& BaseTypedSet = Base->GetTypedSet();
653 Объявляет — const FAttributeTypedSetPtr& LayerTypedSet = Layer->GetTypedSet();
654 Объявляет — const FAttributeTypedSet* PerValueWeightTypedSet = PerValueWeights != nullptr ? PerValueWeights->GetTypedSet().GetReference() : nullptr;
656 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* BaseTransforms = CastChecked<FTransformAnimationAttribute>(Base);
657 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* LayerTransforms = CastChecked<FTransformAnimationAttribute>(Layer);
658 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightFloats = PerValueWeights != nullptr ? CastChecked<FFloatAnimationAttribute>(PerValueWeights) : nullptr;
659 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(OutputMap);
669 Объявляет — const int32 NumBaseBones = BaseTypedSet->Num();
670 Цикл — for (FAttributeSetIndex BaseSetIndex(0); BaseSetIndex < NumBaseBones; ++BaseSetIndex)
672   Объявляет — const FAttributeBindingIndex BaseBindingIndex = BaseTypedSet->GetBindingIndex(BaseSetIndex);
673   Вызывает check(BaseBindingIndex.IsValid())
675   Объявляет — FTransform Result = (*BaseTransforms)[BaseSetIndex].Value;
677   Объявляет — const FAttributeSetIndex LayerSetIndex = LayerTypedSet->GetIndex(BaseBindingIndex);
678   Если (LayerSetIndex.IsValid())
680     Объявляет — float ValueWeight = DefaultLayerWeight;
681     Если (PerValueWeightTypedSet != nullptr)
683       Объявляет — const FAttributeSetIndex PerWeightSetIndex = PerValueWeightTypedSet->GetIndex(BaseBindingIndex);
684       Если (PerWeightSetIndex.IsValid())
686         Записывает в ValueWeight значение (*PerValueWeightFloats)[PerWeightSetIndex].Value
687         Записывает в ValueWeight значение FMath::Clamp(ValueWeight, 0.0f, 1.0f)
691     Вызывает Result.BlendWith((*LayerTransforms)[LayerSetIndex].Value, ValueWeight)
694   Записывает в (*OutputTransforms)[BaseSetIndex].Value значение Result
```

<a id="sym-337211"></a>

## UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 698 · function

```
void UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 698–724

```
700 Вызывает check(OutputMap == nullptr)
702 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* BaseTransforms = CastChecked<FTransformAnimationAttribute>(Base);
703 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* LayerTransforms = CastChecked<FTransformAnimationAttribute>(Layer);
705 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* OutputBoneTransforms = MakeUnboundValueMap<FTransformAnimationAttribute>(OutputAllocator);
707 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [LayerWeight, OutputBoneTransforms](FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* LayerValue) { // Mismatched pairs are ignored if (BaseValue != nullptr && LayerValue != nullptr) { FTransformAnimationAttribute Output = *BaseValue; Output.Value.BlendWith(LayerValue->Value, LayerWeight); OutputBoneTransforms->Append(Name, Output); } }, BaseTransforms->CreateConstIterator(), LayerTransforms->CreateConstIterator())
723 Записывает в OutputMap значение OutputBoneTransforms
```

<a id="sym-337212"></a>

## UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformUnboundValueMap::__anon7384973c0802

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 710 · function

```
UE::UAF::Transformers::Private::FLayer_TransformAttribute::TransformUnboundValueMap::__anon7384973c0802(FName Name, const FTransformAnimationAttribute* BaseValue, const FTransformAnimationAttribute* LayerValue)
```

Лямбда AST · строки 710–719

```
709 Захват лямбды — [LayerWeight, OutputBoneTransforms]
712 Если (BaseValue != nullptr && LayerValue != nullptr)
714   Объявляет — FTransformAnimationAttribute Output = *BaseValue;
715   Вызывает Output.Value.BlendWith(LayerValue->Value, LayerWeight)
717   Вызывает OutputBoneTransforms->Append(Name, Output)
```

<a id="sym-337213"></a>

## UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 726 · function

```
void UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 726–787

```
728 Если (OutputMap == nullptr)
730   Объявляет — const FBoundValueMap::FConstructArgs Args(Base->GetTypedSet(), Base->GetValueType(), OutputAllocator);
731   Записывает в OutputMap значение MakeBoundValueMap<FVectorAnimationAttribute>(Args)
735 Вызывает check(Base->GetTypedSet() == OutputMap->GetTypedSet())
736 Вызывает check(Base->Num() == OutputMap->Num())
739 Вызывает check(PerValueWeights == nullptr || Base->GetTypedSet() == PerValueWeights->GetTypedSet())
740 Вызывает check(PerValueWeights == nullptr || Base->Num() == PerValueWeights->Num())
742 Объявляет — const FAttributeTypedSetPtr& BaseTypedSet = Base->GetTypedSet();
743 Объявляет — const FAttributeTypedSetPtr& LayerTypedSet = Layer->GetTypedSet();
744 Объявляет — const FAttributeTypedSet* PerValueWeightTypedSet = PerValueWeights != nullptr ? PerValueWeights->GetTypedSet().GetReference() : nullptr;
746 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* BaseVectors = CastChecked<FVectorAnimationAttribute>(Base);
747 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* LayerVectors = CastChecked<FVectorAnimationAttribute>(Layer);
748 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightFloats = PerValueWeights != nullptr ? CastChecked<FFloatAnimationAttribute>(PerValueWeights) : nullptr;
749 Объявляет — TBoundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(OutputMap);
759 Объявляет — const int32 NumBaseBones = BaseTypedSet->Num();
760 Цикл — for (FAttributeSetIndex BaseSetIndex(0); BaseSetIndex < NumBaseBones; ++BaseSetIndex)
762   Объявляет — const FAttributeBindingIndex BaseBindingIndex = BaseTypedSet->GetBindingIndex(BaseSetIndex);
763   Вызывает check(BaseBindingIndex.IsValid())
765   Объявляет — FVector Result = (*BaseVectors)[BaseSetIndex].Value;
767   Объявляет — const FAttributeSetIndex LayerSetIndex = LayerTypedSet->GetIndex(BaseBindingIndex);
768   Если (LayerSetIndex.IsValid())
770     Объявляет — float ValueWeight = DefaultLayerWeight;
771     Если (PerValueWeightTypedSet != nullptr)
773       Объявляет — const FAttributeSetIndex PerWeightSetIndex = PerValueWeightTypedSet->GetIndex(BaseBindingIndex);
774       Если (PerWeightSetIndex.IsValid())
776         Записывает в ValueWeight значение (*PerValueWeightFloats)[PerWeightSetIndex].Value
777         Записывает в ValueWeight значение FMath::Clamp(ValueWeight, 0.0f, 1.0f)
781     Обновляет Result операцией *= с (1.0f - ValueWeight)
782     Обновляет Result операцией += с (*LayerVectors)[LayerSetIndex].Value * ValueWeight
785   Записывает в (*OutputVectors)[BaseSetIndex].Value значение Result
```

<a id="sym-337214"></a>

## UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 789 · function

```
void UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 789–820

```
791 Вызывает check(OutputMap == nullptr)
793 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* BaseVectors = CastChecked<FVectorAnimationAttribute>(Base);
794 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* LayerVectors = CastChecked<FVectorAnimationAttribute>(Layer);
796 Объявляет — TUnboundValueMap<FVectorAnimationAttribute>* OutputVectors = MakeUnboundValueMap<FVectorAnimationAttribute>(OutputAllocator);
798 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [LayerWeight, OutputVectors](FName Name, const FVectorAnimationAttribute* BaseValue, const FVectorAnimationAttribute* LayerValue) { // Mismatched pairs are ignored if (BaseValue != nullptr && LayerValue != nullptr) { FVectorAnimationAttribute Output = *BaseValue; Output.Value *= (1.0f - LayerWeight); Output.Value += LayerValue->Value * LayerWeight; OutputVectors->Append(Name, Output); } else if (BaseValue != nullptr) { OutputVectors->Append(Name, *BaseValue); } }, BaseVectors->CreateConstIterator(), LayerVectors->CreateConstIterator())
819 Записывает в OutputMap значение OutputVectors
```

<a id="sym-337215"></a>

## UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformUnboundValueMap::__anon7384973c0902

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 801 · function

```
UE::UAF::Transformers::Private::FLayer_VectorAttribute::TransformUnboundValueMap::__anon7384973c0902(FName Name, const FVectorAnimationAttribute* BaseValue, const FVectorAnimationAttribute* LayerValue)
```

Лямбда AST · строки 801–815

```
800 Захват лямбды — [LayerWeight, OutputVectors]
803 Если (BaseValue != nullptr && LayerValue != nullptr)
805   Объявляет — FVectorAnimationAttribute Output = *BaseValue;
806   Обновляет Output.Value операцией *= с (1.0f - LayerWeight)
807   Обновляет Output.Value операцией += с LayerValue->Value * LayerWeight
809   Вызывает OutputVectors->Append(Name, Output)
811 Иначе
811   Если (BaseValue != nullptr)
813     Вызывает OutputVectors->Append(Name, *BaseValue)
```

<a id="sym-337216"></a>

## UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 822 · function

```
void UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * Base,const FBoundValueMap * Layer,const FBoundValueMap * PerValueWeights,float DefaultLayerWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 822–882

```
824 Если (OutputMap == nullptr)
826   Объявляет — const FBoundValueMap::FConstructArgs Args(Base->GetTypedSet(), Base->GetValueType(), OutputAllocator);
827   Записывает в OutputMap значение MakeBoundValueMap<FQuaternionAnimationAttribute>(Args)
831 Вызывает check(Base->GetTypedSet() == OutputMap->GetTypedSet())
832 Вызывает check(Base->Num() == OutputMap->Num())
835 Вызывает check(PerValueWeights == nullptr || Base->GetTypedSet() == PerValueWeights->GetTypedSet())
836 Вызывает check(PerValueWeights == nullptr || Base->Num() == PerValueWeights->Num())
838 Объявляет — const FAttributeTypedSetPtr& BaseTypedSet = Base->GetTypedSet();
839 Объявляет — const FAttributeTypedSetPtr& LayerTypedSet = Layer->GetTypedSet();
840 Объявляет — const FAttributeTypedSet* PerValueWeightTypedSet = PerValueWeights != nullptr ? PerValueWeights->GetTypedSet().GetReference() : nullptr;
842 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* BaseQuaternions = CastChecked<FQuaternionAnimationAttribute>(Base);
843 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* LayerQuaternions = CastChecked<FQuaternionAnimationAttribute>(Layer);
844 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeightFloats = PerValueWeights != nullptr ? CastChecked<FFloatAnimationAttribute>(PerValueWeights) : nullptr;
845 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(OutputMap);
855 Объявляет — const int32 NumBaseBones = BaseTypedSet->Num();
856 Цикл — for (FAttributeSetIndex BaseSetIndex(0); BaseSetIndex < NumBaseBones; ++BaseSetIndex)
858   Объявляет — const FAttributeBindingIndex BaseBindingIndex = BaseTypedSet->GetBindingIndex(BaseSetIndex);
859   Вызывает check(BaseBindingIndex.IsValid())
861   Объявляет — FQuat Result = (*BaseQuaternions)[BaseSetIndex].Value;
863   Объявляет — const FAttributeSetIndex LayerSetIndex = LayerTypedSet->GetIndex(BaseBindingIndex);
864   Если (LayerSetIndex.IsValid())
866     Объявляет — float ValueWeight = DefaultLayerWeight;
867     Если (PerValueWeightTypedSet != nullptr)
869       Объявляет — const FAttributeSetIndex PerWeightSetIndex = PerValueWeightTypedSet->GetIndex(BaseBindingIndex);
870       Если (PerWeightSetIndex.IsValid())
872         Записывает в ValueWeight значение (*PerValueWeightFloats)[PerWeightSetIndex].Value
873         Записывает в ValueWeight значение FMath::Clamp(ValueWeight, 0.0f, 1.0f)
877     Записывает в Result значение FQuat::FastLerp(Result, (*LayerQuaternions)[LayerSetIndex].Value, ValueWeight)
880   Записывает в (*OutputQuaternions)[BaseSetIndex].Value значение Result
```

<a id="sym-337217"></a>

## UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 884 · function

```
void UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * Base,const FUnboundValueMap * Layer,float LayerWeight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 884–910

```
886 Вызывает check(OutputMap == nullptr)
888 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* BaseQuaternions = CastChecked<FQuaternionAnimationAttribute>(Base);
889 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* LayerQuaternions = CastChecked<FQuaternionAnimationAttribute>(Layer);
891 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = MakeUnboundValueMap<FQuaternionAnimationAttribute>(OutputAllocator);
893 Вызывает OuterJoinBy( FUnboundValueMapJoinOp(), [LayerWeight, OutputQuaternions](FName Name, const FQuaternionAnimationAttribute* BaseValue, const FQuaternionAnimationAttribute* LayerValue) { // Mismatched pairs are ignored if (BaseValue != nullptr && LayerValue != nullptr) { FQuaternionAnimationAttribute Output = *BaseValue; Output.Value = FQuat::FastLerp(Output.Value, LayerValue->Value, LayerWeight); OutputQuaternions->Append(Name, Output); } }, BaseQuaternions->CreateConstIterator(), LayerQuaternions->CreateConstIterator())
909 Записывает в OutputMap значение OutputQuaternions
```

<a id="sym-337218"></a>

## UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformUnboundValueMap::__anon7384973c0a02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Layer.cpp, строка 896 · function

```
UE::UAF::Transformers::Private::FLayer_QuaternionAttribute::TransformUnboundValueMap::__anon7384973c0a02(FName Name, const FQuaternionAnimationAttribute* BaseValue, const FQuaternionAnimationAttribute* LayerValue)
```

Лямбда AST · строки 896–905

```
895 Захват лямбды — [LayerWeight, OutputQuaternions]
898 Если (BaseValue != nullptr && LayerValue != nullptr)
900   Объявляет — FQuaternionAnimationAttribute Output = *BaseValue;
901   Записывает в Output.Value значение FQuat::FastLerp(Output.Value, LayerValue->Value, LayerWeight)
903   Вызывает OutputQuaternions->Append(Name, Output)
```

<a id="sym-337219"></a>

## UE::UAF::Transformers::FOverwrite::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 11 · function

```
void UE::UAF::Transformers::FOverwrite::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Input,float Weight,FValueBundle & Output)
```

AST · строки 11–23

```
13 Объявляет — const bool bIsInputOutput = &Input == &Output;
14 Если (bIsInputOutput && FAnimWeight::IsFullWeight(Weight))
17   Завершает вызов без значения
21 Объявляет — FValueBundleHeap EmptyCollection(Input.GetNamedSet());
22 Вызывает FOverwrite::Apply(TransformerMap, Input, EmptyCollection, Weight, Output)
```

<a id="sym-337220"></a>

## UE::UAF::Transformers::FOverwrite::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 25 · function

```
void UE::UAF::Transformers::FOverwrite::Apply(const FValueTransformerMapPtr & TransformerMap,const FValueBundle & Input,const FValueBundle & PerValueWeights,float DefaultWeight,FValueBundle & Output)
```

AST · строки 25–197

```
27 Вызывает checkf(Input.GetNamedSet() == PerValueWeights.GetNamedSet(), TEXT("Input and per-value weight collections must use the same named set"))
29 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
30 Если (TransformerList == nullptr)
33   Завершает вызов без значения
36 Объявляет — UScriptStruct* FloatValueType = FFloatAnimationAttribute::StaticStruct();
38 Объявляет — const bool bIsInputOutput = &Input == &Output;
39 Если (bIsInputOutput)
42   Объявляет — FReallocFun OutputAllocator = Output.GetAllocator();
44   Объявляет — const FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
48   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightMaps, DefaultWeight, FloatValueType, OutputAllocator](FRawTransformerFunc Transformer, FBoundValueMap* InputMap) { if (InputMap == nullptr) { // No maps found for the transformer type } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain it as-is } else { // Transform our input in place FBoundValueMap* OutputMap = InputMap; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = InputMap->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(InputMap, PerValueWeightMap, DefaultWeight, OutputMap, nullptr); } } }, TransformerList->CreateBoundValueMapTransformerIterator(), // Our input is our output Output.GetBoundValueMaps().CreateIterator())
83   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeight, OutputAllocator](FRawTransformerFunc Transformer, FUnboundValueMap* InputMap) { if (InputMap == nullptr) { // No maps found for the transformer type } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain it as-is } else { // Transform our input in place FUnboundValueMap* OutputMap = InputMap; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(InputMap, DefaultWeight, OutputMap, nullptr); } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), // Our input is our output Output.GetUnboundValueMaps().CreateIterator())
112 Иначе
115   Вызывает Output.Reset(Input.GetNamedSet())
116   Вызывает Output.SetValueSpace(Input.GetValueSpace())
120   Объявляет — const FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
121   Объявляет — FBoundMapCollection& OutputMaps = Output.GetBoundValueMaps();
123   Вызывает OuterJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [&PerValueWeightMaps, DefaultWeight, FloatValueType, &OutputMaps](FRawTransformerFunc Transformer, const FBoundValueMap* InputMap) { if (InputMap == nullptr) { // No maps found for the transformer type } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain it as-is OutputMaps.Append(InputMap->Duplicate(OutputMaps.GetAllocator())); } else { // Transform our matching pair FBoundValueMap* OutputMap = nullptr; // We cannot join our weights because their value type differs const FAttributeMappingKey MappingKey = InputMap->GetMappingKey().To(FloatValueType); const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey); FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(InputMap, PerValueWeightMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } }, TransformerList->CreateBoundValueMapTransformerIterator(), Input.GetBoundValueMaps().CreateConstIterator())
162   Объявляет — FUnboundMapCollection& OutputMaps = Output.GetUnboundValueMaps();
164   Вызывает OuterJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [DefaultWeight, &OutputMaps](FRawTransformerFunc Transformer, const FUnboundValueMap* InputMap) { if (InputMap == nullptr) { // No maps found for the transformer type } else { if (Transformer == nullptr) { // No transformer was found for this value type, retain it as-is OutputMaps.Append(InputMap->Duplicate(OutputMaps.GetAllocator())); } else { // Transform our matching pair FUnboundValueMap* OutputMap = nullptr; FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(InputMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator()); checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer")); checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator")); OutputMaps.Append(OutputMap); } } }, TransformerList->CreateUnboundValueMapTransformerIterator(), Input.GetUnboundValueMaps().CreateConstIterator())
```

<a id="sym-337221"></a>

## UE::UAF::Transformers::FOverwrite::Apply::__anone00580060102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 51 · function

```
UE::UAF::Transformers::FOverwrite::Apply::__anone00580060102(FRawTransformerFunc Transformer, FBoundValueMap* InputMap)
```

Лямбда AST · строки 51–75

```
50 Захват лямбды — [&PerValueWeightMaps, DefaultWeight, FloatValueType, OutputAllocator]
52 Если (InputMap == nullptr)
56 Иначе
58   Если (Transformer == nullptr)
62   Иначе
65     Объявляет — FBoundValueMap* OutputMap = InputMap;
68     Объявляет — const FAttributeMappingKey MappingKey = InputMap->GetMappingKey().To(FloatValueType);
69     Объявляет — const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey);
71     Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
72     Вызывает (*TypedTransformer)(InputMap, PerValueWeightMap, DefaultWeight, OutputMap, nullptr)
```

<a id="sym-337222"></a>

## UE::UAF::Transformers::FOverwrite::Apply::__anone00580060202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 86 · function

```
UE::UAF::Transformers::FOverwrite::Apply::__anone00580060202(FRawTransformerFunc Transformer, FUnboundValueMap* InputMap)
```

Лямбда AST · строки 86–106

```
85 Захват лямбды — [DefaultWeight, OutputAllocator]
87 Если (InputMap == nullptr)
91 Иначе
93   Если (Transformer == nullptr)
97   Иначе
100     Объявляет — FUnboundValueMap* OutputMap = InputMap;
102     Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
103     Вызывает (*TypedTransformer)(InputMap, DefaultWeight, OutputMap, nullptr)
```

<a id="sym-337223"></a>

## UE::UAF::Transformers::FOverwrite::Apply::__anone00580060302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 126 · function

```
UE::UAF::Transformers::FOverwrite::Apply::__anone00580060302(FRawTransformerFunc Transformer, const FBoundValueMap* InputMap)
```

Лямбда AST · строки 126–155

```
125 Захват лямбды — [&PerValueWeightMaps, DefaultWeight, FloatValueType, &OutputMaps]
127 Если (InputMap == nullptr)
131 Иначе
133   Если (Transformer == nullptr)
136     Вызывает OutputMaps.Append(InputMap->Duplicate(OutputMaps.GetAllocator()))
138   Иначе
141     Объявляет — FBoundValueMap* OutputMap = nullptr;
144     Объявляет — const FAttributeMappingKey MappingKey = InputMap->GetMappingKey().To(FloatValueType);
145     Объявляет — const FBoundValueMap* PerValueWeightMap = PerValueWeightMaps.Find(MappingKey);
147     Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
148     Вызывает (*TypedTransformer)(InputMap, PerValueWeightMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator())
150     Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
151     Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
152     Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337224"></a>

## UE::UAF::Transformers::FOverwrite::Apply::__anone00580060402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 167 · function

```
UE::UAF::Transformers::FOverwrite::Apply::__anone00580060402(FRawTransformerFunc Transformer, const FUnboundValueMap* InputMap)
```

Лямбда AST · строки 167–192

```
166 Захват лямбды — [DefaultWeight, &OutputMaps]
168 Если (InputMap == nullptr)
172 Иначе
174   Если (Transformer == nullptr)
177     Вызывает OutputMaps.Append(InputMap->Duplicate(OutputMaps.GetAllocator()))
179   Иначе
182     Объявляет — FUnboundValueMap* OutputMap = nullptr;
184     Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
185     Вызывает (*TypedTransformer)(InputMap, DefaultWeight, OutputMap, OutputMaps.GetAllocator())
187     Вызывает checkf(OutputMap != nullptr, TEXT("Transformer function is responsible for allocating an output buffer"))
188     Вызывает checkf(OutputMap->GetAllocator() == OutputMaps.GetAllocator(), TEXT("Transformer function is responsible for allocating using the output allocator"))
189     Вызывает OutputMaps.Append(OutputMap)
```

<a id="sym-337225"></a>

## UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 201 · function

```
void UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 201–247

```
203 Если (OutputMap == nullptr)
205   Объявляет — const FBoundValueMap::FConstructArgs Args(InputMap->GetTypedSet(), InputMap->GetValueType(), OutputAllocator);
206   Записывает в OutputMap значение MakeBoundValueMap<FBoneTransformAnimationAttribute>(Args)
209 Вызывает check(InputMap->GetTypedSet() == OutputMap->GetTypedSet())
210 Вызывает check(InputMap->Num() == OutputMap->Num())
212 Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* InputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(InputMap);
213 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(OutputMap);
215 Объявляет — const FBoneTransformAnimationAttribute* InputTransformPtr = InputBoneTransforms->GetData();
216 Объявляет — FBoneTransformAnimationAttribute* OutputTransformPtr = OutputBoneTransforms->GetData();
217 Объявляет — const FBoneTransformAnimationAttribute* InputTransformPtrEnd = InputTransformPtr + InputBoneTransforms->Num();
219 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
221   Вызывает check(InputMap->GetTypedSet() == PerValueWeights->GetTypedSet())
222   Вызывает check(InputMap->Num() == PerValueWeights->Num())
224   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
226   Цикл с условием — while (InputTransformPtr < InputTransformPtrEnd)
228     Записывает в OutputTransformPtr->Value значение InputTransformPtr->Value * ScalarRegister(PerValueWeightsPtr->Value)
230     Операция — InputTransformPtr++
231     Операция — PerValueWeightsPtr++
232     Операция — OutputTransformPtr++
235 Иначе
237   Объявляет — const ScalarRegister VDefaultWeight(DefaultWeight);
239   Цикл с условием — while (InputTransformPtr < InputTransformPtrEnd)
241     Записывает в OutputTransformPtr->Value значение InputTransformPtr->Value * VDefaultWeight
243     Операция — InputTransformPtr++
244     Операция — OutputTransformPtr++
```

<a id="sym-337226"></a>

## UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 249 · function

```
void UE::UAF::Transformers::Private::FOverwrite_BoneTransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 249–281

```
251 Объявляет — const bool bAllocateOutput = OutputMap == nullptr;
252 Если (bAllocateOutput)
254   Записывает в OutputMap значение MakeUnboundValueMap<FBoneTransformAnimationAttribute>(OutputAllocator)
257 Объявляет — const TUnboundValueMap<FBoneTransformAnimationAttribute>* InputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(InputMap);
258 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* OutputBoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(OutputMap);
260 Объявляет — const ScalarRegister VWeight(Weight);
262 Если (bAllocateOutput)
265   Цикл — for (auto It = InputBoneTransforms->CreateConstIterator(); It; ++It)
267     Объявляет — FBoneTransformAnimationAttribute Output{ It.GetValue()->Value * VWeight };
268     Вызывает OutputBoneTransforms->Append(It.GetName(), Output)
271 Иначе
274   Вызывает check(InputBoneTransforms == OutputBoneTransforms)
276   Цикл — for (auto It = OutputBoneTransforms->CreateIterator(); It; ++It)
278     Обновляет It.GetValue()->Value операцией *= с VWeight
```

<a id="sym-337227"></a>

## UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 283 · function

```
void UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 283–327

```
285 Если (OutputMap == nullptr)
287   Объявляет — const FBoundValueMap::FConstructArgs Args(InputMap->GetTypedSet(), InputMap->GetValueType(), OutputAllocator);
288   Записывает в OutputMap значение MakeBoundValueMap<FFloatAnimationAttribute>(Args)
291 Вызывает check(InputMap->GetTypedSet() == OutputMap->GetTypedSet())
292 Вызывает check(InputMap->Num() == OutputMap->Num())
294 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* InputFloats = CastChecked<FFloatAnimationAttribute>(InputMap);
295 Объявляет — TBoundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(OutputMap);
297 Объявляет — const FFloatAnimationAttribute* FloatsPtr = InputFloats->GetData();
298 Объявляет — FFloatAnimationAttribute* OutputFloatsPtr = OutputFloats->GetData();
299 Объявляет — const FFloatAnimationAttribute* FloatsPtrEnd = FloatsPtr + InputFloats->Num();
301 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
303   Вызывает check(InputMap->GetTypedSet() == PerValueWeights->GetTypedSet())
304   Вызывает check(InputMap->Num() == PerValueWeights->Num())
306   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
308   Цикл с условием — while (FloatsPtr < FloatsPtrEnd)
310     Записывает в OutputFloatsPtr->Value значение FloatsPtr->Value * PerValueWeightsPtr->Value
312     Операция — FloatsPtr++
313     Операция — PerValueWeightsPtr++
314     Операция — OutputFloatsPtr++
317 Иначе
319   Цикл с условием — while (FloatsPtr < FloatsPtrEnd)
321     Записывает в OutputFloatsPtr->Value значение FloatsPtr->Value * DefaultWeight
323     Операция — FloatsPtr++
324     Операция — OutputFloatsPtr++
```

<a id="sym-337228"></a>

## UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 329 · function

```
void UE::UAF::Transformers::Private::FOverwrite_FloatAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 329–359

```
331 Объявляет — const bool bAllocateOutput = OutputMap == nullptr;
332 Если (bAllocateOutput)
334   Записывает в OutputMap значение MakeUnboundValueMap<FFloatAnimationAttribute>(OutputAllocator)
337 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* InputFloats = CastChecked<FFloatAnimationAttribute>(InputMap);
338 Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* OutputFloats = CastChecked<FFloatAnimationAttribute>(OutputMap);
340 Если (bAllocateOutput)
343   Цикл — for (auto It = InputFloats->CreateConstIterator(); It; ++It)
345     Объявляет — FFloatAnimationAttribute Output{ It.GetValue()->Value * Weight };
346     Вызывает OutputFloats->Append(It.GetName(), Output)
349 Иначе
352   Вызывает check(InputFloats == OutputFloats)
354   Цикл — for (auto It = OutputFloats->CreateIterator(); It; ++It)
356     Обновляет It.GetValue()->Value операцией *= с Weight
```

<a id="sym-337229"></a>

## UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 361 · function

```
void UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 361–405

```
363 Если (OutputMap == nullptr)
365   Объявляет — const FBoundValueMap::FConstructArgs Args(InputMap->GetTypedSet(), InputMap->GetValueType(), OutputAllocator);
366   Записывает в OutputMap значение MakeBoundValueMap<FIntegerAnimationAttribute>(Args)
369 Вызывает check(InputMap->GetTypedSet() == OutputMap->GetTypedSet())
370 Вызывает check(InputMap->Num() == OutputMap->Num())
372 Объявляет — const TBoundValueMap<FIntegerAnimationAttribute>* InputIntegers = CastChecked<FIntegerAnimationAttribute>(InputMap);
373 Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(OutputMap);
375 Объявляет — const FIntegerAnimationAttribute* IntegersPtr = InputIntegers->GetData();
376 Объявляет — FIntegerAnimationAttribute* OutputIntegersPtr = OutputIntegers->GetData();
377 Объявляет — const FIntegerAnimationAttribute* IntegersPtrEnd = IntegersPtr + InputIntegers->Num();
379 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
381   Вызывает check(InputMap->GetTypedSet() == PerValueWeights->GetTypedSet())
382   Вызывает check(InputMap->Num() == PerValueWeights->Num())
384   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
386   Цикл с условием — while (IntegersPtr < IntegersPtrEnd)
388     Записывает в OutputIntegersPtr->Value значение static_cast<int32>(IntegersPtr->Value * PerValueWeightsPtr->Value)
390     Операция — IntegersPtr++
391     Операция — PerValueWeightsPtr++
392     Операция — OutputIntegersPtr++
395 Иначе
397   Цикл с условием — while (IntegersPtr < IntegersPtrEnd)
399     Записывает в OutputIntegersPtr->Value значение static_cast<int32>(IntegersPtr->Value * DefaultWeight)
401     Операция — IntegersPtr++
402     Операция — OutputIntegersPtr++
```

<a id="sym-337230"></a>

## UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 407 · function

```
void UE::UAF::Transformers::Private::FOverwrite_IntegerAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 407–438

```
409 Объявляет — const bool bAllocateOutput = OutputMap == nullptr;
410 Если (bAllocateOutput)
412   Записывает в OutputMap значение MakeUnboundValueMap<FIntegerAnimationAttribute>(OutputAllocator)
415 Объявляет — const TUnboundValueMap<FIntegerAnimationAttribute>* InputIntegers = CastChecked<FIntegerAnimationAttribute>(InputMap);
416 Объявляет — TUnboundValueMap<FIntegerAnimationAttribute>* OutputIntegers = CastChecked<FIntegerAnimationAttribute>(OutputMap);
418 Если (bAllocateOutput)
422   Цикл — for (auto It = InputIntegers->CreateConstIterator(); It; ++It)
424     Объявляет — FIntegerAnimationAttribute Output{ static_cast<int32>(It.GetValue()->Value * Weight) };
425     Вызывает OutputIntegers->Append(It.GetName(), Output)
428 Иначе
431   Вызывает check(InputIntegers == OutputIntegers)
433   Цикл — for (auto It = OutputIntegers->CreateIterator(); It; ++It)
435     Записывает в It.GetValue()->Value значение static_cast<int32>(It.GetValue()->Value * Weight)
```

<a id="sym-337231"></a>

## UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 440 · function

```
void UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 440–486

```
442 Если (OutputMap == nullptr)
444   Объявляет — const FBoundValueMap::FConstructArgs Args(InputMap->GetTypedSet(), InputMap->GetValueType(), OutputAllocator);
445   Записывает в OutputMap значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
448 Вызывает check(InputMap->GetTypedSet() == OutputMap->GetTypedSet())
449 Вызывает check(InputMap->Num() == OutputMap->Num())
451 Объявляет — const TBoundValueMap<FTransformAnimationAttribute>* InputTransforms = CastChecked<FTransformAnimationAttribute>(InputMap);
452 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(OutputMap);
454 Объявляет — const FTransformAnimationAttribute* InputTransformPtr = InputTransforms->GetData();
455 Объявляет — FTransformAnimationAttribute* OutputTransformPtr = OutputTransforms->GetData();
456 Объявляет — const FTransformAnimationAttribute* InputTransformPtrEnd = InputTransformPtr + InputTransforms->Num();
458 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
460   Вызывает check(InputMap->GetTypedSet() == PerValueWeights->GetTypedSet())
461   Вызывает check(InputMap->Num() == PerValueWeights->Num())
463   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
465   Цикл с условием — while (InputTransformPtr < InputTransformPtrEnd)
467     Записывает в OutputTransformPtr->Value значение InputTransformPtr->Value * ScalarRegister(PerValueWeightsPtr->Value)
469     Операция — InputTransformPtr++
470     Операция — PerValueWeightsPtr++
471     Операция — OutputTransformPtr++
474 Иначе
476   Объявляет — const ScalarRegister VDefaultWeight(DefaultWeight);
478   Цикл с условием — while (InputTransformPtr < InputTransformPtrEnd)
480     Записывает в OutputTransformPtr->Value значение InputTransformPtr->Value * VDefaultWeight
482     Операция — InputTransformPtr++
483     Операция — OutputTransformPtr++
```

<a id="sym-337232"></a>

## UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 488 · function

```
void UE::UAF::Transformers::Private::FOverwrite_TransformAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 488–520

```
490 Объявляет — const bool bAllocateOutput = OutputMap == nullptr;
491 Если (bAllocateOutput)
493   Записывает в OutputMap значение MakeUnboundValueMap<FTransformAnimationAttribute>(OutputAllocator)
496 Объявляет — const TUnboundValueMap<FTransformAnimationAttribute>* InputTransforms = CastChecked<FTransformAnimationAttribute>(InputMap);
497 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* OutputTransforms = CastChecked<FTransformAnimationAttribute>(OutputMap);
499 Объявляет — const ScalarRegister VWeight(Weight);
501 Если (bAllocateOutput)
504   Цикл — for (auto It = InputTransforms->CreateConstIterator(); It; ++It)
506     Объявляет — FBoneTransformAnimationAttribute Output{ It.GetValue()->Value * VWeight };
507     Вызывает OutputTransforms->Append(It.GetName(), Output)
510 Иначе
513   Вызывает check(InputTransforms == OutputTransforms)
515   Цикл — for (auto It = OutputTransforms->CreateIterator(); It; ++It)
517     Обновляет It.GetValue()->Value операцией *= с VWeight
```

<a id="sym-337233"></a>

## UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 522 · function

```
void UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 522–566

```
524 Если (OutputMap == nullptr)
526   Объявляет — const FBoundValueMap::FConstructArgs Args(InputMap->GetTypedSet(), InputMap->GetValueType(), OutputAllocator);
527   Записывает в OutputMap значение MakeBoundValueMap<FTransformAnimationAttribute>(Args)
530 Вызывает check(InputMap->GetTypedSet() == OutputMap->GetTypedSet())
531 Вызывает check(InputMap->Num() == OutputMap->Num())
533 Объявляет — const TBoundValueMap<FVectorAnimationAttribute>* InputVectors = CastChecked<FVectorAnimationAttribute>(InputMap);
534 Объявляет — TBoundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(OutputMap);
536 Объявляет — const FVectorAnimationAttribute* InputVectorPtr = InputVectors->GetData();
537 Объявляет — FVectorAnimationAttribute* OutputVectorPtr = OutputVectors->GetData();
538 Объявляет — const FVectorAnimationAttribute* InputVectorPtrEnd = InputVectorPtr + InputVectors->Num();
540 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
542   Вызывает check(InputMap->GetTypedSet() == PerValueWeights->GetTypedSet())
543   Вызывает check(InputMap->Num() == PerValueWeights->Num())
545   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
547   Цикл с условием — while (InputVectorPtr < InputVectorPtrEnd)
549     Записывает в OutputVectorPtr->Value значение InputVectorPtr->Value * PerValueWeightsPtr->Value
551     Операция — InputVectorPtr++
552     Операция — PerValueWeightsPtr++
553     Операция — OutputVectorPtr++
556 Иначе
558   Цикл с условием — while (InputVectorPtr < InputVectorPtrEnd)
560     Записывает в OutputVectorPtr->Value значение InputVectorPtr->Value * DefaultWeight
562     Операция — InputVectorPtr++
563     Операция — OutputVectorPtr++
```

<a id="sym-337234"></a>

## UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 568 · function

```
void UE::UAF::Transformers::Private::FOverwrite_VectorAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 568–598

```
570 Объявляет — const bool bAllocateOutput = OutputMap == nullptr;
571 Если (bAllocateOutput)
573   Записывает в OutputMap значение MakeUnboundValueMap<FVectorAnimationAttribute>(OutputAllocator)
576 Объявляет — const TUnboundValueMap<FVectorAnimationAttribute>* InputVectors = CastChecked<FVectorAnimationAttribute>(InputMap);
577 Объявляет — TUnboundValueMap<FVectorAnimationAttribute>* OutputVectors = CastChecked<FVectorAnimationAttribute>(OutputMap);
579 Если (bAllocateOutput)
582   Цикл — for (auto It = InputVectors->CreateConstIterator(); It; ++It)
584     Объявляет — FVectorAnimationAttribute Output{ It.GetValue()->Value * Weight };
585     Вызывает OutputVectors->Append(It.GetName(), Output)
588 Иначе
591   Вызывает check(InputVectors == OutputVectors)
593   Цикл — for (auto It = OutputVectors->CreateIterator(); It; ++It)
595     Обновляет It.GetValue()->Value операцией *= с Weight
```

<a id="sym-337235"></a>

## UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 600 · function

```
void UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformBoundValueMap(const FBoundValueMap * InputMap,const FBoundValueMap * PerValueWeightMap,float DefaultWeight,FBoundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 600–644

```
602 Если (OutputMap == nullptr)
604   Объявляет — const FBoundValueMap::FConstructArgs Args(InputMap->GetTypedSet(), InputMap->GetValueType(), OutputAllocator);
605   Записывает в OutputMap значение MakeBoundValueMap<FQuaternionAnimationAttribute>(Args)
608 Вызывает check(InputMap->GetTypedSet() == OutputMap->GetTypedSet())
609 Вызывает check(InputMap->Num() == OutputMap->Num())
611 Объявляет — const TBoundValueMap<FQuaternionAnimationAttribute>* InputQuaternions = CastChecked<FQuaternionAnimationAttribute>(InputMap);
612 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(OutputMap);
614 Объявляет — const FQuaternionAnimationAttribute* InputQuaternionPtr = InputQuaternions->GetData();
615 Объявляет — FQuaternionAnimationAttribute* OutputQuaternionPtr = OutputQuaternions->GetData();
616 Объявляет — const FQuaternionAnimationAttribute* InputQuaternionPtrEnd = InputQuaternionPtr + InputQuaternions->Num();
618 Если (const TBoundValueMap<FFloatAnimationAttribute>* PerValueWeights = Cast<FFloatAnimationAttribute>(PerValueWeightMap))
620   Вызывает check(InputMap->GetTypedSet() == PerValueWeights->GetTypedSet())
621   Вызывает check(InputMap->Num() == PerValueWeights->Num())
623   Объявляет — const FFloatAnimationAttribute* PerValueWeightsPtr = PerValueWeights->GetData();
625   Цикл с условием — while (InputQuaternionPtr < InputQuaternionPtrEnd)
627     Записывает в OutputQuaternionPtr->Value значение InputQuaternionPtr->Value * PerValueWeightsPtr->Value
629     Операция — InputQuaternionPtr++
630     Операция — PerValueWeightsPtr++
631     Операция — OutputQuaternionPtr++
634 Иначе
636   Цикл с условием — while (InputQuaternionPtr < InputQuaternionPtrEnd)
638     Записывает в OutputQuaternionPtr->Value значение InputQuaternionPtr->Value * DefaultWeight
640     Операция — InputQuaternionPtr++
641     Операция — OutputQuaternionPtr++
```

<a id="sym-337236"></a>

## UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Overwrite.cpp, строка 646 · function

```
void UE::UAF::Transformers::Private::FOverwrite_QuaternionAttribute::TransformUnboundValueMap(const FUnboundValueMap * InputMap,float Weight,FUnboundValueMap * & OutputMap,FReallocFun OutputAllocator)
```

AST · строки 646–676

```
648 Объявляет — const bool bAllocateOutput = OutputMap == nullptr;
649 Если (bAllocateOutput)
651   Записывает в OutputMap значение MakeUnboundValueMap<FQuaternionAnimationAttribute>(OutputAllocator)
654 Объявляет — const TUnboundValueMap<FQuaternionAnimationAttribute>* InputQuaternions = CastChecked<FQuaternionAnimationAttribute>(InputMap);
655 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* OutputQuaternions = CastChecked<FQuaternionAnimationAttribute>(OutputMap);
657 Если (bAllocateOutput)
660   Цикл — for (auto It = InputQuaternions->CreateConstIterator(); It; ++It)
662     Объявляет — FQuaternionAnimationAttribute Output{ It.GetValue()->Value * Weight };
663     Вызывает OutputQuaternions->Append(It.GetName(), Output)
666 Иначе
669   Вызывает check(InputQuaternions == OutputQuaternions)
671   Цикл — for (auto It = OutputQuaternions->CreateIterator(); It; ++It)
673     Обновляет It.GetValue()->Value операцией *= с Weight
```

<a id="sym-337237"></a>

## UE::UAF::Transformers::FSanitize::Apply

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 11 · function

```
void UE::UAF::Transformers::FSanitize::Apply(const FValueTransformerMapPtr & TransformerMap,FValueBundle & Collection)
```

AST · строки 11–41

```
13 Объявляет — const FValueTransformerList* TransformerList = TransformerMap->Find(TransformerName);
14 Если (TransformerList == nullptr)
17   Завершает вызов без значения
21 Вызывает InnerJoinBy( FValueTransformerListWithBoundMapCollectionJoinOp(), [](FRawTransformerFunc Transformer, FBoundValueMap* Map) { FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer); (*TypedTransformer)(Map); }, TransformerList->CreateBoundValueMapTransformerIterator(), Collection.GetBoundValueMaps().CreateIterator())
32 Вызывает InnerJoinBy( FValueTransformerListWithUnboundMapCollectionJoinOp(), [](FRawTransformerFunc Transformer, FUnboundValueMap* Map) { FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer); (*TypedTransformer)(Map); }, TransformerList->CreateUnboundValueMapTransformerIterator(), Collection.GetUnboundValueMaps().CreateIterator())
```

<a id="sym-337238"></a>

## UE::UAF::Transformers::FSanitize::Apply::__anon0f03f9260102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 24 · function

```
UE::UAF::Transformers::FSanitize::Apply::__anon0f03f9260102(FRawTransformerFunc Transformer, FBoundValueMap* Map)
```

Лямбда AST · строки 24–27

```
23 Захват лямбды — []
25 Объявляет — FTransformBoundValueMapFunc TypedTransformer = reinterpret_cast<FTransformBoundValueMapFunc>(Transformer);
26 Вызывает (*TypedTransformer)(Map)
```

<a id="sym-337239"></a>

## UE::UAF::Transformers::FSanitize::Apply::__anon0f03f9260202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 35 · function

```
UE::UAF::Transformers::FSanitize::Apply::__anon0f03f9260202(FRawTransformerFunc Transformer, FUnboundValueMap* Map)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — []
36 Объявляет — FTransformUnboundValueMapFunc TypedTransformer = reinterpret_cast<FTransformUnboundValueMapFunc>(Transformer);
37 Вызывает (*TypedTransformer)(Map)
```

<a id="sym-337240"></a>

## UE::UAF::Transformers::Private::IsTransformMapValid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 49 · function

```
FORCENOINLINE void UE::UAF::Transformers::Private::IsTransformMapValid(const TBoundValueMap<TransformAttributeType> * Transforms)
```

AST · строки 49–71

```
51 Объявляет — const TransformAttributeType* TransformPtr = Transforms->GetData();
52 Объявляет — const TransformAttributeType* EndTransformPtr = TransformPtr + Transforms->Num();
54 Цикл с условием — while (TransformPtr < EndTransformPtr)
56   Если (TransformPtr->Value.ContainsNaN())
58     Вызывает ensureMsgf(false, TEXT("Transform (%s) contains NaN with Value:[%s]"), *Transforms->GetTypedSet()->GetName(FAttributeSetIndex(TransformPtr - Transforms->GetData())).ToString(), *TransformPtr->Value.ToString())
62   Иначе
62     Если (!TransformPtr->Value.IsRotationNormalized())
64       Вызывает ensureMsgf(false, TEXT("Transform (%s) rotation not normalized with Rotation:[%s]"), *Transforms->GetTypedSet()->GetName(FAttributeSetIndex(TransformPtr - Transforms->GetData())).ToString(), *TransformPtr->Value.GetRotation().ToString())
69   Операция — TransformPtr++
```

<a id="sym-337241"></a>

## UE::UAF::Transformers::Private::IsTransformMapValid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 75 · function

```
FORCENOINLINE void UE::UAF::Transformers::Private::IsTransformMapValid(const TUnboundValueMap<TransformAttributeType> * Transforms)
```

AST · строки 75–92

```
77 Цикл — for (auto It = Transforms->CreateConstIterator(); It; ++It)
79   Если (It.GetValue()->Value.ContainsNaN())
81     Вызывает ensureMsgf(false, TEXT("Transform attribute (%s) contains NaN with Value:[%s]"), *It.GetName().ToString(), *It.GetValue()->Value.ToString())
85   Иначе
85     Если (!It.GetValue()->Value.IsRotationNormalized())
87       Вызывает ensureMsgf(false, TEXT("Transform attribute (%s) rotation not normalized with Rotation:[%s]"), *It.GetName().ToString(), *It.GetValue()->Value.GetRotation().ToString())
```

<a id="sym-337242"></a>

## UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 95 · function

```
void UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

AST · строки 95–112

```
97 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Map);
99 Объявляет — FBoneTransformAnimationAttribute* TransformPtr = BoneTransforms->GetData();
100 Объявляет — const FBoneTransformAnimationAttribute* TransformPtrEnd = TransformPtr + BoneTransforms->Num();
102 Цикл с условием — while (TransformPtr < TransformPtrEnd)
104   Вызывает TransformPtr->Value.NormalizeRotation()
106   Операция — TransformPtr++
109 Ветка препроцессора — #if UE_UAF_VALIDATE_MAPPED_VALUES
110   Вызывает IsTransformMapValid(BoneTransforms)
```

<a id="sym-337243"></a>

## UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 114 · function

```
void UE::UAF::Transformers::Private::FSanitize_BoneTransformAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

AST · строки 114–126

```
116 Объявляет — TUnboundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = CastChecked<FBoneTransformAnimationAttribute>(Map);
118 Цикл — for (auto It = BoneTransforms->CreateIterator(); It; ++It)
120   Вызывает It.GetValue()->Value.NormalizeRotation()
123 Ветка препроцессора — #if UE_UAF_VALIDATE_MAPPED_VALUES
124   Вызывает IsTransformMapValid(BoneTransforms)
```

<a id="sym-337244"></a>

## UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 129 · function

```
void UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

AST · строки 129–144

```
131 Объявляет — const TBoundValueMap<FFloatAnimationAttribute>* Floats = CastChecked<FFloatAnimationAttribute>(Map);
133 Объявляет — const FFloatAnimationAttribute* FloatsPtr = Floats->GetData();
134 Объявляет — const FFloatAnimationAttribute* FloatsPtrEnd = FloatsPtr + Floats->Num();
136 Цикл с условием — while (FloatsPtr < FloatsPtrEnd)
138   Вызывает ensureMsgf(!FMath::IsNaN(FloatsPtr->Value), TEXT("Float attribute (%s) contains NaN with Value:[%3.3f]"), *Floats->GetTypedSet()->GetName(FAttributeSetIndex(FloatsPtr - Floats->GetData())).ToString(), FloatsPtr->Value)
142   Операция — FloatsPtr++
```

<a id="sym-337245"></a>

## UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 146 · function

```
void UE::UAF::Transformers::Private::FSanitize_FloatAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

AST · строки 146–156

```
148 Объявляет — const TUnboundValueMap<FFloatAnimationAttribute>* Floats = CastChecked<FFloatAnimationAttribute>(Map);
150 Цикл — for (auto It = Floats->CreateConstIterator(); It; ++It)
152   Вызывает ensureMsgf(!FMath::IsNaN(It.GetValue()->Value), TEXT("Float attribute (%s) contains NaN with Value:[%3.3f]"), *It.GetName().ToString(), It.GetValue()->Value)
```

<a id="sym-337246"></a>

## UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 159 · function

```
void UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

AST · строки 159–176

```
161 Объявляет — TBoundValueMap<FTransformAnimationAttribute>* Transforms = CastChecked<FTransformAnimationAttribute>(Map);
163 Объявляет — FTransformAnimationAttribute* TransformPtr = Transforms->GetData();
164 Объявляет — const FTransformAnimationAttribute* TransformPtrEnd = TransformPtr + Transforms->Num();
166 Цикл с условием — while (TransformPtr < TransformPtrEnd)
168   Вызывает TransformPtr->Value.NormalizeRotation()
170   Операция — TransformPtr++
173 Ветка препроцессора — #if UE_UAF_VALIDATE_MAPPED_VALUES
174   Вызывает IsTransformMapValid(Transforms)
```

<a id="sym-337247"></a>

## UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 178 · function

```
void UE::UAF::Transformers::Private::FSanitize_TransformAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

AST · строки 178–190

```
180 Объявляет — TUnboundValueMap<FTransformAnimationAttribute>* Transforms = CastChecked<FTransformAnimationAttribute>(Map);
182 Цикл — for (auto It = Transforms->CreateIterator(); It; ++It)
184   Вызывает It.GetValue()->Value.NormalizeRotation()
187 Ветка препроцессора — #if UE_UAF_VALIDATE_MAPPED_VALUES
188   Вызывает IsTransformMapValid(Transforms)
```

<a id="sym-337248"></a>

## UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 192 · function

```
void UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformBoundValueMap(FBoundValueMap * Map)
```

AST · строки 192–205

```
194 Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* Quaternions = CastChecked<FQuaternionAnimationAttribute>(Map);
196 Объявляет — FQuaternionAnimationAttribute* QuaternionPtr = Quaternions->GetData();
197 Объявляет — const FQuaternionAnimationAttribute* QuaternionPtrEnd = QuaternionPtr + Quaternions->Num();
199 Цикл с условием — while (QuaternionPtr < QuaternionPtrEnd)
201   Вызывает QuaternionPtr->Value.Normalize()
203   Операция — QuaternionPtr++
```

<a id="sym-337249"></a>

## UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Sanitize.cpp, строка 207 · function

```
void UE::UAF::Transformers::Private::FSanitize_QuaternionAttribute::TransformUnboundValueMap(FUnboundValueMap * Map)
```

AST · строки 207–215

```
209 Объявляет — TUnboundValueMap<FQuaternionAnimationAttribute>* Quaternions = CastChecked<FQuaternionAnimationAttribute>(Map);
211 Цикл — for (auto It = Quaternions->CreateIterator(); It; ++It)
213   Вызывает It.GetValue()->Value.Normalize()
```

<a id="sym-337250"></a>

## UE::UAF::FValueTransformerList::FValueTransformerList

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Transformer.cpp, строка 7 · prototype

```
UE::UAF::FValueTransformerList::FValueTransformerList()
```

Явное объявление · строки 7–7

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337251"></a>

## UE::UAF::FValueTransformerList::FValueTransformerList

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Transformer.cpp, строка 9 · function

```
UE::UAF::FValueTransformerList::FValueTransformerList(FName InTransformerName)
```

AST · строки 9–12

```
10 Инициализирует — : TransformerName(InTransformerName)
11 Пустое тело функции.
```

<a id="sym-337252"></a>

## UE::UAF::FValueTransformerList::GetTransformerName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Transformer.cpp, строка 14 · function

```
FName UE::UAF::FValueTransformerList::GetTransformerName() const
```

AST · строки 14–17

```
16 Возвращает TransformerName
```

<a id="sym-337253"></a>

## UE::UAF::FValueTransformerList::AddBoundValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Transformer.cpp, строка 19 · function

```
bool UE::UAF::FValueTransformerList::AddBoundValueMapTransformer(UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

AST · строки 19–33

```
21 Объявляет — const int32 EntryIndex = Algo::LowerBound(MakeArrayView(ValueTypes.GetData(), NumBoundValueMapTransformers()), ValueType);
22 Если (EntryIndex < ValueTypes.Num() && ValueTypes[EntryIndex] == ValueType)
25   Возвращает false
28 Вызывает ValueTypes.Insert(ValueType, EntryIndex)
29 Вызывает Transformers.Insert(TransformerFunc, EntryIndex)
30 Операция — BoundValueMapTransformerCount++
32 Возвращает true
```

<a id="sym-337254"></a>

## UE::UAF::FValueTransformerList::AddUnboundValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/Transformers/Transformer.cpp, строка 35 · function

```
bool UE::UAF::FValueTransformerList::AddUnboundValueMapTransformer(UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

AST · строки 35–55

```
37 Объявляет — const int32 NumBoundValueMapEntries = NumBoundValueMapTransformers();
38 Объявляет — const int32 NumUnboundValueMapEntries = NumUnboundValueMapTransformers();
40 Объявляет — const int32 PerContainerEntryIndex = Algo::LowerBound(MakeArrayView(ValueTypes.GetData() + NumBoundValueMapEntries, NumUnboundValueMapEntries), ValueType);
43 Объявляет — const int32 EntryIndex = PerContainerEntryIndex + NumBoundValueMapEntries;
45 Если (EntryIndex < ValueTypes.Num() && ValueTypes[EntryIndex] == ValueType)
48   Возвращает false
51 Вызывает ValueTypes.Insert(ValueType, EntryIndex)
52 Вызывает Transformers.Insert(TransformerFunc, EntryIndex)
54 Возвращает true
```

<a id="sym-337255"></a>

## UE::UAF::FUnboundMapCollection::FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 10 · function

```
UE::UAF::FUnboundMapCollection::FUnboundMapCollection(const FUnboundMapCollection & Other)
```

AST · строки 10–30

```
11 Инициализирует — : MapCount(Other.MapCount) , MapCapacity(Other.MapCount) , ReallocFun(Other.ReallocFun)
15 Если (Other.Maps != nullptr)
17   Объявляет — const int32 BufferSize = sizeof(FMapEntry) * Other.MapCount;
18   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*Other.ReallocFun)(nullptr, 0, BufferSize))
19   Вызывает FMemory::Memcpy(Maps, Other.Maps, BufferSize)
21   Цикл — for (int32 MapIndex = 0; MapIndex < Other.MapCount; ++MapIndex)
23     Записывает в Maps[MapIndex].Map значение Other.Maps[MapIndex].Map->Duplicate(Other.ReallocFun)
26 Иначе
28   Записывает в Maps значение nullptr
```

<a id="sym-337256"></a>

## UE::UAF::FUnboundMapCollection::FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 32 · function

```
UE::UAF::FUnboundMapCollection::FUnboundMapCollection(FUnboundMapCollection && Other)
```

AST · строки 32–41

```
33 Инициализирует — : Maps(Other.Maps) , MapCount(Other.MapCount) , MapCapacity(Other.MapCapacity) , ReallocFun(Other.ReallocFun)
38 Записывает в Other.Maps значение nullptr
39 Записывает в Other.MapCount значение 0
40 Записывает в Other.MapCapacity значение 0
```

<a id="sym-337257"></a>

## UE::UAF::FUnboundMapCollection::FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 43 · function

```
UE::UAF::FUnboundMapCollection::FUnboundMapCollection(FReallocFun InReallocFun)
```

AST · строки 43–47

```
44 Инициализирует — : ReallocFun(InReallocFun)
46 Вызывает check(InReallocFun != nullptr)
```

<a id="sym-337258"></a>

## UE::UAF::FUnboundMapCollection::~FUnboundMapCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 49 · function

```
UE::UAF::FUnboundMapCollection::~FUnboundMapCollection()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает Empty()
```

<a id="sym-337259"></a>

## UE::UAF::FUnboundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 54 · function

```
FUnboundMapCollection & UE::UAF::FUnboundMapCollection::operator =(const FUnboundMapCollection & Other)
```

Границы Ctags · строки 54–84

```
56 Если (this != &Other)
58   Вызывает checkf(ReallocFun != nullptr, TEXT("When we copy from another collection, we retain our original allocator"))
61   Вызывает Empty()
63   Записывает в MapCount значение Other.MapCount
64   Записывает в MapCapacity значение Other.MapCount
66   Если (Other.Maps != nullptr)
68     Объявляет — const int32 BufferSize = sizeof(FMapEntry) * Other.MapCount;
69     Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)(nullptr, 0, BufferSize))
70     Вызывает FMemory::Memcpy(Maps, Other.Maps, BufferSize)
72     Цикл — for (int32 MapIndex = 0; MapIndex < Other.MapCount; ++MapIndex)
74       Записывает в Maps[MapIndex].Map значение Other.Maps[MapIndex].Map->Duplicate(ReallocFun)
77   Иначе
79     Записывает в Maps значение nullptr
83 Возвращает *this
```

<a id="sym-337260"></a>

## UE::UAF::FUnboundMapCollection::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 86 · function

```
FUnboundMapCollection & UE::UAF::FUnboundMapCollection::operator =(FUnboundMapCollection && Other)
```

Границы Ctags · строки 86–105

```
88 Если (this != &Other)
90   Вызывает checkf(ReallocFun == Other.ReallocFun, TEXT("When we move from another collection, our allocators must match"))
93   Вызывает Empty()
95   Записывает в Maps значение Other.Maps
96   Записывает в MapCount значение Other.MapCount
97   Записывает в MapCapacity значение Other.MapCapacity
99   Записывает в Other.Maps значение nullptr
100   Записывает в Other.MapCount значение 0
101   Записывает в Other.MapCapacity значение 0
104 Возвращает *this
```

<a id="sym-337261"></a>

## UE::UAF::FUnboundMapCollection::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 107 · function

```
bool UE::UAF::FUnboundMapCollection::IsEmpty() const
```

Результат определяет оператор == для левого операнда MapCount и правого операнда 0.

AST · строки 107–110

```
109 Возвращает MapCount == 0
```

<a id="sym-337262"></a>

## UE::UAF::FUnboundMapCollection::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 112 · function

```
void UE::UAF::FUnboundMapCollection::Reset()
```

AST · строки 112–120

```
115 Цикл — for (int32 MapIndex = 0; MapIndex < MapCount; ++MapIndex)
117   Вызывает ReleaseUnboundValueMap(Maps[MapIndex].Map)
119 Записывает в MapCount значение 0
```

<a id="sym-337263"></a>

## UE::UAF::FUnboundMapCollection::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 122 · function

```
void UE::UAF::FUnboundMapCollection::Empty()
```

AST · строки 122–136

```
124 Если (Maps != nullptr)
126   Цикл — for (int32 MapIndex = 0; MapIndex < MapCount; ++MapIndex)
128     Вызывает ReleaseUnboundValueMap(Maps[MapIndex].Map)
131   Вызывает (*ReallocFun)(reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, 0)
132   Записывает в Maps значение nullptr
133   Записывает в MapCount значение 0
134   Записывает в MapCapacity значение 0
```

<a id="sym-337264"></a>

## UE::UAF::FUnboundMapCollection::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 138 · function

```
FReallocFun UE::UAF::FUnboundMapCollection::GetAllocator() const
```

AST · строки 138–141

```
140 Возвращает ReallocFun
```

<a id="sym-337265"></a>

## UE::UAF::FUnboundMapCollection::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 143 · function

```
int32 UE::UAF::FUnboundMapCollection::Num() const
```

AST · строки 143–146

```
145 Возвращает MapCount
```

<a id="sym-337266"></a>

## UE::UAF::FUnboundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 148 · function

```
FUnboundValueMap * UE::UAF::FUnboundMapCollection::Add(UScriptStruct * ValueType)
```

AST · строки 148–154

```
151 Объявляет — constexpr bool bConstructMap = true;
152 Объявляет — FUnboundValueMap** Map = AddImpl(ValueType, bConstructMap);
153 Возвращает Map != nullptr ? *Map : nullptr
```

<a id="sym-337267"></a>

## UE::UAF::FUnboundMapCollection::AddImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 156 · function

```
FUnboundValueMap ** UE::UAF::FUnboundMapCollection::AddImpl(UScriptStruct * ValueType,bool bConstructMap)
```

AST · строки 156–198

```
158 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), ValueType, [](const FMapEntry& Entry) { return Entry.ValueType; });
159 Если (MapIndex < MapCount && Maps[MapIndex].ValueType == ValueType)
162   Возвращает nullptr
165 Объявляет — FUnboundValueMap* Map = nullptr;
166 Если (bConstructMap)
168   Записывает в Map значение FValueRuntimeRegistry::Get().ConstructUnboundValueMap(ValueType, ReallocFun)
170   Если (Map == nullptr)
173     Возвращает nullptr
177 Если (MapCount >= MapCapacity)
179   Объявляет — const bool bAllowQuantize = true;
180   Объявляет — const int32 DesiredCapacity = MapCapacity + 1;
181   Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(DesiredCapacity, MapCapacity, sizeof(FMapEntry), bAllowQuantize);
183   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)( reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, sizeof(FMapEntry) * NewCapacity))
188   Записывает в MapCapacity значение NewCapacity
191 Объявляет — const int32 NumToMove = MapCount - MapIndex;
192 Вызывает FMemory::Memmove(Maps + MapIndex + 1, Maps + MapIndex, sizeof(FMapEntry) * NumToMove)
193 Записывает в Maps[MapIndex].ValueType значение ValueType
194 Записывает в Maps[MapIndex].Map значение Map
195 Операция — MapCount++
197 Возвращает &Maps[MapIndex].Map
```

<a id="sym-337268"></a>

## UE::UAF::FUnboundMapCollection::AddImpl::__anonf52f0caf0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 158 · function

```
UE::UAF::FUnboundMapCollection::AddImpl::__anonf52f0caf0102(const FMapEntry& Entry)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Возвращает Entry.ValueType
```

<a id="sym-337269"></a>

## UE::UAF::FUnboundMapCollection::Add

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 200 · function

```
bool UE::UAF::FUnboundMapCollection::Add(FUnboundValueMap * Map)
```

AST · строки 200–243

```
202 Если (Map == nullptr)
205   Возвращает false
207 Иначе
207   Если (Map->GetAllocator() != ReallocFun)
210     Возвращает false
213 Объявляет — UScriptStruct* ValueType = Map->GetValueType();
215 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), ValueType, [](const FMapEntry& Entry) { return Entry.ValueType; });
216 Если (MapIndex < MapCount && Maps[MapIndex].ValueType == ValueType)
219   Возвращает false
222 Если (MapCount >= MapCapacity)
224   Объявляет — const bool bAllowQuantize = true;
225   Объявляет — const int32 DesiredCapacity = MapCapacity + 1;
226   Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(DesiredCapacity, MapCapacity, sizeof(FMapEntry), bAllowQuantize);
228   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)( reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, sizeof(FMapEntry) * NewCapacity))
233   Записывает в MapCapacity значение NewCapacity
236 Объявляет — const int32 NumToMove = MapCount - MapIndex;
237 Вызывает FMemory::Memmove(Maps + MapIndex + 1, Maps + MapIndex, sizeof(FMapEntry) * NumToMove)
238 Записывает в Maps[MapIndex].ValueType значение ValueType
239 Записывает в Maps[MapIndex].Map значение Map
240 Операция — MapCount++
242 Возвращает true
```

<a id="sym-337270"></a>

## UE::UAF::FUnboundMapCollection::Add::__anonf52f0caf0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 215 · function

```
UE::UAF::FUnboundMapCollection::Add::__anonf52f0caf0202(const FMapEntry& Entry)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — []
215 Возвращает Entry.ValueType
```

<a id="sym-337271"></a>

## UE::UAF::FUnboundMapCollection::Append

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 245 · function

```
bool UE::UAF::FUnboundMapCollection::Append(FUnboundValueMap * Map)
```

AST · строки 245–285

```
247 Если (Map == nullptr)
250   Возвращает false
252 Иначе
252   Если (Map->GetAllocator() != ReallocFun)
255     Возвращает false
258 Объявляет — UScriptStruct* ValueType = Map->GetValueType();
260 Если (MapCount != 0 && !(Maps[MapCount - 1].ValueType < ValueType))
263   Возвращает false
266 Если (MapCount >= MapCapacity)
268   Объявляет — const bool bAllowQuantize = true;
269   Объявляет — const int32 DesiredCapacity = MapCapacity + 1;
270   Объявляет — const int32 NewCapacity = DefaultCalculateSlackGrow(DesiredCapacity, MapCapacity, sizeof(FMapEntry), bAllowQuantize);
272   Записывает в Maps значение reinterpret_cast<FMapEntry*>((*ReallocFun)( reinterpret_cast<uint8*>(Maps), sizeof(FMapEntry) * MapCapacity, sizeof(FMapEntry) * NewCapacity))
277   Записывает в MapCapacity значение NewCapacity
280 Записывает в Maps[MapCount].ValueType значение ValueType
281 Записывает в Maps[MapCount].Map значение Map
282 Операция — MapCount++
284 Возвращает true
```

<a id="sym-337272"></a>

## UE::UAF::FUnboundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 287 · function

```
bool UE::UAF::FUnboundMapCollection::Remove(FUnboundValueMap * Map)
```

AST · строки 287–296

```
289 Если (Map == nullptr)
292   Возвращает false
295 Возвращает Remove(Map->GetValueType())
```

<a id="sym-337273"></a>

## UE::UAF::FUnboundMapCollection::Remove

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 298 · function

```
bool UE::UAF::FUnboundMapCollection::Remove(UScriptStruct * ValueType)
```

AST · строки 298–316

```
300 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), ValueType, [](const FMapEntry& Entry) { return Entry.ValueType; });
301 Если (MapIndex >= MapCount || Maps[MapIndex].ValueType != ValueType)
304   Возвращает false
308 Вызывает ReleaseUnboundValueMap(Maps[MapIndex].Map)
311 Объявляет — const int32 NumToMove = MapCount - MapIndex - 1;
312 Вызывает FMemory::Memmove(Maps + MapIndex, Maps + MapIndex + 1, sizeof(FMapEntry) * NumToMove)
313 Операция — MapCount--
315 Возвращает true
```

<a id="sym-337274"></a>

## UE::UAF::FUnboundMapCollection::Remove::__anonf52f0caf0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 300 · function

```
UE::UAF::FUnboundMapCollection::Remove::__anonf52f0caf0302(const FMapEntry& Entry)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — []
300 Возвращает Entry.ValueType
```

<a id="sym-337275"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 318 · function

```
FUnboundValueMap * UE::UAF::FUnboundMapCollection::Find(UScriptStruct * ValueType)
```

AST · строки 318–328

```
320 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), ValueType, [](const FMapEntry& Entry) { return Entry.ValueType; });
321 Если (MapIndex >= MapCount || Maps[MapIndex].ValueType != ValueType)
324   Возвращает nullptr
327 Возвращает Maps[MapIndex].Map
```

<a id="sym-337276"></a>

## UE::UAF::FUnboundMapCollection::Find::__anonf52f0caf0402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 320 · function

```
UE::UAF::FUnboundMapCollection::Find::__anonf52f0caf0402(const FMapEntry& Entry)
```

Лямбда AST · строки 320–320

```
320 Захват лямбды — []
320 Возвращает Entry.ValueType
```

<a id="sym-337277"></a>

## UE::UAF::FUnboundMapCollection::Find

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 330 · function

```
const FUnboundValueMap * UE::UAF::FUnboundMapCollection::Find(UScriptStruct * ValueType) const
```

AST · строки 330–340

```
332 Объявляет — const int32 MapIndex = Algo::LowerBoundBy(TArrayView<const FMapEntry>(Maps, MapCount), ValueType, [](const FMapEntry& Entry) { return Entry.ValueType; });
333 Если (MapIndex >= MapCount || Maps[MapIndex].ValueType != ValueType)
336   Возвращает nullptr
339 Возвращает Maps[MapIndex].Map
```

<a id="sym-337278"></a>

## UE::UAF::FUnboundMapCollection::Find::__anonf52f0caf0502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 332 · function

```
UE::UAF::FUnboundMapCollection::Find::__anonf52f0caf0502(const FMapEntry& Entry)
```

Лямбда AST · строки 332–332

```
332 Захват лямбды — []
332 Возвращает Entry.ValueType
```

<a id="sym-337279"></a>

## UE::UAF::FUnboundMapCollection::FindOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundMapCollection.cpp, строка 342 · function

```
FUnboundValueMap * UE::UAF::FUnboundMapCollection::FindOrAdd(UScriptStruct * ValueType)
```

AST · строки 342–350

```
344 Если (FUnboundValueMap* Map = Find(ValueType))
346   Возвращает Map
349 Возвращает Add(ValueType)
```

<a id="sym-337280"></a>

## UE::UAF::FUnboundValueMap::FUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 9 · prototype

```
UE::UAF::FUnboundValueMap::FUnboundValueMap()
```

Явное объявление · строки 9–9

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337281"></a>

## UE::UAF::FUnboundValueMap::FUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 11 · function

```
UE::UAF::FUnboundValueMap::FUnboundValueMap(UScriptStruct * InValueType,FReallocFun InReallocFun,int32 InContainerSize)
```

AST · строки 11–20

```
12 Инициализирует — : ValueTypeStruct(InValueType) , NumValues(0) , MaxValues(0) , DataPtr(nullptr) , ReallocFun(InReallocFun) , ContainerSize(InContainerSize)
19 Вызывает check(InReallocFun != nullptr)
```

<a id="sym-337282"></a>

## UE::UAF::FUnboundValueMap::~FUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 22 · function

```
UE::UAF::FUnboundValueMap::~FUnboundValueMap()
```

AST · строки 22–25

```
24 Вызывает checkf(DataPtr == nullptr, TEXT("Derived types should handle destruction"))
```

<a id="sym-337283"></a>

## UE::UAF::FUnboundValueMap::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 27 · function

```
bool UE::UAF::FUnboundValueMap::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumValues и правого операнда 0.

AST · строки 27–30

```
29 Возвращает NumValues == 0
```

<a id="sym-337284"></a>

## UE::UAF::FUnboundValueMap::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 32 · function

```
int32 UE::UAF::FUnboundValueMap::Num() const
```

AST · строки 32–35

```
34 Возвращает NumValues
```

<a id="sym-337285"></a>

## UE::UAF::FUnboundValueMap::Max

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 37 · function

```
int32 UE::UAF::FUnboundValueMap::Max() const
```

AST · строки 37–40

```
39 Возвращает MaxValues
```

<a id="sym-337286"></a>

## UE::UAF::FUnboundValueMap::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 42 · function

```
UScriptStruct * UE::UAF::FUnboundValueMap::GetValueType() const
```

AST · строки 42–45

```
44 Возвращает ValueTypeStruct
```

<a id="sym-337287"></a>

## UE::UAF::FUnboundValueMap::GetAllocatedSize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 47 · function

```
int32 UE::UAF::FUnboundValueMap::GetAllocatedSize() const
```

AST · строки 47–52

```
49 Объявляет — const int32 ValueTypeSize = ValueTypeStruct != nullptr ? ValueTypeStruct->GetStructureSize() : 0;
50 Объявляет — const int32 ValueTypeAlignment = ValueTypeSize >= 16 ? 16 : 8;
51 Возвращает ContainerSize + Align(sizeof(FName) * MaxValues, ValueTypeAlignment) + (ValueTypeSize * MaxValues)
```

<a id="sym-337288"></a>

## UE::UAF::FUnboundValueMap::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 54 · function

```
FReallocFun UE::UAF::FUnboundValueMap::GetAllocator() const
```

AST · строки 54–57

```
56 Возвращает ReallocFun
```

<a id="sym-337289"></a>

## UE::UAF::FUnboundValueMap::MoveTo

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/UnboundValueMap.cpp, строка 59 · function

```
void UE::UAF::FUnboundValueMap::MoveTo(FUnboundValueMap & Other)
```

AST · строки 59–71

```
61 Если (!ensureMsgf(ValueTypeStruct == Other.GetValueType(), TEXT("Value types must match to allow moving")))
63   Завершает вызов без значения
66 Вызывает Swap(NumValues, Other.NumValues)
67 Вызывает Swap(MaxValues, Other.MaxValues)
68 Вызывает Swap(DataPtr, Other.DataPtr)
69 Вызывает Swap(ReallocFun, Other.ReallocFun)
70 Вызывает Swap(ContainerSize, Other.ContainerSize)
```

<a id="sym-337290"></a>

## UE::UAF::FValueBundle::FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 8 · function

```
UE::UAF::FValueBundle::FValueBundle(const FValueBundle & Other)
```

AST · строки 8–14

```
9 Инициализирует — : NamedSet(Other.NamedSet) , BoundMaps(Other.BoundMaps) , UnboundMaps(Other.UnboundMaps) , ValueSpace(Other.ValueSpace)
13 Пустое тело функции.
```

<a id="sym-337291"></a>

## UE::UAF::FValueBundle::FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 16 · function

```
UE::UAF::FValueBundle::FValueBundle(FValueBundle && Other)
```

AST · строки 16–23

```
17 Инициализирует — : NamedSet(MoveTemp(Other.NamedSet)) , BoundMaps(MoveTemp(Other.BoundMaps)) , UnboundMaps(MoveTemp(Other.UnboundMaps)) , ValueSpace(Other.ValueSpace) , ReallocFun(Other.ReallocFun)
22 Пустое тело функции.
```

<a id="sym-337292"></a>

## UE::UAF::FValueBundle::FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 25 · function

```
UE::UAF::FValueBundle::FValueBundle(const FAttributeNamedSetPtr & InNamedSet,FReallocFun InReallocFun)
```

AST · строки 25–32

```
26 Инициализирует — : NamedSet(InNamedSet) , BoundMaps(InNamedSet, InReallocFun) , UnboundMaps(InReallocFun) , ReallocFun(InReallocFun)
31 Вызывает check(InReallocFun != nullptr)
```

<a id="sym-337293"></a>

## UE::UAF::FValueBundle::~FValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 34 · function

```
UE::UAF::FValueBundle::~FValueBundle()
```

Передаёт управление Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Empty()
```

<a id="sym-337294"></a>

## UE::UAF::FValueBundle::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 39 · function

```
FValueBundle & UE::UAF::FValueBundle::operator =(const FValueBundle & Other)
```

Границы Ctags · строки 39–55

```
41 Если (this != &Other)
43   Вызывает checkf(ReallocFun != nullptr, TEXT("When we copy from another collection, we retain our original allocator"))
46   Вызывает Empty()
48   Записывает в NamedSet значение Other.NamedSet
49   Записывает в BoundMaps значение Other.BoundMaps
50   Записывает в UnboundMaps значение Other.UnboundMaps
51   Записывает в ValueSpace значение Other.ValueSpace
54 Возвращает *this
```

<a id="sym-337295"></a>

## UE::UAF::FValueBundle::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 57 · function

```
FValueBundle & UE::UAF::FValueBundle::operator =(FValueBundle && Other)
```

Границы Ctags · строки 57–73

```
59 Если (this != &Other)
61   Вызывает checkf(ReallocFun == Other.ReallocFun, TEXT("When we move from another collection, our allocators must match"))
64   Вызывает Empty()
66   Записывает в NamedSet значение MoveTemp(Other.NamedSet)
67   Записывает в BoundMaps значение MoveTemp(Other.BoundMaps)
68   Записывает в UnboundMaps значение MoveTemp(Other.UnboundMaps)
69   Записывает в ValueSpace значение Other.ValueSpace
72 Возвращает *this
```

<a id="sym-337296"></a>

## UE::UAF::FValueBundle::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 75 · function

```
bool UE::UAF::FValueBundle::IsEmpty() const
```

AST · строки 75–78

```
77 Возвращает BoundMaps.IsEmpty() && UnboundMaps.IsEmpty()
```

<a id="sym-337297"></a>

## UE::UAF::FValueBundle::GetNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 80 · function

```
const FAttributeNamedSetPtr & UE::UAF::FValueBundle::GetNamedSet() const
```

Границы Ctags · строки 80–83

```
82 Возвращает NamedSet
```

<a id="sym-337298"></a>

## UE::UAF::FValueBundle::GetValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 85 · function

```
FValueSpace UE::UAF::FValueBundle::GetValueSpace() const
```

AST · строки 85–88

```
87 Возвращает ValueSpace
```

<a id="sym-337299"></a>

## UE::UAF::FValueBundle::SetValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 90 · function

```
void UE::UAF::FValueBundle::SetValueSpace(FValueSpace InValueSpace)
```

Выполняет присваивание ValueSpace из InValueSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в ValueSpace значение InValueSpace
```

<a id="sym-337300"></a>

## UE::UAF::FValueBundle::InitWithValueSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 95 · function

```
void UE::UAF::FValueBundle::InitWithValueSpace(FValueSpace InValueSpace)
```

AST · строки 95–141

```
97 Если (!NamedSet)
100   Завершает вызов без значения
104 Вызывает Reset(NamedSet)
106 Объявляет — const bool bIsAdditive = InValueSpace.IsAdditive();
108 Объявляет — bool bIsInitialized = false;
109 Если (!bIsAdditive)
111   Объявляет — const EValueSpaceType SpaceType = InValueSpace.GetType();
112   Выбор ветви — switch (SpaceType)
114     Ветка EValueSpaceType::Local
116       Записывает в *this значение *NamedSet->GetDefaultAttributeValues()
117       Записывает в bIsInitialized значение true
118       Выходит из ближайшего цикла или switch — break;
119     Ветка EValueSpaceType::Component
121       Вызывает checkf(false, TEXT("Not yet supported"))
122       Выходит из ближайшего цикла или switch — break;
126 Если (!bIsInitialized)
128   Цикл — for (auto It = NamedSet->CreateTypedSetIterator(); It; ++It)
130     Объявляет — const FAttributeTypedSetPtr TypedSet = *It;
133     Объявляет — const FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo(TypedSet->GetType());
135     Объявляет — FBoundValueMap* Copy = BoundMaps.Add(MappingKey);
136     Вызывает Copy->FillWithIdentity(bIsAdditive)
140 Записывает в ValueSpace значение InValueSpace
```

<a id="sym-337301"></a>

## UE::UAF::FValueBundle::IsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 143 · function

```
bool UE::UAF::FValueBundle::IsAdditive() const
```

Возвращает результат ValueSpace.IsAdditive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает ValueSpace.IsAdditive()
```

<a id="sym-337302"></a>

## UE::UAF::FValueBundle::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 148 · function

```
void UE::UAF::FValueBundle::Reset(const FAttributeNamedSetPtr & InNamedSet)
```

AST · строки 148–155

```
150 Вызывает BoundMaps.Reset(InNamedSet)
151 Вызывает UnboundMaps.Reset()
153 Записывает в NamedSet значение InNamedSet
154 Записывает в ValueSpace значение FValueSpace()
```

<a id="sym-337303"></a>

## UE::UAF::FValueBundle::Empty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 157 · function

```
void UE::UAF::FValueBundle::Empty()
```

AST · строки 157–164

```
159 Вызывает BoundMaps.Empty()
160 Вызывает UnboundMaps.Empty()
162 Записывает в NamedSet значение nullptr
163 Записывает в ValueSpace значение FValueSpace()
```

<a id="sym-337304"></a>

## UE::UAF::FValueBundle::GetAllocator

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 166 · function

```
FReallocFun UE::UAF::FValueBundle::GetAllocator() const
```

AST · строки 166–169

```
168 Возвращает ReallocFun
```

<a id="sym-337305"></a>

## UE::UAF::FValueBundle::GetBoundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 171 · function

```
FBoundMapCollection & UE::UAF::FValueBundle::GetBoundValueMaps()
```

Границы Ctags · строки 171–174

```
173 Возвращает BoundMaps
```

<a id="sym-337306"></a>

## UE::UAF::FValueBundle::GetBoundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 176 · function

```
const FBoundMapCollection & UE::UAF::FValueBundle::GetBoundValueMaps() const
```

Границы Ctags · строки 176–179

```
178 Возвращает BoundMaps
```

<a id="sym-337307"></a>

## UE::UAF::FValueBundle::GetUnboundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 181 · function

```
FUnboundMapCollection & UE::UAF::FValueBundle::GetUnboundValueMaps()
```

Границы Ctags · строки 181–184

```
183 Возвращает UnboundMaps
```

<a id="sym-337308"></a>

## UE::UAF::FValueBundle::GetUnboundValueMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueBundle.cpp, строка 186 · function

```
const FUnboundMapCollection & UE::UAF::FValueBundle::GetUnboundValueMaps() const
```

Границы Ctags · строки 186–189

```
188 Возвращает UnboundMaps
```

<a id="sym-337309"></a>

## UE::UAF::FValueRuntimeRegistry::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 14 · function

```
void UE::UAF::FValueRuntimeRegistry::Init()
```

AST · строки 14–20

```
16 Если (Private::GValueRuntimeRegistry == nullptr)
18   Записывает в Private::GValueRuntimeRegistry значение new FValueRuntimeRegistry()
```

<a id="sym-337310"></a>

## UE::UAF::FValueRuntimeRegistry::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 22 · function

```
void UE::UAF::FValueRuntimeRegistry::Destroy()
```

AST · строки 22–29

```
24 Если (Private::GValueRuntimeRegistry != nullptr)
26   Операция — delete Private::GValueRuntimeRegistry
27   Записывает в Private::GValueRuntimeRegistry значение nullptr
```

<a id="sym-337311"></a>

## UE::UAF::FValueRuntimeRegistry::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 31 · function

```
FValueRuntimeRegistry & UE::UAF::FValueRuntimeRegistry::Get()
```

Границы Ctags · строки 31–35

```
33 Вызывает checkf(Private::GValueRuntimeRegistry != nullptr, TEXT("Attribute Runtime Registry is not instanced. It is only valid to access this while the UAF module is loaded."))
34 Возвращает *Private::GValueRuntimeRegistry
```

<a id="sym-337312"></a>

## UE::UAF::FValueRuntimeRegistry::FValueRuntimeRegistry

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 37 · prototype

```
UE::UAF::FValueRuntimeRegistry::FValueRuntimeRegistry()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337313"></a>

## UE::UAF::FValueRuntimeRegistry::ConstructBoundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 39 · function

```
FBoundValueMap * UE::UAF::FValueRuntimeRegistry::ConstructBoundValueMap(const FBoundValueMap::FConstructArgs & Args) const
```

AST · строки 39–49

```
41 Объявляет — FReadScopeLock Lock(BoundValueMapInitializerLock);
42 Если (const BoundValueMapConstructorFun* ConstructorFun = BoundValueMapInitializers.Find(Args.ValueType))
44   Возвращает (*ConstructorFun)(Args)
48 Возвращает nullptr
```

<a id="sym-337314"></a>

## UE::UAF::FValueRuntimeRegistry::ConstructUnboundValueMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 51 · function

```
FUnboundValueMap * UE::UAF::FValueRuntimeRegistry::ConstructUnboundValueMap(UScriptStruct * ValueType,FReallocFun ReallocFun) const
```

AST · строки 51–61

```
53 Объявляет — FReadScopeLock Lock(UnboundValueMapInitializerLock);
54 Если (const UnboundValueMapConstructorFun* ConstructorFun = UnboundValueMapInitializers.Find(ValueType))
56   Возвращает (*ConstructorFun)(ReallocFun)
60 Возвращает nullptr
```

<a id="sym-337315"></a>

## UE::UAF::FValueRuntimeRegistry::GetTransformerMap

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 63 · function

```
FValueTransformerMapPtr UE::UAF::FValueRuntimeRegistry::GetTransformerMap() const
```

AST · строки 63–67

```
65 Объявляет — FReadScopeLock Lock(TransformerMapLock);
66 Возвращает TransformerMap
```

<a id="sym-337316"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 69 · function

```
void UE::UAF::FValueRuntimeRegistry::RegisterBoundValueMapInitializer(UScriptStruct * ValueType,BoundValueMapConstructorFun Initializer)
```

AST · строки 69–73

```
71 Объявляет — FWriteScopeLock Lock(BoundValueMapInitializerLock);
72 Вызывает BoundValueMapInitializers.Add(ValueType, Initializer)
```

<a id="sym-337317"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 75 · function

```
void UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapInitializer(UScriptStruct * ValueType,UnboundValueMapConstructorFun Initializer)
```

AST · строки 75–79

```
77 Объявляет — FWriteScopeLock Lock(UnboundValueMapInitializerLock);
78 Вызывает UnboundValueMapInitializers.Add(ValueType, Initializer)
```

<a id="sym-337318"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterBouneValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 81 · function

```
bool UE::UAF::FValueRuntimeRegistry::RegisterBouneValueMapTransformer(FName TransformerName,UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

AST · строки 81–112

```
83 Объявляет — FWriteScopeLock Lock(TransformerMapLock);
87 Объявляет — FValueTransformerMapPtr MutableTransformerMap = TransformerMap;
88 Если (!MutableTransformerMap || MutableTransformerMap.GetSharedReferenceCount() != 2)
90   Записывает в MutableTransformerMap значение MakeShared<typename FValueTransformerMapPtr::ElementType>()
93 Объявляет — const uint32 TransformerNameHash = GetTypeHash(TransformerName);
94 Объявляет — FValueTransformerList* TransformerList = MutableTransformerMap->FindByHash(TransformerNameHash, TransformerName);
95 Если (TransformerList == nullptr)
97   Записывает в TransformerList значение &MutableTransformerMap->AddByHash(TransformerNameHash, TransformerName, FValueTransformerList(TransformerName))
100 Если (!TransformerList->AddBoundValueMapTransformer(ValueType, TransformerFunc))
103   Возвращает false
106 Если (TransformerMap != MutableTransformerMap)
108   Записывает в TransformerMap значение MutableTransformerMap
111 Возвращает true
```

<a id="sym-337319"></a>

## UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapTransformer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueRuntimeRegistry.cpp, строка 114 · function

```
bool UE::UAF::FValueRuntimeRegistry::RegisterUnboundValueMapTransformer(FName TransformerName,UScriptStruct * ValueType,FRawTransformerFunc TransformerFunc)
```

AST · строки 114–145

```
116 Объявляет — FWriteScopeLock Lock(TransformerMapLock);
120 Объявляет — FValueTransformerMapPtr MutableTransformerMap = TransformerMap;
121 Если (!MutableTransformerMap || MutableTransformerMap.GetSharedReferenceCount() != 2)
123   Записывает в MutableTransformerMap значение MakeShared<typename FValueTransformerMapPtr::ElementType>()
126 Объявляет — const uint32 TransformerNameHash = GetTypeHash(TransformerName);
127 Объявляет — FValueTransformerList* TransformerList = MutableTransformerMap->FindByHash(TransformerNameHash, TransformerName);
128 Если (TransformerList == nullptr)
130   Записывает в TransformerList значение &MutableTransformerMap->AddByHash(TransformerNameHash, TransformerName, FValueTransformerList(TransformerName))
133 Если (!TransformerList->AddUnboundValueMapTransformer(ValueType, TransformerFunc))
136   Возвращает false
139 Если (TransformerMap != MutableTransformerMap)
141   Записывает в TransformerMap значение MutableTransformerMap
144 Возвращает true
```

<a id="sym-337320"></a>

## UE::UAF::Private::ValueSpaceTypeToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueSpace.cpp, строка 9 · function

```
const TCHAR * UE::UAF::Private::ValueSpaceTypeToString(EValueSpaceType Type)
```

AST · строки 9–20

```
11 Выбор ветви — switch (Type)
13   Ветка default
14   Ветка EValueSpaceType::None
14     Возвращает TEXT("None")
15   Ветка EValueSpaceType::Local
15     Возвращает TEXT("Local")
16   Ветка EValueSpaceType::Component
16     Возвращает TEXT("Component")
17   Ветка EValueSpaceType::Mixed
17     Возвращает TEXT("Mixed")
18   Ветка EValueSpaceType::AI
18     Возвращает TEXT("AI")
```

<a id="sym-337321"></a>

## UE::UAF::Private::MixedSpaceFlagsToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueSpace.cpp, строка 22 · function

```
FString UE::UAF::Private::MixedSpaceFlagsToString(EMixedSpaceFlags Flags)
```

AST · строки 22–57

```
24 Объявляет — FString Result;
26 Если (EnumHasAnyFlags(Flags, EMixedSpaceFlags::MeshRotation))
28   Записывает в Result значение TEXT("MeshRotation")
31 Если (EnumHasAnyFlags(Flags, EMixedSpaceFlags::MeshScale))
33   Если (!Result.IsEmpty())
35     Обновляет Result операцией += с TEXT(" | ")
38   Обновляет Result операцией += с TEXT("MeshScale")
41 Если (EnumHasAnyFlags(Flags, EMixedSpaceFlags::RootRotation))
43   Если (!Result.IsEmpty())
45     Обновляет Result операцией += с TEXT(" | ")
48   Обновляет Result операцией += с TEXT("RootRotation")
51 Если (Result.IsEmpty())
53   Записывает в Result значение TEXT("None")
56 Возвращает Result
```

<a id="sym-337322"></a>

## UE::UAF::FValueSpace::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/ValueSpace.cpp, строка 60 · function

```
FString UE::UAF::FValueSpace::ToString() const
```

AST · строки 60–73

```
62 Объявляет — const TCHAR* IsAdditiveStr = IsAdditive() ? TEXT("Additive ") : TEXT("");
63 Объявляет — const TCHAR* ValueTypeStr = Private::ValueSpaceTypeToString(GetType());
65 Объявляет — FString Result = FString::Printf(TEXT("%s%s"), IsAdditiveStr, ValueTypeStr);
67 Если (GetType() == EValueSpaceType::Mixed)
69   Обновляет Result операцией += с FString::Printf(TEXT(" (%s)"), *Private::MixedSpaceFlagsToString(GetMixedSpaceFlags()))
72 Возвращает Result
```

<a id="sym-337323"></a>

## UE::UAF::ReadPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_ComponentOutput.cpp, строка 11 · function

```
void UE::UAF::ReadPose(USkeletalMeshComponent * InputComponent,FAnimNextGraphLODPose & OutPose)
```

AST · строки 11–81

```
13 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UAF_READ_SMC_Pose)
15 Объявляет — using namespace UE::UAF;
16 Объявляет — FTaskTagScope TaskTag(ETaskTag::EParallelGameThread);
18 Если (InputComponent == nullptr)
20   Вызывает UE_LOGF(LogAnimation, Warning, "Could not read from skeletal mesh component - No valid skeletal mesh component found.")
21   Вызывает OutPose.LODPose.SetRefPose()
22   Завершает вызов без значения
25 Объявляет — USkeletalMesh* SkeletalMesh = InputComponent->GetSkeletalMeshAsset();
26 Если (SkeletalMesh == nullptr)
28   Вызывает OutPose.LODPose.SetRefPose()
29   Завершает вызов без значения
32 Объявляет — FDataHandle RefPoseHandle = FDataRegistry::Get()->GetOrGenerateReferencePose(InputComponent);
33 Объявляет — const FReferencePose& RefPose = RefPoseHandle.GetRef<UE::UAF::FReferencePose>();
34 Вызывает OutPose.LODPose.PrepareForLOD(RefPose, InputComponent->GetPredictedLODLevel())
37 Объявляет — const bool bUseLocalSpaceTransforms = InputComponent->bEnableAnimation;
38 Объявляет — const TArrayView<const FBoneIndexType> LODBoneToMeshBone = OutPose.LODPose.GetLODBoneIndexToMeshBoneIndexMap();
39 Объявляет — const TArray<FBoneIndexType>& MeshBoneIndices = InputComponent->FillComponentSpaceTransformsRequiredBones;
40 Объявляет — const int32 NumBoneTransforms = MeshBoneIndices.Num();
41 Объявляет — const int32 NumPoseTransforms = OutPose.LODPose.LocalTransformsView.Num();
42 Вызывает ensure(NumBoneTransforms >= NumPoseTransforms)
44 Если (bUseLocalSpaceTransforms)
46   Объявляет — TArrayView<const FTransform> LocalSpaceTransforms = InputComponent->GetBoneSpaceTransformsView();
49   Записывает в OutPose.LODPose.LocalTransforms[0] значение LocalSpaceTransforms[0]
50   Цикл — for (int32 PoseBoneIdx = 1; PoseBoneIdx < NumPoseTransforms; ++PoseBoneIdx)
52     Объявляет — const FBoneIndexType MeshIndex = LODBoneToMeshBone[PoseBoneIdx];
53     Объявляет — const int32 ComponentBoneIndex = MeshBoneIndices.IndexOfByKey(MeshIndex);
54     Если (ComponentBoneIndex != INDEX_NONE)
56       Записывает в OutPose.LODPose.LocalTransforms[PoseBoneIdx] значение LocalSpaceTransforms[MeshIndex]
60 Иначе
62   Объявляет — const TArray<FTransform>& ComponentSpaceTransforms = InputComponent->GetComponentSpaceTransforms();
65   Записывает в OutPose.LODPose.LocalTransforms[0] значение ComponentSpaceTransforms[0]
66   Объявляет — const TArrayView<const FBoneIndexType> MeshBoneToParentMapping = RefPose.GetMeshBoneIndexToParentMeshBoneIndexMap();
67   Цикл — for (int32 PoseBoneIdx = 1; PoseBoneIdx < NumPoseTransforms; ++PoseBoneIdx)
69     Объявляет — const FBoneIndexType MeshIndex = LODBoneToMeshBone[PoseBoneIdx];
70     Объявляет — const int32 ComponentBoneIndex = MeshBoneIndices.IndexOfByKey(MeshIndex);
71     Если (ComponentBoneIndex != INDEX_NONE)
73       Объявляет — const int32 ParentIndex = MeshBoneToParentMapping[MeshIndex];
74       Объявляет — const FTransform& ParentTransform = ComponentSpaceTransforms[ParentIndex];
75       Объявляет — const FTransform& ChildTransform = ComponentSpaceTransforms[MeshIndex];
77       Записывает в OutPose.LODPose.LocalTransforms[PoseBoneIdx] значение ChildTransform.GetRelativeTransform(ParentTransform)
```

<a id="sym-337324"></a>

## UE::UAF::FVirtualValueBundle_ComponentOutput::GetLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_ComponentOutput.cpp, строка 83 · function

```
const FAnimNextGraphLODPose * UE::UAF::FVirtualValueBundle_ComponentOutput::GetLODPose() const
```

AST · строки 83–88

```
85 Вызывает ReadPose(WeakSMC.Get(), CachedPose)
87 Возвращает &CachedPose
```

<a id="sym-337325"></a>

## UE::UAF::FVirtualValueBundle_ComponentOutput::GetValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_ComponentOutput.cpp, строка 90 · function

```
const FValueBundleHeap * UE::UAF::FVirtualValueBundle_ComponentOutput::GetValueBundle() const
```

AST · строки 90–96

```
92 Вызывает ReadPose(WeakSMC.Get(), CachedPose)
95 Возвращает &CachedValueBundle
```

<a id="sym-337326"></a>

## UE::UAF::FVirtualValueBundle_ComponentOutput::FVirtualValueBundle_ComponentOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_ComponentOutput.h, строка 20 · function

```
UE::UAF::FVirtualValueBundle_ComponentOutput::FVirtualValueBundle_ComponentOutput(TWeakObjectPtr<USkeletalMeshComponent> InWeakSMC)
```

AST · строки 20–22

```
21 Инициализирует — : WeakSMC(InWeakSMC)
22 Пустое тело функции.
```

<a id="sym-337327"></a>

## UE::UAF::FVirtualValueBundle_ComponentOutput::GetLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_ComponentOutput.h, строка 26 · prototype

```
const FAnimNextGraphLODPose * UE::UAF::FVirtualValueBundle_ComponentOutput::GetLODPose() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337324)

Комментарий исходника

```
IVirtualValueBundle interface
```

<a id="sym-337328"></a>

## UE::UAF::FVirtualValueBundle_ComponentOutput::GetValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_ComponentOutput.h, строка 27 · prototype

```
const FValueBundleHeap * UE::UAF::FVirtualValueBundle_ComponentOutput::GetValueBundle() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337325)

<a id="sym-337329"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::GetLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.cpp, строка 10 · function

```
const FAnimNextGraphLODPose * UE::UAF::FVirtualValueBundle_SystemOutput::GetLODPose() const
```

AST · строки 10–15

```
12 Вызывает ReadSystemOutput()
14 Возвращает &CachedPose
```

<a id="sym-337330"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::GetValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.cpp, строка 17 · function

```
const FValueBundleHeap * UE::UAF::FVirtualValueBundle_SystemOutput::GetValueBundle() const
```

AST · строки 17–23

```
19 Вызывает ReadSystemOutput()
22 Возвращает &CachedValueBundle
```

<a id="sym-337331"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.cpp, строка 25 · function

```
void UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput() const
```

AST · строки 25–39

```
28 Объявляет — auto PoseReader = [this](uint32 InSerialNumber, const FAnimNextGraphLODPose& InPose, const FAnimNextGraphReferencePose& InRefPose) { SerialNumber = InSerialNumber; CachedPose = InPose; };
34 Вызывает SystemReference.ReadComponent<FUAFSystemOutputComponent>([this, &PoseReader](TConstStructView<FUAFSystemOutputComponent> InStructView) { const FUAFSystemOutputComponent& SystemOutputComponent = InStructView.Get<FUAFSystemOutputComponent>(); SystemOutputComponent.ReadOutput(SerialNumber, PoseReader); })
```

<a id="sym-337332"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput::__anon37684bbd0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.cpp, строка 29 · function

```
UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput::__anon37684bbd0102(uint32 InSerialNumber, const FAnimNextGraphLODPose& InPose, const FAnimNextGraphReferencePose& InRefPose)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [this]
30 Записывает в SerialNumber значение InSerialNumber
31 Записывает в CachedPose значение InPose
```

<a id="sym-337333"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput::__anon37684bbd0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.cpp, строка 35 · function

```
UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput::__anon37684bbd0202(TConstStructView<FUAFSystemOutputComponent> InStructView)
```

Лямбда AST · строки 35–38

```
34 Захват лямбды — [this, &PoseReader]
36 Объявляет — const FUAFSystemOutputComponent& SystemOutputComponent = InStructView.Get<FUAFSystemOutputComponent>();
37 Вызывает SystemOutputComponent.ReadOutput(SerialNumber, PoseReader)
```

<a id="sym-337334"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::FVirtualValueBundle_SystemOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.h, строка 17 · function

```
UE::UAF::FVirtualValueBundle_SystemOutput::FVirtualValueBundle_SystemOutput(const FUAFWeakSystemReference & InSystemReference)
```

AST · строки 17–19

```
18 Инициализирует — : SystemReference(InSystemReference)
19 Пустое тело функции.
```

<a id="sym-337335"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::GetLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.h, строка 23 · prototype

```
const FAnimNextGraphLODPose * UE::UAF::FVirtualValueBundle_SystemOutput::GetLODPose() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337329)

Комментарий исходника

```
IVirtualValueBundle interface
```

<a id="sym-337336"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::GetValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.h, строка 24 · prototype

```
const FValueBundleHeap * UE::UAF::FVirtualValueBundle_SystemOutput::GetValueBundle() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337330)

<a id="sym-337337"></a>

## UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/ValueRuntime/VirtualValueBundle_SystemOutput.h, строка 27 · prototype

```
void UE::UAF::FVirtualValueBundle_SystemOutput::ReadSystemOutput() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337331)

Комментарий исходника

```
Read the output value bundle of the system
```

<a id="sym-337338"></a>

## FUAFAssetInstance::InitializeVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 18 · function

```
void FUAFAssetInstance::InitializeVariables(const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

Передаёт управление Variables.Initialize с аргументами *this, InOverrides. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Variables.Initialize(*this, InOverrides)
```

<a id="sym-337339"></a>

## FUAFAssetInstance::MigrateVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 24 · function

```
void FUAFAssetInstance::MigrateVariables()
```

Передаёт управление Variables.Migrate с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Variables.Migrate(*this)
```

<a id="sym-337340"></a>

## FUAFAssetInstance::CopyDefaultComponents

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 30 · function

```
void FUAFAssetInstance::CopyDefaultComponents()
```

AST · строки 30–33

```
32 Записывает в Components значение GetAsset<UUAFRigVMAsset>()->Components
```

<a id="sym-337341"></a>

## FUAFAssetInstance::BindDefaultComponents

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 35 · function

```
void FUAFAssetInstance::BindDefaultComponents()
```

AST · строки 35–43

```
37 Перебор — for (TInstancedStruct<FUAFAssetInstanceComponent>& InstancedStruct : Components)
39   Объявляет — FUAFAssetInstanceComponent& Component = InstancedStruct.GetMutable<FUAFAssetInstanceComponent>();
40   Записывает в Component.Instance значение this
41   Вызывает Component.OnBindToInstance()
```

<a id="sym-337342"></a>

## FUAFAssetInstance::ReleaseComponents

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 45 · function

```
void FUAFAssetInstance::ReleaseComponents()
```

Передаёт управление Components.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Components.Empty()
```

<a id="sym-337343"></a>

## FUAFAssetInstance::ExecuteParameterlessFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 50 · function

```
bool FUAFAssetInstance::ExecuteParameterlessFunction(const FAnimNextFunctionReference & InFunction,void * OutReturnValue,int32 ReturnValueSize)
```

AST · строки 50–96

```
55 Объявляет — const UObject* FunctionOwnerAsset = InFunction.GetObject();
56 Объявляет — FUAFAssetInstance* TargetInstance = this;
57 Если (FunctionOwnerAsset)
59   Цикл с условием — while (TargetInstance && TargetInstance->GetAsset<UUAFRigVMAsset>() != FunctionOwnerAsset)
61     Записывает в TargetInstance значение TargetInstance->GetHost()
64 Если (!TargetInstance)
66   Возвращает false
69 Объявляет — FUAFRigVMComponent* Component = TargetInstance->TryGetComponent<FUAFRigVMComponent>();
70 Если (!Component)
72   Возвращает false
75 Объявляет — UUAFRigVMAsset* TargetAsset = const_cast<UUAFRigVMAsset*>(TargetInstance->GetAsset<UUAFRigVMAsset>());
76 Если (!TargetAsset)
78   Возвращает false
82 Объявляет — UE::UAF::FFunctionHandle Handle = TargetAsset->GetFunctionHandle(InFunction.GetFunctionGuid());
83 Ветка препроцессора — #if WITH_EDITORONLY_DATA
84   Если (!Handle.IsValid())
86     Записывает в Handle значение TargetAsset->GetFunctionHandle(InFunction.GetEventName())
89 Если (!Handle.IsValid())
91   Возвращает false
94 Возвращает TargetAsset->ExecuteParameterlessFunction( Handle, Component->GetExtendedExecuteContext(), OutReturnValue, ReturnValueSize)
```

<a id="sym-337344"></a>

## FUAFAssetInstance::FUAFAssetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 100 · function

```
FUAFAssetInstance::FUAFAssetInstance(UScriptStruct * InScriptStruct)
```

AST · строки 100–107

```
101 Инициализирует — : ScriptStruct(InScriptStruct)
103 Вызывает check(ScriptStruct != nullptr)
104 Ветка препроцессора — #if UAF_TRACE_ENABLED
105   Записывает в UniqueId значение FObjectTrace::AllocateInstanceId()
```

<a id="sym-337345"></a>

## FUAFAssetInstance::LayoutMatches

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 110 · function

```
bool FUAFAssetInstance::LayoutMatches(const FInstancedPropertyBag & InPropertyBag) const
```

AST · строки 110–156

```
112 Объявляет — const UPropertyBag* PropertyBagStruct = InPropertyBag.GetPropertyBagStruct();
113 Если (PropertyBagStruct == nullptr)
115   Возвращает Variables.NumInternalVariables == 0
118 Если (Variables.NumInternalVariables != InPropertyBag.GetNumPropertiesInBag())
120   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Number of internal variables does not match number of properties in PropertyBag.")
121   Возвращает false
124 Объявляет — bool bMatches = true;
125 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBagStruct->GetPropertyDescs();
126 Вызывает Variables.ForEachVariable([&Descs, &bMatches](FName InName, const FAnimNextParamType& InType, int32 InVariableIndex) { if (!Descs.IsValidIndex(InVariableIndex)) { UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Variable Index %d is not a valid index into the PropertyBag's description.", InVariableIndex); bMatches = false; return false; } const FPropertyBagPropertyDesc& Desc = Descs[InVariableIndex]; if (Desc.Name != InName) { UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Variable name [%ls] does not match the PropertyBag's entry name [%ls].", *InName.ToString(), *Desc.Name.ToString()); bMatches = false; return false; } if (Desc.ValueType != InType.GetValueType() || Desc.ContainerTypes.GetFirstContainerType() != InType.GetContainerType() || Desc.ValueTypeObject != InType.GetValueTypeObject()) { UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Variable type does not match the type of the PropertyBag's entry."); bMatches = false; return false; } return true; })
155 Возвращает bMatches
```

<a id="sym-337346"></a>

## FUAFAssetInstance::LayoutMatches::__anonb172b8000102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 127 · function

```
FUAFAssetInstance::LayoutMatches::__anonb172b8000102(FName InName, const FAnimNextParamType& InType, int32 InVariableIndex)
```

Лямбда AST · строки 127–153

```
126 Захват лямбды — [&Descs, &bMatches]
128 Если (!Descs.IsValidIndex(InVariableIndex))
130   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Variable Index %d is not a valid index into the PropertyBag's description.", InVariableIndex)
131   Записывает в bMatches значение false
132   Возвращает false
135 Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[InVariableIndex];
136 Если (Desc.Name != InName)
138   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Variable name [%ls] does not match the PropertyBag's entry name [%ls].", *InName.ToString(), *Desc.Name.ToString())
139   Записывает в bMatches значение false
140   Возвращает false
143 Если (Desc.ValueType != InType.GetValueType() || Desc.ContainerTypes.GetFirstContainerType() != InType.GetContainerType() || Desc.ValueTypeObject != InType.GetValueTypeObject())
147   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFAssetInstance::LayoutMatches: Variable type does not match the type of the PropertyBag's entry.")
148   Записывает в bMatches значение false
149   Возвращает false
152 Возвращает true
```

<a id="sym-337347"></a>

## FUAFAssetInstance::TryGetComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 159 · function

```
FUAFAssetInstanceComponent * FUAFAssetInstance::TryGetComponent(const UScriptStruct * InStruct)
```

AST · строки 159–172

```
161 Вызывает checkf(InStruct->IsChildOf<FUAFAssetInstanceComponent>(), TEXT("ComponentType type must derive from FUAFAssetInstanceComponent"))
163 Перебор — for (TInstancedStruct<FUAFAssetInstanceComponent>& Component : Components)
165   Если (Component.GetScriptStruct()->IsChildOf(InStruct))
167     Возвращает Component.GetMutablePtr<FUAFAssetInstanceComponent>()
171 Возвращает nullptr
```

<a id="sym-337348"></a>

## FUAFAssetInstance::GetRootInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAFAssetInstance.cpp, строка 174 · function

```
FAnimNextModuleInstance * FUAFAssetInstance::GetRootInstance()
```

AST · строки 174–185

```
176 Цикл — for (FUAFAssetInstance* CurrentHost = this; CurrentHost != nullptr; CurrentHost = CurrentHost->HostInstance.Pin().Get())
178   Если (!CurrentHost->HostInstance.IsValid())
180     Возвращает CurrentHost->AsPtr<FAnimNextModuleInstance>()
184 Возвращает nullptr
```

<a id="sym-337349"></a>

## REGISTER_ASSETDEPENDENCY_GATHERER

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextSharedVariables.cpp, строка 10 · prototype

```
REGISTER_ASSETDEPENDENCY_GATHERER(FExternalAssetDependencyGatherer,UUAFSharedVariables)
```

[Одноимённые определения макроса](macros.md#macro-1716)

<a id="sym-337350"></a>

## UUAFSharedVariables::UUAFSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextSharedVariables.cpp, строка 13 · function

```
UUAFSharedVariables::UUAFSharedVariables(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает ExtendedExecuteContext.SetContextPublicDataStruct(FAnimNextExecuteContext::StaticStruct())
```

<a id="sym-337351"></a>

## FAnimNextVariableOverridesCollection::AddStructReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableOverridesCollection.cpp, строка 9 · function

```
void FAnimNextVariableOverridesCollection::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 9–36

```
11 Объявляет — using namespace UE::UAF;
13 Если (TSharedPtr<FVariableOverridesCollection> PinnedCollection = Collection.Pin())
15   Перебор — for (FVariableOverrides& Overrides : PinnedCollection->Collection)
17     Выбор ветви — switch(Overrides.AssetOrStructData.GetIndex())
19       Ветка FVariableOverrides::FAssetOrStructType::IndexOfType<FVariableOverrides::FAssetType>()
20         Вызывает Collector.AddReferencedObject(Overrides.AssetOrStructData.Get<FVariableOverrides::FAssetType>())
21         Выходит из ближайшего цикла или switch — break;
22       Ветка FVariableOverrides::FAssetOrStructType::IndexOfType<FVariableOverrides::FStructType>()
23         Вызывает Collector.AddReferencedObject(Overrides.AssetOrStructData.Get<FVariableOverrides::FStructType>())
24         Выходит из ближайшего цикла или switch — break;
25       Ветка default
26         Вызывает checkNoEntry()
27         Выходит из ближайшего цикла или switch — break;
30     Перебор — for (FVariableOverrides::FOverride& Override : Overrides.Overrides)
32       Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextParamType::StaticStruct(), &Override.Type)
```

<a id="sym-337352"></a>

## FAnimNextVariableReference::FromProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 16 · function

```
FAnimNextVariableReference FAnimNextVariableReference::FromProperty(const FProperty * InProperty,const UScriptStruct * InStruct)
```

AST · строки 16–32

```
18 Вызывает check(InProperty && InStruct)
19 Объявляет — const FName Name = InProperty->GetFName();
20 Вызывает check(Name != NAME_None)
21 Объявляет — FGuid Guid;
22 Ветка препроцессора — #if WITH_EDITOR
23   Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(Name), TEXT("Attempting to create variable reference using a variable name indicative of a programmatic variable %s"), *Name.ToString())
24   Записывает в Guid значение UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(Name, InStruct)
25   Если (!Guid.IsValid())
27     Вызывает UE_LOGF(LogAnimation, Warning, "Unable to retrieve Variable Guid while attempting to construct FAnimNextVariableReference for %ls in %ls, variable might not exist on struct.", *Name.ToString(), *InStruct->GetPathName())
31 Возвращает FAnimNextVariableReference(Name, Guid, InStruct)
```

<a id="sym-337353"></a>

## FAnimNextVariableReference::FromName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 34 · function

```
FAnimNextVariableReference FAnimNextVariableReference::FromName(FName InName,const UObject * InObject)
```

AST · строки 34–49

```
36 Вызывает check(InObject && InName != NAME_None)
37 Объявляет — FGuid Guid;
38 Ветка препроцессора — #if WITH_EDITOR
39   Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(InName), TEXT("Attempting to create variable reference using a variable name indicative of a programmatic variable %s"), *InName.ToString())
41   Записывает в Guid значение UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(InName, InObject)
42   Если (!Guid.IsValid())
44     Вызывает UE_LOGF(LogAnimation, Warning, "Unable to retrieve Variable Guid while attempting to construct FAnimNextVariableReference for %ls in %ls, variable might not exist on object.", *InName.ToString(), *InObject->GetPathName())
48 Возвращает FAnimNextVariableReference(InName, Guid, InObject)
```

<a id="sym-337354"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 51 · function

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName,FGuid InGuid,const UObject * InObject)
```

AST · строки 51–66

```
52 Инициализирует — : Name(InName) , Object(InObject) #if WITH_EDITORONLY_DATA , CachedGuid(InGuid)
58 Вызывает check(InObject != nullptr)
60 Ветка препроцессора — #if WITH_EDITORONLY_DATA
61   Вызывает check(Name != NAME_None || InGuid.IsValid())
62   Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(Name), TEXT("Attempting to create variable reference using a variable name indicative of a programmatic variable %s"), *Name.ToString())
63   Ветка препроцессора — #else
64     Вызывает check(Name != NAME_None)
```

<a id="sym-337355"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 68 · function

```
FAnimNextVariableReference::FAnimNextVariableReference(const FAnimNextSoftVariableReference & InSoftReference)
```

AST · строки 68–85

```
69 Инициализирует — : Name(InSoftReference.GetName()) , Object(InSoftReference.GetSoftObjectPath().TryLoad())
72 Вызывает check(Object == nullptr || Object->IsA<UUAFRigVMAsset>() || Object->IsA<UScriptStruct>() || Object->Implements<URigVMRuntimeAssetInterface>())
74 Ветка препроцессора — #if WITH_EDITOR
75   Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(Name), TEXT("Attempting to create variable reference using a variable name indicative of a programmatic variable %s"), *Name.ToString())
76   Если (Object != nullptr)
78     Записывает в CachedGuid значение UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(Name, Object)
79     Если (!CachedGuid.IsValid() && !InSoftReference.HasType())
81       Вызывает UE_LOGF(LogAnimation, Warning, "Unable to retrieve Variable Guid while attempting to construct FAnimNextVariableReference for %ls in %ls, variable might not exist on object.", *Name.ToString(), *Object->GetPathName())
```

<a id="sym-337356"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 87 · function

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName,const UUAFRigVMAsset * InAsset)
```

AST · строки 87–93

```
88 Инициализирует — : Name(InName) , Object(InAsset)
91 Вызывает check(InAsset != nullptr)
92 Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(Name), TEXT("Attempting to create variable reference using a variable name indicative of a programmatic variable %s"), *Name.ToString())
```

<a id="sym-337357"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 95 · function

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName,const UScriptStruct * InStruct)
```

AST · строки 95–101

```
96 Инициализирует — : Name(InName) , Object(InStruct)
99 Вызывает check(InStruct != nullptr)
100 Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(Name), TEXT("Attempting to create variable reference using a variable name indicative of a programmatic variable %s"), *Name.ToString())
```

<a id="sym-337358"></a>

## FAnimNextVariableReference::FromNameAndGuid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 104 · function

```
FAnimNextVariableReference FAnimNextVariableReference::FromNameAndGuid(FName InName,FGuid InGuid,const UObject * InObject)
```

AST · строки 104–108

```
106 Вызывает check(InObject && InName != NAME_None && InGuid.IsValid())
107 Возвращает FAnimNextVariableReference(InName, InGuid, InObject)
```

<a id="sym-337359"></a>

## FAnimNextVariableReference::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 110 · function

```
bool FAnimNextVariableReference::Serialize(FArchive & Ar)
```

AST · строки 110–114

```
112 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
113 Возвращает false
```

<a id="sym-337360"></a>

## FAnimNextVariableReference::PostSerialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 116 · function

```
void FAnimNextVariableReference::PostSerialize(const FArchive & Ar)
```

AST · строки 116–138

```
118 Если (Ar.IsLoading())
120   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFVariableReferenceGUID)
122     Если (Object)
124       Объявляет — const FGuid Guid = UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get().GetVariableGuidByName(Name, Object);
125       Если (!Guid.IsValid())
127         Вызывает UE_LOGF(LogAnimation, Warning, "Could not find variable %ls in %ls referenced by %ls, invalidating reference", *Name.ToString(), *Object->GetPathName(), *Ar.GetArchiveState().GetArchiveName())
130       Записывает в CachedGuid значение Guid
133   Иначе
133     Если (Name != NAME_None)
135       Вызывает ValidateVariableNameAndGuid(Name, CachedGuid, Object, Ar.GetArchiveState().GetArchiveName())
```

<a id="sym-337361"></a>

## FAnimNextVariableReference::ValidateVariableNameAndGuid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 140 · function

```
void FAnimNextVariableReference::ValidateVariableNameAndGuid(FName & InOutName,FGuid & InOutGuid,const UObject * InSourceObject,const FString & OwnerName)
```

AST · строки 140–187

```
142 Если (InSourceObject)
144   Объявляет — const FName CachedName = InOutName;
145   Объявляет — const FGuid CachedGuid = InOutGuid;
147   Объявляет — UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule& UncookedModule = UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get();
148   Объявляет — const FName FoundName = UncookedModule.GetVariableNameByGuid(InOutGuid, InSourceObject);
149   Если (FoundName == NAME_None)
151     Объявляет — const FGuid FoundGuid = UncookedModule.GetVariableGuidByName(InOutName, InSourceObject);
152     Если (FoundGuid.IsValid())
154       Записывает в InOutGuid значение FoundGuid
156       Объявляет — const FName RedirectedName = UncookedModule.GetVariableNameByGuid(InOutGuid, InSourceObject);
157       Если (RedirectedName != InOutName)
159         Записывает в InOutName значение RedirectedName
162       Вызывает UE_LOGF(LogAnimation, Warning, "Out-of-date variable reference to %ls [%ls] (now %ls [%ls]) from %ls please re-save %ls", *CachedName.ToString(), *CachedGuid.ToString(), *InOutName.ToString(), *InOutGuid.ToString(), *InSourceObject->GetPathName(), *OwnerName)
164     Иначе
167       Записывает в InOutName значение NAME_None
168       Вызывает InOutGuid.Invalidate()
170       Вызывает UE_LOGF(LogAnimation, Warning, "Could not find variable %ls in %ls referenced by %ls, invalidating (soft)reference", *InOutName.ToString(), *InSourceObject->GetPathName(), *OwnerName)
173   Иначе
173     Если (FoundName != InOutName)
175       Записывает в InOutName значение FoundName
176       Вызывает UE_LOGF(LogAnimation, Warning, "Out-of-date variable reference to %ls [%ls] (now %ls [%ls]) from %ls please re-save %ls", *CachedName.ToString(), *CachedGuid.ToString(), *FoundName.ToString(), *InOutGuid.ToString(), *InSourceObject->GetPathName(), *OwnerName)
180 Иначе
180   Если (InOutName != NAME_None)
182     Вызывает UE_LOGF(LogAnimation, Warning, "Could not find variable %ls referenced by %ls as source object does not exist, invalidating reference", *InOutName.ToString(), *OwnerName)
184     Записывает в InOutName значение NAME_None
185     Вызывает InOutGuid.Invalidate()
```

<a id="sym-337362"></a>

## FAnimNextVariableReference::Identical

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 190 · function

```
bool FAnimNextVariableReference::Identical(const FAnimNextVariableReference * Other,uint32 PortFlags) const
```

AST · строки 190–193

```
192 Возвращает Other != nullptr && (Name == Other->Name && Object == Other->Object)
```

<a id="sym-337363"></a>

## FAnimNextVariableReference::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 195 · function

```
bool FAnimNextVariableReference::IsValid() const
```

AST · строки 195–204

```
198 Если (Object == nullptr)
200   Возвращает !Name.IsNone()
203 Возвращает ResolveProperty() != nullptr
```

<a id="sym-337364"></a>

## FAnimNextVariableReference::ResolveProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/AnimNextVariableReference.cpp, строка 206 · function

```
const FProperty * FAnimNextVariableReference::ResolveProperty() const
```

AST · строки 206–233

```
208 Если (CachedProperty.IsPathToFieldEmpty() || CachedProperty.IsStale())
210   Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(Object))
212     Если (const FPropertyBagPropertyDesc* NameDesc = Asset->GetVariableDefaults().FindPropertyDescByName(Name))
214       Записывает в CachedProperty значение NameDesc->CachedProperty
217   Иначе
217     Если (const UScriptStruct* Struct = Cast<UScriptStruct>(Object))
219       Если (const FProperty* FoundProperty = Struct->FindPropertyByName(Name))
221         Записывает в CachedProperty значение FoundProperty
224     Иначе
224       Если (const IRigVMRuntimeAssetInterface* RigVMAsset = Cast<IRigVMRuntimeAssetInterface>(Object))
226         Если (const FProperty* FoundProperty = RigVMAsset->FindGeneratedPropertyByName(Name))
228           Записывает в CachedProperty значение FoundProperty
232 Возвращает CachedProperty.Get()
```

<a id="sym-337365"></a>

## FRigUnit_CopyModuleProxyVariables_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_CopyModuleProxyVariables.cpp, строка 8 · function

```
FRigUnit_CopyModuleProxyVariables_Execute()
```

AST · строки 8–12

```
10 Объявляет — const FAnimNextModuleContextData& ContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
11 Вызывает ContextData.GetModuleInstance().CopyProxyVariables()
```

<a id="sym-337366"></a>

## FRigUnit_OverrideVariables_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 26 · function

```
FRigUnit_OverrideVariables_Execute()
```

AST · строки 26–53

```
29 Если (!WorkData.Collection.IsValid())
31   Записывает в WorkData.Collection значение MakeShared<UE::UAF::FVariableOverridesCollection>()
33   Объявляет — FAnimNextModuleInstance& ModuleInstance = ExecuteContext.GetContextData<FAnimNextModuleContextData>().GetModuleInstance();
34   Объявляет — TArray<UE::UAF::FVariableOverrides> VariableOverrides;
35   Перебор — for (const FRigVMTraitScope& TraitScope : ExecuteContext.GetTraits())
37     Объявляет — const FRigVMTrait_OverrideVariables* OverrideTrait = TraitScope.GetTrait<FRigVMTrait_OverrideVariables>();
38     Если (OverrideTrait == nullptr)
40       Переходит к следующей итерации — continue;
43     Вызывает OverrideTrait->GenerateOverrides(TraitScope, VariableOverrides)
46   Если (VariableOverrides.Num() > 0)
48     Записывает в WorkData.Collection->Collection значение VariableOverrides
51   Записывает в Overrides.Collection значение WorkData.Collection
```

<a id="sym-337367"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 56 · function

```
TArray<FRigVMUserWorkflow> FRigUnit_OverrideVariables::GetSupportedWorkflows(const UObject * InSubject) const
```

AST · строки 56–291

```
58 Объявляет — TArray<FRigVMUserWorkflow> Workflows = Super::GetSupportedWorkflows(InSubject);
60 Ветка препроцессора — #if WITH_EDITOR
61   Вызывает Workflows.Emplace( TEXT("Add"), TEXT("Adds an override for a shared variables asset or struct"), ERigVMUserWorkflowType::NodeContextButton, FRigVMPerformUserWorkflowDelegate::CreateLambda([](const URigVMUserWorkflowOptions* InOptions, UObject* InController) { URigVMController* Controller = CastChecked<URigVMController>(InController); if (Controller == nullptr) { return false; } URigVMNode* Node = InOptions->GetSubject<URigVMNode>(); if (Node == nullptr) { return false; } static const FName MenuName = "AnimNextVariableOverridesAddMenu"; if (!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); Menu->AddDynamicSection("DependencyTraits", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("DependencyTraits"); Section.AddSubMenu( "AddAssetOverrides", LOCTEXT("AddAssetOverrideSubMenuTitle", "Asset Override"), LOCTEXT("AddAssetOverrideSubMenuTooltip", "Add set of overrides for an asset"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>(); if (ContextObject == nullptr) { return; } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName()); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([Controller = ContextObject->Controller, Node = ContextObject->Node](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); FRigVMTrait_OverrideVariablesForAsset Trait; Trait.Asset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (const UPropertyBag* PropertyBag = VariableDefaults.GetPropertyBagStruct()) { const void* ContainerPtr = VariableDefaults.GetValue().GetMemory(); for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs()) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { const void* ValuePtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Desc.CachedProperty->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Desc.CachedProperty->GetFName(), FAnimNextParamType::FromPropertyBagPropertyDesc(Desc), PropertyDefaultValue); } } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForAsset::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForAsset::StaticStruct(), Asset->GetFName(), TraitDefaultValue); } }); FToolMenuSection& Section = InSubMenu->AddSection("AssetPicker"); Section.AddEntry( FToolMenuEntry::InitWidget( "AssetPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, true)); })); Section.AddSubMenu( "AddStructOverrides", LOCTEXT("AddStructOverrideSubMenuTitle", "Struct Override"), LOCTEXT("AddStructOverrideSubMenuTooltip", "Add set of overrides for a struct"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>(); if (ContextObject == nullptr) { return; } auto OnStructPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); FRigVMTrait_OverrideVariablesForStruct Trait; Trait.Struct = InStruct; FInstancedStruct Instance(InStruct); const void* ContainerPtr = Instance.GetMemory(); for (TFieldIterator<FProperty> It(InStruct); It; ++It) { const FProperty* Property = *It; const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Property->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Property->GetFName(), FAnimNextParamType::FromProperty(Property), PropertyDefaultValue); } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForStruct::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForStruct::StaticStruct(), InStruct->GetFName(), TraitDefaultValue); }; class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->IsA<UUserDefinedStruct>()) { return false; } if (!InStruct->HasMetaData(TEXT("BlueprintType")) && InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->HasMetaData(FBlueprintTags::BlueprintType); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }; FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions InitOptions; InitOptions.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; InitOptions.StructFilter = MakeShared<FStructFilter>(); FToolMenuSection& Section = InSubMenu->AddSection("StructPicker"); Section.AddEntry( FToolMenuEntry::InitWidget( "StructPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnStructPicked)) ], FText::GetEmpty(), true, false, true)); })); })); } UAnimNextOverrideVariablesMenuContext* ContextObject = NewObject<UAnimNextOverrideVariablesMenuContext>(); ContextObject->Controller = Controller; ContextObject->Node = Node; FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ContextObject)), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); return true; }), URigVMUserWorkflowOptions::StaticClass())
253   Вызывает Workflows.Emplace( TEXT("Remove Override"), TEXT("Removes this set of overriden variables"), ERigVMUserWorkflowType::PinContext, FRigVMPerformUserWorkflowDelegate::CreateLambda([](const URigVMUserWorkflowOptions* InOptions, UObject* InController) { URigVMController* Controller = CastChecked<URigVMController>(InController); if (Controller == nullptr) { return false; } URigVMPin* Pin = InOptions->GetSubject<URigVMPin>(); if (Pin == nullptr) { return false; } if (!Pin->IsTraitPin() || Pin->GetTraitScriptStruct() == nullptr || !Pin->GetTraitScriptStruct()->IsChildOf(FRigVMTrait_OverrideVariables::StaticStruct())) { return false; } URigVMPin* TraitPin = Pin->GetNode()->FindTrait(Pin); if (TraitPin == nullptr) { return false; } FScopedTransaction Transaction(LOCTEXT("RemoveOverridenVariablesTransaction", "Remove overriden variables")); Controller->RemoveTrait(Pin->GetNode(), TraitPin->GetFName()); return true; }), URigVMUserWorkflowOptions::StaticClass())
290 Возвращает Workflows
```

<a id="sym-337368"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 66 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102(const URigVMUserWorkflowOptions* InOptions, UObject* InController)
```

Лямбда AST · строки 66–250

```
65 Захват лямбды — []
67 Объявляет — URigVMController* Controller = CastChecked<URigVMController>(InController);
68 Если (Controller == nullptr)
70   Возвращает false
73 Объявляет — URigVMNode* Node = InOptions->GetSubject<URigVMNode>();
74 Если (Node == nullptr)
76   Возвращает false
79 Объявляет — static const FName MenuName = "AnimNextVariableOverridesAddMenu";
80 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
82   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
83   Вызывает Menu->AddDynamicSection("DependencyTraits", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->AddSection("DependencyTraits"); Section.AddSubMenu( "AddAssetOverrides", LOCTEXT("AddAssetOverrideSubMenuTitle", "Asset Override"), LOCTEXT("AddAssetOverrideSubMenuTooltip", "Add set of overrides for an asset"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>(); if (ContextObject == nullptr) { return; } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName()); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([Controller = ContextObject->Controller, Node = ContextObject->Node](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); FRigVMTrait_OverrideVariablesForAsset Trait; Trait.Asset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (const UPropertyBag* PropertyBag = VariableDefaults.GetPropertyBagStruct()) { const void* ContainerPtr = VariableDefaults.GetValue().GetMemory(); for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs()) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { const void* ValuePtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Desc.CachedProperty->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Desc.CachedProperty->GetFName(), FAnimNextParamType::FromPropertyBagPropertyDesc(Desc), PropertyDefaultValue); } } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForAsset::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForAsset::StaticStruct(), Asset->GetFName(), TraitDefaultValue); } }); FToolMenuSection& Section = InSubMenu->AddSection("AssetPicker"); Section.AddEntry( FToolMenuEntry::InitWidget( "AssetPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, true)); })); Section.AddSubMenu( "AddStructOverrides", LOCTEXT("AddStructOverrideSubMenuTitle", "Struct Override"), LOCTEXT("AddStructOverrideSubMenuTooltip", "Add set of overrides for a struct"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>(); if (ContextObject == nullptr) { return; } auto OnStructPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); FRigVMTrait_OverrideVariablesForStruct Trait; Trait.Struct = InStruct; FInstancedStruct Instance(InStruct); const void* ContainerPtr = Instance.GetMemory(); for (TFieldIterator<FProperty> It(InStruct); It; ++It) { const FProperty* Property = *It; const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Property->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Property->GetFName(), FAnimNextParamType::FromProperty(Property), PropertyDefaultValue); } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForStruct::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForStruct::StaticStruct(), InStruct->GetFName(), TraitDefaultValue); }; class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->IsA<UUserDefinedStruct>()) { return false; } if (!InStruct->HasMetaData(TEXT("BlueprintType")) && InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->HasMetaData(FBlueprintTags::BlueprintType); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }; FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions InitOptions; InitOptions.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; InitOptions.StructFilter = MakeShared<FStructFilter>(); FToolMenuSection& Section = InSubMenu->AddSection("StructPicker"); Section.AddEntry( FToolMenuEntry::InitWidget( "StructPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnStructPicked)) ], FText::GetEmpty(), true, false, true)); })); }))
237 Объявляет — UAnimNextOverrideVariablesMenuContext* ContextObject = NewObject<UAnimNextOverrideVariablesMenuContext>();
238 Записывает в ContextObject->Controller значение Controller
239 Записывает в ContextObject->Node значение Node
241 Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ContextObject)), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
249 Возвращает true
```

<a id="sym-337369"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 84 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202(UToolMenu* InMenu)
```

Лямбда AST · строки 84–234

```
83 Захват лямбды — []
85 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DependencyTraits");
86 Вызывает Section.AddSubMenu( "AddAssetOverrides", LOCTEXT("AddAssetOverrideSubMenuTitle", "Asset Override"), LOCTEXT("AddAssetOverrideSubMenuTooltip", "Add set of overrides for an asset"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>(); if (ContextObject == nullptr) { return; } FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName()); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateLambda([Controller = ContextObject->Controller, Node = ContextObject->Node](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); FRigVMTrait_OverrideVariablesForAsset Trait; Trait.Asset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (const UPropertyBag* PropertyBag = VariableDefaults.GetPropertyBagStruct()) { const void* ContainerPtr = VariableDefaults.GetValue().GetMemory(); for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs()) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { const void* ValuePtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Desc.CachedProperty->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Desc.CachedProperty->GetFName(), FAnimNextParamType::FromPropertyBagPropertyDesc(Desc), PropertyDefaultValue); } } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForAsset::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForAsset::StaticStruct(), Asset->GetFName(), TraitDefaultValue); } }); FToolMenuSection& Section = InSubMenu->AddSection("AssetPicker"); Section.AddEntry( FToolMenuEntry::InitWidget( "AssetPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, true)); }))
152 Вызывает Section.AddSubMenu( "AddStructOverrides", LOCTEXT("AddStructOverrideSubMenuTitle", "Struct Override"), LOCTEXT("AddStructOverrideSubMenuTooltip", "Add set of overrides for a struct"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InSubMenu) { UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>(); if (ContextObject == nullptr) { return; } auto OnStructPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); FRigVMTrait_OverrideVariablesForStruct Trait; Trait.Struct = InStruct; FInstancedStruct Instance(InStruct); const void* ContainerPtr = Instance.GetMemory(); for (TFieldIterator<FProperty> It(InStruct); It; ++It) { const FProperty* Property = *It; const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Property->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Property->GetFName(), FAnimNextParamType::FromProperty(Property), PropertyDefaultValue); } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForStruct::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForStruct::StaticStruct(), InStruct->GetFName(), TraitDefaultValue); }; class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->IsA<UUserDefinedStruct>()) { return false; } if (!InStruct->HasMetaData(TEXT("BlueprintType")) && InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->HasMetaData(FBlueprintTags::BlueprintType); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }; FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions InitOptions; InitOptions.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; InitOptions.StructFilter = MakeShared<FStructFilter>(); FToolMenuSection& Section = InSubMenu->AddSection("StructPicker"); Section.AddEntry( FToolMenuEntry::InitWidget( "StructPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnStructPicked)) ], FText::GetEmpty(), true, false, true)); }))
```

<a id="sym-337370"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 91 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10302(UToolMenu* InSubMenu)
```

Лямбда AST · строки 91–150

```
90 Захват лямбды — []
92 Объявляет — UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>();
93 Если (ContextObject == nullptr)
95   Завершает вызов без значения
98 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
100 Объявляет — FAssetPickerConfig AssetPickerConfig;
101 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
102 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UUAFSharedVariables::StaticClass()->GetClassPathName())
103 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
104 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateLambda([Controller = ContextObject->Controller, Node = ContextObject->Node](const FAssetData& InAssetData) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset()); FRigVMTrait_OverrideVariablesForAsset Trait; Trait.Asset = Asset; const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults(); if (const UPropertyBag* PropertyBag = VariableDefaults.GetPropertyBagStruct()) { const void* ContainerPtr = VariableDefaults.GetValue().GetMemory(); for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs()) { if (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic)) { const void* ValuePtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Desc.CachedProperty->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Desc.CachedProperty->GetFName(), FAnimNextParamType::FromPropertyBagPropertyDesc(Desc), PropertyDefaultValue); } } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForAsset::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForAsset::StaticStruct(), Asset->GetFName(), TraitDefaultValue); } })
136 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("AssetPicker");
137 Вызывает Section.AddEntry( FToolMenuEntry::InitWidget( "AssetPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ], FText::GetEmpty(), true, false, true))
```

<a id="sym-337371"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10302::__anon2b3691b10402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 105 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10302::__anon2b3691b10402(const FAssetData& InAssetData)
```

Лямбда AST · строки 105–134

```
104 Захват лямбды — [Controller = ContextObject->Controller, Node = ContextObject->Node]
106 Вызывает FSlateApplication::Get().DismissAllMenus()
108 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables"));
110 Объявляет — UUAFSharedVariables* Asset = CastChecked<UUAFSharedVariables>(InAssetData.GetAsset());
112 Объявляет — FRigVMTrait_OverrideVariablesForAsset Trait;
113 Записывает в Trait.Asset значение Asset
115 Объявляет — const FInstancedPropertyBag& VariableDefaults = Asset->GetVariableDefaults();
116 Если (const UPropertyBag* PropertyBag = VariableDefaults.GetPropertyBagStruct())
118   Объявляет — const void* ContainerPtr = VariableDefaults.GetValue().GetMemory();
119   Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
121     Если (Desc.CachedProperty->HasAnyPropertyFlags(CPF_NativeAccessSpecifierPublic))
123       Объявляет — const void* ValuePtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr);
124       Объявляет — FString PropertyDefaultValue;
125       Вызывает Desc.CachedProperty->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None)
126       Вызывает Trait.Overrides.Emplace(Desc.CachedProperty->GetFName(), FAnimNextParamType::FromPropertyBagPropertyDesc(Desc), PropertyDefaultValue)
130   Объявляет — FString TraitDefaultValue;
131   Вызывает FRigVMTrait_OverrideVariablesForAsset::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr)
132   Вызывает Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForAsset::StaticStruct(), Asset->GetFName(), TraitDefaultValue)
```

<a id="sym-337372"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 157 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502(UToolMenu* InSubMenu)
```

Лямбда AST · строки 157–231

```
156 Захват лямбды — []
158 Объявляет — UAnimNextOverrideVariablesMenuContext* ContextObject = InSubMenu->FindContext<UAnimNextOverrideVariablesMenuContext>();
159 Если (ContextObject == nullptr)
161   Завершает вызов без значения
164 Объявляет — auto OnStructPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables")); FRigVMTrait_OverrideVariablesForStruct Trait; Trait.Struct = InStruct; FInstancedStruct Instance(InStruct); const void* ContainerPtr = Instance.GetMemory(); for (TFieldIterator<FProperty> It(InStruct); It; ++It) { const FProperty* Property = *It; const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(ContainerPtr); FString PropertyDefaultValue; Property->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None); Trait.Overrides.Emplace(Property->GetFName(), FAnimNextParamType::FromProperty(Property), PropertyDefaultValue); } FString TraitDefaultValue; FRigVMTrait_OverrideVariablesForStruct::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr); Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForStruct::StaticStruct(), InStruct->GetFName(), TraitDefaultValue); };
189 Операция — class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->IsA<UUserDefinedStruct>()) { return false; } if (!InStruct->HasMetaData(TEXT("BlueprintType")) && InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->HasMetaData(FBlueprintTags::BlueprintType); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }
213 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
214 Объявляет — FStructViewerInitializationOptions InitOptions;
215 Записывает в InitOptions.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
216 Записывает в InitOptions.StructFilter значение MakeShared<FStructFilter>()
217 Объявляет — FToolMenuSection& Section = InSubMenu->AddSection("StructPicker");
218 Вызывает Section.AddEntry( FToolMenuEntry::InitWidget( "StructPicker", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnStructPicked)) ], FText::GetEmpty(), true, false, true))
```

<a id="sym-337373"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502::__anon2b3691b10602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 165 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502::__anon2b3691b10602(const UScriptStruct* InStruct)
```

Лямбда AST · строки 165–187

```
164 Захват лямбды — [Controller = ContextObject->Controller, Node = ContextObject->Node]
166 Вызывает FSlateApplication::Get().DismissAllMenus()
168 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddOverridenVariablesTransaction", "Add overriden variables"));
170 Объявляет — FRigVMTrait_OverrideVariablesForStruct Trait;
171 Записывает в Trait.Struct значение InStruct
173 Объявляет — FInstancedStruct Instance(InStruct);
174 Объявляет — const void* ContainerPtr = Instance.GetMemory();
175 Цикл — for (TFieldIterator<FProperty> It(InStruct); It; ++It)
177   Объявляет — const FProperty* Property = *It;
178   Объявляет — const void* ValuePtr = Property->ContainerPtrToValuePtr<void>(ContainerPtr);
179   Объявляет — FString PropertyDefaultValue;
180   Вызывает Property->ExportText_Direct(PropertyDefaultValue, ValuePtr, ValuePtr, nullptr, PPF_None)
181   Вызывает Trait.Overrides.Emplace(Property->GetFName(), FAnimNextParamType::FromProperty(Property), PropertyDefaultValue)
184 Объявляет — FString TraitDefaultValue;
185 Вызывает FRigVMTrait_OverrideVariablesForStruct::StaticStruct()->ExportText(TraitDefaultValue, &Trait, &Trait, nullptr, PPF_None, nullptr)
186 Вызывает Controller->AddTrait(Node, FRigVMTrait_OverrideVariablesForStruct::StaticStruct(), InStruct->GetFName(), TraitDefaultValue)
```

<a id="sym-337374"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502::FStructFilter::IsStructAllowed

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 192 · function

```
bool FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502::FStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 192–205

```
194 Если (InStruct->IsA<UUserDefinedStruct>())
196   Возвращает false
199 Если (!InStruct->HasMetaData(TEXT("BlueprintType")) && InStruct->HasMetaData(TEXT("Hidden")))
201   Возвращает false
204 Возвращает InStruct->HasMetaData(FBlueprintTags::BlueprintType)
```

<a id="sym-337375"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502::FStructFilter::IsUnloadedStructAllowed

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 207 · function

```
bool FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10102::__anon2b3691b10202::__anon2b3691b10502::FStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–210

```
209 Возвращает false
```

<a id="sym-337376"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.cpp, строка 258 · function

```
FRigUnit_OverrideVariables::GetSupportedWorkflows::__anon2b3691b10702(const URigVMUserWorkflowOptions* InOptions, UObject* InController)
```

Лямбда AST · строки 258–286

```
257 Захват лямбды — []
259 Объявляет — URigVMController* Controller = CastChecked<URigVMController>(InController);
260 Если (Controller == nullptr)
262   Возвращает false
265 Объявляет — URigVMPin* Pin = InOptions->GetSubject<URigVMPin>();
266 Если (Pin == nullptr)
268   Возвращает false
271 Если (!Pin->IsTraitPin() || Pin->GetTraitScriptStruct() == nullptr || !Pin->GetTraitScriptStruct()->IsChildOf(FRigVMTrait_OverrideVariables::StaticStruct()))
273   Возвращает false
276 Объявляет — URigVMPin* TraitPin = Pin->GetNode()->FindTrait(Pin);
277 Если (TraitPin == nullptr)
279   Возвращает false
282 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveOverridenVariablesTransaction", "Remove overriden variables"));
283 Вызывает Controller->RemoveTrait(Pin->GetNode(), TraitPin->GetFName())
285 Возвращает true
```

<a id="sym-337377"></a>

## FRigUnit_OverrideVariables::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.h, строка 40 · prototype

```
FRigUnit_OverrideVariables::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-337378"></a>

## FRigUnit_OverrideVariables::GetSupportedWorkflows

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_OverrideVariables.h, строка 44 · prototype

```
UE_API TArray<FRigVMUserWorkflow> FRigUnit_OverrideVariables::GetSupportedWorkflows(const UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337367)

Комментарий исходника

```
FRigVMStruct interface
```

<a id="sym-337379"></a>

## FRigUnit_ResolveUniversalObjectLocator_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigUnit_ResolveUniversalObjectLocator.cpp, строка 8 · function

```
FRigUnit_ResolveUniversalObjectLocator_Execute()
```

AST · строки 8–18

```
10 Объявляет — using namespace UE::UniversalObjectLocator;
12 Объявляет — const FAnimNextModuleContextData& ContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
14 Объявляет — FResolveParams ResolveParams;
15 Записывает в ResolveParams.Context значение ContextData.GetObject()
16 Объявляет — FResolveResult Result = Locator.Resolve(ResolveParams);
17 Записывает в Object значение Result.SyncGet().Object
```

<a id="sym-337380"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::FRigVMDispatch_CallHoistedAccessorFunctionBase

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 9 · function

```
FRigVMDispatch_CallHoistedAccessorFunctionBase::FRigVMDispatch_CallHoistedAccessorFunctionBase()
```

AST · строки 9–12

```
11 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337381"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 14 · function

```
FName FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 14–24

```
16 Объявляет — static const FName ArgumentNames[] = { ObjectName, FunctionName, ValueName, };
22 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
23 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-337382"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::RegisterDependencyTypes_NoLock

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 26 · function

```
void FRigVMDispatch_CallHoistedAccessorFunctionBase::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

AST · строки 26–50

```
28 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FAnimNextSoftFunctionPtr::StaticStruct(), };
33 Вызывает InRegistry->RegisterStructTypes_NoLock(AllowedStructTypes)
34 Перебор — for(UScriptStruct* const ScriptStruct : AllowedStructTypes)
36   Вызывает InRegistry->FindOrAddType_NoLock(FRigVMTemplateArgumentType(ScriptStruct))
39 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UObject::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
44 Вызывает InRegistry->RegisterObjectTypes_NoLock(AllowedObjectTypes)
46 Перебор — for(const TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation>& ObjectType : AllowedObjectTypes)
48   Вызывает InRegistry->FindOrAddType_NoLock(FRigVMTemplateArgumentType(ObjectType.Key))
```

<a id="sym-337383"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 52 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 52–68

```
54 Если (CachedArgumentInfos.IsEmpty())
56   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
62   Вызывает CachedArgumentInfos.Emplace(ObjectName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<UObject>())
63   Вызывает CachedArgumentInfos.Emplace(FunctionName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<FAnimNextSoftFunctionPtr>())
64   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Output, ValueCategories)
67 Возвращает CachedArgumentInfos
```

<a id="sym-337384"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 70 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_CallHoistedAccessorFunctionBase::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 70–77

```
72 Объявляет — FRigVMTemplateTypeMap Types;
73 Вызывает Types.Add(ObjectName, InRegistry->GetTypeIndex_NoLock<UObject>())
74 Вызывает Types.Add(FunctionName, InRegistry->GetTypeIndex_NoLock<FAnimNextSoftFunctionPtr>())
75 Вызывает Types.Add(ValueName, InTypeIndex)
76 Возвращает Types
```

<a id="sym-337385"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionNative::FRigVMDispatch_CallHoistedAccessorFunctionNative

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 79 · function

```
FRigVMDispatch_CallHoistedAccessorFunctionNative::FRigVMDispatch_CallHoistedAccessorFunctionNative()
```

AST · строки 79–82

```
81 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337386"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 84 · function

```
void FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 84–122

```
86 Объявляет — UObject* ObjectPtr = *reinterpret_cast<UObject**>(Handles[0].GetOutputData());
87 Если (ObjectPtr == nullptr)
90   Завершает вызов без значения
93 Объявляет — FAnimNextSoftFunctionPtr* SoftFunctionPtr = reinterpret_cast<FAnimNextSoftFunctionPtr*>(Handles[1].GetOutputData());
94 Объявляет — UFunction* Function = SoftFunctionPtr->SoftObjectPtr.Get();
95 Если (Function == nullptr || Function->NumParms != 2)
97   Завершает вызов без значения
100 Объявляет — const FProperty* ReturnValueProperty = CastField<FProperty>(Function->GetReturnProperty());
101 Если (ReturnValueProperty == nullptr)
103   Завершает вызов без значения
106 Объявляет — const FProperty* TargetProperty = Handles[2].GetResolvedProperty();
107 Вызывает checkSlow(TargetProperty)
109 Если (!ensureMsgf(TargetProperty->GetClass() == ReturnValueProperty->GetClass(), TEXT("FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute - Type mismatch: %s, %s") , *TargetProperty->GetClass()->GetFName().ToString() , *ReturnValueProperty->GetClass()->GetFName().ToString()))
113   Завершает вызов без значения
116 Объявляет — uint8* TargetAddress = Handles[2].GetOutputData();
117 Вызывает checkSlow(TargetAddress)
119 Объявляет — UObject* CDO = Function->GetOuterUClass()->GetDefaultObject();
120 Объявляет — FFrame Stack(CDO, Function, &ObjectPtr, nullptr, Function->ChildProperties);
121 Вызывает Function->Invoke(CDO, Stack, TargetAddress)
```

<a id="sym-337387"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionScript::FRigVMDispatch_CallHoistedAccessorFunctionScript

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 124 · function

```
FRigVMDispatch_CallHoistedAccessorFunctionScript::FRigVMDispatch_CallHoistedAccessorFunctionScript()
```

AST · строки 124–127

```
126 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337388"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallHoistedAccessorFunction.cpp, строка 129 · function

```
void FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 129–192

```
131 Объявляет — UObject* ObjectPtr = *reinterpret_cast<UObject**>(Handles[0].GetOutputData());
132 Если (ObjectPtr == nullptr)
135   Завершает вызов без значения
138 Объявляет — FAnimNextSoftFunctionPtr* SoftFunctionPtr = reinterpret_cast<FAnimNextSoftFunctionPtr*>(Handles[1].GetOutputData());
139 Объявляет — UFunction* Function = SoftFunctionPtr->SoftObjectPtr.Get();
140 Если (Function == nullptr || Function->NumParms != 3)
142   Завершает вызов без значения
145 Объявляет — const FProperty* ReturnValueProperty = CastField<FProperty>(Function->GetReturnProperty());
146 Если (ReturnValueProperty == nullptr)
148   Завершает вызов без значения
151 Объявляет — const FObjectProperty* HoistedProperty = CastField<FObjectProperty>(Function->PropertyLink);
152 Если (HoistedProperty == nullptr)
154   Завершает вызов без значения
157 Вызывает check(ObjectPtr->GetClass()->IsChildOf(HoistedProperty->PropertyClass))
159 Объявляет — const FObjectProperty* WorldContextProperty = CastField<FObjectProperty>(HoistedProperty->Next);
160 Если (WorldContextProperty == nullptr)
162   Завершает вызов без значения
165 Объявляет — const FProperty* TargetProperty = Handles[2].GetResolvedProperty();
166 Вызывает checkSlow(TargetProperty)
168 Если (!ensureMsgf(TargetProperty->GetClass() == ReturnValueProperty->GetClass(), TEXT("FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute - Type mismatch: %s, %s") , *TargetProperty->GetClass()->GetFName().ToString() , *ReturnValueProperty->GetClass()->GetFName().ToString()))
172   Завершает вызов без значения
175 Объявляет — uint8* TargetAddress = Handles[2].GetOutputData();
176 Вызывает checkSlow(TargetAddress)
179 Объявляет — void* CallParams = FMemory_Alloca_Aligned(Function->GetStructureSize(), Function->GetMinAlignment());
180 Вызывает Function->InitializeStruct(CallParams)
181 Вызывает HoistedProperty->SetObjectPropertyValue_InContainer(CallParams, ObjectPtr)
186 Объявляет — UObject* CDO = Function->GetOuterUClass()->GetDefaultObject();
187 Вызывает CDO->ProcessEvent(Function, CallParams)
190 Объявляет — void* SourceAddress = ReturnValueProperty->ContainerPtrToValuePtr<void>(CallParams);
191 Вызывает ReturnValueProperty->CopyCompleteValue(TargetAddress, SourceAddress)
```

<a id="sym-337389"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::FRigVMDispatch_CallObjectAccessorFunctionBase

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 9 · function

```
FRigVMDispatch_CallObjectAccessorFunctionBase::FRigVMDispatch_CallObjectAccessorFunctionBase()
```

AST · строки 9–12

```
11 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337390"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 14 · function

```
FName FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 14–24

```
16 Объявляет — static const FName ArgumentNames[] = { ObjectName, FunctionName, ValueName, };
22 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
23 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-337391"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::RegisterDependencyTypes_NoLock

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 26 · function

```
void FRigVMDispatch_CallObjectAccessorFunctionBase::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

AST · строки 26–50

```
28 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FAnimNextSoftFunctionPtr::StaticStruct(), };
33 Вызывает InRegistry->RegisterStructTypes_NoLock(AllowedStructTypes)
34 Перебор — for(UScriptStruct* const ScriptStruct : AllowedStructTypes)
36   Вызывает InRegistry->FindOrAddType_NoLock(FRigVMTemplateArgumentType(ScriptStruct))
39 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UObject::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
44 Вызывает InRegistry->RegisterObjectTypes_NoLock(AllowedObjectTypes)
46 Перебор — for(const TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation>& ObjectType : AllowedObjectTypes)
48   Вызывает InRegistry->FindOrAddType_NoLock(FRigVMTemplateArgumentType(ObjectType.Key))
```

<a id="sym-337392"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 52 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 52–68

```
54 Если (CachedArgumentInfos.IsEmpty())
56   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
62   Вызывает CachedArgumentInfos.Emplace(ObjectName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<UObject>())
63   Вызывает CachedArgumentInfos.Emplace(FunctionName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<FAnimNextSoftFunctionPtr>())
64   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Output, ValueCategories)
67 Возвращает CachedArgumentInfos
```

<a id="sym-337393"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 70 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_CallObjectAccessorFunctionBase::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 70–77

```
72 Объявляет — FRigVMTemplateTypeMap Types;
73 Вызывает Types.Add(ObjectName, InRegistry->GetTypeIndex_NoLock<UObject>())
74 Вызывает Types.Add(FunctionName, InRegistry->GetTypeIndex_NoLock<FAnimNextSoftFunctionPtr>())
75 Вызывает Types.Add(ValueName, InTypeIndex)
76 Возвращает Types
```

<a id="sym-337394"></a>

## FRigVMDispatch_CallObjectAccessorFunctionNative::FRigVMDispatch_CallObjectAccessorFunctionNative

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 79 · function

```
FRigVMDispatch_CallObjectAccessorFunctionNative::FRigVMDispatch_CallObjectAccessorFunctionNative()
```

AST · строки 79–82

```
81 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337395"></a>

## FRigVMDispatch_CallObjectAccessorFunctionNative::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 84 · function

```
void FRigVMDispatch_CallObjectAccessorFunctionNative::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 84–121

```
86 Объявляет — UObject* ObjectPtr = *reinterpret_cast<UObject**>(Handles[0].GetOutputData());
87 Если (ObjectPtr == nullptr)
90   Завершает вызов без значения
93 Объявляет — FAnimNextSoftFunctionPtr* SoftFunctionPtr = reinterpret_cast<FAnimNextSoftFunctionPtr*>(Handles[1].GetOutputData());
94 Объявляет — UFunction* Function = SoftFunctionPtr->SoftObjectPtr.Get();
95 Если (Function == nullptr || Function->NumParms != 1)
97   Завершает вызов без значения
100 Объявляет — const FProperty* ReturnValueProperty = CastField<FProperty>(Function->GetReturnProperty());
101 Если (ReturnValueProperty == nullptr)
103   Завершает вызов без значения
106 Объявляет — const FProperty* TargetProperty = Handles[2].GetResolvedProperty();
107 Вызывает checkSlow(TargetProperty)
109 Если (!ensureMsgf(TargetProperty->GetClass() == ReturnValueProperty->GetClass(), TEXT("FRigVMDispatch_CallObjectAccessorFunctionNative::Execute - Type mismatch: %s, %s") , *TargetProperty->GetClass()->GetFName().ToString() , *ReturnValueProperty->GetClass()->GetFName().ToString()))
113   Завершает вызов без значения
116 Объявляет — uint8* TargetAddress = Handles[2].GetOutputData();
117 Вызывает checkSlow(TargetAddress)
119 Объявляет — FFrame Stack(ObjectPtr, Function, nullptr, nullptr, Function->ChildProperties);
120 Вызывает Function->Invoke(ObjectPtr, Stack, TargetAddress)
```

<a id="sym-337396"></a>

## FRigVMDispatch_CallObjectAccessorFunctionScript::FRigVMDispatch_CallObjectAccessorFunctionScript

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 123 · function

```
FRigVMDispatch_CallObjectAccessorFunctionScript::FRigVMDispatch_CallObjectAccessorFunctionScript()
```

AST · строки 123–126

```
125 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337397"></a>

## FRigVMDispatch_CallObjectAccessorFunctionScript::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_CallObjectAccessorFunction.cpp, строка 128 · function

```
void FRigVMDispatch_CallObjectAccessorFunctionScript::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 128–165

```
130 Объявляет — UObject* ObjectPtr = *reinterpret_cast<UObject**>(Handles[0].GetOutputData());
131 Если (ObjectPtr == nullptr)
134   Завершает вызов без значения
137 Объявляет — FAnimNextSoftFunctionPtr* SoftFunctionPtr = reinterpret_cast<FAnimNextSoftFunctionPtr*>(Handles[1].GetOutputData());
138 Объявляет — UFunction* Function = SoftFunctionPtr->SoftObjectPtr.Get();
139 Если (Function == nullptr || Function->NumParms != 1)
141   Завершает вызов без значения
144 Объявляет — const FProperty* ReturnValueProperty = CastField<FProperty>(Function->GetReturnProperty());
145 Если (ReturnValueProperty == nullptr)
147   Завершает вызов без значения
150 Объявляет — const FProperty* TargetProperty = Handles[2].GetResolvedProperty();
151 Вызывает checkSlow(TargetProperty)
153 Если (!ensureMsgf(TargetProperty->GetClass() == ReturnValueProperty->GetClass(), TEXT("FRigVMDispatch_CallObjectAccessorFunctionScript::Execute - Type mismatch: %s, %s") , *TargetProperty->GetClass()->GetFName().ToString() , *ReturnValueProperty->GetClass()->GetFName().ToString()))
157   Завершает вызов без значения
160 Объявляет — uint8* TargetAddress = Handles[2].GetOutputData();
161 Вызывает checkSlow(TargetAddress)
163 Вызывает check(ObjectPtr->GetClass()->IsChildOf(Function->GetOuterUClass()))
164 Вызывает ObjectPtr->ProcessEvent(Function, TargetAddress)
```

<a id="sym-337398"></a>

## FRigVMDispatch_GetObjectProperty::FRigVMDispatch_GetObjectProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_GetObjectProperty.cpp, строка 9 · function

```
FRigVMDispatch_GetObjectProperty::FRigVMDispatch_GetObjectProperty()
```

AST · строки 9–12

```
11 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-337399"></a>

## FRigVMDispatch_GetObjectProperty::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_GetObjectProperty.cpp, строка 14 · function

```
FName FRigVMDispatch_GetObjectProperty::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 14–24

```
16 Объявляет — static const FName ArgumentNames[] = { ObjectName, PropertyName, ValueName, };
22 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
23 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-337400"></a>

## FRigVMDispatch_GetObjectProperty::RegisterDependencyTypes_NoLock

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_GetObjectProperty.cpp, строка 26 · function

```
void FRigVMDispatch_GetObjectProperty::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

AST · строки 26–50

```
28 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FAnimNextFieldPath::StaticStruct(), };
33 Вызывает InRegistry->RegisterStructTypes_NoLock(AllowedStructTypes)
34 Перебор — for(UScriptStruct* const ScriptStruct : AllowedStructTypes)
36   Вызывает InRegistry->FindOrAddType_NoLock(FRigVMTemplateArgumentType(ScriptStruct))
39 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UObject::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
44 Вызывает InRegistry->RegisterObjectTypes_NoLock(AllowedObjectTypes)
46 Перебор — for(const TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation>& ObjectType : AllowedObjectTypes)
48   Вызывает InRegistry->FindOrAddType_NoLock(FRigVMTemplateArgumentType(ObjectType.Key))
```

<a id="sym-337401"></a>

## FRigVMDispatch_GetObjectProperty::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_GetObjectProperty.cpp, строка 52 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetObjectProperty::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 52–68

```
54 Если (CachedArgumentInfos.IsEmpty())
56   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
62   Вызывает CachedArgumentInfos.Emplace(ObjectName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<UObject>())
63   Вызывает CachedArgumentInfos.Emplace(PropertyName, ERigVMPinDirection::Input, InRegistry->GetTypeIndex_NoLock<FAnimNextFieldPath>())
64   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Output, ValueCategories)
67 Возвращает CachedArgumentInfos
```

<a id="sym-337402"></a>

## FRigVMDispatch_GetObjectProperty::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_GetObjectProperty.cpp, строка 70 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_GetObjectProperty::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 70–77

```
72 Объявляет — FRigVMTemplateTypeMap Types;
73 Вызывает Types.Add(ObjectName, InRegistry->GetTypeIndex_NoLock<UObject>())
74 Вызывает Types.Add(PropertyName, InRegistry->GetTypeIndex_NoLock<FAnimNextFieldPath>())
75 Вызывает Types.Add(ValueName, InTypeIndex)
76 Возвращает Types
```

<a id="sym-337403"></a>

## FRigVMDispatch_GetObjectProperty::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMDispatch_GetObjectProperty.cpp, строка 79 · function

```
void FRigVMDispatch_GetObjectProperty::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 79–121

```
81 Объявляет — const UObject* ObjectPtr = *reinterpret_cast<UObject**>(Handles[0].GetOutputData());
82 Если (ObjectPtr == nullptr)
85   Завершает вызов без значения
88 Объявляет — const FAnimNextFieldPath* FieldPathPtr = reinterpret_cast<const FAnimNextFieldPath*>(Handles[1].GetInputData());
89 Объявляет — const FProperty* SourceProperty = FieldPathPtr->FieldPath.Get();
90 Если (SourceProperty == nullptr)
92   Завершает вызов без значения
95 Объявляет — const uint8* SourceAddress = SourceProperty->ContainerPtrToValuePtr<uint8>(ObjectPtr);
96 Вызывает checkSlow(SourceAddress)
98 Объявляет — const FProperty* TargetProperty = Handles[2].GetResolvedProperty();
99 Вызывает checkSlow(TargetProperty)
101 Если (!ensureMsgf(TargetProperty->GetClass() == SourceProperty->GetClass(), TEXT("FRigVMDispatch_GetObjectProperty::Execute - Type mismatch: %s, %s") , *TargetProperty->GetClass()->GetFName().ToString() , *SourceProperty->GetClass()->GetFName().ToString()))
105   Завершает вызов без значения
108 Объявляет — uint8* TargetAddress = Handles[2].GetOutputData();
109 Вызывает checkSlow(TargetAddress)
112 Объявляет — const FBoolProperty* SourceBoolProperty = CastField<FBoolProperty>(SourceProperty);
113 Если (SourceBoolProperty)
115   Вызывает static_cast<const FBoolProperty*>(TargetProperty)->SetPropertyValue(TargetAddress, SourceBoolProperty->GetPropertyValue(SourceAddress))
117 Иначе
119   Вызывает SourceProperty->CopyCompleteValue(TargetAddress, SourceAddress)
```

<a id="sym-337404"></a>

## FRigVMTrait_OverrideVariables::GetProgrammaticPins

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 15 · function

```
void FRigVMTrait_OverrideVariables::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray) const
```

AST · строки 15–42

```
17 Объявляет — TArray<FPropertyBagPropertyDesc> Descs;
18 Вызывает Descs.Reserve(Overrides.Num())
20 Перебор — for (const FAnimNextVariableOverrideInfo& VariableOverrideInfo : Overrides)
22   Если (!VariableOverrideInfo.Name.IsNone() && VariableOverrideInfo.Type.IsValid())
24     Вызывает Descs.Emplace(VariableOverrideInfo.Name, VariableOverrideInfo.Type.GetContainerType(), VariableOverrideInfo.Type.GetValueType(), VariableOverrideInfo.Type.GetValueTypeObject())
28 Объявляет — FInstancedPropertyBag Defaults;
29 Вызывает Defaults.AddProperties(Descs)
31 Перебор — for (const FAnimNextVariableOverrideInfo& VariableOverrideInfo : Overrides)
33   Вызывает Defaults.SetValueSerializedString(VariableOverrideInfo.Name, VariableOverrideInfo.DefaultValue)
36 Объявляет — const TFunction<ERigVMPinDefaultValueType(const FName&)> DefaultValueTypeGetter = [](const FName& InPropertyName) { return ERigVMPinDefaultValueType::AutoDetect; };
41 Вызывает OutPinArray.AddPins(const_cast<UPropertyBag*>(Defaults.GetPropertyBagStruct()), InController, ERigVMPinDirection::Input, InParentPinIndex, DefaultValueTypeGetter, Defaults.GetValue().GetMemory(), true)
```

<a id="sym-337405"></a>

## FRigVMTrait_OverrideVariables::GetProgrammaticPins::__anon8a75ab380102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 37 · function

```
FRigVMTrait_OverrideVariables::GetProgrammaticPins::__anon8a75ab380102(const FName& InPropertyName)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает ERigVMPinDefaultValueType::AutoDetect
```

<a id="sym-337406"></a>

## FRigVMTrait_OverrideVariables::ShouldCreatePinForProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 44 · function

```
bool FRigVMTrait_OverrideVariables::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

AST · строки 44–51

```
46 Возвращает Overrides.ContainsByPredicate([VariableName = InProperty->GetFName()](const FAnimNextVariableOverrideInfo& InVariableOverrideInfo) { return InVariableOverrideInfo.Name == VariableName; })
```

<a id="sym-337407"></a>

## FRigVMTrait_OverrideVariables::ShouldCreatePinForProperty::__anon8a75ab380202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 48 · function

```
FRigVMTrait_OverrideVariables::ShouldCreatePinForProperty::__anon8a75ab380202(const FAnimNextVariableOverrideInfo& InVariableOverrideInfo)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [VariableName = InProperty->GetFName()]
49 Возвращает InVariableOverrideInfo.Name == VariableName
```

<a id="sym-337408"></a>

## FRigVMTrait_OverrideVariablesForAsset::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 55 · function

```
FString FRigVMTrait_OverrideVariablesForAsset::GetDisplayName() const
```

AST · строки 55–58

```
57 Возвращает Asset != nullptr ? Asset->GetFName().ToString() : TEXT("None")
```

<a id="sym-337409"></a>

## FRigVMTrait_OverrideVariablesForAsset::GenerateOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 61 · function

```
void FRigVMTrait_OverrideVariablesForAsset::GenerateOverrides(const FRigVMTraitScope & InTraitScope,TArray<UE::UAF::FVariableOverrides> & OutOverrides) const
```

AST · строки 61–90

```
63 Если (Asset != nullptr)
65   Объявляет — TConstArrayView<FRigVMMemoryHandle> MemoryHandles = InTraitScope.GetAdditionalMemoryHandles();
66   Объявляет — int32 NumVariables = MemoryHandles.Num();
67   Вызывает check(Overrides.Num() == NumVariables)
69   Объявляет — TArray<UE::UAF::FVariableOverrides::FOverride> AssetOverrides;
70   Вызывает AssetOverrides.Reserve(NumVariables)
72   Объявляет — const FInstancedPropertyBag& PropertyBag = Asset->GetVariableDefaults();
73   Цикл — for (int32 VariableIndex = 0; VariableIndex < NumVariables; ++VariableIndex)
75     Объявляет — const FAnimNextVariableOverrideInfo& OverrideInfo = Overrides[VariableIndex];
76     Объявляет — const FRigVMMemoryHandle& MemoryHandle = MemoryHandles[VariableIndex];
77     Если (const FPropertyBagPropertyDesc* Desc = PropertyBag.FindPropertyDescByName(OverrideInfo.Name))
79       Вызывает check(OverrideInfo.Type == FAnimNextParamType::FromProperty(Desc->CachedProperty))
80       Вызывает check(OverrideInfo.Type == FAnimNextParamType::FromProperty(MemoryHandle.GetProperty()))
81       Вызывает AssetOverrides.Emplace(Desc->Name, OverrideInfo.Type, const_cast<uint8*>(MemoryHandle.GetInputData()))
85   Если (AssetOverrides.Num() > 0)
87     Вызывает OutOverrides.Emplace(Asset, MoveTemp(AssetOverrides))
```

<a id="sym-337410"></a>

## FRigVMTrait_OverrideVariablesForStruct::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 93 · function

```
FString FRigVMTrait_OverrideVariablesForStruct::GetDisplayName() const
```

AST · строки 93–96

```
95 Возвращает Struct != nullptr ? Struct->GetName() : TEXT("None")
```

<a id="sym-337411"></a>

## FRigVMTrait_OverrideVariablesForStruct::GenerateOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.cpp, строка 99 · function

```
void FRigVMTrait_OverrideVariablesForStruct::GenerateOverrides(const FRigVMTraitScope & InTraitScope,TArray<UE::UAF::FVariableOverrides> & OutOverrides) const
```

AST · строки 99–127

```
101 Если (Struct != nullptr)
103   Объявляет — TConstArrayView<FRigVMMemoryHandle> MemoryHandles = InTraitScope.GetAdditionalMemoryHandles();
104   Объявляет — int32 NumVariables = MemoryHandles.Num();
105   Вызывает check(Overrides.Num() == NumVariables)
107   Объявляет — TArray<UE::UAF::FVariableOverrides::FOverride> StructOverrides;
108   Вызывает StructOverrides.Reserve(NumVariables)
110   Цикл — for (int32 VariableIndex = 0; VariableIndex < NumVariables; ++VariableIndex)
112     Объявляет — const FAnimNextVariableOverrideInfo& OverrideInfo = Overrides[VariableIndex];
113     Объявляет — const FRigVMMemoryHandle& MemoryHandle = MemoryHandles[VariableIndex];
114     Если (const FProperty* Property = Struct->FindPropertyByName(OverrideInfo.Name))
116       Вызывает check(OverrideInfo.Type == FAnimNextParamType::FromProperty(Property))
117       Вызывает check(OverrideInfo.Type == FAnimNextParamType::FromProperty(MemoryHandle.GetProperty()))
118       Вызывает StructOverrides.Emplace(Property->GetFName(), OverrideInfo.Type, const_cast<uint8*>(MemoryHandle.GetInputData()))
122   Если (StructOverrides.Num() > 0)
124     Вызывает OutOverrides.Emplace(Struct, MoveTemp(StructOverrides))
```

<a id="sym-337412"></a>

## FAnimNextVariableOverrideInfo::FAnimNextVariableOverrideInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 24 · prototype

```
FAnimNextVariableOverrideInfo::FAnimNextVariableOverrideInfo()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337413"></a>

## FAnimNextVariableOverrideInfo::FAnimNextVariableOverrideInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 26 · function

```
FAnimNextVariableOverrideInfo::FAnimNextVariableOverrideInfo(FName InName,const FAnimNextParamType & InType,const FString & InDefaultValue)
```

AST · строки 26–30

```
27 Инициализирует — : Name(InName) , Type(InType) , DefaultValue(InDefaultValue)
30 Пустое тело функции.
```

<a id="sym-337414"></a>

## FRigVMTrait_OverrideVariables::GetProgrammaticPins

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 50 · prototype

```
UE_API void FRigVMTrait_OverrideVariables::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337404)

<a id="sym-337415"></a>

## FRigVMTrait_OverrideVariables::ShouldCreatePinForProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 51 · prototype

```
UE_API bool FRigVMTrait_OverrideVariables::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337406)

<a id="sym-337416"></a>

## FRigVMTrait_OverrideVariables::GenerateOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 55 · function

```
void FRigVMTrait_OverrideVariables::GenerateOverrides(const FRigVMTraitScope & InTraitScope,TArray<UE::UAF::FVariableOverrides> & OutOverrides) const
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-337417"></a>

## FRigVMTrait_OverrideVariablesForAsset::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 71 · prototype

```
UE_API FString FRigVMTrait_OverrideVariablesForAsset::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337408)

<a id="sym-337418"></a>

## FRigVMTrait_OverrideVariablesForAsset::GenerateOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 73 · prototype

```
UE_API void FRigVMTrait_OverrideVariablesForAsset::GenerateOverrides(const FRigVMTraitScope & InTraitScope,TArray<UE::UAF::FVariableOverrides> & OutOverrides) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337409)

<a id="sym-337419"></a>

## FRigVMTrait_OverrideVariablesForStruct::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 89 · prototype

```
UE_API FString FRigVMTrait_OverrideVariablesForStruct::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337410)

<a id="sym-337420"></a>

## FRigVMTrait_OverrideVariablesForStruct::GenerateOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/RigVMTrait_OverrideVariables.h, строка 91 · prototype

```
UE_API void FRigVMTrait_OverrideVariablesForStruct::GenerateOverrides(const FRigVMTraitScope & InTraitScope,TArray<UE::UAF::FVariableOverrides> & OutOverrides) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337411)

<a id="sym-337421"></a>

## UE::UAF::Private::HandleLiveCodingPatchComplete

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 21 · function

```
void UE::UAF::Private::HandleLiveCodingPatchComplete()
```

AST · строки 21–27

```
23 Вызывает GStructDataMap.ForEach([](const TPair<TObjectKey<const UScriptStruct>, TSharedRef<FStructDataCache>>& InStructData) { InStructData.Value->Rebuild(); })
```

<a id="sym-337422"></a>

## UE::UAF::Private::HandleLiveCodingPatchComplete::__anon5f195aea0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 24 · function

```
UE::UAF::Private::HandleLiveCodingPatchComplete::__anon5f195aea0102(const TPair<TObjectKey<const UScriptStruct>, TSharedRef<FStructDataCache>>& InStructData)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — []
25 Вызывает InStructData.Value->Rebuild()
```

<a id="sym-337423"></a>

## UE::UAF::FStructDataCache::FStructDataCache

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 33 · function

```
UE::UAF::FStructDataCache::FStructDataCache(const UScriptStruct * InStruct)
```

AST · строки 33–37

```
34 Инициализирует — : WeakStruct(InStruct)
36 Вызывает Rebuild()
```

<a id="sym-337424"></a>

## UE::UAF::FStructDataCache::GetStructInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 39 · function

```
TSharedRef<FStructDataCache> UE::UAF::FStructDataCache::GetStructInfo(const UScriptStruct * InStruct)
```

AST · строки 39–49

```
41 Объявляет — auto ProduceStructData = [InStruct]() { TSharedRef<FStructDataCache> StructData = MakeShared<FStructDataCache>(InStruct); StructData->Rebuild(); return StructData; };
48 Возвращает Private::GStructDataMap.FindOrProduce(InStruct, ProduceStructData)
```

<a id="sym-337425"></a>

## UE::UAF::FStructDataCache::GetStructInfo::__anon5f195aea0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 42 · function

```
UE::UAF::FStructDataCache::GetStructInfo::__anon5f195aea0202()
```

Лямбда AST · строки 42–46

```
41 Захват лямбды — [InStruct]
43 Объявляет — TSharedRef<FStructDataCache> StructData = MakeShared<FStructDataCache>(InStruct);
44 Вызывает StructData->Rebuild()
45 Возвращает StructData
```

<a id="sym-337426"></a>

## UE::UAF::FStructDataCache::Rebuild

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 51 · function

```
void UE::UAF::FStructDataCache::Rebuild()
```

AST · строки 51–72

```
53 Вызывает Properties.Reset()
55 Объявляет — const UScriptStruct* Struct = WeakStruct.Get();
56 Если (Struct == nullptr)
58   Завершает вызов без значения
62 Цикл — for (TFieldIterator<FProperty> It(Struct); It; ++It)
64   Вызывает Properties.Add({*It, FAnimNextParamType::FromProperty(*It) })
68 Вызывает Properties.Sort([](const FPropertyInfo& InA, const FPropertyInfo& InB) { return InA.Property->GetOffset_ForInternal() < InB.Property->GetOffset_ForInternal(); })
```

<a id="sym-337427"></a>

## UE::UAF::FStructDataCache::Rebuild::__anon5f195aea0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 69 · function

```
UE::UAF::FStructDataCache::Rebuild::__anon5f195aea0302(const FPropertyInfo& InA, const FPropertyInfo& InB)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — []
70 Возвращает InA.Property->GetOffset_ForInternal() < InB.Property->GetOffset_ForInternal()
```

<a id="sym-337428"></a>

## UE::UAF::FStructDataCache::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 74 · function

```
void UE::UAF::FStructDataCache::Init()
```

AST · строки 74–82

```
76 Ветка препроцессора — #if WITH_LIVE_CODING
77   Если (ILiveCodingModule* LiveCoding = FModuleManager::LoadModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
79     Записывает в Private::LiveCodingPatchHandle значение LiveCoding->GetOnPatchCompleteDelegate().AddStatic(&Private::HandleLiveCodingPatchComplete)
```

<a id="sym-337429"></a>

## UE::UAF::FStructDataCache::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/StructDataCache.cpp, строка 84 · function

```
void UE::UAF::FStructDataCache::Destroy()
```

AST · строки 84–92

```
86 Ветка препроцессора — #if WITH_LIVE_CODING
87   Если (ILiveCodingModule* LiveCoding = FModuleManager::GetModulePtr<ILiveCodingModule>(LIVE_CODING_MODULE_NAME))
89     Вызывает LiveCoding->GetOnPatchCompleteDelegate().Remove(Private::LiveCodingPatchHandle)
```

<a id="sym-337430"></a>

## UE::UAF::Private::CanCastTo

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 19 · function

```
bool UE::UAF::Private::CanCastTo(const UStruct * From,const UStruct * To)
```

AST · строки 19–22

```
21 Возвращает From != nullptr && To != nullptr && From->IsChildOf(To)
```

<a id="sym-337431"></a>

## UE::UAF::Private::GetPropertyAsInt64

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 24 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyAsInt64(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,int64 & OutValue)
```

AST · строки 24–33

```
26 Объявляет — TValueOrError<int64, void> Result = UE::StructUtils::GetPropertyValueAsInt64(InProperty, Address);
27 Если (Result.HasValue())
29   Записывает в OutValue значение Result.GetValue()
30   Возвращает EPropertyBagResult::Success
32 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-337432"></a>

## UE::UAF::Private::GetPropertyAsUInt64

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 35 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyAsUInt64(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,uint64 & OutValue)
```

AST · строки 35–44

```
37 Объявляет — TValueOrError<uint64, void> Result = UE::StructUtils::GetPropertyValueAsUInt64(InProperty, Address);
38 Если (Result.HasValue())
40   Записывает в OutValue значение Result.GetValue()
41   Возвращает EPropertyBagResult::Success
43 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-337433"></a>

## UE::UAF::Private::GetPropertyAsDouble

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 46 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyAsDouble(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,double & OutValue)
```

AST · строки 46–55

```
48 Объявляет — TValueOrError<double, void> Result = UE::StructUtils::GetPropertyValueAsDouble(InProperty, Address);
49 Если (Result.HasValue())
51   Записывает в OutValue значение Result.GetValue()
52   Возвращает EPropertyBagResult::Success
54 Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-337434"></a>

## UE::UAF::Private::GetPropertyValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 59 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyValue(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,T & OutValue)
```

AST · строки 59–73

```
61 Вызывает check(Address != nullptr)
62 Вызывает check(InProperty != nullptr)
64 Если (!InProperty->IsA<PropT>())
66   Возвращает EPropertyBagResult::TypeMismatch
69 Объявляет — const PropT* Property = CastFieldChecked<PropT>(InProperty);
70 Записывает в OutValue значение Property->GetPropertyValue(Address)
72 Возвращает EPropertyBagResult::Success
```

<a id="sym-337435"></a>

## UE::UAF::Private::GetPropertyValueAsEnum

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 75 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyValueAsEnum(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UEnum * RequestedEnum,uint8 & OutValue)
```

AST · строки 75–111

```
77 Вызывает check(Address != nullptr)
78 Вызывает check(InProperty != nullptr)
80 Если (InValueType != EPropertyBagPropertyType::Enum)
82   Возвращает EPropertyBagResult::TypeMismatch
85 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty))
87   Объявляет — const FNumericProperty* UnderlyingProperty = EnumProperty->GetUnderlyingProperty();
88   Вызывает check(UnderlyingProperty)
90   Если (RequestedEnum != EnumProperty->GetEnum())
92     Возвращает EPropertyBagResult::TypeMismatch
95   Записывает в OutValue значение static_cast<uint8>(UnderlyingProperty->GetUnsignedIntPropertyValue(Address))
96   Возвращает EPropertyBagResult::Success
98 Иначе
98   Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(InProperty))
100     Если (RequestedEnum != ByteProperty->Enum)
102       Возвращает EPropertyBagResult::TypeMismatch
104     Записывает в OutValue значение ByteProperty->GetPropertyValue(Address)
105     Возвращает EPropertyBagResult::Success
107   Иначе
109     Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-337436"></a>

## UE::UAF::Private::GetPropertyValueAsStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 113 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyValueAsStruct(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UScriptStruct * RequestedStruct,uint8 * OutValue)
```

AST · строки 113–136

```
115 Вызывает check(Address != nullptr)
116 Вызывает check(InProperty != nullptr)
118 Если (InValueType != EPropertyBagPropertyType::Struct)
120   Возвращает EPropertyBagResult::TypeMismatch
123 Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(InProperty);
124 Вызывает check(StructProperty->Struct)
125 Вызывает check(RequestedStruct)
127 Если (CanCastTo(StructProperty->Struct, RequestedStruct) == false)
129   Возвращает EPropertyBagResult::TypeMismatch
133 Вызывает RequestedStruct->CopyScriptStruct(OutValue, Address, 1)
135 Возвращает EPropertyBagResult::Success
```

<a id="sym-337437"></a>

## UE::UAF::Private::GetPropertyValueAsObject

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 138 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyValueAsObject(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UClass * RequestedClass,UObject * & OutValue)
```

AST · строки 138–162

```
140 Вызывает check(Address != nullptr)
141 Вызывает check(InProperty != nullptr)
143 Если (InValueType != EPropertyBagPropertyType::Object && InValueType != EPropertyBagPropertyType::SoftObject && InValueType != EPropertyBagPropertyType::Class && InValueType != EPropertyBagPropertyType::SoftClass)
148   Возвращает EPropertyBagResult::TypeMismatch
151 Объявляет — const FObjectPropertyBase* ObjectProperty = CastFieldChecked<FObjectPropertyBase>(InProperty);
152 Вызывает check(ObjectProperty->PropertyClass)
154 Если (RequestedClass != nullptr && CanCastTo(ObjectProperty->PropertyClass, RequestedClass) == false)
156   Возвращает EPropertyBagResult::TypeMismatch
159 Записывает в OutValue значение ObjectProperty->GetObjectPropertyValue(Address)
161 Возвращает EPropertyBagResult::Success
```

<a id="sym-337438"></a>

## UE::UAF::Private::GetPropertyValueAsSoftPath

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 164 · function

```
EPropertyBagResult UE::UAF::Private::GetPropertyValueAsSoftPath(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,FSoftObjectPath & OutValue)
```

AST · строки 164–181

```
166 Вызывает check(Address != nullptr)
167 Вызывает check(InProperty != nullptr)
169 Если (InValueType != EPropertyBagPropertyType::SoftObject && InValueType != EPropertyBagPropertyType::SoftClass)
172   Возвращает EPropertyBagResult::TypeMismatch
175 Объявляет — const FSoftObjectProperty* SoftObjectProperty = CastFieldChecked<FSoftObjectProperty>(InProperty);
176 Вызывает check(SoftObjectProperty->PropertyClass)
178 Записывает в OutValue значение SoftObjectProperty->GetPropertyValue(Address).ToSoftObjectPath()
180 Возвращает EPropertyBagResult::Success
```

<a id="sym-337439"></a>

## UE::UAF::Private::GetValueBool

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 183 · function

```
EPropertyBagResult UE::UAF::Private::GetValueBool(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,bool & OutValue)
```

AST · строки 183–192

```
185 Объявляет — int64 ReturnValue = 0;
186 Объявляет — const EPropertyBagResult Result = GetPropertyAsInt64(InProperty, InValueType, Address, ReturnValue);
187 Если (Result == EPropertyBagResult::Success)
189   Записывает в OutValue значение ReturnValue != 0
191 Возвращает Result
```

<a id="sym-337440"></a>

## UE::UAF::Private::GetValueByte

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 194 · function

```
EPropertyBagResult UE::UAF::Private::GetValueByte(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,uint8 & OutValue)
```

AST · строки 194–203

```
196 Объявляет — uint64 ReturnValue = 0;
197 Объявляет — const EPropertyBagResult Result = GetPropertyAsUInt64(InProperty, InValueType, Address, ReturnValue);
198 Если (Result == EPropertyBagResult::Success)
200   Записывает в OutValue значение static_cast<uint8>(ReturnValue)
202 Возвращает Result
```

<a id="sym-337441"></a>

## UE::UAF::Private::GetValueInt32

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 205 · function

```
EPropertyBagResult UE::UAF::Private::GetValueInt32(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,int32 & OutValue)
```

AST · строки 205–214

```
207 Объявляет — int64 ReturnValue = 0;
208 Объявляет — const EPropertyBagResult Result = GetPropertyAsInt64(InProperty, InValueType, Address, ReturnValue);
209 Если (Result == EPropertyBagResult::Success)
211   Записывает в OutValue значение static_cast<int32>(ReturnValue)
213 Возвращает Result
```

<a id="sym-337442"></a>

## UE::UAF::Private::GetValueUInt32

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 216 · function

```
EPropertyBagResult UE::UAF::Private::GetValueUInt32(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,uint32 & OutValue)
```

AST · строки 216–225

```
218 Объявляет — uint64 ReturnValue = 0;
219 Объявляет — const EPropertyBagResult Result = GetPropertyAsUInt64(InProperty, InValueType, Address, ReturnValue);
220 Если (Result == EPropertyBagResult::Success)
222   Записывает в OutValue значение static_cast<uint32>(ReturnValue)
224 Возвращает Result
```

<a id="sym-337443"></a>

## UE::UAF::Private::GetValueInt64

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 227 · function

```
EPropertyBagResult UE::UAF::Private::GetValueInt64(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,int64 & OutValue)
```

Возвращает результат GetPropertyAsInt64 с аргументами InProperty, InValueType, Address, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает GetPropertyAsInt64(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337444"></a>

## UE::UAF::Private::GetValueUInt64

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 232 · function

```
EPropertyBagResult UE::UAF::Private::GetValueUInt64(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,uint64 & OutValue)
```

Возвращает результат GetPropertyAsUInt64 с аргументами InProperty, InValueType, Address, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает GetPropertyAsUInt64(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337445"></a>

## UE::UAF::Private::GetValueFloat

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 237 · function

```
EPropertyBagResult UE::UAF::Private::GetValueFloat(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,float & OutValue)
```

AST · строки 237–246

```
239 Объявляет — double ReturnValue = 0;
240 Объявляет — const EPropertyBagResult Result = GetPropertyAsDouble(InProperty, InValueType, Address, ReturnValue);
241 Если (Result == EPropertyBagResult::Success)
243   Записывает в OutValue значение static_cast<float>(ReturnValue)
245 Возвращает Result
```

<a id="sym-337446"></a>

## UE::UAF::Private::GetValueDouble

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 248 · function

```
EPropertyBagResult UE::UAF::Private::GetValueDouble(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,double & OutValue)
```

Возвращает результат GetPropertyAsDouble с аргументами InProperty, InValueType, Address, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает GetPropertyAsDouble(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337447"></a>

## UE::UAF::Private::GetValueName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 253 · function

```
EPropertyBagResult UE::UAF::Private::GetValueName(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,FName & OutValue)
```

AST · строки 253–256

```
255 Возвращает GetPropertyValue<FName, FNameProperty>(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337448"></a>

## UE::UAF::Private::GetValueString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 258 · function

```
EPropertyBagResult UE::UAF::Private::GetValueString(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,FString & OutValue)
```

AST · строки 258–261

```
260 Возвращает GetPropertyValue<FString, FStrProperty>(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337449"></a>

## UE::UAF::Private::GetValueText

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 263 · function

```
EPropertyBagResult UE::UAF::Private::GetValueText(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,FText & OutValue)
```

AST · строки 263–266

```
265 Возвращает GetPropertyValue<FText, FTextProperty>(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337450"></a>

## UE::UAF::Private::GetValueEnum

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 268 · function

```
EPropertyBagResult UE::UAF::Private::GetValueEnum(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UEnum * RequestedEnum,uint8 & OutValue)
```

Возвращает результат GetPropertyValueAsEnum с аргументами InProperty, InValueType, Address, RequestedEnum, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает GetPropertyValueAsEnum(InProperty, InValueType, Address, RequestedEnum, OutValue)
```

<a id="sym-337451"></a>

## UE::UAF::Private::GetValueStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 273 · function

```
EPropertyBagResult UE::UAF::Private::GetValueStruct(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UScriptStruct * RequestedStruct,uint8 * OutValue)
```

Возвращает результат GetPropertyValueAsStruct с аргументами InProperty, InValueType, Address, RequestedStruct, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает GetPropertyValueAsStruct(InProperty, InValueType, Address, RequestedStruct, OutValue)
```

<a id="sym-337452"></a>

## UE::UAF::Private::GetValueObject

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 278 · function

```
EPropertyBagResult UE::UAF::Private::GetValueObject(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UClass * RequestedClass,UObject * & OutValue)
```

Возвращает результат GetPropertyValueAsObject с аргументами InProperty, InValueType, Address, RequestedClass, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает GetPropertyValueAsObject(InProperty, InValueType, Address, RequestedClass, OutValue)
```

<a id="sym-337453"></a>

## UE::UAF::Private::GetValueClass

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 283 · function

```
EPropertyBagResult UE::UAF::Private::GetValueClass(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,const UClass * RequestedClass,UClass * & OutValue)
```

AST · строки 283–302

```
285 Объявляет — UObject* ReturnValue = nullptr;
286 Объявляет — const EPropertyBagResult Result = GetPropertyValueAsObject(InProperty, InValueType, Address, nullptr, ReturnValue);
287 Если (Result != EPropertyBagResult::Success)
289   Возвращает Result
291 Объявляет — UClass* Class = Cast<UClass>(ReturnValue);
292 Если (Class == nullptr && ReturnValue != nullptr)
294   Возвращает EPropertyBagResult::TypeMismatch
296 Если (CanCastTo(Class, RequestedClass) == false)
298   Возвращает EPropertyBagResult::TypeMismatch
300 Записывает в OutValue значение Class
301 Возвращает Result
```

<a id="sym-337454"></a>

## UE::UAF::Private::GetValueSoftPath

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 304 · function

```
EPropertyBagResult UE::UAF::Private::GetValueSoftPath(const FProperty * InProperty,EPropertyBagPropertyType InValueType,const void * Address,FSoftObjectPath & OutValue)
```

Возвращает результат GetPropertyValueAsSoftPath с аргументами InProperty, InValueType, Address, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает GetPropertyValueAsSoftPath(InProperty, InValueType, Address, OutValue)
```

<a id="sym-337455"></a>

## UE::UAF::Private::GetVariableFromMismatchedValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 309 · function

```
EPropertyBagResult UE::UAF::Private::GetVariableFromMismatchedValueType(const FProperty * InProperty,const FAnimNextParamType & InSrcType,const FAnimNextParamType & InDestType,const uint8 * InAddress,uint8 * OutResult)
```

AST · строки 309–352

```
311 Вызывает check(InSrcType != InDestType)
313 Выбор ветви — switch (InDestType.GetValueType())
315   Ветка EPropertyBagPropertyType::Bool
316     Возвращает GetValueBool(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<bool*>(OutResult))
317   Ветка EPropertyBagPropertyType::Byte
318     Возвращает GetValueByte(InProperty, InSrcType.GetValueType(), InAddress, *OutResult)
319   Ветка EPropertyBagPropertyType::Int32
320     Возвращает GetValueInt32(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<int32*>(OutResult))
321   Ветка EPropertyBagPropertyType::Int64
322     Возвращает GetValueInt64(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<int64*>(OutResult))
323   Ветка EPropertyBagPropertyType::Float
324     Возвращает GetValueFloat(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<float*>(OutResult))
325   Ветка EPropertyBagPropertyType::Double
326     Возвращает GetValueDouble(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<double*>(OutResult))
327   Ветка EPropertyBagPropertyType::Name
328     Возвращает GetValueName(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<FName*>(OutResult))
329   Ветка EPropertyBagPropertyType::String
330     Возвращает GetValueString(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<FString*>(OutResult))
331   Ветка EPropertyBagPropertyType::Text
332     Возвращает GetValueText(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<FText*>(OutResult))
333   Ветка EPropertyBagPropertyType::Enum
334     Возвращает GetValueEnum(InProperty, InSrcType.GetValueType(), InAddress, CastChecked<UEnum>(InDestType.GetValueTypeObject()), *OutResult)
335   Ветка EPropertyBagPropertyType::Struct
336     Возвращает GetValueStruct(InProperty, InSrcType.GetValueType(), InAddress, CastChecked<UScriptStruct>(InDestType.GetValueTypeObject()), OutResult)
337   Ветка EPropertyBagPropertyType::Object
338     Возвращает GetValueObject(InProperty, InSrcType.GetValueType(), InAddress, CastChecked<UClass>(InDestType.GetValueTypeObject()), *reinterpret_cast<UObject**>(OutResult))
339   Ветка EPropertyBagPropertyType::SoftObject
340     Возвращает GetValueSoftPath(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<FSoftObjectPath*>(OutResult))
341   Ветка EPropertyBagPropertyType::Class
342     Возвращает GetValueClass(InProperty, InSrcType.GetValueType(), InAddress, CastChecked<UClass>(InDestType.GetValueTypeObject()), *reinterpret_cast<UClass**>(OutResult))
343   Ветка EPropertyBagPropertyType::SoftClass
344     Возвращает GetValueSoftPath(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<FSoftObjectPath*>(OutResult))
345   Ветка EPropertyBagPropertyType::UInt32
346     Возвращает GetValueUInt32(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<uint32*>(OutResult))
347   Ветка EPropertyBagPropertyType::UInt64
348     Возвращает GetValueUInt64(InProperty, InSrcType.GetValueType(), InAddress, *reinterpret_cast<uint64*>(OutResult))
349   Ветка default
350     Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-337456"></a>

## UE::UAF::Private::GetVariableFromMismatchedArrayType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 354 · function

```
EPropertyBagResult UE::UAF::Private::GetVariableFromMismatchedArrayType(const FProperty * InProperty,const FAnimNextParamType & InSrcType,const FAnimNextParamType & InDestType,const uint8 * InAddress,uint8 * OutResult)
```

AST · строки 354–385

```
356 Объявляет — const FArrayProperty* ArrayProperty = CastFieldChecked<FArrayProperty>(InProperty);
357 Объявляет — const FProperty* ElementProperty = ArrayProperty->Inner;
358 Объявляет — FAnimNextParamType SrcValueType(InSrcType.GetValueType(), FAnimNextParamType::EContainerType::None, InSrcType.GetValueTypeObject());
359 Объявляет — FAnimNextParamType DestValueType(InDestType.GetValueType(), FAnimNextParamType::EContainerType::None, InDestType.GetValueTypeObject());
360 Вызывает check(SrcValueType != DestValueType)
362 Объявляет — const TScriptArray<FHeapAllocator>* SrcArray = reinterpret_cast<const TScriptArray<FHeapAllocator>*>(InAddress);
363 Объявляет — TScriptArray<FHeapAllocator>* DestArray = reinterpret_cast<TScriptArray<FHeapAllocator>*>(OutResult);
365 Объявляет — const int32 NumElements = SrcArray->Num();
366 Объявляет — const size_t SrcValueTypeSize = InSrcType.GetValueTypeSize();
367 Объявляет — const size_t DestValueTypeSize = InDestType.GetValueTypeSize();
368 Объявляет — const size_t DestValueTypeAlignment = InDestType.GetAlignment();
371 Вызывает DestArray->SetNumUninitialized(NumElements, DestValueTypeSize, DestValueTypeAlignment)
374 Объявляет — bool bSucceeded = true;
375 Объявляет — const uint8* SrcElement = static_cast<const uint8*>(SrcArray->GetData());
376 Объявляет — uint8* DestElement = static_cast<uint8*>(DestArray->GetData());
377 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
379   Обновляет bSucceeded операцией &= с (GetVariableFromMismatchedValueType(ElementProperty, SrcValueType, DestValueType, SrcElement, DestElement) == EPropertyBagResult::Success)
380   Обновляет SrcElement операцией += с SrcValueTypeSize
381   Обновляет DestElement операцией += с DestValueTypeSize
384 Возвращает bSucceeded ? EPropertyBagResult::Success : EPropertyBagResult::TypeMismatch
```

<a id="sym-337457"></a>

## UE::UAF::Private::GetVariableFromMismatchedType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 387 · function

```
EPropertyBagResult UE::UAF::Private::GetVariableFromMismatchedType(const FProperty * InProperty,const FAnimNextParamType & InSrcType,const FAnimNextParamType & InDestType,const uint8 * InAddress,uint8 * OutResult)
```

AST · строки 387–406

```
389 Выбор ветви — switch (InSrcType.GetContainerType())
391   Ветка EPropertyBagContainerType::None
392     Если (InDestType.GetContainerType() == EPropertyBagContainerType::None)
394       Возвращает GetVariableFromMismatchedValueType(InProperty, InSrcType, InDestType, InAddress, OutResult)
396     Возвращает EPropertyBagResult::TypeMismatch
397   Ветка EPropertyBagContainerType::Array
398     Если (InDestType.GetContainerType() == EPropertyBagContainerType::Array)
400       Возвращает GetVariableFromMismatchedArrayType(InProperty, InSrcType, InDestType, InAddress, OutResult)
402     Возвращает EPropertyBagResult::TypeMismatch
403   Ветка default
404     Возвращает EPropertyBagResult::TypeMismatch
```

<a id="sym-337458"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 409 · function

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer(const FUAFAssetInstance & InHostInstance,const UScriptStruct * InStruct,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides,int32 InOverridesIndex)
```

AST · строки 409–421

```
410 Инициализирует — : HostInstance(&InHostInstance)
412 Вызывает AssetOrStructData.Set<FStructType>(InStruct)
413 Записывает в StructDataCache значение UE::UAF::FStructDataCache::GetStructInfo(InStruct)
414 Записывает в NumVariables значение StructDataCache->GetProperties().Num()
415 Вызывает VariablesContainer.Set<FInstancedStruct>(FInstancedStruct())
416 Вызывает VariablesContainer.Get<FInstancedStruct>().InitializeAs(InStruct)
418 Записывает в Overrides значение InOverrides
419 Записывает в OverridesIndex значение InOverridesIndex
420 Вызывает ResolveOverrides()
```

<a id="sym-337459"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 423 · function

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer(const FUAFAssetInstance & InHostInstance,const UUAFRigVMAsset * InAsset,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides,int32 InOverridesIndex)
```

AST · строки 423–433

```
424 Инициализирует — : HostInstance(&InHostInstance)
426 Вызывает AssetOrStructData.Set<FAssetType>(InAsset)
427 Записывает в NumVariables значение InAsset->GetVariableDefaults().GetNumPropertiesInBag()
428 Вызывает VariablesContainer.Set<FInstancedPropertyBag>(InAsset->GetVariableDefaults())
430 Записывает в Overrides значение InOverrides
431 Записывает в OverridesIndex значение InOverridesIndex
432 Вызывает ResolveOverrides()
```

<a id="sym-337460"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 435 · function

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer(const FUAFAssetInstance & InHostInstance,const IRigVMRuntimeAssetInterface * InAsset,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides,int32 InOverridesIndex)
```

AST · строки 435–463

```
436 Инициализирует — : HostInstance(&InHostInstance)
438 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(InAsset)->GetExternalVariables();
439 Объявляет — FInstancedPropertyBag DefaultProperties;
441 Перебор — for (const FRigVMExternalVariable& Variable : ExternalVariables)
444   Вызывает DefaultProperties.AddProperty(Variable.GetName(), Variable.GetProperty())
447   Вызывает DefaultProperties.SetValue(Variable.GetName(), Variable.GetProperty(), InAsset->GetVariablesMemory())
450 Записывает в NumVariables значение DefaultProperties.GetNumPropertiesInBag()
453 Вызывает VariablesContainer.Set<FInstancedPropertyBag>(MoveTemp(DefaultProperties))
455 Объявляет — const UObject* InterfaceObject = Cast< const UObject>(InAsset);
456 Объявляет — TScriptInterface<const IRigVMRuntimeAssetInterface> Interface = InterfaceObject;
457 Вызывает AssetOrStructData.Set<FRigVMAssetType>(Interface)
459 Записывает в Overrides значение InOverrides
460 Записывает в OverridesIndex значение InOverridesIndex
461 Вызывает ResolveOverrides()
```

<a id="sym-337461"></a>

## FUAFInstanceVariableContainer::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 466 · function

```
EPropertyBagResult FUAFInstanceVariableContainer::GetVariable(int32 InVariableIndex,const FAnimNextParamType & InType,TArrayView<uint8> OutResult) const
```

AST · строки 466–533

```
468 Объявляет — using namespace UE::UAF;
470 Объявляет — const bool bHasOverrides = ResolvedOverrides.Num() > 0;
471 Объявляет — FAnimNextParamType FoundType;
472 Объявляет — const uint8* Memory = nullptr;
473 Объявляет — const FProperty* Property = nullptr;
474 Выбор ветви — switch (VariablesContainer.GetIndex())
476   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
478     Объявляет — const FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
480     Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
482     Вызывает check(PropertyBag != nullptr)
483     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag->GetPropertyDescs();
484     Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[InVariableIndex];
485     Записывает в FoundType значение FAnimNextParamType::FromPropertyBagPropertyDesc(Desc)
486     Записывает в Property значение Desc.CachedProperty
487     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
489       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
491     Иначе
493       Записывает в Memory значение Desc.CachedProperty->ContainerPtrToValuePtr<uint8>(Variables.GetValue().GetMemory())
495     Выходит из ближайшего цикла или switch — break;
497   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
499     Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = StructDataCache->GetProperties()[InVariableIndex];
500     Записывает в FoundType значение PropertyInfo.Type
501     Записывает в Property значение PropertyInfo.Property
502     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
504       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
506     Иначе
508       Объявляет — const FInstancedStruct& Variables = VariablesContainer.Get<FInstancedStruct>();
509       Записывает в Memory значение Property->ContainerPtrToValuePtr<uint8>(Variables.GetMemory())
511     Выходит из ближайшего цикла или switch — break;
513   Ветка default
514     Вызывает checkNoEntry()
515     Выходит из ближайшего цикла или switch — break;
518 Если (FoundType != InType)
520   Возвращает Private::GetVariableFromMismatchedType(Property, FoundType, InType, Memory, OutResult.GetData())
523 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
525   Записывает в *reinterpret_cast<bool*>(OutResult.GetData()) значение BoolProperty->GetPropertyValue(Memory)
527 Иначе
529   Вызывает Property->CopyCompleteValue(OutResult.GetData(), Memory)
532 Возвращает EPropertyBagResult::Success
```

<a id="sym-337462"></a>

## FUAFInstanceVariableContainer::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 535 · function

```
EPropertyBagResult FUAFInstanceVariableContainer::AccessVariable(int32 InVariableIndex,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult)
```

AST · строки 535–599

```
537 Объявляет — using namespace UE::UAF;
539 Объявляет — const bool bHasOverrides = ResolvedOverrides.Num() > 0;
540 Объявляет — FAnimNextParamType FoundType;
541 Объявляет — uint8* Memory = nullptr;
542 Объявляет — const FProperty* Property = nullptr;
543 Выбор ветви — switch (VariablesContainer.GetIndex())
545   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
547     Объявляет — FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
549     Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
551     Вызывает check(PropertyBag != nullptr)
552     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag->GetPropertyDescs();
553     Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[InVariableIndex];
554     Записывает в FoundType значение FAnimNextParamType::FromPropertyBagPropertyDesc(Desc)
555     Записывает в Property значение Desc.CachedProperty
556     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
558       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
560     Иначе
562       Записывает в Memory значение Desc.CachedProperty->ContainerPtrToValuePtr<uint8>(Variables.GetMutableValue().GetMemory())
564     Выходит из ближайшего цикла или switch — break;
566   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
568     Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = StructDataCache->GetProperties()[InVariableIndex];
569     Записывает в Property значение PropertyInfo.Property
570     Записывает в FoundType значение PropertyInfo.Type
571     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
573       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
575     Иначе
577       Объявляет — FInstancedStruct& Variables = VariablesContainer.Get<FInstancedStruct>();
578       Записывает в Memory значение PropertyInfo.Property->ContainerPtrToValuePtr<uint8>(Variables.GetMutableMemory())
580     Выходит из ближайшего цикла или switch — break;
582   Ветка default
583     Вызывает checkNoEntry()
584     Выходит из ближайшего цикла или switch — break;
587 Если (FoundType != InType)
589   Возвращает EPropertyBagResult::TypeMismatch
592 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
594   Вызывает ensureMsgf(BoolProperty->IsNativeBool(), TEXT("Warning: Accessing non-native bool via AccessVariable will result in incorrect results"))
597 Записывает в OutResult значение TArrayView<uint8>(Memory, FoundType.GetSize())
598 Возвращает EPropertyBagResult::Success
```

<a id="sym-337463"></a>

## FUAFInstanceVariableContainer::AccessVariableUnchecked

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 601 · function

```
void FUAFInstanceVariableContainer::AccessVariableUnchecked(int32 InVariableIndex,const FProperty * & OutProperty,TArrayView<uint8> & OutResult)
```

AST · строки 601–657

```
603 Объявляет — using namespace UE::UAF;
605 Объявляет — const bool bHasOverrides = ResolvedOverrides.Num() > 0;
606 Объявляет — int32 Size = 0;
607 Объявляет — uint8* Memory = nullptr;
608 Выбор ветви — switch (VariablesContainer.GetIndex())
610   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
612     Объявляет — FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
613     Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
615     Вызывает check(PropertyBag != nullptr)
616     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag->GetPropertyDescs();
617     Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[InVariableIndex];
618     Записывает в OutProperty значение Desc.CachedProperty
619     Записывает в Size значение Desc.CachedProperty->GetElementSize()
620     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
622       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
624     Иначе
626       Записывает в Memory значение Desc.CachedProperty->ContainerPtrToValuePtr<uint8>(Variables.GetMutableValue().GetMemory())
628     Выходит из ближайшего цикла или switch — break;
630   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
632     Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = StructDataCache->GetProperties()[InVariableIndex];
633     Записывает в OutProperty значение PropertyInfo.Property
634     Записывает в Size значение PropertyInfo.Property->GetElementSize()
635     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
637       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
639     Иначе
641       Объявляет — FInstancedStruct& Variables = VariablesContainer.Get<FInstancedStruct>();
642       Записывает в Memory значение PropertyInfo.Property->ContainerPtrToValuePtr<uint8>(Variables.GetMutableMemory())
644     Выходит из ближайшего цикла или switch — break;
646   Ветка default
647     Вызывает checkNoEntry()
648     Выходит из ближайшего цикла или switch — break;
651 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(OutProperty))
653   Вызывает ensureMsgf(BoolProperty->IsNativeBool(), TEXT("Warning: Accessing non-native bool via AccessVariable will result in incorrect results"))
656 Записывает в OutResult значение TArrayView<uint8>(Memory, Size)
```

<a id="sym-337464"></a>

## FUAFInstanceVariableContainer::GetFName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 659 · function

```
FName FUAFInstanceVariableContainer::GetFName() const
```

AST · строки 659–681

```
661 Выбор ветви — switch (AssetOrStructData.GetIndex())
663   Ветка FAssetOrStructType::IndexOfType<FAssetType>()
665     Возвращает AssetOrStructData.Get<FAssetType>().GetFName()
667   Ветка FAssetOrStructType::IndexOfType<FRigVMAssetType>()
669     Возвращает AssetOrStructData.Get<FRigVMAssetType>().GetObject()->GetFName()
671   Ветка FAssetOrStructType::IndexOfType<FStructType>()
673     Возвращает AssetOrStructData.Get<FStructType>().GetFName()
675   Ветка default
676     Вызывает checkNoEntry()
677     Выходит из ближайшего цикла или switch — break;
680 Возвращает NAME_None
```

<a id="sym-337465"></a>

## FUAFInstanceVariableContainer::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 683 · function

```
EPropertyBagResult FUAFInstanceVariableContainer::SetVariable(int32 InVariableIndex,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

AST · строки 683–748

```
685 Объявляет — using namespace UE::UAF;
687 Объявляет — const bool bHasOverrides = ResolvedOverrides.Num() > 0;
688 Объявляет — FAnimNextParamType FoundType;
689 Объявляет — uint8* Memory = nullptr;
690 Объявляет — const FProperty* Property = nullptr;
691 Выбор ветви — switch (VariablesContainer.GetIndex())
693   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
695     Объявляет — FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
696     Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
698     Вызывает check(PropertyBag != nullptr)
699     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag->GetPropertyDescs();
700     Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[InVariableIndex];
701     Записывает в FoundType значение FAnimNextParamType::FromPropertyBagPropertyDesc(Desc)
702     Записывает в Property значение Desc.CachedProperty
703     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
705       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
707     Иначе
709       Записывает в Memory значение Desc.CachedProperty->ContainerPtrToValuePtr<uint8>(Variables.GetMutableValue().GetMemory())
711     Выходит из ближайшего цикла или switch — break;
713   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
715     Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = StructDataCache->GetProperties()[InVariableIndex];
716     Записывает в FoundType значение PropertyInfo.Type
717     Записывает в Property значение PropertyInfo.Property
718     Если (bHasOverrides && ResolvedOverrides[InVariableIndex] != nullptr)
720       Записывает в Memory значение ResolvedOverrides[InVariableIndex]
722     Иначе
724       Объявляет — FInstancedStruct& Variables = VariablesContainer.Get<FInstancedStruct>();
725       Записывает в Memory значение Property->ContainerPtrToValuePtr<uint8>(Variables.GetMutableMemory())
727     Выходит из ближайшего цикла или switch — break;
729   Ветка default
730     Вызывает checkNoEntry()
731     Выходит из ближайшего цикла или switch — break;
734 Если (FoundType != InType)
736   Возвращает Private::GetVariableFromMismatchedType(Property, FoundType, InType, InNewValue.GetData(), Memory)
739 Если (const FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
741   Вызывает BoolProperty->SetPropertyValue(Memory, *reinterpret_cast<const bool*>(InNewValue.GetData()))
743 Иначе
745   Вызывает Property->CopyCompleteValue(Memory, InNewValue.GetData())
747 Возвращает EPropertyBagResult::Success
```

<a id="sym-337466"></a>

## FUAFInstanceVariableContainer::GetAllVariablesOfType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 750 · function

```
void FUAFInstanceVariableContainer::GetAllVariablesOfType(const FAnimNextParamType & InType,TArray<FAnimNextVariableReference> & OutVariables) const
```

AST · строки 750–807

```
752 Объявляет — using namespace UE::UAF;
754 Если (NumVariables == 0)
756   Завершает вызов без значения
759 Выбор ветви — switch (VariablesContainer.GetIndex())
761   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
763     Объявляет — const FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
764     Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
764     Операция — ;
765     Объявляет — const UObject* OwnerObject = nullptr;
767     Если (AssetOrStructData.IsType<FAssetType>())
769       Объявляет — const FAssetType& Asset = AssetOrStructData.Get<FAssetType>();
770       Записывает в OwnerObject значение Asset
772     Иначе
772       Если (AssetOrStructData.IsType<FRigVMAssetType>())
774         Объявляет — FRigVMAssetType AssetInterface = AssetOrStructData.Get<FRigVMAssetType>();
775         Вызывает check(AssetInterface.GetObject())
776         Записывает в OwnerObject значение AssetInterface.GetObject()
779     Вызывает check(PropertyBag != nullptr)
780     Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
782       Если (Desc.ValueType == InType.GetValueType() && Desc.ContainerTypes.GetFirstContainerType() == InType.GetContainerType() && Desc.ValueTypeObject == InType.GetValueTypeObject())
786         Вызывает OutVariables.Add(FAnimNextVariableReference::FromName(Desc.Name, OwnerObject))
789     Выходит из ближайшего цикла или switch — break;
791   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
793     Объявляет — const UScriptStruct* Struct = AssetOrStructData.Get<FStructType>();
794     Перебор — for (const FStructDataCache::FPropertyInfo& PropertyInfo : StructDataCache->GetProperties())
796       Если (PropertyInfo.Type == InType)
798         Вызывает OutVariables.Add(FAnimNextVariableReference::FromName(PropertyInfo.Property->GetFName(), Struct))
801     Выходит из ближайшего цикла или switch — break;
803   Ветка default
804     Вызывает checkNoEntry()
805     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-337467"></a>

## FUAFInstanceVariableContainer::ForEachVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 809 · function

```
bool FUAFInstanceVariableContainer::ForEachVariable(TFunctionRef<bool (FName,const FAnimNextParamType &,int32)> InFunction,int32 & InOutVariableIndex) const
```

AST · строки 809–853

```
811 Объявляет — using namespace UE::UAF;
813 Если (NumVariables == 0)
815   Возвращает true
818 Выбор ветви — switch (VariablesContainer.GetIndex())
820   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
822     Объявляет — const UPropertyBag* PropertyBag = VariablesContainer.Get<FInstancedPropertyBag>().GetPropertyBagStruct();
824     Вызывает check(PropertyBag != nullptr)
825     Перебор — for (const FPropertyBagPropertyDesc& Desc : PropertyBag->GetPropertyDescs())
827       Если (!InFunction(Desc.Name, FAnimNextParamType::FromPropertyBagPropertyDesc(Desc), InOutVariableIndex))
829         Возвращает false
831       Операция — InOutVariableIndex++
833     Выходит из ближайшего цикла или switch — break;
835   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
837     Перебор — for (const FStructDataCache::FPropertyInfo& PropertyInfo : StructDataCache->GetProperties())
839       Если (!InFunction(PropertyInfo.Property->GetFName(), PropertyInfo.Type, InOutVariableIndex))
841         Возвращает false
843       Операция — InOutVariableIndex++
845     Выходит из ближайшего цикла или switch — break;
847   Ветка default
848     Вызывает checkNoEntry()
849     Выходит из ближайшего цикла или switch — break;
852 Возвращает true
```

<a id="sym-337468"></a>

## FUAFInstanceVariableContainer::GetVariableType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 855 · function

```
FAnimNextParamType FUAFInstanceVariableContainer::GetVariableType(int32 InVariableIndex) const
```

AST · строки 855–881

```
857 Объявляет — using namespace UE::UAF;
859 Выбор ветви — switch (VariablesContainer.GetIndex())
861   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
863     Объявляет — const FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
864     Объявляет — const UPropertyBag* PropertyBag = Variables.GetPropertyBagStruct();
866     Вызывает check(PropertyBag != nullptr)
867     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag->GetPropertyDescs();
868     Возвращает FAnimNextParamType::FromPropertyBagPropertyDesc(Descs[InVariableIndex])
870   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
872     Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = StructDataCache->GetProperties()[InVariableIndex];
873     Возвращает PropertyInfo.Type
875   Ветка default
876     Вызывает checkNoEntry()
877     Выходит из ближайшего цикла или switch — break;
880 Возвращает FAnimNextParamType()
```

<a id="sym-337469"></a>

## FUAFInstanceVariableContainer::ResolveOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 883 · function

```
void FUAFInstanceVariableContainer::ResolveOverrides()
```

AST · строки 883–1001

```
885 Объявляет — using namespace UE::UAF;
887 Объявляет — TSharedPtr<const FVariableOverridesCollection> PinnedOverrides = Overrides.Pin();
888 Если (!PinnedOverrides.IsValid())
890   Вызывает ResolvedOverrides.Reset()
891   Завершает вызов без значения
894 Вызывает check(PinnedOverrides->Collection.IsValidIndex(OverridesIndex))
897 Вызывает ResolvedOverrides.SetNumZeroed(NumVariables, EAllowShrinking::No)
899 Выбор ветви — switch (AssetOrStructData.GetIndex())
901   Ветка FAssetOrStructType::IndexOfType<FAssetType>()
903     Объявляет — const UUAFRigVMAsset* Asset = AssetOrStructData.Get<FAssetType>();
904     Объявляет — const FInstancedPropertyBag& PropertyBag = Asset->GetVariableDefaults();
905     Вызывает checkf(Asset == PinnedOverrides->Collection[OverridesIndex].AssetOrStructData.Get<FAssetType>(), TEXT("Variable overrides asset does not match"))
906     Объявляет — TConstArrayView<FVariableOverrides::FOverride> OverridesView = PinnedOverrides->Collection[OverridesIndex].Overrides;
907     Объявляет — const int32 NumOverrides = OverridesView.Num();
908     Цикл — for (int32 OverrideIndex = 0; OverrideIndex < NumOverrides; ++OverrideIndex)
910       Объявляет — const FVariableOverrides::FOverride& Override = OverridesView[OverrideIndex];
911       Объявляет — const FPropertyBagPropertyDesc* Desc = PropertyBag.FindPropertyDescByName(Override.Name);
912       Если (Desc == nullptr)
914         Вызывает ensureMsgf(false, TEXT("Variable not found"))
915         Переходит к следующей итерации — continue;
917       Если (Override.Type != FAnimNextParamType::FromPropertyBagPropertyDesc(*Desc))
919         Вызывает ensureMsgf(false, TEXT("Variable type does not match"))
920         Переходит к следующей итерации — continue;
922       Объявляет — int32 VariableIndex = Desc - PropertyBag.GetPropertyBagStruct()->GetPropertyDescs().GetData();
923       Записывает в ResolvedOverrides[VariableIndex] значение Override.Memory
925     Выходит из ближайшего цикла или switch — break;
927   Ветка FAssetOrStructType::IndexOfType<FStructType>()
929     Объявляет — const UScriptStruct* Struct = AssetOrStructData.Get<FStructType>();
930     Вызывает check(StructDataCache.IsValid())
931     Вызывает checkf(Struct == PinnedOverrides->Collection[OverridesIndex].AssetOrStructData.Get<FVariableOverrides::FStructType>(), TEXT("Variable overrides struct does not match"))
932     Объявляет — TConstArrayView<FVariableOverrides::FOverride> OverridesView = PinnedOverrides->Collection[OverridesIndex].Overrides;
933     Объявляет — const int32 NumOverrides = OverridesView.Num();
934     Цикл — for (int32 OverrideIndex = 0; OverrideIndex < NumOverrides; ++OverrideIndex)
936       Объявляет — const FVariableOverrides::FOverride& Override = OverridesView[OverrideIndex];
937       Объявляет — int32 PropertyIndex = StructDataCache->GetProperties().IndexOfByPredicate([&Override](const FStructDataCache::FPropertyInfo& InPropertyInfo) { return Override.Name == InPropertyInfo.Property->GetFName(); });
941       Если (PropertyIndex == INDEX_NONE)
943         Вызывает ensureMsgf(false, TEXT("Variable not found"))
944         Переходит к следующей итерации — continue;
947       Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = StructDataCache->GetProperties()[PropertyIndex];
948       Вызывает check(PropertyInfo.Property != nullptr)
950       Если (Override.Type != PropertyInfo.Type)
952         Вызывает ensureMsgf(false, TEXT("Variable type does not match"))
953         Переходит к следующей итерации — continue;
955       Записывает в ResolvedOverrides[PropertyIndex] значение Override.Memory
957     Выходит из ближайшего цикла или switch — break;
959   Ветка FAssetOrStructType::IndexOfType<FRigVMAssetType>()
961     Объявляет — const IRigVMRuntimeAssetInterface* RigVMAsset = AssetOrStructData.Get<FRigVMAssetType>().GetInterface();
962     Вызывает checkf(RigVMAsset == PinnedOverrides->Collection[OverridesIndex].AssetOrStructData.Get<FVariableOverrides::FRigVMAssetType>().GetInterface(), TEXT("Variable overrides RigVMRuntimeAsset does not match"))
963     Объявляет — TConstArrayView<FVariableOverrides::FOverride> OverridesView = PinnedOverrides->Collection[OverridesIndex].Overrides;
964     Объявляет — const int32 NumOverrides = OverridesView.Num();
965     Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(RigVMAsset)->GetExternalVariables();
966     Цикл — for (int32 OverrideIndex = 0; OverrideIndex < NumOverrides; ++OverrideIndex)
968       Объявляет — const FVariableOverrides::FOverride& Override = OverridesView[OverrideIndex];
969       Объявляет — int32 VariableIndex = ExternalVariables.IndexOfByPredicate([&Override](const FRigVMExternalVariable& InVariable) { return InVariable.GetName() == Override.Name; });
974       Если (VariableIndex == INDEX_NONE)
976         Вызывает ensureMsgf(false, TEXT("Variable not found"))
977         Переходит к следующей итерации — continue;
980       Объявляет — const FProperty* Property = ExternalVariables[VariableIndex].GetProperty();
981       Если (Property == nullptr)
983         Вызывает ensureMsgf(false, TEXT("Property not found"))
984         Переходит к следующей итерации — continue;
987       Объявляет — FPropertyBagPropertyDesc Desc(Override.Name, Property);
988       Если (Override.Type != FAnimNextParamType::FromPropertyBagPropertyDesc(Desc))
990         Вызывает ensureMsgf(false, TEXT("Variable type does not match"))
991         Переходит к следующей итерации — continue;
993       Записывает в ResolvedOverrides[VariableIndex] значение Override.Memory
995     Выходит из ближайшего цикла или switch — break;
997   Ветка default
998     Вызывает checkNoEntry()
999     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-337470"></a>

## FUAFInstanceVariableContainer::ResolveOverrides::__anon176bdf310102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 938 · function

```
FUAFInstanceVariableContainer::ResolveOverrides::__anon176bdf310102(const FStructDataCache::FPropertyInfo& InPropertyInfo)
```

Лямбда AST · строки 938–940

```
937 Захват лямбды — [&Override]
939 Возвращает Override.Name == InPropertyInfo.Property->GetFName()
```

<a id="sym-337471"></a>

## FUAFInstanceVariableContainer::ResolveOverrides::__anon176bdf310202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 970 · function

```
FUAFInstanceVariableContainer::ResolveOverrides::__anon176bdf310202(const FRigVMExternalVariable& InVariable)
```

Лямбда AST · строки 970–972

```
969 Захват лямбды — [&Override]
971 Возвращает InVariable.GetName() == Override.Name
```

<a id="sym-337472"></a>

## FUAFInstanceVariableContainer::Migrate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 1004 · function

```
void FUAFInstanceVariableContainer::Migrate()
```

AST · строки 1004–1042

```
1006 Объявляет — using namespace UE::UAF;
1008 Выбор ветви — switch (AssetOrStructData.GetIndex())
1010   Ветка FAssetOrStructType::IndexOfType<FAssetType>()
1012     Объявляет — FInstancedPropertyBag& PropertyBag = VariablesContainer.Get<FInstancedPropertyBag>();
1013     Вызывает PropertyBag.MigrateToNewBagInstance(AssetOrStructData.Get<FAssetType>()->GetVariableDefaults())
1014     Записывает в NumVariables значение PropertyBag.GetNumPropertiesInBag()
1015     Выходит из ближайшего цикла или switch — break;
1017   Ветка FAssetOrStructType::IndexOfType<FStructType>()
1019     Выходит из ближайшего цикла или switch — break;
1021   Ветка FAssetOrStructType::IndexOfType<FRigVMAssetType>()
1023     Объявляет — FInstancedPropertyBag& PropertyBag = VariablesContainer.Get<FInstancedPropertyBag>();
1025     Объявляет — const FRigVMAssetType& RigVMAsset = AssetOrStructData.Get<FRigVMAssetType>();
1026     Объявляет — TArray<FRigVMExternalVariable> ExternalVariables = const_cast<IRigVMRuntimeAssetInterface*>(RigVMAsset.GetInterface())->GetExternalVariables();
1027     Перебор — for (const FRigVMExternalVariable& ExternalVariable : ExternalVariables)
1029       Вызывает PropertyBag.AddProperty(ExternalVariable.GetName(), ExternalVariable.GetProperty())
1033     Записывает в NumVariables значение PropertyBag.GetNumPropertiesInBag()
1034     Выходит из ближайшего цикла или switch — break;
1036   Ветка default
1037     Вызывает checkNoEntry()
1038     Выходит из ближайшего цикла или switch — break;
1041 Вызывает ResolveOverrides()
```

<a id="sym-337473"></a>

## FUAFInstanceVariableContainer::GetRigVMMemoryForVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 1045 · function

```
void FUAFInstanceVariableContainer::GetRigVMMemoryForVariables(TConstArrayView<FRigVMExternalVariableDef> InVariableDefs,TArray<FRigVMExternalVariableRuntimeData> & OutRuntimeData)
```

AST · строки 1045–1115

```
1047 Объявляет — using namespace UE::UAF;
1049 Если (NumVariables == 0)
1051   Завершает вызов без значения
1054 Объявляет — const bool bHasOverrides = ResolvedOverrides.Num() > 0;
1056 Выбор ветви — switch (VariablesContainer.GetIndex())
1058   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
1060     Объявляет — FInstancedPropertyBag& Variables = VariablesContainer.Get<FInstancedPropertyBag>();
1061     Объявляет — uint8* BasePtr = Variables.GetMutableValue().GetMemory();
1062     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = Variables.GetPropertyBagStruct()->GetPropertyDescs();
1063     Вызывает check(InVariableDefs.Num() == Descs.Num())
1064     Цикл — for (int32 VariableIndex = 0; VariableIndex < Descs.Num(); ++VariableIndex)
1066       Если (bHasOverrides && ResolvedOverrides[VariableIndex] != nullptr)
1068         Вызывает OutRuntimeData.Emplace(ResolvedOverrides[VariableIndex])
1070       Иначе
1072         Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[VariableIndex];
1073         Объявляет — const FRigVMExternalVariableDef& Def = InVariableDefs[VariableIndex];
1075         Если (!ensure(Desc.CachedProperty->GetClass() == Def.GetProperty()->GetClass()))
1077           Вызывает OutRuntimeData.Empty()
1078           Завершает вызов без значения
1080         Вызывает OutRuntimeData.Emplace(Desc.CachedProperty->ContainerPtrToValuePtr<uint8>(BasePtr))
1083     Выходит из ближайшего цикла или switch — break;
1085   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
1087     Объявляет — FInstancedStruct& Variables = VariablesContainer.Get<FInstancedStruct>();
1088     Объявляет — uint8* BasePtr = Variables.GetMutableMemory();
1089     Объявляет — TConstArrayView<FStructDataCache::FPropertyInfo> Properties = StructDataCache->GetProperties();
1090     Вызывает check(InVariableDefs.Num() == Properties.Num())
1091     Цикл — for (int32 VariableIndex = 0; VariableIndex < Properties.Num(); ++VariableIndex)
1093       Если (bHasOverrides && ResolvedOverrides[VariableIndex] != nullptr)
1095         Вызывает OutRuntimeData.Emplace(ResolvedOverrides[VariableIndex])
1097       Иначе
1099         Объявляет — const FStructDataCache::FPropertyInfo& Property = Properties[VariableIndex];
1100         Объявляет — const FRigVMExternalVariableDef& Def = InVariableDefs[VariableIndex];
1101         Если (!ensure(Property.Property->GetClass() == Def.GetProperty()->GetClass()))
1103           Вызывает OutRuntimeData.Empty()
1104           Завершает вызов без значения
1106         Вызывает OutRuntimeData.Emplace(Property.Property->ContainerPtrToValuePtr<uint8>(BasePtr))
1109     Выходит из ближайшего цикла или switch — break;
1111   Ветка default
1112     Вызывает checkNoEntry()
1113     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-337474"></a>

## FUAFInstanceVariableContainer::AddStructReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableContainer.cpp, строка 1117 · function

```
void FUAFInstanceVariableContainer::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 1117–1158

```
1119 Выбор ветви — switch (AssetOrStructData.GetIndex())
1121   Ветка FAssetOrStructType::IndexOfType<FAssetType>()
1123     Вызывает Collector.AddReferencedObject(AssetOrStructData.Get<FAssetType>())
1124     Выходит из ближайшего цикла или switch — break;
1126   Ветка FAssetOrStructType::IndexOfType<FStructType>()
1128     Вызывает Collector.AddReferencedObject(AssetOrStructData.Get<FStructType>())
1129     Выходит из ближайшего цикла или switch — break;
1131   Ветка FAssetOrStructType::IndexOfType<FRigVMAssetType>()
1133     Вызывает Collector.AddReferencedObject(AssetOrStructData.Get<FRigVMAssetType>().GetObjectRef())
1134     Выходит из ближайшего цикла или switch — break;
1136   Ветка default
1137     Вызывает checkNoEntry()
1140 Выбор ветви — switch (VariablesContainer.GetIndex())
1142   Ветка FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
1144     Объявляет — FInstancedPropertyBag& InstancedPropertyBag = VariablesContainer.Get<FInstancedPropertyBag>();
1145     Вызывает Collector.AddPropertyReferencesWithStructARO(FInstancedPropertyBag::StaticStruct(), &InstancedPropertyBag)
1146     Выходит из ближайшего цикла или switch — break;
1148   Ветка FVariablesContainerType::IndexOfType<FInstancedStruct>()
1150     Объявляет — FInstancedStruct& InstancedStruct = VariablesContainer.Get<FInstancedStruct>();
1151     Вызывает Collector.AddPropertyReferencesWithStructARO(FInstancedStruct::StaticStruct(), &InstancedStruct)
1152     Выходит из ближайшего цикла или switch — break;
1154   Ветка default
1155     Вызывает checkNoEntry()
1156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-337475"></a>

## FUAFInstanceVariableData::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 16 · function

```
void FUAFInstanceVariableData::Initialize(const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

AST · строки 16–109

```
18 Объявляет — using namespace UE::UAF;
20 Вызывает Reset()
23 Вызывает AddVariablesContainerForAsset(InInstance.GetAsset<UUAFRigVMAsset>(), InInstance, InOverrides)
26 Перебор — for (const UUAFRigVMAsset* ReferencedAsset : InInstance.GetAsset<UUAFRigVMAsset>()->GetReferencedVariableAssets())
28   Вызывает AddVariablesContainerForAsset(ReferencedAsset, InInstance, InOverrides)
32 Перебор — for (const UScriptStruct* Struct : InInstance.GetAsset<UUAFRigVMAsset>()->GetReferencedVariableStructs())
34   Вызывает AddVariablesContainerForStruct(Struct, InInstance, InOverrides)
38 Перебор — for (TScriptInterface<const IRigVMRuntimeAssetInterface> RigVMAsset : InInstance.GetAsset<UUAFRigVMAsset>()->GetReferencedVariableRigVMAssets())
40   Вызывает AddVariablesContainerForRigVMAsset(RigVMAsset, InInstance, InOverrides)
44 Если (InOverrides.IsValid())
46   Цикл — for (int32 OverrideIndex = 0; OverrideIndex < InOverrides->Collection.Num(); ++OverrideIndex)
48     Объявляет — const FVariableOverrides& Override = InOverrides->Collection[OverrideIndex];
49     Если (Override.AssetOrStructData.IsType<FVariableOverrides::FStructType>())
51       Объявляет — const UScriptStruct* Struct = Override.AssetOrStructData.Get<FVariableOverrides::FStructType>();
52       Если (AllSharedVariableContainersMap.Contains(Struct))
54         Переходит к следующей итерации — continue;
57       Объявляет — TSharedPtr<FUAFInstanceVariableContainer> NewVariables = MakeShared<FUAFInstanceVariableContainer>(InInstance, Struct, InOverrides, OverrideIndex);
58       Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
59       Объявляет — const int32 ReferencedAssetIndex = AllSharedVariableContainers.Emplace(NewVariables);
61       Вызывает AllSharedVariableContainersMap.Add(Struct, ReferencedAssetIndex)
62       Обновляет NumAllVariables операцией += с NewVariables->NumVariables
64     Иначе
64       Если (Override.AssetOrStructData.IsType<FVariableOverrides::FAssetType>())
66         Объявляет — const UUAFRigVMAsset* Asset = Override.AssetOrStructData.Get<FVariableOverrides::FAssetType>();
67         Если (AllSharedVariableContainersMap.Contains(Asset))
69           Переходит к следующей итерации — continue;
72         Объявляет — TSharedPtr<FUAFInstanceVariableContainer> NewVariables = MakeShared<FUAFInstanceVariableContainer>(InInstance, Asset, InOverrides, OverrideIndex);
73         Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
74         Объявляет — const int32 ReferencedAssetIndex = AllSharedVariableContainers.Emplace(NewVariables);
76         Вызывает AllSharedVariableContainersMap.Add(Asset, ReferencedAssetIndex)
77         Обновляет NumAllVariables операцией += с NewVariables->NumVariables
79       Иначе
79         Если (Override.AssetOrStructData.IsType<FVariableOverrides::FRigVMAssetType>())
81           Объявляет — FVariableOverrides::FRigVMAssetType RigVMAsset = Override.AssetOrStructData.Get<FVariableOverrides::FRigVMAssetType>();
82           Если (AllSharedVariableContainersMap.Contains(RigVMAsset.GetObject()))
84             Переходит к следующей итерации — continue;
87           Если (RigVMAsset.GetInterface() == nullptr)
89             Переходит к следующей итерации — continue;
92           Объявляет — TSharedPtr<FUAFInstanceVariableContainer> NewVariables = MakeShared<FUAFInstanceVariableContainer>(InInstance, RigVMAsset.GetInterface(), InOverrides, OverrideIndex);
93           Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
94           Объявляет — const int32 ReferencedAssetIndex = AllSharedVariableContainers.Emplace(NewVariables);
96           Вызывает AllSharedVariableContainersMap.Add(RigVMAsset.GetObject(), ReferencedAssetIndex)
97           Обновляет NumAllVariables операцией += с NewVariables->NumVariables
102 Вызывает RebuildNameMaps()
104 Вызывает ResolveOverrides()
106 Ветка препроцессора — #if WITH_EDITOR
107   Записывает в bHasBeenInitialized значение true
```

<a id="sym-337476"></a>

## FUAFInstanceVariableData::AddVariablesContainerForAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 111 · function

```
void FUAFInstanceVariableData::AddVariablesContainerForAsset(const UUAFRigVMAsset * InAsset,const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

AST · строки 111–159

```
113 Объявляет — using namespace UE::UAF;
115 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> NewVariables;
118 Если (InOverrides.IsValid())
120   Цикл — for (int32 OverrideIndex = 0; OverrideIndex < InOverrides->Collection.Num(); ++OverrideIndex)
122     Объявляет — const FVariableOverrides& Override = InOverrides->Collection[OverrideIndex];
123     Если (Override.IsOverrideFor(InAsset))
125       Записывает в NewVariables значение MakeShared<FUAFInstanceVariableContainer>(InInstance, InAsset, InOverrides, OverrideIndex)
126       Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
127       Выходит из ближайшего цикла или switch — break;
133 Если (!NewVariables.IsValid())
135   Объявляет — const FUAFAssetInstance* CurrentHostInstance = InInstance.GetHost();
136   Цикл с условием — while (CurrentHostInstance)
138     Если (const int32* SetIndexPtr = CurrentHostInstance->Variables.AllSharedVariableContainersMap.Find(InAsset))
140       Записывает в NewVariables значение CurrentHostInstance->Variables.AllSharedVariableContainers[*SetIndexPtr].Pin()
141       Выходит из ближайшего цикла или switch — break;
143     Записывает в CurrentHostInstance значение CurrentHostInstance->GetHost()
148 Если (!NewVariables.IsValid())
150   Записывает в NewVariables значение MakeShared<FUAFInstanceVariableContainer>(InInstance, InAsset)
151   Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
154 Объявляет — const int32 ReferencedAssetIndex = AllSharedVariableContainers.Emplace(NewVariables);
155 Вызывает InternalSharedVariableContainers.Add(NewVariables)
156 Вызывает AllSharedVariableContainersMap.Add(InAsset, ReferencedAssetIndex)
157 Обновляет NumAllVariables операцией += с NewVariables->NumVariables
158 Обновляет NumInternalVariables операцией += с NewVariables->NumVariables
```

<a id="sym-337477"></a>

## FUAFInstanceVariableData::AddVariablesContainerForStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 161 · function

```
void FUAFInstanceVariableData::AddVariablesContainerForStruct(const UScriptStruct * InStruct,const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

AST · строки 161–209

```
163 Объявляет — using namespace UE::UAF;
165 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> NewVariables;
168 Если (InOverrides.IsValid())
170   Цикл — for (int32 OverrideIndex = 0; OverrideIndex < InOverrides->Collection.Num(); ++OverrideIndex)
172     Объявляет — const FVariableOverrides& Override = InOverrides->Collection[OverrideIndex];
173     Если (Override.IsOverrideFor(InStruct))
175       Записывает в NewVariables значение MakeShared<FUAFInstanceVariableContainer>(InInstance, InStruct, InOverrides, OverrideIndex)
176       Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
177       Выходит из ближайшего цикла или switch — break;
183 Если (!NewVariables.IsValid())
185   Объявляет — const FUAFAssetInstance* CurrentHostInstance = InInstance.GetHost();
186   Цикл с условием — while (CurrentHostInstance)
188     Если (const int32* SetIndexPtr = CurrentHostInstance->Variables.AllSharedVariableContainersMap.Find(InStruct))
190       Записывает в NewVariables значение CurrentHostInstance->Variables.AllSharedVariableContainers[*SetIndexPtr].Pin()
191       Выходит из ближайшего цикла или switch — break;
193     Записывает в CurrentHostInstance значение CurrentHostInstance->GetHost()
198 Если (!NewVariables.IsValid())
200   Записывает в NewVariables значение MakeShared<FUAFInstanceVariableContainer>(InInstance, InStruct)
201   Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
204 Объявляет — const int32 ReferencedAssetIndex = AllSharedVariableContainers.Emplace(NewVariables);
205 Вызывает InternalSharedVariableContainers.Add(NewVariables)
206 Вызывает AllSharedVariableContainersMap.Add(InStruct, ReferencedAssetIndex)
207 Обновляет NumAllVariables операцией += с NewVariables->NumVariables
208 Обновляет NumInternalVariables операцией += с NewVariables->NumVariables
```

<a id="sym-337478"></a>

## FUAFInstanceVariableData::AddVariablesContainerForRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 211 · function

```
void FUAFInstanceVariableData::AddVariablesContainerForRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & InRigVMAsset,const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

AST · строки 211–262

```
214 Объявляет — using namespace UE::UAF;
216 Вызывает check(InRigVMAsset.GetInterface() != nullptr)
218 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> NewVariables;
221 Если (InOverrides.IsValid())
223   Цикл — for (int32 OverrideIndex = 0; OverrideIndex < InOverrides->Collection.Num(); ++OverrideIndex)
225     Объявляет — const FVariableOverrides& Override = InOverrides->Collection[OverrideIndex];
226     Если (Override.IsOverrideFor(InRigVMAsset.GetInterface()))
228       Записывает в NewVariables значение MakeShared<FUAFInstanceVariableContainer>(InInstance, InRigVMAsset.GetInterface(), InOverrides, OverrideIndex)
229       Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
230       Выходит из ближайшего цикла или switch — break;
236 Если (!NewVariables.IsValid())
238   Объявляет — const FUAFAssetInstance* CurrentHostInstance = InInstance.GetHost();
239   Цикл с условием — while (CurrentHostInstance)
241     Если (const int32* SetIndexPtr = CurrentHostInstance->Variables.AllSharedVariableContainersMap.Find(InRigVMAsset.GetObject()))
243       Записывает в NewVariables значение CurrentHostInstance->Variables.AllSharedVariableContainers[*SetIndexPtr].Pin()
244       Выходит из ближайшего цикла или switch — break;
246     Записывает в CurrentHostInstance значение CurrentHostInstance->GetHost()
251 Если (!NewVariables.IsValid())
253   Записывает в NewVariables значение MakeShared<FUAFInstanceVariableContainer>(InInstance, InRigVMAsset.GetInterface())
254   Вызывает OwnedVariableContainers.Add(NewVariables.ToSharedRef())
257 Объявляет — const int32 ReferencedAssetIndex = AllSharedVariableContainers.Emplace(NewVariables);
258 Вызывает InternalSharedVariableContainers.Add(NewVariables)
259 Вызывает AllSharedVariableContainersMap.Add(InRigVMAsset.GetObject(), ReferencedAssetIndex)
260 Обновляет NumAllVariables операцией += с NewVariables->NumVariables
261 Обновляет NumInternalVariables операцией += с NewVariables->NumVariables
```

<a id="sym-337479"></a>

## FUAFInstanceVariableData::RebuildNameMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 264 · function

```
void FUAFInstanceVariableData::RebuildNameMaps()
```

AST · строки 264–337

```
266 Объявляет — using namespace UE::UAF;
268 Вызывает LegacyVariableNameMap.Reset()
269 Вызывает VariablesMap.Reset()
272 Объявляет — const int32 NumSharedVariableSets = AllSharedVariableContainers.Num();
273 Цикл — for (int32 SharedVariableSetIndex = 0; SharedVariableSetIndex < NumSharedVariableSets; ++SharedVariableSetIndex)
275   Объявляет — const TSharedRef<FUAFInstanceVariableContainer>& VariableSet = AllSharedVariableContainers[SharedVariableSetIndex].Pin().ToSharedRef();
276   Выбор ветви — switch (VariableSet->VariablesContainer.GetIndex())
278     Ветка FUAFInstanceVariableContainer::FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
280       Объявляет — const FInstancedPropertyBag& PropertyBag = VariableSet->VariablesContainer.Get<FInstancedPropertyBag>();
281       Объявляет — const int32 NumVariablesInSet = PropertyBag.GetNumPropertiesInBag();
282       Объявляет — const UObject* AssetObject = nullptr;
283       Если (VariableSet->AssetOrStructData.IsType<FUAFInstanceVariableContainer::FAssetType>())
285         Записывает в AssetObject значение VariableSet->AssetOrStructData.Get<FUAFInstanceVariableContainer::FAssetType>()
287       Иначе
287         Если (VariableSet->AssetOrStructData.IsType<FUAFInstanceVariableContainer::FRigVMAssetType>())
289           Объявляет — FUAFInstanceVariableContainer::FRigVMAssetType RigVMInterface = VariableSet->AssetOrStructData.Get<FUAFInstanceVariableContainer::FRigVMAssetType>();
290           Записывает в AssetObject значение RigVMInterface.GetObject()
293       Вызывает check(AssetObject != nullptr)
295       Если (NumVariablesInSet > 0)
297         Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag.GetPropertyBagStruct()->GetPropertyDescs();
298         Вызывает check(Descs.Num() == NumVariablesInSet)
299         Цикл — for (int32 VariableIndex = 0; VariableIndex < NumVariablesInSet; ++VariableIndex)
301           Если (!IsInternalVariableName(Descs[VariableIndex].Name))
303             Объявляет — FUAFInstanceVariableData::FVariableMapping Mapping(SharedVariableSetIndex, VariableIndex);
304             Вызывает VariablesMap.Add(FAnimNextVariableReference::FromName(Descs[VariableIndex].Name, AssetObject), Mapping)
305             Вызывает LegacyVariableNameMap.Add(Descs[VariableIndex].Name, Mapping)
309       Выходит из ближайшего цикла или switch — break;
311     Ветка FUAFInstanceVariableContainer::FVariablesContainerType::IndexOfType<FInstancedStruct>()
313       Объявляет — const int32 NumVariablesInSet = VariableSet->NumVariables;
314       Если (NumVariablesInSet > 0)
316         Объявляет — const UScriptStruct* Struct = VariableSet->AssetOrStructData.Get<FUAFInstanceVariableContainer::FStructType>().Get();
317         Объявляет — TConstArrayView<FStructDataCache::FPropertyInfo> Properties = VariableSet->StructDataCache->GetProperties();
318         Вызывает check(Properties.Num() == NumVariablesInSet)
319         Цикл — for (int32 VariableIndex = 0; VariableIndex < NumVariablesInSet; ++VariableIndex)
321           Объявляет — const FName Name = Properties[VariableIndex].Property->GetFName();
322           Если (!IsInternalVariableName(Name))
324             Объявляет — FUAFInstanceVariableData::FVariableMapping Mapping(SharedVariableSetIndex, VariableIndex);
325             Вызывает VariablesMap.Add(FAnimNextVariableReference::FromProperty(Properties[VariableIndex].Property, Struct), Mapping)
326             Вызывает LegacyVariableNameMap.Add(Name, Mapping)
330       Выходит из ближайшего цикла или switch — break;
332     Ветка default
333       Вызывает checkNoEntry()
334       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-337480"></a>

## FUAFInstanceVariableData::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 339 · function

```
void FUAFInstanceVariableData::Reset()
```

AST · строки 339–349

```
341 Вызывает OwnedVariableContainers.Reset()
342 Вызывает InternalSharedVariableContainers.Reset()
343 Вызывает AllSharedVariableContainers.Reset()
344 Вызывает AllSharedVariableContainersMap.Reset()
345 Вызывает LegacyVariableNameMap.Reset()
346 Вызывает VariablesMap.Reset()
347 Записывает в NumAllVariables значение 0
348 Записывает в NumInternalVariables значение 0
```

<a id="sym-337481"></a>

## FUAFInstanceVariableData::Migrate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 352 · function

```
void FUAFInstanceVariableData::Migrate(const FUAFAssetInstance & InInstance)
```

AST с фрагментами · строки 352–516

```
355 Вызывает check(bHasBeenInitialized)
357 Объявляет — const UUAFRigVMAsset* InstanceAsset = InInstance.GetAsset<UUAFRigVMAsset>();
358 Объявляет — TConstArrayView<TObjectPtr<const UUAFRigVMAsset>> ReferencedVariableAssets = InstanceAsset->GetReferencedVariableAssets();
359 Объявляет — TConstArrayView<TObjectPtr<const UScriptStruct>> ReferencedVariableStructs = InstanceAsset->GetReferencedVariableStructs();
360 Объявляет — TConstArrayView<TScriptInterface<const IRigVMRuntimeAssetInterface>> ReferencedVariableRigVMAssets = InstanceAsset->GetReferencedVariableRigVMAssets();
363 Объявляет — const int32 NumExpectedContainers = ReferencedVariableAssets.Num() + ReferencedVariableStructs.Num() + ReferencedVariableRigVMAssets.Num() + 1;
364 Объявляет — const int32 NumExistingContainers = AllSharedVariableContainersMap.Num();
367 Объявляет — const bool bMissingContainers = NumExpectedContainers > NumExistingContainers;
368 Объявляет — const bool bOutOfDataContainers = NumExistingContainers > NumExpectedContainers;
370 Если (bMissingContainers)
373   Перебор — for (const UUAFRigVMAsset* ReferencedAsset : ReferencedVariableAssets)
375     Объявляет — const bool bHasVariableContainerForAsset = OwnedVariableContainers.ContainsByPredicate([ReferencedAsset](const TSharedRef<FUAFInstanceVariableContainer>& Container) { if (const FUAFInstanceVariableContainer::FAssetType* VariantPtr = Container->AssetOrStructData.TryGet<TObjectPtr<const UUAFRigVMAsset>>()) { return (*VariantPtr) == ReferencedAsset; } return false; });
384     Если (!bHasVariableContainerForAsset)
386       Вызывает AddVariablesContainerForAsset(ReferencedAsset, InInstance, nullptr)
391   Перебор — for (const UScriptStruct* Struct : ReferencedVariableStructs)
393     Объявляет — const bool bHasVariableContainerForStruct = OwnedVariableContainers.ContainsByPredicate([Struct](const TSharedRef<FUAFInstanceVariableContainer>& Container) { if (const FUAFInstanceVariableContainer::FStructType* VariantPtr = Container->AssetOrStructData.TryGet<FUAFInstanceVariableContainer::FStructType>()) { return (*VariantPtr) == Struct; } return false; });
402     Если (!bHasVariableContainerForStruct)
404       Вызывает AddVariablesContainerForStruct(Struct, InInstance, nullptr)
409   Перебор — for (TScriptInterface<const IRigVMRuntimeAssetInterface> ReferencedRigVMAsset : ReferencedVariableRigVMAssets)
411     Объявляет — const bool bHasVariableContainerForAsset = OwnedVariableContainers.ContainsByPredicate([ReferencedRigVMAsset](const TSharedRef<FUAFInstanceVariableContainer>& Container) { if (const FUAFInstanceVariableContainer::FRigVMAssetType* VariantPtr = Container->AssetOrStructData.TryGet<FUAFInstanceVariableContainer::FRigVMAssetType>()) { return (*VariantPtr) == ReferencedRigVMAsset; } return false; });
420     Если (!bHasVariableContainerForAsset)
422       Вызывает AddVariablesContainerForRigVMAsset(ReferencedRigVMAsset, InInstance, nullptr)
426 Иначе
426   Если (bOutOfDataContainers)
428     Цикл — for (int32 Index = 0; Index < AllSharedVariableContainers.Num(); ++Index)
430       Объявляет — const TWeakPtr<FUAFInstanceVariableContainer>& WeakContainer = AllSharedVariableContainers[Index];
431       Если (TSharedPtr<FUAFInstanceVariableContainer> SharedVariableContainer = WeakContainer.Pin())
433         Объявляет — const UObject* Object = nullptr;
434         Выбор ветви — switch (SharedVariableContainer->AssetOrStructData.GetIndex())
436           Ветка FUAFInstanceVariableContainer::FAssetOrStructType::IndexOfType<FUAFInstanceVariableContainer::FAssetType>()
437             Записывает в Object значение SharedVariableContainer->AssetOrStructData.Get<FUAFInstanceVariableContainer::FAssetType>()
438             Выходит из ближайшего цикла или switch — break;
439           Ветка FUAFInstanceVariableContainer::FAssetOrStructType::IndexOfType<FUAFInstanceVariableContainer::FStructType>()
440             Записывает в Object значение SharedVariableContainer->AssetOrStructData.Get<FUAFInstanceVariableContainer::FStructType>()
441             Выходит из ближайшего цикла или switch — break;
442           Ветка FUAFInstanceVariableContainer::FAssetOrStructType::IndexOfType<FUAFInstanceVariableContainer::FRigVMAssetType>()
443             Записывает в Object значение SharedVariableContainer->AssetOrStructData.Get<FUAFInstanceVariableContainer::FRigVMAssetType>().GetObject()
444             Выходит из ближайшего цикла или switch — break;
445           Ветка default
446             Вызывает checkNoEntry()
451         Объявляет — const bool bIsAssetEntry = ReferencedVariableAssets.Contains(Object) || InstanceAsset == Object;
452         Объявляет — const bool bIsStructEntry = ReferencedVariableStructs.Contains(Object);
453         Объявляет — const bool bIsRigVMEntry = ReferencedVariableRigVMAssets.Contains(Object);
456         Если (!bIsAssetEntry && !bIsStructEntry && !bIsRigVMEntry)
458           Вызывает AllSharedVariableContainers.RemoveAtSwap(Index)
460           Вызывает OwnedVariableContainers.Remove(SharedVariableContainer.ToSharedRef())
461           Вызывает InternalSharedVariableContainers.Remove(WeakContainer)
463           Операция — --Index
470 Перебор — for (TSharedRef<FUAFInstanceVariableContainer>& OwnedVariableContainer : OwnedVariableContainers)
472   Вызывает OwnedVariableContainer->Migrate()
475 Записывает в NumAllVariables значение 0
476 Записывает в NumInternalVariables значение 0
477 Вызывает AllSharedVariableContainersMap.Reset()
479 Объявляет — int32 ContainerIndex = 0;
480 Перебор — for (TWeakPtr<FUAFInstanceVariableContainer>& WeakSharedVariableContainer : AllSharedVariableContainers)
482   Объявляет — TSharedPtr<FUAFInstanceVariableContainer> SharedVariableContainer = WeakSharedVariableContainer.Pin();
483   Вызывает check(SharedVariableContainer.IsValid())
485   Обновляет NumAllVariables операцией += с SharedVariableContainer->NumVariables
487   Объявляет — const UObject* Object = nullptr;
488   Выбор ветви — switch (SharedVariableContainer->AssetOrStructData.GetIndex())
490     Ветка FUAFInstanceVariableContainer::FAssetOrStructType::IndexOfType<FUAFInstanceVariableContainer::FAssetType>()
491       Записывает в Object значение SharedVariableContainer->AssetOrStructData.Get<FUAFInstanceVariableContainer::FAssetType>()
492       Выходит из ближайшего цикла или switch — break;
493     Ветка FUAFInstanceVariableContainer::FAssetOrStructType::IndexOfType<FUAFInstanceVariableContainer::FStructType>()
494       Записывает в Object значение SharedVariableContainer->AssetOrStructData.Get<FUAFInstanceVariableContainer::FStructType>()
495       Выходит из ближайшего цикла или switch — break;
496     Ветка FUAFInstanceVariableContainer::FAssetOrStructType::IndexOfType<FUAFInstanceVariableContainer::FRigVMAssetType>()
497       Записывает в Object значение SharedVariableContainer->AssetOrStructData.Get<FUAFInstanceVariableContainer::FRigVMAssetType>().GetObject()
498       Выходит из ближайшего цикла или switch — break;
499     Ветка default
500       Вызывает checkNoEntry()
504   Вызывает AllSharedVariableContainersMap.Add(Object, ContainerIndex++)
507 Вызывает RebuildNameMaps()
509 Перебор — for (TWeakPtr<FUAFInstanceVariableContainer>& WeakInternalSharedVariableContainer : InternalSharedVariableContainers)
511   Объявляет — TSharedPtr<FUAFInstanceVariableContainer> InternalSharedVariableContainer = WeakInternalSharedVariableContainer.Pin();
512   Вызывает check(InternalSharedVariableContainer.IsValid())
514   Обновляет NumInternalVariables операцией += с InternalSharedVariableContainer->NumVariables
```

<a id="sym-337482"></a>

## FUAFInstanceVariableData::Migrate::__anonbef7b3880102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 376 · function

```
FUAFInstanceVariableData::Migrate::__anonbef7b3880102(const TSharedRef<FUAFInstanceVariableContainer>& Container)
```

Лямбда AST · строки 376–382

```
375 Захват лямбды — [ReferencedAsset]
377 Если (const FUAFInstanceVariableContainer::FAssetType* VariantPtr = Container->AssetOrStructData.TryGet<TObjectPtr<const UUAFRigVMAsset>>())
379   Возвращает (*VariantPtr) == ReferencedAsset
381 Возвращает false
```

<a id="sym-337483"></a>

## FUAFInstanceVariableData::Migrate::__anonbef7b3880202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 394 · function

```
FUAFInstanceVariableData::Migrate::__anonbef7b3880202(const TSharedRef<FUAFInstanceVariableContainer>& Container)
```

Лямбда AST · строки 394–400

```
393 Захват лямбды — [Struct]
395 Если (const FUAFInstanceVariableContainer::FStructType* VariantPtr = Container->AssetOrStructData.TryGet<FUAFInstanceVariableContainer::FStructType>())
397   Возвращает (*VariantPtr) == Struct
399 Возвращает false
```

<a id="sym-337484"></a>

## FUAFInstanceVariableData::Migrate::__anonbef7b3880302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 412 · function

```
FUAFInstanceVariableData::Migrate::__anonbef7b3880302(const TSharedRef<FUAFInstanceVariableContainer>& Container)
```

Лямбда AST · строки 412–418

```
411 Захват лямбды — [ReferencedRigVMAsset]
413 Если (const FUAFInstanceVariableContainer::FRigVMAssetType* VariantPtr = Container->AssetOrStructData.TryGet<FUAFInstanceVariableContainer::FRigVMAssetType>())
415   Возвращает (*VariantPtr) == ReferencedRigVMAsset
417 Возвращает false
```

<a id="sym-337485"></a>

## FUAFInstanceVariableData::ResolveOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 519 · function

```
void FUAFInstanceVariableData::ResolveOverrides()
```

AST · строки 519–525

```
521 Перебор — for (TSharedRef<FUAFInstanceVariableContainer>& OwnedVariableContainer : OwnedVariableContainers)
523   Вызывает OwnedVariableContainer->ResolveOverrides()
```

<a id="sym-337486"></a>

## FUAFInstanceVariableData::FindMapping

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 527 · function

```
const FUAFInstanceVariableData::FVariableMapping * FUAFInstanceVariableData::FindMapping(const FAnimNextVariableReference & InVariable) const
```

AST · строки 527–540

```
529 Объявляет — const FVariableMapping* FoundMapping = nullptr;
530 Если (InVariable.GetObject() == nullptr)
533   Записывает в FoundMapping значение LegacyVariableNameMap.Find(InVariable.GetName())
535 Иначе
537   Записывает в FoundMapping значение VariablesMap.Find(InVariable)
539 Возвращает FoundMapping
```

<a id="sym-337487"></a>

## FUAFInstanceVariableData::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 542 · function

```
EPropertyBagResult FUAFInstanceVariableData::GetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> OutResult) const
```

AST · строки 542–556

```
544 Объявляет — using namespace UE::UAF;
546 Объявляет — const FVariableMapping* FoundMapping = FindMapping(InVariable);
547 Если (FoundMapping == nullptr)
549   Возвращает EPropertyBagResult::PropertyNotFound
552 Объявляет — const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet = AllSharedVariableContainers[FoundMapping->AllSharedVariableContainersIndex];
553 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
554 Вызывает check(PinnedVariableSet.IsValid())
555 Возвращает PinnedVariableSet->GetVariable(FoundMapping->VariableIndex, InType, OutResult)
```

<a id="sym-337488"></a>

## FUAFInstanceVariableData::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 558 · function

```
EPropertyBagResult FUAFInstanceVariableData::AccessVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult) const
```

AST · строки 558–572

```
560 Объявляет — using namespace UE::UAF;
562 Объявляет — const FVariableMapping* FoundMapping = FindMapping(InVariable);
563 Если (FoundMapping == nullptr)
565   Возвращает EPropertyBagResult::PropertyNotFound
568 Объявляет — const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet = AllSharedVariableContainers[FoundMapping->AllSharedVariableContainersIndex];
569 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
570 Вызывает check(PinnedVariableSet.IsValid())
571 Возвращает PinnedVariableSet->AccessVariable(FoundMapping->VariableIndex, InType, OutResult)
```

<a id="sym-337489"></a>

## FUAFInstanceVariableData::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 574 · function

```
EPropertyBagResult FUAFInstanceVariableData::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue) const
```

AST · строки 574–588

```
576 Объявляет — using namespace UE::UAF;
578 Объявляет — const FVariableMapping* FoundMapping = FindMapping(InVariable);
579 Если (FoundMapping == nullptr)
581   Возвращает EPropertyBagResult::PropertyNotFound
584 Объявляет — const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet = AllSharedVariableContainers[FoundMapping->AllSharedVariableContainersIndex];
585 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
586 Вызывает check(PinnedVariableSet.IsValid())
587 Возвращает PinnedVariableSet->SetVariable(FoundMapping->VariableIndex, InType, InNewValue)
```

<a id="sym-337490"></a>

## FUAFInstanceVariableData::AccessVariablesStructInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 590 · function

```
bool FUAFInstanceVariableData::AccessVariablesStructInternal(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction) const
```

AST · строки 590–608

```
592 Объявляет — const int32* FoundIndexPtr = AllSharedVariableContainersMap.Find(InStruct);
593 Если (FoundIndexPtr == nullptr)
595   Возвращает false
598 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = AllSharedVariableContainers[*FoundIndexPtr].Pin();
599 Вызывает check(PinnedVariableSet.IsValid())
600 Если (!PinnedVariableSet->VariablesContainer.IsType<FInstancedStruct>())
603   Возвращает false
606 Вызывает InFunction(PinnedVariableSet->VariablesContainer.Get<FInstancedStruct>())
607 Возвращает true
```

<a id="sym-337491"></a>

## FUAFInstanceVariableData::ForEachVariablesStructInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 610 · function

```
void FUAFInstanceVariableData::ForEachVariablesStructInternal(TFunctionRef<void (FStructView)> InFunction) const
```

AST · строки 610–624

```
612 Перебор — for (const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet : AllSharedVariableContainers)
614   Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
615   Вызывает check(PinnedVariableSet.IsValid())
616   Если (!PinnedVariableSet->VariablesContainer.IsType<FInstancedStruct>())
619     Переходит к следующей итерации — continue;
622   Вызывает InFunction(PinnedVariableSet->VariablesContainer.Get<FInstancedStruct>())
```

<a id="sym-337492"></a>

## FUAFInstanceVariableData::GetAllVariablesOfType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 626 · function

```
void FUAFInstanceVariableData::GetAllVariablesOfType(const FAnimNextParamType & InType,TArray<FAnimNextVariableReference> & OutVariables) const
```

AST · строки 626–633

```
628 Перебор — for (const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet : AllSharedVariableContainers)
630   Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
631   Вызывает PinnedVariableSet->GetAllVariablesOfType(InType, OutVariables)
```

<a id="sym-337493"></a>

## FUAFInstanceVariableData::ForEachVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 635 · function

```
void FUAFInstanceVariableData::ForEachVariable(TFunctionRef<bool (FName,const FAnimNextParamType &,int32)> InFunction) const
```

AST · строки 635–646

```
637 Объявляет — int32 VariableIndex = 0;
638 Перебор — for (const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet : AllSharedVariableContainers)
640   Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
641   Если (!PinnedVariableSet->ForEachVariable(InFunction, VariableIndex))
643     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-337494"></a>

## FUAFInstanceVariableData::AccessVariablePropertyByIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 648 · function

```
void FUAFInstanceVariableData::AccessVariablePropertyByIndex(int32 InIndex,TFunctionRef<void (const FProperty *,TArrayView<uint8>)> InFunction)
```

AST · строки 648–665

```
650 Объявляет — int32 VariableIndexOffset = 0;
651 Перебор — for (const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet : AllSharedVariableContainers)
653   Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
654   Объявляет — const int32 BaseIndex = VariableIndexOffset;
655   Обновляет VariableIndexOffset операцией += с PinnedVariableSet->NumVariables
656   Если (InIndex < VariableIndexOffset)
658     Объявляет — const FProperty* Property = nullptr;
659     Объявляет — TArrayView<uint8> Data;
660     Вызывает PinnedVariableSet->AccessVariableUnchecked(InIndex - BaseIndex, Property, Data)
661     Вызывает InFunction(Property, Data)
662     Завершает вызов без значения
```

<a id="sym-337495"></a>

## FUAFInstanceVariableData::AccessVariableProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 667 · function

```
EPropertyBagResult FUAFInstanceVariableData::AccessVariableProperty(const FAnimNextVariableReference & InVariable,TFunctionRef<void (const FProperty *,TArrayView<uint8>)> InFunction)
```

AST · строки 667–687

```
670 Объявляет — using namespace UE::UAF;
672 Объявляет — const FVariableMapping* FoundMapping = FindMapping(InVariable);
673 Если (FoundMapping == nullptr)
675   Возвращает EPropertyBagResult::PropertyNotFound
678 Объявляет — const TWeakPtr<FUAFInstanceVariableContainer>& SharedVariableSet = AllSharedVariableContainers[FoundMapping->AllSharedVariableContainersIndex];
679 Объявляет — TSharedPtr<FUAFInstanceVariableContainer> PinnedVariableSet = SharedVariableSet.Pin();
680 Вызывает check(PinnedVariableSet.IsValid())
682 Объявляет — const FProperty* Property = nullptr;
683 Объявляет — TArrayView<uint8> Data;
684 Вызывает PinnedVariableSet->AccessVariableUnchecked(FoundMapping->VariableIndex, Property, Data)
685 Вызывает InFunction(Property, Data)
686 Возвращает EPropertyBagResult::Success
```

<a id="sym-337496"></a>

## FUAFInstanceVariableData::AddStructReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableData.cpp, строка 689 · function

```
void FUAFInstanceVariableData::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 689–695

```
691 Перебор — for (const TSharedRef<FUAFInstanceVariableContainer>& SharedVariableSet : OwnedVariableContainers)
693   Вызывает Collector.AddPropertyReferencesWithStructARO(FUAFInstanceVariableContainer::StaticStruct(), &SharedVariableSet.Get())
```

<a id="sym-337497"></a>

## FUAFInstanceVariableContainerProxy::FUAFInstanceVariableContainerProxy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 11 · function

```
FUAFInstanceVariableContainerProxy::FUAFInstanceVariableContainerProxy(const FUAFInstanceVariableContainer & InVariables)
```

AST · строки 11–15

```
12 Инициализирует — : FUAFInstanceVariableContainer(InVariables)
14 Вызывает DirtyFlags.SetNum(NumVariables, false)
```

<a id="sym-337498"></a>

## FUAFInstanceVariableContainerProxy::AccessVariableWithDirtyFlag

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 17 · function

```
EPropertyBagResult FUAFInstanceVariableContainerProxy::AccessVariableWithDirtyFlag(int32 InVariableIndex,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult)
```

AST · строки 17–25

```
19 Объявляет — EPropertyBagResult Result = AccessVariable(InVariableIndex, InType, OutResult);
20 Если (Result == EPropertyBagResult::Success)
22   Записывает в DirtyFlags[InVariableIndex] значение true
24 Возвращает Result
```

<a id="sym-337499"></a>

## FUAFInstanceVariableContainerProxy::SetVariableWithDirtyFlag

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 27 · function

```
EPropertyBagResult FUAFInstanceVariableContainerProxy::SetVariableWithDirtyFlag(int32 InVariableIndex,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

AST · строки 27–35

```
29 Объявляет — EPropertyBagResult Result = SetVariable(InVariableIndex, InType, InNewValue);
30 Если (Result == EPropertyBagResult::Success)
32   Записывает в DirtyFlags[InVariableIndex] значение true
34 Возвращает Result
```

<a id="sym-337500"></a>

## FUAFInstanceVariableDataProxy::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 37 · function

```
void FUAFInstanceVariableDataProxy::Initialize(const FUAFInstanceVariableData & InVariables)
```

AST · строки 37–49

```
39 Записывает в Variables значение &InVariables
42 Вызывает ProxyVariableSets.Reserve(Variables->AllSharedVariableContainers.Num())
43 Перебор — for (const TWeakPtr<FUAFInstanceVariableContainer>& VariableSet : Variables->AllSharedVariableContainers)
45   Вызывает ProxyVariableSets.Emplace(VariableSet.Pin().ToSharedRef().Get())
47 Вызывает DirtyFlags.SetNum(Variables->AllSharedVariableContainers.Num(), false)
48 Записывает в bIsDirty значение false
```

<a id="sym-337501"></a>

## FUAFInstanceVariableDataProxy::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 51 · function

```
void FUAFInstanceVariableDataProxy::Reset()
```

AST · строки 51–56

```
53 Вызывает ProxyVariableSets.Reset()
54 Вызывает DirtyFlags.Reset()
55 Записывает в bIsDirty значение false
```

<a id="sym-337502"></a>

## FUAFInstanceVariableDataProxy::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 58 · function

```
EPropertyBagResult FUAFInstanceVariableDataProxy::WriteVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult)
```

AST · строки 58–79

```
60 Если (Variables == nullptr)
63   Возвращает EPropertyBagResult::PropertyNotFound
66 Объявляет — const FUAFInstanceVariableData::FVariableMapping* FoundMapping = Variables->FindMapping(InVariable);
67 Если (FoundMapping == nullptr)
69   Возвращает EPropertyBagResult::PropertyNotFound
72 Объявляет — EPropertyBagResult Result = ProxyVariableSets[FoundMapping->AllSharedVariableContainersIndex].AccessVariableWithDirtyFlag(FoundMapping->VariableIndex, InType, OutResult);
73 Если (Result == EPropertyBagResult::Success)
75   Записывает в bIsDirty значение true
76   Записывает в DirtyFlags[FoundMapping->AllSharedVariableContainersIndex] значение true
78 Возвращает Result
```

<a id="sym-337503"></a>

## FUAFInstanceVariableDataProxy::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 81 · function

```
EPropertyBagResult FUAFInstanceVariableDataProxy::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

AST · строки 81–102

```
83 Если (Variables == nullptr)
86   Возвращает EPropertyBagResult::PropertyNotFound
89 Объявляет — const FUAFInstanceVariableData::FVariableMapping* FoundMapping = Variables->FindMapping(InVariable);
90 Если (FoundMapping == nullptr)
92   Возвращает EPropertyBagResult::PropertyNotFound
95 Объявляет — EPropertyBagResult Result = ProxyVariableSets[FoundMapping->AllSharedVariableContainersIndex].SetVariableWithDirtyFlag(FoundMapping->VariableIndex, InType, InNewValue);
96 Если (Result == EPropertyBagResult::Success)
98   Записывает в bIsDirty значение true
99   Записывает в DirtyFlags[FoundMapping->AllSharedVariableContainersIndex] значение true
101 Возвращает Result
```

<a id="sym-337504"></a>

## FUAFInstanceVariableDataProxy::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 104 · function

```
EPropertyBagResult FUAFInstanceVariableDataProxy::AccessVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> & OutValue)
```

AST · строки 104–119

```
106 Если (Variables == nullptr)
109   Возвращает EPropertyBagResult::PropertyNotFound
112 Объявляет — const FUAFInstanceVariableData::FVariableMapping* FoundMapping = Variables->FindMapping(InVariable);
113 Если (FoundMapping == nullptr)
115   Возвращает EPropertyBagResult::PropertyNotFound
118 Возвращает ProxyVariableSets[FoundMapping->AllSharedVariableContainersIndex].AccessVariable(FoundMapping->VariableIndex, InType, OutValue)
```

<a id="sym-337505"></a>

## FUAFInstanceVariableDataProxy::WriteVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 121 · function

```
bool FUAFInstanceVariableDataProxy::WriteVariables(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction)
```

AST · строки 121–149

```
123 Если (Variables == nullptr)
126   Возвращает false
129 Объявляет — const int32* FoundIndexPtr = Variables->AllSharedVariableContainersMap.Find(InStruct);
130 Если (FoundIndexPtr == nullptr)
132   Возвращает false
135 Объявляет — FUAFInstanceVariableContainerProxy& ProxyVariableSet = ProxyVariableSets[*FoundIndexPtr];
136 Если (!ProxyVariableSet.VariablesContainer.IsType<FInstancedStruct>())
139   Возвращает false
142 Вызывает InFunction(ProxyVariableSet.VariablesContainer.Get<FInstancedStruct>())
144 Записывает в bIsDirty значение true
145 Записывает в DirtyFlags[*FoundIndexPtr] значение true
146 Вызывает ProxyVariableSet.DirtyFlags.SetRange(0, ProxyVariableSet.DirtyFlags.Num(), true)
148 Возвращает true
```

<a id="sym-337506"></a>

## FUAFInstanceVariableDataProxy::CopyDirty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 151 · function

```
void FUAFInstanceVariableDataProxy::CopyDirty()
```

AST · строки 151–223

```
153 Объявляет — using namespace UE::UAF;
155 Если (bIsDirty)
158   Цикл — for (TConstSetBitIterator<> SetIt(DirtyFlags); SetIt; ++SetIt)
160     Объявляет — const int32 SetIndex = SetIt.GetIndex();
161     Объявляет — FUAFInstanceVariableContainerProxy& ProxySet = ProxyVariableSets[SetIndex];
162     Выбор ветви — switch (ProxySet.VariablesContainer.GetIndex())
164       Ветка FUAFInstanceVariableContainer::FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
166         Объявляет — const FInstancedPropertyBag& ProxyPropertyBag = ProxySet.VariablesContainer.Get<FInstancedPropertyBag>();
167         Объявляет — TConstArrayView<FPropertyBagPropertyDesc> ProxyDescs = ProxyPropertyBag.GetPropertyBagStruct()->GetPropertyDescs();
168         Объявляет — const uint8* SourceContainerPtr = ProxyPropertyBag.GetValue().GetMemory();
170         Объявляет — FUAFInstanceVariableContainer& Set = *Variables->AllSharedVariableContainers[SetIndex].Pin().Get();
171         Объявляет — FInstancedPropertyBag& PropertyBag = Set.VariablesContainer.Get<FInstancedPropertyBag>();
172         Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag.GetPropertyBagStruct()->GetPropertyDescs();
173         Объявляет — uint8* TargetContainerPtr = PropertyBag.GetMutableValue().GetMemory();
175         Цикл — for (TConstSetBitIterator<> It(ProxySet.DirtyFlags); It; ++It)
177           Объявляет — const int32 Index = It.GetIndex();
178           Объявляет — const FProperty* SourceProperty = ProxyDescs[Index].CachedProperty;
179           Объявляет — const FProperty* TargetProperty = Descs[Index].CachedProperty;
180           Вызывает checkSlow(SourceProperty->GetClass() == TargetProperty->GetClass())
181           Объявляет — const uint8* SourcePtr = SourceProperty->ContainerPtrToValuePtr<uint8>(SourceContainerPtr);
182           Объявляет — uint8* TargetPtr = TargetProperty->ContainerPtrToValuePtr<uint8>(TargetContainerPtr);
183           Вызывает SourceProperty->CopyCompleteValue(TargetPtr, SourcePtr)
185         Выходит из ближайшего цикла или switch — break;
187       Ветка FUAFInstanceVariableContainer::FVariablesContainerType::IndexOfType<FInstancedStruct>()
189         Объявляет — const FInstancedStruct& ProxyStruct = ProxySet.VariablesContainer.Get<FInstancedStruct>();
190         Объявляет — const uint8* SourceContainerPtr = ProxyStruct.GetMemory();
191         Объявляет — TConstArrayView<FStructDataCache::FPropertyInfo> ProxyProperties = ProxySet.StructDataCache->GetProperties();
193         Объявляет — FUAFInstanceVariableContainer& Set = *Variables->AllSharedVariableContainers[SetIndex].Pin().Get();
194         Объявляет — FInstancedStruct& Struct = Set.VariablesContainer.Get<FInstancedStruct>();
195         Объявляет — uint8* TargetContainerPtr = Struct.GetMutableMemory();
196         Объявляет — TConstArrayView<FStructDataCache::FPropertyInfo> Properties = Set.StructDataCache->GetProperties();
198         Цикл — for (TConstSetBitIterator<> It(ProxySet.DirtyFlags); It; ++It)
200           Объявляет — const int32 Index = It.GetIndex();
201           Объявляет — const FProperty* SourceProperty = ProxyProperties[Index].Property;
202           Объявляет — const FProperty* TargetProperty = Properties[Index].Property;
203           Вызывает checkSlow(SourceProperty->GetClass() == TargetProperty->GetClass())
204           Объявляет — const uint8* SourcePtr = SourceProperty->ContainerPtrToValuePtr<uint8>(SourceContainerPtr);
205           Объявляет — uint8* TargetPtr = TargetProperty->ContainerPtrToValuePtr<uint8>(TargetContainerPtr);
206           Вызывает SourceProperty->CopyCompleteValue(TargetPtr, SourcePtr)
208         Выходит из ближайшего цикла или switch — break;
210       Ветка default
211         Вызывает checkNoEntry()
212         Выходит из ближайшего цикла или switch — break;
216     Вызывает ProxySet.DirtyFlags.SetRange(0, ProxySet.DirtyFlags.Num(), false)
220   Вызывает DirtyFlags.SetRange(0, DirtyFlags.Num(), false)
221   Записывает в bIsDirty значение false
```

<a id="sym-337507"></a>

## FUAFInstanceVariableDataProxy::IsVariableDirty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/UAFInstanceVariableDataProxy.cpp, строка 225 · function

```
bool FUAFInstanceVariableDataProxy::IsVariableDirty(const FAnimNextVariableReference & InVariable) const
```

AST · строки 225–242

```
227 Если (Variables == nullptr)
229   Возвращает false
232 Объявляет — const FUAFInstanceVariableData::FVariableMapping* FoundMapping = Variables->FindMapping(InVariable);
233 Если (FoundMapping == nullptr)
235   Возвращает false
238 Объявляет — const FUAFInstanceVariableContainerProxy& VariableSet = ProxyVariableSets[FoundMapping->AllSharedVariableContainersIndex];
239 Объявляет — const bool bIsVariableDirty = VariableSet.DirtyFlags[FoundMapping->VariableIndex];
241 Возвращает bIsVariableDirty
```

<a id="sym-337508"></a>

## UE::UAF::FVariableOverrides::FVariableOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.cpp, строка 11 · function

```
UE::UAF::FVariableOverrides::FVariableOverrides(const UUAFRigVMAsset * InAsset,TArray<FOverride> && InOverrides)
```

AST · строки 11–17

```
12 Инициализирует — : Overrides(MoveTemp(InOverrides))
14 Вызывает check(InAsset)
16 Вызывает AssetOrStructData.Set<FAssetType>(InAsset)
```

<a id="sym-337509"></a>

## UE::UAF::FVariableOverrides::FVariableOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.cpp, строка 19 · function

```
UE::UAF::FVariableOverrides::FVariableOverrides(const UScriptStruct * InStruct,TArray<FOverride> && InOverrides)
```

AST · строки 19–24

```
20 Инициализирует — : Overrides(MoveTemp(InOverrides))
22 Вызывает AssetOrStructData.Set<FStructType>(InStruct)
```

<a id="sym-337510"></a>

## UE::UAF::FVariableOverrides::FVariableOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.cpp, строка 26 · function

```
UE::UAF::FVariableOverrides::FVariableOverrides(const IRigVMRuntimeAssetInterface * InRigVMAsset,TArray<FOverride> && InOverrides)
```

AST · строки 26–33

```
27 Инициализирует — :Overrides(MoveTemp(InOverrides))
29 Вызывает check(InRigVMAsset)
30 Объявляет — TScriptInterface<const IRigVMRuntimeAssetInterface> Interface = Cast<const UObject>(InRigVMAsset);
31 Вызывает check(Interface != nullptr)
32 Вызывает AssetOrStructData.Set<FRigVMAssetType>(Interface)
```

<a id="sym-337511"></a>

## UE::UAF::FVariableOverrides::FOverride::FOverride

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 26 · function

```
UE::UAF::FVariableOverrides::FOverride::FOverride(FName InName,const FAnimNextParamType & InType,uint8 * InMemory)
```

AST · строки 26–30

```
27 Инициализирует — : Name(InName) , Type(InType) , Memory(InMemory)
30 Пустое тело функции.
```

<a id="sym-337512"></a>

## UE::UAF::FVariableOverrides::FVariableOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 44 · prototype

```
UE::UAF::FVariableOverrides::FVariableOverrides(const UUAFRigVMAsset * InAsset,TArray<FOverride> && InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337508)

Комментарий исходника

```
Construct a set of overrides for an asset
```

<a id="sym-337513"></a>

## UE::UAF::FVariableOverrides::FVariableOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 47 · prototype

```
UE::UAF::FVariableOverrides::FVariableOverrides(const UScriptStruct * InStruct,TArray<FOverride> && InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337509)

Комментарий исходника

```
Construct a set of overrides for a struct
```

<a id="sym-337514"></a>

## UE::UAF::FVariableOverrides::FVariableOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 50 · prototype

```
UE::UAF::FVariableOverrides::FVariableOverrides(const IRigVMRuntimeAssetInterface * InRigVMAsset,TArray<FOverride> && InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337510)

Комментарий исходника

```
Construct a set of overrides for a IRigVMRuntimeAssetInterface
```

<a id="sym-337515"></a>

## UE::UAF::FVariableOverrides::IsOverrideFor

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 52 · function

```
bool UE::UAF::FVariableOverrides::IsOverrideFor(const UUAFRigVMAsset * InAsset) const
```

AST · строки 52–56

```
54 Объявляет — const TObjectPtr<const UUAFRigVMAsset>* AssetPtr = AssetOrStructData.TryGet<FAssetType>();
55 Возвращает AssetPtr && *AssetPtr == InAsset
```

<a id="sym-337516"></a>

## UE::UAF::FVariableOverrides::IsOverrideFor

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 58 · function

```
bool UE::UAF::FVariableOverrides::IsOverrideFor(const UScriptStruct * InStruct) const
```

AST · строки 58–62

```
60 Объявляет — const TObjectPtr<const UScriptStruct>* StructDataPtr = AssetOrStructData.TryGet<FStructType>();
61 Возвращает StructDataPtr && *StructDataPtr == InStruct
```

<a id="sym-337517"></a>

## UE::UAF::FVariableOverrides::IsOverrideFor

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Variables/VariableOverrides.h, строка 64 · function

```
bool UE::UAF::FVariableOverrides::IsOverrideFor(const IRigVMRuntimeAssetInterface * InRigVMAsset) const
```

AST · строки 64–68

```
66 Объявляет — const FRigVMAssetType* AssetPtr = AssetOrStructData.TryGet<FRigVMAssetType>();
67 Возвращает AssetPtr && *AssetPtr == InRigVMAsset
```

<a id="sym-337518"></a>

## UE::UAF::FFunctionHandle::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionHandle.h, строка 16 · function

```
bool UE::UAF::FFunctionHandle::IsValid() const
```

Результат определяет оператор != для левого операнда FunctionIndex и правого операнда INDEX_NONE.

AST · строки 16–19

```
18 Возвращает FunctionIndex != INDEX_NONE
```

<a id="sym-337519"></a>

## UE::UAF::FFunctionHandle::IsValidForVM

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionHandle.h, строка 23 · function

```
bool UE::UAF::FFunctionHandle::IsValidForVM(uint32 InVMHash) const
```

AST · строки 23–26

```
25 Возвращает IsValid() && VMHash == InVMHash
```

<a id="sym-337520"></a>

## FAnimNextFunctionReference::FAnimNextFunctionReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 23 · prototype

```
FAnimNextFunctionReference::FAnimNextFunctionReference()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337521"></a>

## FAnimNextFunctionReference::FromHeader

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 26 · prototype

```
FAnimNextFunctionReference FAnimNextFunctionReference::FromHeader(const FRigVMGraphFunctionHeader & InHeader,const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0337.md#sym-336259)

Комментарий исходника

```
Construct a reference from a function header and owning asset. Stores the GUID for rename robustness.
```

<a id="sym-337522"></a>

## FAnimNextFunctionReference::FromEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 30 · prototype

```
FAnimNextFunctionReference FAnimNextFunctionReference::FromEventName(FName InEventName,const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0337.md#sym-336260)

<a id="sym-337523"></a>

## FAnimNextFunctionReference::GetFunctionGuid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 34 · function

```
const FGuid & FAnimNextFunctionReference::GetFunctionGuid() const
```

Границы Ctags · строки 34–34

```
34 Возвращает FunctionGuid
```

<a id="sym-337524"></a>

## FAnimNextFunctionReference::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 38 · function

```
FName FAnimNextFunctionReference::GetEventName() const
```

AST · строки 38–38

```
38 Возвращает EventName
```

<a id="sym-337525"></a>

## FAnimNextFunctionReference::GetObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 42 · function

```
TObjectPtr<const UObject> FAnimNextFunctionReference::GetObject() const
```

AST · строки 42–42

```
42 Возвращает Object
```

<a id="sym-337526"></a>

## FAnimNextFunctionReference::IsNone

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 45 · function

```
bool FAnimNextFunctionReference::IsNone() const
```

AST · строки 45–52

```
47 Ветка препроцессора — #if WITH_EDITORONLY_DATA
48   Возвращает !FunctionGuid.IsValid() && EventName.IsNone()
49   Ветка препроцессора — #else
50     Возвращает !FunctionGuid.IsValid()
```

<a id="sym-337527"></a>

## FAnimNextFunctionReference::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 55 · function

```
void FAnimNextFunctionReference::Reset()
```

AST · строки 55–62

```
57 Вызывает FunctionGuid.Invalidate()
58 Ветка препроцессора — #if WITH_EDITORONLY_DATA
59   Записывает в EventName значение NAME_None
61 Записывает в Object значение nullptr
```

<a id="sym-337528"></a>

## FAnimNextFunctionReference::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 64 · function

```
bool FAnimNextFunctionReference::operator ==(const FAnimNextFunctionReference & Other) const
```

AST · строки 64–75

```
66 Если (FunctionGuid.IsValid() && Other.FunctionGuid.IsValid())
68   Возвращает FunctionGuid == Other.FunctionGuid
70 Ветка препроцессора — #if WITH_EDITORONLY_DATA
71   Возвращает EventName == Other.EventName && Object == Other.Object
72   Ветка препроцессора — #else
73     Возвращает false
```

<a id="sym-337529"></a>

## FAnimNextFunctionReference::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 77 · function

```
bool FAnimNextFunctionReference::operator !=(const FAnimNextFunctionReference & Other) const
```

AST · строки 77–80

```
79 Возвращает !(*this == Other)
```

<a id="sym-337530"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextFunctionReference.h, строка 82 · function

```
uint32 GetTypeHash(const FAnimNextFunctionReference & Key)
```

AST · строки 82–93

```
84 Если (Key.FunctionGuid.IsValid())
86   Возвращает GetTypeHash(Key.FunctionGuid)
88 Ветка препроцессора — #if WITH_EDITORONLY_DATA
89   Возвращает HashCombineFast(GetTypeHash(Key.EventName), GetTypeHash(Key.Object))
90   Ветка препроцессора — #else
91     Возвращает 0
```

<a id="sym-337531"></a>

## UE::UAF::TPoolHandle::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextPoolHandle.h, строка 24 · function

```
void UE::UAF::TPoolHandle::Reset()
```

AST · строки 24–28

```
26 Записывает в Index значение MAX_uint32
27 Записывает в SerialNumber значение 0
```

<a id="sym-337532"></a>

## UE::UAF::TPoolHandle::GetUniqueId

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextPoolHandle.h, строка 29 · function

```
uint64 UE::UAF::TPoolHandle::GetUniqueId() const
```

AST · строки 29–29

```
29 Возвращает (static_cast<uint64>(Index) << 32) | static_cast<uint64>(SerialNumber)
```

<a id="sym-337533"></a>

## UE::UAF::TPoolHandle::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextPoolHandle.h, строка 31 · function

```
bool UE::UAF::TPoolHandle::IsValid() const
```

AST · строки 31–34

```
33 Возвращает Index != MAX_uint32 && SerialNumber != 0
```

<a id="sym-337534"></a>

## UE::UAF::TPoolHandle::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextPoolHandle.h, строка 36 · function

```
bool UE::UAF::TPoolHandle::operator ==(const TPoolHandle & InOther) const
```

AST · строки 36–39

```
38 Возвращает Index == InOther.Index && SerialNumber == InOther.SerialNumber
```

<a id="sym-337535"></a>

## UUAFRigVMAsset::UUAFRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 84 · prototype

```
UE_API UUAFRigVMAsset::UUAFRigVMAsset(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0337.md#sym-336267)

<a id="sym-337536"></a>

## UUAFRigVMAsset::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 87 · prototype

```
UE_API void UUAFRigVMAsset::BeginDestroy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336268)

Комментарий исходника

```
UObject interface
```

<a id="sym-337537"></a>

## UUAFRigVMAsset::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 88 · prototype

```
UE_API void UUAFRigVMAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0337.md#sym-336269)

<a id="sym-337538"></a>

## UUAFRigVMAsset::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 89 · prototype

```
UE_API void UUAFRigVMAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0337.md#sym-336270)

<a id="sym-337539"></a>

## UUAFRigVMAsset::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 90 · prototype

```
UE_API void UUAFRigVMAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336271)

<a id="sym-337540"></a>

## UUAFRigVMAsset::PreDuplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 91 · prototype

```
UE_API void UUAFRigVMAsset::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336272)

<a id="sym-337541"></a>

## UUAFRigVMAsset::GetVariableDefaults

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 95 · function

```
const FInstancedPropertyBag & UUAFRigVMAsset::GetVariableDefaults() const
```

Границы Ctags · строки 95–95

```
95 Возвращает VariableDefaults
```

<a id="sym-337542"></a>

## UUAFRigVMAsset::GetRigVM

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 98 · function

```
const URigVM * UUAFRigVMAsset::GetRigVM() const
```

AST · строки 98–98

```
98 Возвращает RigVM
```

<a id="sym-337543"></a>

## UUAFRigVMAsset::CallFunctionHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 101 · prototype

```
UE_API void UUAFRigVMAsset::CallFunctionHandle(UE::UAF::FFunctionHandle InHandle,FRigVMExtendedExecuteContext & InContext,FInstancedPropertyBag & InArgs)
```

[Разбор связанной реализации](symbols-0337.md#sym-336275)

Комментарий исходника

```
Call a function handle using a property bag as arguments.
```

<a id="sym-337544"></a>

## UUAFRigVMAsset::ExecuteParameterlessFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 105 · prototype

```
UE_API bool UUAFRigVMAsset::ExecuteParameterlessFunction(UE::UAF::FFunctionHandle InHandle,FRigVMExtendedExecuteContext & InContext,void * OutReturnValue,int32 ReturnValueSize)
```

[Разбор связанной реализации](symbols-0337.md#sym-336274)

Комментарий исходника

```
Execute a parameterless function and copy its return value into OutReturnValue.
The function must have exactly 1 arg (the return value output). Returns true on success.
```

<a id="sym-337545"></a>

## UUAFRigVMAsset::GetFunctionHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 108 · prototype

```
UE_API UE::UAF::FFunctionHandle UUAFRigVMAsset::GetFunctionHandle(const FGuid & InFunctionGuid) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336276)

Комментарий исходника

```
Get a function handle given its stable GUID
```

<a id="sym-337546"></a>

## UUAFRigVMAsset::GetFunctionHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 111 · prototype

```
UE_API UE::UAF::FFunctionHandle UUAFRigVMAsset::GetFunctionHandle(FName InEventName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336277)

Комментарий исходника

```
Get a function handle given its mangled event name (backward compat)
```

<a id="sym-337547"></a>

## UUAFRigVMAsset::OnCompileJobStarted

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 116 · prototype

```
UE_API FOnCompileJobEvent & UUAFRigVMAsset::OnCompileJobStarted()
```

[Разбор связанной реализации](symbols-0337.md#sym-336278)

<a id="sym-337548"></a>

## UUAFRigVMAsset::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 119 · prototype

```
UE_API FOnCompileJobEvent & UUAFRigVMAsset::OnCompileJobFinished()
```

[Разбор связанной реализации](symbols-0337.md#sym-336279)

Комментарий исходника

```
Delegate called in editor when an asset's compilation has finished (and instances can be re-allocated)
```

<a id="sym-337549"></a>

## UUAFRigVMAsset::GetReferencedVariableAssets

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 123 · function

```
TConstArrayView<TObjectPtr<const UUAFRigVMAsset>> UUAFRigVMAsset::GetReferencedVariableAssets() const
```

AST · строки 123–123

```
123 Возвращает ReferencedVariableAssets
```

<a id="sym-337550"></a>

## UUAFRigVMAsset::GetReferencedVariableStructs

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 126 · function

```
TConstArrayView<TObjectPtr<const UScriptStruct>> UUAFRigVMAsset::GetReferencedVariableStructs() const
```

AST · строки 126–126

```
126 Возвращает ReferencedVariableStructs
```

<a id="sym-337551"></a>

## UUAFRigVMAsset::GetReferencedVariableRigVMAssets

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 129 · function

```
TConstArrayView<TScriptInterface<const IRigVMRuntimeAssetInterface>> UUAFRigVMAsset::GetReferencedVariableRigVMAssets() const
```

AST · строки 129–129

```
129 Возвращает ReferencedVariableRigVMAssets
```

<a id="sym-337552"></a>

## UUAFRigVMAsset::GetExternalVariablesImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/AnimNextRigVMAsset.h, строка 133 · prototype

```
UE_API TArray<FRigVMExternalVariable> UUAFRigVMAsset::GetExternalVariablesImpl(bool bFallbackToBlueprint) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336273)

Комментарий исходника

```
URigVMHost interface
```

<a id="sym-337553"></a>

## FBindableValueBase::FBindableValueBase

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 31 · prototype

```
FBindableValueBase::FBindableValueBase()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337554"></a>

## FBindableValueBase::~FBindableValueBase

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 32 · prototype

```
FBindableValueBase::~FBindableValueBase()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337555"></a>

## FBindableValueBase::FBindableValueBase

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 34 · function

```
FBindableValueBase::FBindableValueBase(const FBindableValueBase & Other)
```

AST · строки 34–36

```
35 Инициализирует — : Binding(Other.Binding ? MakeUnique<FUAFPropertyBinding>(*Other.Binding) : nullptr)
36 Пустое тело функции.
```

<a id="sym-337556"></a>

## FBindableValueBase::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 38 · function

```
FBindableValueBase & FBindableValueBase::operator =(const FBindableValueBase & Other)
```

Границы Ctags · строки 38–45

```
40 Если (this != &Other)
42   Записывает в Binding значение Other.Binding ? MakeUnique<FUAFPropertyBinding>(*Other.Binding) : nullptr
44 Возвращает *this
```

<a id="sym-337557"></a>

## FBindableValueBase::FBindableValueBase

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 47 · prototype

```
FBindableValueBase::FBindableValueBase(FBindableValueBase &&)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337558"></a>

## FBindableValueBase::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 48 · prototype

```
FBindableValueBase & FBindableValueBase::operator =(FBindableValueBase &&)
```

Явное объявление · строки 48–48

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-337559"></a>

## FBindableValueBase::HasBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 50 · function

```
bool FBindableValueBase::HasBinding() const
```

Возвращает результат Binding.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Binding.IsValid()
```

<a id="sym-337560"></a>

## FBindableValueBase::GetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 51 · function

```
const FUAFPropertyBinding * FBindableValueBase::GetBinding() const
```

Возвращает результат Binding.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Binding.Get()
```

<a id="sym-337561"></a>

## FBindableValueBase::SetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 56 · function

```
void FBindableValueBase::SetBinding(const FUAFPropertyBinding & InBinding)
```

AST · строки 56–67

```
58 Если (Binding.IsValid())
61   Записывает в *Binding.Get() значение InBinding
63 Иначе
65   Записывает в Binding значение MakeUnique<FUAFPropertyBinding>(InBinding)
```

<a id="sym-337562"></a>

## FBindableValueBase::SetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 69 · function

```
void FBindableValueBase::SetBinding(FUAFPropertyBinding && InBinding)
```

AST · строки 69–80

```
71 Если (Binding.IsValid())
74   Записывает в *Binding.Get() значение MoveTemp(InBinding)
76 Иначе
78   Записывает в Binding значение MakeUnique<FUAFPropertyBinding>(MoveTemp(InBinding))
```

<a id="sym-337563"></a>

## FBindableValueBase::ClearBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 82 · function

```
void FBindableValueBase::ClearBinding()
```

Передаёт управление Binding.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Binding.Reset()
```

<a id="sym-337564"></a>

## FBindableValueBase::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 96 · prototype

```
bool FBindableValueBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0337.md#sym-336299)

Комментарий исходника

```
Custom serialization is required because the Binding field is stored as a TUniquePtr<FUAFPropertyBinding>,
which is not supported by UPROPERTY serialization. Three serialization paths are needed:
  - Serialize(FArchive&): binary path (WithSerializer trait)
  - ExportTextItem/ImportTextItem: text path (WithExportTextItem/WithImportTextItem traits),
    used by RigVM text round-trip and property copy/paste
The binding is exported as a __Binding=(...) pseudo-property appended to the struct's text.
Each concrete subclass must declare its own TStructOpsTypeTraits (UE does not inherit traits).
```

<a id="sym-337565"></a>

## FBindableValueBase::ExportTextItem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 97 · prototype

```
bool FBindableValueBase::ExportTextItem(FString & ValueStr,const FBindableValueBase & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336304)

<a id="sym-337566"></a>

## FBindableValueBase::ImportTextItem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 99 · prototype

```
bool FBindableValueBase::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0337.md#sym-336305)

<a id="sym-337567"></a>

## FBindableValueBase::BindingsIdentical

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 107 · prototype

```
bool FBindableValueBase::BindingsIdentical(const FBindableValueBase * Other,const UScriptStruct * ConcreteStruct,uint32 PortFlags) const
```

Комментарий исходника

```
Compares this bindable value against Other, including the non-UPROPERTY Binding.
Without this, delta serialization skips the struct when all UPROPERTYs match defaults,
silently dropping the binding. Called by per-type Identical() via DECLARE_BINDABLE_IDENTICAL.
```

<a id="sym-337568"></a>

## FBindableValueBase::ExportBindingText

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 111 · prototype

```
void FBindableValueBase::ExportBindingText(FString & ValueStr,const FUAFPropertyBinding * InBinding,int32 PortFlags)
```

[Разбор связанной реализации](symbols-0337.md#sym-336300)

Комментарий исходника

```
Shared helpers for text serialization — called by concrete subclasses via IMPLEMENT_BINDABLE_TEXT_SERIALIZATION.
```

<a id="sym-337569"></a>

## FBindableValueBase::ImportBindingText

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 112 · prototype

```
bool FBindableValueBase::ImportBindingText(const TCHAR * & Buffer,TUniquePtr<FUAFPropertyBinding> & OutBinding,int32 PortFlags)
```

[Разбор связанной реализации](symbols-0337.md#sym-336303)

<a id="sym-337570"></a>

## UE::UAF::Private::ResolveBindableValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 122 · prototype

```
T UE::UAF::Private::ResolveBindableValue(const BindableType & Bindable,FUAFAssetInstance * Instance)
```

[Разбор связанной реализации](symbols-0337.md#sym-336284)

<a id="sym-337571"></a>

## FBindableBool::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 185 · prototype

```
FBindableBool FBindableBool::DECLARE_BINDABLE_IDENTICAL(FBindableBool)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337572"></a>

## FBindableBool::FBindableBool

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 188 · function

```
FBindableBool::FBindableBool(bool InValue)
```

AST · строки 188–188

```
188 Инициализирует — : ConstantValue(InValue)
188 Пустое тело функции.
```

<a id="sym-337573"></a>

## FBindableBool::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 191 · prototype

```
bool FBindableBool::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336285)

Комментарий исходника

```
Resolve the binding against Instance (may be null), falling back to ConstantValue.
```

<a id="sym-337574"></a>

## FBindableBool::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 193 · function

```
bool FBindableBool::GetConstantValue() const
```

AST · строки 193–193

```
193 Возвращает ConstantValue
```

<a id="sym-337575"></a>

## FBindableBool::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 194 · function

```
void FBindableBool::SetConstantValue(bool InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в ConstantValue значение InValue
```

<a id="sym-337576"></a>

## FBindableFloat::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 212 · prototype

```
FBindableFloat FBindableFloat::DECLARE_BINDABLE_IDENTICAL(FBindableFloat)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337577"></a>

## FBindableFloat::FBindableFloat

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 215 · function

```
FBindableFloat::FBindableFloat(float InValue)
```

AST · строки 215–215

```
215 Инициализирует — : ConstantValue(InValue)
215 Пустое тело функции.
```

<a id="sym-337578"></a>

## FBindableFloat::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 217 · prototype

```
float FBindableFloat::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336286)

<a id="sym-337579"></a>

## FBindableFloat::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 219 · function

```
float FBindableFloat::GetConstantValue() const
```

AST · строки 219–219

```
219 Возвращает ConstantValue
```

<a id="sym-337580"></a>

## FBindableFloat::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 220 · function

```
void FBindableFloat::SetConstantValue(float InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в ConstantValue значение InValue
```

<a id="sym-337581"></a>

## FBindableDouble::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 238 · prototype

```
FBindableDouble FBindableDouble::DECLARE_BINDABLE_IDENTICAL(FBindableDouble)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337582"></a>

## FBindableDouble::FBindableDouble

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 241 · function

```
FBindableDouble::FBindableDouble(double InValue)
```

AST · строки 241–241

```
241 Инициализирует — : ConstantValue(InValue)
241 Пустое тело функции.
```

<a id="sym-337583"></a>

## FBindableDouble::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 243 · prototype

```
double FBindableDouble::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336287)

<a id="sym-337584"></a>

## FBindableDouble::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 245 · function

```
double FBindableDouble::GetConstantValue() const
```

AST · строки 245–245

```
245 Возвращает ConstantValue
```

<a id="sym-337585"></a>

## FBindableDouble::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 246 · function

```
void FBindableDouble::SetConstantValue(double InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в ConstantValue значение InValue
```

<a id="sym-337586"></a>

## FBindableInt32::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 264 · prototype

```
FBindableInt32 FBindableInt32::DECLARE_BINDABLE_IDENTICAL(FBindableInt32)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337587"></a>

## FBindableInt32::FBindableInt32

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 267 · function

```
FBindableInt32::FBindableInt32(int32 InValue)
```

AST · строки 267–267

```
267 Инициализирует — : ConstantValue(InValue)
267 Пустое тело функции.
```

<a id="sym-337588"></a>

## FBindableInt32::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 269 · prototype

```
int32 FBindableInt32::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336288)

<a id="sym-337589"></a>

## FBindableInt32::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 271 · function

```
int32 FBindableInt32::GetConstantValue() const
```

AST · строки 271–271

```
271 Возвращает ConstantValue
```

<a id="sym-337590"></a>

## FBindableInt32::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 272 · function

```
void FBindableInt32::SetConstantValue(int32 InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–272

```
272 Записывает в ConstantValue значение InValue
```

<a id="sym-337591"></a>

## FBindableInt64::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 290 · prototype

```
FBindableInt64 FBindableInt64::DECLARE_BINDABLE_IDENTICAL(FBindableInt64)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337592"></a>

## FBindableInt64::FBindableInt64

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 293 · function

```
FBindableInt64::FBindableInt64(int64 InValue)
```

AST · строки 293–293

```
293 Инициализирует — : ConstantValue(InValue)
293 Пустое тело функции.
```

<a id="sym-337593"></a>

## FBindableInt64::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 295 · prototype

```
int64 FBindableInt64::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336289)

<a id="sym-337594"></a>

## FBindableInt64::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 297 · function

```
int64 FBindableInt64::GetConstantValue() const
```

AST · строки 297–297

```
297 Возвращает ConstantValue
```

<a id="sym-337595"></a>

## FBindableInt64::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 298 · function

```
void FBindableInt64::SetConstantValue(int64 InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–298

```
298 Записывает в ConstantValue значение InValue
```

<a id="sym-337596"></a>

## FBindableByte::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 316 · prototype

```
FBindableByte FBindableByte::DECLARE_BINDABLE_IDENTICAL(FBindableByte)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337597"></a>

## FBindableByte::FBindableByte

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 319 · function

```
FBindableByte::FBindableByte(uint8 InValue)
```

AST · строки 319–319

```
319 Инициализирует — : ConstantValue(InValue)
319 Пустое тело функции.
```

<a id="sym-337598"></a>

## FBindableByte::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 321 · prototype

```
uint8 FBindableByte::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336290)

<a id="sym-337599"></a>

## FBindableByte::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 323 · function

```
uint8 FBindableByte::GetConstantValue() const
```

AST · строки 323–323

```
323 Возвращает ConstantValue
```

<a id="sym-337600"></a>

## FBindableByte::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 324 · function

```
void FBindableByte::SetConstantValue(uint8 InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–324

```
324 Записывает в ConstantValue значение InValue
```

<a id="sym-337601"></a>

## FBindableName::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 342 · prototype

```
FBindableName FBindableName::DECLARE_BINDABLE_IDENTICAL(FBindableName)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337602"></a>

## FBindableName::FBindableName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 345 · function

```
FBindableName::FBindableName(FName InValue)
```

AST · строки 345–345

```
345 Инициализирует — : ConstantValue(InValue)
345 Пустое тело функции.
```

<a id="sym-337603"></a>

## FBindableName::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 347 · prototype

```
FName FBindableName::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336291)

<a id="sym-337604"></a>

## FBindableName::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 349 · function

```
const FName & FBindableName::GetConstantValue() const
```

Границы Ctags · строки 349–349

```
349 Возвращает ConstantValue
```

<a id="sym-337605"></a>

## FBindableName::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 350 · function

```
void FBindableName::SetConstantValue(const FName & InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 350–350

```
350 Записывает в ConstantValue значение InValue
```

<a id="sym-337606"></a>

## FBindableVector::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 368 · prototype

```
FBindableVector FBindableVector::DECLARE_BINDABLE_IDENTICAL(FBindableVector)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337607"></a>

## FBindableVector::FBindableVector

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 371 · function

```
FBindableVector::FBindableVector(const FVector & InValue)
```

AST · строки 371–371

```
371 Инициализирует — : ConstantValue(InValue)
371 Пустое тело функции.
```

<a id="sym-337608"></a>

## FBindableVector::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 373 · prototype

```
FVector FBindableVector::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336292)

<a id="sym-337609"></a>

## FBindableVector::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 375 · function

```
const FVector & FBindableVector::GetConstantValue() const
```

Границы Ctags · строки 375–375

```
375 Возвращает ConstantValue
```

<a id="sym-337610"></a>

## FBindableVector::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 376 · function

```
void FBindableVector::SetConstantValue(const FVector & InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 376–376

```
376 Записывает в ConstantValue значение InValue
```

<a id="sym-337611"></a>

## FBindableQuat::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 394 · prototype

```
FBindableQuat FBindableQuat::DECLARE_BINDABLE_IDENTICAL(FBindableQuat)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337612"></a>

## FBindableQuat::FBindableQuat

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 397 · function

```
FBindableQuat::FBindableQuat(const FQuat & InValue)
```

AST · строки 397–397

```
397 Инициализирует — : ConstantValue(InValue)
397 Пустое тело функции.
```

<a id="sym-337613"></a>

## FBindableQuat::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 399 · prototype

```
FQuat FBindableQuat::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336293)

<a id="sym-337614"></a>

## FBindableQuat::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 401 · function

```
const FQuat & FBindableQuat::GetConstantValue() const
```

Границы Ctags · строки 401–401

```
401 Возвращает ConstantValue
```

<a id="sym-337615"></a>

## FBindableQuat::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 402 · function

```
void FBindableQuat::SetConstantValue(const FQuat & InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 402–402

```
402 Записывает в ConstantValue значение InValue
```

<a id="sym-337616"></a>

## FBindableTransform::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 420 · prototype

```
FBindableTransform FBindableTransform::DECLARE_BINDABLE_IDENTICAL(FBindableTransform)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337617"></a>

## FBindableTransform::FBindableTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 423 · function

```
FBindableTransform::FBindableTransform(const FTransform & InValue)
```

AST · строки 423–423

```
423 Инициализирует — : ConstantValue(InValue)
423 Пустое тело функции.
```

<a id="sym-337618"></a>

## FBindableTransform::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 425 · prototype

```
FTransform FBindableTransform::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336294)

<a id="sym-337619"></a>

## FBindableTransform::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 427 · function

```
const FTransform & FBindableTransform::GetConstantValue() const
```

Границы Ctags · строки 427–427

```
427 Возвращает ConstantValue
```

<a id="sym-337620"></a>

## FBindableTransform::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 428 · function

```
void FBindableTransform::SetConstantValue(const FTransform & InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–428

```
428 Записывает в ConstantValue значение InValue
```

<a id="sym-337621"></a>

## FBindableEnum::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 458 · prototype

```
FBindableEnum FBindableEnum::DECLARE_BINDABLE_IDENTICAL(FBindableEnum)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337622"></a>

## FBindableEnum::FBindableEnum

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 461 · function

```
FBindableEnum::FBindableEnum(UEnum * InEnumClass)
```

AST · строки 461–461

```
461 Инициализирует — : EnumClass(InEnumClass)
461 Пустое тело функции.
```

<a id="sym-337623"></a>

## FBindableEnum::FBindableEnum

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 465 · function

```
requires (bool (TIsUEnumClass<T>::Value)) FBindableEnum::FBindableEnum(T InValue)
```

AST · строки 465–471

```
466 Инициализирует — : EnumClass(StaticEnum<T>()) , ConstantValue(static_cast<int32>(InValue))
469 Операция — static_assert(sizeof(T) <= sizeof(int32), "FBindableEnum only supports enums with underlying types up to 32 bits.");
```

<a id="sym-337624"></a>

## FBindableEnum::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 473 · prototype

```
int32 FBindableEnum::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336295)

<a id="sym-337625"></a>

## FBindableEnum::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 477 · function

```
requires (bool (TIsUEnumClass<T>::Value))T FBindableEnum::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 477–482

```
479 Операция — static_assert(sizeof(T) <= sizeof(int32), "FBindableEnum only supports enums with underlying types up to 32 bits.");
481 Возвращает static_cast<T>(GetValue(Instance))
```

<a id="sym-337626"></a>

## FBindableEnum::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 484 · function

```
int32 FBindableEnum::GetConstantValue() const
```

AST · строки 484–484

```
484 Возвращает ConstantValue
```

<a id="sym-337627"></a>

## FBindableEnum::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 485 · function

```
void FBindableEnum::SetConstantValue(int32 InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 485–485

```
485 Записывает в ConstantValue значение InValue
```

<a id="sym-337628"></a>

## FBindableEnum::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 489 · function

```
requires (bool (TIsUEnumClass<T>::Value))T FBindableEnum::GetConstantValue() const
```

AST · строки 489–494

```
491 Операция — static_assert(sizeof(T) <= sizeof(int32), "FBindableEnum only supports enums with underlying types up to 32 bits.");
493 Возвращает static_cast<T>(ConstantValue)
```

<a id="sym-337629"></a>

## FBindableEnum::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 498 · function

```
requires (bool (TIsUEnumClass<T>::Value))void FBindableEnum::SetConstantValue(T InValue)
```

AST · строки 498–503

```
500 Операция — static_assert(sizeof(T) <= sizeof(int32), "FBindableEnum only supports enums with underlying types up to 32 bits.");
502 Записывает в ConstantValue значение static_cast<int32>(InValue)
```

<a id="sym-337630"></a>

## FBindableEnum::GetEnumClass

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 505 · function

```
UEnum * FBindableEnum::GetEnumClass() const
```

AST · строки 505–505

```
505 Возвращает EnumClass
```

<a id="sym-337631"></a>

## FBindableEnum::SetEnumClass

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 506 · function

```
void FBindableEnum::SetEnumClass(UEnum * InEnumClass)
```

Выполняет присваивание EnumClass из InEnumClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 506–506

```
506 Записывает в EnumClass значение InEnumClass
```

<a id="sym-337632"></a>

## FBindableStruct::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 540 · prototype

```
FBindableStruct FBindableStruct::DECLARE_BINDABLE_IDENTICAL(FBindableStruct)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337633"></a>

## FBindableStruct::FBindableStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 543 · function

```
FBindableStruct::FBindableStruct(UScriptStruct * InStructClass)
```

AST · строки 543–543

```
543 Инициализирует — : StructClass(InStructClass)
543 Пустое тело функции.
```

<a id="sym-337634"></a>

## FBindableStruct::FBindableStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 547 · function

```
FBindableStruct::FBindableStruct(const T & InValue)
```

AST · строки 547–551

```
548 Инициализирует — : StructClass(TBaseStructure<T>::Get()) , ConstantValue(FInstancedStruct::Make(InValue))
550 Пустое тело функции.
```

<a id="sym-337635"></a>

## FBindableStruct::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 558 · function

```
void FBindableStruct::GetValue(FUAFAssetInstance * Instance,T & OutValue) const
```

AST · строки 558–561

```
560 Вызывает GetValueToMem(Instance, TBaseStructure<T>::Get(), &OutValue)
```

<a id="sym-337636"></a>

## FBindableStruct::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 563 · function

```
const FInstancedStruct & FBindableStruct::GetConstantValue() const
```

Границы Ctags · строки 563–563

```
563 Возвращает ConstantValue
```

<a id="sym-337637"></a>

## FBindableStruct::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 564 · function

```
void FBindableStruct::SetConstantValue(const FInstancedStruct & InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 564–564

```
564 Записывает в ConstantValue значение InValue
```

<a id="sym-337638"></a>

## FBindableStruct::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 565 · function

```
void FBindableStruct::SetConstantValue(FInstancedStruct && InValue)
```

AST · строки 565–565

```
565 Записывает в ConstantValue значение MoveTemp(InValue)
```

<a id="sym-337639"></a>

## FBindableStruct::GetStructClass

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 567 · function

```
UScriptStruct * FBindableStruct::GetStructClass() const
```

AST · строки 567–567

```
567 Возвращает StructClass
```

<a id="sym-337640"></a>

## FBindableStruct::SetStructClass

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 568 · function

```
void FBindableStruct::SetStructClass(UScriptStruct * InStructClass)
```

Выполняет присваивание StructClass из InStructClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 568–568

```
568 Записывает в StructClass значение InStructClass
```

<a id="sym-337641"></a>

## FBindableStruct::GetValueToMem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 572 · prototype

```
void FBindableStruct::GetValueToMem(FUAFAssetInstance * Instance,const UScriptStruct * ExpectedStruct,void * OutMem) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336296)

Комментарий исходника

```
Non-templated implementation; called by GetValue<T>.
```

<a id="sym-337642"></a>

## FBindableObject::DECLARE_BINDABLE_IDENTICAL

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 600 · prototype

```
FBindableObject FBindableObject::DECLARE_BINDABLE_IDENTICAL(FBindableObject)
```

[Одноимённые определения макроса](macros.md#macro-241)

<a id="sym-337643"></a>

## FBindableObject::FBindableObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 603 · function

```
FBindableObject::FBindableObject(UObject * InValue)
```

AST · строки 603–603

```
603 Инициализирует — : ConstantValue(InValue)
603 Пустое тело функции.
```

<a id="sym-337644"></a>

## FBindableObject::FBindableObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 604 · function

```
FBindableObject::FBindableObject(UClass * InObjectClass)
```

AST · строки 604–604

```
604 Инициализирует — : ObjectClass(InObjectClass)
604 Пустое тело функции.
```

<a id="sym-337645"></a>

## FBindableObject::FBindableObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 605 · function

```
FBindableObject::FBindableObject(UObject * InValue,UClass * InObjectClass)
```

AST · строки 605–609

```
606 Инициализирует — : ObjectClass(InObjectClass) , ConstantValue(InValue)
608 Пустое тело функции.
```

<a id="sym-337646"></a>

## FBindableObject::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 611 · prototype

```
UObject * FBindableObject::GetValue(FUAFAssetInstance * Instance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336298)

<a id="sym-337647"></a>

## FBindableObject::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 614 · function

```
requires (std::is_base_of_v<UObject,std::decay_t<T>>)T * FBindableObject::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 614–618

```
616 Вызывает checkf(ObjectClass == nullptr || ObjectClass == T::StaticClass(), TEXT("Attempting to cast to incompatible object type."))
617 Возвращает static_cast<T*>(GetValue(Instance))
```

<a id="sym-337648"></a>

## FBindableObject::GetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 620 · function

```
UObject * FBindableObject::GetConstantValue() const
```

AST · строки 620–620

```
620 Возвращает ConstantValue
```

<a id="sym-337649"></a>

## FBindableObject::SetConstantValue

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 621 · function

```
void FBindableObject::SetConstantValue(UObject * InValue)
```

Выполняет присваивание ConstantValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 621–621

```
621 Записывает в ConstantValue значение InValue
```

<a id="sym-337650"></a>

## FBindableObject::GetObjectClass

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 623 · function

```
UClass * FBindableObject::GetObjectClass() const
```

AST · строки 623–623

```
623 Возвращает ObjectClass
```

<a id="sym-337651"></a>

## FBindableObject::SetObjectClass

Plugins/Experimental/UAF/UAF/Source/UAF/Public/BindableValue/UAFBindableTypes.h, строка 624 · function

```
void FBindableObject::SetObjectClass(UClass * InClass)
```

Выполняет присваивание ObjectClass из InClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 624–624

```
624 Записывает в ObjectClass значение InClass
```

<a id="sym-337652"></a>

## UUAFComponent::OnRegister

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 82 · prototype

```
void UUAFComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0337.md#sym-336307)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-337653"></a>

## UUAFComponent::OnUnregister

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 83 · prototype

```
void UUAFComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0337.md#sym-336309)

<a id="sym-337654"></a>

## UUAFComponent::BeginPlay

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 84 · prototype

```
void UUAFComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0337.md#sym-336310)

<a id="sym-337655"></a>

## UUAFComponent::EndPlay

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 85 · prototype

```
void UUAFComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0337.md#sym-336311)

<a id="sym-337656"></a>

## UUAFComponent::Activate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 86 · prototype

```
void UUAFComponent::Activate(bool bReset=false)
```

[Разбор связанной реализации](symbols-0337.md#sym-336329)

<a id="sym-337657"></a>

## UUAFComponent::Deactivate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 87 · prototype

```
void UUAFComponent::Deactivate()
```

[Разбор связанной реализации](symbols-0337.md#sym-336330)

<a id="sym-337658"></a>

## UUAFComponent::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 90 · prototype

```
void UUAFComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0337.md#sym-336312)

Комментарий исходника

```
UObject interface
```

<a id="sym-337659"></a>

## UUAFComponent::GetInputData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 93 · prototype

```
FInputData UUAFComponent::GetInputData() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336313)

Комментарий исходника

```
ISystemOutputAdapter interface
```

<a id="sym-337660"></a>

## UUAFComponent::SignalOutputWritten

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 94 · prototype

```
void UUAFComponent::SignalOutputWritten(const UE::UAF::FModuleTaskContext & InContext)
```

[Разбор связанной реализации](symbols-0337.md#sym-336314)

<a id="sym-337661"></a>

## UUAFComponent::BlueprintSetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 102 · prototype

```
void UUAFComponent::BlueprintSetVariable(FName Name,int32 Value)
```

[Разбор связанной реализации](symbols-0337.md#sym-336317)

Комментарий исходника

```
Sets a system variable's value.
@param    Name     The name of the variable to set
@param    Value    The value to set the variable to
```

<a id="sym-337662"></a>

## UUAFComponent::BlueprintSetVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 108 · prototype

```
void UUAFComponent::BlueprintSetVariableReference(const FAnimNextVariableReference & Variable,const int32 & Value)
```

[Разбор связанной реализации](symbols-0337.md#sym-336319)

Комментарий исходника

```
Sets a system variable's value.
@param    Variable The variable to set
@param    Value    The value to set the variable to
```

<a id="sym-337663"></a>

## UUAFComponent::BlueprintGetVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 114 · prototype

```
void UUAFComponent::BlueprintGetVariableReference(const FAnimNextVariableReference & Variable,int32 & Value)
```

[Разбор связанной реализации](symbols-0337.md#sym-336320)

Комментарий исходника

```
Gets a system variable's value.
@param    Variable The variable to get
@param    Value    The return value of the variable
```

<a id="sym-337664"></a>

## UUAFComponent::BlueprintSetInputBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 120 · prototype

```
void UUAFComponent::BlueprintSetInputBinding(const FAnimNextVariableReference & Variable,UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0337.md#sym-336349)

Комментарий исходника

```
Sets a system's (of FValueBundle type) variable.
@param    Variable The variable to set
@param    Component    The component to use as input source
```

<a id="sym-337665"></a>

## UUAFComponent::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 127 · function

```
bool UUAFComponent::SetVariable(const FAnimNextVariableReference & InVariable,const ValueType & InValue)
```

AST · строки 127–130

```
129 Возвращает SetVariableInternal(InVariable, FAnimNextParamType::GetType<ValueType>(), TConstArrayView<uint8>(reinterpret_cast<const uint8*>(&InValue), sizeof(ValueType))) == EPropertyBagResult::Success
```

<a id="sym-337666"></a>

## UUAFComponent::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 137 · function

```
bool UUAFComponent::GetVariable(const FAnimNextVariableReference & InVariable,ValueType & OutValue)
```

AST · строки 137–140

```
139 Возвращает GetVariableInternal(InVariable, FAnimNextParamType::GetType<ValueType>(), TArrayView<uint8>(reinterpret_cast<uint8*>(&OutValue), sizeof(ValueType))) == EPropertyBagResult::Success
```

<a id="sym-337667"></a>

## UUAFComponent::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 148 · function

```
bool UUAFComponent::WriteVariable(const FAnimNextVariableReference & InVariable,TFunctionRef<void (ValueType &)> InFunction)
```

AST · строки 148–154

```
150 Возвращает WriteVariableInternal(InVariable, FAnimNextParamType::GetType<ValueType>(), [&InFunction](TArrayView<uint8> InData) { InFunction(*reinterpret_cast<ValueType*>(InData.GetData())); }) == EPropertyBagResult::Success
```

<a id="sym-337668"></a>

## UUAFComponent::WriteVariable::__anon0587eeb10102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 151 · function

```
UUAFComponent::WriteVariable::__anon0587eeb10102(TArrayView<uint8> InData)
```

Лямбда AST · строки 151–153

```
150 Захват лямбды — [&InFunction]
152 Вызывает InFunction(*reinterpret_cast<ValueType*>(InData.GetData()))
```

<a id="sym-337669"></a>

## UUAFComponent::ShowDebugDrawing

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 158 · prototype

```
void UUAFComponent::ShowDebugDrawing(bool bShowDebugDrawing)
```

[Разбор связанной реализации](symbols-0337.md#sym-336331)

Комментарий исходника

```
Enable or disable debug drawing. Note only works in builds with UE_ENABLE_DEBUG_DRAWING enabled
```

<a id="sym-337670"></a>

## UUAFComponent::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 161 · prototype

```
void UUAFComponent::QueueTask(FName InModuleEventName,TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction,UE::UAF::ETaskRunLocation InLocation=UE::UAF::ETaskRunLocation::Before)
```

[Разбор связанной реализации](symbols-0337.md#sym-336332)

Комментарий исходника

```
Queue a task to run during execution
```

<a id="sym-337671"></a>

## UUAFComponent::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 165 · prototype

```
void UUAFComponent::QueueInputTraitEvent(FAnimNextTraitEventPtr Event)
```

[Разбор связанной реализации](symbols-0337.md#sym-336333)

Комментарий исходника

```
Queues an input trait event
Input events will be processed in the next graph update after they are queued
```

<a id="sym-337672"></a>

## UUAFComponent::GetSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 169 · prototype

```
FUAFWeakSystemReference UUAFComponent::GetSystemReference() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336347)

Комментарий исходника

```
Get a reference to the registered system
```

<a id="sym-337673"></a>

## UUAFComponent::FindTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 173 · prototype

```
const FTickFunction * UUAFComponent::FindTickFunction(FName InEventName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336334)

Комментарий исходника

```
Find the tick function for the specified event
@param	InEventName			The event associated to the wanted tick function
```

<a id="sym-337674"></a>

## UUAFComponent::AddPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 179 · prototype

```
void UUAFComponent::AddPrerequisite(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336335)

Комментарий исходника

```
Add a prerequisite tick function dependency to the specified event
@param	InObject			The object that owns the tick function
@param	InTickFunction		The tick function to depend on
@param	InEventName			The event to add the dependency to
```

<a id="sym-337675"></a>

## UUAFComponent::AddComponentPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 186 · prototype

```
void UUAFComponent::AddComponentPrerequisite(UActorComponent * Component,FName EventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336336)

Комментарий исходника

```
Add a prerequisite dependency on the component's primary tick function to the specified event
The component will tick before the event
@param	Component			The component to add as a prerequisite
@param	EventName			The event to add the dependency to
```

<a id="sym-337676"></a>

## UUAFComponent::AddSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 192 · prototype

```
void UUAFComponent::AddSubsequent(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336337)

Комментарий исходника

```
Add a subsequent tick function dependency to the specified event
@param	InObject			The object that owns the tick function
@param	InTickFunction		The tick function to depend on
@param	InEventName			The event to add the dependency to
```

<a id="sym-337677"></a>

## UUAFComponent::AddComponentSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 199 · prototype

```
void UUAFComponent::AddComponentSubsequent(UActorComponent * Component,FName EventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336338)

Комментарий исходника

```
Add a subsequent dependency on the component's primary tick function to the specified event
The component will tick after the event
@param	Component			The component to add as a subsequent of the event
@param	EventName			The event to add the dependency to
```

<a id="sym-337678"></a>

## UUAFComponent::RemovePrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 205 · prototype

```
void UUAFComponent::RemovePrerequisite(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336339)

Комментарий исходника

```
Remove a prerequisite tick function dependency from the specified event
@param	InObject			The object that owns the tick function
@param	InTickFunction		The tick function that was depended on
@param	InEventName			The event to remove the dependency from
```

<a id="sym-337679"></a>

## UUAFComponent::RemoveComponentPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 211 · prototype

```
void UUAFComponent::RemoveComponentPrerequisite(UActorComponent * Component,FName EventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336340)

Комментарий исходника

```
Remove a prerequisite on the component's primary tick function from the specified event
@param	Component			The component to remove as a prerequisite
@param	EventName			The event to add the dependency to
```

<a id="sym-337680"></a>

## UUAFComponent::RemoveSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 217 · prototype

```
void UUAFComponent::RemoveSubsequent(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336341)

Комментарий исходника

```
Remove a prerequisite tick function dependency from the specified event
@param	InObject			The object that owns the tick function
@param	InTickFunction		The tick function that was depended on
@param	InEventName			The event to remove the dependency from
```

<a id="sym-337681"></a>

## UUAFComponent::RemoveComponentSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 223 · prototype

```
void UUAFComponent::RemoveComponentSubsequent(UActorComponent * Component,FName EventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336342)

Комментарий исходника

```
Remove a subsequent dependency on the component's primary tick function from the specified event
@param	Component			The component to remove as a subsequent of the event
@param	EventName			The event to add the dependency to
```

<a id="sym-337682"></a>

## UUAFComponent::AddModuleEventPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 230 · prototype

```
void UUAFComponent::AddModuleEventPrerequisite(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336343)

Комментарий исходника

```
Add a prerequisite anim next event dependency to the specified event
@param	InEventName			The event name in this component
@param	InTickFunction		The other component we want a prerequisite on
@param	InEventName			The other component's event name
```

<a id="sym-337683"></a>

## UUAFComponent::AddModuleEventSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 237 · prototype

```
void UUAFComponent::AddModuleEventSubsequent(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336344)

Комментарий исходника

```
Add a subsequent anim next event dependency to the specified event
@param	InEventName			The event name in this component
@param	InTickFunction		The other component we want to add a prerequisite to
@param	InEventName			The other component's event name
```

<a id="sym-337684"></a>

## UUAFComponent::RemoveModuleEventPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 244 · prototype

```
void UUAFComponent::RemoveModuleEventPrerequisite(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336345)

Комментарий исходника

```
Remove a prerequisite anim next event dependency from the specified event
@param	InEventName			The event name in this component
@param	InTickFunction		The other component we want to remove a prerequisite from
@param	InEventName			The other component's event name
```

<a id="sym-337685"></a>

## UUAFComponent::RemoveModuleEventSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 251 · prototype

```
void UUAFComponent::RemoveModuleEventSubsequent(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

[Разбор связанной реализации](symbols-0337.md#sym-336346)

Комментарий исходника

```
Remove a subsequent anim next event dependency from the specified event
@param	InEventName			The event name in this component
@param	InTickFunction		The other component we want to remove a prerequisite to
@param	InEventName			The other component's event name
```

<a id="sym-337686"></a>

## UUAFComponent::GetAssetData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 253 · function

```
TConstStructView<FUAFSystemFactoryAsset> UUAFComponent::GetAssetData() const
```

AST · строки 253–253

```
253 Возвращает AssetData
```

<a id="sym-337687"></a>

## UUAFComponent::SetAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 256 · prototype

```
void UUAFComponent::SetAsset(TInstancedStruct<FUAFSystemFactoryAsset> && AssetData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336348)

Комментарий исходника

```
can only be called when component is not registered
```

<a id="sym-337688"></a>

## UUAFComponent::SetAssetFromObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 259 · prototype

```
void UUAFComponent::SetAssetFromObject(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0337.md#sym-336357)

<a id="sym-337689"></a>

## UUAFComponent::SetAssetInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 260 · prototype

```
void UUAFComponent::SetAssetInternal(TConstStructView<FUAFSystemFactoryAsset> AssetData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336359)

<a id="sym-337690"></a>

## UUAFComponent::SetAssetInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 261 · prototype

```
void UUAFComponent::SetAssetInternal(TInstancedStruct<FUAFSystemFactoryAsset> && AssetData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 664](symbols-0337.md#sym-336348)

<a id="sym-337691"></a>

## UUAFComponent::RegisterSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 263 · prototype

```
void UUAFComponent::RegisterSystem()
```

[Разбор связанной реализации](symbols-0337.md#sym-336360)

<a id="sym-337692"></a>

## UUAFComponent::UnregisterSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 264 · prototype

```
void UUAFComponent::UnregisterSystem()
```

[Разбор связанной реализации](symbols-0337.md#sym-336361)

<a id="sym-337693"></a>

## UUAFComponent::IsModuleValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 266 · prototype

```
bool UUAFComponent::IsModuleValid()
```

[Разбор связанной реализации](symbols-0337.md#sym-336362)

<a id="sym-337694"></a>

## UUAFComponent::DECLARE_FUNCTION

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 268 · prototype

```
UUAFComponent::DECLARE_FUNCTION(execBlueprintSetVariable)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-337695"></a>

## UUAFComponent::DECLARE_FUNCTION

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 269 · prototype

```
UUAFComponent::DECLARE_FUNCTION(execBlueprintSetVariableReference)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-337696"></a>

## UUAFComponent::DECLARE_FUNCTION

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 270 · prototype

```
UUAFComponent::DECLARE_FUNCTION(execBlueprintGetVariableReference)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-337697"></a>

## UUAFComponent::SetVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 273 · prototype

```
EPropertyBagResult UUAFComponent::SetVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

[Разбор связанной реализации](symbols-0337.md#sym-336324)

Комментарий исходника

```
Sets the value of the specified variable
```

<a id="sym-337698"></a>

## UUAFComponent::GetVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 276 · prototype

```
EPropertyBagResult UUAFComponent::GetVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> OutNewValue)
```

[Разбор связанной реализации](symbols-0337.md#sym-336325)

Комментарий исходника

```
Gets the value of the specified variable, expects OutNewValue to be correctly sized
```

<a id="sym-337699"></a>

## UUAFComponent::WriteVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 279 · prototype

```
EPropertyBagResult UUAFComponent::WriteVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336327)

Комментарий исходника

```
Accesses value of the specified variable for writing
```

<a id="sym-337700"></a>

## UUAFComponent::ReadVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 282 · prototype

```
EPropertyBagResult UUAFComponent::ReadVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336328)

Комментарий исходника

```
Accesses value of the specified variable for reading
```

<a id="sym-337701"></a>

## UUAFComponent::DetermineSkeletalMeshComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 285 · prototype

```
USkeletalMeshComponent * UUAFComponent::DetermineSkeletalMeshComponent() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336368)

Комментарий исходника

```
Determine what skeletal mesh component to write to
```

<a id="sym-337702"></a>

## UUAFComponent::SetupInputOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 288 · prototype

```
void UUAFComponent::SetupInputOutput()
```

[Разбор связанной реализации](symbols-0337.md#sym-336363)

Комментарий исходника

```
Called on registration, sets up IO
```

<a id="sym-337703"></a>

## UUAFComponent::AllocateSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 291 · prototype

```
void UUAFComponent::AllocateSystem()
```

[Разбор связанной реализации](symbols-0337.md#sym-336308)

Комментарий исходника

```
Called on registration, or lazily on dependent registration, as component registration order is not guaranteed
```

<a id="sym-337704"></a>

## UUAFComponent::SetupCharacterMovementDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 295 · prototype

```
void UUAFComponent::SetupCharacterMovementDependency()
```

[Разбор связанной реализации](symbols-0337.md#sym-336369)

Комментарий исходника

```
If applicable, sets up a tick order dependency between this UAF System and the Character Movement Component
Only set up for characters and if this component targets the character mesh and bSetupCharacterMovementDependency is set
```

<a id="sym-337705"></a>

## UUAFComponent::ReleaseCharacterMovementDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Component/AnimNextComponent.h, строка 297 · prototype

```
void UUAFComponent::ReleaseCharacterMovementDependency()
```

[Разбор связанной реализации](symbols-0337.md#sym-336370)

Комментарий исходника

```
Removes the tick dependency between the system this component runs and the character movement component, if it was previously set
```

<a id="sym-337706"></a>

## UE::UAF::FConstExprUID::FConstExprUID

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 25 · function

```
UE::UAF::FConstExprUID::FConstExprUID()
```

AST · строки 25–31

```
26 Инициализирует — : UID(INVALID_UID) #if !UE_BUILD_SHIPPING , DebugName(TEXT("<Invalid ConstExprUID UID>"))
30 Пустое тело функции.
```

<a id="sym-337707"></a>

## UE::UAF::FConstExprUID::FConstExprUID

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 34 · function

```
UE::UAF::FConstExprUID::FConstExprUID(FFConstExprUIDRaw InUID,const TCHAR * InDebugName=TEXT ("<Unknown ConstExprUID Name>"))
```

AST · строки 34–40

```
35 Инициализирует — : UID(InUID) #if !UE_BUILD_SHIPPING , DebugName(InDebugName)
39 Пустое тело функции.
```

<a id="sym-337708"></a>

## UE::UAF::FConstExprUID::MakeFromString

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 43 · function

```
FConstExprUID UE::UAF::FConstExprUID::MakeFromString(const TCHAR * InName)
```

AST · строки 43–46

```
45 Возвращает FConstExprUID(UE::HashStringFNV1a32(MakeStringView(InName)), InName)
```

<a id="sym-337709"></a>

## UE::UAF::FConstExprUID::GetDebugName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 50 · function

```
const TCHAR * UE::UAF::FConstExprUID::GetDebugName() const
```

AST · строки 50–50

```
50 Возвращает DebugName
```

<a id="sym-337710"></a>

## UE::UAF::FConstExprUID::GetUID

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 54 · function

```
FFConstExprUIDRaw UE::UAF::FConstExprUID::GetUID() const
```

AST · строки 54–54

```
54 Возвращает UID
```

<a id="sym-337711"></a>

## UE::UAF::FConstExprUID::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 57 · function

```
bool UE::UAF::FConstExprUID::IsValid() const
```

Результат определяет оператор != для левого операнда UID и правого операнда INVALID_UID.

AST · строки 57–57

```
57 Возвращает UID != INVALID_UID
```

<a id="sym-337712"></a>

## UE::UAF::GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 60 · function

```
uint32 UE::UAF::GetTypeHash(FConstExprUID InUID)
```

AST · строки 60–64

```
63 Возвращает InUID.UID
```

<a id="sym-337713"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 77 · function

```
bool UE::UAF::operator ==(FConstExprUID LHS,FConstExprUID RHS)
```

AST · строки 77–77

```
77 Возвращает LHS.GetUID() == RHS.GetUID()
```

<a id="sym-337714"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 78 · function

```
bool UE::UAF::operator !=(FConstExprUID LHS,FConstExprUID RHS)
```

AST · строки 78–78

```
78 Возвращает LHS.GetUID() != RHS.GetUID()
```

<a id="sym-337715"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 79 · function

```
bool UE::UAF::operator ==(FConstExprUID LHS,FFConstExprUIDRaw RHS)
```

AST · строки 79–79

```
79 Возвращает LHS.GetUID() == RHS
```

<a id="sym-337716"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 80 · function

```
bool UE::UAF::operator !=(FConstExprUID LHS,FFConstExprUIDRaw RHS)
```

AST · строки 80–80

```
80 Возвращает LHS.GetUID() != RHS
```

<a id="sym-337717"></a>

## UE::UAF::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 81 · function

```
bool UE::UAF::operator ==(FFConstExprUIDRaw LHS,FConstExprUID RHS)
```

AST · строки 81–81

```
81 Возвращает LHS == RHS.GetUID()
```

<a id="sym-337718"></a>

## UE::UAF::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 82 · function

```
bool UE::UAF::operator !=(FFConstExprUIDRaw LHS,FConstExprUID RHS)
```

AST · строки 82–82

```
82 Возвращает LHS != RHS.GetUID()
```

<a id="sym-337719"></a>

## UE::UAF::operator <

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ConstExprUID.h, строка 85 · function

```
bool UE::UAF::operator <(FConstExprUID LHS,FConstExprUID RHS)
```

AST · строки 85–85

```
85 Возвращает LHS.GetUID() < RHS.GetUID()
```

<a id="sym-337720"></a>

## UE::UAF::FDataRegistry::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 31 · prototype

```
UE_API FDataRegistry * UE::UAF::FDataRegistry::Get()
```

[Разбор связанной реализации](symbols-0337.md#sym-336377)

Комментарий исходника

```
Access the global registry
```

<a id="sym-337721"></a>

## UE::UAF::FDataRegistry::RegisterReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 39 · prototype

```
UE_API FDataHandle UE::UAF::FDataRegistry::RegisterReferencePose(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0337.md#sym-336381)

Комментарий исходника

```
Generates and registers a reference pose for the SkeletalMesh asset of the SkeletalMeshComponent
and modifies it with the additional required bones
or the visibility state of the bones of the SkeletalMeshComponent
```

<a id="sym-337722"></a>

## UE::UAF::FDataRegistry::GetOrGenerateReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 42 · prototype

```
UE_API FDataHandle UE::UAF::FDataRegistry::GetOrGenerateReferencePose(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0337.md#sym-336384)

Комментарий исходника

```
Returns a ref counted handle to the refence pose of the given skeletal mesh component
```

<a id="sym-337723"></a>

## UE::UAF::FDataRegistry::RemoveReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 45 · prototype

```
UE_API void UE::UAF::FDataRegistry::RemoveReferencePose(USkeletalMeshComponent * SkeletalMeshComponent)
```

[Разбор связанной реализации](symbols-0337.md#sym-336386)

Комментарий исходника

```
Removes a previously registered reference pose for the given SkeletalMeshComponent
```

<a id="sym-337724"></a>

## UE::UAF::FDataRegistry::RegisterReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 48 · prototype

```
UE_API FDataHandle UE::UAF::FDataRegistry::RegisterReferencePose(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336382)

Комментарий исходника

```
Generates and registers a reference pose for a SkeletalMesh asset
```

<a id="sym-337725"></a>

## UE::UAF::FDataRegistry::GetOrGenerateReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 51 · prototype

```
UE_API FDataHandle UE::UAF::FDataRegistry::GetOrGenerateReferencePose(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336385)

Комментарий исходника

```
Returns a ref counted handle to the reference pose of the given skeletal mesh
```

<a id="sym-337726"></a>

## UE::UAF::FDataRegistry::RemoveReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 54 · prototype

```
UE_API void UE::UAF::FDataRegistry::RemoveReferencePose(USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336387)

Комментарий исходника

```
Removes a previously registered reference pose for the given SkeletalMesh
```

<a id="sym-337727"></a>

## UE::UAF::FDataRegistry::RegisterData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 60 · prototype

```
UE_API void UE::UAF::FDataRegistry::RegisterData(const FName & Id,const FDataHandle & AnimationDataHandle)
```

[Разбор связанной реализации](symbols-0337.md#sym-336388)

Комментарий исходника

```
Registers an anim data handle with arbitrary data using an FName
Note that AnimDataHandles are refcounted, so this makes them permanent until unregistered
```

<a id="sym-337728"></a>

## UE::UAF::FDataRegistry::UnregisterData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 63 · prototype

```
UE_API void UE::UAF::FDataRegistry::UnregisterData(const FName & Id)
```

[Разбор связанной реализации](symbols-0337.md#sym-336389)

Комментарий исходника

```
Unregisters a previously registered anim data handle
```

<a id="sym-337729"></a>

## UE::UAF::FDataRegistry::GetRegisteredData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 67 · prototype

```
UE_API FDataHandle UE::UAF::FDataRegistry::GetRegisteredData(const FName & Id) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336390)

Комментарий исходника

```
Obtains the data hanle for the passed Id, if it exists.
If there is no anim data handle registered, the handle IsValid will be false
```

<a id="sym-337730"></a>

## UE::UAF::FDataRegistry::RegisterDataType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 75 · function

```
void UE::UAF::FDataRegistry::RegisterDataType(int32 AllocationBlockSize)
```

AST · строки 75–78

```
77 Вызывает RegisterDataType_Impl<DataType>(AllocationBlockSize)
```

<a id="sym-337731"></a>

## UE::UAF::FDataRegistry::PreAllocateMemory

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 86 · function

```
FDataHandle UE::UAF::FDataRegistry::PreAllocateMemory(const int32 NumElements)
```

AST · строки 86–126

```
88 Объявляет — FAnimNextParamType ParamType = FAnimNextParamType::GetType<DataType>();
90 Объявляет — bool bIsTypeDefValid = false;
91 Объявляет — FDataTypeDef TypeDef;
93 Объявляет — FRWScopeLock Lock(DataTypeDefsLock, SLT_ReadOnly);
94 Если (const FDataTypeDef* TypeDefPtr = DataTypeDefs.Find(ParamType))
96   Записывает в bIsTypeDefValid значение true
97   Записывает в TypeDef значение *TypeDefPtr
101 Если (!bIsTypeDefValid)
103   Записывает в TypeDef значение RegisterDataType_Impl<DataType>(DEFAULT_BLOCK_SIZE)
107 Если (ensure(TypeDef.ParamType.IsValid()))
109   Объявляет — const int32 ElementSize = TypeDef.ElementSize;
110   Объявляет — const int32 ElementAlign = TypeDef.ElementAlign;
111   Объявляет — const int32 AlignedSize = Align(ElementSize, ElementAlign);
113   Объявляет — const int32 BufferSize = NumElements * AlignedSize;
115   Объявляет — uint8* Memory = (uint8*)FMemory::Malloc(BufferSize, TypeDef.ElementAlign);
117   Объявляет — Private::FAllocatedBlock* AllocatedBlock = new Private::FAllocatedBlock(Memory, NumElements, ParamType);
118   Вызывает AllocatedBlock->AddRef()
120   Объявляет — FRWScopeLock Lock(AllocatedBlocksLock, SLT_Write);
121   Вызывает AllocatedBlocks.Add(AllocatedBlock)
122   Возвращает FDataHandle(AllocatedBlock)
125 Возвращает FDataHandle()
```

<a id="sym-337732"></a>

## UE::UAF::FDataRegistry::AllocateData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 132 · function

```
FDataHandle UE::UAF::FDataRegistry::AllocateData(const int32 NumElements,ArgTypes &&...Args)
```

AST · строки 132–144

```
134 Объявляет — FDataHandle Handle = PreAllocateMemory<DataType>(NumElements);
136 Объявляет — DataType* RetVal = Handle.GetPtr<DataType>();
137 Цикл — for (int i = 0; i < NumElements; i++)
140   Операция — new ((uint8*)&RetVal[i]) DataType(Forward<ArgTypes>(Args)...)
143 Возвращает Handle
```

<a id="sym-337733"></a>

## UE::UAF::FDataRegistry::FReferencePoseData::FReferencePoseData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 163 · prototype

```
UE::UAF::FDataRegistry::FReferencePoseData::FReferencePoseData()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337734"></a>

## UE::UAF::FDataRegistry::FReferencePoseData::FReferencePoseData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 165 · function

```
UE::UAF::FDataRegistry::FReferencePoseData::FReferencePoseData(const FDataHandle & InAnimationDataHandle,const FDelegateHandle & InDelegateHandle)
```

AST · строки 165–169

```
166 Инициализирует — : AnimationDataHandle(InAnimationDataHandle) , DelegateHandle(InDelegateHandle)
168 Пустое тело функции.
```

<a id="sym-337735"></a>

## UE::UAF::FDataRegistry::FReferencePoseData::FReferencePoseData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 171 · function

```
UE::UAF::FDataRegistry::FReferencePoseData::FReferencePoseData(FDataHandle && InAnimationDataHandle,FDelegateHandle && InDelegateHandle)
```

AST · строки 171–175

```
172 Инициализирует — : AnimationDataHandle(MoveTemp(InAnimationDataHandle)) , DelegateHandle(MoveTemp(InDelegateHandle))
174 Пустое тело функции.
```

<a id="sym-337736"></a>

## UE::UAF::FDataRegistry::RegisterDataType_Impl

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 214 · function

```
FDataTypeDef UE::UAF::FDataRegistry::RegisterDataType_Impl(int32 AllocationBlockSize)
```

AST · строки 214–240

```
216 Объявляет — FAnimNextParamType ParamType = FAnimNextParamType::GetType<DataType>();
217 Вызывает check(ParamType.IsValid())
219 Объявляет — const int32 ElementSize = ParamType.GetSize();
220 Объявляет — const int32 ElementAlign = ParamType.GetAlignment();
223 Объявляет — DestroyFnSignature DestroyFn = [](uint8* TargetBuffer, int32 NumElem)->void { const DataType* Ptr = (DataType*)TargetBuffer; for (int i = 0; i < NumElem; i++) { Ptr[i].~DataType(); } };
233 Объявляет — FRWScopeLock WriteLock(DataTypeDefsLock, SLT_Write);
235 Объявляет — FDataTypeDef* AddedDef = &DataTypeDefs.FindOrAdd(ParamType, { ParamType, DestroyFn, ElementSize, ElementAlign, AllocationBlockSize });
236 Вызывает check(AddedDef->ParamType == ParamType)
238 Возвращает *AddedDef
```

<a id="sym-337737"></a>

## UE::UAF::FDataRegistry::RegisterDataType_Impl::__anonf836ed2b0102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 224 · function

```
void UE::UAF::FDataRegistry::RegisterDataType_Impl::__anonf836ed2b0102(uint8* TargetBuffer, int32 NumElem)
```

Лямбда AST · строки 224–230

```
223 Захват лямбды — []
225 Объявляет — const DataType* Ptr = (DataType*)TargetBuffer;
226 Цикл — for (int i = 0; i < NumElem; i++)
228   Вызывает Ptr[i].~DataType()
```

<a id="sym-337738"></a>

## UE::UAF::FDataRegistry::OnLODRequiredBonesUpdate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 242 · prototype

```
UE_API void UE::UAF::FDataRegistry::OnLODRequiredBonesUpdate(USkeletalMeshComponent * SkeletalMeshComponent,int32 LODLevel,const TArray<FBoneIndexType> & LODRequiredBones)
```

[Разбор связанной реализации](symbols-0337.md#sym-336383)

<a id="sym-337739"></a>

## UE::UAF::FDataRegistry::FreeAllocatedBlock

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 244 · prototype

```
UE_API void UE::UAF::FDataRegistry::FreeAllocatedBlock(Private::FAllocatedBlock * AllocatedBlock)
```

[Разбор связанной реализации](symbols-0337.md#sym-336391)

<a id="sym-337740"></a>

## UE::UAF::FDataRegistry::ReleaseReferencePoseData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 246 · prototype

```
UE_API void UE::UAF::FDataRegistry::ReleaseReferencePoseData()
```

[Разбор связанной реализации](symbols-0337.md#sym-336392)

<a id="sym-337741"></a>

## UE::UAF::FDataRegistry::GCCleanupTicker

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 248 · prototype

```
bool UE::UAF::FDataRegistry::GCCleanupTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336379)

<a id="sym-337742"></a>

## UE::UAF::FDataRegistry::RunGCCleanup

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 249 · prototype

```
bool UE::UAF::FDataRegistry::RunGCCleanup(double TimeBudget)
```

[Разбор связанной реализации](symbols-0337.md#sym-336380)

<a id="sym-337743"></a>

## UE::UAF::FDataRegistry::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 257 · prototype

```
UE_API void UE::UAF::FDataRegistry::Init()
```

[Разбор связанной реализации](symbols-0337.md#sym-336374)

Комментарий исходника

```
Initialize the global registry
```

<a id="sym-337744"></a>

## UE::UAF::FDataRegistry::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 260 · prototype

```
UE_API void UE::UAF::FDataRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336375)

Комментарий исходника

```
Shutdown the global registry
```

<a id="sym-337745"></a>

## UE::UAF::FDataRegistry::OnPreExit

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 263 · prototype

```
void UE::UAF::FDataRegistry::OnPreExit()
```

[Разбор связанной реализации](symbols-0337.md#sym-336376)

Комментарий исходника

```
Called before engine shutdown to clear internal state while UObjects are still valid
```

<a id="sym-337746"></a>

## UE::UAF::FDataRegistry::HandlePostGarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistry.h, строка 269 · prototype

```
UE_API void UE::UAF::FDataRegistry::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-0337.md#sym-336378)

<a id="sym-337747"></a>

## UE::UAF::Private::FAllocatedBlock::FAllocatedBlock

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 27 · function

```
UE::UAF::Private::FAllocatedBlock::FAllocatedBlock(void * InMemory,int32 InNumElem,FAnimNextParamType InType)
```

AST · строки 27–32

```
28 Инициализирует — : Memory(InMemory) , NumElem(InNumElem) , Type(InType)
31 Пустое тело функции.
```

<a id="sym-337748"></a>

## UE::UAF::Private::FAllocatedBlock::AddRef

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 34 · function

```
uint32 UE::UAF::Private::FAllocatedBlock::AddRef() const
```

AST · строки 34–37

```
36 Возвращает uint32(FPlatformAtomics::InterlockedIncrement(&NumRefs))
```

<a id="sym-337749"></a>

## UE::UAF::Private::FAllocatedBlock::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 39 · function

```
uint32 UE::UAF::Private::FAllocatedBlock::Release() const
```

AST · строки 39–47

```
41 Вызывает check(NumRefs > 0)
43 Объявляет — const int32 Refs = FPlatformAtomics::InterlockedDecrement(&NumRefs);
44 Вызывает check(Refs >= 0)
46 Возвращает uint32(Refs)
```

<a id="sym-337750"></a>

## UE::UAF::Private::FAllocatedBlock::GetRefCount

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 49 · function

```
uint32 UE::UAF::Private::FAllocatedBlock::GetRefCount() const
```

Возвращает результат uint32 с аргументами NumRefs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает uint32(NumRefs)
```

<a id="sym-337751"></a>

## UE::UAF::Private::FAllocatedBlock::FAllocatedBlock

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 55 · prototype

```
UE::UAF::Private::FAllocatedBlock::FAllocatedBlock()
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-337752"></a>

## UE::UAF::Private::FAllocatedBlock::FAllocatedBlock

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 56 · prototype

```
UE::UAF::Private::FAllocatedBlock::FAllocatedBlock(const FAllocatedBlock & Other)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-337753"></a>

## UE::UAF::Private::FAllocatedBlock::FAllocatedBlock

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 57 · prototype

```
UE::UAF::Private::FAllocatedBlock::FAllocatedBlock(FAllocatedBlock && Other)
```

Явное объявление · строки 57–57

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-337754"></a>

## UE::UAF::FDataHandle::FDataHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 64 · prototype

```
UE::UAF::FDataHandle::FDataHandle()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337755"></a>

## UE::UAF::FDataHandle::FDataHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 66 · function

```
UE::UAF::FDataHandle::FDataHandle(Private::FAllocatedBlock * InAllocatedBlock)
```

AST · строки 66–69

```
67 Инициализирует — : AllocatedBlock(InAllocatedBlock)
68 Пустое тело функции.
```

<a id="sym-337756"></a>

## UE::UAF::FDataHandle::~FDataHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 71 · prototype

```
UE_API UE::UAF::FDataHandle::~FDataHandle()
```

[Разбор связанной реализации](symbols-0337.md#sym-336393)

<a id="sym-337757"></a>

## UE::UAF::FDataHandle::FDataHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 73 · function

```
UE::UAF::FDataHandle::FDataHandle(const FDataHandle & Other)
```

AST · строки 73–81

```
74 Инициализирует — : AllocatedBlock(Other.AllocatedBlock)
76 Если (AllocatedBlock != nullptr)
78   Объявляет — const int32 CurrentCount = AllocatedBlock->AddRef();
79   Вызывает check(CurrentCount > 1)
```

<a id="sym-337758"></a>

## UE::UAF::FDataHandle::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 83 · function

```
FDataHandle & UE::UAF::FDataHandle::operator =(const FDataHandle & Other)
```

Границы Ctags · строки 83–89

```
85 Объявляет — FDataHandle Tmp(Other);
87 Вызывает Swap(*this, Tmp)
88 Возвращает *this
```

<a id="sym-337759"></a>

## UE::UAF::FDataHandle::FDataHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 91 · function

```
UE::UAF::FDataHandle::FDataHandle(FDataHandle && Other)
```

AST · строки 91–95

```
92 Инициализирует — : FDataHandle()
94 Вызывает Swap(*this, Other)
```

<a id="sym-337760"></a>

## UE::UAF::FDataHandle::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 97 · function

```
FDataHandle & UE::UAF::FDataHandle::operator =(FDataHandle && Other)
```

Границы Ctags · строки 97–101

```
99 Вызывает Swap(*this, Other)
100 Возвращает *this
```

<a id="sym-337761"></a>

## UE::UAF::FDataHandle::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 103 · function

```
bool UE::UAF::FDataHandle::IsValid() const
```

Результат определяет оператор != для левого операнда AllocatedBlock и правого операнда nullptr.

AST · строки 103–106

```
105 Возвращает AllocatedBlock != nullptr
```

<a id="sym-337762"></a>

## UE::UAF::FDataHandle::AsArrayView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 109 · function

```
TArrayView<DataType> UE::UAF::FDataHandle::AsArrayView()
```

AST · строки 109–113

```
111 Вызывает check(IsValid())
112 Возвращает TArrayView<DataType>((DataType*)AllocatedBlock->Memory, AllocatedBlock->NumElem)
```

<a id="sym-337763"></a>

## UE::UAF::FDataHandle::AsArrayView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 116 · function

```
TArrayView<DataType> UE::UAF::FDataHandle::AsArrayView() const
```

AST · строки 116–120

```
118 Вызывает check(IsValid())
119 Возвращает TArrayView<DataType>(AllocatedBlock->Memory, AllocatedBlock->NumElem)
```

<a id="sym-337764"></a>

## UE::UAF::FDataHandle::GetPtr

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 123 · function

```
DataType * UE::UAF::FDataHandle::GetPtr()
```

AST · строки 123–129

```
125 Вызывает check(IsValid())
126 Объявляет — DataType* Data = static_cast<DataType*>(AllocatedBlock->Memory);
127 Вызывает check(Data != nullptr)
128 Возвращает Data
```

<a id="sym-337765"></a>

## UE::UAF::FDataHandle::GetPtr

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 132 · function

```
const DataType * UE::UAF::FDataHandle::GetPtr() const
```

AST · строки 132–137

```
134 Вызывает check(IsValid())
135 Объявляет — const DataType* Data = static_cast<const DataType*>(AllocatedBlock->Memory);
136 Возвращает Data
```

<a id="sym-337766"></a>

## UE::UAF::FDataHandle::GetRef

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 140 · function

```
DataType & UE::UAF::FDataHandle::GetRef()
```

Границы Ctags · строки 140–146

```
142 Вызывает check(IsValid())
143 Объявляет — DataType* Data = static_cast<DataType*>(AllocatedBlock->Memory);
144 Вызывает check(Data != nullptr)
145 Возвращает *Data
```

<a id="sym-337767"></a>

## UE::UAF::FDataHandle::GetRef

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 149 · function

```
const DataType & UE::UAF::FDataHandle::GetRef() const
```

Границы Ctags · строки 149–155

```
151 Вызывает check(IsValid())
152 Объявляет — const DataType* Data = static_cast<const DataType*>(AllocatedBlock->Memory);
153 Вызывает check(Data != nullptr)
154 Возвращает *Data
```

<a id="sym-337768"></a>

## UE::UAF::FDataHandle::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/DataRegistryTypes.h, строка 157 · function

```
FAnimNextParamType UE::UAF::FDataHandle::GetType() const
```

AST · строки 157–160

```
159 Возвращает AllocatedBlock != nullptr ? AllocatedBlock->Type : FAnimNextParamType()
```

<a id="sym-337769"></a>

## UE::UAF::FSystemFactory::BuildSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 33 · prototype

```
UE_API const UUAFSystem * UE::UAF::FSystemFactory::BuildSystem(const ISystemBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-0337.md#sym-336397)

Комментарий исходника

```
Make a system from the specified recipe
```

<a id="sym-337770"></a>

## UE::UAF::FSystemFactory::GetDefaultParamsForAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 37 · prototype

```
UE_API FUAFSystemFactoryParams UE::UAF::FSystemFactory::GetDefaultParamsForAsset(TConstStructView<FUAFSystemFactoryAsset> Asset)
```

[Разбор связанной реализации](symbols-0337.md#sym-336400)

Комментарий исходника

```
Get default params used to build & initialize a system according to registered object class, copying InObject via the registered initializer
Effective equivalent of GetDefaultParamsForClass and InitializeDefaultParamsForObject.
```

<a id="sym-337771"></a>

## UE::UAF::FSystemFactory::RegisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 45 · prototype

```
UE_API void UE::UAF::FSystemFactory::RegisterAsset(const TSubScriptStructOf<FUAFSystemFactoryAsset> & AssetStructType,FUAFSystemFactoryParams && InParams,FParamsInitializer && InInitializer)
```

[Разбор связанной реализации](symbols-0337.md#sym-336401)

<a id="sym-337772"></a>

## UE::UAF::FSystemFactory::RegisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 48 · function

```
void UE::UAF::FSystemFactory::RegisterAsset(FUAFSystemFactoryParams && InParams,TParamsInitializer<TAssetData> && InInitializer=nullptr)
```

AST · строки 48–61

```
50 Если (InInitializer)
52   Вызывает RegisterAsset(TAssetData::StaticStruct(), MoveTemp(InParams), [Initializer = MoveTemp(InInitializer)](const TConstStructView<FUAFSystemFactoryAsset>& AssetData, FUAFSystemFactoryParams& InOutParams) { Initializer(*AssetData.GetPtr<TAssetData>(), InOutParams); })
57 Иначе
59   Вызывает RegisterAsset(TAssetData::StaticStruct(), MoveTemp(InParams), nullptr)
```

<a id="sym-337773"></a>

## UE::UAF::FSystemFactory::RegisterAsset::__anon1f32a25c0102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 53 · function

```
UE::UAF::FSystemFactory::RegisterAsset::__anon1f32a25c0102(const TConstStructView<FUAFSystemFactoryAsset>& AssetData, FUAFSystemFactoryParams& InOutParams)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [Initializer = MoveTemp(InInitializer)]
54 Вызывает Initializer(*AssetData.GetPtr<TAssetData>(), InOutParams)
```

<a id="sym-337774"></a>

## UE::UAF::FSystemFactory::GetRegisteredAssetDataTypes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 64 · prototype

```
UE_API TConstArrayView<TSubScriptStructOf<FUAFSystemFactoryAsset>> UE::UAF::FSystemFactory::GetRegisteredAssetDataTypes()
```

[Разбор связанной реализации](symbols-0337.md#sym-336402)

Комментарий исходника

```
Get all registered classes used to generate factory systems
```

<a id="sym-337775"></a>

## UE::UAF::FSystemFactory::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 70 · prototype

```
UE_API void UE::UAF::FSystemFactory::Init()
```

[Разбор связанной реализации](symbols-0337.md#sym-336403)

Комментарий исходника

```
Called on module init
```

<a id="sym-337776"></a>

## UE::UAF::FSystemFactory::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 73 · prototype

```
UE_API void UE::UAF::FSystemFactory::Destroy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336404)

Комментарий исходника

```
Called on module shutdown to unload everything
```

<a id="sym-337777"></a>

## UE::UAF::FSystemFactory::OnPreExit

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/SystemFactory.h, строка 76 · prototype

```
void UE::UAF::FSystemFactory::OnPreExit()
```

[Разбор связанной реализации](symbols-0337.md#sym-336405)

Комментарий исходника

```
Called before engine shutdown to clear internal state while UObjects are still valid
```

<a id="sym-337778"></a>

## FUAFSimpleSystemBuilder::AddVariablesInstancedStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 28 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddVariablesInstancedStruct(FInstancedStruct && InInstancedStruct)
```

[Разбор связанной реализации](symbols-0337.md#sym-336418)

Комментарий исходника

```
Add a variables struct to this builder
```

<a id="sym-337779"></a>

## FUAFSimpleSystemBuilder::AddVariablesStructView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 29 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddVariablesStructView(FConstStructView InStructView)
```

[Разбор связанной реализации](symbols-0337.md#sym-336420)

<a id="sym-337780"></a>

## FUAFSimpleSystemBuilder::AddVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 32 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddVariablesStruct(const TObjectPtr<const UScriptStruct> & InScriptStruct)
```

[Разбор связанной реализации](symbols-0337.md#sym-336422)

Комментарий исходника

```
Add a struct by type, initializing to default
```

<a id="sym-337781"></a>

## FUAFSimpleSystemBuilder::AddVariablesRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 34 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddVariablesRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & RigVMAssetInterface)
```

[Разбор связанной реализации](symbols-0337.md#sym-336424)

<a id="sym-337782"></a>

## FUAFSimpleSystemBuilder::AddVariablesAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 35 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddVariablesAsset(const TObjectPtr<const UUAFRigVMAsset> & UAFAsset)
```

[Разбор связанной реализации](symbols-0337.md#sym-336425)

<a id="sym-337783"></a>

## FUAFSimpleSystemBuilder::AddComponentInstancedStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 38 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddComponentInstancedStruct(TInstancedStruct<FUAFAssetInstanceComponent> && InInstancedStruct)
```

[Разбор связанной реализации](symbols-0337.md#sym-336414)

Комментарий исходника

```
Add a component struct to this builder
```

<a id="sym-337784"></a>

## FUAFSimpleSystemBuilder::AddComponentStructView

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 39 · prototype

```
UE_API void FUAFSimpleSystemBuilder::AddComponentStructView(TConstStructView<FUAFAssetInstanceComponent> InStructView)
```

[Разбор связанной реализации](symbols-0337.md#sym-336416)

<a id="sym-337785"></a>

## FUAFSimpleSystemBuilder::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 42 · function

```
bool FUAFSimpleSystemBuilder::IsValid() const
```

AST · строки 42–45

```
44 Возвращает ComponentStructs.Num() > 0
```

<a id="sym-337786"></a>

## FUAFSimpleSystemBuilder::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 48 · function

```
void FUAFSimpleSystemBuilder::Reset()
```

AST · строки 48–54

```
50 Вызывает ComponentStructs.Empty()
51 Вызывает VariablesStructs.Empty()
52 Вызывает ReferencedVariableRigVMAssets.Empty()
53 Вызывает ReferencedVariableAssets.Empty()
```

<a id="sym-337787"></a>

## FUAFSimpleSystemBuilder::Build

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 61 · prototype

```
UE_API bool FUAFSimpleSystemBuilder::Build(UE::UAF::FSystemBuilderContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336413)

Комментарий исходника

```
FUAFSystemBuilder interface
```

<a id="sym-337788"></a>

## FUAFSimpleSystemBuilder::RecalculateKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSimpleSystemBuilder.h, строка 62 · prototype

```
UE_API uint64 FUAFSimpleSystemBuilder::RecalculateKey() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336426)

<a id="sym-337789"></a>

## UE::UAF::ISystemBuilder::~ISystemBuilder

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemBuilder.h, строка 23 · prototype

```
UE::UAF::ISystemBuilder::~ISystemBuilder()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337790"></a>

## UE::UAF::ISystemBuilder::Build

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemBuilder.h, строка 34 · function

```
bool UE::UAF::ISystemBuilder::Build(FSystemBuilderContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-337791"></a>

## UE::UAF::ISystemBuilder::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemBuilder.h, строка 37 · prototype

```
UE_API uint64 UE::UAF::ISystemBuilder::GetKey() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336396)

Комментарий исходника

```
Get a uniquely-identifying key that we use to avoid rebuilding systems
```

<a id="sym-337792"></a>

## FUAFSystemBuilder::InvalidateKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemBuilder.h, строка 53 · function

```
void FUAFSystemBuilder::InvalidateKey()
```

Выполняет присваивание CachedKey из UE::UAF::ISystemBuilder::InvalidKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в CachedKey значение UE::UAF::ISystemBuilder::InvalidKey
```

<a id="sym-337793"></a>

## FUAFSystemBuilder::RecalculateKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemBuilder.h, строка 59 · function

```
uint64 FUAFSystemBuilder::RecalculateKey() const
```

AST · строки 59–59

```
59 Возвращает UE::UAF::ISystemBuilder::InvalidKey
```

<a id="sym-337794"></a>

## FUAFSystemBuilder::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemBuilder.h, строка 62 · prototype

```
UE_API uint64 FUAFSystemBuilder::GetKey() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336427)

Комментарий исходника

```
ISystemBuilder interface
```

<a id="sym-337795"></a>

## FUAFSystemFactoryParams::FUAFSystemFactoryParams

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 27 · prototype

```
FUAFSystemFactoryParams::FUAFSystemFactoryParams()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337796"></a>

## FUAFSystemFactoryParams::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 30 · function

```
bool FUAFSystemFactoryParams::IsValid() const
```

Возвращает результат Builder.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Builder.IsValid()
```

<a id="sym-337797"></a>

## FUAFSystemFactoryParams::AccessComponentStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 37 · function

```
bool FUAFSystemFactoryParams::AccessComponentStruct(TFunctionRef<void (StructType &)> InFunction)
```

AST · строки 37–48

```
39 Перебор — for (TInstancedStruct<FUAFAssetInstanceComponent>& StructData : Builder.ComponentStructs)
41   Если (StructData.GetScriptStruct() == TBaseStructure<StructType>::Get())
43     Вызывает InFunction(StructData.GetMutable<StructType>())
44     Возвращает true
47 Возвращает false
```

<a id="sym-337798"></a>

## FUAFSystemFactoryParams::AccessVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 52 · function

```
bool FUAFSystemFactoryParams::AccessVariablesStruct(TFunctionRef<void (StructType &)> InFunction)
```

AST · строки 52–63

```
54 Перебор — for (FInstancedStruct& StructData : Builder.VariablesStructs)
56   Если (StructData.GetScriptStruct() == TBaseStructure<StructType>::Get())
58     Вызывает InFunction(StructData.GetMutable<StructType>())
59     Возвращает true
62 Возвращает false
```

<a id="sym-337799"></a>

## FUAFSystemFactoryParams::AddPublicVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 68 · function

```
void FUAFSystemFactoryParams::AddPublicVariablesStruct()
```

AST · строки 68–72

```
70 Объявляет — FInstancedStruct InstancedStruct(TBaseStructure<StructType>::Get());
71 Вызывает Builder.AddVariablesInstancedStruct(MoveTemp(InstancedStruct))
```

<a id="sym-337800"></a>

## FUAFSystemFactoryParams::AddPublicVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 77 · function

```
TStructView<StructType> FUAFSystemFactoryParams::AddPublicVariablesStruct(const StructType & InStruct)
```

Возвращает результат Builder.AddVariablesStructView с аргументами InStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Builder.AddVariablesStructView(InStruct)
```

<a id="sym-337801"></a>

## FUAFSystemFactoryParams::AddPublicVariablesStructByType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 82 · function

```
void FUAFSystemFactoryParams::AddPublicVariablesStructByType(const TObjectPtr<const UScriptStruct> & InStruct)
```

Передаёт управление Builder.AddVariablesStruct с аргументами InStruct. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает Builder.AddVariablesStruct(InStruct)
```

<a id="sym-337802"></a>

## FUAFSystemFactoryParams::AddPublicVariablesRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 89 · function

```
void FUAFSystemFactoryParams::AddPublicVariablesRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & RigVMAsset)
```

Передаёт управление Builder.AddVariablesRigVMAsset с аргументами RigVMAsset. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Builder.AddVariablesRigVMAsset(RigVMAsset)
```

<a id="sym-337803"></a>

## FUAFSystemFactoryParams::AddPublicVariablesAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 96 · function

```
void FUAFSystemFactoryParams::AddPublicVariablesAsset(const TObjectPtr<const UUAFRigVMAsset> & UAFAsset)
```

Передаёт управление Builder.AddVariablesAsset с аргументами UAFAsset. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Builder.AddVariablesAsset(UAFAsset)
```

<a id="sym-337804"></a>

## FUAFSystemFactoryParams::AddComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 102 · function

```
void FUAFSystemFactoryParams::AddComponent()
```

AST · строки 102–107

```
104 Операция — static_assert(std::is_base_of_v<FUAFAssetInstanceComponent, ComponentType>, "Components must derive from FUAFAssetInstanceComponent");
105 Объявляет — ComponentType Component;
106 Вызывает Builder.AddComponentStructView(TConstStructView<FUAFAssetInstanceComponent>(Component))
```

<a id="sym-337805"></a>

## FUAFSystemFactoryParams::AddComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 110 · function

```
void FUAFSystemFactoryParams::AddComponent(const ComponentType & InStruct)
```

AST · строки 110–114

```
112 Операция — static_assert(std::is_base_of_v<FUAFAssetInstanceComponent, ComponentType>, "Components must derive from FUAFAssetInstanceComponent");
113 Вызывает Builder.AddComponentStructView(InStruct)
```

<a id="sym-337806"></a>

## FUAFSystemFactoryParams::GetBuilder

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 117 · function

```
const UE::UAF::ISystemBuilder & FUAFSystemFactoryParams::GetBuilder() const
```

Границы Ctags · строки 117–120

```
119 Возвращает Builder
```

<a id="sym-337807"></a>

## FUAFSystemFactoryParams::AddInitializeTask

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 123 · function

```
FUAFSystemFactoryParams & FUAFSystemFactoryParams::AddInitializeTask(UE::UAF::FInstanceTask && InTask)
```

Границы Ctags · строки 123–127

```
125 Вызывает InitializeTasks.Add(MoveTemp(InTask))
126 Возвращает *this
```

<a id="sym-337808"></a>

## FUAFSystemFactoryParams::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 130 · prototype

```
UE_API void FUAFSystemFactoryParams::Reset()
```

[Разбор связанной реализации](symbols-0337.md#sym-336430)

Комментарий исходника

```
Clear these parameters back to empty
```

<a id="sym-337809"></a>

## FUAFSystemFactoryParams::InitializeInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Factory/UAFSystemFactoryParams.h, строка 137 · prototype

```
UE_API void FUAFSystemFactoryParams::InitializeInstance(FUAFAssetInstance & InInstance) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336428)

Комментарий исходника

```
Apply these params to the supplied instance.
```

<a id="sym-337810"></a>

## UE::UAF::FGenerationTools::GenerateReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 36 · prototype

```
UE_API bool UE::UAF::FGenerationTools::GenerateReferencePose(const USkeletalMeshComponent * SkeletalMeshComponent,USkeletalMesh * SkeletalMesh,UE::UAF::FReferencePose & OutAnimationReferencePose)
```

Комментарий исходника

```
Generates the reference pose data from a SkeletalMeshComponent and / or Skeletal Mesh asset
If no SkeletalMeshComponent is passed, the reference pose will not exclude invisible bones and will not include shadow shapes required bones
If no SkeletalMesh asset is passed, there will be no generation
```

<a id="sym-337811"></a>

## UE::UAF::FGenerationTools::GenerateRawLODData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 43 · prototype

```
UE_API void UE::UAF::FGenerationTools::GenerateRawLODData(const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const TIndirectArray<FSkeletalMeshLODRenderData> & LODRenderData,TArray<FBoneIndexType> & OutRequiredBones,TArray<FBoneIndexType> & OutFillComponentSpaceTransformsRequiredBones)
```

[Разбор связанной реализации](symbols-0337.md#sym-336440)

Комментарий исходника

```
Generates the full list of bones required by a LOD, based on the SkeletalRetrieve RequiredBones
Compute ExcludedBones versus LOD0 and PreviousLOD
Remove ExcludedBonesFromPrevLOD from BonesInAllLODS
```

<a id="sym-337812"></a>

## UE::UAF::FGenerationTools::GenerateLODData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 53 · prototype

```
UE_API void UE::UAF::FGenerationTools::GenerateLODData(const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh,const int32 StartLOD,const int32 NumLODs,const TIndirectArray<FSkeletalMeshLODRenderData> & LODRenderData,const TArray<FBoneIndexType> & RequiredBones_LOD0,TArray<FGenerationLODData> & GenerationLODData,TArray<FGenerationLODData> & GenerationComponentSpaceLODData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336441)

Комментарий исходника

```
For each LOD > 0:
Retrieve RequiredBones
Compute ExcludedBones versus LOD0 and PreviousLOD
```

<a id="sym-337813"></a>

## UE::UAF::FGenerationTools::CalculateDifferenceFromParentLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 63 · prototype

```
UE_API void UE::UAF::FGenerationTools::CalculateDifferenceFromParentLOD(int32 LODIndex,TArray<FGenerationLODData> & GenerationLODData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336442)

Комментарий исходника

```
Calculate the bone indexes difference from LOD0 for LODIndex
```

<a id="sym-337814"></a>

## UE::UAF::FGenerationTools::FixLODRequiredBones

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 67 · prototype

```
UE_API void UE::UAF::FGenerationTools::FixLODRequiredBones(const int32 NumLODs,const USkeletalMesh * SkeletalMesh,TArray<FGenerationLODData> & GenerationLODData,TArray<FGenerationLODData> & GenerationComponentSpaceLODData)
```

[Разбор связанной реализации](symbols-0337.md#sym-336444)

Комментарий исходника

```
Check the required bones in LOD(N) are required in LOD(N-1)
and add missing bones at LOD(N-1), to enable fast path on malformed LODs
```

<a id="sym-337815"></a>

## UE::UAF::FGenerationTools::CheckExcludedBones

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 74 · prototype

```
UE_API bool UE::UAF::FGenerationTools::CheckExcludedBones(const int32 NumLODs,const TArray<FGenerationLODData> & GenerationLODData,const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336445)

Комментарий исходника

```
For each LOD :
Check the excluded bones in LOD(N) contain all the bones excluded in LOD(N-1)
```

<a id="sym-337816"></a>

## UE::UAF::FGenerationTools::GenerateOrderedBoneList

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 81 · prototype

```
UE_API bool UE::UAF::FGenerationTools::GenerateOrderedBoneList(const USkeletalMesh * SkeletalMesh,TArray<FGenerationLODData> & GenerationLODData,TArray<FBoneIndexType> & OrderedBoneList)
```

[Разбор связанной реализации](symbols-0337.md#sym-336446)

Комментарий исходника

```
For each LOD :
Generates an unified list of bones, in LOD order (if possible)
Returns true if the unified list could be created, false otherwise
```

<a id="sym-337817"></a>

## UE::UAF::FGenerationTools::DifferenceBoneIndexArrays

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 89 · prototype

```
UE_API void UE::UAF::FGenerationTools::DifferenceBoneIndexArrays(const TArray<FBoneIndexType> & A,const TArray<FBoneIndexType> & B,TArray<FBoneIndexType> & Output)
```

[Разбор связанной реализации](symbols-0337.md#sym-336447)

Комментарий исходника

```
Utility for taking two arrays of bone indices, which must be strictly increasing, and finding the A - B.
That is - any items left in A, after removing B.
```

<a id="sym-337818"></a>

## UE::UAF::FGenerationTools::CheckSkeletalAllMeshSocketsAlwaysAnimate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 93 · prototype

```
UE_API bool UE::UAF::FGenerationTools::CheckSkeletalAllMeshSocketsAlwaysAnimate(const USkeletalMesh * SkeletalMesh)
```

[Разбор связанной реализации](symbols-0337.md#sym-336448)

Комментарий исходника

```
Checks if all sockets of a skeletal mesh are set to always animate, as it is a requirement for generating a single reference pose,
where the local space pose and the component space pose use the same bone indexes
```

<a id="sym-337819"></a>

## UE::UAF::FGenerationTools::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 98 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapPose(const FPoseContext & SourcePose,FLODPose & TargetPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336449)

Комментарий исходника

```
Converts AnimBP pose to AnimNext Pose
This function expects both poses to have the same LOD (number of bones and indexes)
The target pose should be assigned to the correct reference pose prior to this call
```

<a id="sym-337820"></a>

## UE::UAF::FGenerationTools::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 103 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapPose(const FLODPose & SourcePose,FPoseContext & TargetPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336450)

Комментарий исходника

```
Converts AnimNext pose to AnimBP Pose
This function expects both poses to have the same LOD (number of bones and indexes)
The target pose should be assigned to the correct reference pose prior to this call
```

<a id="sym-337821"></a>

## UE::UAF::FGenerationTools::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 110 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapPose(const FLODPose & SourcePose,TArrayView<FTransform> TargetTransforms)
```

[Разбор связанной реализации](symbols-0337.md#sym-336451)

Комментарий исходника

```
Converts AnimNext pose to local space transform array
This function expects the output pose to have the same or a greater number of bones (as it may be being calculated
for a lower LOD)
The target pose should be assigned to the correct reference pose prior to this call, as transforms will not be filled
in by this call if they are not affected by the current LOD.
```

<a id="sym-337822"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 113 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FHeapAttributeContainer & InAttributes,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336452)

Комментарий исходника

```
Converts AnimNext attributes to AnimBP attributes
```

<a id="sym-337823"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 118 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FStackAttributeContainer & InAttributes,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336453)

<a id="sym-337824"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 123 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FMeshAttributeContainer & InAttributes,UE::Anim::FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336454)

<a id="sym-337825"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 129 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FHeapAttributeContainer & InAttributes,FPoseContext & OutPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336456)

Комментарий исходника

```
Converts AnimNext attributes to AnimBP attributes
```

<a id="sym-337826"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 135 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FStackAttributeContainer & InAttributes,FPoseContext & OutPose)
```

[Разбор связанной реализации](symbols-0337.md#sym-336457)

Комментарий исходника

```
Converts AnimNext attributes to AnimBP attributes
```

<a id="sym-337827"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 141 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FPoseContext & OutPose,const FLODPose & LODPose,UE::Anim::FHeapAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336459)

Комментарий исходника

```
Converts AnimBP attributes to AnimNext attributes
```

<a id="sym-337828"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 148 · prototype

```
UE_API void UE::UAF::FGenerationTools::RemapAttributes(const FPoseContext & OutPose,const FLODPose & LODPose,UE::Anim::FStackAttributeContainer & OutAttributes)
```

[Разбор связанной реализации](symbols-0337.md#sym-336460)

Комментарий исходника

```
Converts AnimBP attributes to AnimNext attributes
```

<a id="sym-337829"></a>

## UE::UAF::FGenerationTools::ConvertLocalSpaceToComponentSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Public/GenerationTools.h, строка 155 · prototype

```
UE_API void UE::UAF::FGenerationTools::ConvertLocalSpaceToComponentSpace(TConstArrayView<FBoneIndexType> InParentIndices,TConstArrayView<FTransform> InBoneSpaceTransforms,TConstArrayView<FBoneIndexType> InRequiredBoneIndices,TArrayView<FTransform> OutComponentSpaceTransforms)
```

[Разбор связанной реализации](symbols-0337.md#sym-336461)

Комментарий исходника

```
Converts a local space to component space buffer given a number of required bones
```

<a id="sym-337830"></a>

## FAnimNextGraphState::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Graph/AnimNextGraphState.h, строка 16 · function

```
void FAnimNextGraphState::Reset()
```

AST · строки 16–20

```
18 Вызывает State.Reset()
19 Записывает в PublicParameterStartIndex значение INDEX_NONE
```

<a id="sym-337831"></a>

## UE::UAF::ISystemOutputAdapter::~ISystemOutputAdapter

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ISystemOutputAdapter.h, строка 28 · prototype

```
UE::UAF::ISystemOutputAdapter::~ISystemOutputAdapter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337832"></a>

## UE::UAF::ISystemOutputAdapter::FInputData::FInputData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ISystemOutputAdapter.h, строка 33 · function

```
UE::UAF::ISystemOutputAdapter::FInputData::FInputData(TNonNullPtr<USkeletalMesh> InSkeletalMesh,int32 InLOD)
```

AST · строки 33–36

```
34 Инициализирует — : SkeletalMesh(InSkeletalMesh) , LOD(InLOD)
36 Пустое тело функции.
```

<a id="sym-337833"></a>

## UE::UAF::ISystemOutputAdapter::FInputData::FInputData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ISystemOutputAdapter.h, строка 38 · function

```
UE::UAF::ISystemOutputAdapter::FInputData::FInputData(TNonNullPtr<USkeletalMeshComponent> InSkeletalMeshComponent)
```

AST · строки 38–42

```
39 Инициализирует — : SkeletalMesh(InSkeletalMeshComponent->GetSkeletalMeshAsset()) , SkeletalMeshComponent(InSkeletalMeshComponent) , LOD(InSkeletalMeshComponent->GetPredictedLODLevel())
42 Пустое тело функции.
```

<a id="sym-337834"></a>

## UE::UAF::ISystemOutputAdapter::GetInputData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ISystemOutputAdapter.h, строка 60 · prototype

```
FInputData UE::UAF::ISystemOutputAdapter::GetInputData() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-337835"></a>

## UE::UAF::ISystemOutputAdapter::SignalOutputWritten

Plugins/Experimental/UAF/UAF/Source/UAF/Public/ISystemOutputAdapter.h, строка 63 · prototype

```
void UE::UAF::ISystemOutputAdapter::SignalOutputWritten(const UE::UAF::FModuleTaskContext & InContext)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-337836"></a>

## UE::UAF::FInstanceTaskContext::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 37 · function

```
bool UE::UAF::FInstanceTaskContext::AccessVariable(const FAnimNextVariableReference & InVariable,TFunctionRef<void (ValueType &)> InFunction) const
```

AST · строки 37–43

```
39 Возвращает AccessVariableInternal(InVariable, FAnimNextParamType::GetType<ValueType>(), [&InFunction](TArrayView<uint8> InArrayView) { InFunction(*reinterpret_cast<ValueType*>(InArrayView.GetData())); })
```

<a id="sym-337837"></a>

## UE::UAF::FInstanceTaskContext::AccessVariable::__anon38e21dc50102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 40 · function

```
UE::UAF::FInstanceTaskContext::AccessVariable::__anon38e21dc50102(TArrayView<uint8> InArrayView)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [&InFunction]
41 Вызывает InFunction(*reinterpret_cast<ValueType*>(InArrayView.GetData()))
```

<a id="sym-337838"></a>

## UE::UAF::FInstanceTaskContext::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 51 · function

```
bool UE::UAF::FInstanceTaskContext::SetVariable(const FAnimNextVariableReference & InVariable,const ValueType & InNewValue) const
```

AST · строки 51–54

```
53 Возвращает SetVariableInternal(InVariable, FAnimNextParamType::GetType<ValueType>(), TConstArrayView<uint8>(reinterpret_cast<const uint8*>(&InNewValue), sizeof(ValueType)))
```

<a id="sym-337839"></a>

## UE::UAF::FInstanceTaskContext::AccessVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 60 · function

```
bool UE::UAF::FInstanceTaskContext::AccessVariablesStruct(TFunctionRef<void (StructType &)> InFunction) const
```

AST · строки 60–66

```
62 Возвращает AccessVariablesStructInternal(TBaseStructure<StructType>::Get(), [&InFunction](FStructView InStructView) { InFunction(InStructView.Get<StructType>()); })
```

<a id="sym-337840"></a>

## UE::UAF::FInstanceTaskContext::AccessVariablesStruct::__anon38e21dc50202

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 63 · function

```
UE::UAF::FInstanceTaskContext::AccessVariablesStruct::__anon38e21dc50202(FStructView InStructView)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [&InFunction]
64 Вызывает InFunction(InStructView.Get<StructType>())
```

<a id="sym-337841"></a>

## UE::UAF::FInstanceTaskContext::GetAssetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 69 · function

```
FUAFAssetInstance & UE::UAF::FInstanceTaskContext::GetAssetInstance() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Instance
```

<a id="sym-337842"></a>

## UE::UAF::FInstanceTaskContext::FInstanceTaskContext

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 81 · prototype

```
UE::UAF::FInstanceTaskContext::FInstanceTaskContext(FUAFAssetInstance & InInstance)
```

[Разбор связанной реализации](symbols-0337.md#sym-336518)

<a id="sym-337843"></a>

## UE::UAF::FInstanceTaskContext::AccessVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 84 · prototype

```
bool UE::UAF::FInstanceTaskContext::AccessVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8> &)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336519)

Комментарий исходника

```
Access a variable's value.
```

<a id="sym-337844"></a>

## UE::UAF::FInstanceTaskContext::SetVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 87 · prototype

```
bool UE::UAF::FInstanceTaskContext::SetVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336520)

Комментарий исходника

```
Set a variable's value.
```

<a id="sym-337845"></a>

## UE::UAF::FInstanceTaskContext::AccessVariablesStructInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/InstanceTaskContext.h, строка 90 · prototype

```
bool UE::UAF::FInstanceTaskContext::AccessVariablesStructInternal(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336521)

Комментарий исходника

```
Access the memory of the shared variable struct directly.
```

<a id="sym-337846"></a>

## UE::UAF::ENUM_CLASS_FLAGS

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 29 · prototype

```
UE::UAF::ENUM_CLASS_FLAGS(ELODPoseFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-337847"></a>

## UE::UAF::FLODPose::FLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 40 · prototype

```
UE::UAF::FLODPose::FLODPose()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337848"></a>

## UE::UAF::FLODPose::CopyFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 42 · function

```
void UE::UAF::FLODPose::CopyFrom(const FLODPose & SourcePose)
```

AST · строки 42–74

```
44 Если (!SourcePose.IsValid())
46   Завершает вызов без значения
49 Вызывает check(RefPose && SourcePose.RefPose)
50 Вызывает check(RefPose->ReferenceLocalTransforms.Num() == SourcePose.RefPose->ReferenceLocalTransforms.Num())
53 Записывает в Flags значение SourcePose.Flags
55 Если (SourcePose.LODLevel == LODLevel)
58   Вызывает CopyTransforms(LocalTransformsView, SourcePose.LocalTransformsView)
60 Иначе
60   Если (SourcePose.LODLevel < LODLevel)
63     Вызывает CopyTransforms(LocalTransformsView, SourcePose.LocalTransformsView, /*StartIndex=*/0, LocalTransformsView.Num())
65   Иначе
68     Объявляет — const int32 NumSourceBones = SourcePose.LocalTransformsView.Num();
69     Объявляет — const int32 NumTargetBones = LocalTransformsView.Num();
70     Объявляет — const int32 NumAdditionalBones = NumTargetBones - NumSourceBones;
71     Вызывает SetRefPose(SourcePose.IsAdditive(), NumSourceBones, NumAdditionalBones)
72     Вызывает CopyTransforms(LocalTransformsView, SourcePose.LocalTransformsView, /*StartIndex=*/0, NumSourceBones)
```

<a id="sym-337849"></a>

## UE::UAF::FLODPose::CopyTransformsFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 79 · function

```
void UE::UAF::FLODPose::CopyTransformsFrom(const TArray<FTransform,OtherAllocator> & SourceTransforms)
```

AST с фрагментами · строки 79–97

```
81 Объявляет — const int32 NumTransforms = SourceTransforms.Num();
82 Вызывает check(LocalTransformsView.Num() == NumTransforms)
84 Объявляет — const FTransform* RESTRICT SourceTransform = SourceTransforms.GetData();
85 Объявляет — const FTransform* RESTRICT SourceTransformEnd = SourceTransforms.GetData() + NumTransforms;
86 Операция — FVector* RESTRICT TargetTranslations = &LocalTransformsView[0].Translation
87 Операция — FQuat* RESTRICT TargetRotations = &LocalTransformsView[0].Rotation
88 Операция — FVector* RESTRICT TargetScales = &LocalTransformsView[0].Scale3D
90 Цикл — for (; SourceTransform < SourceTransformEnd; SourceTransform++, TargetTranslations++, TargetRotations++, TargetScales++)
93   Записывает в (*TargetTranslations) значение SourceTransform->GetTranslation()
94   Записывает в (*TargetRotations) значение SourceTransform->GetRotation()
95   Записывает в (*TargetScales) значение SourceTransform->GetScale3D()
```

<a id="sym-337850"></a>

## UE::UAF::FLODPose::CopyTransformsTo

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 102 · function

```
void UE::UAF::FLODPose::CopyTransformsTo(TArray<FTransform,OtherAllocator> & OutTransforms) const
```

AST · строки 102–111

```
104 Объявляет — const int32 NumTransforms = LocalTransformsView.Num();
106 Вызывает check(NumTransforms == OutTransforms.Num())
107 Цикл — for (int32 Index = 0; Index < NumTransforms; Index++)
109   Записывает в OutTransforms[Index] значение LocalTransformsView[Index]
```

<a id="sym-337851"></a>

## UE::UAF::FLODPose::SetRefPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 113 · function

```
void UE::UAF::FLODPose::SetRefPose(bool bAdditive=false,int32 StartIndex=0,int32 NumTransformsToCopy=-1)
```

AST · строки 113–135

```
115 Объявляет — const int32 NumTransforms = LocalTransformsView.Num();
116 Если (NumTransforms > 0)
118   Если (NumTransformsToCopy < 0)
120     Записывает в NumTransformsToCopy значение NumTransforms - StartIndex
123   Если (bAdditive)
125     Вызывает SetIdentity(bAdditive, StartIndex, NumTransformsToCopy)
127   Иначе
129     Вызывает check(RefPose != nullptr)
130     Вызывает CopyTransforms(LocalTransformsView, RefPose->ReferenceLocalTransforms.GetConstView(), StartIndex, NumTransformsToCopy)
134 Записывает в Flags значение (ELODPoseFlags)(bAdditive ? (Flags | ELODPoseFlags::Additive) : Flags & ELODPoseFlags::Additive)
```

<a id="sym-337852"></a>

## UE::UAF::FLODPose::GetRefPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 137 · function

```
const FReferencePose & UE::UAF::FLODPose::GetRefPose() const
```

Границы Ctags · строки 137–141

```
139 Вызывает check(RefPose != nullptr)
140 Возвращает *RefPose
```

<a id="sym-337853"></a>

## UE::UAF::FLODPose::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 143 · function

```
void UE::UAF::FLODPose::SetIdentity(bool bAdditive=false,int32 StartIndex=0,int32 NumTransformsToSet=-1)
```

Передаёт управление UE::UAF::SetIdentity с аргументами LocalTransformsView, bAdditive, StartIndex, NumTransformsToSet. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает UE::UAF::SetIdentity(LocalTransformsView, bAdditive, StartIndex, NumTransformsToSet)
```

<a id="sym-337854"></a>

## UE::UAF::FLODPose::GetNumBones

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 148 · function

```
int32 UE::UAF::FLODPose::GetNumBones() const
```

AST · строки 148–151

```
150 Возвращает RefPose != nullptr ? RefPose->GetNumBonesForLOD(LODLevel) : 0
```

<a id="sym-337855"></a>

## UE::UAF::FLODPose::GetLODBoneIndexToParentLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 153 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::FLODPose::GetLODBoneIndexToParentLODBoneIndexMap() const
```

AST · строки 153–163

```
155 Если (LODLevel != INVALID_LOD_LEVEL && RefPose != nullptr)
157   Возвращает RefPose->GetLODBoneIndexToParentLODBoneIndexMap(LODLevel)
159 Иначе
161   Возвращает TArrayView<const FBoneIndexType>()
```

<a id="sym-337856"></a>

## UE::UAF::FLODPose::GetLODBoneIndexToMeshBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 165 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::FLODPose::GetLODBoneIndexToMeshBoneIndexMap() const
```

AST · строки 165–175

```
167 Если (LODLevel != INVALID_LOD_LEVEL && RefPose != nullptr)
169   Возвращает RefPose->GetLODBoneIndexToMeshBoneIndexMap(LODLevel)
171 Иначе
173   Возвращает TArrayView<const FBoneIndexType>()
```

<a id="sym-337857"></a>

## UE::UAF::FLODPose::GetLODBoneIndexToSkeletonBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 177 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::FLODPose::GetLODBoneIndexToSkeletonBoneIndexMap() const
```

AST · строки 177–187

```
179 Если (LODLevel != INVALID_LOD_LEVEL && RefPose != nullptr)
181   Возвращает RefPose->GetLODBoneIndexToSkeletonBoneIndexMap(LODLevel)
183 Иначе
185   Возвращает TArrayView<const FBoneIndexType>()
```

<a id="sym-337858"></a>

## UE::UAF::FLODPose::GetMeshBoneIndexToLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 189 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::FLODPose::GetMeshBoneIndexToLODBoneIndexMap() const
```

AST · строки 189–200

```
191 Если (RefPose != nullptr)
193   Возвращает RefPose->GetMeshBoneIndexToLODBoneIndexMap()
195 Иначе
197   Возвращает TArrayView<const FBoneIndexType>()
```

<a id="sym-337859"></a>

## UE::UAF::FLODPose::GetMeshBoneIndexToParentMeshBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 202 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::FLODPose::GetMeshBoneIndexToParentMeshBoneIndexMap() const
```

AST · строки 202–212

```
204 Если (RefPose != nullptr)
206   Возвращает RefPose->GetMeshBoneIndexToParentMeshBoneIndexMap()
208 Иначе
210   Возвращает TArrayView<const FBoneIndexType>()
```

<a id="sym-337860"></a>

## UE::UAF::FLODPose::GetSkeletonBoneIndexToLODBoneIndexMap

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 214 · function

```
const TArrayView<const FBoneIndexType> UE::UAF::FLODPose::GetSkeletonBoneIndexToLODBoneIndexMap() const
```

AST · строки 214–224

```
216 Если (RefPose != nullptr)
218   Возвращает RefPose->GetSkeletonBoneIndexToLODBoneIndexMap()
220 Иначе
222   Возвращает TArrayView<const FBoneIndexType>()
```

<a id="sym-337861"></a>

## UE::UAF::FLODPose::FindLODBoneIndexFromBoneName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 228 · function

```
FBoneIndexType UE::UAF::FLODPose::FindLODBoneIndexFromBoneName(FName BoneName) const
```

AST · строки 228–235

```
230 Если (RefPose != nullptr)
232   Возвращает RefPose->FindLODBoneIndexFromBoneName(BoneName)
234 Возвращает INVALID_BONE_INDEX
```

<a id="sym-337862"></a>

## UE::UAF::FLODPose::IsBoneChildOf

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 241 · function

```
bool UE::UAF::FLODPose::IsBoneChildOf(FBoneIndexType ChildLODBoneIndex,FBoneIndexType ParentLODBoneIndex) const
```

AST · строки 241–268

```
243 Вызывает check(ChildLODBoneIndex != INVALID_BONE_INDEX)
244 Вызывает check(ParentLODBoneIndex != INVALID_BONE_INDEX)
245 Вызывает check(ChildLODBoneIndex != ParentLODBoneIndex)
247 Если (RefPose == nullptr)
249   Возвращает false
252 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToParentMap = RefPose->GetLODBoneIndexToParentLODBoneIndexMap(LODLevel);
254 Объявляет — FBoneIndexType ParentOfChild = LODBoneIndexToParentMap[ChildLODBoneIndex];
255 Цикл с условием — while (ParentOfChild != INVALID_BONE_INDEX)
257   Если (ParentOfChild == ParentLODBoneIndex)
259     Возвращает true
263   Записывает в ChildLODBoneIndex значение ParentOfChild
264   Записывает в ParentOfChild значение LODBoneIndexToParentMap[ChildLODBoneIndex]
267 Возвращает false
```

<a id="sym-337863"></a>

## UE::UAF::FLODPose::GetLODBoneParentIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 272 · function

```
FBoneIndexType UE::UAF::FLODPose::GetLODBoneParentIndex(FBoneIndexType ChildLODBoneIndex) const
```

AST · строки 272–280

```
274 Если (RefPose == nullptr)
276   Возвращает INVALID_BONE_INDEX
279 Возвращает RefPose->GetLODParentBoneIndex(LODLevel, ChildLODBoneIndex)
```

<a id="sym-337864"></a>

## UE::UAF::FLODPose::GetSkeletonAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 282 · function

```
const USkeleton * UE::UAF::FLODPose::GetSkeletonAsset() const
```

AST · строки 282–285

```
284 Возвращает RefPose != nullptr ? RefPose->Skeleton.Get() : nullptr
```

<a id="sym-337865"></a>

## UE::UAF::FLODPose::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 287 · function

```
bool UE::UAF::FLODPose::IsValid() const
```

AST · строки 287–290

```
289 Возвращает (RefPose != nullptr && RefPose->IsValid())
```

<a id="sym-337866"></a>

## UE::UAF::FLODPose::IsAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 292 · function

```
bool UE::UAF::FLODPose::IsAdditive() const
```

AST · строки 292–295

```
294 Возвращает (Flags & ELODPoseFlags::Additive) != ELODPoseFlags::None
```

<a id="sym-337867"></a>

## UE::UAF::FLODPose::IsMeshSpaceAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 297 · function

```
bool UE::UAF::FLODPose::IsMeshSpaceAdditive() const
```

AST · строки 297–300

```
299 Возвращает (Flags & ELODPoseFlags::MeshSpaceAdditive) != ELODPoseFlags::None
```

<a id="sym-337868"></a>

## UE::UAF::FLODPose::IsLocalSpaceAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 302 · function

```
bool UE::UAF::FLODPose::IsLocalSpaceAdditive() const
```

AST · строки 302–305

```
304 Возвращает (Flags & ELODPoseFlags::LocalSpaceAdditive) != ELODPoseFlags::None
```

<a id="sym-337869"></a>

## UE::UAF::FLODPose::SetDisableRetargeting

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 308 · function

```
void UE::UAF::FLODPose::SetDisableRetargeting(bool bDisableRetargeting)
```

AST · строки 308–311

```
310 Записывает в Flags значение (ELODPoseFlags)(bDisableRetargeting ? (Flags | ELODPoseFlags::DisableRetargeting) : Flags & ELODPoseFlags::DisableRetargeting)
```

<a id="sym-337870"></a>

## UE::UAF::FLODPose::GetDisableRetargeting

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 314 · function

```
bool UE::UAF::FLODPose::GetDisableRetargeting() const
```

AST · строки 314–317

```
316 Возвращает (Flags & ELODPoseFlags::DisableRetargeting) != ELODPoseFlags::None
```

<a id="sym-337871"></a>

## UE::UAF::FLODPose::SetUseRAWData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 320 · function

```
void UE::UAF::FLODPose::SetUseRAWData(bool bUseRAWData)
```

AST · строки 320–323

```
322 Записывает в Flags значение (ELODPoseFlags)(bUseRAWData ? (Flags | ELODPoseFlags::UseRawData) : Flags & ELODPoseFlags::UseRawData)
```

<a id="sym-337872"></a>

## UE::UAF::FLODPose::ShouldUseRawData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 326 · function

```
bool UE::UAF::FLODPose::ShouldUseRawData() const
```

AST · строки 326–329

```
328 Возвращает (Flags & ELODPoseFlags::UseRawData) != ELODPoseFlags::None
```

<a id="sym-337873"></a>

## UE::UAF::FLODPose::SetUseSourceData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 332 · function

```
void UE::UAF::FLODPose::SetUseSourceData(bool bUseSourceData)
```

AST · строки 332–335

```
334 Записывает в Flags значение (ELODPoseFlags)(bUseSourceData ? (Flags | ELODPoseFlags::UseSourceData) : Flags & ELODPoseFlags::UseSourceData)
```

<a id="sym-337874"></a>

## UE::UAF::FLODPose::ShouldUseSourceData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 338 · function

```
bool UE::UAF::FLODPose::ShouldUseSourceData() const
```

AST · строки 338–341

```
340 Возвращает (Flags & ELODPoseFlags::UseSourceData) != ELODPoseFlags::None
```

<a id="sym-337875"></a>

## UE::UAF::TLODPose::TLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 349 · prototype

```
UE::UAF::TLODPose::TLODPose()
```

Явное объявление · строки 349–349

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337876"></a>

## UE::UAF::TLODPose::TLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 351 · function

```
UE::UAF::TLODPose::TLODPose(const TLODPose & Other)
```

AST · строки 351–354

```
351 Инициализирует — : FLODPose(Other), LocalTransforms(Other.LocalTransforms)
353 Записывает в LocalTransformsView значение LocalTransforms.GetView()
```

<a id="sym-337877"></a>

## UE::UAF::TLODPose::TLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 356 · function

```
UE::UAF::TLODPose::TLODPose(const FReferencePose & InRefPose,int32 InLODLevel,bool bSetRefPose=true,bool bAdditive=false)
```

Передаёт управление PrepareForLOD с аргументами InRefPose, InLODLevel, bSetRefPose, bAdditive. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает PrepareForLOD(InRefPose, InLODLevel, bSetRefPose, bAdditive)
```

<a id="sym-337878"></a>

## UE::UAF::TLODPose::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 361 · function

```
TLODPose & UE::UAF::TLODPose::operator =(const TLODPose & Other)
```

Границы Ctags · строки 361–367

```
363 Вызывает FLODPose::operator=(Other)
364 Записывает в LocalTransforms значение Other.LocalTransforms
365 Записывает в LocalTransformsView значение LocalTransforms.GetView()
366 Возвращает *this
```

<a id="sym-337879"></a>

## UE::UAF::TLODPose::ShouldPrepareForLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 369 · function

```
bool UE::UAF::TLODPose::ShouldPrepareForLOD(const FReferencePose & InRefPose,int32 InLODLevel,bool bAdditive=false) const
```

AST · строки 369–375

```
371 Возвращает LODLevel != InLODLevel || RefPose != &InRefPose || bAdditive != EnumHasAnyFlags(Flags, ELODPoseFlags::Additive)
```

<a id="sym-337880"></a>

## UE::UAF::TLODPose::PrepareForLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Public/LODPose.h, строка 377 · function

```
void UE::UAF::TLODPose::PrepareForLOD(const FReferencePose & InRefPose,int32 InLODLevel,bool bSetRefPose=true,bool bAdditive=false)
```

AST с фрагментами · строки 377–401

```
379 Записывает в LODLevel значение InLODLevel
380 Записывает в RefPose значение &InRefPose
382 Объявляет — const int32 NumTransforms = InRefPose.GetNumBonesForLOD(InLODLevel);
383 Вызывает LocalTransforms.SetNumUninitialized(NumTransforms, EAllowShrinking::No)
384 Записывает в LocalTransformsView значение LocalTransforms.GetView()
386 Записывает в Flags значение (ELODPoseFlags)(bAdditive ? (Flags | ELODPoseFlags::Additive) : Flags & ELODPoseFlags::Additive)
388 Если (NumTransforms > 0)
390   Если (bSetRefPose)
392     Вызывает SetRefPose(bAdditive)
394   Ветка препроцессора — #if UE_ENABLE_POSE_DEBUG_FILL
395     Операция — else { LocalTransforms.DebugFill(); }
```

<a id="sym-337881"></a>

## UUAFSystem::UUAFSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/AnimNextModule.h, строка 54 · prototype

```
UE_API UUAFSystem::UUAFSystem(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0337.md#sym-336527)

<a id="sym-337882"></a>

## UUAFSystem::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/AnimNextModule.h, строка 57 · prototype

```
UE_API void UUAFSystem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0337.md#sym-336528)

Комментарий исходника

```
UObject interface
```

<a id="sym-337883"></a>

## FAnimNextModule_ActionEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleEvents.h, строка 15 · prototype

```
FAnimNextModule_ActionEvent::DECLARE_ANIM_TRAIT_EVENT(FAnimNextModule_ActionEvent,FAnimNextTraitEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-337884"></a>

## FAnimNextModule_ActionEvent::FAnimNextModule_ActionEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleEvents.h, строка 19 · function

```
FAnimNextModule_ActionEvent::FAnimNextModule_ActionEvent(TUniqueFunction<void (void)> && InActionFunction)
```

AST · строки 19–21

```
20 Инициализирует — : ActionFunction(MoveTemp(InActionFunction))
21 Пустое тело функции.
```

<a id="sym-337885"></a>

## FAnimNextModule_ActionEvent::IsThreadSafe

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleEvents.h, строка 25 · function

```
bool FAnimNextModule_ActionEvent::IsThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-337886"></a>

## FAnimNextModule_ActionEvent::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleEvents.h, строка 29 · function

```
void FAnimNextModule_ActionEvent::Execute() const
```

AST · строки 29–35

```
31 Если (ActionFunction.IsSet())
33   Вызывает ActionFunction()
```

<a id="sym-337887"></a>

## UE::UAF::FModuleTaskContext::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 32 · prototype

```
void UE::UAF::FModuleTaskContext::QueueInputTraitEvent(FAnimNextTraitEventPtr Event) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336579)

Комментарий исходника

```
Queues an input trait event
Input events will be processed in the next graph update after they are queued
```

<a id="sym-337888"></a>

## UE::UAF::FModuleTaskContext::QueueOutputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 36 · prototype

```
void UE::UAF::FModuleTaskContext::QueueOutputTraitEvent(FAnimNextTraitEventPtr Event) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336580)

Комментарий исходника

```
Queues an output trait event
Output events will be processed at the end of the schedule tick
```

<a id="sym-337889"></a>

## UE::UAF::FModuleTaskContext::TryAccessComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 39 · prototype

```
void UE::UAF::FModuleTaskContext::TryAccessComponent(UScriptStruct * InComponentType,TFunctionRef<void (FUAFAssetInstanceComponent &)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336581)

Комментарий исходника

```
Access a module instance component of the specified type. If the component exists, then InFunction will be called
```

<a id="sym-337890"></a>

## UE::UAF::FModuleTaskContext::AccessComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 43 · prototype

```
void UE::UAF::FModuleTaskContext::AccessComponent(UScriptStruct * InComponentType,TFunctionRef<void (FUAFAssetInstanceComponent &)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336582)

Комментарий исходника

```
Access a module instance component of the specified type.
If the component does not exist, it will be created.
```

<a id="sym-337891"></a>

## UE::UAF::FModuleTaskContext::TryAccessComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 47 · function

```
void UE::UAF::FModuleTaskContext::TryAccessComponent(TFunctionRef<void (ComponentType &)> InFunction) const
```

AST · строки 47–53

```
49 Вызывает TryAccessComponent(TBaseStructure<ComponentType>::Get(), [&InFunction](FUAFAssetInstanceComponent& InComponent) { InFunction(static_cast<ComponentType&>(InComponent)); })
```

<a id="sym-337892"></a>

## UE::UAF::FModuleTaskContext::TryAccessComponent::__anon6d78364b0102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 50 · function

```
UE::UAF::FModuleTaskContext::TryAccessComponent::__anon6d78364b0102(FUAFAssetInstanceComponent& InComponent)
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&InFunction]
51 Вызывает InFunction(static_cast<ComponentType&>(InComponent))
```

<a id="sym-337893"></a>

## UE::UAF::FModuleTaskContext::AccessComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 58 · function

```
void UE::UAF::FModuleTaskContext::AccessComponent(TFunctionRef<void (ComponentType &)> InFunction) const
```

AST · строки 58–64

```
60 Вызывает AccessComponent(TBaseStructure<ComponentType>::Get(), [&InFunction](FUAFAssetInstanceComponent& InComponent) { InFunction(static_cast<ComponentType&>(InComponent)); })
```

<a id="sym-337894"></a>

## UE::UAF::FModuleTaskContext::AccessComponent::__anon6d78364b0202

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 61 · function

```
UE::UAF::FModuleTaskContext::AccessComponent::__anon6d78364b0202(FUAFAssetInstanceComponent& InComponent)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [&InFunction]
62 Вызывает InFunction(static_cast<ComponentType&>(InComponent))
```

<a id="sym-337895"></a>

## UE::UAF::FModuleTaskContext::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 66 · prototype

```
FAnimNextModuleInstance * const UE::UAF::FModuleTaskContext::GetModuleInstance() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336583)

<a id="sym-337896"></a>

## UE::UAF::FModuleTaskContext::FModuleTaskContext

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/ModuleTaskContext.h, строка 69 · prototype

```
UE::UAF::FModuleTaskContext::FModuleTaskContext(FAnimNextModuleInstance & InModuleInstance)
```

[Разбор связанной реализации](symbols-0337.md#sym-336578)

<a id="sym-337897"></a>

## UE::UAF::FModuleDependencyContext::FModuleDependencyContext

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/RigVMTrait_ModuleEventDependency.h, строка 29 · function

```
UE::UAF::FModuleDependencyContext::FModuleDependencyContext(UObject * InObject,FTickFunction & InTickFunction)
```

AST · строки 29–32

```
30 Инициализирует — : Object(InObject) , TickFunction(InTickFunction)
32 Пустое тело функции.
```

<a id="sym-337898"></a>

## FRigVMTrait_ModuleEventDependency::FRigVMTrait_ModuleEventDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/RigVMTrait_ModuleEventDependency.h, строка 48 · prototype

```
UE_API FRigVMTrait_ModuleEventDependency::FRigVMTrait_ModuleEventDependency()
```

[Разбор связанной реализации](symbols-0337.md#sym-336609)

<a id="sym-337899"></a>

## FRigVMTrait_ModuleEventDependency::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/RigVMTrait_ModuleEventDependency.h, строка 51 · function

```
void FRigVMTrait_ModuleEventDependency::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-337900"></a>

## FRigVMTrait_ModuleEventDependency::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/RigVMTrait_ModuleEventDependency.h, строка 54 · function

```
void FRigVMTrait_ModuleEventDependency::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-337901"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 56 · prototype

```
UE::UAF::FSystemReference::FSystemReference()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337902"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 59 · prototype

```
UE::UAF::FSystemReference::FSystemReference(const FSystemReference &)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-337903"></a>

## UE::UAF::FSystemReference::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 60 · prototype

```
FSystemReference & UE::UAF::FSystemReference::operator =(const FSystemReference &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-337904"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 61 · prototype

```
UE_API UE::UAF::FSystemReference::FSystemReference(FSystemReference &&)
```

[Разбор связанной реализации](symbols-0337.md#sym-336654)

<a id="sym-337905"></a>

## UE::UAF::FSystemReference::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 62 · prototype

```
UE_API FSystemReference & UE::UAF::FSystemReference::operator =(FSystemReference &&)
```

[Разбор связанной реализации](symbols-0337.md#sym-336655)

<a id="sym-337906"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 82 · prototype

```
UE_API UE::UAF::FSystemReference::FSystemReference(TConstStructView<FUAFSystemFactoryAsset> InAsset,UObject * InObject,EAnimNextModuleInitMethod InitMethod)
```

[Разбор связанной реализации](symbols-0337.md#sym-336653)

Комментарий исходника

```
Construct an owning handle to a system instance.
Constructs a FAnimNextModuleInstance for use by worker threads.
Should be called only from the game thread
```

<a id="sym-337907"></a>

## UE::UAF::FSystemReference::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 85 · prototype

```
void UE::UAF::FSystemReference::Init()
```

[Разбор связанной реализации](symbols-0337.md#sym-336656)

Комментарий исходника

```
Starts up system pool
```

<a id="sym-337908"></a>

## UE::UAF::FSystemReference::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 88 · prototype

```
void UE::UAF::FSystemReference::Destroy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336657)

Комментарий исходника

```
Shuts down the system pool
```

<a id="sym-337909"></a>

## UE::UAF::FSystemReference::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 92 · prototype

```
UE_API void UE::UAF::FSystemReference::Reset()
```

[Разбор связанной реализации](symbols-0337.md#sym-336658)

Комментарий исходника

```
Reset this handle to invalid - gives up ownership
Should be called only from the game thread
```

<a id="sym-337910"></a>

## UE::UAF::FSystemReference::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 96 · prototype

```
UE_API bool UE::UAF::FSystemReference::IsValid() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336659)

Комментарий исходника

```
Check if this handle is valid
Can be called on any thread.
```

<a id="sym-337911"></a>

## UE::UAF::FSystemReference::GetSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 100 · prototype

```
UE_API const UUAFSystem * UE::UAF::FSystemReference::GetSystem() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336660)

Комментарий исходника

```
Get the system that this handle references
Can be called on any thread.
```

<a id="sym-337912"></a>

## UE::UAF::FSystemReference::SetEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 105 · prototype

```
UE_API void UE::UAF::FSystemReference::SetEnabled(bool bInEnabled) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336661)

Комментарий исходника

```
Enables or disables the system
This operation is deferred until just before the next world tick (FWorldDelegates::OnWorldPreActorTick)
Can be called on any thread.
```

<a id="sym-337913"></a>

## UE::UAF::FSystemReference::ShowDebugDrawing

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 111 · prototype

```
UE_API void UE::UAF::FSystemReference::ShowDebugDrawing(bool bInShowDebugDrawing) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336663)

Комментарий исходника

```
Enables or disables the system's debug drawing
This operation is deferred until just before the next world tick (FWorldDelegates::OnWorldPreActorTick)
Can be called on any thread.
```

<a id="sym-337914"></a>

## UE::UAF::FSystemReference::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 117 · function

```
void UE::UAF::FSystemReference::QueueTask(TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction) const
```

AST · строки 117–120

```
119 Вызывает QueueTask(FName(), MoveTemp(InTaskFunction), UE::UAF::ETaskRunLocation::Before)
```

<a id="sym-337915"></a>

## UE::UAF::FSystemReference::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 127 · prototype

```
UE_API void UE::UAF::FSystemReference::QueueTask(FName InSystemEventName,TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction,UE::UAF::ETaskRunLocation InLocation=UE::UAF::ETaskRunLocation::Before) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336665)

Комментарий исходника

```
Queue a task to run at a particular point in a system's execution
Can be called on any thread.
@param	InSystemEventName	The name of the event in the system to run the supplied task relative to. If this is NAME_None, then the first user event will be used.
@param	InTaskFunction		The function to run
@param	InLocation			Where to run the task, before or after
```

<a id="sym-337916"></a>

## UE::UAF::FSystemReference::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 132 · prototype

```
UE_API void UE::UAF::FSystemReference::QueueInputTraitEvent(TSharedPtr<FAnimNextTraitEvent> Event) const
```

Комментарий исходника

```
Queue an input trait event to be fired before the first user event
Can be called on any thread.
@param	InEvent				The event to queue
```

<a id="sym-337917"></a>

## UE::UAF::FSystemReference::FindTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 137 · prototype

```
UE_API const FTickFunction * UE::UAF::FSystemReference::FindTickFunction(FName InEventName) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336668)

Комментарий исходника

```
Find the const tick function for the specified event. Useful to analyze/log prerequisites. Use AddDependency, RemoveDependency to actually modify dependencies
Should be called only from the game thread
@param	InEventName			The event associated to the wanted tick function
```

<a id="sym-337918"></a>

## UE::UAF::FSystemReference::GetFirstUserEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 141 · prototype

```
UE_API FName UE::UAF::FSystemReference::GetFirstUserEventName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336669)

Комментарий исходника

```
Get the event name of the first user event
Should be called only from the game thread
```

<a id="sym-337919"></a>

## UE::UAF::FSystemReference::GetLastUserEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 145 · prototype

```
UE_API FName UE::UAF::FSystemReference::GetLastUserEventName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336670)

Комментарий исходника

```
Get the event name of the last user event
Should be called only from the game thread
```

<a id="sym-337920"></a>

## UE::UAF::FSystemReference::RunEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 150 · prototype

```
UE_API void UE::UAF::FSystemReference::RunEvent(FName InEventName,float DeltaTime) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336678)

Комментарий исходника

```
Run a specific Event in-place.
@TODO: Should only be called on unregistered tick functions.
@param	InEventName		The event we want to run.
```

<a id="sym-337921"></a>

## UE::UAF::FSystemReference::AddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 158 · prototype

```
UE_API void UE::UAF::FSystemReference::AddDependency(UObject * InObject,FTickFunction & InTickFunction,FName InSystemEventName,UE::UAF::ESystemDependency InDependency) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336671)

Комментарий исходника

```
Add a dependency on a tick function to the specified event
Should be called only from the game thread
@param	InObject			The object that owns the tick function
@param	InTickFunction		The tick function to depend on
@param	InSystemEventName	The event to add the dependency to
@param	InDependency		The kind of dependency to add
```

<a id="sym-337922"></a>

## UE::UAF::FSystemReference::RemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 166 · prototype

```
UE_API void UE::UAF::FSystemReference::RemoveDependency(UObject * InObject,FTickFunction & InTickFunction,FName InSystemEventName,UE::UAF::ESystemDependency InDependency) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336672)

Комментарий исходника

```
Remove a dependency on a tick function from the specified event
Should be called only from the game thread
@param	InObject			The object that owns the tick function
@param	InTickFunction		The tick function that was depended on
@param	InSystemEventName	The event to remove the dependency from
@param	InDependency		The kind of dependency to remove
```

<a id="sym-337923"></a>

## UE::UAF::FSystemReference::AddSystemEventDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 174 · prototype

```
UE_API void UE::UAF::FSystemReference::AddSystemEventDependency(FName InSystemEventName,FUAFWeakSystemReference InOtherSystem,FName InOtherSystemEventName,UE::UAF::ESystemDependency InDependency) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336673)

Комментарий исходника

```
Add a dependency on a system event to the specified system event
Should be called only from the game thread
@param	InSystemEventName		The event to add the dependency to/from
@param	InOtherSystem			The reference to the other system whose dependencies are being modified
@param	InOtherSystemEventName	The other system's event to add the dependency to/from
@param	InDependency			The kind of dependency to add
```

<a id="sym-337924"></a>

## UE::UAF::FSystemReference::RemoveSystemEventDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 182 · prototype

```
UE_API void UE::UAF::FSystemReference::RemoveSystemEventDependency(FName InSystemEventName,FUAFWeakSystemReference InOtherSystem,FName InOtherSystemEventName,UE::UAF::ESystemDependency InDependency) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336674)

Комментарий исходника

```
Remove a dependency on a system event from the specified system event
Should be called only from the game thread
@param	InSystemEventName		The event to remove the dependency to/from
@param	InOtherSystem			The reference to the other system whose dependencies are being modified
@param	InOtherSystemEventName	The other system's event to remove the dependency to/from
@param	InDependency			The kind of dependency to remove
```

<a id="sym-337925"></a>

## UE::UAF::FSystemReference::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 190 · prototype

```
UE_API EPropertyBagResult UE::UAF::FSystemReference::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InData) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336675)

Комментарий исходника

```
Set the value of the specified variable
Can be called on any thread.
@param	InVariable			The variable we want to set
@param	InType				The type of the variable we want to set
@param	InData				The data to set the variable with
@return see EPropertyBagResult
```

<a id="sym-337926"></a>

## UE::UAF::FSystemReference::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 200 · prototype

```
UE_API EPropertyBagResult UE::UAF::FSystemReference::WriteVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336676)

Комментарий исходника

```
Accesses the variable of the specified name for writing.
General read access is not provided via this API due to the current double-buffering strategy used to communicate variable writes to worker threads.
This is intended to allow for copy-free writing of larger data structures & arrays, rather than read access.
Can be called on any thread.
@param	InVariable			The variable we want to access
@param	InType				The type of the variable we want to access
@param	InFunction			Function that will be called to allow modification of the variables
@return see EPropertyBagResult
```

<a id="sym-337927"></a>

## UE::UAF::FSystemReference::ReadVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 211 · prototype

```
UE_API EPropertyBagResult UE::UAF::FSystemReference::ReadVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336677)

Комментарий исходника

```
Access a variable's value for read only.
This performs non-recursive locks on the system instance to ensure that concurrent access is respected, so care must be taken calling this from
animation worker tasks as deadlocks can occur.
Type must match strictly, no conversions are performed.
Can be called on any thread.
@param	InVariable			The variable to get the value of
@param	InType				The type of the variable
@param	InFunction			Function that will be called if no errors occur
@return see EPropertyBagResult
```

<a id="sym-337928"></a>

## UE::UAF::FSystemReference::ReadComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 218 · function

```
bool UE::UAF::FSystemReference::ReadComponent(TFunctionRef<void (TConstStructView<ComponentType> InComponentStruct)> InFunction) const
```

AST · строки 218–225

```
220 Операция — static_assert(std::is_base_of_v<FUAFModuleInstanceComponent, ComponentType>, "Component struct must be a child of FUAFModuleInstanceComponent");
221 Возвращает ReadComponent(ComponentType::StaticStruct(), [&InFunction](FConstStructView InStructView) { InFunction(TConstStructView<ComponentType>(InStructView.Get<ComponentType>())); })
```

<a id="sym-337929"></a>

## UE::UAF::FSystemReference::ReadComponent::__anoncb99a7810102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 222 · function

```
UE::UAF::FSystemReference::ReadComponent::__anoncb99a7810102(FConstStructView InStructView)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [&InFunction]
223 Вызывает InFunction(TConstStructView<ComponentType>(InStructView.Get<ComponentType>()))
```

<a id="sym-337930"></a>

## UE::UAF::FSystemReference::RunInitialTickInEditor

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 230 · prototype

```
UE_API void UE::UAF::FSystemReference::RunInitialTickInEditor() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336679)

Комментарий исходника

```
Runs a linearized version of the initial tick of the system to support generating an output pose for editor worlds that dont tick
Should be called only from the game thread
```

<a id="sym-337931"></a>

## UE::UAF::FSystemReference::ReadComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 235 · prototype

```
UE_API bool UE::UAF::FSystemReference::ReadComponent(UScriptStruct * InComponentType,TFunctionRef<void (FConstStructView InComponentStruct)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336680)

Комментарий исходника

```
Access the supplied system component for reading.
```

<a id="sym-337932"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 238 · prototype

```
UE::UAF::FSystemReference::FSystemReference(FAnimNextModuleInstance & InInstance)
```

[Разбор связанной реализации](symbols-0337.md#sym-336652)

Комментарий исходника

```
Internal only constructor for selective access to owned-ref APIs
```

<a id="sym-337933"></a>

## UUAFEngineSubsystem::UUAFEngineSubsystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 253 · prototype

```
UE_API UUAFEngineSubsystem::UUAFEngineSubsystem()
```

[Разбор связанной реализации](symbols-0337.md#sym-336681)

<a id="sym-337934"></a>

## UUAFEngineSubsystem::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 255 · prototype

```
UE_API void UUAFEngineSubsystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336684)

<a id="sym-337935"></a>

## UUAFEngineSubsystem::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/SystemReference.h, строка 259 · prototype

```
UE_API void UUAFEngineSubsystem::OnCompileJobFinished(UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0337.md#sym-336685)

Комментарий исходника

```
Refresh any entries that use the provided asset as it has been recompiled.
```

<a id="sym-337936"></a>

## FUAFModuleInstanceComponent::~FUAFModuleInstanceComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 24 · prototype

```
FUAFModuleInstanceComponent::~FUAFModuleInstanceComponent()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337937"></a>

## FUAFModuleInstanceComponent::GetModuleInstancePtr

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 28 · prototype

```
UE_API FAnimNextModuleInstance * FUAFModuleInstanceComponent::GetModuleInstancePtr()
```

[Разбор связанной реализации](symbols-0337.md#sym-336686)

Комментарий исходника

```
Returns the owning system instance this component lives on.
Can return nullptr if an owning system instance has not been created (such as a default component on an asset)
```

<a id="sym-337938"></a>

## FUAFModuleInstanceComponent::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 32 · prototype

```
UE_API FAnimNextModuleInstance & FUAFModuleInstanceComponent::GetModuleInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336687)

Комментарий исходника

```
Returns the owning system instance this component lives on
Will assert if an owning system instance has not been created (such as a default component on an asset)
```

<a id="sym-337939"></a>

## FUAFModuleInstanceComponent::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 36 · prototype

```
UE_API const FAnimNextModuleInstance & FUAFModuleInstanceComponent::GetModuleInstance() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336688)

Комментарий исходника

```
Returns the owning system instance this component lives on
Will assert if an owning system instance has not been created (such as a default component on an asset)
```

<a id="sym-337940"></a>

## FUAFModuleInstanceComponent::OnTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 39 · function

```
void FUAFModuleInstanceComponent::OnTraitEvent(FAnimNextTraitEvent & Event)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-337941"></a>

## FUAFModuleInstanceComponent::OnBeginExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 42 · function

```
void FUAFModuleInstanceComponent::OnBeginExecution(float InDeltaTime)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-337942"></a>

## FUAFModuleInstanceComponent::OnEndExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFModuleInstanceComponent.h, строка 45 · function

```
void FUAFModuleInstanceComponent::OnEndExecution(float InDeltaTime)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-337943"></a>

## FUAFNotifyDispatcherComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 25 · prototype

```
FUAFNotifyDispatcherComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT()
```

[Одноимённые определения макроса](macros.md#macro-381)

<a id="sym-337944"></a>

## FUAFNotifyDispatcherComponent::OnEndExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 29 · prototype

```
void FUAFNotifyDispatcherComponent::OnEndExecution(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0337.md#sym-336691)

<a id="sym-337945"></a>

## FUAFNotifyDispatcherComponent::TriggerSingleAnimNotify

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 32 · prototype

```
void FUAFNotifyDispatcherComponent::TriggerSingleAnimNotify(float InDeltaTime,UE::UAF::FNotifyQueueDispatchEvent * InDispatcher,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0337.md#sym-336693)

Комментарий исходника

```
Triggers a single anim notify in the dispatcher
```

<a id="sym-337946"></a>

## FUAFNotifyDispatcherComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 35 · prototype

```
void FUAFNotifyDispatcherComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336689)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-337947"></a>

## UE::UAF::FNotifyDispatchEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 56 · prototype

```
UE::UAF::FNotifyDispatchEvent::DECLARE_ANIM_TRAIT_EVENT(FNotifyDispatchEvent,FAnimNextTraitEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-337948"></a>

## UE::UAF::FNotifyQueueDispatchEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 68 · function

```
UE::UAF::FNotifyQueueDispatchEvent::DECLARE_ANIM_TRAIT_EVENT(FNotifyQueueDispatchEvent,FAnimNextModule_ActionEvent)
```

Границы Ctags · строки 68–71

```
71 Возвращает bIsThreadSafe
```

<a id="sym-337949"></a>

## UE::UAF::FNotifyQueueDispatchEvent::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFNotifyDispatcherComponent.h, строка 72 · prototype

```
void UE::UAF::FNotifyQueueDispatchEvent::Execute() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336695)

<a id="sym-337950"></a>

## FUAFSystemFactoryAsset_System::FUAFSystemFactoryAsset_System

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFSystemAssetData.h, строка 19 · function

```
FUAFSystemFactoryAsset_System::FUAFSystemFactoryAsset_System(const UUAFSystem * InSystem)
```

AST · строки 19–19

```
19 Инициализирует — : System(InSystem)
19 Пустое тело функции.
```

<a id="sym-337951"></a>

## FUAFSystemFactoryAsset_System::FUAFSystemFactoryAsset_System

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFSystemAssetData.h, строка 20 · prototype

```
FUAFSystemFactoryAsset_System::FUAFSystemFactoryAsset_System()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337952"></a>

## FUAFSystemFactoryAsset_System::Validate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFSystemAssetData.h, строка 22 · function

```
bool FUAFSystemFactoryAsset_System::Validate() const
```

Результат определяет оператор != для левого операнда System и правого операнда nullptr.

AST · строки 22–22

```
22 Возвращает System != nullptr
```

<a id="sym-337953"></a>

## FUAFSystemFactoryAsset_System::GetObjectReferences

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFSystemAssetData.h, строка 24 · function

```
void FUAFSystemFactoryAsset_System::GetObjectReferences(TArray<const UObject * > & OutReferencedObjects) const
```

Передаёт управление OutReferencedObjects.Add с аргументами System. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает OutReferencedObjects.Add(System)
```

<a id="sym-337954"></a>

## FUAFWeakSystemReference::FUAFWeakSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 32 · prototype

```
FUAFWeakSystemReference::FUAFWeakSystemReference()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337955"></a>

## FUAFWeakSystemReference::FUAFWeakSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 34 · prototype

```
FUAFWeakSystemReference::FUAFWeakSystemReference(const UE::UAF::FSystemReference & InHandle)
```

[Разбор связанной реализации](symbols-0337.md#sym-336700)

<a id="sym-337956"></a>

## FUAFWeakSystemReference::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 36 · function

```
bool FUAFWeakSystemReference::operator ==(const FUAFWeakSystemReference & InOther) const
```

Результат определяет оператор == для левого операнда WeakPtr и правого операнда InOther.WeakPtr.

AST · строки 36–39

```
38 Возвращает WeakPtr == InOther.WeakPtr
```

<a id="sym-337957"></a>

## FUAFWeakSystemReference::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 43 · function

```
bool FUAFWeakSystemReference::IsValid() const
```

Возвращает результат WeakPtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает WeakPtr.IsValid()
```

<a id="sym-337958"></a>

## FUAFWeakSystemReference::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 51 · function

```
void FUAFWeakSystemReference::QueueTask(TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction) const
```

AST · строки 51–54

```
53 Вызывает QueueTask(FName(), MoveTemp(InTaskFunction), UE::UAF::ETaskRunLocation::Before)
```

<a id="sym-337959"></a>

## FUAFWeakSystemReference::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 61 · prototype

```
UE_API void FUAFWeakSystemReference::QueueTask(FName InSystemEventName,TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction,UE::UAF::ETaskRunLocation InLocation=UE::UAF::ETaskRunLocation::Before) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336701)

Комментарий исходника

```
Queue a task to run at a particular point in a system's execution
Can be called on any thread.
@param	InSystemEventName	The name of the event in the system to run the supplied task relative to. If this is NAME_None, then the first user event will be used.
@param	InTaskFunction		The function to run
@param	InLocation			Where to run the task, before or after
```

<a id="sym-337960"></a>

## FUAFWeakSystemReference::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 66 · prototype

```
UE_API void FUAFWeakSystemReference::QueueInputTraitEvent(TSharedPtr<FAnimNextTraitEvent> InEvent) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336702)

Комментарий исходника

```
Queue an input trait event to be fired before the first user event
Can be called on any thread.
@param	InEvent				The event to queue
```

<a id="sym-337961"></a>

## FUAFWeakSystemReference::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 75 · prototype

```
UE_API EPropertyBagResult FUAFWeakSystemReference::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InData) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336703)

Комментарий исходника

```
Set the value of the specified variable.
Note: Sets the proxy variables that will be deferred-transferred to the system on its next ExecuteBindings_WT call.
Can be called on any thread.
@param	InVariable			The variable we want to set
@param	InType				The type of the variable we want to set
@param	InData				The data to set the variable with
@return see EPropertyBagResult
```

<a id="sym-337962"></a>

## FUAFWeakSystemReference::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 86 · prototype

```
UE_API EPropertyBagResult FUAFWeakSystemReference::WriteVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336704)

Комментарий исходника

```
Accesses the variable of the specified name for writing.
Note: Sets the proxy variables that will be deferred-transferred to the system on its next ExecuteBindings_WT call.
General read access is not provided via this API due to the current double-buffering strategy used to communicate variable writes to worker threads.
This is intended to allow for copy-free writing of larger data structures & arrays, rather than read access.
Can be called on any thread.
@param	InVariable			The variable we want to access
@param	InType				The type of the variable we want to access
@param	InFunction			Function that will be called to allow modification of the variables
@return see EPropertyBagResult
```

<a id="sym-337963"></a>

## FUAFWeakSystemReference::ReadVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 97 · prototype

```
UE_API EPropertyBagResult FUAFWeakSystemReference::ReadVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336705)

Комментарий исходника

```
Access a variable's value for read only.
This performs non-recursive locks on the system instance to ensure that concurrent access is respected, so care must be taken calling this from
animation worker tasks as deadlocks can occur.
Type must match strictly, no conversions are performed.
Can be called on any thread.
@param	InVariable			The variable to get the value of
@param	InType				The type of the variable
@param	InFunction			Function that will be called if no errors occur
@return see EPropertyBagResult
```

<a id="sym-337964"></a>

## FUAFWeakSystemReference::ReadComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 104 · function

```
bool FUAFWeakSystemReference::ReadComponent(TFunctionRef<void (TConstStructView<ComponentType> InComponentStruct)> InFunction) const
```

AST · строки 104–111

```
106 Операция — static_assert(std::is_base_of_v<FUAFModuleInstanceComponent, ComponentType>, "Component struct must be a child of FUAFModuleInstanceComponent");
107 Возвращает ReadComponent(ComponentType::StaticStruct(), [&InFunction](FConstStructView InStructView) { InFunction(TConstStructView<ComponentType>(InStructView.Get<ComponentType>())); })
```

<a id="sym-337965"></a>

## FUAFWeakSystemReference::ReadComponent::__anonf42e17e50102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 108 · function

```
FUAFWeakSystemReference::ReadComponent::__anonf42e17e50102(FConstStructView InStructView)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&InFunction]
109 Вызывает InFunction(TConstStructView<ComponentType>(InStructView.Get<ComponentType>()))
```

<a id="sym-337966"></a>

## FUAFWeakSystemReference::GetSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 113 · prototype

```
UE_API const UUAFSystem * FUAFWeakSystemReference::GetSystem() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336707)

<a id="sym-337967"></a>

## FUAFWeakSystemReference::ReadComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Module/UAFWeakSystemReference.h, строка 122 · prototype

```
UE_API bool FUAFWeakSystemReference::ReadComponent(UScriptStruct * InComponentType,TFunctionRef<void (FConstStructView InComponentStruct)> InFunction) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336706)

<a id="sym-337968"></a>

## UE::UAF::FParamCompatibility::FParamCompatibility

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 30 · function

```
UE::UAF::FParamCompatibility::FParamCompatibility(EParamCompatibility InCompatibility)
```

AST · строки 30–32

```
31 Инициализирует — : Compatibility(InCompatibility)
32 Пустое тело функции.
```

<a id="sym-337969"></a>

## UE::UAF::FParamCompatibility::Equal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 36 · function

```
FParamCompatibility UE::UAF::FParamCompatibility::Equal()
```

AST · строки 36–39

```
38 Возвращает EParamCompatibility::Compatible_Cast
```

<a id="sym-337970"></a>

## UE::UAF::FParamCompatibility::Compatible

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 41 · function

```
FParamCompatibility UE::UAF::FParamCompatibility::Compatible()
```

AST · строки 41–44

```
43 Возвращает EParamCompatibility::Compatible_Promotion
```

<a id="sym-337971"></a>

## UE::UAF::FParamCompatibility::IncompatibleWithDataLoss

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 46 · function

```
FParamCompatibility UE::UAF::FParamCompatibility::IncompatibleWithDataLoss()
```

AST · строки 46–49

```
48 Возвращает EParamCompatibility::Incompatible_DataLoss
```

<a id="sym-337972"></a>

## UE::UAF::FParamCompatibility::IsEqual

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 51 · function

```
bool UE::UAF::FParamCompatibility::IsEqual() const
```

Результат определяет оператор >= для левого операнда Compatibility и правого операнда EParamCompatibility::Compatible_Cast.

AST · строки 51–54

```
53 Возвращает Compatibility >= EParamCompatibility::Compatible_Cast
```

<a id="sym-337973"></a>

## UE::UAF::FParamCompatibility::IsCompatible

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 56 · function

```
bool UE::UAF::FParamCompatibility::IsCompatible() const
```

Результат определяет оператор >= для левого операнда Compatibility и правого операнда EParamCompatibility::Compatible_Promotion.

AST · строки 56–59

```
58 Возвращает Compatibility >= EParamCompatibility::Compatible_Promotion
```

<a id="sym-337974"></a>

## UE::UAF::FParamCompatibility::IsCompatibleWithDataLoss

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 61 · function

```
bool UE::UAF::FParamCompatibility::IsCompatibleWithDataLoss() const
```

Результат определяет оператор >= для левого операнда Compatibility и правого операнда EParamCompatibility::Incompatible_DataLoss.

AST · строки 61–64

```
63 Возвращает Compatibility >= EParamCompatibility::Incompatible_DataLoss
```

<a id="sym-337975"></a>

## UE::UAF::FParamCompatibility::operator <

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 66 · function

```
bool UE::UAF::FParamCompatibility::operator <(const FParamCompatibility & InOther) const
```

Результат определяет оператор < для левого операнда Compatibility и правого операнда InOther.Compatibility.

AST · строки 66–69

```
68 Возвращает Compatibility < InOther.Compatibility
```

<a id="sym-337976"></a>

## UE::UAF::FParamCompatibility::operator <=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 71 · function

```
bool UE::UAF::FParamCompatibility::operator <=(const FParamCompatibility & InOther) const
```

Результат определяет оператор <= для левого операнда Compatibility и правого операнда InOther.Compatibility.

AST · строки 71–74

```
73 Возвращает Compatibility <= InOther.Compatibility
```

<a id="sym-337977"></a>

## UE::UAF::FParamCompatibility::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 76 · function

```
bool UE::UAF::FParamCompatibility::operator ==(const FParamCompatibility & InOther) const
```

Результат определяет оператор == для левого операнда Compatibility и правого операнда InOther.Compatibility.

AST · строки 76–79

```
78 Возвращает Compatibility == InOther.Compatibility
```

<a id="sym-337978"></a>

## UE::UAF::FParamCompatibility::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 81 · function

```
bool UE::UAF::FParamCompatibility::operator !=(const FParamCompatibility & InOther) const
```

Результат определяет оператор != для левого операнда Compatibility и правого операнда InOther.Compatibility.

AST · строки 81–84

```
83 Возвращает Compatibility != InOther.Compatibility
```

<a id="sym-337979"></a>

## UE::UAF::FParamCompatibility::operator >=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 86 · function

```
bool UE::UAF::FParamCompatibility::operator >=(const FParamCompatibility & InOther) const
```

Результат определяет оператор >= для левого операнда Compatibility и правого операнда InOther.Compatibility.

AST · строки 86–89

```
88 Возвращает Compatibility >= InOther.Compatibility
```

<a id="sym-337980"></a>

## UE::UAF::FParamCompatibility::operator >

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamCompatibility.h, строка 91 · function

```
bool UE::UAF::FParamCompatibility::operator >(const FParamCompatibility & InOther) const
```

Результат определяет оператор > для левого операнда Compatibility и правого операнда InOther.Compatibility.

AST · строки 91–94

```
93 Возвращает Compatibility > InOther.Compatibility
```

<a id="sym-337981"></a>

## FAnimNextParamType::FAnimNextParamType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 67 · prototype

```
FAnimNextParamType::FAnimNextParamType()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-337982"></a>

## FAnimNextParamType::FAnimNextParamType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 70 · function

```
FAnimNextParamType::FAnimNextParamType(EValueType InValueType,EContainerType InContainerType=EContainerType::None,const UObject * InValueTypeObject=nullptr)
```

AST · строки 70–75

```
71 Инициализирует — : ValueTypeObject(InValueTypeObject) , ValueType(InValueType) , ContainerType(InContainerType)
74 Пустое тело функции.
```

<a id="sym-337983"></a>

## FAnimNextParamType::GetTypeInner

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 93 · function

```
FAnimNextParamType FAnimNextParamType::GetTypeInner(EContainerType InContainerType)
```

AST · строки 93–192

```
95 Операция — using NonPtrParamType = std::remove_pointer_t<ParamType>;
97 Если (std::is_same_v<ParamType, bool>)
99   Возвращает FAnimNextParamType(EValueType::Bool, InContainerType)
101 Иначе
101   Если (std::is_same_v<ParamType, uint8>)
103     Возвращает FAnimNextParamType(EValueType::Byte, InContainerType)
105   Иначе
105     Если (std::is_same_v<ParamType, int32> || std::is_same_v<ParamType, int>)
107       Возвращает FAnimNextParamType(EValueType::Int32, InContainerType)
109     Иначе
109       Если (std::is_same_v<ParamType, int64>)
111         Возвращает FAnimNextParamType(EValueType::Int64, InContainerType)
113       Иначе
113         Если (std::is_same_v<ParamType, float>)
115           Возвращает FAnimNextParamType(EValueType::Float, InContainerType)
117         Иначе
117           Если (std::is_same_v<ParamType, double>)
119             Возвращает FAnimNextParamType(EValueType::Double, InContainerType)
121           Иначе
121             Если (std::is_same_v<ParamType, FName>)
123               Возвращает FAnimNextParamType(EValueType::Name, InContainerType)
125             Иначе
125               Если (std::is_same_v<ParamType, FString>)
127                 Возвращает FAnimNextParamType(EValueType::String, InContainerType)
129               Иначе
129                 Если (std::is_same_v<ParamType, FText>)
131                   Возвращает FAnimNextParamType(EValueType::Text, InContainerType)
133                 Иначе
133                   Если (TIsUEnumClass<ParamType>::Value)
135                     Возвращает FAnimNextParamType(EValueType::Enum, InContainerType, StaticEnum<ParamType>())
137                   Иначе
137                     Если (TModels<CStaticStructProvider, ParamType>::Value)
139                       Возвращает FAnimNextParamType(EValueType::Struct, InContainerType, ParamType::StaticStruct())
141                     Иначе
141                       Если (TModels<CBaseStructureProvider, ParamType>::Value)
143                         Возвращает FAnimNextParamType(EValueType::Struct, InContainerType, TBaseStructure<ParamType>::Get())
145                       Иначе
145                         Если (TModels<CStaticClassProvider, NonPtrParamType>::Value)
147                           Если (std::is_same_v<NonPtrParamType, UClass>)
149                             Возвращает FAnimNextParamType(EValueType::Class, InContainerType, UObject::StaticClass())
151                           Иначе
153                             Возвращает FAnimNextParamType(EValueType::Object, InContainerType, NonPtrParamType::StaticClass())
156                         Иначе
156                           Если (TIsTObjectPtr<ParamType>::Value)
158                             Если (std::is_same_v<ParamType, TObjectPtr<UClass>>)
160                               Возвращает FAnimNextParamType(EValueType::Class, InContainerType, UObject::StaticClass())
162                             Иначе
164                               Возвращает FAnimNextParamType(EValueType::Object, InContainerType, ParamType::ElementType::StaticClass())
167                           Иначе
167                             Если (TIsTSubclassOf<ParamType>::Value)
169                               Возвращает FAnimNextParamType(EValueType::Class, InContainerType, ParamType::ElementType::StaticClass())
171                             Иначе
171                               Если (UE::UAF::Private::TIsSoftObjectPtr<ParamType>::Value)
173                                 Возвращает FAnimNextParamType(EValueType::SoftObject, InContainerType, ParamType::ElementType::StaticClass())
175                               Иначе
175                                 Если (UE::UAF::Private::TIsSoftClassPtr<ParamType>::Value)
177                                   Возвращает FAnimNextParamType(EValueType::SoftClass, InContainerType, ParamType::ElementType::StaticClass())
179                                 Иначе
179                                   Если (std::is_same_v<ParamType, uint32>)
181                                     Возвращает FAnimNextParamType(EValueType::UInt32, InContainerType)
183                                   Иначе
183                                     Если (std::is_same_v<ParamType, uint64>)
185                                       Возвращает FAnimNextParamType(EValueType::UInt64, InContainerType)
187                                     Иначе
189                                       Операция — static_assert(sizeof(ParamType) == 0, "Type is not expressible as a FAnimNextParamType for available types.");
190                                       Возвращает FAnimNextParamType()
```

<a id="sym-337984"></a>

## FAnimNextParamType::IsValidObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 195 · prototype

```
UE_API bool FAnimNextParamType::IsValidObject() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336752)

Комментарий исходника

```
Helper function for IsValid
```

<a id="sym-337985"></a>

## FAnimNextParamType::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 200 · function

```
FAnimNextParamType FAnimNextParamType::GetType()
```

AST · строки 200–212

```
202 Операция — using NonConstType = std::remove_const_t<ParamType>;
204 Если (TIsTArray<NonConstType>::Value)
206   Возвращает GetTypeInner<typename NonConstType::ElementType>(EContainerType::Array)
208 Иначе
210   Возвращает GetTypeInner<NonConstType>(EContainerType::None)
```

<a id="sym-337986"></a>

## FAnimNextParamType::GetValueTypeObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 215 · function

```
const UObject * FAnimNextParamType::GetValueTypeObject() const
```

AST · строки 215–218

```
217 Возвращает ValueTypeObject
```

<a id="sym-337987"></a>

## FAnimNextParamType::GetValueType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 221 · function

```
EValueType FAnimNextParamType::GetValueType() const
```

AST · строки 221–224

```
223 Возвращает ValueType
```

<a id="sym-337988"></a>

## FAnimNextParamType::GetContainerType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 227 · function

```
EContainerType FAnimNextParamType::GetContainerType() const
```

AST · строки 227–230

```
229 Возвращает ContainerType
```

<a id="sym-337989"></a>

## FAnimNextParamType::GetSize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 237 · prototype

```
UE_API size_t FAnimNextParamType::GetSize() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336753)

Комментарий исходника

```
Helper function returning the size of the type.

@returns Size in bytes of the type.
```

<a id="sym-337990"></a>

## FAnimNextParamType::GetValueTypeSize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 245 · prototype

```
UE_API size_t FAnimNextParamType::GetValueTypeSize() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336754)

Комментарий исходника

```
Helper function returning the size of the value type.
This is identical to GetSize for non containers

@returns Size in bytes of the value type.
```

<a id="sym-337991"></a>

## FAnimNextParamType::GetAlignment

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 252 · prototype

```
UE_API size_t FAnimNextParamType::GetAlignment() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336755)

Комментарий исходника

```
Helper function returning the alignment of the type.

@returns Alignment of the type.
```

<a id="sym-337992"></a>

## FAnimNextParamType::GetValueTypeAlignment

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 260 · prototype

```
UE_API size_t FAnimNextParamType::GetValueTypeAlignment() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336756)

Комментарий исходника

```
Helper function returning the alignment of the value type.
This is identical to GetAlignment for non containers

@returns Alignment of the value type.
```

<a id="sym-337993"></a>

## FAnimNextParamType::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 263 · prototype

```
UE_API void FAnimNextParamType::ToString(FStringBuilderBase & InStringBuilder) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336757)

Комментарий исходника

```
Append a string representing this type to the supplied string builder
```

<a id="sym-337994"></a>

## FAnimNextParamType::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 266 · prototype

```
UE_API FString FAnimNextParamType::ToString() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336759)

Комментарий исходника

```
Get a string representing this type
```

<a id="sym-337995"></a>

## FAnimNextParamType::FromString

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 269 · prototype

```
UE_API FAnimNextParamType FAnimNextParamType::FromString(const FString & InString)
```

[Разбор связанной реализации](symbols-0337.md#sym-336760)

Комментарий исходника

```
Get a type from a string
```

<a id="sym-337996"></a>

## FAnimNextParamType::ToRigVMTemplateArgument

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 272 · prototype

```
UE_API FRigVMTemplateArgumentType FAnimNextParamType::ToRigVMTemplateArgument() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336748)

Комментарий исходника

```
Get a FRigVMTemplateArgumentType from this type
```

<a id="sym-337997"></a>

## FAnimNextParamType::FromRigVMTemplateArgument

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 275 · prototype

```
UE_API FAnimNextParamType FAnimNextParamType::FromRigVMTemplateArgument(const FRigVMTemplateArgumentType & RigVMType)
```

[Разбор связанной реализации](symbols-0337.md#sym-336750)

Комментарий исходника

```
Construct a parameter type from the passed in FRigVMTemplateArgumentType.
```

<a id="sym-337998"></a>

## FAnimNextParamType::FromProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 278 · prototype

```
UE_API FAnimNextParamType FAnimNextParamType::FromProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0337.md#sym-336751)

Комментарий исходника

```
Construct a parameter type from the passed in FProperty.
```

<a id="sym-337999"></a>

## FAnimNextParamType::FromPropertyBagPropertyDesc

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 281 · function

```
FAnimNextParamType FAnimNextParamType::FromPropertyBagPropertyDesc(const FPropertyBagPropertyDesc & InPropertyDesc)
```

AST · строки 281–285

```
283 Вызывает check(InPropertyDesc.ContainerTypes.Num() <= 1)
284 Возвращает FAnimNextParamType(InPropertyDesc.ValueType, InPropertyDesc.ContainerTypes.GetFirstContainerType(), InPropertyDesc.ValueTypeObject)
```

<a id="sym-338000"></a>

## operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Param/ParamType.h, строка 288 · function

```
bool operator ==(const FAnimNextParamType & InLHS,const FAnimNextParamType & InRHS)
```

AST · строки 288–291

```
290 Возвращает InLHS.ValueType == InRHS.ValueType && InLHS.ContainerType == InRHS.ContainerType && InLHS.ValueTypeObject == InRHS.ValueTypeObject
```

