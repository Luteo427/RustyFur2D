# Записи 189001–190000

[По модулям](README.md) · [Предыдущий том](symbols-0189.md) · [Следующий том](symbols-0191.md)

<a id="sym-189001"></a>

## FDataprepPreviewOutlinerColumn::SortItems::__anon592d4d660102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 84 · function

```
FDataprepPreviewOutlinerColumn::SortItems::__anon592d4d660102(const FSceneOutlinerTreeItemPtr& First, const FSceneOutlinerTreeItemPtr& Second)
```

Лямбда AST · строки 84–136

```
83 Захват лямбды — [this, SortMode]
85 Объявляет — UObject* FirstObject = DataprepPreviewOutlinerColumnUtils::GetObjectPtr(*First);
86 Объявляет — UObject* SecondObject = DataprepPreviewOutlinerColumnUtils::GetObjectPtr(*Second);
87 Если ( FirstObject && SecondObject )
90   Объявляет — FDataprepPreviewProcessingResult* FirstPreviewData = CachedPreviewData->GetPreviewDataForObject( FirstObject ).Get();
91   Объявляет — FDataprepPreviewProcessingResult* SecondPreviewData = CachedPreviewData->GetPreviewDataForObject( SecondObject ).Get();
93   Если ( FirstPreviewData && SecondPreviewData )
95     Если ( FirstPreviewData->Status == SecondPreviewData->Status && FirstPreviewData->CurrentProcessingIndex == SecondPreviewData->CurrentProcessingIndex )
97       Объявляет — EDataprepPreviewResultComparison Comparaison = FirstPreviewData->CompareFetchedDataTo( *SecondPreviewData );
98       Если ( Comparaison != EDataprepPreviewResultComparison::Equal )
100         Если ( SortMode == EColumnSortMode::Descending )
102           Возвращает Comparaison == EDataprepPreviewResultComparison::BiggerThan
104         Возвращает Comparaison == EDataprepPreviewResultComparison::SmallerThan
107     Иначе
107       Если ( FirstPreviewData->Status == EDataprepPreviewStatus::Pass )
109         Возвращает true
111       Иначе
111         Если ( SecondPreviewData->Status == EDataprepPreviewStatus::Pass )
113           Возвращает false
115         Иначе
118           Если ( FirstPreviewData->CurrentProcessingIndex != SecondPreviewData->CurrentProcessingIndex )
120             Возвращает FirstPreviewData->CurrentProcessingIndex > SecondPreviewData->CurrentProcessingIndex
127 Объявляет — auto Outliner = WeakSceneOutliner.Pin();
128 Объявляет — int32 SortPriorityFirst = Outliner->GetTypeSortPriority(*First);
129 Объявляет — int32 SortPrioritySecond = Outliner->GetTypeSortPriority(*Second);
130 Если ( SortPriorityFirst != SortPrioritySecond )
132   Возвращает SortPriorityFirst < SortPrioritySecond
135 Возвращает First->GetDisplayString() < Second->GetDisplayString()
```

<a id="sym-189002"></a>

## FDataprepPreviewOutlinerColumn::OnPreviewSystemIsDoneProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.cpp, строка 139 · function

```
void FDataprepPreviewOutlinerColumn::OnPreviewSystemIsDoneProcessing()
```

AST · строки 139–148

```
141 Если ( TSharedPtr<ISceneOutliner> SceneOutliner = WeakSceneOutliner.Pin() )
143   Если ( SceneOutliner->GetColumnSortMode( ColumnID ) != EColumnSortMode::None )
145     Вызывает SceneOutliner->RequestSort()
```

<a id="sym-189003"></a>

## FDataprepPreviewOutlinerColumn::FDataprepPreviewOutlinerColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 14 · prototype

```
FDataprepPreviewOutlinerColumn::FDataprepPreviewOutlinerColumn(ISceneOutliner & SceneOutliner,const TSharedRef<FDataprepPreviewSystem> & PreviewData)
```

[Разбор связанной реализации](symbols-0189.md#sym-188995)

<a id="sym-189004"></a>

## FDataprepPreviewOutlinerColumn::~FDataprepPreviewOutlinerColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 15 · prototype

```
FDataprepPreviewOutlinerColumn::~FDataprepPreviewOutlinerColumn()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-189005"></a>

## FDataprepPreviewOutlinerColumn::GetColumnID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 18 · prototype

```
FName FDataprepPreviewOutlinerColumn::GetColumnID()
```

[Разбор связанной реализации](symbols-0189.md#sym-188996)

<a id="sym-189006"></a>

## FDataprepPreviewOutlinerColumn::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 20 · prototype

```
SHeaderRow::FColumn::FArguments FDataprepPreviewOutlinerColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0189.md#sym-188997)

<a id="sym-189007"></a>

## FDataprepPreviewOutlinerColumn::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 22 · prototype

```
const TSharedRef<SWidget> FDataprepPreviewOutlinerColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0189.md#sym-188998)

<a id="sym-189008"></a>

## FDataprepPreviewOutlinerColumn::PopulateSearchStrings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 24 · prototype

```
void FDataprepPreviewOutlinerColumn::PopulateSearchStrings(const ISceneOutlinerTreeItem & Item,TArray<FString> & OutSearchStrings) const
```

[Разбор связанной реализации](symbols-0189.md#sym-188999)

<a id="sym-189009"></a>

## FDataprepPreviewOutlinerColumn::SupportsSorting

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 26 · function

```
bool FDataprepPreviewOutlinerColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-189010"></a>

## FDataprepPreviewOutlinerColumn::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 28 · prototype

```
void FDataprepPreviewOutlinerColumn::SortItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

[Разбор связанной реализации](symbols-0189.md#sym-189000)

<a id="sym-189011"></a>

## FDataprepPreviewOutlinerColumn::OnPreviewSystemIsDoneProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSceneOutlinerColumn.h, строка 34 · prototype

```
void FDataprepPreviewOutlinerColumn::OnPreviewSystemIsDoneProcessing()
```

[Разбор связанной реализации](symbols-0190.md#sym-189002)

Комментарий исходника

```
Request a sort refresh if this column was the one doing the sorting
```

<a id="sym-189012"></a>

## DataprepPreviewUtils::FPreviewVariantComparator::FPreviewVariantComparator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 17 · function

```
DataprepPreviewUtils::FPreviewVariantComparator::FPreviewVariantComparator(FDataprepPreviewProcessingResult & InCallingObject)
```

AST · строки 17–19

```
18 Инициализирует — : Caller( InCallingObject )
19 Пустое тело функции.
```

<a id="sym-189013"></a>

## DataprepPreviewUtils::FPreviewVariantComparator::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 21 · function

```
EDataprepPreviewResultComparison DataprepPreviewUtils::FPreviewVariantComparator::operator ()(const FEmptyVariantState &)
```

AST · строки 21–24

```
23 Возвращает EDataprepPreviewResultComparison::Equal
```

<a id="sym-189014"></a>

## DataprepPreviewUtils::FPreviewVariantComparator::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 26 · function

```
EDataprepPreviewResultComparison DataprepPreviewUtils::FPreviewVariantComparator::operator ()(int32 Value)
```

AST · строки 26–34

```
28 Объявляет — int32 CallerValue = Caller.FetchedData.Get<int32>();
29 Если ( CallerValue == Value )
31   Возвращает EDataprepPreviewResultComparison::Equal
33 Возвращает CallerValue > Value ? EDataprepPreviewResultComparison::BiggerThan : EDataprepPreviewResultComparison::SmallerThan
```

<a id="sym-189015"></a>

## DataprepPreviewUtils::FPreviewVariantComparator::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 36 · function

```
EDataprepPreviewResultComparison DataprepPreviewUtils::FPreviewVariantComparator::operator ()(float Value)
```

AST · строки 36–44

```
38 Объявляет — float CallerValue = Caller.FetchedData.Get<float>();
39 Если ( CallerValue == Value )
41   Возвращает EDataprepPreviewResultComparison::Equal
43 Возвращает CallerValue > Value ? EDataprepPreviewResultComparison::BiggerThan : EDataprepPreviewResultComparison::SmallerThan
```

<a id="sym-189016"></a>

## DataprepPreviewUtils::FPreviewVariantComparator::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 46 · function

```
EDataprepPreviewResultComparison DataprepPreviewUtils::FPreviewVariantComparator::operator ()(const FString & Value)
```

AST · строки 46–55

```
48 Объявляет — const FString& CallerValue = Caller.FetchedData.Get<FString>();
49 Объявляет — int32 CompareResult = CallerValue.Compare( Value );
50 Если ( CompareResult == 0 )
52   Возвращает EDataprepPreviewResultComparison::Equal
54 Возвращает CompareResult > 0 ? EDataprepPreviewResultComparison::BiggerThan : EDataprepPreviewResultComparison::SmallerThan
```

<a id="sym-189017"></a>

## DataprepPreviewUtils::FPreviewVariantComparator::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 58 · prototype

```
EDataprepPreviewResultComparison DataprepPreviewUtils::FPreviewVariantComparator::operator ()(T)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-189018"></a>

## DataprepPreviewUtils::FGetTextFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 65 · function

```
FText DataprepPreviewUtils::FGetTextFromVariant::operator ()(const FEmptyVariantState &)
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FText::GetEmpty()
```

<a id="sym-189019"></a>

## DataprepPreviewUtils::FGetTextFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 70 · function

```
FText DataprepPreviewUtils::FGetTextFromVariant::operator ()(int32 Value)
```

Возвращает результат FText::AsNumber с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FText::AsNumber(Value)
```

<a id="sym-189020"></a>

## DataprepPreviewUtils::FGetTextFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 75 · function

```
FText DataprepPreviewUtils::FGetTextFromVariant::operator ()(float Value)
```

AST · строки 75–81

```
77 Объявляет — FNumberFormattingOptions Options = FInternationalization::Get().GetCurrentLocale()->GetDecimalNumberFormattingRules().CultureDefaultFormattingOptions;
78 Вызывает Options.SetMaximumFractionalDigits(8)
79 Вызывает Options.SetRoundingMode(ERoundingMode::FromZero)
80 Возвращает FText::AsNumber(Value, &Options)
```

<a id="sym-189021"></a>

## DataprepPreviewUtils::FGetTextFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 83 · function

```
FText DataprepPreviewUtils::FGetTextFromVariant::operator ()(const FString & Value)
```

Возвращает результат FText::FromString с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FText::FromString(Value)
```

<a id="sym-189022"></a>

## DataprepPreviewUtils::FGetTextFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 90 · prototype

```
FText DataprepPreviewUtils::FGetTextFromVariant::operator ()(T)
```

Явное объявление · строки 90–90

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-189023"></a>

## DataprepPreviewUtils::FAddSearchStringsFromVariant::FAddSearchStringsFromVariant

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 95 · function

```
DataprepPreviewUtils::FAddSearchStringsFromVariant::FAddSearchStringsFromVariant(TArray<FString> & OutStrings)
```

AST · строки 95–98

```
96 Инициализирует — : RefToOutStrings( OutStrings )
97 Пустое тело функции.
```

<a id="sym-189024"></a>

## DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 100 · function

```
void DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()(const FEmptyVariantState &)
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-189025"></a>

## DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 104 · function

```
void DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()(int32 Value)
```

AST · строки 104–107

```
106 Вызывает RefToOutStrings.Add( FText::AsNumber(Value).ToString() )
```

<a id="sym-189026"></a>

## DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 109 · function

```
void DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()(float Value)
```

AST · строки 109–115

```
111 Объявляет — FNumberFormattingOptions Options = FInternationalization::Get().GetCurrentLocale()->GetDecimalNumberFormattingRules().CultureDefaultFormattingOptions;
112 Вызывает Options.SetMaximumFractionalDigits(8)
113 Вызывает Options.SetRoundingMode(ERoundingMode::FromZero)
114 Вызывает RefToOutStrings.Add( FText::AsNumber(Value, &Options).ToString() )
```

<a id="sym-189027"></a>

## DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 117 · function

```
void DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()(const FString & Value)
```

Передаёт управление RefToOutStrings.Add с аргументами  Value . Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает RefToOutStrings.Add( Value )
```

<a id="sym-189028"></a>

## DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 124 · prototype

```
void DataprepPreviewUtils::FAddSearchStringsFromVariant::operator ()(T)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-189029"></a>

## FDataprepPreviewProcessingResult::CompareFetchedDataTo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 133 · function

```
EDataprepPreviewResultComparison FDataprepPreviewProcessingResult::CompareFetchedDataTo(const FDataprepPreviewProcessingResult & Other)
```

AST · строки 133–141

```
135 Если ( FetchedData.GetIndex() != Other.FetchedData.GetIndex() )
137   Возвращает EDataprepPreviewResultComparison::Equal
140 Возвращает Visit( DataprepPreviewUtils::FPreviewVariantComparator( *this ), Other.FetchedData )
```

<a id="sym-189030"></a>

## FDataprepPreviewProcessingResult::GetFetchedDataAsText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 143 · function

```
FText FDataprepPreviewProcessingResult::GetFetchedDataAsText() const
```

AST · строки 143–146

```
145 Возвращает Visit( DataprepPreviewUtils::FGetTextFromVariant(), FetchedData )
```

<a id="sym-189031"></a>

## FDataprepPreviewProcessingResult::PopulateSearchStringFromFetchedData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 148 · function

```
void FDataprepPreviewProcessingResult::PopulateSearchStringFromFetchedData(TArray<FString> & OutStrings) const
```

AST · строки 148–151

```
150 Вызывает Visit( DataprepPreviewUtils::FAddSearchStringsFromVariant( OutStrings ), FetchedData )
```

<a id="sym-189032"></a>

## FDataprepPreviewSystem::~FDataprepPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 154 · function

```
FDataprepPreviewSystem::~FDataprepPreviewSystem()
```

Передаёт управление StopTrackingObservedObjects без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает StopTrackingObservedObjects()
```

<a id="sym-189033"></a>

## FDataprepPreviewSystem::UpdateDataToProcess

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 159 · function

```
void FDataprepPreviewSystem::UpdateDataToProcess(const TArrayView<UObject * > & Objects)
```

AST · строки 159–169

```
161 Вызывает PreviewResult.Empty( Objects.Num() )
163 Перебор — for ( UObject* Object : Objects )
165   Вызывает PreviewResult.Add( Object, MakeShared<FDataprepPreviewProcessingResult>() )
168 Вызывает RestartProcessing()
```

<a id="sym-189034"></a>

## FDataprepPreviewSystem::SetObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 171 · function

```
void FDataprepPreviewSystem::SetObservedObjects(const TArrayView<UDataprepParameterizableObject * > & StepObjects)
```

AST · строки 171–236

```
173 Вызывает StopTrackingObservedObjects()
175 Вызывает ObservedSteps.Empty( StepObjects.Num() )
177 Вызывает ObservedOnPostEdit.Empty( StepObjects.Num() * 2 )
179 Записывает в ObservedActionAsset значение nullptr
180 Перебор — for ( UDataprepParameterizableObject* Object : StepObjects )
182   Если ( Object )
184     Объявляет — UDataprepActionAsset* ActionAssetOfStep = FDataprepCoreUtils::GetDataprepActionAssetOf( Object );
185     Если ( !ObservedActionAsset )
187       Записывает в ObservedActionAsset значение ActionAssetOfStep
190     Если ( !ActionAssetOfStep || ActionAssetOfStep != ObservedActionAsset )
192       Записывает в ObservedActionAsset значение nullptr
193       Вызывает ObservedSteps.Empty()
194       Вызывает ObservedOnPostEdit.Empty()
195       Вызывает RestartProcessing()
196       Завершает вызов без значения
201 Если ( ObservedActionAsset )
203   Записывает в OnActionStepOrderChangedHandle значение ObservedActionAsset->GetOnStepsOrderChanged().AddLambda( [this]() { EnsureValidityOfTheObservedObjects(); })
209 Перебор — for ( UDataprepParameterizableObject* Object : StepObjects )
211   Если ( Object )
213     Вызывает ObservedSteps.Add( Object )
215     Объявляет — FDelegateHandle Handle = Object->GetOnPostEdit().AddSP( this, &FDataprepPreviewSystem::OnObservedObjectPostEdit );
216     Вызывает ObservedOnPostEdit.Add( Object, Handle )
218     Если ( UDataprepFilter* Filter = Cast<UDataprepFilter>( Object ) )
220       Если ( UDataprepFetcher* Fetcher = Filter->GetFetcher() )
222         Записывает в Handle значение Fetcher->GetOnPostEdit().AddSP( this, &FDataprepPreviewSystem::OnObservedObjectPostEdit)
223         Вызывает ObservedOnPostEdit.Add( Fetcher, Handle )
226     Иначе
226       Если ( UDataprepFilterNoFetcher* FilterNF = Cast<UDataprepFilterNoFetcher>( Object ) )
228         Записывает в Handle значение FilterNF->GetOnPostEdit().AddSP( this, &FDataprepPreviewSystem::OnObservedObjectPostEdit)
229         Вызывает ObservedOnPostEdit.Add( FilterNF, Handle )
235 Вызывает EnsureValidityOfTheObservedObjects()
```

<a id="sym-189035"></a>

## FDataprepPreviewSystem::SetObservedObjects::__anon11c9aa3d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 204 · function

```
FDataprepPreviewSystem::SetObservedObjects::__anon11c9aa3d0102()
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Вызывает EnsureValidityOfTheObservedObjects()
```

<a id="sym-189036"></a>

## FDataprepPreviewSystem::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 238 · function

```
void FDataprepPreviewSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 238–244

```
240 Вызывает Collector.AddReferencedObjects( ObservedSteps )
241 Вызывает Collector.AddReferencedObjects( ObservedOnPostEdit )
242 Вызывает Collector.AddReferencedObjects( PreviewResult )
243 Вызывает Collector.AddReferencedObject( ObservedActionAsset )
```

<a id="sym-189037"></a>

## FDataprepPreviewSystem::GetPreviewDataForObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 246 · function

```
TSharedPtr<FDataprepPreviewProcessingResult> FDataprepPreviewSystem::GetPreviewDataForObject(UObject * Object) const
```

AST · строки 246–254

```
248 Если ( const TSharedRef<FDataprepPreviewProcessingResult>* PreviewData = PreviewResult.Find( Object ) )
250   Возвращает *PreviewData
253 Возвращает {}
```

<a id="sym-189038"></a>

## FDataprepPreviewSystem::IncrementalProcess

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 256 · function

```
void FDataprepPreviewSystem::IncrementalProcess()
```

AST · строки 256–316

```
258 Объявляет — const int32 ItemsCount = PreviewResult.Num();
259 Объявляет — int32 BudgetLeft = IncrementalCount;
260 Цикл с условием — while ( BudgetLeft > 0 && CurrentProgress.CurrentFilterIndex < ObservedSteps.Num() )
262   Объявляет — int32 ItemToProcessCount = ItemsCount - CurrentProgress.CurrentObjectProcessed;
264   Объявляет — int32 ItemsProcessedCount = FMath::Min(ItemToProcessCount, BudgetLeft);
266   Объявляет — bool bDoneWithCurrentObject = false;
269   Объявляет — bool bDidSomeProcessing = false;
271   Если ( CurrentProgress.Iterator.IsValid() )
273     Если ( UDataprepFilter* Filter = Cast<UDataprepFilter>( ObservedSteps[CurrentProgress.CurrentFilterIndex] ) )
275       Записывает в bDidSomeProcessing значение true
276       Вызывает PrepareFilterBuffers( IncrementalCount )
277       Записывает в ItemsProcessedCount значение FillObjectsBuffer( ItemsProcessedCount )
279       Объявляет — TArrayView<UObject*> Objects( ObjectsBuffer.GetData(), ItemsProcessedCount );
280       Объявляет — TArrayView<FDataprepSelectionInfo> FilterResults( FilterResultsBuffer.GetData(), ItemsProcessedCount );
281       Вызывает Filter->FilterAndGatherInfo( Objects, FilterResults )
282       Вызывает PopulateResultFromFilter( ItemsProcessedCount )
284     Если ( UDataprepFilterNoFetcher* FilterNF = Cast<UDataprepFilterNoFetcher>( ObservedSteps[CurrentProgress.CurrentFilterIndex] ) )
286       Записывает в bDidSomeProcessing значение true
287       Вызывает PrepareFilterBuffers( IncrementalCount )
288       Записывает в ItemsProcessedCount значение FillObjectsBuffer( ItemsProcessedCount )
290       Объявляет — TArrayView<UObject*> Objects( ObjectsBuffer.GetData(), ItemsProcessedCount );
291       Объявляет — TArrayView<FDataprepSelectionInfo> FilterResults( FilterResultsBuffer.GetData(), ItemsProcessedCount );
292       Вызывает FilterNF->FilterAndGatherInfo( Objects, FilterResults )
293       Вызывает PopulateResultFromFilter( ItemsProcessedCount )
296     Если ( CurrentProgress.CurrentObjectProcessed >= ItemsCount )
298       Записывает в bDoneWithCurrentObject значение true
302   Обновляет bDoneWithCurrentObject операцией |= с !bDidSomeProcessing
304   Если ( bDidSomeProcessing )
306     Обновляет BudgetLeft операцией -= с ItemsProcessedCount
309   Если ( bDoneWithCurrentObject )
311     Операция — CurrentProgress.CurrentFilterIndex++
312     Записывает в CurrentProgress.CurrentObjectProcessed значение 0
313     Записывает в CurrentProgress.Iterator значение MakeUnique<FResultIterator>( PreviewResult )
```

<a id="sym-189039"></a>

## FDataprepPreviewSystem::RestartProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 318 · function

```
void FDataprepPreviewSystem::RestartProcessing()
```

AST · строки 318–347

```
320 Объявляет — const bool bResetProcessStatus = CurrentProgress.CurrentFilterIndex != 0 || CurrentProgress.CurrentObjectProcessed != 0;
322 Записывает в CurrentProgress.CurrentFilterIndex значение 0
323 Записывает в CurrentProgress.CurrentObjectProcessed значение 0
325 Если ( PreviewResult.Num() > 0 )
327   Записывает в CurrentProgress.Iterator значение MakeUnique<FResultIterator>( PreviewResult )
329   Если ( bResetProcessStatus )
331     Объявляет — FResultIterator ResultIterator( PreviewResult );
332     Цикл с условием — while ( ResultIterator )
334       Объявляет — FDataprepPreviewProcessingResult& Result = ResultIterator.Value().Get();
335       Записывает в Result.Status значение EDataprepPreviewStatus::BeingProcessed
336       Вызывает Result.FetchedData.Set<FEmptyVariantState>( FEmptyVariantState() )
337       Записывает в Result.CurrentProcessingIndex значение 0
338       Операция — ++ResultIterator
342   Если ( ObservedSteps.Num() > 0 )
344     Записывает в bIsProcessing значение true
```

<a id="sym-189040"></a>

## FDataprepPreviewSystem::ClearProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 349 · function

```
void FDataprepPreviewSystem::ClearProcessing()
```

AST · строки 349–352

```
351 Вызывает SetObservedObjects( MakeArrayView<UDataprepParameterizableObject*>( nullptr, 0) )
```

<a id="sym-189041"></a>

## FDataprepPreviewSystem::HasAnObjectObserved

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 354 · function

```
bool FDataprepPreviewSystem::HasAnObjectObserved(const TArrayView<UDataprepParameterizableObject * > & StepObjects) const
```

AST · строки 354–365

```
356 Перебор — for ( UDataprepParameterizableObject* StepObject : StepObjects )
358   Если ( ObservedOnPostEdit.Contains( StepObject ) )
360     Возвращает true
364 Возвращает false
```

<a id="sym-189042"></a>

## FDataprepPreviewSystem::IsObservingStepObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 367 · function

```
bool FDataprepPreviewSystem::IsObservingStepObject(const UDataprepParameterizableObject * StepObject) const
```

Возвращает результат ObservedOnPostEdit.Contains с аргументами  StepObject . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает ObservedOnPostEdit.Contains( StepObject )
```

<a id="sym-189043"></a>

## FDataprepPreviewSystem::EnsureValidityOfTheObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 372 · function

```
void FDataprepPreviewSystem::EnsureValidityOfTheObservedObjects()
```

AST · строки 372–446

```
374 Если ( ObservedActionAsset )
376   Если ( UDataprepAsset* Owner = Cast<UDataprepAsset>( ObservedActionAsset->GetOuter() ) )
378     Объявляет — bool bActionWasFoundInParent = false;
379     Цикл — for ( int32 Index = 0; Index < Owner->GetActionCount(); ++Index )
381       Если ( ObservedActionAsset == Owner->GetAction( Index ) )
383         Записывает в bActionWasFoundInParent значение true
384         Выходит из ближайшего цикла или switch — break;
388     Если ( !bActionWasFoundInParent )
391       Вызывает SetObservedObjects( MakeArrayView<UDataprepParameterizableObject*>( nullptr, 0 ) )
392       Завершает вызов без значения
395   Иначе
398     Вызывает SetObservedObjects( MakeArrayView<UDataprepParameterizableObject*>( nullptr, 0 ) )
399     Завершает вызов без значения
402   Объявляет — TArray<UDataprepParameterizableObject*> ObjectOrdering;
403   Вызывает ObjectOrdering.Reserve( ObservedSteps.Num() )
405   Объявляет — TSet<UDataprepParameterizableObject*> ObservedStepsSet;
406   Вызывает ObservedStepsSet.Append(ObjectPtrDecay(ObservedSteps))
408   Объявляет — bool bShouldUpdateStepsOrder = false;
410   Объявляет — int32 StepCount = ObservedActionAsset->GetStepsCount();
411   Цикл — for ( int32 Index = 0; Index < StepCount; ++Index )
413     Если ( UDataprepActionStep* Step = ObservedActionAsset->GetStep( Index ).Get() )
415       Объявляет — UDataprepParameterizableObject* StepObject = Step->GetStepObject();
416       Если ( ObservedStepsSet.Contains( StepObject ) )
418         Если ( ObservedSteps[ObjectOrdering.Num()] != StepObject )
420           Записывает в bShouldUpdateStepsOrder значение true
423         Вызывает ObjectOrdering.Add( StepObject )
428   Если ( ObjectOrdering.Num() != ObservedSteps.Num() )
431     Вызывает SetObservedObjects( MakeArrayView<UDataprepParameterizableObject*>( nullptr, 0 ) )
432     Завершает вызов без значения
435   Если ( bShouldUpdateStepsOrder )
437     Цикл — for ( int32 Index = 0; Index < ObjectOrdering.Num(); ++Index )
439       Записывает в ObservedSteps[Index] значение ObjectOrdering[Index]
444   Вызывает RestartProcessing()
```

<a id="sym-189044"></a>

## FDataprepPreviewSystem::FillObjectsBuffer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 448 · function

```
int32 FDataprepPreviewSystem::FillObjectsBuffer(int32 MaximunNumberOfObject)
```

AST с фрагментами · строки 448–467

```
450 Записывает в MaximunNumberOfObject значение FMath::Min( ObjectsBuffer.Num(), MaximunNumberOfObject )
452 Объявляет — int32 Index = 0;
454 Цикл с условием — while ( Index < MaximunNumberOfObject && bool( *CurrentProgress.Iterator.Get() ) )
456   Если ( CurrentProgress.Iterator->Value()->Status == EDataprepPreviewStatus::BeingProcessed )
458     Записывает в ObjectsBuffer[Index] значение CurrentProgress.Iterator->Key()
459     Операция — Index++
462   Операция — CurrentProgress.CurrentObjectProcessed++
463   Вызывает CurrentProgress.Iterator->operator++()
466 Возвращает Index
```

<a id="sym-189045"></a>

## FDataprepPreviewSystem::PrepareFilterBuffers

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 469 · function

```
void FDataprepPreviewSystem::PrepareFilterBuffers(int32 DesiredSize)
```

AST · строки 469–482

```
471 Если ( ObjectsBuffer.Num() != DesiredSize )
473   Вызывает ObjectsBuffer.Empty( DesiredSize )
474   Вызывает ObjectsBuffer.AddZeroed( DesiredSize )
477 Если ( FilterResultsBuffer.Num() != DesiredSize )
479   Вызывает FilterResultsBuffer.Empty( DesiredSize )
480   Вызывает FilterResultsBuffer.AddDefaulted( DesiredSize )
```

<a id="sym-189046"></a>

## FDataprepPreviewSystem::PopulateResultFromFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 484 · function

```
void FDataprepPreviewSystem::PopulateResultFromFilter(int32 NumberOfValidObjects)
```

AST · строки 484–524

```
486 Вызывает check( ObjectsBuffer.Num() == FilterResultsBuffer.Num() )
488 Записывает в NumberOfValidObjects значение FMath::Min( ObjectsBuffer.Num(), NumberOfValidObjects )
490 Объявляет — const bool bIsLastFilter = CurrentProgress.CurrentFilterIndex == ObservedSteps.Num() - 1;
492 Вызывает ParallelFor( NumberOfValidObjects, [this, bIsLastFilter](int32 Index) { UObject* Object = ObjectsBuffer[Index]; if ( TSharedRef<FDataprepPreviewProcessingResult>* ResultPtr = PreviewResult.Find( Object ) ) { FDataprepPreviewProcessingResult& Result = ResultPtr->Get(); Result.CurrentProcessingIndex = CurrentProgress.CurrentFilterIndex; FDataprepSelectionInfo& FilterResult = FilterResultsBuffer[Index]; if ( FilterResult.bHasPassFilter ) { if ( bIsLastFilter ) { Result.Status = EDataprepPreviewStatus::Pass; if ( FilterResult.bWasDataFetchedAndCached ) { Result.FetchedData = MoveTemp( FilterResult.FetchedData ); } } } else { Result.Status = EDataprepPreviewStatus::Failed; if ( FilterResult.bWasDataFetchedAndCached && bIsLastFilter ) { Result.FetchedData = MoveTemp( FilterResult.FetchedData ); } } FilterResult.bHasPassFilter = false; } })
```

<a id="sym-189047"></a>

## FDataprepPreviewSystem::PopulateResultFromFilter::__anon11c9aa3d0202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 493 · function

```
FDataprepPreviewSystem::PopulateResultFromFilter::__anon11c9aa3d0202(int32 Index)
```

Лямбда AST · строки 493–523

```
492 Захват лямбды — [this, bIsLastFilter]
494 Объявляет — UObject* Object = ObjectsBuffer[Index];
495 Если ( TSharedRef<FDataprepPreviewProcessingResult>* ResultPtr = PreviewResult.Find( Object ) )
497   Объявляет — FDataprepPreviewProcessingResult& Result = ResultPtr->Get();
498   Записывает в Result.CurrentProcessingIndex значение CurrentProgress.CurrentFilterIndex
499   Объявляет — FDataprepSelectionInfo& FilterResult = FilterResultsBuffer[Index];
500   Если ( FilterResult.bHasPassFilter )
502     Если ( bIsLastFilter )
504       Записывает в Result.Status значение EDataprepPreviewStatus::Pass
505       Если ( FilterResult.bWasDataFetchedAndCached )
507         Записывает в Result.FetchedData значение MoveTemp( FilterResult.FetchedData )
511   Иначе
513     Записывает в Result.Status значение EDataprepPreviewStatus::Failed
514     Если ( FilterResult.bWasDataFetchedAndCached && bIsLastFilter )
516       Записывает в Result.FetchedData значение MoveTemp( FilterResult.FetchedData )
520   Записывает в FilterResult.bHasPassFilter значение false
```

<a id="sym-189048"></a>

## FDataprepPreviewSystem::StopTrackingObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 526 · function

```
void FDataprepPreviewSystem::StopTrackingObservedObjects()
```

AST · строки 526–540

```
528 Если ( ObservedActionAsset )
530   Вызывает ObservedActionAsset->GetOnStepsOrderChanged().Remove( OnActionStepOrderChangedHandle )
533 Перебор — for ( auto& Pair : ObservedOnPostEdit )
535   Если ( Pair.Key )
537     Вызывает Pair.Key->GetOnPostEdit().Remove( Pair.Value )
```

<a id="sym-189049"></a>

## FDataprepPreviewSystem::OnObservedObjectPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 542 · function

```
void FDataprepPreviewSystem::OnObservedObjectPostEdit(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

Передаёт управление RestartProcessing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает RestartProcessing()
```

<a id="sym-189050"></a>

## FDataprepPreviewSystem::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 548 · function

```
void FDataprepPreviewSystem::Tick(float DeltaTime)
```

AST · строки 548–557

```
550 Вызывает IncrementalProcess()
552 Если ( CurrentProgress.CurrentFilterIndex >= ObservedSteps.Num() )
554   Записывает в bIsProcessing значение false
555   Вызывает OnPreviewIsDoneProcessing.Broadcast()
```

<a id="sym-189051"></a>

## FDataprepPreviewSystem::GetStatId

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.cpp, строка 559 · function

```
TStatId FDataprepPreviewSystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FDataprepPreviewSystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FDataprepPreviewSystem, STATGROUP_Tickables)
```

<a id="sym-189052"></a>

## FDataprepPreviewProcessingResult::FDataprepPreviewProcessingResult

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 36 · function

```
FDataprepPreviewProcessingResult::FDataprepPreviewProcessingResult()
```

AST · строки 36–40

```
37 Инициализирует — : Status( EDataprepPreviewStatus::BeingProcessed ) , CurrentProcessingIndex( 0 ) , FetchedData()
40 Пустое тело функции.
```

<a id="sym-189053"></a>

## FDataprepPreviewProcessingResult::CompareFetchedDataTo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 42 · prototype

```
EDataprepPreviewResultComparison FDataprepPreviewProcessingResult::CompareFetchedDataTo(const FDataprepPreviewProcessingResult & Other)
```

[Разбор связанной реализации](symbols-0190.md#sym-189029)

<a id="sym-189054"></a>

## FDataprepPreviewProcessingResult::GetFetchedDataAsText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 44 · prototype

```
FText FDataprepPreviewProcessingResult::GetFetchedDataAsText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189030)

<a id="sym-189055"></a>

## FDataprepPreviewProcessingResult::PopulateSearchStringFromFetchedData

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 46 · prototype

```
void FDataprepPreviewProcessingResult::PopulateSearchStringFromFetchedData(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189031)

<a id="sym-189056"></a>

## FDataprepPreviewSystem::FDataprepPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 59 · prototype

```
FDataprepPreviewSystem::FDataprepPreviewSystem()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-189057"></a>

## FDataprepPreviewSystem::~FDataprepPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 60 · prototype

```
FDataprepPreviewSystem::~FDataprepPreviewSystem()
```

[Разбор связанной реализации](symbols-0190.md#sym-189032)

<a id="sym-189058"></a>

## FDataprepPreviewSystem::FDataprepPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 62 · prototype

```
FDataprepPreviewSystem::FDataprepPreviewSystem(const FDataprepPreviewSystem &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-189059"></a>

## FDataprepPreviewSystem::FDataprepPreviewSystem

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 63 · prototype

```
FDataprepPreviewSystem::FDataprepPreviewSystem(FDataprepPreviewSystem &&)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-189060"></a>

## FDataprepPreviewSystem::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 64 · prototype

```
FDataprepPreviewSystem & FDataprepPreviewSystem::operator =(const FDataprepPreviewSystem &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-189061"></a>

## FDataprepPreviewSystem::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 65 · prototype

```
FDataprepPreviewSystem & FDataprepPreviewSystem::operator =(FDataprepPreviewSystem &&)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-189062"></a>

## FDataprepPreviewSystem::UpdateDataToProcess

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 68 · prototype

```
void FDataprepPreviewSystem::UpdateDataToProcess(const TArrayView<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189033)

Комментарий исходника

```
Update the data to process
```

<a id="sym-189063"></a>

## FDataprepPreviewSystem::SetObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 70 · prototype

```
void FDataprepPreviewSystem::SetObservedObjects(const TArrayView<UDataprepParameterizableObject * > & Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189034)

<a id="sym-189064"></a>

## FDataprepPreviewSystem::HasObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 72 · function

```
bool FDataprepPreviewSystem::HasObservedObjects() const
```

AST · строки 72–72

```
72 Возвращает ObservedSteps.Num() > 0
```

<a id="sym-189065"></a>

## FDataprepPreviewSystem::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 75 · prototype

```
void FDataprepPreviewSystem::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189036)

Комментарий исходника

```
Begin FGCObject interface
```

<a id="sym-189066"></a>

## FDataprepPreviewSystem::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 76 · function

```
FString FDataprepPreviewSystem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDataprepPreviewSystem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает TEXT("FDataprepPreviewSystem")
```

<a id="sym-189067"></a>

## FDataprepPreviewSystem::GetPreviewDataForObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 82 · prototype

```
TSharedPtr<FDataprepPreviewProcessingResult> FDataprepPreviewSystem::GetPreviewDataForObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189037)

<a id="sym-189068"></a>

## FDataprepPreviewSystem::RestartProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 85 · prototype

```
void FDataprepPreviewSystem::RestartProcessing()
```

[Разбор связанной реализации](symbols-0190.md#sym-189039)

Комментарий исходника

```
Reset the processing from the start
```

<a id="sym-189069"></a>

## FDataprepPreviewSystem::ClearProcessing

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 88 · prototype

```
void FDataprepPreviewSystem::ClearProcessing()
```

[Разбор связанной реализации](symbols-0190.md#sym-189040)

Комментарий исходника

```
Cancel any ongoing processing
```

<a id="sym-189070"></a>

## FDataprepPreviewSystem::HasAnObjectObserved

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 90 · prototype

```
bool FDataprepPreviewSystem::HasAnObjectObserved(const TArrayView<UDataprepParameterizableObject * > & StepObjects) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189041)

<a id="sym-189071"></a>

## FDataprepPreviewSystem::IsObservingStepObject

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 93 · prototype

```
bool FDataprepPreviewSystem::IsObservingStepObject(const UDataprepParameterizableObject * StepObject) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189042)

Комментарий исходника

```
Is the preview system observing the object
```

<a id="sym-189072"></a>

## FDataprepPreviewSystem::GetObservedStepsCount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 96 · function

```
int32 FDataprepPreviewSystem::GetObservedStepsCount() const
```

Возвращает результат ObservedSteps.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает ObservedSteps.Num()
```

<a id="sym-189073"></a>

## FDataprepPreviewSystem::EnsureValidityOfTheObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 102 · prototype

```
void FDataprepPreviewSystem::EnsureValidityOfTheObservedObjects()
```

[Разбор связанной реализации](symbols-0190.md#sym-189043)

Комментарий исходника

```
Check if the observed object are valid and also check if the observed object are in the right order
If an observed object is invalid clear the preview
```

<a id="sym-189074"></a>

## FDataprepPreviewSystem::DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 105 · function

```
FDataprepPreviewSystem::DECLARE_EVENT(FDataprepPreviewSystem,FOnPreviewIsDoneProcessing)
```

Границы Ctags · строки 105–106

```
106 Возвращает OnPreviewIsDoneProcessing
```

<a id="sym-189075"></a>

## FDataprepPreviewSystem::IncrementalProcess

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 110 · prototype

```
void FDataprepPreviewSystem::IncrementalProcess()
```

[Разбор связанной реализации](symbols-0190.md#sym-189038)

<a id="sym-189076"></a>

## FDataprepPreviewSystem::FillObjectsBuffer

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 117 · prototype

```
int32 FDataprepPreviewSystem::FillObjectsBuffer(int32 MaximunNumberOfObject)
```

[Разбор связанной реализации](symbols-0190.md#sym-189044)

Комментарий исходника

```
Fill the object buffer from the current iterator and update the current progress
@param MaximunNumberOfObject Useful if we don't want to fill all the buffer
@return the number of object inserted into the buffer
```

<a id="sym-189077"></a>

## FDataprepPreviewSystem::PrepareFilterBuffers

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 122 · prototype

```
void FDataprepPreviewSystem::PrepareFilterBuffers(int32 DesiredSize)
```

[Разбор связанной реализации](symbols-0190.md#sym-189045)

Комментарий исходника

```
Ensure that buffer are of the proper size
```

<a id="sym-189078"></a>

## FDataprepPreviewSystem::PopulateResultFromFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 128 · prototype

```
void FDataprepPreviewSystem::PopulateResultFromFilter(int32 NumberOfValidObjects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189046)

Комментарий исходника

```
Migrate the result of the filter from the buffer to the preview result map
@param NumberOfValidObjects Allow to stop before the end of the buffer it wasn't fully use
```

<a id="sym-189079"></a>

## FDataprepPreviewSystem::StopTrackingObservedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 130 · prototype

```
void FDataprepPreviewSystem::StopTrackingObservedObjects()
```

[Разбор связанной реализации](symbols-0190.md#sym-189048)

<a id="sym-189080"></a>

## FDataprepPreviewSystem::OnObservedObjectPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 132 · prototype

```
void FDataprepPreviewSystem::OnObservedObjectPostEdit(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189049)

<a id="sym-189081"></a>

## FDataprepPreviewSystem::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 137 · prototype

```
void FDataprepPreviewSystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189050)

Комментарий исходника

```
Begin FTickableObjectBase interface
```

<a id="sym-189082"></a>

## FDataprepPreviewSystem::IsTickable

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 138 · function

```
bool FDataprepPreviewSystem::IsTickable() const
```

AST · строки 138–138

```
138 Возвращает bIsProcessing
```

<a id="sym-189083"></a>

## FDataprepPreviewSystem::GetStatId

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/PreviewSystem/DataprepPreviewSystem.h, строка 139 · prototype

```
TStatId FDataprepPreviewSystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189051)

<a id="sym-189084"></a>

## FDataprepAllMenuActionCollectorUtils::AddRootCategoryToActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepAllMenuActionCollector.cpp, строка 12 · function

```
void FDataprepAllMenuActionCollectorUtils::AddRootCategoryToActions(TArray<TSharedPtr<FDataprepSchemaAction>> Actions,const FText & Category)
```

AST · строки 12–21

```
14 Перебор — for ( TSharedPtr<FDataprepSchemaAction> Action : Actions )
16   Если ( Action )
18     Вызывает Action->CosmeticUpdateCategory( FText::FromString( Category.ToString() + TEXT("|") + Action->GetCategory().ToString() ) )
```

<a id="sym-189085"></a>

## FDataprepAllMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepAllMenuActionCollector.cpp, строка 24 · function

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepAllMenuActionCollector::CollectActions()
```

AST · строки 24–38

```
26 Объявляет — FDataprepFilterMenuActionCollector FilterCollector;
27 Записывает в FilterCollector.GroupingPriority значение 1
28 Объявляет — FDataprepSelectionTransformMenuActionCollector SelectionTransformCollector;
29 Объявляет — TArray< TSharedPtr< FDataprepSchemaAction > > Actions;
30 Вызывает Actions.Append( FilterCollector.CollectActions() )
31 Вызывает Actions.Append( SelectionTransformCollector.CollectActions() )
33 Объявляет — FDataprepOperationMenuActionCollector OperationCollector;
34 Объявляет — TArray< TSharedPtr< FDataprepSchemaAction > > OperationActions = OperationCollector.CollectActions();
35 Вызывает Actions.Append( MoveTemp( OperationActions ) )
37 Возвращает Actions
```

<a id="sym-189086"></a>

## FDataprepAllMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepAllMenuActionCollector.cpp, строка 40 · function

```
bool FDataprepAllMenuActionCollector::ShouldAutoExpand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–43

```
42 Возвращает false
```

<a id="sym-189087"></a>

## FDataprepAllMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepAllMenuActionCollector.h, строка 16 · prototype

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepAllMenuActionCollector::CollectActions()
```

[Разбор связанной реализации](symbols-0190.md#sym-189085)

<a id="sym-189088"></a>

## FDataprepAllMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepAllMenuActionCollector.h, строка 17 · prototype

```
bool FDataprepAllMenuActionCollector::ShouldAutoExpand()
```

[Разбор связанной реализации](symbols-0190.md#sym-189086)

<a id="sym-189089"></a>

## FDataprepDragDropOp::FDataprepDragDropOp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 24 · function

```
FDataprepDragDropOp::FDataprepDragDropOp()
```

AST · строки 24–30

```
25 Инициализирует — : FGraphEditorDragDropAction() , HoveredDataprepActionContext()
28 Записывает в bDropTargetValid значение false
29 Записывает в bDropTargetItself значение false
```

<a id="sym-189090"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 32 · function

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(TSharedRef<FDataprepSchemaAction> InAction)
```

AST · строки 32–38

```
34 Объявляет — TSharedRef< FDataprepDragDropOp > DragDrop = MakeShared< FDataprepDragDropOp >();
35 Вызывает DragDrop->DataprepGraphOperation.BindSP( InAction, &FDataprepSchemaAction::ExecuteAction )
36 Вызывает DragDrop->Construct()
37 Возвращает DragDrop
```

<a id="sym-189091"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 40 · function

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(FDataprepGraphOperation && DataprepGraphOperation)
```

AST · строки 40–46

```
42 Объявляет — TSharedRef< FDataprepDragDropOp > DragDrop = MakeShared< FDataprepDragDropOp >();
43 Записывает в DragDrop->DataprepGraphOperation значение MoveTemp( DataprepGraphOperation )
44 Вызывает DragDrop->Construct()
45 Возвращает DragDrop
```

<a id="sym-189092"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 48 · function

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(const TSharedRef<SDataprepGraphTrackNode> & InTrackNode,const TSharedRef<SDataprepGraphActionStepNode> & InDraggedNode)
```

AST · строки 48–65

```
50 Объявляет — TSharedRef<FDataprepDragDropOp> Operation = MakeShareable(new FDataprepDragDropOp);
52 Записывает в Operation->TrackNodePtr значение InTrackNode
53 Вызывает Operation->DraggedNodeWidgets.Add(InDraggedNode)
54 Если (UDataprepGraphActionStepNode* ActionStepNode = Cast<UDataprepGraphActionStepNode>(InDraggedNode->GetNodeObj()))
56   Вызывает Operation->DraggedSteps.Emplace(ActionStepNode->GetDataprepActionAsset(), ActionStepNode->GetStepIndex(), ActionStepNode->GetDataprepActionStep() )
60 Записывает в Operation->DecoratorAdjust значение FSlateApplication::Get().GetCursorSize()
62 Вызывает Operation->Construct()
64 Возвращает Operation
```

<a id="sym-189093"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 67 · function

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(UDataprepActionStep * InActionStep)
```

AST · строки 67–82

```
69 Объявляет — TSharedRef<FDataprepDragDropOp> Operation = MakeShareable(new FDataprepDragDropOp);
71 Если (InActionStep != nullptr)
73   Вызывает Operation->DraggedSteps.Emplace(nullptr, INDEX_NONE, InActionStep )
76   Записывает в Operation->DecoratorAdjust значение FSlateApplication::Get().GetCursorSize()
78   Вызывает Operation->Construct()
81 Возвращает Operation
```

<a id="sym-189094"></a>

## FDataprepDragDropOp::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 84 · function

```
void FDataprepDragDropOp::Construct()
```

AST · строки 84–88

```
86 Вызывает FGraphEditorDragDropAction::Construct()
87 Вызывает CursorDecoratorWindow->SetOpacity(0.9f)
```

<a id="sym-189095"></a>

## FDataprepDragDropOp::HoverTargetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 90 · function

```
void FDataprepDragDropOp::HoverTargetChanged()
```

AST · строки 90–143

```
92 Объявляет — FText DrapDropText;
94 Записывает в bDropTargetItself значение false
96 Если (DraggedNodeWidgets.Num() > 0)
98   Вызывает HoverTargetChangedWithNodes()
99   Завершает вызов без значения
102 Если ( HoveredDataprepActionContext )
104   Записывает в bDropTargetValid значение true
105   Записывает в DrapDropText значение LOCTEXT("TargetIsDataprepActionContext", "Add a Step to Dataprep Action")
107 Иначе
107   Если (Cast<UDataprepGraphActionStepNode>(GetHoveredNode()) != nullptr)
109     Записывает в bDropTargetValid значение true
110     Записывает в DrapDropText значение LOCTEXT("CopyDataprepActionStepNode", "Add/Insert step to location")
112   Иначе
112     Если (Cast<UDataprepGraphActionNode>(GetHoveredNode()) != nullptr)
114       Записывает в bDropTargetValid значение true
115       Записывает в DrapDropText значение LOCTEXT("CopyDataprepActionAssetNode", "Add/Insert step to location")
117     Иначе
117       Если (Cast<UDataprepGraphRecipeNode>(GetHoveredNode()) != nullptr)
119         Записывает в bDropTargetValid значение true
120         Записывает в DrapDropText значение LOCTEXT("InsertDataprepActionAssetNode", "Insert action to location")
122       Иначе
122         Если ( UEdGraph* EdGraph = GetHoveredGraph() )
124           Если ( const UEdGraphSchema_K2* GraphSchema_k2 = Cast<UEdGraphSchema_K2>( EdGraph->GetSchema() ) )
126             Записывает в bDropTargetValid значение true
127             Записывает в DrapDropText значение LOCTEXT("TargetIsBlueprintGraph", "Add a Dataprep Action")
129           Иначе
131             Записывает в bDropTargetValid значение false
132             Записывает в DrapDropText значение LOCTEXT("TargetGraphIsInvalid", "Can only be drop on a blueprint graph")
135         Иначе
137           Записывает в bDropTargetValid значение false
138           Записывает в DrapDropText значение FText::FromString( TEXT("Can't drop here") )
141 Объявляет — const FSlateBrush* Symbol = bDropTargetValid ? FAppStyle::GetBrush( TEXT("Graph.ConnectorFeedback.OK") ) : FAppStyle::GetBrush( TEXT("Graph.ConnectorFeedback.Error") );
142 Вызывает SetSimpleFeedbackMessage( Symbol, FLinearColor::White, DrapDropText )
```

<a id="sym-189096"></a>

## FDataprepDragDropOp::OnDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 145 · function

```
void FDataprepDragDropOp::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 145–159

```
147 Объявляет — FVector2D TargetPosition = DragDropEvent.GetScreenSpacePosition();
150 Вызывает CursorDecoratorWindow->MoveWindowTo(TargetPosition + DecoratorAdjust)
153 Если (SDataprepGraphTrackNode* TrackNode = TrackNodePtr.Pin().Get())
155   Вызывает TrackNode->RequestViewportPan(TargetPosition)
158 Вызывает Super::OnDragged(DragDropEvent)
```

<a id="sym-189097"></a>

## FDataprepDragDropOp::GetIconVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 161 · function

```
EVisibility FDataprepDragDropOp::GetIconVisible() const
```

AST · строки 161–167

```
163 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
164 Объявляет — const bool bCopyRequested = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
166 Возвращает bDropTargetValid || bCopyRequested ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189098"></a>

## FDataprepDragDropOp::GetErrorIconVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 169 · function

```
EVisibility FDataprepDragDropOp::GetErrorIconVisible() const
```

AST · строки 169–175

```
171 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
172 Объявляет — const bool bCopyRequested = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
174 Возвращает bDropTargetValid || bCopyRequested ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-189099"></a>

## FDataprepDragDropOp::DroppedOnNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 177 · function

```
FReply FDataprepDragDropOp::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 177–189

```
179 Если (UDataprepGraphActionStepNode* ActionStepNode = Cast<UDataprepGraphActionStepNode>(GetHoveredNode()))
181   Возвращает DoDropOnActionStep(ActionStepNode)
183 Иначе
183   Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(GetHoveredNode()))
185     Возвращает DoDropOnActionAsset(ActionNode)
188 Возвращает FReply::Unhandled()
```

<a id="sym-189100"></a>

## FDataprepDragDropOp::GetDropTargetNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 191 · function

```
UDataprepGraphActionStepNode * FDataprepDragDropOp::GetDropTargetNode() const
```

AST · строки 191–194

```
193 Возвращает Cast<UDataprepGraphActionStepNode>(GetHoveredNode())
```

<a id="sym-189101"></a>

## FDataprepDragDropOp::SetHoveredDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 196 · function

```
void FDataprepDragDropOp::SetHoveredDataprepActionContext(TOptional<FDataprepSchemaActionContext> Context)
```

AST · строки 196–203

```
198 Если ( HoveredDataprepActionContext != Context )
200   Записывает в HoveredDataprepActionContext значение Context
201   Вызывает HoverTargetChanged()
```

<a id="sym-189102"></a>

## FDataprepDragDropOp::DroppedOnDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 205 · function

```
FReply FDataprepDragDropOp::DroppedOnDataprepActionContext(const FDataprepSchemaActionContext & Context)
```

AST · строки 205–222

```
207 Если ( DataprepPreDropConfirmation.IsBound() )
209   Объявляет — TFunction<void ()> OnConfirmation( [Operation = StaticCastSharedRef<FDataprepDragDropOp>(AsShared()), Context = FDataprepSchemaActionContext(Context)] () { Operation->DoDropOnDataprepActionContext( Context ); } );
214   Вызывает DataprepPreDropConfirmation.Execute( Context, OnConfirmation )
216 Иначе
218   Вызывает DoDropOnDataprepActionContext( Context )
221 Возвращает FReply::Handled()
```

<a id="sym-189103"></a>

## FDataprepDragDropOp::DroppedOnDataprepActionContext::__anon8dcaf9e30102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 210 · function

```
FDataprepDragDropOp::DroppedOnDataprepActionContext::__anon8dcaf9e30102()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [Operation = StaticCastSharedRef<FDataprepDragDropOp>(AsShared()), Context = FDataprepSchemaActionContext(Context)]
211 Вызывает Operation->DoDropOnDataprepActionContext( Context )
```

<a id="sym-189104"></a>

## FDataprepDragDropOp::HoverTargetChangedWithNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 224 · function

```
void FDataprepDragDropOp::HoverTargetChangedWithNodes()
```

AST · строки 224–275

```
226 Записывает в bDropTargetItself значение DraggedNodeWidgets[0]->GetNodeObj() == GetHoveredNode()
227 Записывает в bDropTargetValid значение GetHoveredNode() && !bDropTargetItself
229 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush( TEXT("Graph.ConnectorFeedback.OK") );
231 Объявляет — TAttribute<FText> MessageText = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(this, &FDataprepDragDropOp::GetMessageText));
233 Объявляет — TSharedRef<SVerticalBox> FeedbackBox = SNew(SVerticalBox);
235 Операция — FeedbackBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Visibility(EVisibility::Visible) .Image( TAttribute<const FSlateBrush*>::Create(TAttribute<const FSlateBrush*>::FGetter::CreateSP(this, &FDataprepDragDropOp::GetIcon)) ) .ColorAndOpacity( FLinearColor::White ) ] ] +SHorizontalBox::Slot() .AutoWidth() .Padding(3.0f) .MaxWidth(500) .VAlign(VAlign_Center) [ SNew(STextBlock) .WrapTextAt( 480 ) .Text( MessageText ) ] ]
265 Цикл — for (int32 i=0; i < DraggedNodeWidgets.Num(); i++)
267   Операция — FeedbackBox->AddSlot() .AutoHeight() [ DraggedNodeWidgets[i]->GetStepTitleWidget().ToSharedRef() ]
274 Вызывает SetFeedbackMessage(FeedbackBox)
```

<a id="sym-189105"></a>

## FDataprepDragDropOp::GetMessageText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 277 · function

```
FText FDataprepDragDropOp::GetMessageText()
```

AST · строки 277–310

```
279 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
280 Объявляет — const bool bCopyRequested = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
282 Если (bDropTargetValid || bCopyRequested)
284   Если (UEdGraphNode* CurrentHoveredNode = GetHoveredNode())
286     Если (CurrentHoveredNode->IsA<UDataprepGraphActionStepNode>() || CurrentHoveredNode->IsA<UDataprepGraphActionNode>())
288       Записывает в LastMessageText значение bCopyRequested ? LOCTEXT("DataprepActionStepNode_Copy", "Copy step to location") : LOCTEXT("DataprepActionStepNode_Move", "Move step to location")
290     Иначе
290       Если (CurrentHoveredNode->IsA<UDataprepGraphRecipeNode>())
292         Записывает в LastMessageText значение LOCTEXT("DataprepActionAssetNode_Insert", "Insert action to location")
295   Иначе
297     Записывает в LastMessageText значение LOCTEXT("DataprepActionStepNode_NotImplemented", "Operation not allowed")
300 Иначе
300   Если (GetHoveredNode() != nullptr)
302     Записывает в LastMessageText значение LOCTEXT("DataprepActionStepNode_Move", "Move step to location")
304   Иначе
306     Записывает в LastMessageText значение LOCTEXT("DataprepActionStepNode_NotImplemented", "Operation not allowed")
309 Возвращает LastMessageText
```

<a id="sym-189106"></a>

## FDataprepDragDropOp::GetIcon

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 312 · function

```
const FSlateBrush * FDataprepDragDropOp::GetIcon() const
```

AST · строки 312–323

```
314 Объявляет — static const FSlateBrush* IconOK = FAppStyle::GetBrush( TEXT("Graph.ConnectorFeedback.OK") );
315 Объявляет — static const FSlateBrush* IconError = FAppStyle::GetBrush( TEXT("Graph.ConnectorFeedback.Error") );
317 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
318 Объявляет — const bool bCopyRequested = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
320 Возвращает bDropTargetValid || (GetHoveredNode() != nullptr && bCopyRequested) ? IconOK : (bDropTargetItself ? nullptr : IconError)
```

<a id="sym-189107"></a>

## FDataprepDragDropOp::SetPreDropConfirmation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 325 · function

```
void FDataprepDragDropOp::SetPreDropConfirmation(FDataprepPreDropConfirmation && Confirmation)
```

AST · строки 325–328

```
327 Записывает в DataprepPreDropConfirmation значение MoveTemp( Confirmation )
```

<a id="sym-189108"></a>

## FDataprepDragDropOp::DoDropOnDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 330 · function

```
bool FDataprepDragDropOp::DoDropOnDataprepActionContext(const FDataprepSchemaActionContext & Context)
```

AST · строки 330–343

```
332 Если ( DataprepGraphOperation.IsBound() )
334   Объявляет — FScopedTransaction Transaction( LOCTEXT("AddStep", "Add a Step to a Dataprep Action") );
335   Объявляет — bool bDidModification = DataprepGraphOperation.Execute( Context );
336   Если ( !bDidModification )
338     Вызывает Transaction.Cancel()
340   Возвращает bDidModification
342 Возвращает false
```

<a id="sym-189109"></a>

## FDataprepDragDropOp::DoDropOnActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 345 · function

```
FReply FDataprepDragDropOp::DoDropOnActionStep(UDataprepGraphActionStepNode * TargetActionStepNode)
```

AST · строки 345–422

```
347 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
348 Объявляет — bool bCopyRequested = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
350 Если (!bDropTargetValid && !bCopyRequested)
352   Возвращает FReply::Unhandled().EndDragDrop()
355 Объявляет — UDataprepActionAsset* TargetActionAsset = TargetActionStepNode->GetDataprepActionAsset();
356 Вызывает ensure(TargetActionAsset)
358 Если (DraggedSteps.Num() > 0)
360   Перебор — for(FDraggedStepEntry& DraggedStepEntry : DraggedSteps)
362     Если (DraggedStepEntry.Get<0>().IsValid() || DraggedStepEntry.Get<2>().IsValid())
364       Объявляет — FScopedTransaction Transaction( LOCTEXT("DropOnActionStep", "Copy/Move Dataprep Action Step") );
365       Объявляет — bool bTransactionSuccessful = true;
368       Если (!DraggedStepEntry.Get<0>().IsValid())
370         Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->InsertStep( DraggedStepEntry.Get<2>().Get(), TargetActionStepNode->GetStepIndex() )
373       Иначе
375         Объявляет — UDataprepActionAsset* SourceActionAsset = DraggedStepEntry.Get<0>().Get();
376         Вызывает check(SourceActionAsset)
378         Объявляет — int32 StepIndex = DraggedStepEntry.Get<1>();
379         Вызывает check(StepIndex != INDEX_NONE)
382         Объявляет — TStrongObjectPtr<UDataprepActionStep> SourceActionStepPtr = TStrongObjectPtr<UDataprepActionStep>( SourceActionAsset->GetStep(StepIndex).Get() );
383         Вызывает check(SourceActionStepPtr.IsValid())
386         Если ( TargetActionAsset != SourceActionAsset)
388           Если (!bCopyRequested)
390             Объявляет — int32 ActionIndex = INDEX_NONE;
391             Обновляет bTransactionSuccessful операцией &= с FDataprepCoreUtils::RemoveStep(SourceActionAsset, StepIndex, ActionIndex, false)
394           Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->InsertStep( SourceActionStepPtr.Get(), TargetActionStepNode->GetStepIndex() )
396         Иначе
396           Если (bCopyRequested)
398             Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->InsertStep( SourceActionStepPtr.Get(), TargetActionStepNode->GetStepIndex() )
400           Иначе
402             Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->MoveStep( StepIndex, TargetActionStepNode->GetStepIndex() )
406       Если (!bTransactionSuccessful)
408         Вызывает Transaction.Cancel()
413   Вызывает DraggedNodeWidgets.Reset()
414   Вызывает DraggedSteps.Reset()
416 Иначе
418   Вызывает DropStepFromPanel(TargetActionAsset, TargetActionStepNode->GetStepIndex())
421 Возвращает FReply::Handled().EndDragDrop()
```

<a id="sym-189110"></a>

## FDataprepDragDropOp::DropStepFromPanel

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 424 · function

```
void FDataprepDragDropOp::DropStepFromPanel(UDataprepActionAsset * TargetActionAsset,int32 InsertIndex)
```

AST · строки 424–436

```
426 Объявляет — FScopedTransaction Transaction( LOCTEXT("AddStepToAction", "Add/Insert Dataprep Action Step") );
428 Объявляет — FDataprepSchemaActionContext Context;
429 Записывает в Context.DataprepActionPtr значение TargetActionAsset
430 Записывает в Context.StepIndex значение InsertIndex
432 Если ( !DataprepGraphOperation.Execute( Context ) )
434   Вызывает Transaction.Cancel()
```

<a id="sym-189111"></a>

## FDataprepDragDropOp::DoDropOnTrack

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 438 · function

```
FReply FDataprepDragDropOp::DoDropOnTrack(UDataprepAsset * TargetDataprepAsset,int32 InsertIndex)
```

AST · строки 438–554

```
440 Если (Cast<UDataprepGraphRecipeNode>(GetHoveredNode()) == nullptr)
442   Возвращает FReply::Handled().EndDragDrop()
445 Объявляет — int32 ActionInsertIndex = TrackNodePtr.Pin()->GetActionIndex(InsertIndex);
447 Если (DraggedNodeWidgets.Num() > 0)
449   Объявляет — TSharedPtr<SDataprepGraphActionNode> ParentNodePtr = DraggedNodeWidgets[0]->GetParentNode().Pin();
450   Если (ParentNodePtr.IsValid() && ParentNodePtr->GetExecutionOrder() < InsertIndex)
452     Записывает в ActionInsertIndex значение TrackNodePtr.Pin()->GetActionIndex(InsertIndex + 1)
456 Если (DraggedSteps.Num() > 0)
458   Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
459   Объявляет — bool bCopySteps = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
461   Объявляет — TArray<const UDataprepActionStep*> Steps;
462   Вызывает Steps.Reserve(DraggedSteps.Num())
464   Объявляет — TArray<TStrongObjectPtr<UDataprepActionStep>> StepsStrongPtr;
465   Вызывает StepsStrongPtr.Reserve(DraggedSteps.Num())
467   Объявляет — TMap<UDataprepActionAsset*, TArray<int32>> ActionAssetMap;
469   Перебор — for(FDraggedStepEntry& DraggedStepEntry : DraggedSteps)
471     Если (DraggedStepEntry.Get<2>().IsValid())
473       Вызывает Steps.Add(DraggedStepEntry.Get<2>().Get())
476       Если (!bCopySteps)
478         Вызывает StepsStrongPtr.Emplace(DraggedStepEntry.Get<2>().Get())
479         Вызывает ActionAssetMap.FindOrAdd(DraggedStepEntry.Get<0>().Get()).Add(DraggedStepEntry.Get<1>())
484   Если (Steps.Num() > 0)
486     Объявляет — FScopedTransaction Transaction( LOCTEXT("DropOnTrack", "Add Dataprep Action") );
487     Объявляет — bool bTransactionSuccessful = true;
489     Если (!bCopySteps)
491       Объявляет — int32 ActionIndex;
492       Перебор — for(TPair<UDataprepActionAsset*, TArray<int32>>& Entry : ActionAssetMap)
494         Если (Entry.Key)
496           Обновляет bTransactionSuccessful операцией &= с FDataprepCoreUtils::RemoveSteps(Entry.Key, Entry.Value, ActionIndex, false)
501     Если (ActionInsertIndex >= 0 && ActionInsertIndex < TargetDataprepAsset->GetActionCount())
503       Вызывает TargetDataprepAsset->InsertAction(Steps, ActionInsertIndex)
505     Иначе
507       Вызывает TargetDataprepAsset->AddAction(Steps)
511   Вызывает DraggedNodeWidgets.Reset()
512   Вызывает DraggedSteps.Reset()
514 Иначе
516   Объявляет — FScopedTransaction Transaction( LOCTEXT("AddNodeFromStep", "Add Dataprep Action Node from Step") );
518   Объявляет — bool bTransactionSuccessful = false;
520   Объявляет — UDataprepActionAsset* Action = nullptr;
522   Если (ActionInsertIndex >= 0 && ActionInsertIndex < TargetDataprepAsset->GetActionCount())
524     Записывает в bTransactionSuccessful значение TargetDataprepAsset->InsertAction(ActionInsertIndex)
525     Записывает в Action значение TargetDataprepAsset->GetAction(ActionInsertIndex)
527   Иначе
529     Записывает в ActionInsertIndex значение TargetDataprepAsset->AddAction()
530     Записывает в Action значение TargetDataprepAsset->GetAction(ActionInsertIndex)
532     Записывает в bTransactionSuccessful значение ActionInsertIndex != INDEX_NONE
535   Если ( !bTransactionSuccessful )
537     Вызывает Transaction.Cancel()
538     Возвращает FReply::Unhandled()
541   Объявляет — FDataprepSchemaActionContext Context;
542   Записывает в Context.DataprepActionPtr значение Action
544   Записывает в bTransactionSuccessful значение DataprepGraphOperation.Execute( Context )
546   Если ( !bTransactionSuccessful )
548     Вызывает TargetDataprepAsset->RemoveAction(ActionInsertIndex)
549     Вызывает Transaction.Cancel()
553 Возвращает FReply::Handled()
```

<a id="sym-189112"></a>

## FDataprepDragDropOp::DoDropOnActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.cpp, строка 556 · function

```
FReply FDataprepDragDropOp::DoDropOnActionAsset(UDataprepGraphActionNode * TargetActionAssetNode)
```

AST · строки 556–627

```
558 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
559 Объявляет — bool bCopyRequested = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
561 Объявляет — UDataprepActionAsset* TargetActionAsset = TargetActionAssetNode->GetDataprepActionAsset();
563 Если (DraggedSteps.Num() > 0)
565   Перебор — for(FDraggedStepEntry& DraggedStepEntry : DraggedSteps)
567     Если (DraggedStepEntry.Get<0>().IsValid() || DraggedStepEntry.Get<2>().IsValid())
569       Объявляет — FScopedTransaction Transaction( LOCTEXT("DropOnActionStep", "Copy/Move Dataprep Action Step") );
570       Объявляет — bool bTransactionSuccessful = true;
573       Если (!DraggedStepEntry.Get<0>().IsValid())
575         Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->AddStep( DraggedStepEntry.Get<2>().Get() ) != INDEX_NONE
578       Иначе
580         Объявляет — UDataprepActionAsset* SourceActionAsset = DraggedStepEntry.Get<0>().Get();
581         Вызывает check(SourceActionAsset)
583         Объявляет — int32 StepIndex = DraggedStepEntry.Get<1>();
584         Вызывает check(StepIndex != INDEX_NONE)
587         Объявляет — TStrongObjectPtr<UDataprepActionStep> SourceActionStepPtr = TStrongObjectPtr<UDataprepActionStep>( SourceActionAsset->GetStep(StepIndex).Get() );
588         Вызывает check(SourceActionStepPtr.IsValid())
591         Если ( TargetActionAsset != SourceActionAsset)
593           Если (!bCopyRequested)
595             Объявляет — int32 ActionIndex = INDEX_NONE;
596             Обновляет bTransactionSuccessful операцией &= с FDataprepCoreUtils::RemoveStep(SourceActionAsset, StepIndex, ActionIndex, false)
599           Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->AddStep( SourceActionStepPtr.Get() ) != INDEX_NONE
601         Иначе
601           Если (bCopyRequested)
603             Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->AddStep( SourceActionStepPtr.Get() ) != INDEX_NONE
605           Иначе
607             Обновляет bTransactionSuccessful операцией &= с TargetActionAsset->MoveStep( StepIndex, TargetActionAsset->GetStepsCount() - 1 )
611       Если (!bTransactionSuccessful)
613         Вызывает Transaction.Cancel()
618 Иначе
620   Вызывает DropStepFromPanel(TargetActionAsset)
623 Вызывает DraggedNodeWidgets.Reset()
624 Вызывает DraggedSteps.Reset()
626 Возвращает FReply::Handled()
```

<a id="sym-189113"></a>

## FDataprepDragDropOp::FDataprepDragDropOp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 33 · prototype

```
FDataprepDragDropOp::FDataprepDragDropOp()
```

[Разбор связанной реализации](symbols-0190.md#sym-189089)

<a id="sym-189114"></a>

## FDataprepDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 35 · prototype

```
FDataprepDragDropOp::DRAG_DROP_OPERATOR_TYPE(FDataprepDragDropOp,FGraphEditorDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-189115"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 38 · prototype

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(FDataprepGraphOperation && GraphOperation)
```

[Разбор связанной реализации](symbols-0190.md#sym-189091)

<a id="sym-189116"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 39 · prototype

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(const TSharedRef<SDataprepGraphTrackNode> & InTrackNode,const TSharedRef<SDataprepGraphActionStepNode> & InDraggedNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189092)

<a id="sym-189117"></a>

## FDataprepDragDropOp::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 40 · prototype

```
TSharedRef<FDataprepDragDropOp> FDataprepDragDropOp::New(UDataprepActionStep * InActionStep)
```

[Разбор связанной реализации](symbols-0190.md#sym-189093)

<a id="sym-189118"></a>

## FDataprepDragDropOp::SetHoveredDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 42 · prototype

```
void FDataprepDragDropOp::SetHoveredDataprepActionContext(TOptional<FDataprepSchemaActionContext> Context)
```

[Разбор связанной реализации](symbols-0190.md#sym-189101)

<a id="sym-189119"></a>

## FDataprepDragDropOp::DroppedOnDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 44 · prototype

```
FReply FDataprepDragDropOp::DroppedOnDataprepActionContext(const FDataprepSchemaActionContext & Context)
```

[Разбор связанной реализации](symbols-0190.md#sym-189102)

<a id="sym-189120"></a>

## FDataprepDragDropOp::HoverTargetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 47 · prototype

```
void FDataprepDragDropOp::HoverTargetChanged()
```

[Разбор связанной реализации](symbols-0190.md#sym-189095)

Комментарий исходника

```
FGraphEditorDragDropAction Interface
```

<a id="sym-189121"></a>

## FDataprepDragDropOp::DroppedOnNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 48 · prototype

```
FReply FDataprepDragDropOp::DroppedOnNode(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0190.md#sym-189099)

<a id="sym-189122"></a>

## FDataprepDragDropOp::OnDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 49 · prototype

```
void FDataprepDragDropOp::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189096)

<a id="sym-189123"></a>

## FDataprepDragDropOp::GetIconVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 50 · prototype

```
EVisibility FDataprepDragDropOp::GetIconVisible() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189097)

<a id="sym-189124"></a>

## FDataprepDragDropOp::GetErrorIconVisible

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 51 · prototype

```
EVisibility FDataprepDragDropOp::GetErrorIconVisible() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189098)

<a id="sym-189125"></a>

## FDataprepDragDropOp::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 52 · prototype

```
void FDataprepDragDropOp::Construct()
```

[Разбор связанной реализации](symbols-0190.md#sym-189094)

<a id="sym-189126"></a>

## FDataprepDragDropOp::DoDropOnTrack

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 61 · prototype

```
FReply FDataprepDragDropOp::DoDropOnTrack(UDataprepAsset * TargetDataprepAsset,int32 InsertIndex)
```

[Разбор связанной реализации](symbols-0190.md#sym-189111)

Комментарий исходника

```
Executes drop on track. A new action will inserted at the specified index.
@param InsertIndex Index at which to insert the new action. The action will be inserted
	  at the end if the index is not a valid one
@return FReply::handled.
```

<a id="sym-189127"></a>

## FDataprepDragDropOp::SetPreDropConfirmation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 64 · prototype

```
void FDataprepDragDropOp::SetPreDropConfirmation(FDataprepPreDropConfirmation && Confirmation)
```

[Разбор связанной реализации](symbols-0190.md#sym-189107)

Комментарий исходника

```
Allow to add an extra step to the drag and drop before doing the dropping
```

<a id="sym-189128"></a>

## FDataprepDragDropOp::GetDropTargetNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 67 · prototype

```
UDataprepGraphActionStepNode * FDataprepDragDropOp::GetDropTargetNode() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189100)

Комментарий исходника

```
Returns action step node targeted for the drop
```

<a id="sym-189129"></a>

## FDataprepDragDropOp::SetTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 69 · function

```
void FDataprepDragDropOp::SetTrackNode(const TSharedPtr<SDataprepGraphTrackNode> & InTrackNodePtr)
```

Выполняет присваивание TrackNodePtr из InTrackNodePtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в TrackNodePtr значение InTrackNodePtr
```

<a id="sym-189130"></a>

## FDataprepDragDropOp::IsValidDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 74 · function

```
bool FDataprepDragDropOp::IsValidDrop()
```

AST · строки 74–74

```
74 Возвращает bDropTargetValid
```

<a id="sym-189131"></a>

## FDataprepDragDropOp::DoDropOnDataprepActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 79 · prototype

```
bool FDataprepDragDropOp::DoDropOnDataprepActionContext(const FDataprepSchemaActionContext & Context)
```

[Разбор связанной реализации](symbols-0190.md#sym-189108)

<a id="sym-189132"></a>

## FDataprepDragDropOp::DoDropOnActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 82 · prototype

```
FReply FDataprepDragDropOp::DoDropOnActionStep(UDataprepGraphActionStepNode * TargetActionStepNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189109)

Комментарий исходника

```
Executes drop on existing action step
```

<a id="sym-189133"></a>

## FDataprepDragDropOp::DoDropOnActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 85 · prototype

```
FReply FDataprepDragDropOp::DoDropOnActionAsset(UDataprepGraphActionNode * TargetActionNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189112)

Комментарий исходника

```
Executes drop on existing action step
```

<a id="sym-189134"></a>

## FDataprepDragDropOp::HoverTargetChangedWithNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 87 · prototype

```
void FDataprepDragDropOp::HoverTargetChangedWithNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189104)

<a id="sym-189135"></a>

## FDataprepDragDropOp::GetMessageText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 95 · prototype

```
FText FDataprepDragDropOp::GetMessageText()
```

[Разбор связанной реализации](symbols-0190.md#sym-189105)

<a id="sym-189136"></a>

## FDataprepDragDropOp::GetIcon

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 97 · prototype

```
const FSlateBrush * FDataprepDragDropOp::GetIcon() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189106)

<a id="sym-189137"></a>

## FDataprepDragDropOp::DropStepFromPanel

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepDragDropOp.h, строка 105 · prototype

```
void FDataprepDragDropOp::DropStepFromPanel(UDataprepActionAsset * TargetActionAsset,int32 InsertIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0190.md#sym-189110)

Комментарий исходника

```
Drop a step from the Operation panel to an action. The step will be added or inserted.
@param TargetActionAsset Action on which the insertion will be performed
@param InsertIndex Index at which the insertion must occur in the existing list of steps.
                   An index of -1 will trigger an addition.
```

<a id="sym-189138"></a>

## FDataprepFilterMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 16 · function

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepFilterMenuActionCollector::CollectActions()
```

AST · строки 16–65

```
18 Объявляет — const double Start = FPlatformTime::Seconds();
20 Объявляет — TArray< TSharedPtr< FDataprepSchemaAction > > Actions;
22 Объявляет — TArray<UClass*> FilterClasses = DataprepMenuActionCollectorUtils::GetNativeChildClasses( *UDataprepFilter::StaticClass() );
24 Перебор — for ( UClass* FilterClass : FilterClasses )
26   Если ( FilterClass )
28     Объявляет — UDataprepFilter* Filter = FilterClass->GetDefaultObject< UDataprepFilter >();
29     Если ( Filter )
31       Объявляет — UClass* FetcherClass = Filter->GetAcceptedFetcherClass().Get();
32       Если ( FetcherClass )
34         Вызывает Actions.Append( DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass( *FetcherClass , DataprepMenuActionCollectorUtils::FOnCreateMenuAction::CreateLambda( [this, Filter] (UClass& Class) -> TSharedPtr< FDataprepSchemaAction > { return CreateMenuActionFromClass( Class, *Filter ); })))
44 Объявляет — TArray<UClass*> FilterNoFetcherClasses = DataprepMenuActionCollectorUtils::GetNativeChildClasses( *UDataprepFilterNoFetcher::StaticClass() );
46 Перебор — for ( UClass* FilterClass : FilterNoFetcherClasses )
48   Если ( FilterClass && !FilterClass->HasMetaData( TEXT( "Hidden" ) ) )
50     Объявляет — UDataprepFilterNoFetcher* Filter = FilterClass->GetDefaultObject< UDataprepFilterNoFetcher >();
51     Если ( Filter )
53       Вызывает Actions.Append(DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass( *FilterClass , DataprepMenuActionCollectorUtils::FOnCreateMenuAction::CreateLambda([this, Filter](UClass& Class) -> TSharedPtr< FDataprepSchemaAction > { return CreateMenuActionFromClass( *Filter ); }), true ))
62 Вызывает UE_LOGF( LogDataprepEditor, Log, "The discovery of the filters/fetchers and the creation of the menu actions took %f seconds.", ( FPlatformTime::Seconds() - Start ) )
64 Возвращает Actions
```

<a id="sym-189139"></a>

## FDataprepFilterMenuActionCollector::CollectActions::__anonaae109f10102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 36 · function

```
TSharedPtr<FDataprepSchemaAction> FDataprepFilterMenuActionCollector::CollectActions::__anonaae109f10102(UClass& Class)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this, Filter]
37 Возвращает CreateMenuActionFromClass( Class, *Filter )
```

<a id="sym-189140"></a>

## FDataprepFilterMenuActionCollector::CollectActions::__anonaae109f10202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 55 · function

```
TSharedPtr<FDataprepSchemaAction> FDataprepFilterMenuActionCollector::CollectActions::__anonaae109f10202(UClass& Class)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this, Filter]
56 Возвращает CreateMenuActionFromClass( *Filter )
```

<a id="sym-189141"></a>

## FDataprepFilterMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 67 · function

```
bool FDataprepFilterMenuActionCollector::ShouldAutoExpand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-189142"></a>

## FDataprepFilterMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 72 · function

```
TSharedPtr<FDataprepSchemaAction> FDataprepFilterMenuActionCollector::CreateMenuActionFromClass(UClass & Class,UDataprepFilter & Filter)
```

AST · строки 72–100

```
74 Вызывает check( Class.IsChildOf<UDataprepFetcher>() )
76 Объявляет — const UDataprepFetcher* Fetcher = static_cast< UDataprepFetcher* >( Class.GetDefaultObject() );
77 Если ( Fetcher )
79   Объявляет — FDataprepSchemaAction::FOnExecuteAction OnExcuteMenuAction;
80   Вызывает OnExcuteMenuAction.BindLambda( [FetcherClass = Fetcher->GetClass()] (const FDataprepSchemaActionContext& InContext) { UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get(); if ( Action ) { int32 NewFilterIndex = Action->AddStep( FetcherClass ); if ( InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewFilterIndex ) { Action->MoveStep( NewFilterIndex, InContext.StepIndex ); } } })
93   Возвращает MakeShared< FDataprepSchemaAction >( Filter.GetFilterCategoryText() , Fetcher->GetDisplayFetcherName(), Fetcher->GetTooltipText() , GroupingPriority, Fetcher->GetAdditionalKeyword(), OnExcuteMenuAction, DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Filter )
99 Возвращает {}
```

<a id="sym-189143"></a>

## FDataprepFilterMenuActionCollector::CreateMenuActionFromClass::__anonaae109f10302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 81 · function

```
FDataprepFilterMenuActionCollector::CreateMenuActionFromClass::__anonaae109f10302(const FDataprepSchemaActionContext& InContext)
```

Лямбда AST · строки 81–91

```
80 Захват лямбды — [FetcherClass = Fetcher->GetClass()]
82 Объявляет — UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get();
83 Если ( Action )
85   Объявляет — int32 NewFilterIndex = Action->AddStep( FetcherClass );
86   Если ( InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewFilterIndex )
88     Вызывает Action->MoveStep( NewFilterIndex, InContext.StepIndex )
```

<a id="sym-189144"></a>

## FDataprepFilterMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 103 · function

```
TSharedPtr<FDataprepSchemaAction> FDataprepFilterMenuActionCollector::CreateMenuActionFromClass(UDataprepFilterNoFetcher & Filter)
```

AST · строки 103–122

```
105 Объявляет — FDataprepSchemaAction::FOnExecuteAction OnExcuteMenuAction;
106 Вызывает OnExcuteMenuAction.BindLambda( [FilterClass = Filter.GetClass()](const FDataprepSchemaActionContext& InContext ) { UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get(); if ( Action ) { int32 NewFilterIndex = Action->AddStep( FilterClass ); if ( InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewFilterIndex ) { Action->MoveStep(NewFilterIndex, InContext.StepIndex); } } })
119 Возвращает MakeShared< FDataprepSchemaAction >(Filter.GetFilterCategoryText() , Filter.GetDisplayFilterName(), Filter.GetTooltipText() , GroupingPriority, Filter.GetAdditionalKeyword(), OnExcuteMenuAction, DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Filter)
```

<a id="sym-189145"></a>

## FDataprepFilterMenuActionCollector::CreateMenuActionFromClass::__anonaae109f10402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.cpp, строка 107 · function

```
FDataprepFilterMenuActionCollector::CreateMenuActionFromClass::__anonaae109f10402(const FDataprepSchemaActionContext& InContext )
```

Лямбда AST · строки 107–117

```
106 Захват лямбды — [FilterClass = Filter.GetClass()]
108 Объявляет — UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get();
109 Если ( Action )
111   Объявляет — int32 NewFilterIndex = Action->AddStep( FilterClass );
112   Если ( InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewFilterIndex )
114     Вызывает Action->MoveStep(NewFilterIndex, InContext.StepIndex)
```

<a id="sym-189146"></a>

## FDataprepFilterMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.h, строка 19 · prototype

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepFilterMenuActionCollector::CollectActions()
```

[Разбор связанной реализации](symbols-0190.md#sym-189138)

<a id="sym-189147"></a>

## FDataprepFilterMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.h, строка 20 · prototype

```
bool FDataprepFilterMenuActionCollector::ShouldAutoExpand()
```

[Разбор связанной реализации](symbols-0190.md#sym-189141)

<a id="sym-189148"></a>

## FDataprepFilterMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.h, строка 27 · prototype

```
TSharedPtr<FDataprepSchemaAction> FDataprepFilterMenuActionCollector::CreateMenuActionFromClass(UClass & Class,UDataprepFilter & Filter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189142)

<a id="sym-189149"></a>

## FDataprepFilterMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepFilterMenuActionCollector.h, строка 28 · prototype

```
TSharedPtr<FDataprepSchemaAction> FDataprepFilterMenuActionCollector::CreateMenuActionFromClass(UDataprepFilterNoFetcher & Filter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189144)

<a id="sym-189150"></a>

## DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepMenuActionCollectorUtils.cpp, строка 12 · function

```
TArray<TSharedPtr<FDataprepSchemaAction>> DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass(UClass & Class,FOnCreateMenuAction OnValidClassFound,bool bIncludeBaseClass)
```

AST · строки 12–81

```
14 Объявляет — TArray< TSharedPtr< FDataprepSchemaAction > > Actions;
17 Объявляет — TArray< UClass* > NativeClasses = GetNativeChildClasses( Class );
19 Если ( bIncludeBaseClass && OnValidClassFound.IsBound() && !Class.HasAnyClassFlags( CLASS_CompiledFromBlueprint | NonDesiredClassFlags ) && Class.HasAllClassFlags( CLASS_Native ) )
24   Вызывает NativeClasses.Add( &Class )
27 Вызывает Actions.Reserve( NativeClasses.Num() )
29 Перебор — for ( UClass* ChildClass : NativeClasses )
31   Если ( OnValidClassFound.IsBound() )
33     Объявляет — TSharedPtr< FDataprepSchemaAction > DataprepMenuAction = OnValidClassFound.Execute( *ChildClass );
34     Если ( DataprepMenuAction )
36       Вызывает Actions.Emplace( MoveTemp(DataprepMenuAction) )
43 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>( "AssetRegistry" );
45 Объявляет — TArray< FTopLevelAssetPath > BasesClass;
46 Вызывает BasesClass.Add( Class.GetClassPathName() )
47 Объявляет — TSet< FTopLevelAssetPath > Excludeds;
48 Объявляет — TSet< FTopLevelAssetPath > ChildClassNames;
49 Вызывает AssetRegistryModule.Get().GetDerivedClassNames( BasesClass, Excludeds, ChildClassNames )
51 Объявляет — TArray< FAssetData > AssetsData;
52 Вызывает AssetRegistryModule.Get().GetAssetsByClass( UBlueprint::StaticClass()->GetClassPathName(), AssetsData, true )
53 Вызывает Actions.Reserve( AssetsData.Num() )
55 Перебор — for ( FAssetData& AssetData : AssetsData )
57   Объявляет — FAssetDataTagMapSharedView::FFindTagResult GeneratedClassPathPtr = AssetData.TagsAndValues.FindTag( TEXT("GeneratedClass") );
58   Если ( GeneratedClassPathPtr.IsSet() )
60     Объявляет — const FTopLevelAssetPath ClassObjectPath(FPackageName::ExportTextPathToObjectPath( GeneratedClassPathPtr.GetValue() ));
61     Если ( ChildClassNames.Contains(ClassObjectPath) )
63       Объявляет — UClass* ChildClass = StaticLoadClass( &Class, nullptr, *ClassObjectPath.ToString() );
64       Если ( ChildClass && !ChildClass->HasAnyClassFlags( NonDesiredClassFlags ) )
66         Если ( OnValidClassFound.IsBound() )
68           Объявляет — TSharedPtr< FDataprepSchemaAction > DataprepMenuAction = OnValidClassFound.Execute( *ChildClass );
69           Если ( DataprepMenuAction )
71             Записывает в DataprepMenuAction->GeneratedClassObjectPath значение ClassObjectPath.ToString()
72             Вызывает Actions.Emplace( MoveTemp( DataprepMenuAction ) )
80 Возвращает Actions
```

<a id="sym-189151"></a>

## DataprepMenuActionCollectorUtils::GetNativeChildClasses

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepMenuActionCollectorUtils.cpp, строка 83 · function

```
TArray<UClass * > DataprepMenuActionCollectorUtils::GetNativeChildClasses(UClass & Class)
```

AST · строки 83–101

```
86 Объявляет — TArray< UClass* > PotentialClasses;
87 Вызывает GetDerivedClasses( &Class, PotentialClasses, true )
87 Операция — ;
89 Объявляет — TArray< UClass* > ValidClasses;
90 Вызывает ValidClasses.Reserve( PotentialClasses.Num() )
92 Перебор — for ( UClass* ChildClass : PotentialClasses )
94   Если ( ChildClass && !ChildClass->HasAnyClassFlags( CLASS_CompiledFromBlueprint | NonDesiredClassFlags ) && ChildClass->HasAllClassFlags( CLASS_Native ) )
96     Вызывает ValidClasses.Add( ChildClass )
100 Возвращает ValidClasses
```

<a id="sym-189152"></a>

## DataprepMenuActionCollectorUtils::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepMenuActionCollectorUtils.h, строка 12 · prototype

```
DataprepMenuActionCollectorUtils::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<FDataprepSchemaAction>,FOnCreateMenuAction,UClass &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<FDataprepSchemaAction>,FOnCreateMenuAction,UClass &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-189153"></a>

## DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepMenuActionCollectorUtils.h, строка 20 · prototype

```
TArray<TSharedPtr<FDataprepSchemaAction>> DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass(UClass & Class,FOnCreateMenuAction OnValidClassFound,bool bIncludeBaseClass=false)
```

[Разбор связанной реализации](symbols-0190.md#sym-189150)

Комментарий исходника

```
Utils to gather the menu action from a base class 
@param Class The base class from which we want to create the actions
@param OnValidClassFound Callback to generate the menu action from the class
@param bIncludeBaseClass Should we take into account the base class (Class)
```

<a id="sym-189154"></a>

## DataprepMenuActionCollectorUtils::GetNativeChildClasses

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepMenuActionCollectorUtils.h, строка 22 · prototype

```
TArray<UClass * > DataprepMenuActionCollectorUtils::GetNativeChildClasses(UClass &)
```

[Разбор связанной реализации](symbols-0190.md#sym-189151)

<a id="sym-189155"></a>

## FDataprepOperationMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.cpp, строка 16 · function

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepOperationMenuActionCollector::CollectActions()
```

AST · строки 16–27

```
18 Объявляет — const double Start = FPlatformTime::Seconds();
20 Объявляет — TArray< TSharedPtr< FDataprepSchemaAction > > Actions = DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass( *UDataprepOperation::StaticClass() , DataprepMenuActionCollectorUtils::FOnCreateMenuAction::CreateRaw( this, &FDataprepOperationMenuActionCollector::CreateMenuActionFromClass ) );
24 Вызывает UE_LOGF( LogDataprepEditor, Log, "The discovery of the operations and the creation of the menu actions took %f seconds.", ( FPlatformTime::Seconds() - Start ) )
26 Возвращает Actions
```

<a id="sym-189156"></a>

## FDataprepOperationMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.cpp, строка 29 · function

```
bool FDataprepOperationMenuActionCollector::ShouldAutoExpand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-189157"></a>

## FDataprepOperationMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.cpp, строка 34 · function

```
TSharedPtr<FDataprepSchemaAction> FDataprepOperationMenuActionCollector::CreateMenuActionFromClass(UClass & Class)
```

AST · строки 34–62

```
36 Вызывает check( Class.IsChildOf<UDataprepOperation>() )
38 Объявляет — const UDataprepOperation* Operation = static_cast<UDataprepOperation*>( Class.GetDefaultObject() );
39 Если ( Operation )
41   Объявляет — FDataprepSchemaAction::FOnExecuteAction OnExcuteMenuAction;
42   Вызывает OnExcuteMenuAction.BindLambda( [Class = Operation->GetClass()] (const FDataprepSchemaActionContext& InContext) { UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get(); if ( Action ) { int32 NewOperationIndex = Action->AddStep( Class ); if ( InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewOperationIndex ) { Action->MoveStep( NewOperationIndex, InContext.StepIndex); } } })
55   Возвращает MakeShared< FDataprepSchemaAction >( Operation->GetCategory() , Operation->GetDisplayOperationName(), Operation->GetTooltip() , 0, Operation->GetAdditionalKeyword(), OnExcuteMenuAction, DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::Operation )
61 Возвращает {}
```

<a id="sym-189158"></a>

## FDataprepOperationMenuActionCollector::CreateMenuActionFromClass::__anonab13ac9c0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.cpp, строка 43 · function

```
FDataprepOperationMenuActionCollector::CreateMenuActionFromClass::__anonab13ac9c0102(const FDataprepSchemaActionContext& InContext)
```

Лямбда AST · строки 43–53

```
42 Захват лямбды — [Class = Operation->GetClass()]
44 Объявляет — UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get();
45 Если ( Action )
47   Объявляет — int32 NewOperationIndex = Action->AddStep( Class );
48   Если ( InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewOperationIndex )
50     Вызывает Action->MoveStep( NewOperationIndex, InContext.StepIndex)
```

<a id="sym-189159"></a>

## FDataprepOperationMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.h, строка 16 · prototype

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepOperationMenuActionCollector::CollectActions()
```

[Разбор связанной реализации](symbols-0190.md#sym-189155)

<a id="sym-189160"></a>

## FDataprepOperationMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.h, строка 17 · prototype

```
bool FDataprepOperationMenuActionCollector::ShouldAutoExpand()
```

[Разбор связанной реализации](symbols-0190.md#sym-189156)

<a id="sym-189161"></a>

## FDataprepOperationMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepOperationMenuActionCollector.h, строка 21 · prototype

```
TSharedPtr<FDataprepSchemaAction> FDataprepOperationMenuActionCollector::CreateMenuActionFromClass(UClass & Class)
```

[Разбор связанной реализации](symbols-0190.md#sym-189157)

<a id="sym-189162"></a>

## FDataprepSchemaAction::FDataprepSchemaAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.cpp, строка 5 · function

```
FDataprepSchemaAction::FDataprepSchemaAction(FText InActionCategory,FText InMenuDescription,FText InToolTip,const int32 InGrouping,FText InKeywords,const FOnExecuteAction & InAction,int32 InSectionID)
```

AST · строки 5–9

```
6 Инициализирует — : FEdGraphSchemaAction( FText(), MoveTemp(InMenuDescription), MoveTemp(InToolTip), InGrouping, MoveTemp(InKeywords), InSectionID ) , ActionCategory( InActionCategory ) , Action( InAction )
9 Пустое тело функции.
```

<a id="sym-189163"></a>

## FDataprepSchemaAction::ExecuteAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.cpp, строка 11 · function

```
bool FDataprepSchemaAction::ExecuteAction(const FDataprepSchemaActionContext & Context)
```

Возвращает результат Action.ExecuteIfBound с аргументами  Context . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает Action.ExecuteIfBound( Context )
```

<a id="sym-189164"></a>

## FDataprepSchemaActionContext::FDataprepSchemaActionContext

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 15 · function

```
FDataprepSchemaActionContext::FDataprepSchemaActionContext()
```

AST · строки 15–19

```
16 Инициализирует — : DataprepActionPtr() , DataprepActionStepPtr() , StepIndex( INDEX_NONE )
19 Пустое тело функции.
```

<a id="sym-189165"></a>

## operator ==

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 31 · function

```
bool operator ==(const FDataprepSchemaActionContext & Left,const FDataprepSchemaActionContext & Right)
```

AST · строки 31–36

```
33 Возвращает Left.DataprepActionPtr == Right.DataprepActionPtr && Left.DataprepActionStepPtr == Right.DataprepActionStepPtr && Left.StepIndex == Right.StepIndex
```

<a id="sym-189166"></a>

## operator !=

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 38 · function

```
bool operator !=(const FDataprepSchemaActionContext & Left,const FDataprepSchemaActionContext & Right)
```

AST · строки 38–41

```
40 Возвращает !(Left == Right)
```

<a id="sym-189167"></a>

## FDataprepSchemaAction::StaticGetTypeId

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 53 · function

```
FName FDataprepSchemaAction::StaticGetTypeId()
```

AST · строки 53–53

```
53 Объявляет — static FName Type("FDataprepSchemaAction");
53 Возвращает Type
```

<a id="sym-189168"></a>

## FDataprepSchemaAction::GetTypeId

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 54 · function

```
FName FDataprepSchemaAction::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает StaticGetTypeId()
```

<a id="sym-189169"></a>

## FDataprepSchemaAction::DECLARE_DELEGATE_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 56 · prototype

```
FDataprepSchemaAction::DECLARE_DELEGATE_OneParam(FOnExecuteAction,const FDataprepSchemaActionContext &)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnExecuteAction,const FDataprepSchemaActionContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-189170"></a>

## FDataprepSchemaAction::FDataprepSchemaAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 58 · function

```
FDataprepSchemaAction::FDataprepSchemaAction()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-189171"></a>

## FDataprepSchemaAction::FDataprepSchemaAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 78 · prototype

```
FDataprepSchemaAction::FDataprepSchemaAction(FText InActionCategory,FText InMenuDescription,FText InToolTip,const int32 InGrouping,FText InKeywords,const FOnExecuteAction & InAction,int32 InSectionID=0)
```

[Разбор связанной реализации](symbols-0190.md#sym-189162)

Комментарий исходника

```
Create a DataprepSchemaAction
@param InActionCategory The category in which the action will be displayed
@param InMenuDescription The text displayed in the menu for this action
@param InToolTip The tooltip that should be displayed for this action
@param InGrouping This is a priority number that allow to override the alphabetical order. (higher value == higher in the list)
@param InKeywords Allow to add some extra text for the search to match on
@param InAction The function that will be executed if this action is selected
@param InSectionID The section where this action belongs
```

<a id="sym-189172"></a>

## FDataprepSchemaAction::ExecuteAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaAction.h, строка 80 · prototype

```
bool FDataprepSchemaAction::ExecuteAction(const FDataprepSchemaActionContext & Context)
```

[Разбор связанной реализации](symbols-0190.md#sym-189163)

<a id="sym-189173"></a>

## DataprepSchemaActionUtils::SpawnEdGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSchemaActionUtils.h, строка 10 · function

```
GraphNodeClass * DataprepSchemaActionUtils::SpawnEdGraphNode(UEdGraph & ParentGraph,const FVector2D & Location)
```

AST · строки 10–28

```
12 Операция — static_assert(TIsDerivedFrom< GraphNodeClass, UEdGraphNode >::IsDerived, "The node class must derive from UEdGraphNode");
14 Объявляет — GraphNodeClass* NewNode = NewObject< GraphNodeClass >(&ParentGraph, GraphNodeClass::StaticClass(), NAME_None, RF_Transactional);
15 Вызывает check(NewNode != nullptr)
16 Вызывает NewNode->CreateNewGuid()
18 Записывает в NewNode->NodePosX значение Location.X
19 Записывает в NewNode->NodePosY значение Location.Y
21 Вызывает NewNode->AllocateDefaultPins()
22 Вызывает NewNode->PostPlacedNewNode()
24 Вызывает ParentGraph.Modify()
25 Вызывает ParentGraph.AddNode(NewNode, /*bFromUI =*/true, /*bSelectNewNode =*/true)
27 Возвращает NewNode
```

<a id="sym-189174"></a>

## FDataprepSelectionTransformMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.cpp, строка 14 · function

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepSelectionTransformMenuActionCollector::CollectActions()
```

AST · строки 14–25

```
16 Объявляет — const double Start = FPlatformTime::Seconds();
18 Объявляет — TArray< TSharedPtr< FDataprepSchemaAction > > Actions = DataprepMenuActionCollectorUtils::GatherMenuActionForDataprepClass(*UDataprepSelectionTransform::StaticClass() , DataprepMenuActionCollectorUtils::FOnCreateMenuAction::CreateRaw(this, &FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass) );
22 Вызывает UE_LOGF(LogDataprepEditor, Log, "The discovery of the selection transforms and the creation of the menu actions took %f seconds.", (FPlatformTime::Seconds() - Start))
24 Возвращает Actions
```

<a id="sym-189175"></a>

## FDataprepSelectionTransformMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.cpp, строка 27 · function

```
bool FDataprepSelectionTransformMenuActionCollector::ShouldAutoExpand()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-189176"></a>

## FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.cpp, строка 32 · function

```
TSharedPtr<FDataprepSchemaAction> FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass(UClass & Class)
```

AST · строки 32–60

```
34 Вызывает check(Class.IsChildOf<UDataprepSelectionTransform>())
36 Объявляет — const UDataprepSelectionTransform* SelectionTransform = static_cast<UDataprepSelectionTransform*>(Class.GetDefaultObject());
37 Если (SelectionTransform)
39   Объявляет — FDataprepSchemaAction::FOnExecuteAction OnExcuteMenuAction;
40   Вызывает OnExcuteMenuAction.BindLambda([Class = SelectionTransform->GetClass()](const FDataprepSchemaActionContext& InContext) { UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get(); if (Action) { int32 NewOperationIndex = Action->AddStep(Class); if (InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewOperationIndex) { Action->MoveStep(NewOperationIndex, InContext.StepIndex); } } })
53   Возвращает MakeShared< FDataprepSchemaAction >(SelectionTransform->GetCategory() , SelectionTransform->GetDisplayTransformName(), SelectionTransform->GetTooltip() , 0, SelectionTransform->GetAdditionalKeyword(), OnExcuteMenuAction, DataprepMenuActionCollectorUtils::EDataprepMenuActionCategory::SelectionTransform )
59 Возвращает {}
```

<a id="sym-189177"></a>

## FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass::__anond6cd3f6d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.cpp, строка 41 · function

```
FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass::__anond6cd3f6d0102(const FDataprepSchemaActionContext& InContext)
```

Лямбда AST · строки 41–51

```
40 Захват лямбды — [Class = SelectionTransform->GetClass()]
42 Объявляет — UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get();
43 Если (Action)
45   Объявляет — int32 NewOperationIndex = Action->AddStep(Class);
46   Если (InContext.StepIndex != INDEX_NONE && InContext.StepIndex != NewOperationIndex)
48     Вызывает Action->MoveStep(NewOperationIndex, InContext.StepIndex)
```

<a id="sym-189178"></a>

## FDataprepSelectionTransformMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.h, строка 16 · prototype

```
TArray<TSharedPtr<FDataprepSchemaAction>> FDataprepSelectionTransformMenuActionCollector::CollectActions()
```

[Разбор связанной реализации](symbols-0190.md#sym-189174)

<a id="sym-189179"></a>

## FDataprepSelectionTransformMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.h, строка 17 · prototype

```
bool FDataprepSelectionTransformMenuActionCollector::ShouldAutoExpand()
```

[Разбор связанной реализации](symbols-0190.md#sym-189175)

<a id="sym-189180"></a>

## FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/DataprepSelectionTransformMenuActionCollector.h, строка 22 · prototype

```
TSharedPtr<FDataprepSchemaAction> FDataprepSelectionTransformMenuActionCollector::CreateMenuActionFromClass(UClass & Class)
```

[Разбор связанной реализации](symbols-0190.md#sym-189176)

<a id="sym-189181"></a>

## IDataprepMenuActionCollector::~IDataprepMenuActionCollector

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/IDataprepMenuActionCollector.h, строка 17 · function

```
IDataprepMenuActionCollector::~IDataprepMenuActionCollector()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-189182"></a>

## IDataprepMenuActionCollector::CollectActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/IDataprepMenuActionCollector.h, строка 20 · prototype

```
TArray<TSharedPtr<FDataprepSchemaAction>> IDataprepMenuActionCollector::CollectActions()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-189183"></a>

## IDataprepMenuActionCollector::ShouldAutoExpand

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/SchemaActions/IDataprepMenuActionCollector.h, строка 23 · prototype

```
bool IDataprepMenuActionCollector::ShouldAutoExpand()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-189184"></a>

## DataprepEditorUtils::GetGlyphFont

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 34 · function

```
FSlateFontInfo DataprepEditorUtils::GetGlyphFont()
```

AST · строки 34–37

```
36 Возвращает FAppStyle::Get().GetFontStyle( "FontAwesome.11" )
```

<a id="sym-189185"></a>

## FDataprepSCSEditorUICustomization::SetHideComponentsTree

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 43 · function

```
void FDataprepSCSEditorUICustomization::SetHideComponentsTree(bool bInHide)
```

Выполняет присваивание bHideComponentsTree из bInHide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–43

```
43 Записывает в bHideComponentsTree значение bInHide
```

<a id="sym-189186"></a>

## FDataprepSCSEditorUICustomization::HideAddComponentButton

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 45 · function

```
bool FDataprepSCSEditorUICustomization::HideAddComponentButton(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-189187"></a>

## FDataprepSCSEditorUICustomization::HideBlueprintButtons

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 47 · function

```
bool FDataprepSCSEditorUICustomization::HideBlueprintButtons(TArrayView<UObject * > Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-189188"></a>

## FDataprepSCSEditorUICustomization::HideComponentsTree

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 49 · function

```
bool FDataprepSCSEditorUICustomization::HideComponentsTree(TArrayView<UObject * > Context) const
```

AST · строки 49–49

```
49 Возвращает bHideComponentsTree
```

<a id="sym-189189"></a>

## SGraphNodeDetailsWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 56 · function

```
void SGraphNodeDetailsWidget::Construct(const FArguments & InArgs)
```

AST · строки 56–121

```
58 Записывает в SelectedActor значение nullptr
61 Объявляет — FPropertyEditorModule& EditModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
63 Объявляет — FDetailsViewArgs DetailsViewArgs;
64 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
65 Записывает в DetailsViewArgs.bHideSelectionTip значение true
66 Записывает в DetailsViewArgs.bShowOptions значение false
67 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
69 Записывает в PropertyView значение EditModule.CreateDetailView(DetailsViewArgs)
73 Вызывает PropertyView->GetIsCustomRowReadOnlyDelegate().BindLambda([this](const FName InRowName, const FName InParentName) -> bool { return !bCanEditProperties; })
78 Вызывает PropertyView->GetIsPropertyReadOnlyDelegate().BindLambda([this](const FPropertyAndParent& PNP) -> bool { return !bCanEditProperties && (PNP.Property.GetName() != TEXT("MetaData")); })
83 Записывает в DetailsSplitter значение SNew(SSplitter) .MinimumSlotHeight(80.0f) .Orientation(Orient_Vertical) .Style(FAppStyle::Get(), "SplitterDark") .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(.2f) [ SNew(SBox) .Visibility_Lambda([this]() -> EVisibility { return SelectedActor ? EVisibility::Visible : EVisibility::Collapsed; }) [ SAssignNew(SubobjectEditor, SSubobjectInstanceEditor) .ObjectContext_Lambda([this]() -> UObject* { return SelectedActor; }) .OnSelectionUpdated(this, &SGraphNodeDetailsWidget::OnSCSEditorTreeViewSelectionChanged) .AllowEditing(false) ] ] + SSplitter::Slot() [ PropertyView.ToSharedRef() ]
105 Записывает в SubobjectEditorUICustomization значение MakeShared<FDataprepSCSEditorUICustomization>()
106 Вызывает SubobjectEditor->SetUICustomization(SubobjectEditorUICustomization)
109 Операция — ChildSlot [ SNew(SVerticalBox) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("BlueprintInspector"))) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ContextualEditingBorderWidget, SBorder) .Padding(0) .BorderImage(FAppStyle::GetBrush("NoBorder")) ] ]
```

<a id="sym-189190"></a>

## SGraphNodeDetailsWidget::Construct::__anon7bd94b410102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 74 · function

```
bool SGraphNodeDetailsWidget::Construct::__anon7bd94b410102(const FName InRowName, const FName InParentName)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [this]
75 Возвращает !bCanEditProperties
```

<a id="sym-189191"></a>

## SGraphNodeDetailsWidget::Construct::__anon7bd94b410202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 79 · function

```
bool SGraphNodeDetailsWidget::Construct::__anon7bd94b410202(const FPropertyAndParent& PNP)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Возвращает !bCanEditProperties && (PNP.Property.GetName() != TEXT("MetaData"))
```

<a id="sym-189192"></a>

## SGraphNodeDetailsWidget::Construct::__anon7bd94b410302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 92 · function

```
EVisibility SGraphNodeDetailsWidget::Construct::__anon7bd94b410302()
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — [this]
92 Возвращает SelectedActor ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189193"></a>

## SGraphNodeDetailsWidget::Construct::__anon7bd94b410402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 95 · function

```
UObject * SGraphNodeDetailsWidget::Construct::__anon7bd94b410402()
```

Лямбда AST · строки 95–95

```
95 Захват лямбды — [this]
95 Возвращает SelectedActor
```

<a id="sym-189194"></a>

## SGraphNodeDetailsWidget::ShowDetailsObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 123 · function

```
void SGraphNodeDetailsWidget::ShowDetailsObjects(const TArray<UObject * > & Objects)
```

AST · строки 123–132

```
125 Записывает в bRefreshOnTick значение true
126 Вызывает RefreshPropertyObjects.Empty()
129 Вызывает PropertyView->SetObjects(TArray<UObject*>())
131 Вызывает RefreshPropertyObjects.Append(Objects)
```

<a id="sym-189195"></a>

## SGraphNodeDetailsWidget::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 135 · function

```
void SGraphNodeDetailsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 135–143

```
137 Если (bRefreshOnTick)
139   Вызывает UpdateFromObjects(RefreshPropertyObjects)
140   Вызывает RefreshPropertyObjects.Empty()
141   Записывает в bRefreshOnTick значение false
```

<a id="sym-189196"></a>

## SGraphNodeDetailsWidget::AddPropertiesRecursive

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 152 · function

```
void SGraphNodeDetailsWidget::AddPropertiesRecursive(FProperty * Property)
```

AST · строки 152–176

```
154 Если (Property != NULL)
157   Вызывает SelectedObjectProperties.Add(Property)
160   Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property);
161   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
162   Если (StructProperty != NULL && StructProperty->Struct != NULL)
165     Цикл — for (TFieldIterator<FProperty> StructPropIt(StructProperty->Struct); StructPropIt; ++StructPropIt)
167       Объявляет — FProperty* InsideStructProperty = *StructPropIt;
168       Вызывает AddPropertiesRecursive(InsideStructProperty)
171   Иначе
171     Если (ArrayProperty && ArrayProperty->Inner->IsA<FStructProperty>())
173       Вызывает AddPropertiesRecursive(ArrayProperty->Inner)
```

<a id="sym-189197"></a>

## SGraphNodeDetailsWidget::OnSCSEditorTreeViewSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 178 · function

```
void SGraphNodeDetailsWidget::OnSCSEditorTreeViewSelectionChanged(const TArray<FSubobjectEditorTreeNodePtrType> & SelectedNodes)
```

AST · строки 178–211

```
180 Если (SelectedNodes.Num() > 0)
182   Если (SelectedActor)
184     Объявляет — TArray<UObject*> DetailsObjects;
186     Перебор — for (const FSubobjectEditorTreeNodePtrType& SelectedNode : SelectedNodes)
188       Если (SelectedNode.IsValid())
190         Если (SelectedNode->IsRootActorNode())
193           Вызывает DetailsObjects.Empty()
194           Вызывает DetailsObjects.Add(SelectedActor)
195           Выходит из ближайшего цикла или switch — break;
197         Иначе
197           Если (SelectedNode->IsComponentNode())
199             Объявляет — FSubobjectData* Data = SelectedNode->GetDataSource();
200             Если (const UActorComponent* ComponentInstance = Data->FindComponentInstanceInActor(SelectedActor))
202               Вызывает DetailsObjects.Add(const_cast<UActorComponent*>(ComponentInstance))
208     Вызывает PropertyView->SetObjects(DetailsObjects)
```

<a id="sym-189198"></a>

## SGraphNodeDetailsWidget::UpdateFromObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 214 · function

```
void SGraphNodeDetailsWidget::UpdateFromObjects(const TArray<UObject * > & PropertyObjects,bool bSelfUpdate)
```

AST · строки 214–388

```
216 Объявляет — TSharedRef< SVerticalBox > ContextualEditingWidget = SNew(SVerticalBox);
219 Вызывает SelectedObjects.Empty()
220 Объявляет — FKismetSelectionInfo SelectionInfo;
222 Если (!bSelfUpdate)
224   Записывает в SelectedActor значение nullptr
227 Цикл — for (auto ObjectIt = PropertyObjects.CreateConstIterator(); ObjectIt; ++ObjectIt)
229   Если (UObject* Object = *ObjectIt)
231     Если (!Object->IsValidLowLevel())
233       Вызывает ensureMsgf(false, TEXT("Object in KismetInspector is invalid, see TTP 281915"))
234       Переходит к следующей итерации — continue;
237     Вызывает SelectedObjects.Add(Object)
239     Если (USCS_Node* SCSNode = Cast<USCS_Node>(Object))
242       Объявляет — UActorComponent* NodeComponent = SCSNode->ComponentTemplate;
243       Если (NodeComponent != NULL)
245         Вызывает SelectionInfo.ObjectsForPropertyEditing.Add(NodeComponent)
246         Вызывает SelectionInfo.EditableComponentTemplates.Add(NodeComponent)
249     Иначе
249       Если (UK2Node* K2Node = Cast<UK2Node>(Object))
252         Если (UK2Node_AddComponent* ComponentNode = Cast<UK2Node_AddComponent>(K2Node))
254           Если (UActorComponent* Template = ComponentNode->GetTemplateFromNode())
256             Вызывает SelectionInfo.ObjectsForPropertyEditing.Add(Template)
257             Вызывает SelectionInfo.EditableComponentTemplates.Add(Template)
262         Если (K2Node->ShouldShowNodeProperties())
264           Вызывает SelectionInfo.ObjectsForPropertyEditing.Add(Object)
267       Иначе
267         Если (UActorComponent* ActorComponent = Cast<UActorComponent>(Object))
269           Объявляет — AActor* Owner = ActorComponent->GetOwner();
270           Если (Owner != NULL && Owner->HasAnyFlags(RF_ClassDefaultObject))
273             Вызывает SelectionInfo.ObjectsForPropertyEditing.AddUnique(Owner)
274             Вызывает SelectionInfo.EditableComponentTemplates.Add(ActorComponent)
276           Иначе
279             Вызывает SelectionInfo.ObjectsForPropertyEditing.AddUnique(ActorComponent)
282         Иначе
285           Вызывает SelectionInfo.ObjectsForPropertyEditing.AddUnique(Object)
290 Если (!bSelfUpdate && SelectedObjects.Num() == 1)
292   Записывает в SelectedActor значение Cast<AActor>(SelectedObjects[0])
296 Вызывает SelectedObjectProperties.Empty()
299 Если (SelectionInfo.EditableComponentTemplates.Num())
301   Цикл — for (auto CompIt = SelectionInfo.EditableComponentTemplates.CreateIterator(); CompIt; ++CompIt)
303     Объявляет — UActorComponent* EditableComponentTemplate = *CompIt;
304     Вызывает check(EditableComponentTemplate != NULL)
307     Цикл — for (TFieldIterator<FProperty> PropIt(EditableComponentTemplate->GetClass()); PropIt; ++PropIt)
309       Объявляет — FProperty* Property = *PropIt;
310       Вызывает check(Property != NULL)
312       Вызывает AddPropertiesRecursive(Property)
316     Цикл — for (auto ObjIt = SelectionInfo.ObjectsForPropertyEditing.CreateIterator(); ObjIt; ++ObjIt)
318       Объявляет — UObject* Object = *ObjIt;
319       Вызывает check(Object != NULL)
321       Если (Object != EditableComponentTemplate)
323         Объявляет — FObjectProperty* ObjectProperty = FindFProperty<FObjectProperty>(Object->GetClass(), EditableComponentTemplate->GetFName());
324         Если (ObjectProperty != nullptr)
326           Вызывает SelectedObjectProperties.Add(ObjectProperty)
328         Иначе
328           Если (UActorComponent* Archetype = Cast<UActorComponent>(EditableComponentTemplate->GetArchetype()))
330             Если (AActor* Owner = Archetype->GetOwner())
332               Если (UClass* OwnerClass = Owner->GetClass())
334                 Объявляет — AActor* OwnerCDO = CastChecked<AActor>(OwnerClass->GetDefaultObject());
335                 Цикл — for (TFieldIterator<FObjectProperty> ObjPropIt(OwnerClass, EFieldIteratorFlags::IncludeSuper); ObjPropIt; ++ObjPropIt)
337                   Записывает в ObjectProperty значение *ObjPropIt
338                   Вызывает check(ObjectProperty != nullptr)
341                   Если (Archetype->GetClass()->IsChildOf(ObjectProperty->PropertyClass) && Archetype == ObjectProperty->GetObjectPropertyValue_InContainer(OwnerCDO))
344                     Записывает в ObjectProperty значение FindFProperty<FObjectProperty>(Object->GetClass(), ObjectProperty->GetFName())
345                     Если (ObjectProperty != nullptr)
347                       Вызывает SelectedObjectProperties.Add(ObjectProperty)
348                       Выходит из ближайшего цикла или switch — break;
360 Вызывает SubobjectEditorUICustomization->SetHideComponentsTree(SelectedActor == nullptr)
362 Вызывает PropertyView->SetObjects(SelectionInfo.ObjectsForPropertyEditing)
364 Если (SelectionInfo.ObjectsForPropertyEditing.Num() > 0)
366   Операция — ContextualEditingWidget->AddSlot() .FillHeight(0.9f) .VAlign(VAlign_Top) [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() [ DetailsSplitter.ToSharedRef() ] ] ]
381 Вызывает ContextualEditingBorderWidget->SetContent(ContextualEditingWidget)
384 Если (!bSelfUpdate)
386   Вызывает SubobjectEditor->UpdateTree()
```

<a id="sym-189199"></a>

## SDataprepAssetView::OnGenerateRowForCategoryTree

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 390 · function

```
TSharedRef<ITableRow> SDataprepAssetView::OnGenerateRowForCategoryTree(TSharedRef<EDataprepCategory> InTreeNode,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 390–508

```
392 Объявляет — TSharedPtr<ITableRow> Row;
394 Объявляет — TSharedPtr<SWidget> ConsumerWidget;
396 Если (DataprepAssetInterfacePtr->GetConsumer())
398   Записывает в ConsumerWidget значение SNew( SDataprepDetailsView ).Object( DataprepAssetInterfacePtr->GetConsumer() )
400 Иначе
402   Записывает в ConsumerWidget значение SNew( STextBlock ) .Font( FAppStyle::GetFontStyle("BoldFont") ) .Text( LOCTEXT( "NoConsumer", "No consumer found" ) ) .Margin( 5.0f ) .ColorAndOpacity( FLinearColor(1, 0, 0, 1) )
409 Выбор ветви — switch( InTreeNode.Get() )
411   Ветка EDataprepCategory::Producers
413     Записывает в ProducersWidget значение SNew( SDataprepProducersWidget, DataprepAssetInterfacePtr->GetProducers() ) .ColumnSizeData( ColumnSizeData ) .DataprepImportProducersDelegate( DataprepImportProducersDelegate ) .DataprepImportProducersEnabledDelegate( DataprepImportProducersEnabledDelegate )
418     Объявляет — TSharedPtr< SWidget > ProducerWrapper = SNew( SHorizontalBox ) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( 5.0f, 0.0f, 0.0f, 0.0f ) [ ProducersWidget.ToSharedRef() ];
426     Объявляет — TSharedPtr< SHorizontalBox > AddNewProducerWrapper = SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( 8.0f, 0.0f, 0.0f, 0.0f ) .HAlign( EHorizontalAlignment::HAlign_Right ) [ ProducersWidget->GetAddNewMenu().ToSharedRef() ];
435     Записывает в Row значение SNew( SDataprepCategoryWidget, ProducerWrapper.ToSharedRef(), InOwnerTable ) .ColumnSizeData( ColumnSizeData ) .Title( LOCTEXT("DataprepProducersWidget_Producers_label", "Inputs") ) .TitleDetail( AddNewProducerWrapper.ToSharedRef() )
440     Выходит из ближайшего цикла или switch — break;
442   Ветка EDataprepCategory::Consumers
444     Объявляет — TSharedPtr< SVerticalBox > ConsumerContainer = SNew( SVerticalBox ) + SVerticalBox::Slot() .Padding(10.0f, 5.0f, 0.0f, 5.0f) .AutoHeight() [ ConsumerWidget.ToSharedRef() ];
452     Объявляет — TSharedPtr< SHorizontalBox > ConsumerSelectorWrapper = SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .HAlign( EHorizontalAlignment::HAlign_Right ) [ ConsumerSelector.ToSharedRef() ];
460     Записывает в Row значение SNew( SDataprepCategoryWidget, ConsumerContainer.ToSharedRef(), InOwnerTable ) .ColumnSizeData( ColumnSizeData ) .Title( LOCTEXT("DataprepAssetView_Consumer_label", "Output") ) .TitleDetail( ConsumerSelectorWrapper.ToSharedRef() )
465     Выходит из ближайшего цикла или switch — break;
467   Ветка EDataprepCategory::Parameterization
469     Объявляет — TSharedPtr<SDataprepDetailsView> ParameterizationDetailsView;
471     Объявляет — TSharedPtr< DataprepWidgetUtils::SConstrainedBox> ParametrizationContainer = SNew( DataprepWidgetUtils::SConstrainedBox ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .Padding( 8.0f, 5.0f, 0.0f, 0.0f ) .AutoHeight() [ SAssignNew( ParameterizationDetailsView, SDataprepDetailsView ) .Object( DataprepAssetInterfacePtr->GetParameterizationObject() ) .ColumnSizeData( ColumnSizeData ) .Spacing( 10.0f ) .ColumnPadding( true ) ] ];
487     Если ( DataprepAssetInterfacePtr->IsA<UDataprepAsset>() )
489       Объявляет — TWeakObjectPtr<UDataprepAsset> DataprepAsset = static_cast<UDataprepAsset*>( DataprepAssetInterfacePtr.Get() );
490       Записывает в OnParameterizationWasEdited значение DataprepAsset->OnParameterizedObjectsStatusChanged.AddLambda( [ParameterizationDetailsView, DataprepAsset](const TSet<UObject*>* Objects ) { if( Objects && Objects->Contains(DataprepAsset->GetParameterizationObject()) ) { ParameterizationDetailsView->ForceRefresh(); } })
499     Записывает в Row значение SNew( SDataprepCategoryWidget, ParametrizationContainer.ToSharedRef(), InOwnerTable ) .Title( LOCTEXT("DataprepAssetView_Consumer_Parameterization", "Parameterization") ) .ColumnSizeData( ColumnSizeData )
503     Выходит из ближайшего цикла или switch — break;
507 Возвращает Row.ToSharedRef()
```

<a id="sym-189200"></a>

## SDataprepAssetView::OnGenerateRowForCategoryTree::__anon7bd94b410502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 491 · function

```
SDataprepAssetView::OnGenerateRowForCategoryTree::__anon7bd94b410502(const TSet<UObject*>* Objects )
```

Лямбда AST · строки 491–496

```
490 Захват лямбды — [ParameterizationDetailsView, DataprepAsset]
492 Если ( Objects && Objects->Contains(DataprepAsset->GetParameterizationObject()) )
494   Вызывает ParameterizationDetailsView->ForceRefresh()
```

<a id="sym-189201"></a>

## SDataprepAssetView::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 510 · function

```
void SDataprepAssetView::Construct(const FArguments & InArgs,UDataprepAssetInterface * InDataprepAssetPtr)
```

AST · строки 510–699

```
512 Записывает в DataprepImportProducersDelegate значение InArgs._DataprepImportProducersDelegate
513 Записывает в DataprepImportProducersEnabledDelegate значение InArgs._DataprepImportProducersEnabledDelegate
515 Вызывает check( InDataprepAssetPtr )
517 Записывает в DataprepAssetInterfacePtr значение InDataprepAssetPtr
519 Вызывает DataprepAssetInterfacePtr->GetOnChanged().AddRaw( this, &SDataprepAssetView::OnDataprepAssetChanged )
521 Записывает в bIsChecked значение true
523 Записывает в ColumnSizeData значение MakeShared<FDetailColumnSizeData>()
525 Объявляет — UDataprepAssetProducers* AssetProducers = DataprepAssetInterfacePtr->GetProducers();
526 Вызывает check( AssetProducers )
528 Цикл — for(int32 Index = 0; Index < AssetProducers->GetProducersCount(); ++Index)
530   Обновляет bIsChecked операцией &= с AssetProducers->IsProducerEnabled( Index ) && !AssetProducers->IsProducerSuperseded( Index )
533 Цикл — for( TObjectIterator< UClass > It ; It ; ++It )
535   Объявляет — UClass* CurrentClass = (*It);
537   Если ( !CurrentClass->HasAnyClassFlags( CLASS_Abstract ) )
539     Если ( CurrentClass->IsChildOf( UDataprepContentConsumer::StaticClass() ) )
541       Если ( UDataprepContentConsumer* Consumer = Cast< UDataprepContentConsumer >( CurrentClass->GetDefaultObject() ) )
543         Объявляет — TSharedPtr< FString >& ConsumerDescriptionLabel = ConsumerDescriptionList.Emplace_GetRef( new FString( Consumer->GetLabel().ToString() ) );
544         Вызывает ConsumerDescriptionMap.Add( ConsumerDescriptionLabel, CurrentClass )
546         Если (DataprepAssetInterfacePtr->GetConsumer() != nullptr && DataprepAssetInterfacePtr->GetConsumer()->GetClass() == CurrentClass )
548           Записывает в SelectedConsumerDescription значение ConsumerDescriptionLabel
556 Если ( ConsumerDescriptionMap.Num() > 1 )
558   Если ( !SelectedConsumerDescription.IsValid() )
560     Записывает в SelectedConsumerDescription значение MakeShared<FString>( FString() )
563   Записывает в ConsumerSelector значение SNew( STextComboBox ) .OptionsSource( &ConsumerDescriptionList ) .OnSelectionChanged( this, &SDataprepAssetView::OnNewConsumerSelected ) .InitiallySelectedItem( SelectedConsumerDescription )
568 Иначе
570   Записывает в ConsumerSelector значение SNullWidget::NullWidget
573 Объявляет — TSharedRef<SDataprepDetailsView> DetailView = SNew(SDataprepDetailsView) .ColumnSizeData( ColumnSizeData ) .Object( DataprepAssetInterfacePtr->GetParameterizationObject() );
577 Объявляет — TSharedRef<SScrollBar> ScrollBar = SNew(SScrollBar);
579 Объявляет — TSharedRef<SWidget> ParentWidget = SNullWidget::NullWidget;
580 Объявляет — TSharedRef<SWidget> ParentSpacer = SNullWidget::NullWidget;
581 Если (UDataprepAssetInstance* DataprepInstance = Cast<UDataprepAssetInstance>(InDataprepAssetPtr))
583   Записывает в ParentWidget значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) .Size( FVector2D( 200, 10 ) ) ] ] + SVerticalBox::Slot() //.Padding( 5.0f ) .AutoHeight() //.MaxHeight( 400.f ) [ DataprepWidgetUtils::CreateParameterRow( SNew(SDataprepInstanceParentWidget) .ColumnSizeData(ColumnSizeData) .DataprepInstance(DataprepInstance) ) ] ]
609   Записывает в ParentSpacer значение SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) .Size( FVector2D( 200, 10 ) ) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( 0, 10, 0, 0 ) .HAlign( EHorizontalAlignment::HAlign_Center ) [ SNew(SColorBlock) .Color( FLinearColor( 0.9f, 0.9f, 0.9f ) ) .Size( FVector2D( 3000, 1 ) ) ] ] ]
641 Вызывает Categories.Add( MakeShared<EDataprepCategory>( EDataprepCategory::Producers ) )
642 Вызывает Categories.Add( MakeShared<EDataprepCategory>( EDataprepCategory::Consumers ) )
643 Вызывает Categories.Add( MakeShared<EDataprepCategory>( EDataprepCategory::Parameterization ) )
645 Объявляет — TSharedRef< SDataprepCategoryTree > CategoryTree = SNew( SDataprepCategoryTree ) .TreeItemsSource( &Categories ) .OnGetChildren( this, &SDataprepAssetView::OnGetChildrenForCategoryTree ) .OnGenerateRow( this, &SDataprepAssetView::OnGenerateRowForCategoryTree ) .SelectionMode( ESelectionMode::None ) .HandleDirectionalNavigation( false );
652 Операция — ChildSlot [ SNew(SBorder) .Padding(4.0f) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SScrollBox) .ExternalScrollbar(ScrollBar) + SScrollBox::Slot() [ SNew(SVerticalBox) // Begin - Section for Dataprep parent + SVerticalBox::Slot() .Padding( 5.0f ) .AutoHeight() .MaxHeight( 400.f ) [ ParentWidget ] + SVerticalBox::Slot() [ ParentSpacer ] // End - Section for Dataprep parent + SVerticalBox::Slot() .AutoHeight() [ CategoryTree ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew( SBox ) .WidthOverride( FOptionalSize( 16 ) ) [ ScrollBar ] ] ] ]
```

<a id="sym-189202"></a>

## SDataprepAssetView::~SDataprepAssetView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 701 · function

```
SDataprepAssetView::~SDataprepAssetView()
```

AST · строки 701–716

```
703 Если ( UDataprepAssetInterface* DataprepAssetInterface = DataprepAssetInterfacePtr.Get() )
705   Вызывает DataprepAssetInterface->GetOnChanged().RemoveAll( this )
707   Если ( OnParameterizationWasEdited.IsValid() )
709     Если ( DataprepAssetInterfacePtr->IsA<UDataprepAsset>() )
711       Объявляет — TWeakObjectPtr<UDataprepAsset> DataprepAsset = static_cast<UDataprepAsset*>( DataprepAssetInterfacePtr.Get() );
712       Вызывает DataprepAsset->OnParameterizedObjectsStatusChanged.Remove( OnParameterizationWasEdited )
```

<a id="sym-189203"></a>

## SDataprepAssetView::OnNewConsumerSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 718 · function

```
void SDataprepAssetView::OnNewConsumerSelected(TSharedPtr<FString> NewConsumerDescription,ESelectInfo::Type SelectInfo)
```

AST · строки 718–740

```
720 Если ( !NewConsumerDescription.IsValid() || SelectedConsumerDescription == NewConsumerDescription )
722   Завершает вызов без значения
725 Если ( UDataprepAssetInterface* DataprepAsset = DataprepAssetInterfacePtr.Get() )
727   Объявляет — UClass** NewConsumerClassPtr = ConsumerDescriptionMap.Find(NewConsumerDescription);
728   Вызывает check(NewConsumerClassPtr)
730   Если ( !DataprepAsset->SetConsumer( *NewConsumerClassPtr ) )
732     Вызывает ((STextComboBox*)ConsumerSelector.Get())->SetSelectedItem(SelectedConsumerDescription)
735   Иначе
737     Записывает в SelectedConsumerDescription значение NewConsumerDescription
```

<a id="sym-189204"></a>

## SDataprepAssetView::OnDataprepAssetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.cpp, строка 742 · function

```
void SDataprepAssetView::OnDataprepAssetChanged(FDataprepAssetChangeType ChangeType)
```

AST · строки 742–754

```
744 Если ( UDataprepAssetInterface* DataprepAsset = DataprepAssetInterfacePtr.Get() )
746   Если ( ChangeType == FDataprepAssetChangeType::ProducerModified || ChangeType == FDataprepAssetChangeType::ProducerAdded || ChangeType == FDataprepAssetChangeType::ProducerRemoved )
751     Вызывает ProducersWidget->Refresh()
```

<a id="sym-189205"></a>

## SDataprepAssetView::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 26 · function

```
SDataprepAssetView::SLATE_BEGIN_ARGS(SDataprepAssetView)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-189206"></a>

## SDataprepAssetView::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 27 · prototype

```
SDataprepAssetView::SLATE_ARGUMENT(FDataprepImportProducers,DataprepImportProducersDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189207"></a>

## SDataprepAssetView::~SDataprepAssetView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 33 · prototype

```
SDataprepAssetView::~SDataprepAssetView()
```

[Разбор связанной реализации](symbols-0190.md#sym-189202)

<a id="sym-189208"></a>

## SDataprepAssetView::OnNewConsumerSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 36 · prototype

```
void SDataprepAssetView::OnNewConsumerSelected(TSharedPtr<FString> NewConsumer,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0190.md#sym-189203)

<a id="sym-189209"></a>

## SDataprepAssetView::OnDataprepAssetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 39 · prototype

```
void SDataprepAssetView::OnDataprepAssetChanged(FDataprepAssetChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189204)

Комментарий исходника

```
Handles changes in the Dataprep asset
```

<a id="sym-189210"></a>

## SDataprepAssetView::OnGenerateRowForCategoryTree

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 41 · prototype

```
TSharedRef<ITableRow> SDataprepAssetView::OnGenerateRowForCategoryTree(TSharedRef<EDataprepCategory> InTreeNode,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0190.md#sym-189199)

<a id="sym-189211"></a>

## SDataprepAssetView::OnGetChildrenForCategoryTree

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 42 · function

```
void SDataprepAssetView::OnGetChildrenForCategoryTree(TSharedRef<EDataprepCategory> InTreeNode,TArray<TSharedRef<EDataprepCategory>> & OutChildren)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-189212"></a>

## SGraphNodeDetailsWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 69 · function

```
SGraphNodeDetailsWidget::SLATE_BEGIN_ARGS(SGraphNodeDetailsWidget)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-189213"></a>

## SGraphNodeDetailsWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 73 · prototype

```
void SGraphNodeDetailsWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0190.md#sym-189189)

<a id="sym-189214"></a>

## SGraphNodeDetailsWidget::ShowDetailsObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 75 · prototype

```
void SGraphNodeDetailsWidget::ShowDetailsObjects(const TArray<UObject * > & Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189194)

<a id="sym-189215"></a>

## SGraphNodeDetailsWidget::SetCanEditProperties

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 77 · function

```
void SGraphNodeDetailsWidget::SetCanEditProperties(bool bInCanEditProperties)
```

Выполняет присваивание bCanEditProperties из bInCanEditProperties. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в bCanEditProperties значение bInCanEditProperties
```

<a id="sym-189216"></a>

## SGraphNodeDetailsWidget::GetCanEditProperties

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 78 · function

```
bool SGraphNodeDetailsWidget::GetCanEditProperties() const
```

AST · строки 78–78

```
78 Возвращает bCanEditProperties
```

<a id="sym-189217"></a>

## SGraphNodeDetailsWidget::GetObjectsShowInDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 79 · function

```
const TArray<TWeakObjectPtr<UObject>> & SGraphNodeDetailsWidget::GetObjectsShowInDetails() const
```

Границы Ctags · строки 79–79

```
79 Возвращает SelectedObjects
```

<a id="sym-189218"></a>

## SGraphNodeDetailsWidget::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 82 · prototype

```
void SGraphNodeDetailsWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189195)

Комментарий исходника

```
SWidget interface
```

<a id="sym-189219"></a>

## SGraphNodeDetailsWidget::UpdateFromObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 87 · prototype

```
void SGraphNodeDetailsWidget::UpdateFromObjects(const TArray<UObject * > & PropertyObjects,bool bSelfUpdate=false)
```

[Разбор связанной реализации](symbols-0190.md#sym-189198)

Комментарий исходника

```
Update the inspector window to show information on the supplied objects
```

<a id="sym-189220"></a>

## SGraphNodeDetailsWidget::AddPropertiesRecursive

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 90 · prototype

```
void SGraphNodeDetailsWidget::AddPropertiesRecursive(FProperty * Property)
```

[Разбор связанной реализации](symbols-0190.md#sym-189196)

Комментарий исходника

```
Add this property and all its child properties to SelectedObjectProperties
```

<a id="sym-189221"></a>

## SGraphNodeDetailsWidget::OnSCSEditorTreeViewSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepAssetView.h, строка 92 · prototype

```
void SGraphNodeDetailsWidget::OnSCSEditorTreeViewSelectionChanged(const TArray<TSharedPtr<FSubobjectEditorTreeNode>> & SelectedNodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-189222"></a>

## DataprepActionWidgetsUtils::GenerateListEntriesFromEnum

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DataprepActionWidgetsUtils.h, строка 14 · function

```
void DataprepActionWidgetsUtils::GenerateListEntriesFromEnum(TArray<TSharedPtr<TTuple<FText,FText,int32>>> & Entries)
```

AST · строки 14–32

```
17 Объявляет — UEnum* Enum = StaticEnum< EnumType >();
19 Объявляет — const int32 NumEnum = Enum->NumEnums() - 1;
20 Вызывает Entries.Empty( NumEnum )
21 Цикл — for ( int32 Index = 0; Index < NumEnum; Index++ )
24   Объявляет — const bool bShouldBeHidden = Enum->HasMetaData( TEXT("Hidden"), Index ) || Enum->HasMetaData( TEXT("Spacer"), Index );
25   Если ( !bShouldBeHidden )
27     Объявляет — FText DisplayText = Enum->GetDisplayNameTextByIndex( Index );
28     Объявляет — FText TooltipText = Enum->GetToolTipTextByIndex( Index );
29     Вызывает Entries.Add( MakeShared< TTuple< FText, FText, int32 > >( DisplayText, TooltipText, Index ) )
```

<a id="sym-189223"></a>

## FDragDropActionNodeImpl::DRAG_DROP_OPERATOR_TYPE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 14 · function

```
FDragDropActionNodeImpl::DRAG_DROP_OPERATOR_TYPE(FDragDropActionNodeImpl,FDragDropActionNode)
```

Границы Ctags · строки 14–22

```
19 Записывает в MouseCursor значение EMouseCursor::None
20 Записывает в bCreateNewWindow значение false
21 Вызывает FDragDropActionNode::Construct()
```

<a id="sym-189224"></a>

## FDragDropActionNodeImpl::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 25 · prototype

```
void FDragDropActionNodeImpl::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189233)

Комментарий исходника

```
FDragDropOperation interface
```

<a id="sym-189225"></a>

## FDragDropActionNodeImpl::OnDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 26 · prototype

```
void FDragDropActionNodeImpl::OnDragged(const class FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189234)

<a id="sym-189226"></a>

## FDragDropActionNodeImpl::OnCursorQuery

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 27 · function

```
FCursorReply FDragDropActionNodeImpl::OnCursorQuery()
```

Возвращает результат FDragDropOperation::OnCursorQuery без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FDragDropOperation::OnCursorQuery()
```

<a id="sym-189227"></a>

## FDragDropActionNodeImpl::GetDefaultDecorator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 28 · function

```
TSharedPtr<SWidget> FDragDropActionNodeImpl::GetDefaultDecorator() const
```

Возвращает результат FDragDropOperation::GetDefaultDecorator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FDragDropOperation::GetDefaultDecorator()
```

<a id="sym-189228"></a>

## FDragDropActionNodeImpl::GetDecoratorPosition

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 29 · function

```
FVector2D FDragDropActionNodeImpl::GetDecoratorPosition() const
```

Возвращает результат FDragDropOperation::GetDecoratorPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FDragDropOperation::GetDecoratorPosition()
```

<a id="sym-189229"></a>

## FDragDropActionNodeImpl::SetDecoratorVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 30 · function

```
void FDragDropActionNodeImpl::SetDecoratorVisibility(bool bVisible)
```

Передаёт управление FDragDropOperation::SetDecoratorVisibility с аргументами bVisible. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает FDragDropOperation::SetDecoratorVisibility(bVisible)
```

<a id="sym-189230"></a>

## FDragDropActionNodeImpl::IsExternalOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 31 · function

```
bool FDragDropActionNodeImpl::IsExternalOperation() const
```

Возвращает результат FDragDropOperation::IsExternalOperation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает FDragDropOperation::IsExternalOperation()
```

<a id="sym-189231"></a>

## FDragDropActionNodeImpl::IsWindowlessOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 32 · function

```
bool FDragDropActionNodeImpl::IsWindowlessOperation() const
```

Возвращает результат FDragDropOperation::IsWindowlessOperation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FDragDropOperation::IsWindowlessOperation()
```

<a id="sym-189232"></a>

## FDragDropActionNode::New

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 39 · function

```
TSharedRef<FDragDropActionNode> FDragDropActionNode::New(const TSharedRef<SDataprepGraphTrackNode> & InTrackNodePtr,const TSharedRef<SDataprepGraphBaseActionNode> & InDraggedNode)
```

AST · строки 39–54

```
41 Объявляет — TSharedPtr<FDragDropActionNodeImpl> OperationImpl = MakeShared<FDragDropActionNodeImpl>();
43 Записывает в OperationImpl->TrackNodePtr значение InTrackNodePtr
44 Записывает в OperationImpl->ActionNodePtr значение InDraggedNode
46 Вызывает OperationImpl->Construct()
48 Вызывает InTrackNodePtr->OnStartNodeDrag(InDraggedNode)
50 Объявляет — TSharedRef<FDragDropActionNode> Operation = MakeShareable(new FDragDropActionNode);
51 Записывает в Operation->Impl значение StaticCastSharedPtr<FDragDropActionNode>(OperationImpl)
53 Возвращает Operation
```

<a id="sym-189233"></a>

## FDragDropActionNodeImpl::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 56 · function

```
void FDragDropActionNodeImpl::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

AST · строки 56–61

```
58 Вызывает TrackNodePtr->OnEndNodeDrag(bDropWasHandled)
60 Вызывает FDragDropOperation::OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-189234"></a>

## FDragDropActionNodeImpl::OnDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/DragDropActionNodeImpl.cpp, строка 63 · function

```
void FDragDropActionNodeImpl::OnDragged(const FDragDropEvent & DragDropEvent)
```

AST · строки 63–70

```
65 Объявляет — const bool bNodeDragged = TrackNodePtr->OnNodeDragged( ActionNodePtr, DragDropEvent.GetScreenSpacePosition(), DragDropEvent.GetCursorDelta() );
67 Записывает в MouseCursor значение bNodeDragged ? EMouseCursor::None : EMouseCursor::SlashedCircle
69 Вызывает FDragDropOperation::OnDragged(DragDropEvent)
```

<a id="sym-189235"></a>

## SDataprepActionBlock::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 21 · function

```
void SDataprepActionBlock::Construct(const FArguments & InArgs,const TSharedRef<FDataprepSchemaActionContext> & InDataprepActionContext)
```

AST · строки 21–71

```
23 Записывает в DataprepActionContext значение InDataprepActionContext
25 Объявляет — const FLinearColor OutlineColor = GetOutlineColor().GetSpecifiedColor();
27 Операция — ChildSlot [ SNew( SVerticalBox ) //The title of the block + SVerticalBox::Slot() .AutoHeight() .Padding(0.f) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding( FMargin( 5.f, 5.f, 5.f, 2.f ) ) [ GetTitleWidget() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 2.f) [ SNew( SSeparator ) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) .Thickness(1.f) .Orientation(EOrientation::Orient_Horizontal) .ColorAndOpacity(FDataprepEditorStyle::GetColor("Dataprep.TextSeparator.Color")) ] //The content of the block + SVerticalBox::Slot() .AutoHeight() .Padding(0.f) [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding( FMargin( 5.f, 0.f, 5.f, 0.f ) ) [ GetContentWidget() ] ] ]
```

<a id="sym-189236"></a>

## SDataprepActionBlock::GetBlockTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 73 · function

```
TSharedRef<SWidget> SDataprepActionBlock::GetBlockTitleWidget()
```

AST · строки 73–103

```
75 Объявляет — const float DefaultPadding = FDataprepEditorStyle::GetFloat( "DataprepAction.Padding" );
77 Возвращает SNew( SVerticalBox ) //The title of the block + SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( DefaultPadding, DefaultPadding, DefaultPadding, 0.f ) ) [ SNew( SConstraintCanvas ) // The background of the title + SConstraintCanvas::Slot() .Anchors( FAnchors( 0.f, 0.f, 1.f, 1.f ) ) .Offset( FMargin() ) [ GetTitleBackgroundWidget() ] // The title of the block + SConstraintCanvas::Slot() .Anchors( FAnchors( 0.5f, 0.5f, 0.5f, 0.5f ) ) .Offset( FMargin() ) .AutoSize( true ) [ GetTitleWidget() ] ]
```

<a id="sym-189237"></a>

## SDataprepActionBlock::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 105 · function

```
FSlateColor SDataprepActionBlock::GetOutlineColor() const
```

Возвращает результат FDataprepEditorStyle::GetColor с аргументами  "DataprepAction.OutlineColor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FDataprepEditorStyle::GetColor( "DataprepAction.OutlineColor" )
```

<a id="sym-189238"></a>

## SDataprepActionBlock::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 110 · function

```
FText SDataprepActionBlock::GetBlockTitle() const
```

AST · строки 110–113

```
112 Возвращает FText::FromString( TEXT("Default Action Block Title") )
```

<a id="sym-189239"></a>

## SDataprepActionBlock::GetTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 115 · function

```
TSharedRef<SWidget> SDataprepActionBlock::GetTitleWidget()
```

AST · строки 115–125

```
117 Объявляет — const float DefaultPadding = FDataprepEditorStyle::GetFloat( "DataprepAction.Padding" );
119 Возвращает SNew( STextBlock ) .Text( GetBlockTitle() ) .TextStyle( &FDataprepEditorStyle::GetWidgetStyle<FTextBlockStyle>( "DataprepActionBlock.TitleTextBlockStyle" ) ) .ColorAndOpacity( FLinearColor( 1.f, 1.f, 1.f ) ) .Margin( FMargin( DefaultPadding ) ) .Justification( ETextJustify::Center )
```

<a id="sym-189240"></a>

## SDataprepActionBlock::GetTitleBackgroundWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 127 · function

```
TSharedRef<SWidget> SDataprepActionBlock::GetTitleBackgroundWidget()
```

AST · строки 127–130

```
129 Возвращает SNew( SColorBlock ).Color( GetOutlineColor().GetSpecifiedColor() )
```

<a id="sym-189241"></a>

## SDataprepActionBlock::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 132 · function

```
TSharedRef<SWidget> SDataprepActionBlock::GetContentWidget()
```

AST · строки 132–135

```
134 Возвращает SNullWidget::NullWidget
```

<a id="sym-189242"></a>

## SDataprepActionBlock::GetContentBackgroundWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 137 · function

```
TSharedRef<SWidget> SDataprepActionBlock::GetContentBackgroundWidget()
```

AST · строки 137–141

```
139 Возвращает SNew( SColorBlock ) .Color( FDataprepEditorStyle::GetColor("DataprepActionBlock.ContentBackgroundColor.Old") )
```

<a id="sym-189243"></a>

## SDataprepActionBlock::PopulateMenuBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 143 · function

```
void SDataprepActionBlock::PopulateMenuBuilder(FMenuBuilder & MenuBuilder)
```

AST · строки 143–157

```
145 Вызывает MenuBuilder.BeginSection( FName( TEXT("NodeSection") ), LOCTEXT("NodeSection", "Common") )
147 Объявляет — FUIAction DeleteAction;
148 Вызывает DeleteAction.ExecuteAction.BindSP( this, &SDataprepActionBlock::DeleteStep )
150 Объявляет — TSharedPtr<FUICommandInfo> DeleteCommand = FGenericCommands::Get().Delete;
151 Вызывает MenuBuilder.AddMenuEntry( DeleteCommand->GetLabel(), DeleteCommand->GetDescription(), DeleteCommand->GetIcon(), DeleteAction )
156 Вызывает MenuBuilder.EndSection()
```

<a id="sym-189244"></a>

## SDataprepActionBlock::DeleteStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.cpp, строка 159 · function

```
void SDataprepActionBlock::DeleteStep()
```

AST · строки 159–174

```
161 Если ( FDataprepSchemaActionContext* ActionContext = DataprepActionContext.Get() )
163   Если ( UDataprepActionAsset* ActionAsset = ActionContext->DataprepActionPtr.Get() )
165     Объявляет — FScopedTransaction Transaction( LOCTEXT("DeleteStepTransaction", "Remove step from action") );
167     Объявляет — int32 ActionIndex = INDEX_NONE;
168     Если ( !FDataprepCoreUtils::RemoveStep( ActionAsset, ActionContext->StepIndex, ActionIndex ) )
170       Вызывает Transaction.Cancel()
```

<a id="sym-189245"></a>

## SDataprepActionBlock::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 15 · function

```
SDataprepActionBlock::SLATE_BEGIN_ARGS(SDataprepActionBlock)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-189246"></a>

## SDataprepActionBlock::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 16 · prototype

```
SDataprepActionBlock::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189247"></a>

## SDataprepActionBlock::ComputeDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 21 · function

```
FVector2D SDataprepActionBlock::ComputeDesiredSize(float) const
```

AST · строки 21–25

```
23 Объявляет — const FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
24 Возвращает FVector2D( FMath::Max(280.f, ChildSize.X) , ChildSize.Y )
```

<a id="sym-189248"></a>

## SDataprepActionBlock::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 31 · prototype

```
FSlateColor SDataprepActionBlock::GetOutlineColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189237)

Комментарий исходника

```
Return the outline color
```

<a id="sym-189249"></a>

## SDataprepActionBlock::GetBlockTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 36 · prototype

```
TSharedRef<SWidget> SDataprepActionBlock::GetBlockTitleWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189236)

Комментарий исходника

```
Return the block title
```

<a id="sym-189250"></a>

## SDataprepActionBlock::GetTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 41 · prototype

```
TSharedRef<SWidget> SDataprepActionBlock::GetTitleWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189239)

Комментарий исходника

```
Return the title widget
```

<a id="sym-189251"></a>

## SDataprepActionBlock::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 48 · prototype

```
FText SDataprepActionBlock::GetBlockTitle() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189238)

Комментарий исходника

```
Return the block title.
This is used in the implementation of SDataprepActionBlock::GetTitleWidget
```

<a id="sym-189252"></a>

## SDataprepActionBlock::GetTitleBackgroundWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 53 · prototype

```
TSharedRef<SWidget> SDataprepActionBlock::GetTitleBackgroundWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189240)

Комментарий исходника

```
Get title background widget
```

<a id="sym-189253"></a>

## SDataprepActionBlock::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 58 · prototype

```
TSharedRef<SWidget> SDataprepActionBlock::GetContentWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189241)

Комментарий исходника

```
Return the content widget
```

<a id="sym-189254"></a>

## SDataprepActionBlock::GetContentBackgroundWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 63 · prototype

```
TSharedRef<SWidget> SDataprepActionBlock::GetContentBackgroundWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189242)

Комментарий исходника

```
Get content background widget
```

<a id="sym-189255"></a>

## SDataprepActionBlock::PopulateMenuBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 69 · prototype

```
void SDataprepActionBlock::PopulateMenuBuilder(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189243)

Комментарий исходника

```
Populate the right click menu by overriding this function.
Call the parent implementation if you want the full menu.
```

<a id="sym-189256"></a>

## SDataprepActionBlock::DeleteStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionBlock.h, строка 76 · prototype

```
void SDataprepActionBlock::DeleteStep()
```

[Разбор связанной реализации](symbols-0190.md#sym-189244)

Комментарий исходника

```
Delete this step
```

<a id="sym-189257"></a>

## DataprepActionStepsWidgetUtils::CreateActionBlock

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 30 · function

```
TSharedRef<SWidget> DataprepActionStepsWidgetUtils::CreateActionBlock(const TSharedRef<FDataprepSchemaActionContext> & InStepData)
```

AST · строки 30–58

```
32 Если ( UDataprepActionStep* ActionStep = InStepData->DataprepActionStepPtr.Get())
34   Объявляет — UDataprepParameterizableObject* StepObject = ActionStep->GetStepObject();
35   Объявляет — UClass* StepType = FDataprepCoreUtils::GetTypeOfActionStep( StepObject );
36   Если ( StepType == UDataprepOperation::StaticClass() )
38     Объявляет — UDataprepOperation* Operation = static_cast<UDataprepOperation*>( StepObject );
39     Возвращает SNew( SDataprepOperation, Operation, InStepData )
41   Иначе
41     Если ( StepType == UDataprepSelectionTransform::StaticClass() )
43       Объявляет — UDataprepSelectionTransform* SelectionTransform = static_cast<UDataprepSelectionTransform*>( StepObject );
44       Возвращает SNew( SDataprepSelectionTransform, SelectionTransform, InStepData )
46     Иначе
46       Если ( StepType == UDataprepFilter::StaticClass() )
48         Объявляет — UDataprepFilter* Filter = static_cast<UDataprepFilter*>( StepObject );
49         Возвращает SNew( SDataprepFilter, *Filter, InStepData )
51       Иначе
51         Если ( StepType == UDataprepFilterNoFetcher::StaticClass() )
53           Объявляет — UDataprepFilterNoFetcher* Filter = static_cast<UDataprepFilterNoFetcher*>( StepObject );
54           Возвращает SNew( SDataprepFilterNoFetcher, *Filter, InStepData )
57 Возвращает SNullWidget::NullWidget
```

<a id="sym-189258"></a>

## SDataprepActionStep::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 61 · function

```
void SDataprepActionStep::Construct(const FArguments & InArgs,const TSharedRef<FDataprepSchemaActionContext> & InStepData)
```

AST · строки 61–78

```
63 Объявляет — const ISlateStyle* DataprepEditorStyle = FSlateStyleRegistry::FindSlateStyle( FDataprepEditorStyle::GetStyleSetName() );
64 Вызывает check( DataprepEditorStyle )
65 Объявляет — const float DefaultPadding = DataprepEditorStyle->GetFloat( "DataprepActionStep.Padding" );
67 Записывает в StepData значение InStepData
69 Операция — ChildSlot [ SNew(SBox) .Padding( FMargin( 0.f/*DefaultPadding, DefaultPadding, DefaultPadding, 0.f*/ ) ) .Content() [ DataprepActionStepsWidgetUtils::CreateActionBlock( InStepData ) ] ]
```

<a id="sym-189259"></a>

## SDataprepActionStep::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 80 · function

```
FReply SDataprepActionStep::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–84

```
83 Возвращает FReply::Unhandled()
```

<a id="sym-189260"></a>

## SDataprepActionStep::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 86 · function

```
FReply SDataprepActionStep::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 86–121

```
88 Вызывает check( StepData )
90 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
92   Объявляет — TUniquePtr<IDataprepMenuActionCollector> ActionCollector = MakeUnique<FDataprepAllMenuActionCollector>();
94   Объявляет — FDataprepSchemaActionContext ActionContext;
95   Записывает в ActionContext.DataprepActionPtr значение StepData->DataprepActionPtr
96   Записывает в ActionContext.DataprepActionStepPtr значение StepData->DataprepActionStepPtr
97   Записывает в ActionContext.StepIndex значение StepData->StepIndex
99   Объявляет — TSharedRef<SDataprepActionMenu> ActionMenu = SNew( SDataprepActionMenu, MoveTemp( ActionCollector ) ) .TransactionText( NSLOCTEXT("SDataprepActionStep", "AddingAStep", "Add a Step to Action") ) .DataprepActionContext( MoveTemp( ActionContext ) );
104   Объявляет — TSharedPtr<IMenu> Menu = FSlateApplication::Get().PushMenu( AsShared(), FWidgetPath(), ActionMenu, MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) );
112   Если (Menu.IsValid() && Menu->GetOwnedWindow().IsValid())
114     Вызывает FSlateApplication::Get().SetKeyboardFocus( ActionMenu->GetFilterTextBox(), EFocusCause::WindowActivate )
117   Возвращает FReply::Handled()
120 Возвращает FReply::Unhandled()
```

<a id="sym-189261"></a>

## SDataprepActionStep::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 123 · function

```
void SDataprepActionStep::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 123–134

```
125 Вызывает check( StepData )
126 Если ( TSharedPtr<FDataprepDragDropOp> DataprepDragDropOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>() )
128   Объявляет — FDataprepSchemaActionContext ActionContext;
129   Записывает в ActionContext.DataprepActionPtr значение StepData->DataprepActionPtr
130   Записывает в ActionContext.DataprepActionStepPtr значение StepData->DataprepActionStepPtr
131   Записывает в ActionContext.StepIndex значение StepData->StepIndex
132   Вызывает DataprepDragDropOp->SetHoveredDataprepActionContext( ActionContext )
```

<a id="sym-189262"></a>

## SDataprepActionStep::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 136 · function

```
void SDataprepActionStep::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 136–142

```
138 Если (TSharedPtr<FDataprepDragDropOp> DataprepDragDropOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>())
140   Вызывает DataprepDragDropOp->SetHoveredDataprepActionContext( TOptional<FDataprepSchemaActionContext>() )
```

<a id="sym-189263"></a>

## SDataprepActionStep::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 144 · function

```
FReply SDataprepActionStep::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 144–151

```
146 Если (TSharedPtr<FDataprepDragDropOp> DataprepDragDropOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>())
148   Возвращает FReply::Handled()
150 Возвращает FReply::Unhandled()
```

<a id="sym-189264"></a>

## SDataprepActionStep::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 153 · function

```
FReply SDataprepActionStep::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 153–161

```
155 Вызывает check( StepData )
156 Если (TSharedPtr<FDataprepDragDropOp> DataprepDragDropOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>())
158   Возвращает DataprepDragDropOp->DroppedOnDataprepActionContext( *StepData.Get() )
160 Возвращает FReply::Unhandled()
```

<a id="sym-189265"></a>

## SDataprepActionSteps::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 164 · function

```
void SDataprepActionSteps::Construct(const FArguments & InArgs,UDataprepActionAsset * InDataprepAction)
```

AST · строки 164–218

```
166 Вызывает SetCursor( EMouseCursor::Default )
168 Записывает в DataprepActionPtr значение InDataprepAction
170 Объявляет — const ISlateStyle* DataprepEditorStyle = FSlateStyleRegistry::FindSlateStyle( FDataprepEditorStyle::GetStyleSetName() );
171 Вызывает check( DataprepEditorStyle )
172 Объявляет — const float DefaultPadding = DataprepEditorStyle->GetFloat( "DataprepAction.Padding" );
174 Вызывает SAssignNew( StepsList, SVerticalBox )
175 Вызывает Refresh()
177 Операция — ChildSlot [ SNew(SBox) .Padding( FMargin( 3 * DefaultPadding ) ) .Content() [ SNew( SConstraintCanvas ) // The outline. This is done by a background image + SConstraintCanvas::Slot() .Anchors( FAnchors( 0.f, 0.f, 1.f, 1.f ) ) .Offset( FMargin() ) [ SNew( SColorBlock ) .Color( DataprepEditorStyle->GetColor( "DataprepAction.OutlineColor" ) ) ] // The background color + SConstraintCanvas::Slot() .Anchors( FAnchors( 0.f, 0.f, 1.f, 1.f ) ) .Offset( FMargin( DefaultPadding ) ) [ SNew( SColorBlock ) .Color( DataprepEditorStyle->GetColor( "DataprepActionSteps.BackgroundColor" ) ) ] // The Steps + SConstraintCanvas::Slot() .Anchors( FAnchors( 0.f, 0.f, 1.f, 1.f ) ) .Offset( FMargin() ) .AutoSize( true ) [ StepsList.ToSharedRef() ] ] ]
214 Если ( InDataprepAction )
216   Вызывает InDataprepAction->GetOnStepsOrderChanged().AddSP( this, &SDataprepActionSteps::OnStepsOrderChanged )
```

<a id="sym-189266"></a>

## SDataprepActionSteps::OnStepsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 220 · function

```
void SDataprepActionSteps::OnStepsOrderChanged()
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает Refresh()
```

<a id="sym-189267"></a>

## SDataprepActionSteps::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.cpp, строка 225 · function

```
void SDataprepActionSteps::Refresh()
```

AST · строки 225–258

```
227 Объявляет — UDataprepActionAsset* DataprepAction = DataprepActionPtr.Get();
228 Если ( DataprepAction && StepsList )
230   Объявляет — const int32 NumberOfStep = DataprepAction->GetStepsCount();
231   Вызывает StepsList->ClearChildren()
233   Цикл — for ( int32 i = 0; i < NumberOfStep; i++ )
235     Объявляет — TSharedRef< FDataprepSchemaActionContext > StepData = MakeShared< FDataprepSchemaActionContext >();
236     Записывает в StepData->DataprepActionPtr значение DataprepActionPtr
237     Записывает в StepData->DataprepActionStepPtr значение DataprepAction->GetStep( i )
238     Записывает в StepData->StepIndex значение i
240     Операция — StepsList->AddSlot() .AutoHeight() [ SNew( SDataprepActionStep, StepData ) ]
248   Объявляет — TSharedRef< FDataprepSchemaActionContext > StepData = MakeShared< FDataprepSchemaActionContext >();
249   Записывает в StepData->DataprepActionPtr значение DataprepActionPtr
250   Записывает в StepData->DataprepActionStepPtr значение nullptr
251   Записывает в StepData->StepIndex значение INDEX_NONE
252   Операция — StepsList->AddSlot() .AutoHeight() [ SNew( SDataprepActionStep, StepData ) ]
```

<a id="sym-189268"></a>

## SDataprepActionStep::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 19 · function

```
SDataprepActionStep::SLATE_BEGIN_ARGS(SDataprepActionStep)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-189269"></a>

## SDataprepActionStep::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 20 · prototype

```
SDataprepActionStep::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189270"></a>

## SDataprepActionStep::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 22 · prototype

```
void SDataprepActionStep::Construct(const FArguments & InArgs,const TSharedRef<FDataprepSchemaActionContext> & InStepData)
```

[Разбор связанной реализации](symbols-0190.md#sym-189258)

<a id="sym-189271"></a>

## SDataprepActionStep::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 25 · prototype

```
FReply SDataprepActionStep::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189259)

Комментарий исходника

```
SWidget Interface
```

<a id="sym-189272"></a>

## SDataprepActionStep::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 26 · prototype

```
FReply SDataprepActionStep::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189260)

<a id="sym-189273"></a>

## SDataprepActionStep::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 27 · prototype

```
void SDataprepActionStep::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189261)

<a id="sym-189274"></a>

## SDataprepActionStep::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 28 · prototype

```
void SDataprepActionStep::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189262)

<a id="sym-189275"></a>

## SDataprepActionStep::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 29 · prototype

```
FReply SDataprepActionStep::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189263)

<a id="sym-189276"></a>

## SDataprepActionStep::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 30 · prototype

```
FReply SDataprepActionStep::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189264)

<a id="sym-189277"></a>

## SDataprepActionSteps::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 44 · function

```
SDataprepActionSteps::SLATE_BEGIN_ARGS(SDataprepActionSteps)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-189278"></a>

## SDataprepActionSteps::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 45 · prototype

```
SDataprepActionSteps::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189279"></a>

## SDataprepActionSteps::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 47 · prototype

```
void SDataprepActionSteps::Construct(const FArguments & InArgs,UDataprepActionAsset * InDataprepAction)
```

[Разбор связанной реализации](symbols-0190.md#sym-189265)

<a id="sym-189280"></a>

## SDataprepActionSteps::OnStepsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 51 · prototype

```
void SDataprepActionSteps::OnStepsOrderChanged()
```

[Разбор связанной реализации](symbols-0190.md#sym-189266)

<a id="sym-189281"></a>

## SDataprepActionSteps::Refresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepActionSteps.h, строка 54 · prototype

```
void SDataprepActionSteps::Refresh()
```

[Разбор связанной реализации](symbols-0190.md#sym-189267)

Комментарий исходника

```
Update the display of the steps
```

<a id="sym-189282"></a>

## SDataprepBoolFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepBoolFilter.cpp, строка 7 · function

```
void SDataprepBoolFilter::Construct(const FArguments & InArgs,UDataprepBoolFilter & InFilter)
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-189283"></a>

## SDataprepBoolFilter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepBoolFilter.h, строка 11 · function

```
SDataprepBoolFilter::SLATE_BEGIN_ARGS(SDataprepBoolFilter)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-189284"></a>

## SDataprepBoolFilter::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepBoolFilter.h, строка 12 · prototype

```
SDataprepBoolFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189285"></a>

## SDataprepBoolFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepBoolFilter.h, строка 14 · prototype

```
void SDataprepBoolFilter::Construct(const FArguments & InArgs,UDataprepBoolFilter & InFilter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189282)

<a id="sym-189286"></a>

## SDataprepFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 25 · function

```
void SDataprepFilter::Construct(const FArguments & InArgs,UDataprepFilter & InFilter,const TSharedRef<FDataprepSchemaActionContext> & InDataprepActionContext)
```

AST · строки 25–35

```
27 Записывает в Filter значение &InFilter
29 Объявляет — TAttribute<FText> TooltipTextAttribute = MakeAttributeSP( this, &SDataprepFilter::GetTooltipText );
30 Вызывает SetToolTipText( TooltipTextAttribute )
32 Записывает в bIsPreviewed значение InArgs._IsPreviewed
34 Вызывает SDataprepActionBlock::Construct( SDataprepActionBlock::FArguments(), InDataprepActionContext )
```

<a id="sym-189287"></a>

## SDataprepFilter::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 37 · function

```
void SDataprepFilter::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 37–46

```
39 Если ( DetailsView.IsValid() && Filter )
41   Если ( UDataprepFetcher* Fetcher = Filter->GetFetcher() )
43     Вызывает DetailsView->SetObjectToDisplay( *Fetcher )
```

<a id="sym-189288"></a>

## SDataprepFilter::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 48 · function

```
FSlateColor SDataprepFilter::GetOutlineColor() const
```

AST · строки 48–56

```
50 Если ( bIsPreviewed )
52   Возвращает FDataprepEditorStyle::GetColor( "Graph.ActionStepNode.PreviewColor" )
55 Возвращает FDataprepEditorStyle::GetColor( "DataprepActionStep.Filter.OutlineColor" )
```

<a id="sym-189289"></a>

## SDataprepFilter::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 58 · function

```
FText SDataprepFilter::GetBlockTitle() const
```

AST · строки 58–76

```
60 Если ( Filter )
62   Объявляет — UDataprepFetcher* Fetcher = Filter->GetFetcher();
63   Если ( Fetcher )
65     Если ( Filter->IsExcludingResult() )
67       Возвращает FText::Format( LOCTEXT("ExcludingFilterTitle", "Exclude by {0}"), { Fetcher->GetNodeDisplayFetcherName() } )
69     Иначе
71       Возвращает FText::Format( LOCTEXT("SelectingFilterTitle", "Filter by {0}"), { Fetcher->GetNodeDisplayFetcherName() })
75 Возвращает LOCTEXT("DefaultFilterTitle", "Unknow Filter Type")
```

<a id="sym-189290"></a>

## SDataprepFilter::GetTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 78 · function

```
TSharedRef<SWidget> SDataprepFilter::GetTitleWidget()
```

AST · строки 78–110

```
80 Объявляет — const ISlateStyle* DataprepEditorStyle = FSlateStyleRegistry::FindSlateStyle( FDataprepEditorStyle::GetStyleSetName() );
81 Вызывает check( DataprepEditorStyle )
82 Объявляет — const float DefaultPadding = DataprepEditorStyle->GetFloat( "DataprepAction.Padding" );
83 Объявляет — TSharedRef<SWidget> DefaultTitle = SNew( STextBlock ) .Text( this, &SDataprepFilter::GetBlockTitle ) .TextStyle( &DataprepEditorStyle->GetWidgetStyle<FTextBlockStyle>( "DataprepActionBlock.TitleTextBlockStyle" ) ) .ColorAndOpacity( FLinearColor( 1.f, 1.f, 1.f ) ) .Margin( FMargin( DefaultPadding ) ) .Justification( ETextJustify::Center );
91 Если ( bIsPreviewed )
93   Возвращает SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ DefaultTitle ] + SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 2.0f, 4.0f, 0.0f, 0.0f ) ) [ SNew( STextBlock ) .TextStyle( &DataprepEditorStyle->GetWidgetStyle<FTextBlockStyle>( "DataprepActionBlock.PreviewTextBlockStyle" ) ) .Text( LOCTEXT("PreviewLabel", "Previewing") ) ]
109 Возвращает DefaultTitle
```

<a id="sym-189291"></a>

## SDataprepFilter::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 112 · function

```
TSharedRef<SWidget> SDataprepFilter::GetContentWidget()
```

AST · строки 112–154

```
114 Объявляет — TSharedPtr< SWidget > FilterWidget = SNullWidget::NullWidget;
116 Если ( Filter )
118   Объявляет — UClass* Class = Filter->GetClass();
120   Если ( Class == UDataprepStringFilter::StaticClass() )
122     Вызывает SAssignNew( FilterWidget, SDataprepStringFilter< UDataprepStringFilter >, *StaticCastPtr< UDataprepStringFilter>( Filter ) )
124   Иначе
124     Если (Class == UDataprepStringsArrayFilter::StaticClass())
126       Вызывает SAssignNew(FilterWidget, SDataprepStringFilter< UDataprepStringsArrayFilter >, *StaticCastPtr<UDataprepStringsArrayFilter>(Filter))
128     Иначе
128       Если ( Class == UDataprepBoolFilter::StaticClass() )
130         Вызывает SAssignNew( FilterWidget, SDataprepBoolFilter, *StaticCastPtr< UDataprepBoolFilter >( Filter ) )
132       Иначе
132         Если (Class == UDataprepFloatFilter::StaticClass())
134           Вызывает SAssignNew( FilterWidget, SDataprepFloatFilter, *StaticCastPtr< UDataprepFloatFilter >( Filter ) )
136         Иначе
136           Если (Class == UDataprepIntegerFilter::StaticClass())
138             Вызывает SAssignNew(FilterWidget, SDataprepIntegerFilter, *StaticCastPtr<UDataprepIntegerFilter>(Filter))
142 Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ FilterWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew( DetailsView, SDataprepDetailsView ) .Object( Filter ? Filter->GetFetcher() : nullptr ) ]
```

<a id="sym-189292"></a>

## SDataprepFilter::PopulateMenuBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 156 · function

```
void SDataprepFilter::PopulateMenuBuilder(FMenuBuilder & MenuBuilder)
```

AST · строки 156–170

```
158 Вызывает SDataprepActionBlock::PopulateMenuBuilder( MenuBuilder )
160 Вызывает MenuBuilder.BeginSection( FName( TEXT("FilterSection") ), LOCTEXT("FilterSection", "Filter") )
162 Объявляет — FUIAction InverseFilterAction;
163 Вызывает InverseFilterAction.ExecuteAction.BindSP( this, &SDataprepFilter::InverseFilter )
164 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InverseFilter", "Inverse Selection"), LOCTEXT("InverseFilterTooltip", "Inverse the resulting selection"), FSlateIcon(), InverseFilterAction )
169 Вызывает MenuBuilder.EndSection()
```

<a id="sym-189293"></a>

## SDataprepFilter::InverseFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 172 · function

```
void SDataprepFilter::InverseFilter()
```

AST · строки 172–179

```
174 Если ( Filter )
176   Объявляет — FScopedTransaction Transaction( LOCTEXT("InverseFilterTransaction", "Inverse the filter") );
177   Вызывает Filter->SetIsExcludingResult( !Filter->IsExcludingResult() )
```

<a id="sym-189294"></a>

## SDataprepFilter::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 181 · function

```
FText SDataprepFilter::GetTooltipText() const
```

AST · строки 181–193

```
183 Объявляет — FText TooltipText;
184 Если ( Filter )
186   Объявляет — UDataprepFetcher* Fetcher = Filter->GetFetcher();
187   Если ( Fetcher )
189     Записывает в TooltipText значение Fetcher->GetTooltipText()
192 Возвращает TooltipText
```

<a id="sym-189295"></a>

## SDataprepFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 195 · function

```
void SDataprepFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Filter . Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает Collector.AddReferencedObject( Filter )
```

<a id="sym-189296"></a>

## SDataprepFilterNoFetcher::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 201 · function

```
void SDataprepFilterNoFetcher::Construct(const FArguments & InArgs,UDataprepFilterNoFetcher & InFilter,const TSharedRef<FDataprepSchemaActionContext> & InDataprepActionContext)
```

AST · строки 201–211

```
203 Записывает в Filter значение &InFilter
205 Объявляет — TAttribute<FText> TooltipTextAttribute = MakeAttributeSP( this, &SDataprepFilterNoFetcher::GetTooltipText );
206 Вызывает SetToolTipText( TooltipTextAttribute )
208 Записывает в bIsPreviewed значение InArgs._IsPreviewed
210 Вызывает SDataprepActionBlock::Construct( SDataprepActionBlock::FArguments(), InDataprepActionContext )
```

<a id="sym-189297"></a>

## SDataprepFilterNoFetcher::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 213 · function

```
void SDataprepFilterNoFetcher::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 213–219

```
215 Если ( DetailsView.IsValid() && Filter )
217   Вызывает DetailsView->SetObjectToDisplay( *Filter )
```

<a id="sym-189298"></a>

## SDataprepFilterNoFetcher::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 221 · function

```
FSlateColor SDataprepFilterNoFetcher::GetOutlineColor() const
```

AST · строки 221–229

```
223 Если ( bIsPreviewed )
225   Возвращает FDataprepEditorStyle::GetColor( "Graph.ActionStepNode.PreviewColor" )
228 Возвращает FDataprepEditorStyle::GetColor( "DataprepActionStep.Filter.OutlineColor" )
```

<a id="sym-189299"></a>

## SDataprepFilterNoFetcher::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 231 · function

```
FText SDataprepFilterNoFetcher::GetBlockTitle() const
```

AST · строки 231–245

```
233 Если ( Filter )
235   Если ( Filter->IsExcludingResult() )
237     Возвращает FText::Format( LOCTEXT("ExcludingFilterTitle", "Exclude by {0}"), { Filter->GetNodeDisplayFilterName() } )
239   Иначе
241     Возвращает FText::Format( LOCTEXT("SelectingFilterTitle", "Filter by {0}"), { Filter->GetNodeDisplayFilterName() })
244 Возвращает LOCTEXT("DefaultFilterTitle", "Unknow Filter Type")
```

<a id="sym-189300"></a>

## SDataprepFilterNoFetcher::GetTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 247 · function

```
TSharedRef<SWidget> SDataprepFilterNoFetcher::GetTitleWidget()
```

AST · строки 247–279

```
249 Объявляет — const ISlateStyle* DataprepEditorStyle = FSlateStyleRegistry::FindSlateStyle( FDataprepEditorStyle::GetStyleSetName() );
250 Вызывает check( DataprepEditorStyle )
251 Объявляет — const float DefaultPadding = DataprepEditorStyle->GetFloat( "DataprepAction.Padding" );
252 Объявляет — TSharedRef<SWidget> DefaultTitle = SNew( STextBlock ) .Text( this, &SDataprepFilterNoFetcher::GetBlockTitle ) .TextStyle( &DataprepEditorStyle->GetWidgetStyle<FTextBlockStyle>( "DataprepActionBlock.TitleTextBlockStyle" ) ) .ColorAndOpacity( FLinearColor( 1.f, 1.f, 1.f ) ) .Margin( FMargin( DefaultPadding ) ) .Justification( ETextJustify::Center );
260 Если ( bIsPreviewed )
262   Возвращает SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ DefaultTitle ] + SVerticalBox::Slot() .AutoHeight() .Padding( FMargin( 2.0f, 4.0f, 0.0f, 0.0f ) ) [ SNew( STextBlock ) .TextStyle( &DataprepEditorStyle->GetWidgetStyle<FTextBlockStyle>( "DataprepActionBlock.PreviewTextBlockStyle" ) ) .Text( LOCTEXT("PreviewLabel", "Previewing") ) ]
278 Возвращает DefaultTitle
```

<a id="sym-189301"></a>

## SDataprepFilterNoFetcher::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 281 · function

```
TSharedRef<SWidget> SDataprepFilterNoFetcher::GetContentWidget()
```

AST · строки 281–306

```
283 Объявляет — TSharedPtr< SWidget > FilterWidget = SNullWidget::NullWidget;
285 Если ( Filter )
287   Объявляет — UClass* Class = Filter->GetClass();
288   Если ( Class == UDataprepObjectSelectionFilter::StaticClass() )
290     Вызывает SAssignNew(FilterWidget, SDataprepObjectSelectionFilter, *StaticCastPtr< UDataprepObjectSelectionFilter>( Filter ) )
294 Возвращает SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ FilterWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew( DetailsView, SDataprepDetailsView ) .Object( Filter ) ]
```

<a id="sym-189302"></a>

## SDataprepFilterNoFetcher::PopulateMenuBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 308 · function

```
void SDataprepFilterNoFetcher::PopulateMenuBuilder(FMenuBuilder & MenuBuilder)
```

AST · строки 308–322

```
310 Вызывает SDataprepActionBlock::PopulateMenuBuilder( MenuBuilder )
312 Вызывает MenuBuilder.BeginSection( FName( TEXT("FilterSection") ), LOCTEXT("FilterSection", "Filter") )
314 Объявляет — FUIAction InverseFilterAction;
315 Вызывает InverseFilterAction.ExecuteAction.BindSP( this, &SDataprepFilterNoFetcher::InverseFilter )
316 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("InverseFilter", "Inverse Selection"), LOCTEXT("InverseFilterTooltip", "Inverse the resulting selection"), FSlateIcon(), InverseFilterAction )
321 Вызывает MenuBuilder.EndSection()
```

<a id="sym-189303"></a>

## SDataprepFilterNoFetcher::InverseFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 324 · function

```
void SDataprepFilterNoFetcher::InverseFilter()
```

AST · строки 324–331

```
326 Если ( Filter )
328   Объявляет — FScopedTransaction Transaction( LOCTEXT("InverseFilterTransaction", "Inverse the filter") );
329   Вызывает Filter->SetIsExcludingResult( !Filter->IsExcludingResult() )
```

<a id="sym-189304"></a>

## SDataprepFilterNoFetcher::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 333 · function

```
FText SDataprepFilterNoFetcher::GetTooltipText() const
```

AST · строки 333–341

```
335 Объявляет — FText TooltipText;
336 Если ( Filter )
338   Записывает в TooltipText значение Filter->GetTooltipText()
340 Возвращает TooltipText
```

<a id="sym-189305"></a>

## SDataprepFilterNoFetcher::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.cpp, строка 343 · function

```
void SDataprepFilterNoFetcher::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Filter . Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает Collector.AddReferencedObject( Filter )
```

<a id="sym-189306"></a>

## SDataprepFilter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 18 · function

```
SDataprepFilter::SLATE_BEGIN_ARGS(SDataprepFilter)
```

AST · строки 18–20

```
19 Инициализирует — : _IsPreviewed(false)
20 Пустое тело функции.
```

<a id="sym-189307"></a>

## SDataprepFilter::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 21 · prototype

```
SDataprepFilter::SLATE_ARGUMENT(bool,IsPreviewed)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189308"></a>

## SDataprepFilter::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 26 · prototype

```
void SDataprepFilter::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189287)

<a id="sym-189309"></a>

## SDataprepFilter::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 31 · prototype

```
FSlateColor SDataprepFilter::GetOutlineColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189288)

Комментарий исходника

```
SDataprepActionBlock interface
```

<a id="sym-189310"></a>

## SDataprepFilter::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 32 · prototype

```
FText SDataprepFilter::GetBlockTitle() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189289)

<a id="sym-189311"></a>

## SDataprepFilter::GetTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 33 · prototype

```
TSharedRef<SWidget> SDataprepFilter::GetTitleWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189290)

<a id="sym-189312"></a>

## SDataprepFilter::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 34 · prototype

```
TSharedRef<SWidget> SDataprepFilter::GetContentWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189291)

<a id="sym-189313"></a>

## SDataprepFilter::PopulateMenuBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 35 · prototype

```
void SDataprepFilter::PopulateMenuBuilder(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189292)

<a id="sym-189314"></a>

## SDataprepFilter::InverseFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 40 · prototype

```
void SDataprepFilter::InverseFilter()
```

[Разбор связанной реализации](symbols-0190.md#sym-189293)

<a id="sym-189315"></a>

## SDataprepFilter::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 42 · prototype

```
FText SDataprepFilter::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189294)

<a id="sym-189316"></a>

## SDataprepFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 45 · prototype

```
void SDataprepFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189295)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189317"></a>

## SDataprepFilter::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 46 · function

```
FString SDataprepFilter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает TEXT("SDataprepFilter")
```

<a id="sym-189318"></a>

## SDataprepFilterNoFetcher::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 61 · function

```
SDataprepFilterNoFetcher::SLATE_BEGIN_ARGS(SDataprepFilterNoFetcher)
```

AST · строки 61–63

```
62 Инициализирует — : _IsPreviewed(false)
63 Пустое тело функции.
```

<a id="sym-189319"></a>

## SDataprepFilterNoFetcher::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 64 · prototype

```
SDataprepFilterNoFetcher::SLATE_ARGUMENT(bool,IsPreviewed)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189320"></a>

## SDataprepFilterNoFetcher::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 69 · prototype

```
void SDataprepFilterNoFetcher::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189297)

<a id="sym-189321"></a>

## SDataprepFilterNoFetcher::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 74 · prototype

```
FSlateColor SDataprepFilterNoFetcher::GetOutlineColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189298)

Комментарий исходника

```
SDataprepActionBlock interface
```

<a id="sym-189322"></a>

## SDataprepFilterNoFetcher::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 75 · prototype

```
FText SDataprepFilterNoFetcher::GetBlockTitle() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189299)

<a id="sym-189323"></a>

## SDataprepFilterNoFetcher::GetTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 76 · prototype

```
TSharedRef<SWidget> SDataprepFilterNoFetcher::GetTitleWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189300)

<a id="sym-189324"></a>

## SDataprepFilterNoFetcher::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 77 · prototype

```
TSharedRef<SWidget> SDataprepFilterNoFetcher::GetContentWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189301)

<a id="sym-189325"></a>

## SDataprepFilterNoFetcher::PopulateMenuBuilder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 78 · prototype

```
void SDataprepFilterNoFetcher::PopulateMenuBuilder(class FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189302)

<a id="sym-189326"></a>

## SDataprepFilterNoFetcher::InverseFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 83 · prototype

```
void SDataprepFilterNoFetcher::InverseFilter()
```

[Разбор связанной реализации](symbols-0190.md#sym-189303)

<a id="sym-189327"></a>

## SDataprepFilterNoFetcher::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 85 · prototype

```
FText SDataprepFilterNoFetcher::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189304)

<a id="sym-189328"></a>

## SDataprepFilterNoFetcher::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 88 · prototype

```
void SDataprepFilterNoFetcher::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189305)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189329"></a>

## SDataprepFilterNoFetcher::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFilter.h, строка 89 · function

```
FString SDataprepFilterNoFetcher::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepFilterNoFetcher". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает TEXT("SDataprepFilterNoFetcher")
```

<a id="sym-189330"></a>

## SDataprepFloatFilterUtils::PostEditChainProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 22 · function

```
void SDataprepFloatFilterUtils::PostEditChainProperty(UDataprepFloatFilter * Filter,FName PropertyName)
```

AST · строки 22–36

```
24 Если ( Filter )
26   Объявляет — FProperty* Property = Filter->GetClass()->FindPropertyByName( PropertyName );
27   Вызывает check( Property )
29   Объявляет — FEditPropertyChain EditChain;
30   Вызывает EditChain.AddHead( Property )
31   Вызывает EditChain.SetActivePropertyNode( Property )
32   Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
33   Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
34   Вызывает Filter->PostEditChangeChainProperty( EditChangeChainEvent )
```

<a id="sym-189331"></a>

## SDataprepFloatFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 39 · function

```
void SDataprepFloatFilter::Construct(const FArguments & InArgs,UDataprepFloatFilter & InFilter)
```

AST · строки 39–85

```
41 Записывает в Filter значение &InFilter
42 Записывает в OldEqualValue значение Filter->GetEqualValue()
43 Записывает в OldTolerance значение Filter->GetTolerance()
45 Вызывает DataprepActionWidgetsUtils::GenerateListEntriesFromEnum< EDataprepFloatMatchType >( FloatMatchingOptions )
47 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( Filter ) )
49   Объявляет — UClass* FilterClass = InFilter.GetClass();
52   Объявляет — FName PropertyName = FName( TEXT("FloatMatchingCriteria") );
53   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
54   Вызывает check( Property )
55   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
56   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
58   Записывает в MatchingCriteriaParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain )
62   Объявляет — FName PropertyName = FName( TEXT("EqualValue") );
63   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
64   Вызывает check( Property )
65   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
66   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
68   Записывает в EqualValueParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain )
72   Объявляет — FName PropertyName = FName( TEXT("Tolerance") );
73   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
74   Вызывает check( Property )
75   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
76   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
78   Записывает в ToleranceParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain )
81   Записывает в OnParameterizationStatusForObjectsChangedHandle значение DataprepAsset->OnParameterizedObjectsStatusChanged.AddSP( this, &SDataprepFloatFilter::OnParameterizationStatusForObjectsChanged )
84 Вызывает UpdateVisualDisplay()
```

<a id="sym-189332"></a>

## SDataprepFloatFilter::~SDataprepFloatFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 87 · function

```
SDataprepFloatFilter::~SDataprepFloatFilter()
```

AST · строки 87–93

```
89 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( Filter ) )
91   Вызывает DataprepAsset->OnParameterizedObjectsStatusChanged.Remove( OnParameterizationStatusForObjectsChangedHandle )
```

<a id="sym-189333"></a>

## SDataprepFloatFilter::UpdateVisualDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 95 · function

```
void SDataprepFloatFilter::UpdateVisualDisplay()
```

AST · строки 95–238

```
97 Объявляет — TSharedPtr<SHorizontalBox> MatchingCriteriaHorizontalBox;
98 Объявляет — TSharedPtr<SHorizontalBox> EqualValueHorizontalBox;
99 Объявляет — TSharedPtr<SHorizontalBox> ToleranceHorizontalBox;
101 Операция — ChildSlot [ SNew( SBox ) .MinDesiredWidth( 400.f ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding( 5.f ) [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepFloatFilter::OnGetContextMenuForMatchingCriteria ) [ SAssignNew( MatchingCriteriaHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SAssignNew( FloatMatchingCriteriaWidget, SComboBox< TSharedPtr< FListEntry > > ) .OptionsSource( &FloatMatchingOptions ) .OnGenerateWidget( this, &SDataprepFloatFilter::OnGenerateWidgetForMatchingCriteria ) .OnSelectionChanged( this, &SDataprepFloatFilter::OnSelectedCriteriaChanged ) .OnComboBoxOpening( this, &SDataprepFloatFilter::OnCriteriaComboBoxOpenning ) [ SNew( STextBlock ) .Text( this, &SDataprepFloatFilter::GetSelectedCriteriaText ) .ToolTipText( this, &SDataprepFloatFilter::GetSelectedCriteriaTooltipText ) .Justification( ETextJustify::Center ) ] ] ] ] + SHorizontalBox::Slot() .Padding( 5.f ) [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepFloatFilter::OnGetContextMenuForEqualValue ) [ SAssignNew( EqualValueHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SSpinBox<float> ) .Value( this, &SDataprepFloatFilter::GetEqualValue ) .OnValueChanged( this, &SDataprepFloatFilter::OnEqualValueChanged ) .OnValueCommitted( this, &SDataprepFloatFilter::OnEqualValueComitted ) .Justification( ETextJustify::Center ) .MinValue( TOptional< float >() ) .MaxValue( TOptional< float >() ) .ContextMenuExtender( this, &SDataprepFloatFilter::ExtendContextMenuForEqualValueBox ) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepFloatFilter::OnGetContextMenuForTolerance ) [ SNew(SHorizontalBox) .Visibility( this, &SDataprepFloatFilter::GetToleranceRowVisibility ) + SHorizontalBox::Slot() .AutoWidth() .VAlign( VAlign_Center ) .Padding( 5.f ) [ SAssignNew( ToleranceHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( STextBlock ) .Text( LOCTEXT("ToleranceText", "Tolerance") ) .ToolTipText(this, &SDataprepFloatFilter::GetSelectedCriteriaTooltipText) .Justification( ETextJustify::Center ) ] ] + SHorizontalBox::Slot() .Padding( 5.f ) [ SNew( SSpinBox<float> ) .Value( this, &SDataprepFloatFilter::GetTolerance ) .OnValueChanged( this, &SDataprepFloatFilter::OnToleranceChanged ) .OnValueCommitted( this, &SDataprepFloatFilter::OnToleranceComitted ) .Justification( ETextJustify::Center ) .MinValue( 0.f ) .MaxValue( TOptional< float >() ) .ContextMenuExtender( this, &SDataprepFloatFilter::ExtendContextMenuForToleranceBox ) ] ] ] ] ]
194 Если ( MatchingCriteriaParameterizationActionData && MatchingCriteriaParameterizationActionData->IsValid() )
196   Если ( MatchingCriteriaParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, MatchingCriteriaParameterizationActionData->PropertyChain ) )
198     Операция — MatchingCriteriaHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, MatchingCriteriaParameterizationActionData->DataprepAsset, Filter, MatchingCriteriaParameterizationActionData->PropertyChain ) ]
209 Если ( EqualValueParameterizationActionData && EqualValueParameterizationActionData->IsValid() )
211   Если ( EqualValueParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, EqualValueParameterizationActionData->PropertyChain ) )
213     Операция — EqualValueHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, EqualValueParameterizationActionData->DataprepAsset, Filter, EqualValueParameterizationActionData->PropertyChain ) ]
224 Если ( ToleranceParameterizationActionData && ToleranceParameterizationActionData->IsValid() )
226   Если ( ToleranceParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, ToleranceParameterizationActionData->PropertyChain ) )
228     Операция — ToleranceHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, ToleranceParameterizationActionData->DataprepAsset, Filter, ToleranceParameterizationActionData->PropertyChain ) ]
```

<a id="sym-189334"></a>

## SDataprepFloatFilter::OnGenerateWidgetForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 240 · function

```
TSharedRef<SWidget> SDataprepFloatFilter::OnGenerateWidgetForMatchingCriteria(TSharedPtr<FListEntry> ListEntry) const
```

AST · строки 240–245

```
242 Возвращает SNew( STextBlock ) .Text( ListEntry->Get<0>() ) .ToolTipText( ListEntry->Get<1>() )
```

<a id="sym-189335"></a>

## SDataprepFloatFilter::GetSelectedCriteriaText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 247 · function

```
FText SDataprepFloatFilter::GetSelectedCriteriaText() const
```

AST · строки 247–252

```
249 Вызывает check( Filter )
250 Объявляет — UEnum* Enum = StaticEnum< EDataprepFloatMatchType >();
251 Возвращает Enum->GetDisplayNameTextByValue( static_cast<uint8>( Filter->GetFloatMatchingCriteria() ) )
```

<a id="sym-189336"></a>

## SDataprepFloatFilter::GetSelectedCriteriaTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 254 · function

```
FText SDataprepFloatFilter::GetSelectedCriteriaTooltipText() const
```

AST · строки 254–259

```
256 Вызывает check( Filter )
257 Объявляет — UEnum* Enum = StaticEnum< EDataprepFloatMatchType >();
258 Возвращает Enum->GetToolTipTextByIndex( Enum->GetIndexByValue( static_cast<uint8>( Filter->GetFloatMatchingCriteria() ) ) )
```

<a id="sym-189337"></a>

## SDataprepFloatFilter::OnSelectedCriteriaChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 261 · function

```
void SDataprepFloatFilter::OnSelectedCriteriaChanged(TSharedPtr<FListEntry> ListEntry,ESelectInfo::Type SelectionType)
```

AST · строки 261–274

```
263 Вызывает check( Filter )
264 Объявляет — UEnum* Enum = StaticEnum< EDataprepFloatMatchType >();
265 Объявляет — EDataprepFloatMatchType FloatMatchType = static_cast< EDataprepFloatMatchType >( Enum->GetValueByIndex( ListEntry->Get<2>() ) );
267 Если ( FloatMatchType != Filter->GetFloatMatchingCriteria() )
269   Объявляет — FScopedTransaction Transaction( LOCTEXT("SelectionCriteriaChangedTransaction", "Changed the Float Selection Criteria") );
270   Вызывает Filter->SetFloatMatchingCriteria( FloatMatchType )
272   Вызывает SDataprepFloatFilterUtils::PostEditChainProperty( Filter, TEXT("FloatMatchingCriteria") )
```

<a id="sym-189338"></a>

## SDataprepFloatFilter::OnCriteriaComboBoxOpenning

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 276 · function

```
void SDataprepFloatFilter::OnCriteriaComboBoxOpenning()
```

AST · строки 276–294

```
278 Вызывает check( Filter )
279 Объявляет — UEnum* Enum = StaticEnum< EDataprepFloatMatchType >();
280 Объявляет — int32 EnumValueMapping = Enum->GetIndexByValue( static_cast<uint8>( Filter->GetFloatMatchingCriteria() ) );
282 Объявляет — TSharedPtr<FListEntry> ItemToSelect;
283 Перебор — for ( const TSharedPtr<FListEntry>& Entry : FloatMatchingOptions )
285   Если ( Entry->Get<2>() == EnumValueMapping )
287     Записывает в ItemToSelect значение Entry
288     Выходит из ближайшего цикла или switch — break;
292 Вызывает check( FloatMatchingCriteriaWidget )
293 Вызывает FloatMatchingCriteriaWidget->SetSelectedItem( ItemToSelect )
```

<a id="sym-189339"></a>

## SDataprepFloatFilter::OnGetContextMenuForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 296 · function

```
TSharedPtr<SWidget> SDataprepFloatFilter::OnGetContextMenuForMatchingCriteria()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  MatchingCriteriaParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает FDataprepEditorUtils::MakeContextMenu( MatchingCriteriaParameterizationActionData )
```

<a id="sym-189340"></a>

## SDataprepFloatFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 301 · function

```
void SDataprepFloatFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Filter . Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает Collector.AddReferencedObject( Filter )
```

<a id="sym-189341"></a>

## SDataprepFloatFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 306 · function

```
float SDataprepFloatFilter::GetEqualValue() const
```

AST · строки 306–310

```
308 Вызывает check( Filter )
309 Возвращает Filter->GetEqualValue()
```

<a id="sym-189342"></a>

## SDataprepFloatFilter::OnEqualValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 312 · function

```
void SDataprepFloatFilter::OnEqualValueChanged(float NewEqualValue)
```

AST · строки 312–316

```
314 Вызывает check( Filter )
315 Вызывает Filter->SetEqualValue( NewEqualValue )
```

<a id="sym-189343"></a>

## SDataprepFloatFilter::OnEqualValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 318 · function

```
void SDataprepFloatFilter::OnEqualValueComitted(float NewEqualValue,ETextCommit::Type CommitType)
```

AST · строки 318–332

```
320 Вызывает check( Filter )
322 Если ( OldEqualValue != NewEqualValue )
325   Вызывает Filter->SetEqualValue( OldEqualValue )
326   Объявляет — FScopedTransaction Transaction( LOCTEXT("EqualValueChangedTransaction","Change the Equal Value") );
327   Вызывает Filter->SetEqualValue( NewEqualValue )
329   Вызывает SDataprepFloatFilterUtils::PostEditChainProperty( Filter, TEXT("EqualValue") )
330   Записывает в OldEqualValue значение NewEqualValue
```

<a id="sym-189344"></a>

## SDataprepFloatFilter::OnGetContextMenuForEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 334 · function

```
TSharedPtr<SWidget> SDataprepFloatFilter::OnGetContextMenuForEqualValue()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  EqualValueParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает FDataprepEditorUtils::MakeContextMenu( EqualValueParameterizationActionData )
```

<a id="sym-189345"></a>

## SDataprepFloatFilter::ExtendContextMenuForEqualValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 339 · function

```
void SDataprepFloatFilter::ExtendContextMenuForEqualValueBox(FMenuBuilder & MenuBuilder)
```

AST · строки 339–345

```
341 Если ( EqualValueParameterizationActionData && EqualValueParameterizationActionData->IsValid() && Filter )
343   Вызывает FDataprepEditorUtils::PopulateMenuForParameterization( MenuBuilder, *EqualValueParameterizationActionData->DataprepAsset, *Filter, EqualValueParameterizationActionData->PropertyChain )
```

<a id="sym-189346"></a>

## SDataprepFloatFilter::GetToleranceRowVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 347 · function

```
EVisibility SDataprepFloatFilter::GetToleranceRowVisibility() const
```

AST · строки 347–351

```
349 Вызывает check( Filter )
350 Возвращает Filter->GetFloatMatchingCriteria() == EDataprepFloatMatchType::IsNearlyEqual ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189347"></a>

## SDataprepFloatFilter::GetTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 353 · function

```
float SDataprepFloatFilter::GetTolerance() const
```

AST · строки 353–357

```
355 Вызывает check( Filter )
356 Возвращает Filter->GetTolerance()
```

<a id="sym-189348"></a>

## SDataprepFloatFilter::OnToleranceChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 359 · function

```
void SDataprepFloatFilter::OnToleranceChanged(float NewTolerance)
```

AST · строки 359–363

```
361 Вызывает check( Filter )
362 Вызывает Filter->SetTolerance( NewTolerance )
```

<a id="sym-189349"></a>

## SDataprepFloatFilter::OnToleranceComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 365 · function

```
void SDataprepFloatFilter::OnToleranceComitted(float NewTolerance,ETextCommit::Type CommitType)
```

AST · строки 365–378

```
367 Вызывает check( Filter )
369 Если ( OldTolerance != NewTolerance )
372   Вызывает Filter->SetTolerance( OldTolerance )
373   Объявляет — FScopedTransaction Transaction( LOCTEXT("ToleranceChangedTransaction", "Change the Tolerance") );
374   Вызывает Filter->SetTolerance( NewTolerance )
375   Вызывает SDataprepFloatFilterUtils::PostEditChainProperty( Filter, TEXT("Tolerance") )
376   Записывает в OldTolerance значение NewTolerance
```

<a id="sym-189350"></a>

## SDataprepFloatFilter::OnGetContextMenuForTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 380 · function

```
TSharedPtr<SWidget> SDataprepFloatFilter::OnGetContextMenuForTolerance()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  ToleranceParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает FDataprepEditorUtils::MakeContextMenu( ToleranceParameterizationActionData )
```

<a id="sym-189351"></a>

## SDataprepFloatFilter::ExtendContextMenuForToleranceBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 385 · function

```
void SDataprepFloatFilter::ExtendContextMenuForToleranceBox(FMenuBuilder & MenuBuilder)
```

AST · строки 385–391

```
387 Если ( ToleranceParameterizationActionData && ToleranceParameterizationActionData->IsValid() && Filter )
389   Вызывает FDataprepEditorUtils::PopulateMenuForParameterization( MenuBuilder, *ToleranceParameterizationActionData->DataprepAsset, *Filter, ToleranceParameterizationActionData->PropertyChain )
```

<a id="sym-189352"></a>

## SDataprepFloatFilter::OnParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.cpp, строка 393 · function

```
void SDataprepFloatFilter::OnParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

AST · строки 393–399

```
395 Если ( !Objects || Objects->Contains( Filter ) )
397   Вызывает UpdateVisualDisplay()
```

<a id="sym-189353"></a>

## SDataprepFloatFilter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 22 · function

```
SDataprepFloatFilter::SLATE_BEGIN_ARGS(SDataprepFloatFilter)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-189354"></a>

## SDataprepFloatFilter::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 23 · prototype

```
SDataprepFloatFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189355"></a>

## SDataprepFloatFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 25 · prototype

```
void SDataprepFloatFilter::Construct(const FArguments & InArgs,UDataprepFloatFilter & InFilter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189331)

<a id="sym-189356"></a>

## SDataprepFloatFilter::~SDataprepFloatFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 27 · prototype

```
SDataprepFloatFilter::~SDataprepFloatFilter()
```

[Разбор связанной реализации](symbols-0190.md#sym-189332)

<a id="sym-189357"></a>

## SDataprepFloatFilter::UpdateVisualDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 32 · prototype

```
void SDataprepFloatFilter::UpdateVisualDisplay()
```

[Разбор связанной реализации](symbols-0190.md#sym-189333)

Комментарий исходника

```
Refresh the ui
```

<a id="sym-189358"></a>

## SDataprepFloatFilter::OnGenerateWidgetForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 38 · prototype

```
TSharedRef<SWidget> SDataprepFloatFilter::OnGenerateWidgetForMatchingCriteria(TSharedPtr<FListEntry> ListEntry) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189334)

Комментарий исходника

```
Those function are for the float matching criteria display
```

<a id="sym-189359"></a>

## SDataprepFloatFilter::GetSelectedCriteriaText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 39 · prototype

```
FText SDataprepFloatFilter::GetSelectedCriteriaText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189335)

<a id="sym-189360"></a>

## SDataprepFloatFilter::GetSelectedCriteriaTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 40 · prototype

```
FText SDataprepFloatFilter::GetSelectedCriteriaTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189336)

<a id="sym-189361"></a>

## SDataprepFloatFilter::OnSelectedCriteriaChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 41 · prototype

```
void SDataprepFloatFilter::OnSelectedCriteriaChanged(TSharedPtr<FListEntry> ListEntry,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189337)

<a id="sym-189362"></a>

## SDataprepFloatFilter::OnCriteriaComboBoxOpenning

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 42 · prototype

```
void SDataprepFloatFilter::OnCriteriaComboBoxOpenning()
```

[Разбор связанной реализации](symbols-0190.md#sym-189338)

<a id="sym-189363"></a>

## SDataprepFloatFilter::OnGetContextMenuForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 43 · prototype

```
TSharedPtr<SWidget> SDataprepFloatFilter::OnGetContextMenuForMatchingCriteria()
```

[Разбор связанной реализации](symbols-0190.md#sym-189339)

<a id="sym-189364"></a>

## SDataprepFloatFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 46 · prototype

```
float SDataprepFloatFilter::GetEqualValue() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189341)

Комментарий исходника

```
Those functions are for the float that will be compare against the fetched float
```

<a id="sym-189365"></a>

## SDataprepFloatFilter::OnEqualValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 47 · prototype

```
void SDataprepFloatFilter::OnEqualValueChanged(float NewEqualValue)
```

[Разбор связанной реализации](symbols-0190.md#sym-189342)

<a id="sym-189366"></a>

## SDataprepFloatFilter::OnEqualValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 48 · prototype

```
void SDataprepFloatFilter::OnEqualValueComitted(float NewEqualValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189343)

<a id="sym-189367"></a>

## SDataprepFloatFilter::OnGetContextMenuForEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 49 · prototype

```
TSharedPtr<SWidget> SDataprepFloatFilter::OnGetContextMenuForEqualValue()
```

[Разбор связанной реализации](symbols-0190.md#sym-189344)

<a id="sym-189368"></a>

## SDataprepFloatFilter::ExtendContextMenuForEqualValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 50 · prototype

```
void SDataprepFloatFilter::ExtendContextMenuForEqualValueBox(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189345)

<a id="sym-189369"></a>

## SDataprepFloatFilter::GetToleranceRowVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 53 · prototype

```
EVisibility SDataprepFloatFilter::GetToleranceRowVisibility() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189346)

Комментарий исходника

```
Those function are for the tolerance display
```

<a id="sym-189370"></a>

## SDataprepFloatFilter::GetTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 54 · prototype

```
float SDataprepFloatFilter::GetTolerance() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189347)

<a id="sym-189371"></a>

## SDataprepFloatFilter::OnToleranceChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 55 · prototype

```
void SDataprepFloatFilter::OnToleranceChanged(float NewTolerance)
```

[Разбор связанной реализации](symbols-0190.md#sym-189348)

<a id="sym-189372"></a>

## SDataprepFloatFilter::OnToleranceComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 56 · prototype

```
void SDataprepFloatFilter::OnToleranceComitted(float NewTolerance,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189349)

<a id="sym-189373"></a>

## SDataprepFloatFilter::OnGetContextMenuForTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 57 · prototype

```
TSharedPtr<SWidget> SDataprepFloatFilter::OnGetContextMenuForTolerance()
```

[Разбор связанной реализации](symbols-0190.md#sym-189350)

<a id="sym-189374"></a>

## SDataprepFloatFilter::ExtendContextMenuForToleranceBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 58 · prototype

```
void SDataprepFloatFilter::ExtendContextMenuForToleranceBox(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189351)

<a id="sym-189375"></a>

## SDataprepFloatFilter::OnParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 61 · prototype

```
void SDataprepFloatFilter::OnParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189352)

Комментарий исходника

```
Event for dataprep parameterization
```

<a id="sym-189376"></a>

## SDataprepFloatFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 64 · prototype

```
void SDataprepFloatFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189340)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189377"></a>

## SDataprepFloatFilter::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepFloatFilter.h, строка 65 · function

```
FString SDataprepFloatFilter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepFloatFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает TEXT("SDataprepFloatFilter")
```

<a id="sym-189378"></a>

## SDataprepGraphActionProxyNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 33 · function

```
SDataprepGraphActionProxyNode::SLATE_BEGIN_ARGS(SDataprepGraphActionProxyNode)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-189379"></a>

## SDataprepGraphActionProxyNode::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 34 · function

```
SDataprepGraphActionProxyNode::SLATE_ARGUMENT(TSharedPtr<SInlineEditableTextBlock>,InlineEditableText)
```

Границы Ctags · строки 34–46

```
39 Записывает в ParentNodePtr значение InParentNode
40 Записывает в GraphNode значение InParentNode->GetNodeObj()
42 Вызывает SetCursor(EMouseCursor::Default)
43 Вызывает UpdateGraphNode()
45 Записывает в InlineEditableText значение InArgs._InlineEditableText
```

<a id="sym-189380"></a>

## SDataprepGraphActionProxyNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 52 · function

```
void SDataprepGraphActionProxyNode::UpdateGraphNode()
```

AST · строки 52–68

```
54 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SColorBlock) .Color( FLinearColor::Transparent ) .Size( TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP( this, &SDataprepGraphActionProxyNode::GetSize ) ) ) ] ]
```

<a id="sym-189381"></a>

## SDataprepGraphActionProxyNode::GetTitleRect

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 70 · function

```
FSlateRect SDataprepGraphActionProxyNode::GetTitleRect() const
```

AST · строки 70–76

```
72 Объявляет — const FVector2f NodePosition = GetPosition2f();
73 Объявляет — const FVector2f NodeSize = InlineEditableText.IsValid() ? InlineEditableText->GetDesiredSize() : GetDesiredSize();
75 Возвращает FSlateRect( NodePosition.X, NodePosition.Y + NodeSize.Y, NodePosition.X + NodeSize.X, NodePosition.Y )
```

<a id="sym-189382"></a>

## SDataprepGraphActionProxyNode::IsNameReadOnly

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 79 · function

```
bool SDataprepGraphActionProxyNode::IsNameReadOnly() const
```

AST · строки 79–82

```
81 Возвращает ParentNodePtr.IsValid() ? ParentNodePtr.Pin()->IsNameReadOnly() : true
```

<a id="sym-189383"></a>

## SDataprepGraphActionProxyNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 84 · function

```
const FSlateBrush * SDataprepGraphActionProxyNode::GetShadowBrush(bool bSelected) const
```

Возвращает результат FAppStyle::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-189384"></a>

## SDataprepGraphActionProxyNode::ShouldAllowCulling

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 89 · function

```
bool SDataprepGraphActionProxyNode::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-189385"></a>

## SDataprepGraphActionProxyNode::GetSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 92 · function

```
FVector2D SDataprepGraphActionProxyNode::GetSize()
```

AST · строки 92–113

```
94 Объявляет — static FVector2D DefaultSize(SDataprepGraphBaseActionNode::DefaultWidth, SDataprepGraphBaseActionNode::DefaultHeight);
96 Объявляет — FVector2D Size(DefaultSize);
98 Если (SDataprepGraphBaseActionNode* ParentNode = ParentNodePtr.Pin().Get())
100   Записывает в Size значение ParentNode->GetCachedGeometry().GetLocalSize()
102   Если (Size == FVector2D::ZeroVector)
104     Записывает в Size значение ParentNode->GetDesiredSize()
105     Если (Size == FVector2D::ZeroVector)
107       Записывает в Size значение DefaultSize
112 Возвращает Size
```

<a id="sym-189386"></a>

## SDataprepGraphActionProxyNode::SetPosition

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 115 · function

```
void SDataprepGraphActionProxyNode::SetPosition(const FVector2D & Position)
```

AST · строки 115–119

```
117 Записывает в GraphNode->NodePosX значение Position.X
118 Записывает в GraphNode->NodePosY значение Position.Y
```

<a id="sym-189387"></a>

## SDataprepEmptyActionStepNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 141 · function

```
SDataprepEmptyActionStepNode::SLATE_BEGIN_ARGS(SDataprepEmptyActionStepNode)
```

AST · строки 141–143

```
142 Инициализирует — : _Text(LOCTEXT("DataprepEmptyActionStepLabel", "+ Add Step"))
143 Пустое тело функции.
```

<a id="sym-189388"></a>

## SDataprepEmptyActionStepNode::SLATE_ATTRIBUTE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 146 · prototype

```
SDataprepEmptyActionStepNode::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in the text block
```

<a id="sym-189389"></a>

## SDataprepEmptyActionStepNode::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 150 · function

```
void SDataprepEmptyActionStepNode::Construct(const FArguments & InArgs,const TSharedPtr<SDataprepGraphActionNode> & InParent)
```

AST · строки 150–243

```
152 Записывает в ParentPtr значение InParent
153 Записывает в StepIndex значение InArgs._StepIndex.Get(InParent->GetDataprepAction()->GetStepsCount())
155 Объявляет — const float InterStepSpacing = 5.f;
156 Объявляет — const bool bBottomSlot = StepIndex == InParent->GetDataprepAction()->GetStepsCount();
158 Вызывает SVerticalBox::Construct(SVerticalBox::FArguments())
160 Объявляет — TAttribute<FSlateColor> TextColorAndOpacity = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepEmptyActionStepNode::GetColor, EColorType::TextColor));
161 Объявляет — TAttribute<FSlateColor> OuterColorAndOpacity = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepEmptyActionStepNode::GetColor, EColorType::OuterColor));
162 Объявляет — TAttribute<FSlateColor> InnerColorAndOpacity = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepEmptyActionStepNode::GetColor, EColorType::InnerColor));
164 Объявляет — TSharedPtr<SWidget> Separator = SNullWidget::NullWidget;
166 Если (StepIndex != InParent->GetDataprepAction()->GetStepsCount())
168   Записывает в Separator значение SNew( SSeparator ) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) .Thickness(2.f) .Orientation(EOrientation::Orient_Horizontal) .ColorAndOpacity(this, &SDataprepEmptyActionStepNode::GetDragAndDropColor)
175 Операция — AddSlot() .AutoHeight() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.Padding" )) [ SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(20.f, 0.f) .AutoHeight() [ Separator.ToSharedRef() ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .Padding(10.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth(250.f) ] + SOverlay::Slot() .Padding(0.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(MoveTemp(OuterColorAndOpacity)) .Image(FAppStyle::GetBrush( "Graph.StateNode.Body" )) ] + SOverlay::Slot() .Padding(1.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(MoveTemp(InnerColorAndOpacity)) .Image(FAppStyle::GetBrush( "Graph.StateNode.Body" )) ] + SOverlay::Slot() .Padding(10.f, 10.f, 10.f, bBottomSlot ? 10.f : 5.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SAssignNew(TextBlock, STextBlock) .TextStyle( &FDataprepEditorStyle::GetWidgetStyle<FTextBlockStyle>( "DataprepActionBlock.TitleTextBlockStyle" ) ) .ColorAndOpacity(MoveTemp(TextColorAndOpacity)) .Justification(ETextJustify::Center) ] ] ] ]
242 Вызывает TextBlock->SetText(InArgs._Text)
```

<a id="sym-189390"></a>

## SDataprepEmptyActionStepNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 246 · function

```
void SDataprepEmptyActionStepNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 246–269

```
248 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionStepNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
249 Если (DragActionStepNodeOp.IsValid() && ParentPtr.IsValid())
251   Вызывает ParentTrackNodePtr.Pin()->OnDragLeave(DragDropEvent)
253   Если (UDataprepActionAsset* DataprepAction = ParentPtr.Pin()->GetDataprepAction())
255     Если (DataprepAction->GetAppearance()->GroupId == INDEX_NONE)
257       Вызывает DragActionStepNodeOp->SetHoveredNode(ParentPtr.Pin()->GetNodeObj())
258       Вызывает ParentPtr.Pin()->SetHoveredIndex( StepIndex )
260     Иначе
262       Вызывает DragActionStepNodeOp->SetHoveredNode( nullptr )
263       Вызывает ParentPtr.Pin()->SetHoveredIndex( INDEX_NONE )
268 Вызывает SVerticalBox::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-189391"></a>

## SDataprepEmptyActionStepNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 271 · function

```
FReply SDataprepEmptyActionStepNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 271–294

```
273 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionStepNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
274 Если (DragActionStepNodeOp.IsValid() && ParentPtr.IsValid())
276   Если (UDataprepActionAsset* DataprepAction = ParentPtr.Pin()->GetDataprepAction())
278     Если (DataprepAction->GetAppearance()->GroupId == INDEX_NONE)
280       Вызывает DragActionStepNodeOp->SetHoveredNode(ParentPtr.Pin()->GetNodeObj())
281       Вызывает ParentPtr.Pin()->SetHoveredIndex( StepIndex )
283     Иначе
285       Вызывает DragActionStepNodeOp->SetHoveredNode( nullptr )
286       Вызывает ParentPtr.Pin()->SetHoveredIndex( INDEX_NONE )
290   Возвращает FReply::Handled()
293 Возвращает SVerticalBox::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-189392"></a>

## SDataprepEmptyActionStepNode::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 296 · function

```
void SDataprepEmptyActionStepNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 296–307

```
298 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionStepNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
299 Если (DragActionStepNodeOp.IsValid())
301   Вызывает DragActionStepNodeOp->SetHoveredNode(nullptr)
304 Вызывает ParentPtr.Pin()->SetHoveredIndex( INDEX_NONE )
306 Вызывает SVerticalBox::OnDragLeave(DragDropEvent)
```

<a id="sym-189393"></a>

## SDataprepEmptyActionStepNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 309 · function

```
FReply SDataprepEmptyActionStepNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 309–330

```
312 Вызывает ParentPtr.Pin()->SetDraggedIndex( INDEX_NONE )
315 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionStepNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
316 Если (DragActionStepNodeOp.IsValid() && ParentPtr.IsValid())
318   Если (StepIndex == ParentPtr.Pin()->GetDataprepAction()->GetStepsCount())
320     Объявляет — const FVector2f NodeAddPosition = ParentPtr.Pin()->NodeCoordToGraphCoord( MyGeometry.AbsoluteToLocal( DragDropEvent.GetScreenSpacePosition() ) );
321     Возвращает DragActionStepNodeOp->DroppedOnNode(DragDropEvent.GetScreenSpacePosition(), NodeAddPosition)
323   Иначе
325     Возвращает FReply::Handled().EndDragDrop()
329 Возвращает SVerticalBox::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-189394"></a>

## SDataprepEmptyActionStepNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 333 · function

```
void SDataprepEmptyActionStepNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

Выполняет присваивание ParentTrackNodePtr из InParentTrackNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в ParentTrackNodePtr значение InParentTrackNode
```

<a id="sym-189395"></a>

## SDataprepEmptyActionStepNode::SetText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 338 · function

```
void SDataprepEmptyActionStepNode::SetText(FText Text)
```

AST · строки 338–344

```
340 Если (TextBlock.IsValid())
342   Вызывает TextBlock->SetText(Text)
```

<a id="sym-189396"></a>

## SDataprepEmptyActionStepNode::GetColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 347 · function

```
FSlateColor SDataprepEmptyActionStepNode::GetColor(EColorType Type) const
```

AST · строки 347–361

```
349 Объявляет — static const FLinearColor HoveredColors[EColorType::ColorMaxType] = { FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Text.Hovered"), FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Outer.Hovered"), FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Background.Hovered"), };
354 Объявляет — static const FLinearColor NormalColors[EColorType::ColorMaxType] = { FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Text.Normal"), FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Outer.Normal"), FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Background.Normal"), };
360 Возвращает StepIndex == ParentPtr.Pin()->GetHoveredIndex() ? HoveredColors[Type] : NormalColors[Type]
```

<a id="sym-189397"></a>

## SDataprepEmptyActionStepNode::GetDragAndDropColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 363 · function

```
FSlateColor SDataprepEmptyActionStepNode::GetDragAndDropColor() const
```

AST · строки 363–366

```
365 Возвращает ParentPtr.Pin()->GetInsertColor(StepIndex)
```

<a id="sym-189398"></a>

## SDataprepGraphBaseActionNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 375 · function

```
void SDataprepGraphBaseActionNode::Initialize(TWeakPtr<FDataprepEditor> InDataprepEditor,int32 InExecutionOrder,UEdGraphNode * InNode)
```

AST · строки 375–390

```
377 Записывает в UserSize значение FVector2D( FMath::Max(static_cast<float>(InNode->NodeWidth), SDataprepGraphActionNode::DefaultWidth), FMath::Max(static_cast<float>(InNode->NodeHeight), SDataprepGraphActionNode::DefaultHeight))
381 Записывает в ExecutionOrder значение InExecutionOrder
382 Записывает в GraphNode значение InNode
383 Записывает в DataprepEditor значение InDataprepEditor
385 Вызывает SetCursor(EMouseCursor::CardinalCross)
386 Вызывает UpdateGraphNode()
388 Записывает в ProxyNodePtr значение SNew(SDataprepGraphActionProxyNode, SharedThis(this)) .InlineEditableText(InlineEditableText)
```

<a id="sym-189399"></a>

## SDataprepGraphBaseActionNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 392 · function

```
FReply SDataprepGraphBaseActionNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 392–401

```
394 Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
395 Если (AssetOp.IsValid())
397   Возвращает FReply::Handled()
400 Возвращает SGraphNodeResizable::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-189400"></a>

## SDataprepGraphBaseActionNode::ComputeDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 403 · function

```
FVector2D SDataprepGraphBaseActionNode::ComputeDesiredSize(float f) const
```

AST · строки 403–407

```
405 Объявляет — const FVector2D Size = SGraphNodeResizable::ComputeDesiredSize(f);
406 Возвращает FVector2D(FMath::Max(Size.X, UserSize.X), Size.Y)
```

<a id="sym-189401"></a>

## SDataprepGraphBaseActionNode::GetNodeMinimumSize2f

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 409 · function

```
FVector2f SDataprepGraphBaseActionNode::GetNodeMinimumSize2f() const
```

Возвращает результат FVector2f с аргументами  SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultHeight . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 409–412

```
411 Возвращает FVector2f( SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultHeight )
```

<a id="sym-189402"></a>

## SDataprepGraphBaseActionNode::GetNodeMaximumSize2f

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 414 · function

```
FVector2f SDataprepGraphBaseActionNode::GetNodeMaximumSize2f() const
```

Возвращает результат FVector2f с аргументами  UserSize.X + 100.0f, UserSize.Y + 0.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–417

```
416 Возвращает FVector2f( UserSize.X + 100.0f, UserSize.Y + 0.0f )
```

<a id="sym-189403"></a>

## SDataprepGraphActionNode::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 419 · function

```
void SDataprepGraphActionNode::Construct(const FArguments & InArgs,UDataprepGraphActionNode * InActionNode)
```

AST · строки 419–430

```
421 Записывает в DataprepActionPtr значение InActionNode->GetDataprepActionAsset()
422 Вызывает check(DataprepActionPtr.IsValid())
424 Записывает в DraggedIndex значение INDEX_NONE
425 Записывает в InsertIndex значение INDEX_NONE
427 Вызывает SDataprepGraphBaseActionNode::Initialize(InArgs._DataprepEditor, InActionNode->GetExecutionOrder(), InActionNode)
429 Вызывает DataprepActionPtr->GetOnStepsOrderChanged().AddSP(this, &SDataprepGraphActionNode::OnStepsChanged)
```

<a id="sym-189404"></a>

## SDataprepGraphActionNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 432 · function

```
void SDataprepGraphActionNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

AST · строки 432–458

```
434 Вызывает SDataprepGraphBaseActionNode::SetParentTrackNode(InParentTrackNode)
436 Если (ActionStepListWidgetPtr.IsValid())
438   Объявляет — FChildren* StepListChildren = ActionStepListWidgetPtr->GetChildren();
441   Перебор — for(TSharedPtr<SDataprepGraphActionStepNode>& ActionStepGraphNode : ActionStepGraphNodes)
443     Если (ActionStepGraphNode->GetStepTitleWidget().IsValid())
445       Вызывает ActionStepGraphNode->SetParentTrackNode(InParentTrackNode)
447     Иначе
449       Объявляет — TSharedRef<SDataprepEmptyActionStepNode> EmptyWidgetPtr = StaticCastSharedRef<SDataprepEmptyActionStepNode>(StepListChildren->GetChildAt(ActionStepGraphNode->GetStepIndex()));
450       Вызывает EmptyWidgetPtr->SetParentTrackNode(InParentTrackNode)
455   Объявляет — TSharedRef<SDataprepEmptyActionStepNode> EmptyWidgetPtr = StaticCastSharedRef<SDataprepEmptyActionStepNode>(StepListChildren->GetChildAt(StepListChildren->Num() - 1));
456   Вызывает EmptyWidgetPtr->SetParentTrackNode(InParentTrackNode)
```

<a id="sym-189405"></a>

## SDataprepGraphBaseActionNode::UpdateProxyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 460 · function

```
void SDataprepGraphBaseActionNode::UpdateProxyNode(const FVector2D & Position)
```

AST · строки 460–466

```
462 Если (ProxyNodePtr.IsValid())
464   Вызывает ProxyNodePtr->SetPosition(Position)
```

<a id="sym-189406"></a>

## SDataprepGraphActionNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 468 · function

```
void SDataprepGraphActionNode::UpdateGraphNode()
```

AST · строки 468–642

```
470 Объявляет — static bool bUseNew = true;
471 Если (!bUseNew)
473   Вызывает SGraphNode::UpdateGraphNode()
474   Завершает вызов без значения
478 Вызывает InputPins.Empty()
479 Вызывает OutputPins.Empty()
480 Вызывает RightNodeBox.Reset()
481 Вызывает LeftNodeBox.Reset()
483 Если (!DataprepActionPtr.IsValid())
485   Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(STextBlock) .ColorAndOpacity( FSlateColor( FLinearColor::Red ) ) .Text( FText::FromString( TEXT("This node doesn't have a dataprep action!") ) ) ]
494   Завершает вызов без значения
497 Объявляет — TAttribute<FText> NodeTitle = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject(GraphNode, &UEdGraphNode::GetNodeTitle, ENodeTitleType::EditableTitle));
498 Вызывает SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FDataprepEditorStyle::Get(), "DataprepAction.TitleInlineEditableText") .Text(NodeTitle) .OnVerifyTextChanged(this, &SDataprepGraphActionNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SDataprepGraphActionNode::OnNameTextCommited) .IsReadOnly(this, &SDataprepGraphActionNode::IsNameReadOnly) .IsSelected(this, &SDataprepGraphActionNode::IsSelectedExclusively)
506 Вызывает PopulateActionStepListWidget()
508 Объявляет — TAttribute<FMargin> OuterPadding = TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDataprepGraphBaseActionNode::GetOuterPadding));
510 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(DefaultWidth) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .Padding(OuterPadding) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground(FDataprepEditorStyle::GetColor( "DataprepAction.OutlineColor" )) ] + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepAction.Body.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground(FDataprepEditorStyle::GetColor( "DataprepAction.BackgroundColor" )) ] + SOverlay::Slot() .Padding( FDataprepEditorStyle::GetMargin( "DataprepAction.Steps.Padding" ) ) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0, 5.f, 0) .VAlign(EVerticalAlignment::VAlign_Center) [ InlineEditableText.ToSharedRef() ] + SHorizontalBox::Slot() [ SNew(SBox) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.f, 5.f, 5.f) [ SAssignNew(ExpandActionButton, SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton.Primary") .ButtonColorAndOpacity(FLinearColor::Transparent) .ForegroundColor(FLinearColor::White) .ContentPadding(FMargin(6, 2)) .Content() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text_Lambda([this](){ return DataprepActionPtr->GetAppearance()->bIsExpanded ? FEditorFontGlyphs::Caret_Down : FEditorFontGlyphs::Caret_Up; }) ] .OnClicked_Lambda([this]() { DataprepActionPtr->GetAppearance()->bIsExpanded = !DataprepActionPtr->GetAppearance()->bIsExpanded; return FReply::Handled(); }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 0.0f, 7.0f, 2.0f)) [ SNew( SSeparator ) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) .Thickness(1.f) .Orientation(EOrientation::Orient_Horizontal) .ColorAndOpacity(FDataprepEditorStyle::GetColor("Dataprep.TextSeparatorActionNode.Color")) .Visibility_Lambda([this]() { return DataprepActionPtr->GetAppearance()->bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) ] //The content of the action + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) .Visibility_Lambda([this]() { return DataprepActionPtr->GetAppearance()->bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) + SHorizontalBox::Slot() [ ActionStepListWidgetPtr.ToSharedRef() ] ] ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(OuterPadding) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.5f)) .Image(FDataprepEditorStyle::GetBrush("DataprepEditor.Node.Body")) .Visibility_Lambda([&]() { if (const UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(GraphNode)) { if (const UDataprepActionAsset* ActionAsset = ActionNode->GetDataprepActionAsset()) { if (!ActionAsset->bIsEnabled) { return EVisibility::Visible; } } } return EVisibility::Collapsed; }) ] ] ] ]
```

<a id="sym-189407"></a>

## SDataprepGraphActionNode::UpdateGraphNode::__anon448540010102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 578 · function

```
SDataprepGraphActionNode::UpdateGraphNode::__anon448540010102()
```

Лямбда AST · строки 578–578

```
578 Захват лямбды — [this]
578 Возвращает DataprepActionPtr->GetAppearance()->bIsExpanded ? FEditorFontGlyphs::Caret_Down : FEditorFontGlyphs::Caret_Up
```

<a id="sym-189408"></a>

## SDataprepGraphActionNode::UpdateGraphNode::__anon448540010202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 581 · function

```
SDataprepGraphActionNode::UpdateGraphNode::__anon448540010202()
```

Лямбда AST · строки 581–584

```
580 Захват лямбды — [this]
582 Записывает в DataprepActionPtr->GetAppearance()->bIsExpanded значение !DataprepActionPtr->GetAppearance()->bIsExpanded
583 Возвращает FReply::Handled()
```

<a id="sym-189409"></a>

## SDataprepGraphActionNode::UpdateGraphNode::__anon448540010302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 597 · function

```
SDataprepGraphActionNode::UpdateGraphNode::__anon448540010302()
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — [this]
597 Возвращает DataprepActionPtr->GetAppearance()->bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189410"></a>

## SDataprepGraphActionNode::UpdateGraphNode::__anon448540010402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 606 · function

```
SDataprepGraphActionNode::UpdateGraphNode::__anon448540010402()
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [this]
607 Возвращает DataprepActionPtr->GetAppearance()->bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189411"></a>

## SDataprepGraphActionNode::UpdateGraphNode::__anon448540010502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 625 · function

```
SDataprepGraphActionNode::UpdateGraphNode::__anon448540010502()
```

Лямбда AST · строки 625–637

```
624 Захват лямбды — [&]
626 Если (const UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(GraphNode))
628   Если (const UDataprepActionAsset* ActionAsset = ActionNode->GetDataprepActionAsset())
630     Если (!ActionAsset->bIsEnabled)
632       Возвращает EVisibility::Visible
636 Возвращает EVisibility::Collapsed
```

<a id="sym-189412"></a>

## SDataprepGraphBaseActionNode::CreateBackground

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 644 · function

```
TSharedRef<SWidget> SDataprepGraphBaseActionNode::CreateBackground(const TAttribute<FSlateColor> & ColorAndOpacity)
```

AST · строки 644–657

```
646 Возвращает SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SImage) .ColorAndOpacity(ColorAndOpacity) .Image(FDataprepEditorStyle::GetBrush( "DataprepEditor.Node.Body" )) ]
```

<a id="sym-189413"></a>

## SDataprepGraphActionNode::CreateNodeContentArea

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 659 · function

```
TSharedRef<SWidget> SDataprepGraphActionNode::CreateNodeContentArea()
```

AST · строки 659–676

```
661 Если (DataprepActionPtr.IsValid())
663   Вызывает PopulateActionStepListWidget()
665   Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ActionStepListWidgetPtr.ToSharedRef() ]
673 Возвращает SNew(STextBlock) .ColorAndOpacity( FSlateColor( FLinearColor::Red ) ) .Text( FText::FromString( TEXT("This node doesn't have a dataprep action!") ) )
```

<a id="sym-189414"></a>

## SDataprepGraphActionNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 678 · function

```
const FSlateBrush * SDataprepGraphActionNode::GetShadowBrush(bool bSelected) const
```

Возвращает результат FAppStyle::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–681

```
680 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-189415"></a>

## SDataprepGraphActionNode::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 683 · function

```
FReply SDataprepGraphActionNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 683–716

```
685 Объявляет — FReply Reply = SGraphNodeResizable::OnMouseButtonDown( MyGeometry, MouseEvent );
687 Если ( !Reply.IsEventHandled() )
689   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
691     Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode( GraphNode, MouseEvent )
693     Объявляет — UDataprepActionAppearance* Appearance = GetDataprepAction()->GetAppearance();
695     Если (Appearance->GroupId != INDEX_NONE)
698       Возвращает FReply::Handled()
701     Возвращает FReply::Handled().DetectDrag( AsShared(), EKeys::LeftMouseButton )
705   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
707     Если ( !GetOwnerPanel()->SelectionManager.SelectedNodes.Contains( GraphNode ) )
709       Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode( GraphNode, MouseEvent )
711     Возвращает FReply::Handled()
715 Возвращает Reply
```

<a id="sym-189416"></a>

## SDataprepGraphActionNode::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 718 · function

```
FReply SDataprepGraphActionNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 718–737

```
720 Объявляет — FReply Reply = SGraphNodeResizable::OnMouseButtonUp( MyGeometry, MouseEvent );
722 Если ( !Reply.IsEventHandled() )
724   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
726     Вызывает ensure(OwnerGraphPanelPtr.IsValid())
728     Объявляет — const FVector2D Position = MouseEvent.GetScreenSpacePosition();
729     Вызывает OwnerGraphPanelPtr.Pin()->SummonContextMenu(Position, Position, GraphNode, nullptr, TArray<UEdGraphPin*>())
732     Возвращает FReply::Handled().ReleaseMouseCapture()
736 Возвращает Reply
```

<a id="sym-189417"></a>

## SDataprepGraphActionNode::OnCursorQuery

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 739 · function

```
FCursorReply SDataprepGraphActionNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 739–759

```
741 Объявляет — FCursorReply CursorReply = SGraphNodeResizable::OnCursorQuery( MyGeometry, CursorEvent );
743 Если ( !CursorReply.IsEventHandled() )
745   Если (ExpandActionButton.IsValid() && ExpandActionButton->IsHovered())
747     Записывает в CursorReply значение FCursorReply::Cursor( EMouseCursor::Default )
749   Иначе
751     Объявляет — TOptional<EMouseCursor::Type> TheCursor = GetCursor();
752     Записывает в CursorReply значение ( TheCursor.IsSet() ) ? FCursorReply::Cursor( TheCursor.GetValue() ) : FCursorReply::Unhandled()
758 Возвращает CursorReply
```

<a id="sym-189418"></a>

## SDataprepGraphActionGroupNode::SetOwner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 761 · function

```
void SDataprepGraphActionGroupNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

AST · строки 761–782

```
763 Если (!OwnerGraphPanelPtr.IsValid())
765   Вызывает SGraphNode::SetOwner(OwnerPanel)
766   Вызывает OwnerPanel->AttachGraphEvents(SharedThis(this))
767   Вызывает OwnerPanel->AddGraphNode(SharedThis(ProxyNodePtr.Get()))
769   Перебор — for(TSharedPtr<SDataprepGraphActionNode>& ActionGraphNode : ActionGraphNodes)
771     Если (ActionGraphNode.IsValid())
773       Вызывает ActionGraphNode->SetOwner(OwnerPanel)
774       Вызывает OwnerPanel->AttachGraphEvents(ActionGraphNode)
778 Иначе
780   Вызывает ensure(OwnerPanel == OwnerGraphPanelPtr)
```

<a id="sym-189419"></a>

## SDataprepGraphActionNode::SetOwner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 784 · function

```
void SDataprepGraphActionNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

AST · строки 784–806

```
786 Если (!OwnerGraphPanelPtr.IsValid())
788   Вызывает SGraphNode::SetOwner(OwnerPanel)
789   Вызывает OwnerPanel->AttachGraphEvents(SharedThis(this))
791   Вызывает OwnerPanel->AddGraphNode(SharedThis(ProxyNodePtr.Get()))
793   Перебор — for(TSharedPtr<SDataprepGraphActionStepNode>& ActionStepGraphNode : ActionStepGraphNodes)
795     Если (ActionStepGraphNode.IsValid())
797       Вызывает ActionStepGraphNode->SetOwner(OwnerPanel)
798       Вызывает OwnerPanel->AttachGraphEvents(ActionStepGraphNode)
802 Иначе
804   Вызывает ensure(OwnerPanel == OwnerGraphPanelPtr)
```

<a id="sym-189420"></a>

## SDataprepGraphActionNode::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 808 · function

```
FReply SDataprepGraphActionNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 808–819

```
810 Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(GraphNode))
812   Если (UDataprepActionAsset* ActionAsset = ActionNode->GetDataprepActionAsset())
814     Возвращает FReply::Handled().BeginDragDrop(FDragDropActionNode::New(SharedThis(ParentTrackNodePtr.Pin().Get()), SharedThis(this)))
818 Возвращает FReply::Unhandled()
```

<a id="sym-189421"></a>

## SDataprepGraphActionNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 821 · function

```
FReply SDataprepGraphActionNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 821–834

```
823 Вызывает SetCursor(EMouseCursor::Default)
825 Записывает в DraggedIndex значение INDEX_NONE
827 Объявляет — TSharedPtr<FDragDropActionNode> DragOperation = DragDropEvent.GetOperationAs<FDragDropActionNode>();
828 Если (DragOperation.IsValid())
830   Возвращает FReply::Handled().EndDragDrop()
833 Возвращает SGraphNode::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-189422"></a>

## SDataprepGraphActionNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 836 · function

```
void SDataprepGraphActionNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 836–848

```
839 Объявляет — TSharedPtr<FDragDropActionNode> DragOperation = DragDropEvent.GetOperationAs<FDragDropActionNode>();
840 Если (ParentTrackNodePtr.IsValid() && DragOperation.IsValid())
842   Вызывает ParentTrackNodePtr.Pin()->OnDragLeave(DragDropEvent)
845 Записывает в DraggedIndex значение INDEX_NONE
847 Вызывает SGraphNode::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-189423"></a>

## SDataprepGraphActionNode::GetInsertColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 850 · function

```
FSlateColor SDataprepGraphActionNode::GetInsertColor(int32 Index)
```

AST · строки 850–857

```
852 Объявляет — static const FSlateColor BackgroundColor = FDataprepEditorStyle::GetColor("DataprepActionStep.BackgroundColor");
853 Объявляет — static const FSlateColor DragAndDrop = FDataprepEditorStyle::GetColor("DataprepActionStep.Separator.Color");
856 Возвращает Index == InsertIndex ? DragAndDrop : FLinearColor::Transparent
```

<a id="sym-189424"></a>

## SDataprepGraphActionNode::SetDraggedIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 859 · function

```
void SDataprepGraphActionNode::SetDraggedIndex(int32 Index)
```

AST · строки 859–863

```
861 Записывает в DraggedIndex значение Index
862 Записывает в InsertIndex значение INDEX_NONE
```

<a id="sym-189425"></a>

## SDataprepGraphActionNode::SetHoveredIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 865 · function

```
void SDataprepGraphActionNode::SetHoveredIndex(int32 Index)
```

AST · строки 865–875

```
867 Если (DraggedIndex == INDEX_NONE || Index == DataprepActionPtr->GetStepsCount())
869   Записывает в InsertIndex значение Index
871 Иначе
873   Записывает в InsertIndex значение Index > DraggedIndex ? Index + 1 : (Index < DraggedIndex ? Index : INDEX_NONE)
```

<a id="sym-189426"></a>

## SDataprepGraphBaseActionNode::GetOuterPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 877 · function

```
FMargin SDataprepGraphBaseActionNode::GetOuterPadding() const
```

AST · строки 877–886

```
879 Объявляет — static const FMargin Selected = FDataprepEditorStyle::GetMargin( "DataprepAction.Outter.Selected.Padding" );
880 Объявляет — static const FMargin Regular = FDataprepEditorStyle::GetMargin( "DataprepAction.Outter.Regular.Padding" );
882 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
883 Объявляет — const bool bIsSelected = OwnerPanel.IsValid() ? GetOwnerPanel()->SelectionManager.SelectedNodes.Contains(GraphNode) : false;
885 Возвращает bIsSelected ? Selected : Regular
```

<a id="sym-189427"></a>

## SDataprepGraphActionNode::PopulateActionStepListWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 888 · function

```
void SDataprepGraphActionNode::PopulateActionStepListWidget()
```

AST · строки 888–986

```
890 Если (!ActionStepListWidgetPtr.IsValid())
892   Записывает в ActionStepListWidgetPtr значение SNew(SVerticalBox)
894 Иначе
896   Вызывает ActionStepListWidgetPtr->ClearChildren()
899 Объявляет — const float InterStepSpacing = 2.f;
900 Объявляет — UDataprepActionAsset* DataprepAction = DataprepActionPtr.Get();
902 Объявляет — UEdGraph* EdGraph = GraphNode->GetGraph();
903 Объявляет — const int32 StepsCount = DataprepAction->GetStepsCount();
904 Объявляет — const UClass* GraphActionStepNodeClass = UDataprepGraphActionStepNode::StaticClass();
906 Вызывает EdGraphStepNodes.Reset(StepsCount)
908 Объявляет — TSharedPtr<SDataprepGraphTrackNode> TrackNodePtr = ParentTrackNodePtr.Pin();
910 Вызывает ActionStepGraphNodes.SetNum(StepsCount)
912 Объявляет — TSharedPtr<SGraphPanel> GraphPanelPtr = GetOwnerPanel();
914 Цикл — for ( int32 Index = 0; Index < StepsCount; ++Index )
916   Вызывает EdGraphStepNodes.Emplace(NewObject<UDataprepGraphActionStepNode>( EdGraph, GraphActionStepNodeClass, NAME_None, RF_Transactional ))
917   Объявляет — UDataprepGraphActionStepNode* ActionStepNode = EdGraphStepNodes.Last().Get();
919   Вызывает ActionStepNode->CreateNewGuid()
920   Вызывает ActionStepNode->PostPlacedNewNode()
922   Записывает в ActionStepNode->NodePosX значение GraphNode->NodePosX
923   Записывает в ActionStepNode->NodePosY значение GraphNode->NodePosY
925   Вызывает ActionStepNode->Initialize(DataprepAction, Index)
927   Объявляет — TSharedPtr<SDataprepGraphActionStepNode> ActionStepGraphNode = SNew(SDataprepGraphActionStepNode, ActionStepNode, SharedThis(this)) .DataprepEditor(DataprepEditor);
930   Если (TrackNodePtr.IsValid())
932     Вызывает ActionStepGraphNode->SetParentTrackNode(TrackNodePtr)
935   Если (ActionStepGraphNode->GetStepTitleWidget().IsValid())
937     Операция — ActionStepListWidgetPtr->AddSlot() .AutoHeight() [ ActionStepGraphNode.ToSharedRef() ]
943   Иначе
945     Объявляет — TSharedPtr<SDataprepEmptyActionStepNode> EmptySlot;
947     Операция — ActionStepListWidgetPtr->AddSlot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 10.f) [ SAssignNew(EmptySlot, SDataprepEmptyActionStepNode, SharedThis(this)) .Text(LOCTEXT("DataprepUnknownActionStepLabel", "Unknown Step Class")) .StepIndex(Index) ]
956     Если (TrackNodePtr.IsValid())
958       Вызывает EmptySlot->SetParentTrackNode(TrackNodePtr)
962   Записывает в ActionStepGraphNodes[Index] значение ActionStepGraphNode
965 Если (GraphPanelPtr.IsValid())
967   Перебор — for ( TSharedPtr<SDataprepGraphActionStepNode>& ActionStepGraphNode : ActionStepGraphNodes )
969     Вызывает ActionStepGraphNode->SetOwner(GraphPanelPtr.ToSharedRef())
973 Объявляет — TSharedPtr<SDataprepEmptyActionStepNode> BottomSlot;
974 Операция — ActionStepListWidgetPtr->AddSlot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 10.f) [ SAssignNew(BottomSlot, SDataprepEmptyActionStepNode, SharedThis(this)) .Text(TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP( this, &SDataprepGraphActionNode::GetBottomWidgetText ) )) ]
982 Если (TrackNodePtr.IsValid())
984   Вызывает BottomSlot->SetParentTrackNode(TrackNodePtr)
```

<a id="sym-189428"></a>

## SDataprepGraphActionNode::OnStepsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 988 · function

```
void SDataprepGraphActionNode::OnStepsChanged()
```

AST · строки 988–995

```
990 Если (DataprepActionPtr.IsValid())
992   Вызывает PopulateActionStepListWidget()
993   Вызывает ParentTrackNodePtr.Pin()->RefreshLayout()
```

<a id="sym-189429"></a>

## SDataprepGraphActionNode::GetBottomWidgetText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 997 · function

```
FText SDataprepGraphActionNode::GetBottomWidgetText() const
```

AST · строки 997–1013

```
999 Если (InsertIndex == DataprepActionPtr->GetStepsCount())
1001   Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
1002   Если (ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown() || DraggedIndex == INDEX_NONE)
1004     Возвращает LOCTEXT("DataprepEmptyActionStepCopyLabel", "Add Step")
1006   Иначе
1008     Возвращает LOCTEXT("DataprepEmptyActionStepMoveLabel", "Move Step")
1012 Возвращает LOCTEXT("DataprepEmptyActionStepNoLabel", "-----")
```

<a id="sym-189430"></a>

## SDataprepGraphActionNode::UpdateExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1015 · function

```
void SDataprepGraphActionNode::UpdateExecutionOrder()
```

AST · строки 1015–1019

```
1017 Вызывает ensure(Cast<UDataprepGraphActionNode>(GraphNode))
1018 Записывает в ExecutionOrder значение Cast<UDataprepGraphActionNode>(GraphNode)->GetExecutionOrder()
```

<a id="sym-189431"></a>

## SDataprepGraphActionGroupNode::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1023 · function

```
void SDataprepGraphActionGroupNode::Construct(const FArguments & InArgs,UDataprepGraphActionGroupNode * InActionNode)
```

AST · строки 1023–1026

```
1025 Вызывает SDataprepGraphBaseActionNode::Initialize(InArgs._DataprepEditor, InActionNode->GetExecutionOrder(), InActionNode)
```

<a id="sym-189432"></a>

## SDataprepGraphActionGroupNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1028 · function

```
void SDataprepGraphActionGroupNode::UpdateGraphNode()
```

AST · строки 1028–1149

```
1030 Объявляет — static bool bUseNew = true;
1031 Если (!bUseNew)
1033   Вызывает SGraphNode::UpdateGraphNode()
1034   Завершает вызов без значения
1038 Вызывает InputPins.Empty()
1039 Вызывает OutputPins.Empty()
1040 Вызывает RightNodeBox.Reset()
1041 Вызывает LeftNodeBox.Reset()
1043 Объявляет — TAttribute<FText> NodeTitle = TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateUObject(GraphNode, &UEdGraphNode::GetNodeTitle, ENodeTitleType::EditableTitle));
1044 Вызывает SAssignNew(InlineEditableText, SInlineEditableTextBlock) .Style(FDataprepEditorStyle::Get(), "DataprepAction.TitleInlineEditableText") .Text(NodeTitle) .OnVerifyTextChanged(this, &SDataprepGraphActionGroupNode::OnVerifyNameTextChanged) .OnTextCommitted(this, &SDataprepGraphActionGroupNode::OnNameTextCommited) .IsReadOnly(this, &SDataprepGraphActionGroupNode::IsNameReadOnly) .IsSelected(this, &SDataprepGraphActionGroupNode::IsSelectedExclusively)
1052 Вызывает PopulateActionsListWidget()
1054 Объявляет — TAttribute<FMargin> OuterPadding = TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDataprepGraphBaseActionNode::GetOuterPadding));
1056 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(SDataprepGraphBaseActionNode::DefaultWidth) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .Padding(OuterPadding) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground( FDataprepEditorStyle::GetColor( "DataprepAction.Group.OutlineColor" ) ) ] + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepAction.Body.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ CreateBackground(FDataprepEditorStyle::GetColor( "DataprepAction.BackgroundColor" )) ] + SOverlay::Slot() .Padding( FDataprepEditorStyle::GetMargin( "DataprepAction.Steps.Padding" ) ) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 5.f, 5.f, 2.f) [ InlineEditableText.ToSharedRef() ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 2.f) [ SNew( SSeparator ) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) .Thickness(1.f) .Orientation(EOrientation::Orient_Horizontal) .ColorAndOpacity(FDataprepEditorStyle::GetColor("Dataprep.TextSeparatorActionNode.Color")) ] + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() [ ActionsListWidgetPtr.ToSharedRef() ] ] ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(OuterPadding) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.5f)) .Image(FDataprepEditorStyle::GetBrush("DataprepEditor.Node.Body")) .Visibility_Lambda([&]() { if (const UDataprepGraphActionGroupNode* ActionNode = Cast<UDataprepGraphActionGroupNode>(GraphNode)) { if (!ActionNode->IsGroupEnabled()) { return EVisibility::Visible; } } return EVisibility::Collapsed; }) ] ] ] ]
```

<a id="sym-189433"></a>

## SDataprepGraphActionGroupNode::UpdateGraphNode::__anon448540010602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1135 · function

```
SDataprepGraphActionGroupNode::UpdateGraphNode::__anon448540010602()
```

Лямбда AST · строки 1135–1144

```
1134 Захват лямбды — [&]
1136 Если (const UDataprepGraphActionGroupNode* ActionNode = Cast<UDataprepGraphActionGroupNode>(GraphNode))
1138   Если (!ActionNode->IsGroupEnabled())
1140     Возвращает EVisibility::Visible
1143 Возвращает EVisibility::Collapsed
```

<a id="sym-189434"></a>

## SDataprepGraphActionGroupNode::PopulateActionsListWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1151 · function

```
void SDataprepGraphActionGroupNode::PopulateActionsListWidget()
```

AST · строки 1151–1217

```
1153 Если (!ActionsListWidgetPtr.IsValid())
1155   Записывает в ActionsListWidgetPtr значение SNew(SVerticalBox)
1157 Иначе
1159   Вызывает ActionsListWidgetPtr->ClearChildren()
1162 Объявляет — const float InterActionSpacing = 2.f;
1164 Объявляет — UDataprepGraphActionGroupNode* GroupNode = Cast<UDataprepGraphActionGroupNode>(GraphNode);
1166 Объявляет — const int32 ActionsCount = GroupNode->GetActionsCount();
1167 Объявляет — const UClass* GraphActionNodeClass = UDataprepGraphActionNode::StaticClass();
1169 Вызывает EdGraphActionNodes.Reset(ActionsCount)
1171 Объявляет — TSharedPtr<SDataprepGraphTrackNode> TrackNodePtr = ParentTrackNodePtr.Pin();
1173 Вызывает ActionGraphNodes.SetNum(ActionsCount)
1175 Объявляет — TSharedPtr<SGraphPanel> GraphPanelPtr = GetOwnerPanel();
1177 Цикл — for ( int32 Index = 0; Index < ActionsCount; ++Index )
1179   Вызывает EdGraphActionNodes.Emplace(NewObject<UDataprepGraphActionNode>( GraphNode->GetGraph(), GraphActionNodeClass, NAME_None, RF_Transactional ))
1180   Объявляет — UDataprepGraphActionNode* ActionNode = EdGraphActionNodes.Last().Get();
1182   Вызывает ActionNode->CreateNewGuid()
1183   Вызывает ActionNode->PostPlacedNewNode()
1185   Записывает в ActionNode->NodePosX значение GraphNode->NodePosX
1186   Записывает в ActionNode->NodePosY значение GraphNode->NodePosY
1188   Объявляет — UDataprepActionAsset* ActionAsset = GroupNode->GetAction(Index);
1189   Объявляет — UDataprepAsset* DataprepAsset = GroupNode->GetDataprepAsset();
1191   Вызывает ActionNode->Initialize(DataprepAsset, ActionAsset, DataprepAsset->GetActionIndex(ActionAsset))
1193   Объявляет — TSharedPtr<SDataprepGraphActionNode> ActionGraphNode = SNew(SDataprepGraphActionNode, ActionNode/*, SharedThis(this)*/) .DataprepEditor(DataprepEditor);
1196   Если (TrackNodePtr.IsValid())
1198     Вызывает ActionGraphNode->SetParentTrackNode(TrackNodePtr)
1201   Операция — ActionsListWidgetPtr->AddSlot() .AutoHeight() [ ActionGraphNode.ToSharedRef() ]
1207   Записывает в ActionGraphNodes[Index] значение ActionGraphNode
1210 Если (GraphPanelPtr.IsValid())
1212   Перебор — for ( TSharedPtr<SDataprepGraphActionNode>& ActionGraphNode : ActionGraphNodes )
1214     Вызывает ActionGraphNode->SetOwner(GraphPanelPtr.ToSharedRef())
```

<a id="sym-189435"></a>

## SDataprepGraphActionGroupNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1219 · function

```
void SDataprepGraphActionGroupNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

AST · строки 1219–1233

```
1221 Вызывает SDataprepGraphBaseActionNode::SetParentTrackNode(InParentTrackNode)
1223 Если (ActionsListWidgetPtr.IsValid())
1225   Объявляет — FChildren* ListChildren = ActionsListWidgetPtr->GetChildren();
1228   Перебор — for(TSharedPtr<SDataprepGraphActionNode>& ActionGraphNode : ActionGraphNodes)
1230     Вызывает ActionGraphNode->SetParentTrackNode(InParentTrackNode)
```

<a id="sym-189436"></a>

## SDataprepGraphActionGroupNode::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1235 · function

```
FReply SDataprepGraphActionGroupNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1235–1259

```
1237 Объявляет — FReply Reply = SGraphNodeResizable::OnMouseButtonDown( MyGeometry, MouseEvent );
1239 Если ( !Reply.IsEventHandled() )
1241   Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
1243     Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode( GraphNode, MouseEvent )
1244     Возвращает FReply::Handled().DetectDrag( AsShared(), EKeys::LeftMouseButton )
1248   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
1250     Если ( !GetOwnerPanel()->SelectionManager.SelectedNodes.Contains( GraphNode ) )
1252       Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode( GraphNode, MouseEvent )
1254     Возвращает FReply::Handled()
1258 Возвращает Reply
```

<a id="sym-189437"></a>

## SDataprepGraphActionGroupNode::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1261 · function

```
FReply SDataprepGraphActionGroupNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1261–1280

```
1263 Объявляет — FReply Reply = SGraphNodeResizable::OnMouseButtonUp( MyGeometry, MouseEvent );
1265 Если ( !Reply.IsEventHandled() )
1267   Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
1269     Вызывает ensure(OwnerGraphPanelPtr.IsValid())
1271     Объявляет — const FVector2D Position = MouseEvent.GetScreenSpacePosition();
1272     Вызывает OwnerGraphPanelPtr.Pin()->SummonContextMenu(Position, Position, GraphNode, nullptr, TArray<UEdGraphPin*>())
1275     Возвращает FReply::Handled().ReleaseMouseCapture()
1279 Возвращает Reply
```

<a id="sym-189438"></a>

## SDataprepGraphActionGroupNode::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1282 · function

```
FReply SDataprepGraphActionGroupNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 1282–1290

```
1284 Если (UDataprepGraphActionGroupNode* Node = Cast<UDataprepGraphActionGroupNode>(GraphNode))
1286   Возвращает FReply::Handled().BeginDragDrop(FDragDropActionNode::New(SharedThis(ParentTrackNodePtr.Pin().Get()), SharedThis(this)))
1289 Возвращает FReply::Unhandled()
```

<a id="sym-189439"></a>

## SDataprepGraphActionGroupNode::OnCursorQuery

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1292 · function

```
FCursorReply SDataprepGraphActionGroupNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 1292–1305

```
1294 Объявляет — FCursorReply CursorReply = SGraphNodeResizable::OnCursorQuery( MyGeometry, CursorEvent );
1296 Если ( !CursorReply.IsEventHandled() )
1298   Объявляет — TOptional<EMouseCursor::Type> TheCursor = GetCursor();
1299   Возвращает ( TheCursor.IsSet() ) ? FCursorReply::Cursor( TheCursor.GetValue() ) : FCursorReply::Unhandled()
1304 Возвращает CursorReply
```

<a id="sym-189440"></a>

## SDataprepGraphActionGroupNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1307 · function

```
void SDataprepGraphActionGroupNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1307–1319

```
1310 Объявляет — TSharedPtr<FDragDropActionNode> DragOperation = DragDropEvent.GetOperationAs<FDragDropActionNode>();
1311 Если (ParentTrackNodePtr.IsValid() && DragOperation.IsValid())
1313   Вызывает ParentTrackNodePtr.Pin()->OnDragLeave(DragDropEvent)
1316 Записывает в DraggedIndex значение INDEX_NONE
1318 Вызывает SGraphNode::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-189441"></a>

## SDataprepGraphActionGroupNode::CreateNodeContentArea

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1321 · function

```
TSharedRef<SWidget> SDataprepGraphActionGroupNode::CreateNodeContentArea()
```

AST · строки 1321–1331

```
1323 Вызывает PopulateActionsListWidget()
1325 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ ActionsListWidgetPtr.ToSharedRef() ]
```

<a id="sym-189442"></a>

## SDataprepGraphActionGroupNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1333 · function

```
FReply SDataprepGraphActionGroupNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 1333–1346

```
1335 Вызывает SetCursor(EMouseCursor::Default)
1337 Записывает в DraggedIndex значение INDEX_NONE
1339 Объявляет — TSharedPtr<FDragDropActionNode> DragOperation = DragDropEvent.GetOperationAs<FDragDropActionNode>();
1340 Если (DragOperation.IsValid())
1342   Возвращает FReply::Handled().EndDragDrop()
1345 Возвращает SGraphNode::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-189443"></a>

## SDataprepGraphActionGroupNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1348 · function

```
const FSlateBrush * SDataprepGraphActionGroupNode::GetShadowBrush(bool bSelected) const
```

Возвращает результат FAppStyle::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1351

```
1350 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-189444"></a>

## SDataprepGraphActionGroupNode::UpdateExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1353 · function

```
void SDataprepGraphActionGroupNode::UpdateExecutionOrder()
```

AST · строки 1353–1357

```
1355 Вызывает ensure(Cast<UDataprepGraphActionGroupNode>(GraphNode))
1356 Записывает в ExecutionOrder значение Cast<UDataprepGraphActionGroupNode>(GraphNode)->GetExecutionOrder()
```

<a id="sym-189445"></a>

## SDataprepGraphActionGroupNode::GetNumActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.cpp, строка 1359 · function

```
int32 SDataprepGraphActionGroupNode::GetNumActions() const
```

AST · строки 1359–1370

```
1361 Объявляет — int32 NumActions = 0;
1362 Цикл — for (int32 Index = 0; Index < ActionGraphNodes.Num(); ++Index)
1364   Если (SDataprepGraphActionNode* Node = ActionGraphNodes[Index].Get())
1366     Обновляет NumActions операцией += с Node->GetDataprepAction() ? 1 : 0
1369 Возвращает NumActions
```

<a id="sym-189446"></a>

## SDataprepGraphBaseActionNode::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 23 · prototype

```
void SDataprepGraphBaseActionNode::Initialize(TWeakPtr<FDataprepEditor> InDataprepEditor,int32 InExecutionOrder,UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189398)

<a id="sym-189447"></a>

## SDataprepGraphBaseActionNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 25 · function

```
void SDataprepGraphBaseActionNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

Выполняет присваивание ParentTrackNodePtr из InParentTrackNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в ParentTrackNodePtr значение InParentTrackNode
```

<a id="sym-189448"></a>

## SDataprepGraphBaseActionNode::GetDataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 30 · prototype

```
UDataprepActionAsset * SDataprepGraphBaseActionNode::GetDataprepAction()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-189449"></a>

## SDataprepGraphBaseActionNode::IsActionGroup

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 32 · function

```
bool SDataprepGraphBaseActionNode::IsActionGroup() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-189450"></a>

## SDataprepGraphBaseActionNode::GetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 34 · function

```
TSharedPtr<SDataprepGraphTrackNode> SDataprepGraphBaseActionNode::GetParentTrackNode()
```

Возвращает результат ParentTrackNodePtr.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает ParentTrackNodePtr.Pin()
```

<a id="sym-189451"></a>

## SDataprepGraphBaseActionNode::GetExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 36 · function

```
int32 SDataprepGraphBaseActionNode::GetExecutionOrder() const
```

AST · строки 36–36

```
36 Возвращает ExecutionOrder
```

<a id="sym-189452"></a>

## SDataprepGraphBaseActionNode::UpdateExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 38 · prototype

```
void SDataprepGraphBaseActionNode::UpdateExecutionOrder()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-189453"></a>

## SDataprepGraphBaseActionNode::UpdateProxyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 41 · prototype

```
void SDataprepGraphBaseActionNode::UpdateProxyNode(const FVector2D & Position)
```

[Разбор связанной реализации](symbols-0190.md#sym-189405)

Комментарий исходника

```
Update the proxy node with relative position in track node
```

<a id="sym-189454"></a>

## SDataprepGraphBaseActionNode::GetOuterPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 43 · prototype

```
FMargin SDataprepGraphBaseActionNode::GetOuterPadding() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189426)

<a id="sym-189455"></a>

## SDataprepGraphBaseActionNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 46 · prototype

```
FReply SDataprepGraphBaseActionNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189399)

Комментарий исходника

```
SWidget interface
```

<a id="sym-189456"></a>

## SDataprepGraphBaseActionNode::ComputeDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 50 · prototype

```
FVector2D SDataprepGraphBaseActionNode::ComputeDesiredSize(float f) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189400)

Комментарий исходника

```
~ Begin SPanel Interface
```

<a id="sym-189457"></a>

## SDataprepGraphBaseActionNode::GetNodeMinimumSize2f

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 54 · prototype

```
FVector2f SDataprepGraphBaseActionNode::GetNodeMinimumSize2f() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189401)

Комментарий исходника

```
~ Begin SGraphNodeResizable Interface
```

<a id="sym-189458"></a>

## SDataprepGraphBaseActionNode::GetNodeMaximumSize2f

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 55 · prototype

```
FVector2f SDataprepGraphBaseActionNode::GetNodeMaximumSize2f() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189402)

<a id="sym-189459"></a>

## SDataprepGraphBaseActionNode::CreateBackground

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 80 · prototype

```
TSharedRef<SWidget> SDataprepGraphBaseActionNode::CreateBackground(const TAttribute<FSlateColor> & ColorAndOpacity)
```

[Разбор связанной реализации](symbols-0190.md#sym-189412)

<a id="sym-189460"></a>

## SDataprepGraphActionNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 90 · function

```
SDataprepGraphActionNode::SLATE_BEGIN_ARGS(SDataprepGraphActionNode)
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-189461"></a>

## SDataprepGraphActionNode::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 91 · prototype

```
SDataprepGraphActionNode::SLATE_ARGUMENT(TWeakPtr<FDataprepEditor>,DataprepEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189462"></a>

## SDataprepGraphActionNode::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 97 · prototype

```
FReply SDataprepGraphActionNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189415)

Комментарий исходника

```
SWidget interface
```

<a id="sym-189463"></a>

## SDataprepGraphActionNode::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 98 · prototype

```
FReply SDataprepGraphActionNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189416)

<a id="sym-189464"></a>

## SDataprepGraphActionNode::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 99 · prototype

```
FReply SDataprepGraphActionNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189420)

<a id="sym-189465"></a>

## SDataprepGraphActionNode::OnCursorQuery

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 100 · prototype

```
FCursorReply SDataprepGraphActionNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189417)

<a id="sym-189466"></a>

## SDataprepGraphActionNode::SetOwner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 101 · prototype

```
void SDataprepGraphActionNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

[Разбор связанной реализации](symbols-0190.md#sym-189419)

<a id="sym-189467"></a>

## SDataprepGraphActionNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 102 · prototype

```
void SDataprepGraphActionNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189422)

<a id="sym-189468"></a>

## SDataprepGraphActionNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 106 · prototype

```
void SDataprepGraphActionNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0190.md#sym-189406)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-189469"></a>

## SDataprepGraphActionNode::CreateNodeContentArea

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 107 · prototype

```
TSharedRef<SWidget> SDataprepGraphActionNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0190.md#sym-189413)

<a id="sym-189470"></a>

## SDataprepGraphActionNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 108 · prototype

```
FReply SDataprepGraphActionNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189421)

<a id="sym-189471"></a>

## SDataprepGraphActionNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 109 · prototype

```
const FSlateBrush * SDataprepGraphActionNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189414)

<a id="sym-189472"></a>

## SDataprepGraphActionNode::UpdateExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 113 · prototype

```
void SDataprepGraphActionNode::UpdateExecutionOrder()
```

[Разбор связанной реализации](symbols-0190.md#sym-189430)

Комментарий исходника

```
SDataprepGraphBaseActionNode interface
```

<a id="sym-189473"></a>

## SDataprepGraphActionNode::GetDataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 114 · function

```
UDataprepActionAsset * SDataprepGraphActionNode::GetDataprepAction()
```

Возвращает результат DataprepActionPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–114

```
114 Возвращает DataprepActionPtr.Get()
```

<a id="sym-189474"></a>

## SDataprepGraphActionNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 115 · prototype

```
void SDataprepGraphActionNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189404)

<a id="sym-189475"></a>

## SDataprepGraphActionNode::GetInsertColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 119 · prototype

```
FSlateColor SDataprepGraphActionNode::GetInsertColor(int32 Index)
```

[Разбор связанной реализации](symbols-0190.md#sym-189423)

Комментарий исходника

```
Callback used by insert nodes to determine their background color
```

<a id="sym-189476"></a>

## SDataprepGraphActionNode::SetDraggedIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 122 · prototype

```
void SDataprepGraphActionNode::SetDraggedIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0190.md#sym-189424)

Комментарий исходника

```
Set index of step node being dragged
```

<a id="sym-189477"></a>

## SDataprepGraphActionNode::GetHoveredIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 125 · function

```
int32 SDataprepGraphActionNode::GetHoveredIndex()
```

AST · строки 125–125

```
125 Возвращает InsertIndex
```

<a id="sym-189478"></a>

## SDataprepGraphActionNode::SetHoveredIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 126 · prototype

```
void SDataprepGraphActionNode::SetHoveredIndex(int32 Index)
```

[Разбор связанной реализации](symbols-0190.md#sym-189425)

<a id="sym-189479"></a>

## SDataprepGraphActionNode::OnStepsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 130 · prototype

```
void SDataprepGraphActionNode::OnStepsChanged()
```

[Разбор связанной реализации](symbols-0190.md#sym-189428)

Комментарий исходника

```
Callback to handle changes on array of steps in action
```

<a id="sym-189480"></a>

## SDataprepGraphActionNode::PopulateActionStepListWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 133 · prototype

```
void SDataprepGraphActionNode::PopulateActionStepListWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189427)

Комментарий исходника

```
Reconstructs the list of widgets associated with the action's steps
```

<a id="sym-189481"></a>

## SDataprepGraphActionNode::GetBottomWidgetText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 135 · prototype

```
FText SDataprepGraphActionNode::GetBottomWidgetText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189429)

<a id="sym-189482"></a>

## SDataprepGraphActionGroupNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 161 · function

```
SDataprepGraphActionGroupNode::SLATE_BEGIN_ARGS(SDataprepGraphActionGroupNode)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-189483"></a>

## SDataprepGraphActionGroupNode::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 162 · prototype

```
SDataprepGraphActionGroupNode::SLATE_ARGUMENT(TWeakPtr<FDataprepEditor>,DataprepEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189484"></a>

## SDataprepGraphActionGroupNode::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 168 · prototype

```
FReply SDataprepGraphActionGroupNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189436)

Комментарий исходника

```
SWidget interface
```

<a id="sym-189485"></a>

## SDataprepGraphActionGroupNode::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 169 · prototype

```
FReply SDataprepGraphActionGroupNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189437)

<a id="sym-189486"></a>

## SDataprepGraphActionGroupNode::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 170 · prototype

```
FReply SDataprepGraphActionGroupNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189438)

<a id="sym-189487"></a>

## SDataprepGraphActionGroupNode::OnCursorQuery

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 171 · prototype

```
FCursorReply SDataprepGraphActionGroupNode::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189439)

<a id="sym-189488"></a>

## SDataprepGraphActionGroupNode::SetOwner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 172 · prototype

```
void SDataprepGraphActionGroupNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

[Разбор связанной реализации](symbols-0190.md#sym-189418)

<a id="sym-189489"></a>

## SDataprepGraphActionGroupNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 173 · prototype

```
void SDataprepGraphActionGroupNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189440)

<a id="sym-189490"></a>

## SDataprepGraphActionGroupNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 177 · prototype

```
void SDataprepGraphActionGroupNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0190.md#sym-189432)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-189491"></a>

## SDataprepGraphActionGroupNode::CreateNodeContentArea

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 178 · prototype

```
TSharedRef<SWidget> SDataprepGraphActionGroupNode::CreateNodeContentArea()
```

[Разбор связанной реализации](symbols-0190.md#sym-189441)

<a id="sym-189492"></a>

## SDataprepGraphActionGroupNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 179 · prototype

```
FReply SDataprepGraphActionGroupNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189442)

<a id="sym-189493"></a>

## SDataprepGraphActionGroupNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 180 · prototype

```
const FSlateBrush * SDataprepGraphActionGroupNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189443)

<a id="sym-189494"></a>

## SDataprepGraphActionGroupNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 184 · prototype

```
void SDataprepGraphActionGroupNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189435)

Комментарий исходника

```
SDataprepGraphBaseActionNode interface
```

<a id="sym-189495"></a>

## SDataprepGraphActionGroupNode::IsActionGroup

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 185 · function

```
bool SDataprepGraphActionGroupNode::IsActionGroup() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 185–185

```
185 Возвращает true
```

<a id="sym-189496"></a>

## SDataprepGraphActionGroupNode::UpdateExecutionOrder

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 186 · prototype

```
void SDataprepGraphActionGroupNode::UpdateExecutionOrder()
```

[Разбор связанной реализации](symbols-0190.md#sym-189444)

<a id="sym-189497"></a>

## SDataprepGraphActionGroupNode::GetDataprepAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 190 · function

```
UDataprepActionAsset * SDataprepGraphActionGroupNode::GetDataprepAction()
```

AST · строки 190–193

```
192 Возвращает ActionGraphNodes.Num() > 0 ? ActionGraphNodes[0]->GetDataprepAction() : nullptr
```

<a id="sym-189498"></a>

## SDataprepGraphActionGroupNode::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 195 · function

```
UDataprepActionAsset * SDataprepGraphActionGroupNode::GetAction(int32 InIndex)
```

AST · строки 195–198

```
197 Возвращает ActionGraphNodes.IsValidIndex(InIndex) ? ActionGraphNodes[InIndex]->GetDataprepAction() : nullptr
```

<a id="sym-189499"></a>

## SDataprepGraphActionGroupNode::GetNumActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 200 · prototype

```
int32 SDataprepGraphActionGroupNode::GetNumActions() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189445)

<a id="sym-189500"></a>

## SDataprepGraphActionGroupNode::PopulateActionsListWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionNode.h, строка 203 · prototype

```
void SDataprepGraphActionGroupNode::PopulateActionsListWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189434)

<a id="sym-189501"></a>

## SDataprepGraphActionStepNode::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 27 · function

```
void SDataprepGraphActionStepNode::Construct(const FArguments & InArgs,UDataprepGraphActionStepNode * InActionStepNode,const TSharedPtr<SDataprepGraphActionNode> & InParent)
```

AST · строки 27–37

```
29 Записывает в StepIndex значение InActionStepNode->GetStepIndex()
31 Записывает в ParentNodePtr значение InParent
32 Записывает в GraphNode значение InActionStepNode
33 Записывает в DataprepEditor значение InArgs._DataprepEditor
35 Вызывает SetCursor(EMouseCursor::CardinalCross)
36 Вызывает UpdateGraphNode()
```

<a id="sym-189502"></a>

## SDataprepGraphActionStepNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 39 · function

```
void SDataprepGraphActionStepNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

Выполняет присваивание ParentTrackNodePtr из InParentTrackNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в ParentTrackNodePtr значение InParentTrackNode
```

<a id="sym-189503"></a>

## SDataprepGraphActionStepNode::GetStepTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 44 · function

```
TSharedPtr<SWidget> SDataprepGraphActionStepNode::GetStepTitleWidget() const
```

AST · строки 44–85

```
46 Если (SDataprepActionBlock* ActionStepBlock = ActionStepBlockPtr.Get())
48   Объявляет — TAttribute<FSlateColor> BlockColorAndOpacity = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepGraphActionStepNode::GetBlockOverlayColor));
50   Возвращает SNew(SOverlay) + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.DnD.Outter.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SDataprepGraphBaseActionNode::CreateBackground(BlockColorAndOpacity) ] + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.DnD.Inner.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SDataprepGraphBaseActionNode::CreateBackground(FDataprepEditorStyle::GetColor( "DataprepActionStep.BackgroundColor" )) ] + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.DnD.Inner.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 10.f) .VAlign(VAlign_Center) [ ActionStepBlock->GetTitleWidget() ] ]
84 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-189504"></a>

## SDataprepGraphActionStepNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 87 · function

```
void SDataprepGraphActionStepNode::UpdateGraphNode()
```

AST · строки 87–281

```
90 Вызывает InputPins.Empty()
91 Вызывает OutputPins.Empty()
92 Вызывает RightNodeBox.Reset()
93 Вызывает LeftNodeBox.Reset()
95 Объявляет — TSharedRef<SWidget> ActionBlockPtr = SNullWidget::NullWidget;
96 Если (UDataprepGraphActionStepNode* ActionStepNode = Cast<UDataprepGraphActionStepNode>(GraphNode))
98   Объявляет — TSharedRef< FDataprepSchemaActionContext > StepData = MakeShared< FDataprepSchemaActionContext >();
99   Записывает в StepData->DataprepActionPtr значение ActionStepNode->GetDataprepActionAsset()
100   Записывает в StepData->DataprepActionStepPtr значение ActionStepNode->GetDataprepActionStep()
101   Записывает в StepData->StepIndex значение ActionStepNode->GetStepIndex()
103   Если ( UDataprepActionStep* ActionStep = StepData->DataprepActionStepPtr.Get())
105     Объявляет — UDataprepParameterizableObject* StepObject = ActionStep->GetStepObject();
107     Объявляет — bool bIsPreviewed = false;
108     Если (TSharedPtr<FDataprepEditor> DataprepEditorPtr = DataprepEditor.Pin())
110       Записывает в bIsPreviewed значение DataprepEditorPtr->IsPreviewingStep( StepObject )
113     Объявляет — UClass* StepType = FDataprepCoreUtils::GetTypeOfActionStep( StepObject );
114     Если (StepType == UDataprepOperation::StaticClass())
116       Объявляет — UDataprepOperation* Operation = static_cast<UDataprepOperation*>( StepObject );
117       Записывает в ActionStepBlockPtr значение StaticCastSharedRef<SDataprepActionBlock>( SNew(SDataprepOperation, Operation, StepData) )
119     Иначе
119       Если (StepType == UDataprepFilter::StaticClass())
121         Объявляет — UDataprepFilter* Filter = static_cast<UDataprepFilter*>( StepObject );
123         Записывает в ActionStepBlockPtr значение StaticCastSharedRef<SDataprepActionBlock>( SNew( SDataprepFilter, *Filter, StepData ) .IsPreviewed( bIsPreviewed ) )
128       Иначе
128         Если ( StepType == UDataprepFilterNoFetcher::StaticClass() )
130           Объявляет — UDataprepFilterNoFetcher* Filter = static_cast<UDataprepFilterNoFetcher*>( StepObject );
132           Записывает в ActionStepBlockPtr значение StaticCastSharedRef<SDataprepActionBlock>( SNew( SDataprepFilterNoFetcher, *Filter, StepData ) .IsPreviewed( bIsPreviewed ) )
137         Иначе
137           Если (StepType == UDataprepSelectionTransform::StaticClass())
139             Объявляет — UDataprepSelectionTransform* SelectionTransform = static_cast<UDataprepSelectionTransform*>( StepObject );
140             Записывает в ActionStepBlockPtr значение StaticCastSharedRef<SDataprepActionBlock>( SNew(SDataprepSelectionTransform, SelectionTransform, StepData) )
143     Если (ActionStepBlockPtr.IsValid())
145       Записывает в ActionBlockPtr значение ActionStepBlockPtr->AsShared()
150 Объявляет — TAttribute<FMargin> OverlayDisabledPadding = TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDataprepGraphActionStepNode::GetBlockDisabledPadding));
151 Объявляет — TAttribute<FMargin> OverlayPadding = TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDataprepGraphActionStepNode::GetBlockPadding));
152 Объявляет — TAttribute<FMargin> ArrowOverlayPadding = TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SDataprepGraphActionStepNode::GetArrowPadding));
153 Объявляет — TAttribute<FSlateColor> BlockColorAndOpacity = TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SDataprepGraphActionStepNode::GetBlockOverlayColor));
155 Операция — this->GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(5.0f, 0.0f, 10.0f, 0.0f)) [ SNew( SSeparator ) .SeparatorImage(FAppStyle::GetBrush( "ThinLine.Horizontal" )) .Thickness(2.f) .Orientation(EOrientation::Orient_Horizontal) .ColorAndOpacity(this, &SDataprepGraphActionStepNode::GetDragAndDropColor) ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SOverlay) + SOverlay::Slot() .Padding(OverlayPadding) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SDataprepGraphActionNode::CreateBackground(BlockColorAndOpacity) ] + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SDataprepGraphActionNode::CreateBackground(FDataprepEditorStyle::GetColor( "DataprepActionStep.BackgroundColor" )) ] + SOverlay::Slot() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.Padding" )) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ ActionBlockPtr ] + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(OverlayDisabledPadding) [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.5f)) .Image(FDataprepEditorStyle::GetBrush("DataprepEditor.Node.Body")) .Visibility_Raw( this, &SDataprepGraphActionStepNode::GetDisabledOverlayVisbility ) ] ] +SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, -3.0f) [ SNew(SOverlay) + SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(SDataprepGraphActionStepNode::GetBlockOverlayColor()) .Image(FDataprepEditorStyle::GetBrush("DataprepEditor.ActionStepNode.ArrowNext")) .Visibility_Lambda([this]() { if ( IsSelected() && !IsLastStep() ) { return EVisibility::Visible; } return EVisibility::Hidden; }) ] ] + SOverlay::Slot() .Padding(4, 0, 4, 3) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(FDataprepEditorStyle::GetColor( "DataprepActionStep.BackgroundColor" )) .Image(FDataprepEditorStyle::GetBrush("DataprepEditor.ActionStepNode.ArrowNext")) .Visibility_Lambda([this]() { return IsLastStep() ? EVisibility::Collapsed : EVisibility::Visible; }) ] ] + SOverlay::Slot() .Padding(ArrowOverlayPadding) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SImage) .ColorAndOpacity(FLinearColor(0.0f, 0.0f, 0.0f, 0.5f)) .Image(FDataprepEditorStyle::GetBrush("DataprepEditor.ActionStepNode.ArrowNext")) .Visibility_Lambda([&]() { if ( !IsLastStep() ) { return GetDisabledOverlayVisbility(); } return EVisibility::Collapsed; }) ] ] ] ]
```

<a id="sym-189505"></a>

## SDataprepGraphActionStepNode::UpdateGraphNode::__anon21768f5d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 230 · function

```
SDataprepGraphActionStepNode::UpdateGraphNode::__anon21768f5d0102()
```

Лямбда AST · строки 230–236

```
229 Захват лямбды — [this]
231 Если ( IsSelected() && !IsLastStep() )
233   Возвращает EVisibility::Visible
235 Возвращает EVisibility::Hidden
```

<a id="sym-189506"></a>

## SDataprepGraphActionStepNode::UpdateGraphNode::__anon21768f5d0202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 252 · function

```
SDataprepGraphActionStepNode::UpdateGraphNode::__anon21768f5d0202()
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [this]
253 Возвращает IsLastStep() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-189507"></a>

## SDataprepGraphActionStepNode::UpdateGraphNode::__anon21768f5d0302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 270 · function

```
SDataprepGraphActionStepNode::UpdateGraphNode::__anon21768f5d0302()
```

Лямбда AST · строки 270–276

```
269 Захват лямбды — [&]
271 Если ( !IsLastStep() )
273   Возвращает GetDisabledOverlayVisbility()
275 Возвращает EVisibility::Collapsed
```

<a id="sym-189508"></a>

## SDataprepGraphActionStepNode::IsLastStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 283 · function

```
bool SDataprepGraphActionStepNode::IsLastStep() const
```

AST · строки 283–293

```
285 Если ( UDataprepGraphActionStepNode* StepNode = Cast<UDataprepGraphActionStepNode>(GraphNode) )
287   Если ( const UDataprepActionAsset* ActionAsset = StepNode->GetDataprepActionAsset() )
289     Возвращает ( ( ActionAsset->GetStepsCount() - 1 ) == StepIndex )
292 Возвращает true
```

<a id="sym-189509"></a>

## SDataprepGraphActionStepNode::IsSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 295 · function

```
bool SDataprepGraphActionStepNode::IsSelected() const
```

AST · строки 295–299

```
297 Объявляет — TSharedPtr<SGraphPanel> OwnerPanel = GetOwnerPanel();
298 Возвращает OwnerPanel.IsValid() ? OwnerPanel->SelectionManager.SelectedNodes.Contains(GraphNode) : false
```

<a id="sym-189510"></a>

## SDataprepGraphActionStepNode::GetDisabledOverlayVisbility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 301 · function

```
EVisibility SDataprepGraphActionStepNode::GetDisabledOverlayVisbility() const
```

AST · строки 301–318

```
303 Если ( UDataprepGraphActionStepNode* StepNode = Cast<UDataprepGraphActionStepNode>(GraphNode) )
305   Если ( const UDataprepActionAsset* ActionAsset = StepNode->GetDataprepActionAsset() )
307     Объявляет — const UDataprepActionStep* ActionStep = ActionAsset->GetStep(StepIndex).Get();
310     Если ( ActionAsset->bIsEnabled && ActionStep && !ActionStep->bIsEnabled )
312       Возвращает EVisibility::Visible
317 Возвращает EVisibility::Collapsed
```

<a id="sym-189511"></a>

## SDataprepGraphActionStepNode::GetBlockOverlayColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 320 · function

```
FSlateColor SDataprepGraphActionStepNode::GetBlockOverlayColor() const
```

AST · строки 320–325

```
322 Объявляет — static const FSlateColor BlockColor = FDataprepEditorStyle::GetColor( "DataprepActionStep.Filter.OutlineColor" );
324 Возвращает ActionStepBlockPtr.IsValid() ? ActionStepBlockPtr->GetOutlineColor() : BlockColor
```

<a id="sym-189512"></a>

## SDataprepGraphActionStepNode::GetBlockPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 327 · function

```
FMargin SDataprepGraphActionStepNode::GetBlockPadding()
```

AST · строки 327–333

```
329 Объявляет — static const FMargin Selected = FDataprepEditorStyle::GetMargin( "DataprepActionStep.Outter.Selected.Padding" );
330 Объявляет — static const FMargin Regular = FDataprepEditorStyle::GetMargin( "DataprepActionStep.Outter.Regular.Padding" );
332 Возвращает IsSelected() ? Selected : Regular
```

<a id="sym-189513"></a>

## SDataprepGraphActionStepNode::GetBlockDisabledPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 335 · function

```
FMargin SDataprepGraphActionStepNode::GetBlockDisabledPadding()
```

AST · строки 335–341

```
337 Объявляет — static const FMargin Selected = FDataprepEditorStyle::GetMargin( "DataprepActionStep.Outter.Selected.Padding" );
338 Объявляет — static const FMargin Regular = FDataprepEditorStyle::GetMargin( "DataprepActionStep.Outter.Disabled.Padding" );
340 Возвращает IsSelected() ? Selected : Regular
```

<a id="sym-189514"></a>

## SDataprepGraphActionStepNode::GetArrowPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 343 · function

```
FMargin SDataprepGraphActionStepNode::GetArrowPadding()
```

AST · строки 343–346

```
345 Возвращает IsSelected() ? FMargin(3, 3, 3, 0) : FMargin(3, 0, 3, 3)
```

<a id="sym-189515"></a>

## SDataprepGraphActionStepNode::GetDragAndDropColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 348 · function

```
FSlateColor SDataprepGraphActionStepNode::GetDragAndDropColor() const
```

AST · строки 348–351

```
350 Возвращает ParentNodePtr.Pin()->GetInsertColor(StepIndex)
```

<a id="sym-189516"></a>

## SDataprepGraphActionStepNode::GetBorderBackgroundColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 353 · function

```
FSlateColor SDataprepGraphActionStepNode::GetBorderBackgroundColor() const
```

AST · строки 353–359

```
355 Объявляет — static const FLinearColor Selected = FDataprepEditorStyle::GetColor( "DataprepActionStep.DragAndDrop" );
356 Объявляет — static const FLinearColor BackgroundColor = FDataprepEditorStyle::GetColor("DataprepActionStep.BackgroundColor");
358 Возвращает IsSelected() ? Selected : BackgroundColor
```

<a id="sym-189517"></a>

## SDataprepGraphActionStepNode::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 361 · function

```
FReply SDataprepGraphActionStepNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 361–391

```
363 Если ( MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton )
365   Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode( GraphNode, MouseEvent )
367   Если (ParentNodePtr.IsValid())
369     Объявляет — UDataprepActionAppearance* ParentAppearance = ParentNodePtr.Pin()->GetDataprepAction()->GetAppearance();
371     Если (ParentAppearance->GroupId != INDEX_NONE)
374       Возвращает FReply::Handled()
377   Возвращает FReply::Handled().DetectDrag( AsShared(), EKeys::LeftMouseButton )
381 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
383   Если ( !GetOwnerPanel()->SelectionManager.SelectedNodes.Contains( GraphNode ) )
385     Вызывает GetOwnerPanel()->SelectionManager.ClickedOnNode( GraphNode, MouseEvent )
387   Возвращает FReply::Handled()
390 Возвращает SGraphNode::OnMouseButtonDown( MyGeometry, MouseEvent)
```

<a id="sym-189518"></a>

## SDataprepGraphActionStepNode::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 393 · function

```
FReply SDataprepGraphActionStepNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 393–406

```
395 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton )
397   Вызывает ensure(OwnerGraphPanelPtr.IsValid())
399   Объявляет — const FVector2D Position = MouseEvent.GetScreenSpacePosition();
400   Вызывает OwnerGraphPanelPtr.Pin()->SummonContextMenu( Position, Position, GraphNode, nullptr, TArray<UEdGraphPin*>() )
402   Возвращает FReply::Handled()
405 Возвращает FReply::Unhandled()
```

<a id="sym-189519"></a>

## SDataprepGraphActionStepNode::OnMouseMove

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 408 · function

```
FReply SDataprepGraphActionStepNode::OnMouseMove(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает FReply::Unhandled()
```

<a id="sym-189520"></a>

## SDataprepGraphActionStepNode::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 413 · function

```
FReply SDataprepGraphActionStepNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 413–428

```
415 Если (UDataprepGraphActionStepNode* ActionStepNode = Cast<UDataprepGraphActionStepNode>(GraphNode))
417   Если (UDataprepActionStep* ActionStep = ActionStepNode->GetDataprepActionStep())
419     Если (SDataprepGraphActionNode* ActionNode = ParentNodePtr.Pin().Get())
421       Вызывает ActionNode->SetDraggedIndex(StepIndex)
422       Возвращает FReply::Handled().BeginDragDrop(FDataprepDragDropOp::New( SharedThis(ActionNode->GetParentTrackNode().Get()), SharedThis(this)))
427 Возвращает FReply::Unhandled()
```

<a id="sym-189521"></a>

## SDataprepGraphActionStepNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 430 · function

```
void SDataprepGraphActionStepNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 430–456

```
433 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
434 Если (DragNodeOp.IsValid())
436   Вызывает ParentTrackNodePtr.Pin()->OnDragLeave(DragDropEvent)
438   Если (UDataprepActionAsset* DataprepAction = ParentNodePtr.Pin()->GetDataprepAction())
440     Если (DataprepAction->GetAppearance()->GroupId == INDEX_NONE)
443       Вызывает DragNodeOp->SetHoveredNode(GraphNode)
444       Вызывает ParentNodePtr.Pin()->SetHoveredIndex(StepIndex)
446     Иначе
448       Вызывает DragNodeOp->SetHoveredNode(nullptr)
449       Вызывает ParentNodePtr.Pin()->SetHoveredIndex(INDEX_NONE)
452   Завершает вызов без значения
455 Вызывает SGraphNode::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-189522"></a>

## SDataprepGraphActionStepNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 458 · function

```
FReply SDataprepGraphActionStepNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 458–488

```
460 Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
461 Если (AssetOp.IsValid())
463   Возвращает FReply::Handled()
467 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
468 Если (DragNodeOp.IsValid())
470   Если (UDataprepActionAsset* DataprepAction = ParentNodePtr.Pin()->GetDataprepAction())
472     Если (DataprepAction->GetAppearance()->GroupId == INDEX_NONE)
475       Вызывает DragNodeOp->SetHoveredNode(GraphNode)
476       Вызывает ParentNodePtr.Pin()->SetHoveredIndex(StepIndex)
478     Иначе
480       Вызывает DragNodeOp->SetHoveredNode(nullptr)
481       Вызывает ParentNodePtr.Pin()->SetHoveredIndex(INDEX_NONE)
484   Возвращает FReply::Handled()
487 Возвращает SGraphNode::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-189523"></a>

## SDataprepGraphActionStepNode::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 490 · function

```
void SDataprepGraphActionStepNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 490–503

```
492 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
493 Если (DragNodeOp.IsValid())
496   Вызывает DragNodeOp->SetHoveredNode(nullptr)
497   Вызывает ParentNodePtr.Pin()->SetHoveredIndex(INDEX_NONE)
499   Завершает вызов без значения
502 Вызывает SGraphNode::OnDragLeave(DragDropEvent)
```

<a id="sym-189524"></a>

## SDataprepGraphActionStepNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.cpp, строка 505 · function

```
FReply SDataprepGraphActionStepNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 505–518

```
507 Вызывает ParentNodePtr.Pin()->SetDraggedIndex(INDEX_NONE)
510 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionStepNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
511 Если (DragActionStepNodeOp.IsValid() && !GetOwnerPanel()->SelectionManager.IsNodeSelected(GraphNode))
513   Объявляет — const FVector2f NodeAddPosition = NodeCoordToGraphCoord( MyGeometry.AbsoluteToLocal( DragDropEvent.GetScreenSpacePosition() ) );
514   Возвращает DragActionStepNodeOp->DroppedOnNode(DragDropEvent.GetScreenSpacePosition(), NodeAddPosition)
517 Возвращает SGraphNode::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-189525"></a>

## SDataprepGraphActionStepNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 24 · function

```
SDataprepGraphActionStepNode::SLATE_BEGIN_ARGS(SDataprepGraphActionStepNode)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-189526"></a>

## SDataprepGraphActionStepNode::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 25 · prototype

```
SDataprepGraphActionStepNode::SLATE_ARGUMENT(TWeakPtr<FDataprepEditor>,DataprepEditor)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189527"></a>

## SDataprepGraphActionStepNode::OnMouseButtonDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 31 · prototype

```
FReply SDataprepGraphActionStepNode::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189517)

Комментарий исходника

```
SWidget interface
```

<a id="sym-189528"></a>

## SDataprepGraphActionStepNode::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 32 · prototype

```
FReply SDataprepGraphActionStepNode::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189518)

<a id="sym-189529"></a>

## SDataprepGraphActionStepNode::OnMouseMove

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 33 · prototype

```
FReply SDataprepGraphActionStepNode::OnMouseMove(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189519)

<a id="sym-189530"></a>

## SDataprepGraphActionStepNode::OnDragDetected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 34 · prototype

```
FReply SDataprepGraphActionStepNode::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189520)

<a id="sym-189531"></a>

## SDataprepGraphActionStepNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 38 · prototype

```
void SDataprepGraphActionStepNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0190.md#sym-189504)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-189532"></a>

## SDataprepGraphActionStepNode::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 39 · prototype

```
void SDataprepGraphActionStepNode::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189521)

<a id="sym-189533"></a>

## SDataprepGraphActionStepNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 40 · prototype

```
FReply SDataprepGraphActionStepNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189522)

<a id="sym-189534"></a>

## SDataprepGraphActionStepNode::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 41 · prototype

```
void SDataprepGraphActionStepNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189523)

<a id="sym-189535"></a>

## SDataprepGraphActionStepNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 42 · prototype

```
FReply SDataprepGraphActionStepNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189524)

<a id="sym-189536"></a>

## SDataprepGraphActionStepNode::IsNameReadOnly

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 43 · function

```
bool SDataprepGraphActionStepNode::IsNameReadOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-189537"></a>

## SDataprepGraphActionStepNode::GetTitleRect

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 44 · function

```
FSlateRect SDataprepGraphActionStepNode::GetTitleRect() const
```

Возвращает результат FSlateRect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FSlateRect()
```

<a id="sym-189538"></a>

## SDataprepGraphActionStepNode::GetStepIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 47 · function

```
int32 SDataprepGraphActionStepNode::GetStepIndex() const
```

AST · строки 47–47

```
47 Возвращает StepIndex
```

<a id="sym-189539"></a>

## SDataprepGraphActionStepNode::SetStepIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 48 · function

```
void SDataprepGraphActionStepNode::SetStepIndex(int32 InStepIndex)
```

Выполняет присваивание StepIndex из InStepIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в StepIndex значение InStepIndex
```

<a id="sym-189540"></a>

## SDataprepGraphActionStepNode::GetStepTitleWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 51 · prototype

```
TSharedPtr<SWidget> SDataprepGraphActionStepNode::GetStepTitleWidget() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189503)

Комментарий исходника

```
Returns a pointer to a widget displaying only the title of the action step
```

<a id="sym-189541"></a>

## SDataprepGraphActionStepNode::SetParentTrackNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 53 · prototype

```
void SDataprepGraphActionStepNode::SetParentTrackNode(TSharedPtr<SDataprepGraphTrackNode> InParentTrackNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189502)

<a id="sym-189542"></a>

## SDataprepGraphActionStepNode::GetParentNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 55 · function

```
TWeakPtr<SDataprepGraphActionNode> SDataprepGraphActionStepNode::GetParentNode() const
```

AST · строки 55–55

```
55 Возвращает ParentNodePtr
```

<a id="sym-189543"></a>

## SDataprepGraphActionStepNode::GetBorderBackgroundColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 61 · prototype

```
FSlateColor SDataprepGraphActionStepNode::GetBorderBackgroundColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189516)

Комментарий исходника

```
Returns a color depending whether the action step is selected or not
```

<a id="sym-189544"></a>

## SDataprepGraphActionStepNode::GetDragAndDropColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 65 · prototype

```
FSlateColor SDataprepGraphActionStepNode::GetDragAndDropColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189515)

Комментарий исходника

```
Returns a color depending whether the action step is hovered or not
```

<a id="sym-189545"></a>

## SDataprepGraphActionStepNode::GetBlockOverlayColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 67 · prototype

```
FSlateColor SDataprepGraphActionStepNode::GetBlockOverlayColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189511)

<a id="sym-189546"></a>

## SDataprepGraphActionStepNode::GetBlockPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 69 · prototype

```
FMargin SDataprepGraphActionStepNode::GetBlockPadding()
```

[Разбор связанной реализации](symbols-0190.md#sym-189512)

<a id="sym-189547"></a>

## SDataprepGraphActionStepNode::GetBlockDisabledPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 70 · prototype

```
FMargin SDataprepGraphActionStepNode::GetBlockDisabledPadding()
```

[Разбор связанной реализации](symbols-0190.md#sym-189513)

<a id="sym-189548"></a>

## SDataprepGraphActionStepNode::GetArrowPadding

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 72 · prototype

```
FMargin SDataprepGraphActionStepNode::GetArrowPadding()
```

[Разбор связанной реализации](symbols-0190.md#sym-189514)

<a id="sym-189549"></a>

## SDataprepGraphActionStepNode::IsLastStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 74 · prototype

```
bool SDataprepGraphActionStepNode::IsLastStep() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189508)

<a id="sym-189550"></a>

## SDataprepGraphActionStepNode::IsSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 76 · prototype

```
bool SDataprepGraphActionStepNode::IsSelected() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189509)

<a id="sym-189551"></a>

## SDataprepGraphActionStepNode::GetDisabledOverlayVisbility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphActionStepNode.h, строка 78 · prototype

```
EVisibility SDataprepGraphActionStepNode::GetDisabledOverlayVisbility() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189510)

<a id="sym-189552"></a>

## DataprepGraphEditorUtils::ForEachActionAndStep

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 40 · function

```
void DataprepGraphEditorUtils::ForEachActionAndStep(const TSet<UObject * > & Nodes,TFunctionRef<bool (UDataprepActionAsset *,UDataprepGraphActionNode *)> OnEachAction,TFunctionRef<bool (UDataprepParameterizableObject *,UDataprepActionStep *)> OnEachStep)
```

AST · строки 40–77

```
42 Перебор — for (UObject* Node : Nodes)
44   Если ( Node )
46     Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(Node))
48       Если ( OnEachAction( ActionNode->GetDataprepActionAsset(), ActionNode ) )
50         Выходит из ближайшего цикла или switch — break;
53     Иначе
53       Если (UDataprepGraphActionStepNode* StepNode = Cast<UDataprepGraphActionStepNode>(Node) )
55         Если (UDataprepActionAsset* Action = StepNode->GetDataprepActionAsset())
57           Если ( OnEachAction( Action, nullptr ) )
59             Выходит из ближайшего цикла или switch — break;
62           Объявляет — const int32 StepIndex = StepNode->GetStepIndex();
63           Если (UDataprepActionStep* Step = Action->GetStep(StepIndex).Get())
65             Если (UDataprepParameterizableObject* StepObject = Step->GetStepObject())
67               Если ( OnEachStep( StepObject, Step ) )
69                 Выходит из ближайшего цикла или switch — break;
```

<a id="sym-189553"></a>

## FDataprepGraphNodeFactory::CreateNodeWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 80 · function

```
TSharedPtr<SGraphNode> FDataprepGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

AST · строки 80–99

```
82 Если (UDataprepGraphRecipeNode* RecipeNode = Cast<UDataprepGraphRecipeNode>(InNode))
84   Возвращает SNew(SDataprepGraphTrackNode, RecipeNode) .NodeFactory( AsShared() )
87 Иначе
87   Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(InNode))
89     Возвращает SNew(SDataprepGraphActionNode, ActionNode) .DataprepEditor( DataprepEditor )
92   Иначе
92     Если (UDataprepGraphActionGroupNode* GroupNode = Cast<UDataprepGraphActionGroupNode>(InNode))
94       Возвращает SNew(SDataprepGraphActionGroupNode, GroupNode) .DataprepEditor( DataprepEditor )
98 Возвращает FGraphNodeFactory::CreateNodeWidget( InNode )
```

<a id="sym-189554"></a>

## FDataprepGraphEditorNodeFactory::CreateNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 101 · function

```
TSharedPtr<SGraphNode> FDataprepGraphEditorNodeFactory::CreateNode(UEdGraphNode * Node) const
```

AST · строки 101–117

```
103 Если (UDataprepGraphRecipeNode* RecipeNode = Cast<UDataprepGraphRecipeNode>(Node))
105   Возвращает SNew(SDataprepGraphTrackNode, RecipeNode)
107 Иначе
107   Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(Node))
109     Возвращает SNew(SDataprepGraphActionNode, ActionNode)
111   Иначе
111     Если (UDataprepGraphActionGroupNode* GroupNode = Cast<UDataprepGraphActionGroupNode>(Node))
113       Возвращает SNew(SDataprepGraphActionGroupNode, GroupNode)
116 Возвращает nullptr
```

<a id="sym-189555"></a>

## SDataprepGraphEditor::RegisterFactories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 119 · function

```
void SDataprepGraphEditor::RegisterFactories()
```

AST · строки 119–126

```
121 Если (!NodeFactory.IsValid())
123   Записывает в NodeFactory значение MakeShared<FDataprepGraphEditorNodeFactory>()
124   Вызывает FEdGraphUtilities::RegisterVisualNodeFactory(NodeFactory)
```

<a id="sym-189556"></a>

## SDataprepGraphEditor::UnRegisterFactories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 128 · function

```
void SDataprepGraphEditor::UnRegisterFactories()
```

AST · строки 128–135

```
130 Если (NodeFactory.IsValid())
132   Вызывает FEdGraphUtilities::UnregisterVisualNodeFactory(NodeFactory)
133   Вызывает NodeFactory.Reset()
```

<a id="sym-189557"></a>

## SDataprepGraphEditor::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 137 · function

```
void SDataprepGraphEditor::Construct(const FArguments & InArgs,UDataprepAsset * InDataprepAsset)
```

AST · строки 137–172

```
139 Вызывает check(InDataprepAsset)
140 Записывает в DataprepAssetPtr значение InDataprepAsset
141 Записывает в DataprepEditor значение InArgs._DataprepEditor
143 Объявляет — SGraphEditor::FGraphEditorEvents Events;
144 Записывает в Events.OnCreateNodeOrPinMenu значение SGraphEditor::FOnCreateNodeOrPinMenu::CreateSP(this, &SDataprepGraphEditor::OnCreateNodeOrPinMenu)
145 Записывает в Events.OnCreateActionMenuAtLocation значение SGraphEditor::FOnCreateActionMenuAtLocation::CreateSP(this, &SDataprepGraphEditor::OnCreateActionMenu)
146 Записывает в Events.OnVerifyTextCommit значение FOnNodeVerifyTextCommit::CreateSP(this, &SDataprepGraphEditor::OnNodeVerifyTitleCommit)
147 Записывает в Events.OnTextCommitted значение FOnNodeTextCommitted::CreateSP(this, &SDataprepGraphEditor::OnNodeTitleCommitted)
149 Вызывает BuildCommandList()
151 Объявляет — SGraphEditor::FArguments Arguments;
152 Записывает в Arguments._AdditionalCommands значение GraphEditorCommands
153 Записывает в Arguments._TitleBar значение InArgs._TitleBar
154 Записывает в Arguments._GraphToEdit значение InArgs._GraphToEdit
155 Записывает в Arguments._GraphEvents значение Events
157 Вызывает SGraphEditor::Construct( Arguments )
159 Вызывает DataprepAssetPtr->GetOnActionChanged().AddSP(this, &SDataprepGraphEditor::OnDataprepAssetActionChanged)
161 Вызывает SetCanTick(true)
163 Записывает в bIsComplete значение false
165 Записывает в LastLocalSize значение FVector2D::ZeroVector
166 Записывает в LastZoomAmount значение BIG_NUMBER
168 Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
169 Записывает в bCachedControlKeyDown значение ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown()
171 Вызывает SetNodeFactory( MakeShared<FDataprepGraphNodeFactory>( InArgs._DataprepEditor ) )
```

<a id="sym-189558"></a>

## SDataprepGraphEditor::NotifyGraphChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 174 · function

```
void SDataprepGraphEditor::NotifyGraphChanged()
```

AST · строки 174–185

```
177 Вызывает TrackGraphNodePtr.Reset()
178 Записывает в bIsComplete значение false
181 Записывает в LastLocalSize значение FVector2D::ZeroVector
182 Записывает в LastZoomAmount значение BIG_NUMBER
184 Вызывает SGraphEditor::NotifyGraphChanged()
```

<a id="sym-189559"></a>

## SDataprepGraphEditor::OnDataprepAssetActionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 187 · function

```
void SDataprepGraphEditor::OnDataprepAssetActionChanged(UObject * InObject,FDataprepAssetChangeType ChangeType)
```

AST · строки 187–232

```
189 Выбор ветви — switch(ChangeType)
191   Ветка FDataprepAssetChangeType::ActionAdded
192   Ветка FDataprepAssetChangeType::ActionRemoved
194     Объявляет — TArray<UEdGraphNode*> ToDelete;
195     Объявляет — TArray<TObjectPtr<UEdGraphNode>>& Nodes = GetCurrentGraph()->Nodes;
196     Перебор — for(UEdGraphNode* NodeObject : Nodes)
198       Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(NodeObject))
200         Вызывает ToDelete.Add(NodeObject)
204     Перебор — for(UEdGraphNode* NodeObject : ToDelete)
206       Вызывает Nodes.Remove(NodeObject)
209     Вызывает NotifyGraphChanged()
211     Выходит из ближайшего цикла или switch — break;
214   Ветка FDataprepAssetChangeType::ActionMoved
216     Если (SDataprepGraphTrackNode* TrackGraphNode = TrackGraphNodePtr.Pin().Get())
218       Вызывает TrackGraphNode->OnActionsOrderChanged()
220     Выходит из ближайшего цикла или switch — break;
223   Ветка FDataprepAssetChangeType::ActionAppearanceModified
225     Если (SDataprepGraphTrackNode* TrackGraphNode = TrackGraphNodePtr.Pin().Get())
227       Вызывает NotifyGraphChanged()
229     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-189560"></a>

## SDataprepGraphEditor::CacheDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 234 · function

```
void SDataprepGraphEditor::CacheDesiredSize(float InLayoutScaleMultiplier)
```

AST · строки 234–261

```
236 Вызывает SGraphEditor::CacheDesiredSize(InLayoutScaleMultiplier)
238 Если (!bIsComplete && !NeedsPrepass())
240   Если (!TrackGraphNodePtr.IsValid())
243     Если (UDataprepAsset* DataprepAsset = DataprepAssetPtr.Get())
245       Перебор — for(UEdGraphNode* EdGraphNode : GetCurrentGraph()->Nodes)
247         Если (UDataprepGraphRecipeNode* TrackNode = Cast<UDataprepGraphRecipeNode>(EdGraphNode))
249           Записывает в TrackGraphNodePtr значение StaticCastSharedPtr<SDataprepGraphTrackNode>(TrackNode->GetWidget())
250           Выходит из ближайшего цикла или switch — break;
256   Если (TrackGraphNodePtr.IsValid())
258     Записывает в bIsComplete значение TrackGraphNodePtr.Pin()->RefreshLayout()
```

<a id="sym-189561"></a>

## SDataprepGraphEditor::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 263 · function

```
void SDataprepGraphEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 263–288

```
267 Если (bIsComplete)
269   Если (SDataprepGraphTrackNode* TrackGraphNode = TrackGraphNodePtr.Pin().Get())
271     Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
272     Объявляет — bool bControlKeyDown = ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown();
273     Если (bControlKeyDown != bCachedControlKeyDown)
275       Записывает в bCachedControlKeyDown значение bControlKeyDown
276       Вызывает TrackGraphNode->OnControlKeyChanged(bCachedControlKeyDown)
280   Объявляет — FVector2f Location;
281   Объявляет — float ZoomAmount = 1.f;
282   Вызывает GetViewLocation( Location, ZoomAmount )
284   Вызывает UpdateLayout( AllottedGeometry.GetLocalSize(), FDeprecateSlateVector2D(Location), ZoomAmount )
287 Вызывает SGraphEditor::Tick( AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-189562"></a>

## SDataprepGraphEditor::UpdateLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 290 · function

```
void SDataprepGraphEditor::UpdateLayout(const UE::Slate::FDeprecateVector2DParameter & LocalSize,const UE::Slate::FDeprecateVector2DParameter & Location,float ZoomAmount)
```

AST · строки 290–336

```
292 Если (SDataprepGraphTrackNode* TrackGraphNode = TrackGraphNodePtr.Pin().Get())
294   Записывает в WorkingArea значение TrackGraphNode->Update()
296   Если ( !LocalSize.Equals(LastLocalSize) )
298     Записывает в LastLocalSize значение LocalSize
301     Записывает в LastLocation значение -Location
304   Если ( !Location.Equals(LastLocation) )
306     Объявляет — FVector2f ComputedLocation(Location);
308     Объявляет — FVector2f PanelSize = LocalSize / ZoomAmount;
309     Объявляет — FVector2f WorkingSize = WorkingArea.GetSize();
311     Если (Location.X != LastLocation.X)
313       Объявляет — const float Delta = WorkingSize.X - PanelSize.X;
314       Объявляет — const float MaxRight = Delta > 0.f ? WorkingArea.Left + Delta : WorkingArea.Left;
315       Записывает в ComputedLocation.X значение ComputedLocation.X < WorkingArea.Left ? WorkingArea.Left : (ComputedLocation.X >= MaxRight ? MaxRight : ComputedLocation.X)
318     Если (Location.Y != LastLocation.Y)
320       Объявляет — const float Delta = WorkingSize.Y - PanelSize.Y;
321       Объявляет — const float MaxBottom = Delta > 0.f ? WorkingArea.Top + Delta : WorkingArea.Top;
322       Записывает в ComputedLocation.Y значение ComputedLocation.Y < WorkingArea.Top ? WorkingArea.Top : (ComputedLocation.Y >= MaxBottom ? MaxBottom : ComputedLocation.Y)
325     Записывает в LastLocation значение Location
327     Если (ComputedLocation != Location)
329       Вызывает SetViewLocation( ComputedLocation, ZoomAmount )
330       Записывает в LastLocation значение ComputedLocation
334   Записывает в LastZoomAmount значение ZoomAmount
```

<a id="sym-189563"></a>

## SDataprepGraphEditor::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 338 · function

```
void SDataprepGraphEditor::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 338–348

```
340 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
341 Если (TrackGraphNodePtr.IsValid() && DragNodeOp.IsValid())
344   Вызывает DragNodeOp->SetTrackNode(TrackGraphNodePtr.Pin())
347 Вызывает SGraphEditor::OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-189564"></a>

## SDataprepGraphEditor::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 350 · function

```
FReply SDataprepGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 350–359

```
352 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
353 Если (TrackGraphNodePtr.IsValid() && DragNodeOp.IsValid())
355   Вызывает TrackGraphNodePtr.Pin()->OnDragOver(MyGeometry, DragDropEvent)
358 Возвращает SGraphEditor::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-189565"></a>

## SDataprepGraphEditor::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 361 · function

```
void SDataprepGraphEditor::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 361–371

```
363 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
364 Если (TrackGraphNodePtr.IsValid() && DragNodeOp.IsValid())
367   Вызывает DragNodeOp->SetTrackNode(TSharedPtr<SDataprepGraphTrackNode>())
370 Вызывает SGraphEditor::OnDragLeave(DragDropEvent)
```

<a id="sym-189566"></a>

## SDataprepGraphEditor::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 373 · function

```
FReply SDataprepGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 373–382

```
375 Объявляет — TSharedPtr<FDataprepDragDropOp> DragNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
376 Если (TrackGraphNodePtr.IsValid() && DragNodeOp.IsValid())
378   Возвращает FReply::Handled().EndDragDrop()
381 Возвращает SGraphEditor::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-189567"></a>

## SDataprepGraphEditor::BuildCommandList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 384 · function

```
void SDataprepGraphEditor::BuildCommandList()
```

AST · строки 384–425

```
386 Если (!GraphEditorCommands.IsValid())
388   Записывает в GraphEditorCommands значение MakeShareable(new FUICommandList)
390   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::OnRenameNode), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanRenameNode) )
395   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().SelectAll, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::SelectAllNodes), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanSelectAllNodes) )
400   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::DeleteSelectedNodes), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanDeleteNodes) )
405   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::CopySelectedNodes), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanCopyNodes) )
410   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::CutSelectedNodes), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanCutNodes) )
415   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::PasteNodes), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanPasteNodes) )
420   Вызывает GraphEditorCommands->MapAction(FGenericCommands::Get().Duplicate, FExecuteAction::CreateSP(this, &SDataprepGraphEditor::DuplicateNodes), FCanExecuteAction::CreateSP(this, &SDataprepGraphEditor::CanDuplicateNodes) )
```

<a id="sym-189568"></a>

## SDataprepGraphEditor::OnRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 427 · function

```
void SDataprepGraphEditor::OnRenameNode()
```

AST · строки 427–440

```
429 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
431 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(SelectedNodes); NodeIt; ++NodeIt)
433   Объявляет — UEdGraphNode* SelectedNode = Cast<UEdGraphNode>(*NodeIt);
434   Если (SelectedNode != NULL && SelectedNode->bCanRenameNode && TrackGraphNodePtr.IsValid())
436     Вызывает TrackGraphNodePtr.Pin()->RequestRename(SelectedNode)
437     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-189569"></a>

## SDataprepGraphEditor::CanRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 442 · function

```
bool SDataprepGraphEditor::CanRenameNode() const
```

AST · строки 442–454

```
444 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
445 Если ( SelectedNodes.Num() == 1)
447   Если ( UDataprepGraphActionNode* SelectedNode = Cast<UDataprepGraphActionNode>(*SelectedNodes.CreateConstIterator()) )
449     Возвращает SelectedNode->bCanRenameNode
453 Возвращает false
```

<a id="sym-189570"></a>

## SDataprepGraphEditor::DeleteSelectedNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 456 · function

```
void SDataprepGraphEditor::DeleteSelectedNodes()
```

AST · строки 456–548

```
458 Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
460 Объявляет — TArray<int32> ActionsToDelete;
461 Объявляет — TSet<UDataprepActionAsset*> ActionAssets;
462 Перебор — for(UObject* NodeObject : SelectedNodes)
464   Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(NodeObject))
466     Если (ActionNode->CanUserDeleteNode() && ActionNode->GetDataprepActionAsset())
468       Вызывает ActionsToDelete.Add(DataprepAssetPtr->GetActionIndex(ActionNode->GetDataprepActionAsset()))
469       Вызывает ActionAssets.Add(ActionNode->GetDataprepActionAsset())
474 Объявляет — UEdGraph* EdGraph = GetCurrentGraph();
476 Объявляет — TMap<UDataprepActionAsset*, TArray<int32>> StepsToDelete;
477 Перебор — for(UObject* NodeObject : SelectedNodes)
479   Если (UDataprepGraphActionStepNode* ActionStepNode = Cast<UDataprepGraphActionStepNode>(NodeObject))
481     Объявляет — UDataprepActionAsset* ActionAsset = ActionStepNode->GetDataprepActionAsset();
482     Если (ActionStepNode->CanUserDeleteNode() && ActionAsset && !ActionAssets.Contains(ActionAsset))
484       Объявляет — TArray<int32>& ToDelete = StepsToDelete.FindOrAdd(ActionAsset);
485       Вызывает ToDelete.Add(ActionStepNode->GetStepIndex())
488       Если (ActionAsset->GetStepsCount() == ToDelete.Num())
490         Вызывает StepsToDelete.Remove(ActionAsset)
491         Объявляет — int32 Index = DataprepAssetPtr->GetActionIndex(ActionAsset);
492         Вызывает ensure(Index != INDEX_NONE)
493         Вызывает ActionsToDelete.Add(Index)
495         Объявляет — TArray<TObjectPtr<class UEdGraphNode>>& Nodes = EdGraph->Nodes;
496         Цикл — for(Index = 0; Index < Nodes.Num(); ++Index)
498           Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(Nodes[Index]))
500             Если (ActionNode->GetDataprepActionAsset() == ActionAsset)
502               Вызывает SelectedNodes.Add(Nodes[Index])
503               Выходит из ближайшего цикла или switch — break;
512 Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Delete->GetDescription());
513 Объявляет — bool bTransactionSuccessful = true;
515 Если (ActionsToDelete.Num() > 0)
517   Обновляет bTransactionSuccessful операцией &= с DataprepAssetPtr->RemoveActions(ActionsToDelete)
520 Если (StepsToDelete.Num() > 0)
522   Перебор — for(TPair<UDataprepActionAsset*, TArray<int32>>& Entry : StepsToDelete)
524     Если (UDataprepActionAsset* ActionAsset = Entry.Key)
526       Обновляет bTransactionSuccessful операцией &= с ActionAsset->RemoveSteps(Entry.Value)
531 Объявляет — TArray<TObjectPtr<UEdGraphNode>>& Nodes = EdGraph->Nodes;
532 Перебор — for(UObject* NodeObject : SelectedNodes)
534   Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(NodeObject))
536     Вызывает Nodes.Remove(ActionNode)
540 Если (!bTransactionSuccessful)
542   Вызывает Transaction.Cancel()
544 Иначе
546   Вызывает ClearSelectionSet()
```

<a id="sym-189571"></a>

## SDataprepGraphEditor::CanDeleteNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 550 · function

```
bool SDataprepGraphEditor::CanDeleteNodes() const
```

AST · строки 550–565

```
552 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
554 Перебор — for (UObject* NodeObject : SelectedNodes)
557   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(NodeObject);
558   Если (Node && Node->CanUserDeleteNode())
560     Возвращает true
564 Возвращает false
```

<a id="sym-189572"></a>

## SDataprepGraphEditor::CopySelectedNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 567 · function

```
void SDataprepGraphEditor::CopySelectedNodes()
```

AST · строки 567–603

```
570 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
571 Объявляет — TSet<UObject*> ActionsToCopy;
573 Перебор — for (UObject* NodeObject : SelectedNodes)
575   Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(NodeObject))
577     Объявляет — UDataprepActionAsset* ActionAsset = ActionNode->GetDataprepActionAsset();
579     Вызывает ActionAsset->Rename(nullptr, ActionNode, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
581     Вызывает ActionNode->PrepareForCopying()
582     Вызывает ActionsToCopy.Add(ActionNode)
586 Если (ActionsToCopy.Num() > 0)
588   Объявляет — FString ExportedText;
590   Вызывает FEdGraphUtilities::ExportNodesToText(ActionsToCopy, /*out*/ ExportedText)
591   Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
594   Перебор — for (UObject* NodeObject : ActionsToCopy)
596     Если (UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(NodeObject))
598       Объявляет — UDataprepActionAsset* ActionAsset = ActionNode->GetDataprepActionAsset();
599       Вызывает ActionAsset->Rename(nullptr, DataprepAssetPtr.Get(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
```

<a id="sym-189573"></a>

## SDataprepGraphEditor::CanCopyNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 605 · function

```
bool SDataprepGraphEditor::CanCopyNodes() const
```

AST · строки 605–618

```
608 Объявляет — const FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
609 Перебор — for (UObject* NodeObject : SelectedNodes)
611   Объявляет — UDataprepGraphActionNode* Node = Cast<UDataprepGraphActionNode>(NodeObject);
612   Если ((Node != NULL) && Node->CanDuplicateNode())
614     Возвращает true
617 Возвращает false
```

<a id="sym-189574"></a>

## SDataprepGraphEditor::CutSelectedNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 620 · function

```
void SDataprepGraphEditor::CutSelectedNodes()
```

AST · строки 620–625

```
622 Вызывает CopySelectedNodes()
624 Вызывает DeleteSelectedDuplicatableNodes()
```

<a id="sym-189575"></a>

## SDataprepGraphEditor::CanCutNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 627 · function

```
bool SDataprepGraphEditor::CanCutNodes() const
```

AST · строки 627–630

```
629 Возвращает CanCopyNodes() && CanDeleteNodes()
```

<a id="sym-189576"></a>

## SDataprepGraphEditor::PasteNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 632 · function

```
void SDataprepGraphEditor::PasteNodes()
```

AST · строки 632–669

```
634 Вызывает ClearSelectionSet()
637 Объявляет — FString TextToImport;
638 Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
641 Объявляет — FName UniqueGraphName = MakeUniqueObjectName( GetTransientPackage(), UWorld::StaticClass(), FName( *(LOCTEXT("DataprepTempGraph", "TempGraph").ToString()) ) );
642 Объявляет — TStrongObjectPtr<UDataprepGraph> DataprepGraph = TStrongObjectPtr<UDataprepGraph>( NewObject< UDataprepGraph >(GetTransientPackage(), UniqueGraphName) );
643 Записывает в DataprepGraph->Schema значение UDataprepGraphSchema::StaticClass()
647 Объявляет — TSet<UEdGraphNode*> PastedNodes;
648 Вызывает FEdGraphUtilities::ImportNodesFromText(DataprepGraph.Get(), TextToImport, /*out*/ PastedNodes)
650 Объявляет — TArray<const UDataprepActionAsset*> Actions;
651 Перебор — for(UEdGraphNode* Node : PastedNodes)
653   Объявляет — UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(Node);
654   Если (ActionNode && ActionNode->CanDuplicateNode() && ActionNode->GetDataprepActionAsset())
656     Вызывает Actions.Add(ActionNode->GetDataprepActionAsset())
660 Если (Actions.Num() > 0)
662   Объявляет — FScopedTransaction Transaction(FGenericCommands::Get().Paste->GetDescription());
664   Если (DataprepAssetPtr->AddActions(Actions) == INDEX_NONE)
666     Вызывает Transaction.Cancel()
```

<a id="sym-189577"></a>

## SDataprepGraphEditor::CanPasteNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 671 · function

```
bool SDataprepGraphEditor::CanPasteNodes() const
```

AST · строки 671–677

```
673 Объявляет — FString ClipboardContent;
674 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
676 Возвращает FEdGraphUtilities::CanImportNodesFromText(GetCurrentGraph(), ClipboardContent)
```

<a id="sym-189578"></a>

## SDataprepGraphEditor::DuplicateNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 679 · function

```
void SDataprepGraphEditor::DuplicateNodes()
```

AST · строки 679–684

```
682 Вызывает CopySelectedNodes()
683 Вызывает PasteNodes()
```

<a id="sym-189579"></a>

## SDataprepGraphEditor::CanDuplicateNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 686 · function

```
bool SDataprepGraphEditor::CanDuplicateNodes() const
```

Возвращает результат CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает CanCopyNodes()
```

<a id="sym-189580"></a>

## SDataprepGraphEditor::DeleteSelectedDuplicatableNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 691 · function

```
void SDataprepGraphEditor::DeleteSelectedDuplicatableNodes()
```

AST · строки 691–727

```
694 Объявляет — const FGraphPanelSelectionSet OldSelectedNodes = GetSelectedNodes();
697 Объявляет — FGraphPanelSelectionSet CurrentSelection;
698 Вызывает ClearSelectionSet()
700 Объявляет — FGraphPanelSelectionSet RemainingNodes;
701 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(OldSelectedNodes); SelectedIter; ++SelectedIter)
703   Объявляет — UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter);
704   Если ((Node != NULL) && Node->CanDuplicateNode())
706     Вызывает SetNodeSelection(Node, true)
708   Иначе
710     Вызывает RemainingNodes.Add(Node)
715 Вызывает DeleteSelectedNodes()
718 Вызывает ClearSelectionSet()
720 Цикл — for (FGraphPanelSelectionSet::TConstIterator SelectedIter(RemainingNodes); SelectedIter; ++SelectedIter)
722   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*SelectedIter))
724     Вызывает SetNodeSelection(Node, true)
```

<a id="sym-189581"></a>

## SDataprepGraphEditor::OnNodeVerifyTitleCommit

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 729 · function

```
bool SDataprepGraphEditor::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

AST · строки 729–751

```
731 Объявляет — bool bValid(false);
733 Если (NodeBeingChanged && NodeBeingChanged->bCanRenameNode)
736   Вызывает NodeBeingChanged->ErrorMsg.Empty()
737   Записывает в NodeBeingChanged->bHasCompilerMessage значение false
739   Объявляет — TSharedPtr<INameValidatorInterface> NameEntryValidator = NodeBeingChanged->MakeNameValidator();
741   Вызывает check( NameEntryValidator.IsValid() )
743   Объявляет — EValidatorResult VResult = NameEntryValidator->IsValid(NewText.ToString(), true);
744   Если (VResult == EValidatorResult::Ok)
746     Записывает в bValid значение true
750 Возвращает bValid
```

<a id="sym-189582"></a>

## SDataprepGraphEditor::OnNodeTitleCommitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 753 · function

```
void SDataprepGraphEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

AST · строки 753–761

```
755 Если (NodeBeingChanged)
757   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("RenameNode", "RenameNode", "Rename Node"));
758   Вызывает NodeBeingChanged->Modify()
759   Вызывает NodeBeingChanged->OnRenameNode(NewText.ToString())
```

<a id="sym-189583"></a>

## SDataprepGraphEditor::GetSelectedActorsAndAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 763 · function

```
TSet<UObject * > SDataprepGraphEditor::GetSelectedActorsAndAssets()
```

AST · строки 763–786

```
765 Объявляет — TSet< UObject* > ActorAndAssetsSelection;
767 Если ( TSharedPtr<FDataprepEditor> DataprepEditorPtr = DataprepEditor.Pin() )
769   Объявляет — const TSet< TWeakObjectPtr<UObject> >& WorldSelection = DataprepEditorPtr->GetWorldItemsSelection();
771   Перебор — for ( const TWeakObjectPtr<UObject>& WeakObject : WorldSelection )
773     Если ( UObject* Object = WeakObject.Get() )
775       Вызывает ActorAndAssetsSelection.Add( Object )
779   Если ( TSharedPtr<AssetPreviewWidget::SAssetsPreviewWidget> AssetsPreviewPtr = DataprepEditorPtr->GetAssetPreviewView().Pin() )
781     Вызывает ActorAndAssetsSelection.Append( AssetsPreviewPtr->GetSelectedAssets() )
785 Возвращает MoveTemp( ActorAndAssetsSelection )
```

<a id="sym-189584"></a>

## SDataprepGraphEditor::OnCollectCustomActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 788 · function

```
void SDataprepGraphEditor::OnCollectCustomActions(TArray<TSharedPtr<FDataprepSchemaAction>> & OutActions)
```

AST · строки 788–811

```
790 Объявляет — TSet< UObject* > AssetAndActorSelection = GetSelectedActorsAndAssets();
792 Если ( AssetAndActorSelection.Num() == 0 )
794   Завершает вызов без значения
797 Объявляет — FDataprepSchemaAction::FOnExecuteAction OnExcuteMenuAction;
798 Вызывает OnExcuteMenuAction.BindLambda( [this, AssetAndActorSelection] (const FDataprepSchemaActionContext& InContext) { if( UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get() ) { CreateFilterFromSelection( Action, AssetAndActorSelection ); } })
806 Объявляет — TSharedPtr<FDataprepSchemaAction> Action = MakeShared< FDataprepSchemaAction >( FText::FromString( TEXT("") ) , FText::FromString( TEXT("Create filter from selection") ), FText::FromString( TEXT("Create filter from selection") ) , MAX_int32, FText::FromString( TEXT("") ), OnExcuteMenuAction);
810 Вызывает OutActions.Add( Action )
```

<a id="sym-189585"></a>

## SDataprepGraphEditor::OnCollectCustomActions::__anonba515b240102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 799 · function

```
SDataprepGraphEditor::OnCollectCustomActions::__anonba515b240102(const FDataprepSchemaActionContext& InContext)
```

Лямбда AST · строки 799–804

```
798 Захват лямбды — [this, AssetAndActorSelection]
800 Если ( UDataprepActionAsset* Action = InContext.DataprepActionPtr.Get() )
802   Вызывает CreateFilterFromSelection( Action, AssetAndActorSelection )
```

<a id="sym-189586"></a>

## SDataprepGraphEditor::CreateFilterFromSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 813 · function

```
void SDataprepGraphEditor::CreateFilterFromSelection(UDataprepActionAsset * InTargetAction,const TSet<UObject * > & InAssetAndActorSelection)
```

AST · строки 813–835

```
815 Вызывает check( InTargetAction )
817 Если ( InAssetAndActorSelection.Num() == 0 )
819   Завершает вызов без значения
822 Объявляет — TSharedPtr<FDataprepEditor> DataprepEditorPtr = DataprepEditor.Pin();
823 Вызывает check( DataprepEditorPtr )
825 Объявляет — UDataprepObjectSelectionFilter* Filter = NewObject< UDataprepObjectSelectionFilter >( GetTransientPackage(), UDataprepObjectSelectionFilter::StaticClass(), NAME_None, RF_Transactional );
826 Вызывает Filter->SetSelection( DataprepEditorPtr->GetTransientContentFolder(), InAssetAndActorSelection.Array() )
828 Объявляет — int32 NewFilterIndex = InTargetAction->AddStep( Filter );
829 Вызывает ensure( NewFilterIndex != INDEX_NONE )
831 Если (SDataprepGraphTrackNode* TrackGraphNode = TrackGraphNodePtr.Pin().Get())
833   Вызывает TrackGraphNode->UpdateGraphNode()
```

<a id="sym-189587"></a>

## SDataprepGraphEditor::OnCreateActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 837 · function

```
FActionMenuContent SDataprepGraphEditor::OnCreateActionMenu(UEdGraph * InGraph,const FVector2D & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 837–840

```
839 Возвращает OnCreateActionMenu(InGraph, UE::Slate::CastToVector2f(InNodePosition), InDraggedPins, bAutoExpand, InOnMenuClosed)
```

<a id="sym-189588"></a>

## SDataprepGraphEditor::OnCreateActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 842 · function

```
FActionMenuContent SDataprepGraphEditor::OnCreateActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

AST · строки 842–857

```
845 Объявляет — TUniquePtr<IDataprepMenuActionCollector> ActionCollector = MakeUnique<FDataprepAllMenuActionCollector>();
847 Объявляет — TSharedRef<SDataprepActionMenu> ActionMenu = SNew (SDataprepActionMenu, MoveTemp(ActionCollector)) .TransactionText(LOCTEXT("AddingANewActionNode","Add a Action Node")) .GraphObj(InGraph) .NewNodePosition(FDeprecateSlateVector2D(InNodePosition)) .DraggedFromPins(InDraggedPins) .OnClosedCallback(InOnMenuClosed) .OnCollectCustomActions(SDataprepActionMenu::FOnCollectCustomActions::CreateSP(this, &SDataprepGraphEditor::OnCollectCustomActions));
856 Возвращает FActionMenuContent( ActionMenu, ActionMenu->GetFilterTextBox() )
```

<a id="sym-189589"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 859 · function

```
FActionMenuContent SDataprepGraphEditor::OnCreateNodeOrPinMenu(UEdGraph * CurrentGraph,const UEdGraphNode * InGraphNode,const UEdGraphPin * InGraphPin,FMenuBuilder * MenuBuilder,bool bIsDebugging)
```

AST · строки 859–1300

```
861 Если (CurrentGraph != GetCurrentGraph())
863   Возвращает FActionMenuContent()
867 Объявляет — UClass* GraphNodeClass = InGraphNode->GetClass();
868 Объявляет — const bool bIsActionNode = GraphNodeClass == UDataprepGraphActionNode::StaticClass();
869 Объявляет — const bool bIsActionGroupNode = GraphNodeClass == UDataprepGraphActionGroupNode::StaticClass();
870 Объявляет — const UDataprepGraphActionStepNode* FirstStepNode = Cast<UDataprepGraphActionStepNode>( InGraphNode );
872 Если (bIsActionGroupNode)
874   Объявляет — TArray<const UDataprepGraphActionGroupNode*> ActionGroupNodes;
876   Вызывает ActionGroupNodes.Add(Cast<UDataprepGraphActionGroupNode>(InGraphNode))
879   Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
881   Перебор — for (UObject* Node : SelectedNodes)
883     Если ( Node )
885       Если (UDataprepGraphActionGroupNode* ActionGroupNode = Cast<UDataprepGraphActionGroupNode>(Node))
887         Вызывает ActionGroupNodes.Add(ActionGroupNode)
889       Иначе
892         Вызывает ActionGroupNodes.Empty()
893         Выходит из ближайшего цикла или switch — break;
898   Если (ActionGroupNodes.Num() > 0)
900     Объявляет — FUIAction BreakGroupAction;
901     Вызывает BreakGroupAction.ExecuteAction.BindLambda([this, ActionGroupNodes]() { const FScopedTransaction Transaction(NSLOCTEXT("BreakActions", "BreakActions", "Ungroup Actions")); DataprepAssetPtr->Modify(); for (int32 GroupNodeIndex = 0; GroupNodeIndex < ActionGroupNodes.Num(); ++GroupNodeIndex) { const UDataprepGraphActionGroupNode* ActionGroupNode = ActionGroupNodes[GroupNodeIndex]; for (int32 Index = 0; Index < ActionGroupNode->GetActionsCount(); ++Index) { UDataprepActionAsset* Action = ActionGroupNode->GetAction(Index); Action->Modify(); Action->GetAppearance()->Modify(); Action->GetAppearance()->GroupId = INDEX_NONE; } } NotifyGraphChanged(); })
922     Объявляет — const bool bShouldDisable = ActionGroupNodes[0]->IsGroupEnabled();
923     Объявляет — const FText EnableOrDisableText = bShouldDisable ? FText::FromString("Disable") : FText::FromString("Enable");
924     Объявляет — FUIAction EnableOrDisableGroupAction;
925     Вызывает EnableOrDisableGroupAction.ExecuteAction.BindLambda([this, ActionGroupNodes, bShouldDisable, EnableOrDisableText]() { const FScopedTransaction Transaction(FText::Format(NSLOCTEXT("EnableOrDisableGroup", "EnableOrDisableGroup", "{0} Action Group"), EnableOrDisableText)); DataprepAssetPtr->Modify(); for (int32 GroupNodeIndex = 0; GroupNodeIndex < ActionGroupNodes.Num(); ++GroupNodeIndex) { const UDataprepGraphActionGroupNode* ActionGroupNode = ActionGroupNodes[GroupNodeIndex]; if (ActionGroupNode->GetActionsCount() > 0) { for (int32 Index = 0; Index < ActionGroupNode->GetActionsCount(); ++Index) { UDataprepActionAsset* Action = ActionGroupNode->GetAction(Index); Action->Modify(); Action->GetAppearance()->Modify(); Action->GetAppearance()->bGroupIsEnabled = !bShouldDisable; } } } NotifyGraphChanged(); })
950     Вызывает MenuBuilder->BeginSection( FName( TEXT("CommonSection") ), LOCTEXT("CommonSection", "Common") )
952     Вызывает MenuBuilder->AddMenuEntry(LOCTEXT( "BreakGroup", "Ungroup Actions" ), LOCTEXT( "BreakGroupTooltip", "Break group to single actions" ), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Pipeline.UngroupActions"), BreakGroupAction)
957     Объявляет — const FName EnableDisableIcon = bShouldDisable ? FName("DataprepEditor.Pipeline.DisableActionGroup") : FName("DataprepEditor.Pipeline.EnableActionGroup");
959     Вызывает MenuBuilder->AddMenuEntry( FText::Format( LOCTEXT( "EnableOrDisableEnableGroupLabel", "{0} Action Group" ), EnableOrDisableText ), FText::Format( LOCTEXT( "EnableOrDisableEnableGroupTooltip", "{0} Action Group" ), EnableOrDisableText ), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), EnableDisableIcon), EnableOrDisableGroupAction)
964     Вызывает MenuBuilder->EndSection()
966     Возвращает FActionMenuContent(MenuBuilder->MakeWidget())
968   Иначе
970     Возвращает FActionMenuContent(SNullWidget::NullWidget, SNullWidget::NullWidget)
973 Иначе
973   Если ( bIsActionNode || FirstStepNode )
975     Объявляет — FGraphPanelSelectionSet SelectedNodes = GetSelectedNodes();
977     Объявляет — TArray<UDataprepActionAsset*> Actions;
978     Объявляет — TArray<UDataprepGraphActionNode*> ActionNodes;
980     Объявляет — TArray<UDataprepActionStep*> ActionSteps;
982     Объявляет — auto OnSaveActions = [&Actions, &ActionNodes](UDataprepActionAsset* Action, UDataprepGraphActionNode* ActionNode) -> bool { const bool bIsFromActionNode = ActionNode != nullptr; if (bIsFromActionNode) { Actions.Add(Action); ActionNodes.Add(ActionNode); } return false; };
994     Объявляет — auto OnSaveActionSteps = [&ActionSteps](UDataprepParameterizableObject* StepObject, UDataprepActionStep* ActionStep) -> bool { ActionSteps.Add(ActionStep); return false; };
1000     Вызывает DataprepGraphEditorUtils::ForEachActionAndStep(SelectedNodes, OnSaveActions, OnSaveActionSteps)
1002     Вызывает MenuBuilder->BeginSection( FName( TEXT("CommonSection") ), LOCTEXT("CommonSection", "Common") )
1004     Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Copy)
1005     Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Cut)
1006     Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Duplicate)
1007     Вызывает MenuBuilder->AddMenuEntry(FGenericCommands::Get().Delete)
1010     Если (Actions.Num() > 0 || ActionSteps.Num() > 0)
1012       Объявляет — bool bShouldDisable = true;
1016       Если (bIsActionNode)
1018         Объявляет — const UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>(InGraphNode);
1019         Объявляет — const UDataprepActionAsset* ActionAsset = ActionNode->GetDataprepActionAsset();
1020         Записывает в bShouldDisable значение ActionAsset->bIsEnabled
1022       Иначе
1024         Объявляет — const UDataprepActionAsset* Action = FirstStepNode->GetDataprepActionAsset();
1025         Объявляет — const int32 StepIndex = FirstStepNode->GetStepIndex();
1026         Если ( Action )
1028           Вызывает ensure( StepIndex >= 0 && StepIndex < Action->GetStepsCount() )
1029           Объявляет — UDataprepActionStep* ActionStep = Action->GetStep(StepIndex).Get();
1030           Записывает в bShouldDisable значение ActionStep->bIsEnabled
1034       Объявляет — FUIAction EnableOrDisableItemsAction;
1035       Вызывает EnableOrDisableItemsAction.ExecuteAction.BindLambda([bShouldDisable, Actions, ActionSteps, InGraphNode]() { FScopedTransaction Transaction( LOCTEXT("ActionEnableDisableTransaction", "Enabled/disabled actions") ); for (UDataprepActionAsset* ActionAsset : Actions) { ActionAsset->Modify(); ActionAsset->bIsEnabled = !bShouldDisable; } for (UDataprepActionStep* ActionStep : ActionSteps) { ActionStep->Modify(); ActionStep->bIsEnabled = !bShouldDisable; } })
1051       Объявляет — FText Label = bShouldDisable ? FText::FromString("Disable") : FText::FromString("Enable");
1052       Объявляет — const FName IconStyle = bShouldDisable ? FName("DataprepEditor.Pipeline.DisableActions") : FName("DataprepEditor.Pipeline.EnableActions");
1053       Вызывает MenuBuilder->AddMenuEntry(FText::Format( LOCTEXT( "EnableOrDisableItemsAction", "{0}" ), Label ), FText::Format( LOCTEXT( "EnableOrDisableItemsActionTooltip", "{0} steps/actions" ), Label ), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), IconStyle), EnableOrDisableItemsAction)
1060     Если (bIsActionNode && Actions.Num() > 1)
1062       Вызывает ActionNodes.Sort([](const UDataprepGraphActionNode& L, const UDataprepGraphActionNode& R) { return L.GetExecutionOrder() < R.GetExecutionOrder(); })
1064       Объявляет — int32 PrevExecutionOrder = 0;
1065       Объявляет — bool bActionsAreAdjacent = true;
1066       Цикл — for (int32 ActionIndex = 0; ActionIndex < ActionNodes.Num(); ++ActionIndex)
1068         Объявляет — const int32 CurrExecutionOrder = ActionNodes[ActionIndex]->GetExecutionOrder();
1069         Если (ActionIndex > 0 && (CurrExecutionOrder - PrevExecutionOrder) != 1)
1071           Записывает в bActionsAreAdjacent значение false
1072           Выходит из ближайшего цикла или switch — break;
1075         Записывает в PrevExecutionOrder значение CurrExecutionOrder
1078       Если (bActionsAreAdjacent)
1080         Объявляет — TArray<UDataprepActionAsset*> ActionsToCollapse;
1082         Цикл — for (int32 ActionIndex = 0; ActionIndex < ActionNodes.Num(); ++ActionIndex)
1084           Вызывает ActionsToCollapse.Add(ActionNodes[ActionIndex]->GetDataprepActionAsset())
1087         Объявляет — FUIAction CollapseActions;
1088         Вызывает CollapseActions.ExecuteAction.BindLambda([this, ActionsToCollapse]() { // Generate id for the new group: first get the ids of all current groups TArray<int32> GroupIds; int32 NewGroupId = 0; for(int32 ActionIndex = 0; ActionIndex < DataprepAssetPtr->GetActionCount(); ++ActionIndex) { if(UDataprepActionAsset* ActionAsset = DataprepAssetPtr->GetAction(ActionIndex)) { if (ActionAsset->GetAppearance()->GroupId != INDEX_NONE) { NewGroupId = FMath::Max(NewGroupId, ActionAsset->GetAppearance()->GroupId); } } } NewGroupId++; // Apply groups to action assets { const FScopedTransaction Transaction(NSLOCTEXT("CollapseActions", "CollapseActions", "Group Actions")); DataprepAssetPtr->Modify(); for (UDataprepActionAsset* Action : ActionsToCollapse) { Action->Modify(); Action->GetAppearance()->Modify(); Action->GetAppearance()->GroupId = NewGroupId; Action->GetAppearance()->bGroupIsEnabled = true; } } NotifyGraphChanged(); })
1127         Объявляет — FText Label = FText::FromString("Group Actions");
1128         Вызывает MenuBuilder->AddMenuEntry(FText::Format( LOCTEXT( "CollapseActionsAction", "{0}" ), Label ), FText::Format( LOCTEXT( "CollapseActionsActionTooltip", "{0} steps/actions" ), Label ), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Pipeline.GroupActions"), CollapseActions)
1135     Вызывает MenuBuilder->EndSection()
1138     Если ( bIsActionNode && Actions.Num() == 1 )
1140       Объявляет — TSet< UObject* > AssetAndActorSelection = GetSelectedActorsAndAssets();
1142       Если ( AssetAndActorSelection.Num() > 0 )
1144         Вызывает MenuBuilder->BeginSection( FName( TEXT("FilterSection") ), LOCTEXT("FilterSection", "Filter") )
1146         Объявляет — FUIAction CreateFilterAction;
1147         Вызывает CreateFilterAction.ExecuteAction.BindLambda( [this, Actions, AssetAndActorSelection]() { if ( UDataprepActionAsset* Action = Actions[0] ) { CreateFilterFromSelection( Action, AssetAndActorSelection ); } })
1155         Вызывает MenuBuilder->AddMenuEntry(LOCTEXT("CreateFilter", "Create Filter From Selection"), LOCTEXT("CreateFilterTooltip", "Create filter from selected assets and actors"), FSlateIcon(), CreateFilterAction)
1163     Если ( FirstStepNode )
1167       Объявляет — bool bIsSelectionOnlyFilters = true;
1168       Объявляет — bool bAreFilterFromSameAction = true;
1170       Объявляет — TArray<UDataprepParameterizableObject*> Filters;
1171       Вызывает Filters.Reserve( SelectedNodes.Num() )
1173       Объявляет — const UDataprepActionAsset* ClickedAction = FirstStepNode->GetDataprepActionAsset();
1176       Объявляет — auto OnEachAction = [&bAreFilterFromSameAction, &bIsSelectionOnlyFilters, ClickedAction] (UDataprepActionAsset* Action, UDataprepGraphActionNode* ActionNode) -> bool { const bool bIsFromActionNode = ActionNode != nullptr; if ( bIsFromActionNode ) { bIsSelectionOnlyFilters = false; return true; } else { bAreFilterFromSameAction &= Action == ClickedAction; } return false; };
1193       Объявляет — auto OnEachStepForFilterOnly = [&bIsSelectionOnlyFilters, &Filters](UDataprepParameterizableObject* StepObject, UDataprepActionStep* ActionStep) -> bool { if ( UDataprepFilter* Filter = Cast<UDataprepFilter>( StepObject ) ) { Filters.Add( Filter ); } else if( UDataprepFilterNoFetcher* FilterNF = Cast<UDataprepFilterNoFetcher>( StepObject ) ) { Filters.Add( FilterNF ); } else { bIsSelectionOnlyFilters = false; } return false; };
1210       Вызывает DataprepGraphEditorUtils::ForEachActionAndStep( SelectedNodes, OnEachAction, OnEachStepForFilterOnly )
1212       Если ( bIsSelectionOnlyFilters )
1214         Вызывает MenuBuilder->BeginSection( FName( TEXT("FilterSection") ), LOCTEXT("FilterSection", "Filter") )
1216         Объявляет — FUIAction InverseFilterAction;
1217         Вызывает InverseFilterAction.ExecuteAction.BindLambda( [Filters]() { FScopedTransaction Transaction( LOCTEXT("InverseFilterTransaction", "Inverse the filter") ); for ( UDataprepParameterizableObject* ParamObj : Filters ) { if( UDataprepFilter* Filter = Cast<UDataprepFilter>( ParamObj ) ) { Filter->SetIsExcludingResult( !Filter->IsExcludingResult() ); } else if( UDataprepFilterNoFetcher* FilterNF = Cast<UDataprepFilterNoFetcher>( ParamObj ) ) { FilterNF->SetIsExcludingResult( !FilterNF->IsExcludingResult() ); } } })
1232         Вызывает MenuBuilder->AddMenuEntry(LOCTEXT("InverseFilter", "Inverse Filter(s) Selection"), LOCTEXT("InverseFilterTooltip", "Inverse the resulting selection from a filter"), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Pipeline.InversePreviewFilter"), InverseFilterAction)
1237         Если ( TSharedPtr<FDataprepEditor> DataprepEditorPtr = DataprepEditor.Pin() )
1240           Объявляет — bool bAreAllFilterPreviewed = true;
1247           Перебор — for ( UDataprepParameterizableObject* Filter : Filters )
1249             Если ( !DataprepEditorPtr->IsPreviewingStep(Filter) )
1251               Записывает в bAreAllFilterPreviewed значение false
1252               Выходит из ближайшего цикла или switch — break;
1255           Если ( Filters.Num() != DataprepEditorPtr->GetCountOfPreviewedSteps() )
1257             Записывает в bAreAllFilterPreviewed значение false
1261           Если ( bAreAllFilterPreviewed )
1263             Объявляет — FUIAction ClearFilterPreview;
1264             Вызывает ClearFilterPreview.ExecuteAction.BindLambda([DataprepEditorPtr]() { DataprepEditorPtr->ClearPreviewedObjects(); })
1269             Вызывает MenuBuilder->AddMenuEntry(LOCTEXT("ClearFilterPreview", "Clear the previewed Filter(s)"), LOCTEXT("ClearFilterPreviewTooltip", "Clear the columns of the scene preview and asset preview tabs of the Filter Preview."), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Pipeline.ClearPreviewFilter"), ClearFilterPreview)
1274           Иначе
1276             Объявляет — FUIAction SetFilterPreview;
1277             Вызывает SetFilterPreview.CanExecuteAction.BindLambda( [bAreFilterFromSameAction]() { return bAreFilterFromSameAction; } )
1278             Вызывает SetFilterPreview.ExecuteAction.BindLambda( [Filters, DataprepEditorPtr]() { TArray<UDataprepParameterizableObject*> ObjectsToObserve( Filters ); DataprepEditorPtr->SetPreviewedObjects( MakeArrayView<UDataprepParameterizableObject*>( ObjectsToObserve.GetData(), ObjectsToObserve.Num() ) ); })
1284             Вызывает MenuBuilder->AddMenuEntry(LOCTEXT("SetFilterPreview", "Preview Filter(s)"), bAreFilterFromSameAction ? LOCTEXT("SetFilterPreviewTooltip", "Change the columns of the scene preview and asset preview tabs to display a preview of what the filters would select from the current scene") : LOCTEXT("SetFilterPreviewFailTooltip", "The filters can only be previewed if they are from the same action."), FSlateIcon(FDataprepEditorStyle::GetStyleSetName(), "DataprepEditor.Pipeline.PreviewFilter"), SetFilterPreview)
1291         Вызывает MenuBuilder->EndSection()
1295     Возвращает FActionMenuContent(MenuBuilder->MakeWidget())
1299 Возвращает OnCreateActionMenu(CurrentGraph, GetPasteLocation2f(), TArray<UEdGraphPin*>(), true, SGraphEditor::FActionMenuClosed())
```

<a id="sym-189590"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 902 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240202()
```

Лямбда AST · строки 902–920

```
901 Захват лямбды — [this, ActionGroupNodes]
903 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("BreakActions", "BreakActions", "Ungroup Actions"));
905 Вызывает DataprepAssetPtr->Modify()
907 Цикл — for (int32 GroupNodeIndex = 0; GroupNodeIndex < ActionGroupNodes.Num(); ++GroupNodeIndex)
909   Объявляет — const UDataprepGraphActionGroupNode* ActionGroupNode = ActionGroupNodes[GroupNodeIndex];
911   Цикл — for (int32 Index = 0; Index < ActionGroupNode->GetActionsCount(); ++Index)
913     Объявляет — UDataprepActionAsset* Action = ActionGroupNode->GetAction(Index);
914     Вызывает Action->Modify()
915     Вызывает Action->GetAppearance()->Modify()
916     Записывает в Action->GetAppearance()->GroupId значение INDEX_NONE
919 Вызывает NotifyGraphChanged()
```

<a id="sym-189591"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 926 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240302()
```

Лямбда AST · строки 926–948

```
925 Захват лямбды — [this, ActionGroupNodes, bShouldDisable, EnableOrDisableText]
927 Объявляет — const FScopedTransaction Transaction(FText::Format(NSLOCTEXT("EnableOrDisableGroup", "EnableOrDisableGroup", "{0} Action Group"), EnableOrDisableText));
929 Вызывает DataprepAssetPtr->Modify()
931 Цикл — for (int32 GroupNodeIndex = 0; GroupNodeIndex < ActionGroupNodes.Num(); ++GroupNodeIndex)
933   Объявляет — const UDataprepGraphActionGroupNode* ActionGroupNode = ActionGroupNodes[GroupNodeIndex];
935   Если (ActionGroupNode->GetActionsCount() > 0)
937     Цикл — for (int32 Index = 0; Index < ActionGroupNode->GetActionsCount(); ++Index)
939       Объявляет — UDataprepActionAsset* Action = ActionGroupNode->GetAction(Index);
940       Вызывает Action->Modify()
941       Вызывает Action->GetAppearance()->Modify()
942       Записывает в Action->GetAppearance()->bGroupIsEnabled значение !bShouldDisable
947 Вызывает NotifyGraphChanged()
```

<a id="sym-189592"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 983 · function

```
bool SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240402(UDataprepActionAsset* Action, UDataprepGraphActionNode* ActionNode)
```

Лямбда AST · строки 983–992

```
982 Захват лямбды — [&Actions, &ActionNodes]
984 Объявляет — const bool bIsFromActionNode = ActionNode != nullptr;
986 Если (bIsFromActionNode)
988   Вызывает Actions.Add(Action)
989   Вызывает ActionNodes.Add(ActionNode)
991 Возвращает false
```

<a id="sym-189593"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 995 · function

```
bool SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240502(UDataprepParameterizableObject* StepObject, UDataprepActionStep* ActionStep)
```

Лямбда AST · строки 995–998

```
994 Захват лямбды — [&ActionSteps]
996 Вызывает ActionSteps.Add(ActionStep)
997 Возвращает false
```

<a id="sym-189594"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1036 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240602()
```

Лямбда AST · строки 1036–1049

```
1035 Захват лямбды — [bShouldDisable, Actions, ActionSteps, InGraphNode]
1037 Объявляет — FScopedTransaction Transaction( LOCTEXT("ActionEnableDisableTransaction", "Enabled/disabled actions") );
1039 Перебор — for (UDataprepActionAsset* ActionAsset : Actions)
1041   Вызывает ActionAsset->Modify()
1042   Записывает в ActionAsset->bIsEnabled значение !bShouldDisable
1044 Перебор — for (UDataprepActionStep* ActionStep : ActionSteps)
1046   Вызывает ActionStep->Modify()
1047   Записывает в ActionStep->bIsEnabled значение !bShouldDisable
```

<a id="sym-189595"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240702

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1062 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240702(const UDataprepGraphActionNode& L, const UDataprepGraphActionNode& R)
```

Лямбда AST · строки 1062–1062

```
1062 Захват лямбды — []
1062 Возвращает L.GetExecutionOrder() < R.GetExecutionOrder()
```

<a id="sym-189596"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240802

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1089 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240802()
```

Лямбда AST · строки 1089–1125

```
1088 Захват лямбды — [this, ActionsToCollapse]
1092 Объявляет — TArray<int32> GroupIds;
1094 Объявляет — int32 NewGroupId = 0;
1096 Цикл — for(int32 ActionIndex = 0; ActionIndex < DataprepAssetPtr->GetActionCount(); ++ActionIndex)
1098   Если (UDataprepActionAsset* ActionAsset = DataprepAssetPtr->GetAction(ActionIndex))
1100     Если (ActionAsset->GetAppearance()->GroupId != INDEX_NONE)
1102       Записывает в NewGroupId значение FMath::Max(NewGroupId, ActionAsset->GetAppearance()->GroupId)
1107 Операция — NewGroupId++
1111 Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("CollapseActions", "CollapseActions", "Group Actions"));
1113 Вызывает DataprepAssetPtr->Modify()
1115 Перебор — for (UDataprepActionAsset* Action : ActionsToCollapse)
1117   Вызывает Action->Modify()
1118   Вызывает Action->GetAppearance()->Modify()
1119   Записывает в Action->GetAppearance()->GroupId значение NewGroupId
1120   Записывает в Action->GetAppearance()->bGroupIsEnabled значение true
1124 Вызывает NotifyGraphChanged()
```

<a id="sym-189597"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240902

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1148 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240902()
```

Лямбда AST · строки 1148–1153

```
1147 Захват лямбды — [this, Actions, AssetAndActorSelection]
1149 Если ( UDataprepActionAsset* Action = Actions[0] )
1151   Вызывает CreateFilterFromSelection( Action, AssetAndActorSelection )
```

<a id="sym-189598"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240a02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1177 · function

```
bool SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240a02(UDataprepActionAsset* Action, UDataprepGraphActionNode* ActionNode)
```

Лямбда AST · строки 1177–1190

```
1176 Захват лямбды — [&bAreFilterFromSameAction, &bIsSelectionOnlyFilters, ClickedAction]
1178 Объявляет — const bool bIsFromActionNode = ActionNode != nullptr;
1180 Если ( bIsFromActionNode )
1182   Записывает в bIsSelectionOnlyFilters значение false
1183   Возвращает true
1185 Иначе
1187   Обновляет bAreFilterFromSameAction операцией &= с Action == ClickedAction
1189 Возвращает false
```

<a id="sym-189599"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240b02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1194 · function

```
bool SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240b02(UDataprepParameterizableObject* StepObject, UDataprepActionStep* ActionStep)
```

Лямбда AST · строки 1194–1208

```
1193 Захват лямбды — [&bIsSelectionOnlyFilters, &Filters]
1195 Если ( UDataprepFilter* Filter = Cast<UDataprepFilter>( StepObject ) )
1197   Вызывает Filters.Add( Filter )
1199 Иначе
1199   Если ( UDataprepFilterNoFetcher* FilterNF = Cast<UDataprepFilterNoFetcher>( StepObject ) )
1201     Вызывает Filters.Add( FilterNF )
1203   Иначе
1205     Записывает в bIsSelectionOnlyFilters значение false
1207 Возвращает false
```

<a id="sym-189600"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240c02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1218 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240c02()
```

Лямбда AST · строки 1218–1231

```
1217 Захват лямбды — [Filters]
1219 Объявляет — FScopedTransaction Transaction( LOCTEXT("InverseFilterTransaction", "Inverse the filter") );
1220 Перебор — for ( UDataprepParameterizableObject* ParamObj : Filters )
1222   Если ( UDataprepFilter* Filter = Cast<UDataprepFilter>( ParamObj ) )
1224     Вызывает Filter->SetIsExcludingResult( !Filter->IsExcludingResult() )
1226   Иначе
1226     Если ( UDataprepFilterNoFetcher* FilterNF = Cast<UDataprepFilterNoFetcher>( ParamObj ) )
1228       Вызывает FilterNF->SetIsExcludingResult( !FilterNF->IsExcludingResult() )
```

<a id="sym-189601"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240d02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1265 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240d02()
```

Лямбда AST · строки 1265–1267

```
1264 Захват лямбды — [DataprepEditorPtr]
1266 Вызывает DataprepEditorPtr->ClearPreviewedObjects()
```

<a id="sym-189602"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240e02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1277 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240e02()
```

Лямбда AST · строки 1277–1277

```
1277 Захват лямбды — [bAreFilterFromSameAction]
1277 Возвращает bAreFilterFromSameAction
```

<a id="sym-189603"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240f02

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.cpp, строка 1279 · function

```
SDataprepGraphEditor::OnCreateNodeOrPinMenu::__anonba515b240f02()
```

Лямбда AST · строки 1279–1282

```
1278 Захват лямбды — [Filters, DataprepEditorPtr]
1280 Объявляет — TArray<UDataprepParameterizableObject*> ObjectsToObserve( Filters );
1281 Вызывает DataprepEditorPtr->SetPreviewedObjects( MakeArrayView<UDataprepParameterizableObject*>( ObjectsToObserve.GetData(), ObjectsToObserve.Num() ) )
```

<a id="sym-189604"></a>

## FDataprepGraphNodeFactory::~FDataprepGraphNodeFactory

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 29 · prototype

```
FDataprepGraphNodeFactory::~FDataprepGraphNodeFactory()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-189605"></a>

## FDataprepGraphNodeFactory::FDataprepGraphNodeFactory

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 32 · function

```
FDataprepGraphNodeFactory::FDataprepGraphNodeFactory(DataprepEditorPtrType && InDataprepEditor)
```

AST · строки 32–34

```
33 Инициализирует — : DataprepEditor(Forward<DataprepEditorPtrType>(InDataprepEditor))
34 Пустое тело функции.
```

<a id="sym-189606"></a>

## FDataprepGraphNodeFactory::CreateNodeWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 37 · prototype

```
TSharedPtr<SGraphNode> FDataprepGraphNodeFactory::CreateNodeWidget(UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189553)

Комментарий исходника

```
Create a widget for the supplied node
```

<a id="sym-189607"></a>

## FDataprepGraphEditorNodeFactory::CreateNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 46 · prototype

```
TSharedPtr<SGraphNode> FDataprepGraphEditorNodeFactory::CreateNode(UEdGraphNode * Node) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189554)

<a id="sym-189608"></a>

## SDataprepGraphEditor::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 56 · function

```
SDataprepGraphEditor::SLATE_BEGIN_ARGS(SDataprepGraphEditor)
```

AST · строки 56–59

```
57 Инициализирует — : _AdditionalCommands( static_cast<FUICommandList*>(nullptr) ) , _GraphToEdit(nullptr)
59 Пустое тело функции.
```

<a id="sym-189609"></a>

## SDataprepGraphEditor::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 61 · prototype

```
SDataprepGraphEditor::SLATE_ARGUMENT(TSharedPtr<FUICommandList>,AdditionalCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189610"></a>

## SDataprepGraphEditor::CacheDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 72 · prototype

```
void SDataprepGraphEditor::CacheDesiredSize(float InLayoutScaleMultiplier)
```

[Разбор связанной реализации](symbols-0190.md#sym-189560)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-189611"></a>

## SDataprepGraphEditor::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 73 · prototype

```
void SDataprepGraphEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189561)

<a id="sym-189612"></a>

## SDataprepGraphEditor::OnDragEnter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 74 · prototype

```
void SDataprepGraphEditor::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189563)

<a id="sym-189613"></a>

## SDataprepGraphEditor::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 75 · prototype

```
FReply SDataprepGraphEditor::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189564)

<a id="sym-189614"></a>

## SDataprepGraphEditor::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 76 · prototype

```
void SDataprepGraphEditor::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189565)

<a id="sym-189615"></a>

## SDataprepGraphEditor::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 77 · prototype

```
FReply SDataprepGraphEditor::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189566)

<a id="sym-189616"></a>

## SDataprepGraphEditor::NotifyGraphChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 81 · prototype

```
void SDataprepGraphEditor::NotifyGraphChanged()
```

[Разбор связанной реализации](symbols-0190.md#sym-189558)

Комментарий исходника

```
SGraphEditor overrides
```

<a id="sym-189617"></a>

## SDataprepGraphEditor::OnDataprepAssetActionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 85 · prototype

```
void SDataprepGraphEditor::OnDataprepAssetActionChanged(UObject * InObject,FDataprepAssetChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189559)

Комментарий исходника

```
Called when a change has occurred in the set of the Dataprep asset's actions
```

<a id="sym-189618"></a>

## SDataprepGraphEditor::RegisterFactories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 88 · prototype

```
void SDataprepGraphEditor::RegisterFactories()
```

[Разбор связанной реализации](symbols-0190.md#sym-189555)

Комментарий исходника

```
Register/un-register the association between Dataprep's UEdGraph classes and SgraphNode classes
```

<a id="sym-189619"></a>

## SDataprepGraphEditor::UnRegisterFactories

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 89 · prototype

```
void SDataprepGraphEditor::UnRegisterFactories()
```

[Разбор связанной реализации](symbols-0190.md#sym-189556)

<a id="sym-189620"></a>

## SDataprepGraphEditor::OnRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 92 · prototype

```
void SDataprepGraphEditor::OnRenameNode()
```

[Разбор связанной реализации](symbols-0190.md#sym-189568)

Комментарий исходника

```
Set of methods necessary for copy/paste of action nodes
```

<a id="sym-189621"></a>

## SDataprepGraphEditor::CanRenameNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 93 · prototype

```
bool SDataprepGraphEditor::CanRenameNode() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189569)

<a id="sym-189622"></a>

## SDataprepGraphEditor::CanSelectAllNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 95 · function

```
bool SDataprepGraphEditor::CanSelectAllNodes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-189623"></a>

## SDataprepGraphEditor::DeleteSelectedNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 97 · prototype

```
void SDataprepGraphEditor::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189570)

<a id="sym-189624"></a>

## SDataprepGraphEditor::CanDeleteNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 98 · prototype

```
bool SDataprepGraphEditor::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189571)

<a id="sym-189625"></a>

## SDataprepGraphEditor::CopySelectedNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 100 · prototype

```
void SDataprepGraphEditor::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189572)

<a id="sym-189626"></a>

## SDataprepGraphEditor::CanCopyNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 101 · prototype

```
bool SDataprepGraphEditor::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189573)

<a id="sym-189627"></a>

## SDataprepGraphEditor::CutSelectedNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 103 · prototype

```
void SDataprepGraphEditor::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189574)

<a id="sym-189628"></a>

## SDataprepGraphEditor::CanCutNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 104 · prototype

```
bool SDataprepGraphEditor::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189575)

<a id="sym-189629"></a>

## SDataprepGraphEditor::PasteNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 106 · prototype

```
void SDataprepGraphEditor::PasteNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189576)

<a id="sym-189630"></a>

## SDataprepGraphEditor::CanPasteNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 107 · prototype

```
bool SDataprepGraphEditor::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189577)

<a id="sym-189631"></a>

## SDataprepGraphEditor::DuplicateNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 109 · prototype

```
void SDataprepGraphEditor::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189578)

<a id="sym-189632"></a>

## SDataprepGraphEditor::CanDuplicateNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 110 · prototype

```
bool SDataprepGraphEditor::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189579)

<a id="sym-189633"></a>

## SDataprepGraphEditor::DeleteSelectedDuplicatableNodes

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 112 · prototype

```
void SDataprepGraphEditor::DeleteSelectedDuplicatableNodes()
```

[Разбор связанной реализации](symbols-0190.md#sym-189580)

<a id="sym-189634"></a>

## SDataprepGraphEditor::GetSelectedActorsAndAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 116 · prototype

```
TSet<UObject * > SDataprepGraphEditor::GetSelectedActorsAndAssets()
```

[Разбор связанной реализации](symbols-0190.md#sym-189583)

Комментарий исходника

```
Get the selection of viewport/outliner actors as well as assets from the asset preview tab
```

<a id="sym-189635"></a>

## SDataprepGraphEditor::OnNodeVerifyTitleCommit

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 119 · prototype

```
bool SDataprepGraphEditor::OnNodeVerifyTitleCommit(const FText & NewText,UEdGraphNode * NodeBeingChanged,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0190.md#sym-189581)

Комментарий исходника

```
Set of callbacks to rename an action node
```

<a id="sym-189636"></a>

## SDataprepGraphEditor::OnNodeTitleCommitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 120 · prototype

```
void SDataprepGraphEditor::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0190.md#sym-189582)

<a id="sym-189637"></a>

## SDataprepGraphEditor::OnCreateActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 124 · prototype

```
FActionMenuContent SDataprepGraphEditor::OnCreateActionMenu(UEdGraph * InGraph,const FVector2D & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0190.md#sym-189587)

Комментарий исходника

```
Callback to create contextual menu on graph panel
```

<a id="sym-189638"></a>

## SDataprepGraphEditor::OnCreateActionMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 125 · prototype

```
FActionMenuContent SDataprepGraphEditor::OnCreateActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0190.md#sym-189588)

<a id="sym-189639"></a>

## SDataprepGraphEditor::OnCreateNodeOrPinMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 128 · prototype

```
FActionMenuContent SDataprepGraphEditor::OnCreateNodeOrPinMenu(UEdGraph * CurrentGraph,const UEdGraphNode * InGraphNode,const UEdGraphPin * InGraphPin,FMenuBuilder * MenuBuilder,bool bIsDebugging)
```

[Разбор связанной реализации](symbols-0190.md#sym-189589)

Комментарий исходника

```
Callback to create contextual menu for graph nodes in graph panel
```

<a id="sym-189640"></a>

## SDataprepGraphEditor::OnCollectCustomActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 131 · prototype

```
void SDataprepGraphEditor::OnCollectCustomActions(TArray<TSharedPtr<FDataprepSchemaAction>> & OutActions)
```

[Разбор связанной реализации](symbols-0190.md#sym-189584)

Комментарий исходника

```
Callback from the contextual menu to create any entries outside of the action collector
```

<a id="sym-189641"></a>

## SDataprepGraphEditor::CreateFilterFromSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 133 · prototype

```
void SDataprepGraphEditor::CreateFilterFromSelection(UDataprepActionAsset * InTargetAction,const TSet<UObject * > & InAssetAndActorSelection)
```

[Разбор связанной реализации](symbols-0190.md#sym-189586)

<a id="sym-189642"></a>

## SDataprepGraphEditor::UpdateLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 137 · prototype

```
void SDataprepGraphEditor::UpdateLayout(const UE::Slate::FDeprecateVector2DParameter & LocalSize,const UE::Slate::FDeprecateVector2DParameter & Location,float ZoomAmount)
```

[Разбор связанной реализации](symbols-0190.md#sym-189562)

Комментарий исходника

```
Recompute the layout of the displayed graph after a pan, resize and/or zoom
```

<a id="sym-189643"></a>

## SDataprepGraphEditor::BuildCommandList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphEditor.h, строка 139 · prototype

```
void SDataprepGraphEditor::BuildCommandList()
```

[Разбор связанной реализации](symbols-0190.md#sym-189567)

<a id="sym-189644"></a>

## SDataprepEmptyActionNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 36 · function

```
SDataprepEmptyActionNode::SLATE_BEGIN_ARGS(SDataprepEmptyActionNode)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-189645"></a>

## SDataprepEmptyActionNode::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 37 · prototype

```
SDataprepEmptyActionNode::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189646"></a>

## SDataprepEmptyActionNode::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 39 · function

```
void SDataprepEmptyActionNode::Construct(const FArguments & InArgs)
```

AST · строки 39–97

```
41 Вызывает SVerticalBox::Construct(SVerticalBox::FArguments())
43 Операция — AddSlot() .AutoHeight() .Padding(FDataprepEditorStyle::GetMargin( "DataprepActionStep.Padding" )) [ SNew(SOverlay) + SOverlay::Slot() .Padding(10.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SBox) .MinDesiredWidth(250.f) ] + SOverlay::Slot() .Padding(0.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Outer.Hovered")) .Image(FAppStyle::GetBrush( "Graph.StateNode.Body" )) ] + SOverlay::Slot() .Padding(1.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SImage) .ColorAndOpacity(FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Background.Hovered")) .Image(FAppStyle::GetBrush( "Graph.StateNode.Body" )) ] + SOverlay::Slot() .Padding(10.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Text(LOCTEXT("DataprepEmptyActionLabel", "+ Add Action")) .TextStyle( &FDataprepEditorStyle::GetWidgetStyle<FTextBlockStyle>( "DataprepAction.TitleTextStyle" ) ) .ColorAndOpacity(FDataprepEditorStyle::GetColor("DataprepAction.EmptyStep.Text.Hovered")) .Justification(ETextJustify::Center) ] ] ]
```

<a id="sym-189647"></a>

## SDataprepGraphTrackWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 103 · function

```
SDataprepGraphTrackWidget::SLATE_BEGIN_ARGS(SDataprepGraphTrackWidget)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-189648"></a>

## SDataprepGraphTrackWidget::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 104 · prototype

```
SDataprepGraphTrackWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189649"></a>

## SDataprepGraphTrackWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 106 · prototype

```
void SDataprepGraphTrackWidget::Construct(const FArguments & InArgs,TSharedPtr<SDataprepGraphTrackNode> InTrackNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189695)

<a id="sym-189650"></a>

## SDataprepGraphTrackWidget::OnPaint

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 109 · function

```
int32 SDataprepGraphTrackWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 109–141

```
111 Объявляет — int32 MaxLayerId = SConstraintCanvas::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
114 Если (IndexDragged != INDEX_NONE)
116   Объявляет — static const FSlateBrush* GrabBrush = FDataprepEditorStyle::GetBrush(TEXT("DataprepEditor.SoftwareCursor_Grab"));
117   Объявляет — static const FSlateBrush* HandBrush = FDataprepEditorStyle::GetBrush(TEXT("DataprepEditor.SoftwareCursor_Hand"));
119   Операция — ++MaxLayerId
120   Объявляет — const FSlateBrush* Brush = bMouseInScope ? GrabBrush : HandBrush;
122   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, AllottedGeometry.ToPaintGeometry( Brush->ImageSize / AllottedGeometry.Scale, FSlateLayoutTransform(GetSoftwareCursorPosition() - ( Brush->ImageSize / 2 )) ), Brush)
127   Ветка препроцессора — #ifdef DEBUG_DRAG
128     Объявляет — FVector2D LocalCursorPosition = GetTickSpaceGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos());
129     Записывает в LocalCursorPosition.Y значение TrackCursorOffset.Y - 30.f
131     Вызывает FSlateDrawElement::MakeBox( OutDrawElements, MaxLayerId, AllottedGeometry.ToPaintGeometry( LocalCursorPosition - ( Brush->ImageSize / 2 ) , Brush->ImageSize / AllottedGeometry.Scale ), Brush)
140 Возвращает MaxLayerId
```

<a id="sym-189651"></a>

## SDataprepGraphTrackWidget::GetWorkingSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 144 · function

```
const FVector2D & SDataprepGraphTrackWidget::GetWorkingSize() const
```

Границы Ctags · строки 144–147

```
146 Возвращает WorkingSize
```

<a id="sym-189652"></a>

## SDataprepGraphTrackWidget::GetWorkingSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 149 · function

```
FVector2D SDataprepGraphTrackWidget::GetWorkingSize()
```

AST · строки 149–152

```
151 Возвращает WorkingSize
```

<a id="sym-189653"></a>

## SDataprepGraphTrackWidget::GetTrackArea

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 154 · function

```
FVector2D SDataprepGraphTrackWidget::GetTrackArea()
```

Возвращает результат FVector2D с аргументами WorkingSize.X, TrackDesiredHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает FVector2D(WorkingSize.X, TrackDesiredHeight)
```

<a id="sym-189654"></a>

## SDataprepGraphTrackWidget::GetCanvasArea

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 159 · function

```
FVector2D SDataprepGraphTrackWidget::GetCanvasArea() const
```

Возвращает результат FVector2D с аргументами CanvasOffset.Right, CanvasOffset.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FVector2D(CanvasOffset.Right, CanvasOffset.Bottom)
```

<a id="sym-189655"></a>

## SDataprepGraphTrackWidget::GetLineSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 164 · function

```
FVector2D SDataprepGraphTrackWidget::GetLineSize() const
```

AST · строки 164–167

```
166 Возвращает LineSize
```

<a id="sym-189656"></a>

## SDataprepGraphTrackWidget::GetHoveredActionNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 169 · prototype

```
int32 SDataprepGraphTrackWidget::GetHoveredActionNode(float Left,float Width)
```

[Разбор связанной реализации](symbols-0190.md#sym-189697)

<a id="sym-189657"></a>

## SDataprepGraphTrackWidget::GetNodeSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 171 · prototype

```
FVector2D SDataprepGraphTrackWidget::GetNodeSize(const TSharedRef<SWidget> & Widget) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189706)

<a id="sym-189658"></a>

## SDataprepGraphTrackWidget::RefreshLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 173 · prototype

```
void SDataprepGraphTrackWidget::RefreshLayout()
```

[Разбор связанной реализации](symbols-0190.md#sym-189699)

<a id="sym-189659"></a>

## SDataprepGraphTrackWidget::OnStartNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 175 · prototype

```
void SDataprepGraphTrackWidget::OnStartNodeDrag(int32 Index)
```

[Разбор связанной реализации](symbols-0190.md#sym-189701)

<a id="sym-189660"></a>

## SDataprepGraphTrackWidget::OnNodeDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 177 · prototype

```
void SDataprepGraphTrackWidget::OnNodeDragged(float Delta,DragCallback ComputePan)
```

[Разбор связанной реализации](symbols-0190.md#sym-189702)

<a id="sym-189661"></a>

## SDataprepGraphTrackWidget::OnEndNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 179 · prototype

```
void SDataprepGraphTrackWidget::OnEndNodeDrag(FVector2D & OutSpacePostion,int32 & OutDraggedIndex,int32 & OutDroppedIndex)
```

[Разбор связанной реализации](symbols-0190.md#sym-189703)

<a id="sym-189662"></a>

## SDataprepGraphTrackWidget::GetSoftwareCursorPosition

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 181 · function

```
FVector2D SDataprepGraphTrackWidget::GetSoftwareCursorPosition() const
```

AST · строки 181–184

```
183 Возвращает FVector2D( DragSlot->GetOffset().Left + TrackCursorOffset.X, TrackCursorOffset.Y)
```

<a id="sym-189663"></a>

## SDataprepGraphTrackWidget::GetAbsoluteSoftwareCursorPosition

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 186 · function

```
FVector2D SDataprepGraphTrackWidget::GetAbsoluteSoftwareCursorPosition() const
```

AST · строки 186–189

```
188 Возвращает GetTickSpaceGeometry().LocalToAbsolute(GetSoftwareCursorPosition())
```

<a id="sym-189664"></a>

## SDataprepGraphTrackWidget::UpdateLayoutOnDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 193 · prototype

```
void SDataprepGraphTrackWidget::UpdateLayoutOnDrag()
```

[Разбор связанной реализации](symbols-0190.md#sym-189700)

<a id="sym-189665"></a>

## SDataprepGraphTrackWidget::OnControlKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 196 · prototype

```
void SDataprepGraphTrackWidget::OnControlKeyDown(bool bKeyDown,FVector2D & OutScreenSpacePosition)
```

[Разбор связанной реализации](symbols-0190.md#sym-189705)

Комментарий исходника

```
Toggles display of action nodes between copy vs move drop modes
```

<a id="sym-189666"></a>

## SDataprepGraphTrackWidget::UpdateDragIndicator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 198 · prototype

```
void SDataprepGraphTrackWidget::UpdateDragIndicator(FVector2D MousePosition)
```

[Разбор связанной реализации](symbols-0190.md#sym-189704)

<a id="sym-189667"></a>

## SDataprepGraphTrackWidget::ResetDragIndicator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 200 · function

```
void SDataprepGraphTrackWidget::ResetDragIndicator()
```

AST · строки 200–209

```
202 Записывает в DragIndicatorIndex значение INDEX_NONE
204 Объявляет — FMargin SlotOffset = ActionSlots[SlotCount]->GetOffset();
205 Вызывает TrackSlots[SlotCount]->SetOffset( FMargin(SlotOffset.Left + SDataprepGraphActionNode::DefaultWidth * 0.5f - 16.f, LineTopPadding + TrackSlotTopOffset, 32, 32))
206 Вызывает TrackSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
208 Вызывает UpdateLine(SlotCount-1)
```

<a id="sym-189668"></a>

## SDataprepGraphTrackWidget::UpdateActionSlot

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 211 · function

```
FVector2D SDataprepGraphTrackWidget::UpdateActionSlot(FMargin & SlotOffset,int32 SlotIndex,const TSharedRef<SWidget> & ActionNode,bool bIsEmpty=false)
```

AST · строки 211–232

```
213 Вызывает DropSlots[SlotIndex]->SetOffset(SlotOffset)
214 Обновляет SlotOffset.Left операцией += с InterSlotSpacing
216 Объявляет — const float NodeTopPadding = LineTopPadding + NodeTopOffset;
217 Объявляет — const float TrackSlotTopPadding = LineTopPadding + TrackSlotTopOffset;
219 Объявляет — SConstraintCanvas::FSlot* ActionSlot = ActionSlots[SlotIndex];
221 Объявляет — FVector2D Size = GetNodeSize(ActionNode);
223 Вызывает ActionSlot->SetOffset(FMargin(SlotOffset.Left, NodeTopPadding, Size.X, Size.Y))
224 Вызывает ActionSlot->AttachWidget(bIsEmpty ? SNew(SColorBlock).Color(FLinearColor::Transparent).Size( Size ) : ActionNode)
226 Вызывает TrackSlots[SlotIndex]->SetOffset( FMargin(SlotOffset.Left + Size.X * 0.5f - 16.f, TrackSlotTopPadding, 32, 32))
227 Вызывает TrackSlots[SlotIndex]->AttachWidget(SlotIndex == IndexHovered ? TrackSlotDrop.ToSharedRef() : TrackSlotRegular.ToSharedRef())
229 Обновляет SlotOffset.Left операцией += с Size.X
231 Возвращает Size + FVector2D(0.f, NodeTopPadding)
```

<a id="sym-189669"></a>

## SDataprepGraphTrackWidget::OnActionsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 234 · prototype

```
void SDataprepGraphTrackWidget::OnActionsOrderChanged(const TArray<TSharedPtr<SDataprepGraphBaseActionNode>> & InActionNodes)
```

[Разбор связанной реализации](symbols-0190.md#sym-189698)

<a id="sym-189670"></a>

## SDataprepGraphTrackWidget::CreateHelperWidgets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 236 · prototype

```
void SDataprepGraphTrackWidget::CreateHelperWidgets()
```

[Разбор связанной реализации](symbols-0190.md#sym-189696)

<a id="sym-189671"></a>

## SDataprepGraphTrackWidget::UpdateLine

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 238 · prototype

```
void SDataprepGraphTrackWidget::UpdateLine(int32 LastIndex)
```

[Разбор связанной реализации](symbols-0190.md#sym-189707)

<a id="sym-189672"></a>

## SDataprepGraphTrackNode::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 290 · function

```
void SDataprepGraphTrackNode::Construct(const FArguments & InArgs,UDataprepGraphRecipeNode * InNode)
```

AST · строки 290–318

```
292 Записывает в NodeFactory значение InArgs._NodeFactory
294 Записывает в bNodeDragging значение false
295 Записывает в bSkipNextDragUpdate значение false
296 Записывает в bSkipRefreshLayout значение false
297 Записывает в bCursorLeftOnLeft значение false
298 Записывает в bCursorLeftOnRight значение false
299 Записывает в bNodeDragJustStarted значение false
300 Записывает в LastDragDirection значение 0.f
302 Вызывает SetCursor(EMouseCursor::Default)
303 Записывает в GraphNode значение InNode
304 Вызывает check(GraphNode)
306 Объявляет — UDataprepGraph* DataprepGraph = Cast<UDataprepGraph>(GraphNode->GetGraph());
307 Вызывает check(DataprepGraph)
309 Записывает в DataprepAssetPtr значение DataprepGraph->GetDataprepAsset()
310 Вызывает check(DataprepAssetPtr.IsValid())
312 Объявляет — SNodePanel::SNode::FNodeSet NodeFilter;
313 Вызывает SGraphNode::MoveTo( UE::Slate::CastToVector2f(TrackAnchor), NodeFilter)
315 Вызывает InNode->SetWidget(SharedThis(this))
317 Вызывает UpdateGraphNode()
```

<a id="sym-189673"></a>

## SDataprepGraphTrackNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 320 · function

```
void SDataprepGraphTrackNode::UpdateGraphNode()
```

AST · строки 320–453

```
322 Вызывает InputPins.Empty()
323 Вызывает OutputPins.Empty()
325 Вызывает RightNodeBox.Reset()
326 Вызывает LeftNodeBox.Reset()
328 Если (UDataprepAsset* DataprepAsset = DataprepAssetPtr.Get())
330   Объявляет — TSharedPtr<SGraphPanel> GraphPanelPtr = OwnerGraphPanelPtr.Pin();
332   Объявляет — UEdGraph* EdGraph = GraphNode->GetGraph();
334   Объявляет — TSharedPtr<SDataprepGraphTrackNode> ParentTrackNodePtr = SharedThis(this);
336   Объявляет — const int32 ActionsCount = DataprepAsset->GetActionCount();
337   Вызывает ActionNodes.Empty(ActionsCount)
338   Вызывает EdGraphActionNodes.Reset(ActionsCount)
340   Цикл — for(int32 NodeIndex = 0, ActionIndex = 0; ActionIndex < ActionsCount; ++NodeIndex, ++ActionIndex)
342     Если (UDataprepActionAsset* ActionAsset = DataprepAsset->GetAction(ActionIndex))
344       Объявляет — UEdGraphNode* NewNode = nullptr;
346       Объявляет — UDataprepActionAppearance* Appearance = ActionAsset->GetAppearance();
348       Если (Appearance->GroupId != INDEX_NONE)
350         Объявляет — const int32 CurrentGroupId = Appearance->GroupId;
352         Объявляет — TArray<UDataprepActionAsset*> CurrentGroup;
354         Цикл — for(; ActionIndex < ActionsCount; ++ActionIndex)
356           Если (UDataprepActionAsset* Action = DataprepAsset->GetAction(ActionIndex))
358             Если (CurrentGroupId == Action->GetAppearance()->GroupId)
360               Вызывает CurrentGroup.Add(Action)
362             Иначе
364               Операция — --ActionIndex
365               Выходит из ближайшего цикла или switch — break;
370         Объявляет — UDataprepGraphActionGroupNode* NewGroupNode = NewObject<UDataprepGraphActionGroupNode>(EdGraph, UDataprepGraphActionGroupNode::StaticClass(), NAME_None, RF_Transactional);
371         Вызывает NewGroupNode->CreateNewGuid()
372         Вызывает NewGroupNode->PostPlacedNewNode()
373         Записывает в NewGroupNode->NodePosX значение 0
374         Записывает в NewGroupNode->NodePosY значение 0
376         Вызывает NewGroupNode->Initialize(DataprepAssetPtr, CurrentGroup, NodeIndex)
378         Записывает в NewNode значение NewGroupNode
380       Иначе
382         Объявляет — UDataprepGraphActionNode* NewActionNode = NewObject<UDataprepGraphActionNode>( EdGraph, UDataprepGraphActionNode::StaticClass(), NAME_None, RF_Transactional );
383         Вызывает NewActionNode->CreateNewGuid()
384         Вызывает NewActionNode->PostPlacedNewNode()
385         Записывает в NewActionNode->NodePosX значение 0
386         Записывает в NewActionNode->NodePosY значение 0
388         Вызывает NewActionNode->Initialize(DataprepAssetPtr, ActionAsset, NodeIndex)
390         Записывает в NewNode значение NewActionNode
393       Объявляет — TSharedPtr<SGraphNode> ActionGraphNode;
394       Если (NewNode)
396         Вызывает EdGraphActionNodes.Emplace(NewNode)
399         Если ( FGraphNodeFactory* GraphNodeFactor = NodeFactory.Get() )
401           Записывает в ActionGraphNode значение GraphNodeFactor->CreateNodeWidget( NewNode )
403         Иначе
405           Записывает в ActionGraphNode значение FNodeFactory::CreateNodeWidget( NewNode )
409       Объявляет — TSharedPtr< SDataprepGraphBaseActionNode > ActionWidgetPtr = StaticCastSharedPtr<SDataprepGraphBaseActionNode>( ActionGraphNode );
410       Если (SDataprepGraphBaseActionNode* ActionWidget = ActionWidgetPtr.Get())
412         Если (GraphPanelPtr.IsValid())
414           Вызывает ActionWidget->SetOwner(GraphPanelPtr.ToSharedRef())
417         Вызывает ActionWidget->UpdateGraphNode()
419         Вызывает ActionWidget->SetParentTrackNode(ParentTrackNodePtr)
421         Вызывает ActionNodes.Add(StaticCastSharedPtr<SDataprepGraphBaseActionNode>( ActionGraphNode ))
427 Операция — GetOrAddSlot( ENodeZone::Center ) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush( "NoBorder" ) ) .Padding(0.f) .BorderBackgroundColor( FLinearColor( 0.3f, 0.3f, 0.3f, 1.0f ) ) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew(SBox) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SAssignNew( TrackWidgetPtr, SDataprepGraphTrackWidget, SharedThis(this) ) ] ] ] ] ]
```

<a id="sym-189674"></a>

## SDataprepGraphTrackNode::OnActionsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 455 · function

```
void SDataprepGraphTrackNode::OnActionsOrderChanged()
```

AST · строки 455–535

```
457 Если (!DataprepAssetPtr.IsValid())
459   Завершает вызов без значения
462 Объявляет — TMap<UDataprepActionAsset*, TSharedPtr< SDataprepGraphBaseActionNode >> WidgetByAsset;
464 Перебор — for(TSharedPtr< SDataprepGraphBaseActionNode >& ActionWidgetPtr : ActionNodes)
466   Если ( SDataprepGraphBaseActionNode* ActionWidget = ActionWidgetPtr.Get() )
468     Если (ActionWidget->IsActionGroup())
470       Объявляет — SDataprepGraphActionGroupNode* GroupNode = static_cast<SDataprepGraphActionGroupNode*>(ActionWidget);
471       Цикл — for (int32 ActionIndex = 0; ActionIndex < GroupNode->GetNumActions(); ++ActionIndex)
473         Вызывает WidgetByAsset.Emplace(GroupNode->GetAction(ActionIndex), ActionWidgetPtr)
476     Иначе
478       Вызывает WidgetByAsset.Emplace(ActionWidgetPtr->GetDataprepAction(), ActionWidgetPtr)
483 Цикл — for(int32 NodeIndex = 0, ActionIndex = 0; ActionIndex < DataprepAssetPtr->GetActionCount(); ++NodeIndex, ++ActionIndex)
485   Если (UDataprepActionAsset* ActionAsset = DataprepAssetPtr->GetAction(ActionIndex))
487     Объявляет — TSharedPtr< SDataprepGraphBaseActionNode >* ActionWidgetPtr = WidgetByAsset.Find(ActionAsset);
489     Объявляет — UDataprepActionAppearance* Appearance = ActionAsset->GetAppearance();
491     Если (Appearance->GroupId != INDEX_NONE)
493       Объявляет — const int32 CurrentGroupId = Appearance->GroupId;
494       Объявляет — TArray<UDataprepActionAsset*> CurrentGroup;
496       Цикл — for(; ActionIndex < DataprepAssetPtr->GetActionCount(); ++ActionIndex)
498         Если (UDataprepActionAsset* Action = DataprepAssetPtr->GetAction(ActionIndex))
500           Если (CurrentGroupId == Action->GetAppearance()->GroupId)
502             Вызывает CurrentGroup.Add(Action)
504           Иначе
506             Операция — --ActionIndex
507             Выходит из ближайшего цикла или switch — break;
512       Объявляет — UDataprepGraphActionGroupNode* ActionNode = Cast<UDataprepGraphActionGroupNode>((*ActionWidgetPtr)->GetNodeObj());
513       Вызывает ensure(ActionNode != nullptr)
514       Вызывает ActionNode->Initialize( DataprepAssetPtr, CurrentGroup, NodeIndex )
516     Иначе
518       Объявляет — UDataprepGraphActionNode* ActionNode = Cast<UDataprepGraphActionNode>((*ActionWidgetPtr)->GetNodeObj());
519       Вызывает ensure(ActionNode != nullptr)
520       Вызывает ActionNode->Initialize( DataprepAssetPtr, ActionAsset, NodeIndex)
523     Вызывает (*ActionWidgetPtr)->UpdateExecutionOrder()
528 Вызывает ActionNodes.Sort([](const TSharedPtr<SDataprepGraphBaseActionNode> A, const TSharedPtr<SDataprepGraphBaseActionNode> B) { return A->GetExecutionOrder() < B->GetExecutionOrder(); })
531 Вызывает TrackWidgetPtr->OnActionsOrderChanged(ActionNodes)
534 Вызывает OwnerGraphPanelPtr.Pin()->Invalidate(EInvalidateWidgetReason::ChildOrder | EInvalidateWidgetReason::Layout)
```

<a id="sym-189675"></a>

## SDataprepGraphTrackNode::OnActionsOrderChanged::__anon7cb3ecb80102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 528 · function

```
SDataprepGraphTrackNode::OnActionsOrderChanged::__anon7cb3ecb80102(const TSharedPtr<SDataprepGraphBaseActionNode> A, const TSharedPtr<SDataprepGraphBaseActionNode> B)
```

Лямбда AST · строки 528–528

```
528 Захват лямбды — []
528 Возвращает A->GetExecutionOrder() < B->GetExecutionOrder()
```

<a id="sym-189676"></a>

## SDataprepGraphTrackNode::RefreshLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 537 · function

```
bool SDataprepGraphTrackNode::RefreshLayout()
```

AST · строки 537–554

```
539 Если (OwnerGraphPanelPtr.IsValid() && OwnerGraphPanelPtr.Pin()->GetManagedChildren()->Num() > 0)
541   Вызывает ensure(TrackWidgetPtr.IsValid())
543   Если (!bSkipRefreshLayout && !bSkipNextDragUpdate)
545     Вызывает TrackWidgetPtr->RefreshLayout()
548   Записывает в bSkipRefreshLayout значение false
550   Возвращает true
553 Возвращает false
```

<a id="sym-189677"></a>

## SDataprepGraphTrackNode::MoveTo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 556 · function

```
void SDataprepGraphTrackNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty)
```

AST · строки 556–560

```
559 Вызывает SGraphNode::MoveTo( UE::Slate::CastToVector2f(TrackAnchor), NodeFilter, bMarkDirty)
```

<a id="sym-189678"></a>

## SDataprepGraphTrackNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 562 · function

```
const FSlateBrush * SDataprepGraphTrackNode::GetShadowBrush(bool bSelected) const
```

Возвращает результат FAppStyle::GetNoBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает FAppStyle::GetNoBrush()
```

<a id="sym-189679"></a>

## SDataprepGraphTrackNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 567 · function

```
FReply SDataprepGraphTrackNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 567–589

```
569 Вызывает SetCursor(EMouseCursor::Default)
571 Объявляет — TSharedPtr<FDragDropActionNode> DragOperation = DragDropEvent.GetOperationAs<FDragDropActionNode>();
572 Если (DragOperation.IsValid())
574   Возвращает FReply::Handled().EndDragDrop()
577 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
578 Если (DragActionNodeOp.IsValid())
580   Объявляет — int32 InsertIndex = TrackWidgetPtr->DragIndicatorIndex;
581   Вызывает TrackWidgetPtr->ResetDragIndicator()
583   Вызывает DragActionNodeOp->DoDropOnTrack(DataprepAssetPtr.Get(), InsertIndex)
585   Возвращает FReply::Unhandled()
588 Возвращает SGraphNode::OnDrop(MyGeometry, DragDropEvent)
```

<a id="sym-189680"></a>

## SDataprepGraphTrackNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 591 · function

```
FReply SDataprepGraphTrackNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 591–621

```
593 Объявляет — TSharedPtr<FAssetDragDropOp> AssetOp = DragDropEvent.GetOperationAs<FAssetDragDropOp>();
594 Если (AssetOp.IsValid())
596   Возвращает FReply::Handled()
599 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
600 Если (DragActionNodeOp.IsValid())
606   Если (!GetTickSpaceGeometry().IsUnderLocation(DragDropEvent.GetScreenSpacePosition()))
608     Если (TrackWidgetPtr->DragIndicatorIndex != INDEX_NONE)
610       Вызывает OnDragLeave(DragDropEvent)
613   Иначе
615     Вызывает DragActionNodeOp->SetHoveredNode(GraphNode)
616     Вызывает TrackWidgetPtr->UpdateDragIndicator(DragDropEvent.GetScreenSpacePosition())
620 Возвращает SGraphNode::OnDragOver(MyGeometry, DragDropEvent)
```

<a id="sym-189681"></a>

## SDataprepGraphTrackNode::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 623 · function

```
void SDataprepGraphTrackNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 623–634

```
625 Объявляет — TSharedPtr<FDataprepDragDropOp> DragActionNodeOp = DragDropEvent.GetOperationAs<FDataprepDragDropOp>();
626 Если (DragActionNodeOp.IsValid())
628   Вызывает DragActionNodeOp->SetHoveredNode(nullptr)
629   Вызывает TrackWidgetPtr->ResetDragIndicator()
630   Вызывает TrackWidgetPtr->RefreshLayout()
633 Вызывает SGraphNode::OnDragLeave(DragDropEvent)
```

<a id="sym-189682"></a>

## SDataprepGraphTrackNode::SetOwner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 636 · function

```
void SDataprepGraphTrackNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

AST · строки 636–649

```
638 Вызывает ensure(!OwnerGraphPanelPtr.IsValid())
640 Вызывает SGraphNode::SetOwner(OwnerPanel)
642 Перебор — for(TSharedPtr<SDataprepGraphBaseActionNode>& ActionNodePtr : ActionNodes)
644   Если (ActionNodePtr.IsValid())
646     Вызывает ActionNodePtr->SetOwner(OwnerPanel)
```

<a id="sym-189683"></a>

## SDataprepGraphTrackNode::Update

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 651 · function

```
FSlateRect SDataprepGraphTrackNode::Update()
```

AST · строки 651–693

```
653 Объявляет — FSlateRect WorkingArea;
655 Если (SDataprepGraphTrackWidget* TrackWidget = TrackWidgetPtr.Get())
657   Объявляет — const FVector2f WorkingSize = UE::Slate::CastToVector2f(TrackWidget->WorkingSize);
658   Объявляет — const FVector2f TrackPosition = GetPosition2f().GetAbs();
660   Если (TrackWidget->DragIndicatorIndex == INDEX_NONE && !bNodeDragging)
662     Вызывает RefreshLayout()
664     Объявляет — SGraphPanel& GraphPanel = *OwnerGraphPanelPtr.Pin();
667     Объявляет — const FVector2f PanelSize = GraphPanel.GetTickSpaceGeometry().GetLocalSize() / GraphPanel.GetZoomAmount();
669     Объявляет — const FVector2f TargetSize = FVector2f(FMath::Max(WorkingSize.X, PanelSize.X), FMath::Max(WorkingSize.Y, PanelSize.Y)) + TrackPosition + 20.f;
671     Объявляет — FMargin& CanvasOffset = TrackWidgetPtr->CanvasOffset;
673     Записывает в CanvasOffset.Left значение -TrackPosition.X - 10.f
674     Записывает в CanvasOffset.Top значение -TrackPosition.Y - 10.f
676     Если (TargetSize.X > CanvasOffset.Right)
678       Записывает в CanvasOffset.Right значение TargetSize.X
681     Если (TargetSize.Y > CanvasOffset.Bottom)
683       Записывает в CanvasOffset.Bottom значение TargetSize.Y
686     Вызывает TrackWidgetPtr->CanvasSlot->SetOffset(CanvasOffset)
689   Записывает в WorkingArea значение FSlateRect(FVector2f::ZeroVector, WorkingSize + TrackPosition)
692 Возвращает WorkingArea
```

<a id="sym-189684"></a>

## SDataprepGraphTrackNode::OnStartNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 695 · function

```
void SDataprepGraphTrackNode::OnStartNodeDrag(const TSharedRef<SDataprepGraphBaseActionNode> & ActionNode)
```

AST · строки 695–714

```
697 Записывает в bNodeDragging значение true
698 Записывает в bSkipNextDragUpdate значение false
699 Записывает в bSkipRefreshLayout значение false
700 Записывает в bCursorLeftOnLeft значение false
701 Записывает в bCursorLeftOnRight значение false
702 Записывает в bNodeDragJustStarted значение true
703 Записывает в LastDragDirection значение 0.f
705 Вызывает TrackWidgetPtr->OnStartNodeDrag(ActionNode->GetExecutionOrder())
707 Объявляет — TSharedPtr<ICursor> PlatformCursor = FSlateApplication::Get().GetPlatformCursor();
708 Вызывает PlatformCursor->SetType(EMouseCursor::None)
710 Объявляет — SGraphPanel* GraphPanel = OwnerGraphPanelPtr.Pin().Get();
711 Вызывает ensure(GraphPanel)
713 Вызывает GraphPanel->Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-189685"></a>

## SDataprepGraphTrackNode::OnEndNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 716 · function

```
void SDataprepGraphTrackNode::OnEndNodeDrag(bool bDoDrop)
```

AST · строки 716–823

```
718 Записывает в bNodeDragging значение false
719 Записывает в bSkipNextDragUpdate значение false
720 Записывает в bSkipRefreshLayout значение true
721 Записывает в bCursorLeftOnLeft значение false
722 Записывает в bCursorLeftOnRight значение false
723 Записывает в bNodeDragJustStarted значение false
724 Записывает в LastDragDirection значение 0.f
726 Объявляет — SGraphPanel* GraphPanel = OwnerGraphPanelPtr.Pin().Get();
727 Вызывает ensure(GraphPanel)
729 Вызывает GraphPanel->Invalidate(EInvalidateWidgetReason::Layout)
731 Объявляет — FVector2D NewScreenSpacePosition;
732 Объявляет — int32 DraggedNodeIndex;
733 Объявляет — int32 DroppedNodeIndex;
735 Вызывает TrackWidgetPtr->OnEndNodeDrag(NewScreenSpacePosition, DraggedNodeIndex, DroppedNodeIndex)
737 Вызывает FSlateApplication::Get().GetPlatformCursor()->SetType(EMouseCursor::Default)
738 Вызывает FSlateApplication::Get().SetCursorPos( NewScreenSpacePosition )
740 Если (bDoDrop)
742   Если (UDataprepAsset* DataprepAsset = GetDataprepAsset())
744     Объявляет — TSharedPtr<SDataprepGraphBaseActionNode> DraggedNode = ActionNodes[DraggedNodeIndex];
745     Объявляет — FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
746     Объявляет — const bool bCopyRequested = (ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown()) && !DraggedNode->IsActionGroup();
748     Объявляет — FScopedTransaction Transaction( bCopyRequested ? LOCTEXT("DataprepGraphTrackNode_OnDropCopy", "Add/Insert action") : LOCTEXT("OnDropMove", "Move action") );
749     Объявляет — bool bTransactionSuccessful = false;
751     Если (!DraggedNode->IsActionGroup())
753       Если (bCopyRequested)
755         Если (DroppedNodeIndex >= DataprepAsset->GetActionCount())
757           Записывает в bTransactionSuccessful значение DataprepAsset->AddAction(DraggedNode->GetDataprepAction()) != INDEX_NONE
759         Иначе
761           Объявляет — const int32 NewActionIndex = GetActionIndex(DroppedNodeIndex);
762           Записывает в bTransactionSuccessful значение DataprepAsset->InsertAction(DraggedNode->GetDataprepAction(), NewActionIndex)
765       Иначе
765         Если ( DroppedNodeIndex != DraggedNodeIndex)
767           Объявляет — const int32 DraggedActionIndex = GetActionIndex(DraggedNodeIndex);
769           Объявляет — int32 DroppedActionIndex = DraggedActionIndex;
770           Если (DroppedNodeIndex > DraggedNodeIndex)
772             Цикл — for (int32 NodeIndex = DraggedNodeIndex + 1; NodeIndex <= DroppedNodeIndex; ++NodeIndex)
774               Обновляет DroppedActionIndex операцией += с GetNumActions(NodeIndex)
777           Иначе
779             Записывает в DroppedActionIndex значение GetActionIndex(DroppedNodeIndex)
782           Записывает в bTransactionSuccessful значение DataprepAsset->MoveAction(DraggedActionIndex, DroppedActionIndex)
784         Иначе
786           Вызывает RefreshLayout()
789     Иначе
789       Если ( DroppedNodeIndex != DraggedNodeIndex )
792         Объявляет — const int32 FirstDraggedActionIndex = GetActionIndex(DraggedNodeIndex);
793         Объявляет — const int32 FirstDroppedActionIndex = GetActionIndex(DroppedNodeIndex);
794         Объявляет — const int32 NumActions = GetNumActions(DraggedNodeIndex);
795         Объявляет — int32 Offset;
797         Если (FirstDroppedActionIndex < FirstDraggedActionIndex)
799           Записывает в Offset значение FirstDroppedActionIndex - FirstDraggedActionIndex
801         Иначе
803           Записывает в Offset значение FirstDroppedActionIndex - (FirstDraggedActionIndex + NumActions - 1)
806         Записывает в bTransactionSuccessful значение DataprepAsset->MoveActions(FirstDraggedActionIndex, NumActions, Offset)
808       Иначе
810         Вызывает RefreshLayout()
813     Если (!bTransactionSuccessful)
815       Вызывает Transaction.Cancel()
819 Иначе
821   Вызывает RefreshLayout()
```

<a id="sym-189686"></a>

## SDataprepGraphTrackNode::OnNodeDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 825 · function

```
bool SDataprepGraphTrackNode::OnNodeDragged(TSharedPtr<SDataprepGraphBaseActionNode> & ActionNodePtr,const FVector2D & DragScreenSpacePosition,const FVector2D & InScreenSpaceDelta)
```

AST · строки 825–959

```
827 Вызывает ensure(bNodeDragging)
828 Вызывает ensure(ActionNodePtr.IsValid())
831 Если (bNodeDragJustStarted && InScreenSpaceDelta.X == 0.f)
833   Возвращает TrackWidgetPtr->bMouseInScope
836 Если (InScreenSpaceDelta.X != 0.f)
838   Записывает в LastDragDirection значение FMath::Sign(InScreenSpaceDelta.X)
841 Записывает в bNodeDragJustStarted значение false
842 Записывает в LastSetCursorPosition значение TrackWidgetPtr->GetAbsoluteSoftwareCursorPosition()
844 Объявляет — FVector2D ScreenSpaceDelta = InScreenSpaceDelta;
847 Если (bSkipNextDragUpdate)
849   Объявляет — const FVector2D PreviousCursorPosition = DragScreenSpacePosition + ScreenSpaceDelta;
850   Если (PreviousCursorPosition.Equals(LastSetCursorPosition, 0.9f) || DragScreenSpacePosition.Equals(LastSetCursorPosition, 0.9f))
852     Возвращает TrackWidgetPtr->bMouseInScope
855   Записывает в bSkipNextDragUpdate значение false
858 Объявляет — TSharedPtr<SGraphPanel> GraphPanel = GetOwnerPanel();
859 Объявляет — const FGeometry& PanelGeometry = GraphPanel->GetTickSpaceGeometry();
860 Объявляет — const FVector2D PanelSize = PanelGeometry.GetLocalSize();
863 Объявляет — const float PanelMinX = PanelGeometry.AbsolutePosition.X;
864 Объявляет — const float PanelMaxX = PanelMinX + PanelSize.X;
866 Если (DragScreenSpacePosition.X < PanelMinX || DragScreenSpacePosition.X > PanelMaxX)
868   Если (TrackWidgetPtr->bMouseInScope)
870     Записывает в TrackWidgetPtr->bMouseInScope значение false
871     Записывает в bCursorLeftOnLeft значение DragScreenSpacePosition.X < PanelMinX
872     Записывает в bCursorLeftOnRight значение DragScreenSpacePosition.X > PanelMaxX
874     Объявляет — TSharedPtr<FSlateUser> SlateUser = FSlateApplication::Get().GetCursorUser();
876     Вызывает SlateUser->SetCursorVisibility(true)
877     Вызывает SlateUser->SetCursorPosition(FVector2D(DragScreenSpacePosition.X, LastSetCursorPosition.Y))
880   Возвращает TrackWidgetPtr->bMouseInScope
883 Объявляет — const FGeometry& TrackGeometry = TrackWidgetPtr->GetTickSpaceGeometry();
884 Объявляет — FVector2D DragTrackPosition = TrackGeometry.AbsoluteToLocal(DragScreenSpacePosition);
885 Объявляет — FVector2D SoftwareCursorPos = TrackWidgetPtr->GetSoftwareCursorPosition();
888 Записывает в TrackWidgetPtr->bMouseInScope значение true
891 Если (bCursorLeftOnLeft || bCursorLeftOnRight)
893   Объявляет — const bool bStillOutOfScope = (bCursorLeftOnLeft && DragTrackPosition.X < SoftwareCursorPos.X) || (bCursorLeftOnRight && DragTrackPosition.X > SoftwareCursorPos.X);
897   Если (bStillOutOfScope)
899     Возвращает TrackWidgetPtr->bMouseInScope
903   Записывает в ScreenSpaceDelta.X значение bCursorLeftOnLeft ? DragTrackPosition.X + ScreenSpaceDelta.X - SoftwareCursorPos.X : DragTrackPosition.X - SoftwareCursorPos.X
905   Записывает в bCursorLeftOnLeft значение false
906   Записывает в bCursorLeftOnRight значение false
909 Объявляет — const float ZoomAmount = GraphPanel->GetZoomAmount();
910 Объявляет — const FVector2D TrackSize = TrackWidgetPtr->GetWorkingSize() * ZoomAmount;
911 Объявляет — float PanAmount = 0.f;
913 Объявляет — DragCallback LocalComputePanAmount = [this, GraphPanel, ZoomAmount, TrackSize, PanelSize, DragTrackPosition, &TrackGeometry, &PanAmount](const FVector2D& SlotRange, float Delta) -> float { if(TrackSize.X > PanelSize.X) { const float MaxPanSpeed = /*ZoomAmount < 1.f ? 10.f : */10.f / ZoomAmount ; FVector2D ScreenSpacePosition = TrackGeometry.LocalToAbsolute(FVector2D(SlotRange.X, DragTrackPosition.Y)); PanAmount = this->ComputePanAmount(ScreenSpacePosition, MaxPanSpeed).X; ScreenSpacePosition = TrackGeometry.LocalToAbsolute(FVector2D(SlotRange.Y, DragTrackPosition.Y)); PanAmount += this->ComputePanAmount(ScreenSpacePosition, MaxPanSpeed).X; // Adjust pan amount to boundaries of the track widget const float CurrentViewOffsetX = GraphPanel->GetViewOffset().X * ZoomAmount; const float NewViewOffsetX = (GraphPanel->GetViewOffset().X + PanAmount) * ZoomAmount; if(NewViewOffsetX < 0.f) { PanAmount = -GraphPanel->GetViewOffset().X; } else if(NewViewOffsetX + PanelSize.X > TrackSize.X) { PanAmount = (TrackSize.X - (CurrentViewOffsetX + PanelSize.X)) / ZoomAmount; if(PanAmount < 0.f) { PanAmount = 0.f; } } // Preventing panning from going at the opposite of current mouse move if(PanAmount * LastDragDirection < 0.f) { PanAmount = 0.f; } } return PanAmount; };
950 Вызывает TrackWidgetPtr->OnNodeDragged(ScreenSpaceDelta.X / ZoomAmount, LocalComputePanAmount)
952 Если (PanAmount != 0.f)
954   Записывает в bSkipRefreshLayout значение true
955   Вызывает GraphPanel->RestoreViewSettings(GraphPanel->GetViewOffset() + (FVector2D(PanAmount,0.f) / ZoomAmount), ZoomAmount)
958 Возвращает true
```

<a id="sym-189687"></a>

## SDataprepGraphTrackNode::OnNodeDragged::__anon7cb3ecb80202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 914 · function

```
float SDataprepGraphTrackNode::OnNodeDragged::__anon7cb3ecb80202(const FVector2D& SlotRange, float Delta)
```

Лямбда AST · строки 914–948

```
913 Захват лямбды — [this, GraphPanel, ZoomAmount, TrackSize, PanelSize, DragTrackPosition, &TrackGeometry, &PanAmount]
915 Если (TrackSize.X > PanelSize.X)
917   Объявляет — const float MaxPanSpeed = /*ZoomAmount < 1.f ? 10.f : */10.f / ZoomAmount ;
918   Объявляет — FVector2D ScreenSpacePosition = TrackGeometry.LocalToAbsolute(FVector2D(SlotRange.X, DragTrackPosition.Y));
919   Записывает в PanAmount значение this->ComputePanAmount(ScreenSpacePosition, MaxPanSpeed).X
921   Записывает в ScreenSpacePosition значение TrackGeometry.LocalToAbsolute(FVector2D(SlotRange.Y, DragTrackPosition.Y))
922   Обновляет PanAmount операцией += с this->ComputePanAmount(ScreenSpacePosition, MaxPanSpeed).X
925   Объявляет — const float CurrentViewOffsetX = GraphPanel->GetViewOffset().X * ZoomAmount;
926   Объявляет — const float NewViewOffsetX = (GraphPanel->GetViewOffset().X + PanAmount) * ZoomAmount;
927   Если (NewViewOffsetX < 0.f)
929     Записывает в PanAmount значение -GraphPanel->GetViewOffset().X
931   Иначе
931     Если (NewViewOffsetX + PanelSize.X > TrackSize.X)
933       Записывает в PanAmount значение (TrackSize.X - (CurrentViewOffsetX + PanelSize.X)) / ZoomAmount
934       Если (PanAmount < 0.f)
936         Записывает в PanAmount значение 0.f
941   Если (PanAmount * LastDragDirection < 0.f)
943     Записывает в PanAmount значение 0.f
947 Возвращает PanAmount
```

<a id="sym-189688"></a>

## SDataprepGraphTrackNode::OnControlKeyChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 961 · function

```
void SDataprepGraphTrackNode::OnControlKeyChanged(bool bControlKeyDown)
```

AST · строки 961–974

```
963 Если (bNodeDragging)
965   Объявляет — FVector2D NewScreenSpacePosition;
966   Вызывает TrackWidgetPtr->OnControlKeyDown(bControlKeyDown, NewScreenSpacePosition)
968   Если (!bControlKeyDown && NewScreenSpacePosition != FVector2D::ZeroVector)
970     Записывает в bSkipNextDragUpdate значение true
971     Вызывает FSlateApplication::Get().SetCursorPos( NewScreenSpacePosition )
```

<a id="sym-189689"></a>

## SDataprepGraphTrackNode::ComputePanAmount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 976 · function

```
FVector2D SDataprepGraphTrackNode::ComputePanAmount(const FVector2D & InScreenSpacePosition,float MaxPanSpeed)
```

AST · строки 976–1018

```
981 Объявляет — FVector2D PanAmount(FVector2D::ZeroVector);
983 Если (SGraphPanel* GraphPanel = OwnerGraphPanelPtr.Pin().Get())
986   Объявляет — constexpr float EdgePanSpeedCoefficient = 2.f;
987   Объявляет — constexpr float EdgePanSpeedPower = 0.6f;
990   Объявляет — constexpr float EdgePanForgivenessZone = 30.0f;
993   Объявляет — const FGeometry& PanelGeometry = GraphPanel->GetTickSpaceGeometry();
994   Объявляет — const FVector2D PanelPosition = PanelGeometry.AbsoluteToLocal( InScreenSpacePosition );
995   Объявляет — const FVector2D PanelSize = PanelGeometry.GetLocalSize();
996   Объявляет — const float ZoomAmount = GraphPanel->GetZoomAmount();
998   Если ( PanelPosition.X <= EdgePanForgivenessZone )
1000     Записывает в PanAmount.X значение FMath::Max( -MaxPanSpeed, EdgePanSpeedCoefficient * -FMath::Pow(EdgePanForgivenessZone - PanelPosition.X, EdgePanSpeedPower) )
1002   Иначе
1002     Если ( PanelPosition.X >= PanelSize.X - EdgePanForgivenessZone )
1004       Записывает в PanAmount.X значение FMath::Min( MaxPanSpeed, EdgePanSpeedCoefficient * FMath::Pow(PanelPosition.X - PanelSize.X + EdgePanForgivenessZone, EdgePanSpeedPower) )
1007   Если ( PanelPosition.Y <= EdgePanForgivenessZone )
1009     Записывает в PanAmount.Y значение FMath::Max( -MaxPanSpeed, EdgePanSpeedCoefficient * -FMath::Pow(EdgePanForgivenessZone - PanelPosition.Y, EdgePanSpeedPower) )
1011   Иначе
1011     Если ( PanelPosition.Y >= PanelSize.Y - EdgePanForgivenessZone )
1013       Записывает в PanAmount.Y значение FMath::Min( MaxPanSpeed, EdgePanSpeedCoefficient * FMath::Pow(PanelPosition.Y - PanelSize.Y + EdgePanForgivenessZone, EdgePanSpeedPower) )
1017 Возвращает PanAmount
```

<a id="sym-189690"></a>

## SDataprepGraphTrackNode::RequestViewportPan

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1020 · function

```
void SDataprepGraphTrackNode::RequestViewportPan(const FVector2D & InScreenSpacePosition)
```

AST · строки 1020–1034

```
1022 Если (SGraphPanel* GraphPanel = OwnerGraphPanelPtr.Pin().Get())
1024   Объявляет — FVector2D PanAmount = ComputePanAmount(InScreenSpacePosition);
1026   Если (PanAmount != FVector2D::ZeroVector)
1028     Объявляет — const float ZoomAmount = GraphPanel->GetZoomAmount();
1030     Записывает в bSkipRefreshLayout значение true
1031     Вызывает GraphPanel->RestoreViewSettings(GraphPanel->GetViewOffset() + (PanAmount / ZoomAmount), ZoomAmount)
```

<a id="sym-189691"></a>

## SDataprepGraphTrackNode::RequestRename

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1036 · function

```
void SDataprepGraphTrackNode::RequestRename(const UEdGraphNode * Node)
```

AST · строки 1036–1076

```
1038 Если (SGraphPanel* GraphPanel = OwnerGraphPanelPtr.Pin().Get())
1040   Объявляет — int32 NodeIndex = INDEX_NONE;
1042   Если (const UDataprepGraphActionNode* ActionEdNode = Cast<UDataprepGraphActionNode>(Node))
1044     Записывает в NodeIndex значение ActionEdNode->GetExecutionOrder()
1046   Иначе
1046     Если (const UDataprepGraphActionGroupNode* ActionGroupEdNode = Cast<UDataprepGraphActionGroupNode>(Node))
1048       Записывает в NodeIndex значение ActionGroupEdNode->GetExecutionOrder()
1051   Если (ActionNodes.IsValidIndex(NodeIndex))
1053     Объявляет — TSharedPtr<SDataprepGraphBaseActionNode>& ActionNode = ActionNodes[NodeIndex];
1055     Если (ActionNode.IsValid() && !GraphPanel->HasMouseCapture())
1057       Объявляет — FSlateRect TitleRect = ActionNode->GetTitleRect();
1058       Объявляет — const FVector2D TopLeft = FVector2D( TitleRect.Left, TitleRect.Top );
1059       Объявляет — const FVector2D BottomRight = FVector2D( TitleRect.Right, TitleRect.Bottom );
1061       Объявляет — bool bTitleVisible = GraphPanel->IsRectVisible( TopLeft, BottomRight );
1062       Если ( !bTitleVisible )
1064         Записывает в bTitleVisible значение GraphPanel->JumpToRect( TopLeft, BottomRight )
1067       Если ( bTitleVisible )
1069         Вызывает ActionNode->RequestRename()
1071         Вызывает ActionNode->ApplyRename()
```

<a id="sym-189692"></a>

## SDataprepGraphTrackNode::UpdateProxyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1078 · function

```
void SDataprepGraphTrackNode::UpdateProxyNode(TSharedRef<SDataprepGraphBaseActionNode> ActioNodePtr,const FVector2D & ScreenSpacePosition)
```

AST · строки 1078–1086

```
1080 Если (SGraphPanel* GraphPanel = OwnerGraphPanelPtr.Pin().Get())
1082   Объявляет — FVector2D PanelPosition = GraphPanel->GetTickSpaceGeometry().AbsoluteToLocal(ScreenSpacePosition);
1083   Объявляет — FVector2D GraphPosition = PanelPosition / GraphPanel->GetZoomAmount() + GraphPanel->GetViewOffset();
1084   Вызывает ActioNodePtr->UpdateProxyNode(GraphPosition)
```

<a id="sym-189693"></a>

## SDataprepGraphTrackNode::GetActionIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1088 · function

```
int32 SDataprepGraphTrackNode::GetActionIndex(int32 InNodeIndex) const
```

AST · строки 1088–1098

```
1090 Объявляет — int32 ActionIndex = 0;
1092 Цикл — for (int32 NodeIndex = 0; NodeIndex < InNodeIndex; ++NodeIndex)
1094   Обновляет ActionIndex операцией += с GetNumActions(NodeIndex)
1097 Возвращает ActionIndex
```

<a id="sym-189694"></a>

## SDataprepGraphTrackNode::GetNumActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1100 · function

```
int32 SDataprepGraphTrackNode::GetNumActions(int32 InNodeIndex) const
```

AST · строки 1100–1121

```
1102 Если (InNodeIndex >= ActionNodes.Num())
1104   Возвращает 0
1107 Объявляет — TSharedPtr<SDataprepGraphBaseActionNode> NodePtr = ActionNodes[InNodeIndex];
1108 Если (SDataprepGraphBaseActionNode* Node = NodePtr.Get())
1110   Если (Node->IsActionGroup())
1112     Возвращает static_cast<SDataprepGraphActionGroupNode*>(Node)->GetNumActions()
1114   Иначе
1116     Возвращает Node->GetDataprepAction() != nullptr ? 1 : 0
1120 Возвращает 0
```

<a id="sym-189695"></a>

## SDataprepGraphTrackWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1123 · function

```
void SDataprepGraphTrackWidget::Construct(const FArguments & InArgs,TSharedPtr<SDataprepGraphTrackNode> InTrackNode)
```

AST · строки 1123–1345

```
1125 Записывает в TrackNodePtr значение InTrackNode
1126 Вызывает ensure(TrackNodePtr.IsValid())
1127 Записывает в bMouseInScope значение false
1129 Вызывает SConstraintCanvas::Construct( SConstraintCanvas::FArguments())
1131 Вызывает CreateHelperWidgets()
1133 Объявляет — const FLinearColor TrackColor = FDataprepEditorStyle::GetColor( "DataprepAction.BackgroundColor" );
1135 Операция — AddSlot() .Anchors( FAnchors( 0.f, 0.f, 0.f, 0.f ) ) .Offset( FMargin(-25.f, -25.f, 0.f, 0.f) ) .AutoSize(false) .Alignment(FVector2D::ZeroVector) .ZOrder(0) .Expose(CanvasSlot) [ SNew(SColorBlock) .Color( FDataprepEditorStyle::GetColor("Dataprep.Background.Black") ) .Size( TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP( this, &SDataprepGraphTrackWidget::GetCanvasArea ) ) ) ]
1148 Операция — AddSlot() .Anchors( FAnchors( 0.f, 0.f, 0.f, 0.f ) ) .Offset( FMargin(InterSlotSpacing + 3.f, LineTopPadding - 2.f, 0.f, 0.f) ) .AutoSize(true) .Alignment(FVector2D::ZeroVector) .ZOrder(0) .Expose(LineSlot) [ SNew(SColorBlock) .Color( TrackColor ) .Size( TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP( this, &SDataprepGraphTrackWidget::GetLineSize ) ) ) ]
1161 Операция — AddSlot() .Anchors( FAnchors( 0.f, 0.f, 1.f, 0.f ) ) .Offset( FMargin(0.f, 10.f, 0.f, 0.f) ) .AutoSize(true) .Alignment(FVector2D::ZeroVector) .ZOrder(1) [ SNew(SColorBlock) .Color(FLinearColor::Transparent) .Size( TAttribute<FVector2D>::Create(TAttribute<FVector2D>::FGetter::CreateSP( this, &SDataprepGraphTrackWidget::GetTrackArea ) ) ) ]
1173 Записывает в LastDropSlot значение INDEX_NONE
1175 Объявляет — TSharedPtr<SColorBlock> NullNode = SNew(SColorBlock) .Color( FLinearColor::Transparent ) .Size( FVector2D(SDataprepGraphActionNode::DefaultWidth, TrackDesiredHeight) );
1179 Объявляет — const FVector2D DefaultNodeSize(SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultHeight);
1181 Записывает в CanvasOffset значение FMargin(FVector4(FVector2D::ZeroVector, DefaultNodeSize))
1183 Объявляет — const float NodeTopPadding = LineTopPadding + NodeTopOffset;
1184 Объявляет — const float TrackSlotTopPadding = LineTopPadding + TrackSlotTopOffset;
1186 Объявляет — UDataprepAsset* DataprepAsset = InTrackNode->GetDataprepAsset();
1187 Записывает в SlotCount значение DataprepAsset ? InTrackNode->ActionNodes.Num() : 0
1189 Вызывает DropSlots.Reserve(SlotCount + 2)
1190 Вызывает ActionSlots.Reserve(SlotCount + 1)
1191 Вызывает TrackSlots.Reserve(SlotCount + 2)
1192 Вызывает ActionNodes.Reserve(SlotCount)
1194 Объявляет — float LeftOffset = 0.f;
1195 Если (DataprepAsset)
1197   Объявляет — TArray<TSharedPtr<SDataprepGraphBaseActionNode>>& InActionNodes = InTrackNode->ActionNodes;
1199   Цикл — for(int32 Index = 0; Index < SlotCount; ++Index)
1203     Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1204     Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset, NodeTopPadding + 5.f, InterSlotSpacing, TrackDesiredHeight ) ) .Alignment(FVector2D::ZeroVector) .ZOrder(2) .Expose(Slot) [ DropFiller.ToSharedRef() ]
1213     Вызывает DropSlots.Add( Slot )
1215     Обновляет LeftOffset операцией += с InterSlotSpacing
1217     Объявляет — const FVector2D Size = DefaultNodeSize;
1221     Объявляет — TSharedRef<SWidget>& ActionNode = ActionNodes.Add_GetRef(InActionNodes[Index].IsValid() ? InActionNodes[Index]->AsShared() : NullNode->AsShared());
1223     Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1224     Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset, NodeTopPadding, Size.X, Size.Y ) ) .Alignment(FVector2D::ZeroVector) .AutoSize(true) .ZOrder(2) .Expose(Slot) [ ActionNode ]
1234     Вызывает ActionSlots.Add( Slot )
1239     Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1240     Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset + SDataprepGraphActionNode::DefaultWidth * 0.5f + 16.f, TrackSlotTopPadding, 32, 32 ) ) .Alignment(FVector2D::ZeroVector) .AutoSize(true) .ZOrder(2) .Expose(Slot) [ TrackSlotRegular.ToSharedRef() ]
1250     Вызывает TrackSlots.Add( Slot )
1252     Обновляет LeftOffset операцией += с Size.X
1254     Записывает в CanvasOffset.Bottom значение CanvasOffset.Bottom < Size.Y ? Size.Y : CanvasOffset.Bottom
1257 Иначе
1259   Записывает в SlotCount значение 0
1264 Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1265 Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset, NodeTopPadding + 5.f, InterSlotSpacing, TrackDesiredHeight ) ) .Alignment(FVector2D::ZeroVector) .ZOrder(2) .Expose(Slot) [ SNullWidget::NullWidget ]
1274 Вызывает DropSlots.Add( Slot )
1275 Обновляет LeftOffset операцией += с InterSlotSpacing
1280 Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1281 Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset, TrackDesiredHeight, SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultWidth ) ) .Alignment(FVector2D::ZeroVector) .AutoSize(true) .ZOrder(2) .Expose(Slot) [ SNullWidget::NullWidget ]
1291 Вызывает ActionSlots.Add( Slot )
1296 Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1297 Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset + SDataprepGraphActionNode::DefaultWidth * 0.5f + 16.f, TrackSlotTopPadding, 32, 32 ) ) .Alignment(FVector2D::ZeroVector) .AutoSize(true) .ZOrder(2) .Expose(Slot) [ SNullWidget::NullWidget ]
1307 Вызывает TrackSlots.Add( Slot )
1309 Обновляет LeftOffset операцией += с SDataprepGraphActionNode::DefaultWidth
1313 Объявляет — SConstraintCanvas::FSlot* Slot = nullptr;
1314 Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset, NodeTopPadding + 5.f, InterSlotSpacing, TrackDesiredHeight ) ) .Alignment(FVector2D::ZeroVector) .ZOrder(2) .Expose(Slot) [ SNullWidget::NullWidget ]
1323 Вызывает DropSlots.Add( Slot )
1324 Обновляет LeftOffset операцией += с InterSlotSpacing
1328 Операция — AddSlot() .Anchors( FAnchors( 0., 0.f, 0.f, 0.f ) ) .Offset( FMargin(LeftOffset, 0.f, SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultWidth ) ) .Alignment(FVector2D::ZeroVector) .AutoSize(true) .ZOrder(3) .Expose(DragSlot) [ SNullWidget::NullWidget ]
1339 Записывает в WorkingSize значение FVector2D::ZeroVector
1340 Записывает в CanvasOffset.Right значение LeftOffset
1342 Записывает в IndexHovered значение INDEX_NONE
1343 Записывает в IndexDragged значение INDEX_NONE
1344 Записывает в DragIndicatorIndex значение INDEX_NONE
```

<a id="sym-189696"></a>

## SDataprepGraphTrackWidget::CreateHelperWidgets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1347 · function

```
void SDataprepGraphTrackWidget::CreateHelperWidgets()
```

AST · строки 1347–1407

```
1349 Объявляет — const FLinearColor TrackColor = FDataprepEditorStyle::GetColor( "DataprepAction.BackgroundColor" );
1350 Объявляет — const FLinearColor DragAndDropColor = FDataprepEditorStyle::GetColor( "DataprepAction.DragAndDrop" );
1352 Записывает в DropIndicator значение SNew(SBorder) .BorderBackgroundColor( DragAndDropColor ) .BorderImage(FAppStyle::GetBrush("Graph.StateNode.Body")) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SBox) .HeightOverride(TrackDesiredHeight - 2.f) .WidthOverride(InterSlotSpacing - 2.f) ]
1362 Записывает в DropFiller значение SNew(SColorBlock) .Color(FLinearColor::Transparent) .Size( FVector2D(InterSlotSpacing, TrackDesiredHeight) )
1366 Записывает в TrackSlotRegular значение SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SBox) .WidthOverride(22.f) .HeightOverride(22.f) ] +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SImage) .ColorAndOpacity(TrackColor) .Image(FDataprepEditorStyle::GetBrush( "DataprepEditor.TrackNode.Slot" )) ]
1386 Записывает в TrackSlotDrop значение SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SBox) .WidthOverride(22.f) .HeightOverride(22.f) ] +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.f) [ SNew(SImage) .ColorAndOpacity(DragAndDropColor) .Image(FDataprepEditorStyle::GetBrush( "DataprepEditor.TrackNode.Slot" )) ]
1406 Записывает в DummyAction значение SNew(SDataprepEmptyActionNode)
```

<a id="sym-189697"></a>

## SDataprepGraphTrackWidget::GetHoveredActionNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1409 · function

```
int32 SDataprepGraphTrackWidget::GetHoveredActionNode(float LeftCorner,float Width)
```

AST · строки 1409–1426

```
1411 Объявляет — const float CenterAbscissa = LeftCorner + Width * 0.5f;
1414 Цикл — for(int32 Index = 0; Index < SlotCount; ++Index)
1416   Объявляет — const FMargin SlotOffset = DropSlots[Index]->GetOffset();
1417   Объявляет — const float RelativeAbscissa = CenterAbscissa - (SlotOffset.Left + SlotOffset.Right);
1418   Объявляет — const float ActionSlotWidth = ActionSlots[Index]->GetOffset().Right;
1419   Если (RelativeAbscissa > -SlotOffset.Right && RelativeAbscissa <= ActionSlotWidth)
1421     Возвращает Index
1425 Возвращает SlotCount - 1
```

<a id="sym-189698"></a>

## SDataprepGraphTrackWidget::OnActionsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1428 · function

```
void SDataprepGraphTrackWidget::OnActionsOrderChanged(const TArray<TSharedPtr<SDataprepGraphBaseActionNode>> & InActionNodes)
```

AST · строки 1428–1438

```
1430 Вызывает ensure(InActionNodes.Num() == ActionNodes.Num())
1432 Цикл — for(int32 Index = 0; Index < ActionNodes.Num(); ++Index)
1434   Записывает в ActionNodes[Index] значение InActionNodes[Index]->AsShared()
1437 Вызывает RefreshLayout()
```

<a id="sym-189699"></a>

## SDataprepGraphTrackWidget::RefreshLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1440 · function

```
void SDataprepGraphTrackWidget::RefreshLayout()
```

AST · строки 1440–1486

```
1442 Объявляет — const float NodeTopPadding = LineTopPadding + NodeTopOffset;
1444 Записывает в LineSize значение FVector2D::ZeroVector
1445 Записывает в WorkingSize значение FVector2D(SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultHeight)
1446 Объявляет — FMargin DropSlotOffset = DropSlots[0]->GetOffset();
1448 Объявляет — float MaxWidth = SDataprepGraphActionNode::DefaultWidth;
1450 Цикл — for(int32 Index = 0; Index < SlotCount; ++Index)
1453   Объявляет — const FVector2D LocalNodePosition(DropSlotOffset.Left + InterSlotSpacing, NodeTopPadding);
1454   Объявляет — const FVector2D AbsoluteNodePosition = GetTickSpaceGeometry().LocalToAbsolute(LocalNodePosition);
1455   Вызывает TrackNodePtr.Pin()->UpdateProxyNode(StaticCastSharedRef<SDataprepGraphBaseActionNode>(ActionNodes[Index]), AbsoluteNodePosition)
1457   Объявляет — const FVector2D Size = UpdateActionSlot(DropSlotOffset, Index, ActionNodes[Index]);
1459   Если (WorkingSize.Y < Size.Y)
1461     Записывает в WorkingSize.Y значение Size.Y
1464   Если (MaxWidth < Size.X)
1466     Записывает в MaxWidth значение Size.X
1470 Вызывает DropSlots[SlotCount]->SetOffset(DropSlotOffset)
1471 Вызывает DropSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1472 Обновляет DropSlotOffset.Left операцией += с InterSlotSpacing
1474 Вызывает ActionSlots[SlotCount]->SetOffset( FMargin(DropSlotOffset.Left, NodeTopPadding, 0., 0.))
1475 Вызывает ActionSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1477 Вызывает TrackSlots[SlotCount]->SetOffset( FMargin(DropSlotOffset.Left + SDataprepGraphActionNode::DefaultWidth * 0.5f - 11.f, LineTopPadding + TrackSlotTopOffset, 22, 22))
1478 Вызывает TrackSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1480 Записывает в WorkingSize.X значение DropSlotOffset.Left + SDataprepGraphActionNode::DefaultWidth + InterSlotSpacing
1481 Обновляет WorkingSize.Y операцией += с NodeTopPadding
1483 Вызывает UpdateLine(SlotCount-1)
1485 Вызывает Invalidate(EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-189700"></a>

## SDataprepGraphTrackWidget::UpdateLayoutOnDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1488 · function

```
void SDataprepGraphTrackWidget::UpdateLayoutOnDrag()
```

AST · строки 1488–1586

```
1490 Объявляет — FMargin SlotOffset = DropSlots[0]->GetOffset();
1492 Если (bIsCopying)
1494   Цикл — for(int32 Index = 0; Index < IndexHovered; ++Index)
1496     Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index])
1499   Вызывает UpdateActionSlot(SlotOffset, IndexHovered, DragSlot->GetWidget(), true)
1501   Цикл — for(int32 Index = IndexHovered + 1; Index < SlotCount; ++Index)
1503     Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index-1])
1506 Иначе
1506   Если (IndexHovered < IndexDragged)
1508     Цикл — for(int32 Index = 0; Index < IndexHovered; ++Index)
1510       Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index])
1513     Вызывает UpdateActionSlot(SlotOffset, IndexHovered, DragSlot->GetWidget(), true)
1515     Цикл — for(int32 Index = IndexHovered + 1; Index <= IndexDragged; ++Index)
1517       Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index-1])
1520     Цикл — for(int32 Index = IndexDragged+1; Index < SlotCount; ++Index)
1522       Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index])
1525   Иначе
1527     Цикл — for(int32 Index = 0; Index < IndexDragged; ++Index)
1529       Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index])
1532     Цикл — for(int32 Index = IndexDragged; Index < IndexHovered; ++Index)
1534       Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index+1])
1537     Вызывает UpdateActionSlot(SlotOffset, IndexHovered, DragSlot->GetWidget(), true)
1539     Цикл — for(int32 Index = IndexHovered + 1; Index < SlotCount; ++Index)
1541       Вызывает UpdateActionSlot(SlotOffset, Index, ActionNodes[Index])
1545 Объявляет — const FMargin DragSlotOffset = DragSlot->GetOffset();
1546 Объявляет — const FMargin HoveredDropSlotOffset = DropSlots[IndexHovered]->GetOffset();
1548 Если (IndexHovered > 0 && DragSlotOffset.Left < HoveredDropSlotOffset.Left)
1550   Объявляет — SConstraintCanvas::FSlot* OverlappedSlot = ActionSlots[IndexHovered-1];
1551   Объявляет — FMargin OverlappedSlotOffset = OverlappedSlot->GetOffset();
1553   Объявляет — const float OverlappedActionSlotLeft = HoveredDropSlotOffset.Left - OverlappedSlotOffset.Right;
1554   Объявляет — const float Delta = HoveredDropSlotOffset.Left - DragSlotOffset.Left;
1556   Объявляет — const float MaximalLeftOffset = HoveredDropSlotOffset.Left + HoveredDropSlotOffset.Right;
1557   Объявляет — const float NewLeftOffset = OverlappedActionSlotLeft + Delta;
1559   Если (NewLeftOffset < MaximalLeftOffset)
1561     Записывает в OverlappedSlotOffset.Left значение NewLeftOffset
1562     Вызывает OverlappedSlot->SetOffset(OverlappedSlotOffset)
1565 Иначе
1565   Если (IndexHovered < (SlotCount-1) && DragSlotOffset.Left > (HoveredDropSlotOffset.Left + HoveredDropSlotOffset.Right) )
1567     Объявляет — SConstraintCanvas::FSlot* OverlappedSlot = ActionSlots[IndexHovered+1];
1568     Объявляет — FMargin OverlappedSlotOffset = OverlappedSlot->GetOffset();
1569     Объявляет — FMargin OverlappedDropSlotOffset = DropSlots[IndexHovered+1]->GetOffset();
1571     Объявляет — const float OverlappedActionSlotLeft = OverlappedDropSlotOffset.Left + OverlappedDropSlotOffset.Right;
1572     Объявляет — const float MinimalLeftOffset = HoveredDropSlotOffset.Left + HoveredDropSlotOffset.Right;
1573     Объявляет — const float Delta = DragSlotOffset.Left - MinimalLeftOffset;
1575     Объявляет — float NewLeftOffset = OverlappedActionSlotLeft - Delta;
1576     Если (NewLeftOffset > MinimalLeftOffset)
1578       Записывает в OverlappedSlotOffset.Left значение NewLeftOffset
1579       Вызывает OverlappedSlot->SetOffset(OverlappedSlotOffset)
1583 Вызывает UpdateLine(SlotCount-1)
1585 Вызывает Invalidate(EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::Paint)
```

<a id="sym-189701"></a>

## SDataprepGraphTrackWidget::OnStartNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1588 · function

```
void SDataprepGraphTrackWidget::OnStartNodeDrag(int32 InIndexDragged)
```

AST · строки 1588–1621

```
1590 Если (!DragSlot)
1592   Вызывает ensure(false)
1593   Завершает вызов без значения
1596 Вызывает ensure(TrackNodePtr.IsValid())
1597 Вызывает ensure(ActionSlots.IsValidIndex(InIndexDragged))
1599 Записывает в IndexDragged значение InIndexDragged
1600 Записывает в IndexHovered значение InIndexDragged
1601 Записывает в DragIndicatorIndex значение INDEX_NONE
1603 Объявляет — FMargin Offset = ActionSlots[IndexDragged]->GetOffset();
1604 Вызывает DragSlot->SetOffset(Offset)
1605 Вызывает DragSlot->AttachWidget(ActionNodes[IndexDragged])
1607 Объявляет — const FVector2D LocalCursorPosition = GetTickSpaceGeometry().AbsoluteToLocal(FSlateApplication::Get().GetCursorPos());
1608 Записывает в TrackCursorOffset значение FVector2D(LocalCursorPosition.X - Offset.Left, LocalCursorPosition.Y)
1610 Записывает в AbscissaRange.X значение ActionSlots[0]->GetOffset().Left
1612 Записывает в AbscissaRange.Y значение AbscissaRange.X
1614 Объявляет — TSharedPtr<SDataprepGraphBaseActionNode> ActionNode = StaticCastSharedRef<SDataprepGraphBaseActionNode>(ActionNodes[IndexDragged]);
1616 Объявляет — const FModifierKeysState ModifierKeyState = FSlateApplication::Get().GetModifierKeys();
1617 Записывает в bIsCopying значение !((ModifierKeyState.IsControlDown() || ModifierKeyState.IsCommandDown()) && !ActionNode->IsActionGroup())
1619 Объявляет — FVector2D NewScreenSpacePosition;
1620 Вызывает OnControlKeyDown(!bIsCopying, NewScreenSpacePosition)
```

<a id="sym-189702"></a>

## SDataprepGraphTrackWidget::OnNodeDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1623 · function

```
void SDataprepGraphTrackWidget::OnNodeDragged(float DragDelta,DragCallback ComputePanAmount)
```

AST · строки 1623–1675

```
1625 Если (!DragSlot)
1627   Вызывает ensure(false)
1628   Завершает вызов без значения
1631 Объявляет — FMargin DragSlotOffset = DragSlot->GetOffset();
1633 Объявляет — const float DesiredAbscissa = DragSlotOffset.Left + DragDelta;
1635 Объявляет — bool bValidDrag = (DesiredAbscissa >= AbscissaRange.X) && (DragSlotOffset.Left < AbscissaRange.Y || DesiredAbscissa < AbscissaRange.Y);
1637 Если (bValidDrag)
1639   Объявляет — float NodeNewAbscissa = DesiredAbscissa < AbscissaRange.X ? AbscissaRange.X : (DesiredAbscissa > AbscissaRange.Y ? AbscissaRange.Y : DesiredAbscissa);
1641   Объявляет — const FVector2D DraggedSlotSize(DragSlotOffset.Left, DragSlotOffset.Left + DragSlotOffset.Right);
1642   Объявляет — const float MouseDelta = NodeNewAbscissa - DragSlotOffset.Left;
1644   Обновляет NodeNewAbscissa операцией += с ComputePanAmount(DraggedSlotSize, MouseDelta)
1647   Если (NodeNewAbscissa < AbscissaRange.X)
1649     Записывает в NodeNewAbscissa значение AbscissaRange.X
1651   Иначе
1651     Если (NodeNewAbscissa > AbscissaRange.Y)
1653       Записывает в NodeNewAbscissa значение AbscissaRange.Y
1656   Если (NodeNewAbscissa != DragSlotOffset.Left)
1658     Объявляет — TSharedPtr<SDataprepGraphBaseActionNode> DraggedActionNode = StaticCastSharedRef<SDataprepGraphBaseActionNode>(DragSlot->GetWidget());
1659     Вызывает ensure(DraggedActionNode.IsValid())
1662     Обновляет DraggedActionNode->GetNodeObj()->NodePosX операцией += с NodeNewAbscissa - DragSlotOffset.Left
1665     Записывает в DragSlotOffset.Left значение NodeNewAbscissa
1666     Вызывает DragSlot->SetOffset(DragSlotOffset)
1669     Записывает в IndexHovered значение GetHoveredActionNode(DragSlotOffset.Left, DragSlotOffset.Right)
1670     Вызывает UpdateLayoutOnDrag()
1673   Вызывает Invalidate(EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-189703"></a>

## SDataprepGraphTrackWidget::OnEndNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1677 · function

```
void SDataprepGraphTrackWidget::OnEndNodeDrag(FVector2D & OutScreenSpacePosition,int32 & OutDraggedIndex,int32 & OutDroppedIndex)
```

AST · строки 1677–1714

```
1679 Если (!DragSlot)
1681   Вызывает ensure(false)
1682   Завершает вызов без значения
1686 Записывает в OutScreenSpacePosition значение bMouseInScope ? GetAbsoluteSoftwareCursorPosition() : FSlateApplication::Get().GetCursorPos()
1687 Записывает в OutDraggedIndex значение IndexDragged
1688 Записывает в OutDroppedIndex значение IndexHovered
1690 Объявляет — TSharedPtr<SDataprepGraphBaseActionNode> ActionNode = StaticCastSharedRef<SDataprepGraphBaseActionNode>(DragSlot->GetWidget());
1691 Вызывает ensure(ActionNode.IsValid())
1694 Записывает в bIsCopying значение false
1695 Записывает в bMouseInScope значение false
1697 Записывает в SlotCount значение ActionNodes.Num()
1699 Вызывает DragSlot->SetOffset(FVector2D(-100., -10.f))
1700 Вызывает DragSlot->AttachWidget(SNullWidget::NullWidget)
1702 Вызывает DropSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1703 Вызывает ActionSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1705 Записывает в IndexDragged значение INDEX_NONE
1706 Записывает в IndexHovered значение INDEX_NONE
1708 Записывает в TrackCursorOffset значение FVector2D::ZeroVector
1711 Вызывает RefreshLayout()
1713 Вызывает Invalidate(EInvalidateWidgetReason::Layout | EInvalidateWidgetReason::ChildOrder)
```

<a id="sym-189704"></a>

## SDataprepGraphTrackWidget::UpdateDragIndicator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1716 · function

```
void SDataprepGraphTrackWidget::UpdateDragIndicator(FVector2D MousePosition)
```

AST · строки 1716–1773

```
1718 Объявляет — int32 NewDragIndicatorIndex = INDEX_NONE;
1720 Объявляет — const float LocalAbscissa = GetTickSpaceGeometry().AbsoluteToLocal(MousePosition).X - 1.f;
1721 Объявляет — FMargin SlotOffset = ActionSlots[0]->GetOffset();
1722 Объявляет — float MaxAbscissa = SlotOffset.Left + (SlotOffset.Right * 0.25f);
1724 Если (LocalAbscissa < MaxAbscissa)
1726   Записывает в NewDragIndicatorIndex значение 0
1728 Иначе
1730   Цикл — for(int32 Index = 0; Index <= SlotCount; ++Index)
1732     Записывает в SlotOffset значение ActionSlots[Index]->GetOffset()
1733     Если (LocalAbscissa < (SlotOffset.Left + SlotOffset.Right + 1.f))
1735       Записывает в NewDragIndicatorIndex значение Index
1736       Выходит из ближайшего цикла или switch — break;
1740   Если (NewDragIndicatorIndex == INDEX_NONE)
1742     Записывает в NewDragIndicatorIndex значение SlotCount
1746 Если (NewDragIndicatorIndex == DragIndicatorIndex)
1748   Завершает вызов без значения
1751 Вызывает ResetDragIndicator()
1753 Записывает в DragIndicatorIndex значение NewDragIndicatorIndex
1755 Объявляет — SConstraintCanvas::FSlot* TrackSlot = TrackSlots[SlotCount];
1757 Если (NewDragIndicatorIndex == SlotCount)
1759   Объявляет — float TrackLeftOffset = ActionSlots[SlotCount]->GetOffset().Left + (SDataprepGraphActionNode::DefaultWidth * 0.5f) - 16.f;
1761   Записывает в SlotOffset значение TrackSlots[0]->GetOffset()
1763   Вызывает TrackSlot->SetOffset(FMargin(TrackLeftOffset, SlotOffset.Top, SlotOffset.Right, SlotOffset.Bottom))
1764   Вызывает TrackSlot->AttachWidget(TrackSlotDrop.ToSharedRef())
1766   Вызывает UpdateLine(SlotCount)
1768 Иначе
1770   Вызывает TrackSlot->SetOffset(TrackSlots[DragIndicatorIndex]->GetOffset())
1771   Вызывает TrackSlot->AttachWidget(TrackSlotDrop.ToSharedRef())
```

<a id="sym-189705"></a>

## SDataprepGraphTrackWidget::OnControlKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1775 · function

```
void SDataprepGraphTrackWidget::OnControlKeyDown(bool bCtrlDown,FVector2D & OutScreenSpacePosition)
```

AST · строки 1775–1842

```
1777 Записывает в OutScreenSpacePosition значение FVector2D::ZeroVector
1779 Если (bIsCopying == bCtrlDown)
1781   Завершает вызов без значения
1784 Если (IndexDragged == INDEX_NONE)
1786   Записывает в bIsCopying значение false
1787   Завершает вызов без значения
1790 Записывает в bIsCopying значение bCtrlDown
1792 Записывает в SlotCount значение ActionNodes.Num()
1794 Объявляет — FMargin DragSlotOffset = DragSlot->GetOffset();
1795 Записывает в IndexHovered значение GetHoveredActionNode(DragSlotOffset.Left, DragSlotOffset.Right)
1797 Цикл — for(int32 Index = 0; Index < SlotCount; ++Index)
1799   Вызывает ActionSlots[SlotCount]->AttachWidget(ActionNodes[Index])
1802 Если (bIsCopying)
1804   Вызывает DropSlots[SlotCount]->AttachWidget(DropFiller.ToSharedRef())
1805   Вызывает ActionSlots[SlotCount]->AttachWidget(DummyAction.ToSharedRef())
1806   Вызывает TrackSlots[SlotCount]->AttachWidget(TrackSlotRegular.ToSharedRef())
1809   Объявляет — const FVector2D DragSize = GetNodeSize(DragSlot->GetWidget());
1810   Объявляет — const FMargin SlotOffset = TrackSlots[SlotCount]->GetOffset();
1812   Записывает в AbscissaRange.Y значение SlotOffset.Left - (DragSize.X * 0.5f) + InterSlotSpacing + 1.f
1813   Записывает в WorkingSize.X значение AbscissaRange.Y + DragSize.X + 1.f
1815   Операция — ++SlotCount
1817 Иначе
1819   Объявляет — FMargin SlotOffset = DropSlots[SlotCount - 1]->GetOffset();
1820   Записывает в AbscissaRange.Y значение SlotOffset.Left + SlotOffset.Right
1822   Записывает в WorkingSize.X значение DropSlots[SlotCount]->GetOffset().Left + SDataprepGraphActionNode::DefaultWidth + InterSlotSpacing
1824   Если (DragSlotOffset.Left > AbscissaRange.Y)
1826     Записывает в OutScreenSpacePosition значение GetAbsoluteSoftwareCursorPosition()
1828     Записывает в DragSlotOffset.Left значение AbscissaRange.Y
1829     Вызывает DragSlot->SetOffset(DragSlotOffset)
1831     Записывает в IndexHovered значение GetHoveredActionNode(DragSlotOffset.Left, DragSlotOffset.Right)
1834   Вызывает DropSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1835   Вызывает ActionSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1836   Вызывает TrackSlots[SlotCount]->AttachWidget(SNullWidget::NullWidget)
1839 Вызывает UpdateLayoutOnDrag()
1841 Вызывает Invalidate(EInvalidateWidgetReason::ChildOrder | EInvalidateWidgetReason::Layout)
```

<a id="sym-189706"></a>

## SDataprepGraphTrackWidget::GetNodeSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1844 · function

```
FVector2D SDataprepGraphTrackWidget::GetNodeSize(const TSharedRef<SWidget> & Widget) const
```

AST · строки 1844–1858

```
1846 Объявляет — FVector2D Size = Widget->GetCachedGeometry().GetLocalSize();
1848 Если (Size == FVector2D::ZeroVector)
1850   Записывает в Size значение Widget->GetDesiredSize()
1851   Если (Size == FVector2D::ZeroVector)
1853     Вызывает Size.Set(SDataprepGraphActionNode::DefaultWidth, SDataprepGraphActionNode::DefaultWidth)
1857 Возвращает Size
```

<a id="sym-189707"></a>

## SDataprepGraphTrackWidget::UpdateLine

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.cpp, строка 1860 · function

```
void SDataprepGraphTrackWidget::UpdateLine(int32 LastIndex)
```

AST · строки 1860–1875

```
1862 Записывает в LineSize значение FVector2D(0.f, 4.f)
1864 Если (SlotCount > 1)
1866   Объявляет — FMargin OffsetDiff = TrackSlots[LastIndex]->GetOffset() - TrackSlots[0]->GetOffset();
1867   Объявляет — FMargin LineOffset = LineSlot->GetOffset();
1869   Записывает в LineOffset.Left значение TrackSlots[0]->GetOffset().Left + 16.f
1870   Записывает в LineOffset.Right значение OffsetDiff.Left
1871   Записывает в LineSize.X значение OffsetDiff.Left
1873   Вызывает LineSlot->SetOffset(LineOffset)
```

<a id="sym-189708"></a>

## FDragDropActionNode::DRAG_DROP_OPERATOR_TYPE

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 28 · prototype

```
FDragDropActionNode::DRAG_DROP_OPERATOR_TYPE(FDragDropActionNode,FDragDropOperation)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-189709"></a>

## FDragDropActionNode::~FDragDropActionNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 32 · function

```
FDragDropActionNode::~FDragDropActionNode()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-189710"></a>

## FDragDropActionNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 35 · function

```
void FDragDropActionNode::OnDrop(bool bDropWasHandled,const FPointerEvent & MouseEvent)
```

Передаёт управление Impl->OnDrop с аргументами bDropWasHandled, MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает Impl->OnDrop(bDropWasHandled, MouseEvent)
```

<a id="sym-189711"></a>

## FDragDropActionNode::OnDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 36 · function

```
void FDragDropActionNode::OnDragged(const class FDragDropEvent & DragDropEvent)
```

Передаёт управление Impl->OnDragged с аргументами DragDropEvent. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает Impl->OnDragged(DragDropEvent)
```

<a id="sym-189712"></a>

## FDragDropActionNode::OnCursorQuery

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 37 · function

```
FCursorReply FDragDropActionNode::OnCursorQuery()
```

Возвращает результат Impl->OnCursorQuery без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Impl->OnCursorQuery()
```

<a id="sym-189713"></a>

## FDragDropActionNode::GetDefaultDecorator

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 38 · function

```
TSharedPtr<SWidget> FDragDropActionNode::GetDefaultDecorator() const
```

Возвращает результат Impl->GetDefaultDecorator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает Impl->GetDefaultDecorator()
```

<a id="sym-189714"></a>

## FDragDropActionNode::GetDecoratorPosition

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 39 · function

```
FVector2D FDragDropActionNode::GetDecoratorPosition() const
```

Возвращает результат Impl->GetDecoratorPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Impl->GetDecoratorPosition()
```

<a id="sym-189715"></a>

## FDragDropActionNode::SetDecoratorVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 40 · function

```
void FDragDropActionNode::SetDecoratorVisibility(bool bVisible)
```

Передаёт управление Impl->SetDecoratorVisibility с аргументами bVisible. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает Impl->SetDecoratorVisibility(bVisible)
```

<a id="sym-189716"></a>

## FDragDropActionNode::IsExternalOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 41 · function

```
bool FDragDropActionNode::IsExternalOperation() const
```

Возвращает результат Impl->IsExternalOperation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Impl->IsExternalOperation()
```

<a id="sym-189717"></a>

## FDragDropActionNode::IsWindowlessOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 42 · function

```
bool FDragDropActionNode::IsWindowlessOperation() const
```

Возвращает результат Impl->IsWindowlessOperation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Impl->IsWindowlessOperation()
```

<a id="sym-189718"></a>

## SDataprepGraphTrackNode::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 56 · function

```
SDataprepGraphTrackNode::SLATE_BEGIN_ARGS(SDataprepGraphTrackNode)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-189719"></a>

## SDataprepGraphTrackNode::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 57 · prototype

```
SDataprepGraphTrackNode::SLATE_ARGUMENT(TSharedPtr<FGraphNodeFactory>,NodeFactory)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189720"></a>

## SDataprepGraphTrackNode::UpdateGraphNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 63 · prototype

```
void SDataprepGraphTrackNode::UpdateGraphNode()
```

[Разбор связанной реализации](symbols-0190.md#sym-189673)

Комментарий исходника

```
SGraphNode interface
```

<a id="sym-189721"></a>

## SDataprepGraphTrackNode::CanBeSelected

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 67 · function

```
bool SDataprepGraphTrackNode::CanBeSelected(const FVector2f &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-189722"></a>

## SDataprepGraphTrackNode::SetOwner

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 71 · prototype

```
void SDataprepGraphTrackNode::SetOwner(const TSharedRef<SGraphPanel> & OwnerPanel)
```

[Разбор связанной реализации](symbols-0190.md#sym-189682)

<a id="sym-189723"></a>

## SDataprepGraphTrackNode::MoveTo

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 72 · prototype

```
void SDataprepGraphTrackNode::MoveTo(const FVector2f & NewPosition,FNodeSet & NodeFilter,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-0190.md#sym-189677)

<a id="sym-189724"></a>

## SDataprepGraphTrackNode::GetShadowBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 73 · prototype

```
const FSlateBrush * SDataprepGraphTrackNode::GetShadowBrush(bool bSelected) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189678)

<a id="sym-189725"></a>

## SDataprepGraphTrackNode::OnDrop

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 74 · prototype

```
FReply SDataprepGraphTrackNode::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189679)

<a id="sym-189726"></a>

## SDataprepGraphTrackNode::ShouldAllowCulling

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 75 · function

```
bool SDataprepGraphTrackNode::ShouldAllowCulling() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-189727"></a>

## SDataprepGraphTrackNode::OnDragOver

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 79 · prototype

```
FReply SDataprepGraphTrackNode::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189680)

Комментарий исходника

```
SWidget interface
```

<a id="sym-189728"></a>

## SDataprepGraphTrackNode::OnDragLeave

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 80 · prototype

```
void SDataprepGraphTrackNode::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189681)

<a id="sym-189729"></a>

## SDataprepGraphTrackNode::GetDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 83 · function

```
UDataprepAsset * SDataprepGraphTrackNode::GetDataprepAsset()
```

Возвращает результат DataprepAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает DataprepAssetPtr.Get()
```

<a id="sym-189730"></a>

## SDataprepGraphTrackNode::GetDataprepAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 84 · function

```
const UDataprepAsset * SDataprepGraphTrackNode::GetDataprepAsset() const
```

Возвращает результат DataprepAssetPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает DataprepAssetPtr.Get()
```

<a id="sym-189731"></a>

## SDataprepGraphTrackNode::OnControlKeyChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 86 · prototype

```
void SDataprepGraphTrackNode::OnControlKeyChanged(bool bControlKeyDown)
```

[Разбор связанной реализации](symbols-0190.md#sym-189688)

<a id="sym-189732"></a>

## SDataprepGraphTrackNode::OnStartNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 89 · prototype

```
void SDataprepGraphTrackNode::OnStartNodeDrag(const TSharedRef<SDataprepGraphBaseActionNode> & ActionNode)
```

[Разбор связанной реализации](symbols-0190.md#sym-189684)

Комментарий исходника

```
Initiates the horizontal drag of an action node
```

<a id="sym-189733"></a>

## SDataprepGraphTrackNode::OnEndNodeDrag

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 95 · prototype

```
void SDataprepGraphTrackNode::OnEndNodeDrag(bool bDoDrop)
```

[Разбор связанной реализации](symbols-0190.md#sym-189685)

Комментарий исходника

```
Terminates the horizontal drag of an action node
@param bDoDrop Indicates if the drop must be done
```

<a id="sym-189734"></a>

## SDataprepGraphTrackNode::OnNodeDragged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 101 · prototype

```
bool SDataprepGraphTrackNode::OnNodeDragged(TSharedPtr<SDataprepGraphBaseActionNode> & ActionNodePtr,const FVector2D & DragScreenSpacePosition,const FVector2D & ScreenSpaceDelta)
```

[Разбор связанной реализации](symbols-0190.md#sym-189686)

Комментарий исходника

```
Updates the position of other action nodes based on the position of the incoming node
@return True if the action node was actually dragged
```

<a id="sym-189735"></a>

## SDataprepGraphTrackNode::OnActionsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 104 · prototype

```
void SDataprepGraphTrackNode::OnActionsOrderChanged()
```

[Разбор связанной реализации](symbols-0190.md#sym-189674)

Комментарий исходника

```
Update the execution order of the actions and call ReArrangeActionNodes
```

<a id="sym-189736"></a>

## SDataprepGraphTrackNode::RefreshLayout

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 107 · prototype

```
bool SDataprepGraphTrackNode::RefreshLayout()
```

[Разбор связанной реализации](symbols-0190.md#sym-189676)

Комментарий исходника

```
Recomputes the position of each action node
```

<a id="sym-189737"></a>

## SDataprepGraphTrackNode::Update

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 110 · prototype

```
FSlateRect SDataprepGraphTrackNode::Update()
```

[Разбор связанной реализации](symbols-0190.md#sym-189683)

Комментарий исходника

```
Recompute the boundaries of the graph based on the new size and/or the new zoom factor in graph panel
```

<a id="sym-189738"></a>

## SDataprepGraphTrackNode::RequestRename

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 113 · prototype

```
void SDataprepGraphTrackNode::RequestRename(const UEdGraphNode * Node)
```

[Разбор связанной реализации](symbols-0190.md#sym-189691)

Комментарий исходника

```
Start editing of action asset associated to input EdGraphNode
```

<a id="sym-189739"></a>

## SDataprepGraphTrackNode::RequestViewportPan

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 119 · prototype

```
void SDataprepGraphTrackNode::RequestViewportPan(const FVector2D & ScreenSpacePosition)
```

[Разбор связанной реализации](symbols-0190.md#sym-189690)

Комментарий исходника

```
Change the view position of the panel based on input screen space position
@Note: Replaces SGrpahPanel::RequestDeferredPan which perform the change one frame too early
```

<a id="sym-189740"></a>

## SDataprepGraphTrackNode::UpdateProxyNode

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 122 · prototype

```
void SDataprepGraphTrackNode::UpdateProxyNode(TSharedRef<SDataprepGraphBaseActionNode> ActioNodePtr,const FVector2D & ScreenSpacePosition)
```

[Разбор связанной реализации](symbols-0190.md#sym-189692)

Комментарий исходника

```
Helper to set the position of the graph nodes registered to the graph panel
```

<a id="sym-189741"></a>

## SDataprepGraphTrackNode::GetActionIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 128 · prototype

```
int32 SDataprepGraphTrackNode::GetActionIndex(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189693)

Комментарий исходника

```
Get action from node index, taking into account grouping
```

<a id="sym-189742"></a>

## SDataprepGraphTrackNode::GetNumActions

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 131 · prototype

```
int32 SDataprepGraphTrackNode::GetNumActions(int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189694)

Комментарий исходника

```
Get the number of actions from node index. Group nodes can have more than 1 action
```

<a id="sym-189743"></a>

## SDataprepGraphTrackNode::ComputePanAmount

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepGraphTrackNode.h, строка 134 · prototype

```
FVector2D SDataprepGraphTrackNode::ComputePanAmount(const FVector2D & ScreenSpacePosition,float MaxPanSpeed=200.f)
```

[Разбор связанной реализации](symbols-0190.md#sym-189689)

<a id="sym-189744"></a>

## SDataprepIntegerFilterUtils::PostEditChainProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 22 · function

```
void SDataprepIntegerFilterUtils::PostEditChainProperty(UDataprepIntegerFilter * Filter,FName PropertyName)
```

AST · строки 22–36

```
24 Если ( Filter )
26   Объявляет — FProperty* Property = Filter->GetClass()->FindPropertyByName( PropertyName );
27   Вызывает check( Property )
29   Объявляет — FEditPropertyChain EditChain;
30   Вызывает EditChain.AddHead( Property )
31   Вызывает EditChain.SetActivePropertyNode( Property )
32   Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
33   Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
34   Вызывает Filter->PostEditChangeChainProperty( EditChangeChainEvent )
```

<a id="sym-189745"></a>

## SDataprepIntegerFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 39 · function

```
void SDataprepIntegerFilter::Construct(const FArguments & InArgs,UDataprepIntegerFilter & InFilter)
```

AST · строки 39–94

```
41 Записывает в Filter значение &InFilter
42 Записывает в OldEqualValue значение Filter->GetEqualValue()
44 Вызывает DataprepActionWidgetsUtils::GenerateListEntriesFromEnum< EDataprepIntegerMatchType >( IntMatchingOptions )
46 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( Filter ) )
48   Объявляет — UClass* FilterClass = InFilter.GetClass();
51   Объявляет — FName PropertyName = FName( TEXT("IntegerMatchingCriteria") );
52   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
53   Вызывает check( Property )
54   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
55   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
57   Записывает в MatchingCriteriaParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain )
61   Объявляет — FName PropertyName = FName( TEXT("EqualValue") );
62   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
63   Вызывает check( Property )
64   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
65   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
67   Записывает в EqualValueParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain )
71   Объявляет — FName PropertyName = FName(TEXT("FromValue"));
72   Объявляет — FProperty* Property = FilterClass->FindPropertyByName(PropertyName);
73   Вызывает check(Property)
74   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
75   Вызывает PropertyChain.Emplace(Property, PropertyName, INDEX_NONE)
77   Записывает в FromValueParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>(*DataprepAsset, InFilter, PropertyChain)
81   Объявляет — FName PropertyName = FName(TEXT("ToValue"));
82   Объявляет — FProperty* Property = FilterClass->FindPropertyByName(PropertyName);
83   Вызывает check(Property)
84   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
85   Вызывает PropertyChain.Emplace(Property, PropertyName, INDEX_NONE)
87   Записывает в ToValueParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>(*DataprepAsset, InFilter, PropertyChain)
90   Записывает в OnParameterizationStatusForObjectsChangedHandle значение DataprepAsset->OnParameterizedObjectsStatusChanged.AddSP( this, &SDataprepIntegerFilter::OnParameterizationStatusForObjectsChanged )
93 Вызывает UpdateVisualDisplay()
```

<a id="sym-189746"></a>

## SDataprepIntegerFilter::~SDataprepIntegerFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 96 · function

```
SDataprepIntegerFilter::~SDataprepIntegerFilter()
```

AST · строки 96–102

```
98 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( Filter ) )
100   Вызывает DataprepAsset->OnParameterizedObjectsStatusChanged.Remove( OnParameterizationStatusForObjectsChangedHandle )
```

<a id="sym-189747"></a>

## SDataprepIntegerFilter::UpdateVisualDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 104 · function

```
void SDataprepIntegerFilter::UpdateVisualDisplay()
```

AST · строки 104–286

```
106 Объявляет — TSharedPtr<SHorizontalBox> MatchingCriteriaHorizontalBox;
107 Объявляет — TSharedPtr<SHorizontalBox> EqualValueHorizontalBox;
108 Объявляет — TSharedPtr<SHorizontalBox> FromValueHorizontalBox;
109 Объявляет — TSharedPtr<SHorizontalBox> ToValueHorizontalBox;
110 Объявляет — TSharedPtr<SHorizontalBox> ToleranceHorizontalBox;
112 Операция — ChildSlot [ SNew( SBox ) .MinDesiredWidth( 400.f ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .Padding( 5.f ) [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepIntegerFilter::OnGetContextMenuForMatchingCriteria ) [ SAssignNew( MatchingCriteriaHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SAssignNew( IntMatchingCriteriaWidget, SComboBox< TSharedPtr< FListEntry > > ) .OptionsSource( &IntMatchingOptions ) .OnGenerateWidget( this, &SDataprepIntegerFilter::OnGenerateWidgetForMatchingCriteria ) .OnSelectionChanged( this, &SDataprepIntegerFilter::OnSelectedCriteriaChanged ) .OnComboBoxOpening( this, &SDataprepIntegerFilter::OnCriteriaComboBoxOpenning ) [ SNew( STextBlock ) .Text( this, &SDataprepIntegerFilter::GetSelectedCriteriaText ) .ToolTipText( this, &SDataprepIntegerFilter::GetSelectedCriteriaTooltipText ) .Justification( ETextJustify::Center ) ] ] ] ] + SHorizontalBox::Slot() .Padding( 5.f ) [ SNew( SDataprepContextMenuOverride ) .Visibility( this, &SDataprepIntegerFilter::GetSingleValueVisibility ) .OnContextMenuOpening( this, &SDataprepIntegerFilter::OnGetContextMenuForEqualValue ) [ SAssignNew( EqualValueHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SSpinBox<int> ) .Value( this, &SDataprepIntegerFilter::GetEqualValue ) .OnValueChanged( this, &SDataprepIntegerFilter::OnEqualValueChanged ) .OnValueCommitted( this, &SDataprepIntegerFilter::OnEqualValueComitted ) .Justification( ETextJustify::Center ) .MinValue( TOptional< int >() ) .MaxValue( TOptional< int >() ) .ContextMenuExtender( this, &SDataprepIntegerFilter::ExtendContextMenuForEqualValueBox ) ] ] ] + SHorizontalBox::Slot() .Padding(5.f) [ SNew(SHorizontalBox) .Visibility( this, &SDataprepIntegerFilter::GetDoubleValueVisibility ) + SHorizontalBox::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SDataprepContextMenuOverride) .OnContextMenuOpening(this, &SDataprepIntegerFilter::OnGetContextMenuForFromValue) [ SAssignNew(FromValueHorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpinBox<int>) .Justification(ETextJustify::Center) .Value(this, &SDataprepIntegerFilter::GetFromValue) .OnValueChanged(this, &SDataprepIntegerFilter::OnFromValueChanged) .OnValueCommitted(this, &SDataprepIntegerFilter::OnFromValueComitted) .MinValue(TOptional< int >()) .MaxValue(TOptional< int >()) .ContextMenuExtender( this, &SDataprepIntegerFilter::ExtendContextMenuForFromValueBox ) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AndText", "And")) .Justification(ETextJustify::Center) ] + SHorizontalBox::Slot() [ SNew(SDataprepContextMenuOverride) .OnContextMenuOpening(this, &SDataprepIntegerFilter::OnGetContextMenuForToValue) [ SAssignNew(ToValueHorizontalBox, SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpinBox<int>) .Justification(ETextJustify::Center) .Value(this, &SDataprepIntegerFilter::GetToValue) .OnValueChanged(this, &SDataprepIntegerFilter::OnToValueChanged) .OnValueCommitted(this, &SDataprepIntegerFilter::OnToValueComitted) .MinValue(TOptional< int >()) .MaxValue(TOptional< int >()) .ContextMenuExtender( this, &SDataprepIntegerFilter::ExtendContextMenuForToValueBox ) ] ] ] ] ] ] ] ]
227 Если ( MatchingCriteriaParameterizationActionData && MatchingCriteriaParameterizationActionData->IsValid() )
229   Если ( MatchingCriteriaParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, MatchingCriteriaParameterizationActionData->PropertyChain ) )
231     Операция — MatchingCriteriaHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, MatchingCriteriaParameterizationActionData->DataprepAsset, Filter, MatchingCriteriaParameterizationActionData->PropertyChain ) ]
242 Если ( EqualValueParameterizationActionData && EqualValueParameterizationActionData->IsValid() )
244   Если ( EqualValueParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, EqualValueParameterizationActionData->PropertyChain ) )
246     Операция — EqualValueHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, EqualValueParameterizationActionData->DataprepAsset, Filter, EqualValueParameterizationActionData->PropertyChain ) ]
257 Если (FromValueParameterizationActionData && FromValueParameterizationActionData->IsValid())
259   Если (FromValueParameterizationActionData->DataprepAsset->IsObjectPropertyBinded(Filter, FromValueParameterizationActionData->PropertyChain))
261     Операция — FromValueHorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(SDataprepParameterizationLinkIcon, FromValueParameterizationActionData->DataprepAsset, Filter, FromValueParameterizationActionData->PropertyChain) ]
272 Если (ToValueParameterizationActionData && ToValueParameterizationActionData->IsValid())
274   Если (ToValueParameterizationActionData->DataprepAsset->IsObjectPropertyBinded(Filter, ToValueParameterizationActionData->PropertyChain))
276     Операция — ToValueHorizontalBox->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5.f, 0.f, 0.f, 0.f)) .AutoWidth() [ SNew(SDataprepParameterizationLinkIcon, ToValueParameterizationActionData->DataprepAsset, Filter, ToValueParameterizationActionData->PropertyChain) ]
```

<a id="sym-189748"></a>

## SDataprepIntegerFilter::GetDoubleValueVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 288 · function

```
EVisibility SDataprepIntegerFilter::GetDoubleValueVisibility() const
```

AST · строки 288–292

```
290 Вызывает check(Filter)
291 Возвращает Filter->GetIntegerMatchingCriteria() == EDataprepIntegerMatchType::InBetween ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189749"></a>

## SDataprepIntegerFilter::GetSingleValueVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 294 · function

```
EVisibility SDataprepIntegerFilter::GetSingleValueVisibility() const
```

AST · строки 294–298

```
296 Вызывает check(Filter)
297 Возвращает Filter->GetIntegerMatchingCriteria() != EDataprepIntegerMatchType::InBetween ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-189750"></a>

## SDataprepIntegerFilter::OnGenerateWidgetForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 300 · function

```
TSharedRef<SWidget> SDataprepIntegerFilter::OnGenerateWidgetForMatchingCriteria(TSharedPtr<FListEntry> ListEntry) const
```

AST · строки 300–305

```
302 Возвращает SNew( STextBlock ) .Text( ListEntry->Get<0>() ) .ToolTipText( ListEntry->Get<1>() )
```

<a id="sym-189751"></a>

## SDataprepIntegerFilter::GetSelectedCriteriaText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 307 · function

```
FText SDataprepIntegerFilter::GetSelectedCriteriaText() const
```

AST · строки 307–312

```
309 Вызывает check( Filter )
310 Объявляет — UEnum* Enum = StaticEnum< EDataprepIntegerMatchType >();
311 Возвращает Enum->GetDisplayNameTextByValue( static_cast<uint8>( Filter->GetIntegerMatchingCriteria() ) )
```

<a id="sym-189752"></a>

## SDataprepIntegerFilter::GetSelectedCriteriaTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 314 · function

```
FText SDataprepIntegerFilter::GetSelectedCriteriaTooltipText() const
```

AST · строки 314–319

```
316 Вызывает check( Filter )
317 Объявляет — UEnum* Enum = StaticEnum< EDataprepIntegerMatchType >();
318 Возвращает Enum->GetToolTipTextByIndex( Enum->GetIndexByValue( static_cast<uint8>( Filter->GetIntegerMatchingCriteria() ) ) )
```

<a id="sym-189753"></a>

## SDataprepIntegerFilter::OnSelectedCriteriaChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 321 · function

```
void SDataprepIntegerFilter::OnSelectedCriteriaChanged(TSharedPtr<FListEntry> ListEntry,ESelectInfo::Type SelectionType)
```

AST · строки 321–334

```
323 Вызывает check( Filter )
324 Объявляет — UEnum* Enum = StaticEnum< EDataprepIntegerMatchType >();
325 Объявляет — EDataprepIntegerMatchType IntMatchType = static_cast< EDataprepIntegerMatchType >( Enum->GetValueByIndex( ListEntry->Get<2>() ) );
327 Если ( IntMatchType != Filter->GetIntegerMatchingCriteria() )
329   Объявляет — FScopedTransaction Transaction( LOCTEXT("SelectionCriteriaChangedTransaction", "Changed the Integer Selection Criteria") );
330   Вызывает Filter->SetIntegerMatchingCriteria( IntMatchType )
332   Вызывает SDataprepIntegerFilterUtils::PostEditChainProperty( Filter, TEXT("IntegerMatchingCriteria") )
```

<a id="sym-189754"></a>

## SDataprepIntegerFilter::OnCriteriaComboBoxOpenning

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 336 · function

```
void SDataprepIntegerFilter::OnCriteriaComboBoxOpenning()
```

AST · строки 336–354

```
338 Вызывает check( Filter )
339 Объявляет — UEnum* Enum = StaticEnum< EDataprepIntegerMatchType >();
340 Объявляет — int32 EnumValueMapping = Enum->GetIndexByValue( static_cast<uint8>( Filter->GetIntegerMatchingCriteria() ) );
342 Объявляет — TSharedPtr<FListEntry> ItemToSelect;
343 Перебор — for ( const TSharedPtr<FListEntry>& Entry : IntMatchingOptions )
345   Если ( Entry->Get<2>() == EnumValueMapping )
347     Записывает в ItemToSelect значение Entry
348     Выходит из ближайшего цикла или switch — break;
352 Вызывает check( IntMatchingCriteriaWidget )
353 Вызывает IntMatchingCriteriaWidget->SetSelectedItem( ItemToSelect )
```

<a id="sym-189755"></a>

## SDataprepIntegerFilter::OnGetContextMenuForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 356 · function

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForMatchingCriteria()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  MatchingCriteriaParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает FDataprepEditorUtils::MakeContextMenu( MatchingCriteriaParameterizationActionData )
```

<a id="sym-189756"></a>

## SDataprepIntegerFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 361 · function

```
void SDataprepIntegerFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Filter . Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает Collector.AddReferencedObject( Filter )
```

<a id="sym-189757"></a>

## SDataprepIntegerFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 366 · function

```
int SDataprepIntegerFilter::GetEqualValue() const
```

AST · строки 366–370

```
368 Вызывает check( Filter )
369 Возвращает Filter->GetEqualValue()
```

<a id="sym-189758"></a>

## SDataprepIntegerFilter::OnEqualValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 372 · function

```
void SDataprepIntegerFilter::OnEqualValueChanged(int NewEqualValue)
```

AST · строки 372–376

```
374 Вызывает check( Filter )
375 Вызывает Filter->SetEqualValue( NewEqualValue )
```

<a id="sym-189759"></a>

## SDataprepIntegerFilter::OnEqualValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 378 · function

```
void SDataprepIntegerFilter::OnEqualValueComitted(int NewEqualValue,ETextCommit::Type CommitType)
```

AST · строки 378–392

```
380 Вызывает check( Filter )
382 Если ( OldEqualValue != NewEqualValue )
385   Вызывает Filter->SetEqualValue( OldEqualValue )
386   Объявляет — FScopedTransaction Transaction( LOCTEXT("EqualValueChangedTransaction","Change the Equal Value") );
387   Вызывает Filter->SetEqualValue( NewEqualValue )
389   Вызывает SDataprepIntegerFilterUtils::PostEditChainProperty( Filter, TEXT("EqualValue") )
390   Записывает в OldEqualValue значение NewEqualValue
```

<a id="sym-189760"></a>

## SDataprepIntegerFilter::OnGetContextMenuForEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 394 · function

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForEqualValue()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  EqualValueParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает FDataprepEditorUtils::MakeContextMenu( EqualValueParameterizationActionData )
```

<a id="sym-189761"></a>

## SDataprepIntegerFilter::ExtendContextMenuForEqualValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 399 · function

```
void SDataprepIntegerFilter::ExtendContextMenuForEqualValueBox(FMenuBuilder & MenuBuilder)
```

AST · строки 399–405

```
401 Если ( EqualValueParameterizationActionData && EqualValueParameterizationActionData->IsValid() && Filter )
403   Вызывает FDataprepEditorUtils::PopulateMenuForParameterization( MenuBuilder, *EqualValueParameterizationActionData->DataprepAsset, *Filter, EqualValueParameterizationActionData->PropertyChain )
```

<a id="sym-189762"></a>

## SDataprepIntegerFilter::GetFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 407 · function

```
int SDataprepIntegerFilter::GetFromValue() const
```

AST · строки 407–411

```
409 Вызывает check(Filter)
410 Возвращает Filter->GetFromValue()
```

<a id="sym-189763"></a>

## SDataprepIntegerFilter::OnFromValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 413 · function

```
void SDataprepIntegerFilter::OnFromValueChanged(int NewFromValue)
```

AST · строки 413–417

```
415 Вызывает check(Filter)
416 Вызывает Filter->SetFromValue(NewFromValue)
```

<a id="sym-189764"></a>

## SDataprepIntegerFilter::OnFromValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 419 · function

```
void SDataprepIntegerFilter::OnFromValueComitted(int NewFromValue,ETextCommit::Type CommitType)
```

AST · строки 419–433

```
421 Вызывает check(Filter)
423 Если (OldFromValue != NewFromValue)
426   Вызывает Filter->SetFromValue(OldFromValue)
427   Объявляет — FScopedTransaction Transaction(LOCTEXT("FromValueChangedTransaction", "Change the From Value"));
428   Вызывает Filter->SetFromValue(NewFromValue)
430   Вызывает SDataprepIntegerFilterUtils::PostEditChainProperty(Filter, TEXT("FromValue"))
431   Записывает в OldFromValue значение NewFromValue
```

<a id="sym-189765"></a>

## SDataprepIntegerFilter::OnGetContextMenuForFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 435 · function

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForFromValue()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами FromValueParameterizationActionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает FDataprepEditorUtils::MakeContextMenu(FromValueParameterizationActionData)
```

<a id="sym-189766"></a>

## SDataprepIntegerFilter::ExtendContextMenuForFromValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 440 · function

```
void SDataprepIntegerFilter::ExtendContextMenuForFromValueBox(FMenuBuilder & MenuBuilder)
```

AST · строки 440–446

```
442 Если (FromValueParameterizationActionData && FromValueParameterizationActionData->IsValid() && Filter)
444   Вызывает FDataprepEditorUtils::PopulateMenuForParameterization(MenuBuilder, *FromValueParameterizationActionData->DataprepAsset, *Filter, FromValueParameterizationActionData->PropertyChain)
```

<a id="sym-189767"></a>

## SDataprepIntegerFilter::GetToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 448 · function

```
int SDataprepIntegerFilter::GetToValue() const
```

AST · строки 448–452

```
450 Вызывает check(Filter)
451 Возвращает Filter->GetToValue()
```

<a id="sym-189768"></a>

## SDataprepIntegerFilter::OnToValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 454 · function

```
void SDataprepIntegerFilter::OnToValueChanged(int NewFromValue)
```

AST · строки 454–458

```
456 Вызывает check(Filter)
457 Вызывает Filter->SetToValue(NewFromValue)
```

<a id="sym-189769"></a>

## SDataprepIntegerFilter::OnToValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 460 · function

```
void SDataprepIntegerFilter::OnToValueComitted(int NewToValue,ETextCommit::Type CommitType)
```

AST · строки 460–474

```
462 Вызывает check(Filter)
464 Если (OldToValue != NewToValue)
467   Вызывает Filter->SetToValue(OldToValue)
468   Объявляет — FScopedTransaction Transaction(LOCTEXT("ToValueChangedTransaction", "Change the To Value"));
469   Вызывает Filter->SetToValue(NewToValue)
471   Вызывает SDataprepIntegerFilterUtils::PostEditChainProperty(Filter, TEXT("ToValue"))
472   Записывает в OldToValue значение NewToValue
```

<a id="sym-189770"></a>

## SDataprepIntegerFilter::OnGetContextMenuForToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 476 · function

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForToValue()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами ToValueParameterizationActionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает FDataprepEditorUtils::MakeContextMenu(ToValueParameterizationActionData)
```

<a id="sym-189771"></a>

## SDataprepIntegerFilter::ExtendContextMenuForToValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 481 · function

```
void SDataprepIntegerFilter::ExtendContextMenuForToValueBox(FMenuBuilder & MenuBuilder)
```

AST · строки 481–487

```
483 Если (ToValueParameterizationActionData && ToValueParameterizationActionData->IsValid() && Filter)
485   Вызывает FDataprepEditorUtils::PopulateMenuForParameterization(MenuBuilder, *ToValueParameterizationActionData->DataprepAsset, *Filter, ToValueParameterizationActionData->PropertyChain)
```

<a id="sym-189772"></a>

## SDataprepIntegerFilter::OnParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.cpp, строка 489 · function

```
void SDataprepIntegerFilter::OnParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

AST · строки 489–495

```
491 Если ( !Objects || Objects->Contains( Filter ) )
493   Вызывает UpdateVisualDisplay()
```

<a id="sym-189773"></a>

## SDataprepIntegerFilter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 22 · function

```
SDataprepIntegerFilter::SLATE_BEGIN_ARGS(SDataprepIntegerFilter)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-189774"></a>

## SDataprepIntegerFilter::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 23 · prototype

```
SDataprepIntegerFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189775"></a>

## SDataprepIntegerFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 25 · prototype

```
void SDataprepIntegerFilter::Construct(const FArguments & InArgs,UDataprepIntegerFilter & InFilter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189745)

<a id="sym-189776"></a>

## SDataprepIntegerFilter::~SDataprepIntegerFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 27 · prototype

```
SDataprepIntegerFilter::~SDataprepIntegerFilter()
```

[Разбор связанной реализации](symbols-0190.md#sym-189746)

<a id="sym-189777"></a>

## SDataprepIntegerFilter::UpdateVisualDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 32 · prototype

```
void SDataprepIntegerFilter::UpdateVisualDisplay()
```

[Разбор связанной реализации](symbols-0190.md#sym-189747)

Комментарий исходника

```
Refresh the ui
```

<a id="sym-189778"></a>

## SDataprepIntegerFilter::OnGenerateWidgetForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 38 · prototype

```
TSharedRef<SWidget> SDataprepIntegerFilter::OnGenerateWidgetForMatchingCriteria(TSharedPtr<FListEntry> ListEntry) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189750)

Комментарий исходника

```
Those function are for the float matching criteria display
```

<a id="sym-189779"></a>

## SDataprepIntegerFilter::GetSelectedCriteriaText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 39 · prototype

```
FText SDataprepIntegerFilter::GetSelectedCriteriaText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189751)

<a id="sym-189780"></a>

## SDataprepIntegerFilter::GetSelectedCriteriaTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 40 · prototype

```
FText SDataprepIntegerFilter::GetSelectedCriteriaTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189752)

<a id="sym-189781"></a>

## SDataprepIntegerFilter::OnSelectedCriteriaChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 41 · prototype

```
void SDataprepIntegerFilter::OnSelectedCriteriaChanged(TSharedPtr<FListEntry> ListEntry,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189753)

<a id="sym-189782"></a>

## SDataprepIntegerFilter::OnCriteriaComboBoxOpenning

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 42 · prototype

```
void SDataprepIntegerFilter::OnCriteriaComboBoxOpenning()
```

[Разбор связанной реализации](symbols-0190.md#sym-189754)

<a id="sym-189783"></a>

## SDataprepIntegerFilter::OnGetContextMenuForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 43 · prototype

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForMatchingCriteria()
```

[Разбор связанной реализации](symbols-0190.md#sym-189755)

<a id="sym-189784"></a>

## SDataprepIntegerFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 46 · prototype

```
int SDataprepIntegerFilter::GetEqualValue() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189757)

Комментарий исходника

```
Those functions are for the int that will be compare against the fetched int
```

<a id="sym-189785"></a>

## SDataprepIntegerFilter::OnEqualValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 47 · prototype

```
void SDataprepIntegerFilter::OnEqualValueChanged(int NewEqualValue)
```

[Разбор связанной реализации](symbols-0190.md#sym-189758)

<a id="sym-189786"></a>

## SDataprepIntegerFilter::OnEqualValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 48 · prototype

```
void SDataprepIntegerFilter::OnEqualValueComitted(int NewEqualValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189759)

<a id="sym-189787"></a>

## SDataprepIntegerFilter::OnGetContextMenuForEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 49 · prototype

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForEqualValue()
```

[Разбор связанной реализации](symbols-0190.md#sym-189760)

<a id="sym-189788"></a>

## SDataprepIntegerFilter::ExtendContextMenuForEqualValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 50 · prototype

```
void SDataprepIntegerFilter::ExtendContextMenuForEqualValueBox(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189761)

<a id="sym-189789"></a>

## SDataprepIntegerFilter::GetFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 52 · prototype

```
int SDataprepIntegerFilter::GetFromValue() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189762)

<a id="sym-189790"></a>

## SDataprepIntegerFilter::OnFromValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 53 · prototype

```
void SDataprepIntegerFilter::OnFromValueChanged(int NewEqualValue)
```

[Разбор связанной реализации](symbols-0190.md#sym-189763)

<a id="sym-189791"></a>

## SDataprepIntegerFilter::OnFromValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 54 · prototype

```
void SDataprepIntegerFilter::OnFromValueComitted(int NewEqualValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189764)

<a id="sym-189792"></a>

## SDataprepIntegerFilter::OnGetContextMenuForFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 55 · prototype

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForFromValue()
```

[Разбор связанной реализации](symbols-0190.md#sym-189765)

<a id="sym-189793"></a>

## SDataprepIntegerFilter::ExtendContextMenuForFromValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 56 · prototype

```
void SDataprepIntegerFilter::ExtendContextMenuForFromValueBox(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189766)

<a id="sym-189794"></a>

## SDataprepIntegerFilter::GetToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 58 · prototype

```
int SDataprepIntegerFilter::GetToValue() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189767)

<a id="sym-189795"></a>

## SDataprepIntegerFilter::OnToValueChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 59 · prototype

```
void SDataprepIntegerFilter::OnToValueChanged(int NewEqualValue)
```

[Разбор связанной реализации](symbols-0190.md#sym-189768)

<a id="sym-189796"></a>

## SDataprepIntegerFilter::OnToValueComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 60 · prototype

```
void SDataprepIntegerFilter::OnToValueComitted(int NewEqualValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189769)

<a id="sym-189797"></a>

## SDataprepIntegerFilter::OnGetContextMenuForToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 61 · prototype

```
TSharedPtr<SWidget> SDataprepIntegerFilter::OnGetContextMenuForToValue()
```

[Разбор связанной реализации](symbols-0190.md#sym-189770)

<a id="sym-189798"></a>

## SDataprepIntegerFilter::ExtendContextMenuForToValueBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 62 · prototype

```
void SDataprepIntegerFilter::ExtendContextMenuForToValueBox(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189771)

<a id="sym-189799"></a>

## SDataprepIntegerFilter::OnParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 65 · prototype

```
void SDataprepIntegerFilter::OnParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189772)

Комментарий исходника

```
Event for dataprep parameterization
```

<a id="sym-189800"></a>

## SDataprepIntegerFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 68 · prototype

```
void SDataprepIntegerFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189756)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189801"></a>

## SDataprepIntegerFilter::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 69 · function

```
FString SDataprepIntegerFilter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepIntegerFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TEXT("SDataprepIntegerFilter")
```

<a id="sym-189802"></a>

## SDataprepIntegerFilter::GetSingleValueVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 75 · prototype

```
EVisibility SDataprepIntegerFilter::GetSingleValueVisibility() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189749)

<a id="sym-189803"></a>

## SDataprepIntegerFilter::GetDoubleValueVisibility

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepIntegerFilter.h, строка 76 · prototype

```
EVisibility SDataprepIntegerFilter::GetDoubleValueVisibility() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189748)

<a id="sym-189804"></a>

## SDataprepObjectSelectionFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.cpp, строка 11 · function

```
void SDataprepObjectSelectionFilter::Construct(const FArguments & InArgs,UDataprepObjectSelectionFilter & InFilter)
```

AST · строки 11–77

```
13 Записывает в Filter значение &InFilter
15 Объявляет — FString ObjectNames;
17 Объявляет — const int32 MaxObjectNamesLen = 250;
18 Объявляет — int32 ObjectNamesUsed = 0;
20 Перебор — for( const FString& Name : Filter->GetCachedNames() )
22   Если ( Name.IsEmpty() )
24     Переходит к следующей итерации — continue;
27   Если ( ObjectNames.Len() > 0 )
29     Вызывает ObjectNames.Append( ", " )
32   Вызывает ObjectNames.Append( Name )
34   Операция — ++ObjectNamesUsed
36   Если ( ObjectNames.Len() >= MaxObjectNamesLen )
38     Выходит из ближайшего цикла или switch — break;
42 Если ( ObjectNamesUsed < Filter->GetCachedNames().Num() )
44   Вызывает ObjectNames.Append( "..." )
47 Операция — ChildSlot [ SNew( SVerticalBox ) + SVerticalBox::Slot() .Padding( 3, 2, 3, 0) .AutoHeight() [ SNew( STextBlock ) .ColorAndOpacity( FLinearColor::Yellow ) .Text( FText::Format( LOCTEXT("NumActors", "Num Actors {0}"), FText::AsNumber( Filter->GetNumActors() ) ) ) ] + SVerticalBox::Slot() .Padding( 3, 2, 3, 2) .AutoHeight() [ SNew( STextBlock ) .ColorAndOpacity( FLinearColor::Yellow ) .Text( FText::Format( LOCTEXT("NumAssets", "Num Assets {0}"), FText::AsNumber( Filter->GetNumAssets() ) ) ) ] + SVerticalBox::Slot() .Padding( 3, 5, 3, 0) .AutoHeight() [ SNew( STextBlock ) .AutoWrapText( true ) .WrappingPolicy( ETextWrappingPolicy::AllowPerCharacterWrapping ) .Font( FCoreStyle::GetDefaultFontStyle( "Italic", 10 ) ) .Text( FText::FromString( ObjectNames ) ) ] ]
```

<a id="sym-189805"></a>

## SDataprepObjectSelectionFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.cpp, строка 79 · function

```
void SDataprepObjectSelectionFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Filter . Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Collector.AddReferencedObject( Filter )
```

<a id="sym-189806"></a>

## SDataprepObjectSelectionFilter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.h, строка 19 · function

```
SDataprepObjectSelectionFilter::SLATE_BEGIN_ARGS(SDataprepObjectSelectionFilter)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-189807"></a>

## SDataprepObjectSelectionFilter::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.h, строка 20 · prototype

```
SDataprepObjectSelectionFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189808"></a>

## SDataprepObjectSelectionFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.h, строка 22 · prototype

```
void SDataprepObjectSelectionFilter::Construct(const FArguments & InArgs,UDataprepObjectSelectionFilter & InFilter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189804)

<a id="sym-189809"></a>

## SDataprepObjectSelectionFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.h, строка 29 · prototype

```
void SDataprepObjectSelectionFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189805)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189810"></a>

## SDataprepObjectSelectionFilter::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepObjectSelectionFilter.h, строка 30 · function

```
FString SDataprepObjectSelectionFilter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepObjectSelectionFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает TEXT("SDataprepObjectSelectionFilter")
```

<a id="sym-189811"></a>

## SDataprepOperation::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.cpp, строка 10 · function

```
void SDataprepOperation::Construct(const FArguments & InArgs,UDataprepOperation * InOperation,const TSharedRef<FDataprepSchemaActionContext> & InDataprepActionContext)
```

AST · строки 10–18

```
12 Записывает в Operation значение InOperation
14 Объявляет — TAttribute<FText> TooltipTextAttribute = MakeAttributeSP( this, &SDataprepOperation::GetTooltipText );
15 Вызывает SetToolTipText( TooltipTextAttribute )
17 Вызывает SDataprepActionBlock::Construct( SDataprepActionBlock::FArguments(), InDataprepActionContext )
```

<a id="sym-189812"></a>

## SDataprepOperation::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.cpp, строка 20 · function

```
FSlateColor SDataprepOperation::GetOutlineColor() const
```

Возвращает результат FDataprepEditorStyle::GetColor с аргументами  "DataprepActionStep.Operation.OutlineColor" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FDataprepEditorStyle::GetColor( "DataprepActionStep.Operation.OutlineColor" )
```

<a id="sym-189813"></a>

## SDataprepOperation::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.cpp, строка 25 · function

```
FText SDataprepOperation::GetBlockTitle() const
```

AST · строки 25–28

```
27 Возвращает Operation ? Operation->GetDisplayOperationName() : FText::FromString( TEXT("Operation is Nullptr!") )
```

<a id="sym-189814"></a>

## SDataprepOperation::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.cpp, строка 30 · function

```
TSharedRef<SWidget> SDataprepOperation::GetContentWidget()
```

AST · строки 30–33

```
32 Возвращает SNew( SDataprepDetailsView ).Object( Operation )
```

<a id="sym-189815"></a>

## SDataprepOperation::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.cpp, строка 35 · function

```
void SDataprepOperation::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Operation . Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Collector.AddReferencedObject( Operation )
```

<a id="sym-189816"></a>

## SDataprepOperation::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.cpp, строка 40 · function

```
FText SDataprepOperation::GetTooltipText() const
```

AST · строки 40–48

```
42 Объявляет — FText TooltipText;
43 Если ( Operation )
45   Записывает в TooltipText значение Operation->GetTooltip()
47 Возвращает TooltipText
```

<a id="sym-189817"></a>

## SDataprepOperation::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 14 · function

```
SDataprepOperation::SLATE_BEGIN_ARGS(SDataprepOperation)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-189818"></a>

## SDataprepOperation::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 15 · prototype

```
SDataprepOperation::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189819"></a>

## SDataprepOperation::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 22 · prototype

```
FSlateColor SDataprepOperation::GetOutlineColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189812)

Комментарий исходника

```
SDataprepActionBlock interface
```

<a id="sym-189820"></a>

## SDataprepOperation::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 23 · prototype

```
FText SDataprepOperation::GetBlockTitle() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189813)

<a id="sym-189821"></a>

## SDataprepOperation::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 24 · prototype

```
TSharedRef<SWidget> SDataprepOperation::GetContentWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189814)

<a id="sym-189822"></a>

## SDataprepOperation::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 29 · prototype

```
FText SDataprepOperation::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189816)

<a id="sym-189823"></a>

## SDataprepOperation::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 32 · prototype

```
void SDataprepOperation::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189815)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189824"></a>

## SDataprepOperation::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepOperation.h, строка 33 · function

```
FString SDataprepOperation::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepOperation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("SDataprepOperation")
```

<a id="sym-189825"></a>

## SDataprepSelectionTransform::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.cpp, строка 10 · function

```
void SDataprepSelectionTransform::Construct(const FArguments & InArgs,UDataprepSelectionTransform * InTransform,const TSharedRef<FDataprepSchemaActionContext> & InDataprepActionContext)
```

AST · строки 10–18

```
12 Записывает в SelectionTransform значение InTransform
14 Объявляет — TAttribute<FText> TooltipTextAttribute = MakeAttributeSP(this, &SDataprepSelectionTransform::GetTooltipText);
15 Вызывает SetToolTipText(TooltipTextAttribute)
17 Вызывает SDataprepActionBlock::Construct(SDataprepActionBlock::FArguments(), InDataprepActionContext)
```

<a id="sym-189826"></a>

## SDataprepSelectionTransform::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.cpp, строка 20 · function

```
FSlateColor SDataprepSelectionTransform::GetOutlineColor() const
```

Возвращает результат FDataprepEditorStyle::GetColor с аргументами "DataprepActionStep.SelectionTransform.OutlineColor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FDataprepEditorStyle::GetColor("DataprepActionStep.SelectionTransform.OutlineColor")
```

<a id="sym-189827"></a>

## SDataprepSelectionTransform::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.cpp, строка 25 · function

```
FText SDataprepSelectionTransform::GetBlockTitle() const
```

AST · строки 25–28

```
27 Возвращает SelectionTransform ? SelectionTransform->GetDisplayTransformName() : FText::FromString(TEXT("Transform is Nullptr!"))
```

<a id="sym-189828"></a>

## SDataprepSelectionTransform::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.cpp, строка 30 · function

```
TSharedRef<SWidget> SDataprepSelectionTransform::GetContentWidget()
```

AST · строки 30–33

```
32 Возвращает SNew(SDataprepDetailsView).Object(SelectionTransform)
```

<a id="sym-189829"></a>

## SDataprepSelectionTransform::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.cpp, строка 35 · function

```
void SDataprepSelectionTransform::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами SelectionTransform. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Collector.AddReferencedObject(SelectionTransform)
```

<a id="sym-189830"></a>

## SDataprepSelectionTransform::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.cpp, строка 40 · function

```
FText SDataprepSelectionTransform::GetTooltipText() const
```

AST · строки 40–48

```
42 Объявляет — FText TooltipText;
43 Если (SelectionTransform)
45   Записывает в TooltipText значение SelectionTransform->GetTooltip()
47 Возвращает TooltipText
```

<a id="sym-189831"></a>

## SDataprepSelectionTransform::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 14 · function

```
SDataprepSelectionTransform::SLATE_BEGIN_ARGS(SDataprepSelectionTransform)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-189832"></a>

## SDataprepSelectionTransform::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 15 · prototype

```
SDataprepSelectionTransform::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189833"></a>

## SDataprepSelectionTransform::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 17 · prototype

```
void SDataprepSelectionTransform::Construct(const FArguments & InArgs,UDataprepSelectionTransform * InTransform,const TSharedRef<FDataprepSchemaActionContext> & InDataprepActionContext)
```

[Разбор связанной реализации](symbols-0190.md#sym-189825)

<a id="sym-189834"></a>

## SDataprepSelectionTransform::GetOutlineColor

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 22 · prototype

```
FSlateColor SDataprepSelectionTransform::GetOutlineColor() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189826)

Комментарий исходника

```
SDataprepActionBlock interface
```

<a id="sym-189835"></a>

## SDataprepSelectionTransform::GetBlockTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 23 · prototype

```
FText SDataprepSelectionTransform::GetBlockTitle() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189827)

<a id="sym-189836"></a>

## SDataprepSelectionTransform::GetContentWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 24 · prototype

```
TSharedRef<SWidget> SDataprepSelectionTransform::GetContentWidget()
```

[Разбор связанной реализации](symbols-0190.md#sym-189828)

<a id="sym-189837"></a>

## SDataprepSelectionTransform::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 29 · prototype

```
FText SDataprepSelectionTransform::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189830)

<a id="sym-189838"></a>

## SDataprepSelectionTransform::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 32 · prototype

```
void SDataprepSelectionTransform::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189829)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189839"></a>

## SDataprepSelectionTransform::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepSelectionTransform.h, строка 33 · function

```
FString SDataprepSelectionTransform::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepSelectionTransform". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("SDataprepSelectionTransform")
```

<a id="sym-189840"></a>

## SDataprepStringFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 25 · function

```
void SDataprepStringFilter::Construct(const FArguments & InArgs,FilterType & InFilter)
```

AST · строки 25–72

```
27 Записывает в Filter значение &InFilter
28 Записывает в OldUserString значение Filter->GetUserString()
30 Вызывает DataprepActionWidgetsUtils::GenerateListEntriesFromEnum< EDataprepStringMatchType >( StringMatchingOptions )
32 Записывает в OnUserStringArrayPostEditHandle значение Filter->GetStringArray()->GetOnPostEdit().AddSP( this, &SDataprepStringFilter<FilterType>::OnUserStringArrayPropertyChanged )
34 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( &InFilter ) )
36   Объявляет — UClass* FilterClass = InFilter.GetClass();
39   Объявляет — FName PropertyName = FName( TEXT("StringMatchingCriteria") );
40   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
41   Вызывает check( Property )
42   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
43   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
45   Записывает в MatchingCriteriaParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain )
49   Объявляет — FName PropertyName = FName( TEXT("UserString") );
50   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
51   Вызывает check( Property )
52   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
53   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
55   Записывает в UserStringParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain)
59   Объявляет — FName PropertyName = FName( TEXT("bMatchInArray") );
60   Объявляет — FProperty* Property = FilterClass->FindPropertyByName( PropertyName );
61   Вызывает check( Property )
62   Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
63   Вызывает PropertyChain.Emplace( Property, PropertyName, INDEX_NONE )
65   Записывает в MatchInArrayParameterizationActionData значение MakeShared<FDataprepParametrizationActionData>( *DataprepAsset, InFilter, PropertyChain)
68   Записывает в OnParameterizationStatusForObjectsChangedHandle значение DataprepAsset->OnParameterizedObjectsStatusChanged.AddSP( this, &SDataprepStringFilter<FilterType>::OnParameterizationStatusForObjectsChanged )
71 Вызывает UpdateVisualDisplay()
```

<a id="sym-189841"></a>

## SDataprepStringFilter::~SDataprepStringFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 75 · function

```
SDataprepStringFilter::~SDataprepStringFilter()
```

AST · строки 75–83

```
77 Вызывает Filter->GetStringArray()->GetOnPostEdit().Remove( OnUserStringArrayPostEditHandle )
79 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( Filter ) )
81   Вызывает DataprepAsset->OnParameterizedObjectsStatusChanged.Remove( OnParameterizationStatusForObjectsChangedHandle )
```

<a id="sym-189842"></a>

## SDataprepStringFilter::UpdateVisualDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 86 · function

```
void SDataprepStringFilter::UpdateVisualDisplay()
```

AST · строки 86–263

```
88 Объявляет — TSharedPtr<SHorizontalBox> MatchingCriteriaHorizontalBox;
89 Объявляет — TSharedPtr<SHorizontalBox> UserStringHorizontalBox;
90 Объявляет — TSharedPtr<SHorizontalBox> MatchInArrayHorizontalBox;
91 Объявляет — TSharedPtr<SHorizontalBox> MatchingArrayHorizontalBox;
93 Объявляет — const UGraphEditorSettings* Settings = GetDefault<UGraphEditorSettings>();
95 Операция — ChildSlot [ SNew( SBox ) .MinDesiredWidth( 400.f ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .Padding( 5.f ) .AutoHeight() [ SNew( SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepStringFilter<FilterType>::OnGetContextMenuForMatchInArray ) [ SAssignNew( MatchInArrayHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() .AutoWidth() [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "HoverHintOnly" ) .ToolTipText_Lambda( [this]() { return Filter->GetMatchInArray() ? LOCTEXT( "SwitchToSingleTooltip", "Switch to single" ) : LOCTEXT( "SwitchToArrayTooltip", "Switch to array" ); }) .Cursor( EMouseCursor::Default ) .OnClicked( this, &SDataprepStringFilter<FilterType>::OnMatchInArrayClicked ) .Content() [ SNew( SImage ) .Image_Lambda( [this]() { return Filter->GetMatchInArray() ? FAppStyle::GetBrush(TEXT("Kismet.VariableList.ArrayTypeIcon")) : FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon")); }) .ColorAndOpacity( Settings->StringPinTypeColor ) ] ] ] ] + SHorizontalBox::Slot() .Padding( 0, 0, 6, 0 ) [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepStringFilter<FilterType>::OnGetContextMenuForMatchingCriteria ) [ SAssignNew( MatchingCriteriaHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SAssignNew( StringMatchingCriteriaWidget, SComboBox< TSharedPtr< FListEntry > > ) .OptionsSource( &StringMatchingOptions ) .OnGenerateWidget( this, &SDataprepStringFilter::OnGenerateWidgetForMatchingCriteria ) .OnSelectionChanged( this, &SDataprepStringFilter::OnSelectedCriteriaChanged ) .Cursor( EMouseCursor::Default ) .OnComboBoxOpening( this, &SDataprepStringFilter::OnCriteriaComboBoxOpenning ) [ SNew( STextBlock ) .Text( this, &SDataprepStringFilter::GetSelectedCriteriaText ) .ToolTipText( this, &SDataprepStringFilter::GetSelectedCriteriaTooltipText ) .Justification( ETextJustify::Center ) ] ] ] ] + SHorizontalBox::Slot() [ SNew( SDataprepContextMenuOverride ) .OnContextMenuOpening( this, &SDataprepStringFilter<FilterType>::OnGetContextMenuForUserString ) [ SAssignNew( UserStringHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SEditableTextBox ) .Text( this, &SDataprepStringFilter::GetUserString ) .ContextMenuExtender( this, &SDataprepStringFilter::ExtendContextMenuForUserStringBox ) .OnTextChanged( this, &SDataprepStringFilter::OnUserStringChanged ) .OnTextCommitted( this, &SDataprepStringFilter::OnUserStringComitted ) .Justification( ETextJustify::Center ) .Visibility_Lambda([this]() -> EVisibility { if ( Filter ) { return Filter->GetMatchInArray() ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Visible; }) ] ] ] ] + SVerticalBox::Slot() .Padding( 5.f ) .AutoHeight() [ SAssignNew( MatchInArrayHorizontalBox, SHorizontalBox ) + SHorizontalBox::Slot() [ SNew( SDataprepDetailsView ) .Object( Filter ? Filter->GetStringArray() : nullptr ) .Cursor( EMouseCursor::Default ) .Visibility_Lambda([this]() -> EVisibility { if ( Filter ) { return Filter->GetMatchInArray() ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Collapsed; }) ] ] ] ]
211 Если ( MatchingCriteriaParameterizationActionData && MatchingCriteriaParameterizationActionData->IsValid() )
213   Если ( MatchingCriteriaParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, MatchingCriteriaParameterizationActionData->PropertyChain ) )
215     Операция — MatchingCriteriaHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, MatchingCriteriaParameterizationActionData->DataprepAsset, Filter, MatchingCriteriaParameterizationActionData->PropertyChain ) ]
226 Если ( UserStringParameterizationActionData && UserStringParameterizationActionData->IsValid() )
228   Если ( UserStringParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, UserStringParameterizationActionData->PropertyChain ) )
230     Операция — UserStringHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, UserStringParameterizationActionData->DataprepAsset, Filter, UserStringParameterizationActionData->PropertyChain ) .Visibility_Lambda([this]() -> EVisibility { if ( Filter ) { return Filter->GetMatchInArray() ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) ]
249 Если ( MatchInArrayParameterizationActionData && MatchInArrayParameterizationActionData->IsValid() )
251   Если ( MatchInArrayParameterizationActionData->DataprepAsset->IsObjectPropertyBinded( Filter, MatchInArrayParameterizationActionData->PropertyChain ) )
253     Операция — MatchInArrayHorizontalBox->AddSlot() .HAlign( HAlign_Right ) .VAlign( VAlign_Center ) .Padding( FMargin(5.f, 0.f, 0.f, 0.f) ) .AutoWidth() [ SNew( SDataprepParameterizationLinkIcon, MatchInArrayParameterizationActionData->DataprepAsset, Filter, MatchInArrayParameterizationActionData->PropertyChain ) ]
```

<a id="sym-189843"></a>

## SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 119 · function

```
SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80102()
```

Лямбда AST · строки 119–122

```
118 Захват лямбды — [this]
120 Возвращает Filter->GetMatchInArray() ? LOCTEXT( "SwitchToSingleTooltip", "Switch to single" ) : LOCTEXT( "SwitchToArrayTooltip", "Switch to array" )
```

<a id="sym-189844"></a>

## SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 129 · function

```
SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80202()
```

Лямбда AST · строки 129–132

```
128 Захват лямбды — [this]
130 Возвращает Filter->GetMatchInArray() ? FAppStyle::GetBrush(TEXT("Kismet.VariableList.ArrayTypeIcon")) : FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"))
```

<a id="sym-189845"></a>

## SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 177 · function

```
EVisibility SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80302()
```

Лямбда AST · строки 177–183

```
176 Захват лямбды — [this]
178 Если ( Filter )
180   Возвращает Filter->GetMatchInArray() ? EVisibility::Collapsed : EVisibility::Visible
182 Возвращает EVisibility::Visible
```

<a id="sym-189846"></a>

## SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 199 · function

```
EVisibility SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80402()
```

Лямбда AST · строки 199–205

```
198 Захват лямбды — [this]
200 Если ( Filter )
202   Возвращает Filter->GetMatchInArray() ? EVisibility::Visible : EVisibility::Collapsed
204 Возвращает EVisibility::Collapsed
```

<a id="sym-189847"></a>

## SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 238 · function

```
EVisibility SDataprepStringFilter::UpdateVisualDisplay::__anon092de7c80502()
```

Лямбда AST · строки 238–244

```
237 Захват лямбды — [this]
239 Если ( Filter )
241   Возвращает Filter->GetMatchInArray() ? EVisibility::Collapsed : EVisibility::Visible
243 Возвращает EVisibility::Collapsed
```

<a id="sym-189848"></a>

## SDataprepStringFilter::OnGenerateWidgetForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 266 · function

```
TSharedRef<SWidget> SDataprepStringFilter::OnGenerateWidgetForMatchingCriteria(TSharedPtr<FListEntry> ListEntry) const
```

AST · строки 266–271

```
268 Возвращает SNew(STextBlock) .Text( ListEntry->Get<0>() ) .ToolTipText( ListEntry->Get<1>() )
```

<a id="sym-189849"></a>

## SDataprepStringFilter::GetSelectedCriteriaText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 274 · function

```
FText SDataprepStringFilter::GetSelectedCriteriaText() const
```

AST · строки 274–279

```
276 Вызывает check( Filter )
277 Объявляет — UEnum* Enum = StaticEnum< EDataprepStringMatchType >();
278 Возвращает Enum->GetDisplayNameTextByValue( static_cast<uint8>( Filter->GetStringMatchingCriteria() ) )
```

<a id="sym-189850"></a>

## SDataprepStringFilter::GetSelectedCriteriaTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 282 · function

```
FText SDataprepStringFilter::GetSelectedCriteriaTooltipText() const
```

AST · строки 282–287

```
284 Вызывает check( Filter )
285 Объявляет — UEnum* Enum = StaticEnum< EDataprepStringMatchType >();
286 Возвращает Enum->GetToolTipTextByIndex( Enum->GetIndexByValue( static_cast<uint8>( Filter->GetStringMatchingCriteria() ) ) )
```

<a id="sym-189851"></a>

## SDataprepStringFilter::OnCriteriaComboBoxOpenning

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 290 · function

```
void SDataprepStringFilter::OnCriteriaComboBoxOpenning()
```

AST · строки 290–308

```
292 Вызывает check( Filter )
293 Объявляет — UEnum* Enum = StaticEnum< EDataprepStringMatchType >();
294 Объявляет — int32 EnumValueMapping = Enum->GetIndexByValue( static_cast<uint8>( Filter->GetStringMatchingCriteria() ) );
296 Объявляет — TSharedPtr<FListEntry> ItemToSelect;
297 Перебор — for ( const TSharedPtr<FListEntry>& Entry : StringMatchingOptions )
299   Если ( Entry->Get<2>() == EnumValueMapping )
301     Записывает в ItemToSelect значение Entry
302     Выходит из ближайшего цикла или switch — break;
306 Вызывает check( StringMatchingCriteriaWidget )
307 Вызывает StringMatchingCriteriaWidget->SetSelectedItem( ItemToSelect )
```

<a id="sym-189852"></a>

## SDataprepStringFilter::OnGetContextMenuForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 311 · function

```
TSharedPtr<SWidget> SDataprepStringFilter::OnGetContextMenuForMatchingCriteria()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  MatchingCriteriaParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает FDataprepEditorUtils::MakeContextMenu( MatchingCriteriaParameterizationActionData )
```

<a id="sym-189853"></a>

## SDataprepStringFilter::OnGetContextMenuForMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 317 · function

```
TSharedPtr<SWidget> SDataprepStringFilter::OnGetContextMenuForMatchInArray()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  MatchInArrayParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает FDataprepEditorUtils::MakeContextMenu( MatchInArrayParameterizationActionData )
```

<a id="sym-189854"></a>

## SDataprepStringFilter::OnMatchInArrayClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 323 · function

```
FReply SDataprepStringFilter::OnMatchInArrayClicked()
```

AST · строки 323–342

```
325 Вызывает check( Filter )
327 Объявляет — FScopedTransaction Transaction( LOCTEXT("MatchInArrayChangedTransaction","Changed match in array") );
329 Вызывает Filter->SetMatchInArray( !Filter->GetMatchInArray() )
331 Объявляет — FProperty* Property = Filter->GetClass()->FindPropertyByName( TEXT("bMatchInArray") );
332 Вызывает check( Property )
334 Объявляет — FEditPropertyChain EditChain;
335 Вызывает EditChain.AddHead( Property )
336 Вызывает EditChain.SetActivePropertyNode( Property )
337 Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
338 Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
339 Вызывает Filter->PostEditChangeChainProperty( EditChangeChainEvent )
341 Возвращает FReply::Handled()
```

<a id="sym-189855"></a>

## SDataprepStringFilter::OnSelectedCriteriaChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 345 · function

```
void SDataprepStringFilter::OnSelectedCriteriaChanged(TSharedPtr<FListEntry> ListEntry,ESelectInfo::Type SelectionType)
```

AST · строки 345–366

```
347 Вызывает check( Filter )
348 Объявляет — UEnum* Enum = StaticEnum< EDataprepStringMatchType >();
349 Объявляет — EDataprepStringMatchType StringMatchType = static_cast< EDataprepStringMatchType >( Enum->GetValueByIndex( ListEntry->Get<2>() ) );
351 Если ( StringMatchType != Filter->GetStringMatchingCriteria() )
353   Объявляет — FScopedTransaction Transaction( LOCTEXT("SelectionCriteriaChangedTransaction","Changed the String Selection Criteria") );
354   Вызывает Filter->SetStringMatchingCriteria( StringMatchType )
356   Объявляет — FProperty* Property = Filter->GetClass()->FindPropertyByName( TEXT("StringMatchingCriteria") );
357   Вызывает check( Property )
359   Объявляет — FEditPropertyChain EditChain;
360   Вызывает EditChain.AddHead( Property )
361   Вызывает EditChain.SetActivePropertyNode( Property )
362   Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
363   Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
364   Вызывает Filter->PostEditChangeChainProperty( EditChangeChainEvent )
```

<a id="sym-189856"></a>

## SDataprepStringFilter::GetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 369 · function

```
FText SDataprepStringFilter::GetUserString() const
```

AST · строки 369–373

```
371 Вызывает check( Filter )
372 Возвращает FText::FromString( Filter->GetUserString() )
```

<a id="sym-189857"></a>

## SDataprepStringFilter::OnUserStringChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 376 · function

```
void SDataprepStringFilter::OnUserStringChanged(const FText & NewText)
```

AST · строки 376–380

```
378 Вызывает check( Filter )
379 Вызывает Filter->SetUserString( NewText.ToString() )
```

<a id="sym-189858"></a>

## SDataprepStringFilter::ExtendContextMenuForUserStringBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 383 · function

```
void SDataprepStringFilter::ExtendContextMenuForUserStringBox(FMenuBuilder & MenuBuilder)
```

Передаёт управление FDataprepEditorUtils::PopulateMenuForParameterization с аргументами  MenuBuilder, *UserStringParameterizationActionData->DataprepAsset, *Filter, UserStringParameterizationActionData->PropertyChain . Сам вызов записан как отдельная инструкция.

AST · строки 383–387

```
385 Вызывает FDataprepEditorUtils::PopulateMenuForParameterization( MenuBuilder, *UserStringParameterizationActionData->DataprepAsset, *Filter, UserStringParameterizationActionData->PropertyChain )
```

<a id="sym-189859"></a>

## SDataprepStringFilter::OnUserStringComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 390 · function

```
void SDataprepStringFilter::OnUserStringComitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 390–412

```
392 Вызывает check( Filter )
393 Объявляет — FString NewUserString = NewText.ToString();
394 Если ( OldUserString != NewUserString )
396   Вызывает Filter->SetUserString( OldUserString )
397   Объявляет — FScopedTransaction Transaction( LOCTEXT("SelectionStringChangedTransaction","Changed the Selection String") );
398   Вызывает Filter->SetUserString( NewUserString )
400   Объявляет — FProperty* Property = Filter->GetClass()->FindPropertyByName( TEXT("UserString") );
401   Вызывает check( Property )
403   Объявляет — FEditPropertyChain EditChain;
404   Вызывает EditChain.AddHead( Property )
405   Вызывает EditChain.SetActivePropertyNode( Property )
406   Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( Property, EPropertyChangeType::ValueSet );
407   Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
408   Вызывает Filter->PostEditChangeChainProperty( EditChangeChainEvent )
410   Записывает в OldUserString значение NewUserString
```

<a id="sym-189860"></a>

## SDataprepStringFilter::OnUserStringArrayPropertyChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 415 · function

```
void SDataprepStringFilter::OnUserStringArrayPropertyChanged(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 415–425

```
417 Вызывает check( Filter )
419 Объявляет — FEditPropertyChain EditChain;
420 Вызывает EditChain.AddHead( PropertyChangedChainEvent.Property )
421 Вызывает EditChain.SetActivePropertyNode( PropertyChangedChainEvent.Property )
422 Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( PropertyChangedChainEvent.Property, PropertyChangedChainEvent.ChangeType );
423 Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
424 Вызывает Filter->PostEditChangeChainProperty( EditChangeChainEvent )
```

<a id="sym-189861"></a>

## SDataprepStringFilter::OnGetContextMenuForUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 428 · function

```
TSharedPtr<SWidget> SDataprepStringFilter::OnGetContextMenuForUserString()
```

Возвращает результат FDataprepEditorUtils::MakeContextMenu с аргументами  UserStringParameterizationActionData . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает FDataprepEditorUtils::MakeContextMenu( UserStringParameterizationActionData )
```

<a id="sym-189862"></a>

## SDataprepStringFilter::OnParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 434 · function

```
void SDataprepStringFilter::OnParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

AST · строки 434–440

```
436 Если ( !Objects || Objects->Contains( Filter ) )
438   Вызывает UpdateVisualDisplay()
```

<a id="sym-189863"></a>

## SDataprepStringFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.cpp, строка 443 · function

```
void SDataprepStringFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами  Filter . Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает Collector.AddReferencedObject( Filter )
```

<a id="sym-189864"></a>

## SDataprepStringFilter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 23 · function

```
SDataprepStringFilter::SLATE_BEGIN_ARGS(SDataprepStringFilter)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-189865"></a>

## SDataprepStringFilter::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 24 · prototype

```
SDataprepStringFilter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189866"></a>

## SDataprepStringFilter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 26 · prototype

```
void SDataprepStringFilter::Construct(const FArguments & InArgs,FilterType & InFilter)
```

[Разбор связанной реализации](symbols-0190.md#sym-189840)

<a id="sym-189867"></a>

## SDataprepStringFilter::~SDataprepStringFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 28 · prototype

```
SDataprepStringFilter::~SDataprepStringFilter()
```

[Разбор связанной реализации](symbols-0190.md#sym-189841)

<a id="sym-189868"></a>

## SDataprepStringFilter::UpdateVisualDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 32 · prototype

```
void SDataprepStringFilter::UpdateVisualDisplay()
```

[Разбор связанной реализации](symbols-0190.md#sym-189842)

<a id="sym-189869"></a>

## SDataprepStringFilter::OnGenerateWidgetForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 38 · prototype

```
TSharedRef<SWidget> SDataprepStringFilter::OnGenerateWidgetForMatchingCriteria(TSharedPtr<FListEntry> ListEntry) const
```

[Разбор связанной реализации](symbols-0190.md#sym-189848)

Комментарий исходника

```
Those function are for the string matching criteria display
```

<a id="sym-189870"></a>

## SDataprepStringFilter::GetSelectedCriteriaText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 39 · prototype

```
FText SDataprepStringFilter::GetSelectedCriteriaText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189849)

<a id="sym-189871"></a>

## SDataprepStringFilter::GetSelectedCriteriaTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 40 · prototype

```
FText SDataprepStringFilter::GetSelectedCriteriaTooltipText() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189850)

<a id="sym-189872"></a>

## SDataprepStringFilter::OnSelectedCriteriaChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 41 · prototype

```
void SDataprepStringFilter::OnSelectedCriteriaChanged(TSharedPtr<FListEntry> ListEntry,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189855)

<a id="sym-189873"></a>

## SDataprepStringFilter::OnCriteriaComboBoxOpenning

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 42 · prototype

```
void SDataprepStringFilter::OnCriteriaComboBoxOpenning()
```

[Разбор связанной реализации](symbols-0190.md#sym-189851)

<a id="sym-189874"></a>

## SDataprepStringFilter::OnGetContextMenuForMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 43 · prototype

```
TSharedPtr<SWidget> SDataprepStringFilter::OnGetContextMenuForMatchingCriteria()
```

[Разбор связанной реализации](symbols-0190.md#sym-189852)

<a id="sym-189875"></a>

## SDataprepStringFilter::OnGetContextMenuForMatchInArray

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 44 · prototype

```
TSharedPtr<SWidget> SDataprepStringFilter::OnGetContextMenuForMatchInArray()
```

[Разбор связанной реализации](symbols-0190.md#sym-189853)

<a id="sym-189876"></a>

## SDataprepStringFilter::GetUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 47 · prototype

```
FText SDataprepStringFilter::GetUserString() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189856)

Комментарий исходника

```
This function is for the string that will be compare against the fetched string
```

<a id="sym-189877"></a>

## SDataprepStringFilter::OnUserStringChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 48 · prototype

```
void SDataprepStringFilter::OnUserStringChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0190.md#sym-189857)

<a id="sym-189878"></a>

## SDataprepStringFilter::OnUserStringComitted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 49 · prototype

```
void SDataprepStringFilter::OnUserStringComitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189859)

<a id="sym-189879"></a>

## SDataprepStringFilter::OnUserStringArrayPropertyChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 50 · prototype

```
void SDataprepStringFilter::OnUserStringArrayPropertyChanged(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189860)

<a id="sym-189880"></a>

## SDataprepStringFilter::OnMatchInArrayClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 51 · prototype

```
FReply SDataprepStringFilter::OnMatchInArrayClicked()
```

[Разбор связанной реализации](symbols-0190.md#sym-189854)

<a id="sym-189881"></a>

## SDataprepStringFilter::ExtendContextMenuForUserStringBox

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 53 · prototype

```
void SDataprepStringFilter::ExtendContextMenuForUserStringBox(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0190.md#sym-189858)

<a id="sym-189882"></a>

## SDataprepStringFilter::OnGetContextMenuForUserString

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 54 · prototype

```
TSharedPtr<SWidget> SDataprepStringFilter::OnGetContextMenuForUserString()
```

[Разбор связанной реализации](symbols-0190.md#sym-189861)

<a id="sym-189883"></a>

## SDataprepStringFilter::OnParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 56 · prototype

```
void SDataprepStringFilter::OnParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189862)

<a id="sym-189884"></a>

## SDataprepStringFilter::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 59 · prototype

```
void SDataprepStringFilter::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189863)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-189885"></a>

## SDataprepStringFilter::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepGraph/SDataprepStringFilter.h, строка 60 · function

```
FString SDataprepStringFilter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepStringFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("SDataprepStringFilter")
```

<a id="sym-189886"></a>

## DataprepWidgetUtils::SCustomSplitter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 33 · function

```
DataprepWidgetUtils::SCustomSplitter::SLATE_BEGIN_ARGS(SCustomSplitter)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-189887"></a>

## DataprepWidgetUtils::SCustomSplitter::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 34 · prototype

```
DataprepWidgetUtils::SCustomSplitter::SLATE_ARGUMENT(TSharedPtr<SWidget>,NameWidget)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189888"></a>

## DataprepWidgetUtils::SCustomSplitter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 39 · function

```
void DataprepWidgetUtils::SCustomSplitter::Construct(const FArguments & InArgs)
```

AST · строки 39–72

```
41 Объявляет — SSplitter::FArguments Args;
43 Вызывает SSplitter::Construct(Args .Style(FAppStyle::Get(), "DetailsView.Splitter") .PhysicalSplitterHandleSize(1.0f) .HitDetectionSplitterHandleSize(5.0f) .ResizeMode( ESplitterResizeMode::Fill ))
49 Записывает в ColumnSizeData значение InArgs._ColumnSizeData
51 Операция — AddSlot() .Value(ColumnSizeData->GetNameColumnWidth()) .OnSlotResized(ColumnSizeData->GetOnNameColumnResized()) [ InArgs._NameWidget.ToSharedRef() ]
58 Операция — AddSlot() .Value(InArgs._ColumnSizeData->GetValueColumnWidth()) .OnSlotResized(ColumnSizeData->GetOnValueColumnResized()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding( 5.0f, 2.5f, 2.0f, 2.5f ) .HAlign( HAlign_Fill ) .VAlign( VAlign_Fill ) .FillWidth(1.f) [ InArgs._ValueWidget.ToSharedRef() ] ]
```

<a id="sym-189889"></a>

## DataprepWidgetUtils::SCustomSplitter::OnArrangeChildren

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 74 · function

```
void DataprepWidgetUtils::SCustomSplitter::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 74–94

```
76 Если (Children.Num() > 1)
78   Объявляет — const SSplitter::FSlot& LeftChild = Children[0];
80   Объявляет — const FVector2D AllottedSize = AllottedGeometry.GetLocalSize();
82   Объявляет — FVector2D LocalPosition = FVector2D::ZeroVector;
83   Объявляет — FVector2D LocalSize(AllottedSize.X * ColumnSizeData->GetNameColumnWidth().Get(0), AllottedSize.Y);
85   Вызывает ArrangedChildren.AddWidget( EVisibility::Visible, AllottedGeometry.MakeChild( LeftChild.GetWidget(), LocalPosition, LocalSize ))
87   Объявляет — const SSplitter::FSlot& RightChild = Children[1];
89   Записывает в LocalPosition значение FVector2D(LocalSize.X, 0.f)
90   Записывает в LocalSize.X значение AllottedSize.X * ColumnSizeData->GetValueColumnWidth().Get(0)
92   Вызывает ArrangedChildren.AddWidget( EVisibility::Visible, AllottedGeometry.MakeChild( RightChild.GetWidget(), LocalPosition, LocalSize ))
```

<a id="sym-189890"></a>

## DataprepWidgetUtils::CreatePropertyWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 100 · function

```
TSharedRef<SWidget> DataprepWidgetUtils::CreatePropertyWidget(TSharedPtr<SWidget> NameWidget,TSharedPtr<SWidget> ValueWidget,TSharedPtr<FDetailColumnSizeData> ColumnSizeData,float Spacing,bool bResizableColumn=true)
```

AST · строки 100–148

```
102 Если (bResizableColumn)
104   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0.0f, 0.0f, 0.0f, Spacing) [ SNew(SCustomSplitter) .NameWidget(NameWidget) .ValueWidget(ValueWidget) .ColumnSizeData(ColumnSizeData) ]
117 Иначе
119   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.0f, 0.0f, 0.0f, Spacing) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ NameWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .Padding(5.0f, 2.5f, 2.0f, 2.5f) [ SNew(DataprepWidgetUtils::SConstrainedBox) [ ValueWidget.ToSharedRef() ] ] ] ]
```

<a id="sym-189891"></a>

## SDataprepCategoryWidget::ToggleExpansion

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 153 · function

```
void SDataprepCategoryWidget::ToggleExpansion()
```

AST · строки 153–157

```
155 Записывает в bIsExpanded значение !bIsExpanded
156 Вызывает CategoryContent->SetVisibility(bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed)
```

<a id="sym-189892"></a>

## SDataprepCategoryWidget::GetBackgroundImage

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 159 · function

```
const FSlateBrush * SDataprepCategoryWidget::GetBackgroundImage() const
```

AST · строки 159–169

```
161 Если (IsHovered())
163   Возвращает bIsExpanded ? FAppStyle::GetBrush("DetailsView.CategoryTop_Hovered") : FAppStyle::GetBrush("DetailsView.CollapsedCategory_Hovered")
165 Иначе
167   Возвращает bIsExpanded ? FAppStyle::GetBrush("DetailsView.CategoryTop") : FAppStyle::GetBrush("DetailsView.CollapsedCategory")
```

<a id="sym-189893"></a>

## SDataprepCategoryWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 171 · function

```
void SDataprepCategoryWidget::Construct(const FArguments & InArgs,TSharedRef<SWidget> InContent,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 171–245

```
173 Объявляет — const float MyContentTopPadding = 2.0f;
174 Объявляет — const float MyContentBottomPadding = 2.0f;
176 Объявляет — const float ChildSlotPadding = 2.0f;
177 Объявляет — const float BorderVerticalPadding = 3.0f;
179 Записывает в CategoryContent значение InContent
181 Объявляет — TSharedPtr<SWidget> TitleDetail = InArgs._TitleDetail;
182 Если ( !TitleDetail.IsValid() )
184   Записывает в TitleDetail значение SNullWidget::NullWidget
187 Объявляет — TSharedPtr<SHorizontalBox> TitleHeader = SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign( VAlign_Center ) .Padding( 2.0f, MyContentTopPadding, 2.0f, MyContentBottomPadding ) .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) ] + SHorizontalBox::Slot() .VAlign( VAlign_Center ) .AutoWidth() .Padding( 0.0f, 8.0f ) [ SNew(STextBlock) .Text( InArgs._Title ) .Font( FAppStyle::GetFontStyle("DetailsView.CategoryFontStyle") ) .ShadowOffset( FVector2D( 1.0f, 1.0f ) ) ];
206 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew( SBorder ) .BorderImage( this, &SDataprepCategoryWidget::GetBackgroundImage ) .Padding( FMargin( 0.0f, BorderVerticalPadding, 16.0f, BorderVerticalPadding ) ) .BorderBackgroundColor( FLinearColor( .6f, .6f, .6f, 1.0f ) ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth( 0.5f ) .HAlign( EHorizontalAlignment::HAlign_Left ) [ TitleHeader.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth( 0.5f ) .HAlign( EHorizontalAlignment::HAlign_Right ) [ TitleDetail.ToSharedRef() ] ] ] + SVerticalBox::Slot() .AutoHeight() [ CategoryContent.ToSharedRef() ] ]
239 Вызывает STableRow< TSharedPtr< EDataprepCategory > >::ConstructInternal( STableRow::FArguments() .Style( FAppStyle::Get(), "DetailsView.TreeView.TableRow" ) .ShowSelection( false ), InOwnerTableView )
```

<a id="sym-189894"></a>

## SDataprepDetailsView::CreateDefaultWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 247 · function

```
void SDataprepDetailsView::CreateDefaultWidget(int32 Index,TSharedPtr<SWidget> & NameWidget,TSharedPtr<SWidget> & ValueWidget,float LeftPadding,const FDataprepParameterizationContext & ParameterizationContext,bool bAddExpander,bool bChildNode)
```

AST · строки 247–389

```
249 Объявляет — TSharedRef<SHorizontalBox> NameColumn = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand);
252 Вызывает NameWidget->SetClipping( EWidgetClipping::OnDemand )
254 Если ( bAddExpander && StringArrayDetailedObject )
256   Операция — NameColumn->AddSlot() .AutoWidth() .VAlign( VAlign_Center ) [ SNew( SButton ) .ButtonStyle( FAppStyle::Get(), "FlatButton.Primary" ) .ButtonColorAndOpacity( FLinearColor::Transparent ) .ForegroundColor( FLinearColor::White ) .ContentPadding( FMargin(6, 2) ) .Cursor( EMouseCursor::Default ) .Content() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "ContentBrowser.TopBar.Font") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.10")) .Text_Lambda( [this](){ return StringArrayDetailedObject->bExpanded ? FEditorFontGlyphs::Caret_Down: FEditorFontGlyphs::Caret_Right; } ) ] .OnClicked_Lambda( [this]() { StringArrayDetailedObject->bExpanded = !StringArrayDetailedObject->bExpanded; return (FReply::Handled()); } ) ]
282 Операция — NameColumn->AddSlot() .VAlign(VAlign_Fill) .HAlign(HAlign_Left) .Padding(FMargin(LeftPadding, 0.f, 0.f, 0.f)) [ NameWidget.ToSharedRef() ]
290 Если ( ParameterizationContext.State == EParametrizationState::IsParameterized )
292   Операция — NameColumn->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(FMargin(5.f, 0.f, 5.f, 0.f)) .AutoWidth() [ SNew(SDataprepParameterizationLinkIcon, DataprepAssetForParameterization.Get(), DetailedObjectAsParameterizable, ParameterizationContext.PropertyChain) ]
302 Объявляет — FOnContextMenuOpening OnContextMenuOpening;
304 Если ( ParameterizationContext.State == EParametrizationState::IsParameterized || ParameterizationContext.State == EParametrizationState::CanBeParameterized )
306   Вызывает OnContextMenuOpening.BindLambda( [this, InPropertyChain = ParameterizationContext.PropertyChain] () -> TSharedPtr<SWidget> { if ( UDataprepAsset * DataprepAsset = DataprepAssetForParameterization.Get() ) { if ( DetailedObjectAsParameterizable ) { FMenuBuilder MenuBuilder(true, nullptr); FDataprepEditorUtils::PopulateMenuForParameterization(MenuBuilder, *DataprepAsset, *DetailedObjectAsParameterizable, InPropertyChain); return MenuBuilder.MakeWidget(); } } return TSharedPtr<SWidget>(); })
321 Операция — GridPanel->AddSlot(0, Index) [ SNew(SDataprepContextMenuOverride) .OnContextMenuOpening(OnContextMenuOpening) .Visibility_Lambda([this, bChildNode]() -> EVisibility { if ( bChildNode && StringArrayDetailedObject ) { return StringArrayDetailedObject->bExpanded ? EVisibility::Visible : EVisibility::Collapsed; } return EVisibility::Visible; }) [ DataprepWidgetUtils::CreatePropertyWidget( NameColumn, ValueWidget, ColumnSizeData, Spacing, bResizableColumn ) ] ]
338 Если (bColumnPadding)
341   Операция — GridPanel->AddSlot(1, Index) .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .IsFocusable(false) .Visibility(EVisibility::Hidden) .IsEnabled(false) .VAlign(VAlign_Top) .Content() [ SNew(STextBlock) .Font(FDataprepEditorUtils::GetGlyphFont()) .ColorAndOpacity(FLinearColor::Transparent) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] ]
365   Операция — GridPanel->AddSlot(2, Index) .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .IsFocusable(false) .Visibility(EVisibility::Hidden) .IsEnabled(false) .VAlign(VAlign_Top) .Content() [ SNew(STextBlock) .Font(FDataprepEditorUtils::GetGlyphFont()) .ColorAndOpacity(FLinearColor::Transparent) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] ]
```

<a id="sym-189895"></a>

## SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 271 · function

```
SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0102()
```

Лямбда AST · строки 271–271

```
271 Захват лямбды — [this]
271 Возвращает StringArrayDetailedObject->bExpanded ? FEditorFontGlyphs::Caret_Down: FEditorFontGlyphs::Caret_Right
```

<a id="sym-189896"></a>

## SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 274 · function

```
SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0202()
```

Лямбда AST · строки 274–277

```
273 Захват лямбды — [this]
275 Записывает в StringArrayDetailedObject->bExpanded значение !StringArrayDetailedObject->bExpanded
276 Возвращает (FReply::Handled())
```

<a id="sym-189897"></a>

## SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0302

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 307 · function

```
TSharedPtr<SWidget> SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0302()
```

Лямбда AST · строки 307–318

```
306 Захват лямбды — [this, InPropertyChain = ParameterizationContext.PropertyChain]
308 Если ( UDataprepAsset * DataprepAsset = DataprepAssetForParameterization.Get() )
310   Если ( DetailedObjectAsParameterizable )
312     Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
313     Вызывает FDataprepEditorUtils::PopulateMenuForParameterization(MenuBuilder, *DataprepAsset, *DetailedObjectAsParameterizable, InPropertyChain)
314     Возвращает MenuBuilder.MakeWidget()
317 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-189898"></a>

## SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0402

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 326 · function

```
EVisibility SDataprepDetailsView::CreateDefaultWidget::__anon649b565d0402()
```

Лямбда AST · строки 326–332

```
325 Захват лямбды — [this, bChildNode]
327 Если ( bChildNode && StringArrayDetailedObject )
329   Возвращает StringArrayDetailedObject->bExpanded ? EVisibility::Visible : EVisibility::Collapsed
331 Возвращает EVisibility::Visible
```

<a id="sym-189899"></a>

## SDataprepDetailsView::OnPropertyChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 391 · function

```
void SDataprepDetailsView::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 391–401

```
393 Перебор — for (const TSharedPtr< IPropertyHandle >& PropertyHandle : TrackedProperties)
395   Если (PropertyHandle->GetProperty() == InEvent.Property)
397     Вызывает ForceRefresh()
398     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-189900"></a>

## SDataprepDetailsView::OnObjectReplaced

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 403 · function

```
void SDataprepDetailsView::OnObjectReplaced(const TMap<UObject *,UObject * > & ReplacementObjectMap)
```

AST · строки 403–415

```
405 Если ( UObject * const* ObjectPtr = ReplacementObjectMap.Find( DetailedObject ) )
407   Записывает в DetailedObject значение *ObjectPtr
408   Если ( DetailedObject->IsA<UDataprepParameterizableObject>() )
410     Записывает в DetailedObjectAsParameterizable значение StaticCastPtr<UDataprepParameterizableObject>(DetailedObject)
413   Вызывает ForceRefresh()
```

<a id="sym-189901"></a>

## SDataprepDetailsView::ForceRefresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 417 · function

```
void SDataprepDetailsView::ForceRefresh()
```

AST · строки 417–424

```
419 Если (Generator.IsValid())
421   Вызывает Generator->SetObjects({ DetailedObject })
423 Вызывает Construct()
```

<a id="sym-189902"></a>

## SDataprepDetailsView::OnDataprepParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 426 · function

```
void SDataprepDetailsView::OnDataprepParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

AST · строки 426–432

```
428 Если ( !Objects || Objects->Contains( DetailedObjectAsParameterizable ) )
430   Вызывает ForceRefresh()
```

<a id="sym-189903"></a>

## SDataprepDetailsView::OnObjectTransacted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 434 · function

```
void SDataprepDetailsView::OnObjectTransacted(UObject * Object,const class FTransactionObjectEvent & TransactionObjectEvent)
```

AST · строки 434–441

```
437 Если ( Object == DetailedObject || ( DetailedObject && DetailedObject->GetOuter() == Object ) )
439   Вызывает ForceRefresh()
```

<a id="sym-189904"></a>

## SDataprepDetailsView::AddWidgets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 443 · function

```
void SDataprepDetailsView::AddWidgets(const TArray<TSharedRef<IDetailTreeNode>> & DetailTree,int32 & Index,float LeftPadding,const FDataprepParameterizationContext & InParameterizationContext,bool bChildNodes)
```

AST · строки 443–603

```
445 Объявляет — auto IsDetailNodeDisplayable = []( const TSharedPtr< IPropertyHandle >& PropertyHandle) { if(PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() && PropertyHandle->IsEditable()) { FProperty* Property = PropertyHandle->GetProperty(); if ( Property ) { if ( FFieldVariant Outer = Property->GetOwnerVariant() ) { // if the outer is a container property (array,set or map) it's editable even without the proper flags. //UClass* OuterClass = Outer->GetClass(); if (Outer.IsA<FArrayProperty>() || Outer.IsA<FSetProperty>() || Outer.IsA<FMapProperty>() ) { return true; } } return Property && !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && Property->HasAnyPropertyFlags(CPF_Edit); } } // Ok to display DetailNode without property because at this stage the parent property was displayable return true; };
471 Объявляет — auto IsDetailNodeDisplayableContainerProperty = []( const TSharedPtr< IPropertyHandle >& PropertyHandle) { if( PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() && PropertyHandle->IsEditable() ) { if ( FProperty* Property = PropertyHandle->GetProperty() ) { FFieldClass* PropertyClass = Property->GetClass(); if ( PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass() ) { return !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && Property->HasAnyPropertyFlags(CPF_Edit); } } } return false; };
488 Перебор — for( const TSharedRef< IDetailTreeNode >& ChildNode : DetailTree )
490   Объявляет — TSharedPtr< IPropertyHandle > PropertyHandle = ChildNode->CreatePropertyHandle();
491   Объявляет — FDataprepParameterizationContext CurrentParameterizationContext = FDataprepParameterizationUtils::CreateContext( PropertyHandle, InParameterizationContext );
492   Если ( CurrentParameterizationContext.State == EParametrizationState::CanBeParameterized )
494     Если ( UDataprepAsset* DataprepAsset = DataprepAssetForParameterization.Get() )
496       Если ( DataprepAsset->IsObjectPropertyBinded( DetailedObjectAsParameterizable, CurrentParameterizationContext.PropertyChain ) )
498         Записывает в CurrentParameterizationContext.State значение EParametrizationState::IsParameterized
504   Если ( ChildNode->GetNodeType() == EDetailNodeType::Category )
506     Если ( Index > 0 )
508       Операция — GridPanel->AddSlot( 0, Index ) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(SSpacer) .Size( FVector2D( 0.f, 10.f ) ) ] ]
519       Операция — Index++
522     Объявляет — TArray< TSharedRef< IDetailTreeNode > > Children;
523     Вызывает ChildNode->GetChildren( Children )
524     Вызывает AddWidgets( Children, Index, LeftPadding, CurrentParameterizationContext )
526   Иначе
526     Если ( IsDetailNodeDisplayableContainerProperty( PropertyHandle ) )
528       Объявляет — TSharedPtr< IDetailPropertyRow > DetailPropertyRow = ChildNode->GetRow();
529       Если ( DetailPropertyRow.IsValid() )
531         Объявляет — FDetailWidgetRow Row;
532         Объявляет — TSharedPtr< SWidget > NameWidget;
533         Объявляет — TSharedPtr< SWidget > ValueWidget;
534         Вызывает DetailPropertyRow->GetDefaultWidgets( NameWidget, ValueWidget, Row, true )
536         Объявляет — TArray< TSharedRef< IDetailTreeNode > > Children;
537         Вызывает ChildNode->GetChildren( Children )
539         Вызывает CreateDefaultWidget( Index, NameWidget, ValueWidget, LeftPadding, CurrentParameterizationContext, Children.Num() > 0, false )
540         Операция — Index++
542         Если ( Children.Num() > 0 )
545           Вызывает AddWidgets( Children, Index, LeftPadding + 10.f, CurrentParameterizationContext, true )
548         Вызывает TrackedProperties.Add( PropertyHandle )
551     Иначе
551       Если ( IsDetailNodeDisplayable( PropertyHandle ) )
553         Объявляет — TSharedPtr< SWidget > NameWidget;
554         Объявляет — TSharedPtr< SWidget > ValueWidget;
555         Объявляет — EHorizontalAlignment HAlign;
556         Объявляет — EVerticalAlignment VAlign;
558         Объявляет — TSharedPtr< IDetailPropertyRow > DetailPropertyRow = ChildNode->GetRow();
559         Если ( DetailPropertyRow.IsValid() )
561           Объявляет — FDetailWidgetRow Row;
562           Вызывает DetailPropertyRow->GetDefaultWidgets( NameWidget, ValueWidget, Row, true )
563           Записывает в HAlign значение Row.ValueWidget.HorizontalAlignment
564           Записывает в VAlign значение Row.ValueWidget.VerticalAlignment
566         Иначе
568           Объявляет — FNodeWidgets NodeWidgets = ChildNode->CreateNodeWidgets();
570           Записывает в NameWidget значение NodeWidgets.NameWidget
571           Записывает в ValueWidget значение NodeWidgets.ValueWidget
572           Записывает в HAlign значение NodeWidgets.ValueWidgetLayoutData.HorizontalAlignment
573           Записывает в VAlign значение NodeWidgets.ValueWidgetLayoutData.VerticalAlignment
576         Если ( NameWidget.IsValid() && ValueWidget.IsValid() )
578           Вызывает CreateDefaultWidget( Index, NameWidget, ValueWidget, LeftPadding, CurrentParameterizationContext, false, bChildNodes )
579           Операция — Index++
581           Объявляет — bool bDisplayChildren = true;
584           Если ( PropertyHandle.IsValid() )
586             Объявляет — FVector DummyVec;
587             Объявляет — FVector2D DummyVec2D;
589             Обновляет bDisplayChildren операцией &= с PropertyHandle->GetValue( DummyVec ) == FPropertyAccess::Fail
590             Обновляет bDisplayChildren операцией &= с PropertyHandle->GetValue( DummyVec2D ) == FPropertyAccess::Fail
593           Объявляет — TArray< TSharedRef< IDetailTreeNode > > Children;
594           Вызывает ChildNode->GetChildren( Children )
595           Если ( bDisplayChildren && Children.Num() > 0 )
598             Вызывает AddWidgets( Children, Index, LeftPadding + 10.f, CurrentParameterizationContext )
```

<a id="sym-189905"></a>

## SDataprepDetailsView::AddWidgets::__anon649b565d0502

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 446 · function

```
SDataprepDetailsView::AddWidgets::__anon649b565d0502( const TSharedPtr< IPropertyHandle >& PropertyHandle)
```

Лямбда AST · строки 446–469

```
445 Захват лямбды — []
447 Если (PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() && PropertyHandle->IsEditable())
449   Объявляет — FProperty* Property = PropertyHandle->GetProperty();
451   Если ( Property )
453     Если ( FFieldVariant Outer = Property->GetOwnerVariant() )
457       Если (Outer.IsA<FArrayProperty>() || Outer.IsA<FSetProperty>() || Outer.IsA<FMapProperty>() )
459         Возвращает true
463     Возвращает Property && !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && Property->HasAnyPropertyFlags(CPF_Edit)
468 Возвращает true
```

<a id="sym-189906"></a>

## SDataprepDetailsView::AddWidgets::__anon649b565d0602

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 472 · function

```
SDataprepDetailsView::AddWidgets::__anon649b565d0602( const TSharedPtr< IPropertyHandle >& PropertyHandle)
```

Лямбда AST · строки 472–486

```
471 Захват лямбды — []
473 Если ( PropertyHandle.IsValid() && PropertyHandle->IsValidHandle() && PropertyHandle->IsEditable() )
475   Если ( FProperty* Property = PropertyHandle->GetProperty() )
477     Объявляет — FFieldClass* PropertyClass = Property->GetClass();
478     Если ( PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass() )
480       Возвращает !Property->HasAnyPropertyFlags(CPF_DisableEditOnInstance) && Property->HasAnyPropertyFlags(CPF_Edit)
485 Возвращает false
```

<a id="sym-189907"></a>

## SDataprepDetailsView::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 605 · function

```
void SDataprepDetailsView::Construct(const FArguments & InArgs)
```

AST · строки 605–641

```
607 Записывает в DetailedObject значение InArgs._Object
608 Записывает в Spacing значение InArgs._Spacing
609 Записывает в bColumnPadding значение InArgs._ColumnPadding
610 Записывает в bResizableColumn значение InArgs._ResizableColumn
612 Записывает в StringArrayDetailedObject значение Cast<UDataprepStringFilterMatchingArray>( DetailedObject )
614 Если ( InArgs._ColumnSizeData.IsValid() )
616   Записывает в ColumnSizeData значение InArgs._ColumnSizeData
618 Иначе
620   Записывает в ColumnSizeData значение MakeShared<FDetailColumnSizeData>()
623 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
625 Объявляет — FPropertyRowGeneratorArgs Args;
626 Записывает в Generator значение PropertyEditorModule.CreatePropertyRowGenerator(Args)
628 Если ( DetailedObject != nullptr )
630   Объявляет — TArray< UObject* > Objects;
631   Вызывает Objects.Add( DetailedObject )
632   Вызывает Generator->SetObjects( Objects )
635 Записывает в OnPropertyChangedHandle значение Generator->OnFinishedChangingProperties().AddSP( this, &SDataprepDetailsView::OnPropertyChanged )
637 Записывает в OnObjectReplacedHandle значение FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &SDataprepDetailsView::OnObjectReplaced)
638 Записывает в OnObjectTransactedHandle значение FCoreUObjectDelegates::OnObjectTransacted.AddSP( this, &SDataprepDetailsView::OnObjectTransacted )
640 Вызывает Construct()
```

<a id="sym-189908"></a>

## SDataprepDetailsView::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 643 · function

```
void SDataprepDetailsView::Construct()
```

AST · строки 643–706

```
645 Вызывает TrackedProperties.Reset()
646 Вызывает DataprepAssetForParameterization.Reset()
648 Если ( DetailedObject )
650   Объявляет — UDataprepAsset* DataprepAsset = FDataprepParameterizationUtils::GetDataprepAssetForParameterization( DetailedObject );
651   Если ( DataprepAsset )
653     Записывает в OnDataprepParameterizationStatusForObjectsChangedHandle значение DataprepAsset->OnParameterizedObjectsStatusChanged.AddSP( this, &SDataprepDetailsView::OnDataprepParameterizationStatusForObjectsChanged )
656   Если ( DetailedObject->IsA<UDataprepParameterizableObject>() )
658     Записывает в DetailedObjectAsParameterizable значение StaticCastPtr<UDataprepParameterizableObject>(DetailedObject)
661   Объявляет — FDataprepParameterizationContext ParameterizationContext;
662   Записывает в ParameterizationContext.State значение DataprepAsset && DetailedObjectAsParameterizable ? EParametrizationState::CanBeParameterized : EParametrizationState::InvalidForParameterization
663   Записывает в DataprepAssetForParameterization значение DataprepAsset
665   Записывает в GridPanel значение SNew(SGridPanel).FillColumn( 0.0f, 1.0f )
666   Объявляет — TArray< TSharedRef< IDetailTreeNode > > RootNodes = Generator->GetRootTreeNodes();
668   Объявляет — int32 Index = 0;
669   Вызывает AddWidgets(RootNodes, Index, 0.f, ParameterizationContext)
671   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(1.f, 5.0f) [ GridPanel.ToSharedRef() ] ]
681 Иначе
683   Объявляет — FText ErrorText = LOCTEXT( "DataprepSlateHelper_InvalidDetailedObject", "Error: Not a valid Object" );
685   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .FillWidth(1.0f) [ SNew(STextBlock) .Font( IDetailLayoutBuilder::GetDetailFontBold() ) .Text( ErrorText ) .Margin(FMargin( 5.0f, 5.0f, 0.0f, 0.0f ) ) .ColorAndOpacity( FLinearColor(1,0,0,1) ) ] ] ]
```

<a id="sym-189909"></a>

## SDataprepDetailsView::~SDataprepDetailsView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 708 · function

```
SDataprepDetailsView::~SDataprepDetailsView()
```

AST · строки 708–719

```
710 Вызывает Generator->OnFinishedChangingProperties().Remove( OnPropertyChangedHandle )
712 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.Remove( OnObjectReplacedHandle )
713 Вызывает FCoreUObjectDelegates::OnObjectTransacted.Remove( OnObjectTransactedHandle )
715 Если ( UDataprepAsset* DataprepAsset = DataprepAssetForParameterization.Get() )
717   Вызывает DataprepAsset->OnParameterizedObjectsStatusChanged.Remove( OnDataprepParameterizationStatusForObjectsChangedHandle )
```

<a id="sym-189910"></a>

## SDataprepDetailsView::SetObjectToDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 721 · function

```
void SDataprepDetailsView::SetObjectToDisplay(UObject & Object)
```

AST · строки 721–733

```
723 Объявляет — UObject* NewObjectToDisplay = &Object;
724 Если ( DetailedObject != NewObjectToDisplay )
726   Записывает в DetailedObject значение NewObjectToDisplay
727   Если ( DetailedObject->IsA<UDataprepParameterizableObject>() )
729     Записывает в DetailedObjectAsParameterizable значение StaticCastPtr<UDataprepParameterizableObject>(DetailedObject)
731   Вызывает ForceRefresh()
```

<a id="sym-189911"></a>

## SDataprepDetailsView::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 735 · function

```
void SDataprepDetailsView::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 735–746

```
737 Вызывает Collector.AddReferencedObject( DetailedObject )
738 Вызывает Collector.AddReferencedObject( DetailedObjectAsParameterizable )
739 Перебор — for (const TSharedPtr< IPropertyHandle >& PropertyHandle : TrackedProperties)
741   Если (FProperty* Property = PropertyHandle->GetProperty())
743     Вызывает Property->AddReferencedObjects(Collector)
```

<a id="sym-189912"></a>

## SDataprepContextMenuOverride::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 748 · function

```
void SDataprepContextMenuOverride::Construct(const FArguments & InArgs)
```

AST · строки 748–756

```
750 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
752 Операция — ChildSlot [ InArgs._DefaultSlot.Widget ]
```

<a id="sym-189913"></a>

## SDataprepContextMenuOverride::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 758 · function

```
FReply SDataprepContextMenuOverride::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 758–779

```
760 Если ( MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnContextMenuOpening.IsBound() )
762   Объявляет — TSharedPtr<SWidget> ContextMenu = OnContextMenuOpening.Execute();
763   Если ( ContextMenu )
765     Объявляет — FWidgetPath WidgetPath = MouseEvent.GetEventPath() ? *MouseEvent.GetEventPath() : FWidgetPath();
766     Вызывает FSlateApplication::Get().PushMenu( AsShared(), WidgetPath, ContextMenu.ToSharedRef(), MouseEvent.GetScreenSpacePosition(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
774     Возвращает FReply::Handled()
778 Возвращает FReply::Unhandled()
```

<a id="sym-189914"></a>

## SDataprepInstanceParentWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 781 · function

```
void SDataprepInstanceParentWidget::Construct(const FArguments & InArgs)
```

AST · строки 781–836

```
783 Записывает в DataprepInstancePtr значение InArgs._DataprepInstance
784 Если (!DataprepInstancePtr.IsValid())
786   Завершает вызов без значения
789 Записывает в ColumnSizeData значение InArgs._ColumnSizeData
791 Объявляет — TSharedRef<SWidget> NameWidget = SNew(SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(FMargin(0.f, 0.f, 0.f, 0.f)) [ SNew( STextBlock ) .Text( LOCTEXT("DataprepInstanceParentWidget_Parent_Label", "Parent") ) .Font( IDetailLayoutBuilder::GetDetailFont() ) ];
803 Объявляет — TSharedRef<SWidget> ValueWidget = SNew( SObjectPropertyEntryBox ) .AllowedClass( UDataprepAssetInterface::StaticClass() ) .OnObjectChanged( this, &SDataprepInstanceParentWidget::SetDataprepInstanceParent ) .OnShouldFilterAsset( this, &SDataprepInstanceParentWidget::ShouldFilterAsset ) .ObjectPath( this, &SDataprepInstanceParentWidget::GetDataprepInstanceParent );
810 Вызывает ValueWidget->SetEnabled( false )
812 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SSpacer) .Size( FVector2D( 200, 10 ) ) ] ] + SVerticalBox::Slot() .AutoHeight() [ DataprepWidgetUtils::CreatePropertyWidget( NameWidget, ValueWidget, ColumnSizeData, 0.0f ) ] ] ]
```

<a id="sym-189915"></a>

## SDataprepInstanceParentWidget::SetDataprepInstanceParent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 838 · function

```
void SDataprepInstanceParentWidget::SetDataprepInstanceParent(const FAssetData & InAssetData)
```

AST · строки 838–848

```
840 Если (UDataprepAssetInstance* DataprepInstance = DataprepInstancePtr.Get())
842   Если ( UDataprepAsset* DataprepAsset = Cast<UDataprepAsset>( InAssetData.GetAsset() ) )
844     Объявляет — const FScopedTransaction Transaction( LOCTEXT("DataprepInstance_SetParent", "Set Parent") );
845     Вызывает DataprepInstance->SetParent( DataprepAsset )
```

<a id="sym-189916"></a>

## SDataprepInstanceParentWidget::GetDataprepInstanceParent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 850 · function

```
FString SDataprepInstanceParentWidget::GetDataprepInstanceParent() const
```

AST · строки 850–863

```
852 Объявляет — FString PathName;
854 Если (UDataprepAssetInstance* DataprepInstance = DataprepInstancePtr.Get())
856   Если (DataprepInstance->GetParent())
858     Записывает в PathName значение DataprepInstance->GetParent()->GetPathName()
862 Возвращает PathName
```

<a id="sym-189917"></a>

## SDataprepInstanceParentWidget::ShouldFilterAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 865 · function

```
bool SDataprepInstanceParentWidget::ShouldFilterAsset(const FAssetData & InAssetData)
```

AST · строки 865–877

```
867 Если (UDataprepAssetInstance* DataprepInstance = DataprepInstancePtr.Get())
869   Если ( InAssetData.GetClass() == UDataprepAssetInterface::StaticClass() )
871     Объявляет — FAssetData CurrentAssetData(DataprepInstance->GetParent());
872     Возвращает CurrentAssetData != InAssetData
876 Возвращает false
```

<a id="sym-189918"></a>

## DataprepWidgetUtils::CreateParameterRow

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.cpp, строка 879 · function

```
TSharedRef<SWidget> DataprepWidgetUtils::CreateParameterRow(TSharedPtr<SWidget> ParameterWidget)
```

AST · строки 879–935

```
881 Возвращает SNew(SGridPanel) .FillColumn(0, 1.0f) + SGridPanel::Slot(0, 0) .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ ParameterWidget.ToSharedRef() ] // Add two more columns to align parameter widget + SGridPanel::Slot(1, 0) .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .IsFocusable(false) .Visibility(EVisibility::Hidden) .IsEnabled(false) .VAlign(VAlign_Top) .Content() [ SNew(STextBlock) .Font(FDataprepEditorUtils::GetGlyphFont()) .ColorAndOpacity(FLinearColor::Transparent) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] ] + SGridPanel::Slot(2, 0) .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() [ SNew(SButton) .IsFocusable(false) .Visibility(EVisibility::Hidden) .IsEnabled(false) .VAlign(VAlign_Top) .Content() [ SNew(STextBlock) .Font(FDataprepEditorUtils::GetGlyphFont()) .ColorAndOpacity(FLinearColor::Transparent) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] ] ]
```

<a id="sym-189919"></a>

## DataprepWidgetUtils::CreateParameterRow

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 25 · prototype

```
TSharedRef<SWidget> DataprepWidgetUtils::CreateParameterRow(TSharedPtr<SWidget> ParameterWidget)
```

[Разбор связанной реализации](symbols-0190.md#sym-189918)

<a id="sym-189920"></a>

## DataprepWidgetUtils::SConstrainedBox::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 31 · function

```
DataprepWidgetUtils::SConstrainedBox::SLATE_BEGIN_ARGS(SConstrainedBox)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-189921"></a>

## DataprepWidgetUtils::SConstrainedBox::SLATE_DEFAULT_SLOT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 32 · function

```
DataprepWidgetUtils::SConstrainedBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 32–41

```
37 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-189922"></a>

## DataprepWidgetUtils::SConstrainedBox::ComputeDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 43 · function

```
FVector2D DataprepWidgetUtils::SConstrainedBox::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

AST · строки 43–49

```
46 Объявляет — const float MinWidthVal = 2000;
47 Объявляет — const FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
48 Возвращает FVector2D(FMath::Max(MinWidthVal, ChildSize.X), ChildSize.Y)
```

<a id="sym-189923"></a>

## SDataprepCategoryWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 66 · function

```
SDataprepCategoryWidget::SLATE_BEGIN_ARGS(SDataprepCategoryWidget)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-189924"></a>

## SDataprepCategoryWidget::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 67 · prototype

```
SDataprepCategoryWidget::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189925"></a>

## SDataprepCategoryWidget::DoesItemHaveChildren

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 74 · function

```
int32 SDataprepCategoryWidget::DoesItemHaveChildren() const
```

AST · строки 74–74

```
74 Возвращает 1
```

<a id="sym-189926"></a>

## SDataprepCategoryWidget::IsItemExpanded

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 75 · function

```
bool SDataprepCategoryWidget::IsItemExpanded() const
```

AST · строки 75–75

```
75 Возвращает bIsExpanded
```

<a id="sym-189927"></a>

## SDataprepCategoryWidget::ToggleExpansion

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 76 · prototype

```
void SDataprepCategoryWidget::ToggleExpansion()
```

[Разбор связанной реализации](symbols-0190.md#sym-189891)

<a id="sym-189928"></a>

## SDataprepCategoryWidget::GetBackgroundImage

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 78 · prototype

```
const FSlateBrush * SDataprepCategoryWidget::GetBackgroundImage() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189892)

<a id="sym-189929"></a>

## SDataprepDetailsView::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 89 · function

```
SDataprepDetailsView::SLATE_BEGIN_ARGS(SDataprepDetailsView)
```

AST · строки 89–94

```
90 Инициализирует — : _Object( nullptr ) , _Spacing(0) , _ColumnPadding(false) , _ResizableColumn(true)
94 Пустое тело функции.
```

<a id="sym-189930"></a>

## SDataprepDetailsView::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 103 · prototype

```
void SDataprepDetailsView::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0190.md#sym-189907)

<a id="sym-189931"></a>

## SDataprepDetailsView::~SDataprepDetailsView

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 105 · prototype

```
SDataprepDetailsView::~SDataprepDetailsView()
```

[Разбор связанной реализации](symbols-0190.md#sym-189909)

<a id="sym-189932"></a>

## SDataprepDetailsView::SetObjectToDisplay

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 107 · prototype

```
void SDataprepDetailsView::SetObjectToDisplay(UObject & Object)
```

[Разбор связанной реализации](symbols-0190.md#sym-189910)

<a id="sym-189933"></a>

## SDataprepDetailsView::ForceRefresh

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 109 · prototype

```
void SDataprepDetailsView::ForceRefresh()
```

[Разбор связанной реализации](symbols-0190.md#sym-189901)

<a id="sym-189934"></a>

## SDataprepDetailsView::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 112 · prototype

```
void SDataprepDetailsView::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0190.md#sym-189911)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-189935"></a>

## SDataprepDetailsView::GetReferencerName

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 113 · function

```
FString SDataprepDetailsView::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SDataprepDetailsView". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает TEXT("SDataprepDetailsView")
```

<a id="sym-189936"></a>

## SDataprepDetailsView::GetDesiredWidth

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 119 · function

```
int32 SDataprepDetailsView::GetDesiredWidth()
```

AST · строки 119–119

```
119 Возвращает DesiredWidth
```

<a id="sym-189937"></a>

## SDataprepDetailsView::SetDesiredWidth

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 120 · function

```
void SDataprepDetailsView::SetDesiredWidth(int32 InDesiredWidth)
```

Выполняет присваивание DesiredWidth из InDesiredWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в DesiredWidth значение InDesiredWidth
```

<a id="sym-189938"></a>

## SDataprepDetailsView::ComputeDesiredSize

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 126 · function

```
FVector2D SDataprepDetailsView::ComputeDesiredSize(float) const
```

AST · строки 126–130

```
128 Объявляет — const FVector2D ChildSize = ChildSlot.GetWidget()->GetDesiredSize();
129 Возвращает FVector2D( DesiredWidth, ChildSize.Y )
```

<a id="sym-189939"></a>

## SDataprepDetailsView::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 135 · prototype

```
void SDataprepDetailsView::Construct()
```

[Разбор связанной реализации](symbols-0190.md#sym-189908)

Комментарий исходника

```
Fills up the details view with the detail nodes created by the property row manager
```

<a id="sym-189940"></a>

## SDataprepDetailsView::AddWidgets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 138 · prototype

```
void SDataprepDetailsView::AddWidgets(const TArray<TSharedRef<class IDetailTreeNode>> & DetailTree,int32 & Index,float LeftPadding,const FDataprepParameterizationContext & ParameterizationContext,bool bChildNodes=false)
```

[Разбор связанной реализации](symbols-0190.md#sym-189904)

Комментарий исходника

```
Add widgets held by array of DetailTreeNode objects
```

<a id="sym-189941"></a>

## SDataprepDetailsView::CreateDefaultWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 148 · prototype

```
void SDataprepDetailsView::CreateDefaultWidget(int32 Index,TSharedPtr<SWidget> & NameWidget,TSharedPtr<SWidget> & ValueWidget,float LeftPadding,const FDataprepParameterizationContext & ParameterizationContext,bool bAddExpander=false,bool bChildNode=false)
```

[Разбор связанной реализации](symbols-0190.md#sym-189894)

Комментарий исходника

```
Inserts a generic widget for a property row into the grid panel
@param Index						Row index in the grid panel
@param NameWidget				The widget used in the name column
@param ValueWidget				The widget used in the value column
@param LeftPadding				The Padding on the left of the row
@param ParameterizationContext	Parameterization context of the associated property
```

<a id="sym-189942"></a>

## SDataprepDetailsView::OnPropertyChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 151 · prototype

```
void SDataprepDetailsView::OnPropertyChanged(const struct FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189899)

Комментарий исходника

```
Callback to track property changes on array properties
```

<a id="sym-189943"></a>

## SDataprepDetailsView::OnObjectReplaced

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 154 · prototype

```
void SDataprepDetailsView::OnObjectReplaced(const TMap<UObject *,UObject * > & ReplacementObjectMap)
```

[Разбор связанной реализации](symbols-0190.md#sym-189900)

Комментарий исходника

```
Callback used to detect the existence of a new object to display after a reinstancing process
```

<a id="sym-189944"></a>

## SDataprepDetailsView::OnDataprepParameterizationStatusForObjectsChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 156 · prototype

```
void SDataprepDetailsView::OnDataprepParameterizationStatusForObjectsChanged(const TSet<UObject * > * Objects)
```

[Разбор связанной реализации](symbols-0190.md#sym-189902)

<a id="sym-189945"></a>

## SDataprepDetailsView::OnObjectTransacted

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 158 · prototype

```
void SDataprepDetailsView::OnObjectTransacted(UObject * Object,const class FTransactionObjectEvent & TransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189903)

<a id="sym-189946"></a>

## SDataprepContextMenuOverride::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 223 · function

```
SDataprepContextMenuOverride::SLATE_BEGIN_ARGS(SDataprepContextMenuOverride)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-189947"></a>

## SDataprepContextMenuOverride::SLATE_DEFAULT_SLOT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 224 · prototype

```
SDataprepContextMenuOverride::SLATE_DEFAULT_SLOT(FArguments,DefaultSlot)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-189948"></a>

## SDataprepContextMenuOverride::OnMouseButtonUp

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 230 · prototype

```
FReply SDataprepContextMenuOverride::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0190.md#sym-189913)

<a id="sym-189949"></a>

## SDataprepInstanceParentWidget::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 240 · function

```
SDataprepInstanceParentWidget::SLATE_BEGIN_ARGS(SDataprepInstanceParentWidget)
```

AST · строки 240–240

```
240 Пустое тело функции.
```

<a id="sym-189950"></a>

## SDataprepInstanceParentWidget::SLATE_ARGUMENT

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 241 · prototype

```
SDataprepInstanceParentWidget::SLATE_ARGUMENT(TSharedPtr<FDetailColumnSizeData>,ColumnSizeData)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-189951"></a>

## SDataprepInstanceParentWidget::SetDataprepInstanceParent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 248 · prototype

```
void SDataprepInstanceParentWidget::SetDataprepInstanceParent(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0190.md#sym-189915)

<a id="sym-189952"></a>

## SDataprepInstanceParentWidget::GetDataprepInstanceParent

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 249 · prototype

```
FString SDataprepInstanceParentWidget::GetDataprepInstanceParent() const
```

[Разбор связанной реализации](symbols-0190.md#sym-189916)

<a id="sym-189953"></a>

## SDataprepInstanceParentWidget::ShouldFilterAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 250 · prototype

```
bool SDataprepInstanceParentWidget::ShouldFilterAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0190.md#sym-189917)

<a id="sym-189954"></a>

## SDataprepInstanceParentWidget::OnLeftColumnResized

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 253 · function

```
void SDataprepInstanceParentWidget::OnLeftColumnResized(float InNewWidth)
```

AST · строки 253–257

```
254 Пустое тело функции.
```

<a id="sym-189955"></a>

## SDataprepInstanceParentWidget::OnGetLeftColumnWidth

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 259 · function

```
float SDataprepInstanceParentWidget::OnGetLeftColumnWidth() const
```

AST · строки 259–259

```
259 Возвращает 1.0f - ColumnWidth
```

<a id="sym-189956"></a>

## SDataprepInstanceParentWidget::OnGetRightColumnWidth

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 260 · function

```
float SDataprepInstanceParentWidget::OnGetRightColumnWidth() const
```

AST · строки 260–260

```
260 Возвращает ColumnWidth
```

<a id="sym-189957"></a>

## SDataprepInstanceParentWidget::OnSetColumnWidth

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/DataprepWidgets.h, строка 261 · function

```
void SDataprepInstanceParentWidget::OnSetColumnWidth(float InWidth)
```

AST · строки 261–261

```
261 Записывает в ColumnWidth значение InWidth < 0.5f ? 0.5f : InWidth
```

<a id="sym-189958"></a>

## SDataprepLinkToParameter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 22 · function

```
void SDataprepLinkToParameter::Construct(const FArguments & InArgs,const TSharedRef<FDataprepParametrizationActionData> & InParameterizationActionData)
```

AST · строки 22–100

```
24 Записывает в ParameterizationActionData значение InParameterizationActionData
27 Если ( ParameterizationActionData->IsValid() )
29   Если ( FProperty* Property = ParameterizationActionData->PropertyChain.Last().CachedProperty.Get() )
31     Объявляет — bool bIsDescribingFullProperty = ParameterizationActionData->PropertyChain.Last().ContainerIndex == INDEX_NONE;
32     Вызывает ParameterizationActionData->DataprepAsset->GetExistingParameterNamesForType( Property, bIsDescribingFullProperty , ValidExistingNames, InvalidNames )
34     Объявляет — FString SuggestedName = ParameterizationActionData->PropertyChain.Last().PropertyName.ToString();
36     Объявляет — bool bIsSuggestedNameValid = !SuggestedName.IsEmpty() && !InvalidNames.Contains( SuggestedName );
37     Объявляет — bool bIsSuggestedNameAParameter = ValidExistingNames.Contains( SuggestedName );
39     Вызывает ShownItems.Reserve( ValidExistingNames.Num() + 1 )
40     Записывает в CreateNewOption значение MakeShared<FString>( LOCTEXT("CreateNewParamerterLabel", "Create New Parameter").ToString() )
41     Если ( bIsSuggestedNameValid && !bIsSuggestedNameAParameter )
43       Вызывает ShownItems.Add( CreateNewOption )
46     Вызывает UnfilteredSuggestions.Reserve( ValidExistingNames.Num() )
47     Перебор — for ( const FString& String : ValidExistingNames )
49       Вызывает UnfilteredSuggestions.Add( MakeShared<FString>( String ) )
52     Вызывает ShownItems.Append( UnfilteredSuggestions )
55     Операция — ChildSlot [ SNew( SBox ) .MinDesiredWidth( 400 ) .MaxDesiredHeight( 400 ) [ SNew( SVerticalBox ) + SVerticalBox::Slot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Top ) .AutoHeight() [ SAssignNew( TextBox, SEditableTextBox ) .Text( FText::FromString( SuggestedName ) ) .HintText( LOCTEXT("ParameterNameHintText", "Enter a parameter name") ) .OnTextChanged( this, &SDataprepLinkToParameter::OnTextChanged ) .OnTextCommitted( this, &SDataprepLinkToParameter::OnTextCommited ) ] + SVerticalBox::Slot() .HAlign( HAlign_Fill ) .VAlign( VAlign_Top ) .Padding( FMargin( 0.f, 5.f, 0.f, 0.f ) ) [ SAssignNew( SuggestionList, SListView<TSharedPtr<FString>> ) .ListItemsSource( &ShownItems ) .OnGenerateRow( this, &SDataprepLinkToParameter::OnGenerateRowForList ) .SelectionMode( ESelectionMode::Single ) .OnSelectionChanged( this, &SDataprepLinkToParameter::OnSelectionChanged ) ] ] ]
87     Если ( !bIsSuggestedNameValid )
89       Если ( SuggestedName.IsEmpty() )
91         Вызывает TextBox->SetError( EmptyNameErrorText.ToString() )
93       Иначе
95         Вызывает TextBox->SetError( InvalidNameErrorText.ToString() )
```

<a id="sym-189959"></a>

## SDataprepLinkToParameter::OnGenerateRowForList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 102 · function

```
TSharedRef<class ITableRow> SDataprepLinkToParameter::OnGenerateRowForList(TSharedPtr<FString> Item,const TSharedRef<class STableViewBase> & OwnerTable)
```

AST · строки 102–123

```
104 Если ( Item == CreateNewOption )
106   Возвращает SNew( STableRow<TSharedPtr<FString>>, OwnerTable ) [ SNew( STextBlock ) .Text( FText::FromString(*Item) ) .TextStyle( &FCoreStyle::Get(), ISlateStyle::Join("ToolBar", ".Label") ) .Margin( FMargin(2.f) ) ]
115 Возвращает SNew( STableRow<TSharedPtr<FString>>, OwnerTable ) [ SNew( STextBlock ) .Text( FText ::FromString( *Item ) ) .TextStyle( &FCoreStyle::Get(), ISlateStyle::Join( "ToolBar", ".Label" ) ) .HighlightText_Lambda( [this]() { return FText::FromString( ParameterName ); } ) .Margin( FMargin( 2.f ) ) ]
```

<a id="sym-189960"></a>

## SDataprepLinkToParameter::OnGenerateRowForList::__anon905651790102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 120 · function

```
SDataprepLinkToParameter::OnGenerateRowForList::__anon905651790102()
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [this]
120 Возвращает FText::FromString( ParameterName )
```

<a id="sym-189961"></a>

## SDataprepLinkToParameter::OnSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 125 · function

```
void SDataprepLinkToParameter::OnSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectionType)
```

AST · строки 125–139

```
127 Объявляет — FScopedTransaction Transaction( LinkToParameterTransactionText );
128 Если ( InItem == CreateNewOption )
130   Записывает в ParameterName значение TextBox->GetText().ToString()
131   Вызывает ParameterizationActionData->DataprepAsset->BindObjectPropertyToParameterization( ParameterizationActionData->Object, ParameterizationActionData->PropertyChain, FName( *ParameterName ) )
133 Иначе
135   Вызывает ParameterizationActionData->DataprepAsset->BindObjectPropertyToParameterization( ParameterizationActionData->Object, ParameterizationActionData->PropertyChain, FName( *( *InItem.Get() ) ) )
138 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-189962"></a>

## SDataprepLinkToParameter::OnTextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 141 · function

```
void SDataprepLinkToParameter::OnTextChanged(const FText & Text)
```

AST · строки 141–172

```
143 Записывает в ParameterName значение Text.ToString()
144 Объявляет — bool bHasError = SetErrorMessage();
148 Вызывает ShownItems.Empty( ValidExistingNames.Num() + 1 )
150 Если ( !bHasError && !ValidExistingNames.Contains( ParameterName ) )
152   Вызывает ShownItems.Add( CreateNewOption )
155 Объявляет — TArray<bool> FilterResult;
156 Вызывает FilterResult.AddZeroed( UnfilteredSuggestions.Num() )
158 Вызывает ParallelFor( UnfilteredSuggestions.Num(), [this, &FilterResult](int32 Index) { FilterResult[Index] = UnfilteredSuggestions[Index]->Contains( ParameterName ); })
163 Цикл — for ( int32 Index = 0; Index < FilterResult.Num(); Index++ )
165   Если ( FilterResult[Index] )
167     Вызывает ShownItems.Add( UnfilteredSuggestions[Index] )
171 Вызывает SuggestionList->RequestListRefresh()
```

<a id="sym-189963"></a>

## SDataprepLinkToParameter::OnTextChanged::__anon905651790202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 159 · function

```
SDataprepLinkToParameter::OnTextChanged::__anon905651790202(int32 Index)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [this, &FilterResult]
160 Записывает в FilterResult[Index] значение UnfilteredSuggestions[Index]->Contains( ParameterName )
```

<a id="sym-189964"></a>

## SDataprepLinkToParameter::OnTextCommited

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 174 · function

```
void SDataprepLinkToParameter::OnTextCommited(const FText & Text,ETextCommit::Type CommitType)
```

AST · строки 174–189

```
176 Записывает в ParameterName значение Text.ToString()
177 Объявляет — bool bHasError = ParameterName.IsEmpty() || InvalidNames.Contains( ParameterName );
179 Если ( CommitType == ETextCommit::OnEnter )
181   Если ( !bHasError && ParameterizationActionData->IsValid() )
183     Объявляет — FScopedTransaction Transaction( LinkToParameterTransactionText );
184     Вызывает ParameterizationActionData->DataprepAsset->BindObjectPropertyToParameterization( ParameterizationActionData->Object, ParameterizationActionData->PropertyChain, FName( *ParameterName ) )
187   Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-189965"></a>

## SDataprepLinkToParameter::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 191 · function

```
void SDataprepLinkToParameter::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 191–199

```
193 Если ( !bHadFirstTick )
195   Вызывает FSlateApplication::Get().SetKeyboardFocus( TextBox, EFocusCause::SetDirectly )
196   Вызывает TextBox->SelectAllText()
197   Записывает в bHadFirstTick значение true
```

<a id="sym-189966"></a>

## SDataprepLinkToParameter::SetErrorMessage

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.cpp, строка 201 · function

```
bool SDataprepLinkToParameter::SetErrorMessage()
```

AST · строки 201–217

```
203 Если ( ParameterName.IsEmpty() )
205   Вызывает TextBox->SetError( EmptyNameErrorText.ToString() )
206   Возвращает true
209 Если ( InvalidNames.Contains( ParameterName ) )
211   Вызывает TextBox->SetError( InvalidNameErrorText.ToString() )
212   Возвращает true
215 Вызывает TextBox->SetError( FString() )
216 Возвращает false
```

<a id="sym-189967"></a>

## SDataprepLinkToParameter::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 20 · function

```
SDataprepLinkToParameter::SLATE_BEGIN_ARGS(SDataprepLinkToParameter)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-189968"></a>

## SDataprepLinkToParameter::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 21 · prototype

```
SDataprepLinkToParameter::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189969"></a>

## SDataprepLinkToParameter::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 23 · prototype

```
void SDataprepLinkToParameter::Construct(const FArguments & InArgs,const TSharedRef<FDataprepParametrizationActionData> & InParameterizationActionData)
```

[Разбор связанной реализации](symbols-0190.md#sym-189958)

<a id="sym-189970"></a>

## SDataprepLinkToParameter::OnGenerateRowForList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 27 · prototype

```
TSharedRef<class ITableRow> SDataprepLinkToParameter::OnGenerateRowForList(TSharedPtr<FString> Item,const TSharedRef<class STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0190.md#sym-189959)

<a id="sym-189971"></a>

## SDataprepLinkToParameter::OnSelectionChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 29 · prototype

```
void SDataprepLinkToParameter::OnSelectionChanged(TSharedPtr<FString> InItem,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189961)

<a id="sym-189972"></a>

## SDataprepLinkToParameter::OnTextChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 31 · prototype

```
void SDataprepLinkToParameter::OnTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0190.md#sym-189962)

<a id="sym-189973"></a>

## SDataprepLinkToParameter::OnTextCommited

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 33 · prototype

```
void SDataprepLinkToParameter::OnTextCommited(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0190.md#sym-189964)

<a id="sym-189974"></a>

## SDataprepLinkToParameter::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 35 · prototype

```
void SDataprepLinkToParameter::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0190.md#sym-189965)

<a id="sym-189975"></a>

## SDataprepLinkToParameter::SetErrorMessage

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepLinkToParameter.h, строка 38 · prototype

```
bool SDataprepLinkToParameter::SetErrorMessage()
```

[Разбор связанной реализации](symbols-0190.md#sym-189966)

Комментарий исходника

```
Return true if there is a error
```

<a id="sym-189976"></a>

## SDataprepParameterizationLinkIcon::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepParameterizationLinkIcon.cpp, строка 12 · function

```
void SDataprepParameterizationLinkIcon::Construct(const FArguments & InArgs,UDataprepAsset * DataprepAsset,UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain)
```

AST · строки 12–31

```
14 Если ( DataprepAsset )
16   Объявляет — FName ParameterName = DataprepAsset->GetNameOfParameterForObjectProperty( Object, PropertyChain );
18   Если ( !ParameterName.IsNone() )
20     Операция — ChildSlot [ SNew( STextBlock ) .Font( FAppStyle::Get().GetFontStyle("FontAwesome.11") ) .Text( FEditorFontGlyphs::Link ) .Justification( ETextJustify::Center ) .ColorAndOpacity( FColor( 170, 238, 160 ) ) .ToolTipText( FText::Format( LOCTEXT("LinkIconTooltipText", "This property is linked to the parameter {0}"), FText::FromName( ParameterName ) ) ) ]
```

<a id="sym-189977"></a>

## SDataprepParameterizationLinkIcon::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepParameterizationLinkIcon.h, строка 18 · function

```
SDataprepParameterizationLinkIcon::SLATE_BEGIN_ARGS(SDataprepParameterizationLinkIcon)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-189978"></a>

## SDataprepParameterizationLinkIcon::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepParameterizationLinkIcon.h, строка 19 · prototype

```
SDataprepParameterizationLinkIcon::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-189979"></a>

## SDataprepParameterizationLinkIcon::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/Parameterization/SDataprepParameterizationLinkIcon.h, строка 21 · prototype

```
void SDataprepParameterizationLinkIcon::Construct(const FArguments & InArgs,UDataprepAsset * DataprepAsset,UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain)
```

[Разбор связанной реализации](symbols-0190.md#sym-189976)

<a id="sym-189980"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::FAssetPreviewDefaultColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 24 · function

```
AssetPreviewWidget::FAssetPreviewDefaultColumn::FAssetPreviewDefaultColumn()
```

AST · строки 24–29

```
26 Записывает в FolderOpenBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderOpen")
27 Записывает в FolderClosedBrush значение FAppStyle::GetBrush("ContentBrowser.AssetTreeFolderClosed")
28 Записывает в AssetIconBrush значение FAppStyle::GetBrush("ContentBrowser.ColumnViewAssetIcon")
```

<a id="sym-189981"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::GetCulumnPositionPriorityIndex

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 32 · function

```
uint8 AssetPreviewWidget::FAssetPreviewDefaultColumn::GetCulumnPositionPriorityIndex() const
```

AST · строки 32–35

```
34 Возвращает 128
```

<a id="sym-189982"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::GetColumnID

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 37 · function

```
FName AssetPreviewWidget::FAssetPreviewDefaultColumn::GetColumnID() const
```

AST · строки 37–40

```
39 Возвращает ColumnID
```

<a id="sym-189983"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::ConstructHeaderRowColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 42 · function

```
SHeaderRow::FColumn::FArguments AssetPreviewWidget::FAssetPreviewDefaultColumn::ConstructHeaderRowColumn(const TSharedRef<SAssetsPreviewWidget> & PreviewWidget)
```

AST · строки 42–47

```
44 Возвращает SHeaderRow::Column( ColumnID ) .DefaultLabel( LOCTEXT("AssetLabel_HeaderText", "Asset") ) .FillWidth( 5.0f )
```

<a id="sym-189984"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::ConstructRowWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 49 · function

```
const TSharedRef<SWidget> AssetPreviewWidget::FAssetPreviewDefaultColumn::ConstructRowWidget(const IAssetTreeItemPtr & TreeItem,const STableRow<IAssetTreeItemPtr> & Row,const TSharedRef<SAssetsPreviewWidget> & PreviewWidget)
```

AST · строки 49–92

```
51 Записывает в PreviewWidgetWeakPtr значение PreviewWidget
53 Объявляет — FSlateColor IconColor(FLinearColor::White);
55 Если ( !TreeItem->IsFolder() )
57   Объявляет — FAssetTreeAssetItem& AssetItem = static_cast<FAssetTreeAssetItem&>( *TreeItem.Get() );
58   Объявляет — UObject* Asset = AssetItem.AssetPtr.Get();
59   Если ( Asset )
61     Объявляет — static FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>( TEXT("AssetTools") );
62     Объявляет — TSharedPtr<IAssetTypeActions> AssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass( Asset->GetClass() ).Pin();
64     Если ( AssetTypeActions.IsValid() )
66       Записывает в IconColor значение FSlateColor( AssetTypeActions->GetTypeColor() )
71 Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) .VAlign(VAlign_Center) [ // Item icon SNew(SImage) .Image( this, &FAssetPreviewDefaultColumn::GetIconBrush, TreeItem ) .ColorAndOpacity(IconColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( FText::FromString( *( TreeItem->Name ) ) ) .Font( FAppStyle::GetFontStyle("ContentBrowser.SourceTreeItemFont") ) .HighlightText( PreviewWidget, &SAssetsPreviewWidget::OnGetHighlightText ) ]
```

<a id="sym-189985"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::GetIconBrush

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 94 · function

```
const FSlateBrush * AssetPreviewWidget::FAssetPreviewDefaultColumn::GetIconBrush(IAssetTreeItemPtr TreeItem) const
```

AST · строки 94–103

```
96 Объявляет — const FSlateBrush* IconBrush = AssetIconBrush;
97 Если ( TreeItem->IsFolder() )
99   Объявляет — const bool bExpanded = PreviewWidgetWeakPtr.Pin()->GetTreeView()->IsItemExpanded( TreeItem );
100   Возвращает bExpanded ? FolderOpenBrush : FolderClosedBrush
102 Возвращает IconBrush
```

<a id="sym-189986"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::PopulateSearchStrings

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 105 · function

```
void AssetPreviewWidget::FAssetPreviewDefaultColumn::PopulateSearchStrings(const IAssetTreeItemPtr & Item,TArray<FString> & OutSearchStrings,const SAssetsPreviewWidget & AssetPreview) const
```

AST · строки 105–111

```
107 Если ( !Item->IsFolder() )
109   Вызывает OutSearchStrings.Append( AssetPreview.GetItemsName( static_cast<FAssetTreeAssetItem*>( Item.Get() )->AssetPtr ) )
```

<a id="sym-189987"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::SortItems

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 113 · function

```
void AssetPreviewWidget::FAssetPreviewDefaultColumn::SortItems(TArray<IAssetTreeItemPtr> & OutItems,const EColumnSortMode::Type SortMode) const
```

AST · строки 113–124

```
115 Если ( SortMode == EColumnSortMode::Ascending )
117   Вызывает OutItems.Sort( [](const IAssetTreeItemPtr& First, const IAssetTreeItemPtr& Second) { return First->Name < Second->Name; } )
120 Если ( SortMode == EColumnSortMode::Descending )
122   Вызывает OutItems.Sort( [](const IAssetTreeItemPtr& First, const IAssetTreeItemPtr& Second) { return First->Name > Second->Name; } )
```

<a id="sym-189988"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::SortItems::__anon34be64810102

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 117 · function

```
AssetPreviewWidget::FAssetPreviewDefaultColumn::SortItems::__anon34be64810102(const IAssetTreeItemPtr& First, const IAssetTreeItemPtr& Second)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — []
117 Возвращает First->Name < Second->Name
```

<a id="sym-189989"></a>

## AssetPreviewWidget::FAssetPreviewDefaultColumn::SortItems::__anon34be64810202

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 122 · function

```
AssetPreviewWidget::FAssetPreviewDefaultColumn::SortItems::__anon34be64810202(const IAssetTreeItemPtr& First, const IAssetTreeItemPtr& Second)
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Возвращает First->Name > Second->Name
```

<a id="sym-189990"></a>

## AssetPreviewWidget::SAssetPreviewTableRow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 144 · function

```
AssetPreviewWidget::SAssetPreviewTableRow::SLATE_BEGIN_ARGS(SAssetPreviewTableRow)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-189991"></a>

## AssetPreviewWidget::SAssetPreviewTableRow::SLATE_END_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 145 · function

```
AssetPreviewWidget::SAssetPreviewTableRow::SLATE_END_ARGS()
```

Границы Ctags · строки 145–156

```
149 Записывает в PreviewWidgetWeakPtr значение InPreviewWidget
150 Записывает в ItemWeakPtr значение InItem
152 Вызывает SMultiColumnTableRow<IAssetTreeItemPtr>::Construct( STableRow::FArguments() .Cursor(EMouseCursor::Default), OwnerTableView)
```

<a id="sym-189992"></a>

## AssetPreviewWidget::SAssetPreviewTableRow::GenerateWidgetForColumn

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 159 · function

```
TSharedRef<SWidget> AssetPreviewWidget::SAssetPreviewTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 159–200

```
161 Объявляет — auto ItemPtr = ItemWeakPtr.Pin();
162 Если ( !ItemPtr.IsValid() )
164   Возвращает SNullWidget::NullWidget
167 Объявляет — TSharedRef<SAssetsPreviewWidget> AssetPreview = PreviewWidgetWeakPtr.Pin().ToSharedRef();
168 Объявляет — TSharedRef<SWidget> NewItemWidget = SNullWidget::NullWidget;
170 Объявляет — auto Column = AssetPreview->GetColumn( ColumnName );
171 Если ( Column.IsValid() )
173   Записывает в NewItemWidget значение Column->ConstructRowWidget( ItemPtr.ToSharedRef(), *this, AssetPreview )
176 Если ( ColumnName == FAssetPreviewDefaultColumn::ColumnID )
179   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding(6, 0, 0, 0) [ SNew( SExpanderArrow, SharedThis(this) ).IndentAmount(12) ] +SHorizontalBox::Slot() .FillWidth( 1.0f ) [ NewItemWidget ]
195 Иначе
198   Возвращает NewItemWidget
```

<a id="sym-189993"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 211 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::Construct(const FArguments & InArgs)
```

AST · строки 211–255

```
213 Записывает в HeaderRow значение SNew(SHeaderRow) .Visibility( EVisibility::Visible )
216 Вызывает SetupColumns()
218 Операция — ChildSlot [ SNew(SVerticalBox) // Search and commands + SVerticalBox::Slot() .AutoHeight() .Padding(0, 0, 0, 2) [ SNew(SHorizontalBox) // Search + SHorizontalBox::Slot() .Padding(0, 1, 0, 0) .FillWidth(1.0f) [ SNew(SAssetSearchBox) .OnTextChanged(this, &SAssetsPreviewWidget::OnSearchBoxChanged) .OnTextCommitted(this, &SAssetsPreviewWidget::OnSearchBoxCommitted) .DelayChangeNotificationsWhileTyping(true) .HintText(LOCTEXT("SearchHint", "Search...")) ] ] + SVerticalBox::Slot() .Padding( 0, 0, 0, 2 ) [ SAssignNew(TreeView, STreeView<IAssetTreeItemPtr>) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&RootItems) .HeaderRow(HeaderRow) .OnGenerateRow(this, &SAssetsPreviewWidget::MakeRowWidget) .OnSetExpansionRecursive(this, &SAssetsPreviewWidget::OnSetExpansionRecursive) .OnGetChildren(this, &SAssetsPreviewWidget::OnGetChildren) .OnSelectionChanged(this, &SAssetsPreviewWidget::OnSelectionChangedInternal) .OnContextMenuOpening(this, &SAssetsPreviewWidget::OnContextMenuOpeningInternal) ] ]
```

<a id="sym-189994"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::GetSelectedAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 257 · function

```
TSet<UObject * > AssetPreviewWidget::SAssetsPreviewWidget::GetSelectedAssets() const
```

AST · строки 257–271

```
259 Объявляет — TSet< UObject* > Selection;
260 Объявляет — TArray<IAssetTreeItemPtr> SelectedItems = TreeView->GetSelectedItems();
262 Перебор — for (IAssetTreeItemPtr Item : SelectedItems)
264   Если ( !Item->IsFolder() )
266     Вызывает Selection.Add( static_cast<FAssetTreeAssetItem&>( *Item.Get() ).AssetPtr.Get() )
270 Возвращает MoveTemp(Selection)
```

<a id="sym-189995"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SetSelectedAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 273 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::SetSelectedAssets(TSet<UObject * > InSelectionSet,ESelectInfo::Type SelectionInfo)
```

AST · строки 273–299

```
275 Вызывает TreeView->ClearSelection()
277 Объявляет — TMap<const UObject*,FAssetTreeAssetItemPtr> AssetToItem;
278 Вызывает AssetToItem.Reserve( UnFilteredAssets.Num() )
279 Перебор — for ( const FAssetTreeAssetItemPtr& AssetItem : UnFilteredAssets )
281   Если ( UObject* Asset = AssetItem->AssetPtr.Get() )
283     Вызывает AssetToItem.Add( Asset, AssetItem )
288 Объявляет — TArray<IAssetTreeItemPtr> ItemsToSelect;
289 Вызывает ItemsToSelect.Reserve( InSelectionSet.Num() )
290 Перебор — for ( const UObject* Asset : InSelectionSet )
292   Если ( FAssetTreeAssetItemPtr* Item = AssetToItem.Find( Asset ) )
294     Вызывает ItemsToSelect.Add( *Item )
298 Вызывает TreeView->SetItemSelection( ItemsToSelect, true, SelectionInfo )
```

<a id="sym-189996"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::SetAssetsList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 301 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::SetAssetsList(const TArray<TWeakObjectPtr<UObject>> & InAssetsList,const FString & InPathToReplace,const FString & InSubstitutePath)
```

AST · строки 301–332

```
303 Записывает в PathPrefixToRemove значение InPathToReplace
304 Записывает в SubstitutePath значение InSubstitutePath
308 Объявляет — TArray<FString> Tokens;
309 Объявляет — const FString StrContent = TEXT("Content");
310 Вызывает SubstitutePath.ParseIntoArray( Tokens, TEXT("/") )
311 Если ( Tokens.Num() > 0 && !Tokens[0].Equals( StrContent ) )
313   Объявляет — const int32 StartChar = SubstitutePath.Find(Tokens[0]);
314   Вызывает SubstitutePath.RemoveAt(StartChar, Tokens[0].Len(), EAllowShrinking::No)
315   Вызывает SubstitutePath.InsertAt(StartChar, StrContent)
319 Вызывает UnFilteredAssets.Empty( InAssetsList.Num() )
320 Перебор — for ( const TWeakObjectPtr< UObject >& Asset : InAssetsList )
322   Если ( Asset.Get() )
324     Объявляет — FAssetTreeAssetItemPtr AssetItem = MakeShared<FAssetTreeAssetItem>();
325     Записывает в AssetItem->Name значение Asset->GetName()
326     Записывает в AssetItem->AssetPtr значение Asset
327     Вызывает UnFilteredAssets.Add( MoveTemp( AssetItem ) )
331 Вызывает Refresh()
```

<a id="sym-189997"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::ClearAssetList

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 334 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::ClearAssetList()
```

AST · строки 334–338

```
336 Вызывает UnFilteredAssets.Empty()
337 Вызывает Refresh()
```

<a id="sym-189998"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::RequestSort

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 340 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::RequestSort()
```

Выполняет присваивание bIsSortDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–343

```
342 Записывает в bIsSortDirty значение true
```

<a id="sym-189999"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::Tick

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 345 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 345–387

```
347 Если ( bRequestedRefresh )
349   Вызывает RootItems.Empty()
350   Вызывает NameToRootFolder.Empty()
351   Записывает в CurrentProcessingAssetIndex значение 0
352   Записывает в bRequestedRefresh значение false
353   Вызывает TreeView->RequestListRefresh()
356 Вызывает UpdateColumns()
358 Если ( CurrentProcessingAssetIndex < UnFilteredAssets.Num() )
360   Вызывает RequestSort()
362   Объявляет — const int32 AssetToProccess = FMath::Min<int32>( UnFilteredAssets.Num() - CurrentProcessingAssetIndex, 500 );
363   Объявляет — int32 Index = 0;
364   Цикл с условием — while ( Index < AssetToProccess )
366     Объявляет — FAssetTreeAssetItemPtr& AssetItem = UnFilteredAssets[Index + CurrentProcessingAssetIndex];
367     Если ( DoesPassFilter( AssetItem ) )
369       Объявляет — TArray<FString> Names = GetItemsName( AssetItem->AssetPtr );
370       Объявляет — FAssetTreeFolderItemPtr Parent = FindOrCreateParentsItem( MakeArrayView( Names.GetData(), Names.Num() - 1 ) );
371       Вызывает Parent->Assets.Add( AssetItem )
373     Операция — ++Index
376   Обновляет CurrentProcessingAssetIndex операцией += с Index
379 Если ( bIsSortDirty )
381   Вызывает Sort( RootItems )
382   Вызывает TreeView->RequestListRefresh()
383   Вызывает ExpandAllFolders()
384   Записывает в bIsSortDirty значение false
```

<a id="sym-190000"></a>

## AssetPreviewWidget::SAssetsPreviewWidget::ExpandAllFolders

Plugins/Enterprise/DataprepEditor/Source/DataprepEditor/Private/Widgets/SAssetsPreviewWidget.cpp, строка 389 · function

```
void AssetPreviewWidget::SAssetsPreviewWidget::ExpandAllFolders()
```

AST · строки 389–395

```
391 Перебор — for ( const IAssetTreeItemPtr& Item : RootItems )
393   Вызывает OnSetExpansionRecursive( Item, true )
```

