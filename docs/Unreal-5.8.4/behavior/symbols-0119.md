# Записи 118001–119000

[По модулям](README.md) · [Предыдущий том](symbols-0118.md) · [Следующий том](symbols-0120.md)

<a id="sym-118001"></a>

## SClothAnimationScrubPanel::OnValueChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 52 · prototype

```
void SClothAnimationScrubPanel::OnValueChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0118.md#sym-117981)

<a id="sym-118002"></a>

## SClothAnimationScrubPanel::OnBeginSliderMovement

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 53 · prototype

```
void SClothAnimationScrubPanel::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0118.md#sym-117982)

<a id="sym-118003"></a>

## SClothAnimationScrubPanel::GetPlaybackMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 55 · prototype

```
EPlaybackMode::Type SClothAnimationScrubPanel::GetPlaybackMode() const
```

[Разбор связанной реализации](symbols-0118.md#sym-117980)

<a id="sym-118004"></a>

## SClothAnimationScrubPanel::GetScrubValue

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 56 · prototype

```
float SClothAnimationScrubPanel::GetScrubValue() const
```

[Разбор связанной реализации](symbols-0118.md#sym-117985)

<a id="sym-118005"></a>

## SClothAnimationScrubPanel::GetPreviewAnimationInstance

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 58 · prototype

```
UAnimSingleNodeInstance * SClothAnimationScrubPanel::GetPreviewAnimationInstance()
```

[Разбор связанной реализации](symbols-0118.md#sym-117987)

<a id="sym-118006"></a>

## SClothAnimationScrubPanel::GetPreviewAnimationInstance

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 59 · prototype

```
const UAnimSingleNodeInstance * SClothAnimationScrubPanel::GetPreviewAnimationInstance() const
```

[Разбор связанной реализации](symbols-0118.md#sym-117988)

<a id="sym-118007"></a>

## SClothAnimationScrubPanel::GetNumberOfKeys

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 61 · prototype

```
uint32 SClothAnimationScrubPanel::GetNumberOfKeys() const
```

[Разбор связанной реализации](symbols-0118.md#sym-117983)

<a id="sym-118008"></a>

## SClothAnimationScrubPanel::GetSequenceLength

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 62 · prototype

```
float SClothAnimationScrubPanel::GetSequenceLength() const
```

[Разбор связанной реализации](symbols-0118.md#sym-117984)

<a id="sym-118009"></a>

## SClothAnimationScrubPanel::GetDisplayDrag

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothAnimationScrubPanel.h, строка 64 · prototype

```
bool SClothAnimationScrubPanel::GetDisplayDrag() const
```

[Разбор связанной реализации](symbols-0118.md#sym-117986)

<a id="sym-118010"></a>

## SClothCollectionOutlinerRow::Construct

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 11 · function

```
void SClothCollectionOutlinerRow::Construct(const FArguments & InArgs,TSharedRef<STableViewBase> OwnerTableView,const TSharedPtr<const FClothCollectionHeaderData> & InHeaderData,const TSharedPtr<const FClothCollectionItem> & InItemToEdit)
```

AST · строки 11–23

```
16 Записывает в HeaderData значение InHeaderData
17 Записывает в Item значение InItemToEdit
19 Вызывает SMultiColumnTableRow<TSharedPtr<const FClothCollectionItem>>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) , OwnerTableView)
```

<a id="sym-118011"></a>

## SClothCollectionOutlinerRow::GenerateWidgetForColumn

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 26 · function

```
TSharedRef<SWidget> SClothCollectionOutlinerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 26–43

```
28 Объявляет — int32 FoundIndex;
29 Если (HeaderData->AttributeNames.Find(ColumnName, FoundIndex))
31   Объявляет — const FString& AttrValue = Item->AttributeValues[FoundIndex];
33   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(FText::FromString(AttrValue)) ]
42 Возвращает SNullWidget::NullWidget
```

<a id="sym-118012"></a>

## SClothCollectionOutliner::Construct

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 46 · function

```
void SClothCollectionOutliner::Construct(const FArguments & InArgs)
```

AST · строки 46–104

```
48 Записывает в ClothCollection значение InArgs._ClothCollection
49 Записывает в SelectedGroupName значение InArgs._SelectedGroupName
51 Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Visible)
55 Если (ClothCollection.IsValid())
57   Вызывает RegenerateHeader()
58   Вызывает RepopulateListView()
61 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SelectedGroupNameComboBox, SComboBox<FName>) .OptionsSource(&ClothCollectionGroupNames) .OnSelectionChanged(SComboBox<FName>::FOnSelectionChanged::CreateLambda( [this](FName SelectedName, ESelectInfo::Type) { SetSelectedGroupName(SelectedName); })) .OnGenerateWidget(SComboBox<FName>::FOnGenerateWidget::CreateLambda( [](FName Item) { return SNew(STextBlock) .Text(FText::FromName(Item)); })) [ SNew(STextBlock) .Text_Lambda([this]() { return FText::FromName(GetSelectedGroupName()); }) ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0f, 3.f)) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(ListView, SListView<TSharedPtr<const FClothCollectionItem>>) .SelectionMode(ESelectionMode::None) .ListItemsSource(&ListItems) .OnGenerateRow(this, &SClothCollectionOutliner::GenerateRow) .HeaderRow(HeaderRowWidget) ] ] ]
```

<a id="sym-118013"></a>

## SClothCollectionOutliner::Construct::__anonaae1c3580102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 72 · function

```
SClothCollectionOutliner::Construct::__anonaae1c3580102(FName SelectedName, ESelectInfo::Type)
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this]
73 Вызывает SetSelectedGroupName(SelectedName)
```

<a id="sym-118014"></a>

## SClothCollectionOutliner::Construct::__anonaae1c3580202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 77 · function

```
SClothCollectionOutliner::Construct::__anonaae1c3580202(FName Item)
```

Лямбда AST · строки 77–80

```
76 Захват лямбды — []
78 Возвращает SNew(STextBlock) .Text(FText::FromName(Item))
```

<a id="sym-118015"></a>

## SClothCollectionOutliner::Construct::__anonaae1c3580302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 84 · function

```
SClothCollectionOutliner::Construct::__anonaae1c3580302()
```

Лямбда AST · строки 84–86

```
83 Захват лямбды — [this]
85 Возвращает FText::FromName(GetSelectedGroupName())
```

<a id="sym-118016"></a>

## SClothCollectionOutliner::SetClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 106 · function

```
void SClothCollectionOutliner::SetClothCollection(TSharedPtr<FManagedArrayCollection> InClothCollection)
```

AST · строки 106–140

```
108 Если (!InClothCollection.IsValid() && ClothCollection.IsValid())
111   Записывает в SavedLastValidGroupName значение SelectedGroupName
113 Иначе
113   Если (InClothCollection.IsValid() && !ClothCollection.IsValid())
116     Записывает в SelectedGroupName значение SavedLastValidGroupName
119 Записывает в ClothCollection значение InClothCollection
121 Если (ClothCollection.IsValid())
123   Записывает в ClothCollectionGroupNames значение ClothCollection->GroupNames()
124   Вызывает RegenerateHeader()
125   Вызывает RepopulateListView()
127 Иначе
129   Вызывает ClothCollectionGroupNames.Reset()
130   Вызывает HeaderRowWidget->ClearColumns()
131   Если (HeaderData)
133     Вызывает HeaderData->AttributeNames.Empty()
135   Вызывает ListItems.Empty()
136   Записывает в SelectedGroupName значение FName()
139 Вызывает SelectedGroupNameComboBox->RefreshOptions()
```

<a id="sym-118017"></a>

## SClothCollectionOutliner::SetSelectedGroupName

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 142 · function

```
void SClothCollectionOutliner::SetSelectedGroupName(const FName & InSelectedGroupName)
```

AST · строки 142–148

```
144 Записывает в SelectedGroupName значение InSelectedGroupName
146 Вызывает RegenerateHeader()
147 Вызывает RepopulateListView()
```

<a id="sym-118018"></a>

## SClothCollectionOutliner::GetSelectedGroupName

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 150 · function

```
const FName & SClothCollectionOutliner::GetSelectedGroupName() const
```

Границы Ctags · строки 150–153

```
152 Возвращает SelectedGroupName
```

<a id="sym-118019"></a>

## SClothCollectionOutliner::RegenerateHeader

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 155 · function

```
void SClothCollectionOutliner::RegenerateHeader()
```

AST · строки 155–185

```
157 Объявляет — constexpr float CustomFillWidth = 2.0f;
159 Если (!ClothCollection.IsValid())
161   Завершает вызов без значения
164 Вызывает HeaderRowWidget->ClearColumns()
166 Записывает в HeaderData значение MakeShared<FClothCollectionHeaderData>()
167 Вызывает HeaderData->AttributeNames.Add(FClothCollectionHeaderData::ColumnZeroName)
168 Вызывает HeaderData->AttributeNames.Append(ClothCollection->AttributeNames(SelectedGroupName))
170 Объявляет — int32 UnnamedCount = 0;
171 Цикл — for (int32 AttributeNameIndex = 0; AttributeNameIndex < HeaderData->AttributeNames.Num(); ++AttributeNameIndex)
173   Объявляет — FName AttrName = HeaderData->AttributeNames[AttributeNameIndex];
174   Если (AttrName == NAME_None)
176     Записывает в AttrName значение FName(FString::Format(TEXT("Unnamed{0}"), { UnnamedCount++ }))
179   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::Column(AttrName) .DefaultLabel(FText::FromName(AttrName)) .FillWidth(CustomFillWidth) )
```

<a id="sym-118020"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 190 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const T & Value)
```

Возвращает результат Value.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает Value.ToString()
```

<a id="sym-118021"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 195 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(float Value)
```

Возвращает результат FString::SanitizeFloat с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FString::SanitizeFloat(Value)
```

<a id="sym-118022"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 200 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(int32 Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FString::FromInt(Value)
```

<a id="sym-118023"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 205 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(uint8 Value)
```

Возвращает результат FString::FromInt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает FString::FromInt(Value)
```

<a id="sym-118024"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 210 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const FString & Value)
```

AST · строки 210–213

```
212 Возвращает Value
```

<a id="sym-118025"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 215 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const FIntVector2 & Value)
```

AST · строки 215–218

```
217 Возвращает FString::Printf(TEXT("X=%d Y=%d"), Value.X, Value.Y)
```

<a id="sym-118026"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 221 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const TArray<T> & Array)
```

AST · строки 221–234

```
223 Объявляет — FString Out;
224 Цикл — for ( int32 ArrayIndex = 0; ArrayIndex < Array.Num(); ++ArrayIndex )
226   Обновляет Out операцией += с AttributeValueToString(Array[ArrayIndex])
228   Если (ArrayIndex != Array.Num() - 1)
230     Обновляет Out операцией += с "; "
233 Возвращает Out
```

<a id="sym-118027"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 237 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const TSet<T> & Set)
```

AST · строки 237–251

```
239 Объявляет — FString Out;
240 Объявляет — typename TSet<T>::TConstIterator Iter = Set.CreateConstIterator();
241 Цикл с условием — while(Iter)
243   Обновляет Out операцией += с AttributeValueToString(*Iter)
245   Если (++Iter)
247     Обновляет Out операцией += с "; "
250 Возвращает Out
```

<a id="sym-118028"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 254 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const FManagedArrayCollection & ClothCollection,const FName & AttributeName,const FName & GroupName,int32 AttributeArrayIndex)
```

AST · строки 254–263

```
256 Объявляет — const TManagedArray<T>* const Array = ClothCollection.FindAttributeTyped<T>(AttributeName, GroupName);
257 Если (Array == nullptr)
259   Возвращает FString("(Unknown Attribute)")
262 Возвращает AttributeValueToString((*Array)[AttributeArrayIndex])
```

<a id="sym-118029"></a>

## ClothCollectionOutlinerHelpers::AttributeValueToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 265 · function

```
FString ClothCollectionOutlinerHelpers::AttributeValueToString(const FManagedArrayCollection & ClothCollection,const FName & AttributeName,const FName & GroupName,int32 AttributeArrayIndex)
```

AST · строки 265–327

```
267 Объявляет — const FManagedArrayCollection::EArrayType ArrayType = ClothCollection.GetAttributeType(AttributeName, GroupName);
269 Объявляет — FString ValueAsString;
271 Выбор ветви — switch (ArrayType)
273   Ветка FManagedArrayCollection::EArrayType::FVectorType
274     Записывает в ValueAsString значение AttributeValueToString<FVector3f>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
275     Выходит из ближайшего цикла или switch — break;
276   Ветка FManagedArrayCollection::EArrayType::FVector2DType
277     Записывает в ValueAsString значение AttributeValueToString<FVector2f>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
278     Выходит из ближайшего цикла или switch — break;
279   Ветка FManagedArrayCollection::EArrayType::FFloatType
280     Записывает в ValueAsString значение AttributeValueToString<float>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
281     Выходит из ближайшего цикла или switch — break;
282   Ветка FManagedArrayCollection::EArrayType::FIntVectorType
283     Записывает в ValueAsString значение AttributeValueToString<FIntVector3>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка FManagedArrayCollection::EArrayType::FVector2DArrayType
286     Записывает в ValueAsString значение AttributeValueToString<TArray<FVector2f>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
287     Выходит из ближайшего цикла или switch — break;
288   Ветка FManagedArrayCollection::EArrayType::FLinearColorType
289     Записывает в ValueAsString значение AttributeValueToString<FLinearColor>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка FManagedArrayCollection::EArrayType::FInt32Type
292     Записывает в ValueAsString значение AttributeValueToString<int32>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
293     Выходит из ближайшего цикла или switch — break;
294   Ветка FManagedArrayCollection::EArrayType::FInt32ArrayType
295     Записывает в ValueAsString значение AttributeValueToString<TArray<int32>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
296     Выходит из ближайшего цикла или switch — break;
297   Ветка FManagedArrayCollection::EArrayType::FFloatArrayType
298     Записывает в ValueAsString значение AttributeValueToString<TArray<float>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
299     Выходит из ближайшего цикла или switch — break;
300   Ветка FManagedArrayCollection::EArrayType::FStringType
301     Записывает в ValueAsString значение AttributeValueToString<FString>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
302     Выходит из ближайшего цикла или switch — break;
303   Ветка FManagedArrayCollection::EArrayType::FIntVector2Type
304     Записывает в ValueAsString значение AttributeValueToString<FIntVector2>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
305     Выходит из ближайшего цикла или switch — break;
306   Ветка FManagedArrayCollection::EArrayType::FIntVector2ArrayType
307     Записывает в ValueAsString значение AttributeValueToString<TArray<FIntVector2>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
308     Выходит из ближайшего цикла или switch — break;
309   Ветка FManagedArrayCollection::EArrayType::FIntArrayType
310     Записывает в ValueAsString значение AttributeValueToString<TSet<int32>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
311     Выходит из ближайшего цикла или switch — break;
312   Ветка FManagedArrayCollection::EArrayType::FUInt8Type
313     Записывает в ValueAsString значение AttributeValueToString<uint8>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
314     Выходит из ближайшего цикла или switch — break;
315   Ветка FManagedArrayCollection::EArrayType::FIntVector3ArrayType
316     Записывает в ValueAsString значение AttributeValueToString<TArray<FIntVector3>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
317     Выходит из ближайшего цикла или switch — break;
318   Ветка FManagedArrayCollection::EArrayType::FVector4fArrayType
319     Записывает в ValueAsString значение AttributeValueToString<TArray<FVector4f>>(ClothCollection, AttributeName, GroupName, AttributeArrayIndex)
320     Выходит из ближайшего цикла или switch — break;
321   Ветка default
322     Вызывает ensure(false)
323     Записывает в ValueAsString значение "(Unknown Data Type)"
326 Возвращает ValueAsString
```

<a id="sym-118030"></a>

## SClothCollectionOutliner::RepopulateListView

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 330 · function

```
void SClothCollectionOutliner::RepopulateListView()
```

AST · строки 330–363

```
332 Вызывает ListItems.Empty()
334 Если (!ClothCollection.IsValid())
336   Завершает вызов без значения
339 Объявляет — const int32 NumElements = ClothCollection->NumElements(SelectedGroupName);
341 Цикл — for (int32 ElementIndex = 0; ElementIndex < NumElements; ++ElementIndex)
343   Объявляет — const TSharedPtr<FClothCollectionItem> NewItem = MakeShared<FClothCollectionItem>();
344   Вызывает NewItem->AttributeValues.SetNum(HeaderData->AttributeNames.Num())
346   Цикл — for (int32 AttributeNameIndex = 0; AttributeNameIndex < HeaderData->AttributeNames.Num(); ++AttributeNameIndex)
348     Объявляет — const FName& AttributeName = HeaderData->AttributeNames[AttributeNameIndex];
349     Если (AttributeName == FClothCollectionHeaderData::ColumnZeroName)
351       Записывает в NewItem->AttributeValues[AttributeNameIndex] значение FString::FromInt(ElementIndex)
353     Иначе
355       Записывает в NewItem->AttributeValues[AttributeNameIndex] значение ClothCollectionOutlinerHelpers::AttributeValueToString(*ClothCollection, AttributeName, SelectedGroupName, ElementIndex)
359   Вызывает ListItems.Add(NewItem)
362 Вызывает ListView->RequestListRefresh()
```

<a id="sym-118031"></a>

## SClothCollectionOutliner::GenerateRow

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.cpp, строка 365 · function

```
TSharedRef<ITableRow> SClothCollectionOutliner::GenerateRow(TSharedPtr<const FClothCollectionItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

Возвращает результат SNew с аргументами SClothCollectionOutlinerRow, OwnerTable, this->HeaderData, InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает SNew(SClothCollectionOutlinerRow, OwnerTable, this->HeaderData, InItem)
```

<a id="sym-118032"></a>

## SClothCollectionOutlinerRow::SLATE_BEGIN_ARGS

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 27 · function

```
SClothCollectionOutlinerRow::SLATE_BEGIN_ARGS(SClothCollectionOutlinerRow)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-118033"></a>

## SClothCollectionOutlinerRow::SLATE_ARGUMENT

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 28 · prototype

```
SClothCollectionOutlinerRow::SLATE_ARGUMENT(TSharedPtr<const FClothCollectionHeaderData>,HeaderData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-118034"></a>

## SClothCollectionOutlinerRow::GenerateWidgetForColumn

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 35 · prototype

```
TSharedRef<SWidget> SClothCollectionOutlinerRow::GenerateWidgetForColumn(const FName & ColumnName)
```

[Разбор связанной реализации](symbols-0119.md#sym-118011)

Комментарий исходника

```
SMultiColumnTableRow
```

<a id="sym-118035"></a>

## SClothCollectionOutliner::SLATE_BEGIN_ARGS

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 48 · function

```
SClothCollectionOutliner::SLATE_BEGIN_ARGS(SClothCollectionOutliner)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-118036"></a>

## SClothCollectionOutliner::SLATE_ARGUMENT

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 49 · prototype

```
SClothCollectionOutliner::SLATE_ARGUMENT(TSharedPtr<FManagedArrayCollection>,ClothCollection)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-118037"></a>

## SClothCollectionOutliner::SetClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 55 · prototype

```
void SClothCollectionOutliner::SetClothCollection(TSharedPtr<FManagedArrayCollection> ClothCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118016)

<a id="sym-118038"></a>

## SClothCollectionOutliner::SetSelectedGroupName

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 58 · prototype

```
void SClothCollectionOutliner::SetSelectedGroupName(const FName & SelectedGroupName)
```

[Разбор связанной реализации](symbols-0119.md#sym-118017)

Комментарий исходника

```
Changing the selected group name will also automatically rebuild the header and all rows
```

<a id="sym-118039"></a>

## SClothCollectionOutliner::GetSelectedGroupName

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 60 · prototype

```
const FName & SClothCollectionOutliner::GetSelectedGroupName() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118018)

<a id="sym-118040"></a>

## SClothCollectionOutliner::GenerateRow

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 62 · prototype

```
TSharedRef<ITableRow> SClothCollectionOutliner::GenerateRow(TSharedPtr<const FClothCollectionItem> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0119.md#sym-118031)

<a id="sym-118041"></a>

## SClothCollectionOutliner::RegenerateHeader

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 80 · prototype

```
void SClothCollectionOutliner::RegenerateHeader()
```

[Разбор связанной реализации](symbols-0119.md#sym-118019)

<a id="sym-118042"></a>

## SClothCollectionOutliner::RepopulateListView

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothCollectionOutliner.h, строка 81 · prototype

```
void SClothCollectionOutliner::RepopulateListView()
```

[Разбор связанной реализации](symbols-0119.md#sym-118030)

<a id="sym-118043"></a>

## SChaosClothAssetEditor3DViewport::Construct

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 24 · function

```
void SChaosClothAssetEditor3DViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

AST · строки 24–61

```
26 Объявляет — SAssetEditorViewport::FArguments ParentArgs;
27 Записывает в ParentArgs._EditorViewportClient значение InArgs._EditorViewportClient
28 Если (InArgs._ViewportSize.IsSet())
30   Записывает в ParentArgs._ViewportSize значение InArgs._ViewportSize
32 Записывает в ToolkitCommandList значение InArgs._ToolkitCommandList
33 Вызывает SAssetEditorViewport::Construct(ParentArgs, InViewportConstructionArgs)
34 Вызывает Client->VisibilityDelegate.BindSP(this, &SChaosClothAssetEditor3DViewport::IsVisible)
36 Операция — ViewportOverlay->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .FillWidth(1) .Padding(10.0f, 0.0f) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Visibility_Raw(this, &SChaosClothAssetEditor3DViewport::GetAnimControlVisibility) .Padding(10.0f, 2.0f) [ SNew(SClothAnimationScrubPanel, GetPreviewScene()) .ViewInputMin(this, &SChaosClothAssetEditor3DViewport::GetViewMinInput) .ViewInputMax(this, &SChaosClothAssetEditor3DViewport::GetViewMaxInput) ] ] ]
57 Если (TSharedPtr<UE::Chaos::ClothAsset::FChaosClothPreviewScene> PreviewScene = GetPreviewScene().Pin())
59   Вызывает UE::AdvancedPreviewScene::BindDefaultOnSettingsChangedHandler(PreviewScene, Client)
```

<a id="sym-118044"></a>

## SChaosClothAssetEditor3DViewport::GetPreviewScene

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 63 · function

```
TWeakPtr<UE::Chaos::ClothAsset::FChaosClothPreviewScene> SChaosClothAssetEditor3DViewport::GetPreviewScene()
```

AST · строки 63–67

```
65 Объявляет — const TSharedPtr<UE::Chaos::ClothAsset::FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<UE::Chaos::ClothAsset::FChaosClothAssetEditor3DViewportClient>(Client);
66 Возвращает ClothViewportClient->GetClothPreviewScene()
```

<a id="sym-118045"></a>

## SChaosClothAssetEditor3DViewport::GetPreviewScene

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 69 · function

```
TWeakPtr<const UE::Chaos::ClothAsset::FChaosClothPreviewScene> SChaosClothAssetEditor3DViewport::GetPreviewScene() const
```

AST · строки 69–73

```
71 Объявляет — const TSharedPtr<const UE::Chaos::ClothAsset::FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<UE::Chaos::ClothAsset::FChaosClothAssetEditor3DViewportClient>(Client);
72 Возвращает ClothViewportClient->GetClothPreviewScene()
```

<a id="sym-118046"></a>

## SChaosClothAssetEditor3DViewport::CreatePreviewProfileController

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 75 · function

```
TSharedPtr<IPreviewProfileController> SChaosClothAssetEditor3DViewport::CreatePreviewProfileController()
```

AST · строки 75–78

```
77 Возвращает MakeShared<FPreviewProfileController>()
```

<a id="sym-118047"></a>

## SChaosClothAssetEditor3DViewport::BindCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 80 · function

```
void SChaosClothAssetEditor3DViewport::BindCommands()
```

AST · строки 80–169

```
82 Объявляет — using namespace UE::Chaos::ClothAsset;
84 Вызывает SAssetEditorViewport::BindCommands()
85 Объявляет — const FChaosClothAssetEditorCommands& CommandInfos = FChaosClothAssetEditorCommands::Get();
87 Вызывает ToolkitCommandList->MapAction( CommandInfos.TogglePreviewWireframe, FExecuteAction::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); ClothViewportClient->EnableRenderMeshWireframe(!ClothViewportClient->RenderMeshWireframeEnabled()); }), FCanExecuteAction::CreateLambda([this]() { return true; }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client)->RenderMeshWireframeEnabled(); }))
97 Вызывает ToolkitCommandList->MapAction( CommandInfos.SoftResetSimulation, FExecuteAction::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); ClothViewportClient->SoftResetSimulation(); }), FCanExecuteAction::CreateLambda([this]() { return true; }), FIsActionChecked::CreateLambda([this]() { return false; }))
107 Вызывает ToolkitCommandList->MapAction( CommandInfos.HardResetSimulation, FExecuteAction::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); ClothViewportClient->HardResetSimulation(); }), FCanExecuteAction::CreateLambda([this]() { return true; }), FIsActionChecked::CreateLambda([this]() { return false; }))
118 Вызывает ToolkitCommandList->MapAction( CommandInfos.ToggleSimulationSuspended, FExecuteAction::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); const bool bIsSuspended = ClothViewportClient->IsSimulationSuspended(); if (bIsSuspended) { ClothViewportClient->ResumeSimulation(); } else { ClothViewportClient->SuspendSimulation(); } }), FCanExecuteAction::CreateLambda([this]() { return true; }), FIsActionChecked::CreateLambda([this]() { return StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client)->IsSimulationSuspended(); }) )
137 Вызывает ToolkitCommandList->MapAction( CommandInfos.LODAuto, FExecuteAction::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); ClothViewportClient->SetLODLevel(INDEX_NONE); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); return ClothViewportClient->IsLODSelected(INDEX_NONE); } ))
152 Вызывает ToolkitCommandList->MapAction( CommandInfos.LOD0, FExecuteAction::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); ClothViewportClient->SetLODLevel(0); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); return ClothViewportClient->IsLODSelected(0); } ))
```

<a id="sym-118048"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 90 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180102()
```

Лямбда AST · строки 90–93

```
89 Захват лямбды — [this]
91 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
92 Вызывает ClothViewportClient->EnableRenderMeshWireframe(!ClothViewportClient->RenderMeshWireframeEnabled())
```

<a id="sym-118049"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 94 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180202()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Возвращает true
```

<a id="sym-118050"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 95 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180302()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client)->RenderMeshWireframeEnabled()
```

<a id="sym-118051"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 100 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180402()
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [this]
101 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
102 Вызывает ClothViewportClient->SoftResetSimulation()
```

<a id="sym-118052"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 104 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180502()
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [this]
104 Возвращает true
```

<a id="sym-118053"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 105 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180602()
```

Лямбда AST · строки 105–105

```
105 Захват лямбды — [this]
105 Возвращает false
```

<a id="sym-118054"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 110 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180702()
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [this]
111 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
112 Вызывает ClothViewportClient->HardResetSimulation()
```

<a id="sym-118055"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 114 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180802()
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [this]
114 Возвращает true
```

<a id="sym-118056"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 115 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180902()
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [this]
115 Возвращает false
```

<a id="sym-118057"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 121 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180a02()
```

Лямбда AST · строки 121–133

```
120 Захват лямбды — [this]
122 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
124 Объявляет — const bool bIsSuspended = ClothViewportClient->IsSimulationSuspended();
125 Если (bIsSuspended)
127   Вызывает ClothViewportClient->ResumeSimulation()
129 Иначе
131   Вызывает ClothViewportClient->SuspendSimulation()
```

<a id="sym-118058"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180b02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 134 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180b02()
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [this]
134 Возвращает true
```

<a id="sym-118059"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180c02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 135 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180c02()
```

Лямбда AST · строки 135–135

```
135 Захват лямбды — [this]
135 Возвращает StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client)->IsSimulationSuspended()
```

<a id="sym-118060"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180d02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 140 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180d02()
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — [this]
141 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
142 Вызывает ClothViewportClient->SetLODLevel(INDEX_NONE)
```

<a id="sym-118061"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180e02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 146 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180e02()
```

Лямбда AST · строки 146–149

```
145 Захват лямбды — [this]
147 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
148 Возвращает ClothViewportClient->IsLODSelected(INDEX_NONE)
```

<a id="sym-118062"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180f02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 155 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75180f02()
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — [this]
156 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
157 Вызывает ClothViewportClient->SetLODLevel(0)
```

<a id="sym-118063"></a>

## SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75181002

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 161 · function

```
SChaosClothAssetEditor3DViewport::BindCommands::__anon60ac75181002()
```

Лямбда AST · строки 161–164

```
160 Захват лямбды — [this]
162 Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
163 Возвращает ClothViewportClient->IsLODSelected(0)
```

<a id="sym-118064"></a>

## SChaosClothAssetEditor3DViewport::BuildViewportToolbar

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 171 · function

```
TSharedPtr<SWidget> SChaosClothAssetEditor3DViewport::BuildViewportToolbar()
```

AST · строки 171–255

```
173 Объявляет — using namespace UE::Chaos::ClothAsset;
175 Объявляет — const FName ViewportToolbarName = "ChaosClothEditor.3DViewportToolbar";
177 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
179   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu(ViewportToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
180   Записывает в ToolbarMenu->StyleName значение "ViewportToolbar"
182   Вызывает ToolbarMenu->AddSection("Left")
185   Объявляет — FToolMenuSection& RightSection = ToolbarMenu->AddSection("Right");
186   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
188   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
191   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
192   Объявляет — UToolMenu* ViewModesMenu = UToolMenus::Get()->ExtendMenu(UToolMenus::JoinMenuPaths(ViewportToolbarName, "ViewModes"));
193   Объявляет — FToolMenuSection& ViewSection = ViewModesMenu->FindOrAddSection("Cloth", LOCTEXT("ClothViewModeSection", "Cloth"));
195   Объявляет — FToolMenuEntry& WireframeEntry = ViewSection.AddMenuEntry(FChaosClothAssetEditorCommands::Get().TogglePreviewWireframe);
196   Вызывает WireframeEntry.SetShowInToolbarTopLevel(true)
197   Записывает в WireframeEntry.ToolBarData.ResizeParams.ClippingPriority значение 2000
202   Вызывает RightSection.AddDynamicEntry("DynamicLOD", FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { if (UUnrealEdViewportToolbarContext* Context = Section.FindContext<UUnrealEdViewportToolbarContext>()) { if (TSharedPtr<SEditorViewport> EditorViewport = Context->Viewport.Pin()) { if (TSharedPtr<FEditorViewportClient> Client = EditorViewport->GetViewportClient()) { TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client); Section.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(ClothClient)); } } } }))
219   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateAssetViewerProfileSubmenu())
220   Объявляет — UToolMenu* AssetViewerMenu = UToolMenus::Get()->ExtendMenu(UToolMenus::JoinMenuPaths(ViewportToolbarName, "AssetViewerProfile"));
221   Объявляет — FToolMenuSection& SimulationSection = AssetViewerMenu->FindOrAddSection("SimulationControls", LOCTEXT("SimulationControlsSection", "Simulation Playback Controls"));
224   Объявляет — FToolMenuEntryToolBarData ToolBarData;
225   Записывает в ToolBarData.BlockGroupName значение "SimulationControlGroup"
226   Записывает в ToolBarData.LabelOverride значение FText::GetEmpty()
227   Записывает в ToolBarData.ResizeParams.ClippingPriority значение 2000
229   Объявляет — FToolMenuEntry& HardReset = SimulationSection.AddMenuEntry(FChaosClothAssetEditorCommands::Get().HardResetSimulation);
230   Записывает в HardReset.ToolBarData значение ToolBarData
231   Вызывает HardReset.SetShowInToolbarTopLevel(true)
233   Объявляет — FToolMenuEntry& SoftReset = SimulationSection.AddMenuEntry(FChaosClothAssetEditorCommands::Get().SoftResetSimulation);
234   Записывает в SoftReset.ToolBarData значение ToolBarData
235   Вызывает SoftReset.SetShowInToolbarTopLevel(true)
237   Объявляет — FToolMenuEntry& ToggleSimulation = SimulationSection.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleSimulationSuspended);
238   Записывает в ToggleSimulation.ToolBarData значение ToolBarData
239   Вызывает ToggleSimulation.SetShowInToolbarTopLevel(true)
244 Объявляет — FToolMenuContext Context;
246 Вызывает Context.AppendCommandList(GetCommandList())
247 Вызывает Context.AppendCommandList(ToolkitCommandList)
248 Вызывает Context.AddExtender(GetExtenders())
250 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
251 Вызывает Context.AddObject(ContextObject)
254 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, Context)
```

<a id="sym-118065"></a>

## SChaosClothAssetEditor3DViewport::BuildViewportToolbar::__anon60ac75181102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 203 · function

```
SChaosClothAssetEditor3DViewport::BuildViewportToolbar::__anon60ac75181102(FToolMenuSection& Section)
```

Лямбда AST · строки 203–215

```
202 Захват лямбды — []
204 Если (UUnrealEdViewportToolbarContext* Context = Section.FindContext<UUnrealEdViewportToolbarContext>())
206   Если (TSharedPtr<SEditorViewport> EditorViewport = Context->Viewport.Pin())
208     Если (TSharedPtr<FEditorViewportClient> Client = EditorViewport->GetViewportClient())
210       Объявляет — TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
211       Вызывает Section.AddEntry(UE::UnrealEd::CreatePreviewLODSelectionSubmenu(ClothClient))
```

<a id="sym-118066"></a>

## SChaosClothAssetEditor3DViewport::PopulateViewportOverlays

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 257 · function

```
void SChaosClothAssetEditor3DViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 257–270

```
259 Операция — Overlay->AddSlot() .Padding(FMargin(4.0f, 3.0f, 0.0f, 0.0f)) [ SNew(SBox) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimViewport.MessageText")) .Text(this, &SChaosClothAssetEditor3DViewport::GetViewportDisplayString) ] ]
```

<a id="sym-118067"></a>

## SChaosClothAssetEditor3DViewport::IsVisible

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 272 · function

```
bool SChaosClothAssetEditor3DViewport::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–276

```
275 Возвращает ViewportWidget.IsValid()
```

<a id="sym-118068"></a>

## SChaosClothAssetEditor3DViewport::OnFocusViewportToSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 278 · function

```
void SChaosClothAssetEditor3DViewport::OnFocusViewportToSelection()
```

AST · строки 278–289

```
280 Объявляет — using namespace UE::Chaos::ClothAsset;
282 Объявляет — const TSharedPtr<const FChaosClothAssetEditor3DViewportClient> ViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
283 Объявляет — const FBox PreviewBoundingBox = ViewportClient->PreviewBoundingBox();
285 Если (PreviewBoundingBox.IsValid && !(PreviewBoundingBox.Min == FVector::Zero() && PreviewBoundingBox.Max == FVector::Zero()))
287   Вызывает Client->FocusViewportOnBox(PreviewBoundingBox)
```

<a id="sym-118069"></a>

## SChaosClothAssetEditor3DViewport::GetViewportWidget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 291 · function

```
TSharedRef<class SEditorViewport> SChaosClothAssetEditor3DViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает SharedThis(this)
```

<a id="sym-118070"></a>

## SChaosClothAssetEditor3DViewport::GetViewportDisplayString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 296 · function

```
FText SChaosClothAssetEditor3DViewport::GetViewportDisplayString() const
```

AST · строки 296–305

```
298 Объявляет — using namespace UE::Chaos::ClothAsset;
299 Объявляет — TSharedRef<FChaosClothAssetEditor3DViewportClient> ViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(GetViewportClient()).ToSharedRef();
300 Если (FClothEditorSimulationVisualization* const Visualization = ViewportClient->GetSimulationVisualization().Pin().Get())
302   Возвращает Visualization->GetDisplayString(ViewportClient->GetPreviewClothComponent())
304 Возвращает FText()
```

<a id="sym-118071"></a>

## SChaosClothAssetEditor3DViewport::GetExtenders

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 307 · function

```
TSharedPtr<FExtender> SChaosClothAssetEditor3DViewport::GetExtenders() const
```

AST · строки 307–311

```
309 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
310 Возвращает Result
```

<a id="sym-118072"></a>

## SChaosClothAssetEditor3DViewport::GetViewMinInput

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 313 · function

```
float SChaosClothAssetEditor3DViewport::GetViewMinInput() const
```

AST · строки 313–316

```
315 Возвращает 0.0f
```

<a id="sym-118073"></a>

## SChaosClothAssetEditor3DViewport::GetViewMaxInput

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 318 · function

```
float SChaosClothAssetEditor3DViewport::GetViewMaxInput() const
```

AST · строки 318–334

```
320 Объявляет — using namespace UE::Chaos::ClothAsset;
323 Объявляет — const TSharedPtr<FChaosClothAssetEditor3DViewportClient> ClothViewportClient = StaticCastSharedPtr<FChaosClothAssetEditor3DViewportClient>(Client);
324 Объявляет — const TSharedPtr<FChaosClothPreviewScene> Scene = ClothViewportClient->GetClothPreviewScene().Pin();
325 Если (Scene)
327   Если (UAnimSingleNodeInstance* const PreviewInstance = Scene->GetPreviewAnimInstance())
329     Возвращает PreviewInstance->GetLength()
333 Возвращает 0.0f
```

<a id="sym-118074"></a>

## SChaosClothAssetEditor3DViewport::GetAnimControlVisibility

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.cpp, строка 336 · function

```
EVisibility SChaosClothAssetEditor3DViewport::GetAnimControlVisibility() const
```

AST · строки 336–342

```
338 Объявляет — using namespace UE::Chaos::ClothAsset;
340 Объявляет — const TSharedPtr<const FChaosClothPreviewScene> Scene = GetPreviewScene().Pin();
341 Возвращает (Scene && Scene->GetSkeletalMeshComponent() && Scene->GetSkeletalMeshComponent()->GetSkeletalMeshAsset() && Scene->GetPreviewAnimInstance()) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-118075"></a>

## SChaosClothAssetEditor3DViewport::SLATE_BEGIN_ARGS

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 26 · function

```
SChaosClothAssetEditor3DViewport::SLATE_BEGIN_ARGS(SChaosClothAssetEditor3DViewport)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-118076"></a>

## SChaosClothAssetEditor3DViewport::SLATE_ATTRIBUTE

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 27 · prototype

```
SChaosClothAssetEditor3DViewport::SLATE_ATTRIBUTE(FVector2D,ViewportSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-118077"></a>

## SChaosClothAssetEditor3DViewport::SLATE_ARGUMENT

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 28 · prototype

```
SChaosClothAssetEditor3DViewport::SLATE_ARGUMENT(TSharedPtr<FEditorViewportClient>,EditorViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-118078"></a>

## SChaosClothAssetEditor3DViewport::BindCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 35 · prototype

```
UE_API void SChaosClothAssetEditor3DViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118047)

Комментарий исходника

```
SAssetEditorViewport
```

<a id="sym-118079"></a>

## SChaosClothAssetEditor3DViewport::BuildViewportToolbar

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 36 · prototype

```
UE_API TSharedPtr<SWidget> SChaosClothAssetEditor3DViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0119.md#sym-118064)

<a id="sym-118080"></a>

## SChaosClothAssetEditor3DViewport::PopulateViewportOverlays

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 37 · prototype

```
UE_API void SChaosClothAssetEditor3DViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0119.md#sym-118066)

<a id="sym-118081"></a>

## SChaosClothAssetEditor3DViewport::IsVisible

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 38 · prototype

```
UE_API bool SChaosClothAssetEditor3DViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118067)

<a id="sym-118082"></a>

## SChaosClothAssetEditor3DViewport::OnFocusViewportToSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 40 · prototype

```
UE_API void SChaosClothAssetEditor3DViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0119.md#sym-118068)

<a id="sym-118083"></a>

## SChaosClothAssetEditor3DViewport::GetViewportWidget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 43 · prototype

```
UE_API TSharedRef<class SEditorViewport> SChaosClothAssetEditor3DViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0119.md#sym-118069)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider
```

<a id="sym-118084"></a>

## SChaosClothAssetEditor3DViewport::GetExtenders

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 44 · prototype

```
UE_API TSharedPtr<FExtender> SChaosClothAssetEditor3DViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118071)

<a id="sym-118085"></a>

## SChaosClothAssetEditor3DViewport::OnFloatingButtonClicked

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 45 · function

```
void SChaosClothAssetEditor3DViewport::OnFloatingButtonClicked()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-118086"></a>

## SChaosClothAssetEditor3DViewport::GetPreviewScene

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 53 · prototype

```
UE_API TWeakPtr<UE::Chaos::ClothAsset::FChaosClothPreviewScene> SChaosClothAssetEditor3DViewport::GetPreviewScene()
```

[Разбор связанной реализации](symbols-0119.md#sym-118044)

<a id="sym-118087"></a>

## SChaosClothAssetEditor3DViewport::GetPreviewScene

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 54 · prototype

```
UE_API TWeakPtr<const UE::Chaos::ClothAsset::FChaosClothPreviewScene> SChaosClothAssetEditor3DViewport::GetPreviewScene() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118045)

<a id="sym-118088"></a>

## SChaosClothAssetEditor3DViewport::CreatePreviewProfileController

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 56 · prototype

```
UE_API TSharedPtr<IPreviewProfileController> SChaosClothAssetEditor3DViewport::CreatePreviewProfileController()
```

[Разбор связанной реализации](symbols-0119.md#sym-118046)

<a id="sym-118089"></a>

## SChaosClothAssetEditor3DViewport::GetViewportDisplayString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 58 · prototype

```
UE_API FText SChaosClothAssetEditor3DViewport::GetViewportDisplayString() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118070)

<a id="sym-118090"></a>

## SChaosClothAssetEditor3DViewport::GetViewMinInput

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 60 · prototype

```
UE_API float SChaosClothAssetEditor3DViewport::GetViewMinInput() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118072)

<a id="sym-118091"></a>

## SChaosClothAssetEditor3DViewport::GetViewMaxInput

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 61 · prototype

```
UE_API float SChaosClothAssetEditor3DViewport::GetViewMaxInput() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118073)

<a id="sym-118092"></a>

## SChaosClothAssetEditor3DViewport::GetAnimControlVisibility

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditor3DViewport.h, строка 62 · prototype

```
UE_API EVisibility SChaosClothAssetEditor3DViewport::GetAnimControlVisibility() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118074)

<a id="sym-118093"></a>

## SChaosClothEditorAdvancedPreviewDetailsTab::SChaosClothEditorAdvancedPreviewDetailsTab

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorAdvancedPreviewDetailsTab.cpp, строка 7 · function

```
SChaosClothEditorAdvancedPreviewDetailsTab::SChaosClothEditorAdvancedPreviewDetailsTab()
```

AST · строки 7–17

```
8 Инициализирует — : SAdvancedPreviewDetailsTab()
10 Записывает в PropertyChangedDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddLambda([this](UObject* Object, struct FPropertyChangedEvent& Event) { if (Object->IsA<UChaosClothPreviewSceneDescription>()) { SettingsView->InvalidateCachedState(); } })
```

<a id="sym-118094"></a>

## SChaosClothEditorAdvancedPreviewDetailsTab::SChaosClothEditorAdvancedPreviewDetailsTab::__anon24b8b0960102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorAdvancedPreviewDetailsTab.cpp, строка 11 · function

```
SChaosClothEditorAdvancedPreviewDetailsTab::SChaosClothEditorAdvancedPreviewDetailsTab::__anon24b8b0960102(UObject* Object, struct FPropertyChangedEvent& Event)
```

Лямбда AST · строки 11–16

```
10 Захват лямбды — [this]
12 Если (Object->IsA<UChaosClothPreviewSceneDescription>())
14   Вызывает SettingsView->InvalidateCachedState()
```

<a id="sym-118095"></a>

## SChaosClothEditorAdvancedPreviewDetailsTab::~SChaosClothEditorAdvancedPreviewDetailsTab

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorAdvancedPreviewDetailsTab.cpp, строка 19 · function

```
SChaosClothEditorAdvancedPreviewDetailsTab::~SChaosClothEditorAdvancedPreviewDetailsTab()
```

Передаёт управление FCoreUObjectDelegates::OnObjectPropertyChanged.Remove с аргументами PropertyChangedDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(PropertyChangedDelegateHandle)
```

<a id="sym-118096"></a>

## SChaosClothEditorAdvancedPreviewDetailsTab::SChaosClothEditorAdvancedPreviewDetailsTab

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorAdvancedPreviewDetailsTab.h, строка 14 · prototype

```
UE_API SChaosClothEditorAdvancedPreviewDetailsTab::SChaosClothEditorAdvancedPreviewDetailsTab()
```

[Разбор связанной реализации](symbols-0119.md#sym-118093)

<a id="sym-118097"></a>

## SChaosClothEditorAdvancedPreviewDetailsTab::~SChaosClothEditorAdvancedPreviewDetailsTab

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorAdvancedPreviewDetailsTab.h, строка 15 · prototype

```
UE_API SChaosClothEditorAdvancedPreviewDetailsTab::~SChaosClothEditorAdvancedPreviewDetailsTab()
```

[Разбор связанной реализации](symbols-0119.md#sym-118095)

<a id="sym-118098"></a>

## SChaosClothAssetEditorRestSpaceViewport::Construct

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 18 · function

```
void SChaosClothAssetEditorRestSpaceViewport::Construct(const FArguments & InArgs,const FAssetEditorViewportConstructionArgs & InViewportConstructionArgs)
```

AST · строки 18–30

```
20 Записывает в RestSpaceViewportClient значение InArgs._RestSpaceViewportClient
22 Объявляет — SAssetEditorViewport::FArguments ParentArgs;
23 Записывает в ParentArgs._EditorViewportClient значение InArgs._RestSpaceViewportClient
24 Если (InArgs._ViewportSize.IsSet())
26   Записывает в ParentArgs._ViewportSize значение InArgs._ViewportSize
28 Вызывает SAssetEditorViewport::Construct(ParentArgs, InViewportConstructionArgs)
29 Вызывает Client->VisibilityDelegate.BindSP(this, &SChaosClothAssetEditorRestSpaceViewport::IsVisible)
```

<a id="sym-118099"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetEdMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 32 · function

```
UChaosClothAssetEditorMode * SChaosClothAssetEditorRestSpaceViewport::GetEdMode() const
```

AST · строки 32–42

```
34 Если (const FEditorModeTools* const EditorModeTools = Client->GetModeTools())
36   Если (UChaosClothAssetEditorMode* const ClothEdMode = Cast<UChaosClothAssetEditorMode>(EditorModeTools->GetActiveScriptableMode(UChaosClothAssetEditorMode::EM_ChaosClothAssetEditorModeId)))
38     Возвращает ClothEdMode
41 Возвращает nullptr
```

<a id="sym-118100"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 44 · function

```
void SChaosClothAssetEditorRestSpaceViewport::BindCommands()
```

AST · строки 44–293

```
46 Объявляет — using namespace UE::Chaos::ClothAsset;
48 Вызывает SAssetEditorViewport::BindCommands()
50 Объявляет — const FChaosClothAssetEditorCommands& CommandInfos = FChaosClothAssetEditorCommands::Get();
52 Вызывает CommandList->MapAction( CommandInfos.SetConstructionMode2D, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->SetConstructionViewMode(EClothPatternVertexType::Sim2D); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanChangeConstructionViewModeTo(EClothPatternVertexType::Sim2D); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->GetConstructionViewMode() == EClothPatternVertexType::Sim2D; } return false; }))
79 Вызывает CommandList->MapAction( CommandInfos.SetConstructionMode3D, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->SetConstructionViewMode(EClothPatternVertexType::Sim3D); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanChangeConstructionViewModeTo(EClothPatternVertexType::Sim3D); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->GetConstructionViewMode() == EClothPatternVertexType::Sim3D; } return false; }))
107 Вызывает CommandList->MapAction( CommandInfos.SetConstructionModeRender, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* ClothEdMode = GetEdMode()) { ClothEdMode->SetConstructionViewMode(EClothPatternVertexType::Render); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanChangeConstructionViewModeTo(EClothPatternVertexType::Render); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->GetConstructionViewMode() == EClothPatternVertexType::Render; } return false; }))
133 Вызывает CommandList->MapAction( CommandInfos.ToggleConstructionViewWireframe, FExecuteAction::CreateLambda([this]() { const FEditorModeTools* const EditorModeTools = Client->GetModeTools(); UChaosClothAssetEditorMode* const ClothEdMode = Cast<UChaosClothAssetEditorMode>(EditorModeTools->GetActiveScriptableMode(UChaosClothAssetEditorMode::EM_ChaosClothAssetEditorModeId)); if (ClothEdMode) { ClothEdMode->ToggleConstructionViewWireframe(); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanSetConstructionViewWireframeActive(); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->IsConstructionViewWireframeActive(); } return false; }))
162 Вызывает CommandList->MapAction( CommandInfos.ToggleConstructionViewSeams, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->ToggleConstructionViewSeams(); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanSetConstructionViewSeamsActive(); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->IsConstructionViewSeamsActive(); } return false; }))
188 Вызывает CommandList->MapAction( CommandInfos.ToggleConstructionViewSeamsCollapse, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->ToggleConstructionViewSeamsCollapse(); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanSetConstructionViewSeamsCollapse(); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->IsConstructionViewSeamsCollapseActive(); } return false; }))
214 Вызывает CommandList->MapAction( CommandInfos.TogglePatternColor, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->TogglePatternColor(); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanSetPatternColor(); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->IsPatternColorActive(); } return false; }))
240 Вызывает CommandList->MapAction( CommandInfos.ToggleMeshStats, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->ToggleMeshStats(); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanSetMeshStats(); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->IsMeshStatsActive(); } return false; }))
266 Вызывает CommandList->MapAction( CommandInfos.ToggleConstructionViewSurfaceNormals, FExecuteAction::CreateLambda([this]() { if (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { ClothEdMode->ToggleConstructionViewSurfaceNormals(); } }), FCanExecuteAction::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->CanSetConstructionViewSurfaceNormalsActive(); } return false; }), FIsActionChecked::CreateLambda([this]() { if (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode()) { return ClothEdMode->IsConstructionViewSurfaceNormalsActive(); } return false; }))
```

<a id="sym-118101"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 55 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0102()
```

Лямбда AST · строки 55–60

```
54 Захват лямбды — [this]
56 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
58   Вызывает ClothEdMode->SetConstructionViewMode(EClothPatternVertexType::Sim2D)
```

<a id="sym-118102"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 62 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0202()
```

Лямбда AST · строки 62–68

```
61 Захват лямбды — [this]
63 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
65   Возвращает ClothEdMode->CanChangeConstructionViewModeTo(EClothPatternVertexType::Sim2D)
67 Возвращает false
```

<a id="sym-118103"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 70 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0302()
```

Лямбда AST · строки 70–76

```
69 Захват лямбды — [this]
71 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
73   Возвращает ClothEdMode->GetConstructionViewMode() == EClothPatternVertexType::Sim2D
75 Возвращает false
```

<a id="sym-118104"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 82 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0402()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
85   Вызывает ClothEdMode->SetConstructionViewMode(EClothPatternVertexType::Sim3D)
```

<a id="sym-118105"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 89 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0502()
```

Лямбда AST · строки 89–95

```
88 Захват лямбды — [this]
90 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
92   Возвращает ClothEdMode->CanChangeConstructionViewModeTo(EClothPatternVertexType::Sim3D)
94 Возвращает false
```

<a id="sym-118106"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 97 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0602()
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [this]
98 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
100   Возвращает ClothEdMode->GetConstructionViewMode() == EClothPatternVertexType::Sim3D
102 Возвращает false
```

<a id="sym-118107"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 110 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0702()
```

Лямбда AST · строки 110–115

```
109 Захват лямбды — [this]
111 Если (UChaosClothAssetEditorMode* ClothEdMode = GetEdMode())
113   Вызывает ClothEdMode->SetConstructionViewMode(EClothPatternVertexType::Render)
```

<a id="sym-118108"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 117 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0802()
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — [this]
118 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
120   Возвращает ClothEdMode->CanChangeConstructionViewModeTo(EClothPatternVertexType::Render)
122 Возвращает false
```

<a id="sym-118109"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 125 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0902()
```

Лямбда AST · строки 125–131

```
124 Захват лямбды — [this]
126 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
128   Возвращает ClothEdMode->GetConstructionViewMode() == EClothPatternVertexType::Render
130 Возвращает false
```

<a id="sym-118110"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 136 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0a02()
```

Лямбда AST · строки 136–144

```
135 Захват лямбды — [this]
137 Объявляет — const FEditorModeTools* const EditorModeTools = Client->GetModeTools();
138 Объявляет — UChaosClothAssetEditorMode* const ClothEdMode = Cast<UChaosClothAssetEditorMode>(EditorModeTools->GetActiveScriptableMode(UChaosClothAssetEditorMode::EM_ChaosClothAssetEditorModeId));
140 Если (ClothEdMode)
142   Вызывает ClothEdMode->ToggleConstructionViewWireframe()
```

<a id="sym-118111"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0b02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 146 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0b02()
```

Лямбда AST · строки 146–152

```
145 Захват лямбды — [this]
147 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
149   Возвращает ClothEdMode->CanSetConstructionViewWireframeActive()
151 Возвращает false
```

<a id="sym-118112"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0c02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 154 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0c02()
```

Лямбда AST · строки 154–160

```
153 Захват лямбды — [this]
155 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
157   Возвращает ClothEdMode->IsConstructionViewWireframeActive()
159 Возвращает false
```

<a id="sym-118113"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0d02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 165 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0d02()
```

Лямбда AST · строки 165–170

```
164 Захват лямбды — [this]
166 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
168   Вызывает ClothEdMode->ToggleConstructionViewSeams()
```

<a id="sym-118114"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0e02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 172 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0e02()
```

Лямбда AST · строки 172–178

```
171 Захват лямбды — [this]
173 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
175   Возвращает ClothEdMode->CanSetConstructionViewSeamsActive()
177 Возвращает false
```

<a id="sym-118115"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0f02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 180 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b0f02()
```

Лямбда AST · строки 180–186

```
179 Захват лямбды — [this]
181 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
183   Возвращает ClothEdMode->IsConstructionViewSeamsActive()
185 Возвращает false
```

<a id="sym-118116"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1002

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 191 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1002()
```

Лямбда AST · строки 191–196

```
190 Захват лямбды — [this]
192 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
194   Вызывает ClothEdMode->ToggleConstructionViewSeamsCollapse()
```

<a id="sym-118117"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 198 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1102()
```

Лямбда AST · строки 198–204

```
197 Захват лямбды — [this]
199 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
201   Возвращает ClothEdMode->CanSetConstructionViewSeamsCollapse()
203 Возвращает false
```

<a id="sym-118118"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 206 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1202()
```

Лямбда AST · строки 206–212

```
205 Захват лямбды — [this]
207 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
209   Возвращает ClothEdMode->IsConstructionViewSeamsCollapseActive()
211 Возвращает false
```

<a id="sym-118119"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 217 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1302()
```

Лямбда AST · строки 217–222

```
216 Захват лямбды — [this]
218 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
220   Вызывает ClothEdMode->TogglePatternColor()
```

<a id="sym-118120"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 224 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1402()
```

Лямбда AST · строки 224–230

```
223 Захват лямбды — [this]
225 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
227   Возвращает ClothEdMode->CanSetPatternColor()
229 Возвращает false
```

<a id="sym-118121"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 232 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1502()
```

Лямбда AST · строки 232–238

```
231 Захват лямбды — [this]
233 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
235   Возвращает ClothEdMode->IsPatternColorActive()
237 Возвращает false
```

<a id="sym-118122"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 243 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1602()
```

Лямбда AST · строки 243–248

```
242 Захват лямбды — [this]
244 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
246   Вызывает ClothEdMode->ToggleMeshStats()
```

<a id="sym-118123"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 250 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1702()
```

Лямбда AST · строки 250–256

```
249 Захват лямбды — [this]
251 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
253   Возвращает ClothEdMode->CanSetMeshStats()
255 Возвращает false
```

<a id="sym-118124"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 258 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1802()
```

Лямбда AST · строки 258–264

```
257 Захват лямбды — [this]
259 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
261   Возвращает ClothEdMode->IsMeshStatsActive()
263 Возвращает false
```

<a id="sym-118125"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 269 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1902()
```

Лямбда AST · строки 269–274

```
268 Захват лямбды — [this]
270 Если (UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
272   Вызывает ClothEdMode->ToggleConstructionViewSurfaceNormals()
```

<a id="sym-118126"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 276 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1a02()
```

Лямбда AST · строки 276–282

```
275 Захват лямбды — [this]
277 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
279   Возвращает ClothEdMode->CanSetConstructionViewSurfaceNormalsActive()
281 Возвращает false
```

<a id="sym-118127"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1b02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 284 · function

```
SChaosClothAssetEditorRestSpaceViewport::BindCommands::__anonaa37218b1b02()
```

Лямбда AST · строки 284–290

```
283 Захват лямбды — [this]
285 Если (const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode())
287   Возвращает ClothEdMode->IsConstructionViewSurfaceNormalsActive()
289 Возвращает false
```

<a id="sym-118128"></a>

## SChaosClothAssetEditorRestSpaceViewport::BuildViewportToolbar

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 295 · function

```
TSharedPtr<SWidget> SChaosClothAssetEditorRestSpaceViewport::BuildViewportToolbar()
```

AST · строки 295–356

```
297 Объявляет — using namespace UE::Chaos::ClothAsset;
299 Объявляет — const FName ToolbarName = "ChaosClothEditor.RestSpaceViewportToolbar";
301 Если (!UToolMenus::Get()->IsMenuRegistered(ToolbarName))
303   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu(ToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
304   Записывает в ToolbarMenu->StyleName значение "ViewportToolbar"
306   Вызывает ToolbarMenu->AddSection("Left")
309   Объявляет — FToolMenuSection& RightSection = ToolbarMenu->AddSection("Right");
310   Записывает в RightSection.Alignment значение EToolMenuSectionAlign::Last
312   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateCameraSubmenu(UE::UnrealEd::FViewportCameraMenuOptions().ShowAll()))
316   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateViewModesSubmenu())
317   Объявляет — UToolMenu* ViewModesMenu = UToolMenus::Get()->ExtendMenu(UToolMenus::JoinMenuPaths(ToolbarName, "ViewModes"));
318   Объявляет — FToolMenuSection& ViewSection = ViewModesMenu->FindOrAddSection("Cloth", LOCTEXT("ClothViewModeSection", "Cloth"));
320   Объявляет — FToolMenuEntry& WireframeEntry = ViewSection.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewWireframe);
321   Вызывает WireframeEntry.SetShowInToolbarTopLevel(true)
322   Записывает в WireframeEntry.ToolBarData.ResizeParams.ClippingPriority значение 2000
324   Вызывает ViewSection.AddEntry(CreateDynamicLightIntensityItem())
329   Вызывает RightSection.AddEntry(UE::UnrealEd::CreateShowSubmenu( FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { FToolMenuSection& Section = InMenu->FindOrAddSection("Cloth", LOCTEXT("ClothShowMenu", "Chaos Cloth")); Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleMeshStats); Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewSeams); Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewSeamsCollapse); Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().TogglePatternColor); Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewSurfaceNormals); }) ))
342   Вызывает RightSection.AddEntry(CreateDynamicSimulationMenuItem())
346 Объявляет — FToolMenuContext Context;
348 Вызывает Context.AppendCommandList(GetCommandList())
349 Вызывает Context.AddExtender(GetExtenders())
351 Объявляет — UUnrealEdViewportToolbarContext* ContextObject = UE::UnrealEd::CreateViewportToolbarDefaultContext(SharedThis(this));
352 Вызывает Context.AddObject(ContextObject)
355 Возвращает UToolMenus::Get()->GenerateWidget(ToolbarName, Context)
```

<a id="sym-118129"></a>

## SChaosClothAssetEditorRestSpaceViewport::BuildViewportToolbar::__anonaa37218b1c02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 331 · function

```
SChaosClothAssetEditorRestSpaceViewport::BuildViewportToolbar::__anonaa37218b1c02(UToolMenu* InMenu)
```

Лямбда AST · строки 331–338

```
330 Захват лямбды — []
332 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection("Cloth", LOCTEXT("ClothShowMenu", "Chaos Cloth"));
333 Вызывает Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleMeshStats)
334 Вызывает Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewSeams)
335 Вызывает Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewSeamsCollapse)
336 Вызывает Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().TogglePatternColor)
337 Вызывает Section.AddMenuEntry(FChaosClothAssetEditorCommands::Get().ToggleConstructionViewSurfaceNormals)
```

<a id="sym-118130"></a>

## SChaosClothAssetEditorRestSpaceViewport::PopulateViewportOverlays

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 358 · function

```
void SChaosClothAssetEditorRestSpaceViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

AST · строки 358–368

```
360 Операция — Overlay->AddSlot() .Padding(FMargin(4.f, 4.f, 0.f, 0.f)) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text(this, &SChaosClothAssetEditorRestSpaceViewport::GetDisplayString) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("AnimViewport.MessageText")) ]
```

<a id="sym-118131"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetDisplayString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 370 · function

```
FText SChaosClothAssetEditorRestSpaceViewport::GetDisplayString() const
```

AST · строки 370–386

```
372 Если (const FEditorModeTools* const EditorModeTools = RestSpaceViewportClient->GetModeTools())
374   Если (UChaosClothAssetEditorMode* const ClothEdMode = Cast<UChaosClothAssetEditorMode>(EditorModeTools->GetActiveScriptableMode(UChaosClothAssetEditorMode::EM_ChaosClothAssetEditorModeId)))
376     Если (ClothEdMode->IsMeshStatsActive())
378       Объявляет — const int TriangleCount = ClothEdMode->GetConstructionViewTriangleCount();
379       Объявляет — const int VertexCount = ClothEdMode->GetConstructionViewVertexCount();
380       Объявляет — const FText MeshStats = FText::Format(LOCTEXT("RestSpaceMeshStats", "Tris: {0}, Verts: {1}"), TriangleCount, VertexCount);
381       Возвращает MeshStats
385 Возвращает FText()
```

<a id="sym-118132"></a>

## SChaosClothAssetEditorRestSpaceViewport::OnFocusViewportToSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 388 · function

```
void SChaosClothAssetEditorRestSpaceViewport::OnFocusViewportToSelection()
```

AST · строки 388–404

```
390 Объявляет — const UChaosClothAssetEditorMode* const ClothEdMode = GetEdMode();
392 Если (ClothEdMode)
394   Объявляет — const FBox BoundingBox = ClothEdMode->SelectionBoundingBox();
395   Если (BoundingBox.IsValid && !(BoundingBox.Min == FVector::Zero() && BoundingBox.Max == FVector::Zero()))
397     Вызывает Client->FocusViewportOnBox(BoundingBox)
400     Вызывает Client->OverrideNearClipPlane(UE_KINDA_SMALL_NUMBER)
401     Вызывает Client->OverrideFarClipPlane(0)
```

<a id="sym-118133"></a>

## SChaosClothAssetEditorRestSpaceViewport::IsVisible

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 406 · function

```
bool SChaosClothAssetEditorRestSpaceViewport::IsVisible() const
```

Возвращает результат ViewportWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–410

```
409 Возвращает ViewportWidget.IsValid()
```

<a id="sym-118134"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetViewportWidget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 412 · function

```
TSharedRef<class SEditorViewport> SChaosClothAssetEditorRestSpaceViewport::GetViewportWidget()
```

Возвращает результат SharedThis с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает SharedThis(this)
```

<a id="sym-118135"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetExtenders

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 417 · function

```
TSharedPtr<FExtender> SChaosClothAssetEditorRestSpaceViewport::GetExtenders() const
```

AST · строки 417–421

```
419 Объявляет — TSharedPtr<FExtender> Result(MakeShareable(new FExtender));
420 Возвращает Result
```

<a id="sym-118136"></a>

## SChaosClothAssetEditorRestSpaceViewport::OnFloatingButtonClicked

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.cpp, строка 423 · function

```
void SChaosClothAssetEditorRestSpaceViewport::OnFloatingButtonClicked()
```

AST · строки 423–425

```
424 Пустое тело функции.
```

<a id="sym-118137"></a>

## SChaosClothAssetEditorRestSpaceViewport::SLATE_BEGIN_ARGS

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 18 · function

```
SChaosClothAssetEditorRestSpaceViewport::SLATE_BEGIN_ARGS(SChaosClothAssetEditorRestSpaceViewport)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-118138"></a>

## SChaosClothAssetEditorRestSpaceViewport::SLATE_ATTRIBUTE

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 19 · prototype

```
SChaosClothAssetEditorRestSpaceViewport::SLATE_ATTRIBUTE(FVector2D,ViewportSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-118139"></a>

## SChaosClothAssetEditorRestSpaceViewport::SLATE_ARGUMENT

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 20 · prototype

```
SChaosClothAssetEditorRestSpaceViewport::SLATE_ARGUMENT(TSharedPtr<UE::Chaos::ClothAsset::FChaosClothEditorRestSpaceViewportClient>,RestSpaceViewportClient)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-118140"></a>

## SChaosClothAssetEditorRestSpaceViewport::BindCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 26 · prototype

```
UE_API void SChaosClothAssetEditorRestSpaceViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118100)

Комментарий исходника

```
SEditorViewport
```

<a id="sym-118141"></a>

## SChaosClothAssetEditorRestSpaceViewport::BuildViewportToolbar

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 27 · prototype

```
UE_API TSharedPtr<SWidget> SChaosClothAssetEditorRestSpaceViewport::BuildViewportToolbar()
```

[Разбор связанной реализации](symbols-0119.md#sym-118128)

<a id="sym-118142"></a>

## SChaosClothAssetEditorRestSpaceViewport::PopulateViewportOverlays

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 28 · prototype

```
UE_API void SChaosClothAssetEditorRestSpaceViewport::PopulateViewportOverlays(TSharedRef<SOverlay> Overlay)
```

[Разбор связанной реализации](symbols-0119.md#sym-118130)

<a id="sym-118143"></a>

## SChaosClothAssetEditorRestSpaceViewport::OnFocusViewportToSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 29 · prototype

```
UE_API void SChaosClothAssetEditorRestSpaceViewport::OnFocusViewportToSelection()
```

[Разбор связанной реализации](symbols-0119.md#sym-118132)

<a id="sym-118144"></a>

## SChaosClothAssetEditorRestSpaceViewport::IsVisible

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 30 · prototype

```
UE_API bool SChaosClothAssetEditorRestSpaceViewport::IsVisible() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118133)

<a id="sym-118145"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetViewportWidget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 33 · prototype

```
UE_API TSharedRef<class SEditorViewport> SChaosClothAssetEditorRestSpaceViewport::GetViewportWidget()
```

[Разбор связанной реализации](symbols-0119.md#sym-118134)

Комментарий исходника

```
ICommonEditorViewportToolbarInfoProvider
```

<a id="sym-118146"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetExtenders

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 34 · prototype

```
UE_API TSharedPtr<FExtender> SChaosClothAssetEditorRestSpaceViewport::GetExtenders() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118135)

<a id="sym-118147"></a>

## SChaosClothAssetEditorRestSpaceViewport::OnFloatingButtonClicked

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 35 · prototype

```
UE_API void SChaosClothAssetEditorRestSpaceViewport::OnFloatingButtonClicked()
```

[Разбор связанной реализации](symbols-0119.md#sym-118136)

<a id="sym-118148"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetEdMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 39 · prototype

```
UE_API UChaosClothAssetEditorMode * SChaosClothAssetEditorRestSpaceViewport::GetEdMode() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118099)

<a id="sym-118149"></a>

## SChaosClothAssetEditorRestSpaceViewport::GetDisplayString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Private/ChaosClothAsset/SClothEditorRestSpaceViewport.h, строка 41 · prototype

```
UE_API FText SChaosClothAssetEditorRestSpaceViewport::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118131)

<a id="sym-118150"></a>

## UE::Chaos::ClothAsset::FLegacyClothingConverter::Convert

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Public/ChaosClothAsset/LegacyClothingConverter.h, строка 57 · prototype

```
UE_API FLegacyClothingConverterResult UE::Chaos::ClothAsset::FLegacyClothingConverter::Convert(const UClothingAssetCommon * SourceAsset,const FString & OutputPackagePath,const FString & AssetName)
```

[Разбор связанной реализации](symbols-0118.md#sym-117965)

Комментарий исходника

```
Create a new UChaosClothAsset at OutputPackagePath/AssetName from the legacy template and
bake the legacy values onto it.
```

<a id="sym-118151"></a>

## UE::Chaos::ClothAsset::FLegacyClothingConverter::ConvertInto

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditor/Public/ChaosClothAsset/LegacyClothingConverter.h, строка 67 · prototype

```
UE_API FLegacyClothingConverterResult UE::Chaos::ClothAsset::FLegacyClothingConverter::ConvertInto(const UClothingAssetCommon * SourceAsset,UChaosClothAsset * TargetAsset)
```

[Разбор связанной реализации](symbols-0118.md#sym-117966)

Комментарий исходника

```
Convert into an existing UChaosClothAsset (mutating it in place). The target's embedded
Dataflow is reset to a duplicate of the legacy conversion template, then all legacy values
are baked onto the graph + variable overrides as in Convert().
```

<a id="sym-118152"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetEditorToolsModule::StartupModule

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ChaosClothAssetEditorToolsModule.cpp, строка 23 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetEditorToolsModule::StartupModule()
```

AST · строки 23–86

```
25 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
27 Объявляет — const TSharedRef<const FClothToolActionCommandBindings> ClothToolActions = MakeShared<FClothToolActionCommandBindings>();
29 Объявляет — UClothEditorWeightMapPaintToolBuilder* FallbackBuilder = NewObject<UClothEditorWeightMapPaintToolBuilder>();
30 Объявляет — UDataflowEditorVertexAttributePaintToolBuilder* WeightMapBuilder = NewObject<UDataflowEditorVertexAttributePaintToolBuilder>();
31 Вызывает WeightMapBuilder->SetFallbackToolBuilder(FallbackBuilder)
33 Вызывает ToolRegistry.AddNodeToToolMapping(FChaosClothAssetWeightMapNode::StaticType(), // Node type WeightMapBuilder, // Tool builder ClothToolActions, // Tool action bindings FSlateIcon(FName("ClothStyle"), FName("ChaosClothAssetEditor.AddWeightMapNode")), // Button icon (see FChaosClothAssetEditorStyle) LOCTEXT("AddWeightMapNodeButtonText", "Cloth Weight Map"), FName("Cloth"))
39 Вызывает ToolRegistry.AddNodeToToolMapping(FChaosClothAssetSelectionNode_v2::StaticType(), NewObject<UClothMeshSelectionToolBuilder>(), ClothToolActions, FSlateIcon(FName("ClothStyle"), FName("ChaosClothAssetEditor.AddMeshSelectionNode")), LOCTEXT("AddSelectionNodeButtonText", "Cloth Mesh Selection"), FName("Cloth"))
45 Вызывает ToolRegistry.AddNodeToToolMapping(FChaosClothAssetTransferSkinWeightsNode::StaticType(), NewObject<UClothTransferSkinWeightsToolBuilder>(), ClothToolActions, FSlateIcon(FName("ClothStyle"), FName("ChaosClothAssetEditor.AddTransferSkinWeightsNode")), LOCTEXT("AddTransferSkinWeightNodeButtonText", "Cloth Skinning Transfer"), FName("Cloth"))
51 Объявляет — const FSlateIcon ChaosClothAssetIcon("ClothAssetEditorStyle", "ClassThumbnail.ChaosClothAsset");
53 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosClothAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosClothAsset/DF_EmptyClothAssetTemplate.DF_EmptyClothAssetTemplate")), .DisplayName = LOCTEXT("SelectEmptyTemplate", "Empty Dataflow"), .Tooltip = LOCTEXT("SelectEmptyTemplateTooltip", "Add an empty Dataflow graph with a Cloth Asset Terminal node.\n(Requires the ChaosClothAssetDataflowNodes plug-in.)"), .Icon = ChaosClothAssetIcon })
62 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosClothAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosClothAsset/DF_StaticMeshClothTemplate.DF_StaticMeshClothTemplate")), .DisplayName = LOCTEXT("SelectStaticMeshClothTemplate", "Static Mesh Cloth"), .Tooltip = LOCTEXT("SelectStaticMeshClothTemplateTooltip", "Add a Dataflow graph that builds a Cloth Asset from Static Meshes.\n(Requires the ChaosClothAssetDataflowNodes plug-in.)"), .Icon = ChaosClothAssetIcon })
70 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosClothAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosClothAsset/DF_SkeletalMeshClothTemplate.DF_SkeletalMeshClothTemplate")), .DisplayName = LOCTEXT("SelectSkeletalMeshClothTemplate", "Skeletal Mesh Cloth"), .Tooltip = LOCTEXT("SelectSkeletalMeshClothTemplateTooltip", "Add a Dataflow graph that builds a Cloth Asset from Skeletal Meshes.\n(Requires the ChaosClothAssetDataflowNodes plug-in.)"), .Icon = ChaosClothAssetIcon })
78 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosClothAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosClothAsset/ClothAssetTemplate.ClothAssetTemplate")), .DisplayName = LOCTEXT("SelectUsdClothTemplate", "USD Cloth"), .Tooltip = LOCTEXT("SelectUsdClothTemplateTooltip", "Add a Dataflow graph that builds a Cloth Asset from an imported USD Cloth.\n(Requires the ChaosClothAssetDataflowNodes and ChaosClothAssetUsdDataflowNodes plug-ins.)"), .Icon = ChaosClothAssetIcon })
```

<a id="sym-118153"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetEditorToolsModule::ShutdownModule

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ChaosClothAssetEditorToolsModule.cpp, строка 88 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetEditorToolsModule::ShutdownModule()
```

AST · строки 88–94

```
90 Объявляет — UE::Dataflow::FDataflowToolRegistry& ToolRegistry = UE::Dataflow::FDataflowToolRegistry::Get();
91 Вызывает ToolRegistry.RemoveNodeToToolMapping(FChaosClothAssetWeightMapNode::StaticType())
92 Вызывает ToolRegistry.RemoveNodeToToolMapping(FChaosClothAssetSelectionNode_v2::StaticType())
93 Вызывает ToolRegistry.RemoveNodeToToolMapping(FChaosClothAssetTransferSkinWeightsNode::StaticType())
```

<a id="sym-118154"></a>

## UClothEditorContextObject::Init

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorContextObject.cpp, строка 11 · function

```
void UClothEditorContextObject::Init(TWeakPtr<SDataflowGraphEditor> InDataflowGraphEditor,TWeakPtr<UE::Dataflow::FEngineContext> InDataflowContext,UE::Chaos::ClothAsset::EClothPatternVertexType InConstructionViewMode,TWeakPtr<FManagedArrayCollection> InSelectedClothCollection,bool bInUsingInputCollection)
```

AST · строки 11–18

```
13 Записывает в DataflowGraphEditor значение InDataflowGraphEditor
14 Записывает в DataflowContext значение InDataflowContext
15 Записывает в ConstructionViewMode значение InConstructionViewMode
16 Записывает в SelectedClothCollection значение InSelectedClothCollection
17 Записывает в bUsingInputCollection значение bInUsingInputCollection
```

<a id="sym-118155"></a>

## UClothEditorContextObject::SetClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorContextObject.cpp, строка 20 · function

```
void UClothEditorContextObject::SetClothCollection(UE::Chaos::ClothAsset::EClothPatternVertexType ViewMode,TWeakPtr<FManagedArrayCollection> ClothCollection,bool bInUsingInputCollection)
```

AST · строки 20–25

```
22 Записывает в ConstructionViewMode значение ViewMode
23 Записывает в SelectedClothCollection значение ClothCollection
24 Записывает в bUsingInputCollection значение bInUsingInputCollection
```

<a id="sym-118156"></a>

## UClothEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 26 · function

```
void UClothEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 26–67

```
28 Объявляет — using namespace UE::Chaos::ClothAsset;
30 Объявляет — const UE::Dataflow::FRenderingViewModeFactory& Factory = UE::Dataflow::FRenderingViewModeFactory::GetInstance();
31 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const Sim2DMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Sim2D));
32 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const Sim3DMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Sim3D));
33 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const RenderMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Render));
35 Вызывает checkf(Sim2DMode, TEXT("Couldn't find DataflowConstructionViewMode corresponding to EClothPatternVertexType::Sim2D"))
36 Вызывает checkf(Sim3DMode, TEXT("Couldn't find DataflowConstructionViewMode corresponding to EClothPatternVertexType::Sim3D"))
37 Вызывает checkf(RenderMode, TEXT("Couldn't find DataflowConstructionViewMode corresponding to EClothPatternVertexType::Render"))
39 Объявляет — const FChaosClothAssetWeightMapNode* const WeightMapNode = ContextObject.GetSelectedNodeOfType<FChaosClothAssetWeightMapNode>();
40 Если (WeightMapNode)
42   Если (WeightMapNode->MeshTarget == EChaosClothAssetWeightMapMeshTarget::Render)
44     Вызывает Modes.Add(RenderMode)
46   Иначе
48     Вызывает check(WeightMapNode->MeshTarget == EChaosClothAssetWeightMapMeshTarget::Simulation)
49     Вызывает Modes.Add(Sim2DMode)
50     Вызывает Modes.Add(Sim3DMode)
53 Иначе
55   Объявляет — const EClothPatternVertexType CurrentViewMode = DataflowViewModeToClothViewMode(ContextObject.GetConstructionViewMode());
57   Если (CurrentViewMode == EClothPatternVertexType::Render)
59     Вызывает Modes.Add(RenderMode)
61   Иначе
63     Вызывает Modes.Add(Sim2DMode)
64     Вызывает Modes.Add(Sim3DMode)
```

<a id="sym-118157"></a>

## UClothEditorWeightMapPaintToolBuilder::CanSceneStateChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 69 · function

```
bool UClothEditorWeightMapPaintToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

AST · строки 69–72

```
71 Возвращает ActiveTool->IsA<UClothEditorWeightMapPaintTool>()
```

<a id="sym-118158"></a>

## UClothEditorWeightMapPaintToolBuilder::SceneStateChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 74 · function

```
void UClothEditorWeightMapPaintToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

AST · строки 74–90

```
76 Вызывает check(CanSceneStateChange(ActiveTool, SceneState))
78 Объявляет — UClothEditorWeightMapPaintTool* const PaintTool = Cast<UClothEditorWeightMapPaintTool>(ActiveTool);
79 Вызывает checkf(PaintTool, TEXT("Expected the ActiveTool to be UClothEditorWeightMapPaintTool"))
81 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
82 Вызывает check(Target)
83 Вызывает check(Target->IsValid())
84 Вызывает PaintTool->SetTarget(Target)
85 Вызывает PaintTool->NotifyTargetChanged()
88 Вызывает PostBuildTool(ActiveTool, SceneState)
89 Вызывает PostSetupTool(ActiveTool, SceneState)
```

<a id="sym-118159"></a>

## UClothEditorWeightMapPaintToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 92 · function

```
void UClothEditorWeightMapPaintToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

AST · строки 92–128

```
94 Объявляет — using namespace UE::Chaos::ClothAsset;
95 Объявляет — const FChaosClothAssetWeightMapNode* const WeightMapNode = ContextObject.GetSelectedNodeOfType<FChaosClothAssetWeightMapNode>();
96 Если (WeightMapNode)
98   Если (WeightMapNode->MeshTarget == EChaosClothAssetWeightMapMeshTarget::Simulation)
100     Вызывает Modes.Add(EClothPatternVertexType::Sim3D)
101     Вызывает Modes.Add(EClothPatternVertexType::Sim2D)
103   Иначе
105     Вызывает check(WeightMapNode->MeshTarget == EChaosClothAssetWeightMapMeshTarget::Render)
106     Вызывает Modes.Add(EClothPatternVertexType::Render)
109 Иначе
115   Объявляет — const EClothPatternVertexType ViewMode = DataflowViewModeToClothViewMode(ContextObject.GetConstructionViewMode());
116   Объявляет — const bool bViewModeIsRender = (ViewMode == EClothPatternVertexType::Render);
118   Если (bViewModeIsRender)
120     Вызывает Modes.Add(EClothPatternVertexType::Render)
122   Иначе
124     Вызывает Modes.Add(EClothPatternVertexType::Sim3D)
125     Вызывает Modes.Add(EClothPatternVertexType::Sim2D)
```

<a id="sym-118160"></a>

## UClothEditorWeightMapPaintToolBuilder::CanBuildTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 130 · function

```
bool UClothEditorWeightMapPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 130–140

```
132 Если (UMeshSurfacePointMeshEditingToolBuilder::CanBuildTool(SceneState))
134   Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
136     Возвращает (DataflowContextObject->GetSelectedNodeOfType<FChaosClothAssetWeightMapNode>() != nullptr)
139 Возвращает false
```

<a id="sym-118161"></a>

## UClothEditorWeightMapPaintToolBuilder::CreateNewTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 142 · function

```
UMeshSurfacePointTool * UClothEditorWeightMapPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 142–153

```
144 Объявляет — UClothEditorWeightMapPaintTool* PaintTool = NewObject<UClothEditorWeightMapPaintTool>(SceneState.ToolManager);
145 Вызывает PaintTool->SetWorld(SceneState.World)
147 Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
149   Вызывает PaintTool->SetDataflowContextObject(DataflowContextObject)
152 Возвращает PaintTool
```

<a id="sym-118162"></a>

## UClothMeshSelectionToolBuilder::GetSupportedConstructionViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 159 · function

```
void UClothMeshSelectionToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 159–214

```
161 Объявляет — using namespace UE::Chaos::ClothAsset;
163 Объявляет — const UE::Dataflow::FRenderingViewModeFactory& Factory = UE::Dataflow::FRenderingViewModeFactory::GetInstance();
164 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const Sim2DMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Sim2D));
165 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const Sim3DMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Sim3D));
166 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const RenderMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Render));
168 Вызывает checkf(Sim2DMode, TEXT("Couldn't find DataflowConstructionViewMode corresponding to EClothPatternVertexType::Sim2D"))
169 Вызывает checkf(Sim3DMode, TEXT("Couldn't find DataflowConstructionViewMode corresponding to EClothPatternVertexType::Sim3D"))
170 Вызывает checkf(RenderMode, TEXT("Couldn't find DataflowConstructionViewMode corresponding to EClothPatternVertexType::Render"))
172 Объявляет — const FChaosClothAssetSelectionNode_v2* const SelectionNode = ContextObject.GetSelectedNodeOfType<FChaosClothAssetSelectionNode_v2>();
173 Если (SelectionNode)
175   Если (SelectionNode->Group.Name == ClothCollectionGroup::RenderVertices.ToString() || SelectionNode->Group.Name == ClothCollectionGroup::RenderFaces.ToString())
177     Вызывает Modes.Add(RenderMode)
178     Завершает вызов без значения
181   Если (SelectionNode->Group.Name == ClothCollectionGroup::SimVertices2D.ToString())
183     Вызывает Modes.Add(Sim2DMode)
184     Завершает вызов без значения
187   Если (SelectionNode->Group.Name == ClothCollectionGroup::SimVertices3D.ToString())
189     Вызывает Modes.Add(Sim3DMode)
190     Завершает вызов без значения
193   Если (SelectionNode->Group.Name == ClothCollectionGroup::SimFaces.ToString())
195     Вызывает Modes.Add(Sim2DMode)
196     Вызывает Modes.Add(Sim3DMode)
197     Завершает вызов без значения
203 Объявляет — const EClothPatternVertexType CurrentViewMode = DataflowViewModeToClothViewMode(ContextObject.GetConstructionViewMode());
205 Если (CurrentViewMode == EClothPatternVertexType::Render)
207   Вызывает Modes.Add(RenderMode)
209 Иначе
211   Вызывает Modes.Add(Sim2DMode)
212   Вызывает Modes.Add(Sim3DMode)
```

<a id="sym-118163"></a>

## UClothMeshSelectionToolBuilder::CanSceneStateChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 216 · function

```
bool UClothMeshSelectionToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

AST · строки 216–219

```
218 Возвращает ActiveTool->IsA<UClothMeshSelectionTool>()
```

<a id="sym-118164"></a>

## UClothMeshSelectionToolBuilder::SceneStateChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 221 · function

```
void UClothMeshSelectionToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

AST · строки 221–239

```
223 Вызывает check(CanSceneStateChange(ActiveTool, SceneState))
225 Объявляет — UClothMeshSelectionTool* const SelectionTool = Cast<UClothMeshSelectionTool>(ActiveTool);
226 Вызывает checkf(SelectionTool, TEXT("Expected the ActiveTool to be UClothMeshSelectionTool"))
228 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
229 Вызывает check(Target)
230 Вызывает check(Target->IsValid())
231 Вызывает SelectionTool->SetTarget(Target)
232 Вызывает check(SelectionTool->GetTargetWorld() == SceneState.World)
233 Вызывает SelectionTool->NotifyTargetChanged()
236 Вызывает PostBuildTool(ActiveTool, SceneState)
237 Вызывает PostSetupTool(ActiveTool, SceneState)
```

<a id="sym-118165"></a>

## UClothMeshSelectionToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 241 · function

```
void UClothMeshSelectionToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

AST · строки 241–247

```
244 Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Sim3D)
245 Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Sim2D)
246 Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Render)
```

<a id="sym-118166"></a>

## UClothMeshSelectionToolBuilder::GetTargetRequirements

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 250 · function

```
const FToolTargetTypeRequirements & UClothMeshSelectionToolBuilder::GetTargetRequirements() const
```

Границы Ctags · строки 250–254

```
252 Объявляет — static FToolTargetTypeRequirements TypeRequirements(UPrimitiveComponentBackedTarget::StaticClass());
253 Возвращает TypeRequirements
```

<a id="sym-118167"></a>

## UClothMeshSelectionToolBuilder::CanBuildTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 256 · function

```
bool UClothMeshSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 256–263

```
258 Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
260   Возвращает DataflowContextObject->GetSelectedNodeOfType<FChaosClothAssetSelectionNode_v2>() != nullptr && (SceneState.TargetManager->CountSelectedAndTargetable(SceneState, GetTargetRequirements()) == 1)
262 Возвращает false
```

<a id="sym-118168"></a>

## UClothMeshSelectionToolBuilder::BuildTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 265 · function

```
UInteractiveTool * UClothMeshSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

AST · строки 265–279

```
267 Объявляет — UClothMeshSelectionTool* const NewTool = NewObject<UClothMeshSelectionTool>(SceneState.ToolManager);
269 Объявляет — UToolTarget* const Target = SceneState.TargetManager->BuildFirstSelectedTargetable(SceneState, GetTargetRequirements());
270 Вызывает NewTool->SetTarget(Target)
271 Вызывает NewTool->SetWorld(SceneState.World)
273 Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
275   Вызывает NewTool->SetDataflowContextObject(DataflowContextObject)
278 Возвращает NewTool
```

<a id="sym-118169"></a>

## UClothTransferSkinWeightsToolBuilder::GetSupportedConstructionViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 285 · function

```
void UClothTransferSkinWeightsToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

AST · строки 285–311

```
287 Объявляет — using namespace UE::Chaos::ClothAsset;
288 Объявляет — const UE::Dataflow::FRenderingViewModeFactory& Factory = UE::Dataflow::FRenderingViewModeFactory::GetInstance();
289 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const Sim3DMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Sim3D));
290 Объявляет — const UE::Dataflow::IDataflowConstructionViewMode* const RenderMode = Factory.GetViewMode(ClothViewModeToDataflowViewModeName(EClothPatternVertexType::Render));
292 Объявляет — const FChaosClothAssetTransferSkinWeightsNode* const TransferNode = ContextObject.GetSelectedNodeOfType<FChaosClothAssetTransferSkinWeightsNode>();
293 Если (TransferNode)
295   Выбор ветви — switch (TransferNode->TargetMeshType)
297     Ветка EChaosClothAssetTransferTargetMeshType::All
298       Вызывает Modes.Add(Sim3DMode)
299       Вызывает Modes.Add(RenderMode)
300       Выходит из ближайшего цикла или switch — break;
302     Ветка EChaosClothAssetTransferTargetMeshType::Simulation
303       Вызывает Modes.Add(Sim3DMode)
304       Выходит из ближайшего цикла или switch — break;
306     Ветка EChaosClothAssetTransferTargetMeshType::Render
307       Вызывает Modes.Add(RenderMode)
308       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-118170"></a>

## UClothTransferSkinWeightsToolBuilder::CanSceneStateChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 313 · function

```
bool UClothTransferSkinWeightsToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–316

```
315 Возвращает false
```

<a id="sym-118171"></a>

## UClothTransferSkinWeightsToolBuilder::SceneStateChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 318 · function

```
void UClothTransferSkinWeightsToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

AST · строки 318–321

```
320 Вызывает check(CanSceneStateChange(ActiveTool, SceneState))
```

<a id="sym-118172"></a>

## UClothTransferSkinWeightsToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 324 · function

```
void UClothTransferSkinWeightsToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

AST · строки 324–345

```
326 Объявляет — const FChaosClothAssetTransferSkinWeightsNode* const TransferNode = ContextObject.GetSelectedNodeOfType<FChaosClothAssetTransferSkinWeightsNode>();
327 Если (TransferNode)
329   Выбор ветви — switch (TransferNode->TargetMeshType)
331     Ветка EChaosClothAssetTransferTargetMeshType::All
332       Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Sim3D)
333       Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Render)
334       Выходит из ближайшего цикла или switch — break;
336     Ветка EChaosClothAssetTransferTargetMeshType::Simulation
337       Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Sim3D)
338       Выходит из ближайшего цикла или switch — break;
340     Ветка EChaosClothAssetTransferTargetMeshType::Render
341       Вызывает Modes.Add(UE::Chaos::ClothAsset::EClothPatternVertexType::Render)
342       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-118173"></a>

## UClothTransferSkinWeightsToolBuilder::CreateNewTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 347 · function

```
USingleSelectionMeshEditingTool * UClothTransferSkinWeightsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

AST · строки 347–357

```
349 Объявляет — UClothTransferSkinWeightsTool* NewTool = NewObject<UClothTransferSkinWeightsTool>(SceneState.ToolManager);
351 Если (UDataflowContextObject* const DataflowContextObject = SceneState.ToolManager->GetContextObjectStore()->FindContext<UDataflowContextObject>())
353   Вызывает NewTool->SetDataflowEditorContextObject(DataflowContextObject)
356 Возвращает NewTool
```

<a id="sym-118174"></a>

## UE::Chaos::ClothAsset::GetClothEditorToolDefaultObjectList

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 363 · function

```
void UE::Chaos::ClothAsset::GetClothEditorToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 363–368

```
365 Вызывает ToolCDOs.Add(GetMutableDefault<UClothEditorWeightMapPaintTool>())
366 Вызывает ToolCDOs.Add(GetMutableDefault<UClothTransferSkinWeightsTool>())
367 Вызывает ToolCDOs.Add(GetMutableDefault<UClothMeshSelectionTool>())
```

<a id="sym-118175"></a>

## UE::Chaos::ClothAsset::DataflowViewModeToClothViewMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 370 · function

```
EClothPatternVertexType UE::Chaos::ClothAsset::DataflowViewModeToClothViewMode(const UE::Dataflow::IDataflowConstructionViewMode * DataflowViewMode)
```

AST · строки 370–391

```
372 Объявляет — const FName ViewModeName = DataflowViewMode->GetName();
373 Если (ViewModeName == FName("Cloth2DSimView"))
375   Возвращает EClothPatternVertexType::Sim2D
377 Иначе
377   Если (ViewModeName == FName("Cloth3DSimView"))
379     Возвращает EClothPatternVertexType::Sim3D
381   Иначе
384     Вызывает ensure(ViewModeName == FName("ClothRenderView"))
385     Если (DataflowViewMode->IsPerspective())
387       Возвращает EClothPatternVertexType::Render
389     Возвращает EClothPatternVertexType::Sim2D
```

<a id="sym-118176"></a>

## UE::Chaos::ClothAsset::ClothViewModeToDataflowViewModeName

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothEditorToolBuilders.cpp, строка 393 · function

```
FName UE::Chaos::ClothAsset::ClothViewModeToDataflowViewModeName(EClothPatternVertexType ClothViewMode)
```

AST · строки 393–407

```
395 Выбор ветви — switch (ClothViewMode)
397   Ветка EClothPatternVertexType::Sim2D
398     Возвращает FName("Cloth2DSimView")
399   Ветка EClothPatternVertexType::Sim3D
400     Возвращает FName("Cloth3DSimView")
401   Ветка EClothPatternVertexType::Render
402     Возвращает FName("ClothRenderView")
403   Ветка default
404     Вызывает checkNoEntry()
405     Возвращает NAME_None
406 Операция — ;
```

<a id="sym-118177"></a>

## UClothMeshSelectionToolActions::PostAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 38 · function

```
void UClothMeshSelectionToolActions::PostAction(EClothMeshSelectionToolActions Action)
```

AST · строки 38–44

```
40 Если (ParentTool.IsValid())
42   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-118178"></a>

## UClothMeshSelectionToolProperties::PostEditChangeProperty

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 48 · function

```
void UClothMeshSelectionToolProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 48–54

```
50 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UClothMeshSelectionToolProperties, Name))
52   Вызывает UE::Chaos::ClothAsset::FWeightMapTools::MakeWeightMapName(Name)
```

<a id="sym-118179"></a>

## UClothMeshSelectionMechanic::UpdateSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 59 · function

```
bool UClothMeshSelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

AST · строки 59–149

```
61 Объявляет — using namespace UE::Geometry;
63 Если (bShiftToggle && bCtrlToggle)
65   Объявляет — FRay3d LocalRay(TargetTransform.InverseTransformPosition((FVector3d)WorldRay.Origin), TargetTransform.InverseTransformVector((FVector3d)WorldRay.Direction));
66   Вызывает UE::Geometry::Normalize(LocalRay.Direction)
68   Объявляет — const FGroupTopologySelection PreviousSelection = PersistentSelection;
70   Объявляет — FVector3d LocalPosition, LocalNormal;
71   Объявляет — FGroupTopologySelection Selection;
72   Объявляет — const FGroupTopologySelector::FSelectionSettings TopoSelectorSettings = GetTopoSelectorSettings(CameraState.bIsOrthographic);
73   Если (TopoSelector->FindSelectedElement(TopoSelectorSettings, LocalRay, Selection, LocalPosition, LocalNormal))
75     Записывает в LocalHitPositionOut значение LocalPosition
76     Записывает в LocalHitNormalOut значение LocalNormal
80     Объявляет — const FTopologyProvider* const TopologyProvider = TopoSelector->GetTopologyProvider();
82     Если (Properties->bSelectFaces && Selection.SelectedGroupIDs.Num() > 0)
87       Объявляет — FDynamicMeshAABBTree3* const Spatial = GetSpatialFunc();
88       Вызывает check(Spatial)
89       Объявляет — const int32 TriangleID = Spatial->FindNearestHitTriangle(LocalRay);
90       Если (TriangleID != IndexConstants::InvalidID)
92         Объявляет — TSet<int32> ConnectedTriangles;
93         Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, { TriangleID }, ConnectedTriangles)
95         Перебор — for (const int32 ConnectedTriangleID : ConnectedTriangles)
97           Объявляет — const int32 GroupID = TopologyProvider->GetGroupIDForTriangle(ConnectedTriangleID);
98           Если (TopologyProvider->GetGroupIDAt(GroupID) != -1)
100             Вызывает PersistentSelection.SelectedGroupIDs.Remove(GroupID)
105     Иначе
105       Если (!Properties->bSelectFaces && Selection.SelectedCornerIDs.Num() > 0)
107         Объявляет — const int32 CornerID = *Selection.SelectedCornerIDs.CreateConstIterator();
108         Объявляет — const int32 VertexID = TopologyProvider->GetCornerVertexID(CornerID);
110         Объявляет — TSet<int32> ConnectedVertices;
111         Вызывает FMeshConnectedComponents::GrowToConnectedVertices(*Mesh, { VertexID }, ConnectedVertices)
113         Объявляет — TArray<int32> CornersToRemove;
118         Перебор — for (const int32 ConnectedVertex : ConnectedVertices)
120           Перебор — for (const int32 SelectedCornerID : PersistentSelection.SelectedCornerIDs)
122             Если (TopologyProvider->GetCornerVertexID(SelectedCornerID) == ConnectedVertex)
124               Вызывает CornersToRemove.Add(SelectedCornerID)
125               Выходит из ближайшего цикла или switch — break;
129         Перебор — for (const int32 Remove : CornersToRemove)
131           Вызывает PersistentSelection.SelectedCornerIDs.Remove(Remove)
135     Если (PersistentSelection != PreviousSelection)
137       Операция — SelectionTimestamp++
138       Вызывает OnSelectionChanged.Broadcast()
139       Возвращает true
143 Иначе
145   Возвращает UPolygonSelectionMechanic::UpdateSelection(WorldRay, LocalHitPositionOut, LocalHitNormalOut)
148 Возвращает false
```

<a id="sym-118180"></a>

## UClothMeshSelectionTool::InitializeSculptMeshFromTarget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 155 · function

```
void UClothMeshSelectionTool::InitializeSculptMeshFromTarget()
```

AST · строки 155–231

```
157 Объявляет — using namespace UE::Geometry;
164 Если (PreviewMesh)
166   Вызывает PreviewMesh->Disconnect()
168 Записывает в PreviewMesh значение NewObject<UPreviewMesh>(this, TEXT("PreviewMesh"))
169 Вызывает PreviewMesh->CreateInWorld(GetTargetWorld(), FTransform::Identity)
171 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(PreviewMesh, Target)
174 Записывает в PreviewMesh->bBuildSpatialDataStructure значение true
177 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
178 Вызывает PreviewMesh->SetMaterials(MaterialSet.Materials)
182 Объявляет — UMaterialInterface* Material = LoadObject<UMaterial>(nullptr, TEXT("/MeshModelingToolsetExp/Materials/SculptMaterial"));
183 Если (Material != nullptr)
185   Если (UMaterialInstanceDynamic* MatInstance = UMaterialInstanceDynamic::Create(Material, GetToolManager()))
187     Вызывает MatInstance->SetVectorParameterValue(TEXT("Color"), FLinearColor::Yellow)
188     Вызывает PreviewMesh->SetSecondaryRenderMaterial(MatInstance)
192 Вызывает PreviewMesh->SetTangentsMode(EDynamicMeshComponentTangentsMode::AutoCalculated)
193 Вызывает PreviewMesh->UpdatePreview(UE::ToolTarget::GetDynamicMeshCopy(Target))
194 Вызывает PreviewMesh->SetVisible(true)
197 Вызывает UE::ToolTarget::HideSourceObject(Target)
200 Если (DataflowContextObject)
202   Вызывает ensure(DataflowContextObject->IsUsingInputCollection())
203   Если (const TSharedPtr<const FManagedArrayCollection> ClothCollection = DataflowContextObject->GetSelectedCollection())
205     Вызывает PreviewMesh->ProcessMesh([this, ClothCollection](const FDynamicMesh3& Mesh) { using namespace UE::Chaos::ClothAsset; const UE::Geometry::FNonManifoldMappingSupport NonManifoldMapping(Mesh); bHasNonManifoldMapping = NonManifoldMapping.IsNonManifoldVertexInSource(); if (bHasNonManifoldMapping) { const FCollectionClothConstFacade Cloth(ClothCollection.ToSharedRef()); check(Cloth.IsValid()); const TConstArrayView<int32> SimVertex3DLookup = Cloth.GetSimVertex3DLookup(); DynamicMeshToSelection.SetNumUninitialized(Mesh.VertexCount()); SelectionToDynamicMesh.Reset(); SelectionToDynamicMesh.SetNum(Cloth.GetNumSimVertices3D()); for (int32 DynamicMeshVert = 0; DynamicMeshVert < Mesh.VertexCount(); ++DynamicMeshVert) { DynamicMeshToSelection[DynamicMeshVert] = NonManifoldMapping.GetOriginalNonManifoldVertexID(DynamicMeshVert); SelectionToDynamicMesh[DynamicMeshToSelection[DynamicMeshVert]].Add(DynamicMeshVert); } } })
```

<a id="sym-118181"></a>

## UClothMeshSelectionTool::InitializeSculptMeshFromTarget::__anon5fc2a9c90102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 206 · function

```
UClothMeshSelectionTool::InitializeSculptMeshFromTarget::__anon5fc2a9c90102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 206–228

```
205 Захват лямбды — [this, ClothCollection]
207 Объявляет — using namespace UE::Chaos::ClothAsset;
208 Объявляет — const UE::Geometry::FNonManifoldMappingSupport NonManifoldMapping(Mesh);
210 Записывает в bHasNonManifoldMapping значение NonManifoldMapping.IsNonManifoldVertexInSource()
212 Если (bHasNonManifoldMapping)
214   Объявляет — const FCollectionClothConstFacade Cloth(ClothCollection.ToSharedRef());
215   Вызывает check(Cloth.IsValid())
217   Объявляет — const TConstArrayView<int32> SimVertex3DLookup = Cloth.GetSimVertex3DLookup();
219   Вызывает DynamicMeshToSelection.SetNumUninitialized(Mesh.VertexCount())
220   Вызывает SelectionToDynamicMesh.Reset()
221   Вызывает SelectionToDynamicMesh.SetNum(Cloth.GetNumSimVertices3D())
222   Цикл — for (int32 DynamicMeshVert = 0; DynamicMeshVert < Mesh.VertexCount(); ++DynamicMeshVert)
224     Записывает в DynamicMeshToSelection[DynamicMeshVert] значение NonManifoldMapping.GetOriginalNonManifoldVertexID(DynamicMeshVert)
225     Вызывает SelectionToDynamicMesh[DynamicMeshToSelection[DynamicMeshVert]].Add(DynamicMeshVert)
```

<a id="sym-118182"></a>

## UClothMeshSelectionTool::Setup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 235 · function

```
void UClothMeshSelectionTool::Setup()
```

AST · строки 235–378

```
237 Объявляет — using namespace UE::Geometry;
239 Вызывает InitializeSculptMeshFromTarget()
245 Записывает в SelectionMechanic значение NewObject<UClothMeshSelectionMechanic>(this)
246 Записывает в SelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
247 Вызывает SelectionMechanic->Setup(this)
248 Вызывает SelectionMechanic->Properties->RestoreProperties(this)
249 Записывает в SelectionMechanic->Properties->bDisplayPolygroupReliantControls значение false
251 Записывает в SelectionMechanic->Properties->bCanSelectVertices значение true
252 Записывает в SelectionMechanic->Properties->bCanSelectEdges значение false
253 Записывает в SelectionMechanic->Properties->bCanSelectFaces значение true
255 Вызывает SelectionMechanic->SetShowEdges(false)
256 Вызывает SelectionMechanic->SetShowSelectableCorners(false)
258 Записывает в SelectionMechanic->PolyEdgesRenderer.DepthBias значение 0.01f
259 Записывает в SelectionMechanic->PolyEdgesRenderer.LineThickness значение 1.0f
260 Записывает в SelectionMechanic->PolyEdgesRenderer.PointSize значение 2.0f
262 Записывает в SelectionMechanic->SelectionRenderer.DepthBias значение 0.01f
263 Записывает в SelectionMechanic->SelectionRenderer.LineThickness значение 1.0f
264 Записывает в SelectionMechanic->SelectionRenderer.PointSize значение 2.0f
266 Вызывает SelectionMechanic->OnSelectionChanged.AddWeakLambda(this, [this]() { bAnyChangeMade = true; PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
272 Вызывает SelectionMechanic->OnFaceSelectionPreviewChanged.AddWeakLambda(this, [this]() { PreviewMesh->FastNotifySecondaryTrianglesChanged(); })
280 Вызывает SelectionMechanic->Properties->WatchProperty(SelectionMechanic->Properties->bSelectVertices, [this](bool bNewSelectVertices) { SelectionMechanic->Properties->bSelectFaces = !bNewSelectVertices; })
285 Вызывает SelectionMechanic->Properties->WatchProperty(SelectionMechanic->Properties->bSelectFaces, [this](bool bNewSelectFaces) { SelectionMechanic->Properties->bSelectVertices = !bNewSelectFaces; })
292 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { Topology = MakeUnique<FTriangleGroupTopology>(&Mesh, true); SelectionMechanic->Initialize(&Mesh, FTransform3d(), GetTargetWorld(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); }); })
303 Вызывает PreviewMesh->EnableSecondaryTriangleBuffers([this](const FDynamicMesh3* Mesh, int32 TriangleID) { return SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID); })
314 Записывает в ToolProperties значение NewObject<UClothMeshSelectionToolProperties>()
315 Вызывает ToolProperties->WatchProperty(ToolProperties->bShowVertices, [this](bool bNewShowVertices) { SelectionMechanic->SetShowSelectableCorners(bNewShowVertices); })
320 Вызывает ToolProperties->WatchProperty(ToolProperties->bShowEdges, [this](bool bNewShowEdges) { SelectionMechanic->SetShowEdges(bNewShowEdges); })
328 Вызывает ToolProperties->RestoreProperties(this)
331 Объявляет — FString ExistingSelectionName;
332 Объявляет — FGroupTopologySelection ExistingNodeSelection;
333 Объявляет — EChaosClothAssetSelectionOverrideType ExistingOverrideType;
334 Вызывает GetSelectedNodeInfo(ExistingSelectionName, ExistingNodeSelection, ExistingOverrideType)
336 Объявляет — constexpr bool bBroadcastChange = false;
337 Вызывает SelectionMechanic->SetSelection(ExistingNodeSelection, bBroadcastChange)
339 Если (ExistingNodeSelection.SelectedCornerIDs.Num() > 0 || SelectionNodeToUpdate->Group.Name == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices3D || SelectionNodeToUpdate->Group.Name == UE::Chaos::ClothAsset::ClothCollectionGroup::SimVertices2D || SelectionNodeToUpdate->Group.Name == UE::Chaos::ClothAsset::ClothCollectionGroup::RenderVertices)
344   Вызывает check(ExistingNodeSelection.SelectedEdgeIDs.Num() == 0)
345   Вызывает check(ExistingNodeSelection.SelectedGroupIDs.Num() == 0)
346   Записывает в SelectionMechanic->Properties->bSelectVertices значение true
347   Записывает в SelectionMechanic->Properties->bSelectFaces значение false
349 Иначе
351   Записывает в SelectionMechanic->Properties->bSelectVertices значение false
352   Записывает в SelectionMechanic->Properties->bSelectFaces значение true
356 Записывает в ToolProperties->Name значение ExistingSelectionName
357 Вызывает ToolProperties->WatchProperty(ToolProperties->Name, [this, OriginalName = ToolProperties->Name](const FString& NewName) { if (NewName != OriginalName) { bAnyChangeMade = true; } })
364 Записывает в ToolProperties->SelectionOverrideType значение ExistingOverrideType
371 Записывает в ActionsProps значение NewObject<UClothMeshSelectionToolActions>()
372 Вызывает ActionsProps->Initialize(this)
373 Вызывает AddToolPropertySource(ActionsProps)
375 Вызывает AddToolPropertySource(ToolProperties)
377 Вызывает AddToolPropertySource(SelectionMechanic->Properties)
```

<a id="sym-118183"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 267 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90202()
```

Лямбда AST · строки 267–270

```
266 Захват лямбды — [this]
268 Записывает в bAnyChangeMade значение true
269 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-118184"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 273 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90302()
```

Лямбда AST · строки 273–275

```
272 Захват лямбды — [this]
274 Вызывает PreviewMesh->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-118185"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 281 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90402(bool bNewSelectVertices)
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [this]
282 Записывает в SelectionMechanic->Properties->bSelectFaces значение !bNewSelectVertices
```

<a id="sym-118186"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 286 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90502(bool bNewSelectFaces)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [this]
287 Записывает в SelectionMechanic->Properties->bSelectVertices значение !bNewSelectFaces
```

<a id="sym-118187"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 293 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90602(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 293–301

```
292 Захват лямбды — [this]
294 Записывает в Topology значение MakeUnique<FTriangleGroupTopology>(&Mesh, true)
296 Вызывает SelectionMechanic->Initialize(&Mesh, FTransform3d(), GetTargetWorld(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); })
```

<a id="sym-118188"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90602::__anon5fc2a9c90702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 300 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90602::__anon5fc2a9c90702()
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [this]
300 Возвращает PreviewMesh->GetSpatial()
```

<a id="sym-118189"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 304 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90802(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 304–306

```
303 Захват лямбды — [this]
305 Возвращает SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID)
```

<a id="sym-118190"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 316 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90902(bool bNewShowVertices)
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — [this]
317 Вызывает SelectionMechanic->SetShowSelectableCorners(bNewShowVertices)
```

<a id="sym-118191"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 321 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90a02(bool bNewShowEdges)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [this]
322 Вызывает SelectionMechanic->SetShowEdges(bNewShowEdges)
```

<a id="sym-118192"></a>

## UClothMeshSelectionTool::Setup::__anon5fc2a9c90b02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 358 · function

```
UClothMeshSelectionTool::Setup::__anon5fc2a9c90b02(const FString& NewName)
```

Лямбда AST · строки 358–363

```
357 Захват лямбды — [this, OriginalName = ToolProperties->Name]
359 Если (NewName != OriginalName)
361   Записывает в bAnyChangeMade значение true
```

<a id="sym-118193"></a>

## UClothMeshSelectionTool::OnShutdown

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 380 · function

```
void UClothMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

AST · строки 380–404

```
382 Если (ShutdownType == EToolShutdownType::Accept && CanAccept())
384   Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("SelectionToolTransactionName", "Mesh Selection"))
385   Вызывает UpdateSelectedNode()
386   Вызывает GetToolManager()->EndUndoTransaction()
388   Вызывает SelectionNodeToUpdate->Invalidate()
391 Вызывает SelectionMechanic->Properties->SaveProperties(this)
392 Вызывает ToolProperties->SaveProperties(this)
394 Если (PreviewMesh != nullptr)
396   Вызывает UE::ToolTarget::ShowSourceObject(Target)
397   Вызывает PreviewMesh->Disconnect()
398   Записывает в PreviewMesh значение nullptr
401 Вызывает SelectionMechanic->Shutdown()
403 Вызывает Topology.Reset()
```

<a id="sym-118194"></a>

## UClothMeshSelectionTool::Render

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 406 · function

```
void UClothMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

Передаёт управление SelectionMechanic->Render с аргументами RenderAPI. Сам вызов записан как отдельная инструкция.

AST · строки 406–409

```
408 Вызывает SelectionMechanic->Render(RenderAPI)
```

<a id="sym-118195"></a>

## UClothMeshSelectionTool::DrawHUD

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 411 · function

```
void UClothMeshSelectionTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 411–435

```
413 Вызывает SelectionMechanic->DrawHUD(Canvas, RenderAPI)
415 Если (Canvas && RenderAPI)
417   Объявляет — const UE::Geometry::FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
419   Объявляет — const UE::Geometry::FDynamicMesh3* Mesh = PreviewMesh ? PreviewMesh->GetPreviewDynamicMesh() : nullptr;
421   Объявляет — const FText BaseText = LOCTEXT("UClothMeshSelectionTool_Info", "Selected : Vertices: {0} / {1} - Triangles: {2} / {3}");
422   Объявляет — const FText InfoText = FText::Format(BaseText, FText::AsNumber(Selection.SelectedCornerIDs.Num()), FText::AsNumber(Mesh? Mesh->VertexCount(): 0), FText::AsNumber(Selection.SelectedGroupIDs.Num()), FText::AsNumber(Mesh ? Mesh->TriangleCount() : 0) );
428   Объявляет — const FVector2D TextPosition = { 0.5f * Canvas->GetViewRect().Width() * Canvas->GetDPIScale(), 10};
429   Объявляет — FCanvasTextItem TextItem(TextPosition, InfoText, GEngine->GetLargeFont(), FLinearColor::White);
430   Вызывает TextItem.EnableShadow(FLinearColor::Black)
431   Записывает в TextItem.bCentreX значение true
432   Записывает в TextItem.Scale значение FVector2D(1.2)
433   Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-118196"></a>

## UClothMeshSelectionTool::OnTick

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 437 · function

```
void UClothMeshSelectionTool::OnTick(float DeltaTime)
```

AST · строки 437–447

```
439 Вызывает USingleSelectionMeshEditingTool::OnTick(DeltaTime)
441 Если (bHavePendingAction)
443   Вызывает ApplyAction(PendingAction)
444   Записывает в bHavePendingAction значение false
445   Записывает в PendingAction значение EClothMeshSelectionToolActions::NoAction
```

<a id="sym-118197"></a>

## UClothMeshSelectionTool::CanAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 449 · function

```
bool UClothMeshSelectionTool::CanAccept() const
```

AST · строки 449–452

```
451 Возвращает bAnyChangeMade || SelectionNodeToUpdate->SelectionOverrideType != ToolProperties->SelectionOverrideType
```

<a id="sym-118198"></a>

## UClothMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 454 · function

```
FBox UClothMeshSelectionTool::GetWorldSpaceFocusBox()
```

AST · строки 454–458

```
456 Объявляет — static constexpr bool bWorld = true;
457 Возвращает FBox(SelectionMechanic->GetSelectionBounds(bWorld))
```

<a id="sym-118199"></a>

## UClothMeshSelectionTool::SetDataflowContextObject

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 460 · function

```
void UClothMeshSelectionTool::SetDataflowContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

Выполняет присваивание DataflowContextObject из InDataflowContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в DataflowContextObject значение InDataflowContextObject
```

<a id="sym-118200"></a>

## UClothMeshSelectionTool::GetSelectedNodeInfo

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 465 · function

```
bool UClothMeshSelectionTool::GetSelectedNodeInfo(FString & OutSelectionName,UE::Geometry::FGroupTopologySelection & OutSelection,EChaosClothAssetSelectionOverrideType & OutOverrideType)
```

AST · строки 465–556

```
467 Объявляет — using namespace UE::Chaos::ClothAsset;
469 Записывает в SelectionNodeToUpdate значение DataflowContextObject->GetSelectedNodeOfType<FChaosClothAssetSelectionNode_v2>()
470 Вызывает check(SelectionNodeToUpdate)
474 Объявляет — auto AppendVerticesIfValid = [this]<typename T>(TSet<int32>& Dest, const T& Source) { PreviewMesh->ProcessMesh([this, &Dest, &Source](const UE::Geometry::FDynamicMesh3& Mesh) { for (const int32& VertexIndex : Source) { if (Mesh.IsVertex(VertexIndex)) { Dest.Add(VertexIndex); } } }); };
488 Объявляет — auto AppendFacesIfValid = [this](TSet<int32>& Dest, const TSet<int32>& Source) { PreviewMesh->ProcessMesh([this, &Dest, &Source](const UE::Geometry::FDynamicMesh3& Mesh) { for (const int32& FaceIndex : Source) { if (Mesh.IsTriangle(FaceIndex)) { Dest.Add(FaceIndex); } } }); };
502 Объявляет — auto AppendSet = [this, &AppendVerticesIfValid, &AppendFacesIfValid, &OutSelection](const FChaosClothAssetNodeSelectionGroup& SourceGroup, const TSet<int32>& SourceIndices) { if (SourceGroup.Name == ClothCollectionGroup::SimVertices2D.ToString() || SourceGroup.Name == ClothCollectionGroup::SimVertices3D.ToString() || SourceGroup.Name == ClothCollectionGroup::RenderVertices.ToString()) { if (bHasNonManifoldMapping) { for (const int32 SelectionIndex : SourceIndices) { if (SelectionIndex < SelectionToDynamicMesh.Num()) // Could be loading a render mesh selection where NumRenderVertices > NumSimVertices { AppendVerticesIfValid(OutSelection.SelectedCornerIDs, SelectionToDynamicMesh[SelectionIndex]); } } } else { AppendVerticesIfValid(OutSelection.SelectedCornerIDs, SourceIndices); } } else if (SourceGroup.Name == ClothCollectionGroup::SimFaces.ToString() || SourceGroup.Name == ClothCollectionGroup::RenderFaces) { AppendFacesIfValid(OutSelection.SelectedGroupIDs, SourceIndices); } };
531 Вызывает InputSelectionSet.Reset()
532 Если (DataflowContextObject)
534   Вызывает ensure(DataflowContextObject->IsUsingInputCollection())
535   Если (const TSharedPtr<const FManagedArrayCollection> ClothCollection = DataflowContextObject->GetSelectedCollection())
537     Если (const TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = DataflowContextObject->GetDataflowContext())
539       Объявляет — using namespace UE::Chaos::ClothAsset;
540       Объявляет — const FName InputName = SelectionNodeToUpdate->GetInputName(*DataflowContext);
541       Объявляет — const FName GroupName = FName(*SelectionNodeToUpdate->Group.Name);
543       Вызывает FClothGeometryTools::ConvertSelectionToNewGroupType(ClothCollection.ToSharedRef(), InputName, GroupName, InputSelectionSet)
548 Объявляет — TSet<int32> FinalSet;
549 Вызывает SelectionNodeToUpdate->CalculateFinalSet(InputSelectionSet, FinalSet)
550 Вызывает AppendSet(SelectionNodeToUpdate->Group, FinalSet)
552 Записывает в OutSelectionName значение SelectionNodeToUpdate->OutputName.StringValue
553 Записывает в OutOverrideType значение SelectionNodeToUpdate->SelectionOverrideType
555 Возвращает true
```

<a id="sym-118201"></a>

## UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90c02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 477 · function

```
UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90c02(const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 477–485

```
476 Захват лямбды — [this, &Dest, &Source]
478 Перебор — for (const int32& VertexIndex : Source)
480   Если (Mesh.IsVertex(VertexIndex))
482     Вызывает Dest.Add(VertexIndex)
```

<a id="sym-118202"></a>

## UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90d02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 489 · function

```
UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90d02(TSet<int32>& Dest, const TSet<int32>& Source)
```

Лямбда AST · строки 489–500

```
488 Захват лямбды — [this]
490 Вызывает PreviewMesh->ProcessMesh([this, &Dest, &Source](const UE::Geometry::FDynamicMesh3& Mesh) { for (const int32& FaceIndex : Source) { if (Mesh.IsTriangle(FaceIndex)) { Dest.Add(FaceIndex); } } })
```

<a id="sym-118203"></a>

## UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90d02::__anon5fc2a9c90e02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 491 · function

```
UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90d02::__anon5fc2a9c90e02(const UE::Geometry::FDynamicMesh3& Mesh)
```

Лямбда AST · строки 491–499

```
490 Захват лямбды — [this, &Dest, &Source]
492 Перебор — for (const int32& FaceIndex : Source)
494   Если (Mesh.IsTriangle(FaceIndex))
496     Вызывает Dest.Add(FaceIndex)
```

<a id="sym-118204"></a>

## UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90f02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 503 · function

```
UClothMeshSelectionTool::GetSelectedNodeInfo::__anon5fc2a9c90f02(const FChaosClothAssetNodeSelectionGroup& SourceGroup, const TSet<int32>& SourceIndices)
```

Лямбда AST · строки 503–528

```
502 Захват лямбды — [this, &AppendVerticesIfValid, &AppendFacesIfValid, &OutSelection]
504 Если (SourceGroup.Name == ClothCollectionGroup::SimVertices2D.ToString() || SourceGroup.Name == ClothCollectionGroup::SimVertices3D.ToString() || SourceGroup.Name == ClothCollectionGroup::RenderVertices.ToString())
508   Если (bHasNonManifoldMapping)
510     Перебор — for (const int32 SelectionIndex : SourceIndices)
512       Если (SelectionIndex < SelectionToDynamicMesh.Num())
514         Вызывает AppendVerticesIfValid(OutSelection.SelectedCornerIDs, SelectionToDynamicMesh[SelectionIndex])
518   Иначе
520     Вызывает AppendVerticesIfValid(OutSelection.SelectedCornerIDs, SourceIndices)
523 Иначе
523   Если (SourceGroup.Name == ClothCollectionGroup::SimFaces.ToString() || SourceGroup.Name == ClothCollectionGroup::RenderFaces)
526     Вызывает AppendFacesIfValid(OutSelection.SelectedGroupIDs, SourceIndices)
```

<a id="sym-118205"></a>

## UClothMeshSelectionTool::UpdateSelectedNode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 559 · function

```
void UClothMeshSelectionTool::UpdateSelectedNode()
```

AST · строки 559–646

```
561 Объявляет — using namespace UE::Chaos::ClothAsset;
563 Вызывает checkf(SelectionNodeToUpdate, TEXT("Expected non-null pointer to Selection Node"))
566 Если (UDataflow* const Dataflow = DataflowContextObject->GetDataflowAsset())
568   Вызывает GetToolManager()->GetContextTransactionsAPI()->AppendChange(Dataflow, FChaosClothAssetSelectionNode_v2::MakeSelectedNodeChange(*SelectionNodeToUpdate), LOCTEXT("SelectionNodeChangeDescription", "Update Selection Node"))
572   Вызывает Dataflow->MarkPackageDirty()
575 Объявляет — const UE::Geometry::FGroupTopologySelection& Selection = SelectionMechanic->GetActiveSelection();
577 Объявляет — const EClothPatternVertexType ViewMode = DataflowViewModeToClothViewMode(DataflowContextObject->GetConstructionViewMode());
579 Объявляет — TSet<int32> Indices;
580 Объявляет — FName GroupName = ClothCollectionGroup::SimVertices2D;
582 Если (SelectionMechanic->Properties->bSelectVertices)
584   Вызывает check(!SelectionMechanic->Properties->bSelectEdges)
585   Вызывает check(!SelectionMechanic->Properties->bSelectFaces)
587   Записывает в Indices значение Selection.SelectedCornerIDs
589   Выбор ветви — switch(ViewMode)
591     Ветка EClothPatternVertexType::Sim2D
592       Записывает в GroupName значение ClothCollectionGroup::SimVertices2D
593       Выходит из ближайшего цикла или switch — break;
594     Ветка EClothPatternVertexType::Sim3D
595       Записывает в GroupName значение ClothCollectionGroup::SimVertices3D
596       Выходит из ближайшего цикла или switch — break;
597     Ветка EClothPatternVertexType::Render
598       Записывает в GroupName значение ClothCollectionGroup::RenderVertices
599       Выходит из ближайшего цикла или switch — break;
602 Иначе
604   Записывает в Indices значение Selection.SelectedGroupIDs
606   Выбор ветви — switch (ViewMode)
608     Ветка EClothPatternVertexType::Sim2D
609     Ветка EClothPatternVertexType::Sim3D
610       Записывает в GroupName значение ClothCollectionGroup::SimFaces
611       Выходит из ближайшего цикла или switch — break;
612     Ветка EClothPatternVertexType::Render
613       Записывает в GroupName значение ClothCollectionGroup::RenderFaces
614       Выходит из ближайшего цикла или switch — break;
618 Вызывает check(SelectionNodeToUpdate)
620 Объявляет — auto GetFinalSet = [this, &Indices, &GroupName](FChaosClothAssetNodeSelectionGroup& TargetGroup, TSet<int32>& TargetIndices) { TargetGroup.Name = GroupName.ToString(); if (SelectionMechanic->Properties->bSelectVertices && bHasNonManifoldMapping) { TargetIndices.Reset(); for (const int32 DynamicMeshIdx : Indices) { const int32 MappedSelectionIndex = DynamicMeshToSelection[DynamicMeshIdx]; TargetIndices.Add(MappedSelectionIndex); } } else { TargetIndices = MoveTemp(Indices); } };
639 Записывает в SelectionNodeToUpdate->OutputName.StringValue значение ToolProperties->Name
640 Записывает в SelectionNodeToUpdate->SelectionOverrideType значение ToolProperties->SelectionOverrideType
642 Объявляет — TSet<int32> FinalSet;
643 Вызывает GetFinalSet(SelectionNodeToUpdate->Group, FinalSet)
644 Вызывает SelectionNodeToUpdate->SetIndices(InputSelectionSet, FinalSet)
```

<a id="sym-118206"></a>

## UClothMeshSelectionTool::UpdateSelectedNode::__anon5fc2a9c91002

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 621 · function

```
UClothMeshSelectionTool::UpdateSelectedNode::__anon5fc2a9c91002(FChaosClothAssetNodeSelectionGroup& TargetGroup, TSet<int32>& TargetIndices)
```

Лямбда AST · строки 621–637

```
620 Захват лямбды — [this, &Indices, &GroupName]
622 Записывает в TargetGroup.Name значение GroupName.ToString()
624 Если (SelectionMechanic->Properties->bSelectVertices && bHasNonManifoldMapping)
626   Вызывает TargetIndices.Reset()
627   Перебор — for (const int32 DynamicMeshIdx : Indices)
629     Объявляет — const int32 MappedSelectionIndex = DynamicMeshToSelection[DynamicMeshIdx];
630     Вызывает TargetIndices.Add(MappedSelectionIndex)
633 Иначе
635   Записывает в TargetIndices значение MoveTemp(Indices)
```

<a id="sym-118207"></a>

## UClothMeshSelectionTool::RequestAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 648 · function

```
void UClothMeshSelectionTool::RequestAction(EClothMeshSelectionToolActions ActionType)
```

AST · строки 648–655

```
650 Если (!bHavePendingAction)
652   Записывает в PendingAction значение ActionType
653   Записывает в bHavePendingAction значение true
```

<a id="sym-118208"></a>

## UClothMeshSelectionTool::ApplyAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 658 · function

```
void UClothMeshSelectionTool::ApplyAction(EClothMeshSelectionToolActions ActionType)
```

AST · строки 658–679

```
662 Объявляет — bool bAsTriangleTopology = true;
664 Выбор ветви — switch (ActionType)
666   Ветка EClothMeshSelectionToolActions::GrowSelection
667     Вызывает SelectionMechanic->GrowSelection(bAsTriangleTopology)
668     Выходит из ближайшего цикла или switch — break;
669   Ветка EClothMeshSelectionToolActions::ShrinkSelection
670     Вызывает SelectionMechanic->ShrinkSelection(bAsTriangleTopology)
671     Выходит из ближайшего цикла или switch — break;
672   Ветка EClothMeshSelectionToolActions::FloodSelection
673     Вызывает SelectionMechanic->FloodSelection()
674     Выходит из ближайшего цикла или switch — break;
675   Ветка EClothMeshSelectionToolActions::ClearSelection
676     Вызывает SelectionMechanic->ClearSelection()
677     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-118209"></a>

## UClothMeshSelectionTool::NotifyTargetChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 681 · function

```
void UClothMeshSelectionTool::NotifyTargetChanged()
```

AST · строки 681–723

```
683 Объявляет — using namespace UE::Chaos::ClothAsset;
690 Объявляет — const FGroupTopologySelection CurrentSelection = SelectionMechanic->GetActiveSelection();
696 Вызывает InitializeSculptMeshFromTarget()
698 Вызывает PreviewMesh->ProcessMesh([this](const FDynamicMesh3& Mesh) { Topology = MakeUnique<UE::Geometry::FTriangleGroupTopology>(&Mesh, true); SelectionMechanic->Initialize(&Mesh, FTransform3d(), GetTargetWorld(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); }); })
709 Вызывает PreviewMesh->EnableSecondaryTriangleBuffers([this](const FDynamicMesh3* Mesh, int32 TriangleID) { return SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID); })
714 Вызывает SelectionMechanic->NotifyMeshChanged(true)
720 Объявляет — constexpr bool bBroadcastChange = false;
721 Вызывает SelectionMechanic->SetSelection(CurrentSelection, bBroadcastChange)
722 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-118210"></a>

## UClothMeshSelectionTool::NotifyTargetChanged::__anon5fc2a9c91102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 699 · function

```
UClothMeshSelectionTool::NotifyTargetChanged::__anon5fc2a9c91102(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 699–707

```
698 Захват лямбды — [this]
700 Записывает в Topology значение MakeUnique<UE::Geometry::FTriangleGroupTopology>(&Mesh, true)
702 Вызывает SelectionMechanic->Initialize(&Mesh, FTransform3d(), GetTargetWorld(), Topology.Get(), [this]() { return PreviewMesh->GetSpatial(); })
```

<a id="sym-118211"></a>

## UClothMeshSelectionTool::NotifyTargetChanged::__anon5fc2a9c91102::__anon5fc2a9c91202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 706 · function

```
UClothMeshSelectionTool::NotifyTargetChanged::__anon5fc2a9c91102::__anon5fc2a9c91202()
```

Лямбда AST · строки 706–706

```
706 Захват лямбды — [this]
706 Возвращает PreviewMesh->GetSpatial()
```

<a id="sym-118212"></a>

## UClothMeshSelectionTool::NotifyTargetChanged::__anon5fc2a9c91302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.cpp, строка 710 · function

```
UClothMeshSelectionTool::NotifyTargetChanged::__anon5fc2a9c91302(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 710–712

```
709 Захват лямбды — [this]
711 Возвращает SelectionMechanic->GetActiveSelection().IsSelectedTriangle(Mesh, Topology.Get(), TriangleID)
```

<a id="sym-118213"></a>

## UClothMeshSelectionMechanic::UpdateSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 42 · prototype

```
bool UClothMeshSelectionMechanic::UpdateSelection(const FRay & WorldRay,FVector3d & LocalHitPositionOut,FVector3d & LocalHitNormalOut)
```

[Разбор связанной реализации](symbols-0119.md#sym-118179)

<a id="sym-118214"></a>

## UClothMeshSelectionToolActions::Initialize

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 55 · function

```
void UClothMeshSelectionToolActions::Initialize(UClothMeshSelectionTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–55

```
55 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-118215"></a>

## UClothMeshSelectionToolActions::PostAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 57 · prototype

```
UE_API void UClothMeshSelectionToolActions::PostAction(EClothMeshSelectionToolActions Action)
```

[Разбор связанной реализации](symbols-0119.md#sym-118177)

<a id="sym-118216"></a>

## UClothMeshSelectionToolActions::GrowSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 60 · function

```
void UClothMeshSelectionToolActions::GrowSelection()
```

Передаёт управление PostAction с аргументами EClothMeshSelectionToolActions::GrowSelection. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает PostAction(EClothMeshSelectionToolActions::GrowSelection)
```

<a id="sym-118217"></a>

## UClothMeshSelectionToolActions::ShrinkSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 66 · function

```
void UClothMeshSelectionToolActions::ShrinkSelection()
```

Передаёт управление PostAction с аргументами EClothMeshSelectionToolActions::ShrinkSelection. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает PostAction(EClothMeshSelectionToolActions::ShrinkSelection)
```

<a id="sym-118218"></a>

## UClothMeshSelectionToolActions::FloodSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 72 · function

```
void UClothMeshSelectionToolActions::FloodSelection()
```

Передаёт управление PostAction с аргументами EClothMeshSelectionToolActions::FloodSelection. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает PostAction(EClothMeshSelectionToolActions::FloodSelection)
```

<a id="sym-118219"></a>

## UClothMeshSelectionToolActions::ClearSelection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 78 · function

```
void UClothMeshSelectionToolActions::ClearSelection()
```

Передаёт управление PostAction с аргументами EClothMeshSelectionToolActions::ClearSelection. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает PostAction(EClothMeshSelectionToolActions::ClearSelection)
```

<a id="sym-118220"></a>

## UClothMeshSelectionToolProperties::PostEditChangeProperty

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 106 · prototype

```
UE_API void UClothMeshSelectionToolProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0119.md#sym-118178)

<a id="sym-118221"></a>

## UClothMeshSelectionTool::Setup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 119 · prototype

```
UE_API void UClothMeshSelectionTool::Setup()
```

[Разбор связанной реализации](symbols-0119.md#sym-118182)

<a id="sym-118222"></a>

## UClothMeshSelectionTool::OnShutdown

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 120 · prototype

```
UE_API void UClothMeshSelectionTool::OnShutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118193)

<a id="sym-118223"></a>

## UClothMeshSelectionTool::Render

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 121 · prototype

```
UE_API void UClothMeshSelectionTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0119.md#sym-118194)

<a id="sym-118224"></a>

## UClothMeshSelectionTool::DrawHUD

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 122 · prototype

```
UE_API void UClothMeshSelectionTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0119.md#sym-118195)

<a id="sym-118225"></a>

## UClothMeshSelectionTool::OnTick

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 124 · prototype

```
UE_API void UClothMeshSelectionTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0119.md#sym-118196)

<a id="sym-118226"></a>

## UClothMeshSelectionTool::HasCancel

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 126 · function

```
bool UClothMeshSelectionTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-118227"></a>

## UClothMeshSelectionTool::HasAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 127 · function

```
bool UClothMeshSelectionTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 127–127

```
127 Возвращает true
```

<a id="sym-118228"></a>

## UClothMeshSelectionTool::CanAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 128 · prototype

```
UE_API bool UClothMeshSelectionTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118197)

<a id="sym-118229"></a>

## UClothMeshSelectionTool::GetWorldSpaceFocusBox

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 131 · prototype

```
UE_API FBox UClothMeshSelectionTool::GetWorldSpaceFocusBox()
```

[Разбор связанной реализации](symbols-0119.md#sym-118198)

Комментарий исходника

```
IInteractiveToolCameraFocusAPI implementation
```

<a id="sym-118230"></a>

## UClothMeshSelectionTool::SetDataflowContextObject

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 133 · prototype

```
UE_API void UClothMeshSelectionTool::SetDataflowContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

[Разбор связанной реализации](symbols-0119.md#sym-118199)

<a id="sym-118231"></a>

## UClothMeshSelectionTool::GetSelectedNodeInfo

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 135 · prototype

```
UE_API bool UClothMeshSelectionTool::GetSelectedNodeInfo(FString & OutMapName,UE::Geometry::FGroupTopologySelection & OutSelection,EChaosClothAssetSelectionOverrideType & OutOverrideType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118200)

<a id="sym-118232"></a>

## UClothMeshSelectionTool::UpdateSelectedNode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 136 · prototype

```
UE_API void UClothMeshSelectionTool::UpdateSelectedNode()
```

[Разбор связанной реализации](symbols-0119.md#sym-118205)

<a id="sym-118233"></a>

## UClothMeshSelectionTool::RequestAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 163 · prototype

```
UE_API void UClothMeshSelectionTool::RequestAction(EClothMeshSelectionToolActions ActionType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118207)

<a id="sym-118234"></a>

## UClothMeshSelectionTool::NotifyTargetChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 165 · prototype

```
UE_API void UClothMeshSelectionTool::NotifyTargetChanged()
```

[Разбор связанной реализации](symbols-0119.md#sym-118209)

<a id="sym-118235"></a>

## UClothMeshSelectionTool::ApplyAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 173 · prototype

```
UE_API void UClothMeshSelectionTool::ApplyAction(EClothMeshSelectionToolActions ActionType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118208)

<a id="sym-118236"></a>

## UClothMeshSelectionTool::InitializeSculptMeshFromTarget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothMeshSelectionTool.h, строка 175 · prototype

```
UE_API void UClothMeshSelectionTool::InitializeSculptMeshFromTarget()
```

[Разбор связанной реализации](symbols-0119.md#sym-118180)

<a id="sym-118237"></a>

## FClothEditorWeightMapPaintToolActionCommands::FClothEditorWeightMapPaintToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.cpp, строка 7 · function

```
FClothEditorWeightMapPaintToolActionCommands::FClothEditorWeightMapPaintToolActionCommands()
```

AST · строки 7–9

```
7 Инициализирует — : FClothToolActionCommands<FClothEditorWeightMapPaintToolActionCommands, UClothEditorWeightMapPaintTool>( TEXT("ClothEditorWeightMapPaintToolContext"), LOCTEXT("ClothEditorWeightMapPaintToolContext", "Cloth Weight Map Paint Tool Context"))
9 Пустое тело функции.
```

<a id="sym-118238"></a>

## FClothMeshSelectionToolActionCommands::FClothMeshSelectionToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.cpp, строка 11 · function

```
FClothMeshSelectionToolActionCommands::FClothMeshSelectionToolActionCommands()
```

AST · строки 11–13

```
11 Инициализирует — : FClothToolActionCommands<FClothMeshSelectionToolActionCommands, UClothMeshSelectionTool>( TEXT("ClothSelectionToolContext"), LOCTEXT("ClothSelectionToolContext", "Cloth Selection Tool Context"))
13 Пустое тело функции.
```

<a id="sym-118239"></a>

## FClothTransferSkinWeightsToolActionCommands::FClothTransferSkinWeightsToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.cpp, строка 15 · function

```
FClothTransferSkinWeightsToolActionCommands::FClothTransferSkinWeightsToolActionCommands()
```

AST · строки 15–17

```
15 Инициализирует — : FClothToolActionCommands<FClothTransferSkinWeightsToolActionCommands, UClothTransferSkinWeightsTool>( TEXT("ClothTransferSkinWeightsToolContext"), LOCTEXT("ClothTransferSkinWeightsToolContext", "Cloth Transfer Skin Weights Tool Context"))
17 Пустое тело функции.
```

<a id="sym-118240"></a>

## FClothToolActionCommandBindings::FClothToolActionCommandBindings

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.cpp, строка 19 · function

```
FClothToolActionCommandBindings::FClothToolActionCommandBindings()
```

AST · строки 19–27

```
24 Вызывает FClothEditorWeightMapPaintToolActionCommands::Register()
25 Вызывает FClothMeshSelectionToolActionCommands::Register()
26 Вызывает FClothTransferSkinWeightsToolActionCommands::Register()
```

<a id="sym-118241"></a>

## FClothToolActionCommandBindings::UnbindActiveCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.cpp, строка 29 · function

```
void FClothToolActionCommandBindings::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

AST · строки 29–45

```
31 Если (FClothEditorWeightMapPaintToolActionCommands::IsRegistered())
33   Вызывает FClothEditorWeightMapPaintToolActionCommands::Get().UnbindActiveCommands(UICommandList)
36 Если (FClothMeshSelectionToolActionCommands::IsRegistered())
38   Вызывает FClothMeshSelectionToolActionCommands::Get().UnbindActiveCommands(UICommandList)
41 Если (FClothTransferSkinWeightsToolActionCommands::IsRegistered())
43   Вызывает FClothTransferSkinWeightsToolActionCommands::Get().UnbindActiveCommands(UICommandList)
```

<a id="sym-118242"></a>

## FClothToolActionCommandBindings::BindCommandsForCurrentTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.cpp, строка 47 · function

```
void FClothToolActionCommandBindings::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

AST · строки 47–61

```
49 Если (ExactCast<UClothEditorWeightMapPaintTool>(Tool) && FClothEditorWeightMapPaintToolActionCommands::IsRegistered())
51   Вызывает FClothEditorWeightMapPaintToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
53 Иначе
53   Если (ExactCast<UClothMeshSelectionTool>(Tool) && FClothMeshSelectionToolActionCommands::IsRegistered())
55     Вызывает FClothMeshSelectionToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
57   Иначе
57     Если (ExactCast<UClothTransferSkinWeightsTool>(Tool) && FClothTransferSkinWeightsToolActionCommands::IsRegistered())
59       Вызывает FClothTransferSkinWeightsToolActionCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
```

<a id="sym-118243"></a>

## FClothToolActionCommands::FClothToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 26 · function

```
FClothToolActionCommands::FClothToolActionCommands(const FName InContextName,const FText & InContextDesc)
```

AST · строки 26–27

```
26 Инициализирует — : TInteractiveToolCommands<T>(InContextName, InContextDesc, NAME_None, FAppStyle::GetAppStyleSetName())
27 Пустое тело функции.
```

<a id="sym-118244"></a>

## FClothToolActionCommands::GetToolDefaultObjectList

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 29 · function

```
void FClothToolActionCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 29–32

```
31 Вызывает ToolCDOs.Add(GetMutableDefault<ToolClass>())
```

<a id="sym-118245"></a>

## FClothEditorWeightMapPaintToolActionCommands::FClothEditorWeightMapPaintToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 40 · prototype

```
FClothEditorWeightMapPaintToolActionCommands::FClothEditorWeightMapPaintToolActionCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118237)

<a id="sym-118246"></a>

## FClothMeshSelectionToolActionCommands::FClothMeshSelectionToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 46 · prototype

```
FClothMeshSelectionToolActionCommands::FClothMeshSelectionToolActionCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118238)

<a id="sym-118247"></a>

## FClothTransferSkinWeightsToolActionCommands::FClothTransferSkinWeightsToolActionCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 52 · prototype

```
FClothTransferSkinWeightsToolActionCommands::FClothTransferSkinWeightsToolActionCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118239)

<a id="sym-118248"></a>

## FClothToolActionCommandBindings::FClothToolActionCommandBindings

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 62 · prototype

```
FClothToolActionCommandBindings::FClothToolActionCommandBindings()
```

[Разбор связанной реализации](symbols-0119.md#sym-118240)

<a id="sym-118249"></a>

## FClothToolActionCommandBindings::UnbindActiveCommands

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 63 · prototype

```
void FClothToolActionCommandBindings::UnbindActiveCommands(const TSharedPtr<FUICommandList> & UICommandList) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118241)

<a id="sym-118250"></a>

## FClothToolActionCommandBindings::BindCommandsForCurrentTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothToolActionCommandBindings.h, строка 64 · prototype

```
void FClothToolActionCommandBindings::BindCommandsForCurrentTool(const TSharedPtr<FUICommandList> & UICommandList,UInteractiveTool * Tool) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118242)

<a id="sym-118251"></a>

## UE::Chaos::ClothAsset::Private::FClothTransferSkinWeightsOp::FClothTransferSkinWeightsOp

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 31 · function

```
UE::Chaos::ClothAsset::Private::FClothTransferSkinWeightsOp::FClothTransferSkinWeightsOp()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-118252"></a>

## UE::Chaos::ClothAsset::Private::FClothTransferSkinWeightsOp::CalculateResult

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 37 · function

```
void UE::Chaos::ClothAsset::Private::FClothTransferSkinWeightsOp::CalculateResult(FProgressCancel * Progress)
```

AST · строки 37–44

```
39 Объявляет — using namespace UE::Geometry;
41 Объявляет — FGeometryResult OpResult;
42 Записывает в OpResult.Result значение EGeometryResultType::Success
43 Вызывает SetResultInfo(OpResult)
```

<a id="sym-118253"></a>

## UClothTransferSkinWeightsTool::Setup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 52 · function

```
void UClothTransferSkinWeightsTool::Setup()
```

AST · строки 52–185

```
54 Вызывает USingleSelectionMeshEditingTool::Setup()
56 Записывает в TransferSkinWeightsNode значение DataflowContextObject->GetSelectedNodeOfType<FChaosClothAssetTransferSkinWeightsNode>()
57 Вызывает checkf(TransferSkinWeightsNode, TEXT("No Transfer Skin Weights Node is currently selected, or more than one node is selected"))
59 Записывает в ToolProperties значение NewObject<UClothTransferSkinWeightsToolProperties>(this)
61 Вызывает SetSRTPropertiesFromTransform(TransferSkinWeightsNode->Transform)
62 Записывает в ToolProperties->SourceMesh значение TransferSkinWeightsNode->SkeletalMesh
64 Вызывает AddToolPropertySource(ToolProperties)
71 Записывает в TargetClothPreview значение NewObject<UMeshOpPreviewWithBackgroundCompute>(this)
72 Вызывает TargetClothPreview->Setup(GetTargetWorld(), this)
73 Вызывает ToolSetupUtil::ApplyRenderingConfigurationToPreview(TargetClothPreview->PreviewMesh, Target)
74 Объявляет — UMaterialInterface* const TargetMaterial = ToolSetupUtil::GetDefaultSculptMaterial(GetToolManager());
75 Вызывает TargetClothPreview->ConfigureMaterials(TargetMaterial, TargetMaterial)
78 Вызывает TargetClothPreview->SetIsMeshTopologyConstant(true, EMeshRenderAttributeFlags::VertexColors)
80 Вызывает TargetClothPreview->OnOpCompleted.AddUObject(this, &UClothTransferSkinWeightsTool::OpFinishedCallback)
81 Вызывает TargetClothPreview->OnMeshUpdated.AddUObject(this, &UClothTransferSkinWeightsTool::PreviewMeshUpdatedCallback)
84 Объявляет — static FGetMeshParameters GetMeshParams;
85 Записывает в GetMeshParams.bWantMeshTangents значение true
86 Объявляет — UE::Geometry::FDynamicMesh3 InitialPreviewMesh = UE::ToolTarget::GetDynamicMeshCopy(Target, GetMeshParams);
87 Вызывает TargetClothPreview->PreviewMesh->UpdatePreview(MoveTemp(InitialPreviewMesh))
89 Вызывает TargetClothPreview->SetVisibility(true)
95 Записывает в SourceMeshParentActor значение GetTargetWorld()->SpawnActor<AInternalToolFrameworkActor>()
96 Записывает в SourceMeshComponent значение NewObject<USkeletalMeshComponent>(SourceMeshParentActor)
97 Вызывает SourceMeshComponent->SetDisablePostProcessBlueprint(true)
98 Вызывает SourceMeshParentActor->SetRootComponent(SourceMeshComponent)
99 Вызывает SourceMeshComponent->RegisterComponent()
102 Вызывает ToolProperties->WatchProperty(TransferSkinWeightsNode->Transform, [this](const FTransform& Transform) { SetSRTPropertiesFromTransform(Transform); }, [this](const FTransform& Transform1, const FTransform& Transform2) { return !Transform1.Equals(Transform2, 0.f); })
112 Вызывает ToolProperties->WatchProperty(ToolProperties->SourceMesh, [this](TObjectPtr<USkeletalMesh> Mesh) { UpdateSourceMesh(Mesh); })
114 Вызывает ToolProperties->WatchProperty(TransferSkinWeightsNode->SkeletalMesh, [this](TObjectPtr<USkeletalMesh> Mesh) { ToolProperties->SourceMesh = Mesh; // this triggers the WatchProperty of ToolProperties->SourceMesh above })
119 Вызывает ToolProperties->WatchProperty(ToolProperties->bHideSourceMesh, [this](bool bNewHideSourceMesh) { check(SourceMeshComponent); SourceMeshComponent->SetVisibility(!bNewHideSourceMesh); })
129 Вызывает ToolProperties->WatchProperty(ToolProperties->SourceMeshTranslation, [this](const FVector3d& NewTranslation) { if (DataBinder) { DataBinder->UpdateAfterDataEdit(); } })
137 Вызывает ToolProperties->WatchProperty(ToolProperties->SourceMeshRotation, [this](const FVector3d& NewTranslation) { if (DataBinder) { DataBinder->UpdateAfterDataEdit(); } })
145 Вызывает ToolProperties->WatchProperty(ToolProperties->SourceMeshScale, [this](const FVector3d& NewTranslation) { if (DataBinder) { DataBinder->UpdateAfterDataEdit(); } })
154 Объявляет — UInteractiveGizmoManager* const GizmoManager = GetToolManager()->GetPairedGizmoManager();
155 Вызывает ensure(GizmoManager)
156 Записывает в SourceMeshTransformProxy значение NewObject<UTransformProxy>(this)
157 Вызывает ensure(SourceMeshTransformProxy)
158 Вызывает SourceMeshTransformProxy->SetTransform(TransferSkinWeightsNode->Transform)
160 Вызывает SourceMeshTransformProxy->OnTransformChanged.AddWeakLambda(this, [this](UTransformProxy*, FTransform NewTransform) { if (SourceMeshParentActor) { SourceMeshParentActor->SetActorTransform(NewTransform); } })
168 Записывает в SourceMeshTransformGizmo значение UE::TransformGizmoUtil::CreateCustomTransformGizmo(GizmoManager, ETransformGizmoSubElements::FullTranslateRotateScale, this)
169 Вызывает ensure(SourceMeshTransformGizmo)
171 Вызывает SourceMeshTransformGizmo->SetActiveTarget(SourceMeshTransformProxy, GetToolManager())
172 Вызывает SourceMeshTransformGizmo->SetVisibility(ToolProperties->SourceMesh != nullptr)
173 Записывает в SourceMeshTransformGizmo->bUseContextCoordinateSystem значение false
174 Записывает в SourceMeshTransformGizmo->bUseContextGizmoMode значение false
175 Записывает в SourceMeshTransformGizmo->CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
177 Записывает в DataBinder значение MakeShared<FTransformGizmoDataBinder>()
178 Вызывает DataBinder->InitializeBoundVectors(&ToolProperties->SourceMeshTranslation, &ToolProperties->SourceMeshRotation, &ToolProperties->SourceMeshScale)
179 Вызывает DataBinder->BindToInitializedGizmo(SourceMeshTransformGizmo, SourceMeshTransformProxy)
182 Вызывает UpdateSourceMesh(ToolProperties->SourceMesh)
184 Вызывает UE::ToolTarget::HideSourceObject(Target)
```

<a id="sym-118254"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 104 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0102(const FTransform& Transform)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Вызывает SetSRTPropertiesFromTransform(Transform)
```

<a id="sym-118255"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 108 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0202(const FTransform& Transform1, const FTransform& Transform2)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Возвращает !Transform1.Equals(Transform2, 0.f)
```

<a id="sym-118256"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 112 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0302(TObjectPtr<USkeletalMesh> Mesh)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — [this]
112 Вызывает UpdateSourceMesh(Mesh)
```

<a id="sym-118257"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 115 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0402(TObjectPtr<USkeletalMesh> Mesh)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [this]
116 Записывает в ToolProperties->SourceMesh значение Mesh
```

<a id="sym-118258"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 120 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0502(bool bNewHideSourceMesh)
```

Лямбда AST · строки 120–123

```
119 Захват лямбды — [this]
121 Вызывает check(SourceMeshComponent)
122 Вызывает SourceMeshComponent->SetVisibility(!bNewHideSourceMesh)
```

<a id="sym-118259"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 130 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0602(const FVector3d& NewTranslation)
```

Лямбда AST · строки 130–135

```
129 Захват лямбды — [this]
131 Если (DataBinder)
133   Вызывает DataBinder->UpdateAfterDataEdit()
```

<a id="sym-118260"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 138 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0702(const FVector3d& NewTranslation)
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — [this]
139 Если (DataBinder)
141   Вызывает DataBinder->UpdateAfterDataEdit()
```

<a id="sym-118261"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 146 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0802(const FVector3d& NewTranslation)
```

Лямбда AST · строки 146–151

```
145 Захват лямбды — [this]
147 Если (DataBinder)
149   Вызывает DataBinder->UpdateAfterDataEdit()
```

<a id="sym-118262"></a>

## UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 161 · function

```
UClothTransferSkinWeightsTool::Setup::__anon33c4cbeb0902(UTransformProxy*, FTransform NewTransform)
```

Лямбда AST · строки 161–166

```
160 Захват лямбды — [this]
162 Если (SourceMeshParentActor)
164   Вызывает SourceMeshParentActor->SetActorTransform(NewTransform)
```

<a id="sym-118263"></a>

## UClothTransferSkinWeightsTool::Shutdown

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 187 · function

```
void UClothTransferSkinWeightsTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 187–234

```
189 Вызывает USingleSelectionMeshEditingTool::Shutdown(ShutdownType)
191 Если (ShutdownType == EToolShutdownType::Accept)
193   Записывает в TransferSkinWeightsNode->SkeletalMesh значение ToolProperties->SourceMesh
194   Записывает в TransferSkinWeightsNode->Transform значение TransformFromProperties()
195   Вызывает TransferSkinWeightsNode->Invalidate()
196   Если (DataflowContextObject)
198     Если (TObjectPtr<UDataflow> const Dataflow = DataflowContextObject->GetDataflowAsset())
200       Вызывает Dataflow->MarkPackageDirty()
205 Если (SourceMeshTransformProxy)
207   Вызывает SourceMeshTransformProxy->OnTransformChanged.RemoveAll(this)
208   Вызывает SourceMeshTransformProxy->OnEndTransformEdit.RemoveAll(this)
211 Если (TargetClothPreview)
213   Вызывает TargetClothPreview->OnMeshUpdated.RemoveAll(this)
214   Вызывает TargetClothPreview->Shutdown()
215   Записывает в TargetClothPreview значение nullptr
218 Если (SourceMeshComponent)
220   Вызывает SourceMeshComponent->DestroyComponent()
221   Записывает в SourceMeshComponent значение nullptr
224 Если (SourceMeshParentActor)
226   Вызывает SourceMeshParentActor->Destroy()
227   Записывает в SourceMeshParentActor значение nullptr
230 Вызывает GetToolManager()->GetPairedGizmoManager()->DestroyAllGizmosByOwner(this)
231 Записывает в SourceMeshTransformGizmo значение nullptr
233 Вызывает UE::ToolTarget::ShowSourceObject(Target)
```

<a id="sym-118264"></a>

## UClothTransferSkinWeightsTool::CanAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 237 · function

```
bool UClothTransferSkinWeightsTool::CanAccept() const
```

AST · строки 237–246

```
239 Объявляет — const FTransform& TransformOnNode = TransferSkinWeightsNode->Transform;
239 Операция — ;
241 Возвращает (ToolProperties->SourceMesh != TransferSkinWeightsNode->SkeletalMesh) || (ToolProperties->SourceMeshRotation != TransformOnNode.Rotator().Euler()) || (ToolProperties->SourceMeshTranslation != TransformOnNode.GetTranslation()) || (ToolProperties->SourceMeshScale != TransformOnNode.GetScale3D())
```

<a id="sym-118265"></a>

## UClothTransferSkinWeightsTool::OnTick

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 248 · function

```
void UClothTransferSkinWeightsTool::OnTick(float DeltaTime)
```

AST · строки 248–254

```
250 Если (TargetClothPreview)
252   Вызывает TargetClothPreview->Tick(DeltaTime)
```

<a id="sym-118266"></a>

## UClothTransferSkinWeightsTool::MakeNewOperator

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 256 · function

```
TUniquePtr<UE::Geometry::FDynamicMeshOperator> UClothTransferSkinWeightsTool::MakeNewOperator()
```

AST · строки 256–261

```
258 Объявляет — TUniquePtr<UE::Chaos::ClothAsset::Private::FClothTransferSkinWeightsOp> TransferOp = MakeUnique<UE::Chaos::ClothAsset::Private::FClothTransferSkinWeightsOp>();
260 Возвращает TransferOp
```

<a id="sym-118267"></a>

## UClothTransferSkinWeightsTool::SetDataflowEditorContextObject

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 263 · function

```
void UClothTransferSkinWeightsTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

Выполняет присваивание DataflowContextObject из InDataflowContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в DataflowContextObject значение InDataflowContextObject
```

<a id="sym-118268"></a>

## UClothTransferSkinWeightsTool::TransformFromProperties

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 268 · function

```
FTransform UClothTransferSkinWeightsTool::TransformFromProperties() const
```

AST · строки 268–272

```
270 Объявляет — const FRotator Rotation = FRotator::MakeFromEuler(ToolProperties->SourceMeshRotation);
271 Возвращает FTransform(Rotation, ToolProperties->SourceMeshTranslation, ToolProperties->SourceMeshScale)
```

<a id="sym-118269"></a>

## UClothTransferSkinWeightsTool::SetSRTPropertiesFromTransform

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 274 · function

```
void UClothTransferSkinWeightsTool::SetSRTPropertiesFromTransform(const FTransform & Transform) const
```

AST · строки 274–279

```
276 Записывает в ToolProperties->SourceMeshRotation значение Transform.Rotator().Euler()
277 Записывает в ToolProperties->SourceMeshTranslation значение Transform.GetTranslation()
278 Записывает в ToolProperties->SourceMeshScale значение Transform.GetScale3D()
```

<a id="sym-118270"></a>

## UClothTransferSkinWeightsTool::UpdateSourceMesh

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 281 · function

```
void UClothTransferSkinWeightsTool::UpdateSourceMesh(TObjectPtr<USkeletalMesh> Mesh)
```

AST · строки 281–308

```
283 Вызывает checkf(ToolProperties, TEXT("ToolProperties is expected to be non-null. Be sure to run Setup() on this tool when it is created."))
285 Если (Mesh == SourceMeshComponent->GetSkeletalMeshAsset())
287   Завершает вызов без значения
290 Вызывает SourceMeshComponent->SetSkeletalMeshAsset(Mesh)
292 Если (Mesh)
295   Вызывает SourceMeshParentActor->SetActorTransform(TransformFromProperties())
296   Вызывает SourceMeshComponent->SetVisibility(!ToolProperties->bHideSourceMesh)
299   Вызывает SourceMeshTransformGizmo->ReinitializeGizmoTransform(SourceMeshParentActor->GetActorTransform())
300   Вызывает SourceMeshTransformGizmo->SetVisibility(!ToolProperties->bHideSourceMesh)
301   Записывает в SourceMeshTransformGizmo->ActiveGizmoMode значение EToolContextTransformGizmoMode::Combined
303 Иначе
305   Вызывает SourceMeshComponent->SetVisibility(false)
306   Вызывает SourceMeshTransformGizmo->SetVisibility(false)
```

<a id="sym-118271"></a>

## UClothTransferSkinWeightsTool::OpFinishedCallback

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 311 · function

```
void UClothTransferSkinWeightsTool::OpFinishedCallback(const UE::Geometry::FDynamicMeshOperator * Op)
```

AST · строки 311–326

```
313 Если (Op->GetResultInfo().Result == UE::Geometry::EGeometryResultType::Failure)
315   Вызывает GetToolManager()->DisplayMessage(LOCTEXT("TransferOpFailedWarning", "Operation failed"), EToolMessageLevel::UserWarning)
316   Записывает в bHasOpFailedWarning значение true
318 Иначе
320   Если (bHasOpFailedWarning)
322     Вызывает GetToolManager()->DisplayMessage(FText(), EToolMessageLevel::UserWarning)
323     Записывает в bHasOpFailedWarning значение false
```

<a id="sym-118272"></a>

## UClothTransferSkinWeightsTool::PreviewMeshUpdatedCallback

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.cpp, строка 329 · function

```
void UClothTransferSkinWeightsTool::PreviewMeshUpdatedCallback(UMeshOpPreviewWithBackgroundCompute * Preview)
```

AST · строки 329–331

```
330 Пустое тело функции.
```

<a id="sym-118273"></a>

## UClothTransferSkinWeightsTool::Setup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 56 · prototype

```
UE_API void UClothTransferSkinWeightsTool::Setup()
```

[Разбор связанной реализации](symbols-0119.md#sym-118253)

Комментарий исходника

```
UInteractiveTool
```

<a id="sym-118274"></a>

## UClothTransferSkinWeightsTool::Shutdown

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 57 · prototype

```
UE_API void UClothTransferSkinWeightsTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118263)

<a id="sym-118275"></a>

## UClothTransferSkinWeightsTool::HasAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 58 · function

```
bool UClothTransferSkinWeightsTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-118276"></a>

## UClothTransferSkinWeightsTool::HasCancel

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 59 · function

```
bool UClothTransferSkinWeightsTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-118277"></a>

## UClothTransferSkinWeightsTool::CanAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 60 · prototype

```
UE_API bool UClothTransferSkinWeightsTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118264)

<a id="sym-118278"></a>

## UClothTransferSkinWeightsTool::OnTick

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 61 · prototype

```
UE_API void UClothTransferSkinWeightsTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0119.md#sym-118265)

<a id="sym-118279"></a>

## UClothTransferSkinWeightsTool::MakeNewOperator

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 64 · prototype

```
UE_API TUniquePtr<UE::Geometry::FDynamicMeshOperator> UClothTransferSkinWeightsTool::MakeNewOperator()
```

[Разбор связанной реализации](symbols-0119.md#sym-118266)

Комментарий исходника

```
IDynamicMeshOperatorFactory
```

<a id="sym-118280"></a>

## UClothTransferSkinWeightsTool::SetDataflowEditorContextObject

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 66 · prototype

```
UE_API void UClothTransferSkinWeightsTool::SetDataflowEditorContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

[Разбор связанной реализации](symbols-0119.md#sym-118267)

<a id="sym-118281"></a>

## UClothTransferSkinWeightsTool::TransformFromProperties

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 68 · prototype

```
UE_API FTransform UClothTransferSkinWeightsTool::TransformFromProperties() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118268)

<a id="sym-118282"></a>

## UClothTransferSkinWeightsTool::SetSRTPropertiesFromTransform

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 69 · prototype

```
UE_API void UClothTransferSkinWeightsTool::SetSRTPropertiesFromTransform(const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118269)

<a id="sym-118283"></a>

## UClothTransferSkinWeightsTool::UpdateSourceMesh

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 71 · prototype

```
UE_API void UClothTransferSkinWeightsTool::UpdateSourceMesh(TObjectPtr<USkeletalMesh> Mesh)
```

[Разбор связанной реализации](symbols-0119.md#sym-118270)

<a id="sym-118284"></a>

## UClothTransferSkinWeightsTool::OpFinishedCallback

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 73 · prototype

```
UE_API void UClothTransferSkinWeightsTool::OpFinishedCallback(const UE::Geometry::FDynamicMeshOperator * Op)
```

[Разбор связанной реализации](symbols-0119.md#sym-118271)

<a id="sym-118285"></a>

## UClothTransferSkinWeightsTool::PreviewMeshUpdatedCallback

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothTransferSkinWeightsTool.h, строка 75 · prototype

```
UE_API void UClothTransferSkinWeightsTool::PreviewMeshUpdatedCallback(UMeshOpPreviewWithBackgroundCompute * Preview)
```

[Разбор связанной реализации](symbols-0119.md#sym-118272)

<a id="sym-118286"></a>

## FWeightMapPaintBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.cpp, строка 13 · function

```
void FWeightMapPaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

AST · строки 13–41

```
19 Объявляет — UWeightMapPaintBrushOpProps* const Props = GetPropertySetAs<UWeightMapPaintBrushOpProps>();
20 Объявляет — const double TargetValue = (double)Props->GetAttribute();
22 Объявляет — const int32 NumVertices = Vertices.Num();
23 Вызывает ParallelFor(NumVertices, [&](int32 k) { if (bApplyRadiusLimit) { const FVector3d& StampPos = Stamp.LocalFrame.Origin; const int32 VertIdx = Vertices[k]; const FVector3d VertexPos = Mesh->GetVertex(VertIdx); const double DistanceSquared = (VertexPos - StampPos).SquaredLength(); if (DistanceSquared >= Stamp.Radius * Stamp.Radius) { return; } } const double ExistingValue = NewAttributesOut[k]; const double ValueDiff = TargetValue - ExistingValue; NewAttributesOut[k] = FMath::Clamp(ExistingValue + Stamp.Power * ValueDiff, 0.0, 1.0); })
```

<a id="sym-118287"></a>

## FWeightMapPaintBrushOp::ApplyStampByVertices::__anon9af76b500102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.cpp, строка 24 · function

```
FWeightMapPaintBrushOp::ApplyStampByVertices::__anon9af76b500102(int32 k)
```

Лямбда AST · строки 24–40

```
23 Захват лямбды — [&]
25 Если (bApplyRadiusLimit)
27   Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
28   Объявляет — const int32 VertIdx = Vertices[k];
29   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertIdx);
30   Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
31   Если (DistanceSquared >= Stamp.Radius * Stamp.Radius)
33     Завершает вызов без значения
37 Объявляет — const double ExistingValue = NewAttributesOut[k];
38 Объявляет — const double ValueDiff = TargetValue - ExistingValue;
39 Записывает в NewAttributesOut[k] значение FMath::Clamp(ExistingValue + Stamp.Power * ValueDiff, 0.0, 1.0)
```

<a id="sym-118288"></a>

## FWeightMapEraseBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.cpp, строка 48 · function

```
void FWeightMapEraseBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

AST · строки 48–77

```
54 Объявляет — UWeightMapEraseBrushOpProps* Props = GetPropertySetAs<UWeightMapEraseBrushOpProps>();
55 Объявляет — const double EraseAttribute = (double)Props->GetAttribute();
60 Вызывает check(NewAttributesOut.Num() == Vertices.Num())
62 Цикл — for (int32 k = 0; k < Vertices.Num(); ++k)
64   Если (bApplyRadiusLimit)
66     Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
67     Объявляет — const int32 VertIdx = Vertices[k];
68     Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertIdx);
69     Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
70     Если (DistanceSquared >= Stamp.Radius * Stamp.Radius)
72       Переходит к следующей итерации — continue;
75   Записывает в NewAttributesOut[k] значение EraseAttribute
```

<a id="sym-118289"></a>

## FWeightMapSmoothBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.cpp, строка 84 · function

```
void FWeightMapSmoothBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & VertexWeightValues)
```

AST · строки 84–158

```
92 Объявляет — const int32 NumVertices = Vertices.Num();
94 Объявляет — TMap<int32, int32> VertexToBufferIndexMap;
95 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumVertices; ++BufferIndex)
97   Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
98   Вызывает VertexToBufferIndexMap.Add(VertexIndex, BufferIndex)
102 Объявляет — TArray<double> OneRingAverages;
103 Вызывает OneRingAverages.SetNumUninitialized(NumVertices)
105 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumVertices; ++BufferIndex)
107   Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
108   Объявляет — double Accumulator = 0.0f;
109   Объявляет — int NumNeighbors = 0;
111   Перебор — for (const int32 NeighborIndex : Mesh->VtxVerticesItr(VertexIndex))
113     Если (VertexToBufferIndexMap.Contains(NeighborIndex))
115       Объявляет — const int32 NeighborBufferIndex = VertexToBufferIndexMap[NeighborIndex];
116       Обновляет Accumulator операцией += с VertexWeightValues[NeighborBufferIndex]
117       Операция — ++NumNeighbors
121   Если (NumNeighbors > 0)
123     Записывает в OneRingAverages[BufferIndex] значение Accumulator / NumNeighbors
125   Иначе
128     Записывает в OneRingAverages[BufferIndex] значение VertexWeightValues[BufferIndex]
133 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumVertices; ++BufferIndex)
135   Объявляет — const double Diff = OneRingAverages[BufferIndex] - VertexWeightValues[BufferIndex];
137   Объявляет — const int32 VertexIndex = Vertices[BufferIndex];
138   Объявляет — const FVector3d VertexPos = Mesh->GetVertex(VertexIndex);
140   Если (bApplyRadiusLimit)
142     Объявляет — const FVector3d& StampPos = Stamp.LocalFrame.Origin;
143     Объявляет — const double DistanceSquared = (VertexPos - StampPos).SquaredLength();
144     Если (DistanceSquared >= Stamp.Radius * Stamp.Radius)
146       Переходит к следующей итерации — continue;
150   Объявляет — double FalloffScalar = 1.0;
151   Если (this->Falloff)
153     Записывает в FalloffScalar значение GetFalloff().Evaluate(Stamp, VertexPos)
156   Обновляет VertexWeightValues[BufferIndex] операцией += с FalloffScalar * Stamp.Power * Diff
```

<a id="sym-118290"></a>

## FMeshVertexWeightMapEditBrushOp::ApplyStamp

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 16 · function

```
void FMeshVertexWeightMapEditBrushOp::ApplyStamp(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<FVector3d> & NewColorsOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 16–23

```
22 Вызывает check(false)
```

<a id="sym-118291"></a>

## FMeshVertexWeightMapEditBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 26 · prototype

```
void FMeshVertexWeightMapEditBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118292"></a>

## UWeightMapEraseBrushOpProps::GetAttribute

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 53 · function

```
double UWeightMapEraseBrushOpProps::GetAttribute()
```

AST · строки 53–53

```
53 Возвращает AttributeValue
```

<a id="sym-118293"></a>

## UWeightMapEraseBrushOpProps::GetFalloff

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 55 · function

```
float UWeightMapEraseBrushOpProps::GetFalloff()
```

AST · строки 55–55

```
55 Возвращает 0.0f
```

<a id="sym-118294"></a>

## FWeightMapEraseBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 64 · prototype

```
void FWeightMapEraseBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0119.md#sym-118288)

<a id="sym-118295"></a>

## UWeightMapPaintBrushOpProps::GetAttribute

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 92 · function

```
double UWeightMapPaintBrushOpProps::GetAttribute()
```

AST · строки 92–92

```
92 Возвращает AttributeValue
```

<a id="sym-118296"></a>

## UWeightMapPaintBrushOpProps::GetStrength

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 94 · function

```
float UWeightMapPaintBrushOpProps::GetStrength()
```

AST · строки 94–94

```
94 Возвращает Strength
```

<a id="sym-118297"></a>

## UWeightMapPaintBrushOpProps::SetStrength

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 95 · function

```
void UWeightMapPaintBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в Strength значение NewStrength
```

<a id="sym-118298"></a>

## UWeightMapPaintBrushOpProps::GetFalloff

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 97 · function

```
float UWeightMapPaintBrushOpProps::GetFalloff()
```

AST · строки 97–97

```
97 Возвращает 0.0f
```

<a id="sym-118299"></a>

## FWeightMapPaintBrushOp::IgnoreZeroMovements

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 105 · function

```
bool FWeightMapPaintBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–108

```
107 Возвращает false
```

<a id="sym-118300"></a>

## FWeightMapPaintBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 110 · prototype

```
void FWeightMapPaintBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0119.md#sym-118286)

<a id="sym-118301"></a>

## UWeightMapSmoothBrushOpProps::GetStrength

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 132 · function

```
float UWeightMapSmoothBrushOpProps::GetStrength()
```

AST · строки 132–132

```
132 Возвращает Strength
```

<a id="sym-118302"></a>

## UWeightMapSmoothBrushOpProps::SetStrength

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 133 · function

```
void UWeightMapSmoothBrushOpProps::SetStrength(float NewStrength)
```

Выполняет присваивание Strength из NewStrength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–133

```
133 Записывает в Strength значение NewStrength
```

<a id="sym-118303"></a>

## UWeightMapSmoothBrushOpProps::GetFalloff

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 138 · function

```
float UWeightMapSmoothBrushOpProps::GetFalloff()
```

AST · строки 138–138

```
138 Возвращает Falloff
```

<a id="sym-118304"></a>

## UWeightMapSmoothBrushOpProps::SetFalloff

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 139 · function

```
void UWeightMapSmoothBrushOpProps::SetFalloff(float NewFalloff)
```

Выполняет присваивание Falloff из NewFalloff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–139

```
139 Записывает в Falloff значение NewFalloff
```

<a id="sym-118305"></a>

## FWeightMapSmoothBrushOp::IgnoreZeroMovements

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 147 · function

```
bool FWeightMapSmoothBrushOp::IgnoreZeroMovements() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 147–150

```
149 Возвращает false
```

<a id="sym-118306"></a>

## FWeightMapSmoothBrushOp::ApplyStampByVertices

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintBrushOps.h, строка 152 · prototype

```
void FWeightMapSmoothBrushOp::ApplyStampByVertices(const FDynamicMesh3 * Mesh,const FSculptBrushStamp & Stamp,const TArray<int32> & Vertices,TArray<double> & NewAttributesOut)
```

[Разбор связанной реализации](symbols-0119.md#sym-118289)

<a id="sym-118307"></a>

## UClothEditorMeshWeightMapPaintToolActions::PostAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 76 · function

```
void UClothEditorMeshWeightMapPaintToolActions::PostAction(EClothEditorWeightMapPaintToolActions Action)
```

AST · строки 76–82

```
78 Если (ParentTool.IsValid())
80   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-118308"></a>

## UClothEditorUpdateWeightMapProperties::PostEditChangeProperty

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 88 · function

```
void UClothEditorUpdateWeightMapProperties::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 88–94

```
90 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UClothEditorUpdateWeightMapProperties, Name))
92   Вызывает UE::Chaos::ClothAsset::FWeightMapTools::MakeWeightMapName(Name)
```

<a id="sym-118309"></a>

## UClothEditorMeshWeightMapPaintToolShowHideProperties::PostAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 98 · function

```
void UClothEditorMeshWeightMapPaintToolShowHideProperties::PostAction(EClothEditorWeightMapPaintToolActions Action)
```

AST · строки 98–104

```
100 Если (ParentTool.IsValid())
102   Вызывает ParentTool->RequestAction(Action)
```

<a id="sym-118310"></a>

## UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 111 · function

```
void UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

AST · строки 111–133

```
114 Вызывает UMeshSculptToolBase::MapHorizontalBrushEditBehaviorToBrushSize(OutBehavior)
117 Записывает в OutBehavior.VerticalProperty.GetValueFunc значение [this]() { return FilterProperties->AttributeValue; }
122 Записывает в OutBehavior.VerticalProperty.SetValueFunc значение [this](float NewValue) { FilterProperties->AttributeValue = FMath::Min(1.0f, FMath::Max(NewValue, 0.f)); #if WITH_EDITOR FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UClothEditorWeightMapPaintBrushFilterProperties, AttributeValue))); FilterProperties->PostEditChangeProperty(PropertyChangedEvent); #endif }
130 Записывает в OutBehavior.VerticalProperty.Name значение LOCTEXT("AttributeValue", "Attribute Value")
131 Записывает в OutBehavior.VerticalProperty.EditRate значение 0.005f
132 Записывает в OutBehavior.VerticalProperty.bEnabled значение true
```

<a id="sym-118311"></a>

## UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anon24778fb80102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 118 · function

```
UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anon24778fb80102()
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [this]
119 Возвращает FilterProperties->AttributeValue
```

<a id="sym-118312"></a>

## UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anon24778fb80202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 123 · function

```
UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup::__anon24778fb80202(float NewValue)
```

Лямбда AST · строки 123–129

```
122 Захват лямбды — [this]
124 Записывает в FilterProperties->AttributeValue значение FMath::Min(1.0f, FMath::Max(NewValue, 0.f))
125 Ветка препроцессора — #if WITH_EDITOR
126   Объявляет — FPropertyChangedEvent PropertyChangedEvent(UBrushBaseProperties::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UClothEditorWeightMapPaintBrushFilterProperties, AttributeValue)));
127   Вызывает FilterProperties->PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-118313"></a>

## UClothEditorWeightMapPaintTool::Setup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 136 · function

```
void UClothEditorWeightMapPaintTool::Setup()
```

AST · строки 136–393

```
138 Вызывает UMeshSculptToolBase::Setup()
141 Записывает в WeightMapNodeToUpdate значение DataflowContextObject->GetSelectedNodeOfType<FChaosClothAssetWeightMapNode>()
142 Вызывает checkf(WeightMapNodeToUpdate, TEXT("No Weight Map Node is currently selected, or more than one node is selected"))
144 Вызывает SetToolDisplayName(LOCTEXT("ToolName", "Paint Weight Maps"))
147 Объявляет — FActorSpawnParameters SpawnInfo;
148 Записывает в PreviewMeshActor значение TargetWorld->SpawnActor<AInternalToolFrameworkActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
149 Записывает в DynamicMeshComponent значение NewObject<UDynamicMeshComponent>(PreviewMeshActor)
152 Записывает в PolyLassoMechanic значение NewObject<UPolyLassoMarqueeMechanic>(this)
153 Вызывает PolyLassoMechanic->Setup(this)
154 Вызывает PolyLassoMechanic->SetIsEnabled(false)
155 Записывает в PolyLassoMechanic->SpacingTolerance значение 10.0f
156 Вызывает PolyLassoMechanic->OnDrawPolyLassoFinished.AddUObject(this, &UClothEditorWeightMapPaintTool::OnPolyLassoFinished)
160 Записывает в PolygonSelectionMechanic значение NewObject<UPolygonSelectionMechanic>(this)
161 Записывает в PolygonSelectionMechanic->bAddSelectionFilterPropertiesToParentTool значение false
162 Вызывает PolygonSelectionMechanic->Setup(this)
163 Вызывает PolygonSelectionMechanic->SetIsEnabled(false)
164 Вызывает PolygonSelectionMechanic->OnSelectionChanged.AddUObject(this, &UClothEditorWeightMapPaintTool::OnSelectionModified)
167 Вызывает PolygonSelectionMechanic->SetShouldRemoveFromSelectionFunc([]() { return false; })
169 Записывает в PolygonSelectionMechanic->Properties->bSelectEdges значение false
170 Записывает в PolygonSelectionMechanic->Properties->bSelectFaces значение false
171 Записывает в PolygonSelectionMechanic->Properties->bSelectVertices значение true
173 Записывает в UpdateWeightMapProperties значение NewObject<UClothEditorUpdateWeightMapProperties>(this)
174 Записывает в UpdateWeightMapProperties->Name значение WeightMapNodeToUpdate->OutputName.StringValue
175 Записывает в UpdateWeightMapProperties->MapOverrideType значение WeightMapNodeToUpdate->MapOverrideType
177 Вызывает UpdateWeightMapProperties->WatchProperty(WeightMapNodeToUpdate->OutputName.StringValue, [this](const FString& NewName) { UpdateWeightMapProperties->Name = NewName; })
181 Вызывает AddToolPropertySource(UpdateWeightMapProperties)
184 Записывает в FilterProperties значение NewObject<UClothEditorWeightMapPaintBrushFilterProperties>(this)
185 Вызывает FilterProperties->WatchProperty(FilterProperties->ColorMap, [this](EClothEditorWeightMapDisplayType NewType) { UpdateVertexColorOverlay(); DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors); })
191 Вызывает FilterProperties->WatchProperty(FilterProperties->bHighlightZeroAndOne, [this](bool bNewValue) { UpdateVertexColorOverlay(); DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors); })
197 Вызывает FilterProperties->WatchProperty(FilterProperties->SubToolType, [this](EClothEditorWeightMapPaintInteractionType NewType) { UpdateSubToolType(NewType); })
199 Вызывает FilterProperties->WatchProperty(FilterProperties->BrushSize, [this](float NewSize) { UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize = NewSize; CalculateBrushRadius(); })
205 Вызывает FilterProperties->WatchProperty(FilterProperties->Falloff, [this](double NewFalloff) { // Brush indicator rendering uses this value GetActiveBrushOp()->PropertySet->SetFalloff(NewFalloff); })
212 Записывает в FilterProperties->BrushSize значение UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize
213 Вызывает FilterProperties->RestoreProperties(this)
214 Вызывает AddToolPropertySource(FilterProperties)
216 Вызывает InitializeIndicator()
219 Вызывает AddToolPropertySource(UMeshSculptToolBase::BrushProperties)
220 Записывает в UMeshSculptToolBase::BrushProperties->bShowPerBrushProps значение false
221 Записывает в UMeshSculptToolBase::BrushProperties->bShowFalloff значение true
222 Записывает в UMeshSculptToolBase::BrushProperties->bShowLazyness значение false
223 Записывает в UMeshSculptToolBase::BrushProperties->FlowRate значение 0.0f
224 Вызывает CalculateBrushRadius()
226 Записывает в PaintBrushOpProperties значение NewObject<UWeightMapPaintBrushOpProps>(this)
227 Вызывает RegisterBrushType((int32)EClothEditorWeightMapPaintBrushType::Paint, LOCTEXT("Paint", "Paint"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FWeightMapPaintBrushOp>(); }), PaintBrushOpProperties)
231 Записывает в SmoothBrushOpProperties значение NewObject<UWeightMapSmoothBrushOpProps>(this)
232 Вызывает RegisterBrushType((int32)EClothEditorWeightMapPaintBrushType::Smooth, LOCTEXT("SmoothBrushType", "Smooth"), MakeUnique<FLambdaMeshSculptBrushOpFactory>([this]() { return MakeUnique<FWeightMapSmoothBrushOp>(); }), SmoothBrushOpProperties)
237 Записывает в EraseBrushOpProperties значение NewObject<UWeightMapEraseBrushOpProps>(this)
239 Вызывает RegisterSecondaryBrushType((int32)EClothEditorWeightMapPaintBrushType::Erase, LOCTEXT("Erase", "Erase"), MakeUnique<TBasicMeshSculptBrushOpFactory<FWeightMapEraseBrushOp>>(), EraseBrushOpProperties)
243 Вызывает AddToolPropertySource(UMeshSculptToolBase::ViewProperties)
244 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::ViewProperties, true)
246 Вызывает AddToolPropertySource(UMeshSculptToolBase::GizmoProperties)
247 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::GizmoProperties, false)
249 Записывает в ActionsProps значение NewObject<UClothEditorMeshWeightMapPaintToolActions>(this)
250 Вызывает ActionsProps->Initialize(this)
251 Вызывает AddToolPropertySource(ActionsProps)
254 Вызывает FilterProperties->WatchProperty( FilterProperties->PrimaryBrushType, [this](EClothEditorWeightMapPaintBrushType NewType) { UpdateBrushType(NewType); })
257 Записывает в MeshElementsDisplay значение NewObject<UMeshElementsVisualizer>(this)
258 Вызывает MeshElementsDisplay->CreateInWorld(DynamicMeshComponent->GetWorld(), DynamicMeshComponent->GetComponentTransform())
259 Если (ensure(MeshElementsDisplay->Settings))
261   Записывает в MeshElementsDisplay->Settings->bShowNormalSeams значение false
262   Вызывает MeshElementsDisplay->Settings->RestoreProperties(this, TEXT("ClothEditorWeightMapPaintTool2"))
263   Вызывает AddToolPropertySource(MeshElementsDisplay->Settings)
265 Вызывает MeshElementsDisplay->SetMeshAccessFunction([this](UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc) { if (HiddenTriangles.Num() > 0 || PendingHiddenTriangles.Num() > 0) { const UE::Geometry::FDynamicMesh3* const FullMesh = GetSculptMesh(); TArray<int> NonHiddenTriangles; for (const int32 TID : FullMesh->TriangleIndicesItr()) { if (!HiddenTriangles.Contains(TID) && !PendingHiddenTriangles.Contains(TID)) { NonHiddenTriangles.Add(TID); } } UE::Geometry::FDynamicSubmesh3 Submesh(FullMesh, NonHiddenTriangles); ProcessFunc(Submesh.GetSubmesh()); } else { ProcessFunc(*GetSculptMesh()); } })
289 Записывает в ShowHideProperties значение NewObject<UClothEditorMeshWeightMapPaintToolShowHideProperties>()
290 Вызывает ShowHideProperties->Initialize(this)
291 Вызывает ShowHideProperties->WatchProperty(ShowHideProperties->ShowPatterns, [this](const TMap<int32, bool>& NewMap) { bool bAnySelected = false; for (const TPair<int32, bool>& KeyValue : NewMap) { if (KeyValue.Value) { bAnySelected = true; break; } } HiddenTriangles.Reset(); if (bAnySelected) { for (const TPair<int32, bool>& KeyValue : NewMap) { if (KeyValue.Value == false) { const int32 PatternIndex = KeyValue.Key; if (PatternIndex < PatternTriangleOffsetAndNum.Num()) { const TPair<int32, int32> StartAndNum = PatternTriangleOffsetAndNum[PatternIndex]; for (int32 TID = StartAndNum.Key; TID < StartAndNum.Key + StartAndNum.Value; ++TID) { HiddenTriangles.Add(TID); } } } } } MeshElementsDisplay->NotifyMeshChanged(); DynamicMeshComponent->FastNotifySecondaryTrianglesChanged(); }, [this](const TMap<int32, bool>& A, const TMap<int32, bool>& B) // Not-equal function for TMap { return (!A.OrderIndependentCompareEqual(B)); } )
332 Вызывает AddToolPropertySource(ShowHideProperties)
334 Записывает в UpdateWeightMapProperties->Name значение WeightMapNodeToUpdate->OutputName.StringValue
335 Записывает в UpdateWeightMapProperties->MapOverrideType значение WeightMapNodeToUpdate->MapOverrideType
336 Вызывает SetToolPropertySourceEnabled(UpdateWeightMapProperties, true)
339 Вызывает SetViewPropertiesEnabled(false)
340 Вызывает UpdateMaterialMode(EMeshEditingMaterialModes::VertexColor)
341 Вызывает UpdateWireframeVisibility(false)
342 Вызывает UpdateFlatShadingSetting(false)
345 Вызывает UpdateSubToolType(FilterProperties->SubToolType)
348 Вызывает UMeshSculptToolBase::OnCompleteSetup()
350 Вызывает UpdateBrushType(FilterProperties->PrimaryBrushType)
351 Вызывает SetActiveSecondaryBrushType((int32)EClothEditorWeightMapPaintBrushType::Erase)
353 Вызывает SetPrimaryFalloffType(EMeshSculptFalloffType::Smooth)
357 Вызывает InitializeSculptMeshFromTarget()
359 Вызывает UpdateShowHideProperties()
363 Объявляет — const int32 NumExpectedWeights = bHaveDynamicMeshToWeightConversion ? WeightToDynamicMesh.Num() : GetSculptMesh()->MaxVertexID();
364 Объявляет — TArray<float> CurrentWeights;
365 Вызывает CurrentWeights.SetNumZeroed(NumExpectedWeights)
366 Вызывает WeightMapNodeToUpdate->CalculateFinalVertexWeightValues(nullptr, InputWeightMap, TArrayView<float>(CurrentWeights))
368 Если (bHaveDynamicMeshToWeightConversion)
370   Цикл — for (int32 WeightID = 0; WeightID < CurrentWeights.Num(); ++WeightID)
372     Перебор — for (const int32 VertexID : WeightToDynamicMesh[WeightID])
374       Вызывает ActiveWeightMap->SetValue(VertexID, &CurrentWeights[WeightID])
378 Иначе
380   Цикл — for (int32 VertexID = 0; VertexID < CurrentWeights.Num(); ++VertexID)
382     Вызывает ActiveWeightMap->SetValue(VertexID, &CurrentWeights[VertexID])
387 Вызывает UpdateVertexColorOverlay()
388 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
390 Вызывает PostSetupCheck()
392 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-118314"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 167 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80302()
```

Лямбда AST · строки 167–167

```
167 Захват лямбды — []
167 Возвращает false
```

<a id="sym-118315"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 178 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80402(const FString& NewName)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [this]
179 Записывает в UpdateWeightMapProperties->Name значение NewName
```

<a id="sym-118316"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 187 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80502(EClothEditorWeightMapDisplayType NewType)
```

Лямбда AST · строки 187–190

```
186 Захват лямбды — [this]
188 Вызывает UpdateVertexColorOverlay()
189 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
```

<a id="sym-118317"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 193 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80602(bool bNewValue)
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [this]
194 Вызывает UpdateVertexColorOverlay()
195 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
```

<a id="sym-118318"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 198 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80702(EClothEditorWeightMapPaintInteractionType NewType)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [this]
198 Вызывает UpdateSubToolType(NewType)
```

<a id="sym-118319"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 200 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80802(float NewSize)
```

Лямбда AST · строки 200–203

```
199 Захват лямбды — [this]
201 Записывает в UMeshSculptToolBase::BrushProperties->BrushSize.AdaptiveSize значение NewSize
202 Вызывает CalculateBrushRadius()
```

<a id="sym-118320"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 206 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80902(double NewFalloff)
```

Лямбда AST · строки 206–209

```
205 Захват лямбды — [this]
208 Вызывает GetActiveBrushOp()->PropertySet->SetFalloff(NewFalloff)
```

<a id="sym-118321"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 228 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80a02()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает MakeUnique<FWeightMapPaintBrushOp>()
```

<a id="sym-118322"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80b02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 233 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80b02()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — [this]
233 Возвращает MakeUnique<FWeightMapSmoothBrushOp>()
```

<a id="sym-118323"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80c02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 255 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80c02(EClothEditorWeightMapPaintBrushType NewType)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Вызывает UpdateBrushType(NewType)
```

<a id="sym-118324"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80d02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 266 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80d02(UMeshElementsVisualizer::ProcessDynamicMeshFunc ProcessFunc)
```

Лямбда AST · строки 266–287

```
265 Захват лямбды — [this]
267 Если (HiddenTriangles.Num() > 0 || PendingHiddenTriangles.Num() > 0)
269   Объявляет — const UE::Geometry::FDynamicMesh3* const FullMesh = GetSculptMesh();
271   Объявляет — TArray<int> NonHiddenTriangles;
272   Перебор — for (const int32 TID : FullMesh->TriangleIndicesItr())
274     Если (!HiddenTriangles.Contains(TID) && !PendingHiddenTriangles.Contains(TID))
276       Вызывает NonHiddenTriangles.Add(TID)
280   Объявляет — UE::Geometry::FDynamicSubmesh3 Submesh(FullMesh, NonHiddenTriangles);
281   Вызывает ProcessFunc(Submesh.GetSubmesh())
283 Иначе
285   Вызывает ProcessFunc(*GetSculptMesh())
```

<a id="sym-118325"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80e02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 293 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80e02(const TMap<int32, bool>& NewMap)
```

Лямбда AST · строки 293–326

```
292 Захват лямбды — [this]
294 Объявляет — bool bAnySelected = false;
295 Перебор — for (const TPair<int32, bool>& KeyValue : NewMap)
297   Если (KeyValue.Value)
299     Записывает в bAnySelected значение true
300     Выходит из ближайшего цикла или switch — break;
304 Вызывает HiddenTriangles.Reset()
305 Если (bAnySelected)
307   Перебор — for (const TPair<int32, bool>& KeyValue : NewMap)
309     Если (KeyValue.Value == false)
311       Объявляет — const int32 PatternIndex = KeyValue.Key;
312       Если (PatternIndex < PatternTriangleOffsetAndNum.Num())
314         Объявляет — const TPair<int32, int32> StartAndNum = PatternTriangleOffsetAndNum[PatternIndex];
315         Цикл — for (int32 TID = StartAndNum.Key; TID < StartAndNum.Key + StartAndNum.Value; ++TID)
317           Вызывает HiddenTriangles.Add(TID)
324 Вызывает MeshElementsDisplay->NotifyMeshChanged()
325 Вызывает DynamicMeshComponent->FastNotifySecondaryTrianglesChanged()
```

<a id="sym-118326"></a>

## UClothEditorWeightMapPaintTool::Setup::__anon24778fb80f02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 328 · function

```
UClothEditorWeightMapPaintTool::Setup::__anon24778fb80f02(const TMap<int32, bool>& A, const TMap<int32, bool>& B)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [this]
329 Возвращает (!A.OrderIndependentCompareEqual(B))
```

<a id="sym-118327"></a>

## UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 395 · function

```
void UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget()
```

AST · строки 395–523

```
397 Вызывает InitializeSculptMeshComponent(DynamicMeshComponent, PreviewMeshActor)
400 Объявляет — FComponentMaterialSet MaterialSet = UE::ToolTarget::GetMaterialSet(Target);
401 Цикл — for (int k = 0; k < MaterialSet.Materials.Num(); ++k)
403   Вызывает DynamicMeshComponent->SetMaterial(k, MaterialSet.Materials[k])
406 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
407 Вызывает Mesh->EnableVertexColors(FVector3f::One())
408 Вызывает Mesh->Attributes()->EnablePrimaryColors()
409 Вызывает Mesh->Attributes()->PrimaryColors()->CreatePerVertex(0.f)
410 Объявляет — FAxisAlignedBox3d Bounds = Mesh->GetBounds(true);
412 Объявляет — TFuture<void> PrecomputeFuture = Async(UE::Chaos::ClothAsset::Private::WeightPaintToolAsyncExecTarget, [this]() { PrecomputeFilterData(); });
417 Объявляет — TFuture<void> OctreeFuture = Async(UE::Chaos::ClothAsset::Private::WeightPaintToolAsyncExecTarget, [Mesh, &Bounds, this]() { // initialize dynamic octree if (Mesh->TriangleCount() > 100000) { Octree.RootDimension = Bounds.MaxDim() / 10.0; Octree.SetMaxTreeDepth(4); } else { Octree.RootDimension = Bounds.MaxDim(); Octree.SetMaxTreeDepth(8); } Octree.Initialize(Mesh); });
434 Объявляет — TUniquePtr<FMeshRenderDecomposition> Decomp = MakeUnique<FMeshRenderDecomposition>();
435 Вызывает FMeshRenderDecomposition::BuildChunkedDecomposition(Mesh, &MaterialSet, *Decomp)
436 Вызывает Decomp->BuildAssociations(Mesh)
437 Вызывает DynamicMeshComponent->SetExternalDecomposition(MoveTemp(Decomp))
440 Вызывает InitializeBrushSizeRange(Bounds)
443 Записывает в InputWeightMap значение TConstArrayView<float>()
445 Если (DataflowContextObject)
447   Вызывает ensure(DataflowContextObject->IsUsingInputCollection())
448   Если (TSharedPtr<const FManagedArrayCollection> ClothCollection = DataflowContextObject->GetSelectedCollection())
450     Объявляет — using namespace UE::Chaos::ClothAsset;
451     Объявляет — const FNonManifoldMappingSupport NonManifoldMapping(*Mesh);
453     Объявляет — const bool bHasNonManifoldMapping = NonManifoldMapping.IsNonManifoldVertexInSource();
454     Объявляет — const bool bHas2D3DConversion = DataflowViewModeToClothViewMode(DataflowContextObject->GetConstructionViewMode()) == EClothPatternVertexType::Sim2D;
456     Записывает в bHaveDynamicMeshToWeightConversion значение bHasNonManifoldMapping || bHas2D3DConversion
458     Объявляет — FCollectionClothConstFacade Cloth(ClothCollection.ToSharedRef());
459     Вызывает check(Cloth.IsValid())
460     Если (bHasNonManifoldMapping)
462       Объявляет — const TConstArrayView<int32> SimVertex3DLookup = Cloth.GetSimVertex3DLookup();
464       Вызывает DynamicMeshToWeight.SetNumUninitialized(Mesh->VertexCount())
465       Вызывает WeightToDynamicMesh.Reset()
466       Вызывает WeightToDynamicMesh.SetNum(Cloth.GetNumSimVertices3D())
467       Цикл — for (int32 DynamicMeshVert = 0; DynamicMeshVert < Mesh->VertexCount(); ++DynamicMeshVert)
469         Записывает в DynamicMeshToWeight[DynamicMeshVert] значение NonManifoldMapping.GetOriginalNonManifoldVertexID(DynamicMeshVert)
470         Если (bHas2D3DConversion)
472           Записывает в DynamicMeshToWeight[DynamicMeshVert] значение SimVertex3DLookup[DynamicMeshToWeight[DynamicMeshVert]]
474         Вызывает WeightToDynamicMesh[DynamicMeshToWeight[DynamicMeshVert]].Add(DynamicMeshVert)
477     Иначе
477       Если (bHas2D3DConversion)
479         Записывает в DynamicMeshToWeight значение Cloth.GetSimVertex3DLookup()
480         Записывает в WeightToDynamicMesh значение Cloth.GetSimVertex2DLookup()
483     Объявляет — const bool bIsRenderMode = (WeightMapNodeToUpdate->MeshTarget == EChaosClothAssetWeightMapMeshTarget::Render);
486     Если (TSharedPtr<UE::Dataflow::FEngineContext> DataflowContext = DataflowContextObject->GetDataflowContext())
488       Объявляет — const FName InputName = WeightMapNodeToUpdate->GetInputName(*DataflowContext);
489       Если (bIsRenderMode)
491         Записывает в InputWeightMap значение Cloth.GetUserDefinedAttribute<float>(InputName, ClothCollectionGroup::RenderVertices)
493       Иначе
495         Записывает в InputWeightMap значение Cloth.GetWeightMap(InputName)
501 Вызывает PrecomputeFuture.Wait()
502 Вызывает OctreeFuture.Wait()
505 Объявляет — const int NumAttributeLayers = Mesh->Attributes()->NumWeightLayers();
506 Вызывает Mesh->Attributes()->SetNumWeightLayers(NumAttributeLayers + 1)
507 Записывает в ActiveWeightMap значение Mesh->Attributes()->GetWeightLayer(NumAttributeLayers)
508 Вызывает ActiveWeightMap->SetName(FName("PaintLayer"))
511 Вызывает DynamicMeshComponent->EnableSecondaryTriangleBuffers( [this](const FDynamicMesh3* Mesh, int32 TriangleID) { return PendingHiddenTriangles.Contains(TriangleID) || HiddenTriangles.Contains(TriangleID); })
516 Вызывает DynamicMeshComponent->SetSecondaryBuffersVisibility(false)
519 Объявляет — constexpr bool bAutoBuild = true;
520 Записывает в GradientSelectionTopology значение MakeUnique<UE::Geometry::FTriangleGroupTopology>(DynamicMeshComponent->GetMesh(), bAutoBuild)
521 Записывает в MeshSpatial значение MakeUnique<UE::Geometry::FDynamicMeshAABBTree3>(DynamicMeshComponent->GetMesh(), bAutoBuild)
522 Вызывает PolygonSelectionMechanic->Initialize(DynamicMeshComponent, GradientSelectionTopology.Get(), [this]() { return MeshSpatial.Get(); })
```

<a id="sym-118328"></a>

## UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81002

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 413 · function

```
UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81002()
```

Лямбда AST · строки 413–415

```
412 Захват лямбды — [this]
414 Вызывает PrecomputeFilterData()
```

<a id="sym-118329"></a>

## UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 418 · function

```
UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81102()
```

Лямбда AST · строки 418–431

```
417 Захват лямбды — [Mesh, &Bounds, this]
420 Если (Mesh->TriangleCount() > 100000)
422   Записывает в Octree.RootDimension значение Bounds.MaxDim() / 10.0
423   Вызывает Octree.SetMaxTreeDepth(4)
425 Иначе
427   Записывает в Octree.RootDimension значение Bounds.MaxDim()
428   Вызывает Octree.SetMaxTreeDepth(8)
430 Вызывает Octree.Initialize(Mesh)
```

<a id="sym-118330"></a>

## UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 513 · function

```
UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81202(const FDynamicMesh3* Mesh, int32 TriangleID)
```

Лямбда AST · строки 513–515

```
512 Захват лямбды — [this]
514 Возвращает PendingHiddenTriangles.Contains(TriangleID) || HiddenTriangles.Contains(TriangleID)
```

<a id="sym-118331"></a>

## UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 522 · function

```
UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget::__anon24778fb81302()
```

Лямбда AST · строки 522–522

```
522 Захват лямбды — [this]
522 Возвращает MeshSpatial.Get()
```

<a id="sym-118332"></a>

## UClothEditorWeightMapPaintTool::UpdateShowHideProperties

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 525 · function

```
void UClothEditorWeightMapPaintTool::UpdateShowHideProperties()
```

AST · строки 525–577

```
527 Если (DataflowContextObject)
529   Вызывает ensure(DataflowContextObject->IsUsingInputCollection())
530   Если (TSharedPtr<const FManagedArrayCollection> ClothCollection = DataflowContextObject->GetSelectedCollection())
532     Объявляет — using namespace UE::Chaos::ClothAsset;
534     Объявляет — FCollectionClothConstFacade Cloth(ClothCollection.ToSharedRef());
535     Вызывает check(Cloth.IsValid())
537     Объявляет — const bool bIsRenderMode = WeightMapNodeToUpdate ? (WeightMapNodeToUpdate->MeshTarget == EChaosClothAssetWeightMapMeshTarget::Render) : true;
541     Объявляет — const int32 NumPatterns = bIsRenderMode ? Cloth.GetNumRenderPatterns() : Cloth.GetNumSimPatterns();
543     Вызывает PatternTriangleOffsetAndNum.SetNum(NumPatterns)
545     Объявляет — TSet<int32> NonEmptyPatternIDs;
547     Цикл — for (int32 PatternIndex = 0; PatternIndex < NumPatterns; ++PatternIndex)
549       Объявляет — TPair<int32, int32>& OffsetAndNum = PatternTriangleOffsetAndNum[PatternIndex];
550       Если (bIsRenderMode)
552         Объявляет — FCollectionClothRenderPatternConstFacade RenderPattern = Cloth.GetRenderPattern(PatternIndex);
553         Записывает в OffsetAndNum.Key значение RenderPattern.GetRenderFacesOffset()
554         Записывает в OffsetAndNum.Value значение RenderPattern.GetNumRenderFaces()
556       Иначе
558         Объявляет — FCollectionClothSimPatternConstFacade SimPattern = Cloth.GetSimPattern(PatternIndex);
559         Записывает в OffsetAndNum.Key значение SimPattern.GetSimFacesOffset()
560         Записывает в OffsetAndNum.Value значение SimPattern.GetNumSimFaces()
563       Если (OffsetAndNum.Value > 0)
565         Вызывает NonEmptyPatternIDs.Add(PatternIndex)
570     Вызывает ShowHideProperties->ShowPatterns.Reset()
571     Перебор — for (const int32 PatternID : NonEmptyPatternIDs)
573       Вызывает ShowHideProperties->ShowPatterns.Add({ PatternID, false })
```

<a id="sym-118333"></a>

## UClothEditorWeightMapPaintTool::NotifyTargetChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 580 · function

```
void UClothEditorWeightMapPaintTool::NotifyTargetChanged()
```

AST · строки 580–649

```
587 Объявляет — TArray<float> SavedWeights;
588 Вызывает GetCurrentWeightMap(SavedWeights)
590 Если (bHaveDynamicMeshToWeightConversion)
592   Объявляет — TArray<float> MappedWeights;
593   Вызывает MappedWeights.Init(0.f, WeightToDynamicMesh.Num())
594   Цикл — for (int32 DynamicMeshIdx = 0; DynamicMeshIdx < SavedWeights.Num(); ++DynamicMeshIdx)
596     Записывает в MappedWeights[DynamicMeshToWeight[DynamicMeshIdx]] значение SavedWeights[DynamicMeshIdx]
599   Записывает в SavedWeights значение MoveTemp(MappedWeights)
607 Вызывает InitializeSculptMeshFromTarget()
609 Вызывает UpdateShowHideProperties()
615 Вызывает checkf(ActiveWeightMap, TEXT("UClothEditorWeightMapPaintTool: no ActiveWeightMap after re-initializing the preview mesh"))
617 Если (bHaveDynamicMeshToWeightConversion)
619   Цикл — for (int32 WeightID = 0; WeightID < SavedWeights.Num(); ++WeightID)
621     Перебор — for (const int32 VertexID : WeightToDynamicMesh[WeightID])
623       Вызывает ActiveWeightMap->SetValue(VertexID, &SavedWeights[WeightID])
627 Иначе
629   Цикл — for (int32 VertexID = 0; VertexID < SavedWeights.Num(); ++VertexID)
631     Вызывает ActiveWeightMap->SetValue(VertexID, &SavedWeights[VertexID])
639 Вызывает checkf(DynamicMeshComponent, TEXT("UClothEditorWeightMapPaintTool: no preview mesh after the tool target changed"))
641 Вызывает UpdateVertexColorOverlay()
642 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
644 Вызывает MeshElementsDisplay->NotifyMeshChanged()
646 Вызывает GetToolManager()->PostInvalidation()
648 Вызывает PostSetupCheck()
```

<a id="sym-118334"></a>

## UClothEditorWeightMapPaintTool::PostSetupCheck

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 652 · function

```
void UClothEditorWeightMapPaintTool::PostSetupCheck() const
```

AST · строки 652–700

```
654 Вызывает check(WeightMapNodeToUpdate)
656 Вызывает check(PreviewMeshActor)
657 Вызывает check(DynamicMeshComponent)
658 Вызывает check(DynamicMeshComponent->GetAttachParent() == PreviewMeshActor->GetRootComponent())
659 Вызывает check(DynamicMeshComponent->GetMesh() == GetSculptMesh())
661 Вызывает check(ActiveWeightMap)
662 Вызывает check(ActiveWeightMap->GetParent() == GetSculptMesh())
664 Вызывает check(Octree.Mesh == GetSculptMesh())
666 Вызывает check(MeshSpatial)
667 Вызывает check(MeshSpatial->GetMesh() == GetSculptMesh())
669 Вызывает check(TriNormals.Num() == GetSculptMesh()->MaxTriangleID())
670 Вызывает check(UVSeamEdges.Num() == GetSculptMesh()->MaxEdgeID())
671 Вызывает check(NormalSeamEdges.Num() == GetSculptMesh()->MaxEdgeID())
673 Вызывает check(PolygonSelectionMechanic)
674 Вызывает check(PolyLassoMechanic)
675 Вызывает check(GradientSelectionTopology)
676 Вызывает check(GradientSelectionTopology->GetMesh() == GetSculptMesh())
678 Вызывает check(BrushProperties)
679 Вызывает check(ToolPropertyObjects.Contains(BrushProperties))
680 Вызывает check(GizmoProperties)
681 Вызывает check(ToolPropertyObjects.Contains(GizmoProperties))
682 Вызывает check(ViewProperties)
683 Вызывает check(ToolPropertyObjects.Contains(ViewProperties))
684 Вызывает check(UpdateWeightMapProperties)
685 Вызывает check(ToolPropertyObjects.Contains(UpdateWeightMapProperties))
686 Вызывает check(FilterProperties)
687 Вызывает check(ToolPropertyObjects.Contains(FilterProperties))
688 Вызывает check(PaintBrushOpProperties)
689 Вызывает check(ToolPropertyObjects.Contains(PaintBrushOpProperties))
690 Вызывает check(SmoothBrushOpProperties)
691 Вызывает check(ToolPropertyObjects.Contains(SmoothBrushOpProperties))
692 Вызывает check(EraseBrushOpProperties)
693 Вызывает check(ToolPropertyObjects.Contains(EraseBrushOpProperties))
694 Вызывает check(ActionsProps)
695 Вызывает check(ToolPropertyObjects.Contains(ActionsProps))
696 Вызывает check(ShowHideProperties)
697 Вызывает check(ToolPropertyObjects.Contains(ShowHideProperties))
699 Вызывает check(MeshElementsDisplay)
```

<a id="sym-118335"></a>

## UClothEditorWeightMapPaintTool::InitializeBrushSizeRange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 702 · function

```
void UClothEditorWeightMapPaintTool::InitializeBrushSizeRange(const UE::Geometry::FAxisAlignedBox3d & TargetBounds)
```

AST · строки 702–714

```
704 Объявляет — const double MaxDimension = FMath::Max(0.1, TargetBounds.MaxDim());
708 Объявляет — constexpr double StepSize = 2.0;
709 Объявляет — const double MaxBrushSize = FMath::Pow(StepSize, FMath::CeilToDouble(FMath::LogX(StepSize, MaxDimension)));
711 Записывает в BrushRelativeSizeRange значение FInterval1d(5e-5 * MaxBrushSize, MaxBrushSize)
712 Вызывает BrushProperties->BrushSize.InitializeWorldSizeRange(TInterval<float>((float)BrushRelativeSizeRange.Min, (float)BrushRelativeSizeRange.Max))
713 Вызывает CalculateBrushRadius()
```

<a id="sym-118336"></a>

## UClothEditorWeightMapPaintTool::NextBrushModeAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 716 · function

```
void UClothEditorWeightMapPaintTool::NextBrushModeAction()
```

AST · строки 716–720

```
718 Объявляет — constexpr uint8 NumCyclableBrushes = 2;
719 Записывает в FilterProperties->PrimaryBrushType значение static_cast<EClothEditorWeightMapPaintBrushType>((static_cast<uint8>(FilterProperties->PrimaryBrushType) + 1) % NumCyclableBrushes)
```

<a id="sym-118337"></a>

## UClothEditorWeightMapPaintTool::PreviousBrushModeAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 722 · function

```
void UClothEditorWeightMapPaintTool::PreviousBrushModeAction()
```

AST · строки 722–728

```
724 Объявляет — constexpr uint8 NumCyclableBrushes = 2;
725 Объявляет — const uint8 CurrentBrushType = static_cast<uint8>(FilterProperties->PrimaryBrushType);
726 Объявляет — const uint8 NewBrushType = CurrentBrushType == 0 ? NumCyclableBrushes - 1 : (CurrentBrushType - 1) % NumCyclableBrushes;
727 Записывает в FilterProperties->PrimaryBrushType значение static_cast<EClothEditorWeightMapPaintBrushType>(NewBrushType)
```

<a id="sym-118338"></a>

## UClothEditorWeightMapPaintTool::IncreaseBrushSpeedAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 730 · function

```
void UClothEditorWeightMapPaintTool::IncreaseBrushSpeedAction()
```

AST · строки 730–735

```
732 Объявляет — const double CurrentValue = FilterProperties->AttributeValue;
733 Записывает в FilterProperties->AttributeValue значение FMath::Clamp(CurrentValue + 0.05, 0.0, 1.0)
734 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118339"></a>

## UClothEditorWeightMapPaintTool::DecreaseBrushSpeedAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 737 · function

```
void UClothEditorWeightMapPaintTool::DecreaseBrushSpeedAction()
```

AST · строки 737–742

```
739 Объявляет — const double CurrentValue = FilterProperties->AttributeValue;
740 Записывает в FilterProperties->AttributeValue значение FMath::Clamp(CurrentValue - 0.05, 0.0, 1.0)
741 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118340"></a>

## UClothEditorWeightMapPaintTool::SetDataflowContextObject

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 744 · function

```
void UClothEditorWeightMapPaintTool::SetDataflowContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

Выполняет присваивание DataflowContextObject из InDataflowContextObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–747

```
746 Записывает в DataflowContextObject значение InDataflowContextObject
```

<a id="sym-118341"></a>

## UClothEditorWeightMapPaintTool::Shutdown

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 749 · function

```
void UClothEditorWeightMapPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

AST · строки 749–777

```
751 Если (DynamicMeshComponent != nullptr)
753   Вызывает DynamicMeshComponent->OnMeshChanged.Remove(OnDynamicMeshComponentChangedHandle)
756 Если (ensure(MeshElementsDisplay->Settings))
758   Вызывает MeshElementsDisplay->Settings->SaveProperties(this, TEXT("ClothEditorWeightMapPaintTool2"))
760 Вызывает MeshElementsDisplay->Disconnect()
762 Вызывает FilterProperties->SaveProperties(this)
764 Если (PolygonSelectionMechanic)
766   Вызывает PolygonSelectionMechanic->Shutdown()
767   Записывает в PolygonSelectionMechanic значение nullptr
770 Вызывает UMeshSculptToolBase::Shutdown(ShutdownType)
772 Если (PreviewMeshActor != nullptr)
774   Вызывает PreviewMeshActor->Destroy()
775   Записывает в PreviewMeshActor значение nullptr
```

<a id="sym-118342"></a>

## UClothEditorWeightMapPaintTool::CommitResult

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 780 · function

```
void UClothEditorWeightMapPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

AST · строки 780–787

```
782 Вызывает GetToolManager()->BeginUndoTransaction(LOCTEXT("WeightPaintToolTransactionName", "Paint Weights"))
784 Вызывает UpdateSelectedNode()
786 Вызывает GetToolManager()->EndUndoTransaction()
```

<a id="sym-118343"></a>

## UClothEditorWeightMapPaintTool::RegisterActions

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 790 · function

```
void UClothEditorWeightMapPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

AST · строки 790–828

```
792 Вызывает UMeshSculptToolBase::RegisterActions(ActionSet)
794 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 500, TEXT("PickWeightValueUnderCursor"), LOCTEXT("PickWeightValueUnderCursor", "Pick Weight Value"), LOCTEXT("PickWeightValueUnderCursorTooltip", "Set the active weight painting value to that currently under the cursor"), EModifierKey::Shift, EKeys::G, [this]() { bPendingPickWeight = true; })
804 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 503, TEXT("WeightMapPaintIncreaseValueSmallStep"), LOCTEXT("WeightMapPaintIncreaseValueSmallStep", "Increase Value"), LOCTEXT("WeightMapPaintIncreaseValueSmallStepTooltip", "Increase Value (small increment)"), EModifierKey::Shift, EKeys::E, [this]() { const double CurrentValue = FilterProperties->AttributeValue; FilterProperties->AttributeValue = FMath::Clamp(CurrentValue + 0.005, 0.0, 1.0); NotifyOfPropertyChangeByTool(FilterProperties); })
816 Вызывает ActionSet.RegisterAction(this, (int32)EStandardToolActions::BaseClientDefinedActionID + 504, TEXT("WeightMapPaintDecreaseValueSmallStep"), LOCTEXT("WeightMapPaintDecreaseValueSmallStep", "Decrease Value"), LOCTEXT("WeightMapPaintDecreaseValueSmallStepTooltip", "Decrease Value (small increment)"), EModifierKey::Shift, EKeys::W, [this]() { const double CurrentValue = FilterProperties->AttributeValue; FilterProperties->AttributeValue = FMath::Clamp(CurrentValue - 0.005, 0.0, 1.0); NotifyOfPropertyChangeByTool(FilterProperties); })
```

<a id="sym-118344"></a>

## UClothEditorWeightMapPaintTool::RegisterActions::__anon24778fb81402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 799 · function

```
UClothEditorWeightMapPaintTool::RegisterActions::__anon24778fb81402()
```

Лямбда AST · строки 799–799

```
799 Захват лямбды — [this]
799 Записывает в bPendingPickWeight значение true
```

<a id="sym-118345"></a>

## UClothEditorWeightMapPaintTool::RegisterActions::__anon24778fb81502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 810 · function

```
UClothEditorWeightMapPaintTool::RegisterActions::__anon24778fb81502()
```

Лямбда AST · строки 810–814

```
809 Захват лямбды — [this]
811 Объявляет — const double CurrentValue = FilterProperties->AttributeValue;
812 Записывает в FilterProperties->AttributeValue значение FMath::Clamp(CurrentValue + 0.005, 0.0, 1.0)
813 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118346"></a>

## UClothEditorWeightMapPaintTool::RegisterActions::__anon24778fb81602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 822 · function

```
UClothEditorWeightMapPaintTool::RegisterActions::__anon24778fb81602()
```

Лямбда AST · строки 822–826

```
821 Захват лямбды — [this]
823 Объявляет — const double CurrentValue = FilterProperties->AttributeValue;
824 Записывает в FilterProperties->AttributeValue значение FMath::Clamp(CurrentValue - 0.005, 0.0, 1.0)
825 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118347"></a>

## UClothEditorWeightMapPaintTool::GetActiveBrushOp

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 831 · function

```
TUniquePtr<FMeshSculptBrushOp> & UClothEditorWeightMapPaintTool::GetActiveBrushOp()
```

Границы Ctags · строки 831–841

```
833 Если (GetInEraseStroke())
835   Возвращает SecondaryBrushOp
837 Иначе
839   Возвращает PrimaryBrushOp
```

<a id="sym-118348"></a>

## UClothEditorWeightMapPaintTool::OnPropertyModified

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 844 · function

```
void UClothEditorWeightMapPaintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

Передаёт управление CalculateBrushRadius без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 844–847

```
846 Вызывает CalculateBrushRadius()
```

<a id="sym-118349"></a>

## UClothEditorWeightMapPaintTool::IncreaseBrushRadiusAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 850 · function

```
void UClothEditorWeightMapPaintTool::IncreaseBrushRadiusAction()
```

AST · строки 850–855

```
852 Вызывает Super::IncreaseBrushRadiusAction()
853 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
854 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118350"></a>

## UClothEditorWeightMapPaintTool::DecreaseBrushRadiusAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 857 · function

```
void UClothEditorWeightMapPaintTool::DecreaseBrushRadiusAction()
```

AST · строки 857–862

```
859 Вызывает Super::DecreaseBrushRadiusAction()
860 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
861 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118351"></a>

## UClothEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 864 · function

```
void UClothEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction()
```

AST · строки 864–869

```
866 Вызывает Super::IncreaseBrushRadiusSmallStepAction()
867 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
868 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118352"></a>

## UClothEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 871 · function

```
void UClothEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction()
```

AST · строки 871–876

```
873 Вызывает Super::DecreaseBrushRadiusSmallStepAction()
874 Записывает в FilterProperties->BrushSize значение BrushProperties->BrushSize.AdaptiveSize
875 Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
```

<a id="sym-118353"></a>

## UClothEditorWeightMapPaintTool::IsInBrushSubMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 879 · function

```
bool UClothEditorWeightMapPaintTool::IsInBrushSubMode() const
```

AST · строки 879–884

```
881 Возвращает FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Brush || FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Fill || FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::HideTriangles
```

<a id="sym-118354"></a>

## UClothEditorWeightMapPaintTool::OnBeginStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 887 · function

```
void UClothEditorWeightMapPaintTool::OnBeginStroke(const FRay & WorldRay)
```

AST · строки 887–932

```
889 Если (!ActiveWeightMap)
891   Завершает вызов без значения
894 Вызывает UpdateBrushPosition(WorldRay)
896 Если (PaintBrushOpProperties)
898   Записывает в PaintBrushOpProperties->AttributeValue значение FilterProperties->AttributeValue
899   Записывает в PaintBrushOpProperties->Strength значение FilterProperties->Strength * FilterProperties->Strength
901 Если (EraseBrushOpProperties)
903   Записывает в EraseBrushOpProperties->AttributeValue значение 0.0
905 Если (SmoothBrushOpProperties)
907   Записывает в SmoothBrushOpProperties->Strength значение FilterProperties->Strength * FilterProperties->Strength
908   Записывает в SmoothBrushOpProperties->Falloff значение FilterProperties->Falloff
912 Записывает в LastStamp.WorldFrame значение GetBrushFrameWorld()
913 Записывает в LastStamp.LocalFrame значение GetBrushFrameLocal()
914 Записывает в LastStamp.Radius значение GetCurrentBrushRadius()
915 Записывает в LastStamp.Falloff значение GetCurrentBrushFalloff()
916 Записывает в LastStamp.Direction значение GetInInvertStroke() ? -1.0 : 1.0
917 Записывает в LastStamp.Depth значение GetCurrentBrushDepth()
918 Записывает в LastStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
919 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
921 Объявляет — FSculptBrushOptions SculptOptions;
922 Записывает в SculptOptions.ConstantReferencePlane значение GetCurrentStrokeReferencePlane()
924 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
925 Вызывает UseBrushOp->ConfigureOptions(SculptOptions)
926 Вызывает UseBrushOp->BeginStroke(GetSculptMesh(), LastStamp, VertexROI)
928 Вызывает AccumulatedTriangleROI.Reset()
931 Вызывает BeginChange()
```

<a id="sym-118355"></a>

## UClothEditorWeightMapPaintTool::OnEndStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 934 · function

```
void UClothEditorWeightMapPaintTool::OnEndStroke()
```

AST · строки 934–956

```
936 Если (!ActiveWeightMap)
938   Завершает вызов без значения
941 Вызывает GetActiveBrushOp()->EndStroke(GetSculptMesh(), LastStamp, VertexROI)
943 Если (PendingHiddenTriangles.Num() > 0)
945   Вызывает HiddenTriangles.Append(PendingHiddenTriangles)
946   Вызывает PendingHiddenTriangles.Reset()
947   Вызывает MeshElementsDisplay->NotifyMeshChanged()
948   Вызывает DynamicMeshComponent->FastNotifySecondaryTrianglesChanged()
951 Вызывает UpdateVertexColorOverlay(&TriangleROI)
952 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
955 Вызывает EndChange()
```

<a id="sym-118356"></a>

## UClothEditorWeightMapPaintTool::OnCancelStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 958 · function

```
void UClothEditorWeightMapPaintTool::OnCancelStroke()
```

AST · строки 958–962

```
960 Вызывает GetActiveBrushOp()->CancelStroke()
961 Вызывает ActiveChangeBuilder.Reset()
```

<a id="sym-118357"></a>

## UClothEditorWeightMapPaintTool::UpdateROI

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 966 · function

```
void UClothEditorWeightMapPaintTool::UpdateROI(const FSculptBrushStamp & BrushStamp)
```

AST · строки 966–1102

```
968 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintTool_UpdateROI)
970 Объявляет — const FVector3d& BrushPos = BrushStamp.LocalFrame.Origin;
971 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
972 Объявляет — float RadiusSqr = GetCurrentBrushRadius() * GetCurrentBrushRadius();
973 Объявляет — FAxisAlignedBox3d BrushBox( BrushPos - GetCurrentBrushRadius() * FVector3d::One(), BrushPos + GetCurrentBrushRadius() * FVector3d::One());
977 Вызывает TriangleROI.Reset()
979 Объявляет — int32 CenterTID = GetBrushTriangleID();
980 Если (Mesh->IsTriangle(CenterTID))
982   Вызывает TriangleROI.Add(CenterTID)
985 Объявляет — FVector3d CenterNormal = Mesh->IsTriangle(CenterTID) ? TriNormals[CenterTID] : FVector3d::One();
987 Объявляет — bool bUseAngleThreshold = FilterProperties->AngleThreshold < 180.0f;
988 Объявляет — double DotAngleThreshold = FMathd::Cos(FilterProperties->AngleThreshold * FMathd::DegToRad);
989 Объявляет — bool bStopAtUVSeams = FilterProperties->bUVSeams;
990 Объявляет — bool bStopAtNormalSeams = FilterProperties->bNormalSeams;
992 Объявляет — auto CheckEdgeCriteria = [&](int32 t1, int32 t2) -> bool { if (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold) { int32 eid = Mesh->FindEdgeFromTriPair(t1, t2); if (bStopAtUVSeams == false || UVSeamEdges[eid] == false) { if (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false) { return true; } } } return false; };
1008 Объявляет — bool bFill = (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Fill);
1010 Если (Mesh->IsTriangle(CenterTID))
1012   Объявляет — TArray<int32> StartROI;
1013   Вызывает StartROI.Add(CenterTID)
1014   Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { if ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr) { return CheckEdgeCriteria(t1, t2); } return false; })
1025 Если (bFill)
1027   Объявляет — TArray<int32> StartROI;
1028   Перебор — for (int32 tid : TriangleROI)
1030     Вызывает StartROI.Add(tid)
1032   Вызывает FMeshConnectedComponents::GrowToConnectedTriangles(Mesh, StartROI, TriangleROI, &TempROIBuffer, [&](int t1, int t2) { return CheckEdgeCriteria(t1, t2); })
1040 Вызывает VertexSetBuffer.Reset()
1041 Перебор — for (int32 tid : TriangleROI)
1043   Объявляет — FIndex3i Tri = Mesh->GetTriangle(tid);
1044   Вызывает VertexSetBuffer.Add(Tri.A)
1044   Вызывает VertexSetBuffer.Add(Tri.B)
1044   Вызывает VertexSetBuffer.Add(Tri.C)
1048 Если (FilterProperties->VisibilityFilter != EClothEditorWeightMapPaintVisibilityType::None)
1050   Объявляет — TArray<int32> ResultBuffer;
1051   Вызывает ApplyVisibilityFilter(VertexSetBuffer, TempROIBuffer, ResultBuffer)
1054 Если (bHaveDynamicMeshToWeightConversion)
1058   Перебор — for (const int VertexID : VertexSetBuffer)
1060     Перебор — for (const int OtherVertexID : WeightToDynamicMesh[DynamicMeshToWeight[VertexID]])
1062       Если (OtherVertexID != VertexID)
1064         Вызывает Mesh->EnumerateVertexTriangles(OtherVertexID, [this](int32 AdjacentTri) { TriangleROI.Add(AdjacentTri); })
1074 Объявляет — const bool bExpandVertexROI = (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Brush && FilterProperties->PrimaryBrushType == EClothEditorWeightMapPaintBrushType::Smooth);
1075 Если (bExpandVertexROI)
1077   Объявляет — TSet<int32> NewVertexSetBuffer = VertexSetBuffer;
1078   Перебор — for (const int32 Vert : VertexSetBuffer)
1080     Перебор — for (const int32 NeighborVert : Mesh->VtxVerticesItr(Vert))
1082       Вызывает NewVertexSetBuffer.Add(NeighborVert)
1085   Записывает в VertexSetBuffer значение MoveTemp(NewVertexSetBuffer)
1089 Вызывает VertexROI.SetNum(0, EAllowShrinking::No)
1091 Вызывает BufferUtil::AppendElements(VertexROI, VertexSetBuffer)
1094 Вызывает ROITriangleBuffer.Reserve(TriangleROI.Num())
1095 Вызывает ROITriangleBuffer.SetNum(0, EAllowShrinking::No)
1096 Перебор — for (int32 tid : TriangleROI)
1098   Вызывает ROITriangleBuffer.Add(tid)
1100 Вызывает ROIWeightValueBuffer.SetNum(VertexROI.Num(), EAllowShrinking::No)
1101 Вызывает SyncWeightBufferWithMesh(Mesh)
```

<a id="sym-118358"></a>

## UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 993 · function

```
bool UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81702(int32 t1, int32 t2)
```

Лямбда AST · строки 993–1006

```
992 Захват лямбды — [&]
994 Если (bUseAngleThreshold == false || CenterNormal.Dot(TriNormals[t2]) > DotAngleThreshold)
996   Объявляет — int32 eid = Mesh->FindEdgeFromTriPair(t1, t2);
997   Если (bStopAtUVSeams == false || UVSeamEdges[eid] == false)
999     Если (bStopAtNormalSeams == false || NormalSeamEdges[eid] == false)
1001       Возвращает true
1005 Возвращает false
```

<a id="sym-118359"></a>

## UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1016 · function

```
UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81802(int t1, int t2)
```

Лямбда AST · строки 1016–1022

```
1015 Захват лямбды — [&]
1017 Если ((Mesh->GetTriCentroid(t2) - BrushPos).SquaredLength() < RadiusSqr)
1019   Возвращает CheckEdgeCriteria(t1, t2)
1021 Возвращает false
```

<a id="sym-118360"></a>

## UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1034 · function

```
UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81902(int t1, int t2)
```

Лямбда AST · строки 1034–1036

```
1033 Захват лямбды — [&]
1035 Возвращает CheckEdgeCriteria(t1, t2)
```

<a id="sym-118361"></a>

## UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1065 · function

```
UClothEditorWeightMapPaintTool::UpdateROI::__anon24778fb81a02(int32 AdjacentTri)
```

Лямбда AST · строки 1065–1067

```
1064 Захват лямбды — [this]
1066 Вызывает TriangleROI.Add(AdjacentTri)
```

<a id="sym-118362"></a>

## UClothEditorWeightMapPaintTool::UpdateStampPosition

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1104 · function

```
bool UClothEditorWeightMapPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

AST · строки 1104–1145

```
1106 Вызывает CalculateBrushRadius()
1108 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1110 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1111 Выбор ветви — switch (TargetType)
1113   Ветка ESculptBrushOpTargetType::SculptMesh
1114   Ветка ESculptBrushOpTargetType::TargetMesh
1115     Вызывает UpdateBrushPositionOnSculptMesh(WorldRay, true)
1116     Выходит из ближайшего цикла или switch — break;
1117   Ветка ESculptBrushOpTargetType::ActivePlane
1118     Вызывает check(false)
1119     Вызывает UpdateBrushPositionOnActivePlane(WorldRay)
1120     Выходит из ближайшего цикла или switch — break;
1123 Если (UseBrushOp->GetAlignStampToView())
1125   Вызывает AlignBrushToView()
1128 Записывает в CurrentStamp значение LastStamp
1129 Записывает в CurrentStamp.DeltaTime значение FMathd::Min((FDateTime::Now() - LastStamp.TimeStamp).GetTotalSeconds(), 1.0)
1130 Записывает в CurrentStamp.WorldFrame значение GetBrushFrameWorld()
1131 Записывает в CurrentStamp.LocalFrame значение GetBrushFrameLocal()
1132 Записывает в CurrentStamp.Power значение GetActivePressure() * GetCurrentBrushStrength()
1134 Записывает в CurrentStamp.PrevLocalFrame значение LastStamp.LocalFrame
1135 Записывает в CurrentStamp.PrevWorldFrame значение LastStamp.WorldFrame
1137 Объявляет — FVector3d MoveDelta = CurrentStamp.LocalFrame.Origin - CurrentStamp.PrevLocalFrame.Origin;
1139 Если (UseBrushOp->IgnoreZeroMovements() && MoveDelta.SquaredLength() < 0.1 * CurrentBrushRadius)
1141   Возвращает false
1144 Возвращает true
```

<a id="sym-118363"></a>

## UClothEditorWeightMapPaintTool::ApplyStamp

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1148 · function

```
bool UClothEditorWeightMapPaintTool::ApplyStamp()
```

AST · строки 1148–1194

```
1150 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintToolApplyStamp)
1152 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1155 Объявляет — FMeshVertexWeightMapEditBrushOp* WeightBrushOp = (FMeshVertexWeightMapEditBrushOp*)UseBrushOp.Get();
1157 Если (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Brush)
1159   Записывает в WeightBrushOp->bApplyRadiusLimit значение true
1161 Иначе
1163   Записывает в WeightBrushOp->bApplyRadiusLimit значение false
1166 Объявляет — bool bUpdated = false;
1167 Если (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Brush || FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Fill)
1169   Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1170   Вызывает WeightBrushOp->ApplyStampByVertices(Mesh, CurrentStamp, VertexROI, ROIWeightValueBuffer)
1171   Записывает в bUpdated значение SyncMeshWithWeightBuffer(Mesh)
1173 Иначе
1175   Объявляет — bool bAnyModified = false;
1176   Перебор — for (int32 TID : TriangleROI)
1178     Объявляет — bool bModified = false;
1179     Вызывает PendingHiddenTriangles.Add(TID, &bModified)
1180     Записывает в bAnyModified значение bAnyModified || bModified
1183   Если (bAnyModified)
1185     Вызывает DynamicMeshComponent->FastNotifySecondaryTrianglesChanged()
1190 Записывает в LastStamp значение CurrentStamp
1191 Записывает в LastStamp.TimeStamp значение FDateTime::Now()
1193 Возвращает bUpdated
```

<a id="sym-118364"></a>

## UClothEditorWeightMapPaintTool::SyncMeshWithWeightBuffer

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1199 · function

```
bool UClothEditorWeightMapPaintTool::SyncMeshWithWeightBuffer(FDynamicMesh3 * Mesh)
```

AST · строки 1199–1243

```
1201 Объявляет — int NumModified = 0;
1202 Объявляет — const int32 NumT = VertexROI.Num();
1203 Если (ActiveWeightMap)
1206   Цикл — for (int32 k = 0; k < NumT; ++k)
1208     Объявляет — int VertIdx = VertexROI[k];
1209     Объявляет — double CurWeight = GetCurrentWeightValue(VertIdx);
1211     Если (ROIWeightValueBuffer[k] != CurWeight)
1213       Объявляет — const float NewValue = ROIWeightValueBuffer[k];
1215       Если (bHaveDynamicMeshToWeightConversion)
1217         Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertIdx]])
1219           Объявляет — float PrevValue;
1220           Вызывает ActiveWeightMap->GetValue(Idx, &PrevValue)
1222           Вызывает ensure(DynamicMeshToWeight[VertIdx] == MeshIndexToNodeIndex(Idx))
1223           Вызывает ActiveChangeBuilder->UpdateValue(DynamicMeshToWeight[VertIdx], PrevValue, NewValue)
1225           Вызывает ActiveWeightMap->SetValue(Idx, &NewValue)
1228       Иначе
1230         Объявляет — float PrevValue;
1231         Вызывает ActiveWeightMap->GetValue(VertIdx, &PrevValue)
1233         Вызывает ensure(VertIdx == MeshIndexToNodeIndex(VertIdx))
1234         Вызывает ActiveChangeBuilder->UpdateValue(VertIdx, PrevValue, NewValue)
1236         Вызывает ActiveWeightMap->SetValue(VertIdx, &NewValue)
1238       Операция — NumModified++
1242 Возвращает (NumModified > 0)
```

<a id="sym-118365"></a>

## UClothEditorWeightMapPaintTool::SyncWeightBufferWithMesh

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1245 · function

```
bool UClothEditorWeightMapPaintTool::SyncWeightBufferWithMesh(const FDynamicMesh3 * Mesh)
```

AST · строки 1245–1264

```
1247 Объявляет — int NumModified = 0;
1248 Объявляет — const int32 NumT = VertexROI.Num();
1249 Если (ActiveWeightMap)
1252   Цикл — for (int32 k = 0; k < NumT; ++k)
1254     Объявляет — int VertIdx = VertexROI[k];
1255     Объявляет — double CurWeight = GetCurrentWeightValue(VertIdx);
1256     Если (ROIWeightValueBuffer[k] != CurWeight)
1258       Записывает в ROIWeightValueBuffer[k] значение CurWeight
1259       Операция — NumModified++
1263 Возвращает (NumModified > 0)
```

<a id="sym-118366"></a>

## FindPolylineSelfIntersection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1267 · function

```
bool FindPolylineSelfIntersection(const TArray<UE::Math::TVector2<RealType>> & Polyline,UE::Math::TVector2<RealType> & IntersectionPointOut,FIndex2i & IntersectionIndexOut,bool bParallel=true)
```

AST · строки 1267–1297

```
1273 Объявляет — int32 N = Polyline.Num();
1274 Объявляет — std::atomic<bool> bSelfIntersects(false);
1275 Вызывает ParallelFor(N - 1, [&](int32 i) { TSegment2<RealType> SegA(Polyline[i], Polyline[i + 1]); for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j) { TSegment2<RealType> SegB(Polyline[j], Polyline[j + 1]); if (SegA.Intersects(SegB) && bSelfIntersects == false) { bool ExpectedValue = false; if (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true)) { TIntrSegment2Segment2<RealType> Intersection(SegA, SegB); Intersection.Find(); IntersectionPointOut = Intersection.Point0; IntersectionIndexOut = FIndex2i(i, j); return; } } } }, (bParallel) ? EParallelForFlags::None : EParallelForFlags::ForceSingleThread )
1296 Возвращает bSelfIntersects
```

<a id="sym-118367"></a>

## FindPolylineSelfIntersection::__anon24778fb81b02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1276 · function

```
FindPolylineSelfIntersection::__anon24778fb81b02(int32 i)
```

Лямбда AST · строки 1276–1294

```
1275 Захват лямбды — [&]
1277 Объявляет — TSegment2<RealType> SegA(Polyline[i], Polyline[i + 1]);
1278 Цикл — for (int32 j = i + 2; j < N - 1 && bSelfIntersects == false; ++j)
1280   Объявляет — TSegment2<RealType> SegB(Polyline[j], Polyline[j + 1]);
1281   Если (SegA.Intersects(SegB) && bSelfIntersects == false)
1283     Объявляет — bool ExpectedValue = false;
1284     Если (std::atomic_compare_exchange_strong(&bSelfIntersects, &ExpectedValue, true))
1286       Объявляет — TIntrSegment2Segment2<RealType> Intersection(SegA, SegB);
1287       Вызывает Intersection.Find()
1288       Записывает в IntersectionPointOut значение Intersection.Point0
1289       Записывает в IntersectionIndexOut значение FIndex2i(i, j)
1290       Завершает вызов без значения
```

<a id="sym-118368"></a>

## FindPolylineSegmentIntersection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1302 · function

```
bool FindPolylineSegmentIntersection(const TArray<UE::Math::TVector2<RealType>> & Polyline,const TSegment2<RealType> & Segment,UE::Math::TVector2<RealType> & IntersectionPointOut,int & IntersectionIndexOut)
```

AST · строки 1302–1323

```
1309 Объявляет — int32 N = Polyline.Num();
1310 Цикл — for (int32 i = 0; i < N-1; ++i)
1312   Объявляет — TSegment2<RealType> PolySeg(Polyline[i], Polyline[i + 1]);
1313   Если (Segment.Intersects(PolySeg))
1315     Объявляет — TIntrSegment2Segment2<RealType> Intersection(Segment, PolySeg);
1316     Вызывает Intersection.Find()
1317     Записывает в IntersectionPointOut значение Intersection.Point0
1318     Записывает в IntersectionIndexOut значение i
1319     Возвращает true
1322 Возвращает false
```

<a id="sym-118369"></a>

## ApproxSelfClipPolyline

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1327 · function

```
bool ApproxSelfClipPolyline(TArray<FVector2f> & Polyline)
```

AST · строки 1327–1392

```
1329 Объявляет — int32 N = Polyline.Num();
1332 Если (Distance(Polyline[0], Polyline[N-1]) < 0.0001f)
1334   Возвращает true
1337 Объявляет — FVector2f IntersectPoint;
1338 Объявляет — FIndex2i IntersectionIndex(-1, -1);
1339 Объявляет — bool bSelfIntersects = FindPolylineSelfIntersection(Polyline, IntersectPoint, IntersectionIndex);
1340 Если (bSelfIntersects)
1342   Объявляет — TArray<FVector2f> NewPolyline;
1343   Вызывает NewPolyline.Add(IntersectPoint)
1344   Цикл — for (int32 i = IntersectionIndex.A; i <= IntersectionIndex.B; ++i)
1346     Вызывает NewPolyline.Add(Polyline[i])
1348   Вызывает NewPolyline.Add(IntersectPoint)
1349   Записывает в Polyline значение MoveTemp(NewPolyline)
1350   Возвращает true
1354 Объявляет — FVector2f StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
1355 Объявляет — FLine2f StartLine(Polyline[0], StartDirOut);
1356 Объявляет — FVector2f EndDirOut = UE::Geometry::Normalized(Polyline[N - 1] - Polyline[N - 2]);
1357 Объявляет — FLine2f EndLine(Polyline[N - 1], EndDirOut);
1358 Объявляет — FIntrLine2Line2f LineIntr(StartLine, EndLine);
1359 Объявляет — bool bIntersects = false;
1360 Если (LineIntr.Find())
1362   Записывает в bIntersects значение LineIntr.IsSimpleIntersection() && (LineIntr.Segment1Parameter > 0) && (LineIntr.Segment2Parameter > 0)
1363   Если (bIntersects)
1365     Вызывает Polyline.Add(StartLine.PointAt(LineIntr.Segment1Parameter))
1366     Вызывает Polyline.Add(StartLine.Origin)
1367     Возвращает true
1372 Объявляет — FAxisAlignedBox2f Bounds;
1373 Перебор — for (const FVector2f& P : Polyline)
1375   Вызывает Bounds.Contain(P)
1377 Объявляет — float Size = Bounds.DiagonalLength();
1379 Объявляет — FVector2f StartPos = Polyline[0] + 0.001f * StartDirOut;
1380 Если (FindPolylineSegmentIntersection(Polyline, FSegment2f(StartPos, StartPos + 2*Size*StartDirOut), IntersectPoint, IntersectionIndex.A))
1382   Возвращает true
1385 Объявляет — FVector2f EndPos = Polyline[N-1] + 0.001f * EndDirOut;
1386 Если (FindPolylineSegmentIntersection(Polyline, FSegment2f(EndPos, EndPos + 2*Size*EndDirOut), IntersectPoint, IntersectionIndex.A))
1388   Возвращает true
1391 Возвращает false
```

<a id="sym-118370"></a>

## UClothEditorWeightMapPaintTool::OnPolyLassoFinished

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1396 · function

```
void UClothEditorWeightMapPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

AST · строки 1396–1471

```
1399 Объявляет — TArray<FVector2f> Polyline;
1400 Перебор — for (FVector2D Pos : Lasso.Polyline)
1402   Вызывает Polyline.Add((FVector2f)Pos)
1404 Объявляет — int32 N = Polyline.Num();
1405 Если (N < 2)
1407   Завершает вызов без значения
1413 Если (ApproxSelfClipPolyline(Polyline) == false)
1415   Объявляет — FVector2f StartDirOut = UE::Geometry::Normalized(Polyline[0] - Polyline[1]);
1416   Объявляет — FLine2f StartLine(Polyline[0], StartDirOut);
1417   Объявляет — FVector2f EndDirOut = UE::Geometry::Normalized(Polyline[N-1] - Polyline[N-2]);
1418   Объявляет — FLine2f EndLine(Polyline[N-1], EndDirOut);
1423   Объявляет — FPolygon2f Polygon(Polyline);
1424   Объявляет — float PerpSign = Polygon.IsClockwise() ? -1.0 : 1.0;
1426   Вызывает Polyline.Insert(StartLine.PointAt(10000.0f), 0)
1427   Вызывает Polyline.Insert(Polyline[0] + 1000 * PerpSign * UE::Geometry::PerpCW(StartDirOut), 0)
1429   Вызывает Polyline.Add(EndLine.PointAt(10000.0f))
1430   Вызывает Polyline.Add(Polyline.Last() + 1000 * PerpSign * UE::Geometry::PerpCW(EndDirOut))
1431   Объявляет — FVector2f StartPos = Polyline[0];
1432   Вызывает Polyline.Add(StartPos)
1435 Записывает в N значение Polyline.Num()
1438 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1439 Вызывает TempROIBuffer.SetNum(Mesh->MaxVertexID())
1440 Вызывает ParallelFor(Mesh->MaxVertexID(), [&](int32 vid) { if (Mesh->IsVertex(vid)) { FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(vid)); FVector2f PlanePos = (FVector2f)Lasso.GetProjectedPoint((FVector)WorldPos); double WindingSum = 0; FVector2f a = Polyline[0] - PlanePos, b = FVector2f::Zero(); for (int32 i = 1; i < N; ++i) { b = Polyline[i] - PlanePos; WindingSum += (double)FMathf::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y); a = b; } WindingSum /= FMathd::TwoPi; bool bInside = FMathd::Abs(WindingSum) > 0.3; TempROIBuffer[vid] = bInside ? 1 : 0; } else { TempROIBuffer[vid] = -1; } })
1466 Объявляет — FMeshVertexSelection VertexSelection(Mesh);
1467 Вызывает VertexSelection.SelectByVertexID([&](int32 vid) { return TempROIBuffer[vid] == 1; })
1469 Объявляет — double SetWeightValue = GetInEraseStroke() ? 0.0 : FilterProperties->AttributeValue;
1470 Вызывает SetVerticesToWeightMap(VertexSelection.AsSet(), SetWeightValue, GetInEraseStroke())
```

<a id="sym-118371"></a>

## UClothEditorWeightMapPaintTool::OnPolyLassoFinished::__anon24778fb81c02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1441 · function

```
UClothEditorWeightMapPaintTool::OnPolyLassoFinished::__anon24778fb81c02(int32 vid)
```

Лямбда AST · строки 1441–1463

```
1440 Захват лямбды — [&]
1442 Если (Mesh->IsVertex(vid))
1444   Объявляет — FVector3d WorldPos = CurTargetTransform.TransformPosition(Mesh->GetVertex(vid));
1445   Объявляет — FVector2f PlanePos = (FVector2f)Lasso.GetProjectedPoint((FVector)WorldPos);
1447   Объявляет — double WindingSum = 0;
1448   Объявляет — FVector2f a = Polyline[0] - PlanePos, b = FVector2f::Zero();
1449   Цикл — for (int32 i = 1; i < N; ++i)
1451     Записывает в b значение Polyline[i] - PlanePos
1452     Обновляет WindingSum операцией += с (double)FMathf::Atan2(a.X*b.Y - a.Y*b.X, a.X*b.X + a.Y*b.Y)
1453     Записывает в a значение b
1455   Обновляет WindingSum операцией /= с FMathd::TwoPi
1456   Объявляет — bool bInside = FMathd::Abs(WindingSum) > 0.3;
1457   Записывает в TempROIBuffer[vid] значение bInside ? 1 : 0
1459 Иначе
1461   Записывает в TempROIBuffer[vid] значение -1
```

<a id="sym-118372"></a>

## UClothEditorWeightMapPaintTool::OnPolyLassoFinished::__anon24778fb81d02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1467 · function

```
UClothEditorWeightMapPaintTool::OnPolyLassoFinished::__anon24778fb81d02(int32 vid)
```

Лямбда AST · строки 1467–1467

```
1467 Захват лямбды — [&]
1467 Возвращает TempROIBuffer[vid] == 1
```

<a id="sym-118373"></a>

## UClothEditorWeightMapPaintTool::ComputeGradient

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1474 · function

```
void UClothEditorWeightMapPaintTool::ComputeGradient()
```

AST · строки 1474–1553

```
1476 Если (!ensure(ActiveWeightMap))
1478   Вызывает UE_LOGF(LogTemp, Warning, "No active weight map")
1479   Завершает вызов без значения
1482 Вызывает BeginChange()
1484 Объявляет — const FDynamicMesh3* const Mesh = DynamicMeshComponent->GetMesh();
1485 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1486 Перебор — for (int32 vid : Mesh->VertexIndicesItr())
1488   Вызывает TempROIBuffer.Add(vid)
1491 Перебор — for (const int32 VertexIndex : TempROIBuffer)
1493   Объявляет — const FVector3d Vert = Mesh->GetVertex(VertexIndex);
1499   Объявляет — float DistanceToLowSq = MAX_flt;
1500   Перебор — for (const int32& LowIndex : LowValueGradientVertexSelection.SelectedCornerIDs)
1502     Объявляет — const FVector3d LowPoint = Mesh->GetVertex(LowIndex);
1503     Объявляет — const float DistanceSq = (LowPoint - Vert).SizeSquared();
1504     Если (DistanceSq < DistanceToLowSq)
1506       Записывает в DistanceToLowSq значение DistanceSq
1510   Объявляет — float DistanceToHighSq = MAX_flt;
1511   Перебор — for (const int32& HighIndex : HighValueGradientVertexSelection.SelectedCornerIDs)
1513     Объявляет — const FVector3d HighPoint = Mesh->GetVertex(HighIndex);
1514     Объявляет — const float DistanceSq = (HighPoint - Vert).SizeSquared();
1515     Если (DistanceSq < DistanceToHighSq)
1517       Записывает в DistanceToHighSq значение DistanceSq
1521   Объявляет — const float NewValue = FMath::LerpStable(FilterProperties->GradientLowValue, FilterProperties->GradientHighValue, DistanceToLowSq / (DistanceToLowSq + DistanceToHighSq));
1522   Если (bHaveDynamicMeshToWeightConversion)
1524     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[VertexIndex]])
1526       Объявляет — float PreviousValue;
1527       Вызывает ActiveWeightMap->GetValue(Idx, &PreviousValue)
1529       Вызывает ensure(MeshIndexToNodeIndex(Idx) == DynamicMeshToWeight[VertexIndex])
1530       Вызывает ActiveChangeBuilder->UpdateValue(DynamicMeshToWeight[VertexIndex], PreviousValue, NewValue)
1532       Вызывает ActiveWeightMap->SetValue(Idx, &NewValue)
1535   Иначе
1537     Объявляет — float PreviousValue;
1538     Вызывает ActiveWeightMap->GetValue(VertexIndex, &PreviousValue)
1540     Вызывает ensure(MeshIndexToNodeIndex(VertexIndex) == VertexIndex)
1541     Вызывает ActiveChangeBuilder->UpdateValue(VertexIndex, PreviousValue, NewValue)
1543     Вызывает ActiveWeightMap->SetValue(VertexIndex, &NewValue)
1548 Вызывает UpdateVertexColorOverlay()
1549 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1550 Вызывает GetToolManager()->PostInvalidation()
1551 Вызывает EndChange()
```

<a id="sym-118374"></a>

## UClothEditorWeightMapPaintTool::OnSelectionModified

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1556 · function

```
void UClothEditorWeightMapPaintTool::OnSelectionModified()
```

AST · строки 1556–1583

```
1558 Объявляет — const bool bToolTypeIsGradient = (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Gradient);
1559 Если (bToolTypeIsGradient && PolygonSelectionMechanic)
1561   Объявляет — const FGroupTopologySelection NewSelection = PolygonSelectionMechanic->GetActiveSelection();
1563   Объявляет — const bool bSelectingLowValueGradientVertices = !GetCtrlToggle();
1564   Если (bSelectingLowValueGradientVertices)
1566     Вызывает HighValueGradientVertexSelection.Remove(NewSelection)
1567     Записывает в LowValueGradientVertexSelection значение NewSelection
1569   Иначе
1571     Вызывает LowValueGradientVertexSelection.Remove(NewSelection)
1572     Записывает в HighValueGradientVertexSelection значение NewSelection
1575   Если (LowValueGradientVertexSelection.SelectedCornerIDs.Num() > 0 && HighValueGradientVertexSelection.SelectedCornerIDs.Num() > 0)
1577     Вызывает ComputeGradient()
1580   Объявляет — constexpr bool bBroadcast = false;
1581   Вызывает PolygonSelectionMechanic->SetSelection(FGroupTopologySelection(), bBroadcast)
```

<a id="sym-118375"></a>

## UClothEditorWeightMapPaintTool::SetVerticesToWeightMap

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1586 · function

```
void UClothEditorWeightMapPaintTool::SetVerticesToWeightMap(const TSet<int32> & Vertices,double WeightValue,bool bIsErase)
```

AST · строки 1586–1642

```
1588 Вызывает BeginChange()
1590 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
1591 Перебор — for (int32 vid : Vertices)
1593   Вызывает TempROIBuffer.Add(vid)
1596 Если (HaveVisibilityFilter())
1598   Объявляет — TArray<int32> VisibleVertices;
1599   Вызывает VisibleVertices.Reserve(TempROIBuffer.Num())
1600   Вызывает ApplyVisibilityFilter(TempROIBuffer, VisibleVertices)
1601   Записывает в TempROIBuffer значение MoveTemp(VisibleVertices)
1604 Если (bHaveDynamicMeshToWeightConversion)
1606   Перебор — for (int32 vid : TempROIBuffer)
1608     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[vid]])
1610       Объявляет — float PreviousValue;
1611       Вызывает ActiveWeightMap->GetValue(Idx, &PreviousValue)
1613       Вызывает ensure(MeshIndexToNodeIndex(Idx) == DynamicMeshToWeight[vid])
1614       Вызывает ActiveChangeBuilder->UpdateValue(DynamicMeshToWeight[vid], PreviousValue, WeightValue)
1616       Вызывает ActiveWeightMap->SetValue(Idx, &WeightValue)
1620 Иначе
1622   Перебор — for (int32 vid : TempROIBuffer)
1624     Объявляет — float PreviousValue;
1625     Вызывает ActiveWeightMap->GetValue(vid, &PreviousValue)
1627     Вызывает ensure(MeshIndexToNodeIndex(vid) == vid)
1628     Вызывает ActiveChangeBuilder->UpdateValue(vid, PreviousValue, WeightValue)
1630     Вызывает ActiveWeightMap->SetValue(vid, &WeightValue)
1635 Вызывает UpdateVertexColorOverlay()
1636 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
1637 Вызывает GetToolManager()->PostInvalidation()
1640 Вызывает EndChange()
```

<a id="sym-118376"></a>

## UClothEditorWeightMapPaintTool::HaveVisibilityFilter

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1646 · function

```
bool UClothEditorWeightMapPaintTool::HaveVisibilityFilter() const
```

Результат определяет оператор != для левого операнда FilterProperties->VisibilityFilter и правого операнда EClothEditorWeightMapPaintVisibilityType::None.

AST · строки 1646–1649

```
1648 Возвращает FilterProperties->VisibilityFilter != EClothEditorWeightMapPaintVisibilityType::None
```

<a id="sym-118377"></a>

## UClothEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1652 · function

```
void UClothEditorWeightMapPaintTool::ApplyVisibilityFilter(TSet<int32> & Vertices,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

AST · строки 1652–1669

```
1654 Вызывает ROIBuffer.SetNum(0, EAllowShrinking::No)
1655 Вызывает ROIBuffer.Reserve(Vertices.Num())
1656 Перебор — for (int32 vid : Vertices)
1658   Вызывает ROIBuffer.Add(vid)
1661 Вызывает OutputBuffer.Reset()
1662 Вызывает ApplyVisibilityFilter(TempROIBuffer, OutputBuffer)
1664 Вызывает Vertices.Reset()
1665 Перебор — for (int32 vid : OutputBuffer)
1667   Вызывает Vertices.Add(vid)
```

<a id="sym-118378"></a>

## UClothEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1671 · function

```
void UClothEditorWeightMapPaintTool::ApplyVisibilityFilter(const TArray<int32> & Vertices,TArray<int32> & VisibleVertices)
```

AST · строки 1671–1723

```
1673 Если (!HaveVisibilityFilter())
1675   Записывает в VisibleVertices значение Vertices
1676   Завершает вызов без значения
1679 Объявляет — FViewCameraState StateOut;
1680 Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1681 Объявляет — FTransform3d LocalToWorld = UE::ToolTarget::GetLocalToWorldTransform(Target);
1682 Объявляет — FVector3d LocalEyePosition(LocalToWorld.InverseTransformPosition(StateOut.Position));
1684 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
1686 Объявляет — int32 NumVertices = Vertices.Num();
1688 Вызывает VisibilityFilterBuffer.SetNum(NumVertices, EAllowShrinking::No)
1689 Вызывает ParallelFor(NumVertices, [&](int32 idx) { VisibilityFilterBuffer[idx] = true; UE::Geometry::FVertexInfo VertexInfo; Mesh->GetVertex(Vertices[idx], VertexInfo, true, false, false); FVector3d Centroid = VertexInfo.Position; FVector3d FaceNormal = (FVector3d)VertexInfo.Normal; if (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0) { VisibilityFilterBuffer[idx] = false; } if (FilterProperties->VisibilityFilter == EClothEditorWeightMapPaintVisibilityType::Unoccluded) { int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition))); if (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID)) { // Check to see if our vertex has been occulded by another triangle. FIndex3i TriVertices = Mesh->GetTriangle(HitTID); if (TriVertices[0] != Vertices[idx] && TriVertices[1] != Vertices[idx] && TriVertices[2] != Vertices[idx]) { VisibilityFilterBuffer[idx] = false; } } } })
1715 Вызывает VisibleVertices.Reset()
1716 Цикл — for (int32 k = 0; k < NumVertices; ++k)
1718   Если (VisibilityFilterBuffer[k])
1720     Вызывает VisibleVertices.Add(Vertices[k])
```

<a id="sym-118379"></a>

## UClothEditorWeightMapPaintTool::ApplyVisibilityFilter::__anon24778fb81e02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1690 · function

```
UClothEditorWeightMapPaintTool::ApplyVisibilityFilter::__anon24778fb81e02(int32 idx)
```

Лямбда AST · строки 1690–1713

```
1689 Захват лямбды — [&]
1691 Записывает в VisibilityFilterBuffer[idx] значение true
1692 Объявляет — UE::Geometry::FVertexInfo VertexInfo;
1693 Вызывает Mesh->GetVertex(Vertices[idx], VertexInfo, true, false, false)
1694 Объявляет — FVector3d Centroid = VertexInfo.Position;
1695 Объявляет — FVector3d FaceNormal = (FVector3d)VertexInfo.Normal;
1696 Если (FaceNormal.Dot((Centroid - LocalEyePosition)) > 0)
1698   Записывает в VisibilityFilterBuffer[idx] значение false
1700 Если (FilterProperties->VisibilityFilter == EClothEditorWeightMapPaintVisibilityType::Unoccluded)
1702   Объявляет — int32 HitTID = Octree.FindNearestHitObject(FRay3d(LocalEyePosition, UE::Geometry::Normalized(Centroid - LocalEyePosition)));
1703   Если (HitTID != IndexConstants::InvalidID && Mesh->IsTriangle(HitTID))
1706     Объявляет — FIndex3i TriVertices = Mesh->GetTriangle(HitTID);
1707     Если (TriVertices[0] != Vertices[idx] && TriVertices[1] != Vertices[idx] && TriVertices[2] != Vertices[idx])
1709       Записывает в VisibilityFilterBuffer[idx] значение false
```

<a id="sym-118380"></a>

## UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1727 · function

```
int32 UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1727–1769

```
1729 Если (!IsInBrushSubMode())
1731   Возвращает IndexConstants::InvalidID
1734 Объявляет — int32 HitTID;
1735 Объявляет — const FDynamicMesh3* const Mesh = GetSculptMesh();
1737 Если (FilterProperties->bHitBackFaces)
1739   Записывает в HitTID значение Octree.FindNearestHitObject(LocalRay, [this](int TriangleID) { if (HiddenTriangles.Contains(TriangleID)) { return false; } return true; })
1749 Иначе
1751   Объявляет — FViewCameraState StateOut;
1752   Вызывает GetToolManager()->GetContextQueriesAPI()->GetCurrentViewState(StateOut)
1753   Объявляет — FVector3d LocalEyePosition(CurTargetTransform.InverseTransformPosition((FVector3d)StateOut.Position));
1754   Записывает в HitTID значение Octree.FindNearestHitObject(LocalRay, [this, Mesh, &LocalEyePosition](int TriangleID) { if (HiddenTriangles.Contains(TriangleID)) { return false; } FVector3d Normal, Centroid; double Area; Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid); return Normal.Dot((Centroid - LocalEyePosition)) < 0; })
1768 Возвращает HitTID
```

<a id="sym-118381"></a>

## UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst::__anon24778fb81f02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1741 · function

```
UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst::__anon24778fb81f02(int TriangleID)
```

Лямбда AST · строки 1741–1747

```
1740 Захват лямбды — [this]
1742 Если (HiddenTriangles.Contains(TriangleID))
1744   Возвращает false
1746 Возвращает true
```

<a id="sym-118382"></a>

## UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst::__anon24778fb82002

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1756 · function

```
UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst::__anon24778fb82002(int TriangleID)
```

Лямбда AST · строки 1756–1765

```
1755 Захват лямбды — [this, Mesh, &LocalEyePosition]
1757 Если (HiddenTriangles.Contains(TriangleID))
1759   Возвращает false
1761 Объявляет — FVector3d Normal, Centroid;
1762 Объявляет — double Area;
1763 Вызывает Mesh->GetTriInfo(TriangleID, Normal, Area, Centroid)
1764 Возвращает Normal.Dot((Centroid - LocalEyePosition)) < 0
```

<a id="sym-118383"></a>

## UClothEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1771 · function

```
int32 UClothEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

AST · строки 1771–1775

```
1773 Вызывает check(false)
1774 Возвращает IndexConstants::InvalidID
```

<a id="sym-118384"></a>

## UClothEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1777 · function

```
void UClothEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

AST · строки 1777–1792

```
1779 Записывает в CurrentBaryCentricCoords значение FVector3d::Zero()
1781 Объявляет — const FDynamicMesh3* const Mesh = GetSculptMesh();
1783 Если (Mesh->IsTriangle(TriangleID))
1785   Объявляет — FTriangle3d Triangle;
1786   Вызывает Mesh->GetTriVertices(TriangleID, Triangle.V[0], Triangle.V[1], Triangle.V[2])
1787   Объявляет — FIntrRay3Triangle3d Query(LocalRay, Triangle);
1788   Вызывает Query.Find()
1789   Записывает в CurrentBaryCentricCoords значение Query.TriangleBaryCoords
```

<a id="sym-118385"></a>

## UClothEditorWeightMapPaintTool::UpdateBrushPosition

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1795 · function

```
bool UClothEditorWeightMapPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

AST · строки 1795–1819

```
1797 Объявляет — TUniquePtr<FMeshSculptBrushOp>& UseBrushOp = GetActiveBrushOp();
1799 Объявляет — bool bHit = false;
1800 Объявляет — ESculptBrushOpTargetType TargetType = UseBrushOp->GetBrushTargetType();
1801 Выбор ветви — switch (TargetType)
1803   Ветка ESculptBrushOpTargetType::SculptMesh
1804   Ветка ESculptBrushOpTargetType::TargetMesh
1805     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1806     Выходит из ближайшего цикла или switch — break;
1807   Ветка ESculptBrushOpTargetType::ActivePlane
1808     Вызывает check(false)
1809     Записывает в bHit значение UpdateBrushPositionOnSculptMesh(WorldRay, false)
1810     Выходит из ближайшего цикла или switch — break;
1813 Если (bHit && UseBrushOp->GetAlignStampToView())
1815   Вызывает AlignBrushToView()
1818 Возвращает bHit
```

<a id="sym-118386"></a>

## UClothEditorWeightMapPaintTool::OnUpdateHover

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1824 · function

```
bool UClothEditorWeightMapPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 1824–1833

```
1826 Записывает в PendingStampType значение FilterProperties->PrimaryBrushType
1828 Если (ensure(InStroke() == false))
1830   Вызывает UpdateBrushPosition(DevicePos.WorldRay)
1832 Возвращает true
```

<a id="sym-118387"></a>

## UClothEditorWeightMapPaintTool::DrawHUD

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1836 · function

```
void UClothEditorWeightMapPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1836–1849

```
1838 Если (PolyLassoMechanic)
1841   Записывает в PolyLassoMechanic->LineColor значение GetInEraseStroke() ? FLinearColor::Red : FLinearColor::Green
1842   Вызывает PolyLassoMechanic->DrawHUD(Canvas, RenderAPI)
1845 Если (PolygonSelectionMechanic)
1847   Вызывает PolygonSelectionMechanic->DrawHUD(Canvas, RenderAPI)
```

<a id="sym-118388"></a>

## UClothEditorWeightMapPaintTool::Render

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1851 · function

```
void UClothEditorWeightMapPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 1851–1885

```
1853 Вызывает UMeshSculptToolBase::Render(RenderAPI)
1855 Если (PolygonSelectionMechanic)
1857   Вызывает PolygonSelectionMechanic->RenderMarquee(RenderAPI)
1859   Объявляет — const FViewCameraState RenderCameraState = RenderAPI->GetCameraState();
1860   Вызывает GradientSelectionRenderer.BeginFrame(RenderAPI, RenderCameraState)
1862   Объявляет — const FTransform Transform = DynamicMeshComponent->GetComponentTransform();
1863   Вызывает GradientSelectionRenderer.SetTransform(Transform)
1865   Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Green, 1.0)
1866   Вызывает PolygonSelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()->DrawSelection(LowValueGradientVertexSelection, &GradientSelectionRenderer, &RenderCameraState)
1868   Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Red, 1.0)
1869   Вызывает PolygonSelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()->DrawSelection(HighValueGradientVertexSelection, &GradientSelectionRenderer, &RenderCameraState)
1872   Если (GetCtrlToggle())
1874     Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Red, 1.0)
1876   Иначе
1878     Вызывает GradientSelectionRenderer.SetPointParameters(FLinearColor::Green, 1.0)
1881   Вызывает PolygonSelectionMechanic->UMeshTopologySelectionMechanic::GetTopologySelector()->DrawSelection(PolygonSelectionMechanic->GetActiveSelection(), &GradientSelectionRenderer, &RenderCameraState)
1883   Вызывает GradientSelectionRenderer.EndFrame()
```

<a id="sym-118389"></a>

## UClothEditorWeightMapPaintTool::UpdateMaterialMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1888 · function

```
void UClothEditorWeightMapPaintTool::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

AST · строки 1888–1905

```
1890 Если (MaterialMode == EMeshEditingMaterialModes::VertexColor)
1892   Объявляет — constexpr bool bUseTwoSidedMaterial = true;
1893   Записывает в ActiveOverrideMaterial значение ToolSetupUtil::GetVertexColorMaterial(GetToolManager(), bUseTwoSidedMaterial)
1894   Если (ensure(ActiveOverrideMaterial != nullptr))
1896     Вызывает GetSculptMeshComponent()->SetOverrideRenderMaterial(ActiveOverrideMaterial)
1897     Вызывает ActiveOverrideMaterial->SetScalarParameterValue(TEXT("FlatShading"), (ViewProperties->bFlatShading) ? 1.0f : 0.0f)
1899   Вызывает GetSculptMeshComponent()->SetShadowsEnabled(false)
1901 Иначе
1903   Вызывает UMeshSculptToolBase::UpdateMaterialMode(MaterialMode)
```

<a id="sym-118390"></a>

## UClothEditorWeightMapPaintTool::OnTick

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1907 · function

```
void UClothEditorWeightMapPaintTool::OnTick(float DeltaTime)
```

AST · строки 1907–2013

```
1909 Вызывает UMeshSculptToolBase::OnTick(DeltaTime)
1910 Вызывает MeshElementsDisplay->OnTick(DeltaTime)
1912 Объявляет — const bool bIsLasso = (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::PolyLasso);
1913 Вызывает PolyLassoMechanic->SetIsEnabled(bIsLasso)
1915 Объявляет — const bool bIsGradient = (FilterProperties->SubToolType == EClothEditorWeightMapPaintInteractionType::Gradient);
1916 Вызывает PolygonSelectionMechanic->SetIsEnabled(bIsGradient)
1918 Вызывает check(!(bIsLasso && bIsGradient))
1920 Вызывает ConfigureIndicator(false)
1921 Вызывает SetIndicatorVisibility(!bIsLasso && !bIsGradient)
1923 Если (bHavePendingAction)
1925   Вызывает ApplyAction(PendingAction)
1926   Записывает в bHavePendingAction значение false
1927   Записывает в PendingAction значение EClothEditorWeightMapPaintToolActions::NoAction
1930 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintToolTick)
1933 Если (bUndoUpdatePending)
1936   Вызывает WaitForPendingUndoRedoUpdate()
1939   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(AccumulatedTriangleROI, EMeshRenderAttributeFlags::VertexColors)
1940   Вызывает GetToolManager()->PostInvalidation()
1943   Записывает в bUndoUpdatePending значение false
1944   Завершает вызов без значения
1948 Объявляет — const bool bShouldPickWeight = bPendingPickWeight && IsStampPending() == false;
1949 Объявляет — const bool bShouldUpdateValueAtBrush = IsInBrushSubMode();
1951 Если (bShouldPickWeight || bShouldUpdateValueAtBrush)
1953   Если (GetSculptMesh()->IsTriangle(GetBrushTriangleID()))
1955     Если (FilterProperties->ValueAtBrushQueryType == EClothEditorWeightMapPaintQueryType::NearestVertexAccurate)
1957       Вызывает UpdateROI(HoverStamp)
1960     Объявляет — const double HitWeightValue = GetCurrentWeightValueUnderBrush();
1962     Если (bShouldPickWeight)
1964       Записывает в FilterProperties->AttributeValue значение HitWeightValue
1965       Вызывает NotifyOfPropertyChangeByTool(FilterProperties)
1968     Если (bShouldUpdateValueAtBrush)
1970       Записывает в FilterProperties->ValueAtBrush значение HitWeightValue
1973   Записывает в bPendingPickWeight значение false
1976 Объявляет — auto ExecuteStampOperation = [this](int StampIndex, const FRay& StampRay) { SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_ApplyStampBlock); // update sculpt ROI UpdateROI(CurrentStamp); // append updated ROI to modified region (async) FDynamicMesh3* Mesh = GetSculptMesh(); TFuture<void> AccumulateROI = Async(UE::Chaos::ClothAsset::Private::WeightPaintToolAsyncExecTarget, [&]() { UE::Geometry::VertexToTriangleOneRing(Mesh, VertexROI, AccumulatedTriangleROI); }); // apply the stamp bool bWeightsModified = ApplyStamp(); if (bWeightsModified) { SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_UpdateMeshBlock); UpdateVertexColorOverlay(&TriangleROI); DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors); GetToolManager()->PostInvalidation(); } // we don't really need to wait for these to happen to end Tick()... AccumulateROI.Wait(); };
2005 Если (IsInBrushSubMode())
2007   Вызывает ProcessPerTickStamps( [this](const FRay& StampRay) -> bool { return UpdateStampPosition(StampRay); }, ExecuteStampOperation)
```

<a id="sym-118391"></a>

## UClothEditorWeightMapPaintTool::OnTick::__anon24778fb82102

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1977 · function

```
UClothEditorWeightMapPaintTool::OnTick::__anon24778fb82102(int StampIndex, const FRay& StampRay)
```

Лямбда AST · строки 1977–2003

```
1976 Захват лямбды — [this]
1978 Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_ApplyStampBlock)
1981 Вызывает UpdateROI(CurrentStamp)
1984 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
1985 Объявляет — TFuture<void> AccumulateROI = Async(UE::Chaos::ClothAsset::Private::WeightPaintToolAsyncExecTarget, [&]() { UE::Geometry::VertexToTriangleOneRing(Mesh, VertexROI, AccumulatedTriangleROI); });
1991 Объявляет — bool bWeightsModified = ApplyStamp();
1993 Если (bWeightsModified)
1995   Вызывает SCOPE_CYCLE_COUNTER(WeightMapPaintTool_Tick_UpdateMeshBlock)
1996   Вызывает UpdateVertexColorOverlay(&TriangleROI)
1997   Вызывает DynamicMeshComponent->FastNotifyTriangleVerticesUpdated(TriangleROI, EMeshRenderAttributeFlags::VertexColors)
1998   Вызывает GetToolManager()->PostInvalidation()
2002 Вызывает AccumulateROI.Wait()
```

<a id="sym-118392"></a>

## UClothEditorWeightMapPaintTool::OnTick::__anon24778fb82102::__anon24778fb82202

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 1986 · function

```
UClothEditorWeightMapPaintTool::OnTick::__anon24778fb82102::__anon24778fb82202()
```

Лямбда AST · строки 1986–1988

```
1985 Захват лямбды — [&]
1987 Вызывает UE::Geometry::VertexToTriangleOneRing(Mesh, VertexROI, AccumulatedTriangleROI)
```

<a id="sym-118393"></a>

## UClothEditorWeightMapPaintTool::OnTick::__anon24778fb82302

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2008 · function

```
bool UClothEditorWeightMapPaintTool::OnTick::__anon24778fb82302(const FRay& StampRay)
```

Лямбда AST · строки 2008–2010

```
2008 Захват лямбды — [this]
2009 Возвращает UpdateStampPosition(StampRay)
```

<a id="sym-118394"></a>

## UClothEditorWeightMapPaintTool::CanAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2015 · function

```
bool UClothEditorWeightMapPaintTool::CanAccept() const
```

AST · строки 2015–2020

```
2017 Возвращает bAnyChangeMade || UpdateWeightMapProperties->Name != WeightMapNodeToUpdate->OutputName.StringValue || UpdateWeightMapProperties->MapOverrideType != WeightMapNodeToUpdate->MapOverrideType
```

<a id="sym-118395"></a>

## UClothEditorWeightMapPaintTool::GetColorForWeightValue

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2022 · function

```
FColor UClothEditorWeightMapPaintTool::GetColorForWeightValue(double WeightValue)
```

AST · строки 2022–2034

```
2024 Объявляет — FColor MaxColor = LinearColors::White3b();
2025 Объявляет — FColor MinColor = LinearColors::Black3b();
2026 Объявляет — FColor Color;
2027 Объявляет — double ClampedValue = FMath::Clamp(WeightValue, 0.0, 1.0);
2028 Записывает в Color.R значение FMath::LerpStable(MinColor.R, MaxColor.R, ClampedValue)
2029 Записывает в Color.G значение FMath::LerpStable(MinColor.G, MaxColor.G, ClampedValue)
2030 Записывает в Color.B значение FMath::LerpStable(MinColor.B, MaxColor.B, ClampedValue)
2031 Записывает в Color.A значение 1.0
2033 Возвращает Color
```

<a id="sym-118396"></a>

## UClothEditorWeightMapPaintTool::FloodFillCurrentWeightAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2036 · function

```
void UClothEditorWeightMapPaintTool::FloodFillCurrentWeightAction()
```

AST · строки 2036–2088

```
2038 Если (!ActiveWeightMap)
2040   Завершает вызов без значения
2043 Вызывает BeginChange()
2045 Объявляет — const float SetWeightValue = FilterProperties->AttributeValue;
2046 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2047 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
2048 Перебор — for (int32 vid : Mesh->VertexIndicesItr())
2050   Вызывает TempROIBuffer.Add(vid)
2053 Если (bHaveDynamicMeshToWeightConversion)
2055   Перебор — for (int32 vid : TempROIBuffer)
2057     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[vid]])
2059       Объявляет — float PreviousValue;
2060       Вызывает ActiveWeightMap->GetValue(Idx, &PreviousValue)
2062       Вызывает ensure(MeshIndexToNodeIndex(Idx) == DynamicMeshToWeight[vid])
2063       Вызывает ActiveChangeBuilder->UpdateValue(DynamicMeshToWeight[vid], PreviousValue, SetWeightValue)
2065       Вызывает ActiveWeightMap->SetValue(Idx, &SetWeightValue)
2069 Иначе
2071   Перебор — for (int32 vid : TempROIBuffer)
2073     Объявляет — float PreviousValue;
2074     Вызывает ActiveWeightMap->GetValue(vid, &PreviousValue)
2076     Вызывает ensure(MeshIndexToNodeIndex(vid) == vid)
2077     Вызывает ActiveChangeBuilder->UpdateValue(vid, PreviousValue, SetWeightValue)
2079     Вызывает ActiveWeightMap->SetValue(vid, &SetWeightValue)
2084 Вызывает UpdateVertexColorOverlay()
2085 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
2086 Вызывает GetToolManager()->PostInvalidation()
2087 Вызывает EndChange()
```

<a id="sym-118397"></a>

## UClothEditorWeightMapPaintTool::ClearAllWeightsAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2091 · function

```
void UClothEditorWeightMapPaintTool::ClearAllWeightsAction()
```

AST · строки 2091–2143

```
2093 Если (!ActiveWeightMap)
2095   Завершает вызов без значения
2098 Вызывает BeginChange()
2100 Объявляет — float SetWeightValue = 0.0f;
2101 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2102 Вызывает TempROIBuffer.SetNum(0, EAllowShrinking::No)
2103 Перебор — for (int32 vid : Mesh->VertexIndicesItr())
2105   Вызывает TempROIBuffer.Add(vid)
2108 Если (bHaveDynamicMeshToWeightConversion)
2110   Перебор — for (int32 vid : TempROIBuffer)
2112     Перебор — for (const int32 Idx : WeightToDynamicMesh[DynamicMeshToWeight[vid]])
2114       Объявляет — float PreviousValue;
2115       Вызывает ActiveWeightMap->GetValue(Idx, &PreviousValue)
2117       Вызывает ensure(MeshIndexToNodeIndex(Idx) == DynamicMeshToWeight[vid])
2118       Вызывает ActiveChangeBuilder->UpdateValue(DynamicMeshToWeight[vid], PreviousValue, SetWeightValue)
2120       Вызывает ActiveWeightMap->SetValue(Idx, &SetWeightValue)
2124 Иначе
2126   Перебор — for (int32 vid : TempROIBuffer)
2128     Объявляет — float PreviousValue;
2129     Вызывает ActiveWeightMap->GetValue(vid, &PreviousValue)
2131     Вызывает ensure(MeshIndexToNodeIndex(vid) == vid)
2132     Вызывает ActiveChangeBuilder->UpdateValue(vid, PreviousValue, SetWeightValue)
2134     Вызывает ActiveWeightMap->SetValue(vid, &SetWeightValue)
2139 Вызывает UpdateVertexColorOverlay()
2140 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
2141 Вызывает GetToolManager()->PostInvalidation()
2142 Вызывает EndChange()
```

<a id="sym-118398"></a>

## UClothEditorWeightMapPaintTool::InvertWeightsAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2145 · function

```
void UClothEditorWeightMapPaintTool::InvertWeightsAction()
```

AST · строки 2145–2172

```
2147 Если (!ActiveWeightMap)
2149   Завершает вызов без значения
2151 Вызывает BeginChange()
2153 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2154 Вызывает checkf(Mesh, TEXT("Paint Tool's DynamicMeshComponent has no FDynamicMesh"))
2156 Перебор — for (const int32 VertexID : Mesh->VertexIndicesItr())
2158   Объявляет — float PreviousValue;
2159   Вызывает ActiveWeightMap->GetValue(VertexID, &PreviousValue)
2160   Объявляет — const float NewWeightValue = 1.0f - PreviousValue;
2161   Вызывает ActiveWeightMap->SetValue(VertexID, &NewWeightValue)
2163   Объявляет — const int32 NodeIndex = MeshIndexToNodeIndex(VertexID);
2164   Вызывает ActiveChangeBuilder->UpdateValue(NodeIndex, PreviousValue, NewWeightValue)
2168 Вызывает UpdateVertexColorOverlay()
2169 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
2170 Вызывает GetToolManager()->PostInvalidation()
2171 Вызывает EndChange()
```

<a id="sym-118399"></a>

## UClothEditorWeightMapPaintTool::MultiplyWeightsAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2175 · function

```
void UClothEditorWeightMapPaintTool::MultiplyWeightsAction()
```

AST · строки 2175–2204

```
2177 Если (!ActiveWeightMap)
2179   Завершает вызов без значения
2181 Вызывает BeginChange()
2183 Объявляет — const float WeightMultiplierValue = FilterProperties->AttributeValue;
2185 Объявляет — const FDynamicMesh3* Mesh = DynamicMeshComponent->GetMesh();
2186 Вызывает checkf(Mesh, TEXT("Paint Tool's DynamicMeshComponent has no FDynamicMesh"))
2188 Перебор — for (const int32 VertexID : Mesh->VertexIndicesItr())
2190   Объявляет — float PreviousValue;
2191   Вызывает ActiveWeightMap->GetValue(VertexID, &PreviousValue)
2192   Объявляет — const float NewWeightValue = FMath::Clamp(WeightMultiplierValue * PreviousValue, 0.f, 1.f);
2193   Вызывает ActiveWeightMap->SetValue(VertexID, &NewWeightValue)
2195   Объявляет — const int32 NodeIndex = MeshIndexToNodeIndex(VertexID);
2196   Вызывает ActiveChangeBuilder->UpdateValue(NodeIndex, PreviousValue, NewWeightValue)
2200 Вызывает UpdateVertexColorOverlay()
2201 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
2202 Вызывает GetToolManager()->PostInvalidation()
2203 Вызывает EndChange()
```

<a id="sym-118400"></a>

## UClothEditorWeightMapPaintTool::ClearHiddenAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2206 · function

```
void UClothEditorWeightMapPaintTool::ClearHiddenAction()
```

AST · строки 2206–2221

```
2208 Вызывает HiddenTriangles.Reset()
2210 Перебор — for (TPair<int32, bool>& PatternSelection : ShowHideProperties->ShowPatterns)
2212   Записывает в PatternSelection.Value значение false
2215 Вызывает UpdateVertexColorOverlay()
2216 Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
2218 Вызывает MeshElementsDisplay->NotifyMeshChanged()
2219 Вызывает DynamicMeshComponent->FastNotifySecondaryTrianglesChanged()
2220 Вызывает GetToolManager()->PostInvalidation()
```

<a id="sym-118401"></a>

## UClothEditorWeightMapPaintTool::UpdateSelectedNode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2224 · function

```
void UClothEditorWeightMapPaintTool::UpdateSelectedNode()
```

AST · строки 2224–2260

```
2226 Вызывает check(ActiveWeightMap)
2227 Объявляет — TArray<float> CurrentWeights;
2228 Вызывает GetCurrentWeightMap(CurrentWeights)
2230 Вызывает checkf(WeightMapNodeToUpdate, TEXT("Expected non-null pointer to Add Weight Map Node"))
2233 Если (UDataflow* const Dataflow = DataflowContextObject->GetDataflowAsset())
2235   Вызывает GetToolManager()->GetContextTransactionsAPI()->AppendChange(Dataflow, FChaosClothAssetWeightMapNode::MakeWeightMapNodeChange(*WeightMapNodeToUpdate), LOCTEXT("WeightMapNodeChangeDescription", "Update Weight Map Node"))
2241 Записывает в WeightMapNodeToUpdate->MapOverrideType значение UpdateWeightMapProperties->MapOverrideType
2242 Записывает в WeightMapNodeToUpdate->OutputName.StringValue значение UpdateWeightMapProperties->Name
2244 Если (bHaveDynamicMeshToWeightConversion)
2246   Объявляет — TArray<float> NodeWeights;
2247   Вызывает NodeWeights.Init(0.f, WeightToDynamicMesh.Num())
2248   Цикл — for (int32 DynamicMeshIdx = 0; DynamicMeshIdx < CurrentWeights.Num(); ++DynamicMeshIdx)
2250     Записывает в NodeWeights[DynamicMeshToWeight[DynamicMeshIdx]] значение CurrentWeights[DynamicMeshIdx]
2252   Вызывает WeightMapNodeToUpdate->SetVertexWeights(InputWeightMap, NodeWeights)
2254 Иначе
2256   Вызывает WeightMapNodeToUpdate->SetVertexWeights(InputWeightMap, CurrentWeights)
2259 Вызывает WeightMapNodeToUpdate->Invalidate()
```

<a id="sym-118402"></a>

## UClothEditorWeightMapPaintTool::MeshIndexToNodeIndex

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2263 · function

```
int32 UClothEditorWeightMapPaintTool::MeshIndexToNodeIndex(int32 MeshVertexIndex) const
```

AST · строки 2263–2273

```
2265 Если (bHaveDynamicMeshToWeightConversion)
2267   Возвращает DynamicMeshToWeight[MeshVertexIndex]
2269 Иначе
2271   Возвращает MeshVertexIndex
```

<a id="sym-118403"></a>

## UClothEditorWeightMapPaintTool::UpdateMapValuesFromNodeValues

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2275 · function

```
void UClothEditorWeightMapPaintTool::UpdateMapValuesFromNodeValues(const TArray<int32> & Indices,const TArray<float> & Values)
```

AST · строки 2275–2302

```
2277 Вызывает check(Indices.Num() == Values.Num())
2279 Цикл — for (int32 PairIndex = 0; PairIndex < Indices.Num(); ++PairIndex)
2281   Объявляет — const int32 BufferIndex = Indices[PairIndex];
2282   Объявляет — const float Value = Values[PairIndex];
2284   Если (bHaveDynamicMeshToWeightConversion)
2286     Перебор — for (const int32 MeshIndex : WeightToDynamicMesh[BufferIndex])
2288       Вызывает ActiveWeightMap->SetValue(MeshIndex, &Value)
2291   Иначе
2293     Вызывает ActiveWeightMap->SetValue(BufferIndex, &Value)
2297 Если (Indices.Num() > 0)
2299   Вызывает UpdateVertexColorOverlay()
2300   Вызывает DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
```

<a id="sym-118404"></a>

## UClothEditorWeightMapPaintTool::BeginChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2310 · function

```
void UClothEditorWeightMapPaintTool::BeginChange()
```

AST · строки 2310–2317

```
2312 Вызывает check(ActiveChangeBuilder == nullptr)
2313 Записывает в ActiveChangeBuilder значение MakeUnique<TIndexedValuesChangeBuilder<float, FNodeBufferWeightChange>>()
2314 Вызывает ActiveChangeBuilder->BeginNewChange()
2316 Вызывает LongTransactions.Open(LOCTEXT("WeightPaintChange", "Weight Stroke"), GetToolManager())
```

<a id="sym-118405"></a>

## UClothEditorWeightMapPaintTool::EndChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2319 · function

```
void UClothEditorWeightMapPaintTool::EndChange()
```

AST · строки 2319–2355

```
2321 Вызывает check(ActiveChangeBuilder)
2323 Записывает в bAnyChangeMade значение true
2325 Объявляет — TUniquePtr<FNodeBufferWeightChange> EditResult = ActiveChangeBuilder->ExtractResult();
2326 Вызывает ActiveChangeBuilder.Reset()
2328 Записывает в EditResult->ApplyFunction значение [](UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values) { UClothEditorWeightMapPaintTool* const Tool = CastChecked<UClothEditorWeightMapPaintTool>(Object); Tool->UpdateMapValuesFromNodeValues(Indices, Values); }
2334 Записывает в EditResult->RevertFunction значение [](UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values) { UClothEditorWeightMapPaintTool* const Tool = CastChecked<UClothEditorWeightMapPaintTool>(Object); Tool->UpdateMapValuesFromNodeValues(Indices, Values); }
2340 Объявляет — TUniquePtr<TWrappedToolCommandChange<FNodeBufferWeightChange>> NewChange = MakeUnique<TWrappedToolCommandChange<FNodeBufferWeightChange>>();
2341 Записывает в NewChange->WrappedChange значение MoveTemp(EditResult)
2342 Записывает в NewChange->BeforeModify значение [this](bool bRevert) { this->WaitForPendingUndoRedoUpdate(); }
2346 Записывает в NewChange->AfterModify значение [this](bool bRevert) { this->UpdateVertexColorOverlay(); this->DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors); }
2352 Вызывает GetToolManager()->EmitObjectChange(this, MoveTemp(NewChange), LOCTEXT("VertexWeightChange", "Weight Stroke"))
2354 Вызывает LongTransactions.Close(GetToolManager())
```

<a id="sym-118406"></a>

## UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82402

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2329 · function

```
UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82402(UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values)
```

Лямбда AST · строки 2329–2332

```
2328 Захват лямбды — []
2330 Объявляет — UClothEditorWeightMapPaintTool* const Tool = CastChecked<UClothEditorWeightMapPaintTool>(Object);
2331 Вызывает Tool->UpdateMapValuesFromNodeValues(Indices, Values)
```

<a id="sym-118407"></a>

## UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82502

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2335 · function

```
UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82502(UObject* Object, const int32& AttribIndex, const TArray<int32>& Indices, const TArray<float>& Values)
```

Лямбда AST · строки 2335–2338

```
2334 Захват лямбды — []
2336 Объявляет — UClothEditorWeightMapPaintTool* const Tool = CastChecked<UClothEditorWeightMapPaintTool>(Object);
2337 Вызывает Tool->UpdateMapValuesFromNodeValues(Indices, Values)
```

<a id="sym-118408"></a>

## UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82602

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2343 · function

```
UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82602(bool bRevert)
```

Лямбда AST · строки 2343–2345

```
2342 Захват лямбды — [this]
2344 Вызывает this->WaitForPendingUndoRedoUpdate()
```

<a id="sym-118409"></a>

## UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82702

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2347 · function

```
UClothEditorWeightMapPaintTool::EndChange::__anon24778fb82702(bool bRevert)
```

Лямбда AST · строки 2347–2350

```
2346 Захват лямбды — [this]
2348 Вызывает this->UpdateVertexColorOverlay()
2349 Вызывает this->DynamicMeshComponent->FastNotifyVertexAttributesUpdated(EMeshRenderAttributeFlags::VertexColors)
```

<a id="sym-118410"></a>

## UClothEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2358 · function

```
void UClothEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate()
```

AST · строки 2358–2364

```
2360 Если (bUndoUpdatePending)
2362   Записывает в bUndoUpdatePending значение false
```

<a id="sym-118411"></a>

## UClothEditorWeightMapPaintTool::OnDynamicMeshComponentChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2366 · function

```
void UClothEditorWeightMapPaintTool::OnDynamicMeshComponentChanged(UDynamicMeshComponent * Component,const FMeshVertexChange * Change,bool bRevert)
```

AST · строки 2366–2388

```
2369 Объявляет — FDynamicMesh3* Mesh = GetSculptMesh();
2372 Если (bUndoUpdatePending)
2375   Вызывает WaitForPendingUndoRedoUpdate()
2378   Вызывает UE::Geometry::VertexToTriangleOneRing(Mesh, Change->Vertices, AccumulatedTriangleROI)
2380 Иначе
2382   Вызывает AccumulatedTriangleROI.Reset()
2383   Вызывает UE::Geometry::VertexToTriangleOneRing(Mesh, Change->Vertices, AccumulatedTriangleROI)
2387 Записывает в bUndoUpdatePending значение true
```

<a id="sym-118412"></a>

## UClothEditorWeightMapPaintTool::PrecomputeFilterData

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2391 · function

```
void UClothEditorWeightMapPaintTool::PrecomputeFilterData()
```

AST · строки 2391–2416

```
2393 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2395 Вызывает TriNormals.SetNum(Mesh->MaxTriangleID())
2396 Вызывает ParallelFor(Mesh->MaxTriangleID(), [&](int32 tid) { if (Mesh->IsTriangle(tid)) { TriNormals[tid] = Mesh->GetTriNormal(tid); } })
2404 Объявляет — const FDynamicMeshNormalOverlay* Normals = Mesh->Attributes()->PrimaryNormals();
2405 Объявляет — const FDynamicMeshUVOverlay* UVs = Mesh->Attributes()->PrimaryUV();
2406 Вызывает UVSeamEdges.SetNum(Mesh->MaxEdgeID())
2407 Вызывает NormalSeamEdges.SetNum(Mesh->MaxEdgeID())
2408 Вызывает ParallelFor(Mesh->MaxEdgeID(), [&](int32 eid) { if (Mesh->IsEdge(eid)) { UVSeamEdges[eid] = UVs ? UVs->IsSeamEdge(eid) : false; NormalSeamEdges[eid] = Normals ? Normals->IsSeamEdge(eid) : false; } })
```

<a id="sym-118413"></a>

## UClothEditorWeightMapPaintTool::PrecomputeFilterData::__anon24778fb82802

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2397 · function

```
UClothEditorWeightMapPaintTool::PrecomputeFilterData::__anon24778fb82802(int32 tid)
```

Лямбда AST · строки 2397–2402

```
2396 Захват лямбды — [&]
2398 Если (Mesh->IsTriangle(tid))
2400   Записывает в TriNormals[tid] значение Mesh->GetTriNormal(tid)
```

<a id="sym-118414"></a>

## UClothEditorWeightMapPaintTool::PrecomputeFilterData::__anon24778fb82902

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2409 · function

```
UClothEditorWeightMapPaintTool::PrecomputeFilterData::__anon24778fb82902(int32 eid)
```

Лямбда AST · строки 2409–2415

```
2408 Захват лямбды — [&]
2410 Если (Mesh->IsEdge(eid))
2412   Записывает в UVSeamEdges[eid] значение UVs ? UVs->IsSeamEdge(eid) : false
2413   Записывает в NormalSeamEdges[eid] значение Normals ? Normals->IsSeamEdge(eid) : false
```

<a id="sym-118415"></a>

## UClothEditorWeightMapPaintTool::GetCurrentWeightValue

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2418 · function

```
double UClothEditorWeightMapPaintTool::GetCurrentWeightValue(int32 VertexId) const
```

AST · строки 2418–2426

```
2420 Объявляет — float WeightValue = 0.0;
2421 Если (ActiveWeightMap && VertexId != IndexConstants::InvalidID)
2423   Вызывает ActiveWeightMap->GetValue(VertexId, &WeightValue)
2425 Возвращает WeightValue
```

<a id="sym-118416"></a>

## UClothEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2428 · function

```
double UClothEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush() const
```

AST · строки 2428–2480

```
2430 Если (!ActiveWeightMap)
2432   Возвращает -1.0
2435 Объявляет — float WeightValue = -1.0f;
2437 Выбор ветви — switch (FilterProperties->ValueAtBrushQueryType)
2440   Ветка EClothEditorWeightMapPaintQueryType::Interpolated
2442     Объявляет — const int32 Tid = GetBrushTriangleID();
2443     Если (Tid != IndexConstants::InvalidID)
2445       Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2446       Объявляет — const FIndex3i Vertices = Mesh->GetTriangle(Tid);
2447       Записывает в WeightValue значение 0.0f
2448       Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
2450         Объявляет — float VertexWeight;
2451         Вызывает ActiveWeightMap->GetValue(Vertices[TriangleVertexIndex], &VertexWeight)
2452         Обновляет WeightValue операцией += с CurrentBaryCentricCoords[TriangleVertexIndex] * VertexWeight
2456     Выходит из ближайшего цикла или switch — break;
2458   Ветка EClothEditorWeightMapPaintQueryType::NearestVertexFast
2460     Объявляет — const int32 VertexID = GetBrushNearestVertex();
2461     Если (VertexID != IndexConstants::InvalidID)
2463       Вызывает ActiveWeightMap->GetValue(VertexID, &WeightValue)
2466     Выходит из ближайшего цикла или switch — break;
2468   Ветка EClothEditorWeightMapPaintQueryType::NearestVertexAccurate
2470     Объявляет — const int32 VertexID = GetBrushNearestVertexAccurate();
2471     Если (VertexID != IndexConstants::InvalidID)
2473       Вызывает ActiveWeightMap->GetValue(VertexID, &WeightValue)
2477     Выходит из ближайшего цикла или switch — break;
2479 Возвращает WeightValue
```

<a id="sym-118417"></a>

## UClothEditorWeightMapPaintTool::GetBrushNearestVertex

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2482 · function

```
int32 UClothEditorWeightMapPaintTool::GetBrushNearestVertex() const
```

AST · строки 2482–2511

```
2484 Объявляет — int TriangleVertex = 0;
2486 Если (CurrentBaryCentricCoords.X >= CurrentBaryCentricCoords.Y && CurrentBaryCentricCoords.X >= CurrentBaryCentricCoords.Z)
2488   Записывает в TriangleVertex значение 0
2490 Иначе
2492   Если (CurrentBaryCentricCoords.Y >= CurrentBaryCentricCoords.X && CurrentBaryCentricCoords.Y >= CurrentBaryCentricCoords.Z)
2494     Записывает в TriangleVertex значение 1
2496   Иначе
2498     Записывает в TriangleVertex значение 2
2501 Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2503 Объявляет — int32 Tid = GetBrushTriangleID();
2504 Если (Tid == IndexConstants::InvalidID)
2506   Возвращает IndexConstants::InvalidID
2509 Объявляет — FIndex3i Vertices = Mesh->GetTriangle(Tid);
2510 Возвращает Vertices[TriangleVertex]
```

<a id="sym-118418"></a>

## UClothEditorWeightMapPaintTool::GetBrushNearestVertexAccurate

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2513 · function

```
int32 UClothEditorWeightMapPaintTool::GetBrushNearestVertexAccurate() const
```

AST · строки 2513–2543

```
2515 Объявляет — int32 NearestVertexIndex = INDEX_NONE;
2516 Объявляет — const int32 Tid = GetBrushTriangleID();
2518 Если (Tid != IndexConstants::InvalidID)
2520   Объявляет — const FDynamicMesh3* const Mesh = GetSculptMesh();
2522   Объявляет — FVector3d PointOnSurface(0, 0, 0);
2523   Объявляет — const FIndex3i Vertices = Mesh->GetTriangle(Tid);
2524   Цикл — for (int32 TriangleVertexIndex = 0; TriangleVertexIndex < 3; ++TriangleVertexIndex)
2526     Обновляет PointOnSurface операцией += с CurrentBaryCentricCoords[TriangleVertexIndex] * Mesh->GetVertex(Vertices[TriangleVertexIndex])
2529   Объявляет — double MinDist = UE_BIG_NUMBER;
2530   Перебор — for (const int32 VertexIndex : VertexROI)
2532     Объявляет — const FVector3d& VertexPosition = Mesh->GetVertex(VertexIndex);
2533     Объявляет — const double CurrDist = FVector3d::Distance(VertexPosition, PointOnSurface);
2534     Если (CurrDist < MinDist)
2536       Записывает в MinDist значение CurrDist
2537       Записывает в NearestVertexIndex значение VertexIndex
2542 Возвращает NearestVertexIndex
```

<a id="sym-118419"></a>

## UClothEditorWeightMapPaintTool::GetCurrentWeightMap

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2546 · function

```
void UClothEditorWeightMapPaintTool::GetCurrentWeightMap(TArray<float> & OutWeights) const
```

AST · строки 2546–2558

```
2548 Если (ActiveWeightMap)
2550   Объявляет — const FDynamicMesh3* Mesh = GetSculptMesh();
2551   Объявляет — const int32 NumVertices = Mesh->VertexCount();
2552   Вызывает OutWeights.SetNumUninitialized(NumVertices)
2553   Цикл — for (int32 VertexID = 0; VertexID < NumVertices; ++VertexID)
2555     Вызывает ActiveWeightMap->GetValue(VertexID, &OutWeights[VertexID])
```

<a id="sym-118420"></a>

## UClothEditorWeightMapPaintTool::UpdateSubToolType

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2562 · function

```
void UClothEditorWeightMapPaintTool::UpdateSubToolType(EClothEditorWeightMapPaintInteractionType NewType)
```

AST · строки 2562–2578

```
2568 Вызывает SetToolPropertySourceEnabled(UMeshSculptToolBase::BrushProperties, false)
2570 Вызывает SetToolPropertySourceEnabled(FilterProperties, true)
2571 Вызывает SetBrushOpPropsVisibility(false)
2573 Если (NewType != EClothEditorWeightMapPaintInteractionType::Gradient)
2575   Вызывает LowValueGradientVertexSelection.Clear()
2576   Вызывает HighValueGradientVertexSelection.Clear()
```

<a id="sym-118421"></a>

## UClothEditorWeightMapPaintTool::UpdateBrushType

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2581 · function

```
void UClothEditorWeightMapPaintTool::UpdateBrushType(EClothEditorWeightMapPaintBrushType BrushType)
```

AST · строки 2581–2601

```
2583 Объявляет — FText BaseMessage;
2584 Если (BrushType == EClothEditorWeightMapPaintBrushType::Paint)
2586   Записывает в BaseMessage значение LOCTEXT("OnStartPaintMode", "Hold Shift to Erase. Use [/] and S/D keys to change brush size (+Shift to small-step). W/E to change Value (+Shift to small-step). Shift-G to get current Value under cursor. Q/A to cycle through brush modes.")
2588 Иначе
2588   Если (BrushType == EClothEditorWeightMapPaintBrushType::Smooth)
2590     Записывает в BaseMessage значение LOCTEXT("OnStartBrushMode", "Hold Shift to Erase. Use [/] and S/D keys to change brush size (+Shift to small-step). Q/A to cycle through brush modes.")
2593 Объявляет — FTextBuilder Builder;
2594 Вызывает Builder.AppendLine(BaseMessage)
2596 Вызывает SetActivePrimaryBrushType((int32)BrushType)
2598 Вызывает SetToolPropertySourceEnabled(GizmoProperties, false)
2600 Вызывает GetToolManager()->DisplayMessage(Builder.ToText(), EToolMessageLevel::UserNotification)
```

<a id="sym-118422"></a>

## UClothEditorWeightMapPaintTool::RequestAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2606 · function

```
void UClothEditorWeightMapPaintTool::RequestAction(EClothEditorWeightMapPaintToolActions ActionType)
```

AST · строки 2606–2613

```
2608 Если (!bHavePendingAction)
2610   Записывает в PendingAction значение ActionType
2611   Записывает в bHavePendingAction значение true
```

<a id="sym-118423"></a>

## UClothEditorWeightMapPaintTool::ApplyAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2616 · function

```
void UClothEditorWeightMapPaintTool::ApplyAction(EClothEditorWeightMapPaintToolActions ActionType)
```

AST · строки 2616–2640

```
2618 Выбор ветви — switch (ActionType)
2620   Ветка EClothEditorWeightMapPaintToolActions::FloodFillCurrent
2621     Вызывает FloodFillCurrentWeightAction()
2622     Выходит из ближайшего цикла или switch — break;
2624   Ветка EClothEditorWeightMapPaintToolActions::ClearAll
2625     Вызывает ClearAllWeightsAction()
2626     Выходит из ближайшего цикла или switch — break;
2628   Ветка EClothEditorWeightMapPaintToolActions::Invert
2629     Вызывает InvertWeightsAction()
2630     Выходит из ближайшего цикла или switch — break;
2632   Ветка EClothEditorWeightMapPaintToolActions::Multiply
2633     Вызывает MultiplyWeightsAction()
2634     Выходит из ближайшего цикла или switch — break;
2636   Ветка EClothEditorWeightMapPaintToolActions::ClearHiddenTriangles
2637     Вызывает ClearHiddenAction()
2638     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-118424"></a>

## UClothEditorWeightMapPaintTool::UpdateVertexColorOverlay

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2643 · function

```
void UClothEditorWeightMapPaintTool::UpdateVertexColorOverlay(const TSet<int> * TrianglesToUpdate)
```

AST · строки 2643–2699

```
2645 Объявляет — FDynamicMesh3* const Mesh = GetSculptMesh();
2646 Вызывает check(Mesh->HasAttributes())
2647 Вызывает check(Mesh->Attributes()->PrimaryColors())
2648 Вызывает check(ActiveWeightMap)
2650 Объявляет — FDynamicMeshColorOverlay* const ColorOverlay = Mesh->Attributes()->PrimaryColors();
2652 Объявляет — auto SetColorsFromWeights = [&](int TriangleID) { const FIndex3i Tri = Mesh->GetTriangle(TriangleID); const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID); for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex) { float VertexWeight; ActiveWeightMap->GetValue(Tri[TriVertIndex], &VertexWeight); VertexWeight = FMath::Clamp(VertexWeight, 0.0f, 1.0f); FVector4f NewColor; if (FilterProperties->bHighlightZeroAndOne && VertexWeight == 0.0f) { NewColor = FVector4f(0.0f, 0.0f, 1.0f, 1.0f); } else if (FilterProperties->bHighlightZeroAndOne && VertexWeight == 1.0f) { NewColor = FVector4f(1.0f, 1.0f, 0.0f, 1.0f); } else if (FilterProperties->ColorMap == EClothEditorWeightMapDisplayType::BlackAndWhite) { NewColor = FVector4f(VertexWeight, VertexWeight, VertexWeight, 1.0f); } else { NewColor = VertexWeight * FVector4f(0.9f, 0.05f, 0.05f, 1.0f) + (1.0f - VertexWeight) * FVector4f(0.65f, 0.65f, 0.65f, 1.0f); } ColorOverlay->SetElement(ColorElementTri[TriVertIndex], NewColor); } };
2685 Если (TrianglesToUpdate)
2687   Перебор — for (const int TriangleID : *TrianglesToUpdate)
2689     Вызывает SetColorsFromWeights(TriangleID)
2692 Иначе
2694   Перебор — for (const int TriangleID : Mesh->TriangleIndicesItr())
2696     Вызывает SetColorsFromWeights(TriangleID)
```

<a id="sym-118425"></a>

## UClothEditorWeightMapPaintTool::UpdateVertexColorOverlay::__anon24778fb82a02

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.cpp, строка 2653 · function

```
UClothEditorWeightMapPaintTool::UpdateVertexColorOverlay::__anon24778fb82a02(int TriangleID)
```

Лямбда AST · строки 2653–2683

```
2652 Захват лямбды — [&]
2654 Объявляет — const FIndex3i Tri = Mesh->GetTriangle(TriangleID);
2655 Объявляет — const FIndex3i ColorElementTri = ColorOverlay->GetTriangle(TriangleID);
2657 Цикл — for (int TriVertIndex = 0; TriVertIndex < 3; ++TriVertIndex)
2659   Объявляет — float VertexWeight;
2660   Вызывает ActiveWeightMap->GetValue(Tri[TriVertIndex], &VertexWeight)
2661   Записывает в VertexWeight значение FMath::Clamp(VertexWeight, 0.0f, 1.0f)
2663   Объявляет — FVector4f NewColor;
2664   Если (FilterProperties->bHighlightZeroAndOne && VertexWeight == 0.0f)
2666     Записывает в NewColor значение FVector4f(0.0f, 0.0f, 1.0f, 1.0f)
2668   Иначе
2668     Если (FilterProperties->bHighlightZeroAndOne && VertexWeight == 1.0f)
2670       Записывает в NewColor значение FVector4f(1.0f, 1.0f, 0.0f, 1.0f)
2672     Иначе
2672       Если (FilterProperties->ColorMap == EClothEditorWeightMapDisplayType::BlackAndWhite)
2674         Записывает в NewColor значение FVector4f(VertexWeight, VertexWeight, VertexWeight, 1.0f)
2676       Иначе
2678         Записывает в NewColor значение VertexWeight * FVector4f(0.9f, 0.05f, 0.05f, 1.0f) + (1.0f - VertexWeight) * FVector4f(0.65f, 0.65f, 0.65f, 1.0f)
2681   Вызывает ColorOverlay->SetElement(ColorElementTri[TriVertIndex], NewColor)
```

<a id="sym-118426"></a>

## UClothEditorMeshWeightMapPaintToolActions::Initialize

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 246 · function

```
void UClothEditorMeshWeightMapPaintToolActions::Initialize(UClothEditorWeightMapPaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–246

```
246 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-118427"></a>

## UClothEditorMeshWeightMapPaintToolActions::PostAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 248 · prototype

```
UE_API void UClothEditorMeshWeightMapPaintToolActions::PostAction(EClothEditorWeightMapPaintToolActions Action)
```

[Разбор связанной реализации](symbols-0119.md#sym-118307)

<a id="sym-118428"></a>

## UClothEditorMeshWeightMapPaintToolActions::ClearAll

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 251 · function

```
void UClothEditorMeshWeightMapPaintToolActions::ClearAll()
```

Передаёт управление PostAction с аргументами EClothEditorWeightMapPaintToolActions::ClearAll. Сам вызов записан как отдельная инструкция.

AST · строки 251–254

```
253 Вызывает PostAction(EClothEditorWeightMapPaintToolActions::ClearAll)
```

<a id="sym-118429"></a>

## UClothEditorMeshWeightMapPaintToolActions::FloodFillCurrent

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 257 · function

```
void UClothEditorMeshWeightMapPaintToolActions::FloodFillCurrent()
```

Передаёт управление PostAction с аргументами EClothEditorWeightMapPaintToolActions::FloodFillCurrent. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает PostAction(EClothEditorWeightMapPaintToolActions::FloodFillCurrent)
```

<a id="sym-118430"></a>

## UClothEditorMeshWeightMapPaintToolActions::Invert

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 263 · function

```
void UClothEditorMeshWeightMapPaintToolActions::Invert()
```

Передаёт управление PostAction с аргументами EClothEditorWeightMapPaintToolActions::Invert. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает PostAction(EClothEditorWeightMapPaintToolActions::Invert)
```

<a id="sym-118431"></a>

## UClothEditorMeshWeightMapPaintToolActions::Multiply

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 269 · function

```
void UClothEditorMeshWeightMapPaintToolActions::Multiply()
```

Передаёт управление PostAction с аргументами EClothEditorWeightMapPaintToolActions::Multiply. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает PostAction(EClothEditorWeightMapPaintToolActions::Multiply)
```

<a id="sym-118432"></a>

## UClothEditorUpdateWeightMapProperties::PostEditChangeProperty

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 291 · prototype

```
UE_API void UClothEditorUpdateWeightMapProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0119.md#sym-118308)

<a id="sym-118433"></a>

## UClothEditorMeshWeightMapPaintToolShowHideProperties::Initialize

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 303 · function

```
void UClothEditorMeshWeightMapPaintToolShowHideProperties::Initialize(UClothEditorWeightMapPaintTool * ParentToolIn)
```

Выполняет присваивание ParentTool из ParentToolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–303

```
303 Записывает в ParentTool значение ParentToolIn
```

<a id="sym-118434"></a>

## UClothEditorMeshWeightMapPaintToolShowHideProperties::PostAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 304 · prototype

```
UE_API void UClothEditorMeshWeightMapPaintToolShowHideProperties::PostAction(EClothEditorWeightMapPaintToolActions Action)
```

[Разбор связанной реализации](symbols-0119.md#sym-118309)

<a id="sym-118435"></a>

## UClothEditorMeshWeightMapPaintToolShowHideProperties::ShowAll

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 312 · function

```
void UClothEditorMeshWeightMapPaintToolShowHideProperties::ShowAll()
```

Передаёт управление PostAction с аргументами EClothEditorWeightMapPaintToolActions::ClearHiddenTriangles. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает PostAction(EClothEditorWeightMapPaintToolActions::ClearHiddenTriangles)
```

<a id="sym-118436"></a>

## UClothEditorWeightMapPaintTool::RegisterActions

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 328 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::RegisterActions(FInteractiveToolActionSet & ActionSet)
```

[Разбор связанной реализации](symbols-0119.md#sym-118343)

<a id="sym-118437"></a>

## UClothEditorWeightMapPaintTool::Setup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 330 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::Setup()
```

[Разбор связанной реализации](symbols-0119.md#sym-118313)

<a id="sym-118438"></a>

## UClothEditorWeightMapPaintTool::Shutdown

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 331 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::Shutdown(EToolShutdownType ShutdownType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118341)

<a id="sym-118439"></a>

## UClothEditorWeightMapPaintTool::DrawHUD

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 332 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0119.md#sym-118387)

<a id="sym-118440"></a>

## UClothEditorWeightMapPaintTool::Render

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 333 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-0119.md#sym-118388)

<a id="sym-118441"></a>

## UClothEditorWeightMapPaintTool::UpdateMaterialMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 334 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateMaterialMode(EMeshEditingMaterialModes MaterialMode)
```

[Разбор связанной реализации](symbols-0119.md#sym-118389)

<a id="sym-118442"></a>

## UClothEditorWeightMapPaintTool::OnTick

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 336 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0119.md#sym-118390)

<a id="sym-118443"></a>

## UClothEditorWeightMapPaintTool::HasCancel

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 338 · function

```
bool UClothEditorWeightMapPaintTool::HasCancel() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 338–338

```
338 Возвращает true
```

<a id="sym-118444"></a>

## UClothEditorWeightMapPaintTool::HasAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 339 · function

```
bool UClothEditorWeightMapPaintTool::HasAccept() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 339–339

```
339 Возвращает true
```

<a id="sym-118445"></a>

## UClothEditorWeightMapPaintTool::CanAccept

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 340 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::CanAccept() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118394)

<a id="sym-118446"></a>

## UClothEditorWeightMapPaintTool::OnUpdateHover

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 342 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-0119.md#sym-118386)

<a id="sym-118447"></a>

## UClothEditorWeightMapPaintTool::OnPropertyModified

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 344 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnPropertyModified(UObject * PropertySet,FProperty * Property)
```

[Разбор связанной реализации](symbols-0119.md#sym-118348)

<a id="sym-118448"></a>

## UClothEditorWeightMapPaintTool::IsInBrushSubMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 346 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::IsInBrushSubMode() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118353)

<a id="sym-118449"></a>

## UClothEditorWeightMapPaintTool::CommitResult

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 348 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::CommitResult(UBaseDynamicMeshComponent * Component,bool bModifiedTopology)
```

[Разбор связанной реализации](symbols-0119.md#sym-118342)

<a id="sym-118450"></a>

## UClothEditorWeightMapPaintTool::SetDataflowContextObject

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 350 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::SetDataflowContextObject(TObjectPtr<UDataflowContextObject> InDataflowContextObject)
```

[Разбор связанной реализации](symbols-0119.md#sym-118340)

<a id="sym-118451"></a>

## UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 352 · prototype

```
void UClothEditorWeightMapPaintTool::SetupBrushEditBehaviorSetup(ULocalTwoAxisPropertyEditInputBehavior & OutBehavior)
```

[Разбор связанной реализации](symbols-0119.md#sym-118310)

<a id="sym-118452"></a>

## UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 357 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::InitializeSculptMeshFromTarget()
```

[Разбор связанной реализации](symbols-0119.md#sym-118327)

Комментарий исходника

```
Initialization support
```

<a id="sym-118453"></a>

## UClothEditorWeightMapPaintTool::UpdateShowHideProperties

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 358 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateShowHideProperties()
```

[Разбор связанной реализации](symbols-0119.md#sym-118332)

<a id="sym-118454"></a>

## UClothEditorWeightMapPaintTool::PostSetupCheck

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 361 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::PostSetupCheck() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118334)

Комментарий исходника

```
Make sure things are set up correctly after initialization or re-initialization
```

<a id="sym-118455"></a>

## UClothEditorWeightMapPaintTool::FloodFillCurrentWeightAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 381 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::FloodFillCurrentWeightAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118396)

<a id="sym-118456"></a>

## UClothEditorWeightMapPaintTool::ClearAllWeightsAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 382 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::ClearAllWeightsAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118397)

<a id="sym-118457"></a>

## UClothEditorWeightMapPaintTool::InvertWeightsAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 383 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::InvertWeightsAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118398)

<a id="sym-118458"></a>

## UClothEditorWeightMapPaintTool::MultiplyWeightsAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 384 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::MultiplyWeightsAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118399)

<a id="sym-118459"></a>

## UClothEditorWeightMapPaintTool::ClearHiddenAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 385 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::ClearHiddenAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118400)

<a id="sym-118460"></a>

## UClothEditorWeightMapPaintTool::SetVerticesToWeightMap

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 388 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::SetVerticesToWeightMap(const TSet<int32> & Vertices,double WeightValue,bool bIsErase)
```

[Разбор связанной реализации](symbols-0119.md#sym-118375)

<a id="sym-118461"></a>

## UClothEditorWeightMapPaintTool::HaveVisibilityFilter

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 390 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::HaveVisibilityFilter() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118376)

<a id="sym-118462"></a>

## UClothEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 391 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::ApplyVisibilityFilter(const TArray<int32> & Vertices,TArray<int32> & VisibleVertices)
```

[Разбор связанной реализации](symbols-0119.md#sym-118378)

<a id="sym-118463"></a>

## UClothEditorWeightMapPaintTool::ApplyVisibilityFilter

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 392 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::ApplyVisibilityFilter(TSet<int32> & Triangles,TArray<int32> & ROIBuffer,TArray<int32> & OutputBuffer)
```

[Разбор связанной реализации](symbols-0119.md#sym-118377)

<a id="sym-118464"></a>

## UClothEditorWeightMapPaintTool::IncreaseBrushRadiusAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 395 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::IncreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118349)

Комментарий исходника

```
we override these so we can update the separate BrushSize property added for this tool
```

<a id="sym-118465"></a>

## UClothEditorWeightMapPaintTool::DecreaseBrushRadiusAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 396 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::DecreaseBrushRadiusAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118350)

<a id="sym-118466"></a>

## UClothEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 397 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::IncreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118351)

<a id="sym-118467"></a>

## UClothEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 398 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::DecreaseBrushRadiusSmallStepAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118352)

<a id="sym-118468"></a>

## UClothEditorWeightMapPaintTool::GetSculptMeshComponent

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 402 · function

```
UBaseDynamicMeshComponent * UClothEditorWeightMapPaintTool::GetSculptMeshComponent()
```

AST · строки 402–402

```
402 Возвращает DynamicMeshComponent
```

<a id="sym-118469"></a>

## UClothEditorWeightMapPaintTool::GetBaseMesh

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 403 · function

```
FDynamicMesh3 * UClothEditorWeightMapPaintTool::GetBaseMesh()
```

AST · строки 403–403

```
403 Вызывает check(false)
403 Возвращает nullptr
```

<a id="sym-118470"></a>

## UClothEditorWeightMapPaintTool::GetBaseMesh

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 404 · function

```
const FDynamicMesh3 * UClothEditorWeightMapPaintTool::GetBaseMesh() const
```

AST · строки 404–404

```
404 Вызывает check(false)
404 Возвращает nullptr
```

<a id="sym-118471"></a>

## UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 406 · prototype

```
UE_API int32 UClothEditorWeightMapPaintTool::FindHitSculptMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118380)

<a id="sym-118472"></a>

## UClothEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 407 · prototype

```
UE_API int32 UClothEditorWeightMapPaintTool::FindHitTargetMeshTriangleConst(const FRay3d & LocalRay) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118383)

<a id="sym-118473"></a>

## UClothEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 408 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateHitSculptMeshTriangle(int32 TriangleID,const FRay3d & LocalRay)
```

[Разбор связанной реализации](symbols-0119.md#sym-118384)

<a id="sym-118474"></a>

## UClothEditorWeightMapPaintTool::OnBeginStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 411 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnBeginStroke(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0119.md#sym-118354)

<a id="sym-118475"></a>

## UClothEditorWeightMapPaintTool::OnCancelStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 412 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnCancelStroke()
```

[Разбор связанной реализации](symbols-0119.md#sym-118356)

<a id="sym-118476"></a>

## UClothEditorWeightMapPaintTool::OnEndStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 413 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnEndStroke()
```

[Разбор связанной реализации](symbols-0119.md#sym-118355)

<a id="sym-118477"></a>

## UClothEditorWeightMapPaintTool::GetActiveBrushOp

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 415 · prototype

```
UE_API TUniquePtr<FMeshSculptBrushOp> & UClothEditorWeightMapPaintTool::GetActiveBrushOp()
```

[Разбор связанной реализации](symbols-0119.md#sym-118347)

<a id="sym-118478"></a>

## UClothEditorWeightMapPaintTool::SharesBrushPropertiesChanges

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 417 · function

```
bool UClothEditorWeightMapPaintTool::SharesBrushPropertiesChanges() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–417

```
417 Возвращает false
```

<a id="sym-118479"></a>

## UClothEditorWeightMapPaintTool::InitializeBrushSizeRange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 419 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::InitializeBrushSizeRange(const UE::Geometry::FAxisAlignedBox3d & TargetBounds)
```

[Разбор связанной реализации](symbols-0119.md#sym-118335)

<a id="sym-118480"></a>

## UClothEditorWeightMapPaintTool::NextBrushModeAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 421 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::NextBrushModeAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118336)

<a id="sym-118481"></a>

## UClothEditorWeightMapPaintTool::PreviousBrushModeAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 422 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::PreviousBrushModeAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118337)

<a id="sym-118482"></a>

## UClothEditorWeightMapPaintTool::IncreaseBrushSpeedAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 425 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::IncreaseBrushSpeedAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118338)

Комментарий исходника

```
Note: these will actually modify the brush's Attribute Value since we don't use Speed in our brush
```

<a id="sym-118483"></a>

## UClothEditorWeightMapPaintTool::DecreaseBrushSpeedAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 426 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::DecreaseBrushSpeedAction()
```

[Разбор связанной реализации](symbols-0119.md#sym-118339)

<a id="sym-118484"></a>

## UClothEditorWeightMapPaintTool::RequestAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 438 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::RequestAction(EClothEditorWeightMapPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118422)

<a id="sym-118485"></a>

## UClothEditorWeightMapPaintTool::ApplyAction

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 449 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::ApplyAction(EClothEditorWeightMapPaintToolActions ActionType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118423)

<a id="sym-118486"></a>

## UClothEditorWeightMapPaintTool::OnPolyLassoFinished

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 461 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnPolyLassoFinished(const FCameraPolyLasso & Lasso,bool bCanceled)
```

[Разбор связанной реализации](symbols-0119.md#sym-118370)

<a id="sym-118487"></a>

## UClothEditorWeightMapPaintTool::ComputeGradient

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 479 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::ComputeGradient()
```

[Разбор связанной реализации](symbols-0119.md#sym-118373)

<a id="sym-118488"></a>

## UClothEditorWeightMapPaintTool::OnSelectionModified

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 480 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnSelectionModified()
```

[Разбор связанной реализации](symbols-0119.md#sym-118374)

<a id="sym-118489"></a>

## UClothEditorWeightMapPaintTool::OnDynamicMeshComponentChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 523 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::OnDynamicMeshComponentChanged(UDynamicMeshComponent * Component,const FMeshVertexChange * Change,bool bRevert)
```

[Разбор связанной реализации](symbols-0119.md#sym-118411)

Комментарий исходника

```
realtime visualization
```

<a id="sym-118490"></a>

## UClothEditorWeightMapPaintTool::GetCurrentWeightValue

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 529 · prototype

```
UE_API double UClothEditorWeightMapPaintTool::GetCurrentWeightValue(int32 VertexId) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118415)

<a id="sym-118491"></a>

## UClothEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 530 · prototype

```
UE_API double UClothEditorWeightMapPaintTool::GetCurrentWeightValueUnderBrush() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118416)

<a id="sym-118492"></a>

## UClothEditorWeightMapPaintTool::GetBrushNearestVertex

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 532 · prototype

```
UE_API int32 UClothEditorWeightMapPaintTool::GetBrushNearestVertex() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118417)

<a id="sym-118493"></a>

## UClothEditorWeightMapPaintTool::GetBrushNearestVertexAccurate

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 533 · prototype

```
UE_API int32 UClothEditorWeightMapPaintTool::GetBrushNearestVertexAccurate() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118418)

<a id="sym-118494"></a>

## UClothEditorWeightMapPaintTool::GetCurrentWeightMap

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 535 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::GetCurrentWeightMap(TArray<float> & OutWeights) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118419)

<a id="sym-118495"></a>

## UClothEditorWeightMapPaintTool::UpdateSubToolType

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 537 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateSubToolType(EClothEditorWeightMapPaintInteractionType NewType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118420)

<a id="sym-118496"></a>

## UClothEditorWeightMapPaintTool::UpdateBrushType

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 539 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateBrushType(EClothEditorWeightMapPaintBrushType BrushType)
```

[Разбор связанной реализации](symbols-0119.md#sym-118421)

<a id="sym-118497"></a>

## UClothEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 544 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::WaitForPendingUndoRedoUpdate()
```

[Разбор связанной реализации](symbols-0119.md#sym-118410)

<a id="sym-118498"></a>

## UClothEditorWeightMapPaintTool::UpdateROI

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 551 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateROI(const FSculptBrushStamp & CurrentStamp)
```

[Разбор связанной реализации](symbols-0119.md#sym-118357)

<a id="sym-118499"></a>

## UClothEditorWeightMapPaintTool::UpdateStampPosition

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 555 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::UpdateStampPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0119.md#sym-118362)

<a id="sym-118500"></a>

## UClothEditorWeightMapPaintTool::ApplyStamp

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 556 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::ApplyStamp()
```

[Разбор связанной реализации](symbols-0119.md#sym-118363)

<a id="sym-118501"></a>

## UClothEditorWeightMapPaintTool::UpdateBrushPosition

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 560 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::UpdateBrushPosition(const FRay & WorldRay)
```

[Разбор связанной реализации](symbols-0119.md#sym-118385)

<a id="sym-118502"></a>

## UClothEditorWeightMapPaintTool::GetInEraseStroke

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 562 · function

```
bool UClothEditorWeightMapPaintTool::GetInEraseStroke()
```

Возвращает результат GetInSmoothingStroke без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–566

```
565 Возвращает GetInSmoothingStroke()
```

<a id="sym-118503"></a>

## UClothEditorWeightMapPaintTool::SyncMeshWithWeightBuffer

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 573 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::SyncMeshWithWeightBuffer(FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0119.md#sym-118364)

<a id="sym-118504"></a>

## UClothEditorWeightMapPaintTool::SyncWeightBufferWithMesh

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 574 · prototype

```
UE_API bool UClothEditorWeightMapPaintTool::SyncWeightBufferWithMesh(const FDynamicMesh3 * Mesh)
```

[Разбор связанной реализации](symbols-0119.md#sym-118365)

<a id="sym-118505"></a>

## UClothEditorWeightMapPaintTool::FNodeBufferWeightChange::ToString

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 582 · function

```
FString UClothEditorWeightMapPaintTool::FNodeBufferWeightChange::ToString() const
```

AST · строки 582–585

```
584 Возвращает FString(TEXT("Cloth Vertex Scalar Weight Change"))
```

<a id="sym-118506"></a>

## UClothEditorWeightMapPaintTool::BeginChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 588 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::BeginChange()
```

[Разбор связанной реализации](symbols-0119.md#sym-118404)

<a id="sym-118507"></a>

## UClothEditorWeightMapPaintTool::EndChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 589 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::EndChange()
```

[Разбор связанной реализации](symbols-0119.md#sym-118405)

<a id="sym-118508"></a>

## UClothEditorWeightMapPaintTool::MeshIndexToNodeIndex

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 594 · prototype

```
UE_API int32 UClothEditorWeightMapPaintTool::MeshIndexToNodeIndex(int32 MeshVertexIndex) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118402)

Комментарий исходника

```
The corresponding FChaosClothAssetWeightMapNode has a buffer of scalar weights. Depending on bHaveDynamicMeshToWeightConversion, the
indexing of this buffer might be different than the mesh vertex indexing. This function returns the corresponding index in the node buffer for
a given mesh vertex index.
```

<a id="sym-118509"></a>

## UClothEditorWeightMapPaintTool::UpdateMapValuesFromNodeValues

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 597 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateMapValuesFromNodeValues(const TArray<int32> & Indices,const TArray<float> & Values)
```

[Разбор связанной реализации](symbols-0119.md#sym-118403)

Комментарий исходника

```
Update the active weight map attribute from the map of indices/values. The inputs are given in "node buffer format" (see function above).
```

<a id="sym-118510"></a>

## UClothEditorWeightMapPaintTool::GetColorForWeightValue

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 600 · prototype

```
UE_API FColor UClothEditorWeightMapPaintTool::GetColorForWeightValue(double WeightValue)
```

[Разбор связанной реализации](symbols-0119.md#sym-118395)

<a id="sym-118511"></a>

## UClothEditorWeightMapPaintTool::PrecomputeFilterData

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 605 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::PrecomputeFilterData()
```

[Разбор связанной реализации](symbols-0119.md#sym-118412)

<a id="sym-118512"></a>

## UClothEditorWeightMapPaintTool::ShowWorkPlane

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 613 · function

```
bool UClothEditorWeightMapPaintTool::ShowWorkPlane() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 613–613

```
613 Возвращает false
```

<a id="sym-118513"></a>

## UClothEditorWeightMapPaintTool::NotifyTargetChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 616 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::NotifyTargetChanged()
```

[Разбор связанной реализации](symbols-0119.md#sym-118333)

<a id="sym-118514"></a>

## UClothEditorWeightMapPaintTool::UpdateSelectedNode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 624 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateSelectedNode()
```

[Разбор связанной реализации](symbols-0119.md#sym-118401)

<a id="sym-118515"></a>

## UClothEditorWeightMapPaintTool::UpdateVertexColorOverlay

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Private/ChaosClothAsset/ClothWeightMapPaintTool.h, строка 626 · prototype

```
UE_API void UClothEditorWeightMapPaintTool::UpdateVertexColorOverlay(const TSet<int> * TrianglesToUpdate=nullptr)
```

[Разбор связанной реализации](symbols-0119.md#sym-118424)

<a id="sym-118516"></a>

## UClothEditorContextObject::Init

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 29 · prototype

```
void UClothEditorContextObject::Init(TWeakPtr<SDataflowGraphEditor> DataflowGraphEditor,TWeakPtr<UE::Dataflow::FEngineContext> DataflowContext,UE::Chaos::ClothAsset::EClothPatternVertexType InConstructionViewMode,TWeakPtr<FManagedArrayCollection> SelectedClothCollection,bool bInUsingInputCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118154)

<a id="sym-118517"></a>

## UClothEditorContextObject::Init

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 32 · function

```
void UClothEditorContextObject::Init(TWeakPtr<SDataflowGraphEditor> InDataflowGraphEditor,UE::Chaos::ClothAsset::EClothPatternVertexType InConstructionViewMode,TWeakPtr<FManagedArrayCollection> InSelectedClothCollection,TWeakPtr<FManagedArrayCollection> InSelectedInputClothCollection=nullptr)
```

Передаёт управление Init с аргументами InDataflowGraphEditor, nullptr, InConstructionViewMode, InSelectedClothCollection, false. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Init(InDataflowGraphEditor, nullptr, InConstructionViewMode, InSelectedClothCollection, false)
```

<a id="sym-118518"></a>

## UClothEditorContextObject::GetSingleSelectedNodeOfType

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 41 · function

```
NodeType * UClothEditorContextObject::GetSingleSelectedNodeOfType() const
```

AST · строки 41–58

```
43 Объявляет — const TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowGraphEditor.Pin();
45 Если (UEdGraphNode* const SingleSelectedNode = GraphEditor->GetSingleSelectedNode())
47   Объявляет — UDataflowEdNode* const SelectedDataflowEdNode = CastChecked<UDataflowEdNode>(SingleSelectedNode);
48   Если (const TSharedPtr<FDataflowNode> DataflowNode = SelectedDataflowEdNode->GetDataflowNode())
50     Если (NodeType* const NodeTypeNode = DataflowNode->AsType<NodeType>())
52       Возвращает NodeTypeNode
57 Возвращает nullptr
```

<a id="sym-118519"></a>

## UClothEditorContextObject::GetDataflowContext

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 60 · function

```
TWeakPtr<UE::Dataflow::FEngineContext> UClothEditorContextObject::GetDataflowContext() const
```

AST · строки 60–63

```
62 Возвращает DataflowContext
```

<a id="sym-118520"></a>

## UClothEditorContextObject::SetDataflowContext

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 65 · function

```
void UClothEditorContextObject::SetDataflowContext(TWeakPtr<UE::Dataflow::FEngineContext> InDataflowContext)
```

Выполняет присваивание DataflowContext из InDataflowContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–68

```
67 Записывает в DataflowContext значение InDataflowContext
```

<a id="sym-118521"></a>

## UClothEditorContextObject::GetDataflowAsset

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 70 · function

```
UDataflow * UClothEditorContextObject::GetDataflowAsset() const
```

AST · строки 70–83

```
72 Если (const TSharedPtr<SDataflowGraphEditor> GraphEditor = DataflowGraphEditor.Pin())
74   Если (UEdGraph* const EdGraph = GraphEditor->GetCurrentGraph())
76     Если (UDataflow* const Dataflow = Cast<UDataflow>(EdGraph))
78       Возвращает Dataflow
82 Возвращает nullptr
```

<a id="sym-118522"></a>

## UClothEditorContextObject::SetClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 85 · prototype

```
void UClothEditorContextObject::SetClothCollection(UE::Chaos::ClothAsset::EClothPatternVertexType ViewMode,TWeakPtr<FManagedArrayCollection> ClothCollection,bool bInUsingInputCollection)
```

[Разбор связанной реализации](symbols-0119.md#sym-118155)

<a id="sym-118523"></a>

## UClothEditorContextObject::SetClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 88 · function

```
void UClothEditorContextObject::SetClothCollection(UE::Chaos::ClothAsset::EClothPatternVertexType ViewMode,TWeakPtr<FManagedArrayCollection> ClothCollection,TWeakPtr<FManagedArrayCollection> InputClothCollection=nullptr)
```

Передаёт управление SetClothCollection с аргументами ViewMode, ClothCollection, false. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает SetClothCollection(ViewMode, ClothCollection, false)
```

<a id="sym-118524"></a>

## UClothEditorContextObject::GetSelectedClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 93 · function

```
const TWeakPtr<const FManagedArrayCollection> UClothEditorContextObject::GetSelectedClothCollection() const
```

AST · строки 93–93

```
93 Возвращает SelectedClothCollection
```

<a id="sym-118525"></a>

## UClothEditorContextObject::GetSelectedInputClothCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 95 · function

```
const TWeakPtr<const FManagedArrayCollection> UClothEditorContextObject::GetSelectedInputClothCollection() const
```

AST · строки 95–95

```
95 Возвращает SelectedClothCollection
```

<a id="sym-118526"></a>

## UClothEditorContextObject::GetConstructionViewMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 96 · function

```
UE::Chaos::ClothAsset::EClothPatternVertexType UClothEditorContextObject::GetConstructionViewMode() const
```

AST · строки 96–96

```
96 Возвращает ConstructionViewMode
```

<a id="sym-118527"></a>

## UClothEditorContextObject::IsUsingInputCollection

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorContextObject.h, строка 97 · function

```
bool UClothEditorContextObject::IsUsingInputCollection() const
```

AST · строки 97–97

```
97 Возвращает bUsingInputCollection
```

<a id="sym-118528"></a>

## IChaosClothAssetEditorToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 42 · function

```
void IChaosClothAssetEditorToolBuilder::GetSupportedViewModes(TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

Границы Ctags · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-118529"></a>

## IChaosClothAssetEditorToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 45 · prototype

```
void IChaosClothAssetEditorToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118530"></a>

## IChaosClothAssetEditorToolBuilder::CanSetConstructionViewWireframeActive

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 48 · function

```
bool IChaosClothAssetEditorToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-118531"></a>

## UClothEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 60 · prototype

```
UE_API void UClothEditorWeightMapPaintToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118156)

Комментарий исходника

```
IDataflowEditorToolBuilder
```

<a id="sym-118532"></a>

## UClothEditorWeightMapPaintToolBuilder::CanSceneStateChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 61 · prototype

```
UE_API bool UClothEditorWeightMapPaintToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118157)

<a id="sym-118533"></a>

## UClothEditorWeightMapPaintToolBuilder::SceneStateChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 62 · prototype

```
UE_API void UClothEditorWeightMapPaintToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-0119.md#sym-118158)

<a id="sym-118534"></a>

## UClothEditorWeightMapPaintToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 65 · prototype

```
UE_API void UClothEditorWeightMapPaintToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118159)

Комментарий исходника

```
IChaosClothAssetEditorToolBuilder
```

<a id="sym-118535"></a>

## UClothEditorWeightMapPaintToolBuilder::CanSetConstructionViewWireframeActive

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 66 · function

```
bool UClothEditorWeightMapPaintToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 66–66

```
66 Возвращает false
```

<a id="sym-118536"></a>

## UClothEditorWeightMapPaintToolBuilder::CanBuildTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 69 · prototype

```
UE_API bool UClothEditorWeightMapPaintToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118160)

Комментарий исходника

```
UMeshSurfacePointMeshEditingToolBuilder
```

<a id="sym-118537"></a>

## UClothEditorWeightMapPaintToolBuilder::CreateNewTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 71 · prototype

```
UE_API UMeshSurfacePointTool * UClothEditorWeightMapPaintToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118161)

<a id="sym-118538"></a>

## UClothMeshSelectionToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 80 · function

```
void UClothMeshSelectionToolBuilder::GetSupportedViewModes(TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

Границы Ctags · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-118539"></a>

## UClothMeshSelectionToolBuilder::GetSupportedConstructionViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 85 · prototype

```
UE_API void UClothMeshSelectionToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118162)

Комментарий исходника

```
IDataflowEditorToolBuilder
```

<a id="sym-118540"></a>

## UClothMeshSelectionToolBuilder::CanSceneStateChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 86 · prototype

```
UE_API bool UClothMeshSelectionToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118163)

<a id="sym-118541"></a>

## UClothMeshSelectionToolBuilder::SceneStateChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 87 · prototype

```
UE_API void UClothMeshSelectionToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-0119.md#sym-118164)

<a id="sym-118542"></a>

## UClothMeshSelectionToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 90 · prototype

```
UE_API void UClothMeshSelectionToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118165)

Комментарий исходника

```
IChaosClothAssetEditorToolBuilder
```

<a id="sym-118543"></a>

## UClothMeshSelectionToolBuilder::CanSetConstructionViewWireframeActive

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 91 · function

```
bool UClothMeshSelectionToolBuilder::CanSetConstructionViewWireframeActive() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-118544"></a>

## UClothMeshSelectionToolBuilder::CanBuildTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 94 · prototype

```
UE_API bool UClothMeshSelectionToolBuilder::CanBuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118167)

Комментарий исходника

```
UInteractiveToolWithToolTargetsBuilder
```

<a id="sym-118545"></a>

## UClothMeshSelectionToolBuilder::BuildTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 95 · prototype

```
UE_API UInteractiveTool * UClothMeshSelectionToolBuilder::BuildTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118168)

<a id="sym-118546"></a>

## UClothMeshSelectionToolBuilder::GetTargetRequirements

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 96 · prototype

```
UE_API const FToolTargetTypeRequirements & UClothMeshSelectionToolBuilder::GetTargetRequirements() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118166)

<a id="sym-118547"></a>

## UClothTransferSkinWeightsToolBuilder::GetSupportedConstructionViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 107 · prototype

```
UE_API void UClothTransferSkinWeightsToolBuilder::GetSupportedConstructionViewModes(const UDataflowContextObject & ContextObject,TArray<const UE::Dataflow::IDataflowConstructionViewMode * > & Modes) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118169)

Комментарий исходника

```
IDataflowEditorToolBuilder
```

<a id="sym-118548"></a>

## UClothTransferSkinWeightsToolBuilder::CanSceneStateChange

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 108 · prototype

```
UE_API bool UClothTransferSkinWeightsToolBuilder::CanSceneStateChange(const UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118170)

<a id="sym-118549"></a>

## UClothTransferSkinWeightsToolBuilder::SceneStateChanged

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 109 · prototype

```
UE_API void UClothTransferSkinWeightsToolBuilder::SceneStateChanged(UInteractiveTool * ActiveTool,const FToolBuilderState & SceneState)
```

[Разбор связанной реализации](symbols-0119.md#sym-118171)

<a id="sym-118550"></a>

## UClothTransferSkinWeightsToolBuilder::GetSupportedViewModes

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 112 · prototype

```
UE_API void UClothTransferSkinWeightsToolBuilder::GetSupportedViewModes(const UDataflowContextObject & ContextObject,TArray<UE::Chaos::ClothAsset::EClothPatternVertexType> & Modes) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118172)

Комментарий исходника

```
IChaosClothAssetEditorToolBuilder
```

<a id="sym-118551"></a>

## UClothTransferSkinWeightsToolBuilder::CreateNewTool

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 115 · prototype

```
UE_API USingleSelectionMeshEditingTool * UClothTransferSkinWeightsToolBuilder::CreateNewTool(const FToolBuilderState & SceneState) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118173)

Комментарий исходника

```
USingleSelectionMeshEditingToolBuilder
```

<a id="sym-118552"></a>

## UE::Chaos::ClothAsset::GetClothEditorToolDefaultObjectList

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 122 · prototype

```
void UE::Chaos::ClothAsset::GetClothEditorToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

[Разбор связанной реализации](symbols-0119.md#sym-118174)

Комментарий исходника

```
Provide a list of Tool default objects for us in TInteractiveToolCommands::RegisterCommands()
```

<a id="sym-118553"></a>

## UE::Chaos::ClothAsset::DataflowViewModeToClothViewMode

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 125 · prototype

```
EClothPatternVertexType UE::Chaos::ClothAsset::DataflowViewModeToClothViewMode(const UE::Dataflow::IDataflowConstructionViewMode * DataflowViewMode)
```

[Разбор связанной реализации](symbols-0119.md#sym-118175)

Комментарий исходника

```
Mapping from Dataflow View Mode to Cloth View Mode. Input object must be one of FCloth2DSimViewMode, FCloth3DSimViewMode, or FClothRenderViewMode, defined in ClothDataflowViewModes.h
```

<a id="sym-118554"></a>

## UE::Chaos::ClothAsset::ClothViewModeToDataflowViewModeName

Plugins/ChaosClothAssetEditorCore/Source/ChaosClothAssetEditorTools/Public/ChaosClothAsset/ClothEditorToolBuilders.h, строка 128 · prototype

```
FName UE::Chaos::ClothAsset::ClothViewModeToDataflowViewModeName(EClothPatternVertexType ClothViewMode)
```

[Разбор связанной реализации](symbols-0119.md#sym-118176)

Комментарий исходника

```
Mapping from Cloth View Mode to Dataflow View Mode name. Ouptut will be one of "Cloth2DSimView", "Cloth3DSimView", or "ClothRenderView", as defined in ClothDataflowViewModes.cpp
```

<a id="sym-118555"></a>

## UE::Chaos::ClothAsset::Private::RegisterDataflowNodes

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetUsdDataflowNodesModule.cpp, строка 18 · function

```
void UE::Chaos::ClothAsset::Private::RegisterDataflowNodes()
```

AST с фрагментами · строки 18–25

```
20 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Cloth", FColorScheme::NodeHeader, FColorScheme::NodeBody)
21 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosClothAssetUSDImportNode_v3)
23 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-118556"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetUsdDataflowNodesModule::StartupModule

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetUsdDataflowNodesModule.cpp, строка 31 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetUsdDataflowNodesModule::StartupModule()
```

AST с фрагментами · строки 31–46

```
33 Объявляет — using namespace UE::Chaos::ClothAsset;
35 Вызывает Private::RegisterDataflowNodes()
37 Вызывает UE_DATAFLOW_REGISTER_CATEGORY_FORASSET_TYPE("Cloth", UChaosClothAsset)
40 Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
42   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.8, "This structure will be made private.") PropertyModule->RegisterCustomPropertyTypeLayout(FChaosClothAssetImportFilePath::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FImportFilePathCustomization::MakeInstance));
44   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-118557"></a>

## UE::Chaos::ClothAsset::FChaosClothAssetUsdDataflowNodesModule::ShutdownModule

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ChaosClothAssetUsdDataflowNodesModule.cpp, строка 48 · function

```
void UE::Chaos::ClothAsset::FChaosClothAssetUsdDataflowNodesModule::ShutdownModule()
```

AST с фрагментами · строки 48–60

```
51 Если (UObjectInitialized() && !IsEngineExitRequested())
53   Если (FPropertyEditorModule* const PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
55     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // UE_DEPRECATED(5.8, "This structure will be made private.") PropertyModule->UnregisterCustomPropertyTypeLayout(FChaosClothAssetImportFilePath::StaticStruct()->GetFName());
57     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-118558"></a>

## UE::Chaos::ClothAsset::Private::GetImportFilePath

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.cpp, строка 21 · function

```
const FChaosClothAssetImportFilePath * UE::Chaos::ClothAsset::Private::GetImportFilePath(const TSharedPtr<IPropertyHandle> & PropertyHandle)
```

AST · строки 21–39

```
23 Объявляет — const FChaosClothAssetImportFilePath* ImportFilePath = nullptr;
24 Если (PropertyHandle)
26   Если (const FStructProperty* const StructProperty = CastField<FStructProperty>(PropertyHandle->GetProperty()))
28     Если (StructProperty->Struct && StructProperty->Struct->IsChildOf(FChaosClothAssetImportFilePath::StaticStruct()))
30       Объявляет — void* Data;
31       Если (PropertyHandle->GetValueData(Data) == FPropertyAccess::Success)
33         Записывает в ImportFilePath значение reinterpret_cast<const FChaosClothAssetImportFilePath*>(Data)
38 Возвращает ImportFilePath
```

<a id="sym-118559"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::MakeInstance

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.cpp, строка 42 · function

```
TSharedRef<IPropertyTypeCustomization> UE::Chaos::ClothAsset::FImportFilePathCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FImportFilePathCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает MakeShareable(new FImportFilePathCustomization)
```

<a id="sym-118560"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::CustomizeHeader

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.cpp, строка 47 · function

```
void UE::Chaos::ClothAsset::FImportFilePathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–103

```
50 Записывает в DataflowGraphEditor значение SDataflowGraphEditor::GetSelectedGraphEditor()
52 Записывает в StructProperty значение StructPropertyHandle
53 Записывает в PathStringProperty значение StructPropertyHandle->GetChildHandle(TEXT("FilePath"))
56 Объявляет — FString FileTypeFilter;
58 Объявляет — const FString& MetaData = StructPropertyHandle->GetMetaData(TEXT("FilePathFilter"));
60 Записывает в bLongPackageName значение StructPropertyHandle->HasMetaData(TEXT("LongPackageName"))
61 Записывает в bRelativeToGameDir значение StructPropertyHandle->HasMetaData(TEXT("RelativeToGameDir"))
63 Если (MetaData.IsEmpty())
65   Записывает в FileTypeFilter значение TEXT("All files (*.*)|*.*")
67 Иначе
69   Если (MetaData.Contains(TEXT("|")))
71     Записывает в FileTypeFilter значение MetaData
73   Иначе
75     Записывает в FileTypeFilter значение FString::Printf(TEXT("%s files (*.%s)|*.%s"), *MetaData, *MetaData, *MetaData)
80 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250) .MaxDesiredWidth(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SFilePathPicker) .BrowseButtonImage(FAppStyle::GetBrush("PropertyWindow.Button_Ellipsis")) .BrowseButtonStyle(FAppStyle::Get(), "HoverHintOnly") .BrowseButtonToolTip(LOCTEXT("FileButtonToolTipText", "Choose a file from this computer")) .BrowseDirectory(FEditorDirectories::Get().GetLastDirectory(ELastDirectory::GENERIC_OPEN)) .BrowseTitle(LOCTEXT("PropertyEditorTitle", "File picker...")) .FilePath(this, &FImportFilePathCustomization::HandleFilePathPickerFilePath) .FileTypeFilter(FileTypeFilter) .OnPathPicked(this, &FImportFilePathCustomization::HandleFilePathPickerPathPicked) ] ]
```

<a id="sym-118561"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerFilePath

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.cpp, строка 106 · function

```
FString UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerFilePath() const
```

AST · строки 106–114

```
108 Объявляет — FString FilePath;
109 Если (PathStringProperty)
111   Вызывает PathStringProperty->GetValue(FilePath)
113 Возвращает FilePath
```

<a id="sym-118562"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerPathPicked

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.cpp, строка 116 · function

```
void UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

AST · строки 116–184

```
118 Объявляет — FString FinalPath = PickedPath;
119 Если (bLongPackageName)
121   Объявляет — FString LongPackageName;
122   Объявляет — FString StringFailureReason;
123   Если (FPackageName::TryConvertFilenameToLongPackageName(PickedPath, LongPackageName, &StringFailureReason) == false)
125     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(StringFailureReason))
127   Записывает в FinalPath значение LongPackageName
129 Иначе
129   Если (bRelativeToGameDir && !PickedPath.IsEmpty())
135     Объявляет — const FString ProjectDir = FPaths::ProjectDir();
136     Объявляет — const FString AbsoluteProjectDir = FPaths::ConvertRelativePathToFull(ProjectDir);
137     Объявляет — const FString AbsolutePickedPath = FPaths::ConvertRelativePathToFull(PickedPath);
141     Если (FPaths::FileExists(AbsolutePickedPath))
145       Если (AbsolutePickedPath.StartsWith(AbsoluteProjectDir))
147         Записывает в FinalPath значение AbsolutePickedPath.RightChop(AbsoluteProjectDir.Len())
149       Иначе
151         Записывает в FinalPath значение AbsolutePickedPath
154     Иначе
158       Записывает в FinalPath значение PickedPath
162 Если (PathStringProperty)
165   Объявляет — FString OldPath;
166   Вызывает PathStringProperty->GetValue(OldPath)
167   Если (OldPath != FinalPath)
169     Вызывает PathStringProperty->SetValue(FinalPath, EPropertyValueSetFlags::InteractiveChange)
170     Если (const FChaosClothAssetImportFilePath* const ImportFilePath = Private::GetImportFilePath(StructProperty))
173       Объявляет — const TSharedPtr<const SDataflowGraphEditor> DataflowGraphEditorPtr = DataflowGraphEditor.Pin();
174       Объявляет — const TSharedPtr<UE::Dataflow::FContext> Context = DataflowGraphEditorPtr ? DataflowGraphEditorPtr->GetDataflowContext() : TSharedPtr<UE::Dataflow::FContext>();
177       Объявляет — UE::Dataflow::FContextThreaded EmptyContext;
178       Вызывает ImportFilePath->Execute(Context.IsValid() ? *Context : EmptyContext)
180     Вызывает PathStringProperty->SetValue(FinalPath)
183 Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::GENERIC_OPEN, FPaths::GetPath(PickedPath))
```

<a id="sym-118563"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::MakeInstance

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::Chaos::ClothAsset::FImportFilePathCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0119.md#sym-118559)

<a id="sym-118564"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::CustomizeHeader

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.h, строка 22 · prototype

```
void UE::Chaos::ClothAsset::FImportFilePathCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0119.md#sym-118560)

<a id="sym-118565"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::CustomizeChildren

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.h, строка 23 · function

```
void UE::Chaos::ClothAsset::FImportFilePathCustomization::CustomizeChildren(TSharedRef<IPropertyHandle>,IDetailChildrenBuilder &,IPropertyTypeCustomizationUtils &)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-118566"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::OnClicked

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.h, строка 26 · prototype

```
FReply UE::Chaos::ClothAsset::FImportFilePathCustomization::OnClicked()
```

Реализация для этой записи пока не установлена.

<a id="sym-118567"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerFilePath

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.h, строка 28 · prototype

```
FString UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerFilePath() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118561)

<a id="sym-118568"></a>

## UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerPathPicked

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/ImportFilePathCustomization.h, строка 29 · prototype

```
void UE::Chaos::ClothAsset::FImportFilePathCustomization::HandleFilePathPickerPathPicked(const FString & PickedPath)
```

[Разбор связанной реализации](symbols-0119.md#sym-118562)

<a id="sym-118569"></a>

## UE::Chaos::ClothAsset::Private::GetAssetDependencies

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 81 · function

```
TArray<UObject * > UE::Chaos::ClothAsset::Private::GetAssetDependencies(const UObject * Asset)
```

AST · строки 81–105

```
83 Объявляет — constexpr bool bInRequireDirectOuter = true;
84 Объявляет — constexpr bool bShouldIgnoreArchetype = true;
85 Объявляет — constexpr bool bInSerializeRecursively = false;
86 Объявляет — constexpr bool bShouldIgnoreTransient = true;
87 Объявляет — constexpr UObject* LimitOuter = nullptr;
88 Объявляет — TArray<UObject*> References;
89 Объявляет — FReferenceFinder ReferenceFinder(References, LimitOuter, bInRequireDirectOuter, bShouldIgnoreArchetype, bInSerializeRecursively, bShouldIgnoreTransient);
90 Вызывает ReferenceFinder.FindReferences(const_cast<UObject*>(Asset))
92 Объявляет — TArray<UObject*> Dependencies;
93 Вызывает Dependencies.Reserve(References.Num())
94 Перебор — for (UObject* const Reference : References)
96   Объявляет — constexpr bool bEnginePluginIsAlsoEngine = true;
97   Если (FAssetData::IsUAsset(Reference) && FAssetData::IsTopLevelAsset(Reference) && !AssetViewUtils::IsEngineFolder(Reference->GetPackage()->GetName(), bEnginePluginIsAlsoEngine))
101     Вызывает Dependencies.Emplace(Reference)
104 Возвращает Dependencies
```

<a id="sym-118570"></a>

## UE::Chaos::ClothAsset::Private::GetImportedAssetDependencies

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 107 · function

```
TArray<TObjectPtr<UObject>> UE::Chaos::ClothAsset::Private::GetImportedAssetDependencies(const UObject * StaticMesh)
```

AST · строки 107–139

```
109 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
111 Объявляет — TSet<TObjectPtr<UObject>> ImportedAssets;
112 Если (StaticMesh)
114   Объявляет — TQueue<const UObject*> AssetsToVisit;
115   Вызывает AssetsToVisit.Enqueue(StaticMesh)
117   Объявляет — const UObject* VisitedAsset;
118   Цикл с условием — while (AssetsToVisit.Dequeue(VisitedAsset))
120     Объявляет — const FName VisitedAssetPackageName(VisitedAsset->GetPackage()->GetName());
121     Объявляет — const TArray<UObject*> AssetDependencies = GetAssetDependencies(VisitedAsset);
123     Вызывает UE_CLOGF(AssetDependencies.Num(), LogChaosClothAssetDataflowNodes, Verbose, "Dependencies for Object %ls - %ls:", *VisitedAsset->GetName(), *VisitedAssetPackageName.ToString())
124     Перебор — for (UObject* const AssetDependency : AssetDependencies)
126       Если (!ImportedAssets.Contains(AssetDependency))
129         Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, Verbose, "Found %ls", *AssetDependency->GetPackage()->GetName())
130         Вызывает ImportedAssets.Emplace(AssetDependency)
133         Вызывает AssetsToVisit.Enqueue(AssetDependency)
138 Возвращает ImportedAssets.Array()
```

<a id="sym-118571"></a>

## UE::Chaos::ClothAsset::Private::OverrideUsdImportMaterials

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 142 · function

```
void UE::Chaos::ClothAsset::Private::OverrideUsdImportMaterials(const TArray<FSoftObjectPath> & Materials,TArray<FSoftObjectPath> * SavedValues=nullptr)
```

AST · строки 142–158

```
144 Если (UUsdProjectSettings* UsdProjectSettings = GetMutableDefault<UUsdProjectSettings>())
146   Если (SavedValues)
148     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceMaterial)
149     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceTranslucentMaterial)
150     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceTwoSidedMaterial)
151     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceTranslucentTwoSidedMaterial)
153   Записывает в UsdProjectSettings->ReferencePreviewSurfaceMaterial значение Materials[0]
154   Записывает в UsdProjectSettings->ReferencePreviewSurfaceTranslucentMaterial значение Materials[1]
155   Записывает в UsdProjectSettings->ReferencePreviewSurfaceTwoSidedMaterial значение Materials[2]
156   Записывает в UsdProjectSettings->ReferencePreviewSurfaceTranslucentTwoSidedMaterial значение Materials[3]
```

<a id="sym-118572"></a>

## UE::Chaos::ClothAsset::Private::OverrideUsdImportMaterials_v2

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 159 · function

```
void UE::Chaos::ClothAsset::Private::OverrideUsdImportMaterials_v2(const TArray<FSoftObjectPath> & Materials,TArray<FSoftObjectPath> * SavedValues=nullptr)
```

AST · строки 159–177

```
161 Если (UUsdProjectSettings* UsdProjectSettings = GetMutableDefault<UUsdProjectSettings>())
163   Если (SavedValues)
165     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceMaterial)
166     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceTranslucentMaterial)
167     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceTwoSidedMaterial)
168     Вызывает SavedValues->Push(UsdProjectSettings->ReferencePreviewSurfaceTranslucentTwoSidedMaterial)
169     Вызывает SavedValues->Push(UsdProjectSettings->ReferenceDisplayColorMaterial)
171   Записывает в UsdProjectSettings->ReferencePreviewSurfaceMaterial значение Materials[0]
172   Записывает в UsdProjectSettings->ReferencePreviewSurfaceTranslucentMaterial значение Materials[1]
173   Записывает в UsdProjectSettings->ReferencePreviewSurfaceTwoSidedMaterial значение Materials[2]
174   Записывает в UsdProjectSettings->ReferencePreviewSurfaceTranslucentTwoSidedMaterial значение Materials[3]
175   Записывает в UsdProjectSettings->ReferenceDisplayColorMaterial значение Materials[4]
```

<a id="sym-118573"></a>

## UE::Chaos::ClothAsset::Private::ImportStaticMeshesFromUsdStage

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 179 · function

```
TArray<TObjectPtr<UObject>> UE::Chaos::ClothAsset::Private::ImportStaticMeshesFromUsdStage(const FUsdStage & UsdStage,const FString & UsdFilePath,const FString & PackagePath)
```

AST · строки 179–239

```
182 Объявляет — FUsdStageImportContext ImportContext;
184 Объявляет — const TObjectPtr<UUsdStageImportOptions>& ImportOptions = ImportContext.ImportOptions;
186 Вызывает check(ImportOptions)
188 Записывает в ImportOptions->bImportActors значение false
189 Записывает в ImportOptions->bImportGeometry значение true
190 Записывает в ImportOptions->bImportSkeletalAnimations значение false
191 Записывает в ImportOptions->bImportLevelSequences значение false
192 Записывает в ImportOptions->bImportMaterials значение true
193 Записывает в ImportOptions->bImportGroomAssets значение false
194 Записывает в ImportOptions->bImportOnlyUsedMaterials значение true
196 Записывает в ImportOptions->PrimsToImport значение TArray<FString>{ TEXT("/") }
198 Записывает в ImportOptions->PurposesToImport значение (int32)(EUsdPurpose::Render | EUsdPurpose::Guide)
199 Записывает в ImportOptions->NaniteTriangleThreshold значение TNumericLimits<int32>::Max()
200 Записывает в ImportOptions->RenderContextToImport значение NAME_None
201 Записывает в ImportOptions->MaterialPurpose значение NAME_None
202 Записывает в ImportOptions->RootMotionHandling значение EUsdRootMotionHandling::NoAdditionalRootMotion
203 Записывает в ImportOptions->SubdivisionLevel значение 0
204 Записывает в ImportOptions->bOverrideStageOptions значение false
205 Записывает в ImportOptions->bImportAtSpecificTimeCode значение false
206 Записывает в ImportOptions->ImportTimeCode значение 0.f
208 Записывает в ImportOptions->GroomInterpolationSettings значение TArray<FHairGroupsInterpolation>()
210 Записывает в ImportOptions->ExistingActorPolicy значение EReplaceActorPolicy::Replace
211 Записывает в ImportOptions->ExistingAssetPolicy значение EReplaceAssetPolicy::Replace
213 Записывает в ImportOptions->bPrimPathFolderStructure значение false
214 Записывает в ImportOptions->KindsToCollapse значение (int32)EUsdDefaultKind::Component
215 Записывает в ImportOptions->bMergeIdenticalMaterialSlots значение true
216 Записывает в ImportOptions->bInterpretLODs значение false
219 Объявляет — constexpr bool bIsAutomated = true;
220 Объявляет — constexpr bool bIsReimport = false;
221 Объявляет — constexpr bool bAllowActorImport = false;
223 Записывает в ImportContext.Stage значение UsdStage
224 Вызывает ImportContext.Init(TEXT(""), UsdFilePath, PackagePath, RF_NoFlags, bIsAutomated, bIsReimport, bAllowActorImport)
226 Объявляет — TArray<FSoftObjectPath> OriginalUsdMaterials;
230 Вызывает OverrideUsdImportMaterials_v2(UsdClothOverrideMaterials_v2, &OriginalUsdMaterials)
232 Объявляет — UUsdStageImporter UsdStageImporter;
233 Вызывает UsdStageImporter.ImportFromFile(ImportContext)
236 Вызывает OverrideUsdImportMaterials_v2(OriginalUsdMaterials)
238 Возвращает ImportContext.ImportedAssets
```

<a id="sym-118574"></a>

## UE::Chaos::ClothAsset::Private::FindImportedStaticMesh

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 241 · function

```
TObjectPtr<UStaticMesh> UE::Chaos::ClothAsset::Private::FindImportedStaticMesh(const TArrayView<TObjectPtr<UObject>> ImportedAssets,const FString & MeshPrimPath)
```

AST · строки 241–258

```
243 Перебор — for (TObjectPtr<UObject>& ImportedAsset : ImportedAssets)
245   Если (const TObjectPtr<UStaticMesh> ImportedStaticMesh = Cast<UStaticMesh>(ImportedAsset))
247     Если (const UUsdMeshAssetUserData* const AssetUserData = Cast<UUsdMeshAssetUserData>( ImportedStaticMesh->GetAssetUserDataOfClass(UUsdMeshAssetUserData::StaticClass())))
250       Если (AssetUserData->PrimPaths.Find(MeshPrimPath) != INDEX_NONE)
252         Возвращает ImportedStaticMesh
257 Возвращает nullptr
```

<a id="sym-118575"></a>

## UE::Chaos::ClothAsset::Private::FindAPIPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 260 · function

```
FUsdPrim UE::Chaos::ClothAsset::Private::FindAPIPrim(const FUsdPrim & RootPrim,const FName APIName)
```

AST · строки 260–270

```
262 Перебор — for (FUsdPrim& ChildPrim : RootPrim.GetChildren())
264   Если (ChildPrim.HasAPI(APIName))
266     Возвращает ChildPrim
269 Возвращает FUsdPrim()
```

<a id="sym-118576"></a>

## UE::Chaos::ClothAsset::Private::RemoveMaterialOpacity

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 272 · function

```
bool UE::Chaos::ClothAsset::Private::RemoveMaterialOpacity(const FUsdPrim & Prim)
```

AST · строки 272–298

```
274 Объявляет — bool bHasOpacity = false;
275 Перебор — for (const FUsdPrim& ChildPrim : Prim.GetChildren())
277   Если (ChildPrim.IsA(TEXT("Material")))
279     Перебор — for (const FUsdPrim& GrandChildPrim : ChildPrim.GetChildren())
281       Если (GrandChildPrim.IsA(TEXT("Shader")))
283         Если (const FUsdAttribute OpacityAttr = GrandChildPrim.GetAttribute(TEXT("inputs:opacity")))
285           Вызывает OpacityAttr.ClearConnections()
286           Вызывает OpacityAttr.Clear()
287           Записывает в bHasOpacity значение true
292   Иначе
294     Записывает в bHasOpacity значение RemoveMaterialOpacity(ChildPrim) || bHasOpacity
297 Возвращает bHasOpacity
```

<a id="sym-118577"></a>

## UE::Chaos::ClothAsset::Private::FindSimMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 300 · function

```
FUsdPrim UE::Chaos::ClothAsset::Private::FindSimMeshPrim(const FUsdPrim & ClothPrim)
```

AST · строки 300–320

```
302 Перебор — for (FUsdPrim& ClothChildPrim : ClothPrim.GetChildren())
304   Если (ClothChildPrim.IsA(TEXT("Mesh")))
306     Если (ClothChildPrim.HasAPI(SimMeshDataAPI))
309       Перебор — for (FUsdPrim& SimMeshChildPrim : ClothChildPrim.GetChildren())
311         Если (SimMeshChildPrim.IsA(TEXT("GeomSubset")) && SimMeshChildPrim.HasAPI(SimPatternAPI))
313           Возвращает ClothChildPrim
319 Возвращает FUsdPrim()
```

<a id="sym-118578"></a>

## UE::Chaos::ClothAsset::Private::FindRenderMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 322 · function

```
FUsdPrim UE::Chaos::ClothAsset::Private::FindRenderMeshPrim(const FUsdPrim & ClothPrim)
```

AST · строки 322–339

```
324 Перебор — for (FUsdPrim& ClothChildPrim : ClothPrim.GetChildren())
326   Если (ClothChildPrim.IsA(TEXT("Mesh")))
329     Перебор — for (FUsdPrim& RenderMeshChildPrim : ClothChildPrim.GetChildren())
331       Если (RenderMeshChildPrim.IsA(TEXT("GeomSubset")) && RenderMeshChildPrim.HasAPI(RenderPatternAPI))
333         Возвращает ClothChildPrim
338 Возвращает FUsdPrim()
```

<a id="sym-118579"></a>

## UE::Chaos::ClothAsset::Private::FindRenderMeshPrims

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 341 · function

```
TArray<FUsdPrim> UE::Chaos::ClothAsset::Private::FindRenderMeshPrims(const FUsdPrim & ClothPrim)
```

AST · строки 341–362

```
343 Объявляет — TArray<FUsdPrim> RenderMeshPrims;
344 Объявляет — const TArray<FUsdPrim> ClothChildPrims = ClothPrim.GetChildren();
345 Вызывает RenderMeshPrims.Reserve(ClothChildPrims.Num())
346 Перебор — for (const FUsdPrim& ClothChildPrim : ClothChildPrims)
348   Если (ClothChildPrim.IsA(TEXT("Mesh")))
351     Перебор — for (const FUsdPrim& RenderMeshChildPrim : ClothChildPrim.GetChildren())
353       Если (RenderMeshChildPrim.IsA(TEXT("GeomSubset")) && RenderMeshChildPrim.HasAPI(RenderPatternAPI))
355         Вызывает RenderMeshPrims.Emplace(ClothChildPrim)
356         Выходит из ближайшего цикла или switch — break;
361 Возвращает RenderMeshPrims
```

<a id="sym-118580"></a>

## UE::Chaos::ClothAsset::Private::GetSimMeshUVScale

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 364 · function

```
FVector2f UE::Chaos::ClothAsset::Private::GetSimMeshUVScale(const FUsdPrim & SimMeshPrim)
```

AST · строки 364–383

```
366 Объявляет — FVector2f UVScale(1.f);
367 Объявляет — const FUsdAttribute RestPositionScaleAttr = SimMeshPrim.GetAttribute(TEXT("restPositionScale"));
368 Если (RestPositionScaleAttr.HasValue() && RestPositionScaleAttr.GetTypeName() == TEXT("float2"))
370   Объявляет — FVtValue Value;
371   Вызывает RestPositionScaleAttr.Get(Value)
372   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
373   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && !ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty && ConvertedVtValue.Entries.Num() == 1 && ConvertedVtValue.Entries[0].Num() == 2 && ConvertedVtValue.Entries[0][0].IsType<float>())
377     Записывает в UVScale значение FVector2f( ConvertedVtValue.Entries[0][0].Get<float>(), ConvertedVtValue.Entries[0][1].Get<float>())
382 Возвращает UVScale
```

<a id="sym-118581"></a>

## UE::Chaos::ClothAsset::Private::GetStringValue

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 385 · function

```
FString UE::Chaos::ClothAsset::Private::GetStringValue(const FUsdAttribute & UsdAttribute)
```

AST · строки 385–394

```
387 Если (UsdAttribute.HasValue())
389   Объявляет — FVtValue Value;
390   Вызывает UsdAttribute.Get(Value)
391   Возвращает UsdUtils::Stringify(Value)
393 Возвращает FString()
```

<a id="sym-118582"></a>

## UE::Chaos::ClothAsset::Private::GetIntArrayValues

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 396 · function

```
TArray<int32> UE::Chaos::ClothAsset::Private::GetIntArrayValues(const FUsdAttribute & UsdAttribute)
```

AST · строки 396–415

```
398 Объявляет — using namespace UsdUtils;
399 Объявляет — TArray<int32> IntArray;
400 Если (UsdAttribute.HasValue())
402   Объявляет — FVtValue Value;
403   Вызывает UsdAttribute.Get(Value)
404   Объявляет — FConvertedVtValue ConvertedVtValue;
405   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
407     Вызывает IntArray.Reserve(ConvertedVtValue.Entries.Num())
408     Перебор — for (const FConvertedVtValueEntry& ValueEntry : ConvertedVtValue.Entries)
410       Вызывает IntArray.Emplace(ValueEntry[0].Get<int32>())
414 Возвращает MoveTemp(IntArray)
```

<a id="sym-118583"></a>

## UE::Chaos::ClothAsset::Private::CheckSimMeshPrimTriangles

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 417 · function

```
bool UE::Chaos::ClothAsset::Private::CheckSimMeshPrimTriangles(const FUsdPrim & SimMeshPrim,FText & OutErrorText)
```

AST · строки 417–444

```
419 Объявляет — const FUsdAttribute FaceVertexCountsAttr = SimMeshPrim.GetAttribute(TEXT("faceVertexCounts"));
420 Если (!FaceVertexCountsAttr)
422   Записывает в OutErrorText значение LOCTEXT("MissingSimMeshFaceCountAttribute", "Missing simulation mesh faceVertexCounts attribute.")
424 Иначе
424   Если (FaceVertexCountsAttr.GetTypeName() != TEXT("int[]"))
426     Записывает в OutErrorText значение LOCTEXT("WrongSimMeshFaceCountTypeName", "Wrong simulation mesh faceVertexCounts type name. Needs to be 'int[]'.")
428   Иначе
430     Объявляет — bool bIsTriangleMesh = true;
431     Объявляет — const TArray<int32> FaceVertexCounts = GetIntArrayValues(FaceVertexCountsAttr);
432     Перебор — for (int32 FaceVertexCount : FaceVertexCounts)
434       Если (FaceVertexCount != 3)
436         Записывает в OutErrorText значение LOCTEXT("WrongSimMeshFaceCount", "Wrong simulation mesh face vertex count. The simulation mesh only supports '3' for triangles.")
437         Записывает в bIsTriangleMesh значение false
438         Выходит из ближайшего цикла или switch — break;
441     Возвращает bIsTriangleMesh
443 Возвращает false
```

<a id="sym-118584"></a>

## UE::Chaos::ClothAsset::Private::GetPatternGeomSubsetsFromMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 446 · function

```
bool UE::Chaos::ClothAsset::Private::GetPatternGeomSubsetsFromMeshPrim(const FUsdPrim & MeshPrim,const FName PatternAPI,TMap<FName,FUsdGeomSubset> & GeomSubsets,FText & OutErrorText)
```

AST · строки 446–492

```
448 Вызывает GeomSubsets.Reset()
449 Перебор — for (const FUsdPrim& MeshChildPrim : MeshPrim.GetChildren())
451   Если (MeshChildPrim.IsA(TEXT("GeomSubset")) && MeshChildPrim.HasAPI(PatternAPI))
454     Объявляет — const FName PatternName{MeshPrim.GetName().ToString() + TEXT("__") + MeshChildPrim.GetName().ToString()};
456     Если (GeomSubsets.Contains(PatternName))
458       Записывает в OutErrorText значение FText::Format(LOCTEXT("DuplicatePatternGeomSubsetName", "Duplicate pattern name for GeomSubset '{0}'. The name needs to be unique."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
459       Возвращает false
462     Объявляет — const FUsdGeomSubset GeomSubset(MeshChildPrim);
465     Объявляет — const FUsdAttribute FamilyNameAttr = GeomSubset.GetFamilyNameAttr();
466     Если (GetStringValue(FamilyNameAttr) != TEXT("pattern"))
468       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetFamilyName", "Wrong pattern family name for GeomSubset '{0}'. Needs to be 'pattern'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
469       Возвращает false
473     Объявляет — const FUsdAttribute ElementTypeAttr = GeomSubset.GetElementTypeAttr();
474     Если (GetStringValue(ElementTypeAttr) != TEXT("face"))
476       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetType", "Wrong pattern type for GeomSubset '{0}'. Needs to be 'face'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
477       Возвращает false
481     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.GetIndicesAttr();
482     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
484       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetIndexType", "Wrong pattern index type for GeomSubset '{0}'. Needs to be 'int[]'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
485       Возвращает false
488     Вызывает GeomSubsets.Emplace(PatternName, GeomSubset)
491 Возвращает true
```

<a id="sym-118585"></a>

## UE::Chaos::ClothAsset::Private::AddPatternsFromMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 494 · function

```
bool UE::Chaos::ClothAsset::Private::AddPatternsFromMeshPrim(const FUsdPrim & MeshPrim,const FName PatternAPI,TMap<FName,TSet<int32>> & Patterns,FText & OutErrorText,int32 Offset=0)
```

AST · строки 494–521

```
496 Объявляет — TMap<FName, FUsdGeomSubset> GeomSubsets;
497 Если (GetPatternGeomSubsetsFromMeshPrim(MeshPrim, PatternAPI, GeomSubsets, OutErrorText))
499   Перебор — for (const TPair<FName, FUsdGeomSubset>& GeomSubset : GeomSubsets)
502     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.Value.GetIndicesAttr();
503     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
505       Записывает в OutErrorText значение FText::Format(LOCTEXT("WrongPatternGeomSubsetIndexType", "Wrong pattern index type for GeomSubset '{0}'. Needs to be 'int[]'."), FText::FromString(GeomSubset.Value.GetPrim().GetPrimPath().GetString()))
506       Возвращает false
508     Объявляет — TArray<int32> Indices = GetIntArrayValues(IndicesAttr);
509     Если (Offset)
511       Перебор — for (int32& Index : Indices)
513         Обновляет Index операцией += с Offset
516     Вызывает Patterns.Emplace(GeomSubset.Key, MoveTemp(Indices))
518   Возвращает true
520 Возвращает false
```

<a id="sym-118586"></a>

## UE::Chaos::ClothAsset::Private::ImportPatternsFromRenderMeshPrims

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 523 · function

```
bool UE::Chaos::ClothAsset::Private::ImportPatternsFromRenderMeshPrims(const TArray<FUsdPrim> & RenderMeshPrims,const FUsdPrim & SimMeshPrim,TMap<FName,TSet<int32>> & Patterns,TMap<FName,TSet<FName>> & RenderToSimPatterns,FText & OutErrorText)
```

AST · строки 523–581

```
525 Вызывает Patterns.Reset()
526 Вызывает RenderToSimPatterns.Reset()
528 Объявляет — const FSdfPath SimMeshPath = SimMeshPrim.GetPrimPath();
529 Объявляет — int32 Offset = 0;
530 Перебор — for (const FUsdPrim& RenderMeshPrim : RenderMeshPrims)
533   Если (!AddPatternsFromMeshPrim(RenderMeshPrim, RenderPatternAPI, Patterns, OutErrorText, Offset))
535     Возвращает false
538   Перебор — for (const FUsdPrim& MeshChildPrim : RenderMeshPrim.GetChildren())
540     Если (MeshChildPrim.IsA(TEXT("GeomSubset")) && MeshChildPrim.HasAPI(RenderPatternAPI))
543       Объявляет — const FUsdRelationship Relationship = MeshChildPrim.GetRelationship(TEXT("simPattern"));
544       Объявляет — TArray<FSdfPath> Targets;
545       Вызывает Relationship.GetTargets(Targets)
548       Объявляет — TSet<FName>& SimMeshPatterns = RenderToSimPatterns.Add(MeshChildPrim.GetName());
551       Перебор — for (const FSdfPath& Target : Targets)
553         Если (Target.GetParentPath() == SimMeshPath)
555           Вызывает SimMeshPatterns.Emplace(Target.GetName())
557         Иначе
559           Записывает в OutErrorText значение FText::Format(LOCTEXT("UnknownOrMultipleSimMesh", "Unknown or more than one simulation mesh found while getting simPattern relationship of render pattern '{0}'."), FText::FromString(MeshChildPrim.GetPrimPath().GetString()))
560           Возвращает false
566   Объявляет — const FUsdAttribute FaceVertexCountsAttr = RenderMeshPrim.GetAttribute(TEXT("faceVertexCounts"));
567   Если (!FaceVertexCountsAttr)
569     Записывает в OutErrorText значение LOCTEXT("MissingRenderMeshFaceCountAttribute", "Missing render mesh faceVertexCounts attribute.")
570     Возвращает false
572   Иначе
572     Если (FaceVertexCountsAttr.GetTypeName() != TEXT("int[]"))
574       Записывает в OutErrorText значение LOCTEXT("WrongRenderMeshFaceCountTypeName", "Wrong render mesh faceVertexCounts type name. Needs to be 'int[]'.")
575       Возвращает false
577   Объявляет — const TArray<int32> FaceVertexCounts = GetIntArrayValues(FaceVertexCountsAttr);
578   Обновляет Offset операцией += с FaceVertexCounts.Num()
580 Возвращает true
```

<a id="sym-118587"></a>

## UE::Chaos::ClothAsset::Private::ImportPatternsFromSimMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 583 · function

```
bool UE::Chaos::ClothAsset::Private::ImportPatternsFromSimMeshPrim(const FUsdPrim & SimMeshPrim,TMap<FName,TSet<int32>> & Patterns,FText & OutErrorText)
```

AST · строки 583–587

```
585 Вызывает Patterns.Reset()
586 Возвращает AddPatternsFromMeshPrim(SimMeshPrim, SimPatternAPI, Patterns, OutErrorText)
```

<a id="sym-118588"></a>

## UE::Chaos::ClothAsset::Private::ImportSewingsFromSimMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 589 · function

```
bool UE::Chaos::ClothAsset::Private::ImportSewingsFromSimMeshPrim(const FUsdPrim & SimMeshPrim,TMap<FName,TSet<FIntVector2>> & Sewings,FText & OutErrorText)
```

AST · строки 589–647

```
591 Вызывает Sewings.Reset()
592 Перебор — for (const FUsdPrim& SimMeshChildPrim : SimMeshPrim.GetChildren())
594   Если (SimMeshChildPrim.IsA(TEXT("GeomSubset")) && SimMeshChildPrim.HasAPI(SewingAPI))
596     Объявляет — const FUsdGeomSubset GeomSubset(SimMeshChildPrim);
599     Объявляет — const FUsdAttribute FamilyNameAttr = GeomSubset.GetFamilyNameAttr();
600     Если (GetStringValue(FamilyNameAttr) != TEXT("sewing"))
602       Записывает в OutErrorText значение LOCTEXT("WrongSewingGeomSubsetFamilyName", "Wrong sewing GeomSubset family name. Needs to be 'sewing'.")
603       Возвращает false
607     Объявляет — const FUsdAttribute ElementTypeAttr = GeomSubset.GetElementTypeAttr();
608     Если (GetStringValue(ElementTypeAttr) != TEXT("edge"))
610       Записывает в OutErrorText значение LOCTEXT("WrongSewingGeomSubsetType", "Wrong sewing GeomSubset type. Needs to be edge.")
611       Возвращает false
615     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.GetIndicesAttr();
616     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
618       Записывает в OutErrorText значение LOCTEXT("WrongSewingGeomSubsetIndexType", "Wrong sewing GeomSubset index type. Needs to be int[].")
619       Возвращает false
622     Если (Sewings.Contains(SimMeshChildPrim.GetName()))
624       Записывает в OutErrorText значение LOCTEXT("DuplicateSewingGeomSubsetName", "Duplicate sewing GeomSubset name. The name needs to be unique.")
625       Возвращает false
628     Объявляет — const TArray<int32> IntArrayValues = GetIntArrayValues(IndicesAttr);
629     Объявляет — const int32 NumStitches = IntArrayValues.Num() / 2;
630     Если (NumStitches * 2 != IntArrayValues.Num())
632       Записывает в OutErrorText значение LOCTEXT("OddSewingGeomSubsetIndices", "Odd number of indices for the sewing edges.")
633       Возвращает false
636     Объявляет — TSet<FIntVector2>& Stitches = Sewings.Emplace(SimMeshChildPrim.GetName());
637     Вызывает Stitches.Reserve(NumStitches)
638     Цикл — for (int32 Index = 0; Index < NumStitches; ++Index)
640       Объявляет — const int32 Index0 = IntArrayValues[Index * 2];
641       Объявляет — const int32 Index1 = IntArrayValues[Index * 2 + 1];
642       Вызывает Stitches.Emplace(Index0 <= Index1 ? FIntVector2(Index0, Index1) : FIntVector2(Index1, Index0))
646 Возвращает true
```

<a id="sym-118589"></a>

## UE::Chaos::ClothAsset::Private::ImportSpringsFromSimMeshPrim

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 649 · function

```
bool UE::Chaos::ClothAsset::Private::ImportSpringsFromSimMeshPrim(const FUsdPrim & SimMeshPrim,FManagedArrayCollection & OutSimulationCollection,FText & OutErrorText)
```

AST с фрагментами · строки 649–786

```
654 Объявляет — using namespace ::Chaos::Softs;
656 Объявляет — const TSharedRef<FManagedArrayCollection> SimulationCollection = MakeShared<FManagedArrayCollection>(MoveTemp(OutSimulationCollection));
657 Операция — ON_SCOPE_EXIT { OutSimulationCollection = MoveTemp(*SimulationCollection); }
662 Объявляет — TOptional<FEmbeddedSpringConstraintFacade> SpringConstraintFacade;
663 Объявляет — TOptional<FCollectionPropertyMutableFacade> PropertyFacade;
665 Перебор — for (const FUsdPrim& SimMeshChildPrim : SimMeshPrim.GetChildren())
667   Если (SimMeshChildPrim.IsA(TEXT("GeomSubset")) && SimMeshChildPrim.HasAPI(SpringAPI))
669     Объявляет — const FUsdGeomSubset GeomSubset(SimMeshChildPrim);
672     Объявляет — const FUsdAttribute FamilyNameAttr = GeomSubset.GetFamilyNameAttr();
673     Если (GetStringValue(FamilyNameAttr) != TEXT("spring"))
675       Записывает в OutErrorText значение LOCTEXT("WrongSpringGeomSubsetFamilyName", "Wrong spring GeomSubset family name. Needs to be 'spring'.")
676       Возвращает false
680     Объявляет — const FUsdAttribute ElementTypeAttr = GeomSubset.GetElementTypeAttr();
681     Если (GetStringValue(ElementTypeAttr) != TEXT("edge"))
683       Записывает в OutErrorText значение LOCTEXT("WrongSpringGeomSubsetType", "Wrong spring GeomSubset type. Needs to be edge.")
684       Возвращает false
688     Объявляет — const FUsdAttribute IndicesAttr = GeomSubset.GetIndicesAttr();
689     Если (IndicesAttr.GetTypeName() != TEXT("int[]"))
691       Записывает в OutErrorText значение LOCTEXT("WrongSpringGeomSubsetIndexType", "Wrong spring GeomSubset index type. Needs to be int[].")
692       Возвращает false
695     Объявляет — const TArray<int32> IntArrayValues = GetIntArrayValues(IndicesAttr);
696     Объявляет — const int32 NumSprings = IntArrayValues.Num() / 2;
697     Если (NumSprings * 2 != IntArrayValues.Num())
699       Записывает в OutErrorText значение LOCTEXT("OddSpringGeomSubsetIndices", "Odd number of indices for the spring edges.")
700       Возвращает false
703     Если (NumSprings)
706       Объявляет — FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(SimMeshChildPrim);
707       Объявляет — const TArray<float> RestLengths = UsdPrimAttributeAccessor.GetArray<float>(TEXT("primvars:restLength"));
708       Если (RestLengths.Num() != NumSprings)
710         Записывает в OutErrorText значение LOCTEXT("MistmatchedSpringGeomSubsetRestLengths", "The number of rest length values doesn't match the number of springs.")
711         Возвращает false
713       Объявляет — const TArray<float> CloSpringDamp = UsdPrimAttributeAccessor.GetArray<float>(TEXT("primvars:clo:springDamp"));
714       Объявляет — const TArray<float> CloSpringStiffness = UsdPrimAttributeAccessor.GetArray<float>(TEXT("primvars:clo:springStiffness"));
715       Объявляет — const bool bHasCloSpringPrimvars = CloSpringDamp.Num() && CloSpringStiffness.Num();
718       Если (!SpringConstraintFacade.IsSet())
720         Объявляет — FEmbeddedSpringFacade SpringFacade(*SimulationCollection, ClothCollectionGroup::SimVertices3D);
721         Вызывает checkf(SpringFacade.IsValid(), TEXT("FEmbeddedSpringFacade constructor should have defined the schema."))
722         Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < SpringFacade.GetNumSpringConstraints(); ++ConstraintIndex)
724           Объявляет — FEmbeddedSpringConstraintFacade TempSpringFacade = SpringFacade.GetSpringConstraint(ConstraintIndex);
725           Если (TempSpringFacade.GetConstraintEndPointNumIndices() == FUintVector2(1, 1) && TempSpringFacade.GetConstraintName() == TEXT("VertexSpringConstraint"))
727             Вызывает SpringConstraintFacade.Emplace(MoveTemp(TempSpringFacade))
728             Выходит из ближайшего цикла или switch — break;
731         Если (!SpringConstraintFacade.IsSet())
733           Вызывает SpringConstraintFacade.Emplace(SpringFacade.AddGetSpringConstraint())
734           Вызывает SpringConstraintFacade->Initialize( TConstArrayView<FIntVector2>(), TConstArrayView<float>(), TConstArrayView<float>(), TConstArrayView<float>(), TConstArrayView<float>(), TEXT("VertexSpringConstraint"))
744       Объявляет — TArray<FIntVector2> ConstraintVertices;
745       Вызывает ConstraintVertices.Reserve(NumSprings)
746       Цикл — for (int32 Index = 0; Index < NumSprings; ++Index)
748         Объявляет — const int32 Index0 = IntArrayValues[Index * 2];
749         Объявляет — const int32 Index1 = IntArrayValues[Index * 2 + 1];
750         Вызывает ConstraintVertices.Emplace(Index0 <= Index1 ? FIntVector2(Index0, Index1) : FIntVector2(Index1, Index0))
753       Вызывает SpringConstraintFacade->Append( TConstArrayView<FIntVector2>(ConstraintVertices.GetData(), NumSprings), TConstArrayView<float>(RestLengths.GetData(), NumSprings))
758       Если (bHasCloSpringPrimvars)
760         Если (!PropertyFacade.IsSet())
762           Вызывает PropertyFacade.Emplace(SimulationCollection)
763           Вызывает PropertyFacade->DefineSchema()
766         Объявляет — auto SetPropertyValue = [&PropertyFacade](const FName PropertyName, const float Value) { constexpr ECollectionPropertyFlags CollectionPropertyFlags = ECollectionPropertyFlags::Interpolable | ECollectionPropertyFlags::Animatable | ECollectionPropertyFlags::Enabled; int32 VertexSpringExtensionStiffnessIndex = PropertyFacade->GetKeyNameIndex(PropertyName); if (VertexSpringExtensionStiffnessIndex == INDEX_NONE) { VertexSpringExtensionStiffnessIndex = PropertyFacade->AddProperty(PropertyName, CollectionPropertyFlags); } PropertyFacade->SetValue(VertexSpringExtensionStiffnessIndex, Value); };
777         Вызывает SetPropertyValue("VertexSpringExtensionStiffness", CloSpringStiffness[0])
778         Вызывает SetPropertyValue("VertexSpringCompressionStiffness", CloSpringStiffness[0])
779         Вызывает SetPropertyValue("VertexSpringDamping", CloSpringDamp[0])
781       Выходит из ближайшего цикла или switch — break;
785 Возвращает true
```

<a id="sym-118590"></a>

## UE::Chaos::ClothAsset::Private::ImportSpringsFromSimMeshPrim::__anonb91d42990102

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 767 · function

```
UE::Chaos::ClothAsset::Private::ImportSpringsFromSimMeshPrim::__anonb91d42990102(const FName PropertyName, const float Value)
```

Лямбда AST · строки 767–775

```
766 Захват лямбды — [&PropertyFacade]
768 Объявляет — constexpr ECollectionPropertyFlags CollectionPropertyFlags = ECollectionPropertyFlags::Interpolable | ECollectionPropertyFlags::Animatable | ECollectionPropertyFlags::Enabled;
769 Объявляет — int32 VertexSpringExtensionStiffnessIndex = PropertyFacade->GetKeyNameIndex(PropertyName);
770 Если (VertexSpringExtensionStiffnessIndex == INDEX_NONE)
772   Записывает в VertexSpringExtensionStiffnessIndex значение PropertyFacade->AddProperty(PropertyName, CollectionPropertyFlags)
774 Вызывает PropertyFacade->SetValue(VertexSpringExtensionStiffnessIndex, Value)
```

<a id="sym-118591"></a>

## UE::Chaos::ClothAsset::Private::ImportSimulationProperties

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 788 · function

```
bool UE::Chaos::ClothAsset::Private::ImportSimulationProperties(const FUsdPrim & ClothPrim,const FUsdPrim & SimMeshPrim,const EUsdUpAxis UsdUpAxis,FManagedArrayCollection & OutSimulationCollection,TMap<FName,int32> & OutSimPatternFabricIndices,FText & OutErrorText)
```

AST с фрагментами · строки 788–968

```
796 Объявляет — const TSharedRef<FManagedArrayCollection> SimulationCollection = MakeShared<FManagedArrayCollection>(MoveTemp(OutSimulationCollection));
797 Операция — ON_SCOPE_EXIT { OutSimulationCollection = MoveTemp(*SimulationCollection); }
802 Объявляет — FCollectionClothFacade ClothFacade(SimulationCollection);
803 Вызывает ClothFacade.DefineSchema(EClothCollectionExtendedSchemas::Solvers | EClothCollectionExtendedSchemas::Fabrics)
806 Объявляет — auto ImportSolverProperties = [&UsdUpAxis, &ClothFacade](const FUsdPrim& ParentPrim) -> bool { // Find the CloSolverPropertiesAPI prim const FUsdPrim CloSolverPropertiesPrim = FindAPIPrim(ParentPrim, CloSolverPropertiesAPI); if (!CloSolverPropertiesPrim) { return false; } // Read the attributes const FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(CloSolverPropertiesPrim, UsdUpAxis); float AirDamping = 0.1f; AirDamping = UsdPrimAttributeAccessor.GetValue(TEXT("airDamping"), AirDamping); FVector3f Gravity(0.f, 0.f, -980.f); constexpr float CentimetersPerMillimeters = 0.1f; // CloSolverPropertiesAPI Gravity is always given in mm regardless of UsdStageInfo Gravity = UsdPrimAttributeAccessor.GetValue(TEXT("gravity"), Gravity / CentimetersPerMillimeters) * CentimetersPerMillimeters; float TimeStep = 0.033333f; TimeStep = UsdPrimAttributeAccessor.GetValue(TEXT("timeStep"), TimeStep); uint32 SubStepCount = 1; SubStepCount = UsdPrimAttributeAccessor.GetValue(TEXT("subStepCount"), SubStepCount); ClothFacade.SetSolverGravity(Gravity); ClothFacade.SetSolverAirDamping(AirDamping); ClothFacade.SetSolverTimeStep(TimeStep); ClothFacade.SetSolverSubSteps(SubStepCount); return true; };
839 Если (!ImportSolverProperties(ClothPrim))
841   Вызывает ImportSolverProperties(SimMeshPrim)
845 Объявляет — auto ImportFabricProperties = [&UsdUpAxis, &ClothFacade](const FUsdGeomSubset& GeomSubset) -> int32 { // Read the attributes const FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(GeomSubset.GetPrim(), UsdUpAxis); constexpr float BendingScaling = 1e-5f; // From g.mm2/s2 to kg.cm2/s2 constexpr float StretchShearScaling = 1e-3f; // From g/s2 to kg/s2 constexpr float DensityScaling = 1e+3f; // From g/mm2 to kg/m2 constexpr float ThicknessScaling = 1e-1f; // From mm to cm float BendingBiasLeft = 0.0f; BendingBiasLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasLeft"), BendingBiasLeft) * BendingScaling; float BendingBiasRight = 0.0f; BendingBiasRight = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasRight"), BendingBiasRight) * BendingScaling; float BendingWarp = 0.0f; BendingWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWarp"), BendingWarp) * BendingScaling; float BendingWeft = 0.0f; BendingWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWeft"), BendingWeft) * BendingScaling; float BucklingRatioBiasLeft = 0.0f; BucklingRatioBiasLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioBiasLeft"), BucklingRatioBiasLeft); float BucklingRatioBiasRight = 0.0f; BucklingRatioBiasRight = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioBiasRight"), BucklingRatioBiasRight); float BucklingRatioWarp = 0.0f; BucklingRatioWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWarp"), BucklingRatioWarp); float BucklingRatioWeft = 0.0f; BucklingRatioWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWeft"), BucklingRatioWeft); float BucklingStiffnessBiasLeft = 0.0f; BucklingStiffnessBiasLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessBiasLeft"), BucklingStiffnessBiasLeft); float BucklingStiffnessBiasRight = 0.0f; BucklingStiffnessBiasRight = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessBiasRight"), BucklingStiffnessBiasRight); float BucklingStiffnessWarp = 0.0f; BucklingStiffnessWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWarp"), BucklingStiffnessWarp); float BucklingStiffnessWeft = 0.0f; BucklingStiffnessWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWeft"), BucklingStiffnessWeft); float Density = 0.0f; Density = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:density"), Density) * DensityScaling; float Friction = 0.0f; Friction = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:friction"), Friction); float Damping = 0.0f; Damping = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:internalDamping"), Damping); float ShearLeft = 0.0f; ShearLeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearLeft"), ShearLeft) * StretchShearScaling; float ShearRight = 0.0f; ShearRight = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearRight"), ShearRight) * StretchShearScaling; float StretchWarp = 0.0f; StretchWarp = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWarp"), StretchWarp) * StretchShearScaling; float StretchWeft = 0.0f; StretchWeft = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWeft"), StretchWeft) * StretchShearScaling; float Thickness = 0.0f; Thickness = UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:thickness"), Thickness)* ThicknessScaling; // Initialize a new fabric with these parameters const FCollectionClothFabricFacade::FAnisotropicData BendingStiffness( BendingWeft, BendingWarp, 0.5f * (BendingBiasLeft + BendingBiasRight)); const FCollectionClothFabricFacade::FAnisotropicData StretchStiffness( StretchWeft, StretchWarp, 0.5f * (ShearLeft + ShearRight)); const float BucklingRatio = (BucklingRatioWeft + BucklingRatioWarp + 0.5f * (BucklingRatioBiasLeft + BucklingRatioBiasRight)) / 3.f; const FCollectionClothFabricFacade::FAnisotropicData BucklingStiffness = BucklingRatio < UE_SMALL_NUMBER ? BendingStiffness : FCollectionClothFabricFacade::FAnisotropicData( BendingStiffness.Weft * BucklingStiffnessWeft, BendingStiffness.Warp * BucklingStiffnessWarp, BendingStiffness.Bias * 0.5f * (BucklingStiffnessBiasLeft + BucklingStiffnessBiasRight)); const int32 FabricIndex = ClothFacade.AddFabric(); FCollectionClothFabricFacade Fabric = ClothFacade.GetFabric(FabricIndex); Fabric.Initialize( BendingStiffness, BucklingRatio, BucklingStiffness, StretchStiffness, Density, Friction, Damping, 0.0f, 0, Thickness); return FabricIndex; };
955 Объявляет — TMap<FName, FUsdGeomSubset> GeomSubsets;
956 Если (!GetPatternGeomSubsetsFromMeshPrim(SimMeshPrim, SimPatternAPI, GeomSubsets, OutErrorText))
958   Возвращает false
961 Перебор — for (const TPair<FName, FUsdGeomSubset>& GeomSubset : GeomSubsets)
964   Объявляет — const int32 FabricIndex = ImportFabricProperties(GeomSubset.Value);
965   Вызывает OutSimPatternFabricIndices.Emplace(GeomSubset.Key, FabricIndex)
967 Возвращает true
```

<a id="sym-118592"></a>

## UE::Chaos::ClothAsset::Private::ImportSimulationProperties::__anonb91d42990202

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 807 · function

```
bool UE::Chaos::ClothAsset::Private::ImportSimulationProperties::__anonb91d42990202(const FUsdPrim& ParentPrim)
```

Лямбда AST · строки 807–837

```
806 Захват лямбды — [&UsdUpAxis, &ClothFacade]
809 Объявляет — const FUsdPrim CloSolverPropertiesPrim = FindAPIPrim(ParentPrim, CloSolverPropertiesAPI);
810 Если (!CloSolverPropertiesPrim)
812   Возвращает false
816 Объявляет — const FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(CloSolverPropertiesPrim, UsdUpAxis);
818 Объявляет — float AirDamping = 0.1f;
819 Записывает в AirDamping значение UsdPrimAttributeAccessor.GetValue(TEXT("airDamping"), AirDamping)
821 Объявляет — FVector3f Gravity(0.f, 0.f, -980.f);
822 Объявляет — constexpr float CentimetersPerMillimeters = 0.1f;
823 Записывает в Gravity значение UsdPrimAttributeAccessor.GetValue(TEXT("gravity"), Gravity / CentimetersPerMillimeters) * CentimetersPerMillimeters
825 Объявляет — float TimeStep = 0.033333f;
826 Записывает в TimeStep значение UsdPrimAttributeAccessor.GetValue(TEXT("timeStep"), TimeStep)
828 Объявляет — uint32 SubStepCount = 1;
829 Записывает в SubStepCount значение UsdPrimAttributeAccessor.GetValue(TEXT("subStepCount"), SubStepCount)
831 Вызывает ClothFacade.SetSolverGravity(Gravity)
832 Вызывает ClothFacade.SetSolverAirDamping(AirDamping)
833 Вызывает ClothFacade.SetSolverTimeStep(TimeStep)
834 Вызывает ClothFacade.SetSolverSubSteps(SubStepCount)
836 Возвращает true
```

<a id="sym-118593"></a>

## UE::Chaos::ClothAsset::Private::ImportSimulationProperties::__anonb91d42990302

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 846 · function

```
int32 UE::Chaos::ClothAsset::Private::ImportSimulationProperties::__anonb91d42990302(const FUsdGeomSubset& GeomSubset)
```

Лямбда AST · строки 846–953

```
845 Захват лямбды — [&UsdUpAxis, &ClothFacade]
848 Объявляет — const FUsdPrimAttributeAccessor UsdPrimAttributeAccessor(GeomSubset.GetPrim(), UsdUpAxis);
850 Объявляет — constexpr float BendingScaling = 1e-5f;
851 Объявляет — constexpr float StretchShearScaling = 1e-3f;
852 Объявляет — constexpr float DensityScaling = 1e+3f;
853 Объявляет — constexpr float ThicknessScaling = 1e-1f;
855 Объявляет — float BendingBiasLeft = 0.0f;
856 Записывает в BendingBiasLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasLeft"), BendingBiasLeft) * BendingScaling
858 Объявляет — float BendingBiasRight = 0.0f;
859 Записывает в BendingBiasRight значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingBiasRight"), BendingBiasRight) * BendingScaling
861 Объявляет — float BendingWarp = 0.0f;
862 Записывает в BendingWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWarp"), BendingWarp) * BendingScaling
864 Объявляет — float BendingWeft = 0.0f;
865 Записывает в BendingWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bendingWeft"), BendingWeft) * BendingScaling
867 Объявляет — float BucklingRatioBiasLeft = 0.0f;
868 Записывает в BucklingRatioBiasLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioBiasLeft"), BucklingRatioBiasLeft)
870 Объявляет — float BucklingRatioBiasRight = 0.0f;
871 Записывает в BucklingRatioBiasRight значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioBiasRight"), BucklingRatioBiasRight)
873 Объявляет — float BucklingRatioWarp = 0.0f;
874 Записывает в BucklingRatioWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWarp"), BucklingRatioWarp)
876 Объявляет — float BucklingRatioWeft = 0.0f;
877 Записывает в BucklingRatioWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingRatioWeft"), BucklingRatioWeft)
879 Объявляет — float BucklingStiffnessBiasLeft = 0.0f;
880 Записывает в BucklingStiffnessBiasLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessBiasLeft"), BucklingStiffnessBiasLeft)
882 Объявляет — float BucklingStiffnessBiasRight = 0.0f;
883 Записывает в BucklingStiffnessBiasRight значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessBiasRight"), BucklingStiffnessBiasRight)
885 Объявляет — float BucklingStiffnessWarp = 0.0f;
886 Записывает в BucklingStiffnessWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWarp"), BucklingStiffnessWarp)
888 Объявляет — float BucklingStiffnessWeft = 0.0f;
889 Записывает в BucklingStiffnessWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:bucklingStiffnessWeft"), BucklingStiffnessWeft)
891 Объявляет — float Density = 0.0f;
892 Записывает в Density значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:density"), Density) * DensityScaling
894 Объявляет — float Friction = 0.0f;
895 Записывает в Friction значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:friction"), Friction)
897 Объявляет — float Damping = 0.0f;
898 Записывает в Damping значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:internalDamping"), Damping)
900 Объявляет — float ShearLeft = 0.0f;
901 Записывает в ShearLeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearLeft"), ShearLeft) * StretchShearScaling
903 Объявляет — float ShearRight = 0.0f;
904 Записывает в ShearRight значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:shearRight"), ShearRight) * StretchShearScaling
906 Объявляет — float StretchWarp = 0.0f;
907 Записывает в StretchWarp значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWarp"), StretchWarp) * StretchShearScaling
909 Объявляет — float StretchWeft = 0.0f;
910 Записывает в StretchWeft значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:stretchWeft"), StretchWeft) * StretchShearScaling
912 Объявляет — float Thickness = 0.0f;
913 Записывает в Thickness значение UsdPrimAttributeAccessor.GetArrayValue<float>(TEXT("primvars:clo:thickness"), Thickness)* ThicknessScaling
916 Объявляет — const FCollectionClothFabricFacade::FAnisotropicData BendingStiffness( BendingWeft, BendingWarp, 0.5f * (BendingBiasLeft + BendingBiasRight));
921 Объявляет — const FCollectionClothFabricFacade::FAnisotropicData StretchStiffness( StretchWeft, StretchWarp, 0.5f * (ShearLeft + ShearRight));
926 Объявляет — const float BucklingRatio = (BucklingRatioWeft + BucklingRatioWarp + 0.5f * (BucklingRatioBiasLeft + BucklingRatioBiasRight)) / 3.f;
930 Объявляет — const FCollectionClothFabricFacade::FAnisotropicData BucklingStiffness = BucklingRatio < UE_SMALL_NUMBER ? BendingStiffness : FCollectionClothFabricFacade::FAnisotropicData( BendingStiffness.Weft * BucklingStiffnessWeft, BendingStiffness.Warp * BucklingStiffnessWarp, BendingStiffness.Bias * 0.5f * (BucklingStiffnessBiasLeft + BucklingStiffnessBiasRight));
937 Объявляет — const int32 FabricIndex = ClothFacade.AddFabric();
938 Объявляет — FCollectionClothFabricFacade Fabric = ClothFacade.GetFabric(FabricIndex);
940 Вызывает Fabric.Initialize( BendingStiffness, BucklingRatio, BucklingStiffness, StretchStiffness, Density, Friction, Damping, 0.0f, 0, Thickness)
952 Возвращает FabricIndex
```

<a id="sym-118594"></a>

## UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 971 · function

```
bool UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless(const FString & UsdFilePath,const FString & AssetPath,const bool bImportSimMesh,const TSharedRef<FManagedArrayCollection> & OutClothCollection,FString & OutPackagePath,FText & OutErrorText)
```

AST с фрагментами · строки 971–1683

```
979 Объявляет — using namespace UE::Chaos::ClothAsset;
982 Вызывает OutClothCollection->Reset()
983 Записывает в OutPackagePath значение FString()
985 Объявляет — FCollectionClothFacade ClothFacade(OutClothCollection);
986 Вызывает ClothFacade.DefineSchema()
989 Если (UsdFilePath.IsEmpty())
991   Возвращает true
995 Объявляет — const float NumSteps = bImportSimMesh ? 3.f : 1.f;
996 Объявляет — FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ImportingUSDFile", "Importing USD file..."));
997 Вызывает SlowTask.MakeDialogDelayed(1.f)
998 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("ImportingUSDAssets", "Importing static meshes, materials, and textures..."))
1001 Объявляет — constexpr bool bUseStageCache = false;
1002 Объявляет — constexpr EUsdInitialLoadSet UsdInitialLoadSet = EUsdInitialLoadSet::LoadAll;
1004 Объявляет — UE::FUsdStage UsdStage = UnrealUSDWrapper::OpenStage(*UsdFilePath, UsdInitialLoadSet, bUseStageCache);
1005 Если (!UsdStage)
1007   Записывает в OutErrorText значение LOCTEXT("CantCreateNewStage", "Failed to open the specified USD file.")
1008   Возвращает false
1012 Объявляет — const UE::FSdfPath MeshPath(UE::FSdfPath(UE::FSdfPath::AbsoluteRootPath()).AppendChild(TEXT("Mesh")));
1013 Если (UE::FUsdPrim MeshPrim = UsdStage.GetPrimAtPath(MeshPath))
1015   Вызывает MeshPrim.SetTypeName(TEXT("Xform"))
1016   Вызывает UsdUtils::SetDefaultKind(MeshPrim, EUsdDefaultKind::Component)
1019   Объявляет — TArray<UE::FUsdPrim> MeshPrimChildren = MeshPrim.GetChildren();
1020   Перебор — for (UE::FUsdPrim& MeshPrimChild : MeshPrimChildren)
1022     Если (MeshPrimChild.GetTypeName() == TEXT("SkelRoot"))
1024       Вызывает MeshPrimChild.SetActive(false)
1030 Объявляет — const uint32 UsdPathHash = GetTypeHash(UsdFilePath);
1031 Объявляет — const FString UsdFileName = SlugStringForValidName(FPaths::GetBaseFilename(UsdFilePath));
1032 Объявляет — const FString PackageName = FString::Printf(TEXT("%s_%08X"), *UsdFileName, UsdPathHash);
1033 Записывает в OutPackagePath значение FPaths::Combine(AssetPath + TEXT("_Import"), PackageName)
1036 Объявляет — FUsdStageImportContext ImportContext;
1038 Объявляет — const TObjectPtr<UUsdStageImportOptions>& ImportOptions = ImportContext.ImportOptions;
1040 Вызывает check(ImportOptions)
1042 Записывает в ImportOptions->bImportActors значение false
1043 Записывает в ImportOptions->bImportGeometry значение true
1044 Записывает в ImportOptions->bImportSkeletalAnimations значение false
1045 Записывает в ImportOptions->bImportLevelSequences значение false
1046 Записывает в ImportOptions->bImportMaterials значение true
1047 Записывает в ImportOptions->bImportGroomAssets значение false
1048 Записывает в ImportOptions->bImportOnlyUsedMaterials значение true
1050 Записывает в ImportOptions->PrimsToImport значение TArray<FString>{ TEXT("/") }
1052 Записывает в ImportOptions->PurposesToImport значение (int32)EUsdPurpose::Proxy
1053 Записывает в ImportOptions->NaniteTriangleThreshold значение TNumericLimits<int32>::Max()
1054 Записывает в ImportOptions->RenderContextToImport значение NAME_None
1055 Записывает в ImportOptions->MaterialPurpose значение NAME_None
1056 Записывает в ImportOptions->RootMotionHandling значение EUsdRootMotionHandling::NoAdditionalRootMotion
1057 Записывает в ImportOptions->SubdivisionLevel значение 0
1058 Записывает в ImportOptions->bOverrideStageOptions значение false
1059 Записывает в ImportOptions->bImportAtSpecificTimeCode значение false
1060 Записывает в ImportOptions->ImportTimeCode значение 0.f
1062 Записывает в ImportOptions->GroomInterpolationSettings значение TArray<FHairGroupsInterpolation>()
1064 Записывает в ImportOptions->ExistingActorPolicy значение EReplaceActorPolicy::Replace
1065 Записывает в ImportOptions->ExistingAssetPolicy значение EReplaceAssetPolicy::Replace
1067 Записывает в ImportOptions->bPrimPathFolderStructure значение false
1068 Записывает в ImportOptions->KindsToCollapse значение (int32)EUsdDefaultKind::Component
1069 Записывает в ImportOptions->bMergeIdenticalMaterialSlots значение true
1070 Записывает в ImportOptions->bInterpretLODs значение false
1073 Объявляет — constexpr bool bIsAutomated = true;
1074 Объявляет — constexpr bool bIsReimport = false;
1075 Объявляет — constexpr bool bAllowActorImport = false;
1077 Записывает в ImportContext.Stage значение UsdStage
1078 Вызывает ImportContext.Init(TEXT(""), UsdFilePath, OutPackagePath, RF_NoFlags, bIsAutomated, bIsReimport, bAllowActorImport)
1080 Объявляет — TArray<FSoftObjectPath> OriginalUsdMaterials;
1084 Вызывает Private::OverrideUsdImportMaterials(Private::UsdClothOverrideMaterials, &OriginalUsdMaterials)
1086 Объявляет — UUsdStageImporter UsdStageImporter;
1087 Вызывает UsdStageImporter.ImportFromFile(ImportContext)
1090 Вызывает Private::OverrideUsdImportMaterials(OriginalUsdMaterials)
1092 Если (bImportSimMesh)
1095   Вызывает SlowTask.EnterProgressFrame(2.f, LOCTEXT("ImportingSimulationMesh", "Importing simulation mesh..."))
1098   Объявляет — const FUsdStageInfo StageInfo(UsdStage);
1099   Объявляет — const int AxesOrder[] = { 0, (StageInfo.UpAxis == EUsdUpAxis::ZAxis) ? 1 : 2, (StageInfo.UpAxis == EUsdUpAxis::ZAxis) ? 2 : 1 };
1100   Объявляет — const int WindingOrder[] = { 0, (StageInfo.UpAxis == EUsdUpAxis::ZAxis) ? 2 : 1, (StageInfo.UpAxis == EUsdUpAxis::ZAxis) ? 1 : 2 };
1101   Объявляет — const float CentimetersPerUnit = StageInfo.MetersPerUnit * 100.f;
1104   Объявляет — TArray<TArray<FIntVector2>> SeamStitches;
1105   Объявляет — TArray<TArray<FIntVector2>> SeamPatterns;
1107   Объявляет — const UE::FSdfPath SewingsPath = UE::FSdfPath(UE::FSdfPath::AbsoluteRootPath()).AppendChild(TEXT("SimulationData")).AppendChild(TEXT("Sewings"));
1108   Если (const UE::FUsdPrim SewingsPrim = UsdStage.GetPrimAtPath(SewingsPath))
1110     Объявляет — const TArray<UE::FUsdPrim> SewingsPrimChildren = SewingsPrim.GetChildren();
1111     Объявляет — const int32 NumSewingsPrimChildren = SewingsPrimChildren.Num();
1112     Вызывает SeamStitches.Reserve(NumSewingsPrimChildren)
1113     Вызывает SeamPatterns.Reserve(NumSewingsPrimChildren)
1115     Перебор — for (const UE::FUsdPrim& SewingPrim : SewingsPrimChildren)
1117       Объявляет — const UE::FUsdAttribute PLIndexPairAttr = SewingPrim.GetAttribute(TEXT("PLIndexPair"));
1118       Если (PLIndexPairAttr.HasValue() && PLIndexPairAttr.GetTypeName() == TEXT("int4[]"))
1120         Объявляет — UE::FVtValue Value;
1121         Вызывает PLIndexPairAttr.Get(Value)
1122         Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1123         Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1125           Если (const int32 NumSewings = ConvertedVtValue.Entries.Num())
1127             Объявляет — TArray<FIntVector2> SewingPatterns;
1128             Объявляет — TArray<FIntVector2> SewingStitches;
1129             Вызывает SewingPatterns.SetNumUninitialized(NumSewings)
1130             Вызывает SewingStitches.SetNumUninitialized(NumSewings)
1132             Вызывает check(ConvertedVtValue.Entries[0].Num() == 4)
1133             Вызывает check(ConvertedVtValue.Entries[0][0].IsType<int32>())
1135             Цикл — for (int32 Index = 0; Index < NumSewings; ++Index)
1137               Записывает в SewingPatterns[Index] значение FIntVector2( ConvertedVtValue.Entries[Index][0].Get<int32>(), ConvertedVtValue.Entries[Index][2].Get<int32>())
1140               Записывает в SewingStitches[Index] значение FIntVector2( ConvertedVtValue.Entries[Index][1].Get<int32>(), ConvertedVtValue.Entries[Index][3].Get<int32>())
1144               Вызывает UE_LOGF( LogChaosClothAssetDataflowNodes, VeryVerbose, "Sewing %d:%d-%d:%d", SewingPatterns[Index][0], SewingStitches[Index][0], SewingPatterns[Index][1], SewingStitches[Index][1])
1154             Вызывает SeamPatterns.Emplace(MoveTemp(SewingPatterns))
1155             Вызывает SeamStitches.Emplace(MoveTemp(SewingStitches))
1162   Объявляет — auto FillIntDatas = [](const UE::FUsdPrim& UsdPrim, const FString& DatasName, uint32& IntDatas) { const UE::FUsdAttribute IntDatasAttr = UsdPrim.GetAttribute(*DatasName); if (IntDatasAttr.HasValue() && IntDatasAttr.GetTypeName() == TEXT("uint")) { UE::FVtValue Value; IntDatasAttr.Get(Value); const TOptional<uint32> Optional = UsdUtils::GetUnderlyingValue<uint32>(Value); IntDatas = Optional.IsSet() ? Optional.GetValue() : 0; } };
1173   Объявляет — auto FillFloatDatas = [](const UE::FUsdPrim& UsdPrim, const FString& DatasName, float& FloatDatas) { const UE::FUsdAttribute FloatDatasAttr = UsdPrim.GetAttribute(*DatasName); if (FloatDatasAttr.HasValue() && FloatDatasAttr.GetTypeName() == TEXT("float")) { UE::FVtValue Value; FloatDatasAttr.Get(Value); const TOptional<float> Optional = UsdUtils::GetUnderlyingValue<float>(Value); FloatDatas = Optional.IsSet() ? Optional.GetValue() : 0.0f; } };
1184   Объявляет — auto FillVectorDatas = [&AxesOrder](const UE::FUsdPrim& UsdPrim, const FString& DatasName, FVector3f& VectorDatas) { const UE::FUsdAttribute VectorDatasAttr = UsdPrim.GetAttribute(*DatasName); if (VectorDatasAttr.HasValue() && VectorDatasAttr.GetTypeName() == TEXT("float3")) { UE::FVtValue Value; VectorDatasAttr.Get(Value); UsdUtils::FConvertedVtValue ConvertedVtValue; if (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && !ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty) { VectorDatas = FVector3f(ConvertedVtValue.Entries[0][AxesOrder[0]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[1]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[2]].Get<float>()); } } };
1201   Объявляет — auto FillFloatArrayDatas = [](const UE::FUsdPrim& UsdPrim, const FString& DatasName, TArray<float>& FloatArrayDatas) { const UE::FUsdAttribute FloatArrayDatasAttr = UsdPrim.GetAttribute(*DatasName); if (FloatArrayDatasAttr.HasValue() && FloatArrayDatasAttr.GetTypeName() == TEXT("float[]")) { UE::FVtValue Value; FloatArrayDatasAttr.Get(Value); UsdUtils::FConvertedVtValue ConvertedVtValue; if (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty) { if (const int32 NumEntries = ConvertedVtValue.Entries.Num()) { for (int32 Index = 0; Index < NumEntries; ++Index) { FloatArrayDatas.Add(ConvertedVtValue.Entries[Index][0].Get<float>()); } } } } };
1222   Объявляет — auto FillIntArrayDatas = [](const UE::FUsdPrim& UsdPrim, const FString& DatasName, TArray<int32>& IntArrayDatas) { const UE::FUsdAttribute IntArrayDatasAttr = UsdPrim.GetAttribute(*DatasName); if (IntArrayDatasAttr.HasValue() && IntArrayDatasAttr.GetTypeName() == TEXT("int[]")) { UE::FVtValue Value; IntArrayDatasAttr.Get(Value); UsdUtils::FConvertedVtValue ConvertedVtValue; if (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty) { if (const int32 NumTriangles = ConvertedVtValue.Entries.Num()) { for (int32 Index = 0; Index < NumTriangles; ++Index) { IntArrayDatas.Add(ConvertedVtValue.Entries[Index][0].Get<int32>()); } } } } };
1244   Объявляет — const UE::FSdfPath SimulationPropertiesPath = UE::FSdfPath(UE::FSdfPath::AbsoluteRootPath()).AppendChild(TEXT("SimulationData")).AppendChild(TEXT("SimulationProperties"));
1245   Если (const UE::FUsdPrim SimulationPropertiesPrim = UsdStage.GetPrimAtPath(SimulationPropertiesPath))
1247     Объявляет — float AirDamping = 0.1f;
1248     Вызывает FillFloatDatas(SimulationPropertiesPrim, TEXT("AirDamping"), AirDamping)
1250     Объявляет — FVector3f Gravity(0.0f, 0.0f, -9810.0f);
1251     Вызывает FillVectorDatas(SimulationPropertiesPrim, TEXT("Gravity"), Gravity)
1253     Объявляет — float TimeStep = 0.033f;
1254     Вызывает FillFloatDatas(SimulationPropertiesPrim, TEXT("TimeStep"), TimeStep)
1256     Объявляет — uint32 SubSteps = 1;
1257     Вызывает FillIntDatas(SimulationPropertiesPrim, TEXT("SubStepCount"), SubSteps)
1259     Объявляет — static constexpr float GravityScaling = 1e-1f;
1261     Вызывает ClothFacade.SetSolverGravity(Gravity * GravityScaling)
1262     Вызывает ClothFacade.SetSolverAirDamping(AirDamping)
1263     Вызывает ClothFacade.SetSolverTimeStep(TimeStep)
1264     Вызывает ClothFacade.SetSolverSubSteps(SubSteps)
1268   Объявляет — TArray<uint32> FabricIds;
1269   Объявляет — const UE::FSdfPath FabricsPath = UE::FSdfPath(UE::FSdfPath::AbsoluteRootPath()).AppendChild(TEXT("SimulationData")).AppendChild(TEXT("Fabrics"));
1270   Если (const UE::FUsdPrim FabricsPrim = UsdStage.GetPrimAtPath(FabricsPath))
1272     Перебор — for (const UE::FUsdPrim& FabricPrim : FabricsPrim.GetChildren())
1274       Объявляет — float BendingBiasLeft = 0.0f;
1275       Вызывает FillFloatDatas(FabricPrim, TEXT("BendingBiasLeft"), BendingBiasLeft)
1277       Объявляет — float BendingBiasRight = 0.0f;
1278       Вызывает FillFloatDatas(FabricPrim, TEXT("BendingBiasRight"), BendingBiasRight)
1280       Объявляет — float BendingWarp = 0.0f;
1281       Вызывает FillFloatDatas(FabricPrim, TEXT("BendingWarp"), BendingWarp)
1283       Объявляет — float BendingWeft = 0.0f;
1284       Вызывает FillFloatDatas(FabricPrim, TEXT("BendingWeft"), BendingWeft)
1286       Объявляет — float BucklingRatioBiasLeft = 0.0f;
1287       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingRatioBiasLeft"), BucklingRatioBiasLeft)
1289       Объявляет — float BucklingRatioBiasRight = 0.0f;
1290       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingRatioBiasRight"), BucklingRatioBiasRight)
1292       Объявляет — float BucklingRatioWarp = 0.0f;
1293       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingRatioWarp"), BucklingRatioWarp)
1295       Объявляет — float BucklingRatioWeft = 0.0f;
1296       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingRatioWeft"), BucklingRatioWeft)
1298       Объявляет — float BucklingStiffnessBiasLeft = 0.0f;
1299       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingStiffnessBiasLeft"), BucklingStiffnessBiasLeft)
1301       Объявляет — float BucklingStiffnessBiasRight = 0.0f;
1302       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingStiffnessBiasRight"), BucklingStiffnessBiasRight)
1304       Объявляет — float BucklingStiffnessWarp = 0.0f;
1305       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingStiffnessWarp"), BucklingStiffnessWarp)
1307       Объявляет — float BucklingStiffnessWeft = 0.0f;
1308       Вызывает FillFloatDatas(FabricPrim, TEXT("BucklingStiffnessWeft"), BucklingStiffnessWeft)
1310       Объявляет — float Density = 0.0f;
1311       Вызывает FillFloatDatas(FabricPrim, TEXT("Density"), Density)
1313       Объявляет — float Friction = 0.0f;
1314       Вызывает FillFloatDatas(FabricPrim, TEXT("Friction"), Friction)
1316       Объявляет — float Damping = 0.0f;
1317       Вызывает FillFloatDatas(FabricPrim, TEXT("InternalDamping"), Damping)
1319       Объявляет — float Thickness = 0.0f;
1320       Вызывает FillFloatDatas(FabricPrim, TEXT("Thickness"), Thickness)
1322       Объявляет — float ShearLeft = 0.0f;
1323       Вызывает FillFloatDatas(FabricPrim, TEXT("ShearLeft"), ShearLeft)
1325       Объявляет — float ShearRight = 0.0f;
1326       Вызывает FillFloatDatas(FabricPrim, TEXT("ShearRight"), ShearRight)
1328       Объявляет — float StretchWarp = 0.0f;
1329       Вызывает FillFloatDatas(FabricPrim, TEXT("StretchWarp"), StretchWarp)
1331       Объявляет — float StretchWeft = 0.0f;
1332       Вызывает FillFloatDatas(FabricPrim, TEXT("StretchWeft"), StretchWeft)
1334       Объявляет — uint32 FabricId = 0;
1335       Вызывает FillIntDatas(FabricPrim, TEXT("FabricId"), FabricId)
1337       Объявляет — FCollectionClothFabricFacade Fabric = ClothFacade.AddGetFabric();
1339       Объявляет — static constexpr float BendingScaling = 1e-5f;
1340       Объявляет — static constexpr float StretchShearScaling = 1e-3f;
1341       Объявляет — static constexpr float DensityScaling = 1e+3f;
1342       Объявляет — static constexpr float ThicknessScaling = 1e-1f;
1344       Объявляет — FCollectionClothFabricFacade::FAnisotropicData BendingStiffness( BendingWeft * BendingScaling, BendingWarp * BendingScaling, 0.5f * (BendingBiasLeft + BendingBiasRight) * BendingScaling);
1347       Объявляет — FCollectionClothFabricFacade::FAnisotropicData StretchStiffness( StretchWeft * StretchShearScaling, StretchWarp * StretchShearScaling, 0.5f * (ShearLeft + ShearRight) * StretchShearScaling);
1351       Объявляет — const float BucklingRatio = (BucklingRatioWeft + BucklingRatioWarp + 0.5f * (BucklingRatioBiasLeft + BucklingRatioBiasRight)) / 3.0f;
1354       Объявляет — FCollectionClothFabricFacade::FAnisotropicData BucklingStiffness = BucklingRatio < UE_SMALL_NUMBER ? BendingStiffness : FCollectionClothFabricFacade::FAnisotropicData( BendingStiffness.Weft * BucklingStiffnessWeft, BendingStiffness.Warp * BucklingStiffnessWarp, BendingStiffness.Bias * 0.5f * (BucklingStiffnessBiasLeft + BucklingStiffnessBiasRight));
1361       Вызывает Fabric.Initialize(BendingStiffness, BucklingRatio, BucklingStiffness, StretchStiffness, Density * DensityScaling, Friction, Damping, 0.0f, 0, Thickness * ThicknessScaling)
1364       Вызывает FabricIds.Add(FabricId)
1369   Объявляет — const UE::FSdfPath PatternsPath = UE::FSdfPath(UE::FSdfPath::AbsoluteRootPath()).AppendChild(TEXT("SimulationData")).AppendChild(TEXT("Patterns"));
1370   Если (const UE::FUsdPrim PatternsPrim = UsdStage.GetPrimAtPath(PatternsPath))
1372     Перебор — for (const UE::FUsdPrim& PatternPrim : PatternsPrim.GetChildren())
1374       Объявляет — uint32 TriangleCount = 0;
1375       Вызывает FillIntDatas(PatternPrim, TEXT("TriangleCount"), TriangleCount)
1377       Объявляет — uint32 VertexCount = 0;
1378       Вызывает FillIntDatas(PatternPrim, TEXT("VertexCount"), VertexCount)
1380       Объявляет — uint32 PatternId = 0;
1381       Вызывает FillIntDatas(PatternPrim, TEXT("PatternId"), PatternId)
1383       Объявляет — uint32 FabricIndex = 0;
1384       Если (UE::FUsdRelationship Relationship = PatternPrim.GetRelationship(TEXT("fabric")))
1386         Объявляет — TArray<UE::FSdfPath> TargetsPath;
1387         Если (Relationship.GetTargets(TargetsPath))
1389           Если (TargetsPath.Num() > 0)
1391             Объявляет — UE::FUsdPrim FabricPrim = PatternPrim.GetStage().GetPrimAtPath(TargetsPath[0]);
1393             Объявляет — uint32 FabricId = 0;
1394             Вызывает FillIntDatas(FabricPrim, TEXT("FabricId"), FabricId)
1397             Записывает в FabricIndex значение FabricIds.Find(FabricId)
1402       Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, Display, "Found SimPattern %ls, ID %d: %d triangles, %d vertices", *PatternPrim.GetName().ToString(), PatternId, TriangleCount, VertexCount)
1406       Объявляет — TArray<FVector2f> RestPositions2D;
1407       Объявляет — const UE::FUsdAttribute RestPositions2DAttr = PatternPrim.GetAttribute(TEXT("RestPositions2D"));
1408       Если (RestPositions2DAttr.HasValue() && RestPositions2DAttr.GetTypeName() == TEXT("float2[]"))
1410         Объявляет — UE::FVtValue Value;
1411         Вызывает RestPositions2DAttr.Get(Value)
1412         Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1413         Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1415           Вызывает RestPositions2D.SetNum(ConvertedVtValue.Entries.Num())
1416           Вызывает check(ConvertedVtValue.Entries[0].Num() == 2)
1417           Вызывает check(ConvertedVtValue.Entries[0][0].IsType<float>())
1419           Цикл — for (int32 Index = 0; Index < RestPositions2D.Num(); ++Index)
1421             Записывает в RestPositions2D[Index] значение FVector2f( ConvertedVtValue.Entries[Index][0].Get<float>(), ConvertedVtValue.Entries[Index][1].Get<float>())
1425             Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, VeryVerbose, "RestPositions2D %f %f", RestPositions2D[Index][0], RestPositions2D[Index][1])
1431       Вызывает ensure(RestPositions2D.Num() == (int32)VertexCount)
1433       Объявляет — TArray<FVector3f> DrapedPositions3D;
1434       Объявляет — const UE::FUsdAttribute DrapedPositions3DAttr = PatternPrim.GetAttribute(TEXT("DrapedPositions3D"));
1435       Если (DrapedPositions3DAttr.HasValue() && DrapedPositions3DAttr.GetTypeName() == TEXT("float3[]"))
1437         Объявляет — UE::FVtValue Value;
1438         Вызывает DrapedPositions3DAttr.Get(Value)
1439         Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1440         Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1442           Вызывает DrapedPositions3D.SetNum(ConvertedVtValue.Entries.Num())
1443           Вызывает check(ConvertedVtValue.Entries[0].Num() == 3)
1444           Вызывает check(ConvertedVtValue.Entries[0][0].IsType<float>())
1446           Цикл — for (int32 Index = 0; Index < DrapedPositions3D.Num(); ++Index)
1448             Записывает в DrapedPositions3D[Index] значение FVector3f( ConvertedVtValue.Entries[Index][AxesOrder[0]].Get<float>(), ConvertedVtValue.Entries[Index][AxesOrder[1]].Get<float>(), ConvertedVtValue.Entries[Index][AxesOrder[2]].Get<float>()) * CentimetersPerUnit
1453             Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, VeryVerbose, "RestPositions2D %f %f %f", DrapedPositions3D[Index][0], DrapedPositions3D[Index][1], DrapedPositions3D[Index][2])
1459       Вызывает ensure(DrapedPositions3D.Num() == (int32)VertexCount)
1461       Объявляет — TArray<FIntVector3> TriangleToVertexIndex;
1462       Объявляет — const UE::FUsdAttribute TriangleToVertexIndexAttr = PatternPrim.GetAttribute(TEXT("TriangleToVertexIndex"));
1463       Если (TriangleToVertexIndexAttr.HasValue() && TriangleToVertexIndexAttr.GetTypeName() == TEXT("int3[]"))
1465         Объявляет — UE::FVtValue Value;
1466         Вызывает TriangleToVertexIndexAttr.Get(Value)
1467         Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1468         Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1470           Вызывает TriangleToVertexIndex.SetNum(ConvertedVtValue.Entries.Num())
1471           Вызывает check(ConvertedVtValue.Entries[0].Num() == 3)
1472           Вызывает check(ConvertedVtValue.Entries[0][0].IsType<int32>())
1474           Цикл — for (int32 Index = 0; Index < TriangleToVertexIndex.Num(); ++Index)
1476             Записывает в TriangleToVertexIndex[Index] значение FIntVector3( ConvertedVtValue.Entries[Index][WindingOrder[0]].Get<int32>(), ConvertedVtValue.Entries[Index][WindingOrder[1]].Get<int32>(), ConvertedVtValue.Entries[Index][WindingOrder[2]].Get<int32>())
1481             Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, VeryVerbose, "TriangleToVertexIndex %d %d %d", TriangleToVertexIndex[Index][0], TriangleToVertexIndex[Index][1], TriangleToVertexIndex[Index][2])
1487       Вызывает ensure(TriangleToVertexIndex.Num() == (int32)TriangleCount)
1490       Если (TriangleCount && VertexCount)
1493         Объявляет — TArray<FIntVector3> OutTriangleToVertexIndex;
1494         Объявляет — TArray<FVector2f> OutRestPositions2D;
1495         Объявляет — TArray<FVector3f> OutDrapedPositions3D;
1496         Объявляет — TArray<int32> OutIndices;
1498         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bHasRepairedTriangles = FClothDataflowTools::RemoveDegenerateTriangles( TriangleToVertexIndex, RestPositions2D, DrapedPositions3D, OutTriangleToVertexIndex, OutRestPositions2D, OutDrapedPositions3D, OutIndices);
1509         Записывает в bHasRepairedTriangles значение FClothDataflowTools::RemoveDuplicateTriangles(OutTriangleToVertexIndex) || bHasRepairedTriangles
1510         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Add the new pattern const int32 SimPatternIndex = ClothFacade.AddSimPattern();
1514         Объявляет — FCollectionClothSimPatternFacade SimPattern = ClothFacade.GetSimPattern(SimPatternIndex);
1515         Вызывает SimPattern.Initialize(OutRestPositions2D, OutDrapedPositions3D, OutTriangleToVertexIndex, FabricIndex)
1518         Вызывает check(SeamPatterns.Num() == SeamStitches.Num())
1519         Цикл — for (int32 SeamIndex = 0; SeamIndex < SeamStitches.Num(); ++SeamIndex)
1521           Вызывает check(SeamPatterns[SeamIndex].Num() == SeamStitches[SeamIndex].Num())
1523           Цикл — for (int32 StitchIndex = 0; StitchIndex < SeamStitches[SeamIndex].Num(); ++StitchIndex)
1525             Объявляет — FIntVector2& SeamPattern = SeamPatterns[SeamIndex][StitchIndex];
1526             Объявляет — FIntVector2& SeamStitch = SeamStitches[SeamIndex][StitchIndex];
1528             Цикл — for (int32 Side = 0; Side < 2; ++Side)
1530               Если (SeamPattern[Side] == (int32)PatternId)
1532                 Записывает в SeamPattern[Side] значение INDEX_NONE
1533                 Записывает в SeamStitch[Side] значение OutIndices[SeamStitch[Side]] + SimPattern.GetSimVertices2DOffset()
1540         Если (bHasRepairedTriangles)
1543           Объявляет — const FName WeightMapName(TEXT("_RepairedTriangles"));
1544           Объявляет — const TConstArrayView<int32> SimVertex3DLookup = static_cast<FCollectionClothSimPatternConstFacade&>(SimPattern).GetSimVertex3DLookup();
1545           Вызывает ClothFacade.AddWeightMap(WeightMapName)
1546           Объявляет — const TArrayView<float> WeightMap = ClothFacade.GetWeightMap(WeightMapName);
1548           Цикл — for (int32 TriangleIndex = 0, OutTriangleIndex = 0; OutTriangleIndex < OutTriangleToVertexIndex.Num(); ++TriangleIndex)
1550             Объявляет — const int32 Index0 = OutIndices[TriangleToVertexIndex[TriangleIndex][0]];
1551             Объявляет — const int32 Index1 = OutIndices[TriangleToVertexIndex[TriangleIndex][1]];
1552             Объявляет — const int32 Index2 = OutIndices[TriangleToVertexIndex[TriangleIndex][2]];
1554             Если (Index0 == OutTriangleToVertexIndex[OutTriangleIndex][0] && Index1 == OutTriangleToVertexIndex[OutTriangleIndex][1] && Index2 == OutTriangleToVertexIndex[OutTriangleIndex][2])
1558               Операция — ++OutTriangleIndex
1560             Иначе
1562               Записывает в WeightMap[SimVertex3DLookup[Index0]] значение WeightMap[SimVertex3DLookup[Index1]] = WeightMap[SimVertex3DLookup[Index2]] = 1.f
1571   Объявляет — const UE::FSdfPath TrianglesPath = UE::FSdfPath(UE::FSdfPath::AbsoluteRootPath()).AppendChild(TEXT("SimulationData")).AppendChild(TEXT("Triangles"));
1572   Если (const UE::FUsdPrim TrianglesPrim = UsdStage.GetPrimAtPath(TrianglesPath))
1574     Объявляет — const int32 NumSimFaces = ClothFacade.GetNumSimFaces();
1576     Объявляет — TArray<float> TrianglesCollisionThickness;
1577     Вызывает TrianglesCollisionThickness.Reserve(NumSimFaces)
1578     Вызывает FillFloatArrayDatas(TrianglesPrim, TEXT("CollisionThickness"), TrianglesCollisionThickness)
1580     Объявляет — TArray<int32> TrianglesPatternLayer;
1581     Вызывает TrianglesPatternLayer.Reserve(NumSimFaces)
1582     Вызывает FillIntArrayDatas(TrianglesPrim, TEXT("Layer"), TrianglesPatternLayer)
1584     Объявляет — TArray<float> TrianglesPatternPressure;
1585     Вызывает TrianglesPatternPressure.Reserve(NumSimFaces)
1586     Вызывает FillFloatArrayDatas(TrianglesPrim, TEXT("Pressure"), TrianglesPatternPressure)
1588     Если (TrianglesCollisionThickness.Num() == TrianglesPatternLayer.Num() && TrianglesCollisionThickness.Num() == TrianglesPatternPressure.Num() && TrianglesCollisionThickness.Num() == NumSimFaces)
1593       Операция — struct FFabricPatternDatas { float PatternPressure; int32 PatternLayer; float CollisionThickness; int32 FabricIndex; }
1600       Объявляет — const int32 NumPatterns = ClothFacade.GetNumSimPatterns();
1601       Объявляет — TArray<TArray<FFabricPatternDatas>> FabricPatternDatas;
1602       Вызывает FabricPatternDatas.SetNum(ClothFacade.GetNumFabrics())
1603       Цикл — for (int32 PatternIndex = 0; PatternIndex < NumPatterns; ++PatternIndex)
1605         Объявляет — FCollectionClothSimPatternFacade PatternFacade = ClothFacade.GetSimPattern(PatternIndex);
1607         Объявляет — const int32 PatternFacesStart = PatternFacade.GetSimFacesOffset();
1608         Объявляет — const int32 PatternFacesEnd = PatternFacade.GetNumSimFaces() + PatternFacesStart;
1610         Объявляет — float CollisionThickness = 0.0;
1611         Объявляет — float PatternPressure = 0.0;
1612         Объявляет — int32 PatternLayer = (PatternFacade.GetNumSimFaces() > 0) ? TrianglesPatternLayer[PatternFacesStart] : INDEX_NONE;
1613         Объявляет — bool bHasUniformLayer = true;
1614         Цикл — for (int32 PatternFaceIndex = PatternFacesStart; PatternFaceIndex < PatternFacesEnd; ++PatternFaceIndex)
1616           Обновляет CollisionThickness операцией += с TrianglesCollisionThickness[PatternFaceIndex]
1617           Обновляет PatternPressure операцией += с TrianglesPatternPressure[PatternFaceIndex]
1618           Записывает в bHasUniformLayer значение (TrianglesPatternLayer[PatternFaceIndex] != PatternLayer) ? false : bHasUniformLayer
1620         Записывает в PatternLayer значение !bHasUniformLayer ? INDEX_NONE : PatternLayer
1621         Обновляет CollisionThickness операцией /= с PatternFacade.GetNumSimFaces()
1622         Обновляет PatternPressure операцией /= с PatternFacade.GetNumSimFaces()
1624         Объявляет — static constexpr float ThicknessScaling = 1e-1f;
1625         Обновляет CollisionThickness операцией *= с ThicknessScaling
1627         Объявляет — const int32 FabricIndex = PatternFacade.GetFabricIndex();
1628         Если (FabricIndex >= 0 && FabricIndex < ClothFacade.GetNumFabrics())
1630           Объявляет — FCollectionClothFabricFacade OldFabricFacade = ClothFacade.GetFabric(FabricIndex);
1631           Если (FabricPatternDatas[FabricIndex].IsEmpty())
1634             Вызывает OldFabricFacade.Initialize(OldFabricFacade, PatternPressure, PatternLayer, CollisionThickness)
1637             Вызывает FabricPatternDatas[FabricIndex].Add({ PatternPressure, PatternLayer, CollisionThickness, FabricIndex })
1639           Иначе
1641             Объявляет — bool bFoundMatchingFabric = false;
1642             Перебор — for (FFabricPatternDatas& PatternDatas : FabricPatternDatas[FabricIndex])
1645               Если ((PatternDatas.CollisionThickness == CollisionThickness) && (PatternDatas.PatternLayer == PatternLayer) && (PatternDatas.PatternPressure == PatternPressure))
1647                 Записывает в bFoundMatchingFabric значение true
1648                 Вызывает PatternFacade.SetFabricIndex(PatternDatas.FabricIndex)
1649                 Выходит из ближайшего цикла или switch — break;
1652             Если (!bFoundMatchingFabric)
1654               Объявляет — FCollectionClothFabricFacade NewFabricFacade = ClothFacade.AddGetFabric();
1655               Вызывает NewFabricFacade.Initialize(OldFabricFacade, PatternPressure, PatternLayer, CollisionThickness)
1658               Вызывает FabricPatternDatas[FabricIndex].Add({ PatternPressure, PatternLayer, CollisionThickness, NewFabricFacade.GetElementIndex() })
1659               Вызывает PatternFacade.SetFabricIndex(NewFabricFacade.GetElementIndex())
1668   Вызывает FClothDataflowTools::RemoveDuplicateStitches(SeamStitches)
1671   Цикл — for (int32 SeamIndex = 0; SeamIndex < SeamStitches.Num(); ++SeamIndex)
1673     Объявляет — FCollectionClothSeamFacade Seam = ClothFacade.AddGetSeam();
1674     Вызывает Seam.Initialize(SeamStitches[SeamIndex])
1678   Объявляет — constexpr bool bBindSimMesh = true;
1679   Объявляет — constexpr bool bBindRenderMesh = false;
1680   Вызывает FClothGeometryTools::BindMeshToRootBone(OutClothCollection, bBindSimMesh, bBindRenderMesh)
1682 Возвращает true
```

<a id="sym-118595"></a>

## UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990402

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1163 · function

```
UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990402(const UE::FUsdPrim& UsdPrim, const FString& DatasName, uint32& IntDatas)
```

Лямбда AST · строки 1163–1172

```
1162 Захват лямбды — []
1164 Объявляет — const UE::FUsdAttribute IntDatasAttr = UsdPrim.GetAttribute(*DatasName);
1165 Если (IntDatasAttr.HasValue() && IntDatasAttr.GetTypeName() == TEXT("uint"))
1167   Объявляет — UE::FVtValue Value;
1168   Вызывает IntDatasAttr.Get(Value)
1169   Объявляет — const TOptional<uint32> Optional = UsdUtils::GetUnderlyingValue<uint32>(Value);
1170   Записывает в IntDatas значение Optional.IsSet() ? Optional.GetValue() : 0
```

<a id="sym-118596"></a>

## UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990502

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1174 · function

```
UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990502(const UE::FUsdPrim& UsdPrim, const FString& DatasName, float& FloatDatas)
```

Лямбда AST · строки 1174–1183

```
1173 Захват лямбды — []
1175 Объявляет — const UE::FUsdAttribute FloatDatasAttr = UsdPrim.GetAttribute(*DatasName);
1176 Если (FloatDatasAttr.HasValue() && FloatDatasAttr.GetTypeName() == TEXT("float"))
1178   Объявляет — UE::FVtValue Value;
1179   Вызывает FloatDatasAttr.Get(Value)
1180   Объявляет — const TOptional<float> Optional = UsdUtils::GetUnderlyingValue<float>(Value);
1181   Записывает в FloatDatas значение Optional.IsSet() ? Optional.GetValue() : 0.0f
```

<a id="sym-118597"></a>

## UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990602

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1185 · function

```
UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990602(const UE::FUsdPrim& UsdPrim, const FString& DatasName, FVector3f& VectorDatas)
```

Лямбда AST · строки 1185–1199

```
1184 Захват лямбды — [&AxesOrder]
1186 Объявляет — const UE::FUsdAttribute VectorDatasAttr = UsdPrim.GetAttribute(*DatasName);
1187 Если (VectorDatasAttr.HasValue() && VectorDatasAttr.GetTypeName() == TEXT("float3"))
1189   Объявляет — UE::FVtValue Value;
1190   Вызывает VectorDatasAttr.Get(Value)
1191   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1192   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && !ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1194     Записывает в VectorDatas значение FVector3f(ConvertedVtValue.Entries[0][AxesOrder[0]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[1]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[2]].Get<float>())
```

<a id="sym-118598"></a>

## UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990702

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1202 · function

```
UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990702(const UE::FUsdPrim& UsdPrim, const FString& DatasName, TArray<float>& FloatArrayDatas)
```

Лямбда AST · строки 1202–1220

```
1201 Захват лямбды — []
1203 Объявляет — const UE::FUsdAttribute FloatArrayDatasAttr = UsdPrim.GetAttribute(*DatasName);
1204 Если (FloatArrayDatasAttr.HasValue() && FloatArrayDatasAttr.GetTypeName() == TEXT("float[]"))
1206   Объявляет — UE::FVtValue Value;
1207   Вызывает FloatArrayDatasAttr.Get(Value)
1208   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1209   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1211     Если (const int32 NumEntries = ConvertedVtValue.Entries.Num())
1213       Цикл — for (int32 Index = 0; Index < NumEntries; ++Index)
1215         Вызывает FloatArrayDatas.Add(ConvertedVtValue.Entries[Index][0].Get<float>())
```

<a id="sym-118599"></a>

## UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990802

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1223 · function

```
UE::Chaos::ClothAsset::Private::ImportFromFile_Schemaless::__anonb91d42990802(const UE::FUsdPrim& UsdPrim, const FString& DatasName, TArray<int32>& IntArrayDatas)
```

Лямбда AST · строки 1223–1241

```
1222 Захват лямбды — []
1224 Объявляет — const UE::FUsdAttribute IntArrayDatasAttr = UsdPrim.GetAttribute(*DatasName);
1225 Если (IntArrayDatasAttr.HasValue() && IntArrayDatasAttr.GetTypeName() == TEXT("int[]"))
1227   Объявляет — UE::FVtValue Value;
1228   Вызывает IntArrayDatasAttr.Get(Value)
1229   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
1230   Если (UsdToUnreal::ConvertValue(Value, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
1232     Если (const int32 NumTriangles = ConvertedVtValue.Entries.Num())
1234       Цикл — for (int32 Index = 0; Index < NumTriangles; ++Index)
1236         Вызывает IntArrayDatas.Add(ConvertedVtValue.Entries[Index][0].Get<int32>())
```

<a id="sym-118600"></a>

## __anonb91d42990902

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1691 · function

```
__anonb91d42990902(UE::Dataflow::FContext& )
```

Лямбда AST · строки 1691–1705

```
1690 Захват лямбды — [this, OwningObject = InParam.OwningObject]
1692 Объявляет — const FString AssetPath = OwningObject ? OwningObject->GetPackage()->GetPathName() : FString();
1693 Объявляет — FText ErrorText;
1694 Если (!ImportUsdFile(UsdFile.FilePath, AssetPath, ErrorText))
1696   Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, Display, "No valid USD Cloth Schema was found in file '%ls': %ls. Will now fallback to the legacy schema-less USD import.", *UsdFile.FilePath, *ErrorText.ToString())
1698   Если (!ImportUsdFile_Schemaless(UsdFile.FilePath, AssetPath, ErrorText))
1700     Вызывает UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(*this, LOCTEXT("FailedToImportUsdFileHeadline", "Failed to import USD file from file."), FText::Format(LOCTEXT("FailedToImportUsdDetails", "Error while importing USD cloth from file '{0}':\n{1}"), FText::FromString(UsdFile.FilePath), ErrorText))
```

<a id="sym-118601"></a>

## __anonb91d42990a02

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1708 · function

```
__anonb91d42990a02(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 1708–1710

```
1707 Захват лямбды — [this]
1709 Вызывает UsdFile.Execute(Context)
```

<a id="sym-118602"></a>

## __anonb91d42990b02

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1713 · function

```
__anonb91d42990b02(UE::Dataflow::FContext& )
```

Лямбда AST · строки 1713–1723

```
1712 Захват лямбды — [this]
1714 Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
1715 Объявляет — FText ErrorText;
1716 Если (!ImportSimStaticMesh(ClothCollection, ErrorText))
1718   Вызывает UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(*this, LOCTEXT("FailedToImportSimMeshHeadline", "Failed to reload the simulation static mesh."), FText::Format(LOCTEXT("FailedToImportSimMeshDetails", "Error while re-importing the simulation mesh from static mesh '{0}':\n{1}"), FText::FromString(ImportedSimStaticMesh->GetName()), ErrorText))
1722 Записывает в Collection значение MoveTemp(*ClothCollection)
```

<a id="sym-118603"></a>

## __anonb91d42990c02

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1726 · function

```
__anonb91d42990c02(UE::Dataflow::FContext& )
```

Лямбда AST · строки 1726–1736

```
1725 Захват лямбды — [this]
1727 Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
1728 Объявляет — FText ErrorText;
1729 Если (!ImportRenderStaticMesh(ClothCollection, ErrorText))
1731   Вызывает UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(*this, LOCTEXT("FailedToImportRenderMeshHeadline", "Failed to reload the render static mesh."), FText::Format(LOCTEXT("FailedToImportRenderMeshDetails", "Error while re-importing the render mesh from static mesh '{0}':\n{1}"), FText::FromString(ImportedRenderStaticMesh->GetName()), ErrorText))
1735 Записывает в Collection значение MoveTemp(*ClothCollection)
```

<a id="sym-118604"></a>

## FChaosClothAssetUSDImportNode_v3::FChaosClothAssetUSDImportNode_v3

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1687 · function

```
FChaosClothAssetUSDImportNode_v3::FChaosClothAssetUSDImportNode_v3(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 1687–1747

```
1688 Инициализирует — : FDataflowNode(InParam, InGuid) , UsdFile( FDataflowFunctionProperty::FDelegate::CreateLambda([this, OwningObject = InParam.OwningObject](UE::Dataflow::FContext& /*Context*/) { const FString AssetPath = OwningObject ? OwningObject->GetPackage()->GetPathName() : FString(); FText ErrorText; if (!ImportUsdFile(UsdFile.FilePath, AssetPath, ErrorText)) { UE_LOGF(LogChaosClothAssetDataflowNodes, Display, "No valid USD Cloth Schema was found in file '%ls': %ls. Will now fallback to the legacy schema-less USD import.", *UsdFile.FilePath, *ErrorText.ToString()); if (!ImportUsdFile_Schemaless(UsdFile.FilePath, AssetPath, ErrorText)) { UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(*this, LOCTEXT("FailedToImportUsdFileHeadline", "Failed to import USD file from file."), FText::Format(LOCTEXT("FailedToImportUsdDetails", "Error while importing USD cloth from file '{0}':\n{1}"), FText::FromString(UsdFile.FilePath), ErrorText)); } } })) , ReimportUsdFile( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { UsdFile.Execute(Context); })) , ReloadSimStaticMesh( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& /*Context*/) { const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection)); FText ErrorText; if (!ImportSimStaticMesh(ClothCollection, ErrorText)) { UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(*this, LOCTEXT("FailedToImportSimMeshHeadline", "Failed to reload the simulation static mesh."), FText::Format(LOCTEXT("FailedToImportSimMeshDetails", "Error while re-importing the simulation mesh from static mesh '{0}':\n{1}"), FText::FromString(ImportedSimStaticMesh->GetName()), ErrorText)); } Collection = MoveTemp(*ClothCollection); })) , ReloadRenderStaticMesh( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& /*Context*/) { const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection)); FText ErrorText; if (!ImportRenderStaticMesh(ClothCollection, ErrorText)) { UE::Chaos::ClothAsset::FClothDataflowTools::LogAndToastWarning(*this, LOCTEXT("FailedToImportRenderMeshHeadline", "Failed to reload the render static mesh."), FText::Format(LOCTEXT("FailedToImportRenderMeshDetails", "Error while re-importing the render mesh from static mesh '{0}':\n{1}"), FText::FromString(ImportedRenderStaticMesh->GetName()), ErrorText)); } Collection = MoveTemp(*ClothCollection); }))
1738 Объявляет — using namespace UE::Chaos::ClothAsset;
1741 Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
1742 Вызывает FCollectionClothFacade(ClothCollection).DefineSchema()
1743 Записывает в Collection значение MoveTemp(*ClothCollection)
1746 Вызывает RegisterOutputConnection(&Collection)
```

<a id="sym-118605"></a>

## FChaosClothAssetUSDImportNode_v3::Evaluate

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1749 · function

```
void FChaosClothAssetUSDImportNode_v3::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 1749–1757

```
1751 Объявляет — using namespace UE::Chaos::ClothAsset;
1753 Если (Out->IsA<FManagedArrayCollection>(&Collection))
1755   Вызывает SetValue(Context, Collection, &Collection)
```

<a id="sym-118606"></a>

## FChaosClothAssetUSDImportNode_v3::Serialize

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1759 · function

```
void FChaosClothAssetUSDImportNode_v3::Serialize(FArchive & Ar)
```

AST · строки 1759–1779

```
1761 Объявляет — using namespace UE::Chaos::ClothAsset;
1763 Если (Ar.IsLoading() && !Ar.IsTransacting())
1767   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
1768   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
1769   Если (!ClothFacade.IsValid())
1771     Вызывает ClothFacade.DefineSchema()
1775   Вызывает ClothFacade.PostSerialize(Ar)
1777   Записывает в Collection значение MoveTemp(*ClothCollection)
```

<a id="sym-118607"></a>

## FChaosClothAssetUSDImportNode_v3::ResetImport

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1781 · function

```
void FChaosClothAssetUSDImportNode_v3::ResetImport()
```

AST · строки 1781–1791

```
1783 Вызывает Collection.Reset()
1784 Записывает в PackagePath значение FString()
1785 Записывает в ImportedRenderStaticMesh значение nullptr
1786 Записывает в ImportedSimStaticMesh значение nullptr
1787 Записывает в ImportedUVScale значение { 1.f, 1.f }
1788 Вызывает ImportedRenderAssets.Reset()
1789 Вызывает ImportedSimAssets.Reset()
1790 Вызывает UsdClothData.Reset()
```

<a id="sym-118608"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile_Schemaless

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1794 · function

```
bool FChaosClothAssetUSDImportNode_v3::ImportUsdFile_Schemaless(const FString & UsdFilePath,const FString & AssetPath,FText & OutErrorText)
```

AST с фрагментами · строки 1794–1834

```
1796 Объявляет — using namespace UE::Chaos::ClothAsset;
1798 Вызывает ResetImport()
1800 Ветка препроцессора — #if USE_USD_SDK
1802   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
1803   Операция — ON_SCOPE_EXIT{ Collection = MoveTemp(*ClothCollection); }
1805   Объявляет — const float NumSteps = bImportRenderMesh ? 2.f : 1.f;
1806   Объявляет — FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ImportingUSDFile", "Importing USD file..."));
1808   Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("CreatingAssets", "Creating assets and importing simulation mesh..."))
1810   Вызывает Private::ImportFromFile_Schemaless(UsdFilePath, AssetPath, bImportSimMesh, ClothCollection, PackagePath, OutErrorText)
1812   Объявляет — static const FString SchemalessSimStaticMeshName = TEXT("");
1813   Объявляет — static const FString SchemalessRenderStaticMeshName = TEXT("SM_Mesh");
1814   Вызывает UpdateImportedAssets(SchemalessSimStaticMeshName, SchemalessRenderStaticMeshName)
1817   Если (bImportRenderMesh)
1819     Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("ImportingRenderMesh", "Importing render mesh..."))
1820     Если (!ImportRenderStaticMesh(ClothCollection, OutErrorText))
1822       Возвращает false
1826   Возвращает true
1828   Ветка препроцессора — #else
1830     Записывает в OutErrorText значение LOCTEXT("NoUsdSdk", "The ChaosClothAssetDataflowNodes module has been compiled without the USD SDK enabled.")
1831     Возвращает false
```

<a id="sym-118609"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1837 · function

```
bool FChaosClothAssetUSDImportNode_v3::ImportUsdFile(const FString & UsdFilePath,const FString & AssetPath,FText & OutErrorText)
```

AST с фрагментами · строки 1837–2007

```
1839 Объявляет — using namespace UE;
1840 Объявляет — using namespace UE::Chaos::ClothAsset;
1841 Объявляет — using namespace UE::Chaos::ClothAsset::Private;
1843 Вызывает ResetImport()
1845 Ветка препроцессора — #if USE_USD_SDK
1847   Объявляет — const TSharedRef<FManagedArrayCollection> ClothCollection = MakeShared<FManagedArrayCollection>(MoveTemp(Collection));
1848   Операция — ON_SCOPE_EXIT{ Collection = MoveTemp(*ClothCollection); }
1850   Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
1851   Вызывает ClothFacade.DefineSchema()
1854   Если (UsdFilePath.IsEmpty())
1856     Возвращает true
1860   Объявляет — const float NumSteps = bImportSimMesh ? bImportRenderMesh ? 2.f : 1.f : bImportRenderMesh ? 1.f : 0.f;
1861   Объявляет — FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ImportingUSDFile", "Importing USD file..."));
1862   Вызывает SlowTask.MakeDialogDelayed(1.f)
1865   Объявляет — constexpr bool bUseStageCache = false;
1866   Объявляет — constexpr EUsdInitialLoadSet UsdInitialLoadSet = EUsdInitialLoadSet::LoadAll;
1868   Объявляет — FUsdStage UsdStage = UnrealUSDWrapper::OpenStage(*UsdFilePath, UsdInitialLoadSet, bUseStageCache);
1869   Если (!UsdStage)
1871     Записывает в OutErrorText значение LOCTEXT("CantCreateNewStage", "Failed to open the specified USD file.")
1872     Возвращает false
1876   Объявляет — FUsdPrim ClothPrim = FindAPIPrim(UsdStage.GetPseudoRoot(), ClothRootAPI);
1877   Если (!ClothPrim)
1879     Записывает в OutErrorText значение LOCTEXT("CantFindClothRootAPI", "Can't find a cloth root inside the specified USD file.")
1880     Возвращает false
1884   Объявляет — FUsdPrim SimMeshPrim = FindSimMeshPrim(ClothPrim);
1885   Объявляет — TArray<FUsdPrim> RenderMeshPrims = FindRenderMeshPrims(ClothPrim);
1886   Если (!SimMeshPrim && !RenderMeshPrims.Num())
1888     Записывает в OutErrorText значение LOCTEXT("CantFindMeshPrims", "Can't find a sim mesh or render mesh prim with valid pattern data.")
1889     Возвращает false
1893   Если (!bImportWithOpacity)
1895     Вызывает RemoveMaterialOpacity(UsdStage.GetPseudoRoot())
1899   Записывает в ImportedUVScale значение GetSimMeshUVScale(SimMeshPrim)
1902   Объявляет — const uint32 UsdPathHash = GetTypeHash(UsdFile.FilePath);
1903   Объявляет — const FString UsdFileName = SlugStringForValidName(FPaths::GetBaseFilename(UsdFile.FilePath));
1904   Объявляет — const FString PackageName = FString::Printf(TEXT("%s_%08X"), *UsdFileName, UsdPathHash);
1905   Записывает в PackagePath значение FPaths::Combine(AssetPath + TEXT("_Import"), PackageName)
1908   Объявляет — TArray<FUsdPrim> ClothChildren = ClothPrim.GetChildren();
1909   Объявляет — auto SetMeshClothChildrenActive = [&ClothChildren](auto Predicate) { for (FUsdPrim& ClothChildPrim : ClothChildren) { if (ClothChildPrim.IsA(TEXT("Mesh"))) { ClothChildPrim.SetActive(Predicate(ClothChildPrim)); } } };
1921   Если (bImportSimMesh)
1923     Вызывает SlowTask.EnterProgressFrame(1.f)
1926     Если (!CheckSimMeshPrimTriangles(SimMeshPrim, OutErrorText))
1928       Возвращает false
1932     Если (!ImportPatternsFromSimMeshPrim(SimMeshPrim, UsdClothData.SimPatterns, OutErrorText))
1934       Возвращает false
1938     Если (!ImportSewingsFromSimMeshPrim(SimMeshPrim, UsdClothData.Sewings, OutErrorText))
1940       Возвращает false
1944     Если (!ImportSpringsFromSimMeshPrim(SimMeshPrim, UsdClothData.SimulationCollection, OutErrorText))
1946       Возвращает false
1950     Вызывает SetMeshClothChildrenActive([&SimMeshPrim](FUsdPrim& ClothChildPrim) { return ClothChildPrim == SimMeshPrim; })
1951     Объявляет — TArray<TObjectPtr<UObject>> ImportedAssets = ImportStaticMeshesFromUsdStage(UsdStage, UsdFilePath, PackagePath);
1952     Записывает в ImportedSimStaticMesh значение FindImportedStaticMesh(ImportedAssets, SimMeshPrim.GetPrimPath().GetString())
1955     Объявляет — const FUsdStageInfo UsdStageInfo(UsdStage);
1956     Если (!ImportSimulationProperties( ClothPrim, SimMeshPrim, UsdStageInfo.UpAxis, UsdClothData.SimulationCollection, UsdClothData.SimPatternFabricIndices, OutErrorText))
1964       Возвращает false
1968     Если (!ImportSimStaticMesh(ClothCollection, OutErrorText))
1970       Возвращает false
1975   Если (bImportRenderMesh)
1977     Вызывает SlowTask.EnterProgressFrame(1.f)
1980     Вызывает ClothPrim.SetTypeName(TEXT("Xform"))
1981     Вызывает UsdUtils::SetDefaultKind(ClothPrim, EUsdDefaultKind::Component)
1983     Вызывает SetMeshClothChildrenActive([&RenderMeshPrims](FUsdPrim& ClothChildPrim) { return RenderMeshPrims.Contains(ClothChildPrim); })
1984     Объявляет — TArray<TObjectPtr<UObject>> ImportedAssets = ImportStaticMeshesFromUsdStage(UsdStage, UsdFilePath, PackagePath);
1985     Записывает в ImportedRenderStaticMesh значение FindImportedStaticMesh(ImportedAssets, ClothPrim.GetPrimPath().GetString())
1988     Если (!ImportPatternsFromRenderMeshPrims(RenderMeshPrims, SimMeshPrim, UsdClothData.RenderPatterns, UsdClothData.RenderToSimPatterns, OutErrorText))
1990       Возвращает false
1993     Если (!ImportRenderStaticMesh(ClothCollection, OutErrorText))
1995       Возвращает false
1999   Возвращает true
2001   Ветка препроцессора — #else // #if USE_USD_SDK
2003     Записывает в OutErrorText значение LOCTEXT("NoUsdSdk", "The ChaosClothAssetDataflowNodes module has been compiled without the USD SDK enabled.")
2004     Возвращает false
```

<a id="sym-118610"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile::__anonb91d42990d02

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1910 · function

```
FChaosClothAssetUSDImportNode_v3::ImportUsdFile::__anonb91d42990d02(auto Predicate)
```

Лямбда AST · строки 1910–1918

```
1909 Захват лямбды — [&ClothChildren]
1911 Перебор — for (FUsdPrim& ClothChildPrim : ClothChildren)
1913   Если (ClothChildPrim.IsA(TEXT("Mesh")))
1915     Вызывает ClothChildPrim.SetActive(Predicate(ClothChildPrim))
```

<a id="sym-118611"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile::__anonb91d42990e02

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1950 · function

```
FChaosClothAssetUSDImportNode_v3::ImportUsdFile::__anonb91d42990e02(FUsdPrim& ClothChildPrim)
```

Лямбда AST · строки 1950–1950

```
1950 Захват лямбды — [&SimMeshPrim]
1950 Возвращает ClothChildPrim == SimMeshPrim
```

<a id="sym-118612"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile::__anonb91d42990f02

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 1983 · function

```
FChaosClothAssetUSDImportNode_v3::ImportUsdFile::__anonb91d42990f02(FUsdPrim& ClothChildPrim)
```

Лямбда AST · строки 1983–1983

```
1983 Захват лямбды — [&RenderMeshPrims]
1983 Возвращает RenderMeshPrims.Contains(ClothChildPrim)
```

<a id="sym-118613"></a>

## FChaosClothAssetUSDImportNode_v3::UpdateImportedAssets

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 2009 · function

```
void FChaosClothAssetUSDImportNode_v3::UpdateImportedAssets(const FString & SimMeshName,const FString & RenderMeshName)
```

AST · строки 2009–2048

```
2011 Записывает в ImportedSimStaticMesh значение nullptr
2012 Записывает в ImportedRenderStaticMesh значение nullptr
2014 Ветка препроцессора — #if USE_USD_SDK
2015   Если (!PackagePath.IsEmpty() && (!SimMeshName.IsEmpty() || !RenderMeshName.IsEmpty()))
2017     Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
2019     Объявляет — constexpr bool bRecursive = true;
2020     Объявляет — constexpr bool bIncludeOnlyOnDiskAssets = false;
2021     Объявляет — TArray<FAssetData> AssetData;
2022     Вызывает AssetRegistryModule.Get().GetAssetsByPath(FName(*PackagePath), AssetData, bRecursive, bIncludeOnlyOnDiskAssets)
2025     Перебор — for (const FAssetData& AssetDatum : AssetData)
2027       Если (AssetDatum.IsUAsset() && AssetDatum.IsTopLevelAsset() && AssetDatum.GetClass() == UStaticMesh::StaticClass())
2029         Если (AssetDatum.AssetName == SimMeshName)
2031           Записывает в ImportedSimStaticMesh значение CastChecked<UStaticMesh>(AssetDatum.GetAsset())
2032           Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, Display, "Imported USD Sim Mesh %ls, path: %ls", *AssetDatum.AssetName.ToString(), *AssetDatum.GetFullName())
2034         Иначе
2034           Если (AssetDatum.AssetName == RenderMeshName)
2036             Записывает в ImportedRenderStaticMesh значение CastChecked<UStaticMesh>(AssetDatum.GetAsset())
2037             Вызывает UE_LOGF(LogChaosClothAssetDataflowNodes, Display, "Imported USD Render Mesh %ls, path: %ls", *AssetDatum.AssetName.ToString(), *AssetDatum.GetFullName())
2039         Если ((ImportedSimStaticMesh || SimMeshName.IsEmpty()) && (ImportedRenderStaticMesh || RenderMeshName.IsEmpty()))
2042           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-118614"></a>

## FChaosClothAssetUSDImportNode_v3::ImportSimStaticMesh

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 2050 · function

```
bool FChaosClothAssetUSDImportNode_v3::ImportSimStaticMesh(const TSharedRef<FManagedArrayCollection> ClothCollection,FText & OutErrorText)
```

AST с фрагментами · строки 2050–2397

```
2052 Объявляет — using namespace UE::Chaos::ClothAsset;
2053 Объявляет — using namespace ::Chaos::Softs;
2055 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
2056 Вызывает check(ClothFacade.IsValid())
2059 Объявляет — FCollectionClothSelectionFacade ClothSelectionFacade(ClothCollection);
2060 Если (!ClothSelectionFacade.IsValid())
2062   Вызывает ClothSelectionFacade.DefineSchema()
2066 Вызывает FClothGeometryTools::DeleteSimMesh(ClothCollection)
2067 Вызывает FClothGeometryTools::DeleteSelections(ClothCollection, ClothCollectionGroup::SimFaces)
2070 Вызывает ClothFacade.SetNumFabrics(0)
2072 Операция — ON_SCOPE_EXIT { // Bind to root bone on exit constexpr bool bBindSimMesh = true
2076 Объявляет — constexpr bool bBindRenderMesh = false;
2077 Вызывает FClothGeometryTools::BindMeshToRootBone(ClothCollection, bBindSimMesh, bBindRenderMesh)
2080 Записывает в ImportedSimAssets значение Private::GetImportedAssetDependencies(ImportedSimStaticMesh)
```

<a id="sym-118615"></a>

## FChaosClothAssetUSDImportNode_v3::ImportSimStaticMesh::__anonb91d42991002

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 2118 · function

```
bool FChaosClothAssetUSDImportNode_v3::ImportSimStaticMesh::__anonb91d42991002(FVertexID VertexID, FVertexInstanceID VertexInstanceID)
```

Лямбда AST · строки 2118–2128

```
2117 Захват лямбды — [&RestPositions2D, &VertexInstanceUVs]
2119 Если (RestPositions2D[VertexID] == FVector2f::Zero())
2121   Записывает в RestPositions2D[VertexID] значение VertexInstanceUVs[VertexInstanceID]
2123 Иначе
2123   Если (!RestPositions2D[VertexID].Equals(VertexInstanceUVs[VertexInstanceID]))
2125     Возвращает false
2127 Возвращает true
```

<a id="sym-118616"></a>

## FChaosClothAssetUSDImportNode_v3::ImportRenderStaticMesh

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.cpp, строка 2399 · function

```
bool FChaosClothAssetUSDImportNode_v3::ImportRenderStaticMesh(const TSharedRef<FManagedArrayCollection> ClothCollection,FText & OutErrorText)
```

AST с фрагментами · строки 2399–2451

```
2401 Объявляет — using namespace UE::Chaos::ClothAsset;
2403 Объявляет — FCollectionClothFacade ClothFacade(ClothCollection);
2404 Вызывает check(ClothFacade.IsValid())
2407 Объявляет — FCollectionClothSelectionFacade ClothSelectionFacade(ClothCollection);
2408 Если (!ClothSelectionFacade.IsValid())
2410   Вызывает ClothSelectionFacade.DefineSchema()
2414 Вызывает FClothGeometryTools::DeleteRenderMesh(ClothCollection)
2415 Вызывает FClothGeometryTools::DeleteSelections(ClothCollection, ClothCollectionGroup::RenderFaces)
2418 Операция — ON_SCOPE_EXIT { // Bind to root bone on exit constexpr bool bBindSimMesh = false
2422 Объявляет — constexpr bool bBindRenderMesh = true;
2423 Вызывает FClothGeometryTools::BindMeshToRootBone(ClothCollection, bBindSimMesh, bBindRenderMesh)
2426 Записывает в ImportedRenderAssets значение Private::GetImportedAssetDependencies(ImportedRenderStaticMesh)
```

<a id="sym-118617"></a>

## FChaosClothAssetUSDImportNode_v3::FChaosClothAssetUSDImportNode_v3

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 53 · prototype

```
FChaosClothAssetUSDImportNode_v3::FChaosClothAssetUSDImportNode_v3(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0119.md#sym-118604)

<a id="sym-118618"></a>

## FChaosClothAssetUSDImportNode_v3::Evaluate

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 57 · prototype

```
void FChaosClothAssetUSDImportNode_v3::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118605)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118619"></a>

## FChaosClothAssetUSDImportNode_v3::Serialize

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 58 · prototype

```
void FChaosClothAssetUSDImportNode_v3::Serialize(FArchive & Archive)
```

[Разбор связанной реализации](symbols-0119.md#sym-118606)

<a id="sym-118620"></a>

## FChaosClothAssetUSDImportNode_v3::ResetImport

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 62 · prototype

```
void FChaosClothAssetUSDImportNode_v3::ResetImport()
```

[Разбор связанной реализации](symbols-0119.md#sym-118607)

Комментарий исходника

```
Clear the imported data properties
```

<a id="sym-118621"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile_Schemaless

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 64 · prototype

```
bool FChaosClothAssetUSDImportNode_v3::ImportUsdFile_Schemaless(const FString & UsdPath,const FString & AssetPath,class FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0119.md#sym-118608)

Комментарий исходника

```
Import USD data if provided in the original legacy schemaless USD format
```

<a id="sym-118622"></a>

## FChaosClothAssetUSDImportNode_v3::ImportUsdFile

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 66 · prototype

```
bool FChaosClothAssetUSDImportNode_v3::ImportUsdFile(const FString & UsdPath,const FString & AssetPath,class FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0119.md#sym-118609)

Комментарий исходника

```
Import USD data if provided with a valid cloth schema
```

<a id="sym-118623"></a>

## FChaosClothAssetUSDImportNode_v3::ImportSimStaticMesh

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 69 · prototype

```
bool FChaosClothAssetUSDImportNode_v3::ImportSimStaticMesh(const TSharedRef<FManagedArrayCollection> ClothCollection,class FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0119.md#sym-118614)

Комментарий исходника

```
Import the given static mesh as a simulation mesh into the cloth collection
```

<a id="sym-118624"></a>

## FChaosClothAssetUSDImportNode_v3::ImportRenderStaticMesh

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 71 · prototype

```
bool FChaosClothAssetUSDImportNode_v3::ImportRenderStaticMesh(const TSharedRef<FManagedArrayCollection> ClothCollection,class FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0119.md#sym-118616)

Комментарий исходника

```
Import the given static mesh as a render mesh into the cloth collection
```

<a id="sym-118625"></a>

## FChaosClothAssetUSDImportNode_v3::UpdateImportedAssets

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/USDImportNode_v3.h, строка 74 · prototype

```
void FChaosClothAssetUSDImportNode_v3::UpdateImportedAssets(const FString & SimMeshName,const FString & RenderMeshName)
```

[Разбор связанной реализации](symbols-0119.md#sym-118613)

Комментарий исходника

```
Find the two imported static meshes
```

<a id="sym-118626"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::FUsdPrimAttributeAccessor

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 16 · function

```
UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::FUsdPrimAttributeAccessor(const FUsdPrim & InUsdPrim,const EUsdUpAxis UsdUpAxis=EUsdUpAxis::ZAxis)
```

AST · строки 16–23

```
17 Инициализирует — : UsdPrim(InUsdPrim) , AxesOrder( 0, (UsdUpAxis == EUsdUpAxis::ZAxis) ? 1 : 2, (UsdUpAxis == EUsdUpAxis::ZAxis) ? 2 : 1)
22 Пустое тело функции.
```

<a id="sym-118627"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValue

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 26 · function

```
ValueType UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValue(const TCHAR * AttributeName,const ValueType DefaultValue=ValueType (0)) const
```

AST · строки 26–39

```
28 Если (UsdPrim.HasAttribute(AttributeName))
30   Объявляет — const FUsdAttribute UsdAttribute = UsdPrim.GetAttribute(AttributeName);
31   Если (UsdAttribute.HasValue())
33     Объявляет — FVtValue VtValue;
34     Вызывает UsdAttribute.Get(VtValue)
35     Возвращает GetValueAs<ValueType>(VtValue, DefaultValue)
38 Возвращает DefaultValue
```

<a id="sym-118628"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArray

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 42 · function

```
TArray<ValueType> UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArray(const TCHAR * AttributeName) const
```

AST · строки 42–55

```
44 Если (UsdPrim.HasAttribute(AttributeName))
46   Объявляет — const FUsdAttribute UsdAttribute = UsdPrim.GetAttribute(AttributeName);
47   Если (UsdAttribute.HasValue())
49     Объявляет — FVtValue VtValue;
50     Вызывает UsdAttribute.Get(VtValue)
51     Возвращает GetArrayAs<ValueType>(VtValue)
54 Возвращает TArray<ValueType>()
```

<a id="sym-118629"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArrayValue

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 58 · function

```
ValueType UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArrayValue(const TCHAR * AttributeName,const ValueType DefaultValue=ValueType (0),const int32 ValueIndex=0) const
```

AST · строки 58–62

```
60 Объявляет — const TArray<ValueType> Array = GetArray<ValueType>(AttributeName);
61 Возвращает Array.IsValidIndex(ValueIndex) ? Array[ValueIndex] : DefaultValue
```

<a id="sym-118630"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 66 · function

```
ValueType UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const ValueType DefaultValue=ValueType (0)) const
```

AST · строки 66–70

```
68 Вызывает unimplemented()
69 Возвращает DefaultValue
```

<a id="sym-118631"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArrayAs

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 73 · function

```
TArray<ValueType> UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArrayAs(const FVtValue & VtValue) const
```

AST · строки 73–77

```
75 Вызывает unimplemented()
76 Возвращает TArray<ValueType>()
```

<a id="sym-118632"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 84 · function

```
uint32 UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const uint32 DefaultValue) const
```

Границы Ctags · строки 84–87

```
86 Возвращает VtValue.GetTypeName() == TEXT("unsigned int") ? UsdUtils::GetUnderlyingValue<uint32>(VtValue).Get(DefaultValue) : DefaultValue
```

<a id="sym-118633"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 90 · function

```
float UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const float DefaultValue) const
```

Границы Ctags · строки 90–93

```
92 Возвращает VtValue.GetTypeName() == TEXT("float") ? UsdUtils::GetUnderlyingValue<float>(VtValue).Get(DefaultValue) : DefaultValue
```

<a id="sym-118634"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 96 · function

```
FVector3f UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetValueAs(const FVtValue & VtValue,const FVector3f DefaultValue) const
```

Границы Ctags · строки 96–110

```
98 Если (VtValue.GetTypeName() == TEXT("GfVec3f"))
100   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
101   Если (UsdToUnreal::ConvertValue(VtValue, ConvertedVtValue) && !ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
103     Возвращает FVector3f( ConvertedVtValue.Entries[0][AxesOrder[0]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[1]].Get<float>(), ConvertedVtValue.Entries[0][AxesOrder[2]].Get<float>())
109 Возвращает DefaultValue
```

<a id="sym-118635"></a>

## UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArrayAs

Plugins/ChaosClothAssetUsdDataflowNodes/Source/ChaosClothAssetUsdDataflowNodes/Private/ChaosClothAsset/UsdPrimAttributeAccessor.h, строка 113 · function

```
TArray<float> UE::Chaos::ClothAsset::FUsdPrimAttributeAccessor::GetArrayAs(const FVtValue & VtValue) const
```

Границы Ctags · строки 113–129

```
115 Объявляет — TArray<float> Array;
116 Если (VtValue.GetTypeName() == TEXT("VtArray<float>"))
118   Объявляет — UsdUtils::FConvertedVtValue ConvertedVtValue;
119   Если (UsdToUnreal::ConvertValue(VtValue, ConvertedVtValue) && ConvertedVtValue.bIsArrayValued && !ConvertedVtValue.bIsEmpty)
121     Вызывает Array.Reserve(ConvertedVtValue.Entries.Num())
122     Цикл — for (int32 Index = 0; Index < ConvertedVtValue.Entries.Num(); ++Index)
124       Вызывает Array.Emplace(ConvertedVtValue.Entries[Index][0].Get<float>())
128 Возвращает Array
```

<a id="sym-118636"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::FLockRegionsTraceAnalyzer

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.cpp, строка 12 · function

```
ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::FLockRegionsTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FLockRegionProvider & InRegionProvider)
```

AST · строки 12–16

```
13 Инициализирует — : Session(InSession) , RegionProvider(InRegionProvider)
15 Пустое тело функции.
```

<a id="sym-118637"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.cpp, строка 18 · function

```
void ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 18–25

```
20 Объявляет — FInterfaceBuilder& Builder = Context.InterfaceBuilder;
22 Вызывает Builder.RouteEvent(static_cast<uint16>(ELockRegionEventId::LockBegin), "Chaos", "LockAcquireBegin")
23 Вызывает Builder.RouteEvent(static_cast<uint16>(ELockRegionEventId::LockAcquire), "Chaos", "LockAcquired")
24 Вызывает Builder.RouteEvent(static_cast<uint16>(ELockRegionEventId::LockEnd), "Chaos", "LockAcquireEnd")
```

<a id="sym-118638"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisEnd

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.cpp, строка 27 · function

```
void ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 27–31

```
29 Объявляет — TraceServices::FProviderEditScopeLock RegionProviderScopedLock(static_cast<TraceServices::IEditableProvider&>(RegionProvider));
30 Вызывает RegionProvider.OnAnalysisSessionEnded()
```

<a id="sym-118639"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnEvent

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.cpp, строка 33 · function

```
bool ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 33–76

```
35 Объявляет — const FEventData& EventData = Context.EventData;
36 Объявляет — const ELockRegionEventId Id = static_cast<ELockRegionEventId>(RouteId);
38 Выбор ветви — switch(Id)
40   Ветка ELockRegionEventId::LockBegin
42     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
43     Объявляет — bool bWriteLock = EventData.GetValue<bool>("bIsWrite");
45     Объявляет — TraceServices::FProviderEditScopeLock ProviderLock(RegionProvider);
46     Вызывает RegionProvider.AppendRegionBegin(Context.EventTime.AsSeconds(Cycle), Context.ThreadInfo.GetId(), bWriteLock)
48     Выходит из ближайшего цикла или switch — break;
50   Ветка ELockRegionEventId::LockAcquire
52     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
54     Объявляет — TraceServices::FProviderEditScopeLock ProviderLock(RegionProvider);
55     Вызывает RegionProvider.AppendRegionAcquired(Context.EventTime.AsSeconds(Cycle), Context.ThreadInfo.GetId())
57     Выходит из ближайшего цикла или switch — break;
59   Ветка ELockRegionEventId::LockEnd
61     Объявляет — uint64 Cycle = EventData.GetValue<uint64>("Cycle");
63     Объявляет — TraceServices::FProviderEditScopeLock ProviderLock(RegionProvider);
64     Вызывает RegionProvider.AppendRegionEnd(Context.EventTime.AsSeconds(Cycle), Context.ThreadInfo.GetId())
66     Выходит из ближайшего цикла или switch — break;
68   Ветка default
71     Вызывает check(false)
75 Возвращает true
```

<a id="sym-118640"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::FLockRegionsTraceAnalyzer

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.h, строка 20 · prototype

```
ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::FLockRegionsTraceAnalyzer(TraceServices::IAnalysisSession & Session,FLockRegionProvider & RegionProvider)
```

[Разбор связанной реализации](symbols-0119.md#sym-118636)

<a id="sym-118641"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.h, строка 22 · prototype

```
void ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0119.md#sym-118637)

<a id="sym-118642"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisEnd

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.h, строка 23 · prototype

```
void ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0119.md#sym-118638)

<a id="sym-118643"></a>

## ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnEvent

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Analyzers/ChaosInsightsTraceAnalysis.h, строка 24 · prototype

```
bool ChaosInsightsAnalysis::FLockRegionsTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0119.md#sym-118639)

<a id="sym-118644"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::OnAnalysisBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.cpp, строка 11 · function

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 11–17

```
13 Объявляет — TSharedPtr<FLockRegionProvider> LockRegionsProvider = MakeShared<FLockRegionProvider>(InSession);
14 Вызывает InSession.AddProvider(GetLockRegionProviderName(), LockRegionsProvider)
16 Вызывает InSession.AddAnalyzer(new FLockRegionsTraceAnalyzer(InSession, *LockRegionsProvider))
```

<a id="sym-118645"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::GetModuleInfo

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.cpp, строка 19 · function

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 19–23

```
21 Записывает в OutModuleInfo.Name значение TEXT("ChaosInsightsAnalysis")
22 Записывает в OutModuleInfo.DisplayName значение TEXT("Chaos Insights")
```

<a id="sym-118646"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::StartupModule

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.cpp, строка 25 · function

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::StartupModule()
```

AST · строки 25–28

```
27 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, this)
```

<a id="sym-118647"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::ShutdownModule

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.cpp, строка 30 · function

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::ShutdownModule()
```

AST · строки 30–33

```
32 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, this)
```

<a id="sym-118648"></a>

## IMPLEMENT_MODULE

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.cpp, строка 37 · prototype

```
IMPLEMENT_MODULE(ChaosInsightsAnalysis::FChaosInsightsAnalysisModule,ChaosInsightsAnalysis)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-118649"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::StartupModule

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.h, строка 16 · prototype

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::StartupModule()
```

[Разбор связанной реализации](symbols-0119.md#sym-118646)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-118650"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::ShutdownModule

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.h, строка 17 · prototype

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0119.md#sym-118647)

<a id="sym-118651"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::GetModuleInfo

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.h, строка 21 · prototype

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0119.md#sym-118645)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-118652"></a>

## ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::OnAnalysisBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/ChaosInsightsAnalysisModule.h, строка 22 · prototype

```
void ChaosInsightsAnalysis::FChaosInsightsAnalysisModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0119.md#sym-118644)

<a id="sym-118653"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::FLockRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 19 · function

```
ChaosInsightsAnalysis::FLockRegionProvider::FLockRegionProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 19–22

```
20 Инициализирует — : Session(InSession)
21 Пустое тело функции.
```

<a id="sym-118654"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::~FLockRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 24 · function

```
ChaosInsightsAnalysis::FLockRegionProvider::~FLockRegionProvider()
```

AST · строки 24–27

```
25 Пустое тело функции.
```

<a id="sym-118655"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::BeginRead

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 29 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GLockRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Lock.BeginRead(GLockRegionsProviderLockState)
```

<a id="sym-118656"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::EndRead

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 34 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GLockRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает Lock.EndRead(GLockRegionsProviderLockState)
```

<a id="sym-118657"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::ReadAccessCheck

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 39 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GLockRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Lock.ReadAccessCheck(GLockRegionsProviderLockState)
```

<a id="sym-118658"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::GetRegionCount

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 44 · function

```
uint64 ChaosInsightsAnalysis::FLockRegionProvider::GetRegionCount() const
```

AST · строки 44–54

```
46 Вызывает ReadAccessCheck()
48 Объявляет — uint64 RegionCount = 0;
49 Перебор — for(const FLockRegionLane& Lane : Lanes)
51   Обновляет RegionCount операцией += с Lane.Num()
53 Возвращает RegionCount
```

<a id="sym-118659"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::GetLaneCount

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 56 · function

```
int32 ChaosInsightsAnalysis::FLockRegionProvider::GetLaneCount() const
```

AST · строки 56–59

```
58 Вызывает ReadAccessCheck()
58 Возвращает Lanes.Num()
```

<a id="sym-118660"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::GetLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 61 · function

```
const FLockRegionLane * ChaosInsightsAnalysis::FLockRegionProvider::GetLane(int32 index) const
```

AST · строки 61–70

```
63 Вызывает ReadAccessCheck()
65 Если (index < Lanes.Num())
67   Возвращает &(Lanes[index])
69 Возвращает nullptr
```

<a id="sym-118661"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 72 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionBegin(double Time,uint64 ThreadId,bool bWrite)
```

AST · строки 72–112

```
74 Вызывает EditAccessCheck()
76 Объявляет — FLockRegion** FoundRegion = OpenRegionsByThread.Find(ThreadId);
78 Объявляет — int32 InitialLockDepth = 0;
80 Если (FoundRegion)
82   Операция — (*FoundRegion)->LockCount++
83   Операция — (*FoundRegion)->LockDepth++
85 Иначе
87   Объявляет — int32 Depth = CalculateRegionDepth(Time);
89   Цикл с условием — while(Depth >= Lanes.Num())
91     Вызывает Lanes.Emplace(Session.GetLinearAllocator())
94   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
95   Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(Session);
97   Вызывает Lanes[Depth].Regions.EmplaceBack(FLockRegion { .BeginTime = Time, .Text = Session.StoreString(ThreadProvider.GetThreadName(ThreadId)), .Thread = ThreadId, .Depth = Depth, .LockCount = 1, .LockDepth = 1, .bIsWrite = bWrite })
108   Вызывает OpenRegionsByThread.Add(ThreadId, &Lanes[Depth].Regions.Last())
111 Вызывает UpdateSession(Time)
```

<a id="sym-118662"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionAcquired

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 114 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionAcquired(double Time,uint64 ThreadId)
```

AST · строки 114–126

```
116 Вызывает EditAccessCheck()
118 Объявляет — FLockRegion* Region = OpenRegionsByThread.FindChecked(ThreadId);
120 Если (Time < Region->AcquireTime)
122   Записывает в Region->AcquireTime значение Time
125 Вызывает UpdateSession(Time)
```

<a id="sym-118663"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionEnd

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 128 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionEnd(double Time,uint64 ThreadId)
```

AST · строки 128–143

```
130 Вызывает EditAccessCheck()
132 Объявляет — TMap<uint64_t, FLockRegion*>::TKeyIterator RegionIt = OpenRegionsByThread.CreateKeyIterator(ThreadId);
133 Объявляет — FLockRegion& Region = *RegionIt->Value;
135 Если (--Region.LockDepth == 0)
137   Записывает в RegionIt->Value->EndTime значение Time
139   Вызывает RegionIt.RemoveCurrent()
142 Вызывает UpdateSession(Time)
```

<a id="sym-118664"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::OnAnalysisSessionEnded

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 145 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::OnAnalysisSessionEnded()
```

AST · строки 145–153

```
147 Вызывает EditAccessCheck()
149 Если (OpenRegionsByThread.Num() > 0)
151   Вызывает UE_LOGF(LogChaosInsights, Warning, "A physics lock event was never closed.")
```

<a id="sym-118665"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::CalculateRegionDepth

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 155 · function

```
int32 ChaosInsightsAnalysis::FLockRegionProvider::CalculateRegionDepth(double NewBeginTime) const
```

AST · строки 155–180

```
157 Объявляет — constexpr int32 DepthLimit = 100;
159 Объявляет — int32 NewDepth = 0;
162 Цикл с условием — while(NewDepth < DepthLimit)
164   Если (!Lanes.IsValidIndex(NewDepth))
166     Выходит из ближайшего цикла или switch — break;
169   Объявляет — const FLockRegion& LastRegion = Lanes[NewDepth].Regions.Last();
170   Если (LastRegion.EndTime <= NewBeginTime)
172     Выходит из ближайшего цикла или switch — break;
174   Операция — NewDepth++
177 Вызывает ensureMsgf(NewDepth < DepthLimit, TEXT("Regions are nested too deep."))
179 Возвращает NewDepth
```

<a id="sym-118666"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::UpdateSession

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 182 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::UpdateSession(double InTime)
```

AST · строки 182–186

```
184 Объявляет — TraceServices::FAnalysisSessionEditScope EditScope(Session);
185 Вызывает Session.UpdateDurationSeconds(InTime)
```

<a id="sym-118667"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::ForEachLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 188 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::ForEachLane(TFunctionRef<void (const FLockRegionLane &,int32)> Callback) const
```

AST · строки 188–196

```
190 Вызывает ReadAccessCheck()
192 Цикл — for(int32 LaneIndex = 0; LaneIndex < Lanes.Num(); ++LaneIndex)
194   Вызывает Callback(Lanes[LaneIndex], LaneIndex)
```

<a id="sym-118668"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::BeginEdit

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 198 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GLockRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Lock.BeginWrite(GLockRegionsProviderLockState)
```

<a id="sym-118669"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::EndEdit

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 203 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GLockRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Lock.EndWrite(GLockRegionsProviderLockState)
```

<a id="sym-118670"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::EditAccessCheck

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 208 · function

```
void ChaosInsightsAnalysis::FLockRegionProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GLockRegionsProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 208–211

```
210 Вызывает Lock.WriteAccessCheck(GLockRegionsProviderLockState)
```

<a id="sym-118671"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::ForEachRegionInRange

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 213 · function

```
bool ChaosInsightsAnalysis::FLockRegionProvider::ForEachRegionInRange(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FLockRegion &)> Callback) const
```

AST · строки 213–231

```
215 Вызывает ReadAccessCheck()
217 Если (IntervalStart > IntervalEnd)
219   Возвращает false
222 Перебор — for(const FLockRegionLane& Lane : Lanes)
224   Если (!Lane.ForEachRegionInRange(IntervalStart, IntervalEnd, Callback))
226     Возвращает false
230 Возвращает true
```

<a id="sym-118672"></a>

## ChaosInsightsAnalysis::FLockRegionLane::FLockRegionLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 233 · function

```
ChaosInsightsAnalysis::FLockRegionLane::FLockRegionLane(TraceServices::ILinearAllocator & InAllocator)
```

AST · строки 233–237

```
234 Инициализирует — : Regions(InAllocator, 512)
235 Пустое тело функции.
```

<a id="sym-118673"></a>

## ChaosInsightsAnalysis::FLockRegionLane::Num

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 239 · function

```
int32 ChaosInsightsAnalysis::FLockRegionLane::Num() const
```

AST · строки 239–242

```
241 Возвращает static_cast<int32>(Regions.Num())
```

<a id="sym-118674"></a>

## ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 244 · function

```
bool ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FLockRegion &)> Callback) const
```

AST · строки 244–275

```
246 Операция — struct FTimeProjections { static double Begin(const FLockRegion& InRegion) { return InRegion.BeginTime; } static double End(const FLockRegion& InRegion) { return InRegion.EndTime; } }
259 Объявляет — const FInt32Interval OverlapRange = GetElementRangeOverlappingGivenRange<FLockRegion>(Regions, IntervalStart, IntervalEnd, &FTimeProjections::Begin, &FTimeProjections::End);
261 Если (OverlapRange.Min == -1)
263   Возвращает true
266 Цикл — for(int32 Index = OverlapRange.Min; Index <= OverlapRange.Max; ++Index)
268   Если (!Callback(Regions[Index]))
270     Возвращает false
274 Возвращает true
```

<a id="sym-118675"></a>

## ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange::FTimeProjections::Begin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 248 · function

```
double ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange::FTimeProjections::Begin(const FLockRegion & InRegion)
```

AST · строки 248–251

```
250 Возвращает InRegion.BeginTime
```

<a id="sym-118676"></a>

## ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange::FTimeProjections::End

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 253 · function

```
double ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange::FTimeProjections::End(const FLockRegion & InRegion)
```

AST · строки 253–256

```
255 Возвращает InRegion.EndTime
```

<a id="sym-118677"></a>

## ChaosInsightsAnalysis::GetLockRegionProviderName

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 277 · function

```
FName ChaosInsightsAnalysis::GetLockRegionProviderName()
```

AST · строки 277–281

```
279 Объявляет — static const FName Name("LockRegionProvider");
280 Возвращает Name
```

<a id="sym-118678"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::~ILockRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 283 · prototype

```
ChaosInsightsAnalysis::ILockRegionProvider::~ILockRegionProvider()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118679"></a>

## ChaosInsightsAnalysis::ReadRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 285 · function

```
const ILockRegionProvider & ChaosInsightsAnalysis::ReadRegionProvider(const TraceServices::IAnalysisSession & Session)
```

Границы Ctags · строки 285–288

```
287 Возвращает *Session.ReadProvider<ILockRegionProvider>(GetLockRegionProviderName())
```

<a id="sym-118680"></a>

## ChaosInsightsAnalysis::IEditableLockRegionProvider::~IEditableLockRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 290 · prototype

```
ChaosInsightsAnalysis::IEditableLockRegionProvider::~IEditableLockRegionProvider()
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118681"></a>

## ChaosInsightsAnalysis::EditRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.cpp, строка 292 · function

```
IEditableLockRegionProvider & ChaosInsightsAnalysis::EditRegionProvider(TraceServices::IAnalysisSession & Session)
```

Границы Ctags · строки 292–295

```
294 Возвращает *Session.EditProvider<IEditableLockRegionProvider>(GetLockRegionProviderName())
```

<a id="sym-118682"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::FLockRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 24 · prototype

```
ChaosInsightsAnalysis::FLockRegionProvider::FLockRegionProvider(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0119.md#sym-118653)

<a id="sym-118683"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::BeginRead

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 30 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::BeginRead() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118655)

<a id="sym-118684"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::EndRead

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 31 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::EndRead() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118656)

<a id="sym-118685"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::ReadAccessCheck

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 32 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::ReadAccessCheck() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118657)

<a id="sym-118686"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::GetRegionCount

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 34 · prototype

```
uint64 ChaosInsightsAnalysis::FLockRegionProvider::GetRegionCount() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118658)

<a id="sym-118687"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::GetLaneCount

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 35 · prototype

```
int32 ChaosInsightsAnalysis::FLockRegionProvider::GetLaneCount() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118659)

<a id="sym-118688"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::GetLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 37 · prototype

```
const FLockRegionLane * ChaosInsightsAnalysis::FLockRegionProvider::GetLane(int32 Index) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118660)

<a id="sym-118689"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::ForEachRegionInRange

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 39 · prototype

```
bool ChaosInsightsAnalysis::FLockRegionProvider::ForEachRegionInRange(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FLockRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118671)

<a id="sym-118690"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::ForEachLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 40 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::ForEachLane(TFunctionRef<void (const FLockRegionLane &,const int32)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-118691"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::BeginEdit

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 45 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::BeginEdit() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118668)

<a id="sym-118692"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::EndEdit

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 46 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::EndEdit() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118669)

<a id="sym-118693"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::EditAccessCheck

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 47 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::EditAccessCheck() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118670)

<a id="sym-118694"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 49 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionBegin(double Time,uint64 ThreadId,bool bWrite)
```

[Разбор связанной реализации](symbols-0119.md#sym-118661)

<a id="sym-118695"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionAcquired

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 50 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionAcquired(double Time,uint64 ThreadId)
```

[Разбор связанной реализации](symbols-0119.md#sym-118662)

<a id="sym-118696"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionEnd

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 51 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::AppendRegionEnd(double Time,uint64 ThreadId)
```

[Разбор связанной реализации](symbols-0119.md#sym-118663)

<a id="sym-118697"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::OnAnalysisSessionEnded

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 53 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::OnAnalysisSessionEnded()
```

[Разбор связанной реализации](symbols-0119.md#sym-118664)

<a id="sym-118698"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::CalculateRegionDepth

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 58 · prototype

```
int32 ChaosInsightsAnalysis::FLockRegionProvider::CalculateRegionDepth(double NewBeginTime) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118665)

<a id="sym-118699"></a>

## ChaosInsightsAnalysis::FLockRegionProvider::UpdateSession

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Private/Model/LockRegions.h, строка 59 · prototype

```
void ChaosInsightsAnalysis::FLockRegionProvider::UpdateSession(double InTime)
```

[Разбор связанной реализации](symbols-0119.md#sym-118666)

<a id="sym-118700"></a>

## ChaosInsightsAnalysis::FLockRegionLane::FLockRegionLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 51 · prototype

```
UE_API ChaosInsightsAnalysis::FLockRegionLane::FLockRegionLane(TraceServices::ILinearAllocator & InAllocator)
```

[Разбор связанной реализации](symbols-0119.md#sym-118672)

<a id="sym-118701"></a>

## ChaosInsightsAnalysis::FLockRegionLane::Num

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 53 · prototype

```
UE_API int32 ChaosInsightsAnalysis::FLockRegionLane::Num() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118673)

<a id="sym-118702"></a>

## ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 55 · prototype

```
UE_API bool ChaosInsightsAnalysis::FLockRegionLane::ForEachRegionInRange(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FLockRegion &)> Callback) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118674)

<a id="sym-118703"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::~ILockRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 64 · prototype

```
UE_API ChaosInsightsAnalysis::ILockRegionProvider::~ILockRegionProvider()
```

[Разбор связанной реализации](symbols-0119.md#sym-118678)

<a id="sym-118704"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::GetRegionCount

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 66 · prototype

```
uint64 ChaosInsightsAnalysis::ILockRegionProvider::GetRegionCount() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118705"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::GetLaneCount

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 67 · prototype

```
int32 ChaosInsightsAnalysis::ILockRegionProvider::GetLaneCount() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118706"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::GetLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 68 · prototype

```
const FLockRegionLane * ChaosInsightsAnalysis::ILockRegionProvider::GetLane(int32 Index) const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118707"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::ForEachRegionInRange

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 70 · prototype

```
bool ChaosInsightsAnalysis::ILockRegionProvider::ForEachRegionInRange(double IntervalStart,double IntervalEnd,TFunctionRef<bool (const FLockRegion &)> Callback) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118708"></a>

## ChaosInsightsAnalysis::ILockRegionProvider::ForEachLane

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 71 · prototype

```
void ChaosInsightsAnalysis::ILockRegionProvider::ForEachLane(TFunctionRef<void (const FLockRegionLane &,const int32)> Callback) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118709"></a>

## ChaosInsightsAnalysis::IEditableLockRegionProvider::AppendRegionBegin

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 79 · prototype

```
void ChaosInsightsAnalysis::IEditableLockRegionProvider::AppendRegionBegin(double Time,uint64 ThreadId,bool bIsWrite)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118710"></a>

## ChaosInsightsAnalysis::IEditableLockRegionProvider::AppendRegionAcquired

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 80 · prototype

```
void ChaosInsightsAnalysis::IEditableLockRegionProvider::AppendRegionAcquired(double Time,uint64 ThreadId)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118711"></a>

## ChaosInsightsAnalysis::IEditableLockRegionProvider::AppendRegionEnd

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 81 · prototype

```
void ChaosInsightsAnalysis::IEditableLockRegionProvider::AppendRegionEnd(double Time,uint64 ThreadId)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118712"></a>

## ChaosInsightsAnalysis::IEditableLockRegionProvider::OnAnalysisSessionEnded

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 83 · prototype

```
void ChaosInsightsAnalysis::IEditableLockRegionProvider::OnAnalysisSessionEnded()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-118713"></a>

## ChaosInsightsAnalysis::GetLockRegionProviderName

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 88 · prototype

```
FName ChaosInsightsAnalysis::GetLockRegionProviderName()
```

[Разбор связанной реализации](symbols-0119.md#sym-118677)

<a id="sym-118714"></a>

## ChaosInsightsAnalysis::ReadRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 89 · prototype

```
const ILockRegionProvider & ChaosInsightsAnalysis::ReadRegionProvider(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0119.md#sym-118679)

<a id="sym-118715"></a>

## ChaosInsightsAnalysis::EditRegionProvider

Plugins/ChaosInsights/Source/ChaosInsightsAnalysis/Public/ChaosInsightsAnalysis/Model/LockRegions.h, строка 90 · prototype

```
IEditableLockRegionProvider & ChaosInsightsAnalysis::EditRegionProvider(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0119.md#sym-118681)

<a id="sym-118716"></a>

## ChaosInsights::FChaosInsightsUIModule::StartupModule

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/ChaosInsightsUIModule.cpp, строка 11 · function

```
void ChaosInsights::FChaosInsightsUIModule::StartupModule()
```

AST · строки 11–14

```
13 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-118717"></a>

## ChaosInsights::FChaosInsightsUIModule::ShutdownModule

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/ChaosInsightsUIModule.cpp, строка 16 · function

```
void ChaosInsights::FChaosInsightsUIModule::ShutdownModule()
```

AST · строки 16–19

```
18 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-118718"></a>

## IMPLEMENT_MODULE

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/ChaosInsightsUIModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(ChaosInsights::FChaosInsightsUIModule,ChaosInsightsUI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-118719"></a>

## ChaosInsights::FChaosInsightsUIModule::StartupModule

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/ChaosInsightsUIModule.h, строка 16 · prototype

```
void ChaosInsights::FChaosInsightsUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0119.md#sym-118716)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-118720"></a>

## ChaosInsights::FChaosInsightsUIModule::ShutdownModule

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/ChaosInsightsUIModule.h, строка 17 · prototype

```
void ChaosInsights::FChaosInsightsUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0119.md#sym-118717)

<a id="sym-118721"></a>

## ChaosInsights::FLockRegionsSharedState::~FLockRegionsSharedState

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 30 · prototype

```
ChaosInsights::FLockRegionsSharedState::~FLockRegionsSharedState()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118722"></a>

## ChaosInsights::FLockRegionsSharedState::OnBeginSession

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 32 · function

```
void ChaosInsights::FLockRegionsSharedState::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 32–45

```
34 Если (TimingView == nullptr)
36   Записывает в TimingView значение &InSession
39 Если (!IsCurrentSession(InSession))
41   Завершает вызов без значения
44 Вызывает LockRegionsTrack.Reset()
```

<a id="sym-118723"></a>

## ChaosInsights::FLockRegionsSharedState::OnEndSession

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 47 · function

```
void ChaosInsights::FLockRegionsSharedState::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 47–57

```
49 Если (!IsCurrentSession(InSession))
51   Завершает вызов без значения
54 Записывает в TimingView значение nullptr
56 Вызывает LockRegionsTrack.Reset()
```

<a id="sym-118724"></a>

## ChaosInsights::FLockRegionsSharedState::Tick

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 59 · function

```
void ChaosInsights::FLockRegionsSharedState::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 59–74

```
62 Если (!IsCurrentSession(InSession))
64   Завершает вызов без значения
67 Если (!LockRegionsTrack.IsValid())
69   Записывает в LockRegionsTrack значение MakeShared<FLockRegionsTrack>(*this)
70   Вызывает LockRegionsTrack->SetOrder(FTimingTrackOrder::First)
71   Вызывает LockRegionsTrack->SetVisibilityFlag(true)
72   Вызывает InSession.AddScrollableTrack(LockRegionsTrack)
```

<a id="sym-118725"></a>

## ChaosInsights::FLockRegionsSharedState::ShowHideRegionsTrack

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 76 · function

```
void ChaosInsights::FLockRegionsSharedState::ShowHideRegionsTrack()
```

AST · строки 76–89

```
78 Записывает в bShowHideRegionsTrack значение !bShowHideRegionsTrack
80 Если (LockRegionsTrack.IsValid())
82   Вызывает LockRegionsTrack->SetVisibilityFlag(bShowHideRegionsTrack)
85 Если (bShowHideRegionsTrack)
87   Вызывает LockRegionsTrack->SetDirtyFlag()
```

<a id="sym-118726"></a>

## ChaosInsights::FLockRegionsSharedState::IsRegionsTrackVisible

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 91 · function

```
bool ChaosInsights::FLockRegionsSharedState::IsRegionsTrackVisible() const
```

AST · строки 91–94

```
93 Возвращает bShowHideRegionsTrack
```

<a id="sym-118727"></a>

## ChaosInsights::FLockRegionsSharedState::IsCurrentSession

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 96 · function

```
bool ChaosInsights::FLockRegionsSharedState::IsCurrentSession(UE::Insights::Timing::ITimingViewSession & Session)
```

AST · строки 96–99

```
98 Возвращает &Session == TimingView
```

<a id="sym-118728"></a>

## ChaosInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 101 · prototype

```
ChaosInsights::INSIGHTS_IMPLEMENT_RTTI(FLockRegionsTrack)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-118729"></a>

## ChaosInsights::FLockRegionsTrack::FLockRegionsTrack

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 103 · function

```
ChaosInsights::FLockRegionsTrack::FLockRegionsTrack(FLockRegionsSharedState & InSharedState)
```

AST · строки 103–108

```
104 Инициализирует — : FTimingEventsTrack(TEXT("Physics Scene Locks")), SharedState(InSharedState)
106 Объявляет — IUnrealInsightsModule& UnrealInsightsModule = FModuleManager::LoadModuleChecked<IUnrealInsightsModule>("TraceInsights");
107 Записывает в AnalysisSession значение UnrealInsightsModule.GetAnalysisSession()
```

<a id="sym-118730"></a>

## ChaosInsights::FLockRegionsTrack::~FLockRegionsTrack

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 110 · prototype

```
ChaosInsights::FLockRegionsTrack::~FLockRegionsTrack()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118731"></a>

## ChaosInsights::FLockRegionsTrack::InitTooltip

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 112 · function

```
void ChaosInsights::FLockRegionsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 112–140

```
114 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FTimingEvent>())
116   Объявляет — const FTimingEvent& TooltipEvent = InTooltipEvent.As<FTimingEvent>();
118   Объявляет — auto MatchEvent = [this, &TooltipEvent](double InStartTime, double InEndTime, uint32 InDepth) { return InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime(); };
125   Объявляет — FTimingEventSearchParameters SearchParameters(TooltipEvent.GetStartTime(), TooltipEvent.GetEndTime(), ETimingEventSearchFlags::StopAtFirstMatch, MatchEvent);
127   Объявляет — auto SearchLambda = [this, &InOutTooltip, &TooltipEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const ChaosInsightsAnalysis::FLockRegion& InRegion) { InOutTooltip.Reset(); InOutTooltip.AddTitle(InRegion.Text, FLinearColor::White); InOutTooltip.AddNameValueTextLine(TEXT("Type:"), InRegion.bIsWrite ? TEXT("Write") : TEXT("Read")); InOutTooltip.AddNameValueTextLine(TEXT("Wait Duration:"), UE::Insights::FormatTimeAuto(InRegion.AcquireTime - InRegion.BeginTime)); InOutTooltip.AddNameValueTextLine(TEXT("Exec Duration:"), UE::Insights::FormatTimeAuto(InRegion.EndTime - InRegion.AcquireTime)); InOutTooltip.AddNameValueTextLine(TEXT("Max Lock Depth:"), FString::FromInt(InRegion.LockCount)); InOutTooltip.UpdateLayout(); };
138   Вызывает FindRegionEvent(SearchParameters, SearchLambda)
```

<a id="sym-118732"></a>

## ChaosInsights::FLockRegionsTrack::InitTooltip::__anond0247abd0102

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 119 · function

```
ChaosInsights::FLockRegionsTrack::InitTooltip::__anond0247abd0102(double InStartTime, double InEndTime, uint32 InDepth)
```

Лямбда AST · строки 119–123

```
118 Захват лямбды — [this, &TooltipEvent]
120 Возвращает InDepth == TooltipEvent.GetDepth() && InStartTime == TooltipEvent.GetStartTime() && InEndTime == TooltipEvent.GetEndTime()
```

<a id="sym-118733"></a>

## ChaosInsights::FLockRegionsTrack::InitTooltip::__anond0247abd0202

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 128 · function

```
ChaosInsights::FLockRegionsTrack::InitTooltip::__anond0247abd0202(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const ChaosInsightsAnalysis::FLockRegion& InRegion)
```

Лямбда AST · строки 128–136

```
127 Захват лямбды — [this, &InOutTooltip, &TooltipEvent]
129 Вызывает InOutTooltip.Reset()
130 Вызывает InOutTooltip.AddTitle(InRegion.Text, FLinearColor::White)
131 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Type:"), InRegion.bIsWrite ? TEXT("Write") : TEXT("Read"))
132 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Wait Duration:"), UE::Insights::FormatTimeAuto(InRegion.AcquireTime - InRegion.BeginTime))
133 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Exec Duration:"), UE::Insights::FormatTimeAuto(InRegion.EndTime - InRegion.AcquireTime))
134 Вызывает InOutTooltip.AddNameValueTextLine(TEXT("Max Lock Depth:"), FString::FromInt(InRegion.LockCount))
135 Вызывает InOutTooltip.UpdateLayout()
```

<a id="sym-118734"></a>

## ChaosInsights::FLockRegionsTrack::BuildDrawState

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 142 · function

```
void ChaosInsights::FLockRegionsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 142–172

```
145 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
147 Объявляет — const ChaosInsightsAnalysis::ILockRegionProvider& RegionProvider = ChaosInsightsAnalysis::ReadRegionProvider(*AnalysisSession);
148 Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
150 Объявляет — int32 CurDepth = 0;
151 Вызывает RegionProvider.ForEachLane([this, Viewport, &CurDepth, &Builder](const ChaosInsightsAnalysis::FLockRegionLane& Lane, const int32 Depth) { bool RegionHadEvents = false; Lane.ForEachRegionInRange(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth](const ChaosInsightsAnalysis::FLockRegion& Region) -> bool { RegionHadEvents = true; const uint32 WaitColorBytes = Colors::WaitingColor.DWColor(); const uint32 AcquiredColorBytes = Region.bIsWrite ? Colors::AcquiredColorWrite.DWColor() : Colors::AcquiredColorRead.DWColor(); Builder.AddEvent(Region.BeginTime, Region.AcquireTime, CurDepth, Region.Text, 0, WaitColorBytes); Builder.AddEvent(Region.AcquireTime, Region.EndTime, CurDepth, Region.Text, 0, AcquiredColorBytes); return true; }); if(RegionHadEvents) { CurDepth++; } })
```

<a id="sym-118735"></a>

## ChaosInsights::FLockRegionsTrack::BuildDrawState::__anond0247abd0302

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 152 · function

```
ChaosInsights::FLockRegionsTrack::BuildDrawState::__anond0247abd0302(const ChaosInsightsAnalysis::FLockRegionLane& Lane, const int32 Depth)
```

Лямбда AST · строки 152–171

```
151 Захват лямбды — [this, Viewport, &CurDepth, &Builder]
153 Объявляет — bool RegionHadEvents = false;
154 Вызывает Lane.ForEachRegionInRange(Viewport.GetStartTime(), Viewport.GetEndTime(), [&Builder, &RegionHadEvents, &CurDepth](const ChaosInsightsAnalysis::FLockRegion& Region) -> bool { RegionHadEvents = true; const uint32 WaitColorBytes = Colors::WaitingColor.DWColor(); const uint32 AcquiredColorBytes = Region.bIsWrite ? Colors::AcquiredColorWrite.DWColor() : Colors::AcquiredColorRead.DWColor(); Builder.AddEvent(Region.BeginTime, Region.AcquireTime, CurDepth, Region.Text, 0, WaitColorBytes); Builder.AddEvent(Region.AcquireTime, Region.EndTime, CurDepth, Region.Text, 0, AcquiredColorBytes); return true; })
167 Если (RegionHadEvents)
169   Операция — CurDepth++
```

<a id="sym-118736"></a>

## ChaosInsights::FLockRegionsTrack::BuildDrawState::__anond0247abd0302::__anond0247abd0402

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 155 · function

```
bool ChaosInsights::FLockRegionsTrack::BuildDrawState::__anond0247abd0302::__anond0247abd0402(const ChaosInsightsAnalysis::FLockRegion& Region)
```

Лямбда AST · строки 155–165

```
154 Захват лямбды — [&Builder, &RegionHadEvents, &CurDepth]
156 Записывает в RegionHadEvents значение true
158 Объявляет — const uint32 WaitColorBytes = Colors::WaitingColor.DWColor();
159 Объявляет — const uint32 AcquiredColorBytes = Region.bIsWrite ? Colors::AcquiredColorWrite.DWColor() : Colors::AcquiredColorRead.DWColor();
161 Вызывает Builder.AddEvent(Region.BeginTime, Region.AcquireTime, CurDepth, Region.Text, 0, WaitColorBytes)
162 Вызывает Builder.AddEvent(Region.AcquireTime, Region.EndTime, CurDepth, Region.Text, 0, AcquiredColorBytes)
164 Возвращает true
```

<a id="sym-118737"></a>

## ChaosInsights::FLockRegionsTrack::SearchEvent

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 174 · function

```
const TSharedPtr<const ITimingEvent> ChaosInsights::FLockRegionsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

AST · строки 174–186

```
176 Объявляет — TSharedPtr<const ITimingEvent> FoundEvent;
178 Объявляет — auto SearchLambda = [this, &FoundEvent](double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const ChaosInsightsAnalysis::FLockRegion& InEvent) { FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, reinterpret_cast<uint64>(InEvent.Text)); };
183 Вызывает FindRegionEvent(InSearchParameters, SearchLambda)
185 Возвращает FoundEvent
```

<a id="sym-118738"></a>

## ChaosInsights::FLockRegionsTrack::SearchEvent::__anond0247abd0502

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 179 · function

```
ChaosInsights::FLockRegionsTrack::SearchEvent::__anond0247abd0502(double InFoundStartTime, double InFoundEndTime, uint32 InFoundDepth, const ChaosInsightsAnalysis::FLockRegion& InEvent)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [this, &FoundEvent]
180 Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), InFoundStartTime, InFoundEndTime, InFoundDepth, reinterpret_cast<uint64>(InEvent.Text))
```

<a id="sym-118739"></a>

## ChaosInsights::FLockRegionsTrack::FindRegionEvent

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 188 · function

```
bool ChaosInsights::FLockRegionsTrack::FindRegionEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const ChaosInsightsAnalysis::FLockRegion &)> InFoundPredicate) const
```

AST · строки 188–220

```
192 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(*AnalysisSession.Get());
193 Если (AnalysisSession.IsValid() && InParameters.StartTime > AnalysisSession->GetDurationSeconds())
195   Возвращает false
199 Объявляет — auto SearchLambda = [this](TTimingEventSearch<ChaosInsightsAnalysis::FLockRegion>::FContext& InContext) { const ChaosInsightsAnalysis::ILockRegionProvider& RegionProvider = ChaosInsightsAnalysis::ReadRegionProvider(*AnalysisSession); TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider); auto RegionSearchLambda = [&InContext](const ChaosInsightsAnalysis::FLockRegion& Region) { InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region); if(!InContext.ShouldContinueSearching()) { return false; } return true; }; RegionProvider.ForEachRegionInRange(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, RegionSearchLambda); };
219 Возвращает TTimingEventSearch<ChaosInsightsAnalysis::FLockRegion>::Search(InParameters, SearchLambda, TTimingEventSearch<ChaosInsightsAnalysis::FLockRegion>::NoFilter, InFoundPredicate, TTimingEventSearch<ChaosInsightsAnalysis::FLockRegion>::NoMatch)
```

<a id="sym-118740"></a>

## ChaosInsights::FLockRegionsTrack::FindRegionEvent::__anond0247abd0602

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 200 · function

```
ChaosInsights::FLockRegionsTrack::FindRegionEvent::__anond0247abd0602(TTimingEventSearch<ChaosInsightsAnalysis::FLockRegion>::FContext& InContext)
```

Лямбда AST · строки 200–217

```
199 Захват лямбды — [this]
201 Объявляет — const ChaosInsightsAnalysis::ILockRegionProvider& RegionProvider = ChaosInsightsAnalysis::ReadRegionProvider(*AnalysisSession);
202 Объявляет — TraceServices::FProviderReadScopeLock RegionProviderScopedLock(RegionProvider);
204 Объявляет — auto RegionSearchLambda = [&InContext](const ChaosInsightsAnalysis::FLockRegion& Region) { InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region); if(!InContext.ShouldContinueSearching()) { return false; } return true; };
216 Вызывает RegionProvider.ForEachRegionInRange(InContext.GetParameters().StartTime, InContext.GetParameters().EndTime, RegionSearchLambda)
```

<a id="sym-118741"></a>

## ChaosInsights::FLockRegionsTrack::FindRegionEvent::__anond0247abd0602::__anond0247abd0702

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.cpp, строка 205 · function

```
ChaosInsights::FLockRegionsTrack::FindRegionEvent::__anond0247abd0602::__anond0247abd0702(const ChaosInsightsAnalysis::FLockRegion& Region)
```

Лямбда AST · строки 205–214

```
204 Захват лямбды — [&InContext]
206 Вызывает InContext.Check(Region.BeginTime, Region.EndTime, Region.Depth, Region)
208 Если (!InContext.ShouldContinueSearching())
210   Возвращает false
213 Возвращает true
```

<a id="sym-118742"></a>

## ChaosInsights::FLockRegionsSharedState::OnBeginSession

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 22 · prototype

```
void ChaosInsights::FLockRegionsSharedState::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0119.md#sym-118722)

Комментарий исходника

```
ITimingViewExtender interface
```

<a id="sym-118743"></a>

## ChaosInsights::FLockRegionsSharedState::OnEndSession

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 23 · prototype

```
void ChaosInsights::FLockRegionsSharedState::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0119.md#sym-118723)

<a id="sym-118744"></a>

## ChaosInsights::FLockRegionsSharedState::Tick

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 24 · prototype

```
void ChaosInsights::FLockRegionsSharedState::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0119.md#sym-118724)

<a id="sym-118745"></a>

## ChaosInsights::FLockRegionsSharedState::ShowHideRegionsTrack

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 26 · prototype

```
void ChaosInsights::FLockRegionsSharedState::ShowHideRegionsTrack()
```

[Разбор связанной реализации](symbols-0119.md#sym-118725)

<a id="sym-118746"></a>

## ChaosInsights::FLockRegionsSharedState::IsRegionsTrackVisible

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 27 · prototype

```
bool ChaosInsights::FLockRegionsSharedState::IsRegionsTrackVisible() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118726)

<a id="sym-118747"></a>

## ChaosInsights::FLockRegionsSharedState::IsCurrentSession

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 30 · prototype

```
bool ChaosInsights::FLockRegionsSharedState::IsCurrentSession(UE::Insights::Timing::ITimingViewSession & Session)
```

[Разбор связанной реализации](symbols-0119.md#sym-118727)

<a id="sym-118748"></a>

## ChaosInsights::FLockRegionsTrack::FLockRegionsTrack

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 42 · prototype

```
ChaosInsights::FLockRegionsTrack::FLockRegionsTrack(FLockRegionsSharedState & InSharedState)
```

[Разбор связанной реализации](symbols-0119.md#sym-118729)

<a id="sym-118749"></a>

## ChaosInsights::FLockRegionsTrack::InitTooltip

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 45 · prototype

```
void ChaosInsights::FLockRegionsTrack::InitTooltip(FTooltipDrawState & InOutTooltip,const ITimingEvent & InTooltipEvent) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118731)

<a id="sym-118750"></a>

## ChaosInsights::FLockRegionsTrack::SearchEvent

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 46 · prototype

```
const TSharedPtr<const ITimingEvent> ChaosInsights::FLockRegionsTrack::SearchEvent(const FTimingEventSearchParameters & InSearchParameters) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118737)

<a id="sym-118751"></a>

## ChaosInsights::FLockRegionsTrack::BuildDrawState

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 47 · prototype

```
void ChaosInsights::FLockRegionsTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0119.md#sym-118734)

<a id="sym-118752"></a>

## ChaosInsights::FLockRegionsTrack::FindRegionEvent

Plugins/ChaosInsights/Source/ChaosInsightsUI/Private/LockRegionTrack.h, строка 50 · prototype

```
bool ChaosInsights::FLockRegionsTrack::FindRegionEvent(const FTimingEventSearchParameters & InParameters,TFunctionRef<void (double,double,uint32,const ChaosInsightsAnalysis::FLockRegion &)> InFoundPredicate) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118739)

<a id="sym-118753"></a>

## UE::Chaos::OutfitAsset::Private::RegisterDataflowNodes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ChaosOutfitAssetDataflowNodesModule.cpp, строка 34 · function

```
void UE::Chaos::OutfitAsset::Private::RegisterDataflowNodes()
```

AST с фрагментами · строки 34–54

```
36 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_NODE_COLORS_BY_CATEGORY("Outfit", OutfitAssetNodeHeaderColor, OutfitAssetNodeBodyColor)
37 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosExtractBodyPartsArrayFromBodySizePartsNode)
38 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosGetClothAssetNode)
39 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosGetOutfitAssetNode)
40 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosGetOutfitBodyPartsNode)
41 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosGetOutfitClothCollectionsNode)
42 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosGetOutfitRBFInterpolationDataNode)
43 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetFilterSizedOutfitNode)
44 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetGetOrMakeOutfitFromAssetNode)
45 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetMakeOutfitNode)
46 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetMakeSizedOutfitNode)
47 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetMergeOutfitsNode)
48 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosSetOutfitClothCollectionNode)
49 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetTerminalNode)
50 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY(FChaosOutfitAssetOutfitQueryNode)
51 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Move any deprecated node registrations under here PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-118754"></a>

## UE::Chaos::OutfitAsset::Private::RegisterAnyTypes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ChaosOutfitAssetDataflowNodesModule.cpp, строка 56 · function

```
void UE::Chaos::OutfitAsset::Private::RegisterAnyTypes()
```

AST · строки 56–68

```
58 Объявляет — constexpr float DefaultWireThickness = 1.5f;
60 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FChaosClothAssetAnyType)
61 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FChaosClothAssetAnyType", OutfitAssetNodeHeaderColor, DefaultWireThickness)
62 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FChaosClothAssetArrayAnyType)
63 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FChaosClothAssetArrayAnyType", OutfitAssetNodeHeaderColor, DefaultWireThickness)
64 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FChaosClothAssetOrArrayAnyType)
65 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FChaosClothAssetOrArrayAnyType", OutfitAssetNodeHeaderColor, DefaultWireThickness)
66 Вызывает UE_DATAFLOW_REGISTER_ANYTYPE(FChaosSizedOutfitSourceOrArrayAnyType)
67 Вызывает DATAFLOW_NODE_REGISTER_CREATION_FACTORY_PIN_SETTINGS_BY_TYPE("FChaosSizedOutfitSourceOrArrayAnyType", OutfitAssetNodeHeaderColor, DefaultWireThickness)
```

<a id="sym-118755"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetDataflowNodesModule::StartupModule

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ChaosOutfitAssetDataflowNodesModule.cpp, строка 74 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetDataflowNodesModule::StartupModule()
```

AST · строки 74–78

```
76 Вызывает Private::RegisterAnyTypes()
77 Вызывает Private::RegisterDataflowNodes()
```

<a id="sym-118756"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetDataflowNodesModule::ShutdownModule

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ChaosOutfitAssetDataflowNodesModule.cpp, строка 80 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetDataflowNodesModule::ShutdownModule()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-118757"></a>

## IMPLEMENT_MODULE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ChaosOutfitAssetDataflowNodesModule.cpp, строка 86 · prototype

```
IMPLEMENT_MODULE(UE::Chaos::OutfitAsset::FOutfitAssetDataflowNodesModule,ChaosOutfitAssetDataflowNodes)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-118758"></a>

## FChaosClothAssetOrArrayType::FChaosClothAssetOrArrayType

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 20 · prototype

```
FChaosClothAssetOrArrayType::FChaosClothAssetOrArrayType()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118759"></a>

## FChaosClothAssetOrArrayType::FChaosClothAssetOrArrayType

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 23 · function

```
FChaosClothAssetOrArrayType::FChaosClothAssetOrArrayType(const TObjectPtr<T> & Asset)
```

AST · строки 23–25

```
24 Инициализирует — : AssetOrArray(TInPlaceType<TObjectPtr<UChaosClothAssetBase>>(), Asset)
25 Пустое тело функции.
```

<a id="sym-118760"></a>

## FChaosClothAssetOrArrayType::FChaosClothAssetOrArrayType

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 28 · function

```
FChaosClothAssetOrArrayType::FChaosClothAssetOrArrayType(const TArray<TObjectPtr<T>> & Array)
```

AST · строки 28–30

```
29 Инициализирует — : AssetOrArray(TInPlaceType<TArray<TObjectPtr<UChaosClothAssetBase>>>(), Array)
30 Пустое тело функции.
```

<a id="sym-118761"></a>

## FChaosClothAssetOrArrayType::IsArray

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 32 · function

```
bool FChaosClothAssetOrArrayType::IsArray() const
```

AST · строки 32–35

```
34 Возвращает AssetOrArray.IsType<TArray<TObjectPtr<UChaosClothAssetBase>>>()
```

<a id="sym-118762"></a>

## FChaosClothAssetOrArrayType::Get

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 37 · function

```
const TObjectPtr<UChaosClothAssetBase> & FChaosClothAssetOrArrayType::Get() const
```

Границы Ctags · строки 37–41

```
39 Вызывает check(!IsArray())
40 Возвращает AssetOrArray.Get<TObjectPtr<UChaosClothAssetBase>>()
```

<a id="sym-118763"></a>

## FChaosClothAssetOrArrayType::GetArray

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 43 · function

```
const TArray<TObjectPtr<UChaosClothAssetBase>> & FChaosClothAssetOrArrayType::GetArray() const
```

Границы Ctags · строки 43–47

```
45 Вызывает check(IsArray())
46 Возвращает AssetOrArray.Get<TArray<TObjectPtr<UChaosClothAssetBase>>>()
```

<a id="sym-118764"></a>

## FChaosClothAssetOrArrayType::Serialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/ClothAssetAnyType.h, строка 49 · function

```
bool FChaosClothAssetOrArrayType::Serialize(FArchive & Ar)
```

AST · строки 49–53

```
51 Операция — Ar << AssetOrArray
52 Возвращает true
```

<a id="sym-118765"></a>

## FChaosOutfitAssetFilterSizedOutfitNode::FChaosOutfitAssetFilterSizedOutfitNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/FilterSizedOutfitNode.cpp, строка 12 · function

```
FChaosOutfitAssetFilterSizedOutfitNode::FChaosOutfitAssetFilterSizedOutfitNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 12–21

```
13 Инициализирует — : FDataflowNode(InParam, InGuid)
15 Вызывает RegisterInputConnection(&Outfit)
16 Вызывает RegisterInputConnection(&SizeName)
17 Вызывает RegisterInputConnection(&TargetBody)
18 Вызывает RegisterOutputConnection(&Outfit, &Outfit)
19 Вызывает RegisterOutputConnection(&SizeName, &SizeName)
20 Вызывает RegisterOutputConnection(&OutfitCollection)
```

<a id="sym-118766"></a>

## FChaosOutfitAssetFilterSizedOutfitNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/FilterSizedOutfitNode.cpp, строка 23 · function

```
void FChaosOutfitAssetFilterSizedOutfitNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 23–81

```
25 Объявляет — using namespace UE::Chaos::OutfitAsset;
27 Если (Out->IsA(&Outfit) || Out->IsA(&SizeName) || Out->IsA(&OutfitCollection))
29   Если (const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfit))
31     Объявляет — FCollectionOutfitConstFacade InOutfitFacade(InOutfit->GetOutfitCollection());
32     Если (InOutfitFacade.IsValid())
34       Объявляет — FString InSizeName = GetValue(Context, &SizeName);
35       Если (!InSizeName.IsEmpty() && !InOutfit->HasBodySize(InSizeName))
37         Если (InSizeName != FName(NAME_None).ToString())
40           Вызывает Context.Warning(FString::Printf(TEXT("The given body size [%s] doesn't exist in the input Outfit."), *InSizeName), this, Out)
42         Вызывает InSizeName.Reset()
45       Если (InSizeName.IsEmpty())
47         Если (const TObjectPtr<const USkeletalMesh>& InTargetBody = GetValue(Context, &TargetBody))
50           Объявляет — const int32 ClosestBodySize = InOutfitFacade.FindClosestBodySize(*InTargetBody);
51           Записывает в InSizeName значение InOutfitFacade.GetBodySizeName(ClosestBodySize)
55       Если (!InSizeName.IsEmpty())
58         Объявляет — TObjectPtr<UChaosOutfit> OutOutfit = NewObject<UChaosOutfit>();
59         Вызывает OutOutfit->Append(*InOutfit, InSizeName)
61         Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
62         Вызывает SetValue(Context, OutOutfit->GetOutfitCollection(), &OutfitCollection)
63         Вызывает SetValue(Context, InSizeName, &SizeName)
64         Завершает вызов без значения
68     Вызывает SafeForwardInput(Context, &Outfit, &Outfit)
69     Вызывает SetValue(Context, InOutfit->GetOutfitCollection(), &OutfitCollection)
70     Вызывает SetValue(Context, FString(), &SizeName)
72   Иначе
75     Объявляет — TObjectPtr<UChaosOutfit> OutOutfit = NewObject<UChaosOutfit>();
76     Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
77     Вызывает SetValue(Context, OutOutfit->GetOutfitCollection(), &OutfitCollection)
78     Вызывает SetValue(Context, FString(), &SizeName)
```

<a id="sym-118767"></a>

## FChaosOutfitAssetFilterSizedOutfitNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/FilterSizedOutfitNode.h, строка 26 · prototype

```
void FChaosOutfitAssetFilterSizedOutfitNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118766)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118768"></a>

## FChaosGetClothAssetNode::FChaosGetClothAssetNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetClothAssetNode.cpp, строка 10 · function

```
FChaosGetClothAssetNode::FChaosGetClothAssetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–14

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterOutputConnection(&ClothAsset)
```

<a id="sym-118769"></a>

## FChaosGetClothAssetNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetClothAssetNode.cpp, строка 16 · function

```
void FChaosGetClothAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 16–22

```
18 Если (Out->IsA<TObjectPtr<const UChaosClothAsset>>(&ClothAsset))
20   Вызывает SetValue(Context, ClothAsset, &ClothAsset)
```

<a id="sym-118770"></a>

## FChaosGetClothAssetNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetClothAssetNode.h, строка 25 · prototype

```
void FChaosGetClothAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118769)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118771"></a>

## FChaosOutfitAssetGetOrMakeOutfitFromAssetNode::FChaosOutfitAssetGetOrMakeOutfitFromAssetNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOrMakeOutfitFromAssetNode.cpp, строка 11 · function

```
FChaosOutfitAssetGetOrMakeOutfitFromAssetNode::FChaosOutfitAssetGetOrMakeOutfitFromAssetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–16

```
12 Инициализирует — : FDataflowNode(InParam, InGuid)
14 Вызывает RegisterInputConnection(&OutfitAsset)
15 Вызывает RegisterOutputConnection(&Outfit)
```

<a id="sym-118772"></a>

## FChaosOutfitAssetGetOrMakeOutfitFromAssetNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOrMakeOutfitFromAssetNode.cpp, строка 18 · function

```
void FChaosOutfitAssetGetOrMakeOutfitFromAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 18–37

```
20 Если (Out->IsA(&Outfit))
22   Объявляет — TObjectPtr<UChaosOutfit> OutOutfit = NewObject<UChaosOutfit>();
23   Если (const UChaosOutfitAsset* const InOutfitAsset = GetValue(Context, &OutfitAsset))
25     Ветка препроцессора — #if WITH_EDITORONLY_DATA
26       Если (TObjectPtr<const UChaosOutfit> AssetOutfit = InOutfitAsset->GetOutfit())
28         Вызывает SetValue(Context, AssetOutfit, &Outfit)
29         Завершает вызов без значения
33     Вызывает OutOutfit->Add(*InOutfitAsset)
35   Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
```

<a id="sym-118773"></a>

## FChaosOutfitAssetGetOrMakeOutfitFromAssetNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOrMakeOutfitFromAssetNode.h, строка 28 · prototype

```
void FChaosOutfitAssetGetOrMakeOutfitFromAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118772)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118774"></a>

## FChaosGetOutfitAssetNode::FChaosGetOutfitAssetNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitAssetNode.cpp, строка 10 · function

```
FChaosGetOutfitAssetNode::FChaosGetOutfitAssetNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–14

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterOutputConnection(&OutfitAsset)
```

<a id="sym-118775"></a>

## FChaosGetOutfitAssetNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitAssetNode.cpp, строка 16 · function

```
void FChaosGetOutfitAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 16–22

```
18 Если (Out->IsA<TObjectPtr<const UChaosOutfitAsset>>(&OutfitAsset))
20   Вызывает SetValue(Context, OutfitAsset, &OutfitAsset)
```

<a id="sym-118776"></a>

## FChaosGetOutfitAssetNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitAssetNode.h, строка 25 · prototype

```
void FChaosGetOutfitAssetNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118775)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118777"></a>

## FChaosGetOutfitBodyPartsNode::FChaosGetOutfitBodyPartsNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.cpp, строка 12 · function

```
FChaosGetOutfitBodyPartsNode::FChaosGetOutfitBodyPartsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 12–18

```
13 Инициализирует — : FDataflowNode(InParam, InGuid)
15 Вызывает RegisterInputConnection(&Outfit)
16 Вызывает RegisterOutputConnection(&Outfit, &Outfit)
17 Вызывает RegisterOutputConnection(&BodySizeParts)
```

<a id="sym-118778"></a>

## FChaosGetOutfitBodyPartsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.cpp, строка 20 · function

```
void FChaosGetOutfitBodyPartsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 20–58

```
22 Если (Out->IsA(&Outfit) || Out->IsA(&BodySizeParts))
24   Объявляет — TObjectPtr<const UChaosOutfit> OutOutfit;
25   Если (const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfit))
27     Записывает в OutOutfit значение InOutfit
28     Вызывает SafeForwardInput(Context, &Outfit, &Outfit)
30   Иначе
33     Записывает в OutOutfit значение NewObject<UChaosOutfit>()
34     Вызывает SetValue(Context, OutOutfit, &Outfit)
36   Объявляет — using namespace UE::Chaos::OutfitAsset;
38   Объявляет — const FCollectionOutfitConstFacade OutfitFacade(OutOutfit->GetOutfitCollection());
39   Объявляет — const int32 NumBodySizes = OutfitFacade.GetNumBodySizes();
41   Объявляет — TArray<FChaosOutfitBodySizeBodyParts> OutBodyParts;
42   Вызывает OutBodyParts.SetNum(NumBodySizes)
43   Цикл — for (int32 BodySizeIndex = 0; BodySizeIndex < NumBodySizes; ++BodySizeIndex)
45     Объявляет — const TConstArrayView<FSoftObjectPath> BodyPartNames = OutfitFacade.GetBodySizeBodyPartsSkeletalMeshPaths(BodySizeIndex);
46     Вызывает OutBodyParts[BodySizeIndex].BodyParts.Reserve(BodyPartNames.Num())
48     Перебор — for (const FSoftObjectPath& BodyPartName : BodyPartNames)
50       Если (const TObjectPtr<const USkeletalMesh> SKM = Cast<USkeletalMesh>(BodyPartName.TryLoad()))
52         Вызывает OutBodyParts[BodySizeIndex].BodyParts.Add(SKM)
56   Вызывает SetValue(Context, MoveTemp(OutBodyParts), &BodySizeParts)
```

<a id="sym-118779"></a>

## FChaosExtractBodyPartsArrayFromBodySizePartsNode::FChaosExtractBodyPartsArrayFromBodySizePartsNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.cpp, строка 60 · function

```
FChaosExtractBodyPartsArrayFromBodySizePartsNode::FChaosExtractBodyPartsArrayFromBodySizePartsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 60–65

```
61 Инициализирует — : FDataflowNode(InParam, InGuid)
63 Вызывает RegisterInputConnection(&BodySizeParts)
64 Вызывает RegisterOutputConnection(&BodyParts)
```

<a id="sym-118780"></a>

## FChaosExtractBodyPartsArrayFromBodySizePartsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.cpp, строка 67 · function

```
void FChaosExtractBodyPartsArrayFromBodySizePartsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 67–74

```
69 Если (Out->IsA(&BodyParts))
71   Объявляет — const FChaosOutfitBodySizeBodyParts& InBodySizeParts = GetValue(Context, &BodySizeParts);
72   Вызывает SetValue(Context, InBodySizeParts.BodyParts, &BodyParts)
```

<a id="sym-118781"></a>

## FChaosOutfitBodySizeBodyParts::GENERATED_USTRUCT_BODY

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.h, строка 18 · prototype

```
FChaosOutfitBodySizeBodyParts::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-118782"></a>

## FChaosGetOutfitBodyPartsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.h, строка 37 · prototype

```
void FChaosGetOutfitBodyPartsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118778)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118783"></a>

## FChaosExtractBodyPartsArrayFromBodySizePartsNode::FChaosExtractBodyPartsArrayFromBodySizePartsNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.h, строка 59 · prototype

```
FChaosExtractBodyPartsArrayFromBodySizePartsNode::FChaosExtractBodyPartsArrayFromBodySizePartsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid=FGuid::NewGuid ())
```

[Разбор связанной реализации](symbols-0119.md#sym-118779)

<a id="sym-118784"></a>

## FChaosExtractBodyPartsArrayFromBodySizePartsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitBodyPartsNode.h, строка 63 · prototype

```
void FChaosExtractBodyPartsArrayFromBodySizePartsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118780)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118785"></a>

## FChaosGetOutfitClothCollectionsNode::FChaosGetOutfitClothCollectionsNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitClothCollectionsNode.cpp, строка 10 · function

```
FChaosGetOutfitClothCollectionsNode::FChaosGetOutfitClothCollectionsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–19

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterInputConnection(&Outfit)
14 Вызывает RegisterInputConnection(&LodIndex)
15 Вызывает RegisterOutputConnection(&Outfit, &Outfit)
16 Вызывает RegisterOutputConnection(&ClothCollections)
17 Вызывает RegisterOutputConnection(&NumLods)
18 Вызывает RegisterOutputConnection(&NumPieces)
```

<a id="sym-118786"></a>

## FChaosGetOutfitClothCollectionsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitClothCollectionsNode.cpp, строка 21 · function

```
void FChaosGetOutfitClothCollectionsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 21–53

```
23 Если (Out->IsA(&Outfit) || Out->IsA(&ClothCollections) || Out->IsA(&NumLods))
25   Объявляет — TObjectPtr<const UChaosOutfit> OutOutfit;
26   Если (const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfit))
28     Записывает в OutOutfit значение InOutfit
29     Вызывает SafeForwardInput(Context, &Outfit, &Outfit)
31   Иначе
34     Записывает в OutOutfit значение NewObject<UChaosOutfit>()
35     Вызывает SetValue(Context, OutOutfit, &Outfit)
38   Объявляет — const int32 InLODIndex = GetValue(Context, &LodIndex);
39   Объявляет — const int32 OutNumLods = (InLODIndex == INDEX_NONE) ? OutOutfit->GetNumLods() : FMath::Min(1, OutOutfit->GetNumLods());
40   Объявляет — const int32 OutNumPieces = OutOutfit->GetPieces().Num();
42   Объявляет — TArray<FManagedArrayCollection> OutClothCollections;
43   Вызывает OutClothCollections.Reserve(OutNumLods * OutNumPieces)
44   Перебор — for (const TSharedRef<const FManagedArrayCollection>& ClothCollection : OutOutfit->GetClothCollections(InLODIndex))
47     Вызывает OutClothCollections.Emplace(*ClothCollection)
49   Вызывает SetValue(Context, MoveTemp(OutClothCollections), &ClothCollections)
50   Вызывает SetValue(Context, OutNumLods, &NumLods)
51   Вызывает SetValue(Context, OutNumPieces, &NumPieces)
```

<a id="sym-118787"></a>

## FChaosGetOutfitClothCollectionsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitClothCollectionsNode.h, строка 25 · prototype

```
void FChaosGetOutfitClothCollectionsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118786)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118788"></a>

## FChaosGetOutfitRBFInterpolationDataNode::FChaosGetOutfitRBFInterpolationDataNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitRBFInterpolationDataNode.cpp, строка 11 · function

```
FChaosGetOutfitRBFInterpolationDataNode::FChaosGetOutfitRBFInterpolationDataNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–19

```
12 Инициализирует — : FDataflowNode(InParam, InGuid)
14 Вызывает RegisterInputConnection(&Outfit)
15 Вызывает RegisterInputConnection(&BodySizeIndex)
16 Вызывает RegisterInputConnection(&BodyPartIndex)
17 Вызывает RegisterOutputConnection(&Outfit, &Outfit)
18 Вызывает RegisterOutputConnection(&InterpolationData)
```

<a id="sym-118789"></a>

## FChaosGetOutfitRBFInterpolationDataNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitRBFInterpolationDataNode.cpp, строка 21 · function

```
void FChaosGetOutfitRBFInterpolationDataNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 21–56

```
23 Если (Out->IsA(&Outfit) || Out->IsA(&InterpolationData))
25   Объявляет — FMeshResizingRBFInterpolationData OutInterpolationData;
26   Если (const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfit))
28     Объявляет — using namespace UE::Chaos::OutfitAsset;
29     Объявляет — const FCollectionOutfitConstFacade OutfitFacade(InOutfit->GetOutfitCollection());
31     Объявляет — const int32 InBodySizeIndex = GetValue(Context, &BodySizeIndex);
32     Объявляет — const int32 InBodyPartIndex = GetValue(Context, &BodyPartIndex);
33     Если (InBodySizeIndex >= 0 && InBodySizeIndex < OutfitFacade.GetNumBodySizes())
35       Объявляет — const FCollectionOutfitConstFacade::FRBFInterpolationDataWrapper InterpolationDataWrapper = OutfitFacade.GetBodySizeInterpolationData(InBodySizeIndex);
36       Если (InterpolationDataWrapper.SampleIndices.IsValidIndex(InBodyPartIndex))
38         Записывает в OutInterpolationData.SampleIndices значение InterpolationDataWrapper.SampleIndices[InBodyPartIndex]
39         Записывает в OutInterpolationData.SampleRestPositions значение InterpolationDataWrapper.SampleRestPositions[InBodyPartIndex]
40         Записывает в OutInterpolationData.InterpolationWeights значение InterpolationDataWrapper.InterpolationWeights[InBodyPartIndex]
42       Иначе
44         Вызывает Context.Warning(FString::Printf(TEXT("The given BodyPartIndex [%d] doesn't index into this BodySize's NumBodyParts [%d]"), InBodyPartIndex, InterpolationDataWrapper.SampleIndices.Num()), this, Out)
47     Иначе
49       Вызывает Context.Warning(FString::Printf(TEXT("The given BodySizeIndex [%d] doesn't index into the NumBodySizes [%d]"), InBodySizeIndex, OutfitFacade.GetNumBodySizes()), this, Out)
53   Вызывает SafeForwardInput(Context, &Outfit, &Outfit)
54   Вызывает SetValue(Context, MoveTemp(OutInterpolationData), &InterpolationData)
```

<a id="sym-118790"></a>

## FChaosGetOutfitRBFInterpolationDataNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/GetOutfitRBFInterpolationDataNode.h, строка 25 · prototype

```
void FChaosGetOutfitRBFInterpolationDataNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118789)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118791"></a>

## FChaosOutfitAssetMakeOutfitNode::FChaosOutfitAssetMakeOutfitNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 11 · function

```
FChaosOutfitAssetMakeOutfitNode::FChaosOutfitAssetMakeOutfitNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–21

```
12 Инициализирует — : FDataflowNode(InParam, InGuid)
14 Вызывает RegisterOutputConnection(&Outfit)
16 Цикл — for (int32 Index = 0; Index < NumInitialClothAssets; ++Index)
18   Вызывает AddPins()
20 Вызывает check(GetNumInputs() == NumRequiredInputs + NumInitialClothAssets)
```

<a id="sym-118792"></a>

## FChaosOutfitAssetMakeOutfitNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 23 · function

```
void FChaosOutfitAssetMakeOutfitNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 23–57

```
25 Если (Out->IsA(&Outfit))
27   Объявляет — TObjectPtr<UChaosOutfit> OutOutfit = NewObject<UChaosOutfit>();
29   Объявляет — auto AddAsset = [&OutOutfit](const TObjectPtr<UChaosClothAssetBase>& InAsset) { if (InAsset && InAsset->GetNumClothSimulationModels()) // TODO Use future number of piece API instead { OutOutfit->Add(*InAsset); } };
37   Цикл — for (int32 InputIndex = 0; InputIndex < ClothAssets.Num(); ++InputIndex)
39     Объявляет — const FChaosClothAssetOrArrayType& InAssetOrArray = GetValue(Context, &ClothAssets[InputIndex]);
40     Если (!InAssetOrArray.IsArray())
42       Вызывает AddAsset(InAssetOrArray.Get())
44     Иначе
46       Объявляет — const TArray<TObjectPtr<UChaosClothAssetBase>>& InArray = InAssetOrArray.GetArray();
48       Цикл — for (int32 ElementIndex = 0; ElementIndex < InArray.Num(); ++ElementIndex)
50         Вызывает AddAsset(InArray[ElementIndex])
55   Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
```

<a id="sym-118793"></a>

## FChaosOutfitAssetMakeOutfitNode::Evaluate::__anon51d78f830102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 30 · function

```
FChaosOutfitAssetMakeOutfitNode::Evaluate::__anon51d78f830102(const TObjectPtr<UChaosClothAssetBase>& InAsset)
```

Лямбда AST · строки 30–35

```
29 Захват лямбды — [&OutOutfit]
31 Если (InAsset && InAsset->GetNumClothSimulationModels())
33   Вызывает OutOutfit->Add(*InAsset)
```

<a id="sym-118794"></a>

## FChaosOutfitAssetMakeOutfitNode::AddPins

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 59 · function

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeOutfitNode::AddPins()
```

AST · строки 59–64

```
61 Объявляет — const int32 Index = ClothAssets.AddDefaulted();
62 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
63 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-118795"></a>

## FChaosOutfitAssetMakeOutfitNode::GetPinsToRemove

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 66 · function

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeOutfitNode::GetPinsToRemove() const
```

AST · строки 66–75

```
68 Объявляет — const int32 Index = ClothAssets.Num() - 1;
69 Вызывает check(ClothAssets.IsValidIndex(Index))
70 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
72   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
74 Возвращает Super::GetPinsToRemove()
```

<a id="sym-118796"></a>

## FChaosOutfitAssetMakeOutfitNode::OnPinRemoved

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 77 · function

```
void FChaosOutfitAssetMakeOutfitNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 77–90

```
79 Объявляет — const int32 Index = ClothAssets.Num() - 1;
80 Вызывает check(ClothAssets.IsValidIndex(Index))
81 Ветка препроцессора — #if DO_CHECK
82   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
83   Вызывает check(Input)
84   Вызывает check(Input->GetName() == Pin.Name)
85   Вызывает check(Input->GetType() == Pin.Type)
87 Вызывает ClothAssets.SetNum(Index)
89 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-118797"></a>

## FChaosOutfitAssetMakeOutfitNode::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 92 · function

```
void FChaosOutfitAssetMakeOutfitNode::PostSerialize(const FArchive & Ar)
```

AST · строки 92–128

```
95 Если (Ar.IsLoading())
97   Цикл — for (int32 Index = 0; Index < NumInitialClothAssets; ++Index)
99     Вызывает check(FindInput(GetConnectionReference(Index)))
102   Цикл — for (int32 Index = NumInitialClothAssets; Index < ClothAssets.Num(); ++Index)
104     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
106   Если (Ar.IsTransacting())
108     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs();
109     Вызывает check(OrigNumRegisteredInputs >= NumRequiredInputs + NumInitialClothAssets)
110     Объявляет — const int32 OrigNumClothAssets = ClothAssets.Num();
111     Объявляет — const int32 OrigNumRegisteredClothAssets = (OrigNumRegisteredInputs - NumRequiredInputs);
112     Если (OrigNumRegisteredClothAssets > OrigNumClothAssets)
115       Вызывает ClothAssets.SetNum(OrigNumRegisteredClothAssets)
116       Цикл — for (int32 Index = OrigNumClothAssets; Index < ClothAssets.Num(); ++Index)
118         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
120       Вызывает ClothAssets.SetNum(OrigNumClothAssets)
123   Иначе
125     Вызывает ensureAlways(ClothAssets.Num() + NumRequiredInputs == GetNumInputs())
```

<a id="sym-118798"></a>

## FChaosOutfitAssetMakeOutfitNode::GetConnectionReference

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.cpp, строка 130 · function

```
UE::Dataflow::TConnectionReference<FChaosClothAssetOrArrayAnyType> FChaosOutfitAssetMakeOutfitNode::GetConnectionReference(int32 Index) const
```

AST · строки 130–133

```
132 Возвращает { &ClothAssets[Index], Index, &ClothAssets }
```

<a id="sym-118799"></a>

## FChaosOutfitAssetMakeOutfitNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 27 · prototype

```
void FChaosOutfitAssetMakeOutfitNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118792)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118800"></a>

## FChaosOutfitAssetMakeOutfitNode::AddPins

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 28 · prototype

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeOutfitNode::AddPins()
```

[Разбор связанной реализации](symbols-0119.md#sym-118794)

<a id="sym-118801"></a>

## FChaosOutfitAssetMakeOutfitNode::CanAddPin

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 29 · function

```
bool FChaosOutfitAssetMakeOutfitNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–32

```
31 Возвращает true
```

<a id="sym-118802"></a>

## FChaosOutfitAssetMakeOutfitNode::CanRemovePin

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 33 · function

```
bool FChaosOutfitAssetMakeOutfitNode::CanRemovePin() const
```

AST · строки 33–36

```
35 Возвращает ClothAssets.Num() > NumInitialClothAssets
```

<a id="sym-118803"></a>

## FChaosOutfitAssetMakeOutfitNode::GetPinsToRemove

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 37 · prototype

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeOutfitNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118795)

<a id="sym-118804"></a>

## FChaosOutfitAssetMakeOutfitNode::OnPinRemoved

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 38 · prototype

```
void FChaosOutfitAssetMakeOutfitNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0119.md#sym-118796)

<a id="sym-118805"></a>

## FChaosOutfitAssetMakeOutfitNode::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 39 · prototype

```
void FChaosOutfitAssetMakeOutfitNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0119.md#sym-118797)

<a id="sym-118806"></a>

## FChaosOutfitAssetMakeOutfitNode::GetConnectionReference

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeOutfitNode.h, строка 42 · prototype

```
UE::Dataflow::TConnectionReference<FChaosClothAssetOrArrayAnyType> FChaosOutfitAssetMakeOutfitNode::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118798)

<a id="sym-118807"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::FChaosOutfitAssetMakeSizedOutfitNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 14 · function

```
FChaosOutfitAssetMakeSizedOutfitNode::FChaosOutfitAssetMakeSizedOutfitNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 14–25

```
15 Инициализирует — : FDataflowNode(InParam, InGuid)
17 Вызывает RegisterOutputConnection(&Outfit)
18 Вызывает RegisterOutputConnection(&OutfitCollection)
20 Цикл — for (int32 Index = 0; Index < NumInitialSizedOutfitSources; ++Index)
22   Вызывает AddPins()
24 Вызывает check(GetNumInputs() == NumRequiredInputs + NumInitialSizedOutfitSources)
```

<a id="sym-118808"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 27 · function

```
void FChaosOutfitAssetMakeSizedOutfitNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 27–103

```
29 Объявляет — using namespace UE::Chaos::OutfitAsset;
31 Если (Out->IsA(&Outfit) || Out->IsA(&OutfitCollection))
33   Объявляет — TObjectPtr<UChaosOutfit> OutOutfit = NewObject<UChaosOutfit>();
34   Объявляет — UE::Chaos::OutfitAsset::FCollectionOutfitFacade OutfitFacade(OutOutfit->GetOutfitCollection());
37   Объявляет — const FGuid OutfitGuid = FGuid::NewGuid();
40   Объявляет — int32 NumOutfitSources = 0;
41   Цикл — for (int32 SourceIndex = 0; SourceIndex < SizedOutfitSources.Num(); ++SourceIndex)
43     Объявляет — const FChaosSizedOutfitSourceOrArrayType& SizedOutfitSourceOrArray = GetValue(Context, &SizedOutfitSources[SourceIndex]);
44     Перебор — for (const FChaosSizedOutfitSource& SizedOutfitSource : SizedOutfitSourceOrArray.Array)
46       Если (SizedOutfitSource.SourceAsset || !SizedOutfitSource.GetBodySizeName().IsEmpty())
48         Операция — ++NumOutfitSources
53   Объявляет — FScopedSlowTask SlowTask((float)NumOutfitSources, LOCTEXT("AddOutfitSources", "Adding sized outfit sources..."));
54   Вызывает SlowTask.MakeDialogDelayed(0.01f)
57   Цикл — for (int32 SourceIndex = 0; SourceIndex < SizedOutfitSources.Num(); ++SourceIndex)
59     Объявляет — const FChaosSizedOutfitSourceOrArrayType& SizedOutfitSourceOrArray = GetValue(Context, &SizedOutfitSources[SourceIndex]);
61     Перебор — for (const FChaosSizedOutfitSource& SizedOutfitSource : SizedOutfitSourceOrArray.Array)
63       Объявляет — FString BodySizeName = SizedOutfitSource.GetBodySizeName();
64       Объявляет — FString SourceAssetName;
66       Если (!SizedOutfitSource.SourceAsset)
68         Если (BodySizeName.IsEmpty())
70           Переходит к следующей итерации — continue;
72         Вызывает Context.Warning(FString::Printf(TEXT("Empty source asset specified for size [%s]."), *BodySizeName), this, Out)
73         Записывает в SourceAssetName значение TEXT("-")
75       Иначе
77         Записывает в SourceAssetName значение SizedOutfitSource.SourceAsset->GetName()
78         Если (BodySizeName.IsEmpty())
80           Вызывает Context.Info(FString::Printf(TEXT("The source asset [%s] has no body size, and therefore will use the default body size."), *SourceAssetName), this, Out)
81           Записывает в BodySizeName значение DefaultBodySize.ToString()
84       Если (OutfitFacade.HasBodySize(BodySizeName))
86         Вызывает Context.Warning(FString::Printf(TEXT("The body size [%s] already existed and had to be overwritten."), *BodySizeName), this, Out)
89       Вызывает SlowTask.EnterProgressFrame(1.f, FText::Format(LOCTEXT("AddOutfitSource", "Adding source asset [{0}] for body size [{1}]..."), FText::FromString(SourceAssetName), FText::FromString(BodySizeName)))
93       Вызывает SlowTask.TickProgress()
94       Вызывает SlowTask.ForceRefresh()
96       Вызывает OutOutfit->Add(SizedOutfitSource, OutfitGuid)
100   Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
101   Вызывает SetValue(Context, OutOutfit->GetOutfitCollection(), &OutfitCollection)
```

<a id="sym-118809"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::AddPins

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 105 · function

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeSizedOutfitNode::AddPins()
```

AST · строки 105–110

```
107 Объявляет — const int32 Index = SizedOutfitSources.AddDefaulted();
108 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
109 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-118810"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::GetPinsToRemove

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 112 · function

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeSizedOutfitNode::GetPinsToRemove() const
```

AST · строки 112–121

```
114 Объявляет — const int32 Index = SizedOutfitSources.Num() - 1;
115 Вызывает check(SizedOutfitSources.IsValidIndex(Index))
116 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
118   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
120 Возвращает Super::GetPinsToRemove()
```

<a id="sym-118811"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::OnPinRemoved

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 123 · function

```
void FChaosOutfitAssetMakeSizedOutfitNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 123–136

```
125 Объявляет — const int32 Index = SizedOutfitSources.Num() - 1;
126 Вызывает check(SizedOutfitSources.IsValidIndex(Index))
127 Ветка препроцессора — #if DO_CHECK
128   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
129   Вызывает check(Input)
130   Вызывает check(Input->GetName() == Pin.Name)
131   Вызывает check(Input->GetType() == Pin.Type)
133 Вызывает SizedOutfitSources.SetNum(Index)
135 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-118812"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 138 · function

```
void FChaosOutfitAssetMakeSizedOutfitNode::PostSerialize(const FArchive & Ar)
```

AST · строки 138–174

```
141 Если (Ar.IsLoading())
143   Цикл — for (int32 Index = 0; Index < NumInitialSizedOutfitSources; ++Index)
145     Вызывает check(FindInput(GetConnectionReference(Index)))
148   Цикл — for (int32 Index = NumInitialSizedOutfitSources; Index < SizedOutfitSources.Num(); ++Index)
150     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
152   Если (Ar.IsTransacting())
154     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs();
155     Вызывает check(OrigNumRegisteredInputs >= NumRequiredInputs + NumInitialSizedOutfitSources)
156     Объявляет — const int32 OrigNumSizedOutfitSources = SizedOutfitSources.Num();
157     Объявляет — const int32 OrigNumRegisteredSizedOutfitSources = (OrigNumRegisteredInputs - NumRequiredInputs);
158     Если (OrigNumRegisteredSizedOutfitSources > OrigNumSizedOutfitSources)
161       Вызывает SizedOutfitSources.SetNum(OrigNumRegisteredSizedOutfitSources)
162       Цикл — for (int32 Index = OrigNumSizedOutfitSources; Index < SizedOutfitSources.Num(); ++Index)
164         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
166       Вызывает SizedOutfitSources.SetNum(OrigNumSizedOutfitSources)
169   Иначе
171     Вызывает ensureAlways(SizedOutfitSources.Num() + NumRequiredInputs == GetNumInputs())
```

<a id="sym-118813"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::GetConnectionReference

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.cpp, строка 176 · function

```
UE::Dataflow::TConnectionReference<FChaosSizedOutfitSourceOrArrayAnyType> FChaosOutfitAssetMakeSizedOutfitNode::GetConnectionReference(int32 Index) const
```

AST · строки 176–179

```
178 Возвращает { &SizedOutfitSources[Index], Index, &SizedOutfitSources }
```

<a id="sym-118814"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 26 · prototype

```
void FChaosOutfitAssetMakeSizedOutfitNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118808)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118815"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::AddPins

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 27 · prototype

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeSizedOutfitNode::AddPins()
```

[Разбор связанной реализации](symbols-0119.md#sym-118809)

<a id="sym-118816"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::CanAddPin

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 28 · function

```
bool FChaosOutfitAssetMakeSizedOutfitNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–31

```
30 Возвращает true
```

<a id="sym-118817"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::CanRemovePin

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 32 · function

```
bool FChaosOutfitAssetMakeSizedOutfitNode::CanRemovePin() const
```

AST · строки 32–35

```
34 Возвращает SizedOutfitSources.Num() > NumInitialSizedOutfitSources
```

<a id="sym-118818"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::GetPinsToRemove

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 36 · prototype

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMakeSizedOutfitNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118810)

<a id="sym-118819"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::OnPinRemoved

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 37 · prototype

```
void FChaosOutfitAssetMakeSizedOutfitNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0119.md#sym-118811)

<a id="sym-118820"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 38 · prototype

```
void FChaosOutfitAssetMakeSizedOutfitNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0119.md#sym-118812)

<a id="sym-118821"></a>

## FChaosOutfitAssetMakeSizedOutfitNode::GetConnectionReference

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MakeSizedOutfitNode.h, строка 41 · prototype

```
UE::Dataflow::TConnectionReference<FChaosSizedOutfitSourceOrArrayAnyType> FChaosOutfitAssetMakeSizedOutfitNode::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118813)

<a id="sym-118822"></a>

## FChaosOutfitAssetMergeOutfitsNode::FChaosOutfitAssetMergeOutfitsNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 11 · function

```
FChaosOutfitAssetMergeOutfitsNode::FChaosOutfitAssetMergeOutfitsNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 11–21

```
12 Инициализирует — : FDataflowNode(InParam, InGuid)
14 Вызывает check(GetNumInputs() == NumRequiredInputs)
15 Цикл — for (int32 Index = 0; Index < NumInitialOptionalInputs; ++Index)
17   Вызывает AddPins()
19 Вызывает RegisterOutputConnection(&Outfit) .SetPassthroughInput(GetConnectionReference(0))
```

<a id="sym-118823"></a>

## FChaosOutfitAssetMergeOutfitsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 23 · function

```
void FChaosOutfitAssetMergeOutfitsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 23–51

```
25 Если (Out->IsA<TObjectPtr<const UChaosOutfit>>(&Outfit))
27   Объявляет — TObjectPtr<UChaosOutfit> OutOutfit;
29   Цикл — for (int32 Index = 0; Index < Outfits.Num(); ++Index)
31     Объявляет — const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfits[Index]);
32     Если (InOutfit && InOutfit->GetPieces().Num())
34       Если (!OutOutfit)
36         Записывает в OutOutfit значение NewObject<UChaosOutfit>()
38       Вызывает OutOutfit->Append(*InOutfit)
42   Если (OutOutfit)
44     Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
46   Иначе
48     Вызывает SafeForwardInput(Context, GetConnectionReference(0), &Outfit)
```

<a id="sym-118824"></a>

## FChaosOutfitAssetMergeOutfitsNode::AddPins

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 53 · function

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMergeOutfitsNode::AddPins()
```

AST · строки 53–58

```
55 Объявляет — const int32 Index = Outfits.AddDefaulted();
56 Объявляет — const FDataflowInput& Input = RegisterInputArrayConnection(GetConnectionReference(Index));
57 Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input.GetType(), Input.GetName() } }
```

<a id="sym-118825"></a>

## FChaosOutfitAssetMergeOutfitsNode::GetPinsToRemove

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 60 · function

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMergeOutfitsNode::GetPinsToRemove() const
```

AST · строки 60–69

```
62 Объявляет — const int32 Index = Outfits.Num() - 1;
63 Вызывает check(Outfits.IsValidIndex(Index))
64 Если (const FDataflowInput* const Input = FindInput(GetConnectionReference(Index)))
66   Возвращает { { UE::Dataflow::FPin::EDirection::INPUT, Input->GetType(), Input->GetName() } }
68 Возвращает Super::GetPinsToRemove()
```

<a id="sym-118826"></a>

## FChaosOutfitAssetMergeOutfitsNode::OnPinRemoved

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 71 · function

```
void FChaosOutfitAssetMergeOutfitsNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

AST · строки 71–84

```
73 Объявляет — const int32 Index = Outfits.Num() - 1;
74 Вызывает check(Outfits.IsValidIndex(Index))
75 Ветка препроцессора — #if DO_CHECK
76   Объявляет — const FDataflowInput* const Input = FindInput(GetConnectionReference(Index));
77   Вызывает check(Input)
78   Вызывает check(Input->GetName() == Pin.Name)
79   Вызывает check(Input->GetType() == Pin.Type)
81 Вызывает Outfits.SetNum(Index)
83 Возвращает Super::OnPinRemoved(Pin)
```

<a id="sym-118827"></a>

## FChaosOutfitAssetMergeOutfitsNode::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 86 · function

```
void FChaosOutfitAssetMergeOutfitsNode::PostSerialize(const FArchive & Ar)
```

AST · строки 86–119

```
88 Если (Ar.IsLoading())
90   Цикл — for (int32 Index = 0; Index < NumInitialOptionalInputs; ++Index)
92     Вызывает check(FindInput(GetConnectionReference(Index)))
94   Цикл — for (int32 Index = NumInitialOptionalInputs; Index < Outfits.Num(); ++Index)
96     Вызывает FindOrRegisterInputArrayConnection(GetConnectionReference(Index))
98   Если (Ar.IsTransacting())
100     Объявляет — const int32 OrigNumRegisteredInputs = GetNumInputs();
101     Вызывает check(OrigNumRegisteredInputs >= NumRequiredInputs + NumInitialOptionalInputs)
102     Объявляет — const int32 OrigNumCollections = Outfits.Num();
103     Объявляет — const int32 OrigNumRegisteredOutfits = OrigNumRegisteredInputs - NumRequiredInputs;
104     Если (OrigNumRegisteredOutfits > OrigNumCollections)
106       Вызывает Outfits.SetNum(GetNumInputs() - 1)
107       Цикл — for (int32 Index = OrigNumCollections; Index < Outfits.Num(); ++Index)
109         Вызывает UnregisterInputConnection(GetConnectionReference(Index))
111       Вызывает Outfits.SetNum(OrigNumCollections)
114   Иначе
116     Вызывает ensureAlways(Outfits.Num() == GetNumInputs())
```

<a id="sym-118828"></a>

## FChaosOutfitAssetMergeOutfitsNode::GetConnectionReference

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.cpp, строка 121 · function

```
UE::Dataflow::TConnectionReference<TObjectPtr<const UChaosOutfit>> FChaosOutfitAssetMergeOutfitsNode::GetConnectionReference(int32 Index) const
```

AST · строки 121–124

```
123 Возвращает { &Outfits[Index], Index, &Outfits }
```

<a id="sym-118829"></a>

## FChaosOutfitAssetMergeOutfitsNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 24 · prototype

```
void FChaosOutfitAssetMergeOutfitsNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118823)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118830"></a>

## FChaosOutfitAssetMergeOutfitsNode::AddPins

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 25 · prototype

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMergeOutfitsNode::AddPins()
```

[Разбор связанной реализации](symbols-0119.md#sym-118824)

<a id="sym-118831"></a>

## FChaosOutfitAssetMergeOutfitsNode::CanAddPin

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 26 · function

```
bool FChaosOutfitAssetMergeOutfitsNode::CanAddPin() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-118832"></a>

## FChaosOutfitAssetMergeOutfitsNode::CanRemovePin

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 30 · function

```
bool FChaosOutfitAssetMergeOutfitsNode::CanRemovePin() const
```

AST · строки 30–33

```
32 Возвращает Outfits.Num() > NumInitialOptionalInputs
```

<a id="sym-118833"></a>

## FChaosOutfitAssetMergeOutfitsNode::GetPinsToRemove

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 34 · prototype

```
TArray<UE::Dataflow::FPin> FChaosOutfitAssetMergeOutfitsNode::GetPinsToRemove() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118825)

<a id="sym-118834"></a>

## FChaosOutfitAssetMergeOutfitsNode::OnPinRemoved

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 35 · prototype

```
void FChaosOutfitAssetMergeOutfitsNode::OnPinRemoved(const UE::Dataflow::FPin & Pin)
```

[Разбор связанной реализации](symbols-0119.md#sym-118826)

<a id="sym-118835"></a>

## FChaosOutfitAssetMergeOutfitsNode::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 36 · prototype

```
void FChaosOutfitAssetMergeOutfitsNode::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0119.md#sym-118827)

<a id="sym-118836"></a>

## FChaosOutfitAssetMergeOutfitsNode::GetConnectionReference

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/MergeOutfitsNode.h, строка 39 · prototype

```
UE::Dataflow::TConnectionReference<TObjectPtr<const UChaosOutfit>> FChaosOutfitAssetMergeOutfitsNode::GetConnectionReference(int32 Index) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118828)

<a id="sym-118837"></a>

## UE::Chaos::OutfitAsset::Private::ExportToSkeletalMesh

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitAssetTerminalNode.cpp, строка 25 · function

```
void UE::Chaos::OutfitAsset::Private::ExportToSkeletalMesh(const TObjectPtr<const UChaosOutfitAsset> & OutfitAsset)
```

AST · строки 25–78

```
27 Объявляет — using namespace UE::Geometry;
28 Если (OutfitAsset)
31   Объявляет — const FString SkeletalMeshPath = FPackageName::GetLongPackagePath(OutfitAsset->GetOutermost()->GetName());
32   Объявляет — const FString OutfitAssetName = OutfitAsset->GetName();
33   Объявляет — FString SkeletalMeshName = FString(TEXT("SK_")) + (OutfitAssetName.StartsWith(TEXT("OA_")) ? OutfitAssetName.RightChop(3) : OutfitAssetName);
34   Объявляет — FString SkeletalMeshPackageName = FPaths::Combine(SkeletalMeshPath, SkeletalMeshName);
37   Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
38   Записывает в SaveAssetDialogConfig.DefaultPath значение SkeletalMeshPath
39   Записывает в SaveAssetDialogConfig.DefaultAssetName значение SkeletalMeshName
40   Вызывает SaveAssetDialogConfig.AssetClassNames.Add(USkeletalMesh::StaticClass()->GetClassPathName())
41   Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
42   Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveAssetDialogConfig", "Convert Outfit Asset To Skeletal Mesh As")
44   Объявляет — const FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
45   Объявляет — const FString AssetSavePath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
46   Объявляет — const FString AssetSavePackageName = FPackageName::ObjectPathToPackageName(AssetSavePath);
47   Объявляет — FText OutError;
48   Если (AssetSavePath.IsEmpty() || !FFileHelper::IsFilenameValidForSaving(AssetSavePackageName, OutError))
50     Завершает вызов без значения
52   Записывает в SkeletalMeshPackageName значение AssetSavePackageName
53   Записывает в SkeletalMeshName значение FPackageName::GetLongPackageAssetName(SkeletalMeshPackageName)
55   Объявляет — constexpr float NumSteps = 0.f;
56   Объявляет — FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ConvertToSkeletalMesh", "Converting Cloth Outfit to a Skeletal Mesh asset..."));
57   Вызывает SlowTask.MakeDialog()
59   Объявляет — UPackage* const SkeletalMeshPackage = CreatePackage(*SkeletalMeshPackageName);
60   Объявляет — USkeletalMesh* const SkeletalMesh = NewObject<USkeletalMesh>( SkeletalMeshPackage, USkeletalMesh::StaticClass(), FName(SkeletalMeshName), RF_Public | RF_Standalone | RF_Transactional);
68   Если (SkeletalMesh)
70     Вызывает OutfitAsset->ExportToSkeletalMesh(*SkeletalMesh)
73   Вызывает SkeletalMesh->MarkPackageDirty()
76   Вызывает FAssetRegistryModule::AssetCreated(SkeletalMesh)
```

<a id="sym-118838"></a>

## __anon0e9e64810102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitAssetTerminalNode.cpp, строка 87 · function

```
__anon0e9e64810102(UE::Dataflow::FContext& Context)
```

Лямбда AST · строки 87–95

```
86 Захват лямбды — [this]
88 Если (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>())
90   Если (const UChaosOutfitAsset* const OwnerOutfitAsset = Cast<UChaosOutfitAsset>(EngineContext->Owner))
92     Вызывает UE::Chaos::OutfitAsset::Private::ExportToSkeletalMesh(OwnerOutfitAsset)
```

<a id="sym-118839"></a>

## FChaosOutfitAssetTerminalNode::FChaosOutfitAssetTerminalNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitAssetTerminalNode.cpp, строка 82 · function

```
FChaosOutfitAssetTerminalNode::FChaosOutfitAssetTerminalNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 82–99

```
83 Инициализирует — : FDataflowTerminalNode(InParam, InGuid) #if WITH_EDITOR , ConvertToSkeletalMesh( FDataflowFunctionProperty::FDelegate::CreateLambda([this](UE::Dataflow::FContext& Context) { if (const UE::Dataflow::FEngineContext* EngineContext = Context.AsType<UE::Dataflow::FEngineContext>()) { if (const UChaosOutfitAsset* const OwnerOutfitAsset = Cast<UChaosOutfitAsset>(EngineContext->Owner)) { UE::Chaos::OutfitAsset::Private::ExportToSkeletalMesh(OwnerOutfitAsset); } } }))
98 Вызывает RegisterInputConnection(&Outfit)
```

<a id="sym-118840"></a>

## FChaosOutfitAssetTerminalNode::SetAssetValue

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitAssetTerminalNode.cpp, строка 101 · function

```
void FChaosOutfitAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

AST · строки 101–113

```
103 Если (TObjectPtr<UChaosOutfitAsset> OutfitAsset = Cast<UChaosOutfitAsset>(Asset))
105   Объявляет — const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfit);
108   Вызывает OutfitAsset->Build(InOutfit, &Context)
111   Вызывает OutfitAsset->MarkPackageDirty()
```

<a id="sym-118841"></a>

## FChaosOutfitAssetTerminalNode::SetAssetValue

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitAssetTerminalNode.h, строка 25 · prototype

```
void FChaosOutfitAssetTerminalNode::SetAssetValue(TObjectPtr<UObject> Asset,UE::Dataflow::FContext & Context) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118840)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118842"></a>

## FChaosOutfitAssetTerminalNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitAssetTerminalNode.h, строка 26 · function

```
void FChaosOutfitAssetTerminalNode::Evaluate(UE::Dataflow::FContext & Context) const
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-118843"></a>

## FChaosOutfitAssetOutfitQueryNode::FChaosOutfitAssetOutfitQueryNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitQueryNode.cpp, строка 10 · function

```
FChaosOutfitAssetOutfitQueryNode::FChaosOutfitAssetOutfitQueryNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–17

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterInputConnection(&Outfit)
14 Вызывает RegisterOutputConnection(&Outfit, &Outfit)
15 Вызывает RegisterOutputConnection(&bHasAnyValidPieces)
16 Вызывает RegisterOutputConnection(&bHasAnyValidBodySizes)
```

<a id="sym-118844"></a>

## FChaosOutfitAssetOutfitQueryNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitQueryNode.cpp, строка 19 · function

```
void FChaosOutfitAssetOutfitQueryNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 19–54

```
21 Объявляет — using namespace UE::Chaos::OutfitAsset;
22 Если (Out->IsA(&Outfit))
24   Вызывает SafeForwardInput(Context, &Outfit, &Outfit)
26 Иначе
26   Если (Out->IsA<bool>(&bHasAnyValidPieces))
28     Если (const TObjectPtr<const UChaosOutfit> InOutfit = GetValue(Context, &Outfit))
30       Объявляет — FCollectionOutfitConstFacade OutfitFacade(InOutfit->GetOutfitCollection());
31       Если (OutfitFacade.IsValid())
33         Объявляет — const bool bOutHasAnyValidPieces = !OutfitFacade.GetOutfitPiecesGuids().IsEmpty();
34         Вызывает SetValue(Context, bOutHasAnyValidPieces, &bHasAnyValidPieces)
35         Завершает вызов без значения
38     Вызывает SetValue(Context, false, &bHasAnyValidPieces)
40   Иначе
40     Если (Out->IsA<bool>(&bHasAnyValidBodySizes))
42       Если (const TObjectPtr<const UChaosOutfit> InOutfit = GetValue(Context, &Outfit))
44         Объявляет — FCollectionOutfitConstFacade OutfitFacade(InOutfit->GetOutfitCollection());
45         Если (OutfitFacade.IsValid())
47           Объявляет — const bool bOutHasAnyValidBodySizes = OutfitFacade.HasValidBodySize(bBodyPartMustExist, bMeasurementsMustExist, bInterpolationDataMustExist);
48           Вызывает SetValue(Context, bOutHasAnyValidBodySizes, &bHasAnyValidBodySizes)
49           Завершает вызов без значения
52       Вызывает SetValue(Context, false, &bHasAnyValidBodySizes)
```

<a id="sym-118845"></a>

## FChaosOutfitAssetOutfitQueryNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/OutfitQueryNode.h, строка 26 · prototype

```
void FChaosOutfitAssetOutfitQueryNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118844)

<a id="sym-118846"></a>

## FChaosSetOutfitClothCollectionNode::FChaosSetOutfitClothCollectionNode

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/SetOutfitClothCollectionNode.cpp, строка 10 · function

```
FChaosSetOutfitClothCollectionNode::FChaosSetOutfitClothCollectionNode(const UE::Dataflow::FNodeParameters & InParam,FGuid InGuid)
```

AST · строки 10–18

```
11 Инициализирует — : FDataflowNode(InParam, InGuid)
13 Вызывает RegisterInputConnection(&Outfit)
14 Вызывает RegisterInputConnection(&ClothCollection)
15 Вызывает RegisterInputConnection(&PieceIndex)
16 Вызывает RegisterInputConnection(&LODIndex)
17 Вызывает RegisterOutputConnection(&Outfit, &Outfit)
```

<a id="sym-118847"></a>

## FChaosSetOutfitClothCollectionNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/SetOutfitClothCollectionNode.cpp, строка 20 · function

```
void FChaosSetOutfitClothCollectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

AST · строки 20–55

```
22 Если (Out->IsA(&Outfit))
24   Если (const TObjectPtr<const UChaosOutfit>& InOutfit = GetValue(Context, &Outfit))
26     Объявляет — const int32 InPieceIndex = GetValue(Context, &PieceIndex);
27     Объявляет — const int32 InLODIndex = GetValue(Context, &LODIndex);
28     Если (InOutfit->GetPieces().IsValidIndex(InPieceIndex))
31       Если (InOutfit->GetPieces()[InPieceIndex].Collections.IsValidIndex(InLODIndex))
34         Объявляет — const FManagedArrayCollection& InCollection = GetValue<FManagedArrayCollection>(Context, &ClothCollection);
36         Объявляет — TObjectPtr<UChaosOutfit> OutOutfit = NewObject<UChaosOutfit>();
37         Вызывает OutOutfit->Append(*InOutfit)
39         Записывает в OutOutfit->GetPieces()[InPieceIndex].Collections[InLODIndex] значение MakeShared<const FManagedArrayCollection>(InCollection)
40         Вызывает SetValue<TObjectPtr<const UChaosOutfit>>(Context, OutOutfit, &Outfit)
41         Завершает вызов без значения
43       Иначе
45         Вызывает Context.Warning(FString::Printf(TEXT("The given LODIndex [%d] doesn't index into this Piece's LOD array of size [%d]"), InLODIndex, InOutfit->GetPieces()[InPieceIndex].Collections.Num()), this, Out)
48     Иначе
50       Вызывает Context.Warning(FString::Printf(TEXT("The given PieceIndex [%d] doesn't index into Pieces array of size [%d]"), InPieceIndex, InOutfit->GetPieces().Num()), this, Out)
53   Вызывает SafeForwardInput(Context, &Outfit, &Outfit)
```

<a id="sym-118848"></a>

## FChaosSetOutfitClothCollectionNode::Evaluate

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/SetOutfitClothCollectionNode.h, строка 26 · prototype

```
void FChaosSetOutfitClothCollectionNode::Evaluate(UE::Dataflow::FContext & Context,const FDataflowOutput * Out) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118847)

Комментарий исходника

```
~ Begin FDataflowNode interface
```

<a id="sym-118849"></a>

## FChaosSizedOutfitSourceOrArrayType::FChaosSizedOutfitSourceOrArrayType

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/SizedOutfitSourceAnyType.h, строка 20 · prototype

```
FChaosSizedOutfitSourceOrArrayType::FChaosSizedOutfitSourceOrArrayType()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118850"></a>

## FChaosSizedOutfitSourceOrArrayType::FChaosSizedOutfitSourceOrArrayType

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/SizedOutfitSourceAnyType.h, строка 22 · function

```
FChaosSizedOutfitSourceOrArrayType::FChaosSizedOutfitSourceOrArrayType(const FChaosSizedOutfitSource & SizedOutfitSource)
```

AST · строки 22–24

```
23 Инициализирует — : Array(&SizedOutfitSource, 1)
24 Пустое тело функции.
```

<a id="sym-118851"></a>

## FChaosSizedOutfitSourceOrArrayType::FChaosSizedOutfitSourceOrArrayType

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetDataflowNodes/Private/ChaosOutfitAsset/SizedOutfitSourceAnyType.h, строка 26 · function

```
FChaosSizedOutfitSourceOrArrayType::FChaosSizedOutfitSourceOrArrayType(const TArray<FChaosSizedOutfitSource> & SizedOutfitSources)
```

AST · строки 26–28

```
27 Инициализирует — : Array(SizedOutfitSources)
28 Пустое тело функции.
```

<a id="sym-118852"></a>

## UAssetDefinition_OutfitAsset::GetAssetDisplayName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.cpp, строка 18 · function

```
FText UAssetDefinition_OutfitAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_OutfitAsset", "OutfitAsset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_OutfitAsset", "OutfitAsset")
```

<a id="sym-118853"></a>

## UAssetDefinition_OutfitAsset::GetAssetClass

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_OutfitAsset::GetAssetClass() const
```

Возвращает результат UChaosOutfitAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UChaosOutfitAsset::StaticClass()
```

<a id="sym-118854"></a>

## UAssetDefinition_OutfitAsset::GetAssetColor

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.cpp, строка 28 · function

```
FLinearColor UAssetDefinition_OutfitAsset::GetAssetColor() const
```

AST · строки 28–31

```
30 Возвращает UE::Chaos::OutfitAsset::Private::OutfitAssetColor
```

<a id="sym-118855"></a>

## UAssetDefinition_OutfitAsset::GetAssetCategories

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.cpp, строка 33 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_OutfitAsset::GetAssetCategories() const
```

AST · строки 33–40

```
35 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Physics, LOCTEXT("AssetDefinition_OutfitAssetSubMenu", "Chaos Cloth"), ECategoryMenuType::Section) };
39 Возвращает Categories
```

<a id="sym-118856"></a>

## UAssetDefinition_OutfitAsset::LoadThumbnailInfo

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.cpp, строка 42 · function

```
UThumbnailInfo * UAssetDefinition_OutfitAsset::LoadThumbnailInfo(const FAssetData & InAsset) const
```

AST · строки 42–45

```
44 Возвращает UE::Editor::FindOrCreateThumbnailInfo(InAsset.GetAsset(), USceneThumbnailInfo::StaticClass())
```

<a id="sym-118857"></a>

## UAssetDefinition_OutfitAsset::OpenAssets

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.cpp, строка 47 · function

```
EAssetCommandResult UAssetDefinition_OutfitAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 47–88

```
49 Объявляет — TArray<UChaosOutfitAsset*> OutfitObjects = OpenArgs.LoadObjects<UChaosOutfitAsset>();
52 Если (OutfitObjects.Num() > 0 && OutfitObjects[0])
54   Если (OutfitObjects[0]->GetDataflowInstance().GetDataflowAsset())
57     Объявляет — UAssetEditorSubsystem* const AssetEditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>();
58     Если (UDataflowEditor* const AssetEditor = NewObject<UDataflowEditor>(AssetEditorSubsystem, NAME_None, RF_Transient))
60       Вызывает AssetEditor->RegisterToolCategories({"General", "Cloth"})
62       Если (UDataflowSimulationSettings* const SimulationSettings = NewObject<UDataflowSimulationSettings>())
64         Записывает в SimulationSettings->bIsSimulationPlayingByDefault значение true
65         Записывает в SimulationSettings->bIsAsyncCachingSupported значение false
66         Записывает в SimulationSettings->bIsAsyncCachingEnabledByDefault значение false
67         Вызывает AssetEditor->AddEditorSettings(SimulationSettings)
70       Если (UDataflowEvaluationSettings* const EvaluationSettings = NewObject<UDataflowEvaluationSettings>())
72         Записывает в EvaluationSettings->bAllowEvaluationInPIE значение true
73         Вызывает AssetEditor->AddEditorSettings(EvaluationSettings)
76       Объявляет — static const TCHAR* const Path = TEXT("/ChaosOutfitAsset/BP_OutfitPreview.BP_OutfitPreview_C");
77       Объявляет — const TSubclassOf<AActor> PreviewClass = StaticLoadClass(AActor::StaticClass(), nullptr, Path);
78       Вызывает AssetEditor->Initialize({ OutfitObjects[0] }, PreviewClass)
81   Иначе
83     Вызывает FSimpleAssetEditor::CreateEditor(EToolkitMode::Standalone, OpenArgs.ToolkitHost, OutfitObjects[0])
85   Возвращает EAssetCommandResult::Handled
87 Возвращает EAssetCommandResult::Unhandled
```

<a id="sym-118858"></a>

## UAssetDefinition_OutfitAsset::GetAssetDisplayName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.h, строка 14 · prototype

```
FText UAssetDefinition_OutfitAsset::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118852)

<a id="sym-118859"></a>

## UAssetDefinition_OutfitAsset::GetAssetClass

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.h, строка 15 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_OutfitAsset::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118853)

<a id="sym-118860"></a>

## UAssetDefinition_OutfitAsset::GetAssetColor

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_OutfitAsset::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118854)

<a id="sym-118861"></a>

## UAssetDefinition_OutfitAsset::GetAssetCategories

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_OutfitAsset::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118855)

<a id="sym-118862"></a>

## UAssetDefinition_OutfitAsset::LoadThumbnailInfo

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.h, строка 18 · prototype

```
UThumbnailInfo * UAssetDefinition_OutfitAsset::LoadThumbnailInfo(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118856)

<a id="sym-118863"></a>

## UAssetDefinition_OutfitAsset::OpenAssets

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/AssetDefinition_OutfitAsset.h, строка 20 · prototype

```
EAssetCommandResult UAssetDefinition_OutfitAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0119.md#sym-118857)

<a id="sym-118864"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::StartupModule

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 32 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::StartupModule()
```

AST · строки 32–88

```
35 Вызывает FOutfitAssetEditorStyle::Get()
38 Вызывает FOutfitEditorCommands::Register()
41 Записывает в StartupCallbackDelegateHandle значение UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FOutfitAssetEditorModule::RegisterMenus))
44 Вызывает UThumbnailManager::Get().RegisterCustomRenderer(UChaosOutfitAsset::StaticClass(), UChaosClothAssetThumbnailRenderer_Internal::StaticClass())
46 Объявляет — const FSlateIcon ChaosOutfitAssetIcon("OutfitAssetEditorStyle", "ClassThumbnail.ChaosOutfitAsset");
48 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosOutfitAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosOutfitAsset/EmptyOutfitAssetTemplate.EmptyOutfitAssetTemplate")), .DisplayName = LOCTEXT("SelectEmptyTemplate", "Empty Dataflow"), .Tooltip = LOCTEXT("SelectEmptyTemplateTooltip", "Add an empty Dataflow with an Outfit Asset Terminal node."), .Icon = ChaosOutfitAssetIcon })
57 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosOutfitAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosOutfitAsset/OutfitAssetTemplate.OutfitAssetTemplate")), .DisplayName = LOCTEXT("SelectSimpleOutfitTemplate", "Simple Outfit"), .Tooltip = LOCTEXT("SelectSimpleOutfitTemplateTooltip", "Add a Dataflow with a simple Cloth Asset aggregator graph. Allows to simulate multiple Cloth Assets from the same ChaosClothComponent."), .Icon = ChaosOutfitAssetIcon })
66 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosOutfitAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosOutfitAsset/MakeResizableOutfitTemplate.MakeResizableOutfitTemplate")), .DisplayName = LOCTEXT("SelectResizableOutfitTemplate", "Resizable Outfit"), .Tooltip = LOCTEXT("SelectResizableOutfitTemplateTooltip", "Add a Dataflow that builds a single resizable garment from multiple Cloth Assets. Body sizes will have to be provided in addition to the multiple Cloth Assets."), .Icon = ChaosOutfitAssetIcon })
75 Вызывает FDataflowTemplateRegistry::Get().RegisterTemplateAsset( UChaosOutfitAsset::StaticClass(), { .AssetPath = FSoftObjectPath(TEXT("/ChaosOutfitAsset/ResizeOutfitTemplate.ResizeOutfitTemplate")), .DisplayName = LOCTEXT("SelectResizingGraph", "Resizing Graph"), .Tooltip = LOCTEXT("SelectResizingGraphTooltip", "Resizing graph to test a resizable Outfit Asset."), .Icon = ChaosOutfitAssetIcon })
84 Записывает в DataflowMenusHandle значение UE::DataflowAssetDefinitionHelpers::RegisterDataflowAssetMenus(UChaosOutfitAsset::StaticClass())
87 Вызывает RegisterOutfitRenderableTypes()
```

<a id="sym-118865"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::ShutdownModule

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 90 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::ShutdownModule()
```

AST · строки 90–103

```
92 Если (UObjectInitialized())
96   Вызывает UE::DataflowAssetDefinitionHelpers::UnregisterDataflowAssetMenus(DataflowMenusHandle)
98   Вызывает UToolMenus::UnRegisterStartupCallback(StartupCallbackDelegateHandle)
99   Вызывает FOutfitEditorCommands::Unregister()
101   Вызывает UThumbnailManager::Get().UnregisterCustomRenderer(UChaosOutfitAsset::StaticClass())
```

<a id="sym-118866"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 107 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus()
```

AST · строки 107–170

```
109 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
111 Объявляет — UToolMenu* const ToolMenu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.ChaosOutfitAsset");
112 Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection("GetAssetActions");
114 Вызывает Section.AddDynamicEntry("ConvertToSkeletalMesh", FNewToolMenuSectionDelegate::CreateLambda( [this](FToolMenuSection& Section) { if (const UContentBrowserAssetContextMenuContext* const Context = Section.FindContext<UContentBrowserAssetContextMenuContext>()) { if (Algo::AllOf( Context->SelectedAssets, // Don't use Context->GetSelectedObjects() to avoid unnecessary loading the asset [](const FAssetData& Asset) { return Asset.AssetClassPath == UChaosOutfitAsset::StaticClass()->GetClassPathName(); })) { const bool bIsChaosClothAssetToolsModuleLoaded = FModuleManager::Get().IsModuleLoaded("ChaosClothAssetTools"); const TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>(); CommandList->MapAction( FOutfitEditorCommands::Get().GetConvertToSkeletalMesh(), FExecuteAction::CreateWeakLambda( Context, [Context]() // ExecuteAction { const float NumSteps = (float)Context->SelectedAssets.Num() + 1.f; FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ConvertingToSkeletalMeshes", "Converting Outfit(s) to SkeletalMesh(es)...")); SlowTask.MakeDialog(); SlowTask.EnterProgressFrame(1.f, LOCTEXT("LoadingOutfitAsset", "Loading OutfitAsset(s)...")); const TArray<TObjectPtr<UObject>> SelectedObjects(Context->LoadSelectedObjects<UObject>()); for (const TObjectPtr<const UObject> SelectedObject : SelectedObjects) { SlowTask.EnterProgressFrame(1.f, LOCTEXT("ConvertingToSkeletalMesh", "Converting OutfitAsset to SkeletalMesh...")); if (const TObjectPtr<const UChaosOutfitAsset> OutfitAsset = Cast<const UChaosOutfitAsset>(SelectedObject)) { ConvertToSkeletalMesh(*OutfitAsset); } } }), FCanExecuteAction::CreateWeakLambda( Context, [bIsChaosClothAssetToolsModuleLoaded]() // CanExecuteAction { return bIsChaosClothAssetToolsModuleLoaded; })); const TAttribute<FText> ToolTipOverride = bIsChaosClothAssetToolsModuleLoaded ? LOCTEXT("ConvertToSkeletalMeshes", "Convert the selected OutfitAsset(s) to SkeletalMesh(es).") : LOCTEXT("ChaosClothAssetEditorMustBeLoaded", "The ChaosClothAssetEditor plug-in must be loaded to enable this action."); Section.AddMenuEntryWithCommandList( FOutfitEditorCommands::Get().GetConvertToSkeletalMesh(), CommandList, TAttribute<FText>(), ToolTipOverride, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert")); // Could also use Icons.SkeletalMesh if it makes more sense } } }))
```

<a id="sym-118867"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 116 · function

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102(FToolMenuSection& Section)
```

Лямбда AST · строки 116–169

```
115 Захват лямбды — [this]
117 Если (const UContentBrowserAssetContextMenuContext* const Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
119   Если (Algo::AllOf( Context->SelectedAssets, // Don't use Context->GetSelectedObjects() to avoid unnecessary loading the asset [](const FAssetData& Asset) { return Asset.AssetClassPath == UChaosOutfitAsset::StaticClass()->GetClassPathName(); }))
126     Объявляет — const bool bIsChaosClothAssetToolsModuleLoaded = FModuleManager::Get().IsModuleLoaded("ChaosClothAssetTools");
128     Объявляет — const TSharedPtr<FUICommandList> CommandList = MakeShared<FUICommandList>();
129     Вызывает CommandList->MapAction( FOutfitEditorCommands::Get().GetConvertToSkeletalMesh(), FExecuteAction::CreateWeakLambda( Context, [Context]() // ExecuteAction { const float NumSteps = (float)Context->SelectedAssets.Num() + 1.f; FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ConvertingToSkeletalMeshes", "Converting Outfit(s) to SkeletalMesh(es)...")); SlowTask.MakeDialog(); SlowTask.EnterProgressFrame(1.f, LOCTEXT("LoadingOutfitAsset", "Loading OutfitAsset(s)...")); const TArray<TObjectPtr<UObject>> SelectedObjects(Context->LoadSelectedObjects<UObject>()); for (const TObjectPtr<const UObject> SelectedObject : SelectedObjects) { SlowTask.EnterProgressFrame(1.f, LOCTEXT("ConvertingToSkeletalMesh", "Converting OutfitAsset to SkeletalMesh...")); if (const TObjectPtr<const UChaosOutfitAsset> OutfitAsset = Cast<const UChaosOutfitAsset>(SelectedObject)) { ConvertToSkeletalMesh(*OutfitAsset); } } }), FCanExecuteAction::CreateWeakLambda( Context, [bIsChaosClothAssetToolsModuleLoaded]() // CanExecuteAction { return bIsChaosClothAssetToolsModuleLoaded; }))
158     Объявляет — const TAttribute<FText> ToolTipOverride = bIsChaosClothAssetToolsModuleLoaded ? LOCTEXT("ConvertToSkeletalMeshes", "Convert the selected OutfitAsset(s) to SkeletalMesh(es).") : LOCTEXT("ChaosClothAssetEditorMustBeLoaded", "The ChaosClothAssetEditor plug-in must be loaded to enable this action.");
161     Вызывает Section.AddMenuEntryWithCommandList( FOutfitEditorCommands::Get().GetConvertToSkeletalMesh(), CommandList, TAttribute<FText>(), ToolTipOverride, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Convert"))
```

<a id="sym-118868"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102::__anonb66d7e560202

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 122 · function

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102::__anonb66d7e560202(const FAssetData& Asset)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает Asset.AssetClassPath == UChaosOutfitAsset::StaticClass()->GetClassPathName()
```

<a id="sym-118869"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102::__anonb66d7e560302

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 134 · function

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102::__anonb66d7e560302()
```

Лямбда AST · строки 134–150

```
133 Захват лямбды — [Context]
135 Объявляет — const float NumSteps = (float)Context->SelectedAssets.Num() + 1.f;
136 Объявляет — FScopedSlowTask SlowTask(NumSteps, LOCTEXT("ConvertingToSkeletalMeshes", "Converting Outfit(s) to SkeletalMesh(es)..."));
137 Вызывает SlowTask.MakeDialog()
139 Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("LoadingOutfitAsset", "Loading OutfitAsset(s)..."))
140 Объявляет — const TArray<TObjectPtr<UObject>> SelectedObjects(Context->LoadSelectedObjects<UObject>());
142 Перебор — for (const TObjectPtr<const UObject> SelectedObject : SelectedObjects)
144   Вызывает SlowTask.EnterProgressFrame(1.f, LOCTEXT("ConvertingToSkeletalMesh", "Converting OutfitAsset to SkeletalMesh..."))
145   Если (const TObjectPtr<const UChaosOutfitAsset> OutfitAsset = Cast<const UChaosOutfitAsset>(SelectedObject))
147     Вызывает ConvertToSkeletalMesh(*OutfitAsset)
```

<a id="sym-118870"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102::__anonb66d7e560402

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 154 · function

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::RegisterMenus::__anonb66d7e560102::__anonb66d7e560402()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [bIsChaosClothAssetToolsModuleLoaded]
155 Возвращает bIsChaosClothAssetToolsModuleLoaded
```

<a id="sym-118871"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::ConvertToSkeletalMesh

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 172 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEditorModule::ConvertToSkeletalMesh(const UChaosOutfitAsset & OutfitAsset)
```

AST · строки 172–212

```
175 Объявляет — const FString SkeletalMeshPath = FPackageName::GetLongPackagePath(OutfitAsset.GetOutermost()->GetName());
176 Объявляет — const FString OutfitAssetName = OutfitAsset.GetName();
177 Объявляет — FString SkeletalMeshName = FString(TEXT("SK_")) + (OutfitAssetName.StartsWith(TEXT("OA_")) ? OutfitAssetName.RightChop(3) : OutfitAssetName);
178 Объявляет — FString SkeletalMeshPackageName = FPaths::Combine(SkeletalMeshPath, SkeletalMeshName);
179 Если (FindPackage(nullptr, *SkeletalMeshPackageName))
181   Вызывает MakeUniqueObjectName(nullptr, UPackage::StaticClass(), FName(SkeletalMeshPackageName)).ToString(SkeletalMeshPackageName)
182   Записывает в SkeletalMeshName значение FPaths::GetBaseFilename(SkeletalMeshPackageName)
184 Объявляет — UPackage* const SkeletalMeshPackage = CreatePackage(*SkeletalMeshPackageName);
185 Если (USkeletalMesh* const SkeletalMesh = NewObject<USkeletalMesh>( SkeletalMeshPackage, USkeletalMesh::StaticClass(), FName(SkeletalMeshName), RF_Public | RF_Standalone | RF_Transactional))
192   Вызывает OutfitAsset.ExportToSkeletalMesh(*SkeletalMesh)
194   Вызывает SkeletalMesh->MarkPackageDirty()
196   Вызывает FAssetRegistryModule::AssetCreated(SkeletalMesh)
199   Объявляет — FString SkeletonName = FString(TEXT("SKEL_")) + (OutfitAssetName.StartsWith(TEXT("OA_")) ? OutfitAssetName.RightChop(3) : OutfitAssetName);
200   Объявляет — FString SkeletonPackageName = FPaths::Combine(SkeletalMeshPath, SkeletonName);
201   Если (FindPackage(nullptr, *SkeletonPackageName))
203     Вызывает MakeUniqueObjectName(nullptr, UPackage::StaticClass(), FName(SkeletonPackageName)).ToString(SkeletonPackageName)
204     Записывает в SkeletonName значение FPaths::GetBaseFilename(SkeletonPackageName)
206   Объявляет — USkeletonFactory* const SkeletonFactory = NewObject<USkeletonFactory>();
207   Записывает в SkeletonFactory->TargetSkeletalMesh значение SkeletalMesh
209   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
210   Вызывает AssetToolsModule.Get().CreateAsset(SkeletonName, SkeletalMeshPath, USkeleton::StaticClass(), SkeletonFactory)
```

<a id="sym-118872"></a>

## IMPLEMENT_MODULE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/ChaosOutfitAssetEditorModule.cpp, строка 219 · prototype

```
IMPLEMENT_MODULE(UE::Chaos::OutfitAsset::FOutfitAssetEditorModule,ChaosOutfitAssetEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-118873"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::FOutfitAssetEditorStyle

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.cpp, строка 10 · function

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::FOutfitAssetEditorStyle()
```

AST · строки 10–22

```
11 Инициализирует — : FSlateStyleSet("OutfitAssetEditorStyle")
13 Объявляет — const TSharedPtr<IPlugin> ChaosOutfitAssetPlugin = IPluginManager::Get().FindPlugin("ChaosOutfitAsset");
14 Если (ChaosOutfitAssetPlugin.IsValid())
16   Вызывает SetContentRoot(ChaosOutfitAssetPlugin->GetBaseDir() / TEXT("Resources"))
18   Вызывает Set("ClassIcon.ChaosOutfitAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("OutfitAsset_16.svg")), FVector2D(16)))
19   Вызывает Set("ClassThumbnail.ChaosOutfitAsset", new FSlateVectorImageBrush(RootToContentDir(TEXT("OutfitAsset_64.svg")), FVector2D(64)))
21 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-118874"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::~FOutfitAssetEditorStyle

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.cpp, строка 24 · function

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::~FOutfitAssetEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-118875"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::Get

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.cpp, строка 29 · function

```
FOutfitAssetEditorStyle & UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает TLazySingleton<FOutfitAssetEditorStyle>::Get()
```

<a id="sym-118876"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::TearDown

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.cpp, строка 34 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::TearDown()
```

AST · строки 34–37

```
36 Вызывает TLazySingleton<FOutfitAssetEditorStyle>::TearDown()
```

<a id="sym-118877"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::Get

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.h, строка 16 · prototype

```
FOutfitAssetEditorStyle & UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0119.md#sym-118875)

<a id="sym-118878"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::TearDown

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.h, строка 17 · prototype

```
void UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::TearDown()
```

[Разбор связанной реализации](symbols-0119.md#sym-118876)

<a id="sym-118879"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::FOutfitAssetEditorStyle

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetEditorStyle.h, строка 22 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetEditorStyle::FOutfitAssetEditorStyle()
```

[Разбор связанной реализации](symbols-0119.md#sym-118873)

<a id="sym-118880"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogChaosOutfitAssetFactory,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-118881"></a>

## UChaosOutfitAssetFactory::UChaosOutfitAssetFactory

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.cpp, строка 15 · function

```
UChaosOutfitAssetFactory::UChaosOutfitAssetFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–21

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в bEditorImport значение true
19 Записывает в bEditAfterNew значение true
20 Записывает в SupportedClass значение UChaosOutfitAsset::StaticClass()
```

<a id="sym-118882"></a>

## UChaosOutfitAssetFactory::FactoryCreateNew

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.cpp, строка 23 · function

```
UObject * UChaosOutfitAssetFactory::FactoryCreateNew(UClass * Class,UObject * Parent,FName Name,EObjectFlags Flags,UObject *,FFeedbackContext *)
```

AST · строки 23–37

```
25 Объявляет — UObject* const NewAsset = NewObject<UObject>(Parent, Class, Name, Flags | RF_Transactional | RF_Public | RF_Standalone);
26 Если (!NewAsset)
28   Объявляет — const FText ErrorMessage = FText::Format(LOCTEXT("ErrorCreatingNewAsset", "Failed to create a new asset {0}."), FText::FromName(Name));
29   Вызывает UE_LOGF(LogChaosOutfitAssetFactory, Error, "%ls", *ErrorMessage.ToString())
30   Возвращает nullptr
32 Вызывает NewAsset->MarkPackageDirty()
35 Вызывает UE::DataflowAssetDefinitionHelpers::SetDataflowFromTemplatePicker(NewAsset, /*bShowDefaultBlankOption*/ false)
36 Возвращает NewAsset
```

<a id="sym-118883"></a>

## UChaosOutfitAssetFactory::GetDefaultNewAssetName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.cpp, строка 39 · function

```
FString UChaosOutfitAssetFactory::GetDefaultNewAssetName() const
```

AST · строки 39–42

```
41 Возвращает FString(TEXT("OA_NewOutfitAsset"))
```

<a id="sym-118884"></a>

## UChaosOutfitAssetFactory::UChaosOutfitAssetFactory

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.h, строка 16 · prototype

```
UChaosOutfitAssetFactory::UChaosOutfitAssetFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0119.md#sym-118881)

<a id="sym-118885"></a>

## UChaosOutfitAssetFactory::CanCreateNew

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.h, строка 20 · function

```
bool UChaosOutfitAssetFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-118886"></a>

## UChaosOutfitAssetFactory::FactoryCanImport

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.h, строка 21 · function

```
bool UChaosOutfitAssetFactory::FactoryCanImport(const FString & Filename)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-118887"></a>

## UChaosOutfitAssetFactory::ShouldShowInNewMenu

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.h, строка 22 · function

```
bool UChaosOutfitAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-118888"></a>

## UChaosOutfitAssetFactory::FactoryCreateNew

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.h, строка 23 · prototype

```
UObject * UChaosOutfitAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0119.md#sym-118882)

<a id="sym-118889"></a>

## UChaosOutfitAssetFactory::GetDefaultNewAssetName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitAssetFactory.h, строка 24 · prototype

```
FString UChaosOutfitAssetFactory::GetDefaultNewAssetName() const
```

[Разбор связанной реализации](symbols-0119.md#sym-118883)

<a id="sym-118890"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::FOutfitEditorCommands

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.cpp, строка 10 · function

```
UE::Chaos::OutfitAsset::FOutfitEditorCommands::FOutfitEditorCommands()
```

AST · строки 10–17

```
11 Инициализирует — : TBaseCharacterFXEditorCommands<FOutfitEditorCommands>( "ChaosClothOutfitEditor", LOCTEXT("ContextDescription", "Outfit Editor"), NAME_None, // Parent FOutfitEditorStyle::Get().GetStyleSetName())
16 Пустое тело функции.
```

<a id="sym-118891"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::RegisterCommands

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.cpp, строка 19 · function

```
void UE::Chaos::OutfitAsset::FOutfitEditorCommands::RegisterCommands()
```

AST · строки 19–24

```
21 Вызывает TBaseCharacterFXEditorCommands::RegisterCommands()
23 Вызывает UI_COMMAND(ConvertToSkeletalMesh, "Convert to SkeletalMesh", "Convert the selected OutfitAsset(s) to SkeletalMesh(es).", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-118892"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::UpdateToolCommandBinding

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.cpp, строка 26 · function

```
void UE::Chaos::OutfitAsset::FOutfitEditorCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind)
```

AST · строки 26–39

```
28 Если (FOutfitEditorCommands::IsRegistered())
30   Если (bUnbind)
32     Вызывает FOutfitEditorCommands::Get().UnbindActiveCommands(UICommandList)
34   Иначе
36     Вызывает FOutfitEditorCommands::Get().BindCommandsForCurrentTool(UICommandList, Tool)
```

<a id="sym-118893"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::FOutfitEditorCommands

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.h, строка 12 · prototype

```
UE::Chaos::OutfitAsset::FOutfitEditorCommands::FOutfitEditorCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118890)

<a id="sym-118894"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::UpdateToolCommandBinding

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.h, строка 19 · prototype

```
void UE::Chaos::OutfitAsset::FOutfitEditorCommands::UpdateToolCommandBinding(UInteractiveTool * Tool,TSharedPtr<FUICommandList> UICommandList,bool bUnbind=false)
```

[Разбор связанной реализации](symbols-0119.md#sym-118892)

Комментарий исходника

```
Add or remove commands relevant to Tool to the given UICommandList.
Call this when the active tool changes (e.g. on ToolManager.OnToolStarted / OnToolEnded).
@param bUnbind if true, commands are removed, otherwise added.
```

<a id="sym-118895"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::GetConvertToSkeletalMesh

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.h, строка 21 · function

```
const TSharedPtr<FUICommandInfo> & UE::Chaos::OutfitAsset::FOutfitEditorCommands::GetConvertToSkeletalMesh() const
```

Границы Ctags · строки 21–24

```
23 Возвращает ConvertToSkeletalMesh
```

<a id="sym-118896"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::RegisterCommands

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.h, строка 30 · prototype

```
void UE::Chaos::OutfitAsset::FOutfitEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0119.md#sym-118891)

Комментарий исходника

```
~ Begin TBaseCharacterFXEditorCommands<FOutfitEditorCommands> interface
```

<a id="sym-118897"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorCommands::GetToolDefaultObjectList

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorCommands.h, строка 32 · function

```
void UE::Chaos::OutfitAsset::FOutfitEditorCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-118898"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::FOutfitEditorStyle

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.cpp, строка 9 · function

```
UE::Chaos::OutfitAsset::FOutfitEditorStyle::FOutfitEditorStyle()
```

AST · строки 9–13

```
10 Инициализирует — : FSlateStyleSet(StyleName)
12 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-118899"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::~FOutfitEditorStyle

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.cpp, строка 15 · function

```
UE::Chaos::OutfitAsset::FOutfitEditorStyle::~FOutfitEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-118900"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::Get

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.cpp, строка 20 · function

```
FOutfitEditorStyle & UE::Chaos::OutfitAsset::FOutfitEditorStyle::Get()
```

Границы Ctags · строки 20–23

```
22 Возвращает TLazySingleton<FOutfitEditorStyle>::Get()
```

<a id="sym-118901"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::TearDown

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.cpp, строка 25 · function

```
void UE::Chaos::OutfitAsset::FOutfitEditorStyle::TearDown()
```

AST · строки 25–28

```
27 Вызывает TLazySingleton<FOutfitEditorStyle>::TearDown()
```

<a id="sym-118902"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::Get

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.h, строка 18 · prototype

```
FOutfitEditorStyle & UE::Chaos::OutfitAsset::FOutfitEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0119.md#sym-118900)

<a id="sym-118903"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::TearDown

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.h, строка 19 · prototype

```
void UE::Chaos::OutfitAsset::FOutfitEditorStyle::TearDown()
```

[Разбор связанной реализации](symbols-0119.md#sym-118901)

<a id="sym-118904"></a>

## UE::Chaos::OutfitAsset::FOutfitEditorStyle::FOutfitEditorStyle

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitEditorStyle.h, строка 24 · prototype

```
UE::Chaos::OutfitAsset::FOutfitEditorStyle::FOutfitEditorStyle()
```

[Разбор связанной реализации](symbols-0119.md#sym-118898)

<a id="sym-118905"></a>

## UE::Chaos::OutfitAsset::Private::GetSimViewMaterial

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 33 · function

```
UMaterialInterface * UE::Chaos::OutfitAsset::Private::GetSimViewMaterial()
```

AST · строки 33–39

```
35 Объявляет — static UMaterialInterface* const SimViewMaterial = Cast<UMaterial>(StaticLoadObject( UMaterial::StaticClass(), nullptr, TEXT("/Engine/EditorMaterials/Dataflow/DataflowTwoSidedVertexMaterial")));
38 Возвращает SimViewMaterial
```

<a id="sym-118906"></a>

## UE::Chaos::OutfitAsset::Private::MakeOutfitAsset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 41 · function

```
UChaosClothAssetBase * UE::Chaos::OutfitAsset::Private::MakeOutfitAsset(const UChaosOutfit * Outfit)
```

AST · строки 41–46

```
43 Объявляет — UChaosOutfitAsset* const Asset = NewObject<UChaosOutfitAsset>(GetTransientPackage(), NAME_None, TransientFlags);
44 Вызывает Asset->Build(Outfit)
45 Возвращает Asset
```

<a id="sym-118907"></a>

## UE::Chaos::OutfitAsset::Private::FilterOutfitToSize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 48 · function

```
UChaosOutfit * UE::Chaos::OutfitAsset::Private::FilterOutfitToSize(const UChaosOutfit * Outfit,const FString & SizeName)
```

AST · строки 48–53

```
50 Объявляет — UChaosOutfit* const Filtered = NewObject<UChaosOutfit>(GetTransientPackage(), NAME_None, TransientFlags);
51 Вызывает Filtered->Append(*Outfit, SizeName)
52 Возвращает Filtered
```

<a id="sym-118908"></a>

## UE::Chaos::OutfitAsset::Private::RenderAsClothComponent

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 55 · function

```
void UE::Chaos::OutfitAsset::Private::RenderAsClothComponent(UChaosClothAssetBase * Asset,FName ComponentName,UE::Dataflow::FRenderableComponents & OutComponents)
```

AST · строки 55–64

```
57 Если (Asset && Asset->GetResourceForRendering())
59   Если (UChaosClothComponent* const Component = OutComponents.AddNewComponent<UChaosClothComponent>(ComponentName))
61     Вызывает Component->SetAsset(Asset)
```

<a id="sym-118909"></a>

## UE::Chaos::OutfitAsset::Private::BuildSimModelDynamicMesh

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 70 · function

```
UE::Geometry::FDynamicMesh3 UE::Chaos::OutfitAsset::Private::BuildSimModelDynamicMesh(const UChaosClothAssetBase & Asset)
```

AST · строки 70–124

```
72 Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh;
73 Вызывает DynamicMesh.EnableAttributes()
74 Объявляет — UE::Geometry::FDynamicMeshNormalOverlay* const NormalOverlay = DynamicMesh.Attributes()->PrimaryNormals();
76 Объявляет — constexpr int32 LodIndex = 0;
77 Объявляет — const int32 NumModels = Asset.GetNumClothSimulationModels();
78 Цикл — for (int32 ModelIndex = 0; ModelIndex < NumModels; ++ModelIndex)
80   Объявляет — const TSharedPtr<const FChaosClothSimulationModel> Model = Asset.GetClothSimulationModel(ModelIndex);
81   Если (Model.IsValid() && Model->IsValidLodIndex(LodIndex))
83     Объявляет — const TConstArrayView<FVector3f> Positions = Model->GetPositions(LodIndex);
84     Объявляет — const TConstArrayView<FVector3f> Normals = Model->GetNormals(LodIndex);
85     Объявляет — const TConstArrayView<uint32> Indices = Model->GetIndices(LodIndex);
86     Вызывает check(Normals.Num() == Positions.Num())
87     Вызывает check(Indices.Num() % 3 == 0)
89     Если (!Positions.IsEmpty() && !Indices.IsEmpty())
91       Объявляет — const int32 VertexOffset = DynamicMesh.MaxVertexID();
92       Объявляет — const int32 NormalOffset = NormalOverlay->MaxElementID();
94       Цикл — for (int32 VertexIndex = 0; VertexIndex < Positions.Num(); ++VertexIndex)
96         Вызывает DynamicMesh.AppendVertex(FVector3d(Positions[VertexIndex]))
98       Цикл — for (int32 NormalIndex = 0; NormalIndex < Normals.Num(); ++NormalIndex)
100         Вызывает NormalOverlay->AppendElement(Normals[NormalIndex])
102       Цикл — for (int32 TriangleIndex = 0; TriangleIndex + 2 < Indices.Num(); TriangleIndex += 3)
104         Вызывает checkSlow(Indices[TriangleIndex] < (uint32)Positions.Num())
105         Вызывает checkSlow(Indices[TriangleIndex + 1] < (uint32)Positions.Num())
106         Вызывает checkSlow(Indices[TriangleIndex + 2] < (uint32)Positions.Num())
107         Объявляет — const int32 Vertex0 = VertexOffset + (int32)Indices[TriangleIndex];
108         Объявляет — const int32 Vertex1 = VertexOffset + (int32)Indices[TriangleIndex + 1];
109         Объявляет — const int32 Vertex2 = VertexOffset + (int32)Indices[TriangleIndex + 2];
110         Объявляет — const int32 TriangleID = DynamicMesh.AppendTriangle(Vertex0, Vertex1, Vertex2);
111         Если (TriangleID >= 0)
113           Объявляет — const UE::Geometry::FIndex3i NormalTriangle( NormalOffset + (int32)Indices[TriangleIndex], NormalOffset + (int32)Indices[TriangleIndex + 1], NormalOffset + (int32)Indices[TriangleIndex + 2]);
117           Вызывает NormalOverlay->SetTriangle(TriangleID, NormalTriangle)
123 Возвращает DynamicMesh
```

<a id="sym-118910"></a>

## UE::Chaos::OutfitAsset::Private::RenderAsDynamicMeshComponent

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 126 · function

```
void UE::Chaos::OutfitAsset::Private::RenderAsDynamicMeshComponent(UE::Geometry::FDynamicMesh3 && DynamicMesh,FName ComponentName,UMaterialInterface * Material,UE::Dataflow::FRenderableComponents & OutComponents)
```

AST · строки 126–152

```
132 Если (DynamicMesh.VertexCount())
136   Объявляет — const UE::Geometry::FAxisAlignedBox3d MeshAABB = DynamicMesh.GetBounds(false);
137   Объявляет — const FVector3d Centroid = MeshAABB.Center();
138   Перебор — for (const int32 VertexID : DynamicMesh.VertexIndicesItr())
140     Вызывает DynamicMesh.SetVertex(VertexID, DynamicMesh.GetVertex(VertexID) - Centroid)
142   Если (UDynamicMeshComponent* const Component = OutComponents.AddNewComponent<UDynamicMeshComponent>(ComponentName))
144     Вызывает Component->SetRelativeLocation(FVector(Centroid))
145     Вызывает Component->SetCastShadow(false)
146     Вызывает Component->SetMesh(MoveTemp(DynamicMesh))
147     Вызывает Component->UpdateBounds()
148     Вызывает Component->SetOverrideRenderMaterial(Material)
150   Завершает вызов без значения
```

<a id="sym-118911"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 162 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UChaosOutfitAsset>,OutfitAsset)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-118912"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 163 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-118913"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 164 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-118914"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::CanRender

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 166 · function

```
bool UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 166–169

```
168 Возвращает GetOutfitAsset(Instance, nullptr) != nullptr
```

<a id="sym-118915"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::GetPrimitiveComponents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 171 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetSurfaceRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 171–216

```
175 Если (const TObjectPtr<UChaosOutfitAsset> OutfitAsset = GetOutfitAsset(Instance, nullptr))
177   Объявляет — const FName ComponentName = Instance.GetComponentName(TEXT("Outfit_Surface"));
178   Объявляет — FSkeletalMeshRenderData* const SourceRenderData = OutfitAsset->GetResourceForRendering();
179   Объявляет — const bool bHasRenderData = SourceRenderData && SourceRenderData->LODRenderData.Num() > 0 && SourceRenderData->LODRenderData[0].GetTotalFaces() > 0;
182   Если (bHasRenderData)
184     Объявляет — static const FName CacheName(TEXT("OutfitAssetPreviewCopy"));
185     Объявляет — TObjectPtr<UChaosClothAssetBase> PreviewAsset;
186     Если (Instance.HasUptoDateCachedValue(CacheName))
188       Записывает в PreviewAsset значение Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName)
190     Иначе
192       Объявляет — const UChaosClothAssetBase* const AssetBase = OutfitAsset.Get();
193       Если (UChaosClothAssetBase* const PreviewCopy = AssetBase->CreatePreviewAssetCopy( GetTransientPackage(), Private::TransientFlags))
196         Записывает в PreviewAsset значение PreviewCopy
197         Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(PreviewAsset), CacheName)
199       Иначе
201         Записывает в PreviewAsset значение OutfitAsset.Get()
204     Вызывает Private::RenderAsClothComponent(PreviewAsset, ComponentName, OutComponents)
206   Иначе
208     Объявляет — UE::Geometry::FDynamicMesh3 SimModelDynamicMesh = Private::BuildSimModelDynamicMesh(*OutfitAsset);
209     Вызывает Private::RenderAsDynamicMeshComponent( MoveTemp(SimModelDynamicMesh), ComponentName, UE::Chaos::ClothAsset::FClothEngineTools::GetSimPreviewMaterial(), OutComponents)
```

<a id="sym-118916"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 222 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UChaosOutfitAsset>,OutfitAsset)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-118917"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 223 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(SimSurface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-118918"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::IsViewModeSupported

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 225 · function

```
bool UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::IsViewModeSupported(const UE::Dataflow::IDataflowConstructionViewMode & InViewMode) const
```

AST · строки 225–228

```
227 Возвращает InViewMode.GetName() == Private::Cloth3DSimViewName
```

<a id="sym-118919"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::CanRender

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 230 · function

```
bool UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 230–234

```
232 Объявляет — const UChaosClothAssetBase* const AssetBase = GetOutfitAsset(Instance, nullptr);
233 Возвращает AssetBase && AssetBase->HasValidClothSimulationModels()
```

<a id="sym-118920"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::GetPrimitiveComponents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 236 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetSimSurfaceRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 236–249

```
240 Если (const TObjectPtr<UChaosOutfitAsset> OutfitAsset = GetOutfitAsset(Instance, nullptr))
242   Объявляет — UE::Geometry::FDynamicMesh3 SimModelDynamicMesh = Private::BuildSimModelDynamicMesh(*OutfitAsset);
243   Вызывает Private::RenderAsDynamicMeshComponent( MoveTemp(SimModelDynamicMesh), Instance.GetComponentName(TEXT("OutfitAsset_Sim3D")), Private::GetSimViewMaterial(), OutComponents)
```

<a id="sym-118921"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 255 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UChaosOutfitAsset>,OutfitAsset)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-118922"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 256 · prototype

```
UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(RenderSurface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-118923"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::IsViewModeSupported

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 258 · function

```
bool UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::IsViewModeSupported(const UE::Dataflow::IDataflowConstructionViewMode & InViewMode) const
```

AST · строки 258–261

```
260 Возвращает InViewMode.GetName() == Private::ClothRenderViewName
```

<a id="sym-118924"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::CanRender

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 263 · function

```
bool UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 263–267

```
265 Объявляет — const TObjectPtr<UChaosOutfitAsset> OutfitAsset = GetOutfitAsset(Instance, nullptr);
266 Возвращает OutfitAsset && OutfitAsset->GetResourceForRendering()
```

<a id="sym-118925"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::GetPrimitiveComponents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 269 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetRenderSurfaceRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 269–277

```
273 Если (const TObjectPtr<UChaosOutfitAsset> OutfitAsset = GetOutfitAsset(Instance, nullptr))
275   Вызывает Private::RenderAsClothComponent(OutfitAsset.Get(), Instance.GetComponentName(TEXT("Outfit_Render")), OutComponents)
```

<a id="sym-118926"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 291 · prototype

```
UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UChaosOutfit>,Outfit)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-118927"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 292 · prototype

```
UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(Surface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-118928"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 293 · prototype

```
UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_VIEW_MODE(UE::Dataflow::FDataflowConstruction3DViewMode)
```

[Одноимённые определения макроса](macros.md#macro-1915)

<a id="sym-118929"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::CanRender

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 295 · function

```
bool UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 295–299

```
297 Объявляет — const TObjectPtr<UChaosOutfit> Outfit = GetOutfit(Instance, nullptr);
298 Возвращает Outfit && Outfit->GetPieces().Num() > 0
```

<a id="sym-118930"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::GetPrimitiveComponents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 301 · function

```
void UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 301–374

```
305 Объявляет — const TObjectPtr<UChaosOutfit> Outfit = GetOutfit(Instance, nullptr);
306 Если (!Outfit)
308   Завершает вызов без значения
311 Объявляет — const FCollectionOutfitConstFacade OutfitFacade(Outfit->GetOutfitCollection());
312 Объявляет — const int32 NumSizes = OutfitFacade.IsValid() ? OutfitFacade.GetNumBodySizes() : 0;
314 Объявляет — UMaterialInterface* const SimFallbackMaterial = UE::Chaos::ClothAsset::FClothEngineTools::GetSimPreviewMaterial();
316 Объявляет — auto GetOrCacheAsset = [&Instance](const UChaosOutfit* SourceOutfit, FName CacheName) -> UChaosClothAssetBase* { if (Instance.HasUptoDateCachedValue(CacheName)) { return Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName).Get(); } const TObjectPtr<UChaosClothAssetBase> Asset = Private::MakeOutfitAsset(SourceOutfit); Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(Asset), CacheName); return Asset.Get(); };
327 Объявляет — auto RenderOneSize = [&OutComponents, SimFallbackMaterial](UChaosClothAssetBase* Asset, FName ComponentName) { if (Asset) { FSkeletalMeshRenderData* const RenderData = Asset->GetResourceForRendering(); if (RenderData && RenderData->LODRenderData.Num() > 0 && RenderData->LODRenderData[0].GetTotalFaces() > 0) { Private::RenderAsClothComponent(Asset, ComponentName, OutComponents); } else { UE::Geometry::FDynamicMesh3 SimModelDynamicMesh = Private::BuildSimModelDynamicMesh(*Asset); Private::RenderAsDynamicMeshComponent(MoveTemp(SimModelDynamicMesh), ComponentName, SimFallbackMaterial, OutComponents); } } };
346 Если (NumSizes == 0)
348   Объявляет — static const FName CacheName(TEXT("OutfitSurfaceAsset"));
349   Объявляет — UChaosClothAssetBase* const Asset = GetOrCacheAsset(Outfit, CacheName);
350   Вызывает RenderOneSize(Asset, Instance.GetComponentName(TEXT("Outfit_Surface")))
352 Иначе
354   Цикл — for (int32 SizeIndex = 0; SizeIndex < NumSizes; ++SizeIndex)
356     Объявляет — const FString& SizeName = OutfitFacade.GetBodySizeName(SizeIndex);
357     Объявляет — const FName CacheName(*FString::Printf(TEXT("OutfitSurfaceAsset_%d"), SizeIndex));
359     Объявляет — UChaosClothAssetBase* Asset;
360     Если (Instance.HasUptoDateCachedValue(CacheName))
362       Записывает в Asset значение Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName).Get()
364     Иначе
366       Объявляет — UChaosOutfit* const FilteredOutfit = Private::FilterOutfitToSize(Outfit, SizeName);
367       Объявляет — const TObjectPtr<UChaosClothAssetBase> BuiltAsset = Private::MakeOutfitAsset(FilteredOutfit);
368       Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(BuiltAsset), CacheName)
369       Записывает в Asset значение BuiltAsset.Get()
371     Вызывает RenderOneSize(Asset, Instance.GetComponentName(*FString::Printf(TEXT("Outfit_Surface_%s"), *SizeName)))
```

<a id="sym-118931"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::GetPrimitiveComponents::__anonfe4ec5e40102

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 317 · function

```
UChaosClothAssetBase * UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::GetPrimitiveComponents::__anonfe4ec5e40102(const UChaosOutfit* SourceOutfit, FName CacheName)
```

Лямбда AST · строки 317–325

```
316 Захват лямбды — [&Instance]
318 Если (Instance.HasUptoDateCachedValue(CacheName))
320   Возвращает Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName).Get()
322 Объявляет — const TObjectPtr<UChaosClothAssetBase> Asset = Private::MakeOutfitAsset(SourceOutfit);
323 Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(Asset), CacheName)
324 Возвращает Asset.Get()
```

<a id="sym-118932"></a>

## UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::GetPrimitiveComponents::__anonfe4ec5e40202

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 328 · function

```
UE::Chaos::OutfitAsset::FOutfitSurfaceRenderableType::GetPrimitiveComponents::__anonfe4ec5e40202(UChaosClothAssetBase* Asset, FName ComponentName)
```

Лямбда AST · строки 328–344

```
327 Захват лямбды — [&OutComponents, SimFallbackMaterial]
329 Если (Asset)
331   Объявляет — FSkeletalMeshRenderData* const RenderData = Asset->GetResourceForRendering();
332   Если (RenderData && RenderData->LODRenderData.Num() > 0 && RenderData->LODRenderData[0].GetTotalFaces() > 0)
336     Вызывает Private::RenderAsClothComponent(Asset, ComponentName, OutComponents)
338   Иначе
340     Объявляет — UE::Geometry::FDynamicMesh3 SimModelDynamicMesh = Private::BuildSimModelDynamicMesh(*Asset);
341     Вызывает Private::RenderAsDynamicMeshComponent(MoveTemp(SimModelDynamicMesh), ComponentName, SimFallbackMaterial, OutComponents)
```

<a id="sym-118933"></a>

## UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 383 · prototype

```
UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UChaosOutfit>,Outfit)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-118934"></a>

## UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 384 · prototype

```
UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(SimSurface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-118935"></a>

## UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::IsViewModeSupported

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 386 · function

```
bool UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::IsViewModeSupported(const UE::Dataflow::IDataflowConstructionViewMode & InViewMode) const
```

AST · строки 386–389

```
388 Возвращает InViewMode.GetName() == Private::Cloth3DSimViewName
```

<a id="sym-118936"></a>

## UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::CanRender

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 391 · function

```
bool UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 391–395

```
393 Объявляет — const TObjectPtr<UChaosOutfit> Outfit = GetOutfit(Instance, nullptr);
394 Возвращает Outfit && Outfit->GetPieces().Num() > 0
```

<a id="sym-118937"></a>

## UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::GetPrimitiveComponents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 397 · function

```
void UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 397–460

```
401 Объявляет — const TObjectPtr<UChaosOutfit> Outfit = GetOutfit(Instance, nullptr);
402 Если (!Outfit)
404   Завершает вызов без значения
407 Объявляет — const FCollectionOutfitConstFacade OutfitFacade(Outfit->GetOutfitCollection());
408 Объявляет — const int32 NumSizes = OutfitFacade.IsValid() ? OutfitFacade.GetNumBodySizes() : 0;
410 Объявляет — UMaterialInterface* const SimMaterial = Private::GetSimViewMaterial();
412 Объявляет — auto RenderCachedAsset = [&OutComponents, SimMaterial](UChaosClothAssetBase* Asset, FName ComponentName) { if (Asset) { UE::Geometry::FDynamicMesh3 SimModelDynamicMesh = Private::BuildSimModelDynamicMesh(*Asset); Private::RenderAsDynamicMeshComponent(MoveTemp(SimModelDynamicMesh), ComponentName, SimMaterial, OutComponents); } };
421 Если (NumSizes == 0)
423   Объявляет — static const FName CacheName(TEXT("OutfitSimAsset"));
425   Объявляет — UChaosClothAssetBase* Asset;
426   Если (Instance.HasUptoDateCachedValue(CacheName))
428     Записывает в Asset значение Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName).Get()
430   Иначе
432     Объявляет — const TObjectPtr<UChaosClothAssetBase> BuiltAsset = Private::MakeOutfitAsset(Outfit);
433     Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(BuiltAsset), CacheName)
434     Записывает в Asset значение BuiltAsset.Get()
436   Вызывает RenderCachedAsset(Asset, Instance.GetComponentName(TEXT("Outfit_Sim3D")))
438 Иначе
440   Цикл — for (int32 SizeIndex = 0; SizeIndex < NumSizes; ++SizeIndex)
442     Объявляет — const FString& SizeName = OutfitFacade.GetBodySizeName(SizeIndex);
443     Объявляет — const FName CacheName(*FString::Printf(TEXT("OutfitSimAsset_%d"), SizeIndex));
445     Объявляет — UChaosClothAssetBase* Asset;
446     Если (Instance.HasUptoDateCachedValue(CacheName))
448       Записывает в Asset значение Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName).Get()
450     Иначе
452       Объявляет — UChaosOutfit* const FilteredOutfit = Private::FilterOutfitToSize(Outfit, SizeName);
453       Объявляет — const TObjectPtr<UChaosClothAssetBase> BuiltAsset = Private::MakeOutfitAsset(FilteredOutfit);
454       Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(BuiltAsset), CacheName)
455       Записывает в Asset значение BuiltAsset.Get()
457     Вызывает RenderCachedAsset(Asset, Instance.GetComponentName(*FString::Printf(TEXT("Outfit_Sim3D_%s"), *SizeName)))
```

<a id="sym-118938"></a>

## UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::GetPrimitiveComponents::__anonfe4ec5e40302

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 413 · function

```
UE::Chaos::OutfitAsset::FOutfitSimSurfaceRenderableType::GetPrimitiveComponents::__anonfe4ec5e40302(UChaosClothAssetBase* Asset, FName ComponentName)
```

Лямбда AST · строки 413–419

```
412 Захват лямбды — [&OutComponents, SimMaterial]
414 Если (Asset)
416   Объявляет — UE::Geometry::FDynamicMesh3 SimModelDynamicMesh = Private::BuildSimModelDynamicMesh(*Asset);
417   Вызывает Private::RenderAsDynamicMeshComponent(MoveTemp(SimModelDynamicMesh), ComponentName, SimMaterial, OutComponents)
```

<a id="sym-118939"></a>

## UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 466 · prototype

```
UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_PRIMARY_TYPE(TObjectPtr<UChaosOutfit>,Outfit)
```

[Одноимённые определения макроса](macros.md#macro-1912)

<a id="sym-118940"></a>

## UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 467 · prototype

```
UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::UE_DATAFLOW_IRENDERABLE_RENDER_GROUP(RenderSurface)
```

[Одноимённые определения макроса](macros.md#macro-1913)

<a id="sym-118941"></a>

## UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::IsViewModeSupported

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 469 · function

```
bool UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::IsViewModeSupported(const UE::Dataflow::IDataflowConstructionViewMode & InViewMode) const
```

AST · строки 469–472

```
471 Возвращает InViewMode.GetName() == Private::ClothRenderViewName
```

<a id="sym-118942"></a>

## UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::CanRender

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 474 · function

```
bool UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::CanRender(const UE::Dataflow::FRenderableTypeInstance & Instance) const
```

AST · строки 474–478

```
476 Объявляет — const TObjectPtr<UChaosOutfit> Outfit = GetOutfit(Instance, nullptr);
477 Возвращает Outfit && Outfit->GetPieces().Num() > 0
```

<a id="sym-118943"></a>

## UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::GetPrimitiveComponents

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 480 · function

```
void UE::Chaos::OutfitAsset::FOutfitRenderSurfaceRenderableType::GetPrimitiveComponents(const UE::Dataflow::FRenderableTypeInstance & Instance,UE::Dataflow::FRenderableComponents & OutComponents) const
```

AST · строки 480–533

```
484 Объявляет — const TObjectPtr<UChaosOutfit> Outfit = GetOutfit(Instance, nullptr);
485 Если (!Outfit)
487   Завершает вызов без значения
490 Объявляет — const FCollectionOutfitConstFacade OutfitFacade(Outfit->GetOutfitCollection());
491 Объявляет — const int32 NumSizes = OutfitFacade.IsValid() ? OutfitFacade.GetNumBodySizes() : 0;
493 Если (NumSizes == 0)
495   Объявляет — static const FName CacheName(TEXT("OutfitRenderAsset"));
497   Объявляет — TObjectPtr<UChaosClothAssetBase> RenderAsset;
498   Если (Instance.HasUptoDateCachedValue(CacheName))
500     Записывает в RenderAsset значение Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName)
502   Иначе
504     Записывает в RenderAsset значение Private::MakeOutfitAsset(Outfit)
505     Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(RenderAsset), CacheName)
507   Вызывает Private::RenderAsClothComponent(RenderAsset, Instance.GetComponentName(TEXT("Outfit_Render")), OutComponents)
509 Иначе
511   Цикл — for (int32 SizeIndex = 0; SizeIndex < NumSizes; ++SizeIndex)
513     Объявляет — const FString& SizeName = OutfitFacade.GetBodySizeName(SizeIndex);
514     Объявляет — const FName CacheName(*FString::Printf(TEXT("OutfitRenderAsset_%d"), SizeIndex));
516     Объявляет — TObjectPtr<UChaosClothAssetBase> RenderAsset;
517     Если (Instance.HasUptoDateCachedValue(CacheName))
519       Записывает в RenderAsset значение Instance.GetCachedValue<TObjectPtr<UChaosClothAssetBase>>(CacheName)
521     Иначе
523       Объявляет — UChaosOutfit* const FilteredOutfit = Private::FilterOutfitToSize(Outfit, SizeName);
524       Записывает в RenderAsset значение Private::MakeOutfitAsset(FilteredOutfit)
525       Вызывает Instance.CacheValue(TObjectPtr<UChaosClothAssetBase>(RenderAsset), CacheName)
527     Вызывает Private::RenderAsClothComponent( RenderAsset, Instance.GetComponentName(*FString::Printf(TEXT("Outfit_Render_%s"), *SizeName)), OutComponents)
```

<a id="sym-118944"></a>

## UE::Chaos::OutfitAsset::RegisterOutfitRenderableTypes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.cpp, строка 536 · function

```
void UE::Chaos::OutfitAsset::RegisterOutfitRenderableTypes()
```

AST · строки 536–544

```
538 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FOutfitAssetSurfaceRenderableType)
539 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FOutfitAssetSimSurfaceRenderableType)
540 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FOutfitAssetRenderSurfaceRenderableType)
541 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FOutfitSurfaceRenderableType)
542 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FOutfitSimSurfaceRenderableType)
543 Вызывает UE_DATAFLOW_REGISTER_RENDERABLE_TYPE(FOutfitRenderSurfaceRenderableType)
```

<a id="sym-118945"></a>

## UE::Chaos::OutfitAsset::RegisterOutfitRenderableTypes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEditor/Private/ChaosOutfitAsset/OutfitRenderableTypes.h, строка 7 · prototype

```
void UE::Chaos::OutfitAsset::RegisterOutfitRenderableTypes()
```

[Разбор связанной реализации](symbols-0119.md#sym-118944)

<a id="sym-118946"></a>

## DEFINE_LOG_CATEGORY

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/ChaosOutfitAssetEngineModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogChaosOutfitAsset)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-118947"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEngineModule::StartupModule

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/ChaosOutfitAssetEngineModule.cpp, строка 16 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEngineModule::StartupModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-118948"></a>

## UE::Chaos::OutfitAsset::FOutfitAssetEngineModule::ShutdownModule

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/ChaosOutfitAssetEngineModule.cpp, строка 20 · function

```
void UE::Chaos::OutfitAsset::FOutfitAssetEngineModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-118949"></a>

## IMPLEMENT_MODULE

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/ChaosOutfitAssetEngineModule.cpp, строка 26 · prototype

```
IMPLEMENT_MODULE(UE::Chaos::OutfitAsset::FOutfitAssetEngineModule,ChaosOutfitAssetEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-118950"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::TConstPreservingPointer

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 28 · function

```
UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::TConstPreservingPointer(T * const InPtr=nullptr)
```

AST · строки 28–28

```
28 Инициализирует — : Ptr(InPtr)
28 Пустое тело функции.
```

<a id="sym-118951"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::TConstPreservingPointer

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 29 · prototype

```
UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::TConstPreservingPointer(const TConstPreservingPointer &)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-118952"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 30 · prototype

```
TConstPreservingPointer & UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator =(const TConstPreservingPointer &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-118953"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator =

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 31 · function

```
TConstPreservingPointer & UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator =(T * const InPtr)
```

Границы Ctags · строки 31–35

```
33 Записывает в Ptr значение InPtr
34 Возвращает *this
```

<a id="sym-118954"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::IsValid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 36 · function

```
bool UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 36–39

```
38 Возвращает Ptr != nullptr
```

<a id="sym-118955"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator bool

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 40 · function

```
UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает IsValid()
```

<a id="sym-118956"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator ->

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 44 · function

```
const T * UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator ->() const
```

AST · строки 44–47

```
46 Возвращает Ptr
```

<a id="sym-118957"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator *

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 48 · function

```
const T & UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator *() const
```

Границы Ctags · строки 48–51

```
50 Возвращает *Ptr
```

<a id="sym-118958"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator ->

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 52 · function

```
T * UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator ->()
```

AST · строки 52–55

```
54 Возвращает Ptr
```

<a id="sym-118959"></a>

## UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator *

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 56 · function

```
T & UE::Chaos::OutfitAsset::Private::TConstPreservingPointer::operator *()
```

Границы Ctags · строки 56–60

```
58 Вызывает check(IsValid())
59 Возвращает *Ptr
```

<a id="sym-118960"></a>

## UE::Chaos::OutfitAsset::Private::FOutfitCollection::FOutfitCollection

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 108 · function

```
UE::Chaos::OutfitAsset::Private::FOutfitCollection::FOutfitCollection(FManagedArrayCollection & InManagedArrayCollection)
```

AST · строки 108–127

```
109 Инициализирует — : ManagedArrayCollection(InManagedArrayCollection)
111 Объявляет — using namespace OutfitCollection;
112 Записывает в Outfits.Guid значение ManagedArrayCollection.FindAttribute<FGuid>(Attribute::Outfits::Guid, Group::Outfits)
113 Записывает в Outfits.BodySize значение ManagedArrayCollection.FindAttribute<int32>(Attribute::Outfits::BodySize, Group::Outfits)
114 Записывает в Outfits.Name значение ManagedArrayCollection.FindAttribute<FString>(Attribute::Outfits::Name, Group::Outfits)
115 Записывает в Outfits.PiecesStart значение ManagedArrayCollection.FindAttribute<int32>(Attribute::Outfits::PiecesStart, Group::Outfits)
116 Записывает в Outfits.PiecesCount значение ManagedArrayCollection.FindAttribute<int32>(Attribute::Outfits::PiecesCount, Group::Outfits)
117 Записывает в Pieces.Guid значение ManagedArrayCollection.FindAttribute<FGuid>(Attribute::Pieces::Guid, Group::Pieces)
118 Записывает в Pieces.Name значение ManagedArrayCollection.FindAttribute<FString>(Attribute::Pieces::Name, Group::Pieces)
119 Записывает в BodySizes.Name значение ManagedArrayCollection.FindAttribute<FString>(Attribute::BodySizes::Name, Group::BodySizes)
120 Записывает в BodySizes.BodyPartsStart значение ManagedArrayCollection.FindAttribute<int32>(Attribute::BodySizes::BodyPartsStart, Group::BodySizes)
121 Записывает в BodySizes.BodyPartsCount значение ManagedArrayCollection.FindAttribute<int32>(Attribute::BodySizes::BodyPartsCount, Group::BodySizes)
122 Записывает в BodyParts.SkeletalMeshPath значение ManagedArrayCollection.FindAttribute<FSoftObjectPath>(Attribute::BodyParts::SkeletalMeshPath, Group::BodyParts)
123 Записывает в BodyParts.RBFInterpolationSampleIndices значение ManagedArrayCollection.FindAttribute<TArray<int32>>(Attribute::BodyParts::RBFInterpolationSampleIndices, Group::BodyParts)
124 Записывает в BodyParts.RBFInterpolationSampleRestPositions значение ManagedArrayCollection.FindAttribute<TArray<FVector3f>>(Attribute::BodyParts::RBFInterpolationSampleRestPositions, Group::BodyParts)
125 Записывает в BodyParts.RBFInterpolationWeights значение ManagedArrayCollection.FindAttribute<TArray<float>>(Attribute::BodyParts::RBFInterpolationWeights, Group::BodyParts)
126 Записывает в Measurements.Name значение ManagedArrayCollection.FindAttribute<FString>(Attribute::Measurements::Name, Group::Measurements)
```

<a id="sym-118961"></a>

## UE::Chaos::OutfitAsset::Private::FOutfitCollection::IsValid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 129 · function

```
bool UE::Chaos::OutfitAsset::Private::FOutfitCollection::IsValid() const
```

AST · строки 129–148

```
131 Объявляет — using namespace OutfitCollection;
132 Возвращает Outfits.Guid && Outfits.BodySize && Outfits.Name && Outfits.PiecesStart && Outfits.PiecesCount && Pieces.Guid && Pieces.Name && BodySizes.Name && BodySizes.BodyPartsStart && BodySizes.BodyPartsCount && BodyParts.SkeletalMeshPath && BodyParts.RBFInterpolationSampleIndices && BodyParts.RBFInterpolationSampleRestPositions && BodyParts.RBFInterpolationWeights && Measurements.Name
```

<a id="sym-118962"></a>

## UE::Chaos::OutfitAsset::Private::FOutfitCollection::DefineSchema

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 150 · function

```
void UE::Chaos::OutfitAsset::Private::FOutfitCollection::DefineSchema()
```

AST · строки 150–171

```
152 Если (!IsValid())
154   Объявляет — using namespace OutfitCollection;
155   Записывает в Outfits.Guid значение &ManagedArrayCollection.AddAttribute<FGuid>(Attribute::Outfits::Guid, Group::Outfits)
156   Записывает в Outfits.BodySize значение &ManagedArrayCollection.AddAttribute<int32>(Attribute::Outfits::BodySize, Group::Outfits, Group::BodySizes)
157   Записывает в Outfits.Name значение &ManagedArrayCollection.AddAttribute<FString>(Attribute::Outfits::Name, Group::Outfits)
158   Записывает в Outfits.PiecesStart значение &ManagedArrayCollection.AddAttribute<int32>(Attribute::Outfits::PiecesStart, Group::Outfits, Group::Pieces)
159   Записывает в Outfits.PiecesCount значение &ManagedArrayCollection.AddAttribute<int32>(Attribute::Outfits::PiecesCount, Group::Outfits)
160   Записывает в Pieces.Guid значение &ManagedArrayCollection.AddAttribute<FGuid>(Attribute::Pieces::Guid, Group::Pieces)
161   Записывает в Pieces.Name значение &ManagedArrayCollection.AddAttribute<FString>(Attribute::Pieces::Name, Group::Pieces)
162   Записывает в BodySizes.Name значение &ManagedArrayCollection.AddAttribute<FString>(Attribute::BodySizes::Name, Group::BodySizes)
163   Записывает в BodySizes.BodyPartsStart значение &ManagedArrayCollection.AddAttribute<int32>(Attribute::BodySizes::BodyPartsStart, Group::BodySizes, Group::BodyParts)
164   Записывает в BodySizes.BodyPartsCount значение &ManagedArrayCollection.AddAttribute<int32>(Attribute::BodySizes::BodyPartsCount, Group::BodySizes)
165   Записывает в BodyParts.SkeletalMeshPath значение &ManagedArrayCollection.AddAttribute<FSoftObjectPath>(Attribute::BodyParts::SkeletalMeshPath, Group::BodyParts)
166   Записывает в BodyParts.RBFInterpolationSampleIndices значение &ManagedArrayCollection.AddAttribute<TArray<int32>>(Attribute::BodyParts::RBFInterpolationSampleIndices, Group::BodyParts)
167   Записывает в BodyParts.RBFInterpolationSampleRestPositions значение &ManagedArrayCollection.AddAttribute<TArray<FVector3f>>(Attribute::BodyParts::RBFInterpolationSampleRestPositions, Group::BodyParts)
168   Записывает в BodyParts.RBFInterpolationWeights значение &ManagedArrayCollection.AddAttribute<TArray<float>>(Attribute::BodyParts::RBFInterpolationWeights, Group::BodyParts)
169   Записывает в Measurements.Name значение &ManagedArrayCollection.AddAttribute<FString>(Attribute::Measurements::Name, Group::Measurements)
```

<a id="sym-118963"></a>

## UE::Chaos::OutfitAsset::Private::FOutfitCollection::Reset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 173 · function

```
void UE::Chaos::OutfitAsset::Private::FOutfitCollection::Reset()
```

AST · строки 173–181

```
175 Объявляет — using namespace OutfitCollection;
176 Вызывает ManagedArrayCollection.EmptyGroup(Group::Outfits)
177 Вызывает ManagedArrayCollection.EmptyGroup(Group::Pieces)
178 Вызывает ManagedArrayCollection.EmptyGroup(Group::BodySizes)
179 Вызывает ManagedArrayCollection.EmptyGroup(Group::BodyParts)
180 Вызывает ManagedArrayCollection.EmptyGroup(Group::Measurements)
```

<a id="sym-118964"></a>

## UE::Chaos::OutfitAsset::Private::FOutfitCollection::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 183 · function

```
void UE::Chaos::OutfitAsset::Private::FOutfitCollection::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 183–211

```
185 Если (Ar.IsLoading())
187   Объявляет — auto ConvertStringToSoftObjectPath = [](const TManagedArray<FString>& StringArray, TManagedArray<FSoftObjectPath>& SoftObjectPathArray) { check(StringArray.Num() == SoftObjectPathArray.Num()); for (int32 Index = 0; Index < StringArray.Num(); ++Index) { SoftObjectPathArray[Index] = FSoftObjectPath(StringArray[Index]); SoftObjectPathArray[Index].PreSavePath(); // This will fixup the path with redirects. } };
198   Объявляет — using namespace OutfitCollection;
199   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
209   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-118965"></a>

## UE::Chaos::OutfitAsset::Private::FOutfitCollection::PostSerialize::__anon8df45aaa0602

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 188 · function

```
UE::Chaos::OutfitAsset::Private::FOutfitCollection::PostSerialize::__anon8df45aaa0602(const TManagedArray<FString>& StringArray, TManagedArray<FSoftObjectPath>& SoftObjectPathArray)
```

Лямбда AST · строки 188–195

```
187 Захват лямбды — []
189 Вызывает check(StringArray.Num() == SoftObjectPathArray.Num())
190 Цикл — for (int32 Index = 0; Index < StringArray.Num(); ++Index)
192   Записывает в SoftObjectPathArray[Index] значение FSoftObjectPath(StringArray[Index])
193   Вызывает SoftObjectPathArray[Index].PreSavePath()
```

<a id="sym-118966"></a>

## UE::Chaos::OutfitAsset::Private::FBodyMatchParameters::FBodyMatchParameters

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 219 · function

```
UE::Chaos::OutfitAsset::Private::FBodyMatchParameters::FBodyMatchParameters(const TMap<FString,float> & Measurements)
```

AST · строки 219–285

```
221 Записывает в Hip значение Measurements.FindRef(TEXT("Hip"), InvalidMeasurement)
222 Объявляет — float Bust = Measurements.FindRef(TEXT("Bust"), InvalidMeasurement);
223 Если (Bust == InvalidMeasurement)
225   Записывает в Bust значение Measurements.FindRef(TEXT("Chest"), InvalidMeasurement)
227 Объявляет — const float Underbust = Measurements.FindRef(TEXT("Underbust"), InvalidMeasurement);
228 Объявляет — const float Waist = Measurements.FindRef(TEXT("Waist"), InvalidMeasurement);
229 Объявляет — const float NeckToWaist = Measurements.FindRef(TEXT("Neck to Waist"), InvalidMeasurement);
230 Объявляет — const float Rise = Measurements.FindRef(TEXT("Rise"), InvalidMeasurement);
231 Объявляет — const float Inseam = Measurements.FindRef(TEXT("Inseam"), InvalidMeasurement);
233 Если (Hip != InvalidMeasurement && Bust != InvalidMeasurement && Underbust != InvalidMeasurement && Waist != InvalidMeasurement && NeckToWaist != InvalidMeasurement && Rise != InvalidMeasurement && Inseam != InvalidMeasurement && true)
243   Объявляет — constexpr float MaxProtrudingRatio = 0.88f;
244   Записывает в bIsProtruding значение (Underbust / Bust) <= MaxProtrudingRatio
245   Вызывает UE_LOGF(LogChaosOutfitAsset, Verbose, "BodyMatchParameters: Bust = %.3f, Underbust = %.3f, ProtrudingRatio = %.3f, bIsProtruding = %d", Bust, Underbust, Underbust / Bust, (int)bIsProtruding)
250   Объявляет — const float HipBust = Hip / Bust;
251   Объявляет — const float WaistRatio = ((Bust + Hip) / 2.f) / Waist;
253   Если (HipBust > 1.1f)
255     Записывает в BodyShape значение EBodyShape::Triangle
257   Иначе
257     Если (HipBust < 0.9f)
259       Записывает в BodyShape значение EBodyShape::InvertedTriangle
261     Иначе
263       Если (WaistRatio > 1.3f)
265         Записывает в BodyShape значение EBodyShape::Circle
267       Иначе
267         Если (WaistRatio < 0.92f)
269           Записывает в BodyShape значение EBodyShape::Hourglass
271         Иначе
273           Записывает в BodyShape значение EBodyShape::Rectangle
278   Записывает в Width значение FMath::Max(Hip, Waist, Bust) / 2.f
281   Записывает в ProportionTop значение (NeckToWaist + (Rise / 2.f)) / Width
282   Записывает в ProportionBottom значение Inseam / (Hip / 2.f)
283   Записывает в ProportionFull значение (NeckToWaist + (Rise / 2.f) + Inseam) / Width
```

<a id="sym-118967"></a>

## UE::Chaos::OutfitAsset::Private::FBodyMatchParameters::Score

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 287 · function

```
int32 UE::Chaos::OutfitAsset::Private::FBodyMatchParameters::Score(const FBodyMatchParameters & Garment,const FBodyMatchParameters & Body,const EBodyPlacement BodyPlacement=EBodyPlacement::Full)
```

AST · строки 287–385

```
289 Если (Garment.BodyShape == EBodyShape::Invalid || Body.BodyShape == EBodyShape::Invalid)
291   Возвращает 0
293 Объявляет — int32 Score = 0;
296 Если (Garment.bIsProtruding == Body.bIsProtruding)
298   Обновляет Score операцией += с 1000
302 Выбор ветви — switch (Garment.BodyShape)
304   Ветка EBodyShape::Invalid
304     Выходит из ближайшего цикла или switch — break;
305   Ветка EBodyShape::Rectangle
306     Выбор ветви — switch (Body.BodyShape)
308       Ветка EBodyShape::Invalid
308         Выходит из ближайшего цикла или switch — break;
309       Ветка EBodyShape::Rectangle
309         Обновляет Score операцией += с 500
309         Выходит из ближайшего цикла или switch — break;
310       Ветка EBodyShape::Hourglass
310         Обновляет Score операцией += с 400
310         Выходит из ближайшего цикла или switch — break;
311       Ветка EBodyShape::InvertedTriangle
311         Обновляет Score операцией += с 300
311         Выходит из ближайшего цикла или switch — break;
312       Ветка EBodyShape::Triangle
312         Обновляет Score операцией += с 200
312         Выходит из ближайшего цикла или switch — break;
313       Ветка EBodyShape::Circle
313         Обновляет Score операцией += с 100
313         Выходит из ближайшего цикла или switch — break;
315     Выходит из ближайшего цикла или switch — break;
316   Ветка EBodyShape::Circle
317     Выбор ветви — switch (Body.BodyShape)
319       Ветка EBodyShape::Invalid
319         Выходит из ближайшего цикла или switch — break;
320       Ветка EBodyShape::Circle
320         Обновляет Score операцией += с 500
320         Выходит из ближайшего цикла или switch — break;
321       Ветка EBodyShape::Rectangle
321         Обновляет Score операцией += с 400
321         Выходит из ближайшего цикла или switch — break;
322       Ветка EBodyShape::Triangle
322         Обновляет Score операцией += с 300
322         Выходит из ближайшего цикла или switch — break;
323       Ветка EBodyShape::InvertedTriangle
323         Обновляет Score операцией += с 200
323         Выходит из ближайшего цикла или switch — break;
324       Ветка EBodyShape::Hourglass
324         Обновляет Score операцией += с 100
324         Выходит из ближайшего цикла или switch — break;
326     Выходит из ближайшего цикла или switch — break;
327   Ветка EBodyShape::Hourglass
328     Выбор ветви — switch (Body.BodyShape)
330       Ветка EBodyShape::Invalid
330         Выходит из ближайшего цикла или switch — break;
331       Ветка EBodyShape::Hourglass
331         Обновляет Score операцией += с 500
331         Выходит из ближайшего цикла или switch — break;
332       Ветка EBodyShape::Triangle
332         Обновляет Score операцией += с 400
332         Выходит из ближайшего цикла или switch — break;
333       Ветка EBodyShape::Rectangle
333         Обновляет Score операцией += с 300
333         Выходит из ближайшего цикла или switch — break;
334       Ветка EBodyShape::InvertedTriangle
334         Обновляет Score операцией += с 200
334         Выходит из ближайшего цикла или switch — break;
335       Ветка EBodyShape::Circle
335         Обновляет Score операцией += с 100
335         Выходит из ближайшего цикла или switch — break;
337     Выходит из ближайшего цикла или switch — break;
338   Ветка EBodyShape::Triangle
339     Выбор ветви — switch (Body.BodyShape)
341       Ветка EBodyShape::Invalid
341         Выходит из ближайшего цикла или switch — break;
342       Ветка EBodyShape::Triangle
342         Обновляет Score операцией += с 500
342         Выходит из ближайшего цикла или switch — break;
343       Ветка EBodyShape::Hourglass
343         Обновляет Score операцией += с 400
343         Выходит из ближайшего цикла или switch — break;
344       Ветка EBodyShape::Circle
344         Обновляет Score операцией += с 300
344         Выходит из ближайшего цикла или switch — break;
345       Ветка EBodyShape::Rectangle
345         Обновляет Score операцией += с 200
345         Выходит из ближайшего цикла или switch — break;
346       Ветка EBodyShape::InvertedTriangle
346         Обновляет Score операцией += с 100
346         Выходит из ближайшего цикла или switch — break;
348     Выходит из ближайшего цикла или switch — break;
349   Ветка EBodyShape::InvertedTriangle
350     Выбор ветви — switch (Body.BodyShape)
352       Ветка EBodyShape::Invalid
352         Выходит из ближайшего цикла или switch — break;
353       Ветка EBodyShape::InvertedTriangle
353         Обновляет Score операцией += с 500
353         Выходит из ближайшего цикла или switch — break;
354       Ветка EBodyShape::Rectangle
354         Обновляет Score операцией += с 400
354         Выходит из ближайшего цикла или switch — break;
355       Ветка EBodyShape::Circle
355         Обновляет Score операцией += с 300
355         Выходит из ближайшего цикла или switch — break;
356       Ветка EBodyShape::Hourglass
356         Обновляет Score операцией += с 200
356         Выходит из ближайшего цикла или switch — break;
357       Ветка EBodyShape::Triangle
357         Обновляет Score операцией += с 100
357         Выходит из ближайшего цикла или switch — break;
359     Выходит из ближайшего цикла или switch — break;
363 Объявляет — float ProportionDelta;
364 Выбор ветви — switch (BodyPlacement)
366   Ветка default
367   Ветка EBodyPlacement::Full
367     Записывает в ProportionDelta значение FMath::Abs(Garment.ProportionFull - Body.ProportionFull)
367     Выходит из ближайшего цикла или switch — break;
368   Ветка EBodyPlacement::Top
368     Записывает в ProportionDelta значение FMath::Abs(Garment.ProportionTop - Body.ProportionTop)
368     Выходит из ближайшего цикла или switch — break;
369   Ветка EBodyPlacement::Bottom
369     Записывает в ProportionDelta значение FMath::Abs(Garment.ProportionBottom - Body.ProportionBottom)
369     Выходит из ближайшего цикла или switch — break;
371 Если (ProportionDelta <= 0.1f)
373   Обновляет Score операцией += с 50
375 Иначе
375   Если (ProportionDelta <= 0.5f)
377     Обновляет Score операцией += с (int32)(5.f / ProportionDelta)
382 Обновляет Score операцией -= с (int32)(5.f * FMath::Abs(Garment.Hip - Body.Hip))
384 Возвращает Score
```

<a id="sym-118968"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 401 · function

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade(const TSharedRef<const FManagedArrayCollection> & InManagedArrayCollection)
```

AST · строки 401–404

```
402 Инициализирует — : OutfitCollection(MakeUnique<const Private::FOutfitCollection>(const_cast<FManagedArrayCollection&>(InManagedArrayCollection.Get()))) , ManagedArrayCollection(InManagedArrayCollection.ToSharedPtr())
404 Пустое тело функции.
```

<a id="sym-118969"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 406 · function

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FCollectionOutfitConstFacade(const FManagedArrayCollection & InManagedArrayCollection)
```

AST · строки 406–408

```
407 Инициализирует — : OutfitCollection(MakeUnique<const Private::FOutfitCollection>(const_cast<FManagedArrayCollection&>(InManagedArrayCollection)))
408 Пустое тело функции.
```

<a id="sym-118970"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::~FCollectionOutfitConstFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 410 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::~FCollectionOutfitConstFacade()
```

Явное объявление · строки 410–410

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118971"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::IsValid

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 412 · function

```
bool UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::IsValid() const
```

AST · строки 412–415

```
414 Возвращает GetOutfitCollection()->IsValid()
```

<a id="sym-118972"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitGuids

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 417 · function

```
TArray<FGuid> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitGuids() const
```

AST · строки 417–427

```
419 Вызывает check(IsValid())
420 Объявляет — TArray<FGuid> OutfitGuids;
421 Вызывает OutfitGuids.Reserve(GetOutfitCollection()->Outfits.Guid->Num())
422 Перебор — for (const FGuid& Guid : *GetOutfitCollection()->Outfits.Guid)
424   Вызывает OutfitGuids.AddUnique(Guid)
426 Возвращает OutfitGuids
```

<a id="sym-118973"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 429 · function

```
bool UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize(bool bBodyPartMustExist,bool bBodyMeasurementsMustExist,bool bInterpolationDataMustExist) const
```

AST · строки 429–475

```
431 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
433 Цикл — for (int32 BodySize = 0; BodySize < GetNumBodySizes(); ++BodySize)
435   Объявляет — const TConstArrayView<FSoftObjectPath> BodyPartsSkeletalMeshes = GetBodySizeBodyPartsSkeletalMeshPaths(BodySize);
436   Если (!Algo::AnyOf(BodyPartsSkeletalMeshes, [&AssetRegistryModule, bBodyPartMustExist](const FSoftObjectPath& BodyPartsSkeletalMesh) { if (bBodyPartMustExist) { const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(BodyPartsSkeletalMesh); return AssetData.IsValid(); // Body part exists } return BodyPartsSkeletalMesh.IsValid(); // Body part is not empty }))
446     Переходит к следующей итерации — continue;
449   Если (bBodyMeasurementsMustExist)
451     Объявляет — const TMap<FString, float> BodySizeMeasurements = GetBodySizeMeasurements(BodySize);
452     Если (BodySizeMeasurements.IsEmpty() || Algo::AllOf(BodySizeMeasurements, [](const TPair<FString, float>& Measurement) { return Measurement.Value == UChaosOutfitAssetBodyUserData::InvalidMeasurement; }))
457       Переходит к следующей итерации — continue;
461   Если (bInterpolationDataMustExist)
463     Объявляет — const FRBFInterpolationDataWrapper RBFInterpolationDataWrapper = GetBodySizeInterpolationData(BodySize);
464     Если (!RBFInterpolationDataWrapper.SampleIndices.Num() || !RBFInterpolationDataWrapper.SampleRestPositions.Num() || !RBFInterpolationDataWrapper.InterpolationWeights.Num())
468       Переходит к следующей итерации — continue;
472   Возвращает true
474 Возвращает false
```

<a id="sym-118974"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize::__anon8df45aaa0702

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 437 · function

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize::__anon8df45aaa0702(const FSoftObjectPath& BodyPartsSkeletalMesh)
```

Лямбда AST · строки 437–444

```
436 Захват лямбды — [&AssetRegistryModule, bBodyPartMustExist]
438 Если (bBodyPartMustExist)
440   Объявляет — const FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(BodyPartsSkeletalMesh);
441   Возвращает AssetData.IsValid()
443 Возвращает BodyPartsSkeletalMesh.IsValid()
```

<a id="sym-118975"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize::__anon8df45aaa0802

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 453 · function

```
UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::HasValidBodySize::__anon8df45aaa0802(const TPair<FString, float>& Measurement)
```

Лямбда AST · строки 453–455

```
452 Захват лямбды — []
454 Возвращает Measurement.Value == UChaosOutfitAssetBodyUserData::InvalidMeasurement
```

<a id="sym-118976"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshPaths

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 477 · function

```
TArray<FSoftObjectPath> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshPaths() const
```

AST · строки 477–487

```
479 Вызывает check(IsValid())
480 Объявляет — TArray<FSoftObjectPath> BodyParts;
481 Вызывает BodyParts.Reserve(GetOutfitCollection()->BodyParts.SkeletalMeshPath->Num())
482 Перебор — for (const FSoftObjectPath& SkeletalMesh : (*GetOutfitCollection()->BodyParts.SkeletalMeshPath))
484   Вызывает BodyParts.AddUnique(SkeletalMesh)
486 Возвращает BodyParts
```

<a id="sym-118977"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 489 · function

```
TArray<FString> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodyPartsSkeletalMeshes() const
```

AST · строки 489–499

```
491 Объявляет — const TArray<FSoftObjectPath> BodyPartPaths = GetOutfitBodyPartsSkeletalMeshPaths();
492 Объявляет — TArray<FString> BodyParts;
493 Вызывает BodyParts.Reserve(BodyPartPaths.Num())
494 Перебор — for (const FSoftObjectPath& SkeletalMesh : BodyPartPaths)
496   Вызывает BodyParts.Emplace(SkeletalMesh.ToString())
498 Возвращает BodyParts
```

<a id="sym-118978"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodySizes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 501 · function

```
TArray<int32> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitBodySizes(const FGuid & Guid) const
```

AST · строки 501–515

```
503 Вызывает check(IsValid())
504 Объявляет — const int32 NumOutfits = GetOutfitCollection()->Outfits.Guid->Num();
505 Объявляет — TArray<int32> OutfitBodySizes;
506 Вызывает OutfitBodySizes.Reserve(NumOutfits)
507 Цикл — for (int32 OutfitIndex = 0; OutfitIndex < NumOutfits; ++OutfitIndex)
509   Если ((*GetOutfitCollection()->Outfits.Guid)[OutfitIndex] == Guid)
511     Вызывает OutfitBodySizes.Add((*GetOutfitCollection()->Outfits.BodySize)[OutfitIndex])
514 Возвращает OutfitBodySizes
```

<a id="sym-118979"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 517 · function

```
const FString & UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitName(const FGuid & Guid,const int32 BodySize) const
```

Границы Ctags · строки 517–529

```
519 Цикл — for (int32 OutfitIndex = 0; OutfitIndex < GetOutfitCollection()->Outfits.Guid->Num(); ++OutfitIndex)
521   Если ((*GetOutfitCollection()->Outfits.Guid)[OutfitIndex] == Guid && (*GetOutfitCollection()->Outfits.BodySize)[OutfitIndex] == BodySize)
524     Возвращает (*GetOutfitCollection()->Outfits.Name)[OutfitIndex]
527 Объявляет — static const FString EmptyString;
528 Возвращает EmptyString
```

<a id="sym-118980"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPiecesGuids

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 531 · function

```
TConstArrayView<FGuid> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPiecesGuids() const
```

AST · строки 531–534

```
533 Возвращает TConstArrayView<FGuid>(GetOutfitCollection()->Pieces.Guid->GetData(), GetOutfitCollection()->Pieces.Guid->Num())
```

<a id="sym-118981"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPieces

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 536 · function

```
TMap<FGuid,FString> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPieces(const FGuid & Guid,const int32 BodySize) const
```

AST · строки 536–579

```
538 Вызывает check(IsValid())
540 Объявляет — auto GetOutfitPiecesRange = [this](const FGuid& Guid, const int32 BodySize) -> FIntVector2 { for (int32 OutfitIndex = 0; OutfitIndex < GetOutfitCollection()->Outfits.Guid->Num(); ++OutfitIndex) { if ((*GetOutfitCollection()->Outfits.Guid)[OutfitIndex] == Guid && (*GetOutfitCollection()->Outfits.BodySize)[OutfitIndex] == BodySize) { return FIntVector2( (*GetOutfitCollection()->Outfits.PiecesStart)[OutfitIndex], (*GetOutfitCollection()->Outfits.PiecesCount)[OutfitIndex]); } } return FIntVector2(INDEX_NONE, 0); };
555 Объявляет — const FIntVector2 Range = GetOutfitPiecesRange(Guid, BodySize);
556 Объявляет — const int32 PiecesStart = Range[0];
557 Объявляет — const int32 PiecesCount = Range[1];
558 Объявляет — const TConstArrayView<FGuid> Guids = PiecesCount && GetOutfitCollection()->Pieces.Guid->IsValidIndex(PiecesStart) && GetOutfitCollection()->Pieces.Guid->IsValidIndex(PiecesStart + PiecesCount - 1) ? TConstArrayView<FGuid>(GetOutfitCollection()->Pieces.Guid->GetData() + PiecesStart, PiecesCount) : TConstArrayView<FGuid>();
564 Объявляет — const TConstArrayView<FString> Names = PiecesCount && GetOutfitCollection()->Pieces.Name->IsValidIndex(PiecesStart) && GetOutfitCollection()->Pieces.Name->IsValidIndex(PiecesStart + PiecesCount - 1) ? TConstArrayView<FString>(GetOutfitCollection()->Pieces.Name->GetData() + PiecesStart, PiecesCount) : TConstArrayView<FString>();
570 Вызывает check(Guids.Num() == Names.Num())
572 Объявляет — TMap<FGuid, FString> OutfitPieces;
573 Вызывает OutfitPieces.Reserve(Guids.Num())
574 Цикл — for (int32 Index = 0; Index < Guids.Num(); ++Index)
576   Вызывает OutfitPieces.Emplace(Guids[Index], Names[Index])
578 Возвращает OutfitPieces
```

<a id="sym-118982"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPieces::__anon8df45aaa0902

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 541 · function

```
FIntVector2 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetOutfitPieces::__anon8df45aaa0902(const FGuid& Guid, const int32 BodySize)
```

Лямбда AST · строки 541–553

```
540 Захват лямбды — [this]
542 Цикл — for (int32 OutfitIndex = 0; OutfitIndex < GetOutfitCollection()->Outfits.Guid->Num(); ++OutfitIndex)
544   Если ((*GetOutfitCollection()->Outfits.Guid)[OutfitIndex] == Guid && (*GetOutfitCollection()->Outfits.BodySize)[OutfitIndex] == BodySize)
547     Возвращает FIntVector2( (*GetOutfitCollection()->Outfits.PiecesStart)[OutfitIndex], (*GetOutfitCollection()->Outfits.PiecesCount)[OutfitIndex])
552 Возвращает FIntVector2(INDEX_NONE, 0)
```

<a id="sym-118983"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetNumBodySizes

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 581 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetNumBodySizes() const
```

AST · строки 581–585

```
583 Вызывает check(IsValid())
584 Возвращает GetOutfitCollection()->BodySizes.Name->Num()
```

<a id="sym-118984"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 587 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindBodySize(const FString & Name) const
```

AST · строки 587–590

```
589 Возвращает GetOutfitCollection()->BodySizes.Name->Find(Name)
```

<a id="sym-118985"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 592 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize(const TMap<FString,float> & Measurements) const
```

AST · строки 592–622

```
594 Вызывает check(IsValid())
595 Объявляет — const int32 NumBodySizes = GetNumBodySizes();
597 Выбор ветви — switch (NumBodySizes)
599   Ветка 0
599     Возвращает INDEX_NONE
600   Ветка 1
600     Возвращает 0
601   Ветка default
601     Выходит из ближайшего цикла или switch — break;
604 Объявляет — const Private::FBodyMatchParameters BodyMatchParameters(Measurements);
606 Объявляет — int32 ClosestBodySize = INDEX_NONE;
607 Объявляет — int32 BestScore = TNumericLimits<int32>::Min();
609 Цикл — for (int32 BodySize = 0; BodySize < NumBodySizes; ++BodySize)
611   Объявляет — const Private::FBodyMatchParameters GarmentMatchParameters(GetBodySizeMeasurements(BodySize));
613   Объявляет — const int32 Score = Private::FBodyMatchParameters::Score(GarmentMatchParameters, BodyMatchParameters);
614   Если (Score > BestScore)
616     Записывает в ClosestBodySize значение BodySize
617     Записывает в BestScore значение Score
621 Возвращает ClosestBodySize
```

<a id="sym-118986"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 624 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::FindClosestBodySize(const USkeletalMesh & BodyPart) const
```

AST · строки 624–638

```
626 Если (BodyPart.GetAssetUserDataArray())
628   Перебор — for (const UAssetUserData* const AssetUserData : *BodyPart.GetAssetUserDataArray())
630     Если (const UChaosOutfitAssetBodyUserData* const BodyAssetUserData = Cast<const UChaosOutfitAssetBodyUserData>(AssetUserData))
633       Возвращает FindClosestBodySize(BodyAssetUserData->Measurements)
637 Возвращает INDEX_NONE
```

<a id="sym-118987"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeName

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 640 · function

```
const FString & UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeName(int32 BodySize) const
```

Границы Ctags · строки 640–646

```
642 Вызывает check(IsValid())
643 Объявляет — static const FString EmptyString;
644 Возвращает GetOutfitCollection()->BodySizes.Name->IsValidIndex(BodySize) ? (*GetOutfitCollection()->BodySizes.Name)[BodySize] : EmptyString
```

<a id="sym-118988"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartsSkeletalMeshPaths

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 648 · function

```
TConstArrayView<FSoftObjectPath> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartsSkeletalMeshPaths(int32 BodySize) const
```

AST · строки 648–663

```
650 Вызывает check(IsValid())
651 Если (GetOutfitCollection()->BodySizes.Name->IsValidIndex(BodySize))
653   Объявляет — const int32 BodyPartsStart = (*GetOutfitCollection()->BodySizes.BodyPartsStart)[BodySize];
654   Объявляет — const int32 BodyPartsCount = (*GetOutfitCollection()->BodySizes.BodyPartsCount)[BodySize];
655   Если (BodyPartsCount && GetOutfitCollection()->BodyParts.SkeletalMeshPath->IsValidIndex(BodyPartsStart) && GetOutfitCollection()->BodyParts.SkeletalMeshPath->IsValidIndex(BodyPartsStart + BodyPartsCount - 1))
659     Возвращает TConstArrayView<FSoftObjectPath>(GetOutfitCollection()->BodyParts.SkeletalMeshPath->GetData() + BodyPartsStart, BodyPartsCount)
662 Возвращает TConstArrayView<FSoftObjectPath>()
```

<a id="sym-118989"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartOffset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 665 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartOffset(const int32 BodySize) const
```

AST · строки 665–673

```
667 Вызывает check(IsValid())
668 Если (GetOutfitCollection()->BodySizes.BodyPartsStart->IsValidIndex(BodySize))
670   Возвращает (*GetOutfitCollection()->BodySizes.BodyPartsStart)[BodySize]
672 Возвращает INDEX_NONE
```

<a id="sym-118990"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartCount

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 675 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeBodyPartCount(const int32 BodySize) const
```

AST · строки 675–683

```
677 Вызывает check(IsValid())
678 Если (GetOutfitCollection()->BodySizes.BodyPartsStart->IsValidIndex(BodySize))
680   Возвращает (*GetOutfitCollection()->BodySizes.BodyPartsCount)[BodySize]
682 Возвращает 0
```

<a id="sym-118991"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeInterpolationData

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 685 · function

```
FCollectionOutfitConstFacade::FRBFInterpolationDataWrapper UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeInterpolationData(const int32 BodySize) const
```

AST · строки 685–703

```
687 Вызывает check(IsValid())
688 Объявляет — FRBFInterpolationDataWrapper Result;
689 Если (GetOutfitCollection()->BodySizes.BodyPartsStart->IsValidIndex(BodySize))
691   Объявляет — const int32 BodyPartsStart = (*GetOutfitCollection()->BodySizes.BodyPartsStart)[BodySize];
692   Объявляет — const int32 BodyPartsCount = (*GetOutfitCollection()->BodySizes.BodyPartsCount)[BodySize];
693   Если (BodyPartsCount && GetOutfitCollection()->BodyParts.RBFInterpolationSampleIndices->IsValidIndex(BodyPartsStart) && GetOutfitCollection()->BodyParts.RBFInterpolationSampleIndices->IsValidIndex(BodyPartsStart + BodyPartsCount - 1))
697     Записывает в Result.SampleIndices значение TConstArrayView<TArray<int32>>(GetOutfitCollection()->BodyParts.RBFInterpolationSampleIndices->GetData() + BodyPartsStart, BodyPartsCount)
698     Записывает в Result.SampleRestPositions значение TConstArrayView<TArray<FVector3f>>(GetOutfitCollection()->BodyParts.RBFInterpolationSampleRestPositions->GetData() + BodyPartsStart, BodyPartsCount)
699     Записывает в Result.InterpolationWeights значение TConstArrayView<TArray<float>>(GetOutfitCollection()->BodyParts.RBFInterpolationWeights->GetData() + BodyPartsStart, BodyPartsCount)
702 Возвращает Result
```

<a id="sym-118992"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeMeasurements

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 705 · function

```
TMap<FString,float> UE::Chaos::OutfitAsset::FCollectionOutfitConstFacade::GetBodySizeMeasurements(const int32 BodySize) const
```

AST · строки 705–724

```
707 Объявляет — using namespace OutfitCollection;
708 Вызывает check(IsValid())
709 Объявляет — TMap<FString, float> Measurements;
710 Если (GetOutfitCollection()->BodySizes.Name->IsValidIndex(BodySize))
712   Объявляет — const FName Name((*GetOutfitCollection()->BodySizes.Name)[BodySize]);
713   Если (const TManagedArray<float>* Values = GetOutfitCollection()->ManagedArrayCollection.FindAttributeTyped<float>(Name, Group::Measurements))
715     Объявляет — const int32 NumMeasurements = GetOutfitCollection()->Measurements.Name->Num();
716     Вызывает Measurements.Reserve(NumMeasurements)
717     Цикл — for (int32 Index = 0; Index < NumMeasurements; ++Index)
719       Вызывает Measurements.Emplace((*GetOutfitCollection()->Measurements.Name)[Index], (*Values)[Index])
723 Возвращает Measurements
```

<a id="sym-118993"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 726 · function

```
UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade(const TSharedRef<FManagedArrayCollection> & ManagedArrayCollection)
```

AST · строки 726–729

```
726 Инициализирует — : FCollectionOutfitConstFacade(ManagedArrayCollection)
728 Пустое тело функции.
```

<a id="sym-118994"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 731 · function

```
UE::Chaos::OutfitAsset::FCollectionOutfitFacade::FCollectionOutfitFacade(FManagedArrayCollection & InManagedArrayCollection)
```

AST · строки 731–734

```
732 Инициализирует — : FCollectionOutfitConstFacade(InManagedArrayCollection)
733 Пустое тело функции.
```

<a id="sym-118995"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::PostSerialize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 736 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::PostSerialize(const FArchive & Ar)
```

AST · строки 736–739

```
738 Вызывает GetOutfitCollection()->PostSerialize(Ar)
```

<a id="sym-118996"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::~FCollectionOutfitFacade

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 741 · prototype

```
UE::Chaos::OutfitAsset::FCollectionOutfitFacade::~FCollectionOutfitFacade()
```

Явное объявление · строки 741–741

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-118997"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::DefineSchema

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 743 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::DefineSchema()
```

AST · строки 743–747

```
745 Вызывает GetOutfitCollection()->DefineSchema()
746 Вызывает check(IsValid())
```

<a id="sym-118998"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Reset

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 749 · function

```
void UE::Chaos::OutfitAsset::FCollectionOutfitFacade::Reset()
```

AST · строки 749–753

```
751 Вызывает GetOutfitCollection()->Reset()
752 Вызывает check(IsValid())
```

<a id="sym-118999"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 755 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize(const FString & Name,const TConstArrayView<FSoftObjectPath> BodyPartsSkeletalMeshes,const TMap<FString,float> & Measurements,const FRBFInterpolationDataWrapper & InterpolationData)
```

AST · строки 755–824

```
757 Объявляет — using namespace OutfitCollection;
758 Вызывает check(IsValid())
760 Объявляет — int32 BodySize = GetOutfitCollection()->BodySizes.Name->Find(Name);
761 Если (BodySize == INDEX_NONE)
763   Записывает в BodySize значение GetOutfitCollection()->ManagedArrayCollection.AddElements(1, OutfitCollection::Group::BodySizes)
764   Записывает в (*GetOutfitCollection()->BodySizes.Name)[BodySize] значение Name
767 Объявляет — int32& BodyPartsCount = (*GetOutfitCollection()->BodySizes.BodyPartsCount)[BodySize];
768 Объявляет — int32& BodyPartsStart = (*GetOutfitCollection()->BodySizes.BodyPartsStart)[BodySize];
769 Если (BodyPartsCount && BodyPartsStart != INDEX_NONE)
771   Вызывает GetOutfitCollection()->ManagedArrayCollection.RemoveElements(OutfitCollection::Group::BodyParts, BodyPartsCount, BodyPartsStart)
774 Записывает в BodyPartsCount значение BodyPartsSkeletalMeshes.Num()
775 Если (BodyPartsCount)
777   Записывает в BodyPartsStart значение GetOutfitCollection()->ManagedArrayCollection.AddElements(BodyPartsCount, Group::BodyParts)
778   Объявляет — const bool bInterpolationDataValid = InterpolationData.SampleIndices.Num() == BodyPartsCount && InterpolationData.SampleRestPositions.Num() == BodyPartsCount && InterpolationData.InterpolationWeights.Num() == BodyPartsCount;
783   Цикл — for (int32 Index = 0; Index < BodyPartsCount; ++Index)
785     Записывает в (*GetOutfitCollection()->BodyParts.SkeletalMeshPath)[BodyPartsStart + Index] значение BodyPartsSkeletalMeshes[Index]
786     Если (bInterpolationDataValid)
788       Записывает в (*GetOutfitCollection()->BodyParts.RBFInterpolationSampleIndices)[BodyPartsStart + Index] значение InterpolationData.SampleIndices[Index]
789       Записывает в (*GetOutfitCollection()->BodyParts.RBFInterpolationSampleRestPositions)[BodyPartsStart + Index] значение InterpolationData.SampleRestPositions[Index]
790       Записывает в (*GetOutfitCollection()->BodyParts.RBFInterpolationWeights)[BodyPartsStart + Index] значение InterpolationData.InterpolationWeights[Index]
794 Иначе
796   Вызывает check(BodyPartsStart == INDEX_NONE)
800 Объявляет — const FName AttributeName(Name);
801 Объявляет — TManagedArray<float>* Values = GetOutfitCollection()->ManagedArrayCollection.FindAttributeTyped<float>(AttributeName, Group::Measurements);
802 Если (!Values)
804   Записывает в Values значение &GetOutfitCollection()->ManagedArrayCollection.AddAttribute<float>(AttributeName, Group::Measurements)
806 Иначе
809   Вызывает Values->Fill(UChaosOutfitAssetBodyUserData::InvalidMeasurement)
811 Перебор — for (const TPair<FString, float>& Measurement : Measurements)
813   Объявляет — int32 Index = GetOutfitCollection()->Measurements.Name->Find(Measurement.Key);
814   Если (Index == INDEX_NONE)
817     Записывает в Index значение GetOutfitCollection()->ManagedArrayCollection.AddElements(1, OutfitCollection::Group::Measurements)
818     Записывает в (*GetOutfitCollection()->Measurements.Name)[Index] значение Measurement.Key
820   Записывает в (*Values)[Index] значение Measurement.Value
823 Возвращает BodySize
```

<a id="sym-119000"></a>

## UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize

Plugins/ChaosOutfitAsset/Source/ChaosOutfitAssetEngine/Private/ChaosOutfitAsset/CollectionOutfitFacade.cpp, строка 826 · function

```
int32 UE::Chaos::OutfitAsset::FCollectionOutfitFacade::AddBodySize(const FString & Name,const TConstArrayView<FString> BodyPartsSkeletalMeshes,const TMap<FString,float> & Measurements,const FRBFInterpolationDataWrapper & InterpolationData)
```

AST · строки 826–836

```
828 Объявляет — TArray<FSoftObjectPath> SKMPaths;
829 Вызывает SKMPaths.Reserve(BodyPartsSkeletalMeshes.Num())
830 Перебор — for (const FString& SKM : BodyPartsSkeletalMeshes)
832   Вызывает SKMPaths.Emplace(SKM)
835 Возвращает AddBodySize(Name, SKMPaths, Measurements, InterpolationData)
```

