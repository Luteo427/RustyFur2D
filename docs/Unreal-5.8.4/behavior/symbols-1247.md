# Записи 1246001–1247000

[По модулям](README.md) · [Предыдущий том](symbols-1246.md) · [Следующий том](symbols-1248.md)

<a id="sym-1246001"></a>

## FOptionalProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 653 · function

```
bool FOptionalProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 653–669

```
655 Если (!Super::LoadTypeName(Type, Tag))
657   Возвращает false
660 Объявляет — const UE::FPropertyTypeName ValueType = Type.GetParameter(0);
661 Объявляет — FField* Field = FField::TryConstruct(ValueType.GetName(), this, GetFName());
662 Если (FProperty* Property = CastField<FProperty>(Field); Property && Property->LoadTypeName(ValueType, Tag))
664   Записывает в ValueProperty значение Property
665   Возвращает true
667 Операция — delete Field
668 Возвращает false
```

<a id="sym-1246002"></a>

## FOptionalProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 671 · function

```
void FOptionalProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST · строки 671–680

```
673 Вызывает Super::SaveTypeName(Type)
675 Объявляет — const FProperty* LocalValueProperty = ValueProperty;
676 Вызывает check(LocalValueProperty)
677 Вызывает Type.BeginParameters()
678 Вызывает LocalValueProperty->SaveTypeName(Type)
679 Вызывает Type.EndParameters()
```

<a id="sym-1246003"></a>

## FOptionalProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 682 · function

```
bool FOptionalProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 682–692

```
684 Если (!Super::CanSerializeFromTypeName(Type))
686   Возвращает false
689 Объявляет — const FProperty* LocalValueProperty = ValueProperty;
690 Вызывает check(LocalValueProperty)
691 Возвращает LocalValueProperty->CanSerializeFromTypeName(Type.GetParameter(0))
```

<a id="sym-1246004"></a>

## FOptionalProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 694 · function

```
EPropertyVisitorControlFlow FOptionalProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 694–714

```
697 Записывает в Context.Path.Top().bContainsInnerProperties значение IsSet(Context.Data.PropertyData)
699 Объявляет — EPropertyVisitorControlFlow RetVal = Super::Visit(Context, InFunc);
701 Если (RetVal == EPropertyVisitorControlFlow::StepInto && IsSet(Context.Data.PropertyData))
703   Если (!IsSet(Context.Data.PropertyData))
706     Возвращает EPropertyVisitorControlFlow::StepOver
708   Вызывает checkf(ValueProperty, TEXT("Expecting a valid property value"))
710   Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(ValueProperty));
711   Записывает в RetVal значение ValueProperty->Visit(Context, InFunc)
713 Возвращает RetVal
```

<a id="sym-1246005"></a>

## FOptionalProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/PropertyOptional.cpp, строка 716 · function

```
void * FOptionalProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 716–724

```
718 Если (Info.Property == ValueProperty && IsSet(Data))
720   Возвращает Data
723 Возвращает nullptr
```

<a id="sym-1246006"></a>

## UE::FindPropertyByNameAndTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 17 · function

```
FProperty * UE::FindPropertyByNameAndTypeName(const UStruct * Struct,FName Name,FPropertyTypeName TypeName)
```

AST · строки 17–27

```
19 Цикл — for (FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
21   Если (Property->GetFName() == Name && Property->CanSerializeFromTypeName(TypeName))
23     Возвращает Property
26 Возвращает nullptr
```

<a id="sym-1246007"></a>

## UE::FindStructFromProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 29 · function

```
const UStruct * UE::FindStructFromProperty(const FProperty * Property)
```

AST · строки 29–36

```
31 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(Property))
33   Возвращает StructProperty->Struct
35 Возвращает nullptr
```

<a id="sym-1246008"></a>

## UE::TryResolvePropertyPath

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 38 · function

```
FPropertyValueInContainer UE::TryResolvePropertyPath(const FPropertyPathName & Path,UObject * Object)
```

AST · строки 38–42

```
40 Объявляет — FPropertyPathNameResolver Resolver(Path, Object);
41 Возвращает Resolver.Value
```

<a id="sym-1246009"></a>

## UE::FPropertyPathNameResolver::FPropertyPathNameResolver

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 44 · function

```
UE::FPropertyPathNameResolver::FPropertyPathNameResolver(const FPropertyPathName & Path,UObject * Object)
```

AST · строки 44–49

```
45 Инициализирует — : Path(Path) , Object(Object)
48 Вызывает Resolve()
```

<a id="sym-1246010"></a>

## UE::FPropertyPathNameResolver::Next

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 51 · function

```
FPropertyPathNameResolver & UE::FPropertyPathNameResolver::Next()
```

Границы Ctags · строки 51–97

```
53 Цикл с условием — while (!ActiveContainerIterators.IsEmpty())
55   Объявляет — FContainerIterator& Info = ActiveContainerIterators.Last();
56   Операция — ++Info.CurIndex
57   Если (Info.Property->ArrayDim > 1)
59     Если (Info.CurIndex < Info.Property->ArrayDim)
61       Возвращает Resolve()
64   Иначе
66     Объявляет — void* DataPtr = Info.Property->ContainerPtrToValuePtr<uint8>(Info.NextContainer);
67     Если (const FArrayProperty* AsArrayProperty = CastField<FArrayProperty>(Info.Property))
69       Объявляет — FScriptArrayHelper Helper(AsArrayProperty, DataPtr);
70       Если (Info.CurIndex < Helper.Num())
72         Возвращает Resolve()
75     Иначе
75       Если (const FSetProperty* AsSetProperty = CastField<FSetProperty>(Info.Property))
77         Объявляет — FScriptSetHelper Helper(AsSetProperty, DataPtr);
78         Если (Info.CurIndex < Helper.Num())
80           Возвращает Resolve()
83       Иначе
83         Если (const FMapProperty* AsMapProperty = CastField<FMapProperty>(Info.Property))
85           Объявляет — FScriptMapHelper Helper(AsMapProperty, DataPtr);
86           Если (Info.CurIndex < Helper.Num())
88             Возвращает Resolve()
93   Вызывает ActiveContainerIterators.Pop()
95 Записывает в Value значение {}
96 Возвращает *this
```

<a id="sym-1246011"></a>

## UE::FPropertyPathNameResolver::BuildChangeEvent

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 99 · function

```
bool UE::FPropertyPathNameResolver::BuildChangeEvent(TSharedPtr<FPropertyChangedChainEvent> & OutEvent,int32 ChangeType)
```

AST · строки 99–125

```
101 Если (Value)
103   Вызывает EventArrayIndices.Empty()
104   Вызывает EventArrayIndices.Emplace()
105   Цикл — for (int32 PathIndex = 0, SegmentCount = Path.GetSegmentCount(); PathIndex < SegmentCount; ++PathIndex)
107     Объявляет — FPropertyPathNameSegment Segment = Path.GetSegment(PathIndex);
108     Если (Segment.Index != INDEX_NONE)
110       Вызывает EventArrayIndices[0].Add(Segment.Name.ToString(), Segment.Index)
113   Перебор — for (const FContainerIterator& WildcardInfo : ActiveContainerIterators)
115     Вызывает EventArrayIndices[0].Add(WildcardInfo.Property->GetName(), WildcardInfo.CurIndex)
118   Объявляет — FPropertyChangedEvent InnerEvent(const_cast<FProperty*>(Value.Property), ChangeType, { Object });
119   Записывает в InnerEvent.ObjectIteratorIndex значение 0
120   Записывает в OutEvent значение MakeShared<FPropertyChangedChainEvent>(EventChain, InnerEvent)
121   Вызывает OutEvent->SetArrayIndexPerObject(EventArrayIndices)
122   Возвращает true
124 Возвращает false
```

<a id="sym-1246012"></a>

## UE::FPropertyPathNameResolver::Reset

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 127 · function

```
void UE::FPropertyPathNameResolver::Reset()
```

AST · строки 127–131

```
129 Вызывает ActiveContainerIterators.Reset()
130 Вызывает Resolve()
```

<a id="sym-1246013"></a>

## UE::FPropertyPathNameResolver::Resolve

Source/Runtime/CoreUObject/Private/UObject/PropertyPathFunctions.cpp, строка 133 · function

```
FPropertyPathNameResolver & UE::FPropertyPathNameResolver::Resolve()
```

Границы Ctags · строки 133–325

```
135 Объявляет — const UStruct* NextStruct;
136 Объявляет — void* NextContainer;
137 Объявляет — int32 PathIndex;
138 Если (ActiveContainerIterators.IsEmpty())
140   Записывает в NextStruct значение Object ? Object->GetClass() : nullptr
141   Записывает в NextContainer значение Object
142   Записывает в PathIndex значение 0
143   Вызывает EventChain.Empty()
144   Вызывает ContainerValues.Reset()
146 Иначе
149   Записывает в NextStruct значение ActiveContainerIterators.Last().NextStruct
150   Записывает в NextContainer значение ActiveContainerIterators.Last().NextContainer
151   Записывает в PathIndex значение ActiveContainerIterators.Last().PathIndex
152   Цикл с условием — while (EventChain.Num() > ActiveContainerIterators.Last().ChainLength)
154     Вызывает EventChain.RemoveNode(EventChain.GetTail())
156   Объявляет — int32 NewContainerValuesNum = ActiveContainerIterators.Last().ContainerValuesNum;
157   Если (ContainerValues.Num() > NewContainerValuesNum)
159     Вызывает ContainerValues.RemoveAt(NewContainerValuesNum, ContainerValues.Num() - NewContainerValuesNum, EAllowShrinking::No)
164 Цикл — for (const int32 SegmentCount = Path.GetSegmentCount(); PathIndex < SegmentCount; ++PathIndex)
167   Если (!NextStruct || !NextContainer)
169     Записывает в Value значение {}
170     Возвращает *this
173   Объявляет — FPropertyPathNameSegment Segment = Path.GetSegment(PathIndex);
174   Объявляет — const FProperty* Property = FindPropertyByNameAndTypeName(NextStruct, Segment.Name, Segment.Type);
176   Если (!Property)
178     Записывает в Value значение {}
179     Возвращает *this
183   Если (PathIndex < SegmentCount - 1)
185     Если (Segment.Index == INDEX_NONE)
187       Если (!ActiveContainerIterators.IsEmpty() && ActiveContainerIterators.Last().PathIndex == PathIndex)
190         Записывает в Segment.Index значение ActiveContainerIterators.Last().CurIndex
192       Иначе
192         Если (Property->ArrayDim > 1 || Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>() || Property->IsA<FMapProperty>())
194           Записывает в Segment.Index значение 0
195           Вызывает ActiveContainerIterators.Emplace(PathIndex, Property, NextContainer, NextStruct, EventChain.Num(), ContainerValues.Num(), Segment.Index)
200   Если (Value)
202     Вызывает ContainerValues.Push(Value)
204   Записывает в Value.Property значение Property
205   Записывает в Value.Struct значение NextStruct
206   Записывает в Value.Container значение NextContainer
207   Записывает в Value.ArrayIndex значение 0
210   Если (Property->ArrayDim > 1)
212     Если (Segment.Index < 0 || Segment.Index >= Property->ArrayDim)
214       Записывает в Value значение {}
215       Возвращает *this
217     Записывает в Value.ArrayIndex значение Segment.Index
221   Записывает в NextStruct значение FindStructFromProperty(Property)
222   Записывает в NextContainer значение Property->ContainerPtrToValuePtr<uint8>(NextContainer, Value.ArrayIndex)
225   Если (const FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
227     Объявляет — FOptionalPropertyLayout OptionalHelper(OptionalProperty->GetValueProperty());
228     Записывает в NextStruct значение FindStructFromProperty(OptionalHelper.GetValueProperty())
229     Записывает в NextContainer значение OptionalHelper.GetValuePointerForReadOrReplaceIfSet(NextContainer)
230     Если (!NextContainer && PathIndex < SegmentCount - 1)
232       Возвращает Next()
236   Вызывает EventChain.AddTail(const_cast<FProperty*>(Value.Property))
239   Если (Property->ArrayDim > 1 || Segment.Index == INDEX_NONE)
241     Переходит к следующей итерации — continue;
245   Записывает в Value.Struct значение nullptr
247   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
249     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, NextContainer);
250     Если (!ArrayHelper.IsValidIndex(Segment.Index))
252       Возвращает Next()
255     Записывает в NextStruct значение FindStructFromProperty(ArrayProperty->Inner)
256     Записывает в NextContainer значение ArrayHelper.GetRawPtr(Segment.Index)
257     Записывает в Value.Property значение ArrayProperty->Inner
258     Записывает в Value.Container значение NextContainer
260   Иначе
260     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
262       Объявляет — FScriptSetHelper SetHelper(SetProperty, NextContainer);
263       Записывает в NextStruct значение FindStructFromProperty(SetProperty->ElementProp)
264       Записывает в NextContainer значение SetHelper.FindNthElementPtr(Segment.Index)
265       Если (!NextContainer)
267         Возвращает Next()
269       Записывает в Value.Property значение SetProperty->ElementProp
270       Записывает в Value.Container значение NextContainer
272     Иначе
272       Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
274         Объявляет — FScriptMapHelper MapHelper(MapProperty, NextContainer);
275         Если (++PathIndex == SegmentCount)
277           Записывает в Value значение {}
278           Возвращает *this
282         Объявляет — const FPropertyPathNameSegment MapSegment = Path.GetSegment(PathIndex);
283         Если (!MapSegment.Type.IsEmpty() || MapSegment.Index != INDEX_NONE)
285           Записывает в Value значение {}
286           Возвращает *this
289         Если (MapSegment.Name == NAME_Key)
291           Записывает в NextStruct значение FindStructFromProperty(MapProperty->KeyProp)
292           Записывает в NextContainer значение MapHelper.FindNthKeyPtr(Segment.Index)
293           Если (!NextContainer)
295             Возвращает Next()
297           Записывает в Value.Property значение MapProperty->KeyProp
299         Иначе
299           Если (MapSegment.Name == NAME_Value)
301             Записывает в NextStruct значение FindStructFromProperty(MapProperty->ValueProp)
302             Записывает в NextContainer значение MapHelper.FindNthValuePtr(Segment.Index)
303             Если (!NextContainer)
305               Возвращает Next()
307             Записывает в Value.Property значение MapProperty->ValueProp
309           Иначе
311             Записывает в Value значение {}
312             Возвращает *this
316         Записывает в Value.Container значение MapHelper.FindNthPairPtr(Segment.Index)
318       Иначе
320         Записывает в Value значение {}
321         Возвращает *this
324 Возвращает *this
```

<a id="sym-1246014"></a>

## UE::FPropertyPathName::FSegment::operator ==

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 15 · function

```
bool UE::FPropertyPathName::FSegment::operator ==(const FSegment & Segment) const
```

Границы Ctags · строки 15–18

```
17 Возвращает NameWithIndex == Segment.NameWithIndex && Type == Segment.Type
```

<a id="sym-1246015"></a>

## UE::FPropertyPathName::FSegment::operator <

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 20 · function

```
bool UE::FPropertyPathName::FSegment::operator <(const FSegment & Segment) const
```

Границы Ctags · строки 20–23

```
22 Возвращает Compare(Segment) < 0
```

<a id="sym-1246016"></a>

## UE::FPropertyPathName::FSegment::Compare

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 25 · function

```
int32 UE::FPropertyPathName::FSegment::Compare(const FSegment & Segment) const
```

Границы Ctags · строки 25–32

```
27 Если (int32 CompareNameWithIndex = NameWithIndex.Compare(Segment.NameWithIndex))
29   Возвращает CompareNameWithIndex
31 Возвращает (Type == Segment.Type) ? 0 : (Type < Segment.Type ? -1 : 1)
```

<a id="sym-1246017"></a>

## UE::FPropertyPathName::operator ==

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 34 · function

```
bool UE::FPropertyPathName::operator ==(const FPropertyPathName & Path) const
```

AST · строки 34–51

```
36 Объявляет — const int32 SegmentCount = Segments.Num();
37 Если (SegmentCount != Path.Segments.Num())
39   Возвращает false
42 Цикл — for (int32 SegmentIndex = SegmentCount - 1; SegmentIndex >= 0; --SegmentIndex)
44   Если (!(Segments[SegmentIndex] == Path.Segments[SegmentIndex]))
46     Возвращает false
50 Возвращает true
```

<a id="sym-1246018"></a>

## UE::FPropertyPathName::operator <

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 53 · function

```
bool UE::FPropertyPathName::operator <(const FPropertyPathName & Path) const
```

AST · строки 53–68

```
55 Объявляет — const int32 SegmentCountA = Segments.Num();
56 Объявляет — const int32 SegmentCountB = Path.Segments.Num();
57 Объявляет — const int32 SegmentCountMin = FPlatformMath::Min(SegmentCountA, SegmentCountB);
59 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < SegmentCountMin; ++SegmentIndex)
61   Если (const int32 Compare = Segments[SegmentIndex].Compare(Path.Segments[SegmentIndex]))
63     Возвращает Compare < 0
67 Возвращает SegmentCountA < SegmentCountB
```

<a id="sym-1246019"></a>

## UE::FPropertyPathName::ToString

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 70 · function

```
void UE::FPropertyPathName::ToString(FStringBuilderBase & Out,FStringView Separator) const
```

AST · строки 70–97

```
72 Объявляет — bool bFirst = true;
73 Перебор — for (const FSegment& Segment : Segments)
75   Если (bFirst)
77     Записывает в bFirst значение false
79   Иначе
81     Вызывает Out.Append(Separator)
84   Объявляет — FPropertyPathNameSegment UnpackedSegment = Segment.Unpack();
85   Операция — Out << UnpackedSegment.Name
87   Если (const int32 Index = UnpackedSegment.Index; Index != INDEX_NONE)
89     Операция — Out << TEXT('[') << Index << TEXT(']')
92   Если (!UnpackedSegment.Type.IsEmpty())
94     Операция — Out << TEXTVIEW(" (") << UnpackedSegment.Type << TEXT(')')
```

<a id="sym-1246020"></a>

## UE::FPropertyPathName::ToJsonValue

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 99 · function

```
TSharedRef<FJsonValue> UE::FPropertyPathName::ToJsonValue() const
```

AST · строки 99–109

```
101 Объявляет — TArray<TSharedPtr<FJsonValue>> PathArray;
102 Перебор — for (const FSegment& Segment : Segments)
104   Объявляет — FPropertyPathNameSegment UnpackedSegment = Segment.Unpack();
105   Вызывает PathArray.Add(UnpackedSegment.ToJsonValue())
108 Возвращает StaticCastSharedRef<FJsonValue>(MakeShared<FJsonValueArray>(PathArray))
```

<a id="sym-1246021"></a>

## UE::FPropertyPathName::FromJsonValue

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 111 · function

```
bool UE::FPropertyPathName::FromJsonValue(const TSharedPtr<FJsonValue> & JsonValue,FPropertyPathName & OutPath)
```

AST · строки 111–131

```
113 Объявляет — TArray<TSharedPtr<FJsonValue>>* PathArray = nullptr;
114 Если (JsonValue && JsonValue->TryGetArray(PathArray) && PathArray)
116   Перебор — for (TSharedPtr<FJsonValue> SegmentValue : *PathArray)
118     Объявляет — FPropertyPathNameSegment UnpackedSegment;
119     Если (FPropertyPathNameSegment::FromJsonValue(SegmentValue, UnpackedSegment))
121       Вызывает OutPath.Segments.Add(FSegment::Pack(UnpackedSegment))
123     Иначе
125       Возвращает false
128   Возвращает true
130 Возвращает false
```

<a id="sym-1246022"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 133 · function

```
uint32 UE::GetTypeHash(const FPropertyPathName & Path)
```

AST · строки 133–142

```
135 Объявляет — uint32 Hash = 0;
136 Перебор — for (const FPropertyPathName::FSegment& Segment : Path.Segments)
138   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Segment.NameWithIndex))
139   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Segment.Type))
141 Возвращает Hash
```

<a id="sym-1246023"></a>

## UE::FPropertyPathNameSegment::ToJsonValue

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 144 · function

```
TSharedRef<FJsonValue> UE::FPropertyPathNameSegment::ToJsonValue() const
```

AST · строки 144–154

```
146 Объявляет — TSharedRef<FJsonObject> Result = MakeShared<FJsonObject>();
147 Вызывает Result->SetStringField(TEXT("Name"), Name.ToString())
148 Вызывает Result->SetStringField(TEXT("Type"), *WriteToString<128>(Type))
149 Если (Index != INDEX_NONE)
151   Вызывает Result->SetNumberField(TEXT("Index"), Index)
153 Возвращает StaticCastSharedRef<FJsonValue>(MakeShared<FJsonValueObject>(Result))
```

<a id="sym-1246024"></a>

## UE::FPropertyPathNameSegment::FromJsonValue

Source/Runtime/CoreUObject/Private/UObject/PropertyPathName.cpp, строка 156 · function

```
bool UE::FPropertyPathNameSegment::FromJsonValue(const TSharedPtr<FJsonValue> & JsonValue,FPropertyPathNameSegment & OutSegment)
```

AST · строки 156–192

```
158 Объявляет — TSharedPtr<FJsonObject>* AsObject = nullptr;
159 Если (!JsonValue || !JsonValue->TryGetObject(AsObject) || !AsObject || !AsObject->IsValid())
161   Возвращает false
165 Объявляет — FString Name;
166 Если (!(*AsObject)->TryGetStringField(TEXT("Name"), Name))
168   Возвращает false
170 Записывает в OutSegment.Name значение FName(Name)
173 Объявляет — FString Type;
174 Если (!(*AsObject)->TryGetStringField(TEXT("Type"), Type))
176   Возвращает false
178 Объявляет — FPropertyTypeNameBuilder Builder;
179 Если (!Builder.TryParse(Type))
181   Возвращает false
183 Записывает в OutSegment.Type значение Builder.Build()
187 Если (!(*AsObject)->TryGetNumberField(TEXT("Index"), OutSegment.Index))
189   Записывает в OutSegment.Index значение INDEX_NONE
191 Возвращает true
```

<a id="sym-1246025"></a>

## UE::FPropertyPathNameTree::Empty

Source/Runtime/CoreUObject/Private/UObject/PropertyPathNameTree.cpp, строка 12 · function

```
void UE::FPropertyPathNameTree::Empty()
```

Передаёт управление Nodes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Nodes.Empty()
```

<a id="sym-1246026"></a>

## UE::FPropertyPathNameTree::Add

Source/Runtime/CoreUObject/Private/UObject/PropertyPathNameTree.cpp, строка 17 · function

```
FPropertyPathNameTree::FNode UE::FPropertyPathNameTree::Add(const FPropertyPathName & Path,int32 StartIndex)
```

AST · строки 17–34

```
19 Если (const int32 SegmentCount = Path.GetSegmentCount(); StartIndex < SegmentCount)
21   Объявляет — FPropertyPathNameSegment Segment = Path.GetSegment(StartIndex);
22   Объявляет — FValue& Child = Nodes.FindOrAdd({Segment.Name, Segment.Type});
23   Если (++StartIndex < SegmentCount)
25     Если (!Child.SubTree)
27       Записывает в Child.SubTree значение MakeUnique<FPropertyPathNameTree>()
29     Возвращает Child.SubTree->Add(Path, StartIndex)
31   Возвращает {&Child}
33 Возвращает {}
```

<a id="sym-1246027"></a>

## UE::FPropertyPathNameTree::Remove

Source/Runtime/CoreUObject/Private/UObject/PropertyPathNameTree.cpp, строка 36 · function

```
bool UE::FPropertyPathNameTree::Remove(const FPropertyPathName & Path,int32 StartIndex)
```

AST · строки 36–60

```
38 Если (const int32 SegmentCount = Path.GetSegmentCount(); StartIndex < SegmentCount)
40   Объявляет — FPropertyPathNameSegment Segment = Path.GetSegment(StartIndex);
41   Если (FValue* Child = Nodes.Find({ Segment.Name, Segment.Type }))
43     Если (++StartIndex >= SegmentCount)
45       Вызывает Nodes.Remove({ Segment.Name, Segment.Type })
46       Возвращает true
48     Иначе
48       Если (Child->SubTree && Child->SubTree->Remove(Path, StartIndex))
51         Если (Child->Tag.Name.IsNone() && Child->SubTree->Nodes.IsEmpty())
53           Вызывает Nodes.Remove({ Segment.Name, Segment.Type })
55         Возвращает true
59 Возвращает false
```

<a id="sym-1246028"></a>

## UE::FPropertyPathNameTree::Find

Source/Runtime/CoreUObject/Private/UObject/PropertyPathNameTree.cpp, строка 62 · function

```
FPropertyPathNameTree::FNode UE::FPropertyPathNameTree::Find(const FPropertyPathName & Path,int32 StartIndex)
```

AST · строки 62–80

```
64 Если (const int32 SegmentCount = Path.GetSegmentCount(); StartIndex < SegmentCount)
66   Объявляет — FPropertyPathNameSegment Segment = Path.GetSegment(StartIndex);
67   Если (FValue* Child = Nodes.Find({Segment.Name, Segment.Type}))
69     Если (++StartIndex >= SegmentCount)
71       Возвращает {Child}
73     Если (Child->SubTree)
75       Возвращает Child->SubTree->Find(Path, StartIndex)
79 Возвращает {}
```

<a id="sym-1246029"></a>

## UE::FPropertyPathNameTree::FNode::SetTag

Source/Runtime/CoreUObject/Private/UObject/PropertyPathNameTree.cpp, строка 82 · function

```
void UE::FPropertyPathNameTree::FNode::SetTag(const FPropertyTag & Tag)
```

Границы Ctags · строки 82–102

```
84 Если (FValue* LocalValue = const_cast<FValue*>(Value))
86   Если (LocalValue->Tag.Name.IsNone())
89     Записывает в LocalValue->Tag значение Tag
90     Записывает в LocalValue->Tag.Size значение 0
91     Записывает в LocalValue->Tag.ArrayIndex значение INDEX_NONE
92     Записывает в LocalValue->Tag.SizeOffset значение INDEX_NONE
93     Записывает в LocalValue->Tag.BoolVal значение 0
95   Иначе
97     Вызывает ensureMsgf(LocalValue->Tag.GetType() == Tag.GetType() && LocalValue->Tag.SerializeType == Tag.SerializeType, TEXT("Tag mismatch in property path name tree for property %s of type %s."), *WriteToString<32>(Tag.Name), *WriteToString<64>(Tag.GetType()))
```

<a id="sym-1246030"></a>

## UE::AppendHash

Source/Runtime/CoreUObject/Private/UObject/PropertyPathNameTree.cpp, строка 104 · function

```
void UE::AppendHash(FBlake3 & Builder,const FPropertyPathNameTree & Tree)
```

AST · строки 104–126

```
106 Объявляет — TArray<FPropertyPathNameTree::FKey, TInlineAllocator<16>> Keys;
107 Вызывает Tree.Nodes.GetKeys(Keys)
108 Вызывает Keys.Sort()
110 Перебор — for (const FPropertyPathNameTree::FKey& Key : Keys)
112   Вызывает AppendHash(Builder, Key.Name)
113   Вызывает AppendHash(Builder, Key.Type)
115   Объявляет — const FPropertyPathNameTree::FValue& Value = Tree.Nodes.FindChecked(Key);
118   Вызывает Builder.Update(&Value.Tag.PropertyGuid, sizeof(Value.Tag.PropertyGuid))
119   Вызывает Builder.Update(&Value.Tag.SerializeType, sizeof(Value.Tag.SerializeType))
121   Если (Value.SubTree)
123     Вызывает AppendHash(Builder, *Value.SubTree)
```

<a id="sym-1246031"></a>

## UProperty::UProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 34 · function

```
UProperty::UProperty(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–41

```
35 Инициализирует — : UField(ObjectInitializer) , ArrayDim(1) #if WITH_EDITORONLY_DATA , AssociatedField(nullptr)
40 Пустое тело функции.
```

<a id="sym-1246032"></a>

## UProperty::UProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 43 · function

```
UProperty::UProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 43–52

```
44 Инициализирует — : UField(FObjectInitializer::Get()) , ArrayDim(1) , PropertyFlags(InFlags) , Offset_Internal(InOffset) #if WITH_EDITORONLY_DATA , AssociatedField(nullptr)
51 Пустое тело функции.
```

<a id="sym-1246033"></a>

## UProperty::UProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 54 · function

```
UProperty::UProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 54–63

```
55 Инициализирует — : UField(ObjectInitializer) , ArrayDim(1) , PropertyFlags(InFlags) , Offset_Internal(InOffset) #if WITH_EDITORONLY_DATA , AssociatedField(nullptr)
62 Пустое тело функции.
```

<a id="sym-1246034"></a>

## UProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 68 · function

```
void UProperty::Serialize(FArchive & Ar)
```

AST · строки 68–104

```
71 Ветка препроцессора — #if WITH_EDITORONLY_DATA
72   Вызывает check( !Ar.IsFilterEditorOnly() || !IsEditorOnlyProperty() )
75 Вызывает Super::Serialize( Ar )
77 Объявляет — EPropertyFlags SaveFlags = PropertyFlags & ~CPF_ComputedFlags;
79 Операция — Ar << ArrayDim << (uint64&)SaveFlags
80 Если (Ar.IsLoading())
82   Записывает в PropertyFlags значение (SaveFlags & ~CPF_ComputedFlags) | (PropertyFlags & CPF_ComputedFlags)
85 Если (FPlatformProperties::HasEditorOnlyData() == false)
88   Вызывает check( !IsEditorOnlyProperty() )
91 Операция — Ar << RepNotifyFunc
93 Если ( Ar.IsLoading() )
95   Записывает в Offset_Internal значение 0
96   Записывает в DestructorLinkNext значение NULL
99 Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
100 Если (Ar.IsSaving() || Ar.CustomVer(FReleaseObjectVersion::GUID) >= FReleaseObjectVersion::PropertiesSerializeRepCondition)
102   Операция — Ar << BlueprintReplicationCondition
```

<a id="sym-1246035"></a>

## UProperty::GetAssociatedFField

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 107 · function

```
FField * UProperty::GetAssociatedFField()
```

AST · строки 107–110

```
109 Возвращает AssociatedField
```

<a id="sym-1246036"></a>

## UProperty::SetAssociatedFField

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 112 · function

```
void UProperty::SetAssociatedFField(FField * InField)
```

AST · строки 112–116

```
114 Вызывает checkf(!AssociatedField || !InField || AssociatedField == InField, TEXT("Setting new associated field for %s but it already has %s associated with it"), *GetPathName(), *AssociatedField->GetPathName())
115 Записывает в AssociatedField значение InField
```

<a id="sym-1246037"></a>

## UEnumProperty::UEnumProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 123 · function

```
UEnumProperty::UEnumProperty(const FObjectInitializer & ObjectInitializer,UEnum * InEnum)
```

AST · строки 123–129

```
124 Инициализирует — : UProperty(ObjectInitializer) , Enum(InEnum)
128 Записывает в UnderlyingProp значение nullptr
```

<a id="sym-1246038"></a>

## UEnumProperty::UEnumProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 131 · function

```
UEnumProperty::UEnumProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UEnum * InEnum)
```

AST · строки 131–137

```
132 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags | CPF_HasGetValueTypeHash) , Enum(InEnum)
136 Записывает в UnderlyingProp значение nullptr
```

<a id="sym-1246039"></a>

## UEnumProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 139 · function

```
void UEnumProperty::Serialize(FArchive & Ar)
```

AST · строки 139–152

```
141 Вызывает Super::Serialize(Ar)
142 Операция — Ar << Enum
143 Если (Enum != nullptr)
145   Вызывает Ar.Preload(Enum)
147 Операция — Ar << UnderlyingProp
148 Если (UnderlyingProp != nullptr)
150   Вызывает Ar.Preload(UnderlyingProp)
```

<a id="sym-1246040"></a>

## UArrayProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 154 · function

```
void UArrayProperty::Serialize(FArchive & Ar)
```

AST · строки 154–159

```
156 Вызывает Super::Serialize(Ar)
157 Операция — Ar << Inner
158 Вызывает checkSlow(Inner || HasAnyFlags(RF_ClassDefaultObject) || !IsValidChecked(this))
```

<a id="sym-1246041"></a>

## UObjectPropertyBase::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 166 · function

```
void UObjectPropertyBase::BeginDestroy()
```

AST · строки 166–176

```
168 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
169   Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(PropertyClass))
171     Вызывает PlaceholderClass->RemoveReferencingProperty(this)
175 Вызывает Super::BeginDestroy()
```

<a id="sym-1246042"></a>

## UObjectPropertyBase::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 178 · function

```
void UObjectPropertyBase::Serialize(FArchive & Ar)
```

AST · строки 178–192

```
180 Вызывает Super::Serialize(Ar)
181 Операция — Ar << PropertyClass
183 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
184   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
186     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(PropertyClass))
188       Вызывает PlaceholderClass->AddReferencingProperty(this)
```

<a id="sym-1246043"></a>

## UObjectPropertyBase::SetPropertyClass

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 195 · function

```
void UObjectPropertyBase::SetPropertyClass(UClass * NewPropertyClass)
```

AST · строки 195–207

```
197 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewPropertyClass))
199   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
202 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(PropertyClass))
204   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
206 Записывает в PropertyClass значение NewPropertyClass
```

<a id="sym-1246044"></a>

## UBoolProperty::UBoolProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 212 · function

```
UBoolProperty::UBoolProperty(const FObjectInitializer & ObjectInitializer)
```

AST · строки 212–220

```
213 Инициализирует — : UProperty(ObjectInitializer) , FieldSize(0) , ByteOffset(0) , ByteMask(1) , FieldMask(1)
219 Вызывает SetBoolSize(1, false, 1)
```

<a id="sym-1246045"></a>

## UBoolProperty::UBoolProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 222 · function

```
UBoolProperty::UBoolProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,uint32 InBitMask,uint32 InElementSize,bool bIsNativeBool)
```

AST · строки 222–230

```
223 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InFlags | CPF_HasGetValueTypeHash) , FieldSize(0) , ByteOffset(0) , ByteMask(1) , FieldMask(1)
229 Вызывает SetBoolSize(InElementSize, bIsNativeBool, InBitMask)
```

<a id="sym-1246046"></a>

## UBoolProperty::UBoolProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 232 · function

```
UBoolProperty::UBoolProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,uint32 InBitMask,uint32 InElementSize,bool bIsNativeBool)
```

AST · строки 232–240

```
233 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags | CPF_HasGetValueTypeHash) , FieldSize(0) , ByteOffset(0) , ByteMask(1) , FieldMask(1)
239 Вызывает SetBoolSize(InElementSize, bIsNativeBool, InBitMask)
```

<a id="sym-1246047"></a>

## UBoolProperty::SetBoolSize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 242 · function

```
void UBoolProperty::SetBoolSize(const uint32 InSize,const bool bIsNativeBool,const uint32 InBitMask)
```

AST · строки 242–272

```
244 Если (bIsNativeBool)
246   Обновляет PropertyFlags операцией |= с (CPF_IsPlainOldData | CPF_NoDestructor | CPF_ZeroConstructor)
248 Иначе
250   Обновляет PropertyFlags операцией &= с ~(CPF_IsPlainOldData | CPF_ZeroConstructor)
251   Обновляет PropertyFlags операцией |= с CPF_NoDestructor
253 Объявляет — uint32 TestBitmask = InBitMask ? InBitMask : 1;
254 Записывает в ElementSize значение InSize
255 Записывает в FieldSize значение (uint8)ElementSize
256 Записывает в ByteOffset значение 0
257 Если (bIsNativeBool)
259   Записывает в ByteMask значение true
260   Записывает в FieldMask значение 255
262 Иначе
265   Цикл — for (ByteOffset = 0; ByteOffset < InSize && ((ByteMask = *((uint8*)&TestBitmask + ByteOffset)) == 0); ByteOffset++)
265     Операция — ;
266   Записывает в FieldMask значение ByteMask
268 Вызывает check((int32)FieldSize == ElementSize)
269 Вызывает check(ElementSize != 0)
270 Вызывает check(FieldMask != 0)
271 Вызывает check(ByteMask != 0)
```

<a id="sym-1246048"></a>

## UBoolProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 275 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UBoolProperty::Serialize(FArchive & Ar)
```

AST · строки 275–296

```
277 Вызывает Super::Serialize(Ar)
280 Объявляет — uint8 BoolSize = (uint8)ElementSize;
281 Операция — Ar << BoolSize
282 Объявляет — uint8 NativeBool = false;
283 Если (Ar.IsLoading())
285   Операция — Ar << NativeBool
286   Если (IsValidChecked(this))
288     Вызывает SetBoolSize(BoolSize, !!NativeBool)
291 Иначе
293   Записывает в NativeBool значение (!HasAnyFlags(RF_ClassDefaultObject) && IsValidChecked(this) && Ar.IsSaving()) ? (IsNativeBool() ? 1 : 0) : 0
294   Операция — Ar << NativeBool
```

<a id="sym-1246049"></a>

## UByteProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 299 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UByteProperty::Serialize(FArchive & Ar)
```

AST · строки 299–307

```
301 Вызывает Super::Serialize(Ar)
302 Операция — Ar << Enum
303 Если (Enum != nullptr)
305   Вызывает Ar.Preload(Enum)
```

<a id="sym-1246050"></a>

## UClassProperty::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 309 · function

```
void UClassProperty::BeginDestroy()
```

AST · строки 309–319

```
311 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
312   Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
314     Вызывает PlaceholderClass->RemoveReferencingProperty(this)
318 Вызывает Super::BeginDestroy()
```

<a id="sym-1246051"></a>

## UClassProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 321 · function

```
void UClassProperty::Serialize(FArchive & Ar)
```

AST · строки 321–347

```
323 Вызывает Super::Serialize(Ar)
324 Операция — Ar << MetaClass
326 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
327   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
329     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
331       Вызывает PlaceholderClass->AddReferencingProperty(this)
336 Если (!(MetaClass || HasAnyFlags(RF_ClassDefaultObject)))
341   Объявляет — UClass* TestClass = dynamic_cast<UClass*>(GetOwnerStruct());
342   Если (TestClass && TestClass->HasAllClassFlags(CLASS_Native) && !TestClass->HasAllClassFlags(CLASS_NewerVersionExists) && (TestClass->GetOutermost() != GetTransientPackage()))
344     Вызывает checkf(false, TEXT("Class property tried to serialize a missing class.  Did you remove a native class and not fully recompile?"))
```

<a id="sym-1246052"></a>

## UClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 350 · function

```
void UClassProperty::SetMetaClass(UClass * NewMetaClass)
```

AST · строки 350–362

```
352 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewMetaClass))
354   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
357 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
359   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
361 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1246053"></a>

## UDelegateProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 365 · function

```
void UDelegateProperty::Serialize(FArchive & Ar)
```

AST · строки 365–379

```
367 Вызывает Super::Serialize(Ar)
368 Операция — Ar << SignatureFunction
370 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
371   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
373     Если (auto PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(SignatureFunction))
375       Вызывает PlaceholderFunc->AddReferencingProperty(this)
```

<a id="sym-1246054"></a>

## UDelegateProperty::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 381 · function

```
void UDelegateProperty::BeginDestroy()
```

AST · строки 381–391

```
383 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
384   Если (auto PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(SignatureFunction))
386     Вызывает PlaceholderFunc->RemoveReferencingProperty(this)
390 Вызывает Super::BeginDestroy()
```

<a id="sym-1246055"></a>

## UInterfaceProperty::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 397 · function

```
void UInterfaceProperty::BeginDestroy()
```

AST · строки 397–407

```
399 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
400   Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(InterfaceClass))
402     Вызывает PlaceholderClass->RemoveReferencingProperty(this)
406 Вызывает Super::BeginDestroy()
```

<a id="sym-1246056"></a>

## UInterfaceProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 409 · function

```
void UInterfaceProperty::Serialize(FArchive & Ar)
```

AST · строки 409–436

```
411 Вызывает Super::Serialize(Ar)
413 Операция — Ar << InterfaceClass
415 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
416   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
418     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(InterfaceClass))
420       Вызывает PlaceholderClass->AddReferencingProperty(this)
425 Если (!InterfaceClass && !HasAnyFlags(RF_ClassDefaultObject))
430   Объявляет — UClass* TestClass = dynamic_cast<UClass*>(GetOwnerStruct());
431   Если (TestClass && TestClass->HasAllClassFlags(CLASS_Native) && !TestClass->HasAllClassFlags(CLASS_NewerVersionExists) && (TestClass->GetOutermost() != GetTransientPackage()))
433     Вызывает checkf(false, TEXT("Interface property tried to serialize a missing interface.  Did you remove a native class and not fully recompile?"))
```

<a id="sym-1246057"></a>

## UInterfaceProperty::SetInterfaceClass

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 439 · function

```
void UInterfaceProperty::SetInterfaceClass(UClass * NewInterfaceClass)
```

AST · строки 439–451

```
441 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewInterfaceClass))
443   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
446 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(InterfaceClass))
448   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
450 Записывает в InterfaceClass значение NewInterfaceClass
```

<a id="sym-1246058"></a>

## UMapProperty::UMapProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 455 · function

```
UMapProperty::UMapProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 455–461

```
456 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags)
459 Записывает в KeyProp значение nullptr
460 Записывает в ValueProp значение nullptr
```

<a id="sym-1246059"></a>

## UMapProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 463 · function

```
void UMapProperty::Serialize(FArchive & Ar)
```

AST · строки 463–468

```
465 Вызывает Super::Serialize(Ar)
466 Операция — Ar << KeyProp
467 Операция — Ar << ValueProp
```

<a id="sym-1246060"></a>

## UMulticastDelegateProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 474 · function

```
void UMulticastDelegateProperty::Serialize(FArchive & Ar)
```

AST · строки 474–488

```
476 Вызывает Super::Serialize(Ar)
477 Операция — Ar << SignatureFunction
479 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
480   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
482     Если (auto PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(SignatureFunction))
484       Вызывает PlaceholderFunc->AddReferencingProperty(this)
```

<a id="sym-1246061"></a>

## UMulticastDelegateProperty::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 490 · function

```
void UMulticastDelegateProperty::BeginDestroy()
```

AST · строки 490–500

```
492 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
493   Если (auto PlaceholderFunc = Cast<ULinkerPlaceholderFunction>(SignatureFunction))
495     Вызывает PlaceholderFunc->RemoveReferencingProperty(this)
499 Вызывает Super::BeginDestroy()
```

<a id="sym-1246062"></a>

## USetProperty::USetProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 503 · function

```
USetProperty::USetProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags)
```

AST · строки 503–508

```
504 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InFlags)
507 Записывает в ElementProp значение nullptr
```

<a id="sym-1246063"></a>

## USetProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 510 · function

```
void USetProperty::Serialize(FArchive & Ar)
```

AST · строки 510–514

```
512 Вызывает Super::Serialize(Ar)
513 Операция — Ar << ElementProp
```

<a id="sym-1246064"></a>

## USoftClassProperty::BeginDestroy

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 521 · function

```
void USoftClassProperty::BeginDestroy()
```

AST · строки 521–531

```
523 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
524   Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
526     Вызывает PlaceholderClass->RemoveReferencingProperty(this)
530 Вызывает Super::BeginDestroy()
```

<a id="sym-1246065"></a>

## USoftClassProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 533 · function

```
void USoftClassProperty::Serialize(FArchive & Ar)
```

AST · строки 533–559

```
535 Вызывает Super::Serialize(Ar)
536 Операция — Ar << MetaClass
538 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
539   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
541     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
543       Вызывает PlaceholderClass->AddReferencingProperty(this)
548 Если (!(MetaClass || HasAnyFlags(RF_ClassDefaultObject)))
553   Объявляет — UClass* TestClass = dynamic_cast<UClass*>(GetOwnerStruct());
554   Если (TestClass && TestClass->HasAllClassFlags(CLASS_Native) && !TestClass->HasAllClassFlags(CLASS_NewerVersionExists) && (TestClass->GetOutermost() != GetTransientPackage()))
556     Вызывает checkf(false, TEXT("Class property tried to serialize a missing class.  Did you remove a native class and not fully recompile?"))
```

<a id="sym-1246066"></a>

## USoftClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 562 · function

```
void USoftClassProperty::SetMetaClass(UClass * NewMetaClass)
```

AST · строки 562–574

```
564 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewMetaClass))
566   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
569 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
571   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
573 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1246067"></a>

## PreloadInnerStructMembers

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 578 · function

```
void PreloadInnerStructMembers(UStructProperty * StructProperty)
```

AST · строки 578–599

```
580 Ветка препроцессора — #if USE_UPROPERTY_LOAD_DEFERRING
581   Объявляет — uint32 PropagatedLoadFlags = 0;
582   Если (FLinkerLoad* Linker = StructProperty->GetLinker())
584     Обновляет PropagatedLoadFlags операцией |= с (Linker->LoadFlags & LOAD_DeferDependencyLoads)
587   Если (UScriptStruct* Struct = StructProperty->Struct)
589     Если (FLinkerLoad* StructLinker = Struct->GetLinker())
591       Объявляет — UE::TUniqueLock ScopeLock(StructLinker->Mutex);
592       Объявляет — TGuardValue<uint32> LoadFlagGuard(StructLinker->LoadFlags, StructLinker->LoadFlags | PropagatedLoadFlags);
593       Вызывает Struct->RecursivelyPreload()
596   Ветка препроцессора — #else // USE_UPROPERTY_LOAD_DEFERRING
597     Вызывает StructProperty->Struct->RecursivelyPreload()
```

<a id="sym-1246068"></a>

## UStructProperty::UStructProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 605 · function

```
UStructProperty::UStructProperty(ECppProperty,int32 InOffset,EPropertyFlags InFlags,UScriptStruct * InStruct)
```

AST · строки 605–610

```
606 Инициализирует — : UProperty(FObjectInitializer::Get(), EC_CppProperty, InOffset, InStruct->GetCppStructOps() ? InStruct->GetCppStructOps()->GetComputedPropertyFlags() | InFlags : InFlags) , Struct(InStruct)
609 Записывает в ElementSize значение Struct->PropertiesSize
```

<a id="sym-1246069"></a>

## UStructProperty::UStructProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 612 · function

```
UStructProperty::UStructProperty(const FObjectInitializer & ObjectInitializer,ECppProperty,int32 InOffset,EPropertyFlags InFlags,UScriptStruct * InStruct)
```

AST · строки 612–617

```
613 Инициализирует — : UProperty(ObjectInitializer, EC_CppProperty, InOffset, InStruct->GetCppStructOps() ? InStruct->GetCppStructOps()->GetComputedPropertyFlags() | InFlags : InFlags) , Struct(InStruct)
616 Записывает в ElementSize значение Struct->PropertiesSize
```

<a id="sym-1246070"></a>

## UStructProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyPrivate.cpp, строка 619 · function

```
void UStructProperty::Serialize(FArchive & Ar)
```

AST · строки 619–654

```
621 Вызывает Super::Serialize(Ar)
623 Объявляет — static UScriptStruct* FallbackStruct = GetFallbackStruct();
625 Если (Ar.IsPersistent() && Ar.GetLinker() && Ar.IsLoading() && !Struct)
628   Записывает в Struct значение FallbackStruct
631 Операция — Ar << Struct
632 Ветка препроцессора — #if WITH_EDITOR
633   Если (Ar.IsPersistent() && Ar.GetLinker())
635     Если (!Struct && Ar.IsLoading())
637       Вызывает UE_LOGF(LogProperty, Error, "UStructProperty::Serialize Loading: Property '%ls'. Unknown structure.", *GetFullName())
638       Записывает в Struct значение FallbackStruct
640     Иначе
640       Если ((FallbackStruct == Struct) && Ar.IsSaving())
642         Вызывает UE_LOGF(LogProperty, Error, "UStructProperty::Serialize Saving: Property '%ls'. FallbackStruct structure.", *GetFullName())
646 Если (Struct)
648   Вызывает PreloadInnerStructMembers(this)
650 Иначе
652   Вызывает ensure(true)
```

<a id="sym-1246071"></a>

## UESetProperty_Private::AnyEqual

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 20 · function

```
bool UESetProperty_Private::AnyEqual(const FScriptSetHelper & SetHelper,const int32 LogicalIndex,int32 Num,const uint8 * ElementToCompare,uint32 PortFlags)
```

AST · строки 20–34

```
22 Объявляет — const FProperty* ElementProp = SetHelper.GetElementProperty();
24 Объявляет — FScriptSetHelper::FIterator Iterator(SetHelper, LogicalIndex);
25 Цикл — for (; Iterator && Num; --Num, ++Iterator)
27   Если (ElementProp->Identical(SetHelper.GetElementPtr(Iterator), ElementToCompare, PortFlags))
29     Возвращает true
33 Возвращает false
```

<a id="sym-1246072"></a>

## UESetProperty_Private::RangesContainSameAmountsOfVal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 36 · function

```
bool UESetProperty_Private::RangesContainSameAmountsOfVal(const FScriptSetHelper & SetHelperA,const int32 LogicalIndexA,const FScriptSetHelper & SetHelperB,const int32 LogicalIndexB,int32 Num,const uint8 * ElementToCompare,uint32 PortFlags)
```

AST · строки 36–71

```
38 Объявляет — const FProperty* ElementProp = SetHelperA.GetElementProperty();
41 Вызывает check(ElementProp == SetHelperB.GetElementProperty())
43 Объявляет — FScriptSetHelper::FIterator IteratorA(SetHelperA, LogicalIndexA);
44 Объявляет — FScriptSetHelper::FIterator IteratorB(SetHelperB, LogicalIndexB);
46 Объявляет — int32 CountA = 0;
47 Объявляет — int32 CountB = 0;
48 Цикл — for (;;)
50   Если (Num == 0)
52     Возвращает CountA == CountB
55   Объявляет — const uint8* ElementA = SetHelperA.GetElementPtr(IteratorA);
56   Объявляет — const uint8* ElementB = SetHelperB.GetElementPtr(IteratorB);
57   Если (ElementProp->Identical(ElementA, ElementToCompare, PortFlags))
59     Операция — ++CountA
62   Если (ElementProp->Identical(ElementB, ElementToCompare, PortFlags))
64     Операция — ++CountB
67   Операция — ++IteratorA
68   Операция — ++IteratorB
69   Операция — --Num
```

<a id="sym-1246073"></a>

## UESetProperty_Private::IsPermutation

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 73 · function

```
bool UESetProperty_Private::IsPermutation(const FScriptSetHelper & SetHelperA,const FScriptSetHelper & SetHelperB,const uint32 PortFlags)
```

AST · строки 73–127

```
75 Объявляет — const FProperty* ElementProp = SetHelperA.GetElementProperty();
78 Вызывает check(ElementProp == SetHelperB.GetElementProperty())
80 Объявляет — int32 Num = SetHelperA.Num();
81 Если (Num != SetHelperB.Num())
83   Возвращает false
87 Объявляет — FScriptSetHelper::FIterator IteratorA(SetHelperA);
88 Объявляет — FScriptSetHelper::FIterator IteratorB(SetHelperB);
89 Цикл — for (;;)
91   Если (Num == 0)
93     Возвращает true
96   Объявляет — const uint8* ElementA = SetHelperA.GetElementPtr(IteratorA);
97   Объявляет — const uint8* ElementB = SetHelperB.GetElementPtr(IteratorB);
98   Если (!ElementProp->Identical(ElementA, ElementB, PortFlags))
100     Выходит из ближайшего цикла или switch — break;
103   Операция — ++IteratorA
104   Операция — ++IteratorB
105   Операция — --Num
108 Объявляет — const int32 FirstIndexA = IteratorA.GetLogicalIndex();
109 Объявляет — const int32 FirstIndexB = IteratorB.GetLogicalIndex();
110 Объявляет — const int32 FirstNum = Num;
111 Цикл — for (;;)
113   Объявляет — const uint8* ElementA = SetHelperA.GetElementPtr(IteratorA);
114   Если (!AnyEqual(SetHelperA, FirstIndexA, FirstNum - Num, ElementA, PortFlags) && !RangesContainSameAmountsOfVal(SetHelperA, FirstIndexA, SetHelperB, FirstIndexB, FirstNum, ElementA, PortFlags))
116     Возвращает false
119   Операция — --Num
120   Если (Num == 0)
122     Возвращает true
125   Операция — ++IteratorA
```

<a id="sym-1246074"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 130 · function

```
IMPLEMENT_FIELD(FSetProperty)
```

Выполняет присваивание ElementProp из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 130–137

```
136 Записывает в ElementProp значение nullptr
```

<a id="sym-1246075"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 139 · function

```
FSetProperty::FSetProperty(FFieldVariant InOwner,const UECodeGen_Private::FSetPropertyParams & Prop)
```

AST · строки 139–144

```
140 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
143 Записывает в ElementProp значение nullptr
```

<a id="sym-1246076"></a>

## FSetProperty::FSetProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 147 · function

```
FSetProperty::FSetProperty(UField * InField)
```

AST · строки 147–159

```
148 Инициализирует — : Super(InField)
150 Объявляет — USetProperty* SourceProperty = CastChecked<USetProperty>(InField);
151 Записывает в SetLayout значение SourceProperty->SetLayout
153 Записывает в ElementProp значение CastField<FProperty>(SourceProperty->ElementProp->GetAssociatedFField())
154 Если (!ElementProp)
156   Записывает в ElementProp значение CastField<FProperty>(CreateFromUField(SourceProperty->ElementProp))
157   Вызывает SourceProperty->ElementProp->SetAssociatedFField(ElementProp)
```

<a id="sym-1246077"></a>

## FSetProperty::~FSetProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 162 · function

```
FSetProperty::~FSetProperty()
```

AST · строки 162–166

```
164 Операция — delete ElementProp
165 Записывает в ElementProp значение nullptr
```

<a id="sym-1246078"></a>

## FSetProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 168 · function

```
void FSetProperty::PostDuplicate(const FField & InField)
```

AST · строки 168–174

```
170 Объявляет — const FSetProperty& Source = static_cast<const FSetProperty&>(InField);
171 Записывает в ElementProp значение CastFieldChecked<FProperty>(FField::Duplicate(Source.ElementProp, this))
172 Записывает в SetLayout значение Source.SetLayout
173 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1246079"></a>

## FSetProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 176 · function

```
void FSetProperty::LinkInternal(FArchive & Ar)
```

AST · строки 176–188

```
178 Вызывает check(ElementProp)
180 Вызывает ElementProp->Link(Ar)
182 Объявляет — const int32 ElementPropSize = ElementProp->GetSize();
183 Объявляет — const int32 ElementPropAlignment = ElementProp->GetMinAlignment();
185 Записывает в SetLayout значение FScriptSet::GetScriptLayout(ElementPropSize, ElementPropAlignment)
187 Вызывает Super::LinkInternal(Ar)
```

<a id="sym-1246080"></a>

## FSetProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 190 · function

```
bool FSetProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 190–210

```
192 Вызывает checkSlow(ElementProp)
194 Объявляет — FScriptSetHelper SetHelperA(this, A);
196 Объявляет — const int32 ANum = SetHelperA.Num();
198 Если (!B)
200   Возвращает ANum == 0
203 Объявляет — FScriptSetHelper SetHelperB(this, B);
204 Если (ANum != SetHelperB.Num())
206   Возвращает false
209 Возвращает UESetProperty_Private::IsPermutation(SetHelperA, SetHelperB, PortFlags)
```

<a id="sym-1246081"></a>

## FSetProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 212 · function

```
void FSetProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 212–219

```
214 Вызывает Super::GetPreloadDependencies(OutDeps)
215 Если (ElementProp)
217   Вызывает ElementProp->GetPreloadDependencies(OutDeps)
```

<a id="sym-1246082"></a>

## FSetProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 221 · function

```
void FSetProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,const void * Defaults) const
```

AST с фрагментами · строки 221–435

```
223 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
224 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
228 Объявляет — const bool bIsUsingCustomPropertyList = !!UnderlyingArchive.ArUseCustomPropertyList;
229 Записывает в UnderlyingArchive.ArUseCustomPropertyList значение false
230 Операция — ON_SCOPE_EXIT { UnderlyingArchive.ArUseCustomPropertyList = bIsUsingCustomPropertyList; }
236 Если (!UnderlyingArchive.DoIntraPropertyDelta())
238   Записывает в Defaults значение nullptr
242 Вызывает checkSlow(ElementProp)
247 Объявляет — FScriptSetHelper SetHelper(this, Value);
249 Если (UnderlyingArchive.IsLoading())
251   Объявляет — FUObjectSerializeContext* Context = FUObjectThreadContext::Get().GetSerializeContext();
253   Если (Defaults)
255     Вызывает CopyValuesInternal(Value, Defaults, 1)
259   Объявляет — int32 NumElementsToRemove = 0;
260   Объявляет — FStructuredArchive::FArray ElementsToRemoveArray = Record.EnterArray(TEXT("ElementsToRemove"), NumElementsToRemove);
262   Если (!Defaults || SetHelper.Num() == 0)
264     Если (NumElementsToRemove)
267       Объявляет — void* TempElementStorage = FMemory::Malloc(SetLayout.Size);
268       Вызывает ElementProp->InitializeValue(TempElementStorage)
270       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ElementProp, this);
271       Цикл — for (; NumElementsToRemove; --NumElementsToRemove)
273         Вызывает ElementProp->SerializeItem(ElementsToRemoveArray.EnterElement(), TempElementStorage)
276       Вызывает ElementProp->DestroyValue(TempElementStorage)
277       Вызывает FMemory::Free(TempElementStorage)
280     Объявляет — int32 Num = 0;
281     Объявляет — FStructuredArchive::FArray ElementsArray = Record.EnterArray(TEXT("Elements"), Num);
284     Вызывает SetHelper.EmptyElements(Num)
285     Цикл — for (; Num; --Num)
287       Объявляет — int32 Index = SetHelper.AddDefaultValue_Invalid_NeedsRehash();
288       Вызывает ElementProp->SerializeItem(ElementsArray.EnterElement(), SetHelper.GetElementPtrWithoutCheck(Index))
291   Иначе
293     Объявляет — uint8* TempElementStorage = nullptr;
294     Операция — ON_SCOPE_EXIT { if (TempElementStorage) { ElementProp->DestroyValue(TempElementStorage); FMemory::Free(TempElementStorage); } }
303     Если (NumElementsToRemove)
305       Записывает в TempElementStorage значение (uint8*)FMemory::Malloc(SetLayout.Size)
306       Вызывает ElementProp->InitializeValue(TempElementStorage)
308       Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ElementProp, this);
309       Цикл — for (; NumElementsToRemove; --NumElementsToRemove)
312         Вызывает ElementProp->SerializeItem(ElementsToRemoveArray.EnterElement(), TempElementStorage)
315         Объявляет — const int32 Found = SetHelper.FindElementIndex(TempElementStorage);
316         Если (Found != INDEX_NONE)
318           Вызывает SetHelper.RemoveAt(Found)
323     Объявляет — int32 Num = 0;
324     Объявляет — FStructuredArchive::FArray ElementsArray = Record.EnterArray(TEXT("Elements"), Num);
327     Если (Num != 0 && !TempElementStorage)
329       Записывает в TempElementStorage значение (uint8*)FMemory::Malloc(SetLayout.Size)
330       Вызывает ElementProp->InitializeValue(TempElementStorage)
333     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ElementProp, this);
335     Цикл — for (; Num; --Num)
338       Вызывает ElementProp->SerializeItem(ElementsArray.EnterElement(), TempElementStorage)
341       Если (SetHelper.FindElementIndex(TempElementStorage) == INDEX_NONE)
343         Объявляет — const int32 NewElementIndex = SetHelper.AddDefaultValue_Invalid_NeedsRehash();
344         Объявляет — uint8* NewElementPtr = SetHelper.GetElementPtrWithoutCheck(NewElementIndex);
347         Вызывает ElementProp->CopyCompleteValue_InContainer(NewElementPtr, TempElementStorage)
352   Ветка препроцессора — #if UE_INTERNAL_UNIVERSAL_PLACEHOLDERS
356     Если (ElementProp->HasAnyPropertyFlags(CPF_HasGetValueTypeHash))
356       Операция — 
359   Вызывает SetHelper.Rehash()
362 Иначе
364   Объявляет — FScriptSetHelper DefaultsHelper(this, Defaults);
367   Объявляет — TSet<int32> Indices;
370   Если (Defaults)
372     Цикл — for (FScriptSetHelper::FIterator Iterator(DefaultsHelper); Iterator; ++Iterator)
374       Объявляет — const uint8* DefaultElementPtr = DefaultsHelper.GetElementPtr(Iterator);
375       Если (SetHelper.FindElementIndex(DefaultElementPtr) == INDEX_NONE)
377         Вызывает Indices.Add(Iterator.GetInternalIndex())
383   Объявляет — int32 RemovedElementsNum = Indices.Num();
384   Объявляет — FStructuredArchive::FArray RemovedElementsArray = Record.EnterArray(TEXT("ElementsToRemove"), RemovedElementsNum);
387   Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ElementProp, this);
388   Перебор — for (int32 Index : Indices)
390     Вызывает ElementProp->SerializeItem(RemovedElementsArray.EnterElement(), DefaultsHelper.GetElementPtr(Index))
395   Если (Defaults)
397     Вызывает Indices.Reset()
398     Цикл — for (FScriptSetHelper::FIterator Iterator(SetHelper); Iterator; ++Iterator)
400       Объявляет — const uint8* ValueElement = SetHelper.GetElementPtr(Iterator);
401       Объявляет — const uint8* DefaultElement = DefaultsHelper.FindElementPtr(ValueElement);
403       Если (!DefaultElement)
405         Вызывает Indices.Add(Iterator.GetInternalIndex())
410     Объявляет — int32 Num = Indices.Num();
411     Объявляет — FStructuredArchive::FArray ElementsArray = Record.EnterArray(TEXT("Elements"), Num);
413     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ElementProp, this);
414     Перебор — for (int32 Index : Indices)
416       Объявляет — uint8* ElementPtr = SetHelper.GetElementPtrWithoutCheck(Index);
418       Вызывает ElementProp->SerializeItem(ElementsArray.EnterElement(), ElementPtr)
421   Иначе
423     Объявляет — int32 Num = SetHelper.Num();
424     Объявляет — FStructuredArchive::FArray ElementsArray = Record.EnterArray(TEXT("Elements"), Num);
426     Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, ElementProp, this);
428     Цикл — for (FScriptSetHelper::FIterator Iterator(SetHelper); Iterator; ++Iterator)
430       Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(Iterator);
431       Вызывает ElementProp->SerializeItem(ElementsArray.EnterElement(), ElementPtr)
```

<a id="sym-1246083"></a>

## FSetProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 437 · function

```
bool FSetProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 437–441

```
439 Вызывает UE_LOGF( LogProperty, Error, "Replicated TSets are not supported." )
440 Возвращает 1
```

<a id="sym-1246084"></a>

## FSetProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 443 · function

```
void FSetProperty::Serialize(FArchive & Ar)
```

AST · строки 443–448

```
445 Вызывает Super::Serialize( Ar )
447 Вызывает SerializeSingleField(Ar, ElementProp, this)
```

<a id="sym-1246085"></a>

## FSetProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 450 · function

```
void FSetProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 450–457

```
452 Вызывает Super::AddReferencedObjects(Collector)
453 Если (ElementProp)
455   Вызывает ElementProp->AddReferencedObjects(Collector)
```

<a id="sym-1246086"></a>

## FSetProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 459 · function

```
FString FSetProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 459–464

```
461 Вызывает checkSlow(ElementProp)
462 Записывает в ExtendedTypeText значение FString::Printf(TEXT("%s"), *ElementProp->GetCPPType())
463 Возвращает TEXT("TSET")
```

<a id="sym-1246087"></a>

## FSetProperty::GetCPPTypeCustom

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 466 · function

```
FString FSetProperty::GetCPPTypeCustom(FString * ExtendedTypeText,uint32 CPPExportFlags,const FString & ElementTypeText,const FString & InElementExtendedTypeText) const
```

AST · строки 466–482

```
468 Если (ExtendedTypeText)
471   Объявляет — FString ElementExtendedTypeText = InElementExtendedTypeText;
472   Если ((ElementExtendedTypeText.Len() && ElementExtendedTypeText.Right(1) == TEXT(">")) || (!ElementExtendedTypeText.Len() && ElementTypeText.Len() && ElementTypeText.Right(1) == TEXT(">")))
475     Обновляет ElementExtendedTypeText операцией += с TEXT(" ")
478   Записывает в *ExtendedTypeText значение FString::Printf(TEXT("<%s%s>"), *ElementTypeText, *ElementExtendedTypeText)
481 Возвращает TEXT("TSet")
```

<a id="sym-1246088"></a>

## FSetProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 484 · function

```
FString FSetProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 484–497

```
486 Вызывает checkSlow(ElementProp)
488 Объявляет — FString ElementTypeText;
489 Объявляет — FString ElementExtendedTypeText;
491 Если (ExtendedTypeText)
493   Записывает в ElementTypeText значение ElementProp->GetCPPType(&ElementExtendedTypeText, CPPExportFlags & ~CPPF_ArgumentOrReturnValue)
496 Возвращает GetCPPTypeCustom(ExtendedTypeText, CPPExportFlags, ElementTypeText, ElementExtendedTypeText)
```

<a id="sym-1246089"></a>

## FSetProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 499 · function

```
void FSetProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST с фрагментами · строки 499–623

```
501 Вызывает checkSlow(ElementProp)
503 Объявляет — uint8* TempSetStorage = nullptr;
504 Объявляет — void* PropertyValuePtr = nullptr;
505 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
508   Записывает в TempSetStorage значение (uint8*)AllocateAndInitializeValue()
509   Записывает в PropertyValuePtr значение TempSetStorage
510   Вызывает FProperty::GetValue_InContainer(ContainerOrPropertyPtr, PropertyValuePtr)
512 Иначе
514   Записывает в PropertyValuePtr значение PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType)
517 Операция — ON_SCOPE_EXIT { DestroyAndFreeValue(TempSetStorage); }
522 Объявляет — FScriptSetHelper SetHelper(this, PropertyValuePtr);
524 Если (SetHelper.Num() == 0)
526   Обновляет ValueStr операцией += с TEXT("()")
527   Завершает вызов без значения
530 Объявляет — const bool bExternalEditor = (0 != (PPF_ExternalEditor & PortFlags));
532 Объявляет — uint8* StructDefaults = nullptr;
533 Если (FStructProperty* StructElementProp = CastField<FStructProperty>(ElementProp))
535   Вызывает checkSlow(StructElementProp->Struct)
537   Если (!bExternalEditor)
540     Записывает в StructDefaults значение (uint8*)FMemory::Malloc(SetLayout.Size)
541     Вызывает ElementProp->InitializeValue(StructDefaults)
545 Операция — ON_SCOPE_EXIT { if (StructDefaults) { ElementProp->DestroyValue(StructDefaults); FMemory::Free(StructDefaults); } }
554 Объявляет — FScriptSetHelper DefaultSetHelper(this, DefaultValue);
556 Объявляет — uint8* PropData = SetHelper.GetElementPtrWithoutCheck(0);
557 Если (PortFlags & PPF_BlueprintDebugView)
559   Объявляет — int32 Index = 0;
560   Объявляет — bool bFirst = true;
561   Цикл — for (int32 Count = SetHelper.Num(); Count; PropData += SetLayout.Size, ++Index)
563     Если (SetHelper.IsValidIndex(Index))
565       Если (bFirst)
567         Записывает в bFirst значение false
569       Иначе
571         Обновляет ValueStr операцией += с TCHAR('\n')
575       Объявляет — uint8* PropDefault = StructDefaults ? StructDefaults : DefaultValue ? DefaultSetHelper.FindElementPtr(PropData) : nullptr;
577       Если (bExternalEditor)
580         Записывает в PropDefault значение PropData
583       Вызывает ElementProp->ExportTextItem_Direct(ValueStr, PropData, PropDefault, Parent, PortFlags | PPF_Delimited, ExportRootScope)
585       Операция — --Count
589 Иначе
591   Объявляет — int32 Index = 0;
592   Объявляет — bool bFirst = true;
593   Цикл — for (int32 Count = SetHelper.Num(); Count; PropData += SetLayout.Size, ++Index)
595     Если (SetHelper.IsValidIndex(Index))
597       Если (bFirst)
599         Обновляет ValueStr операцией += с TCHAR('(')
600         Записывает в bFirst значение false
602       Иначе
604         Обновляет ValueStr операцией += с TCHAR(',')
607       Объявляет — uint8* PropDefault = nullptr;
609       Если (bExternalEditor)
612         Записывает в PropDefault значение PropData
615       Вызывает ElementProp->ExportTextItem_Direct(ValueStr, PropData, PropDefault, Parent, PortFlags | PPF_Delimited, ExportRootScope)
617       Операция — --Count
621   Обновляет ValueStr операцией += с TEXT(")")
```

<a id="sym-1246090"></a>

## FSetProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 625 · function

```
const TCHAR * FSetProperty::ImportText_Internal(const TCHAR * Buffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST с фрагментами · строки 625–727

```
627 Вызывает checkSlow(ElementProp)
629 Объявляет — FScriptSetHelper SetHelper(this, PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType));
630 Объявляет — uint8* TempSetStorage = nullptr;
631 Объявляет — uint8* TempElementStorage = nullptr;
632 Объявляет — bool bSuccess = true;
634 Операция — ON_SCOPE_EXIT { FMemory::Free(TempElementStorage)
640 Если (!bSuccess)
642   Вызывает SetHelper.EmptyElements()
645 Если (TempSetStorage)
648   Вызывает FProperty::SetValue_InContainer(ContainerOrPropertyPtr, TempSetStorage)
651   Вызывает DestroyAndFreeValue(TempSetStorage)
```

<a id="sym-1246091"></a>

## FSetProperty::AddCppProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 729 · function

```
void FSetProperty::AddCppProperty(FProperty * Property)
```

AST · строки 729–736

```
731 Вызывает check(!ElementProp)
732 Вызывает check(Property)
733 Вызывает ensureAlwaysMsgf(Property->HasAllPropertyFlags(CPF_HasGetValueTypeHash), TEXT("Attempting to create Set Property with unhashable element type: %s - Provide a GetTypeHash function!"), *Property->GetName())
735 Записывает в ElementProp значение Property
```

<a id="sym-1246092"></a>

## FSetProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 738 · function

```
void FSetProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

AST · строки 738–776

```
740 Вызывает check(Count == 1)
742 Если (Dest == Src)
744   Завершает вызов без значения
747 Объявляет — FScriptSetHelper SrcSetHelper (this, Src);
748 Объявляет — FScriptSetHelper DestSetHelper(this, Dest);
750 Объявляет — int32 Num = SrcSetHelper.Num();
751 Вызывает DestSetHelper.EmptyElements(Num)
753 Если (Num == 0)
755   Завершает вызов без значения
758 Вызывает checkf(SrcSetHelper.GetMaxIndex() >= Num, TEXT("Corrupt source set: Num = %d, MaxIndex = %d"), Num, SrcSetHelper.GetMaxIndex())
760 Цикл — for (int32 SrcIndex = 0; Num; ++SrcIndex)
762   Если (SrcSetHelper.IsValidIndex(SrcIndex))
764     Объявляет — const int32 DestIndex = DestSetHelper.AddDefaultValue_Invalid_NeedsRehash();
766     Объявляет — uint8* SrcData = SrcSetHelper.GetElementPtrWithoutCheck(SrcIndex);
767     Объявляет — uint8* DestData = DestSetHelper.GetElementPtrWithoutCheck(DestIndex);
769     Вызывает ElementProp->CopyCompleteValue_InContainer(DestData, SrcData)
771     Операция — --Num
775 Вызывает DestSetHelper.Rehash()
```

<a id="sym-1246093"></a>

## FSetProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 778 · function

```
void FSetProperty::ClearValueInternal(void * Data) const
```

AST · строки 778–782

```
780 Объявляет — FScriptSetHelper SetHelper(this, Data);
781 Вызывает SetHelper.EmptyElements()
```

<a id="sym-1246094"></a>

## FSetProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 784 · function

```
void FSetProperty::DestroyValueInternal(void * Data) const
```

AST · строки 784–791

```
786 Объявляет — FScriptSetHelper SetHelper(this, Data);
787 Вызывает SetHelper.EmptyElements()
790 Вызывает ((FScriptSet*)Data)->~FScriptSet()
```

<a id="sym-1246095"></a>

## FSetProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 793 · function

```
bool FSetProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

AST · строки 793–797

```
795 Вызывает check(ElementProp)
796 Возвращает ElementProp->ContainsFinishDestroy(EncounteredStructProps)
```

<a id="sym-1246096"></a>

## FSetProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 799 · function

```
void FSetProperty::FinishDestroyInternal(void * Data) const
```

AST · строки 799–810

```
801 Если ((ElementProp->PropertyFlags & (CPF_IsPlainOldData | CPF_NoDestructor)) == 0)
803   Объявляет — FScriptSetHelper SetHelper(this, Data);
804   Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
806     Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(It);
807     Вызывает ElementProp->FinishDestroy(ElementPtr)
```

<a id="sym-1246097"></a>

## FSetProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 820 · function

```
void FSetProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 820–861

```
822 Если (!Data)
824   Завершает вызов без значения
827 Объявляет — const bool bUsesDynamicInstancing = InOwner->GetClass()->ShouldUseDynamicSubobjectInstancing();
828 Объявляет — const bool bInstancedElement = ElementProp->ContainsInstancedObjectProperty() || bUsesDynamicInstancing;
830 Если (!bInstancedElement)
832   Завершает вызов без значения
835 Объявляет — FScriptSetHelper SetHelper(this, Data);
837 Если (DefaultData)
839   Объявляет — FScriptSetHelper DefaultSetHelper(this, DefaultData);
841   Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
843     Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(It);
844     Объявляет — const uint8* DefaultElementPtr = DefaultSetHelper.FindElementPtr(ElementPtr, It.GetLogicalIndex());
846     Вызывает ElementProp->InstanceSubobjects(ElementPtr, DefaultElementPtr, InOwner, InstanceGraph)
849 Иначе
851   Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
853     Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(It);
854     Вызывает ElementProp->InstanceSubobjects(ElementPtr, nullptr, InOwner, InstanceGraph)
860 Вызывает SetHelper.Rehash()
```

<a id="sym-1246098"></a>

## FSetProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 863 · function

```
bool FSetProperty::SameType(const FProperty * Other) const
```

AST · строки 863–867

```
865 Объявляет — FSetProperty* SetProp = (FSetProperty*)Other;
866 Возвращает Super::SameType(Other) && ElementProp && ElementProp->SameType(SetProp->ElementProp)
```

<a id="sym-1246099"></a>

## FSetProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 869 · function

```
EConvertFromTypeResult FSetProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST с фрагментами · строки 869–1034

```
872 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
874 Вызывает checkSlow(ElementProp)
876 Если (FStructProperty* ElementPropAsStruct = CastField<FStructProperty>(ElementProp))
878   Если (!ElementPropAsStruct->Struct || (ElementPropAsStruct->Struct->GetCppStructOps() && !ElementPropAsStruct->Struct->GetCppStructOps()->HasGetTypeHash()))
882     Вызывает ensureMsgf(false, TEXT("Set Property %s has an unhashable type %s and will lose its saved data. Package: %s"), *Tag.Name.ToString(), *ElementPropAsStruct->Struct->GetFName().ToString(), *UnderlyingArchive.GetArchiveName())
885     Объявляет — FScriptSetHelper ScriptSetHelper(this, ContainerPtrToValuePtr<void>(Data));
886     Вызывает ScriptSetHelper.EmptyElements()
888     Возвращает EConvertFromTypeResult::CannotConvert
892 Если (Tag.Type != NAME_SetProperty)
894   Возвращает EConvertFromTypeResult::UseSerializeItem
897 Объявляет — const FPackageFileVersion Version = UnderlyingArchive.UEVer();
898 Если (Version >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME)
900   Если (CanSerializeFromTypeName(Tag.GetType()))
902     Возвращает EConvertFromTypeResult::UseSerializeItem
905 Иначе
907   Объявляет — const FName InnerTypeName = Tag.GetType().GetParameterName(0);
908   Если (InnerTypeName.IsNone() || InnerTypeName == ElementProp->GetID())
910     Возвращает EConvertFromTypeResult::UseSerializeItem
914 Объявляет — FScriptSetHelper ScriptSetHelper(this, ContainerPtrToValuePtr<void>(Data));
916 Объявляет — uint8* TempElementStorage = nullptr;
917 Операция — ON_SCOPE_EXIT { if (TempElementStorage) { ElementProp->DestroyAndFreeValue(TempElementStorage); } }
925 Объявляет — FPropertyTag InnerPropertyTag;
926 Вызывает InnerPropertyTag.SetProperty(ElementProp)
927 Вызывает InnerPropertyTag.SetType(Tag.GetType().GetParameter(0))
928 Записывает в InnerPropertyTag.Name значение Tag.Name
929 Записывает в InnerPropertyTag.ArrayIndex значение 0
931 Объявляет — bool bConversionSucceeded = true;
933 Объявляет — FStructuredArchive::FRecord ValueRecord = Slot.EnterRecord();
938 Объявляет — int32 NumElementsToRemove = 0;
939 Объявляет — FStructuredArchive::FArray ElementsToRemoveArray = ValueRecord.EnterArray(TEXT("ElementsToRemove"), NumElementsToRemove);
941 Если (NumElementsToRemove)
943   Записывает в TempElementStorage значение (uint8*)ElementProp->AllocateAndInitializeValue()
945   Объявляет — EConvertFromTypeResult ConvertResult = ElementProp->ConvertFromType(InnerPropertyTag, ElementsToRemoveArray.EnterElement(), TempElementStorage, DefaultsStruct, nullptr);
946   Если (ConvertResult == EConvertFromTypeResult::Converted || ConvertResult == EConvertFromTypeResult::Serialized)
948     Объявляет — int32 Found = ScriptSetHelper.FindElementIndex(TempElementStorage);
949     Если (Found != INDEX_NONE)
951       Вызывает ScriptSetHelper.RemoveAt(Found)
954     Цикл — for (int32 I = 1; I < NumElementsToRemove; ++I)
956       Записывает в ConvertResult значение ElementProp->ConvertFromType(InnerPropertyTag, ElementsToRemoveArray.EnterElement(), TempElementStorage, DefaultsStruct, nullptr)
957       Вызывает check(ConvertResult == EConvertFromTypeResult::Converted || ConvertResult == EConvertFromTypeResult::Serialized)
959       Записывает в Found значение ScriptSetHelper.FindElementIndex(TempElementStorage)
960       Если (Found != INDEX_NONE)
962         Вызывает ScriptSetHelper.RemoveAt(Found)
966   Иначе
968     Записывает в bConversionSucceeded значение false
972 Объявляет — int32 Num = 0;
973 Объявляет — FStructuredArchive::FArray ElementsArray = ValueRecord.EnterArray(TEXT("Elements"), Num);
975 Если (bConversionSucceeded)
977   Если (Num != 0)
980     Если (TempElementStorage == nullptr)
982       Записывает в TempElementStorage значение (uint8*)ElementProp->AllocateAndInitializeValue()
987     Объявляет — EConvertFromTypeResult ConvertResult = ElementProp->ConvertFromType(InnerPropertyTag, ElementsArray.EnterElement(), TempElementStorage, DefaultsStruct, nullptr);
988     Если (ConvertResult == EConvertFromTypeResult::Converted || ConvertResult == EConvertFromTypeResult::Serialized)
990       Если (ScriptSetHelper.FindElementIndex(TempElementStorage) == INDEX_NONE)
992         Объявляет — const int32 NewElementIndex = ScriptSetHelper.AddDefaultValue_Invalid_NeedsRehash();
993         Объявляет — uint8* NewElementPtr = ScriptSetHelper.GetElementPtrWithoutCheck(NewElementIndex);
996         Вызывает ElementProp->CopyCompleteValue_InContainer(NewElementPtr, TempElementStorage)
1000       Цикл — for (int32 I = 1; I < Num; ++I)
1003         Записывает в ConvertResult значение ElementProp->ConvertFromType(InnerPropertyTag, ElementsArray.EnterElement(), TempElementStorage, DefaultsStruct, nullptr)
1004         Вызывает check(ConvertResult == EConvertFromTypeResult::Converted || ConvertResult == EConvertFromTypeResult::Serialized)
1007         Если (ScriptSetHelper.FindElementIndex(TempElementStorage) == INDEX_NONE)
1009           Объявляет — const int32 NewElementIndex = ScriptSetHelper.AddDefaultValue_Invalid_NeedsRehash();
1010           Объявляет — uint8* NewElementPtr = ScriptSetHelper.GetElementPtrWithoutCheck(NewElementIndex);
1013           Вызывает ElementProp->CopyCompleteValue_InContainer(NewElementPtr, TempElementStorage)
1017     Иначе
1019       Записывает в bConversionSucceeded значение false
1022     Вызывает ScriptSetHelper.Rehash()
1027 Если (!bConversionSucceeded)
1029   Вызывает UE_LOGF(LogClass, Warning, "Set Element Type mismatch in %ls - Previous (%ls) Current (%ls) for package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<32>(InnerPropertyTag.GetType()), *WriteToString<32>(UE::FPropertyTypeName(ElementProp)), *UnderlyingArchive.GetArchiveName())
1033 Возвращает bConversionSucceeded ? EConvertFromTypeResult::Converted : EConvertFromTypeResult::CannotConvert
```

<a id="sym-1246100"></a>

## FSetProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1037 · function

```
void FSetProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 1037–1044

```
1039 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
1040 Если (ElementProp)
1042   Вызывает ElementProp->AppendSchemaHash(Builder, bSkipEditorOnly)
```

<a id="sym-1246101"></a>

## FScriptSetHelper::Rehash

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1047 · function

```
void FScriptSetHelper::Rehash()
```

AST · строки 1047–1053

```
1050 Вызывает Set->Rehash(SetLayout, [this](const void* Src) { return ElementProp->GetValueTypeHash(Src); })
```

<a id="sym-1246102"></a>

## FScriptSetHelper::Rehash::__anon706e69c30102

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1050 · function

```
FScriptSetHelper::Rehash::__anon706e69c30102(const void* Src)
```

Лямбда AST · строки 1050–1052

```
1050 Захват лямбды — [this]
1051 Возвращает ElementProp->GetValueTypeHash(Src)
```

<a id="sym-1246103"></a>

## FSetProperty::GetInnerFieldByName

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1055 · function

```
FField * FSetProperty::GetInnerFieldByName(const FName & InName)
```

AST · строки 1055–1062

```
1057 Если (ElementProp && ElementProp->GetFName() == InName)
1059   Возвращает ElementProp
1061 Возвращает nullptr
```

<a id="sym-1246104"></a>

## FSetProperty::GetInnerFields

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1064 · function

```
void FSetProperty::GetInnerFields(TArray<FField * > & OutFields)
```

AST · строки 1064–1071

```
1066 Если (ElementProp)
1068   Вызывает OutFields.Add(ElementProp)
1069   Вызывает ElementProp->GetInnerFields(OutFields)
```

<a id="sym-1246105"></a>

## FSetProperty::GetValueAddressAtIndex_Direct

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1073 · function

```
void * FSetProperty::GetValueAddressAtIndex_Direct(const FProperty * Inner,void * InValueAddress,const int32 LogicalIndex) const
```

AST · строки 1073–1085

```
1075 Вызывает checkf(Inner == ElementProp, TEXT("Inner property must be identical to ElementProp"))
1077 Объявляет — FScriptSetHelper SetHelper(this, InValueAddress);
1078 Объявляет — const int32 InternalIndex = SetHelper.FindInternalIndex(LogicalIndex);
1079 Если (InternalIndex != INDEX_NONE)
1081   Возвращает SetHelper.GetElementPtrWithoutCheck(InternalIndex)
1084 Возвращает nullptr
```

<a id="sym-1246106"></a>

## FSetProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1087 · function

```
bool FSetProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

AST · строки 1087–1097

```
1089 Если (Super::UseBinaryOrNativeSerialization(Ar))
1091   Возвращает true
1094 Объявляет — const FProperty* LocalElementProp = ElementProp;
1095 Вызывает check(LocalElementProp)
1096 Возвращает LocalElementProp->UseBinaryOrNativeSerialization(Ar)
```

<a id="sym-1246107"></a>

## FSetProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1099 · function

```
bool FSetProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 1099–1115

```
1101 Если (!Super::LoadTypeName(Type, Tag))
1103   Возвращает false
1106 Объявляет — const UE::FPropertyTypeName ElementType = Type.GetParameter(0);
1107 Объявляет — FField* Field = FField::TryConstruct(ElementType.GetName(), this, GetFName());
1108 Если (FProperty* Property = CastField<FProperty>(Field); Property && Property->LoadTypeName(ElementType, Tag))
1110   Записывает в ElementProp значение Property
1111   Возвращает true
1113 Операция — delete Field
1114 Возвращает false
```

<a id="sym-1246108"></a>

## FSetProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1117 · function

```
void FSetProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST · строки 1117–1126

```
1119 Вызывает Super::SaveTypeName(Type)
1121 Объявляет — const FProperty* LocalElementProp = ElementProp;
1122 Вызывает check(LocalElementProp)
1123 Вызывает Type.BeginParameters()
1124 Вызывает LocalElementProp->SaveTypeName(Type)
1125 Вызывает Type.EndParameters()
```

<a id="sym-1246109"></a>

## FSetProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1128 · function

```
bool FSetProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 1128–1138

```
1130 Если (!Super::CanSerializeFromTypeName(Type))
1132   Возвращает false
1135 Объявляет — const FProperty* LocalElementProp = ElementProp;
1136 Вызывает check(LocalElementProp)
1137 Возвращает LocalElementProp->CanSerializeFromTypeName(Type.GetParameter(0))
```

<a id="sym-1246110"></a>

## FSetProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1140 · function

```
EPropertyVisitorControlFlow FSetProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 1140–1171

```
1142 Объявляет — FScriptSetHelper SetHelper(this, Context.Data.PropertyData);
1145 Записывает в Context.Path.Top().bContainsInnerProperties значение SetHelper.Num() > 0
1147 Объявляет — EPropertyVisitorControlFlow RetVal = Super::Visit(Context, InFunc);
1149 Если (RetVal == EPropertyVisitorControlFlow::StepInto)
1151   Вызывает checkf(ElementProp, TEXT("Expecting a valid inner property type"))
1153   Цикл — for (FScriptSetHelper::FIterator It(SetHelper); It; ++It)
1156     Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(ElementProp, It.GetLogicalIndex(), EPropertyVisitorInfoType::ContainerIndex));
1157     Объявляет — FPropertyVisitorContext SubContext = Context.VisitPropertyData(SetHelper.GetElementPtr(It));
1159     Записывает в RetVal значение ElementProp->Visit(SubContext, InFunc)
1160     Если (RetVal == EPropertyVisitorControlFlow::Stop)
1162       Возвращает EPropertyVisitorControlFlow::Stop
1164     Если (RetVal == EPropertyVisitorControlFlow::StepOut)
1166       Возвращает EPropertyVisitorControlFlow::StepOver
1170 Возвращает RetVal
```

<a id="sym-1246111"></a>

## FSetProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1173 · function

```
void * FSetProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

AST · строки 1173–1181

```
1175 Если (Info.PropertyInfo == EPropertyVisitorInfoType::ContainerIndex && Info.Property == ElementProp)
1177   Возвращает GetValueAddressAtIndex_Direct(Info.Property, Data, Info.Index)
1180 Возвращает nullptr
```

<a id="sym-1246112"></a>

## FSetProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1183 · function

```
bool FSetProperty::HasIntrusiveUnsetOptionalState() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1183–1186

```
1185 Возвращает true
```

<a id="sym-1246113"></a>

## FSetProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1188 · function

```
void FSetProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

Передаёт управление Super::InitializeIntrusiveUnsetOptionalValue с аргументами Data. Сам вызов записан как отдельная инструкция.

AST · строки 1188–1192

```
1191 Вызывает Super::InitializeIntrusiveUnsetOptionalValue(Data)
```

<a id="sym-1246114"></a>

## FSetProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1194 · function

```
bool FSetProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

Возвращает результат Super::IsIntrusiveOptionalValueSet с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1194–1198

```
1197 Возвращает Super::IsIntrusiveOptionalValueSet(Data)
```

<a id="sym-1246115"></a>

## FSetProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertySet.cpp, строка 1200 · function

```
void FSetProperty::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 1200–1211

```
1203 Если (IsIntrusiveOptionalValueSet(Data))
1205   Объявляет — FScriptSetHelper SetHelper(this, Data);
1206   Вызывает SetHelper.EmptyElements()
1209   Вызывает Super::ClearIntrusiveOptionalValue(Data)
```

<a id="sym-1246116"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 13 · function

```
IMPLEMENT_FIELD(FSoftClassProperty)
```

Границы Ctags · строки 13–19

```
18 Пустое тело функции.
```

<a id="sym-1246117"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 21 · function

```
FSoftClassProperty::FSoftClassProperty(FFieldVariant InOwner,const UECodeGen_Private::FSoftClassPropertyParams & Prop)
```

AST · строки 21–25

```
22 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FObjectPropertyParamsWithoutClass&)Prop, UClass::StaticClass())
24 Записывает в this->MetaClass значение Prop.MetaClassFunc ? Prop.MetaClassFunc(ETypeConstructPhase::Inner) : nullptr
```

<a id="sym-1246118"></a>

## FSoftClassProperty::FSoftClassProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 28 · function

```
FSoftClassProperty::FSoftClassProperty(UField * InField)
```

AST · строки 28–33

```
29 Инициализирует — : Super(InField)
31 Объявляет — USoftClassProperty* SourceProperty = CastChecked<USoftClassProperty>(InField);
32 Записывает в MetaClass значение SourceProperty->MetaClass
```

<a id="sym-1246119"></a>

## FSoftClassProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 36 · function

```
void FSoftClassProperty::PostDuplicate(const FField & InField)
```

AST · строки 36–41

```
38 Объявляет — const FSoftClassProperty& Source = static_cast<const FSoftClassProperty&>(InField);
39 Записывает в MetaClass значение Source.MetaClass
40 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1246120"></a>

## FSoftClassProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 43 · function

```
FString FSoftClassProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 43–47

```
45 Вызывает check(MetaClass)
46 Возвращает FString::Printf(TEXT("TSoftClassPtr<%s%s> "), MetaClass->GetPrefixCPP(), *MetaClass->GetName())
```

<a id="sym-1246121"></a>

## FSoftClassProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 49 · function

```
FString FSoftClassProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 49–53

```
51 Записывает в ExtendedTypeText значение FString::Printf(TEXT("TSoftClassPtr<%s%s> "),MetaClass->GetPrefixCPP(),*MetaClass->GetName())
52 Возвращает TEXT("SOFTCLASS")
```

<a id="sym-1246122"></a>

## FSoftClassProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 55 · function

```
void FSoftClassProperty::Serialize(FArchive & Ar)
```

AST · строки 55–81

```
57 Вызывает Super::Serialize( Ar )
58 Операция — Ar << MetaClass
60 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
61   Если (Ar.IsLoading() || Ar.IsObjectReferenceCollector())
63     Если (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
65       Вызывает PlaceholderClass->AddReferencingProperty(this)
70 Если ( !MetaClass )
75   Объявляет — UClass* TestClass = dynamic_cast<UClass*>(GetOwnerStruct());
76   Если ( TestClass && TestClass->HasAllClassFlags(CLASS_Native) && !TestClass->HasAllClassFlags(CLASS_NewerVersionExists) && (TestClass->GetOutermost() != GetTransientPackage()) )
78     Вызывает checkf(false, TEXT("Class property tried to serialize a missing class.  Did you remove a native class and not fully recompile?"))
```

<a id="sym-1246123"></a>

## FSoftClassProperty::SetMetaClass

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 84 · function

```
void FSoftClassProperty::SetMetaClass(UClass * NewMetaClass)
```

AST · строки 84–96

```
86 Если (ULinkerPlaceholderClass* NewPlaceholderClass = Cast<ULinkerPlaceholderClass>(NewMetaClass))
88   Вызывает NewPlaceholderClass->AddReferencingProperty(this)
91 Если (ULinkerPlaceholderClass* OldPlaceholderClass = Cast<ULinkerPlaceholderClass>(MetaClass))
93   Вызывает OldPlaceholderClass->RemoveReferencingProperty(this)
95 Записывает в MetaClass значение NewMetaClass
```

<a id="sym-1246124"></a>

## FSoftClassProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 99 · function

```
void FSoftClassProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 99–103

```
101 Вызывает Collector.AddReferencedObject( MetaClass )
102 Вызывает Super::AddReferencedObjects( Collector )
```

<a id="sym-1246125"></a>

## FSoftClassProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertySoftClassPtr.cpp, строка 105 · function

```
bool FSoftClassProperty::SameType(const FProperty * Other) const
```

AST · строки 105–108

```
107 Возвращает Super::SameType(Other) && (MetaClass == ((FSoftClassProperty*)Other)->MetaClass)
```

<a id="sym-1246126"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 14 · function

```
IMPLEMENT_FIELD(FSoftObjectProperty)
```

Границы Ctags · строки 14–19

```
18 Пустое тело функции.
```

<a id="sym-1246127"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 21 · function

```
FSoftObjectProperty::FSoftObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FSoftObjectPropertyParams & Prop)
```

AST · строки 21–24

```
22 Инициализирует — : Super(InOwner, Prop)
23 Пустое тело функции.
```

<a id="sym-1246128"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 26 · function

```
FSoftObjectProperty::FSoftObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FObjectPropertyParamsWithoutClass & Prop,UClass * InClass)
```

AST · строки 26–29

```
27 Инициализирует — : Super(InOwner, Prop, InClass)
28 Пустое тело функции.
```

<a id="sym-1246129"></a>

## FSoftObjectProperty::FSoftObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 32 · function

```
FSoftObjectProperty::FSoftObjectProperty(UField * InField)
```

AST · строки 32–35

```
33 Инициализирует — : Super(InField)
34 Пустое тело функции.
```

<a id="sym-1246130"></a>

## FSoftObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 38 · function

```
FString FSoftObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 38–48

```
40 Если (ensureMsgf(PropertyClass, TEXT("Soft object property missing PropertyClass: %s"), *GetFullNameSafe(this)))
42   Возвращает FString::Printf(TEXT("TSoftObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
44 Иначе
46   Возвращает TEXT("TSoftObjectPtr<UObject>")
```

<a id="sym-1246131"></a>

## FSoftObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 50 · function

```
FString FSoftObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 50–54

```
52 Записывает в ExtendedTypeText значение FString::Printf(TEXT("TSoftObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
53 Возвращает TEXT("SOFTOBJECT")
```

<a id="sym-1246132"></a>

## FSoftObjectProperty::GetID

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 56 · function

```
FName FSoftObjectProperty::GetID() const
```

AST · строки 56–60

```
59 Возвращает NAME_SoftObjectProperty
```

<a id="sym-1246133"></a>

## FSoftObjectProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 63 · function

```
bool FSoftObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 63–69

```
65 Объявляет — FSoftObjectPtr ObjectA = *(FSoftObjectPtr*)NotNullGet(A);
66 Объявляет — FSoftObjectPtr ObjectB = B ? *((FSoftObjectPtr*)B) : FSoftObjectPtr();
68 Возвращает ObjectA.GetUniqueID() == ObjectB.GetUniqueID()
```

<a id="sym-1246134"></a>

## FSoftObjectProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 71 · function

```
void FSoftObjectProperty::LinkInternal(FArchive & Ar)
```

AST · строки 71–75

```
73 Вызывает checkf(!HasAnyPropertyFlags(CPF_NonNullable), TEXT("Soft Object Properties can't be non nullable but \"%s\" is marked as CPF_NonNullable"), *GetFullName())
74 Вызывает Super::LinkInternal(Ar)
```

<a id="sym-1246135"></a>

## FSoftObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 77 · function

```
void FSoftObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 77–94

```
79 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
84 Если ( !UnderlyingArchive.IsObjectReferenceCollector() || UnderlyingArchive.IsModifyingWeakAndStrongReferences() || UnderlyingArchive.IsPersistent() )
86   Операция — Slot << *(FSoftObjectPtr*)NotNullGet(Value)
88 Иначе
92   Вызывает Slot.EnterStream()
```

<a id="sym-1246136"></a>

## FSoftObjectProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 96 · function

```
bool FSoftObjectProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 96–102

```
99 Операция — Ar << *(FSoftObjectPtr*)NotNullGet(Data)
101 Возвращает true
```

<a id="sym-1246137"></a>

## FSoftObjectProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 104 · function

```
void FSoftObjectProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 104–136

```
106 Объявляет — FSoftObjectPtr SoftObjectPtr;
108 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
110   Вызывает GetValue_InContainer(PropertyValueOrContainer, &SoftObjectPtr)
112 Иначе
114   Записывает в SoftObjectPtr значение *(FSoftObjectPtr*)PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType)
117 Объявляет — FSoftObjectPath SoftObjectPath;
118 Объявляет — UObject *Object = SoftObjectPtr.Get();
120 Если (Object)
122   Ветка препроцессора — #if WITH_EDITOR
124     Записывает в SoftObjectPath значение FEditorPathHelper::GetEditorPathFromReferencer(Object, Parent)
125     Ветка препроцессора — #else
127       Записывает в SoftObjectPath значение FSoftObjectPath(Object)
130 Иначе
132   Записывает в SoftObjectPath значение SoftObjectPtr.GetUniqueID()
135 Вызывает SoftObjectPath.ExportTextItem(ValueStr, SoftObjectPath, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1246138"></a>

## FSoftObjectProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 138 · function

```
const TCHAR * FSoftObjectProperty::ImportText_Internal(const TCHAR * InBuffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST с фрагментами · строки 138–194

```
140 Объявляет — FSoftObjectPath SoftObjectPath;
142 Объявляет — bool bImportTextSuccess = false;
143 Ветка препроцессора — #if WITH_EDITOR
144   Если (HasAnyPropertyFlags(CPF_EditorOnly))
146     Объявляет — FSoftObjectPathSerializationScope SerializationScope(NAME_None, NAME_None, ESoftObjectPathCollectType::EditorOnlyCollect, ESoftObjectPathSerializeType::AlwaysSerialize);
147     Записывает в bImportTextSuccess значение SoftObjectPath.ImportTextItem(InBuffer, PortFlags, Parent, ErrorText, GetLinker())
149   Фрагмент с неоднозначным синтаксисом — else
152 Записывает в bImportTextSuccess значение SoftObjectPath.ImportTextItem(InBuffer, PortFlags, Parent, ErrorText, GetLinker())
155 Если (bImportTextSuccess)
157   Ветка препроцессора — #if WITH_EDITOR
159     Если (FEditorPathHelper::IsEnabled())
161       Если (UObject* Object = SoftObjectPath.ResolveObject())
163         Записывает в SoftObjectPath значение FEditorPathHelper::GetEditorPathFromReferencer(Object, Parent)
168   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
170     Объявляет — FSoftObjectPtr SoftObjectPtr(SoftObjectPath);
171     Вызывает SetValue_InContainer(ContainerOrPropertyPtr, SoftObjectPtr)
173   Иначе
175     Объявляет — FSoftObjectPtr& SoftObjectPtr = *(FSoftObjectPtr*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
176     Записывает в SoftObjectPtr значение SoftObjectPath
178   Возвращает InBuffer
180 Иначе
182   Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
184     Объявляет — FSoftObjectPtr NullPtr(nullptr);
185     Вызывает SetValue_InContainer(ContainerOrPropertyPtr, NullPtr)
187   Иначе
189     Объявляет — FSoftObjectPtr& SoftObjectPtr = *(FSoftObjectPtr*)PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType);
190     Записывает в SoftObjectPtr значение nullptr
192   Возвращает nullptr
```

<a id="sym-1246139"></a>

## FSoftObjectProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 196 · function

```
EConvertFromTypeResult FSoftObjectProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 196–252

```
198 Объявляет — static FName NAME_AssetObjectProperty = "AssetObjectProperty";
199 Объявляет — static FName NAME_SoftObjectPath = "SoftObjectPath";
200 Объявляет — static FName NAME_SoftClassPath = "SoftClassPath";
201 Объявляет — static FName NAME_StringAssetReference = "StringAssetReference";
202 Объявляет — static FName NAME_StringClassReference = "StringClassReference";
204 Объявляет — FArchive& Archive = Slot.GetUnderlyingArchive();
206 Если (Tag.Type == NAME_AssetObjectProperty)
209   Объявляет — uint8* DestAddress = ContainerPtrToValuePtr<uint8>(Data, Tag.ArrayIndex);
211   Вызывает Tag.SerializeTaggedProperty(Slot, this, DestAddress, nullptr)
213   Если (Archive.IsCriticalError())
215     Возвращает EConvertFromTypeResult::CannotConvert
218   Возвращает EConvertFromTypeResult::Converted
220 Иначе
220   Если (Tag.Type == NAME_ObjectProperty)
225     Объявляет — FSoftObjectPtr* PropertyValue = GetPropertyValuePtr_InContainer(Data, Tag.ArrayIndex);
226     Вызывает check(PropertyValue)
228     Объявляет — FSerializedPropertyScope SerializedProperty(Archive, this);
229     Возвращает PropertyValue->GetUniqueID().SerializeFromMismatchedTag(Tag, Slot) ? EConvertFromTypeResult::Converted : EConvertFromTypeResult::UseSerializeItem
231   Иначе
231     Если (Tag.Type == NAME_StructProperty)
233       Объявляет — const FName StructName = Tag.GetType().GetParameterName(0);
234       Если (StructName == NAME_SoftObjectPath || StructName == NAME_SoftClassPath || StructName == NAME_StringAssetReference || StructName == NAME_StringClassReference)
237         Объявляет — FSoftObjectPath PreviousValue;
239         Объявляет — FSerializedPropertyScope SerializedProperty(Archive, this);
240         Вызывает PreviousValue.Serialize(Slot)
243         Объявляет — FSoftObjectPtr PreviousValueSoftObjectPtr;
244         Записывает в PreviousValueSoftObjectPtr значение PreviousValue
245         Вызывает SetPropertyValue_InContainer(Data, PreviousValueSoftObjectPtr, Tag.ArrayIndex)
247         Возвращает EConvertFromTypeResult::Converted
251 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1246140"></a>

## FSoftObjectProperty::LoadObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 254 · function

```
UObject * FSoftObjectProperty::LoadObjectPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 254–257

```
256 Возвращает GetPropertyValue(PropertyValueAddress).LoadSynchronous()
```

<a id="sym-1246141"></a>

## FSoftObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 259 · function

```
UObject * FSoftObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 259–262

```
261 Возвращает GetPropertyValue(PropertyValueAddress).Get()
```

<a id="sym-1246142"></a>

## FSoftObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 264 · function

```
TObjectPtr<UObject> FSoftObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 264–267

```
266 Возвращает TObjectPtr<UObject>(GetPropertyValue(PropertyValueAddress).Get())
```

<a id="sym-1246143"></a>

## FSoftObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 269 · function

```
UObject * FSoftObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 269–274

```
271 Объявляет — UObject* Result = nullptr;
272 Вызывает GetWrappedUObjectPtrValues<FSoftObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
273 Возвращает Result
```

<a id="sym-1246144"></a>

## FSoftObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 276 · function

```
TObjectPtr<UObject> FSoftObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 276–281

```
278 Объявляет — TObjectPtr<UObject> Result = nullptr;
279 Вызывает GetWrappedUObjectPtrValues<FSoftObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
280 Возвращает Result
```

<a id="sym-1246145"></a>

## FSoftObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 283 · function

```
void FSoftObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

AST · строки 283–286

```
285 Вызывает SetPropertyValue(PropertyValueAddress, TCppType(Value))
```

<a id="sym-1246146"></a>

## FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 288 · function

```
void FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

AST · строки 288–291

```
290 Вызывает SetPropertyValue(PropertyValueAddress, TCppType(Ptr))
```

<a id="sym-1246147"></a>

## FSoftObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 293 · function

```
void FSoftObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex) const
```

AST · строки 293–296

```
295 Вызывает SetWrappedUObjectPtrValues<FSoftObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Value, ArrayIndex, 1)
```

<a id="sym-1246148"></a>

## FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 298 · function

```
void FSoftObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex) const
```

AST · строки 298–301

```
300 Вызывает SetWrappedUObjectPtrValues<FSoftObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Ptr, ArrayIndex, 1)
```

<a id="sym-1246149"></a>

## FSoftObjectProperty::AllowCrossLevel

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 303 · function

```
bool FSoftObjectProperty::AllowCrossLevel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 303–306

```
305 Возвращает true
```

<a id="sym-1246150"></a>

## FSoftObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertySoftObjectPtr.cpp, строка 308 · function

```
uint32 FSoftObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 308–311

```
310 Возвращает GetTypeHash(GetPropertyValue(Src))
```

<a id="sym-1246151"></a>

## UE::FUnknownPropertyTreeAnnotation::IsDefault

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 26 · function

```
bool UE::FUnknownPropertyTreeAnnotation::IsDefault() const
```

AST · строки 26–29

```
28 Возвращает !Tree.IsValid()
```

<a id="sym-1246152"></a>

## UE::GetUnknownPropertyTreeAnnotations

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 36 · function

```
UE_AUTORTFM_ALWAYS_OPEN FUnknownPropertyTreeAnnotationStore & UE::GetUnknownPropertyTreeAnnotations()
```

Границы Ctags · строки 36–40

```
38 Объявляет — static FUnknownPropertyTreeAnnotationStore Annotations;
39 Возвращает Annotations
```

<a id="sym-1246153"></a>

## UE::FUnknownPropertyTree::FUnknownPropertyTree

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 42 · function

```
UE::FUnknownPropertyTree::FUnknownPropertyTree(const UObject * InOwner)
```

AST · строки 42–45

```
43 Инициализирует — : Owner(InOwner)
44 Пустое тело функции.
```

<a id="sym-1246154"></a>

## UE::FUnknownPropertyTree::Find

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 47 · function

```
TSharedPtr<FPropertyPathNameTree> UE::FUnknownPropertyTree::Find() const
```

AST · строки 47–50

```
49 Возвращает GetUnknownPropertyTreeAnnotations().GetAnnotation(Owner).Tree
```

<a id="sym-1246155"></a>

## UE::FUnknownPropertyTree::FindOrCreate

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 52 · function

```
TSharedPtr<FPropertyPathNameTree> UE::FUnknownPropertyTree::FindOrCreate()
```

AST · строки 52–62

```
54 Объявляет — FUnknownPropertyTreeAnnotationStore& Store = GetUnknownPropertyTreeAnnotations();
55 Объявляет — TSharedPtr<FPropertyPathNameTree> Tree = Store.GetAnnotation(Owner).Tree;
56 Если (!Tree)
58   Записывает в Tree значение MakeShared<FPropertyPathNameTree>()
59   Вызывает Store.AddAnnotation(Owner, {Tree})
61 Возвращает Tree
```

<a id="sym-1246156"></a>

## UE::FUnknownPropertyTree::Destroy

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 64 · function

```
void UE::FUnknownPropertyTree::Destroy()
```

AST · строки 64–67

```
66 Вызывает GetUnknownPropertyTreeAnnotations().RemoveAnnotation(Owner)
```

<a id="sym-1246157"></a>

## UE::FUnknownEnumNamesAnnotation::IsDefault

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 73 · function

```
bool UE::FUnknownEnumNamesAnnotation::IsDefault() const
```

AST · строки 73–76

```
75 Возвращает !Enums.IsValid()
```

<a id="sym-1246158"></a>

## UE::GetUnknownEnumNamesAnnotations

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 89 · function

```
UE_AUTORTFM_ALWAYS_OPEN FUnknownEnumNamesAnnotationStore & UE::GetUnknownEnumNamesAnnotations()
```

Границы Ctags · строки 89–93

```
91 Объявляет — static FUnknownEnumNamesAnnotationStore Annotations;
92 Возвращает Annotations
```

<a id="sym-1246159"></a>

## UE::FUnknownEnumNames::FUnknownEnumNames

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 95 · function

```
UE::FUnknownEnumNames::FUnknownEnumNames(const UObject * InOwner)
```

AST · строки 95–98

```
96 Инициализирует — : Owner(InOwner)
97 Пустое тело функции.
```

<a id="sym-1246160"></a>

## UE::FUnknownEnumNames::Add

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 100 · function

```
void UE::FUnknownEnumNames::Add(const UEnum * Enum,FPropertyTypeName EnumTypeName,FName EnumValueName)
```

AST · строки 100–150

```
102 Вызывает checkf(Enum || !EnumTypeName.IsEmpty(), TEXT("FUnknownEnumNames::Add() requires an enum or its type name. Owner: %s"), *Owner->GetPathName())
104 Если (EnumTypeName.IsEmpty())
106   Объявляет — FPropertyTypeNameBuilder Builder;
107   Вызывает Builder.AddPath(Enum)
108   Записывает в EnumTypeName значение Builder.Build()
111 Объявляет — FUnknownEnumNamesAnnotationStore& Store = GetUnknownEnumNamesAnnotations();
112 Объявляет — TSharedPtr<TMap<FPropertyTypeName, FUnknownEnumNamesAnnotation::FInfo>> Enums = Store.GetAnnotation(Owner).Enums;
113 Если (!Enums)
115   Записывает в Enums значение MakeShared<TMap<FPropertyTypeName, FUnknownEnumNamesAnnotation::FInfo>>()
116   Вызывает Store.AddAnnotation(Owner, {Enums})
119 Объявляет — FUnknownEnumNamesAnnotation::FInfo& Info = Enums->FindOrAdd(EnumTypeName);
121 Объявляет — TStringBuilder<128> EnumValueString(InPlace, EnumValueName);
122 Если (String::FindFirstChar(EnumValueString, TEXT('|')) == INDEX_NONE)
124   Если (int32 ColonIndex = String::FindFirst(EnumValueString, TEXTVIEW("::")); ColonIndex != INDEX_NONE)
126     Вызывает Info.Names.Emplace(EnumValueString.ToView().RightChop(ColonIndex + TEXTVIEW("::").Len()))
128   Иначе
130     Вызывает Info.Names.Add(EnumValueName)
133 Иначе
135   Записывает в Info.bHasFlags значение true
136   Вызывает String::ParseTokens(EnumValueString, TEXT('|'), [&Info, Enum](FStringView Token) { FName Name(Token); if (!Enum || Enum->GetIndexByName(Name) == INDEX_NONE) { Info.Names.Add(Name); } }, String::EParseTokensOptions::SkipEmpty | String::EParseTokensOptions::Trim)
146 Если (!Info.bHasFlags && Enum && Enum->HasAnyEnumFlags(EEnumFlags::Flags))
148   Записывает в Info.bHasFlags значение true
```

<a id="sym-1246161"></a>

## UE::FUnknownEnumNames::Add::__anonf75ea9eb0102

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 137 · function

```
UE::FUnknownEnumNames::Add::__anonf75ea9eb0102(FStringView Token)
```

Лямбда AST · строки 137–143

```
136 Захват лямбды — [&Info, Enum]
138 Объявляет — FName Name(Token);
139 Если (!Enum || Enum->GetIndexByName(Name) == INDEX_NONE)
141   Вызывает Info.Names.Add(Name)
```

<a id="sym-1246162"></a>

## UE::FUnknownEnumNames::Find

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 152 · function

```
void UE::FUnknownEnumNames::Find(FPropertyTypeName EnumTypeName,TArray<FName> & OutNames,bool & bOutHasFlags) const
```

AST · строки 152–167

```
154 Вызывает checkf(!EnumTypeName.IsEmpty(), TEXT("FUnknownEnumNames::Find() requires an enum type name. Owner: %s"), *Owner->GetPathName())
156 Вызывает OutNames.Empty()
157 Записывает в bOutHasFlags значение false
159 Если (TSharedPtr<TMap<FPropertyTypeName, FUnknownEnumNamesAnnotation::FInfo>> Enums = GetUnknownEnumNamesAnnotations().GetAnnotation(Owner).Enums)
161   Если (const FUnknownEnumNamesAnnotation::FInfo* Info = Enums->Find(EnumTypeName))
163     Записывает в OutNames значение Info->Names.Array()
164     Записывает в bOutHasFlags значение Info->bHasFlags
```

<a id="sym-1246163"></a>

## UE::FUnknownEnumNames::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 169 · function

```
bool UE::FUnknownEnumNames::IsEmpty() const
```

AST · строки 169–172

```
171 Возвращает GetUnknownEnumNamesAnnotations().GetAnnotation(Owner).IsDefault()
```

<a id="sym-1246164"></a>

## UE::FUnknownEnumNames::Destroy

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 174 · function

```
void UE::FUnknownEnumNames::Destroy()
```

AST · строки 174–177

```
176 Вызывает GetUnknownEnumNamesAnnotations().RemoveAnnotation(Owner)
```

<a id="sym-1246165"></a>

## UE::AppendHash

Source/Runtime/CoreUObject/Private/UObject/PropertyStateTracking.cpp, строка 179 · function

```
void UE::AppendHash(FBlake3 & Builder,const FUnknownEnumNames & EnumNames)
```

AST · строки 179–202

```
181 Если (TSharedPtr<TMap<FPropertyTypeName, FUnknownEnumNamesAnnotation::FInfo>> Enums = GetUnknownEnumNamesAnnotations().GetAnnotation(EnumNames.Owner).Enums)
183   Объявляет — TArray<FPropertyTypeName, TInlineAllocator<4>> Keys;
184   Вызывает Enums->GetKeys(Keys)
185   Вызывает Algo::Sort(Keys)
187   Перебор — for (const FPropertyTypeName& Key : Keys)
189     Вызывает AppendHash(Builder, Key)
190     Объявляет — const FUnknownEnumNamesAnnotation::FInfo& Info = Enums->FindChecked(Key);
191     Объявляет — TArray<FName, TInlineAllocator<4>> Names;
192     Вызывает Names.Reserve(Info.Names.Num())
193     Вызывает Algo::Copy(Info.Names, Names)
194     Вызывает Algo::Sort(Names, FNameLexicalLess())
195     Перебор — for (const FName& Name : Names)
197       Вызывает AppendHash(Builder, Name)
199     Вызывает Builder.Update(&Info.bHasFlags, sizeof(Info.bHasFlags))
```

<a id="sym-1246166"></a>

## PreloadInnerStructMembers

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 16 · function

```
void PreloadInnerStructMembers(FStructProperty * StructProperty)
```

AST · строки 16–40

```
18 Если (UseCircularDependencyLoadDeferring())
20   Объявляет — uint32 PropagatedLoadFlags = 0;
21   Если (FLinkerLoad* Linker = StructProperty->GetLinker())
23     Обновляет PropagatedLoadFlags операцией |= с (Linker->LoadFlags & LOAD_DeferDependencyLoads)
26   Если (UScriptStruct* Struct = StructProperty->Struct)
28     Если (FLinkerLoad* StructLinker = Struct->GetLinker())
30       Объявляет — UE::TUniqueLock ScopeLock(StructLinker->Mutex);
31       Объявляет — TGuardValue<uint32> LoadFlagGuard(StructLinker->LoadFlags, StructLinker->LoadFlags | PropagatedLoadFlags);
32       Вызывает Struct->RecursivelyPreload()
36 Иначе
38   Вызывает StructProperty->Struct->RecursivelyPreload()
```

<a id="sym-1246167"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 46 · function

```
IMPLEMENT_FIELD(FStructProperty)
```

Передаёт управление SetElementSize с аргументами 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 46–53

```
52 Вызывает SetElementSize(0)
```

<a id="sym-1246168"></a>

## GetStructComputedPropertyFlags

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 55 · function

```
EPropertyFlags GetStructComputedPropertyFlags(const UECodeGen_Private::FStructPropertyParams & Prop)
```

AST · строки 55–64

```
57 Объявляет — EPropertyFlags ComputedPropertyFlags = CPF_None;
58 Объявляет — UScriptStruct* Struct = Prop.ScriptStructFunc ? Prop.ScriptStructFunc(ETypeConstructPhase::Outer) : nullptr;
59 Если (Struct && Struct->GetCppStructOps())
61   Записывает в ComputedPropertyFlags значение Struct->GetCppStructOps()->GetComputedPropertyFlags()
63 Возвращает ComputedPropertyFlags
```

<a id="sym-1246169"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 66 · function

```
FStructProperty::FStructProperty(FFieldVariant InOwner,const UECodeGen_Private::FStructPropertyParams & Prop)
```

AST · строки 66–70

```
67 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop, GetStructComputedPropertyFlags(Prop))
69 Записывает в Struct значение Prop.ScriptStructFunc ? Prop.ScriptStructFunc(ETypeConstructPhase::Outer) : nullptr
```

<a id="sym-1246170"></a>

## FStructProperty::FStructProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 73 · function

```
FStructProperty::FStructProperty(UField * InField)
```

AST · строки 73–79

```
74 Инициализирует — : Super(InField)
76 Объявляет — UStructProperty* SourceProperty = CastChecked<UStructProperty>(InField);
77 Записывает в Struct значение SourceProperty->Struct
78 Вызывает check(GetElementSize() == SourceProperty->ElementSize)
```

<a id="sym-1246171"></a>

## FStructProperty::GetMinAlignment

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 82 · function

```
int32 FStructProperty::GetMinAlignment() const
```

Возвращает результат Struct->GetMinAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Struct->GetMinAlignment()
```

<a id="sym-1246172"></a>

## FStructProperty::PostDuplicate

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 87 · function

```
void FStructProperty::PostDuplicate(const FField & InField)
```

AST · строки 87–92

```
89 Объявляет — const FStructProperty& Source = static_cast<const FStructProperty&>(InField);
90 Записывает в Struct значение Source.Struct
91 Вызывает Super::PostDuplicate(InField)
```

<a id="sym-1246173"></a>

## FStructProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 94 · function

```
void FStructProperty::LinkInternal(FArchive & Ar)
```

AST · строки 94–137

```
102 Если (Struct)
105   Вызывает Ar.Preload(Struct)
107 Иначе
109   Вызывает UE_LOGF(LogProperty, Error, "Struct type unknown for property '%ls'; perhaps the USTRUCT() was renamed or deleted?", *GetFullName())
110   Записывает в Struct значение GetFallbackStruct()
112 Вызывает PreloadInnerStructMembers(this)
114 Вызывает SetElementSize(Align(Struct->PropertiesSize, Struct->GetMinAlignment()))
115 Если (UScriptStruct::ICppStructOps* Ops = Struct->GetCppStructOps())
117   Обновляет PropertyFlags операцией |= с Ops->GetComputedPropertyFlags()
119 Иначе
122   Обновляет PropertyFlags операцией |= с CPF_HasGetValueTypeHash
125 Если (Struct->StructFlags & STRUCT_ZeroConstructor)
127   Обновляет PropertyFlags операцией |= с CPF_ZeroConstructor
129 Если (Struct->StructFlags & STRUCT_IsPlainOldData)
131   Обновляет PropertyFlags операцией |= с CPF_IsPlainOldData
133 Если (Struct->StructFlags & STRUCT_NoDestructor)
135   Обновляет PropertyFlags операцией |= с CPF_NoDestructor
```

<a id="sym-1246174"></a>

## FStructProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 139 · function

```
bool FStructProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

Возвращает результат Struct->CompareScriptStruct с аргументами A, B, PortFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Struct->CompareScriptStruct(A, B, PortFlags)
```

<a id="sym-1246175"></a>

## FStructProperty::UseBinaryOrNativeSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 144 · function

```
bool FStructProperty::UseBinaryOrNativeSerialization(const FArchive & Ar) const
```

AST · строки 144–155

```
146 Если (Super::UseBinaryOrNativeSerialization(Ar))
148   Возвращает true
151 Вызывает check(Struct)
152 Объявляет — const bool bUseBinarySerialization = Struct->UseBinarySerialization(Ar);
153 Объявляет — const bool bUseNativeSerialization = Struct->UseNativeSerialization();
154 Возвращает bUseBinarySerialization || bUseNativeSerialization
```

<a id="sym-1246176"></a>

## FStructProperty::FindInnerPropertyInstance

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 157 · function

```
bool FStructProperty::FindInnerPropertyInstance(FName PropertyName,const void * Data,const FProperty * & OutProp,const void * & OutData) const
```

Возвращает результат Struct->FindInnerPropertyInstance с аргументами PropertyName, Data, OutProp, OutData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает Struct->FindInnerPropertyInstance(PropertyName, Data, OutProp, OutData)
```

<a id="sym-1246177"></a>

## FStructProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 162 · function

```
uint32 FStructProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 162–166

```
164 Вызывает check(Struct)
165 Возвращает Struct->GetStructTypeHash(Src)
```

<a id="sym-1246178"></a>

## FStructProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 168 · function

```
void FStructProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST · строки 168–173

```
170 Объявляет — FScopedPlaceholderPropertyTracker ImportPropertyTracker(this);
172 Вызывает Struct->SerializeItem(Slot, Value, Defaults)
```

<a id="sym-1246179"></a>

## FStructProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 175 · function

```
bool FStructProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 175–196

```
180 Если (Struct->StructFlags & STRUCT_NetSerializeNative)
182   Объявляет — UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps();
183   Вызывает check(CppStructOps)
184   Объявляет — bool bSuccess = true;
185   Объявляет — bool bMapped = CppStructOps->NetSerialize(Ar, Map, bSuccess, Data);
186   Если (!bSuccess)
188     Вызывает UE_LOGF(LogProperty, Warning, "Native NetSerialize %ls (%ls) failed.", *GetFullName(), *Struct->GetFullName() )
190   Возвращает bMapped
193 Вызывает UE_LOGF( LogProperty, Fatal, "Deprecated code path" )
195 Возвращает 1
```

<a id="sym-1246180"></a>

## FStructProperty::SupportsNetSharedSerialization

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 198 · function

```
bool FStructProperty::SupportsNetSharedSerialization() const
```

AST · строки 198–201

```
200 Возвращает !(Struct->StructFlags & STRUCT_NetSerializeNative) || (Struct->StructFlags & STRUCT_NetSharedSerialization)
```

<a id="sym-1246181"></a>

## FStructProperty::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 203 · function

```
void FStructProperty::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 203–207

```
205 Вызывает Super::GetPreloadDependencies(OutDeps)
206 Вызывает OutDeps.Add(Struct)
```

<a id="sym-1246182"></a>

## FStructProperty::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 209 · function

```
void FStructProperty::Serialize(FArchive & Ar)
```

AST · строки 209–244

```
211 Вызывает Super::Serialize( Ar )
213 Объявляет — static UScriptStruct* FallbackStruct = GetFallbackStruct();
215 Если (Ar.IsPersistent() && Ar.GetLinker() && Ar.IsLoading() && !Struct)
218   Записывает в Struct значение FallbackStruct
221 Операция — Ar << Struct
222 Ветка препроцессора — #if WITH_EDITOR
223   Если (Ar.IsPersistent() && Ar.GetLinker())
225     Если (!Struct && Ar.IsLoading())
227       Вызывает UE_LOGF(LogProperty, Error, "FStructProperty::Serialize Loading: Property '%ls'. Unknown structure.", *GetFullName())
228       Записывает в Struct значение FallbackStruct
230     Иначе
230       Если ((FallbackStruct == Struct) && Ar.IsSaving())
232         Вызывает UE_LOGF(LogProperty, Error, "FStructProperty::Serialize Saving: Property '%ls'. FallbackStruct structure.", *GetFullName())
236 Если (Struct)
238   Вызывает PreloadInnerStructMembers(this)
240 Иначе
242   Вызывает ensure(true)
```

<a id="sym-1246183"></a>

## FStructProperty::AddReferencedObjects

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 245 · function

```
void FStructProperty::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 245–249

```
247 Вызывает Collector.AddReferencedObject(Struct)
248 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-1246184"></a>

## FStructProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 251 · function

```
FString FStructProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

Возвращает результат Struct->GetStructCPPName с аргументами CPPExportFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает Struct->GetStructCPPName(CPPExportFlags)
```

<a id="sym-1246185"></a>

## FStructProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 256 · function

```
FString FStructProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 256–260

```
258 Записывает в ExtendedTypeText значение GetCPPType(NULL, CPPF_None)
259 Возвращает TEXT("STRUCT")
```

<a id="sym-1246186"></a>

## FStructProperty::ExportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 262 · function

```
void FStructProperty::ExportText_Internal(FString & ValueStr,TNotNull<const void * > PropertyValueOrContainer,EPropertyPointerType PropertyPointerType,const void * DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 262–285

```
264 Объявляет — void* StructData = nullptr;
265 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
267   Объявляет — int32 RequiredAllocSize = Struct->GetStructureSize();
268   Записывает в StructData значение FMemory::Malloc(RequiredAllocSize)
269   Вызывает Struct->InitializeStruct(StructData)
270   Вызывает GetValue_InContainer(PropertyValueOrContainer, StructData)
272 Иначе
274   Записывает в StructData значение PointerToValuePtr(PropertyValueOrContainer, PropertyPointerType)
277 Вызывает Struct->ExportText(ValueStr, StructData, DefaultValue, Parent, PortFlags, ExportRootScope, true)
279 Если (PropertyPointerType == EPropertyPointerType::Container && HasGetter())
281   Вызывает Struct->DestroyStruct(StructData)
282   Вызывает FMemory::Free(StructData)
283   Записывает в StructData значение nullptr
```

<a id="sym-1246187"></a>

## FStructProperty::ImportText_Internal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 287 · function

```
const TCHAR * FStructProperty::ImportText_Internal(const TCHAR * InBuffer,TNotNull<void * > ContainerOrPropertyPtr,EPropertyPointerType PropertyPointerType,UObject * Parent,int32 PortFlags,FOutputDevice * ErrorText) const
```

AST · строки 287–339

```
289 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
290   Объявляет — FScopedPlaceholderPropertyTracker ImportPropertyTracker(this);
292   Объявляет — uint32 PropagatedLoadFlags = 0;
293   Если (FLinkerLoad* Linker = GetLinker())
295     Обновляет PropagatedLoadFlags операцией |= с (Linker->LoadFlags & LOAD_DeferDependencyLoads)
298   Объявляет — uint32 OldFlags = 0;
299   Объявляет — FLinkerLoad* StructLinker = Struct->GetLinker();
300   Объявляет — TOptional<UE::TUniqueLock<UE::FRecursiveMutex>> OptionalMutex;
301   Если (StructLinker)
303     Вызывает OptionalMutex.Emplace(StructLinker->Mutex)
304     Записывает в OldFlags значение StructLinker->LoadFlags
305     Обновляет StructLinker->LoadFlags операцией |= с OldFlags | PropagatedLoadFlags
308 Объявляет — void* StructData = nullptr;
309 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
311   Объявляет — int32 RequiredAllocSize = Struct->GetStructureSize();
312   Записывает в StructData значение FMemory::Malloc(RequiredAllocSize)
313   Вызывает Struct->InitializeStruct(StructData)
314   Вызывает GetValue_InContainer(ContainerOrPropertyPtr, StructData)
316 Иначе
318   Записывает в StructData значение PointerToValuePtr(ContainerOrPropertyPtr, PropertyPointerType)
321 Объявляет — const TCHAR* Result = Struct->ImportText(InBuffer, StructData, Parent, PortFlags, ErrorText, [this]() { return GetName(); }, true);
323 Если (PropertyPointerType == EPropertyPointerType::Container && HasSetter())
325   Вызывает SetValue_InContainer(ContainerOrPropertyPtr, StructData)
326   Вызывает Struct->DestroyStruct(StructData)
327   Вызывает FMemory::Free(StructData)
328   Записывает в StructData значение nullptr
331 Ветка препроцессора — #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING
332   Если (StructLinker)
334     Записывает в StructLinker->LoadFlags значение OldFlags
338 Возвращает Result
```

<a id="sym-1246188"></a>

## FStructProperty::ImportText_Internal::__anon50006abc0102

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 321 · function

```
FStructProperty::ImportText_Internal::__anon50006abc0102()
```

Лямбда AST · строки 321–321

```
321 Захват лямбды — [this]
321 Возвращает GetName()
```

<a id="sym-1246189"></a>

## FStructProperty::CopyValuesInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 341 · function

```
void FStructProperty::CopyValuesInternal(void * Dest,void const * Src,int32 Count) const
```

Передаёт управление Struct->CopyScriptStruct с аргументами Dest, Src, Count. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает Struct->CopyScriptStruct(Dest, Src, Count)
```

<a id="sym-1246190"></a>

## FStructProperty::InitializeValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 346 · function

```
void FStructProperty::InitializeValueInternal(void * InDest) const
```

Передаёт управление Struct->InitializeStruct с аргументами InDest, ArrayDim. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает Struct->InitializeStruct(InDest, ArrayDim)
```

<a id="sym-1246191"></a>

## FStructProperty::ClearValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 351 · function

```
void FStructProperty::ClearValueInternal(void * Data) const
```

Передаёт управление Struct->ClearScriptStruct с аргументами Data, 1. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает Struct->ClearScriptStruct(Data, 1)
```

<a id="sym-1246192"></a>

## FStructProperty::DestroyValueInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 356 · function

```
void FStructProperty::DestroyValueInternal(void * Dest) const
```

Передаёт управление Struct->DestroyStruct с аргументами Dest, ArrayDim. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает Struct->DestroyStruct(Dest, ArrayDim)
```

<a id="sym-1246193"></a>

## FStructProperty::ContainsClearOnFinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 361 · function

```
bool FStructProperty::ContainsClearOnFinishDestroyInternal(TArray<const FStructProperty * > & EncounteredStructProps) const
```

AST · строки 361–398

```
364 Если (EncounteredStructProps.Contains(this))
366   Возвращает false
369 Если (!Struct)
371   Вызывает UE_LOGF(LogGarbage, Warning, "Broken FStructProperty does not have a UStruct: %ls", *GetFullName() )
372   Возвращает false
375 Если (const UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps())
377   Если (CppStructOps->HasClearOnFinishDestroy())
379     Возвращает true
383 Вызывает EncounteredStructProps.Add(this)
385 Объявляет — bool bValue = false;
386 Цикл — for (const FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
388   Если (Property->ContainsFinishDestroy(EncounteredStructProps))
390     Записывает в bValue значение true
391     Выходит из ближайшего цикла или switch — break;
395 Вызывает EncounteredStructProps.RemoveSingleSwap(this, EAllowShrinking::No)
397 Возвращает bValue
```

<a id="sym-1246194"></a>

## FStructProperty::FinishDestroyInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 400 · function

```
void FStructProperty::FinishDestroyInternal(void * Data) const
```

AST · строки 400–421

```
402 Объявляет — const int32 Stride = Struct->GetStructureSize();
404 Если (UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps())
406   Если (CppStructOps->HasClearOnFinishDestroy())
408     Вызывает Struct->ClearScriptStruct(Data, ArrayDim)
409     Завершает вызов без значения
413 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < ArrayDim; ArrayIndex++)
415   Объявляет — uint8* ItemData = (uint8*)Data + ArrayIndex * Stride;
416   Цикл — for (const FProperty* Property = Struct->PropertyLink; Property; Property = Property->PropertyLinkNext)
418     Вызывает Property->FinishDestroy(Property->ContainerPtrToValuePtr<void>(ItemData))
```

<a id="sym-1246195"></a>

## FStructProperty::HasIntrusiveUnsetOptionalState

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 423 · function

```
bool FStructProperty::HasIntrusiveUnsetOptionalState() const
```

AST · строки 423–430

```
425 Если (UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps())
427   Возвращает CppStructOps->HasIntrusiveUnsetOptionalState()
429 Возвращает false
```

<a id="sym-1246196"></a>

## FStructProperty::InitializeIntrusiveUnsetOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 432 · function

```
void FStructProperty::InitializeIntrusiveUnsetOptionalValue(void * Data) const
```

AST · строки 432–440

```
434 Если (UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps())
436   Вызывает CppStructOps->InitializeIntrusiveUnsetOptionalValue(Data)
437   Завершает вызов без значения
439 Вызывает checkf(false, TEXT("This should only be called when there is an intrusive unset state, which requires CppStructOps"))
```

<a id="sym-1246197"></a>

## FStructProperty::IsIntrusiveOptionalValueSet

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 442 · function

```
bool FStructProperty::IsIntrusiveOptionalValueSet(const void * Data) const
```

AST · строки 442–450

```
444 Если (UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps())
446   Возвращает CppStructOps->IsIntrusiveOptionalValueSet(Data)
448 Вызывает checkf(false, TEXT("This should only be called when there is an intrusive unset state, which requires CppStructOps"))
449 Возвращает false
```

<a id="sym-1246198"></a>

## FStructProperty::ClearIntrusiveOptionalValue

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 452 · function

```
void FStructProperty::ClearIntrusiveOptionalValue(void * Data) const
```

AST · строки 452–460

```
454 Если (UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps())
456   Вызывает CppStructOps->ClearIntrusiveOptionalValue(Data)
457   Завершает вызов без значения
459 Вызывает checkf(false, TEXT("This should only be called when there is an intrusive unset state, which requires CppStructOps"))
```

<a id="sym-1246199"></a>

## FStructProperty::InstanceSubobjects

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 470 · function

```
void FStructProperty::InstanceSubobjects(void * Data,void const * DefaultData,TNotNull<UObject * > InOwner,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 470–476

```
472 Цикл — for (int32 Index = 0; Index < ArrayDim; Index++)
474   Вызывает Struct->InstanceSubobjectTemplates( (uint8*)Data + GetElementSize() * Index, DefaultData ? (uint8*)DefaultData + GetElementSize() * Index : NULL, Struct, InOwner, InstanceGraph )
```

<a id="sym-1246200"></a>

## FStructProperty::SameType

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 478 · function

```
bool FStructProperty::SameType(const FProperty * Other) const
```

AST · строки 478–481

```
480 Возвращает Super::SameType(Other) && (Struct == ((FStructProperty*)Other)->Struct)
```

<a id="sym-1246201"></a>

## FStructProperty::ConvertFromType

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 483 · function

```
EConvertFromTypeResult FStructProperty::ConvertFromType(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot,uint8 * Data,const UStruct * DefaultsStruct,const uint8 * Defaults)
```

AST · строки 483–535

```
485 Если (Struct)
487   Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
488   Объявляет — const bool bCanSerialize = CanSerializeFromTypeName(Tag.GetType());
490   Если ((Struct->StructFlags & STRUCT_SerializeFromMismatchedTag) && !bCanSerialize)
492     Объявляет — UScriptStruct::ICppStructOps* CppStructOps = Struct->GetCppStructOps();
493     Вызывает check(CppStructOps && (CppStructOps->HasSerializeFromMismatchedTag() || CppStructOps->HasStructuredSerializeFromMismatchedTag()))
494     Объявляет — void* DestAddress = ContainerPtrToValuePtr<void>(Data, Tag.ArrayIndex);
495     Если (CppStructOps->HasStructuredSerializeFromMismatchedTag() && CppStructOps->StructuredSerializeFromMismatchedTag(Tag, Slot, DestAddress))
497       Возвращает EConvertFromTypeResult::Converted
499     Иначе
501       Объявляет — FArchiveUObjectFromStructuredArchive Adapter(Slot);
502       Если (CppStructOps->HasSerializeFromMismatchedTag() && CppStructOps->SerializeFromMismatchedTag(Tag, Adapter.GetArchive(), DestAddress))
504         Возвращает EConvertFromTypeResult::Converted
506       Иначе
506         Если (((Struct->StructFlags & STRUCT_SerializeNative) == 0) && CppStructOps->HasSerializeFromMismatchedTag() && CppStructOps->IsUECoreVariant())
509           Если (Tag.GetType().GetParameterName(0) == NAME_Transform)
511             Вызывает Struct->SerializeTaggedProperties(Slot, (uint8*)DestAddress, Struct, nullptr)
512             Возвращает EConvertFromTypeResult::Converted
516           Возвращает EConvertFromTypeResult::UseSerializeItem
518         Иначе
520           Вызывает UE_LOGF(LogClass, Warning, "SerializeFromMismatchedTag failed: Type mismatch in %ls - Previous (%ls) Current(%ls) in package: %ls", *WriteToString<32>(Tag.Name), *WriteToString<64>(Tag.GetType()), *WriteToString<64>(UE::FPropertyTypeName(this)), *UnderlyingArchive.GetArchiveName())
522           Возвращает EConvertFromTypeResult::CannotConvert
527   Если (Tag.Type == NAME_StructProperty && !bCanSerialize && (UnderlyingArchive.UEVer() >= VER_UE4_STRUCT_GUID_IN_PROPERTY_TAG || !UseBinaryOrNativeSerialization(UnderlyingArchive)))
529     Вызывает UE_LOGF(LogClass, Warning, "Struct Property %ls has a struct type mismatch (tag %ls != prop %ls) in package: %ls. If that struct got renamed, add an entry to ActiveStructRedirects.", *WriteToString<32>(Tag.Name), *WriteToString<64>(Tag.GetType().GetParameter(0)), *WriteToString<64>(UE::FPropertyTypeName(this).GetParameter(0)), *UnderlyingArchive.GetArchiveName())
531     Возвращает EConvertFromTypeResult::CannotConvert
534 Возвращает EConvertFromTypeResult::UseSerializeItem
```

<a id="sym-1246202"></a>

## FStructProperty::AppendSchemaHash

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 538 · function

```
void FStructProperty::AppendSchemaHash(FBlake3 & Builder,bool bSkipEditorOnly) const
```

AST · строки 538–546

```
540 Вызывает Super::AppendSchemaHash(Builder, bSkipEditorOnly)
541 Если (Struct)
543   Объявляет — const FIoHash& StructSchemaHash = Struct->GetSchemaHash(bSkipEditorOnly);
544   Вызывает Builder.Update(&StructSchemaHash, sizeof(StructSchemaHash))
```

<a id="sym-1246203"></a>

## FStructProperty::LoadTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 549 · function

```
bool FStructProperty::LoadTypeName(UE::FPropertyTypeName Type,const FPropertyTag * Tag)
```

AST · строки 549–578

```
551 Если (!Super::LoadTypeName(Type, Tag))
553   Возвращает false
556 Объявляет — const UE::FPropertyTypeName TypePath = Type.GetParameter(0);
557 Если ((Struct = UE::FindObjectByTypePath<UScriptStruct>(TypePath)))
559   Возвращает true
568 Ветка препроцессора — #if WITH_EDITORONLY_DATA
569   Если (Tag && Tag->SerializeType == EPropertyTagSerializeType::Property)
571     Записывает в Struct значение GetFallbackStruct()
572     Вызывает SetMetaData(UE::NAME_OriginalType, *WriteToString<256>(TypePath))
573     Возвращает true
577 Возвращает false
```

<a id="sym-1246204"></a>

## FStructProperty::SaveTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 580 · function

```
void FStructProperty::SaveTypeName(UE::FPropertyTypeNameBuilder & Type) const
```

AST с фрагментами · строки 580–603

```
582 Вызывает Super::SaveTypeName(Type)
584 Объявляет — const UScriptStruct* LocalStruct = Struct;
585 Вызывает check(LocalStruct)
587 Вызывает Type.BeginParameters()
588 Ветка препроцессора — #if WITH_EDITORONLY_DATA
589   Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty())
591     Вызывает Type.AddType(OriginalType)
593   Фрагмент с неоднозначным синтаксисом — else
596 Вызывает Type.AddPath(LocalStruct)
598 Если (const FGuid StructGuid = LocalStruct->GetCustomGuid(); StructGuid.IsValid())
600   Вызывает Type.AddGuid(StructGuid)
602 Вызывает Type.EndParameters()
```

<a id="sym-1246205"></a>

## FStructProperty::CanSerializeFromTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 605 · function

```
bool FStructProperty::CanSerializeFromTypeName(UE::FPropertyTypeName Type) const
```

AST · строки 605–637

```
607 Если (!Super::CanSerializeFromTypeName(Type))
609   Возвращает false
612 Объявляет — const UScriptStruct* LocalStruct = Struct;
613 Вызывает check(LocalStruct)
615 Объявляет — const FName StructName = Type.GetParameterName(0);
616 Если (StructName == LocalStruct->GetFName())
618   Возвращает true
621 Объявляет — const FName StructGuidName = Type.GetParameterName(1);
622 Если (FGuid StructGuid; !StructGuidName.IsNone() && FGuid::Parse(StructGuidName.ToString(), StructGuid) && StructGuid.IsValid() && StructGuid == LocalStruct->GetCustomGuid())
625   Возвращает true
628 Ветка препроцессора — #if WITH_EDITORONLY_DATA
629   Если (const UE::FPropertyTypeName OriginalType = UE::FindOriginalType(this); !OriginalType.IsEmpty() && StructName == OriginalType.GetName())
632     Возвращает true
636 Возвращает false
```

<a id="sym-1246206"></a>

## FStructProperty::Visit

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 639 · function

```
EPropertyVisitorControlFlow FStructProperty::Visit(FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc) const
```

AST · строки 639–651

```
642 Записывает в Context.Path.Top().bContainsInnerProperties значение true
644 Объявляет — EPropertyVisitorControlFlow RetVal = Super::Visit(Context, InFunc);
646 Если (RetVal == EPropertyVisitorControlFlow::StepInto)
648   Записывает в RetVal значение Struct->Visit(Context, InFunc)
650 Возвращает RetVal
```

<a id="sym-1246207"></a>

## FStructProperty::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Private/UObject/PropertyStruct.cpp, строка 653 · function

```
void * FStructProperty::ResolveVisitedPathInfo(void * Data,const FPropertyVisitorInfo & Info) const
```

Возвращает результат Struct->ResolveVisitedPathInfo с аргументами Data, Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает Struct->ResolveVisitedPathInfo(Data, Info)
```

<a id="sym-1246208"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 38 · prototype

```
ENUM_CLASS_FLAGS(EPropertyTagFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1246209"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 59 · prototype

```
ENUM_CLASS_FLAGS(EPropertyTagExtension)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1246210"></a>

## FPropertyTag::FPropertyTag

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 66 · function

```
FPropertyTag::FPropertyTag()
```

AST · строки 66–69

```
67 Инициализирует — : OverrideOperation(EOverriddenPropertyOperation::None)
68 Пустое тело функции.
```

<a id="sym-1246211"></a>

## FPropertyTag::FPropertyTag

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 71 · function

```
FPropertyTag::FPropertyTag(FProperty * Property,int32 InIndex,uint8 * Value)
```

AST · строки 71–83

```
72 Инициализирует — : Prop(Property) , Name(Property->GetFName()) , ArrayIndex(InIndex) , OverrideOperation(EOverriddenPropertyOperation::None)
77 Вызывает SetType(UE::FPropertyTypeName(Property))
79 Если (FBoolProperty* Bool = CastField<FBoolProperty>(Property))
81   Записывает в BoolVal значение Bool->GetPropertyValue(Value)
```

<a id="sym-1246212"></a>

## FPropertyTag::SetProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 85 · function

```
void FPropertyTag::SetProperty(FProperty * Property)
```

Выполняет присваивание Prop из Property. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в Prop значение Property
```

<a id="sym-1246213"></a>

## FPropertyTag::SetPropertyGuid

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 90 · function

```
void FPropertyTag::SetPropertyGuid(const FGuid & InPropertyGuid)
```

AST · строки 90–94

```
92 Записывает в HasPropertyGuid значение InPropertyGuid.IsValid()
93 Записывает в PropertyGuid значение InPropertyGuid
```

<a id="sym-1246214"></a>

## FPropertyTag::SetType

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 96 · function

```
void FPropertyTag::SetType(UE::FPropertyTypeName InFullType)
```

AST · строки 96–100

```
98 Записывает в TypeName значение InFullType
99 Записывает в Type значение TypeName.GetName()
```

<a id="sym-1246215"></a>

## CalculatePropertyExtensionFlags

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 102 · function

```
EPropertyTagExtension CalculatePropertyExtensionFlags(FArchive & UnderlyingArchive,FPropertyTag & Tag)
```

AST · строки 102–144

```
104 Объявляет — EPropertyTagExtension PropertyTagExtensions = EPropertyTagExtension::NoExtension;
106 Если (UnderlyingArchive.IsSaving())
108   Если (FOverridableSerializationLogic::IsEnabled())
110     Записывает в Tag.OverrideOperation значение FOverridableSerializationLogic::GetOverriddenPropertyOperation(UnderlyingArchive, Tag.GetProperty())
111     Обновляет PropertyTagExtensions операцией |= с EPropertyTagExtension::OverridableInformation
113   Иначе
115     Записывает в Tag.OverrideOperation значение EOverriddenPropertyOperation::None
118   Если (Tag.GetProperty()->HasAnyPropertyFlags(CPF_ExperimentalOverridableLogic))
120     Записывает в Tag.bExperimentalOverridableLogic значение true
121     Обновляет PropertyTagExtensions операцией |= с EPropertyTagExtension::OverridableInformation
123   Иначе
125     Записывает в Tag.bExperimentalOverridableLogic значение false
128   Записывает в Tag.bExperimentalExternalObjects значение false
129   Ветка препроцессора — #if WITH_EDITOR
130     Если (Tag.GetProperty()->HasAllPropertyFlags(CPF_ExperimentalOverridableLogic|CPF_ExperimentalExternalObjects) && !UnderlyingArchive.IsCooking())
132       Объявляет — FUObjectSerializeContext* Context = FUObjectThreadContext::Get().GetSerializeContext();
133       Если (Context->SerializedObject)
135         Записывает в Tag.bExperimentalExternalObjects значение FPropertyArrayExternalObjectHandler::Get().IsSavingExternal(Context->SerializedObject, Tag.GetProperty())
138       Обновляет PropertyTagExtensions операцией |= с EPropertyTagExtension::HasExternalsObjects
143 Возвращает PropertyTagExtensions
```

<a id="sym-1246216"></a>

## SerializePropertyExtensions

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 146 · function

```
void SerializePropertyExtensions(FStructuredArchive::FSlot Slot,EPropertyTagExtension PropertyTagExtensions,FPropertyTag & Tag)
```

AST · строки 146–171

```
149 Если (Slot.GetArchiveState().IsTextFormat())
151   Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("PropertyExtensions"), PropertyTagExtensions, EPropertyTagExtension::NoExtension)
153 Иначе
155   Операция — Slot << SA_ATTRIBUTE(TEXT("PropertyExtensions"), PropertyTagExtensions)
159 Если (EnumHasAnyFlags(PropertyTagExtensions, EPropertyTagExtension::OverridableInformation))
161   Операция — Slot << SA_ATTRIBUTE(TEXT("OverriddenPropertyOperation"), Tag.OverrideOperation)
162   Операция — Slot << SA_ATTRIBUTE(TEXT("ExperimentalOverridableLogic"), Tag.bExperimentalOverridableLogic)
165 Если (EnumHasAnyFlags(PropertyTagExtensions, EPropertyTagExtension::HasExternalsObjects))
167   Объявляет — bool bValue = Tag.bExperimentalExternalObjects.Get(false);
168   Операция — Slot << SA_ATTRIBUTE(TEXT("ExperimentalExternalObjects"), bValue)
169   Записывает в Tag.bExperimentalExternalObjects значение bValue
```

<a id="sym-1246217"></a>

## ParsePathName

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 173 · function

```
void ParsePathName(FStringView Path,UE::FPropertyTypeNameBuilder & Builder)
```

AST · строки 173–191

```
175 Объявляет — FStringView OuterChain;
176 Объявляет — FStringView ObjectName;
177 Если (UE::String::SplitLastOfAnyChar(Path, {TEXT('.'), TEXT(':')}, OuterChain, ObjectName))
179   Вызывает Builder.AddName(FName(ObjectName))
180   Вызывает Builder.BeginParameters()
181   Вызывает UE::String::ParseTokensMultiple(OuterChain, {TEXT('.'), TEXT(':')}, [&Builder](FStringView Outer) { Builder.AddName(FName(Outer)); })
185   Вызывает Builder.EndParameters()
187 Иначе
189   Вызывает Builder.AddName(FName(Path))
```

<a id="sym-1246218"></a>

## ParsePathName::__anonb328c5730102

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 182 · function

```
ParsePathName::__anonb328c5730102(FStringView Outer)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [&Builder]
183 Вызывает Builder.AddName(FName(Outer))
```

<a id="sym-1246219"></a>

## LoadPropertyTagNoFullType

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 193 · function

```
FORCENOINLINE void LoadPropertyTagNoFullType(FStructuredArchive::FSlot Slot,FPropertyTag & Tag)
```

AST · строки 193–377

```
195 Объявляет — const auto AddEnumPath = [](UE::FPropertyTypeNameBuilder& Builder, FName EnumName) { TStringBuilder<256> EnumPath(InPlace, EnumName); if (FAsciiSet::HasNone(EnumPath.ToView(), ".:")) { Builder.AddName(EnumName); } else { ParsePathName(EnumPath, Builder); } };
208 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
209 Объявляет — const bool bIsTextFormat = UnderlyingArchive.IsTextFormat();
210 Объявляет — const FPackageFileVersion Version = UnderlyingArchive.UEVer();
212 Вызывает check(UnderlyingArchive.IsLoading())
214 Если (!bIsTextFormat)
216   Операция — Slot << SA_ATTRIBUTE(TEXT("Name"), Tag.Name)
217   Если (Tag.Name.IsNone())
219     Завершает вызов без значения
223 Операция — Slot << SA_ATTRIBUTE(TEXT("Type"), Tag.Type)
225 Если (!bIsTextFormat)
227   Операция — Slot << SA_ATTRIBUTE(TEXT("Size"), Tag.Size)
228   Операция — Slot << SA_ATTRIBUTE(TEXT("ArrayIndex"), Tag.ArrayIndex)
231 Если (Tag.Type.GetNumber() == NAME_NO_NUMBER_INTERNAL)
234   Объявляет — UE::FPropertyTypeNameBuilder TypeBuilder;
235   Вызывает TypeBuilder.AddName(Tag.Type)
237   Объявляет — const FNameEntryId TagType = Tag.Type.GetComparisonIndex();
240   Если (TagType == NAME_StructProperty)
242     Вызывает TypeBuilder.BeginParameters()
243     Объявляет — FName StructName;
244     Объявляет — FGuid StructGuid;
245     Операция — Slot << SA_ATTRIBUTE(TEXT("StructName"), StructName)
246     Вызывает TypeBuilder.AddName(StructName)
247     Если (Version >= VER_UE4_STRUCT_GUID_IN_PROPERTY_TAG)
249       Если (bIsTextFormat)
251         Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("StructGuid"), StructGuid, FGuid())
253       Иначе
255         Операция — Slot << SA_ATTRIBUTE(TEXT("StructGuid"), StructGuid)
257       Если (StructGuid.IsValid())
259         Вызывает TypeBuilder.AddGuid(StructGuid)
262     Вызывает TypeBuilder.EndParameters()
265   Иначе
265     Если (TagType == NAME_BoolProperty && !UnderlyingArchive.IsTextFormat())
267       Если (UnderlyingArchive.IsSaving())
269         Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Tag.GetProperty());
270         Операция — Slot << SA_ATTRIBUTE(TEXT("BoolVal"), Tag.BoolVal)
272       Иначе
274         Операция — Slot << SA_ATTRIBUTE(TEXT("BoolVal"), Tag.BoolVal)
278     Иначе
278       Если (TagType == NAME_ByteProperty)
280         Объявляет — FName EnumName;
281         Если (UnderlyingArchive.IsTextFormat())
283           Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("EnumName"), EnumName, NAME_None)
285         Иначе
287           Операция — Slot << SA_ATTRIBUTE(TEXT("EnumName"), EnumName)
289         Если (!EnumName.IsNone())
291           Вызывает TypeBuilder.BeginParameters()
292           Вызывает AddEnumPath(TypeBuilder, EnumName)
293           Вызывает TypeBuilder.EndParameters()
296       Иначе
296         Если (TagType == NAME_EnumProperty)
298           Объявляет — FName EnumName;
299           Операция — Slot << SA_ATTRIBUTE(TEXT("EnumName"), EnumName)
300           Вызывает TypeBuilder.BeginParameters()
301           Вызывает AddEnumPath(TypeBuilder, EnumName)
302           Вызывает TypeBuilder.AddName(NAME_ByteProperty)
303           Вызывает TypeBuilder.EndParameters()
306         Иначе
306           Если (TagType == NAME_ArrayProperty)
308             Объявляет — FName InnerType;
309             Если (Version >= VAR_UE4_ARRAY_PROPERTY_INNER_TAGS)
311               Операция — Slot << SA_ATTRIBUTE(TEXT("InnerType"), InnerType)
313             Вызывает TypeBuilder.BeginParameters()
314             Вызывает TypeBuilder.AddName(InnerType)
315             Вызывает TypeBuilder.EndParameters()
318           Иначе
318             Если (TagType == NAME_OptionalProperty)
320               Объявляет — FName InnerType;
321               Операция — Slot << SA_ATTRIBUTE(TEXT("InnerType"), InnerType)
322               Вызывает TypeBuilder.BeginParameters()
323               Вызывает TypeBuilder.AddName(InnerType)
324               Вызывает TypeBuilder.EndParameters()
326             Иначе
326               Если (Version >= VER_UE4_PROPERTY_TAG_SET_MAP_SUPPORT)
328                 Если (TagType == NAME_SetProperty)
330                   Объявляет — FName InnerType;
331                   Операция — Slot << SA_ATTRIBUTE(TEXT("InnerType"), InnerType)
332                   Вызывает TypeBuilder.BeginParameters()
333                   Вызывает TypeBuilder.AddName(InnerType)
334                   Вызывает TypeBuilder.EndParameters()
336                 Иначе
336                   Если (TagType == NAME_MapProperty)
338                     Объявляет — FName InnerType;
339                     Объявляет — FName ValueType;
340                     Операция — Slot << SA_ATTRIBUTE(TEXT("InnerType"), InnerType)
341                     Операция — Slot << SA_ATTRIBUTE(TEXT("ValueType"), ValueType)
342                     Вызывает TypeBuilder.BeginParameters()
343                     Вызывает TypeBuilder.AddName(InnerType)
344                     Вызывает TypeBuilder.AddName(ValueType)
345                     Вызывает TypeBuilder.EndParameters()
349   Записывает в Tag.TypeName значение TypeBuilder.Build()
353 Если (Version >= VER_UE4_PROPERTY_GUID_IN_PROPERTY_TAG)
355   Если (bIsTextFormat)
357     Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("PropertyGuid"), Tag.PropertyGuid, FGuid())
358     Записывает в Tag.HasPropertyGuid значение Tag.PropertyGuid.IsValid()
360   Иначе
362     Операция — Slot << SA_ATTRIBUTE(TEXT("HasPropertyGuid"), Tag.HasPropertyGuid)
363     Если (Tag.HasPropertyGuid)
365       Операция — Slot << SA_ATTRIBUTE(TEXT("PropertyGuid"), Tag.PropertyGuid)
370 Если (Version >= EUnrealEngineObjectUE5Version::PROPERTY_TAG_EXTENSION_AND_OVERRIDABLE_SERIALIZATION)
372   Объявляет — EPropertyTagExtension PropertyTagExtensions = CalculatePropertyExtensionFlags(UnderlyingArchive, Tag);
373   Вызывает SerializePropertyExtensions(Slot, PropertyTagExtensions, Tag)
376 Записывает в Tag.SerializeType значение EPropertyTagSerializeType::Unknown
```

<a id="sym-1246220"></a>

## LoadPropertyTagNoFullType::__anonb328c5730202

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 196 · function

```
LoadPropertyTagNoFullType::__anonb328c5730202(UE::FPropertyTypeNameBuilder& Builder, FName EnumName)
```

Лямбда AST · строки 196–206

```
195 Захват лямбды — []
197 Объявляет — TStringBuilder<256> EnumPath(InPlace, EnumName);
198 Если (FAsciiSet::HasNone(EnumPath.ToView(), ".:"))
200   Вызывает Builder.AddName(EnumName)
202 Иначе
204   Вызывает ParsePathName(EnumPath, Builder)
```

<a id="sym-1246221"></a>

## SerializePropertyTagAsText

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 379 · function

```
FORCENOINLINE void SerializePropertyTagAsText(FStructuredArchive::FSlot Slot,FPropertyTag & Tag)
```

AST · строки 379–402

```
381 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
383 Операция — Slot << SA_ATTRIBUTE(TEXT("Type"), Tag.TypeName)
384 Если (UnderlyingArchive.IsLoading())
386   Вызывает Tag.SetType(Tag.TypeName)
389 Объявляет — bool bHasBinaryOrNativeSerialize = (Tag.SerializeType == EPropertyTagSerializeType::BinaryOrNative);
390 Объявляет — bool bSkippedSerialize = (Tag.SerializeType == EPropertyTagSerializeType::Skipped);
392 Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("PropertyGuid"), Tag.PropertyGuid, FGuid())
393 Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("HasBinaryOrNativeSerialize"), bHasBinaryOrNativeSerialize, false)
394 Операция — Slot << SA_OPTIONAL_ATTRIBUTE(TEXT("SkippedSerialize"), bSkippedSerialize, false)
396 Записывает в Tag.HasPropertyGuid значение Tag.PropertyGuid.IsValid()
397 Записывает в Tag.SerializeType значение bSkippedSerialize ? EPropertyTagSerializeType::Skipped : (bHasBinaryOrNativeSerialize ? EPropertyTagSerializeType::BinaryOrNative : EPropertyTagSerializeType::Property)
400 Объявляет — EPropertyTagExtension PropertyTagExtensions = CalculatePropertyExtensionFlags(UnderlyingArchive, Tag);
401 Вызывает SerializePropertyExtensions(Slot, PropertyTagExtensions, Tag)
```

<a id="sym-1246222"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 405 · function

```
FArchive & operator <<(FArchive & Ar,FPropertyTag & Tag)
```

Границы Ctags · строки 405–409

```
407 Операция — FStructuredArchiveFromArchive(Ar).GetSlot() << Tag
408 Возвращает Ar
```

<a id="sym-1246223"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 411 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FPropertyTag & Tag)
```

AST · строки 411–520

```
413 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
414 Объявляет — const bool bIsTextFormat = UnderlyingArchive.IsTextFormat();
415 Объявляет — const FPackageFileVersion Version = UnderlyingArchive.UEVer();
417 Вызывает check(!UnderlyingArchive.GetArchiveState().UseUnversionedPropertySerialization())
418 Вызывает checkf(!UnderlyingArchive.IsSaving() || Tag.GetProperty(), TEXT("FPropertyTag must be constructed with a valid property when used for saving data!"))
420 Если (UNLIKELY(Version < EUnrealEngineObjectUE5Version::PROPERTY_TAG_COMPLETE_TYPE_NAME))
422   Вызывает LoadPropertyTagNoFullType(Slot, Tag)
423   Завершает вызов без значения
426 Если (UnderlyingArchive.IsSaving())
428   Записывает в Tag.SerializeType значение Tag.SerializeType == EPropertyTagSerializeType::Skipped ? Tag.SerializeType : (Tag.GetProperty()->UseBinaryOrNativeSerialization(UnderlyingArchive) ? EPropertyTagSerializeType::BinaryOrNative : EPropertyTagSerializeType::Property)
433 Если (UNLIKELY(bIsTextFormat))
435   Вызывает SerializePropertyTagAsText(Slot, Tag)
436   Завершает вызов без значения
439 Операция — Slot << SA_ATTRIBUTE(TEXT("Name"), Tag.Name)
440 Если (Tag.Name.IsNone())
442   Завершает вызов без значения
445 Операция — Slot << SA_ATTRIBUTE(TEXT("Type"), Tag.TypeName)
446 Если (UnderlyingArchive.IsLoading())
448   Вызывает Tag.SetType(Tag.TypeName)
451 Если (UnderlyingArchive.IsSaving())
455   Записывает в Tag.SizeOffset значение UnderlyingArchive.Tell()
457 Операция — Slot << SA_ATTRIBUTE(TEXT("Size"), Tag.Size)
459 Объявляет — EPropertyTagFlags PropertyTagFlags = EPropertyTagFlags::None;
460 Объявляет — EPropertyTagExtension PropertyTagExtensions = CalculatePropertyExtensionFlags(UnderlyingArchive, Tag);
462 Если (UnderlyingArchive.IsSaving())
464   Если (Tag.ArrayIndex != 0)
466     Обновляет PropertyTagFlags операцией |= с EPropertyTagFlags::HasArrayIndex
468   Если (Tag.HasPropertyGuid)
470     Обновляет PropertyTagFlags операцией |= с EPropertyTagFlags::HasPropertyGuid
472   Если (PropertyTagExtensions != EPropertyTagExtension::NoExtension)
474     Обновляет PropertyTagFlags операцией |= с EPropertyTagFlags::HasPropertyExtensions
476   Если (Tag.SerializeType == EPropertyTagSerializeType::BinaryOrNative)
478     Обновляет PropertyTagFlags операцией |= с EPropertyTagFlags::HasBinaryOrNativeSerialize
480   Если (Tag.SerializeType == EPropertyTagSerializeType::Skipped)
482     Обновляет PropertyTagFlags операцией |= с EPropertyTagFlags::SkippedSerialize
484   Если (Tag.BoolVal && Tag.Type == NAME_BoolProperty)
486     Обновляет PropertyTagFlags операцией |= с EPropertyTagFlags::BoolTrue
490 Операция — Slot << SA_ATTRIBUTE(TEXT("Flags"), PropertyTagFlags)
492 Если (UnderlyingArchive.IsLoading())
494   Записывает в Tag.HasPropertyGuid значение EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::HasPropertyGuid)
495   Записывает в Tag.SerializeType значение EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::SkippedSerialize) ? EPropertyTagSerializeType::Skipped : (EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::HasBinaryOrNativeSerialize) ? EPropertyTagSerializeType::BinaryOrNative : EPropertyTagSerializeType::Property)
499   Записывает в Tag.BoolVal значение EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::BoolTrue)
502 Если (EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::HasArrayIndex))
504   Операция — Slot << SA_ATTRIBUTE(TEXT("ArrayIndex"), Tag.ArrayIndex)
506 Иначе
508   Записывает в Tag.ArrayIndex значение 0
511 Если (EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::HasPropertyGuid))
513   Операция — Slot << SA_ATTRIBUTE(TEXT("PropertyGuid"), Tag.PropertyGuid)
516 Если (EnumHasAnyFlags(PropertyTagFlags, EPropertyTagFlags::HasPropertyExtensions))
518   Вызывает SerializePropertyExtensions(Slot, PropertyTagExtensions, Tag)
```

<a id="sym-1246224"></a>

## FPropertyTag::SerializeTaggedProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 523 · function

```
void FPropertyTag::SerializeTaggedProperty(FArchive & Ar,FProperty * Property,uint8 * Value,const uint8 * Defaults) const
```

AST · строки 523–526

```
525 Вызывает SerializeTaggedProperty(FStructuredArchiveFromArchive(Ar).GetSlot(), Property, Value, Defaults)
```

<a id="sym-1246225"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/CoreUObject/Private/UObject/PropertyTag.cpp, строка 529 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,SerializeTaggedProperty,NoSync)
```

Границы Ctags с фрагментами · строки 529–591

```
536 Ветка препроцессора — #if UE_ENABLE_SERIALIZE_TAGGED_PROPERTY_TRACING
537   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, SerializeTaggedProperty, CpuChannel) << SerializeTaggedProperty.PropertyName(*WriteToString<256>(Property->GetFName()))
541 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
542 Объявляет — const int64 StartOfProperty = UnderlyingArchive.Tell();
544 Если (!UnderlyingArchive.IsTextFormat() && Property->GetClass() == FBoolProperty::StaticClass())
547   Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Property);
548   Вызывает UnderlyingArchive.Serialize(nullptr, 0)
550   Объявляет — FBoolProperty* Bool = (FBoolProperty*)Property;
551   Если (UnderlyingArchive.IsLoading())
553     Вызывает Bool->SetPropertyValue(Value, BoolVal != 0)
556   Вызывает Slot.EnterStream()
558 Иначе
560   Ветка препроцессора — #if WITH_EDITOR
561     Объявляет — static const FName NAME_SerializeTaggedProperty = FName("SerializeTaggedProperty");
562     Объявляет — FArchive::FScopeAddDebugData P(UnderlyingArchive, NAME_SerializeTaggedProperty);
563     Объявляет — FArchive::FScopeAddDebugData A(UnderlyingArchive, Property->GetFName());
565   Объявляет — FSerializedPropertyScope SerializedProperty(UnderlyingArchive, Property);
566   Объявляет — FPropertyTagScope CurrentPropertyTagScope(this);
568   Ветка препроцессора — #if UE_INTERNAL_LINKER_BOUNDS
570     Объявляет — FArchiveBoundsScope ArchiveBounds(UnderlyingArchive.SetBounds(Size));
573   Вызывает Property->SerializeItem(Slot, Value, Defaults)
577 Объявляет — const int64 EndOfProperty = UnderlyingArchive.Tell();
578 Если ((Size && (EndOfProperty - StartOfProperty != Size)) #if UE_INTERNAL_LINKER_BOUNDS || UnderlyingArchive.IsCriticalError() #endif//UE_INTERNAL_LINKER_BOUNDS )
584   Вызывает UE_LOG(LogClass, Error, TEXT("Failed loading tagged %s. Read %" INT64_FMT "B, expected %dB. Package: %s"), *GetFullNameSafe(Property), EndOfProperty - StartOfProperty, Size, *UnderlyingArchive.GetArchiveName())
585   Вызывает UnderlyingArchive.Seek(StartOfProperty + Size)
586   Вызывает Property->ClearValue(Value)
587   Ветка препроцессора — #if UE_INTERNAL_LINKER_BOUNDS
588     Вызывает UnderlyingArchive.ClearCriticalError()
```

<a id="sym-1246226"></a>

## FPropertyTempVal::FPropertyTempVal

Source/Runtime/CoreUObject/Private/UObject/PropertyTempVal.cpp, строка 5 · function

```
FPropertyTempVal::FPropertyTempVal(FProperty * InProp)
```

AST · строки 5–14

```
8 Объявляет — void* LocalValue = FMemory::Malloc(InProp->GetSize(), InProp->GetMinAlignment());
9 Вызывает InProp->InitializeValue(LocalValue)
12 Записывает в Prop значение InProp
13 Записывает в Value значение LocalValue
```

<a id="sym-1246227"></a>

## FPropertyTempVal::~FPropertyTempVal

Source/Runtime/CoreUObject/Private/UObject/PropertyTempVal.cpp, строка 16 · function

```
FPropertyTempVal::~FPropertyTempVal()
```

AST · строки 16–23

```
18 Объявляет — void* LocalValue = Value;
21 Вызывает Prop->DestroyValue(LocalValue)
22 Вызывает FMemory::Free(LocalValue)
```

<a id="sym-1246228"></a>

## FPropertyTempVal::Serialize

Source/Runtime/CoreUObject/Private/UObject/PropertyTempVal.cpp, строка 25 · function

```
void FPropertyTempVal::Serialize(FArchive & Ar,const void * Defaults)
```

AST · строки 25–28

```
27 Вызывает Prop->SerializeItem(FStructuredArchiveFromArchive(Ar).GetSlot(), Value, Defaults)
```

<a id="sym-1246229"></a>

## FPropertyTempVal::ExportText

Source/Runtime/CoreUObject/Private/UObject/PropertyTempVal.cpp, строка 30 · function

```
void FPropertyTempVal::ExportText(FString & ValueStr,const void * Defaults,UObject * Parent,int32 PortFlags,UObject * ExportRootScope)
```

Передаёт управление Prop->ExportTextItem_Direct с аргументами ValueStr, Value, Defaults, Parent, PortFlags, ExportRootScope. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Prop->ExportTextItem_Direct(ValueStr, Value, Defaults, Parent, PortFlags, ExportRootScope)
```

<a id="sym-1246230"></a>

## UE::LLM_DEFINE_TAG

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 32 · prototype

```
UE::LLM_DEFINE_TAG(FPropertyTypeName)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-1246231"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 36 · function

```
uint32 UE::GetTypeHash(const FPropertyTypeNameNode & Node)
```

AST · строки 36–39

```
38 Возвращает HashCombineFast(GetTypeHashHelper(Node.Name), GetTypeHashHelper(Node.InnerCount))
```

<a id="sym-1246232"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 41 · function

```
FArchive & UE::operator <<(FArchive & Ar,FPropertyTypeNameNode & Node)
```

Границы Ctags · строки 41–44

```
43 Возвращает Ar << Node.Name << Node.InnerCount
```

<a id="sym-1246233"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 46 · function

```
void UE::operator <<(FStructuredArchiveSlot Slot,FPropertyTypeNameNode & Node)
```

AST · строки 46–51

```
48 Объявляет — FStructuredArchiveRecord Record = Slot.EnterRecord();
49 Операция — Record.EnterField(TEXT("Name")) << Node.Name
50 Операция — Record.EnterField(TEXT("InnerCount")) << Node.InnerCount
```

<a id="sym-1246234"></a>

## UE::AppendNode

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 53 · function

```
const FPropertyTypeNameNode * UE::AppendNode(FStringBuilderBase & Builder,const FPropertyTypeNameNode * Node)
```

AST · строки 53–70

```
55 Операция — Builder << Node->Name
57 Если (int32 Remaining = Node++->InnerCount)
59   Вызывает Builder.AppendChar(TEXT('('))
60   Цикл — for (; Remaining > 0; --Remaining)
62     Записывает в Node значение AppendNode(Builder, Node)
63     Вызывает Builder.AppendChar(TEXT(','))
65   Вызывает Builder.RemoveSuffix(1)
66   Вызывает Builder.AppendChar(TEXT(')'))
69 Возвращает Node
```

<a id="sym-1246235"></a>

## UE::FPropertyTypeNameNodeProxy::HashAndMeasure

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 78 · function

```
void UE::FPropertyTypeNameNodeProxy::HashAndMeasure(uint32 & OutHash,int32 & OutCount) const
```

AST · строки 78–89

```
80 Объявляет — uint32 Hash = 0;
81 Объявляет — const FPropertyTypeNameNode* Node = First;
82 Цикл — for (int32 Remaining = 1; Remaining > 0; --Remaining, ++Node)
84   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(*Node))
85   Обновляет Remaining операцией += с Node->InnerCount
87 Записывает в OutHash значение Hash
88 Записывает в OutCount значение UE_PTRDIFF_TO_INT32(Node - First)
```

<a id="sym-1246236"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 91 · function

```
uint32 UE::GetTypeHash(const FPropertyTypeNameNodeProxy & Proxy)
```

AST · строки 91–97

```
93 Объявляет — uint32 Hash = 0;
94 Объявляет — int32 Count = 0;
95 Вызывает Proxy.HashAndMeasure(Hash, Count)
96 Возвращает Hash
```

<a id="sym-1246237"></a>

## UE::AppendHash

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 99 · function

```
void UE::AppendHash(FBlake3 & Builder,const FPropertyTypeNameNodeProxy & Proxy)
```

AST · строки 99–108

```
101 Объявляет — const FPropertyTypeNameNode* Node = Proxy.First;
102 Цикл — for (int32 Remaining = 1; Remaining > 0; --Remaining, ++Node)
104   Вызывает AppendHash(Builder, Node->Name)
105   Вызывает Builder.Update(&Node->InnerCount, sizeof(Node->InnerCount))
106   Обновляет Remaining операцией += с Node->InnerCount
```

<a id="sym-1246238"></a>

## UE::operator ==

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 110 · function

```
bool UE::operator ==(const FPropertyTypeNameNodeProxy & Lhs,const FPropertyTypeNameNodeProxy & Rhs)
```

AST · строки 110–124

```
112 Объявляет — const FPropertyTypeNameNode* LhsNode = Lhs.First;
113 Объявляет — const FPropertyTypeNameNode* RhsNode = Rhs.First;
114 Цикл — for (int32 Remaining = 1; Remaining > 0; --Remaining, ++LhsNode, ++RhsNode)
116   Если (LhsNode->Name == RhsNode->Name && LhsNode->InnerCount == RhsNode->InnerCount)
118     Обновляет Remaining операцией += с LhsNode->InnerCount
119     Переходит к следующей итерации — continue;
121   Возвращает false
123 Возвращает true
```

<a id="sym-1246239"></a>

## UE::operator <

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 126 · function

```
bool UE::operator <(const FPropertyTypeNameNodeProxy & Lhs,const FPropertyTypeNameNodeProxy & Rhs)
```

AST · строки 126–143

```
128 Объявляет — const FPropertyTypeNameNode* LhsNode = Lhs.First;
129 Объявляет — const FPropertyTypeNameNode* RhsNode = Rhs.First;
130 Цикл — for (int32 Remaining = 1; Remaining > 0; --Remaining, ++LhsNode, ++RhsNode)
132   Если (const int32 Compare = LhsNode->Name.Compare(RhsNode->Name))
134     Возвращает Compare < 0
136   Если (const int32 Compare = LhsNode->InnerCount - RhsNode->InnerCount)
138     Возвращает Compare < 0
140   Обновляет Remaining операцией += с LhsNode->InnerCount
142 Возвращает true
```

<a id="sym-1246240"></a>

## UE::FPropertyTypeNameTable::FPropertyTypeNameTable

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 151 · prototype

```
UE::FPropertyTypeNameTable::FPropertyTypeNameTable()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246245)

<a id="sym-1246241"></a>

## UE::FPropertyTypeNameTable::FindOrAddByName

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 153 · prototype

```
int32 UE::FPropertyTypeNameTable::FindOrAddByName(const FPropertyTypeNameNode * First)
```

Реализация для этой записи пока не установлена.

<a id="sym-1246242"></a>

## UE::FPropertyTypeNameTable::ResolveByIndex

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 155 · prototype

```
const FPropertyTypeNameNode * UE::FPropertyTypeNameTable::ResolveByIndex(int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1246243"></a>

## UE::FPropertyTypeNameTable::StoreByIndex

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 158 · prototype

```
int32 UE::FPropertyTypeNameTable::StoreByIndex(const FPropertyTypeNameNode * Nodes,int32 Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1246244"></a>

## UE::FPropertyTypeNameTable::AllocateBlock

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 160 · prototype

```
FPropertyTypeNameNode * UE::FPropertyTypeNameTable::AllocateBlock(int32 BlockIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 175](symbols-1247.md#sym-1246245)

<a id="sym-1246245"></a>

## UE::FPropertyTypeNameTable::FPropertyTypeNameTable

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 173 · function

```
UE::FPropertyTypeNameTable::FPropertyTypeNameTable()
```

Передаёт управление AllocateBlock с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает AllocateBlock(0)
```

<a id="sym-1246246"></a>

## UE::FPropertyTypeNameTable::FindOrAddByName

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 180 · function

```
UE_AUTORTFM_ALWAYS_OPEN int32 UE::FPropertyTypeNameTable::FindOrAddByName(const FPropertyTypeNameNode * First)
```

AST · строки 180–198

```
182 Объявляет — const FPropertyTypeNameNodeProxy Proxy{First};
184 Объявляет — uint32 Hash;
185 Объявляет — int32 Count;
186 Вызывает Proxy.HashAndMeasure(Hash, Count)
188 Если (FReadScopeLock Lock(NameMapMutex); const int32* Index = NameMap.FindByHash(Hash, Proxy))
190   Возвращает *Index
193 Вызывает LLM_SCOPE_BYTAG(FPropertyTypeName)
194 Объявляет — FWriteScopeLock Lock(NameMapMutex);
195 Объявляет — const int32 Index = StoreByIndex(First, Count);
196 Вызывает NameMap.AddByHash(Hash, {ResolveByIndex(Index)}, Index)
197 Возвращает Index
```

<a id="sym-1246247"></a>

## UE::FPropertyTypeNameTable::ResolveByIndex

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 202 · function

```
UE_AUTORTFM_ALWAYS_OPEN const FPropertyTypeNameNode * UE::FPropertyTypeNameTable::ResolveByIndex(int32 Index) const
```

AST · строки 202–207

```
204 Объявляет — const int32 BlockIndex = Index >> GPropertyTypeNameBlockOffsetBits;
205 Объявляет — const int32 BlockOffset = Index & GPropertyTypeNameBlockOffsetMask;
206 Возвращает Blocks[BlockIndex].load(std::memory_order_relaxed) + BlockOffset
```

<a id="sym-1246248"></a>

## UE::FPropertyTypeNameTable::StoreByIndex

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 211 · function

```
UE_AUTORTFM_ALWAYS_OPEN int32 UE::FPropertyTypeNameTable::StoreByIndex(const FPropertyTypeNameNode * Nodes,int32 Count)
```

AST · строки 211–248

```
213 Если (Count == 1 && Nodes->Name.IsNone())
215   Возвращает 0
218 Вызывает UE_CLOGF(Count > GPropertyTypeNameBlockOffsetCount, LogCore, Fatal, "Invalid property type name with %d nodes. This can happen when serializing from a corrupt or invalid archive.", Count)
221 Объявляет — int32 Index;
222 Цикл — for (int32 BaseIndex = NextIndex.load(std::memory_order_relaxed);;)
224   Объявляет — const int32 RemainingCountInBlock = GPropertyTypeNameBlockOffsetCount - (BaseIndex & GPropertyTypeNameBlockOffsetMask);
225   Записывает в Index значение BaseIndex + (RemainingCountInBlock <= Count ? RemainingCountInBlock : 0)
226   Если (LIKELY(NextIndex.compare_exchange_weak(BaseIndex, Index + Count, std::memory_order_relaxed)))
228     Выходит из ближайшего цикла или switch — break;
232 Вызывает UE_CLOGF(Index + Count > GPropertyTypeNameBlockCount * GPropertyTypeNameBlockOffsetCount, LogCore, Fatal, "Exceeded property type name capacity of %d nodes when storing %d nodes.", GPropertyTypeNameBlockCount * GPropertyTypeNameBlockOffsetCount, Count)
236 Объявляет — const int32 BlockIndex = Index >> GPropertyTypeNameBlockOffsetBits;
237 Объявляет — FPropertyTypeNameNode* Block = Blocks[BlockIndex].load(std::memory_order_acquire);
238 Если (UNLIKELY(!Block))
240   Записывает в Block значение AllocateBlock(BlockIndex)
242 Объявляет — const int32 BlockOffset = Index & GPropertyTypeNameBlockOffsetMask;
243 Цикл — for (FPropertyTypeNameNode* Target = Block + BlockOffset; Count > 0; --Count)
245   Записывает в *Target++ значение *Nodes++
247 Возвращает Index
```

<a id="sym-1246249"></a>

## UE::FPropertyTypeNameTable::AllocateBlock

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 252 · function

```
UE_AUTORTFM_ALWAYS_OPEN FPropertyTypeNameNode * UE::FPropertyTypeNameTable::AllocateBlock(int32 BlockIndex)
```

AST · строки 252–262

```
254 Объявляет — TUniqueLock Lock(BlockAllocationMutex);
255 Объявляет — FPropertyTypeNameNode* Block = Blocks[BlockIndex].load(std::memory_order_acquire);
256 Если (!Block)
258   Записывает в Block значение (FPropertyTypeNameNode*)FMemory::MallocZeroed(GPropertyTypeNameBlockSize, alignof(FPropertyTypeNameNode))
259   Вызывает Blocks[BlockIndex].store(Block, std::memory_order_release)
261 Возвращает Block
```

<a id="sym-1246250"></a>

## UE::__anon48a89d7a0102

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 268 · function

```
UE::__anon48a89d7a0102(const FProperty* P)
```

Лямбда AST · строки 268–272

```
267 Захват лямбды — []
269 Объявляет — FPropertyTypeNameBuilder Builder;
270 Вызывает P->SaveTypeName(Builder)
271 Возвращает Builder.Build()
```

<a id="sym-1246251"></a>

## UE::FPropertyTypeName::FPropertyTypeName

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 266 · function

```
UE::FPropertyTypeName::FPropertyTypeName(const FProperty * Property)
```

AST · строки 266–274

```
267 Инициализирует — : FPropertyTypeName([](const FProperty* P) { FPropertyTypeNameBuilder Builder; P->SaveTypeName(Builder); return Builder.Build(); }(Property))
273 Пустое тело функции.
```

<a id="sym-1246252"></a>

## UE::FPropertyTypeName::GetName

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 276 · function

```
FName UE::FPropertyTypeName::GetName() const
```

AST · строки 276–280

```
278 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(Index);
279 Возвращает First->Name
```

<a id="sym-1246253"></a>

## UE::FPropertyTypeName::GetParameterCount

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 282 · function

```
int32 UE::FPropertyTypeName::GetParameterCount() const
```

AST · строки 282–286

```
284 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(Index);
285 Возвращает First->InnerCount
```

<a id="sym-1246254"></a>

## UE::FPropertyTypeName::GetParameter

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 288 · function

```
FPropertyTypeName UE::FPropertyTypeName::GetParameter(int32 ParamIndex) const
```

AST · строки 288–303

```
290 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(Index);
291 Если (UNLIKELY(ParamIndex < 0 || ParamIndex >= First->InnerCount))
293   Возвращает {}
295 Объявляет — const FPropertyTypeNameNode* Param = First + 1;
296 Цикл — for (int32 Skip = ParamIndex; Skip > 0; --Skip, ++Param)
298   Обновляет Skip операцией += с Param->InnerCount
300 Объявляет — FPropertyTypeName Type = *this;
301 Обновляет Type.Index операцией += с UE_PTRDIFF_TO_INT32(Param - First)
302 Возвращает Type
```

<a id="sym-1246255"></a>

## UE::FPropertyTypeName::IsStruct

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 305 · function

```
bool UE::FPropertyTypeName::IsStruct(FName StructName) const
```

AST · строки 305–309

```
307 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(Index);
308 Возвращает First->InnerCount > 0 && First->Name == NAME_StructProperty && First[1].Name == StructName
```

<a id="sym-1246256"></a>

## UE::FPropertyTypeName::IsEnum

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 311 · function

```
bool UE::FPropertyTypeName::IsEnum(FName EnumName) const
```

AST · строки 311–315

```
313 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(Index);
314 Возвращает First->InnerCount > 0 && (First->Name == NAME_EnumProperty || First->Name == NAME_ByteProperty) && First[1].Name == EnumName
```

<a id="sym-1246257"></a>

## UE::GetTypeHash

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 317 · function

```
uint32 UE::GetTypeHash(const FPropertyTypeName & TypeName)
```

AST · строки 317–321

```
319 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(TypeName.Index);
320 Возвращает GetTypeHash(FPropertyTypeNameNodeProxy{First})
```

<a id="sym-1246258"></a>

## UE::AppendHash

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 323 · function

```
void UE::AppendHash(FBlake3 & Builder,const FPropertyTypeName & TypeName)
```

AST · строки 323–327

```
325 Объявляет — const FPropertyTypeNameNode* First = GPropertyTypeNameTable.ResolveByIndex(TypeName.Index);
326 Вызывает AppendHash(Builder, FPropertyTypeNameNodeProxy{First})
```

<a id="sym-1246259"></a>

## UE::operator ==

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 329 · function

```
bool UE::operator ==(const FPropertyTypeName & Lhs,const FPropertyTypeName & Rhs)
```

AST · строки 329–339

```
331 Если (Lhs.Index == Rhs.Index)
333   Возвращает true
336 Объявляет — const FPropertyTypeNameNode* LhsNode = GPropertyTypeNameTable.ResolveByIndex(Lhs.Index);
337 Объявляет — const FPropertyTypeNameNode* RhsNode = GPropertyTypeNameTable.ResolveByIndex(Rhs.Index);
338 Возвращает FPropertyTypeNameNodeProxy{LhsNode} == FPropertyTypeNameNodeProxy{RhsNode}
```

<a id="sym-1246260"></a>

## UE::operator <

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 341 · function

```
bool UE::operator <(const FPropertyTypeName & Lhs,const FPropertyTypeName & Rhs)
```

AST · строки 341–351

```
343 Если (Lhs.Index == Rhs.Index)
345   Возвращает false
348 Объявляет — const FPropertyTypeNameNode* LhsNode = GPropertyTypeNameTable.ResolveByIndex(Lhs.Index);
349 Объявляет — const FPropertyTypeNameNode* RhsNode = GPropertyTypeNameTable.ResolveByIndex(Rhs.Index);
350 Возвращает FPropertyTypeNameNodeProxy{LhsNode} < FPropertyTypeNameNodeProxy{RhsNode}
```

<a id="sym-1246261"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 353 · function

```
FArchive & UE::operator <<(FArchive & Ar,FPropertyTypeName & TypeName)
```

Границы Ctags · строки 353–379

```
355 Если (Ar.IsLoading())
357   Объявляет — TArray<FPropertyTypeNameNode, TInlineAllocator<16>> Nodes;
358   Объявляет — int32 Remaining = 1;
359   Тело цикла — do
361     Объявляет — FPropertyTypeNameNode& Node = Nodes.AddDefaulted_GetRef();
362     Операция — Ar << Node
363     Обновляет Remaining операцией += с Node.InnerCount - 1
359   Условие продолжения — (Remaining > 0)
366   Записывает в TypeName.Index значение GPropertyTypeNameTable.FindOrAddByName(Nodes.GetData())
368 Иначе
370   Объявляет — const FPropertyTypeNameNode* Node = GPropertyTypeNameTable.ResolveByIndex(TypeName.Index);
371   Цикл — for (int32 Remaining = 1; Remaining > 0; --Remaining, ++Node)
373     Объявляет — FPropertyTypeNameNode NodeCopy = *Node;
374     Операция — Ar << NodeCopy
375     Обновляет Remaining операцией += с NodeCopy.InnerCount
378 Возвращает Ar
```

<a id="sym-1246262"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 381 · function

```
void UE::operator <<(FStructuredArchiveSlot Slot,FPropertyTypeName & TypeName)
```

AST · строки 381–445

```
383 Объявляет — const FArchiveState& State = Slot.GetArchiveState();
384 Если (State.IsLoading())
386   Если (State.IsTextFormat())
388     Объявляет — FString Text;
389     Операция — Slot << Text
390     Объявляет — FPropertyTypeNameBuilder Builder;
391     Если (Builder.TryParse(Text))
393       Записывает в TypeName значение Builder.Build()
395     Иначе
397       Вызывает TypeName.Reset()
398       Вызывает Slot.GetUnderlyingArchive().SetError()
401   Иначе
403     Объявляет — FStructuredArchiveStream Stream = Slot.EnterStream();
404     Объявляет — TArray<FPropertyTypeNameNode, TInlineAllocator<16>> Nodes;
405     Объявляет — int32 Remaining = 1;
406     Тело цикла — do
408       Объявляет — FPropertyTypeNameNode& Node = Nodes.AddDefaulted_GetRef();
409       Операция — Stream.EnterElement() << Node
410       Обновляет Remaining операцией += с Node.InnerCount - 1
412       Если (State.IsCriticalError())
414         Выходит из ближайшего цикла или switch — break;
406     Условие продолжения — (Remaining > 0)
418     Записывает в TypeName.Index значение GPropertyTypeNameTable.FindOrAddByName(Nodes.GetData())
421 Иначе
423   Если (State.IsTextFormat())
425     Объявляет — FString Text(WriteToString<256>(TypeName));
426     Операция — Slot << Text
428   Иначе
430     Объявляет — FStructuredArchiveStream Stream = Slot.EnterStream();
431     Объявляет — const FPropertyTypeNameNode* Node = GPropertyTypeNameTable.ResolveByIndex(TypeName.Index);
432     Цикл — for (int32 Remaining = 1; Remaining > 0; --Remaining, ++Node)
434       Объявляет — FPropertyTypeNameNode NodeCopy = *Node;
435       Операция — Stream.EnterElement() << NodeCopy
436       Обновляет Remaining операцией += с NodeCopy.InnerCount
438       Если (State.IsCriticalError())
440         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1246263"></a>

## UE::operator <<

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 447 · function

```
FStringBuilderBase & UE::operator <<(FStringBuilderBase & Builder,const FPropertyTypeName & TypeName)
```

Границы Ctags · строки 447–452

```
449 Объявляет — const FPropertyTypeNameNode* Node = GPropertyTypeNameTable.ResolveByIndex(TypeName.Index);
450 Вызывает AppendNode(Builder, Node)
451 Возвращает Builder
```

<a id="sym-1246264"></a>

## UE::FPropertyTypeNameBuilder::BeginParameters

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 456 · function

```
void UE::FPropertyTypeNameBuilder::BeginParameters()
```

AST · строки 456–460

```
458 Вызывает checkf(!Nodes.IsEmpty(), TEXT("A type name must be added prior to setting type parameters."))
459 Записывает в ActiveIndex значение Nodes.Num() - 1
```

<a id="sym-1246265"></a>

## UE::FPropertyTypeNameBuilder::EndParameters

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 462 · function

```
void UE::FPropertyTypeNameBuilder::EndParameters()
```

AST · строки 462–465

```
464 Записывает в ActiveIndex значение OuterNodeIndex[ActiveIndex]
```

<a id="sym-1246266"></a>

## UE::FPropertyTypeNameBuilder::AddName

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 467 · function

```
void UE::FPropertyTypeNameBuilder::AddName(FName Name)
```

AST · строки 467–480

```
469 Вызывает checkf(ActiveIndex >= 0 || Nodes.IsEmpty(), TEXT("Only one type name may be added as the root node."))
471 Объявляет — FPropertyTypeNameNode& Node = Nodes.AddDefaulted_GetRef();
472 Записывает в Node.Name значение Name
473 Записывает в Node.InnerCount значение 0
475 Вызывает OuterNodeIndex.Add(ActiveIndex)
476 Если (ActiveIndex >= 0)
478   Операция — ++Nodes[ActiveIndex].InnerCount
```

<a id="sym-1246267"></a>

## UE::FPropertyTypeNameBuilder::AddGuid

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 482 · function

```
void UE::FPropertyTypeNameBuilder::AddGuid(const FGuid & Guid)
```

AST · строки 482–485

```
484 Вызывает AddName(FName(WriteToString<48>(Guid)))
```

<a id="sym-1246268"></a>

## UE::FPropertyTypeNameBuilder::AddPath

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 487 · function

```
void UE::FPropertyTypeNameBuilder::AddPath(const UField * Field)
```

AST · строки 487–511

```
489 Если (!Field)
491   Вызывает AddName(NAME_None)
492   Завершает вызов без значения
495 Вызывает AddName(Field->GetFName())
497 Объявляет — TArray<UObject*, TInlineAllocator<8>> OuterChain;
498 Цикл — for (UObject* Outer = Field->GetOuter(); Outer; Outer = Outer->GetOuter())
500   Вызывает OuterChain.Add(Outer)
502 Если (!OuterChain.IsEmpty())
504   Вызывает BeginParameters()
505   Перебор — for (UObject* Outer : ReverseIterate(OuterChain))
507     Вызывает AddName(Outer->GetFName())
509   Вызывает EndParameters()
```

<a id="sym-1246269"></a>

## UE::FPropertyTypeNameBuilder::AddType

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 513 · function

```
void UE::FPropertyTypeNameBuilder::AddType(FPropertyTypeName Name)
```

AST · строки 513–525

```
515 Вызывает AddName(Name.GetName())
516 Если (const int32 Count = Name.GetParameterCount())
518   Вызывает BeginParameters()
519   Цикл — for (int32 Index = 0; Index < Count; ++Index)
521     Вызывает AddType(Name.GetParameter(Index))
523   Вызывает EndParameters()
```

<a id="sym-1246270"></a>

## UE::FPropertyTypeNameBuilder::TryParse

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 527 · function

```
bool UE::FPropertyTypeNameBuilder::TryParse(FStringView Name)
```

AST · строки 527–613

```
529 Объявляет — const auto ResetToInitial = [this, InitialCount = Nodes.Num(), InitialActiveIndex = ActiveIndex] { Nodes.SetNum(InitialCount, EAllowShrinking::No); OuterNodeIndex.SetNum(InitialCount, EAllowShrinking::No); ActiveIndex = InitialActiveIndex; };
536 Объявляет — int32 Index = 0;
537 Объявляет — int32 Depth = 0;
538 Объявляет — bool bAllowName = true;
539 Объявляет — bool bAllowBegin = false;
540 Цикл — for (FStringView Remaining = Name;; Remaining.RightChopInline(Index + 1))
542   Записывает в Index значение String::FindFirstOfAnyChar(Remaining, {TEXT('('), TEXT(','), TEXT(')')})
544   Если (Index != 0)
546     Объявляет — FStringView Type = (Index > 0 ? Remaining.Left(Index) : Remaining).TrimStartAndEnd();
547     Если (!Type.IsEmpty())
549       Если (!bAllowName)
552         Выходит из ближайшего цикла или switch — break;
554       Вызывает AddName(FName(Type))
555       Записывает в bAllowBegin значение true
556       Записывает в bAllowName значение false
560   Если (Index == INDEX_NONE)
562     Если (Depth == 0 && !bAllowName)
564       Возвращает true
567     Выходит из ближайшего цикла или switch — break;
570   Если (bAllowName)
573     Выходит из ближайшего цикла или switch — break;
576   Объявляет — const TCHAR C = Remaining[Index];
577   Если (C == TEXT('('))
579     Если (!bAllowBegin)
582       Выходит из ближайшего цикла или switch — break;
584     Операция — ++Depth
585     Вызывает BeginParameters()
586     Записывает в bAllowName значение true
588   Иначе
588     Если (C == TEXT(')'))
590       Если (Depth <= 0)
593         Выходит из ближайшего цикла или switch — break;
595       Вызывает EndParameters()
596       Операция — --Depth
598     Иначе
600       Если (Depth <= 0)
603         Выходит из ближайшего цикла или switch — break;
605       Записывает в bAllowName значение true
608   Записывает в bAllowBegin значение false
611 Вызывает ResetToInitial()
612 Возвращает false
```

<a id="sym-1246271"></a>

## UE::FPropertyTypeNameBuilder::TryParse::__anon48a89d7a0202

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 530 · function

```
UE::FPropertyTypeNameBuilder::TryParse::__anon48a89d7a0202
```

Лямбда AST · строки 530–534

```
529 Захват лямбды — [this, InitialCount = Nodes.Num(), InitialActiveIndex = ActiveIndex]
531 Вызывает Nodes.SetNum(InitialCount, EAllowShrinking::No)
532 Вызывает OuterNodeIndex.SetNum(InitialCount, EAllowShrinking::No)
533 Записывает в ActiveIndex значение InitialActiveIndex
```

<a id="sym-1246272"></a>

## UE::FPropertyTypeNameBuilder::Build

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 615 · function

```
FPropertyTypeName UE::FPropertyTypeNameBuilder::Build() const
```

AST · строки 615–623

```
617 Объявляет — FPropertyTypeName Type;
618 Если (!Nodes.IsEmpty())
620   Записывает в Type.Index значение GPropertyTypeNameTable.FindOrAddByName(Nodes.GetData())
622 Возвращает Type
```

<a id="sym-1246273"></a>

## UE::FPropertyTypeNameBuilder::Reset

Source/Runtime/CoreUObject/Private/UObject/PropertyTypeName.cpp, строка 625 · function

```
void UE::FPropertyTypeNameBuilder::Reset()
```

AST · строки 625–630

```
627 Вызывает Nodes.Reset()
628 Вызывает OuterNodeIndex.Reset()
629 Записывает в ActiveIndex значение INDEX_NONE
```

<a id="sym-1246274"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt16.cpp, строка 11 · function

```
FUInt16Property::FUInt16Property(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1246275"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt16.cpp, строка 16 · function

```
FUInt16Property::FUInt16Property(FFieldVariant InOwner,const UECodeGen_Private::FUInt16PropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1246276"></a>

## FUInt16Property::FUInt16Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt16.cpp, строка 22 · function

```
FUInt16Property::FUInt16Property(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InField)
24 Пустое тело функции.
```

<a id="sym-1246277"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt32.cpp, строка 11 · function

```
FUInt32Property::FUInt32Property(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : Super(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1246278"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt32.cpp, строка 16 · function

```
FUInt32Property::FUInt32Property(FFieldVariant InOwner,const UECodeGen_Private::FUInt32PropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1246279"></a>

## FUInt32Property::FUInt32Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt32.cpp, строка 22 · function

```
FUInt32Property::FUInt32Property(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : TProperty_Numeric(InField)
24 Пустое тело функции.
```

<a id="sym-1246280"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt64.cpp, строка 11 · function

```
FUInt64Property::FUInt64Property(FFieldVariant InOwner,const FName & InName)
```

AST · строки 11–14

```
12 Инициализирует — : TProperty_Numeric(InOwner, InName)
13 Пустое тело функции.
```

<a id="sym-1246281"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt64.cpp, строка 16 · function

```
FUInt64Property::FUInt64Property(FFieldVariant InOwner,const UECodeGen_Private::FUInt64PropertyParams & Prop)
```

AST · строки 16–19

```
17 Инициализирует — : Super(InOwner, (const UECodeGen_Private::FPropertyParamsBaseWithOffset&)Prop)
18 Пустое тело функции.
```

<a id="sym-1246282"></a>

## FUInt64Property::FUInt64Property

Source/Runtime/CoreUObject/Private/UObject/PropertyUInt64.cpp, строка 22 · function

```
FUInt64Property::FUInt64Property(UField * InField)
```

AST · строки 22–25

```
23 Инициализирует — : Super(InField)
24 Пустое тело функции.
```

<a id="sym-1246283"></a>

## FPropertyVisitorInfo::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 13 · function

```
bool FPropertyVisitorInfo::Identical(const FPropertyVisitorInfo & Other) const
```

AST · строки 13–20

```
15 Возвращает Property == Other.Property && ParentStructType == Other.ParentStructType && Index == Other.Index && PropertyInfo == Other.PropertyInfo && bContainsInnerProperties == Other.bContainsInnerProperties
```

<a id="sym-1246284"></a>

## FPropertyVisitorPath::InvalidIterator

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 26 · function

```
FPropertyVisitorPath::Iterator FPropertyVisitorPath::InvalidIterator()
```

AST · строки 26–30

```
28 Объявляет — static FPropertyVisitorPath EmptyPath;
29 Возвращает Iterator(EmptyPath.GetPath())
```

<a id="sym-1246285"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 32 · function

```
FPropertyVisitorPath::FPropertyVisitorPath(const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 32–54

```
34 Объявляет — const FEditPropertyChain::TDoubleLinkedListNode* PropertyIterator = PropertyChain.GetActiveMemberNode() ? PropertyChain.GetActiveMemberNode() : PropertyChain.GetHead();
35 Цикл с условием — while(PropertyIterator)
37   Объявляет — const FProperty* CurrentProperty = PropertyIterator->GetValue();
38   Объявляет — int32 ArrayIndex = PropertyEvent.GetArrayIndex(CurrentProperty->GetName());
39   Если (ArrayIndex == INDEX_NONE)
41     Вызывает Push(FPropertyVisitorInfo{CurrentProperty})
43   Иначе
43     Если (CurrentProperty->ArrayDim > 1)
45       Вызывает Push(FPropertyVisitorInfo{CurrentProperty, ArrayIndex, EPropertyVisitorInfoType::StaticArrayIndex})
47     Иначе
50       Вызывает Push(FPropertyVisitorInfo{CurrentProperty, ArrayIndex, EPropertyVisitorInfoType::ContainerIndex})
52   Записывает в PropertyIterator значение PropertyIterator->GetNextNode()
```

<a id="sym-1246286"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 56 · function

```
FPropertyVisitorPath::FPropertyVisitorPath(const FArchiveSerializedPropertyChain & PropertyChain)
```

AST · строки 56–68

```
58 Объявляет — TArray<class FProperty*, TInlineAllocator<8>>::TConstIterator PropertyIterator = PropertyChain.GetRootIterator();
59 Цикл с условием — while (PropertyIterator)
61   Объявляет — const FProperty* CurrentProperty = (*PropertyIterator);
64   Вызывает Push(FPropertyVisitorInfo{CurrentProperty})
66   Операция — ++PropertyIterator
```

<a id="sym-1246287"></a>

## FPropertyVisitorPath::ToString

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 70 · function

```
FString FPropertyVisitorPath::ToString(const TCHAR * Separator) const
```

Возвращает результат PropertyVisitorHelpers::PathToString с аргументами Path, Separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает PropertyVisitorHelpers::PathToString(Path, Separator)
```

<a id="sym-1246288"></a>

## FPropertyVisitorPath::ToString

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 75 · function

```
void FPropertyVisitorPath::ToString(FStringBuilderBase & Out,const TCHAR * Separator) const
```

Передаёт управление PropertyVisitorHelpers::PathToString с аргументами Path, Out, Separator. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает PropertyVisitorHelpers::PathToString(Path, Out, Separator)
```

<a id="sym-1246289"></a>

## FPropertyVisitorPath::AppendString

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 80 · function

```
void FPropertyVisitorPath::AppendString(FStringBuilderBase & Out,const TCHAR * Separator) const
```

Передаёт управление PropertyVisitorHelpers::PathAppendString с аргументами Path, Out, Separator. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает PropertyVisitorHelpers::PathAppendString(Path, Out, Separator)
```

<a id="sym-1246290"></a>

## FPropertyVisitorPath::Contained

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 85 · function

```
bool FPropertyVisitorPath::Contained(const FPropertyVisitorPath & Other,bool * bIsEqual) const
```

Возвращает результат PropertyVisitorHelpers::PathIsContainedWithin с аргументами Path, Other.Path, bIsEqual. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает PropertyVisitorHelpers::PathIsContainedWithin(Path, Other.Path, bIsEqual)
```

<a id="sym-1246291"></a>

## FPropertyVisitorPath::GetPropertyDataPtr

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 90 · function

```
void * FPropertyVisitorPath::GetPropertyDataPtr(UObject * Object) const
```

AST · строки 90–94

```
92 Вызывает checkf(Object, TEXT("Expecting an valid object"))
93 Возвращает PropertyVisitorHelpers::ResolveVisitedPath(Object->GetClass(), Object, *this)
```

<a id="sym-1246292"></a>

## FPropertyVisitorPath::ToSerializedPropertyChain

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 96 · function

```
FArchiveSerializedPropertyChain FPropertyVisitorPath::ToSerializedPropertyChain() const
```

Возвращает результат PropertyVisitorHelpers::PathToSerializedPropertyChain с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает PropertyVisitorHelpers::PathToSerializedPropertyChain(Path)
```

<a id="sym-1246293"></a>

## PropertyVisitorHelpers::VisitProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 102 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPropertyVisitorControlFlow PropertyVisitorHelpers::VisitProperty(const UStruct * PropertyOwner,const FProperty * Property,FPropertyVisitorPath & Path,const FPropertyVisitorData & InData,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorPath &,const FPropertyVisitorData &)> InFunc)
```

AST · строки 102–109

```
104 Объявляет — FPropertyVisitorContext Context(Path, InData);
105 Возвращает VisitProperty(PropertyOwner, Property, Context, [&InFunc](const FPropertyVisitorContext& Context) -> EPropertyVisitorControlFlow { return InFunc(Context.Path, Context.Data); })
```

<a id="sym-1246294"></a>

## PropertyVisitorHelpers::VisitProperty::__anon2abb95070102

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 106 · function

```
EPropertyVisitorControlFlow PropertyVisitorHelpers::VisitProperty::__anon2abb95070102(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 106–108

```
105 Захват лямбды — [&InFunc]
107 Возвращает InFunc(Context.Path, Context.Data)
```

<a id="sym-1246295"></a>

## PropertyVisitorHelpers::VisitProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 112 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EPropertyVisitorControlFlow PropertyVisitorHelpers::VisitProperty(const UStruct * PropertyOwner,const FProperty * Property,FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc)
```

AST · строки 112–145

```
114 Объявляет — EPropertyVisitorControlFlow RetVal = EPropertyVisitorControlFlow::StepOver;
117 Если (Property->ArrayDim == 1)
119   Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(Property, PropertyOwner));
120   Объявляет — FPropertyVisitorData Data(Property->ContainerPtrToValuePtr<void>(Context.Data.PropertyData), /*ParentStructData*/Context.Data.PropertyData);
121   Объявляет — FPropertyVisitorContext SubContext(Context.Path, Data, Context.Scope);
123   Записывает в RetVal значение Property->Visit(SubContext, InFunc)
125 Иначе
128   Цикл — for (int32 StaticArrayIndex = 0; StaticArrayIndex < Property->ArrayDim; ++StaticArrayIndex)
130     Объявляет — FPropertyVisitorScope Scope(Context.Path, FPropertyVisitorInfo(Property, StaticArrayIndex, EPropertyVisitorInfoType::StaticArrayIndex, PropertyOwner));
132     Объявляет — FPropertyVisitorData Data(Property->ContainerPtrToValuePtr<void>(Context.Data.PropertyData, StaticArrayIndex), /*ParentStructData*/Context.Data.PropertyData);
133     Объявляет — FPropertyVisitorContext SubContext(Context.Path, Data, Context.Scope);
135     Записывает в RetVal значение Property->Visit(SubContext, InFunc)
137     Если (RetVal == EPropertyVisitorControlFlow::Stop || RetVal == EPropertyVisitorControlFlow::StepOut)
140       Выходит из ближайшего цикла или switch — break;
144 Возвращает RetVal
```

<a id="sym-1246296"></a>

## PropertyVisitorHelpers::PathToString

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 147 · function

```
FString PropertyVisitorHelpers::PathToString(TArrayView<const FPropertyVisitorInfo> Path,const TCHAR * Separator)
```

AST · строки 147–152

```
149 Объявляет — TStringBuilder<FName::StringBufferSize> PropertyPath;
150 Вызывает PathAppendString(Path, PropertyPath, Separator)
151 Возвращает PropertyPath.ToString()
```

<a id="sym-1246297"></a>

## PropertyVisitorHelpers::PathToString

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 154 · function

```
void PropertyVisitorHelpers::PathToString(TArrayView<const FPropertyVisitorInfo> Path,FStringBuilderBase & Out,const TCHAR * Separator)
```

AST · строки 154–158

```
156 Вызывает Out.Reset()
157 Вызывает PathAppendString(Path, Out, Separator)
```

<a id="sym-1246298"></a>

## PropertyVisitorHelpers::PathAppendString

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 160 · function

```
void PropertyVisitorHelpers::PathAppendString(TArrayView<const FPropertyVisitorInfo> Path,FStringBuilderBase & Out,const TCHAR * Separator)
```

AST · строки 160–215

```
162 Объявляет — bool bFirstEntry = true;
163 Перебор — for (const FPropertyVisitorInfo& Entry : Path)
165   Объявляет — bool bDisplayPropertyName = false;
166   Объявляет — bool bDisplayIndex = false;
167   Объявляет — FString Suffix;
168   Выбор ветви — switch (Entry.PropertyInfo)
170     Ветка EPropertyVisitorInfoType::None
171       Записывает в bDisplayPropertyName значение true
172       Выходит из ближайшего цикла или switch — break;
173     Ветка EPropertyVisitorInfoType::StaticArrayIndex
174       Записывает в bDisplayPropertyName значение true
175       Записывает в bDisplayIndex значение true
176       Выходит из ближайшего цикла или switch — break;
177     Ветка EPropertyVisitorInfoType::ContainerIndex
178       Записывает в bDisplayIndex значение true
179       Выходит из ближайшего цикла или switch — break;
180     Ветка EPropertyVisitorInfoType::MapKey
181       Записывает в bDisplayIndex значение true
182       Записывает в Suffix значение TEXT("Key")
183       Выходит из ближайшего цикла или switch — break;
184     Ветка EPropertyVisitorInfoType::MapValue
185       Записывает в bDisplayIndex значение true
186       Записывает в Suffix значение TEXT("Value")
187       Выходит из ближайшего цикла или switch — break;
188     Ветка default
189       Вызывает checkf(false, TEXT("Unsupported enum value"))
190       Выходит из ближайшего цикла или switch — break;
192   Если (bDisplayPropertyName)
194     Если (bFirstEntry)
196       Записывает в bFirstEntry значение false
198     Иначе
200       Вызывает Out.Append(Separator)
202     Вызывает Out.Append(Entry.Property->GetAuthoredName())
204   Если (bDisplayIndex)
206     Вызывает checkf(Entry.Index != INDEX_NONE, TEXT("Expecting the index to be valid"))
207     Вызывает Out.Appendf(TEXT("[%d]"), Entry.Index)
209   Если (Suffix.Len())
211     Вызывает Out.Append(Separator)
212     Вызывает Out.Append(Suffix)
```

<a id="sym-1246299"></a>

## PropertyVisitorHelpers::PathIsContainedWithin

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 217 · function

```
bool PropertyVisitorHelpers::PathIsContainedWithin(TArrayView<const FPropertyVisitorInfo> Path,TArrayView<const FPropertyVisitorInfo> OtherPath,bool * bIsEqual)
```

AST · строки 217–256

```
219 Объявляет — int32 i;
220 Цикл — for (i = 0; i < Path.Num(); ++i)
222   Если (i >= OtherPath.Num())
225     Выходит из ближайшего цикла или switch — break;
228   Объявляет — const FPropertyVisitorInfo& PathInfo = Path[i];
229   Объявляет — const FPropertyVisitorInfo& OtherPathInfo = OtherPath[i];
231   Если (PathInfo.Property != OtherPathInfo.Property)
234     Выходит из ближайшего цикла или switch — break;
237   Если (PathInfo.PropertyInfo != OtherPathInfo.PropertyInfo)
239     Если (PathInfo.PropertyInfo != EPropertyVisitorInfoType::None)
242       Выходит из ближайшего цикла или switch — break;
245   Иначе
245     Если (PathInfo.Index != OtherPathInfo.Index)
248       Выходит из ближайшего цикла или switch — break;
251 Если (bIsEqual)
253   Записывает в *bIsEqual значение i == OtherPath.Num()
255 Возвращает i == Path.Num()
```

<a id="sym-1246300"></a>

## PropertyVisitorHelpers::PathToSerializedPropertyChain

Source/Runtime/CoreUObject/Private/UObject/PropertyVisitor.cpp, строка 258 · function

```
FArchiveSerializedPropertyChain PropertyVisitorHelpers::PathToSerializedPropertyChain(TArrayView<const FPropertyVisitorInfo> Path)
```

AST · строки 258–267

```
260 Объявляет — FArchiveSerializedPropertyChain Chain;
261 Перебор — for (const FPropertyVisitorInfo& Info : Path)
264   Вызывает Chain.PushProperty(const_cast<FProperty*>(Info.Property), Info.Property->IsEditorOnlyProperty())
266 Возвращает Chain
```

<a id="sym-1246301"></a>

## IMPLEMENT_FIELD

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 14 · function

```
IMPLEMENT_FIELD(FWeakObjectProperty)
```

Границы Ctags · строки 14–19

```
18 Пустое тело функции.
```

<a id="sym-1246302"></a>

## FWeakObjectProperty::FWeakObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 21 · function

```
FWeakObjectProperty::FWeakObjectProperty(FFieldVariant InOwner,const UECodeGen_Private::FWeakObjectPropertyParams & Prop)
```

AST · строки 21–24

```
22 Инициализирует — : Super(InOwner, Prop)
23 Пустое тело функции.
```

<a id="sym-1246303"></a>

## FWeakObjectProperty::FWeakObjectProperty

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 27 · function

```
FWeakObjectProperty::FWeakObjectProperty(UField * InField)
```

AST · строки 27–30

```
28 Инициализирует — : Super(InField)
29 Пустое тело функции.
```

<a id="sym-1246304"></a>

## FWeakObjectProperty::GetCPPType

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 33 · function

```
FString FWeakObjectProperty::GetCPPType(FString * ExtendedTypeText,uint32 CPPExportFlags) const
```

AST · строки 33–41

```
35 Вызывает check(PropertyClass)
36 Если (PropertyFlags & CPF_AutoWeak)
38   Возвращает FString::Printf(TEXT("TAutoWeakObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass.GetName())
40 Возвращает FString::Printf(TEXT("TWeakObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass.GetName())
```

<a id="sym-1246305"></a>

## FWeakObjectProperty::GetCPPMacroType

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 43 · function

```
FString FWeakObjectProperty::GetCPPMacroType(FString & ExtendedTypeText) const
```

AST · строки 43–52

```
45 Если (PropertyFlags & CPF_AutoWeak)
47   Записывает в ExtendedTypeText значение FString::Printf(TEXT("TAutoWeakObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
48   Возвращает TEXT("AUTOWEAKOBJECT")
50 Записывает в ExtendedTypeText значение FString::Printf(TEXT("TWeakObjectPtr<%s%s>"), PropertyClass->GetPrefixCPP(), *PropertyClass->GetName())
51 Возвращает TEXT("WEAKOBJECT")
```

<a id="sym-1246306"></a>

## FWeakObjectProperty::LinkInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 54 · function

```
void FWeakObjectProperty::LinkInternal(FArchive & Ar)
```

AST · строки 54–58

```
56 Вызывает checkf(!HasAnyPropertyFlags(CPF_NonNullable), TEXT("Weak Object Properties can't be non nullable but \"%s\" is marked as CPF_NonNullable"), *GetFullName())
57 Вызывает Super::LinkInternal(Ar)
```

<a id="sym-1246307"></a>

## FWeakObjectProperty::SerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 60 · function

```
void FWeakObjectProperty::SerializeItem(FStructuredArchive::FSlot Slot,TNotNull<void * > Value,void const * Defaults) const
```

AST с фрагментами · строки 60–101

```
62 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
64 Объявляет — UObject* OldObjectValue = nullptr;
65 Фрагмент с неоднозначным синтаксисом — #if UE_WITH_REMOTE_OBJECT_HANDLE if (!UnderlyingArchive.HasAnyPortFlags(PPF_AvoidRemoteObjectMigration)) #endif { OldObjectValue = GetObjectPropertyValue(Value); } Slot << *(FWeakObjectPtr*)NotNullGet(Value); if ( #if UE_WITH_REMOTE_OBJECT_HANDLE !UnderlyingArchive.HasAnyPortFlags(PPF_AvoidRemoteObjectMigration) && #endif (UnderlyingArchive.IsLoading() || UnderlyingArchive.IsModifyingWeakAndStrongReferences())) { UObject* NewObjectValue = GetObjectPropertyValue(Value); if (OldObjectValue != NewObjectValue) { #if USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING if (UnderlyingArchive.IsLoading() && !UnderlyingArchive.IsObjectReferenceCollector()) { if (ULinkerPlaceholderExportObject* PlaceholderVal = Cast<ULinkerPlaceholderExportObject>(NewObjectValue)) { PlaceholderVal->AddReferencingPropertyValue(this, Value); } else if (ULinkerPlaceholderClass* PlaceholderClass = Cast<ULinkerPlaceholderClass>(NewObjectValue)) { PlaceholderClass->AddReferencingPropertyValue(this, Value); } } #endif // USE_CIRCULAR_DEPENDENCY_LOAD_DEFERRING CheckValidObject(Value, nullptr); // FWeakObjectProperty is never non-nullable at this point so it's ok to pass null as the current value } }
```

<a id="sym-1246308"></a>

## FWeakObjectProperty::Identical

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 104 · function

```
bool FWeakObjectProperty::Identical(TNotNull<const void * > A,const void * B,uint32 PortFlags) const
```

AST · строки 104–117

```
106 Если ((PortFlags & PPF_AvoidRemoteObjectMigration) != 0)
111   Объявляет — FWeakObjectPtr ObjectA = GetPropertyValue(A);
112   Объявляет — FWeakObjectPtr ObjectB = B ? GetPropertyValue(B) : FWeakObjectPtr();
114   Возвращает ObjectA == ObjectB
116 Возвращает Super::Identical(A, B, PortFlags)
```

<a id="sym-1246309"></a>

## FWeakObjectProperty::NetSerializeItem

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 119 · function

```
bool FWeakObjectProperty::NetSerializeItem(FArchive & Ar,UPackageMap * Map,TNotNull<void * > Data,TArray<uint8> * MetaData) const
```

AST · строки 119–137

```
121 Объявляет — const bool bUseRemoteObjectReference = Map && Map->IsUsingRemoteObjectReferences();
122 Если (bUseRemoteObjectReference)
124   Объявляет — FWeakObjectPtr* WeakPtr = GetPropertyValuePtr(Data);
126   Объявляет — FRemoteObjectReference RemoteReference(FObjectPtr(WeakPtr->GetRemoteId()));
127   Объявляет — bool bResult = false;
128   Вызывает RemoteReference.NetSerialize(Ar, Map, bResult)
130   Если (Ar.IsLoading())
132     Записывает в *WeakPtr значение RemoteReference.ToWeakPtr()
134   Возвращает bResult
136 Возвращает Super::NetSerializeItem(Ar, Map, Data, MetaData)
```

<a id="sym-1246310"></a>

## FWeakObjectProperty::GetObjectPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 140 · function

```
UObject * FWeakObjectProperty::GetObjectPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 140–143

```
142 Возвращает GetPropertyValue(PropertyValueAddress).Get()
```

<a id="sym-1246311"></a>

## FWeakObjectProperty::GetObjectPtrPropertyValue

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 145 · function

```
TObjectPtr<UObject> FWeakObjectProperty::GetObjectPtrPropertyValue(const void * PropertyValueAddress) const
```

AST · строки 145–148

```
147 Возвращает TObjectPtr<UObject>(GetPropertyValue(PropertyValueAddress).Get())
```

<a id="sym-1246312"></a>

## FWeakObjectProperty::GetObjectPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 150 · function

```
UObject * FWeakObjectProperty::GetObjectPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 150–155

```
152 Объявляет — UObject* Result = nullptr;
153 Вызывает GetWrappedUObjectPtrValues<FWeakObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
154 Возвращает Result
```

<a id="sym-1246313"></a>

## FWeakObjectProperty::GetObjectPtrPropertyValue_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 157 · function

```
TObjectPtr<UObject> FWeakObjectProperty::GetObjectPtrPropertyValue_InContainer(const void * ContainerAddress,int32 ArrayIndex) const
```

AST · строки 157–162

```
159 Объявляет — TObjectPtr<UObject> Result = nullptr;
160 Вызывает GetWrappedUObjectPtrValues<FWeakObjectPtr>(&Result, ContainerAddress, EPropertyMemoryAccess::InContainer, ArrayIndex, 1)
161 Возвращает Result
```

<a id="sym-1246314"></a>

## FWeakObjectProperty::SetObjectPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 164 · function

```
void FWeakObjectProperty::SetObjectPropertyValueUnchecked(void * PropertyValueAddress,UObject * Value) const
```

AST · строки 164–167

```
166 Вызывает SetPropertyValue(PropertyValueAddress, TCppType(Value))
```

<a id="sym-1246315"></a>

## FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 169 · function

```
void FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked(void * PropertyValueAddress,TObjectPtr<UObject> Ptr) const
```

AST · строки 169–172

```
171 Вызывает SetPropertyValue(PropertyValueAddress, TCppType(Ptr))
```

<a id="sym-1246316"></a>

## FWeakObjectProperty::SetObjectPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 174 · function

```
void FWeakObjectProperty::SetObjectPropertyValueUnchecked_InContainer(void * ContainerAddress,UObject * Value,int32 ArrayIndex) const
```

AST · строки 174–177

```
176 Вызывает SetWrappedUObjectPtrValues<FWeakObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Value, ArrayIndex, 1)
```

<a id="sym-1246317"></a>

## FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 179 · function

```
void FWeakObjectProperty::SetObjectPtrPropertyValueUnchecked_InContainer(void * ContainerAddress,TObjectPtr<UObject> Ptr,int32 ArrayIndex) const
```

AST · строки 179–182

```
181 Вызывает SetWrappedUObjectPtrValues<FWeakObjectPtr>(ContainerAddress, EPropertyMemoryAccess::InContainer, &Ptr, ArrayIndex, 1)
```

<a id="sym-1246318"></a>

## FWeakObjectProperty::GetValueTypeHashInternal

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 184 · function

```
uint32 FWeakObjectProperty::GetValueTypeHashInternal(const void * Src) const
```

AST · строки 184–187

```
186 Возвращает GetTypeHash(*(FWeakObjectPtr*)Src)
```

<a id="sym-1246319"></a>

## FWeakObjectProperty::CopySingleValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 189 · function

```
void FWeakObjectProperty::CopySingleValueToScriptVM(void * Dest,void const * Src) const
```

AST · строки 189–196

```
191 Ветка препроцессора — #if UE_GC_RUN_WEAKPTR_BARRIERS
192   Записывает в *(FObjectPtr*)Dest значение ((const FWeakObjectPtr*)Src)->Get()
193   Ветка препроцессора — #else
194     Записывает в *(UObject**)Dest значение ((const FWeakObjectPtr*)Src)->Get()
```

<a id="sym-1246320"></a>

## FWeakObjectProperty::CopySingleValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 198 · function

```
void FWeakObjectProperty::CopySingleValueFromScriptVM(void * Dest,void const * Src) const
```

AST · строки 198–201

```
200 Записывает в *(FWeakObjectPtr*)Dest значение *(UObject**)Src
```

<a id="sym-1246321"></a>

## FWeakObjectProperty::CopyCompleteValueToScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 203 · function

```
void FWeakObjectProperty::CopyCompleteValueToScriptVM(void * Dest,void const * Src) const
```

AST · строки 203–206

```
205 Вызывает GetWrappedUObjectPtrValues<FWeakObjectPtr>((UObject**)Dest, Src, EPropertyMemoryAccess::Direct, 0, ArrayDim)
```

<a id="sym-1246322"></a>

## FWeakObjectProperty::CopyCompleteValueFromScriptVM

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 208 · function

```
void FWeakObjectProperty::CopyCompleteValueFromScriptVM(void * Dest,void const * Src) const
```

AST · строки 208–211

```
210 Вызывает SetWrappedUObjectPtrValues<FWeakObjectPtr>(Dest, EPropertyMemoryAccess::Direct, (UObject**)Src, 0, ArrayDim)
```

<a id="sym-1246323"></a>

## FWeakObjectProperty::CopyCompleteValueToScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 213 · function

```
void FWeakObjectProperty::CopyCompleteValueToScriptVM_InContainer(void * OutValue,void const * InContainer) const
```

AST · строки 213–216

```
215 Вызывает GetWrappedUObjectPtrValues<FWeakObjectPtr>((UObject**)OutValue, InContainer, EPropertyMemoryAccess::InContainer, 0, ArrayDim)
```

<a id="sym-1246324"></a>

## FWeakObjectProperty::CopyCompleteValueFromScriptVM_InContainer

Source/Runtime/CoreUObject/Private/UObject/PropertyWeakObjectPtr.cpp, строка 218 · function

```
void FWeakObjectProperty::CopyCompleteValueFromScriptVM_InContainer(void * OutContainer,void const * InValue) const
```

AST · строки 218–221

```
220 Вызывает SetWrappedUObjectPtrValues<FWeakObjectPtr>(OutContainer, EPropertyMemoryAccess::InContainer, (UObject**)InValue, 0, ArrayDim)
```

<a id="sym-1246325"></a>

## UE::GC::FReachabilityAnalysisState::Init

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 17 · function

```
void UE::GC::FReachabilityAnalysisState::Init()
```

Выполняет присваивание NumIterations из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в NumIterations значение 0
```

<a id="sym-1246326"></a>

## UE::GC::FReachabilityAnalysisState::SetupWorkers

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 22 · function

```
void UE::GC::FReachabilityAnalysisState::SetupWorkers(int32 InNumWorkers)
```

AST · строки 22–27

```
24 Записывает в NumWorkers значение InNumWorkers
25 Записывает в Stats значение {}
26 Записывает в bIsSuspended значение false
```

<a id="sym-1246327"></a>

## UE::GC::FReachabilityAnalysisState::UpdateStats

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 29 · function

```
void UE::GC::FReachabilityAnalysisState::UpdateStats(const FProcessorStats & InStats)
```

Передаёт управление Stats.AddStats с аргументами InStats. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Stats.AddStats(InStats)
```

<a id="sym-1246328"></a>

## UE::GC::FReachabilityAnalysisState::ResetWorkers

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 34 · function

```
void UE::GC::FReachabilityAnalysisState::ResetWorkers()
```

Выполняет присваивание NumWorkers из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в NumWorkers значение 0
```

<a id="sym-1246329"></a>

## UE::GC::FReachabilityAnalysisState::FinishIteration

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 39 · function

```
void UE::GC::FReachabilityAnalysisState::FinishIteration()
```

AST · строки 39–42

```
41 Операция — NumIterations++
```

<a id="sym-1246330"></a>

## UE::GC::VerseGCIsTerminationPending

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 44 · function

```
bool UE::GC::VerseGCIsTerminationPending()
```

AST · строки 44–55

```
46 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
47   Если (GIsFrankenGCCollecting)
49     Объявляет — Verse::FIOContext Context = Verse::FIOContextPromise{};
50     Возвращает Verse::FHeap::IsGCTerminationPendingExternalSignal(Context)
54 Возвращает true
```

<a id="sym-1246331"></a>

## UE::GC::FReachabilityAnalysisState::CheckIfAnyContextIsSuspended

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 57 · function

```
bool UE::GC::FReachabilityAnalysisState::CheckIfAnyContextIsSuspended()
```

AST · строки 57–69

```
59 Записывает в bIsSuspended значение false
60 Цикл — for (int32 WorkerIndex = 0; WorkerIndex < NumWorkers && !bIsSuspended; ++WorkerIndex)
62   Записывает в bIsSuspended значение Contexts[WorkerIndex]->bIsSuspended
64 Если (!bIsSuspended)
66   Записывает в bIsSuspended значение !VerseGCIsTerminationPending()
68 Возвращает bIsSuspended
```

<a id="sym-1246332"></a>

## UE::GC::Private::FIterationTimerStat::ToString

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 78 · function

```
FString UE::GC::Private::FIterationTimerStat::ToString() const
```

AST · строки 78–81

```
80 Возвращает FString::Printf(TEXT("%7.3fms, Iterations: %4d, Max: %7.3fms (%4d)"), Total * 1000, NumIterations, Max * 1000, SlowestIteration)
```

<a id="sym-1246333"></a>

## UE::GC::Private::FStats::DumpToLog

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.cpp, строка 83 · function

```
void UE::GC::Private::FStats::DumpToLog()
```

AST · строки 83–107

```
85 Операция — #define UE_TRUE_FALSE(b) (b ? TEXT("true") : TEXT("false"))
86 Вызывает UE_LOGF(LogGarbage, Log, "Garbage Collection Total  %7.3fms%ls", TotalTime * 1000, bInProgress ? TEXT(" (still in progress, results may be incomplete)") : TEXT(""))
87 Вызывает UE_LOGF(LogGarbage, Log, "  Verify                  %7.3fms", VerifyTime * 1000)
88 Вызывает UE_LOGF(LogGarbage, Log, "  Reachability            %ls", *ReachabilityTime.ToString())
89 Вызывает UE_LOGF(LogGarbage, Log, "    MarkAsUnreachable     %7.3fms", MarkObjectsAsUnreachableTime * 1000)
90 Вызывает UE_LOGF(LogGarbage, Log, "    Reference Collection  %ls", *ReferenceCollectionTime.ToString())
91 Вызывает UE_LOGF(LogGarbage, Log, "  GarbageTracking         %7.3fms", GarbageTrackingTime * 1000)
92 Вызывает UE_LOGF(LogGarbage, Log, "  DissolveClusters        %7.3fms", DissolveUnreachableClustersTime * 1000)
93 Вызывает UE_LOGF(LogGarbage, Log, "  GatherUnreachable       %ls", *GatherUnreachableTime.ToString())
94 Вызывает UE_LOGF(LogGarbage, Log, "  NotifyUnreachable       %7.3fms", NotifyUnreachableTime * 1000)
95 Вызывает UE_LOGF(LogGarbage, Log, "  VerifyNoUnreachable     %7.3fms", VerifyNoUnreachableTime * 1000)
96 Вызывает UE_LOGF(LogGarbage, Log, "  Unhashing               %ls", *UnhashingTime.ToString())
97 Вызывает UE_LOGF(LogGarbage, Log, "  DestroyGarbage          %ls", *DestroyGarbageTime.ToString())
99 Вызывает UE_LOGF(LogGarbage, Log, "Pre GC:     Objects: %7d, Roots : %7d, Clusters : %7d, Clustered Objects : %7d", NumObjects, NumRoots, NumClusters, NumClusteredObjects)
100 Вызывает UE_LOGF(LogGarbage, Log, "Destroyed:  Objects: %7d, including        Clusters : %7d, Clustered Objects : %7d", NumUnreachableObjects, NumDissolvedClusters, NumUnreachableClusteredObjects)
101 Вызывает UE_LOGF(LogGarbage, Log, "Number of barrier objects: %d", NumBarrierObjects)
102 Вызывает UE_LOGF(LogGarbage, Log, "Number of weak references for clearing %d and objects that need weak reference clearing: %d", NumWeakReferencesForClearing, NumObjectsThatNeedWeakReferenceClearing)
103 Вызывает UE_LOGF(LogGarbage, Log, "Started as full purge: %ls, finished as full purge: %ls", UE_TRUE_FALSE(bStartedAsFullPurge), UE_TRUE_FALSE(bFinishedAsFullPurge))
104 Вызывает UE_LOGF(LogGarbage, Log, "Flushed async loading: %ls", UE_TRUE_FALSE(bFlushedAsyncLoading))
105 Вызывает UE_LOGF(LogGarbage, Log, "Purged previous GC objects: %ls", UE_TRUE_FALSE(bPurgedPreviousGCObjects))
106 Операция — #undef UE_TRUE_FALSE
```

<a id="sym-1246334"></a>

## UE::GC::FReachabilityAnalysisState::FReachabilityAnalysisState

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 61 · prototype

```
UE::GC::FReachabilityAnalysisState::FReachabilityAnalysisState()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1246335"></a>

## UE::GC::FReachabilityAnalysisState::StartTimer

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 63 · function

```
void UE::GC::FReachabilityAnalysisState::StartTimer(double InTimeLimit)
```

AST · строки 63–67

```
65 Записывает в IterationTimeLimit значение InTimeLimit
66 Записывает в IterationStartTime значение FPlatformTime::Seconds()
```

<a id="sym-1246336"></a>

## UE::GC::FReachabilityAnalysisState::GetStats

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 69 · function

```
const UE::GC::FProcessorStats & UE::GC::FReachabilityAnalysisState::GetStats() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Stats
```

<a id="sym-1246337"></a>

## UE::GC::FReachabilityAnalysisState::IsSuspended

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 74 · function

```
bool UE::GC::FReachabilityAnalysisState::IsSuspended() const
```

AST · строки 74–77

```
76 Возвращает bIsSuspended
```

<a id="sym-1246338"></a>

## UE::GC::FReachabilityAnalysisState::CollectGarbage

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 80 · prototype

```
void UE::GC::FReachabilityAnalysisState::CollectGarbage(EObjectFlags KeepFlags,bool bFullPurge)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243598)

Комментарий исходника

```
Kicks off new Garbage Collection cycle
```

<a id="sym-1246339"></a>

## UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysisAndConditionallyPurgeGarbage

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 83 · prototype

```
void UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysisAndConditionallyPurgeGarbage(bool bReachabilityUsingTimeLimit)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243599)

Комментарий исходника

```
Performs Reachability Analysis (also incrementally) and destroys objects (also incrementally)
```

<a id="sym-1246340"></a>

## UE::GC::FReachabilityAnalysisState::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 86 · function

```
bool UE::GC::FReachabilityAnalysisState::IsTimeLimitExceeded() const
```

AST · строки 86–93

```
88 Если (IterationTimeLimit > 0.0)
90   Возвращает (FPlatformTime::Seconds() - IterationStartTime) >= IterationTimeLimit
92 Возвращает false
```

<a id="sym-1246341"></a>

## UE::GC::FReachabilityAnalysisState::GetNumWorkers

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 95 · function

```
int32 UE::GC::FReachabilityAnalysisState::GetNumWorkers() const
```

AST · строки 95–98

```
97 Возвращает NumWorkers
```

<a id="sym-1246342"></a>

## UE::GC::FReachabilityAnalysisState::GetContextArray

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 100 · function

```
FWorkerContext ** UE::GC::FReachabilityAnalysisState::GetContextArray()
```

Границы Ctags · строки 100–103

```
102 Возвращает Contexts
```

<a id="sym-1246343"></a>

## UE::GC::FReachabilityAnalysisState::GetNumIterations

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 105 · function

```
int32 UE::GC::FReachabilityAnalysisState::GetNumIterations() const
```

AST · строки 105–108

```
107 Возвращает NumIterations
```

<a id="sym-1246344"></a>

## UE::GC::FReachabilityAnalysisState::Init

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 111 · prototype

```
void UE::GC::FReachabilityAnalysisState::Init()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246325)

Комментарий исходника

```
Initializes reachability analysis
```

<a id="sym-1246345"></a>

## UE::GC::FReachabilityAnalysisState::SetupWorkers

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 114 · prototype

```
void UE::GC::FReachabilityAnalysisState::SetupWorkers(int32 InNumWorkers)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246326)

Комментарий исходника

```
Initializes expected number of worker threads
```

<a id="sym-1246346"></a>

## UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysis

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 117 · prototype

```
void UE::GC::FReachabilityAnalysisState::PerformReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243600)

Комментарий исходника

```
Main Garbage Collection function executed on Reachability Analysis Thread when StartEvent has been triggered
```

<a id="sym-1246347"></a>

## UE::GC::FReachabilityAnalysisState::UpdateStats

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 120 · prototype

```
void UE::GC::FReachabilityAnalysisState::UpdateStats(const UE::GC::FProcessorStats & InStats)
```

Комментарий исходника

```
Updates reachability analysis state after RA iteration
```

<a id="sym-1246348"></a>

## UE::GC::FReachabilityAnalysisState::CheckIfAnyContextIsSuspended

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 123 · prototype

```
bool UE::GC::FReachabilityAnalysisState::CheckIfAnyContextIsSuspended()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246331)

Комментарий исходника

```
Checks if any of the active worker contexts is suspended and updates the IsSuspended state
```

<a id="sym-1246349"></a>

## UE::GC::FReachabilityAnalysisState::ResetWorkers

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 126 · prototype

```
void UE::GC::FReachabilityAnalysisState::ResetWorkers()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246328)

Комментарий исходника

```
Resets workers after reachability analysis is fully complete
```

<a id="sym-1246350"></a>

## UE::GC::FReachabilityAnalysisState::FinishIteration

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 129 · prototype

```
void UE::GC::FReachabilityAnalysisState::FinishIteration()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246329)

Комментарий исходника

```
Marks the end of reachability iteration
```

<a id="sym-1246351"></a>

## UE::GC::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 139 · prototype

```
UE::GC::ENUM_CLASS_FLAGS(EGatherOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1246352"></a>

## UE::GC::GetNumThreadsForGather

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 141 · function

```
int32 UE::GC::GetNumThreadsForGather(const EGatherOptions Options,const int32 NumObjects)
```

AST · строки 141–151

```
143 Если (!!(Options & EGatherOptions::Parallel) && NumObjects > 0)
145   Объявляет — constexpr int32 MinNumObjectsPerThread = 100;
146   Объявляет — const int32 MaxNumThreads = FMath::Max(1, FTaskGraphInterface::Get().GetNumWorkerThreads());
147   Объявляет — const int32 NumThreadsForNumObjects = (NumObjects + MinNumObjectsPerThread - 1) / MinNumObjectsPerThread;
148   Возвращает FMath::Min(NumThreadsForNumObjects, MaxNumThreads)
150 Возвращает 1
```

<a id="sym-1246353"></a>

## UE::GC::TDefaultPayloadOps::Num

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 172 · function

```
int32 UE::GC::TDefaultPayloadOps::Num(const PayloadType & InPayload)
```

Возвращает результат InPayload.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает InPayload.Num()
```

<a id="sym-1246354"></a>

## UE::GC::TDefaultPayloadOps::Reserve

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 177 · function

```
bool UE::GC::TDefaultPayloadOps::Reserve(const TArray<TGatherIterator<PayloadType>,TInlineAllocator<32>> & ThreadIterators,PayloadType & OutPayload)
```

AST · строки 177–186

```
179 Объявляет — int32 SizeToReserve = 0;
180 Перебор — for (const TGatherIterator<PayloadType>& It : ThreadIterators)
182   Обновляет SizeToReserve операцией += с TDefaultPayloadOps<PayloadType>::Num(It.Payload)
184 Вызывает OutPayload.Reserve(TDefaultPayloadOps<PayloadType>::Num(OutPayload) + SizeToReserve)
185 Возвращает SizeToReserve > 0
```

<a id="sym-1246355"></a>

## UE::GC::TDefaultPayloadOps::Append

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 188 · function

```
void UE::GC::TDefaultPayloadOps::Append(const PayloadType & InSource,PayloadType & OutDest)
```

Передаёт управление OutDest.Append с аргументами InSource. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает OutDest.Append(InSource)
```

<a id="sym-1246356"></a>

## UE::GC::TThreadedGather::GetThreadIterators

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 203 · function

```
FThreadIterators & UE::GC::TThreadedGather::GetThreadIterators()
```

Границы Ctags · строки 203–206

```
205 Возвращает ThreadIterators
```

<a id="sym-1246357"></a>

## UE::GC::TThreadedGather::IsSuspended

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 208 · function

```
bool UE::GC::TThreadedGather::IsSuspended() const
```

AST · строки 208–211

```
210 Возвращает ThreadIterators.Num() > 0
```

<a id="sym-1246358"></a>

## UE::GC::TThreadedGather::IsPending

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 213 · function

```
AUTORTFM_ENABLE bool UE::GC::TThreadedGather::IsPending() const
```

AST · строки 213–216

```
215 Возвращает bIsPending
```

<a id="sym-1246359"></a>

## UE::GC::TThreadedGather::Init

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 218 · function

```
void UE::GC::TThreadedGather::Init()
```

Выполняет присваивание bIsPending из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 218–221

```
220 Записывает в bIsPending значение true
```

<a id="sym-1246360"></a>

## UE::GC::TThreadedGather::Start

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 223 · function

```
FORCENOINLINE void UE::GC::TThreadedGather::Start(const EGatherOptions Options,const int32 TotalNumObjects,const int32 FirstIndex=0,const int32 DesiredNumThreads=0)
```

AST · строки 223–239

```
225 Объявляет — int32 NumObjectsToProcess = TotalNumObjects - FirstIndex;
226 Объявляет — int32 NumThreads = DesiredNumThreads > 0 ? DesiredNumThreads : GetNumThreadsForGather(Options, NumObjectsToProcess);
227 Объявляет — int32 NumberOfObjectsPerThread = (NumObjectsToProcess / NumThreads) + 1;
229 Вызывает ThreadIterators.AddDefaulted(NumThreads)
231 Цикл — for (int32 ThreadIndex = 0; ThreadIndex < NumThreads; ++ThreadIndex)
233   Объявляет — FIterator& Iterator = ThreadIterators[ThreadIndex];
234   Записывает в Iterator.StartIndex значение ThreadIndex * NumberOfObjectsPerThread + FirstIndex
235   Записывает в Iterator.Index значение Iterator.StartIndex
236   Записывает в Iterator.Num значение (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (TotalNumObjects - (NumThreads - 1) * NumberOfObjectsPerThread)
237   Записывает в Iterator.LastIndex значение FMath::Min(TotalNumObjects - 1, Iterator.Index + Iterator.Num - 1)
```

<a id="sym-1246361"></a>

## UE::GC::TThreadedGather::Finish

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 241 · function

```
FORCENOINLINE void UE::GC::TThreadedGather::Finish(PayloadType & OutGatheredObjects)
```

AST · строки 241–256

```
243 Если (ThreadIterators.Num() == 1 && PayloadOps::Num(OutGatheredObjects) == 0)
245   Записывает в OutGatheredObjects значение MoveTemp(ThreadIterators[0].Payload)
247 Иначе
247   Если (PayloadOps::Reserve(ThreadIterators, OutGatheredObjects))
249     Перебор — for (FIterator& Iterator : ThreadIterators)
251       Вызывает PayloadOps::Append(Iterator.Payload, OutGatheredObjects)
254 Вызывает ThreadIterators.Reset()
255 Записывает в bIsPending значение false
```

<a id="sym-1246362"></a>

## UE::GC::TThreadedGather::NumWorkerThreads

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 258 · function

```
int32 UE::GC::TThreadedGather::NumWorkerThreads() const
```

Возвращает результат ThreadIterators.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ThreadIterators.Num()
```

<a id="sym-1246363"></a>

## UE::GC::TThreadedGather::NumScanned

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 263 · function

```
int32 UE::GC::TThreadedGather::NumScanned() const
```

AST · строки 263–271

```
265 Объявляет — int32 NumScanned = 0;
266 Перебор — for (const FIterator& ThreadState : ThreadIterators)
268   Обновляет NumScanned операцией += с ThreadState.Index - ThreadState.StartIndex
270 Возвращает NumScanned
```

<a id="sym-1246364"></a>

## UE::GC::TThreadedGather::NumGathered

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 273 · function

```
int32 UE::GC::TThreadedGather::NumGathered() const
```

AST · строки 273–281

```
275 Объявляет — int32 NumGathered = 0;
276 Перебор — for (const FIterator& ThreadState : ThreadIterators)
278   Обновляет NumGathered операцией += с PayloadOps::Num(ThreadState.Payload)
280 Возвращает NumGathered
```

<a id="sym-1246365"></a>

## UE::GC::FTimeSlicer::FTimeSlicer

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 299 · function

```
UE::GC::FTimeSlicer::FTimeSlicer(int32 InPollInterval,int32 InitialCounter,double InStartTime,double InTimeLimit,std::atomic<int32> & InTimeLimitFlag)
```

AST · строки 299–306

```
300 Инициализирует — : TimeLimitPollInterval(InPollInterval) , TimeLimitTimePollCounter(InitialCounter) , StartTime(InStartTime) , TimeLimit(InTimeLimit) , TimeLimitFlag(InTimeLimitFlag)
305 Пустое тело функции.
```

<a id="sym-1246366"></a>

## UE::GC::FTimeSlicer::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 308 · function

```
bool UE::GC::FTimeSlicer::IsTimeLimitExceeded()
```

AST · строки 308–329

```
310 Если (TimeLimit > 0.0)
312   Объявляет — const bool bPollTimeLimit = ((TimeLimitTimePollCounter++) % TimeLimitPollInterval == 0);
313   Если (bPollTimeLimit)
316     Если ((FPlatformTime::Seconds() - StartTime) >= TimeLimit)
318       Вызывает TimeLimitFlag.store(1, std::memory_order_relaxed)
319       Возвращает true
322   Иначе
325     Возвращает !!TimeLimitFlag.load(std::memory_order_relaxed)
328 Возвращает false
```

<a id="sym-1246367"></a>

## UE::GC::Private::GetGarbageCollectionStats

Source/Runtime/CoreUObject/Private/UObject/ReachabilityAnalysisState.h, строка 341 · prototype

```
UE::GC::Private::FStats UE::GC::Private::GetGarbageCollectionStats()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243608)

Комментарий исходника

```
Returns statistics of the last Garbage Collecion cycle.

@return	Statistics of the last Garabage Collection cycle.
```

<a id="sym-1246368"></a>

## FRedirectionSummary::FRedirectionSummary

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 9 · function

```
FRedirectionSummary::FRedirectionSummary(FRedirectionSummary && Other)
```

AST · строки 9–12

```
11 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1246369"></a>

## FRedirectionSummary::operator =

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 14 · function

```
FRedirectionSummary & FRedirectionSummary::operator =(FRedirectionSummary && Other)
```

Границы Ctags · строки 14–45

```
16 Если (&Other == this)
18   Возвращает *this
23 Объявляет — TOptional<FWriteScopeLock> ScopeA;
24 Объявляет — TOptional<FWriteScopeLock> ScopeB;
25 Если (&Other < this)
27   Вызывает ScopeA.Emplace(Other.Lock)
28   Вызывает ScopeB.Emplace(Lock)
30 Иначе
32   Вызывает ScopeA.Emplace(Lock)
33   Вызывает ScopeB.Emplace(Other.Lock)
36 Записывает в RedirectsForPackage значение MoveTemp(Other.RedirectsForPackage)
37 Записывает в GlobalRedirects значение MoveTemp(Other.GlobalRedirects)
38 Записывает в PrefixedRedirects значение MoveTemp(Other.PrefixedRedirects)
40 Вызывает Other.RedirectsForPackage.Empty()
41 Вызывает Other.GlobalRedirects.Empty()
42 Вызывает Other.PrefixedRedirects.Empty()
44 Возвращает *this
```

<a id="sym-1246370"></a>

## FRedirectionSummary::Add

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 47 · function

```
void FRedirectionSummary::Add(const FCoreRedirect & CoreRedirect)
```

AST · строки 47–68

```
49 Объявляет — FWriteScopeLock ScopeLock(Lock);
51 Если (CoreRedirect.IsPrefixMatch() && !CoreRedirect.OldName.PackageName.IsNone())
53   Вызывает PrefixedRedirects.Add(FCoreRedirect(CoreRedirect))
55 Иначе
55   Если (CoreRedirect.IsWildcardMatch() || CoreRedirect.OldName.PackageName.IsNone())
57     Вызывает GlobalRedirects.Add(FCoreRedirect(CoreRedirect))
59     Вызывает OnGlobalCoreRedirectAdded.Broadcast(CoreRedirect)
61   Иначе
63     Перебор — for (FName PackageName : GetAffectedPackages(CoreRedirect))
65       Вызывает RedirectsForPackage.FindOrAdd(PackageName).Add(FCoreRedirect(CoreRedirect))
```

<a id="sym-1246371"></a>

## FRedirectionSummary::Remove

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 70 · function

```
void FRedirectionSummary::Remove(const FCoreRedirect & CoreRedirect)
```

AST · строки 70–97

```
72 Объявляет — FWriteScopeLock ScopeLock(Lock);
74 Если (CoreRedirect.IsPrefixMatch() && !CoreRedirect.OldName.PackageName.IsNone())
76   Вызывает PrefixedRedirects.Remove(CoreRedirect)
78 Иначе
78   Если (CoreRedirect.IsWildcardMatch() || CoreRedirect.OldName.PackageName.IsNone())
80     Вызывает GlobalRedirects.Remove(CoreRedirect)
82   Иначе
84     Перебор — for (FName PackageName : GetAffectedPackages(CoreRedirect))
86       Объявляет — FRedirectContainer* Container = RedirectsForPackage.Find(PackageName);
87       Если (Container)
89         Вызывает Container->Remove(CoreRedirect)
90         Если (Container->IsEmpty())
92           Вызывает RedirectsForPackage.Remove(PackageName)
```

<a id="sym-1246372"></a>

## FRedirectionSummary::AddObjectRedirector

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 99 · function

```
void FRedirectionSummary::AddObjectRedirector(const FCoreRedirect & ObjectRedirect)
```

AST · строки 99–103

```
101 Объявляет — FWriteScopeLock ScopeLock(Lock);
102 Вызывает ObjectRedirectsForPackage.FindOrAdd(ObjectRedirect.OldName.PackageName).Add(FCoreRedirect(ObjectRedirect))
```

<a id="sym-1246373"></a>

## FRedirectionSummary::RemoveObjectRedirector

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 105 · function

```
void FRedirectionSummary::RemoveObjectRedirector(const FCoreRedirect & ObjectRedirect)
```

AST · строки 105–120

```
107 Объявляет — FWriteScopeLock ScopeLock(Lock);
109 Объявляет — FRedirectContainer* Container = ObjectRedirectsForPackage.Find(ObjectRedirect.OldName.PackageName);
110 Если (!Container)
112   Завершает вызов без значения
115 Вызывает Container->Remove(ObjectRedirect)
116 Если (Container->IsEmpty())
118   Вызывает ObjectRedirectsForPackage.Remove(ObjectRedirect.OldName.PackageName)
```

<a id="sym-1246374"></a>

## FRedirectionSummary::GetObjectRedirectHashAffectingPackage

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 122 · function

```
void FRedirectionSummary::GetObjectRedirectHashAffectingPackage(const FName & PackageName,FBlake3 & Hasher)
```

AST · строки 122–147

```
125 Объявляет — FReadScopeLock ScopeLock(Lock);
127 Объявляет — const FRedirectContainer* Container = ObjectRedirectsForPackage.Find(PackageName);
128 Если (!Container)
130   Завершает вызов без значения
133 Объявляет — bool bSuccess = Container->TryAppendHashInReadLock(Hasher);
134 Если (bSuccess)
136   Завершает вызов без значения
141 Объявляет — FWriteScopeLock WriteLock(Lock);
142 Если (FRedirectContainer* Container = ObjectRedirectsForPackage.Find(PackageName))
144   Вызывает Container->AppendHashInWriteLock(Hasher)
```

<a id="sym-1246375"></a>

## FRedirectionSummary::GetHashAffectingPackages

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 149 · function

```
void FRedirectionSummary::GetHashAffectingPackages(const TConstArrayView<FName> & PackageNames,TArray<FBlake3Hash> & Hashes)
```

AST · строки 149–228

```
151 Вызывает check(Hashes.Num() == PackageNames.Num())
153 Если (PackageNames.IsEmpty())
155   Завершает вызов без значения
158 Объявляет — int32 Index = 0;
159 Объявляет — const FName* PackageNamesData = PackageNames.GetData();
160 Объявляет — int32 PackageNamesNum = PackageNames.Num();
161 Объявляет — bool bNeedWriteLock = false;
164 Объявляет — FReadScopeLock ScopeLock(Lock);
165 Цикл с условием — while (!bNeedWriteLock && Index < PackageNamesNum)
167   Объявляет — FBlake3 Hasher;
168   Объявляет — FRedirectContainer* Container = RedirectsForPackage.Find(PackageNamesData[Index]);
169   Если (!Container)
171     Операция — ++Index
173   Иначе
173     Если (Container->TryAppendHashInReadLock(Hasher))
175       Записывает в Hashes[Index] значение Hasher.Finalize()
176       Операция — ++Index
178     Иначе
180       Записывает в bNeedWriteLock значение true
185 Если (bNeedWriteLock)
188   Объявляет — FWriteScopeLock WriteLock(Lock);
189   Цикл с условием — while (Index < PackageNamesNum)
191     Объявляет — FRedirectContainer* Container = RedirectsForPackage.Find(PackageNamesData[Index]);
192     Если (Container)
194       Объявляет — FBlake3 Hasher;
195       Вызывает Container->AppendHashInWriteLock(Hasher)
196       Записывает в Hashes[Index] значение Hasher.Finalize()
198     Операция — ++Index
203 Цикл — for (int32 PackageIndex = 0; PackageIndex < PackageNamesNum; ++PackageIndex)
205   Объявляет — const FName& PackageName = PackageNamesData[PackageIndex];
207   Объявляет — bool bPrefixedRedirectFound = false;
208   Объявляет — FBlake3 Hasher;
209   Перебор — for (const TPair<FCoreRedirect, bool>& Pair : PrefixedRedirects)
211     Объявляет — FCoreRedirectObjectName ObjectName(PackageName.ToString());
213     Объявляет — const FCoreRedirect& Redirect = Pair.Key;
214     Объявляет — bool bMatch = Redirect.Matches(ObjectName);
215     Если (bMatch)
217       Вызывает Redirect.AppendHash(Hasher)
218       Записывает в bPrefixedRedirectFound значение true
222   Если (bPrefixedRedirectFound)
224     Вызывает Hasher.Update(&Hashes[PackageIndex], sizeof(FBlake3Hash))
225     Записывает в Hashes[PackageIndex] значение Hasher.Finalize()
```

<a id="sym-1246376"></a>

## FRedirectionSummary::AppendHashGlobal

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 230 · function

```
void FRedirectionSummary::AppendHashGlobal(FBlake3 & Hasher)
```

AST · строки 230–241

```
233 Объявляет — FReadScopeLock ScopeLock(Lock);
234 Если (GlobalRedirects.TryAppendHashInReadLock(Hasher))
236   Завершает вызов без значения
239 Объявляет — FWriteScopeLock WriteLock(Lock);
240 Вызывает GlobalRedirects.AppendHashInWriteLock(Hasher)
```

<a id="sym-1246377"></a>

## FRedirectionSummary::GetOnGlobalCoreRedirectAdded

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 243 · function

```
FCoreRedirects::FGlobalCoreRedirectAddedEvent & FRedirectionSummary::GetOnGlobalCoreRedirectAdded()
```

Границы Ctags · строки 243–246

```
245 Возвращает OnGlobalCoreRedirectAdded
```

<a id="sym-1246378"></a>

## FRedirectionSummary::DebugPrintGlobalCoreRedirects

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 248 · function

```
void FRedirectionSummary::DebugPrintGlobalCoreRedirects() const
```

Передаёт управление GlobalRedirects.DebugPrint без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает GlobalRedirects.DebugPrint()
```

<a id="sym-1246379"></a>

## FRedirectionSummary::FRedirectContainer::Add

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 253 · function

```
void FRedirectionSummary::FRedirectContainer::Add(FCoreRedirect && Redirect)
```

Границы Ctags · строки 253–257

```
255 Вызывает Redirects.Add(MoveTemp(Redirect))
256 Записывает в bHashDirty значение true
```

<a id="sym-1246380"></a>

## FRedirectionSummary::FRedirectContainer::Remove

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 259 · function

```
void FRedirectionSummary::FRedirectContainer::Remove(const FCoreRedirect & Redirect)
```

Границы Ctags · строки 259–263

```
261 Вызывает Redirects.Remove(Redirect)
262 Записывает в bHashDirty значение true
```

<a id="sym-1246381"></a>

## FRedirectionSummary::FRedirectContainer::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 265 · function

```
bool FRedirectionSummary::FRedirectContainer::IsEmpty() const
```

Возвращает результат Redirects.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 265–268

```
267 Возвращает Redirects.IsEmpty()
```

<a id="sym-1246382"></a>

## FRedirectionSummary::FRedirectContainer::Empty

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 270 · function

```
void FRedirectionSummary::FRedirectContainer::Empty()
```

Границы Ctags · строки 270–275

```
272 Вызывает Redirects.Empty()
273 Записывает в Hash значение FBlake3Hash()
274 Записывает в bHashDirty значение false
```

<a id="sym-1246383"></a>

## FRedirectionSummary::FRedirectContainer::TryAppendHashInReadLock

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 277 · function

```
bool FRedirectionSummary::FRedirectContainer::TryAppendHashInReadLock(FBlake3 & Hasher) const
```

Границы Ctags · строки 277–285

```
279 Если (bHashDirty)
281   Возвращает false
283 Вызывает AppendHashWithoutDirtyCheck(Hasher)
284 Возвращает true
```

<a id="sym-1246384"></a>

## FRedirectionSummary::FRedirectContainer::AppendHashInWriteLock

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 287 · function

```
void FRedirectionSummary::FRedirectContainer::AppendHashInWriteLock(FBlake3 & Hasher)
```

Границы Ctags · строки 287–295

```
289 Если (bHashDirty)
291   Вызывает CalculateHash()
292   Записывает в bHashDirty значение false
294 Вызывает AppendHashWithoutDirtyCheck(Hasher)
```

<a id="sym-1246385"></a>

## FRedirectionSummary::FRedirectContainer::DebugPrint

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 297 · function

```
void FRedirectionSummary::FRedirectContainer::DebugPrint() const
```

Границы Ctags · строки 297–304

```
299 Перебор — for (const TPair<FCoreRedirect, bool>& Pair : Redirects)
301   Объявляет — const FCoreRedirect& Redirect = Pair.Key;
302   Вызывает UE_LOGF(LogCoreRedirects, Display, "%ls->%ls (%d)", *Redirect.OldName.ToString(), *Redirect.NewName.ToString(), EnumToUnderlyingType(Redirect.RedirectFlags))
```

<a id="sym-1246386"></a>

## FRedirectionSummary::FRedirectContainer::CalculateHash

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 306 · function

```
void FRedirectionSummary::FRedirectContainer::CalculateHash()
```

Границы Ctags · строки 306–319

```
310 Вызывает Redirects.KeyStableSort(TLess<>())
312 Объявляет — FBlake3 Hasher;
313 Перебор — for (const TPair<FCoreRedirect,bool>& Pair: Redirects)
315   Объявляет — const FCoreRedirect& Redirect = Pair.Key;
316   Вызывает Redirect.AppendHash(Hasher)
318 Записывает в Hash значение Hasher.Finalize()
```

<a id="sym-1246387"></a>

## FRedirectionSummary::FRedirectContainer::AppendHashWithoutDirtyCheck

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 321 · function

```
void FRedirectionSummary::FRedirectContainer::AppendHashWithoutDirtyCheck(FBlake3 & Hasher) const
```

Границы Ctags · строки 321–324

```
323 Вызывает Hasher.Update(&Hash.GetBytes(), sizeof(Hash.GetBytes()))
```

<a id="sym-1246388"></a>

## FRedirectionSummary::GetAffectedPackages

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 326 · function

```
TArray<FName,TInlineAllocator<2>> FRedirectionSummary::GetAffectedPackages(const FCoreRedirect & Redirect)
```

AST · строки 326–343

```
333 Объявляет — TArray<FName, TInlineAllocator<2>> Result;
334 Если (!Redirect.OldName.PackageName.IsNone())
336   Вызывает Result.Add(Redirect.OldName.PackageName)
338 Если (!Redirect.NewName.PackageName.IsNone() && Redirect.NewName.PackageName != Redirect.OldName.PackageName)
340   Вызывает Result.Add(Redirect.NewName.PackageName)
342 Возвращает Result
```

<a id="sym-1246389"></a>

## FRedirectionSummary::FCompareRedirect::operator ()

Source/Runtime/CoreUObject/Private/UObject/RedirectionSummary.cpp, строка 345 · function

```
bool FRedirectionSummary::FCompareRedirect::operator ()(const FCoreRedirect & A,const FCoreRedirect & B)
```

Границы Ctags · строки 345–348

```
347 Возвращает A.Compare(B) < 0
```

<a id="sym-1246390"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogReferenceChain,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1246391"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::FPolicyUObjectHeap

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 39 · function

```
UE::ReferenceChainSearch::FPolicyUObjectHeap::FPolicyUObjectHeap(TMap<const UObject *,FGCObjectInfo * > & InObjectToInfoMap,TMap<FGCObjectInfo *,FReferenceChainSearch::FGraphNode * > & InAllNodes,EReferenceChainSearchMode Mode)
```

AST · строки 39–47

```
43 Инициализирует — : ObjectToInfoMap(InObjectToInfoMap) , AllNodes(InAllNodes)
46 Записывает в bGCOnly значение !!(Mode & EReferenceChainSearchMode::GCOnly)
```

<a id="sym-1246392"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::GetGCObjectReferencerVertex

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 49 · function

```
FVertex UE::ReferenceChainSearch::FPolicyUObjectHeap::GetGCObjectReferencerVertex() const
```

AST · строки 49–52

```
51 Возвращает FGCObject::GGCObjectReferencer ? ObjectToVertex(FGCObject::GGCObjectReferencer) : UE::Graph::InvalidVertex
```

<a id="sym-1246393"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::GetFirstVertexIndex

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 53 · function

```
int32 UE::ReferenceChainSearch::FPolicyUObjectHeap::GetFirstVertexIndex() const
```

AST · строки 53–56

```
55 Возвращает bGCOnly ? GUObjectArray.GetFirstGCIndex() : 0
```

<a id="sym-1246394"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::GetNumVertices

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 57 · function

```
int32 UE::ReferenceChainSearch::FPolicyUObjectHeap::GetNumVertices() const
```

Возвращает результат GUObjectArray.GetObjectArrayNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GUObjectArray.GetObjectArrayNum()
```

<a id="sym-1246395"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::ObjectToVertex

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 61 · function

```
FVertex UE::ReferenceChainSearch::FPolicyUObjectHeap::ObjectToVertex(ConstObjectType Object) const
```

AST · строки 61–66

```
63 Объявляет — FVertex Vertex = GUObjectArray.ObjectToIndex(Object);
64 Вызывает UE_CLOGF(Vertex < 0 || Vertex >= GetNumVertices(), LogReferenceChain, Fatal, "Invalid object index in reference chain search %d", Vertex)
65 Возвращает Vertex
```

<a id="sym-1246396"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::VertexToObject

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 67 · function

```
ObjectType UE::ReferenceChainSearch::FPolicyUObjectHeap::VertexToObject(FVertex Vertex) const
```

AST · строки 67–70

```
69 Возвращает static_cast<UObject*>(GUObjectArray.IndexToObject(Vertex)->GetObject())
```

<a id="sym-1246397"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::IsIn

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 72 · function

```
bool UE::ReferenceChainSearch::FPolicyUObjectHeap::IsIn(ConstObjectType Outer,ConstObjectType PotentialInner) const
```

Возвращает результат PotentialInner->IsIn с аргументами Outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает PotentialInner->IsIn(Outer)
```

<a id="sym-1246398"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::IsIn

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 76 · function

```
bool UE::ReferenceChainSearch::FPolicyUObjectHeap::IsIn(FVertex Outer,FVertex PotentialInner) const
```

AST · строки 76–79

```
78 Возвращает VertexToObject(PotentialInner)->IsIn(VertexToObject(Outer))
```

<a id="sym-1246399"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::IsRoot

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 82 · function

```
PRAGMA_DISABLE_UNREACHABLE_CODE_WARNINGS bool UE::ReferenceChainSearch::FPolicyUObjectHeap::IsRoot(FVertex Vertex,EReferenceChainSearchMode SearchMode) const
```

AST · строки 82–89

```
84 Объявляет — const UObject* Object = VertexToObject(Vertex);
85 Возвращает Object->HasAnyInternalFlags(EInternalObjectFlags_RootFlags) || Object->GetRefCount() != 0 || (GARBAGE_COLLECTION_KEEPFLAGS != RF_NoFlags && Object->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS) && !(SearchMode & EReferenceChainSearchMode::FullChain))
```

<a id="sym-1246400"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::IsGarbage

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 92 · function

```
PRAGMA_RESTORE_UNREACHABLE_CODE_WARNINGS bool UE::ReferenceChainSearch::FPolicyUObjectHeap::IsGarbage(FVertex Vertex) const
```

AST · строки 92–95

```
94 Возвращает GUObjectArray.IndexToObject(Vertex)->HasAnyFlags(EInternalObjectFlags::Garbage)
```

<a id="sym-1246401"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::FindOrCreateObjectInfoAndGraphNode

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 97 · function

```
FGCObjectInfo * UE::ReferenceChainSearch::FPolicyUObjectHeap::FindOrCreateObjectInfoAndGraphNode(FVertex InVertex)
```

AST · строки 97–112

```
99 Объявляет — ObjectType Object = VertexToObject(InVertex);
100 Объявляет — FGCObjectInfo* Info = ObjectToInfoMap.FindRef(Object);
101 Если (!Info)
103   Записывает в Info значение FGCObjectInfo::FindOrAddInfoHelper(Object, ObjectToInfoMap)
105 Если (!AllNodes.Contains(Info))
107   Объявляет — FReferenceChainSearch::FGraphNode* Node = new FReferenceChainSearch::FGraphNode;
108   Записывает в Node->ObjectInfo значение Info
109   Вызывает AllNodes.Add(Info, Node)
111 Возвращает Info
```

<a id="sym-1246402"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::VertexToGraphNode

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 114 · function

```
FReferenceChainSearch::FGraphNode * UE::ReferenceChainSearch::FPolicyUObjectHeap::VertexToGraphNode(FVertex InVertex) const
```

AST · строки 114–119

```
116 Объявляет — ObjectType Object = VertexToObject(InVertex);
117 Объявляет — FGCObjectInfo* ObjectInfo = ObjectToInfoMap.FindChecked(Object);
118 Возвращает AllNodes.FindChecked(ObjectInfo)
```

<a id="sym-1246403"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::GatherReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 125 · prototype

```
void UE::ReferenceChainSearch::FPolicyUObjectHeap::GatherReferenceInfo(TMap<FVertex,TMap<FVertex,FReferenceChainSearch::FObjectReferenceInfo>> & InOutReferenceInfo)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246465)

Комментарий исходника

```
@param InOutReferenceInfo a map whose keys are vertices we want to find references FROM and whose valuesa re maps whose keys we want to
find references TO.
```

<a id="sym-1246404"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::FPolicyGCHistory

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 139 · function

```
UE::ReferenceChainSearch::FPolicyGCHistory::FPolicyGCHistory(const FGCSnapshot & InSnapshot,TMap<FGCObjectInfo *,FReferenceChainSearch::FGraphNode * > & InAllNodes)
```

AST · строки 139–150

```
140 Инициализирует — : Snapshot(InSnapshot) , AllNodes(InAllNodes)
143 Вызывает ObjectInfoToVertex.Reserve(Snapshot.ObjectToInfoMap.GetMaxIndex() + 1)
144 Цикл — for (auto It = Snapshot.ObjectToInfoMap.CreateConstIterator(); It; ++It)
146   Объявляет — int32 Index = It.GetId().AsInteger();
147   Вызывает ObjectInfoToVertex.Add(It.Value(), Index)
148   Записывает в NumVertexIndices значение FMath::Max(Index + 1, NumVertexIndices)
```

<a id="sym-1246405"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::GetGCObjectReferencerVertex

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 152 · function

```
FVertex UE::ReferenceChainSearch::FPolicyGCHistory::GetGCObjectReferencerVertex() const
```

AST · строки 152–162

```
154 Если (FGCObject::GGCObjectReferencer)
156   Если (FGCObjectInfo* Info = Snapshot.ObjectToInfoMap.FindRef(FGCObject::GGCObjectReferencer))
158     Возвращает ObjectToVertex(Info)
161 Возвращает UE::Graph::InvalidVertex
```

<a id="sym-1246406"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::GetFirstVertexIndex

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 164 · function

```
int32 UE::ReferenceChainSearch::FPolicyGCHistory::GetFirstVertexIndex() const
```

AST · строки 164–167

```
166 Возвращает 0
```

<a id="sym-1246407"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::GetNumVertices

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 168 · function

```
int32 UE::ReferenceChainSearch::FPolicyGCHistory::GetNumVertices() const
```

AST · строки 168–171

```
170 Возвращает Snapshot.ObjectToInfoMap.GetMaxIndex() + 1
```

<a id="sym-1246408"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::ObjectToVertex

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 173 · function

```
FVertex UE::ReferenceChainSearch::FPolicyGCHistory::ObjectToVertex(ObjectType Object) const
```

AST · строки 173–178

```
175 Объявляет — const FVertex* Vertex = ObjectInfoToVertex.Find(Object);
176 Вызывает UE_CLOGF(!Vertex || *Vertex < 0 || *Vertex >= GetNumVertices(), LogReferenceChain, Fatal, "Invalid object index in reference chain search %d", Vertex ? *Vertex : -1)
177 Возвращает *Vertex
```

<a id="sym-1246409"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::VertexToObject

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 180 · function

```
ObjectType UE::ReferenceChainSearch::FPolicyGCHistory::VertexToObject(FVertex Vertex) const
```

AST · строки 180–183

```
182 Возвращает Snapshot.ObjectToInfoMap.Get(FSetElementId::FromInteger(Vertex)).Value
```

<a id="sym-1246410"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::IsIn

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 185 · function

```
bool UE::ReferenceChainSearch::FPolicyGCHistory::IsIn(FGCObjectInfo * Outer,FGCObjectInfo * PotentialInner) const
```

Возвращает результат PotentialInner->IsIn с аргументами Outer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает PotentialInner->IsIn(Outer)
```

<a id="sym-1246411"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::IsIn

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 189 · function

```
bool UE::ReferenceChainSearch::FPolicyGCHistory::IsIn(FVertex Outer,FVertex PotentialInner) const
```

AST · строки 189–192

```
191 Возвращает VertexToObject(PotentialInner)->IsIn(VertexToObject(Outer))
```

<a id="sym-1246412"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::IsRoot

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 195 · function

```
PRAGMA_DISABLE_UNREACHABLE_CODE_WARNINGS bool UE::ReferenceChainSearch::FPolicyGCHistory::IsRoot(FVertex Vertex,EReferenceChainSearchMode SearchMode) const
```

AST · строки 195–202

```
197 Объявляет — ObjectType Object = VertexToObject(Vertex);
198 Возвращает Object->HasAnyInternalFlags(EInternalObjectFlags_RootFlags) || Object->GetRefCount() != 0 || (GARBAGE_COLLECTION_KEEPFLAGS != RF_NoFlags && Object->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS) && !(SearchMode & EReferenceChainSearchMode::FullChain))
```

<a id="sym-1246413"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::IsGarbage

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 205 · function

```
PRAGMA_RESTORE_UNREACHABLE_CODE_WARNINGS bool UE::ReferenceChainSearch::FPolicyGCHistory::IsGarbage(FVertex Vertex) const
```

AST · строки 205–208

```
207 Возвращает VertexToObject(Vertex)->IsGarbage()
```

<a id="sym-1246414"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::FindOrCreateObjectInfoAndGraphNode

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 210 · function

```
FGCObjectInfo * UE::ReferenceChainSearch::FPolicyGCHistory::FindOrCreateObjectInfoAndGraphNode(FVertex InVertex)
```

AST · строки 210–220

```
212 Объявляет — FGCObjectInfo* Info = VertexToObject(InVertex);
213 Если (!AllNodes.Contains(Info))
215   Объявляет — FReferenceChainSearch::FGraphNode* Node = new FReferenceChainSearch::FGraphNode;
216   Записывает в Node->ObjectInfo значение Info
217   Вызывает AllNodes.Add(Info, Node)
219 Возвращает Info
```

<a id="sym-1246415"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::VertexToGraphNode

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 222 · function

```
FReferenceChainSearch::FGraphNode * UE::ReferenceChainSearch::FPolicyGCHistory::VertexToGraphNode(FVertex InVertex) const
```

AST · строки 222–226

```
224 Объявляет — ObjectType Object = VertexToObject(InVertex);
225 Возвращает AllNodes.FindChecked(Object)
```

<a id="sym-1246416"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::GatherReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 232 · prototype

```
void UE::ReferenceChainSearch::FPolicyGCHistory::GatherReferenceInfo(TMap<FVertex,TMap<FVertex,FReferenceChainSearch::FObjectReferenceInfo>> & InOutReferenceInfo)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246466)

Комментарий исходника

```
@param InOutReferenceInfo a map whose keys are vertices we want to find references FROM and whose valuesa re maps whose keys we want to
find references TO.
```

<a id="sym-1246417"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::BeginTimingObject

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 247 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::BeginTimingObject(UObject * CurrentObject)
```

AST · строки 247–247

```
247 Пустое тело функции.
```

<a id="sym-1246418"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::UpdateDetailedStats

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 248 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::UpdateDetailedStats(UObject * CurrentObject)
```

AST · строки 248–248

```
248 Пустое тело функции.
```

<a id="sym-1246419"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::LogDetailedStatsSummary

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 249 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::LogDetailedStatsSummary()
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1246420"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 250 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::HandleTokenStreamObjectReference(UE::GC::FWorkerContext & Context,UObject * ReferencingObject,UObject * & Object,UE::GC::FMemberId MemberId,UE::GC::EOrigin Origin,bool bAllowReferenceElimination)
```

AST · строки 250–271

```
257 Если (Object)
259   Записывает в ReferencingObject значение Context.GetReferencingObject()
260   Если (!ReferencingObject)
262     Записывает в ReferencingObject значение FGCObject::GGCObjectReferencer
264   Вызывает check(ReferencingObject)
266   Если (Object != ReferencingObject)
268     Вызывает This->HandleObjectReference(Context, ThreadIndex, Object, ReferencingObject, MemberId, Origin)
```

<a id="sym-1246421"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::IsTimeLimitExceeded

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 272 · function

```
bool UE::ReferenceChainSearch::TReferenceSearchBase::FProcessor::IsTimeLimitExceeded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 272–275

```
274 Возвращает false
```

<a id="sym-1246422"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::FCollector

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 286 · function

```
UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::FCollector(FProcessor & InProcessor,FGCArrayStruct & InContext)
```

AST · строки 286–288

```
287 Инициализирует — : Processor(InProcessor) , Context(InContext)
288 Пустое тело функции.
```

<a id="sym-1246423"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 290 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 290–298

```
292 Вызывает Processor.HandleTokenStreamObjectReference(Context, const_cast<UObject*>(ReferencingObject), Object, UE::GC::EMemberlessId::Collector, UE::GC::EOrigin::Other, false)
```

<a id="sym-1246424"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 299 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::HandleObjectReferences(UObject ** Objects,int32 Num,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

AST · строки 299–305

```
301 Перебор — for (UObject*& Object : MakeArrayView(Objects, Num))
303   Вызывает HandleObjectReference(Object, ReferencingObject, ReferencingProperty)
```

<a id="sym-1246425"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::NeedsPropertyReferencer

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 307 · function

```
bool UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::NeedsPropertyReferencer() const
```

AST · строки 307–310

```
309 Возвращает bNeedsPropertyReferencer
```

<a id="sym-1246426"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 311 · function

```
bool UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 311–314

```
313 Возвращает false
```

<a id="sym-1246427"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 315 · function

```
bool UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 315–318

```
317 Возвращает false
```

<a id="sym-1246428"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::MarkWeakObjectReferenceForClearing

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 319 · function

```
bool UE::ReferenceChainSearch::TReferenceSearchBase::FCollector::MarkWeakObjectReferenceForClearing(UObject ** WeakReference,UObject * ReferenceOwner)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 319–324

```
323 Возвращает true
```

<a id="sym-1246429"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FThreadData::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 337 · function

```
SIZE_T UE::ReferenceChainSearch::TReferenceSearchBase::FThreadData::GetAllocatedSize() const
```

AST · строки 337–340

```
339 Возвращает CurrentEdgeList.GetAllocatedSize() + GraphBuffer.GetAllocatedSize() + EdgeLists.GetAllocatedSize()
```

<a id="sym-1246430"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::FThreadData::FlushEdgeList

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 342 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::FThreadData::FlushEdgeList(const FPolicyUObjectHeap & InPolicy)
```

AST · строки 342–356

```
344 Если (PreviousReferencingObject && CurrentEdgeList.Num() > 0)
347   Объявляет — FVertex SourceVertex = InPolicy.ObjectToVertex(PreviousReferencingObject);
348   Объявляет — TArray<FVertex> EdgeList = CurrentEdgeList.Array();
349   Объявляет — const int64 BufferStartIndex = GraphBuffer.Num();
351   Объявляет — FVertex* StartAddress = nullptr;
352   Вызывает GraphBuffer.Append(EdgeList)
353   Записывает в EdgeLists[SourceVertex - StartVertex] значение TArrayView<FVertex>(StartAddress + BufferStartIndex, EdgeList.Num())
354   Вызывает CurrentEdgeList.Reset()
```

<a id="sym-1246431"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 361 · function

```
SIZE_T UE::ReferenceChainSearch::TReferenceSearchBase::GetAllocatedSize() const
```

AST · строки 361–369

```
363 Объявляет — SIZE_T Size = 0;
364 Перебор — for (const FThreadData& Thread : AllThreadData)
366   Обновляет Size операцией += с Thread.GetAllocatedSize()
368 Возвращает Size + AllThreadData.GetAllocatedSize()
```

<a id="sym-1246432"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::SetNumThreads

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 371 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::SetNumThreads(int32 InNumThreads,int32 NumberOfObjectsPerThread,int32 GlobalStartIndex,int32 MaxNumberOfObjects,int32 ObjectReferencerIndex)
```

AST · строки 371–392

```
373 Вызывает AllThreadData.Reset()
374 Вызывает AllThreadData.AddDefaulted(InNumThreads)
375 Цикл — for (int32 i = 0; i < InNumThreads; ++i)
377   Объявляет — FThreadData& Thread = AllThreadData[i];
378   Записывает в Thread.StartVertex значение GlobalStartIndex + i * NumberOfObjectsPerThread
379   Объявляет — const int32 NumObjects = (i < (InNumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (InNumThreads - 1) * NumberOfObjectsPerThread);
381   Вызывает Thread.EdgeLists.Reserve(NumObjects)
382   Вызывает Thread.EdgeLists.SetNumZeroed(NumObjects)
385 Если (ObjectReferencerIndex != INDEX_NONE)
387   Объявляет — FThreadData& ObjectReferencerThreadData = AllThreadData.AddDefaulted_GetRef();
388   Записывает в ObjectReferencerThreadData.StartVertex значение ObjectReferencerIndex
389   Вызывает ObjectReferencerThreadData.EdgeLists.Reserve(1)
390   Вызывает ObjectReferencerThreadData.EdgeLists.SetNumZeroed(1)
```

<a id="sym-1246433"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::CollectAllReferences

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 394 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::CollectAllReferences(bool bGCOnly)
```

AST · строки 394–481

```
396 Объявляет — constexpr bool bParallel = Derived::bParallel;
397 Объявляет — Derived* This = static_cast<Derived*>(this);
398 Объявляет — const int32 GlobalStartObjectIndex = bGCOnly ? GUObjectArray.GetFirstGCIndex() : 0;
399 Объявляет — int32 ObjectReferencerVertex = bGCOnly && FGCObject::GGCObjectReferencer ? Policy.ObjectToVertex(FGCObject::GGCObjectReferencer) : INDEX_NONE;
400 Если (ObjectReferencerVertex >= GlobalStartObjectIndex)
402   Записывает в ObjectReferencerVertex значение INDEX_NONE
405 Объявляет — const int32 MaxNumberOfObjects = GUObjectArray.GetObjectArrayNum() - GlobalStartObjectIndex;
407 Если (bParallel)
409   Объявляет — const int32 NumThreads = GetNumCollectReferenceWorkers();
410   Объявляет — const int32 NumberOfObjectsPerThread = (MaxNumberOfObjects / NumThreads) + 1;
412   Вызывает SetNumThreads(NumThreads, NumberOfObjectsPerThread, GlobalStartObjectIndex, MaxNumberOfObjects, ObjectReferencerVertex)
414   Вызывает ParallelFor(NumThreads, [this, bGCOnly, This, GlobalStartObjectIndex, MaxNumberOfObjects, NumThreads, NumberOfObjectsPerThread](int32 ThreadIndex) { FProcessor Processor{ ThreadIndex, This }; TArray<UObject*> ObjectsToSerialize; ObjectsToSerialize.Reserve(NumberOfObjectsPerThread); const int32 FirstObjectIndex = GlobalStartObjectIndex + ThreadIndex * NumberOfObjectsPerThread; const int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1) * NumberOfObjectsPerThread); // First cache all potential referencers for (int32 ObjectIndex = 0; ObjectIndex < NumObjects; ++ObjectIndex) { FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex]; UObject* Object = static_cast<UObject*>(ObjectItem.GetObject()); if (Object && !ObjectItem.IsUnreachable() && !This->ShouldSkipReferencer(ThreadIndex, Object)) { ObjectsToSerialize.Add(Object); } } UE::GC::FWorkerContext Context; Context.SetInitialObjectsUnpadded(ObjectsToSerialize); CollectReferences<FCollector<>>(Processor, Context); })
442 Иначе
444   Вызывает SetNumThreads(1, MaxNumberOfObjects, GlobalStartObjectIndex, MaxNumberOfObjects, ObjectReferencerVertex)
445   Объявляет — FProcessor Processor{ 0, This };
446   Объявляет — TArray<UObject*> ObjectsToProcess;
447   Цикл — for (FRawObjectIterator It; It; ++It)
449     Объявляет — FUObjectItem* ObjItem = *It;
450     Объявляет — UObject* Object = static_cast<UObject*>(ObjItem->GetObject());
458     Если (This->ShouldSkipReferencer(0, Object))
460       Переходит к следующей итерации — continue;
464     Объявляет — UE::GC::FWorkerContext Context;
465     Записывает в ObjectsToProcess значение { Object }
466     Вызывает Context.SetInitialObjectsUnpadded(ObjectsToProcess)
467     Вызывает CollectReferences<FCollector<>>(Processor, Context)
471 Если (ObjectReferencerVertex != INDEX_NONE)
473   Объявляет — FProcessor Processor{ AllThreadData.Num() - 1, This };
474   Объявляет — TArray<UObject*> ObjectsToProcess;
476   Объявляет — UE::GC::FWorkerContext Context;
477   Записывает в ObjectsToProcess значение { FGCObject::GGCObjectReferencer }
478   Вызывает Context.SetInitialObjectsUnpadded(ObjectsToProcess)
479   Вызывает CollectReferences<FCollector<>>(Processor, Context)
```

<a id="sym-1246434"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::CollectAllReferences::__anondfb701ba0102

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 415 · function

```
UE::ReferenceChainSearch::TReferenceSearchBase::CollectAllReferences::__anondfb701ba0102(int32 ThreadIndex)
```

Лямбда AST · строки 415–440

```
415 Захват лямбды — [this, bGCOnly, This, GlobalStartObjectIndex, MaxNumberOfObjects, NumThreads, NumberOfObjectsPerThread]
416 Объявляет — FProcessor Processor{ ThreadIndex, This };
417 Объявляет — TArray<UObject*> ObjectsToSerialize;
419 Вызывает ObjectsToSerialize.Reserve(NumberOfObjectsPerThread)
421 Объявляет — const int32 FirstObjectIndex = GlobalStartObjectIndex + ThreadIndex * NumberOfObjectsPerThread;
422 Объявляет — const int32 NumObjects = (ThreadIndex < (NumThreads - 1)) ? NumberOfObjectsPerThread : (MaxNumberOfObjects - (NumThreads - 1) * NumberOfObjectsPerThread);
427 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < NumObjects; ++ObjectIndex)
429   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[FirstObjectIndex + ObjectIndex];
430   Объявляет — UObject* Object = static_cast<UObject*>(ObjectItem.GetObject());
431   Если (Object && !ObjectItem.IsUnreachable() && !This->ShouldSkipReferencer(ThreadIndex, Object))
433     Вызывает ObjectsToSerialize.Add(Object)
437 Объявляет — UE::GC::FWorkerContext Context;
438 Вызывает Context.SetInitialObjectsUnpadded(ObjectsToSerialize)
439 Вызывает CollectReferences<FCollector<>>(Processor, Context)
```

<a id="sym-1246435"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::CollectReferencesFromObject

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 483 · function

```
void UE::ReferenceChainSearch::TReferenceSearchBase::CollectReferencesFromObject(UObject * FromObject)
```

AST · строки 483–493

```
485 Объявляет — Derived* This = static_cast<Derived*>(this);
486 Объявляет — FProcessor Processor{ 0, This };
488 Объявляет — UE::GC::FWorkerContext Context;
489 Объявляет — TArray<UObject*> ObjectsToProcess;
490 Записывает в ObjectsToProcess значение { FromObject }
491 Вызывает Context.SetInitialObjectsUnpadded(ObjectsToProcess)
492 Вызывает CollectReferences<FCollector<true /* detailed property info */>>(Processor, Context)
```

<a id="sym-1246436"></a>

## UE::ReferenceChainSearch::TReferenceSearchBase::TReferenceSearchBase

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 495 · function

```
UE::ReferenceChainSearch::TReferenceSearchBase::TReferenceSearchBase(FPolicyUObjectHeap & InPolicy)
```

AST · строки 495–496

```
496 Инициализирует — : Policy(InPolicy)
496 Пустое тело функции.
```

<a id="sym-1246437"></a>

## UE::ReferenceChainSearch::FDirectReferenceSearch::FDirectReferenceSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 504 · function

```
UE::ReferenceChainSearch::FDirectReferenceSearch::FDirectReferenceSearch(FPolicyUObjectHeap & InPolicy)
```

AST · строки 504–505

```
505 Инициализирует — : Super(InPolicy)
505 Пустое тело функции.
```

<a id="sym-1246438"></a>

## UE::ReferenceChainSearch::FDirectReferenceSearch::ShouldSkipReferencer

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 507 · function

```
bool UE::ReferenceChainSearch::FDirectReferenceSearch::ShouldSkipReferencer(int32 ThreadIndex,UObject * Object)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 507–510

```
509 Возвращает false
```

<a id="sym-1246439"></a>

## UE::ReferenceChainSearch::FDirectReferenceSearch::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 512 · function

```
void UE::ReferenceChainSearch::FDirectReferenceSearch::HandleObjectReference(UE::GC::FWorkerContext & Context,int32 ThreadIndex,UObject * Object,UObject * ReferencingObject,UE::GC::FTokenId TokenIndex,UE::GC::EOrigin TokenType)
```

AST · строки 512–524

```
516 Объявляет — FThreadData& ThreadData = AllThreadData[ThreadIndex];
517 Если (ThreadData.PreviousReferencingObject != ReferencingObject)
519   Вызывает ThreadData.FlushEdgeList(Policy)
522 Записывает в ThreadData.PreviousReferencingObject значение ReferencingObject
523 Вызывает ThreadData.CurrentEdgeList.Add(Policy.ObjectToVertex(Object))
```

<a id="sym-1246440"></a>

## UE::ReferenceChainSearch::FDirectReferenceSearch::MergeGraph

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 527 · function

```
void UE::ReferenceChainSearch::FDirectReferenceSearch::MergeGraph(TArray<TConstArrayView<FVertex>> & OutMergedEdgeLists)
```

AST · строки 527–542

```
529 Объявляет — FVertex* OldBase = nullptr;
530 Перебор — for (FThreadData& Thread : AllThreadData)
532   Вызывает Thread.FlushEdgeList(Policy)
533   Объявляет — FVertex* EdgeListBase = Thread.GraphBuffer.GetData();
534   Цикл — for (int32 i = 0; i < Thread.EdgeLists.Num(); ++i)
536     Объявляет — TConstArrayView<FVertex> TempEdgeList = Thread.EdgeLists[i];
537     Объявляет — FVertex SourceVertex = Thread.StartVertex + i;
538     Объявляет — TConstArrayView<FVertex> EdgeList{ TempEdgeList.GetData() - OldBase + EdgeListBase, TempEdgeList.Num() };
539     Записывает в OutMergedEdgeLists[SourceVertex] значение EdgeList
```

<a id="sym-1246441"></a>

## UE::ReferenceChainSearch::FMinimalReferenceSearch::FMinimalReferenceSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 552 · function

```
UE::ReferenceChainSearch::FMinimalReferenceSearch::FMinimalReferenceSearch(FPolicyUObjectHeap & InPolicy)
```

AST · строки 552–553

```
553 Инициализирует — : Super(InPolicy)
553 Пустое тело функции.
```

<a id="sym-1246442"></a>

## UE::ReferenceChainSearch::FMinimalReferenceSearch::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 555 · function

```
SIZE_T UE::ReferenceChainSearch::FMinimalReferenceSearch::GetAllocatedSize() const
```

AST · строки 555–558

```
557 Возвращает TargetObjects.GetAllocatedSize() + FoundTargets.GetAllocatedSize() + Super::GetAllocatedSize()
```

<a id="sym-1246443"></a>

## UE::ReferenceChainSearch::FMinimalReferenceSearch::ShouldSkipReferencer

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 560 · function

```
bool UE::ReferenceChainSearch::FMinimalReferenceSearch::ShouldSkipReferencer(int32 ThreadIndex,UObject * Object)
```

AST · строки 560–576

```
563 Цикл — for (UObject* OuterObject = Object; OuterObject; OuterObject = OuterObject->GetOuter())
565   Если (TargetObjects.Contains(OuterObject) && Object->GetOuter() != nullptr)
567     Объявляет — FThreadData& ThreadData = AllThreadData[ThreadIndex];
569     Вызывает ThreadData.FlushEdgeList(Policy)
570     Записывает в ThreadData.PreviousReferencingObject значение Object
571     Вызывает ThreadData.CurrentEdgeList.Add(Policy.ObjectToVertex(Object->GetOuter()))
572     Возвращает true
575 Возвращает false
```

<a id="sym-1246444"></a>

## UE::ReferenceChainSearch::FMinimalReferenceSearch::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 578 · function

```
void UE::ReferenceChainSearch::FMinimalReferenceSearch::HandleObjectReference(UE::GC::FWorkerContext & Context,int32 ThreadIndex,UObject * Object,UObject * ReferencingObject,UE::GC::FTokenId TokenIndex,UE::GC::EOrigin TokenType)
```

AST · строки 578–617

```
586 Объявляет — FThreadData& ThreadData = AllThreadData[ThreadIndex];
587 Если (!TargetObjects.Contains(Object))
589   Объявляет — UObject* OuterObject = Object->GetOuter();
590   Цикл — for (; OuterObject; OuterObject = OuterObject->GetOuter())
592     Если (TargetObjects.Contains(OuterObject))
594       Выходит из ближайшего цикла или switch — break;
599   Если (!OuterObject)
601     Завершает вызов без значения
606 Если (ThreadData.PreviousReferencingObject != ReferencingObject)
608   Вызывает ThreadData.FlushEdgeList(Policy)
611 Записывает в ThreadData.PreviousReferencingObject значение ReferencingObject
612 Вызывает ThreadData.CurrentEdgeList.Add(Policy.ObjectToVertex(Object))
613 Если (TargetObjects.Contains(Object))
615   Вызывает FoundTargets.Add(Object)
```

<a id="sym-1246445"></a>

## UE::ReferenceChainSearch::FMinimalReferenceSearch::MergeGraph

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 621 · function

```
void UE::ReferenceChainSearch::FMinimalReferenceSearch::MergeGraph(TArray<TConstArrayView<FVertex>> & OutMergedEdgeLists)
```

AST · строки 621–651

```
623 Перебор — for (FThreadData& Thread : AllThreadData)
625   Вызывает Thread.FlushEdgeList(Policy)
628 Объявляет — TSet<FVertex> TargetVertices;
629 Перебор — for (const UObject* TargetObject : TargetObjects)
631   Вызывает TargetVertices.Add(Policy.ObjectToVertex(TargetObject))
634 Объявляет — FVertex* OldBase = nullptr;
635 Перебор — for (FThreadData& Thread : AllThreadData)
637   Объявляет — FVertex* EdgeListBase = Thread.GraphBuffer.GetData();
638   Цикл — for (int32 i = 0; i < Thread.EdgeLists.Num(); ++i)
640     Объявляет — TArrayView<FVertex> EdgeList{ Thread.EdgeLists[i].GetData() - OldBase + EdgeListBase, Thread.EdgeLists[i].Num() };
641     Объявляет — int32 NumDirectRefs = Algo::RemoveIf(EdgeList, [&](FVertex Vertex) { return !TargetVertices.Contains(Vertex); });
642     Если (NumDirectRefs != 0)
644       Записывает в EdgeList значение EdgeList.Slice(0, NumDirectRefs)
647     Объявляет — FVertex SourceVertex = Thread.StartVertex + i;
648     Записывает в OutMergedEdgeLists[SourceVertex] значение EdgeList
```

<a id="sym-1246446"></a>

## UE::ReferenceChainSearch::FMinimalReferenceSearch::MergeGraph::__anondfb701ba0202

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 641 · function

```
UE::ReferenceChainSearch::FMinimalReferenceSearch::MergeGraph::__anondfb701ba0202(FVertex Vertex)
```

Лямбда AST · строки 641–641

```
641 Захват лямбды — [&]
641 Возвращает !TargetVertices.Contains(Vertex)
```

<a id="sym-1246447"></a>

## UE::ReferenceChainSearch::PerformInitialGatherFromLiveUObjectHeap

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 659 · function

```
void UE::ReferenceChainSearch::PerformInitialGatherFromLiveUObjectHeap(FPolicyUObjectHeap Policy,TConstArrayView<const UObject * > ObjectsToFindReferencesTo,EReferenceChainSearchMode Mode,UE::Graph::FGraph & OutGraph)
```

AST · строки 659–708

```
664 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::ReferenceChainSearch::PerformInitialGatherFromLiveUObjectHeap)
667 Объявляет — const bool bMinimal = !!(Mode & EReferenceChainSearchMode::Minimal);
668 Объявляет — const bool bGCOnly = !!(Mode & EReferenceChainSearchMode::GCOnly);
669 Объявляет — const bool bDirectOnly = !!(Mode & EReferenceChainSearchMode::Direct);
671 Если (bMinimal)
673   Объявляет — FMinimalReferenceSearch Search(Policy);
674   Перебор — for (const UObject* Object : ObjectsToFindReferencesTo)
676     Вызывает Search.TargetObjects.Add(Object)
679   Вызывает Search.CollectAllReferences(bGCOnly)
680   Объявляет — TArray<TConstArrayView<FVertex>> MergedEdgeLists;
681   Вызывает MergedEdgeLists.Reserve(Policy.GetNumVertices())
682   Если (bGCOnly)
684     Вызывает MergedEdgeLists.AddZeroed(Policy.GetFirstVertexIndex())
686   Вызывает MergedEdgeLists.SetNumUninitialized(Policy.GetNumVertices())
687   Вызывает Search.MergeGraph(MergedEdgeLists)
689   Записывает в OutGraph значение UE::Graph::ConstructTransposeGraph(MergedEdgeLists)
690   Вызывает UE_LOGF(LogReferenceChain, Display, "InitialGather memory usage: %.2f", static_cast<double>(OutGraph.GetAllocatedSize() + Search.GetAllocatedSize()) / 1024.0 / 1024.0)
692 Иначе
694   Объявляет — FDirectReferenceSearch Search(Policy);
695   Вызывает Search.CollectAllReferences(bGCOnly)
696   Объявляет — TArray<TConstArrayView<FVertex>> MergedEdgeLists;
697   Вызывает MergedEdgeLists.Reserve(Policy.GetNumVertices())
698   Если (bGCOnly)
700     Вызывает MergedEdgeLists.AddZeroed(Policy.GetFirstVertexIndex())
702   Вызывает MergedEdgeLists.SetNumUninitialized(Policy.GetNumVertices())
703   Вызывает Search.MergeGraph(MergedEdgeLists)
705   Записывает в OutGraph значение UE::Graph::ConstructTransposeGraph(MergedEdgeLists)
706   Вызывает UE_LOGF(LogReferenceChain, Display, "InitialGather memory usage: %.2f", static_cast<double>(OutGraph.GetAllocatedSize() + Search.GetAllocatedSize()) / 1024.0 / 1024.0)
```

<a id="sym-1246448"></a>

## UE::ReferenceChainSearch::PerformInitialGatherFromGCHistory

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 711 · function

```
void UE::ReferenceChainSearch::PerformInitialGatherFromGCHistory(const FPolicyGCHistory & Policy,FGraph & OutGraph)
```

AST · строки 711–750

```
713 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::ReferenceChainSearch::PerformInitialGatherFromGCHistory)
714 Объявляет — int64 TotalEdges = 0;
715 Перебор — for (const TPair<FReferenceToken, TArray<FGCDirectReference>*>& Pair : Policy.Snapshot.DirectReferences)
717   Если (Pair.Key.IsGCObjectInfo())
719     Объявляет — FVertex FromVertex = Policy.ObjectToVertex(Pair.Key.AsGCObjectInfo());
720     Обновляет TotalEdges операцией += с Pair.Value->Num()
724 Объявляет — FGraph TempGraph;
725 Вызывает TempGraph.Buffer.Reserve(TotalEdges)
726 Вызывает TempGraph.EdgeLists.Reserve(Policy.GetNumVertices())
727 Вызывает TempGraph.EdgeLists.SetNumZeroed(Policy.GetNumVertices())
729 Перебор — for (const TPair<FReferenceToken, TArray<FGCDirectReference>*>& Pair : Policy.Snapshot.DirectReferences)
731   Если (Pair.Key.IsGCObjectInfo())
733     Объявляет — int64 StartOffset = TempGraph.Buffer.Num();
734     Объявляет — FVertex FromVertex = Policy.ObjectToVertex(Pair.Key.AsGCObjectInfo());
735     Перебор — for (FGCDirectReference& ReferenceInfo : *Pair.Value)
737       Если (ReferenceInfo.Reference.IsGCObjectInfo())
739         Объявляет — FVertex ToVertex = Policy.ObjectToVertex(ReferenceInfo.Reference.AsGCObjectInfo());
740         Вызывает check(TempGraph.EdgeLists.IsValidIndex(ToVertex))
741         Вызывает TempGraph.Buffer.Add(ToVertex)
744     Записывает в TempGraph.EdgeLists[FromVertex] значение TConstArrayView<int32>(TempGraph.Buffer.GetData() + StartOffset, static_cast<int32>(TempGraph.Buffer.Num() - StartOffset))
749 Записывает в OutGraph значение UE::Graph::ConstructTransposeGraph(TempGraph.EdgeLists)
```

<a id="sym-1246449"></a>

## UE::ReferenceChainSearch::BuildGraphPathRecursive

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 766 · function

```
int32 UE::ReferenceChainSearch::BuildGraphPathRecursive(PolicyType & Policy,const UE::Graph::FGraph & Graph,TMap<FVertex,int32> & VisitCounts,FVertex ThisVertex,TArray<FGraphPath> & ProducedPaths,int32 ChainDepth,const int32 VisitCounter,EReferenceChainSearchMode Mode,FVertex GCObjReferencerVertex)
```

AST · строки 766–830

```
776 Объявляет — int32 ProducedPathsCount = 0;
780 Если (ThisVertex == GCObjReferencerVertex)
782   Объявляет — FGraphPath& Path = ProducedPaths.AddDefaulted_GetRef();
783   Вызывает Path.Vertices.Reserve(ChainDepth)
784   Вызывает Path.Vertices.Add(ThisVertex)
785   Записывает в ProducedPathsCount значение 1
786   Возвращает ProducedPathsCount
789 Если (int32& ThisVertexVisitCount = VisitCounts.FindOrAdd(ThisVertex); ThisVertexVisitCount != VisitCounter)
791   Записывает в ThisVertexVisitCount значение VisitCounter
793   Объявляет — const bool bIsRoot = Policy.IsRoot(ThisVertex, Mode);
794   Если (bIsRoot)
796     Объявляет — FGraphPath& Path = ProducedPaths.AddDefaulted_GetRef();
797     Вызывает Path.Vertices.Reserve(ChainDepth)
798     Вызывает Path.Vertices.Add(ThisVertex)
799     Записывает в ProducedPathsCount значение 1
801   Иначе
803     Перебор — for (FVertex ReferencedByVertex : Graph.EdgeLists[ThisVertex])
806       Если (ReferencedByVertex == GCObjReferencerVertex || VisitCounts.FindOrAdd(ReferencedByVertex) != VisitCounter)
808         Объявляет — int32 OldCount = ProducedPaths.Num();
809         Объявляет — int32 NewCount = BuildGraphPathRecursive(Policy, Graph, VisitCounts, ReferencedByVertex, ProducedPaths, ChainDepth + 1, VisitCounter, Mode, GCObjReferencerVertex);
818         Цикл — for (int32 NewIndex = OldCount; NewIndex < (NewCount + OldCount); ++NewIndex)
820           Объявляет — FGraphPath& Path = ProducedPaths[NewIndex];
821           Вызывает Path.Vertices.Add(ThisVertex)
823         Обновляет ProducedPathsCount операцией += с NewCount
829 Возвращает ProducedPathsCount
```

<a id="sym-1246450"></a>

## UE::ReferenceChainSearch::RemoveDuplicateGarbageChains

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 833 · function

```
void UE::ReferenceChainSearch::RemoveDuplicateGarbageChains(PolicyType & Policy,TArray<FGraphPath> & InOutGraphPaths,FVertex GCObjectReferencerVertex)
```

AST · строки 833–883

```
835 Операция — typedef TPair<FVertex, FVertex> FGarbageChainKey;
836 Объявляет — TMap<FGarbageChainKey, FGraphPath*> GarbageChains;
837 Объявляет — TArray<FGraphPath*> NoGarbageChains;
839 Перебор — for (FGraphPath& Path : InOutGraphPaths)
841   Объявляет — const int32 GarbageIndex = Path.Vertices.FindLastByPredicate([&Policy](FVertex Vertex) { return Policy.IsGarbage(Vertex); });
842   Если (GarbageIndex == INDEX_NONE)
844     Вызывает NoGarbageChains.Add(&Path)
845     Переходит к следующей итерации — continue;
848   Объявляет — FVertex Garbage = Path.Vertices[GarbageIndex];
849   Объявляет — FVertex RootReferencer = Path.Vertices.Last();
850   Если (RootReferencer == GCObjectReferencerVertex && Path.Vertices.Num() > 2)
852     Записывает в RootReferencer значение Path.Vertices[Path.Vertices.Num() - 2]
855   Объявляет — FGarbageChainKey Key(Garbage, RootReferencer);
856   Если (FGraphPath* Existing = GarbageChains.FindRef(Key))
858     Объявляет — int32 ExistingLen = Existing->Vertices.Num() - Existing->Vertices.Find(Garbage);
859     Объявляет — int32 NewLen = Path.Vertices.Num() - Path.Vertices.Find(Garbage);
860     Если (NewLen < ExistingLen)
862       Вызывает GarbageChains.FindOrAdd(Key, &Path)
865   Иначе
867     Вызывает GarbageChains.Add(Key, &Path)
872 Объявляет — TArray<FGraphPath> OutPaths;
873 Вызывает OutPaths.Reserve(GarbageChains.Num() + NoGarbageChains.Num())
874 Перебор — for (const TPair<FGarbageChainKey, FGraphPath*>& Pair : GarbageChains)
876   Вызывает OutPaths.Emplace(MoveTemp(*Pair.Value))
878 Перебор — for (FGraphPath* Path : NoGarbageChains)
880   Вызывает OutPaths.Emplace(MoveTemp(*Path))
882 Записывает в InOutGraphPaths значение MoveTemp(OutPaths)
```

<a id="sym-1246451"></a>

## UE::ReferenceChainSearch::RemoveDuplicateGarbageChains::__anondfb701ba0302

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 841 · function

```
UE::ReferenceChainSearch::RemoveDuplicateGarbageChains::__anondfb701ba0302(FVertex Vertex)
```

Лямбда AST · строки 841–841

```
841 Захват лямбды — [&Policy]
841 Возвращает Policy.IsGarbage(Vertex)
```

<a id="sym-1246452"></a>

## UE::ReferenceChainSearch::RemoveChainsWithDuplicatedRoots

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 885 · function

```
void UE::ReferenceChainSearch::RemoveChainsWithDuplicatedRoots(TArray<FGraphPath> & InOutPaths,FVertex GCObjectReferencerVertex)
```

AST · строки 885–902

```
887 Объявляет — const auto Predicate = [GCObjectReferencerVertex](const FVertex& V) { return V != GCObjectReferencerVertex; };
889 Цикл — for (int32 FirstChainIndex = 0; FirstChainIndex < InOutPaths.Num(); ++FirstChainIndex)
891   Объявляет — const FGraphPath& FirstPath = InOutPaths[FirstChainIndex];
892   Объявляет — const FVertex RootNode = FirstPath.Vertices[FirstPath.Vertices.FindLastByPredicate(Predicate)];
893   Цикл — for (int32 SecondChainIndex = InOutPaths.Num() - 1; SecondChainIndex > FirstChainIndex; --SecondChainIndex)
895     Объявляет — const FGraphPath& SecondPath = InOutPaths[SecondChainIndex];
896     Если (SecondPath.Vertices[SecondPath.Vertices.FindLastByPredicate(Predicate)] == RootNode)
898       Вызывает InOutPaths.RemoveAt(SecondChainIndex)
```

<a id="sym-1246453"></a>

## UE::ReferenceChainSearch::RemoveChainsWithDuplicatedRoots::__anondfb701ba0402

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 887 · function

```
UE::ReferenceChainSearch::RemoveChainsWithDuplicatedRoots::__anondfb701ba0402(const FVertex& V)
```

Лямбда AST · строки 887–887

```
887 Захват лямбды — [GCObjectReferencerVertex]
887 Возвращает V != GCObjectReferencerVertex
```

<a id="sym-1246454"></a>

## UE::ReferenceChainSearch::RemoveDuplicatedChains

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 904 · function

```
void UE::ReferenceChainSearch::RemoveDuplicatedChains(TArray<FGraphPath> & InOutPaths,FVertex GCObjectReferencerVertex)
```

AST · строки 904–942

```
907 Операция — typedef TTuple<FVertex, FVertex, FVertex> FChainDedupKey;
908 Объявляет — TSparseMap<FChainDedupKey, FGraphPath*> UniqueChains;
910 Цикл — for (int32 ChainIndex = 0; ChainIndex < InOutPaths.Num(); ++ChainIndex)
912   Объявляет — FGraphPath& Path = InOutPaths[ChainIndex];
913   Объявляет — FVertex DirectReferencer = Path.Vertices[1];
916   Объявляет — FVertex RootReferencer = Path.Vertices.Last();
917   Если (RootReferencer == GCObjectReferencerVertex && Path.Vertices.Num() > 2)
919     Записывает в RootReferencer значение Path.Vertices[Path.Vertices.Num() - 2]
922   Объявляет — FChainDedupKey ChainRootAndReferencer(Path.Target, DirectReferencer, RootReferencer);
923   Если (FGraphPath* ExistingChain = UniqueChains.FindRef(ChainRootAndReferencer))
925     Если (ExistingChain->Vertices.Num() > Path.Vertices.Num())
927       Записывает в UniqueChains[ChainRootAndReferencer] значение &Path
930   Иначе
932     Вызывает UniqueChains.Add(ChainRootAndReferencer, &Path)
936 Объявляет — TArray<FGraphPath> OutPaths;
937 Перебор — for (const TPair<FChainDedupKey, FGraphPath*>& Pair : UniqueChains)
939   Вызывает OutPaths.Emplace(MoveTemp(*Pair.Value))
941 Записывает в InOutPaths значение MoveTemp(OutPaths)
```

<a id="sym-1246455"></a>

## UE::ReferenceChainSearch::PerformSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 950 · function

```
void UE::ReferenceChainSearch::PerformSearch(PolicyType & Policy,TConstArrayView<typename PolicyType::ObjectType> ObjectsToFindReferencesTo,const UE::Graph::FGraph & Graph,EReferenceChainSearchMode Mode,TArray<FGraphPath> & OutGraphPaths)
```

AST · строки 950–1061

```
956 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::ReferenceChainSearch::PerformSearch)
957 Объявляет — const bool bDirectOnly = !!(Mode & EReferenceChainSearchMode::Direct);
958 Объявляет — const bool bExternalOnly = !!(Mode & EReferenceChainSearchMode::ExternalOnly);
959 Объявляет — const bool bLongest = !!(Mode & EReferenceChainSearchMode::Longest);
960 Объявляет — const bool bShortest = !!(Mode & EReferenceChainSearchMode::Shortest);
961 Объявляет — const bool bShortestToGarbage = !!(Mode & EReferenceChainSearchMode::ShortestToGarbage);
963 Операция — using ObjectType = typename PolicyType::ObjectType;
964 Если (bDirectOnly)
966   Перебор — for (ObjectType TargetObject : ObjectsToFindReferencesTo)
968     Объявляет — FVertex TargetVertex = Policy.ObjectToVertex(TargetObject);
969     Объявляет — TConstArrayView<FVertex> InEdges = Graph.EdgeLists[TargetVertex];
970     Перебор — for (FVertex ReferencerVertex : InEdges)
972       Объявляет — ObjectType Referencer = Policy.VertexToObject(ReferencerVertex);
973       Если (!bExternalOnly || !Policy.IsIn(TargetObject, Referencer))
975         Объявляет — FGraphPath Path;
976         Записывает в Path.Target значение TargetVertex
977         Вызывает Path.Vertices.Add(TargetVertex)
978         Вызывает Path.Vertices.Add(ReferencerVertex)
979         Вызывает OutGraphPaths.Emplace(MoveTemp(Path))
984 Иначе
986   Объявляет — int32 VisitCounter = 0;
988   Объявляет — TMap<FVertex, int32> VisitCounts;
989   Объявляет — TArray<FGraphPath> TempChains;
990   Объявляет — FVertex GCObjReferencerVertex = Policy.GetGCObjectReferencerVertex();
991   Перебор — for (ObjectType TargetObject : ObjectsToFindReferencesTo)
993     Объявляет — const FVertex TargetVertex = Policy.ObjectToVertex(TargetObject);
994     Объявляет — TArray<FGraphPath> ThisTargetChains;
995     Перебор — for (FVertex ReferencedByVertex : Graph.EdgeLists[TargetVertex])
997       Записывает в VisitCounts.FindOrAdd(TargetVertex) значение ++VisitCounter
998       Вызывает TempChains.Reset()
999       Объявляет — const int32 MinChainDepth = 2;
1000       Вызывает BuildGraphPathRecursive(Policy, Graph, VisitCounts, ReferencedByVertex, TempChains, MinChainDepth, VisitCounter, Mode, GCObjReferencerVertex)
1009       Перебор — for (FGraphPath& Chain : TempChains)
1011         Записывает в Chain.Target значение TargetVertex
1012         Вызывает Chain.Vertices.Add(TargetVertex)
1013         Вызывает Algo::Reverse(Chain.Vertices)
1016       Если (bExternalOnly)
1018         Объявляет — auto IsExternal = [](const FGraphPath& Chain) { return false; };
1019         Вызывает TempChains.RemoveAllSwap([&IsExternal](const FGraphPath& Chain) { return !IsExternal(Chain); })
1022       Вызывает ThisTargetChains.Append(TempChains)
1025     Если (bLongest)
1027       Вызывает Algo::SortBy( ThisTargetChains, [](const FGraphPath& Chain) { return Chain.Vertices.Num(); }, TGreater<int32>{})
1032     Иначе
1034       Вызывает Algo::SortBy( ThisTargetChains, [](const FGraphPath& Chain) { return Chain.Vertices.Num(); }, TLess<int32>{})
1040     Если (bShortestToGarbage)
1042       Вызывает RemoveDuplicateGarbageChains(Policy, ThisTargetChains, GCObjReferencerVertex)
1044     Иначе
1044       Если (bShortest || bLongest)
1046         Вызывает RemoveChainsWithDuplicatedRoots(ThisTargetChains, GCObjReferencerVertex)
1049     Вызывает OutGraphPaths.Append(MoveTemp(ThisTargetChains))
1052   Если (!bLongest && !bShortest && !bShortestToGarbage)
1054     Вызывает RemoveDuplicatedChains(OutGraphPaths, GCObjReferencerVertex)
```

<a id="sym-1246456"></a>

## UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0502

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1018 · function

```
UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0502(const FGraphPath& Chain)
```

Лямбда AST · строки 1018–1018

```
1018 Захват лямбды — []
1018 Возвращает false
```

<a id="sym-1246457"></a>

## UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0602

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1019 · function

```
UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0602(const FGraphPath& Chain)
```

Лямбда AST · строки 1019–1019

```
1019 Захват лямбды — [&IsExternal]
1019 Возвращает !IsExternal(Chain)
```

<a id="sym-1246458"></a>

## UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0702

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1029 · function

```
UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0702(const FGraphPath& Chain)
```

Лямбда AST · строки 1029–1029

```
1029 Захват лямбды — []
1029 Возвращает Chain.Vertices.Num()
```

<a id="sym-1246459"></a>

## UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0802

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1030 · function

```
UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0802(const FGraphPath& Chain)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1246459)

<a id="sym-1246460"></a>

## UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0902

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1036 · function

```
UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0902(const FGraphPath& Chain)
```

Лямбда AST · строки 1036–1036

```
1036 Захват лямбды — []
1036 Возвращает Chain.Vertices.Num()
```

<a id="sym-1246461"></a>

## UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0a02

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1037 · function

```
UE::ReferenceChainSearch::PerformSearch::__anondfb701ba0a02(const FGraphPath& Chain)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1246461)

<a id="sym-1246462"></a>

## UE::ReferenceChainSearch::FReferenceInfoSearch::FReferenceInfoSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1070 · function

```
UE::ReferenceChainSearch::FReferenceInfoSearch::FReferenceInfoSearch(FPolicyUObjectHeap & InPolicy,const TMap<const UObject *,FGCObjectInfo * > & InObjectToInfoMap)
```

AST · строки 1070–1074

```
1071 Инициализирует — : Super(InPolicy) , ObjectToInfoMap(InObjectToInfoMap)
1073 Пустое тело функции.
```

<a id="sym-1246463"></a>

## UE::ReferenceChainSearch::FReferenceInfoSearch::Reset

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1076 · function

```
void UE::ReferenceChainSearch::FReferenceInfoSearch::Reset(TMap<FVertex,FReferenceChainSearch::FObjectReferenceInfo> * InReferenceInfoMap)
```

Выполняет присваивание ReferenceInfoMap из InReferenceInfoMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1076–1079

```
1078 Записывает в ReferenceInfoMap значение InReferenceInfoMap
```

<a id="sym-1246464"></a>

## UE::ReferenceChainSearch::FReferenceInfoSearch::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1081 · function

```
void UE::ReferenceChainSearch::FReferenceInfoSearch::HandleObjectReference(UE::GC::FWorkerContext & Context,int32 ThreadIndex,UObject * Object,UObject * ReferencingObject,UE::GC::FMemberId MemberId,UE::GC::EOrigin Origin)
```

AST · строки 1081–1134

```
1085 Если (!Object || Object == ReferencingObject)
1087   Завершает вызов без значения
1090 Если (!ReferencingObject)
1092   Записывает в ReferencingObject значение FGCObject::GGCObjectReferencer
1095 Объявляет — FReferenceChainSearch::FObjectReferenceInfo* RefInfo = ReferenceInfoMap->Find(Policy.ObjectToVertex(Object));
1096 Если (!RefInfo)
1098   Завершает вызов без значения
1100 Если (RefInfo->Object != nullptr)
1102   Завершает вызов без значения
1105 Объявляет — FGCObjectInfo* ObjectInfo = ObjectToInfoMap.FindRef(Object);
1106 Записывает в *RefInfo значение FReferenceChainSearch::FObjectReferenceInfo(ObjectInfo)
1107 Если (MemberId != UE::GC::EMemberlessId::Collector)
1109   Записывает в RefInfo->ReferencerName значение Context.SchemaStack->ToString()
1110   Записывает в RefInfo->Type значение FReferenceChainSearch::EReferenceType::Property
1112 Иначе
1114   Записывает в RefInfo->Type значение FReferenceChainSearch::EReferenceType::AddReferencedObjects
1115   Вызывает RefInfo->StackFrames.AddUninitialized(FReferenceChainSearch::FObjectReferenceInfo::MaxStackFrames)
1116   Объявляет — int32 NumStackFrames = FPlatformStackWalk::CaptureStackBackTrace(RefInfo->StackFrames.GetData(), RefInfo->StackFrames.Num());
1117   Вызывает RefInfo->StackFrames.SetNum(NumStackFrames)
1119   Если (FGCObject::GGCObjectReferencer && (!ReferencingObject || ReferencingObject == FGCObject::GGCObjectReferencer))
1121     Если (FGCObject::GGCObjectReferencer->GetReferencerName(Object, RefInfo->ReferencerName, true))
1124     Иначе
1124       Если (FGCObject* ReferencingFGCObject = FGCObject::GGCObjectReferencer->GetCurrentlySerializingObject())
1126         Записывает в RefInfo->ReferencerName значение ReferencingFGCObject->GetReferencerName()
1129   Иначе
1129     Если (ReferencingObject)
1131       Записывает в RefInfo->ReferencerName значение ReferencingObject->GetFullName()
```

<a id="sym-1246465"></a>

## UE::ReferenceChainSearch::FPolicyUObjectHeap::GatherReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1137 · function

```
void UE::ReferenceChainSearch::FPolicyUObjectHeap::GatherReferenceInfo(TMap<FVertex,TMap<FVertex,FReferenceChainSearch::FObjectReferenceInfo>> & InOutReferenceInfo)
```

AST · строки 1137–1147

```
1139 Объявляет — FReferenceInfoSearch Search(*this, ObjectToInfoMap);
1140 Перебор — for (TPair<FVertex, TMap<FVertex, FReferenceChainSearch::FObjectReferenceInfo>>& SourcePair : InOutReferenceInfo)
1142   Объявляет — FVertex SourceVertex = SourcePair.Key;
1143   Объявляет — UObject* Object = VertexToObject(SourceVertex);
1144   Вызывает Search.Reset(&SourcePair.Value)
1145   Вызывает Search.CollectReferencesFromObject(Object)
```

<a id="sym-1246466"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::GatherReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1150 · function

```
void UE::ReferenceChainSearch::FPolicyGCHistory::GatherReferenceInfo(TMap<FVertex,TMap<FVertex,FReferenceChainSearch::FObjectReferenceInfo>> & InOutReferenceInfo)
```

AST · строки 1150–1183

```
1152 Объявляет — FGCObjectInfo* GCObjReferencerInfo = Snapshot.ObjectToInfoMap.FindRef(FGCObject::GGCObjectReferencer);
1153 Объявляет — FVertex GCObjReferencerVertex = ObjectToVertex(GCObjReferencerInfo);
1154 Перебор — for (TPair<FVertex, TMap<FVertex, FReferenceChainSearch::FObjectReferenceInfo>>& SourcePair : InOutReferenceInfo)
1156   Объявляет — FVertex SourceVertex = SourcePair.Key;
1157   Объявляет — TArray<FGCDirectReference>* DirectReferences = Snapshot.DirectReferences.FindRef(FReferenceToken(VertexToObject(SourceVertex)));
1158   Если (DirectReferences)
1160     Перебор — for (TPair<FVertex, FReferenceChainSearch::FObjectReferenceInfo>& TargetPair : SourcePair.Value)
1162       Объявляет — FVertex TargetVertex = TargetPair.Key;
1163       Объявляет — FGCObjectInfo* TargetInfo = VertexToObject(TargetVertex);
1165       Объявляет — FGCDirectReference* RefInfo = DirectReferences->FindByPredicate( [TargetInfo](const FGCDirectReference& RefInfo) { return RefInfo.Reference == FReferenceToken(TargetInfo); });
1167       Если (RefInfo)
1169         Объявляет — FReferenceChainSearch::EReferenceType ReferenceType = FReferenceChainSearch::EReferenceType::Unknown;
1170         Если (SourceVertex == GCObjReferencerVertex || RefInfo->ReferencerName.IsNone())
1172           Записывает в ReferenceType значение FReferenceChainSearch::EReferenceType::AddReferencedObjects
1174         Иначе
1176           Записывает в ReferenceType значение FReferenceChainSearch::EReferenceType::Property
1178         Записывает в TargetPair.Value значение FReferenceChainSearch::FObjectReferenceInfo(TargetInfo, ReferenceType, RefInfo->ReferencerName.ToString())
```

<a id="sym-1246467"></a>

## UE::ReferenceChainSearch::FPolicyGCHistory::GatherReferenceInfo::__anondfb701ba0b02

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1166 · function

```
UE::ReferenceChainSearch::FPolicyGCHistory::GatherReferenceInfo::__anondfb701ba0b02(const FGCDirectReference& RefInfo)
```

Лямбда AST · строки 1166–1166

```
1166 Захват лямбды — [TargetInfo]
1166 Возвращает RefInfo.Reference == FReferenceToken(TargetInfo)
```

<a id="sym-1246468"></a>

## UE::ReferenceChainSearch::PopulateReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1187 · function

```
void UE::ReferenceChainSearch::PopulateReferenceInfo(PolicyType & Policy,const UE::Graph::FGraph & Graph,EReferenceChainSearchMode Mode,const TArray<FGraphPath> & GraphPaths,TArray<FReferenceChainSearch::FReferenceChain * > & OutReferenceChains)
```

AST · строки 1187–1265

```
1193 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::ReferenceChainSearch::PopulateReferenceInfo)
1195 Перебор — for (const FGraphPath& Path : GraphPaths)
1197   Перебор — for (FVertex Vertex : Path.Vertices)
1199     Вызывает Policy.FindOrCreateObjectInfoAndGraphNode(Vertex)
1204 Объявляет — TMap<FVertex, TMap<FVertex, FReferenceChainSearch::FObjectReferenceInfo>> ReferenceInfoMap;
1205 Перебор — for (const FGraphPath& Path : GraphPaths)
1208   Цикл — for (int32 i = Path.Vertices.Num() - 1; i > 0; --i)
1210     Объявляет — FVertex From = Path.Vertices[i];
1211     Объявляет — FVertex To = Path.Vertices[i - 1];
1212     Вызывает ReferenceInfoMap.FindOrAdd(From).FindOrAdd(To)
1217 Вызывает Policy.GatherReferenceInfo(ReferenceInfoMap)
1218 Цикл — for (auto It = ReferenceInfoMap.CreateIterator(); It; ++It)
1220   Объявляет — FVertex SourceVertex = It.Key();
1221   Объявляет — FReferenceChainSearch::FGraphNode* SourceNode = Policy.VertexToGraphNode(SourceVertex);
1222   Объявляет — const TMap<FVertex, FReferenceChainSearch::FObjectReferenceInfo>& ReferencedObjects = It.Value();
1223   Перебор — for (const TPair<FVertex, FReferenceChainSearch::FObjectReferenceInfo>& RefereePair : ReferencedObjects)
1225     Объявляет — FVertex ToVertex = RefereePair.Key;
1226     Объявляет — const FReferenceChainSearch::FObjectReferenceInfo& Info = RefereePair.Value;
1227     Если (ensureAlwaysMsgf(Info.Object, TEXT("Failed to find expected reference from %s to %s"), *Policy.VertexToObject(SourceVertex)->GetPathName(), *Policy.VertexToObject(ToVertex)->GetPathName()))
1232       Объявляет — FReferenceChainSearch::FGraphNode* TargetNode = Policy.VertexToGraphNode(ToVertex);
1233       Вызывает TargetNode->ReferencedByObjects.Add(SourceNode)
1234       Вызывает SourceNode->ReferencedObjects.Emplace( FReferenceChainSearch::FNodeReferenceInfo(TargetNode, Info.Type, Info.ReferencerName, Info.StackFrames))
1240 Перебор — for (const FGraphPath& Path : GraphPaths)
1242   Объявляет — FReferenceChainSearch::FGraphNode* TargetNode = Policy.VertexToGraphNode(Path.Target);
1243   Объявляет — TArray<FReferenceChainSearch::FGraphNode*> Nodes;
1244   Вызывает Nodes.Reserve(Path.Vertices.Num())
1245   Объявляет — TArray<const FReferenceChainSearch::FNodeReferenceInfo*> ReferenceInfos;
1246   Вызывает ReferenceInfos.Reserve(Path.Vertices.Num())
1248   Перебор — for (FVertex Vertex : Path.Vertices)
1250     Вызывает Nodes.Add(Policy.VertexToGraphNode(Vertex))
1253   Вызывает ReferenceInfos.SetNumUninitialized(Path.Vertices.Num())
1254   Записывает в ReferenceInfos[0] значение nullptr
1255   Цикл — for (int32 i = Path.Vertices.Num() - 1; i > 0; --i)
1257     Объявляет — const FReferenceChainSearch::FNodeReferenceInfo* Info = Nodes[i]->ReferencedObjects.Find(FReferenceChainSearch::FNodeReferenceInfo(Nodes[i - 1]));
1259     Записывает в ReferenceInfos[i] значение Info
1261   Объявляет — FReferenceChainSearch::FReferenceChain* Chain = new FReferenceChainSearch::FReferenceChain(TargetNode, MoveTemp(Nodes), MoveTemp(ReferenceInfos));
1263   Вызывает OutReferenceChains.Add(Chain)
```

<a id="sym-1246469"></a>

## FReferenceChainSearch::GetObjectFlags

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1268 · function

```
FString FReferenceChainSearch::GetObjectFlags(const FGCObjectInfo & InObject)
```

AST с фрагментами · строки 1268–1352

```
1270 Объявляет — using namespace UE::GC::Private;
1272 Объявляет — FString Flags;
1274 Если (!InObject.IsDisregardForGC())
1276   Если (!InObject.HasAnyInternalFlags(EInternalObjectFlags_ReachabilityFlags))
1278     Обновляет Flags операцией += с TEXT("(Error: No reachability flag) ")
1281 Иначе
1281   Если (InObject.HasAnyInternalFlags(FGCFlags::GetReachableFlagValue_ForGC()))
1283     Обновляет Flags операцией += с TEXT("(Error: Reachable but NeverGCed) ")
1286 Если (InObject.HasAnyInternalFlags(FGCFlags::GetMaybeUnreachableFlagValue_ForGC()))
1288   Обновляет Flags операцией += с FString::Printf(TEXT("(MaybeUnreachable<%d>) "), uint32{EnumToUnderlyingType(FGCFlags::GetMaybeUnreachableFlagValue_ForGC())})
1291 Если (InObject.HasAnyInternalFlags(EInternalObjectFlags::Unreachable))
1293   Обновляет Flags операцией += с TEXT("(Unreachable) ")
1296 Если (InObject.GetRefCount())
1298   Обновляет Flags операцией += с FString::Printf(TEXT("(refcounted<%d>) "), InObject.GetRefCount())
1301 Если (InObject.IsRooted())
1303   Обновляет Flags операцией += с TEXT("(root) ")
1306 Вызывает CA_SUPPRESS(6011)
1307 Если (InObject.IsNative())
1309   Обновляет Flags операцией += с TEXT("(native) ")
1312 Если (InObject.HasAnyInternalFlags(EInternalObjectFlags::Garbage))
1314   Обновляет Flags операцией += с TEXT("(Garbage) ")
1317 Если (InObject.HasAnyFlags(RF_Standalone))
1319   Обновляет Flags операцией += с TEXT("(standalone) ")
1322 Если (InObject.HasAnyInternalFlags(EInternalObjectFlags::Async))
1324   Обновляет Flags операцией += с TEXT("(async) ")
1327 Если (InObject.HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
1329   Обновляет Flags операцией += с TEXT("(asyncloading) ")
1332 Если (InObject.HasAnyInternalFlags(EInternalObjectFlags::LoaderImport))
1334   Обновляет Flags операцией += с TEXT("(loaderimport) ")
1337 Если (InObject.IsDisregardForGC())
1339   Обновляет Flags операцией += с TEXT("(NeverGCed) ")
1342 Если (InObject.HasAnyInternalFlags(EInternalObjectFlags::ClusterRoot))
1344   Обновляет Flags операцией += с TEXT("(ClusterRoot) ")
1347 Если (InObject.GetOwnerIndex() > 0)
1349   Обновляет Flags операцией += с TEXT("(Clustered) ")
1351 Возвращает Flags
```

<a id="sym-1246470"></a>

## ConvertStackFramesToCallstack

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1354 · function

```
void ConvertStackFramesToCallstack(const uint64 * StackFrames,int32 NumStackFrames,int32 Indent,FOutputDevice & Out,TMap<uint64,FString> & Cache,ELogVerbosity::Type VerbosityForPrint)
```

AST · строки 1354–1393

```
1363 Объявляет — FStringView View;
1364 Цикл — for (int32 Idx = 0; Idx < NumStackFrames; Idx++)
1366   Если (FString* Existing = Cache.Find(StackFrames[Idx]))
1368     Записывает в View значение FStringView(**Existing, Existing->Len())
1370   Иначе
1372     Объявляет — ANSICHAR Buffer[1024];
1373     Записывает в Buffer[0] значение '\0'
1374     Вызывает FPlatformStackWalk::ProgramCounterToHumanReadableString(Idx, StackFrames[Idx], Buffer, sizeof(Buffer))
1375     Записывает в View значение Cache.FindOrAdd(StackFrames[Idx], FString(Buffer))
1378   Если (View.Contains(TEXTVIEW("TFastReferenceCollector")))
1380     Выходит из ближайшего цикла или switch — break;
1383   Если (!View.Contains(TEXTVIEW("FWindowsPlatformStackWalk")) && !View.Contains(TEXTVIEW("FDirectReferenceProcessor")) && !View.Contains(TEXTVIEW("FReferenceInfoProcessor")))
1386     Если (int32 Index = View.Find(TEXTVIEW("!")); Index != INDEX_NONE)
1388       Записывает в View значение View.RightChop(Index + 1)
1390     Вызывает Out.Logf(VerbosityForPrint, TEXT("%*s   ^ %.*s"), Indent, TEXT(""), View.Len(), View.GetData())
```

<a id="sym-1246471"></a>

## FReferenceChainSearch::DumpChain

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1395 · function

```
void FReferenceChainSearch::DumpChain(FReferenceChainSearch::FReferenceChain * Chain,TFunctionRef<bool (FCallbackParams & Params)> ReferenceCallback,TMap<uint64,FString> & CallstackCache,FOutputDevice & Out,ELogVerbosity::Type InVerbosityForPrint)
```

AST · строки 1395–1544

```
1401 Если (Chain->Num())
1403   Объявляет — bool bPostCallbackContinue = true;
1404   Объявляет — const int32 RootIndex = Chain->Num() - 1;
1405   Объявляет — const FNodeReferenceInfo* ReferenceInfo = Chain->GetReferenceInfo(RootIndex);
1406   Объявляет — FGCObjectInfo* ReferencerObject = Chain->GetNode(RootIndex)->ObjectInfo;
1408   Объявляет — FCallbackParams Params;
1409   Записывает в Params.Referencer значение nullptr
1410   Записывает в Params.Object значение ReferencerObject
1411   Записывает в Params.ReferenceInfo значение nullptr
1412   Записывает в Params.Indent значение FMath::Min<int32>(TCStringSpcHelper<TCHAR>::MAX_SPACES, Chain->Num() - RootIndex)
1413   Записывает в Params.Out значение &Out
1415   Вызывает Out.Logf(InVerbosityForPrint, TEXT("%s%s %s"), FCString::Spc(Params.Indent), *GetObjectFlags(*ReferencerObject), *ReferencerObject->GetFullName())
1420   Записывает в bPostCallbackContinue значение ReferenceCallback(Params)
1424   Цикл — for (int32 NodeIndex = RootIndex - 1; NodeIndex >= 0 && bPostCallbackContinue; --NodeIndex)
1426     Объявляет — FGCObjectInfo* Object = Chain->GetNode(NodeIndex)->ObjectInfo;
1428     Объявляет — FCallbackParams Params;
1429     Записывает в Params.Referencer значение ReferencerObject
1430     Записывает в Params.Object значение Object
1431     Записывает в Params.ReferenceInfo значение ReferenceInfo
1432     Записывает в Params.Indent значение FMath::Min<int32>(TCStringSpcHelper<TCHAR>::MAX_SPACES, Chain->Num() - NodeIndex - 1)
1433     Записывает в Params.Out значение &Out
1435     Если (ReferenceInfo && ReferenceInfo->Type == EReferenceType::Property)
1437       Объявляет — FString ReferencingPropertyName;
1438       Объявляет — UClass* ReferencerClass = Cast<UClass>(ReferencerObject->GetClass()->TryResolveObject());
1439       Объявляет — TArray<FProperty*> ReferencingProperties;
1441       Если (ReferencerClass && UE::GC::FPropertyStack::ConvertPathToProperties(ReferencerClass, ReferenceInfo->ReferencerName, ReferencingProperties))
1443         Объявляет — FProperty* InnermostProperty = ReferencingProperties.Last();
1444         Объявляет — FProperty* OutermostProperty = ReferencingProperties[0];
1446         Записывает в ReferencingPropertyName значение FString::Printf(TEXT("%s %s%s::%s"), *InnermostProperty->GetCPPType(), OutermostProperty->GetOwnerClass()->GetPrefixCPP(), *OutermostProperty->GetOwnerClass()->GetName(), *ReferenceInfo->ReferencerName)
1452       Иначе
1455         Объявляет — static const FStringView ClassPropertyName = TEXTVIEW("Class");
1456         Объявляет — static const FStringView OuterPropertyName = TEXTVIEW("Outer");
1458         Объявляет — FString ClassName;
1459         Если (ReferenceInfo->ReferencerName == ClassPropertyName || ReferenceInfo->ReferencerName == OuterPropertyName)
1461           Записывает в ClassName значение TEXT("UObject")
1463         Иначе
1463           Если (ReferencerClass)
1466             Записывает в ClassName значение ReferencerClass->GetPrefixCPP()
1467             Обновляет ClassName операцией += с ReferencerClass->GetName()
1469           Иначе
1472             Записывает в ClassName значение ReferencerObject->GetClassName()
1474         Записывает в ReferencingPropertyName значение FString::Printf(TEXT("UObject* %s::%s"), *ClassName, *ReferenceInfo->ReferencerName)
1477       Вызывает Out.Logf(InVerbosityForPrint, TEXT("%s-> %s = %s %s"), FCString::Spc(Params.Indent), *ReferencingPropertyName, *GetObjectFlags(*Object), *Object->GetFullName())
1483     Иначе
1483       Если (ReferenceInfo && ReferenceInfo->Type == EReferenceType::AddReferencedObjects)
1485         Объявляет — FString UObjectOrGCObjectName;
1486         Если (ReferenceInfo->ReferencerName.IsEmpty())
1488           Объявляет — UClass* ReferencerClass = Cast<UClass>(ReferencerObject->GetClass()->TryResolveObject());
1489           Если (ReferencerClass)
1491             Записывает в UObjectOrGCObjectName значение ReferencerClass->GetPrefixCPP()
1492             Обновляет UObjectOrGCObjectName операцией += с ReferencerClass->GetName()
1494           Иначе
1496             Обновляет UObjectOrGCObjectName операцией += с ReferencerObject->GetClassName()
1499         Иначе
1501           Записывает в UObjectOrGCObjectName значение ReferenceInfo->ReferencerName
1504         Вызывает Out.Logf(InVerbosityForPrint, TEXT("%s-> %s::AddReferencedObjects(%s %s)"), FCString::Spc(Params.Indent), *UObjectOrGCObjectName, *GetObjectFlags(*Object), *Object->GetFullName())
1510         Если (ReferenceInfo->StackFrames.Num())
1512           Вызывает ConvertStackFramesToCallstack(ReferenceInfo->StackFrames.GetData(), ReferenceInfo->StackFrames.Num(), Params.Indent, Out, CallstackCache, InVerbosityForPrint)
1520       Иначе
1520         Если (ReferenceInfo && ReferenceInfo->Type == EReferenceType::OuterChain)
1522           Вызывает Out.Logf(InVerbosityForPrint, TEXT("%s-> %s = %s %s"), FCString::Spc(Params.Indent), TEXT("Outer Chain"), *GetObjectFlags(*Object), *Object->GetFullName())
1528         Иначе
1530           Вызывает Out.Logf(InVerbosityForPrint, TEXT("%s-> %s = %s %s"), FCString::Spc(Params.Indent), TEXT("UNKNOWN"), *GetObjectFlags(*Object), *Object->GetFullName())
1537     Записывает в bPostCallbackContinue значение ReferenceCallback(Params)
1539     Записывает в ReferencerObject значение Object
1540     Записывает в ReferenceInfo значение Chain->GetReferenceInfo(NodeIndex)
1542   Вызывает Out.Logf(InVerbosityForPrint, TEXT("  "))
```

<a id="sym-1246472"></a>

## FReferenceChainSearch::FReferenceChain::IsExternal

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1546 · function

```
bool FReferenceChainSearch::FReferenceChain::IsExternal() const
```

Границы Ctags · строки 1546–1557

```
1548 Если (Nodes.Num() > 1)
1551   Возвращает !Nodes.Last()->ObjectInfo->IsIn(Nodes[0]->ObjectInfo)
1553 Иначе
1555   Возвращает false
```

<a id="sym-1246473"></a>

## FReferenceChainSearch::FReferenceChainSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1559 · function

```
FReferenceChainSearch::FReferenceChainSearch(UObject * InObjectToFindReferencesTo,EReferenceChainSearchMode Mode,ELogVerbosity::Type InVerbosityForPrint)
```

AST · строки 1559–1564

```
1562 Инициализирует — : FReferenceChainSearch(TConstArrayView<UObject*>(&InObjectToFindReferencesTo, 1), Mode, InVerbosityForPrint)
1563 Пустое тело функции.
```

<a id="sym-1246474"></a>

## FReferenceChainSearch::FReferenceChainSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1566 · function

```
FReferenceChainSearch::FReferenceChainSearch(TConstArrayView<UObject * > InObjectsToFindReferencesTo,EReferenceChainSearchMode Mode,ELogVerbosity::Type InVerbosityForPrint)
```

AST · строки 1566–1599

```
1569 Инициализирует — : SearchMode(Mode) , VerbosityForPrint(InVerbosityForPrint)
1572 Объявляет — FSlowHeartBeatScope DisableHangDetection;
1575 Вызывает GUObjectArray.LockInternalArray()
1577 Перебор — for (const UObject* Object : InObjectsToFindReferencesTo)
1579   Вызывает ObjectInfosToFindReferencesTo.Add(FGCObjectInfo::FindOrAddInfoHelper(Object, ObjectToInfoMap))
1582 Объявляет — UE::ReferenceChainSearch::FPolicyUObjectHeap Policy(ObjectToInfoMap, AllNodes, Mode);
1584 Объявляет — UE::Graph::FGraph ReferenceGraph;
1585 Вызывает UE::ReferenceChainSearch::PerformInitialGatherFromLiveUObjectHeap(Policy, InObjectsToFindReferencesTo, SearchMode, ReferenceGraph)
1587 Объявляет — TArray<UE::ReferenceChainSearch::FGraphPath> Paths;
1588 Вызывает UE::ReferenceChainSearch::PerformSearch(Policy, InObjectsToFindReferencesTo, ReferenceGraph, Mode, Paths)
1589 Вызывает UE::ReferenceChainSearch::PopulateReferenceInfo(Policy, ReferenceGraph, Mode, Paths, ReferenceChains)
1591 Если (!!(Mode & (EReferenceChainSearchMode::PrintResults|EReferenceChainSearchMode::PrintAllResults)))
1593   Вызывает PrintResults(!!(Mode & EReferenceChainSearchMode::PrintAllResults), /*TargetObject*/nullptr, VerbosityForPrint)
1596 Вызывает UE_LOGF(LogReferenceChain, Display, "Post-search memory usage: %.2f", static_cast<double>(ReferenceGraph.GetAllocatedSize() + Paths.GetAllocatedSize() + GetAllocatedSize()) / 1024.0 / 1024.0)
1598 Вызывает GUObjectArray.UnlockInternalArray()
```

<a id="sym-1246475"></a>

## FReferenceChainSearch::FReferenceChainSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1601 · function

```
FReferenceChainSearch::FReferenceChainSearch(EReferenceChainSearchMode Mode)
```

AST · строки 1601–1604

```
1602 Инициализирует — : SearchMode(Mode)
1603 Пустое тело функции.
```

<a id="sym-1246476"></a>

## FReferenceChainSearch::~FReferenceChainSearch

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1606 · function

```
FReferenceChainSearch::~FReferenceChainSearch()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1606–1609

```
1608 Вызывает Cleanup()
```

<a id="sym-1246477"></a>

## FReferenceChainSearch::GetAllocatedSize

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1611 · function

```
int64 FReferenceChainSearch::GetAllocatedSize() const
```

AST · строки 1611–1629

```
1613 Объявляет — int64 Size = 0;
1615 Обновляет Size операцией += с ReferenceChains.GetAllocatedSize()
1616 Перебор — for (const FReferenceChain* Chain : ReferenceChains)
1618   Обновляет Size операцией += с Chain->GetAllocatedSize()
1620 Обновляет Size операцией += с AllNodes.GetAllocatedSize()
1621 Обновляет Size операцией += с AllNodes.Num() * sizeof(FGCObjectInfo)
1622 Перебор — for (const TPair<FGCObjectInfo*, FGraphNode*> Pair : AllNodes)
1625   Обновляет Size операцией += с Pair.Value->GetAllocatedSize()
1627 Обновляет Size операцией += с ObjectToInfoMap.GetAllocatedSize()
1628 Возвращает Size
```

<a id="sym-1246478"></a>

## FReferenceChainSearch::PerformSearchFromGCSnapshot

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1632 · function

```
void FReferenceChainSearch::PerformSearchFromGCSnapshot(UObject * InObjectToFindReferencesTo,FGCSnapshot & InSnapshot)
```

AST · строки 1632–1635

```
1634 Вызывает PerformSearchFromGCSnapshot(MakeArrayView(&InObjectToFindReferencesTo, 1), InSnapshot)
```

<a id="sym-1246479"></a>

## FReferenceChainSearch::PerformSearchFromGCSnapshot

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1637 · function

```
void FReferenceChainSearch::PerformSearchFromGCSnapshot(TConstArrayView<UObject * > InObjectsToFindReferencesTo,FGCSnapshot & InSnapshot)
```

AST · строки 1637–1684

```
1639 Объявляет — FSlowHeartBeatScope DisableHangDetection;
1641 Вызывает Cleanup()
1643 Объявляет — UE::ReferenceChainSearch::FPolicyGCHistory Policy(InSnapshot, AllNodes);
1645 Перебор — for (const UObject* Obj : InObjectsToFindReferencesTo)
1647   Объявляет — FGCObjectInfo* ObjInfo = InSnapshot.ObjectToInfoMap.FindRef(Obj);
1648   Если (ObjInfo)
1650     Вызывает ObjectInfosToFindReferencesTo.Add(ObjInfo)
1652   Иначе
1654     Вызывает UE_LOGF(LogReferenceChain, Warning, "Target object %ls was not present in GC snapshot.", *Obj->GetPathName())
1658 Перебор — for (TPair<FReferenceToken, TArray<FGCDirectReference>*>& Pair : InSnapshot.DirectReferences)
1660   Перебор — for (const FGCDirectReference& RefInfo : *Pair.Value)
1662     Если (RefInfo.Reference.IsGCObjectInfo() && ObjectInfosToFindReferencesTo.Contains(RefInfo.Reference.AsGCObjectInfo()))
1664       Вызывает UE_LOGF(LogReferenceChain, Display, "Direct ref in GC history from %ls to %ls", *Pair.Key.GetDescription(), *RefInfo.Reference.GetDescription())
1673 Объявляет — UE::Graph::FGraph ReferenceGraph;
1674 Вызывает UE::ReferenceChainSearch::PerformInitialGatherFromGCHistory(Policy, ReferenceGraph)
1676 Объявляет — TArray<UE::ReferenceChainSearch::FGraphPath> Paths;
1677 Вызывает UE::ReferenceChainSearch::PerformSearch(Policy, ObjectInfosToFindReferencesTo, ReferenceGraph, SearchMode, Paths)
1678 Вызывает UE::ReferenceChainSearch::PopulateReferenceInfo(Policy, ReferenceGraph, SearchMode, Paths, ReferenceChains)
1680 Если (!!(SearchMode & (EReferenceChainSearchMode::PrintResults | EReferenceChainSearchMode::PrintAllResults)))
1682   Вызывает PrintResults(!!(SearchMode & EReferenceChainSearchMode::PrintAllResults), /*TargetObject*/nullptr, VerbosityForPrint)
```

<a id="sym-1246480"></a>

## FReferenceChainSearch::SetVerbosityForPrint

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1687 · function

```
void FReferenceChainSearch::SetVerbosityForPrint(ELogVerbosity::Type Verbosity)
```

Выполняет присваивание VerbosityForPrint из Verbosity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1687–1690

```
1689 Записывает в VerbosityForPrint значение Verbosity
```

<a id="sym-1246481"></a>

## FReferenceChainSearch::PrintResults

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1692 · function

```
int32 FReferenceChainSearch::PrintResults(bool bDumpAllChains,UObject * TargetObject,ELogVerbosity::Type InVerbosityForPrint) const
```

AST · строки 1692–1695

```
1694 Возвращает PrintResults([](FCallbackParams& Params) { return true; }, bDumpAllChains, TargetObject, InVerbosityForPrint)
```

<a id="sym-1246482"></a>

## FReferenceChainSearch::PrintResults::__anondfb701ba0c02

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1694 · function

```
FReferenceChainSearch::PrintResults::__anondfb701ba0c02(FCallbackParams& Params)
```

Лямбда AST · строки 1694–1694

```
1694 Захват лямбды — []
1694 Возвращает true
```

<a id="sym-1246483"></a>

## FReferenceChainSearch::PrintResults

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1704 · function

```
int32 FReferenceChainSearch::PrintResults(TFunctionRef<bool (FCallbackParams & Params)> ReferenceCallback,bool bDumpAllChains,UObject * TargetObject,ELogVerbosity::Type InVerbosityForPrint) const
```

AST · строки 1704–1782

```
1706 Объявляет — FSlowHeartBeatScope DisableHangDetection;
1708 Объявляет — const int32 MaxChainsToPrint = CVarMaxReferenceChainsToPrint.GetValueOnAnyThread();
1709 Объявляет — int32 NumPrintedChains = 0;
1711 Объявляет — TMap<uint64, FString> CallstackCache;
1712 Перебор — for (FReferenceChain* Chain : ReferenceChains)
1714   Если (TargetObject != nullptr && Chain->TargetNode->ObjectInfo->TryResolveObject() != TargetObject)
1716     Переходит к следующей итерации — continue;
1719   Если (bDumpAllChains || NumPrintedChains < MaxChainsToPrint)
1721     Вызывает DumpChain(Chain, ReferenceCallback, CallstackCache, *GWarn, InVerbosityForPrint)
1722     Операция — NumPrintedChains++
1724   Иначе
1726     Ветка препроцессора — #if !NO_LOGGING
1727       Вызывает GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("Referenced by %d more reference chain(s)."), ReferenceChains.Num() - NumPrintedChains)
1730     Выходит из ближайшего цикла или switch — break;
1734 Если (NumPrintedChains == 0)
1736   Объявляет — auto LogUnreachableObject = [InVerbosityForPrint, this](const FGCObjectInfo& ObjInfo) { if (ObjInfo.HasAnyInternalFlags(EInternalObjectFlags_RootFlags)) { #if !NO_LOGGING GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable but it does have some of EInternalObjectFlags_RootFlags set."), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName()); #endif } else if (ObjInfo.HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS)) { #if !NO_LOGGING GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable but it does have some of GARBAGE_COLLECTION_KEEPFLAGS set."), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName()); #endif } else if (ObjInfo.GetRefCount() != 0) { #if !NO_LOGGING GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable but it does have %d refcount set."), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName(), ObjInfo.GetRefCount()); #endif } else { #if !NO_LOGGING GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable. Try using GC history to debug transient leaks with 'gc.historysize 1'"), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName()); #endif } };
1766   Если (TargetObject)
1768     Объявляет — FGCObjectInfo* ObjInfo = FGCObjectInfo::FindOrAddInfoHelper(TargetObject, const_cast<TMap<const UObject*, FGCObjectInfo*>&>(ObjectToInfoMap));
1769     Вызывает check(ObjInfo)
1770     Вызывает LogUnreachableObject(*ObjInfo)
1772   Иначе
1774     Перебор — for (FGCObjectInfo* ObjInfo : ObjectInfosToFindReferencesTo)
1776       Вызывает LogUnreachableObject(*ObjInfo)
1781 Возвращает NumPrintedChains
```

<a id="sym-1246484"></a>

## FReferenceChainSearch::PrintResults::__anondfb701ba0d02

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1736 · function

```
FReferenceChainSearch::PrintResults::__anondfb701ba0d02(const FGCObjectInfo& ObjInfo)
```

Лямбда AST · строки 1736–1765

```
1736 Захват лямбды — [InVerbosityForPrint, this]
1737 Если (ObjInfo.HasAnyInternalFlags(EInternalObjectFlags_RootFlags))
1739   Ветка препроцессора — #if !NO_LOGGING
1740     Вызывает GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable but it does have some of EInternalObjectFlags_RootFlags set."), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName())
1744 Иначе
1744   Если (ObjInfo.HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS))
1746     Ветка препроцессора — #if !NO_LOGGING
1747       Вызывает GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable but it does have some of GARBAGE_COLLECTION_KEEPFLAGS set."), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName())
1751   Иначе
1751     Если (ObjInfo.GetRefCount() != 0)
1753       Ветка препроцессора — #if !NO_LOGGING
1754         Вызывает GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable but it does have %d refcount set."), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName(), ObjInfo.GetRefCount())
1758     Иначе
1760       Ветка препроцессора — #if !NO_LOGGING
1761         Вызывает GWarn->CategorizedLogf(LogReferenceChain.GetCategoryName(), InVerbosityForPrint, TEXT("%s%s is not currently reachable. Try using GC history to debug transient leaks with 'gc.historysize 1'"), *GetObjectFlags(ObjInfo), *ObjInfo.GetFullName())
```

<a id="sym-1246485"></a>

## FReferenceChainSearch::GetRootPath

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1784 · function

```
FString FReferenceChainSearch::GetRootPath(UObject * TargetObject) const
```

AST · строки 1784–1787

```
1786 Возвращает GetRootPath([](FCallbackParams& Params) { return true; }, TargetObject)
```

<a id="sym-1246486"></a>

## FReferenceChainSearch::GetRootPath::__anondfb701ba0e02

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1786 · function

```
FReferenceChainSearch::GetRootPath::__anondfb701ba0e02(FCallbackParams& Params)
```

Лямбда AST · строки 1786–1786

```
1786 Захват лямбды — []
1786 Возвращает true
```

<a id="sym-1246487"></a>

## FReferenceChainSearch::GetRootPath

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1789 · function

```
FString FReferenceChainSearch::GetRootPath(TFunctionRef<bool (FCallbackParams & Params)> ReferenceCallback,UObject * TargetObject) const
```

AST · строки 1789–1825

```
1791 Объявляет — FReferenceChain* Chain = nullptr;
1792 Если (ReferenceChains.Num())
1794   Записывает в Chain значение ReferenceChains[0]
1795   Если ( TargetObject )
1797     Объявляет — int32 Index = ReferenceChains.IndexOfByPredicate([=](const FReferenceChain* Chain){return Chain->TargetNode->ObjectInfo->TryResolveObject() == TargetObject; });
1798     Записывает в Chain значение Index != INDEX_NONE ? ReferenceChains[Index] : nullptr
1802 Если (Chain)
1804   Объявляет — FStringOutputDevice OutString;
1805   Вызывает OutString.SetAutoEmitLineTerminator(true)
1806   Объявляет — TMap<uint64, FString> CallstackCache;
1807   Вызывает DumpChain(Chain, ReferenceCallback, CallstackCache, OutString, VerbosityForPrint)
1808   Возвращает MoveTemp(OutString)
1810 Иначе
1812   Если (TargetObject)
1814     Объявляет — FGCObjectInfo ObjectInfo(TargetObject);
1815     Возвращает FString::Printf(TEXT("%s%s is not currently reachable."), *GetObjectFlags(ObjectInfo), *ObjectInfo.GetFullName() )
1820   Иначе
1822     Возвращает TEXT("No target objects are currently reachable.")
```

<a id="sym-1246488"></a>

## FReferenceChainSearch::GetRootPath::__anondfb701ba0f02

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1797 · function

```
FReferenceChainSearch::GetRootPath::__anondfb701ba0f02(const FReferenceChain* Chain)
```

Лямбда AST · строки 1797–1797

```
1797 Захват лямбды — [=]
1797 Возвращает Chain->TargetNode->ObjectInfo->TryResolveObject() == TargetObject
```

<a id="sym-1246489"></a>

## FReferenceChainSearch::Cleanup

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1827 · function

```
void FReferenceChainSearch::Cleanup()
```

AST · строки 1827–1847

```
1829 Вызывает ObjectInfosToFindReferencesTo.Empty()
1830 Цикл — for (int32 ChainIndex = 0; ChainIndex < ReferenceChains.Num(); ++ChainIndex)
1832   Операция — delete ReferenceChains[ChainIndex]
1834 Вызывает ReferenceChains.Empty()
1836 Перебор — for (TPair<FGCObjectInfo*, FGraphNode*>& ObjectNodePair : AllNodes)
1838   Операция — delete ObjectNodePair.Value
1840 Вызывает AllNodes.Empty()
1842 Перебор — for (TPair<const UObject*, FGCObjectInfo*>& ObjectToInfoPair : ObjectToInfoMap)
1844   Операция — delete ObjectToInfoPair.Value
1846 Вызывает ObjectToInfoMap.Empty()
```

<a id="sym-1246490"></a>

## HasGarbageCollectionKeepFlags

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1849 · function

```
bool HasGarbageCollectionKeepFlags(FGCObjectInfo * ObjectInfo)
```

AST · строки 1849–1852

```
1851 Возвращает ObjectInfo && (ObjectInfo->HasAnyFlags(GARBAGE_COLLECTION_KEEPFLAGS) || ObjectInfo->HasAnyInternalFlags(EInternalObjectFlags_RootFlags) || ObjectInfo->GetRefCount() != 0)
```

<a id="sym-1246491"></a>

## PrintStaleReferenceChainsAndFindReferencingObjects

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1854 · function

```
bool PrintStaleReferenceChainsAndFindReferencingObjects(UObject * ObjectToFindReferencesTo,FReferenceChainSearch & RefChainSearch,FGCObjectInfo * & OutGarbageObject,FGCObjectInfo * & OutReferencingObject,ELogVerbosity::Type Verbosity)
```

AST · строки 1854–1886

```
1856 Ветка препроцессора — #if !NO_LOGGING
1857   Если (Verbosity != ELogVerbosity::NoLogging)
1859     Вызывает FMsg::Logf(__FILE__, __LINE__, LogLoad.GetCategoryName(), Verbosity, TEXT("Printing reference chains leading to %s: "), *ObjectToFindReferencesTo->GetFullName())
1862 Возвращает RefChainSearch.PrintResults([&ObjectToFindReferencesTo, &OutGarbageObject, &OutReferencingObject](FReferenceChainSearch::FCallbackParams& Params) { check(Params.Object); if (!Params.Object->IsValid()) { // We may find many chains that lead to the leak but for brevity we only report the first one in the fatal error below if (!OutGarbageObject) { OutGarbageObject = Params.Object; OutReferencingObject = Params.Referencer; } return true; } else { UObject* ResolvedObject = Params.Object->TryResolveObject(); if (ResolvedObject != ObjectToFindReferencesTo) { // Keep track of the last referencing object, we may need it if there's no garbage referencers OutReferencingObject = Params.Object; } return true; } }, false, ObjectToFindReferencesTo, Verbosity) != 0
```

<a id="sym-1246492"></a>

## PrintStaleReferenceChainsAndFindReferencingObjects::__anondfb701ba1002

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1863 · function

```
PrintStaleReferenceChainsAndFindReferencingObjects::__anondfb701ba1002(FReferenceChainSearch::FCallbackParams& Params)
```

Лямбда AST · строки 1863–1885

```
1862 Захват лямбды — [&ObjectToFindReferencesTo, &OutGarbageObject, &OutReferencingObject]
1864 Вызывает check(Params.Object)
1865 Если (!Params.Object->IsValid())
1868   Если (!OutGarbageObject)
1870     Записывает в OutGarbageObject значение Params.Object
1871     Записывает в OutReferencingObject значение Params.Referencer
1873   Возвращает true
1875 Иначе
1877   Объявляет — UObject* ResolvedObject = Params.Object->TryResolveObject();
1878   Если (ResolvedObject != ObjectToFindReferencesTo)
1881     Записывает в OutReferencingObject значение Params.Object
1883   Возвращает true
```

<a id="sym-1246493"></a>

## GetPathToStaleObjectReferencer

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1888 · function

```
FString GetPathToStaleObjectReferencer(UObject * ObjectToFindReferencesTo,FReferenceChainSearch & RefChainSearch)
```

AST · строки 1888–1905

```
1890 Объявляет — bool bFirstGarbageObjectFound = false;
1891 Объявляет — FString PathToCulprit = RefChainSearch.GetRootPath([&bFirstGarbageObjectFound, ObjectToFindReferencesTo](FReferenceChainSearch::FCallbackParams& Params) { check(Params.Object); // Mark the first garbage reference or the target object reference as the culprit if ((!Params.Object->IsValid() || Params.Object->TryResolveObject() == ObjectToFindReferencesTo) && !bFirstGarbageObjectFound) { bFirstGarbageObjectFound = true; check(Params.Out); Params.Out->Logf(ELogVerbosity::Log, TEXT("%s    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^"), FCString::Spc(Params.Indent)); Params.Out->Logf(ELogVerbosity::Log, TEXT("%s    ^ This reference is preventing the old %s from being GC'd ^"), FCString::Spc(Params.Indent), *ObjectToFindReferencesTo->GetClass()->GetName()); } return true; }, ObjectToFindReferencesTo);
1904 Возвращает PathToCulprit
```

<a id="sym-1246494"></a>

## GetPathToStaleObjectReferencer::__anondfb701ba1102

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1892 · function

```
GetPathToStaleObjectReferencer::__anondfb701ba1102(FReferenceChainSearch::FCallbackParams& Params)
```

Лямбда AST · строки 1892–1903

```
1891 Захват лямбды — [&bFirstGarbageObjectFound, ObjectToFindReferencesTo]
1893 Вызывает check(Params.Object)
1895 Если ((!Params.Object->IsValid() || Params.Object->TryResolveObject() == ObjectToFindReferencesTo) && !bFirstGarbageObjectFound)
1897   Записывает в bFirstGarbageObjectFound значение true
1898   Вызывает check(Params.Out)
1899   Вызывает Params.Out->Logf(ELogVerbosity::Log, TEXT("%s    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^"), FCString::Spc(Params.Indent))
1900   Вызывает Params.Out->Logf(ELogVerbosity::Log, TEXT("%s    ^ This reference is preventing the old %s from being GC'd ^"), FCString::Spc(Params.Indent), *ObjectToFindReferencesTo->GetClass()->GetName())
1902 Возвращает true
```

<a id="sym-1246495"></a>

## FReferenceChainSearch::FindAndPrintStaleReferencesToObject

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1907 · function

```
FString FReferenceChainSearch::FindAndPrintStaleReferencesToObject(UObject * ObjectToFindReferencesTo,EPrintStaleReferencesOptions Options)
```

AST · строки 1907–1910

```
1909 Возвращает FindAndPrintStaleReferencesToObjects(TConstArrayView<UObject*>(&ObjectToFindReferencesTo, 1), Options)[0]
```

<a id="sym-1246496"></a>

## FReferenceChainSearch::FindAndPrintStaleReferencesToObjects

Source/Runtime/CoreUObject/Private/UObject/ReferenceChainSearch.cpp, строка 1912 · function

```
TArray<FString> FReferenceChainSearch::FindAndPrintStaleReferencesToObjects(TConstArrayView<UObject * > ObjectsToFindReferencesTo,EPrintStaleReferencesOptions Options)
```

AST с фрагментами · строки 1912–2065

```
1914 Объявляет — TArray<FString> Paths;
1915 Вызывает checkf(ObjectsToFindReferencesTo.Num() > 0, TEXT("ObjectsToFindReferencesTo cannot be empty"))
1916 Объявляет — bool bAnyGarbage = false;
1917 Перебор — for (UObject* Obj : ObjectsToFindReferencesTo)
1919   Вызывает checkf(Obj, TEXT("Object to find references to cannot be null"))
1920   Записывает в bAnyGarbage значение bAnyGarbage || Obj->HasAnyInternalFlags(EInternalObjectFlags::Garbage)
1923 Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::NoLogging;
1924 Выбор ветви — switch (Options & EPrintStaleReferencesOptions::VerbosityMask)
1926   Ветка EPrintStaleReferencesOptions::None
1927     Записывает в Verbosity значение ELogVerbosity::NoLogging
1928     Выходит из ближайшего цикла или switch — break;
1929   Ветка EPrintStaleReferencesOptions::Log
1930     Записывает в Verbosity значение ELogVerbosity::Log
1931     Выходит из ближайшего цикла или switch — break;
1932   Ветка EPrintStaleReferencesOptions::Display
1933     Записывает в Verbosity значение ELogVerbosity::Display
1934     Выходит из ближайшего цикла или switch — break;
1935   Ветка EPrintStaleReferencesOptions::Warning
1936     Записывает в Verbosity значение ELogVerbosity::Warning
1937     Выходит из ближайшего цикла или switch — break;
1938   Ветка EPrintStaleReferencesOptions::Error
1939   Ветка EPrintStaleReferencesOptions::Fatal
1940   Ветка default
1941     Записывает в Verbosity значение ELogVerbosity::Error
1942     Выходит из ближайшего цикла или switch — break;
1945 Вызывает UE_LOGF(LogLoad, Log, "Beginning reference chain search...")
1946 Перебор — for (UObject* Obj : ObjectsToFindReferencesTo)
1948   Вызывает UE_LOGF(LogLoad, Log, " - %ls", *Obj->GetFullName())
1951 Объявляет — EReferenceChainSearchMode SearchMode = EReferenceChainSearchMode::GCOnly;
1952 Если (!!(Options & EPrintStaleReferencesOptions::Minimal))
1954   Обновляет SearchMode операцией |= с EReferenceChainSearchMode::Minimal
1956 Иначе
1958   Обновляет SearchMode операцией |= с bAnyGarbage ? EReferenceChainSearchMode::ShortestToGarbage : EReferenceChainSearchMode::Shortest
1961 Объявляет — FReferenceChainSearch RefChainSearch(ObjectsToFindReferencesTo, SearchMode);
1962 Ветка препроцессора — #if ENABLE_GC_HISTORY
1964   Объявляет — FReferenceChainSearch HistorySearch(EReferenceChainSearchMode::ShortestToGarbage);
1967 Перебор — for (UObject* ObjectToFindReferencesTo : ObjectsToFindReferencesTo)
1969   Объявляет — FGCObjectInfo* OutGarbageObject = nullptr;
1970   Объявляет — FGCObjectInfo* OutReferencingObject = nullptr;
1972   Объявляет — bool bReferenceChainFound = PrintStaleReferenceChainsAndFindReferencingObjects(ObjectToFindReferencesTo, RefChainSearch, OutGarbageObject, OutReferencingObject, Verbosity);
1974   Объявляет — FString PathToCulprit;
1975   Объявляет — FString GarbageErrorMessage;
1976   Если (bReferenceChainFound)
1978     Записывает в PathToCulprit значение GetPathToStaleObjectReferencer(ObjectToFindReferencesTo, RefChainSearch)
1979     Объявляет — FString GarbageObjectName = OutGarbageObject ? OutGarbageObject->GetFullName() : ObjectToFindReferencesTo->GetFullName();
1980     Вызывает checkf(OutReferencingObject || HasGarbageCollectionKeepFlags(OutGarbageObject ? OutGarbageObject : OutReferencingObject), TEXT("No object referencing %s found even though we have a valid reference chain"), *ObjectToFindReferencesTo->GetPathName())
1981     Записывает в GarbageErrorMessage значение FString::Printf(TEXT("Object %s is being referenced by %s"), *GarbageObjectName, OutReferencingObject ? *OutReferencingObject->GetFullName() : (HasGarbageCollectionKeepFlags(OutGarbageObject) ? TEXT("GarbageCollectionKeepFlags") : TEXT("NULL")))
1984   Ветка препроцессора — #if ENABLE_GC_HISTORY
1985     Операция — else { FGCSnapshot* LastGCSnapshot = FGCHistory::Get().GetLastSnapshot()
1988     Если (LastGCSnapshot)
1990       Вызывает UE_LOGF(LogLoad, Log, "Looking for references to %ls in the last GC run history...", *ObjectToFindReferencesTo->GetFullName())
1992       Вызывает HistorySearch.PerformSearchFromGCSnapshot(ObjectsToFindReferencesTo, *LastGCSnapshot)
1994       Записывает в OutGarbageObject значение nullptr
1995       Записывает в OutReferencingObject значение nullptr
1996       Записывает в bReferenceChainFound значение PrintStaleReferenceChainsAndFindReferencingObjects(ObjectToFindReferencesTo, HistorySearch, OutGarbageObject, OutReferencingObject, Verbosity)
1997       Если (bReferenceChainFound)
1999         Записывает в bReferenceChainFound значение true
2000         Записывает в PathToCulprit значение GetPathToStaleObjectReferencer(ObjectToFindReferencesTo, HistorySearch)
2001         Объявляет — FString GarbageObjectName = OutGarbageObject ? OutGarbageObject->GetFullName() : ObjectToFindReferencesTo->GetFullName();
2002         Вызывает checkf(OutReferencingObject || HasGarbageCollectionKeepFlags(OutGarbageObject ? OutGarbageObject : OutReferencingObject), TEXT("No object referencing %s found even though we have a valid reference chain"), *ObjectToFindReferencesTo->GetPathName())
2003         Записывает в GarbageErrorMessage значение FString::Printf(TEXT("Garbage object %s was previously being referenced by %s"), *GarbageObjectName, OutReferencingObject ? *OutReferencingObject->GetFullName() : TEXT("NULL"))
2006     Фрагмент с неоднозначным синтаксисом — }
2009   Если (!bReferenceChainFound)
2011     Если (OutGarbageObject)
2013       Записывает в GarbageErrorMessage значение FString::Printf(TEXT("Garbage object %s is not referenced so it may have a flag set that's preventing it from being destroyed (see log for details)"), *OutGarbageObject->GetFullName())
2014       Записывает в PathToCulprit значение OutGarbageObject->GetFullName()
2016     Иначе
2018       Записывает в GarbageErrorMessage значение TEXT("However it's not referenced by any object. It may have a flag set that's preventing it from being destroyed (see log for details)")
2022   Вызывает Paths.Add(PathToCulprit)
2024   Ветка препроцессора — #if DO_ENSURE
2025     Если ((Options & EPrintStaleReferencesOptions::Ensure) == EPrintStaleReferencesOptions::Ensure)
2027       Вызывает ensureAlwaysMsgf(false, TEXT("Old %s not cleaned up by GC! %s:") LINE_TERMINATOR TEXT("%s"), *ObjectToFindReferencesTo->GetFullName(), *GarbageErrorMessage, *PathToCulprit)
2032     Фрагмент с неоднозначным синтаксисом — else
2034   Если (Verbosity == ELogVerbosity::Fatal)
2036     Вызывает UE_LOG(LogLoad, Fatal, TEXT("Old %s not cleaned up by GC! %s:") LINE_TERMINATOR TEXT("%s"), *ObjectToFindReferencesTo->GetFullName(), *GarbageErrorMessage, *PathToCulprit)
2041   Иначе
2043     Вызывает GLog->CategorizedLogf(TEXT("LogLoad"), Verbosity, TEXT("Old %s not cleaned up by GC! %s:") LINE_TERMINATOR TEXT("%s"), *ObjectToFindReferencesTo->GetFullName(), *GarbageErrorMessage, *PathToCulprit)
2050 Если ((Options & EPrintStaleReferencesOptions::Fatal) == EPrintStaleReferencesOptions::Fatal)
2055   Вызывает UE_LOG(LogLoad, Error, TEXT("====Fatal World Leaks====") LINE_TERMINATOR TEXT("Logging first error, check logs for additional information") LINE_TERMINATOR TEXT("%s") TEXT("====End Fatal World Leaks====") LINE_TERMINATOR, Paths.Num() ? *Paths[0] : TEXT("No paths to leaked objects found!"))
2061   Вызывает UE_LOGF(LogLoad, Fatal, "Crashing due to uobject leaks (world leaks). See log above for details.")
2064 Возвращает Paths
```

<a id="sym-1246497"></a>

## FReferenceToken::GetDescription

Source/Runtime/CoreUObject/Private/UObject/ReferenceToken.cpp, строка 18 · function

```
FString FReferenceToken::GetDescription() const
```

AST · строки 18–53

```
20 Выбор ветви — switch (GetType())
22   Ветка EReferenceTokenType::None
23     Возвращает FString("None")
24   Ветка EReferenceTokenType::Barrier
25     Возвращает FString("Barrier")
26   Ветка EReferenceTokenType::Object
27     Возвращает AsObject()->GetFullName()
28   Ветка EReferenceTokenType::GCObjectInfo
29     Возвращает AsGCObjectInfo()->GetFullName()
30   Ветка EReferenceTokenType::GCObject
32     Объявляет — FGCObject* GCObject = AsGCObject();
33     Возвращает GCObject ? GCObject->GetReferencerName() : TEXT("Unknown")
35   Ветка EReferenceTokenType::VerseCell
36   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
37     Возвращает AsVerseCell()->DebugName()
38     Ветка препроцессора — #else
39       Вызывает unimplemented()
40       Возвращает FString()
42   Ветка EReferenceTokenType::GCVerseCellInfo
43   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
44     Возвращает AsGCVerseCellInfo()->GetDebugName().ToString()
45     Ветка препроцессора — #else
46       Вызывает unimplemented()
47       Возвращает FString()
49   Ветка default
50     Вызывает unimplemented()
51     Возвращает FString()
```

<a id="sym-1246498"></a>

## FReferenceToken::GetDescription

Source/Runtime/CoreUObject/Private/UObject/ReferenceToken.cpp, строка 55 · function

```
FString FReferenceToken::GetDescription(FName PropertyName,const TCHAR * DefaultPropertyName) const
```

AST · строки 55–58

```
57 Возвращает FString::Printf(TEXT("%s->%s"), *GetDescription(), PropertyName != NAME_None ? *PropertyName.ToString() : DefaultPropertyName)
```

<a id="sym-1246499"></a>

## FReferenceToken::GetMemberName

Source/Runtime/CoreUObject/Private/UObject/ReferenceToken.cpp, строка 60 · function

```
FString FReferenceToken::GetMemberName(UE::GC::FMemberId & MemberId) const
```

AST · строки 60–74

```
62 Выбор ветви — switch (GetType())
64   Ветка EReferenceTokenType::Object
66     Объявляет — UObject* Object = AsObject();
67     Объявляет — UClass* Class = Object ? Object->GetClass() : nullptr;
68     Возвращает Class ? GetMemberDebugInfo(Class->ReferenceSchema.Get(), MemberId).Name.ToString() : TEXT("N/A")
71   Ветка default
72     Возвращает TEXT("N/A")
```

<a id="sym-1246500"></a>

## FAllReferencesProcessor::FAllReferencesProcessor

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 20 · function

```
FAllReferencesProcessor::FAllReferencesProcessor(const TSparseSet<UObject * > & InPotentiallyReferencedObjects,EReferencerFinderFlags InFlags,TSparseSet<UObject * > & OutReferencingObjects)
```

AST · строки 20–25

```
21 Инициализирует — : PotentiallyReferencedObjects(InPotentiallyReferencedObjects) , ReferencingObjects(OutReferencingObjects) , Flags(InFlags)
24 Пустое тело функции.
```

<a id="sym-1246501"></a>

## FAllReferencesProcessor::HandleTokenStreamObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 26 · function

```
void FAllReferencesProcessor::HandleTokenStreamObjectReference(FGCArrayStruct & ObjectsToSerializeStruct,UObject * ReferencingObject,UObject * & Object,UE::GC::FTokenId,EGCTokenType,bool)
```

AST · строки 26–46

```
28 Если (!ReferencingObject)
30   Записывает в ReferencingObject значение ObjectsToSerializeStruct.GetReferencingObject()
32 Если (Object && ReferencingObject && Object != ReferencingObject)
34   Если (PotentiallyReferencedObjects.Contains(Object))
36     Если ((Flags & EReferencerFinderFlags::SkipInnerReferences) != EReferencerFinderFlags::None)
38       Если (ReferencingObject->IsIn(Object))
40         Завершает вызов без значения
43     Вызывает ReferencingObjects.Add(ReferencingObject)
```

<a id="sym-1246502"></a>

## FAllReferencesCollector::MarkWeakObjectReferenceForClearing

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 60 · function

```
bool FAllReferencesCollector::MarkWeakObjectReferenceForClearing(UObject ** WeakReference,UObject * ReferenceOwner)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-1246503"></a>

## FReferencerFinder::NotifyRegistrationComplete

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 78 · function

```
void FReferencerFinder::NotifyRegistrationComplete()
```

Выполняет присваивание GUObjectRegistrationComplete из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в GUObjectRegistrationComplete значение true
```

<a id="sym-1246504"></a>

## UE::Private::FReferencerFinderArchive::FReferencerFinderArchive

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 96 · function

```
UE::Private::FReferencerFinderArchive::FReferencerFinderArchive(const TSparseSet<UObject * > & InTargets,bool bInSkipInnerReferences)
```

AST · строки 96–114

```
97 Инициализирует — : FArchiveUObject() , Targets(InTargets) , bDoesReferenceAnyTargets(false) , bSkipInnerReferences(bInSkipInnerReferences)
102 Вызывает SetIsSaving(true)
103 Вызывает SetShouldSkipCompilingAssets(true)
104 Вызывает SetWantBinaryPropertySerialization(true)
105 Вызывает SetUseUnversionedPropertySerialization(true)
106 Вызывает SetShouldSkipUpdateCustomVersion(true)
111 Записывает в ArIsModifyingWeakAndStrongReferences значение true
112 Записывает в ArIsObjectReferenceCollector значение true
113 Записывает в ArShouldSkipBulkData значение true
```

<a id="sym-1246505"></a>

## UE::Private::FReferencerFinderArchive::SearchForReferencesToTargets

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 118 · function

```
bool UE::Private::FReferencerFinderArchive::SearchForReferencesToTargets(UObject * Obj)
```

AST · строки 118–129

```
120 Вызывает checkSlow(Obj)
121 Записывает в CurrentObject значение Obj
122 Записывает в bDoesReferenceAnyTargets значение false
126 Вызывает Obj->GetClass()->SerializeBin(*this, Obj)
128 Возвращает bDoesReferenceAnyTargets
```

<a id="sym-1246506"></a>

## UE::Private::FReferencerFinderArchive::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 133 · function

```
bool UE::Private::FReferencerFinderArchive::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 133–133

```
133 Возвращает false
```

<a id="sym-1246507"></a>

## UE::Private::FReferencerFinderArchive::IsIgnoringTransient

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 134 · function

```
bool UE::Private::FReferencerFinderArchive::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 134–134

```
134 Возвращает false
```

<a id="sym-1246508"></a>

## UE::Private::FReferencerFinderArchive::HandleObjectReference

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 135 · function

```
void UE::Private::FReferencerFinderArchive::HandleObjectReference(UObject * & InObject,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 135–142

```
137 Если (InObject != nullptr && Targets.Contains(InObject) )
140   Вызывает ProcessTargetObject(InObject)
```

<a id="sym-1246509"></a>

## UE::Private::FReferencerFinderArchive::operator <<

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 145 · function

```
FArchive & UE::Private::FReferencerFinderArchive::operator <<(UObject * & ObjRef)
```

Границы Ctags · строки 145–154

```
147 Если (ObjRef != nullptr && Targets.Contains(ObjRef) )
150   Вызывает ProcessTargetObject(ObjRef)
153 Возвращает *this
```

<a id="sym-1246510"></a>

## UE::Private::FReferencerFinderArchive::ProcessTargetObject

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 156 · function

```
void UE::Private::FReferencerFinderArchive::ProcessTargetObject(UObject * Object)
```

AST · строки 156–164

```
158 Если (bSkipInnerReferences && CurrentObject->IsIn(Object))
160   Завершает вызов без значения
163 Записывает в bDoesReferenceAnyTargets значение true
```

<a id="sym-1246511"></a>

## UE::Private::GetAllReferencersIncludingWeak

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 167 · function

```
TArray<UObject * > UE::Private::GetAllReferencersIncludingWeak(const TSparseSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,const bool bSkipInnerReferences)
```

AST · строки 167–254

```
171 Вызывает GUObjectArray.LockInternalArray()
173 Объявляет — const int32 MaxNumberOfObjects = GUObjectArray.GetObjectArrayNum();
174 Объявляет — const int32 NumThreads = GetNumCollectReferenceWorkers();
175 Объявляет — const int32 NumberOfObjectsPerThread = (MaxNumberOfObjects / NumThreads) + 1;
178 Объявляет — TUniquePtr<TSparseSet<UObject*>[]> ThreadResultsAlloc = MakeUnique<TSparseSet<UObject*>[]>(NumThreads);
179 Объявляет — TArrayView<TSparseSet<UObject*>> ThreadResults(ThreadResultsAlloc.Get(), NumThreads);
181 Вызывает ParallelFor(NumThreads, [&Referencees, ObjectsToIgnore, &ThreadResults, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects, bSkipInnerReferences](int32 ThreadIndex) { const EReferencerFinderFlags Flags = bSkipInnerReferences ? EReferencerFinderFlags::SkipInnerReferences : EReferencerFinderFlags::None; FReferencerFinderArchive ReferenceFinderArchive(Referencees, bSkipInnerReferences); TSparseSet<UObject*>& ThreadResult = ThreadResults[ThreadIndex]; TArray<UObject*> ObjectsToSearch; ObjectsToSearch.Reserve(NumberOfObjectsPerThread); // Process the block of objects assigned to this thread: const int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread; const int32 EndIndex = FMath::Min(FirstObjectIndex + NumberOfObjectsPerThread, MaxNumberOfObjects); for (int32 Index = FirstObjectIndex; Index < EndIndex; ++Index) { FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[Index]; // Skip any objects still being deserialized because it is not safe to access them until they are constructed correctly. if (!ObjectItem.GetObject() || ObjectItem.IsUnreachable() || ObjectItem.HasAnyFlags(EInternalObjectFlags::AsyncLoadingPhase1)) { continue; } UObject* PotentialReferencer = static_cast<UObject*>(ObjectItem.GetObject()); if(!IsValid(PotentialReferencer)) { continue; } const bool bIsIgnored = ObjectsToIgnore && ObjectsToIgnore->Contains(PotentialReferencer); const bool bIsReferencee = Referencees.Contains(PotentialReferencer); if ( bIsIgnored || bIsReferencee ) { continue; } // We could skip this for objects with no reflected object references // as mostly this is redundant to the faster path below (but both are // mostly going to return false so no speedup reversing the order) if (ReferenceFinderArchive.SearchForReferencesToTargets(PotentialReferencer)) { ThreadResult.Add(PotentialReferencer); } else { ObjectsToSearch.Add(PotentialReferencer); } } FAllReferencesProcessor Processor(Referencees, Flags, ThreadResult); FGCArrayStruct ArrayStruct; ArrayStruct.SetInitialObjectsUnpadded(ObjectsToSearch); { FGCScopeGuard GCGuard; CollectReferences(Processor, ArrayStruct); } }, (GUObjectRegistrationComplete && GAllowParallelReferenceCollection) ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
245 Вызывает GUObjectArray.UnlockInternalArray()
247 Объявляет — TArray<UObject*> FinalResult;
248 Перебор — for(const TSparseSet<UObject*>& ThreadResult : ThreadResults)
250   Вызывает FinalResult.Append(ThreadResult.Array())
253 Возвращает FinalResult
```

<a id="sym-1246512"></a>

## UE::Private::GetAllReferencersIncludingWeak::__anon76638dab0102

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 189 · function

```
UE::Private::GetAllReferencersIncludingWeak::__anon76638dab0102(int32 ThreadIndex)
```

Лямбда AST · строки 189–241

```
182 Захват лямбды — [&Referencees, ObjectsToIgnore, &ThreadResults, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects, bSkipInnerReferences]
190 Объявляет — const EReferencerFinderFlags Flags = bSkipInnerReferences ? EReferencerFinderFlags::SkipInnerReferences : EReferencerFinderFlags::None;
191 Объявляет — FReferencerFinderArchive ReferenceFinderArchive(Referencees, bSkipInnerReferences);
192 Объявляет — TSparseSet<UObject*>& ThreadResult = ThreadResults[ThreadIndex];
193 Объявляет — TArray<UObject*> ObjectsToSearch;
194 Вызывает ObjectsToSearch.Reserve(NumberOfObjectsPerThread)
197 Объявляет — const int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread;
198 Объявляет — const int32 EndIndex = FMath::Min(FirstObjectIndex + NumberOfObjectsPerThread, MaxNumberOfObjects);
199 Цикл — for (int32 Index = FirstObjectIndex; Index < EndIndex; ++Index)
201   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[Index];
203   Если (!ObjectItem.GetObject() || ObjectItem.IsUnreachable() || ObjectItem.HasAnyFlags(EInternalObjectFlags::AsyncLoadingPhase1))
205     Переходит к следующей итерации — continue;
207   Объявляет — UObject* PotentialReferencer = static_cast<UObject*>(ObjectItem.GetObject());
209   Если (!IsValid(PotentialReferencer))
211     Переходит к следующей итерации — continue;
214   Объявляет — const bool bIsIgnored = ObjectsToIgnore && ObjectsToIgnore->Contains(PotentialReferencer);
215   Объявляет — const bool bIsReferencee = Referencees.Contains(PotentialReferencer);
216   Если ( bIsIgnored || bIsReferencee )
218     Переходит к следующей итерации — continue;
224   Если (ReferenceFinderArchive.SearchForReferencesToTargets(PotentialReferencer))
226     Вызывает ThreadResult.Add(PotentialReferencer)
228   Иначе
230     Вызывает ObjectsToSearch.Add(PotentialReferencer)
234 Объявляет — FAllReferencesProcessor Processor(Referencees, Flags, ThreadResult);
235 Объявляет — FGCArrayStruct ArrayStruct;
236 Вызывает ArrayStruct.SetInitialObjectsUnpadded(ObjectsToSearch)
238 Объявляет — FGCScopeGuard GCGuard;
239 Вызывает CollectReferences(Processor, ArrayStruct)
```

<a id="sym-1246513"></a>

## UE::Private::GetAllReferencersExcludingWeak

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 256 · function

```
TArray<UObject * > UE::Private::GetAllReferencersExcludingWeak(const TSparseSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,const EReferencerFinderFlags Flags)
```

AST · строки 256–321

```
261 Объявляет — TArray<UObject*> Ret;
262 Объявляет — FCriticalSection ResultCritical;
265 Вызывает GUObjectArray.LockInternalArray()
267 Объявляет — const int32 MaxNumberOfObjects = GUObjectArray.GetObjectArrayNum();
268 Объявляет — const int32 NumThreads = GetNumCollectReferenceWorkers();
269 Объявляет — const int32 NumberOfObjectsPerThread = (MaxNumberOfObjects / NumThreads) + 1;
271 Вызывает ParallelFor(NumThreads, [&Referencees, ObjectsToIgnore, &ResultCritical, &Ret, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects, Flags](int32 ThreadIndex) { TSparseSet<UObject*> ThreadResult; FAllReferencesProcessor Processor(Referencees, Flags, ThreadResult); TArray<UObject*> ObjectsToSerialize; ObjectsToSerialize.Reserve(NumberOfObjectsPerThread); const int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread; const int32 EndIndex = FMath::Min(FirstObjectIndex + NumberOfObjectsPerThread, MaxNumberOfObjects); for (int32 Index = FirstObjectIndex; Index < EndIndex; ++Index) { FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[Index]; if (ObjectItem.GetObject() && !ObjectItem.IsUnreachable()) { UObject* PotentialReferencer = static_cast<UObject*>(ObjectItem.GetObject()); if (ObjectsToIgnore && ObjectsToIgnore->Contains(PotentialReferencer)) { continue; } if (!Referencees.Contains(PotentialReferencer)) { ObjectsToSerialize.Add(PotentialReferencer); } } } FGCArrayStruct ArrayStruct; ArrayStruct.SetInitialObjectsUnpadded(ObjectsToSerialize); { // Since ReferenceCollector is configured to automatically assemble reference token streams // for classes that require it, make sure GC is locked because UClass::AssembleReferenceTokenStream requires it FGCScopeGuard GCGuard; // Now check if any of the potential referencers is referencing any of the referencees CollectReferences(Processor, ArrayStruct); } if (ThreadResult.Num()) { // We found objects referencing some of the referencees so add them to the final results array FScopeLock ResultLock(&ResultCritical); Ret.Append(ThreadResult.Array()); } }, (GUObjectRegistrationComplete && GAllowParallelReferenceCollection) ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
319 Вызывает GUObjectArray.UnlockInternalArray()
320 Возвращает Ret
```

<a id="sym-1246514"></a>

## UE::Private::GetAllReferencersExcludingWeak::__anon76638dab0202

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 272 · function

```
UE::Private::GetAllReferencersExcludingWeak::__anon76638dab0202(int32 ThreadIndex)
```

Лямбда AST · строки 272–316

```
271 Захват лямбды — [&Referencees, ObjectsToIgnore, &ResultCritical, &Ret, NumberOfObjectsPerThread, NumThreads, MaxNumberOfObjects, Flags]
273 Объявляет — TSparseSet<UObject*> ThreadResult;
274 Объявляет — FAllReferencesProcessor Processor(Referencees, Flags, ThreadResult);
275 Объявляет — TArray<UObject*> ObjectsToSerialize;
276 Вызывает ObjectsToSerialize.Reserve(NumberOfObjectsPerThread)
278 Объявляет — const int32 FirstObjectIndex = ThreadIndex * NumberOfObjectsPerThread;
279 Объявляет — const int32 EndIndex = FMath::Min(FirstObjectIndex + NumberOfObjectsPerThread, MaxNumberOfObjects);
281 Цикл — for (int32 Index = FirstObjectIndex; Index < EndIndex; ++Index)
283   Объявляет — FUObjectItem& ObjectItem = GUObjectArray.GetObjectItemArrayUnsafe()[Index];
284   Если (ObjectItem.GetObject() && !ObjectItem.IsUnreachable())
286     Объявляет — UObject* PotentialReferencer = static_cast<UObject*>(ObjectItem.GetObject());
287     Если (ObjectsToIgnore && ObjectsToIgnore->Contains(PotentialReferencer))
289       Переходит к следующей итерации — continue;
292     Если (!Referencees.Contains(PotentialReferencer))
294       Вызывает ObjectsToSerialize.Add(PotentialReferencer)
299 Объявляет — FGCArrayStruct ArrayStruct;
300 Вызывает ArrayStruct.SetInitialObjectsUnpadded(ObjectsToSerialize)
305 Объявляет — FGCScopeGuard GCGuard;
307 Вызывает CollectReferences(Processor, ArrayStruct)
310 Если (ThreadResult.Num())
313   Объявляет — FScopeLock ResultLock(&ResultCritical);
314   Вызывает Ret.Append(ThreadResult.Array())
```

<a id="sym-1246515"></a>

## UE::Private::GetAllReferencers

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 332 · function

```
TArray<UObject * > UE::Private::GetAllReferencers(const TSparseSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,EReferencerFinderFlags Flags)
```

AST · строки 332–360

```
335 Если (Referencees.Num() == 0)
337   Возвращает TArray<UObject*>()
340 Объявляет — const bool bSkipWeakReferences = (Flags & EReferencerFinderFlags::SkipWeakReferences) != EReferencerFinderFlags::None;
342 Объявляет — const bool bSkipInnerReferences = (Flags & EReferencerFinderFlags::SkipInnerReferences) != EReferencerFinderFlags::None;
344 Если (!bSkipWeakReferences && UE::Private::GUseSerializeToFindWeakReferencers)
346   Возвращает UE::Private::GetAllReferencersIncludingWeak( Referencees, ObjectsToIgnore, bSkipInnerReferences )
352 Иначе
354   Возвращает UE::Private::GetAllReferencersExcludingWeak( Referencees, ObjectsToIgnore, Flags )
```

<a id="sym-1246516"></a>

## FReferencerFinder::GetAllReferencers

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 363 · function

```
TArray<UObject * > FReferencerFinder::GetAllReferencers(const TArray<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,EReferencerFinderFlags Flags)
```

AST · строки 363–367

```
366 Возвращает UE::Private::GetAllReferencers(TSparseSet<UObject*>(Referencees), ObjectsToIgnore, Flags)
```

<a id="sym-1246517"></a>

## FReferencerFinder::GetAllReferencers

Source/Runtime/CoreUObject/Private/UObject/ReferencerFinder.cpp, строка 369 · function

```
TArray<UObject * > FReferencerFinder::GetAllReferencers(const TSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,EReferencerFinderFlags Flags)
```

AST · строки 369–378

```
372 Объявляет — TSparseSet<UObject*> AsSparse;
373 Перебор — for(UObject* Obj: Referencees)
375   Вызывает AsSparse.Add(Obj)
377 Возвращает UE::Private::GetAllReferencers(AsSparse, ObjectsToIgnore, Flags)
```

<a id="sym-1246518"></a>

## FReferencerInformation::FReferencerInformation

Source/Runtime/CoreUObject/Private/UObject/ReferencerInformation.cpp, строка 6 · function

```
FReferencerInformation::FReferencerInformation(UObject * inReferencer,int32 InReferences,const TArray<const FProperty * > & InProperties)
```

AST · строки 6–9

```
7 Инициализирует — : Referencer(inReferencer), TotalReferences(InReferences), ReferencingProperties(InProperties)
8 Пустое тело функции.
```

<a id="sym-1246519"></a>

## FReferencerInformation::FReferencerInformation

Source/Runtime/CoreUObject/Private/UObject/ReferencerInformation.cpp, строка 11 · function

```
FReferencerInformation::FReferencerInformation(UObject * inReferencer)
```

AST · строки 11–14

```
12 Инициализирует — : Referencer(inReferencer), TotalReferences(0)
13 Пустое тело функции.
```

<a id="sym-1246520"></a>

## FReferencerInformationList::FReferencerInformationList

Source/Runtime/CoreUObject/Private/UObject/ReferencerInformation.cpp, строка 16 · function

```
FReferencerInformationList::FReferencerInformationList()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1246521"></a>

## FReferencerInformationList::FReferencerInformationList

Source/Runtime/CoreUObject/Private/UObject/ReferencerInformation.cpp, строка 19 · function

```
FReferencerInformationList::FReferencerInformationList(const TArray<FReferencerInformation> & InternalRefs,const TArray<FReferencerInformation> & ExternalRefs)
```

AST · строки 19–22

```
20 Инициализирует — : InternalReferences(InternalRefs), ExternalReferences(ExternalRefs)
21 Пустое тело функции.
```

<a id="sym-1246522"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteExec)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1246523"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 30 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnTransactionQueuedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246524"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 31 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnTransactionStartingDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246525"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 32 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnTransactionCompletedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246526"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 33 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnTransactionAbortedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246527"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 34 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnTransactionReleasedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246528"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 36 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnRegionBeginDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246529"></a>

## UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 37 · prototype

```
UE::RemoteExecutor::DEFINE_REMOTE_EXECUTOR_DELEGATE(OnRegionEndDelegate)
```

[Одноимённые определения макроса](macros.md#macro-444)

<a id="sym-1246530"></a>

## UE::RemoteExecutor::EnumToString

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 40 · function

```
const TCHAR * UE::RemoteExecutor::EnumToString(ERemoteExecutorAbortReason AbortReason)
```

AST · строки 40–55

```
42 Выбор ветви — switch (AbortReason)
44   Ветка ERemoteExecutorAbortReason::Unspecified
45     Возвращает TEXT("Unspecified")
46   Ветка ERemoteExecutorAbortReason::RequiresDependencies
47     Возвращает TEXT("RequiresDependencies")
48   Ветка ERemoteExecutorAbortReason::AbandonWork
49     Возвращает TEXT("AbandonWork")
50   Ветка default
51     Вызывает checkf(false, TEXT("EnumToString: Unknown abort reason"))
52     Выходит из ближайшего цикла или switch — break;
53 Операция — ;
54 Возвращает TEXT("")
```

<a id="sym-1246531"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 58 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteTransactionId & Id)
```

Границы Ctags · строки 58–62

```
60 Операция — Ar << Id.Id
61 Возвращает Ar
```

<a id="sym-1246532"></a>

## FRemoteExecutorWorkList::Reset

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 75 · function

```
void FRemoteExecutorWorkList::Reset()
```

AST · строки 75–82

```
77 Записывает в bWorking значение false
78 Записывает в Name значение FName{}
79 Записывает в Priority значение FRemoteWorkPriority{}
80 Записывает в bIsTransactional значение false
81 Вызывает PendingWork.Empty()
```

<a id="sym-1246533"></a>

## FRemoteExecutor::FRemoteExecutor

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 133 · prototype

```
FRemoteExecutor::FRemoteExecutor()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1246534"></a>

## FRemoteExecutor::FRemoteExecutor

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 135 · function

```
FRemoteExecutor::FRemoteExecutor(FRemoteServerId InLocalServerId,FRemoteExecutorDelegates * InDelegates)
```

AST · строки 135–139

```
136 Инициализирует — : LocalServerId(InLocalServerId) , Delegates(InDelegates)
138 Пустое тело функции.
```

<a id="sym-1246535"></a>

## FRemoteExecutor::~FRemoteExecutor

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 141 · function

```
FRemoteExecutor::~FRemoteExecutor()
```

AST · строки 141–148

```
143 Перебор — for (FRemoteSubsystemBase* Subsystem : Subsystems)
145   Операция — delete Subsystem
147 Вызывает Subsystems.Empty()
```

<a id="sym-1246536"></a>

## FRemoteExecutor::GetLocalServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 150 · function

```
FRemoteServerId FRemoteExecutor::GetLocalServerId() const
```

AST · строки 150–150

```
150 Возвращает LocalServerId
```

<a id="sym-1246537"></a>

## FRemoteExecutor::HasPendingWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 152 · function

```
bool FRemoteExecutor::HasPendingWork() const
```

AST · строки 152–158

```
154 Возвращает PendingWorks.Num() > 0 || PendingMigrationWorks.Num() > 0 || PendingWorkLists.Num() > 0 || ActiveRemoteMultiServerCommitRequestId.IsValid()
```

<a id="sym-1246538"></a>

## FRemoteExecutor::RegisterSubsystem

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 185 · function

```
void FRemoteExecutor::RegisterSubsystem(FRemoteSubsystemBase * Subsystem)
```

Передаёт управление Subsystems.Add с аргументами Subsystem. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Subsystems.Add(Subsystem)
```

<a id="sym-1246539"></a>

## FRemoteExecutor::ActivateSubsystemsForTesting

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 190 · function

```
void FRemoteExecutor::ActivateSubsystemsForTesting()
```

AST · строки 190–196

```
192 Перебор — for (FRemoteSubsystemBase* Subsystem : Subsystems)
194   Вызывает Subsystem->ActivateForTesting()
```

<a id="sym-1246540"></a>

## FRemoteExecutor::DeactivateSubsystemsForTesting

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 198 · function

```
void FRemoteExecutor::DeactivateSubsystemsForTesting()
```

AST · строки 198–204

```
200 Перебор — for (FRemoteSubsystemBase* Subsystem : Subsystems)
202   Вызывает Subsystem->DeactivateForTesting()
```

<a id="sym-1246541"></a>

## FRemoteExecutor::GenerateNextTransactionId

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 206 · function

```
FRemoteTransactionId FRemoteExecutor::GenerateNextTransactionId()
```

AST · строки 206–210

```
208 Объявляет — uint32 RawRequestId = NextTransactionRequestId++;
209 Возвращает FRemoteTransactionId((RawRequestId++ % 0x800000u) + 1000u)
```

<a id="sym-1246542"></a>

## FRemoteExecutor::GenerateNextUniqueId

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 212 · function

```
uint32 FRemoteExecutor::GenerateNextUniqueId()
```

AST · строки 212–220

```
215 Объявляет — uint32 UniqueIdMask = (1u << (32 - REMOTE_OBJECT_SERVER_ID_BIT_SIZE)) - 1;
217 Объявляет — uint32 UniqueId = (NextUniqueId++) & UniqueIdMask;
218 Обновляет UniqueId операцией |= с LocalServerId.GetIdNumber() << (32 - REMOTE_OBJECT_SERVER_ID_BIT_SIZE)
219 Возвращает UniqueId
```

<a id="sym-1246543"></a>

## FRemoteExecutor::EnqueueWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 222 · function

```
void FRemoteExecutor::EnqueueWork(FName InWorkName,FRemoteWorkPriority InWorkPriority,bool bIsTransactional,int32 InWorkListIndex,TUniqueFunction<void (void)> && InWork)
```

AST · строки 222–236

```
224 Объявляет — FRemoteExecutorWork& NewWork = InWorkPriority.GetWorkType() == ERemoteWorkType::Normal ? PendingWorks.Emplace_GetRef() : PendingMigrationWorks.Emplace_GetRef();
225 Записывает в NewWork.Name значение InWorkName
226 Записывает в NewWork.Priority значение InWorkPriority
227 Записывает в NewWork.Work значение MoveTemp(InWork)
228 Записывает в NewWork.bIsTransactional значение bIsTransactional
229 Записывает в NewWork.RequestId значение GenerateNextTransactionId()
230 Записывает в NewWork.WorkListIndex значение InWorkListIndex
232 Если (bIsTransactional)
234   Вызывает UE::RemoteExecutor::OnTransactionQueuedDelegate.Broadcast(NewWork.RequestId, NewWork.Name)
```

<a id="sym-1246544"></a>

## FRemoteExecutor::EnqueueWorkList

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 238 · function

```
void FRemoteExecutor::EnqueueWorkList(FName WorkName,FRemoteWorkPriority InWorkPriority,bool bIsTransactional,TArray<TUniqueFunction<void (void)>> && InWorkList)
```

AST · строки 238–246

```
240 Объявляет — FRemoteExecutorWorkList& NewWorkList = PendingWorkLists.Emplace_GetRef();
242 Записывает в NewWorkList.Name значение WorkName
243 Записывает в NewWorkList.Priority значение InWorkPriority
244 Записывает в NewWorkList.bIsTransactional значение bIsTransactional
245 Записывает в NewWorkList.PendingWork значение MoveTemp(InWorkList)
```

<a id="sym-1246545"></a>

## FRemoteExecutor::EnqueueNextWorkFromList

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 250 · function

```
void FRemoteExecutor::EnqueueNextWorkFromList(int32 WorkListIndex)
```

AST · строки 250–263

```
252 Если (WorkListIndex != INDEX_NONE)
254   Объявляет — FRemoteExecutorWorkList& WorkList = PendingWorkLists[WorkListIndex];
255   Вызывает check(WorkList.bWorking)
257   Если (WorkList.PendingWork.Num() > 0)
259     Вызывает EnqueueWork(WorkList.Name, WorkList.Priority, WorkList.bIsTransactional, WorkListIndex, MoveTemp(WorkList.PendingWork[0]))
260     Вызывает WorkList.PendingWork.RemoveAt(0, EAllowShrinking::No)
```

<a id="sym-1246546"></a>

## FRemoteExecutor::ConditionallyPumpNetwork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 265 · function

```
void FRemoteExecutor::ConditionallyPumpNetwork(bool bForcePumpNetwork)
```

AST · строки 265–287

```
267 Если (GRemoteExecutorNewNetPumpBehavior)
270   Объявляет — bool bUnconditionallyPumpNetwork = bForcePumpNetwork || bShouldPumpNetwork;
273   Если (GRemoteExecutorForcedNetPumpIterationCount && !bUnconditionallyPumpNetwork)
275     Операция — IterationsSinceNetworkPump++
276     Записывает в bUnconditionallyPumpNetwork значение (IterationsSinceNetworkPump % GRemoteExecutorForcedNetPumpIterationCount) == 0
279   Если (bUnconditionallyPumpNetwork)
282     Записывает в IterationsSinceNetworkPump значение 0
283     Записывает в bShouldPumpNetwork значение false
284     Вызывает Delegates->TickNetworkDelegate.ExecuteIfBound()
```

<a id="sym-1246547"></a>

## FRemoteExecutor::ExecutePendingWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 291 · function

```
void FRemoteExecutor::ExecutePendingWork()
```

AST с фрагментами · строки 291–423

```
293 Вызывает check(ExecutingWork == nullptr)
295 Если ((PendingWorks.Num() > 0) || (PendingWorkLists.Num() > 0) || (PendingMigrationWorks.Num() > 0))
297   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork BEGIN with %d work items, %d migration items and %d work lists", PendingWorks.Num(), PendingMigrationWorks.Num(), PendingWorkLists.Num())
300 Объявляет — auto EnqueueFirstWorkFromList = [this](int32 WorkListIndex) -> void { if (WorkListIndex != INDEX_NONE) { FRemoteExecutorWorkList& WorkList = PendingWorkLists[WorkListIndex]; // is bWorking is already true then we already have work enqueued from this list if (!WorkList.bWorking) { WorkList.bWorking = true; if (WorkList.PendingWork.Num() > 0) { EnqueueWork(WorkList.Name, WorkList.Priority, WorkList.bIsTransactional, WorkListIndex, MoveTemp(WorkList.PendingWork[0])); WorkList.PendingWork.RemoveAt(0, EAllowShrinking::No); } } } };
320 Объявляет — double LastStallPrintTime = FPlatformTime::Seconds();
322 Цикл — for (int32 LocalIterationNumber = 0; ; LocalIterationNumber++)
324   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResumeExecutePendingWork)
326   Объявляет — double Now = FPlatformTime::Seconds();
327   Объявляет — bool bPrintStall = false;
329   Ветка препроцессора — #if !UE_BUILD_SHIPPING && !NO_LOGGING
330     Объявляет — ELogVerbosity::Type InitialLogVerbosity = LogRemoteExec.GetVerbosity();
331     Операция — ON_SCOPE_EXIT { LogRemoteExec.SetVerbosity(InitialLogVerbosity); }
336     Объявляет — constexpr int32 MaxIterationsBeforeStall = 100000;
337     Если (LocalIterationNumber >= MaxIterationsBeforeStall && !(LocalIterationNumber % MaxIterationsBeforeStall))
339       Записывает в bPrintStall значение true
340       Вызывает UE_SET_LOG_VERBOSITY(LogRemoteExec, VeryVerbose)
344   Если ((Now - LastStallPrintTime) > 1.0)
346     Записывает в LastStallPrintTime значение Now
347     Записывает в bPrintStall значение true
350   Если (!GRemoteExecutorNewNetPumpBehavior)
353     Вызывает Delegates->TickNetworkDelegate.ExecuteIfBound()
357   Если (ActiveRemoteMultiServerCommitRequestId.IsValid())
359     Вызывает check(ActiveRemoteMultiServerCommitServerId.IsValid())
360     Вызывает check(ActiveRemoteMultiServerCommitPriority.IsValid())
362     Если (bPrintStall)
364       Вызывает UE_LOGF(LogRemoteExec, Verbose, "ExecutePendingWork[LocalIter %d] Waiting on handling remote multi server commit %ls %ls", LocalIterationNumber, *ActiveRemoteMultiServerCommitServerId.ToString(), *ActiveRemoteMultiServerCommitRequestId.ToString())
372     Если (GRemoteExecutorNewNetPumpBehavior)
374       Записывает в IterationsSinceNetworkPump значение 0
375       Вызывает Delegates->TickNetworkDelegate.ExecuteIfBound()
378     Переходит к следующей итерации — continue;
382   Цикл — for (int32 WorkListIndex = 0; WorkListIndex < PendingWorkLists.Num(); WorkListIndex++)
384     Вызывает EnqueueFirstWorkFromList(WorkListIndex)
388   Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
390     Объявляет — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
391     Вызывает Subsystem->TickSubsystem()
397   Если (PendingWorks.Num() == 0 && PendingMigrationWorks.Num() == 0)
399     Выходит из ближайшего цикла или switch — break;
404   Объявляет — const bool bForcePumpNetwork = (LocalIterationNumber > 0);
405   Вызывает ConditionallyPumpNetwork(bForcePumpNetwork)
408   Вызывает ExecutePendingWork(PendingMigrationWorks, LastStallPrintTime)
409   Вызывает ExecutePendingWork(PendingWorks, LastStallPrintTime)
411   Если (bSingleStepModeForTesting)
413     Выходит из ближайшего цикла или switch — break;
417 Если (!HasPendingWork())
419   Вызывает PendingWorkLists.Empty()
420   Записывает в AbortReason значение UE::RemoteExecutor::ERemoteExecutorAbortReason::Unspecified
421   Вызывает AbortReasonDescription.Reset()
```

<a id="sym-1246548"></a>

## FRemoteExecutor::ExecutePendingWork::__anon0a6f31ed0102

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 301 · function

```
void FRemoteExecutor::ExecutePendingWork::__anon0a6f31ed0102(int32 WorkListIndex)
```

Лямбда AST · строки 301–318

```
300 Захват лямбды — [this]
302 Если (WorkListIndex != INDEX_NONE)
304   Объявляет — FRemoteExecutorWorkList& WorkList = PendingWorkLists[WorkListIndex];
307   Если (!WorkList.bWorking)
309     Записывает в WorkList.bWorking значение true
311     Если (WorkList.PendingWork.Num() > 0)
313       Вызывает EnqueueWork(WorkList.Name, WorkList.Priority, WorkList.bIsTransactional, WorkListIndex, MoveTemp(WorkList.PendingWork[0]))
314       Вызывает WorkList.PendingWork.RemoveAt(0, EAllowShrinking::No)
```

<a id="sym-1246549"></a>

## FRemoteExecutor::ExecutePendingWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 427 · function

```
void FRemoteExecutor::ExecutePendingWork(TArray<FRemoteExecutorWork> & WorksToExecute,double & LastStallPrintTime)
```

Текст тела в диапазоне Ctags · строки 427–856

```
429 Условие в исходнике — if (UE_LOG_ACTIVE(LogRemoteExec, VeryVerbose))
431 Строка реализации — UE_CLOGF(WorksToExecute.Num() > 0, LogRemoteExec, VeryVerbose, "ExecutePendingWork Entries: ");
433 Цикл — for (int32 PendingWorkIndex = 0; PendingWorkIndex < WorksToExecute.Num(); PendingWorkIndex++)
435 Строка реализации — FRemoteExecutorWork& PendingWork = WorksToExecute[PendingWorkIndex];
437 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "   PendingWork[%d] '%ls' RequestId %ls %ls",
438 Строка реализации — PendingWorkIndex,
439 Строка реализации — *PendingWork.Name.ToString(),
440 Строка реализации — *PendingWork.RequestId.ToString(),
441 Строка реализации — *PendingWork.Priority.ToString());
445 Строка реализации — bool bPrintStall = false;
448 Цикл — for (int32 PendingWorkIndex = 0; PendingWorkIndex < WorksToExecute.Num(); )
450 Строка реализации — check(ExecutingWork == nullptr);
451 Строка реализации — TGuardValue<FRemoteExecutorWork*> ExecutingWorkSave(ExecutingWork, &WorksToExecute[PendingWorkIndex]);
452 Строка реализации — check(ExecutingWork);
454 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : Executing request %ls %ls --",
455 Строка реализации — *ExecutingWork->RequestId.ToString(),
456 Строка реализации — *ExecutingWork->Name.ToString(),
457 Строка реализации — *ExecutingWork->Priority.ToString()); // -V522
459 Условие в исходнике — if (ExecutingWork->bIsTransactional)
461 Условие в исходнике — if (!ExecutingWork->bRequestCreated)
464 Строка реализации — ExecutingWork->bRequestCreated = true;
466 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
468 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
469 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : Creating request[%ls]",
470 Строка реализации — *ExecutingWork->RequestId.ToString(),
471 Строка реализации — Subsystem->NameForDebug());
472 Строка реализации — Subsystem->CreateRequest(ExecutingWork->RequestId, ExecutingWork->Priority);
474 Строка реализации — Subsystem->SetActiveRequest(ExecutingWork->RequestId);
476 Строка реализации — Subsystem->BeginRequest();
479 Альтернативная ветвь — else
481 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
483 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
484 Строка реализации — Subsystem->SetActiveRequest(ExecutingWork->RequestId);
488 Строка реализации — double Now = FPlatformTime::Seconds();
489 Условие в исходнике — if ((Now - LastStallPrintTime) > 1.0)
491 Строка реализации — LastStallPrintTime = Now;
492 Строка реализации — bPrintStall = true;
496 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
498 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
499 Строка реализации — Subsystem->TickRequest();
502 Строка реализации — int32 SubsystemReadyCount = 0;
503 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
505 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
506 Условие в исходнике — if (Subsystem->AreDependenciesSatisfied())
508 Строка реализации — SubsystemReadyCount++;
510 Альтернативная ветвь — else
512 Условие в исходнике — if (bPrintStall)
514 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : subsystem %ls not ready...",
515 Строка реализации — *ExecutingWork->RequestId.ToString(),
516 Строка реализации — Subsystem->NameForDebug());
521 Условие в исходнике — if (SubsystemReadyCount != Subsystems.Num())
523 Условие в исходнике — if (bPrintStall)
525 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : %d of %d subsystems not ready...",
526 Строка реализации — *ExecutingWork->RequestId.ToString(),
527 Строка реализации — Subsystems.Num() - SubsystemReadyCount, Subsystems.Num());
530 Строка реализации — PendingWorkIndex++;
531 Строка реализации — continue;
535 Строка реализации — TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(ExecutingWork->Name)
537 Строка реализации — FRemoteTransactionId RequestId = ExecutingWork->RequestId;
538 Строка реализации — UE::RemoteExecutor::OnTransactionStartingDelegate.Broadcast(RequestId, ExecutingWork->Name);
539 Строка реализации — AutoRTFM::ETransactionResult WorkTransactResult =
540 Строка реализации — AutoRTFM::Transact(
541 Строка реализации — [this]()
543 Строка реализации — UE_AUTORTFM_OPEN
545 Строка реализации — AbortReason = UE::RemoteExecutor::ERemoteExecutorAbortReason::Unspecified;
546 Строка реализации — AbortReasonDescription.Reset();
547 Строка реализации — ExecutingWork->NumAbortsRequested = 0;
549 Строка реализации — ExecutingWork->ExecutionAttempts++;
554 Строка реализации — const uint32 ExecutionAttempts = ExecutingWork->ExecutionAttempts;
555 Строка реализации — UE_AUTORTFM_ONABORT(ExecutionAttempts, this)
557 Строка реализации — constexpr uint32 MaxExecutionAttemptsBeforeLivelockWarning = 500;
558 Условие в исходнике — if ((ExecutionAttempts >= MaxExecutionAttemptsBeforeLivelockWarning) && (ExecutionAttempts % MaxExecutionAttemptsBeforeLivelockWarning) == 0)
560 Строка реализации — UE_LOGF(LogRemoteExec, Display, "vvv Transaction Aborted %u Times. Dumping Callstack. vvv", ExecutionAttempts);
561 Строка реализации — FDebug::DumpStackTraceToLog(ELogVerbosity::Display);
562 Строка реализации — UE_LOGF(LogRemoteExec, Display, "^^^ Transaction Aborted %u Times ^^^", ExecutionAttempts);
566 Строка реализации — ExecutingWork->Work();
569 Условие в исходнике — if (ExecutingWork->NumAbortsRequested > 0)
571 Строка реализации — UE_LOGF(LogRemoteExec, Warning, "We ended a transaction marked for abort. We expected to abort before this point (%d abort requests).", ExecutingWork->NumAbortsRequested);
572 Строка реализации — AutoRTFM::AbortTransaction();
574 Альтернативная ветвь — else
576 Строка реализации — ensureMsgf(AbortReason == UE::RemoteExecutor::ERemoteExecutorAbortReason::Unspecified && AbortReasonDescription.IsEmpty(), TEXT("RemoteExecutor: AbortReason %s specified during transaction without aborting"), *AbortReasonDescription);
579 Условие в исходнике — if (ExecutingWork->bRequiresMultiServerCommit)
581 Строка реализации — TRACE_CPUPROFILER_EVENT_SCOPE(MultiServerCommit)
587 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : STARTING multi-server commit because %ls",
588 Строка реализации — *ExecutingWork->RequestId.ToString(),
589 Строка реализации — *ExecutingWork->RequiresMultiServerCommitReason);
591 Строка реализации — check(!MultiServerCommitRequestId.IsValid());
592 Строка реализации — check(MultiServerCommitReadyServers.Num() == 0);
593 Строка реализации — check(bMultiServerCommitRequiresAbort == false);
595 Строка реализации — UE_AUTORTFM_OPEN
597 Строка реализации — MultiServerCommitRequestId = ExecutingWork->RequestId;
598 Строка реализации — bMultiServerCommitRequiresAbort = false;
602 Строка реализации — TArray<FRemoteServerId> MultiServerCommitRemoteServers;
603 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
605 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : BeginMultiServerCommit subsystem %d...",
606 Строка реализации — *ExecutingWork->RequestId.ToString(),
607 Строка реализации — SubsystemIndex);
609 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
610 Строка реализации — Subsystem->BeginMultiServerCommit(MultiServerCommitRemoteServers);
613 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : BeginMultiServerCommit DONE (%d servers)",
614 Строка реализации — *ExecutingWork->RequestId.ToString(),
615 Строка реализации — MultiServerCommitRemoteServers.Num());
617 Цикл — for (FRemoteServerId ServerId : MultiServerCommitRemoteServers)
619 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : BeginMultiServerCommit server %ls",
620 Строка реализации — *ExecutingWork->RequestId.ToString(),
621 Строка реализации — *ServerId.ToString());
625 Строка реализации — UE_AUTORTFM_OPEN
627 Строка реализации — Delegates->BeginMultiServerCommitDelegate.ExecuteIfBound(ExecutingWork->RequestId, ExecutingWork->Priority, MultiServerCommitRemoteServers);
631 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
633 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : ExecuteMultiServerCommit subsystem %d...",
634 Строка реализации — *ExecutingWork->RequestId.ToString(),
635 Строка реализации — SubsystemIndex);
637 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
638 Строка реализации — Subsystem->ExecuteMultiServerCommit();
641 Строка реализации — UE_AUTORTFM_OPEN
645 Строка реализации — Delegates->ReadyMultiServerCommitDelegate.ExecuteIfBound(ExecutingWork->RequestId, MultiServerCommitRemoteServers);
649 Строка реализации — double LastPrintTime = FPlatformTime::Seconds();
651 Цикл — for (;;)
653 Строка реализации — double Now = FPlatformTime::Seconds();
654 Условие в исходнике — if ((Now - LastPrintTime) > 1.0)
656 Строка реализации — LastPrintTime = Now;
657 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : WAITING for multi-server commit...",
658 Строка реализации — *ExecutingWork->RequestId.ToString());
661 Условие в исходнике — if (MultiServerCommitRemoteServers.Num() == MultiServerCommitReadyServers.Num())
665 Строка реализации — UE_AUTORTFM_OPEN
667 Строка реализации — MultiServerCommitRemoteServers.Sort();
668 Строка реализации — MultiServerCommitReadyServers.Sort();
671 Цикл — for (int32 ServerIndex = 0; ServerIndex < MultiServerCommitRemoteServers.Num(); ServerIndex++)
673 Строка реализации — FRemoteServerId ServerId = MultiServerCommitRemoteServers[ServerIndex];
674 Строка реализации — FRemoteServerId ReadyServerId = MultiServerCommitReadyServers[ServerIndex];
676 Условие в исходнике — if (ServerId != ReadyServerId)
678 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : Multi-server commit expected server %ls but got %ls",
679 Строка реализации — *ExecutingWork->RequestId.ToString(),
680 Строка реализации — *ServerId.ToString(),
681 Строка реализации — *ReadyServerId.ToString());
684 Строка реализации — check(ServerId == ReadyServerId);
687 Условие в исходнике — if (bMultiServerCommitRequiresAbort)
689 Строка реализации — UE_LOGF(LogRemoteExec, Verbose, "ExecutePendingWork[%ls] : Multi-server commit ALL servers READY, but we are flagged with ABORT",
690 Строка реализации — *ExecutingWork->RequestId.ToString());
692 Строка реализации — UE_AUTORTFM_OPEN
694 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
696 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
697 Строка реализации — Subsystem->AbortMultiServerCommit();
701 Строка реализации — Delegates->AbandonMultiServerCommitDelegate.ExecuteIfBound(ExecutingWork->RequestId, MultiServerCommitRemoteServers);
703 Строка реализации — MultiServerCommitRequestId = FRemoteTransactionId::Invalid();
704 Строка реализации — MultiServerCommitReadyServers.Reset();
705 Строка реализации — bMultiServerCommitRequiresAbort = false;
708 Строка реализации — using namespace UE::RemoteExecutor;
709 Строка реализации — AbortCurrentTransaction(EAbortTransactionBehavior::Immediately, ERemoteExecutorAbortReason::RequiresDependencies, TEXT("bMultiServerCommitRequiresAbort"));
711 Возвращает — return;
713 Альтернативная ветвь — else
716 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : Multi-server commit ALL servers READY, COMMITTING",
717 Строка реализации — *ExecutingWork->RequestId.ToString());
719 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
721 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
722 Строка реализации — Subsystem->CommitMultiServerCommit();
725 Строка реализации — break;
729 Строка реализации — UE_AUTORTFM_OPEN
731 Строка реализации — Delegates->TickNetworkDelegate.ExecuteIfBound();
735 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : DONE with multi-server commit", *ExecutingWork->RequestId.ToString());
737 Строка реализации — UE_AUTORTFM_OPEN
739 Строка реализации — MultiServerCommitRequestId = FRemoteTransactionId::Invalid();
740 Строка реализации — MultiServerCommitReadyServers.Reset();
741 Строка реализации — bMultiServerCommitRequiresAbort = false;
744 Строка реализации — UE_AUTORTFM_OPEN
747 Строка реализации — Delegates->EndMultiServerCommitDelegate.ExecuteIfBound(ExecutingWork->RequestId, MultiServerCommitRemoteServers);
750 Строка реализации — });
752 Строка реализации — bool bWorkComplete = false;
753 Строка реализации — bool bWorkTransactionAborted = false;
755 Условие в исходнике — if (WorkTransactResult == AutoRTFM::ETransactionResult::AbortedByRequest)
757 Строка реализации — using namespace UE::RemoteExecutor;
759 Строка реализации — UE_LOGF(LogRemoteExec, Verbose, "ExecutePendingWork[%ls] (%ls): Attempt %u ABORTED. Reason: %ls (%ls)",
760 Строка реализации — *ExecutingWork->RequestId.ToString(),
761 Строка реализации — *ExecutingWork->Name.ToString(),
762 Строка реализации — ExecutingWork->ExecutionAttempts,
763 Строка реализации — EnumToString(AbortReason),
764 Строка реализации — *AbortReasonDescription);
766 Строка реализации — bWorkTransactionAborted = true;
767 Строка реализации — UE::RemoteExecutor::OnTransactionAbortedDelegate.Broadcast(RequestId, ExecutingWork->ExecutionAttempts, AbortReasonDescription);
769 Условие в исходнике — if (AbortReason == ERemoteExecutorAbortReason::AbandonWork) // -V547
771 Строка реализации — bWorkComplete = true;
773 Альтернативная ветвь — else
775 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
777 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
778 Строка реализации — Subsystem->TickAbortedRequest();
782 Альтернативная ветвь — else
784 Строка реализации — check(AbortReason == UE::RemoteExecutor::ERemoteExecutorAbortReason::Unspecified);
786 Строка реализации — UE_CLOGF(ExecutingWork->ExecutionAttempts > 1, LogRemoteExec, Verbose, "ExecutePendingWork[%ls] (%ls): COMPLETED after %u attempts",
787 Строка реализации — *ExecutingWork->RequestId.ToString(),
788 Строка реализации — *ExecutingWork->Name.ToString(),
789 Строка реализации — ExecutingWork->ExecutionAttempts);
791 Строка реализации — UE_CLOGF(ExecutingWork->ExecutionAttempts == 1, LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] (%ls): COMPLETED (first attempt)",
792 Строка реализации — *ExecutingWork->RequestId.ToString(),
793 Строка реализации — *ExecutingWork->Name.ToString());
795 Строка реализации — UE::RemoteExecutor::OnTransactionCompletedDelegate.Broadcast(RequestId, ExecutingWork->ExecutionAttempts);
797 Строка реализации — bWorkComplete = true;
800 Условие в исходнике — if (bWorkComplete)
802 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
804 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
805 Строка реализации — UE_LOGF(LogRemoteExec, VeryVerbose, "ExecutePendingWork[%ls] : End request[%ls]",
806 Строка реализации — *ExecutingWork->RequestId.ToString(),
807 Строка реализации — Subsystem->NameForDebug());
808 Строка реализации — Subsystem->EndRequest(!bWorkTransactionAborted);
809 Строка реализации — Subsystem->ClearActiveRequest();
812 Цикл — for (int32 SubsystemIndex = 0; SubsystemIndex < Subsystems.Num(); SubsystemIndex++)
814 Строка реализации — FRemoteSubsystemBase* Subsystem = Subsystems[SubsystemIndex];
815 Строка реализации — Subsystem->DestroyRequest(ExecutingWork->RequestId);
818 Строка реализации — UE::RemoteExecutor::OnTransactionReleasedDelegate.Broadcast(ExecutingWork->RequestId);
821 Строка реализации — EnqueueNextWorkFromList(ExecutingWork->WorkListIndex);
822 Строка реализации — WorksToExecute.RemoveAt(PendingWorkIndex, EAllowShrinking::No);
824 Альтернативная ветвь — else
827 Строка реализации — PendingWorkIndex++;
830 Альтернативная ветвь — else
832 Строка реализации — UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(ExecutingWork->Name);
835 Строка реализации — ExecutingWork->Work();
838 Строка реализации — EnqueueNextWorkFromList(ExecutingWork->WorkListIndex);
839 Строка реализации — WorksToExecute.RemoveAt(PendingWorkIndex, EAllowShrinking::No);
841 Строка реализации — UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT(""));
848 Условие в исходнике — if (ActiveRemoteMultiServerCommitRequestId.IsValid())
850 Строка реализации — break;
854 Строка реализации — ConditionallyPumpNetwork(false);
```

<a id="sym-1246550"></a>

## FRemoteExecutor::ExecutePendingWork::__anon0a6f31ed0202

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 542 · function

```
FRemoteExecutor::ExecutePendingWork::__anon0a6f31ed0202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1246550)

<a id="sym-1246551"></a>

## ExecuteTransactionalInternal

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 862 · function

```
void ExecuteTransactionalInternal(FName WorkName,FRemoteWorkPriority InWorkPriority,const TFunctionRef<void (void)> & InWork)
```

AST · строки 862–879

```
864 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
865   Вызывает check(!AutoRTFM::IsClosed())
867   Если (GRemoteExecutor)
869     Вызывает GRemoteExecutor->EnqueueWork(WorkName, InWorkPriority, true, INDEX_NONE, [&InWork]() { InWork(); })
870     Вызывает UE::RemoteExecutor::ExecutePendingWork()
872   Иначе
874     Вызывает InWork()
876   Ветка препроцессора — #else
877     Вызывает InWork()
```

<a id="sym-1246552"></a>

## ExecuteTransactionalInternal::__anon0a6f31ed0302

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 869 · function

```
ExecuteTransactionalInternal::__anon0a6f31ed0302()
```

Лямбда AST · строки 869–869

```
869 Захват лямбды — [&InWork]
869 Вызывает InWork()
```

<a id="sym-1246553"></a>

## UE::RemoteExecutor::CreateRemoteExecutor

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 883 · function

```
FRemoteExecutor * UE::RemoteExecutor::CreateRemoteExecutor(FRemoteServerId LocalServerId,FRemoteExecutorDelegates * Delegates)
```

AST · строки 883–887

```
885 Записывает в GRemoteExecutor значение new FRemoteExecutor(LocalServerId, Delegates)
886 Возвращает GRemoteExecutor
```

<a id="sym-1246554"></a>

## UE::RemoteExecutor::DestroyRemoteExecutor

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 889 · function

```
void UE::RemoteExecutor::DestroyRemoteExecutor(FRemoteExecutor * Executor)
```

AST · строки 889–897

```
891 Если (GRemoteExecutor == Executor)
893   Записывает в GRemoteExecutor значение nullptr
896 Операция — delete Executor
```

<a id="sym-1246555"></a>

## UE::RemoteExecutor::SetRemoteExecutorForTesting

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 899 · function

```
void UE::RemoteExecutor::SetRemoteExecutorForTesting(FRemoteExecutor * Executor)
```

AST · строки 899–911

```
901 Если (GRemoteExecutor)
903   Вызывает GRemoteExecutor->DeactivateSubsystemsForTesting()
906 Записывает в GRemoteExecutor значение Executor
907 Если (GRemoteExecutor)
909   Вызывает GRemoteExecutor->ActivateSubsystemsForTesting()
```

<a id="sym-1246556"></a>

## UE::RemoteExecutor::SetSingleStepModeForTesting

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 913 · function

```
void UE::RemoteExecutor::SetSingleStepModeForTesting(bool bEnable)
```

AST · строки 913–917

```
915 Вызывает check(GRemoteExecutor)
916 Записывает в GRemoteExecutor->bSingleStepModeForTesting значение bEnable
```

<a id="sym-1246557"></a>

## UE::RemoteExecutor::FSpeculationExecutionScope::FSpeculationExecutionScope

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 919 · function

```
UE::RemoteExecutor::FSpeculationExecutionScope::FSpeculationExecutionScope()
```

AST · строки 919–925

```
921 Если (GRemoteExecutor && GRemoteExecutorAllowSpeculationMode)
923   Операция — ++GRemoteExecutor->SpeculationModeScopeCount
```

<a id="sym-1246558"></a>

## UE::RemoteExecutor::FSpeculationExecutionScope::~FSpeculationExecutionScope

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 927 · function

```
UE::RemoteExecutor::FSpeculationExecutionScope::~FSpeculationExecutionScope()
```

AST · строки 927–951

```
929 Если (GRemoteExecutor)
931   Если (GRemoteExecutorAllowSpeculationMode)
933     Операция — --GRemoteExecutor->SpeculationModeScopeCount
934     Вызывает check(GRemoteExecutor->SpeculationModeScopeCount >= 0)
936   Иначе
938     Записывает в GRemoteExecutor->SpeculationModeScopeCount значение 0
941   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
942     Если (GRemoteExecutor->SpeculationModeScopeCount == 0)
944       Если (GRemoteExecutor->ExecutingWork && GRemoteExecutor->ExecutingWork->NumAbortsRequested)
946         Вызывает AutoRTFM::AbortTransaction()
```

<a id="sym-1246559"></a>

## UE::RemoteExecutor::IsRemoteExecutorActive

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 953 · function

```
bool UE::RemoteExecutor::IsRemoteExecutorActive()
```

Результат определяет оператор != для левого операнда GRemoteExecutor и правого операнда nullptr.

AST · строки 953–956

```
955 Возвращает GRemoteExecutor != nullptr
```

<a id="sym-1246560"></a>

## UE::RemoteExecutor::IsSpeculationMode

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 958 · function

```
bool UE::RemoteExecutor::IsSpeculationMode()
```

AST · строки 958–962

```
960 Вызывает check(GRemoteExecutor && GRemoteExecutor->SpeculationModeScopeCount >= 0)
961 Возвращает GRemoteExecutor && GRemoteExecutorAllowSpeculationMode && (GRemoteExecutor->SpeculationModeScopeCount > 0)
```

<a id="sym-1246561"></a>

## UE::RemoteExecutor::RegisterRemoteSubsystem

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 964 · function

```
void UE::RemoteExecutor::RegisterRemoteSubsystem(FRemoteExecutor * Executor,FRemoteSubsystemBase * Subsystem)
```

Передаёт управление Executor->RegisterSubsystem с аргументами Subsystem. Сам вызов записан как отдельная инструкция.

AST · строки 964–967

```
966 Вызывает Executor->RegisterSubsystem(Subsystem)
```

<a id="sym-1246562"></a>

## UE::RemoteExecutor::NotifyNetworkIsWaiting

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 969 · function

```
void UE::RemoteExecutor::NotifyNetworkIsWaiting()
```

Выполняет присваивание GRemoteExecutor->bShouldPumpNetwork из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 969–972

```
971 Записывает в GRemoteExecutor->bShouldPumpNetwork значение true
```

<a id="sym-1246563"></a>

## UE::RemoteExecutor::AbortCurrentTransaction

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 974 · function

```
void UE::RemoteExecutor::AbortCurrentTransaction(EAbortTransactionBehavior AbortBehavior,ERemoteExecutorAbortReason AbortReason,FStringView AbortDescription)
```

AST с фрагментами · строки 974–997

```
976 Вызывает check(AutoRTFM::IsTransactional())
978 Операция — UE_AUTORTFM_OPEN { GRemoteExecutor->AbortReason = AbortReason
981 Записывает в GRemoteExecutor->AbortReasonDescription значение AbortDescription
983 Объявляет — FRemoteExecutorWork* CurrentWorkItem = GRemoteExecutor->ExecutingWork;
984 Если (ensure(CurrentWorkItem))
986   Операция — CurrentWorkItem->NumAbortsRequested++
```

<a id="sym-1246564"></a>

## UE::RemoteExecutor::AbortTransactionRequiresDependencies

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 999 · function

```
void UE::RemoteExecutor::AbortTransactionRequiresDependencies(FStringView Description)
```

AST · строки 999–1003

```
1001 Объявляет — EAbortTransactionBehavior AbortBehavior = IsSpeculationMode() ? EAbortTransactionBehavior::BeforeCommit : EAbortTransactionBehavior::Immediately;
1002 Вызывает AbortCurrentTransaction(AbortBehavior, ERemoteExecutorAbortReason::RequiresDependencies, Description)
```

<a id="sym-1246565"></a>

## UE::RemoteExecutor::AbortTransactionAndAbandonWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1005 · function

```
void UE::RemoteExecutor::AbortTransactionAndAbandonWork(FStringView Description)
```

Передаёт управление AbortCurrentTransaction с аргументами EAbortTransactionBehavior::Immediately, ERemoteExecutorAbortReason::AbandonWork, Description. Сам вызов записан как отдельная инструкция.

AST · строки 1005–1008

```
1007 Вызывает AbortCurrentTransaction(EAbortTransactionBehavior::Immediately, ERemoteExecutorAbortReason::AbandonWork, Description)
```

<a id="sym-1246566"></a>

## UE::RemoteExecutor::TransactionRequiresMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1010 · function

```
void UE::RemoteExecutor::TransactionRequiresMultiServerCommit(FStringView Description)
```

AST · строки 1010–1024

```
1012 Если (!GRemoteExecutor)
1014   Завершает вызов без значения
1017 Если (GRemoteExecutor->ExecutingWork && !GRemoteExecutor->ExecutingWork->bRequiresMultiServerCommit)
1019   Записывает в GRemoteExecutor->ExecutingWork->bRequiresMultiServerCommit значение true
1020   Записывает в GRemoteExecutor->ExecutingWork->RequiresMultiServerCommitReason значение Description
1022   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "TransactionRequiresMultiServerCommit ACTIVATED because: %ls", *GRemoteExecutor->ExecutingWork->RequiresMultiServerCommitReason)
```

<a id="sym-1246567"></a>

## UE::RemoteExecutor::BeginRemoteMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1026 · function

```
void UE::RemoteExecutor::BeginRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId,FRemoteWorkPriority RequestPriority)
```

AST · строки 1026–1136

```
1028 Объявляет — bool bAcceptRequest = false;
1029 Объявляет — bool bAbortLocalCommit = false;
1031 Если (GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId.IsValid())
1033   Если (GRemoteExecutor->bActiveRemoteMultiServerCommitReady)
1036     Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "BeginRemoteMultiServerCommit %ls from %ls %ls DENYING because we are already READY with remote multi-server commit %ls %ls", *RequestId.ToString(), *ServerId.ToString(), *RequestPriority.ToString(), *GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId.ToString(), *GRemoteExecutor->ActiveRemoteMultiServerCommitPriority.ToString())
1043   Иначе
1043     Если (IsHigherPriority(RequestPriority, GRemoteExecutor->ActiveRemoteMultiServerCommitPriority))
1045       Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "BeginRemoteMultiServerCommit %ls from %ls %ls ACCEPTING because our remote multi-server commit %ls is lower priority %ls", *RequestId.ToString(), *ServerId.ToString(), *RequestPriority.ToString(), *GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId.ToString(), *GRemoteExecutor->ActiveRemoteMultiServerCommitPriority.ToString())
1052       Записывает в bAcceptRequest значение true
1054     Иначе
1056       Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "BeginRemoteMultiServerCommit %ls from %ls %ls DENYING because we are servicing higher priority remote multi-server commit %ls %ls", *RequestId.ToString(), *ServerId.ToString(), *RequestPriority.ToString(), *GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId.ToString(), *GRemoteExecutor->ActiveRemoteMultiServerCommitPriority.ToString())
1064 Иначе
1064   Если (GRemoteExecutor->MultiServerCommitRequestId.IsValid())
1067     Вызывает check(GRemoteExecutor->ExecutingWork)
1068     Если (IsHigherPriority(RequestPriority, GRemoteExecutor->ExecutingWork->Priority))
1070       Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "BeginRemoteMultiServerCommit %ls from %ls %ls ACCEPTING because our local multi-server commit %ls is lower priority %ls", *RequestId.ToString(), *ServerId.ToString(), *RequestPriority.ToString(), *GRemoteExecutor->MultiServerCommitRequestId.ToString(), *GRemoteExecutor->ExecutingWork->Priority.ToString())
1077       Записывает в bAcceptRequest значение true
1078       Записывает в bAbortLocalCommit значение true
1080     Иначе
1082       Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "BeginRemoteMultiServerCommit %ls from %ls %ls DENYING because we are locally in multi-server commit %ls %ls", *RequestId.ToString(), *ServerId.ToString(), *RequestPriority.ToString(), *GRemoteExecutor->MultiServerCommitRequestId.ToString(), *GRemoteExecutor->ExecutingWork->Priority.ToString())
1090   Иначе
1094     Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "BeginRemoteMultiServerCommit %ls %ls from %ls ACCEPTED", *RequestId.ToString(), *RequestPriority.ToString(), *ServerId.ToString())
1099     Записывает в bAcceptRequest значение true
1102 Если (bAcceptRequest)
1105   Если (GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId.IsValid())
1107     Вызывает GRemoteExecutor->Delegates->AbortRemoteMultiServerCommitDelegate.Execute(GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId, GRemoteExecutor->ActiveRemoteMultiServerCommitServerId)
1109     Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitServerId значение FRemoteServerId{}
1110     Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId значение FRemoteTransactionId::Invalid()
1111     Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitPriority значение FRemoteWorkPriority{}
1112     Записывает в GRemoteExecutor->bActiveRemoteMultiServerCommitReady значение false
1113     Вызывает GRemoteExecutor->ActiveRemoteMultiServerCommitDeferredActions.Reset()
1116   Вызывает check(!GRemoteExecutor->ActiveRemoteMultiServerCommitServerId.IsValid())
1117   Вызывает check(!GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId.IsValid())
1118   Вызывает check(!GRemoteExecutor->ActiveRemoteMultiServerCommitPriority.IsValid())
1119   Вызывает check(!GRemoteExecutor->bActiveRemoteMultiServerCommitReady)
1120   Вызывает check(GRemoteExecutor->ActiveRemoteMultiServerCommitDeferredActions.Num() == 0)
1122   Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitServerId значение ServerId
1123   Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId значение RequestId
1124   Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitPriority значение RequestPriority
1126 Иначе
1128   Вызывает GRemoteExecutor->Delegates->AbortRemoteMultiServerCommitDelegate.Execute(RequestId, ServerId)
1131 Если (bAbortLocalCommit)
1134   Записывает в GRemoteExecutor->bMultiServerCommitRequiresAbort значение true
```

<a id="sym-1246568"></a>

## UE::RemoteExecutor::EndRemoteMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1138 · function

```
void UE::RemoteExecutor::EndRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

AST · строки 1138–1155

```
1140 Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "EndRemoteMultiServerCommit : %ls %ls", *ServerId.ToString(), *RequestId.ToString())
1142 Вызывает check(GRemoteExecutor->ActiveRemoteMultiServerCommitServerId == ServerId)
1143 Вызывает check(GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId == RequestId)
1145 Перебор — for (TUniqueFunction<void()>& DeferredAction : GRemoteExecutor->ActiveRemoteMultiServerCommitDeferredActions)
1147   Вызывает DeferredAction()
1150 Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitServerId значение FRemoteServerId{}
1151 Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId значение FRemoteTransactionId::Invalid()
1152 Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitPriority значение FRemoteWorkPriority{}
1153 Записывает в GRemoteExecutor->bActiveRemoteMultiServerCommitReady значение false
1154 Вызывает GRemoteExecutor->ActiveRemoteMultiServerCommitDeferredActions.Reset()
```

<a id="sym-1246569"></a>

## UE::RemoteExecutor::AbandonRemoteMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1157 · function

```
void UE::RemoteExecutor::AbandonRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

AST · строки 1157–1174

```
1159 Если ((GRemoteExecutor->ActiveRemoteMultiServerCommitServerId == ServerId) && GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId == RequestId)
1162   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "AbandonRemoteMultiServerCommit : %ls %ls", *ServerId.ToString(), *RequestId.ToString())
1164   Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitServerId значение FRemoteServerId{}
1165   Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId значение FRemoteTransactionId::Invalid()
1166   Записывает в GRemoteExecutor->ActiveRemoteMultiServerCommitPriority значение FRemoteWorkPriority{}
1167   Записывает в GRemoteExecutor->bActiveRemoteMultiServerCommitReady значение false
1168   Вызывает GRemoteExecutor->ActiveRemoteMultiServerCommitDeferredActions.Reset()
1170 Иначе
1172   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "AbandonRemoteMultiServerCommit : %ls %ls IGNORING", *ServerId.ToString(), *RequestId.ToString())
```

<a id="sym-1246570"></a>

## UE::RemoteExecutor::EnqueueRemoteMultiServerCommitAction

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1176 · function

```
void UE::RemoteExecutor::EnqueueRemoteMultiServerCommitAction(FRemoteServerId ServerId,FRemoteTransactionId RequestId,TUniqueFunction<void ()> && Action)
```

AST · строки 1176–1194

```
1178 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1180   Если ((GRemoteExecutor->ActiveRemoteMultiServerCommitServerId == ServerId) && GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId == RequestId)
1183     Вызывает UE_LOGF(LogRemoteExec, Verbose, "EnqueueRemoteMultiServerCommitAction Enqueueing action from %ls request %ls", *ServerId.ToString(), *RequestId.ToString())
1185     Вызывает GRemoteExecutor->ActiveRemoteMultiServerCommitDeferredActions.Add(MoveTemp(Action))
1187   Иначе
1191     Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "EnqueueRemoteMultiServerCommitAction : IGNORING action from %ls request %ls", *ServerId.ToString(), *RequestId.ToString())
```

<a id="sym-1246571"></a>

## UE::RemoteExecutor::ReadyMultiServerCommitResponse

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1196 · function

```
void UE::RemoteExecutor::ReadyMultiServerCommitResponse(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

AST · строки 1196–1207

```
1198 Если (GRemoteExecutor->MultiServerCommitRequestId == RequestId)
1200   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "ReadyMultiServerCommitResponse got ready server: %ls", *ServerId.ToString())
1201   Вызывает GRemoteExecutor->MultiServerCommitReadyServers.Add(ServerId)
1203 Иначе
1205   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "ReadyMultiServerCommitResponse ignoring %ls because we are working on %ls", *RequestId.ToString(), *GRemoteExecutor->MultiServerCommitRequestId.ToString())
```

<a id="sym-1246572"></a>

## UE::RemoteExecutor::AbortMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1209 · function

```
void UE::RemoteExecutor::AbortMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

AST · строки 1209–1221

```
1211 Если (GRemoteExecutor->MultiServerCommitRequestId == RequestId)
1213   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "AbortMultiServerCommit got valid: %ls", *RequestId.ToString())
1214   Записывает в GRemoteExecutor->bMultiServerCommitRequiresAbort значение true
1215   Вызывает GRemoteExecutor->MultiServerCommitReadyServers.Add(ServerId)
1217 Иначе
1219   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "AbortMultiServerCommit ignoring %ls because we are working on %ls", *RequestId.ToString(), *GRemoteExecutor->MultiServerCommitRequestId.ToString())
```

<a id="sym-1246573"></a>

## UE::RemoteExecutor::ReadyRemoteMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1223 · function

```
void UE::RemoteExecutor::ReadyRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

AST · строки 1223–1238

```
1225 Если ((GRemoteExecutor->ActiveRemoteMultiServerCommitServerId == ServerId) && (GRemoteExecutor->ActiveRemoteMultiServerCommitRequestId == RequestId))
1228   Вызывает UE_LOGF(LogRemoteExec, VeryVerbose, "ReadyRemoteMultiServerCommit %ls from %ls", *RequestId.ToString(), *ServerId.ToString())
1230   Вызывает check(!GRemoteExecutor->bActiveRemoteMultiServerCommitReady)
1231   Записывает в GRemoteExecutor->bActiveRemoteMultiServerCommitReady значение true
1236   Вызывает GRemoteExecutor->Delegates->ReadyRemoteMultiServerCommitDelegate.Execute(RequestId, ServerId)
```

<a id="sym-1246574"></a>

## UE::RemoteExecutor::CreateRootWorkPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1240 · function

```
FRemoteWorkPriority UE::RemoteExecutor::CreateRootWorkPriority()
```

AST · строки 1240–1244

```
1242 Объявляет — FRemoteWorkPriority RootWorkPriority = FRemoteWorkPriority::CreateRootWorkPriority(GRemoteExecutor->GetLocalServerId());
1243 Возвращает RootWorkPriority
```

<a id="sym-1246575"></a>

## UE::RemoteExecutor::ExecutePendingWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1246 · function

```
void UE::RemoteExecutor::ExecutePendingWork()
```

AST · строки 1246–1252

```
1248 Если (GRemoteExecutor)
1250   Вызывает GRemoteExecutor->ExecutePendingWork()
```

<a id="sym-1246576"></a>

## UE::RemoteExecutor::HasPendingWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1254 · function

```
bool UE::RemoteExecutor::HasPendingWork()
```

AST · строки 1254–1261

```
1256 Если (GRemoteExecutor)
1258   Возвращает GRemoteExecutor->HasPendingWork()
1260 Возвращает false
```

<a id="sym-1246577"></a>

## UE::RemoteExecutor::ExecuteTransactionalWithExplicitPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1263 · function

```
void UE::RemoteExecutor::ExecuteTransactionalWithExplicitPriority(FName WorkName,FRemoteWorkPriority WorkPriority,const TFunctionRef<void (void)> & Work)
```

Передаёт управление ExecuteTransactionalInternal с аргументами WorkName, WorkPriority, Work. Сам вызов записан как отдельная инструкция.

AST · строки 1263–1266

```
1265 Вызывает ExecuteTransactionalInternal(WorkName, WorkPriority, Work)
```

<a id="sym-1246578"></a>

## UE::RemoteExecutor::ExecuteTransactional

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1268 · function

```
void UE::RemoteExecutor::ExecuteTransactional(FName WorkName,const TFunctionRef<void (void)> & Work)
```

AST · строки 1268–1279

```
1270 Если (GRemoteExecutor)
1272   Объявляет — FRemoteWorkPriority RootWorkPriority = FRemoteWorkPriority::CreateRootWorkPriority(GRemoteExecutor->GetLocalServerId());
1273   Вызывает ExecuteTransactionalWithExplicitPriority(WorkName, RootWorkPriority, Work)
1275 Иначе
1277   Вызывает Work()
```

<a id="sym-1246579"></a>

## UE::RemoteExecutor::EnqueueWorkWithExplicitPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1281 · function

```
void UE::RemoteExecutor::EnqueueWorkWithExplicitPriority(FName WorkName,FRemoteWorkPriority WorkPriority,bool bIsTransactional,TUniqueFunction<void (void)> && InWork)
```

AST · строки 1281–1295

```
1283 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
1284   Если (GRemoteExecutor)
1286     Вызывает GRemoteExecutor->EnqueueWork(WorkName, WorkPriority, bIsTransactional, INDEX_NONE, MoveTemp(InWork))
1288   Иначе
1290     Вызывает InWork()
1292   Ветка препроцессора — #else
1293     Вызывает InWork()
```

<a id="sym-1246580"></a>

## UE::RemoteExecutor::EnqueueWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1297 · function

```
void UE::RemoteExecutor::EnqueueWork(FName WorkName,bool bIsTransactional,TUniqueFunction<void (void)> && InWork)
```

AST · строки 1297–1308

```
1299 Если (GRemoteExecutor)
1301   Объявляет — FRemoteWorkPriority RootWorkPriority = FRemoteWorkPriority::CreateRootWorkPriority(GRemoteExecutor->GetLocalServerId());
1302   Вызывает EnqueueWorkWithExplicitPriority(WorkName, RootWorkPriority, bIsTransactional, MoveTemp(InWork))
1304 Иначе
1306   Вызывает InWork()
```

<a id="sym-1246581"></a>

## UE::RemoteExecutor::EnqueueMigrationWork

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1310 · function

```
void UE::RemoteExecutor::EnqueueMigrationWork(FName WorkName,TUniqueFunction<void (void)> && InWork)
```

AST · строки 1310–1321

```
1312 Если (GRemoteExecutor)
1314   Объявляет — FRemoteWorkPriority RootWorkPriority = FRemoteWorkPriority::CreateRootWorkPriority(GRemoteExecutor->GetLocalServerId(), ERemoteWorkType::Migration);
1315   Вызывает EnqueueWorkWithExplicitPriority(WorkName, RootWorkPriority, /*bIsTransactional=*/ true, MoveTemp(InWork))
1317 Иначе
1319   Вызывает InWork()
```

<a id="sym-1246582"></a>

## UE::RemoteExecutor::EnqueueWorkListWithExplicitPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1324 · function

```
void UE::RemoteExecutor::EnqueueWorkListWithExplicitPriority(FName WorkName,FRemoteWorkPriority WorkPriority,bool bIsTransactional,TArray<TUniqueFunction<void (void)>> && InWorkList)
```

AST с фрагментами · строки 1324–1342

```
1326 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1327   Если (GRemoteExecutor)
1329     Вызывает GRemoteExecutor->EnqueueWorkList(WorkName, WorkPriority, bIsTransactional, MoveTemp(InWorkList))
1331   Иначе
1333     Операция — #endif
1334     Цикл — for(int32 WorkIndex = 0; WorkIndex < InWorkList.Num(); WorkIndex++)
1336       Объявляет — const TUniqueFunction<void(void)>& Work = InWorkList[WorkIndex];
1337       Вызывает Work()
1339     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
```

<a id="sym-1246583"></a>

## UE::RemoteExecutor::EnqueueWorkList

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1344 · function

```
void UE::RemoteExecutor::EnqueueWorkList(FName WorkName,bool bIsTransactional,TArray<TUniqueFunction<void (void)>> && InWorkList)
```

AST с фрагментами · строки 1344–1363

```
1346 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1347   Если (GRemoteExecutor)
1349     Объявляет — FRemoteWorkPriority RootWorkPriority = FRemoteWorkPriority::CreateRootWorkPriority(GRemoteExecutor->GetLocalServerId());
1350     Вызывает EnqueueWorkListWithExplicitPriority(WorkName, RootWorkPriority, bIsTransactional, MoveTemp(InWorkList))
1352   Иначе
1354     Операция — #endif
1355     Цикл — for(int32 WorkIndex = 0; WorkIndex < InWorkList.Num(); WorkIndex++)
1357       Объявляет — const TUniqueFunction<void(void)>& Work = InWorkList[WorkIndex];
1358       Вызывает Work()
1360     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
```

<a id="sym-1246584"></a>

## EnumToString

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1367 · function

```
const TCHAR * EnumToString(ERemoteWorkType WorkType)
```

AST · строки 1367–1380

```
1369 Выбор ветви — switch (WorkType)
1371   Ветка ERemoteWorkType::Migration
1372     Возвращает TEXT("Migration")
1373   Ветка ERemoteWorkType::Normal
1374     Возвращает TEXT("Normal")
1375   Ветка default
1376     Вызывает checkf(false, TEXT("Unknown ERemoteWorkType %d"), (int32)WorkType)
1377     Выходит из ближайшего цикла или switch — break;
1379 Возвращает TEXT("")
```

<a id="sym-1246585"></a>

## FRemoteWorkPriority::ToString

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1382 · function

```
FString FRemoteWorkPriority::ToString() const
```

AST · строки 1382–1389

```
1384 Возвращает FString::Format(TEXT("[pri: type {0} rsi {1} depth {2} id {3} ]"), { EnumToString(GetWorkType()), *GetRootServerId().ToString(), GetWorkDepth(), GetUniqueId() })
```

<a id="sym-1246586"></a>

## FRemoteWorkPriority::CreateRootWorkPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1391 · function

```
FRemoteWorkPriority FRemoteWorkPriority::CreateRootWorkPriority(FRemoteServerId ServerId,ERemoteWorkType WorkType)
```

AST · строки 1391–1408

```
1393 Объявляет — FRemoteWorkPriority Result;
1395 Объявляет — uint64 RawWorkType = (uint64)WorkType;
1396 Объявляет — uint64 RawServerId = ServerId.GetIdNumber();
1397 Объявляет — uint64 RawWorkDepth = 0xFFull;
1398 Объявляет — uint64 RawUniqueId = GRemoteExecutor->GenerateNextUniqueId();
1400 Записывает в Result.PackedData значение PackPriority(RawWorkType, RawServerId, RawWorkDepth, RawUniqueId)
1402 Вызывает checkf(WorkType == Result.GetWorkType(), TEXT("Work type (%u) was not properly encoded (%d)"), (uint32)WorkType, (uint32)Result.GetWorkType())
1403 Вызывает checkf(ServerId == Result.GetRootServerId(), TEXT("Server id (%s) was not properly encoded (%s)"), *ServerId.ToString(), *Result.GetRootServerId().ToString())
1404 Вызывает checkf(RawWorkDepth == Result.GetWorkDepth(), TEXT("Work depth (%llu) was not properly encoded (%u)"), RawWorkDepth, Result.GetWorkDepth())
1405 Вызывает checkf(RawUniqueId == Result.GetUniqueId(), TEXT("Unique id (%llu) was not properly encoded (%u)"), RawUniqueId, Result.GetUniqueId())
1407 Возвращает Result
```

<a id="sym-1246587"></a>

## FRemoteWorkPriority::CreateDependentWorkPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1410 · function

```
FRemoteWorkPriority FRemoteWorkPriority::CreateDependentWorkPriority() const
```

AST · строки 1410–1427

```
1412 Объявляет — FRemoteWorkPriority Result;
1414 Объявляет — uint64 RawWorkType = (uint64)GetWorkType();
1415 Объявляет — uint64 RawServerId = GetRootServerId().GetIdNumber();
1416 Объявляет — uint64 RawWorkDepth = GetWorkDepth() - 1;
1417 Объявляет — uint64 RawUniqueId = GRemoteExecutor->GenerateNextUniqueId();
1419 Записывает в Result.PackedData значение PackPriority(RawWorkType, RawServerId, RawWorkDepth, RawUniqueId)
1421 Вызывает checkf(GetWorkType() == Result.GetWorkType(), TEXT("Work type (%u) was not properly encoded (%d)"), (uint32)GetWorkType(), (uint32)Result.GetWorkType())
1422 Вызывает checkf(GetRootServerId() == Result.GetRootServerId(), TEXT("Server id (%s) was not properly encoded (%s)"), *GetRootServerId().ToString(), *Result.GetRootServerId().ToString())
1423 Вызывает checkf(RawWorkDepth == Result.GetWorkDepth(), TEXT("Work depth (%llu) was not properly encoded (%u)"), RawWorkDepth, Result.GetWorkDepth())
1424 Вызывает checkf(RawUniqueId == Result.GetUniqueId(), TEXT("Unique id (%llu) was not properly encoded (%u)"), RawUniqueId, Result.GetUniqueId())
1426 Возвращает Result
```

<a id="sym-1246588"></a>

## IsHigherPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1430 · function

```
bool IsHigherPriority(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

Результат определяет оператор < для левого операнда Lhs.PackedData и правого операнда Rhs.PackedData.

AST · строки 1430–1433

```
1432 Возвращает Lhs.PackedData < Rhs.PackedData
```

<a id="sym-1246589"></a>

## IsEqualPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1435 · function

```
bool IsEqualPriority(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

AST · строки 1435–1439

```
1438 Возвращает !IsHigherPriority(Lhs, Rhs) && !IsHigherPriority(Rhs, Lhs)
```

<a id="sym-1246590"></a>

## IsHigherOrEqualPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1441 · function

```
bool IsHigherOrEqualPriority(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

AST · строки 1441–1444

```
1443 Возвращает IsHigherPriority(Lhs, Rhs) || IsEqualPriority(Lhs, Rhs)
```

<a id="sym-1246591"></a>

## operator ==

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1446 · function

```
bool operator ==(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

Результат определяет оператор == для левого операнда Lhs.PackedData и правого операнда Rhs.PackedData.

AST · строки 1446–1449

```
1448 Возвращает Lhs.PackedData == Rhs.PackedData
```

<a id="sym-1246592"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteExecutor.cpp, строка 1451 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteWorkPriority & Priority)
```

Границы Ctags · строки 1451–1455

```
1453 Операция — Ar << Priority.PackedData
1454 Возвращает Ar
```

<a id="sym-1246593"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteHeap,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1246594"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteHeap)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1246595"></a>

## DEFINE_REMOTE_HEAP_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 25 · prototype

```
DEFINE_REMOTE_HEAP_DELEGATE(UE::RemoteHeapSendLineDelegate)
```

[Одноимённые определения макроса](macros.md#macro-445)

<a id="sym-1246596"></a>

## DEFINE_REMOTE_HEAP_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 26 · prototype

```
DEFINE_REMOTE_HEAP_DELEGATE(UE::RemoteHeapRequestLineReadDelegate)
```

[Одноимённые определения макроса](macros.md#macro-445)

<a id="sym-1246597"></a>

## DEFINE_REMOTE_HEAP_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 27 · prototype

```
DEFINE_REMOTE_HEAP_DELEGATE(UE::RemoteHeapRequestLineExclusiveDelegate)
```

[Одноимённые определения макроса](macros.md#macro-445)

<a id="sym-1246598"></a>

## DEFINE_REMOTE_HEAP_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 28 · prototype

```
DEFINE_REMOTE_HEAP_DELEGATE(UE::RemoteHeapExclusiveAckDelegate)
```

[Одноимённые определения макроса](macros.md#macro-445)

<a id="sym-1246599"></a>

## DEFINE_REMOTE_HEAP_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 29 · prototype

```
DEFINE_REMOTE_HEAP_DELEGATE(UE::RemoteHeapDeallocateDelegate)
```

[Одноимённые определения макроса](macros.md#macro-445)

<a id="sym-1246600"></a>

## DEFINE_REMOTE_HEAP_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 30 · prototype

```
DEFINE_REMOTE_HEAP_DELEGATE(UE::RemoteHeapNotifyLineDeallocatedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-445)

<a id="sym-1246601"></a>

## UE::FRemoteHeapCoverage::Reset

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 39 · function

```
void UE::FRemoteHeapCoverage::Reset()
```

Выполняет присваивание GRemoteHeapCoverage из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в GRemoteHeapCoverage значение 0
```

<a id="sym-1246602"></a>

## UE::FRemoteHeapCoverage::RecordFlow

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 44 · function

```
void UE::FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow Flow)
```

AST · строки 44–47

```
46 Обновляет GRemoteHeapCoverage операцией |= с 1ull << (uint32)Flow
```

<a id="sym-1246603"></a>

## UE::FRemoteHeapCoverage::GetCoveredFlows

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 49 · function

```
uint64 UE::FRemoteHeapCoverage::GetCoveredFlows()
```

AST · строки 49–52

```
51 Возвращает GRemoteHeapCoverage
```

<a id="sym-1246604"></a>

## UE::FRemoteHeapCoverage::IsFlowCovered

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 54 · function

```
bool UE::FRemoteHeapCoverage::IsFlowCovered(ERemoteHeapCoverageFlow Flow)
```

AST · строки 54–57

```
56 Возвращает (GRemoteHeapCoverage & (1ull << (uint32)Flow)) != 0
```

<a id="sym-1246605"></a>

## UE::FRemoteHeapCoverage::GetFullCoverageMask

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 59 · function

```
uint64 UE::FRemoteHeapCoverage::GetFullCoverageMask()
```

AST · строки 59–64

```
61 Операция — static_assert((uint32)ERemoteHeapCoverageFlow::Count <= 64, "ERemoteHeapCoverageFlow has more than 64 entries; switch to a wider type");
63 Возвращает (1ull << (uint32)ERemoteHeapCoverageFlow::Count) - 1ull
```

<a id="sym-1246606"></a>

## RemoteHeapGetOwnerServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 69 · function

```
FRemoteServerId RemoteHeapGetOwnerServerId(uint64 Address)
```

AST · строки 69–73

```
71 Объявляет — uint32 ServerIdNum = (uint32)((Address >> (64 - RemoteHeapReservedBitCount - RemoteHeapServerIdBitCount)) & RemoteHeapServerIdMask);
72 Возвращает FRemoteServerId::FromIdNumber(ServerIdNum)
```

<a id="sym-1246607"></a>

## UE::FRemoteHeap::GetRemoteHeapBaseAddressForServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 78 · function

```
uint64 UE::FRemoteHeap::GetRemoteHeapBaseAddressForServerId(FRemoteServerId ServerId)
```

AST · строки 78–86

```
80 Объявляет — uint64 ServerIdNum = ServerId.GetIdNumber();
82 Объявляет — uint64 BaseAddress = RemoteHeapBaseAddress;
83 Обновляет BaseAddress операцией |= с (ServerIdNum << (64 - RemoteHeapReservedBitCount - RemoteHeapServerIdBitCount))
85 Возвращает BaseAddress
```

<a id="sym-1246608"></a>

## UE::RemoteHeapRedirectedLoad

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 88 · function

```
void UE::RemoteHeapRedirectedLoad(void * DestPointer,uint64_t Size,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 88–98

```
90 Выбор ветви — switch(Size)
92   Ветка 8
92     Записывает в *(uint64*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead8(SourceAddress, bWillWriteHint)
92     Выходит из ближайшего цикла или switch — break;
93   Ветка 4
93     Записывает в *(uint32*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead4(SourceAddress, bWillWriteHint)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка 2
94     Записывает в *(uint16*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead2(SourceAddress, bWillWriteHint)
94     Выходит из ближайшего цикла или switch — break;
95   Ветка 1
95     Записывает в *(uint8*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead1(SourceAddress, bWillWriteHint)
95     Выходит из ближайшего цикла или switch — break;
96   Ветка default
96     Вызывает FRemoteHeap::Instance->RemoteHeapRead(DestPointer, Size, SourceAddress, bWillWriteHint)
96     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1246609"></a>

## UE::RemoteHeapRedirectedLoad8

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 100 · function

```
void UE::RemoteHeapRedirectedLoad8(void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 100–103

```
102 Записывает в *(uint64*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead8(SourceAddress, bWillWriteHint)
```

<a id="sym-1246610"></a>

## UE::RemoteHeapRedirectedLoad4

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 105 · function

```
void UE::RemoteHeapRedirectedLoad4(void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 105–108

```
107 Записывает в *(uint32*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead4(SourceAddress, bWillWriteHint)
```

<a id="sym-1246611"></a>

## UE::RemoteHeapRedirectedLoad2

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 110 · function

```
void UE::RemoteHeapRedirectedLoad2(void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 110–113

```
112 Записывает в *(uint16*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead2(SourceAddress, bWillWriteHint)
```

<a id="sym-1246612"></a>

## UE::RemoteHeapRedirectedLoad1

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 115 · function

```
void UE::RemoteHeapRedirectedLoad1(void * DestPointer,uint64_t SourceAddress,bool bWillWriteHint)
```

AST · строки 115–118

```
117 Записывает в *(uint8*)DestPointer значение FRemoteHeap::Instance->RemoteHeapRead1(SourceAddress, bWillWriteHint)
```

<a id="sym-1246613"></a>

## UE::RemoteHeapRedirectedStore

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 120 · function

```
void UE::RemoteHeapRedirectedStore(uint64_t DestAddress,uint64_t Size,const void * SourcePointer)
```

AST · строки 120–130

```
122 Выбор ветви — switch(Size)
124   Ветка 8
124     Вызывает FRemoteHeap::Instance->RemoteHeapWrite8(DestAddress, *(uint64*)SourcePointer)
124     Выходит из ближайшего цикла или switch — break;
125   Ветка 4
125     Вызывает FRemoteHeap::Instance->RemoteHeapWrite4(DestAddress, *(uint32*)SourcePointer)
125     Выходит из ближайшего цикла или switch — break;
126   Ветка 2
126     Вызывает FRemoteHeap::Instance->RemoteHeapWrite2(DestAddress, *(uint16*)SourcePointer)
126     Выходит из ближайшего цикла или switch — break;
127   Ветка 1
127     Вызывает FRemoteHeap::Instance->RemoteHeapWrite1(DestAddress, *(uint8*)SourcePointer)
127     Выходит из ближайшего цикла или switch — break;
128   Ветка default
128     Вызывает FRemoteHeap::Instance->RemoteHeapWrite(DestAddress, Size, SourcePointer)
128     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1246614"></a>

## UE::RemoteHeapRedirectedStore8

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 132 · function

```
void UE::RemoteHeapRedirectedStore8(uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 132–135

```
134 Вызывает FRemoteHeap::Instance->RemoteHeapWrite8(DestAddress, *(uint64*)SourcePointer)
```

<a id="sym-1246615"></a>

## UE::RemoteHeapRedirectedStore4

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 137 · function

```
void UE::RemoteHeapRedirectedStore4(uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 137–140

```
139 Вызывает FRemoteHeap::Instance->RemoteHeapWrite4(DestAddress, *(uint32*)SourcePointer)
```

<a id="sym-1246616"></a>

## UE::RemoteHeapRedirectedStore2

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 142 · function

```
void UE::RemoteHeapRedirectedStore2(uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 142–145

```
144 Вызывает FRemoteHeap::Instance->RemoteHeapWrite2(DestAddress, *(uint16*)SourcePointer)
```

<a id="sym-1246617"></a>

## UE::RemoteHeapRedirectedStore1

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 147 · function

```
void UE::RemoteHeapRedirectedStore1(uint64_t DestAddress,const void * SourcePointer)
```

AST · строки 147–150

```
149 Вызывает FRemoteHeap::Instance->RemoteHeapWrite1(DestAddress, *(uint8*)SourcePointer)
```

<a id="sym-1246618"></a>

## UE::FRemoteHeap::CreateInstance

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 152 · function

```
void UE::FRemoteHeap::CreateInstance(FRemoteExecutor * Executor,FRemoteServerId LocalServerId,FRemoteHeapAllocatorOverride * AllocatorOverride)
```

AST · строки 152–192

```
154 Объявляет — FRemoteHeap* Heap = new FRemoteHeap(LocalServerId);
155 Записывает в Heap->AllocatorOverride значение AllocatorOverride
156 Записывает в Instance значение Heap
158 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
159   Вызывает RemoteExecutor::RegisterRemoteSubsystem(Executor, Heap)
161   Объявляет — uint64 LocalServerHeapBaseAddress = GetRemoteHeapBaseAddressForServerId(LocalServerId);
163   Если (!AllocatorOverride)
165     Объявляет — pas_range heap_range = pas_range_create(LocalServerHeapBaseAddress, LocalServerHeapBaseAddress + RemoteHeapSizePerServer);
166     Вызывает jit_heap_add_fresh_memory(heap_range)
170   Объявляет — static bool bCallbacksRegistered = false;
171   Если (!bCallbacksRegistered)
173     Объявляет — AutoRTFM::FHeapRedirectCallbacks Callbacks;
175     Записывает в Callbacks.AddressSpace значение (RemoteHeapBaseAddress >> 56) & 0x0F
176     Записывает в Callbacks.RedirectedLoad значение &RemoteHeapRedirectedLoad
177     Записывает в Callbacks.RedirectedLoad8 значение &RemoteHeapRedirectedLoad8
178     Записывает в Callbacks.RedirectedLoad4 значение &RemoteHeapRedirectedLoad4
179     Записывает в Callbacks.RedirectedLoad2 значение &RemoteHeapRedirectedLoad2
180     Записывает в Callbacks.RedirectedLoad1 значение &RemoteHeapRedirectedLoad1
181     Записывает в Callbacks.RedirectedStore значение &RemoteHeapRedirectedStore
182     Записывает в Callbacks.RedirectedStore8 значение &RemoteHeapRedirectedStore8
183     Записывает в Callbacks.RedirectedStore4 значение &RemoteHeapRedirectedStore4
184     Записывает в Callbacks.RedirectedStore2 значение &RemoteHeapRedirectedStore2
185     Записывает в Callbacks.RedirectedStore1 значение &RemoteHeapRedirectedStore1
186     Вызывает AutoRTFM::RegisterHeapRedirectCallbacks(Callbacks)
187     Записывает в bCallbacksRegistered значение true
190   Вызывает UE_LOGF(LogRemoteHeap, Display, "FRemoteHeap Initialized: BaseAddress %llx", LocalServerHeapBaseAddress)
```

<a id="sym-1246619"></a>

## UE::FRemoteHeap::BeginRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 194 · function

```
void UE::FRemoteHeap::BeginRequest()
```

AST · строки 194–201

```
196 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
197   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "BeginRequest: request %ls %ls", *ActiveRequest->RequestId.ToString(), *ActiveRequest->Priority.ToString())
```

<a id="sym-1246620"></a>

## UE::FRemoteHeap::ForwardIndividualRequests

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 203 · function

```
void UE::FRemoteHeap::ForwardIndividualRequests(FRemoteServerId DestinationServer,const TArray<FRemoteHeapOutgoingLineRequest> & IndividualRequests,bool bForceNeedsData)
```

AST · строки 203–233

```
205 Цикл — for (int32 LineRequestIndex = 0; LineRequestIndex < IndividualRequests.Num(); LineRequestIndex++)
207   Объявляет — const FRemoteHeapOutgoingLineRequest& LineRequest = IndividualRequests[LineRequestIndex];
209   Если (DestinationServer != LineRequest.DestinationServerId)
211     Если (LineRequest.RequestedAccess == ERemoteHeapLineState::Exclusive)
213       Вызывает RemoteHeapRequestLineExclusiveDelegate.ExecuteIfBound(LineRequest.Address, DestinationServer, LineRequest.RequestPriority, LineRequest.DestinationServerId, bForceNeedsData ? true : LineRequest.bNeedsData)
215     Иначе
217       Вызывает RemoteHeapRequestLineReadDelegate.ExecuteIfBound(LineRequest.Address, DestinationServer, LineRequest.RequestPriority, LineRequest.DestinationServerId)
220     Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "Forwarding request for line %llx to server %ls for %ls", LineRequest.Address, *DestinationServer.ToString(), *LineRequest.DestinationServerId.ToString())
225   Иначе
227     Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "Dropping request-to-itself for line %llx to server %ls", LineRequest.Address, *DestinationServer.ToString())
```

<a id="sym-1246621"></a>

## UE::FRemoteHeap::NotifyIndividualRequestsDeallocated

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 235 · function

```
void UE::FRemoteHeap::NotifyIndividualRequestsDeallocated(const TArray<FRemoteHeapOutgoingLineRequest> & IndividualRequests)
```

AST · строки 235–247

```
237 Цикл — for (int32 LineRequestIndex = 0; LineRequestIndex < IndividualRequests.Num(); LineRequestIndex++)
239   Объявляет — const FRemoteHeapOutgoingLineRequest& LineRequest = IndividualRequests[LineRequestIndex];
241   Вызывает RemoteHeapNotifyLineDeallocatedDelegate.ExecuteIfBound(LineRequest.Address, LineRequest.DestinationServerId)
243   Вызывает UE_LOGF(LogRemoteHeap, Verbose, "Line %llx deallocated: notifying requesting server %ls", LineRequest.Address, *LineRequest.DestinationServerId.ToString())
```

<a id="sym-1246622"></a>

## UE::FRemoteHeap::FindHeapLine

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 250 · function

```
SRemoteHeapLineEntry * UE::FRemoteHeap::FindHeapLine(uint64 Address)
```

AST · строки 250–260

```
252 Перебор — for (SRemoteHeapLineEntry& HeapLine : HeapLines)
254   Если (HeapLine.Address == Address)
256     Возвращает &HeapLine
259 Возвращает nullptr
```

<a id="sym-1246623"></a>

## UE::FRemoteHeap::FindHeapLine

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 262 · function

```
const SRemoteHeapLineEntry * UE::FRemoteHeap::FindHeapLine(uint64 Address) const
```

AST · строки 262–272

```
264 Перебор — for (const SRemoteHeapLineEntry& HeapLine : HeapLines)
266   Если (HeapLine.Address == Address)
268     Возвращает &HeapLine
271 Возвращает nullptr
```

<a id="sym-1246624"></a>

## UE::FRemoteHeap::ProcessExclusiveLineRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 274 · function

```
FRemoteHeap::ELineRequestAction UE::FRemoteHeap::ProcessExclusiveLineRequest(FRemoteHeapOutgoingLineRequests & LineRequests,SRemoteHeapLineEntry & LineEntry,const FRemoteHeapOutgoingLineRequest & HighestPriorityRequest)
```

AST · строки 274–459

```
282 Объявляет — bool bLineLocked = false;
284 Цикл — for (int32 RequestIndex = 0; RequestIndex < GetRequestCount(); RequestIndex++)
286   Объявляет — FRemoteHeapRequest* LocalRequest = GetRequestByIndex(RequestIndex);
288   Если (IsHigherPriority(LocalRequest->Priority, HighestPriorityRequest.RequestPriority))
290     Записывает в bLineLocked значение LocalRequest->RequestedLines.Contains(LineEntry.Address)
292     Если (bLineLocked)
294       Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickSubsystem line %llx locked: remote exclusive request %ls is lower priority than local request %ls", HighestPriorityRequest.Address, *HighestPriorityRequest.RequestPriority.ToString(), *LocalRequest->Priority.ToString())
298       Выходит из ближайшего цикла или switch — break;
303 Если (bLineLocked)
305   Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
306     Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_ExclusiveRequest_LineLocked)
308   Возвращает ELineRequestAction::Advance
316 Если (HighestPriorityRequest.bNeedsData)
318   Вызывает RemoteHeapSendLineDelegate.ExecuteIfBound(LineEntry.Address, HighestPriorityRequest.DestinationServerId, LineEntry.Data, HighestPriorityRequest.DestinationServerId, LineEntry.LineVersion, LineEntry.AllocationBase, LineEntry.AllocationSize)
335 Объявляет — TArray<FRemoteServerId> ForwardedServers;
337 Если (LineEntry.State == ERemoteHeapLineState::Exclusive)
339   Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
340     Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_ExclusiveRequest_FromExclusive)
342   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickSubsystem evicting line %llx (v%llu) for exclusive request from %ls, forwarded to %d children", LineEntry.Address, LineEntry.LineVersion, *HighestPriorityRequest.DestinationServerId.ToString(), ForwardedServers.Num())
348   Вызывает RemoteHeapExclusiveAckDelegate.ExecuteIfBound(HighestPriorityRequest.DestinationServerId, LineEntry.Address, LineEntry.LineVersion, ForwardedServers)
351 Иначе
353   Вызывает check(LineEntry.State == ERemoteHeapLineState::Shared)
355   Объявляет — FRemoteHeapLineRequest* PendingWriteRequest = nullptr;
357   Цикл — for (int32 PendingIndex = 0; PendingIndex < PendingLineRequests.Num(); PendingIndex++)
359     Объявляет — FRemoteHeapLineRequest& PendingRequest = PendingLineRequests[PendingIndex];
361     Если (PendingRequest.Address == LineEntry.Address)
363       Вызывает check(PendingRequest.RequestedAccess == ERemoteHeapLineState::Exclusive)
365       Записывает в PendingWriteRequest значение &PendingRequest
371       Перебор — for (const FRemoteServerId& NeededAckServer : PendingRequest.NeededAcks)
373         Если (!PendingRequest.ReceivedAcks.Contains(NeededAckServer) && (NeededAckServer != HighestPriorityRequest.DestinationServerId))
376           Вызывает ForwardedServers.Add(NeededAckServer)
379           Вызывает RemoteHeapRequestLineExclusiveDelegate.ExecuteIfBound(LineEntry.Address, NeededAckServer, HighestPriorityRequest.RequestPriority, HighestPriorityRequest.DestinationServerId, false)
386   Если (!PendingWriteRequest)
388     Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
389       Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_ExclusiveRequest_FromShared_NoPendingWrite)
391     Если ((LineEntry.LastMutatorServerId != HighestPriorityRequest.DestinationServerId) && (LineEntry.LastMutatorServerId != LocalServerId))
395       Вызывает ForwardedServers.Add(LineEntry.LastMutatorServerId)
398       Вызывает RemoteHeapRequestLineExclusiveDelegate.ExecuteIfBound(LineEntry.Address, LineEntry.LastMutatorServerId, HighestPriorityRequest.RequestPriority, HighestPriorityRequest.DestinationServerId, false)
403     Перебор — for (const FRemoteServerId& ChildServer : LineEntry.RemoteServers)
405       Если (ChildServer != HighestPriorityRequest.DestinationServerId)
407         Вызывает ForwardedServers.Add(ChildServer)
410         Вызывает RemoteHeapRequestLineExclusiveDelegate.ExecuteIfBound(LineEntry.Address, ChildServer, HighestPriorityRequest.RequestPriority, HighestPriorityRequest.DestinationServerId, false)
417   Вызывает RemoteHeapExclusiveAckDelegate.ExecuteIfBound(HighestPriorityRequest.DestinationServerId, LineEntry.Address, LineEntry.LineVersion, ForwardedServers)
420   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickSubsystem evicting line %llx (v%llu) for exclusive request from %ls, forwarded to %d children", LineEntry.Address, LineEntry.LineVersion, *HighestPriorityRequest.DestinationServerId.ToString(), ForwardedServers.Num())
426   Если (PendingWriteRequest)
428     Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
429       Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_ExclusiveRequest_FromShared_PendingWrite)
433     Вызывает PendingWriteRequest->NeededAcks.Reset()
435     Вызывает PendingWriteRequest->NeededAcks.Add(HighestPriorityRequest.DestinationServerId)
438     Вызывает RemoteHeapRequestLineExclusiveDelegate.ExecuteIfBound(LineEntry.Address, HighestPriorityRequest.DestinationServerId, PendingWriteRequest->RequestPriority, LocalServerId, true)
444 Записывает в LineEntry.State значение ERemoteHeapLineState::Remote
445 Вызывает LineEntry.Data.Reset()
446 Записывает в LineEntry.LastMutatorServerId значение HighestPriorityRequest.DestinationServerId
447 Вызывает LineEntry.RemoteServers.Reset()
452 Вызывает LineRequests.IndividualRequests.RemoveAt(0)
456 Вызывает ForwardIndividualRequests(HighestPriorityRequest.DestinationServerId, LineRequests.IndividualRequests, true)
458 Возвращает ELineRequestAction::Consumed
```

<a id="sym-1246625"></a>

## UE::FRemoteHeap::ProcessSharedLineRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 461 · function

```
FRemoteHeap::ELineRequestAction UE::FRemoteHeap::ProcessSharedLineRequest(FRemoteHeapOutgoingLineRequests & LineRequests,SRemoteHeapLineEntry & LineEntry,const FRemoteHeapOutgoingLineRequest & HighestPriorityRequest)
```

AST · строки 461–545

```
470 Объявляет — bool bLineLocked = false;
472 Цикл — for (int32 RequestIndex = 0; RequestIndex < GetRequestCount(); RequestIndex++)
474   Объявляет — FRemoteHeapRequest* ExistingRequest = GetRequestByIndex(RequestIndex);
476   Если (IsHigherPriority(ExistingRequest->Priority, HighestPriorityRequest.RequestPriority))
478     Объявляет — const ERemoteHeapLineState* LocalRequestedAccess = ExistingRequest->RequestedLines.Find(LineEntry.Address);
479     Если (LocalRequestedAccess && *LocalRequestedAccess == ERemoteHeapLineState::Exclusive)
481       Записывает в bLineLocked значение true
483       Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickSubsystem line %llx locked: remote read request %ls is lower priority than local write work %ls", HighestPriorityRequest.Address, *HighestPriorityRequest.RequestPriority.ToString(), *ExistingRequest->Priority.ToString())
487       Выходит из ближайшего цикла или switch — break;
492 Если (bLineLocked)
494   Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
495     Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_SharedRequest_LineLocked)
497   Возвращает ELineRequestAction::Advance
500 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickSubsystem sending copy of line %llx to %ls %ls", HighestPriorityRequest.Address, *HighestPriorityRequest.DestinationServerId.ToString(), *HighestPriorityRequest.RequestPriority.ToString())
505 Вызывает check(HighestPriorityRequest.bNeedsData)
507 Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
508   Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_SharedRequest_Served)
511 Вызывает RemoteHeapSendLineDelegate.ExecuteIfBound(LineEntry.Address, HighestPriorityRequest.DestinationServerId, LineEntry.Data, LineEntry.LastMutatorServerId, LineEntry.LineVersion, LineEntry.AllocationBase, LineEntry.AllocationSize)
518 Перебор — for (FRemoteHeapLineRequest& PendingRequest : PendingLineRequests)
520   Если ((PendingRequest.Address == LineEntry.Address) && (PendingRequest.RequestedAccess == ERemoteHeapLineState::Exclusive))
522     Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
523       Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_SharedRequest_HasPendingExclusiveUpgrade)
525     Вызывает PendingRequest.NeededAcks.Add(HighestPriorityRequest.DestinationServerId)
527     Вызывает RemoteHeapRequestLineExclusiveDelegate.ExecuteIfBound(LineEntry.Address, HighestPriorityRequest.DestinationServerId, PendingRequest.RequestPriority, LocalServerId, false)
530     Выходит из ближайшего цикла или switch — break;
534 Вызывает LineEntry.RemoteServers.Add(HighestPriorityRequest.DestinationServerId)
537 Если (LineEntry.State == ERemoteHeapLineState::Exclusive)
539   Записывает в LineEntry.State значение ERemoteHeapLineState::Shared
543 Вызывает LineRequests.IndividualRequests.RemoveAt(0, EAllowShrinking::No)
544 Возвращает LineRequests.IndividualRequests.Num() > 0 ? ELineRequestAction::Retry : ELineRequestAction::Consumed
```

<a id="sym-1246626"></a>

## UE::FRemoteHeap::TickSubsystem

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 547 · function

```
void UE::FRemoteHeap::TickSubsystem()
```

AST · строки 547–635

```
549 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
553   Цикл — for (int32 Index = 0; Index < OutgoingLineRequests.Num(); )
555     Объявляет — FRemoteHeapOutgoingLineRequests& LineRequests = OutgoingLineRequests[Index];
557     Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickSubsystem processing (%d) requests for line %llx", LineRequests.IndividualRequests.Num(), LineRequests.Address)
561     Объявляет — SRemoteHeapLineEntry* LineEntry = FindHeapLine(LineRequests.Address);
563     Если (!LineEntry)
569       Объявляет — FRemoteServerId AllocatingServer = RemoteHeapGetOwnerServerId(LineRequests.Address);
570       Вызывает check(AllocatingServer == LocalServerId)
579       Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
580         Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_LineNotFound_AllocatingServer)
582       Вызывает NotifyIndividualRequestsDeallocated(LineRequests.IndividualRequests)
583       Вызывает OutgoingLineRequests.RemoveAt(Index, EAllowShrinking::No)
584       Переходит к следующей итерации — continue;
587     Если (LineEntry->State == ERemoteHeapLineState::Remote)
593       Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
594         Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickSubsystem_LineRemote_Forward)
596       Вызывает ForwardIndividualRequests(LineEntry->LastMutatorServerId, LineRequests.IndividualRequests, false)
597       Вызывает OutgoingLineRequests.RemoveAt(Index, EAllowShrinking::No)
598       Переходит к следующей итерации — continue;
608     Объявляет — FRemoteHeapOutgoingLineRequest HighestPriorityRequest = LineRequests.IndividualRequests[0];
610     Объявляет — ELineRequestAction Action;
611     Если (HighestPriorityRequest.RequestedAccess == ERemoteHeapLineState::Exclusive)
613       Записывает в Action значение ProcessExclusiveLineRequest(LineRequests, *LineEntry, HighestPriorityRequest)
615     Иначе
617       Записывает в Action значение ProcessSharedLineRequest(LineRequests, *LineEntry, HighestPriorityRequest)
620     Выбор ветви — switch (Action)
622       Ветка ELineRequestAction::Consumed
623         Вызывает OutgoingLineRequests.RemoveAt(Index, EAllowShrinking::No)
624         Выходит из ближайшего цикла или switch — break;
626       Ветка ELineRequestAction::Advance
627         Операция — Index++
628         Выходит из ближайшего цикла или switch — break;
630       Ветка ELineRequestAction::Retry
631         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1246627"></a>

## UE::FRemoteHeap::TickRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 637 · function

```
void UE::FRemoteHeap::TickRequest()
```

AST · строки 637–903

```
639 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
640   Вызывает ActiveRequest->LocalMutatedLines.Reset()
643   Перебор — for (const auto& RequestedLinePair : ActiveRequest->RequestedLines)
645     Объявляет — uint64 Address = RequestedLinePair.Key;
646     Объявляет — ERemoteHeapLineState RequestedAccess = RequestedLinePair.Value;
647     Вызывает check((RequestedAccess == ERemoteHeapLineState::Exclusive) || (RequestedAccess == ERemoteHeapLineState::Shared))
649     Объявляет — const SRemoteHeapLineEntry* HeapLineEntry = FindHeapLine(Address);
651     Если (HeapLineEntry)
657       Объявляет — bool bSatisfied = false;
659       Если (RequestedAccess == ERemoteHeapLineState::Exclusive)
661         Записывает в bSatisfied значение (HeapLineEntry->State == ERemoteHeapLineState::Exclusive)
663       Иначе
665         Записывает в bSatisfied значение (HeapLineEntry->State == ERemoteHeapLineState::Exclusive) || (HeapLineEntry->State == ERemoteHeapLineState::Shared)
668       Если (bSatisfied)
670         Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
671           Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickRequest_AlreadySatisfied)
673         Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickRequest: line %llx already satisfied", Address)
674         Переходит к следующей итерации — continue;
681     Объявляет — FRemoteServerId ExpectedOwnerServerId;
683     Если (HeapLineEntry)
687       Записывает в ExpectedOwnerServerId значение HeapLineEntry->LastMutatorServerId
689     Иначе
693       Записывает в ExpectedOwnerServerId значение RemoteHeapGetOwnerServerId(Address)
701     Объявляет — FRemoteWorkPriority HighestRequestPriority = ActiveRequest->Priority;
702     Цикл — for (int32 RequestIndex = 0; RequestIndex < GetRequestCount(); RequestIndex++)
704       Объявляет — FRemoteHeapRequest* ExistingRequest = GetRequestByIndex(RequestIndex);
705       Объявляет — const ERemoteHeapLineState* ExistingRequestedAccess = ExistingRequest->RequestedLines.Find(Address);
706       Если (ExistingRequestedAccess && (*ExistingRequestedAccess == ERemoteHeapLineState::Exclusive) && (RequestedAccess == ERemoteHeapLineState::Exclusive))
708         Если (IsHigherPriority(ExistingRequest->Priority, HighestRequestPriority))
710           Записывает в HighestRequestPriority значение ExistingRequest->Priority
715     Если (RequestedAccess == ERemoteHeapLineState::Exclusive)
717       Объявляет — bool bNeedsData = (!HeapLineEntry) || (HeapLineEntry->State == ERemoteHeapLineState::Remote);
722       Объявляет — FRemoteHeapLineRequest* WriteRequest = nullptr;
723       Перебор — for (FRemoteHeapLineRequest& ExistingRequest : PendingLineRequests)
725         Если ((ExistingRequest.Address == Address) && (ExistingRequest.RequestedAccess == ERemoteHeapLineState::Exclusive))
727           Записывает в WriteRequest значение &ExistingRequest
728           Выходит из ближайшего цикла или switch — break;
732       Если (WriteRequest)
734         Если (IsHigherPriority(HighestRequestPriority, WriteRequest->RequestPriority))
741           Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
742             Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickRequest_BoostExclusiveRequest)
744           Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickRequest: boosting exclusive request for %llx to %ls", Address, *HighestRequestPriority.ToString())
747           Записывает в WriteRequest->RequestPriority значение HighestRequestPriority
750           Перебор — for (const FRemoteServerId& NeededServer : WriteRequest->NeededAcks)
752             Если (!WriteRequest->ReceivedAcks.Contains(NeededServer))
754               Вызывает RemoteHeapRequestLineExclusiveDelegate.Execute(Address, NeededServer, WriteRequest->RequestPriority, LocalServerId, bNeedsData)
760       Иначе
765         Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
766           Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickRequest_NewExclusiveRequest)
773         Цикл — for (int32 PendingIndex = 0; PendingIndex < PendingLineRequests.Num(); PendingIndex++)
775           Объявляет — FRemoteHeapLineRequest& PendingRequest = PendingLineRequests[PendingIndex];
777           Если ((PendingRequest.Address == Address) && (PendingRequest.RequestedAccess == ERemoteHeapLineState::Shared))
779             Если (!IsHigherPriority(PendingRequest.RequestPriority, HighestRequestPriority))
781               Вызывает PendingLineRequests.RemoveAtSwap(PendingIndex, EAllowShrinking::No)
783             Выходит из ближайшего цикла или switch — break;
787         Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickRequest: requesting exclusive for %llx from %ls at %ls", Address, *ExpectedOwnerServerId.ToString(), *HighestRequestPriority.ToString())
790         Записывает в WriteRequest значение &PendingLineRequests.Emplace_GetRef()
791         Записывает в WriteRequest->Address значение Address
792         Записывает в WriteRequest->RequestPriority значение HighestRequestPriority
793         Записывает в WriteRequest->RequestedAccess значение ERemoteHeapLineState::Exclusive
800         Если (ExpectedOwnerServerId != LocalServerId)
802           Вызывает WriteRequest->NeededAcks.Add(ExpectedOwnerServerId)
803           Вызывает RemoteHeapRequestLineExclusiveDelegate.Execute(Address, ExpectedOwnerServerId, WriteRequest->RequestPriority, LocalServerId, bNeedsData)
807         Если (HeapLineEntry)
809           Если (HeapLineEntry->RemoteServers.Num() > 0)
813             Вызывает check (HeapLineEntry->State == ERemoteHeapLineState::Shared)
814             Вызывает check (bNeedsData == false)
817           Перебор — for (FRemoteServerId ChildServer : HeapLineEntry->RemoteServers)
819             Вызывает WriteRequest->NeededAcks.Add(ChildServer)
820             Вызывает RemoteHeapRequestLineExclusiveDelegate.Execute(Address, ChildServer, WriteRequest->RequestPriority, LocalServerId, bNeedsData)
826     Иначе
833       Объявляет — FRemoteHeapLineRequest* ReadRequest = nullptr;
834       Перебор — for (FRemoteHeapLineRequest& ExistingRequest : PendingLineRequests)
836         Если ((ExistingRequest.Address == Address) && (ExistingRequest.RequestedAccess == ERemoteHeapLineState::Shared))
838           Записывает в ReadRequest значение &ExistingRequest
839           Выходит из ближайшего цикла или switch — break;
843       Если (ReadRequest)
848         Если (IsHigherPriority(HighestRequestPriority, ReadRequest->RequestPriority))
850           Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
851             Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickRequest_BoostReadRequest)
853           Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickRequest: boosting read request for %llx to %ls", Address, *HighestRequestPriority.ToString())
856           Записывает в ReadRequest->RequestPriority значение HighestRequestPriority
857           Вызывает RemoteHeapRequestLineReadDelegate.Execute(Address, ExpectedOwnerServerId, ReadRequest->RequestPriority, LocalServerId)
861       Иначе
867         Объявляет — bool bHigherPriorityWriteRequestExists = false;
868         Перебор — for (const FRemoteHeapLineRequest& ExistingRequest : PendingLineRequests)
870           Если ((ExistingRequest.Address == Address) && (ExistingRequest.RequestedAccess == ERemoteHeapLineState::Exclusive))
872             Записывает в bHigherPriorityWriteRequestExists значение IsHigherPriority(ExistingRequest.RequestPriority, HighestRequestPriority)
873             Выходит из ближайшего цикла или switch — break;
877         Если (bHigherPriorityWriteRequestExists)
879           Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
880             Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickRequest_ReadSkipped_HigherPriorityWrite)
883         Иначе
885           Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
886             Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::TickRequest_NewReadRequest)
888           Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "TickRequest: requesting read for %llx from %ls at %ls", Address, *ExpectedOwnerServerId.ToString(), *HighestRequestPriority.ToString())
891           Записывает в ReadRequest значение &PendingLineRequests.Emplace_GetRef()
892           Записывает в ReadRequest->Address значение Address
893           Записывает в ReadRequest->RequestPriority значение HighestRequestPriority
894           Записывает в ReadRequest->RequestedAccess значение ERemoteHeapLineState::Shared
896           Вызывает RemoteHeapRequestLineReadDelegate.Execute(Address, ExpectedOwnerServerId, ReadRequest->RequestPriority, LocalServerId)
```

<a id="sym-1246628"></a>

## UE::FRemoteHeap::TickAbortedRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 905 · function

```
void UE::FRemoteHeap::TickAbortedRequest()
```

AST · строки 905–907

```
906 Пустое тело функции.
```

<a id="sym-1246629"></a>

## UE::FRemoteHeap::AreDependenciesSatisfied

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 909 · function

```
bool UE::FRemoteHeap::AreDependenciesSatisfied() const
```

AST · строки 909–933

```
911 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
912   Перебор — for (const auto& RequestedLinePair : ActiveRequest->RequestedLines)
914     Объявляет — uint64 Address = RequestedLinePair.Key;
915     Объявляет — ERemoteHeapLineState NeededState = RequestedLinePair.Value;
917     Объявляет — const SRemoteHeapLineEntry* HeapLine = FindHeapLine(Address);
921     Объявляет — bool bFound = HeapLine && ((HeapLine->State == ERemoteHeapLineState::Exclusive) || (HeapLine->State == ERemoteHeapLineState::Shared && NeededState == ERemoteHeapLineState::Shared));
925     Если (!bFound)
927       Возвращает false
932 Возвращает true
```

<a id="sym-1246630"></a>

## UE::FRemoteHeap::EndRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 935 · function

```
void UE::FRemoteHeap::EndRequest(bool bTransactionCommitted)
```

AST · строки 935–952

```
937 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
938   Если (bTransactionCommitted)
941     Перебор — for (SRemoteHeapLineData& MutatedLine : ActiveRequest->LocalMutatedLines)
943       Если (SRemoteHeapLineEntry* HeapLine = FindHeapLine(MutatedLine.Address))
945         Записывает в HeapLine->Data значение MoveTempIfPossible(MutatedLine.Data)
949     Вызывает ActiveRequest->LocalMutatedLines.Reset()
```

<a id="sym-1246631"></a>

## UE::FRemoteHeap::BeginMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 954 · function

```
void UE::FRemoteHeap::BeginMultiServerCommit(TArray<FRemoteServerId> & OutMultiServerCommitRemoteServers)
```

AST · строки 954–956

```
955 Пустое тело функции.
```

<a id="sym-1246632"></a>

## UE::FRemoteHeap::ExecuteMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 958 · function

```
void UE::FRemoteHeap::ExecuteMultiServerCommit()
```

AST · строки 958–960

```
959 Пустое тело функции.
```

<a id="sym-1246633"></a>

## UE::FRemoteHeap::AbortMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 962 · function

```
void UE::FRemoteHeap::AbortMultiServerCommit()
```

AST · строки 962–964

```
963 Пустое тело функции.
```

<a id="sym-1246634"></a>

## UE::FRemoteHeap::CommitMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 966 · function

```
void UE::FRemoteHeap::CommitMultiServerCommit()
```

AST · строки 966–968

```
967 Пустое тело функции.
```

<a id="sym-1246635"></a>

## UE::FRemoteHeap::OnLineReceived

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 970 · function

```
void UE::FRemoteHeap::OnLineReceived(uint64 Address,const TArray<uint8> & Data,FRemoteServerId InLastMutatorServerId,uint64 LineVersion,FRemoteServerId SenderServerId,uint64 AllocationBase,uint64 AllocationSize)
```

AST · строки 970–1048

```
974 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
975   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnLineReceived: %llx (v%llu) from LastMutator %ls", Address, LineVersion, *InLastMutatorServerId.ToString())
977   Объявляет — SRemoteHeapLineEntry* LineEntry = FindHeapLine(Address);
979   Если (LineEntry != nullptr)
981     Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnLineReceived: %llx : found existing line entry", Address)
983   Иначе
985     Записывает в LineEntry значение &HeapLines.Emplace_GetRef()
986     Записывает в LineEntry->State значение ERemoteHeapLineState::Shared
987     Записывает в LineEntry->Address значение Address
988     Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnLineReceived: %llx : created new line entry", Address)
991   Вызывает ensure(Data.Num() == RemoteHeapLineSize)
992   Записывает в LineEntry->Data значение Data
993   Записывает в LineEntry->LastMutatorServerId значение InLastMutatorServerId
994   Записывает в LineEntry->LineVersion значение LineVersion
995   Записывает в LineEntry->AllocationBase значение AllocationBase
996   Записывает в LineEntry->AllocationSize значение AllocationSize
1003   Записывает в LineEntry->State значение ERemoteHeapLineState::Shared
1006   Цикл — for (int32 PendingIndex = 0; PendingIndex < PendingLineRequests.Num(); PendingIndex++)
1008     Если (PendingLineRequests[PendingIndex].Address == Address && PendingLineRequests[PendingIndex].RequestedAccess == ERemoteHeapLineState::Shared)
1011       Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
1012         Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::OnLineReceived_SharedRequestSatisfied)
1014       Вызывает PendingLineRequests.RemoveAtSwap(PendingIndex, EAllowShrinking::No)
1015       Выходит из ближайшего цикла или switch — break;
1020   Перебор — for (FRemoteHeapLineRequest& PendingRequest : PendingLineRequests)
1022     Если ((PendingRequest.Address != Address) || (PendingRequest.RequestedAccess != ERemoteHeapLineState::Exclusive))
1023       Переходит к следующей итерации — continue;
1026     Если (LineVersion > PendingRequest.AckVersion)
1028       Вызывает PendingRequest.NeededAcks.Reset()
1029       Вызывает PendingRequest.ReceivedAcks.Reset()
1030       Записывает в PendingRequest.AckVersion значение LineVersion
1035     Вызывает PendingRequest.NeededAcks.Add(SenderServerId)
1040     Вызывает check(!PendingRequest.AreAcksSatisfied())
1042     Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
1043       Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::OnLineReceived_ExclusiveRequest_WaitingForAcks)
1045     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1246636"></a>

## UE::AddOutgoingLineRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1050 · function

```
void UE::AddOutgoingLineRequest(TArray<FRemoteHeapOutgoingLineRequests> & OutgoingLineRequests,uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination,ERemoteHeapLineState RequestedAccess,bool bNeedsData)
```

AST · строки 1050–1115

```
1054 Объявляет — FRemoteHeapOutgoingLineRequests* LineRequests = nullptr;
1056 Перебор — for (FRemoteHeapOutgoingLineRequests& ExistingLineRequests : OutgoingLineRequests)
1058   Если (ExistingLineRequests.Address == Address)
1060     Записывает в LineRequests значение &ExistingLineRequests
1064 Если (!LineRequests)
1066   Записывает в LineRequests значение &OutgoingLineRequests.Emplace_GetRef()
1067   Записывает в LineRequests->Address значение Address
1070 Объявляет — FRemoteHeapOutgoingLineRequest* LineRequest = nullptr;
1072 Перебор — for (FRemoteHeapOutgoingLineRequest& ExistingLineRequest : LineRequests->IndividualRequests)
1074   Если (ExistingLineRequest.DestinationServerId == Destination)
1076     Записывает в LineRequest значение &ExistingLineRequest
1079     Если (IsHigherPriority(Priority, LineRequest->RequestPriority))
1081       Записывает в LineRequest->RequestPriority значение Priority
1083     Если (RequestedAccess == ERemoteHeapLineState::Exclusive)
1085       Записывает в LineRequest->RequestedAccess значение ERemoteHeapLineState::Exclusive
1087     Записывает в LineRequest->bNeedsData значение LineRequest->bNeedsData || bNeedsData
1088     Выходит из ближайшего цикла или switch — break;
1092 Если (LineRequest == nullptr)
1094   Записывает в LineRequest значение &LineRequests->IndividualRequests.Emplace_GetRef()
1095   Записывает в LineRequest->Address значение Address
1096   Записывает в LineRequest->DestinationServerId значение Destination
1097   Записывает в LineRequest->RequestPriority значение Priority
1098   Записывает в LineRequest->RequestedAccess значение RequestedAccess
1099   Записывает в LineRequest->bNeedsData значение bNeedsData
1105 Вызывает LineRequests->IndividualRequests.Sort([](const FRemoteHeapOutgoingLineRequest& Lhs, const FRemoteHeapOutgoingLineRequest& Rhs) -> bool { if (IsHigherPriority(Lhs.RequestPriority, Rhs.RequestPriority)) return true; if (IsHigherPriority(Rhs.RequestPriority, Lhs.RequestPriority)) return false; // Same priority, sort exclusive requests first return (Lhs.RequestedAccess == ERemoteHeapLineState::Exclusive); })
```

<a id="sym-1246637"></a>

## UE::AddOutgoingLineRequest::__anonf2efc7bc0102

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1106 · function

```
bool UE::AddOutgoingLineRequest::__anonf2efc7bc0102(const FRemoteHeapOutgoingLineRequest& Lhs, const FRemoteHeapOutgoingLineRequest& Rhs)
```

Лямбда AST · строки 1106–1114

```
1105 Захват лямбды — []
1107 Если (IsHigherPriority(Lhs.RequestPriority, Rhs.RequestPriority))
1108   Возвращает true
1109 Если (IsHigherPriority(Rhs.RequestPriority, Lhs.RequestPriority))
1110   Возвращает false
1113 Возвращает (Lhs.RequestedAccess == ERemoteHeapLineState::Exclusive)
```

<a id="sym-1246638"></a>

## UE::FRemoteHeap::OnReadLineRequested

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1117 · function

```
void UE::FRemoteHeap::OnReadLineRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination)
```

AST · строки 1117–1124

```
1119 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1120   Вызывает UE_LOGF(LogRemoteHeap, Verbose, "OnReadLineRequested: %llx %ls %ls", Address, *Priority.ToString(), *Destination.ToString())
1122   Вызывает AddOutgoingLineRequest(OutgoingLineRequests, Address, Priority, Destination, ERemoteHeapLineState::Shared, true)
```

<a id="sym-1246639"></a>

## UE::FRemoteHeap::OnExclusiveRequested

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1126 · function

```
void UE::FRemoteHeap::OnExclusiveRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination,bool bNeedsData)
```

AST · строки 1126–1133

```
1128 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1129   Вызывает UE_LOGF(LogRemoteHeap, Verbose, "OnExclusiveRequested: %llx %ls %ls bNeedsData=%d", Address, *Priority.ToString(), *Destination.ToString(), bNeedsData)
1131   Вызывает AddOutgoingLineRequest(OutgoingLineRequests, Address, Priority, Destination, ERemoteHeapLineState::Exclusive, bNeedsData)
```

<a id="sym-1246640"></a>

## UE::FRemoteHeap::OnExclusiveAck

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1135 · function

```
void UE::FRemoteHeap::OnExclusiveAck(uint64 Address,uint64 LineVersion,FRemoteServerId AckingServer,const TArray<FRemoteServerId> & ForwardedServers)
```

AST · строки 1135–1270

```
1139 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1141   Объявляет — TArray<FString> ForwardedStrings;
1142   Вызывает ForwardedStrings.Reserve(ForwardedServers.Num())
1143   Перебор — for (const FRemoteServerId& Server : ForwardedServers)
1145     Вызывает ForwardedStrings.Add(Server.ToString())
1147   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnExclusiveAck: %llx from %ls, forwarded %d servers [%ls]", Address, *AckingServer.ToString(), ForwardedServers.Num(), *FString::Join(ForwardedStrings, TEXT(", ")))
1151   Объявляет — const SRemoteHeapLineEntry* HeapLineEntry = FindHeapLine(Address);
1154   Объявляет — FRemoteHeapLineRequest* MatchingRequest = nullptr;
1155   Объявляет — int32 MatchingIndex = -1;
1157   Цикл — for (int32 PendingIndex = 0; PendingIndex < PendingLineRequests.Num(); PendingIndex++)
1159     Объявляет — FRemoteHeapLineRequest& PendingRequest = PendingLineRequests[PendingIndex];
1160     Если ((PendingRequest.Address == Address) && (PendingRequest.RequestedAccess == ERemoteHeapLineState::Exclusive))
1162       Записывает в MatchingRequest значение &PendingRequest
1163       Записывает в MatchingIndex значение PendingIndex
1164       Выходит из ближайшего цикла или switch — break;
1168   Если (MatchingIndex == -1)
1174     Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
1175       Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::OnExclusiveAck_Abandoned)
1178     Объявляет — FRemoteServerId ForwardServerId = HeapLineEntry ? HeapLineEntry->LastMutatorServerId : RemoteHeapGetOwnerServerId(Address);
1180     Если (LocalServerId != ForwardServerId)
1182       Объявляет — TArray<FRemoteServerId> CombinedForwarded = ForwardedServers;
1183       Вызывает CombinedForwarded.Add(AckingServer)
1185       Вызывает RemoteHeapExclusiveAckDelegate.ExecuteIfBound(ForwardServerId, Address, LineVersion, CombinedForwarded)
1187       Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnExclusiveAck: forwarding abandoned ack for %llx (v%llu) to %ls", Address, LineVersion, *ForwardServerId.ToString())
1191   Иначе
1193     Если (LineVersion > MatchingRequest->AckVersion)
1196       Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
1197         Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::OnExclusiveAck_NewerVersion)
1199       Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnExclusiveAck: %llx newer version reset (v%llu -> v%llu) from %ls", Address, MatchingRequest->AckVersion, LineVersion, *AckingServer.ToString())
1202       Вызывает MatchingRequest->NeededAcks.Reset()
1203       Вызывает MatchingRequest->ReceivedAcks.Reset()
1204       Записывает в MatchingRequest->AckVersion значение LineVersion
1205       Записывает в MatchingRequest->NeededAcks значение TSet<FRemoteServerId>(ForwardedServers)
1206       Вызывает MatchingRequest->ReceivedAcks.Add(AckingServer)
1208     Иначе
1208       Если (LineVersion == MatchingRequest->AckVersion)
1211         Вызывает MatchingRequest->ReceivedAcks.Add(AckingServer)
1212         Перебор — for (const FRemoteServerId& ForwardedServer : ForwardedServers)
1214           Вызывает MatchingRequest->NeededAcks.Add(ForwardedServer)
1217       Иначе
1224         Вызывает check(false)
1226         Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnExclusiveAck: ignoring stale ack for %llx (v%llu < v%llu)", Address, LineVersion, MatchingRequest->AckVersion)
1231     Объявляет — TArray<FString> NeededStrings;
1232     Перебор — for (const FRemoteServerId& Server : MatchingRequest->NeededAcks)
1234       Вызывает NeededStrings.Add(Server.ToString())
1236     Объявляет — TArray<FString> ReceivedStrings;
1237     Перебор — for (const FRemoteServerId& Server : MatchingRequest->ReceivedAcks)
1239       Вызывает ReceivedStrings.Add(Server.ToString())
1242     Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnExclusiveAck: %llx NeededAcks=[%ls] ReceivedAcks=[%ls]", Address, *FString::Join(NeededStrings, TEXT(", ")), *FString::Join(ReceivedStrings, TEXT(", ")))
1247     Если (MatchingRequest->AreAcksSatisfied())
1249       Объявляет — SRemoteHeapLineEntry* LineEntry = FindHeapLine(Address);
1253       Вызывает check(LineEntry && LineEntry->Data.Num() > 0)
1256       Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
1257         Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::OnExclusiveAck_SameVersion_Promoted)
1259       Записывает в LineEntry->State значение ERemoteHeapLineState::Exclusive
1260       Операция — LineEntry->LineVersion++
1261       Записывает в LineEntry->LastMutatorServerId значение LocalServerId
1262       Вызывает LineEntry->RemoteServers.Reset()
1264       Вызывает PendingLineRequests.RemoveAtSwap(MatchingIndex, EAllowShrinking::No)
1266       Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "OnExclusiveAck: line %llx promoted to Exclusive", Address)
```

<a id="sym-1246641"></a>

## UE::FRemoteHeap::OnLineDeallocated

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1272 · function

```
void UE::FRemoteHeap::OnLineDeallocated(uint64 Address)
```

AST · строки 1272–1307

```
1274 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1275   Вызывает UE_LOGF(LogRemoteHeap, Verbose, "OnLineDeallocated: %llx", Address)
1276   Ветка препроцессора — #if WITH_DEV_AUTOMATION_TESTS
1277     Вызывает FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow::OnLineDeallocated)
1281   Цикл — for (int32 LineIndex = 0; LineIndex < HeapLines.Num(); LineIndex++)
1283     Если (HeapLines[LineIndex].Address == Address)
1285       Вызывает HeapLines.RemoveAtSwap(LineIndex, EAllowShrinking::No)
1286       Выходит из ближайшего цикла или switch — break;
1291   Цикл — for (int32 PendingIndex = 0; PendingIndex < PendingLineRequests.Num(); PendingIndex++)
1293     Объявляет — int32 PendingIndexReversed = PendingLineRequests.Num() - PendingIndex - 1;
1294     Если (PendingLineRequests[PendingIndexReversed].Address == Address)
1296       Вызывает PendingLineRequests.RemoveAtSwap(PendingIndexReversed, EAllowShrinking::No)
1301   Цикл — for (int32 RequestIndex = 0; RequestIndex < GetRequestCount(); RequestIndex++)
1303     Объявляет — FRemoteHeapRequest* Request = GetRequestByIndex(RequestIndex);
1304     Вызывает Request->RequestedLines.Remove(Address)
```

<a id="sym-1246642"></a>

## UE::FRemoteHeap::ExtractHeapRangeReadonly

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1309 · function

```
void UE::FRemoteHeap::ExtractHeapRangeReadonly(uint64 StartAddress,uint64 Size,void * DstData,bool bWillWriteHint)
```

AST с фрагментами · строки 1309–1409

```
1311 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1312   Объявляет — uint64 LineAddressCursor = StartAddress & RemoteHeapLineMask;
1313   Объявляет — FRemoteServerId OwnerServerId = RemoteHeapGetOwnerServerId(StartAddress);
1315   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "ExtractHeapRangeReadonly StartAddress: %llx Size %llu | Owner %ls | bWillWriteHint %d", StartAddress, Size, *OwnerServerId.ToString(), bWillWriteHint)
1317   Объявляет — uint8* DstCursor = (uint8*)DstData;
1318   Объявляет — uint64 DstAddressCursor = StartAddress;
1319   Объявляет — uint64 DstSizeRemaining = Size;
1321   Объявляет — TArray<uint64, TInlineAllocator<8>> PendingUnavailable;
1323   Цикл с условием — while (DstSizeRemaining)
1325     Объявляет — uint64 LineOffset = DstAddressCursor - LineAddressCursor;
1326     Объявляет — uint64 SizeToCopy = FMath::Min(DstSizeRemaining, RemoteHeapLineSize - LineOffset);
1327     Вызывает check(SizeToCopy > 0)
1328     Вызывает check(SizeToCopy <= Size)
1330     Объявляет — bool bFound = false;
1333     Перебор — for(SRemoteHeapLineData& HeapLine : ActiveRequest->LocalMutatedLines)
1335       Если (HeapLine.Address == LineAddressCursor)
1337         Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "ExtractHeapRangeReadonly: line %llx found in mutable section", LineAddressCursor)
1340         Вызывает FMemory::Memcpy(DstCursor, &HeapLine.Data[(uint32)LineOffset], SizeToCopy)
1342         Записывает в bFound значение true
1343         Выходит из ближайшего цикла или switch — break;
1347     Если (!bFound)
1350       Если (SRemoteHeapLineEntry* HeapLine = FindHeapLine(LineAddressCursor))
1352         Если (HeapLine->State == ERemoteHeapLineState::Exclusive || HeapLine->State == ERemoteHeapLineState::Shared)
1355           Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "ExtractHeapRangeReadonly: line %llx found in readonly section", LineAddressCursor)
1356           Вызывает FMemory::Memcpy(DstCursor, &HeapLine->Data[(uint32)LineOffset], SizeToCopy)
1358           Записывает в bFound значение true
1363     Если (!bFound)
1365       Вызывает PendingUnavailable.Add(LineAddressCursor)
1368     Обновляет LineAddressCursor операцией += с RemoteHeapLineSize
1370     Обновляет DstCursor операцией += с SizeToCopy
1371     Обновляет DstAddressCursor операцией += с SizeToCopy
1372     Обновляет DstSizeRemaining операцией -= с SizeToCopy
1375   Если (PendingUnavailable.Num() > 0)
1377     Операция — UE_AUTORTFM_OPEN { for (uint64 UnavailableLine : PendingUnavailable) { if (bWillWriteHint) { // Write subsumes Read — set Write directly ActiveRequest->RequestedLines.FindOrAdd(UnavailableLine) = ERemoteHeapLineState::Exclusive; } else { // if the line is already requested, don't overwrite it (it might be requested for
					// write, which we don't want to downgrade) ERemoteHeapLineState* Existing = ActiveRequest->RequestedLines.Find(UnavailableLine); if (!Existing) { ActiveRequest->RequestedLines.Add(UnavailableLine, ERemoteHeapLineState::Shared); } } } }
1399     Если (bWillWriteHint)
1401       Вызывает RemoteExecutor::AbortTransactionRequiresDependencies(TEXT("remote heap read (with write hint)"))
1403     Иначе
1405       Вызывает RemoteExecutor::AbortTransactionRequiresDependencies(TEXT("remote heap read"))
```

<a id="sym-1246643"></a>

## UE::FRemoteHeap::InsertHeapRangeMutable

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1411 · function

```
void UE::FRemoteHeap::InsertHeapRangeMutable(uint64 StartAddress,uint64 Size,const void * SrcData)
```

AST с фрагментами · строки 1411–1493

```
1413 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1414   Объявляет — uint64 LineAddressCursor = StartAddress & RemoteHeapLineMask;
1415   Объявляет — FRemoteServerId OwnerServerId = RemoteHeapGetOwnerServerId(StartAddress);
1417   Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "InsertHeapRangeMutable StartAddress: %llx Size %llu | Owner %ls", StartAddress, Size, *OwnerServerId.ToString())
1419   Объявляет — const uint8* SrcCursor = (const uint8*)SrcData;
1420   Объявляет — uint64 SrcAddressCursor = StartAddress;
1421   Объявляет — uint64 SrcSizeRemaining = Size;
1423   Объявляет — TArray<uint64, TInlineAllocator<8>> PendingUnavailable;
1425   Цикл с условием — while (SrcSizeRemaining)
1427     Объявляет — uint64 LineOffset = SrcAddressCursor - LineAddressCursor;
1428     Объявляет — uint64 SizeToCopy = FMath::Min(SrcSizeRemaining, RemoteHeapLineSize - LineOffset);
1429     Вызывает check(SizeToCopy > 0)
1430     Вызывает check(SizeToCopy <= Size)
1432     Объявляет — bool bFound = false;
1435     Перебор — for(SRemoteHeapLineData& MutableHeapLine : ActiveRequest->LocalMutatedLines)
1437       Если (MutableHeapLine.Address == LineAddressCursor)
1441         Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "InsertHeapRangeMutable: line %llx found in mutable section", LineAddressCursor)
1442         Вызывает FMemory::Memcpy(&MutableHeapLine.Data[(uint32)LineOffset], SrcCursor, SizeToCopy)
1444         Записывает в bFound значение true
1445         Выходит из ближайшего цикла или switch — break;
1449     Если (!bFound)
1452       Если (SRemoteHeapLineEntry* HeapLine = FindHeapLine(LineAddressCursor))
1454         Если (HeapLine->State == ERemoteHeapLineState::Exclusive)
1456           Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "InsertHeapRangeMutable: line %llx found in readonly section, moving to mutable", LineAddressCursor)
1459           Объявляет — SRemoteHeapLineData& MutableHeapLine = ActiveRequest->LocalMutatedLines.Emplace_GetRef(*HeapLine);
1460           Вызывает FMemory::Memcpy(&MutableHeapLine.Data[(uint32)LineOffset], SrcCursor, SizeToCopy)
1462           Записывает в bFound значение true
1467     Если (!bFound)
1469       Вызывает PendingUnavailable.Add(LineAddressCursor)
1472     Обновляет LineAddressCursor операцией += с RemoteHeapLineSize
1474     Обновляет SrcCursor операцией += с SizeToCopy
1475     Обновляет SrcAddressCursor операцией += с SizeToCopy
1476     Обновляет SrcSizeRemaining операцией -= с SizeToCopy
1479   Если (PendingUnavailable.Num() > 0)
1481     Операция — UE_AUTORTFM_OPEN { for (uint64 UnavailableLine : PendingUnavailable) { // Write subsumes Read — set Write directly ActiveRequest->RequestedLines.FindOrAdd(UnavailableLine) = ERemoteHeapLineState::Exclusive; } }
1490     Вызывает RemoteExecutor::AbortTransactionRequiresDependencies(TEXT("remote heap write"))
```

<a id="sym-1246644"></a>

## UE::FRemoteHeap::RemoteHeapRead1

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1495 · function

```
uint8 UE::FRemoteHeap::RemoteHeapRead1(uint64 Addr,bool bWillWriteHint)
```

AST · строки 1495–1502

```
1497 Объявляет — uint8 Result = 0;
1498 Вызывает ExtractHeapRangeReadonly(Addr, sizeof(Result), &Result, bWillWriteHint)
1500 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapRead1: %llx %02x", Addr, (uint32)Result)
1501 Возвращает Result
```

<a id="sym-1246645"></a>

## UE::FRemoteHeap::RemoteHeapWrite1

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1504 · function

```
void UE::FRemoteHeap::RemoteHeapWrite1(uint64 Addr,uint8 Value)
```

AST · строки 1504–1508

```
1506 Вызывает InsertHeapRangeMutable(Addr, sizeof(Value), &Value)
1507 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapWrite1: %llx %02x", Addr, (uint32)Value)
```

<a id="sym-1246646"></a>

## UE::FRemoteHeap::RemoteHeapRead2

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1510 · function

```
uint16 UE::FRemoteHeap::RemoteHeapRead2(uint64 Addr,bool bWillWriteHint)
```

AST · строки 1510–1517

```
1512 Объявляет — uint16 Result = 0;
1513 Вызывает ExtractHeapRangeReadonly(Addr, sizeof(Result), &Result, bWillWriteHint)
1515 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapRead2: %llx %04x", Addr, Result)
1516 Возвращает Result
```

<a id="sym-1246647"></a>

## UE::FRemoteHeap::RemoteHeapWrite2

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1519 · function

```
void UE::FRemoteHeap::RemoteHeapWrite2(uint64 Addr,uint16 Value)
```

AST · строки 1519–1523

```
1521 Вызывает InsertHeapRangeMutable(Addr, sizeof(Value), &Value)
1522 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapWrite2: %llx %04x", Addr, Value)
```

<a id="sym-1246648"></a>

## UE::FRemoteHeap::RemoteHeapRead4

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1525 · function

```
uint32 UE::FRemoteHeap::RemoteHeapRead4(uint64 Addr,bool bWillWriteHint)
```

AST · строки 1525–1532

```
1527 Объявляет — uint32 Result = 0;
1528 Вызывает ExtractHeapRangeReadonly(Addr, sizeof(Result), &Result, bWillWriteHint)
1530 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapRead4: %llx %08x", Addr, Result)
1531 Возвращает Result
```

<a id="sym-1246649"></a>

## UE::FRemoteHeap::RemoteHeapWrite4

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1534 · function

```
void UE::FRemoteHeap::RemoteHeapWrite4(uint64 Addr,uint32 Value)
```

AST · строки 1534–1538

```
1536 Вызывает InsertHeapRangeMutable(Addr, sizeof(Value), &Value)
1537 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapWrite4: %llx %08x", Addr, Value)
```

<a id="sym-1246650"></a>

## UE::FRemoteHeap::RemoteHeapRead8

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1540 · function

```
uint64 UE::FRemoteHeap::RemoteHeapRead8(uint64 Addr,bool bWillWriteHint)
```

AST · строки 1540–1547

```
1542 Объявляет — uint64 Result = 0;
1543 Вызывает ExtractHeapRangeReadonly(Addr, sizeof(Result), &Result, bWillWriteHint)
1545 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapRead8: %llx %016llx", Addr, Result)
1546 Возвращает Result
```

<a id="sym-1246651"></a>

## UE::FRemoteHeap::RemoteHeapWrite8

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1549 · function

```
void UE::FRemoteHeap::RemoteHeapWrite8(uint64 Addr,uint64 Value)
```

AST · строки 1549–1553

```
1551 Вызывает InsertHeapRangeMutable(Addr, sizeof(Value), &Value)
1552 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapWrite8: %llx %016llx", Addr, Value)
```

<a id="sym-1246652"></a>

## UE::FRemoteHeap::RemoteHeapRead

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1555 · function

```
void UE::FRemoteHeap::RemoteHeapRead(void * DestPointer,uint64 Size,uint64 SourceAddress,bool bWillWriteHint)
```

AST · строки 1555–1559

```
1557 Вызывает ExtractHeapRangeReadonly(SourceAddress, Size, DestPointer, bWillWriteHint)
1558 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapRead: %llx (size %llu)", SourceAddress, Size)
```

<a id="sym-1246653"></a>

## UE::FRemoteHeap::RemoteHeapWrite

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1561 · function

```
void UE::FRemoteHeap::RemoteHeapWrite(uint64 DestAddress,uint64 Size,const void * SourcePointer)
```

AST · строки 1561–1565

```
1563 Вызывает InsertHeapRangeMutable(DestAddress, Size, SourcePointer)
1564 Вызывает UE_LOGF(LogRemoteHeap, VeryVerbose, "RemoteHeapWrite: %llx (size %llu)", DestAddress, Size)
```

<a id="sym-1246654"></a>

## UE::FRemoteHeap::RemoteHeapAllocate

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1567 · function

```
void * UE::FRemoteHeap::RemoteHeapAllocate(uint64 Size)
```

AST с фрагментами · строки 1567–1616

```
1569 Объявляет — void* Result = nullptr;
1571 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
1575   Записывает в Size значение (Size + RemoteHeapLineSize-1) & RemoteHeapLineMask
1577   Операция — UE_AUTORTFM_OPEN { if (AllocatorOverride) Result = AllocatorOverride->Allocate(AllocatorOverride->Context, Size)
1581   Объявляет — else Result = jit_heap_try_allocate(Size);
1583   Фрагмент с неоднозначным синтаксисом — }
1583   Операция — ;
1585   Вложенное определение — UE_AUTORTFM_ONABORT(this, Result)
1591   Операция — ;
1593   Объявляет — uint64 AllocationBase = (uint64)Result;
1594   Объявляет — uint64 LineAddressCursor = AllocationBase;
1595   Объявляет — uint64 LineAddressEnd = LineAddressCursor + Size;
1597   Цикл с условием — while(LineAddressCursor < LineAddressEnd)
1599     Объявляет — SRemoteHeapLineEntry& NewHeapLine = FRemoteHeap::Instance->HeapLines.Emplace_GetRef();
1600     Записывает в NewHeapLine.Address значение LineAddressCursor
1601     Записывает в NewHeapLine.State значение ERemoteHeapLineState::Exclusive
1602     Записывает в NewHeapLine.LineVersion значение 1
1603     Записывает в NewHeapLine.LastMutatorServerId значение FRemoteHeap::Instance->LocalServerId
1604     Вызывает NewHeapLine.Data.SetNum(RemoteHeapLineSize)
1605     Записывает в NewHeapLine.AllocationBase значение AllocationBase
1606     Записывает в NewHeapLine.AllocationSize значение Size
1608     Обновляет LineAddressCursor операцией += с RemoteHeapLineSize
1611   Вызывает UE_LOGF(LogRemoteHeap, Verbose, "RemoteHeapAllocate: %llx (size %llu)", Result, Size)
1615 Возвращает Result
```

<a id="sym-1246655"></a>

## UE::FRemoteHeap::RemoteHeapDeallocate

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1618 · function

```
void UE::FRemoteHeap::RemoteHeapDeallocate(void * Ptr)
```

Текст тела в диапазоне Ctags · строки 1618–1710

```
1620 Условие в исходнике — if (Ptr == nullptr)
1621 Возвращает — return;
1623 Директива препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE && UE_AUTORTFM
1624 Строка реализации — uint64 Address = 0;
1625 Строка реализации — FMemory::Memcpy(&Address, &Ptr, sizeof(uint64));
1627 Строка реализации — uint64 LineAddress = Address & RemoteHeapLineMask;
1628 Строка реализации — check(Address == LineAddress);
1629 Строка реализации — FRemoteServerId OwnerServer = RemoteHeapGetOwnerServerId(Address);
1631 Условие в исходнике — if (OwnerServer != LocalServerId)
1638 Строка реализации — UE_AUTORTFM_ONCOMMIT(this, Address, OwnerServer)
1640 Строка реализации — UE_LOGF(LogRemoteHeap, Verbose, "RemoteHeapDeallocate (remote %ls): %llx", *OwnerServer.ToString(), Address);
1641 Строка реализации — RemoteHeapDeallocateDelegate.ExecuteIfBound(Address, OwnerServer);
1643 Возвращает — return;
1648 Строка реализации — const SRemoteHeapLineEntry* FirstLine = FindHeapLine(LineAddress);
1649 Строка реализации — check(FirstLine != nullptr);
1650 Строка реализации — uint64 AllocBase = FirstLine->AllocationBase;
1651 Строка реализации — uint64 AllocSize = FirstLine->AllocationSize;
1653 Строка реализации — check(AllocBase != 0 && AllocSize != 0);
1654 Строка реализации — check(Address == AllocBase);
1659 Строка реализации — bool bAllExclusive = true;
1661 Цикл — for (uint64 LineCursor = AllocBase; LineCursor < AllocBase + AllocSize; LineCursor += RemoteHeapLineSize)
1663 Строка реализации — const SRemoteHeapLineEntry* HeapLine = FindHeapLine(LineCursor);
1664 Условие в исходнике — if (!HeapLine || HeapLine->State != ERemoteHeapLineState::Exclusive)
1666 Строка реализации — bAllExclusive = false;
1667 Строка реализации — break;
1671 Условие в исходнике — if (!bAllExclusive)
1675 Строка реализации — UE_AUTORTFM_OPEN
1677 Цикл — for (uint64 LineCursor = AllocBase; LineCursor < AllocBase + AllocSize; LineCursor += RemoteHeapLineSize)
1679 Строка реализации — ActiveRequest->RequestedLines.FindOrAdd(LineCursor) = ERemoteHeapLineState::Exclusive;
1682 Строка реализации — RemoteExecutor::AbortTransactionRequiresDependencies(TEXT("remote heap deallocate requires exclusive"));
1683 Возвращает — return;
1686 Строка реализации — UE_AUTORTFM_ONCOMMIT(this, Ptr, Address, AllocBase, AllocSize)
1688 Строка реализации — UE_LOGF(LogRemoteHeap, Verbose, "RemoteHeapDeallocate (local): %llx", Address);
1689 Условие в исходнике — if (AllocatorOverride)
1691 Строка реализации — AllocatorOverride->Deallocate(AllocatorOverride->Context, (void*)Ptr);
1693 Альтернативная ветвь — else
1695 Строка реализации — jit_heap_deallocate((void*)Ptr);
1699 Цикл — for (int32 LineIndex = 0; LineIndex < HeapLines.Num(); LineIndex++)
1701 Строка реализации — int32 LineIndexReversed = HeapLines.Num() - LineIndex - 1;
1702 Условие в исходнике — if (HeapLines[LineIndexReversed].AllocationBase == AllocBase)
1704 Строка реализации — HeapLines.RemoveAtSwap(LineIndexReversed, EAllowShrinking::No);
1709 Директива препроцессора — #endif
```

<a id="sym-1246656"></a>

## UE::RemoteHeapOnLineReceived

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1712 · function

```
void UE::RemoteHeapOnLineReceived(uint64 Address,const TArray<uint8> & Data,FRemoteServerId LastMutatorServerId,uint64 LineVersion,FRemoteServerId SenderServerId,uint64 AllocationBase,uint64 AllocationSize)
```

Передаёт управление FRemoteHeap::Instance->OnLineReceived с аргументами Address, Data, LastMutatorServerId, LineVersion, SenderServerId, AllocationBase, AllocationSize. Сам вызов записан как отдельная инструкция.

AST · строки 1712–1718

```
1717 Вызывает FRemoteHeap::Instance->OnLineReceived(Address, Data, LastMutatorServerId, LineVersion, SenderServerId, AllocationBase, AllocationSize)
```

<a id="sym-1246657"></a>

## UE::RemoteHeapOnLineRequested

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1720 · function

```
void UE::RemoteHeapOnLineRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination)
```

Передаёт управление FRemoteHeap::Instance->OnReadLineRequested с аргументами Address, Priority, Destination. Сам вызов записан как отдельная инструкция.

AST · строки 1720–1723

```
1722 Вызывает FRemoteHeap::Instance->OnReadLineRequested(Address, Priority, Destination)
```

<a id="sym-1246658"></a>

## UE::RemoteHeapOnExclusiveRequested

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1725 · function

```
void UE::RemoteHeapOnExclusiveRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination,bool bNeedsData)
```

Передаёт управление FRemoteHeap::Instance->OnExclusiveRequested с аргументами Address, Priority, Destination, bNeedsData. Сам вызов записан как отдельная инструкция.

AST · строки 1725–1729

```
1728 Вызывает FRemoteHeap::Instance->OnExclusiveRequested(Address, Priority, Destination, bNeedsData)
```

<a id="sym-1246659"></a>

## UE::RemoteHeapOnExclusiveAck

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1731 · function

```
void UE::RemoteHeapOnExclusiveAck(uint64 Address,uint64 LineVersion,FRemoteServerId AckingServer,const TArray<FRemoteServerId> & ForwardedServers)
```

Передаёт управление FRemoteHeap::Instance->OnExclusiveAck с аргументами Address, LineVersion, AckingServer, ForwardedServers. Сам вызов записан как отдельная инструкция.

AST · строки 1731–1736

```
1735 Вызывает FRemoteHeap::Instance->OnExclusiveAck(Address, LineVersion, AckingServer, ForwardedServers)
```

<a id="sym-1246660"></a>

## UE::RemoteHeapOnLineDeallocated

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1738 · function

```
void UE::RemoteHeapOnLineDeallocated(uint64 Address)
```

Передаёт управление FRemoteHeap::Instance->OnLineDeallocated с аргументами Address. Сам вызов записан как отдельная инструкция.

AST · строки 1738–1741

```
1740 Вызывает FRemoteHeap::Instance->OnLineDeallocated(Address)
```

<a id="sym-1246661"></a>

## UE::RemoteHeapDeallocate

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1743 · function

```
void UE::RemoteHeapDeallocate(uint64 Address)
```

AST · строки 1743–1746

```
1745 Вызывает FRemoteHeap::Instance->RemoteHeapDeallocate((void*)Address)
```

<a id="sym-1246662"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1748 · function

```
void UE::FRemoteHeapAllocator::ForAnyElementType::ResizeAllocation(FRemoteHeapAllocator::SizeType CurrentNum,FRemoteHeapAllocator::SizeType NewMax,FRemoteHeapAllocator::SizeType NumBytesPerElement)
```

Границы Ctags · строки 1748–1767

```
1750 Если (NewMax == 0)
1752   Вызывает FRemoteHeap::Instance->RemoteHeapDeallocate(Allocation)
1753   Записывает в Allocation значение nullptr
1755 Иначе
1757   Объявляет — void* NewMemory = FRemoteHeap::Instance->RemoteHeapAllocate(NewMax * NumBytesPerElement);
1759   Если (CurrentNum != 0)
1761     Вызывает FMemory::Memcpy(NewMemory, Allocation, CurrentNum * NumBytesPerElement)
1764   Вызывает FRemoteHeap::Instance->RemoteHeapDeallocate(Allocation)
1765   Записывает в Allocation значение NewMemory
```

<a id="sym-1246663"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1769 · function

```
UE::FRemoteHeapAllocator::ForAnyElementType::~ForAnyElementType()
```

Границы Ctags · строки 1769–1773

```
1771 Вызывает FRemoteHeap::Instance->RemoteHeapDeallocate(Allocation)
1772 Записывает в Allocation значение nullptr
```

<a id="sym-1246664"></a>

## UE::RemoteObject::IsPointerOnRemoteHeap

Source/Runtime/CoreUObject/Private/UObject/RemoteHeap.cpp, строка 1775 · function

```
bool UE::RemoteObject::IsPointerOnRemoteHeap(const void * Pointer)
```

AST · строки 1775–1785

```
1777 Операция — union { const void* P; uint64 Value; }
1783 Записывает в P значение Pointer
1784 Возвращает (Value & 0xFF00000000000000ull) == RemoteHeapBaseAddress
```

<a id="sym-1246665"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(LogRemoteObject)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1246666"></a>

## __anona915dbb50102

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 40 · function

```
__anona915dbb50102(IConsoleVariable*)
```

Лямбда AST · строки 40–45

```
39 Захват лямбды — []
41 Если (GRemoteIdToStringVerbosity <= (int32)ERemoteIdToStringVerbosity::Default || GRemoteIdToStringVerbosity > (int32)ERemoteIdToStringVerbosity::Max)
43   Записывает в GRemoteIdToStringVerbosity значение (int32)ERemoteIdToStringVerbosity::Id
```

<a id="sym-1246667"></a>

## FRemoteServerId::GlobalServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 47 · prototype

```
FRemoteServerId FRemoteServerId::GlobalServerId(ERemoteServerIdConstants::Local)
```

Реализация для этой записи пока не установлена.

<a id="sym-1246668"></a>

## AssignGlobalServerIdDebuggingState

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 49 · function

```
void AssignGlobalServerIdDebuggingState()
```

AST · строки 49–55

```
52 Объявляет — constexpr FGuid GGlobalServerIdGuid = FGuid(0xCF8B6D3D, 0x3185453C, 0xAF1288EB, 0x19245359);
54 Операция — (void)::UE::Core::FVisualizerDebuggingState::Assign(GGlobalServerIdGuid, &FRemoteServerId::GlobalServerId)
```

<a id="sym-1246669"></a>

## FRemoteServerId::InitGlobalServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 57 · function

```
void FRemoteServerId::InitGlobalServerId(FRemoteServerId Id)
```

AST · строки 57–63

```
60 Вызывает checkf(GlobalServerId.Id == (uint32)ERemoteServerIdConstants::Local || (!FRemoteObjectId::RemoteObjectSupportCompiledIn && !GlobalServerId.IsValid()), TEXT("Global server id has already been initialized (%s)"), *GlobalServerId.ToString())
62 Записывает в GlobalServerId значение Id
```

<a id="sym-1246670"></a>

## FRemoteServerId::IsGlobalServerIdInitialized

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 65 · function

```
bool FRemoteServerId::IsGlobalServerIdInitialized()
```

AST · строки 65–71

```
70 Возвращает GlobalServerId.Id != (uint32)ERemoteServerIdConstants::Local
```

<a id="sym-1246671"></a>

## UE::RemoteObject::Private::FRemoteObjectStubMap::~FRemoteObjectStubMap

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 93 · function

```
UE::RemoteObject::Private::FRemoteObjectStubMap::~FRemoteObjectStubMap()
```

AST · строки 93–99

```
95 Перебор — for (TPair<FRemoteObjectId, UE::RemoteObject::Handle::FRemoteObjectStub*>& Pair : *this)
97   Операция — delete Pair.Value
```

<a id="sym-1246672"></a>

## UE::RemoteObject::Private::FRemoteObjectStubMap::FindOrAdd

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 101 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * & UE::RemoteObject::Private::FRemoteObjectStubMap::FindOrAdd(FRemoteObjectId Id)
```

Границы Ctags · строки 101–104

```
103 Возвращает Super::FindOrAdd(UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized(Id))
```

<a id="sym-1246673"></a>

## UE::RemoteObject::Private::FRemoteObjectStubMap::Find

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 106 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FRemoteObjectStubMap::Find(FRemoteObjectId Id) const
```

AST · строки 106–112

```
108 Объявляет — using namespace UE::RemoteObject::Handle;
110 Объявляет — UE::RemoteObject::Handle::FRemoteObjectStub* const* ExistingStub = Super::Find(UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized(Id));
111 Возвращает ExistingStub ? *ExistingStub : nullptr
```

<a id="sym-1246674"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::~FRemoteObjectMaps

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 125 · function

```
UE::RemoteObject::Private::FRemoteObjectMaps::~FRemoteObjectMaps()
```

AST · строки 125–132

```
127 Перебор — for (TPair<FRemoteObjectId, FRemoteObjectPathName*>& Pair : AssetPaths)
129   Операция — delete Pair.Value
```

<a id="sym-1246675"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::FindStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 133 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FRemoteObjectMaps::FindStub(FRemoteObjectId Id)
```

AST · строки 133–139

```
135 Объявляет — using namespace UE::RemoteObject::Handle;
137 Объявляет — UE::TScopeLock MapLock(ObjectMapCritical);
138 Возвращает RemoteObjects.Find(Id)
```

<a id="sym-1246676"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::FindOrAddStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 141 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FRemoteObjectMaps::FindOrAddStub(FRemoteObjectId Id,FRemoteServerId ResidentServerId=FRemoteServerId ())
```

AST · строки 141–164

```
143 Объявляет — using namespace UE::RemoteObject::Handle;
145 Объявляет — UE::TScopeLock MapLock(ObjectMapCritical);
146 Объявляет — FRemoteObjectStub*& Stub = RemoteObjects.FindOrAdd(Id);
147 Если (!Stub)
149   Записывает в Stub значение new FRemoteObjectStub()
150   Записывает в Stub->Id значение Id
154   Объявляет — FRemoteServerId ObjectServerId = Id.GetServerId();
155   Записывает в Stub->OwningServerId значение ObjectServerId.IsValid() ? ObjectServerId : FRemoteServerId::GetLocalServerId()
156   Записывает в Stub->ResidentServerId значение ResidentServerId.IsValid() ? ResidentServerId : Stub->OwningServerId
158 Иначе
158   Если (ResidentServerId.IsValid())
161     Записывает в Stub->ResidentServerId значение ResidentServerId
163 Возвращает Stub
```

<a id="sym-1246677"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::FindOrAddStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 166 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FRemoteObjectMaps::FindOrAddStub(const UObject * Object,FRemoteServerId ResidentServerId=FRemoteServerId ())
```

AST · строки 166–193

```
168 Объявляет — using namespace UE::RemoteObject::Handle;
169 Объявляет — using namespace UE::CoreUObject::Private;
171 Вызывает checkf(Object, TEXT("Unable to add a stub for a null object"))
173 Объявляет — UE::TScopeLock MapLock(ObjectMapCritical);
174 Объявляет — FRemoteObjectStub* Stub = FindOrAddStub(FRemoteObjectId(Object), ResidentServerId);
177 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
178 Вызывает checkf(ObjectItem, TEXT("Attempting to get a serial number for an object that does not exist in the global UObject array (it's possible GUObjectArray is not initialized yet, ObjectIndex=%d)"), GUObjectArray.ObjectToIndex(Object))
179 Записывает в Stub->SerialNumber значение ObjectItem->GetSerialNumber()
180 Записывает в Stub->Name значение Object->GetFName()
181 Записывает в Stub->bWasGarbage значение !IsValid(Object)
182 Если (UObject* Outer = FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object))
184   Записывает в Stub->OuterId значение FObjectHandleUtils::GetRemoteId(Outer)
187 Если (!Stub->Class.IsValid())
189   Записывает в Stub->Class значение FRemoteObjectClass(Object->GetClass())
192 Возвращает Stub
```

<a id="sym-1246678"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::StoreAssetPath

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 195 · function

```
FRemoteObjectPathName * UE::RemoteObject::Private::FRemoteObjectMaps::StoreAssetPath(UObject * InObject)
```

AST · строки 195–204

```
197 Объявляет — FRemoteObjectId ObjectId(InObject);
198 Объявляет — FRemoteObjectPathName*& Path = AssetPaths.FindOrAdd(ObjectId);
199 Если (!Path)
201   Записывает в Path значение new FRemoteObjectPathName(InObject)
203 Возвращает Path
```

<a id="sym-1246679"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::FindAssetPath

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 206 · function

```
FRemoteObjectPathName * UE::RemoteObject::Private::FRemoteObjectMaps::FindAssetPath(FRemoteObjectId ObjectId)
```

AST · строки 206–210

```
208 Объявляет — FRemoteObjectPathName** PathName = AssetPaths.Find(ObjectId);
209 Возвращает PathName ? *PathName : nullptr
```

<a id="sym-1246680"></a>

## UE::RemoteObject::Private::FRemoteObjectMaps::ForEachStubWithMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 212 · function

```
void UE::RemoteObject::Private::FRemoteObjectMaps::ForEachStubWithMigratedData(TFunctionRef<bool (UE::RemoteObject::Handle::FRemoteObjectStub *)> Operation)
```

AST · строки 212–228

```
214 Объявляет — using namespace UE::RemoteObject::Handle;
216 Объявляет — UE::TScopeLock MapLock(ObjectMapCritical);
217 Перебор — for (TPair<FRemoteObjectId,FRemoteObjectStub*>& Pair : RemoteObjects)
219   Объявляет — FRemoteObjectStub* Stub = Pair.Value;
220   Если (Stub->MigratedData && Stub->MigratedData->State != EMigratedDataState::Completed)
222     Если (!Operation(Stub))
224       Завершает вызов без значения
```

<a id="sym-1246681"></a>

## UE::RemoteObject::Private::InitServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 232 · function

```
void UE::RemoteObject::Private::InitServerId()
```

AST · строки 232–260

```
234 Объявляет — FRemoteServerId GlobalServerId;
235 Объявляет — FString ServerId;
236 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
237 Если (!FParse::Value(CommandLine, TEXT("MultiServerLocalId="), ServerId))
239   Если (!FParse::Value(CommandLine, TEXT("LocalPeerId="), ServerId))
241     Объявляет — int ListenPort = 0;
242     Если (FParse::Param(CommandLine, TEXT("MultiServerLocalHost")) && FParse::Value(CommandLine, TEXT("Port="), ListenPort))
244       Если (ListenPort > 0)
246         Записывает в ServerId значение FString::FromInt(ListenPort % 1000)
251 Если (!ServerId.IsEmpty())
253   Записывает в GlobalServerId значение FRemoteServerId::FromString(ServerId)
254   Вызывает checkf(GlobalServerId.IsValid(), TEXT("Remote ServerId is not valid"))
256   Вызывает FRemoteServerId::InitGlobalServerId(GlobalServerId)
259 Вызывает UE_LOGF(LogRemoteObject, Display, "Global Server Id: %ls", *FRemoteServerId::GetLocalServerId().ToString())
```

<a id="sym-1246682"></a>

## UE::RemoteObject::Private::InitRemoteObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 262 · function

```
void UE::RemoteObject::Private::InitRemoteObjects()
```

AST · строки 262–320

```
264 Вызывает AssignGlobalServerIdDebuggingState()
266 Если (!FRemoteObjectId::RemoteObjectSupportCompiledIn)
268   Вызывает FRemoteServerId::InitGlobalServerId(FRemoteServerId())
270   Завершает вызов без значения
273 Записывает в ObjectMaps значение new FRemoteObjectMaps()
275 Если (GConfig)
278   Вызывает GConfig->GetInt(TEXT("Core.System.Experimental"), TEXT("ro.InitRemoteServerIdBeforeUObjectInit"), GInitRemoteServerIdBeforeUObjectInit, GEngineIni)
280 Если (GInitRemoteServerIdBeforeUObjectInit)
282   Вызывает InitServerId()
285 Если (!UE::RemoteObject::Transfer::RemoteObjectTransferDelegate.IsBound())
287   Вызывает UE::RemoteObject::Transfer::RemoteObjectTransferDelegate.BindStatic(&UE::RemoteObject::Serialization::Disk::SaveObjectToDisk)
289 Если (!UE::RemoteObject::Transfer::RequestRemoteObjectDelegate.IsBound())
291   Вызывает UE::RemoteObject::Transfer::RequestRemoteObjectDelegate.BindLambda( [](FRemoteWorkPriority RequestPriority, FRemoteObjectId ObjectId, FRemoteServerId LastKnownResidentServerId, FRemoteServerId DestinationServerId) { // Turns a request into an immediate load FUObjectMigrationContext MigrationContext { .ObjectId = ObjectId, .RemoteServerId = DestinationServerId, .OwnerServerId = LastKnownResidentServerId, .MigrationSide = EObjectMigrationSide::Receive }; UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk(MigrationContext); } )
303 Если (!UE::RemoteObject::Transfer::StoreRemoteObjectDataDelegate.IsBound())
305   Вызывает UE::RemoteObject::Transfer::StoreRemoteObjectDataDelegate.BindStatic(&UE::RemoteObject::Serialization::Disk::SaveObjectToDisk)
307 Если (!UE::RemoteObject::Transfer::RestoreRemoteObjectDataDelegate.IsBound())
309   Вызывает UE::RemoteObject::Transfer::RestoreRemoteObjectDataDelegate.BindStatic(&UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk)
312 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
314   Если (UObjectBaseUtility::IsGarbageEliminationEnabled())
316     Вызывает UE_LOGF(LogRemoteObject, Warning, "Disabling garbage elimination support because remote object support is enabled and these features are mutually exclusive")
317     Вызывает UObjectBaseUtility::SetGarbageEliminationEnabled(false)
```

<a id="sym-1246683"></a>

## UE::RemoteObject::Private::InitRemoteObjects::__anona915dbb50202

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 293 · function

```
UE::RemoteObject::Private::InitRemoteObjects::__anona915dbb50202(FRemoteWorkPriority RequestPriority, FRemoteObjectId ObjectId, FRemoteServerId LastKnownResidentServerId, FRemoteServerId DestinationServerId)
```

Лямбда AST · строки 293–300

```
292 Захват лямбды — []
295 Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = ObjectId, .RemoteServerId = DestinationServerId, .OwnerServerId = LastKnownResidentServerId, .MigrationSide = EObjectMigrationSide::Receive };
299 Вызывает UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk(MigrationContext)
```

<a id="sym-1246684"></a>

## UE::RemoteObject::Private::ShutdownRemoteObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 322 · function

```
void UE::RemoteObject::Private::ShutdownRemoteObjects()
```

AST · строки 322–326

```
324 Операция — delete ObjectMaps
325 Записывает в ObjectMaps значение nullptr
```

<a id="sym-1246685"></a>

## UE::RemoteObject::Private::FindOrAddRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 328 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FindOrAddRemoteObjectStub(FRemoteObjectId ObjectId,FRemoteServerId ResidentServerId)
```

AST · строки 328–332

```
330 Вызывает checkf(ObjectMaps, TEXT("FindOrAddRemoteObjectStub(%s, %s): Remote object system is not initialized"), *ObjectId.ToString(), *ResidentServerId.ToString())
331 Возвращает ObjectMaps->FindOrAddStub(ObjectId, ResidentServerId)
```

<a id="sym-1246686"></a>

## UE::RemoteObject::Private::RegisterSharedObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 334 · function

```
void UE::RemoteObject::Private::RegisterSharedObject(UObject * Object)
```

Передаёт управление MarkAsRemoteReference с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 334–337

```
336 Вызывает MarkAsRemoteReference(Object)
```

<a id="sym-1246687"></a>

## UE::RemoteObject::Private::SetResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 339 · function

```
void UE::RemoteObject::Private::SetResidence(UObject * Object,EResidence Residence,FRemoteServerId ResidentServerId)
```

AST · строки 339–390

```
341 Объявляет — using namespace UE::RemoteObject::Handle;
343 Операция — static_assert(sizeof(FObjectHandle) == sizeof(UObject*));
345 Вызывает checkf(ObjectMaps, TEXT("Trying to set residence for %s to %s but the remote object system is not initialized!"), *GetPathNameSafe(Object), EnumToString(Residence))
346 Вызывает checkf(Object, TEXT("Trying to set residence for a null object!"))
347 Вызывает checkf(Residence == EResidence::Remote || ResidentServerId.IsLocal(), TEXT("Setting residence for %s to %s with a non-local server id (%s)"), *GetPathNameSafe(Object), EnumToString(Residence), *ResidentServerId.ToString())
348 Вызывает ensureMsgf(!Object->HasAnyFlags(EObjectFlags::RF_ClassDefaultObject | EObjectFlags::RF_ArchetypeObject), TEXT("We're about to set an ArchetypeObject %s as remote reference"), *GetNameSafe(Object))
350 Объявляет — EInternalObjectFlags ClearFlags = EInternalObjectFlags::None;
351 Объявляет — EInternalObjectFlags SetFlags = EInternalObjectFlags::None;
353 Выбор ветви — switch (Residence)
355   Ветка EResidence::Local
357     Записывает в ClearFlags значение (EInternalObjectFlags::Remote | EInternalObjectFlags::LocalNotReady)
358     Записывает в SetFlags значение EInternalObjectFlags::RemoteReference
360     Выходит из ближайшего цикла или switch — break;
361   Ветка EResidence::LocalNotReady
363     Записывает в ClearFlags значение EInternalObjectFlags::Remote
364     Записывает в SetFlags значение (EInternalObjectFlags::RemoteReference | EInternalObjectFlags::LocalNotReady)
366     Выходит из ближайшего цикла или switch — break;
367   Ветка EResidence::Remote
369     Записывает в ClearFlags значение (EInternalObjectFlags_RootFlags | EInternalObjectFlags::RemoteReference | EInternalObjectFlags::Borrowed | EInternalObjectFlags::LocalNotReady)
370     Записывает в SetFlags значение EInternalObjectFlags::Remote
372     Выходит из ближайшего цикла или switch — break;
373   Ветка default
374     Вызывает checkf(false, TEXT("Attempted to set an unknown residence (%d) for %s"), (int32)Residence, *GetPathNameSafe(Object))
375     Выходит из ближайшего цикла или switch — break;
378 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
379 Вызывает ObjectItem->ClearFlags(ClearFlags)
380 Вызывает ObjectItem->SetFlags(SetFlags)
381 Если (FRemoteObjectStub* Stub = ObjectMaps->FindOrAddStub(Object, ResidentServerId))
383   Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "Setting residence for %ls %ls to %ls", *Stub->Id.ToString(), *GetPathNameSafe(Object), EnumToString(Residence))
385   Вызывает checkf(Residence != EResidence::LocalNotReady || Stub->MigratedData, TEXT("Setting residence for %s to LocalNotReady is only possible if the stub references migrated data"), *Stub->Id.ToString(ERemoteIdToStringVerbosity::PathName))
387   Вызывает checkf(Residence == EResidence::LocalNotReady || !Stub->MigratedData, TEXT("Setting residence for %s to %s is only possible if the stub does NOT reference migrated data"), *Stub->Id.ToString(ERemoteIdToStringVerbosity::PathName), EnumToString(Residence))
```

<a id="sym-1246688"></a>

## UE::RemoteObject::Private::MarkAsRemote

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 392 · function

```
void UE::RemoteObject::Private::MarkAsRemote(UObject * Object,FRemoteServerId ResidentServerId)
```

Передаёт управление SetResidence с аргументами Object, EResidence::Remote, ResidentServerId. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает SetResidence(Object, EResidence::Remote, ResidentServerId)
```

<a id="sym-1246689"></a>

## UE::RemoteObject::Private::MarkAsRemoteReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 397 · function

```
void UE::RemoteObject::Private::MarkAsRemoteReference(const UObject * Object)
```

AST · строки 397–403

```
399 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
400   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
401   Вызывает ObjectItem->SetFlags(EInternalObjectFlags::RemoteReference)
```

<a id="sym-1246690"></a>

## UE::RemoteObject::Private::IsRemoteReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 405 · function

```
bool UE::RemoteObject::Private::IsRemoteReference(const UObject * Object)
```

AST · строки 405–412

```
407 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
408   Возвращает Object->HasAnyInternalFlags(EInternalObjectFlags::RemoteReference)
409   Ветка препроцессора — #else
410     Возвращает false
```

<a id="sym-1246691"></a>

## UE::RemoteObject::Private::MarkAsBorrowed

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 414 · function

```
void UE::RemoteObject::Private::MarkAsBorrowed(UObject * Object)
```

AST · строки 414–420

```
416 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
417   Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
418   Вызывает ObjectItem->SetFlags(EInternalObjectFlags::Borrowed)
```

<a id="sym-1246692"></a>

## UE::RemoteObject::Private::IsBorrowed

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 422 · function

```
bool UE::RemoteObject::Private::IsBorrowed(const UObject * Object)
```

AST · строки 422–429

```
424 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
425   Возвращает Object->HasAnyInternalFlags(EInternalObjectFlags::Borrowed)
426   Ветка препроцессора — #else
427     Возвращает false
```

<a id="sym-1246693"></a>

## UE::RemoteObject::Private::MarkAsLocal

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 431 · function

```
void UE::RemoteObject::Private::MarkAsLocal(UObject * Object)
```

AST · строки 431–434

```
433 Вызывает SetResidence(Object, EResidence::Local, FRemoteServerId::GetLocalServerId())
```

<a id="sym-1246694"></a>

## UE::RemoteObject::Private::StoreAssetPath

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 436 · function

```
void UE::RemoteObject::Private::StoreAssetPath(UObject * Object)
```

AST · строки 436–441

```
439 Вызывает ObjectMaps->FindOrAddStub(Object, FRemoteServerId(ERemoteServerIdConstants::Asset))
440 Вызывает ObjectMaps->StoreAssetPath(Object)
```

<a id="sym-1246695"></a>

## UE::RemoteObject::Private::FindAssetPath

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 443 · function

```
FRemoteObjectPathName * UE::RemoteObject::Private::FindAssetPath(FRemoteObjectId RemoteId)
```

Возвращает результат ObjectMaps->FindAssetPath с аргументами RemoteId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает ObjectMaps->FindAssetPath(RemoteId)
```

<a id="sym-1246696"></a>

## UE::RemoteObject::Private::FindRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 448 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FindRemoteObjectStub(FRemoteObjectId ObjectId)
```

AST · строки 448–451

```
450 Возвращает ObjectMaps ? ObjectMaps->FindStub(ObjectId) : nullptr
```

<a id="sym-1246697"></a>

## UE::RemoteObject::Private::GetServerBaseNameForUniqueName

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 453 · function

```
FName UE::RemoteObject::Private::GetServerBaseNameForUniqueName(const UClass * Class)
```

AST · строки 453–465

```
455 Объявляет — using namespace UE::RemoteObject;
457 Вызывает checkf(Class, TEXT("Unable to generate base name for a unique object name without the object's Class"))
460 Если (FRemoteServerId::IsGlobalServerIdInitialized() && Class->GetFName() != NAME_Package)
462   Возвращает *FString::Printf(TEXT("%s_S%s"), *Class->GetFName().GetPlainNameString(), *FRemoteServerId::GetLocalServerId().ToString())
464 Возвращает Class->GetFName()
```

<a id="sym-1246698"></a>

## UE::RemoteObject::Private::FUnsafeToMigrateScope::FUnsafeToMigrateScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 467 · function

```
UE::RemoteObject::Private::FUnsafeToMigrateScope::FUnsafeToMigrateScope()
```

AST · строки 467–470

```
469 Операция — UnsafeToMigrateObjects++
```

<a id="sym-1246699"></a>

## UE::RemoteObject::Private::FUnsafeToMigrateScope::~FUnsafeToMigrateScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 471 · function

```
UE::RemoteObject::Private::FUnsafeToMigrateScope::~FUnsafeToMigrateScope()
```

AST · строки 471–475

```
473 Операция — UnsafeToMigrateObjects--
474 Вызывает check(UnsafeToMigrateObjects >= 0)
```

<a id="sym-1246700"></a>

## UE::RemoteObject::Private::IsSafeToMigrateObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 477 · function

```
bool UE::RemoteObject::Private::IsSafeToMigrateObjects()
```

AST · строки 477–481

```
480 Возвращает !(GIsGarbageCollecting || UnsafeToMigrateObjects)
```

<a id="sym-1246701"></a>

## UE::RemoteObject::Private::IsForceReturnObjectHandles

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 483 · function

```
bool UE::RemoteObject::Private::IsForceReturnObjectHandles()
```

Результат определяет оператор > для левого операнда GForceReturnObjectHandles и правого операнда 0.

AST · строки 483–486

```
485 Возвращает GForceReturnObjectHandles > 0
```

<a id="sym-1246702"></a>

## UE::RemoteObject::Private::IsRemoteObjectSystemInitialized

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 488 · function

```
bool UE::RemoteObject::Private::IsRemoteObjectSystemInitialized()
```

AST · строки 488–491

```
490 Возвращает !!ObjectMaps
```

<a id="sym-1246703"></a>

## UE::RemoteObject::Private::FScopedForceReturnObjectHandles::FScopedForceReturnObjectHandles

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 493 · function

```
UE::RemoteObject::Private::FScopedForceReturnObjectHandles::FScopedForceReturnObjectHandles()
```

AST · строки 493–496

```
495 Операция — Private::GForceReturnObjectHandles++
```

<a id="sym-1246704"></a>

## UE::RemoteObject::Private::FScopedForceReturnObjectHandles::~FScopedForceReturnObjectHandles

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 498 · function

```
UE::RemoteObject::Private::FScopedForceReturnObjectHandles::~FScopedForceReturnObjectHandles()
```

AST · строки 498–502

```
500 Операция — Private::GForceReturnObjectHandles--
501 Вызывает check(Private::GForceReturnObjectHandles >= 0)
```

<a id="sym-1246705"></a>

## UE::RemoteObject::Private::ForEachStubWithMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 504 · function

```
void UE::RemoteObject::Private::ForEachStubWithMigratedData(TFunctionRef<bool (UE::RemoteObject::Handle::FRemoteObjectStub *)> Operation)
```

AST · строки 504–510

```
506 Если (ObjectMaps)
508   Вызывает ObjectMaps->ForEachStubWithMigratedData(Operation)
```

<a id="sym-1246706"></a>

## UE::RemoteObject::Private::SetTransactionallyPostMigratingObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 512 · function

```
void UE::RemoteObject::Private::SetTransactionallyPostMigratingObjects(bool bIsPostMigrating)
```

AST с фрагментами · строки 512–516

```
514 Вызывает checkf(IsInGameThread(), TEXT("Starting to transactionally post migrate objects outside of the game thread. This is not supported."))
515 Записывает в GIsTransactionallyPostMigratingObjects значение bIsPostMigrating
```

<a id="sym-1246707"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::FRemoteObjectClass

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 523 · function

```
UE::RemoteObject::Handle::FRemoteObjectClass::FRemoteObjectClass(UClass * InClass)
```

AST · строки 523–541

```
525 Вызывает checkf(InClass, TEXT("FRemoteClassStub requires a valid class"))
527 Если (InClass->IsNative())
530   Записывает в PathNameOrClass значение UPTRINT(InClass)
532 Иначе
539   Записывает в PathNameOrClass значение UPTRINT(UE::RemoteObject::Private::ObjectMaps->StoreAssetPath(InClass)) | 1
```

<a id="sym-1246708"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::GetClass

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 543 · function

```
UClass * UE::RemoteObject::Handle::FRemoteObjectClass::GetClass() const
```

AST · строки 543–555

```
545 Если (IsNative())
547   Возвращает reinterpret_cast<UClass*>(PathNameOrClass)
549 Иначе
551   Объявляет — const FRemoteObjectPathName* PathName = reinterpret_cast<const FRemoteObjectPathName*>(PathNameOrClass & ~UPTRINT(1));
553   Возвращает Cast<UClass>(PathName->Resolve())
```

<a id="sym-1246709"></a>

## UE::RemoteObject::Handle::FRemoteObjectStub::FRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 557 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub::FRemoteObjectStub(UObject * Object)
```

AST · строки 557–571

```
559 Объявляет — using namespace UE::CoreUObject::Private;
561 Если (Object)
563   Записывает в Id значение FObjectHandleUtils::GetRemoteId(Object)
564   Записывает в Class значение FRemoteObjectClass(Object->GetClass())
565   Записывает в bWasGarbage значение !IsValid(Object)
566   Если (UObject* Outer = FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object))
568     Записывает в OuterId значение FObjectHandleUtils::GetRemoteId(Outer)
```

<a id="sym-1246710"></a>

## UE::RemoteObject::Handle::GetResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 573 · function

```
EResidence UE::RemoteObject::Handle::GetResidence(FRemoteObjectId ObjectId)
```

AST · строки 573–596

```
575 Объявляет — using namespace UE::RemoteObject::Private;
577 Если (!ObjectId.IsValid() || !ObjectMaps)
579   Возвращает EResidence::Local
582 Если (UObject* Object = StaticFindObjectFastInternal(ObjectId))
584   Возвращает GetResidence(Object)
588 Если (UE::RemoteObject::Handle::FRemoteObjectStub* Stub = ObjectMaps->FindStub(ObjectId))
590   Возвращает Stub->MigratedData ? EResidence::LocalNotReady : EResidence::Remote
593 Объявляет — const FRemoteServerId ServerId = ObjectId.GetServerId();
595 Возвращает (ServerId.IsValid() && !ServerId.IsLocal() && !ServerId.IsAsset()) ? EResidence::Remote : EResidence::Local
```

<a id="sym-1246711"></a>

## UE::RemoteObject::Handle::GetResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 598 · function

```
EResidence UE::RemoteObject::Handle::GetResidence(const FRemoteObjectStub * Stub)
```

AST · строки 598–612

```
600 Если (!Stub)
602   Возвращает EResidence::Local
605 Если (UObject* Object = StaticFindObjectFastInternal(Stub->Id))
607   Возвращает GetResidence(Object)
611 Возвращает Stub->MigratedData ? EResidence::LocalNotReady : EResidence::Remote
```

<a id="sym-1246712"></a>

## UE::RemoteObject::Handle::GetResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 614 · function

```
EResidence UE::RemoteObject::Handle::GetResidence(const UObject * Object)
```

AST · строки 614–638

```
616 Объявляет — using namespace UE::RemoteObject::Private;
618 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
619   Если (Object && ObjectMaps)
621     Объявляет — const int32 InternalIndex = GUObjectArray.ObjectToIndex(Object);
622     Объявляет — const FUObjectItem* ObjectItem = InternalIndex >= 0 ? GUObjectArray.IndexToObject(InternalIndex) : nullptr;
623     Если (ObjectItem && !ObjectItem->HasAnyFlags(EInternalObjectFlags::PendingConstruction))
625       Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::LocalNotReady))
627         Возвращает EResidence::LocalNotReady
629       Иначе
629         Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::Remote))
631           Возвращает EResidence::Remote
634     Возвращает EResidence::Local
637 Возвращает EResidence::Local
```

<a id="sym-1246713"></a>

## UE::RemoteObject::Handle::IsRemote

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 640 · function

```
bool UE::RemoteObject::Handle::IsRemote(FRemoteObjectId ObjectId)
```

AST · строки 640–647

```
642 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
643   Возвращает GetResidence(ObjectId) == EResidence::Remote
644   Ветка препроцессора — #else
645     Возвращает false
```

<a id="sym-1246714"></a>

## UE::RemoteObject::Handle::IsRemote

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 649 · function

```
bool UE::RemoteObject::Handle::IsRemote(const FRemoteObjectStub * Stub)
```

AST · строки 649–656

```
651 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
652   Возвращает GetResidence(Stub) == EResidence::Remote
653   Ветка препроцессора — #else
654     Возвращает false
```

<a id="sym-1246715"></a>

## UE::RemoteObject::Handle::IsRemote

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 658 · function

```
bool UE::RemoteObject::Handle::IsRemote(const UObject * Object)
```

AST · строки 658–665

```
660 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
661   Возвращает GetResidence(Object) == EResidence::Remote
662   Ветка препроцессора — #else
663     Возвращает false
```

<a id="sym-1246716"></a>

## UE::RemoteObject::Handle::IsOwned

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 667 · function

```
bool UE::RemoteObject::Handle::IsOwned(const UObject * Object)
```

AST · строки 667–671

```
669 Объявляет — using namespace UE::CoreUObject::Private;
670 Возвращает IsOwned(FObjectHandleUtils::GetRemoteId(Object))
```

<a id="sym-1246717"></a>

## UE::RemoteObject::Handle::IsOwned

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 673 · function

```
bool UE::RemoteObject::Handle::IsOwned(FRemoteObjectId ObjectId)
```

AST · строки 673–693

```
675 Объявляет — using namespace UE::CoreUObject::Private;
676 Объявляет — using namespace UE::RemoteObject::Private;
678 Объявляет — bool bResult = true;
679 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
680   Объявляет — UE::RemoteObject::Handle::FRemoteObjectStub* RemoteStub = FindRemoteObjectStub(ObjectId);
681   Если (RemoteStub)
683     Записывает в bResult значение (RemoteStub->OwningServerId == FRemoteServerId::GetLocalServerId() || RemoteStub->OwningServerId.IsAsset())
685   Иначе
687     Объявляет — const FRemoteServerId ServerId = ObjectId.GetServerId();
689     Записывает в bResult значение (!ServerId.IsValid() || ServerId.IsAsset() || ServerId.IsLocal())
692 Возвращает bResult
```

<a id="sym-1246718"></a>

## UE::RemoteObject::Handle::IsValid

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 695 · function

```
bool UE::RemoteObject::Handle::IsValid(FRemoteObjectId ObjectId)
```

AST · строки 695–713

```
697 Объявляет — using namespace UE::RemoteObject::Private;
701 Если (UObject* Object = StaticFindObjectFastInternal(ObjectId))
703   Возвращает IsValid(Object)
706 Если (FRemoteObjectStub* Stub = ObjectMaps->FindStub(ObjectId))
708   Возвращает !Stub->bWasGarbage
712 Возвращает false
```

<a id="sym-1246719"></a>

## UE::RemoteObject::Handle::GetOwnerServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 715 · function

```
FRemoteServerId UE::RemoteObject::Handle::GetOwnerServerId(FRemoteObjectId ObjectId)
```

AST · строки 715–731

```
717 Объявляет — using namespace UE::CoreUObject::Private;
718 Объявляет — using namespace UE::RemoteObject::Private;
720 Объявляет — FRemoteServerId Result;
721 Если (FRemoteObjectStub* RemoteStub = FindRemoteObjectStub(ObjectId))
723   Записывает в Result значение RemoteStub->OwningServerId
725 Иначе
728   Записывает в Result значение ObjectId.GetServerId()
730 Возвращает Result
```

<a id="sym-1246720"></a>

## UE::RemoteObject::Handle::GetOwnerServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 733 · function

```
FRemoteServerId UE::RemoteObject::Handle::GetOwnerServerId(const UObject * Object)
```

AST · строки 733–736

```
735 Возвращает GetOwnerServerId(FRemoteObjectId(Object))
```

<a id="sym-1246721"></a>

## UE::RemoteObject::Handle::ChangeOwnerServerId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 738 · function

```
void UE::RemoteObject::Handle::ChangeOwnerServerId(const UObject * Object,FRemoteServerId NewOwnerServerId)
```

AST · строки 738–752

```
740 Объявляет — using namespace UE::CoreUObject::Private;
741 Объявляет — using namespace UE::RemoteObject::Private;
743 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
744   Объявляет — UE::RemoteObject::Handle::FRemoteObjectStub* RemoteStub = FindRemoteObjectStub(FObjectHandleUtils::GetRemoteId(Object));
747   Если (ensureMsgf(RemoteStub, TEXT("Missing stub for %s (%s / 0x%016llx)"), *GetPathNameSafe(Object), *FRemoteObjectId(Object).ToString(), (int64)(PTRINT)Object))
749     Записывает в RemoteStub->OwningServerId значение NewOwnerServerId
```

<a id="sym-1246722"></a>

## UE::RemoteObject::Handle::GetRemoteObjectId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 754 · function

```
FRemoteObjectId UE::RemoteObject::Handle::GetRemoteObjectId(TFunctionRef<const UObject * ()> CodeThatReturnsRawUObjectPtr)
```

AST · строки 754–765

```
756 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
757   Объявляет — Private::FScopedForceReturnObjectHandles DisallowMigrationsAndForceHandlesToBeReturned;
759   Объявляет — FObjectHandle ObjectHandle;
760   Вызывает ObjectHandle.AssignFromRawPayload( BitCast<UPTRINT>(CodeThatReturnsRawUObjectPtr()) )
761   Возвращает ObjectHandle.GetRemoteId()
762   Ветка препроцессора — #else
763     Возвращает FRemoteObjectId{}
```

<a id="sym-1246723"></a>

## UE::RemoteObject::Handle::ResolveObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 767 · function

```
UObject * UE::RemoteObject::Handle::ResolveObject(FRemoteObjectStub * Stub,ERemoteReferenceType RefType)
```

AST · строки 767–836

```
769 Объявляет — using namespace UE::RemoteExecutor;
770 Объявляет — using namespace UE::RemoteObject::Transfer;
771 Объявляет — using namespace UE::RemoteObject::Private;
774 Объявляет — UObject* Object = StaticFindObjectFastInternal(Stub->Id);
776 Если (!Object && Stub->OwningServerId == FRemoteServerId(ERemoteServerIdConstants::Asset))
778   Если (FRemoteObjectPathName* AssetPath = FindAssetPath(Stub->Id))
780     Записывает в Object значение AssetPath->Resolve()
784 Если (!IsSafeToMigrateObjects() && (Object || RefType == ERemoteReferenceType::Weak))
790   Вызывает TouchResidentObject(Object)
791   Возвращает Object
794 Если (Stub->MigratedData)
796   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
797     Если (IsForceReturnObjectHandles())
800       Возвращает reinterpret_cast<UObject*>(FObjectHandle(Stub).Payload)
804   Вызывает TransactionallyMigrateObjects(Stub->MigratedData)
806   Записывает в Object значение StaticFindObjectFastInternal(Stub->Id)
807   Вызывает checkf(Object, TEXT("Tried to migrate %s from migrated data but the object does not exist"), *Stub->Id.ToString())
808   Возвращает Object
811 Объявляет — bool bRemoteObject = !Object || GetResidence(Object) == EResidence::Remote;
812 Если (bRemoteObject)
814   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
815     Если (IsForceReturnObjectHandles())
818       Возвращает reinterpret_cast<UObject*>(FObjectHandle(Stub).Payload)
822   Вызывает checkf(!GIsGarbageCollecting, TEXT("Resolving remote objects while collecting garbage is not allowed (trying to resolve object %s (%s)"), *Stub->Id.ToString(), *Stub->Name.ToString())
824   Вызывает MigrateObjectFromRemoteServer(Stub->Id, Stub->ResidentServerId)
830   Записывает в Object значение StaticFindObjectFastInternal(Stub->Id)
831   Записывает в bRemoteObject значение !Object || GetResidence(Object) == EResidence::Remote
832   Вызывает checkf(IsSpeculationMode() || !bRemoteObject, TEXT("Failed to resolve remote object %s, either this code is not running in a transaction and should be, or the transaction failed to abort"), *Stub->Id.ToString())
835 Возвращает Object
```

<a id="sym-1246724"></a>

## UE::RemoteObject::Handle::ResolveObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 838 · function

```
UObject * UE::RemoteObject::Handle::ResolveObject(UObject * Object,ERemoteReferenceType RefType)
```

AST · строки 838–855

```
840 Объявляет — using namespace UE::RemoteObject::Transfer;
841 Объявляет — using namespace UE::RemoteObject::Private;
846 Если (IsSafeToMigrateObjects())
848   Объявляет — FRemoteObjectStub* Stub = ObjectMaps->FindStub(UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Object));
849   Вызывает checkf(Stub, TEXT("Failed to find remote object stub for %s"), *GetPathNameSafe(Object))
850   Возвращает ResolveObject(Stub, RefType)
853 Вызывает TouchResidentObject(Object)
854 Возвращает Object
```

<a id="sym-1246725"></a>

## UE::RemoteObject::Handle::TouchResidentObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 857 · function

```
void UE::RemoteObject::Handle::TouchResidentObject(UObject * Object)
```

Передаёт управление UE::RemoteObject::Transfer::TouchResidentObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает UE::RemoteObject::Transfer::TouchResidentObject(Object)
```

<a id="sym-1246726"></a>

## UE::RemoteObject::Handle::CanResolveObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 862 · function

```
bool UE::RemoteObject::Handle::CanResolveObject(FRemoteObjectId ObjectId,ECanResolveObjectBehavior CanResolveObjectBehavior)
```

AST · строки 862–916

```
864 Объявляет — using namespace UE::RemoteObject::Private;
868 Если (UObject* Object = StaticFindObjectFastInternal(ObjectId))
871   Если (CanResolveObjectBehavior == ECanResolveObjectBehavior::CannotResolveGarbageObjects)
873     Возвращает IsValid(Object)
877   Возвращает true
880 Если (!ObjectMaps)
882   Возвращает false
885 Если (FRemoteObjectStub* Stub = ObjectMaps->FindStub(ObjectId))
887   Если (Stub->MigratedData)
889     Возвращает true
894   Если (CanResolveObjectBehavior == ECanResolveObjectBehavior::CannotResolveGarbageObjects && Stub->bWasGarbage)
896     Возвращает false
900   Если (UE::RemoteExecutor::IsSpeculationMode())
903     Объявляет — using namespace UE::RemoteObject::Transfer;
904     Вызывает MigrateObjectFromRemoteServer(Stub->Id, Stub->ResidentServerId)
906     Возвращает false
911   Возвращает IsSafeToMigrateObjects()
915 Возвращает false
```

<a id="sym-1246727"></a>

## UE::RemoteObject::Handle::GetClass

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 918 · function

```
UClass * UE::RemoteObject::Handle::GetClass(FRemoteObjectId ObjectId,ERemoteObjectGetClassBehavior GetClassBehavior)
```

AST · строки 918–938

```
920 Если (FRemoteObjectStub* Stub = Private::FindRemoteObjectStub(ObjectId))
922   Если (Stub->Class.IsValid())
924     Возвращает Stub->Class.GetClass()
926   Иначе
926     Если (GetClassBehavior == ERemoteObjectGetClassBehavior::ReturnNullIfNeverLocal)
928       Возвращает nullptr
930     Иначе
930       Если (GetClassBehavior == ERemoteObjectGetClassBehavior::MigrateIfNeverLocal)
932         Объявляет — UObject* ResolvedObject = ResolveObject(Stub, ERemoteReferenceType::Strong);
933         Возвращает ResolvedObject->GetClass()
937 Возвращает nullptr
```

<a id="sym-1246728"></a>

## UE::RemoteObject::Handle::IsTransactionallyPostMigratingObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 940 · function

```
bool UE::RemoteObject::Handle::IsTransactionallyPostMigratingObjects()
```

AST · строки 940–943

```
942 Возвращает UE::RemoteObject::Private::GIsTransactionallyPostMigratingObjects
```

<a id="sym-1246729"></a>

## UE::CoreUObject::Private::FObjectHandleUtils::ChangeRemoteId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 950 · function

```
void UE::CoreUObject::Private::FObjectHandleUtils::ChangeRemoteId(UObjectBase * Object,FRemoteObjectId Id)
```

AST · строки 950–960

```
952 Объявляет — using namespace UE::RemoteObject::Private;
953 Вызывает UnhashObject(Object)
954 Объявляет — FUObjectItem* ObjectItem = GUObjectArray.ObjectToObjectItem(Object);
957 Вызывает checkf(ObjectItem, TEXT("Attempting to change remote ID for an object that does not exist in the global UObject array (it's possible GUObjectArray is not initialized yet, ObjectIndex=%d)"), GUObjectArray.ObjectToIndex(Object))
958 Вызывает ObjectItem->SetRemoteId(Id)
959 Вызывает HashObject(Object)
```

<a id="sym-1246730"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::GetRemoteId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 962 · function

```
FRemoteObjectId UE::CoreUObject::Private::FRemoteObjectHandlePrivate::GetRemoteId() const
```

AST · строки 962–978

```
964 Если (ExtractHandleType() == ERemoteObjectHandleType::RemoteId)
966   Возвращает ExtractRemoteId()
968 Иначе
968   Если (ExtractHandleType() == ERemoteObjectHandleType::StubPointer)
970     Возвращает ExtractStubPointer()->Id
972   Иначе
972     Если (ExtractHandleType() == ERemoteObjectHandleType::ObjectPointer)
974       Возвращает FRemoteObjectId(ExtractObjectPointer())
977 Возвращает FRemoteObjectId{}
```

<a id="sym-1246731"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::ConvertToRemoteHandle

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 980 · function

```
FRemoteObjectHandlePrivate UE::CoreUObject::Private::FRemoteObjectHandlePrivate::ConvertToRemoteHandle(UObject * Object)
```

AST · строки 980–991

```
982 Объявляет — using namespace UE::RemoteObject::Handle;
983 Объявляет — using namespace UE::RemoteObject::Private;
985 Объявляет — FRemoteObjectStub* Stub = ObjectMaps->FindStub(UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Object));
986 Вызывает checkf(Stub, TEXT("Failed to find remote object stub for %s"), *GetPathNameSafe(Object))
988 Объявляет — FRemoteObjectHandlePrivate Handle;
989 Вызывает Handle.AssignFromStubPointer(Stub)
990 Возвращает Handle
```

<a id="sym-1246732"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::FromIdNoResolve

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 993 · function

```
FRemoteObjectHandlePrivate UE::CoreUObject::Private::FRemoteObjectHandlePrivate::FromIdNoResolve(FRemoteObjectId ObjectId)
```

AST · строки 993–1024

```
995 Объявляет — using namespace UE::RemoteObject::Handle;
996 Объявляет — using namespace UE::RemoteObject::Private;
998 Объявляет — UObject* Obj = nullptr;
999 Если (ObjectId.IsValid())
1001   Записывает в Obj значение StaticFindObjectFastInternal(ObjectId)
1002   Если (Obj && !Obj->HasAnyInternalFlags(EInternalObjectFlags::Remote))
1004     Возвращает FRemoteObjectHandlePrivate(Obj)
1006   Иначе
1006     Если (const FRemoteObjectStub* const FoundStub = ObjectMaps->FindStub(ObjectId))
1008       Возвращает FRemoteObjectHandlePrivate(FoundStub)
1010     Иначе
1010       Если (!Obj && ObjectId.IsLocal())
1015         Возвращает FRemoteObjectHandlePrivate(Obj)
1017       Иначе
1017         Если (FRemoteObjectStub* Stub = ObjectMaps->FindOrAddStub(ObjectId))
1019           Возвращает FRemoteObjectHandlePrivate(Stub)
1021   Вызывает check(false)
1023 Возвращает FRemoteObjectHandlePrivate(Obj)
```

<a id="sym-1246733"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromRawPayload

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1026 · function

```
void UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromRawPayload(UPTRINT InPayload)
```

Выполняет присваивание Payload из InPayload. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1026–1029

```
1028 Записывает в Payload значение InPayload
```

<a id="sym-1246734"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromStubPointer

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1031 · function

```
void UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromStubPointer(const UE::RemoteObject::Handle::FRemoteObjectStub * Value)
```

AST · строки 1031–1041

```
1033 Если (RemoteObject::IsPointerOnRemoteHeap(this))
1035   Записывает в Payload значение ((uint8)ERemoteObjectHandleType::RemoteId & HandleTypeMask) | (BitCast<UPTRINT>(Value->Id) & PayloadMask)
1037 Иначе
1039   Записывает в Payload значение ((uint8)ERemoteObjectHandleType::StubPointer & HandleTypeMask) | (BitCast<UPTRINT>(Value) & PayloadMask)
```

<a id="sym-1246735"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromObjectPointer

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1043 · function

```
void UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromObjectPointer(const UObject * Value)
```

AST · строки 1043–1053

```
1045 Если (RemoteObject::IsPointerOnRemoteHeap(this))
1047   Записывает в Payload значение ((uint8)ERemoteObjectHandleType::RemoteId & HandleTypeMask) | (BitCast<UPTRINT>(FObjectHandleUtils::GetRemoteId(Value)) & PayloadMask)
1049 Иначе
1051   Записывает в Payload значение ((uint8)ERemoteObjectHandleType::ObjectPointer & HandleTypeMask) | (BitCast<UPTRINT>(Value) & PayloadMask)
```

<a id="sym-1246736"></a>

## UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromRemoteId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1055 · function

```
void UE::CoreUObject::Private::FRemoteObjectHandlePrivate::AssignFromRemoteId(FRemoteObjectId Value)
```

AST · строки 1055–1058

```
1057 Записывает в Payload значение ((uint8)ERemoteObjectHandleType::RemoteId & HandleTypeMask) | (BitCast<UPTRINT>(Value) & PayloadMask)
```

<a id="sym-1246737"></a>

## UE::CoreUObject::Private::UE::CoreUObject::Private::FRemoteObjectHandlePrivate::UEOpEquals

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1060 · function

```
bool UE::CoreUObject::Private::UE::CoreUObject::Private::FRemoteObjectHandlePrivate::UEOpEquals(FRemoteObjectHandlePrivate RHS) const
```

Границы Ctags · строки 1060–1078

```
1062 Объявляет — using namespace UE::CoreUObject::Private;
1063 Объявляет — using namespace UE::RemoteObject::Handle;
1067 Если (ExtractHandleType() == ERemoteObjectHandleType::ObjectPointer)
1069   Если (RHS.ExtractHandleType() == ERemoteObjectHandleType::ObjectPointer)
1071     Возвращает ExtractObjectPointer() == RHS.ExtractObjectPointer()
1077 Возвращает GetRemoteId() == RHS.GetRemoteId()
```

<a id="sym-1246738"></a>

## UE::CoreUObject::Private::UE::CoreUObject::Private::FRemoteObjectHandlePrivate::ToStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1080 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::CoreUObject::Private::UE::CoreUObject::Private::FRemoteObjectHandlePrivate::ToStub() const
```

Границы Ctags · строки 1080–1101

```
1082 Объявляет — using namespace UE::RemoteObject::Handle;
1084 Если (ExtractHandleType() == ERemoteObjectHandleType::RemoteId)
1086   Объявляет — FRemoteObjectId RemoteId = ExtractRemoteId();
1087   Объявляет — FRemoteObjectStub* StubPointer = RemoteObject::Private::ObjectMaps->FindOrAddStub(RemoteId, FRemoteServerId{});
1088   Возвращает StubPointer
1090 Иначе
1090   Если (ExtractHandleType() == ERemoteObjectHandleType::StubPointer)
1092     Возвращает ExtractStubPointer()
1094   Иначе
1094     Если (ExtractHandleType() == ERemoteObjectHandleType::ObjectPointer)
1096       Объявляет — FRemoteObjectHandlePrivate StubHandle = ConvertToRemoteHandle(const_cast<UObject*>(ExtractObjectPointer()));
1097       Возвращает StubHandle.ToStub()
1100 Возвращает nullptr
```

<a id="sym-1246739"></a>

## FRemoteObjectId::IsMigratingAsset

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1110 · function

```
bool FRemoteObjectId::IsMigratingAsset(UObjectBase * InObject)
```

AST · строки 1110–1137

```
1112 Объявляет — using namespace UE::CoreUObject::Private;
1119 Объявляет — bool bIsMarkedAsMigratingAsset = false;
1120 Объявляет — bool bIsClassOrArchetype = false;
1122 Цикл — for (UObjectBase* OuterIt = InObject; OuterIt; OuterIt = FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(OuterIt))
1124   Объявляет — UClass* Class = OuterIt->GetClass();
1125   Если (!!(OuterIt->GetFlags() & RF_ArchetypeObject) || Class->IsChildOf(UStruct::StaticClass()))
1127     Записывает в bIsClassOrArchetype значение true
1128     Выходит из ближайшего цикла или switch — break;
1130   Если (!!(OuterIt->GetFlags() & RF_MigratingAsset))
1132     Записывает в bIsMarkedAsMigratingAsset значение true
1136 Возвращает bIsMarkedAsMigratingAsset && !bIsClassOrArchetype
```

<a id="sym-1246740"></a>

## FRemoteObjectId::IsAssetInternal

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1139 · function

```
bool FRemoteObjectId::IsAssetInternal(UObjectBase * InObject,EInternalObjectFlags InInitialFlags)
```

AST · строки 1139–1161

```
1141 Объявляет — bool bIsAsset = false;
1143 Если (GIsInitialLoad || !!(InInitialFlags & EInternalObjectFlags::Native) || !!(InObject->GetFlags() & RF_ArchetypeObject))
1148   Записывает в bIsAsset значение true
1150 Иначе
1152   Объявляет — FUObjectThreadContext& ThreadContext = FUObjectThreadContext::Get();
1154   Если (ThreadContext.AsyncPackageLoader || (ThreadContext.GetSerializeContext() && ThreadContext.GetSerializeContext()->GetBeginLoadCount() > 0) || !!(InObject->GetFlags() & RF_WasLoaded))
1156     Записывает в bIsAsset значение !IsMigratingAsset(InObject)
1160 Возвращает bIsAsset
```

<a id="sym-1246741"></a>

## __anona915dbb50311::GetUObjectBasePathNameSafe

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1172 · function

```
FString __anona915dbb50311::GetUObjectBasePathNameSafe(UObjectBase * InObject,const TCHAR * InName,const TCHAR * InOuterPathName)
```

AST · строки 1172–1201

```
1174 Объявляет — FString Result;
1175 Если (InObject)
1177   Объявляет — TStringBuilder<256> ObjectPathBuilder;
1178   Если (InObject->GetOuter())
1180     Операция — ObjectPathBuilder << InObject->GetOuter()->GetPathName()
1182   Иначе
1182     Если (InOuterPathName)
1184       Операция — ObjectPathBuilder << InOuterPathName
1187   Если (ObjectPathBuilder.Len() > 0)
1189     Операция — ObjectPathBuilder << SUBOBJECT_DELIMITER_CHAR
1191   Операция — ObjectPathBuilder << InName
1192   Обновляет Result операцией += с ObjectPathBuilder.ToView()
1194 Иначе
1197   Записывает в Result значение TEXT("None")
1200 Возвращает Result
```

<a id="sym-1246742"></a>

## __anona915dbb50311::GenerateSerialNumberFromPathName

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1203 · function

```
uint64 __anona915dbb50311::GenerateSerialNumberFromPathName(UObjectBase * InObject,const TCHAR * InName,const TCHAR * InOuterPathName)
```

AST · строки 1203–1218

```
1207 Объявляет — FString ObjectPathName = GetUObjectBasePathNameSafe(InObject, InName, InOuterPathName);
1209 Объявляет — const uint64 ObjectPathHash64 = CityHash64( reinterpret_cast<const char*>(*ObjectPathName), ObjectPathName.Len() * sizeof(FString::ElementType) );
1214 Объявляет — const uint64 MaskLowBits = (1ULL << REMOTE_OBJECT_SERIAL_NUMBER_BIT_SIZE) - 1;
1215 Объявляет — const uint64 ObjectPathHash53 = ObjectPathHash64 & MaskLowBits;
1217 Возвращает ObjectPathHash53
```

<a id="sym-1246743"></a>

## FRemoteObjectId::Generate

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1221 · function

```
FRemoteObjectId FRemoteObjectId::Generate(UObjectBase * InObject,const TCHAR * InName,const TCHAR * InOuterPathName,EInternalObjectFlags InInitialFlags)
```

AST · строки 1221–1245

```
1223 Объявляет — using namespace UE::RemoteObject::Private;
1224 Объявляет — using namespace UE::CoreUObject::Private;
1226 Объявляет — bool bIsAsset = false;
1227 Ветка препроцессора — #if UE_WITH_REMOTE_ASSET_ID
1228   Записывает в bIsAsset значение IsAssetInternal(InObject, InInitialFlags)
1231 Объявляет — FRemoteObjectId Result;
1233 Если (!bIsAsset)
1235   Записывает в Result значение FRemoteObjectId::Generate(ERemoteServerIdConstants::Local)
1237 Иначе
1239   Записывает в Result значение FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Asset), GenerateSerialNumberFromPathName(InObject, InName, InOuterPathName))
1242 Вызывает UE_LOGF(LogRemoteObject, Verbose, "FRemoteObjectId::Generate: Object=%ls RemoteId=%ls", *GetUObjectBasePathNameSafe(InObject, InName, InOuterPathName), *Result.ToString(ERemoteIdToStringVerbosity::Id))
1244 Возвращает Result
```

<a id="sym-1246744"></a>

## FRemoteObjectId::Generate

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1247 · function

```
FRemoteObjectId FRemoteObjectId::Generate(UObjectBase * InObject,const TCHAR * InName,EInternalObjectFlags InInitialFlags)
```

Возвращает результат Generate с аргументами InObject, InName, nullptr, InInitialFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1247–1250

```
1249 Возвращает Generate(InObject, InName, nullptr, InInitialFlags)
```

<a id="sym-1246745"></a>

## FRemoteObjectId::Generate

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1252 · function

```
FRemoteObjectId FRemoteObjectId::Generate(ERemoteServerIdConstants ServerId)
```

AST · строки 1252–1268

```
1254 Объявляет — using namespace UE::RemoteObject::Private;
1256 Выбор ветви — switch (ServerId)
1258   Ветка ERemoteServerIdConstants::Asset
1259     Возвращает FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Asset), AssetObjectSerialNumber.fetch_add(1))
1261   Ветка ERemoteServerIdConstants::Local
1262     Возвращает FRemoteObjectId(FRemoteServerId(ERemoteServerIdConstants::Local), RemoteObjectSerialNumber.fetch_add(1))
1264   Ветка default
1265     Вызывает UE_LOGF(LogRemoteObject, Fatal, "Unable to generate an object id for server id: %u", (uint32)ServerId)
1266 Операция — ;
1267 Возвращает FRemoteObjectId()
```

<a id="sym-1246746"></a>

## FRemoteObjectId::ToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1270 · function

```
FString FRemoteObjectId::ToString(ERemoteIdToStringVerbosity InVerbosityOverride) const
```

AST · строки 1270–1350

```
1272 Объявляет — using namespace UE::RemoteObject::Handle;
1274 Объявляет — const int32 Verbosity = (InVerbosityOverride == ERemoteIdToStringVerbosity::Default) ? FMath::Clamp(GRemoteIdToStringVerbosity, (int32)ERemoteIdToStringVerbosity::Id, (int32)ERemoteIdToStringVerbosity::Max) : (int32)InVerbosityOverride;
1277 Если (Verbosity <= (int32)ERemoteIdToStringVerbosity::Id)
1279   Возвращает FString::Printf(TEXT("%s-%llu"), *GetServerId().ToString(), SerialNumber)
1281 Иначе
1283   Объявляет — FString AdditionalInfo;
1284   Объявляет — bool bStubOnly = false;
1286   Если (UObject* ExistingObject = StaticFindObjectFastInternal(*this))
1288     Выбор ветви — switch ((ERemoteIdToStringVerbosity)Verbosity)
1290       Ветка ERemoteIdToStringVerbosity::Name
1291         Записывает в AdditionalInfo значение ExistingObject->GetName()
1292         Выходит из ближайшего цикла или switch — break;
1293       Ветка ERemoteIdToStringVerbosity::PathName
1294         Записывает в AdditionalInfo значение ExistingObject->GetPathName()
1295         Выходит из ближайшего цикла или switch — break;
1296       Ветка ERemoteIdToStringVerbosity::FullName
1297       Ветка ERemoteIdToStringVerbosity::FullNameAttributes
1298         Записывает в AdditionalInfo значение ExistingObject->GetFullName()
1299         Выходит из ближайшего цикла или switch — break;
1302   Иначе
1304     Объявляет — FRemoteObjectPathName RemotePathName(*this);
1305     Если (RemotePathName.Num())
1307       Записывает в bStubOnly значение true
1308       Выбор ветви — switch ((ERemoteIdToStringVerbosity)Verbosity)
1310         Ветка ERemoteIdToStringVerbosity::Name
1311           Записывает в AdditionalInfo значение RemotePathName.GetObjectName().ToString()
1312           Выходит из ближайшего цикла или switch — break;
1313         Ветка ERemoteIdToStringVerbosity::PathName
1314           Записывает в AdditionalInfo значение RemotePathName.ToString()
1315           Выходит из ближайшего цикла или switch — break;
1316         Ветка ERemoteIdToStringVerbosity::FullName
1317         Ветка ERemoteIdToStringVerbosity::FullNameAttributes
1319           Объявляет — UClass* Class = GetClass(*this, ERemoteObjectGetClassBehavior::ReturnNullIfNeverLocal);
1320           Записывает в AdditionalInfo значение FString::Printf(TEXT("%s %s"), *GetNameSafe(Class), *RemotePathName.ToString())
1322           Выходит из ближайшего цикла или switch — break;
1325     Иначе
1327       Записывает в AdditionalInfo значение TEXT("Unknown object")
1331   Если (Verbosity >= (int32)ERemoteIdToStringVerbosity::FullNameAttributes)
1333     Объявляет — EResidence Residence = GetResidence(*this);
1334     Если (Residence != EResidence::Local)
1336       Обновляет AdditionalInfo операцией += с FString::Printf(TEXT(" (%s)"), EnumToString(Residence))
1338     Если (IsOwned(*this))
1340       Обновляет AdditionalInfo операцией += с TEXT(" (owned)")
1342     Если (bStubOnly)
1344       Обновляет AdditionalInfo операцией += с TEXT(" (stub)")
1348   Возвращает FString::Printf(TEXT("%s-%llu %s"), *GetServerId().ToString(), SerialNumber, *AdditionalInfo)
```

<a id="sym-1246747"></a>

## FRemoteObjectId::FromString

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1352 · function

```
FRemoteObjectId FRemoteObjectId::FromString(const FStringView & InText)
```

AST · строки 1352–1378

```
1354 Объявляет — int32 ServerDelimiterIndex = -1;
1355 Если (InText.FindChar('-', ServerDelimiterIndex))
1358   Объявляет — FStringView ServerIdText(InText.GetData(), ServerDelimiterIndex);
1359   Объявляет — const int32 ObjectSerialStartIndex = ServerDelimiterIndex + 1;
1360   Объявляет — FStringView ObjectSerialText(InText.GetData() + ObjectSerialStartIndex, InText.Len() - ObjectSerialStartIndex);
1361   Объявляет — FRemoteServerId ObjectServerId = FRemoteServerId::FromString(ServerIdText);
1362   Объявляет — uint64 ObjectSerial = 0;
1363   Вызывает LexFromString(ObjectSerial, ObjectSerialText)
1365   Возвращает FRemoteObjectId(ObjectServerId, ObjectSerial)
1367 Иначе
1370   Объявляет — FRemoteObjectId RemoteId;
1371   Вызывает LexFromString(RemoteId.Id, InText)
1372   Если (RemoteId.ServerId != (uint32)ERemoteServerIdConstants::Invalid)
1374     Возвращает RemoteId
1377 Возвращает FRemoteObjectId()
```

<a id="sym-1246748"></a>

## FRemoteObjectId::FRemoteObjectId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1380 · function

```
FRemoteObjectId::FRemoteObjectId(const UObjectBase * Object)
```

AST · строки 1380–1383

```
1381 Инициализирует — : FRemoteObjectId(UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Object))
1382 Пустое тело функции.
```

<a id="sym-1246749"></a>

## FRemoteObjectId::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1385 · function

```
bool FRemoteObjectId::Serialize(FArchive & Ar)
```

AST · строки 1385–1412

```
1387 Операция — static_assert(sizeof(uint64) == sizeof(Id));
1389 Объявляет — uint64 SerializedID = Id;
1390 Если (Ar.IsSaving())
1392   Объявляет — FRemoteObjectId GlobalizedId = GetGlobalized();
1393   Записывает в SerializedID значение GlobalizedId.Id
1396 Операция — Ar << SerializedID
1398 Объявляет — FRemoteObjectId LocalizedId;
1399 Записывает в LocalizedId.Id значение SerializedID
1400 Вызывает checkf(LocalizedId.GetServerId().Id != (uint32)ERemoteServerIdConstants::Local, TEXT("Local server id should never be serialized"))
1403 Если (Ar.IsLoading())
1405   Объявляет — FRemoteObjectId LocalizedId;
1406   Записывает в LocalizedId.Id значение SerializedID
1407   Вызывает checkf(LocalizedId.GetServerId().Id != (uint32)ERemoteServerIdConstants::Local, TEXT("Local server id should never be serialized"))
1408   Записывает в *this значение LocalizedId.GetLocalized()
1411 Возвращает true
```

<a id="sym-1246750"></a>

## FRemoteObjectId::NetSerialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1414 · function

```
bool FRemoteObjectId::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

Возвращает результат Serialize с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1414–1417

```
1416 Возвращает Serialize(Ar)
```

<a id="sym-1246751"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1419 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteObjectId & Id)
```

Границы Ctags · строки 1419–1423

```
1421 Вызывает Id.Serialize(Ar)
1422 Возвращает Ar
```

<a id="sym-1246752"></a>

## FRemoteServerId::FromIdNumber

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1425 · function

```
FRemoteServerId FRemoteServerId::FromIdNumber(uint32 InNumber)
```

AST · строки 1425–1431

```
1427 Вызывает checkf(InNumber <= (uint32)ERemoteServerIdConstants::Max, TEXT("Remote server id can not be greater than %u, got: %u"), (uint32)ERemoteServerIdConstants::Max, InNumber)
1428 Объявляет — FRemoteServerId Result;
1429 Записывает в Result.Id значение InNumber
1430 Возвращает Result
```

<a id="sym-1246753"></a>

## FRemoteServerId::FromString

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1433 · function

```
FRemoteServerId FRemoteServerId::FromString(const FStringView & InText)
```

AST · строки 1433–1469

```
1435 Объявляет — FRemoteServerId Result;
1437 Если (InText == TEXT("Invalid"))
1439   Записывает в Result.Id значение (uint32)ERemoteServerIdConstants::Invalid
1441 Иначе
1441   Если (InText == TEXT("Asset"))
1443     Записывает в Result.Id значение (uint32)ERemoteServerIdConstants::Asset
1445   Иначе
1445     Если (InText == TEXT("Database"))
1447       Записывает в Result.Id значение (uint32)ERemoteServerIdConstants::Database
1449     Иначе
1449       Если (InText == TEXT("Local"))
1451         Записывает в Result.Id значение (uint32)ERemoteServerIdConstants::Local
1453       Иначе
1455         Объявляет — uint32 ServerIdNumber = (uint32)ERemoteServerIdConstants::Invalid;
1456         Вызывает LexFromString(ServerIdNumber, InText)
1457         Если (ensureMsgf(ServerIdNumber <= (uint32)ERemoteServerIdConstants::Max, TEXT("Parsed Remote Server Id value %u that is bigger than allowed max %u"), ServerIdNumber, (uint32)ERemoteServerIdConstants::Max))
1459           Записывает в Result.Id значение ServerIdNumber
1461         Иначе
1463           Вызывает UE_LOGF(LogRemoteObject, Warning, "Clamping ServerId number %u to the maximum allowed %u", ServerIdNumber, (uint32)ERemoteServerIdConstants::Max)
1464           Записывает в Result.Id значение (uint32)ERemoteServerIdConstants::Max
1468 Возвращает Result
```

<a id="sym-1246754"></a>

## FRemoteServerId::ToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1471 · function

```
FString FRemoteServerId::ToString() const
```

AST · строки 1471–1487

```
1473 Выбор ветви — switch (Id)
1475   Ветка (uint32)ERemoteServerIdConstants::Asset
1476     Возвращает TEXT("Asset")
1478   Ветка (uint32)ERemoteServerIdConstants::Database
1479     Возвращает TEXT("Database")
1481   Ветка (uint32)ERemoteServerIdConstants::Local
1482     Возвращает IsGlobalServerIdInitialized() ? GetGlobalized().ToString() : TEXT("Local")
1484   Ветка default
1485     Возвращает FString::FromInt(Id)
```

<a id="sym-1246755"></a>

## FRemoteServerId::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1489 · function

```
bool FRemoteServerId::Serialize(FArchive & Ar)
```

AST · строки 1489–1511

```
1491 Операция — static_assert(sizeof(uint32) == sizeof(Id));
1493 Объявляет — uint32 SerializedId = Id;
1494 Если (Ar.IsSaving())
1496   Объявляет — FRemoteServerId GlobalizedId = GetGlobalized();
1497   Записывает в SerializedId значение GlobalizedId.Id
1500 Операция — Ar << SerializedId
1501 Вызывает checkf(SerializedId != (uint32)ERemoteServerIdConstants::Local, TEXT("Local server id should never be serialized"))
1503 Если (Ar.IsLoading())
1505   Объявляет — FRemoteServerId LocalizedId;
1506   Записывает в LocalizedId.Id значение SerializedId
1507   Записывает в *this значение LocalizedId.GetLocalized()
1510 Возвращает true
```

<a id="sym-1246756"></a>

## FRemoteServerId::NetSerialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1513 · function

```
bool FRemoteServerId::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

Возвращает результат Serialize с аргументами Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1513–1516

```
1515 Возвращает Serialize(Ar)
```

<a id="sym-1246757"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1518 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteServerId & Id)
```

Границы Ctags · строки 1518–1522

```
1520 Вызывает Id.Serialize(Ar)
1521 Возвращает Ar
```

<a id="sym-1246758"></a>

## DebugFindRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1530 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * DebugFindRemoteObjectStub(const UObjectBase * Object)
```

Границы Ctags · строки 1530–1545

```
1532 Если (!Object)
1534   Возвращает nullptr
1537 Объявляет — uintptr_t Pointer = reinterpret_cast<uintptr_t>(Object);
1538 Если (Pointer & 0x1)
1540   Возвращает reinterpret_cast<UE::RemoteObject::Handle::FRemoteObjectStub*>(Pointer & ~UPTRINT(1))
1543 Объявляет — FRemoteObjectId ObjId { Object };
1544 Возвращает UE::RemoteObject::Private::ObjectMaps->FindStub(ObjId)
```

<a id="sym-1246759"></a>

## DebugFindRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1551 · function

```
UE::RemoteObject::Handle::FRemoteObjectStub * DebugFindRemoteObjectStub(uint32 ServerId,uint64 SerialNumber)
```

Границы Ctags · строки 1551–1559

```
1554 Записывает в ServerId значение (ServerId <= MAX_REMOTE_OBJECT_SERVER_ID) ? ServerId : 0
1555 Записывает в SerialNumber значение (SerialNumber <= MAX_REMOTE_OBJECT_SERIAL_NUMBER) ? SerialNumber : 0
1557 Объявляет — const FRemoteObjectId ObjId { FRemoteServerId::FromIdNumber(ServerId), SerialNumber };
1558 Возвращает UE::RemoteObject::Private::ObjectMaps->FindStub(ObjId)
```

<a id="sym-1246760"></a>

## DebugFindObjectLocallyFromRemoteId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1566 · function

```
UObject * DebugFindObjectLocallyFromRemoteId(uint16 ServerId,uint64 SerialNumber)
```

AST · строки 1566–1569

```
1568 Возвращает StaticFindObjectFastInternal(FRemoteObjectId(FRemoteServerId::FromIdNumber(static_cast<uint32>(ServerId)), SerialNumber))
```

<a id="sym-1246761"></a>

## DebugFindObjectLocallyFromRemoteId

Source/Runtime/CoreUObject/Private/UObject/RemoteObject.cpp, строка 1576 · function

```
UObject * DebugFindObjectLocallyFromRemoteId(uint64 FullId)
```

AST · строки 1576–1583

```
1578 Объявляет — constexpr uint64 SerialBitMask = (1ull << 54ull) - 1ull;
1579 Объявляет — FRemoteObjectId RemoteId(FRemoteServerId::FromIdNumber(static_cast<uint32>((FullId >> 54ull) & 1023ull)), FullId & SerialBitMask);
1580 Вызывает ensure(RemoteId.GetIdNumber() == FullId)
1582 Возвращает StaticFindObjectFastInternal(RemoteId)
```

<a id="sym-1246762"></a>

## UE::RemoteObject::Private::RemotePathNameToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 24 · function

```
FORCENOINLINE FString UE::RemoteObject::Private::RemotePathNameToString(const PathType & InPathName,const FRemoteObjectTables & InTables,int32 InMinPathNameIndex=0)
```

AST · строки 24–45

```
26 Объявляет — TStringBuilder<256> Result;
27 Цикл — for (int32 PathSegment = InPathName.Num() - 1; PathSegment >= InMinPathNameIndex; --PathSegment)
29   Вызывает InPathName.GetSegmentName(PathSegment, InTables).AppendString(Result)
30   Если (PathSegment > InMinPathNameIndex)
32     Если (PathSegment != (InPathName.Num() - 2))
34       Операция — Result << TEXT('.')
36     Иначе
40       Операция — Result << SUBOBJECT_DELIMITER_CHAR
44 Возвращает Result.ToString()
```

<a id="sym-1246763"></a>

## UE::RemoteObject::Private::LoadRemotePathName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 48 · function

```
FORCENOINLINE UObject * UE::RemoteObject::Private::LoadRemotePathName(const PathType & InPathName,const FRemoteObjectTables & InTables,int32 InNameIndex)
```

AST · строки 48–79

```
50 Объявляет — FString LoadPathName = RemotePathNameToString<PathType>(InPathName, InTables, InNameIndex);
51 Объявляет — const int32 PackageNameIndex = InPathName.Num() - 1;
52 Объявляет — UObject* Object = nullptr;
53 Если (InNameIndex == PackageNameIndex)
58   Записывает в Object значение LoadPackage(nullptr, *LoadPathName, LOAD_None)
60 Иначе
62   Записывает в Object значение StaticLoadObject(UObject::StaticClass(), nullptr, *LoadPathName)
64 Если (!Object)
66   Если (InNameIndex == 0)
68     Вызывает UE_LOGF(LogRemoteObject, Warning, "Failed to load asset object %ls (%ls)", *LoadPathName, *InPathName.GetSegmentId(InNameIndex, InTables).ToString())
70   Иначе
72     Вызывает UE_LOGF(LogRemoteObject, Warning, "Failed to load asset object %ls which is an outer of remote object %ls (%ls)", *LoadPathName, *RemotePathNameToString<PathType>(InPathName, InTables), *InPathName.GetSegmentId(0, InTables).ToString())
78 Возвращает Object
```

<a id="sym-1246764"></a>

## UE::RemoteObject::Private::ResolveRemotePathName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 82 · function

```
FORCENOINLINE UObject * UE::RemoteObject::Private::ResolveRemotePathName(const PathType & InPathName,const FRemoteObjectTables & InTables)
```

AST · строки 82–105

```
85 Объявляет — UObject* Outer = nullptr;
86 Объявляет — UObject* Object = nullptr;
87 Цикл — for (int32 PathNameIndex = InPathName.Num() - 1; PathNameIndex >= 0; --PathNameIndex)
89   Записывает в Object значение StaticFindObjectFast(UObject::StaticClass(), Outer, InPathName.GetSegmentName(PathNameIndex, InTables))
90   Если (!Object)
92     Объявляет — FRemoteObjectId RemoteId = InPathName.GetSegmentId(PathNameIndex, InTables);
93     Если (RemoteId.IsAsset())
95       Записывает в Object значение LoadRemotePathName(InPathName, InTables, PathNameIndex)
96       Если (!Object)
98         Выходит из ближайшего цикла или switch — break;
102   Записывает в Outer значение Object
104 Возвращает Object
```

<a id="sym-1246765"></a>

## FRemoteObjectTables::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 109 · function

```
void FRemoteObjectTables::Serialize(FArchive & Ar)
```

AST · строки 109–113

```
111 Операция — Ar << Names
112 Операция — Ar << RemoteIds
```

<a id="sym-1246766"></a>

## FPackedRemoteObjectPathName::Resolve

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 115 · function

```
UObject * FPackedRemoteObjectPathName::Resolve(const FRemoteObjectTables & InTables) const
```

AST · строки 115–119

```
117 Объявляет — using namespace UE::RemoteObject::Private;
118 Возвращает ResolveRemotePathName(*this, InTables)
```

<a id="sym-1246767"></a>

## FPackedRemoteObjectPathName::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 121 · function

```
void FPackedRemoteObjectPathName::Serialize(FArchive & Ar)
```

AST · строки 121–125

```
123 Операция — Ar << Names
124 Операция — Ar << RemoteIds
```

<a id="sym-1246768"></a>

## FPackedRemoteObjectPathName::ToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 127 · function

```
FString FPackedRemoteObjectPathName::ToString(const FRemoteObjectTables & InTables,int32 InMinPathSegmentIndex) const
```

AST · строки 127–132

```
129 Объявляет — using namespace UE::RemoteObject::Private;
130 Вызывает checkf(InMinPathSegmentIndex >= 0, TEXT("Minimum path segment index must be > 0 (got %d)"), InMinPathSegmentIndex)
131 Возвращает RemotePathNameToString(*this, InTables, InMinPathSegmentIndex)
```

<a id="sym-1246769"></a>

## AppendObjectToPathName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 134 · function

```
void AppendObjectToPathName(UObject * InObject,FRemoteObjectPathName & OutPathName)
```

AST · строки 134–141

```
136 Цикл — for (UObject* PathNameObject = InObject; PathNameObject; PathNameObject = PathNameObject->GetOuter())
138   Вызывает OutPathName.Names.Add(PathNameObject->GetFName())
139   Вызывает OutPathName.RemoteIds.Add(FRemoteObjectId(PathNameObject))
```

<a id="sym-1246770"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 143 · function

```
FRemoteObjectPathName::FRemoteObjectPathName(UObject * InObject)
```

Передаёт управление AppendObjectToPathName с аргументами InObject, *this. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает AppendObjectToPathName(InObject, *this)
```

<a id="sym-1246771"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 148 · function

```
FRemoteObjectPathName::FRemoteObjectPathName(FRemoteObjectId RemoteId)
```

AST · строки 148–182

```
150 Объявляет — using namespace UE::RemoteObject::Private;
151 Объявляет — using namespace UE::RemoteObject::Handle;
153 Цикл с условием — while (RemoteId.IsValid())
155   Объявляет — UObject* Object = StaticFindObjectFastInternal(RemoteId);
156   Если (Object)
158     Вызывает AppendObjectToPathName(Object, *this)
160     Выходит из ближайшего цикла или switch — break;
162   Иначе
164     Объявляет — FRemoteObjectStub* Stub = FindRemoteObjectStub(RemoteId);
165     Если (Stub && !Stub->Name.IsNone() && Stub->OuterId.IsValid())
167       Вызывает Names.Add(Stub->Name)
168       Вызывает RemoteIds.Add(Stub->Id)
169       Записывает в RemoteId значение Stub->OuterId
171     Иначе
176       Вызывает Names.Empty()
177       Вызывает RemoteIds.Empty()
178       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1246772"></a>

## FRemoteObjectPathName::Resolve

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 184 · function

```
UObject * FRemoteObjectPathName::Resolve() const
```

AST · строки 184–188

```
186 Объявляет — using namespace UE::RemoteObject::Private;
187 Возвращает ResolveRemotePathName(*this, *this)
```

<a id="sym-1246773"></a>

## FRemoteObjectPathName::ToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPathName.cpp, строка 190 · function

```
FString FRemoteObjectPathName::ToString(int32 InMinPathSegmentIndex) const
```

AST · строки 190–195

```
192 Объявляет — using namespace UE::RemoteObject::Private;
193 Вызывает checkf(InMinPathSegmentIndex >= 0, TEXT("Minimum path segment index must be > 0 (got %d)"), InMinPathSegmentIndex)
194 Возвращает RemotePathNameToString(*this, *this, InMinPathSegmentIndex)
```

<a id="sym-1246774"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteObject,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1246775"></a>

## EnumToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 25 · prototype

```
const TCHAR * EnumToString(EMigratedDataState InState)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246991)

<a id="sym-1246776"></a>

## FTransactionalMigrationData::FTransactionalMigrationData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 30 · prototype

```
FTransactionalMigrationData::FTransactionalMigrationData()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1246777"></a>

## FTransactionalMigrationData::FTransactionalMigrationData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 31 · prototype

```
FTransactionalMigrationData::FTransactionalMigrationData(FRemoteObjectData & InData,FUObjectMigrationContext & InContext)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246992)

<a id="sym-1246778"></a>

## FTransactionalMigrationData::SetReceivedObjectsResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 48 · prototype

```
void FTransactionalMigrationData::SetReceivedObjectsResidence(EResidence Residence)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246993)

<a id="sym-1246779"></a>

## UE::RemoteObject::Private::InitRemoteObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 56 · prototype

```
void UE::RemoteObject::Private::InitRemoteObjects()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246682)

Комментарий исходника

```
Initializes remote objects subsystems
```

<a id="sym-1246780"></a>

## UE::RemoteObject::Private::ShutdownRemoteObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 61 · prototype

```
void UE::RemoteObject::Private::ShutdownRemoteObjects()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246684)

Комментарий исходника

```
Frees memory associated with remote objects subsystems
```

<a id="sym-1246781"></a>

## UE::RemoteObject::Private::SetResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 69 · prototype

```
void UE::RemoteObject::Private::SetResidence(UObject * Object,EResidence Residence,FRemoteServerId ResidentServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246687)

Комментарий исходника

```
Sets residence of an object
@param Object Object which residence will be set
@param Residence Residence to set
@param ResidentServerId Server where the object is currently resident (should be FRemoteServerId::GetLocalServerId() for EResidence::Local and LocalNotReady)
```

<a id="sym-1246782"></a>

## UE::RemoteObject::Private::MarkAsRemote

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 75 · prototype

```
void UE::RemoteObject::Private::MarkAsRemote(UObject * Object,FRemoteServerId DestinationServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246688)

Комментарий исходника

```
Marks object memory as remote and creates its stub
```

<a id="sym-1246783"></a>

## UE::RemoteObject::Private::MarkAsRemoteReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 80 · prototype

```
void UE::RemoteObject::Private::MarkAsRemoteReference(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246689)

Комментарий исходника

```
Marks object as referenced by a remote object
```

<a id="sym-1246784"></a>

## UE::RemoteObject::Private::IsRemoteReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 85 · prototype

```
bool UE::RemoteObject::Private::IsRemoteReference(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246690)

Комментарий исходника

```
@return true if object is marked as remote reference
```

<a id="sym-1246785"></a>

## UE::RemoteObject::Private::MarkAsLocal

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 91 · prototype

```
void UE::RemoteObject::Private::MarkAsLocal(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246693)

Комментарий исходника

```
Marks object memory as local
```

<a id="sym-1246786"></a>

## UE::RemoteObject::Private::MarkAsBorrowed

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 96 · prototype

```
void UE::RemoteObject::Private::MarkAsBorrowed(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246691)

Комментарий исходника

```
Marks object as borrowed
```

<a id="sym-1246787"></a>

## UE::RemoteObject::Private::IsBorrowed

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 101 · prototype

```
bool UE::RemoteObject::Private::IsBorrowed(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246692)

Комментарий исходника

```
Returns true if the specified object is marked as borrowed
```

<a id="sym-1246788"></a>

## UE::RemoteObject::Private::FindOrAddRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 109 · prototype

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FindOrAddRemoteObjectStub(FRemoteObjectId ObjectId,FRemoteServerId ResidentServerId=FRemoteServerId ())
```

[Разбор связанной реализации](symbols-1247.md#sym-1246685)

Комментарий исходника

```
Finds or adds a stub for a remote object that is known to be resident on a specific server and updates its ResidentServerId
@param ObjectId Remote object id to find or create a stub for
@param ResidentServerId (optional) New resident server id to set for the new or existing stub (can be invalid in which case the resident server id will be set to local for a new stub or will not be updated for an existing stub)
@return Stub for the specified remote object id
```

<a id="sym-1246789"></a>

## UE::RemoteObject::Private::RegisterSharedObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 114 · prototype

```
void UE::RemoteObject::Private::RegisterSharedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246686)

Комментарий исходника

```
Registers object for sharing, marking it as owned by the current server
```

<a id="sym-1246790"></a>

## UE::RemoteObject::Private::FindRemoteObjectStub

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 119 · prototype

```
UE::RemoteObject::Handle::FRemoteObjectStub * UE::RemoteObject::Private::FindRemoteObjectStub(FRemoteObjectId ObjectId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246696)

Комментарий исходника

```
Finds remote object stub
```

<a id="sym-1246791"></a>

## UE::RemoteObject::Private::GetServerBaseNameForUniqueName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 124 · prototype

```
FName UE::RemoteObject::Private::GetServerBaseNameForUniqueName(const UClass * Class)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246697)

Комментарий исходника

```
Gets a base FName that will be used to generate a unique object name (see MakeUniqueObjectName)
```

<a id="sym-1246792"></a>

## UE::RemoteObject::Private::StoreAssetPath

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 129 · prototype

```
void UE::RemoteObject::Private::StoreAssetPath(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246694)

Комментарий исходника

```
Stores FRemoteObjectPath for a remotely referenced asset that's about to be destroyed so that the engine knows it should load the asset when something requests it
```

<a id="sym-1246793"></a>

## UE::RemoteObject::Private::FindAssetPath

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 134 · prototype

```
FRemoteObjectPathName * UE::RemoteObject::Private::FindAssetPath(FRemoteObjectId RemoteId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246695)

Комментарий исходника

```
Attempts to find an FRemoteObjectPath for an object id representing an asset
```

<a id="sym-1246794"></a>

## UE::RemoteObject::Private::FUnsafeToMigrateScope::FUnsafeToMigrateScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 138 · prototype

```
UE::RemoteObject::Private::FUnsafeToMigrateScope::FUnsafeToMigrateScope()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246698)

<a id="sym-1246795"></a>

## UE::RemoteObject::Private::FUnsafeToMigrateScope::~FUnsafeToMigrateScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 139 · prototype

```
UE::RemoteObject::Private::FUnsafeToMigrateScope::~FUnsafeToMigrateScope()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246699)

<a id="sym-1246796"></a>

## UE::RemoteObject::Private::FScopedForceReturnObjectHandles::FScopedForceReturnObjectHandles

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 144 · prototype

```
UE::RemoteObject::Private::FScopedForceReturnObjectHandles::FScopedForceReturnObjectHandles()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246703)

<a id="sym-1246797"></a>

## UE::RemoteObject::Private::FScopedForceReturnObjectHandles::~FScopedForceReturnObjectHandles

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 145 · prototype

```
UE::RemoteObject::Private::FScopedForceReturnObjectHandles::~FScopedForceReturnObjectHandles()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246704)

<a id="sym-1246798"></a>

## UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 150 · function

```
FRemoteServerId UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized(FRemoteServerId InId)
```

Возвращает результат InId.GetLocalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает InId.GetLocalized()
```

<a id="sym-1246799"></a>

## UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetGlobalized

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 154 · function

```
FRemoteServerId UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetGlobalized(FRemoteServerId InId)
```

Возвращает результат InId.GetGlobalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает InId.GetGlobalized()
```

<a id="sym-1246800"></a>

## UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 158 · function

```
FRemoteObjectId UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetLocalized(FRemoteObjectId InId)
```

Возвращает результат InId.GetLocalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает InId.GetLocalized()
```

<a id="sym-1246801"></a>

## UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetGlobalized

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 162 · function

```
FRemoteObjectId UE::RemoteObject::Private::FRemoteIdLocalizationHelper::GetGlobalized(FRemoteObjectId InId)
```

Возвращает результат InId.GetGlobalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает InId.GetGlobalized()
```

<a id="sym-1246802"></a>

## UE::RemoteObject::Private::IsForceReturnObjectHandles

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 171 · prototype

```
bool UE::RemoteObject::Private::IsForceReturnObjectHandles()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246701)

Комментарий исходника

```
Returns true if UE::RemoteObject::Handle::Resolve() functions are forced to return FObjectHandles instead of the actual UObject pointers
```

<a id="sym-1246803"></a>

## UE::RemoteObject::Private::IsRemoteObjectSystemInitialized

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 176 · prototype

```
bool UE::RemoteObject::Private::IsRemoteObjectSystemInitialized()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246702)

Комментарий исходника

```
Returns true if the internal structures used by the remote object system are initialized
```

<a id="sym-1246804"></a>

## UE::RemoteObject::Private::IsRemoteObjectSystemCompiledInAndInitialized

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 181 · function

```
bool UE::RemoteObject::Private::IsRemoteObjectSystemCompiledInAndInitialized()
```

AST · строки 181–188

```
183 Если (FRemoteObjectId::RemoteObjectSupportCompiledIn)
185   Возвращает IsRemoteObjectSystemInitialized()
187 Возвращает false
```

<a id="sym-1246805"></a>

## UE::RemoteObject::Private::ForEachStubWithMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 193 · prototype

```
void UE::RemoteObject::Private::ForEachStubWithMigratedData(TFunctionRef<bool (UE::RemoteObject::Handle::FRemoteObjectStub *)> Operation)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246705)

Комментарий исходника

```
Calls the provided function for each of the internally stored stubs that references valid migration data
```

<a id="sym-1246806"></a>

## UE::RemoteObject::Private::SetTransactionallyPostMigratingObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 198 · prototype

```
void UE::RemoteObject::Private::SetTransactionallyPostMigratingObjects(bool bIsPostMigrating)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246706)

Комментарий исходника

```
Sets an internal flag indicating if the current thread is transactionally deserializing and PostMigrating objects
```

<a id="sym-1246807"></a>

## UE::RemoteObject::Transfer::Private::StoreUnreachableRemoteObjectsToDatabase

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectPrivate.h, строка 208 · prototype

```
void UE::RemoteObject::Transfer::Private::StoreUnreachableRemoteObjectsToDatabase(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246990)

Комментарий исходника

```
Stores remotely referenced unreachable objects to database
```

<a id="sym-1246808"></a>

## FindImmutableArchetype

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 60 · prototype

```
const UObject * FindImmutableArchetype(const UObject * InObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1246809"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 64 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRemoteSerialization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1246810"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 66 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteObjectBytes & Chunk)
```

Границы Ctags · строки 66–70

```
68 Операция — Ar << Chunk.Bytes
69 Возвращает Ar
```

<a id="sym-1246811"></a>

## operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 72 · function

```
FArchive & operator <<(FArchive & Ar,FPackedRemoteObjectHeader & Header)
```

Границы Ctags · строки 72–79

```
74 Операция — Ar << Header.NameIndex
75 Операция — Ar << Header.IdIndex
76 Операция — Ar << Header.ClassIndex
78 Возвращает Ar
```

<a id="sym-1246812"></a>

## UE::RemoteObject::Serialization::Private::GetNextMigrationId

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 90 · function

```
FRemoteObjectId UE::RemoteObject::Serialization::Private::GetNextMigrationId(FRemoteServerId ServerId=FRemoteServerId::GetLocalServerId ())
```

AST с фрагментами · строки 90–103

```
92 Вызывает checkf(ServerId.IsLocal() || ServerId.IsDatabase(), TEXT("Migration id can only be generated for the Local server or Database, requested for %s"), *ServerId.ToString())
93 Объявляет — uint64 SerialNumber = 0;
94 Операция — UE_AUTORTFM_OPEN { uint64 CurrentSerialNumber = MigrationSerialNumber.load(std::memory_order_relaxed)
97 Тело цикла — do
99   Записывает в SerialNumber значение (CurrentSerialNumber <= MAX_REMOTE_OBJECT_SERIAL_NUMBER) ? CurrentSerialNumber : 1
97 Условие продолжения — (!MigrationSerialNumber.compare_exchange_weak(CurrentSerialNumber, SerialNumber + 1, std::memory_order_relaxed))
```

<a id="sym-1246813"></a>

## UE::RemoteObject::Serialization::Disk::SerializeFileHeader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 125 · function

```
void UE::RemoteObject::Serialization::Disk::SerializeFileHeader(FArchive & Ar,FRemoteObjectFileHeader & InHeader)
```

AST · строки 125–130

```
127 Объявляет — int32 SerializedFileType = (int32)InHeader.FileType;
128 Операция — Ar << SerializedFileType
129 Операция — Ar << InHeader.RootObjectId
```

<a id="sym-1246814"></a>

## UE::RemoteObject::Serialization::Disk::DeserializeFileHeader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 132 · function

```
void UE::RemoteObject::Serialization::Disk::DeserializeFileHeader(FArchive & Ar,FRemoteObjectFileHeader & OutHeader)
```

AST · строки 132–140

```
134 Объявляет — int32 SerializedFileType = -1;
135 Операция — Ar << SerializedFileType
136 Вызывает checkf(SerializedFileType >= (int32)ERemoteObjectFileType::Data && SerializedFileType <= (int32)ERemoteObjectFileType::Max, TEXT("Unknown remote object file type %d"), SerializedFileType)
138 Записывает в OutHeader.FileType значение (ERemoteObjectFileType)SerializedFileType
139 Операция — Ar << OutHeader.RootObjectId
```

<a id="sym-1246815"></a>

## UE::RemoteObject::Serialization::Disk::SerializeNameTables

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 142 · function

```
void UE::RemoteObject::Serialization::Disk::SerializeNameTables(FArchive & Ar,const FRemoteObjectData & InObjectData)
```

AST · строки 142–157

```
144 Объявляет — FRemoteObjectId MigrationId = InObjectData.MigrationId;
145 Операция — Ar << MigrationId
147 Объявляет — FNameIndexType NumNames = IntCastChecked<FNameIndexType>(InObjectData.Tables.Names.Num());
148 Операция — Ar << NumNames
149 Перебор — for (const FName& Name : InObjectData.Tables.Names)
151   Объявляет — FString NameString = Name.ToString();
152   Операция — Ar << NameString
154 Операция — Ar << const_cast<TArray<FRemoteObjectId>&>(InObjectData.Tables.RemoteIds)
155 Операция — Ar << const_cast<TArray<FPackedRemoteObjectPathName>&>(InObjectData.PathNames)
156 Операция — Ar << const_cast<TArray<FPackedRemoteObjectHeader>&>(InObjectData.SerializedObjectHeaders)
```

<a id="sym-1246816"></a>

## UE::RemoteObject::Serialization::Disk::DeserializeNameTables

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 159 · function

```
void UE::RemoteObject::Serialization::Disk::DeserializeNameTables(FArchive & Ar,FRemoteObjectData & OutObjectData)
```

AST · строки 159–174

```
161 Операция — Ar << OutObjectData.MigrationId
162 Вызывает OutObjectData.Tables.Names.Reset()
163 Объявляет — FNameIndexType NumNames = 0;
164 Операция — Ar << NumNames
165 Цикл — for (FNameIndexType NameIndex = 0; NameIndex < NumNames; ++NameIndex)
167   Объявляет — FString NameString;
168   Операция — Ar << NameString
169   Вызывает OutObjectData.Tables.Names.Add(FName(NameString, FNAME_Add))
171 Операция — Ar << OutObjectData.Tables.RemoteIds
172 Операция — Ar << OutObjectData.PathNames
173 Операция — Ar << OutObjectData.SerializedObjectHeaders
```

<a id="sym-1246817"></a>

## UE::RemoteObject::Serialization::Disk::GenerateRemoteObjectFilename

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 176 · function

```
FString UE::RemoteObject::Serialization::Disk::GenerateRemoteObjectFilename(FRemoteObjectId ObjectId,FRemoteServerId OwnerServerId)
```

AST · строки 176–179

```
178 Возвращает FPaths::Combine(*FPaths::ProjectSavedDir(), *(FString::Printf(TEXT("%s-%s_%s.remote"), *FRemoteServerId::GetLocalServerId().ToString(), *ObjectId.ToString(ERemoteIdToStringVerbosity::Id), *OwnerServerId.ToString())))
```

<a id="sym-1246818"></a>

## UE::RemoteObject::Serialization::Disk::LoadObjectFromDiskInternal

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 181 · function

```
void UE::RemoteObject::Serialization::Disk::LoadObjectFromDiskInternal(const FUObjectMigrationContext & MigrationContext,FRemoteObjectId RootObjectId,FRemoteObjectData & OutData,ERemoteObjectFileType PreviousFileType)
```

AST · строки 181–205

```
183 Объявляет — FString Filename(GenerateRemoteObjectFilename(RootObjectId, MigrationContext.OwnerServerId));
184 Объявляет — TUniquePtr<FArchive> FileReader{ IFileManager::Get().CreateFileReader(*Filename) };
185 Вызывает checkf(FileReader.IsValid(), TEXT("Unable to create file reader for remote object %s"), *MigrationContext.ObjectId.ToString())
187 Объявляет — FRemoteObjectFileHeader Header;
188 Вызывает DeserializeFileHeader(*FileReader, Header)
190 Если (Header.FileType == ERemoteObjectFileType::Redirector)
193   Вызывает checkf(PreviousFileType != ERemoteObjectFileType::Redirector, TEXT("A remote object file redirector redirected to another redirector (Context Object ID: %s, RootObjectId: %s)"), *MigrationContext.ObjectId.ToString(), *RootObjectId.ToString())
195   Вызывает LoadObjectFromDiskInternal(MigrationContext, Header.RootObjectId, OutData, Header.FileType)
197 Иначе
199   Вызывает DeserializeNameTables(*FileReader, OutData)
200   Операция — *FileReader << OutData.Bytes
203 Вызывает FileReader->Close()
204 Вызывает IFileManager::Get().Delete(*Filename, false, true, true)
```

<a id="sym-1246819"></a>

## UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 207 · function

```
void UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk(const FUObjectMigrationContext & MigrationContext)
```

AST · строки 207–230

```
209 Объявляет — FRemoteObjectData ObjectData;
210 Вызывает LoadObjectFromDiskInternal(MigrationContext, MigrationContext.ObjectId, ObjectData, ERemoteObjectFileType::Unknown)
214 Записывает в ObjectData.MigrationId значение UE::RemoteObject::Serialization::Private::GetNextMigrationId(FRemoteServerId(ERemoteServerIdConstants::Database))
216 Объявляет — FRemoteObjectId RootObjectId(ObjectData.GetRootSerializedObjectId());
217 Перебор — for (FRemoteObjectId SerializedObjectId : ObjectData)
219   Если (SerializedObjectId != RootObjectId)
221     Объявляет — FString Filename(GenerateRemoteObjectFilename(SerializedObjectId, MigrationContext.OwnerServerId));
222     Вызывает IFileManager::Get().Delete(*Filename, false, true, true)
227 Объявляет — FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
228 Объявляет — const FRemoteServerId& DatabaseId = UE::RemoteObject::Transfer::DatabaseId;
229 Вызывает UE::RemoteObject::Transfer::OnObjectDataReceived(LocalServerId, MigrationContext.ObjectId, DatabaseId, ObjectData)
```

<a id="sym-1246820"></a>

## UE::RemoteObject::Serialization::Disk::SaveObjectToDisk

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 232 · function

```
void UE::RemoteObject::Serialization::Disk::SaveObjectToDisk(const UE::RemoteObject::Transfer::FMigrateSendParams & Params)
```

AST · строки 232–259

```
234 Вызывает checkf(Params.MigrationContext.ObjectId == Params.ObjectData.GetRootSerializedObjectId(), TEXT("Saving a subobject %s to disk. Only its root %s can be saved directly."), *Params.MigrationContext.ObjectId.ToString(), *Params.ObjectData.GetRootSerializedObjectId().ToString())
238 Объявляет — TUniquePtr<FArchive> RootFileWriter{ IFileManager::Get().CreateFileWriter(*GenerateRemoteObjectFilename(Params.MigrationContext.ObjectId, Params.MigrationContext.OwnerServerId)) };
239 Вызывает checkf(RootFileWriter.IsValid(), TEXT("Unable to create file writer for remote object %s"), *Params.MigrationContext.ObjectId.ToString())
241 Объявляет — FRemoteObjectFileHeader RootHeader{ ERemoteObjectFileType::Data, Params.MigrationContext.ObjectId };
242 Вызывает SerializeFileHeader(*RootFileWriter, RootHeader)
243 Вызывает SerializeNameTables(*RootFileWriter, Params.ObjectData)
244 Операция — *RootFileWriter << const_cast<TArray<FRemoteObjectBytes>&>(Params.ObjectData.Bytes)
245 Вызывает RootFileWriter->Close()
248 Объявляет — FRemoteObjectFileHeader SubobjectHeader{ ERemoteObjectFileType::Redirector, Params.MigrationContext.ObjectId };
249 Перебор — for (FRemoteObjectId SerializedObjectId : Params.ObjectData)
251   Если (SerializedObjectId != Params.MigrationContext.ObjectId)
253     Объявляет — TUniquePtr<FArchive> SubobjectFileWriter{ IFileManager::Get().CreateFileWriter(*GenerateRemoteObjectFilename(SerializedObjectId, Params.MigrationContext.OwnerServerId)) };
254     Вызывает checkf(SubobjectFileWriter.IsValid(), TEXT("Unable to create file writer for remote object redirector %s"), *SerializedObjectId.ToString())
255     Вызывает SerializeFileHeader(*SubobjectFileWriter, SubobjectHeader)
256     Вызывает SubobjectFileWriter->Close()
```

<a id="sym-1246821"></a>

## UE::RemoteObject::Serialization::FindArchetype

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 266 · function

```
UObject * UE::RemoteObject::Serialization::FindArchetype(const UObject * InObj)
```

AST · строки 266–286

```
268 Объявляет — using namespace UE::CoreUObject::Private;
270 Если (GUseImmutableArchetypes)
272   Объявляет — bool bNativeObject = true;
275   Цикл — for (const UObject* OuterIt = InObj; OuterIt && bNativeObject; OuterIt = FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(OuterIt))
277     Объявляет — UClass* ObjectClass = OuterIt->GetClass();
278     Записывает в bNativeObject значение !ObjectClass->HasAnyClassFlags(CLASS_CompiledFromBlueprint)
280   Если (bNativeObject)
282     Возвращает const_cast<UObject*>(FindImmutableArchetype(InObj))
285 Возвращает InObj->GetArchetype()
```

<a id="sym-1246822"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::Find

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 288 · function

```
const FRemoteObjectConstructionParams * UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::Find(FName InName,UObject * InOuter) const
```

AST · строки 288–300

```
290 Объявляет — const FRemoteObjectId OuterId(InOuter);
292 Перебор — for (const FRemoteObjectConstructionParams& RemoteObjectParams : Overrides)
294   Если (RemoteObjectParams.Name == InName && RemoteObjectParams.OuterId == OuterId)
296     Возвращает &RemoteObjectParams
299 Возвращает nullptr
```

<a id="sym-1246823"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Get

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 302 · function

```
FRemoteObjectConstructionOverridesStack & UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Get()
```

Границы Ctags · строки 302–307

```
304 Вызывает checkf(IsInGameThread(), TEXT("Currently FRemoteObjectConstructionOverridesStack singleton can only be accessed from the game thread"))
305 Объявляет — static FRemoteObjectConstructionOverridesStack Singleton;
306 Возвращает Singleton
```

<a id="sym-1246824"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::~FRemoteObjectConstructionOverridesStack

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 309 · function

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::~FRemoteObjectConstructionOverridesStack()
```

AST · строки 309–312

```
311 Вызывает checkf(Stack.Num() == 0, TEXT("RemoteObjectConstructionOverridesStack still contains overrides"))
```

<a id="sym-1246825"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Find

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 314 · function

```
const FRemoteObjectConstructionParams * UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Find(FName InName,UObject * InOuter) const
```

AST · строки 314–322

```
316 Объявляет — const FRemoteObjectConstructionParams* Result = nullptr;
317 Цикл — for (int32 StackIndex = Stack.Num() - 1; !Result && StackIndex >= 0; --StackIndex)
319   Записывает в Result значение Stack[StackIndex]->Find(InName, InOuter)
321 Возвращает Result
```

<a id="sym-1246826"></a>

## UE::RemoteObject::Serialization::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 331 · function

```
FArchive & UE::RemoteObject::Serialization::operator <<(FArchive & Ar,ERemoteReferenceType & RefType)
```

Границы Ctags · строки 331–337

```
333 Объявляет — uint8 SerialziedType = (uint8)RefType;
334 Операция — Ar << SerialziedType
335 Записывает в RefType значение (ERemoteReferenceType)SerialziedType
336 Возвращает Ar
```

<a id="sym-1246827"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::DumpStatsToLog

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 376 · function

```
void UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::DumpStatsToLog()
```

AST · строки 376–428

```
378 Если (!GDebugRemoteObjectSerialization)
380   Завершает вызов без значения
383 Объявляет — int64 NameTableSize = 0;
385 Объявляет — TArray<uint8> NameTableData;
386 Объявляет — FMemoryWriter NameTableWriter(NameTableData);
387 Вызывает UE::RemoteObject::Serialization::Disk::SerializeNameTables(NameTableWriter, ObjectData)
388 Записывает в NameTableSize значение NameTableData.Num()
391 Объявляет — const int64 TotalSize = NameTableSize + ObjectData.GetNumBytes();
393 Вызывает UE_LOGF(LogRemoteSerialization, Log, "%ls Object Data stats for %ls %ls (Object Data toal: %d, total: %lld):", *GetArchiveName(), *FRemoteObjectId(RootObject).ToString(), *GetFullNameSafe(RootObject), ObjectData.GetNumBytes(), TotalSize)
394 Вызывает UE_LOGF(LogRemoteSerialization, Log, "  Name Table total size: %lld (Names: %d, RemoteIds: %d, Paths: %d)", NameTableSize, ObjectData.Tables.Names.Num(), ObjectData.Tables.RemoteIds.Num(), ObjectData.PathNames.Num())
396 Объявляет — TArray<FString> SortedPathNames;
397 Перебор — for (const FPackedRemoteObjectPathName& PathName : ObjectData.PathNames)
399   Вызывает SortedPathNames.Add(PathName.ToString(ObjectData.Tables))
401 Вызывает SortedPathNames.Sort()
402 Перебор — for (const FString& PathName : SortedPathNames)
404   Вызывает UE_LOGF(LogRemoteSerialization, Log, "    %ls", *PathName)
407 Перебор — for (const TPair<FString, TMap<FProperty*, FMigratedPropertyStats>>& ObjectStatsPair : ObjectPropertyStats)
409   Объявляет — const FString& Obj = ObjectStatsPair.Key;
410   Объявляет — const TMap<FProperty*, FMigratedPropertyStats>& PropStats = ObjectStatsPair.Value;
412   Объявляет — int64 Total = 0;
413   Перебор — for (const TPair<FProperty*, FMigratedPropertyStats>& PropertyPair : PropStats)
415     Объявляет — const FMigratedPropertyStats& Stats = PropertyPair.Value;
416     Обновляет Total операцией += с Stats.Size
419   Вызывает UE_LOGF(LogRemoteSerialization, Log, "  Data serialized for %ls (Total: %lld):", Obj.Len() ? *Obj : TEXT("Native Serialize"), Total)
421   Перебор — for (const TPair<FProperty*, FMigratedPropertyStats>& PropertyPair : PropStats)
423     Объявляет — FProperty* Prop = PropertyPair.Key;
424     Объявляет — const FMigratedPropertyStats& Stats = PropertyPair.Value;
425     Вызывает UE_LOGF(LogRemoteSerialization, Log, "    %ls: size: %lld, count: %lld", Prop ? *GetFullNameSafe(Prop) : TEXT("Native Serialize"), Stats.Size, Stats.Count)
```

<a id="sym-1246828"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::TArchiveRemoteObjectBase

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 433 · function

```
UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::TArchiveRemoteObjectBase(FRemoteObjectData & InObjectData,const FUObjectMigrationContext * InContext,const TCHAR * InArchiveName)
```

AST · строки 433–452

```
434 Инициализирует — : T(SerializedBytes) , ObjectData(InObjectData) , MigrationContext(InContext) , ArchiveName(InArchiveName)
439 Вызывает T::SetIsPersistent(false)
440 Вызывает T::SetUseUnversionedPropertySerialization(true)
441 Вызывает T::SetPortFlags(PPF_AvoidRemoteObjectMigration)
443 Если (T::IsLoading())
445   Объявляет — int32 NumSerializedBytes = InObjectData.GetNumBytes();
446   Вызывает SerializedBytes.Reserve(NumSerializedBytes)
447   Перебор — for (const FRemoteObjectBytes& Chunk : ObjectData.Bytes)
449     Вызывает SerializedBytes.Append(Chunk.Bytes)
```

<a id="sym-1246829"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::~TArchiveRemoteObjectBase

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 454 · function

```
UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::~TArchiveRemoteObjectBase()
```

AST · строки 454–481

```
456 Если (SerializedBytes.Num() > ObjectData.GetNumBytes())
458   Вызывает ObjectData.Bytes.Empty()
460   Объявляет — constexpr int32 MaxChunkSize = int32(TNumericLimits<uint16>::Max()) - 1;
461   Объявляет — const uint8* RawBytes = SerializedBytes.GetData();
462   Объявляет — int32 NumBytes = SerializedBytes.Num();
463   Объявляет — int32 NumChunks = (NumBytes + MaxChunkSize - 1) / MaxChunkSize;
464   Вызывает ObjectData.Bytes.AddDefaulted(NumChunks)
466   Перебор — for (FRemoteObjectBytes& Chunk : ObjectData.Bytes)
468     Объявляет — int32 ChunkSize = FMath::Min(NumBytes, MaxChunkSize);
469     Если (ChunkSize > 0)
471       Вызывает Chunk.Bytes.AddZeroed(ChunkSize)
472       Вызывает FMemory::Memcpy(Chunk.Bytes.GetData(), RawBytes, ChunkSize)
473       Обновляет RawBytes операцией += с ChunkSize
474       Обновляет NumBytes операцией -= с ChunkSize
478 Ветка препроцессора — #if UE_WITH_REMOTEOBJECTARCHIVE_DEBUGGING
479   Вызывает DumpStatsToLog()
```

<a id="sym-1246830"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::GetArchiveName

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 483 · function

```
FString UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::GetArchiveName() const
```

AST · строки 483–486

```
485 Возвращает ArchiveName
```

<a id="sym-1246831"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::GetMigrationContext

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 488 · function

```
const FUObjectMigrationContext * UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::GetMigrationContext() const
```

AST · строки 488–491

```
490 Возвращает MigrationContext
```

<a id="sym-1246832"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::SetRootObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 493 · function

```
void UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::SetRootObject(UObject * InRoot)
```

Выполняет присваивание RootObject из InRoot. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 493–496

```
495 Записывает в RootObject значение InRoot
```

<a id="sym-1246833"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::GetRootObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 498 · function

```
UObject * UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::GetRootObject() const
```

AST · строки 498–501

```
500 Возвращает RootObject
```

<a id="sym-1246834"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::SetSerializationScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 504 · function

```
void UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::SetSerializationScope(const TCHAR * InScope)
```

AST · строки 504–510

```
506 Если (GDebugRemoteObjectSerialization)
508   Записывает в SerializationScope значение InScope
```

<a id="sym-1246835"></a>

## UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 512 · function

```
void UE::RemoteObject::Serialization::TArchiveRemoteObjectBase::Serialize(void * Data,int64 Num)
```

AST · строки 512–539

```
514 Если (!GDebugRemoteObjectSerialization)
516   Вызывает T::Serialize(Data, Num)
518 Иначе
520   Объявляет — FProperty* CurrentProperty = nullptr;
521   Если (const FArchiveSerializedPropertyChain* PropChain = T::GetSerializedPropertyChain())
523     Если (PropChain->GetNumProperties())
525       Записывает в CurrentProperty значение PropChain->GetPropertyFromRoot(0)
529   Объявляет — TMap<FProperty*, FMigratedPropertyStats>& ObjectStats = ObjectPropertyStats.FindOrAdd(SerializationScope);
530   Объявляет — FMigratedPropertyStats& PropertyStats = ObjectStats.FindOrAdd(CurrentProperty);
532   Объявляет — const int64 StartPos = T::Tell();
534   Вызывает T::Serialize(Data, Num)
536   Обновляет PropertyStats.Size операцией += с T::Tell() - StartPos
537   Операция — PropertyStats.Count++
```

<a id="sym-1246836"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 556 · function

```
FRemoteObjectReferenceInfo UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetReferenceInfo(const FObjectPtr & ObjPtr,UObject * InRootObject)
```

AST · строки 556–586

```
558 Объявляет — using namespace UE::RemoteObject;
559 Объявляет — using namespace UE::RemoteObject::Handle;
561 Объявляет — FRemoteObjectReferenceInfo Info;
562 Записывает в Info.Id значение ObjPtr.GetRemoteId()
563 Если (ObjPtr)
565   Если (ObjPtr.GetResidence() == EResidence::Local)
567     Записывает в Info.Object значение ObjPtr.Get()
568     Записывает в Info.bIsSubobject значение Info.Object->IsIn(InRootObject)
570     Если (Info.Object == InRootObject || Info.bIsSubobject || (Info.Id.GetServerId().IsValid() && Info.Id.GetServerId() != FRemoteServerId::GetLocalServerId() && !Info.Id.IsAsset()))
572       Записывает в Info.Type значение ERemoteReferenceType::IdOnly
574     Иначе
577       Записывает в Info.Type значение ERemoteReferenceType::PathName
580   Иначе
582     Записывает в Info.Type значение ERemoteReferenceType::IdOnly
585 Возвращает Info
```

<a id="sym-1246837"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::PopulateObjectHeader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 588 · function

```
bool UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::PopulateObjectHeader(UObject * Object,FRemoteObjectHeader & OutHeader)
```

AST · строки 588–603

```
590 Объявляет — using namespace UE::RemoteObject;
591 Объявляет — using namespace UE::RemoteObject::Private;
592 Объявляет — using namespace UE::CoreUObject::Private;
594 Записывает в OutHeader.Name значение AddNameToNameMap(Object->GetFName())
595 Записывает в OutHeader.RemoteId значение AddRemoteIdToIdMap(FRemoteObjectId(Object))
596 Записывает в OutHeader.Class значение Object->GetClass()
597 Объявляет — UObject* Outer = FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Object);
598 Записывает в OutHeader.Outer значение Outer
599 Записывает в OutHeader.Archetype значение Object->GetArchetype()
600 Записывает в OutHeader.InternalFlags значение (int32)(Object->GetInternalFlags() & EInternalObjectFlags::Garbage)
602 Возвращает true
```

<a id="sym-1246838"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::CreatePackedObjectHeaders

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 605 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::CreatePackedObjectHeaders(const TArray<FRemoteObjectHeader> & InHeaders)
```

AST · строки 605–616

```
607 Вызывает checkf(ObjectData.SerializedObjectHeaders.Num() == 0, TEXT("Packed object headers already created"))
609 Перебор — for (const FRemoteObjectHeader& Header : InHeaders)
611   Объявляет — FPackedRemoteObjectHeader& PackedHeader = ObjectData.SerializedObjectHeaders.Emplace_GetRef();
612   Записывает в PackedHeader.NameIndex значение Header.Name
613   Записывает в PackedHeader.IdIndex значение Header.RemoteId
614   Записывает в PackedHeader.ClassIndex значение AddPathNameToNameMap(Header.Class)
```

<a id="sym-1246839"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetReferenceInfo

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 619 · function

```
FRemoteObjectReferenceInfo UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetReferenceInfo(const FObjectPtr & ObjPtr) const
```

Возвращает результат GetReferenceInfo с аргументами ObjPtr, RootObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает GetReferenceInfo(ObjPtr, RootObject)
```

<a id="sym-1246840"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::WriteObjectReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 624 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::WriteObjectReference(const FRemoteObjectReferenceInfo & RefInfo)
```

AST · строки 624–642

```
626 Объявляет — using namespace UE::CoreUObject::Private;
628 Операция — *this << RefInfo.Type
630 Объявляет — FNameIndexType IdIndex = 0;
631 Если (RefInfo.Type != ERemoteReferenceType::None)
633   Записывает в IdIndex значение AddRemoteIdToIdMap(RefInfo.Id)
634   Операция — *this << IdIndex
636   Если (RefInfo.Type == ERemoteReferenceType::PathName)
638     Объявляет — FNameIndexType PathNameIndex = AddPathNameToNameMap(RefInfo.Object);
639     Операция — *this << PathNameIndex
```

<a id="sym-1246841"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::WriteObjectPtr

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 644 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::WriteObjectPtr(const FObjectPtr & ObjPtr)
```

AST с фрагментами · строки 644–675

```
646 Объявляет — using namespace UE::CoreUObject::Private;
647 Объявляет — using namespace UE::RemoteObject::Private;
648 Объявляет — using namespace UE::RemoteObject::Handle;
650 Объявляет — FRemoteObjectReferenceInfo Info = GetReferenceInfo(ObjPtr);
651 Вызывает WriteObjectReference(Info)
653 Если (ObjPtr && ObjPtr.GetResidence() == EResidence::Local)
655   Объявляет — UObject* Object = ObjPtr.Get();
659   Если (!IsRemoteReference(Object))
661     Если (ReferencedObjectsSet)
663       Операция — UE_AUTORTFM_OPEN { ReferencedObjectsSet->Add(Object); }
670   Если (Info.Type == ERemoteReferenceType::IdOnly && Info.bIsSubobject && !EnumHasAnyFlags(RemoteSerializationFlags, ERemoteObjectSerializationFlags::Resetting))
672     Вызывает checkf(ObjectsToSerialize.Contains(Object), TEXT("Serializing an object reference (%s) that is not in the ObjectsToSerialize list for root %s"), *GetPathNameSafe(Object), *GetPathNameSafe(RootObject))
```

<a id="sym-1246842"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::FArchiveRemoteObjectWriter

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 679 · function

```
UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::FArchiveRemoteObjectWriter(UObject * InRootObject,FRemoteObjectData & OutObjectData,const FUObjectMigrationContext * InMigrationContext,const TCHAR * ArchiveName=nullptr,TSet<UObject * > * OutReferencedObjectsSet=nullptr,ERemoteObjectSerializationFlags Flags=ERemoteObjectSerializationFlags::None)
```

AST · строки 679–694

```
685 Инициализирует — : TArchiveRemoteObjectBase<FMemoryWriter>(OutObjectData, InMigrationContext, ArchiveName ? ArchiveName : TEXT("RemoteObjectWriter")) , RemoteSerializationFlags(Flags)
688 Операция — static_assert(sizeof(FNameIndexType) == sizeof(FRemoteObjectTables::FNameIndexType), "Name Index type must match the type used for storing remote object path name indices");
690 Вызывает SetRootObject(InRootObject)
691 Вызывает ObjectsToSerialize.Add(InRootObject)
693 Записывает в ReferencedObjectsSet значение OutReferencedObjectsSet
```

<a id="sym-1246843"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetArchetypeFromLoader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 696 · function

```
UObject * UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetArchetypeFromLoader(const UObject * Obj)
```

Возвращает результат FindArchetype с аргументами Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает FindArchetype(Obj)
```

<a id="sym-1246844"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::AddNameToNameMap

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 701 · function

```
FNameIndexType UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::AddNameToNameMap(const FName & Name)
```

AST · строки 701–715

```
703 Объявляет — FNameIndexType NameIndex = TNumericLimits<FNameIndexType>::Max();
704 Если (FNameIndexType* ExistingNameIndex = NameMap.Find(Name))
706   Записывает в NameIndex значение *ExistingNameIndex
708 Иначе
710   Объявляет — int32 NewIndex = ObjectData.Tables.Names.Add(Name);
711   Записывает в NameIndex значение IntCastChecked<FNameIndexType>(NewIndex)
712   Вызывает NameMap.Add(Name, NameIndex)
714 Возвращает NameIndex
```

<a id="sym-1246845"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::AddRemoteIdToIdMap

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 717 · function

```
FNameIndexType UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::AddRemoteIdToIdMap(FRemoteObjectId RemoteId)
```

AST · строки 717–731

```
719 Объявляет — FNameIndexType IdIndex = TNumericLimits<FNameIndexType>::Max();
720 Если (FNameIndexType* ExistingIdIndex = RemoteIdMap.Find(RemoteId))
722   Записывает в IdIndex значение *ExistingIdIndex
724 Иначе
726   Объявляет — int32 NewIndex = ObjectData.Tables.RemoteIds.Add(RemoteId);
727   Записывает в IdIndex значение IntCastChecked<FNameIndexType>(NewIndex)
728   Вызывает RemoteIdMap.Add(RemoteId, IdIndex)
730 Возвращает IdIndex
```

<a id="sym-1246846"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::AddPathNameToNameMap

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 733 · function

```
FNameIndexType UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::AddPathNameToNameMap(UObject * Object)
```

AST · строки 733–756

```
735 Объявляет — FNameIndexType PathNameIndex = TNumericLimits<FNameIndexType>::Max();
736 Если (FNameIndexType* ExistingPathNameIndex = PathNameMap.Find(Object))
738   Записывает в PathNameIndex значение *ExistingPathNameIndex
740 Иначе
742   Объявляет — int32 NewPathNameIndex = ObjectData.PathNames.AddDefaulted();
743   Записывает в PathNameIndex значение IntCastChecked<FNameIndexType>(NewPathNameIndex)
745   Объявляет — FPackedRemoteObjectPathName& NewPathName = ObjectData.PathNames[PathNameIndex];
748   Цикл — for (UObject* OuterChain = Object; OuterChain; OuterChain = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(OuterChain))
750     Вызывает NewPathName.RemoteIds.Add(AddRemoteIdToIdMap(FRemoteObjectId(OuterChain)))
751     Вызывает NewPathName.Names.Add(AddNameToNameMap(OuterChain->GetFName()))
753   Вызывает PathNameMap.Add(Object, PathNameIndex)
755 Возвращает PathNameIndex
```

<a id="sym-1246847"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 758 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 758–762

```
760 Вызывает WriteObjectPtr(FObjectPtr(Obj))
761 Возвращает *this
```

<a id="sym-1246848"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 764 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(FName & Name)
```

Границы Ctags · строки 764–769

```
766 Объявляет — FNameIndexType NameIndex = AddNameToNameMap(Name);
767 Операция — *this << NameIndex
768 Возвращает *this
```

<a id="sym-1246849"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 771 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 771–771

```
771 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-1246850"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 772 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 772–776

```
774 Вызывает WriteObjectPtr(Value)
775 Возвращает *this
```

<a id="sym-1246851"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 777 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 777–777

```
777 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-1246852"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 778 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 778–778

```
778 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-1246853"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 779 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags с фрагментами · строки 779–797

```
781 Объявляет — using namespace UE::RemoteObject::Handle;
782 Объявляет — FObjectPtr Ptr;
783 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
784   Объявляет — const FRemoteObjectId WeakPtrId = Value.GetRemoteId();
785   Если (GetResidence(WeakPtrId) != EResidence::Local)
787     Записывает в Ptr значение FObjectPtr(WeakPtrId)
789   Фрагмент с неоднозначным синтаксисом — else
792 Записывает в Ptr значение Value.Get(/** bEvenIfGarbage */ true)
794 Вызывает WriteObjectPtr(Ptr)
796 Возвращает *this
```

<a id="sym-1246854"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetObjectsToSerialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 799 · function

```
TArray<UObject * > & UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetObjectsToSerialize()
```

Границы Ctags · строки 799–802

```
801 Возвращает ObjectsToSerialize
```

<a id="sym-1246855"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::SerializeRemoteObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 804 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::SerializeRemoteObject(UObject * Object,const FRemoteObjectHeader & Header)
```

Передаёт управление Object->Serialize с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 804–807

```
806 Вызывает Object->Serialize(*this)
```

<a id="sym-1246856"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetRemoteObjectId

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 809 · function

```
FRemoteObjectId UE::RemoteObject::Serialization::FArchiveRemoteObjectWriter::GetRemoteObjectId(FNameIndexType IdIndex) const
```

Возвращает результат индексирования ObjectData.Tables.RemoteIds значением IdIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ObjectData.Tables.RemoteIds.

AST · строки 809–812

```
811 Возвращает ObjectData.Tables.RemoteIds[IdIndex]
```

<a id="sym-1246857"></a>

## UE::RemoteObject::Serialization::TRemoteObjectArchiveScope::TRemoteObjectArchiveScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 820 · function

```
UE::RemoteObject::Serialization::TRemoteObjectArchiveScope::TRemoteObjectArchiveScope(TArchiveRemoteObjectBase<T> & InAr,const TCHAR * InScope)
```

AST · строки 820–826

```
821 Инициализирует — : Ar(InAr)
823 Ветка препроцессора — #if UE_WITH_REMOTEOBJECTARCHIVE_DEBUGGING
824   Вызывает Ar.SetSerializationScope(InScope)
```

<a id="sym-1246858"></a>

## UE::RemoteObject::Serialization::TRemoteObjectArchiveScope::TRemoteObjectArchiveScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 827 · function

```
UE::RemoteObject::Serialization::TRemoteObjectArchiveScope::TRemoteObjectArchiveScope(TArchiveRemoteObjectBase<T> & InAr,UObject * InObjectScope)
```

AST · строки 827–835

```
828 Инициализирует — : Ar(InAr)
830 Ветка препроцессора — #if UE_WITH_REMOTEOBJECTARCHIVE_DEBUGGING
831   Объявляет — UObject* Root = Ar.GetRootObject();
832   Объявляет — UObject* RootOuter = UE::CoreUObject::Private::FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Root);
833   Вызывает Ar.SetSerializationScope(*InObjectScope->GetFullName(RootOuter))
```

<a id="sym-1246859"></a>

## UE::RemoteObject::Serialization::TRemoteObjectArchiveScope::~TRemoteObjectArchiveScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 836 · function

```
UE::RemoteObject::Serialization::TRemoteObjectArchiveScope::~TRemoteObjectArchiveScope()
```

AST · строки 836–841

```
838 Ветка препроцессора — #if UE_WITH_REMOTEOBJECTARCHIVE_DEBUGGING
839   Вызывает Ar.SetSerializationScope(nullptr)
```

<a id="sym-1246860"></a>

## UE::RemoteObject::Serialization::FArchetypeDeltaWriter::FArchetypeDeltaWriter

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 860 · function

```
UE::RemoteObject::Serialization::FArchetypeDeltaWriter::FArchetypeDeltaWriter(UObject * InRootObject,FRemoteObjectData & OutObjectData)
```

AST · строки 860–863

```
861 Инициализирует — : FArchiveRemoteObjectWriter(InRootObject, OutObjectData, /*MigrationContext*/ nullptr, TEXT("RemoteArchetypeDeltaWriter"), nullptr, ERemoteObjectSerializationFlags::Resetting)
862 Пустое тело функции.
```

<a id="sym-1246861"></a>

## UE::RemoteObject::Serialization::FArchetypeDeltaWriter::GetArchetypeFromLoader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 865 · function

```
UObject * UE::RemoteObject::Serialization::FArchetypeDeltaWriter::GetArchetypeFromLoader(const UObject * InArchetype)
```

AST · строки 865–879

```
867 Вызывает checkf(!InArchetype || InArchetype->IsTemplate(), TEXT("FArchetypeDeltaWriter should only be serializing archetypes but is trying to find an instance for %s"), *GetPathNameSafe(InArchetype))
871 Если (InstanceScope)
873   Вызывает checkf(InArchetype == ArchetypeScope, TEXT("Serializing an instance %s without a matching archetype (expected: %s)"), *GetPathNameSafe(InstanceScope), *GetPathNameSafe(ArchetypeScope))
874   Возвращает InstanceScope
877 Вызывает UE_LOGF(LogRemoteSerialization, Warning, "FArchetypeDeltaWriter does not contain an archetype mapping for %ls", *GetPathNameSafe(InArchetype))
878 Возвращает FArchiveRemoteObjectWriter::GetArchetypeFromLoader(InArchetype)
```

<a id="sym-1246862"></a>

## UE::RemoteObject::Serialization::FArchetypeDeltaWriter::SerializeRemoteObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 881 · function

```
void UE::RemoteObject::Serialization::FArchetypeDeltaWriter::SerializeRemoteObject(UObject * Object,const FRemoteObjectHeader & Header)
```

AST · строки 881–897

```
883 Объявляет — UObject* ObjectToSerialize = nullptr;
884 Записывает в ArchetypeScope значение nullptr
886 Если (const UObject* Archetype = FindArchetype(Object))
888   Записывает в ObjectToSerialize значение const_cast<UObject*>(Archetype)
889   Записывает в ArchetypeScope значение Archetype
891 Вызывает checkf(ObjectToSerialize, TEXT("Serializing an instance %s without matching archetype"), *GetPathNameSafe(Object))
893 Записывает в InstanceScope значение Object
894 Вызывает ObjectToSerialize->Serialize(*this)
895 Записывает в InstanceScope значение nullptr
896 Записывает в ArchetypeScope значение nullptr
```

<a id="sym-1246863"></a>

## UE::RemoteObject::Serialization::FArchetypeDeltaWriter::WriteObjectReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 901 · function

```
void UE::RemoteObject::Serialization::FArchetypeDeltaWriter::WriteObjectReference(const FRemoteObjectReferenceInfo & RefInfo)
```

AST · строки 901–920

```
903 Объявляет — using namespace UE::CoreUObject::Private;
905 Объявляет — FRemoteObjectReferenceInfo ReplacementInfo(RefInfo);
907 Если (InstanceScope && ArchetypeScope)
912   Если (RefInfo.Object == ArchetypeScope)
914     Записывает в ReplacementInfo.Object значение InstanceScope
915     Записывает в ReplacementInfo.Id значение FRemoteObjectId(InstanceScope)
919 Вызывает FArchiveRemoteObjectWriter::WriteObjectReference(ReplacementInfo)
```

<a id="sym-1246864"></a>

## UE::RemoteObject::Serialization::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 924 · function

```
FArchive & UE::RemoteObject::Serialization::operator <<(FArchive & Ar,FRemoteObjectHeader & Header)
```

Границы Ctags · строки 924–935

```
926 Операция — Ar << Header.Name
927 Операция — Ar << Header.RemoteId
928 Операция — Ar << Header.Class
929 Операция — Ar << Header.Outer
930 Операция — Ar << Header.Archetype
931 Операция — Ar << Header.InternalFlags
932 Операция — Ar << Header.StartOffset
934 Возвращает Ar
```

<a id="sym-1246865"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::ResolvePathNames

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 944 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::ResolvePathNames(const FRemoteObjectData & InObjectData,TArray<UObject * > & OutResolvedObjects)
```

AST · строки 944–952

```
946 Вызывает OutResolvedObjects.Reset(InObjectData.PathNames.Num())
947 Перебор — for (const FPackedRemoteObjectPathName& PathName : InObjectData.PathNames)
949   Объявляет — UObject* Object = PathName.Resolve(InObjectData.Tables);
950   Вызывает OutResolvedObjects.Add(Object)
```

<a id="sym-1246866"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::ReadObjectReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 954 · function

```
ERemoteReferenceType UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::ReadObjectReference(FObjectPtr & Value)
```

AST · строки 954–1014

```
956 Объявляет — using namespace UE::RemoteObject::Private;
957 Объявляет — using namespace UE::RemoteObject::Handle;
959 Объявляет — FObjectPtr NewValue;
960 Объявляет — ERemoteReferenceType Type;
961 Операция — *this << Type
963 Если (Type != ERemoteReferenceType::None)
965   Объявляет — FRemoteObjectId ObjId;
967   Объявляет — FNameIndexType IdIndex;
968   Операция — *this << IdIndex
969   Записывает в ObjId значение RemoteIds[IdIndex]
972   Объявляет — bool bNeedsResolvingWithId = true;
973   Если (Type == ERemoteReferenceType::PathName)
975     Объявляет — FNameIndexType PathNameIndex = TNumericLimits<FNameIndexType>::Max();
976     Операция — *this << PathNameIndex
981     Если (EnumHasAnyFlags(DeserializeFlags, ERemoteObjectSerializationFlags::PreserveRemoteReferences) && Value.GetResidence() != EResidence::Local)
983       Записывает в bNeedsResolvingWithId значение false
985     Иначе
988       Объявляет — UObject* Obj = ResolvedPathNameObjects[PathNameIndex];
989       Если (Obj)
991         Вызывает MarkAsRemoteReference(Obj)
992         Записывает в NewValue значение FObjectPtr(Obj)
993         Записывает в bNeedsResolvingWithId значение false
997   Если (bNeedsResolvingWithId)
1001     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1002       Если (!EnumHasAnyFlags(DeserializeFlags, ERemoteObjectSerializationFlags::PreserveRemoteReferences) || Value.GetResidence() == EResidence::Local)
1004         Объявляет — FObjectHandle Handle = FObjectHandle::FromIdNoResolve(ObjId);
1005         Записывает в NewValue значение FObjectPtr(Handle)
1011 Вызывает SetObjectReference(Value, NewValue)
1013 Возвращает Type
```

<a id="sym-1246867"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::SetObjectReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1018 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::SetObjectReference(FObjectPtr & CurrentValue,FObjectPtr NewValue)
```

Выполняет присваивание CurrentValue из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1018–1021

```
1020 Записывает в CurrentValue значение NewValue
```

<a id="sym-1246868"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::FArchiveRemoteObjectReader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1031 · function

```
UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::FArchiveRemoteObjectReader(FRemoteObjectData & InObjectData,const FUObjectMigrationContext * InMigrationContext,ERemoteObjectSerializationFlags InDeserializeFlags,const TCHAR * ArchiveName=nullptr)
```

AST · строки 1031–1038

```
1032 Инициализирует — : TArchiveRemoteObjectBase<FMemoryReader>(InObjectData, InMigrationContext, ArchiveName ? ArchiveName : TEXT("RemoteObjectReader")) , Names(InObjectData.Tables.Names) , RemoteIds(InObjectData.Tables.RemoteIds) , DeserializeFlags(InDeserializeFlags)
1037 Вызывает ResolvePathNames(InObjectData, ResolvedPathNameObjects)
```

<a id="sym-1246869"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1040 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 1040–1047

```
1042 Объявляет — FObjectPtr Value;
1043 Вызывает ReadObjectReference(Value)
1044 Вызывает check(Value.GetResidence() == EResidence::Local)
1045 Записывает в Obj значение Value.Get()
1046 Возвращает *this
```

<a id="sym-1246870"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1049 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(FName & Name)
```

Границы Ctags · строки 1049–1055

```
1051 Объявляет — FNameIndexType NameIndex = 0;
1052 Операция — *this << NameIndex
1053 Записывает в Name значение Names[NameIndex]
1054 Возвращает *this
```

<a id="sym-1246871"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1057 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1057–1057

```
1057 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-1246872"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1058 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 1058–1062

```
1060 Вызывает ReadObjectReference(Value)
1061 Возвращает *this
```

<a id="sym-1246873"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1064 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1064–1064

```
1064 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-1246874"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1065 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1065–1065

```
1065 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-1246875"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1066 · function

```
FArchive & UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags с фрагментами · строки 1066–1085

```
1068 Объявляет — using namespace UE::RemoteObject::Handle;
1070 Объявляет — FObjectPtr Ptr;
1071 Вызывает ReadObjectReference(Ptr)
1073 Если (Ptr.GetResidence() == EResidence::Local)
1075   Записывает в Value значение Ptr.Get()
1077 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1078   Операция — else { Value = FWeakObjectPtr(Ptr.GetRemoteId()); }
1084 Возвращает *this
```

<a id="sym-1246876"></a>

## UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::SerializeRemoteObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1087 · function

```
void UE::RemoteObject::Serialization::FArchiveRemoteObjectReader::SerializeRemoteObject(UObject * Object)
```

Передаёт управление Object->Serialize с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1087–1090

```
1089 Вызывает Object->Serialize(*this)
```

<a id="sym-1246877"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::FRemoteObjectConstructionOverrides

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1093 · function

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::FRemoteObjectConstructionOverrides(const FRemoteObjectData & ObjectData,const TArray<FRemoteObjectHeader> & InObjectHeaders)
```

AST · строки 1093–1109

```
1095 Объявляет — using namespace UE::RemoteObject::Handle;
1096 Объявляет — using namespace UE::RemoteObject::Private;
1098 Вызывает Overrides.Reserve(InObjectHeaders.Num())
1099 Перебор — for (const FRemoteObjectHeader& Header : InObjectHeaders)
1101   Объявляет — FRemoteObjectConstructionParams& Params = Overrides.Emplace_GetRef();
1102   Записывает в Params.Name значение ObjectData.GetName(Header.Name)
1103   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1104     Записывает в Params.OuterId значение ::GetRemoteObjectId(Header.Outer.GetHandle())
1106   Записывает в Params.RemoteId значение ObjectData.GetRemoteObjectId(Header.RemoteId)
1107   Записывает в Params.SerialNumber значение Header.SerialNumber
```

<a id="sym-1246878"></a>

## UE::RemoteObject::Serialization::ConstructRemoteObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1111 · function

```
UObject * UE::RemoteObject::Serialization::ConstructRemoteObject(const FRemoteObjectData & ObjectData,const FRemoteObjectHeader & Header,ERemoteObjectSerializationFlags DeserializeFlags,const FUObjectMigrationContext * MigrationContext)
```

AST с фрагментами · строки 1111–1224

```
1113 Объявляет — using namespace UE::RemoteObject::Handle;
1114 Объявляет — using namespace UE::RemoteObject::Private;
1116 Объявляет — UClass* Class = CastChecked<UClass>(Header.Class.Get());
1117 Объявляет — UObject* Outer = nullptr;
1118 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1119   Если (Header.Outer.GetResidence() == EResidence::Local)
1121     Записывает в Outer значение Header.Outer.Get()
1123   Иначе
1125     Записывает в Outer значение StaticFindObjectFastInternal(Header.Outer.GetRemoteId())
1126     Вызывает UE_CLOGF(!Outer, LogRemoteSerialization, Fatal, "Failed to resolve an Outer when constructing remote object")
1129 Объявляет — FName Name = ObjectData.GetName(Header.Name);
1130 Объявляет — FRemoteObjectId SerializedObjectId = ObjectData.GetRemoteObjectId(Header.RemoteId);
1133 Объявляет — UObject* Object = StaticFindObjectFast(Class, Outer, Name);
1134 Если (Object)
1136   Если (FRemoteObjectId(Object) != SerializedObjectId)
1138     Вызывает UE_LOGF(LogRemoteSerialization, Warning, "Received remote object %ls with identical pathname (%ls) as a local object %ls. Remote object will be renamed.", *SerializedObjectId.ToString(), *Object->GetPathName(), *FRemoteObjectId(Object).ToString())
1139     Записывает в Name значение FName()
1140     Записывает в Object значение nullptr
1143 Иначе
1145   Записывает в Object значение StaticFindObjectFastInternal(SerializedObjectId)
1146   Если (Object)
1149     Записывает в Name значение Object->GetFName()
1155 Объявляет — const bool bIsRemote = (MigrationContext ? MigrationContext->GetResidence(SerializedObjectId) : GetResidence(Object)) == EResidence::Remote;
1159 Объявляет — const bool bSkipConstruction = IsValid(Object) && (!bIsRemote || EnumHasAnyFlags(DeserializeFlags, ERemoteObjectSerializationFlags::UseExistingObjects));
1160 Если (!bSkipConstruction)
1162   Объявляет — FStaticConstructObjectParameters Params(Class);
1163   Записывает в Params.Outer значение Outer
1164   Записывает в Params.Name значение Name
1165   Записывает в Params.SerialNumber значение Header.SerialNumber
1166   Записывает в Params.Template значение Header.Archetype.Get()
1167   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1168     Записывает в Params.RemoteId значение SerializedObjectId
1173   Объявляет — FUnsafeToMigrateScope UnsafeToMigrateScope;
1176   Записывает в Object значение StaticConstructObject_Internal(Params)
1179 Иначе
1179   Если (MigrationContext)
1181     Вызывает UE_CLOGF(MigrationContext->GetObjectMigrationRecvType(SerializedObjectId) == EObjectMigrationRecvType::Borrowed, LogRemoteSerialization, Warning, "Received a borrowed object that was not reconstructed %ls (IsValid: %ls, Residence: %ls, UseExistingObjects: %ls)", *SerializedObjectId.ToString(), IsValid(Object) ? TEXT("yes") : TEXT("no"), EnumToString(MigrationContext->GetResidence(SerializedObjectId)), EnumHasAnyFlags(DeserializeFlags, ERemoteObjectSerializationFlags::UseExistingObjects) ? TEXT("yes") : TEXT("no") )
1189 Если (!Object)
1191   Возвращает nullptr
1194 Вызывает checkf(FRemoteObjectId(Object) == SerializedObjectId, TEXT("Created an object with a different ID:%s than requested:%s"), *FRemoteObjectId(Object).ToString(), *SerializedObjectId.ToString())
1196 Если (UE::RemoteObject::Handle::FRemoteObjectStub* Stub = UE::RemoteObject::Private::FindRemoteObjectStub(SerializedObjectId))
1199   Записывает в Stub->MigratedData значение nullptr
1201 Вызывает SetResidence(Object, EResidence::Local, FRemoteServerId::GetLocalServerId())
1206 Объявляет — EInternalObjectFlags InternalFlags = (EInternalObjectFlags)Header.InternalFlags;
1208 Если (!(InternalFlags & EInternalObjectFlags::Garbage))
1210   Вызывает Object->ClearGarbage()
1212 Иначе
1214   Вызывает Object->MarkAsGarbage()
1215   Обновляет InternalFlags операцией &= с ~EInternalObjectFlags::Garbage
1218 Если (InternalFlags != EInternalObjectFlags::None)
1220   Вызывает Object->SetInternalFlags(InternalFlags)
1223 Возвращает Object
```

<a id="sym-1246879"></a>

## UE::RemoteObject::Serialization::SortRemoteObjectHeadersByOuter

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1226 · function

```
FORCENOINLINE void UE::RemoteObject::Serialization::SortRemoteObjectHeadersByOuter(FArchiveRemoteObjectWriter & Ar,TArray<FRemoteObjectHeader> & ObjectHeaders)
```

AST · строки 1226–1291

```
1228 Объявляет — using namespace UE::CoreUObject::Private;
1230 Объявляет — struct FOuterSortPredicate { TMap<UObject*, int32> OuterLevelMap; bool operator()(const FRemoteObjectHeader& A, const FRemoteObjectHeader& B) const { int32 OuterALevel = OuterLevelMap.FindChecked(NoResolveObjectHandleNoRead(A.Outer.GetHandle())); int32 OuterBLevel = OuterLevelMap.FindChecked(NoResolveObjectHandleNoRead(B.Outer.GetHandle())); return OuterALevel > OuterBLevel; } } Predicate;
1253 Перебор — for (FRemoteObjectHeader& Header : ObjectHeaders)
1255   Объявляет — int32 CurrentObjectOuterLevel = 0;
1256   Цикл — for (UObject* Outer = NoResolveObjectHandleNoRead(Header.Outer.GetHandle()); Outer; Outer = FObjectHandleUtils::GetNonAccessTrackedOuterNoResolve(Outer))
1258     Объявляет — int32& OuterIndex = Predicate.OuterLevelMap.FindOrAdd(Outer, CurrentObjectOuterLevel);
1259     Если (OuterIndex < CurrentObjectOuterLevel)
1261       Записывает в OuterIndex значение CurrentObjectOuterLevel
1263     Операция — CurrentObjectOuterLevel++
1268 Если (Predicate.OuterLevelMap.Num() > 1)
1270   Вызывает ObjectHeaders.Sort<FOuterSortPredicate>(Predicate)
1274 Вызывает checkf(FRemoteObjectId(Ar.GetRootObject()) == Ar.GetRemoteObjectId(ObjectHeaders[0].RemoteId), TEXT("Root object id (%s) does not match the first object header id (%s)."), *FRemoteObjectId(Ar.GetRootObject()).ToString(), *Ar.GetRemoteObjectId(ObjectHeaders[0].RemoteId).ToString())
1277 Ветка препроцессора — #if UE_WITH_REMOTEOBJECT_SERIALIZATION_VERIFICATION && UE_WITH_REMOTE_OBJECT_HANDLE
1279   Цикл — for (int32 HeaderIndex = 0; HeaderIndex < ObjectHeaders.Num(); ++HeaderIndex)
1281     Объявляет — FRemoteObjectHeader& Header = ObjectHeaders[HeaderIndex];
1282     Объявляет — FRemoteObjectId OuterId = Header.Outer.GetRemoteId();
1283     Объявляет — int32 OuterHeaderIndex = ObjectHeaders.IndexOfByPredicate([OuterId, &Ar](const FRemoteObjectHeader& MaybeOuterHeader) { return Ar.GetRemoteObjectId(MaybeOuterHeader.RemoteId) == OuterId; });
1287     Вызывает checkf(OuterHeaderIndex < HeaderIndex, TEXT("Serialized object's[%d] %s Outer[%d] %s is serialized after the object"), HeaderIndex, *Ar.GetRemoteObjectId(Header.RemoteId).ToString(ERemoteIdToStringVerbosity::PathName), OuterHeaderIndex, *OuterId.ToString(ERemoteIdToStringVerbosity::PathName))
```

<a id="sym-1246880"></a>

## UE::RemoteObject::Serialization::SortRemoteObjectHeadersByOuter::FOuterSortPredicate::operator ()

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1234 · function

```
bool UE::RemoteObject::Serialization::SortRemoteObjectHeadersByOuter::FOuterSortPredicate::operator ()(const FRemoteObjectHeader & A,const FRemoteObjectHeader & B) const
```

AST · строки 1234–1239

```
1236 Объявляет — int32 OuterALevel = OuterLevelMap.FindChecked(NoResolveObjectHandleNoRead(A.Outer.GetHandle()));
1237 Объявляет — int32 OuterBLevel = OuterLevelMap.FindChecked(NoResolveObjectHandleNoRead(B.Outer.GetHandle()));
1238 Возвращает OuterALevel > OuterBLevel
```

<a id="sym-1246881"></a>

## UE::RemoteObject::Serialization::SortRemoteObjectHeadersByOuter::__anonfac97d330102

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1284 · function

```
UE::RemoteObject::Serialization::SortRemoteObjectHeadersByOuter::__anonfac97d330102(const FRemoteObjectHeader& MaybeOuterHeader)
```

Лямбда AST · строки 1284–1286

```
1283 Захват лямбды — [OuterId, &Ar]
1285 Возвращает Ar.GetRemoteObjectId(MaybeOuterHeader.RemoteId) == OuterId
```

<a id="sym-1246882"></a>

## UE::RemoteObject::Serialization::SerializeObjectDataInternal

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1293 · function

```
void UE::RemoteObject::Serialization::SerializeObjectDataInternal(FArchiveRemoteObjectWriter & Ar,UObject * RequestedObject,FRemoteObjectId RequestedObjectId,TSet<UObject * > & OutObjects,ERemoteObjectSerializationFlags SerializationFlags)
```

AST · строки 1293–1375

```
1295 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializeRemoteObjectDataInternal)
1297 Объявляет — using namespace UE::RemoteObject::Handle;
1299 Объявляет — TArray<FRemoteObjectHeader> ObjectHeaders;
1300 Объявляет — int32 Version = 0;
1301 Объявляет — int64 HeaderOffset = 0;
1303 Объявляет — int64 OffsetOfHeaderOffset = 0;
1305 Объявляет — FRemoteObjectWriterScope Scope(Ar, TEXT("Header"));
1306 Операция — Ar << Version
1307 Операция — Ar << RequestedObjectId
1308 Записывает в OffsetOfHeaderOffset значение Ar.Tell()
1309 Операция — Ar << HeaderOffset
1312 Объявляет — int32 SerializedObjectIndex = 0;
1313 Объявляет — bool bSerializedRequestedObject = false;
1315 Объявляет — TSet<UObject*> ProcessedObjects;
1316 Тело цикла — do
1318   Цикл — for (; SerializedObjectIndex < Ar.GetObjectsToSerialize().Num(); ++SerializedObjectIndex)
1320     Объявляет — UObject* ObjectToSerialize = Ar.GetObjectsToSerialize()[SerializedObjectIndex];
1321     Если (!ProcessedObjects.Contains(ObjectToSerialize))
1323       Вызывает ProcessedObjects.Add(ObjectToSerialize)
1325       Объявляет — FRemoteObjectWriterScope Scope(Ar, ObjectToSerialize);
1326       Объявляет — FRemoteObjectHeader Header;
1327       Если (Ar.PopulateObjectHeader(ObjectToSerialize, Header))
1329         Объявляет — FRemoteObjectHeader& SerializedHeader = ObjectHeaders.Emplace_GetRef(Header);
1330         Вызывает OutObjects.Add(ObjectToSerialize)
1332         Записывает в SerializedHeader.StartOffset значение Ar.Tell()
1334         Вызывает Ar.SerializeRemoteObject(ObjectToSerialize, SerializedHeader)
1336       Иначе
1338         Вызывает UE_LOGF(LogRemoteSerialization, Warning, "Unable to serialize object (asset: %ls) %ls", FRemoteObjectId(ObjectToSerialize).IsAsset() ? TEXT("yes") : TEXT("no"), *ObjectToSerialize->GetPathName())
1345   Записывает в bSerializedRequestedObject значение OutObjects.Contains(RequestedObject)
1346   Если (!bSerializedRequestedObject)
1348     Вызывает checkf(!ProcessedObjects.Contains(RequestedObject), TEXT("%s couldn't be serialized"), *RequestedObject->GetPathName())
1352     Вызывает Ar.GetObjectsToSerialize().Add(RequestedObject)
1316 Условие продолжения — (!bSerializedRequestedObject)
1356 Записывает в HeaderOffset значение Ar.Tell()
1357 Вызывает Ar.Seek(OffsetOfHeaderOffset)
1358 Операция — Ar << HeaderOffset
1359 Вызывает Ar.Seek(HeaderOffset)
1363 Если (OutObjects.Num() > 1 && !EnumHasAnyFlags(SerializationFlags, ERemoteObjectSerializationFlags::Resetting))
1365   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializeRemoteObjectDataSortHeaders)
1366   Вызывает SortRemoteObjectHeadersByOuter(Ar, ObjectHeaders)
1369 Вызывает Ar.CreatePackedObjectHeaders(ObjectHeaders)
1372 Объявляет — FRemoteObjectWriterScope Scope(Ar, TEXT("ObjectHeaders"));
1373 Операция — Ar << ObjectHeaders
```

<a id="sym-1246883"></a>

## UE::RemoteObject::Serialization::SerializeObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1377 · function

```
FRemoteObjectData UE::RemoteObject::Serialization::SerializeObjectData(UObject * InObject,TSet<UObject * > & OutObjects,TSet<UObject * > & OutReferencedObjects,const FUObjectMigrationContext * MigrationContext,ERemoteObjectSerializationFlags InFlags)
```

AST · строки 1377–1419

```
1379 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SerializeRemoteObjectData)
1381 Объявляет — UObject* Object = InObject;
1382 Если (GRemoteObjectsMigrateFullHierarchy && !EnumHasAnyFlags(InFlags, ERemoteObjectSerializationFlags::SkipCanonicalRootSearch))
1384   Записывает в Object значение FindCanonicalRootObjectForSerialization(Object)
1387 Объявляет — FRemoteObjectData ObjectData;
1388 Записывает в ObjectData.MigrationId значение UE::RemoteObject::Serialization::Private::GetNextMigrationId()
1389 Объявляет — FRemoteObjectId RequestedObjectId(InObject);
1392 Объявляет — FArchiveRemoteObjectWriter Ar(Object, ObjectData, MigrationContext, nullptr, &OutReferencedObjects);
1393 Вызывает Ar.SetMigratingRemoteObjects(true)
1395 Объявляет — EGetObjectsFlags GetObjectsFlags = EGetObjectsFlags::IncludeNestedObjects;
1396 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1397   Если (MigrationContext && MigrationContext->RemoteServerId.IsDatabase())
1399     Обновляет GetObjectsFlags операцией |= с EGetObjectsFlags::EvenIfUnreachable
1402 Вызывает GetObjectsWithOuter(Ar.GetRootObject(), Ar.GetObjectsToSerialize(), GetObjectsFlags)
1404 Вызывает SerializeObjectDataInternal(Ar, InObject, RequestedObjectId, OutObjects, InFlags)
1406 Вызывает checkf(ObjectData.SerializedObjectHeaders.Num(), TEXT("Serialized object data for object %s is empty"), *RequestedObjectId.ToString())
1408 Ветка препроцессора — #if UE_WITH_REMOTEOBJECT_SERIALIZATION_VERIFICATION
1410   Объявляет — TArray<UObject*> AllSubobjects;
1411   Вызывает GetObjectsWithOuter(InObject, AllSubobjects)
1412   Вызывает AllSubobjects.RemoveAll([OutObjects](UObject* SubObj) { return OutObjects.Contains(SubObj); })
1414   Объявляет — auto WrappedGetNameSafe = [](const UObject* O) { return FString::Printf(TEXT("%s (%s)"), *GetNameSafe(O), *(FObjectPtr{ const_cast<UObject*>(O) }.GetRemoteId().ToString())); };
1415   Вызывает UE_CLOGF(!AllSubobjects.IsEmpty(), LogRemoteSerialization, Warning, "SerializeObjectData for %ls did not serialize all of its SubObjects. Missed:\n  %ls", *GetNameSafe(InObject), *FString::JoinBy(AllSubobjects, TEXT(", "), WrappedGetNameSafe))
1418 Возвращает MoveTemp(ObjectData)
```

<a id="sym-1246884"></a>

## UE::RemoteObject::Serialization::SerializeObjectData::__anonfac97d330202

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1412 · function

```
UE::RemoteObject::Serialization::SerializeObjectData::__anonfac97d330202(UObject* SubObj)
```

Лямбда AST · строки 1412–1412

```
1412 Захват лямбды — [OutObjects]
1412 Возвращает OutObjects.Contains(SubObj)
```

<a id="sym-1246885"></a>

## UE::RemoteObject::Serialization::SerializeObjectData::__anonfac97d330302

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1414 · function

```
UE::RemoteObject::Serialization::SerializeObjectData::__anonfac97d330302(const UObject* O)
```

Лямбда AST · строки 1414–1414

```
1414 Захват лямбды — []
1414 Возвращает FString::Printf(TEXT("%s (%s)"), *GetNameSafe(O), *(FObjectPtr{ const_cast<UObject*>(O) }.GetRemoteId().ToString()))
```

<a id="sym-1246886"></a>

## UE::RemoteObject::Serialization::DeserializeObjectDataInternal

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1421 · prototype

```
int32 UE::RemoteObject::Serialization::DeserializeObjectDataInternal(FArchiveRemoteObjectReader & Ar,FRemoteObjectData & ObjectData,const FUObjectMigrationContext * MigrationContext,TArray<FRemoteObjectId> & OutObjectRemoteIds,TArray<UObject * > & OutObjects,ERemoteObjectSerializationFlags DeserializeFlags)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246888)

<a id="sym-1246887"></a>

## UE::RemoteObject::Serialization::ResetRemoteObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1428 · function

```
void UE::RemoteObject::Serialization::ResetRemoteObjects(const TArray<UObject * > & ObjectHierarchy)
```

AST с фрагментами · строки 1428–1461

```
1430 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ResetRemoteObjects)
1432 Перебор — for (UObject* ObjectToReset : ObjectHierarchy)
1437   Объявляет — FRemoteObjectData ArchetypeDelta;
1439   Объявляет — FRemoteObjectId RequestedObjectId(ObjectToReset);
1440   Объявляет — FArchetypeDeltaWriter Ar(ObjectToReset, ArchetypeDelta);
1444   Объявляет — TSet<UObject*> SerializedObjects;
1445   Вызывает SerializeObjectDataInternal(Ar, ObjectToReset, RequestedObjectId, SerializedObjects, ERemoteObjectSerializationFlags::Resetting | ERemoteObjectSerializationFlags::SkipCanonicalRootSearch)
1450   Объявляет — TArray<UObject*> DeserializedObjects;
1451   Объявляет — TArray<FRemoteObjectId> DeserializedIds;
1455   Объявляет — ERemoteObjectSerializationFlags DeserializationFlags = ERemoteObjectSerializationFlags::PreserveRemoteReferences | ERemoteObjectSerializationFlags::UseExistingObjects | ERemoteObjectSerializationFlags::Resetting;
1456   Объявляет — FArchiveRemoteObjectReader Ar(ArchetypeDelta, /*MigrationContext*/ nullptr, DeserializationFlags, TEXT("RemoteArchetypeDeltaReader"));
1457   Вызывает DeserializeObjectDataInternal(Ar, ArchetypeDelta, /*MigrationContext*/ nullptr, DeserializedIds, DeserializedObjects, DeserializationFlags)
1458   Вызывает check(DeserializedObjects.Num() == 1 && DeserializedObjects[0] ==ObjectToReset)
```

<a id="sym-1246888"></a>

## UE::RemoteObject::Serialization::DeserializeObjectDataInternal

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1463 · function

```
int32 UE::RemoteObject::Serialization::DeserializeObjectDataInternal(FArchiveRemoteObjectReader & Ar,FRemoteObjectData & ObjectData,const FUObjectMigrationContext * MigrationContext,TArray<FRemoteObjectId> & OutObjectRemoteIds,TArray<UObject * > & OutObjects,ERemoteObjectSerializationFlags DeserializeFlags)
```

AST · строки 1463–1630

```
1470 Объявляет — using namespace UE::RemoteObject::Handle;
1471 Объявляет — using namespace UE::RemoteObject::Private;
1472 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeserializeObjectData)
1474 Объявляет — int32 Version = 0;
1475 Объявляет — FRemoteObjectId RequestedObjectId;
1476 Объявляет — int64 HeaderOffset = 0;
1477 Объявляет — TArray<FRemoteObjectHeader> ObjectHeaders;
1478 Объявляет — TArray<UObject*> ResolvedPathNameObjects;
1479 Объявляет — int32 RequestedObjectIndex = -1;
1480 Объявляет — const bool bResetting = EnumHasAnyFlags(DeserializeFlags, ERemoteObjectSerializationFlags::Resetting);
1485 Вызывает Ar.SetMigratingRemoteObjects(!bResetting)
1488 Объявляет — FRemoteObjectReaderScope Scope(Ar, TEXT("Header"));
1489 Операция — Ar << Version
1490 Операция — Ar << RequestedObjectId
1491 Операция — Ar << HeaderOffset
1494 Объявляет — const int64 ObjectDataOffset = Ar.Tell();
1496 Вызывает Ar.Seek(HeaderOffset)
1498 Объявляет — FRemoteObjectReaderScope Scope(Ar, TEXT("ObjectHeaders"));
1499 Операция — Ar << ObjectHeaders
1501 Вызывает Ar.Seek(ObjectDataOffset)
1503 Если (ObjectHeaders.Num())
1505   Объявляет — const FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
1508   Перебор — for (FRemoteObjectHeader& ObjectHeader : ObjectHeaders)
1510     Объявляет — FRemoteObjectId SerializedObjectId = ObjectData.GetRemoteObjectId(ObjectHeader.RemoteId);
1511     Если (FRemoteObjectStub* Stub = FindRemoteObjectStub(SerializedObjectId))
1513       Записывает в ObjectHeader.SerialNumber значение Stub->SerialNumber
1514       Если (!Stub->Name.IsNone())
1517         Записывает в ObjectHeader.Name значение ObjectData.Tables.AddUniqueName(Stub->Name)
1522   Объявляет — const bool bReturningBorrowedObject = GResetBorrowedObjects && (MigrationContext && MigrationContext->IsOwned(ObjectData.GetRootSerializedObjectId()));
1523   Если (bReturningBorrowedObject)
1527     Обновляет DeserializeFlags операцией |= с ERemoteObjectSerializationFlags::UseExistingObjects
1532   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ConstructRemoteObjects)
1534   Объявляет — FRemoteObjectConstructionOverrides ConstructionOverrides(ObjectData, ObjectHeaders);
1535   Объявляет — FRemoteObjectConstructionOverridesScope OverridesScope(&ConstructionOverrides);
1537   Вызывает OutObjectRemoteIds.Reserve(ObjectHeaders.Num())
1538   Вызывает OutObjects.Reserve(ObjectHeaders.Num())
1539   Перебор — for (FRemoteObjectHeader& ObjectHeader : ObjectHeaders)
1541     Объявляет — FRemoteObjectId SerializedObjectId = ObjectData.GetRemoteObjectId(ObjectHeader.RemoteId);
1542     Вызывает OutObjectRemoteIds.Add(SerializedObjectId)
1543     Вызывает OutObjects.Add(ConstructRemoteObject(ObjectData, ObjectHeader, DeserializeFlags, MigrationContext))
1546   Вызывает checkf(OutObjectRemoteIds.Num() == ObjectData.SerializedObjectHeaders.Num(), TEXT("The number of constructed object ids (%d) does not match the number of serialized object headers (%d)"), OutObjectRemoteIds.Num(), ObjectData.SerializedObjectHeaders.Num())
1547   Ветка препроцессора — #if UE_WITH_REMOTEOBJECT_SERIALIZATION_VERIFICATION
1548     Цикл — for (int32 ObjectIndex = 0; ObjectIndex < OutObjectRemoteIds.Num(); ++ObjectIndex)
1550       Объявляет — FRemoteObjectId ConstructedObjectId = OutObjectRemoteIds[ObjectIndex];
1551       Объявляет — FRemoteObjectId SerializedObjectId = ObjectData.GetSerializedObjectId(ObjectIndex);
1552       Вызывает checkf(ConstructedObjectId == SerializedObjectId, TEXT("Constructed object id[%d] (%s) does not match the serialized object id (%s)"), ObjectIndex, *ConstructedObjectId.ToString(), *SerializedObjectId.ToString())
1554     Цикл — for (FSerializedRemoteObjectIterator It(ObjectData); It; ++It)
1556       Объявляет — UObject* SerializedObject = OutObjects[It.GetIndex()];
1557       Объявляет — UClass* HeaderClass = It.GetClass();
1558       Вызывает checkf(SerializedObject->GetClass() == HeaderClass, TEXT("Constructed object's [%d] (%s) class does not match the serialized object header class (%s)"), It.GetIndex(), *SerializedObject->GetFullName(), *HeaderClass->GetPathName())
1563   Объявляет — UObject* RootObject = OutObjects.Num() ? OutObjects[0] : nullptr;
1564   Если (!ensureMsgf(RootObject, TEXT("%hs had objects to construct but could not reconstruct them"), __func__))
1566     Возвращает RequestedObjectIndex
1571   Если (!bResetting && RootObject)
1573     Объявляет — TArray<UObject*> CreatedObjects;
1574     Вызывает CreatedObjects.Reserve(OutObjects.Num())
1575     Вызывает CreatedObjects.Add(RootObject)
1576     Вызывает GetObjectsWithOuter(RootObject, CreatedObjects)
1579     Перебор — for (UObject* Object : CreatedObjects)
1581       Объявляет — FRemoteObjectId ObjectId(Object);
1583       Если (FRemoteObjectStub* Stub = FindOrAddRemoteObjectStub(ObjectId, LocalServerId))
1587         Если (MigrationContext && !MigrationContext->TryGetOwningServerId(ObjectId).IsValid())
1589           Записывает в Stub->OwningServerId значение MigrationContext->TryGetOwningServerId(OutObjectRemoteIds[0])
1594     Ветка препроцессора — #if UE_WITH_REMOTEOBJECT_SERIALIZATION_VERIFICATION
1595       Перебор — for (UObject* DeserializedObject : OutObjects)
1597         Вызывает checkf(!DeserializedObject || CreatedObjects.Contains(DeserializedObject), TEXT("Deserialized an object (%s) that's outside of the root object hierarchy"), *GetPathNameSafe(DeserializedObject))
1601     Если (bReturningBorrowedObject)
1603       Вызывает checkf(RootObject == OutObjects[0], TEXT("Wrong RootObject: %s, expected: %s"), *GetPathNameSafe(RootObject), *GetPathNameSafe(OutObjects[0]))
1604       Вызывает ResetRemoteObjects(CreatedObjects)
1610   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeserializeIntoCreatedObjects)
1612   Вызывает Ar.SetRootObject(OutObjects.Num() ? OutObjects[0] : nullptr)
1613   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < OutObjects.Num(); ++ObjectIndex)
1615     Если (UObject* Object = OutObjects[ObjectIndex])
1617       Объявляет — FRemoteObjectReaderScope Scope(Ar, Object);
1618       Вызывает Ar.Seek(ObjectHeaders[ObjectIndex].StartOffset)
1619       Вызывает Ar.SerializeRemoteObject(Object)
1620       Если (RequestedObjectIndex == -1 && RequestedObjectId == FRemoteObjectId(Object))
1622         Записывает в RequestedObjectIndex значение ObjectIndex
1628 Вызывает checkf(RequestedObjectIndex >= 0, TEXT("Received remote object data but the requested object (%s) was not deserialized"), *RequestedObjectId.ToString())
1629 Возвращает RequestedObjectIndex
```

<a id="sym-1246889"></a>

## UE::RemoteObject::Serialization::DeserializeObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1632 · function

```
int32 UE::RemoteObject::Serialization::DeserializeObjectData(FRemoteObjectData & ObjectData,const FUObjectMigrationContext * MigrationContext,TArray<FRemoteObjectId> & OutObjectRemoteIds,TArray<UObject * > & OutObjects,ERemoteObjectSerializationFlags DeserializeFlags)
```

AST · строки 1632–1642

```
1638 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DeserializeRemoteObjectData)
1640 Объявляет — FArchiveRemoteObjectReader Ar(ObjectData, MigrationContext, DeserializeFlags);
1641 Возвращает DeserializeObjectDataInternal(Ar, ObjectData, MigrationContext, OutObjectRemoteIds, OutObjects, DeserializeFlags)
```

<a id="sym-1246890"></a>

## UE::RemoteObject::Serialization::FindCanonicalRootObjectForSerialization

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1644 · function

```
UObject * UE::RemoteObject::Serialization::FindCanonicalRootObjectForSerialization(UObject * Object)
```

AST · строки 1644–1670

```
1647 Объявляет — UObject* Cursor = Object;
1651 Объявляет — UObject* Result = Object;
1653 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1658   Цикл с условием — while (Cursor)
1660     Если (Cursor->IsMigrationRoot())
1662       Записывает в Result значение Cursor
1665     Записывает в Cursor значение Cursor->GetOuter()
1669 Возвращает Result
```

<a id="sym-1246891"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::FRemoteObjectReferenceWriter

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1682 · function

```
UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::FRemoteObjectReferenceWriter(TArray<uint8> & InBytes)
```

AST · строки 1682–1685

```
1683 Инициализирует — : FMemoryWriter(InBytes)
1684 Пустое тело функции.
```

<a id="sym-1246892"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1687 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 1687–1692

```
1689 Объявляет — FRemoteObjectReference RemoteReference { FObjectPtr(Obj) };
1690 Вызывает RemoteReference.Serialize(*this)
1691 Возвращает *this
```

<a id="sym-1246893"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1694 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 1694–1699

```
1696 Объявляет — FRemoteObjectReference RemoteReference(Value);
1697 Вызывает RemoteReference.Serialize(*this)
1698 Возвращает *this
```

<a id="sym-1246894"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1701 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 1701–1706

```
1703 Объявляет — FRemoteObjectReference RemoteReference(Value);
1704 Вызывает RemoteReference.Serialize(*this)
1705 Возвращает *this
```

<a id="sym-1246895"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1708 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1708–1708

```
1708 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-1246896"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1709 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1709–1709

```
1709 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-1246897"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1710 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceWriter::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1710–1710

```
1710 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-1246898"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::FRemoteObjectReferenceReader

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1716 · function

```
UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::FRemoteObjectReferenceReader(TArray<uint8> & InBytes)
```

AST · строки 1716–1719

```
1717 Инициализирует — : FMemoryReader(InBytes)
1718 Пустое тело функции.
```

<a id="sym-1246899"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1721 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 1721–1727

```
1723 Объявляет — FRemoteObjectReference RemoteReference;
1724 Вызывает RemoteReference.Serialize(*this)
1725 Записывает в Obj значение RemoteReference.Resolve()
1726 Возвращает *this
```

<a id="sym-1246900"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1729 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 1729–1735

```
1731 Объявляет — FRemoteObjectReference RemoteReference;
1732 Вызывает RemoteReference.Serialize(*this)
1733 Записывает в Value значение RemoteReference.ToObjectPtr()
1734 Возвращает *this
```

<a id="sym-1246901"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1737 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 1737–1743

```
1739 Объявляет — FRemoteObjectReference RemoteReference;
1740 Вызывает RemoteReference.Serialize(*this)
1741 Записывает в Value значение RemoteReference.ToWeakPtr()
1742 Возвращает *this
```

<a id="sym-1246902"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1745 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1745–1745

```
1745 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-1246903"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1746 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1746–1746

```
1746 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-1246904"></a>

## UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1747 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FRemoteObjectReferenceReader::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1747–1747

```
1747 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-1246905"></a>

## UE::RemoteObject::Serialization::Network::EnqueueRPC

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1750 · function

```
void UE::RemoteObject::Serialization::Network::EnqueueRPC(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parameters)
```

AST · строки 1750–1778

```
1753 Объявляет — TArray<uint8> SerializedParams;
1755 Объявляет — FRemoteObjectReferenceWriter RemoteObjectReferenceWriter(SerializedParams);
1756 Объявляет — FStructuredArchiveFromArchive StructuredRemoteObjectReferenceArchive(RemoteObjectReferenceWriter);
1758 Цикл — for (TFieldIterator<FProperty> PropertyIt(Function); PropertyIt && PropertyIt->HasAnyPropertyFlags(CPF_Parm); ++PropertyIt)
1760   Объявляет — uint8* Param = PropertyIt->ContainerPtrToValuePtr<uint8>(Parameters);
1761   Вызывает PropertyIt->SerializeItem(StructuredRemoteObjectReferenceArchive.GetSlot(), Param)
1766 Объявляет — FBorrowedRpcAnnotations AnnotationInstance = RemoteObjects_QueuedRPCs.GetAndRemoveAnnotation(RootObject);
1767 Объявляет — FBorrowedRpcAnnotations::FBorrowedSerializedRPC& BorrowedRPC = AnnotationInstance.SerializedRPCs.Emplace_GetRef();
1770 Записывает в BorrowedRPC.SubObject значение SubObject
1771 Записывает в BorrowedRPC.FunctionName значение Function->GetFName()
1772 Записывает в BorrowedRPC.Params значение MoveTemp(SerializedParams)
1775 Вызывает RemoteObjects_QueuedRPCs.AddAnnotation(RootObject, MoveTemp(AnnotationInstance))
1777 Вызывает UE_LOGF(LogRemoteSerialization, Verbose, "Enqueing RPC %ls on root object %ls and sub-object %ls", *Function->GetName(), *GetNameSafe(RootObject), *GetNameSafe(SubObject))
```

<a id="sym-1246906"></a>

## UE::RemoteObject::Serialization::Network::SerializeRPCQueue

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1780 · function

```
void UE::RemoteObject::Serialization::Network::SerializeRPCQueue(UObject * RootObject,FArchive & Ar)
```

AST · строки 1780–1791

```
1783 Объявляет — FBorrowedRpcAnnotations AnnotationInstance = RemoteObjects_QueuedRPCs.GetAndRemoveAnnotation(RootObject);
1784 Вызывает AnnotationInstance.Serialize(Ar)
1787 Если (Ar.IsLoading() && !AnnotationInstance.IsDefault())
1789   Вызывает RemoteObjects_QueuedRPCs.AddAnnotation(RootObject, MoveTemp(AnnotationInstance))
```

<a id="sym-1246907"></a>

## UE::RemoteObject::Serialization::Network::ProcessRPC

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1793 · function

```
void UE::RemoteObject::Serialization::Network::ProcessRPC(UObject * TargetObject,FBorrowedRpcAnnotations::FBorrowedSerializedRPC & RPC)
```

AST · строки 1793–1829

```
1795 Объявляет — UFunction* Function = TargetObject->FindFunction(RPC.FunctionName);
1796 Если (!Function)
1798   Вызывает UE_LOGF(LogRemoteSerialization, Warning, "Cannot find function %ls on object %ls", *RPC.FunctionName.ToString(), *TargetObject->GetName())
1799   Завершает вызов без значения
1802 Объявляет — uint8* Params = static_cast<uint8*>(FMemory_Alloca(Function->ParmsSize));
1803 Вызывает FMemory::Memzero(Params, Function->ParmsSize)
1805 Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
1807   Вызывает It->InitializeValue_InContainer(Params)
1811 Объявляет — FRemoteObjectReferenceReader RemoteObjectReferenceReader(RPC.Params);
1812 Объявляет — FStructuredArchiveFromArchive StructuredRemoteObjectReferenceArchive(RemoteObjectReferenceReader);
1814 Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
1816   Объявляет — uint8* PropertyMemory = It->ContainerPtrToValuePtr<uint8>(Params);
1817   Вызывает It->SerializeItem(StructuredRemoteObjectReferenceArchive.GetSlot(), PropertyMemory)
1821 Вызывает UE_LOGF(LogRemoteSerialization, Verbose, "Processing queued RPC %ls on %ls", *Function->GetName(), *TargetObject->GetName())
1822 Вызывает ensureMsgf(UE::RemoteObject::Handle::IsOwned(TargetObject), TEXT("%hs: %s is Not Owned so we cannot process the RPC!"), __FUNCTION__, *GetNameSafe(TargetObject))
1823 Вызывает TargetObject->ProcessEvent(Function, Params)
1825 Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
1827   Вызывает It->DestroyValue_InContainer(Params)
```

<a id="sym-1246908"></a>

## UE::RemoteObject::Serialization::Network::ProcessRPCQueue

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.cpp, строка 1831 · function

```
void UE::RemoteObject::Serialization::Network::ProcessRPCQueue(UObject * RootObject)
```

AST · строки 1831–1848

```
1833 Объявляет — FBorrowedRpcAnnotations AnnotationInstance = RemoteObjects_QueuedRPCs.GetAndRemoveAnnotation(RootObject);
1835 Перебор — for (FBorrowedRpcAnnotations::FBorrowedSerializedRPC& RPC : AnnotationInstance.SerializedRPCs)
1837   Объявляет — UObject* SubObject = RPC.SubObject.Get();
1838   Объявляет — UObject* TargetObject = SubObject ? SubObject : RootObject;
1840   Если (!TargetObject)
1842     Вызывает UE_LOGF(LogRemoteSerialization, Error, "Cannot find the target object for function %ls on root object %ls", *RPC.FunctionName.ToString(), *GetNameSafe(RootObject))
1843     Переходит к следующей итерации — continue;
1846   Вызывает ProcessRPC(TargetObject, RPC)
```

<a id="sym-1246909"></a>

## UE::RemoteObject::Serialization::ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 23 · prototype

```
UE::RemoteObject::Serialization::ENUM_CLASS_FLAGS(ERemoteObjectSerializationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1246910"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::FRemoteObjectConstructionOverrides

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 64 · prototype

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::FRemoteObjectConstructionOverrides()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1246911"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::FRemoteObjectConstructionOverrides

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 65 · prototype

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::FRemoteObjectConstructionOverrides(const FRemoteObjectData & ObjectData,const TArray<FRemoteObjectHeader> & InObjectHeaders)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246877)

<a id="sym-1246912"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::Find

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 70 · prototype

```
const FRemoteObjectConstructionParams * UE::RemoteObject::Serialization::FRemoteObjectConstructionOverrides::Find(FName InName,UObject * InOuter) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246822)

Комментарий исходника

```
Finds object construction overrides for an object that will be constricted with the specified Name and Outer
```

<a id="sym-1246913"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::FRemoteObjectConstructionOverridesStack

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 85 · prototype

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::FRemoteObjectConstructionOverridesStack()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1246914"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::~FRemoteObjectConstructionOverridesStack

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 86 · prototype

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::~FRemoteObjectConstructionOverridesStack()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246824)

<a id="sym-1246915"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Get

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 88 · prototype

```
FRemoteObjectConstructionOverridesStack & UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Get()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246823)

<a id="sym-1246916"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Push

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 90 · function

```
void UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Push(const FRemoteObjectConstructionOverrides & InOverrides)
```

Передаёт управление Stack.Push с аргументами &InOverrides. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Stack.Push(&InOverrides)
```

<a id="sym-1246917"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Pop

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 94 · function

```
void UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Pop()
```

Передаёт управление Stack.Pop с аргументами EAllowShrinking::No. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает Stack.Pop(EAllowShrinking::No)
```

<a id="sym-1246918"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::IsEmpty

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 98 · function

```
bool UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::IsEmpty() const
```

AST · строки 98–101

```
100 Возвращает !Stack.Num()
```

<a id="sym-1246919"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Find

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 102 · prototype

```
const FRemoteObjectConstructionParams * UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesStack::Find(FName InName,UObject * InOuter) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246825)

<a id="sym-1246920"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesScope::FRemoteObjectConstructionOverridesScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 114 · function

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesScope::FRemoteObjectConstructionOverridesScope(FRemoteObjectConstructionOverrides * InOverrides)
```

AST · строки 114–122

```
115 Инициализирует — : Stack(FRemoteObjectConstructionOverridesStack::Get()) , Overrides(InOverrides)
118 Если (Overrides)
120   Вызывает Stack.Push(*Overrides)
```

<a id="sym-1246921"></a>

## UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesScope::~FRemoteObjectConstructionOverridesScope

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 123 · function

```
UE::RemoteObject::Serialization::FRemoteObjectConstructionOverridesScope::~FRemoteObjectConstructionOverridesScope()
```

AST · строки 123–129

```
125 Если (Overrides)
127   Вызывает Stack.Pop()
```

<a id="sym-1246922"></a>

## UE::RemoteObject::Serialization::SerializeObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 141 · prototype

```
FRemoteObjectData UE::RemoteObject::Serialization::SerializeObjectData(UObject * InObject,TSet<UObject * > & OutObjects,TSet<UObject * > & OutReferencedObjects,const FUObjectMigrationContext * MigrationContext,ERemoteObjectSerializationFlags InFlags=ERemoteObjectSerializationFlags::None)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246883)

Комментарий исходника

```
Serializes an object and its subobject (or if the object is a default subobject, its parent and the parent's subobjects)
@param InObject Object to be serialized
@param OutObjects All objects that have been serialized (Object and its subobjects and/or parent)
@param OutReferencedObjects Keeps track of all objects that need to be tagged with RemoteReference
@param MigrationContext Contains the meta data of the current migration request
@param InFlags Serialization flags
@return Remote object data representing the serialized objects
```

<a id="sym-1246923"></a>

## UE::RemoteObject::Serialization::DeserializeObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 153 · prototype

```
int32 UE::RemoteObject::Serialization::DeserializeObjectData(FRemoteObjectData & ObjectData,const FUObjectMigrationContext * MigrationContext,TArray<FRemoteObjectId> & OutObjectRemoteIds,TArray<UObject * > & OutReceivedObjects,ERemoteObjectSerializationFlags DeserializeFlags=ERemoteObjectSerializationFlags::None)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246889)

Комментарий исходника

```
Deserializes remote object data
@param ObjectData the data to deserailize 
@param MigrationContext the Context (meta data) of the current migration that's causing the deserialization
@param OutObjectRemoteIds Remote IDs of the deserialized objects
@param OutReceivedObjects All deserialized objects
@param DeserializeFlags Flags modifying the behavior of the deserialization process
@return Index of an object in OutReceivedObjects that was the main object the migration request was triggered for 
(usually 0 but if a migration requests a default subobject then its parent is also migrated and the return value will be > 0)
```

<a id="sym-1246924"></a>

## UE::RemoteObject::Serialization::FindCanonicalRootObjectForSerialization

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 159 · prototype

```
UObject * UE::RemoteObject::Serialization::FindCanonicalRootObjectForSerialization(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246890)

Комментарий исходника

```
Finds the canonical 'root' object that is used for remote object serialization
- we trace up the chain of Outer pointers until we reach the first non default subobject
```

<a id="sym-1246925"></a>

## UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 166 · prototype

```
void UE::RemoteObject::Serialization::Disk::LoadObjectFromDisk(const FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246819)

<a id="sym-1246926"></a>

## UE::RemoteObject::Serialization::Disk::SaveObjectToDisk

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 167 · prototype

```
void UE::RemoteObject::Serialization::Disk::SaveObjectToDisk(const UE::RemoteObject::Transfer::FMigrateSendParams & Params)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246820)

<a id="sym-1246927"></a>

## UE::RemoteObject::Serialization::Network::FBorrowedRpcAnnotations::operator <<

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 190 · function

```
FArchive & UE::RemoteObject::Serialization::Network::FBorrowedRpcAnnotations::operator <<(FArchive & Ar,FBorrowedSerializedRPC & Value)
```

Границы Ctags · строки 190–197

```
192 Операция — Ar << Value.SubObject
193 Операция — Ar << Value.FunctionName
194 Операция — Ar << Value.Params
196 Возвращает Ar
```

<a id="sym-1246928"></a>

## UE::RemoteObject::Serialization::Network::FBorrowedRpcAnnotations::IsDefault

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 204 · function

```
bool UE::RemoteObject::Serialization::Network::FBorrowedRpcAnnotations::IsDefault() const
```

Возвращает результат SerializedRPCs.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает SerializedRPCs.IsEmpty()
```

<a id="sym-1246929"></a>

## UE::RemoteObject::Serialization::Network::FBorrowedRpcAnnotations::Serialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectSerialization.h, строка 209 · function

```
void UE::RemoteObject::Serialization::Network::FBorrowedRpcAnnotations::Serialize(FArchive & Ar)
```

Передаёт управление TArrayPrivateFriend::Serialize с аргументами Ar, SerializedRPCs. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает TArrayPrivateFriend::Serialize(Ar, SerializedRPCs)
```

<a id="sym-1246930"></a>

## FRemoteObjectData::Compare

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 22 · function

```
bool FRemoteObjectData::Compare(const FRemoteObjectData & InOtherData) const
```

AST · строки 22–62

```
24 Если (!Tables.Compare(InOtherData.Tables))
26   Возвращает false
28 Если (PathNames.Num() != InOtherData.PathNames.Num())
30   Возвращает false
32 Цикл — for (int32 Index = 0; Index < PathNames.Num(); ++Index)
34   Если (!PathNames[Index].Compare(InOtherData.PathNames[Index]))
36     Возвращает false
39 Если (SerializedObjectHeaders.Num() != InOtherData.SerializedObjectHeaders.Num())
41   Возвращает false
43 Цикл — for (int32 Index = 0; Index < SerializedObjectHeaders.Num(); ++Index)
45   Если (!SerializedObjectHeaders[Index].Compare(InOtherData.SerializedObjectHeaders[Index]))
47     Возвращает false
50 Если (Bytes.Num() != InOtherData.Bytes.Num())
52   Возвращает false
54 Цикл — for (int32 Index = 0; Index < Bytes.Num(); ++Index)
56   Если (!Bytes[Index].Compare(InOtherData.Bytes[Index]))
58     Возвращает false
61 Возвращает true
```

<a id="sym-1246931"></a>

## UE::RemoteObject::Transfer::DatabaseId

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 68 · prototype

```
const FRemoteServerId UE::RemoteObject::Transfer::DatabaseId(ERemoteServerIdConstants::Database)
```

Реализация для этой записи пока не установлена.

<a id="sym-1246932"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 85 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(RemoteObjectTransferDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246933"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 86 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(RemoteObjectDeniedTransferDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246934"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 87 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(RequestRemoteObjectDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246935"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 88 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(OnObjectsReceivedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246936"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 89 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(OnObjectsSentDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246937"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 90 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(OnObjectsLoadedFromDiskDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246938"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 91 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(OnObjectsSavedToDiskDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246939"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 92 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(OnObjectTouchedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246940"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 93 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(StoreRemoteObjectDataDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246941"></a>

## UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 94 · prototype

```
UE::RemoteObject::Transfer::DEFINE_MIGRATION_DELEGATE(RestoreRemoteObjectDataDelegate)
```

[Одноимённые определения макроса](macros.md#macro-427)

<a id="sym-1246942"></a>

## UE::RemoteObject::Transfer::StoreMigratedObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 104 · prototype

```
TRefCountPtr<FTransactionalMigrationData> UE::RemoteObject::Transfer::StoreMigratedObjectData(FRemoteObjectData & ObjectData,FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246967)

Комментарий исходника

```
Stores data received from a remote server and a migration context in their respective objects' stubs (possibly creating these stubs in the process)
Remote objects are not created or deserialized inside of this function but the resident server of the received objects is set to the local server id
@param ObjectData Data received from a remote server
@param MigrationContext Migration context
@returns Structure that holds the migrated data and the migration context
```

<a id="sym-1246943"></a>

## UE::RemoteObject::Transfer::ResetMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 109 · prototype

```
void UE::RemoteObject::Transfer::ResetMigratedData(TRefCountPtr<FTransactionalMigrationData> MigratedData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246973)

Комментарий исходника

```
Removes the specified migrated data from the stubs of objects serialized inside of the migrated data
```

<a id="sym-1246944"></a>

## UE::RemoteObject::Transfer::DeserializeObjectsFromMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 111 · prototype

```
void UE::RemoteObject::Transfer::DeserializeObjectsFromMigratedData(FTransactionalMigrationData & InOutMigratedData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246968)

<a id="sym-1246945"></a>

## UE::RemoteObject::Transfer::MigrateObjectFromObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 119 · prototype

```
UObject * UE::RemoteObject::Transfer::MigrateObjectFromObjectData(TRefCountPtr<FTransactionalMigrationData> MigratedData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246972)

Комментарий исходника

```
Creates, deserializes and PostMigrates an object(s) from object data received from another server
@param ObjectData Data received from another server
@param MigrationContext Migration context
@return The object requested by the current server or pushed by the sending server (when transferring ownership)
```

<a id="sym-1246946"></a>

## UE::RemoteObject::Transfer::FRemoteObjectRequest::GetRequestId

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 147 · function

```
FRemoteTransactionId UE::RemoteObject::Transfer::FRemoteObjectRequest::GetRequestId() const
```

AST · строки 147–147

```
147 Возвращает RequestId
```

<a id="sym-1246947"></a>

## UE::RemoteObject::Transfer::FRemoteObjectRequest::GetPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 148 · function

```
FRemoteWorkPriority UE::RemoteObject::Transfer::FRemoteObjectRequest::GetPriority() const
```

AST · строки 148–148

```
148 Возвращает Priority
```

<a id="sym-1246948"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::NameForDebug

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 191 · function

```
const TCHAR * UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::NameForDebug()
```

Возвращает результат TEXT с аргументами "RemoteObjectTransferQueue". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает TEXT("RemoteObjectTransferQueue")
```

<a id="sym-1246949"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::BeginRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 193 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::BeginRequest()
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-1246950"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::TickSubsystem

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 197 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::TickSubsystem()
```

AST · строки 197–458

```
199 Объявляет — using namespace UE::RemoteObject::Private;
200 Объявляет — using namespace UE::RemoteObject::Handle;
201 Объявляет — using namespace UE::RemoteObject::Serialization;
204 Цикл — for (int32 MigrationRequestsIndex = 0; MigrationRequestsIndex < PendingObjectMigrationRequests.Num(); )
206   Объявляет — FObjectMigrationRequests& MigrationRequests = PendingObjectMigrationRequests[MigrationRequestsIndex];
208   Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations processing (%d) requests for obj %ls", MigrationRequests.IndividualRequests.Num(), *MigrationRequests.ObjectId.ToString())
212   Объявляет — FRemoteObjectId CanonicalRootObjectId;
213   Объявляет — FRemoteServerId OwnerServerId;
215   Объявляет — UObject* Object = StaticFindObjectFastInternal(MigrationRequests.ObjectId);
216   Объявляет — TRefCountPtr<FTransactionalMigrationData> MigratedData;
218   Если (Object && GetResidence(Object) == EResidence::Local)
221     Объявляет — UObject* const RootObject = FindCanonicalRootObjectForSerialization(Object);
222     Записывает в CanonicalRootObjectId значение UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(RootObject)
223     Записывает в OwnerServerId значение GetOwnerServerId(RootObject)
225   Иначе
225     Если (FRemoteObjectStub* Stub = FindRemoteObjectStub(MigrationRequests.ObjectId))
227       Записывает в MigratedData значение Stub->MigratedData
228       Если (MigratedData)
231         Записывает в CanonicalRootObjectId значение Stub->MigratedData->Data.GetRootSerializedObjectId()
232         Объявляет — FRemoteObjectStub* RootStub = Stub->Id == CanonicalRootObjectId ? Stub : FindRemoteObjectStub(CanonicalRootObjectId);
233         Вызывает check(RootStub)
234         Записывает в OwnerServerId значение RootStub->OwningServerId
238   Если (CanonicalRootObjectId.IsValid())
240     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations from %ls: obj %ls (is local)", *FRemoteServerId::GetLocalServerId().ToString(), *MigrationRequests.ObjectId.ToString())
245     Объявляет — FObjectMigrationRequest* HighestPriorityRequest = &MigrationRequests.IndividualRequests[0];
248     Цикл — for (int32 MigrationRequestIndex = 1; MigrationRequestIndex < MigrationRequests.IndividualRequests.Num(); MigrationRequestIndex++)
250       Объявляет — FObjectMigrationRequest* Request = &MigrationRequests.IndividualRequests[MigrationRequestIndex];
251       Вызывает check(!IsHigherPriority(Request->RequestPriority, HighestPriorityRequest->RequestPriority))
254     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations obj %ls highest priority request is %ls", *MigrationRequests.ObjectId.ToString(), *HighestPriorityRequest->RequestPriority.ToString())
259     Объявляет — bool bObjectLocked = false;
261     Цикл — for (int32 RequestIndex = 0; RequestIndex < GetRequestCount(); RequestIndex++)
263       Объявляет — FRemoteObjectRequest* ExistingRequest = GetRequestByIndex(RequestIndex);
265       Если (IsHigherPriority(ExistingRequest->GetPriority(), HighestPriorityRequest->RequestPriority))
268         Записывает в bObjectLocked значение ExistingRequest->RequiredObjectsCanonicalRoots.Contains(CanonicalRootObjectId)
271       Если (bObjectLocked)
273         Выходит из ближайшего цикла или switch — break;
277     Если (!bObjectLocked)
279       Объявляет — static FName SendObjectRegionName("ObjectTransferQueue_SendObject");
280       Вызывает UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(SendObjectRegionName)
283       Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations sending obj %ls to %ls %ls", *HighestPriorityRequest->ObjectId.ToString(), *HighestPriorityRequest->DestinationServerId.ToString(), *HighestPriorityRequest->RequestPriority.ToString())
288       Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = HighestPriorityRequest->ObjectId, .RemoteServerId = HighestPriorityRequest->DestinationServerId, .OwnerServerId = OwnerServerId, .MigrationSide = EObjectMigrationSide::Send };
294       Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(MigrationContext);
296       Объявляет — TSet<TObjectPtr<UObject>> SentObjects;
297       Объявляет — TSet<UObject*> ReferencedObjects;
298       Объявляет — FRemoteObjectData ObjectData;
299       Если (!MigratedData)
301         Объявляет — TSet<UObject*> SerializedObjects;
302         Записывает в ObjectData значение SerializeObjectData(Object, SerializedObjects, ReferencedObjects, &MigrationContext)
303         Записывает в SentObjects значение ObjectPtrWrap(SerializedObjects)
305       Иначе
307         Вызывает checkf(MigratedData->State == EMigratedDataState::Received || (MigratedData->State == EMigratedDataState::Deserialized && !GTransactionalDeserialization), TEXT("Sending migrated data back without PostMigrating it but the data is in unexpected state (%s)"), EnumToString(MigratedData->State))
310         Записывает в MigratedData->State значение EMigratedDataState::PostMigrated
311         Вызывает ResetMigratedData(MigratedData)
312         Записывает в ObjectData значение MoveTemp(MigratedData->Data)
314         Перебор — for (FRemoteObjectId SerializedId : ObjectData)
316           Объявляет — UObject* SerializedObject = StaticFindObjectFastInternal(SerializedId);
317           Если (SerializedObject)
319             Вызывает SentObjects.Add(SerializedObject)
321           Иначе
323             Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
324               Объявляет — FRemoteObjectStub* Stub = FindRemoteObjectStub(SerializedId);
325               Вызывает checkf(Stub, TEXT("Stub for %s must exist when sending the stored object data"), *SerializedId.ToString())
326               Объявляет — FObjectHandle Handle(Stub);
327               Вызывает SentObjects.Add(TObjectPtr<UObject>(FObjectPtr(Handle)))
330         Операция — ;
332       Вызывает MigrationContext.CacheObjectStatus(ObjectData)
334       Вызывает checkf(SentObjects.Num() > 0, TEXT("unable to migrate object %s to %s"), *HighestPriorityRequest->ObjectId.ToString(), *HighestPriorityRequest->DestinationServerId.ToString())
336       Перебор — for (UObject* RO : ReferencedObjects)
338         Вызывает MarkAsRemoteReference(RO)
341       Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
342         Перебор — for (TObjectPtr<UObject> SO : SentObjects)
344           Объявляет — FRemoteObjectId SubObjectId = SO.GetRemoteId();
345           Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations sending obj %ls sent subobject : %ls [%ls]", *HighestPriorityRequest->ObjectId.ToString(), *SubObjectId.ToString(), *SO.GetName())
352       Объявляет — FMigrateSendParams SendRemoteObjectParams = { .MigrationContext = MigrationContext, .ObjectData = ObjectData };
353       Вызывает SendRemoteObject(SendRemoteObjectParams)
358       Объявляет — FUnsafeToMigrateScope UnsafeToMigrateScope;
361       Вызывает OnObjectsSentDelegate.Broadcast(SentObjects, ObjectData, MigrationContext)
363       Перебор — for (TObjectPtr<UObject> SentObject : SentObjects)
365         Если (IsObjectHandleResolved_ForGC(SentObject.GetHandle()))
367           Объявляет — UObject* ObjectToSend = SentObject;
368           Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
369             Вызывает ObjectToSend->PostMigrate(MigrationContext)
371           Вызывает SetResidence(ObjectToSend, EResidence::Remote, HighestPriorityRequest->DestinationServerId)
372           Вызывает UE::RemoteObject::Handle::ChangeOwnerServerId(ObjectToSend, OwnerServerId)
374         Иначе
376           Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
377             Объявляет — FRemoteObjectStub* Stub = SentObject.GetHandle().ToStub();
378             Вызывает checkf(Stub, TEXT("Stub must exist here"))
380             Записывает в Stub->ResidentServerId значение HighestPriorityRequest->DestinationServerId
381             Записывает в Stub->OwningServerId значение OwnerServerId
388       Цикл — for (int32 MigrationRequestIndex = 0; MigrationRequestIndex < MigrationRequests.IndividualRequests.Num(); MigrationRequestIndex++)
390         Объявляет — FObjectMigrationRequest* MigrationRequest = &MigrationRequests.IndividualRequests[MigrationRequestIndex];
392         Если (MigrationRequest != HighestPriorityRequest)
394           Если (MigrationRequest->DestinationServerId != HighestPriorityRequest->DestinationServerId)
396             Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations obj %ls forwarding request for server %ls", *MigrationRequests.ObjectId.ToString(), *MigrationRequest->DestinationServerId.ToString())
400             Вызывает SendRemoteObjectRequest(MigrationRequest->RequestPriority, MigrationRequest->ObjectId, HighestPriorityRequest->DestinationServerId, MigrationRequest->DestinationServerId)
402           Иначе
404             Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations obj %ls denying request to server %ls", *MigrationRequests.ObjectId.ToString(), *MigrationRequest->DestinationServerId.ToString())
408             Вызывает RemoteObjectDeniedTransferDelegate.Execute(MigrationRequest->ObjectId, MigrationRequest->DestinationServerId)
413       Вызывает UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(FString::Format(TEXT("{0} -> {1}"), {*CanonicalRootObjectId.ToString(ERemoteIdToStringVerbosity::Name), *MigrationContext.RemoteServerId.ToString()}))
416       Вызывает PendingObjectMigrationRequests.RemoveAt(MigrationRequestsIndex, EAllowShrinking::No)
419     Иначе
421       Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations obj %ls is locked, continuing", *MigrationRequests.ObjectId.ToString())
425       Операция — MigrationRequestsIndex++
428   Иначе
430     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TickObjectMigrations obj %ls is remote, forwarding requests", *MigrationRequests.ObjectId.ToString())
435     Объявляет — FRemoteObjectStub* RemoteObjectStub = FindRemoteObjectStub(MigrationRequests.ObjectId);
437     Объявляет — FRemoteServerId CurrentResidentServerId = RemoteObjectStub ? RemoteObjectStub->ResidentServerId : MigrationRequests.ObjectId.GetServerId();
439     Цикл — for (int32 MigrationRequestIndex = 0; MigrationRequestIndex < MigrationRequests.IndividualRequests.Num(); MigrationRequestIndex++)
441       Объявляет — FObjectMigrationRequest* MigrationRequest = &MigrationRequests.IndividualRequests[MigrationRequestIndex];
443       Если (CurrentResidentServerId != MigrationRequest->DestinationServerId)
445         Вызывает SendRemoteObjectRequest(MigrationRequest->RequestPriority, MigrationRequest->ObjectId, CurrentResidentServerId, MigrationRequest->DestinationServerId)
447       Иначе
449         Вызывает RemoteObjectDeniedTransferDelegate.Execute(MigrationRequest->ObjectId, MigrationRequest->DestinationServerId)
454     Вызывает PendingObjectMigrationRequests.RemoveAt(MigrationRequestsIndex, EAllowShrinking::No)
```

<a id="sym-1246951"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::SendRequests

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 460 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::SendRequests()
```

AST · строки 460–560

```
462 Объявляет — using namespace UE::RemoteObject::Private;
463 Объявляет — using namespace UE::RemoteObject::Handle;
464 Объявляет — using namespace UE::RemoteObject::Serialization;
466 Перебор — for (const FRemoteObjectId& RequiredObjectId : ActiveRequest->RequiredObjects)
468   Объявляет — FRemoteObjectId* RequiredCanonicalRootObjectId = ActiveRequest->RequiredObjectsCanonicalRootByObjectID.Find(RequiredObjectId);
469   Объявляет — FRemoteObjectId ObjectIdToRequest = RequiredCanonicalRootObjectId ? *RequiredCanonicalRootObjectId : RequiredObjectId;
471   Если (Handle::GetResidence(ObjectIdToRequest) == EResidence::Remote)
474     Объявляет — FRemoteObjectRequest* HighestPriorityRequest = ActiveRequest;
476     Цикл — for (int32 RequestIndex = 0; RequestIndex < GetRequestCount(); RequestIndex++)
478       Объявляет — FRemoteObjectRequest* ExistingRequest = GetRequestByIndex(RequestIndex);
479       Объявляет — bool bFoundObject = ExistingRequest->RequiredObjectsCanonicalRoots.Contains(ObjectIdToRequest)|| ExistingRequest->RequiredObjects.Contains(ObjectIdToRequest);
483       Если (bFoundObject)
485         Если (IsHigherPriority(ExistingRequest->Priority, HighestPriorityRequest->Priority))
487           Записывает в HighestPriorityRequest значение ExistingRequest
497     Объявляет — FPendingObjectRequest* ExistingObjectRequest = nullptr;
499     Перебор — for (FPendingObjectRequest& PendingObjectRequest : PendingObjectRequests)
501       Если (PendingObjectRequest.ObjectId == ObjectIdToRequest)
503         Записывает в ExistingObjectRequest значение &PendingObjectRequest
504         Выходит из ближайшего цикла или switch — break;
508     Объявляет — const bool bUpdatingPriority = (ExistingObjectRequest != nullptr);
510     Если (ExistingObjectRequest == nullptr)
512       Записывает в ExistingObjectRequest значение &PendingObjectRequests.Emplace_GetRef()
513       Записывает в ExistingObjectRequest->ObjectId значение ObjectIdToRequest
516     Если (ExistingObjectRequest->RequestPriority != HighestPriorityRequest->GetPriority())
519       Записывает в ExistingObjectRequest->RequestPriority значение HighestPriorityRequest->GetPriority()
521       Объявляет — FRemoteObjectStub* RemoteObjectStub = FindRemoteObjectStub(ObjectIdToRequest);
522       Объявляет — FRemoteServerId CurrentResidentServerId = RemoteObjectStub ? RemoteObjectStub->ResidentServerId : ObjectIdToRequest.GetServerId();
524       Вызывает SendRemoteObjectRequest( HighestPriorityRequest->GetPriority(), ObjectIdToRequest, CurrentResidentServerId, FRemoteServerId::GetLocalServerId())
530       Если (bUpdatingPriority)
532         Вызывает UE_LOGF(LogRemoteObject, Verbose, "FRemoteObjectTransferQueue: TickRequest(%ls) sent updated priority for %ls %ls to server %ls (%d pending requests)", *ActiveRequest->GetRequestId().ToString(), *RequiredObjectId.ToString(), *HighestPriorityRequest->Priority.ToString(), *CurrentResidentServerId.ToString(), PendingObjectRequests.Num())
534       Иначе
536         Вызывает UE_LOGF(LogRemoteObject, Verbose, "FRemoteObjectTransferQueue: TickRequest(%ls) sent request for %ls %ls to server %ls (%d pending requests)", *ActiveRequest->GetRequestId().ToString(), *RequiredObjectId.ToString(), *HighestPriorityRequest->Priority.ToString(), *CurrentResidentServerId.ToString(), PendingObjectRequests.Num())
540   Иначе
540     Если (!RequiredCanonicalRootObjectId)
542       Если (UObject* Object = StaticFindObjectFastInternal(RequiredObjectId))
544         Объявляет — UObject* const RootObject = FindCanonicalRootObjectForSerialization(Object);
545         Объявляет — const FRemoteObjectId CanonicalRootObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(RootObject);
546         Вызывает ActiveRequest->RequiredObjectsCanonicalRootByObjectID.Add(RequiredObjectId, CanonicalRootObjectId)
547         Вызывает ActiveRequest->RequiredObjectsCanonicalRoots.Add(CanonicalRootObjectId)
549       Иначе
549         Если (FRemoteObjectStub* Stub = FindRemoteObjectStub(RequiredObjectId))
551           Если (Stub->MigratedData)
553             Объявляет — const FRemoteObjectId CanonicalRootObjectId = Stub->MigratedData->Data.GetRootSerializedObjectId();
554             Вызывает ActiveRequest->RequiredObjectsCanonicalRootByObjectID.Add(RequiredObjectId, CanonicalRootObjectId)
555             Вызывает ActiveRequest->RequiredObjectsCanonicalRoots.Add(CanonicalRootObjectId)
```

<a id="sym-1246952"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::TickRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 562 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::TickRequest()
```

AST · строки 562–590

```
564 Объявляет — using namespace UE::RemoteObject::Private;
565 Объявляет — using namespace UE::RemoteObject::Handle;
566 Объявляет — using namespace UE::RemoteObject::Serialization;
569 Вызывает ActiveRequest->UsedObjects.Reset()
570 Записывает в ActiveRequest->NewRequiredObject значение FRemoteObjectId()
572 Вызывает UE_CLOGF(ActiveRequest->RequiredObjects.Num() || PendingObjectRequests.Num(), LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: TickRequest(%ls) %d required objs (%d pending requests):", *ActiveRequest->GetRequestId().ToString(), ActiveRequest->RequiredObjects.Num(), PendingObjectRequests.Num())
575 Ветка препроцессора — #if !NO_LOGGING
576   Если (UE_GET_LOG_VERBOSITY(LogRemoteObject) == ELogVerbosity::VeryVerbose)
578     Перебор — for (const FRemoteObjectId& RequiredObjectId : ActiveRequest->RequiredObjects)
580       Объявляет — FRemoteObjectId* CanonicalObjectId = ActiveRequest->RequiredObjectsCanonicalRootByObjectID.Find(RequiredObjectId);
581       Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: TickRequest(%ls) %ls [root %ls] <%ls>", *ActiveRequest->GetRequestId().ToString(), *RequiredObjectId.ToString(), CanonicalObjectId ? *(CanonicalObjectId->ToString()) : TEXT("<unk>"), EnumToString(Handle::GetResidence(RequiredObjectId)))
589 Вызывает SendRequests()
```

<a id="sym-1246953"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::TickAbortedRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 592 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::TickAbortedRequest()
```

AST · строки 592–605

```
594 Объявляет — using namespace UE::RemoteObject::Private;
595 Объявляет — using namespace UE::RemoteObject::Handle;
596 Объявляет — using namespace UE::RemoteObject::Serialization;
598 Если (ActiveRequest->NewRequiredObject.IsValid())
601   Вызывает ActiveRequest->RequiredObjects.Add(ActiveRequest->NewRequiredObject)
603   Вызывает SendRequests()
```

<a id="sym-1246954"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::AreDependenciesSatisfied

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 607 · function

```
bool UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::AreDependenciesSatisfied() const
```

AST · строки 607–620

```
609 Перебор — for (const FRemoteObjectId& RequiredObjectId : ActiveRequest->RequiredObjects)
611   Если (Handle::GetResidence(RequiredObjectId) == EResidence::Remote)
613     Возвращает false
617 Вызывает UE_CLOGF(ActiveRequest->RequiredObjects.Num(), LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: TickRequest(%ls) all %d required objects are local", *ActiveRequest->GetRequestId().ToString(), ActiveRequest->RequiredObjects.Num())
619 Возвращает true
```

<a id="sym-1246955"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::BeginMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 622 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::BeginMultiServerCommit(TArray<FRemoteServerId> & OutMultiServerCommitRemoteServers)
```

AST · строки 622–687

```
624 Объявляет — using namespace UE::RemoteObject::Serialization;
626 Вызывает check(ActiveRequest)
627 Вызывает check(!bInMultiServerCommit)
628 Записывает в bInMultiServerCommit значение true
630 Вызывает check(MultiServerCommitObjectsToReturn.Num() == 0)
631 Вызывает check(MultiServerCommitSentObjects.Num() == 0)
632 Вызывает check(MultiServerCommitReferencedObjects.Num() == 0)
634 Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: BeginMultiServerCommit has %d used objects", ActiveRequest->UsedObjects.Num())
637 Перебор — for (FRemoteObjectId UsedObjectId : ActiveRequest->UsedObjects)
639   Если (UsedObjectId.IsAsset())
641     Переходит к следующей итерации — continue;
645   Объявляет — UObject* UsedObject = StaticFindObjectFastInternal(UsedObjectId);
646   Если (!UsedObject)
648     Переходит к следующей итерации — continue;
652   Вызывает check(Handle::GetResidence(UsedObjectId) != EResidence::Remote)
653   Объявляет — FRemoteServerId OwnerServerId = Handle::GetOwnerServerId(UsedObject);
655   Объявляет — UObject* RootObject = FindCanonicalRootObjectForSerialization(UsedObject);
656   Вызывает check(RootObject)
657   Объявляет — FRemoteObjectId RootObjectId = FRemoteObjectId(RootObject);
658   Объявляет — FRemoteServerId RootOwnerServerId = Handle::GetOwnerServerId(RootObject);
660   Если (RootObjectId.IsAsset())
664     Вызывает check(OwnerServerId == FRemoteServerId::GetLocalServerId())
666     Переходит к следующей итерации — continue;
669   Если (RootOwnerServerId != FRemoteServerId::GetLocalServerId() && !RootOwnerServerId.IsAsset())
671     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: borrowed obj: %ls (%ls) owner server: %ls (root: %ls (%ls) root owner: %ls)", *UsedObjectId.ToString(), *UsedObject->GetName(), *OwnerServerId.ToString(), *RootObjectId.ToString(), *RootObject->GetName(), *RootOwnerServerId.ToString())
679     Вызывает MultiServerCommitObjectsToReturn.Add(RootObject)
681     Если (OutMultiServerCommitRemoteServers.Find(RootOwnerServerId) == INDEX_NONE)
683       Вызывает OutMultiServerCommitRemoteServers.Add(RootOwnerServerId)
```

<a id="sym-1246956"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::ExecuteMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 689 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::ExecuteMultiServerCommit()
```

AST с фрагментами · строки 689–734

```
691 Объявляет — using namespace UE::RemoteObject::Serialization;
693 Вызывает check(MultiServerCommitSentObjects.Num() == 0)
694 Вызывает check(MultiServerCommitReferencedObjects.Num() == 0)
695 Вызывает check(bInMultiServerCommit)
697 Перебор — for (UObject* Object : MultiServerCommitObjectsToReturn)
699   Объявляет — FRemoteObjectId ObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Object);
700   Объявляет — FRemoteServerId OwnerServerId = Handle::GetOwnerServerId(Object);
702   Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: ExecuteMultiServerCommit sending root object %ls back to %ls", *ObjectId.ToString(), *OwnerServerId.ToString())
707   Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = ObjectId, .RemoteServerId = OwnerServerId, .OwnerServerId = OwnerServerId, .MigrationSide = EObjectMigrationSide::Send, .MultiServerCommitRequestId = ActiveRequest->RequestId };
714   Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(MigrationContext);
716   Объявляет — TSet<UObject*> SentObjects;
717   Объявляет — FRemoteObjectData ObjectData = SerializeObjectData(Object, SentObjects, MultiServerCommitReferencedObjects, &MigrationContext);
718   Вызывает MigrationContext.CacheObjectStatus(ObjectData)
719   Объявляет — FMigrateSendParams SendRemoteObjectParams = { .MigrationContext = MigrationContext, .ObjectData = ObjectData};
721   Операция — UE_AUTORTFM_OPEN { SendRemoteObject(SendRemoteObjectParams)
725   Перебор — for (UObject* SO : SentObjects)
727     Объявляет — FRemoteObjectId SOId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(SO);
728     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: ExecuteMultiServerCommit sent object %ls (subobject %ls %ls)", *ObjectId.ToString(), *SOId.ToString(), *SO->GetName())
731   Вызывает MultiServerCommitSentObjects.Append(SentObjects)
732 Операция — ;
```

<a id="sym-1246957"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::AbortMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 736 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::AbortMultiServerCommit()
```

AST с фрагментами · строки 736–746

```
738 Операция — UE_AUTORTFM_OPEN { MultiServerCommitObjectsToReturn.Reset()
741 Вызывает MultiServerCommitSentObjects.Reset()
742 Вызывает MultiServerCommitReferencedObjects.Reset()
```

<a id="sym-1246958"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::CommitMultiServerCommit

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 748 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::CommitMultiServerCommit()
```

AST с фрагментами · строки 748–798

```
750 Объявляет — using namespace UE::RemoteObject::Serialization;
751 Объявляет — using namespace UE::RemoteObject::Private;
753 Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: CommitMultiServerCommit")
755 Перебор — for (UObject* ReferencedObject : MultiServerCommitReferencedObjects)
757   Объявляет — FRemoteObjectId ReferencedObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(ReferencedObject);
758   Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: CommitMultiServerCommit setting RemoteReference %ls", *ReferencedObjectId.ToString())
760   Вызывает MarkAsRemoteReference(ReferencedObject)
763 Операция — UE_AUTORTFM_OPEN { MultiServerCommitReferencedObjects.Reset(); }
768 Объявляет — FUnsafeToMigrateScope UnsafeToMigrateScope;
769 Перебор — for (UObject* SentObject : MultiServerCommitSentObjects)
771   Объявляет — FRemoteServerId OwnerServerId = Handle::GetOwnerServerId(SentObject);
772   Объявляет — FRemoteObjectId SentObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(SentObject);
774   Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = SentObjectId, .RemoteServerId = OwnerServerId, .OwnerServerId = OwnerServerId, .MigrationSide = EObjectMigrationSide::Send };
780   Вызывает MigrationContext.CacheObjectStatus(SentObjectId)
781   Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(MigrationContext);
783   Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "FRemoteObjectTransferQueue: CommitMultiServerCommit postmigrate %ls", *SentObjectId.ToString())
785   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
786     Вызывает SentObject->PostMigrate(MigrationContext)
788   Вызывает SetResidence(SentObject, EResidence::Remote, OwnerServerId)
791 Операция — UE_AUTORTFM_OPEN { MultiServerCommitObjectsToReturn.Reset()
794 Вызывает MultiServerCommitSentObjects.Reset()
```

<a id="sym-1246959"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::EndRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 800 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::EndRequest(bool bTransactionCommitted)
```

AST · строки 800–802

```
801 Пустое тело функции.
```

<a id="sym-1246960"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::RequestObjectMigration

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 804 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::RequestObjectMigration(FRemoteWorkPriority RequestPriority,FRemoteObjectId ObjectId,FRemoteServerId DestinationServerId)
```

AST · строки 804–855

```
806 Вызывает check(DestinationServerId != FRemoteServerId::GetLocalServerId())
809 Объявляет — FObjectMigrationRequests* ObjectRequests = nullptr;
811 Цикл — for (int32 RequestIndex = 0; RequestIndex < PendingObjectMigrationRequests.Num(); RequestIndex++)
813   Объявляет — FObjectMigrationRequests* ExistingObjectRequests = &PendingObjectMigrationRequests[RequestIndex];
815   Если (ExistingObjectRequests->ObjectId == ObjectId)
817     Записывает в ObjectRequests значение ExistingObjectRequests
818     Выходит из ближайшего цикла или switch — break;
822 Если (ObjectRequests == nullptr)
824   Записывает в ObjectRequests значение &PendingObjectMigrationRequests.Emplace_GetRef()
825   Записывает в ObjectRequests->ObjectId значение ObjectId
830 Объявляет — FObjectMigrationRequest* Request = nullptr;
832 Перебор — for (FObjectMigrationRequest& ExistingRequest : ObjectRequests->IndividualRequests)
834   Если (ExistingRequest.DestinationServerId == DestinationServerId)
836     Записывает в Request значение &ExistingRequest
837     Выходит из ближайшего цикла или switch — break;
841 Если (!Request)
843   Записывает в Request значение &ObjectRequests->IndividualRequests.Emplace_GetRef()
844   Записывает в Request->ObjectId значение ObjectId
845   Записывает в Request->DestinationServerId значение DestinationServerId
848 Записывает в Request->RequestPriority значение RequestPriority
851 Вызывает ObjectRequests->IndividualRequests.Sort([](const FObjectMigrationRequest& Lhs, const FObjectMigrationRequest& Rhs) -> bool { return IsHigherPriority(Lhs.RequestPriority, Rhs.RequestPriority); })
```

<a id="sym-1246961"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::RequestObjectMigration::__anon6ebd8d5a0102

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 852 · function

```
bool UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::RequestObjectMigration::__anon6ebd8d5a0102(const FObjectMigrationRequest& Lhs, const FObjectMigrationRequest& Rhs)
```

Лямбда AST · строки 852–854

```
851 Захват лямбды — []
853 Возвращает IsHigherPriority(Lhs.RequestPriority, Rhs.RequestPriority)
```

<a id="sym-1246962"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::SendRemoteObjectRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 857 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::SendRemoteObjectRequest(FRemoteWorkPriority RequestPriority,FRemoteObjectId ObjectId,FRemoteServerId LastKnownResidentServerId,FRemoteServerId DestinationServerId)
```

AST · строки 857–898

```
859 Вызывает check(!AutoRTFM::IsClosed())
862 Если (LastKnownResidentServerId != DatabaseId)
866   Вызывает RequestRemoteObjectDelegate.Execute(RequestPriority, ObjectId, LastKnownResidentServerId, DestinationServerId)
868 Иначе
870   Вызывает UE_LOGF(LogRemoteObject, Log, "%s: Restoring ObjectId %ls from Database and Forwarding to %ls", __func__, *ObjectId.ToString(), *DestinationServerId.ToString())
873   Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = ObjectId, .RemoteServerId = DatabaseId, .OwnerServerId = DatabaseId, .MigrationSide = EObjectMigrationSide::Receive };
879   Вызывает MigrationContext.CacheObjectStatus(ObjectId)
880   Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(MigrationContext);
881   Вызывает RestoreRemoteObjectDataDelegate.Execute(MigrationContext)
883   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
885     Объявляет — TWeakObjectPtr WeakObjPtr { ObjectId };
886     Вызывает ensureMsgf(!WeakObjPtr.IsExplicitlyNull() && WeakObjPtr.IsValid(true) && WeakObjPtr.GetResidence() != EResidence::Remote, TEXT("Expected RemoteObjectId %s to be restored from Database and thus locally owned"), *ObjectId.ToString())
890   Если (DestinationServerId != FRemoteServerId::GetLocalServerId())
892     Вызывает MigrateObjectToRemoteServer(ObjectId, DestinationServerId)
897 Вызывает UE::RemoteExecutor::NotifyNetworkIsWaiting()
```

<a id="sym-1246963"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::SendRemoteObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 902 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::SendRemoteObject(const FMigrateSendParams & Params)
```

AST · строки 902–912

```
904 Вызывает check(!AutoRTFM::IsClosed())
906 Вызывает UE_LOGF(LogRemoteObject, Verbose, "FRemoteObjectTransferQueue(%ls) SendRemoteObject %ls (mid: %ls)", *FRemoteServerId::GetLocalServerId().ToString(), *Params.MigrationContext.ObjectId.ToString(), *Params.ObjectData.MigrationId.ToString(ERemoteIdToStringVerbosity::Id))
911 Вызывает RemoteObjectTransferDelegate.Execute(Params)
```

<a id="sym-1246964"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::FulfillReceiveRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 919 · function

```
FORCENOINLINE void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::FulfillReceiveRequest(FRemoteObjectData & ObjectData,FUObjectMigrationContext & MigrationContext)
```

AST с фрагментами · строки 919–989

```
921 Объявляет — using namespace UE::RemoteObject::Serialization;
922 Объявляет — using namespace UE::RemoteObject::Private;
923 Объявляет — using namespace UE::RemoteObject::Handle;
924 Объявляет — using namespace UE::RemoteObject::Transfer;
926 Вызывает check(!AutoRTFM::IsClosed())
928 Объявляет — int32 FoundPendingRequestIndex = INDEX_NONE;
930 Цикл — for (int32 PendingRequestIndex = 0; PendingRequestIndex < PendingObjectRequests.Num(); PendingRequestIndex++)
932   Объявляет — const FPendingObjectRequest& PendingObjectRequest = PendingObjectRequests[PendingRequestIndex];
933   Если (PendingObjectRequest.ObjectId == MigrationContext.ObjectId)
935     Записывает в FoundPendingRequestIndex значение PendingRequestIndex
936     Выходит из ближайшего цикла или switch — break;
940 Объявляет — const bool bFoundRequest = (FoundPendingRequestIndex != INDEX_NONE);
942 Вызывает checkf(ObjectData.MigrationId.IsValid(), TEXT("Received RemoteObjectData with an invalid migration id"))
944 Вызывает UE_LOGF(LogRemoteObject, Verbose, "FRemoteObjectTransferQueue(%ls): FulfillReceiveRequest %ls (mid: %ls, was requested: %ls, owner server id: %ls, transferring ownership: %ls)", *FRemoteServerId::GetLocalServerId().ToString(), *MigrationContext.ObjectId.ToString(), *ObjectData.MigrationId.ToString(ERemoteIdToStringVerbosity::Id), bFoundRequest ? TEXT("yes") : TEXT("no"), *MigrationContext.OwnerServerId.ToString(), (MigrationContext.GetObjectMigrationRecvType(MigrationContext.ObjectId) == EObjectMigrationRecvType::AssignedOwnership) ? TEXT("yes") : TEXT("no"))
952 Ветка препроцессора — #if UE_AUTORTFM
953   Если (FRemoteObjectId::RemoteObjectSupportCompiledIn && GTransactionalMigration)
955     Объявляет — TRefCountPtr<FTransactionalMigrationData> StoredData = StoreMigratedObjectData(ObjectData, MigrationContext);
956     Если (StoredData)
958       Если (!GTransactionalDeserialization)
960         Вызывает DeserializeObjectsFromMigratedData(*StoredData)
964         Вызывает StoredData->SetReceivedObjectsResidence(EResidence::LocalNotReady)
966       Объявляет — static FName TransactionalWorkName("TransactionallyMigrateObjects");
967       Вызывает UE::RemoteExecutor::EnqueueMigrationWork(TransactionalWorkName, [StoredData]() { TransactionallyMigrateObjects(StoredData); })
972     Иначе
975       Завершает вызов без значения
978   Фрагмент с неоднозначным синтаксисом — else
981 Объявляет — TRefCountPtr<FTransactionalMigrationData> MigratedData = new FTransactionalMigrationData(ObjectData, MigrationContext);
982 Вызывает MigrateObjectFromObjectData(MigratedData)
985 Если (bFoundRequest)
987   Вызывает PendingObjectRequests.RemoveAt(FoundPendingRequestIndex)
```

<a id="sym-1246965"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::FulfillReceiveRequest::__anon6ebd8d5a0202

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 968 · function

```
UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::FulfillReceiveRequest::__anon6ebd8d5a0202()
```

Лямбда AST · строки 968–970

```
967 Захват лямбды — [StoredData]
969 Вызывает TransactionallyMigrateObjects(StoredData)
```

<a id="sym-1246966"></a>

## UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::DenyReceiveRequest

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 991 · function

```
void UE::RemoteObject::Transfer::FRemoteObjectTransferQueue::DenyReceiveRequest(FRemoteObjectId ObjectId)
```

AST · строки 991–1015

```
993 Вызывает check(!AutoRTFM::IsClosed())
995 Объявляет — int32 FoundPendingRequestIndex = INDEX_NONE;
997 Цикл — for (int32 PendingRequestIndex = 0; PendingRequestIndex < PendingObjectRequests.Num(); PendingRequestIndex++)
999   Объявляет — const FPendingObjectRequest& PendingObjectRequest = PendingObjectRequests[PendingRequestIndex];
1000   Если (PendingObjectRequest.ObjectId == ObjectId)
1002     Записывает в FoundPendingRequestIndex значение PendingRequestIndex
1003     Выходит из ближайшего цикла или switch — break;
1007 Объявляет — const bool bFoundRequest = (FoundPendingRequestIndex != INDEX_NONE);
1009 Вызывает UE_LOGF(LogRemoteObject, Verbose, "FRemoteObjectTransferQueue: DenyReceiveRequest %ls, (was requested: %d)", *ObjectId.ToString(), bFoundRequest)
1011 Если (bFoundRequest)
1013   Вызывает PendingObjectRequests.RemoveAt(FoundPendingRequestIndex)
```

<a id="sym-1246967"></a>

## UE::RemoteObject::Transfer::StoreMigratedObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1018 · function

```
TRefCountPtr<FTransactionalMigrationData> UE::RemoteObject::Transfer::StoreMigratedObjectData(FRemoteObjectData & ObjectData,FUObjectMigrationContext & MigrationContext)
```

AST · строки 1018–1096

```
1020 Объявляет — using namespace UE::RemoteObject::Serialization;
1021 Объявляет — using namespace UE::RemoteObject::Private;
1022 Объявляет — using namespace UE::RemoteObject::Handle;
1023 Объявляет — using namespace UE::RemoteObject::Transfer;
1025 Объявляет — FRemoteObjectStub* RootStub = FindOrAddRemoteObjectStub(MigrationContext.ObjectId, FRemoteServerId::GetLocalServerId());
1027 Объявляет — TRefCountPtr<FTransactionalMigrationData> MigratedData = new FTransactionalMigrationData(ObjectData, MigrationContext);
1029 Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "%ls received %d objects", *FRemoteServerId::GetLocalServerId().ToString(), MigratedData->Data.SerializedObjectHeaders.Num())
1031 Цикл — for (FSerializedRemoteObjectIterator It(MigratedData->Data); It; ++It)
1033   Объявляет — FRemoteObjectId SerializedId = It.GetId();
1034   Объявляет — FRemoteObjectStub* Stub = FindOrAddRemoteObjectStub(SerializedId, FRemoteServerId::GetLocalServerId());
1036   Если (Stub->MigratedData)
1039     Вызывает UE_CLOGF(Stub->MigratedData->Data.MigrationId != MigratedData->Data.MigrationId, LogRemoteObject, Fatal, "Received remote object %ls (%ls) from server %ls in mid: %ls bundled with %ls (%ls) but the latter object's data already exists locally (received from server %ls and bundled with %ls %ls, state: %ls, mid: %ls)", *MigratedData->Context.ObjectId.ToString(), *MigratedData->Data.GetName(MigratedData->Context.ObjectId).ToString(), *MigratedData->Context.RemoteServerId.ToString(), *MigratedData->Data.MigrationId.ToString(ERemoteIdToStringVerbosity::Id), *SerializedId.ToString(), *MigratedData->Data.GetName(SerializedId).ToString(), *Stub->MigratedData->Context.RemoteServerId.ToString(), *Stub->MigratedData->Context.ObjectId.ToString(), *Stub->MigratedData->Data.GetName(Stub->MigratedData->Context.ObjectId).ToString(), EnumToString(Stub->MigratedData->State), *Stub->MigratedData->Data.MigrationId.ToString(ERemoteIdToStringVerbosity::Id) )
1054     Вызывает UE_LOGF(LogRemoteObject, Warning, "Received duplicate remote object data (mid: %ls) for the same object (%ls bundled with %ls).", *MigratedData->Data.MigrationId.ToString(ERemoteIdToStringVerbosity::Id), *SerializedId.ToString(), *MigratedData->Context.ObjectId.ToString())
1057     Возвращает nullptr
1060   Записывает в Stub->OwningServerId значение MigratedData->Context.OwnerServerId
1061   Записывает в Stub->MigratedData значение MigratedData
1062   Записывает в Stub->ResidentServerId значение FRemoteServerId::GetLocalServerId()
1063   Если (Stub->Name.IsNone())
1065     Записывает в Stub->Name значение It.GetName()
1067   Если (!Stub->Class.IsValid())
1069     Записывает в Stub->Class значение FRemoteObjectClass(It.GetClass())
1071   Если (UObject* Object = StaticFindObjectFastInternal(SerializedId))
1073     Вызывает SetResidence(Object, EResidence::LocalNotReady, FRemoteServerId::GetLocalServerId())
1075 Операция — ;
1077 Вызывает checkf(RootStub->MigratedData == MigratedData, TEXT("Data migrated for %s was not correctly stored in its stub"), *RootStub->Id.ToString())
1079 Объявляет — FRemoteObjectTransferQueue* TransferQueue = FRemoteObjectTransferQueue::Instance;
1080 Цикл — for (int32 RequestIndex = 0; RequestIndex < TransferQueue->GetRequestCount(); RequestIndex++)
1082   Объявляет — FRemoteObjectRequest* ExistingRequest = TransferQueue->GetRequestByIndex(RequestIndex);
1084   Перебор — for (FRemoteObjectId SerializedId : MigratedData->Data)
1086     Если (FRemoteObjectId* ExistingCanonicalRootForSubObject = ExistingRequest->RequiredObjectsCanonicalRootByObjectID.Find(SerializedId))
1088       Записывает в *ExistingCanonicalRootForSubObject значение SerializedId
1093 Вызывает checkf(RootStub->MigratedData == MigratedData, TEXT("Received migrated object data for %s but failed to set it on the root stub"), *MigrationContext.ObjectId.ToString())
1095 Возвращает MigratedData
```

<a id="sym-1246968"></a>

## UE::RemoteObject::Transfer::DeserializeObjectsFromMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1098 · function

```
void UE::RemoteObject::Transfer::DeserializeObjectsFromMigratedData(FTransactionalMigrationData & InOutMigratedData)
```

AST · строки 1098–1192

```
1100 Объявляет — using namespace UE::RemoteObject::Serialization;
1101 Объявляет — using namespace UE::RemoteObject::Private;
1103 Вызывает checkf(InOutMigratedData.State == EMigratedDataState::Received, TEXT("Starting to deserialize remote object data but it's in an unexpected state %s (expected: %s)"), EnumToString(InOutMigratedData.State), EnumToString(EMigratedDataState::Received))
1105 Вызывает ensure(!AutoRTFM::IsTransactional())
1106 Объявляет — static FName GetObjectRegionName("ObjectTransferQueue_RecvObject");
1107 Вызывает UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(GetObjectRegionName)
1109 Объявляет — const FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
1110 Объявляет — TArray<FRemoteObjectId>& ReceivedObjectRemoteIds = InOutMigratedData.ReceivedObjectRemoteIds;
1111 Объявляет — TArray<UObject*>& ReceivedObjects = InOutMigratedData.ReceivedObjects;
1112 Объявляет — FRemoteObjectData& ObjectData = InOutMigratedData.Data;
1113 Объявляет — const FUObjectMigrationContext& MigrationContext = InOutMigratedData.Context;
1115 Записывает в InOutMigratedData.RequestedObjectIndex значение DeserializeObjectData(ObjectData, &MigrationContext, ReceivedObjectRemoteIds, ReceivedObjects)
1116 Записывает в InOutMigratedData.State значение EMigratedDataState::Deserialized
1119 Вызывает checkf(ReceivedObjects.Num() > 0, TEXT("PeerId:%s unable to deserialize object data (%d bytes)"), *FRemoteServerId::GetLocalServerId().ToString(), ObjectData.GetNumBytes())
1120 Если (ReceivedObjects.Num() > 0)
1122   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CheckForNewOrRemovedSubObjects)
1124   Если (UE_LOG_ACTIVE(LogRemoteObject, VeryVerbose))
1126     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "PeerId:%ls deserialized object data (%d bytes)", *FRemoteServerId::GetLocalServerId().ToString(), ObjectData.GetNumBytes())
1127     Цикл — for (int32 SubObjectIndex = 0; SubObjectIndex < ReceivedObjects.Num(); SubObjectIndex++)
1129       Объявляет — FRemoteObjectId SubObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(ReceivedObjects[SubObjectIndex]);
1130       Вызывает check(ReceivedObjectRemoteIds[SubObjectIndex] == SubObjectId)
1132       Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "         subobject[%2d] : %ls %ls", SubObjectIndex, *SubObjectId.ToString(), (SubObjectIndex == InOutMigratedData.RequestedObjectIndex) ? TEXT("<requested>") : TEXT(""))
1138     Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "         <done listing subobjects>")
1142   Объявляет — UObject* RootObject = ReceivedObjects[0];
1143   Объявляет — TArray<UObject*> AllSubObjects;
1144   Объявляет — constexpr EObjectFlags ExclusionFlags = EObjectFlags::RF_MirroredGarbage;
1145   Вызывает GetObjectsWithOuter(RootObject, AllSubObjects, EGetObjectsFlags::IncludeNestedObjects, ExclusionFlags)
1148   Объявляет — TArray<UObject*> FilteredReceivedObjects;
1149   Вызывает FilteredReceivedObjects.Reserve(ReceivedObjects.Num())
1150   Перебор — for (UObject* Obj : ReceivedObjects)
1152     Если (!Obj->HasAnyFlags(ExclusionFlags))
1154       Вызывает FilteredReceivedObjects.Add(Obj)
1157   Объявляет — const bool bSameNumberOfObjects = (1 + AllSubObjects.Num() == FilteredReceivedObjects.Num());
1158   Если (!bSameNumberOfObjects)
1160     Вызывает UE_LOGF(LogRemoteObject, Warning, "While migrating '%ls' [%ls -> %ls] we received %d Objects whereas %d Objects got instantiated after deserialization.  Differences:", *GetNameSafe(RootObject), *MigrationContext.RemoteServerId.ToString(), *LocalServerId.ToString(), ReceivedObjects.Num(), 1 + AllSubObjects.Num())
1161     Объявляет — TArray<UObject*> ReceivedButNotInstanced;
1162     Перебор — for (UObject* Obj : FilteredReceivedObjects)
1164       Если (AllSubObjects.Remove(Obj) < 1)
1166         Вызывает ReceivedButNotInstanced.Add(Obj)
1169     Если (!ReceivedButNotInstanced.IsEmpty())
1172       Вызывает ReceivedButNotInstanced.Remove(RootObject)
1175     Объявляет — auto WrappedGetNameSafe = [](const UObject* O) { return FString::Printf(TEXT("%s (%s)"), *GetNameSafe(O), *(FObjectPtr{ const_cast<UObject*>(O) }.GetRemoteId().ToString())); };
1176     Вызывает UE_CLOGF(!ReceivedButNotInstanced.IsEmpty(), LogRemoteObject, Warning, " Received objects but they weren't instanced: %ls", *FString::JoinBy(ReceivedButNotInstanced, TEXT(", "), WrappedGetNameSafe))
1177     Вызывает UE_CLOGF(!AllSubObjects.IsEmpty(), LogRemoteObject, Warning, " New (or Existing) instances not received: %ls", *FString::JoinBy(AllSubObjects, TEXT(", "), WrappedGetNameSafe))
1179     Если (CVarRemoveMissingMigratedComponents.GetValueOnGameThread())
1182       Перебор — for (UObject* Obj : AllSubObjects)
1184         Вызывает UE_LOGF(LogRemoteObject, Warning, " Removing: %ls", *GetNameSafe(Obj))
1185         Вызывает Obj->MarkAsGarbage()
1191 Вызывает UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(FString::Format(TEXT("{0} {1} from {2} ({3} bytes)"), { *ReceivedObjects[0]->GetName(), *ObjectData.GetRootSerializedObjectId().ToString(), *MigrationContext.RemoteServerId.ToString(), ObjectData.GetNumBytes()}))
```

<a id="sym-1246969"></a>

## UE::RemoteObject::Transfer::DeserializeObjectsFromMigratedData::__anon6ebd8d5a0302

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1175 · function

```
UE::RemoteObject::Transfer::DeserializeObjectsFromMigratedData::__anon6ebd8d5a0302(const UObject* O)
```

Лямбда AST · строки 1175–1175

```
1175 Захват лямбды — []
1175 Возвращает FString::Printf(TEXT("%s (%s)"), *GetNameSafe(O), *(FObjectPtr{ const_cast<UObject*>(O) }.GetRemoteId().ToString()))
```

<a id="sym-1246970"></a>

## UE::RemoteObject::Transfer::PostMigrateObjectsFromMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1194 · function

```
UObject * UE::RemoteObject::Transfer::PostMigrateObjectsFromMigratedData(FTransactionalMigrationData & InOutMigratedData)
```

AST · строки 1194–1287

```
1196 Объявляет — using namespace UE::RemoteObject::Serialization;
1197 Объявляет — using namespace UE::RemoteObject::Private;
1199 Вызывает checkf(InOutMigratedData.State == EMigratedDataState::Deserialized, TEXT("Migrated data has not been deserialized yet (State: %s)"), EnumToString(InOutMigratedData.State))
1201 Объявляет — static FName PostMigrateRegionName("ObjectTransferQueue_PostMigrate");
1202 Вызывает UE::RemoteExecutor::OnRegionBeginDelegate.ExecuteIfBound(PostMigrateRegionName)
1203 Вызывает AutoRTFM::PushOnAbortHandler(&InOutMigratedData, []() { UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT("Abort")); })
1208 Объявляет — const FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
1209 Объявляет — const FRemoteObjectData& ObjectData = InOutMigratedData.Data;
1210 Объявляет — const FUObjectMigrationContext& MigrationContext = InOutMigratedData.Context;
1211 Объявляет — const TArray<UObject*>& ReceivedObjects = InOutMigratedData.ReceivedObjects;
1212 Объявляет — const TArray<FRemoteObjectId>& ReceivedObjectRemoteIds = InOutMigratedData.ReceivedObjectRemoteIds;
1214 Если (LocalServerId != MigrationContext.OwnerServerId)
1216   Перебор — for (UObject* ReceivedObject : ReceivedObjects)
1218     Вызывает MarkAsBorrowed(ReceivedObject)
1221 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1223   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PostMigrateObjects)
1225   Перебор — for (UObject* ReceivedObject : ReceivedObjects)
1227     Вызывает ReceivedObject->PostMigrate(MigrationContext)
1232 Если (MigrationContext.RemoteServerId == DatabaseId)
1235   Вызывает OnObjectsLoadedFromDiskDelegate.Broadcast(ReceivedObjects, ObjectData, MigrationContext)
1237 Иначе
1240   Вызывает OnObjectsReceivedDelegate.Broadcast(ReceivedObjects, ObjectData, MigrationContext)
1244 Перебор — for (UObject* ReceivedObject : ReceivedObjects)
1246   Вызывает UE::RemoteObject::Handle::ChangeOwnerServerId(ReceivedObject, MigrationContext.OwnerServerId)
1247   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1248     Вызывает ensureAlwaysMsgf(ReceivedObject->HasAnyInternalFlags(EInternalObjectFlags::Borrowed) == !UE::RemoteObject::Handle::IsOwned(ReceivedObject), TEXT("Object %s (%s) is %s owned but is %s borrowed"), *ReceivedObject->GetPathName(), *FRemoteObjectId(ReceivedObject).ToString(), UE::RemoteObject::Handle::IsOwned(ReceivedObject) ? TEXT("") : TEXT("not"), IsBorrowed(ReceivedObject) ? TEXT("") : TEXT("not"))
1259 Объявляет — FRemoteObjectId RootObjectRemoteId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(ReceivedObjects[0]);
1261 Объявляет — FRemoteObjectTransferQueue* TransferQueue = FRemoteObjectTransferQueue::Instance;
1262 Цикл — for (int32 RequestIndex = 0; RequestIndex < TransferQueue->GetRequestCount(); RequestIndex++)
1264   Объявляет — FRemoteObjectRequest* ExistingRequest = TransferQueue->GetRequestByIndex(RequestIndex);
1266   Перебор — for (FRemoteObjectId SubObjectId : ReceivedObjectRemoteIds)
1268     Если (FRemoteObjectId* ExistingCanonicalRootForSubObject = ExistingRequest->RequiredObjectsCanonicalRootByObjectID.Find(SubObjectId))
1270       Записывает в *ExistingCanonicalRootForSubObject значение RootObjectRemoteId
1275 Вызывает AutoRTFM::PopOnAbortHandler(&InOutMigratedData)
1276 Вызывает UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(FString::Format(TEXT("{0} {1} num objects: {2}"), { *ReceivedObjects[0]->GetName(), *RootObjectRemoteId.ToString(), ReceivedObjects.Num(),}))
1278 Объявляет — UObject* Result = ReceivedObjects[InOutMigratedData.RequestedObjectIndex];
1280 Записывает в InOutMigratedData.State значение EMigratedDataState::PostMigrated
1282 Вызывает checkf(ReceivedObjectRemoteIds.Contains(MigrationContext.ObjectId), TEXT("PeerId:%s requested object %s migration from PeerId:%s but received %s"), *FRemoteServerId::GetLocalServerId().ToString(), *MigrationContext.ObjectId.ToString(), *MigrationContext.RemoteServerId.ToString(), *UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Result).ToString())
1284 Вызывает checkf(MigrationContext.OwnerServerId == Handle::GetOwnerServerId(Result), TEXT("Expected owner id %s doesn't match post-deserialize owner: %s"), *MigrationContext.OwnerServerId.ToString(), *Handle::GetOwnerServerId(Result).ToString())
1286 Возвращает Result
```

<a id="sym-1246971"></a>

## UE::RemoteObject::Transfer::PostMigrateObjectsFromMigratedData::__anon6ebd8d5a0402

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1204 · function

```
UE::RemoteObject::Transfer::PostMigrateObjectsFromMigratedData::__anon6ebd8d5a0402()
```

Лямбда AST · строки 1204–1206

```
1203 Захват лямбды — []
1205 Вызывает UE::RemoteExecutor::OnRegionEndDelegate.ExecuteIfBound(TEXT("Abort"))
```

<a id="sym-1246972"></a>

## UE::RemoteObject::Transfer::MigrateObjectFromObjectData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1289 · function

```
UObject * UE::RemoteObject::Transfer::MigrateObjectFromObjectData(TRefCountPtr<FTransactionalMigrationData> MigratedData)
```

AST · строки 1289–1304

```
1291 Если (MigratedData->State != EMigratedDataState::Deserialized)
1293   Вызывает DeserializeObjectsFromMigratedData(*MigratedData)
1295 Иначе
1300   Вызывает check(AutoRTFM::IsClosed())
1301   Вызывает MigratedData->SetReceivedObjectsResidence(EResidence::Local)
1303 Возвращает PostMigrateObjectsFromMigratedData(*MigratedData)
```

<a id="sym-1246973"></a>

## UE::RemoteObject::Transfer::ResetMigratedData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1306 · function

```
void UE::RemoteObject::Transfer::ResetMigratedData(TRefCountPtr<FTransactionalMigrationData> MigratedData)
```

AST · строки 1306–1323

```
1308 Объявляет — using namespace UE::RemoteObject::Handle;
1309 Объявляет — using namespace UE::RemoteObject::Private;
1311 Вызывает checkf(MigratedData && MigratedData->Data.SerializedObjectHeaders.Num() > 0, TEXT("Trying to reset invalid migrated data"))
1312 Вызывает checkf(MigratedData->State != EMigratedDataState::Completed, TEXT("Trying to reset data that has already been fully PostMigrated"))
1313 Вызывает checkf(MigratedData->State == EMigratedDataState::PostMigrated, TEXT("Trying to reset data that has not yet been fully PostMigrated (state: %s)"), EnumToString(MigratedData->State))
1315 Перебор — for (FRemoteObjectId SerializedId : MigratedData->Data)
1317   Объявляет — FRemoteObjectStub* Stub = FindRemoteObjectStub(SerializedId);
1318   Вызывает checkf(Stub, TEXT("Resetting migrated data for %s but its stub does not exist"), *SerializedId.ToString())
1319   Вызывает checkf(Stub->MigratedData == MigratedData || !Stub->MigratedData, TEXT("Stub for serialized object id %s does not have the expected migrated object data"), *SerializedId.ToString())
1320   Записывает в Stub->MigratedData значение nullptr
1322 Записывает в MigratedData->State значение EMigratedDataState::Completed
```

<a id="sym-1246974"></a>

## UE::RemoteObject::Transfer::TransactionallyMigrateObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1325 · function

```
void UE::RemoteObject::Transfer::TransactionallyMigrateObjects(TRefCountPtr<FTransactionalMigrationData> MigratedData)
```

AST с фрагментами · строки 1325–1365

```
1327 Объявляет — using namespace UE::RemoteObject::Handle;
1328 Объявляет — using namespace UE::RemoteObject::Private;
1334 Если (MigratedData->State != EMigratedDataState::Completed)
1336   Вызывает SetTransactionallyPostMigratingObjects(true)
1337   Вызывает MigrateObjectFromObjectData(MigratedData)
1338   Вызывает SetTransactionallyPostMigratingObjects(false)
1340   Вызывает ResetMigratedData(MigratedData)
1342   Ветка препроцессора — #if DO_CHECK
1343     Перебор — for (FRemoteObjectId SerializedId : MigratedData->Data)
1345       Объявляет — FRemoteObjectStub* Stub = FindRemoteObjectStub(SerializedId);
1346       Вызывает checkf(Stub, TEXT("Object %s has been fully migrated but its stub does not exist"), *SerializedId.ToString())
1347       Вызывает checkf(Stub->ResidentServerId == FRemoteServerId::GetLocalServerId(), TEXT("Object %s has been fully migrated but its resident server is not local (%s)"), *SerializedId.ToString(), *Stub->ResidentServerId.ToString())
1348       Вызывает checkf(Stub->MigratedData == nullptr, TEXT("Stub for serialized object %s still has its migrated data stored even though the data has been fully deserialized"), *SerializedId.ToString())
1349       Объявляет — UObject* Object = StaticFindObjectFastInternal(SerializedId);
1350       Вызывает checkf(Object != nullptr, TEXT("Object %s has been migrated but its UObject does not exist locally"), *SerializedId.ToString())
1351       Вызывает checkf(GetResidence(Object) == EResidence::Local, TEXT("Object %s %s has been fully migrated but its residence is not Local (%s)"), *SerializedId.ToString(), *GetPathNameSafe(Object), EnumToString(GetResidence(Object)))
1355 Ветка препроцессора — #if DO_CHECK
1356   Операция — else { for (FRemoteObjectId SerializedId : MigratedData->Data) { FRemoteObjectStub* Stub = FindRemoteObjectStub(SerializedId); checkf(Stub->MigratedData != MigratedData, TEXT("Stub for serialized object %s still has its migrated data stored even though the data has been fully deserialized"), *SerializedId.ToString()); } }
```

<a id="sym-1246975"></a>

## UE::RemoteObject::Transfer::MigrateObjectFromRemoteServer

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1367 · function

```
void UE::RemoteObject::Transfer::MigrateObjectFromRemoteServer(FRemoteObjectId ObjectId,FRemoteServerId CurrentOwnerServerId)
```

AST с фрагментами · строки 1367–1453

```
1369 Объявляет — using namespace UE::RemoteObject::Handle;
1370 Объявляет — using namespace UE::RemoteObject::Private;
1372 Вызывает UE_LOGF(LogRemoteObject, Verbose, "Aborting transaction, server %ls needs obj id %ls from server %ls", *FRemoteServerId::GetLocalServerId().ToString(), *ObjectId.ToString(), *CurrentOwnerServerId.ToString())
1377 Объявляет — FRemoteObjectStub* Stub = FindRemoteObjectStub(ObjectId);
1378 Если (Stub && Stub->MigratedData)
1381   Вызывает TransactionallyMigrateObjects(Stub->MigratedData)
1382   Завершает вызов без значения
1385 Объявляет — FRemoteObjectTransferQueue* TransferQueue = FRemoteObjectTransferQueue::Instance;
1386 Ветка препроцессора — #if !UE_AUTORTFM
1388   Объявляет — FRemoteServerId LastKnownResidentServerId;
1389   Если (Stub)
1391     Записывает в LastKnownResidentServerId значение Stub->ResidentServerId
1393   Вызывает TransferQueue->SendRemoteObjectRequest(FRemoteWorkPriority(), ObjectId, LastKnownResidentServerId, FRemoteServerId::GetLocalServerId())
1395   Ветка препроцессора — #else
1396     Вызывает checkf(TransferQueue->ActiveRequest, TEXT("Attempting to access remote object %s but we are outside of a transaction"), *ObjectId.ToString())
1399     Операция — UE_AUTORTFM_OPEN { // check bInMultiServerCommit here to ensure the UsedObjects list doesn't 
		// accidentally mutate during the actual multi-server commit process
		if (!TransferQueue->bInMultiServerCommit && !TransferQueue->ActiveRequest->UsedObjects.Contains(ObjectId))
		{
			TransferQueue->ActiveRequest->UsedObjects.Add(ObjectId);

			OnObjectTouchedDelegate.Broadcast(TransferQueue->ActiveRequest->RequestId, ObjectId);
		}

		// add it to the active request's list of required objects bool bAlreadyAdded = false; TransferQueue->ActiveRequest->RequiredObjects.Add(ObjectId, &bAlreadyAdded)
1414     Если (!bAlreadyAdded)
1418       Цикл — for (int32 RequestIndex = 0; RequestIndex < TransferQueue->GetRequestCount(); RequestIndex++)
1420         Объявляет — FRemoteObjectRequest* ExistingRequest = TransferQueue->GetRequestByIndex(RequestIndex);
1422         Если (FRemoteObjectId* FoundRequiredRemoteObjectID = ExistingRequest->RequiredObjects.Find(ObjectId))
1424           Объявляет — FRemoteObjectId* CanonicalRootObjectId = ExistingRequest->RequiredObjectsCanonicalRootByObjectID.Find(*FoundRequiredRemoteObjectID);
1426           Если (CanonicalRootObjectId)
1428             Вызывает TransferQueue->ActiveRequest->RequiredObjectsCanonicalRootByObjectID.Add(ObjectId, *CanonicalRootObjectId)
1429             Вызывает TransferQueue->ActiveRequest->RequiredObjectsCanonicalRoots.Add(*CanonicalRootObjectId)
1430             Выходит из ближайшего цикла или switch — break;
1436     Если (UE_LOG_ACTIVE(LogRemoteObject, VeryVerbose))
1438       Объявляет — ANSICHAR HumanReadableString[8192] = { 0 };
1439       Объявляет — constexpr int32 SkipNumCalls = 5;
1440       Вызывает FGenericPlatformStackWalk::StackWalkAndDump(HumanReadableString, sizeof(HumanReadableString), SkipNumCalls)
1441       Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "Callstack: %s", HumanReadableString)
1443     Фрагмент с неоднозначным синтаксисом — }
1443     Операция — ;
1448     Вызывает UE::RemoteExecutor::AbortTransactionRequiresDependencies( FString::Format(TEXT("object {0} required from server {1}"), {*ObjectId.ToString(), *CurrentOwnerServerId.ToString()}))
```

<a id="sym-1246976"></a>

## UE::RemoteObject::Transfer::TouchResidentObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1455 · function

```
void UE::RemoteObject::Transfer::TouchResidentObject(UObject * Object)
```

AST с фрагментами · строки 1455–1495

```
1457 Объявляет — using namespace UE::RemoteObject::Serialization;
1459 Если (!Object)
1461   Завершает вызов без значения
1464 Объявляет — FRemoteObjectTransferQueue* TransferQueue = FRemoteObjectTransferQueue::Instance;
1466 Если (!TransferQueue)
1468   Завершает вызов без значения
1473 Если (TransferQueue->bInMultiServerCommit)
1475   Завершает вызов без значения
1478 Если (AutoRTFM::IsClosed() && TransferQueue->ActiveRequest)
1480   Операция — UE_AUTORTFM_OPEN { const FRemoteObjectId ObjectId(Object)
1484   Объявляет — bool bAlreadyInUsedObjectsList = false;
1485   Вызывает TransferQueue->ActiveRequest->UsedObjects.Add(ObjectId, &bAlreadyInUsedObjectsList)
1487   Если (!bAlreadyInUsedObjectsList)
1489     Вызывает OnObjectTouchedDelegate.Broadcast(TransferQueue->ActiveRequest->RequestId, ObjectId)
1492   Записывает в TransferQueue->ActiveRequest->NewRequiredObject значение ObjectId
1493 Операция — ;
```

<a id="sym-1246977"></a>

## UE::RemoteObject::Transfer::TransferObjectOwnershipToRemoteServer

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1497 · function

```
void UE::RemoteObject::Transfer::TransferObjectOwnershipToRemoteServer(UObject * Object,FRemoteServerId DestinationServerId)
```

AST · строки 1497–1572

```
1499 Объявляет — using namespace UE::RemoteObject::Serialization;
1500 Объявляет — using namespace UE::RemoteObject::Private;
1502 Вызывает check(!AutoRTFM::IsClosed())
1504 Объявляет — FRemoteObjectId ObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Object);
1507 Объявляет — UObject* const RootObject = FindCanonicalRootObjectForSerialization(Object);
1508 Объявляет — const FRemoteObjectId CanonicalRootObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(RootObject);
1511 Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = ObjectId, .RemoteServerId = DestinationServerId, .OwnerServerId = DestinationServerId, .MigrationSide = EObjectMigrationSide::Send };
1517 Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(MigrationContext);
1519 Вызывает UE_LOGF(LogRemoteObject, Verbose, "TransferObjectOwnershipToRemoteServer %ls (%ls) root %ls (%ls) to %ls", *ObjectId.ToString(), *Object->GetName(), *CanonicalRootObjectId.ToString(), *RootObject->GetName(), *DestinationServerId.ToString())
1527 Объявляет — TSet<UObject*> SentObjects;
1528 Объявляет — TSet<UObject*> ReferencedObjects;
1529 Объявляет — FRemoteObjectData ObjectData = SerializeObjectData(Object, SentObjects, ReferencedObjects, &MigrationContext);
1530 Вызывает MigrationContext.CacheObjectStatus(ObjectData)
1532 Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TransferObjectOwnershipToRemoteServer %ls serialization complete (%d bytes)", *ObjectId.ToString(), ObjectData.GetNumBytes())
1536 Перебор — for (UObject* RO : ReferencedObjects)
1538   Вызывает MarkAsRemoteReference(RO)
1541 Перебор — for (UObject* SO : SentObjects)
1543   Объявляет — FRemoteObjectId SubObjectId = UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(SO);
1544   Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "TransferObjectOwnershipToRemoteServer %ls sent subobject : %ls (%ls)", *ObjectId.ToString(), *SubObjectId.ToString(), *GetNameSafe(SO))
1550 Объявляет — FMigrateSendParams SendRemoteObjectParams = { .MigrationContext = MigrationContext, .ObjectData = ObjectData };
1551 Вызывает FRemoteObjectTransferQueue::Instance->SendRemoteObject(SendRemoteObjectParams)
1553 Вызывает checkf(SentObjects.Num() > 0, TEXT("PeerId:%s unable to migrate object %s to PeerId:%s"), *FRemoteServerId::GetLocalServerId().ToString(), *UE::CoreUObject::Private::FObjectHandleUtils::GetRemoteId(Object).ToString(), *DestinationServerId.ToString())
1558 Объявляет — FUnsafeToMigrateScope UnsafeToMigrateScope;
1561 Вызывает OnObjectsSentDelegate.Broadcast(ObjectPtrWrap(SentObjects), ObjectData, MigrationContext)
1563 Перебор — for (UObject* SentObject : SentObjects)
1565   Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1566     Вызывает SentObject->PostMigrate(MigrationContext)
1568   Вызывает SetResidence(SentObject, EResidence::Remote, DestinationServerId)
1569   Вызывает UE::RemoteObject::Handle::ChangeOwnerServerId(SentObject, DestinationServerId)
```

<a id="sym-1246978"></a>

## UE::RemoteObject::Transfer::RegisterSharedObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1574 · function

```
void UE::RemoteObject::Transfer::RegisterSharedObject(UObject * Object)
```

Передаёт управление UE::RemoteObject::Private::RegisterSharedObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 1574–1577

```
1576 Вызывает UE::RemoteObject::Private::RegisterSharedObject(Object)
```

<a id="sym-1246979"></a>

## UE::RemoteObject::Transfer::RegisterRemoteObjectId

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1579 · function

```
void UE::RemoteObject::Transfer::RegisterRemoteObjectId(FRemoteObjectId Id,FRemoteServerId ResidentServerId)
```

AST · строки 1579–1589

```
1581 Объявляет — using namespace UE::RemoteObject::Private;
1583 Если (!FindRemoteObjectStub(Id))
1587   Вызывает FindOrAddRemoteObjectStub(Id, ResidentServerId)
```

<a id="sym-1246980"></a>

## UE::RemoteObject::Transfer::GetAllBorrowedObjects

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1591 · function

```
void UE::RemoteObject::Transfer::GetAllBorrowedObjects(TArray<FRemoteObjectId> & OutBorrowedObjectIds)
```

AST · строки 1591–1603

```
1593 Объявляет — FRemoteObjectTransferQueue* TransferQueue = FRemoteObjectTransferQueue::Instance;
1594 Вызывает check(TransferQueue->ActiveRequest)
1596 Перебор — for (const FRemoteObjectId& Id : TransferQueue->ActiveRequest->UsedObjects)
1598   Если (!UE::RemoteObject::Handle::IsOwned(Id))
1600     Вызывает OutBorrowedObjectIds.Add(Id)
```

<a id="sym-1246981"></a>

## UE::RemoteObject::Transfer::MigrateObjectToRemoteServer

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1605 · function

```
void UE::RemoteObject::Transfer::MigrateObjectToRemoteServer(FRemoteObjectId ObjectId,FRemoteServerId DestinationServerId)
```

AST · строки 1605–1609

```
1607 Объявляет — FRemoteWorkPriority RootWorkPriority = UE::RemoteExecutor::CreateRootWorkPriority();
1608 Вызывает MigrateObjectToRemoteServerWithExplicitPriority(RootWorkPriority, ObjectId, DestinationServerId)
```

<a id="sym-1246982"></a>

## UE::RemoteObject::Transfer::MigrateObjectToRemoteServerWithExplicitPriority

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1611 · function

```
void UE::RemoteObject::Transfer::MigrateObjectToRemoteServerWithExplicitPriority(FRemoteWorkPriority RequestPriority,FRemoteObjectId ObjectId,FRemoteServerId DestinationServerId)
```

Передаёт управление FRemoteObjectTransferQueue::Instance->RequestObjectMigration с аргументами RequestPriority, ObjectId, DestinationServerId. Сам вызов записан как отдельная инструкция.

AST · строки 1611–1614

```
1613 Вызывает FRemoteObjectTransferQueue::Instance->RequestObjectMigration(RequestPriority, ObjectId, DestinationServerId)
```

<a id="sym-1246983"></a>

## UE::RemoteObject::Transfer::ReturnObjectDataToOwnedServers

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1616 · function

```
int32 UE::RemoteObject::Transfer::ReturnObjectDataToOwnedServers()
```

AST · строки 1616–1642

```
1618 Объявляет — using namespace UE::RemoteObject::Handle;
1619 Объявляет — using namespace UE::RemoteObject::Private;
1621 Объявляет — int32 NumReturnedObjects = 0;
1623 Если (GTransactionalMigration)
1625   Вызывает ForEachStubWithMigratedData([&NumReturnedObjects](FRemoteObjectStub* Stub) { if (Stub->OwningServerId != FRemoteServerId::GetLocalServerId()) { checkf(Stub->MigratedData, TEXT("Iterating over all stubs with migrated data but the stub for %s is not referencing any migrated data"), *Stub->Id.ToString()); FRemoteObjectId MigratedDataRootId = Stub->MigratedData->Data.GetRootSerializedObjectId(); if (Stub->Id == MigratedDataRootId) { MigrateObjectToRemoteServer(Stub->Id, Stub->OwningServerId); NumReturnedObjects++; } } return true; })
1641 Возвращает NumReturnedObjects
```

<a id="sym-1246984"></a>

## UE::RemoteObject::Transfer::ReturnObjectDataToOwnedServers::__anon6ebd8d5a0502

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1626 · function

```
UE::RemoteObject::Transfer::ReturnObjectDataToOwnedServers::__anon6ebd8d5a0502(FRemoteObjectStub* Stub)
```

Лямбда AST · строки 1626–1638

```
1625 Захват лямбды — [&NumReturnedObjects]
1627 Если (Stub->OwningServerId != FRemoteServerId::GetLocalServerId())
1629   Вызывает checkf(Stub->MigratedData, TEXT("Iterating over all stubs with migrated data but the stub for %s is not referencing any migrated data"), *Stub->Id.ToString())
1630   Объявляет — FRemoteObjectId MigratedDataRootId = Stub->MigratedData->Data.GetRootSerializedObjectId();
1631   Если (Stub->Id == MigratedDataRootId)
1633     Вызывает MigrateObjectToRemoteServer(Stub->Id, Stub->OwningServerId)
1634     Операция — NumReturnedObjects++
1637 Возвращает true
```

<a id="sym-1246985"></a>

## UE::RemoteObject::Transfer::OnObjectDataReceived

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1644 · function

```
void UE::RemoteObject::Transfer::OnObjectDataReceived(FRemoteServerId OwnerServerId,FRemoteObjectId ObjectId,FRemoteServerId RemoteServerId,FRemoteObjectData & Data)
```

AST · строки 1644–1658

```
1646 Вызывает check(!AutoRTFM::IsClosed())
1648 Объявляет — FUObjectMigrationContext MigrationContext { .ObjectId = ObjectId, .RemoteServerId = RemoteServerId, .OwnerServerId = OwnerServerId, .MigrationSide = EObjectMigrationSide::Receive };
1654 Вызывает MigrationContext.CacheObjectStatus(Data)
1655 Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(MigrationContext);
1657 Вызывает FRemoteObjectTransferQueue::Instance->FulfillReceiveRequest(Data, MigrationContext)
```

<a id="sym-1246986"></a>

## UE::RemoteObject::Transfer::OnObjectDataDenied

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1660 · function

```
void UE::RemoteObject::Transfer::OnObjectDataDenied(FRemoteObjectId ObjectId,FRemoteServerId RemoteServerId)
```

AST · строки 1660–1664

```
1662 Вызывает check(!AutoRTFM::IsClosed())
1663 Вызывает FRemoteObjectTransferQueue::Instance->DenyReceiveRequest(ObjectId)
```

<a id="sym-1246987"></a>

## UE::RemoteObject::Transfer::InitRemoteObjectTransfer

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1666 · function

```
void UE::RemoteObject::Transfer::InitRemoteObjectTransfer(FRemoteExecutor * Executor)
```

AST · строки 1666–1671

```
1668 Объявляет — FRemoteObjectTransferQueue* Queue = new FRemoteObjectTransferQueue();
1669 Записывает в FRemoteObjectTransferQueue::Instance значение Queue
1670 Вызывает UE::RemoteExecutor::RegisterRemoteSubsystem(Executor, Queue)
```

<a id="sym-1246988"></a>

## UE::RemoteObject::Transfer::Private::GetOutermostUnreachableRootObject

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1678 · function

```
UObject * UE::RemoteObject::Transfer::Private::GetOutermostUnreachableRootObject(UObject * Object)
```

AST · строки 1678–1701

```
1680 Объявляет — UObject* OutermostUnreachableObject = Object;
1681 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1682   Цикл — for (UObject* Outer = Object->GetOuter(); Outer; Outer = Outer->GetOuter())
1684     Объявляет — FUObjectItem* OuterItem = GUObjectArray.ObjectToObjectItem(Outer);
1685     Если (OuterItem->HasAllFlags(EInternalObjectFlags::Unreachable))
1687       Записывает в OutermostUnreachableObject значение Outer
1688       Если (OutermostUnreachableObject->IsMigrationRoot())
1691         Выходит из ближайшего цикла или switch — break;
1694     Иначе
1696       Выходит из ближайшего цикла или switch — break;
1700 Возвращает OutermostUnreachableObject
```

<a id="sym-1246989"></a>

## UE::RemoteObject::Transfer::Private::StoreObjectToDatabase

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1703 · function

```
void UE::RemoteObject::Transfer::Private::StoreObjectToDatabase(UObject * Object,FRemoteObjectId ObjectId)
```

AST · строки 1703–1804

```
1705 Объявляет — using namespace UE::RemoteObject::Serialization;
1706 Объявляет — using namespace UE::RemoteObject::Private;
1707 Объявляет — using namespace UE::RemoteObject::Transfer;
1708 Объявляет — using namespace UE::RemoteObject::Handle;
1710 Объявляет — FRemoteServerId LocalServerId = FRemoteServerId::GetLocalServerId();
1711 Объявляет — FRemoteServerId OwnerServerId = UE::RemoteObject::Handle::GetOwnerServerId(Object);
1712 Если (LocalServerId != OwnerServerId)
1715   Объявляет — EResidence Residence = GetResidence(Object);
1716   Если (Residence == EResidence::Remote)
1718     Завершает вызов без значения
1723   Вызывает ensureMsgf(false, TEXT("%hs was about to store non-locally-owned Object %s (residence: %d) to Server %s's Database; making it remote instead"), __func__, *GetNameSafe(Object), int32{EnumToUnderlyingType(Residence)}, *LocalServerId.ToString())
1724   Вызывает SetResidence(Object, EResidence::Remote, OwnerServerId)
1725   Завершает вызов без значения
1728 Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "Storing %ls %ls to database", *ObjectId.ToString(), *GetPathNameSafe(Object))
1729 Тело цикла — do
1739   Объявляет — UObject* OutermostUnreachableObject = GetOutermostUnreachableRootObject(Object);
1741   Объявляет — TSet<UObject*> SentObjects;
1742   Объявляет — TSet<UObject*> ReferencedObjects;
1745   Объявляет — FRemoteObjectId RootObjectId = FRemoteObjectId { OutermostUnreachableObject };
1749   Объявляет — FUObjectMigrationContext StoreToDatabaseContext { .ObjectId = RootObjectId, .RemoteServerId = DatabaseId, .OwnerServerId = DatabaseId, .MigrationSide = EObjectMigrationSide::Send };
1755   Объявляет — FScopedObjectMigrationContext ScopedMigrationContext(StoreToDatabaseContext);
1759   Объявляет — FRemoteObjectData ObjectData = SerializeObjectData(OutermostUnreachableObject, SentObjects, ReferencedObjects, &StoreToDatabaseContext, ERemoteObjectSerializationFlags::SkipCanonicalRootSearch);
1760   Ветка препроцессора — #if DO_CHECK
1762     Перебор — for (UObject* SentObject : SentObjects)
1764       Объявляет — FRemoteObjectId SentObjectId(SentObject);
1765       Если (FRemoteObjectStub* Stub = FindRemoteObjectStub(SentObjectId))
1767         Вызывает checkf(GetResidence(SentObject) != EResidence::Remote, TEXT("Double store to database for %s (%s)? Object is remote on server %s"), //-V547 *SentObjectId.ToString(ERemoteIdToStringVerbosity::Id), *GetPathNameSafe(SentObject), *Stub->ResidentServerId.ToString())
1772       Вызывает UE_LOGF(LogRemoteObject, VeryVerbose, "\tStored %ls %ls to database", *SentObjectId.ToString(), *GetPathNameSafe(SentObject))
1776   Объявляет — const FMigrateSendParams Params { .MigrationContext = StoreToDatabaseContext, .ObjectData = ObjectData };
1777   Вызывает StoreRemoteObjectDataDelegate.Execute(Params)
1780   Вызывает UE::RemoteObject::Transfer::OnObjectsSavedToDiskDelegate.Broadcast(SentObjects, Params.ObjectData, StoreToDatabaseContext)
1783   Вызывает checkf(SentObjects.Num() > 0, TEXT("PeerId:%s unable to store object %s to DatabaseId:%s"), *FRemoteServerId::GetLocalServerId().ToString(), *ObjectId.ToString(), *DatabaseId.ToString())
1785   Перебор — for (UObject* ReferencedObject : ReferencedObjects)
1787     Вызывает MarkAsRemoteReference(ReferencedObject)
1791   Перебор — for (UObject* SentObject : SentObjects)
1793     Вызывает SetResidence(SentObject, EResidence::Remote, DatabaseId)
1800   Вызывает checkf(!IsRemoteReference(Object) || OutermostUnreachableObject != Object, TEXT("PeerId:%s failed to store %s to database"), *FRemoteServerId::GetLocalServerId().ToString(), *Object->GetPathName())
1729 Условие продолжения — (IsRemoteReference(Object))
```

<a id="sym-1246990"></a>

## UE::RemoteObject::Transfer::Private::StoreUnreachableRemoteObjectsToDatabase

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1806 · function

```
void UE::RemoteObject::Transfer::Private::StoreUnreachableRemoteObjectsToDatabase(const TArrayView<FUObjectItem * > & UnreachableObjects)
```

AST · строки 1806–1831

```
1808 Объявляет — TGuardValue<bool> GuardAllowUnreachableObjects(GAllowGetObjectsReturnUnreachableObjects, true);
1810 Перебор — for (const FUObjectItem* ObjectItem : UnreachableObjects)
1812   Если (ObjectItem->HasAnyFlags(EInternalObjectFlags::RemoteReference) && !ObjectItem->HasAnyFlags(EInternalObjectFlags::Remote))
1814     Объявляет — FRemoteObjectId ObjectItemId;
1815     Объявляет — UObject* Object = (UObject*)ObjectItem->GetObject();
1816     Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1818       Записывает в ObjectItemId значение ObjectItem->GetRemoteId()
1820     Если (ObjectItemId.IsAsset())
1823       Вызывает UE::RemoteObject::Private::StoreAssetPath(Object)
1825     Иначе
1827       Вызывает StoreObjectToDatabase(Object, ObjectItemId)
```

<a id="sym-1246991"></a>

## EnumToString

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1835 · function

```
const TCHAR * EnumToString(EMigratedDataState InState)
```

AST · строки 1835–1854

```
1837 Выбор ветви — switch (InState)
1839   Ветка EMigratedDataState::Uninitialized
1840     Возвращает TEXT("Uninitialized")
1841   Ветка EMigratedDataState::Received
1842     Возвращает TEXT("Received")
1843   Ветка EMigratedDataState::Deserialized
1844     Возвращает TEXT("Deserialized")
1845   Ветка EMigratedDataState::PostMigrated
1846     Возвращает TEXT("PostMigrated")
1847   Ветка EMigratedDataState::Completed
1848     Возвращает TEXT("Completed")
1849   Ветка default
1850     Вызывает checkf(false, TEXT("EnumToString: Unknown EMigratedDataState"))
1851     Выходит из ближайшего цикла или switch — break;
1852 Операция — ;
1853 Возвращает TEXT("")
```

<a id="sym-1246992"></a>

## FTransactionalMigrationData::FTransactionalMigrationData

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1856 · function

```
FTransactionalMigrationData::FTransactionalMigrationData(FRemoteObjectData & InData,FUObjectMigrationContext & InContext)
```

AST · строки 1856–1861

```
1858 Записывает в Data значение MoveTemp(InData)
1859 Записывает в Context значение MoveTemp(InContext)
1860 Записывает в State значение EMigratedDataState::Received
```

<a id="sym-1246993"></a>

## FTransactionalMigrationData::SetReceivedObjectsResidence

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1863 · function

```
void FTransactionalMigrationData::SetReceivedObjectsResidence(EResidence Residence)
```

AST · строки 1863–1882

```
1865 Объявляет — using namespace UE::RemoteObject::Handle;
1866 Объявляет — using namespace UE::RemoteObject::Private;
1868 Вызывает checkf(State == EMigratedDataState::Deserialized, TEXT("Received objects residence can only be set when migrated data state is Deserialized"))
1869 Вызывает checkf(Residence == EResidence::Local || Residence == EResidence::LocalNotReady, TEXT("Migrated object data can only set %s or %s residence (requested: %s)"), EnumToString(EResidence::Local), EnumToString(EResidence::LocalNotReady), EnumToString(Residence))
1871 Объявляет — FTransactionalMigrationData* DataToSet = (Residence == EResidence::LocalNotReady ? this : nullptr);
1872 Цикл — for (int32 DeserializedObjectIndex = 0; DeserializedObjectIndex < ReceivedObjects.Num(); ++DeserializedObjectIndex)
1874   Объявляет — UObject* DeserializedObject = ReceivedObjects[DeserializedObjectIndex];
1875   Объявляет — FRemoteObjectId DeserializedObjectId = ReceivedObjectRemoteIds[DeserializedObjectIndex];
1876   Вызывает checkf(DeserializedObjectId == FRemoteObjectId(DeserializedObject), TEXT("Object id (%s) does not match the respective ReceivedObjectRemoteId (%s)"), *FRemoteObjectId(DeserializedObject).ToString(), *DeserializedObjectId.ToString())
1877   Объявляет — FRemoteObjectStub* Stub = FindRemoteObjectStub(DeserializedObjectId);
1878   Вызывает checkf(Stub, TEXT("Stub for deserialized object %s found!"), *DeserializedObjectId.ToString())
1879   Записывает в Stub->MigratedData значение DataToSet
1880   Вызывает SetResidence(DeserializedObject, Residence, FRemoteServerId::GetLocalServerId())
```

<a id="sym-1246994"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1884 · function

```
FRemoteObjectReference::FRemoteObjectReference(const FObjectPtr & Ptr)
```

AST · строки 1884–1898

```
1886 Записывает в ObjectId значение Ptr.GetRemoteId()
1887 Если (ObjectId.IsValid())
1889   Если (Ptr.GetResidence() != EResidence::Remote)
1891     Записывает в ServerId значение FRemoteServerId::GetLocalServerId()
1893   Иначе
1893     Если (UE::RemoteObject::Handle::FRemoteObjectStub* Stub = UE::RemoteObject::Private::FindRemoteObjectStub(ObjectId))
1895       Записывает в ServerId значение Stub->ResidentServerId
```

<a id="sym-1246995"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1900 · function

```
FRemoteObjectReference::FRemoteObjectReference(const FWeakObjectPtr & WeakPtr)
```

Границы Ctags · строки 1900–1905

```
1904 Пустое тело функции.
```

<a id="sym-1246996"></a>

## FRemoteObjectReference::ToObjectPtr

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1907 · function

```
FObjectPtr FRemoteObjectReference::ToObjectPtr() const
```

Возвращает результат FObjectPtr с аргументами ObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1907–1910

```
1909 Возвращает FObjectPtr(ObjectId)
```

<a id="sym-1246997"></a>

## FRemoteObjectReference::ToWeakPtr

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1912 · function

```
FWeakObjectPtr FRemoteObjectReference::ToWeakPtr() const
```

AST · строки 1912–1919

```
1914 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
1915   Возвращает FWeakObjectPtr(ObjectId)
1916   Ветка препроцессора — #else
1917     Возвращает FWeakObjectPtr()
```

<a id="sym-1246998"></a>

## FRemoteObjectReference::Resolve

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1921 · function

```
UObject * FRemoteObjectReference::Resolve() const
```

AST · строки 1921–1924

```
1923 Возвращает ToObjectPtr().Get()
```

<a id="sym-1246999"></a>

## FRemoteObjectReference::NetSerialize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1926 · function

```
bool FRemoteObjectReference::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1926–1964

```
1928 Объявляет — using namespace UE::RemoteObject::Serialization;
1929 Объявляет — using namespace UE::RemoteObject::Private;
1932 Вызывает Serialize(Ar)
1935 Объявляет — FRemoteObjectPathName PathName;
1936 Если (Ar.IsSaving() && ObjectId.IsValid() && IsRemoteObjectSystemCompiledInAndInitialized())
1938   Если (UObject* ExistingObject = StaticFindObjectFastInternal(ObjectId))
1940     Вызывает UE::RemoteObject::Private::RegisterSharedObject(ExistingObject)
1941     Записывает в PathName значение FRemoteObjectPathName(ExistingObject)
1945 Операция — Ar << PathName
1947 Если (Ar.IsLoading() && PathName.Num() && IsRemoteObjectSystemCompiledInAndInitialized())
1952   Объявляет — UObject* ExistingObject = StaticFindObjectFastInternal(ObjectId);
1953   Если (!ExistingObject && (ObjectId.IsAsset() || ObjectId.IsLocal()))
1955     Записывает в ExistingObject значение PathName.Resolve()
1956     Если (ExistingObject)
1958       Записывает в ObjectId значение FRemoteObjectId(ExistingObject)
1962 Записывает в bOutSuccess значение true
1963 Возвращает bOutSuccess
```

<a id="sym-1247000"></a>

## FRemoteObjectReference::NetDequantize

Source/Runtime/CoreUObject/Private/UObject/RemoteObjectTransfer.cpp, строка 1966 · function

```
void FRemoteObjectReference::NetDequantize(FRemoteObjectId InObjectId,FRemoteServerId InServerId,const FRemoteObjectPathName & InPath)
```

AST · строки 1966–1994

```
1968 Объявляет — using namespace UE::RemoteObject::Transfer;
1969 Объявляет — using namespace UE::RemoteObject::Private;
1971 Записывает в ObjectId значение InObjectId
1972 Записывает в ServerId значение InServerId
1974 Если (IsRemoteObjectSystemCompiledInAndInitialized())
1976   Вызывает RegisterRemoteObjectId(ObjectId, ServerId)
1978   Если (InPath.Num())
1983     Объявляет — UObject* ExistingObject = StaticFindObjectFastInternal(ObjectId);
1984     Если (!ExistingObject && (ObjectId.IsAsset() || ObjectId.IsLocal()))
1986       Записывает в ExistingObject значение InPath.Resolve()
1987       Если (ExistingObject)
1989         Записывает в ObjectId значение FRemoteObjectId(ExistingObject)
```

