# Записи 135001–136000

[По модулям](README.md) · [Предыдущий том](symbols-0135.md) · [Следующий том](symbols-0137.md)

<a id="sym-135001"></a>

## FDataflowToolNodeSnapshotSetCustomization::RefreshListItems

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 362 · function

```
void FDataflowToolNodeSnapshotSetCustomization::RefreshListItems()
```

AST · строки 362–379

```
364 Вызывает ListItems.Reset()
365 Если (ArrayHandle.IsValid())
367   Объявляет — uint32 NumElements = 0;
368   Вызывает ArrayHandle->AsArray()->GetNumElements(NumElements)
371   Если (NumElements > 0)
373     Цикл — for (int32 Index = (NumElements - 1); Index >= 0; --Index)
375       Вызывает ListItems.Add(ArrayHandle->AsArray()->GetElement(Index))
```

<a id="sym-135002"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 381 · function

```
TSharedRef<ITableRow> FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow(FSnapshotItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 381–414

```
385 Возвращает SNew(STableRow<FSnapshotItemPtr>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .MinWidth(16.f) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .Image_Lambda([this, Item]() -> const FSlateBrush* { const bool bIsActiveSnapshot = IsActiveSnapshot(Item); return bIsActiveSnapshot ? FAppStyle::GetBrush("Symbols.Check") : nullptr; }) .ColorAndOpacity(FColor::Green) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .FillWidth(1.0) .Padding(0.f, 0.f, 4.f, 0.f) [ FDataflowToolNodeSnapshotCustomization::BuildWidget(Item.ToSharedRef()) ] ]
```

<a id="sym-135003"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow::__anon25d6d8340e02

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 398 · function

```
const FSlateBrush * FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow::__anon25d6d8340e02()
```

Лямбда AST · строки 398–401

```
397 Захват лямбды — [this, Item]
399 Объявляет — const bool bIsActiveSnapshot = IsActiveSnapshot(Item);
400 Возвращает bIsActiveSnapshot ? FAppStyle::GetBrush("Symbols.Check") : nullptr
```

<a id="sym-135004"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnSelectionChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 416 · function

```
void FDataflowToolNodeSnapshotSetCustomization::OnSelectionChanged(FSnapshotItemPtr Item,ESelectInfo::Type SelectInfo)
```

Выполняет присваивание SelectedItem из Item. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 416–421

```
420 Записывает в SelectedItem значение Item
```

<a id="sym-135005"></a>

## FDataflowToolNodeSnapshotSetCustomization::GetHeaderText

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.cpp, строка 423 · function

```
FText FDataflowToolNodeSnapshotSetCustomization::GetHeaderText() const
```

AST · строки 423–428

```
425 Возвращает FText::Format( LOCTEXT("SnapshotCount", "{0} snapshot(s)"), FText::AsNumber(ListItems.Num()))
```

<a id="sym-135006"></a>

## FDataflowToolNodeSnapshotCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDataflowToolNodeSnapshotCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0135.md#sym-134978)

<a id="sym-135007"></a>

## FDataflowToolNodeSnapshotCustomization::BuildWidget

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 17 · prototype

```
TSharedRef<SWidget> FDataflowToolNodeSnapshotCustomization::BuildWidget(TSharedRef<IPropertyHandle> SnapshotHandle)
```

[Разбор связанной реализации](symbols-0135.md#sym-134980)

Комментарий исходника

```
Reusable — call this anywhere you have a handle to a snapshot element
```

<a id="sym-135008"></a>

## FDataflowToolNodeSnapshotCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 19 · prototype

```
void FDataflowToolNodeSnapshotCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0135.md#sym-134979)

<a id="sym-135009"></a>

## FDataflowToolNodeSnapshotCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 24 · function

```
void FDataflowToolNodeSnapshotCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 24–29

```
28 Пустое тело функции.
```

<a id="sym-135010"></a>

## FDataflowToolNodeSnapshotSetCustomization::MakeInstance

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 35 · prototype

```
TSharedRef<IPropertyTypeCustomization> FDataflowToolNodeSnapshotSetCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0135.md#sym-134989)

<a id="sym-135011"></a>

## FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 37 · prototype

```
void FDataflowToolNodeSnapshotSetCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0135.md#sym-134990)

<a id="sym-135012"></a>

## FDataflowToolNodeSnapshotSetCustomization::CustomizeChildren

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 42 · prototype

```
void FDataflowToolNodeSnapshotSetCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0135.md#sym-134993)

<a id="sym-135013"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 57 · prototype

```
TSharedPtr<SWidget> FDataflowToolNodeSnapshotSetCustomization::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0135.md#sym-134996)

<a id="sym-135014"></a>

## FDataflowToolNodeSnapshotSetCustomization::RefreshView

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 58 · prototype

```
void FDataflowToolNodeSnapshotSetCustomization::RefreshView()
```

[Разбор связанной реализации](symbols-0135.md#sym-135000)

<a id="sym-135015"></a>

## FDataflowToolNodeSnapshotSetCustomization::RefreshListItems

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 59 · prototype

```
void FDataflowToolNodeSnapshotSetCustomization::RefreshListItems()
```

[Разбор связанной реализации](symbols-0136.md#sym-135001)

<a id="sym-135016"></a>

## FDataflowToolNodeSnapshotSetCustomization::GetSnapshotIndex

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 60 · prototype

```
int32 FDataflowToolNodeSnapshotSetCustomization::GetSnapshotIndex(const FSnapshotItemPtr & Item) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134994)

<a id="sym-135017"></a>

## FDataflowToolNodeSnapshotSetCustomization::IsActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 61 · prototype

```
bool FDataflowToolNodeSnapshotSetCustomization::IsActiveSnapshot(const FSnapshotItemPtr & Item) const
```

[Разбор связанной реализации](symbols-0135.md#sym-134995)

<a id="sym-135018"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 63 · prototype

```
TSharedRef<ITableRow> FDataflowToolNodeSnapshotSetCustomization::OnGenerateRow(FSnapshotItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0136.md#sym-135002)

<a id="sym-135019"></a>

## FDataflowToolNodeSnapshotSetCustomization::OnSelectionChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 67 · prototype

```
void FDataflowToolNodeSnapshotSetCustomization::OnSelectionChanged(FSnapshotItemPtr Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0136.md#sym-135004)

<a id="sym-135020"></a>

## FDataflowToolNodeSnapshotSetCustomization::GetHeaderText

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Customization/DataflowToolNodeSnapshotCustomization.h, строка 71 · prototype

```
FText FDataflowToolNodeSnapshotSetCustomization::GetHeaderText() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135005)

<a id="sym-135021"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::FDataflowCollectionAddScalarVertexPropertyNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 22 · function

```
FDataflowCollectionAddScalarVertexPropertyNode::FDataflowCollectionAddScalarVertexPropertyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 22–29

```
23 Инициализирует — : FDataflowVertexAttributeEditableNode(InParam, InGuid)
25 Вызывает RegisterInputConnection(&Collection)
26 Вызывает RegisterInputConnection(&AttributeKey)
27 Вызывает RegisterOutputConnection(&Collection, &Collection)
28 Вызывает RegisterOutputConnection(&AttributeKey, &AttributeKey)
```

<a id="sym-135022"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 31 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowCollectionAddScalarVertexPropertyNode::GetRenderParametersImpl() const
```

AST · строки 31–34

```
33 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetRenderingParameters(TargetGroup.Name)
```

<a id="sym-135023"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 36 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 36–91

```
38 Объявляет — using namespace UE::Dataflow;
41 Объявляет — FCollectionAttributeKey Key = GetWeightAttributeKey(Context);
43 Если (Out->IsA<FManagedArrayCollection>(&Collection))
46   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
48   Если (!InCollection.HasGroup(FName(*Key.Group)))
50     Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("MissingVertexGroup", "Vertex Group [%s] could not be found in the collection, check the collection or select a different vertex group"), FText::FromString(Key.Group));
51     Вызывает Context.Error(ErrorMessage, this, Out)
53   Иначе
55     Если (!Key.Attribute.IsEmpty())
57       Объявляет — const FName InName(Key.Attribute);
58       Объявляет — const FName InGroup(Key.Group);
59       Объявляет — TManagedArray<float>& ScalarWeights = InCollection.AddAttribute<float>(InName, InGroup);
61       Объявляет — TArray<float> StoredWeights;
62       Вызывает StoredWeights.SetNumZeroed(ScalarWeights.Num())
63       Вызывает GetWeightsFromActiveSnapshot(InCollection, InGroup, StoredWeights)
65       Если (StoredWeights.Num() > 0 && StoredWeights.Num() != ScalarWeights.Num())
67         Вызывает FDataflowTools::LogAndToastWarning(*this, LOCTEXT("VertexCountMismatchHeadline", "Vertex count mismatch."), FText::Format(LOCTEXT("VertexCountMismatchDetails", "Vertex weights in the node: {0}\n Vertices in group \"{1}\" in the Collection: {2}"), StoredWeights.Num(), FText::FromName(InGroup), ScalarWeights.Num()))
75       Объявляет — TConstArrayView<float> InputWeights = MakeArrayView(ScalarWeights.GetConstArray());
76       Вызывает ComputeFinalWeights(InputWeights, StoredWeights, MakeArrayView(ScalarWeights.GetData(), ScalarWeights.Num()))
78     Иначе
80       Объявляет — const FText ErrorMessage = FText(LOCTEXT("EmptyAttributeName", "Attribute name is empty, collection will remain unchanged"));
81       Вызывает Context.Error(ErrorMessage, this, Out)
85   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
87 Иначе
87   Если (Out->IsA<FCollectionAttributeKey>(&AttributeKey))
89     Вызывает SetValue(Context, MoveTemp(Key), &AttributeKey)
```

<a id="sym-135024"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::FillAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 94 · function

```
bool FDataflowCollectionAddScalarVertexPropertyNode::FillAttributeWeights(const TSharedPtr<const FManagedArrayCollection> SelectedCollection,const FCollectionAttributeKey & InAttributeKey,TArray<float> & OutAttributeValues) const
```

AST · строки 94–110

```
97 Если (!InAttributeKey.Attribute.IsEmpty())
99   Объявляет — const FName InName(InAttributeKey.Attribute);
100   Объявляет — const FName InGroup(InAttributeKey.Group);
102   Если (const TManagedArray<float>* AttributeArray = SelectedCollection->FindAttributeTyped<float>(InName, InGroup))
104     Записывает в OutAttributeValues значение AttributeArray->GetConstArray()
105     Возвращает true
108 Вызывает OutAttributeValues.Init(0.0f, OutAttributeValues.Num())
109 Возвращает false
```

<a id="sym-135025"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetWeightAttributeKey

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 112 · function

```
FCollectionAttributeKey FDataflowCollectionAddScalarVertexPropertyNode::GetWeightAttributeKey(UE::Dataflow::FContext & Context) const
```

AST · строки 112–124

```
115 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &AttributeKey, AttributeKey);
118 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
120   Записывает в Key.Group значение TargetGroup.Name.ToString()
121   Записывает в Key.Attribute значение Name
123 Возвращает Key
```

<a id="sym-135026"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetSupportedViewModes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 126 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetSupportedViewModes(UE::Dataflow::FContext & Context,TArray<FName> & OutViewModeNames) const
```

AST · строки 126–139

```
128 Перебор — for (UE::Dataflow::FRenderingParameter& RenderParameter : FDataflowCollectionAddScalarVertexPropertyNode::GetRenderParametersImpl())
130   Вызывает OutViewModeNames.AddUnique(RenderParameter.ViewMode)
```

<a id="sym-135027"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 141 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeValues(UE::Dataflow::FContext & Context,TArray<float> & OutValues) const
```

AST · строки 141–167

```
143 Объявляет — const FCollectionAttributeKey InKey = GetWeightAttributeKey(Context);
144 Объявляет — const FName InAttribName(InKey.Attribute);
145 Объявляет — const FName InGroupName(InKey.Group);
146 Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection, Collection);
148 Объявляет — UE::Dataflow::FDataflowCollectionFacade Facade(InCollection, InGroupName);
149 Объявляет — const int32 NumVertices = Facade.GetVertexPositions().Num();
150 Вызывает OutValues.SetNumZeroed(NumVertices)
152 Объявляет — TArray<float> StoredWeights;
153 Вызывает StoredWeights.SetNumZeroed(NumVertices)
154 Вызывает GetWeightsFromActiveSnapshot(InCollection, InGroupName, StoredWeights)
156 Если (const TManagedArray<float>* WeightsAttribute = InCollection.FindAttributeTyped<float>(InAttribName, InGroupName))
158   Вызывает ComputeFinalWeights(WeightsAttribute->GetConstArray(), StoredWeights, OutValues)
160 Иначе
162   Объявляет — TArray<float> ZeroSetupWeights;
163   Вызывает ZeroSetupWeights.Init(0.0f, NumVertices)
164   Вызывает ComputeFinalWeights(ZeroSetupWeights, StoredWeights, OutValues)
```

<a id="sym-135028"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::SetVertexAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 169 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::SetVertexAttributeValues(UE::Dataflow::FContext & Context,const TArray<float> & InValues,const TArray<int32> & InWeightIndices)
```

AST · строки 169–201

```
171 Объявляет — const FCollectionAttributeKey InKey = GetWeightAttributeKey(Context);
172 Объявляет — const FName InAttribName(InKey.Attribute);
173 Объявляет — const FName InGroupName(InKey.Group);
174 Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection, Collection);
176 Объявляет — UE::Dataflow::FDataflowCollectionFacade Facade(InCollection, InGroupName);
177 Объявляет — const int32 NumVertices = Facade.GetVertexPositions().Num();
179 Объявляет — TArray<float> WeightsToStore;
180 Вызывает WeightsToStore.SetNumZeroed(NumVertices)
182 Вызывает GetWeightsFromActiveSnapshot(InCollection, InGroupName, WeightsToStore)
184 Объявляет — const TManagedArray<float>* AttributeArray = InCollection.FindAttributeTyped<float>(InAttribName, InGroupName);
185 Если (AttributeArray && AttributeArray->Num() == NumVertices)
187   Вызывает ComputeWeightsToStore(AttributeArray->GetConstArray(), InValues, InWeightIndices, WeightsToStore)
189 Иначе
191   Объявляет — TArray<float> ZeroSetupWeights;
192   Вызывает ZeroSetupWeights.Init(0.0f, NumVertices)
193   Вызывает ComputeWeightsToStore(ZeroSetupWeights, InValues, InWeightIndices, WeightsToStore)
196 Объявляет — FDataflowToolNodeSnapshot& NewSnapShot = AddSnapshot();
197 Записывает в NewSnapShot.Description значение FString::Printf(TEXT("%s - %d vertices"), *InKey.Group, NumVertices)
198 Вызывает StoreWeightsInSnapshot(InCollection, WeightsToStore, InGroupName, NewSnapShot)
200 Вызывает Invalidate()
```

<a id="sym-135029"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetExtraVertexMapping

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 204 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetExtraVertexMapping(UE::Dataflow::FContext & Context,FName SelectedViewMode,TArray<int32> & OutMappingToWeight,TArray<TArray<int32>> & OutMappingFromWeight) const
```

AST · строки 204–233

```
206 Вызывает OutMappingToWeight.Reset()
207 Вызывает OutMappingFromWeight.Reset()
209 Объявляет — const FCollectionAttributeKey InKey = GetWeightAttributeKey(Context);
210 Объявляет — const FName InAttribName(InKey.Attribute);
211 Объявляет — const FName InGroupName(InKey.Group);
212 Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
214 Объявляет — UE::Dataflow::FDataflowCollectionFacade Facade(InCollection, InGroupName);
215 Объявляет — TConstArrayView<int32> Mapping2DTo3D = Facade.Get2Dto3DMapping();
216 Если (Mapping2DTo3D.IsEmpty())
218   Завершает вызов без значения
221 Записывает в OutMappingToWeight значение Mapping2DTo3D
224 Вызывает OutMappingFromWeight.SetNum(Facade.GetVertexPositions().Num())
225 Цикл — for (int32 Index2D = 0; Index2D < Mapping2DTo3D.Num(); ++Index2D)
227   Объявляет — const int32 Index3D = Mapping2DTo3D[Index2D];
228   Если (OutMappingFromWeight.IsValidIndex(Index3D))
230     Вызывает OutMappingFromWeight[Index3D].Add(Index2D)
```

<a id="sym-135030"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ReportVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 236 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::ReportVertexWeights(const TArray<float> & SetupWeights,const TArray<float> & FinalWeights,const TArray<int32> & WeightIndices)
```

AST · строки 236–240

```
238 Вызывает VertexWeights.Init(0.0f, SetupWeights.Num())
239 Вызывает ComputeWeightsToStore(SetupWeights, FinalWeights, WeightIndices, VertexWeights)
```

<a id="sym-135031"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ComputeWeightsToStore

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 242 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::ComputeWeightsToStore(TConstArrayView<float> InputWeights,TConstArrayView<float> FinalWeights,TConstArrayView<int32> WeightIndices,TArrayView<float> WeightsToStore)
```

AST · строки 242–268

```
244 Вызывает check((WeightIndices.Num() == FinalWeights.Num()) || (WeightIndices.IsEmpty() && (InputWeights.Num() == FinalWeights.Num())))
245 Вызывает check(WeightsToStore.Num() == InputWeights.Num())
248 Цикл — for (int32 WeightIndex = 0, NumWeights = FinalWeights.Num(); WeightIndex <NumWeights; ++WeightIndex)
250   Объявляет — const int32 VertexIndex = WeightIndices.IsEmpty() ? WeightIndex : WeightIndices[WeightIndex];
251   Если (WeightsToStore.IsValidIndex(VertexIndex))
253     Выбор ветви — switch (OverrideType)
255       Ветка EDataflowWeightMapOverrideType::ReplaceAll
256         Записывает в WeightsToStore[VertexIndex] значение FinalWeights[WeightIndex]
257         Выходит из ближайшего цикла или switch — break;
258       Ветка EDataflowWeightMapOverrideType::ReplaceChanged
259         Записывает в WeightsToStore[VertexIndex] значение (InputWeights[VertexIndex] == FinalWeights[WeightIndex]) ? ReplaceChangedPassthroughValue : FinalWeights[WeightIndex]
260         Выходит из ближайшего цикла или switch — break;
261       Ветка EDataflowWeightMapOverrideType::AddDifference
262         Записывает в WeightsToStore[VertexIndex] значение FinalWeights[WeightIndex] - InputWeights[VertexIndex]
263         Выходит из ближайшего цикла или switch — break;
264       Ветка default
264         Вызывает unimplemented()
```

<a id="sym-135032"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ExtractVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 271 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::ExtractVertexWeights(const TArray<float> & SetupWeights,TArrayView<float> FinalWeights) const
```

Передаёт управление ComputeFinalWeights с аргументами SetupWeights, VertexWeights, FinalWeights. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает ComputeFinalWeights(SetupWeights, VertexWeights, FinalWeights)
```

<a id="sym-135033"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ComputeFinalWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 276 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::ComputeFinalWeights(TConstArrayView<float> InputWeights,TConstArrayView<float> StoredWeights,TArrayView<float> FinalWeights) const
```

AST · строки 276–308

```
278 Вызывает check(InputWeights.Num() == FinalWeights.Num())
280 Объявляет — int32 NumWeights = FMath::Min(StoredWeights.Num(), InputWeights.Num());
281 Если (NumWeights != 0)
283   Цикл — for (int32 WeightIndex = 0; WeightIndex < NumWeights; ++WeightIndex)
285     Выбор ветви — switch (OverrideType)
287       Ветка EDataflowWeightMapOverrideType::ReplaceAll
288         Записывает в FinalWeights[WeightIndex] значение FMath::Clamp(StoredWeights[WeightIndex], 0.f, 1.f)
289         Выходит из ближайшего цикла или switch — break;
290       Ветка EDataflowWeightMapOverrideType::ReplaceChanged
291         Записывает в FinalWeights[WeightIndex] значение FMath::Clamp( (StoredWeights[WeightIndex] == ReplaceChangedPassthroughValue) ? InputWeights[WeightIndex] : StoredWeights[WeightIndex], 0.0f, 1.0f)
292         Выходит из ближайшего цикла или switch — break;
293       Ветка EDataflowWeightMapOverrideType::AddDifference
294         Записывает в FinalWeights[WeightIndex] значение FMath::Clamp(InputWeights[WeightIndex] + StoredWeights[WeightIndex], 0.f, 1.f)
295         Выходит из ближайшего цикла или switch — break;
296       Ветка default
296         Вызывает unimplemented()
300 Иначе
302   Записывает в NumWeights значение InputWeights.Num()
303   Цикл — for (int32 WeightIndex = 0; WeightIndex < NumWeights; ++WeightIndex)
305     Записывает в FinalWeights[WeightIndex] значение InputWeights[WeightIndex]
```

<a id="sym-135034"></a>

## DataflowCollectionAddScalarVertexPropertyNode::Private::CopyData

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 320 · function

```
void DataflowCollectionAddScalarVertexPropertyNode::Private::CopyData(TConstArrayView<T> From,TManagedArray<T> & To)
```

AST · строки 320–329

```
322 Если (ensure(From.Num() == To.Num()))
324   Цикл — for (int32 Index = 0; Index < From.Num(); ++Index)
326     Записывает в To[Index] значение From[Index]
```

<a id="sym-135035"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 332 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromActiveSnapshot(const FManagedArrayCollection & InCollection,FName TargetGroupName,TArrayView<float> OutValues) const
```

AST · строки 332–348

```
334 Если (const FDataflowToolNodeSnapshot* ActiveSnapshot = GetActiveSnapshot())
336   Вызывает GetWeightsFromSnapshot(InCollection, *ActiveSnapshot, TargetGroupName, OutValues)
338 Иначе
342   Объявляет — const int32 NumValuesToCopy = FMath::Min(VertexWeights.Num(), OutValues.Num());
343   Цикл — for (int32 Index = 0; Index < NumValuesToCopy; ++Index)
345     Записывает в OutValues[Index] значение VertexWeights[Index]
```

<a id="sym-135036"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 350 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetWeightsFromSnapshot(const FManagedArrayCollection & InCollection,const FDataflowToolNodeSnapshot & Snapshot,FName TargetGroupName,TArrayView<float> OutValues) const
```

AST · строки 350–401

```
352 Операция — namespace NodePrivate = DataflowCollectionAddScalarVertexPropertyNode::Private;
354 Объявляет — using namespace UE::Dataflow;
356 Объявляет — const TManagedArray<float>* VtxWeights = Snapshot.Data.FindAttribute<float>(NodePrivate::VertexWeightsAttributeName, NodePrivate::VertexGroupName);
357 Если (VtxWeights)
359   Объявляет — FDataflowCollectionFacade Facade(InCollection, TargetGroupName);
360   Объявляет — TConstArrayView<FVector3f> CollectionVtxPositions = Facade.GetVertexPositions();
361   Объявляет — TConstArrayView<FIntVector> CollectionTriangles = Facade.GetTriangleIndices();
363   Объявляет — const int32 NumVertices = CollectionVtxPositions.Num();
364   Объявляет — const int32 NumTriangles = CollectionTriangles.Num();
366   Объявляет — bool bMatchOriginalTopology = true;
367   Обновляет bMatchOriginalTopology операцией &= с (VtxWeights->Num() == OutValues.Num())
368   Обновляет bMatchOriginalTopology операцией &= с (Snapshot.Data.NumElements(NodePrivate::VertexGroupName) == NumVertices)
369   Обновляет bMatchOriginalTopology операцией &= с (Snapshot.Data.NumElements(NodePrivate::FaceGroupName) == NumTriangles)
372   Объявляет — const TManagedArray<FVector3f>* VtxPositions = Snapshot.Data.FindAttribute<FVector3f>(NodePrivate::VertexPositionsAttributeName, NodePrivate::VertexGroupName);
373   Объявляет — const TManagedArray<FIntVector>* FaceIndices = Snapshot.Data.FindAttribute<FIntVector>(NodePrivate::FaceIndicesAttributeName, NodePrivate::FaceGroupName);
374   Объявляет — const bool bIsValidSourceMesh = (VtxPositions && FaceIndices);
376   Объявляет — const bool bIsValidTargetMesh = (NumVertices > 0 && NumTriangles > 0);
378   Если (!bMatchOriginalTopology)
380     Если (bIsValidSourceMesh && bIsValidTargetMesh)
386     Иначе
391   Иначе
394     Вызывает check(VtxWeights->Num() == OutValues.Num())
395     Цикл — for (int32 Index = 0; Index < VtxWeights->Num(); ++Index)
397       Записывает в OutValues[Index] значение (*VtxWeights)[Index]
```

<a id="sym-135037"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::StoreWeightsInSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 403 · function

```
void FDataflowCollectionAddScalarVertexPropertyNode::StoreWeightsInSnapshot(const FManagedArrayCollection & InCollection,TConstArrayView<float> InValues,FName TargetGroupName,FDataflowToolNodeSnapshot & OutSnapshot) const
```

AST · строки 403–431

```
405 Операция — namespace NodePrivate = DataflowCollectionAddScalarVertexPropertyNode::Private;
406 Объявляет — using namespace UE::Dataflow;
408 Вызывает OutSnapshot.Data.Reset()
410 Объявляет — FDataflowCollectionFacade Facade(InCollection, TargetGroupName);
411 Объявляет — TConstArrayView<FVector3f> CollectionVtxPositions = Facade.GetVertexPositions();
412 Объявляет — TConstArrayView<FIntVector> CollectionTriangles = Facade.GetTriangleIndices();
414 Если (InValues.Num() && InValues.Num() == CollectionVtxPositions.Num())
416   Вызывает OutSnapshot.Data.AddGroup(NodePrivate::VertexGroupName)
417   Вызывает OutSnapshot.Data.Resize(CollectionVtxPositions.Num(), NodePrivate::VertexGroupName)
419   Вызывает OutSnapshot.Data.AddGroup(NodePrivate::FaceGroupName)
420   Вызывает OutSnapshot.Data.Resize(CollectionTriangles.Num(), NodePrivate::FaceGroupName)
422   Объявляет — TManagedArray<float>& VtxWeights = OutSnapshot.Data.AddAttribute<float>(NodePrivate::VertexWeightsAttributeName, NodePrivate::VertexGroupName);
423   Вызывает NodePrivate::CopyData(MakeArrayView(InValues), VtxWeights)
425   Объявляет — TManagedArray<FVector3f>& VtxPositions = OutSnapshot.Data.AddAttribute<FVector3f>(NodePrivate::VertexPositionsAttributeName, NodePrivate::VertexGroupName);
426   Вызывает NodePrivate::CopyData(CollectionVtxPositions, VtxPositions)
428   Объявляет — TManagedArray<FIntVector>& FaceIndices = OutSnapshot.Data.AddAttribute<FIntVector>(NodePrivate::FaceIndicesAttributeName, NodePrivate::FaceGroupName);
429   Вызывает NodePrivate::CopyData(CollectionTriangles, FaceIndices)
```

<a id="sym-135038"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.cpp, строка 433 · function

```
FDataflowNode::FAttributeKey FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 433–442

```
435 Объявляет — const FCollectionAttributeKey CollectionAttributeKey = GetWeightAttributeKey(Context);
437 Возвращает FAttributeKey { .AttributeName = FName(CollectionAttributeKey.Attribute), .GroupName = FName(CollectionAttributeKey.Group), }
```

<a id="sym-135039"></a>

## UE::Dataflow::DataflowCollectionAttributeKeyNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeKeyNodes.cpp, строка 12 · function

```
void UE::Dataflow::DataflowCollectionAttributeKeyNodes()
```

AST · строки 12–16

```
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeAttributeKeyDataflowNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FBreakAttributeKeyDataflowNode)
```

<a id="sym-135040"></a>

## FMakeAttributeKeyDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeKeyNodes.cpp, строка 20 · function

```
void FMakeAttributeKeyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 20–25

```
22 Объявляет — FString AttributeName = GetValue<FString>(Context, &AttributeIn);
23 Объявляет — FString GroupName = GetValue<FString>(Context, &GroupIn);
24 Вызывает SetValue(Context, FCollectionAttributeKey(GroupName, AttributeName), &AttributeKeyOut)
```

<a id="sym-135041"></a>

## FBreakAttributeKeyDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeKeyNodes.cpp, строка 27 · function

```
void FBreakAttributeKeyDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 27–32

```
29 Объявляет — FCollectionAttributeKey CollectionKey = GetValue<FCollectionAttributeKey>(Context, &AttributeKeyIn);
30 Вызывает SetValue(Context, CollectionKey.Attribute, &AttributeOut)
31 Вызывает SetValue(Context, CollectionKey.Group, &GroupOut)
```

<a id="sym-135042"></a>

## UE::Dataflow::FDataflowCollectionFacade::FDataflowCollectionFacade

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.cpp, строка 13 · function

```
UE::Dataflow::FDataflowCollectionFacade::FDataflowCollectionFacade(const FManagedArrayCollection & InCollection,FName TargetGroup)
```

AST · строки 13–17

```
14 Инициализирует — : Collection(InCollection)
16 Записывает в TargetGroupInfo значение FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetTargetGroupInfo(TargetGroup)
```

<a id="sym-135043"></a>

## UE::Dataflow::FDataflowCollectionFacade::GetVertexPositions

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.cpp, строка 19 · function

```
TConstArrayView<FVector3f> UE::Dataflow::FDataflowCollectionFacade::GetVertexPositions() const
```

AST · строки 19–33

```
21 Если (TargetGroupInfo.TargetGroup.IsNone())
23   Возвращает {}
26 Объявляет — const FDataflowNode::FAttributeKey Key = TargetGroupInfo.PositionAttributeKey;
28 Если (const TManagedArray<FVector3f>* VertexAttribute = Collection.FindAttributeTyped<FVector3f>(Key.AttributeName, Key.GroupName))
30   Возвращает VertexAttribute->GetConstArray()
32 Возвращает {}
```

<a id="sym-135044"></a>

## UE::Dataflow::FDataflowCollectionFacade::GetTriangleIndices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.cpp, строка 35 · function

```
TConstArrayView<FIntVector> UE::Dataflow::FDataflowCollectionFacade::GetTriangleIndices() const
```

AST · строки 35–49

```
37 Если (TargetGroupInfo.TargetGroup.IsNone())
39   Возвращает {}
42 Объявляет — const FDataflowNode::FAttributeKey Key = TargetGroupInfo.IndicesAttributeKey;
44 Если (const TManagedArray<FIntVector>* IndicesAttribute = Collection.FindAttributeTyped<FIntVector>(Key.AttributeName, Key.GroupName))
46   Возвращает IndicesAttribute->GetConstArray()
48 Возвращает {}
```

<a id="sym-135045"></a>

## UE::Dataflow::FDataflowCollectionFacade::Get2Dto3DMapping

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.cpp, строка 51 · function

```
TConstArrayView<int32> UE::Dataflow::FDataflowCollectionFacade::Get2Dto3DMapping() const
```

AST · строки 51–64

```
53 Если (TargetGroupInfo.TargetGroup.IsNone())
55   Возвращает {}
58 Объявляет — const FDataflowNode::FAttributeKey Key = TargetGroupInfo.MappingFrom2DTo3DAttributeKey;
59 Если (const TManagedArray<int32>* IndicesAttribute = Collection.FindAttributeTyped<int32>(Key.AttributeName, Key.GroupName))
61   Возвращает IndicesAttribute->GetConstArray()
63 Возвращает {}
```

<a id="sym-135046"></a>

## UE::Dataflow::FDataflowCollectionFacade::FDataflowCollectionFacade

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.h, строка 16 · prototype

```
UE::Dataflow::FDataflowCollectionFacade::FDataflowCollectionFacade(const FManagedArrayCollection & Collection,FName TargetGroup)
```

[Разбор связанной реализации](symbols-0136.md#sym-135042)

<a id="sym-135047"></a>

## UE::Dataflow::FDataflowCollectionFacade::GetVertexPositions

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.h, строка 18 · prototype

```
TConstArrayView<FVector3f> UE::Dataflow::FDataflowCollectionFacade::GetVertexPositions() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135043)

<a id="sym-135048"></a>

## UE::Dataflow::FDataflowCollectionFacade::GetTriangleIndices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.h, строка 19 · prototype

```
TConstArrayView<FIntVector> UE::Dataflow::FDataflowCollectionFacade::GetTriangleIndices() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135044)

<a id="sym-135049"></a>

## UE::Dataflow::FDataflowCollectionFacade::Get2Dto3DMapping

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionAttributeUtils.h, строка 20 · prototype

```
TConstArrayView<int32> UE::Dataflow::FDataflowCollectionFacade::Get2Dto3DMapping() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135045)

<a id="sym-135050"></a>

## FDataflowCollectionEditSkeletonBonesNode::FDataflowCollectionEditSkeletonBonesNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 21 · function

```
FDataflowCollectionEditSkeletonBonesNode::FDataflowCollectionEditSkeletonBonesNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 21–28

```
22 Инициализирует — : FDataflowPrimitiveNode(InParam, InGuid)
24 Вызывает RegisterInputConnection(&Collection)
25 Вызывает RegisterInputConnection(&Skeleton)
26 Вызывает RegisterOutputConnection(&Collection, &Collection)
27 Вызывает RegisterOutputConnection(&Skeleton, &Skeleton)
```

<a id="sym-135051"></a>

## FDataflowCollectionEditSkeletonBonesNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 30 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowCollectionEditSkeletonBonesNode::GetRenderParametersImpl() const
```

AST · строки 30–33

```
32 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetRenderingParameters(VertexGroup.Name)
```

<a id="sym-135052"></a>

## FDataflowCollectionEditSkeletonBonesNode::AddPrimitiveComponents

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 35 · function

```
void FDataflowCollectionEditSkeletonBonesNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

AST · строки 35–78

```
38 Если (RootActor && RenderCollection)
40   Если (TObjectPtr<USkeleton> TransientSkeleton = UpdateToolSkeleton(Context))
42     Объявляет — GeometryCollection::Facades::FRenderingFacade RenderingFacade(*RenderCollection);
43     Объявляет — const int32 NumGeometry = RenderingFacade.IsValid() ? RenderingFacade.NumGeometry() : 0;
45     Объявляет — const bool bNeedsConstruction = (SkeletalMeshes.Num() != NumGeometry) || !bValidSkeletalMeshes;
47     Если (SkeletalMeshes.Num() != NumGeometry)
49       Вызывает SkeletalMeshes.Reset()
50       Цикл — for(int32 GeometryIndex = 0; GeometryIndex < NumGeometry; ++GeometryIndex)
52         Объявляет — FString SkeletalMeshName = FString("SK_DataflowSkeletalMesh_") + FString::FromInt(GeometryIndex);
53         Записывает в SkeletalMeshName значение MakeUniqueObjectName(NodeOwner, USkeletalMesh::StaticClass(), *SkeletalMeshName, EUniqueObjectNameOptions::GloballyUnique).ToString()
54         Вызывает SkeletalMeshes.Add(NewObject<USkeletalMesh>(NodeOwner, FName(*SkeletalMeshName), RF_Transient))
57     Если (bNeedsConstruction)
59       Записывает в bValidSkeletalMeshes значение UE::Dataflow::Private::BuildSkeletalMeshes(SkeletalMeshes, RenderCollection, TransientSkeleton->GetReferenceSkeleton())
60       Если (!bValidSkeletalMeshes)
62         Вызывает SkeletalMeshes.Reset()
65     Если (!SkeletalMeshes.IsEmpty())
67       Цикл — for(int32 GeometryIndex = 0; GeometryIndex < NumGeometry; ++GeometryIndex)
69         Объявляет — FName SkeletalMeshName(FString("Dataflow_SkeletalMesh") + FString::FromInt(GeometryIndex));
70         Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(RootActor, SkeletalMeshName);
71         Вызывает SkeletalMeshes[GeometryIndex]->SetSkeleton(TransientSkeleton)
72         Вызывает SkeletalMeshComponent->SetSkeletalMesh(SkeletalMeshes[GeometryIndex])
73         Вызывает PrimitiveComponents.Add(SkeletalMeshComponent)
```

<a id="sym-135053"></a>

## FDataflowCollectionEditSkeletonBonesNode::UpdateToolSkeleton

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 80 · function

```
TObjectPtr<USkeleton> FDataflowCollectionEditSkeletonBonesNode::UpdateToolSkeleton(UE::Dataflow::FContext & Context)
```

AST · строки 80–88

```
82 Если (ToolSkeleton == nullptr)
84   Объявляет — TObjectPtr<USkeleton> InputSkeleton = GetValue(Context, &Skeleton, Skeleton);
85   Записывает в ToolSkeleton значение DuplicateObject<USkeleton>(InputSkeleton, nullptr)
87 Возвращает ToolSkeleton
```

<a id="sym-135054"></a>

## FDataflowCollectionEditSkeletonBonesNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 90 · function

```
void FDataflowCollectionEditSkeletonBonesNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 90–109

```
92 Объявляет — using namespace UE::Dataflow;
94 Если (Out->IsA(&Collection))
96   Вызывает SafeForwardInput(Context, &Collection, &Collection)
98 Иначе
98   Если (Out->IsA(&Skeleton))
100     Если (ToolSkeleton)
102       Вызывает SetValue(Context, ToolSkeleton, &Skeleton)
104     Иначе
106       Вызывает SafeForwardInput(Context, &Skeleton, &Skeleton)
```

<a id="sym-135055"></a>

## FDataflowCollectionEditSkeletonBonesNode::OnInvalidate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 111 · function

```
void FDataflowCollectionEditSkeletonBonesNode::OnInvalidate()
```

AST · строки 111–116

```
113 Вызывает Super::OnInvalidate()
115 Записывает в bValidSkeletalMeshes значение false
```

<a id="sym-135056"></a>

## FDataflowCollectionEditSkeletonBonesNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 120 · function

```
void FDataflowCollectionEditSkeletonBonesNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 120–136

```
124 Если (TObjectPtr<USkeleton> InputSkeleton = GetValue(Context, &Skeleton, Skeleton))
126   Объявляет — TRefCountPtr<FDataflowDebugDrawSkeletonObject> SkeletonObject = MakeDebugDrawObject<FDataflowDebugDrawSkeletonObject>( DataflowRenderingInterface.ModifyDataflowElements(), InputSkeleton->GetReferenceSkeleton(), false);
129   Вызывает DataflowRenderingInterface.DrawObject(TRefCountPtr<IDataflowDebugDrawObject>(SkeletonObject))
131   Вызывает SkeletonObject->OnBoneSelectionChanged.AddLambda([this](const TArray<FName>& BoneNames) { OnBoneSelectionChanged.Broadcast(BoneNames); })
```

<a id="sym-135057"></a>

## FDataflowCollectionEditSkeletonBonesNode::DebugDraw::__anone7c9ec330102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 132 · function

```
FDataflowCollectionEditSkeletonBonesNode::DebugDraw::__anone7c9ec330102(const TArray<FName>& BoneNames)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this]
133 Вызывает OnBoneSelectionChanged.Broadcast(BoneNames)
```

<a id="sym-135058"></a>

## FDataflowCollectionEditSkeletonBonesNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkeletonBonesNode.cpp, строка 138 · function

```
bool FDataflowCollectionEditSkeletonBonesNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 138–141

```
140 Возвращает true
```

<a id="sym-135059"></a>

## UE::Dataflow::Private::SetAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 40 · function

```
bool UE::Dataflow::Private::SetAttributeValues(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & AttributeKey,const TArray<TArray<ScalarType>> & AttributeValues,const ScalarType & DefaultValue,const bool bRenormalizeValues)
```

AST · строки 40–86

```
43 Если (!AttributeValues.IsEmpty() && !AttributeKey.Attribute.IsEmpty() && !AttributeKey.Group.IsEmpty())
45   Объявляет — const FName AttributeName(AttributeKey.Attribute);
46   Объявляет — const FName AttributeGroup(AttributeKey.Group);
48   Если (TManagedArray<TArray<ScalarType>>* AttributeArray = SelectedCollection.FindAttributeTyped<TArray<ScalarType>>(AttributeName, AttributeGroup))
50     Если (AttributeArray->Num() == AttributeValues.Num())
52       Цикл — for(int32 VertexIndex = 0, NumVertices = AttributeArray->Num(); VertexIndex < NumVertices; ++VertexIndex)
54         Записывает в AttributeArray->GetData()[VertexIndex] значение AttributeValues[VertexIndex]
57     Возвращает true
59   Иначе
59     Если (TManagedArray<VectorType>* AttributeVector = SelectedCollection.FindAttributeTyped<VectorType>(AttributeName, AttributeGroup))
61       Если (AttributeVector->Num() == AttributeValues.Num())
63         Цикл — for(int32 VertexIndex = 0, NumVertices = AttributeVector->Num(); VertexIndex < NumVertices; ++VertexIndex)
65           Объявляет — VectorType& ElementVector = AttributeVector->GetData()[VertexIndex];
66           Объявляет — const int32 NumValidComponents = FMath::Min(NumComponents, AttributeValues[VertexIndex].Num());
68           Объявляет — float TotalValue = 0.0f;
69           Цикл — for(int32 ComponentIndex = 0; ComponentIndex < NumValidComponents; ++ComponentIndex)
71             Записывает в ElementVector[ComponentIndex] значение AttributeValues[VertexIndex][ComponentIndex]
72             Обновляет TotalValue операцией += с ElementVector[ComponentIndex]
75           Цикл — for(int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
77             Записывает в ElementVector[ComponentIndex] значение (ComponentIndex >= NumValidComponents) ? DefaultValue : (bRenormalizeValues && TotalValue != 0.0f) ? ElementVector[ComponentIndex] / TotalValue : ElementVector[ComponentIndex]
82       Возвращает true
85 Возвращает false
```

<a id="sym-135060"></a>

## UE::Dataflow::Private::FillAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 89 · function

```
bool UE::Dataflow::Private::FillAttributeValues(const FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & AttributeKey,TArray<TArray<ScalarType>> & AttributeValues)
```

AST · строки 89–122

```
92 Если (!AttributeKey.Attribute.IsEmpty() && !AttributeKey.Group.IsEmpty())
94   Объявляет — const FName AttributeName(AttributeKey.Attribute);
95   Объявляет — const FName AttributeGroup(AttributeKey.Group);
97   Если (const TManagedArray<TArray<ScalarType>>* AttributeArray = SelectedCollection.FindAttributeTyped<TArray<ScalarType>>(AttributeName, AttributeGroup))
99     Записывает в AttributeValues значение AttributeArray->GetConstArray()
101   Иначе
101     Если (const TManagedArray<VectorType>* AttributeVector = SelectedCollection.FindAttributeTyped<VectorType>(AttributeName, AttributeGroup))
103       Вызывает AttributeValues.SetNum(AttributeVector->Num())
104       Цикл — for(int32 VertexIndex = 0, NumVertices = AttributeVector->Num(); VertexIndex < NumVertices; ++VertexIndex)
106         Объявляет — const VectorType& ElementVector = AttributeVector->GetConstArray()[VertexIndex];
107         Вызывает AttributeValues[VertexIndex].SetNum(NumComponents)
109         Цикл — for(int32 ComponentIndex = 0; ComponentIndex < NumComponents; ++ComponentIndex)
111           Записывает в AttributeValues[VertexIndex][ComponentIndex] значение ElementVector[ComponentIndex]
115     Иначе
117       Вызывает AttributeValues.SetNum(SelectedCollection.NumElements(*AttributeKey.Group))
119   Возвращает true
121 Возвращает false
```

<a id="sym-135061"></a>

## UE::Dataflow::Private::GetAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 125 · function

```
bool UE::Dataflow::Private::GetAttributeValues(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & AttributeKey,TArray<TArray<ScalarType>> & AttributeValues,const bool bVectorValues)
```

AST · строки 125–147

```
128 Если (!AttributeKey.Attribute.IsEmpty() && !AttributeKey.Group.IsEmpty())
130   Объявляет — const FName AttributeName(AttributeKey.Attribute);
131   Объявляет — const FName AttributeGroup(AttributeKey.Group);
133   Если (SelectedCollection.FindAttributeTyped<TArray<ScalarType>>(AttributeName, AttributeGroup) == nullptr && SelectedCollection.FindAttributeTyped<VectorType>(AttributeName, AttributeGroup) == nullptr)
136     Если (bVectorValues)
138       Вызывает SelectedCollection.AddAttribute<VectorType>(AttributeName, AttributeGroup)
140     Иначе
142       Вызывает SelectedCollection.AddAttribute<TArray<ScalarType>>(AttributeName, AttributeGroup)
146 Возвращает FillAttributeValues<ScalarType,VectorType, NumComponents>(SelectedCollection, AttributeKey, AttributeValues)
```

<a id="sym-135062"></a>

## UE::Dataflow::Private::CorrectSkinWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 149 · function

```
void UE::Dataflow::Private::CorrectSkinWeights(TArray<TArray<int32>> & BoneIndices,TArray<TArray<float>> & BoneWeights)
```

AST · строки 149–175

```
151 Вызывает check(BoneIndices.Num() == BoneWeights.Num())
153 Объявляет — TArray<int32> ValidIndices;
154 Объявляет — TArray<float> ValidWeights;
156 Цикл — for(int32 VertexIndex = 0, NumVertices = BoneWeights.Num(); VertexIndex < NumVertices; ++VertexIndex)
158   Если (BoneWeights[VertexIndex].Num() == BoneIndices[VertexIndex].Num())
160     Вызывает ValidIndices.Reset(BoneIndices[VertexIndex].Num())
161     Вызывает ValidWeights.Reset(BoneWeights[VertexIndex].Num())
163     Цикл — for(int32 WeightIndex = 0, NumWeights = BoneWeights[VertexIndex].Num(); WeightIndex < NumWeights; ++WeightIndex)
165       Если (BoneIndices[VertexIndex][WeightIndex] != INDEX_NONE)
167         Вызывает ValidIndices.Add(BoneIndices[VertexIndex][WeightIndex])
168         Вызывает ValidWeights.Add(BoneWeights[VertexIndex][WeightIndex])
171     Записывает в BoneIndices[VertexIndex] значение ValidIndices
172     Записывает в BoneWeights[VertexIndex] значение ValidWeights
```

<a id="sym-135063"></a>

## FDataflowVertexSkinWeightData::FromArrays

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 179 · function

```
void FDataflowVertexSkinWeightData::FromArrays(int32 VertexIndex,const TArray<int32> & InIndices,const TArray<float> & InWeights)
```

AST · строки 179–191

```
181 Если (ensure(VertexIndex < ArrayNum))
183   Вызывает ensure(InIndices.Num() == InWeights.Num())
184   Объявляет — const int32 Offset = VertexIndex * MaxNumInflences;
185   Цикл — for (int32 Index = 0; Index < MaxNumInflences; ++Index)
187     Записывает в Bones[Offset + Index] значение (InIndices.IsValidIndex(Index)) ? InIndices[Index] : INDEX_NONE
188     Записывает в Weights[Offset + Index] значение (InWeights.IsValidIndex(Index)) ? InWeights[Index] : 0.0f
```

<a id="sym-135064"></a>

## FDataflowVertexSkinWeightData::ToArrays

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 193 · function

```
void FDataflowVertexSkinWeightData::ToArrays(int32 VertexIndex,TArray<int32> & OutIndices,TArray<float> & OutWeights) const
```

AST · строки 193–207

```
195 Если (ensure(VertexIndex < ArrayNum))
197   Объявляет — const int32 Offset = VertexIndex * MaxNumInflences;
198   Цикл — for (int32 Index = 0; Index < MaxNumInflences; ++Index)
200     Если (Bones[Offset + Index] != INDEX_NONE)
202       Вызывает OutIndices.Add(Bones[Offset + Index])
203       Вызывает OutWeights.Add(Weights[Offset + Index])
```

<a id="sym-135065"></a>

## FDataflowVertexSkinWeightData::Num

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 209 · function

```
int32 FDataflowVertexSkinWeightData::Num() const
```

AST · строки 209–212

```
211 Возвращает ArrayNum
```

<a id="sym-135066"></a>

## FDataflowVertexSkinWeightData::SetNum

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 214 · function

```
void FDataflowVertexSkinWeightData::SetNum(int32 VertexNum)
```

AST · строки 214–223

```
216 Если (ArrayNum != VertexNum)
218   Вызывает Bones.Init(INDEX_NONE, VertexNum * MaxNumInflences)
219   Вызывает Weights.Init(0.0f, VertexNum * MaxNumInflences)
220   Записывает в ArrayNum значение VertexNum
```

<a id="sym-135067"></a>

## FDataflowVertexSkinWeightData::Reset

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 225 · function

```
void FDataflowVertexSkinWeightData::Reset()
```

AST · строки 225–230

```
227 Вызывает Bones.Reset()
228 Вызывает Weights.Reset()
229 Записывает в ArrayNum значение 0
```

<a id="sym-135068"></a>

## FDataflowVertexSkinWeightData::Serialize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 232 · function

```
bool FDataflowVertexSkinWeightData::Serialize(FArchive & Ar)
```

AST · строки 232–238

```
234 Операция — Ar << ArrayNum
235 Вызывает Bones.BulkSerialize(Ar)
236 Вызывает Weights.BulkSerialize(Ar)
237 Возвращает true
```

<a id="sym-135069"></a>

## operator <<

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 240 · function

```
FArchive & operator <<(FArchive & Ar,FDataflowVertexSkinWeightData & Data)
```

Границы Ctags · строки 240–244

```
242 Вызывает Data.Serialize(Ar)
243 Возвращает Ar
```

<a id="sym-135070"></a>

## FDataflowCollectionEditSkinWeightsNode::FDataflowCollectionEditSkinWeightsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 251 · function

```
FDataflowCollectionEditSkinWeightsNode::FDataflowCollectionEditSkinWeightsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 251–261

```
252 Инициализирует — : FDataflowPrimitiveNode(InParam, InGuid)
254 Вызывает RegisterInputConnection(&Collection)
255 Вызывает RegisterInputConnection(&BoneIndicesKey)
256 Вызывает RegisterInputConnection(&BoneWeightsKey)
257 Вызывает RegisterInputConnection(&SkeletalMesh)
258 Вызывает RegisterOutputConnection(&Collection, &Collection)
259 Вызывает RegisterOutputConnection(&BoneIndicesKey, &BoneIndicesKey)
260 Вызывает RegisterOutputConnection(&BoneWeightsKey, &BoneWeightsKey)
```

<a id="sym-135071"></a>

## FDataflowCollectionEditSkinWeightsNode::PostSerialize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 263 · function

```
void FDataflowCollectionEditSkinWeightsNode::PostSerialize(const FArchive & Ar)
```

AST · строки 263–280

```
265 Вызывает FDataflowPrimitiveNode::PostSerialize(Ar)
267 Если (Ar.IsLoading())
269   Если (SkinWeights_DEPRECATED.Num() > 0)
271     Вызывает VertexSkinWeights.SetNum(SkinWeights_DEPRECATED.Num())
272     Цикл — for (int32 Index = 0; Index < SkinWeights_DEPRECATED.Num(); ++Index)
274       Объявляет — const FDataflowSkinWeightData& OldSkinWeights = SkinWeights_DEPRECATED[Index];
275       Вызывает VertexSkinWeights.FromArrays(Index, OldSkinWeights.BoneIndices, OldSkinWeights.BoneWeights)
278   Вызывает SkinWeights_DEPRECATED.Empty()
```

<a id="sym-135072"></a>

## FDataflowCollectionEditSkinWeightsNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 282 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowCollectionEditSkinWeightsNode::GetRenderParametersImpl() const
```

AST · строки 282–285

```
284 Возвращает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().GetRenderingParameters(VertexGroup.Name)
```

<a id="sym-135073"></a>

## FDataflowCollectionEditSkinWeightsNode::AddPrimitiveComponents

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 287 · function

```
void FDataflowCollectionEditSkinWeightsNode::AddPrimitiveComponents(UE::Dataflow::FContext & Context,const TSharedPtr<const FManagedArrayCollection> RenderCollection,TObjectPtr<UObject> NodeOwner,TObjectPtr<AActor> RootActor,TArray<TObjectPtr<UPrimitiveComponent>> & PrimitiveComponents)
```

AST · строки 287–429

```
290 Если (RootActor && RenderCollection)
292   Объявляет — GeometryCollection::Facades::FRenderingFacade RenderingFacade(*RenderCollection);
293   Объявляет — const int32 NumGeometry = RenderingFacade.IsValid() ? RenderingFacade.NumGeometry() : 0;
295   Объявляет — const bool bHasSkinWeightsDataInRenderCollection = ((RenderingFacade.FindBoneIndices() != nullptr) && (RenderingFacade.FindBoneWeights() != nullptr));
296   Если (UE::Dataflow::Private::bEditSkinWeightsNodeGeneratesDynamicMesh && bHasSkinWeightsDataInRenderCollection)
298     Объявляет — const bool bNeedsConstruction = (DynamicMeshes.Num() != NumGeometry);
299     Если (bNeedsConstruction)
301       Объявляет — TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh, SkeletalMesh);
303       Вызывает DynamicMeshes.SetNum(NumGeometry)
304       Цикл — for (int32 MeshIndex = 0; MeshIndex < NumGeometry; ++MeshIndex)
306         Записывает в DynamicMeshes[MeshIndex] значение NewObject<UDynamicMesh>(RootActor)
309       Вызывает ParallelFor(DynamicMeshes.Num(), [this, &RenderingFacade, &InSkeletalMesh](int32 GeometryIndex) { TObjectPtr<UDynamicMesh> DynamicMeshObject = DynamicMeshes[GeometryIndex]; check(DynamicMeshObject && DynamicMeshObject->GetMeshPtr()); FDynamicMesh3& DynamicMesh = DynamicMeshObject->GetMeshRef(); UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(RenderingFacade, GeometryIndex, DynamicMesh); if (InSkeletalMesh) { const FReferenceSkeleton& RefSkeleton = InSkeletalMesh->GetRefSkeleton(); const int32 NumBones = RefSkeleton.GetRawBoneNum(); if (NumBones) { using namespace UE::Geometry; if (FDynamicMeshAttributeSet* Attributes = DynamicMesh.Attributes()) { Attributes->EnableBones(NumBones); FDynamicMeshBoneNameAttribute* BoneNameAttrib = Attributes->GetBoneNames(); FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = Attributes->GetBoneParentIndices(); FDynamicMeshBonePoseAttribute* BonePoses = Attributes->GetBonePoses(); FDynamicMeshBoneColorAttribute* BoneColors = Attributes->GetBoneColors(); for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx) { BoneNameAttrib->SetValue(BoneIdx, RefSkeleton.GetRawRefBoneInfo()[BoneIdx].Name); BoneParentIndices->SetValue(BoneIdx, RefSkeleton.GetRawRefBoneInfo()[BoneIdx].ParentIndex); BonePoses->SetValue(BoneIdx, RefSkeleton.GetRawRefBonePose()[BoneIdx]); BoneColors->SetValue(BoneIdx, FVector4f::One()); } if(VertexSkinWeights.Num() > 0) { FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = Attributes->GetSkinWeightsAttribute(FSkeletalMeshAttributesShared::DefaultSkinWeightProfileName); TArray<int32> BoneIndices; TArray<float> BoneWeights; // Per-geometry vertex offset into the collection-global VertexSkinWeights array. const int32 GeometryVertexOffset = RenderingFacade.GetVertexStart()[GeometryIndex]; FNonManifoldMappingSupport NonManifoldMappingSupport(DynamicMesh); for (int32 MeshVertexIndex : DynamicMesh.VertexIndicesItr()) { BoneIndices.Reset(); BoneWeights.Reset(); // Translate to the collection-global index used to key VertexSkinWeights. const int32 GlobalVertexIndex = GeometryVertexOffset + NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(MeshVertexIndex); VertexSkinWeights.ToArrays(GlobalVertexIndex, BoneIndices, BoneWeights); check(BoneIndices.Num() == BoneWeights.Num()); UE::AnimationCore::FBoneWeights WeightsData; const int32 NumWeights = BoneIndices.Num(); for (int32 WeightIndex = 0; WeightIndex < NumWeights; ++WeightIndex) { WeightsData.SetBoneWeight(BoneIndices[WeightIndex], BoneWeights[WeightIndex]); } SkinWeights->SetValue(MeshVertexIndex, WeightsData); } } } } } })
376     Если (!DynamicMeshes.IsEmpty())
378       Вызывает PrimitiveComponents.Reserve(PrimitiveComponents.Num() + NumGeometry)
379       Объявляет — UMaterial* DefaultTwoSidedMaterial = Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Dataflow/DataflowTwoSidedVertexMaterial")));
380       Цикл — for (int32 GeometryIndex = 0; GeometryIndex < NumGeometry; ++GeometryIndex)
382         Объявляет — const FName DynamicMeshName(FString::Printf(TEXT("[%d]_DynamicMesh_(%s)"), GeometryIndex, *FGuid::NewGuid().ToString()));
383         Объявляет — UDynamicMeshComponent* DynamicMeshComponent = NewObject<UDynamicMeshComponent>(RootActor, DynamicMeshName);
384         Вызывает DynamicMeshComponent->SetDynamicMesh(DynamicMeshes[GeometryIndex])
385         Вызывает DynamicMeshComponent->SetOverrideRenderMaterial(DefaultTwoSidedMaterial)
386         Вызывает PrimitiveComponents.Add(DynamicMeshComponent)
390     Завершает вызов без значения
393   Объявляет — const bool bNeedsConstruction = (SkeletalMeshes.Num() != NumGeometry) || !bValidSkeletalMeshes;
395   Если (SkeletalMeshes.Num() != NumGeometry)
397     Вызывает SkeletalMeshes.Reset()
398     Цикл — for(int32 GeometryIndex = 0; GeometryIndex < NumGeometry; ++GeometryIndex)
400       Объявляет — const FString GeometryName = RenderingFacade.GetGeometryName()[GeometryIndex];
401       Объявляет — FString SkeletalMeshName = GeometryName.IsEmpty() ? FString("SK_DataflowSkeletalMesh_") + FString::FromInt(GeometryIndex) : GeometryName;
402       Записывает в SkeletalMeshName значение MakeUniqueObjectName(NodeOwner, USkeletalMesh::StaticClass(), *SkeletalMeshName, EUniqueObjectNameOptions::GloballyUnique).ToString()
403       Вызывает SkeletalMeshes.Add(NewObject<USkeletalMesh>(NodeOwner, FName(*SkeletalMeshName), RF_Transient))
407   Объявляет — TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh, SkeletalMesh);
408   Если (bNeedsConstruction && InSkeletalMesh)
410     Записывает в bValidSkeletalMeshes значение UE::Dataflow::Private::BuildSkeletalMeshes(SkeletalMeshes, RenderCollection, InSkeletalMesh->GetRefSkeleton())
411     Если (!bValidSkeletalMeshes)
413       Вызывает SkeletalMeshes.Reset()
416   Если (!SkeletalMeshes.IsEmpty())
418     Цикл — for(int32 GeometryIndex = 0; GeometryIndex < NumGeometry; ++GeometryIndex)
420       Объявляет — FName SkeletalMeshName(FString("Dataflow_SkeletalMesh") + FString::FromInt(GeometryIndex));
421       Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = NewObject<USkeletalMeshComponent>(RootActor, SkeletalMeshName);
422       Вызывает SkeletalMeshComponent->SetSkeletalMesh(SkeletalMeshes[GeometryIndex])
423       Объявляет — UMaterial* DefaultTwoSidedMaterial = Cast<UMaterial>(StaticLoadObject(UMaterial::StaticClass(), NULL, TEXT("/Engine/EditorMaterials/Dataflow/DataflowTwoSidedVertexMaterial")));
424       Вызывает SkeletalMeshComponent->SetMaterial(0, DefaultTwoSidedMaterial)
425       Вызывает PrimitiveComponents.Add(SkeletalMeshComponent)
```

<a id="sym-135074"></a>

## FDataflowCollectionEditSkinWeightsNode::AddPrimitiveComponents::__anonec52e4270102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 311 · function

```
FDataflowCollectionEditSkinWeightsNode::AddPrimitiveComponents::__anonec52e4270102(int32 GeometryIndex)
```

Лямбда AST · строки 311–374

```
310 Захват лямбды — [this, &RenderingFacade, &InSkeletalMesh]
312 Объявляет — TObjectPtr<UDynamicMesh> DynamicMeshObject = DynamicMeshes[GeometryIndex];
313 Вызывает check(DynamicMeshObject && DynamicMeshObject->GetMeshPtr())
315 Объявляет — FDynamicMesh3& DynamicMesh = DynamicMeshObject->GetMeshRef();
316 Вызывает UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(RenderingFacade, GeometryIndex, DynamicMesh)
318 Если (InSkeletalMesh)
320   Объявляет — const FReferenceSkeleton& RefSkeleton = InSkeletalMesh->GetRefSkeleton();
321   Объявляет — const int32 NumBones = RefSkeleton.GetRawBoneNum();
322   Если (NumBones)
324     Объявляет — using namespace UE::Geometry;
325     Если (FDynamicMeshAttributeSet* Attributes = DynamicMesh.Attributes())
327       Вызывает Attributes->EnableBones(NumBones)
328       Объявляет — FDynamicMeshBoneNameAttribute* BoneNameAttrib = Attributes->GetBoneNames();
329       Объявляет — FDynamicMeshBoneParentIndexAttribute* BoneParentIndices = Attributes->GetBoneParentIndices();
330       Объявляет — FDynamicMeshBonePoseAttribute* BonePoses = Attributes->GetBonePoses();
331       Объявляет — FDynamicMeshBoneColorAttribute* BoneColors = Attributes->GetBoneColors();
333       Цикл — for (int32 BoneIdx = 0; BoneIdx < NumBones; ++BoneIdx)
335         Вызывает BoneNameAttrib->SetValue(BoneIdx, RefSkeleton.GetRawRefBoneInfo()[BoneIdx].Name)
336         Вызывает BoneParentIndices->SetValue(BoneIdx, RefSkeleton.GetRawRefBoneInfo()[BoneIdx].ParentIndex)
337         Вызывает BonePoses->SetValue(BoneIdx, RefSkeleton.GetRawRefBonePose()[BoneIdx])
338         Вызывает BoneColors->SetValue(BoneIdx, FVector4f::One())
341       Если (VertexSkinWeights.Num() > 0)
343         Объявляет — FDynamicMeshVertexSkinWeightsAttribute* SkinWeights = Attributes->GetSkinWeightsAttribute(FSkeletalMeshAttributesShared::DefaultSkinWeightProfileName);
345         Объявляет — TArray<int32> BoneIndices;
346         Объявляет — TArray<float> BoneWeights;
349         Объявляет — const int32 GeometryVertexOffset = RenderingFacade.GetVertexStart()[GeometryIndex];
351         Объявляет — FNonManifoldMappingSupport NonManifoldMappingSupport(DynamicMesh);
352         Перебор — for (int32 MeshVertexIndex : DynamicMesh.VertexIndicesItr())
354           Вызывает BoneIndices.Reset()
355           Вызывает BoneWeights.Reset()
358           Объявляет — const int32 GlobalVertexIndex = GeometryVertexOffset + NonManifoldMappingSupport.GetOriginalNonManifoldVertexID(MeshVertexIndex);
359           Вызывает VertexSkinWeights.ToArrays(GlobalVertexIndex, BoneIndices, BoneWeights)
360           Вызывает check(BoneIndices.Num() == BoneWeights.Num())
362           Объявляет — UE::AnimationCore::FBoneWeights WeightsData;
363           Объявляет — const int32 NumWeights = BoneIndices.Num();
364           Цикл — for (int32 WeightIndex = 0; WeightIndex < NumWeights; ++WeightIndex)
366             Вызывает WeightsData.SetBoneWeight(BoneIndices[WeightIndex], BoneWeights[WeightIndex])
368           Вызывает SkinWeights->SetValue(MeshVertexIndex, WeightsData)
```

<a id="sym-135075"></a>

## FDataflowCollectionEditSkinWeightsNode::OnPropertyChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 431 · function

```
void FDataflowCollectionEditSkinWeightsNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 431–437

```
433 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FDataflowCollectionEditSkinWeightsNode, SkeletalMesh))
435   Вызывает VertexSkinWeights.Reset()
```

<a id="sym-135076"></a>

## FDataflowCollectionEditSkinWeightsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 439 · function

```
void FDataflowCollectionEditSkinWeightsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 439–495

```
441 Объявляет — using namespace UE::Dataflow;
444 Объявляет — FCollectionAttributeKey BoneIndicesKeyValue = GetBoneIndicesKey(Context);
445 Объявляет — FCollectionAttributeKey BoneWeightsKeyValue = GetBoneWeightsKey(Context);
447 Если (Out->IsA<FManagedArrayCollection>(&Collection))
450   Объявляет — FManagedArrayCollection InCollection = GetValue<FManagedArrayCollection>(Context, &Collection);
452   Если (!BoneIndicesKeyValue.Attribute.IsEmpty() && !BoneWeightsKeyValue.Attribute.IsEmpty() )
454     Объявляет — TArray<TArray<float>> SetupWeights, FinalWeights;
455     Объявляет — TArray<TArray<int32>> SetupIndices, FinalIndices;
457     Если (GetAttributeWeights(InCollection, BoneIndicesKeyValue, BoneWeightsKeyValue, SetupIndices, SetupWeights, bCompressSkinWeights))
459       Вызывает FinalIndices.SetNum(SetupIndices.Num())
460       Вызывает FinalWeights.SetNum(SetupWeights.Num())
462       Вызывает ExtractVertexWeights(Context, SetupIndices, SetupWeights, TArrayView<TArray<int32>>(FinalIndices.GetData(), FinalIndices.Num()), TArrayView<TArray<float>>(FinalWeights.GetData(), FinalWeights.Num()))
465       Вызывает SetAttributeWeights(InCollection, BoneIndicesKeyValue, BoneWeightsKeyValue, FinalIndices, FinalWeights)
467     Иначе
469       Вызывает Context.Error(LOCTEXT("EmptyAttributes", "Invalid attributes names, enter valid attribute name or connect valid attribute keys to inputs"), this, Out)
472   Иначе
474     Если (BoneIndicesKeyValue.Attribute.IsEmpty())
476       Вызывает Context.Error(LOCTEXT("EmptyBoneIndicesAttributes", "Bone indices attribute name is empty, enter a valid attribute name or connect valid attribute key to inputs"), this, Out)
479     Если (BoneWeightsKeyValue.Attribute.IsEmpty())
481       Вызывает Context.Error(LOCTEXT("EmptyBoneWeightsAttributes", "Bone weights attribute name is empty, enter a valid attribute name or connect valid attribute key to inputs"), this, Out)
485   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
487 Иначе
487   Если (Out->IsA<FCollectionAttributeKey>(&BoneIndicesKey))
489     Вызывает SetValue(Context, MoveTemp(BoneIndicesKeyValue), &BoneIndicesKey)
491   Иначе
491     Если (Out->IsA<FCollectionAttributeKey>(&BoneWeightsKey))
493       Вызывает SetValue(Context, MoveTemp(BoneWeightsKeyValue), &BoneWeightsKey)
```

<a id="sym-135077"></a>

## FDataflowCollectionEditSkinWeightsNode::ComputeInputRefSkeletonHashFromInput

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 497 · function

```
int32 FDataflowCollectionEditSkinWeightsNode::ComputeInputRefSkeletonHashFromInput(UE::Dataflow::FContext & Context) const
```

AST · строки 497–505

```
499 Объявляет — const TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh, SkeletalMesh);
500 Если (InSkeletalMesh)
502   Возвращает UE::Dataflow::Private::ComputeHasFromRefSkeleton(InSkeletalMesh->GetRefSkeleton())
504 Возвращает 0
```

<a id="sym-135078"></a>

## FDataflowCollectionEditSkinWeightsNode::ReportVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 507 · function

```
void FDataflowCollectionEditSkinWeightsNode::ReportVertexWeights(UE::Dataflow::FContext & Context,const TArray<TArray<int32>> & SetupIndices,const TArray<TArray<float>> & SetupWeights,const TArray<TArray<int32>> & FinalIndices,const TArray<TArray<float>> & FinalWeights)
```

AST · строки 507–523

```
509 Вызывает check(SetupWeights.Num() == FinalWeights.Num())
510 Вызывает check(SetupWeights.Num() == SetupIndices.Num())
511 Вызывает check(FinalWeights.Num() == FinalIndices.Num())
514 Записывает в SkinWeightsRefSkeletonHash значение ComputeInputRefSkeletonHashFromInput(Context)
517 Вызывает VertexSkinWeights.SetNum(FinalWeights.Num())
519 Цикл — for (int32 VertexIndex = 0, NumVertices = FinalWeights.Num(); VertexIndex < NumVertices; ++VertexIndex)
521   Вызывает VertexSkinWeights.FromArrays(VertexIndex, FinalIndices[VertexIndex], FinalWeights[VertexIndex])
```

<a id="sym-135079"></a>

## FDataflowCollectionEditSkinWeightsNode::ExtractVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 525 · function

```
void FDataflowCollectionEditSkinWeightsNode::ExtractVertexWeights(UE::Dataflow::FContext & Context,const TArray<TArray<int32>> & SetupIndices,const TArray<TArray<float>> & SetupWeights,TArrayView<TArray<int32>> FinalIndices,TArrayView<TArray<float>> FinalWeights) const
```

AST · строки 525–555

```
528 Вызывает check(SetupWeights.Num() == FinalWeights.Num())
529 Вызывает check(SetupWeights.Num() == SetupIndices.Num())
530 Вызывает check(FinalWeights.Num() == FinalIndices.Num())
533 Объявляет — const int32 RefSkeletonHashFromInput = ComputeInputRefSkeletonHashFromInput(Context);
535 Если (VertexSkinWeights.Num() == FinalWeights.Num() && RefSkeletonHashFromInput == SkinWeightsRefSkeletonHash)
537   Цикл — for (int32 VertexIndex = 0, NumVertices = FinalWeights.Num(); VertexIndex < NumVertices; ++VertexIndex)
539     Вызывает VertexSkinWeights.ToArrays(VertexIndex, FinalIndices[VertexIndex], FinalWeights[VertexIndex])
540     Если (FinalIndices[VertexIndex].IsEmpty())
542       Записывает в FinalWeights[VertexIndex] значение SetupWeights[VertexIndex]
543       Записывает в FinalIndices[VertexIndex] значение SetupIndices[VertexIndex]
547 Иначе
549   Цикл — for (int32 VertexIndex = 0, NumVertices = FinalWeights.Num(); VertexIndex < NumVertices; ++VertexIndex)
551     Записывает в FinalWeights[VertexIndex] значение SetupWeights[VertexIndex]
552     Записывает в FinalIndices[VertexIndex] значение SetupIndices[VertexIndex]
```

<a id="sym-135080"></a>

## FDataflowCollectionEditSkinWeightsNode::SetAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 557 · function

```
bool FDataflowCollectionEditSkinWeightsNode::SetAttributeWeights(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & InBoneIndicesKey,const FCollectionAttributeKey & InBoneWeightsKey,const TArray<TArray<int32>> & AttributeIndices,const TArray<TArray<float>> & AttributeWeights)
```

AST · строки 557–563

```
561 Возвращает UE::Dataflow::Private::SetAttributeValues<int32, FIntVector4, 4>(SelectedCollection, InBoneIndicesKey, AttributeIndices, INDEX_NONE, false) && UE::Dataflow::Private::SetAttributeValues<float, FVector4f, 4>(SelectedCollection, InBoneWeightsKey, AttributeWeights, 0.0f, true)
```

<a id="sym-135081"></a>

## FDataflowCollectionEditSkinWeightsNode::GetAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 565 · function

```
bool FDataflowCollectionEditSkinWeightsNode::GetAttributeWeights(FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & InBoneIndicesKey,const FCollectionAttributeKey & InBoneWeightsKey,TArray<TArray<int32>> & AttributeIndices,TArray<TArray<float>> & AttributeWeights,const bool bCanCompressSkinWeights)
```

AST · строки 565–576

```
569 Объявляет — const bool bValidAttributes = UE::Dataflow::Private::GetAttributeValues<int32, FIntVector4, 4>(SelectedCollection, InBoneIndicesKey, AttributeIndices, bCanCompressSkinWeights) && UE::Dataflow::Private::GetAttributeValues<float, FVector4f, 4>(SelectedCollection, InBoneWeightsKey, AttributeWeights, bCanCompressSkinWeights);
573 Вызывает UE::Dataflow::Private::CorrectSkinWeights(AttributeIndices, AttributeWeights)
575 Возвращает bValidAttributes
```

<a id="sym-135082"></a>

## FDataflowCollectionEditSkinWeightsNode::FillAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 578 · function

```
bool FDataflowCollectionEditSkinWeightsNode::FillAttributeWeights(const FManagedArrayCollection & SelectedCollection,const FCollectionAttributeKey & InBoneIndicesKey,const FCollectionAttributeKey & InBoneWeightsKey,TArray<TArray<int32>> & AttributeIndices,TArray<TArray<float>> & AttributeWeights)
```

AST · строки 578–589

```
582 Объявляет — const bool bValidAttributes = UE::Dataflow::Private::FillAttributeValues<int32, FIntVector4, 4>(SelectedCollection, InBoneIndicesKey, AttributeIndices) && UE::Dataflow::Private::FillAttributeValues<float, FVector4f, 4>(SelectedCollection, InBoneWeightsKey, AttributeWeights);
586 Вызывает UE::Dataflow::Private::CorrectSkinWeights(AttributeIndices, AttributeWeights)
588 Возвращает bValidAttributes
```

<a id="sym-135083"></a>

## FDataflowCollectionEditSkinWeightsNode::GetBoneIndicesKey

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 591 · function

```
FCollectionAttributeKey FDataflowCollectionEditSkinWeightsNode::GetBoneIndicesKey(UE::Dataflow::FContext & Context) const
```

AST · строки 591–603

```
594 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &BoneIndicesKey, BoneIndicesKey);
597 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
599   Записывает в Key.Group значение VertexGroup.Name.ToString()
600   Записывает в Key.Attribute значение BoneIndicesName
602 Возвращает Key
```

<a id="sym-135084"></a>

## FDataflowCollectionEditSkinWeightsNode::GetBoneWeightsKey

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 605 · function

```
FCollectionAttributeKey FDataflowCollectionEditSkinWeightsNode::GetBoneWeightsKey(UE::Dataflow::FContext & Context) const
```

AST · строки 605–617

```
608 Объявляет — FCollectionAttributeKey Key = GetValue(Context, &BoneWeightsKey, BoneWeightsKey);
611 Если (Key.Attribute.IsEmpty() && Key.Group.IsEmpty())
613   Записывает в Key.Group значение VertexGroup.Name.ToString()
614   Записывает в Key.Attribute значение BoneWeightsName
616 Возвращает Key
```

<a id="sym-135085"></a>

## FDataflowCollectionEditSkinWeightsNode::OnInvalidate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 619 · function

```
void FDataflowCollectionEditSkinWeightsNode::OnInvalidate()
```

AST · строки 619–624

```
621 Записывает в bValidSkeletalMeshes значение false
622 Вызывает DynamicMeshes.Reset()
623 Записывает в SkeletonObject значение nullptr
```

<a id="sym-135086"></a>

## FDataflowCollectionEditSkinWeightsNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 628 · function

```
void FDataflowCollectionEditSkinWeightsNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 628–647

```
632 Записывает в SkeletonObject значение nullptr
634 Объявляет — TObjectPtr<USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh, SkeletalMesh);
635 Если (InSkeletalMesh)
637   Записывает в SkeletonObject значение MakeDebugDrawObject<FDataflowDebugDrawSkeletonObject>( DataflowRenderingInterface.ModifyDataflowElements(), InSkeletalMesh->GetRefSkeleton())
640   Вызывает DataflowRenderingInterface.DrawObject(TRefCountPtr<IDataflowDebugDrawObject>(SkeletonObject))
642   Вызывает SkeletonObject->OnBoneSelectionChanged.AddLambda([this](const TArray<FName>& BoneNames) { OnBoneSelectionChanged.Broadcast(BoneNames); })
```

<a id="sym-135087"></a>

## FDataflowCollectionEditSkinWeightsNode::DebugDraw::__anonec52e4270202

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 643 · function

```
FDataflowCollectionEditSkinWeightsNode::DebugDraw::__anonec52e4270202(const TArray<FName>& BoneNames)
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — [this]
644 Вызывает OnBoneSelectionChanged.Broadcast(BoneNames)
```

<a id="sym-135088"></a>

## FDataflowCollectionEditSkinWeightsNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 649 · function

```
bool FDataflowCollectionEditSkinWeightsNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 649–652

```
651 Возвращает true
```

<a id="sym-135089"></a>

## FDataflowCollectionEditSkinWeightsNode::GetSkeletalMeshOffset

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 656 · function

```
int32 FDataflowCollectionEditSkinWeightsNode::GetSkeletalMeshOffset(const TObjectPtr<USkeletalMesh> & InSkeletalMesh) const
```

AST · строки 656–673

```
658 Ветка препроцессора — #if WITH_EDITORONLY_DATA
659   Объявляет — int32 SkeletalMeshOffset = 0;
660   Цикл — for(int32 SkeletalMeshIndex = 0, NumMeshes = SkeletalMeshes.Num(); SkeletalMeshIndex < NumMeshes; ++SkeletalMeshIndex)
662     Если (SkeletalMeshes[SkeletalMeshIndex] == InSkeletalMesh)
664       Возвращает SkeletalMeshOffset
666     Иначе
666       Если (FMeshDescription* MeshDescription = SkeletalMeshes[SkeletalMeshIndex]->GetMeshDescription(0))
668         Обновляет SkeletalMeshOffset операцией += с MeshDescription->Vertices().Num()
672 Возвращает INDEX_NONE
```

<a id="sym-135090"></a>

## FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::FEditNodeToolChange

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 681 · function

```
FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::FEditNodeToolChange(const FDataflowCollectionEditSkinWeightsNode & Node)
```

AST · строки 681–684

```
681 Инициализирует — : NodeGuid(Node.GetGuid()), SavedSkinWeightData(Node.VertexSkinWeights)
684 Пустое тело функции.
```

<a id="sym-135091"></a>

## FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::ToString

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 687 · function

```
FString FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::ToString() const
```

Возвращает результат TEXT с аргументами "FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает TEXT("FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange")
```

<a id="sym-135092"></a>

## FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::Apply

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 692 · function

```
void FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::Apply(UObject * Object)
```

Передаёт управление SwapApplyRevert с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 692–695

```
694 Вызывает SwapApplyRevert(Object)
```

<a id="sym-135093"></a>

## FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::Revert

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 697 · function

```
void FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::Revert(UObject * Object)
```

Передаёт управление SwapApplyRevert с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает SwapApplyRevert(Object)
```

<a id="sym-135094"></a>

## FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::SwapApplyRevert

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 702 · function

```
void FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange::SwapApplyRevert(UObject * Object)
```

AST · строки 702–715

```
704 Если (UDataflow* const Dataflow = Cast<UDataflow>(Object))
706   Если (const TSharedPtr<FDataflowNode> BaseNode = Dataflow->GetDataflow()->FindBaseNode(NodeGuid))
708     Если (FDataflowCollectionEditSkinWeightsNode* const Node = BaseNode->AsType<FDataflowCollectionEditSkinWeightsNode>())
710       Вызывает Swap(SavedSkinWeightData, Node->VertexSkinWeights)
711       Вызывает Node->Invalidate()
```

<a id="sym-135095"></a>

## FDataflowCollectionEditSkinWeightsNode::MakeEditNodeToolChange

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionEditSkinWeightsNode.cpp, строка 721 · function

```
TUniquePtr<FToolCommandChange> FDataflowCollectionEditSkinWeightsNode::MakeEditNodeToolChange()
```

AST · строки 721–724

```
723 Возвращает MakeUnique<FDataflowCollectionEditSkinWeightsNode::FEditNodeToolChange>(*this)
```

<a id="sym-135096"></a>

## FDataflowCollectionSetSkinningSkeletalMesh::FDataflowCollectionSetSkinningSkeletalMesh

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionSetSkinningSkeletalMesh.cpp, строка 10 · function

```
FDataflowCollectionSetSkinningSkeletalMesh::FDataflowCollectionSetSkinningSkeletalMesh(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–18

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterInputConnection(&Collection)
14 Вызывает RegisterInputConnection(&SkeletalMesh)
15 Вызывает RegisterInputConnection(&GeometrySelection)
16 Вызывает RegisterInputConnection(&LODIndex).SetCanHidePin(true).SetPinIsHidden(true)
17 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-135097"></a>

## FDataflowCollectionSetSkinningSkeletalMesh::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionSetSkinningSkeletalMesh.cpp, строка 21 · function

```
void FDataflowCollectionSetSkinningSkeletalMesh::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 21–46

```
23 Если (Out->IsA(&Collection))
25   Объявляет — FManagedArrayCollection GeometryCollection = GetValue(Context, &Collection);
26   Объявляет — GeometryCollection::Facades::FVertexBoneWeightsFacade SkinningFacade(GeometryCollection, false);
27   Вызывает SkinningFacade.DefineSchema()
29   Объявляет — const TObjectPtr<USkeletalMesh> InputSkelMesh = GetValue(Context, &SkeletalMesh);
30   Объявляет — const FDataflowGeometrySelection InputSelection = GetValue(Context, &GeometrySelection);
31   Объявляет — const bool bValidSelection = InputSelection.IsValidForCollection(GeometryCollection);
33   Если (SkinningFacade.IsValid() && InputSkelMesh && InputSkelMesh->IsValidLODIndex(LODIndex))
35     Цикл — for (int32 GeometryIndex = 0; GeometryIndex < SkinningFacade.NumGeometry(); ++GeometryIndex)
37       Если (!bValidSelection || (bValidSelection && InputSelection.IsSelected(GeometryIndex)))
39         Вызывает SkinningFacade.ModifyGeometryBinding(GeometryIndex, InputSkelMesh, LODIndex)
44   Вызывает SetValue(Context, MoveTemp(GeometryCollection), &Collection)
```

<a id="sym-135098"></a>

## FDataflowCollectionSetSkinningSkeletalMesh::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionSetSkinningSkeletalMesh.h, строка 27 · prototype

```
void FDataflowCollectionSetSkinningSkeletalMesh::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135097)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-135099"></a>

## UE::Dataflow::Private::CreateSkeletalMesh

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionSkeletalMeshUtils.h, строка 24 · function

```
bool UE::Dataflow::Private::CreateSkeletalMesh(USkeletalMesh * SkeletalMesh,const TArray<UE::Geometry::FDynamicMesh3> & DynamicMeshes,const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 24–79

```
26 Ветка препроцессора — #if WITH_EDITOR
27   Объявляет — TArray<const FMeshDescription*> MeshDescriptions;
29   Ветка препроцессора — #if WITH_EDITORONLY_DATA
30     Вызывает SkeletalMesh->PreEditChange(nullptr)
31     Вызывает SkeletalMesh->GetImportedModel()->LODModels.Empty()
33   Вызывает SkeletalMesh->SetNumSourceModels(0)
35   Объявляет — TArray<FMeshDescription> LocalDescriptions;
36   Перебор — for (const UE::Geometry::FDynamicMesh3& DynamicMesh : DynamicMeshes)
39     Объявляет — FMeshDescription& MeshDescription = LocalDescriptions.AddDefaulted_GetRef();
42     Объявляет — FSkeletalMeshAttributes Attributes(MeshDescription);
43     Вызывает Attributes.Register()
46     Объявляет — FConversionToMeshDescriptionOptions ConverterOptions;
47     Объявляет — FDynamicMeshToMeshDescription Converter(ConverterOptions);
48     Вызывает Converter.Convert(&DynamicMesh, MeshDescription, false)
51     Вызывает MeshDescriptions.Add(&MeshDescription)
54   Объявляет — TArray<FSkeletalMaterial> Materials;
55   Объявляет — TConstArrayView<FSkeletalMaterial> MaterialView;
58   Если (MaterialView.IsEmpty())
60     Вызывает Materials.Add( UMaterial::GetDefaultMaterial(MD_Surface))
61     Записывает в MaterialView значение Materials
64   Объявляет — FStaticToSkeletalMeshConverter::FInitializationParams Parameters;
65   Записывает в Parameters.Materials значение MaterialView
66   Записывает в Parameters.bRecomputeNormals значение false
67   Записывает в Parameters.bRecomputeTangents значение false
68   Записывает в Parameters.bCacheOptimize значение false
70   Если (!FStaticToSkeletalMeshConverter::InitializeSkeletalMeshFromMeshDescriptions( SkeletalMesh, MeshDescriptions, ReferenceSkeleton, Parameters))
73     Возвращает false
75   Возвращает true
76   Ветка препроцессора — #else
77     Возвращает false
```

<a id="sym-135100"></a>

## UE::Dataflow::Private::BuildSkeletalMeshes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionSkeletalMeshUtils.h, строка 81 · function

```
bool UE::Dataflow::Private::BuildSkeletalMeshes(TArray<TObjectPtr<USkeletalMesh>> & SkeletalMeshes,const TSharedPtr<const FManagedArrayCollection> & RenderCollection,const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 81–109

```
84 Если (RenderCollection.IsValid())
86   Объявляет — GeometryCollection::Facades::FRenderingFacade Facade(*RenderCollection);
87   Если (Facade.IsValid())
89     Объявляет — bool bValidSkeletalMeshes = true;
90     Объявляет — const int32 NumGeometry = Facade.NumGeometry();
92     Если (NumGeometry == SkeletalMeshes.Num())
94       Цикл — for (int32 MeshIndex = 0; MeshIndex < NumGeometry; ++MeshIndex)
96         Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
97         Вызывает UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(Facade, MeshIndex, DynamicMesh)
99         Если (!CreateSkeletalMesh(SkeletalMeshes[MeshIndex], {DynamicMesh}, ReferenceSkeleton))
101           Записывает в bValidSkeletalMeshes значение false
105     Возвращает bValidSkeletalMeshes
108 Возвращает false
```

<a id="sym-135101"></a>

## UE::Dataflow::Private::ComputeHasFromRefSkeleton

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowCollectionSkeletalMeshUtils.h, строка 111 · function

```
int32 UE::Dataflow::Private::ComputeHasFromRefSkeleton(const FReferenceSkeleton & ReferenceSkeleton)
```

AST · строки 111–124

```
113 Объявляет — const TArray<FMeshBoneInfo>& BonesInfo = ReferenceSkeleton.GetRefBoneInfo();
114 Объявляет — int32 Hash = 0;
115 Перебор — for (const FMeshBoneInfo& BoneInfo : BonesInfo)
117   Записывает в Hash значение HashCombine(Hash, HashCombine( GetTypeHash(BoneInfo.Name), GetTypeHash(BoneInfo.ParentIndex) ))
123 Возвращает Hash
```

<a id="sym-135102"></a>

## UE::Dataflow::RegisterContextOverridesNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowContextOverridesNodes.cpp, строка 11 · function

```
void UE::Dataflow::RegisterContextOverridesNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FFloatOverrideDataflowNode. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFloatOverrideDataflowNode)
```

<a id="sym-135103"></a>

## FFloatOverrideDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowContextOverridesNodes.cpp, строка 17 · function

```
void FFloatOverrideDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 17–29

```
19 Если (Out->IsA<float>(&ValueOut))
21   Объявляет — float Value = 0.f;
22   Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
24     Объявляет — FString Result = UE::Dataflow::Reflection::FindOverrideProperty< FString >(EngineContext->Owner, PropertyName, KeyName);
25     Записывает в Value значение FCString::Atof(*Result)
27   Вызывает SetValue(Context, Value, &ValueOut)
```

<a id="sym-135104"></a>

## FFloatOverrideDataflowNode::FFloatOverrideDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowContextOverridesNodes.h, строка 29 · function

```
FFloatOverrideDataflowNode::FFloatOverrideDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 29–33

```
30 Инициализирует — : FDataflowNode(InParam, InGuid)
32 Вызывает RegisterOutputConnection(&ValueOut)
```

<a id="sym-135105"></a>

## FFloatOverrideDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowContextOverridesNodes.h, строка 35 · prototype

```
UE_API void FFloatOverrideDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135103)

<a id="sym-135106"></a>

## UE::Dataflow::RegisterContextOverridesNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowContextOverridesNodes.h, строка 41 · prototype

```
void UE::Dataflow::RegisterContextOverridesNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135102)

<a id="sym-135107"></a>

## UE::Dataflow::RegisterGetCollectionBoundsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowGetCollectionBoundsNode.cpp, строка 17 · function

```
void UE::Dataflow::RegisterGetCollectionBoundsNode()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowGetCollectionBoundsNode. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetCollectionBoundsNode)
```

<a id="sym-135108"></a>

## FDataflowGetCollectionBoundsNode::FDataflowGetCollectionBoundsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowGetCollectionBoundsNode.cpp, строка 25 · function

```
FDataflowGetCollectionBoundsNode::FDataflowGetCollectionBoundsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 25–33

```
26 Инициализирует — : FDataflowNode(InParam, InGuid)
28 Вызывает RegisterInputConnection(&Collection)
29 Вызывает RegisterInputConnection(&Selection)
30 Вызывает RegisterOutputConnection(&Collection, &Collection)
31 Вызывает RegisterOutputConnection(&Bounds)
32 Вызывает RegisterOutputConnection(&Sphere)
```

<a id="sym-135109"></a>

## FDataflowGetCollectionBoundsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowGetCollectionBoundsNode.cpp, строка 35 · function

```
void FDataflowGetCollectionBoundsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 35–185

```
37 Если (Out->IsA(&Collection))
39   Вызывает SafeForwardInput(Context, &Collection, &Collection)
40   Завершает вызов без значения
42 Иначе
42   Если (Out->IsA(&Bounds) || Out->IsA(&Sphere))
44     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection, Collection);
45     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
47     Объявляет — const FDataflowInput* SelectionInput = FindInput(&Selection);
48     Если (SelectionInput)
50       Объявляет — const FName InGroupName = FDataflowSelection::GetSelectionTypeFromCollection(*SelectionInput);
52       Если (InGroupName != NAME_None && InCollection.HasGroup(InGroupName))
54         Объявляет — const FDataflowSelection& InSelection = GetValue(Context, &Selection);
55         Объявляет — TArray<int32> SelectionArray;
57         Если (InSelection.AnySelected())
59           Если (InGroupName == FDataflowVertexSelection::VerticesGroupName)
61             Записывает в SelectionArray значение InSelection.AsArray()
63           Иначе
63             Если (InGroupName == FDataflowTransformSelection::TransformGroupName)
65               Записывает в SelectionArray значение TransformSelectionFacade.ConvertTransformSelectionToVertexSelection(InSelection.AsArray())
67             Иначе
67               Если (InGroupName == FDataflowGeometrySelection::GeometryGroupName)
69                 Записывает в SelectionArray значение TransformSelectionFacade.ConvertGeometrySelectionToVertexSelection(InSelection.AsArray())
71               Иначе
71                 Если (InGroupName == FDataflowFaceSelection::FacesGroupName)
73                   Записывает в SelectionArray значение TransformSelectionFacade.ConvertFaceSelectionToVertexSelection(InSelection.AsArray())
75                 Иначе
75                   Если (InGroupName == FDataflowCurveSelection::CurveGroupName)
77                     Записывает в SelectionArray значение TransformSelectionFacade.ConvertCurveSelectionToVertexSelection(InSelection.AsArray())
79                   Иначе
81                     Вызывает SetError(Context, &Selection, LOCTEXT("CollectionSelectionConvertInvalidConversion", "Invalid conversion specified.").ToString())
82                     Завершает вызов без значения
85           Объявляет — TArray<FVector3f> VerticesInCollectionSpace;
86           Объявляет — TArray<FVector> SelectedVerticesInCollectionSpace;
87           Вызывает SelectedVerticesInCollectionSpace.Reserve(SelectionArray.Num())
89           Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
90           Вызывает MeshFacade.GetVerticesInCollectionSpace(VerticesInCollectionSpace)
93           Объявляет — FBox OutBox;
94           Цикл — for (int32 Index = 0; Index < SelectionArray.Num(); ++Index)
96             Если (VerticesInCollectionSpace.IsValidIndex(SelectionArray[Index]))
98               Обновляет OutBox операцией += с FVector(VerticesInCollectionSpace[SelectionArray[Index]])
99               Вызывает SelectedVerticesInCollectionSpace.Add(FVector(VerticesInCollectionSpace[SelectionArray[Index]]))
103           Вызывает SetValue(Context, OutBox, &Bounds)
106           Если (SelectedVerticesInCollectionSpace.Num() > 0)
108             Объявляет — FSphere OutSphere(&SelectedVerticesInCollectionSpace[0], SelectedVerticesInCollectionSpace.Num());
110             Вызывает SetValue(Context, OutSphere, &Sphere)
112           Иначе
114             Вызывает SetValue(Context, FSphere(), &Sphere)
117           Завершает вызов без значения
122     Объявляет — const FName InVertexGroupName = VertexGroup.Name;
123     Если (InCollection.HasGroup(InVertexGroupName))
125       Объявляет — GeometryCollection::Facades::FBoundsFacade BoundsFacade(InCollection);
126       Если (BoundsFacade.IsValid())
128         Объявляет — const FBox OutBox = BoundsFacade.GetBoundingBoxInCollectionSpace();
129         Вызывает SetValue(Context, OutBox, &Bounds)
131         Объявляет — const FSphere OutSphere = BoundsFacade.GetBoundingSphereInCollectionSpace();
132         Вызывает SetValue(Context, OutSphere, &Sphere)
134         Завершает вызов без значения
139       Объявляет — const TManagedArray<FVector3f>* VertexAttribute = InCollection.FindAttribute<FVector3f>("RenderPosition", InVertexGroupName);
140       Если (!VertexAttribute)
143         Записывает в VertexAttribute значение InCollection.FindAttribute<FVector3f>("SimPosition3D", InVertexGroupName)
145       Если (VertexAttribute && VertexAttribute->Num() > 0)
147         Объявляет — TArray<FVector> Vertices;
148         Вызывает Vertices.Reserve(VertexAttribute->Num())
150         Объявляет — FBox OutBox;
151         Цикл — for (int32 Index = 0; Index < VertexAttribute->Num(); ++Index)
153           Обновляет OutBox операцией += с FVector((*VertexAttribute)[Index])
155           Вызывает Vertices.Add(FVector((*VertexAttribute)[Index]))
157         Вызывает SetValue(Context, OutBox, &Bounds)
159         Если (Vertices.Num() > 0)
161           Объявляет — FSphere OutSphere(&Vertices[0], Vertices.Num());
162           Вызывает SetValue(Context, OutSphere, &Sphere)
164         Иначе
166           Вызывает SetValue(Context, FSphere(), &Sphere)
169         Завершает вызов без значения
172       Вызывает Context.Warning(LOCTEXT("NoVertexPosition_Msg", "No valid vertex position attribute could be found in this collection, bounds will be empty"), this, Out)
174     Иначе
176       Вызывает Context.Error(LOCTEXT("InvalidVertexGroup_Msg", "Vertex group does not exists, bounds will be empty"), this, Out)
179     Объявляет — const FBox OutBox(EForceInit::ForceInitToZero);
180     Вызывает SetValue(Context, OutBox, &Bounds)
182     Объявляет — const FSphere OutSphere(EForceInit::ForceInitToZero);
183     Вызывает SetValue(Context, OutSphere, &Sphere)
```

<a id="sym-135110"></a>

## FDataflowGetCollectionBoundsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowGetCollectionBoundsNode.h, строка 44 · prototype

```
void FDataflowGetCollectionBoundsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135109)

<a id="sym-135111"></a>

## UE::Dataflow::RegisterGetCollectionBoundsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowGetCollectionBoundsNode.h, строка 49 · prototype

```
void UE::Dataflow::RegisterGetCollectionBoundsNode()
```

[Разбор связанной реализации](symbols-0136.md#sym-135107)

<a id="sym-135112"></a>

## UE::Dataflow::DataflowMeshMakeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 39 · function

```
void UE::Dataflow::DataflowMeshMakeNodes()
```

AST · строки 39–59

```
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSphereMeshDataflowNode_v2)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCapsuleMeshDataflowNode_v2)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCylinderMeshDataflowNode_v2)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeBoxMeshDataflowNode_v2)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeDiscMeshDataflowNode_v2)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeStairMeshDataflowNode_v2)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeRectangleMeshDataflowNode_v2)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeTorusMeshDataflowNode_v2)
51 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSphereMeshDataflowNode)
52 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCapsuleMeshDataflowNode)
53 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeCylinderMeshDataflowNode)
54 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeBoxMeshDataflowNode)
55 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeDiscMeshDataflowNode)
56 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeStairMeshDataflowNode)
57 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeRectangleMeshDataflowNode)
58 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeTorusMeshDataflowNode)
```

<a id="sym-135113"></a>

## FMakeSphereMeshDataflowNode::FMakeSphereMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 64 · function

```
FMakeSphereMeshDataflowNode::FMakeSphereMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 64–68

```
65 Инициализирует — : FDataflowNode(InParam, InGuid)
67 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135114"></a>

## FMakeSphereMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 70 · function

```
void FMakeSphereMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 70–91

```
72 Объявляет — using namespace UE::Geometry;
74 Если (Out->IsA(&Mesh))
76   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
77   Вызывает NewMesh->Reset()
79   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
81   Объявляет — FSphereGenerator SphereGenerator;
82   Записывает в SphereGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
83   Записывает в SphereGenerator.NumPhi значение FMath::Max(3, NumPhi)
84   Записывает в SphereGenerator.NumTheta значение FMath::Max(3, NumTheta)
85   Записывает в SphereGenerator.bPolygroupPerQuad значение false
86   Вызывает SphereGenerator.Generate()
88   Вызывает DynMesh.Copy(&SphereGenerator)
89   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135115"></a>

## FMakeSphereMeshDataflowNode_v2::FMakeSphereMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 93 · function

```
FMakeSphereMeshDataflowNode_v2::FMakeSphereMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 93–97

```
94 Инициализирует — : FDataflowNode(InParam, InGuid)
96 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135116"></a>

## FMakeSphereMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 99 · function

```
void FMakeSphereMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 99–121

```
101 Объявляет — using namespace UE::Geometry;
103 Если (Out->IsA(&Mesh))
105   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
107   Объявляет — FSphereGenerator SphereGenerator;
108   Записывает в SphereGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
109   Записывает в SphereGenerator.NumPhi значение FMath::Max(3, NumPhi)
110   Записывает в SphereGenerator.NumTheta значение FMath::Max(3, NumTheta)
111   Записывает в SphereGenerator.bPolygroupPerQuad значение false
112   Вызывает SphereGenerator.Generate()
114   Объявляет — FDynamicMesh3 DynMesh;
115   Вызывает DynMesh.Copy(&SphereGenerator)
117   Вызывает NewMesh->SetDynamicMesh(DynMesh)
119   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135117"></a>

## FMakeCapsuleMeshDataflowNode::FMakeCapsuleMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 125 · function

```
FMakeCapsuleMeshDataflowNode::FMakeCapsuleMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 125–129

```
126 Инициализирует — : FDataflowNode(InParam, InGuid)
128 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135118"></a>

## FMakeCapsuleMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 131 · function

```
void FMakeCapsuleMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 131–154

```
133 Объявляет — using namespace UE::Geometry;
135 Если (Out->IsA(&Mesh))
137   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
138   Вызывает NewMesh->Reset()
140   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
142   Объявляет — FCapsuleGenerator CapsuleGenerator;
143   Записывает в CapsuleGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
144   Записывает в CapsuleGenerator.SegmentLength значение FMath::Max(FMathf::ZeroTolerance, SegmentLength)
145   Записывает в CapsuleGenerator.NumHemisphereArcSteps значение FMath::Max(5, NumHemisphereArcSteps)
146   Записывает в CapsuleGenerator.NumCircleSteps значение FMath::Max(3, NumCircleSteps)
147   Записывает в CapsuleGenerator.NumSegmentSteps значение FMath::Max(0, NumSegmentSteps)
148   Записывает в CapsuleGenerator.bPolygroupPerQuad значение false
149   Вызывает CapsuleGenerator.Generate()
151   Вызывает DynMesh.Copy(&CapsuleGenerator)
152   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135119"></a>

## FMakeCapsuleMeshDataflowNode_v2::FMakeCapsuleMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 156 · function

```
FMakeCapsuleMeshDataflowNode_v2::FMakeCapsuleMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 156–160

```
157 Инициализирует — : FDataflowNode(InParam, InGuid)
159 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135120"></a>

## FMakeCapsuleMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 162 · function

```
void FMakeCapsuleMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 162–186

```
164 Объявляет — using namespace UE::Geometry;
166 Если (Out->IsA(&Mesh))
168   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
170   Объявляет — FCapsuleGenerator CapsuleGenerator;
171   Записывает в CapsuleGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
172   Записывает в CapsuleGenerator.SegmentLength значение FMath::Max(FMathf::ZeroTolerance, SegmentLength)
173   Записывает в CapsuleGenerator.NumHemisphereArcSteps значение FMath::Max(5, NumHemisphereArcSteps)
174   Записывает в CapsuleGenerator.NumCircleSteps значение FMath::Max(3, NumCircleSteps)
175   Записывает в CapsuleGenerator.NumSegmentSteps значение FMath::Max(0, NumSegmentSteps)
176   Записывает в CapsuleGenerator.bPolygroupPerQuad значение false
177   Вызывает CapsuleGenerator.Generate()
179   Объявляет — FDynamicMesh3 DynMesh;
180   Вызывает DynMesh.Copy(&CapsuleGenerator)
182   Вызывает NewMesh->SetDynamicMesh(DynMesh)
184   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135121"></a>

## FMakeCylinderMeshDataflowNode::FMakeCylinderMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 190 · function

```
FMakeCylinderMeshDataflowNode::FMakeCylinderMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 190–194

```
191 Инициализирует — : FDataflowNode(InParam, InGuid)
193 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135122"></a>

## FMakeCylinderMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 196 · function

```
void FMakeCylinderMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 196–220

```
198 Объявляет — using namespace UE::Geometry;
200 Если (Out->IsA(&Mesh))
202   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
203   Вызывает NewMesh->Reset()
205   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
207   Объявляет — FCylinderGenerator CylinderGenerator;
208   Записывает в CylinderGenerator.Radius[0] значение FMath::Max(FMathf::ZeroTolerance, Radius1)
209   Записывает в CylinderGenerator.Radius[1] значение FMath::Max(FMathf::ZeroTolerance, Radius2)
210   Записывает в CylinderGenerator.Height значение FMath::Max(FMathf::ZeroTolerance, Height)
211   Записывает в CylinderGenerator.LengthSamples значение LengthSamples
212   Записывает в CylinderGenerator.AngleSamples значение AngleSamples
213   Записывает в CylinderGenerator.bCapped значение true
214   Записывает в CylinderGenerator.bPolygroupPerQuad значение false
215   Вызывает CylinderGenerator.Generate()
217   Вызывает DynMesh.Copy(&CylinderGenerator)
218   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135123"></a>

## FMakeCylinderMeshDataflowNode_v2::FMakeCylinderMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 222 · function

```
FMakeCylinderMeshDataflowNode_v2::FMakeCylinderMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 222–226

```
223 Инициализирует — : FDataflowNode(InParam, InGuid)
225 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135124"></a>

## FMakeCylinderMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 228 · function

```
void FMakeCylinderMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 228–253

```
230 Объявляет — using namespace UE::Geometry;
232 Если (Out->IsA(&Mesh))
234   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
236   Объявляет — FCylinderGenerator CylinderGenerator;
237   Записывает в CylinderGenerator.Radius[0] значение FMath::Max(FMathf::ZeroTolerance, Radius1)
238   Записывает в CylinderGenerator.Radius[1] значение FMath::Max(FMathf::ZeroTolerance, Radius2)
239   Записывает в CylinderGenerator.Height значение FMath::Max(FMathf::ZeroTolerance, Height)
240   Записывает в CylinderGenerator.LengthSamples значение LengthSamples
241   Записывает в CylinderGenerator.AngleSamples значение AngleSamples
242   Записывает в CylinderGenerator.bCapped значение true
243   Записывает в CylinderGenerator.bPolygroupPerQuad значение false
244   Вызывает CylinderGenerator.Generate()
246   Объявляет — FDynamicMesh3 DynMesh;
247   Вызывает DynMesh.Copy(&CylinderGenerator)
249   Вызывает NewMesh->SetDynamicMesh(DynMesh)
251   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135125"></a>

## FMakeBoxMeshDataflowNode::FMakeBoxMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 257 · function

```
FMakeBoxMeshDataflowNode::FMakeBoxMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 257–261

```
258 Инициализирует — : FDataflowNode(InParam, InGuid)
260 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135126"></a>

## FMakeBoxMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 263 · function

```
void FMakeBoxMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 263–283

```
265 Объявляет — using namespace UE::Geometry;
267 Если (Out->IsA(&Mesh))
269   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
270   Вызывает NewMesh->Reset()
272   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
274   Объявляет — FGridBoxMeshGenerator GridBoxMeshGenerator;
275   Записывает в GridBoxMeshGenerator.Box значение UE::Geometry::FOrientedBox3d(Center, 0.5 * Size)
276   Записывает в GridBoxMeshGenerator.EdgeVertices значение FIndex3i(SubdivisionsX + 1, SubdivisionsY + 1, SubdivisionsZ + 1)
277   Записывает в GridBoxMeshGenerator.bPolygroupPerQuad значение false
278   Вызывает GridBoxMeshGenerator.Generate()
280   Вызывает DynMesh.Copy(&GridBoxMeshGenerator)
281   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135127"></a>

## FMakeBoxMeshDataflowNode_v2::FMakeBoxMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 285 · function

```
FMakeBoxMeshDataflowNode_v2::FMakeBoxMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 285–289

```
286 Инициализирует — : FDataflowNode(InParam, InGuid)
288 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135128"></a>

## FMakeBoxMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 291 · function

```
void FMakeBoxMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 291–312

```
293 Объявляет — using namespace UE::Geometry;
295 Если (Out->IsA(&Mesh))
297   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
299   Объявляет — FGridBoxMeshGenerator GridBoxMeshGenerator;
300   Записывает в GridBoxMeshGenerator.Box значение UE::Geometry::FOrientedBox3d(Center, 0.5 * Size)
301   Записывает в GridBoxMeshGenerator.EdgeVertices значение FIndex3i(SubdivisionsX + 1, SubdivisionsY + 1, SubdivisionsZ + 1)
302   Записывает в GridBoxMeshGenerator.bPolygroupPerQuad значение false
303   Вызывает GridBoxMeshGenerator.Generate()
305   Объявляет — FDynamicMesh3 DynMesh;
306   Вызывает DynMesh.Copy(&GridBoxMeshGenerator)
308   Вызывает NewMesh->SetDynamicMesh(DynMesh)
310   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135129"></a>

## FMakeDiscMeshDataflowNode::FMakeDiscMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 316 · function

```
FMakeDiscMeshDataflowNode::FMakeDiscMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 316–320

```
317 Инициализирует — : FDataflowNode(InParam, InGuid)
319 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135130"></a>

## FMakeDiscMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 322 · function

```
void FMakeDiscMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 322–346

```
324 Объявляет — using namespace UE::Geometry;
326 Если (Out->IsA(&Mesh))
328   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
329   Вызывает NewMesh->Reset()
331   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
333   Объявляет — FDiscMeshGenerator DiscGenerator;
334   Записывает в DiscGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
335   Записывает в DiscGenerator.Normal значение FVector3f(Normal)
336   Записывает в DiscGenerator.AngleSamples значение AngleSamples
337   Записывает в DiscGenerator.RadialSamples значение RadialSamples
338   Записывает в DiscGenerator.StartAngle значение StartAngle
339   Записывает в DiscGenerator.EndAngle значение EndAngle
340   Записывает в DiscGenerator.bSinglePolygroup значение true
341   Вызывает DiscGenerator.Generate()
343   Вызывает DynMesh.Copy(&DiscGenerator)
344   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135131"></a>

## FMakeDiscMeshDataflowNode_v2::FMakeDiscMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 348 · function

```
FMakeDiscMeshDataflowNode_v2::FMakeDiscMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 348–352

```
349 Инициализирует — : FDataflowNode(InParam, InGuid)
351 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135132"></a>

## FMakeDiscMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 354 · function

```
void FMakeDiscMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 354–379

```
356 Объявляет — using namespace UE::Geometry;
358 Если (Out->IsA(&Mesh))
360   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
362   Объявляет — FDiscMeshGenerator DiscGenerator;
363   Записывает в DiscGenerator.Radius значение FMath::Max(FMathf::ZeroTolerance, Radius)
364   Записывает в DiscGenerator.Normal значение FVector3f(Normal)
365   Записывает в DiscGenerator.AngleSamples значение AngleSamples
366   Записывает в DiscGenerator.RadialSamples значение RadialSamples
367   Записывает в DiscGenerator.StartAngle значение StartAngle
368   Записывает в DiscGenerator.EndAngle значение EndAngle
369   Записывает в DiscGenerator.bSinglePolygroup значение true
370   Вызывает DiscGenerator.Generate()
372   Объявляет — FDynamicMesh3 DynMesh;
373   Вызывает DynMesh.Copy(&DiscGenerator)
375   Вызывает NewMesh->SetDynamicMesh(DynMesh)
377   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135133"></a>

## FMakeStairMeshDataflowNode::FMakeStairMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 383 · function

```
FMakeStairMeshDataflowNode::FMakeStairMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 383–387

```
384 Инициализирует — : FDataflowNode(InParam, InGuid)
386 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135134"></a>

## FMakeStairMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 389 · function

```
void FMakeStairMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 389–457

```
391 Объявляет — using namespace UE::Geometry;
393 Если (Out->IsA(&Mesh))
395   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
396   Вызывает NewMesh->Reset()
398   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
400   Если (StairType == EDataflowStairTypeEnum::Linear)
402     Объявляет — FLinearStairGenerator StairGenerator;
403     Записывает в StairGenerator.NumSteps значение NumSteps
404     Записывает в StairGenerator.StepWidth значение StepWidth
405     Записывает в StairGenerator.StepHeight значение StepHeight
406     Записывает в StairGenerator.StepDepth значение StepDepth
407     Записывает в StairGenerator.bScaleUVByAspectRatio значение true
408     Записывает в StairGenerator.bPolygroupPerQuad значение true
409     Вызывает StairGenerator.Generate()
411     Вызывает DynMesh.Copy(&StairGenerator)
413   Иначе
413     Если (StairType == EDataflowStairTypeEnum::Floating)
415       Объявляет — FFloatingStairGenerator StairGenerator;
416       Записывает в StairGenerator.NumSteps значение NumSteps
417       Записывает в StairGenerator.StepWidth значение StepWidth
418       Записывает в StairGenerator.StepHeight значение StepHeight
419       Записывает в StairGenerator.StepDepth значение StepDepth
420       Записывает в StairGenerator.bScaleUVByAspectRatio значение true
421       Записывает в StairGenerator.bPolygroupPerQuad значение true
422       Вызывает StairGenerator.Generate()
424       Вызывает DynMesh.Copy(&StairGenerator)
426     Иначе
426       Если (StairType == EDataflowStairTypeEnum::Curved)
428         Объявляет — FCurvedStairGenerator StairGenerator;
429         Записывает в StairGenerator.NumSteps значение NumSteps
430         Записывает в StairGenerator.StepWidth значение StepWidth
431         Записывает в StairGenerator.StepHeight значение StepHeight
432         Записывает в StairGenerator.CurveAngle значение CurveAngle
433         Записывает в StairGenerator.InnerRadius значение InnerRadius
434         Записывает в StairGenerator.bScaleUVByAspectRatio значение true
435         Записывает в StairGenerator.bPolygroupPerQuad значение true
436         Вызывает StairGenerator.Generate()
438         Вызывает DynMesh.Copy(&StairGenerator)
440       Иначе
440         Если (StairType == EDataflowStairTypeEnum::Spiral)
442           Объявляет — FSpiralStairGenerator StairGenerator;
443           Записывает в StairGenerator.NumSteps значение NumSteps
444           Записывает в StairGenerator.StepWidth значение StepWidth
445           Записывает в StairGenerator.StepHeight значение StepHeight
446           Записывает в StairGenerator.CurveAngle значение CurveAngle
447           Записывает в StairGenerator.InnerRadius значение InnerRadius
448           Записывает в StairGenerator.bScaleUVByAspectRatio значение true
449           Записывает в StairGenerator.bPolygroupPerQuad значение true
450           Вызывает StairGenerator.Generate()
452           Вызывает DynMesh.Copy(&StairGenerator)
455   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135135"></a>

## FMakeStairMeshDataflowNode_v2::FMakeStairMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 459 · function

```
FMakeStairMeshDataflowNode_v2::FMakeStairMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 459–463

```
460 Инициализирует — : FDataflowNode(InParam, InGuid)
462 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135136"></a>

## FMakeStairMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 465 · function

```
void FMakeStairMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 465–533

```
467 Объявляет — using namespace UE::Geometry;
469 Если (Out->IsA(&Mesh))
471   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
473   Объявляет — FDynamicMesh3 DynMesh;
474   Если (StairType == EDataflowStairTypeEnum::Linear)
476     Объявляет — FLinearStairGenerator StairGenerator;
477     Записывает в StairGenerator.NumSteps значение NumSteps
478     Записывает в StairGenerator.StepWidth значение StepWidth
479     Записывает в StairGenerator.StepHeight значение StepHeight
480     Записывает в StairGenerator.StepDepth значение StepDepth
481     Записывает в StairGenerator.bScaleUVByAspectRatio значение true
482     Записывает в StairGenerator.bPolygroupPerQuad значение true
483     Вызывает StairGenerator.Generate()
485     Вызывает DynMesh.Copy(&StairGenerator)
487   Иначе
487     Если (StairType == EDataflowStairTypeEnum::Floating)
489       Объявляет — FFloatingStairGenerator StairGenerator;
490       Записывает в StairGenerator.NumSteps значение NumSteps
491       Записывает в StairGenerator.StepWidth значение StepWidth
492       Записывает в StairGenerator.StepHeight значение StepHeight
493       Записывает в StairGenerator.StepDepth значение StepDepth
494       Записывает в StairGenerator.bScaleUVByAspectRatio значение true
495       Записывает в StairGenerator.bPolygroupPerQuad значение true
496       Вызывает StairGenerator.Generate()
498       Вызывает DynMesh.Copy(&StairGenerator)
500     Иначе
500       Если (StairType == EDataflowStairTypeEnum::Curved)
502         Объявляет — FCurvedStairGenerator StairGenerator;
503         Записывает в StairGenerator.NumSteps значение NumSteps
504         Записывает в StairGenerator.StepWidth значение StepWidth
505         Записывает в StairGenerator.StepHeight значение StepHeight
506         Записывает в StairGenerator.CurveAngle значение CurveAngle
507         Записывает в StairGenerator.InnerRadius значение InnerRadius
508         Записывает в StairGenerator.bScaleUVByAspectRatio значение true
509         Записывает в StairGenerator.bPolygroupPerQuad значение true
510         Вызывает StairGenerator.Generate()
512         Вызывает DynMesh.Copy(&StairGenerator)
514       Иначе
514         Если (StairType == EDataflowStairTypeEnum::Spiral)
516           Объявляет — FSpiralStairGenerator StairGenerator;
517           Записывает в StairGenerator.NumSteps значение NumSteps
518           Записывает в StairGenerator.StepWidth значение StepWidth
519           Записывает в StairGenerator.StepHeight значение StepHeight
520           Записывает в StairGenerator.CurveAngle значение CurveAngle
521           Записывает в StairGenerator.InnerRadius значение InnerRadius
522           Записывает в StairGenerator.bScaleUVByAspectRatio значение true
523           Записывает в StairGenerator.bPolygroupPerQuad значение true
524           Вызывает StairGenerator.Generate()
526           Вызывает DynMesh.Copy(&StairGenerator)
529   Вызывает NewMesh->SetDynamicMesh(DynMesh)
531   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135137"></a>

## FMakeRectangleMeshDataflowNode::FMakeRectangleMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 537 · function

```
FMakeRectangleMeshDataflowNode::FMakeRectangleMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 537–543

```
538 Инициализирует — : FDataflowNode(InParam, InGuid)
540 Вызывает RegisterInputConnection(&Origin).SetCanHidePin(true).SetPinIsHidden(true)
541 Вызывает RegisterInputConnection(&Normal).SetCanHidePin(true).SetPinIsHidden(true)
542 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135138"></a>

## FMakeRectangleMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 545 · function

```
void FMakeRectangleMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 545–572

```
547 Объявляет — using namespace UE::Geometry;
549 Если (Out->IsA(&Mesh))
551   Объявляет — const FVector InOrigin = GetValue(Context, &Origin);
552   Объявляет — const FVector InNormal = GetValue(Context, &Normal);
554   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
555   Вызывает NewMesh->Reset()
557   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
559   Объявляет — FRectangleMeshGenerator RectangleGenerator;
560   Записывает в RectangleGenerator.Origin значение InOrigin
561   Записывает в RectangleGenerator.Normal значение FVector3f(InNormal)
562   Записывает в RectangleGenerator.Width значение Width
563   Записывает в RectangleGenerator.Height значение Height
564   Записывает в RectangleGenerator.WidthVertexCount значение WidthVertexCount
565   Записывает в RectangleGenerator.HeightVertexCount значение HeightVertexCount
566   Записывает в RectangleGenerator.bSinglePolyGroup значение true
567   Вызывает RectangleGenerator.Generate()
569   Вызывает DynMesh.Copy(&RectangleGenerator)
570   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135139"></a>

## FMakeRectangleMeshDataflowNode_v2::FMakeRectangleMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 574 · function

```
FMakeRectangleMeshDataflowNode_v2::FMakeRectangleMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 574–580

```
575 Инициализирует — : FDataflowNode(InParam, InGuid)
577 Вызывает RegisterInputConnection(&Origin).SetCanHidePin(true).SetPinIsHidden(true)
578 Вызывает RegisterInputConnection(&Normal).SetCanHidePin(true).SetPinIsHidden(true)
579 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135140"></a>

## FMakeRectangleMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 582 · function

```
void FMakeRectangleMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 582–610

```
584 Объявляет — using namespace UE::Geometry;
586 Если (Out->IsA(&Mesh))
588   Объявляет — const FVector InOrigin = GetValue(Context, &Origin);
589   Объявляет — const FVector InNormal = GetValue(Context, &Normal);
591   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
593   Объявляет — FRectangleMeshGenerator RectangleGenerator;
594   Записывает в RectangleGenerator.Origin значение InOrigin
595   Записывает в RectangleGenerator.Normal значение FVector3f(InNormal)
596   Записывает в RectangleGenerator.Width значение Width
597   Записывает в RectangleGenerator.Height значение Height
598   Записывает в RectangleGenerator.WidthVertexCount значение WidthVertexCount
599   Записывает в RectangleGenerator.HeightVertexCount значение HeightVertexCount
600   Записывает в RectangleGenerator.bSinglePolyGroup значение true
601   Вызывает RectangleGenerator.Generate()
603   Объявляет — FDynamicMesh3 DynMesh;
604   Вызывает DynMesh.Copy(&RectangleGenerator)
606   Вызывает NewMesh->SetDynamicMesh(DynMesh)
608   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135141"></a>

## FMakeTorusMeshDataflowNode::FMakeTorusMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 614 · function

```
FMakeTorusMeshDataflowNode::FMakeTorusMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 614–619

```
615 Инициализирует — : FDataflowNode(InParam, InGuid)
617 Вызывает RegisterInputConnection(&Origin).SetCanHidePin(true).SetPinIsHidden(true)
618 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135142"></a>

## FMakeTorusMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 621 · function

```
void FMakeTorusMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 621–676

```
623 Объявляет — using namespace UE::Geometry;
625 Если (Out->IsA(&Mesh))
627   Объявляет — const FVector InOrigin = GetValue(Context, &Origin);
629   Объявляет — TObjectPtr<UDynamicMesh> NewMesh = NewObject<UDynamicMesh>();
630   Вызывает NewMesh->Reset()
632   Объявляет — FDynamicMesh3& DynMesh = NewMesh->GetMeshRef();
634   Объявляет — TArray<FVector3d> ProfileCurve;
634   Вызывает ProfileCurve.SetNumUninitialized(ProfileVertexCount)
635   Объявляет — TArray<FFrame3d> SweepCurve;
635   Вызывает SweepCurve.SetNumUninitialized(SweepVertexCount)
637   Объявляет — FVector Vec1(0.0, -Radius1, 0.0);
638   Объявляет — const float RotateAngle1 = 360.f / float(ProfileVertexCount);
641   Цикл — for (int32 Idx = 0; Idx < ProfileVertexCount; ++Idx)
643     Записывает в ProfileCurve[Idx] значение Vec1
645     Записывает в Vec1 значение Vec1.RotateAngleAxis(RotateAngle1, FVector::XAxisVector)
648   Объявляет — FVector Vec2(0.0, -Radius2, 0.0);
649   Объявляет — const float RotateAngle2 = 360.f / float(SweepVertexCount);
650   Объявляет — TQuaternion<double> Quat(FVector::ZAxisVector, RotateAngle2, true);
652   Объявляет — FFrame3d Frame;
655   Цикл — for (int32 Idx = 0; Idx < SweepVertexCount; ++Idx)
657     Объявляет — FFrame3d Frame1 = Frame;
658     Записывает в Frame1.Origin значение Vec2 + InOrigin
660     Записывает в SweepCurve[Idx] значение Frame1
662     Вызывает Frame.Rotate(Quat)
663     Записывает в Vec2 значение Vec2.RotateAngleAxis(RotateAngle2, FVector::ZAxisVector)
666   Объявляет — FProfileSweepGenerator SweepGenerator;
667   Записывает в SweepGenerator.ProfileCurve значение ProfileCurve
668   Записывает в SweepGenerator.SweepCurve значение SweepCurve
669   Записывает в SweepGenerator.bSweepCurveIsClosed значение true
670   Записывает в SweepGenerator.bProfileCurveIsClosed значение true
671   Вызывает SweepGenerator.Generate()
673   Вызывает DynMesh.Copy(&SweepGenerator)
674   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135143"></a>

## FMakeTorusMeshDataflowNode_v2::FMakeTorusMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 678 · function

```
FMakeTorusMeshDataflowNode_v2::FMakeTorusMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 678–683

```
679 Инициализирует — : FDataflowNode(InParam, InGuid)
681 Вызывает RegisterInputConnection(&Origin).SetCanHidePin(true).SetPinIsHidden(true)
682 Вызывает RegisterOutputConnection(&Mesh)
```

<a id="sym-135144"></a>

## FMakeTorusMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.cpp, строка 685 · function

```
void FMakeTorusMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 685–741

```
687 Объявляет — using namespace UE::Geometry;
689 Если (Out->IsA(&Mesh))
691   Объявляет — const FVector InOrigin = GetValue(Context, &Origin);
693   Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
695   Объявляет — TArray<FVector3d> ProfileCurve;
695   Вызывает ProfileCurve.SetNumUninitialized(ProfileVertexCount)
696   Объявляет — TArray<FFrame3d> SweepCurve;
696   Вызывает SweepCurve.SetNumUninitialized(SweepVertexCount)
698   Объявляет — FVector Vec1(0.0, -Radius1, 0.0);
699   Объявляет — const float RotateAngle1 = 360.f / float(ProfileVertexCount);
702   Цикл — for (int32 Idx = 0; Idx < ProfileVertexCount; ++Idx)
704     Записывает в ProfileCurve[Idx] значение Vec1
706     Записывает в Vec1 значение Vec1.RotateAngleAxis(RotateAngle1, FVector::XAxisVector)
709   Объявляет — FVector Vec2(0.0, -Radius2, 0.0);
710   Объявляет — const float RotateAngle2 = 360.f / float(SweepVertexCount);
711   Объявляет — TQuaternion<double> Quat(FVector::ZAxisVector, RotateAngle2, true);
713   Объявляет — FFrame3d Frame;
716   Цикл — for (int32 Idx = 0; Idx < SweepVertexCount; ++Idx)
718     Объявляет — FFrame3d Frame1 = Frame;
719     Записывает в Frame1.Origin значение Vec2 + InOrigin
721     Записывает в SweepCurve[Idx] значение Frame1
723     Вызывает Frame.Rotate(Quat)
724     Записывает в Vec2 значение Vec2.RotateAngleAxis(RotateAngle2, FVector::ZAxisVector)
727   Объявляет — FProfileSweepGenerator SweepGenerator;
728   Записывает в SweepGenerator.ProfileCurve значение ProfileCurve
729   Записывает в SweepGenerator.SweepCurve значение SweepCurve
730   Записывает в SweepGenerator.bSweepCurveIsClosed значение true
731   Записывает в SweepGenerator.bProfileCurveIsClosed значение true
732   Вызывает SweepGenerator.Generate()
734   Объявляет — FDynamicMesh3 DynMesh;
735   Вызывает DynMesh.Copy(&SweepGenerator)
737   Вызывает NewMesh->SetDynamicMesh(DynMesh)
739   Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135145"></a>

## FMakeSphereMeshDataflowNode::FMakeSphereMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 58 · prototype

```
FMakeSphereMeshDataflowNode::FMakeSphereMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135113)

<a id="sym-135146"></a>

## FMakeSphereMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 61 · prototype

```
void FMakeSphereMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135114)

<a id="sym-135147"></a>

## FMakeSphereMeshDataflowNode_v2::FMakeSphereMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 91 · prototype

```
FMakeSphereMeshDataflowNode_v2::FMakeSphereMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135115)

<a id="sym-135148"></a>

## FMakeSphereMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 94 · prototype

```
void FMakeSphereMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135116)

<a id="sym-135149"></a>

## FMakeCapsuleMeshDataflowNode::FMakeCapsuleMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 133 · prototype

```
FMakeCapsuleMeshDataflowNode::FMakeCapsuleMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135117)

<a id="sym-135150"></a>

## FMakeCapsuleMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 136 · prototype

```
void FMakeCapsuleMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135118)

<a id="sym-135151"></a>

## FMakeCapsuleMeshDataflowNode_v2::FMakeCapsuleMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 174 · prototype

```
FMakeCapsuleMeshDataflowNode_v2::FMakeCapsuleMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135119)

<a id="sym-135152"></a>

## FMakeCapsuleMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 177 · prototype

```
void FMakeCapsuleMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135120)

<a id="sym-135153"></a>

## FMakeCylinderMeshDataflowNode::FMakeCylinderMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 216 · prototype

```
FMakeCylinderMeshDataflowNode::FMakeCylinderMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135121)

<a id="sym-135154"></a>

## FMakeCylinderMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 219 · prototype

```
void FMakeCylinderMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135122)

<a id="sym-135155"></a>

## FMakeCylinderMeshDataflowNode_v2::FMakeCylinderMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 257 · prototype

```
FMakeCylinderMeshDataflowNode_v2::FMakeCylinderMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135123)

<a id="sym-135156"></a>

## FMakeCylinderMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 260 · prototype

```
void FMakeCylinderMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135124)

<a id="sym-135157"></a>

## FMakeBoxMeshDataflowNode::FMakeBoxMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 299 · prototype

```
FMakeBoxMeshDataflowNode::FMakeBoxMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135125)

<a id="sym-135158"></a>

## FMakeBoxMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 302 · prototype

```
void FMakeBoxMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135126)

<a id="sym-135159"></a>

## FMakeBoxMeshDataflowNode_v2::FMakeBoxMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 340 · prototype

```
FMakeBoxMeshDataflowNode_v2::FMakeBoxMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135127)

<a id="sym-135160"></a>

## FMakeBoxMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 343 · prototype

```
void FMakeBoxMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135128)

<a id="sym-135161"></a>

## FMakeDiscMeshDataflowNode::FMakeDiscMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 386 · prototype

```
FMakeDiscMeshDataflowNode::FMakeDiscMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135129)

<a id="sym-135162"></a>

## FMakeDiscMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 389 · prototype

```
void FMakeDiscMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135130)

<a id="sym-135163"></a>

## FMakeDiscMeshDataflowNode_v2::FMakeDiscMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 431 · prototype

```
FMakeDiscMeshDataflowNode_v2::FMakeDiscMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135131)

<a id="sym-135164"></a>

## FMakeDiscMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 434 · prototype

```
void FMakeDiscMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135132)

<a id="sym-135165"></a>

## FMakeStairMeshDataflowNode::FMakeStairMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 490 · prototype

```
FMakeStairMeshDataflowNode::FMakeStairMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135133)

<a id="sym-135166"></a>

## FMakeStairMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 493 · prototype

```
void FMakeStairMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135134)

<a id="sym-135167"></a>

## FMakeStairMeshDataflowNode_v2::FMakeStairMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 539 · prototype

```
FMakeStairMeshDataflowNode_v2::FMakeStairMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135135)

<a id="sym-135168"></a>

## FMakeStairMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 542 · prototype

```
void FMakeStairMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135136)

<a id="sym-135169"></a>

## FMakeRectangleMeshDataflowNode::FMakeRectangleMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 585 · prototype

```
FMakeRectangleMeshDataflowNode::FMakeRectangleMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135137)

<a id="sym-135170"></a>

## FMakeRectangleMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 588 · prototype

```
void FMakeRectangleMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135138)

<a id="sym-135171"></a>

## FMakeRectangleMeshDataflowNode_v2::FMakeRectangleMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 630 · prototype

```
FMakeRectangleMeshDataflowNode_v2::FMakeRectangleMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135139)

<a id="sym-135172"></a>

## FMakeRectangleMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 633 · prototype

```
void FMakeRectangleMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135140)

<a id="sym-135173"></a>

## FMakeTorusMeshDataflowNode::FMakeTorusMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 672 · prototype

```
FMakeTorusMeshDataflowNode::FMakeTorusMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135141)

<a id="sym-135174"></a>

## FMakeTorusMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 675 · prototype

```
void FMakeTorusMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135142)

<a id="sym-135175"></a>

## FMakeTorusMeshDataflowNode_v2::FMakeTorusMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 713 · prototype

```
FMakeTorusMeshDataflowNode_v2::FMakeTorusMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135143)

<a id="sym-135176"></a>

## FMakeTorusMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 716 · prototype

```
void FMakeTorusMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135144)

<a id="sym-135177"></a>

## UE::Dataflow::DataflowMeshMakeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshMakeNodes.h, строка 721 · prototype

```
void UE::Dataflow::DataflowMeshMakeNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135112)

<a id="sym-135178"></a>

## UE::Dataflow::DataflowMeshNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshNodes.cpp, строка 16 · function

```
void UE::Dataflow::DataflowMeshNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDisplaceDataflowMeshDataflowNode. Сам вызов записан как отдельная инструкция.

AST · строки 16–21

```
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDisplaceDataflowMeshDataflowNode)
```

<a id="sym-135179"></a>

## FDisplaceDataflowMeshDataflowNode::FDisplaceDataflowMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshNodes.cpp, строка 26 · function

```
FDisplaceDataflowMeshDataflowNode::FDisplaceDataflowMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 26–33

```
27 Инициализирует — : FDataflowNode(InParam, InGuid)
29 Вызывает RegisterInputConnection(&Mesh)
30 Вызывает RegisterInputConnection(&Sampler)
31 Вызывает RegisterInputConnection(&Selection)
32 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
```

<a id="sym-135180"></a>

## FDisplaceDataflowMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshNodes.cpp, строка 35 · function

```
void FDisplaceDataflowMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 35–138

```
37 Если (Out->IsA(&Mesh))
39   Если (const UDataflowMesh* const InDataflowMesh = GetValue(Context, &Mesh))
41     Если (const UE::Geometry::FDynamicMesh3* InDynMeshPtr = InDataflowMesh->GetDynamicMesh())
43       Объявляет — const int32 NumVertices = InDynMeshPtr->VertexCount();
45       Если (NumVertices)
48         Объявляет — TArray<FVector3f> Vertices;
49         Вызывает UE::Dataflow::Mesh::GetMeshVertices(InDynMeshPtr, Vertices)
52         Объявляет — TArray<FVector3f> VertexNormals;
53         Вызывает UE::Dataflow::Mesh::GetMeshVertexNormals(InDynMeshPtr, VertexNormals)
55         Объявляет — TObjectPtr<UDataflowMesh> OutMesh = NewObject<UDataflowMesh>();
56         Вызывает OutMesh->SetMaterials(InDataflowMesh->GetMaterials())
58         Объявляет — FDynamicMesh3 OutDynMesh = *InDynMeshPtr;
60         Если (IsConnected(&Sampler))
62           Если (const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>())
64             Объявляет — TArray<float> Values;
65             Вызывает Values.SetNumUninitialized(NumVertices)
67             Вызывает FloatSampler->Sample(Vertices, Values)
69             Если (IsConnected(&Selection))
71               Объявляет — const FDataflowVertexSelection& InSelection = GetValue(Context, &Selection);
73               Если (NumVertices == InSelection.Num())
75                 Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
77                   Если (InSelection.IsSelected(VertexIdx))
79                     Вызывает OutDynMesh.SetVertex(VertexIdx, (FVector)(Vertices[VertexIdx] + VertexNormals[VertexIdx] * Values[VertexIdx]))
84             Иначе
86               Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
88                 Вызывает OutDynMesh.SetVertex(VertexIdx, (FVector)(Vertices[VertexIdx] + VertexNormals[VertexIdx] * Values[VertexIdx]))
92           Иначе
92             Если (const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>())
94               Объявляет — TArray<FVector3f> Values;
94               Вызывает Values.SetNumUninitialized(Vertices.Num())
95               Вызывает VectorSampler->Sample(Vertices, Values)
97               Если (IsConnected(&Selection))
99                 Объявляет — const FDataflowVertexSelection& InSelection = GetValue(Context, &Selection);
101                 Если (NumVertices == InSelection.Num())
103                   Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
105                     Если (InSelection.IsSelected(VertexIdx))
107                       Вызывает OutDynMesh.SetVertex(VertexIdx, (FVector)(Vertices[VertexIdx] + Values[VertexIdx]))
112               Иначе
114                 Цикл — for (int32 VertexIdx = 0; VertexIdx < NumVertices; ++VertexIdx)
116                   Вызывает OutDynMesh.SetVertex(VertexIdx, (FVector)(Vertices[VertexIdx] + Values[VertexIdx]))
121           Если (bRecomputeNormals)
123             Вызывает UE::Geometry::FMeshNormals::QuickComputeVertexNormals(OutDynMesh)
126           Вызывает OutMesh->SetDynamicMesh(OutDynMesh)
128           Вызывает SetValue(Context, OutMesh, &Mesh)
130           Завершает вызов без значения
135     Вызывает SafeForwardInput(Context, &Mesh, &Mesh)
```

<a id="sym-135181"></a>

## FDisplaceDataflowMeshDataflowNode::FDisplaceDataflowMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshNodes.h, строка 44 · prototype

```
FDisplaceDataflowMeshDataflowNode::FDisplaceDataflowMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135179)

<a id="sym-135182"></a>

## FDisplaceDataflowMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshNodes.h, строка 47 · prototype

```
void FDisplaceDataflowMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135180)

<a id="sym-135183"></a>

## UE::Dataflow::DataflowMeshNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshNodes.h, строка 52 · prototype

```
void UE::Dataflow::DataflowMeshNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135178)

<a id="sym-135184"></a>

## UE::Dataflow::DataflowMeshSelectionNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshSelectionNodes.cpp, строка 14 · function

```
void UE::Dataflow::DataflowMeshSelectionNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowMeshSelectionCustomDataflowNode. Сам вызов записан как отдельная инструкция.

AST · строки 14–19

```
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMeshSelectionCustomDataflowNode)
```

<a id="sym-135185"></a>

## FDataflowMeshSelectionCustomDataflowNode::FDataflowMeshSelectionCustomDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshSelectionNodes.cpp, строка 24 · function

```
FDataflowMeshSelectionCustomDataflowNode::FDataflowMeshSelectionCustomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 24–31

```
25 Инициализирует — : FDataflowNode(InParam, InGuid)
27 Вызывает RegisterInputConnection(&Mesh)
28 Вызывает RegisterInputConnection(&Indices)
29 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
30 Вызывает RegisterOutputConnection(&Selection)
```

<a id="sym-135186"></a>

## FDataflowMeshSelectionCustomDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshSelectionNodes.cpp, строка 33 · function

```
void FDataflowMeshSelectionCustomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 33–100

```
35 Если (Out->IsA(&Selection))
37   Если (const UDataflowMesh* const InDataflowMesh = GetValue(Context, &Mesh))
39     Если (const UE::Geometry::FDynamicMesh3* InDynMeshPtr = InDataflowMesh->GetDynamicMesh())
41       Объявляет — const FDataflowOutput* SelectionOutput = FindOutput(&Selection);
42       Если (SelectionOutput)
44         Объявляет — const FName GroupName = FDataflowSelection::GetSelectionTypeFromCollection(*SelectionOutput);
46         Объявляет — FDataflowSelection NewSelection(GroupName);
47         Объявляет — int32 NumElements = 0;
49         Если (GroupName == FDataflowVertexSelection::VerticesGroupName)
51           Записывает в NumElements значение InDynMeshPtr->VertexCount()
53         Иначе
53           Если (GroupName == FDataflowFaceSelection::FacesGroupName)
55             Записывает в NumElements значение InDynMeshPtr->TriangleCount()
58         Вызывает NewSelection.Initialize(NumElements, false)
60         Объявляет — const FString InIndices = GetValue(Context, &Indices);
62         Объявляет — TArray<int32> IndicesArray;
64         Объявляет — using namespace UE::Dataflow::Utils;
66         Объявляет — EErrorCode ErrorCode = ParseIndicesStr(InIndices, IndicesArray);
68         Если (ErrorCode == EErrorCode::None)
70           Если (!NewSelection.SetSelectedWithCheck(IndicesArray))
72             Вызывает SetError(Context, &Selection, TEXT("Invalid index specified"))
75         Иначе
77           Если (ErrorCode == EErrorCode::InvalidChars)
79             Вызывает SetError(Context, &Selection, TEXT("Invalid character(s) specified in list"))
81           Иначе
81             Если (ErrorCode == EErrorCode::InvalidFormatInSegment)
83               Вызывает SetError(Context, &Selection, TEXT("Invalid format in segment"))
87         Вызывает SetValue(Context, MoveTemp(NewSelection), &Selection)
89         Завершает вызов без значения
94   Вызывает SetValue(Context, FDataflowSelection(), &Selection)
96 Иначе
96   Если (Out->IsA(&Mesh))
98     Вызывает SafeForwardInput(Context, &Mesh, &Mesh)
```

<a id="sym-135187"></a>

## FDataflowMeshSelectionCustomDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshSelectionNodes.h, строка 41 · prototype

```
void FDataflowMeshSelectionCustomDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135186)

<a id="sym-135188"></a>

## FDataflowMeshSelectionCustomDataflowNode::FDataflowMeshSelectionCustomDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshSelectionNodes.h, строка 44 · prototype

```
FDataflowMeshSelectionCustomDataflowNode::FDataflowMeshSelectionCustomDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135185)

<a id="sym-135189"></a>

## UE::Dataflow::DataflowMeshSelectionNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowMeshSelectionNodes.h, строка 50 · prototype

```
void UE::Dataflow::DataflowMeshSelectionNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135184)

<a id="sym-135190"></a>

## FGeometryCollectionAddScalarVertexPropertyCallbacks::~FGeometryCollectionAddScalarVertexPropertyCallbacks

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 42 · prototype

```
FGeometryCollectionAddScalarVertexPropertyCallbacks::~FGeometryCollectionAddScalarVertexPropertyCallbacks()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135191"></a>

## FGeometryCollectionAddScalarVertexPropertyCallbacks::GetName

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 44 · function

```
FName FGeometryCollectionAddScalarVertexPropertyCallbacks::GetName() const
```

AST · строки 44–47

```
46 Возвращает Name
```

<a id="sym-135192"></a>

## FGeometryCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 49 · function

```
TArray<FName> FGeometryCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupNames() const
```

AST · строки 49–52

```
51 Возвращает { FGeometryCollection::VerticesGroup }
```

<a id="sym-135193"></a>

## FGeometryCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupInfos

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 54 · function

```
void FGeometryCollectionAddScalarVertexPropertyCallbacks::GetTargetGroupInfos(TArray<FTargetGroupInfo> & OutInfos) const
```

Передаёт управление OutInfos.Add с аргументами { .TargetGroup = FGeometryCollection::VerticesGroup, .PositionAttributeKey = { FGeometryCollection::VertexPositionAttribute, FGeometryCollection::VerticesGroup }, .IndicesAttributeKey = { FGeometryCollection::FaceIndicesAttribute, FGeometryCollection::FacesGroup }, .MappingFrom2DTo3DAttributeKey = {} }. Сам вызов записан как отдельная инструкция.

AST · строки 54–62

```
56 Вызывает OutInfos.Add({ .TargetGroup = FGeometryCollection::VerticesGroup, .PositionAttributeKey = { FGeometryCollection::VertexPositionAttribute, FGeometryCollection::VerticesGroup }, .IndicesAttributeKey = { FGeometryCollection::FaceIndicesAttribute, FGeometryCollection::FacesGroup }, .MappingFrom2DTo3DAttributeKey = {} })
```

<a id="sym-135194"></a>

## FGeometryCollectionAddScalarVertexPropertyCallbacks::GetRenderingParameters

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 64 · function

```
TArray<UE::Dataflow::FRenderingParameter> FGeometryCollectionAddScalarVertexPropertyCallbacks::GetRenderingParameters() const
```

AST · строки 64–67

```
66 Возвращает { { TEXT("SurfaceRender"), FGeometryCollection::StaticType(), {TEXT("Collection")} } }
```

<a id="sym-135195"></a>

## IDataflowNodesPlugin::StartupModule

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 72 · function

```
void IDataflowNodesPlugin::StartupModule()
```

AST · строки 72–116

```
74 Вызывает UE::Dataflow::RegisterSkeletalMeshNodes()
75 Вызывает UE::Dataflow::RegisterStaticMeshNodes()
76 Вызывает UE::Dataflow::RegisterStaticMeshAssetNodes()
77 Вызывает UE::Dataflow::RegisterSelectionNodes()
78 Вызывает UE::Dataflow::RegisterSelectionToolNode()
79 Вызывает UE::Dataflow::RegisterContextOverridesNodes()
80 Вызывает UE::Dataflow::RegisterGetCollectionBoundsNode()
82 Вызывает UE::Dataflow::RegisterTextureToAttributeNodes()
83 Вызывает UE::Dataflow::RegisterVertexColorToAttributeNodes()
84 Вызывает UE::Dataflow::RegisterVisualizeAttributeNodes()
86 Вызывает UE::Dataflow::RegisterSamplerTypes()
88 Вызывает UE::Dataflow::RegisterSamplerToAttributeNodes()
90 Вызывает UE::Dataflow::RegisterSamplerNodes()
91 Вызывает UE::Dataflow::DataflowCollectionAttributeKeyNodes()
93 Вызывает UE::Dataflow::DataflowPointsNodes()
94 Вызывает UE::Dataflow::DataflowMeshNodes()
95 Вызывает UE::Dataflow::DataflowMeshMakeNodes()
96 Вызывает UE::Dataflow::DataflowMeshSelectionNodes()
98 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCollectionAddScalarVertexPropertyNode)
99 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCollectionEditSkinWeightsNode)
100 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCollectionEditSkeletonBonesNode)
101 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCollectionSetSkinningSkeletalMesh)
102 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSkeletonAssetTerminalNode)
103 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FTransferMeshAttributesDataflowNode)
105 Вызывает UE::Dataflow::RegisterNodeFilter(FDataflowTerminalNode::StaticType())
107 Вызывает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().RegisterCallbacks(MakeUnique<FGeometryCollectionAddScalarVertexPropertyCallbacks>())
109 Ветка препроцессора — #if WITH_EDITOR
110   Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
112     Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FDataflowToolNodeSnapshot::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataflowToolNodeSnapshotCustomization::MakeInstance))
113     Вызывает PropertyModule->RegisterCustomPropertyTypeLayout(FDataflowToolNodeSnapshotSet::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FDataflowToolNodeSnapshotSetCustomization::MakeInstance))
```

<a id="sym-135196"></a>

## IDataflowNodesPlugin::ShutdownModule

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.cpp, строка 118 · function

```
void IDataflowNodesPlugin::ShutdownModule()
```

AST · строки 118–129

```
120 Ветка препроцессора — #if WITH_EDITOR
121   Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
123     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("DataflowToolNodeSnapshot")
124     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout("DataflowToolNodeSnapshotSet")
128 Вызывает FDataflowAddScalarVertexPropertyCallbackRegistry::Get().DeregisterCallbacks(FGeometryCollectionAddScalarVertexPropertyCallbacks::Name)
```

<a id="sym-135197"></a>

## IDataflowNodesPlugin::StartupModule

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.h, строка 15 · prototype

```
void IDataflowNodesPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0136.md#sym-135195)

<a id="sym-135198"></a>

## IDataflowNodesPlugin::ShutdownModule

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowNodesPlugin.h, строка 16 · prototype

```
void IDataflowNodesPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0136.md#sym-135196)

<a id="sym-135199"></a>

## UE::Dataflow::DataflowPointsNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 21 · function

```
void UE::Dataflow::DataflowPointsNodes()
```

AST · строки 21–36

```
23 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FFilterPointsByAttributeDataflowNode)
24 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetPointsCollectionDataflowNode)
25 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSamplerToPointsNode)
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCollectionVerticesToPointsNode)
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FPointsToDataflowPointsDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPointsToPointsDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowGetPointsBoundsNode)
34 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(TArray<FVector>, FDataflowPoints, FPointsToDataflowPointsDataflowNode)
35 Вызывает UE_DATAFLOW_REGISTER_AUTOCONVERT(FDataflowPoints, TArray<FVector>, FDataflowPointsToPointsDataflowNode)
```

<a id="sym-135200"></a>

## FFilterPointsByAttributeDataflowNode::FFilterPointsByAttributeDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 41 · function

```
FFilterPointsByAttributeDataflowNode::FFilterPointsByAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 41–50

```
42 Инициализирует — : FDataflowNode(InParam, InGuid)
44 Вызывает RegisterInputConnection(&Points)
45 Вызывает RegisterInputConnection(&Attribute)
47 Вызывает RegisterOutputConnection(&FilteredPoints)
48 Вызывает RegisterOutputConnection(&PointSelection)
49 Вызывает RegisterOutputConnection(&Attribute, &Attribute)
```

<a id="sym-135201"></a>

## FFilterPointsByAttributeDataflowNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 52 · function

```
FDataflowNode::FAttributeKey FFilterPointsByAttributeDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 52–61

```
54 Объявляет — FName GroupName = TEXT("Points");
56 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &Attribute)), .GroupName = GroupName }
```

<a id="sym-135202"></a>

## FFilterPointsByAttributeDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 63 · function

```
void FFilterPointsByAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 63–101

```
65 Если (Out->IsA(&FilteredPoints))
67   Объявляет — FDataflowVertexSelection OutPointSelection;
68   Объявляет — FDataflowPoints OutPoints;
70   Если (IsConnected(&Points))
72     Объявляет — const FDataflowPoints& InPoints = GetValue(Context, &Points);
73     Объявляет — const FString InAttribute = GetValue(Context, &Attribute);
74     Объявляет — const FName InAttributeName = FName(*InAttribute);
76     Объявляет — GeometryCollection::Facades::FPointsFacade PointFacadeInPoints = InPoints.GetPointsFacade();
78     Объявляет — const int32 NumPoints = PointFacadeInPoints.GetNumPoints();
80     Если (NumPoints)
82       Объявляет — FManagedArrayCollection OutCollection = FManagedArrayCollection();
83       Вызывает PointFacadeInPoints.FilterByFloatAttributeToCollection(InAttributeName, Operation, Value, Value2, OutCollection)
84       Вызывает OutPoints.Set(OutCollection)
86       Объявляет — TArray<int32> Indices;
87       Вызывает PointFacadeInPoints.FilterByFloatAttributeToSelection(InAttributeName, Operation, Value,Value2, Indices)
89       Вызывает OutPointSelection.Initialize(NumPoints, false)
90       Вызывает OutPointSelection.SetFromArray(Indices)
94   Вызывает SetValue(Context, MoveTemp(OutPointSelection), &PointSelection)
95   Вызывает SetValue(Context, MoveTemp(OutPoints), &FilteredPoints)
97 Иначе
97   Если (Out->IsA(&Attribute))
99     Вызывает SafeForwardInput(Context, &Attribute, &Attribute)
```

<a id="sym-135203"></a>

## FGetPointsCollectionDataflowNode::FGetPointsCollectionDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 105 · function

```
FGetPointsCollectionDataflowNode::FGetPointsCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 105–111

```
106 Инициализирует — : FDataflowNode(InParam, InGuid)
108 Вызывает RegisterInputConnection(&Points)
109 Вызывает RegisterOutputConnection(&Points, &Points)
110 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-135204"></a>

## FGetPointsCollectionDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 113 · function

```
void FGetPointsCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 113–127

```
115 Если (Out->IsA(&Collection))
117   Объявляет — const FDataflowPoints& InPoints = GetValue(Context, &Points);
118   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacade = InPoints.GetPointsFacade();
120   Объявляет — const FManagedArrayCollection& ConstCollection = InPoints.GetPointsFacade().GetConstCollection();
121   Вызывает SetValue(Context, ConstCollection, &Collection)
123 Иначе
123   Если (Out->IsA(&Points))
125     Вызывает SafeForwardInput(Context, &Points, &Points)
```

<a id="sym-135205"></a>

## FDataflowSamplerToPointsNode::FDataflowSamplerToPointsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 131 · function

```
FDataflowSamplerToPointsNode::FDataflowSamplerToPointsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 131–140

```
132 Инициализирует — : FDataflowNode(InParam, InGuid)
134 Вызывает RegisterInputConnection(&Points)
135 Вызывает RegisterInputConnection(&Sampler)
136 Вызывает RegisterInputConnection(&Attribute)
138 Вызывает RegisterOutputConnection(&Points, &Points)
139 Вызывает RegisterOutputConnection(&Attribute, &Attribute)
```

<a id="sym-135206"></a>

## FDataflowSamplerToPointsNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 142 · function

```
FDataflowNode::FAttributeKey FDataflowSamplerToPointsNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 142–151

```
144 Объявляет — FName GroupName = TEXT("Points");
146 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &Attribute)), .GroupName = GroupName }
```

<a id="sym-135207"></a>

## FDataflowSamplerToPointsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 153 · function

```
void FDataflowSamplerToPointsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 153–221

```
155 Если (Out->IsA(&Points))
157   Если (IsConnected(&Points))
159     Объявляет — const FString InAttribute = GetValue(Context, &Attribute);
160     Объявляет — const FName InAttributeName = FName(*InAttribute);
161     Если (InAttributeName.IsNone())
163       Вызывает Context.Error("Attribute name is empty, data will not be set", this, Out)
164       Вызывает SafeForwardInput(Context, &Points, &Points)
165       Завершает вызов без значения
168     Объявляет — const FDataflowPoints& InPoints = GetValue(Context, &Points);
169     Объявляет — GeometryCollection::Facades::FPointsFacade PointFacadeInPoints = InPoints.GetPointsFacade();
171     Объявляет — const int32 NumPoints = PointFacadeInPoints.GetNumPoints();
172     Если (NumPoints)
174       Объявляет — FDataflowPoints OutPoints;
175       Объявляет — GeometryCollection::Facades::FPointsFacade PointFacadeOutPoints = OutPoints.GetPointsFacade();
176       Вызывает PointFacadeOutPoints.AddPoints(PointFacadeInPoints.GetPointsAsArray())
178       Если (IsConnected(&Sampler))
180         Объявляет — const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>();
181         Если (FloatSampler)
183           Объявляет — TArray<float> Values;
183           Вызывает Values.SetNumUninitialized(NumPoints)
184           Вызывает FloatSampler->Sample(TArray<FVector3f>(PointFacadeInPoints.GetPointsAsArray()), Values)
186           Если (!PointFacadeOutPoints.AddFloatAttribute(InAttributeName, Values))
188             Вызывает SetError(Context, &Points, LOCTEXT("SamplerToPointsAttrAlreadyExist", "Attribute already exist.").ToString())
191           Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
192           Завершает вызов без значения
195         Объявляет — const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>();
196         Если (VectorSampler)
198           Объявляет — TArray<FVector3f> Values;
198           Вызывает Values.SetNumUninitialized(NumPoints)
199           Вызывает VectorSampler->Sample(TArray<FVector3f>(PointFacadeInPoints.GetPointsAsArray()), Values)
201           Вызывает PointFacadeOutPoints.AddVector3Attribute(InAttributeName, Values)
203           Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
204           Завершает вызов без значения
207       Иначе
209         Вызывает SafeForwardInput(Context, &Points, &Points)
210         Завершает вызов без значения
215   Вызывает SetValue(Context, FDataflowPoints(), &Points)
217 Иначе
217   Если (Out->IsA(&Attribute))
219     Вызывает SafeForwardInput(Context, &Attribute, &Attribute)
```

<a id="sym-135208"></a>

## FDataflowCollectionVerticesToPointsNode::FDataflowCollectionVerticesToPointsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 225 · function

```
FDataflowCollectionVerticesToPointsNode::FDataflowCollectionVerticesToPointsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 225–231

```
226 Инициализирует — : FDataflowNode(InParam, InGuid)
228 Вызывает RegisterInputConnection(&Collection)
229 Вызывает RegisterInputConnection(&Selection)
230 Вызывает RegisterOutputConnection(&Points)
```

<a id="sym-135209"></a>

## FDataflowCollectionVerticesToPointsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 233 · function

```
void FDataflowCollectionVerticesToPointsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 233–382

```
235 Если (Out->IsA(&Points))
237   Если (IsConnected(&Collection))
239     Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
241     Объявляет — TArray<FVector3f> VerticesInCollectionSpace;
243     Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
244     Вызывает MeshFacade.GetVerticesInCollectionSpace(VerticesInCollectionSpace)
246     Объявляет — FDataflowPoints OutPoints;
247     Объявляет — GeometryCollection::Facades::FPointsFacade PointFacadeOutPoints = OutPoints.GetPointsFacade();
249     Вызывает PointFacadeOutPoints.AddPoints(VerticesInCollectionSpace)
252     Если (bCopyAttributes)
254       Объявляет — const TArray<FName> Attributes = InCollection.AttributeNames(FGeometryCollection::VerticesGroup);
256       Перебор — for (const FName& Attr : Attributes)
258         Если (Attr == "Vertex")
260           Переходит к следующей итерации — continue;
263         Если (InCollection.GetAttributeType(Attr, FGeometryCollection::VerticesGroup) == EManagedArrayType::FFloatType)
265           Объявляет — const TManagedArray<float>& FloatAttr = InCollection.GetAttribute<float>(Attr, FGeometryCollection::VerticesGroup);
267           Если (!PointFacadeOutPoints.AddFloatAttribute(Attr, FloatAttr.GetConstArray()))
269             Вызывает Context.Warning(LOCTEXT("CollectionVerticesToPointsAttrAlreadyExist", "Attribute already exist.").ToString(), this, Out)
272         Иначе
272           Если (InCollection.GetAttributeType(Attr, FGeometryCollection::VerticesGroup) == EManagedArrayType::FInt32Type)
274             Объявляет — const TManagedArray<int32>& IntAttr = InCollection.GetAttribute<int32>(Attr, FGeometryCollection::VerticesGroup);
276             Если (!PointFacadeOutPoints.AddIntAttribute(Attr, IntAttr.GetConstArray()))
278               Вызывает SetError(Context, &Points, LOCTEXT("CollectionVerticesToPointsAttrAlreadyExist", "Attribute already exist.").ToString())
281           Иначе
281             Если (InCollection.GetAttributeType(Attr, FGeometryCollection::VerticesGroup) == EManagedArrayType::FBoolType)
283               Объявляет — const TManagedArray<bool>& BoolAttr = InCollection.GetAttribute<bool>(Attr, FGeometryCollection::VerticesGroup);
285               Если (!PointFacadeOutPoints.AddBoolAttribute(Attr, BoolAttr.GetConstArray()))
287                 Вызывает SetError(Context, &Points, LOCTEXT("CollectionVerticesToPointsAttrAlreadyExist", "Attribute already exist.").ToString())
290             Иначе
290               Если (InCollection.GetAttributeType(Attr, FGeometryCollection::VerticesGroup) == EManagedArrayType::FVectorType)
292                 Объявляет — const TManagedArray<FVector3f>& VectorAttr = InCollection.GetAttribute<FVector3f>(Attr, FGeometryCollection::VerticesGroup);
294                 Если (!PointFacadeOutPoints.AddVector3Attribute(Attr, VectorAttr.GetConstArray()))
296                   Вызывает SetError(Context, &Points, LOCTEXT("CollectionVerticesToPointsAttrAlreadyExist", "Attribute already exist.").ToString())
302     Объявляет — FDataflowSelection FaceSelection(FGeometryCollection::FacesGroup);
303     Вызывает FaceSelection.Initialize(InCollection.NumElements(FGeometryCollection::FacesGroup), true)
305     Если (IsConnected(&Selection))
307       Объявляет — const FDataflowVertexSelection& InVertexSelection = GetValue(Context, &Selection);
309       Объявляет — TArray<int32> DeletionList;
310       Цикл — for (int32 Idx2 = 0; Idx2 < InVertexSelection.Num(); ++Idx2)
312         Если (!InVertexSelection.IsSelected(Idx2))
314           Вызывает DeletionList.Add(Idx2)
318       Вызывает PointFacadeOutPoints.DeletePoints(DeletionList)
320       Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade TransformSelectionFacade(InCollection);
321       Объявляет — TArray<int32> SelectionArray = TransformSelectionFacade.ConvertVertexSelectionToFaceSelection(InVertexSelection.AsArray(), true);
322       Вызывает FaceSelection.SetFromArray(SelectionArray)
326     Если (bScatterExtraPoints)
328       Объявляет — FRandomStream RandomStream;
330       Если (bDeterministic)
332         Вызывает RandomStream.Initialize(RandomSeed)
334       Иначе
336         Вызывает RandomStream.GenerateNewSeed()
339       Объявляет — const TManagedArray<FTransform3f>& BoneTransforms = InCollection.GetAttribute<FTransform3f>("Transform", FGeometryCollection::TransformGroup);
341       Объявляет — TArray<FVector3f> NewPoints;
343       Цикл — for (int32 Idx = 0; Idx < BoneTransforms.Num(); ++Idx)
345         Объявляет — const TArrayView<const FIntVector> Triangles = MeshFacade.GetTriangles(Idx);
347         Цикл — for (int32 IdxTriangle = 0; IdxTriangle < Triangles.Num(); ++IdxTriangle)
349           Если (FaceSelection.IsSelected(IdxTriangle))
351             Объявляет — const FVector VertexA = FVector(VerticesInCollectionSpace[Triangles[IdxTriangle].X]);
352             Объявляет — const FVector VertexB = FVector(VerticesInCollectionSpace[Triangles[IdxTriangle].Y]);
353             Объявляет — const FVector VertexC = FVector(VerticesInCollectionSpace[Triangles[IdxTriangle].Z]);
356             Объявляет — double AreaTriangleABC = 0.5 * FVector::CrossProduct(VertexB - VertexA, VertexC - VertexA).Length();
358             Объявляет — const int32 NumPointsToScatter = AreaTriangleABC * PointDensity;
360             Цикл — for (int32 IdxPoint = 0; IdxPoint < NumPointsToScatter; ++IdxPoint)
362               Объявляет — const float U = RandomStream.FRandRange(0.f, 1.f);
363               Объявляет — const float V = RandomStream.FRandRange(0.f, 1.f - U);
364               Объявляет — const float W = 1.0 - U - V;
366               Объявляет — FVector NewPoint = VertexA * U + VertexB * V + VertexC * W;
367               Вызывает NewPoints.Add(FVector3f(NewPoint))
373       Вызывает PointFacadeOutPoints.AppendPoints(NewPoints)
376     Вызывает SetValue(Context, MoveTemp(OutPoints), &Points)
377     Завершает вызов без значения
380   Вызывает SetValue(Context, FDataflowPoints(), &Points)
```

<a id="sym-135210"></a>

## FPointsToDataflowPointsDataflowNode::FPointsToDataflowPointsDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 386 · function

```
FPointsToDataflowPointsDataflowNode::FPointsToDataflowPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 386–391

```
387 Инициализирует — : FDataflowNode(InParam, InGuid)
389 Вызывает RegisterInputConnection(&Points)
390 Вызывает RegisterOutputConnection(&OutPoints)
```

<a id="sym-135211"></a>

## FPointsToDataflowPointsDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 393 · function

```
void FPointsToDataflowPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 393–408

```
395 Если (Out->IsA(&OutPoints))
397   Объявляет — const TArray<FVector>& InPoints = GetValue(Context, &Points);
399   Объявляет — FDataflowPoints DataflowPoints;
400   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacade = DataflowPoints.GetPointsFacade();
401   Вызывает PointFacade.AddPoints(InPoints)
403   Объявляет — FDataflowPoints OutDataflowPoints;
404   Вызывает OutDataflowPoints.Set(PointFacade.GetConstCollection())
406   Вызывает SetValue(Context, MoveTemp(OutDataflowPoints), &OutPoints)
```

<a id="sym-135212"></a>

## FDataflowPointsToPointsDataflowNode::FDataflowPointsToPointsDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 412 · function

```
FDataflowPointsToPointsDataflowNode::FDataflowPointsToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 412–417

```
413 Инициализирует — : FDataflowNode(InParam, InGuid)
415 Вызывает RegisterInputConnection(&Points)
416 Вызывает RegisterOutputConnection(&OutPoints)
```

<a id="sym-135213"></a>

## FDataflowPointsToPointsDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 419 · function

```
void FDataflowPointsToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 419–430

```
421 Если (Out->IsA(&OutPoints))
423   Объявляет — const FDataflowPoints& InPoints = GetValue(Context, &Points);
424   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacade = InPoints.GetPointsFacade();
426   Объявляет — TArray<FVector> PointsArr = PointFacade.GetPointsAsArray();
428   Вызывает SetValue(Context, MoveTemp(PointsArr), &OutPoints)
```

<a id="sym-135214"></a>

## FDataflowGetPointsBoundsNode::FDataflowGetPointsBoundsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 434 · function

```
FDataflowGetPointsBoundsNode::FDataflowGetPointsBoundsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 434–443

```
435 Инициализирует — : FDataflowNode(InParam, InGuid)
437 Вызывает RegisterInputConnection(&Points)
438 Вызывает RegisterInputConnection(&Selection)
440 Вызывает RegisterOutputConnection(&Points, &Points)
441 Вызывает RegisterOutputConnection(&Bounds)
442 Вызывает RegisterOutputConnection(&Sphere)
```

<a id="sym-135215"></a>

## FDataflowGetPointsBoundsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.cpp, строка 445 · function

```
void FDataflowGetPointsBoundsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 445–499

```
447 Если (Out->IsA(&Points))
449   Вызывает SafeForwardInput(Context, &Points, &Points)
450   Завершает вызов без значения
452 Иначе
452   Если (Out->IsA(&Bounds) || Out->IsA(&Sphere))
454     Объявляет — FDataflowPoints InPoints = GetValue(Context, &Points, Points);
456     Объявляет — GeometryCollection::Facades::FPointsFacade PointsFacade = InPoints.GetPointsFacade();
457     Объявляет — TArray<FVector> InPointsArr = PointsFacade.GetPointsAsArray();
459     Объявляет — FDataflowVertexSelection InSelection;
460     Если (IsConnected(&Selection))
462       Записывает в InSelection значение GetValue(Context, &Selection)
464     Иначе
466       Вызывает InSelection.Initialize(InPointsArr.Num(), true)
469     Объявляет — TArray<int32> SelectionArray = InSelection.AsArray();
471     Объявляет — TArray<FVector> SelectedVertices;
472     Вызывает SelectedVertices.Reserve(SelectionArray.Num())
475     Объявляет — FBox OutBox;
476     Цикл — for (int32 Index = 0; Index < SelectionArray.Num(); ++Index)
478       Если (InPointsArr.IsValidIndex(SelectionArray[Index]))
480         Обновляет OutBox операцией += с FVector(InPointsArr[SelectionArray[Index]])
481         Вызывает SelectedVertices.Add(FVector(InPointsArr[SelectionArray[Index]]))
485     Вызывает SetValue(Context, OutBox, &Bounds)
488     Если (SelectedVertices.Num() > 0)
490       Объявляет — FSphere OutSphere(&SelectedVertices[0], SelectedVertices.Num());
492       Вызывает SetValue(Context, OutSphere, &Sphere)
494     Иначе
496       Вызывает SetValue(Context, FSphere(), &Sphere)
```

<a id="sym-135216"></a>

## FFilterPointsByAttributeDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 54 · prototype

```
void FFilterPointsByAttributeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135202)

<a id="sym-135217"></a>

## FFilterPointsByAttributeDataflowNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 55 · prototype

```
FAttributeKey FFilterPointsByAttributeDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135201)

<a id="sym-135218"></a>

## FFilterPointsByAttributeDataflowNode::FFilterPointsByAttributeDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 58 · prototype

```
FFilterPointsByAttributeDataflowNode::FFilterPointsByAttributeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135200)

<a id="sym-135219"></a>

## FGetPointsCollectionDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 79 · prototype

```
void FGetPointsCollectionDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135204)

<a id="sym-135220"></a>

## FGetPointsCollectionDataflowNode::FGetPointsCollectionDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 82 · prototype

```
FGetPointsCollectionDataflowNode::FGetPointsCollectionDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135203)

<a id="sym-135221"></a>

## FDataflowSamplerToPointsNode::FDataflowSamplerToPointsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 95 · prototype

```
FDataflowSamplerToPointsNode::FDataflowSamplerToPointsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135205)

<a id="sym-135222"></a>

## FDataflowSamplerToPointsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 110 · prototype

```
void FDataflowSamplerToPointsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135207)

<a id="sym-135223"></a>

## FDataflowSamplerToPointsNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 111 · prototype

```
FAttributeKey FDataflowSamplerToPointsNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135206)

<a id="sym-135224"></a>

## FDataflowCollectionVerticesToPointsNode::FDataflowCollectionVerticesToPointsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 124 · prototype

```
FDataflowCollectionVerticesToPointsNode::FDataflowCollectionVerticesToPointsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135208)

<a id="sym-135225"></a>

## FDataflowCollectionVerticesToPointsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 159 · prototype

```
void FDataflowCollectionVerticesToPointsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135209)

<a id="sym-135226"></a>

## FPointsToDataflowPointsDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 180 · prototype

```
void FPointsToDataflowPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135211)

<a id="sym-135227"></a>

## FPointsToDataflowPointsDataflowNode::FPointsToDataflowPointsDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 183 · prototype

```
FPointsToDataflowPointsDataflowNode::FPointsToDataflowPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135210)

<a id="sym-135228"></a>

## FDataflowPointsToPointsDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 204 · prototype

```
void FDataflowPointsToPointsDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135213)

<a id="sym-135229"></a>

## FDataflowPointsToPointsDataflowNode::FDataflowPointsToPointsDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 207 · prototype

```
FDataflowPointsToPointsDataflowNode::FDataflowPointsToPointsDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135212)

<a id="sym-135230"></a>

## FDataflowGetPointsBoundsNode::FDataflowGetPointsBoundsNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 220 · prototype

```
FDataflowGetPointsBoundsNode::FDataflowGetPointsBoundsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135214)

<a id="sym-135231"></a>

## FDataflowGetPointsBoundsNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 239 · prototype

```
void FDataflowGetPointsBoundsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135215)

<a id="sym-135232"></a>

## UE::Dataflow::DataflowPointsNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowPointsNodes.h, строка 243 · prototype

```
void UE::Dataflow::DataflowPointsNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135199)

<a id="sym-135233"></a>

## UE::Dataflow::RegisterSamplerToAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 15 · function

```
void UE::Dataflow::RegisterSamplerToAttributeNodes()
```

AST · строки 15–21

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSamplerToAttributeNode)
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowFloatSamplerToAttributeNode)
```

<a id="sym-135234"></a>

## FDataflowFloatSamplerToAttributeNode::FDataflowFloatSamplerToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 26 · function

```
FDataflowFloatSamplerToAttributeNode::FDataflowFloatSamplerToAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 26–33

```
27 Инициализирует — : FDataflowNode(InParam, InGuid)
29 Вызывает RegisterInputConnection(&Collection)
30 Вызывает RegisterInputConnection(&Sampler)
31 Вызывает RegisterInputConnection(&AttributeName)
32 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-135235"></a>

## FDataflowFloatSamplerToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 35 · function

```
void FDataflowFloatSamplerToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 35–85

```
37 Если (Out->IsA(&Collection))
39   Объявляет — const FName InAttributeName = FName(GetValue(Context, &AttributeName, AttributeName));
40   Если (InAttributeName.IsNone())
42     Вызывает Context.Error(LOCTEXT("NoAttributeName_Msg", "Attribute name is empty, data will not be set"), this, Out)
43     Вызывает SafeForwardInput(Context, &Collection, &Collection)
44     Завершает вызов без значения
47   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection, Collection);
49   Объявляет — const FName InVertexGroupName = VertexGroup.Name;
50   Если (!InCollection.HasGroup(InVertexGroupName))
52     Вызывает Context.Error(LOCTEXT("InvalidVertexGroup_Msg", "Vertex group does not exists, data will not be set"), this, Out)
53     Вызывает SafeForwardInput(Context, &Collection, &Collection)
54     Завершает вызов без значения
58   Объявляет — TManagedArray<float>& TargetAttribute = InCollection.AddAttribute<float>(InAttributeName, InVertexGroupName);
59   Вызывает TargetAttribute.Fill(0)
61   Объявляет — const TManagedArray<FVector3f>* VertexAttribute = InCollection.FindAttribute<FVector3f>(FGeometryCollection::VertexPositionAttribute, InVertexGroupName);
62   Если (!VertexAttribute)
65     Записывает в VertexAttribute значение InCollection.FindAttribute<FVector3f>("RenderPosition", InVertexGroupName)
67   Если (!VertexAttribute)
70     Записывает в VertexAttribute значение InCollection.FindAttribute<FVector3f>("SimPosition3D", InVertexGroupName)
72   Если (!VertexAttribute)
74     Вызывает Context.Warning(LOCTEXT("NoVertexPosition_Msg", "No vertex position could be found in this collection, no data will be set and the attribute will be inititialized to zeros"), this, Out)
76   Иначе
78     Объявляет — const FDataflowFloatSampler InSampler = GetValue(Context, &Sampler);
79     Объявляет — TArrayView<float> Values = MakeArrayView<float>(TargetAttribute.GetData(), TargetAttribute.Num());
80     Вызывает InSampler.Sample(VertexAttribute->GetConstArray(), Values)
83   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-135236"></a>

## FDataflowFloatSamplerToAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 87 · function

```
FDataflowNode::FAttributeKey FDataflowFloatSamplerToAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 87–94

```
89 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &AttributeName, AttributeName)), .GroupName = VertexGroup.Name, }
```

<a id="sym-135237"></a>

## FDataflowSamplerToAttributeNode::FDataflowSamplerToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 98 · function

```
FDataflowSamplerToAttributeNode::FDataflowSamplerToAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 98–107

```
99 Инициализирует — : FDataflowNode(InParam, InGuid)
101 Вызывает RegisterInputConnection(&Collection)
102 Вызывает RegisterInputConnection(&Sampler)
103 Вызывает RegisterInputConnection(&AttributeName)
104 Вызывает RegisterInputConnection(&VertexSelection)
105 Вызывает RegisterOutputConnection(&Collection, &Collection)
106 Вызывает RegisterOutputConnection(&AttributeName, &AttributeName)
```

<a id="sym-135238"></a>

## FDataflowSamplerToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 109 · function

```
void FDataflowSamplerToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 109–254

```
111 Если (Out->IsA(&Collection))
113   Если (IsConnected(&Collection))
115     Объявляет — const FName InAttributeName = FName(GetValue(Context, &AttributeName, AttributeName));
116     Если (InAttributeName.IsNone())
118       Вызывает Context.Error(LOCTEXT("NoAttributeName_Msg", "Attribute name is empty, data will not be set"), this, Out)
119       Вызывает SafeForwardInput(Context, &Collection, &Collection)
120       Завершает вызов без значения
123     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection, Collection);
125     Объявляет — const FName InVertexGroupName = VertexGroup.Name;
126     Если (!InCollection.HasGroup(InVertexGroupName))
128       Вызывает Context.Error(LOCTEXT("InvalidVertexGroup_Msg", "Vertex group does not exists, data will not be set"), this, Out)
130       Вызывает SafeForwardInput(Context, &Collection, &Collection)
131       Завершает вызов без значения
134     Объявляет — const TManagedArray<FVector3f>* VertexAttribute = InCollection.FindAttribute<FVector3f>(FGeometryCollection::VertexPositionAttribute, InVertexGroupName);
136     Объявляет — TArray<FVector3f> VerticesInCollectionSpace;
137     Если (VertexAttribute)
139       Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
140       Вызывает MeshFacade.GetVerticesInCollectionSpace(VerticesInCollectionSpace)
142     Иначе
145       Записывает в VertexAttribute значение InCollection.FindAttribute<FVector3f>("RenderPosition", InVertexGroupName)
147       Если (!VertexAttribute)
150         Записывает в VertexAttribute значение InCollection.FindAttribute<FVector3f>("SimPosition3D", InVertexGroupName)
152       Если (!VertexAttribute)
154         Вызывает Context.Error(LOCTEXT("NoVertexPosition_Msg", "No vertex position could be found in this collection, no data will be set and the attribute will be inititialized to zeros"), this, Out)
156         Вызывает SafeForwardInput(Context, &Collection, &Collection)
157         Завершает вызов без значения
160       Записывает в VerticesInCollectionSpace значение VertexAttribute->GetConstArray()
163     Объявляет — const FDataflowVertexSelection& InVertexSelection = GetValue(Context, &VertexSelection);
164     Объявляет — const bool bIsValidSelection = InVertexSelection.IsValidForCollection(InCollection);
166     Если (const FDataflowFloatSampler* InFloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>())
168       Объявляет — TArray<float> SampledValues;
169       Вызывает SampledValues.SetNum(InCollection.NumElements(InVertexGroupName))
171       Вызывает InFloatSampler->Sample(VerticesInCollectionSpace, SampledValues)
173       Если (!bSaveAsColor)
175         Объявляет — TManagedArray<float>& TargetAttribute = InCollection.AddAttribute<float>(InAttributeName, InVertexGroupName);
177         Цикл — for (int32 Idx = 0; Idx < TargetAttribute.Num(); ++Idx)
179           Если (!bIsValidSelection || InVertexSelection.IsSelected(Idx))
181             Записывает в TargetAttribute[Idx] значение SampledValues[Idx]
183           Иначе
183             Если (bUseDefaultValue)
185               Записывает в TargetAttribute[Idx] значение DefaultValue
189       Иначе
191         Объявляет — TManagedArray<FLinearColor>& TargetAttribute = InCollection.AddAttribute<FLinearColor>(InAttributeName, InVertexGroupName);
193         Цикл — for (int32 Idx = 0; Idx < TargetAttribute.Num(); ++Idx)
195           Если (!bIsValidSelection || InVertexSelection.IsSelected(Idx))
197             Записывает в TargetAttribute[Idx] значение FLinearColor(FVector3f(SampledValues[Idx]))
199           Иначе
199             Если (bUseDefaultValue)
201               Записывает в TargetAttribute[Idx] значение FLinearColor(FVector3f(DefaultValue))
206     Иначе
206       Если (const FDataflowVectorSampler* InVectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>())
208         Объявляет — TArray<FVector3f> SampledValues;
209         Вызывает SampledValues.SetNum(InCollection.NumElements(InVertexGroupName))
211         Вызывает InVectorSampler->Sample(VerticesInCollectionSpace, SampledValues)
213         Если (!bSaveAsColor)
215           Объявляет — TManagedArray<FVector3f>& TargetAttribute = InCollection.AddAttribute<FVector3f>(InAttributeName, InVertexGroupName);
217           Цикл — for (int32 Idx = 0; Idx < TargetAttribute.Num(); ++Idx)
219             Если (!bIsValidSelection || InVertexSelection.IsSelected(Idx))
221               Записывает в TargetAttribute[Idx] значение SampledValues[Idx]
223             Иначе
223               Если (bUseDefaultValue)
225                 Записывает в TargetAttribute[Idx] значение FVector3f(DefaultVectorValue)
229         Иначе
231           Объявляет — TManagedArray<FLinearColor>& TargetAttribute = InCollection.AddAttribute<FLinearColor>(InAttributeName, InVertexGroupName);
233           Цикл — for (int32 Idx = 0; Idx < TargetAttribute.Num(); ++Idx)
235             Если (!bIsValidSelection || InVertexSelection.IsSelected(Idx))
237               Записывает в TargetAttribute[Idx] значение FLinearColor(SampledValues[Idx])
239             Иначе
239               Если (bUseDefaultValue)
241                 Записывает в TargetAttribute[Idx] значение FLinearColor(DefaultVectorValue)
247     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
250 Иначе
250   Если (Out->IsA(&AttributeName))
252     Вызывает SafeForwardInput(Context, &AttributeName, &AttributeName)
```

<a id="sym-135239"></a>

## FDataflowSamplerToAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.cpp, строка 256 · function

```
FDataflowNode::FAttributeKey FDataflowSamplerToAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 256–263

```
258 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &AttributeName, AttributeName)), .GroupName = VertexGroup.Name, }
```

<a id="sym-135240"></a>

## FDataflowFloatSamplerToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.h, строка 43 · prototype

```
void FDataflowFloatSamplerToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135235)

<a id="sym-135241"></a>

## FDataflowFloatSamplerToAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.h, строка 44 · prototype

```
FAttributeKey FDataflowFloatSamplerToAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135236)

<a id="sym-135242"></a>

## FDataflowSamplerToAttributeNode::FDataflowSamplerToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.h, строка 59 · prototype

```
FDataflowSamplerToAttributeNode::FDataflowSamplerToAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135237)

<a id="sym-135243"></a>

## FDataflowSamplerToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.h, строка 100 · prototype

```
void FDataflowSamplerToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135238)

<a id="sym-135244"></a>

## FDataflowSamplerToAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.h, строка 101 · prototype

```
FAttributeKey FDataflowSamplerToAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135239)

<a id="sym-135245"></a>

## UE::Dataflow::RegisterSamplerToAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSamplerToAttributeNode.h, строка 106 · prototype

```
void UE::Dataflow::RegisterSamplerToAttributeNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135233)

<a id="sym-135246"></a>

## UE::Dataflow::RegisterSelectionNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 12 · function

```
void UE::Dataflow::RegisterSelectionNodes()
```

AST · строки 12–17

```
14 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSelectionSetDataflowNode)
15 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FMakeSelectionSetDataflowNode)
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetSelectionSetDataflowNode)
```

<a id="sym-135247"></a>

## FSelectionSetDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 20 · function

```
void FSelectionSetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 20–37

```
22 Если (Out->IsA<DataType>(&IndicesOut))
24   Объявляет — TArray<int32> IntArray;
25   Объявляет — TArray<FString> StrArray;
26   Вызывает Indices.ParseIntoArray(StrArray, *FString(" "))
27   Перебор — for (FString Elem : StrArray)
29     Если (FCString::IsNumeric(*Elem))
31       Вызывает IntArray.Add(FCString::Atoi(*Elem))
35   Вызывает Out->SetValue<DataType>(MoveTemp(IntArray), Context)
```

<a id="sym-135248"></a>

## FMakeSelectionSetDataflowNode::FMakeSelectionSetDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 41 · function

```
FMakeSelectionSetDataflowNode::FMakeSelectionSetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 41–48

```
42 Инициализирует — : FDataflowNode(InParam, InGuid)
44 Вызывает RegisterInputConnection(&Collection)
45 Вызывает RegisterInputConnection(&Selection)
46 Вызывает RegisterInputConnection(&Attribute)
47 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-135249"></a>

## FMakeSelectionSetDataflowNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 50 · function

```
FDataflowNode::FAttributeKey FMakeSelectionSetDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 50–63

```
52 Объявляет — FName GroupName;
53 Если (const FDataflowInput* SelectionInput = FindInput(&Selection))
55   Записывает в GroupName значение FDataflowSelection::GetSelectionTypeFromCollection(*SelectionInput)
58 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &Attribute)), .GroupName = GroupName }
```

<a id="sym-135250"></a>

## FMakeSelectionSetDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 65 · function

```
void FMakeSelectionSetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 65–144

```
67 Если (Out->IsA(&Collection))
69   Если (IsConnected(&Collection))
71     Если (IsConnected(&Selection))
73       Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
74       Объявляет — GeometryCollection::Facades::FSelectionFacade SelectionFacade(InCollection);
76       Объявляет — FString InAttribute = GetValue(Context, &Attribute);
78       Объявляет — const FDataflowInput* SelectionInput = FindInput(&Selection);
79       Если (SelectionInput)
81         Объявляет — const FDataflowSelection& InSelection = GetValue(Context, &Selection);
83         Если (SelectionInput->IsType<FDataflowTransformSelection>())
85           Объявляет — FDataflowTransformSelection NewSelection;
86           Вызывает NewSelection.Initialize(InSelection)
88           Вызывает SelectionFacade.AddSelectionToCollection(FDataflowTransformSelection::TransformGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
90         Иначе
90           Если (SelectionInput->IsType<FDataflowVertexSelection>())
92             Объявляет — FDataflowVertexSelection NewSelection;
93             Вызывает NewSelection.Initialize(InSelection)
95             Вызывает SelectionFacade.AddSelectionToCollection(FDataflowVertexSelection::VerticesGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
97           Иначе
97             Если (SelectionInput->IsType<FDataflowFaceSelection>())
99               Объявляет — FDataflowFaceSelection NewSelection;
100               Вызывает NewSelection.Initialize(InSelection)
102               Вызывает SelectionFacade.AddSelectionToCollection(FDataflowFaceSelection::FacesGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
104             Иначе
104               Если (SelectionInput->IsType<FDataflowGeometrySelection>())
106                 Объявляет — FDataflowGeometrySelection NewSelection;
107                 Вызывает NewSelection.Initialize(InSelection)
109                 Вызывает SelectionFacade.AddSelectionToCollection(FDataflowGeometrySelection::GeometryGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
111               Иначе
111                 Если (SelectionInput->IsType<FDataflowCurveSelection>())
113                   Объявляет — FDataflowCurveSelection NewSelection;
114                   Вызывает NewSelection.Initialize(InSelection)
116                   Вызывает SelectionFacade.AddSelectionToCollection(FDataflowCurveSelection::CurveGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
118                 Иначе
118                   Если (SelectionInput->IsType<FDataflowPointsSelection>())
120                     Объявляет — FDataflowPointsSelection NewSelection;
121                     Вызывает NewSelection.Initialize(InSelection)
123                     Вызывает SelectionFacade.AddSelectionToCollection(FDataflowPointsSelection::PointsGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
125                   Иначе
125                     Если (SelectionInput->IsType<FDataflowMaterialSelection>())
127                       Объявляет — FDataflowMaterialSelection NewSelection;
128                       Вызывает NewSelection.Initialize(InSelection)
130                       Вызывает SelectionFacade.AddSelectionToCollection(FDataflowMaterialSelection::MaterialGroupName, NewSelection.GetBitArray(), InAttribute, bStoreAsFloat)
133         Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
134         Завершает вызов без значения
138     Вызывает SafeForwardInput(Context, &Collection, &Collection)
139     Завершает вызов без значения
142   Вызывает SetValue(Context, FManagedArrayCollection(), &Collection)
```

<a id="sym-135251"></a>

## FGetSelectionSetDataflowNode::FGetSelectionSetDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 148 · function

```
FGetSelectionSetDataflowNode::FGetSelectionSetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 148–155

```
149 Инициализирует — : FDataflowNode(InParam, InGuid)
151 Вызывает RegisterInputConnection(&Collection)
152 Вызывает RegisterInputConnection(&Attribute)
153 Вызывает RegisterOutputConnection(&Collection, &Collection)
154 Вызывает RegisterOutputConnection(&Selection)
```

<a id="sym-135252"></a>

## FGetSelectionSetDataflowNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 157 · function

```
FDataflowNode::FAttributeKey FGetSelectionSetDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 157–170

```
159 Объявляет — FName GroupName;
160 Если (const FDataflowOutput* SelectionOutput = FindOutput(&Selection))
162   Записывает в GroupName значение FDataflowSelection::GetSelectionTypeFromCollection(*SelectionOutput)
165 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &Attribute)), .GroupName = GroupName }
```

<a id="sym-135253"></a>

## FGetSelectionSetDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.cpp, строка 172 · function

```
void FGetSelectionSetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 172–219

```
174 Если (Out->IsA(&Selection))
176   Если (IsConnected(&Collection))
178     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection);
179     Объявляет — GeometryCollection::Facades::FSelectionFacade SelectionFacade(InCollection);
181     Объявляет — const FDataflowOutput* SelectionOutput = FindOutput(&Selection);
183     Объявляет — FString InAttribute = GetValue(Context, &Attribute);
185     Объявляет — FName GroupName;
186     Если (SelectionOutput)
188       Объявляет — using namespace GeometryCollection::Facades;
190       Записывает в GroupName значение FDataflowSelection::GetSelectionTypeFromCollection(*SelectionOutput)
192       Объявляет — TBitArray<> SelectionArray;
193       Объявляет — FSelectionFacade::EErrorCode ErrorCode = SelectionFacade.GetSelectionFromCollection(GroupName, InAttribute, SelectionArray);
195       Если (ErrorCode == FSelectionFacade::EErrorCode::SelectionGroupCantBeFound)
197         Вызывает SetError(Context, &Collection, TEXT("Collection doesn't contain selection(s)"))
199       Иначе
199         Если (ErrorCode == FSelectionFacade::EErrorCode::AttributeCantBeFound)
201           Вызывает SetError(Context, &Collection, TEXT("Collection doesn't have a selection with the specified attribute"))
204       Объявляет — FDataflowSelection OutSelection(GroupName);
205       Вызывает OutSelection.SetFromBitArray(MoveTemp(SelectionArray))
207       Вызывает SetValue(Context, MoveTemp(OutSelection), &Selection)
209       Завершает вызов без значения
213   Вызывает SetValue(Context, FDataflowSelection(), &Selection)
215 Иначе
215   Если (Out->IsA(&Collection))
217     Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-135254"></a>

## FSelectionSetDataflowNode::FSelectionSetDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 31 · function

```
FSelectionSetDataflowNode::FSelectionSetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

AST · строки 31–35

```
32 Инициализирует — : FDataflowNode(InParam, InGuid)
34 Вызывает RegisterOutputConnection(&IndicesOut)
```

<a id="sym-135255"></a>

## FSelectionSetDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 37 · prototype

```
UE_API void FSelectionSetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135247)

<a id="sym-135256"></a>

## FMakeSelectionSetDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 63 · prototype

```
UE_API void FMakeSelectionSetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135250)

<a id="sym-135257"></a>

## FMakeSelectionSetDataflowNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 64 · prototype

```
FAttributeKey FMakeSelectionSetDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135249)

<a id="sym-135258"></a>

## FMakeSelectionSetDataflowNode::FMakeSelectionSetDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 67 · prototype

```
FMakeSelectionSetDataflowNode::FMakeSelectionSetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135248)

<a id="sym-135259"></a>

## FGetSelectionSetDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 90 · prototype

```
UE_API void FGetSelectionSetDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135253)

<a id="sym-135260"></a>

## FGetSelectionSetDataflowNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 91 · prototype

```
FAttributeKey FGetSelectionSetDataflowNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135252)

<a id="sym-135261"></a>

## FGetSelectionSetDataflowNode::FGetSelectionSetDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 94 · prototype

```
FGetSelectionSetDataflowNode::FGetSelectionSetDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135251)

<a id="sym-135262"></a>

## UE::Dataflow::RegisterSelectionNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionNodes.h, строка 99 · prototype

```
void UE::Dataflow::RegisterSelectionNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135246)

<a id="sym-135263"></a>

## UE::Dataflow::RegisterSelectionToolNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 14 · function

```
void UE::Dataflow::RegisterSelectionToolNode()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowSelectionToolNode. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSelectionToolNode)
```

<a id="sym-135264"></a>

## FDataflowSelectionToolNodeData::DeselectVertices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 22 · function

```
void FDataflowSelectionToolNodeData::DeselectVertices(TConstArrayView<int32> Vertices)
```

AST · строки 22–31

```
24 Перебор — for (const int32 Index : Vertices)
26   Если (Selection.IsValidIndex(Index))
28     Вызывает Selection.SetNotSelected(Index)
```

<a id="sym-135265"></a>

## FDataflowSelectionToolNodeData::DeselectVertices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 33 · function

```
void FDataflowSelectionToolNodeData::DeselectVertices(const TSet<int32> & Vertices)
```

AST · строки 33–42

```
35 Перебор — for (const int32 Index : Vertices)
37   Если (Selection.IsValidIndex(Index))
39     Вызывает Selection.SetNotSelected(Index)
```

<a id="sym-135266"></a>

## FDataflowSelectionToolNodeData::DeselectAllVertices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 44 · function

```
void FDataflowSelectionToolNodeData::DeselectAllVertices()
```

Передаёт управление Selection.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Selection.Clear()
```

<a id="sym-135267"></a>

## FDataflowSelectionToolNodeData::SelectVertices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 49 · function

```
void FDataflowSelectionToolNodeData::SelectVertices(TConstArrayView<int32> Vertices)
```

AST · строки 49–58

```
51 Перебор — for (const int32 Index : Vertices)
53   Если (Selection.IsValidIndex(Index))
55     Вызывает Selection.SetSelected(Index)
```

<a id="sym-135268"></a>

## FDataflowSelectionToolNodeData::SelectVertices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 60 · function

```
void FDataflowSelectionToolNodeData::SelectVertices(const TSet<int32> & Vertices)
```

AST · строки 60–69

```
62 Перебор — for (const int32 Index : Vertices)
64   Если (Selection.IsValidIndex(Index))
66     Вызывает Selection.SetSelected(Index)
```

<a id="sym-135269"></a>

## FDataflowSelectionToolNodeData::GetSelectedVertices

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 71 · function

```
void FDataflowSelectionToolNodeData::GetSelectedVertices(TSet<int32> & OutSelection) const
```

AST · строки 71–83

```
73 Вызывает OutSelection.Reserve(Selection.NumSelected())
75 Объявляет — const int32 NumVertices = Selection.Num();
76 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
78   Если (Selection.IsSelected(Index))
80     Вызывает OutSelection.Add(Index)
```

<a id="sym-135270"></a>

## FDataflowSelectionToolNodeData::GetVertexSelection

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 85 · function

```
const FDataflowVertexSelection & FDataflowSelectionToolNodeData::GetVertexSelection() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Selection
```

<a id="sym-135271"></a>

## FDataflowSelectionToolNodeData::Init

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 96 · function

```
void FDataflowSelectionToolNodeData::Init(const FManagedArrayCollection & InCollection)
```

Передаёт управление Selection.InitializeFromCollection с аргументами InCollection, false. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает Selection.InitializeFromCollection(InCollection, false)
```

<a id="sym-135272"></a>

## FDataflowSelectionToolNodeData::LoadFromSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 101 · function

```
void FDataflowSelectionToolNodeData::LoadFromSnapshot(const FDataflowToolNodeSnapshot & InSnapshot)
```

AST · строки 101–123

```
103 Объявляет — using namespace DataflowSelectionToolNodeData::Private;
112 Если (const TManagedArray<int32>* SelectionAttribute = InSnapshot.Data.FindAttribute<int32>(SelectionGroupName, SelectionAttributeName))
114   Перебор — for (const int32 Index : *SelectionAttribute)
116     Если (Selection.IsValidIndex(Index))
118       Вызывает Selection.SetSelected(Index)
```

<a id="sym-135273"></a>

## FDataflowSelectionToolNodeData::SaveToSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 125 · function

```
void FDataflowSelectionToolNodeData::SaveToSnapshot(FDataflowToolNodeSnapshot & OutSnapshot) const
```

AST · строки 125–147

```
127 Объявляет — using namespace DataflowSelectionToolNodeData::Private;
129 Объявляет — const int32 NumVertices = Selection.Num();
130 Объявляет — const int32 NumSelected = Selection.NumSelected();
132 Записывает в OutSnapshot.Name значение TEXT("Selection")
133 Записывает в OutSnapshot.Description значение FString::Format(TEXT("{0} out of {1} vertices selected"), { FString::FormatAsNumber(NumSelected), FString::FormatAsNumber(NumVertices) })
134 Вызывает OutSnapshot.Data.Reset()
135 Вызывает OutSnapshot.Data.AddGroup(SelectionGroupName)
136 Вызывает OutSnapshot.Data.AddElements(NumSelected, SelectionGroupName)
137 Объявляет — TManagedArray<int32>& SelectionAttribute = OutSnapshot.Data.AddAttribute<int32>(SelectionGroupName, SelectionAttributeName);
138 Объявляет — int32 SelectedIndex = 0;
139 Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
141   Если (Selection.IsSelected(Index) && SelectionAttribute.IsValidIndex(SelectedIndex))
143     Записывает в SelectionAttribute[SelectedIndex] значение Index
144     Операция — SelectedIndex++
```

<a id="sym-135274"></a>

## FDataflowSelectionToolNode::FDataflowSelectionToolNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 151 · function

```
FDataflowSelectionToolNode::FDataflowSelectionToolNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 151–157

```
152 Инициализирует — : FDataflowToolNode(InParam, InGuid)
154 Вызывает RegisterInputConnection(&Collection)
155 Вызывает RegisterOutputConnection(&Collection, &Collection)
156 Вызывает RegisterOutputConnection(&Selection)
```

<a id="sym-135275"></a>

## FDataflowSelectionToolNode::LoadData

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 159 · function

```
void FDataflowSelectionToolNode::LoadData(UE::Dataflow::FContext & Context,FDataflowSelectionToolNodeData & OutData) const
```

AST · строки 159–168

```
161 Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
162 Вызывает OutData.Init(InCollection)
164 Если (const FDataflowToolNodeSnapshot* LastSnaphot = GetActiveSnapshot())
166   Вызывает OutData.LoadFromSnapshot(*LastSnaphot)
```

<a id="sym-135276"></a>

## FDataflowSelectionToolNode::SaveData

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 170 · function

```
void FDataflowSelectionToolNode::SaveData(const FDataflowSelectionToolNodeData & InData)
```

AST · строки 170–175

```
172 Объявляет — FDataflowToolNodeSnapshot& NewSnapshot = AddSnapshot();
173 Вызывает InData.SaveToSnapshot(NewSnapshot)
174 Вызывает Invalidate()
```

<a id="sym-135277"></a>

## FDataflowSelectionToolNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSelectionToolNode.cpp, строка 177 · function

```
void FDataflowSelectionToolNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 177–250

```
179 Если (Out->IsA(&Collection))
181   Вызывает SafeForwardInput(Context, &Collection, &Collection)
183 Иначе
183   Если (Out->IsA(&Selection))
185     Объявляет — FDataflowSelectionToolNodeData NodeData;
186     Вызывает LoadData(Context, NodeData)
188     Объявляет — const FManagedArrayCollection& InCollection = GetValue(Context, &Collection);
189     Объявляет — GeometryCollection::Facades::FCollectionTransformSelectionFacade SelectionFacade(InCollection);
191     Объявляет — constexpr bool bAllElementsMustBeSelected = false;
193     Если (const FDataflowOutput* SelectionOutput = FindOutput(&Selection))
195       Если (SelectionOutput->IsType<FDataflowTransformSelection>())
197         Объявляет — FDataflowTransformSelection OutTransformSelection;
198         Объявляет — TArray<int32> TransformIndices = SelectionFacade.ConvertVertexSelectionToTransformSelection(NodeData.GetVertexSelection().AsArray(), bAllElementsMustBeSelected);
199         Вызывает OutTransformSelection.InitFromArray(InCollection, TransformIndices)
201         Вызывает SetValue(Context, OutTransformSelection, &Selection)
203       Иначе
203         Если (SelectionOutput->IsType<FDataflowVertexSelection>())
205           Вызывает SetValue(Context, NodeData.GetVertexSelection(), &Selection)
207         Иначе
207           Если (SelectionOutput->IsType<FDataflowFaceSelection>())
209             Объявляет — FDataflowFaceSelection OutFaceSelection;
210             Объявляет — TArray<int32> FaceIndices = SelectionFacade.ConvertVertexSelectionToFaceSelection(NodeData.GetVertexSelection().AsArray(), bAllElementsMustBeSelected);
211             Вызывает OutFaceSelection.InitFromArray(InCollection, FaceIndices)
213             Вызывает SetValue(Context, OutFaceSelection, &Selection)
215           Иначе
215             Если (SelectionOutput->IsType<FDataflowGeometrySelection>())
217               Объявляет — FDataflowGeometrySelection OutGeoSelection;
218               Объявляет — TArray<int32> GeoIndices = SelectionFacade.ConvertVertexSelectionToGeometrySelection(NodeData.GetVertexSelection().AsArray(), bAllElementsMustBeSelected);
219               Вызывает OutGeoSelection.InitFromArray(InCollection, GeoIndices)
221               Вызывает SetValue(Context, OutGeoSelection, &Selection)
223             Иначе
223               Если (SelectionOutput->IsType<FDataflowMaterialSelection>())
225                 Вызывает Context.Error(LOCTEXT("MaterialSelectionNotSupported", "Material Selection output is not supported"))
226                 Вызывает SetValue(Context, FDataflowSelection(), &Selection)
228               Иначе
228                 Если (SelectionOutput->IsType<FDataflowCurveSelection>())
230                   Объявляет — FDataflowCurveSelection OutCurveSelection;
231                   Объявляет — TBitArray<> CurveSelectionArray;
232                   Вызывает SelectionFacade.ConvertVertexSelectionToCurveSelection(NodeData.GetVertexSelection().GetBitArray(), bAllElementsMustBeSelected, CurveSelectionArray)
233                   Вызывает OutCurveSelection.InitializeFromCollection(InCollection, false)
234                   Вызывает OutCurveSelection.SetFromBitArray(MoveTemp(CurveSelectionArray))
236                   Вызывает SetValue(Context, OutCurveSelection, &Selection)
238                 Иначе
240                   Вызывает Context.Error(LOCTEXT("SelectionTypeNotSupported", "The selection output type is not supported"))
241                   Вызывает SetValue(Context, FDataflowSelection(), &Selection)
244     Иначе
246       Вызывает Context.Error(LOCTEXT("OutputNotFound", "The selection output could not be found"))
247       Вызывает SetValue(Context, FDataflowSelection(), &Selection)
```

<a id="sym-135278"></a>

## UE::Dataflow::RegisterSkeletalMeshNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 25 · function

```
void UE::Dataflow::RegisterSkeletalMeshNodes()
```

AST · строки 25–35

```
27 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetSkeletalMeshDataflowNode)
28 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetSkeletonDataflowNode)
29 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSkeletalMeshBoneDataflowNode)
30 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSkeletalMeshReferenceTransformDataflowNode)
31 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetPhysicsAssetFromSkeletalMeshDataflowNode)
33 Вызывает DATAFLOW_NODE_REGISTER_GETTER_FOR_ASSET(USkeletalMesh, FGetSkeletalMeshDataflowNode)
34 Вызывает DATAFLOW_NODE_REGISTER_GETTER_FOR_ASSET(USkeleton, FGetSkeletonDataflowNode)
```

<a id="sym-135279"></a>

## FDataflowDebugDrawSkeletonObject::OverrideBoneTransforms

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 41 · function

```
void FDataflowDebugDrawSkeletonObject::OverrideBoneTransforms(const TArray<FTransform> & InBoneTransforms)
```

AST · строки 41–45

```
43 Объявляет — FScopeLock Lock(&TransformOverridesLockGuard);
44 Записывает в TransformOverrides значение InBoneTransforms
```

<a id="sym-135280"></a>

## FDataflowDebugDrawSkeletonObject::GetReferenceSkeleton

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 47 · function

```
const FReferenceSkeleton & FDataflowDebugDrawSkeletonObject::GetReferenceSkeleton() const
```

Границы Ctags · строки 47–50

```
49 Возвращает ReferenceSkeleton
```

<a id="sym-135281"></a>

## FDataflowDebugDrawSkeletonObject::PopulateDataflowElements

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 52 · function

```
void FDataflowDebugDrawSkeletonObject::PopulateDataflowElements()
```

AST · строки 52–84

```
54 Записывает в ElementsOffset значение DataflowElements.Num()
55 Записывает в ElementsSize значение ReferenceSkeleton.GetNum()
57 Вызывает DataflowElements.Reserve(ElementsOffset + ElementsSize)
58 Вызывает PreviousSelection.Init(false, ElementsSize)
59 Цикл — for(int32 BoneIndex = 0; BoneIndex < ElementsSize; ++BoneIndex)
61   Объявляет — int32 ParentIndex = ReferenceSkeleton.GetParentIndex(BoneIndex);
62   Объявляет — FBox BoundingBox;
63   Обновляет BoundingBox операцией += с ReferenceSkeleton.GetBoneAbsoluteTransform(BoneIndex).GetLocation()
64   Если (ParentIndex == INDEX_NONE)
66     Записывает в ParentIndex значение 0
68   Иначе
70     Обновляет ParentIndex операцией += с ElementsOffset
71     Если (ParentIndex < DataflowElements.Num())
73       Обновляет DataflowElements[ParentIndex]->BoundingBox операцией += с ReferenceSkeleton.GetBoneAbsoluteTransform(BoneIndex).GetLocation()
76   Если (ParentIndex < DataflowElements.Num())
78     Объявляет — TSharedPtr<FDataflowProxyElement> ProxyElement = MakeShared<FDataflowProxyElement>(ReferenceSkeleton.GetBoneName(BoneIndex).ToString(), DataflowElements[ParentIndex].Get(), BoundingBox, true);
80     Записывает в ProxyElement->ElementProxy значение MakeRefCount<HDataflowElementHitProxy>(ElementsOffset + BoneIndex, FName(ProxyElement->ElementName))
81     Вызывает DataflowElements.Add(ProxyElement)
```

<a id="sym-135282"></a>

## FDataflowDebugDrawSkeletonObject::ComputeBoundingBox

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 86 · function

```
FBox FDataflowDebugDrawSkeletonObject::ComputeBoundingBox() const
```

AST · строки 86–97

```
88 Объявляет — FBox BoundingBox(ForceInitToZero);
90 Объявляет — const uint32 ElementsEnd = ElementsSize + ElementsOffset;
90 Операция — ;
91 Цикл — for(uint32 ElementIndex = ElementsOffset; ElementIndex < ElementsEnd; ++ElementIndex)
93   Обновляет BoundingBox операцией += с DataflowElements[ElementIndex]->BoundingBox
96 Возвращает BoundingBox
```

<a id="sym-135283"></a>

## FDataflowDebugDrawSkeletonObject::DrawDataflowElements

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 99 · function

```
void FDataflowDebugDrawSkeletonObject::DrawDataflowElements(FPrimitiveDrawInterface * PDI)
```

AST · строки 99–195

```
101 Объявляет — const int32 NumBones = ReferenceSkeleton.GetNum();
103 Объявляет — TArray<FBoneIndexType> RequiredBones;
104 Объявляет — TArray<TRefCountPtr<HHitProxy>> HitProxies;
105 Объявляет — TArray<FLinearColor> BoneColors;
106 Объявляет — TArray<FTransform> WorldTransforms;
107 Объявляет — TArray<int32> SelectedBones;
108 Объявляет — TArray<FName> BoneNames;
110 Вызывает ReferenceSkeleton.GetBoneAbsoluteTransforms(WorldTransforms)
114 Объявляет — FScopeLock Lock(&TransformOverridesLockGuard);
115 Вызывает check(NumBones == WorldTransforms.Num())
116 Цикл — for (int32 BoneIndex = 0; BoneIndex < NumBones; ++BoneIndex)
118   Если (TransformOverrides.IsValidIndex(BoneIndex))
120     Записывает в WorldTransforms[BoneIndex] значение TransformOverrides[BoneIndex]
125 Вызывает RequiredBones.Reserve(NumBones)
127 Объявляет — bool bSelectionChanged = false;
128 Если (NumBones == ElementsSize)
130   Цикл — for(int32 BoneIndex = 0; BoneIndex < ElementsSize; ++BoneIndex)
132     Объявляет — IDataflowDebugDrawInterface::FDataflowElementsType::ElementType& DataflowElement = DataflowElements[ElementsOffset+BoneIndex];
133     Если (DataflowElement.IsValid())
135       Если (DataflowElement->bIsVisible)
137         Вызывает RequiredBones.Add(BoneIndex)
139       Если (DataflowElement->bIsSelected != PreviousSelection[BoneIndex])
141         Записывает в PreviousSelection[BoneIndex] значение DataflowElement->bIsSelected
142         Записывает в bSelectionChanged значение true
144       Если (DataflowElement->bIsSelected)
146         Вызывает SelectedBones.Add(BoneIndex)
147         Вызывает BoneNames.Add(FName(DataflowElement->ElementName))
150       Если (DataflowElement->IsA(FDataflowProxyElement::StaticType()))
152         Если (FDataflowProxyElement* ProxyElement = StaticCast<FDataflowProxyElement*>(DataflowElement.Get()))
154           Вызывает HitProxies.Add(ProxyElement->ElementProxy)
161 Если (bSelectionChanged)
165   Вызывает Async(EAsyncExecution::TaskGraphMainTick, [this, BoneNames] { OnBoneSelectionChanged.Broadcast(BoneNames); })
171 Если (bBonesVisible)
173   Объявляет — FSkelDebugDrawConfig DrawConfig;
174   Записывает в DrawConfig.bUseMultiColorAsDefaultColor значение true
175   Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::Selected
176   Записывает в DrawConfig.BoneDrawSize значение 1.f
177   Записывает в DrawConfig.bAddHitProxy значение true
178   Записывает в DrawConfig.bForceDraw значение true
179   Записывает в DrawConfig.DefaultBoneColor значение FLinearColor(0.0f,0.0f,0.025f,1.0f)
180   Записывает в DrawConfig.AffectedBoneColor значение FLinearColor(1.0f,1.0f,1.0f,1.0f)
181   Записывает в DrawConfig.SelectedBoneColor значение FLinearColor(0.2f,1.0f,0.2f,1.0f)
182   Записывает в DrawConfig.ParentOfSelectedBoneColor значение FLinearColor(0.85f,0.45f,0.12f,1.0f)
184   Вызывает SkeletalDebugRendering::DrawBones( PDI, FVector::Zero(), RequiredBones, ReferenceSkeleton, WorldTransforms, SelectedBones, BoneColors, HitProxies, DrawConfig )
```

<a id="sym-135284"></a>

## FDataflowDebugDrawSkeletonObject::DrawDataflowElements::__anon2c67f29a0102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 167 · function

```
FDataflowDebugDrawSkeletonObject::DrawDataflowElements::__anon2c67f29a0102
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [this, BoneNames]
168 Вызывает OnBoneSelectionChanged.Broadcast(BoneNames)
```

<a id="sym-135285"></a>

## FGetSkeletalMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 197 · function

```
void FGetSkeletalMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 197–216

```
199 Операция — typedef TObjectPtr<const USkeletalMesh> DataType;
200 Если (Out->IsA<DataType>(&SkeletalMesh))
202   Вызывает SetValue(Context, SkeletalMesh, &SkeletalMesh)
204   Если (!SkeletalMesh)
206     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
208       Если (const USkeletalMesh* SkeletalMeshFromOwner = UE::Dataflow::Reflection::FindObjectPtrProperty<USkeletalMesh>( EngineContext->Owner, PropertyName))
211         Вызывает SetValue<DataType>(Context, DataType(SkeletalMeshFromOwner), &SkeletalMesh)
```

<a id="sym-135286"></a>

## FGetSkeletalMeshDataflowNode::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 218 · function

```
bool FGetSkeletalMeshDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 218–221

```
220 Возвращает (Cast<USkeletalMesh>(Asset) != nullptr)
```

<a id="sym-135287"></a>

## FGetSkeletalMeshDataflowNode::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 223 · function

```
void FGetSkeletalMeshDataflowNode::SetAssetProperty(UObject * Asset)
```

AST · строки 223–229

```
225 Если (USkeletalMesh* SkeletalMeshAsset = Cast<USkeletalMesh>(Asset))
227   Записывает в SkeletalMesh значение SkeletalMeshAsset
```

<a id="sym-135288"></a>

## FGetSkeletalMeshDataflowNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 232 · function

```
void FGetSkeletalMeshDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 232–243

```
236 Если (SkeletalMesh)
238   Объявляет — TRefCountPtr<IDataflowDebugDrawObject> SkeletonObject(MakeDebugDrawObject<FDataflowDebugDrawSkeletonObject>( DataflowRenderingInterface.ModifyDataflowElements(), SkeletalMesh->GetRefSkeleton()));
241   Вызывает DataflowRenderingInterface.DrawObject(SkeletonObject)
```

<a id="sym-135289"></a>

## FGetSkeletalMeshDataflowNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 245 · function

```
bool FGetSkeletalMeshDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 245–248

```
247 Возвращает true
```

<a id="sym-135290"></a>

## FGetSkeletonDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 253 · function

```
void FGetSkeletonDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 253–272

```
255 Операция — typedef TObjectPtr<const USkeleton> DataType;
256 Если (Out->IsA<DataType>(&Skeleton))
258   Вызывает SetValue(Context, Skeleton, &Skeleton)
260   Если (!Skeleton)
262     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
264       Если (const USkeleton* SkeletonFromOwner = UE::Dataflow::Reflection::FindObjectPtrProperty<USkeleton>( EngineContext->Owner, PropertyName))
267         Вызывает SetValue<DataType>(Context, DataType(SkeletonFromOwner), &Skeleton)
```

<a id="sym-135291"></a>

## FGetSkeletonDataflowNode::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 274 · function

```
bool FGetSkeletonDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 274–277

```
276 Возвращает (Cast<USkeleton>(Asset) != nullptr)
```

<a id="sym-135292"></a>

## FGetSkeletonDataflowNode::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 279 · function

```
void FGetSkeletonDataflowNode::SetAssetProperty(UObject * Asset)
```

AST · строки 279–285

```
281 Если (USkeleton* SkeletonAsset = Cast<USkeleton>(Asset))
283   Записывает в Skeleton значение SkeletonAsset
```

<a id="sym-135293"></a>

## FGetSkeletonDataflowNode::DebugDraw

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 289 · function

```
void FGetSkeletonDataflowNode::DebugDraw(UE::Dataflow::FContext & Context,IDataflowDebugDrawInterface & DataflowRenderingInterface,const FDebugDrawParameters & DebugDrawParameters) const
```

AST · строки 289–300

```
293 Если (Skeleton)
295   Объявляет — TRefCountPtr<IDataflowDebugDrawObject> SkeletonObject(MakeDebugDrawObject<FDataflowDebugDrawSkeletonObject>( DataflowRenderingInterface.ModifyDataflowElements(), Skeleton->GetReferenceSkeleton()));
298   Вызывает DataflowRenderingInterface.DrawObject(SkeletonObject)
```

<a id="sym-135294"></a>

## FGetSkeletonDataflowNode::CanDebugDrawViewMode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 302 · function

```
bool FGetSkeletonDataflowNode::CanDebugDrawViewMode(const FName & ViewModeName) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–305

```
304 Возвращает true
```

<a id="sym-135295"></a>

## FSkeletalMeshBoneDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 311 · function

```
void FSkeletalMeshBoneDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 311–334

```
313 Операция — typedef TObjectPtr<const USkeletalMesh> InDataType;
314 Если (Out->IsA<int>(&BoneIndexOut))
316   Вызывает SetValue<int>(Context, INDEX_NONE, &BoneIndexOut)
318   Если ( InDataType InSkeletalMesh = GetValue<InDataType>(Context, &SkeletalMesh) )
320     Объявляет — FName LocalBoneName = BoneName;
321     Если (LocalBoneName.IsNone())
323       Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
325         Записывает в LocalBoneName значение FName(UE::Dataflow::Reflection::FindOverrideProperty< FString >(EngineContext->Owner, PropertyName, FName("BoneName")))
329     Объявляет — int32 Index = InSkeletalMesh->GetRefSkeleton().FindBoneIndex(LocalBoneName);
330     Вызывает SetValue(Context, Index, &BoneIndexOut)
```

<a id="sym-135296"></a>

## FSkeletalMeshReferenceTransformDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 337 · function

```
void FSkeletalMeshReferenceTransformDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 337–358

```
339 Операция — typedef TObjectPtr<const USkeletalMesh> InDataType;
340 Если (Out->IsA<FTransform>(&TransformOut))
342   Вызывает SetValue(Context, FTransform::Identity, &TransformOut)
344   Объявляет — int32 BoneIndex = GetValue<int32>(Context, &BoneIndexIn);
345   Если (0 <= BoneIndex)
347     Если (InDataType SkeletalMesh = GetValue<InDataType>(Context, &SkeletalMeshIn))
349       Объявляет — TArray<FTransform> ComponentPose;
350       Вызывает UE::Dataflow::Animation::GlobalTransforms(SkeletalMesh->GetRefSkeleton(), ComponentPose)
351       Если (BoneIndex < ComponentPose.Num())
353         Вызывает SetValue(Context, ComponentPose[BoneIndex], &TransformOut)
```

<a id="sym-135297"></a>

## FGetPhysicsAssetFromSkeletalMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletalMeshNodes.cpp, строка 360 · function

```
void FGetPhysicsAssetFromSkeletalMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 360–368

```
362 Если (Out->IsA(&PhysicsAsset))
364   Объявляет — TObjectPtr<const USkeletalMesh> InSkeletalMesh = GetValue(Context, &SkeletalMesh);
365   Объявляет — UPhysicsAsset* OutPhysicsAsset = InSkeletalMesh ? InSkeletalMesh->GetPhysicsAsset() : nullptr;
366   Вызывает SetValue(Context, TObjectPtr<const UPhysicsAsset>(OutPhysicsAsset), &PhysicsAsset)
```

<a id="sym-135298"></a>

## UE::Dataflow::Private::OverrideSkeletonData

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletonAssetTerminalNode.cpp, строка 15 · function

```
void UE::Dataflow::Private::OverrideSkeletonData(TObjectPtr<USkeleton> TargetSkeleton,TObjectPtr<const USkeleton> SourceSkeleton)
```

AST · строки 15–44

```
17 Если (!TargetSkeleton || !SourceSkeleton || TargetSkeleton == SourceSkeleton)
19   Завершает вызов без значения
22 Ветка препроцессора — #if WITH_EDITOR
25   Объявляет — UPackage* Package = TargetSkeleton->GetOutermost();
26   Объявляет — FName ObjectName = TargetSkeleton->GetFName();
29   Объявляет — USkeleton* NewSkeleton = DuplicateObject<USkeleton>(SourceSkeleton, Package, ObjectName);
32   Вызывает Package->MarkPackageDirty()
33   Вызывает FAssetRegistryModule::AssetCreated(NewSkeleton)
36   Объявляет — FString FilePath = FPackageName::LongPackageNameToFilename(Package->GetName(), FPackageName::GetAssetPackageExtension());
37   Объявляет — FSavePackageArgs SaveArgs;
38   Записывает в SaveArgs.TopLevelFlags значение EObjectFlags::RF_Public | EObjectFlags::RF_Standalone
39   Записывает в SaveArgs.SaveFlags значение SAVE_NoError
41   Вызывает UPackage::SavePackage(Package, NewSkeleton, *FilePath, SaveArgs)
```

<a id="sym-135299"></a>

## FSkeletonAssetTerminalNode::FSkeletonAssetTerminalNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletonAssetTerminalNode.cpp, строка 47 · function

```
FSkeletonAssetTerminalNode::FSkeletonAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 47–52

```
48 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
50 Вызывает RegisterInputConnection(&SourceSkeleton)
51 Вызывает RegisterInputConnection(&SkeletonAsset)
```

<a id="sym-135300"></a>

## FSkeletonAssetTerminalNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletonAssetTerminalNode.cpp, строка 54 · function

```
void FSkeletonAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-135301"></a>

## FSkeletonAssetTerminalNode::SetAssetValue

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletonAssetTerminalNode.cpp, строка 57 · function

```
void FSkeletonAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 57–68

```
59 Объявляет — USkeleton* AssetToSet = Cast<USkeleton>(Asset.Get());
60 Если (!AssetToSet)
62   Записывает в AssetToSet значение GetValue(Context, &SkeletonAsset)
64 Если (AssetToSet)
66   Вызывает UE::Dataflow::Private::OverrideSkeletonData(AssetToSet, GetValue(Context, &SourceSkeleton))
```

<a id="sym-135302"></a>

## FSkeletonAssetTerminalNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletonAssetTerminalNode.h, строка 35 · prototype

```
void FSkeletonAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135300)

Комментарий исходника

```
~ Begin FDataflowTerminalNode interface
```

<a id="sym-135303"></a>

## FSkeletonAssetTerminalNode::SetAssetValue

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowSkeletonAssetTerminalNode.h, строка 36 · prototype

```
void FSkeletonAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135301)

<a id="sym-135304"></a>

## UE::Dataflow::RegisterStaticMeshAssetNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.cpp, строка 20 · function

```
void UE::Dataflow::RegisterStaticMeshAssetNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowStaticMeshTerminalNode. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowStaticMeshTerminalNode)
```

<a id="sym-135305"></a>

## FDataflowStaticMeshTerminalNode::FDataflowStaticMeshTerminalNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.cpp, строка 28 · function

```
FDataflowStaticMeshTerminalNode::FDataflowStaticMeshTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 28–35

```
29 Инициализирует — : FDataflowTerminalNode(InParam, InGuid)
31 Вызывает RegisterInputConnection(&Mesh)
32 Вызывает RegisterInputConnection(&Materials)
33 Вызывает RegisterInputConnection(&AssetPath)
34 Вызывает RegisterOutputConnection(&StaticMeshAsset)
```

<a id="sym-135306"></a>

## FDataflowStaticMeshTerminalNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.cpp, строка 37 · function

```
void FDataflowStaticMeshTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 37–47

```
41 Объявляет — const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>();
42 Объявляет — TObjectPtr<UObject> BoundAsset = EngineContext ? EngineContext->Owner : nullptr;
44 Объявляет — const FString InAssetPath = GetAssetPath(GetValue(Context, &AssetPath), BoundAsset);
45 Объявляет — TObjectPtr<UStaticMesh> OutStaticMesh = ::LoadObject<UStaticMesh>(nullptr, InAssetPath);
46 Вызывает SetValue(Context, OutStaticMesh, &StaticMeshAsset)
```

<a id="sym-135307"></a>

## FDataflowStaticMeshTerminalNode::SetAssetValue

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.cpp, строка 49 · function

```
void FDataflowStaticMeshTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 49–94

```
51 Объявляет — const TObjectPtr<UStaticMesh> NullStaticMeshPtr = nullptr;
53 Объявляет — const TObjectPtr<UDynamicMesh> InMesh = GetValue(Context, &Mesh);
54 Если (!IsValid(InMesh))
56   Вызывает Context.Error(LOCTEXT("InvalidInputMesh", "Input dynamic mesh mesh is empty"), this)
57   Вызывает SetValue(Context, NullStaticMeshPtr, &StaticMeshAsset)
58   Завершает вызов без значения
62 Объявляет — const TArray<TObjectPtr<UMaterialInterface>>& InMaterials = GetValue(Context, &Materials);
64 Объявляет — const FString InAssetPath = GetAssetPath(GetValue(Context, &AssetPath), Asset);
65 Если (InAssetPath.IsEmpty())
67   Вызывает Context.Error(FText::Format( LOCTEXT("InvalidPathAndBoundAsset", "Asset Path input is not a valid path and no static mesh asset is bound to this dataflow: path = {0}"), FText::FromString(InAssetPath)), this)
71   Вызывает SetValue(Context, NullStaticMeshPtr, &StaticMeshAsset)
72   Завершает вызов без значения
75 Объявляет — UObject* OutAsset = GetOrCreateAsset(Context, InAssetPath, UStaticMesh::StaticClass());
76 Объявляет — TObjectPtr<UStaticMesh> OutStaticMesh = Cast<UStaticMesh>(OutAsset);
77 Если (!OutStaticMesh)
79   Вызывает Context.Error(FText::Format( LOCTEXT("InvalidOutputAsset", "Failed to convert the new asset to a Static mesh: path = {0}"), FText::FromString(InAssetPath)), this)
83   Вызывает SetValue(Context, NullStaticMeshPtr, &StaticMeshAsset)
84   Завершает вызов без значения
87 Если (!ConvertDynamicMeshToStaticMesh(Context, *InMesh, InMaterials, *OutStaticMesh))
89   Вызывает SetValue(Context, NullStaticMeshPtr, &StaticMeshAsset)
90   Завершает вызов без значения
92 Вызывает SetValue(Context, OutStaticMesh, &StaticMeshAsset)
```

<a id="sym-135308"></a>

## FDataflowStaticMeshTerminalNode::ConvertDynamicMeshToStaticMesh

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.cpp, строка 96 · function

```
bool FDataflowStaticMeshTerminalNode::ConvertDynamicMeshToStaticMesh(UE::Dataflow::FContext & Context,const UDynamicMesh & InMesh,const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,UStaticMesh & OutMesh) const
```

AST · строки 96–171

```
102 Объявляет — using namespace UE::Geometry;
104 Объявляет — UStaticMeshDescription* StaticMeshDescription = OutMesh.GetStaticMeshDescription(0);
105 Если (!StaticMeshDescription)
107   Записывает в StaticMeshDescription значение UStaticMesh::CreateStaticMeshDescription(&OutMesh)
109 Если (!StaticMeshDescription)
111   Вызывает Context.Error(LOCTEXT("FailToCreateStaticMeshDesc", "Failed to create static mesh description"), this)
112   Возвращает false
116 Объявляет — FMeshDescription& MeshDescription = StaticMeshDescription->GetMeshDescription();
117 Вызывает MeshDescription.Empty()
119 Вызывает InMesh.ProcessMesh([&MeshDescription](const FDynamicMesh3& InSourceMesh) { FConversionToMeshDescriptionOptions ConversionOptions; ConversionOptions.bUpdateTangents = true; ConversionOptions.bUpdateUVs = true; FDynamicMeshToMeshDescription Converter(ConversionOptions); Converter.Convert(&InSourceMesh, MeshDescription, /** CopyTangents */true); })
130 Объявляет — TArray<FStaticMaterial> NewStaticMaterials;
131 Вызывает NewStaticMaterials.Reserve(InMaterials.Num())
132 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < InMaterials.Num(); ++MaterialIndex)
134   Объявляет — FStaticMaterial& NewMaterial = NewStaticMaterials.AddDefaulted_GetRef();
135   Записывает в NewMaterial.MaterialInterface значение InMaterials[MaterialIndex].Get()
136   Записывает в NewMaterial.MaterialSlotName значение UE::AssetUtils::GenerateNewMaterialSlotName(NewStaticMaterials, NewMaterial.MaterialInterface, MaterialIndex)
137   Записывает в NewMaterial.ImportedMaterialSlotName значение NewMaterial.MaterialSlotName
138   Записывает в NewMaterial.UVChannelData значение FMeshUVChannelInfo(1.f)
140 Вызывает OutMesh.SetStaticMaterials(NewStaticMaterials)
142 Объявляет — TPolygonGroupAttributesRef<FName> PolygonGroupImportedMaterialSlotNames = StaticMeshDescription->GetRequiredAttributes().GetPolygonGroupMaterialSlotNames();
143 Цикл — for (int32 SlotIdx = 0; SlotIdx < NewStaticMaterials.Num(); ++SlotIdx)
145   Если (SlotIdx < PolygonGroupImportedMaterialSlotNames.GetNumElements())
147     Вызывает PolygonGroupImportedMaterialSlotNames.Set(SlotIdx, NewStaticMaterials[SlotIdx].MaterialSlotName)
151 Вызывает FStaticMeshOperations::ComputeTriangleTangentsAndNormals(MeshDescription)
152 Вызывает FStaticMeshOperations::ComputeTangentsAndNormals(MeshDescription, EComputeNTBsFlags::Normals)
155 Объявляет — UStaticMesh::FBuildMeshDescriptionsParams Params;
156 Записывает в Params.bFastBuild значение true
157 Записывает в Params.bAllowCpuAccess значение true
158 Записывает в Params.bCommitMeshDescription значение true
159 Объявляет — const TArray<const FMeshDescription*> MeshDescriptions{ &MeshDescription };
160 Объявляет — const bool bResult = OutMesh.BuildFromMeshDescriptions(MeshDescriptions, Params);
162 Ветка препроцессора — #if WITH_EDITOR
163   Объявляет — UStaticMesh::FBuildParameters BuildParameters;
164   Записывает в BuildParameters.bInSilent значение true
165   Записывает в BuildParameters.bInRebuildUVChannelData значение true
166   Записывает в BuildParameters.bInEnforceLightmapRestrictions значение true
167   Вызывает OutMesh.Build(BuildParameters)
170 Возвращает bResult
```

<a id="sym-135309"></a>

## FDataflowStaticMeshTerminalNode::ConvertDynamicMeshToStaticMesh::__anon0fe0796d0102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.cpp, строка 120 · function

```
FDataflowStaticMeshTerminalNode::ConvertDynamicMeshToStaticMesh::__anon0fe0796d0102(const FDynamicMesh3& InSourceMesh)
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [&MeshDescription]
121 Объявляет — FConversionToMeshDescriptionOptions ConversionOptions;
122 Записывает в ConversionOptions.bUpdateTangents значение true
123 Записывает в ConversionOptions.bUpdateUVs значение true
125 Объявляет — FDynamicMeshToMeshDescription Converter(ConversionOptions);
126 Вызывает Converter.Convert(&InSourceMesh, MeshDescription, /** CopyTangents */true)
```

<a id="sym-135310"></a>

## FDataflowStaticMeshTerminalNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.h, строка 42 · prototype

```
void FDataflowStaticMeshTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135306)

<a id="sym-135311"></a>

## FDataflowStaticMeshTerminalNode::SetAssetValue

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.h, строка 43 · prototype

```
void FDataflowStaticMeshTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135307)

<a id="sym-135312"></a>

## FDataflowStaticMeshTerminalNode::ConvertDynamicMeshToStaticMesh

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.h, строка 45 · prototype

```
bool FDataflowStaticMeshTerminalNode::ConvertDynamicMeshToStaticMesh(UE::Dataflow::FContext & Context,const UDynamicMesh & InMesh,const TArray<TObjectPtr<UMaterialInterface>> & InMaterials,UStaticMesh & OutMesh) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135308)

<a id="sym-135313"></a>

## FDataflowStaticMeshTerminalNode::FDataflowStaticMeshTerminalNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.h, строка 48 · prototype

```
FDataflowStaticMeshTerminalNode::FDataflowStaticMeshTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135305)

<a id="sym-135314"></a>

## UE::Dataflow::RegisterStaticMeshAssetNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshAssetNodes.h, строка 53 · prototype

```
void UE::Dataflow::RegisterStaticMeshAssetNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135304)

<a id="sym-135315"></a>

## UE::Dataflow::RegisterStaticMeshNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 10 · function

```
void UE::Dataflow::RegisterStaticMeshNodes()
```

AST · строки 10–19

```
12 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetStaticMeshDataflowNode_v2)
13 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetStaticMeshBoundingBoxDataflowNode)
15 Вызывает DATAFLOW_NODE_REGISTER_GETTER_FOR_ASSET(UStaticMesh, FGetStaticMeshDataflowNode_v2)
18 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FGetStaticMeshDataflowNode)
```

<a id="sym-135316"></a>

## FGetStaticMeshDataflowNode_v2::FGetStaticMeshDataflowNode_v2

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 24 · function

```
FGetStaticMeshDataflowNode_v2::FGetStaticMeshDataflowNode_v2(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 24–28

```
25 Инициализирует — : FDataflowNode(InParam, InGuid)
27 Вызывает RegisterOutputConnection(&StaticMesh)
```

<a id="sym-135317"></a>

## FGetStaticMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 30 · function

```
void FGetStaticMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 30–36

```
32 Если (Out->IsA(&StaticMesh))
34   Вызывает SetValue(Context, StaticMesh, &StaticMesh)
```

<a id="sym-135318"></a>

## FGetStaticMeshDataflowNode_v2::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 38 · function

```
bool FGetStaticMeshDataflowNode_v2::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 38–41

```
40 Возвращает (Cast<UStaticMesh>(Asset) != nullptr)
```

<a id="sym-135319"></a>

## FGetStaticMeshDataflowNode_v2::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 43 · function

```
void FGetStaticMeshDataflowNode_v2::SetAssetProperty(UObject * Asset)
```

AST · строки 43–49

```
45 Если (UStaticMesh* StaticMeshAsset = Cast<UStaticMesh>(Asset))
47   Записывает в StaticMesh значение StaticMeshAsset
```

<a id="sym-135320"></a>

## FGetStaticMeshDataflowNode::FGetStaticMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 53 · function

```
FGetStaticMeshDataflowNode::FGetStaticMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 53–57

```
54 Инициализирует — : FDataflowNode(InParam, InGuid)
56 Вызывает RegisterOutputConnection(&StaticMesh)
```

<a id="sym-135321"></a>

## FGetStaticMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 59 · function

```
void FGetStaticMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 59–80

```
61 Операция — typedef TObjectPtr<const UStaticMesh> DataType;
62 Если (Out->IsA<DataType>(&StaticMesh))
64   Вызывает SetValue(Context, StaticMesh, &StaticMesh)
66   Если (StaticMesh)
68     Вызывает SetValue(Context, StaticMesh, &StaticMesh)
70   Иначе
70     Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
72       Если (const UStaticMesh* StaticMeshFromOwner = UE::Dataflow::Reflection::FindObjectPtrProperty<UStaticMesh>( EngineContext->Owner, PropertyName))
75         Вызывает SetValue(Context, DataType(StaticMeshFromOwner), &StaticMesh)
```

<a id="sym-135322"></a>

## FGetStaticMeshDataflowNode::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 82 · function

```
bool FGetStaticMeshDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

AST · строки 82–85

```
84 Возвращает (Cast<UStaticMesh>(Asset) != nullptr)
```

<a id="sym-135323"></a>

## FGetStaticMeshDataflowNode::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 87 · function

```
void FGetStaticMeshDataflowNode::SetAssetProperty(UObject * Asset)
```

AST · строки 87–93

```
89 Если (UStaticMesh* StaticMeshAsset = Cast<UStaticMesh>(Asset))
91   Записывает в StaticMesh значение StaticMeshAsset
```

<a id="sym-135324"></a>

## FGetStaticMeshBoundingBoxDataflowNode::FGetStaticMeshBoundingBoxDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 97 · function

```
FGetStaticMeshBoundingBoxDataflowNode::FGetStaticMeshBoundingBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 97–105

```
98 Инициализирует — : FDataflowNode(InParam, InGuid)
100 Вызывает RegisterInputConnection(&StaticMesh)
102 Вызывает RegisterOutputConnection(&BoundingBox)
103 Вызывает RegisterOutputConnection(&Center)
104 Вызывает RegisterOutputConnection(&Dimensions)
```

<a id="sym-135325"></a>

## FGetStaticMeshBoundingBoxDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.cpp, строка 107 · function

```
void FGetStaticMeshBoundingBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 107–122

```
109 Если (Out->IsA(&BoundingBox) || Out->IsA(&Center) || Out->IsA(&Dimensions))
111   Объявляет — FBox OutBoundingBox(ForceInit);
113   Если (const TObjectPtr<const UStaticMesh> InStaticMesh = GetValue(Context, &StaticMesh))
115     Записывает в OutBoundingBox значение InStaticMesh->GetBounds().GetBox()
118   Вызывает SetValue(Context, OutBoundingBox, &BoundingBox)
119   Вызывает SetValue(Context, OutBoundingBox.GetCenter(), &Center)
120   Вызывает SetValue(Context, OutBoundingBox.GetSize(), &Dimensions)
```

<a id="sym-135326"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogDataflowStaticMeshNodes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-135327"></a>

## FGetStaticMeshDataflowNode_v2::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 33 · prototype

```
UE_API void FGetStaticMeshDataflowNode_v2::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135317)

<a id="sym-135328"></a>

## FGetStaticMeshDataflowNode_v2::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 35 · prototype

```
UE_API bool FGetStaticMeshDataflowNode_v2::SupportsAssetProperty(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135318)

<a id="sym-135329"></a>

## FGetStaticMeshDataflowNode_v2::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 36 · prototype

```
UE_API void FGetStaticMeshDataflowNode_v2::SetAssetProperty(UObject * Asset)
```

[Разбор связанной реализации](symbols-0136.md#sym-135319)

<a id="sym-135330"></a>

## FGetStaticMeshBoundingBoxDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 65 · prototype

```
void FGetStaticMeshBoundingBoxDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135325)

<a id="sym-135331"></a>

## FGetStaticMeshBoundingBoxDataflowNode::FGetStaticMeshBoundingBoxDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 68 · prototype

```
FGetStaticMeshBoundingBoxDataflowNode::FGetStaticMeshBoundingBoxDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135324)

<a id="sym-135332"></a>

## FGetStaticMeshDataflowNode::FGetStaticMeshDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 92 · prototype

```
FGetStaticMeshDataflowNode::FGetStaticMeshDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135320)

<a id="sym-135333"></a>

## FGetStaticMeshDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 94 · prototype

```
UE_API void FGetStaticMeshDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135321)

<a id="sym-135334"></a>

## FGetStaticMeshDataflowNode::SupportsAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 96 · prototype

```
UE_API bool FGetStaticMeshDataflowNode::SupportsAssetProperty(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135322)

<a id="sym-135335"></a>

## FGetStaticMeshDataflowNode::SetAssetProperty

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 97 · prototype

```
UE_API void FGetStaticMeshDataflowNode::SetAssetProperty(UObject * Asset)
```

[Разбор связанной реализации](symbols-0136.md#sym-135323)

<a id="sym-135336"></a>

## UE::Dataflow::RegisterStaticMeshNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowStaticMeshNodes.h, строка 103 · prototype

```
void UE::Dataflow::RegisterStaticMeshNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135315)

<a id="sym-135337"></a>

## UE::Dataflow::RegisterTextureToAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 24 · function

```
void UE::Dataflow::RegisterTextureToAttributeNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowTextureToAttributeNode. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTextureToAttributeNode)
```

<a id="sym-135338"></a>

## UE::Dataflow::Private::GetImageFromTexture2D

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 31 · function

```
bool UE::Dataflow::Private::GetImageFromTexture2D(UTexture2D & InTexture,FImage & OutImage)
```

AST · строки 31–50

```
33 Если (const FSharedImageConstRef CpuCopy = InTexture.GetCPUCopy())
35   Вызывает CpuCopy->CopyTo(OutImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
36   Возвращает true
38 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Если (InTexture.Source.IsValid())
41     Объявляет — FImage MipImage;
42     Если (InTexture.Source.GetMipImage(MipImage, 0))
44       Вызывает MipImage.CopyTo(OutImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
45       Возвращает true
49 Возвращает false
```

<a id="sym-135339"></a>

## FDataflowTextureToAttributeNode::FDataflowTextureToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 56 · function

```
FDataflowTextureToAttributeNode::FDataflowTextureToAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 56–65

```
57 Инициализирует — : FDataflowNode(InParam, InGuid)
59 Вызывает RegisterInputConnection(&Collection)
60 Вызывает RegisterInputConnection(&Texture)
61 Вызывает RegisterInputConnection(&UVChannel)
62 Вызывает RegisterInputConnection(&AttributeName)
63 Вызывает RegisterOutputConnection(&Collection, &Collection)
64 Вызывает RegisterOutputConnection(&AttributeName, &AttributeName)
```

<a id="sym-135340"></a>

## FDataflowTextureToAttributeNode::~FDataflowTextureToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 67 · function

```
FDataflowTextureToAttributeNode::~FDataflowTextureToAttributeNode()
```

Передаёт управление StopListeningToTextureChanges без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает StopListeningToTextureChanges()
```

<a id="sym-135341"></a>

## FDataflowTextureToAttributeNode::PostSerialize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 72 · function

```
void FDataflowTextureToAttributeNode::PostSerialize(const FArchive & Ar)
```

AST · строки 72–77

```
74 Вызывает FDataflowNode::PostSerialize(Ar)
75 Вызывает StopListeningToTextureChanges()
76 Вызывает StartListeningToTextureChanges()
```

<a id="sym-135342"></a>

## FDataflowTextureToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 79 · function

```
void FDataflowTextureToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 79–231

```
81 Если (Out->IsA(&AttributeName))
83   Вызывает SafeForwardInput(Context, &AttributeName, &AttributeName)
85 Иначе
85   Если (Out->IsA(&Collection))
87     Объявляет — const FName InAttributeName = FName(GetValue(Context, &AttributeName, AttributeName));
88     Если (InAttributeName.IsNone())
90       Вызывает Context.Error(LOCTEXT("NoAttributeName_Msg", "Attribute name is empty, data transfer from texture will be skipped"), this, Out)
91       Вызывает SafeForwardInput(Context, &Collection, &Collection)
92       Завершает вызов без значения
95     Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection, Collection);
97     Объявляет — const FName InVertexGroupName = VertexGroup.Name;
98     Если (!InCollection.HasGroup(InVertexGroupName))
100       Вызывает Context.Error(LOCTEXT("InvalidVertexGroup_Msg", "Vertex group does not exists, data transfer from texture will be skipped"), this, Out)
101       Вызывает SafeForwardInput(Context, &Collection, &Collection)
102       Завершает вызов без значения
105     Объявляет — const TManagedArray<float>* ExistingAttribute = InCollection.FindAttributeTyped<float>(InAttributeName, InVertexGroupName);
106     Если (ExistingAttribute == nullptr && InCollection.HasAttribute(InAttributeName, InVertexGroupName))
108       Вызывает Context.Warning(LOCTEXT("ExistingAttributeWrongType_Msg", "Attribute already exist but is not a float type, transfer will be skipped"), this, Out)
109       Вызывает SafeForwardInput(Context, &Collection, &Collection)
110       Завершает вызов без значения
113     Объявляет — const TObjectPtr<UTexture2D> InTexture = GetValue(Context, &Texture, Texture);
114     Если (!InTexture)
116       Вызывает Context.Warning(LOCTEXT("NoTexture_Msg", "Input texture is null, no data will be transfered and the attribute will be inititialized to zeros"), this, Out)
120     Объявляет — TManagedArray<float>& TargetAttribute = InCollection.AddAttribute<float>(InAttributeName, InVertexGroupName);
121     Вызывает TargetAttribute.Fill(0)
124     Объявляет — const int32 InUVChannel = GetValue(Context, &UVChannel, UVChannel);
125     Объявляет — GeometryCollection::Facades::FCollectionMeshFacade MeshFacade(InCollection);
126     Объявляет — const TManagedArray<FVector2f>* UvAttribute = MeshFacade.FindUVLayer(InUVChannel);
128     Объявляет — const TManagedArray<TArray<int32>>* UvLookup = nullptr;
129     Если (!UvAttribute)
131       Записывает в UvLookup значение InCollection.FindAttributeTyped<TArray<int32>>("SimVertex2DLookup", InVertexGroupName)
132       Если (UvLookup)
134         Записывает в UvAttribute значение InCollection.FindAttributeTyped<FVector2f>("SimPosition2D", "SimVertices2D")
139     Объявляет — const TManagedArray<TArray<FVector2f>>* UvArrayAttribute = InCollection.FindAttributeTyped<TArray<FVector2f>>("RenderUVs", InVertexGroupName);
140     Объявляет — const int32 UvArrayNumChannels = (UvArrayAttribute && (UvArrayAttribute->Num() > 0)) ? (*UvArrayAttribute)[0].Num() : 0;
142     Если (!UvAttribute && (InUVChannel<0 || InUVChannel >= UvArrayNumChannels))
144       Вызывает Context.Warning(LOCTEXT("InvalidUVChannel_Msg", "Invalid UV channel, no data will be transfered and the attribute will be inititialized to zeros"), this, Out)
146     Иначе
146       Если (InTexture)
148         Объявляет — FImage Image;
149         Объявляет — const bool bGotImage = UE::Dataflow::Private::GetImageFromTexture2D(*InTexture, Image);
150         Если (!bGotImage || Image.SizeX == 0 || Image.SizeY == 0)
152           Вызывает Context.Warning(LOCTEXT("TextureError_Msg", "Failed to get the texture data or empty image, no data will be transfered and the attribute will be inititialized to zeros"), this, Out)
154         Иначе
156           Объявляет — TArrayView64<FLinearColor> Pixels = Image.AsRGBA32F();
158           Объявляет — auto GetUVs = [&UvAttribute, &UvArrayAttribute, &InUVChannel, &UvLookup](int32 Index) { if (UvAttribute) { if (UvLookup && UvLookup->IsValidIndex(Index)) { if ((*UvLookup)[Index].Num()) { const int32 UvIndex = (*UvLookup)[Index][0]; if (UvAttribute->IsValidIndex(UvIndex)) { // SimPosition2D = (1 - UV) * UVScale (see ClothGeometryTools::BuildIslandsFromDynamicMeshUVs). // For default UVScale=(1,1): UV = 1 - SimPosition2D, recovering both U and V correctly. return FVector2f(1.0f) - (*UvAttribute)[UvIndex]; } } } else if (UvAttribute->IsValidIndex(Index)) { return (*UvAttribute)[Index]; } } else if (UvArrayAttribute && UvArrayAttribute->IsValidIndex(Index)) { const TArray<FVector2f>& UVs = (*UvArrayAttribute)[Index]; return UVs.IsValidIndex(InUVChannel)? UVs[InUVChannel]: FVector2f::ZeroVector; } return FVector2f::ZeroVector; };
188           Объявляет — const int32 MaxX = Image.SizeX - 1;
189           Объявляет — const int32 MaxY = Image.SizeY - 1;
191           Объявляет — const int32 NumVertices = TargetAttribute.Num();
192           Объявляет — const int32 MinBatchSize = 1000;
193           Вызывает ParallelFor(TEXT("DataflowTextureToAttribute"), NumVertices, MinBatchSize, [&GetUVs, &Image, &MaxX, &MaxY, &Pixels, &TargetAttribute](const int32 Index) { const FVector2f UvCoord = GetUVs(Index); const FVector2f NormUvCoord { FMath::Fractional(FMath::Fractional(UvCoord.X) + 1.0f), // [0,1[ FMath::Fractional(FMath::Fractional(UvCoord.Y) + 1.0f), // [0,1[ }; const FVector2f PixelCoord { NormUvCoord.X * (float)(Image.SizeX) - 0.5f, NormUvCoord.Y * (float)(Image.SizeY) - 0.5f, }; const FVector2f PixelFraction { FMath::Fractional(PixelCoord.X), FMath::Fractional(PixelCoord.Y), }; const int32 PixelX0 = FMath::Clamp(int32(PixelCoord.X), 0, MaxX); const int32 PixelX1 = FMath::Clamp(PixelX0 + 1, 0, MaxX); const int32 PixelY0 = FMath::Clamp(int32(PixelCoord.Y), 0, MaxY); const int32 PixelY1 = FMath::Clamp(PixelY0 + 1, 0, MaxY); const FLinearColor Pixel00 = Pixels[PixelX0 + PixelY0 * Image.SizeX]; const FLinearColor Pixel10 = Pixels[PixelX1 + PixelY0 * Image.SizeX]; const FLinearColor Pixel01 = Pixels[PixelX0 + PixelY1 * Image.SizeX]; const FLinearColor Pixel11 = Pixels[PixelX1 + PixelY1 * Image.SizeX]; const FLinearColor Lerp0 = FMath::Lerp(Pixel00, Pixel10, PixelFraction.X); const FLinearColor Lerp1 = FMath::Lerp(Pixel01, Pixel11, PixelFraction.X); TargetAttribute[Index] = FMath::Lerp(Lerp0, Lerp1, PixelFraction.Y).R; }, bMultithreadProcessing? EParallelForFlags::None: EParallelForFlags::ForceSingleThread)
229     Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-135343"></a>

## FDataflowTextureToAttributeNode::Evaluate::__anon34fd612d0102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 159 · function

```
FDataflowTextureToAttributeNode::Evaluate::__anon34fd612d0102(int32 Index)
```

Лямбда AST · строки 159–186

```
158 Захват лямбды — [&UvAttribute, &UvArrayAttribute, &InUVChannel, &UvLookup]
160 Если (UvAttribute)
162   Если (UvLookup && UvLookup->IsValidIndex(Index))
164     Если ((*UvLookup)[Index].Num())
166       Объявляет — const int32 UvIndex = (*UvLookup)[Index][0];
167       Если (UvAttribute->IsValidIndex(UvIndex))
171         Возвращает FVector2f(1.0f) - (*UvAttribute)[UvIndex]
175   Иначе
175     Если (UvAttribute->IsValidIndex(Index))
177       Возвращает (*UvAttribute)[Index]
180 Иначе
180   Если (UvArrayAttribute && UvArrayAttribute->IsValidIndex(Index))
182     Объявляет — const TArray<FVector2f>& UVs = (*UvArrayAttribute)[Index];
183     Возвращает UVs.IsValidIndex(InUVChannel)? UVs[InUVChannel]: FVector2f::ZeroVector
185 Возвращает FVector2f::ZeroVector
```

<a id="sym-135344"></a>

## FDataflowTextureToAttributeNode::Evaluate::__anon34fd612d0202

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 194 · function

```
FDataflowTextureToAttributeNode::Evaluate::__anon34fd612d0202(const int32 Index)
```

Лямбда AST · строки 194–224

```
194 Захват лямбды — [&GetUVs, &Image, &MaxX, &MaxY, &Pixels, &TargetAttribute]
195 Объявляет — const FVector2f UvCoord = GetUVs(Index);
196 Объявляет — const FVector2f NormUvCoord { FMath::Fractional(FMath::Fractional(UvCoord.X) + 1.0f), // [0,1[ FMath::Fractional(FMath::Fractional(UvCoord.Y) + 1.0f), // [0,1[ };
201 Объявляет — const FVector2f PixelCoord { NormUvCoord.X * (float)(Image.SizeX) - 0.5f, NormUvCoord.Y * (float)(Image.SizeY) - 0.5f, };
206 Объявляет — const FVector2f PixelFraction { FMath::Fractional(PixelCoord.X), FMath::Fractional(PixelCoord.Y), };
212 Объявляет — const int32 PixelX0 = FMath::Clamp(int32(PixelCoord.X), 0, MaxX);
213 Объявляет — const int32 PixelX1 = FMath::Clamp(PixelX0 + 1, 0, MaxX);
214 Объявляет — const int32 PixelY0 = FMath::Clamp(int32(PixelCoord.Y), 0, MaxY);
215 Объявляет — const int32 PixelY1 = FMath::Clamp(PixelY0 + 1, 0, MaxY);
216 Объявляет — const FLinearColor Pixel00 = Pixels[PixelX0 + PixelY0 * Image.SizeX];
217 Объявляет — const FLinearColor Pixel10 = Pixels[PixelX1 + PixelY0 * Image.SizeX];
218 Объявляет — const FLinearColor Pixel01 = Pixels[PixelX0 + PixelY1 * Image.SizeX];
219 Объявляет — const FLinearColor Pixel11 = Pixels[PixelX1 + PixelY1 * Image.SizeX];
221 Объявляет — const FLinearColor Lerp0 = FMath::Lerp(Pixel00, Pixel10, PixelFraction.X);
222 Объявляет — const FLinearColor Lerp1 = FMath::Lerp(Pixel01, Pixel11, PixelFraction.X);
223 Записывает в TargetAttribute[Index] значение FMath::Lerp(Lerp0, Lerp1, PixelFraction.Y).R
```

<a id="sym-135345"></a>

## FDataflowTextureToAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 233 · function

```
FDataflowNode::FAttributeKey FDataflowTextureToAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 233–240

```
235 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &AttributeName, AttributeName)), .GroupName = VertexGroup.Name, }
```

<a id="sym-135346"></a>

## FDataflowTextureToAttributeNode::OnPropertyChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 242 · function

```
void FDataflowTextureToAttributeNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 242–249

```
244 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FDataflowTextureToAttributeNode, Texture))
246   Вызывает StopListeningToTextureChanges()
247   Вызывает StartListeningToTextureChanges()
```

<a id="sym-135347"></a>

## FDataflowTextureToAttributeNode::StartListeningToTextureChanges

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 251 · function

```
void FDataflowTextureToAttributeNode::StartListeningToTextureChanges()
```

AST · строки 251–257

```
253 Ветка препроцессора — #if WITH_EDITOR
254   Вызывает check(!TextureChangeDelegateHandle.IsValid())
255   Записывает в TextureChangeDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &FDataflowTextureToAttributeNode::OnTextureChanged)
```

<a id="sym-135348"></a>

## FDataflowTextureToAttributeNode::StopListeningToTextureChanges

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 259 · function

```
void FDataflowTextureToAttributeNode::StopListeningToTextureChanges()
```

AST · строки 259–268

```
261 Ветка препроцессора — #if WITH_EDITOR
262   Если (TextureChangeDelegateHandle.IsValid())
264     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
265     Вызывает TextureChangeDelegateHandle.Reset()
```

<a id="sym-135349"></a>

## FDataflowTextureToAttributeNode::OnTextureChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 270 · function

```
void FDataflowTextureToAttributeNode::OnTextureChanged(UObject * Object,FPropertyChangedEvent & Event)
```

AST · строки 270–285

```
272 Если (IsValid(Texture) && IsValid(Object) && Texture == Object)
274   Объявляет — TWeakPtr<FDataflowNode> LocalWeakThis = this->AsWeak();
275   Вызывает ExecuteOnGameThread(TEXT("FDataflowTextureToAttributeNode::OnTextureChanged"), [LocalWeakThis]() { if (TSharedPtr<FDataflowNode> SharedThis = LocalWeakThis.Pin()) { SharedThis->Invalidate(); } } )
```

<a id="sym-135350"></a>

## FDataflowTextureToAttributeNode::OnTextureChanged::__anon34fd612d0302

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.cpp, строка 277 · function

```
FDataflowTextureToAttributeNode::OnTextureChanged::__anon34fd612d0302()
```

Лямбда AST · строки 277–282

```
276 Захват лямбды — [LocalWeakThis]
278 Если (TSharedPtr<FDataflowNode> SharedThis = LocalWeakThis.Pin())
280   Вызывает SharedThis->Invalidate()
```

<a id="sym-135351"></a>

## FDataflowTextureToAttributeNode::~FDataflowTextureToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 27 · prototype

```
FDataflowTextureToAttributeNode::~FDataflowTextureToAttributeNode()
```

[Разбор связанной реализации](symbols-0136.md#sym-135340)

<a id="sym-135352"></a>

## FDataflowTextureToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 54 · prototype

```
void FDataflowTextureToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135342)

<a id="sym-135353"></a>

## FDataflowTextureToAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 55 · prototype

```
FAttributeKey FDataflowTextureToAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135345)

<a id="sym-135354"></a>

## FDataflowTextureToAttributeNode::PostSerialize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 57 · prototype

```
void FDataflowTextureToAttributeNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0136.md#sym-135341)

<a id="sym-135355"></a>

## FDataflowTextureToAttributeNode::OnPropertyChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 58 · prototype

```
void FDataflowTextureToAttributeNode::OnPropertyChanged(UE::Dataflow::FContext & Context,const FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0136.md#sym-135346)

<a id="sym-135356"></a>

## FDataflowTextureToAttributeNode::StartListeningToTextureChanges

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 59 · prototype

```
void FDataflowTextureToAttributeNode::StartListeningToTextureChanges()
```

[Разбор связанной реализации](symbols-0136.md#sym-135347)

<a id="sym-135357"></a>

## FDataflowTextureToAttributeNode::StopListeningToTextureChanges

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 60 · prototype

```
void FDataflowTextureToAttributeNode::StopListeningToTextureChanges()
```

[Разбор связанной реализации](symbols-0136.md#sym-135348)

<a id="sym-135358"></a>

## FDataflowTextureToAttributeNode::OnTextureChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 61 · prototype

```
void FDataflowTextureToAttributeNode::OnTextureChanged(UObject * Object,FPropertyChangedEvent & Event)
```

[Разбор связанной реализации](symbols-0136.md#sym-135349)

<a id="sym-135359"></a>

## UE::Dataflow::RegisterTextureToAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTextureToAttributeNode.h, строка 67 · prototype

```
void UE::Dataflow::RegisterTextureToAttributeNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135337)

<a id="sym-135360"></a>

## FDataflowToolNodeSnapshot::GetAllocatedSize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 7 · function

```
uint64 FDataflowToolNodeSnapshot::GetAllocatedSize() const
```

Возвращает результат Data.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Data.GetAllocatedSize()
```

<a id="sym-135361"></a>

## FDataflowToolNodeSnapshotSet::NotifyChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 14 · function

```
void FDataflowToolNodeSnapshotSet::NotifyChanged()
```

AST · строки 14–20

```
16 Если (OnSnapshotSetChanged.IsBound())
18   Вызывает OnSnapshotSetChanged.Broadcast(*this)
```

<a id="sym-135362"></a>

## FDataflowToolNodeSnapshotSet::GetSnapshots

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 22 · function

```
TConstArrayView<FDataflowToolNodeSnapshot> FDataflowToolNodeSnapshotSet::GetSnapshots() const
```

AST · строки 22–25

```
24 Возвращает Snapshots
```

<a id="sym-135363"></a>

## FDataflowToolNodeSnapshotSet::GetActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 27 · function

```
const FDataflowToolNodeSnapshot * FDataflowToolNodeSnapshotSet::GetActiveSnapshot() const
```

AST · строки 27–35

```
29 Если (Snapshots.IsValidIndex(ActiveSnapshot))
31   Возвращает &Snapshots[ActiveSnapshot]
33 Возвращает nullptr
```

<a id="sym-135364"></a>

## FDataflowToolNodeSnapshotSet::SetActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 37 · function

```
void FDataflowToolNodeSnapshotSet::SetActiveSnapshot(int32 ActiveIndex,bool bNotify)
```

AST · строки 37–50

```
39 Если (Snapshots.IsValidIndex(ActiveIndex))
41   Если (ActiveSnapshot != ActiveIndex)
43     Записывает в ActiveSnapshot значение ActiveIndex
44     Если (bNotify)
46       Вызывает NotifyChanged()
```

<a id="sym-135365"></a>

## FDataflowToolNodeSnapshotSet::AddSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 52 · function

```
FDataflowToolNodeSnapshot & FDataflowToolNodeSnapshotSet::AddSnapshot(bool bNotify)
```

Границы Ctags · строки 52–68

```
55 Объявляет — constexpr int32 MaxDesiredNumberOfSnapshots = 5;
56 Если (Snapshots.Num() >= MaxDesiredNumberOfSnapshots)
58   Вызывает RemoveSnapshot(FindOldestUnlockedSnapShot(), /*bNotify*/false)
60 Объявляет — FDataflowToolNodeSnapshot& NewSnapshot = Snapshots.AddDefaulted_GetRef();
61 Записывает в NewSnapshot.Name значение TEXT("Tool Snapshot")
62 Записывает в ActiveSnapshot значение (Snapshots.Num() - 1)
63 Если (bNotify)
65   Вызывает NotifyChanged()
67 Возвращает NewSnapshot
```

<a id="sym-135366"></a>

## FDataflowToolNodeSnapshotSet::RemoveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 70 · function

```
bool FDataflowToolNodeSnapshotSet::RemoveSnapshot(int32 Index,bool bNotify)
```

AST · строки 70–90

```
72 Если (Snapshots.IsValidIndex(Index))
74   Вызывает Snapshots.RemoveAt(Index)
75   Если (ActiveSnapshot == Index)
77     Записывает в ActiveSnapshot значение Snapshots.IsEmpty() ? INDEX_NONE : (Snapshots.Num() - 1)
79   Иначе
79     Если (ActiveSnapshot > Index)
81       Записывает в ActiveSnapshot значение ActiveSnapshot - 1
83   Если (bNotify)
85     Вызывает NotifyChanged()
87   Возвращает true
89 Возвращает false
```

<a id="sym-135367"></a>

## FDataflowToolNodeSnapshotSet::FindOldestUnlockedSnapShot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 92 · function

```
int32 FDataflowToolNodeSnapshotSet::FindOldestUnlockedSnapShot()
```

AST · строки 92–107

```
94 Объявляет — int32 OldestSnapshotIndex = INDEX_NONE;
95 Объявляет — FDateTime OldestSnapshotDate = FDateTime::MaxValue();
96 Объявляет — const int32 NumSnapShots = Snapshots.Num();
97 Цикл — for (int32 Index = 0; Index < NumSnapShots; ++Index)
99   Объявляет — const FDataflowToolNodeSnapshot& Snapshot = Snapshots[Index];
100   Если (Snapshot.GetDate() < OldestSnapshotDate && !Snapshot.IsLocked())
102     Записывает в OldestSnapshotIndex значение Index
103     Записывает в OldestSnapshotDate значение Snapshot.GetDate()
106 Возвращает OldestSnapshotIndex
```

<a id="sym-135368"></a>

## FDataflowToolNode::FDataflowToolNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 111 · function

```
FDataflowToolNode::FDataflowToolNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 111–115

```
112 Инициализирует — : FDataflowNode(InParam, InGuid)
114 Вызывает RegisterNotifyChanged()
```

<a id="sym-135369"></a>

## FDataflowToolNode::~FDataflowToolNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 117 · function

```
FDataflowToolNode::~FDataflowToolNode()
```

Передаёт управление UnregisterNotifyChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает UnregisterNotifyChanged()
```

<a id="sym-135370"></a>

## FDataflowToolNode::RegisterNotifyChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 122 · function

```
void FDataflowToolNode::RegisterNotifyChanged()
```

AST · строки 122–126

```
124 Вызывает UnregisterNotifyChanged()
125 Записывает в OnNotifyChangedHandle значение Snapshots.OnSnapshotSetChanged.AddRaw(this, &FDataflowToolNode::OnSnapshotSetChanged)
```

<a id="sym-135371"></a>

## FDataflowToolNode::UnregisterNotifyChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 128 · function

```
void FDataflowToolNode::UnregisterNotifyChanged()
```

AST · строки 128–134

```
130 Если (OnNotifyChangedHandle.IsValid())
132   Вызывает Snapshots.OnSnapshotSetChanged.Remove(OnNotifyChangedHandle)
```

<a id="sym-135372"></a>

## FDataflowToolNode::OnSnapshotSetChanged

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 136 · function

```
void FDataflowToolNode::OnSnapshotSetChanged(FDataflowToolNodeSnapshotSet & Set)
```

Передаёт управление Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает Invalidate()
```

<a id="sym-135373"></a>

## FDataflowToolNode::AddSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 141 · function

```
FDataflowToolNodeSnapshot & FDataflowToolNode::AddSnapshot()
```

Возвращает результат Snapshots.AddSnapshot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 141–144

```
143 Возвращает Snapshots.AddSnapshot()
```

<a id="sym-135374"></a>

## FDataflowToolNode::RemoveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 146 · function

```
bool FDataflowToolNode::RemoveSnapshot(int32 Index)
```

Возвращает результат Snapshots.RemoveSnapshot с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает Snapshots.RemoveSnapshot(Index)
```

<a id="sym-135375"></a>

## FDataflowToolNode::SwapSnapshots

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 151 · function

```
void FDataflowToolNode::SwapSnapshots(FDataflowToolNodeSnapshotSet & InOutSnapshots)
```

AST · строки 151–156

```
153 Вызывает UnregisterNotifyChanged()
154 Вызывает Swap(Snapshots, InOutSnapshots)
155 Вызывает RegisterNotifyChanged()
```

<a id="sym-135376"></a>

## FDataflowToolNode::GetSnapshots

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 158 · function

```
TConstArrayView<FDataflowToolNodeSnapshot> FDataflowToolNode::GetSnapshots() const
```

Возвращает результат Snapshots.GetSnapshots без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает Snapshots.GetSnapshots()
```

<a id="sym-135377"></a>

## FDataflowToolNode::GetActiveSnapshot

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 163 · function

```
const FDataflowToolNodeSnapshot * FDataflowToolNode::GetActiveSnapshot() const
```

Возвращает результат Snapshots.GetActiveSnapshot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает Snapshots.GetActiveSnapshot()
```

<a id="sym-135378"></a>

## FDataflowToolNode::FSnapshotToolChange::FSnapshotToolChange::FSnapshotToolChange

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 170 · function

```
FDataflowToolNode::FSnapshotToolChange::FSnapshotToolChange::FSnapshotToolChange(FDataflowToolNode & Node)
```

Границы Ctags · строки 170–173

```
173 Пустое тело функции.
```

<a id="sym-135379"></a>

## FDataflowToolNode::FSnapshotToolChange::ToString

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 175 · function

```
FString FDataflowToolNode::FSnapshotToolChange::ToString() const
```

Возвращает результат TEXT с аргументами "FDataflowToolNode::FSnapshotToolChange". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–178

```
177 Возвращает TEXT("FDataflowToolNode::FSnapshotToolChange")
```

<a id="sym-135380"></a>

## FDataflowToolNode::FSnapshotToolChange::Apply

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 180 · function

```
void FDataflowToolNode::FSnapshotToolChange::Apply(UObject * Object)
```

Границы Ctags · строки 180–186

```
182 Если (TSharedPtr<FDataflowToolNode> Node = WeakNode.Pin())
184   Вызывает SwapApplyRevert(Object, *Node)
```

<a id="sym-135381"></a>

## FDataflowToolNode::FSnapshotToolChange::Revert

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 188 · function

```
void FDataflowToolNode::FSnapshotToolChange::Revert(UObject * Object)
```

Границы Ctags · строки 188–194

```
190 Если (TSharedPtr<FDataflowToolNode> Node = WeakNode.Pin())
192   Вызывает SwapApplyRevert(Object, *Node)
```

<a id="sym-135382"></a>

## FDataflowToolNode::FSnapshotToolChange::SwapApplyRevert

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowToolNode.cpp, строка 196 · function

```
void FDataflowToolNode::FSnapshotToolChange::SwapApplyRevert(UObject * Object,FDataflowToolNode & Node)
```

Границы Ctags · строки 196–200

```
198 Вызывает Node.SwapSnapshots(SavedSnapshots)
199 Вызывает Node.Invalidate()
```

<a id="sym-135383"></a>

## DEFINE_LOG_CATEGORY

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTools.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogDataflowNodes)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-135384"></a>

## UE::Dataflow::FDataflowTools::LogAndToastWarning

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTools.cpp, строка 12 · function

```
void UE::Dataflow::FDataflowTools::LogAndToastWarning(const FDataflowNode & DataflowNode,const FText & Headline,const FText & Details)
```

AST · строки 12–24

```
14 Объявляет — static const FTextFormat TextFormat = FTextFormat::FromString(TEXT("{0}: {1}\n{2}"));
15 Объявляет — const FText NodeName = FText::FromName(DataflowNode.GetName());
16 Объявляет — const FText Text = FText::Format(TextFormat, NodeName, Headline, Details);
23 Вызывает UE_LOGF(LogDataflowNodes, Display, "%ls", *Text.ToString())
```

<a id="sym-135385"></a>

## UE::Dataflow::FDataflowTools::MakeCollectionName

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTools.cpp, строка 26 · function

```
void UE::Dataflow::FDataflowTools::MakeCollectionName(FString & InOutString)
```

AST · строки 26–31

```
28 Записывает в InOutString значение SlugStringForValidName(InOutString, TEXT("_")).Replace(TEXT("\\"), TEXT("_"))
29 Объявляет — bool bCharsWereRemoved;
30 Тело цикла — do
30   Вызывает InOutString.TrimCharInline(TEXT('_'), &bCharsWereRemoved)
30 Условие продолжения — (bCharsWereRemoved)
```

<a id="sym-135386"></a>

## UE::Dataflow::FDataflowTools::LogAndToastWarning

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTools.h, строка 19 · prototype

```
void UE::Dataflow::FDataflowTools::LogAndToastWarning(const FDataflowNode & DataflowNode,const FText & Headline,const FText & Details)
```

[Разбор связанной реализации](symbols-0136.md#sym-135384)

<a id="sym-135387"></a>

## UE::Dataflow::FDataflowTools::MakeCollectionName

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTools.h, строка 27 · prototype

```
void UE::Dataflow::FDataflowTools::MakeCollectionName(FString & InOutString)
```

[Разбор связанной реализации](symbols-0136.md#sym-135385)

Комментарий исходника

```
Turn a string into a valid collection group or attribute name.
The resulting name won't contains spaces and any other special characters as listed in
INVALID_OBJECTNAME_CHARACTERS (currently "',/.:|&!~\n\r\t@#(){}[]=;^%$`).
It will also have all leading underscore removed, as these names are reserved for internal use.
```

<a id="sym-135388"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowTools.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataflowNodes,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-135389"></a>

## FDataflowVertexAttributeEditableNode::FDataflowVertexAttributeEditableNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexAttributeEditableNode.cpp, строка 12 · function

```
FDataflowVertexAttributeEditableNode::FDataflowVertexAttributeEditableNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 12–14

```
13 Инициализирует — : FDataflowToolNode(InParam, InGuid)
14 Пустое тело функции.
```

<a id="sym-135390"></a>

## FDataflowVertexAttributeEditableNode::GetExtraVertexMapping

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexAttributeEditableNode.cpp, строка 16 · function

```
void FDataflowVertexAttributeEditableNode::GetExtraVertexMapping(UE::Dataflow::FContext & Context,FName SelectedViewMode,TArray<int32> & OutMappingToWeight,TArray<TArray<int32>> & OutMappingFromWeight) const
```

AST · строки 16–20

```
18 Вызывает OutMappingToWeight.Reset()
19 Вызывает OutMappingFromWeight.Reset()
```

<a id="sym-135391"></a>

## FDataflowVertexAttributeEditableNode::FEditNodeToolChange::FEditNodeToolChange

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexAttributeEditableNode.cpp, строка 28 · function

```
FDataflowVertexAttributeEditableNode::FEditNodeToolChange::FEditNodeToolChange(FDataflowVertexAttributeEditableNode & Node)
```

AST · строки 28–31

```
29 Инициализирует — : FDataflowToolNode::FSnapshotToolChange(Node)
30 Пустое тело функции.
```

<a id="sym-135392"></a>

## FDataflowVertexAttributeEditableNode::MakeEditNodeToolChange

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexAttributeEditableNode.cpp, строка 34 · function

```
TUniquePtr<FToolCommandChange> FDataflowVertexAttributeEditableNode::MakeEditNodeToolChange()
```

AST · строки 34–37

```
36 Возвращает MakeUnique<FDataflowVertexAttributeEditableNode::FEditNodeToolChange>(*this)
```

<a id="sym-135393"></a>

## UE::Dataflow::RegisterVertexColorToAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexColorToAttributeNode.cpp, строка 15 · function

```
void UE::Dataflow::RegisterVertexColorToAttributeNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowVertexColorToAttributeNode. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVertexColorToAttributeNode)
```

<a id="sym-135394"></a>

## FDataflowVertexColorToAttributeNode::FDataflowVertexColorToAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexColorToAttributeNode.cpp, строка 21 · function

```
FDataflowVertexColorToAttributeNode::FDataflowVertexColorToAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 21–29

```
22 Инициализирует — : FDataflowNode(InParam, InGuid)
24 Вызывает RegisterInputConnection(&Collection)
25 Вызывает RegisterInputConnection(&ColorChannel)
26 Вызывает RegisterInputConnection(&AttributeName)
27 Вызывает RegisterInputConnection(&ScalingFactor)
28 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-135395"></a>

## FDataflowVertexColorToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexColorToAttributeNode.cpp, строка 31 · function

```
void FDataflowVertexColorToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 31–99

```
33 Если (Out->IsA(&Collection))
35   Объявляет — const FName InAttributeName = FName(GetValue(Context, &AttributeName, AttributeName));
36   Если (InAttributeName.IsNone())
38     Вызывает Context.Error(LOCTEXT("NoAttributeName_Msg", "Attribute name is empty, data transfer from vertex color will be skipped"), this, Out)
39     Вызывает SafeForwardInput(Context, &Collection, &Collection)
40     Завершает вызов без значения
43   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection, Collection);
45   Объявляет — const FName InVertexGroupName = VertexGroup.Name;
46   Если (!InCollection.HasGroup(InVertexGroupName))
48     Вызывает Context.Error(LOCTEXT("InvalidVertexGroup_Msg", "Vertex group does not exists, data transfer from vertex color will be skipped"), this, Out)
49     Вызывает SafeForwardInput(Context, &Collection, &Collection)
50     Завершает вызов без значения
54   Объявляет — TManagedArray<float>& TargetAttribute = InCollection.AddAttribute<float>(InAttributeName, InVertexGroupName);
55   Вызывает TargetAttribute.Fill(0)
58   Объявляет — const TManagedArray<FLinearColor>* VertexColorAttribute = InCollection.FindAttribute<FLinearColor>(FGeometryCollection::ColorAttribute, InVertexGroupName);
59   Если (!VertexColorAttribute)
62     Записывает в VertexColorAttribute значение InCollection.FindAttribute<FLinearColor>("RenderColor", InVertexGroupName)
64   Если (!VertexColorAttribute)
66     Вызывает Context.Warning(LOCTEXT("NoVertexColor_Msg", "No vertex color could be found in this collection, no data will be transfered and the attribute will be inititialized to zeros"), this, Out)
68   Иначе
70     Объявляет — const EDataflowImageChannel InColorChannel = GetValue(Context, &ColorChannel, ColorChannel);
71     Объявляет — const float InScalingFactor = FMath::Clamp(GetValue(Context, &ScalingFactor, ScalingFactor), 0.f, 1.f);
73     Объявляет — const int32 NumVertices = FMath::Min(TargetAttribute.Num(), VertexColorAttribute->Num());
74     Цикл — for (int32 Index = 0; Index < NumVertices; ++Index)
76       Объявляет — const FLinearColor Color = (*VertexColorAttribute)[Index];
77       Объявляет — float Value = 0;
78       Выбор ветви — switch (InColorChannel)
80         Ветка EDataflowImageChannel::Red
81           Записывает в Value значение Color.R
82           Выходит из ближайшего цикла или switch — break;
83         Ветка EDataflowImageChannel::Green
84           Записывает в Value значение Color.G
85           Выходит из ближайшего цикла или switch — break;
86         Ветка EDataflowImageChannel::Blue
87           Записывает в Value значение Color.B
88           Выходит из ближайшего цикла или switch — break;
89         Ветка EDataflowImageChannel::Alpha
90           Записывает в Value значение Color.A
91           Выходит из ближайшего цикла или switch — break;
93       Записывает в TargetAttribute[Index] значение Value * InScalingFactor
97   Вызывает SetValue(Context, MoveTemp(InCollection), &Collection)
```

<a id="sym-135396"></a>

## FDataflowVertexColorToAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexColorToAttributeNode.h, строка 46 · prototype

```
void FDataflowVertexColorToAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135395)

<a id="sym-135397"></a>

## UE::Dataflow::RegisterVertexColorToAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexColorToAttributeNode.h, строка 51 · prototype

```
void UE::Dataflow::RegisterVertexColorToAttributeNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135393)

<a id="sym-135398"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::Get

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 8 · function

```
FDataflowAddScalarVertexPropertyCallbackRegistry & FDataflowAddScalarVertexPropertyCallbackRegistry::Get()
```

Границы Ctags · строки 8–11

```
10 Возвращает TLazySingleton<FDataflowAddScalarVertexPropertyCallbackRegistry>::Get()
```

<a id="sym-135399"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::RegisterCallbacks

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 13 · function

```
void FDataflowAddScalarVertexPropertyCallbackRegistry::RegisterCallbacks(TUniquePtr<IDataflowAddScalarVertexPropertyCallbacks> && Callbacks)
```

AST · строки 13–16

```
15 Вызывает AllCallbacks.Add(Callbacks->GetName(), MoveTemp(Callbacks))
```

<a id="sym-135400"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::DeregisterCallbacks

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 18 · function

```
void FDataflowAddScalarVertexPropertyCallbackRegistry::DeregisterCallbacks(const FName & CallbacksName)
```

Передаёт управление AllCallbacks.Remove с аргументами CallbacksName. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает AllCallbacks.Remove(CallbacksName)
```

<a id="sym-135401"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupNames

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 23 · function

```
TArray<FName> FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupNames() const
```

AST · строки 23–35

```
25 Объявляет — TArray<FName> UniqueNames;
27 Перебор — for (const TPair<FName, TUniquePtr<IDataflowAddScalarVertexPropertyCallbacks>>& CallbacksEntry : AllCallbacks)
29   Перебор — for (const FName& GroupName : CallbacksEntry.Value->GetTargetGroupNames())
31     Вызывает UniqueNames.AddUnique(GroupName)
34 Возвращает UniqueNames
```

<a id="sym-135402"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupInfo

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 37 · function

```
FDataflowAddScalarVertexPropertyCallbackRegistry::FTargetGroupInfo FDataflowAddScalarVertexPropertyCallbackRegistry::GetTargetGroupInfo(FName TargetGroup) const
```

AST · строки 37–52

```
39 Объявляет — TArray<FTargetGroupInfo> OutInfos;
40 Перебор — for (const TPair<FName, TUniquePtr<IDataflowAddScalarVertexPropertyCallbacks>>& CallbacksEntry : AllCallbacks)
42   Вызывает CallbacksEntry.Value->GetTargetGroupInfos(OutInfos)
44 Перебор — for (const FTargetGroupInfo& Info : OutInfos)
46   Если (Info.TargetGroup == TargetGroup)
48     Возвращает Info
51 Возвращает {}
```

<a id="sym-135403"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 54 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters() const
```

AST · строки 54–66

```
56 Объявляет — TArray<UE::Dataflow::FRenderingParameter> UniqueParameters;
58 Перебор — for (const TPair<FName, TUniquePtr<IDataflowAddScalarVertexPropertyCallbacks>>& CallbacksEntry : AllCallbacks)
60   Перебор — for (const UE::Dataflow::FRenderingParameter& RenderingParameter : CallbacksEntry.Value->GetRenderingParameters())
62     Вызывает UniqueParameters.AddUnique(RenderingParameter)
65 Возвращает UniqueParameters
```

<a id="sym-135404"></a>

## FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVertexPropertyGroup.cpp, строка 68 · function

```
TArray<UE::Dataflow::FRenderingParameter> FDataflowAddScalarVertexPropertyCallbackRegistry::GetRenderingParameters(const FName & TargetGroup) const
```

AST · строки 68–95

```
70 Объявляет — TArray<UE::Dataflow::FRenderingParameter> UniqueParameters;
72 Перебор — for (const TPair<FName, TUniquePtr<IDataflowAddScalarVertexPropertyCallbacks>>& CallbacksEntry : AllCallbacks)
74   Объявляет — const TArray<UE::Dataflow::FRenderingParameter> RenderingParameters = CallbacksEntry.Value->GetRenderingParameters();
75   Объявляет — const TArray<FName> TargetGroups = CallbacksEntry.Value->GetTargetGroupNames();
76   Если (RenderingParameters.Num() == TargetGroups.Num())
78     Цикл — for (int32 TargetIndex = 0, NumTargets = TargetGroups.Num(); TargetIndex < NumTargets; ++TargetIndex)
80       Если (TargetGroups[TargetIndex] == TargetGroup)
82         Вызывает UniqueParameters.AddUnique(RenderingParameters[TargetIndex])
86   Иначе
86     Если (TargetGroups.Find(TargetGroup) != INDEX_NONE)
88       Перебор — for (const UE::Dataflow::FRenderingParameter& RenderingParameter : CallbacksEntry.Value->GetRenderingParameters())
90         Вызывает UniqueParameters.AddUnique(RenderingParameter)
94 Возвращает UniqueParameters
```

<a id="sym-135405"></a>

## UE::Dataflow::RegisterVisualizeAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.cpp, строка 15 · function

```
void UE::Dataflow::RegisterVisualizeAttributeNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowVisualizeAttributeNode. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVisualizeAttributeNode)
```

<a id="sym-135406"></a>

## FDataflowVisualizeAttributeNode::FDataflowVisualizeAttributeNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.cpp, строка 21 · function

```
FDataflowVisualizeAttributeNode::FDataflowVisualizeAttributeNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 21–27

```
22 Инициализирует — : FDataflowNode(InParam, InGuid)
24 Вызывает RegisterInputConnection(&Collection)
25 Вызывает RegisterInputConnection(&AttributeName)
26 Вызывает RegisterOutputConnection(&Collection, &Collection)
```

<a id="sym-135407"></a>

## FDataflowVisualizeAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.cpp, строка 29 · function

```
void FDataflowVisualizeAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 29–61

```
31 Если (Out->IsA(&Collection))
34   Объявляет — const FName InAttributeName = FName(GetValue(Context, &AttributeName, AttributeName));
35   Если (InAttributeName.IsNone())
37     Вызывает Context.Error(LOCTEXT("NoAttributeName_Msg", "Attribute name is empty, no data will be displayed"), this, Out)
38     Вызывает SafeForwardInput(Context, &Collection, &Collection)
39     Завершает вызов без значения
42   Объявляет — FManagedArrayCollection InCollection = GetValue(Context, &Collection, Collection);
44   Объявляет — const FName InVertexGroupName = VertexGroup.Name;
45   Если (!InCollection.HasGroup(InVertexGroupName))
47     Вызывает Context.Error(LOCTEXT("InvalidVertexGroup_Msg", "Vertex group does not exists, no data will be displayed"), this, Out)
48     Вызывает SafeForwardInput(Context, &Collection, &Collection)
49     Завершает вызов без значения
52   Если (!InCollection.HasAttribute(InAttributeName, InVertexGroupName))
54     Вызывает Context.Error(LOCTEXT("NoAttribute_Msg", "Attribute could not be found, no data will be displayed"), this, Out)
55     Вызывает SafeForwardInput(Context, &Collection, &Collection)
56     Завершает вызов без значения
59   Вызывает SafeForwardInput(Context, &Collection, &Collection)
```

<a id="sym-135408"></a>

## FDataflowVisualizeAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.cpp, строка 63 · function

```
FDataflowNode::FAttributeKey FDataflowVisualizeAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

AST · строки 63–70

```
65 Возвращает FAttributeKey { .AttributeName = FName(GetValue(Context, &AttributeName, AttributeName)), .GroupName = VertexGroup.Name, }
```

<a id="sym-135409"></a>

## FDataflowVisualizeAttributeNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.h, строка 37 · prototype

```
void FDataflowVisualizeAttributeNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135407)

<a id="sym-135410"></a>

## FDataflowVisualizeAttributeNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.h, строка 38 · prototype

```
FAttributeKey FDataflowVisualizeAttributeNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135408)

<a id="sym-135411"></a>

## UE::Dataflow::RegisterVisualizeAttributeNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/DataflowVisualizeAttributeNode.h, строка 43 · prototype

```
void UE::Dataflow::RegisterVisualizeAttributeNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135405)

<a id="sym-135412"></a>

## FDataflowAbsFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.cpp, строка 7 · function

```
FBox FDataflowAbsFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135413"></a>

## FDataflowAbsFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.cpp, строка 17 · function

```
void FDataflowAbsFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение FMath::Abs(OutValueFromInputSampler[Idx])
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135414"></a>

## FDataflowAbsVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.cpp, строка 40 · function

```
FBox FDataflowAbsVectorSampler::GetRenderBounds() const
```

AST · строки 40–48

```
42 Если (Sampler.IsValid())
44   Возвращает Sampler->GetRenderBounds()
47 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135415"></a>

## FDataflowAbsVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.cpp, строка 50 · function

```
void FDataflowAbsVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 50–73

```
52 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
54   Объявляет — TArray<FVector3f> OutValueFromInputSampler;
55   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
57   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
59   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
61     Записывает в OutValues[Idx] значение FVector3f(FMath::Abs(OutValueFromInputSampler[Idx].X), FMath::Abs(OutValueFromInputSampler[Idx].Y), FMath::Abs(OutValueFromInputSampler[Idx].Z))
66 Иначе
68   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
70     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135416"></a>

## FDataflowAbsSamplerNode::FDataflowAbsSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.cpp, строка 75 · function

```
FDataflowAbsSamplerNode::FDataflowAbsSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 75–85

```
76 Инициализирует — : FDataflowNode(InParam, InGuid)
78 Объявляет — static const FName MainTypeGroup("Main");
80 Вызывает RegisterInputConnection(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
82 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-135417"></a>

## FDataflowAbsSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.cpp, строка 87 · function

```
void FDataflowAbsSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 87–116

```
89 Если (Out->IsA(&Sampler))
91   Если (const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>())
93     Объявляет — TSharedRef<FDataflowAbsFloatSampler> Impl = MakeShared<FDataflowAbsFloatSampler>();
95     Записывает в Impl->Sampler значение FloatSampler->GetImpl()
97     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
99     Вызывает SetValue(Context, OutSampler, &Sampler)
100     Завершает вызов без значения
102   Иначе
102     Если (const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>())
104       Объявляет — TSharedRef<FDataflowAbsVectorSampler> Impl = MakeShared<FDataflowAbsVectorSampler>();
106       Записывает в Impl->Sampler значение VectorSampler->GetImpl()
108       Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
110       Вызывает SetValue(Context, OutSampler, &Sampler)
111       Завершает вызов без значения
114   Вызывает SafeForwardInput(Context, &Sampler, &Sampler)
```

<a id="sym-135418"></a>

## FDataflowAbsFloatSampler::~FDataflowAbsFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 18 · prototype

```
FDataflowAbsFloatSampler::~FDataflowAbsFloatSampler()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135419"></a>

## FDataflowAbsFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 19 · prototype

```
void FDataflowAbsFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135413)

<a id="sym-135420"></a>

## FDataflowAbsFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 20 · prototype

```
FBox FDataflowAbsFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135412)

<a id="sym-135421"></a>

## FDataflowAbsVectorSampler::~FDataflowAbsVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 32 · prototype

```
FDataflowAbsVectorSampler::~FDataflowAbsVectorSampler()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135422"></a>

## FDataflowAbsVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 33 · prototype

```
void FDataflowAbsVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135415)

<a id="sym-135423"></a>

## FDataflowAbsVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 34 · prototype

```
FBox FDataflowAbsVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135414)

<a id="sym-135424"></a>

## FDataflowAbsSamplerNode::FDataflowAbsSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 51 · prototype

```
FDataflowAbsSamplerNode::FDataflowAbsSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135416)

<a id="sym-135425"></a>

## FDataflowAbsSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAbsSamplerNode.h, строка 57 · prototype

```
void FDataflowAbsSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135417)

<a id="sym-135426"></a>

## FDataflowAddFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.cpp, строка 10 · function

```
FBox FDataflowAddFloatSampler::GetRenderBounds() const
```

AST · строки 10–34

```
12 Объявляет — FBox RenderBounds = FBox(ForceInit);
14 Объявляет — int32 NumAddedRenderBounds = 0;
16 Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
18   Если (Sampler.IsValid())
20     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
23   Операция — NumAddedRenderBounds++
26 Если (NumAddedRenderBounds)
28   Возвращает RenderBounds
30 Иначе
32   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135427"></a>

## FDataflowAddFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.cpp, строка 36 · function

```
void FDataflowAddFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 36–57

```
38 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
40   Записывает в OutValues[Index] значение 0
43 Если (Positions.Num() == OutValues.Num())
45   Объявляет — TArray<float> OneSamplerValues;
47   Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
49     Вызывает OneSamplerValues.Init(0, OutValues.Num())
50     Вызывает Sampler->Sample(Positions, OneSamplerValues)
51     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
53       Обновляет OutValues[Index] операцией += с OneSamplerValues[Index]
```

<a id="sym-135428"></a>

## FDataflowAddVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.cpp, строка 59 · function

```
FBox FDataflowAddVectorSampler::GetRenderBounds() const
```

AST · строки 59–83

```
61 Объявляет — FBox RenderBounds = FBox(ForceInit);
63 Объявляет — int32 NumAddedRenderBounds = 0;
65 Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
67   Если (Sampler.IsValid())
69     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
72   Операция — NumAddedRenderBounds++
75 Если (NumAddedRenderBounds)
77   Возвращает RenderBounds
79 Иначе
81   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135429"></a>

## FDataflowAddVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.cpp, строка 85 · function

```
void FDataflowAddVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 85–106

```
87 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
89   Записывает в OutValues[Index] значение FVector3f::ZeroVector
92 Если (Positions.Num() == OutValues.Num())
94   Объявляет — TArray<FVector3f> OneSamplerValues;
96   Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
98     Вызывает OneSamplerValues.Init(FVector3f::ZeroVector, OutValues.Num())
99     Вызывает Sampler->Sample(Positions, OneSamplerValues)
100     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
102       Обновляет OutValues[Index] операцией += с OneSamplerValues[Index]
```

<a id="sym-135430"></a>

## FDataflowAddSamplerNode::FDataflowAddSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.cpp, строка 110 · function

```
FDataflowAddSamplerNode::FDataflowAddSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 110–114

```
111 Инициализирует — : FDataflowMultiInputSamplerNodeBase(InParam, InGuid)
113 Вызывает RegisterInitialConnections()
```

<a id="sym-135431"></a>

## FDataflowAddSamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.cpp, строка 116 · function

```
void FDataflowAddSamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

AST · строки 116–157

```
119 Объявляет — const int32 NumSamplers = GetNumSamplerInputs();
120 Если (NumSamplers == 0)
122   Завершает вызов без значения
125 Объявляет — const FDataflowSamplerTypes::FStorageType& FirstSampler = GetSamplerInput(Context, 0);
126 Если (FirstSampler.TryGet<FDataflowFloatSampler>())
128   Объявляет — TSharedPtr<FDataflowAddFloatSampler> OutImpl = MakeShared<FDataflowAddFloatSampler>();
129   Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
131     Если (const FDataflowFloatSampler* FloatSampler = GetSamplerInput(Context, Index).TryGet<FDataflowFloatSampler>())
133       Если (TSharedPtr<const FDataflowFloatSamplerBase> SamplerImpl = FloatSampler->GetImpl())
135         Вызывает OutImpl->Samplers.Add(SamplerImpl)
139   Записывает в OutSampler значение FDataflowFloatSampler(OutImpl)
141 Иначе
141   Если (FirstSampler.TryGet<FDataflowVectorSampler>())
143     Объявляет — TSharedPtr<FDataflowAddVectorSampler> OutImpl = MakeShared<FDataflowAddVectorSampler>();
144     Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
146       Если (const FDataflowVectorSampler* VectorSampler = GetSamplerInput(Context, Index).TryGet<FDataflowVectorSampler>())
148         Если (TSharedPtr<const FDataflowVectorSamplerBase> SamplerImpl = VectorSampler->GetImpl())
150           Вызывает OutImpl->Samplers.Add(SamplerImpl)
154     Записывает в OutSampler значение FDataflowVectorSampler(OutImpl)
```

<a id="sym-135432"></a>

## FDataflowAddFloatSampler::~FDataflowAddFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 13 · prototype

```
FDataflowAddFloatSampler::~FDataflowAddFloatSampler()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135433"></a>

## FDataflowAddFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 14 · prototype

```
void FDataflowAddFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135427)

<a id="sym-135434"></a>

## FDataflowAddFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 15 · prototype

```
FBox FDataflowAddFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135426)

<a id="sym-135435"></a>

## FDataflowAddVectorSampler::~FDataflowAddVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 26 · prototype

```
FDataflowAddVectorSampler::~FDataflowAddVectorSampler()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135436"></a>

## FDataflowAddVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 27 · prototype

```
void FDataflowAddVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135429)

<a id="sym-135437"></a>

## FDataflowAddVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 28 · prototype

```
FBox FDataflowAddVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135428)

<a id="sym-135438"></a>

## FDataflowAddSamplerNode::FDataflowAddSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 46 · prototype

```
FDataflowAddSamplerNode::FDataflowAddSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135430)

<a id="sym-135439"></a>

## FDataflowAddSamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowAddSamplerNode.h, строка 47 · prototype

```
void FDataflowAddSamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135431)

<a id="sym-135440"></a>

## FDataflowClampFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.cpp, строка 7 · function

```
FBox FDataflowClampFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135441"></a>

## FDataflowClampFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.cpp, строка 17 · function

```
void FDataflowClampFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение FMath::Clamp(OutValueFromInputSampler[Idx], Min, Max)
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135442"></a>

## FDataflowClampFloatSamplerNode::FDataflowClampFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.cpp, строка 40 · function

```
FDataflowClampFloatSamplerNode::FDataflowClampFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 40–47

```
41 Инициализирует — : FDataflowNode(InParam, InGuid)
43 Вызывает RegisterInputConnection(&Sampler)
44 Вызывает RegisterInputConnection(&ClampSampler.Min, GET_MEMBER_NAME_CHECKED(FDataflowClampFloatSampler, Min))
45 Вызывает RegisterInputConnection(&ClampSampler.Max, GET_MEMBER_NAME_CHECKED(FDataflowClampFloatSampler, Max))
46 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135443"></a>

## FDataflowClampFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.cpp, строка 49 · function

```
void FDataflowClampFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 49–65

```
51 Если (Out->IsA(&Sampler))
53   Объявляет — const FDataflowFloatSampler& FloatSampler = GetValue(Context, &Sampler);
55   Объявляет — TSharedRef<FDataflowClampFloatSampler> Impl = MakeShared<FDataflowClampFloatSampler>();
57   Записывает в Impl->Sampler значение FloatSampler.GetImpl()
58   Записывает в Impl->Min значение GetValue(Context, &ClampSampler.Min)
59   Записывает в Impl->Max значение GetValue(Context, &ClampSampler.Max)
61   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
63   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135444"></a>

## FDataflowClampFloatSampler::~FDataflowClampFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.h, строка 15 · prototype

```
FDataflowClampFloatSampler::~FDataflowClampFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135445"></a>

## FDataflowClampFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.h, строка 16 · prototype

```
void FDataflowClampFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135441)

<a id="sym-135446"></a>

## FDataflowClampFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.h, строка 17 · prototype

```
FBox FDataflowClampFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135440)

<a id="sym-135447"></a>

## FDataflowClampFloatSamplerNode::FDataflowClampFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.h, строка 42 · prototype

```
FDataflowClampFloatSamplerNode::FDataflowClampFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135442)

<a id="sym-135448"></a>

## FDataflowClampFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowClampSamplerNode.h, строка 51 · prototype

```
void FDataflowClampFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135443)

<a id="sym-135449"></a>

## FDataflowColorRampVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.cpp, строка 7 · function

```
FBox FDataflowColorRampVectorSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135450"></a>

## FDataflowColorRampVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.cpp, строка 17 · function

```
void FDataflowColorRampVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 17–54

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Если (Max - Min < SMALL_NUMBER)
28     Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
30       Записывает в OutValues[Idx] значение FVector3f::ZeroVector
33     Завершает вызов без значения
36   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
39     Объявляет — float NormalizedValue = (OutValueFromInputSampler[Idx] - Min) / (Max - Min);
40     Записывает в NormalizedValue значение FMath::Clamp(NormalizedValue, 0.f, 1.f)
42     Объявляет — FLinearColor Color = ColorRamp.GetLinearColorValue(NormalizedValue);
44     Записывает в OutValues[Idx] значение FVector3f(Color.R, Color.G, Color.B)
47 Иначе
49   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
51     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135451"></a>

## FDataflowColorRampSamplerNode::FDataflowColorRampSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.cpp, строка 56 · function

```
FDataflowColorRampSamplerNode::FDataflowColorRampSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 56–65

```
57 Инициализирует — : FDataflowNode(InParam, InGuid)
59 Вызывает RegisterInputConnection(&Sampler)
60 Вызывает RegisterOutputConnection(&ColorSampler)
62 Объявляет — constexpr bool bOnlyRGB = true;
63 Вызывает ColorRampSampler.ColorRamp.SetColorAtTime(0.f, FColor::Purple, bOnlyRGB)
64 Вызывает ColorRampSampler.ColorRamp.SetColorAtTime(1.0f, FLinearColor::Yellow, bOnlyRGB)
```

<a id="sym-135452"></a>

## FDataflowColorRampSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.cpp, строка 67 · function

```
void FDataflowColorRampSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 67–82

```
69 Если (Out->IsA(&ColorSampler))
71   Объявляет — const FDataflowFloatSampler& InFloatSampler = GetValue(Context, &Sampler);
73   Объявляет — TSharedRef<FDataflowColorRampVectorSampler> Impl = MakeShared<FDataflowColorRampVectorSampler>(ColorRampSampler);
75   Записывает в Impl->Sampler значение InFloatSampler.GetImpl()
77   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
79   Вызывает SetValue(Context, OutSampler, &ColorSampler)
80   Завершает вызов без значения
```

<a id="sym-135453"></a>

## FDataflowColorRampVectorSampler::~FDataflowColorRampVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.h, строка 17 · prototype

```
FDataflowColorRampVectorSampler::~FDataflowColorRampVectorSampler()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135454"></a>

## FDataflowColorRampVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.h, строка 18 · prototype

```
void FDataflowColorRampVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135450)

<a id="sym-135455"></a>

## FDataflowColorRampVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.h, строка 19 · prototype

```
FBox FDataflowColorRampVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135449)

<a id="sym-135456"></a>

## FDataflowColorRampSamplerNode::FDataflowColorRampSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.h, строка 51 · prototype

```
FDataflowColorRampSamplerNode::FDataflowColorRampSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135451)

<a id="sym-135457"></a>

## FDataflowColorRampSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowColorRampSamplerNode.h, строка 66 · prototype

```
void FDataflowColorRampSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135452)

<a id="sym-135458"></a>

## FDataflowCombineVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.cpp, строка 7 · function

```
FBox FDataflowCombineVectorSampler::GetRenderBounds() const
```

AST · строки 7–32

```
9 Объявляет — FBox RenderBounds = FBox(ForceInit);
11 Если (FloatSamplerX.IsValid() || FloatSamplerY.IsValid() || FloatSamplerZ.IsValid())
13   Если (FloatSamplerX.IsValid())
15     Обновляет RenderBounds операцией += с FloatSamplerX->GetRenderBounds()
18   Если (FloatSamplerY.IsValid())
20     Обновляет RenderBounds операцией += с FloatSamplerY->GetRenderBounds()
23   Если (FloatSamplerZ.IsValid())
25     Обновляет RenderBounds операцией += с FloatSamplerZ->GetRenderBounds()
28   Возвращает RenderBounds
31 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135459"></a>

## FDataflowCombineVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.cpp, строка 34 · function

```
void FDataflowCombineVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 34–71

```
36 Если (Positions.Num() == OutValues.Num())
38   Объявляет — TArray<float> OutValueFromFloatSamplerX, OutValueFromFloatSamplerY, OutValueFromFloatSamplerZ;
40   Вызывает OutValueFromFloatSamplerX.Init(0.f, OutValues.Num())
41   Вызывает OutValueFromFloatSamplerY.Init(0.f, OutValues.Num())
42   Вызывает OutValueFromFloatSamplerZ.Init(0.f, OutValues.Num())
44   Если (FloatSamplerX.IsValid())
46     Вызывает FloatSamplerX->Sample(Positions, OutValueFromFloatSamplerX)
49   Если (FloatSamplerY.IsValid())
51     Вызывает FloatSamplerY->Sample(Positions, OutValueFromFloatSamplerY)
54   Если (FloatSamplerZ.IsValid())
56     Вызывает FloatSamplerZ->Sample(Positions, OutValueFromFloatSamplerZ)
59   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
61     Записывает в OutValues[Idx] значение FVector3f(OutValueFromFloatSamplerX[Idx], OutValueFromFloatSamplerY[Idx], OutValueFromFloatSamplerZ[Idx])
64 Иначе
66   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
68     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135460"></a>

## FDataflowCombineFloatSamplerNode::FDataflowCombineFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.cpp, строка 73 · function

```
FDataflowCombineFloatSamplerNode::FDataflowCombineFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 73–80

```
74 Инициализирует — : FDataflowNode(InParam, InGuid)
76 Вызывает RegisterInputConnection(&FloatSamplerX)
77 Вызывает RegisterInputConnection(&FloatSamplerY)
78 Вызывает RegisterInputConnection(&FloatSamplerZ)
79 Вызывает RegisterOutputConnection(&VectorSampler)
```

<a id="sym-135461"></a>

## FDataflowCombineFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.cpp, строка 82 · function

```
void FDataflowCombineFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 82–100

```
84 Если (Out->IsA(&VectorSampler))
86   Объявляет — const FDataflowFloatSampler& InFloatSamplerX = GetValue(Context, &FloatSamplerX);
87   Объявляет — const FDataflowFloatSampler& InFloatSamplerY = GetValue(Context, &FloatSamplerY);
88   Объявляет — const FDataflowFloatSampler& InFloatSamplerZ = GetValue(Context, &FloatSamplerZ);
90   Объявляет — TSharedRef<FDataflowCombineVectorSampler> Impl = MakeShared<FDataflowCombineVectorSampler>();
92   Записывает в Impl->FloatSamplerX значение InFloatSamplerX.GetImpl()
93   Записывает в Impl->FloatSamplerY значение InFloatSamplerY.GetImpl()
94   Записывает в Impl->FloatSamplerZ значение InFloatSamplerZ.GetImpl()
96   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
98   Вызывает SetValue(Context, OutSampler, &VectorSampler)
```

<a id="sym-135462"></a>

## FDataflowCombineVectorSampler::~FDataflowCombineVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.h, строка 15 · prototype

```
FDataflowCombineVectorSampler::~FDataflowCombineVectorSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135463"></a>

## FDataflowCombineVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.h, строка 16 · prototype

```
void FDataflowCombineVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135459)

<a id="sym-135464"></a>

## FDataflowCombineVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.h, строка 17 · prototype

```
FBox FDataflowCombineVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135458)

<a id="sym-135465"></a>

## FDataflowCombineFloatSamplerNode::FDataflowCombineFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.h, строка 41 · prototype

```
FDataflowCombineFloatSamplerNode::FDataflowCombineFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135460)

<a id="sym-135466"></a>

## FDataflowCombineFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowCombineSamplerNode.h, строка 56 · prototype

```
void FDataflowCombineFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135461)

<a id="sym-135467"></a>

## FDataflowDistanceFromBoxFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.cpp, строка 7 · function

```
FBox FDataflowDistanceFromBoxFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135468"></a>

## FDataflowDistanceFromBoxFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.cpp, строка 12 · function

```
void FDataflowDistanceFromBoxFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–31

```
14 Если (Positions.Num() == OutValues.Num())
16   Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
18     Записывает в OutValues[Idx] значение FMath::Sqrt( FMath::Square(FMath::Max3(0.0, Box.Min.X - Positions[Idx].X, Positions[Idx].X - Box.Max.X)) + FMath::Square(FMath::Max3(0.0, Box.Min.Y - Positions[Idx].Y, Positions[Idx].Y - Box.Max.Y)) + FMath::Square(FMath::Max3(0.0, Box.Min.Z - Positions[Idx].Z, Positions[Idx].Z - Box.Max.Z)))
24 Иначе
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135469"></a>

## FDataflowDistanceFromBoxFloatSamplerNode::FDataflowDistanceFromBoxFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.cpp, строка 33 · function

```
FDataflowDistanceFromBoxFloatSamplerNode::FDataflowDistanceFromBoxFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 33–38

```
34 Инициализирует — : FDataflowNode(InParam, InGuid)
36 Вызывает RegisterInputConnection(&DistanceFromBoxSampler.Box, GET_MEMBER_NAME_CHECKED(FDataflowDistanceFromBoxFloatSampler, Box))
37 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135470"></a>

## FDataflowDistanceFromBoxFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.cpp, строка 40 · function

```
void FDataflowDistanceFromBoxFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 40–52

```
42 Если (Out->IsA(&Sampler))
44   Объявляет — TSharedRef<FDataflowDistanceFromBoxFloatSampler> Impl = MakeShared<FDataflowDistanceFromBoxFloatSampler>();
46   Записывает в Impl->Box значение GetValue(Context, &DistanceFromBoxSampler.Box)
48   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
50   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135471"></a>

## FDataflowDistanceFromBoxFloatSampler::~FDataflowDistanceFromBoxFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.h, строка 15 · prototype

```
FDataflowDistanceFromBoxFloatSampler::~FDataflowDistanceFromBoxFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135472"></a>

## FDataflowDistanceFromBoxFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.h, строка 16 · prototype

```
void FDataflowDistanceFromBoxFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135468)

<a id="sym-135473"></a>

## FDataflowDistanceFromBoxFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.h, строка 17 · prototype

```
FBox FDataflowDistanceFromBoxFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135467)

<a id="sym-135474"></a>

## FDataflowDistanceFromBoxFloatSamplerNode::FDataflowDistanceFromBoxFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.h, строка 39 · prototype

```
FDataflowDistanceFromBoxFloatSamplerNode::FDataflowDistanceFromBoxFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135469)

<a id="sym-135475"></a>

## FDataflowDistanceFromBoxFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromBoxSamplerNode.h, строка 48 · prototype

```
void FDataflowDistanceFromBoxFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135470)

<a id="sym-135476"></a>

## FDataflowDistanceFromPlaneFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.cpp, строка 7 · function

```
FBox FDataflowDistanceFromPlaneFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135477"></a>

## FDataflowDistanceFromPlaneFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.cpp, строка 12 · function

```
void FDataflowDistanceFromPlaneFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–28

```
14 Если (Positions.Num() == OutValues.Num())
16   Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
18     Записывает в OutValues[Idx] значение FMath::Abs(Plane.DistanceFromPoint((FVector)Positions[Idx]))
21 Иначе
23   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
25     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135478"></a>

## FDataflowDistanceFromPlaneFloatSamplerNode::FDataflowDistanceFromPlaneFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.cpp, строка 30 · function

```
FDataflowDistanceFromPlaneFloatSamplerNode::FDataflowDistanceFromPlaneFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 30–35

```
31 Инициализирует — : FDataflowNode(InParam, InGuid)
33 Вызывает RegisterInputConnection(&DistanceFromPlaneSampler.Plane, GET_MEMBER_NAME_CHECKED(FDataflowDistanceFromPlaneFloatSampler, Plane))
34 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135479"></a>

## FDataflowDistanceFromPlaneFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.cpp, строка 37 · function

```
void FDataflowDistanceFromPlaneFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 37–49

```
39 Если (Out->IsA(&Sampler))
41   Объявляет — TSharedRef<FDataflowDistanceFromPlaneFloatSampler> Impl = MakeShared<FDataflowDistanceFromPlaneFloatSampler>();
43   Записывает в Impl->Plane значение GetValue(Context, &DistanceFromPlaneSampler.Plane)
45   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
47   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135480"></a>

## FDataflowDistanceFromPlaneFloatSampler::~FDataflowDistanceFromPlaneFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.h, строка 16 · prototype

```
FDataflowDistanceFromPlaneFloatSampler::~FDataflowDistanceFromPlaneFloatSampler()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135481"></a>

## FDataflowDistanceFromPlaneFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.h, строка 17 · prototype

```
void FDataflowDistanceFromPlaneFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135477)

<a id="sym-135482"></a>

## FDataflowDistanceFromPlaneFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.h, строка 18 · prototype

```
FBox FDataflowDistanceFromPlaneFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135476)

<a id="sym-135483"></a>

## FDataflowDistanceFromPlaneFloatSamplerNode::FDataflowDistanceFromPlaneFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.h, строка 40 · prototype

```
FDataflowDistanceFromPlaneFloatSamplerNode::FDataflowDistanceFromPlaneFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135478)

<a id="sym-135484"></a>

## FDataflowDistanceFromPlaneFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromPlaneSamplerNode.h, строка 49 · prototype

```
void FDataflowDistanceFromPlaneFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135479)

<a id="sym-135485"></a>

## FDataflowDistanceFromSphereFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.cpp, строка 7 · function

```
FBox FDataflowDistanceFromSphereFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135486"></a>

## FDataflowDistanceFromSphereFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.cpp, строка 12 · function

```
void FDataflowDistanceFromSphereFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–28

```
14 Если (Positions.Num() == OutValues.Num())
16   Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
18     Записывает в OutValues[Idx] значение FMath::Abs((FVector(Positions[Idx]) - Sphere.Center).Length() - Sphere.W)
21 Иначе
23   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
25     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135487"></a>

## FDataflowDistanceFromSphereFloatSamplerNode::FDataflowDistanceFromSphereFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.cpp, строка 30 · function

```
FDataflowDistanceFromSphereFloatSamplerNode::FDataflowDistanceFromSphereFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 30–35

```
31 Инициализирует — : FDataflowNode(InParam, InGuid)
33 Вызывает RegisterInputConnection(&DistanceFromSphereSampler.Sphere, GET_MEMBER_NAME_CHECKED(FDataflowDistanceFromSphereFloatSampler, Sphere))
34 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135488"></a>

## FDataflowDistanceFromSphereFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.cpp, строка 37 · function

```
void FDataflowDistanceFromSphereFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 37–49

```
39 Если (Out->IsA(&Sampler))
41   Объявляет — TSharedRef<FDataflowDistanceFromSphereFloatSampler> Impl = MakeShared<FDataflowDistanceFromSphereFloatSampler>();
43   Записывает в Impl->Sphere значение GetValue(Context, &DistanceFromSphereSampler.Sphere)
45   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
47   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135489"></a>

## FDataflowDistanceFromSphereFloatSampler::~FDataflowDistanceFromSphereFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.h, строка 15 · prototype

```
FDataflowDistanceFromSphereFloatSampler::~FDataflowDistanceFromSphereFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135490"></a>

## FDataflowDistanceFromSphereFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.h, строка 16 · prototype

```
void FDataflowDistanceFromSphereFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135486)

<a id="sym-135491"></a>

## FDataflowDistanceFromSphereFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.h, строка 17 · prototype

```
FBox FDataflowDistanceFromSphereFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135485)

<a id="sym-135492"></a>

## FDataflowDistanceFromSphereFloatSamplerNode::FDataflowDistanceFromSphereFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.h, строка 39 · prototype

```
FDataflowDistanceFromSphereFloatSamplerNode::FDataflowDistanceFromSphereFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135487)

<a id="sym-135493"></a>

## FDataflowDistanceFromSphereFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowDistanceFromSphereSamplerNode.h, строка 48 · prototype

```
void FDataflowDistanceFromSphereFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135488)

<a id="sym-135494"></a>

## FDataflowElectricFieldVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.cpp, строка 8 · function

```
FBox FDataflowElectricFieldVectorSampler::GetRenderBounds() const
```

AST · строки 8–26

```
10 Если (!RenderBounds.IsValid)
12   Объявляет — FBox Bounds(ForceInit);
14   Цикл — for (int32 IdxCharge = 0; IdxCharge < Charges.Num(); ++IdxCharge)
16     Обновляет Bounds операцией += с Charges[IdxCharge].GetPosition()
19   Объявляет — FVector Padding(20.0);
20   Возвращает Bounds.ExpandBy(Padding, Padding)
22 Иначе
24   Возвращает RenderBounds
```

<a id="sym-135495"></a>

## FDataflowElectricFieldVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.cpp, строка 28 · function

```
void FDataflowElectricFieldVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 28–95

```
31 Объявляет — constexpr double K = 8.99e9;
32 Объявляет — constexpr double Correction = 1e-4;
34 Если (Positions.Num() == OutValues.Num())
36   Объявляет — TArray<FDataflowCharge> ChargesArr = Charges;
38   Объявляет — GeometryCollection::Facades::FPointsFacade PointFacade = ChargesFromSampler.GetPointsFacade();
39   Объявляет — const int32 NumPoints = PointFacade.GetNumPoints();
41   Объявляет — const FName PointAttr = "Point";
42   Объявляет — const FName ChargeAttr = "Charge";
44   Если (NumPoints > 0)
46     Вызывает ChargesArr.Empty()
48     Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
50       Вызывает ChargesArr.Add(FDataflowCharge(FVector(PointFacade.GetVector3AttributeValue(PointAttr, Idx)), PointFacade.GetFloatAttributeValue(ChargeAttr, Idx)))
55   Цикл — for (int32 IdxPosition = 0; IdxPosition < Positions.Num(); ++IdxPosition)
57     Объявляет — FVector ESum = FVector::ZeroVector;
59     Цикл — for (int32 IdxCharge = 0; IdxCharge < ChargesArr.Num(); ++IdxCharge)
61       Объявляет — FVector ToCharge = FVector(Positions[IdxPosition]) - ChargesArr[IdxCharge].GetPosition();
62       Объявляет — double Distance = ToCharge.Length();
64       Если (Distance > SMALL_NUMBER)
66         Объявляет — double Mag = K * ChargesArr[IdxCharge].GetCharge() / FMath::Square(Distance);
68         Вызывает ToCharge.Normalize()
69         Объявляет — FVector EAtPosition = ToCharge * Mag;
71         Обновляет ESum операцией += с EAtPosition
75     Обновляет ESum операцией *= с Scalar * Correction
77     Если (bClamp)
79       Объявляет — double ESumMagnitudeClamped = FMath::Clamp(ESum.Length(), 0.0, MaxMagnitude);
81       Вызывает ESum.Normalize()
82       Обновляет ESum операцией *= с ESumMagnitudeClamped
85     Записывает в OutValues[IdxPosition] значение FVector3f(ESum)
88 Иначе
90   Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
92     Записывает в OutValues[Index] значение FVector3f(0.f)
```

<a id="sym-135496"></a>

## FDataflowElectricFieldVectorSamplerNode::FDataflowElectricFieldVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.cpp, строка 97 · function

```
FDataflowElectricFieldVectorSamplerNode::FDataflowElectricFieldVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 97–106

```
98 Инициализирует — : FDataflowNode(InParam, InGuid)
100 Вызывает RegisterInputConnection(&ElectricFieldSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowElectricFieldVectorSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
103 Вызывает RegisterInputConnection(&Charges)
105 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135497"></a>

## FDataflowElectricFieldVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.cpp, строка 108 · function

```
void FDataflowElectricFieldVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 108–121

```
110 Если (Out->IsA(&Sampler))
112   Объявляет — TSharedRef<FDataflowElectricFieldVectorSampler> Impl = MakeShared<FDataflowElectricFieldVectorSampler>(ElectricFieldSampler);
113   Записывает в Impl->Charges значение ElectricFieldSampler.Charges
114   Записывает в Impl->Scalar значение ElectricFieldSampler.Scalar
115   Записывает в Impl->RenderBounds значение GetValue(Context, &ElectricFieldSampler.RenderBounds)
116   Записывает в Impl->ChargesFromSampler значение GetValue(Context, &Charges)
118   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
119   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135498"></a>

## FDataflowCharge::FDataflowCharge

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 20 · function

```
GENERATED_USTRUCT_BODY () FDataflowCharge::FDataflowCharge()
```

AST · строки 20–24

```
20 Инициализирует — : Position(FVector::ZeroVector), Charge(0.0)
23 Пустое тело функции.
```

<a id="sym-135499"></a>

## FDataflowCharge::FDataflowCharge

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 26 · function

```
FDataflowCharge::FDataflowCharge(const FVector & InPosition,const double InCharge)
```

AST · строки 26–30

```
26 Инициализирует — : Position(InPosition), Charge(InCharge)
29 Пустое тело функции.
```

<a id="sym-135500"></a>

## FDataflowCharge::FDataflowCharge

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 32 · function

```
FDataflowCharge::FDataflowCharge(const FDataflowCharge & InCharge)
```

AST · строки 32–36

```
34 Записывает в Position значение InCharge.GetPosition()
35 Записывает в Charge значение InCharge.GetCharge()
```

<a id="sym-135501"></a>

## FDataflowCharge::GetPosition

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 38 · function

```
FVector FDataflowCharge::GetPosition() const
```

AST · строки 38–38

```
38 Возвращает Position
```

<a id="sym-135502"></a>

## FDataflowCharge::GetCharge

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 39 · function

```
double FDataflowCharge::GetCharge() const
```

AST · строки 39–39

```
39 Возвращает Charge
```

<a id="sym-135503"></a>

## FDataflowElectricFieldVectorSampler::~FDataflowElectricFieldVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 54 · prototype

```
FDataflowElectricFieldVectorSampler::~FDataflowElectricFieldVectorSampler()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135504"></a>

## FDataflowElectricFieldVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 55 · prototype

```
void FDataflowElectricFieldVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135495)

<a id="sym-135505"></a>

## FDataflowElectricFieldVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 56 · prototype

```
FBox FDataflowElectricFieldVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135494)

<a id="sym-135506"></a>

## FDataflowElectricFieldVectorSamplerNode::FDataflowElectricFieldVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 88 · prototype

```
FDataflowElectricFieldVectorSamplerNode::FDataflowElectricFieldVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135496)

<a id="sym-135507"></a>

## FDataflowElectricFieldVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowElectricFieldVectorSamplerNode.h, строка 100 · prototype

```
void FDataflowElectricFieldVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135497)

<a id="sym-135508"></a>

## UE::Dataflow::RegisterGradientSamplerNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 8 · function

```
void UE::Dataflow::RegisterGradientSamplerNodes()
```

AST · строки 8–13

```
10 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowLinearGradientFloatSamplerNode)
11 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowLinearGradientFromBoxFloatSamplerNode)
12 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRadialGradientFloatSamplerNode)
```

<a id="sym-135509"></a>

## FDataflowLinearGradientFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 18 · function

```
FBox FDataflowLinearGradientFloatSampler::GetRenderBounds() const
```

AST · строки 18–26

```
20 Объявляет — FBox Box;
22 Обновляет Box операцией += с FVector(StartPoint)
23 Обновляет Box операцией += с FVector(EndPoint)
25 Возвращает Box
```

<a id="sym-135510"></a>

## FDataflowLinearGradientFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 28 · function

```
void FDataflowLinearGradientFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 28–54

```
30 Объявляет — const FVector3f GradientDirection = EndPoint - StartPoint;
31 Объявляет — const double SquareLength = GradientDirection.SquaredLength();
33 Если (SquareLength < UE_SMALL_NUMBER)
35   Перебор — for (float& OutValue : OutValues)
37     Записывает в OutValue значение StartValue
39   Завершает вызов без значения
42 Объявляет — const float InvSquareLength = 1.f / SquareLength;
44 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
45 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
47   Объявляет — const FVector3f LocalPosition = Positions[Index] - StartPoint;
48   Объявляет — const float Alpha = LocalPosition.Dot(GradientDirection) * InvSquareLength;
49   Объявляет — const float Value = FMath::Lerp(StartValue, EndValue, Alpha);
50   Записывает в OutValues[Index] значение (bClamp) ? FMath::Clamp(Value, FMath::Min(StartValue, EndValue), FMath::Max(StartValue, EndValue)) : Value
```

<a id="sym-135511"></a>

## FDataflowLinearGradientFloatSamplerNode::FDataflowLinearGradientFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 56 · function

```
FDataflowLinearGradientFloatSamplerNode::FDataflowLinearGradientFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 56–65

```
57 Инициализирует — : FDataflowNode(InParam, InGuid)
59 Вызывает RegisterInputConnection(&Gradient.StartPoint, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFloatSampler, StartPoint))
60 Вызывает RegisterInputConnection(&Gradient.StartValue, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFloatSampler, StartValue))
61 Вызывает RegisterInputConnection(&Gradient.EndPoint, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFloatSampler, EndPoint))
62 Вызывает RegisterInputConnection(&Gradient.EndValue, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFloatSampler, EndValue))
63 Вызывает RegisterInputConnection(&Gradient.bClamp, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFloatSampler, bClamp))
64 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135512"></a>

## FDataflowLinearGradientFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 67 · function

```
void FDataflowLinearGradientFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 67–81

```
69 Если (Out->IsA(&Sampler))
71   Объявляет — TSharedRef<FDataflowLinearGradientFloatSampler> Impl = MakeShared<FDataflowLinearGradientFloatSampler>(Gradient);
72   Записывает в Impl->StartPoint значение GetValue(Context, &Gradient.StartPoint)
73   Записывает в Impl->StartValue значение GetValue(Context, &Gradient.StartValue)
74   Записывает в Impl->EndPoint значение GetValue(Context, &Gradient.EndPoint)
75   Записывает в Impl->EndValue значение GetValue(Context, &Gradient.EndValue)
76   Записывает в Impl->bClamp значение GetValue(Context, &Gradient.bClamp)
78   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
79   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135513"></a>

## FDataflowLinearGradientFromBoxFloatSampler::ComputePoints

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 85 · function

```
void FDataflowLinearGradientFromBoxFloatSampler::ComputePoints(FVector & StartPoint,FVector & EndPoint) const
```

AST · строки 85–103

```
87 Объявляет — const FVector BoxCenter = Box.GetCenter();
88 Объявляет — const FVector BoxHalfExtent = Box.GetExtent();
90 Объявляет — FVector GradientHalfExtent{ 0 };
91 Выбор ветви — switch (Axis)
93   Ветка EAxis::X
93     Записывает в GradientHalfExtent.X значение BoxHalfExtent.X
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EAxis::Y
94     Записывает в GradientHalfExtent.Y значение BoxHalfExtent.Y
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EAxis::Z
95     Записывает в GradientHalfExtent.Z значение BoxHalfExtent.Z
95     Выходит из ближайшего цикла или switch — break;
96   Ветка EAxis::None
96     Выходит из ближайшего цикла или switch — break;
99 Записывает в GradientHalfExtent значение Transform.TransformVector(GradientHalfExtent)
101 Записывает в StartPoint значение Transform.GetTranslation() + BoxCenter - GradientHalfExtent
102 Записывает в EndPoint значение Transform.GetTranslation() + BoxCenter + GradientHalfExtent
```

<a id="sym-135514"></a>

## FDataflowLinearGradientFromBoxFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 105 · function

```
FBox FDataflowLinearGradientFromBoxFloatSampler::GetRenderBounds() const
```

AST · строки 105–113

```
107 Объявляет — FVector Min = Box.Min;
108 Объявляет — FVector Max = Box.Max;
109 Объявляет — FVector Center = 0.5 * (Min + Max);
110 Объявляет — FVector Extent = 0.5 * (Max - Min);
112 Возвращает FBox(Center - 1.2f * Extent, Center + 1.2f * Extent)
```

<a id="sym-135515"></a>

## FDataflowLinearGradientFromBoxFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 115 · function

```
void FDataflowLinearGradientFromBoxFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 115–143

```
117 Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); Idx++)
119   Записывает в OutValues[Idx] значение 0.f
122 Если (Positions.Num() == OutValues.Num())
124   Объявляет — FVector StartPoint, EndPoint;
126   Вызывает ComputePoints(StartPoint, EndPoint)
128   Объявляет — FDataflowLinearGradientFloatSampler RegularGradientSampler;
129   Записывает в RegularGradientSampler.StartPoint значение FVector3f(StartPoint)
130   Записывает в RegularGradientSampler.StartPoint значение FVector3f(StartPoint)
131   Записывает в RegularGradientSampler.StartValue значение 0.f
132   Записывает в RegularGradientSampler.EndPoint значение FVector3f(EndPoint)
133   Записывает в RegularGradientSampler.EndValue значение 1.f
134   Записывает в RegularGradientSampler.bClamp значение bClamp
136   Вызывает RegularGradientSampler.Sample(Positions, OutValues)
138   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); Idx++)
140     Записывает в OutValues[Idx] значение ColorRamp.GetLinearColorValue(OutValues[Idx]).R
```

<a id="sym-135516"></a>

## FDataflowLinearGradientFromBoxFloatSamplerNode::FDataflowLinearGradientFromBoxFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 145 · function

```
FDataflowLinearGradientFromBoxFloatSamplerNode::FDataflowLinearGradientFromBoxFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 145–156

```
146 Инициализирует — : FDataflowNode(InParam, InGuid)
148 Вызывает RegisterInputConnection(&Gradient.Box, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFromBoxFloatSampler, Box))
149 Вызывает RegisterInputConnection(&Gradient.Axis, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFromBoxFloatSampler, Axis))
150 Вызывает RegisterInputConnection(&Gradient.Transform, GET_MEMBER_NAME_CHECKED(FDataflowLinearGradientFromBoxFloatSampler, Transform))
151 Вызывает RegisterOutputConnection(&Sampler)
153 Объявляет — constexpr bool bOnlyRGB = true;
154 Вызывает Gradient.ColorRamp.SetColorAtTime(0.0f, FLinearColor::Black, bOnlyRGB)
155 Вызывает Gradient.ColorRamp.SetColorAtTime(1.0f, FLinearColor::White, bOnlyRGB)
```

<a id="sym-135517"></a>

## FDataflowLinearGradientFromBoxFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 158 · function

```
void FDataflowLinearGradientFromBoxFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 158–171

```
160 Если (Out->IsA(&Sampler))
162   Объявляет — TSharedRef<FDataflowLinearGradientFromBoxFloatSampler> Impl = MakeShared<FDataflowLinearGradientFromBoxFloatSampler>(Gradient);
163   Записывает в Impl->Box значение GetValue(Context, &Gradient.Box)
164   Записывает в Impl->Transform значение GetValue(Context, &Gradient.Transform)
165   Записывает в Impl->ColorRamp значение Gradient.ColorRamp
166   Записывает в Impl->bClamp значение Gradient.bClamp
168   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
169   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135518"></a>

## FDataflowRadialGradientFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 175 · function

```
FBox FDataflowRadialGradientFloatSampler::GetRenderBounds() const
```

AST · строки 175–182

```
178 Объявляет — FVector Extent(Radius);
179 Объявляет — FBox Box(FVector(Center) - Extent, FVector(Center) + Extent);
181 Возвращает Box
```

<a id="sym-135519"></a>

## FDataflowRadialGradientFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 184 · function

```
void FDataflowRadialGradientFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 184–208

```
186 Если (Radius < UE_SMALL_NUMBER)
188   Перебор — for (float& OutValue : OutValues)
190     Записывает в OutValue значение EdgeValue
192   Завершает вызов без значения
195 Объявляет — const float InvRadius = 1.f / Radius;
197 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
198 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
200   Объявляет — const FVector3f GradientVector = Positions[Index] - Center;
201   Объявляет — const float Alpha = GradientVector.Size() * InvRadius;
203   Объявляет — const float Value = FMath::Lerp(CenterValue, EdgeValue, Alpha);
204   Записывает в OutValues[Index] значение (bClamp) ? FMath::Clamp(Value, FMath::Min(CenterValue, EdgeValue), FMath::Max(CenterValue, EdgeValue)) : Value
```

<a id="sym-135520"></a>

## FDataflowRadialGradientFloatSamplerNode::FDataflowRadialGradientFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 210 · function

```
FDataflowRadialGradientFloatSamplerNode::FDataflowRadialGradientFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 210–219

```
211 Инициализирует — : FDataflowNode(InParam, InGuid)
213 Вызывает RegisterInputConnection(&Gradient.Center, GET_MEMBER_NAME_CHECKED(FDataflowRadialGradientFloatSampler, Center))
214 Вызывает RegisterInputConnection(&Gradient.Radius, GET_MEMBER_NAME_CHECKED(FDataflowRadialGradientFloatSampler, Radius))
215 Вызывает RegisterInputConnection(&Gradient.CenterValue, GET_MEMBER_NAME_CHECKED(FDataflowRadialGradientFloatSampler, CenterValue))
216 Вызывает RegisterInputConnection(&Gradient.EdgeValue, GET_MEMBER_NAME_CHECKED(FDataflowRadialGradientFloatSampler, EdgeValue))
217 Вызывает RegisterInputConnection(&Gradient.bClamp, GET_MEMBER_NAME_CHECKED(FDataflowRadialGradientFloatSampler, bClamp))
218 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135521"></a>

## FDataflowRadialGradientFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.cpp, строка 221 · function

```
void FDataflowRadialGradientFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 221–235

```
223 Если (Out->IsA(&Sampler))
225   Объявляет — TSharedRef<FDataflowRadialGradientFloatSampler> Impl = MakeShared<FDataflowRadialGradientFloatSampler>(Gradient);
226   Записывает в Impl->Center значение GetValue(Context, &Gradient.Center, Gradient.Center)
227   Записывает в Impl->Radius значение GetValue(Context, &Gradient.Radius, Gradient.Radius)
228   Записывает в Impl->CenterValue значение GetValue(Context, &Gradient.CenterValue, Gradient.CenterValue)
229   Записывает в Impl->EdgeValue значение GetValue(Context, &Gradient.EdgeValue, Gradient.EdgeValue)
230   Записывает в Impl->bClamp значение GetValue(Context, &Gradient.bClamp, Gradient.bClamp)
232   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
233   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135522"></a>

## FDataflowLinearGradientFloatSampler::~FDataflowLinearGradientFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 18 · prototype

```
FDataflowLinearGradientFloatSampler::~FDataflowLinearGradientFloatSampler()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135523"></a>

## FDataflowLinearGradientFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 19 · prototype

```
void FDataflowLinearGradientFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135510)

<a id="sym-135524"></a>

## FDataflowLinearGradientFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 20 · prototype

```
FBox FDataflowLinearGradientFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135509)

<a id="sym-135525"></a>

## FDataflowLinearGradientFloatSamplerNode::FDataflowLinearGradientFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 54 · prototype

```
FDataflowLinearGradientFloatSamplerNode::FDataflowLinearGradientFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135511)

<a id="sym-135526"></a>

## FDataflowLinearGradientFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 63 · prototype

```
void FDataflowLinearGradientFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135512)

<a id="sym-135527"></a>

## FDataflowLinearGradientFromBoxFloatSampler::~FDataflowLinearGradientFromBoxFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 73 · prototype

```
FDataflowLinearGradientFromBoxFloatSampler::~FDataflowLinearGradientFromBoxFloatSampler()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135528"></a>

## FDataflowLinearGradientFromBoxFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 74 · prototype

```
void FDataflowLinearGradientFromBoxFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135515)

<a id="sym-135529"></a>

## FDataflowLinearGradientFromBoxFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 75 · prototype

```
FBox FDataflowLinearGradientFromBoxFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135514)

<a id="sym-135530"></a>

## FDataflowLinearGradientFromBoxFloatSampler::ComputePoints

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 99 · prototype

```
void FDataflowLinearGradientFromBoxFloatSampler::ComputePoints(FVector & StartPoint,FVector & EndPoint) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135513)

<a id="sym-135531"></a>

## FDataflowLinearGradientFromBoxFloatSamplerNode::FDataflowLinearGradientFromBoxFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 112 · prototype

```
FDataflowLinearGradientFromBoxFloatSamplerNode::FDataflowLinearGradientFromBoxFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135516)

<a id="sym-135532"></a>

## FDataflowLinearGradientFromBoxFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 121 · prototype

```
void FDataflowLinearGradientFromBoxFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135517)

<a id="sym-135533"></a>

## FDataflowRadialGradientFloatSampler::~FDataflowRadialGradientFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 131 · prototype

```
FDataflowRadialGradientFloatSampler::~FDataflowRadialGradientFloatSampler()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135534"></a>

## FDataflowRadialGradientFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 132 · prototype

```
void FDataflowRadialGradientFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135519)

<a id="sym-135535"></a>

## FDataflowRadialGradientFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 133 · prototype

```
FBox FDataflowRadialGradientFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135518)

<a id="sym-135536"></a>

## FDataflowRadialGradientFloatSamplerNode::FDataflowRadialGradientFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 167 · prototype

```
FDataflowRadialGradientFloatSamplerNode::FDataflowRadialGradientFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135520)

<a id="sym-135537"></a>

## FDataflowRadialGradientFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 176 · prototype

```
void FDataflowRadialGradientFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135521)

<a id="sym-135538"></a>

## UE::Dataflow::RegisterGradientSamplerNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowGradientSamplerNode.h, строка 183 · prototype

```
void UE::Dataflow::RegisterGradientSamplerNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135508)

<a id="sym-135539"></a>

## FDataflowLerpFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.cpp, строка 7 · function

```
FBox FDataflowLerpFloatSampler::GetRenderBounds() const
```

AST · строки 7–32

```
9 Объявляет — FBox RenderBounds = FBox(ForceInit);
11 Если (FloatSamplerA.IsValid() || FloatSamplerB.IsValid() || BlendSampler.IsValid())
13   Если (FloatSamplerA.IsValid())
15     Обновляет RenderBounds операцией += с FloatSamplerA->GetRenderBounds()
18   Если (FloatSamplerB.IsValid())
20     Обновляет RenderBounds операцией += с FloatSamplerB->GetRenderBounds()
23   Если (BlendSampler.IsValid())
25     Обновляет RenderBounds операцией += с BlendSampler->GetRenderBounds()
28   Возвращает RenderBounds
31 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135540"></a>

## FDataflowLerpFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.cpp, строка 34 · function

```
void FDataflowLerpFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 34–75

```
36 Если (FloatSamplerA.IsValid() && Positions.Num() == OutValues.Num())
38   Вызывает FloatSamplerA->Sample(Positions, OutValues)
40   Если (FloatSamplerB.IsValid())
42     Объявляет — TArray<float> OutValueFromFloatSamplerB;
43     Вызывает OutValueFromFloatSamplerB.SetNumUninitialized(OutValues.Num())
45     Вызывает FloatSamplerB->Sample(Positions, OutValueFromFloatSamplerB)
47     Если (BlendSampler.IsValid())
49       Объявляет — TArray<float> OutValueFromFloatSampler;
50       Вызывает OutValueFromFloatSampler.SetNumUninitialized(OutValues.Num())
52       Вызывает BlendSampler->Sample(Positions, OutValueFromFloatSampler)
54       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
56         Записывает в OutValues[Idx] значение FMath::Lerp(OutValues[Idx], OutValueFromFloatSamplerB[Idx], OutValueFromFloatSampler[Idx])
59     Иначе
61       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
63         Записывает в OutValues[Idx] значение FMath::Lerp(OutValues[Idx], OutValueFromFloatSamplerB[Idx], Blend)
68 Иначе
70   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
72     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135541"></a>

## FDataflowLerpVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.cpp, строка 77 · function

```
FBox FDataflowLerpVectorSampler::GetRenderBounds() const
```

AST · строки 77–102

```
79 Объявляет — FBox RenderBounds = FBox(ForceInit);
81 Если (VectorSamplerA.IsValid() || VectorSamplerB.IsValid() || BlendSampler.IsValid())
83   Если (VectorSamplerA.IsValid())
85     Обновляет RenderBounds операцией += с VectorSamplerA->GetRenderBounds()
88   Если (VectorSamplerB.IsValid())
90     Обновляет RenderBounds операцией += с VectorSamplerB->GetRenderBounds()
93   Если (BlendSampler.IsValid())
95     Обновляет RenderBounds операцией += с BlendSampler->GetRenderBounds()
98   Возвращает RenderBounds
101 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135542"></a>

## FDataflowLerpVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.cpp, строка 104 · function

```
void FDataflowLerpVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 104–146

```
106 Если (VectorSamplerA.IsValid() && Positions.Num() == OutValues.Num())
108   Вызывает VectorSamplerA->Sample(Positions, OutValues)
110   Если (VectorSamplerB.IsValid())
112     Объявляет — TArray<FVector3f> OutValueFromFloatSamplerB;
113     Вызывает OutValueFromFloatSamplerB.SetNumUninitialized(OutValues.Num())
115     Вызывает VectorSamplerB->Sample(Positions, OutValueFromFloatSamplerB)
117     Если (BlendSampler.IsValid())
119       Объявляет — TArray<float> OutValueFromFloatSampler;
120       Вызывает OutValueFromFloatSampler.SetNumUninitialized(OutValues.Num())
122       Вызывает BlendSampler->Sample(Positions, OutValueFromFloatSampler)
124       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
126         Записывает в OutValues[Idx] значение FMath::Lerp(OutValues[Idx], OutValueFromFloatSamplerB[Idx], OutValueFromFloatSampler[Idx])
130     Иначе
132       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
134         Записывает в OutValues[Idx] значение FMath::Lerp(OutValues[Idx], OutValueFromFloatSamplerB[Idx], Blend)
139 Иначе
141   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
143     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135543"></a>

## FDataflowLerpSamplerNode::FDataflowLerpSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.cpp, строка 148 · function

```
FDataflowLerpSamplerNode::FDataflowLerpSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 148–164

```
149 Инициализирует — : FDataflowNode(InParam, InGuid)
151 Объявляет — static const FName MainTypeGroup("Main");
153 Вызывает RegisterInputConnection(&SamplerA) .SetTypeDependencyGroup(MainTypeGroup)
155 Вызывает RegisterInputConnection(&SamplerB) .SetTypeDependencyGroup(MainTypeGroup)
157 Вызывает RegisterInputConnection(&BlendSampler)
159 Вызывает RegisterInputConnection(&Blend)
161 Вызывает RegisterOutputConnection(&SamplerA) .SetPassthroughInput(&SamplerA) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-135544"></a>

## FDataflowLerpSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.cpp, строка 166 · function

```
void FDataflowLerpSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 166–214

```
168 Если (Out->IsA(&SamplerA))
170   Объявляет — const float InBlend = GetValue(Context, &Blend);
172   Объявляет — const FDataflowFloatSampler* InFloatSamplerA = GetValue(Context, &SamplerA).TryGet <FDataflowFloatSampler>();
173   Объявляет — const FDataflowFloatSampler* InFloatSamplerB = GetValue(Context, &SamplerB).TryGet <FDataflowFloatSampler>();
174   Объявляет — const FDataflowFloatSampler& InBlendSampler = GetValue(Context, &BlendSampler);
176   Если (InFloatSamplerA && InFloatSamplerB)
178     Объявляет — TSharedRef<FDataflowLerpFloatSampler> Impl = MakeShared<FDataflowLerpFloatSampler>();
180     Записывает в Impl->FloatSamplerA значение InFloatSamplerA->GetImpl()
181     Записывает в Impl->FloatSamplerB значение InFloatSamplerB->GetImpl()
182     Записывает в Impl->Blend значение InBlend
184     Записывает в Impl->BlendSampler значение InBlendSampler.GetImpl()
186     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
188     Вызывает SetValue(Context, OutSampler, &SamplerA)
189     Завершает вызов без значения
192   Объявляет — const FDataflowVectorSampler* VectorSamplerA = GetValue(Context, &SamplerA).TryGet<FDataflowVectorSampler>();
193   Объявляет — const FDataflowVectorSampler* VectorSamplerB = GetValue(Context, &SamplerB).TryGet<FDataflowVectorSampler>();
195   Если (VectorSamplerA && VectorSamplerB)
197     Объявляет — TSharedRef<FDataflowLerpVectorSampler> Impl = MakeShared<FDataflowLerpVectorSampler>();
199     Записывает в Impl->VectorSamplerA значение VectorSamplerA->GetImpl()
200     Записывает в Impl->VectorSamplerB значение VectorSamplerB->GetImpl()
201     Записывает в Impl->Blend значение InBlend
203     Записывает в Impl->BlendSampler значение InBlendSampler.GetImpl()
205     Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
207     Вызывает SetValue(Context, OutSampler, &SamplerA)
208     Завершает вызов без значения
211   Вызывает SafeForwardInput(Context, &SamplerA, &SamplerA)
```

<a id="sym-135545"></a>

## FDataflowLerpFloatSampler::~FDataflowLerpFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 15 · prototype

```
FDataflowLerpFloatSampler::~FDataflowLerpFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135546"></a>

## FDataflowLerpFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 16 · prototype

```
void FDataflowLerpFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135540)

<a id="sym-135547"></a>

## FDataflowLerpFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 17 · prototype

```
FBox FDataflowLerpFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135539)

<a id="sym-135548"></a>

## FDataflowLerpVectorSampler::~FDataflowLerpVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 35 · prototype

```
FDataflowLerpVectorSampler::~FDataflowLerpVectorSampler()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135549"></a>

## FDataflowLerpVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 36 · prototype

```
void FDataflowLerpVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135542)

<a id="sym-135550"></a>

## FDataflowLerpVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 37 · prototype

```
FBox FDataflowLerpVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135541)

<a id="sym-135551"></a>

## FDataflowLerpSamplerNode::FDataflowLerpSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 64 · prototype

```
FDataflowLerpSamplerNode::FDataflowLerpSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135543)

<a id="sym-135552"></a>

## FDataflowLerpSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowLerpSamplerNode.h, строка 83 · prototype

```
void FDataflowLerpSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135544)

<a id="sym-135553"></a>

## FDataflowMaxFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.cpp, строка 10 · function

```
FBox FDataflowMaxFloatSampler::GetRenderBounds() const
```

AST · строки 10–34

```
12 Объявляет — FBox RenderBounds = FBox(ForceInit);
14 Объявляет — int32 NumAddedRenderBounds = 0;
16 Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
18   Если (Sampler.IsValid())
20     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
23   Операция — NumAddedRenderBounds++
26 Если (NumAddedRenderBounds)
28   Возвращает RenderBounds
30 Иначе
32   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135554"></a>

## FDataflowMaxFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.cpp, строка 36 · function

```
void FDataflowMaxFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 36–57

```
38 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
40   Записывает в OutValues[Index] значение -FLT_MAX
43 Если (Positions.Num() == OutValues.Num())
45   Объявляет — TArray<float> OneSamplerValues;
47   Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
49     Вызывает OneSamplerValues.Init(0, OutValues.Num())
50     Вызывает Sampler->Sample(Positions, OneSamplerValues)
51     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
53       Записывает в OutValues[Index] значение FMath::Max(OutValues[Index], OneSamplerValues[Index])
```

<a id="sym-135555"></a>

## FDataflowMaxVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.cpp, строка 59 · function

```
FBox FDataflowMaxVectorSampler::GetRenderBounds() const
```

AST · строки 59–83

```
61 Объявляет — FBox RenderBounds = FBox(ForceInit);
63 Объявляет — int32 NumAddedRenderBounds = 0;
65 Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
67   Если (Sampler.IsValid())
69     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
72   Операция — NumAddedRenderBounds++
75 Если (NumAddedRenderBounds)
77   Возвращает RenderBounds
79 Иначе
81   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135556"></a>

## FDataflowMaxVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.cpp, строка 85 · function

```
void FDataflowMaxVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 85–108

```
87 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
89   Записывает в OutValues[Index] значение FVector3f(-FLT_MAX)
92 Если (Positions.Num() == OutValues.Num())
94   Объявляет — TArray<FVector3f> OneSamplerValues;
96   Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
98     Вызывает OneSamplerValues.Init(FVector3f::ZeroVector, OutValues.Num())
99     Вызывает Sampler->Sample(Positions, OneSamplerValues)
100     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
102       Записывает в OutValues[Index].X значение FMath::Max(OutValues[Index].X, OneSamplerValues[Index].X)
103       Записывает в OutValues[Index].Y значение FMath::Max(OutValues[Index].Y, OneSamplerValues[Index].Y)
104       Записывает в OutValues[Index].Z значение FMath::Max(OutValues[Index].Z, OneSamplerValues[Index].Z)
```

<a id="sym-135557"></a>

## FDataflowMaxSamplerNode::FDataflowMaxSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.cpp, строка 112 · function

```
FDataflowMaxSamplerNode::FDataflowMaxSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 112–116

```
113 Инициализирует — : FDataflowMultiInputSamplerNodeBase(InParam, InGuid)
115 Вызывает RegisterInitialConnections()
```

<a id="sym-135558"></a>

## FDataflowMaxSamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.cpp, строка 118 · function

```
void FDataflowMaxSamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

AST · строки 118–159

```
121 Объявляет — const int32 NumSamplers = GetNumSamplerInputs();
122 Если (NumSamplers == 0)
124   Завершает вызов без значения
127 Объявляет — const FDataflowSamplerTypes::FStorageType& FirstSampler = GetSamplerInput(Context, 0);
128 Если (FirstSampler.TryGet<FDataflowFloatSampler>())
130   Объявляет — TSharedPtr<FDataflowMaxFloatSampler> OutImpl = MakeShared<FDataflowMaxFloatSampler>();
131   Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
133     Если (const FDataflowFloatSampler* FloatSampler = GetSamplerInput(Context, Index).TryGet<FDataflowFloatSampler>())
135       Если (TSharedPtr<const FDataflowFloatSamplerBase> SamplerImpl = FloatSampler->GetImpl())
137         Вызывает OutImpl->Samplers.Add(SamplerImpl)
141   Записывает в OutSampler значение FDataflowFloatSampler(OutImpl)
143 Иначе
143   Если (FirstSampler.TryGet<FDataflowVectorSampler>())
145     Объявляет — TSharedPtr<FDataflowMaxVectorSampler> OutImpl = MakeShared<FDataflowMaxVectorSampler>();
146     Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
148       Если (const FDataflowVectorSampler* VectorSampler = GetSamplerInput(Context, Index).TryGet<FDataflowVectorSampler>())
150         Если (TSharedPtr<const FDataflowVectorSamplerBase> SamplerImpl = VectorSampler->GetImpl())
152           Вызывает OutImpl->Samplers.Add(SamplerImpl)
156     Записывает в OutSampler значение FDataflowVectorSampler(OutImpl)
```

<a id="sym-135559"></a>

## FDataflowMaxFloatSampler::~FDataflowMaxFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 14 · prototype

```
FDataflowMaxFloatSampler::~FDataflowMaxFloatSampler()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135560"></a>

## FDataflowMaxFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 15 · prototype

```
void FDataflowMaxFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135554)

<a id="sym-135561"></a>

## FDataflowMaxFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 16 · prototype

```
FBox FDataflowMaxFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135553)

<a id="sym-135562"></a>

## FDataflowMaxVectorSampler::~FDataflowMaxVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 27 · prototype

```
FDataflowMaxVectorSampler::~FDataflowMaxVectorSampler()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135563"></a>

## FDataflowMaxVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 28 · prototype

```
void FDataflowMaxVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135556)

<a id="sym-135564"></a>

## FDataflowMaxVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 29 · prototype

```
FBox FDataflowMaxVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135555)

<a id="sym-135565"></a>

## FDataflowMaxSamplerNode::FDataflowMaxSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 47 · prototype

```
FDataflowMaxSamplerNode::FDataflowMaxSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135557)

<a id="sym-135566"></a>

## FDataflowMaxSamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMaxSamplerNode.h, строка 48 · prototype

```
void FDataflowMaxSamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135558)

<a id="sym-135567"></a>

## FDataflowMeshFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 17 · function

```
FBox FDataflowMeshFloatSampler::GetRenderBounds() const
```

AST · строки 17–35

```
19 Если (Mesh)
21   Если (const UE::Geometry::FDynamicMesh3* InDynMeshPtr = Mesh->GetDynamicMesh())
23     Объявляет — UE::Geometry::FAxisAlignedBox3d AABox = InDynMeshPtr->GetBounds(true);
25     Объявляет — FVector Min = AABox.Min;
26     Объявляет — FVector Max = AABox.Max;
27     Объявляет — FVector Center = 0.5 * (Min + Max);
28     Объявляет — FVector Extent = 0.5 * (Max - Min);
30     Возвращает FBox(Center - 1.2f * Extent, Center + 1.2f * Extent)
34 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135568"></a>

## FDataflowMeshFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 37 · function

```
void FDataflowMeshFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 37–97

```
39 Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
41   Записывает в OutValues[Idx] значение 0.f
44 Если (Mesh)
46   Если (const UE::Geometry::FDynamicMesh3* InDynMeshPtr = Mesh->GetDynamicMesh())
48     Объявляет — UE::Geometry::FDynamicMeshAABBTree3 AABBTree(InDynMeshPtr);
50     Если (Positions.Num() == OutValues.Num())
52       Если (OutputType == EDataflowMeshFloatSamplerOutputType::ClosestPointDistance)
54         Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
56           Объявляет — FVector NearestPoint = AABBTree.FindNearestPoint(FVector(Positions[Idx]));
58           Объявляет — double SquaredDist;
59           Объявляет — const int32 NearestTriangleID = AABBTree.FindNearestTriangle(FVector(Positions[Idx]), SquaredDist);
60           Если (InDynMeshPtr->IsTriangle(NearestTriangleID))
62             Объявляет — FVector NearestTriangleNormal = InDynMeshPtr->GetTriNormal(NearestTriangleID);
64             Объявляет — FVector ToNearestPointVector = NearestPoint - FVector(Positions[Idx]);
65             Объявляет — float DistanceToNearestPoint = (NearestPoint - FVector(Positions[Idx])).Length();
67             Если (ToNearestPointVector.Dot(NearestTriangleNormal) > 0.0)
69               Записывает в OutValues[Idx] значение -1.f * DistanceToNearestPoint
71             Иначе
73               Записывает в OutValues[Idx] значение DistanceToNearestPoint
78       Иначе
78         Если (OutputType == EDataflowMeshFloatSamplerOutputType::ClosestTriangleID)
80           Объявляет — double SquaredDist;
82           Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
84             Объявляет — const int32 NearestTriangleID = AABBTree.FindNearestTriangle(FVector(Positions[Idx]), SquaredDist);
86             Если (InDynMeshPtr->IsTriangle(NearestTriangleID))
88               Записывает в OutValues[Idx] значение float(NearestTriangleID)
93       Завершает вызов без значения
```

<a id="sym-135569"></a>

## FDataflowMeshFloatSamplerNode::FDataflowMeshFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 99 · function

```
FDataflowMeshFloatSamplerNode::FDataflowMeshFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 99–104

```
100 Инициализирует — : FDataflowNode(InParam, InGuid)
102 Вызывает RegisterInputConnection(&MeshSampler.Mesh, GET_MEMBER_NAME_CHECKED(FDataflowMeshFloatSampler, Mesh))
103 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135570"></a>

## FDataflowMeshFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 106 · function

```
void FDataflowMeshFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 106–119

```
108 Если (Out->IsA(&Sampler))
110   Объявляет — TSharedRef<FDataflowMeshFloatSampler> Impl = MakeShared<FDataflowMeshFloatSampler>();
112   Записывает в Impl->Mesh значение GetValue(Context, &MeshSampler.Mesh)
113   Записывает в Impl->OutputType значение MeshSampler.OutputType
115   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
117   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135571"></a>

## FDataflowMeshVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 123 · function

```
FBox FDataflowMeshVectorSampler::GetRenderBounds() const
```

AST · строки 123–141

```
125 Если (Mesh)
127   Если (const UE::Geometry::FDynamicMesh3* InDynMeshPtr = Mesh->GetDynamicMesh())
129     Объявляет — UE::Geometry::FAxisAlignedBox3d AABox = InDynMeshPtr->GetBounds(true);
131     Объявляет — FVector Min = AABox.Min;
132     Объявляет — FVector Max = AABox.Max;
133     Объявляет — FVector Center = 0.5 * (Min + Max);
134     Объявляет — FVector Extent = 0.5 * (Max - Min);
136     Возвращает FBox(Center - 1.2f * Extent, Center + 1.2f * Extent)
140 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135572"></a>

## FDataflowMeshVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 143 · function

```
void FDataflowMeshVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 143–240

```
145 Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
147   Записывает в OutValues[Idx] значение FVector3f::ZeroVector
150 Если (Mesh)
152   Если (const UE::Geometry::FDynamicMesh3* InDynMeshPtr = Mesh->GetDynamicMesh())
154     Объявляет — UE::Geometry::FDynamicMeshAABBTree3 AABBTree(InDynMeshPtr);
156     Если (Positions.Num() == OutValues.Num())
158       Если (OutputType == EDataflowMeshVectorSamplerOutputType::VectorToClosestPoint)
160         Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
162           Объявляет — FVector NearestPoint = AABBTree.FindNearestPoint(FVector(Positions[Idx]));
164           Объявляет — FVector ToNearestPointVector = NearestPoint - FVector(Positions[Idx]);
166           Записывает в OutValues[Idx] значение FVector3f(ToNearestPointVector)
169         Завершает вызов без значения
171       Иначе
171         Если (OutputType == EDataflowMeshVectorSamplerOutputType::ClosestPoint)
173           Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
175             Объявляет — FVector NearestPoint = AABBTree.FindNearestPoint(FVector(Positions[Idx]));
177             Записывает в OutValues[Idx] значение FVector3f(NearestPoint)
180           Завершает вызов без значения
182         Иначе
182           Если (OutputType == EDataflowMeshVectorSamplerOutputType::ClosestTriangleNormal)
184             Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
186               Объявляет — double SquaredDist;
187               Объявляет — const int32 NearestTriangleID = AABBTree.FindNearestTriangle(FVector(Positions[Idx]), SquaredDist);
189               Если (InDynMeshPtr->IsTriangle(NearestTriangleID))
191                 Объявляет — FVector NearestTriangleNormal = InDynMeshPtr->GetTriNormal(NearestTriangleID);
193                 Записывает в OutValues[Idx] значение FVector3f(NearestTriangleNormal)
197             Завершает вызов без значения
199           Иначе
199             Если (OutputType == EDataflowMeshVectorSamplerOutputType::UV)
201               Объявляет — TArray<FVector2f> UVs;
202               Если (UE::Dataflow::Mesh::GetMeshUVs(InDynMeshPtr, UVs, UVLayer))
205                 Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
207                   Объявляет — FVector NearestPoint = AABBTree.FindNearestPoint(FVector(Positions[Idx]));
209                   Объявляет — double SquaredDist;
210                   Объявляет — const int32 NearestTriangleID = AABBTree.FindNearestTriangle(FVector(Positions[Idx]), SquaredDist);
212                   Если (InDynMeshPtr->IsTriangle(NearestTriangleID))
214                     Объявляет — const UE::Geometry::FIndex3i Tri = InDynMeshPtr->GetTriangle(NearestTriangleID);
216                     Объявляет — FVector VertexA = InDynMeshPtr->GetVertex(Tri.A);
217                     Объявляет — FVector VertexB = InDynMeshPtr->GetVertex(Tri.B);
218                     Объявляет — FVector VertexC = InDynMeshPtr->GetVertex(Tri.C);
219                     Объявляет — FVector P = NearestPoint;
221                     Объявляет — FVector2f UV = UE::Dataflow::Mesh::InterpolateAttribute<FVector2f>(VertexA, VertexB, VertexC, NearestPoint, UVs[Tri.A], UVs[Tri.B], UVs[Tri.C], FVector2f::ZeroVector);
230                     Записывает в OutValues[Idx] значение FVector3f(UV.X, UV.Y, 0.0)
234                 Завершает вызов без значения
```

<a id="sym-135573"></a>

## FDataflowMeshVectorSamplerNode::FDataflowMeshVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 242 · function

```
FDataflowMeshVectorSamplerNode::FDataflowMeshVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 242–247

```
243 Инициализирует — : FDataflowNode(InParam, InGuid)
245 Вызывает RegisterInputConnection(&MeshSampler.Mesh, GET_MEMBER_NAME_CHECKED(FDataflowMeshVectorSampler, Mesh))
246 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135574"></a>

## FDataflowMeshVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.cpp, строка 249 · function

```
void FDataflowMeshVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 249–263

```
251 Если (Out->IsA(&Sampler))
253   Объявляет — TSharedRef<FDataflowMeshVectorSampler> Impl = MakeShared<FDataflowMeshVectorSampler>();
255   Записывает в Impl->Mesh значение GetValue(Context, &MeshSampler.Mesh)
256   Записывает в Impl->OutputType значение MeshSampler.OutputType
257   Записывает в Impl->UVLayer значение MeshSampler.UVLayer
259   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
261   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135575"></a>

## FDataflowMeshFloatSampler::~FDataflowMeshFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 23 · prototype

```
FDataflowMeshFloatSampler::~FDataflowMeshFloatSampler()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135576"></a>

## FDataflowMeshFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 24 · prototype

```
void FDataflowMeshFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135568)

<a id="sym-135577"></a>

## FDataflowMeshFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 25 · prototype

```
FBox FDataflowMeshFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135567)

<a id="sym-135578"></a>

## FDataflowMeshFloatSamplerNode::FDataflowMeshFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 50 · prototype

```
FDataflowMeshFloatSamplerNode::FDataflowMeshFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135569)

<a id="sym-135579"></a>

## FDataflowMeshFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 59 · prototype

```
void FDataflowMeshFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135570)

<a id="sym-135580"></a>

## FDataflowMeshVectorSampler::~FDataflowMeshVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 78 · prototype

```
FDataflowMeshVectorSampler::~FDataflowMeshVectorSampler()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135581"></a>

## FDataflowMeshVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 79 · prototype

```
void FDataflowMeshVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135572)

<a id="sym-135582"></a>

## FDataflowMeshVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 80 · prototype

```
FBox FDataflowMeshVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135571)

<a id="sym-135583"></a>

## FDataflowMeshVectorSamplerNode::FDataflowMeshVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 110 · prototype

```
FDataflowMeshVectorSamplerNode::FDataflowMeshVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135573)

<a id="sym-135584"></a>

## FDataflowMeshVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMeshSamplerNode.h, строка 119 · prototype

```
void FDataflowMeshVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135574)

<a id="sym-135585"></a>

## FDataflowMinFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.cpp, строка 10 · function

```
FBox FDataflowMinFloatSampler::GetRenderBounds() const
```

AST · строки 10–34

```
12 Объявляет — FBox RenderBounds = FBox(ForceInit);
14 Объявляет — int32 NumAddedRenderBounds = 0;
16 Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
18   Если (Sampler.IsValid())
20     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
23   Операция — NumAddedRenderBounds++
26 Если (NumAddedRenderBounds)
28   Возвращает RenderBounds
30 Иначе
32   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135586"></a>

## FDataflowMinFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.cpp, строка 36 · function

```
void FDataflowMinFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 36–57

```
38 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
40   Записывает в OutValues[Index] значение FLT_MAX
43 Если (Positions.Num() == OutValues.Num())
45   Объявляет — TArray<float> OneSamplerValues;
47   Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
49     Вызывает OneSamplerValues.Init(0, OutValues.Num())
50     Вызывает Sampler->Sample(Positions, OneSamplerValues)
51     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
53       Записывает в OutValues[Index] значение FMath::Min(OutValues[Index], OneSamplerValues[Index])
```

<a id="sym-135587"></a>

## FDataflowMinVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.cpp, строка 59 · function

```
FBox FDataflowMinVectorSampler::GetRenderBounds() const
```

AST · строки 59–83

```
61 Объявляет — FBox RenderBounds = FBox(ForceInit);
63 Объявляет — int32 NumAddedRenderBounds = 0;
65 Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
67   Если (Sampler.IsValid())
69     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
72   Операция — NumAddedRenderBounds++
75 Если (NumAddedRenderBounds)
77   Возвращает RenderBounds
79 Иначе
81   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135588"></a>

## FDataflowMinVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.cpp, строка 85 · function

```
void FDataflowMinVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 85–108

```
87 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
89   Записывает в OutValues[Index] значение FVector3f(FLT_MAX)
92 Если (Positions.Num() == OutValues.Num())
94   Объявляет — TArray<FVector3f> OneSamplerValues;
96   Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
98     Вызывает OneSamplerValues.Init(FVector3f::ZeroVector, OutValues.Num())
99     Вызывает Sampler->Sample(Positions, OneSamplerValues)
100     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
102       Записывает в OutValues[Index].X значение FMath::Min(OutValues[Index].X, OneSamplerValues[Index].X)
103       Записывает в OutValues[Index].Y значение FMath::Min(OutValues[Index].Y, OneSamplerValues[Index].Y)
104       Записывает в OutValues[Index].Z значение FMath::Min(OutValues[Index].Z, OneSamplerValues[Index].Z)
```

<a id="sym-135589"></a>

## FDataflowMinSamplerNode::FDataflowMinSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.cpp, строка 112 · function

```
FDataflowMinSamplerNode::FDataflowMinSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 112–116

```
113 Инициализирует — : FDataflowMultiInputSamplerNodeBase(InParam, InGuid)
115 Вызывает RegisterInitialConnections()
```

<a id="sym-135590"></a>

## FDataflowMinSamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.cpp, строка 118 · function

```
void FDataflowMinSamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

AST · строки 118–159

```
121 Объявляет — const int32 NumSamplers = GetNumSamplerInputs();
122 Если (NumSamplers == 0)
124   Завершает вызов без значения
127 Объявляет — const FDataflowSamplerTypes::FStorageType& FirstSampler = GetSamplerInput(Context, 0);
128 Если (FirstSampler.TryGet<FDataflowFloatSampler>())
130   Объявляет — TSharedPtr<FDataflowMinFloatSampler> OutImpl = MakeShared<FDataflowMinFloatSampler>();
131   Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
133     Если (const FDataflowFloatSampler* FloatSampler = GetSamplerInput(Context, Index).TryGet<FDataflowFloatSampler>())
135       Если (TSharedPtr<const FDataflowFloatSamplerBase> SamplerImpl = FloatSampler->GetImpl())
137         Вызывает OutImpl->Samplers.Add(SamplerImpl)
141   Записывает в OutSampler значение FDataflowFloatSampler(OutImpl)
143 Иначе
143   Если (FirstSampler.TryGet<FDataflowVectorSampler>())
145     Объявляет — TSharedPtr<FDataflowMinVectorSampler> OutImpl = MakeShared<FDataflowMinVectorSampler>();
146     Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
148       Если (const FDataflowVectorSampler* VectorSampler = GetSamplerInput(Context, Index).TryGet<FDataflowVectorSampler>())
150         Если (TSharedPtr<const FDataflowVectorSamplerBase> SamplerImpl = VectorSampler->GetImpl())
152           Вызывает OutImpl->Samplers.Add(SamplerImpl)
156     Записывает в OutSampler значение FDataflowVectorSampler(OutImpl)
```

<a id="sym-135591"></a>

## FDataflowMinFloatSampler::~FDataflowMinFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 14 · prototype

```
FDataflowMinFloatSampler::~FDataflowMinFloatSampler()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135592"></a>

## FDataflowMinFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 15 · prototype

```
void FDataflowMinFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135586)

<a id="sym-135593"></a>

## FDataflowMinFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 16 · prototype

```
FBox FDataflowMinFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135585)

<a id="sym-135594"></a>

## FDataflowMinVectorSampler::~FDataflowMinVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 27 · prototype

```
FDataflowMinVectorSampler::~FDataflowMinVectorSampler()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135595"></a>

## FDataflowMinVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 28 · prototype

```
void FDataflowMinVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135588)

<a id="sym-135596"></a>

## FDataflowMinVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 29 · prototype

```
FBox FDataflowMinVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135587)

<a id="sym-135597"></a>

## FDataflowMinSamplerNode::FDataflowMinSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 47 · prototype

```
FDataflowMinSamplerNode::FDataflowMinSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135589)

<a id="sym-135598"></a>

## FDataflowMinSamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMinSamplerNode.h, строка 48 · prototype

```
void FDataflowMinSamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135590)

<a id="sym-135599"></a>

## FDataflowModuloFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 7 · function

```
FBox FDataflowModuloFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (FloatSampler.IsValid())
11   Возвращает FloatSampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135600"></a>

## FDataflowModuloFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 17 · function

```
void FDataflowModuloFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–34

```
19 Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
21   Записывает в OutValues[Idx] значение 0.f
24 Если (FloatSampler.IsValid() && Positions.Num() == OutValues.Num() && Base != 0.0)
27   Вызывает FloatSampler->Sample(Positions, OutValues)
29   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
31     Записывает в OutValues[Idx] значение FMath::Fmod((OutValues[Idx] - Offset), Base)
```

<a id="sym-135601"></a>

## FDataflowModuloFloatSamplerNode::FDataflowModuloFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 36 · function

```
FDataflowModuloFloatSamplerNode::FDataflowModuloFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 36–44

```
37 Инициализирует — : FDataflowNode(InParam, InGuid)
39 Вызывает RegisterInputConnection(&Sampler)
40 Вызывает RegisterInputConnection(&ModuloSampler.Base, GET_MEMBER_NAME_CHECKED(FDataflowModuloFloatSampler, Base))
41 Вызывает RegisterInputConnection(&ModuloSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowModuloFloatSampler, Offset))
43 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135602"></a>

## FDataflowModuloFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 46 · function

```
void FDataflowModuloFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 46–62

```
48 Если (Out->IsA(&Sampler))
50   Объявляет — const FDataflowFloatSampler& InFloatSampler = GetValue(Context, &Sampler);
52   Объявляет — TSharedRef<FDataflowModuloFloatSampler> Impl = MakeShared<FDataflowModuloFloatSampler>();
54   Записывает в Impl->Base значение GetValue(Context, &ModuloSampler.Base)
55   Записывает в Impl->Offset значение GetValue(Context, &ModuloSampler.Offset)
56   Записывает в Impl->FloatSampler значение InFloatSampler.GetImpl()
59   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
60   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135603"></a>

## FDataflowModuloVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 64 · function

```
FBox FDataflowModuloVectorSampler::GetRenderBounds() const
```

AST · строки 64–72

```
66 Если (VectorSampler.IsValid())
68   Возвращает VectorSampler->GetRenderBounds()
71 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135604"></a>

## FDataflowModuloVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 74 · function

```
void FDataflowModuloVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 74–95

```
76 Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
78   Записывает в OutValues[Idx] значение FVector3f::ZeroVector
81 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num() && Base.X != 0.0 && Base.Y != 0.0 && Base.Z != 0.0)
84   Вызывает VectorSampler->Sample(Positions, OutValues)
86   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
88     Объявляет — FVector SampledValueWithOffset = FVector(OutValues[Idx]) - Offset;
90     Записывает в OutValues[Idx] значение FVector3f(FMath::Modulo(SampledValueWithOffset.X, Base.X), FMath::Modulo(SampledValueWithOffset.Y, Base.Y), FMath::Modulo(SampledValueWithOffset.Z, Base.Z))
```

<a id="sym-135605"></a>

## FDataflowModuloVectorSamplerNode::FDataflowModuloVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 97 · function

```
FDataflowModuloVectorSamplerNode::FDataflowModuloVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 97–105

```
98 Инициализирует — : FDataflowNode(InParam, InGuid)
100 Вызывает RegisterInputConnection(&Sampler)
101 Вызывает RegisterInputConnection(&ModuloSampler.Base, GET_MEMBER_NAME_CHECKED(FDataflowModuloVectorSampler, Base))
102 Вызывает RegisterInputConnection(&ModuloSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowModuloVectorSampler, Offset))
104 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135606"></a>

## FDataflowModuloVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.cpp, строка 107 · function

```
void FDataflowModuloVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 107–122

```
109 Если (Out->IsA(&Sampler))
111   Объявляет — const FDataflowVectorSampler& InVectorSampler = GetValue(Context, &Sampler);
113   Объявляет — TSharedRef<FDataflowModuloVectorSampler> Impl = MakeShared<FDataflowModuloVectorSampler>();
115   Записывает в Impl->Base значение GetValue(Context, &ModuloSampler.Base)
116   Записывает в Impl->Offset значение GetValue(Context, &ModuloSampler.Offset)
117   Записывает в Impl->VectorSampler значение InVectorSampler.GetImpl()
119   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
120   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135607"></a>

## FDataflowModuloFloatSampler::~FDataflowModuloFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 15 · prototype

```
FDataflowModuloFloatSampler::~FDataflowModuloFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135608"></a>

## FDataflowModuloFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 16 · prototype

```
void FDataflowModuloFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135600)

<a id="sym-135609"></a>

## FDataflowModuloFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 17 · prototype

```
FBox FDataflowModuloFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135599)

<a id="sym-135610"></a>

## FDataflowModuloFloatSamplerNode::FDataflowModuloFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 45 · prototype

```
FDataflowModuloFloatSamplerNode::FDataflowModuloFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135601)

<a id="sym-135611"></a>

## FDataflowModuloFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 54 · prototype

```
void FDataflowModuloFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135602)

<a id="sym-135612"></a>

## FDataflowModuloVectorSampler::~FDataflowModuloVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 62 · prototype

```
FDataflowModuloVectorSampler::~FDataflowModuloVectorSampler()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135613"></a>

## FDataflowModuloVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 63 · prototype

```
void FDataflowModuloVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135604)

<a id="sym-135614"></a>

## FDataflowModuloVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 64 · prototype

```
FBox FDataflowModuloVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135603)

<a id="sym-135615"></a>

## FDataflowModuloVectorSamplerNode::FDataflowModuloVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 92 · prototype

```
FDataflowModuloVectorSamplerNode::FDataflowModuloVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135605)

<a id="sym-135616"></a>

## FDataflowModuloVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowModuloSamplerNode.h, строка 101 · prototype

```
void FDataflowModuloVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135606)

<a id="sym-135617"></a>

## FDataflowMultiplyFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.cpp, строка 10 · function

```
FBox FDataflowMultiplyFloatSampler::GetRenderBounds() const
```

AST · строки 10–34

```
12 Объявляет — FBox RenderBounds = FBox(ForceInit);
14 Объявляет — int32 NumAddedRenderBounds = 0;
16 Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
18   Если (Sampler.IsValid())
20     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
23   Операция — NumAddedRenderBounds++
26 Если (NumAddedRenderBounds)
28   Возвращает RenderBounds
30 Иначе
32   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135618"></a>

## FDataflowMultiplyFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.cpp, строка 36 · function

```
void FDataflowMultiplyFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 36–57

```
38 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
40   Записывает в OutValues[Index] значение 1.f
43 Если (Positions.Num() == OutValues.Num())
45   Объявляет — TArray<float> OneSamplerValues;
47   Перебор — for (const TSharedPtr<const FDataflowFloatSamplerBase>& Sampler : Samplers)
49     Вызывает OneSamplerValues.Init(0, OutValues.Num())
50     Вызывает Sampler->Sample(Positions, OneSamplerValues)
51     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
53       Обновляет OutValues[Index] операцией *= с OneSamplerValues[Index]
```

<a id="sym-135619"></a>

## FDataflowMultiplyVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.cpp, строка 59 · function

```
FBox FDataflowMultiplyVectorSampler::GetRenderBounds() const
```

AST · строки 59–83

```
61 Объявляет — FBox RenderBounds = FBox(ForceInit);
63 Объявляет — int32 NumAddedRenderBounds = 0;
65 Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
67   Если (Sampler.IsValid())
69     Обновляет RenderBounds операцией += с Sampler->GetRenderBounds()
72   Операция — NumAddedRenderBounds++
75 Если (NumAddedRenderBounds)
77   Возвращает RenderBounds
79 Иначе
81   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135620"></a>

## FDataflowMultiplyVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.cpp, строка 85 · function

```
void FDataflowMultiplyVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 85–108

```
87 Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
89   Записывает в OutValues[Index] значение FVector3f::OneVector
92 Если (Positions.Num() == OutValues.Num())
94   Объявляет — TArray<FVector3f> OneSamplerValues;
96   Перебор — for (const TSharedPtr<const FDataflowVectorSamplerBase>& Sampler : Samplers)
98     Вызывает OneSamplerValues.Init(FVector3f::ZeroVector, OutValues.Num())
99     Вызывает Sampler->Sample(Positions, OneSamplerValues)
100     Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
102       Обновляет OutValues[Index].X операцией *= с OneSamplerValues[Index].X
103       Обновляет OutValues[Index].Y операцией *= с OneSamplerValues[Index].Y
104       Обновляет OutValues[Index].Z операцией *= с OneSamplerValues[Index].Z
```

<a id="sym-135621"></a>

## FDataflowMultiplySamplerNode::FDataflowMultiplySamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.cpp, строка 112 · function

```
FDataflowMultiplySamplerNode::FDataflowMultiplySamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 112–116

```
113 Инициализирует — : FDataflowMultiInputSamplerNodeBase(InParam, InGuid)
115 Вызывает RegisterInitialConnections()
```

<a id="sym-135622"></a>

## FDataflowMultiplySamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.cpp, строка 118 · function

```
void FDataflowMultiplySamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

AST · строки 118–159

```
121 Объявляет — const int32 NumSamplers = GetNumSamplerInputs();
122 Если (NumSamplers == 0)
124   Завершает вызов без значения
127 Объявляет — const FDataflowSamplerTypes::FStorageType& FirstSampler = GetSamplerInput(Context, 0);
128 Если (FirstSampler.TryGet<FDataflowFloatSampler>())
130   Объявляет — TSharedPtr<FDataflowMultiplyFloatSampler> OutImpl = MakeShared<FDataflowMultiplyFloatSampler>();
131   Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
133     Если (const FDataflowFloatSampler* FloatSampler = GetSamplerInput(Context, Index).TryGet<FDataflowFloatSampler>())
135       Если (TSharedPtr<const FDataflowFloatSamplerBase> SamplerImpl = FloatSampler->GetImpl())
137         Вызывает OutImpl->Samplers.Add(SamplerImpl)
141   Записывает в OutSampler значение FDataflowFloatSampler(OutImpl)
143 Иначе
143   Если (FirstSampler.TryGet<FDataflowVectorSampler>())
145     Объявляет — TSharedPtr<FDataflowMultiplyVectorSampler> OutImpl = MakeShared<FDataflowMultiplyVectorSampler>();
146     Цикл — for (int32 Index = 0; Index < NumSamplers; ++Index)
148       Если (const FDataflowVectorSampler* VectorSampler = GetSamplerInput(Context, Index).TryGet<FDataflowVectorSampler>())
150         Если (TSharedPtr<const FDataflowVectorSamplerBase> SamplerImpl = VectorSampler->GetImpl())
152           Вызывает OutImpl->Samplers.Add(SamplerImpl)
156     Записывает в OutSampler значение FDataflowVectorSampler(OutImpl)
```

<a id="sym-135623"></a>

## FDataflowMultiplyFloatSampler::~FDataflowMultiplyFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 13 · prototype

```
FDataflowMultiplyFloatSampler::~FDataflowMultiplyFloatSampler()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135624"></a>

## FDataflowMultiplyFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 14 · prototype

```
void FDataflowMultiplyFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135618)

<a id="sym-135625"></a>

## FDataflowMultiplyFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 15 · prototype

```
FBox FDataflowMultiplyFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135617)

<a id="sym-135626"></a>

## FDataflowMultiplyVectorSampler::~FDataflowMultiplyVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 26 · prototype

```
FDataflowMultiplyVectorSampler::~FDataflowMultiplyVectorSampler()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135627"></a>

## FDataflowMultiplyVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 27 · prototype

```
void FDataflowMultiplyVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135620)

<a id="sym-135628"></a>

## FDataflowMultiplyVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 28 · prototype

```
FBox FDataflowMultiplyVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135619)

<a id="sym-135629"></a>

## FDataflowMultiplySamplerNode::FDataflowMultiplySamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 46 · prototype

```
FDataflowMultiplySamplerNode::FDataflowMultiplySamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135621)

<a id="sym-135630"></a>

## FDataflowMultiplySamplerNode::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowMultiplySamplerNode.h, строка 47 · prototype

```
void FDataflowMultiplySamplerNode::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135622)

<a id="sym-135631"></a>

## FDataflowNegateFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.cpp, строка 7 · function

```
FBox FDataflowNegateFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135632"></a>

## FDataflowNegateFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.cpp, строка 17 · function

```
void FDataflowNegateFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение -1.f * OutValueFromInputSampler[Idx]
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135633"></a>

## FDataflowNegateVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.cpp, строка 40 · function

```
FBox FDataflowNegateVectorSampler::GetRenderBounds() const
```

AST · строки 40–48

```
42 Если (Sampler.IsValid())
44   Возвращает Sampler->GetRenderBounds()
47 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135634"></a>

## FDataflowNegateVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.cpp, строка 50 · function

```
void FDataflowNegateVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 50–71

```
52 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
54   Объявляет — TArray<FVector3f> OutValueFromInputSampler;
55   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
57   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
59   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
61     Записывает в OutValues[Idx] значение FVector3f(-1.f * OutValueFromInputSampler[Idx])
64 Иначе
66   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
68     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135635"></a>

## FDataflowNegateSamplerNode::FDataflowNegateSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.cpp, строка 73 · function

```
FDataflowNegateSamplerNode::FDataflowNegateSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 73–83

```
74 Инициализирует — : FDataflowNode(InParam, InGuid)
76 Объявляет — static const FName MainTypeGroup("Main");
78 Вызывает RegisterInputConnection(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
80 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-135636"></a>

## FDataflowNegateSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.cpp, строка 85 · function

```
void FDataflowNegateSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 85–117

```
87 Если (Out->IsA(&Sampler))
89   Объявляет — const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>();
90   Если (FloatSampler)
92     Объявляет — TSharedRef<FDataflowNegateFloatSampler> Impl = MakeShared<FDataflowNegateFloatSampler>();
94     Записывает в Impl->Sampler значение FloatSampler->GetImpl()
96     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
98     Вызывает SetValue(Context, OutSampler, &Sampler)
99     Завершает вызов без значения
102   Объявляет — const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>();
103   Если (VectorSampler)
105     Объявляет — TSharedRef<FDataflowNegateVectorSampler> Impl = MakeShared<FDataflowNegateVectorSampler>();
107     Записывает в Impl->Sampler значение VectorSampler->GetImpl()
109     Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
111     Вызывает SetValue(Context, OutSampler, &Sampler)
112     Завершает вызов без значения
115   Вызывает SafeForwardInput(Context, &Sampler, &Sampler)
```

<a id="sym-135637"></a>

## FDataflowNegateFloatSampler::~FDataflowNegateFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 15 · prototype

```
FDataflowNegateFloatSampler::~FDataflowNegateFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135638"></a>

## FDataflowNegateFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 16 · prototype

```
void FDataflowNegateFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135632)

<a id="sym-135639"></a>

## FDataflowNegateFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 17 · prototype

```
FBox FDataflowNegateFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135631)

<a id="sym-135640"></a>

## FDataflowNegateVectorSampler::~FDataflowNegateVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 29 · prototype

```
FDataflowNegateVectorSampler::~FDataflowNegateVectorSampler()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135641"></a>

## FDataflowNegateVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 30 · prototype

```
void FDataflowNegateVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135634)

<a id="sym-135642"></a>

## FDataflowNegateVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 31 · prototype

```
FBox FDataflowNegateVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135633)

<a id="sym-135643"></a>

## FDataflowNegateSamplerNode::FDataflowNegateSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 48 · prototype

```
FDataflowNegateSamplerNode::FDataflowNegateSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135635)

<a id="sym-135644"></a>

## FDataflowNegateSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNegateSamplerNode.h, строка 54 · prototype

```
void FDataflowNegateSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135636)

<a id="sym-135645"></a>

## FDataflowNormalizeFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.cpp, строка 7 · function

```
FBox FDataflowNormalizeFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135646"></a>

## FDataflowNormalizeFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.cpp, строка 17 · function

```
void FDataflowNormalizeFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение UE::Dataflow::Sampler::Remap(OutValueFromInputSampler[Idx], Min, Max, 0.f, 1.f, 1.0, false)
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135647"></a>

## FDataflowNormalizeVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.cpp, строка 40 · function

```
FBox FDataflowNormalizeVectorSampler::GetRenderBounds() const
```

AST · строки 40–48

```
42 Если (Sampler.IsValid())
44   Возвращает Sampler->GetRenderBounds()
47 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135648"></a>

## FDataflowNormalizeVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.cpp, строка 50 · function

```
void FDataflowNormalizeVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 50–72

```
52 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
54   Объявляет — TArray<FVector3f> OutValueFromInputSampler;
55   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
57   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
59   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
61     Вызывает OutValueFromInputSampler[Idx].Normalize()
62     Записывает в OutValues[Idx] значение OutValueFromInputSampler[Idx]
65 Иначе
67   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
69     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135649"></a>

## FDataflowNormalizeSamplerNode::FDataflowNormalizeSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.cpp, строка 74 · function

```
FDataflowNormalizeSamplerNode::FDataflowNormalizeSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 74–84

```
75 Инициализирует — : FDataflowNode(InParam, InGuid)
77 Объявляет — static const FName MainTypeGroup("Main");
79 Вызывает RegisterInputConnection(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
81 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-135650"></a>

## FDataflowNormalizeSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.cpp, строка 86 · function

```
void FDataflowNormalizeSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 86–118

```
88 Если (Out->IsA(&Sampler))
90   Объявляет — const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>();
91   Если (FloatSampler)
93     Объявляет — TSharedRef<FDataflowNormalizeFloatSampler> Impl = MakeShared<FDataflowNormalizeFloatSampler>();
95     Записывает в Impl->Sampler значение FloatSampler->GetImpl()
97     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
99     Вызывает SetValue(Context, OutSampler, &Sampler)
100     Завершает вызов без значения
103   Объявляет — const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>();
104   Если (VectorSampler)
106     Объявляет — TSharedRef<FDataflowNormalizeVectorSampler> Impl = MakeShared<FDataflowNormalizeVectorSampler>();
108     Записывает в Impl->Sampler значение VectorSampler->GetImpl()
110     Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
112     Вызывает SetValue(Context, OutSampler, &Sampler)
113     Завершает вызов без значения
116   Вызывает SafeForwardInput(Context, &Sampler, &Sampler)
```

<a id="sym-135651"></a>

## FDataflowNormalizeFloatSampler::~FDataflowNormalizeFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 15 · prototype

```
FDataflowNormalizeFloatSampler::~FDataflowNormalizeFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135652"></a>

## FDataflowNormalizeFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 16 · prototype

```
void FDataflowNormalizeFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135646)

<a id="sym-135653"></a>

## FDataflowNormalizeFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 17 · prototype

```
FBox FDataflowNormalizeFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135645)

<a id="sym-135654"></a>

## FDataflowNormalizeVectorSampler::~FDataflowNormalizeVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 37 · prototype

```
FDataflowNormalizeVectorSampler::~FDataflowNormalizeVectorSampler()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135655"></a>

## FDataflowNormalizeVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 38 · prototype

```
void FDataflowNormalizeVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135648)

<a id="sym-135656"></a>

## FDataflowNormalizeVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 39 · prototype

```
FBox FDataflowNormalizeVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135647)

<a id="sym-135657"></a>

## FDataflowNormalizeSamplerNode::FDataflowNormalizeSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 56 · prototype

```
FDataflowNormalizeSamplerNode::FDataflowNormalizeSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135649)

<a id="sym-135658"></a>

## FDataflowNormalizeSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowNormalizeSamplerNode.h, строка 62 · prototype

```
void FDataflowNormalizeSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135650)

<a id="sym-135659"></a>

## FDataflowOneMinusFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.cpp, строка 7 · function

```
FBox FDataflowOneMinusFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135660"></a>

## FDataflowOneMinusFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.cpp, строка 17 · function

```
void FDataflowOneMinusFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение 1.f - OutValueFromInputSampler[Idx]
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135661"></a>

## FDataflowOneMinusFloatSamplerNode::FDataflowOneMinusFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.cpp, строка 40 · function

```
FDataflowOneMinusFloatSamplerNode::FDataflowOneMinusFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 40–45

```
41 Инициализирует — : FDataflowNode(InParam, InGuid)
43 Вызывает RegisterInputConnection(&Sampler)
44 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135662"></a>

## FDataflowOneMinusFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.cpp, строка 47 · function

```
void FDataflowOneMinusFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 47–61

```
49 Если (Out->IsA(&Sampler))
51   Объявляет — const FDataflowFloatSampler& FloatSampler = GetValue(Context, &Sampler);
53   Объявляет — TSharedRef<FDataflowOneMinusFloatSampler> Impl = MakeShared<FDataflowOneMinusFloatSampler>();
55   Записывает в Impl->Sampler значение FloatSampler.GetImpl()
57   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
59   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135663"></a>

## FDataflowOneMinusFloatSampler::~FDataflowOneMinusFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.h, строка 15 · prototype

```
FDataflowOneMinusFloatSampler::~FDataflowOneMinusFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135664"></a>

## FDataflowOneMinusFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.h, строка 16 · prototype

```
void FDataflowOneMinusFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135660)

<a id="sym-135665"></a>

## FDataflowOneMinusFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.h, строка 17 · prototype

```
FBox FDataflowOneMinusFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135659)

<a id="sym-135666"></a>

## FDataflowOneMinusFloatSamplerNode::FDataflowOneMinusFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.h, строка 34 · prototype

```
FDataflowOneMinusFloatSamplerNode::FDataflowOneMinusFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135661)

<a id="sym-135667"></a>

## FDataflowOneMinusFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowOneMinusSamplerNode.h, строка 43 · prototype

```
void FDataflowOneMinusFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135662)

<a id="sym-135668"></a>

## FDataflowPerlinNoiseFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 7 · function

```
FBox FDataflowPerlinNoiseFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает RenderBounds
```

<a id="sym-135669"></a>

## FDataflowPerlinNoiseFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 12 · function

```
void FDataflowPerlinNoiseFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–20

```
14 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
16 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
18   Записывает в OutValues[Index] значение Amplitude * UE::Dataflow::Sampler::SPerlinNoise(Frequency * FVector(Positions[Index]) + Offset)
```

<a id="sym-135670"></a>

## FDataflowPerlinNoiseFloatSamplerNode::FDataflowPerlinNoiseFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 23 · function

```
FDataflowPerlinNoiseFloatSamplerNode::FDataflowPerlinNoiseFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 23–33

```
24 Инициализирует — : FDataflowNode(InParam, InGuid)
26 Вызывает RegisterInputConnection(&PerlinNoiseSampler.Amplitude, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseFloatSampler, Amplitude))
27 Вызывает RegisterInputConnection(&PerlinNoiseSampler.Frequency, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseFloatSampler, Frequency))
28 Вызывает RegisterInputConnection(&PerlinNoiseSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseFloatSampler, Offset))
29 Вызывает RegisterInputConnection(&PerlinNoiseSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseFloatSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
32 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135671"></a>

## FDataflowPerlinNoiseFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 35 · function

```
void FDataflowPerlinNoiseFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 35–48

```
37 Если (Out->IsA(&Sampler))
39   Объявляет — TSharedRef<FDataflowPerlinNoiseFloatSampler> Impl = MakeShared<FDataflowPerlinNoiseFloatSampler>(PerlinNoiseSampler);
40   Записывает в Impl->Amplitude значение GetValue(Context, &PerlinNoiseSampler.Amplitude)
41   Записывает в Impl->Frequency значение GetValue(Context, &PerlinNoiseSampler.Frequency)
42   Записывает в Impl->Offset значение GetValue(Context, &PerlinNoiseSampler.Offset)
43   Записывает в Impl->RenderBounds значение GetValue(Context, &PerlinNoiseSampler.RenderBounds)
45   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
46   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135672"></a>

## FDataflowPerlinNoiseVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 50 · function

```
FBox FDataflowPerlinNoiseVectorSampler::GetRenderBounds() const
```

AST · строки 50–53

```
52 Возвращает RenderBounds
```

<a id="sym-135673"></a>

## FDataflowPerlinNoiseVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 55 · function

```
void FDataflowPerlinNoiseVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 55–63

```
57 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
59 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
61   Записывает в OutValues[Index] значение Amplitude * FVector3f(UE::Dataflow::Sampler::VPerlinNoise(Frequency * FVector(Positions[Index]) + Offset))
```

<a id="sym-135674"></a>

## FDataflowPerlinNoiseVectorSamplerNode::FDataflowPerlinNoiseVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 65 · function

```
FDataflowPerlinNoiseVectorSamplerNode::FDataflowPerlinNoiseVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 65–76

```
66 Инициализирует — : FDataflowNode(InParam, InGuid)
68 Вызывает RegisterInputConnection(&PerlinNoiseSampler.Amplitude, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseVectorSampler, Amplitude))
69 Вызывает RegisterInputConnection(&PerlinNoiseSampler.Frequency, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseVectorSampler, Frequency))
70 Вызывает RegisterInputConnection(&PerlinNoiseSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseVectorSampler, Offset))
71 Вызывает RegisterInputConnection(&PerlinNoiseSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowPerlinNoiseVectorSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
75 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135675"></a>

## FDataflowPerlinNoiseVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.cpp, строка 78 · function

```
void FDataflowPerlinNoiseVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 78–91

```
80 Если (Out->IsA(&Sampler))
82   Объявляет — TSharedRef<FDataflowPerlinNoiseVectorSampler> Impl = MakeShared<FDataflowPerlinNoiseVectorSampler>(PerlinNoiseSampler);
83   Записывает в Impl->Amplitude значение GetValue(Context, &PerlinNoiseSampler.Amplitude)
84   Записывает в Impl->Frequency значение GetValue(Context, &PerlinNoiseSampler.Frequency)
85   Записывает в Impl->Offset значение GetValue(Context, &PerlinNoiseSampler.Offset)
86   Записывает в Impl->RenderBounds значение GetValue(Context, &PerlinNoiseSampler.RenderBounds)
88   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
89   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135676"></a>

## FDataflowPerlinNoiseFloatSampler::~FDataflowPerlinNoiseFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 15 · prototype

```
FDataflowPerlinNoiseFloatSampler::~FDataflowPerlinNoiseFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135677"></a>

## FDataflowPerlinNoiseFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 16 · prototype

```
void FDataflowPerlinNoiseFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135669)

<a id="sym-135678"></a>

## FDataflowPerlinNoiseFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 17 · prototype

```
FBox FDataflowPerlinNoiseFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135668)

<a id="sym-135679"></a>

## FDataflowPerlinNoiseFloatSamplerNode::FDataflowPerlinNoiseFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 45 · prototype

```
FDataflowPerlinNoiseFloatSamplerNode::FDataflowPerlinNoiseFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135670)

<a id="sym-135680"></a>

## FDataflowPerlinNoiseFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 54 · prototype

```
void FDataflowPerlinNoiseFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135671)

<a id="sym-135681"></a>

## FDataflowPerlinNoiseVectorSampler::~FDataflowPerlinNoiseVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 62 · prototype

```
FDataflowPerlinNoiseVectorSampler::~FDataflowPerlinNoiseVectorSampler()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135682"></a>

## FDataflowPerlinNoiseVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 63 · prototype

```
void FDataflowPerlinNoiseVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135673)

<a id="sym-135683"></a>

## FDataflowPerlinNoiseVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 64 · prototype

```
FBox FDataflowPerlinNoiseVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135672)

<a id="sym-135684"></a>

## FDataflowPerlinNoiseVectorSamplerNode::FDataflowPerlinNoiseVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 92 · prototype

```
FDataflowPerlinNoiseVectorSamplerNode::FDataflowPerlinNoiseVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135674)

<a id="sym-135685"></a>

## FDataflowPerlinNoiseVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowPerlinNoiseSamplerNode.h, строка 101 · prototype

```
void FDataflowPerlinNoiseVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135675)

<a id="sym-135686"></a>

## FDataflowRandomFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 7 · function

```
FBox FDataflowRandomFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает RenderBounds
```

<a id="sym-135687"></a>

## FDataflowRandomFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 12 · function

```
void FDataflowRandomFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–20

```
14 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
16 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
18   Записывает в OutValues[Index] значение UE::Dataflow::Sampler::FRandom(FVector(Positions[Index]), Min, Max, Seed)
```

<a id="sym-135688"></a>

## FDataflowRandomFloatSamplerNode::FDataflowRandomFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 22 · function

```
FDataflowRandomFloatSamplerNode::FDataflowRandomFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 22–33

```
23 Инициализирует — : FDataflowNode(InParam, InGuid)
25 Вызывает RegisterInputConnection(&RandomSampler.Seed, GET_MEMBER_NAME_CHECKED(FDataflowRandomFloatSampler, Seed))
26 Вызывает RegisterInputConnection(&RandomSampler.Min, GET_MEMBER_NAME_CHECKED(FDataflowRandomFloatSampler, Min))
27 Вызывает RegisterInputConnection(&RandomSampler.Max, GET_MEMBER_NAME_CHECKED(FDataflowRandomFloatSampler, Max))
28 Вызывает RegisterInputConnection(&RandomSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowRandomFloatSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
32 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135689"></a>

## FDataflowRandomFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 35 · function

```
void FDataflowRandomFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 35–48

```
37 Если (Out->IsA(&Sampler))
39   Объявляет — TSharedRef<FDataflowRandomFloatSampler> Impl = MakeShared<FDataflowRandomFloatSampler>(RandomSampler);
40   Записывает в Impl->Seed значение GetValue(Context, &RandomSampler.Seed)
41   Записывает в Impl->Min значение GetValue(Context, &RandomSampler.Min)
42   Записывает в Impl->Max значение GetValue(Context, &RandomSampler.Max)
43   Записывает в Impl->RenderBounds значение GetValue(Context, &RandomSampler.RenderBounds)
45   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
46   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135690"></a>

## FDataflowRandomVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 50 · function

```
FBox FDataflowRandomVectorSampler::GetRenderBounds() const
```

AST · строки 50–53

```
52 Возвращает RenderBounds
```

<a id="sym-135691"></a>

## FDataflowRandomVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 55 · function

```
void FDataflowRandomVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 55–63

```
57 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
59 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
61   Записывает в OutValues[Index] значение FVector3f(UE::Dataflow::Sampler::VRandom(FVector(Positions[Index]), Min, Max, Seed))
```

<a id="sym-135692"></a>

## FDataflowRandomVectorSamplerNode::FDataflowRandomVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 65 · function

```
FDataflowRandomVectorSamplerNode::FDataflowRandomVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 65–76

```
66 Инициализирует — : FDataflowNode(InParam, InGuid)
68 Вызывает RegisterInputConnection(&RandomSampler.Seed, GET_MEMBER_NAME_CHECKED(FDataflowRandomVectorSampler, Seed))
69 Вызывает RegisterInputConnection(&RandomSampler.Min, GET_MEMBER_NAME_CHECKED(FDataflowRandomVectorSampler, Min))
70 Вызывает RegisterInputConnection(&RandomSampler.Max, GET_MEMBER_NAME_CHECKED(FDataflowRandomVectorSampler, Max))
71 Вызывает RegisterInputConnection(&RandomSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowRandomVectorSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
75 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135693"></a>

## FDataflowRandomVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.cpp, строка 78 · function

```
void FDataflowRandomVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 78–91

```
80 Если (Out->IsA(&Sampler))
82   Объявляет — TSharedRef<FDataflowRandomVectorSampler> Impl = MakeShared<FDataflowRandomVectorSampler>(RandomSampler);
83   Записывает в Impl->Seed значение GetValue(Context, &RandomSampler.Seed)
84   Записывает в Impl->Min значение GetValue(Context, &RandomSampler.Min)
85   Записывает в Impl->Max значение GetValue(Context, &RandomSampler.Max)
86   Записывает в Impl->RenderBounds значение GetValue(Context, &RandomSampler.RenderBounds)
88   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
89   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135694"></a>

## FDataflowRandomFloatSampler::~FDataflowRandomFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 15 · prototype

```
FDataflowRandomFloatSampler::~FDataflowRandomFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135695"></a>

## FDataflowRandomFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 16 · prototype

```
void FDataflowRandomFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135687)

<a id="sym-135696"></a>

## FDataflowRandomFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 17 · prototype

```
FBox FDataflowRandomFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135686)

<a id="sym-135697"></a>

## FDataflowRandomFloatSamplerNode::FDataflowRandomFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 46 · prototype

```
FDataflowRandomFloatSamplerNode::FDataflowRandomFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135688)

<a id="sym-135698"></a>

## FDataflowRandomFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 55 · prototype

```
void FDataflowRandomFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135689)

<a id="sym-135699"></a>

## FDataflowRandomVectorSampler::~FDataflowRandomVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 63 · prototype

```
FDataflowRandomVectorSampler::~FDataflowRandomVectorSampler()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135700"></a>

## FDataflowRandomVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 64 · prototype

```
void FDataflowRandomVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135691)

<a id="sym-135701"></a>

## FDataflowRandomVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 65 · prototype

```
FBox FDataflowRandomVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135690)

<a id="sym-135702"></a>

## FDataflowRandomVectorSamplerNode::FDataflowRandomVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 94 · prototype

```
FDataflowRandomVectorSamplerNode::FDataflowRandomVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135692)

<a id="sym-135703"></a>

## FDataflowRandomVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRandomSamplerNode.h, строка 103 · prototype

```
void FDataflowRandomVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135693)

<a id="sym-135704"></a>

## FDataflowRemapFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.cpp, строка 7 · function

```
FBox FDataflowRemapFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135705"></a>

## FDataflowRemapFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.cpp, строка 17 · function

```
void FDataflowRemapFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение UE::Dataflow::Sampler::Remap(OutValueFromInputSampler[Idx], OriginalMin, OriginalMax, NewMin, NewMax, Power, bClamp)
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135706"></a>

## FDataflowRemapFloatSamplerNode::FDataflowRemapFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.cpp, строка 40 · function

```
FDataflowRemapFloatSamplerNode::FDataflowRemapFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 40–51

```
41 Инициализирует — : FDataflowNode(InParam, InGuid)
43 Вызывает RegisterInputConnection(&Sampler)
44 Вызывает RegisterInputConnection(&RemapSampler.OriginalMin, GET_MEMBER_NAME_CHECKED(FDataflowRemapFloatSampler, OriginalMin))
45 Вызывает RegisterInputConnection(&RemapSampler.OriginalMax, GET_MEMBER_NAME_CHECKED(FDataflowRemapFloatSampler, OriginalMax))
46 Вызывает RegisterInputConnection(&RemapSampler.NewMin, GET_MEMBER_NAME_CHECKED(FDataflowRemapFloatSampler, NewMin))
47 Вызывает RegisterInputConnection(&RemapSampler.NewMax, GET_MEMBER_NAME_CHECKED(FDataflowRemapFloatSampler, NewMax))
48 Вызывает RegisterInputConnection(&RemapSampler.Power, GET_MEMBER_NAME_CHECKED(FDataflowRemapFloatSampler, Power))
49 Вызывает RegisterInputConnection(&RemapSampler.bClamp, GET_MEMBER_NAME_CHECKED(FDataflowRemapFloatSampler, bClamp))
50 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135707"></a>

## FDataflowRemapFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.cpp, строка 53 · function

```
void FDataflowRemapFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 53–73

```
55 Если (Out->IsA(&Sampler))
57   Объявляет — const FDataflowFloatSampler& FloatSampler = GetValue(Context, &Sampler);
59   Объявляет — TSharedRef<FDataflowRemapFloatSampler> Impl = MakeShared<FDataflowRemapFloatSampler>();
60   Записывает в Impl->OriginalMin значение GetValue(Context, &RemapSampler.OriginalMin)
61   Записывает в Impl->OriginalMax значение GetValue(Context, &RemapSampler.OriginalMax)
62   Записывает в Impl->NewMin значение GetValue(Context, &RemapSampler.NewMin)
63   Записывает в Impl->NewMax значение GetValue(Context, &RemapSampler.NewMax)
64   Записывает в Impl->Power значение GetValue(Context, &RemapSampler.Power)
65   Записывает в Impl->bClamp значение GetValue(Context, &RemapSampler.bClamp)
67   Записывает в Impl->Sampler значение FloatSampler.GetImpl()
69   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
71   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135708"></a>

## FDataflowRemapFloatSampler::~FDataflowRemapFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.h, строка 16 · prototype

```
FDataflowRemapFloatSampler::~FDataflowRemapFloatSampler()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135709"></a>

## FDataflowRemapFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.h, строка 17 · prototype

```
void FDataflowRemapFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135705)

<a id="sym-135710"></a>

## FDataflowRemapFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.h, строка 18 · prototype

```
FBox FDataflowRemapFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135704)

<a id="sym-135711"></a>

## FDataflowRemapFloatSamplerNode::FDataflowRemapFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.h, строка 59 · prototype

```
FDataflowRemapFloatSamplerNode::FDataflowRemapFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135706)

<a id="sym-135712"></a>

## FDataflowRemapFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowRemapSamplerNode.h, строка 68 · prototype

```
void FDataflowRemapFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135707)

<a id="sym-135713"></a>

## FDataflowSLerpVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.cpp, строка 7 · function

```
FBox FDataflowSLerpVectorSampler::GetRenderBounds() const
```

AST · строки 7–29

```
9 Объявляет — FBox RenderBounds = FBox(ForceInit);
11 Если (VectorSamplerA.IsValid())
13   Обновляет RenderBounds операцией += с VectorSamplerA->GetRenderBounds()
16 Если (VectorSamplerB.IsValid())
18   Обновляет RenderBounds операцией += с VectorSamplerB->GetRenderBounds()
21 Если (VectorSamplerA.IsValid() || VectorSamplerB.IsValid())
23   Возвращает RenderBounds
25 Иначе
27   Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135714"></a>

## FDataflowSLerpVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.cpp, строка 31 · function

```
void FDataflowSLerpVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 31–104

```
33 Если (VectorSamplerA.IsValid() && Positions.Num() == OutValues.Num())
35   Вызывает VectorSamplerA->Sample(Positions, OutValues)
37   Если (VectorSamplerB.IsValid())
39     Объявляет — TArray<FVector3f> OutValueFromVectorSamplerB;
40     Вызывает OutValueFromVectorSamplerB.SetNumUninitialized(OutValues.Num())
42     Вызывает VectorSamplerB->Sample(Positions, OutValueFromVectorSamplerB)
44     Если (BlendSampler.IsValid())
46       Объявляет — TArray<float> OutValueFromFloatSampler;
47       Вызывает OutValueFromFloatSampler.SetNumUninitialized(OutValues.Num())
49       Вызывает BlendSampler->Sample(Positions, OutValueFromFloatSampler)
51       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
53         Объявляет — FVector VectorA = FVector(OutValues[Idx]);
54         Объявляет — FVector VectorB = FVector(OutValueFromVectorSamplerB[Idx]);
55         Объявляет — double Alpha = OutValueFromFloatSampler[Idx];
57         Объявляет — double VectorALength = VectorA.Length();
58         Объявляет — double VectorBLength = VectorB.Length();
60         Вызывает VectorA.Normalize()
61         Вызывает VectorB.Normalize()
63         Объявляет — FQuat QuatA = VectorA.ToOrientationQuat();
64         Объявляет — FQuat QuatB = VectorB.ToOrientationQuat();
66         Объявляет — FQuat ResultQuat = FQuat::Slerp(QuatA, QuatB, Alpha);
67         Объявляет — FVector ResultVector = ResultQuat.GetForwardVector() * FMath::Lerp(VectorALength, VectorBLength, Alpha);
69         Записывает в OutValues[Idx] значение FVector3f(ResultVector)
72     Иначе
74       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
76         Объявляет — FVector VectorA = FVector(OutValues[Idx]);
77         Объявляет — FVector VectorB = FVector(OutValueFromVectorSamplerB[Idx]);
78         Объявляет — double Alpha = Blend;
80         Объявляет — double VectorALength = VectorA.Length();
81         Объявляет — double VectorBLength = VectorB.Length();
83         Вызывает VectorA.Normalize()
84         Вызывает VectorB.Normalize()
86         Объявляет — FQuat QuatA = VectorA.ToOrientationQuat();
87         Объявляет — FQuat QuatB = VectorB.ToOrientationQuat();
89         Объявляет — FQuat ResultQuat = FQuat::Slerp(QuatA, QuatB, Alpha);
90         Объявляет — FVector ResultVector = ResultQuat.GetForwardVector() * FMath::Lerp(VectorALength, VectorBLength, Alpha);
92         Записывает в OutValues[Idx] значение FVector3f(ResultVector)
97 Иначе
99   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
101     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135715"></a>

## FDataflowSLerpSamplerNode::FDataflowSLerpSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.cpp, строка 106 · function

```
FDataflowSLerpSamplerNode::FDataflowSLerpSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 106–117

```
107 Инициализирует — : FDataflowNode(InParam, InGuid)
109 Вызывает RegisterInputConnection(&SamplerA)
110 Вызывает RegisterInputConnection(&SamplerB)
111 Вызывает RegisterInputConnection(&BlendSampler)
113 Вызывает RegisterInputConnection(&Blend)
115 Вызывает RegisterOutputConnection(&SamplerA) .SetPassthroughInput(&SamplerA)
```

<a id="sym-135716"></a>

## FDataflowSLerpSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.cpp, строка 119 · function

```
void FDataflowSLerpSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 119–141

```
121 Если (Out->IsA(&SamplerA))
123   Объявляет — const float InBlend = GetValue(Context, &Blend);
125   Объявляет — const FDataflowFloatSampler& InBlendSampler = GetValue(Context, &BlendSampler);
126   Объявляет — const FDataflowVectorSampler& VectorSamplerA = GetValue(Context, &SamplerA);
127   Объявляет — const FDataflowVectorSampler& VectorSamplerB = GetValue(Context, &SamplerB);
129   Объявляет — TSharedRef<FDataflowSLerpVectorSampler> Impl = MakeShared<FDataflowSLerpVectorSampler>();
131   Записывает в Impl->VectorSamplerA значение VectorSamplerA.GetImpl()
132   Записывает в Impl->VectorSamplerB значение VectorSamplerB.GetImpl()
133   Записывает в Impl->Blend значение InBlend
135   Записывает в Impl->BlendSampler значение InBlendSampler.GetImpl()
137   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
139   Вызывает SetValue(Context, OutSampler, &SamplerA)
```

<a id="sym-135717"></a>

## FDataflowSLerpVectorSampler::~FDataflowSLerpVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.h, строка 15 · prototype

```
FDataflowSLerpVectorSampler::~FDataflowSLerpVectorSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135718"></a>

## FDataflowSLerpVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.h, строка 16 · prototype

```
void FDataflowSLerpVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135714)

<a id="sym-135719"></a>

## FDataflowSLerpVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.h, строка 17 · prototype

```
FBox FDataflowSLerpVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135713)

<a id="sym-135720"></a>

## FDataflowSLerpSamplerNode::FDataflowSLerpSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.h, строка 44 · prototype

```
FDataflowSLerpSamplerNode::FDataflowSLerpSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135715)

<a id="sym-135721"></a>

## FDataflowSLerpSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSLerpSamplerNode.h, строка 63 · prototype

```
void FDataflowSLerpSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135716)

<a id="sym-135722"></a>

## UE::Dataflow::Sampler::FRandom

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 8 · function

```
float UE::Dataflow::Sampler::FRandom(const FVector InPosition,float InRandomMin,float InRandomMax,const int32 InSeed)
```

AST · строки 8–24

```
10 Объявляет — const uint32 SeedX = uint32(FMath::Abs(InPosition.X));
11 Объявляет — const uint32 SeedY = uint32(FMath::Abs(InPosition.Y));
12 Объявляет — const uint32 SeedZ = uint32(FMath::Abs(InPosition.Z));
14 Объявляет — const uint32 SeedAll = ::HashCombineFast(SeedX, SeedY, SeedZ, InSeed);
16 Объявляет — FRandomStream RandStream((int32)SeedAll);
18 Если (InRandomMin > InRandomMax)
20   Записывает в InRandomMax значение InRandomMin + 0.1f
23 Возвращает RandStream.FRandRange(InRandomMin, InRandomMax)
```

<a id="sym-135723"></a>

## UE::Dataflow::Sampler::VRandom

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 26 · function

```
FVector UE::Dataflow::Sampler::VRandom(const FVector InPosition,float InRandomMin,float InRandomMax,const int32 InSeed)
```

AST · строки 26–44

```
28 Объявляет — const uint32 SeedX = uint32(FMath::Abs(InPosition.X));
29 Объявляет — const uint32 SeedY = uint32(FMath::Abs(InPosition.Y));
30 Объявляет — const uint32 SeedZ = uint32(FMath::Abs(InPosition.Z));
32 Объявляет — const uint32 SeedAll = ::HashCombineFast(SeedX, SeedY, SeedZ, InSeed);
34 Объявляет — FRandomStream RandStream((int32)SeedAll);
36 Если (InRandomMin > InRandomMax)
38   Записывает в InRandomMax значение InRandomMin + 0.1f
41 Возвращает FVector(RandStream.FRandRange(InRandomMin, InRandomMax), RandStream.FRandRange(InRandomMin, InRandomMax), RandStream.FRandRange(InRandomMin, InRandomMax))
```

<a id="sym-135724"></a>

## UE::Dataflow::Sampler::SPerlinNoise

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 46 · function

```
float UE::Dataflow::Sampler::SPerlinNoise(const FVector & InPosition)
```

Возвращает результат FMath::PerlinNoise3D с аргументами InPosition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FMath::PerlinNoise3D(InPosition)
```

<a id="sym-135725"></a>

## UE::Dataflow::Sampler::VPerlinNoise

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 51 · function

```
FVector UE::Dataflow::Sampler::VPerlinNoise(const FVector & InPosition)
```

AST · строки 51–56

```
53 Возвращает FVector(FMath::PerlinNoise3D(InPosition), FMath::PerlinNoise3D(InPosition + FVector(12.34)), FMath::PerlinNoise3D(InPosition + FVector(112.34f)))
```

<a id="sym-135726"></a>

## UE::Dataflow::Sampler::fBm

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 58 · function

```
float UE::Dataflow::Sampler::fBm(const FVector InPoisition,const float InAmplitude,const float InFrequency,const FVector & InOffset,const int32 InOctaves,const float InLacunarity,const float InGain)
```

AST · строки 58–73

```
60 Объявляет — float Sum = 0.f;
61 Объявляет — float Amp = InAmplitude;
62 Объявляет — FVector Position = InPoisition;
64 Цикл — for (int32 Idx = 0; Idx < InOctaves; ++Idx)
66   Обновляет Sum операцией += с Amp * SPerlinNoise(Position * InFrequency + InOffset)
68   Обновляет Amp операцией *= с InGain
69   Обновляет Position операцией *= с InLacunarity
72 Возвращает Sum
```

<a id="sym-135727"></a>

## UE::Dataflow::Sampler::VfBm

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 75 · function

```
FVector UE::Dataflow::Sampler::VfBm(const FVector InPoisition,const float InAmplitude,const float InFrequency,const FVector & InOffset,const int32 InOctaves,const float InLacunarity,const float InGain)
```

AST · строки 75–90

```
77 Объявляет — FVector Sum = FVector(0.f);
78 Объявляет — float Amp = InAmplitude;
79 Объявляет — FVector Position = InPoisition;
81 Цикл — for (int32 Idx = 0; Idx < InOctaves; ++Idx)
83   Обновляет Sum операцией += с Amp * VPerlinNoise(Position * InFrequency + InOffset)
85   Обновляет Amp операцией *= с InGain
86   Обновляет Position операцией *= с InLacunarity
89 Возвращает Sum
```

<a id="sym-135728"></a>

## UE::Dataflow::Sampler::Turbulence

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 92 · function

```
float UE::Dataflow::Sampler::Turbulence(const FVector InPoisition,const float InAmplitude,const float InFrequency,const FVector & InOffset,const int32 InOctaves,const float InLacunarity,const float InGain)
```

AST · строки 92–107

```
94 Объявляет — float Sum = 0.f;
95 Объявляет — float Amp = InAmplitude;
96 Объявляет — FVector Position = InPoisition;
98 Цикл — for (int32 Idx = 0; Idx < InOctaves; ++Idx)
100   Обновляет Sum операцией += с Amp * FMath::Abs(SPerlinNoise(Position * InFrequency + InOffset))
102   Обновляет Amp операцией *= с InGain
103   Обновляет Position операцией *= с InLacunarity
106 Возвращает Sum
```

<a id="sym-135729"></a>

## UE::Dataflow::Sampler::Remap

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.cpp, строка 109 · function

```
float UE::Dataflow::Sampler::Remap(float Value,const float OriginalMin,const float OriginalMax,const float NewMin,const float NewMax,const float Power,const bool bClamp)
```

AST · строки 109–132

```
111 Если ((OriginalMax - OriginalMin) > SMALL_NUMBER && (NewMax - NewMin) > SMALL_NUMBER)
113   Если (bClamp)
115     Записывает в Value значение FMath::Clamp(Value, OriginalMin, OriginalMax)
117   Объявляет — float D = (Value - OriginalMin) / (OriginalMax - OriginalMin);
118   Если (D >= 0)
120     Записывает в D значение FMath::Pow(D, Power)
121     Объявляет — float NewValue = NewMin + D * (NewMax - NewMin);
123     Возвращает NewValue
125   Иначе
127     Возвращает NewMin
131 Возвращает NewMin
```

<a id="sym-135730"></a>

## UE::Dataflow::Sampler::FRandom

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 10 · prototype

```
float UE::Dataflow::Sampler::FRandom(const FVector InPosition,float InRandomMin,float InRandomMax,const int32 InSeed)
```

[Разбор связанной реализации](symbols-0136.md#sym-135722)

<a id="sym-135731"></a>

## UE::Dataflow::Sampler::VRandom

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 12 · prototype

```
FVector UE::Dataflow::Sampler::VRandom(const FVector InPosition,float InRandomMin,float InRandomMax,const int32 InSeed)
```

[Разбор связанной реализации](symbols-0136.md#sym-135723)

<a id="sym-135732"></a>

## UE::Dataflow::Sampler::SPerlinNoise

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 14 · prototype

```
float UE::Dataflow::Sampler::SPerlinNoise(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0136.md#sym-135724)

<a id="sym-135733"></a>

## UE::Dataflow::Sampler::VPerlinNoise

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 16 · prototype

```
FVector UE::Dataflow::Sampler::VPerlinNoise(const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0136.md#sym-135725)

<a id="sym-135734"></a>

## UE::Dataflow::Sampler::fBm

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 18 · prototype

```
float UE::Dataflow::Sampler::fBm(const FVector InPoisition,const float InAmplitude,const float InFrequency,const FVector & InOffset,const int32 InOctaves,const float InLacunarity,const float InGain)
```

[Разбор связанной реализации](symbols-0136.md#sym-135726)

<a id="sym-135735"></a>

## UE::Dataflow::Sampler::VfBm

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 20 · prototype

```
FVector UE::Dataflow::Sampler::VfBm(const FVector InPoisition,const float InAmplitude,const float InFrequency,const FVector & InOffset,const int32 InOctaves,const float InLacunarity,const float InGain)
```

[Разбор связанной реализации](symbols-0136.md#sym-135727)

<a id="sym-135736"></a>

## UE::Dataflow::Sampler::Turbulence

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 22 · prototype

```
float UE::Dataflow::Sampler::Turbulence(const FVector InPoisition,const float InAmplitude,const float InFrequency,const FVector & InOffset,const int32 InOctaves,const float InLacunarity,const float InGain)
```

[Разбор связанной реализации](symbols-0136.md#sym-135728)

<a id="sym-135737"></a>

## UE::Dataflow::Sampler::Remap

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerFunctions.h, строка 24 · prototype

```
float UE::Dataflow::Sampler::Remap(float Value,const float OriginalMin,const float OriginalMax,const float NewMin,const float NewMax,const float Power,const bool bClamp)
```

[Разбор связанной реализации](symbols-0136.md#sym-135729)

<a id="sym-135738"></a>

## FDataflowMultiInputSamplerNodeBase::FDataflowMultiInputSamplerNodeBase

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 6 · function

```
FDataflowMultiInputSamplerNodeBase::FDataflowMultiInputSamplerNodeBase(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid)
```

AST · строки 6–9

```
7 Инициализирует — : FDataflowNode(Param, InGuid)
8 Пустое тело функции.
```

<a id="sym-135739"></a>

## FDataflowMultiInputSamplerNodeBase::RegisterInitialConnections

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 11 · function

```
void FDataflowMultiInputSamplerNodeBase::RegisterInitialConnections()
```

AST · строки 11–22

```
14 Цикл — for (int32 Index = 0; Index < NumInitialInputs; ++Index)
16   Вызывает AddPins()
18 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(GetConnectionReference(0)) .SetTypeDependencyGroup(DependencyTypeGroup)
21 Вызывает check(NumRequiredDataflowInputs + NumInitialInputs == GetNumInputs())
```

<a id="sym-135740"></a>

## FDataflowMultiInputSamplerNodeBase::CanAddPin

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 24 · function

```
bool FDataflowMultiInputSamplerNodeBase::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-135741"></a>

## FDataflowMultiInputSamplerNodeBase::CanRemovePin

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 29 · function

```
bool FDataflowMultiInputSamplerNodeBase::CanRemovePin() const
```

AST · строки 29–32

```
31 Возвращает InputSamplers.Num() > NumInitialInputs
```

<a id="sym-135742"></a>

## FDataflowMultiInputSamplerNodeBase::AddPins

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 34 · function

```
TArray<UE::Dataflow::FPin> FDataflowMultiInputSamplerNodeBase::AddPins()
```

AST · строки 34–50

```
36 Объявляет — const int32 Index = InputSamplers.AddDefaulted();
37 Объявляет — FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
38 Если (Index > 0)
41   Объявляет — FDataflowInput* const Input0 = FindInput(GetConnectionReference(0));
42   Вызывает check(Input0)
43   Вызывает SetConnectionConcreteType(&Input, Input0->GetType(), DependencyTypeGroup)
45 Иначе
47   Вызывает Input.SetTypeDependencyGroup(DependencyTypeGroup)
49 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-135743"></a>

## FDataflowMultiInputSamplerNodeBase::GetPinsToRemove

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 52 · function

```
TArray<UE::Dataflow::FPin> FDataflowMultiInputSamplerNodeBase::GetPinsToRemove() const
```

AST · строки 52–61

```
54 Объявляет — const int32 Index = InputSamplers.Num() - 1;
55 Вызывает check(InputSamplers.IsValidIndex(Index))
56 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
58   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
60 Возвращает FDataflowNode::GetPinsToRemove()
```

<a id="sym-135744"></a>

## FDataflowMultiInputSamplerNodeBase::OnPinRemoved

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 63 · function

```
void FDataflowMultiInputSamplerNodeBase::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 63–75

```
65 Объявляет — const int32 Index = InputSamplers.Num() - 1;
66 Вызывает check(InputSamplers.IsValidIndex(Index))
67 Ветка препроцессора — #if DO_CHECK
68   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
69   Вызывает check(Input)
70   Вызывает check(Input->GetName() == Pin.Name)
71   Вызывает check(Input->GetType() == Pin.Type)
73 Вызывает InputSamplers.SetNum(Index)
74 Возвращает FDataflowNode::OnPinRemoved(Pin)
```

<a id="sym-135745"></a>

## FDataflowMultiInputSamplerNodeBase::PostSerialize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 77 · function

```
void FDataflowMultiInputSamplerNodeBase::PostSerialize(const FArchive & Ar)
```

AST · строки 77–114

```
79 Если (Ar.IsLoading())
81   Вызывает check(InputSamplers.Num() >= NumInitialInputs)
82   Цикл — for (int32 Index = 0; Index < NumInitialInputs; ++Index)
84     Вызывает check(FindInput(GetConnectionReference(Index)))
86   Цикл — for (int32 Index = NumInitialInputs; Index < InputSamplers.Num(); ++Index)
88     Объявляет — FDataflowInput& Input = FindOrRegisterInputArrayConnection(GetConnectionReference(Index));
90     Вызывает SetConnectionConcreteType(&Input, Input.GetType(), DependencyTypeGroup)
92   Если (Ar.IsTransacting())
94     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs() - NumRequiredDataflowInputs;
95     Объявляет — const int32 OrigNumInputs = InputSamplers.Num();
96     Если (OrigNumRegisteredInputs > OrigNumInputs)
100       Вызывает InputSamplers.SetNum(OrigNumRegisteredInputs)
101       Цикл — for (int32 Index = OrigNumInputs; Index < InputSamplers.Num(); ++Index)
103         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
105       Вызывает InputSamplers.SetNum(OrigNumInputs)
108   Иначе
111     Вызывает ensureAlways(InputSamplers.Num() + NumRequiredDataflowInputs == GetNumInputs())
```

<a id="sym-135746"></a>

## FDataflowMultiInputSamplerNodeBase::GetConnectionReference

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 116 · function

```
UE::Dataflow::TConnectionReference<FDataflowSamplerTypes> FDataflowMultiInputSamplerNodeBase::GetConnectionReference(int32 Index) const
```

AST · строки 116–119

```
118 Возвращает { &InputSamplers[Index], Index, &InputSamplers }
```

<a id="sym-135747"></a>

## FDataflowMultiInputSamplerNodeBase::GetNumSamplerInputs

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 121 · function

```
int32 FDataflowMultiInputSamplerNodeBase::GetNumSamplerInputs() const
```

Возвращает результат InputSamplers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает InputSamplers.Num()
```

<a id="sym-135748"></a>

## FDataflowMultiInputSamplerNodeBase::GetSamplerInput

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 126 · function

```
FDataflowSamplerTypes::FStorageType FDataflowMultiInputSamplerNodeBase::GetSamplerInput(UE::Dataflow::FContext & Context,int32 Index) const
```

AST · строки 126–135

```
128 Объявляет — static const FDataflowSamplerTypes::FStorageType EmptyStorage;
129 Если (InputSamplers.IsValidIndex(Index))
131   Объявляет — const UE::Dataflow::TConnectionReference<FDataflowSamplerTypes> InputReference = GetConnectionReference(Index);
132   Возвращает GetValue(Context, InputReference)
134 Возвращает EmptyStorage
```

<a id="sym-135749"></a>

## FDataflowMultiInputSamplerNodeBase::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 137 · function

```
void FDataflowMultiInputSamplerNodeBase::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 137–141

```
140 Вызывает check(false)
```

<a id="sym-135750"></a>

## FDataflowMultiInputSamplerNodeBase::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.cpp, строка 143 · function

```
void FDataflowMultiInputSamplerNodeBase::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 143–151

```
145 Если (Out->IsA(&Sampler))
147   Объявляет — FDataflowSamplerTypes::FStorageType OutSampler;
148   Вызывает EvaluateSampler(Context, OutSampler)
149   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135751"></a>

## FDataflowMultiInputSamplerNodeBase::GENERATED_USTRUCT_BODY

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 16 · prototype

```
FDataflowMultiInputSamplerNodeBase::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-135752"></a>

## FDataflowMultiInputSamplerNodeBase::FDataflowMultiInputSamplerNodeBase

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 20 · prototype

```
FDataflowMultiInputSamplerNodeBase::FDataflowMultiInputSamplerNodeBase(const UE::Dataflow::FNodeParameters & Param,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135738)

<a id="sym-135753"></a>

## FDataflowMultiInputSamplerNodeBase::RegisterInitialConnections

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 23 · prototype

```
void FDataflowMultiInputSamplerNodeBase::RegisterInitialConnections()
```

[Разбор связанной реализации](symbols-0136.md#sym-135739)

<a id="sym-135754"></a>

## FDataflowMultiInputSamplerNodeBase::GetNumSamplerInputs

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 24 · prototype

```
int32 FDataflowMultiInputSamplerNodeBase::GetNumSamplerInputs() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135747)

<a id="sym-135755"></a>

## FDataflowMultiInputSamplerNodeBase::GetSamplerInput

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 25 · prototype

```
FDataflowSamplerTypes::FStorageType FDataflowMultiInputSamplerNodeBase::GetSamplerInput(UE::Dataflow::FContext & Context,int32 Index) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135748)

<a id="sym-135756"></a>

## FDataflowMultiInputSamplerNodeBase::EvaluateSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 26 · prototype

```
void FDataflowMultiInputSamplerNodeBase::EvaluateSampler(UE::Dataflow::FContext & Context,FDataflowSamplerTypes::FStorageType & OutSampler) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135749)

<a id="sym-135757"></a>

## FDataflowMultiInputSamplerNodeBase::PostSerialize

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 27 · prototype

```
void FDataflowMultiInputSamplerNodeBase::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0136.md#sym-135745)

<a id="sym-135758"></a>

## FDataflowMultiInputSamplerNodeBase::AddPins

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowMultiInputSamplerNodeBase::AddPins()
```

[Разбор связанной реализации](symbols-0136.md#sym-135742)

<a id="sym-135759"></a>

## FDataflowMultiInputSamplerNodeBase::CanAddPin

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 37 · prototype

```
bool FDataflowMultiInputSamplerNodeBase::CanAddPin() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135740)

<a id="sym-135760"></a>

## FDataflowMultiInputSamplerNodeBase::CanRemovePin

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 38 · prototype

```
bool FDataflowMultiInputSamplerNodeBase::CanRemovePin() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135741)

<a id="sym-135761"></a>

## FDataflowMultiInputSamplerNodeBase::GetPinsToRemove

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 39 · prototype

```
TArray<UE::Dataflow::FPin> FDataflowMultiInputSamplerNodeBase::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135743)

<a id="sym-135762"></a>

## FDataflowMultiInputSamplerNodeBase::OnPinRemoved

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 40 · prototype

```
void FDataflowMultiInputSamplerNodeBase::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0136.md#sym-135744)

<a id="sym-135763"></a>

## FDataflowMultiInputSamplerNodeBase::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 41 · prototype

```
void FDataflowMultiInputSamplerNodeBase::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135750)

<a id="sym-135764"></a>

## FDataflowMultiInputSamplerNodeBase::GetConnectionReference

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerMultiInput.h, строка 42 · prototype

```
UE::Dataflow::TConnectionReference<FDataflowSamplerTypes> FDataflowMultiInputSamplerNodeBase::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135746)

<a id="sym-135765"></a>

## FSamplerRangeDataflowNode::FSamplerRangeDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerRangeNode.cpp, строка 14 · function

```
FSamplerRangeDataflowNode::FSamplerRangeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 14–28

```
15 Инициализирует — : FDataflowNode(InParam, InGuid)
17 Объявляет — static const FName MainTypeGroup("Main");
19 Вызывает RegisterInputConnection(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
22 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
25 Вызывает RegisterOutputConnection(&NumSamplePoints)
26 Вызывает RegisterOutputConnection(&MinSampledValue)
27 Вызывает RegisterOutputConnection(&MaxSampledValue)
```

<a id="sym-135766"></a>

## FSamplerRangeDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerRangeNode.cpp, строка 30 · function

```
void FSamplerRangeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 30–109

```
32 Если (Out->IsA(&NumSamplePoints) || Out->IsA(&MinSampledValue) || Out->IsA(&MaxSampledValue))
34   Объявляет — float MinValue = 0.0;
35   Объявляет — float MaxValue = 0.0;
36   Объявляет — int32 NumPoints = 0;
38   Объявляет — const FDataflowFloatSampler* InFloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>();
39   Объявляет — const FDataflowVectorSampler* InVectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>();
41   Объявляет — FBox RenderBounds;
42   Если (InFloatSampler)
44     Записывает в RenderBounds значение InFloatSampler->GetRenderBounds()
46   Иначе
46     Если (InVectorSampler)
48       Записывает в RenderBounds значение InVectorSampler->GetRenderBounds()
51   Объявляет — FVector Extent = RenderBounds.GetExtent();
52   Если ((Extent.X > 0.0 && Extent.Y > 0.0 && Extent.Z >= 0.0) || (Extent.X >= 0.0 && Extent.Y > 0.0 && Extent.Z > 0.0) || (Extent.X > 0.0 && Extent.Y >= 0.0 && Extent.Z > 0.0))
56     Объявляет — FDataflowPoints Points;
57     Объявляет — GeometryCollection::Facades::FPointsFacade PointsFacade = Points.GetPointsFacade();
59     Если (PointsFacade.GeneratePointsInBox(RenderBounds, PointSeparation))
61       Записывает в NumPoints значение PointsFacade.GetNumPoints()
62       Если (NumPoints > 0)
64         Объявляет — TArray<FVector3f> SamplePoints = PointsFacade.GetPointsAsFloatArray();
66         Если (InFloatSampler)
68           Объявляет — TArray<float> SampledValues;
69           Вызывает SampledValues.Init(0.0, NumPoints)
71           Вызывает InFloatSampler->Sample(SamplePoints, SampledValues)
73           Вызывает UE::Dataflow::Utils::GetMinMaxInArray(SampledValues, MinValue, MaxValue)
75         Иначе
75           Если (InVectorSampler)
77             Объявляет — TArray<FVector3f> SampledValues;
78             Вызывает SampledValues.Init(FVector3f::ZeroVector, NumPoints)
80             Вызывает InVectorSampler->Sample(SamplePoints, SampledValues)
82             Объявляет — TArray<float> SampledVectorLengths;
83             Вызывает SampledVectorLengths.Init(0.0, NumPoints)
84             Цикл — for (int32 Idx = 0; Idx < NumPoints; ++Idx)
86               Записывает в SampledVectorLengths[Idx] значение SampledValues[Idx].Length()
89             Вызывает UE::Dataflow::Utils::GetMinMaxInArray(SampledVectorLengths, MinValue, MaxValue)
92         Вызывает SetValue(Context, NumPoints, &NumSamplePoints)
93         Вызывает SetValue(Context, MinValue, &MinSampledValue)
94         Вызывает SetValue(Context, MaxValue, &MaxSampledValue)
96         Завершает вызов без значения
101   Вызывает SetValue(Context, NumPoints, &NumSamplePoints)
102   Вызывает SetValue(Context, MinValue, &MinSampledValue)
103   Вызывает SetValue(Context, MaxValue, &MaxSampledValue)
105 Иначе
105   Если (Out->IsA(&Sampler))
107     Вызывает SafeForwardInput(Context, &Sampler, &Sampler)
```

<a id="sym-135767"></a>

## FSamplerRangeDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerRangeNode.h, строка 43 · prototype

```
void FSamplerRangeDataflowNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135766)

<a id="sym-135768"></a>

## FSamplerRangeDataflowNode::FSamplerRangeDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerRangeNode.h, строка 46 · prototype

```
FSamplerRangeDataflowNode::FSamplerRangeDataflowNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135765)

<a id="sym-135769"></a>

## FDataflowSamplerToImageNode::FDataflowSamplerToImageNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerToImageNode.cpp, строка 7 · function

```
FDataflowSamplerToImageNode::FDataflowSamplerToImageNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 7–12

```
8 Инициализирует — : FDataflowNode(InParam, InGuid)
10 Вызывает RegisterInputConnection(&Sampler)
11 Вызывает RegisterOutputConnection(&Image)
```

<a id="sym-135770"></a>

## UE::DataflowSamplerToImage::Private::GetPointsOnSlicePlane

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerToImageNode.cpp, строка 16 · function

```
void UE::DataflowSamplerToImage::Private::GetPointsOnSlicePlane(const FVector & InCenter,const FVector & InExtent,const EDataflowSlicePlaneOrientation & InPlaneOrientation,const EDataflowImageResolution & InResolution,const float InOffset,TArray<FVector> & OutPoints)
```

AST · строки 16–76

```
18 Объявляет — const int32 NumberOfPoints = static_cast<int32>(InResolution);
20 Если (NumberOfPoints > 1)
22   Вызывает OutPoints.Reserve(NumberOfPoints * NumberOfPoints)
23   Вызывает OutPoints.SetNumUninitialized(NumberOfPoints * NumberOfPoints)
25   Объявляет — const double PointDistanceX = InExtent.X / double(NumberOfPoints - 1);
26   Объявляет — const double PointDistanceY = InExtent.Y / double(NumberOfPoints - 1);
27   Объявляет — const double PointDistanceZ = InExtent.Z / double(NumberOfPoints - 1);
29   Объявляет — FVector Min = InCenter - 0.5 * InExtent;
30   Объявляет — FVector Max = InCenter + 0.5 * InExtent;
32   Объявляет — float X, Y, Z;
33   Если (InPlaneOrientation == EDataflowSlicePlaneOrientation::XYPlane)
35     Цикл — for (int32 IdxX = 0; IdxX < NumberOfPoints; ++IdxX)
37       Цикл — for (int32 IdxY = 0; IdxY < NumberOfPoints; ++IdxY)
39         Записывает в X значение Min.X + float(IdxX) * PointDistanceX
40         Записывает в Y значение Min.Y + float(IdxY) * PointDistanceY
41         Записывает в Z значение InCenter.Z + InOffset * 0.5 * InExtent.Z
43         Записывает в OutPoints[IdxY + NumberOfPoints * IdxX] значение FVector(X, Y, Z)
47   Иначе
47     Если (InPlaneOrientation == EDataflowSlicePlaneOrientation::YZPlane)
49       Цикл — for (int32 IdxY = 0; IdxY < NumberOfPoints; ++IdxY)
51         Цикл — for (int32 IdxZ = 0; IdxZ < NumberOfPoints; ++IdxZ)
53           Записывает в X значение InCenter.X + InOffset * 0.5 * InExtent.X
54           Записывает в Y значение Min.Y + float(IdxY) * PointDistanceY
55           Записывает в Z значение Min.Z + float(IdxZ) * PointDistanceZ
57           Записывает в OutPoints[IdxZ + NumberOfPoints * IdxY] значение FVector(X, Y, Z)
61     Иначе
61       Если (InPlaneOrientation == EDataflowSlicePlaneOrientation::ZXPlane)
63         Цикл — for (int32 IdxZ = 0; IdxZ < NumberOfPoints; ++IdxZ)
65           Цикл — for (int32 IdxX = 0; IdxX < NumberOfPoints; ++IdxX)
67             Записывает в X значение Min.X + float(IdxX) * PointDistanceX
68             Записывает в Y значение InCenter.Y + InOffset * 0.5 * InExtent.Y
69             Записывает в Z значение Min.Z + float(IdxZ) * PointDistanceZ
71             Записывает в OutPoints[IdxX + NumberOfPoints * IdxZ] значение FVector(X, Y, Z)
```

<a id="sym-135771"></a>

## FDataflowSamplerToImageNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerToImageNode.cpp, строка 79 · function

```
void FDataflowSamplerToImageNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 79–148

```
81 Если (Out->IsA(&Image))
83   Объявляет — const int32 NumberOfPixels = static_cast<int32>(Resolution);
85   Объявляет — TArray<FVector> SamplePoints;
86   Вызывает UE::DataflowSamplerToImage::Private::GetPointsOnSlicePlane(Center, Extent, Plane, Resolution, Offset, SamplePoints)
88   Если (SamplePoints.Num() == NumberOfPixels * NumberOfPixels)
90     Если (const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet<FDataflowFloatSampler>())
92       Объявляет — TArray<float> SampledValues;
93       Вызывает SampledValues.Init(0.f, SamplePoints.Num())
95       Вызывает FloatSampler->Sample(TArray<FVector3f>(SamplePoints), SampledValues)
97       Объявляет — TArray64<float> Pixels;
98       Вызывает Pixels.Init(0.f, NumberOfPixels * NumberOfPixels)
100       Объявляет — int32 Idx = 0;
101       Перебор — for (float& Pixel : Pixels)
103         Записывает в Pixel значение SampledValues[Idx++]
106       Объявляет — FDataflowImage OutImage;
107       Вызывает OutImage.CreateR32F(Resolution, Pixels)
109       Вызывает SetValue(Context, MoveTemp(OutImage), &Image)
110       Завершает вызов без значения
112     Иначе
112       Если (const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>())
114         Объявляет — TArray<FVector3f> SampledValues;
115         Вызывает SampledValues.Init(FVector3f::ZeroVector, SamplePoints.Num())
117         Вызывает VectorSampler->Sample(TArray<FVector3f>(SamplePoints), SampledValues)
119         Объявляет — TArray64<FVector4f> Pixels;
120         Вызывает Pixels.Init(FVector4f(0.f, 0.f, 0.f, 1.f), NumberOfPixels * NumberOfPixels)
122         Объявляет — int32 Idx = 0;
123         Перебор — for (FVector4f& Pixel : Pixels)
125           Объявляет — FVector3f SampledVector = SampledValues[Idx++];
127           Если (bNormalize)
129             Вызывает SampledVector.Normalize()
130             Записывает в SampledVector значение 0.5f * (SampledVector + FVector3f(1.f, 1.f, 1.f))
133           Объявляет — FLinearColor LinearColor = FLinearColor(SampledVector.X, SampledVector.Y, SampledVector.Z);
135           Записывает в Pixel значение FVector4f(LinearColor.R, LinearColor.G, LinearColor.B, 1.f)
138         Объявляет — FDataflowImage OutImage;
139         Вызывает OutImage.CreateRGBA32F(Resolution, Pixels)
141         Вызывает SetValue(Context, MoveTemp(OutImage), &Image)
142         Завершает вызов без значения
146   Вызывает SetValue(Context, FDataflowImage(), &Image)
```

<a id="sym-135772"></a>

## FDataflowSamplerToImageNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerToImageNode.h, строка 69 · prototype

```
void FDataflowSamplerToImageNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135771)

<a id="sym-135773"></a>

## UE::Dataflow::RegisterSamplerTypes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 50 · function

```
void UE::Dataflow::RegisterSamplerTypes()
```

Передаёт управление UE_DATAFLOW_REGISTER_ANYTYPE с аргументами FDataflowSamplerTypes. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FDataflowSamplerTypes)
```

<a id="sym-135774"></a>

## UE::Dataflow::RegisterSamplerNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 58 · function

```
void UE::Dataflow::RegisterSamplerNodes()
```

AST · строки 58–116

```
60 Объявляет — static const FLinearColor CDefaultNodeBodyTintColor = FLinearColor(0.f, 0.f, 0.f, 0.5f);
61 Объявляет — static const float CDefaultWireThickness = 2.f;
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowLinearGradientFloatSamplerNode)
64 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowLinearGradientFromBoxFloatSamplerNode)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRadialGradientFloatSamplerNode)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAbsSamplerNode)
68 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowAddSamplerNode)
69 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowClampFloatSamplerNode)
70 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowfBmFloatSamplerNode)
71 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowfBmVectorSamplerNode)
72 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMaxSamplerNode)
73 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMinSamplerNode)
74 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMultiplySamplerNode)
75 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowNegateSamplerNode)
76 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowNormalizeSamplerNode)
77 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowOneMinusFloatSamplerNode)
78 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPerlinNoiseFloatSamplerNode)
79 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowPerlinNoiseVectorSamplerNode)
80 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRandomFloatSamplerNode)
81 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRandomVectorSamplerNode)
82 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowRemapFloatSamplerNode)
83 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowScaleVectorSamplerNode)
84 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSignSamplerNode)
85 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTransformFloatSamplerNode)
86 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTurbulenceFloatSamplerNode)
87 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowUniformFloatSamplerNode)
88 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowUniformVectorSamplerNode)
89 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowCombineFloatSamplerNode)
90 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowLerpSamplerNode)
91 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSplitVectorSamplerNode)
92 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowDistanceFromPlaneFloatSamplerNode)
93 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMeshFloatSamplerNode)
94 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowMeshVectorSamplerNode)
95 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTextureVectorSamplerNode)
96 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSamplerToImageNode)
97 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowColorRampSamplerNode)
98 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowDistanceFromSphereFloatSamplerNode)
99 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowDistanceFromBoxFloatSamplerNode)
100 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSLerpSamplerNode)
101 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTilingSamplerNode)
102 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorLengthSamplerNode)
103 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowModuloFloatSamplerNode)
104 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowModuloVectorSamplerNode)
105 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowStepFloatSamplerNode)
106 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowStepVectorSamplerNode)
107 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSmoothStepFloatSamplerNode)
108 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowSmoothStepVectorSamplerNode)
109 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FSamplerRangeDataflowNode)
110 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowVectorDeviationSamplerNode)
111 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowElectricFieldVectorSamplerNode)
113 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Samplers", FLinearColor(1.f, 0.f, 0.93f), CDefaultNodeBodyTintColor)
114 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowFloatSampler", FLinearColor(1.f, 0.3f, 0.95f), CDefaultWireThickness)
115 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FDataflowVectorSampler", FLinearColor(0.4f, 0.f, 0.35f), CDefaultWireThickness)
```

<a id="sym-135775"></a>

## FDataflowFloatSampler::FDataflowFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 119 · function

```
FDataflowFloatSampler::FDataflowFloatSampler(const TSharedPtr<const FDataflowFloatSamplerBase> & InImpl)
```

AST · строки 119–122

```
120 Инициализирует — : Impl(InImpl)
121 Пустое тело функции.
```

<a id="sym-135776"></a>

## FDataflowFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 124 · function

```
void FDataflowFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 124–130

```
126 Если (Impl)
128   Вызывает Impl->Sample(Positions, OutValues)
```

<a id="sym-135777"></a>

## FDataflowFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 131 · function

```
FBox FDataflowFloatSampler::GetRenderBounds() const
```

AST · строки 131–138

```
133 Если (Impl)
135   Возвращает Impl->GetRenderBounds()
137 Возвращает FDataflowFloatSamplerBase::GetRenderBounds()
```

<a id="sym-135778"></a>

## FDataflowVectorSampler::FDataflowVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 142 · function

```
FDataflowVectorSampler::FDataflowVectorSampler(const TSharedPtr<const FDataflowVectorSamplerBase> & InImpl)
```

AST · строки 142–145

```
143 Инициализирует — : Impl(InImpl)
144 Пустое тело функции.
```

<a id="sym-135779"></a>

## FDataflowVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 147 · function

```
void FDataflowVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 147–153

```
149 Если (Impl)
151   Вызывает Impl->Sample(Positions, OutValues)
```

<a id="sym-135780"></a>

## FDataflowVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSamplerTypes.cpp, строка 155 · function

```
FBox FDataflowVectorSampler::GetRenderBounds() const
```

AST · строки 155–162

```
157 Если (Impl)
159   Возвращает Impl->GetRenderBounds()
161 Возвращает FDataflowVectorSamplerBase::GetRenderBounds()
```

<a id="sym-135781"></a>

## FDataflowScaleVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.cpp, строка 7 · function

```
FBox FDataflowScaleVectorSampler::GetRenderBounds() const
```

AST · строки 7–27

```
9 Объявляет — FBox RenderBounds = FBox(ForceInit);
11 Если (VectorSampler.IsValid() || FloatSampler.IsValid())
13   Если (VectorSampler.IsValid())
15     Обновляет RenderBounds операцией += с VectorSampler->GetRenderBounds()
18   Если (FloatSampler.IsValid())
20     Обновляет RenderBounds операцией += с FloatSampler->GetRenderBounds()
23   Возвращает RenderBounds
26 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135782"></a>

## FDataflowScaleVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.cpp, строка 29 · function

```
void FDataflowScaleVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 29–55

```
31 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num())
33   Вызывает VectorSampler->Sample(Positions, OutValues)
35   Если (FloatSampler.IsValid())
37     Объявляет — TArray<float> OutValueFromFloatSampler;
38     Вызывает OutValueFromFloatSampler.SetNumUninitialized(OutValues.Num())
40     Вызывает FloatSampler->Sample(Positions, OutValueFromFloatSampler)
42     Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
44       Обновляет OutValues[Idx] операцией *= с OutValueFromFloatSampler[Idx]
48 Иначе
50   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
52     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135783"></a>

## FDataflowScaleVectorSamplerNode::FDataflowScaleVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.cpp, строка 57 · function

```
FDataflowScaleVectorSamplerNode::FDataflowScaleVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 57–63

```
58 Инициализирует — : FDataflowNode(InParam, InGuid)
60 Вызывает RegisterInputConnection(&VectorSampler)
61 Вызывает RegisterInputConnection(&FloatSampler)
62 Вызывает RegisterOutputConnection(&VectorSampler, &VectorSampler)
```

<a id="sym-135784"></a>

## FDataflowScaleVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.cpp, строка 65 · function

```
void FDataflowScaleVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 65–81

```
67 Если (Out->IsA(&VectorSampler))
69   Объявляет — const FDataflowFloatSampler& InFloatSampler = GetValue(Context, &FloatSampler);
70   Объявляет — const FDataflowVectorSampler& InVectorSampler = GetValue(Context, &VectorSampler);
72   Объявляет — TSharedRef<FDataflowScaleVectorSampler> Impl = MakeShared<FDataflowScaleVectorSampler>();
74   Записывает в Impl->FloatSampler значение InFloatSampler.GetImpl()
75   Записывает в Impl->VectorSampler значение InVectorSampler.GetImpl()
77   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
79   Вызывает SetValue(Context, OutSampler, &VectorSampler)
```

<a id="sym-135785"></a>

## FDataflowScaleVectorSampler::~FDataflowScaleVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.h, строка 15 · prototype

```
FDataflowScaleVectorSampler::~FDataflowScaleVectorSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135786"></a>

## FDataflowScaleVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.h, строка 16 · prototype

```
void FDataflowScaleVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135782)

<a id="sym-135787"></a>

## FDataflowScaleVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.h, строка 17 · prototype

```
FBox FDataflowScaleVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135781)

<a id="sym-135788"></a>

## FDataflowScaleVectorSamplerNode::FDataflowScaleVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.h, строка 37 · prototype

```
FDataflowScaleVectorSamplerNode::FDataflowScaleVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135783)

<a id="sym-135789"></a>

## FDataflowScaleVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowScaleSamplerNode.h, строка 46 · prototype

```
void FDataflowScaleVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135784)

<a id="sym-135790"></a>

## FDataflowSignFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.cpp, строка 7 · function

```
FBox FDataflowSignFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (Sampler.IsValid())
11   Возвращает Sampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135791"></a>

## FDataflowSignFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.cpp, строка 17 · function

```
void FDataflowSignFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<float> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение FMath::Sign(OutValueFromInputSampler[Idx])
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135792"></a>

## FDataflowSignVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.cpp, строка 40 · function

```
FBox FDataflowSignVectorSampler::GetRenderBounds() const
```

AST · строки 40–48

```
42 Если (Sampler.IsValid())
44   Возвращает Sampler->GetRenderBounds()
47 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135793"></a>

## FDataflowSignVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.cpp, строка 50 · function

```
void FDataflowSignVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 50–73

```
52 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
54   Объявляет — TArray<FVector3f> OutValueFromInputSampler;
55   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
57   Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
59   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
61     Записывает в OutValues[Idx] значение FVector3f(FMath::Sign(OutValueFromInputSampler[Idx].X), FMath::Sign(OutValueFromInputSampler[Idx].Y), FMath::Sign(OutValueFromInputSampler[Idx].Z))
66 Иначе
68   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
70     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135794"></a>

## FDataflowSignSamplerNode::FDataflowSignSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.cpp, строка 75 · function

```
FDataflowSignSamplerNode::FDataflowSignSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 75–85

```
76 Инициализирует — : FDataflowNode(InParam, InGuid)
78 Объявляет — static const FName MainTypeGroup("Main");
80 Вызывает RegisterInputConnection(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
82 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-135795"></a>

## FDataflowSignSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.cpp, строка 87 · function

```
void FDataflowSignSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 87–119

```
89 Если (Out->IsA(&Sampler))
91   Объявляет — const FDataflowFloatSampler* FloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>();
92   Если (FloatSampler)
94     Объявляет — TSharedRef<FDataflowSignFloatSampler> Impl = MakeShared<FDataflowSignFloatSampler>();
96     Записывает в Impl->Sampler значение FloatSampler->GetImpl()
98     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
100     Вызывает SetValue(Context, OutSampler, &Sampler)
101     Завершает вызов без значения
104   Объявляет — const FDataflowVectorSampler* VectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>();
105   Если (VectorSampler)
107     Объявляет — TSharedRef<FDataflowSignVectorSampler> Impl = MakeShared<FDataflowSignVectorSampler>();
109     Записывает в Impl->Sampler значение VectorSampler->GetImpl()
111     Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
113     Вызывает SetValue(Context, OutSampler, &Sampler)
114     Завершает вызов без значения
117   Вызывает SafeForwardInput(Context, &Sampler, &Sampler)
```

<a id="sym-135796"></a>

## FDataflowSignFloatSampler::~FDataflowSignFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 18 · prototype

```
FDataflowSignFloatSampler::~FDataflowSignFloatSampler()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135797"></a>

## FDataflowSignFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 19 · prototype

```
void FDataflowSignFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135791)

<a id="sym-135798"></a>

## FDataflowSignFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 20 · prototype

```
FBox FDataflowSignFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135790)

<a id="sym-135799"></a>

## FDataflowSignVectorSampler::~FDataflowSignVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 32 · prototype

```
FDataflowSignVectorSampler::~FDataflowSignVectorSampler()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135800"></a>

## FDataflowSignVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 33 · prototype

```
void FDataflowSignVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135793)

<a id="sym-135801"></a>

## FDataflowSignVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 34 · prototype

```
FBox FDataflowSignVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135792)

<a id="sym-135802"></a>

## FDataflowSignSamplerNode::FDataflowSignSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 51 · prototype

```
FDataflowSignSamplerNode::FDataflowSignSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135794)

<a id="sym-135803"></a>

## FDataflowSignSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSignSamplerNode.h, строка 57 · prototype

```
void FDataflowSignSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135795)

<a id="sym-135804"></a>

## FDataflowSmoothStepFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 7 · function

```
FBox FDataflowSmoothStepFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (FloatSampler.IsValid())
11   Возвращает FloatSampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135805"></a>

## UE::Dataflow::SmoothStepSampler::Private::SmoothStep

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 29 · function

```
double UE::Dataflow::SmoothStepSampler::Private::SmoothStep(const double InValue,const double InMinValue,const double InMaxValue,const double InValueA,const double InValueB)
```

AST · строки 29–54

```
31 Объявляет — double ReturnValue = 0.0;
33 Если (InMaxValue > InMinValue)
35   Если (InValue <= InMinValue)
37     Записывает в ReturnValue значение InValueA
39   Иначе
39     Если (InValue >= InMaxValue)
41       Записывает в ReturnValue значение InValueB
43     Иначе
43       Если (InValueB > InValueA)
45         Записывает в ReturnValue значение (InValueB - InValueA) * FMath::SmoothStep(InMinValue, InMaxValue, InValue) + InValueA
47       Иначе
47         Если (InValueA > InValueB)
49           Записывает в ReturnValue значение (InValueA - InValueB) * FMath::SmoothStep(InMinValue, InMaxValue, InValue) + InValueB
53 Возвращает ReturnValue
```

<a id="sym-135806"></a>

## FDataflowSmoothStepFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 57 · function

```
void FDataflowSmoothStepFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 57–79

```
59 Если (FloatSampler.IsValid() && Positions.Num() == OutValues.Num())
61   Вызывает FloatSampler->Sample(Positions, OutValues)
63   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
65     Записывает в OutValues[Idx] значение UE::Dataflow::SmoothStepSampler::Private::SmoothStep(OutValues[Idx], MinValue, MaxValue, ValueA, ValueB)
72 Иначе
74   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
76     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135807"></a>

## FDataflowSmoothStepFloatSamplerNode::FDataflowSmoothStepFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 81 · function

```
FDataflowSmoothStepFloatSamplerNode::FDataflowSmoothStepFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 81–91

```
82 Инициализирует — : FDataflowNode(InParam, InGuid)
84 Вызывает RegisterInputConnection(&Sampler)
85 Вызывает RegisterInputConnection(&SmoothStepSampler.MinValue, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, MinValue))
86 Вызывает RegisterInputConnection(&SmoothStepSampler.MaxValue, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, MaxValue))
87 Вызывает RegisterInputConnection(&SmoothStepSampler.ValueA, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, ValueA))
88 Вызывает RegisterInputConnection(&SmoothStepSampler.ValueB, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, ValueB))
90 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135808"></a>

## FDataflowSmoothStepFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 93 · function

```
void FDataflowSmoothStepFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 93–112

```
95 Если (Out->IsA(&Sampler))
97   Объявляет — const FDataflowFloatSampler& InFloatSampler = GetValue(Context, &Sampler);
99   Объявляет — TSharedRef<FDataflowSmoothStepFloatSampler> Impl = MakeShared<FDataflowSmoothStepFloatSampler>();
101   Записывает в Impl->MinValue значение GetValue(Context, &SmoothStepSampler.MinValue)
102   Записывает в Impl->MaxValue значение GetValue(Context, &SmoothStepSampler.MaxValue)
103   Записывает в Impl->ValueA значение GetValue(Context, &SmoothStepSampler.ValueA)
104   Записывает в Impl->ValueB значение GetValue(Context, &SmoothStepSampler.ValueB)
106   Записывает в Impl->FloatSampler значение InFloatSampler.GetImpl()
109   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
110   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135809"></a>

## FDataflowSmoothStepVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 114 · function

```
FBox FDataflowSmoothStepVectorSampler::GetRenderBounds() const
```

AST · строки 114–122

```
116 Если (VectorSampler.IsValid())
118   Возвращает VectorSampler->GetRenderBounds()
121 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135810"></a>

## FDataflowSmoothStepVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 124 · function

```
void FDataflowSmoothStepVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 124–162

```
126 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num())
128   Вызывает VectorSampler->Sample(Positions, OutValues)
130   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
132     Объявляет — double X, Y, Z;
134     Записывает в X значение UE::Dataflow::SmoothStepSampler::Private::SmoothStep(OutValues[Idx].X, MinValue.X, MaxValue.X, ValueA.X, ValueB.X)
140     Записывает в Y значение UE::Dataflow::SmoothStepSampler::Private::SmoothStep(OutValues[Idx].Y, MinValue.Y, MaxValue.Y, ValueA.Y, ValueB.Y)
146     Записывает в Z значение UE::Dataflow::SmoothStepSampler::Private::SmoothStep(OutValues[Idx].Z, MinValue.Z, MaxValue.Z, ValueA.Z, ValueB.Z)
152     Записывает в OutValues[Idx] значение FVector3f(FVector(X, Y, Z))
155 Иначе
157   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
159     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135811"></a>

## FDataflowSmoothStepVectorSamplerNode::FDataflowSmoothStepVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 164 · function

```
FDataflowSmoothStepVectorSamplerNode::FDataflowSmoothStepVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 164–174

```
165 Инициализирует — : FDataflowNode(InParam, InGuid)
167 Вызывает RegisterInputConnection(&Sampler)
168 Вызывает RegisterInputConnection(&SmoothStepSampler.MinValue, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, MinValue))
169 Вызывает RegisterInputConnection(&SmoothStepSampler.MaxValue, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, MaxValue))
170 Вызывает RegisterInputConnection(&SmoothStepSampler.ValueA, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, ValueA))
171 Вызывает RegisterInputConnection(&SmoothStepSampler.ValueB, GET_MEMBER_NAME_CHECKED(FDataflowSmoothStepFloatSampler, ValueB))
173 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135812"></a>

## FDataflowSmoothStepVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.cpp, строка 176 · function

```
void FDataflowSmoothStepVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 176–194

```
178 Если (Out->IsA(&Sampler))
180   Объявляет — const FDataflowVectorSampler& InVectorSampler = GetValue(Context, &Sampler);
182   Объявляет — TSharedRef<FDataflowSmoothStepVectorSampler> Impl = MakeShared<FDataflowSmoothStepVectorSampler>();
184   Записывает в Impl->MinValue значение GetValue(Context, &SmoothStepSampler.MinValue)
185   Записывает в Impl->MaxValue значение GetValue(Context, &SmoothStepSampler.MaxValue)
186   Записывает в Impl->ValueA значение GetValue(Context, &SmoothStepSampler.ValueA)
187   Записывает в Impl->ValueB значение GetValue(Context, &SmoothStepSampler.ValueB)
189   Записывает в Impl->VectorSampler значение InVectorSampler.GetImpl()
191   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
192   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135813"></a>

## FDataflowSmoothStepFloatSampler::~FDataflowSmoothStepFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 15 · prototype

```
FDataflowSmoothStepFloatSampler::~FDataflowSmoothStepFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135814"></a>

## FDataflowSmoothStepFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 16 · prototype

```
void FDataflowSmoothStepFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135806)

<a id="sym-135815"></a>

## FDataflowSmoothStepFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 17 · prototype

```
FBox FDataflowSmoothStepFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135804)

<a id="sym-135816"></a>

## FDataflowSmoothStepFloatSamplerNode::FDataflowSmoothStepFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 55 · prototype

```
FDataflowSmoothStepFloatSamplerNode::FDataflowSmoothStepFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135807)

<a id="sym-135817"></a>

## FDataflowSmoothStepFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 64 · prototype

```
void FDataflowSmoothStepFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135808)

<a id="sym-135818"></a>

## FDataflowSmoothStepVectorSampler::~FDataflowSmoothStepVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 72 · prototype

```
FDataflowSmoothStepVectorSampler::~FDataflowSmoothStepVectorSampler()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135819"></a>

## FDataflowSmoothStepVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 73 · prototype

```
void FDataflowSmoothStepVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135810)

<a id="sym-135820"></a>

## FDataflowSmoothStepVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 74 · prototype

```
FBox FDataflowSmoothStepVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135809)

<a id="sym-135821"></a>

## FDataflowSmoothStepVectorSamplerNode::FDataflowSmoothStepVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 110 · prototype

```
FDataflowSmoothStepVectorSamplerNode::FDataflowSmoothStepVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135811)

<a id="sym-135822"></a>

## FDataflowSmoothStepVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSmoothStepSamplerNode.h, строка 119 · prototype

```
void FDataflowSmoothStepVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135812)

<a id="sym-135823"></a>

## FDataflowVectorToFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.cpp, строка 7 · function

```
FBox FDataflowVectorToFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (VectorSampler.IsValid())
11   Возвращает VectorSampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135824"></a>

## FDataflowVectorToFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.cpp, строка 17 · function

```
void FDataflowVectorToFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–31

```
19 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num() && ElementIndex >= 0 && ElementIndex <= 2)
21   Объявляет — TArray<FVector3f> OutValueFromVectorSampler;
22   Вызывает OutValueFromVectorSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает VectorSampler->Sample(Positions, OutValueFromVectorSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение OutValueFromVectorSampler[Idx][ElementIndex]
```

<a id="sym-135825"></a>

## FDataflowSplitVectorSamplerNode::FDataflowSplitVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.cpp, строка 33 · function

```
FDataflowSplitVectorSamplerNode::FDataflowSplitVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 33–40

```
34 Инициализирует — : FDataflowNode(InParam, InGuid)
36 Вызывает RegisterInputConnection(&Sampler)
37 Вызывает RegisterOutputConnection(&SamplerX)
38 Вызывает RegisterOutputConnection(&SamplerY)
39 Вызывает RegisterOutputConnection(&SamplerZ)
```

<a id="sym-135826"></a>

## FDataflowSplitVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.cpp, строка 42 · function

```
void FDataflowSplitVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 42–83

```
44 Если (Out->IsA(&SamplerX))
46   Объявляет — const FDataflowVectorSampler& InSampler = GetValue(Context, &Sampler);
48   Объявляет — TSharedRef<FDataflowVectorToFloatSampler> Impl = MakeShared<FDataflowVectorToFloatSampler>();
50   Записывает в Impl->VectorSampler значение InSampler.GetImpl()
51   Записывает в Impl->ElementIndex значение 0
53   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
55   Вызывает SetValue(Context, OutSampler, &SamplerX)
57 Иначе
57   Если (Out->IsA(&SamplerY))
59     Объявляет — const FDataflowVectorSampler& InSampler = GetValue(Context, &Sampler);
61     Объявляет — TSharedRef<FDataflowVectorToFloatSampler> Impl = MakeShared<FDataflowVectorToFloatSampler>();
63     Записывает в Impl->VectorSampler значение InSampler.GetImpl()
64     Записывает в Impl->ElementIndex значение 1
66     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
68     Вызывает SetValue(Context, OutSampler, &SamplerY)
70   Иначе
70     Если (Out->IsA(&SamplerZ))
72       Объявляет — const FDataflowVectorSampler& InSampler = GetValue(Context, &Sampler);
74       Объявляет — TSharedRef<FDataflowVectorToFloatSampler> Impl = MakeShared<FDataflowVectorToFloatSampler>();
76       Записывает в Impl->VectorSampler значение InSampler.GetImpl()
77       Записывает в Impl->ElementIndex значение 2
79       Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
81       Вызывает SetValue(Context, OutSampler, &SamplerZ)
```

<a id="sym-135827"></a>

## FDataflowVectorToFloatSampler::~FDataflowVectorToFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.h, строка 15 · prototype

```
FDataflowVectorToFloatSampler::~FDataflowVectorToFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135828"></a>

## FDataflowVectorToFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.h, строка 16 · prototype

```
void FDataflowVectorToFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135824)

<a id="sym-135829"></a>

## FDataflowVectorToFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.h, строка 17 · prototype

```
FBox FDataflowVectorToFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135823)

<a id="sym-135830"></a>

## FDataflowSplitVectorSamplerNode::FDataflowSplitVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.h, строка 41 · prototype

```
FDataflowSplitVectorSamplerNode::FDataflowSplitVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135825)

<a id="sym-135831"></a>

## FDataflowSplitVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowSplitSamplerNode.h, строка 56 · prototype

```
void FDataflowSplitVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135826)

<a id="sym-135832"></a>

## FDataflowStepFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 7 · function

```
FBox FDataflowStepFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (FloatSampler.IsValid())
11   Возвращает FloatSampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135833"></a>

## FDataflowStepFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 17 · function

```
void FDataflowStepFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–42

```
19 Если (FloatSampler.IsValid() && Positions.Num() == OutValues.Num())
21   Вызывает FloatSampler->Sample(Positions, OutValues)
23   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
25     Если (OutValues[Idx] < Step)
27       Записывает в OutValues[Idx] значение ValueA
29     Иначе
31       Записывает в OutValues[Idx] значение ValueB
35 Иначе
37   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
39     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135834"></a>

## FDataflowStepFloatSamplerNode::FDataflowStepFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 44 · function

```
FDataflowStepFloatSamplerNode::FDataflowStepFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 44–53

```
45 Инициализирует — : FDataflowNode(InParam, InGuid)
47 Вызывает RegisterInputConnection(&Sampler)
48 Вызывает RegisterInputConnection(&StepSampler.Step, GET_MEMBER_NAME_CHECKED(FDataflowStepFloatSampler, Step))
49 Вызывает RegisterInputConnection(&StepSampler.ValueA, GET_MEMBER_NAME_CHECKED(FDataflowStepFloatSampler, ValueA))
50 Вызывает RegisterInputConnection(&StepSampler.ValueB, GET_MEMBER_NAME_CHECKED(FDataflowStepFloatSampler, ValueB))
52 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135835"></a>

## FDataflowStepFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 55 · function

```
void FDataflowStepFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 55–73

```
57 Если (Out->IsA(&Sampler))
59   Объявляет — const FDataflowFloatSampler& InFloatSampler = GetValue(Context, &Sampler);
61   Объявляет — TSharedRef<FDataflowStepFloatSampler> Impl = MakeShared<FDataflowStepFloatSampler>();
63   Записывает в Impl->Step значение GetValue(Context, &StepSampler.Step)
64   Записывает в Impl->ValueA значение GetValue(Context, &StepSampler.ValueA)
65   Записывает в Impl->ValueB значение GetValue(Context, &StepSampler.ValueB)
67   Записывает в Impl->FloatSampler значение InFloatSampler.GetImpl()
70   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
71   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135836"></a>

## FDataflowStepVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 75 · function

```
FBox FDataflowStepVectorSampler::GetRenderBounds() const
```

AST · строки 75–83

```
77 Если (VectorSampler.IsValid())
79   Возвращает VectorSampler->GetRenderBounds()
82 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135837"></a>

## FDataflowStepVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 85 · function

```
void FDataflowStepVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 85–132

```
87 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num())
89   Вызывает VectorSampler->Sample(Positions, OutValues)
91   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
93     Объявляет — double X, Y, Z;
95     Если (OutValues[Idx].X < Step.X)
97       Записывает в X значение ValueA.X
99     Иначе
101       Записывает в X значение ValueB.X
104     Если (OutValues[Idx].Y < Step.Y)
106       Записывает в Y значение ValueA.Y
108     Иначе
110       Записывает в Y значение ValueB.Y
113     Если (OutValues[Idx].Z < Step.Z)
115       Записывает в Z значение ValueA.Z
117     Иначе
119       Записывает в Z значение ValueB.Z
122     Записывает в OutValues[Idx] значение FVector3f(FVector(X, Y, Z))
125 Иначе
127   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
129     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135838"></a>

## FDataflowStepVectorSamplerNode::FDataflowStepVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 134 · function

```
FDataflowStepVectorSamplerNode::FDataflowStepVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 134–143

```
135 Инициализирует — : FDataflowNode(InParam, InGuid)
137 Вызывает RegisterInputConnection(&Sampler)
138 Вызывает RegisterInputConnection(&StepSampler.Step, GET_MEMBER_NAME_CHECKED(FDataflowStepFloatSampler, Step))
139 Вызывает RegisterInputConnection(&StepSampler.ValueA, GET_MEMBER_NAME_CHECKED(FDataflowStepFloatSampler, ValueA))
140 Вызывает RegisterInputConnection(&StepSampler.ValueB, GET_MEMBER_NAME_CHECKED(FDataflowStepFloatSampler, ValueB))
142 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135839"></a>

## FDataflowStepVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.cpp, строка 145 · function

```
void FDataflowStepVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 145–162

```
147 Если (Out->IsA(&Sampler))
149   Объявляет — const FDataflowVectorSampler& InVectorSampler = GetValue(Context, &Sampler);
151   Объявляет — TSharedRef<FDataflowStepVectorSampler> Impl = MakeShared<FDataflowStepVectorSampler>();
153   Записывает в Impl->Step значение GetValue(Context, &StepSampler.Step)
154   Записывает в Impl->ValueA значение GetValue(Context, &StepSampler.ValueA)
155   Записывает в Impl->ValueB значение GetValue(Context, &StepSampler.ValueB)
157   Записывает в Impl->VectorSampler значение InVectorSampler.GetImpl()
159   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
160   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135840"></a>

## FDataflowStepFloatSampler::~FDataflowStepFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 15 · prototype

```
FDataflowStepFloatSampler::~FDataflowStepFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135841"></a>

## FDataflowStepFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 16 · prototype

```
void FDataflowStepFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135833)

<a id="sym-135842"></a>

## FDataflowStepFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 17 · prototype

```
FBox FDataflowStepFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135832)

<a id="sym-135843"></a>

## FDataflowStepFloatSamplerNode::FDataflowStepFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 49 · prototype

```
FDataflowStepFloatSamplerNode::FDataflowStepFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135834)

<a id="sym-135844"></a>

## FDataflowStepFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 58 · prototype

```
void FDataflowStepFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135835)

<a id="sym-135845"></a>

## FDataflowStepVectorSampler::~FDataflowStepVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 66 · prototype

```
FDataflowStepVectorSampler::~FDataflowStepVectorSampler()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135846"></a>

## FDataflowStepVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 67 · prototype

```
void FDataflowStepVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135837)

<a id="sym-135847"></a>

## FDataflowStepVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 68 · prototype

```
FBox FDataflowStepVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135836)

<a id="sym-135848"></a>

## FDataflowStepVectorSamplerNode::FDataflowStepVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 99 · prototype

```
FDataflowStepVectorSamplerNode::FDataflowStepVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135838)

<a id="sym-135849"></a>

## FDataflowStepVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowStepSamplerNode.h, строка 108 · prototype

```
void FDataflowStepVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135839)

<a id="sym-135850"></a>

## UE::Dataflow::Samplers::Private::GetImageFromTexture2D

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.cpp, строка 22 · function

```
bool UE::Dataflow::Samplers::Private::GetImageFromTexture2D(UTexture2D & InTexture,FImage & OutImage)
```

AST · строки 22–41

```
24 Если (const FSharedImageConstRef CpuCopy = InTexture.GetCPUCopy())
26   Вызывает CpuCopy->CopyTo(OutImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
27   Возвращает true
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Если (InTexture.Source.IsValid())
32     Объявляет — FImage MipImage;
33     Если (InTexture.Source.GetMipImage(MipImage, 0))
35       Вызывает MipImage.CopyTo(OutImage, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
36       Возвращает true
40 Возвращает false
```

<a id="sym-135851"></a>

## FDataflowTextureVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.cpp, строка 45 · function

```
FBox FDataflowTextureVectorSampler::GetRenderBounds() const
```

AST · строки 45–53

```
47 Если (Sampler.IsValid())
49   Возвращает Sampler->GetRenderBounds()
52 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135852"></a>

## FDataflowTextureVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.cpp, строка 55 · function

```
void FDataflowTextureVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 55–122

```
57 Если (Texture)
59   Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
61     Объявляет — TArray<FVector3f> OutValueFromInputSampler;
62     Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
64     Вызывает Sampler->Sample(Positions, OutValueFromInputSampler)
68     Объявляет — FImage Image;
69     Объявляет — const bool bGotImage = UE::Dataflow::Samplers::Private::GetImageFromTexture2D(*Texture, Image);
70     Если (bGotImage && Image.SizeX > 0 && Image.SizeY > 0)
72       Объявляет — TArrayView64<FLinearColor> Pixels = Image.AsRGBA32F();
74       Объявляет — const int32 MaxX = Image.SizeX - 1;
75       Объявляет — const int32 MaxY = Image.SizeY - 1;
77       Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
79         Объявляет — const FVector2f UvCoord = FVector2f(OutValueFromInputSampler[Idx].X, OutValueFromInputSampler[Idx].Y);
80         Объявляет — const FVector2f NormUvCoord { FMath::Fractional(FMath::Fractional(UvCoord.X) + 1.0f), // [0,1[ FMath::Fractional(FMath::Fractional(UvCoord.Y) + 1.0f), // [0,1[ };
85         Объявляет — const FVector2f PixelCoord { NormUvCoord.X * (float)(Image.SizeX) - 0.5f, NormUvCoord.Y * (float)(Image.SizeY) - 0.5f, };
90         Объявляет — const FVector2f PixelFraction { FMath::Fractional(PixelCoord.X), FMath::Fractional(PixelCoord.Y), };
96         Объявляет — const int32 PixelX0 = FMath::Clamp(int32(PixelCoord.X), 0, MaxX);
97         Объявляет — const int32 PixelX1 = FMath::Clamp(PixelX0 + 1, 0, MaxX);
98         Объявляет — const int32 PixelY0 = FMath::Clamp(int32(PixelCoord.Y), 0, MaxY);
99         Объявляет — const int32 PixelY1 = FMath::Clamp(PixelY0 + 1, 0, MaxY);
100         Объявляет — const FLinearColor Pixel00 = Pixels[PixelX0 + PixelY0 * Image.SizeX];
101         Объявляет — const FLinearColor Pixel10 = Pixels[PixelX1 + PixelY0 * Image.SizeX];
102         Объявляет — const FLinearColor Pixel01 = Pixels[PixelX0 + PixelY1 * Image.SizeX];
103         Объявляет — const FLinearColor Pixel11 = Pixels[PixelX1 + PixelY1 * Image.SizeX];
105         Объявляет — const FLinearColor Lerp0 = FMath::Lerp(Pixel00, Pixel10, PixelFraction.X);
106         Объявляет — const FLinearColor Lerp1 = FMath::Lerp(Pixel01, Pixel11, PixelFraction.X);
108         Записывает в OutValues[Idx] значение FVector3f(FMath::Lerp(Lerp0, Lerp1, PixelFraction.Y).R, FMath::Lerp(Lerp0, Lerp1, PixelFraction.Y).G, FMath::Lerp(Lerp0, Lerp1, PixelFraction.Y).B)
115 Иначе
117   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
119     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135853"></a>

## FDataflowTextureVectorSamplerNode::FDataflowTextureVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.cpp, строка 124 · function

```
FDataflowTextureVectorSamplerNode::FDataflowTextureVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 124–130

```
125 Инициализирует — : FDataflowNode(InParam, InGuid)
127 Вызывает RegisterInputConnection(&Sampler)
128 Вызывает RegisterInputConnection(&TextureSampler.Texture, GET_MEMBER_NAME_CHECKED(FDataflowTextureVectorSampler, Texture))
129 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135854"></a>

## FDataflowTextureVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.cpp, строка 132 · function

```
void FDataflowTextureVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 132–148

```
134 Если (Out->IsA(&Sampler))
136   Объявляет — const FDataflowVectorSampler& VectorSampler = GetValue(Context, &Sampler);
138   Объявляет — TSharedRef<FDataflowTextureVectorSampler> Impl = MakeShared<FDataflowTextureVectorSampler>();
140   Записывает в Impl->Sampler значение VectorSampler.GetImpl()
142   Записывает в Impl->Texture значение GetValue(Context, &TextureSampler.Texture)
144   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
146   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135855"></a>

## FDataflowTextureVectorSampler::~FDataflowTextureVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.h, строка 17 · prototype

```
FDataflowTextureVectorSampler::~FDataflowTextureVectorSampler()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135856"></a>

## FDataflowTextureVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.h, строка 18 · prototype

```
void FDataflowTextureVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135852)

<a id="sym-135857"></a>

## FDataflowTextureVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.h, строка 19 · prototype

```
FBox FDataflowTextureVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135851)

<a id="sym-135858"></a>

## FDataflowTextureVectorSamplerNode::FDataflowTextureVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.h, строка 45 · prototype

```
FDataflowTextureVectorSamplerNode::FDataflowTextureVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135853)

<a id="sym-135859"></a>

## FDataflowTextureVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTextureSamplerNode.h, строка 54 · prototype

```
void FDataflowTextureVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135854)

<a id="sym-135860"></a>

## FDataflowTilingFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.cpp, строка 7 · function

```
FBox FDataflowTilingFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Объявляет — constexpr double Padding = 25.0;
11 Объявляет — FVector Min = Offset - TileSize - FVector(Padding);
12 Объявляет — FVector Max = Offset + 2.0 * TileSize + FVector(Padding);
14 Возвращает FBox(Min, Max)
```

<a id="sym-135861"></a>

## FDataflowTilingFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.cpp, строка 17 · function

```
void FDataflowTilingFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–44

```
19 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<FVector3f> TiledPositions;
22   Вызывает TiledPositions.SetNumUninitialized(OutValues.Num())
24   Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
26     Объявляет — FVector Position = FVector(Positions[Idx]);
27     Объявляет — FVector Min = Offset;
28     Объявляет — FVector Max = Offset + TileSize;
30     Записывает в TiledPositions[Idx] значение FVector3f(FVector(FMath::Wrap(Position.X, Min.X, Max.X), FMath::Wrap(Position.Y, Min.Y, Max.Y), FMath::Wrap(Position.Z, Min.Z, Max.Z)))
35   Вызывает Sampler->Sample(TiledPositions, OutValues)
37 Иначе
39   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
41     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135862"></a>

## FDataflowTilingVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.cpp, строка 46 · function

```
FBox FDataflowTilingVectorSampler::GetRenderBounds() const
```

AST · строки 46–54

```
48 Объявляет — constexpr double Padding = 25.0;
50 Объявляет — FVector Min = Offset - TileSize - FVector(Padding);
51 Объявляет — FVector Max = Offset + 2.0 * TileSize + FVector(Padding);
53 Возвращает FBox(Min, Max)
```

<a id="sym-135863"></a>

## FDataflowTilingVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.cpp, строка 56 · function

```
void FDataflowTilingVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 56–83

```
58 Если (Sampler.IsValid() && Positions.Num() == OutValues.Num())
60   Объявляет — TArray<FVector3f> TiledPositions;
61   Вызывает TiledPositions.SetNumUninitialized(OutValues.Num())
63   Цикл — for (int32 Idx = 0; Idx < Positions.Num(); ++Idx)
65     Объявляет — FVector Position = FVector(Positions[Idx]);
66     Объявляет — FVector Min = Offset;
67     Объявляет — FVector Max = Offset + TileSize;
69     Записывает в TiledPositions[Idx] значение FVector3f(FVector(FMath::Wrap(Position.X, Min.X, Max.X), FMath::Wrap(Position.Y, Min.Y, Max.Y), FMath::Wrap(Position.Z, Min.Z, Max.Z)))
74   Вызывает Sampler->Sample(TiledPositions, OutValues)
76 Иначе
78   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
80     Записывает в OutValues[Idx] значение FVector3f::ZeroVector
```

<a id="sym-135864"></a>

## FDataflowTilingSamplerNode::FDataflowTilingSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.cpp, строка 85 · function

```
FDataflowTilingSamplerNode::FDataflowTilingSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 85–98

```
86 Инициализирует — : FDataflowNode(InParam, InGuid)
88 Объявляет — static const FName MainTypeGroup("Main");
90 Вызывает RegisterInputConnection(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
92 Вызывает RegisterInputConnection(&Offset)
93 Вызывает RegisterInputConnection(&TileSize)
95 Вызывает RegisterOutputConnection(&Sampler) .SetPassthroughInput(&Sampler) .SetTypeDependencyGroup(MainTypeGroup)
```

<a id="sym-135865"></a>

## FDataflowTilingSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.cpp, строка 100 · function

```
void FDataflowTilingSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 100–142

```
102 Если (Out->IsA(&Sampler))
104   Объявляет — const FVector InOffset = GetValue(Context, &Offset);
105   Объявляет — const FVector InTileSize = GetValue(Context, &TileSize);
107   Объявляет — const FDataflowFloatSampler* InFloatSampler = GetValue(Context, &Sampler).TryGet <FDataflowFloatSampler>();
109   Если (InFloatSampler)
111     Объявляет — TSharedRef<FDataflowTilingFloatSampler> Impl = MakeShared<FDataflowTilingFloatSampler>();
113     Записывает в Impl->Sampler значение InFloatSampler->GetImpl()
114     Записывает в Impl->Offset значение InOffset
115     Записывает в Impl->TileSize значение InTileSize
117     Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
119     Вызывает SetValue(Context, OutSampler, &Sampler)
120     Завершает вызов без значения
123   Объявляет — const FDataflowVectorSampler* InVectorSampler = GetValue(Context, &Sampler).TryGet<FDataflowVectorSampler>();
125   Если (InVectorSampler)
127     Объявляет — TSharedRef<FDataflowTilingVectorSampler> Impl = MakeShared<FDataflowTilingVectorSampler>();
129     Записывает в Impl->Sampler значение InVectorSampler->GetImpl()
130     Записывает в Impl->Offset значение InOffset
131     Записывает в Impl->TileSize значение InTileSize
133     Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
135     Вызывает SetValue(Context, OutSampler, &Sampler)
136     Завершает вызов без значения
139   Вызывает SafeForwardInput(Context, &Sampler, &Sampler)
```

<a id="sym-135866"></a>

## FDataflowTilingFloatSampler::~FDataflowTilingFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 15 · prototype

```
FDataflowTilingFloatSampler::~FDataflowTilingFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135867"></a>

## FDataflowTilingFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 16 · prototype

```
void FDataflowTilingFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135861)

<a id="sym-135868"></a>

## FDataflowTilingFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 17 · prototype

```
FBox FDataflowTilingFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135860)

<a id="sym-135869"></a>

## FDataflowTilingVectorSampler::~FDataflowTilingVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 34 · prototype

```
FDataflowTilingVectorSampler::~FDataflowTilingVectorSampler()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135870"></a>

## FDataflowTilingVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 35 · prototype

```
void FDataflowTilingVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135863)

<a id="sym-135871"></a>

## FDataflowTilingVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 36 · prototype

```
FBox FDataflowTilingVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135862)

<a id="sym-135872"></a>

## FDataflowTilingSamplerNode::FDataflowTilingSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 62 · prototype

```
FDataflowTilingSamplerNode::FDataflowTilingSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135864)

<a id="sym-135873"></a>

## FDataflowTilingSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTilingSamplerNode.h, строка 77 · prototype

```
void FDataflowTilingSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135865)

<a id="sym-135874"></a>

## UE::Dataflow::RegisterTransformSamplerNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.cpp, строка 8 · function

```
void UE::Dataflow::RegisterTransformSamplerNodes()
```

Передаёт управление DATAFLOW_NODE_REGISTER_CREATION_FACTORY с аргументами FDataflowTransformFloatSamplerNode. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FDataflowTransformFloatSamplerNode)
```

<a id="sym-135875"></a>

## FDataflowTransformFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.cpp, строка 16 · function

```
FBox FDataflowTransformFloatSampler::GetRenderBounds() const
```

AST · строки 16–24

```
18 Если (Sampler.IsValid())
20   Возвращает Sampler->GetRenderBounds()
23 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135876"></a>

## FDataflowTransformFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.cpp, строка 26 · function

```
void FDataflowTransformFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 26–45

```
28 Если (Sampler.IsValid())
30   Объявляет — TArray<FVector3f> TransformedPositions;
31   Вызывает TransformedPositions.SetNumUninitialized(Positions.Num())
32   Цикл — for (int32 Index = 0; Index < Positions.Num(); ++Index)
34     Если (bInverseTransform)
36       Записывает в TransformedPositions[Index] значение FVector3f(Transform.InverseTransformPosition(FVector(Positions[Index])))
38     Иначе
40       Записывает в TransformedPositions[Index] значение FVector3f(Transform.TransformPosition(FVector(Positions[Index])))
43   Вызывает Sampler->Sample(TransformedPositions, OutValues)
```

<a id="sym-135877"></a>

## FDataflowTransformFloatSamplerNode::FDataflowTransformFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.cpp, строка 47 · function

```
FDataflowTransformFloatSamplerNode::FDataflowTransformFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 47–53

```
48 Инициализирует — : FDataflowNode(InParam, InGuid)
50 Вызывает RegisterInputConnection(&Sampler)
51 Вызывает RegisterInputConnection(&TransformSampler.Transform, GET_MEMBER_NAME_CHECKED(FDataflowTransformFloatSampler, Transform))
52 Вызывает RegisterOutputConnection(&Sampler, &Sampler)
```

<a id="sym-135878"></a>

## FDataflowTransformFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.cpp, строка 55 · function

```
void FDataflowTransformFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 55–66

```
57 Если (Out->IsA(&Sampler))
59   Объявляет — TSharedRef<FDataflowTransformFloatSampler> Impl = MakeShared<FDataflowTransformFloatSampler>(TransformSampler);
60   Записывает в Impl->Transform значение GetValue(Context, &TransformSampler.Transform)
61   Записывает в Impl->Sampler значение GetValue(Context, &Sampler).GetImpl()
63   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
64   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135879"></a>

## FDataflowTransformFloatSampler::~FDataflowTransformFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.h, строка 15 · prototype

```
FDataflowTransformFloatSampler::~FDataflowTransformFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135880"></a>

## FDataflowTransformFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.h, строка 16 · prototype

```
void FDataflowTransformFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135876)

<a id="sym-135881"></a>

## FDataflowTransformFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.h, строка 17 · prototype

```
FBox FDataflowTransformFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135875)

<a id="sym-135882"></a>

## FDataflowTransformFloatSamplerNode::FDataflowTransformFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.h, строка 42 · prototype

```
FDataflowTransformFloatSamplerNode::FDataflowTransformFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135877)

<a id="sym-135883"></a>

## FDataflowTransformFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.h, строка 51 · prototype

```
void FDataflowTransformFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135878)

<a id="sym-135884"></a>

## UE::Dataflow::RegisterTransformSamplerNodes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTransformSamplerNode.h, строка 56 · prototype

```
void UE::Dataflow::RegisterTransformSamplerNodes()
```

[Разбор связанной реализации](symbols-0136.md#sym-135874)

<a id="sym-135885"></a>

## FDataflowTurbulenceFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.cpp, строка 7 · function

```
FBox FDataflowTurbulenceFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает RenderBounds
```

<a id="sym-135886"></a>

## FDataflowTurbulenceFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.cpp, строка 12 · function

```
void FDataflowTurbulenceFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–26

```
14 Объявляет — const int32 NumSamples = FMath::Min(Positions.Num(), OutValues.Num());
16 Цикл — for (int32 Index = 0; Index < NumSamples; ++Index)
18   Записывает в OutValues[Index] значение UE::Dataflow::Sampler::Turbulence(FVector(Positions[Index]), Amplitude, Frequency, Offset, Octaves, Lacunarity, Gain)
```

<a id="sym-135887"></a>

## FDataflowTurbulenceFloatSamplerNode::FDataflowTurbulenceFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.cpp, строка 29 · function

```
FDataflowTurbulenceFloatSamplerNode::FDataflowTurbulenceFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 29–43

```
30 Инициализирует — : FDataflowNode(InParam, InGuid)
32 Вызывает RegisterInputConnection(&TurbulenceSampler.Amplitude, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, Amplitude))
33 Вызывает RegisterInputConnection(&TurbulenceSampler.Frequency, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, Frequency))
34 Вызывает RegisterInputConnection(&TurbulenceSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, Offset))
35 Вызывает RegisterInputConnection(&TurbulenceSampler.Octaves, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, Octaves))
36 Вызывает RegisterInputConnection(&TurbulenceSampler.Lacunarity, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, Lacunarity))
37 Вызывает RegisterInputConnection(&TurbulenceSampler.Gain, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, Gain))
38 Вызывает RegisterInputConnection(&TurbulenceSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowTurbulenceFloatSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
42 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135888"></a>

## FDataflowTurbulenceFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.cpp, строка 45 · function

```
void FDataflowTurbulenceFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 45–61

```
47 Если (Out->IsA(&Sampler))
49   Объявляет — TSharedRef<FDataflowTurbulenceFloatSampler> Impl = MakeShared<FDataflowTurbulenceFloatSampler>(TurbulenceSampler);
50   Записывает в Impl->Amplitude значение GetValue(Context, &TurbulenceSampler.Amplitude)
51   Записывает в Impl->Frequency значение GetValue(Context, &TurbulenceSampler.Frequency)
52   Записывает в Impl->Offset значение GetValue(Context, &TurbulenceSampler.Offset)
53   Записывает в Impl->Octaves значение GetValue(Context, &TurbulenceSampler.Octaves)
54   Записывает в Impl->Lacunarity значение GetValue(Context, &TurbulenceSampler.Lacunarity)
55   Записывает в Impl->Gain значение GetValue(Context, &TurbulenceSampler.Gain)
56   Записывает в Impl->RenderBounds значение GetValue(Context, &TurbulenceSampler.RenderBounds)
58   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
59   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135889"></a>

## FDataflowTurbulenceFloatSampler::~FDataflowTurbulenceFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.h, строка 15 · prototype

```
FDataflowTurbulenceFloatSampler::~FDataflowTurbulenceFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135890"></a>

## FDataflowTurbulenceFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.h, строка 16 · prototype

```
void FDataflowTurbulenceFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135886)

<a id="sym-135891"></a>

## FDataflowTurbulenceFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.h, строка 17 · prototype

```
FBox FDataflowTurbulenceFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135885)

<a id="sym-135892"></a>

## FDataflowTurbulenceFloatSamplerNode::FDataflowTurbulenceFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.h, строка 58 · prototype

```
FDataflowTurbulenceFloatSamplerNode::FDataflowTurbulenceFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135887)

<a id="sym-135893"></a>

## FDataflowTurbulenceFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowTurbulenceSamplerNode.h, строка 67 · prototype

```
void FDataflowTurbulenceFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135888)

<a id="sym-135894"></a>

## FDataflowUniformFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 6 · function

```
FBox FDataflowUniformFloatSampler::GetRenderBounds() const
```

AST · строки 6–9

```
8 Возвращает RenderBounds
```

<a id="sym-135895"></a>

## FDataflowUniformFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 11 · function

```
void FDataflowUniformFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 11–17

```
13 Перебор — for (float& OutValue : OutValues)
15   Записывает в OutValue значение Value
```

<a id="sym-135896"></a>

## FDataflowUniformFloatSamplerNode::FDataflowUniformFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 20 · function

```
FDataflowUniformFloatSamplerNode::FDataflowUniformFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 20–29

```
21 Инициализирует — : FDataflowNode(InParam, InGuid)
23 Вызывает RegisterInputConnection(&UniformSampler.Value, GET_MEMBER_NAME_CHECKED(FDataflowUniformFloatSampler, Value))
24 Вызывает RegisterInputConnection(&UniformSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowUniformFloatSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
28 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135897"></a>

## FDataflowUniformFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 31 · function

```
void FDataflowUniformFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 31–42

```
33 Если (Out->IsA(&Sampler))
35   Объявляет — TSharedRef<FDataflowUniformFloatSampler> Impl = MakeShared<FDataflowUniformFloatSampler>(UniformSampler);
36   Записывает в Impl->Value значение GetValue(Context, &UniformSampler.Value)
37   Записывает в Impl->RenderBounds значение GetValue(Context, &UniformSampler.RenderBounds)
39   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
40   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135898"></a>

## FDataflowUniformVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 44 · function

```
FBox FDataflowUniformVectorSampler::GetRenderBounds() const
```

AST · строки 44–47

```
46 Возвращает RenderBounds
```

<a id="sym-135899"></a>

## FDataflowUniformVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 49 · function

```
void FDataflowUniformVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 49–55

```
51 Перебор — for (FVector3f& OutValue : OutValues)
53   Записывает в OutValue значение Value
```

<a id="sym-135900"></a>

## FDataflowUniformVectorSamplerNode::FDataflowUniformVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 57 · function

```
FDataflowUniformVectorSamplerNode::FDataflowUniformVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 57–66

```
58 Инициализирует — : FDataflowNode(InParam, InGuid)
60 Вызывает RegisterInputConnection(&UniformSampler.Value, GET_MEMBER_NAME_CHECKED(FDataflowUniformVectorSampler, Value))
61 Вызывает RegisterInputConnection(&UniformSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowUniformVectorSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
65 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135901"></a>

## FDataflowUniformVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.cpp, строка 68 · function

```
void FDataflowUniformVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 68–79

```
70 Если (Out->IsA(&Sampler))
72   Объявляет — TSharedRef<FDataflowUniformVectorSampler> Impl = MakeShared<FDataflowUniformVectorSampler>(UniformSampler);
73   Записывает в Impl->Value значение GetValue(Context, &UniformSampler.Value)
74   Записывает в Impl->RenderBounds значение GetValue(Context, &UniformSampler.RenderBounds)
76   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
77   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135902"></a>

## FDataflowUniformFloatSampler::~FDataflowUniformFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 15 · prototype

```
FDataflowUniformFloatSampler::~FDataflowUniformFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135903"></a>

## FDataflowUniformFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 16 · prototype

```
void FDataflowUniformFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135895)

<a id="sym-135904"></a>

## FDataflowUniformFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 17 · prototype

```
FBox FDataflowUniformFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135894)

<a id="sym-135905"></a>

## FDataflowUniformFloatSamplerNode::FDataflowUniformFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 38 · prototype

```
FDataflowUniformFloatSamplerNode::FDataflowUniformFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135896)

<a id="sym-135906"></a>

## FDataflowUniformFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 47 · prototype

```
void FDataflowUniformFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135897)

<a id="sym-135907"></a>

## FDataflowUniformVectorSampler::~FDataflowUniformVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 55 · prototype

```
FDataflowUniformVectorSampler::~FDataflowUniformVectorSampler()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135908"></a>

## FDataflowUniformVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 56 · prototype

```
void FDataflowUniformVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135899)

<a id="sym-135909"></a>

## FDataflowUniformVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 57 · prototype

```
FBox FDataflowUniformVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135898)

<a id="sym-135910"></a>

## FDataflowUniformVectorSamplerNode::FDataflowUniformVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 78 · prototype

```
FDataflowUniformVectorSamplerNode::FDataflowUniformVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135900)

<a id="sym-135911"></a>

## FDataflowUniformVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowUniformSamplerNode.h, строка 87 · prototype

```
void FDataflowUniformVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135901)

<a id="sym-135912"></a>

## FDataflowVectorDeviationFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.cpp, строка 7 · function

```
FBox FDataflowVectorDeviationFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (VectorSampler.IsValid())
11   Возвращает VectorSampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135913"></a>

## FDataflowVectorDeviationFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.cpp, строка 17 · function

```
void FDataflowVectorDeviationFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–49

```
19 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num() && ReferenceVector.Length() > 0.0)
21   Объявляет — TArray<FVector3f> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает VectorSampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Объявляет — FVector SampledVector = FVector(OutValueFromInputSampler[Idx]);
29     Вызывает SampledVector.Normalize()
31     Объявляет — FVector RefVector = ReferenceVector;
32     Вызывает RefVector.Normalize()
35     Объявляет — const float DP = FMath::Clamp(FVector::DotProduct(RefVector, SampledVector), -1.f, 1.f);
37     Объявляет — float AngleInDegrees = FMath::RadiansToDegrees(FMath::Acos(DP));
39     Записывает в OutValues[Idx] значение UE::Dataflow::Sampler::Remap(AngleInDegrees, 0.f, 180.f, 0.f, 1.f, 1.0, false)
42 Иначе
44   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
46     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135914"></a>

## FDataflowVectorDeviationSamplerNode::FDataflowVectorDeviationSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.cpp, строка 51 · function

```
FDataflowVectorDeviationSamplerNode::FDataflowVectorDeviationSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 51–57

```
52 Инициализирует — : FDataflowNode(InParam, InGuid)
54 Вызывает RegisterInputConnection(&Sampler)
55 Вызывает RegisterInputConnection(&ReferenceVector)
56 Вызывает RegisterOutputConnection(&VectorDeviationSampler)
```

<a id="sym-135915"></a>

## FDataflowVectorDeviationSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.cpp, строка 59 · function

```
void FDataflowVectorDeviationSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 59–76

```
61 Если (Out->IsA(&VectorDeviationSampler))
63   Объявляет — const FVector InReferenceVector = GetValue(Context, &ReferenceVector);
65   Объявляет — const FDataflowVectorSampler& InSampler = GetValue(Context, &Sampler);
67   Объявляет — TSharedRef<FDataflowVectorDeviationFloatSampler> Impl = MakeShared<FDataflowVectorDeviationFloatSampler>();
69   Записывает в Impl->VectorSampler значение InSampler.GetImpl()
70   Записывает в Impl->ReferenceVector значение InReferenceVector
72   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
74   Вызывает SetValue(Context, OutSampler, &VectorDeviationSampler)
```

<a id="sym-135916"></a>

## FDataflowVectorDeviationFloatSampler::~FDataflowVectorDeviationFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.h, строка 15 · prototype

```
FDataflowVectorDeviationFloatSampler::~FDataflowVectorDeviationFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135917"></a>

## FDataflowVectorDeviationFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.h, строка 16 · prototype

```
void FDataflowVectorDeviationFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135913)

<a id="sym-135918"></a>

## FDataflowVectorDeviationFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.h, строка 17 · prototype

```
FBox FDataflowVectorDeviationFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135912)

<a id="sym-135919"></a>

## FDataflowVectorDeviationSamplerNode::FDataflowVectorDeviationSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.h, строка 37 · prototype

```
FDataflowVectorDeviationSamplerNode::FDataflowVectorDeviationSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135914)

<a id="sym-135920"></a>

## FDataflowVectorDeviationSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorDeviationSamplerNode.h, строка 50 · prototype

```
void FDataflowVectorDeviationSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135915)

<a id="sym-135921"></a>

## FDataflowVectorLengthFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.cpp, строка 7 · function

```
FBox FDataflowVectorLengthFloatSampler::GetRenderBounds() const
```

AST · строки 7–15

```
9 Если (VectorSampler.IsValid())
11   Возвращает VectorSampler->GetRenderBounds()
14 Возвращает FBox(FVector(-50.0), FVector(50.0))
```

<a id="sym-135922"></a>

## FDataflowVectorLengthFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.cpp, строка 17 · function

```
void FDataflowVectorLengthFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 17–38

```
19 Если (VectorSampler.IsValid() && Positions.Num() == OutValues.Num())
21   Объявляет — TArray<FVector3f> OutValueFromInputSampler;
22   Вызывает OutValueFromInputSampler.SetNumUninitialized(OutValues.Num())
24   Вызывает VectorSampler->Sample(Positions, OutValueFromInputSampler)
26   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
28     Записывает в OutValues[Idx] значение OutValueFromInputSampler[Idx].Length()
31 Иначе
33   Цикл — for (int32 Idx = 0; Idx < OutValues.Num(); ++Idx)
35     Записывает в OutValues[Idx] значение 0.f
```

<a id="sym-135923"></a>

## FDataflowVectorLengthSamplerNode::FDataflowVectorLengthSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.cpp, строка 40 · function

```
FDataflowVectorLengthSamplerNode::FDataflowVectorLengthSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 40–45

```
41 Инициализирует — : FDataflowNode(InParam, InGuid)
43 Вызывает RegisterInputConnection(&Sampler)
44 Вызывает RegisterOutputConnection(&VectorLengthSampler)
```

<a id="sym-135924"></a>

## FDataflowVectorLengthSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.cpp, строка 47 · function

```
void FDataflowVectorLengthSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 47–61

```
49 Если (Out->IsA(&VectorLengthSampler))
51   Объявляет — const FDataflowVectorSampler& InSampler = GetValue(Context, &Sampler);
53   Объявляет — TSharedRef<FDataflowVectorLengthFloatSampler> Impl = MakeShared<FDataflowVectorLengthFloatSampler>();
55   Записывает в Impl->VectorSampler значение InSampler.GetImpl()
57   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
59   Вызывает SetValue(Context, OutSampler, &VectorLengthSampler)
```

<a id="sym-135925"></a>

## FDataflowVectorLengthFloatSampler::~FDataflowVectorLengthFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.h, строка 15 · prototype

```
FDataflowVectorLengthFloatSampler::~FDataflowVectorLengthFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135926"></a>

## FDataflowVectorLengthFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.h, строка 16 · prototype

```
void FDataflowVectorLengthFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135922)

<a id="sym-135927"></a>

## FDataflowVectorLengthFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.h, строка 17 · prototype

```
FBox FDataflowVectorLengthFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135921)

<a id="sym-135928"></a>

## FDataflowVectorLengthSamplerNode::FDataflowVectorLengthSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.h, строка 34 · prototype

```
FDataflowVectorLengthSamplerNode::FDataflowVectorLengthSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135923)

<a id="sym-135929"></a>

## FDataflowVectorLengthSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowVectorLengthSamplerNode.h, строка 43 · prototype

```
void FDataflowVectorLengthSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135924)

<a id="sym-135930"></a>

## FDataflowfBmFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 7 · function

```
FBox FDataflowfBmFloatSampler::GetRenderBounds() const
```

AST · строки 7–10

```
9 Возвращает RenderBounds
```

<a id="sym-135931"></a>

## FDataflowfBmFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 12 · function

```
void FDataflowfBmFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

AST · строки 12–34

```
14 Если (Positions.Num() == OutValues.Num())
16   Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
18     Записывает в OutValues[Index] значение UE::Dataflow::Sampler::fBm(FVector(Positions[Index]), Amplitude, Frequency, Offset, Octaves, Lacunarity, Gain)
27 Иначе
29   Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
31     Записывает в OutValues[Index] значение 0
```

<a id="sym-135932"></a>

## FDataflowfBmFloatSamplerNode::FDataflowfBmFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 37 · function

```
FDataflowfBmFloatSamplerNode::FDataflowfBmFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 37–51

```
38 Инициализирует — : FDataflowNode(InParam, InGuid)
40 Вызывает RegisterInputConnection(&fBmSampler.Amplitude, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, Amplitude))
41 Вызывает RegisterInputConnection(&fBmSampler.Frequency, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, Frequency))
42 Вызывает RegisterInputConnection(&fBmSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, Offset))
43 Вызывает RegisterInputConnection(&fBmSampler.Octaves, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, Octaves))
44 Вызывает RegisterInputConnection(&fBmSampler.Lacunarity, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, Lacunarity))
45 Вызывает RegisterInputConnection(&fBmSampler.Gain, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, Gain))
46 Вызывает RegisterInputConnection(&fBmSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowfBmFloatSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
50 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135933"></a>

## FDataflowfBmFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 53 · function

```
void FDataflowfBmFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 53–69

```
55 Если (Out->IsA(&Sampler))
57   Объявляет — TSharedRef<FDataflowfBmFloatSampler> Impl = MakeShared<FDataflowfBmFloatSampler>(fBmSampler);
58   Записывает в Impl->Amplitude значение GetValue(Context, &fBmSampler.Amplitude)
59   Записывает в Impl->Frequency значение GetValue(Context, &fBmSampler.Frequency)
60   Записывает в Impl->Offset значение GetValue(Context, &fBmSampler.Offset)
61   Записывает в Impl->Octaves значение GetValue(Context, &fBmSampler.Octaves)
62   Записывает в Impl->Lacunarity значение GetValue(Context, &fBmSampler.Lacunarity)
63   Записывает в Impl->Gain значение GetValue(Context, &fBmSampler.Gain)
64   Записывает в Impl->RenderBounds значение GetValue(Context, &fBmSampler.RenderBounds)
66   Объявляет — FDataflowFloatSampler OutSampler(Impl.ToSharedPtr());
67   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135934"></a>

## FDataflowfBmVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 71 · function

```
FBox FDataflowfBmVectorSampler::GetRenderBounds() const
```

AST · строки 71–74

```
73 Возвращает RenderBounds
```

<a id="sym-135935"></a>

## FDataflowfBmVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 76 · function

```
void FDataflowfBmVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

AST · строки 76–98

```
78 Если (Positions.Num() == OutValues.Num())
80   Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
82     Записывает в OutValues[Index] значение FVector3f(UE::Dataflow::Sampler::VfBm(FVector(Positions[Index]), Amplitude, Frequency, Offset, Octaves, Lacunarity, Gain))
91 Иначе
93   Цикл — for (int32 Index = 0; Index < OutValues.Num(); ++Index)
95     Записывает в OutValues[Index] значение FVector3f(0.f)
```

<a id="sym-135936"></a>

## FDataflowfBmVectorSamplerNode::FDataflowfBmVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 100 · function

```
FDataflowfBmVectorSamplerNode::FDataflowfBmVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 100–114

```
101 Инициализирует — : FDataflowNode(InParam, InGuid)
103 Вызывает RegisterInputConnection(&fBmSampler.Amplitude, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, Amplitude))
104 Вызывает RegisterInputConnection(&fBmSampler.Frequency, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, Frequency))
105 Вызывает RegisterInputConnection(&fBmSampler.Offset, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, Offset))
106 Вызывает RegisterInputConnection(&fBmSampler.Octaves, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, Octaves))
107 Вызывает RegisterInputConnection(&fBmSampler.Lacunarity, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, Lacunarity))
108 Вызывает RegisterInputConnection(&fBmSampler.Gain, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, Gain))
109 Вызывает RegisterInputConnection(&fBmSampler.RenderBounds, GET_MEMBER_NAME_CHECKED(FDataflowfBmVectorSampler, RenderBounds)) .SetCanHidePin(true) .SetPinIsHidden(true)
113 Вызывает RegisterOutputConnection(&Sampler)
```

<a id="sym-135937"></a>

## FDataflowfBmVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.cpp, строка 116 · function

```
void FDataflowfBmVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 116–132

```
118 Если (Out->IsA(&Sampler))
120   Объявляет — TSharedRef<FDataflowfBmVectorSampler> Impl = MakeShared<FDataflowfBmVectorSampler>(fBmSampler);
121   Записывает в Impl->Amplitude значение GetValue(Context, &fBmSampler.Amplitude)
122   Записывает в Impl->Frequency значение GetValue(Context, &fBmSampler.Frequency)
123   Записывает в Impl->Offset значение GetValue(Context, &fBmSampler.Offset)
124   Записывает в Impl->Octaves значение GetValue(Context, &fBmSampler.Octaves)
125   Записывает в Impl->Lacunarity значение GetValue(Context, &fBmSampler.Lacunarity)
126   Записывает в Impl->Gain значение GetValue(Context, &fBmSampler.Gain)
127   Записывает в Impl->RenderBounds значение GetValue(Context, &fBmSampler.RenderBounds)
129   Объявляет — FDataflowVectorSampler OutSampler(Impl.ToSharedPtr());
130   Вызывает SetValue(Context, OutSampler, &Sampler)
```

<a id="sym-135938"></a>

## FDataflowfBmFloatSampler::~FDataflowfBmFloatSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 15 · prototype

```
FDataflowfBmFloatSampler::~FDataflowfBmFloatSampler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135939"></a>

## FDataflowfBmFloatSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 16 · prototype

```
void FDataflowfBmFloatSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<float> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135931)

<a id="sym-135940"></a>

## FDataflowfBmFloatSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 17 · prototype

```
FBox FDataflowfBmFloatSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135930)

<a id="sym-135941"></a>

## FDataflowfBmFloatSamplerNode::FDataflowfBmFloatSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 58 · prototype

```
FDataflowfBmFloatSamplerNode::FDataflowfBmFloatSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135932)

<a id="sym-135942"></a>

## FDataflowfBmFloatSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 67 · prototype

```
void FDataflowfBmFloatSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135933)

<a id="sym-135943"></a>

## FDataflowfBmVectorSampler::~FDataflowfBmVectorSampler

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 75 · prototype

```
FDataflowfBmVectorSampler::~FDataflowfBmVectorSampler()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-135944"></a>

## FDataflowfBmVectorSampler::Sample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 76 · prototype

```
void FDataflowfBmVectorSampler::Sample(TArrayView<const FVector3f> Positions,TArrayView<FVector3f> OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135935)

<a id="sym-135945"></a>

## FDataflowfBmVectorSampler::GetRenderBounds

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 77 · prototype

```
FBox FDataflowfBmVectorSampler::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0136.md#sym-135934)

<a id="sym-135946"></a>

## FDataflowfBmVectorSamplerNode::FDataflowfBmVectorSamplerNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 118 · prototype

```
FDataflowfBmVectorSamplerNode::FDataflowfBmVectorSamplerNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135936)

<a id="sym-135947"></a>

## FDataflowfBmVectorSamplerNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/SamplerNodes/DataflowfBmSamplerNode.h, строка 127 · prototype

```
void FDataflowfBmVectorSamplerNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135937)

<a id="sym-135948"></a>

## FTransferMeshAttributesDataflowNode::FTransferMeshAttributesDataflowNode

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 15 · function

```
FTransferMeshAttributesDataflowNode::FTransferMeshAttributesDataflowNode(const FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 15–23

```
16 Инициализирует — : FDataflowNode(InParam, InGuid) , All(FDataflowFunctionProperty::FDelegate::CreateRaw(this, &FTransferMeshAttributesDataflowNode::AddAllAttributes)) , None(FDataflowFunctionProperty::FDelegate::CreateRaw(this, &FTransferMeshAttributesDataflowNode::RemoveAllAttributes))
20 Вызывает RegisterInputConnection(&Mesh)
21 Вызывает RegisterOutputConnection(&Mesh, &Mesh)
22 Вызывает RegisterInputConnection(&SourceMesh)
```

<a id="sym-135949"></a>

## FTransferMeshAttributesDataflowNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 25 · function

```
void FTransferMeshAttributesDataflowNode::Evaluate(FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 25–59

```
27 Если (!Out->IsA(&Mesh))
29   Завершает вызов без значения
32 Если (AttributeProxies.IsEmpty())
34   Завершает вызов без значения
37 Объявляет — const TObjectPtr<const UDataflowMesh> SrcMeshPtr = GetValue(Context, &SourceMesh);
38 Объявляет — TObjectPtr<UDataflowMesh> DstMeshPtr = GetValue(Context, &Mesh);
39 Если (!SrcMeshPtr || !DstMeshPtr)
41   Завершает вызов без значения
44 Объявляет — const FDynamicMesh3& SrcDynaMesh = SrcMeshPtr->GetDynamicMeshRef();
45 Если (!SrcDynaMesh.HasAttributes())
47   Завершает вызов без значения
50 Объявляет — FDynamicMesh3 DstDynaMesh = DstMeshPtr->GetDynamicMeshRef();
53 Вызывает TransferProxies(Context, SrcDynaMesh, DstDynaMesh)
55 Объявляет — TObjectPtr<UDataflowMesh> NewMesh = NewObject<UDataflowMesh>();
56 Вызывает NewMesh->SetDynamicMesh(MoveTemp(DstDynaMesh))
57 Вызывает NewMesh->SetMaterials(DstMeshPtr->GetMaterials())
58 Вызывает SetValue(Context, NewMesh, &Mesh)
```

<a id="sym-135950"></a>

## FTransferMeshAttributesDataflowNode::AddAllAttributes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 61 · function

```
void FTransferMeshAttributesDataflowNode::AddAllAttributes(FContext & Context)
```

AST · строки 61–69

```
63 Вызывает AttributeProxies.Reset()
64 Вызывает AttributeProxies.Add(FInstancedStruct::Make<FDataflowSkeletonProxy>())
65 Вызывает AttributeProxies.Add(FInstancedStruct::Make<FDataflowSkinWeightsProxy>())
66 Вызывает AttributeProxies.Add(FInstancedStruct::Make<FDataflowMorphTargetProxy>())
67 Вызывает AttributeProxies.Add(FInstancedStruct::Make<FDataflowTriangleLabelsProxy>())
68 Вызывает AttributeProxies.Add(FInstancedStruct::Make<FDataflowPolygroupProxy>())
```

<a id="sym-135951"></a>

## FTransferMeshAttributesDataflowNode::RemoveAllAttributes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 71 · function

```
void FTransferMeshAttributesDataflowNode::RemoveAllAttributes(FContext & Context)
```

Передаёт управление AttributeProxies.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает AttributeProxies.Reset()
```

<a id="sym-135952"></a>

## FTransferMeshAttributesDataflowNode::TransferProxies

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 76 · function

```
void FTransferMeshAttributesDataflowNode::TransferProxies(FContext & Context,const FDynamicMesh3 & InSrcDynaMesh,FDynamicMesh3 & InOutDstDynaMesh) const
```

AST · строки 76–119

```
78 Объявляет — const FDynamicMeshAttributeSet* SrcAttributes = InSrcDynaMesh.Attributes();
80 Если (!InOutDstDynaMesh.HasAttributes())
82   Вызывает InOutDstDynaMesh.EnableAttributes()
84 Объявляет — FDynamicMeshAttributeSet* DstAttributes = InOutDstDynaMesh.Attributes();
88 Объявляет — const bool bTransferSkeleton = SrcAttributes->HasBones() ? AttributeProxies.ContainsByPredicate([](const FInstancedStruct& Proxy) { return Proxy.GetPtr<FDataflowSkeletonProxy>() != nullptr; }) : false;
93 Если (bTransferSkeleton)
95   Если (!InOutDstDynaMesh.HasAttributes())
97     Вызывает InOutDstDynaMesh.EnableAttributes()
99   Если (!DstAttributes->HasBones())
101     Вызывает DstAttributes->EnableBones(SrcAttributes->GetNumBones())
103   Вызывает DstAttributes->CopyBoneAttributes(*SrcAttributes)
109 Объявляет — FTransferAttributes TransferAttributes(&InSrcDynaMesh);
111 Вызывает BuildProxies(TransferAttributes, SrcAttributes, DstAttributes)
113 Если (TransferAttributes.Validate() == EOperationValidationResult::Ok)
116   Вызывает TransferAttributes.TransferAttributesToMesh(InOutDstDynaMesh)
```

<a id="sym-135953"></a>

## FTransferMeshAttributesDataflowNode::TransferProxies::__anon47c800050102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 89 · function

```
FTransferMeshAttributesDataflowNode::TransferProxies::__anon47c800050102(const FInstancedStruct& Proxy)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — []
90 Возвращает Proxy.GetPtr<FDataflowSkeletonProxy>() != nullptr
```

<a id="sym-135954"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 121 · function

```
void FTransferMeshAttributesDataflowNode::BuildProxies(FTransferAttributes & TransferAttributes,const FDynamicMeshAttributeSet * SrcAttributes,FDynamicMeshAttributeSet * DstAttributes) const
```

AST · строки 121–302

```
125 Объявляет — using namespace UE::Geometry;
127 Объявляет — auto TransferAll = []<typename ProxyType>(const TArray<const ProxyType*> Proxies) { return Proxies.ContainsByPredicate([](const ProxyType* Proxy) { return Proxy->SourceType == EProxySourceType::All; }); };
137 Объявляет — const TArray<const FDataflowSkinWeightsProxy*> SkinWeights = GetProxies<FDataflowSkinWeightsProxy>();
139 Если (!SkinWeights.IsEmpty())
141   Объявляет — const bool bTransferSkeleton = AttributeProxies.ContainsByPredicate([](const FInstancedStruct& Proxy) { return Proxy.GetPtr<FDataflowSkeletonProxy>() != nullptr; });
146   Объявляет — FSkinWeightsProxy::FSkinWeightsProxyOptions SkinWeightsOptions;
147   Если (!bTransferSkeleton && SrcAttributes->HasBones())
149     Записывает в SkinWeightsOptions.SourceIndexToBone значение SrcAttributes->GetBoneNames()->GetAttribValues()
150     Если (!DstAttributes->HasBones())
152       Вызывает DstAttributes->EnableBones(SrcAttributes->GetNumBones())
155     Объявляет — const TArray<FName>& SourceBoneNames = SrcAttributes->GetBoneNames()->GetAttribValues();
156     Объявляет — const TArray<FName>& TargetBoneNames = DstAttributes->GetBoneNames()->GetAttribValues();
157     Если (SourceBoneNames != TargetBoneNames)
159       Вызывает SkinWeightsOptions.TargetBoneToIndex.Reserve(TargetBoneNames.Num())
160       Цикл — for (int32 BoneID = 0; BoneID < TargetBoneNames.Num(); ++BoneID)
162         Объявляет — const FName& BoneName = TargetBoneNames[BoneID];
163         Если (SkinWeightsOptions.TargetBoneToIndex.Contains(BoneName))
165           Вызывает checkSlow(false)
167         Иначе
169           Вызывает SkinWeightsOptions.TargetBoneToIndex.Add(BoneName, static_cast<uint16>(BoneID))
175   Объявляет — auto AddSkinWeightsProxy = [&TransferAttributes, &Options = SkinWeightsOptions](const FDynamicMeshVertexSkinWeightsAttribute* SrcAttribute, const FName DstName) { if (SrcAttribute && DstName != NAME_None) { TransferAttributes.AddVertexProxy<FSkinWeightsProxy>(SrcAttribute, DstName, Options); } };
183   Если (TransferAll(SkinWeights))
185     Перебор — for (const auto &[AttrName, Attr]: SrcAttributes->GetSkinWeightsAttributes())
187       Вызывает AddSkinWeightsProxy(Attr.Get(), AttrName)
190   Иначе
192     Перебор — for (const FDataflowSkinWeightsProxy* Proxy: SkinWeights)
194       Если (Proxy->Source != NAME_None)
196         Вызывает AddSkinWeightsProxy(SrcAttributes->GetSkinWeightsAttribute(Proxy->Source), Proxy->Destination)
205 Объявляет — auto AddMorphTargetProxy = [&TransferAttributes](const FDynamicMeshMorphTargetAttribute* SrcAttribute, const FName DstName) { if (SrcAttribute && DstName != NAME_None) { TransferAttributes.AddVertexProxy<FMorphTargetProxy>(SrcAttribute, DstName); } };
213 Объявляет — const TArray<const FDataflowMorphTargetProxy*> MorphTargets = GetProxies<FDataflowMorphTargetProxy>();
214 Если (TransferAll(MorphTargets))
216   Перебор — for (const auto &[AttrName, Attr]: SrcAttributes->GetMorphTargetAttributes())
218     Вызывает AddMorphTargetProxy(Attr.Get(), AttrName)
221 Иначе
223   Перебор — for (const FDataflowMorphTargetProxy* Proxy: MorphTargets)
225     Если (Proxy->Source != NAME_None)
227       Вызывает AddMorphTargetProxy(SrcAttributes->GetMorphTargetAttribute(Proxy->Source), Proxy->Destination)
235 Объявляет — auto AddPolygroupProxy = [&TransferAttributes](const FDynamicMeshPolygroupAttribute* SrcAttribute, const FName DstName) { if (SrcAttribute && DstName != NAME_None) { TransferAttributes.AddTriangleProxy<FPolygroupProxy>(SrcAttribute, DstName); } };
243 Объявляет — const TArray<const FDataflowPolygroupProxy*> Polygroups = GetProxies<FDataflowPolygroupProxy>();
244 Если (TransferAll(Polygroups))
246   Цикл — for (int32 Index = 0; Index < SrcAttributes->NumPolygroupLayers(); Index++)
248     Если (const FDynamicMeshPolygroupAttribute* Polygroup = SrcAttributes->GetPolygroupLayer(Index))
250       Вызывает AddPolygroupProxy(Polygroup, Polygroup->GetName())
254 Иначе
256   Перебор — for (const FDataflowPolygroupProxy* Proxy: Polygroups)
258     Если (Proxy->Source != NAME_None)
260       Цикл — for (int32 Index = 0; Index < SrcAttributes->NumPolygroupLayers(); Index++)
262         Объявляет — const FDynamicMeshPolygroupAttribute* Polygroup = SrcAttributes->GetPolygroupLayer(Index);
263         Если (Polygroup && Polygroup->GetName() == Proxy->Source)
265           Вызывает AddPolygroupProxy(Polygroup, Proxy->Destination)
275 Объявляет — auto AddTriangleLabelProxy = [&TransferAttributes](const FDynamicMeshTriangleLabelAttribute* SrcAttribute, const FName DstName) { if (SrcAttribute && DstName != NAME_None) { TransferAttributes.AddTriangleProxy<FTriangleLabelProxy>(SrcAttribute, DstName); } };
283 Объявляет — const TArray<const FDataflowTriangleLabelsProxy*> TriangleLabels = GetProxies<FDataflowTriangleLabelsProxy>();
284 Если (TransferAll(TriangleLabels))
286   Перебор — for (const auto &[AttrName, Attr]: SrcAttributes->GetTriangleLabelAttributes())
288     Вызывает AddTriangleLabelProxy(Attr.Get(), AttrName)
291 Иначе
293   Перебор — for (const FDataflowTriangleLabelsProxy* Proxy: TriangleLabels)
295     Если (Proxy->Source != NAME_None)
297       Вызывает AddTriangleLabelProxy(SrcAttributes->FindTriangleLabelAttribute(Proxy->Source), Proxy->Destination)
```

<a id="sym-135955"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050202

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 130 · function

```
FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050202(const ProxyType* Proxy)
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — []
131 Возвращает Proxy->SourceType == EProxySourceType::All
```

<a id="sym-135956"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050302

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 142 · function

```
FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050302(const FInstancedStruct& Proxy)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — []
143 Возвращает Proxy.GetPtr<FDataflowSkeletonProxy>() != nullptr
```

<a id="sym-135957"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050402

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 176 · function

```
FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050402(const FDynamicMeshVertexSkinWeightsAttribute* SrcAttribute, const FName DstName)
```

Лямбда AST · строки 176–181

```
175 Захват лямбды — [&TransferAttributes, &Options = SkinWeightsOptions]
177 Если (SrcAttribute && DstName != NAME_None)
179   Вызывает TransferAttributes.AddVertexProxy<FSkinWeightsProxy>(SrcAttribute, DstName, Options)
```

<a id="sym-135958"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050502

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 206 · function

```
FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050502(const FDynamicMeshMorphTargetAttribute* SrcAttribute, const FName DstName)
```

Лямбда AST · строки 206–211

```
205 Захват лямбды — [&TransferAttributes]
207 Если (SrcAttribute && DstName != NAME_None)
209   Вызывает TransferAttributes.AddVertexProxy<FMorphTargetProxy>(SrcAttribute, DstName)
```

<a id="sym-135959"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050602

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 236 · function

```
FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050602(const FDynamicMeshPolygroupAttribute* SrcAttribute, const FName DstName)
```

Лямбда AST · строки 236–241

```
235 Захват лямбды — [&TransferAttributes]
237 Если (SrcAttribute && DstName != NAME_None)
239   Вызывает TransferAttributes.AddTriangleProxy<FPolygroupProxy>(SrcAttribute, DstName)
```

<a id="sym-135960"></a>

## FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050702

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/DataflowMeshAttributesTransferNodes.cpp, строка 276 · function

```
FTransferMeshAttributesDataflowNode::BuildProxies::__anon47c800050702(const FDynamicMeshTriangleLabelAttribute* SrcAttribute, const FName DstName)
```

Лямбда AST · строки 276–281

```
275 Захват лямбды — [&TransferAttributes]
277 Если (SrcAttribute && DstName != NAME_None)
279   Вызывает TransferAttributes.AddTriangleProxy<FTriangleLabelProxy>(SrcAttribute, DstName)
```

<a id="sym-135961"></a>

## UE::Transfer::Private::ToVector3f

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 16 · function

```
FVector3f UE::Transfer::Private::ToVector3f(const FVector3d & InVector)
```

AST · строки 16–19

```
18 Возвращает FVector3f(static_cast<float>(InVector.X), static_cast<float>(InVector.Y), static_cast<float>(InVector.Z))
```

<a id="sym-135962"></a>

## FTransferAttributes::FTransferAttributes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 27 · function

```
FTransferAttributes::FTransferAttributes(const FDynamicMesh3 * InSourceMesh,const FDynamicMeshAABBTree3 * InSourceBVH)
```

AST · строки 27–31

```
28 Инициализирует — : SourceMesh(InSourceMesh) , SourceBVH(InSourceBVH) , InternalSourceBVH(SourceBVH ? nullptr : MakeUnique<FDynamicMeshAABBTree3>(SourceMesh))
31 Пустое тело функции.
```

<a id="sym-135963"></a>

## FTransferAttributes::~FTransferAttributes

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 33 · function

```
FTransferAttributes::~FTransferAttributes()
```

AST · строки 33–34

```
34 Пустое тело функции.
```

<a id="sym-135964"></a>

## FTransferAttributes::Cancelled

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 36 · function

```
bool FTransferAttributes::Cancelled()
```

AST · строки 36–39

```
38 Возвращает (Progress == nullptr) ? false : Progress->Cancelled()
```

<a id="sym-135965"></a>

## FTransferAttributes::Validate

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 41 · function

```
EOperationValidationResult FTransferAttributes::Validate()
```

AST · строки 41–64

```
43 Если (SourceMesh == nullptr)
45   Возвращает EOperationValidationResult::Failed_UnknownReason
48 Если (SourceBVH == nullptr && InternalSourceBVH.IsValid() == false)
50   Возвращает EOperationValidationResult::Failed_UnknownReason
53 Если (!SourceMesh->HasAttributes())
55   Возвращает EOperationValidationResult::Failed_UnknownReason
58 Если (VertexProxies.IsEmpty() && TriangleProxies.IsEmpty())
60   Возвращает EOperationValidationResult::Failed_UnknownReason
63 Возвращает EOperationValidationResult::Ok
```

<a id="sym-135966"></a>

## UE::Transfer::Private::FGetOrCreateAttribute::FGetOrCreateAttribute

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 70 · function

```
UE::Transfer::Private::FGetOrCreateAttribute::FGetOrCreateAttribute(FDynamicMesh3 & InDstMesh)
```

AST · строки 70–74

```
71 Инициализирует — : DstMesh( InDstMesh )
73 Вызывает check(DstMesh.Attributes())
```

<a id="sym-135967"></a>

## UE::Transfer::Private::FGetOrCreateAttribute::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 76 · function

```
bool UE::Transfer::Private::FGetOrCreateAttribute::operator ()(FSkinWeightsProxy & Proxy) const
```

Возвращает результат Proxy.GetOrCreateDestAttribute с аргументами DstMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Proxy.GetOrCreateDestAttribute(DstMesh)
```

<a id="sym-135968"></a>

## UE::Transfer::Private::FGetOrCreateAttribute::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 81 · function

```
bool UE::Transfer::Private::FGetOrCreateAttribute::operator ()(FMorphTargetProxy & Proxy) const
```

Возвращает результат Proxy.GetOrCreateDestAttribute с аргументами DstMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Proxy.GetOrCreateDestAttribute(DstMesh)
```

<a id="sym-135969"></a>

## UE::Transfer::Private::FGetOrCreateAttribute::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 86 · function

```
bool UE::Transfer::Private::FGetOrCreateAttribute::operator ()(FPolygroupProxy & Proxy) const
```

Возвращает результат Proxy.GetOrCreateDestAttribute с аргументами DstMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Proxy.GetOrCreateDestAttribute(DstMesh)
```

<a id="sym-135970"></a>

## UE::Transfer::Private::FGetOrCreateAttribute::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 91 · function

```
bool UE::Transfer::Private::FGetOrCreateAttribute::operator ()(FTriangleLabelProxy & Proxy) const
```

Возвращает результат Proxy.GetOrCreateDestAttribute с аргументами DstMesh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает Proxy.GetOrCreateDestAttribute(DstMesh)
```

<a id="sym-135971"></a>

## FTransferAttributes::TransferAttributesToMesh

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 100 · function

```
bool FTransferAttributes::TransferAttributesToMesh(FDynamicMesh3 & InOutTargetMesh)
```

AST · строки 100–167

```
102 Объявляет — using namespace Transfer::Private;
104 Если (Validate() != EOperationValidationResult::Ok)
106   Возвращает false
109 Если (!InOutTargetMesh.HasAttributes())
111   Вызывает InOutTargetMesh.EnableAttributes()
115 Объявляет — TUniquePtr<FMeshNormals> InternalTargetMeshNormals;
116 Если (NormalThreshold >= 0)
118   Если (!SourceMesh->HasVertexNormals() && !InternalSourceMeshNormals)
121     Записывает в InternalSourceMeshNormals значение MakeUnique<FMeshNormals>(SourceMesh)
122     Вызывает InternalSourceMeshNormals->ComputeVertexNormals()
125   Если (!InOutTargetMesh.HasVertexNormals())
127     Записывает в InternalTargetMeshNormals значение MakeUnique<FMeshNormals>(&InOutTargetMesh)
128     Вызывает InternalTargetMeshNormals->ComputeVertexNormals()
134 Объявляет — FGetOrCreateAttribute GetOrCreateAttribute(InOutTargetMesh);
135 Перебор — for (FVertexProxy& Proxy: VertexProxies)
137   Вызывает Visit(GetOrCreateAttribute, Proxy)
139 Перебор — for (FTriangleProxy& Proxy: TriangleProxies)
141   Вызывает Visit(GetOrCreateAttribute, Proxy)
145 Объявляет — bool bFailed = false;
147 Если (TransferMethod == ETransferMethod::ClosestPointOnSurface)
149   Записывает в bFailed значение TransferUsingClosestPoint(InOutTargetMesh, InternalTargetMeshNormals)
151 Иначе
151   Если (TransferMethod == ETransferMethod::Inpaint)
153     Вызывает ensure(false)
156   Иначе
158     Вызывает checkNoEntry()
161 Если (Cancelled() || bFailed)
163   Возвращает false
166 Возвращает true
```

<a id="sym-135972"></a>

## FTransferAttributes::GetClosestSample

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 169 · function

```
FClosestSample FTransferAttributes::GetClosestSample(const FVector3d & InPoint,const FVector3f & InNormal) const
```

AST · строки 169–224

```
171 Объявляет — using namespace Transfer::Private;
173 Объявляет — FClosestSample Sample;
176 Если (FindClosestPointOnSourceSurface(InPoint, TargetToWorld, Sample.TriID, Sample.Bary))
178   Если (SearchRadius < 0 && NormalThreshold < 0)
181     Возвращает Sample
184   Объявляет — bool bPassedRadiusCheck = true;
185   Если (SearchRadius >= 0)
187     Объявляет — const FVector3d MatchedPoint = SourceMesh->GetTriBaryPoint(Sample.TriID, Sample.Bary[0], Sample.Bary[1], Sample.Bary[2]);
188     Записывает в bPassedRadiusCheck значение (InPoint - MatchedPoint).Length() <= SearchRadius
191   Объявляет — bool bPassedNormalsCheck = true;
192   Если (NormalThreshold >= 0)
194     Объявляет — FVector3f Normal0 = FVector3f::UnitY(), Normal1 = FVector3f::UnitY(), Normal2 = FVector3f::UnitY();
195     Объявляет — const bool bHasSourceNormals = SourceMesh->HasVertexNormals();
196     Если (ensure(bHasSourceNormals || InternalSourceMeshNormals.IsValid()))
198       Объявляет — const FIndex3i TriVertices = SourceMesh->GetTriangle(Sample.TriID);
199       Записывает в Normal0 значение bHasSourceNormals ? SourceMesh->GetVertexNormal(TriVertices[0]) : ToVector3f(InternalSourceMeshNormals->GetNormals()[TriVertices[0]])
200       Записывает в Normal1 значение bHasSourceNormals ? SourceMesh->GetVertexNormal(TriVertices[1]) : ToVector3f(InternalSourceMeshNormals->GetNormals()[TriVertices[1]])
201       Записывает в Normal2 значение bHasSourceNormals ? SourceMesh->GetVertexNormal(TriVertices[2]) : ToVector3f(InternalSourceMeshNormals->GetNormals()[TriVertices[2]])
204     Объявляет — const FVector3f BaryF = ToVector3f(Sample.Bary);
205     Объявляет — const FVector3f MatchedNormal = Normalized(BaryF[0] * Normal0 + BaryF[1] * Normal1 + BaryF[2] * Normal2);
206     Объявляет — const FVector3f InNormalNormalized = Normalized(InNormal);
207     Объявляет — const double NormalAngle = static_cast<double>(FMathf::ACos(InNormalNormalized.Dot(MatchedNormal)));
208     Записывает в bPassedNormalsCheck значение NormalAngle <= NormalThreshold
210     Если (!bPassedNormalsCheck && LayeredMeshSupport)
213       Записывает в bPassedNormalsCheck значение (TMathUtil<double>::Pi - NormalAngle) <= NormalThreshold
217   Если (!bPassedRadiusCheck || !bPassedNormalsCheck)
219     Записывает в Sample.TriID значение IndexConstants::InvalidID
223 Возвращает Sample
```

<a id="sym-135973"></a>

## FTransferAttributes::FindClosestPointOnSourceSurface

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 226 · function

```
bool FTransferAttributes::FindClosestPointOnSourceSurface(const FVector3d & InPoint,const FTransformSRT3d & InToWorld,int32 & NearTriID,FVector3d & Bary) const
```

AST · строки 226–255

```
228 Объявляет — IMeshSpatial::FQueryOptions Options;
229 Объявляет — double NearestDistSqr;
231 Объявляет — const FVector3d WorldPoint = InToWorld.TransformPosition(InPoint);
232 Если (SourceBVH != nullptr)
234   Записывает в NearTriID значение SourceBVH->FindNearestTriangle(WorldPoint, NearestDistSqr, Options)
236 Иначе
238   Записывает в NearTriID значение InternalSourceBVH->FindNearestTriangle(WorldPoint, NearestDistSqr, Options)
241 Если (!ensure(NearTriID != IndexConstants::InvalidID))
243   Возвращает false
246 Объявляет — const FDistPoint3Triangle3d Query = TMeshQueries<FDynamicMesh3>::TriangleDistance(*SourceMesh, NearTriID, WorldPoint);
247 Объявляет — const FVector3d NearestPnt = Query.ClosestTrianglePoint;
248 Объявляет — const FIndex3i TriVertex = SourceMesh->GetTriangle(NearTriID);
250 Записывает в Bary значение VectorUtil::BarycentricCoords(NearestPnt, SourceMesh->GetVertexRef(TriVertex.A), SourceMesh->GetVertexRef(TriVertex.B), SourceMesh->GetVertexRef(TriVertex.C))
254 Возвращает true
```

<a id="sym-135974"></a>

## UE::Transfer::Private::FClosestTransfer::FClosestTransfer

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 267 · function

```
UE::Transfer::Private::FClosestTransfer::FClosestTransfer(const FDynamicMesh3 & InSrcMesh,const int32 InElementID,const FClosestSample & InSample)
```

AST · строки 267–274

```
268 Инициализирует — : ElementID(InElementID) , Sample(InSample) , Triangle(InSample.TriID != IndexConstants::InvalidID ? InSrcMesh.GetTriangle(InSample.TriID) : FIndex3i::Invalid()) , BaryWeights(ToVector3f(InSample.Bary))
273 Вызывает ensure(InElementID != IndexConstants::InvalidID)
```

<a id="sym-135975"></a>

## UE::Transfer::Private::FClosestTransfer::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 276 · function

```
void UE::Transfer::Private::FClosestTransfer::operator ()(const FSkinWeightsProxy & Proxy) const
```

Передаёт управление Proxy.Transfer с аргументами ElementID, Triangle, BaryWeights. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает Proxy.Transfer(ElementID, Triangle, BaryWeights)
```

<a id="sym-135976"></a>

## UE::Transfer::Private::FClosestTransfer::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 281 · function

```
void UE::Transfer::Private::FClosestTransfer::operator ()(const FMorphTargetProxy & Proxy) const
```

Передаёт управление Proxy.Transfer с аргументами ElementID, Triangle, BaryWeights. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает Proxy.Transfer(ElementID, Triangle, BaryWeights)
```

<a id="sym-135977"></a>

## UE::Transfer::Private::FClosestTransfer::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 286 · function

```
void UE::Transfer::Private::FClosestTransfer::operator ()(const FPolygroupProxy & Proxy) const
```

Передаёт управление Proxy.Transfer с аргументами Sample.TriID, ElementID. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает Proxy.Transfer(Sample.TriID, ElementID)
```

<a id="sym-135978"></a>

## UE::Transfer::Private::FClosestTransfer::operator ()

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 291 · function

```
void UE::Transfer::Private::FClosestTransfer::operator ()(const FTriangleLabelProxy & Proxy) const
```

Передаёт управление Proxy.Transfer с аргументами Sample.TriID, ElementID. Сам вызов записан как отдельная инструкция.

AST · строки 291–294

```
293 Вызывает Proxy.Transfer(Sample.TriID, ElementID)
```

<a id="sym-135979"></a>

## FTransferAttributes::TransferUsingClosestPoint

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 303 · function

```
bool FTransferAttributes::TransferUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh,const TUniquePtr<FMeshNormals> & InTargetMeshNormals)
```

AST · строки 303–345

```
305 Если (!ensure(TransferMethod == ETransferMethod::ClosestPointOnSurface))
307   Возвращает true
310 Объявляет — bool bFailed = false;
312 Если (!VertexProxies.IsEmpty())
315   Объявляет — const bool bUseSubset = !TargetVerticesSubset.IsEmpty();
316   Объявляет — const int32 NumVerticesToTransfer = bUseSubset ? TargetVerticesSubset.Num() : InOutTargetMesh.MaxVertexID();
318   Объявляет — const int32 NumMatched = TransferVerticesUsingClosestPoint(InOutTargetMesh, InTargetMeshNormals);
322   Если (SearchRadius < 0 && NormalThreshold < 0)
324     Обновляет bFailed операцией |= с NumMatched != NumVerticesToTransfer
328 Если (!TriangleProxies.IsEmpty())
331   Объявляет — const bool bUseSubset = !TargetTrianglesSubset.IsEmpty();
332   Объявляет — const int32 NumTrianglesToTransfer = bUseSubset ? TargetTrianglesSubset.Num() : InOutTargetMesh.MaxTriangleID();
334   Объявляет — const int32 NumMatched = TransferTrianglesUsingClosestPoint(InOutTargetMesh);
338   Если (SearchRadius < 0 && NormalThreshold < 0)
340     Обновляет bFailed операцией |= с NumMatched != NumTrianglesToTransfer
344 Возвращает bFailed
```

<a id="sym-135980"></a>

## FTransferAttributes::TransferVerticesUsingClosestPoint

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 347 · function

```
int32 FTransferAttributes::TransferVerticesUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh,const TUniquePtr<FMeshNormals> & InTargetMeshNormals)
```

AST · строки 347–411

```
349 Объявляет — using namespace Transfer::Private;
352 Объявляет — const bool bUseSubset = !TargetVerticesSubset.IsEmpty();
353 Объявляет — const int32 NumVerticesToTransfer = bUseSubset ? TargetVerticesSubset.Num() : InOutTargetMesh.MaxVertexID();
354 Вызывает MatchedVertices.Init(false, NumVerticesToTransfer)
356 Объявляет — TFunction<FVector3f(const int32)> GetNormal = [](const int32 VertexID) { return FVector3f::UnitY(); };
361 Если (NormalThreshold >= 0)
363   Объявляет — const bool bHasNormals = InOutTargetMesh.HasVertexNormals();
364   Если (ensure(bHasNormals || InTargetMeshNormals))
366     Если (bHasNormals)
368       Записывает в GetNormal значение [&InOutTargetMesh](const int32 VertexID) { return InOutTargetMesh.GetVertexNormal(VertexID); }
373     Иначе
375       Записывает в GetNormal значение [&InTargetMeshNormals](const int32 VertexID) { return ToVector3f(InTargetMeshNormals->GetNormals()[VertexID]); }
383 Вызывает ParallelFor(NumVerticesToTransfer, [this, &InOutTargetMesh, &GetNormal, bUseSubset](int32 InVertexID) { if (Cancelled()) { return; } const int32 VertexID = bUseSubset ? TargetVerticesSubset[InVertexID] : InVertexID; if (InOutTargetMesh.IsVertex(VertexID)) { const FVector3d Point = InOutTargetMesh.GetVertexRef(VertexID); const FVector3f Normal = GetNormal(VertexID); const FClosestSample Sample = GetClosestSample(Point, Normal); if (Sample.TriID != IndexConstants::InvalidID) { FClosestTransfer ClosestTransfer(*SourceMesh, VertexID, Sample); for (FVertexProxy& Proxy: VertexProxies) { Visit(ClosestTransfer, Proxy); } MatchedVertices[VertexID] = true; } } }, bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
410 Возвращает MatchedVertices.CountSetBits()
```

<a id="sym-135981"></a>

## FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0102

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 357 · function

```
FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0102(const int32 VertexID)
```

Лямбда AST · строки 357–359

```
356 Захват лямбды — []
358 Возвращает FVector3f::UnitY()
```

<a id="sym-135982"></a>

## FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0202

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 369 · function

```
FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0202(const int32 VertexID)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [&InOutTargetMesh]
370 Возвращает InOutTargetMesh.GetVertexNormal(VertexID)
```

<a id="sym-135983"></a>

## FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0302

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 376 · function

```
FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0302(const int32 VertexID)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [&InTargetMeshNormals]
377 Возвращает ToVector3f(InTargetMeshNormals->GetNormals()[VertexID])
```

<a id="sym-135984"></a>

## FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0402

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 384 · function

```
FTransferAttributes::TransferVerticesUsingClosestPoint::__anona8f559cd0402(int32 InVertexID)
```

Лямбда AST · строки 384–408

```
383 Захват лямбды — [this, &InOutTargetMesh, &GetNormal, bUseSubset]
385 Если (Cancelled())
387   Завершает вызов без значения
390 Объявляет — const int32 VertexID = bUseSubset ? TargetVerticesSubset[InVertexID] : InVertexID;
391 Если (InOutTargetMesh.IsVertex(VertexID))
393   Объявляет — const FVector3d Point = InOutTargetMesh.GetVertexRef(VertexID);
394   Объявляет — const FVector3f Normal = GetNormal(VertexID);
396   Объявляет — const FClosestSample Sample = GetClosestSample(Point, Normal);
397   Если (Sample.TriID != IndexConstants::InvalidID)
399     Объявляет — FClosestTransfer ClosestTransfer(*SourceMesh, VertexID, Sample);
400     Перебор — for (FVertexProxy& Proxy: VertexProxies)
402       Вызывает Visit(ClosestTransfer, Proxy)
404     Записывает в MatchedVertices[VertexID] значение true
```

<a id="sym-135985"></a>

## FTransferAttributes::TransferTrianglesUsingClosestPoint

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 413 · function

```
int32 FTransferAttributes::TransferTrianglesUsingClosestPoint(FDynamicMesh3 & InOutTargetMesh)
```

AST · строки 413–452

```
415 Объявляет — using namespace Transfer::Private;
418 Объявляет — const bool bUseSubset = !TargetTrianglesSubset.IsEmpty();
419 Объявляет — const int32 NumTrianglesToTransfer = bUseSubset ? TargetTrianglesSubset.Num() : InOutTargetMesh.MaxTriangleID();
420 Вызывает MatchedTriangles.Init(false, NumTrianglesToTransfer)
422 Вызывает ParallelFor(NumTrianglesToTransfer, [this, &InOutTargetMesh, bUseSubset](int32 InTriangleID) { if (Cancelled()) { return; } const int32 TriangleID = bUseSubset ? TargetTrianglesSubset[InTriangleID] : InTriangleID; if (InOutTargetMesh.IsTriangle(TriangleID)) { FVector3d Normal; double Area; FVector3d Centroid; InOutTargetMesh.GetTriInfo(TriangleID, Normal, Area, Centroid); const FClosestSample Sample = GetClosestSample(Centroid, ToVector3f(Normal)); if (Sample.TriID != IndexConstants::InvalidID) { FClosestTransfer ClosestTransfer(*SourceMesh, TriangleID, Sample); for (FTriangleProxy& Proxy: TriangleProxies) { Visit(ClosestTransfer, Proxy); } MatchedTriangles[TriangleID] = true; } } }, bUseParallel ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread)
451 Возвращает MatchedTriangles.CountSetBits()
```

<a id="sym-135986"></a>

## FTransferAttributes::TransferTrianglesUsingClosestPoint::__anona8f559cd0502

Plugins/Dataflow/Source/DataflowNodes/Private/Dataflow/Transfer/TransferAttributes.cpp, строка 423 · function

```
FTransferAttributes::TransferTrianglesUsingClosestPoint::__anona8f559cd0502(int32 InTriangleID)
```

Лямбда AST · строки 423–449

```
422 Захват лямбды — [this, &InOutTargetMesh, bUseSubset]
424 Если (Cancelled())
426   Завершает вызов без значения
429 Объявляет — const int32 TriangleID = bUseSubset ? TargetTrianglesSubset[InTriangleID] : InTriangleID;
430 Если (InOutTargetMesh.IsTriangle(TriangleID))
432   Объявляет — FVector3d Normal;
433   Объявляет — double Area;
434   Объявляет — FVector3d Centroid;
435   Вызывает InOutTargetMesh.GetTriInfo(TriangleID, Normal, Area, Centroid)
437   Объявляет — const FClosestSample Sample = GetClosestSample(Centroid, ToVector3f(Normal));
438   Если (Sample.TriID != IndexConstants::InvalidID)
440     Объявляет — FClosestTransfer ClosestTransfer(*SourceMesh, TriangleID, Sample);
441     Перебор — for (FTriangleProxy& Proxy: TriangleProxies)
443       Вызывает Visit(ClosestTransfer, Proxy)
445     Записывает в MatchedTriangles[TriangleID] значение true
```

<a id="sym-135987"></a>

## UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/CollectionRenderingPatternUtility.h, строка 16 · prototype

```
void UE::Dataflow::Conversion::RenderingFacadeToDynamicMesh(const GeometryCollection::Facades::FRenderingFacade & Facade,int32 InMeshIndex,UE::Geometry::FDynamicMesh3 & DynamicMesh,const bool bBuildRemapping=true)
```

Комментарий исходника

```
Convert a rendering facade to a dynamic mesh. if InMeshIndex==INDEX_NONE then all Geometry is converted.
```

<a id="sym-135988"></a>

## UE::Dataflow::Conversion::DynamicMeshToRenderingFacade

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/CollectionRenderingPatternUtility.h, строка 19 · prototype

```
void UE::Dataflow::Conversion::DynamicMeshToRenderingFacade(const UE::Geometry::FDynamicMesh3 & DynamicMesh,GeometryCollection::Facades::FRenderingFacade & Facade)
```

Комментарий исходника

```
Convert a dynamic mesh to a rendering facade
```

<a id="sym-135989"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetRenderParametersImpl

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 36 · prototype

```
FDataflowCollectionAddScalarVertexPropertyNode::GetRenderParametersImpl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-135990"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::FDataflowCollectionAddScalarVertexPropertyNode

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 62 · prototype

```
UE_API FDataflowCollectionAddScalarVertexPropertyNode::FDataflowCollectionAddScalarVertexPropertyNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0136.md#sym-135021)

<a id="sym-135991"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ReportVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 66 · prototype

```
UE_API void FDataflowCollectionAddScalarVertexPropertyNode::ReportVertexWeights(const TArray<float> & SetupWeights,const TArray<float> & FinalWeights,const TArray<int32> & WeightIndices)
```

[Разбор связанной реализации](symbols-0136.md#sym-135030)

Комментарий исходника

```
Report the vertex weights back onto the property ones
```

<a id="sym-135992"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::ExtractVertexWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 70 · prototype

```
UE_API void FDataflowCollectionAddScalarVertexPropertyNode::ExtractVertexWeights(const TArray<float> & SetupWeights,TArrayView<float> FinalWeights) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135032)

Комментарий исходника

```
Extract the vertex weights back from the property ones
```

<a id="sym-135993"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::FillAttributeWeights

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 74 · prototype

```
UE_API bool FDataflowCollectionAddScalarVertexPropertyNode::FillAttributeWeights(const TSharedPtr<const FManagedArrayCollection> SelectedCollection,const FCollectionAttributeKey & InAttributeKey,TArray<float> & OutAttributeValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135024)

Комментарий исходника

```
Fill the weight attribute values from the collection
```

<a id="sym-135994"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetWeightAttributeKey

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 77 · prototype

```
UE_API FCollectionAttributeKey FDataflowCollectionAddScalarVertexPropertyNode::GetWeightAttributeKey(UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135025)

Комментарий исходника

```
Get the weights attribute key to retrieve/set the weight values
```

<a id="sym-135995"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::Evaluate

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 84 · prototype

```
UE_API void FDataflowCollectionAddScalarVertexPropertyNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135023)

<a id="sym-135996"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeToVisualize

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 85 · prototype

```
FAttributeKey FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeToVisualize(UE::Dataflow::FContext & Context,const FName OutputName,const FName RenderGroup) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135038)

<a id="sym-135997"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetSupportedViewModes

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 88 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetSupportedViewModes(UE::Dataflow::FContext & Context,TArray<FName> & OutViewModeNames) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135026)

Комментарий исходника

```
~ Begin - FDataflowVertexAttributeEditableNode API
```

<a id="sym-135998"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 89 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetVertexAttributeValues(UE::Dataflow::FContext & Context,TArray<float> & OutValues) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135027)

<a id="sym-135999"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::SetVertexAttributeValues

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 90 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::SetVertexAttributeValues(UE::Dataflow::FContext & Context,const TArray<float> & InValues,const TArray<int32> & InWeightIndices)
```

[Разбор связанной реализации](symbols-0136.md#sym-135028)

<a id="sym-136000"></a>

## FDataflowCollectionAddScalarVertexPropertyNode::GetExtraVertexMapping

Plugins/Dataflow/Source/DataflowNodes/Public/Dataflow/DataflowCollectionAddScalarVertexPropertyNode.h, строка 91 · prototype

```
void FDataflowCollectionAddScalarVertexPropertyNode::GetExtraVertexMapping(UE::Dataflow::FContext & Context,FName SelectedViewMode,TArray<int32> & OutMappingToWeight,TArray<TArray<int32>> & OutMappingFromWeight) const
```

[Разбор связанной реализации](symbols-0136.md#sym-135029)

