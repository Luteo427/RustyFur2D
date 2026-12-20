# Записи 236001–237000

[По модулям](README.md) · [Предыдущий том](symbols-0236.md) · [Следующий том](symbols-0238.md)

<a id="sym-236001"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251202::__anonceee47251302::__anonceee47251402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementAttributeBindingTests.cpp, строка 233 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251202::__anonceee47251302::__anonceee47251402(const FTestColumnInt& Column)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — []
234 Возвращает Column.TestInt
```

<a id="sym-236002"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementAttributeBindingTests.cpp, строка 245 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251502()
```

Лямбда AST · строки 245–276

```
244 Захват лямбды — [this]
246 Вызывает It("Attribute can be bound to a TEDS column data", [this]() { constexpr int InitialValue = 10; constexpr int UpdatedValue = 20; FAttributeBinder Binder(TestRowHandle); // Add the test int column to the test row TedsInterface->AddColumn(TestRowHandle, FTestColumnInt{.TestInt = InitialValue}); FTestColumnInt* TestColumnInt = TedsInterface->GetColumn<FTestColumnInt>(TestRowHandle); TestNotNull("Expecting valid column", TestColumnInt); // Create an int attribute and bind it to a whole column const TAttribute TestIntAttribute(Binder.BindColumnData(FTestColumnInt::StaticStruct(), [](const TWeakObjectPtr<const UScriptStruct>& ColumnType, const void* Data) { if (const FTestColumnInt* TestColumn = static_cast<const FTestColumnInt*>(Data)) { return TestColumn->TestInt; } return 0; })); // Update the value in the column TestColumnInt->TestInt = UpdatedValue; TestEqual("Expecting int attribute value to match column value", TestIntAttribute.Get(), TestColumnInt->TestInt); })
```

<a id="sym-236003"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251502::__anonceee47251602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementAttributeBindingTests.cpp, строка 247 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251502::__anonceee47251602()
```

Лямбда AST · строки 247–275

```
246 Захват лямбды — [this]
248 Объявляет — constexpr int InitialValue = 10;
249 Объявляет — constexpr int UpdatedValue = 20;
251 Объявляет — FAttributeBinder Binder(TestRowHandle);
254 Вызывает TedsInterface->AddColumn(TestRowHandle, FTestColumnInt{.TestInt = InitialValue})
255 Объявляет — FTestColumnInt* TestColumnInt = TedsInterface->GetColumn<FTestColumnInt>(TestRowHandle);
257 Вызывает TestNotNull("Expecting valid column", TestColumnInt)
260 Объявляет — const TAttribute TestIntAttribute(Binder.BindColumnData(FTestColumnInt::StaticStruct(), [](const TWeakObjectPtr<const UScriptStruct>& ColumnType, const void* Data) { if (const FTestColumnInt* TestColumn = static_cast<const FTestColumnInt*>(Data)) { return TestColumn->TestInt; } return 0; }));
272 Записывает в TestColumnInt->TestInt значение UpdatedValue
274 Вызывает TestEqual("Expecting int attribute value to match column value", TestIntAttribute.Get(), TestColumnInt->TestInt)
```

<a id="sym-236004"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251502::__anonceee47251602::__anonceee47251702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementAttributeBindingTests.cpp, строка 262 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47250202::__anonceee47251502::__anonceee47251602::__anonceee47251702(const TWeakObjectPtr<const UScriptStruct>& ColumnType, const void* Data)
```

Лямбда AST · строки 262–269

```
261 Захват лямбды — []
263 Если (const FTestColumnInt* TestColumn = static_cast<const FTestColumnInt*>(Data))
265   Возвращает TestColumn->TestInt
268 Возвращает 0
```

<a id="sym-236005"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47251802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementAttributeBindingTests.cpp, строка 280 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anonceee47251802()
```

Лямбда AST · строки 280–285

```
279 Захват лямбды — [this]
281 Вызывает CleanupTestRow(TestRowHandle)
282 Записывает в TestRowHandle значение InvalidRowHandle
283 Записывает в TestTableHandle значение InvalidTableHandle
284 Записывает в TedsInterface значение nullptr
```

<a id="sym-236006"></a>

## UE::Editor::DataStorage::Tests::RegisterTestTableA

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 18 · function

```
TableHandle UE::Editor::DataStorage::Tests::RegisterTestTableA(ICoreProvider * TedsInterface)
```

AST · строки 18–37

```
22 Объявляет — const FName TestTableAName = TEXT("TestTableA");
23 Объявляет — TableHandle Table = TedsInterface->FindTable(TestTableAName);
24 Если (Table != InvalidTableHandle)
26   Возвращает Table
29 Возвращает TedsInterface->RegisterTable( { FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct(), FTestTagColumnA::StaticStruct(), FTestTagColumnB::StaticStruct() }, TEXT("TestTableA"))
```

<a id="sym-236007"></a>

## UE::Editor::DataStorage::Tests::IsEmptyQueryDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 39 · function

```
bool UE::Editor::DataStorage::Tests::IsEmptyQueryDescription(const FQueryDescription & QueryDescription)
```

AST · строки 39–52

```
41 Возвращает QueryDescription.Callback.MonitoredType == nullptr && QueryDescription.SelectionTypes.IsEmpty() && QueryDescription.SelectionAccessTypes.IsEmpty() && QueryDescription.SelectionMetaData.IsEmpty() && QueryDescription.ConditionTypes.IsEmpty() && QueryDescription.ConditionOperators.IsEmpty() && QueryDescription.DependencyTypes.IsEmpty() && QueryDescription.DependencyFlags.IsEmpty() && QueryDescription.CachedDependencies.IsEmpty() && QueryDescription.Subqueries.IsEmpty()
```

<a id="sym-236008"></a>

## UE::Editor::DataStorage::Tests::IncrementThing

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 54 · function

```
void UE::Editor::DataStorage::Tests::IncrementThing(int64 * QueryCallCountPtr)
```

AST · строки 54–57

```
56 Операция — ++(*QueryCallCountPtr)
```

<a id="sym-236009"></a>

## UE::Editor::DataStorage::Tests::RegisterTestObserver

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 62 · function

```
void UE::Editor::DataStorage::Tests::RegisterTestObserver(FName ObserverName,ICoreProvider * TedsInterface,Queries::FObserver::EEvent EventType,int64 * QueryCallCountPtr,QueryHandle * QueryHandleInOut)
```

AST · строки 62–83

```
66 Объявляет — using namespace UE::Editor::DataStorage::Queries;
67 Объявляет — FQueryDescription QueryDescription = TedsInterface->GetQueryDescription(*QueryHandleInOut);
71 Если (IsEmptyQueryDescription(QueryDescription))
73   Записывает в *QueryHandleInOut значение TedsInterface->RegisterQuery( Select( ObserverName, FObserver(EventType, ColumnType::StaticStruct()), [QueryCallCountPtr](IQueryContext& Context, RowHandle Row) { ++(*QueryCallCountPtr); }) .Compile())
```

<a id="sym-236010"></a>

## UE::Editor::DataStorage::Tests::RegisterTestObserver::__anon593a8f160102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 78 · function

```
UE::Editor::DataStorage::Tests::RegisterTestObserver::__anon593a8f160102(IQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [QueryCallCountPtr]
79 Операция — ++(*QueryCallCountPtr)
```

<a id="sym-236011"></a>

## UE::Editor::DataStorage::Tests::CreateTestRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 107 · function

```
void UE::Editor::DataStorage::Tests::CreateTestRows(int32 Count)
```

AST · строки 107–116

```
109 Вызывает CreatedRows.Reserve(Count)
110 Цикл — for (int32 Index = 0; Index < Count; ++Index)
112   Объявляет — RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA);
113   Вызывает TestFalse("Expect valid row handle", RowHandle == InvalidRowHandle)
114   Вызывает CreatedRows.Add(RowHandle)
```

<a id="sym-236012"></a>

## UE::Editor::DataStorage::Tests::CleanupTestRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 118 · function

```
void UE::Editor::DataStorage::Tests::CleanupTestRows()
```

AST · строки 118–129

```
120 Перебор — for (RowHandle RowHandle : CreatedRows)
122   Вызывает TestTrue("Expected row to have been available", TedsInterface->IsRowAvailable(RowHandle))
123   Вызывает TestTrue("Expected row to have been assigned to a table", TedsInterface->IsRowAssigned(RowHandle))
124   Вызывает TedsInterface->RemoveRow(RowHandle)
125   Вызывает TestFalse("Expected row to have been unassigned a table", TedsInterface->IsRowAssigned(RowHandle))
126   Вызывает TestFalse("Expected row to be not available", TedsInterface->IsRowAvailable(RowHandle))
128 Вызывает CreatedRows.Empty()
```

<a id="sym-236013"></a>

## UE::Editor::DataStorage::Tests::TestDeferredModifications

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 132 · function

```
void UE::Editor::DataStorage::Tests::TestDeferredModifications(bool bIsTestingBatchModifications,const int32 NumberOfTestRows)
```

AST · строки 132–229

```
134 Объявляет — const RowHandle AddedRowHandle = TedsInterface->AddRow(TestTableHandleA);
135 Объявляет — TArray<RowHandle> AddedRowHandles;
136 Вызывает AddedRowHandles.Reserve(NumberOfTestRows)
137 Вызывает TedsInterface->BatchAddRow(TestTableHandleA, NumberOfTestRows, [&AddedRowHandles](RowHandle Row) { AddedRowHandles.Add(Row); })
143 Объявляет — TArray<RowHandle> RowHandlesAddedByQuery;
144 Вызывает RowHandlesAddedByQuery.Reserve(NumberOfTestRows)
145 Объявляет — RowHandle RowHandleAddedByQuery;
147 Объявляет — FName TestIdentifier(TEXT("TestIdentifier"));
151 Объявляет — using namespace Queries;
152 Объявляет — QueryHandle Query = TedsInterface->RegisterQuery( Select( bIsTestingBatchModifications ? TEXT("Test deferred modifications with batch modifications query") : TEXT("Test deferred modifications query"), FProcessor(EQueryTickPhase::DuringPhysics, TedsInterface->GetQueryTickGroupName(EQueryTickGroups::Update)) .BatchModifications(bIsTestingBatchModifications), [this, NumberOfTestRows, AddedRowHandle, &AddedRowHandles, &RowHandlesAddedByQuery, &RowHandleAddedByQuery, TestIdentifier](IQueryContext& Context, const RowHandle* Rows, const FTestColumnA* ColumnA, const FTestColumnB* ColumnB) { const int32 NumberOfRows = Context.GetRowCount(); TArrayView<const RowHandle> InRowsArrayView(Rows, NumberOfRows); FDynamicColumnDescription DynamicColumnDescription; DynamicColumnDescription.Identifier = TestIdentifier; DynamicColumnDescription.TemplateType = FTestColumnDynamic::StaticStruct(); //Context.AddColumns(InRowsArrayView, TArrayView<FDynamicColumnDescription>(&DynamicColumnDescription, 1)); Context.RemoveColumns<FTestColumnB, FTestTagColumnB>(InRowsArrayView); for (int32 Count = 0; Count < NumberOfTestRows; ++Count) { RowHandlesAddedByQuery.Add(Context.AddRow(TestTableHandleA)); } Context.AddColumns<FTestColumnC, FTestTagColumnC>(RowHandlesAddedByQuery); RowHandleAddedByQuery = Context.AddRow(TestTableHandleA); Context.AddColumns<FTestColumnC, FTestTagColumnC>(RowHandleAddedByQuery); FTestColumnInt IntColumn; FTestColumnInt& IntColumnRef = Context.AddColumn<FTestColumnInt>(RowHandleAddedByQuery, MoveTemp(IntColumn)); IntColumnRef.TestInt = NumberOfTestRows; Context.RemoveColumns<FTestTagColumnB>(RowHandleAddedByQuery); //Context.AddColumn<FTestColumnDynamic>(RowHandleAddedByQuery, TestIdentifier); Context.RemoveRow(AddedRowHandle); Context.RemoveRows(AddedRowHandles); }) .Where(TColumn<FTestTagColumnA>() && TColumn<FTestTagColumnB>()) .Compile());
191 Вызывает FTickableEditorObject::TickObjects(-1.f)
194 Перебор — for (const RowHandle& Row : CreatedRows)
197   Вызывает TestFalse(TEXT("CreatedRows don't have a FTestColumnB and FTestTagColumnB"), TedsInterface->HasColumns<FTestColumnB, FTestTagColumnB>(Row))
200 Вызывает TestFalse(TEXT("The AddedRowHandle should be removed"), TedsInterface->IsRowAssigned(AddedRowHandle))
201 Перебор — for (const RowHandle& Row : AddedRowHandles)
203   Вызывает TestFalse(TEXT("The AddedRowHandles should be removed"), TedsInterface->IsRowAssigned(AddedRowHandle))
206 Вызывает TestTrue(TEXT("The RowHandleAddedByQuery should be assigned"), TedsInterface->IsRowAssigned(RowHandleAddedByQuery))
207 Вызывает TestTrue(TEXT("The RowHandleAddedByQuery should have a column FTestColumnC and a Tag ColumnC"), TedsInterface->HasColumns<FTestColumnC, FTestTagColumnC>(RowHandleAddedByQuery))
208 Вызывает TestFalse(TEXT("The RowHandleAddedByQuery shouldn't have the tag FTestTagColumnB"), TedsInterface->HasColumns<FTestTagColumnB>(RowHandleAddedByQuery))
211 Объявляет — const FTestColumnInt* IntColumn = TedsInterface->GetColumn<FTestColumnInt>(RowHandleAddedByQuery);
212 Если (TestNotNull(TEXT("The RowHandleAddedByQuery should have a FTestColumnInt"), IntColumn))
214   Вызывает TestEqual(TEXT("The RowHandleAddedByQuery FTestColumnInt should have the expected value"), IntColumn->TestInt, NumberOfTestRows)
218 Перебор — for (const RowHandle& Row : RowHandlesAddedByQuery)
220   Если (TestTrue(TEXT("Check that the RowHandlesAddedByQuery are assigned"), TedsInterface->IsRowAssigned(Row)))
222     Вызывает TestTrue(TEXT("Check that the RowHandlesAddedByQuery have a FTestColumnC and FTestTagColumnC"), TedsInterface->HasColumns<FTestColumnC, FTestTagColumnC>(Row))
226 Вызывает TedsInterface->RemoveRow(RowHandleAddedByQuery)
227 Вызывает TedsInterface->BatchRemoveRows(RowHandlesAddedByQuery)
228 Вызывает TedsInterface->UnregisterQuery(Query)
```

<a id="sym-236014"></a>

## UE::Editor::DataStorage::Tests::TestDeferredModifications::__anon593a8f160202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 138 · function

```
UE::Editor::DataStorage::Tests::TestDeferredModifications::__anon593a8f160202(RowHandle Row)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [&AddedRowHandles]
139 Вызывает AddedRowHandles.Add(Row)
```

<a id="sym-236015"></a>

## UE::Editor::DataStorage::Tests::TestDeferredModifications::__anon593a8f160302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 158 · function

```
UE::Editor::DataStorage::Tests::TestDeferredModifications::__anon593a8f160302(IQueryContext& Context, const RowHandle* Rows, const FTestColumnA* ColumnA, const FTestColumnB* ColumnB)
```

Лямбда AST · строки 158–186

```
157 Захват лямбды — [this, NumberOfTestRows, AddedRowHandle, &AddedRowHandles, &RowHandlesAddedByQuery, &RowHandleAddedByQuery, TestIdentifier]
159 Объявляет — const int32 NumberOfRows = Context.GetRowCount();
161 Объявляет — TArrayView<const RowHandle> InRowsArrayView(Rows, NumberOfRows);
163 Объявляет — FDynamicColumnDescription DynamicColumnDescription;
164 Записывает в DynamicColumnDescription.Identifier значение TestIdentifier
165 Записывает в DynamicColumnDescription.TemplateType значение FTestColumnDynamic::StaticStruct()
167 Вызывает Context.RemoveColumns<FTestColumnB, FTestTagColumnB>(InRowsArrayView)
169 Цикл — for (int32 Count = 0; Count < NumberOfTestRows; ++Count)
171   Вызывает RowHandlesAddedByQuery.Add(Context.AddRow(TestTableHandleA))
174 Вызывает Context.AddColumns<FTestColumnC, FTestTagColumnC>(RowHandlesAddedByQuery)
176 Записывает в RowHandleAddedByQuery значение Context.AddRow(TestTableHandleA)
177 Вызывает Context.AddColumns<FTestColumnC, FTestTagColumnC>(RowHandleAddedByQuery)
178 Объявляет — FTestColumnInt IntColumn;
179 Объявляет — FTestColumnInt& IntColumnRef = Context.AddColumn<FTestColumnInt>(RowHandleAddedByQuery, MoveTemp(IntColumn));
180 Записывает в IntColumnRef.TestInt значение NumberOfTestRows
181 Вызывает Context.RemoveColumns<FTestTagColumnB>(RowHandleAddedByQuery)
184 Вызывает Context.RemoveRow(AddedRowHandle)
185 Вызывает Context.RemoveRows(AddedRowHandles)
```

<a id="sym-236016"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 232 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC(EditorDataStorageTestsFixture)
```

Границы Ctags · строки 232–776

```
236 Вызывает BeforeEach([this]() { TedsInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); TestTrue("", TedsInterface != nullptr); })
242 Вызывает Describe("", [this]() { BeforeEach([this]() { TestTrue("Test requires valid TEDS Interface", TedsInterface != nullptr); }); Describe("", [this]() { Describe("RegisterTable(TConstArrayView<const UScriptStruct*>, const FName)", [this]() { It("should register a table and provide a valid handle", [this]() { // Note, this test doesn't really do anything a second time. // The test fixture depends on global state which currently cannot be cleaned // up. TableHandle Handle = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", Handle, InvalidTableHandle); }); }); }); Describe("", [this]() { BeforeEach([this]() { TestTableHandleA = RegisterTestTableA(TedsInterface); }); AfterEach([this]() { CleanupTestRows(); }); Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should should be able to create %d rows when called %d times"), RowCount, RowCount), [this, RowCount]() { for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); } }); } }); Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should should be able to create %d rows when called once"), RowCount), [this, RowCount]() { auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual("Unexpected number of created rows", CreatedRows.Num(), RowCount); }); } }); Describe("", [this]() { /** * Prerequisites for this batch of tests are: * - A test table is registered * - An add and remove observer is registered for FTestInt64Column */ BeforeEach([this]() { using namespace Queries; TestTableHandleA = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", TestTableHandleA, InvalidTableHandle); RegisterTestObserver<FTestColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &DataColumnA_AddObserverCallCount, &DataColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnC>( TEXT("Increment CallCount when FTestColumnC added"), TedsInterface, FObserver::EEvent::Add, &DataColumnC_AddObserverCallCount, &DataColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnB>( TEXT("Increment CallCount when FTestColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &DataColumnB_RemoveObserverCallCount, &DataColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", DataColumnB_RemoveObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &TagColumnA_AddObserverCallCount, &TagColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnC>( TEXT("Increment CallCount when FTestTagColumnC added"), TedsInterface, FObserver::EEvent::Add, &TagColumnC_AddObserverCallCount, &TagColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnB>( TEXT("Increment CallCount when FTestTagColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &TagColumnB_RemoveObserverCallCount, &TagColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", TagColumnB_RemoveObserverHandle != InvalidQueryHandle); }); AfterEach([this]() { CleanupTestRows(); }); Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column %d times"), RowCount, RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); } TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } }); Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column"), RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } }); Describe("RegisterQuery", [this]() { It("QueryCondition", [this]() { using namespace Queries; auto Query = TedsInterface->RegisterQuery( Select() .ReadOnly<FTestColumnD>() .Where((TColumn<FTestColumnA>() && TColumn<FTestColumnB>()) || TColumn<FTestColumnC>()) .Compile()); if(!TestNotEqual(TEXT("Expect RegisterQuery to provide a valid query handle"), Query, InvalidQueryHandle)) { return; } // Should not match { // Expected to have FTestColumnA && FTestColumnB but not FTestColumnD RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); } // Should match { // Expected to have FTestColumnA && FTestColumnB RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should not match { // Expected to have FTestColumnA only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should match { // Expected to have FTestColumnC only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnA>(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnC>(Handle, FTestColumnC{}); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } FQueryResult Result = TedsInterface->RunQuery( Query, CreateDirectQueryCallbackBinding([](IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns) { })); TestEqual(TEXT("Expect number of rows matched equal to created rows"), Result.Count, 2); TedsInterface->UnregisterQuery(Query); }); }); Describe("", [this]() { BeforeEach([this]() { CreateTestRows(1); }); Describe("RemoveRow(TableHandle)", [this]() { It("should remove row when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Row is available", TedsInterface->IsRowAvailable(Row)); TedsInterface->RemoveRow(Row); TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row)); CreatedRows.RemoveAt(0); }); It("should call observer of removed data column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); It("should call observer of removed tag column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); }); Describe("AddColumn(RowHandle, const UScriptStruct*)", [this]() { It("should add data column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with data column", [this]() { int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with tag column", [this]() { int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumn(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should invoke registered data column observer when called", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); It("should remove a single tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); }); It("should invoke registered tag column observer when called", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("AddColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should add a single column when called with single data column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple data columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered data column observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add a single column when called with single tag column", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple tag columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered tag column added observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()}; int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when RemoveColumns called with single column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should remove all columns when RemoveColumns called with multiple columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered observer when RemoveColumns called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); }); #if WITH_EDITOR Describe("", [this]() { constexpr int32 NumberOfTestRows = 4; BeforeEach([this]() { CreateTestRows(NumberOfTestRows); }); It("Processor Deferred Commands", [this]() { constexpr bool bIsTestingBatchModifications = false; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); It("Processor Deferred Commands with Batch Modifications", [this]() { constexpr bool bIsTestingBatchModifications = true; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); }); #endif // WITH_EDITOR }); }); })
```

<a id="sym-236017"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 237 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160402()
```

Лямбда AST · строки 237–240

```
236 Захват лямбды — [this]
238 Записывает в TedsInterface значение GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)
239 Вызывает TestTrue("", TedsInterface != nullptr)
```

<a id="sym-236018"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 243 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502()
```

Лямбда AST · строки 243–775

```
242 Захват лямбды — [this]
244 Вызывает BeforeEach([this]() { TestTrue("Test requires valid TEDS Interface", TedsInterface != nullptr); })
249 Вызывает Describe("", [this]() { Describe("RegisterTable(TConstArrayView<const UScriptStruct*>, const FName)", [this]() { It("should register a table and provide a valid handle", [this]() { // Note, this test doesn't really do anything a second time. // The test fixture depends on global state which currently cannot be cleaned // up. TableHandle Handle = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", Handle, InvalidTableHandle); }); }); })
264 Вызывает Describe("", [this]() { BeforeEach([this]() { TestTableHandleA = RegisterTestTableA(TedsInterface); }); AfterEach([this]() { CleanupTestRows(); }); Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should should be able to create %d rows when called %d times"), RowCount, RowCount), [this, RowCount]() { for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); } }); } }); Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should should be able to create %d rows when called once"), RowCount), [this, RowCount]() { auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual("Unexpected number of created rows", CreatedRows.Num(), RowCount); }); } }); Describe("", [this]() { /** * Prerequisites for this batch of tests are: * - A test table is registered * - An add and remove observer is registered for FTestInt64Column */ BeforeEach([this]() { using namespace Queries; TestTableHandleA = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", TestTableHandleA, InvalidTableHandle); RegisterTestObserver<FTestColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &DataColumnA_AddObserverCallCount, &DataColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnC>( TEXT("Increment CallCount when FTestColumnC added"), TedsInterface, FObserver::EEvent::Add, &DataColumnC_AddObserverCallCount, &DataColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnB>( TEXT("Increment CallCount when FTestColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &DataColumnB_RemoveObserverCallCount, &DataColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", DataColumnB_RemoveObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &TagColumnA_AddObserverCallCount, &TagColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnC>( TEXT("Increment CallCount when FTestTagColumnC added"), TedsInterface, FObserver::EEvent::Add, &TagColumnC_AddObserverCallCount, &TagColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnB>( TEXT("Increment CallCount when FTestTagColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &TagColumnB_RemoveObserverCallCount, &TagColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", TagColumnB_RemoveObserverHandle != InvalidQueryHandle); }); AfterEach([this]() { CleanupTestRows(); }); Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column %d times"), RowCount, RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); } TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } }); Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column"), RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } }); Describe("RegisterQuery", [this]() { It("QueryCondition", [this]() { using namespace Queries; auto Query = TedsInterface->RegisterQuery( Select() .ReadOnly<FTestColumnD>() .Where((TColumn<FTestColumnA>() && TColumn<FTestColumnB>()) || TColumn<FTestColumnC>()) .Compile()); if(!TestNotEqual(TEXT("Expect RegisterQuery to provide a valid query handle"), Query, InvalidQueryHandle)) { return; } // Should not match { // Expected to have FTestColumnA && FTestColumnB but not FTestColumnD RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); } // Should match { // Expected to have FTestColumnA && FTestColumnB RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should not match { // Expected to have FTestColumnA only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should match { // Expected to have FTestColumnC only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnA>(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnC>(Handle, FTestColumnC{}); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } FQueryResult Result = TedsInterface->RunQuery( Query, CreateDirectQueryCallbackBinding([](IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns) { })); TestEqual(TEXT("Expect number of rows matched equal to created rows"), Result.Count, 2); TedsInterface->UnregisterQuery(Query); }); }); Describe("", [this]() { BeforeEach([this]() { CreateTestRows(1); }); Describe("RemoveRow(TableHandle)", [this]() { It("should remove row when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Row is available", TedsInterface->IsRowAvailable(Row)); TedsInterface->RemoveRow(Row); TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row)); CreatedRows.RemoveAt(0); }); It("should call observer of removed data column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); It("should call observer of removed tag column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); }); Describe("AddColumn(RowHandle, const UScriptStruct*)", [this]() { It("should add data column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with data column", [this]() { int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with tag column", [this]() { int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumn(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should invoke registered data column observer when called", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); It("should remove a single tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); }); It("should invoke registered tag column observer when called", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("AddColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should add a single column when called with single data column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple data columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered data column observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add a single column when called with single tag column", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple tag columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered tag column added observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()}; int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when RemoveColumns called with single column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should remove all columns when RemoveColumns called with multiple columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered observer when RemoveColumns called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); }); #if WITH_EDITOR Describe("", [this]() { constexpr int32 NumberOfTestRows = 4; BeforeEach([this]() { CreateTestRows(NumberOfTestRows); }); It("Processor Deferred Commands", [this]() { constexpr bool bIsTestingBatchModifications = false; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); It("Processor Deferred Commands with Batch Modifications", [this]() { constexpr bool bIsTestingBatchModifications = true; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); }); #endif // WITH_EDITOR }); })
```

<a id="sym-236019"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 245 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160602()
```

Лямбда AST · строки 245–247

```
244 Захват лямбды — [this]
246 Вызывает TestTrue("Test requires valid TEDS Interface", TedsInterface != nullptr)
```

<a id="sym-236020"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 250 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160702()
```

Лямбда AST · строки 250–262

```
249 Захват лямбды — [this]
251 Вызывает Describe("RegisterTable(TConstArrayView<const UScriptStruct*>, const FName)", [this]() { It("should register a table and provide a valid handle", [this]() { // Note, this test doesn't really do anything a second time. // The test fixture depends on global state which currently cannot be cleaned // up. TableHandle Handle = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", Handle, InvalidTableHandle); }); })
```

<a id="sym-236021"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160702::__anon593a8f160802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 252 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160702::__anon593a8f160802()
```

Лямбда AST · строки 252–261

```
251 Захват лямбды — [this]
253 Вызывает It("should register a table and provide a valid handle", [this]() { // Note, this test doesn't really do anything a second time. // The test fixture depends on global state which currently cannot be cleaned // up. TableHandle Handle = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", Handle, InvalidTableHandle); })
```

<a id="sym-236022"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160702::__anon593a8f160802::__anon593a8f160902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 254 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160702::__anon593a8f160802::__anon593a8f160902()
```

Лямбда AST · строки 254–260

```
253 Захват лямбды — [this]
258 Объявляет — TableHandle Handle = RegisterTestTableA(TedsInterface);
259 Вызывает TestNotEqual("Expecting valid table handle", Handle, InvalidTableHandle)
```

<a id="sym-236023"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 265 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02()
```

Лямбда AST · строки 265–774

```
264 Захват лямбды — [this]
266 Вызывает BeforeEach([this]() { TestTableHandleA = RegisterTestTableA(TedsInterface); })
271 Вызывает AfterEach([this]() { CleanupTestRows(); })
276 Вызывает Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should should be able to create %d rows when called %d times"), RowCount, RowCount), [this, RowCount]() { for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); } }); } })
292 Вызывает Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should should be able to create %d rows when called once"), RowCount), [this, RowCount]() { auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual("Unexpected number of created rows", CreatedRows.Num(), RowCount); }); } })
312 Вызывает Describe("", [this]() { /** * Prerequisites for this batch of tests are: * - A test table is registered * - An add and remove observer is registered for FTestInt64Column */ BeforeEach([this]() { using namespace Queries; TestTableHandleA = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", TestTableHandleA, InvalidTableHandle); RegisterTestObserver<FTestColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &DataColumnA_AddObserverCallCount, &DataColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnC>( TEXT("Increment CallCount when FTestColumnC added"), TedsInterface, FObserver::EEvent::Add, &DataColumnC_AddObserverCallCount, &DataColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnB>( TEXT("Increment CallCount when FTestColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &DataColumnB_RemoveObserverCallCount, &DataColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", DataColumnB_RemoveObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &TagColumnA_AddObserverCallCount, &TagColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnC>( TEXT("Increment CallCount when FTestTagColumnC added"), TedsInterface, FObserver::EEvent::Add, &TagColumnC_AddObserverCallCount, &TagColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnB>( TEXT("Increment CallCount when FTestTagColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &TagColumnB_RemoveObserverCallCount, &TagColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", TagColumnB_RemoveObserverHandle != InvalidQueryHandle); }); AfterEach([this]() { CleanupTestRows(); }); Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column %d times"), RowCount, RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); } TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } }); Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column"), RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } }); Describe("RegisterQuery", [this]() { It("QueryCondition", [this]() { using namespace Queries; auto Query = TedsInterface->RegisterQuery( Select() .ReadOnly<FTestColumnD>() .Where((TColumn<FTestColumnA>() && TColumn<FTestColumnB>()) || TColumn<FTestColumnC>()) .Compile()); if(!TestNotEqual(TEXT("Expect RegisterQuery to provide a valid query handle"), Query, InvalidQueryHandle)) { return; } // Should not match { // Expected to have FTestColumnA && FTestColumnB but not FTestColumnD RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); } // Should match { // Expected to have FTestColumnA && FTestColumnB RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should not match { // Expected to have FTestColumnA only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should match { // Expected to have FTestColumnC only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnA>(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnC>(Handle, FTestColumnC{}); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } FQueryResult Result = TedsInterface->RunQuery( Query, CreateDirectQueryCallbackBinding([](IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns) { })); TestEqual(TEXT("Expect number of rows matched equal to created rows"), Result.Count, 2); TedsInterface->UnregisterQuery(Query); }); }); Describe("", [this]() { BeforeEach([this]() { CreateTestRows(1); }); Describe("RemoveRow(TableHandle)", [this]() { It("should remove row when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Row is available", TedsInterface->IsRowAvailable(Row)); TedsInterface->RemoveRow(Row); TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row)); CreatedRows.RemoveAt(0); }); It("should call observer of removed data column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); It("should call observer of removed tag column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); }); Describe("AddColumn(RowHandle, const UScriptStruct*)", [this]() { It("should add data column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with data column", [this]() { int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with tag column", [this]() { int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumn(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should invoke registered data column observer when called", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); It("should remove a single tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); }); It("should invoke registered tag column observer when called", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("AddColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should add a single column when called with single data column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple data columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered data column observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add a single column when called with single tag column", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple tag columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered tag column added observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()}; int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when RemoveColumns called with single column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should remove all columns when RemoveColumns called with multiple columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered observer when RemoveColumns called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); }); #if WITH_EDITOR Describe("", [this]() { constexpr int32 NumberOfTestRows = 4; BeforeEach([this]() { CreateTestRows(NumberOfTestRows); }); It("Processor Deferred Commands", [this]() { constexpr bool bIsTestingBatchModifications = false; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); It("Processor Deferred Commands with Batch Modifications", [this]() { constexpr bool bIsTestingBatchModifications = true; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); }); #endif // WITH_EDITOR })
```

<a id="sym-236024"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 267 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160b02()
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [this]
268 Записывает в TestTableHandleA значение RegisterTestTableA(TedsInterface)
```

<a id="sym-236025"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 272 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160c02()
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [this]
273 Вызывает CleanupTestRows()
```

<a id="sym-236026"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 277 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160d02()
```

Лямбда AST · строки 277–290

```
276 Захват лямбды — [this]
278 Цикл — for (int32 RowCount = 1; RowCount <= 2; ++RowCount)
280   Вызывает It(FString::Printf(TEXT("should should be able to create %d rows when called %d times"), RowCount, RowCount), [this, RowCount]() { for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); } })
```

<a id="sym-236027"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160d02::__anon593a8f160e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 281 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160d02::__anon593a8f160e02()
```

Лямбда AST · строки 281–288

```
280 Захват лямбды — [this, RowCount]
282 Цикл — for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex)
284   Объявляет — RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA);
285   Вызывает CreatedRows.Add(RowHandle)
286   Вызывает TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle)
```

<a id="sym-236028"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 293 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160f02()
```

Лямбда AST · строки 293–309

```
292 Захват лямбды — [this]
294 Цикл — for (int32 RowCount = 1; RowCount <= 2; ++RowCount)
296   Вызывает It(FString::Printf(TEXT("should should be able to create %d rows when called once"), RowCount), [this, RowCount]() { auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual("Unexpected number of created rows", CreatedRows.Num(), RowCount); })
```

<a id="sym-236029"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160f02::__anon593a8f161002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 297 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160f02::__anon593a8f161002()
```

Лямбда AST · строки 297–307

```
296 Захват лямбды — [this, RowCount]
298 Объявляет — auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle); };
304 Объявляет — RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback);
306 Вызывает TestEqual("Unexpected number of created rows", CreatedRows.Num(), RowCount)
```

<a id="sym-236030"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160f02::__anon593a8f161002::__anon593a8f161102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 299 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f160f02::__anon593a8f161002::__anon593a8f161102(RowHandle RowHandle)
```

Лямбда AST · строки 299–302

```
298 Захват лямбды — [this]
300 Вызывает CreatedRows.Add(RowHandle)
301 Вызывает TestNotEqual("Expecting valid row", RowHandle, InvalidRowHandle)
```

<a id="sym-236031"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 313 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202()
```

Лямбда AST · строки 313–772

```
312 Захват лямбды — [this]
319 Вызывает BeforeEach([this]() { using namespace Queries; TestTableHandleA = RegisterTestTableA(TedsInterface); TestNotEqual("Expecting valid table handle", TestTableHandleA, InvalidTableHandle); RegisterTestObserver<FTestColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &DataColumnA_AddObserverCallCount, &DataColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnC>( TEXT("Increment CallCount when FTestColumnC added"), TedsInterface, FObserver::EEvent::Add, &DataColumnC_AddObserverCallCount, &DataColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", DataColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestColumnB>( TEXT("Increment CallCount when FTestColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &DataColumnB_RemoveObserverCallCount, &DataColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", DataColumnB_RemoveObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &TagColumnA_AddObserverCallCount, &TagColumnA_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnA_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnC>( TEXT("Increment CallCount when FTestTagColumnC added"), TedsInterface, FObserver::EEvent::Add, &TagColumnC_AddObserverCallCount, &TagColumnC_AddObserverHandle); TestTrue("Expect valid query observer handle", TagColumnC_AddObserverHandle != InvalidQueryHandle); RegisterTestObserver<FTestTagColumnB>( TEXT("Increment CallCount when FTestTagColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &TagColumnB_RemoveObserverCallCount, &TagColumnB_RemoveObserverHandle); TestTrue("Expect valid query observer handle", TagColumnB_RemoveObserverHandle != InvalidQueryHandle); })
374 Вызывает AfterEach([this]() { CleanupTestRows(); })
379 Вызывает Describe("AddRow(TableHandle)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column %d times"), RowCount, RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); } TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } })
398 Вызывает Describe("BatchAddRow(TableHandle, int32, EditorDataStorageCreationCallbackRef)", [this]() { for (int32 RowCount = 1; RowCount <= 2; ++RowCount) { It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column"), RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); }); } })
418 Вызывает Describe("RegisterQuery", [this]() { It("QueryCondition", [this]() { using namespace Queries; auto Query = TedsInterface->RegisterQuery( Select() .ReadOnly<FTestColumnD>() .Where((TColumn<FTestColumnA>() && TColumn<FTestColumnB>()) || TColumn<FTestColumnC>()) .Compile()); if(!TestNotEqual(TEXT("Expect RegisterQuery to provide a valid query handle"), Query, InvalidQueryHandle)) { return; } // Should not match { // Expected to have FTestColumnA && FTestColumnB but not FTestColumnD RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); } // Should match { // Expected to have FTestColumnA && FTestColumnB RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should not match { // Expected to have FTestColumnA only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should match { // Expected to have FTestColumnC only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnA>(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnC>(Handle, FTestColumnC{}); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } FQueryResult Result = TedsInterface->RunQuery( Query, CreateDirectQueryCallbackBinding([](IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns) { })); TestEqual(TEXT("Expect number of rows matched equal to created rows"), Result.Count, 2); TedsInterface->UnregisterQuery(Query); }); })
482 Вызывает Describe("", [this]() { BeforeEach([this]() { CreateTestRows(1); }); Describe("RemoveRow(TableHandle)", [this]() { It("should remove row when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Row is available", TedsInterface->IsRowAvailable(Row)); TedsInterface->RemoveRow(Row); TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row)); CreatedRows.RemoveAt(0); }); It("should call observer of removed data column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); It("should call observer of removed tag column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); }); Describe("AddColumn(RowHandle, const UScriptStruct*)", [this]() { It("should add data column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with data column", [this]() { int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with tag column", [this]() { int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumn(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should invoke registered data column observer when called", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); It("should remove a single tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); }); It("should invoke registered tag column observer when called", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("AddColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should add a single column when called with single data column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple data columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered data column observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add a single column when called with single tag column", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple tag columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered tag column added observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()}; int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); }); Describe("RemoveColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when RemoveColumns called with single column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should remove all columns when RemoveColumns called with multiple columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered observer when RemoveColumns called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); }); })
748 Ветка препроцессора — #if WITH_EDITOR
749   Вызывает Describe("", [this]() { constexpr int32 NumberOfTestRows = 4; BeforeEach([this]() { CreateTestRows(NumberOfTestRows); }); It("Processor Deferred Commands", [this]() { constexpr bool bIsTestingBatchModifications = false; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); It("Processor Deferred Commands with Batch Modifications", [this]() { constexpr bool bIsTestingBatchModifications = true; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); }); })
```

<a id="sym-236032"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 320 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161302()
```

Лямбда AST · строки 320–372

```
319 Захват лямбды — [this]
321 Объявляет — using namespace Queries;
323 Записывает в TestTableHandleA значение RegisterTestTableA(TedsInterface)
324 Вызывает TestNotEqual("Expecting valid table handle", TestTableHandleA, InvalidTableHandle)
326 Вызывает RegisterTestObserver<FTestColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &DataColumnA_AddObserverCallCount, &DataColumnA_AddObserverHandle)
332 Вызывает TestTrue("Expect valid query observer handle", DataColumnA_AddObserverHandle != InvalidQueryHandle)
334 Вызывает RegisterTestObserver<FTestColumnC>( TEXT("Increment CallCount when FTestColumnC added"), TedsInterface, FObserver::EEvent::Add, &DataColumnC_AddObserverCallCount, &DataColumnC_AddObserverHandle)
340 Вызывает TestTrue("Expect valid query observer handle", DataColumnC_AddObserverHandle != InvalidQueryHandle)
342 Вызывает RegisterTestObserver<FTestColumnB>( TEXT("Increment CallCount when FTestColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &DataColumnB_RemoveObserverCallCount, &DataColumnB_RemoveObserverHandle)
348 Вызывает TestTrue("Expect valid query observer handle", DataColumnB_RemoveObserverHandle != InvalidQueryHandle)
350 Вызывает RegisterTestObserver<FTestTagColumnA>( TEXT("Increment CallCount when FTestColumnA added"), TedsInterface, FObserver::EEvent::Add, &TagColumnA_AddObserverCallCount, &TagColumnA_AddObserverHandle)
356 Вызывает TestTrue("Expect valid query observer handle", TagColumnA_AddObserverHandle != InvalidQueryHandle)
358 Вызывает RegisterTestObserver<FTestTagColumnC>( TEXT("Increment CallCount when FTestTagColumnC added"), TedsInterface, FObserver::EEvent::Add, &TagColumnC_AddObserverCallCount, &TagColumnC_AddObserverHandle)
364 Вызывает TestTrue("Expect valid query observer handle", TagColumnC_AddObserverHandle != InvalidQueryHandle)
366 Вызывает RegisterTestObserver<FTestTagColumnB>( TEXT("Increment CallCount when FTestTagColumnB removed"), TedsInterface, FObserver::EEvent::Remove, &TagColumnB_RemoveObserverCallCount, &TagColumnB_RemoveObserverHandle)
371 Вызывает TestTrue("Expect valid query observer handle", TagColumnB_RemoveObserverHandle != InvalidQueryHandle)
```

<a id="sym-236033"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 375 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161402()
```

Лямбда AST · строки 375–377

```
374 Захват лямбды — [this]
376 Вызывает CleanupTestRows()
```

<a id="sym-236034"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 380 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161502()
```

Лямбда AST · строки 380–396

```
379 Захват лямбды — [this]
381 Цикл — for (int32 RowCount = 1; RowCount <= 2; ++RowCount)
383   Вызывает It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column %d times"), RowCount, RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex) { RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(RowHandle); } TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); })
```

<a id="sym-236035"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161502::__anon593a8f161602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 384 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161502::__anon593a8f161602()
```

Лямбда AST · строки 384–394

```
383 Захват лямбды — [this, RowCount]
385 Объявляет — int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount;
387 Цикл — for (int32 CreatedRowIndex = 0; CreatedRowIndex < RowCount; ++CreatedRowIndex)
389   Объявляет — RowHandle RowHandle = TedsInterface->AddRow(TestTableHandleA);
390   Вызывает CreatedRows.Add(RowHandle)
393 Вызывает TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount)
```

<a id="sym-236036"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 399 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161702()
```

Лямбда AST · строки 399–416

```
398 Захват лямбды — [this]
400 Цикл — for (int32 RowCount = 1; RowCount <= 2; ++RowCount)
402   Вызывает It(FString::Printf(TEXT("should invoke Add observer %d times when called with table containing data column"), RowCount), [this, RowCount]() { int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount; auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); }; RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback); TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount); })
```

<a id="sym-236037"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161702::__anon593a8f161802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 403 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161702::__anon593a8f161802()
```

Лямбда AST · строки 403–414

```
402 Захват лямбды — [this, RowCount]
404 Объявляет — int64 PreviousQueryCallCount = DataColumnA_AddObserverCallCount;
406 Объявляет — auto RowInitializeCallback = [this](RowHandle RowHandle) { CreatedRows.Add(RowHandle); };
411 Объявляет — RowHandle RowHandle = TedsInterface->BatchAddRow(TestTableHandleA, RowCount, RowInitializeCallback);
413 Вызывает TestEqual(TEXT("Expect observer to be called correct number of times"), DataColumnA_AddObserverCallCount, PreviousQueryCallCount + RowCount)
```

<a id="sym-236038"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161702::__anon593a8f161802::__anon593a8f161902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 407 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161702::__anon593a8f161802::__anon593a8f161902(RowHandle RowHandle)
```

Лямбда AST · строки 407–409

```
406 Захват лямбды — [this]
408 Вызывает CreatedRows.Add(RowHandle)
```

<a id="sym-236039"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 419 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161a02()
```

Лямбда AST · строки 419–480

```
418 Захват лямбды — [this]
420 Вызывает It("QueryCondition", [this]() { using namespace Queries; auto Query = TedsInterface->RegisterQuery( Select() .ReadOnly<FTestColumnD>() .Where((TColumn<FTestColumnA>() && TColumn<FTestColumnB>()) || TColumn<FTestColumnC>()) .Compile()); if(!TestNotEqual(TEXT("Expect RegisterQuery to provide a valid query handle"), Query, InvalidQueryHandle)) { return; } // Should not match { // Expected to have FTestColumnA && FTestColumnB but not FTestColumnD RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); } // Should match { // Expected to have FTestColumnA && FTestColumnB RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should not match { // Expected to have FTestColumnA only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } // Should match { // Expected to have FTestColumnC only RowHandle Handle = TedsInterface->AddRow(TestTableHandleA); CreatedRows.Add(Handle); TedsInterface->RemoveColumn<FTestColumnA>(Handle); TedsInterface->RemoveColumn<FTestColumnB>(Handle); TedsInterface->AddColumn<FTestColumnC>(Handle, FTestColumnC{}); TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{}); } FQueryResult Result = TedsInterface->RunQuery( Query, CreateDirectQueryCallbackBinding([](IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns) { })); TestEqual(TEXT("Expect number of rows matched equal to created rows"), Result.Count, 2); TedsInterface->UnregisterQuery(Query); })
```

<a id="sym-236040"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161a02::__anon593a8f161b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 421 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161a02::__anon593a8f161b02()
```

Лямбда AST · строки 421–479

```
420 Захват лямбды — [this]
422 Объявляет — using namespace Queries;
423 Объявляет — auto Query = TedsInterface->RegisterQuery( Select() .ReadOnly<FTestColumnD>() .Where((TColumn<FTestColumnA>() && TColumn<FTestColumnB>()) || TColumn<FTestColumnC>()) .Compile());
429 Если (!TestNotEqual(TEXT("Expect RegisterQuery to provide a valid query handle"), Query, InvalidQueryHandle))
431   Завершает вызов без значения
437 Объявляет — RowHandle Handle = TedsInterface->AddRow(TestTableHandleA);
438 Вызывает CreatedRows.Add(Handle)
444 Объявляет — RowHandle Handle = TedsInterface->AddRow(TestTableHandleA);
445 Вызывает CreatedRows.Add(Handle)
446 Вызывает TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{})
452 Объявляет — RowHandle Handle = TedsInterface->AddRow(TestTableHandleA);
453 Вызывает CreatedRows.Add(Handle)
454 Вызывает TedsInterface->RemoveColumn<FTestColumnB>(Handle)
455 Вызывает TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{})
461 Объявляет — RowHandle Handle = TedsInterface->AddRow(TestTableHandleA);
462 Вызывает CreatedRows.Add(Handle)
463 Вызывает TedsInterface->RemoveColumn<FTestColumnA>(Handle)
464 Вызывает TedsInterface->RemoveColumn<FTestColumnB>(Handle)
465 Вызывает TedsInterface->AddColumn<FTestColumnC>(Handle, FTestColumnC{})
466 Вызывает TedsInterface->AddColumn<FTestColumnD>(Handle, FTestColumnD{})
469 Объявляет — FQueryResult Result = TedsInterface->RunQuery( Query, CreateDirectQueryCallbackBinding([](IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns) { }));
476 Вызывает TestEqual(TEXT("Expect number of rows matched equal to created rows"), Result.Count, 2)
478 Вызывает TedsInterface->UnregisterQuery(Query)
```

<a id="sym-236041"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161a02::__anon593a8f161b02::__anon593a8f161c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 472 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161a02::__anon593a8f161b02::__anon593a8f161c02(IDirectQueryContext& Context, const RowHandle* RowHandles, const FTestColumnD* DColumns)
```

Лямбда AST · строки 472–474

```
471 Захват лямбды — []
472 Пустое тело функции.
```

<a id="sym-236042"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 483 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02()
```

Лямбда AST · строки 483–746

```
482 Захват лямбды — [this]
484 Вызывает BeforeEach([this]() { CreateTestRows(1); })
489 Вызывает Describe("RemoveRow(TableHandle)", [this]() { It("should remove row when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Row is available", TedsInterface->IsRowAvailable(Row)); TedsInterface->RemoveRow(Row); TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row)); CreatedRows.RemoveAt(0); }); It("should call observer of removed data column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); It("should call observer of removed tag column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); }); })
529 Вызывает Describe("AddColumn(RowHandle, const UScriptStruct*)", [this]() { It("should add data column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with data column", [this]() { int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); }); It("should invoke registered observer when called with tag column", [this]() { int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); })
576 Вызывает Describe("RemoveColumn(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should invoke registered data column observer when called", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); It("should remove a single tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); }); It("should invoke registered tag column observer when called", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); })
623 Вызывает Describe("AddColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should add a single column when called with single data column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple data columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered data column observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); It("should add a single column when called with single tag column", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should add multiple column when called with multiple tag columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered tag column added observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()}; int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); }); })
705 Вызывает Describe("RemoveColumns(RowHandle, TConstArrayView<const UScriptStruct*>)", [this]() { It("should remove a single column when RemoveColumns called with single column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); }); It("should remove all columns when RemoveColumns called with multiple columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); }); It("should invoke registered observer when RemoveColumns called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); }); })
```

<a id="sym-236043"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 485 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161e02()
```

Лямбда AST · строки 485–487

```
484 Захват лямбды — [this]
486 Вызывает CreateTestRows(1)
```

<a id="sym-236044"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 490 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02()
```

Лямбда AST · строки 490–527

```
489 Захват лямбды — [this]
491 Вызывает It("should remove row when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Row is available", TedsInterface->IsRowAvailable(Row)); TedsInterface->RemoveRow(Row); TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row)); CreatedRows.RemoveAt(0); })
504 Вызывает It("should call observer of removed data column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); })
516 Вызывает It("should call observer of removed tag column when called on row that has the column", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveRow(Row); TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); CreatedRows.RemoveAt(0); })
```

<a id="sym-236045"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02::__anon593a8f162002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 492 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02::__anon593a8f162002()
```

Лямбда AST · строки 492–502

```
491 Захват лямбды — [this]
493 Объявляет — RowHandle Row = CreatedRows[0];
494 Вызывает TestTrue("Row is available", TedsInterface->IsRowAvailable(Row))
496 Вызывает TedsInterface->RemoveRow(Row)
499 Вызывает TestFalse("Row is not available", TedsInterface->IsRowAvailable(Row))
501 Вызывает CreatedRows.RemoveAt(0)
```

<a id="sym-236046"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02::__anon593a8f162102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 505 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02::__anon593a8f162102()
```

Лямбда AST · строки 505–514

```
504 Захват лямбды — [this]
506 Объявляет — int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount;
508 Объявляет — RowHandle Row = CreatedRows[0];
509 Вызывает TedsInterface->RemoveRow(Row)
511 Вызывает TestEqual("Expected observer called", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1)
513 Вызывает CreatedRows.RemoveAt(0)
```

<a id="sym-236047"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02::__anon593a8f162202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 517 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f161f02::__anon593a8f162202()
```

Лямбда AST · строки 517–526

```
516 Захват лямбды — [this]
518 Объявляет — int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount;
520 Объявляет — RowHandle Row = CreatedRows[0];
521 Вызывает TedsInterface->RemoveRow(Row)
523 Вызывает TestEqual("Expected observer called", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1)
525 Вызывает CreatedRows.RemoveAt(0)
```

<a id="sym-236048"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 530 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302()
```

Лямбда AST · строки 530–574

```
529 Захват лямбды — [this]
531 Вызывает It("should add data column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()}))); })
544 Вызывает It("should invoke registered observer when called with data column", [this]() { int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); })
553 Вызывает It("should add tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()}))); })
566 Вызывает It("should invoke registered observer when called with tag column", [this]() { int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); })
```

<a id="sym-236049"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 532 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162402()
```

Лямбда AST · строки 532–542

```
531 Захват лямбды — [this]
533 Объявляет — RowHandle Row = CreatedRows[0];
534 Вызывает TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()})))
537 Вызывает TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct())
539 Вызывает TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnC::StaticStruct()})))
```

<a id="sym-236050"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 545 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162502()
```

Лямбда AST · строки 545–551

```
544 Захват лямбды — [this]
546 Объявляет — int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount;
547 Объявляет — RowHandle Row = CreatedRows[0];
548 Вызывает TedsInterface->AddColumn(Row, FTestColumnC::StaticStruct())
550 Вызывает TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236051"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 554 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162602()
```

Лямбда AST · строки 554–564

```
553 Захват лямбды — [this]
555 Объявляет — RowHandle Row = CreatedRows[0];
556 Вызывает TestFalse("Expect row to not have column about to be added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()})))
559 Вызывает TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct())
561 Вызывает TestTrue("Expect row to have column added", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnC::StaticStruct()})))
```

<a id="sym-236052"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 567 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162302::__anon593a8f162702()
```

Лямбда AST · строки 567–573

```
566 Захват лямбды — [this]
568 Объявляет — int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount;
569 Объявляет — RowHandle Row = CreatedRows[0];
570 Вызывает TedsInterface->AddColumn(Row, FTestTagColumnC::StaticStruct())
572 Вызывает TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236053"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 577 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802()
```

Лямбда AST · строки 577–621

```
576 Захват лямбды — [this]
578 Вызывает It("should remove a single column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); })
590 Вызывает It("should invoke registered data column observer when called", [this]() { int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); })
600 Вызывает It("should remove a single tag column when called", [this]() { RowHandle Row = CreatedRows[0]; TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()}))); })
612 Вызывает It("should invoke registered tag column observer when called", [this]() { int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct()); TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); })
```

<a id="sym-236054"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 579 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162902()
```

Лямбда AST · строки 579–588

```
578 Захват лямбды — [this]
580 Объявляет — RowHandle Row = CreatedRows[0];
581 Вызывает TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()})))
584 Вызывает TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct())
586 Вызывает TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()})))
```

<a id="sym-236055"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 591 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162a02()
```

Лямбда AST · строки 591–598

```
590 Захват лямбды — [this]
592 Объявляет — int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount;
593 Объявляет — RowHandle Row = CreatedRows[0];
595 Вызывает TedsInterface->RemoveColumn(Row, FTestColumnB::StaticStruct())
597 Вызывает TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236056"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 601 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162b02()
```

Лямбда AST · строки 601–610

```
600 Захват лямбды — [this]
602 Объявляет — RowHandle Row = CreatedRows[0];
603 Вызывает TestTrue("Expected to have column about to be removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()})))
606 Вызывает TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct())
608 Вызывает TestFalse("Expected to no longer have removed column", TedsInterface->HasColumns(Row, MakeArrayView({FTestTagColumnB::StaticStruct()})))
```

<a id="sym-236057"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 613 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162802::__anon593a8f162c02()
```

Лямбда AST · строки 613–620

```
612 Захват лямбды — [this]
614 Объявляет — int64 PreviousQueryCallCount = TagColumnB_RemoveObserverCallCount;
615 Объявляет — RowHandle Row = CreatedRows[0];
617 Вызывает TedsInterface->RemoveColumn(Row, FTestTagColumnB::StaticStruct())
619 Вызывает TestEqual("Expect observer to have been called one time", TagColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236058"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 624 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02()
```

Лямбда AST · строки 624–703

```
623 Захват лямбды — [this]
625 Вызывает It("should add a single column when called with single data column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); })
639 Вызывает It("should add multiple column when called with multiple data columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); })
653 Вызывает It("should invoke registered data column observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); })
665 Вызывает It("should add a single column when called with single tag column", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); })
679 Вызывает It("should add multiple column when called with multiple tag columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns)); TedsInterface->AddColumns(Row, Columns); TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); })
693 Вызывает It("should invoke registered tag column added observer when called", [this]() { TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()}; int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->AddColumns(Row, Columns); TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1); })
```

<a id="sym-236059"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f162e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 626 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f162e02()
```

Лямбда AST · строки 626–637

```
625 Захват лямбды — [this]
627 Объявляет — TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()};
629 Объявляет — RowHandle Row = CreatedRows[0];
630 Вызывает TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns))
633 Вызывает TedsInterface->AddColumns(Row, Columns)
635 Вызывает TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns))
```

<a id="sym-236060"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f162f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 640 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f162f02()
```

Лямбда AST · строки 640–651

```
639 Захват лямбды — [this]
641 Объявляет — TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct(), FTestColumnD::StaticStruct()};
643 Объявляет — RowHandle Row = CreatedRows[0];
644 Вызывает TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns))
647 Вызывает TedsInterface->AddColumns(Row, Columns)
649 Вызывает TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns))
```

<a id="sym-236061"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 654 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163002()
```

Лямбда AST · строки 654–663

```
653 Захват лямбды — [this]
655 Объявляет — TArray<const UScriptStruct*> Columns = {FTestColumnC::StaticStruct()};
657 Объявляет — int64 PreviousQueryCallCount = DataColumnC_AddObserverCallCount;
658 Объявляет — RowHandle Row = CreatedRows[0];
660 Вызывает TedsInterface->AddColumns(Row, Columns)
662 Вызывает TestEqual("Expect observer to have been called one time", DataColumnC_AddObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236062"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 666 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163102()
```

Лямбда AST · строки 666–677

```
665 Захват лямбды — [this]
667 Объявляет — TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()};
669 Объявляет — RowHandle Row = CreatedRows[0];
670 Вызывает TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns))
673 Вызывает TedsInterface->AddColumns(Row, Columns)
675 Вызывает TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns))
```

<a id="sym-236063"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 680 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163202()
```

Лямбда AST · строки 680–691

```
679 Захват лямбды — [this]
681 Объявляет — TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct(), FTestTagColumnD::StaticStruct()};
683 Объявляет — RowHandle Row = CreatedRows[0];
684 Вызывает TestFalse("Expected to not have column about to be added", TedsInterface->HasColumns(Row, Columns))
687 Вызывает TedsInterface->AddColumns(Row, Columns)
689 Вызывает TestTrue("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns))
```

<a id="sym-236064"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 694 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f162d02::__anon593a8f163302()
```

Лямбда AST · строки 694–702

```
693 Захват лямбды — [this]
695 Объявляет — TArray<const UScriptStruct*> Columns = {FTestTagColumnC::StaticStruct()};
697 Объявляет — int64 PreviousQueryCallCount = TagColumnC_AddObserverCallCount;
698 Объявляет — RowHandle Row = CreatedRows[0];
699 Вызывает TedsInterface->AddColumns(Row, Columns)
701 Вызывает TestEqual("Expect observer to have been called one time", TagColumnC_AddObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236065"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 706 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402()
```

Лямбда AST · строки 706–745

```
705 Захват лямбды — [this]
707 Вызывает It("should remove a single column when RemoveColumns called with single column", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()}))); })
721 Вызывает It("should remove all columns when RemoveColumns called with multiple columns", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()}; RowHandle Row = CreatedRows[0]; TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns)); TedsInterface->RemoveColumns(Row, Columns); TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns)); })
735 Вызывает It("should invoke registered observer when RemoveColumns called", [this]() { TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()}; int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount; RowHandle Row = CreatedRows[0]; TedsInterface->RemoveColumns(Row, Columns); TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1); })
```

<a id="sym-236066"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402::__anon593a8f163502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 708 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402::__anon593a8f163502()
```

Лямбда AST · строки 708–719

```
707 Захват лямбды — [this]
709 Объявляет — TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()};
711 Объявляет — RowHandle Row = CreatedRows[0];
712 Вызывает TestTrue("Expected to not column about to be removed", TedsInterface->HasColumns(Row, Columns))
715 Вызывает TedsInterface->RemoveColumns(Row, Columns)
717 Вызывает TestFalse("Expected to not have column that was removed", TedsInterface->HasColumns(Row, MakeArrayView({FTestColumnB::StaticStruct()})))
```

<a id="sym-236067"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402::__anon593a8f163602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 722 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402::__anon593a8f163602()
```

Лямбда AST · строки 722–733

```
721 Захват лямбды — [this]
723 Объявляет — TArray<const UScriptStruct*> Columns = {FTestColumnA::StaticStruct(), FTestColumnB::StaticStruct()};
725 Объявляет — RowHandle Row = CreatedRows[0];
726 Вызывает TestTrue("Expected to have columns about to be removed", TedsInterface->HasColumns(Row, Columns))
729 Вызывает TedsInterface->RemoveColumns(Row, Columns)
731 Вызывает TestFalse("Expected to have column about to be added", TedsInterface->HasColumns(Row, Columns))
```

<a id="sym-236068"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402::__anon593a8f163702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 736 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f161d02::__anon593a8f163402::__anon593a8f163702()
```

Лямбда AST · строки 736–744

```
735 Захват лямбды — [this]
737 Объявляет — TArray<const UScriptStruct*> Columns = {FTestColumnB::StaticStruct()};
739 Объявляет — int64 PreviousQueryCallCount = DataColumnB_RemoveObserverCallCount;
740 Объявляет — RowHandle Row = CreatedRows[0];
741 Вызывает TedsInterface->RemoveColumns(Row, Columns)
743 Вызывает TestEqual("Expect observer to have been called one time", DataColumnB_RemoveObserverCallCount, PreviousQueryCallCount + 1)
```

<a id="sym-236069"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 750 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802()
```

Лямбда AST · строки 750–769

```
749 Захват лямбды — [this]
751 Объявляет — constexpr int32 NumberOfTestRows = 4;
753 Вызывает BeforeEach([this]() { CreateTestRows(NumberOfTestRows); })
758 Вызывает It("Processor Deferred Commands", [this]() { constexpr bool bIsTestingBatchModifications = false; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); })
764 Вызывает It("Processor Deferred Commands with Batch Modifications", [this]() { constexpr bool bIsTestingBatchModifications = true; TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows); })
```

<a id="sym-236070"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802::__anon593a8f163902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 754 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802::__anon593a8f163902()
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — [this]
755 Вызывает CreateTestRows(NumberOfTestRows)
```

<a id="sym-236071"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802::__anon593a8f163a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 759 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802::__anon593a8f163a02()
```

Лямбда AST · строки 759–762

```
758 Захват лямбды — [this]
760 Объявляет — constexpr bool bIsTestingBatchModifications = false;
761 Вызывает TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows)
```

<a id="sym-236072"></a>

## UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802::__anon593a8f163b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDataStorageInterfaceTests.cpp, строка 765 · function

```
UE::Editor::DataStorage::Tests::END_DEFINE_SPEC::__anon593a8f160502::__anon593a8f160a02::__anon593a8f161202::__anon593a8f163802::__anon593a8f163b02()
```

Лямбда AST · строки 765–768

```
764 Захват лямбды — [this]
766 Объявляет — constexpr bool bIsTestingBatchModifications = true;
767 Вызывает TestDeferredModifications(bIsTestingBatchModifications, NumberOfTestRows)
```

<a id="sym-236073"></a>

## WaitForFinalization

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 13 · function

```
void WaitForFinalization(std::condition_variable & WaitVariable,std::mutex & WaitMutex,std::atomic<bool> & bRunFlag,std::atomic<uint32> & CompletedThreadCount,const std::chrono::duration<Rep,Period> & MaxWaitTime)
```

AST · строки 13–25

```
16 Объявляет — std::unique_lock<std::mutex> WaitLock(WaitMutex);
17 Записывает в bRunFlag значение false
18 Объявляет — std::chrono::system_clock::time_point StartTime = std::chrono::system_clock::now();
19 Цикл с условием — while (CompletedThreadCount != ThreadCount && std::chrono::duration_cast<std::chrono::milliseconds>(std::chrono::system_clock::now() - StartTime) < MaxWaitTime)
22   Вызывает WaitVariable.wait_for(WaitLock, MaxWaitTime)
24 Вызывает REQUIRE(CompletedThreadCount == ThreadCount)
```

<a id="sym-236074"></a>

## Reserve

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 43 · prototype

```
Threads. Reserve(ThreadCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-236075"></a>

## __anon76c8f20d0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 47 · function

```
__anon76c8f20d0102()
```

Лямбда AST · строки 47–60

```
46 Захват лямбды — [&Buffer, &bKeepRunning, &FailedAllocations, &CompletedThreadCount, &CompletionSync]
48 Цикл с условием — while (bKeepRunning)
50   Объявляет — void* Data = Buffer.AllocateUninitialized(128, 4);
51   Если (Data == nullptr)
53     Операция — FailedAllocations++
56 Если (++CompletedThreadCount == ThreadCount)
58   Вызывает CompletionSync.notify_all()
```

<a id="sym-236076"></a>

## join

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 68 · prototype

```
Thread. join()
```

Реализация для этой записи пока не установлена.

<a id="sym-236077"></a>

## Reserve

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 90 · prototype

```
Threads. Reserve(ThreadCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-236078"></a>

## __anon76c8f20d0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 95 · function

```
__anon76c8f20d0202()
```

Лямбда AST · строки 95–121

```
93 Захват лямбды — [ ThreadCounter, &Buffer, &bKeepRunning, &FailedAllocations, &CompletedThreadCount, &CompletionSync]
96 Объявляет — static constexpr uint32 MemoryAllocationSizes[] = { 128, 32, 14332, 741, 8871, 48, 27335 };
97 Объявляет — static constexpr uint32 MemoryAllocationSizeCount = sizeof(MemoryAllocationSizes) / sizeof(MemoryAllocationSizes[0]);
99 Объявляет — uint32 MemoryAllocationSizeIndex = ThreadCounter;
100 Цикл с условием — while (bKeepRunning)
103   Операция — ++MemoryAllocationSizeIndex
104   Если (MemoryAllocationSizeIndex >= MemoryAllocationSizeCount)
106     Записывает в MemoryAllocationSizeIndex значение 0
109   Объявляет — void* Data = Buffer.AllocateUninitialized(static_cast<size_t>(MemoryAllocationSizes[MemoryAllocationSizeIndex]), 4);
110   Если (Data == nullptr)
112     Операция — FailedAllocations++
115   Вызывает std::this_thread::sleep_for(1ms)
117 Если (++CompletedThreadCount == ThreadCount)
119   Вызывает CompletionSync.notify_all()
```

<a id="sym-236079"></a>

## BatchDelete

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 127 · prototype

```
Buffer. BatchDelete()
```

Реализация для этой записи пока не установлена.

<a id="sym-236080"></a>

## join

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 134 · prototype

```
Thread. join()
```

Реализация для этой записи пока не установлена.

<a id="sym-236081"></a>

## BatchDelete

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 199 · prototype

```
Buffer. BatchDelete()
```

Реализация для этой записи пока не установлена.

<a id="sym-236082"></a>

## TestObject::TestObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 213 · function

```
TestObject::TestObject(int Id,int * Counter)
```

AST · строки 213–213

```
213 Инициализирует — : Id(Id), Counter(Counter)
213 Пустое тело функции.
```

<a id="sym-236083"></a>

## TestObject::~TestObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Tests/TypedElementDatabaseScratchBufferTests.cpp, строка 214 · function

```
TestObject::~TestObject()
```

AST · строки 214–218

```
216 Вызывает REQUIRE(Id == *Counter)
217 Операция — (*Counter)--
```

<a id="sym-236084"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.cpp, строка 10 · function

```
void UWidgetReferenceColumnUpdateFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 10–14

```
12 Вызывает RegisterDeleteRowOnWidgetDeleteQuery(DataStorage)
13 Вызывает RegisterDeleteColumnOnWidgetDeleteQuery(DataStorage)
```

<a id="sym-236085"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterDeleteRowOnWidgetDeleteQuery

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.cpp, строка 16 · function

```
void UWidgetReferenceColumnUpdateFactory::RegisterDeleteRowOnWidgetDeleteQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 16–34

```
18 Объявляет — using namespace UE::Editor::DataStorage::Queries;
20 Вызывает DataStorage.RegisterQuery( Select( TEXT("Delete row with deleted widget"), FPhaseAmble(FPhaseAmble::ELocation::Preamble, EQueryTickPhase::FrameEnd), [](IQueryContext& Context, RowHandle Row, const FTypedElementSlateWidgetReferenceColumn& WidgetReference) { if (!WidgetReference.TedsWidget.IsValid()) { Context.RemoveRow(Row); } }) .Where() .All<FTypedElementSlateWidgetReferenceDeletesRowTag>() .Compile())
```

<a id="sym-236086"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterDeleteRowOnWidgetDeleteQuery::__anon7adc53b60102

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.cpp, строка 25 · function

```
UWidgetReferenceColumnUpdateFactory::RegisterDeleteRowOnWidgetDeleteQuery::__anon7adc53b60102(IQueryContext& Context, RowHandle Row, const FTypedElementSlateWidgetReferenceColumn& WidgetReference)
```

Лямбда AST · строки 25–30

```
24 Захват лямбды — []
26 Если (!WidgetReference.TedsWidget.IsValid())
28   Вызывает Context.RemoveRow(Row)
```

<a id="sym-236087"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterDeleteColumnOnWidgetDeleteQuery

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.cpp, строка 36 · function

```
void UWidgetReferenceColumnUpdateFactory::RegisterDeleteColumnOnWidgetDeleteQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 36–54

```
38 Объявляет — using namespace UE::Editor::DataStorage::Queries;
40 Вызывает DataStorage.RegisterQuery( Select( TEXT("Delete widget columns for deleted widget"), FPhaseAmble(FPhaseAmble::ELocation::Preamble, EQueryTickPhase::FrameEnd), [](IQueryContext& Context, RowHandle Row, const FTypedElementSlateWidgetReferenceColumn& WidgetReference) { if (!WidgetReference.TedsWidget.IsValid()) { Context.RemoveColumns<FTypedElementSlateWidgetReferenceColumn>(Row); } }) .Where() .None<FTypedElementSlateWidgetReferenceDeletesRowTag>() .Compile())
```

<a id="sym-236088"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterDeleteColumnOnWidgetDeleteQuery::__anon7adc53b60202

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.cpp, строка 45 · function

```
UWidgetReferenceColumnUpdateFactory::RegisterDeleteColumnOnWidgetDeleteQuery::__anon7adc53b60202(IQueryContext& Context, RowHandle Row, const FTypedElementSlateWidgetReferenceColumn& WidgetReference)
```

Лямбда AST · строки 45–50

```
44 Захват лямбды — []
46 Если (!WidgetReference.TedsWidget.IsValid())
48   Вызывает Context.RemoveColumns<FTypedElementSlateWidgetReferenceColumn>(Row)
```

<a id="sym-236089"></a>

## UWidgetReferenceColumnUpdateFactory::~UWidgetReferenceColumnUpdateFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.h, строка 21 · prototype

```
UWidgetReferenceColumnUpdateFactory::~UWidgetReferenceColumnUpdateFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236090"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.h, строка 23 · prototype

```
void UWidgetReferenceColumnUpdateFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236084)

<a id="sym-236091"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterDeleteRowOnWidgetDeleteQuery

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.h, строка 26 · prototype

```
void UWidgetReferenceColumnUpdateFactory::RegisterDeleteRowOnWidgetDeleteQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236085)

<a id="sym-236092"></a>

## UWidgetReferenceColumnUpdateFactory::RegisterDeleteColumnOnWidgetDeleteQuery

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Processors/WidgetReferenceColumnUpdateProcessor.h, строка 27 · prototype

```
void UWidgetReferenceColumnUpdateFactory::RegisterDeleteColumnOnWidgetDeleteQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236087)

<a id="sym-236093"></a>

## UE::Editor::DataStorage::Private::__anon8b03c3c40102

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.cpp, строка 19 · function

```
UE::Editor::DataStorage::Private::__anon8b03c3c40102(FOutputDevice& Output)
```

Лямбда AST · строки 19–30

```
18 Захват лямбды — []
20 Если (IUiProvider* UiStorage = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName))
22   Вызывает Output.Log(TEXT("The Typed Elements Data Storage has recorded the following widget purposes:"))
23   Вызывает UiStorage->ListWidgetPurposes( [&Output](FName Purpose, IUiProvider::EPurposeType, const FText& Description) { Output.Logf(TEXT("    %s - %s"), *Purpose.ToString(), *Description.ToString()); })
28   Вызывает Output.Log(TEXT("End of Typed Elements Data Storage widget purpose list."))
```

<a id="sym-236094"></a>

## UE::Editor::DataStorage::Private::__anon8b03c3c40102::__anon8b03c3c40202

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.cpp, строка 25 · function

```
UE::Editor::DataStorage::Private::__anon8b03c3c40102::__anon8b03c3c40202(FName Purpose, IUiProvider::EPurposeType, const FText& Description)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&Output]
26 Вызывает Output.Logf(TEXT("    %s - %s"), *Purpose.ToString(), *Description.ToString())
```

<a id="sym-236095"></a>

## FTedsUIModule::StartupModule

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.cpp, строка 40 · function

```
void FTedsUIModule::StartupModule()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-236096"></a>

## FTedsUIModule::ShutdownModule

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.cpp, строка 44 · function

```
void FTedsUIModule::ShutdownModule()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-236097"></a>

## FTedsUIModule::AddReferencedObjects

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.cpp, строка 48 · function

```
void FTedsUIModule::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-236098"></a>

## FTedsUIModule::GetReferencerName

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.cpp, строка 52 · function

```
FString FTedsUIModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "TEDS: Editor Data Storage UI Module". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("TEDS: Editor Data Storage UI Module")
```

<a id="sym-236099"></a>

## FTedsUIModule::~FTedsUIModule

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.h, строка 13 · prototype

```
FTedsUIModule::~FTedsUIModule()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236100"></a>

## FTedsUIModule::StartupModule

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.h, строка 19 · prototype

```
void FTedsUIModule::StartupModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236095)

<a id="sym-236101"></a>

## FTedsUIModule::ShutdownModule

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.h, строка 20 · prototype

```
void FTedsUIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236096)

<a id="sym-236102"></a>

## FTedsUIModule::AddReferencedObjects

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.h, строка 27 · prototype

```
void FTedsUIModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0237.md#sym-236097)

<a id="sym-236103"></a>

## FTedsUIModule::GetReferencerName

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/TedsUIModule.h, строка 28 · prototype

```
FString FTedsUIModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236098)

<a id="sym-236104"></a>

## UExportedTextWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 20 · function

```
void UExportedTextWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 20–24

```
23 Вызывает DataStorageUi.RegisterWidgetFactory(DataStorageUi.FindPurpose(DataStorageUi.GetDefaultWidgetPurposeID()), FExportedTextWidgetConstructor::StaticStruct())
```

<a id="sym-236105"></a>

## FExportedTextWidgetConstructor::FExportedTextWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 30 · function

```
FExportedTextWidgetConstructor::FExportedTextWidgetConstructor()
```

AST · строки 30–33

```
31 Инициализирует — : Super(FExportedTextWidgetConstructor::StaticStruct())
32 Пустое тело функции.
```

<a id="sym-236106"></a>

## FExportedTextWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 35 · function

```
TConstArrayView<const UScriptStruct * > FExportedTextWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 35–44

```
37 Объявляет — using namespace UE::Editor::DataStorage;
39 Объявляет — static TTypedElementColumnTypeList< FTypedElementRowReferenceColumn, FTypedElementScriptStructTypeInfoColumn, FExportedTextWidgetTag> Columns;
43 Возвращает Columns
```

<a id="sym-236107"></a>

## FExportedTextWidgetConstructor::GetQueryConditions

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 46 · function

```
const UE::Editor::DataStorage::Queries::FConditions * FExportedTextWidgetConstructor::GetQueryConditions(const UE::Editor::DataStorage::ICoreProvider * Storage) const
```

AST · строки 46–55

```
49 Если (MatchedColumn.IsCompiled() && !MatchedColumn.IsEmpty())
51   Возвращает &MatchedColumn
54 Возвращает nullptr
```

<a id="sym-236108"></a>

## FExportedTextWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 57 · function

```
FText FExportedTextWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 57–73

```
60 Если (FTypedElementScriptStructTypeInfoColumn* TypeInfoColumn = DataStorage->GetColumn<FTypedElementScriptStructTypeInfoColumn>(Row))
62   Возвращает DescribeColumnType(TypeInfoColumn->TypeInfo.Get())
67 Иначе
67   Если (MatchedColumn.IsCompiled() && !MatchedColumn.IsEmpty())
69     Возвращает DescribeColumnType(MatchedColumn.GetColumns()[0].Get())
72 Возвращает FText::GetEmpty()
```

<a id="sym-236109"></a>

## FExportedTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 75 · function

```
TSharedPtr<SWidget> FExportedTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 75–117

```
80 Объявляет — using namespace UE::Editor::DataStorage::Queries;
82 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
84 Если (FTypedElementScriptStructTypeInfoColumn* TypeInfoColumn = DataStorage->GetColumn<FTypedElementScriptStructTypeInfoColumn>(WidgetRow))
86   Объявляет — TWeakObjectPtr<const UScriptStruct> ColumnTypeInfo = TypeInfoColumn->TypeInfo;
88   Если (ColumnTypeInfo.IsValid())
93     Записывает в MatchedColumn значение FConditions(TColumn(ColumnTypeInfo)).Compile(FEditorStorageQueryConditionCompileContext(DataStorage))
95     Возвращает SNew(STextBlock) .Text(Binder.BindColumnData(ColumnTypeInfo, [](const TWeakObjectPtr<const UScriptStruct>& InTypeInfo, const void* InData) { if (InTypeInfo.IsValid()) { if (InData) { FString Label; InTypeInfo->ExportText(Label, InData, InData, nullptr, PPF_None, nullptr); return FText::FromString(Label); } else { return FText::Format(LOCTEXT("ColumnNotFoundText", "Column {0} not found on row"), InTypeInfo->GetDisplayNameText()); } } return LOCTEXT("MissingTypeInfoText", "Missing type info for column"); }))
116 Возвращает SNullWidget::NullWidget
```

<a id="sym-236110"></a>

## FExportedTextWidgetConstructor::CreateWidget::__anonb7589c6a0102

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/ExportedTextWidget.cpp, строка 97 · function

```
FExportedTextWidgetConstructor::CreateWidget::__anonb7589c6a0102(const TWeakObjectPtr<const UScriptStruct>& InTypeInfo, const void* InData)
```

Лямбда AST · строки 97–112

```
96 Захват лямбды — []
98 Если (InTypeInfo.IsValid())
100   Если (InData)
102     Объявляет — FString Label;
103     Вызывает InTypeInfo->ExportText(Label, InData, InData, nullptr, PPF_None, nullptr)
104     Возвращает FText::FromString(Label)
106   Иначе
108     Возвращает FText::Format(LOCTEXT("ColumnNotFoundText", "Column {0} not found on row"), InTypeInfo->GetDisplayNameText())
111 Возвращает LOCTEXT("MissingTypeInfoText", "Missing type info for column")
```

<a id="sym-236111"></a>

## UGeneralWidgetRegistrationFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/GeneralWidgetRegistrationFactory.cpp, строка 14 · function

```
void UGeneralWidgetRegistrationFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 14–38

```
16 Вызывает DataStorageUi.RegisterWidgetPurpose( DataStorageUi.GetDefaultWidgetPurposeID(), UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "Default", UE::Editor::DataStorage::IUiProvider::EPurposeType::Generic, LOCTEXT("GeneralCellDefaultPurpose", "The default widget to use in cells if no other specialization is provide.")))
22 Вызывает DataStorageUi.RegisterWidgetPurpose( DataStorageUi.GetGeneralWidgetPurposeID(), UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralCellPurpose", "General purpose widgets that can be used as cells for specific columns or column combinations.")))
28 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Cell", "Large", UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralLargeCellPurpose", "General purpose widgets that are specifically designed to be embedded in a space larger than a single cell."), DataStorageUi.GetGeneralWidgetPurposeID()))
34 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "Header", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralHeaderPurpose", "General purpose widget that can be used as a header.")))
```

<a id="sym-236112"></a>

## ULabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/LabelWidget.cpp, строка 25 · function

```
void ULabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 25–37

```
28 Объявляет — using namespace UE::Editor::DataStorage::Queries;
30 Вызывает DataStorageUi.RegisterWidgetFactory<FLabelWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementLabelColumn>() || (TColumn<FTypedElementLabelColumn>() && TColumn<FTypedElementLabelHashColumn>()))
34 Вызывает DataStorageUi.RegisterWidgetFactory<FLabelWidgetConstructor>( DataStorageUi.FindPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None).GeneratePurposeID()), TColumn<FTypedElementLabelColumn>() || (TColumn<FTypedElementLabelColumn>() && TColumn<FTypedElementLabelHashColumn>()))
```

<a id="sym-236113"></a>

## ULabelWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/LabelWidget.cpp, строка 39 · function

```
void ULabelWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 39–46

```
41 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralRowLabelPurpose", "Specific purpose to request a widget to display a user facing display name for a row."), DataStorageUi.GetGeneralWidgetPurposeID()))
```

<a id="sym-236114"></a>

## FLabelWidgetConstructor::FLabelWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/LabelWidget.cpp, строка 53 · function

```
FLabelWidgetConstructor::FLabelWidgetConstructor()
```

AST · строки 53–56

```
54 Инициализирует — : Super(StaticStruct())
55 Пустое тело функции.
```

<a id="sym-236115"></a>

## FLabelWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/LabelWidget.cpp, строка 58 · function

```
TConstArrayView<const UScriptStruct * > FLabelWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 58–65

```
60 Объявляет — static const UE::Editor::DataStorage::TTypedElementColumnTypeList< FTypedElementRowReferenceColumn, FTypedElementU64IntValueCacheColumn, FExternalWidgetSelectionColumn> Columns;
64 Возвращает Columns
```

<a id="sym-236116"></a>

## FLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/LabelWidget.cpp, строка 67 · function

```
TSharedPtr<SWidget> FLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 67–76

```
71 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
73 Возвращает SNew(STextBlock) .Text(Binder.BindText(&FTypedElementLabelColumn::Label)) .ToolTipText(Binder.BindText(&FTypedElementLabelColumn::Label))
```

<a id="sym-236117"></a>

## UPackagePathWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 16 · function

```
void UPackagePathWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 16–25

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorageUi.RegisterWidgetFactory<FPackagePathWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementPackagePathColumn>())
23 Вызывает DataStorageUi.RegisterWidgetFactory<FLoadedPackagePathWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementPackageLoadedPathColumn>())
```

<a id="sym-236118"></a>

## FPackagePathWidgetConstructor::FPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 33 · function

```
FPackagePathWidgetConstructor::FPackagePathWidgetConstructor()
```

AST · строки 33–36

```
34 Инициализирует — : Super(FPackagePathWidgetConstructor::StaticStruct())
35 Пустое тело функции.
```

<a id="sym-236119"></a>

## FPackagePathWidgetConstructor::FPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 38 · function

```
FPackagePathWidgetConstructor::FPackagePathWidgetConstructor(const UScriptStruct * InTypeInfo)
```

AST · строки 38–41

```
39 Инициализирует — : Super(FPackagePathWidgetConstructor::StaticStruct())
40 Пустое тело функции.
```

<a id="sym-236120"></a>

## FPackagePathWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 43 · function

```
TSharedPtr<SWidget> FPackagePathWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 43–48

```
45 Возвращает SNew(STextBlock) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Justification(ETextJustify::Right)
```

<a id="sym-236121"></a>

## FPackagePathWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 50 · function

```
bool FPackagePathWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 50–69

```
56 Объявляет — UE::Editor::DataStorage::RowHandle TargetRow = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row)->Row;
57 Если (const FTypedElementPackagePathColumn* Path = DataStorage->GetColumn<FTypedElementPackagePathColumn>(TargetRow))
59   Объявляет — STextBlock* TextWidget = static_cast<STextBlock*>(Widget.Get());
60   Объявляет — FText Text = FText::FromString(Path->Path);
61   Вызывает TextWidget->SetToolTipText(Text)
62   Вызывает TextWidget->SetText(MoveTemp(Text))
63   Возвращает true
65 Иначе
67   Возвращает false
```

<a id="sym-236122"></a>

## FLoadedPackagePathWidgetConstructor::FLoadedPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 77 · function

```
FLoadedPackagePathWidgetConstructor::FLoadedPackagePathWidgetConstructor()
```

AST · строки 77–80

```
78 Инициализирует — : Super(FLoadedPackagePathWidgetConstructor::StaticStruct())
79 Пустое тело функции.
```

<a id="sym-236123"></a>

## FLoadedPackagePathWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/PackagePathWidget.cpp, строка 82 · function

```
bool FLoadedPackagePathWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 82–101

```
88 Объявляет — UE::Editor::DataStorage::RowHandle TargetRow = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row)->Row;
89 Если (const FTypedElementPackageLoadedPathColumn* Path = DataStorage->GetColumn<FTypedElementPackageLoadedPathColumn>(TargetRow))
91   Объявляет — STextBlock* TextWidget = static_cast<STextBlock*>(Widget.Get());
92   Объявляет — FText Text = FText::FromString(Path->LoadedPath.GetLocalFullPath());
93   Вызывает TextWidget->SetToolTipText(Text)
94   Вызывает TextWidget->SetText(MoveTemp(Text))
95   Возвращает true
97 Иначе
99   Возвращает false
```

<a id="sym-236124"></a>

## UE::SlateColorWidget::Private::SummonColorPicker

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.cpp, строка 18 · function

```
FReply UE::SlateColorWidget::Private::SummonColorPicker(const FGeometry & Geometry,const FPointerEvent & PointerEvent,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle TargetRow)
```

AST · строки 18–42

```
21 Если (PointerEvent.GetEffectingButton() != EKeys::LeftMouseButton)
23   Возвращает FReply::Unhandled()
26 Объявляет — FColorPickerArgs PickerArgs;
27 Записывает в PickerArgs.bUseAlpha значение true
28 Записывает в PickerArgs.OnColorCommitted значение FOnLinearColorValueChanged::CreateLambda([TargetRow, DataStorage](FLinearColor Color) { DataStorage->GetColumn<FSlateColorColumn>(TargetRow)->Color = Color; DataStorage->AddColumn(TargetRow, FTypedElementSyncBackToWorldTag::StaticStruct()); })
34 Объявляет — FSlateColor ColumnColor = DataStorage->GetColumn<FSlateColorColumn>(TargetRow)->Color;
36 Объявляет — FLinearColor InitColor = ColumnColor.IsColorSpecified() ? ColumnColor.GetSpecifiedColor() : FLinearColor::White;
38 Записывает в PickerArgs.InitialColor значение InitColor
39 Записывает в PickerArgs.bOnlyRefreshOnOk значение true
40 Вызывает OpenColorPicker(PickerArgs)
41 Возвращает FReply::Handled()
```

<a id="sym-236125"></a>

## UE::SlateColorWidget::Private::SummonColorPicker::__anonb80c3b120102

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.cpp, строка 29 · function

```
UE::SlateColorWidget::Private::SummonColorPicker::__anonb80c3b120102(FLinearColor Color)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — [TargetRow, DataStorage]
30 Записывает в DataStorage->GetColumn<FSlateColorColumn>(TargetRow)->Color значение Color
31 Вызывает DataStorage->AddColumn(TargetRow, FTypedElementSyncBackToWorldTag::StaticStruct())
```

<a id="sym-236126"></a>

## USlateColorWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.cpp, строка 45 · function

```
void USlateColorWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 45–50

```
48 Объявляет — using namespace UE::Editor::DataStorage::Queries;
49 Вызывает DataStorageUi.RegisterWidgetFactory<FSlateColorWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FSlateColorColumn>())
```

<a id="sym-236127"></a>

## FSlateColorWidgetConstructor::FSlateColorWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.cpp, строка 52 · function

```
FSlateColorWidgetConstructor::FSlateColorWidgetConstructor()
```

AST · строки 52–55

```
53 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
54 Пустое тело функции.
```

<a id="sym-236128"></a>

## FSlateColorWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.cpp, строка 59 · function

```
TSharedPtr<SWidget> FSlateColorWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 59–95

```
63 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
65 Объявляет — FPointerEventHandler OnMouseButtonDown;
67 Объявляет — UE::Editor::DataStorage::FMetaDataEntryView MetaDataEntryView = Arguments.FindForColumn<FSlateColorColumn>(UE::Editor::DataStorage::IsEditableName);
69 Если (MetaDataEntryView.IsSet())
71   Объявляет — const bool* IsEditable = MetaDataEntryView.TryGetExact<bool>();
74   Если (IsEditable && *IsEditable)
76     Записывает в OnMouseButtonDown значение FPointerEventHandler::CreateStatic(&UE::SlateColorWidget::Private::SummonColorPicker, DataStorage, TargetRow)
80 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SColorBlock) .Color(Binder.BindData(&FSlateColorColumn::Color, [](const FSlateColor& Color) { // If the color isn't set to a specified value, we just show it as white by default in the picker return Color.IsColorSpecified() ? Color.GetSpecifiedColor() : FLinearColor::White; })) .Size(FVector2D(64, 16)) .OnMouseButtonDown(OnMouseButtonDown) ]
```

<a id="sym-236129"></a>

## FSlateColorWidgetConstructor::CreateWidget::__anonb80c3b120202

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.cpp, строка 88 · function

```
FSlateColorWidgetConstructor::CreateWidget::__anonb80c3b120202(const FSlateColor& Color)
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — []
90 Возвращает Color.IsColorSpecified() ? Color.GetSpecifiedColor() : FLinearColor::White
```

<a id="sym-236130"></a>

## USlateColorWidgetFactory::~USlateColorWidgetFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.h, строка 16 · prototype

```
USlateColorWidgetFactory::~USlateColorWidgetFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236131"></a>

## USlateColorWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.h, строка 18 · prototype

```
void USlateColorWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236126)

<a id="sym-236132"></a>

## FSlateColorWidgetConstructor::FSlateColorWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.h, строка 29 · prototype

```
FSlateColorWidgetConstructor::FSlateColorWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236127)

<a id="sym-236133"></a>

## FSlateColorWidgetConstructor::~FSlateColorWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.h, строка 30 · prototype

```
FSlateColorWidgetConstructor::~FSlateColorWidgetConstructor()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236134"></a>

## FSlateColorWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/SlateColorWidget.h, строка 32 · prototype

```
TSharedPtr<SWidget> FSlateColorWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236128)

<a id="sym-236135"></a>

## UUrlWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.cpp, строка 13 · function

```
void UUrlWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 13–18

```
16 Объявляет — using namespace UE::Editor::DataStorage::Queries;
17 Вызывает DataStorageUi.RegisterWidgetFactory<FUrlWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FUrlColumn>())
```

<a id="sym-236136"></a>

## FUrlWidgetConstructor::FUrlWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.cpp, строка 20 · function

```
FUrlWidgetConstructor::FUrlWidgetConstructor()
```

AST · строки 20–23

```
21 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
22 Пустое тело функции.
```

<a id="sym-236137"></a>

## FUrlWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.cpp, строка 27 · function

```
TSharedPtr<SWidget> FUrlWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 27–52

```
33 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
35 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SHyperlink) .Text(Binder.BindText(&UE::Editor::DataStorage::FUrlColumn::UrlString)) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink") .OnNavigate_Lambda([DataStorage, TargetRow] () { if (UE::Editor::DataStorage::FUrlColumn* UrlColumn = DataStorage->GetColumn<UE::Editor::DataStorage::FUrlColumn>(TargetRow)) { FPlatformProcess::LaunchURL(*UrlColumn->UrlString, nullptr, nullptr); } }) ]
```

<a id="sym-236138"></a>

## FUrlWidgetConstructor::CreateWidget::__anonbaa39ccd0102

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.cpp, строка 45 · function

```
FUrlWidgetConstructor::CreateWidget::__anonbaa39ccd0102()
```

Лямбда AST · строки 45–50

```
44 Захват лямбды — [DataStorage, TargetRow]
46 Если (UE::Editor::DataStorage::FUrlColumn* UrlColumn = DataStorage->GetColumn<UE::Editor::DataStorage::FUrlColumn>(TargetRow))
48   Вызывает FPlatformProcess::LaunchURL(*UrlColumn->UrlString, nullptr, nullptr)
```

<a id="sym-236139"></a>

## UUrlWidgetFactory::~UUrlWidgetFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.h, строка 22 · prototype

```
UUrlWidgetFactory::~UUrlWidgetFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236140"></a>

## UUrlWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.h, строка 24 · prototype

```
void UUrlWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236135)

<a id="sym-236141"></a>

## FUrlWidgetConstructor::FUrlWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.h, строка 35 · prototype

```
FUrlWidgetConstructor::FUrlWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236136)

<a id="sym-236142"></a>

## FUrlWidgetConstructor::~FUrlWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.h, строка 36 · prototype

```
FUrlWidgetConstructor::~FUrlWidgetConstructor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236143"></a>

## FUrlWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/UrlWidget.h, строка 38 · prototype

```
TSharedPtr<SWidget> FUrlWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236137)

<a id="sym-236144"></a>

## UWorldWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.cpp, строка 15 · function

```
void UWorldWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 15–22

```
18 Объявляет — using namespace UE::Editor::DataStorage::Queries;
20 Вызывает DataStorageUi.RegisterWidgetFactory<FWorldWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FTypedElementWorldColumn>())
```

<a id="sym-236145"></a>

## FWorldWidgetConstructor::FWorldWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.cpp, строка 24 · function

```
FWorldWidgetConstructor::FWorldWidgetConstructor()
```

AST · строки 24–27

```
25 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
26 Пустое тело функции.
```

<a id="sym-236146"></a>

## FWorldWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.cpp, строка 29 · function

```
TSharedPtr<SWidget> FWorldWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 29–47

```
33 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
35 Возвращает SNew(STextBlock) .Text(Binder.BindData(&FTypedElementWorldColumn::World, [](const TWeakObjectPtr<UWorld>& WorldPtr) { if (UWorld* World = WorldPtr.Get()) { FString WorldTypeString = LexToString(World->WorldType); return FText::Format(LOCTEXT("WorldName", "{0} ({1})"), FText::FromName(World->GetFName()), FText::FromString(WorldTypeString)); } return FText::GetEmpty(); }))
```

<a id="sym-236147"></a>

## FWorldWidgetConstructor::CreateWidget::__anon2d0124c20102

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.cpp, строка 37 · function

```
FWorldWidgetConstructor::CreateWidget::__anon2d0124c20102(const TWeakObjectPtr<UWorld>& WorldPtr)
```

Лямбда AST · строки 37–46

```
36 Захват лямбды — []
38 Если (UWorld* World = WorldPtr.Get())
40   Объявляет — FString WorldTypeString = LexToString(World->WorldType);
42   Возвращает FText::Format(LOCTEXT("WorldName", "{0} ({1})"), FText::FromName(World->GetFName()), FText::FromString(WorldTypeString))
45 Возвращает FText::GetEmpty()
```

<a id="sym-236148"></a>

## UWorldWidgetFactory::~UWorldWidgetFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.h, строка 18 · prototype

```
UWorldWidgetFactory::~UWorldWidgetFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236149"></a>

## UWorldWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.h, строка 20 · prototype

```
void UWorldWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236144)

<a id="sym-236150"></a>

## FWorldWidgetConstructor::FWorldWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.h, строка 31 · prototype

```
FWorldWidgetConstructor::FWorldWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236145)

<a id="sym-236151"></a>

## FWorldWidgetConstructor::~FWorldWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.h, строка 32 · prototype

```
FWorldWidgetConstructor::~FWorldWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236152"></a>

## FWorldWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Private/Widgets/WorldWidget.h, строка 34 · prototype

```
TSharedPtr<SWidget> FWorldWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236146)

<a id="sym-236153"></a>

## UExportedTextWidgetFactory::~UExportedTextWidgetFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 26 · prototype

```
UExportedTextWidgetFactory::~UExportedTextWidgetFactory()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236154"></a>

## UExportedTextWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 28 · prototype

```
UE_API void UExportedTextWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236104)

<a id="sym-236155"></a>

## FExportedTextWidgetConstructor::FExportedTextWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 38 · prototype

```
UE_API FExportedTextWidgetConstructor::FExportedTextWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236105)

<a id="sym-236156"></a>

## FExportedTextWidgetConstructor::~FExportedTextWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 39 · prototype

```
FExportedTextWidgetConstructor::~FExportedTextWidgetConstructor()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236157"></a>

## FExportedTextWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 44 · prototype

```
UE_API TConstArrayView<const UScriptStruct * > FExportedTextWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236106)

<a id="sym-236158"></a>

## FExportedTextWidgetConstructor::GetQueryConditions

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 45 · prototype

```
UE_API const UE::Editor::DataStorage::Queries::FConditions * FExportedTextWidgetConstructor::GetQueryConditions(const UE::Editor::DataStorage::ICoreProvider * Storage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236107)

<a id="sym-236159"></a>

## FExportedTextWidgetConstructor::CreateWidgetDisplayNameText

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 47 · prototype

```
UE_API FText FExportedTextWidgetConstructor::CreateWidgetDisplayNameText(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236108)

<a id="sym-236160"></a>

## FExportedTextWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/ExportedTextWidget.h, строка 50 · prototype

```
UE_API TSharedPtr<SWidget> FExportedTextWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236109)

<a id="sym-236161"></a>

## UGeneralWidgetRegistrationFactory::~UGeneralWidgetRegistrationFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/GeneralWidgetRegistrationFactory.h, строка 21 · prototype

```
UGeneralWidgetRegistrationFactory::~UGeneralWidgetRegistrationFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236162"></a>

## UGeneralWidgetRegistrationFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/GeneralWidgetRegistrationFactory.h, строка 23 · prototype

```
UE_API void UGeneralWidgetRegistrationFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236111)

<a id="sym-236163"></a>

## ULabelWidgetFactory::~ULabelWidgetFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 25 · prototype

```
ULabelWidgetFactory::~ULabelWidgetFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236164"></a>

## ULabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 27 · prototype

```
void ULabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236112)

<a id="sym-236165"></a>

## ULabelWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 29 · prototype

```
void ULabelWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236113)

<a id="sym-236166"></a>

## FLabelWidgetConstructor::FLabelWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 38 · prototype

```
FLabelWidgetConstructor::FLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236114)

<a id="sym-236167"></a>

## FLabelWidgetConstructor::~FLabelWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 39 · prototype

```
FLabelWidgetConstructor::~FLabelWidgetConstructor()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236168"></a>

## FLabelWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 41 · prototype

```
TConstArrayView<const UScriptStruct * > FLabelWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236115)

<a id="sym-236169"></a>

## FLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/LabelWidget.h, строка 43 · prototype

```
TSharedPtr<SWidget> FLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236116)

<a id="sym-236170"></a>

## UPackagePathWidgetFactory::~UPackagePathWidgetFactory

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 26 · prototype

```
UPackagePathWidgetFactory::~UPackagePathWidgetFactory()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236171"></a>

## UPackagePathWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 28 · prototype

```
UE_API void UPackagePathWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236117)

<a id="sym-236172"></a>

## FPackagePathWidgetConstructor::FPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 38 · prototype

```
UE_API FPackagePathWidgetConstructor::FPackagePathWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236118)

<a id="sym-236173"></a>

## FPackagePathWidgetConstructor::~FPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 39 · prototype

```
FPackagePathWidgetConstructor::~FPackagePathWidgetConstructor()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236174"></a>

## FPackagePathWidgetConstructor::FPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 42 · prototype

```
UE_API FPackagePathWidgetConstructor::FPackagePathWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-0237.md#sym-236119)

<a id="sym-236175"></a>

## FPackagePathWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 44 · prototype

```
UE_API TSharedPtr<SWidget> FPackagePathWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236120)

<a id="sym-236176"></a>

## FPackagePathWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 45 · prototype

```
UE_API bool FPackagePathWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0237.md#sym-236121)

<a id="sym-236177"></a>

## FLoadedPackagePathWidgetConstructor::FLoadedPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 56 · prototype

```
UE_API FLoadedPackagePathWidgetConstructor::FLoadedPackagePathWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236122)

<a id="sym-236178"></a>

## FLoadedPackagePathWidgetConstructor::~FLoadedPackagePathWidgetConstructor

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 57 · prototype

```
FLoadedPackagePathWidgetConstructor::~FLoadedPackagePathWidgetConstructor()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236179"></a>

## FLoadedPackagePathWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorage/Source/TedsUI/Public/Widgets/PackagePathWidget.h, строка 60 · prototype

```
UE_API bool FLoadedPackagePathWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0237.md#sym-236123)

<a id="sym-236180"></a>

## UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/ActorComponentTree.cpp, строка 29 · function

```
void UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget()
```

AST · строки 29–105

```
31 Объявляет — const FName TabId = ActorComponentTreeTab.Resolve();
32 Объявляет — FTabSpawnerEntry& TabEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner( TabId, FOnSpawnTab::CreateLambda([](const FSpawnTabArgs& Args) { using namespace UE::Editor::DataStorage; using namespace UE::Editor::DataStorage::Queries; const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab); ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); FHierarchyHandle HierarchyHandle = DataStorageInterface->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName); if (DataStorageInterface->IsValidHierarchyHandle(HierarchyHandle)) { // Query node which will enumerate all selected actor rows and provide access to their hierarchy TSharedRef<QueryStack::FQueryNode> QueryNode = MakeShared<QueryStack::FQueryNode>(*DataStorageInterface); QueryNode->SetQuery( Select() .ReadOnly<FTypedElementSelectionColumn>() .Where() .All<FTypedElementActorTag>() .Compile()); auto FilterRowsBySelectionSet = []( IDirectQueryContext& Context, TArrayView<const RowHandle> Rows, QueryStack::FRowQueryCallbackResultsNode::EmitRowFn EmitRows) { const FTypedElementSelectionColumn* SelectionColumnArrayPtr = Context.GetColumn<FTypedElementSelectionColumn>(); TArrayView<const FTypedElementSelectionColumn> SelectionColumns(SelectionColumnArrayPtr, Context.GetRowCount()); for (int32 RowIndex = 0; RowIndex < Rows.Num(); ++RowIndex) { if (SelectionColumns[RowIndex].SelectionSet == NAME_None) { EmitRows(MakeArrayView(&Rows[RowIndex], 1)); } } }; TSharedPtr<QueryStack::IRowNode> TopLevelRowNode = MakeShared<QueryStack::FRowQueryCallbackResultsNode>( *DataStorageInterface, QueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::RefreshOnUpdate, FilterRowsBySelectionSet ); // Use the actor-component hierarchy to enumerate the components of all the selected actors TSharedPtr<QueryStack::IRowNode> AllRowNode = MakeShared<QueryStack::FHierarchyRowNode>( *DataStorageInterface, HierarchyHandle, TopLevelRowNode, QueryStack::FHierarchyRowNode::ESyncFlags::Always); // Create a widget to display the view model, widget internally binds the results of the query and displays appropriately TSharedRef<SActorComponentTreeWidget> TreeWidget = SNew(SActorComponentTreeWidget, HierarchyHandle, AllRowNode); MajorTab->SetContent(TreeWidget); } else { MajorTab->SetContent(SNullWidget::NullWidget); } return MajorTab; }));
100 Вызывает TabEntry .SetGroup(WorkspaceMenu::GetMenuStructure().GetDeveloperToolsDebugCategory()) .SetDisplayName(LOCTEXT("ActorComponentTree_DisplayName", "ActorComponent Tree")) .SetTooltipText(LOCTEXT("ActorComponentTree_OpenTree", "Opens the ActorComponent Tree")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug"))
```

<a id="sym-236181"></a>

## UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget::__anon2ec277650102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/ActorComponentTree.cpp, строка 35 · function

```
UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget::__anon2ec277650102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 35–98

```
34 Захват лямбды — []
36 Объявляет — using namespace UE::Editor::DataStorage;
37 Объявляет — using namespace UE::Editor::DataStorage::Queries;
38 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab);
41 Объявляет — ICoreProvider* DataStorageInterface = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
43 Объявляет — FHierarchyHandle HierarchyHandle = DataStorageInterface->FindHierarchyByName(UTedsEditorHierarchyFactory::EditorObjectHierarchyName);
45 Если (DataStorageInterface->IsValidHierarchyHandle(HierarchyHandle))
48   Объявляет — TSharedRef<QueryStack::FQueryNode> QueryNode = MakeShared<QueryStack::FQueryNode>(*DataStorageInterface);
49   Вызывает QueryNode->SetQuery( Select() .ReadOnly<FTypedElementSelectionColumn>() .Where() .All<FTypedElementActorTag>() .Compile())
56   Объявляет — auto FilterRowsBySelectionSet = []( IDirectQueryContext& Context, TArrayView<const RowHandle> Rows, QueryStack::FRowQueryCallbackResultsNode::EmitRowFn EmitRows) { const FTypedElementSelectionColumn* SelectionColumnArrayPtr = Context.GetColumn<FTypedElementSelectionColumn>(); TArrayView<const FTypedElementSelectionColumn> SelectionColumns(SelectionColumnArrayPtr, Context.GetRowCount()); for (int32 RowIndex = 0; RowIndex < Rows.Num(); ++RowIndex) { if (SelectionColumns[RowIndex].SelectionSet == NAME_None) { EmitRows(MakeArrayView(&Rows[RowIndex], 1)); } } };
74   Объявляет — TSharedPtr<QueryStack::IRowNode> TopLevelRowNode = MakeShared<QueryStack::FRowQueryCallbackResultsNode>( *DataStorageInterface, QueryNode, QueryStack::FRowQueryResultsNode::ESyncActions::RefreshOnUpdate, FilterRowsBySelectionSet );
82   Объявляет — TSharedPtr<QueryStack::IRowNode> AllRowNode = MakeShared<QueryStack::FHierarchyRowNode>( *DataStorageInterface, HierarchyHandle, TopLevelRowNode, QueryStack::FHierarchyRowNode::ESyncFlags::Always);
89   Объявляет — TSharedRef<SActorComponentTreeWidget> TreeWidget = SNew(SActorComponentTreeWidget, HierarchyHandle, AllRowNode);
91   Вызывает MajorTab->SetContent(TreeWidget)
93 Иначе
95   Вызывает MajorTab->SetContent(SNullWidget::NullWidget)
97 Возвращает MajorTab
```

<a id="sym-236182"></a>

## UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget::__anon2ec277650102::__anon2ec277650202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/ActorComponentTree.cpp, строка 60 · function

```
UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget::__anon2ec277650102::__anon2ec277650202( IDirectQueryContext& Context, TArrayView<const RowHandle> Rows, QueryStack::FRowQueryCallbackResultsNode::EmitRowFn EmitRows)
```

Лямбда AST · строки 60–72

```
56 Захват лямбды — []
61 Объявляет — const FTypedElementSelectionColumn* SelectionColumnArrayPtr = Context.GetColumn<FTypedElementSelectionColumn>();
63 Объявляет — TArrayView<const FTypedElementSelectionColumn> SelectionColumns(SelectionColumnArrayPtr, Context.GetRowCount());
65 Цикл — for (int32 RowIndex = 0; RowIndex < Rows.Num(); ++RowIndex)
67   Если (SelectionColumns[RowIndex].SelectionSet == NAME_None)
69     Вызывает EmitRows(MakeArrayView(&Rows[RowIndex], 1))
```

<a id="sym-236183"></a>

## UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/ActorComponentTree.h, строка 7 · prototype

```
void UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget()
```

[Разбор связанной реализации](symbols-0237.md#sym-236180)

<a id="sym-236184"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.cpp, строка 10 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,CallbackFn InCallbackFn)
```

AST · строки 10–17

```
14 Инициализирует — : FRowQueryResultsNode(Storage, InQueryNode) , Callback(MoveTemp(InCallbackFn))
16 Пустое тело функции.
```

<a id="sym-236185"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.cpp, строка 19 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,ESyncActions SyncAction,CallbackFn InCallbackFn)
```

AST · строки 19–27

```
24 Инициализирует — : FRowQueryResultsNode(Storage, InQueryNode, SyncAction) , Callback(MoveTemp(InCallbackFn))
26 Пустое тело функции.
```

<a id="sym-236186"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.cpp, строка 29 · function

```
void UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal(FRowHandleArray & TargetRows)
```

AST · строки 29–46

```
31 Объявляет — using namespace UE::Editor::DataStorage::Queries;
32 Вызывает Storage.RunQuery(QueryNode->GetQuery(), EDirectQueryExecutionFlags::AllowBoundQueries, CreateDirectQueryCallbackBinding( [&TargetRows, this](IDirectQueryContext& Context, const RowHandle* QueryRowResults) { auto EmitRows = [&TargetRows](TArrayView<const RowHandle> InRows) { TargetRows.Append(InRows); }; TArrayView<const RowHandle> QueryRowResultsView = MakeArrayView(QueryRowResults, Context.GetRowCount()); Callback(Context, QueryRowResultsView, EmitRows); }))
```

<a id="sym-236187"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal::__anon431be8900102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.cpp, строка 36 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal::__anon431be8900102(IDirectQueryContext& Context, const RowHandle* QueryRowResults)
```

Лямбда AST · строки 36–45

```
35 Захват лямбды — [&TargetRows, this]
37 Объявляет — auto EmitRows = [&TargetRows](TArrayView<const RowHandle> InRows) { TargetRows.Append(InRows); };
42 Объявляет — TArrayView<const RowHandle> QueryRowResultsView = MakeArrayView(QueryRowResults, Context.GetRowCount());
44 Вызывает Callback(Context, QueryRowResultsView, EmitRows)
```

<a id="sym-236188"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal::__anon431be8900102::__anon431be8900202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.cpp, строка 38 · function

```
UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal::__anon431be8900102::__anon431be8900202(TArrayView<const RowHandle> InRows)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — [&TargetRows]
39 Вызывает TargetRows.Append(InRows)
```

<a id="sym-236189"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.h, строка 25 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,CallbackFn InCallback)
```

[Разбор связанной реализации](symbols-0237.md#sym-236184)

<a id="sym-236190"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.h, строка 29 · prototype

```
UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::FRowQueryCallbackResultsNode(ICoreProvider & Storage,TSharedPtr<IQueryNode> InQueryNode,ESyncActions SyncAction,CallbackFn InCallback)
```

[Разбор связанной реализации](symbols-0237.md#sym-236185)

<a id="sym-236191"></a>

## UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/QueryStackNodes/RowQueryCallbackResultsNode.h, строка 36 · prototype

```
void UE::Editor::DataStorage::QueryStack::FRowQueryCallbackResultsNode::RefreshInternal(FRowHandleArray & TargetRows)
```

[Разбор связанной реализации](symbols-0237.md#sym-236186)

<a id="sym-236192"></a>

## SActorComponentTreeWidget::~SActorComponentTreeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/SActorComponentTreeWidget.cpp, строка 16 · prototype

```
SActorComponentTreeWidget::~SActorComponentTreeWidget()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236193"></a>

## SActorComponentTreeWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/SActorComponentTreeWidget.cpp, строка 18 · function

```
void SActorComponentTreeWidget::Construct(const FArguments & InArgs,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,TSharedPtr<UE::Editor::DataStorage::QueryStack::IRowNode> & InRowProvider)
```

AST · строки 18–43

```
23 Объявляет — using namespace UE::Editor::DataStorage;
24 Объявляет — using namespace UE::Editor::DataStorage::Queries;
26 Если (ICoreProvider* Storage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
28   Объявляет — TSharedPtr<FHierarchyViewerData> HierarchyData = MakeShared<FHierarchyViewerData>(*Storage,InHierarchyHandle);
30   Объявляет — TSharedRef<SHierarchyViewer> HierarchyViewer = SNew(SHierarchyViewer, MoveTemp(HierarchyData)) .AllNodeProvider(InRowProvider) .EmptyRowsMessage(LOCTEXT("EmptyRowsMessage", "The provided query has no results.")) .CellWidgetPurpose(IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None).GeneratePurposeID()) .Columns({FTypedElementLabelColumn::StaticStruct()});
38   Операция — ChildSlot [ HierarchyViewer ]
```

<a id="sym-236194"></a>

## SActorComponentTreeWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/SActorComponentTreeWidget.h, строка 26 · function

```
SActorComponentTreeWidget::SLATE_BEGIN_ARGS(SActorComponentTreeWidget)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-236195"></a>

## SActorComponentTreeWidget::SLATE_END_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/SActorComponentTreeWidget.h, строка 28 · prototype

```
SActorComponentTreeWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-236196"></a>

## SActorComponentTreeWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/ActorComponentDebugHierarchyWidget/SActorComponentTreeWidget.h, строка 33 · prototype

```
void SActorComponentTreeWidget::Construct(const FArguments & InArgs,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,TSharedPtr<UE::Editor::DataStorage::QueryStack::IRowNode> & InRowProvider)
```

[Разбор связанной реализации](symbols-0237.md#sym-236193)

<a id="sym-236197"></a>

## UTedsActorComponentFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 26 · function

```
void UTedsActorComponentFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 26–45

```
28 Объявляет — using namespace UE::Editor::DataStorage;
30 Если (bEnableActorComponentCompatibility)
32   Объявляет — TableHandle ActorComponentTable = DataStorage.RegisterTable<FActorComponentTypeTag, FLevelColumn, FTypedElementLabelColumn, FTypedElementLabelHashColumn>( FName("Editor_ActorComponentTable"), FTableRegistrationOptions { .SourceTable = DataStorage.FindTable(FName(TEXT("Editor_StandardUObjectTable"))) });
40   Если (ICompatibilityProvider* CompatibilityProvider = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
42     Вызывает CompatibilityProvider->RegisterTypeTableAssociation(UActorComponent::StaticClass(), ActorComponentTable)
```

<a id="sym-236198"></a>

## UTedsActorComponentFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 47 · function

```
void UTedsActorComponentFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 47–200

```
49 Объявляет — using namespace UE::Editor::DataStorage;
50 Объявляет — using namespace UE::Editor::DataStorage::Queries;
52 Если (bEnableActorComponentCompatibility)
56   Операция — struct FRegisterActorComponentsWithCompatibility { TWeakObjectPtr<AActor> WkActor; RowHandle ActorRow; TArray<TWeakObjectPtr<UActorComponent>> ComponentsToRegister; void operator()() { AActor* Actor = WkActor.Get(); if (!Actor) { return; } if (ICompatibilityProvider* CompatibilityProvider = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)) { for (TWeakObjectPtr<UActorComponent> Component : ComponentsToRegister) { UActorComponent* NewComponent = Component.Get(); if (NewComponent) { CompatibilityProvider->AddCompatibleObject(NewComponent); } } } }; }
82   Вызывает DataStorage.RegisterQuery( Select( TEXT("Register ActorComponent Ownership"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { if (AActor* Actor = static_cast<AActor*>(ObjectColumn.Object.Get())) { FRegisterActorComponentsWithCompatibility Command; Command.WkActor = Actor; Command.ActorRow = Row; constexpr bool bIncludeFromChildActors = false; Actor->ForEachComponent(bIncludeFromChildActors, [&Context, &Command](UActorComponent* Component) { RowHandle ComponentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(static_cast<const UObject*>(Component))); if (ComponentRow == InvalidRowHandle) { Command.ComponentsToRegister.Add(Component); } }); if (!Command.ComponentsToRegister.IsEmpty()) { Context.PushCommand<FRegisterActorComponentsWithCompatibility>(MoveTemp(Command)); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile())
119   Вызывает DataStorage.RegisterQuery( Select( TEXT("Set ActorComponent Hierarchy"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle ComponentRow, const FTypedElementUObjectColumn& ObjectColumn) { if (UActorComponent* ActorComponent = Cast<UActorComponent>(ObjectColumn.Object.Get())) { const AActor* OwnerActor = ActorComponent->GetOwner(); RowHandle ActorRow; if (OwnerActor) { ActorRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(static_cast<const UObject*>(OwnerActor))); } else { ActorRow = InvalidRowHandle; } const bool bNotAssociatedWithActor = OwnerActor == nullptr && ActorRow == InvalidRowHandle; const bool bActorRowAssigned = Context.IsRowAssigned(ActorRow); RowHandle ParentRowOfComponent = Context.GetParentRow(ComponentRow); if (bNotAssociatedWithActor || (bActorRowAssigned && ParentRowOfComponent != ActorRow)) { Context.SetParentRow(ComponentRow, ActorRow); } } }) .AccessesHierarchy(UTedsEditorHierarchyFactory::EditorObjectHierarchyName) .Where() .All<FActorComponentTypeTag, FTypedElementSyncFromWorldTag>() .Compile())
156   Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync actorcomponent label to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](const FTypedElementUObjectColumn& Actor, FTypedElementLabelColumn& Label, FTypedElementLabelHashColumn& LabelHash) { if (const UActorComponent* ComponentInstance = Cast<UActorComponent>(Actor.Object); ComponentInstance != nullptr) { const FString Name = ComponentInstance->GetName(); uint64 NameHash = CityHash64(reinterpret_cast<const char*>(*Name), Name.Len() * sizeof(**Name)); if (LabelHash.LabelHash != NameHash) { Label.Label = Name; LabelHash.LabelHash = NameHash; } } } ) .Where() .All<FActorComponentTypeTag, FTypedElementSyncFromWorldTag>() .Compile())
180   Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync ActorComponent level to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](const FTypedElementUObjectColumn& Actor, FLevelColumn& LevelColumn) { if (const UActorComponent* ComponentInstance = Cast<UActorComponent>(Actor.Object); ComponentInstance != nullptr) { if (ULevel* Level = ComponentInstance->GetComponentLevel()) { LevelColumn.Level = Level; } } } ) .Where() .All<FActorComponentTypeTag, FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-236199"></a>

## UTedsActorComponentFactory::RegisterQueries::FRegisterActorComponentsWithCompatibility::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 62 · function

```
void UTedsActorComponentFactory::RegisterQueries::FRegisterActorComponentsWithCompatibility::operator ()()
```

AST · строки 62–80

```
64 Объявляет — AActor* Actor = WkActor.Get();
65 Если (!Actor)
67   Завершает вызов без значения
69 Если (ICompatibilityProvider* CompatibilityProvider = GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName))
71   Перебор — for (TWeakObjectPtr<UActorComponent> Component : ComponentsToRegister)
73     Объявляет — UActorComponent* NewComponent = Component.Get();
74     Если (NewComponent)
76       Вызывает CompatibilityProvider->AddCompatibleObject(NewComponent)
```

<a id="sym-236200"></a>

## UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 88 · function

```
UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 88–110

```
87 Захват лямбды — []
89 Если (AActor* Actor = static_cast<AActor*>(ObjectColumn.Object.Get()))
91   Объявляет — FRegisterActorComponentsWithCompatibility Command;
92   Записывает в Command.WkActor значение Actor
93   Записывает в Command.ActorRow значение Row
95   Объявляет — constexpr bool bIncludeFromChildActors = false;
96   Вызывает Actor->ForEachComponent(bIncludeFromChildActors, [&Context, &Command](UActorComponent* Component) { RowHandle ComponentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(static_cast<const UObject*>(Component))); if (ComponentRow == InvalidRowHandle) { Command.ComponentsToRegister.Add(Component); } })
105   Если (!Command.ComponentsToRegister.IsEmpty())
107     Вызывает Context.PushCommand<FRegisterActorComponentsWithCompatibility>(MoveTemp(Command))
```

<a id="sym-236201"></a>

## UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10102::__anon436b5ec10202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 97 · function

```
UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10102::__anon436b5ec10202(UActorComponent* Component)
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [&Context, &Command]
98 Объявляет — RowHandle ComponentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(static_cast<const UObject*>(Component)));
99 Если (ComponentRow == InvalidRowHandle)
101   Вызывает Command.ComponentsToRegister.Add(Component)
```

<a id="sym-236202"></a>

## UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 125 · function

```
UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10302(IQueryContext& Context, RowHandle ComponentRow, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 125–149

```
124 Захват лямбды — []
126 Если (UActorComponent* ActorComponent = Cast<UActorComponent>(ObjectColumn.Object.Get()))
128   Объявляет — const AActor* OwnerActor = ActorComponent->GetOwner();
129   Объявляет — RowHandle ActorRow;
130   Если (OwnerActor)
132     Записывает в ActorRow значение Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(static_cast<const UObject*>(OwnerActor)))
134   Иначе
136     Записывает в ActorRow значение InvalidRowHandle
139   Объявляет — const bool bNotAssociatedWithActor = OwnerActor == nullptr && ActorRow == InvalidRowHandle;
140   Объявляет — const bool bActorRowAssigned = Context.IsRowAssigned(ActorRow);
142   Объявляет — RowHandle ParentRowOfComponent = Context.GetParentRow(ComponentRow);
144   Если (bNotAssociatedWithActor || (bActorRowAssigned && ParentRowOfComponent != ActorRow))
146     Вызывает Context.SetParentRow(ComponentRow, ActorRow)
```

<a id="sym-236203"></a>

## UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 162 · function

```
UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10402(const FTypedElementUObjectColumn& Actor, FTypedElementLabelColumn& Label, FTypedElementLabelHashColumn& LabelHash)
```

Лямбда AST · строки 162–173

```
161 Захват лямбды — []
163 Если (const UActorComponent* ComponentInstance = Cast<UActorComponent>(Actor.Object); ComponentInstance != nullptr)
165   Объявляет — const FString Name = ComponentInstance->GetName();
166   Объявляет — uint64 NameHash = CityHash64(reinterpret_cast<const char*>(*Name), Name.Len() * sizeof(**Name));
167   Если (LabelHash.LabelHash != NameHash)
169     Записывает в Label.Label значение Name
170     Записывает в LabelHash.LabelHash значение NameHash
```

<a id="sym-236204"></a>

## UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.cpp, строка 186 · function

```
UTedsActorComponentFactory::RegisterQueries::__anon436b5ec10502(const FTypedElementUObjectColumn& Actor, FLevelColumn& LevelColumn)
```

Лямбда AST · строки 186–194

```
185 Захват лямбды — []
187 Если (const UActorComponent* ComponentInstance = Cast<UActorComponent>(Actor.Object); ComponentInstance != nullptr)
189   Если (ULevel* Level = ComponentInstance->GetComponentLevel())
191     Записывает в LevelColumn.Level значение Level
```

<a id="sym-236205"></a>

## UTedsActorComponentFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.h, строка 17 · prototype

```
void UTedsActorComponentFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236197)

<a id="sym-236206"></a>

## UTedsActorComponentFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorComponentFactory.h, строка 18 · prototype

```
void UTedsActorComponentFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236198)

<a id="sym-236207"></a>

## UActorGuidDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorGuidQueries.cpp, строка 15 · function

```
void UActorGuidDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 15–35

```
17 Объявляет — using namespace UE::Editor::DataStorage::Queries;
19 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Guid to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FGuidColumn& Guid) { if (const AActor* Actor = Cast<AActor>(Object.Object)) { Guid.Guid = Actor->GetActorGuid(); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236208"></a>

## UActorGuidDataStorageFactory::RegisterQueries::__anon843151fd0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorGuidQueries.cpp, строка 25 · function

```
UActorGuidDataStorageFactory::RegisterQueries::__anon843151fd0102(IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FGuidColumn& Guid)
```

Лямбда AST · строки 25–30

```
24 Захват лямбды — []
26 Если (const AActor* Actor = Cast<AActor>(Object.Object))
28   Записывает в Guid.Guid значение Actor->GetActorGuid()
```

<a id="sym-236209"></a>

## UActorGuidDataStorageFactory::~UActorGuidDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorGuidQueries.h, строка 20 · prototype

```
UActorGuidDataStorageFactory::~UActorGuidDataStorageFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236210"></a>

## UActorGuidDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorGuidQueries.h, строка 22 · prototype

```
void UActorGuidDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236207)

<a id="sym-236211"></a>

## UActorIconOverrideDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorIconOverrideQueries.cpp, строка 13 · function

```
void UActorIconOverrideDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 13–62

```
15 Объявляет — using namespace UE::Editor::DataStorage::Queries;
17 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add icon override column to actor"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ActorColumn) { if (const AActor* Actor = Cast<AActor>(ActorColumn.Object)) { if (FName IconName = Actor->GetCustomIconName(); !IconName.IsNone()) { Context.AddColumn(Row, FTypedElementIconOverrideColumn{ .IconName = IconName }); } } }) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementActorTag>() .None<FTypedElementIconOverrideColumn>() .Compile())
37 Вызывает DataStorage.RegisterQuery( Select( TEXT("Update/remove icon override column to actor"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), []( IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ActorColumn, FTypedElementIconOverrideColumn& IconColumn) { if (const AActor* Actor = Cast<AActor>(ActorColumn.Object)) { if (FName IconName = Actor->GetCustomIconName(); !IconName.IsNone()) { IconColumn.IconName = IconName; } else { Context.RemoveColumns<FTypedElementIconOverrideColumn>(Row); } } }) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementActorTag>() .Compile())
```

<a id="sym-236212"></a>

## UActorIconOverrideDataStorageFactory::RegisterQueries::__anon86ce2f7d0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorIconOverrideQueries.cpp, строка 23 · function

```
UActorIconOverrideDataStorageFactory::RegisterQueries::__anon86ce2f7d0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ActorColumn)
```

Лямбда AST · строки 23–31

```
22 Захват лямбды — []
24 Если (const AActor* Actor = Cast<AActor>(ActorColumn.Object))
26   Если (FName IconName = Actor->GetCustomIconName(); !IconName.IsNone())
28     Вызывает Context.AddColumn(Row, FTypedElementIconOverrideColumn{ .IconName = IconName })
```

<a id="sym-236213"></a>

## UActorIconOverrideDataStorageFactory::RegisterQueries::__anon86ce2f7d0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorIconOverrideQueries.cpp, строка 46 · function

```
UActorIconOverrideDataStorageFactory::RegisterQueries::__anon86ce2f7d0202( IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ActorColumn, FTypedElementIconOverrideColumn& IconColumn)
```

Лямбда AST · строки 46–58

```
42 Захват лямбды — []
47 Если (const AActor* Actor = Cast<AActor>(ActorColumn.Object))
49   Если (FName IconName = Actor->GetCustomIconName(); !IconName.IsNone())
51     Записывает в IconColumn.IconName значение IconName
53   Иначе
55     Вызывает Context.RemoveColumns<FTypedElementIconOverrideColumn>(Row)
```

<a id="sym-236214"></a>

## UActorIconOverrideDataStorageFactory::~UActorIconOverrideDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorIconOverrideQueries.h, строка 16 · prototype

```
UActorIconOverrideDataStorageFactory::~UActorIconOverrideDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236215"></a>

## UActorIconOverrideDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorIconOverrideQueries.h, строка 18 · prototype

```
void UActorIconOverrideDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236211)

<a id="sym-236216"></a>

## UActorLabelDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.cpp, строка 18 · function

```
void UActorLabelDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 18–22

```
20 Вызывает RegisterActorLabelToColumnQuery(DataStorage)
21 Вызывает RegisterLabelColumnToActorQuery(DataStorage)
```

<a id="sym-236217"></a>

## UActorLabelDataStorageFactory::RegisterActorLabelToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.cpp, строка 24 · function

```
void UActorLabelDataStorageFactory::RegisterActorLabelToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 24–50

```
26 Объявляет — using namespace UE::Editor::DataStorage::Queries;
28 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync actor label to column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](const FTypedElementUObjectColumn& Actor, FTypedElementLabelColumn& Label, FTypedElementLabelHashColumn& LabelHash) { if (const AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr) { const FString& ActorLabel = ActorInstance->GetActorLabel(); uint64 ActorLabelHash = CityHash64(reinterpret_cast<const char*>(*ActorLabel), ActorLabel.Len() * sizeof(**ActorLabel)); if (LabelHash.LabelHash != ActorLabelHash) { Label.Label = ActorLabel; LabelHash.LabelHash = ActorLabelHash; } } } ) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-236218"></a>

## UActorLabelDataStorageFactory::RegisterActorLabelToColumnQuery::__anon5bbb6d140102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.cpp, строка 34 · function

```
UActorLabelDataStorageFactory::RegisterActorLabelToColumnQuery::__anon5bbb6d140102(const FTypedElementUObjectColumn& Actor, FTypedElementLabelColumn& Label, FTypedElementLabelHashColumn& LabelHash)
```

Лямбда AST · строки 34–45

```
33 Захват лямбды — []
35 Если (const AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr)
37   Объявляет — const FString& ActorLabel = ActorInstance->GetActorLabel();
38   Объявляет — uint64 ActorLabelHash = CityHash64(reinterpret_cast<const char*>(*ActorLabel), ActorLabel.Len() * sizeof(**ActorLabel));
39   Если (LabelHash.LabelHash != ActorLabelHash)
41     Записывает в Label.Label значение ActorLabel
42     Записывает в LabelHash.LabelHash значение ActorLabelHash
```

<a id="sym-236219"></a>

## UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.cpp, строка 52 · function

```
void UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 52–97

```
54 Объявляет — using namespace UE::Editor::DataStorage::Queries;
56 Операция — struct FRenameActorCommand { void operator()() { TStrongObjectPtr<AActor> PinnedActor = Actor.Pin(); if (PinnedActor) { const FScopedTransaction Transaction(LOCTEXT("RenameActorTransaction", "Rename Actor")); FActorLabelUtilities::RenameExistingActor(PinnedActor.Get(), NewLabel); } } TWeakObjectPtr<AActor> Actor; FString NewLabel; }
72 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync label column to actor"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, FTypedElementUObjectColumn& Actor, const FTypedElementLabelColumn& Label, const FTypedElementLabelHashColumn& LabelHash) { if (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr) { const FString& ActorLabel = ActorInstance->GetActorLabel(false); uint64 ActorLabelHash = CityHash64(reinterpret_cast<const char*>(*ActorLabel), ActorLabel.Len() * sizeof(**ActorLabel)); if (LabelHash.LabelHash != ActorLabelHash) { Context.PushCommand(FRenameActorCommand { .Actor = ActorInstance, .NewLabel = Label.Label }); } } } ) .Where() .All<FTypedElementActorTag, FTypedElementSyncBackToWorldTag>() .Compile())
```

<a id="sym-236220"></a>

## UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery::FRenameActorCommand::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.cpp, строка 58 · function

```
void UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery::FRenameActorCommand::operator ()()
```

AST · строки 58–67

```
60 Объявляет — TStrongObjectPtr<AActor> PinnedActor = Actor.Pin();
61 Если (PinnedActor)
63   Объявляет — const FScopedTransaction Transaction(LOCTEXT("RenameActorTransaction", "Rename Actor"));
64   Вызывает FActorLabelUtilities::RenameExistingActor(PinnedActor.Get(), NewLabel)
```

<a id="sym-236221"></a>

## UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery::__anon5bbb6d140202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.cpp, строка 78 · function

```
UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery::__anon5bbb6d140202(IQueryContext& Context, FTypedElementUObjectColumn& Actor, const FTypedElementLabelColumn& Label, const FTypedElementLabelHashColumn& LabelHash)
```

Лямбда AST · строки 78–92

```
77 Захват лямбды — []
79 Если (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr)
81   Объявляет — const FString& ActorLabel = ActorInstance->GetActorLabel(false);
82   Объявляет — uint64 ActorLabelHash = CityHash64(reinterpret_cast<const char*>(*ActorLabel), ActorLabel.Len() * sizeof(**ActorLabel));
83   Если (LabelHash.LabelHash != ActorLabelHash)
85     Вызывает Context.PushCommand(FRenameActorCommand { .Actor = ActorInstance, .NewLabel = Label.Label })
```

<a id="sym-236222"></a>

## UActorLabelDataStorageFactory::~UActorLabelDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.h, строка 17 · prototype

```
UActorLabelDataStorageFactory::~UActorLabelDataStorageFactory()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236223"></a>

## UActorLabelDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.h, строка 19 · prototype

```
void UActorLabelDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236216)

<a id="sym-236224"></a>

## UActorLabelDataStorageFactory::RegisterActorLabelToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.h, строка 25 · prototype

```
void UActorLabelDataStorageFactory::RegisterActorLabelToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236217)

Комментарий исходника

```
Takes the label set on an actor and copies it to the Data Storage if they differ.
```

<a id="sym-236225"></a>

## UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLabelQueries.h, строка 30 · prototype

```
void UActorLabelDataStorageFactory::RegisterLabelColumnToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236219)

Комментарий исходника

```
Takes the label stored in the Data Storage and copies it to the actor's label if the FTypedElementSyncBackToWorldTag
has been set and the labels differ.
```

<a id="sym-236226"></a>

## UActorLevelDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.cpp, строка 12 · function

```
void UActorLevelDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 12–16

```
14 Вызывает RegisterActorAddLevelColumn(DataStorage)
15 Вызывает RegisterActorLevelToColumnQuery(DataStorage)
```

<a id="sym-236227"></a>

## UActorLevelDataStorageFactory::RegisterActorAddLevelColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.cpp, строка 18 · function

```
void UActorLevelDataStorageFactory::RegisterActorAddLevelColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 18–42

```
20 Объявляет — using namespace UE::Editor::DataStorage::Queries;
22 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Level to New Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (ULevel* ActorLevel = ActorInstance->GetLevel(); ActorLevel != nullptr) { Context.AddColumn(Row, FLevelColumn{ .Level = ActorLevel }); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FLevelColumn>() .Compile() )
```

<a id="sym-236228"></a>

## UActorLevelDataStorageFactory::RegisterActorAddLevelColumn::__anon89dda4ac0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.cpp, строка 28 · function

```
UActorLevelDataStorageFactory::RegisterActorAddLevelColumn::__anon89dda4ac0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 28–36

```
27 Захват лямбды — []
29 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
31   Если (ULevel* ActorLevel = ActorInstance->GetLevel(); ActorLevel != nullptr)
33     Вызывает Context.AddColumn(Row, FLevelColumn{ .Level = ActorLevel })
```

<a id="sym-236229"></a>

## UActorLevelDataStorageFactory::RegisterActorLevelToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.cpp, строка 44 · function

```
void UActorLevelDataStorageFactory::RegisterActorLevelToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 44–69

```
46 Объявляет — using namespace UE::Editor::DataStorage::Queries;
48 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Level to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FLevelColumn& LevelColumn) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (ULevel* ActorLevel = ActorInstance->GetLevel(); ActorLevel != nullptr) { LevelColumn.Level = ActorLevel; return; } } Context.RemoveColumns<FLevelColumn>(Row); }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236230"></a>

## UActorLevelDataStorageFactory::RegisterActorLevelToColumnQuery::__anon89dda4ac0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.cpp, строка 54 · function

```
UActorLevelDataStorageFactory::RegisterActorLevelToColumnQuery::__anon89dda4ac0202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FLevelColumn& LevelColumn)
```

Лямбда AST · строки 54–64

```
53 Захват лямбды — []
55 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
57   Если (ULevel* ActorLevel = ActorInstance->GetLevel(); ActorLevel != nullptr)
59     Записывает в LevelColumn.Level значение ActorLevel
60     Завершает вызов без значения
63 Вызывает Context.RemoveColumns<FLevelColumn>(Row)
```

<a id="sym-236231"></a>

## UActorLevelDataStorageFactory::~UActorLevelDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.h, строка 16 · prototype

```
UActorLevelDataStorageFactory::~UActorLevelDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236232"></a>

## UActorLevelDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.h, строка 18 · prototype

```
void UActorLevelDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236226)

<a id="sym-236233"></a>

## UActorLevelDataStorageFactory::RegisterActorAddLevelColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.h, строка 24 · prototype

```
void UActorLevelDataStorageFactory::RegisterActorAddLevelColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236227)

Комментарий исходника

```
Adds the level column to new actors that do not have one already.
```

<a id="sym-236234"></a>

## UActorLevelDataStorageFactory::RegisterActorLevelToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorLevelQueries.h, строка 28 · prototype

```
void UActorLevelDataStorageFactory::RegisterActorLevelToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236229)

Комментарий исходника

```
Takes the level of the actor and copies it to the Data Storage if they differ.
```

<a id="sym-236235"></a>

## UActorMobilityDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 15 · function

```
void UActorMobilityDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 15–23

```
17 Вызывает RegisterActorAddMobilityColumn(DataStorage)
18 Вызывает RegisterActorMobilityToColumnQuery(DataStorage)
19 Вызывает RegisterMobilityColumnToActorQuery(DataStorage)
21 Вызывает RegisterLockTransformActorToTagQuery(DataStorage)
22 Вызывает RegisterLockTransformTagToActorQuery(DataStorage)
```

<a id="sym-236236"></a>

## UActorMobilityDataStorageFactory::RegisterActorAddMobilityColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 25 · function

```
void UActorMobilityDataStorageFactory::RegisterActorAddMobilityColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 25–54

```
27 Объявляет — using namespace UE::Editor::DataStorage::Queries;
29 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add Actor Mobility to a New Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (const USceneComponent* ActorInstanceRootComponent = ActorInstance->GetRootComponent()) { const EComponentMobility::Type Mobility = ActorInstanceRootComponent->GetMobility(); Context.AddColumn(Row, FTedsActorMobilityColumn{ .Mobility = Mobility }); if (Mobility != EComponentMobility::Movable) { Context.AddColumns<FTedsActorUncachedLightsTag>(Row); } } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FTedsActorMobilityColumn>() .Compile() )
```

<a id="sym-236237"></a>

## UActorMobilityDataStorageFactory::RegisterActorAddMobilityColumn::__anon0fed82dd0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 35 · function

```
UActorMobilityDataStorageFactory::RegisterActorAddMobilityColumn::__anon0fed82dd0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 35–48

```
34 Захват лямбды — []
36 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
38   Если (const USceneComponent* ActorInstanceRootComponent = ActorInstance->GetRootComponent())
40     Объявляет — const EComponentMobility::Type Mobility = ActorInstanceRootComponent->GetMobility();
41     Вызывает Context.AddColumn(Row, FTedsActorMobilityColumn{ .Mobility = Mobility })
42     Если (Mobility != EComponentMobility::Movable)
44       Вызывает Context.AddColumns<FTedsActorUncachedLightsTag>(Row)
```

<a id="sym-236238"></a>

## UActorMobilityDataStorageFactory::RegisterActorMobilityToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 56 · function

```
void UActorMobilityDataStorageFactory::RegisterActorMobilityToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 56–87

```
58 Объявляет — using namespace UE::Editor::DataStorage::Queries;
60 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Actor's Mobility to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FTedsActorMobilityColumn& MobilityColumn) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (const USceneComponent* ActorInstanceRootComponent = ActorInstance->GetRootComponent()) { MobilityColumn.Mobility = ActorInstanceRootComponent->GetMobility(); if (MobilityColumn.Mobility != EComponentMobility::Movable) { Context.AddColumns<FTedsActorUncachedLightsTag>(Row); } else { Context.RemoveColumns<FTedsActorUncachedLightsTag>(Row); } } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236239"></a>

## UActorMobilityDataStorageFactory::RegisterActorMobilityToColumnQuery::__anon0fed82dd0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 66 · function

```
UActorMobilityDataStorageFactory::RegisterActorMobilityToColumnQuery::__anon0fed82dd0202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FTedsActorMobilityColumn& MobilityColumn)
```

Лямбда AST · строки 66–82

```
65 Захват лямбды — []
67 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
69   Если (const USceneComponent* ActorInstanceRootComponent = ActorInstance->GetRootComponent())
71     Записывает в MobilityColumn.Mobility значение ActorInstanceRootComponent->GetMobility()
72     Если (MobilityColumn.Mobility != EComponentMobility::Movable)
74       Вызывает Context.AddColumns<FTedsActorUncachedLightsTag>(Row)
76     Иначе
78       Вызывает Context.RemoveColumns<FTedsActorUncachedLightsTag>(Row)
```

<a id="sym-236240"></a>

## UActorMobilityDataStorageFactory::RegisterMobilityColumnToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 89 · function

```
void UActorMobilityDataStorageFactory::RegisterMobilityColumnToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 89–111

```
91 Объявляет — using namespace UE::Editor::DataStorage::Queries;
93 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Column to Actor's Mobility"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [&](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FTedsActorMobilityColumn& MobilityColumn) { if (AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (USceneComponent* ActorInstanceRootComponent = ActorInstance->GetRootComponent()) { ActorInstanceRootComponent->SetMobility(MobilityColumn.Mobility); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncBackToWorldTag>() .Compile() )
```

<a id="sym-236241"></a>

## UActorMobilityDataStorageFactory::RegisterMobilityColumnToActorQuery::__anon0fed82dd0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 98 · function

```
UActorMobilityDataStorageFactory::RegisterMobilityColumnToActorQuery::__anon0fed82dd0302(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FTedsActorMobilityColumn& MobilityColumn)
```

Лямбда AST · строки 98–106

```
97 Захват лямбды — [&]
99 Если (AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
101   Если (USceneComponent* ActorInstanceRootComponent = ActorInstance->GetRootComponent())
103     Вызывает ActorInstanceRootComponent->SetMobility(MobilityColumn.Mobility)
```

<a id="sym-236242"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 113 · function

```
void UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 113–158

```
115 Объявляет — using namespace UE::Editor::DataStorage::Queries;
119 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add Lock Transform tag if needed"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object)) { if (ActorInstance->IsLockLocation()) { Context.AddColumns<FTypedElementLockTransformTag>(Row); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FTypedElementLockTransformTag>() .Compile() )
139 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove Lock Transform tag if needed"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object)) { if (!ActorInstance->IsLockLocation()) { Context.RemoveColumns<FTypedElementLockTransformTag>(Row); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag, FTypedElementLockTransformTag>() .Compile() )
```

<a id="sym-236243"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery::__anon0fed82dd0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 125 · function

```
UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery::__anon0fed82dd0402(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 125–133

```
124 Захват лямбды — []
126 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object))
128   Если (ActorInstance->IsLockLocation())
130     Вызывает Context.AddColumns<FTypedElementLockTransformTag>(Row)
```

<a id="sym-236244"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery::__anon0fed82dd0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 145 · function

```
UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery::__anon0fed82dd0502(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 145–153

```
144 Захват лямбды — []
146 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object))
148   Если (!ActorInstance->IsLockLocation())
150     Вызывает Context.RemoveColumns<FTypedElementLockTransformTag>(Row)
```

<a id="sym-236245"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 160 · function

```
void UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 160–200

```
162 Объявляет — using namespace UE::Editor::DataStorage::Queries;
166 Вызывает DataStorage.RegisterQuery( Select( TEXT("Unlock actor location if needed"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object) { AActor* ActorInstance = Cast<AActor>(Object.Object); if (ActorInstance && ActorInstance->IsLockLocation()) { ActorInstance->SetLockLocation(false); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncBackToWorldTag>() .None<FTypedElementLockTransformTag>() .Compile() )
184 Вызывает DataStorage.RegisterQuery( Select( TEXT("Lock actor location if needed"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object) { AActor* ActorInstance = Cast<AActor>(Object.Object); if (ActorInstance && !ActorInstance->IsLockLocation()) { ActorInstance->SetLockLocation(true); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncBackToWorldTag, FTypedElementLockTransformTag>() .Compile() )
```

<a id="sym-236246"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery::__anon0fed82dd0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 171 · function

```
UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery::__anon0fed82dd0602(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 171–177

```
170 Захват лямбды — []
172 Объявляет — AActor* ActorInstance = Cast<AActor>(Object.Object);
173 Если (ActorInstance && ActorInstance->IsLockLocation())
175   Вызывает ActorInstance->SetLockLocation(false)
```

<a id="sym-236247"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery::__anon0fed82dd0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.cpp, строка 189 · function

```
UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery::__anon0fed82dd0702(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 189–195

```
188 Захват лямбды — []
190 Объявляет — AActor* ActorInstance = Cast<AActor>(Object.Object);
191 Если (ActorInstance && !ActorInstance->IsLockLocation())
193   Вызывает ActorInstance->SetLockLocation(true)
```

<a id="sym-236248"></a>

## UActorMobilityDataStorageFactory::~UActorMobilityDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 16 · prototype

```
UActorMobilityDataStorageFactory::~UActorMobilityDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236249"></a>

## UActorMobilityDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 18 · prototype

```
void UActorMobilityDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236235)

<a id="sym-236250"></a>

## UActorMobilityDataStorageFactory::RegisterActorAddMobilityColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 24 · prototype

```
void UActorMobilityDataStorageFactory::RegisterActorAddMobilityColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236236)

Комментарий исходника

```
Adds the mobility column to new actors that do not have one already.
```

<a id="sym-236251"></a>

## UActorMobilityDataStorageFactory::RegisterActorMobilityToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 28 · prototype

```
void UActorMobilityDataStorageFactory::RegisterActorMobilityToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236238)

Комментарий исходника

```
Takes the mobility set on an actor and copies it to the Data Storage if they differ.
```

<a id="sym-236252"></a>

## UActorMobilityDataStorageFactory::RegisterMobilityColumnToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 33 · prototype

```
void UActorMobilityDataStorageFactory::RegisterMobilityColumnToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236240)

Комментарий исходника

```
Takes the mobility stored in the Data Storage and copies it to the actor's mobility if the FTypedElementSyncBackToWorldTag
has been set and the visibility differ.
```

<a id="sym-236253"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 39 · prototype

```
void UActorMobilityDataStorageFactory::RegisterLockTransformActorToTagQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236242)

Комментарий исходника

```
Takes each actor's IsLockLocation status, and adds/removes a FTypedElementLockTransformTag
 in the Data Storage if FTypedElementSyncFromWorldTag is set.
```

<a id="sym-236254"></a>

## UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorMobilityQueries.h, строка 46 · prototype

```
void UActorMobilityDataStorageFactory::RegisterLockTransformTagToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236245)

Комментарий исходника

```
Takes the FTypedElementLockTransformTag presence/absence in the Data Storage and calls
 SetLockLocation on the actor if the FTypedElementSyncBackToWorldTag has been set and
 the lock status differs.
```

<a id="sym-236255"></a>

## UActorParentDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 30 · function

```
void UActorParentDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 30–36

```
32 Если (UE::Editor::DataStorage::ActorParentQueries::Private::bAddParentColumnToActors)
34   Вызывает RegisterActorParentQueries(InDataStorage)
```

<a id="sym-236256"></a>

## UActorParentDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 38 · function

```
void UActorParentDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 38–44

```
40 Вызывает GEngine->OnLevelActorDetached().AddUObject(this, &UActorParentDataStorageFactory::OnLevelActorDetached)
43 Записывает в DataStorage значение &InDataStorage
```

<a id="sym-236257"></a>

## UActorParentDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 46 · function

```
void UActorParentDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 46–49

```
48 Вызывает GEngine->OnLevelActorDetached().RemoveAll(this)
```

<a id="sym-236258"></a>

## UActorParentDataStorageFactory::RegisterActorParentQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 51 · function

```
void UActorParentDataStorageFactory::RegisterActorParentQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage) const
```

AST · строки 51–129

```
53 Объявляет — using namespace UE::Editor::DataStorage;
54 Объявляет — using namespace UE::Editor::DataStorage::Queries;
56 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Add parent column to actor"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Actor) { if (const AActor* ActorInstance = Cast<AActor>(Actor.Object)) { FMapKey IdKey; FName MappingDomain; if (ActorFolders::GetEditorParentForActor(ActorInstance, MappingDomain, IdKey)) { RowHandle ParentRow = Context.LookupMappedRow(MappingDomain, IdKey); if (Context.IsRowAvailable(ParentRow)) { Context.SetParentRow(Row, ParentRow); } else { Context.SetUnresolvedParent(Row, IdKey, MappingDomain); } } } }) .AccessesHierarchy(UTedsEditorHierarchyFactory::EditorObjectHierarchyName) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementActorTag>() .None(InDataStorage.GetChildTagType(EditorActorHierarchyHandle)) .Compile())
90 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync actor's parent to column"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle TargetRow, const FTypedElementUObjectColumn& Actor) { if (const AActor* ActorInstance = Cast<AActor>(Actor.Object)) { FMapKey IdKey; FName MappingDomain; if (ActorFolders::GetEditorParentForActor(ActorInstance, MappingDomain, IdKey)) { RowHandle NewParentRow = Context.LookupMappedRow(MappingDomain, IdKey); RowHandle CurrentParentRow = Context.GetParentRow(TargetRow); if (Context.IsRowAvailable(NewParentRow)) { if (CurrentParentRow != NewParentRow) { Context.SetParentRow(TargetRow, NewParentRow); } } else { Context.SetUnresolvedParent(TargetRow, IdKey, MappingDomain); } return; } } // If we have reached here, the actor does not have a parent Context.SetParentRow(TargetRow, InvalidRowHandle); }) .AccessesHierarchy(UTedsEditorHierarchyFactory::EditorObjectHierarchyName) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-236259"></a>

## UActorParentDataStorageFactory::RegisterActorParentQueries::__anon9eadacbe0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 62 · function

```
UActorParentDataStorageFactory::RegisterActorParentQueries::__anon9eadacbe0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Actor)
```

Лямбда AST · строки 62–83

```
61 Захват лямбды — []
63 Если (const AActor* ActorInstance = Cast<AActor>(Actor.Object))
65   Объявляет — FMapKey IdKey;
66   Объявляет — FName MappingDomain;
68   Если (ActorFolders::GetEditorParentForActor(ActorInstance, MappingDomain, IdKey))
70     Объявляет — RowHandle ParentRow = Context.LookupMappedRow(MappingDomain, IdKey);
72     Если (Context.IsRowAvailable(ParentRow))
74       Вызывает Context.SetParentRow(Row, ParentRow)
76     Иначе
78       Вызывает Context.SetUnresolvedParent(Row, IdKey, MappingDomain)
```

<a id="sym-236260"></a>

## UActorParentDataStorageFactory::RegisterActorParentQueries::__anon9eadacbe0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 96 · function

```
UActorParentDataStorageFactory::RegisterActorParentQueries::__anon9eadacbe0202(IQueryContext& Context, RowHandle TargetRow, const FTypedElementUObjectColumn& Actor)
```

Лямбда AST · строки 96–124

```
95 Захват лямбды — []
97 Если (const AActor* ActorInstance = Cast<AActor>(Actor.Object))
99   Объявляет — FMapKey IdKey;
100   Объявляет — FName MappingDomain;
102   Если (ActorFolders::GetEditorParentForActor(ActorInstance, MappingDomain, IdKey))
104     Объявляет — RowHandle NewParentRow = Context.LookupMappedRow(MappingDomain, IdKey);
105     Объявляет — RowHandle CurrentParentRow = Context.GetParentRow(TargetRow);
107     Если (Context.IsRowAvailable(NewParentRow))
109       Если (CurrentParentRow != NewParentRow)
111         Вызывает Context.SetParentRow(TargetRow, NewParentRow)
114     Иначе
116       Вызывает Context.SetUnresolvedParent(TargetRow, IdKey, MappingDomain)
118     Завершает вызов без значения
123 Вызывает Context.SetParentRow(TargetRow, InvalidRowHandle)
```

<a id="sym-236261"></a>

## UActorParentDataStorageFactory::OnLevelActorDetached

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.cpp, строка 131 · function

```
void UActorParentDataStorageFactory::OnLevelActorDetached(AActor * Actor,const AActor * OldParent) const
```

AST · строки 131–139

```
135 Объявляет — using namespace UE::Editor::DataStorage;
137 Объявляет — RowHandle Row = DataStorage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKey(Actor));
138 Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
```

<a id="sym-236262"></a>

## UActorParentDataStorageFactory::~UActorParentDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.h, строка 18 · prototype

```
UActorParentDataStorageFactory::~UActorParentDataStorageFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236263"></a>

## UActorParentDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.h, строка 20 · prototype

```
void UActorParentDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236255)

<a id="sym-236264"></a>

## UActorParentDataStorageFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.h, строка 21 · prototype

```
void UActorParentDataStorageFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236256)

<a id="sym-236265"></a>

## UActorParentDataStorageFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.h, строка 22 · prototype

```
void UActorParentDataStorageFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236257)

<a id="sym-236266"></a>

## UActorParentDataStorageFactory::RegisterActorParentQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.h, строка 28 · prototype

```
void UActorParentDataStorageFactory::RegisterActorParentQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236258)

Комментарий исходника

```
Sets the hierarchy for an actor in the editor
```

<a id="sym-236267"></a>

## UActorParentDataStorageFactory::OnLevelActorDetached

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorParentQueries.h, строка 33 · prototype

```
void UActorParentDataStorageFactory::OnLevelActorDetached(AActor * Actor,const AActor * OldParent) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236261)

Комментарий исходника

```
Function called when an actor is detached from its parent in the world
```

<a id="sym-236268"></a>

## UActorRootObjectDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.cpp, строка 11 · function

```
void UActorRootObjectDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 11–15

```
13 Вызывает RegisterActorAddRootObjectColumn(DataStorage)
14 Вызывает RegisterActorRootObjectToColumnQuery(DataStorage)
```

<a id="sym-236269"></a>

## UActorRootObjectDataStorageFactory::RegisterActorAddRootObjectColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.cpp, строка 17 · function

```
void UActorRootObjectDataStorageFactory::RegisterActorAddRootObjectColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 17–38

```
19 Объявляет — using namespace UE::Editor::DataStorage::Queries;
21 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Root Object to New Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* Actor = Cast<AActor>(Object.Object); Actor != nullptr) { Context.AddColumn(Row, FRootObjectColumn{ .RootObject = Actor->GetFolderRootObject() }); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FRootObjectColumn>() .Compile() )
```

<a id="sym-236270"></a>

## UActorRootObjectDataStorageFactory::RegisterActorAddRootObjectColumn::__anon44393b0f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.cpp, строка 27 · function

```
UActorRootObjectDataStorageFactory::RegisterActorAddRootObjectColumn::__anon44393b0f0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 27–32

```
26 Захват лямбды — []
28 Если (const AActor* Actor = Cast<AActor>(Object.Object); Actor != nullptr)
30   Вызывает Context.AddColumn(Row, FRootObjectColumn{ .RootObject = Actor->GetFolderRootObject() })
```

<a id="sym-236271"></a>

## UActorRootObjectDataStorageFactory::RegisterActorRootObjectToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.cpp, строка 40 · function

```
void UActorRootObjectDataStorageFactory::RegisterActorRootObjectToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 40–60

```
42 Объявляет — using namespace UE::Editor::DataStorage::Queries;
44 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Root Object to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FRootObjectColumn& RootObjectColumn) { if (const AActor* Actor = Cast<AActor>(Object.Object); Actor != nullptr) { RootObjectColumn.RootObject = Actor->GetFolderRootObject(); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236272"></a>

## UActorRootObjectDataStorageFactory::RegisterActorRootObjectToColumnQuery::__anon44393b0f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.cpp, строка 50 · function

```
UActorRootObjectDataStorageFactory::RegisterActorRootObjectToColumnQuery::__anon44393b0f0202(IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FRootObjectColumn& RootObjectColumn)
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
51 Если (const AActor* Actor = Cast<AActor>(Object.Object); Actor != nullptr)
53   Записывает в RootObjectColumn.RootObject значение Actor->GetFolderRootObject()
```

<a id="sym-236273"></a>

## UActorRootObjectDataStorageFactory::~UActorRootObjectDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.h, строка 16 · prototype

```
UActorRootObjectDataStorageFactory::~UActorRootObjectDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236274"></a>

## UActorRootObjectDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.h, строка 18 · prototype

```
void UActorRootObjectDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236268)

<a id="sym-236275"></a>

## UActorRootObjectDataStorageFactory::RegisterActorAddRootObjectColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.h, строка 24 · prototype

```
void UActorRootObjectDataStorageFactory::RegisterActorAddRootObjectColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236269)

Комментарий исходника

```
Adds the root object column to new actors that do not have one already.
```

<a id="sym-236276"></a>

## UActorRootObjectDataStorageFactory::RegisterActorRootObjectToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorRootObjectQueries.h, строка 28 · prototype

```
void UActorRootObjectDataStorageFactory::RegisterActorRootObjectToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236271)

Комментарий исходника

```
Takes the folder root object of the actor and copies it to the Data Storage.
```

<a id="sym-236277"></a>

## UActorSocketDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.cpp, строка 13 · function

```
void UActorSocketDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 13–17

```
15 Вызывает RegisterActorAddSocketColumn(DataStorage)
16 Вызывает RegisterActorSocketToColumnQuery(DataStorage)
```

<a id="sym-236278"></a>

## UActorSocketDataStorageFactory::RegisterActorAddSocketColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.cpp, строка 19 · function

```
void UActorSocketDataStorageFactory::RegisterActorAddSocketColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 19–44

```
21 Объявляет — using namespace UE::Editor::DataStorage::Queries;
23 Вызывает DataStorage.RegisterQuery( Select( TEXT("Add the attached Socket of an Actor to a New Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (const FName SocketName = ActorInstance->GetAttachParentSocketName(); !SocketName.IsNone()) { Context.AddColumn(Row, FTedsActorSocketColumn { .AttachedSocket = SocketName }); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FTedsActorSocketColumn>() .Compile() )
```

<a id="sym-236279"></a>

## UActorSocketDataStorageFactory::RegisterActorAddSocketColumn::__anon0a1dfafd0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.cpp, строка 29 · function

```
UActorSocketDataStorageFactory::RegisterActorAddSocketColumn::__anon0a1dfafd0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 29–38

```
28 Захват лямбды — []
30 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
32   Если (const FName SocketName = ActorInstance->GetAttachParentSocketName(); !SocketName.IsNone())
34     Вызывает Context.AddColumn(Row, FTedsActorSocketColumn { .AttachedSocket = SocketName })
```

<a id="sym-236280"></a>

## UActorSocketDataStorageFactory::RegisterActorSocketToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.cpp, строка 46 · function

```
void UActorSocketDataStorageFactory::RegisterActorSocketToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 46–73

```
48 Объявляет — using namespace UE::Editor::DataStorage::Queries;
50 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Actor's Attached Socket to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FTedsActorSocketColumn& SocketColumn) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { if (const FName SocketName = ActorInstance->GetAttachParentSocketName(); !SocketName.IsNone()) { SocketColumn.AttachedSocket = SocketName; } else { Context.RemoveColumns<FTedsActorSocketColumn>(Row); } } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236281"></a>

## UActorSocketDataStorageFactory::RegisterActorSocketToColumnQuery::__anon0a1dfafd0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.cpp, строка 56 · function

```
UActorSocketDataStorageFactory::RegisterActorSocketToColumnQuery::__anon0a1dfafd0202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FTedsActorSocketColumn& SocketColumn)
```

Лямбда AST · строки 56–68

```
55 Захват лямбды — []
57 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
59   Если (const FName SocketName = ActorInstance->GetAttachParentSocketName(); !SocketName.IsNone())
61     Записывает в SocketColumn.AttachedSocket значение SocketName
63   Иначе
65     Вызывает Context.RemoveColumns<FTedsActorSocketColumn>(Row)
```

<a id="sym-236282"></a>

## UActorSocketDataStorageFactory::~UActorSocketDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.h, строка 15 · prototype

```
UActorSocketDataStorageFactory::~UActorSocketDataStorageFactory()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236283"></a>

## UActorSocketDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.h, строка 17 · prototype

```
void UActorSocketDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236277)

<a id="sym-236284"></a>

## UActorSocketDataStorageFactory::RegisterActorAddSocketColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.h, строка 23 · prototype

```
void UActorSocketDataStorageFactory::RegisterActorAddSocketColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236278)

Комментарий исходника

```
Adds the socket column to new actors that do not have one already.
```

<a id="sym-236285"></a>

## UActorSocketDataStorageFactory::RegisterActorSocketToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorSocketQueries.h, строка 27 · prototype

```
void UActorSocketDataStorageFactory::RegisterActorSocketToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236280)

Комментарий исходника

```
Takes the socket name set on an actor and copies it to the Data Storage.
```

<a id="sym-236286"></a>

## UActorUIDisplayDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.cpp, строка 15 · function

```
void UActorUIDisplayDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

Передаёт управление RegisterSyncActorHideRowFromUITagQuery с аргументами DataStorage. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает RegisterSyncActorHideRowFromUITagQuery(DataStorage)
```

<a id="sym-236287"></a>

## UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.cpp, строка 20 · function

```
void UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 20–67

```
22 Объявляет — using namespace UE::Editor::DataStorage::Queries;
24 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Actor's Hide From UI State"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (FActorEditorUtils::IsActorDisplayable(Cast<AActor>(Object.Object))) { Context.RemoveColumns<FHideRowFromUITag>(Row); } else { Context.AddColumns<FHideRowFromUITag>(Row); } }) .Where() .All<FTypedElementSyncFromWorldTag, FTypedElementActorTag>() .Compile() )
44 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync Actor Component's Hide From UI State"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const UActorComponent* ActorComponentInstance = Cast<UActorComponent>(Object.Object); ActorComponentInstance != nullptr) { if (FActorEditorUtils::IsActorDisplayable(Cast<AActor>(ActorComponentInstance->GetOuter()))) { Context.RemoveColumns<FHideRowFromUITag>(Row); } else { Context.AddColumns<FHideRowFromUITag>(Row); } } }) .Where() .All<FTypedElementSyncFromWorldTag, FActorComponentTypeTag>() .Compile() )
```

<a id="sym-236288"></a>

## UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery::__anon6afa75480102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.cpp, строка 30 · function

```
UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery::__anon6afa75480102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 30–39

```
29 Захват лямбды — []
31 Если (FActorEditorUtils::IsActorDisplayable(Cast<AActor>(Object.Object)))
33   Вызывает Context.RemoveColumns<FHideRowFromUITag>(Row)
35 Иначе
37   Вызывает Context.AddColumns<FHideRowFromUITag>(Row)
```

<a id="sym-236289"></a>

## UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery::__anon6afa75480202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.cpp, строка 50 · function

```
UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery::__anon6afa75480202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 50–62

```
49 Захват лямбды — []
51 Если (const UActorComponent* ActorComponentInstance = Cast<UActorComponent>(Object.Object); ActorComponentInstance != nullptr)
53   Если (FActorEditorUtils::IsActorDisplayable(Cast<AActor>(ActorComponentInstance->GetOuter())))
55     Вызывает Context.RemoveColumns<FHideRowFromUITag>(Row)
57   Иначе
59     Вызывает Context.AddColumns<FHideRowFromUITag>(Row)
```

<a id="sym-236290"></a>

## UActorUIDisplayDataStorageFactory::~UActorUIDisplayDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.h, строка 16 · prototype

```
UActorUIDisplayDataStorageFactory::~UActorUIDisplayDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236291"></a>

## UActorUIDisplayDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.h, строка 18 · prototype

```
void UActorUIDisplayDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236286)

<a id="sym-236292"></a>

## UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorUIDisplayQueries.h, строка 23 · prototype

```
void UActorUIDisplayDataStorageFactory::RegisterSyncActorHideRowFromUITagQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236287)

Комментарий исходника

```
Registers queries to check if the updated Actor row or the Component row of an Actor should be given the HideRowFromUITag
```

<a id="sym-236293"></a>

## UE::Editor::DataStorage::Private::__anonec4fee690102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 26 · function

```
UE::Editor::DataStorage::Private::__anonec4fee690102(const TArray<FString>& Args, FOutputDevice& Output)
```

Лямбда AST · строки 26–79

```
25 Захват лямбды — []
27 Объявляет — using namespace UE::Editor::DataStorage::Queries;
29 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.AddOverlayColorToSelectionCommand)
31 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
33   Объявляет — static QueryHandle OverlayQuery = InvalidQueryHandle;
34   Если (OverlayQuery == InvalidQueryHandle)
36     Записывает в OverlayQuery значение DataStorage->RegisterQuery( Select() .Where() .All<FTypedElementSelectionColumn>() .Compile())
43   Если (OverlayQuery == InvalidQueryHandle)
45     Завершает вызов без значения
48   Если (Args.IsEmpty())
50     Вызывает Output.Log(TEXT("Provide a color index (0-7) to use as outline"))
51     Завершает вызов без значения
55   Объявляет — int32 ColorIndex;
56   Вызывает LexFromString(ColorIndex, *Args[0])
58   Если (!(ColorIndex >= 0 && ColorIndex <= 7))
60     Вызывает Output.Log(TEXT("Color index must be in range [0,7]"))
61     Завершает вызов без значения
64   Объявляет — TArray<RowHandle> RowHandles;
66   Вызывает DataStorage->RunQuery(OverlayQuery, CreateDirectQueryCallbackBinding( [ColorIndex, &RowHandles](IDirectQueryContext& Context, const RowHandle*) { RowHandles.Append(Context.GetRowHandles()); }))
72   Перебор — for (RowHandle Row : RowHandles)
74     Вызывает DataStorage->AddColumn(Row, FTypedElementViewportOutlineColorColumn{ .SelectionOutlineColorIndex = static_cast<uint8>(ColorIndex) })
76     Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(Row)
```

<a id="sym-236294"></a>

## UE::Editor::DataStorage::Private::__anonec4fee690102::__anonec4fee690202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 68 · function

```
UE::Editor::DataStorage::Private::__anonec4fee690102::__anonec4fee690202(IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — [ColorIndex, &RowHandles]
69 Вызывает RowHandles.Append(Context.GetRowHandles())
```

<a id="sym-236295"></a>

## UE::Editor::DataStorage::Private::__anonec4fee690302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 85 · function

```
UE::Editor::DataStorage::Private::__anonec4fee690302(const TArray<FString>& Args, FOutputDevice& Output)
```

Лямбда AST · строки 85–131

```
84 Захват лямбды — []
86 Объявляет — using namespace UE::Editor::DataStorage::Queries;
88 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.AddOverlayColorToSelectionCommand)
90 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
92   Объявляет — static QueryHandle OverlayQuery = InvalidQueryHandle;
93   Если (OverlayQuery == InvalidQueryHandle)
95     Записывает в OverlayQuery значение DataStorage->RegisterQuery( Select() .Where() .All<FTypedElementSelectionColumn>() .Compile())
102   Если (OverlayQuery == InvalidQueryHandle)
104     Завершает вызов без значения
107   Если (Args.IsEmpty())
109     Вызывает Output.Log(TEXT("Provide a color in hexadecimal format (#RRGGBBAA) to overlay."))
110     Завершает вызов без значения
114   Объявляет — FColor Color = FColor::FromHex(Args[0]);
115   Записывает в Color.A значение FMath::Clamp<uint8>(Color.A, 0, 128)
117   Объявляет — TArray<RowHandle> RowHandles;
119   Вызывает DataStorage->RunQuery(OverlayQuery, CreateDirectQueryCallbackBinding( [Color, &RowHandles](IDirectQueryContext& Context, const RowHandle*) { RowHandles.Append(Context.GetRowHandles()); }))
125   Перебор — for (RowHandle Row : RowHandles)
127     Вызывает DataStorage->AddColumn(Row, FTypedElementViewportOverlayColorColumn{ .OverlayColor = Color })
128     Вызывает DataStorage->AddColumns<FTypedElementViewportOverlayColorDirtyFlag>(Row)
```

<a id="sym-236296"></a>

## UE::Editor::DataStorage::Private::__anonec4fee690302::__anonec4fee690402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 121 · function

```
UE::Editor::DataStorage::Private::__anonec4fee690302::__anonec4fee690402(IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [Color, &RowHandles]
122 Вызывает RowHandles.Append(Context.GetRowHandles())
```

<a id="sym-236297"></a>

## UE::Editor::DataStorage::Private::__anonec4fee690502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 137 · function

```
UE::Editor::DataStorage::Private::__anonec4fee690502(const TArray<FString>& Args, FOutputDevice& Output)
```

Лямбда AST · строки 137–172

```
136 Захват лямбды — []
138 Объявляет — using namespace UE::Editor::DataStorage::Queries;
140 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.AddOverlayColorToSelectionCommand)
142 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
144   Объявляет — static QueryHandle OverlayQuery = InvalidQueryHandle;
145   Если (OverlayQuery == InvalidQueryHandle)
147     Записывает в OverlayQuery значение DataStorage->RegisterQuery( Select() .Where() .All<FTypedElementSelectionColumn>() .Compile())
154   Если (OverlayQuery == InvalidQueryHandle)
156     Завершает вызов без значения
159   Объявляет — TArray<RowHandle> RowHandles;
161   Вызывает DataStorage->RunQuery(OverlayQuery, CreateDirectQueryCallbackBinding( [&RowHandles](IDirectQueryContext& Context, const RowHandle*) { RowHandles.Append(Context.GetRowHandles()); }))
167   Перебор — for (RowHandle Row : RowHandles)
169     Вызывает DataStorage->RemoveColumn<FTypedElementViewportOverlayColorColumn>(Row)
```

<a id="sym-236298"></a>

## UE::Editor::DataStorage::Private::__anonec4fee690502::__anonec4fee690602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 163 · function

```
UE::Editor::DataStorage::Private::__anonec4fee690502::__anonec4fee690602(IDirectQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [&RowHandles]
164 Вызывает RowHandles.Append(Context.GetRowHandles())
```

<a id="sym-236299"></a>

## UActorViewportDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 175 · function

```
void UActorViewportDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 175–179

```
177 Вызывает RegisterOutlineColorColumnToActor(DataStorage)
178 Вызывает RegisterOverlayColorColumnToActor(DataStorage)
```

<a id="sym-236300"></a>

## UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 181 · function

```
void UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 181–204

```
183 Объявляет — using namespace UE::Editor::DataStorage::Queries;
185 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync viewport outline color column to actor"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [](FTypedElementUObjectColumn& Actor, const FTypedElementViewportOutlineColorColumn& ViewportColor) { if (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr) { bool bIncludeFromChildActors = false; ActorInstance->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [&ViewportColor](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->SetSelectionOutlineColorIndex(ViewportColor.SelectionOutlineColorIndex); }); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncBackToWorldTag>() .Compile())
```

<a id="sym-236301"></a>

## UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor::__anonec4fee690702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 191 · function

```
UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor::__anonec4fee690702(FTypedElementUObjectColumn& Actor, const FTypedElementViewportOutlineColorColumn& ViewportColor)
```

Лямбда AST · строки 191–200

```
190 Захват лямбды — []
192 Если (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr)
194   Объявляет — bool bIncludeFromChildActors = false;
195   Вызывает ActorInstance->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [&ViewportColor](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->SetSelectionOutlineColorIndex(ViewportColor.SelectionOutlineColorIndex); })
```

<a id="sym-236302"></a>

## UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor::__anonec4fee690702::__anonec4fee690802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 196 · function

```
UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor::__anonec4fee690702::__anonec4fee690802(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&ViewportColor]
197 Вызывает PrimitiveComponent->SetSelectionOutlineColorIndex(ViewportColor.SelectionOutlineColorIndex)
```

<a id="sym-236303"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 206 · function

```
void UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 206–280

```
208 Объявляет — using namespace UE::Editor::DataStorage::Queries;
210 Объявляет — auto RefreshActorOverlayColor = [](FTypedElementUObjectColumn& Actor, const FTypedElementViewportOverlayColorColumn& ViewportColor) { if (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr) { bool bIncludeFromChildActors = true; ActorInstance->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [&ViewportColor](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->SetOverlayColor(ViewportColor.OverlayColor); PrimitiveComponent->MarkRenderStateDirty(); }); GEditor->RedrawLevelEditingViewports(); } };
224 Вызывает DataStorage.RegisterQuery( Select( TEXT("Sync viewport overlay color column to actor"), FObserver::OnAdd<FTypedElementViewportOverlayColorColumn>() .SetExecutionMode(EExecutionMode::GameThread), RefreshActorOverlayColor ) .Where() .All<FTypedElementActorTag>() .Compile())
235 Вызывает DataStorage.RegisterQuery( Select( TEXT("Refresh viewport overlay color column to actor"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)) .SetExecutionMode(EExecutionMode::GameThread), RefreshActorOverlayColor ) .Where() .All<FTypedElementActorTag, FTypedElementViewportOverlayColorDirtyFlag>() .Compile())
246 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove viewport overlay dirty flag to actor"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& ActorQueryContext, RowHandle ObjectRow) { ActorQueryContext.RemoveColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow); } ) .Where() .All<FTypedElementActorTag, FTypedElementViewportOverlayColorDirtyFlag>() .Compile())
260 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove viewport overlay color column from actor"), FObserver::OnRemove<FTypedElementViewportOverlayColorColumn>(), [](FTypedElementUObjectColumn& Actor) { if (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr) { bool bIncludeFromChildActors = true; ActorInstance->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->RemoveOverlayColor(); PrimitiveComponent->MarkRenderStateDirty(); }); GEditor->RedrawLevelEditingViewports(); } }) .Where() .All<FTypedElementActorTag>() .Compile())
```

<a id="sym-236304"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 211 · function

```
UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690902(FTypedElementUObjectColumn& Actor, const FTypedElementViewportOverlayColorColumn& ViewportColor)
```

Лямбда AST · строки 211–222

```
210 Захват лямбды — []
212 Если (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr)
214   Объявляет — bool bIncludeFromChildActors = true;
215   Вызывает ActorInstance->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [&ViewportColor](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->SetOverlayColor(ViewportColor.OverlayColor); PrimitiveComponent->MarkRenderStateDirty(); })
220   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-236305"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690902::__anonec4fee690a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 216 · function

```
UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690902::__anonec4fee690a02(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [&ViewportColor]
217 Вызывает PrimitiveComponent->SetOverlayColor(ViewportColor.OverlayColor)
218 Вызывает PrimitiveComponent->MarkRenderStateDirty()
```

<a id="sym-236306"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 252 · function

```
UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690b02(IQueryContext& ActorQueryContext, RowHandle ObjectRow)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — []
253 Вызывает ActorQueryContext.RemoveColumns<FTypedElementViewportOverlayColorDirtyFlag>(ObjectRow)
```

<a id="sym-236307"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 265 · function

```
UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690c02(FTypedElementUObjectColumn& Actor)
```

Лямбда AST · строки 265–276

```
264 Захват лямбды — []
266 Если (AActor* ActorInstance = Cast<AActor>(Actor.Object); ActorInstance != nullptr)
268   Объявляет — bool bIncludeFromChildActors = true;
269   Вызывает ActorInstance->ForEachComponent<UPrimitiveComponent>(bIncludeFromChildActors, [](UPrimitiveComponent* PrimitiveComponent) { PrimitiveComponent->RemoveOverlayColor(); PrimitiveComponent->MarkRenderStateDirty(); })
274   Вызывает GEditor->RedrawLevelEditingViewports()
```

<a id="sym-236308"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690c02::__anonec4fee690d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.cpp, строка 270 · function

```
UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor::__anonec4fee690c02::__anonec4fee690d02(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 270–273

```
269 Захват лямбды — []
271 Вызывает PrimitiveComponent->RemoveOverlayColor()
272 Вызывает PrimitiveComponent->MarkRenderStateDirty()
```

<a id="sym-236309"></a>

## UActorViewportDataStorageFactory::~UActorViewportDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.h, строка 16 · prototype

```
UActorViewportDataStorageFactory::~UActorViewportDataStorageFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236310"></a>

## UActorViewportDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.h, строка 18 · prototype

```
void UActorViewportDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236299)

<a id="sym-236311"></a>

## UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.h, строка 21 · prototype

```
void UActorViewportDataStorageFactory::RegisterOutlineColorColumnToActor(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236300)

<a id="sym-236312"></a>

## UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorViewportProcessors.h, строка 22 · prototype

```
void UActorViewportDataStorageFactory::RegisterOverlayColorColumnToActor(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236303)

<a id="sym-236313"></a>

## UActorVisibilityDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 13 · function

```
void UActorVisibilityDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 13–18

```
15 Вызывает RegisterActorAddVisibilityColumn(DataStorage)
16 Вызывает RegisterActorVisibilityToColumnQuery(DataStorage)
17 Вызывает RegisterVisibilityColumnToActorQuery(DataStorage)
```

<a id="sym-236314"></a>

## UActorVisibilityDataStorageFactory::RegisterActorAddVisibilityColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 20 · function

```
void UActorVisibilityDataStorageFactory::RegisterActorAddVisibilityColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 20–40

```
22 Объявляет — using namespace UE::Editor::DataStorage::Queries;
24 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Visibility Object to New Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { Context.AddColumn(Row, FVisibleInEditorColumn{ .bIsVisibleInEditor = !ActorInstance->IsTemporarilyHiddenInEditor() }); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .None<FVisibleInEditorColumn>() .Compile() )
```

<a id="sym-236315"></a>

## UActorVisibilityDataStorageFactory::RegisterActorAddVisibilityColumn::__anonf138361c0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 29 · function

```
UActorVisibilityDataStorageFactory::RegisterActorAddVisibilityColumn::__anonf138361c0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 29–34

```
28 Захват лямбды — []
30 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
32   Вызывает Context.AddColumn(Row, FVisibleInEditorColumn{ .bIsVisibleInEditor = !ActorInstance->IsTemporarilyHiddenInEditor() })
```

<a id="sym-236316"></a>

## UActorVisibilityDataStorageFactory::RegisterActorVisibilityToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 42 · function

```
void UActorVisibilityDataStorageFactory::RegisterActorVisibilityToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 42–61

```
44 Объявляет — using namespace UE::Editor::DataStorage::Queries;
46 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Visibility Object to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FVisibleInEditorColumn& VisibilityColumn) { if (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { VisibilityColumn.bIsVisibleInEditor = !ActorInstance->IsTemporarilyHiddenInEditor(); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236317"></a>

## UActorVisibilityDataStorageFactory::RegisterActorVisibilityToColumnQuery::__anonf138361c0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 51 · function

```
UActorVisibilityDataStorageFactory::RegisterActorVisibilityToColumnQuery::__anonf138361c0202(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — []
52 Если (const AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
54   Записывает в VisibilityColumn.bIsVisibleInEditor значение !ActorInstance->IsTemporarilyHiddenInEditor()
```

<a id="sym-236318"></a>

## UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 63 · function

```
void UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 63–101

```
65 Объявляет — using namespace UE::Editor::DataStorage::Queries;
67 Операция — struct FSetActorVisibilityCommand { void operator()() { TStrongObjectPtr<AActor> PinnedActor = Actor.Pin(); if (PinnedActor) { PinnedActor->SetIsTemporarilyHiddenInEditor(!bIsVisible); } } TWeakObjectPtr<AActor> Actor; bool bIsVisible; }
82 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor Visibility Column to Object"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)).SetExecutionMode(EExecutionMode::GameThread), [&](IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FVisibleInEditorColumn& VisibilityColumn) { if (AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr) { Context.PushCommand(FSetActorVisibilityCommand { .Actor = ActorInstance, .bIsVisible = VisibilityColumn.bIsVisibleInEditor }); } }) .Where() .All<FTypedElementActorTag, FVisibilityChangedTag>() .Compile() )
```

<a id="sym-236319"></a>

## UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery::FSetActorVisibilityCommand::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 69 · function

```
void UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery::FSetActorVisibilityCommand::operator ()()
```

AST · строки 69–77

```
71 Объявляет — TStrongObjectPtr<AActor> PinnedActor = Actor.Pin();
72 Если (PinnedActor)
74   Вызывает PinnedActor->SetIsTemporarilyHiddenInEditor(!bIsVisible)
```

<a id="sym-236320"></a>

## UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery::__anonf138361c0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.cpp, строка 87 · function

```
UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery::__anonf138361c0302(IQueryContext& Context, RowHandle Row, FTypedElementUObjectColumn& Object, const FVisibleInEditorColumn& VisibilityColumn)
```

Лямбда AST · строки 87–96

```
86 Захват лямбды — [&]
88 Если (AActor* ActorInstance = Cast<AActor>(Object.Object); ActorInstance != nullptr)
90   Вызывает Context.PushCommand(FSetActorVisibilityCommand { .Actor = ActorInstance, .bIsVisible = VisibilityColumn.bIsVisibleInEditor })
```

<a id="sym-236321"></a>

## UActorVisibilityDataStorageFactory::~UActorVisibilityDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.h, строка 18 · prototype

```
UActorVisibilityDataStorageFactory::~UActorVisibilityDataStorageFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236322"></a>

## UActorVisibilityDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.h, строка 20 · prototype

```
void UActorVisibilityDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236313)

<a id="sym-236323"></a>

## UActorVisibilityDataStorageFactory::RegisterActorAddVisibilityColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.h, строка 27 · prototype

```
void UActorVisibilityDataStorageFactory::RegisterActorAddVisibilityColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236314)

Комментарий исходника

```
Adds the Visibility columns to new actors that do not have one already.
```

<a id="sym-236324"></a>

## UActorVisibilityDataStorageFactory::RegisterActorVisibilityToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.h, строка 32 · prototype

```
void UActorVisibilityDataStorageFactory::RegisterActorVisibilityToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236316)

Комментарий исходника

```
Takes the visibility set on an actor and copies it to the Data Storage if they differ.
```

<a id="sym-236325"></a>

## UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorVisibilityQueries.h, строка 37 · prototype

```
void UActorVisibilityDataStorageFactory::RegisterVisibilityColumnToActorQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236318)

Комментарий исходника

```
Takes the visibility stored in the Data Storage and copies it to the actor's visibility if the FTypedElementSyncBackToWorldTag
has been set and the visibility differ.
```

<a id="sym-236326"></a>

## UE::Editor::DataStorage::Private::BuildContentBundleString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.cpp, строка 20 · function

```
FString UE::Editor::DataStorage::Private::BuildContentBundleString(const AActor * Actor)
```

AST · строки 20–31

```
22 Если (const UContentBundleEngineSubsystem* Subsystem = UContentBundleEngineSubsystem::Get())
24   Если (const UContentBundleDescriptor* Descriptor = Subsystem->GetContentBundleDescriptor(Actor->GetContentBundleGuid()))
26     Возвращает Descriptor->GetDisplayName()
30 Возвращает TEXT("")
```

<a id="sym-236327"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.cpp, строка 34 · function

```
void UActorWorldPartitionContentBundleDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 34–38

```
36 Вызывает RegisterActorAddWorldPartitionContentBundleColumn(DataStorage)
37 Вызывает RegisterActorWorldPartitionContentBundleToColumnQuery(DataStorage)
```

<a id="sym-236328"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorAddWorldPartitionContentBundleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.cpp, строка 40 · function

```
void UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorAddWorldPartitionContentBundleColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 40–65

```
43 Объявляет — using namespace UE::Editor::DataStorage::Queries;
45 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Content Bundle Object to New Column"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object) { if (const AActor* Actor = Cast<AActor>(Object.Object); Actor && Actor->GetContentBundleGuid().IsValid()) { Context.AddColumn(Row, FWorldPartitionContentBundleColumn { .ContentBundle = UE::Editor::DataStorage::Private::BuildContentBundleString(Actor) }); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag, FLevelColumn>() .None<FWorldPartitionContentBundleColumn>() .Compile() )
```

<a id="sym-236329"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorAddWorldPartitionContentBundleColumn::__anon3f1d774b0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.cpp, строка 51 · function

```
UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorAddWorldPartitionContentBundleColumn::__anon3f1d774b0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 51–59

```
50 Захват лямбды — []
52 Если (const AActor* Actor = Cast<AActor>(Object.Object); Actor && Actor->GetContentBundleGuid().IsValid())
54   Вызывает Context.AddColumn(Row, FWorldPartitionContentBundleColumn { .ContentBundle = UE::Editor::DataStorage::Private::BuildContentBundleString(Actor) })
```

<a id="sym-236330"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorWorldPartitionContentBundleToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.cpp, строка 67 · function

```
void UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorWorldPartitionContentBundleToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 67–89

```
70 Объявляет — using namespace UE::Editor::DataStorage::Queries;
72 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Content Bundle Object to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FWorldPartitionContentBundleColumn& ContentBundleColumn) { if (const AActor* Actor = Cast<AActor>(Object.Object)) { ContentBundleColumn.ContentBundle = UE::Editor::DataStorage::Private::BuildContentBundleString(Actor); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236331"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorWorldPartitionContentBundleToColumnQuery::__anon3f1d774b0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.cpp, строка 79 · function

```
UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorWorldPartitionContentBundleToColumnQuery::__anon3f1d774b0202(IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FWorldPartitionContentBundleColumn& ContentBundleColumn)
```

Лямбда AST · строки 79–84

```
77 Захват лямбды — []
80 Если (const AActor* Actor = Cast<AActor>(Object.Object))
82   Записывает в ContentBundleColumn.ContentBundle значение UE::Editor::DataStorage::Private::BuildContentBundleString(Actor)
```

<a id="sym-236332"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::~UActorWorldPartitionContentBundleDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.h, строка 20 · prototype

```
UActorWorldPartitionContentBundleDataStorageFactory::~UActorWorldPartitionContentBundleDataStorageFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236333"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.h, строка 22 · prototype

```
void UActorWorldPartitionContentBundleDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236327)

<a id="sym-236334"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorAddWorldPartitionContentBundleColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.h, строка 29 · prototype

```
void UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorAddWorldPartitionContentBundleColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236328)

Комментарий исходника

```
Adds FWorldPartitionContentBundleColumn to actor rows in WP worlds with content bundles
enabled that do not already have the column.
```

<a id="sym-236335"></a>

## UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorWorldPartitionContentBundleToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionContentBundleQueries.h, строка 35 · prototype

```
void UActorWorldPartitionContentBundleDataStorageFactory::RegisterActorWorldPartitionContentBundleToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236330)

Комментарий исходника

```
Syncs the actor's content bundle display name into FWorldPartitionContentBundleColumn
when it may have changed.
```

<a id="sym-236336"></a>

## UE::Editor::DataStorage::Private::BuildDataLayerString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 21 · function

```
FString UE::Editor::DataStorage::Private::BuildDataLayerString(const AActor * Actor)
```

AST · строки 21–65

```
23 Объявляет — TStringBuilder<128> Builder;
24 Объявляет — TSet<FString> DataLayerShortNames;
26 Объявляет — auto BuildDataLayers = [&Builder, &DataLayerShortNames](const TArray<const UDataLayerInstance*>& DataLayerInstances, bool bPartOfOtherLevel) { if (!bPartOfOtherLevel) { if (const UDataLayerInstance* const* ExternalDataLayerInstance = Algo::FindByPredicate(DataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); })) { Builder += (*ExternalDataLayerInstance)->GetDataLayerShortName(); } } for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances) { if (!DataLayerInstance->IsA<UExternalDataLayerInstance>()) { bool bIsAlreadyInSet = false; DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet); if (!bIsAlreadyInSet) { if (Builder.Len()) { Builder += TEXT(", "); } // Put a '*' in front of DataLayers that are not part of the main world if (bPartOfOtherLevel) { Builder += TEXT("*"); } Builder += DataLayerInstance->GetDataLayerShortName(); } } } };
61 Вызывает BuildDataLayers(Actor->GetDataLayerInstances(), false)
62 Вызывает BuildDataLayers(Actor->GetDataLayerInstancesForLevel(), true)
64 Возвращает Builder.ToString()
```

<a id="sym-236337"></a>

## UE::Editor::DataStorage::Private::BuildDataLayerString::__anonbbe549ad0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 27 · function

```
UE::Editor::DataStorage::Private::BuildDataLayerString::__anonbbe549ad0102(const TArray<const UDataLayerInstance*>& DataLayerInstances, bool bPartOfOtherLevel)
```

Лямбда AST · строки 27–58

```
26 Захват лямбды — [&Builder, &DataLayerShortNames]
28 Если (!bPartOfOtherLevel)
30   Если (const UDataLayerInstance* const* ExternalDataLayerInstance = Algo::FindByPredicate(DataLayerInstances, [](const UDataLayerInstance* DataLayerInstance) { return DataLayerInstance->IsA<UExternalDataLayerInstance>(); }))
33     Обновляет Builder операцией += с (*ExternalDataLayerInstance)->GetDataLayerShortName()
37 Перебор — for (const UDataLayerInstance* DataLayerInstance : DataLayerInstances)
39   Если (!DataLayerInstance->IsA<UExternalDataLayerInstance>())
41     Объявляет — bool bIsAlreadyInSet = false;
42     Вызывает DataLayerShortNames.Add(DataLayerInstance->GetDataLayerShortName(), &bIsAlreadyInSet)
43     Если (!bIsAlreadyInSet)
45       Если (Builder.Len())
47         Обновляет Builder операцией += с TEXT(", ")
50       Если (bPartOfOtherLevel)
52         Обновляет Builder операцией += с TEXT("*")
54       Обновляет Builder операцией += с DataLayerInstance->GetDataLayerShortName()
```

<a id="sym-236338"></a>

## UE::Editor::DataStorage::Private::BuildDataLayerString::__anonbbe549ad0102::__anonbbe549ad0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 31 · function

```
UE::Editor::DataStorage::Private::BuildDataLayerString::__anonbbe549ad0102::__anonbbe549ad0202(const UDataLayerInstance* DataLayerInstance)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает DataLayerInstance->IsA<UExternalDataLayerInstance>()
```

<a id="sym-236339"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 68 · function

```
void UActorWorldPartitionDataLayerDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 68–72

```
70 Вызывает RegisterActorAddWorldPartitionDataLayerColumn(DataStorage)
71 Вызывает RegisterActorWorldPartitionDataLayerToColumnQuery(DataStorage)
```

<a id="sym-236340"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorAddWorldPartitionDataLayerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 74 · function

```
void UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorAddWorldPartitionDataLayerColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 74–100

```
76 Объявляет — using namespace UE::Editor::DataStorage::Queries;
78 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Data Layer Object to New Column"), FProcessor(EQueryTickPhase::DuringPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FTypedElementWorldColumn& WorldColumn) { // Return if not a WP World if (const UWorld* World = WorldColumn.World.Get(); !World || !World->GetWorldPartition()) { return; } if (const AActor* Actor = Cast<AActor>(Object.Object)) { Context.AddColumn(Row, FWorldPartitionDataLayerColumn{ .DataLayers = UE::Editor::DataStorage::Private::BuildDataLayerString(Actor) }); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag, FLevelColumn>() .None<FWorldPartitionDataLayerColumn>() .Compile() )
```

<a id="sym-236341"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorAddWorldPartitionDataLayerColumn::__anonbbe549ad0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 83 · function

```
UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorAddWorldPartitionDataLayerColumn::__anonbbe549ad0302(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 83–94

```
82 Захват лямбды — []
85 Если (const UWorld* World = WorldColumn.World.Get(); !World || !World->GetWorldPartition())
87   Завершает вызов без значения
90 Если (const AActor* Actor = Cast<AActor>(Object.Object))
92   Вызывает Context.AddColumn(Row, FWorldPartitionDataLayerColumn{ .DataLayers = UE::Editor::DataStorage::Private::BuildDataLayerString(Actor) })
```

<a id="sym-236342"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorWorldPartitionDataLayerToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 102 · function

```
void UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorWorldPartitionDataLayerToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 102–121

```
104 Объявляет — using namespace UE::Editor::DataStorage::Queries;
106 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Data Layer Object to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FWorldPartitionDataLayerColumn& DataLayerColumn) { if (const AActor* Actor = Cast<AActor>(Object.Object)) { DataLayerColumn.DataLayers = UE::Editor::DataStorage::Private::BuildDataLayerString(Actor); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236343"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorWorldPartitionDataLayerToColumnQuery::__anonbbe549ad0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.cpp, строка 111 · function

```
UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorWorldPartitionDataLayerToColumnQuery::__anonbbe549ad0402(IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FWorldPartitionDataLayerColumn& DataLayerColumn)
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — []
112 Если (const AActor* Actor = Cast<AActor>(Object.Object))
114   Записывает в DataLayerColumn.DataLayers значение UE::Editor::DataStorage::Private::BuildDataLayerString(Actor)
```

<a id="sym-236344"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::~UActorWorldPartitionDataLayerDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.h, строка 20 · prototype

```
UActorWorldPartitionDataLayerDataStorageFactory::~UActorWorldPartitionDataLayerDataStorageFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236345"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.h, строка 22 · prototype

```
void UActorWorldPartitionDataLayerDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236339)

<a id="sym-236346"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorAddWorldPartitionDataLayerColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.h, строка 28 · prototype

```
void UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorAddWorldPartitionDataLayerColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236340)

Комментарий исходника

```
Adds FWorldPartitionDataLayerColumn to actor rows in WP worlds that do not already have the column.
```

<a id="sym-236347"></a>

## UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorWorldPartitionDataLayerToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionDataLayerQueries.h, строка 33 · prototype

```
void UActorWorldPartitionDataLayerDataStorageFactory::RegisterActorWorldPartitionDataLayerToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236342)

Комментарий исходника

```
Syncs the actor's data layer names into FWorldPartitionDataLayerColumn when they may have changed.
```

<a id="sym-236348"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.cpp, строка 16 · function

```
void UActorWorldPartitionSubPackageDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 16–20

```
18 Вызывает RegisterActorAddWorldPartitionSubPackageColumn(DataStorage)
19 Вызывает RegisterActorWorldPartitionSubPackageToColumnQuery(DataStorage)
```

<a id="sym-236349"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorAddWorldPartitionSubPackageColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.cpp, строка 22 · function

```
void UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorAddWorldPartitionSubPackageColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 22–48

```
24 Объявляет — using namespace UE::Editor::DataStorage::Queries;
26 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Sub Package Object to New Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FTypedElementWorldColumn& WorldColumn) { // Return if not a WP World if (const UWorld* World = WorldColumn.World.Get(); !World || !World->GetWorldPartition()) { return; } if (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Object.Object)) { Context.AddColumn(Row, FWorldPartitionSubPackageColumn{ .SubPackage = LevelInstance->GetWorldAssetPackage() }); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag, FTypedElementLevelColumn>() .None<FWorldPartitionSubPackageColumn>() .Compile() )
```

<a id="sym-236350"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorAddWorldPartitionSubPackageColumn::__anon5b7e8b4c0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.cpp, строка 31 · function

```
UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorAddWorldPartitionSubPackageColumn::__anon5b7e8b4c0102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& Object, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 31–42

```
30 Захват лямбды — []
33 Если (const UWorld* World = WorldColumn.World.Get(); !World || !World->GetWorldPartition())
35   Завершает вызов без значения
38 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Object.Object))
40   Вызывает Context.AddColumn(Row, FWorldPartitionSubPackageColumn{ .SubPackage = LevelInstance->GetWorldAssetPackage() })
```

<a id="sym-236351"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorWorldPartitionSubPackageToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.cpp, строка 50 · function

```
void UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorWorldPartitionSubPackageToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

AST · строки 50–69

```
52 Объявляет — using namespace UE::Editor::DataStorage::Queries;
54 Вызывает DataStorage.RegisterQuery( Select( TEXT("Actor World Partition Sub Package Object to Column"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)).SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FWorldPartitionSubPackageColumn& SubPackageColumn) { if (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Object.Object)) { SubPackageColumn.SubPackage = LevelInstance->GetWorldAssetPackage(); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236352"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorWorldPartitionSubPackageToColumnQuery::__anon5b7e8b4c0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.cpp, строка 59 · function

```
UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorWorldPartitionSubPackageToColumnQuery::__anon5b7e8b4c0202(IQueryContext&, RowHandle, const FTypedElementUObjectColumn& Object, FWorldPartitionSubPackageColumn& SubPackageColumn)
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — []
60 Если (const ILevelInstanceInterface* LevelInstance = Cast<ILevelInstanceInterface>(Object.Object))
62   Записывает в SubPackageColumn.SubPackage значение LevelInstance->GetWorldAssetPackage()
```

<a id="sym-236353"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::~UActorWorldPartitionSubPackageDataStorageFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.h, строка 21 · prototype

```
UActorWorldPartitionSubPackageDataStorageFactory::~UActorWorldPartitionSubPackageDataStorageFactory()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236354"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.h, строка 23 · prototype

```
void UActorWorldPartitionSubPackageDataStorageFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236348)

<a id="sym-236355"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorAddWorldPartitionSubPackageColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.h, строка 30 · prototype

```
void UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorAddWorldPartitionSubPackageColumn(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236349)

Комментарий исходника

```
Adds FWorldPartitionSubPackageColumn to actor rows for Level Instance actors
that do not already have the column.
```

<a id="sym-236356"></a>

## UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorWorldPartitionSubPackageToColumnQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/Compatibility/TedsActorWorldPartitionSubPackageQueries.h, строка 35 · prototype

```
void UActorWorldPartitionSubPackageDataStorageFactory::RegisterActorWorldPartitionSubPackageToColumnQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236351)

Комментарий исходника

```
Syncs the actor's world asset package name into FWorldPartitionSubPackageColumn when it may have changed.
```

<a id="sym-236357"></a>

## UTedsLevelInstanceFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 24 · function

```
void UTedsLevelInstanceFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 24–34

```
26 Если (ILevelInstanceEditorModule* EditorModule = FModuleManager::GetModulePtr<ILevelInstanceEditorModule>("LevelInstanceEditor"))
28   Вызывает EditorModule->OnLevelInstanceEditModeChanged().AddUObject(this, &UTedsLevelInstanceFactory::LevelInstanceEditModeChanged)
30 Записывает в DataStorage значение &InDataStorage
32 Объявляет — using namespace UE::Editor::DataStorage;
33 Записывает в CompatibilityProvider значение GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
```

<a id="sym-236358"></a>

## UTedsLevelInstanceFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 36 · function

```
void UTedsLevelInstanceFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 36–42

```
38 Если (ILevelInstanceEditorModule* EditorModule = FModuleManager::GetModulePtr<ILevelInstanceEditorModule>("LevelInstanceEditor"))
40   Вызывает EditorModule->OnLevelInstanceEditModeChanged().RemoveAll(this)
```

<a id="sym-236359"></a>

## UTedsLevelInstanceFactory::LevelInstanceEditModeChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 44 · function

```
void UTedsLevelInstanceFactory::LevelInstanceEditModeChanged(ILevelInstanceInterface * LevelInstanceInterface,ILevelInstanceEditorModule::ELevelInstanceEditMode LevelInstanceEditMode) const
```

AST · строки 44–66

```
47 Если (AActor* LevelInstanceActor = Cast<AActor>(LevelInstanceInterface))
49   Объявляет — using namespace UE::Editor::DataStorage;
51   Если (CompatibilityProvider)
53     Если (const RowHandle Row = CompatibilityProvider->FindRowWithCompatibleObject(LevelInstanceActor); Row != InvalidRowHandle)
55       Если (LevelInstanceEditMode == ILevelInstanceEditorModule::ELevelInstanceEditMode::None)
57         Вызывает DataStorage->RemoveColumn<FLevelInstanceEditingColumn>(Row)
59       Иначе
61         Вызывает DataStorage->AddColumn<FLevelInstanceEditingColumn>(Row, { .EditMode = LevelInstanceEditMode })
```

<a id="sym-236360"></a>

## UTedsLevelInstanceFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 68 · function

```
void UTedsLevelInstanceFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

AST · строки 68–223

```
70 Объявляет — using namespace UE::Editor::DataStorage;
71 Объявляет — using namespace UE::Editor::DataStorage::Queries;
73 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync level instance tags on actor rows"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn) { const AActor* Actor = Cast<AActor>(ObjectColumn.Object.Get()); if (!Actor) { return; } if (Cast<ILevelInstanceInterface>(Actor)) { Context.AddColumns<FLevelInstanceTag>(Row); } else { Context.RemoveColumns<FLevelInstanceTag>(Row); } if (Actor->IsInLevelInstance()) { Context.AddColumns<FInLevelInstanceTag>(Row); } else { Context.RemoveColumns<FInLevelInstanceTag>(Row); } }) .Where() .All<FTypedElementActorTag, FTypedElementSyncFromWorldTag>() .Compile())
108 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync level instance tags on actor desc rows"), FProcessor(EQueryTickPhase::PrePhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn, const FTypedElementWorldColumn& WorldColumn) { const FWorldPartitionActorDescInstance* ActorDescInstance = *HandleColumn.Handle; if (!ActorDescInstance) { Context.RemoveColumns<FLevelInstanceTag>(Row); Context.RemoveColumns<FInLevelInstanceTag>(Row); return; } if (const UClass* NativeClass = ActorDescInstance->GetActorNativeClass(); NativeClass && NativeClass->ImplementsInterface(ULevelInstanceInterface::StaticClass())) { Context.AddColumns<FLevelInstanceTag>(Row); } else { Context.RemoveColumns<FLevelInstanceTag>(Row); } bool bInsideLevelInstance = false; if (UWorld* World = WorldColumn.World.Get()) { if (const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World)) { if (const UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance()) { if (const UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>()) { bInsideLevelInstance = LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel) != nullptr; } } } } if (bInsideLevelInstance) { Context.AddColumns<FInLevelInstanceTag>(Row); } else { Context.RemoveColumns<FInLevelInstanceTag>(Row); } }) .Where() .All<FActorDescTag, FTypedElementSyncFromWorldTag>() .Compile())
163 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Sync level instance tag on folder rows"), FProcessor(EQueryTickPhase::DuringPhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FFolderCompatibilityColumn& FolderColumn) { if (Cast<ILevelInstanceInterface>(FolderColumn.Folder.GetRootObjectPtr())) { Context.AddColumns<FInLevelInstanceTag>(Row); } else { Context.RemoveColumns<FInLevelInstanceTag>(Row); } }) .Where() .All<FFolderTag, FTypedElementSyncFromWorldTag>() .Compile())
183 Вызывает InDataStorage.RegisterQuery( Select( TEXT("Hide actor desc rows inside non-editing level instances"), FProcessor(EQueryTickPhase::DuringPhysics, InDataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn, const FTypedElementWorldColumn& WorldColumn) { if (const UWorld* World = WorldColumn.World.Get(); World && HandleColumn.Handle.IsValid()) { if (const FWorldPartitionActorDescInstance* ActorDescInstance = *HandleColumn.Handle) { const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World); if (!LevelInstanceSubsystem) { return; } if (const UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance()) { if (const UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>(); OuterWorld && OuterWorld->PersistentLevel) { if (Context.HasColumn<FInLevelInstanceTag>() || ActorDescInstance->IsLoaded() || Cast<UActorDescContainerInstance>(ContainerInstance->GetOuter()) != nullptr) { Context.AddColumns<FHideRowFromUITag>(Row); } else { Context.RemoveColumns<FHideRowFromUITag>(Row); } } } } } }) .Where() .All<FActorDescTag, FTypedElementSyncFromWorldTag>() .Compile() )
```

<a id="sym-236361"></a>

## UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 79 · function

```
UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90102(IQueryContext& Context, RowHandle Row, const FTypedElementUObjectColumn& ObjectColumn)
```

Лямбда AST · строки 79–103

```
78 Захват лямбды — []
80 Объявляет — const AActor* Actor = Cast<AActor>(ObjectColumn.Object.Get());
81 Если (!Actor)
83   Завершает вызов без значения
86 Если (Cast<ILevelInstanceInterface>(Actor))
88   Вызывает Context.AddColumns<FLevelInstanceTag>(Row)
90 Иначе
92   Вызывает Context.RemoveColumns<FLevelInstanceTag>(Row)
95 Если (Actor->IsInLevelInstance())
97   Вызывает Context.AddColumns<FInLevelInstanceTag>(Row)
99 Иначе
101   Вызывает Context.RemoveColumns<FInLevelInstanceTag>(Row)
```

<a id="sym-236362"></a>

## UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 116 · function

```
UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90202(IQueryContext& Context, RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 116–158

```
113 Захват лямбды — []
117 Объявляет — const FWorldPartitionActorDescInstance* ActorDescInstance = *HandleColumn.Handle;
118 Если (!ActorDescInstance)
120   Вызывает Context.RemoveColumns<FLevelInstanceTag>(Row)
121   Вызывает Context.RemoveColumns<FInLevelInstanceTag>(Row)
122   Завершает вызов без значения
125 Если (const UClass* NativeClass = ActorDescInstance->GetActorNativeClass(); NativeClass && NativeClass->ImplementsInterface(ULevelInstanceInterface::StaticClass()))
128   Вызывает Context.AddColumns<FLevelInstanceTag>(Row)
130 Иначе
132   Вызывает Context.RemoveColumns<FLevelInstanceTag>(Row)
135 Объявляет — bool bInsideLevelInstance = false;
136 Если (UWorld* World = WorldColumn.World.Get())
138   Если (const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World))
140     Если (const UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance())
142       Если (const UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>())
144         Записывает в bInsideLevelInstance значение LevelInstanceSubsystem->GetOwningLevelInstance(OuterWorld->PersistentLevel) != nullptr
150 Если (bInsideLevelInstance)
152   Вызывает Context.AddColumns<FInLevelInstanceTag>(Row)
154 Иначе
156   Вызывает Context.RemoveColumns<FInLevelInstanceTag>(Row)
```

<a id="sym-236363"></a>

## UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 169 · function

```
UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90302(IQueryContext& Context, RowHandle Row, const FFolderCompatibilityColumn& FolderColumn)
```

Лямбда AST · строки 169–178

```
168 Захват лямбды — []
170 Если (Cast<ILevelInstanceInterface>(FolderColumn.Folder.GetRootObjectPtr()))
172   Вызывает Context.AddColumns<FInLevelInstanceTag>(Row)
174 Иначе
176   Вызывает Context.RemoveColumns<FInLevelInstanceTag>(Row)
```

<a id="sym-236364"></a>

## UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.cpp, строка 190 · function

```
UTedsLevelInstanceFactory::RegisterQueries::__anonc85132e90402(IQueryContext& Context, RowHandle Row, const FWorldPartitionHandleColumn& HandleColumn, const FTypedElementWorldColumn& WorldColumn)
```

Лямбда AST · строки 190–218

```
188 Захват лямбды — []
191 Если (const UWorld* World = WorldColumn.World.Get(); World && HandleColumn.Handle.IsValid())
193   Если (const FWorldPartitionActorDescInstance* ActorDescInstance = *HandleColumn.Handle)
195     Объявляет — const ULevelInstanceSubsystem* LevelInstanceSubsystem = UWorld::GetSubsystem<ULevelInstanceSubsystem>(World);
196     Если (!LevelInstanceSubsystem)
198       Завершает вызов без значения
201     Если (const UActorDescContainerInstance* ContainerInstance = ActorDescInstance->GetContainerInstance())
203       Если (const UWorld* OuterWorld = ContainerInstance->GetTypedOuter<UWorld>(); OuterWorld && OuterWorld->PersistentLevel)
205         Если (Context.HasColumn<FInLevelInstanceTag>() || ActorDescInstance->IsLoaded() || Cast<UActorDescContainerInstance>(ContainerInstance->GetOuter()) != nullptr)
208           Вызывает Context.AddColumns<FHideRowFromUITag>(Row)
210         Иначе
212           Вызывает Context.RemoveColumns<FHideRowFromUITag>(Row)
```

<a id="sym-236365"></a>

## UTedsLevelInstanceFactory::~UTedsLevelInstanceFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.h, строка 19 · prototype

```
UTedsLevelInstanceFactory::~UTedsLevelInstanceFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236366"></a>

## UTedsLevelInstanceFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.h, строка 20 · prototype

```
void UTedsLevelInstanceFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & InDataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236357)

<a id="sym-236367"></a>

## UTedsLevelInstanceFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.h, строка 21 · prototype

```
void UTedsLevelInstanceFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236358)

<a id="sym-236368"></a>

## UTedsLevelInstanceFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.h, строка 22 · prototype

```
void UTedsLevelInstanceFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236360)

<a id="sym-236369"></a>

## UTedsLevelInstanceFactory::LevelInstanceEditModeChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/LevelInstanceFactory.h, строка 25 · prototype

```
void UTedsLevelInstanceFactory::LevelInstanceEditModeChanged(ILevelInstanceInterface * LevelInstanceInterface,ILevelInstanceEditorModule::ELevelInstanceEditMode LevelInstanceEditMode) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236359)

<a id="sym-236370"></a>

## UTedsActorCompatibilityFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 17 · function

```
void UTedsActorCompatibilityFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 17–32

```
19 Объявляет — using namespace UE::Editor::DataStorage;
21 Записывает в DataStorageCompatibility значение GetMutableDataStorageFeature<ICompatibilityProvider>(CompatibilityFeatureName)
22 Вызывает check(DataStorageCompatibility)
26 Вызывает RegisterTable(DataStorage)
28 Записывает в PostWorldInitializationDelegateHandle значение FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UTedsActorCompatibilityFactory::OnPostWorldInitialization)
29 Записывает в PreWorldFinishDestroyDelegateHandle значение FWorldDelegates::OnPreWorldFinishDestroy.AddUObject(this, &UTedsActorCompatibilityFactory::OnPreWorldFinishDestroy)
31 Записывает в ActorOuterChangedDelegateHandle значение GEngine->OnLevelActorOuterChanged().AddUObject(this, &UTedsActorCompatibilityFactory::OnActorOuterChanged)
```

<a id="sym-236371"></a>

## UTedsActorCompatibilityFactory::RegisterTable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 34 · function

```
void UTedsActorCompatibilityFactory::RegisterTable(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST с фрагментами · строки 34–47

```
36 Объявляет — using namespace UE::Editor::DataStorage;
38 Объявляет — TableHandle UObjectTable = DataStorage.FindTable("Editor_StandardUObjectTable");
39 Вызывает checkf(DataStorage.IsTableValid(UObjectTable), TEXT("Actor factor is unable to retrieve the UObject table, " "which is a required template for the actor table."))
42 Записывает в StandardActorTable значение DataStorage.RegisterTable< FTypedElementLabelColumn, FTypedElementLabelHashColumn, FTedsActorMobilityColumn, FTypedElementActorTag, FLevelColumn, FGuidColumn>( FName("Editor_StandardActorTable"), FTableRegistrationOptions{ .SourceTable = UObjectTable })
46 Вызывает DataStorageCompatibility->RegisterTypeTableAssociation(AActor::StaticClass(), StandardActorTable)
```

<a id="sym-236372"></a>

## UTedsActorCompatibilityFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 49 · function

```
void UTedsActorCompatibilityFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 49–62

```
51 Объявляет — using namespace UE::Editor::DataStorage;
53 Перебор — for (TPair<UWorld*, FDelegateHandle>& It : ActorDestroyedDelegateHandles)
55   Вызывает It.Key->RemoveOnActorDestroyedHandler(It.Value)
58 Вызывает GEngine->OnLevelActorOuterChanged().RemoveAll(this)
60 Вызывает FWorldDelegates::OnPreWorldFinishDestroy.Remove(PreWorldFinishDestroyDelegateHandle)
61 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(PostWorldInitializationDelegateHandle)
```

<a id="sym-236373"></a>

## UTedsActorCompatibilityFactory::OnPostWorldInitialization

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 64 · function

```
void UTedsActorCompatibilityFactory::OnPostWorldInitialization(UWorld * World,const UWorld::InitializationValues InitializationValues)
```

AST · строки 64–71

```
66 Объявляет — using namespace UE::Editor::DataStorage;
68 Объявляет — FDelegateHandle Handle = World->AddOnActorDestroyedHandler( FOnActorDestroyed::FDelegate::CreateUObject(this, &UTedsActorCompatibilityFactory::OnActorDestroyed));
70 Вызывает ActorDestroyedDelegateHandles.Add(World, Handle)
```

<a id="sym-236374"></a>

## UTedsActorCompatibilityFactory::OnPreWorldFinishDestroy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 73 · function

```
void UTedsActorCompatibilityFactory::OnPreWorldFinishDestroy(UWorld * World)
```

AST · строки 73–82

```
75 Объявляет — using namespace UE::Editor::DataStorage;
77 Объявляет — FDelegateHandle Handle;
78 Если (ActorDestroyedDelegateHandles.RemoveAndCopyValue(World, Handle))
80   Вызывает World->RemoveOnActorDestroyedHandler(Handle)
```

<a id="sym-236375"></a>

## UTedsActorCompatibilityFactory::OnActorDestroyed

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 84 · function

```
void UTedsActorCompatibilityFactory::OnActorDestroyed(AActor * Actor)
```

AST · строки 84–91

```
87 Если (DataStorageCompatibility)
89   Вызывает DataStorageCompatibility->RemoveCompatibleObjectExplicit(Actor)
```

<a id="sym-236376"></a>

## UTedsActorCompatibilityFactory::OnActorOuterChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.cpp, строка 93 · function

```
void UTedsActorCompatibilityFactory::OnActorOuterChanged(AActor * Actor,UObject * Outer)
```

AST · строки 93–107

```
96 Если (DataStorageCompatibility)
98   Если (Actor->GetLevel())
100     Вызывает DataStorageCompatibility->AddCompatibleObjectExplicit(Actor)
102   Иначе
104     Вызывает DataStorageCompatibility->RemoveCompatibleObjectExplicit(Actor)
```

<a id="sym-236377"></a>

## UTedsActorCompatibilityFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 18 · prototype

```
void UTedsActorCompatibilityFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236370)

<a id="sym-236378"></a>

## UTedsActorCompatibilityFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 19 · prototype

```
void UTedsActorCompatibilityFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236372)

<a id="sym-236379"></a>

## UTedsActorCompatibilityFactory::RegisterTable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 22 · prototype

```
void UTedsActorCompatibilityFactory::RegisterTable(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236371)

<a id="sym-236380"></a>

## UTedsActorCompatibilityFactory::OnPostWorldInitialization

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 24 · prototype

```
void UTedsActorCompatibilityFactory::OnPostWorldInitialization(UWorld * World,const UWorld::InitializationValues InitializationValues)
```

[Разбор связанной реализации](symbols-0237.md#sym-236373)

<a id="sym-236381"></a>

## UTedsActorCompatibilityFactory::OnPreWorldFinishDestroy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 25 · prototype

```
void UTedsActorCompatibilityFactory::OnPreWorldFinishDestroy(UWorld * World)
```

[Разбор связанной реализации](symbols-0237.md#sym-236374)

<a id="sym-236382"></a>

## UTedsActorCompatibilityFactory::OnActorDestroyed

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 26 · prototype

```
void UTedsActorCompatibilityFactory::OnActorDestroyed(AActor * Actor)
```

[Разбор связанной реализации](symbols-0237.md#sym-236375)

<a id="sym-236383"></a>

## UTedsActorCompatibilityFactory::OnActorOuterChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityFactory.h, строка 27 · prototype

```
void UTedsActorCompatibilityFactory::OnActorOuterChanged(AActor * Actor,UObject * Outer)
```

[Разбор связанной реализации](symbols-0237.md#sym-236376)

<a id="sym-236384"></a>

## UE::Editor::DataStorage::FTedsActorCompatibilityModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityModule.cpp, строка 29 · function

```
void UE::Editor::DataStorage::FTedsActorCompatibilityModule::StartupModule()
```

AST · строки 29–40

```
31 Вызывает IModuleInterface::StartupModule()
33 Вызывает FModuleManager::Get().LoadModule(TEXT("TypedElementFramework"))
34 Вызывает FModuleManager::Get().LoadModule(TEXT("EditorDataStorageHierarchy"))
36 Если (bEnableDemoTab)
38   Вызывает UE::Editor::DataStorage::ActorCompatibility::RegisterActionComponentDebugHierarchyWidget()
```

<a id="sym-236385"></a>

## UE::Editor::DataStorage::FTedsActorCompatibilityModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityModule.cpp, строка 42 · function

```
void UE::Editor::DataStorage::FTedsActorCompatibilityModule::ShutdownModule()
```

Передаёт управление IModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-236386"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityModule.cpp, строка 48 · prototype

```
IMPLEMENT_MODULE(UE::Editor::DataStorage::FTedsActorCompatibilityModule,TedsActorCompatibility)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-236387"></a>

## UE::Editor::DataStorage::FTedsActorCompatibilityModule::FTedsActorCompatibilityModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityModule.h, строка 14 · prototype

```
UE::Editor::DataStorage::FTedsActorCompatibilityModule::FTedsActorCompatibilityModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236388"></a>

## UE::Editor::DataStorage::FTedsActorCompatibilityModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityModule.h, строка 17 · prototype

```
void UE::Editor::DataStorage::FTedsActorCompatibilityModule::StartupModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236384)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-236389"></a>

## UE::Editor::DataStorage::FTedsActorCompatibilityModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsActorCompatibility/Private/TedsActorCompatibilityModule.h, строка 18 · prototype

```
void UE::Editor::DataStorage::FTedsActorCompatibilityModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236385)

<a id="sym-236390"></a>

## UE::Editor::DataStorage::FAlertWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 23 · function

```
FText UE::Editor::DataStorage::FAlertWidgetSorter::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "AlertWidgetSorter", "Alert Sorter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает LOCTEXT("AlertWidgetSorter", "Alert Sorter")
```

<a id="sym-236391"></a>

## UE::Editor::DataStorage::FAlertWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 28 · function

```
FPrefixInfo UE::Editor::DataStorage::FAlertWidgetSorter::CalculatePrefix(const FAlertColumn & Column,uint32 ByteIndex) const
```

AST · строки 28–31

```
30 Возвращает CreateSortPrefix(ByteIndex, -static_cast<int32>(Column.AlertType), Column.Priority)
```

<a id="sym-236392"></a>

## UE::Editor::DataStorage::Widgets::Private::UpdateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 36 · function

```
void UE::Editor::DataStorage::Widgets::Private::UpdateWidget(const TSharedPtr<SWidget> & Widget,const FText & Alert,bool bIsWarning,uint16 ErrorCount,uint16 WarningCount,RowHandle RowWithAlertAction)
```

AST · строки 36–161

```
39 Объявляет — using namespace UE::Editor::DataStorage::Columns;
41 Если (Widget)
43   Объявляет — uint32 ChildCount = ErrorCount + WarningCount;
44   Если (FChildren* Children = Widget->GetChildren())
46     Объявляет — SImage& Background = static_cast<SImage&>(*Children->GetSlotAt(FAlertWidgetConstructor::IconBackgroundSlot).GetWidget());
48     Объявляет — SImage& Badge = static_cast<SImage&>(*Children->GetSlotAt(FAlertWidgetConstructor::IconBadgeSlot).GetWidget());
50     Объявляет — STextBlock& CounterText = static_cast<STextBlock&>(*Children->GetSlotAt(FAlertWidgetConstructor::CounterTextSlot).GetWidget());
52     Объявляет — SButton& ActionButton = static_cast<SButton&>(*Children->GetSlotAt(FAlertWidgetConstructor::ActionButtonSlot).GetWidget());
56     Если (ChildCount > 0)
58       Если (!Alert.IsEmpty())
60         Вызывает Background.SetImage(bIsWarning ? FAppStyle::GetBrush("Icons.Warning.Background") : FAppStyle::GetBrush("Icons.Error.Background"))
64       Иначе
66         Вызывает Background.SetImage(FAppStyle::GetBrush("Icons.Alert.Background"))
69     Иначе
71       Если (!Alert.IsEmpty())
73         Вызывает Background.SetImage(bIsWarning ? FAppStyle::GetBrush("Icons.Warning.Solid") : FAppStyle::GetBrush("Icons.Error.Solid"))
77       Иначе
79         Вызывает Background.SetImage(FAppStyle::GetBrush("Icons.Alert.Solid"))
84     Если (ChildCount == 0)
87       Вызывает Badge.SetVisibility(EVisibility::Hidden)
88       Вызывает CounterText.SetVisibility(EVisibility::Hidden)
90     Иначе
93       Объявляет — uint32 TotalChildCount = ChildCount + (Alert.IsEmpty() ? 0 : 1);
94       Если (TotalChildCount <= 9)
96         Вызывает Badge.SetVisibility(EVisibility::HitTestInvisible)
97         Вызывает CounterText.SetVisibility(EVisibility::HitTestInvisible)
98         Вызывает CounterText.SetText(FText::AsNumber(TotalChildCount))
99         Вызывает CounterText.SetFont(FCoreStyle::GetDefaultFontStyle("Regular", FAlertWidgetConstructor::BadgeFontSize))
100         Вызывает CounterText.SetMargin(FMargin( FAlertWidgetConstructor::BadgeHorizontalOffset, FAlertWidgetConstructor::BadgeVerticalOffset))
104       Иначе
106         Вызывает Badge.SetVisibility(EVisibility::HitTestInvisible)
107         Вызывает CounterText.SetVisibility(EVisibility::HitTestInvisible)
108         Вызывает CounterText.SetText(FText::FromString(TEXT("*")))
109         Вызывает CounterText.SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 14))
110         Вызывает CounterText.SetMargin(FMargin( FAlertWidgetConstructor::BadgeHorizontalOffset - 2.0f, FAlertWidgetConstructor::BadgeVerticalOffset - 6.5f))
117     Если (!Alert.IsEmpty() && ChildCount > 0)
119       Объявляет — FText ToolTipText = FText::Format(LOCTEXT("ChildAlertCountWithMessage", "Errors: {0}\nWarnings: {1}\n\n{2}"), FText::AsNumber(ErrorCount + (bIsWarning ? 0 : 1)), FText::AsNumber(WarningCount + (bIsWarning ? 1 : 0)), Alert);
122       Вызывает Background.SetToolTipText(ToolTipText)
123       Вызывает ActionButton.SetToolTipText(MoveTemp(ToolTipText))
125     Иначе
125       Если (!Alert.IsEmpty())
127         Вызывает Background.SetToolTipText(Alert)
128         Вызывает ActionButton.SetToolTipText(Alert)
130       Иначе
130         Если (ChildCount > 0)
132           Объявляет — FText ToolTipText = FText::Format(LOCTEXT("ChildAlertCount", "Errors: {0}\nWarnings: {1}"), FText::AsNumber(ErrorCount), FText::AsNumber(WarningCount));
134           Вызывает Background.SetToolTipText(ToolTipText)
135           Вызывает ActionButton.SetToolTipText(MoveTemp(ToolTipText))
139     Если (RowWithAlertAction != InvalidRowHandle)
141       Вызывает Background.SetVisibility(EVisibility::HitTestInvisible)
142       Вызывает ActionButton.SetVisibility(EVisibility::Visible)
143       Вызывает ActionButton.SetOnClicked(FOnClicked::CreateLambda([RowWithAlertAction]() { const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName); if (const FAlertActionColumn* Action = DataStorage->GetColumn<FAlertActionColumn>(RowWithAlertAction)) { Action->Action(RowWithAlertAction); } return FReply::Handled(); }))
154     Иначе
156       Вызывает Background.SetVisibility(EVisibility::Visible)
157       Вызывает ActionButton.SetVisibility(EVisibility::Hidden)
```

<a id="sym-236393"></a>

## UE::Editor::DataStorage::Widgets::Private::UpdateWidget::__anon4cec32480102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 144 · function

```
UE::Editor::DataStorage::Widgets::Private::UpdateWidget::__anon4cec32480102()
```

Лямбда AST · строки 144–152

```
143 Захват лямбды — [RowWithAlertAction]
145 Объявляет — const ICoreProvider* DataStorage = GetDataStorageFeature<ICoreProvider>(StorageFeatureName);
146 Если (const FAlertActionColumn* Action = DataStorage->GetColumn<FAlertActionColumn>(RowWithAlertAction))
149   Вызывает Action->Action(RowWithAlertAction)
151 Возвращает FReply::Handled()
```

<a id="sym-236394"></a>

## UAlertWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 168 · function

```
void UAlertWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 168–181

```
172 Объявляет — using namespace UE::Editor::DataStorage::Columns;
173 Объявляет — using namespace UE::Editor::DataStorage::Queries;
175 Вызывает DataStorageUi.RegisterWidgetFactory<FAlertWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FAlertColumn>() || TColumn<FChildAlertColumn>())
178 Вызывает DataStorageUi.RegisterWidgetFactory<FAlertHeaderWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("General", "Header", NAME_None).GeneratePurposeID()), TColumn<FAlertColumn>() || TColumn<FChildAlertColumn>())
```

<a id="sym-236395"></a>

## UAlertWidgetFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 183 · function

```
void UAlertWidgetFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 183–187

```
185 Вызывает RegisterAlertQueries(DataStorage)
186 Вызывает RegisterAlertHeaderQueries(DataStorage)
```

<a id="sym-236396"></a>

## UAlertWidgetFactory::RegisterAlertQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 189 · function

```
void UAlertWidgetFactory::RegisterAlertQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 189–269

```
191 Объявляет — using namespace UE::Editor::DataStorage::Columns;
192 Объявляет — using namespace UE::Editor::DataStorage::Queries;
194 Объявляет — QueryHandle UpdateWidget_OnlyAlert = DataStorage.RegisterQuery( Select() .ReadOnly<FAlertColumn>() .Where() .Any<FTypedElementSyncFromWorldTag, FTypedElementSyncBackToWorldTag>() .None<FChildAlertColumn>() .Compile());
202 Объявляет — QueryHandle UpdateWidget_OnlyChildAlert = DataStorage.RegisterQuery( Select() .ReadOnly<FChildAlertColumn>() .Where() .Any<FTypedElementSyncFromWorldTag, FTypedElementSyncBackToWorldTag>() .None<FAlertColumn>() .Compile());
210 Объявляет — QueryHandle UpdateWidget_Both = DataStorage.RegisterQuery( Select() .ReadOnly<FAlertColumn, FChildAlertColumn>() .Where() .Any<FTypedElementSyncFromWorldTag, FTypedElementSyncBackToWorldTag>() .Compile());
217 Вызывает DataStorage.RegisterQuery( Select(TEXT("Update alert widget state"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncWidgets)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, FTypedElementSlateWidgetReferenceColumn& Widget, const FTypedElementRowReferenceColumn& ReferenceColumn) { Context.RunSubquery(0, ReferenceColumn.Row, CreateSubqueryCallbackBinding( [&Widget](ISubqueryContext& Context, RowHandle Row, const FAlertColumn& Alert) { checkf( Alert.AlertType == FAlertColumnType::Warning || Alert.AlertType == FAlertColumnType::Error, TEXT("Alert column has unsupported type %i"), static_cast<int>(Alert.AlertType)); Widgets::Private::UpdateWidget(Widget.Widget.Pin(), Alert.Message, Alert.AlertType == FAlertColumnType::Warning, 0, 0, Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle); })); Context.RunSubquery(1, ReferenceColumn.Row, CreateSubqueryCallbackBinding( [&Widget](ISubqueryContext& Context, RowHandle Row, const FChildAlertColumn& ChildAlert) { Widgets::Private::UpdateWidget(Widget.Widget.Pin(), FText::GetEmpty(), false, ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Error)], ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Warning)], Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle); })); Context.RunSubquery(2, ReferenceColumn.Row, CreateSubqueryCallbackBinding( [&Widget]( ISubqueryContext& Context, RowHandle Row, const FAlertColumn& Alert, const FChildAlertColumn& ChildAlert) { checkf( Alert.AlertType == FAlertColumnType::Warning || Alert.AlertType == FAlertColumnType::Error, TEXT("Alert column has unsupported type %i"), static_cast<int>(Alert.AlertType)); Widgets::Private::UpdateWidget(Widget.Widget.Pin(), Alert.Message, Alert.AlertType == FAlertColumnType::Warning, ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Error)], ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Warning)], Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle); })); } ) .Where() .All<FAlertWidgetTag>() .DependsOn() .SubQuery(UpdateWidget_OnlyAlert) .SubQuery(UpdateWidget_OnlyChildAlert) .SubQuery(UpdateWidget_Both) .Compile())
```

<a id="sym-236397"></a>

## UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 224 · function

```
UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202(IQueryContext& Context, FTypedElementSlateWidgetReferenceColumn& Widget, const FTypedElementRowReferenceColumn& ReferenceColumn)
```

Лямбда AST · строки 224–260

```
221 Захват лямбды — []
225 Вызывает Context.RunSubquery(0, ReferenceColumn.Row, CreateSubqueryCallbackBinding( [&Widget](ISubqueryContext& Context, RowHandle Row, const FAlertColumn& Alert) { checkf( Alert.AlertType == FAlertColumnType::Warning || Alert.AlertType == FAlertColumnType::Error, TEXT("Alert column has unsupported type %i"), static_cast<int>(Alert.AlertType)); Widgets::Private::UpdateWidget(Widget.Widget.Pin(), Alert.Message, Alert.AlertType == FAlertColumnType::Warning, 0, 0, Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle); }))
236 Вызывает Context.RunSubquery(1, ReferenceColumn.Row, CreateSubqueryCallbackBinding( [&Widget](ISubqueryContext& Context, RowHandle Row, const FChildAlertColumn& ChildAlert) { Widgets::Private::UpdateWidget(Widget.Widget.Pin(), FText::GetEmpty(), false, ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Error)], ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Warning)], Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle); }))
244 Вызывает Context.RunSubquery(2, ReferenceColumn.Row, CreateSubqueryCallbackBinding( [&Widget]( ISubqueryContext& Context, RowHandle Row, const FAlertColumn& Alert, const FChildAlertColumn& ChildAlert) { checkf( Alert.AlertType == FAlertColumnType::Warning || Alert.AlertType == FAlertColumnType::Error, TEXT("Alert column has unsupported type %i"), static_cast<int>(Alert.AlertType)); Widgets::Private::UpdateWidget(Widget.Widget.Pin(), Alert.Message, Alert.AlertType == FAlertColumnType::Warning, ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Error)], ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Warning)], Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle); }))
```

<a id="sym-236398"></a>

## UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202::__anon4cec32480302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 227 · function

```
UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202::__anon4cec32480302(ISubqueryContext& Context, RowHandle Row, const FAlertColumn& Alert)
```

Лямбда AST · строки 227–235

```
226 Захват лямбды — [&Widget]
228 Вызывает checkf( Alert.AlertType == FAlertColumnType::Warning || Alert.AlertType == FAlertColumnType::Error, TEXT("Alert column has unsupported type %i"), static_cast<int>(Alert.AlertType))
232 Вызывает Widgets::Private::UpdateWidget(Widget.Widget.Pin(), Alert.Message, Alert.AlertType == FAlertColumnType::Warning, 0, 0, Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle)
```

<a id="sym-236399"></a>

## UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202::__anon4cec32480402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 238 · function

```
UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202::__anon4cec32480402(ISubqueryContext& Context, RowHandle Row, const FChildAlertColumn& ChildAlert)
```

Лямбда AST · строки 238–243

```
237 Захват лямбды — [&Widget]
239 Вызывает Widgets::Private::UpdateWidget(Widget.Widget.Pin(), FText::GetEmpty(), false, ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Error)], ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Warning)], Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle)
```

<a id="sym-236400"></a>

## UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202::__anon4cec32480502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 249 · function

```
UAlertWidgetFactory::RegisterAlertQueries::__anon4cec32480202::__anon4cec32480502( ISubqueryContext& Context, RowHandle Row, const FAlertColumn& Alert, const FChildAlertColumn& ChildAlert)
```

Лямбда AST · строки 249–259

```
245 Захват лямбды — [&Widget]
250 Вызывает checkf( Alert.AlertType == FAlertColumnType::Warning || Alert.AlertType == FAlertColumnType::Error, TEXT("Alert column has unsupported type %i"), static_cast<int>(Alert.AlertType))
254 Вызывает Widgets::Private::UpdateWidget(Widget.Widget.Pin(), Alert.Message, Alert.AlertType == FAlertColumnType::Warning, ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Error)], ChildAlert.Counts[static_cast<size_t>(FAlertColumnType::Warning)], Context.HasColumn<FAlertActionColumn>() ? Row : InvalidRowHandle)
```

<a id="sym-236401"></a>

## UAlertWidgetFactory::RegisterAlertHeaderQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 271 · function

```
void UAlertWidgetFactory::RegisterAlertHeaderQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 271–327

```
273 Объявляет — using namespace UE::Editor::DataStorage::Columns;
274 Объявляет — using namespace UE::Editor::DataStorage::Queries;
276 Объявляет — QueryHandle AlertCount = DataStorage.RegisterQuery( Count() .Where() .Any<FAlertColumn>() .Compile());
282 Вызывает DataStorage.RegisterQuery( Select(TEXT("Update alert header"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncWidgets)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementSlateWidgetReferenceColumn& Widget) { FQueryResult Result = Context.RunSubquery(0); if (Result.Count > 0) { if (TSharedPtr<SWidget> WidgetPtr = Widget.Widget.Pin()) { static_cast<SImage*>(WidgetPtr.Get())->SetImage(FAppStyle::GetBrush("Icons.Warning.Solid")); Context.AddColumns<FAlertHeaderActiveWidgetTag>(Row); } } }) .Where() .All<FAlertHeaderWidgetTag>() .None<FAlertHeaderActiveWidgetTag>() .DependsOn() .SubQuery(AlertCount) .Compile())
305 Вызывает DataStorage.RegisterQuery( Select(TEXT("Update active alert header"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncWidgets)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, FTypedElementSlateWidgetReferenceColumn& Widget) { FQueryResult Result = Context.RunSubquery(0); if (Result.Count == 0) { if (TSharedPtr<SWidget> WidgetPtr = Widget.Widget.Pin()) { static_cast<SImage*>(WidgetPtr.Get())->SetImage(FAppStyle::GetBrush("Icons.Alert")); Context.RemoveColumns<FAlertHeaderActiveWidgetTag>(Row); } } } ) .Where() .All<FAlertHeaderWidgetTag, FAlertHeaderActiveWidgetTag>() .DependsOn() .SubQuery(AlertCount) .Compile())
```

<a id="sym-236402"></a>

## UAlertWidgetFactory::RegisterAlertHeaderQueries::__anon4cec32480602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 287 · function

```
UAlertWidgetFactory::RegisterAlertHeaderQueries::__anon4cec32480602(IQueryContext& Context, RowHandle Row, FTypedElementSlateWidgetReferenceColumn& Widget)
```

Лямбда AST · строки 287–297

```
286 Захват лямбды — []
288 Объявляет — FQueryResult Result = Context.RunSubquery(0);
289 Если (Result.Count > 0)
291   Если (TSharedPtr<SWidget> WidgetPtr = Widget.Widget.Pin())
293     Вызывает static_cast<SImage*>(WidgetPtr.Get())->SetImage(FAppStyle::GetBrush("Icons.Warning.Solid"))
294     Вызывает Context.AddColumns<FAlertHeaderActiveWidgetTag>(Row)
```

<a id="sym-236403"></a>

## UAlertWidgetFactory::RegisterAlertHeaderQueries::__anon4cec32480702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 310 · function

```
UAlertWidgetFactory::RegisterAlertHeaderQueries::__anon4cec32480702(IQueryContext& Context, RowHandle Row, FTypedElementSlateWidgetReferenceColumn& Widget)
```

Лямбда AST · строки 310–320

```
309 Захват лямбды — []
311 Объявляет — FQueryResult Result = Context.RunSubquery(0);
312 Если (Result.Count == 0)
314   Если (TSharedPtr<SWidget> WidgetPtr = Widget.Widget.Pin())
316     Вызывает static_cast<SImage*>(WidgetPtr.Get())->SetImage(FAppStyle::GetBrush("Icons.Alert"))
317     Вызывает Context.RemoveColumns<FAlertHeaderActiveWidgetTag>(Row)
```

<a id="sym-236404"></a>

## FAlertWidgetConstructor::FAlertWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 335 · function

```
FAlertWidgetConstructor::FAlertWidgetConstructor()
```

AST · строки 335–338

```
336 Инициализирует — : Super(StaticStruct())
337 Пустое тело функции.
```

<a id="sym-236405"></a>

## FAlertWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 340 · function

```
TSharedPtr<SWidget> FAlertWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 340–379

```
343 Возвращает SNew(SOverlay) +SOverlay::Slot() .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "FlatButton") .Text(FText::FromString(TEXT("X"))) // There needs to be at least some content otherwise nothing will show. .ForegroundColor(FLinearColor::Transparent) // Then the color needs to be cleared so the X doesn't show. .ContentPadding(FMargin(0.0f)) ] +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Alert.Solid")) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) ] +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Alert.Badge")) .DesiredSizeOverride(FVector2D(16.0f, 16.0f)) ] +SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Center) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", BadgeFontSize)) .ColorAndOpacity(FLinearColor::Black) .Margin(FMargin(BadgeHorizontalOffset, BadgeVerticalOffset)) ]
```

<a id="sym-236406"></a>

## FAlertWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 381 · function

```
TConstArrayView<const UScriptStruct * > FAlertWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 381–386

```
383 Объявляет — using namespace UE::Editor::DataStorage;
384 Объявляет — static TTypedElementColumnTypeList<FAlertWidgetTag> Columns;
385 Возвращает Columns
```

<a id="sym-236407"></a>

## FAlertWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 388 · function

```
bool FAlertWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 388–417

```
392 Объявляет — using namespace UE::Editor::DataStorage;
393 Объявляет — using namespace UE::Editor::DataStorage::Columns;
395 Объявляет — const FTypedElementRowReferenceColumn* RowReferenceColumn = DataStorage->GetColumn<FTypedElementRowReferenceColumn>(Row);
397 Если (!ensureMsgf(RowReferenceColumn, TEXT("The alert widget requires your widget to have a target row")))
399   Возвращает false
402 Объявляет — RowHandle TargetRow = RowReferenceColumn->Row;
403 Объявляет — const FAlertColumn* Alert = DataStorage->GetColumn<FAlertColumn>(TargetRow);
404 Объявляет — const FChildAlertColumn* ChildAlert = DataStorage->GetColumn<FChildAlertColumn>(TargetRow);
406 Объявляет — uint16 ErrorCount = ChildAlert ? ChildAlert->Counts[static_cast<size_t>(FAlertColumnType::Error)] : 0;
407 Объявляет — uint16 WarningCount = ChildAlert ? ChildAlert->Counts[static_cast<size_t>(FAlertColumnType::Warning)] : 0;
409 Вызывает Widgets::Private::UpdateWidget( Widget, Alert ? Alert->Message : FText::GetEmpty(), Alert ? (Alert->AlertType == FAlertColumnType::Warning) : false, ErrorCount, WarningCount, DataStorage->HasColumns<FAlertActionColumn>(TargetRow) ? TargetRow : InvalidRowHandle)
416 Возвращает true
```

<a id="sym-236408"></a>

## FAlertWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 419 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FAlertWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 419–429

```
424 Объявляет — using namespace UE::Editor::DataStorage;
425 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FAlertWidgetSorter>() })
```

<a id="sym-236409"></a>

## FAlertHeaderWidgetConstructor::FAlertHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 437 · function

```
FAlertHeaderWidgetConstructor::FAlertHeaderWidgetConstructor()
```

AST · строки 437–440

```
438 Инициализирует — : Super(StaticStruct())
439 Пустое тело функции.
```

<a id="sym-236410"></a>

## FAlertHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 442 · function

```
TSharedPtr<SWidget> FAlertHeaderWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 442–450

```
445 Возвращает SNew(SImage) .DesiredSizeOverride(FVector2D(16.f, 16.f)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Alert")) .ToolTipText(FText(LOCTEXT("AlertColumnHeader", "Alerts")))
```

<a id="sym-236411"></a>

## FAlertHeaderWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 452 · function

```
TConstArrayView<const UScriptStruct * > FAlertHeaderWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 452–457

```
454 Объявляет — using namespace UE::Editor::DataStorage;
455 Объявляет — static TTypedElementColumnTypeList<FAlertHeaderWidgetTag> Columns;
456 Возвращает Columns
```

<a id="sym-236412"></a>

## FAlertHeaderWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.cpp, строка 459 · function

```
bool FAlertHeaderWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

AST · строки 459–469

```
463 Вызывает DataStorage->AddColumn(Row, FHeaderWidgetSizeColumn { .ColumnSizeMode = EColumnSizeMode::Fixed, .Width = 24.0f })
468 Возвращает true
```

<a id="sym-236413"></a>

## UE::Editor::DataStorage::FAlertWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 19 · prototype

```
FText UE::Editor::DataStorage::FAlertWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236390)

<a id="sym-236414"></a>

## UE::Editor::DataStorage::FAlertWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 21 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FAlertWidgetSorter::CalculatePrefix(const FAlertColumn & Column,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236391)

<a id="sym-236415"></a>

## UAlertWidgetFactory::~UAlertWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 31 · prototype

```
UAlertWidgetFactory::~UAlertWidgetFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236416"></a>

## UAlertWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 33 · prototype

```
void UAlertWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236394)

<a id="sym-236417"></a>

## UAlertWidgetFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 35 · prototype

```
void UAlertWidgetFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236395)

<a id="sym-236418"></a>

## UAlertWidgetFactory::RegisterAlertQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 38 · prototype

```
void UAlertWidgetFactory::RegisterAlertQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236396)

<a id="sym-236419"></a>

## UAlertWidgetFactory::RegisterAlertHeaderQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 39 · prototype

```
void UAlertWidgetFactory::RegisterAlertHeaderQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236401)

<a id="sym-236420"></a>

## FAlertWidgetConstructor::FAlertWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 57 · prototype

```
FAlertWidgetConstructor::FAlertWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236404)

<a id="sym-236421"></a>

## FAlertWidgetConstructor::~FAlertWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 58 · prototype

```
FAlertWidgetConstructor::~FAlertWidgetConstructor()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236422"></a>

## FAlertWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 61 · prototype

```
TSharedPtr<SWidget> FAlertWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236405)

<a id="sym-236423"></a>

## FAlertWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 62 · prototype

```
TConstArrayView<const UScriptStruct * > FAlertWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236406)

<a id="sym-236424"></a>

## FAlertWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 63 · prototype

```
bool FAlertWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0237.md#sym-236407)

<a id="sym-236425"></a>

## FAlertWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 66 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FAlertWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236408)

<a id="sym-236426"></a>

## FAlertHeaderWidgetConstructor::FAlertHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 84 · prototype

```
FAlertHeaderWidgetConstructor::FAlertHeaderWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236409)

<a id="sym-236427"></a>

## FAlertHeaderWidgetConstructor::~FAlertHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 85 · prototype

```
FAlertHeaderWidgetConstructor::~FAlertHeaderWidgetConstructor()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236428"></a>

## FAlertHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 88 · prototype

```
TSharedPtr<SWidget> FAlertHeaderWidgetConstructor::CreateWidget(const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236410)

<a id="sym-236429"></a>

## FAlertHeaderWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 89 · prototype

```
TConstArrayView<const UScriptStruct * > FAlertHeaderWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236411)

<a id="sym-236430"></a>

## FAlertHeaderWidgetConstructor::FinalizeWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertWidget.h, строка 90 · prototype

```
bool FAlertHeaderWidgetConstructor::FinalizeWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle Row,const TSharedPtr<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0237.md#sym-236412)

<a id="sym-236431"></a>

## UE::Editor::DataStorage::Alerts::AddAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 21 · function

```
void UE::Editor::DataStorage::Alerts::AddAlert(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name,FText Message,Columns::FAlertColumnType Type,uint8 Priority,Columns::FAlertActionCallback Action,const FName & HierarchyName)
```

AST · строки 21–77

```
24 Объявляет — using namespace UE::Editor::DataStorage::Columns;
26 Если (!CVarEnableTedsAlerts.GetValueOnGameThread())
28   Завершает вызов без значения
32 Если (UTedsAlertsFactory* AlertsFactory = DataStorage.FindFactory<UTedsAlertsFactory>())
35   Вызывает RemoveAlert(DataStorage, TargetRow, Name)
38   Если (!DataStorage.HasColumns<FAlertColumn>(TargetRow))
40     Вызывает DataStorage.AddColumn<FAlertColumn>(TargetRow)
43   Объявляет — FHierarchyHandle HierarchyHandle = DataStorage.FindHierarchyByName(HierarchyName);
45   Если (DataStorage.IsValidHierarchyHandle(HierarchyHandle))
47     Вызывает checkf(DataStorage.GetParentChangedColumnType(HierarchyHandle), TEXT("Alerts with hierarchies require a parent changed column to properly detect changes. This can be specified on hierarchy registration."))
50     Вызывает AlertsFactory->RegisterAlertHierarchy(DataStorage, HierarchyName)
53   Вызывает DataStorage.AddRow(AlertsFactory->GetUnsortedAlertChainTable(), [&DataStorage, TargetRow, Name, Message = MoveTemp(Message), Type, Priority, Action = MoveTemp(Action), HierarchyHandle] (RowHandle Row) mutable { DataStorage.AddColumn(Row, FAlertColumn { .Message = MoveTemp(Message), .NextAlert = TargetRow, .Name = Name, .AlertType = Type, .Priority = Priority }); DataStorage.AddColumn(Row, FAlertHierarchyColumn{.HierarchyHandle = HierarchyHandle}); if (Action) { DataStorage.AddColumn(Row, FAlertActionColumn { .Action = MoveTemp(Action) }); } })
```

<a id="sym-236432"></a>

## UE::Editor::DataStorage::Alerts::AddAlert::__anon0ce8b1370102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 56 · function

```
UE::Editor::DataStorage::Alerts::AddAlert::__anon0ce8b1370102(RowHandle Row)
```

Лямбда AST · строки 56–75

```
54 Захват лямбды — [&DataStorage, TargetRow, Name, Message = MoveTemp(Message), Type, Priority, Action = MoveTemp(Action), HierarchyHandle]
57 Вызывает DataStorage.AddColumn(Row, FAlertColumn { .Message = MoveTemp(Message), .NextAlert = TargetRow, .Name = Name, .AlertType = Type, .Priority = Priority })
66 Вызывает DataStorage.AddColumn(Row, FAlertHierarchyColumn{.HierarchyHandle = HierarchyHandle})
68 Если (Action)
70   Вызывает DataStorage.AddColumn(Row, FAlertActionColumn { .Action = MoveTemp(Action) })
```

<a id="sym-236433"></a>

## UE::Editor::DataStorage::Alerts::AddAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 79 · function

```
void UE::Editor::DataStorage::Alerts::AddAlert(IQueryContext & Context,RowHandle TargetRow,const FName & Name,FText Message,Columns::FAlertColumnType Type,uint8 Priority,Columns::FAlertActionCallback Action,const FName & HierarchyName)
```

AST · строки 79–91

```
82 Объявляет — using namespace UE::Editor::DataStorage;
84 Вызывает Context.PushCommand([TargetRow, Name, Message = MoveTemp(Message), Type, Priority, Action = MoveTemp(Action), HierarchyName]() mutable { if (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)) { AddAlert(*DataStorage, TargetRow, Name, MoveTemp(Message), Type, Priority, MoveTemp(Action), HierarchyName); } })
```

<a id="sym-236434"></a>

## UE::Editor::DataStorage::Alerts::AddAlert::__anon0ce8b1370202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 85 · function

```
UE::Editor::DataStorage::Alerts::AddAlert::__anon0ce8b1370202()
```

Лямбда AST · строки 85–90

```
84 Захват лямбды — [TargetRow, Name, Message = MoveTemp(Message), Type, Priority, Action = MoveTemp(Action), HierarchyName]
86 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
88   Вызывает AddAlert(*DataStorage, TargetRow, Name, MoveTemp(Message), Type, Priority, MoveTemp(Action), HierarchyName)
```

<a id="sym-236435"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 93 · function

```
void UE::Editor::DataStorage::Alerts::UpdateAlertText(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name,FText Message)
```

AST · строки 93–109

```
95 Объявляет — using namespace UE::Editor::DataStorage::Columns;
97 Объявляет — FAlertColumn* Alert = DataStorage.GetColumn<FAlertColumn>(TargetRow);
98 Цикл с условием — while (Alert)
100   Если (Alert->Name == Name)
102     Записывает в Alert->Message значение MoveTemp(Message)
103     Вызывает DataStorage.AddColumns<FTypedElementSyncBackToWorldTag>(TargetRow)
104     Завершает вызов без значения
106   Записывает в TargetRow значение Alert->NextAlert
107   Записывает в Alert значение DataStorage.GetColumn<FAlertColumn>(TargetRow)
```

<a id="sym-236436"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 111 · function

```
void UE::Editor::DataStorage::Alerts::UpdateAlertText(IQueryContext & Context,RowHandle TargetRow,const FName & Name,FText Message)
```

AST · строки 111–120

```
113 Вызывает Context.PushCommand([TargetRow, Name, Message = MoveTemp(Message)]() mutable { if (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)) { UpdateAlertText(*DataStorage, TargetRow, Name, MoveTemp(Message)); } })
```

<a id="sym-236437"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertText::__anon0ce8b1370302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 114 · function

```
UE::Editor::DataStorage::Alerts::UpdateAlertText::__anon0ce8b1370302()
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — [TargetRow, Name, Message = MoveTemp(Message)]
115 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
117   Вызывает UpdateAlertText(*DataStorage, TargetRow, Name, MoveTemp(Message))
```

<a id="sym-236438"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertAction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 122 · function

```
void UE::Editor::DataStorage::Alerts::UpdateAlertAction(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name,Columns::FAlertActionCallback Action)
```

AST · строки 122–153

```
125 Объявляет — using namespace UE::Editor::DataStorage::Columns;
127 Объявляет — FAlertColumn* Alert = DataStorage.GetColumn<FAlertColumn>(TargetRow);
128 Цикл с условием — while (Alert)
130   Если (Alert->Name == Name)
132     Если (Action)
134       Если (FAlertActionColumn* StoredAction = DataStorage.GetColumn<FAlertActionColumn>(TargetRow))
136         Записывает в StoredAction->Action значение MoveTemp(Action)
138       Иначе
140         Вызывает DataStorage.AddColumn(TargetRow, FAlertActionColumn{ .Action = MoveTemp(Action) })
143     Иначе
145       Вызывает DataStorage.RemoveColumn<FAlertActionColumn>(TargetRow)
147     Вызывает DataStorage.AddColumns<FTypedElementSyncBackToWorldTag>(TargetRow)
148     Завершает вызов без значения
150   Записывает в TargetRow значение Alert->NextAlert
151   Записывает в Alert значение DataStorage.GetColumn<FAlertColumn>(TargetRow)
```

<a id="sym-236439"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertAction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 155 · function

```
void UE::Editor::DataStorage::Alerts::UpdateAlertAction(IQueryContext & Context,RowHandle TargetRow,const FName & Name,Columns::FAlertActionCallback Action)
```

AST · строки 155–164

```
157 Вызывает Context.PushCommand([TargetRow, Name, Action = MoveTemp(Action)]() mutable { if (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)) { UpdateAlertAction(*DataStorage, TargetRow, Name, MoveTemp(Action)); } })
```

<a id="sym-236440"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertAction::__anon0ce8b1370402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 158 · function

```
UE::Editor::DataStorage::Alerts::UpdateAlertAction::__anon0ce8b1370402()
```

Лямбда AST · строки 158–163

```
157 Захват лямбды — [TargetRow, Name, Action = MoveTemp(Action)]
159 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
161   Вызывает UpdateAlertAction(*DataStorage, TargetRow, Name, MoveTemp(Action))
```

<a id="sym-236441"></a>

## UE::Editor::DataStorage::Alerts::RemoveAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 166 · function

```
void UE::Editor::DataStorage::Alerts::RemoveAlert(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name)
```

AST · строки 166–250

```
168 Объявляет — using namespace UE::Editor::DataStorage::Columns;
169 Объявляет — using namespace UE::Editor::DataStorage::Queries;
171 Объявляет — FAlertColumn* PreviousAlert = DataStorage.GetColumn<FAlertColumn>(TargetRow);
172 Объявляет — FAlertColumn* Alert = nullptr;
175 Если (PreviousAlert)
178   Если (PreviousAlert->Name == Name)
180     Записывает в Alert значение DataStorage.GetColumn<FAlertColumn>(PreviousAlert->NextAlert)
181     Если (Alert)
184       Объявляет — RowHandle NextAlert = PreviousAlert->NextAlert;
185       Записывает в *PreviousAlert значение MoveTemp(*Alert)
187       Объявляет — FAlertActionColumn* Action = DataStorage.GetColumn<FAlertActionColumn>(PreviousAlert->NextAlert);
188       Если (Action)
190         Если (FAlertActionColumn* PreviousAction = DataStorage.GetColumn<FAlertActionColumn>(TargetRow))
192           Записывает в *PreviousAction значение MoveTemp(*Action)
194         Иначе
196           Вызывает DataStorage.AddColumn(TargetRow, MoveTemp(*Action))
200       Иначе
202         Вызывает DataStorage.RemoveColumn<FAlertActionColumn>(TargetRow)
205       Вызывает DataStorage.RemoveRow(NextAlert)
207     Иначе
210       Вызывает DataStorage.RemoveColumn<FAlertColumn>(TargetRow)
211       Вызывает DataStorage.RemoveColumn<FAlertActionColumn>(TargetRow)
213     Вызывает DataStorage.AddColumns<FTypedElementSyncBackToWorldTag>(TargetRow)
214     Завершает вызов без значения
218   Записывает в Alert значение DataStorage.GetColumn<FAlertColumn>(PreviousAlert->NextAlert)
219   Цикл с условием — while (Alert)
221     Если (Alert->Name == Name)
223       Объявляет — RowHandle CurrentRow = PreviousAlert->NextAlert;
224       Записывает в PreviousAlert->NextAlert значение Alert->NextAlert
225       Вызывает DataStorage.RemoveRow(CurrentRow)
226       Завершает вызов без значения
228     Записывает в PreviousAlert значение Alert
229     Записывает в Alert значение DataStorage.GetColumn<FAlertColumn>(PreviousAlert->NextAlert)
234 Если (const UTedsAlertsFactory* AlertsFactory = DataStorage.FindFactory<UTedsAlertsFactory>())
236   Объявляет — TArray<RowHandle> RemoveRows;
237   Вызывает DataStorage.RunQuery(AlertsFactory->GetUnsortedAlertChainTable(), CreateDirectQueryCallbackBinding( [&Name, &RemoveRows](RowHandle Row, const FAlertColumn& Alert) { if (Alert.Name == Name) { RemoveRows.Add(Row); } }))
245   Перебор — for (RowHandle Row : RemoveRows)
247     Вызывает DataStorage.RemoveRow(Row)
```

<a id="sym-236442"></a>

## UE::Editor::DataStorage::Alerts::RemoveAlert::__anon0ce8b1370502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 239 · function

```
UE::Editor::DataStorage::Alerts::RemoveAlert::__anon0ce8b1370502(RowHandle Row, const FAlertColumn& Alert)
```

Лямбда AST · строки 239–244

```
238 Захват лямбды — [&Name, &RemoveRows]
240 Если (Alert.Name == Name)
242   Вызывает RemoveRows.Add(Row)
```

<a id="sym-236443"></a>

## UE::Editor::DataStorage::Alerts::RemoveAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 252 · function

```
void UE::Editor::DataStorage::Alerts::RemoveAlert(IQueryContext & Context,RowHandle TargetRow,const FName & Name)
```

AST · строки 252–263

```
254 Объявляет — using namespace UE::Editor::DataStorage;
256 Вызывает Context.PushCommand([TargetRow, Name]() mutable { if (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName)) { RemoveAlert(*DataStorage, TargetRow, Name); } })
```

<a id="sym-236444"></a>

## UE::Editor::DataStorage::Alerts::RemoveAlert::__anon0ce8b1370602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlerts.cpp, строка 257 · function

```
UE::Editor::DataStorage::Alerts::RemoveAlert::__anon0ce8b1370602()
```

Лямбда AST · строки 257–262

```
256 Захват лямбды — [TargetRow, Name]
258 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
260   Вызывает RemoveAlert(*DataStorage, TargetRow, Name)
```

<a id="sym-236445"></a>

## __anonea77ac490102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 18 · function

```
__anonea77ac490102()
```

Лямбда AST · строки 18–63

```
17 Захват лямбды — []
19 Объявляет — using namespace UE::Editor::DataStorage::Columns;
20 Объявляет — using namespace UE::Editor::DataStorage::Queries;
22 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.AddRandomAlertToSelectedRows)
24 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
26   Объявляет — static uint32 Count = 0;
27   Объявляет — static FName TestMessageName = FName("Test message");
28   Объявляет — static QueryHandle Query = [DataStorage] { return DataStorage->RegisterQuery( Select() .Where() .All<FTypedElementSelectionColumn>() .Compile()); }();
37   Объявляет — TArray<RowHandle> Rows;
38   Вызывает DataStorage->RunQuery(Query, CreateDirectQueryCallbackBinding( [&Rows](IDirectQueryContext& Context, RowHandle Row) { Rows.Add(Row); }))
43   Перебор — for (RowHandle Row : Rows)
45     Объявляет — uint8 Priority = static_cast<uint8>(FMath::RandRange(0, 255));
46     Объявляет — int32 Config = FMath::RandRange(0, 4);
47     Объявляет — FString Message = FString::Printf(TEXT("Test alert %u has priority %u"), Count++, Priority);
48     Объявляет — FAlertColumnType Type = (Config & 0x1) ? FAlertColumnType::Error : FAlertColumnType::Warning;
49     Объявляет — TFunction<void(RowHandle)> Action;
50     Если ((Config >> 1) & 0x1)
52       Записывает в Action значение [Message](RowHandle) { FPlatformMisc::MessageBoxExt( EAppMsgType::Ok, *FString::Printf(TEXT("Example of an alert action for message: \n`%s`"), *Message), TEXT("TEDS.Debug.AddRandomAlertToSelectedRows")); }
60     Вызывает Alerts::AddAlert(*DataStorage, Row, TestMessageName, FText::FromString(MoveTemp(Message)), Type, Priority, MoveTemp(Action))
```

<a id="sym-236446"></a>

## __anonea77ac490102::__anonea77ac490202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 29 · function

```
__anonea77ac490102::__anonea77ac490202
```

Лямбда AST · строки 29–35

```
28 Захват лямбды — [DataStorage]
30 Возвращает DataStorage->RegisterQuery( Select() .Where() .All<FTypedElementSelectionColumn>() .Compile())
```

<a id="sym-236447"></a>

## __anonea77ac490102::__anonea77ac490302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 40 · function

```
__anonea77ac490102::__anonea77ac490302(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 40–42

```
39 Захват лямбды — [&Rows]
41 Вызывает Rows.Add(Row)
```

<a id="sym-236448"></a>

## __anonea77ac490102::__anonea77ac490402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 53 · function

```
__anonea77ac490102::__anonea77ac490402(RowHandle)
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — [Message]
54 Вызывает FPlatformMisc::MessageBoxExt( EAppMsgType::Ok, *FString::Printf(TEXT("Example of an alert action for message: \n`%s`"), *Message), TEXT("TEDS.Debug.AddRandomAlertToSelectedRows"))
```

<a id="sym-236449"></a>

## __anonea77ac490502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 71 · function

```
__anonea77ac490502()
```

Лямбда AST · строки 71–99

```
70 Захват лямбды — []
72 Объявляет — using namespace UE::Editor::DataStorage::Columns;
73 Объявляет — using namespace UE::Editor::DataStorage::Queries;
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.ClearSelectedAlerts)
76 Объявляет — static FName TestMessageName = FName("Test message");
78 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
80   Объявляет — static QueryHandle AlertQuery = [DataStorage] { return DataStorage->RegisterQuery( Select() .Where() .All<FAlertColumn, FTypedElementSelectionColumn>() .Compile()); }();
88   Объявляет — TArray<RowHandle> Rows;
89   Вызывает DataStorage->RunQuery(AlertQuery, CreateDirectQueryCallbackBinding( [&Rows](IDirectQueryContext& Context, RowHandle Row) { Rows.Add(Row); }))
94   Перебор — for (RowHandle Row : Rows)
96     Вызывает Alerts::RemoveAlert(*DataStorage, Row, TestMessageName)
```

<a id="sym-236450"></a>

## __anonea77ac490502::__anonea77ac490602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 81 · function

```
__anonea77ac490502::__anonea77ac490602
```

Лямбда AST · строки 81–87

```
80 Захват лямбды — [DataStorage]
82 Возвращает DataStorage->RegisterQuery( Select() .Where() .All<FAlertColumn, FTypedElementSelectionColumn>() .Compile())
```

<a id="sym-236451"></a>

## __anonea77ac490502::__anonea77ac490702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 91 · function

```
__anonea77ac490502::__anonea77ac490702(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&Rows]
92 Вызывает Rows.Add(Row)
```

<a id="sym-236452"></a>

## __anonea77ac490802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 107 · function

```
__anonea77ac490802()
```

Лямбда AST · строки 107–162

```
106 Захват лямбды — []
108 Объявляет — using namespace UE::Editor::DataStorage::Columns;
109 Объявляет — using namespace UE::Editor::DataStorage::Queries;
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.Debug.ClearAllAlertInfo)
113 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
117   Объявляет — static QueryHandle AlertInfoQuery = [DataStorage] { return DataStorage->RegisterQuery( Select() .Where() .Any<FAlertColumn, FChildAlertColumn>() .Compile()); }();
125   Объявляет — TArray<RowHandle> Rows;
126   Вызывает DataStorage->RunQuery(AlertInfoQuery, CreateDirectQueryCallbackBinding( [&Rows](IDirectQueryContext& Context, RowHandle Row) { Rows.Add(Row); }))
131   Перебор — for (RowHandle Row : Rows)
133     Вызывает DataStorage->RemoveColumn<FAlertColumn>(Row)
134     Вызывает DataStorage->RemoveColumn<FChildAlertColumn>(Row)
135     Вызывает DataStorage->RemoveColumn<FAlertActionColumn>(Row)
136     Вызывает DataStorage->AddColumn<FTypedElementSyncBackToWorldTag>(Row)
142   Объявляет — static QueryHandle AlertChainQuery = [DataStorage] { return DataStorage->RegisterQuery( Select() .Where() .Any<FAlertChainTag>() .Compile()); }();
150   Объявляет — TArray<RowHandle> Rows;
151   Вызывает DataStorage->RunQuery(AlertChainQuery, CreateDirectQueryCallbackBinding( [&Rows](IDirectQueryContext& Context, RowHandle Row) { Rows.Add(Row); }))
156   Перебор — for (RowHandle Row : Rows)
158     Вызывает DataStorage->RemoveRow(Row)
```

<a id="sym-236453"></a>

## __anonea77ac490802::__anonea77ac490902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 118 · function

```
__anonea77ac490802::__anonea77ac490902
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — [DataStorage]
119 Возвращает DataStorage->RegisterQuery( Select() .Where() .Any<FAlertColumn, FChildAlertColumn>() .Compile())
```

<a id="sym-236454"></a>

## __anonea77ac490802::__anonea77ac490a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 128 · function

```
__anonea77ac490802::__anonea77ac490a02(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [&Rows]
129 Вызывает Rows.Add(Row)
```

<a id="sym-236455"></a>

## __anonea77ac490802::__anonea77ac490b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 143 · function

```
__anonea77ac490802::__anonea77ac490b02
```

Лямбда AST · строки 143–149

```
142 Захват лямбды — [DataStorage]
144 Возвращает DataStorage->RegisterQuery( Select() .Where() .Any<FAlertChainTag>() .Compile())
```

<a id="sym-236456"></a>

## __anonea77ac490802::__anonea77ac490c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsCommands.cpp, строка 153 · function

```
__anonea77ac490802::__anonea77ac490c02(IDirectQueryContext& Context, RowHandle Row)
```

Лямбда AST · строки 153–155

```
152 Захват лямбды — [&Rows]
154 Вызывает Rows.Add(Row)
```

<a id="sym-236457"></a>

## UTedsAlertsFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 16 · function

```
void UTedsAlertsFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 16–23

```
18 Объявляет — using namespace UE::Editor::DataStorage;
20 Записывает в ChainTable значение DataStorage.RegisterTable<FTedsAlertColumn, FTedsAlertChainTag>(AlertChainTableName)
21 Записывает в UnsortedChainTable значение DataStorage.RegisterTable<FTedsUnsortedAlertChainTag>(UnsortedAlertChainTableName, FTableRegistrationOptions{.SourceTable = ChainTable})
```

<a id="sym-236458"></a>

## UTedsAlertsFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 25 · function

```
void UTedsAlertsFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 25–30

```
27 Вызывает RegisterSubQueries(DataStorage)
28 Вызывает RegisterSortUnsortedAlertsQuery(DataStorage)
29 Вызывает RegisterOnRemoveQueries(DataStorage)
```

<a id="sym-236459"></a>

## UTedsAlertsFactory::GetAlertChainTable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 32 · function

```
UE::Editor::DataStorage::TableHandle UTedsAlertsFactory::GetAlertChainTable() const
```

AST · строки 32–35

```
34 Возвращает ChainTable
```

<a id="sym-236460"></a>

## UTedsAlertsFactory::GetUnsortedAlertChainTable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 37 · function

```
UE::Editor::DataStorage::TableHandle UTedsAlertsFactory::GetUnsortedAlertChainTable() const
```

AST · строки 37–40

```
39 Возвращает UnsortedChainTable
```

<a id="sym-236461"></a>

## UTedsAlertsFactory::GetSortedAlertsQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 42 · function

```
UE::Editor::DataStorage::QueryHandle UTedsAlertsFactory::GetSortedAlertsQuery() const
```

AST · строки 42–45

```
44 Возвращает SortedAlertsQuery
```

<a id="sym-236462"></a>

## UTedsAlertsFactory::GetUnsortedAlertsQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 47 · function

```
UE::Editor::DataStorage::QueryHandle UTedsAlertsFactory::GetUnsortedAlertsQuery() const
```

AST · строки 47–50

```
49 Возвращает UnsortedAlertsQuery
```

<a id="sym-236463"></a>

## UTedsAlertsFactory::RegisterAlertHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 52 · function

```
void UTedsAlertsFactory::RegisterAlertHierarchy(UE::Editor::DataStorage::ICoreProvider & DataStorage,const FName & InHierarchyName)
```

AST · строки 52–74

```
54 Объявляет — using namespace UE::Editor::DataStorage;
55 Объявляет — FHierarchyHandle HierarchyHandle = DataStorage.FindHierarchyByName(InHierarchyName);
57 Если (!DataStorage.IsValidHierarchyHandle(HierarchyHandle) || HierarchyConditions.Contains(InHierarchyName))
59   Завершает вызов без значения
62 Объявляет — TUniquePtr<FAlertHierarchyConditions> Conditions = MakeUnique<FAlertHierarchyConditions>();
63 Записывает в Conditions->AlertPropagationStartConditionName значение FName(FString::Printf(TEXT("Alerts_%s"), *InHierarchyName.ToString()))
64 Записывает в Conditions->AlertPropagationConditionName значение FName(FString::Printf(TEXT("AlertsPropagation_%s"), *InHierarchyName.ToString()))
65 Записывает в Conditions->AlertPropagationFinishedConditionName значение FName(FString::Printf(TEXT("AlertsPropagationFinished_%s"), *InHierarchyName.ToString()))
66 Вызывает AllAlertPropagationStartConditionNames.Add(Conditions->AlertPropagationStartConditionName)
68 Вызывает RegisterOnAddHierarchyQueries(DataStorage, HierarchyHandle, Conditions->AlertPropagationStartConditionName)
69 Вызывает RegisterOnRemoveHierarchyQueries(DataStorage, HierarchyHandle, Conditions->AlertPropagationStartConditionName)
70 Вызывает RegisterParentUpdatesHierarchyQueries(DataStorage, HierarchyHandle, Conditions->AlertPropagationStartConditionName)
71 Вызывает RegisterChildAlertHierarchyUpdatesQueries(DataStorage, InHierarchyName, HierarchyHandle, Conditions.Get())
73 Вызывает HierarchyConditions.Add(InHierarchyName, MoveTemp(Conditions))
```

<a id="sym-236464"></a>

## UTedsAlertsFactory::RegisterSubQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 76 · function

```
void UTedsAlertsFactory::RegisterSubQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 76–108

```
78 Объявляет — using namespace UE::Editor::DataStorage::Queries;
80 Записывает в SortedAlertsQuery значение DataStorage.RegisterQuery( Select() .ReadWrite<FTedsAlertColumn>() .Where() .None<FTedsUnsortedAlertChainTag>() .Compile())
87 Записывает в UnsortedAlertsQuery значение DataStorage.RegisterQuery( Select() .ReadWrite<FTedsAlertColumn>() .Where() .All<FTedsUnsortedAlertChainTag>() .Compile())
94 Записывает в AlertActionQuery значение DataStorage.RegisterQuery( Select() .ReadWrite<FTedsAlertActionColumn>() .Compile())
99 Записывает в AlertHierarchyQuery значение DataStorage.RegisterQuery( Select() .ReadWrite<FTedsAlertHierarchyColumn>() .Compile())
104 Записывает в ChildAlertColumnReadWriteQuery значение DataStorage.RegisterQuery( Select() .ReadWrite<FTedsChildAlertColumn>() .Compile())
```

<a id="sym-236465"></a>

## UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 110 · function

```
void UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 110–183

```
112 Объявляет — using namespace UE::Editor::DataStorage::Queries;
114 Объявляет — constexpr int32 AlertActionQueryIndex = 1;
115 Объявляет — constexpr int32 AlertHierarchyQueryIndex = 2;
117 Вызывает DataStorage.RegisterQuery( Select("Sort unsorted alerts", FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)), [AllConditions = &AllAlertPropagationStartConditionNames](IQueryContext& NewAlertContext, RowHandle NewAlertRow, FTedsAlertColumn& NewAlert) { RowHandle NextRow = NewAlert.NextAlert; while (NewAlertContext.IsRowAssigned(NextRow)) { // Walk the chain and add link at the appropriate spot. This can include the row with the active alert. NewAlertContext.RunSubquery(0, NextRow, CreateSubqueryCallbackBinding([NewAlertRow, &NewAlert, &NewAlertContext, &NextRow, AllConditions] (ISubqueryContext& Context, RowHandle TargetRow, FTedsAlertColumn& TargetAlert) { if (NewAlert.AlertType > TargetAlert.AlertType || (NewAlert.AlertType == TargetAlert.AlertType && NewAlert.Priority >= TargetAlert.Priority)) { // if the row is not the active alert, then simply link up. // Note that "NextAlert" at this point still contains the row that has the active alert. if (NewAlert.NextAlert == TargetRow) { if (TargetAlert.Message.IsEmpty()) { // This is a placeholder so override it. AssignAlert(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex); } else { // The active alert needs to be replaced so swap the active alert with the new alert. SwapAlerts(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex); } // (Re)calculate child alerts for all registered hierarchies. for (const FName& ConditionName : *AllConditions) { Context.ActivateQueries(ConditionName); } } else { // Found a spot in the chain. To avoid having to track the previous entry, just swap the // alert at that spot with the new one and chain them up. SwapAlerts(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex); } NextRow = InvalidRowHandle; } else { if (TargetAlert.NextAlert == InvalidRowHandle) { // End of the chain so append at the end. AppendAlert(TargetAlert, NewAlertContext, NewAlertRow, NewAlert); NextRow = InvalidRowHandle; } else { // Go to the next row in the chain to check that one. NextRow = TargetAlert.NextAlert; } } })); } }) .Where() .Any<FTedsUnsortedAlertChainTag>() .DependsOn() .SubQuery(SortedAlertsQuery) .SubQuery(AlertActionQuery) .SubQuery(AlertHierarchyQuery) .Compile())
```

<a id="sym-236466"></a>

## UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery::__anon70a2b16f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 120 · function

```
UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery::__anon70a2b16f0102(IQueryContext& NewAlertContext, RowHandle NewAlertRow, FTedsAlertColumn& NewAlert)
```

Лямбда AST · строки 120–175

```
119 Захват лямбды — [AllConditions = &AllAlertPropagationStartConditionNames]
121 Объявляет — RowHandle NextRow = NewAlert.NextAlert;
122 Цикл с условием — while (NewAlertContext.IsRowAssigned(NextRow))
125   Вызывает NewAlertContext.RunSubquery(0, NextRow, CreateSubqueryCallbackBinding([NewAlertRow, &NewAlert, &NewAlertContext, &NextRow, AllConditions] (ISubqueryContext& Context, RowHandle TargetRow, FTedsAlertColumn& TargetAlert) { if (NewAlert.AlertType > TargetAlert.AlertType || (NewAlert.AlertType == TargetAlert.AlertType && NewAlert.Priority >= TargetAlert.Priority)) { // if the row is not the active alert, then simply link up. // Note that "NextAlert" at this point still contains the row that has the active alert. if (NewAlert.NextAlert == TargetRow) { if (TargetAlert.Message.IsEmpty()) { // This is a placeholder so override it. AssignAlert(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex); } else { // The active alert needs to be replaced so swap the active alert with the new alert. SwapAlerts(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex); } // (Re)calculate child alerts for all registered hierarchies. for (const FName& ConditionName : *AllConditions) { Context.ActivateQueries(ConditionName); } } else { // Found a spot in the chain. To avoid having to track the previous entry, just swap the // alert at that spot with the new one and chain them up. SwapAlerts(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex); } NextRow = InvalidRowHandle; } else { if (TargetAlert.NextAlert == InvalidRowHandle) { // End of the chain so append at the end. AppendAlert(TargetAlert, NewAlertContext, NewAlertRow, NewAlert); NextRow = InvalidRowHandle; } else { // Go to the next row in the chain to check that one. NextRow = TargetAlert.NextAlert; } } }))
```

<a id="sym-236467"></a>

## UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery::__anon70a2b16f0102::__anon70a2b16f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 127 · function

```
UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery::__anon70a2b16f0102::__anon70a2b16f0202(ISubqueryContext& Context, RowHandle TargetRow, FTedsAlertColumn& TargetAlert)
```

Лямбда AST · строки 127–173

```
125 Захват лямбды — [NewAlertRow, &NewAlert, &NewAlertContext, &NextRow, AllConditions]
128 Если (NewAlert.AlertType > TargetAlert.AlertType || (NewAlert.AlertType == TargetAlert.AlertType && NewAlert.Priority >= TargetAlert.Priority))
133   Если (NewAlert.NextAlert == TargetRow)
135     Если (TargetAlert.Message.IsEmpty())
138       Вызывает AssignAlert(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex)
140     Иначе
143       Вызывает SwapAlerts(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex)
146     Перебор — for (const FName& ConditionName : *AllConditions)
148       Вызывает Context.ActivateQueries(ConditionName)
151   Иначе
155     Вызывает SwapAlerts(Context, TargetRow, TargetAlert, NewAlertContext, NewAlertRow, NewAlert, AlertActionQueryIndex, AlertHierarchyQueryIndex)
157   Записывает в NextRow значение InvalidRowHandle
159 Иначе
161   Если (TargetAlert.NextAlert == InvalidRowHandle)
164     Вызывает AppendAlert(TargetAlert, NewAlertContext, NewAlertRow, NewAlert)
165     Записывает в NextRow значение InvalidRowHandle
167   Иначе
170     Записывает в NextRow значение TargetAlert.NextAlert
```

<a id="sym-236468"></a>

## UTedsAlertsFactory::RegisterOnRemoveQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 185 · function

```
void UTedsAlertsFactory::RegisterOnRemoveQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 185–232

```
187 Объявляет — using namespace UE::Editor::DataStorage::Queries;
190 Вызывает DataStorage.RegisterQuery( Select("Remove active alert", FObserver::OnRemove<FTedsAlertColumn>(), [AllConditions = &AllAlertPropagationStartConditionNames](IQueryContext& Context, RowHandle Row, const FTedsAlertColumn& Alert) { // Delete all entries in the alert chain. RowHandle NextRow = Alert.NextAlert; while (Context.RunSubquery(0, NextRow, CreateSubqueryCallbackBinding( [&NextRow](ISubqueryContext& Context, RowHandle Row, FTedsAlertColumn& Alert) { NextRow = Alert.NextAlert; Context.RemoveRow(Row); })).Count > 0); // Remove any alerts that haven't been processed yet. // Also check NextAlert == Row to avoid removing unsorted entries that share the same // name but target a different row (e.g. when multiple rows use the same alert name). Context.RunSubquery(1, CreateSubqueryCallbackBinding( [&Alert, Row](ISubqueryContext& Context, RowHandle PendingAlertRow, FTedsAlertColumn& PendingAlert) { if (Alert.Name == PendingAlert.Name && PendingAlert.NextAlert == Row) { Context.RemoveRow(PendingAlertRow); } })); // FTedsChildAlertColumn is added to leaf alert rows by "Add missing child alerts"; // clean it up here alongside the other associated columns. Context.RemoveColumns<FTedsAlertHierarchyColumn, FTedsAlertActionColumn, FTedsChildAlertColumn>(Row); // Update any alert parents in all registered hierarchies. for (const FName& ConditionName : *AllConditions) { Context.ActivateQueries(ConditionName); } }) .Where() .None<FTedsAlertChainTag>() .DependsOn() .SubQuery(SortedAlertsQuery) .SubQuery(UnsortedAlertsQuery) .Compile())
```

<a id="sym-236469"></a>

## UTedsAlertsFactory::RegisterOnRemoveQueries::__anon70a2b16f0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 193 · function

```
UTedsAlertsFactory::RegisterOnRemoveQueries::__anon70a2b16f0302(IQueryContext& Context, RowHandle Row, const FTedsAlertColumn& Alert)
```

Лямбда AST · строки 193–225

```
192 Захват лямбды — [AllConditions = &AllAlertPropagationStartConditionNames]
195 Объявляет — RowHandle NextRow = Alert.NextAlert;
196 Цикл с условием — while (Context.RunSubquery(0, NextRow, CreateSubqueryCallbackBinding( [&NextRow](ISubqueryContext& Context, RowHandle Row, FTedsAlertColumn& Alert) { NextRow = Alert.NextAlert; Context.RemoveRow(Row); })).Count > 0)
201   Операция — ;
207 Вызывает Context.RunSubquery(1, CreateSubqueryCallbackBinding( [&Alert, Row](ISubqueryContext& Context, RowHandle PendingAlertRow, FTedsAlertColumn& PendingAlert) { if (Alert.Name == PendingAlert.Name && PendingAlert.NextAlert == Row) { Context.RemoveRow(PendingAlertRow); } }))
218 Вызывает Context.RemoveColumns<FTedsAlertHierarchyColumn, FTedsAlertActionColumn, FTedsChildAlertColumn>(Row)
221 Перебор — for (const FName& ConditionName : *AllConditions)
223   Вызывает Context.ActivateQueries(ConditionName)
```

<a id="sym-236470"></a>

## UTedsAlertsFactory::RegisterOnRemoveQueries::__anon70a2b16f0302::__anon70a2b16f0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 198 · function

```
UTedsAlertsFactory::RegisterOnRemoveQueries::__anon70a2b16f0302::__anon70a2b16f0402(ISubqueryContext& Context, RowHandle Row, FTedsAlertColumn& Alert)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [&NextRow]
199 Записывает в NextRow значение Alert.NextAlert
200 Вызывает Context.RemoveRow(Row)
```

<a id="sym-236471"></a>

## UTedsAlertsFactory::RegisterOnRemoveQueries::__anon70a2b16f0302::__anon70a2b16f0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 209 · function

```
UTedsAlertsFactory::RegisterOnRemoveQueries::__anon70a2b16f0302::__anon70a2b16f0502(ISubqueryContext& Context, RowHandle PendingAlertRow, FTedsAlertColumn& PendingAlert)
```

Лямбда AST · строки 209–214

```
208 Захват лямбды — [&Alert, Row]
210 Если (Alert.Name == PendingAlert.Name && PendingAlert.NextAlert == Row)
212   Вызывает Context.RemoveRow(PendingAlertRow)
```

<a id="sym-236472"></a>

## UTedsAlertsFactory::RegisterOnAddHierarchyQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 236 · function

```
void UTedsAlertsFactory::RegisterOnAddHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,const FName & InAlertPropagationStartConditionName)
```

AST · строки 236–268

```
238 Объявляет — using namespace UE::Editor::DataStorage::Queries;
240 Вызывает DataStorage.RegisterQuery( Select("Register alert with parent on alert hierarchy add", FObserver::OnAdd<FTedsAlertHierarchyColumn>(), [InHierarchyHandle, InAlertPropagationStartConditionName](IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle) { Context.ActivateQueries(InAlertPropagationStartConditionName); } }) .Where() .All(DataStorage.GetChildTagType(InHierarchyHandle)) // Only need to do an update pass if there are parents. .None<FTedsAlertChainTag>() .Compile())
254 Вызывает DataStorage.RegisterQuery( Select("Register alert with parent on parent add (FHierarchyHandle)", FObserver(FObserver::EEvent::Add, DataStorage.GetChildTagType(InHierarchyHandle)), [InHierarchyHandle, InAlertPropagationStartConditionName](IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle) { Context.ActivateQueries(InAlertPropagationStartConditionName); } }) .Where() .Any<FTedsAlertColumn, FTedsChildAlertColumn>() .None<FTedsAlertChainTag>() .Compile())
```

<a id="sym-236473"></a>

## UTedsAlertsFactory::RegisterOnAddHierarchyQueries::__anon70a2b16f0602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 243 · function

```
UTedsAlertsFactory::RegisterOnAddHierarchyQueries::__anon70a2b16f0602(IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 243–248

```
242 Захват лямбды — [InHierarchyHandle, InAlertPropagationStartConditionName]
244 Если (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle)
246   Вызывает Context.ActivateQueries(InAlertPropagationStartConditionName)
```

<a id="sym-236474"></a>

## UTedsAlertsFactory::RegisterOnAddHierarchyQueries::__anon70a2b16f0702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 258 · function

```
UTedsAlertsFactory::RegisterOnAddHierarchyQueries::__anon70a2b16f0702(IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 258–263

```
257 Захват лямбды — [InHierarchyHandle, InAlertPropagationStartConditionName]
259 Если (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle)
261   Вызывает Context.ActivateQueries(InAlertPropagationStartConditionName)
```

<a id="sym-236475"></a>

## UTedsAlertsFactory::RegisterOnRemoveHierarchyQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 270 · function

```
void UTedsAlertsFactory::RegisterOnRemoveHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,const FName & InAlertPropagationStartConditionName)
```

AST · строки 270–288

```
273 Объявляет — using namespace UE::Editor::DataStorage::Queries;
275 Вызывает DataStorage.RegisterQuery( Select("Update alert upon parent removal", FObserver(FObserver::EEvent::Remove, DataStorage.GetChildTagType(InHierarchyHandle)), [InHierarchyHandle, InAlertPropagationStartConditionName](IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle) { Context.ActivateQueries(InAlertPropagationStartConditionName); } }) .Where() .Any<FTedsAlertColumn, FTedsChildAlertColumn>() .None<FTedsAlertChainTag>() .Compile())
```

<a id="sym-236476"></a>

## UTedsAlertsFactory::RegisterOnRemoveHierarchyQueries::__anon70a2b16f0802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 278 · function

```
UTedsAlertsFactory::RegisterOnRemoveHierarchyQueries::__anon70a2b16f0802(IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 278–283

```
277 Захват лямбды — [InHierarchyHandle, InAlertPropagationStartConditionName]
279 Если (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle)
281   Вызывает Context.ActivateQueries(InAlertPropagationStartConditionName)
```

<a id="sym-236477"></a>

## UTedsAlertsFactory::RegisterParentUpdatesHierarchyQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 290 · function

```
void UTedsAlertsFactory::RegisterParentUpdatesHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,const FName & InAlertPropagationStartConditionName)
```

AST · строки 290–313

```
292 Объявляет — using namespace UE::Editor::DataStorage::Queries;
294 Если (const UScriptStruct* ParentChangedColumnType = DataStorage.GetParentChangedColumnType(InHierarchyHandle))
296   Вызывает DataStorage.RegisterQuery( Select( "Trigger alert update if alert or child alert's parent changed", FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)), [InHierarchyHandle, InAlertPropagationStartConditionName](IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle) { Context.ActivateQueries(InAlertPropagationStartConditionName); } }) .Where() .All(ParentChangedColumnType) .Any<FTedsAlertColumn, FTedsChildAlertColumn>() .None<FTedsAlertChainTag>() .Compile())
```

<a id="sym-236478"></a>

## UTedsAlertsFactory::RegisterParentUpdatesHierarchyQueries::__anon70a2b16f0902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 301 · function

```
UTedsAlertsFactory::RegisterParentUpdatesHierarchyQueries::__anon70a2b16f0902(IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 301–306

```
300 Захват лямбды — [InHierarchyHandle, InAlertPropagationStartConditionName]
302 Если (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle)
304   Вызывает Context.ActivateQueries(InAlertPropagationStartConditionName)
```

<a id="sym-236479"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 315 · function

```
void UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,const FName & InHierarchyName,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,FAlertHierarchyConditions * InConditions)
```

AST · строки 315–525

```
317 Объявляет — using namespace UE::Editor::DataStorage::Queries;
319 Объявляет — const FName AlertPropagationStartConditionName = InConditions->AlertPropagationStartConditionName;
320 Объявляет — const FName AlertPropagationConditionName = InConditions->AlertPropagationConditionName;
321 Объявляет — const FName AlertPropagationFinishedConditionName = InConditions->AlertPropagationFinishedConditionName;
324 Вызывает DataStorage.RegisterQuery( Select( "Add missing child alerts", FPhaseAmble(FPhaseAmble::ELocation::Preamble, EQueryTickPhase::PostPhysics) .MakeActivatable(AlertPropagationStartConditionName), [InHierarchyHandle](IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle) { // Add FTedsChildAlertColumn to this leaf alert row so it participates in the per-frame propagation pass alongside intermediate nodes. if (!Context.HasColumn<FTedsChildAlertColumn>(Row)) { FTedsChildAlertColumn LeafChildAlert; ResetChildAlertCounters(LeafChildAlert); Context.AddColumn(Row, MoveTemp(LeafChildAlert)); } RowHandle ParentRow = Context.GetParentRow(Row); if (Context.IsRowAssigned(ParentRow)) { AddChildAlertsToHierarchy(Context, ParentRow, AlertHierarchyColumn.HierarchyHandle); } } }) .AccessesHierarchy(InHierarchyName) .Where() .All<FTedsAlertColumn>() .None<FTedsAlertChainTag>() .Compile())
357 Вызывает DataStorage.RegisterQuery( Select( "Count alert children", FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Update)) .MakeActivatable(AlertPropagationStartConditionName), [InHierarchyHandle, PendingPropagations = &InConditions->PendingPropagations, AlertPropagationConditionName]( IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle != InHierarchyHandle) { return; } PendingPropagations->fetch_add(1); RowHandle ParentRow = Context.GetParentRow(Row); if (Context.IsRowAssigned(ParentRow)) { Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding( [](ISubqueryContext&, RowHandle, FTedsChildAlertColumn& ParentChildAlert) { ++ParentChildAlert.NumAlertChildren; })); } // Schedule the propagation wave for next frame. Context.ActivateQueries(AlertPropagationConditionName); }) .AccessesHierarchy(InHierarchyName) .Where() .Any<FTedsAlertColumn, FTedsChildAlertColumn>() .None<FTedsAlertChainTag>() .DependsOn() .SubQuery(ChildAlertColumnReadWriteQuery) .Compile())
395 Вызывает DataStorage.RegisterQuery( Select( "Reset pending propagations", FPhaseAmble(FPhaseAmble::ELocation::Preamble, EQueryTickPhase::PostPhysics) .MakeActivatable(AlertPropagationStartConditionName), [PendingPropagations = &InConditions->PendingPropagations](IQueryContext&, const RowHandle*) { PendingPropagations->store(0); }) .Where() .All<FTedsChildAlertColumn>() .None<FTedsAlertChainTag>() .Compile())
409 Вызывает DataStorage.RegisterQuery( Select( "Clear child alerts", FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PreUpdate)) .MakeActivatable(AlertPropagationStartConditionName), [InHierarchyHandle](IQueryContext&, RowHandle, FTedsChildAlertColumn& ChildAlert, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle) { ResetChildAlertCounters(ChildAlert); } }) .Where() .None<FTedsAlertChainTag>() .Compile())
425 Вызывает DataStorage.RegisterQuery( Select( "Remove unused child alerts", FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PostUpdate)) .MakeActivatable(AlertPropagationFinishedConditionName), [InHierarchyHandle](IQueryContext& Context, RowHandle Row, FTedsChildAlertColumn& ChildAlert, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle != InHierarchyHandle) { return; } for (int32 It = 0; It < static_cast<int32>(FTedsAlertColumnType::MAX); ++It) { if (ChildAlert.Counts[It] != 0) { return; } } Context.RemoveColumns<FTedsChildAlertColumn, FTedsAlertHierarchyColumn>(Row); Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row); }) .Where() .None<FTedsAlertChainTag, FTedsAlertColumn>() .Compile())
452 Вызывает DataStorage.RegisterQuery( Select( "Propagate child alerts", FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::PostUpdate)) .MakeActivatable(AlertPropagationConditionName), [InHierarchyHandle, PendingPropagations = &InConditions->PendingPropagations]( IQueryContext& Context, RowHandle Row, FTedsChildAlertColumn& ChildAlert, const FTedsAlertHierarchyColumn& AlertHierarchyColumn) { if (AlertHierarchyColumn.HierarchyHandle != InHierarchyHandle) { return; } // Not ready yet: still waiting for some children to report in. if (ChildAlert.ProcessedChildCount != ChildAlert.NumAlertChildren) { return; } if (const RowHandle ParentRow = Context.GetParentRow(Row); Context.IsRowAssigned(ParentRow)) { Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding( [&ChildAlert, ParentRow, &Context](ISubqueryContext& SubCtx, RowHandle, FTedsChildAlertColumn& ParentChildAlert) { // Only propagate child count to parent if row has an Alert. if (const FTedsAlertColumn* OwnAlert = Context.GetColumn<FTedsAlertColumn>()) { for (int32 AlertType = 0; AlertType < static_cast<int32>(FTedsAlertColumnType::MAX); ++AlertType) { ParentChildAlert.Counts[AlertType] += ChildAlert.Counts[AlertType]; } ++ParentChildAlert.Counts[static_cast<int32>(OwnAlert->AlertType)]; } ++ParentChildAlert.ProcessedChildCount; SubCtx.AddColumns<FTypedElementSyncBackToWorldTag>(ParentRow); })); } Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row); PendingPropagations->fetch_sub(1); // Sentinel: move ProcessedChildCount past NumAlertChildren so this node does not match the condition again in subsequent frames. ++ChildAlert.ProcessedChildCount; }) .AccessesHierarchy(InHierarchyName) .ReadOnly<FTedsAlertColumn>(EOptional::Yes) .Where() .None<FTedsAlertChainTag>() .DependsOn() .SubQuery(ChildAlertColumnReadWriteQuery) .Compile())
506 Вызывает DataStorage.RegisterQuery( Select( "Check alert propagation complete", FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::PostPhysics) .MakeActivatable(AlertPropagationConditionName), [PendingPropagations = &InConditions->PendingPropagations, AlertPropagationConditionName, AlertPropagationFinishedConditionName](IQueryContext& Context, const RowHandle*) { if (PendingPropagations->load() > 0) { Context.ActivateQueries(AlertPropagationConditionName); } else { Context.ActivateQueries(AlertPropagationFinishedConditionName); } }) .Where() .All<FTedsChildAlertColumn>() .Compile())
```

<a id="sym-236480"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 330 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0a02(IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 330–347

```
329 Захват лямбды — [InHierarchyHandle]
331 Если (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle)
334   Если (!Context.HasColumn<FTedsChildAlertColumn>(Row))
336     Объявляет — FTedsChildAlertColumn LeafChildAlert;
337     Вызывает ResetChildAlertCounters(LeafChildAlert)
338     Вызывает Context.AddColumn(Row, MoveTemp(LeafChildAlert))
341   Объявляет — RowHandle ParentRow = Context.GetParentRow(Row);
342   Если (Context.IsRowAssigned(ParentRow))
344     Вызывает AddChildAlertsToHierarchy(Context, ParentRow, AlertHierarchyColumn.HierarchyHandle)
```

<a id="sym-236481"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 364 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0b02( IQueryContext& Context, RowHandle Row, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 364–384

```
362 Захват лямбды — [InHierarchyHandle, PendingPropagations = &InConditions->PendingPropagations, AlertPropagationConditionName]
365 Если (AlertHierarchyColumn.HierarchyHandle != InHierarchyHandle)
367   Завершает вызов без значения
370 Вызывает PendingPropagations->fetch_add(1)
372 Объявляет — RowHandle ParentRow = Context.GetParentRow(Row);
373 Если (Context.IsRowAssigned(ParentRow))
375   Вызывает Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding( [](ISubqueryContext&, RowHandle, FTedsChildAlertColumn& ParentChildAlert) { ++ParentChildAlert.NumAlertChildren; }))
383 Вызывает Context.ActivateQueries(AlertPropagationConditionName)
```

<a id="sym-236482"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0b02::__anon70a2b16f0c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 377 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0b02::__anon70a2b16f0c02(ISubqueryContext&, RowHandle, FTedsChildAlertColumn& ParentChildAlert)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — []
378 Операция — ++ParentChildAlert.NumAlertChildren
```

<a id="sym-236483"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0d02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 401 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0d02(IQueryContext&, const RowHandle*)
```

Лямбда AST · строки 401–403

```
400 Захват лямбды — [PendingPropagations = &InConditions->PendingPropagations]
402 Вызывает PendingPropagations->store(0)
```

<a id="sym-236484"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0e02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 415 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0e02(IQueryContext&, RowHandle, FTedsChildAlertColumn& ChildAlert, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 415–420

```
414 Захват лямбды — [InHierarchyHandle]
416 Если (AlertHierarchyColumn.HierarchyHandle == InHierarchyHandle)
418   Вызывает ResetChildAlertCounters(ChildAlert)
```

<a id="sym-236485"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0f02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 431 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f0f02(IQueryContext& Context, RowHandle Row, FTedsChildAlertColumn& ChildAlert, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 431–445

```
430 Захват лямбды — [InHierarchyHandle]
432 Если (AlertHierarchyColumn.HierarchyHandle != InHierarchyHandle)
434   Завершает вызов без значения
436 Цикл — for (int32 It = 0; It < static_cast<int32>(FTedsAlertColumnType::MAX); ++It)
438   Если (ChildAlert.Counts[It] != 0)
440     Завершает вызов без значения
443 Вызывает Context.RemoveColumns<FTedsChildAlertColumn, FTedsAlertHierarchyColumn>(Row)
444 Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row)
```

<a id="sym-236486"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f1002

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 460 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f1002( IQueryContext& Context, RowHandle Row, FTedsChildAlertColumn& ChildAlert, const FTedsAlertHierarchyColumn& AlertHierarchyColumn)
```

Лямбда AST · строки 460–496

```
457 Захват лямбды — [InHierarchyHandle, PendingPropagations = &InConditions->PendingPropagations]
461 Если (AlertHierarchyColumn.HierarchyHandle != InHierarchyHandle)
463   Завершает вызов без значения
467 Если (ChildAlert.ProcessedChildCount != ChildAlert.NumAlertChildren)
469   Завершает вызов без значения
472 Если (const RowHandle ParentRow = Context.GetParentRow(Row); Context.IsRowAssigned(ParentRow))
474   Вызывает Context.RunSubquery(0, ParentRow, CreateSubqueryCallbackBinding( [&ChildAlert, ParentRow, &Context](ISubqueryContext& SubCtx, RowHandle, FTedsChildAlertColumn& ParentChildAlert) { // Only propagate child count to parent if row has an Alert. if (const FTedsAlertColumn* OwnAlert = Context.GetColumn<FTedsAlertColumn>()) { for (int32 AlertType = 0; AlertType < static_cast<int32>(FTedsAlertColumnType::MAX); ++AlertType) { ParentChildAlert.Counts[AlertType] += ChildAlert.Counts[AlertType]; } ++ParentChildAlert.Counts[static_cast<int32>(OwnAlert->AlertType)]; } ++ParentChildAlert.ProcessedChildCount; SubCtx.AddColumns<FTypedElementSyncBackToWorldTag>(ParentRow); }))
490 Вызывает Context.AddColumns<FTypedElementSyncBackToWorldTag>(Row)
492 Вызывает PendingPropagations->fetch_sub(1)
495 Операция — ++ChildAlert.ProcessedChildCount
```

<a id="sym-236487"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f1002::__anon70a2b16f1102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 476 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f1002::__anon70a2b16f1102(ISubqueryContext& SubCtx, RowHandle, FTedsChildAlertColumn& ParentChildAlert)
```

Лямбда AST · строки 476–488

```
475 Захват лямбды — [&ChildAlert, ParentRow, &Context]
478 Если (const FTedsAlertColumn* OwnAlert = Context.GetColumn<FTedsAlertColumn>())
480   Цикл — for (int32 AlertType = 0; AlertType < static_cast<int32>(FTedsAlertColumnType::MAX); ++AlertType)
482     Обновляет ParentChildAlert.Counts[AlertType] операцией += с ChildAlert.Counts[AlertType]
484   Операция — ++ParentChildAlert.Counts[static_cast<int32>(OwnAlert->AlertType)]
486 Операция — ++ParentChildAlert.ProcessedChildCount
487 Вызывает SubCtx.AddColumns<FTypedElementSyncBackToWorldTag>(ParentRow)
```

<a id="sym-236488"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f1202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 512 · function

```
UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries::__anon70a2b16f1202(IQueryContext& Context, const RowHandle*)
```

Лямбда AST · строки 512–521

```
511 Захват лямбды — [PendingPropagations = &InConditions->PendingPropagations, AlertPropagationConditionName, AlertPropagationFinishedConditionName]
513 Если (PendingPropagations->load() > 0)
515   Вызывает Context.ActivateQueries(AlertPropagationConditionName)
517 Иначе
519   Вызывает Context.ActivateQueries(AlertPropagationFinishedConditionName)
```

<a id="sym-236489"></a>

## UTedsAlertsFactory::AssignAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 527 · function

```
void UTedsAlertsFactory::AssignAlert(UE::Editor::DataStorage::ISubqueryContext & TargetContext,UE::Editor::DataStorage::RowHandle TargetRow,FTedsAlertColumn & Target,UE::Editor::DataStorage::IQueryContext & SourceContext,UE::Editor::DataStorage::RowHandle SourceRow,FTedsAlertColumn & Source,int32 AlertActionQueryIndex,int32 AlertHierarchyQueryIndex)
```

AST · строки 527–583

```
532 Записывает в Target значение MoveTemp(Source)
533 Записывает в Target.NextAlert значение UE::Editor::DataStorage::InvalidRowHandle
536 Объявляет — FTedsAlertActionColumn* TargetAction = GetAction(SourceContext, TargetRow, AlertActionQueryIndex);
537 Объявляет — FTedsAlertActionColumn* SourceAction = GetAction(SourceContext, SourceRow, AlertActionQueryIndex);
538 Если (SourceAction)
540   Если (TargetAction)
542     Записывает в *TargetAction значение MoveTemp(*SourceAction)
544   Иначе
546     Вызывает SourceContext.AddColumn(TargetRow, MoveTemp(*SourceAction))
549 Иначе
551   Если (TargetAction)
553     Вызывает TargetContext.RemoveColumns<FTedsAlertActionColumn>(TargetRow)
558 Объявляет — FTedsAlertHierarchyColumn* TargetHierarchy = GetHierarchy(SourceContext, TargetRow, AlertHierarchyQueryIndex);
559 Объявляет — FTedsAlertHierarchyColumn* SourceHierarchy = GetHierarchy(SourceContext, SourceRow, AlertHierarchyQueryIndex);
560 Если (SourceHierarchy)
562   Если (TargetHierarchy)
564     Записывает в *TargetHierarchy значение MoveTemp(*SourceHierarchy)
566   Иначе
568     Вызывает SourceContext.AddColumn(TargetRow, MoveTemp(*SourceHierarchy))
571 Иначе
573   Если (TargetHierarchy)
575     Вызывает TargetContext.RemoveColumns<FTedsAlertHierarchyColumn>(TargetRow)
580 Вызывает TargetContext.AddColumns<FTypedElementSyncBackToWorldTag>(TargetRow)
582 Вызывает SourceContext.RemoveRow(SourceRow)
```

<a id="sym-236490"></a>

## UTedsAlertsFactory::SwapAlerts

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 585 · function

```
void UTedsAlertsFactory::SwapAlerts(UE::Editor::DataStorage::ISubqueryContext & OriginalContext,UE::Editor::DataStorage::RowHandle OriginalRow,FTedsAlertColumn & Original,UE::Editor::DataStorage::IQueryContext & NewContext,UE::Editor::DataStorage::RowHandle NewRow,FTedsAlertColumn & New,int32 AlertActionQueryIndex,int32 AlertHierarchyQueryIndex)
```

AST · строки 585–651

```
590 Вызывает Swap(Original, New)
594 Объявляет — FTedsAlertActionColumn* OriginalAction = GetAction(NewContext, OriginalRow, AlertActionQueryIndex);
595 Объявляет — FTedsAlertActionColumn* NewAction = GetAction(NewContext, NewRow, AlertActionQueryIndex);
596 Если (NewAction)
598   Если (OriginalAction)
600     Вызывает Swap(*OriginalAction, *NewAction)
602   Иначе
604     Вызывает OriginalContext.AddColumn(OriginalRow, MoveTemp(*NewAction))
605     Вызывает NewContext.RemoveColumns<FTedsAlertActionColumn>(NewRow)
608 Иначе
610   Если (OriginalAction)
612     Вызывает NewContext.AddColumn(NewRow, MoveTemp(*OriginalAction))
613     Вызывает OriginalContext.RemoveColumns<FTedsAlertActionColumn>(OriginalRow)
620 Объявляет — FTedsAlertHierarchyColumn* OriginalHierarchy = GetHierarchy(NewContext, OriginalRow, AlertHierarchyQueryIndex);
621 Объявляет — FTedsAlertHierarchyColumn* NewHierarchy = GetHierarchy(NewContext, NewRow, AlertHierarchyQueryIndex);
622 Если (NewHierarchy)
624   Если (OriginalHierarchy)
626     Вызывает Swap(*OriginalHierarchy, *NewHierarchy)
628   Иначе
630     Вызывает OriginalContext.AddColumn(OriginalRow, MoveTemp(*NewHierarchy))
631     Вызывает NewContext.RemoveColumns<FTedsAlertHierarchyColumn>(NewRow)
634 Иначе
636   Если (OriginalHierarchy)
638     Вызывает NewContext.AddColumn(NewRow, MoveTemp(*OriginalHierarchy))
639     Вызывает OriginalContext.RemoveColumns<FTedsAlertHierarchyColumn>(OriginalRow)
644 Записывает в Original.NextAlert значение NewRow
648 Вызывает OriginalContext.AddColumns<FTypedElementSyncBackToWorldTag>(OriginalRow)
649 Вызывает NewContext.AddColumns<FTypedElementSyncBackToWorldTag>(NewRow)
650 Вызывает NewContext.RemoveColumns<FTedsUnsortedAlertChainTag>(NewRow)
```

<a id="sym-236491"></a>

## UTedsAlertsFactory::AppendAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 653 · function

```
void UTedsAlertsFactory::AppendAlert(FTedsAlertColumn & LastAlert,UE::Editor::DataStorage::IQueryContext & AdditionalAlertContext,UE::Editor::DataStorage::RowHandle AdditionalAlertRow,FTedsAlertColumn & AdditionalAlert)
```

AST · строки 653–662

```
659 Записывает в AdditionalAlert.NextAlert значение UE::Editor::DataStorage::InvalidRowHandle
660 Записывает в LastAlert.NextAlert значение AdditionalAlertRow
661 Вызывает AdditionalAlertContext.RemoveColumns<FTedsUnsortedAlertChainTag>(AdditionalAlertRow)
```

<a id="sym-236492"></a>

## UTedsAlertsFactory::GetAction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 664 · function

```
FTedsAlertActionColumn * UTedsAlertsFactory::GetAction(UE::Editor::DataStorage::IQueryContext & Context,UE::Editor::DataStorage::RowHandle Row,int32 ChildAlertQueryIndex)
```

AST · строки 664–676

```
667 Объявляет — using namespace UE::Editor::DataStorage::Queries;
669 Объявляет — FTedsAlertActionColumn* Result = nullptr;
670 Вызывает Context.RunSubquery(ChildAlertQueryIndex, Row, CreateSubqueryCallbackBinding( [&Result](ISubqueryContext& Context, FTedsAlertActionColumn& Action) { Result = &Action; }))
675 Возвращает Result
```

<a id="sym-236493"></a>

## UTedsAlertsFactory::GetAction::__anon70a2b16f1302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 672 · function

```
UTedsAlertsFactory::GetAction::__anon70a2b16f1302(ISubqueryContext& Context, FTedsAlertActionColumn& Action)
```

Лямбда AST · строки 672–674

```
671 Захват лямбды — [&Result]
673 Записывает в Result значение &Action
```

<a id="sym-236494"></a>

## UTedsAlertsFactory::GetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 678 · function

```
FTedsAlertHierarchyColumn * UTedsAlertsFactory::GetHierarchy(UE::Editor::DataStorage::IQueryContext & Context,UE::Editor::DataStorage::RowHandle Row,int32 ChildAlertQueryIndex)
```

AST · строки 678–690

```
681 Объявляет — using namespace UE::Editor::DataStorage::Queries;
683 Объявляет — FTedsAlertHierarchyColumn* Result = nullptr;
684 Вызывает Context.RunSubquery(ChildAlertQueryIndex, Row, CreateSubqueryCallbackBinding( [&Result](ISubqueryContext& Context, FTedsAlertHierarchyColumn& HierarchyColumn) { Result = &HierarchyColumn; }))
689 Возвращает Result
```

<a id="sym-236495"></a>

## UTedsAlertsFactory::GetHierarchy::__anon70a2b16f1402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 686 · function

```
UTedsAlertsFactory::GetHierarchy::__anon70a2b16f1402(ISubqueryContext& Context, FTedsAlertHierarchyColumn& HierarchyColumn)
```

Лямбда AST · строки 686–688

```
685 Захват лямбды — [&Result]
687 Записывает в Result значение &HierarchyColumn
```

<a id="sym-236496"></a>

## UTedsAlertsFactory::AddChildAlertsToHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 692 · function

```
void UTedsAlertsFactory::AddChildAlertsToHierarchy(UE::Editor::DataStorage::IQueryContext & Context,UE::Editor::DataStorage::RowHandle Parent,UE::Editor::DataStorage::FHierarchyHandle HierarchyHandle)
```

AST · строки 692–708

```
695 Объявляет — using namespace UE::Editor::DataStorage;
699 Если (!Context.HasColumn<FTedsChildAlertColumn>(Parent))
701   Объявляет — FTedsChildAlertColumn ChildAlert;
702   Вызывает ResetChildAlertCounters(ChildAlert)
703   Вызывает Context.AddColumn(Parent, MoveTemp(ChildAlert))
706   Вызывает Context.AddColumn(Parent, FTedsAlertHierarchyColumn{ .HierarchyHandle = HierarchyHandle })
```

<a id="sym-236497"></a>

## UTedsAlertsFactory::ResetChildAlertCounters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.cpp, строка 712 · function

```
void UTedsAlertsFactory::ResetChildAlertCounters(FTedsChildAlertColumn & ChildAlert)
```

AST · строки 712–720

```
714 Цикл — for (size_t It = 0; It < static_cast<size_t>(FTedsAlertColumnType::MAX); ++It)
716   Записывает в ChildAlert.Counts[It] значение 0
718 Записывает в ChildAlert.ProcessedChildCount значение 0
719 Записывает в ChildAlert.NumAlertChildren значение 0
```

<a id="sym-236498"></a>

## UTedsAlertsFactory::~UTedsAlertsFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 26 · prototype

```
UTedsAlertsFactory::~UTedsAlertsFactory()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236499"></a>

## UTedsAlertsFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 28 · prototype

```
void UTedsAlertsFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236457)

<a id="sym-236500"></a>

## UTedsAlertsFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 29 · prototype

```
void UTedsAlertsFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236458)

<a id="sym-236501"></a>

## UTedsAlertsFactory::GetAlertChainTable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 31 · prototype

```
UE::Editor::DataStorage::TableHandle UTedsAlertsFactory::GetAlertChainTable() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236459)

<a id="sym-236502"></a>

## UTedsAlertsFactory::GetUnsortedAlertChainTable

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 32 · prototype

```
UE::Editor::DataStorage::TableHandle UTedsAlertsFactory::GetUnsortedAlertChainTable() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236460)

<a id="sym-236503"></a>

## UTedsAlertsFactory::GetSortedAlertsQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 34 · prototype

```
UE::Editor::DataStorage::QueryHandle UTedsAlertsFactory::GetSortedAlertsQuery() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236461)

<a id="sym-236504"></a>

## UTedsAlertsFactory::GetUnsortedAlertsQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 35 · prototype

```
UE::Editor::DataStorage::QueryHandle UTedsAlertsFactory::GetUnsortedAlertsQuery() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236462)

<a id="sym-236505"></a>

## UTedsAlertsFactory::RegisterAlertHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 39 · prototype

```
void UTedsAlertsFactory::RegisterAlertHierarchy(UE::Editor::DataStorage::ICoreProvider & DataStorage,const FName & InHierarchyName)
```

[Разбор связанной реализации](symbols-0237.md#sym-236463)

Комментарий исходника

```
Register a new hierarchy as being part of alerts. This adds observers to track changes for this specific hierarchy so rows with alerts
beloging to this hierarchy have can update their parent
```

<a id="sym-236506"></a>

## UTedsAlertsFactory::RegisterSubQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 68 · prototype

```
void UTedsAlertsFactory::RegisterSubQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236464)

<a id="sym-236507"></a>

## UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 69 · prototype

```
void UTedsAlertsFactory::RegisterSortUnsortedAlertsQuery(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236465)

<a id="sym-236508"></a>

## UTedsAlertsFactory::RegisterOnRemoveQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 70 · prototype

```
void UTedsAlertsFactory::RegisterOnRemoveQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236468)

<a id="sym-236509"></a>

## UTedsAlertsFactory::RegisterOnAddHierarchyQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 74 · prototype

```
void UTedsAlertsFactory::RegisterOnAddHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,const FName & InAlertPropagationStartConditionName)
```

[Разбор связанной реализации](symbols-0237.md#sym-236472)

Комментарий исходника

```
Hierarchy update queries, these currently have to be registered per hierarchy since a query can only access one hierarchy and it isn't possible
to right a query that can dynamically pick which hierarchy to use.
```

<a id="sym-236510"></a>

## UTedsAlertsFactory::RegisterOnRemoveHierarchyQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 75 · prototype

```
void UTedsAlertsFactory::RegisterOnRemoveHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,const FName & InAlertPropagationStartConditionName)
```

[Разбор связанной реализации](symbols-0237.md#sym-236475)

<a id="sym-236511"></a>

## UTedsAlertsFactory::RegisterParentUpdatesHierarchyQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 76 · prototype

```
void UTedsAlertsFactory::RegisterParentUpdatesHierarchyQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,const FName & InAlertPropagationStartConditionName)
```

[Разбор связанной реализации](symbols-0237.md#sym-236477)

<a id="sym-236512"></a>

## UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 77 · prototype

```
void UTedsAlertsFactory::RegisterChildAlertHierarchyUpdatesQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage,const FName & InHierarchyName,UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,FAlertHierarchyConditions * InConditions)
```

[Разбор связанной реализации](symbols-0237.md#sym-236479)

<a id="sym-236513"></a>

## UTedsAlertsFactory::AssignAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 79 · prototype

```
void UTedsAlertsFactory::AssignAlert(UE::Editor::DataStorage::ISubqueryContext & TargetContext,UE::Editor::DataStorage::RowHandle TargetRow,FTedsAlertColumn & Target,UE::Editor::DataStorage::IQueryContext & SourceContext,UE::Editor::DataStorage::RowHandle SourceRow,FTedsAlertColumn & Source,int32 AlertActionQueryIndex,int32 AlertHierarchyQueryIndex)
```

[Разбор связанной реализации](symbols-0237.md#sym-236489)

<a id="sym-236514"></a>

## UTedsAlertsFactory::SwapAlerts

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 83 · prototype

```
void UTedsAlertsFactory::SwapAlerts(UE::Editor::DataStorage::ISubqueryContext & OriginalContext,UE::Editor::DataStorage::RowHandle OriginalRow,FTedsAlertColumn & Original,UE::Editor::DataStorage::IQueryContext & NewContext,UE::Editor::DataStorage::RowHandle NewRow,FTedsAlertColumn & New,int32 AlertActionQueryIndex,int32 AlertHierarchyQueryIndex)
```

[Разбор связанной реализации](symbols-0237.md#sym-236490)

<a id="sym-236515"></a>

## UTedsAlertsFactory::AppendAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 87 · prototype

```
void UTedsAlertsFactory::AppendAlert(FTedsAlertColumn & LastAlert,UE::Editor::DataStorage::IQueryContext & AdditionalAlertContext,UE::Editor::DataStorage::RowHandle AdditionalAlertRow,FTedsAlertColumn & AdditionalAlert)
```

[Разбор связанной реализации](symbols-0237.md#sym-236491)

<a id="sym-236516"></a>

## UTedsAlertsFactory::GetAction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 92 · prototype

```
FTedsAlertActionColumn * UTedsAlertsFactory::GetAction(UE::Editor::DataStorage::IQueryContext & Context,UE::Editor::DataStorage::RowHandle Row,int32 ChildAlertQueryIndex)
```

[Разбор связанной реализации](symbols-0237.md#sym-236492)

<a id="sym-236517"></a>

## UTedsAlertsFactory::GetHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 94 · prototype

```
FTedsAlertHierarchyColumn * UTedsAlertsFactory::GetHierarchy(UE::Editor::DataStorage::IQueryContext & Context,UE::Editor::DataStorage::RowHandle Row,int32 ChildAlertQueryIndex)
```

[Разбор связанной реализации](symbols-0237.md#sym-236494)

<a id="sym-236518"></a>

## UTedsAlertsFactory::AddChildAlertsToHierarchy

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 97 · prototype

```
void UTedsAlertsFactory::AddChildAlertsToHierarchy(UE::Editor::DataStorage::IQueryContext & Context,UE::Editor::DataStorage::RowHandle Parent,UE::Editor::DataStorage::FHierarchyHandle HierarchyHandle)
```

[Разбор связанной реализации](symbols-0237.md#sym-236496)

<a id="sym-236519"></a>

## UTedsAlertsFactory::ResetChildAlertCounters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsFactory.h, строка 99 · prototype

```
void UTedsAlertsFactory::ResetChildAlertCounters(FTedsChildAlertColumn & ChildAlert)
```

[Разбор связанной реализации](symbols-0237.md#sym-236497)

<a id="sym-236520"></a>

## UE::Editor::DataStorage::FTedsAlertsModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsModule.cpp, строка 9 · function

```
void UE::Editor::DataStorage::FTedsAlertsModule::StartupModule()
```

AST · строки 9–14

```
11 Вызывает IModuleInterface::StartupModule()
13 Вызывает FModuleManager::Get().LoadModule(TEXT("TypedElementFramework"))
```

<a id="sym-236521"></a>

## UE::Editor::DataStorage::FTedsAlertsModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsModule.cpp, строка 16 · function

```
void UE::Editor::DataStorage::FTedsAlertsModule::ShutdownModule()
```

Передаёт управление IModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-236522"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsModule.cpp, строка 22 · prototype

```
IMPLEMENT_MODULE(UE::Editor::DataStorage::FTedsAlertsModule,TedsAlerts)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-236523"></a>

## UE::Editor::DataStorage::FTedsAlertsModule::FTedsAlertsModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsModule.h, строка 14 · prototype

```
UE::Editor::DataStorage::FTedsAlertsModule::FTedsAlertsModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236524"></a>

## UE::Editor::DataStorage::FTedsAlertsModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsModule.h, строка 17 · prototype

```
void UE::Editor::DataStorage::FTedsAlertsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236520)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-236525"></a>

## UE::Editor::DataStorage::FTedsAlertsModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Private/TedsAlertsModule.h, строка 18 · prototype

```
void UE::Editor::DataStorage::FTedsAlertsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236521)

<a id="sym-236526"></a>

## UE::Editor::DataStorage::Alerts::AddAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 34 · prototype

```
void UE::Editor::DataStorage::Alerts::AddAlert(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name,FText Message,Columns::FAlertColumnType Type,uint8 Priority=127,Columns::FAlertActionCallback Action={},const FName & HierarchyName=NAME_None)
```

[Разбор связанной реализации](symbols-0237.md#sym-236431)

Комментарий исходника

```
Add an alert to the provided row. Various tools like the Outliner monitor for alerts and can show them for instance as
a colored triangle with a exclamation count. If a row also has a parent row handle, the alerts will propagate their count
to the parent.
@DataStorage A reference to the data storage instance to store the alert in.
@TargetRow The target row to store the alert on. If the row already has an alert, an ordered chain of alerts will be created.
@Name A name to uniquely identify the alert. If there's a chain of alerts this is used to find the correct alert to remove.
@Message The message shown in the alert, e.g. as a tool tip on the alert icon.
@Type The type of alerts. Widgets will use separate child counts per type and use different colors such as red for errors and 
	yellow for warnings.
@Priority If there are multiple alerts for the same type, the priority is used to order the alerts so the most important
	one is shown when the active alert is removed. Higher values indicate higher priority.
@Action An optional callback that gets triggered when the user presses the alert icon.
@HierarchyName Optional hierarchy name to use when resolving parent alerts. The alert queries will walk up the parent chain in the provided
	hierarchy to add the child alert column
```

<a id="sym-236527"></a>

## UE::Editor::DataStorage::Alerts::AddAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 52 · prototype

```
void UE::Editor::DataStorage::Alerts::AddAlert(IQueryContext & Context,RowHandle TargetRow,const FName & Name,FText Message,Columns::FAlertColumnType Type,uint8 Priority=127,Columns::FAlertActionCallback Action={},const FName & HierarchyName=NAME_None)
```

[Разбор связанной реализации](symbols-0237.md#sym-236433)

Комментарий исходника

```
Add an alert to the provided row. Various tools like the Outliner monitor for alerts and can show them for instance as
a colored triangle with a exclamation count. If a row also has a parent row handle, the alerts will propagate their count
to the parent.
@Context A reference to the query callback context.
@TargetRow The target row to store the alert on. If the row already has an alert, an ordered chain of alerts will be created.
@Name A name to uniquely identify the alert. If there's a chain of alerts this is used to find the correct alert to remove.
@Message The message shown in the alert, e.g. as a tool tip on the alert icon.
@Type The type of alerts. Widgets will use separate child counts per type and use different colors such as red for errors and
	yellow for warnings.
@Priority If there are multiple alerts for the same type, the priority is used to order the alerts so the most important
	one is shown when the active alert is removed. Higher values indicate higher priority.
@Action An optional callback that gets triggered when the user presses the alert icon.
@HierarchyName Optional hierarchy name to use when resolving parent alerts. The alert queries will walk up the parent chain in the provided
	hierarchy to add the child alert column
```

<a id="sym-236528"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 62 · prototype

```
void UE::Editor::DataStorage::Alerts::UpdateAlertText(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name,FText Message)
```

[Разбор связанной реализации](symbols-0237.md#sym-236435)

Комментарий исходника

```
Locates the first alerts with the provided name in the alert chain found at the provided row and updates its text.
@DataStorage A reference to the data storage instance to store the alert in.
@TargetRow The row the alert is stored on.
@Name The name that uniquely identifies the alert.
@Message The new message for the alert.
```

<a id="sym-236529"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertText

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 70 · prototype

```
void UE::Editor::DataStorage::Alerts::UpdateAlertText(IQueryContext & Context,RowHandle TargetRow,const FName & Name,FText Message)
```

[Разбор связанной реализации](symbols-0237.md#sym-236436)

Комментарий исходника

```
Locates the first alerts with the provided name in the alert chain found at the provided row and updates its text.
@Context A reference to the query callback context.
@TargetRow The row the alert is stored on.
@Name The name that uniquely identifies the alert.
@Message The new message for the alert.
```

<a id="sym-236530"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertAction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 80 · prototype

```
void UE::Editor::DataStorage::Alerts::UpdateAlertAction(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name,Columns::FAlertActionCallback Action)
```

[Разбор связанной реализации](symbols-0237.md#sym-236438)

Комментарий исходника

```
Locates the first alerts with the provided name in the alert chain found at the provided row and updates its action.
If there's no action it will be added. If the provided action isn't bound, the alert action will be removed.
@DataStorage A reference to the data storage instance to store the alert in.
@TargetRow The row the alert is stored on.
@Name The name that uniquely identifies the alert.
@Action The new action to trigger.
```

<a id="sym-236531"></a>

## UE::Editor::DataStorage::Alerts::UpdateAlertAction

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 90 · prototype

```
void UE::Editor::DataStorage::Alerts::UpdateAlertAction(IQueryContext & Context,RowHandle TargetRow,const FName & Name,Columns::FAlertActionCallback Action)
```

[Разбор связанной реализации](symbols-0237.md#sym-236439)

Комментарий исходника

```
Locates the first alerts with the provided name in the alert chain found at the provided row and updates its action.
If there's no action it will be added. If the provided action isn't bound, the alert action will be removed.
@Context A reference to the query callback context.
@TargetRow The row the alert is stored on.
@Name The name that uniquely identifies the alert.
@Action The new action to trigger.
```

<a id="sym-236532"></a>

## UE::Editor::DataStorage::Alerts::RemoveAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 100 · prototype

```
void UE::Editor::DataStorage::Alerts::RemoveAlert(ICoreProvider & DataStorage,RowHandle TargetRow,const FName & Name)
```

[Разбор связанной реализации](symbols-0237.md#sym-236441)

Комментарий исходника

```
Searches the alert chain found at the target row for the first alert with the provided name and removes it. The chain will
automatically be patched, keeping the chain in order of priority. If the root alert is removed, the UI will be automatically
updated with the next alert in line or be cleared if there are no more alerts.
@DataStorage A reference to the data storage instance to store the alert in.
@TargetRow The row the alert is stored on.
@Name The name that uniquely identifies the alert.
```

<a id="sym-236533"></a>

## UE::Editor::DataStorage::Alerts::RemoveAlert

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAlerts/Public/TedsAlerts.h, строка 109 · prototype

```
void UE::Editor::DataStorage::Alerts::RemoveAlert(IQueryContext & Context,RowHandle TargetRow,const FName & Name)
```

[Разбор связанной реализации](symbols-0237.md#sym-236443)

Комментарий исходника

```
Searches the alert chain found at the target row for the first alert with the provided name and removes it. The chain will
automatically be patched, keeping the chain in order of priority. If the root alert is removed, the UI will be automatically
updated with the next alert in line or be cleared if there are no more alerts.
@Context A reference to the query callback context.
@TargetRow The row the alert is stored on.
@Name The name that uniquely identifies the alert.
```

<a id="sym-236534"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::CacheClass

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.cpp, строка 13 · function

```
void UE::Editor::AssetData::Private::FTagsMetadataCache::CacheClass(FTopLevelAssetPath InClassName)
```

AST · строки 13–80

```
15 Объявляет — UClass* FoundClass = FindObject<UClass>(InClassName);
17 Если (!FoundClass)
20   Объявляет — FString NewPath = FLinkerLoad::FindNewPathNameForClass(InClassName.ToString(), false);
21   Если (!NewPath.IsEmpty())
23     Записывает в FoundClass значение FindObject<UClass>(nullptr, *NewPath)
27 Если (FoundClass)
29   Объявляет — FClassPropertiesCache ClassProperties;
30   Объявляет — FTopLevelAssetPath ClassPath(FoundClass);
32   Объявляет — const UObject* CDO = FoundClass->GetDefaultObject();
33   Объявляет — FAssetRegistryTagsContextData TagsContext(CDO, EAssetRegistryTagsCaller::Uncategorized);
34   Вызывает CDO->GetAssetRegistryTags(TagsContext)
36   Объявляет — TMap<FName, UObject::FAssetRegistryTagMetadata> TagsMetadata;
37   Вызывает CDO->GetAssetRegistryTagMetadata(TagsMetadata)
39   Вызывает ClassProperties.TagNameToCachedProperty.Reserve(TagsContext.Tags.Num())
41   Перебор — for (const TPair<FName, UObject::FAssetRegistryTag>& TagPair : TagsContext.Tags)
43     Объявляет — TSharedPtr< UE::Editor::AssetData::FItemAttributeMetadata> TagCache = MakeShared<UE::Editor::AssetData::FItemAttributeMetadata>();
44     Вызывает ClassProperties.TagNameToCachedProperty.Add(TagPair.Key, TagCache)
45     Записывает в TagCache->TagType значение TagPair.Value.Type
46     Записывает в TagCache->DisplayFlags значение TagPair.Value.DisplayFlags
48     Если (const UObject::FAssetRegistryTagMetadata* TagMetaData = TagsMetadata.Find(TagPair.Key))
50       Записывает в TagCache->DisplayName значение TagMetaData->DisplayName
51       Записывает в TagCache->TooltipText значение TagMetaData->TooltipText
52       Записывает в TagCache->Suffix значение TagMetaData->Suffix
53       Записывает в TagCache->ImportantValue значение TagMetaData->ImportantValue
55     Иначе
58       Объявляет — const FProperty* Property = FindFProperty<FProperty>(FoundClass, TagPair.Key);
59       Записывает в TagCache->TooltipText значение Property ? Property->GetToolTipText() : FText::FromString(FName::NameToDisplayString(TagPair.Key.ToString(), false))
63     Если (TagCache->DisplayName.IsEmpty())
65       Если (const FProperty* TagField = FindFProperty<FProperty>(FoundClass, TagPair.Key))
68         Записывает в TagCache->DisplayName значение TagField->GetDisplayNameText()
70       Иначе
73         Записывает в TagCache->DisplayName значение FText::AsCultureInvariant(FName::NameToDisplayString(TagPair.Key.ToString(), /*bIsBool*/false))
78   Вызывает ClassPathToCachedClass.Add(ClassPath, MoveTemp(ClassProperties))
```

<a id="sym-236535"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::FindCacheForClass

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.cpp, строка 82 · function

```
const FTagsMetadataCache::FClassPropertiesCache * UE::Editor::AssetData::Private::FTagsMetadataCache::FindCacheForClass(FTopLevelAssetPath InClassName) const
```

Возвращает результат ClassPathToCachedClass.Find с аргументами InClassName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает ClassPathToCachedClass.Find(InClassName)
```

<a id="sym-236536"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::FClassPropertiesCache::GetCacheForTag

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.cpp, строка 87 · function

```
TSharedPtr<UE::Editor::AssetData::FItemAttributeMetadata> UE::Editor::AssetData::Private::FTagsMetadataCache::FClassPropertiesCache::GetCacheForTag(const FName InTagName) const
```

Границы Ctags · строки 87–91

```
89 Объявляет — const TSharedPtr<UE::Editor::AssetData::FItemAttributeMetadata>* PropertyCachePtr = TagNameToCachedProperty.Find(InTagName);
90 Возвращает PropertyCachePtr ? *PropertyCachePtr : TSharedPtr<UE::Editor::AssetData::FItemAttributeMetadata>()
```

<a id="sym-236537"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::FClassPropertiesCache::GetCacheForTag

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.h, строка 22 · prototype

```
TSharedPtr<UE::Editor::AssetData::FItemAttributeMetadata> UE::Editor::AssetData::Private::FTagsMetadataCache::FClassPropertiesCache::GetCacheForTag(const FName InTagName) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236536)

<a id="sym-236538"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::CacheClass

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.h, строка 31 · prototype

```
void UE::Editor::AssetData::Private::FTagsMetadataCache::CacheClass(FTopLevelAssetPath InClassName)
```

[Разбор связанной реализации](symbols-0237.md#sym-236534)

<a id="sym-236539"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::FindCacheForClass

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.h, строка 33 · prototype

```
const FClassPropertiesCache * UE::Editor::AssetData::Private::FTagsMetadataCache::FindCacheForClass(FTopLevelAssetPath InClassName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-236540"></a>

## UE::Editor::AssetData::Private::FTagsMetadataCache::BatchCacheClasses

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TagsMetadataCache.h, строка 36 · function

```
void UE::Editor::AssetData::Private::FTagsMetadataCache::BatchCacheClasses(const TContainer & InClasses)
```

AST · строки 36–44

```
38 Вызывает ClassPathToCachedClass.Reserve(ClassPathToCachedClass.Num() + InClasses.Num())
40 Перебор — for (const FTopLevelAssetPath& ClassPath : InClasses)
42   Вызывает CacheClass(ClassPath)
```

<a id="sym-236541"></a>

## UE::Editor::AssetData::Private::__anon49897cb90102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 38 · function

```
UE::Editor::AssetData::Private::__anon49897cb90102(IConsoleVariable* Variable)
```

Лямбда AST · строки 38–49

```
37 Захват лямбды — []
39 Объявляет — const bool bIsEnabled = Variable->GetBool();
40 Объявляет — FTedsAssetDataModule& Module = FTedsAssetDataModule::GetChecked();
41 Если (bIsEnabled)
43   Вызывает Module.EnableAssetDataMetadataStorage()
45 Иначе
47   Вызывает Module.DisableAssetDataMetadataStorage()
```

<a id="sym-236542"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 51 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource(UE::Editor::DataStorage::ICoreProvider & InDatabase)
```

AST · строки 51–143

```
52 Инициализирует — : Database(InDatabase)
54 Объявляет — using namespace UE::Editor::DataStorage;
55 Объявляет — using namespace Queries;
58 Записывает в bPopulateMetadataColumns значение CVarTEDSAssetDataCBSourceIncludeTagsAndValues.GetValueOnGameThread()
59 Записывает в AssetRegistry значение IAssetRegistry::Get()
61 Вызывает InitVirtualPathProcessor()
63 Если (bPopulateMetadataColumns)
65   Записывает в TagsMetadataCache значение MakeUnique<FTagsMetadataCache>()
66   Вызывает PrepopulateTagsMetadataCache()
69 Записывает в ProcessPathQuery значение Database.RegisterQuery( Select( TEXT("FTedsAssetDataCBDataSource: Process Path updates"), FProcessor(EQueryTickPhase::DuringPhysics, Database.GetQueryTickGroupName(EQueryTickGroups::Update)) .BatchModifications(true), [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)](IQueryContext& Context, const RowHandle* Rows, const FAssetPathColumn_Experimental* PathColumn) { DataSource->ProcessPathQueryCallback(Context, Rows, PathColumn); }) .Where() .All<FUpdatedPathTag>() .Compile())
82 Записывает в ProcessAssetDataPathUpdateQuery значение Database.RegisterQuery( Select( TEXT("FTedsAssetDataCBDataSource:: Process Asset Data Path Update"), FProcessor(EQueryTickPhase::DuringPhysics, Database.GetQueryTickGroupName(EQueryTickGroups::Update)) .BatchModifications(true), [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)](IQueryContext& Context, const RowHandle* Row, const FAssetDataColumn_Experimental* AssetDataColumn) { DataSource->ProcessAssetDataPathUpdateQueryCallback(Context, Row, AssetDataColumn); }) .Where() .All<FUpdatedPathTag>() .None<FUpdatedAssetDataTag>() .Compile())
96 Записывает в ProcessAssetDataAndPathUpdateQuery значение Database.RegisterQuery( Select( TEXT("FTedsAssetDataCBDataSource: Process Asset Data and Path Updates"), FProcessor(EQueryTickPhase::DuringPhysics, Database.GetQueryTickGroupName(EQueryTickGroups::Update)) .BatchModifications(true), [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)](IQueryContext& Context, const RowHandle* Rows, const FAssetDataColumn_Experimental* AssetDataColumn) { DataSource->ProcessAssetDataAndPathUpdateQueryCallback(Context, Rows, AssetDataColumn); }) .Where() .All<FUpdatedAssetDataTag, FUpdatedPathTag>() .Compile())
109 Записывает в ProcessAssetDataUpdateQuery значение Database.RegisterQuery( Select( TEXT("FTedsAssetDataCBDataSource: Process Asset Data updates"), FProcessor(EQueryTickPhase::DuringPhysics, Database.GetQueryTickGroupName(EQueryTickGroups::Update)) .BatchModifications(true), [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)](IQueryContext& Context, const RowHandle* Rows, const FAssetDataColumn_Experimental* AssetDataColumn) { DataSource->ProcessAssetDataUpdateQueryCallback(Context, Rows, AssetDataColumn); } ) .Where() .All<FUpdatedAssetDataTag, FVirtualPathColumn_Experimental>() .None<FUpdatedPathTag>() .Compile() )
126 Записывает в ReprocessesAssetDataColumns значение Database.RegisterQuery( Select( TEXT("FTedsAssetData: Remove Updated Asset Tag"), FPhaseAmble(FPhaseAmble::ELocation::Preamble, EQueryTickPhase::PrePhysics) .MakeActivatable(RepopulateAssetDataColumns), [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)](IQueryContext& Context, const RowHandle* Rows) { TConstArrayView<RowHandle> RowsArrayView(Rows, Context.GetRowCount()); if (!DataSource->bPopulateMetadataColumns) { Context.RemoveColumns<FItemTextAttributeColumn_Experimental, FItemStringAttributeColumn_Experimental>(RowsArrayView); } Context.AddColumns<FUpdatedAssetDataTag>(RowsArrayView); }) .Where() .All<FAssetTag>() .Compile())
```

<a id="sym-236543"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 75 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90202(IQueryContext& Context, const RowHandle* Rows, const FAssetPathColumn_Experimental* PathColumn)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)]
76 Вызывает DataSource->ProcessPathQueryCallback(Context, Rows, PathColumn)
```

<a id="sym-236544"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 88 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90302(IQueryContext& Context, const RowHandle* Row, const FAssetDataColumn_Experimental* AssetDataColumn)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)]
89 Вызывает DataSource->ProcessAssetDataPathUpdateQueryCallback(Context, Row, AssetDataColumn)
```

<a id="sym-236545"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 102 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90402(IQueryContext& Context, const RowHandle* Rows, const FAssetDataColumn_Experimental* AssetDataColumn)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)]
103 Вызывает DataSource->ProcessAssetDataAndPathUpdateQueryCallback(Context, Rows, AssetDataColumn)
```

<a id="sym-236546"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 115 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90502(IQueryContext& Context, const RowHandle* Rows, const FAssetDataColumn_Experimental* AssetDataColumn)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)]
116 Вызывает DataSource->ProcessAssetDataUpdateQueryCallback(Context, Rows, AssetDataColumn)
```

<a id="sym-236547"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 132 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource::__anon49897cb90602(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 132–139

```
131 Захват лямбды — [DataSource = const_cast<const FTedsAssetDataCBDataSource*>(this)]
133 Объявляет — TConstArrayView<RowHandle> RowsArrayView(Rows, Context.GetRowCount());
134 Если (!DataSource->bPopulateMetadataColumns)
136   Вызывает Context.RemoveColumns<FItemTextAttributeColumn_Experimental, FItemStringAttributeColumn_Experimental>(RowsArrayView)
138 Вызывает Context.AddColumns<FUpdatedAssetDataTag>(RowsArrayView)
```

<a id="sym-236548"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::~FTedsAssetDataCBDataSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 145 · function

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::~FTedsAssetDataCBDataSource()
```

AST · строки 145–161

```
148 Если (!IsEngineExitRequested())
150   Вызывает Database.UnregisterQuery(ReprocessesAssetDataColumns)
151   Вызывает Database.UnregisterQuery(ProcessAssetDataUpdateQuery)
152   Вызывает Database.UnregisterQuery(ProcessAssetDataAndPathUpdateQuery)
153   Вызывает Database.UnregisterQuery(ProcessAssetDataPathUpdateQuery)
154   Вызывает Database.UnregisterQuery(ProcessPathQuery)
156   Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
157   Вызывает PluginManager.OnNewPluginContentMounted().RemoveAll(this)
158   Вызывает PluginManager.OnPluginEdited().RemoveAll(this)
159   Вызывает PluginManager.OnPluginUnmounted().RemoveAll(this)
```

<a id="sym-236549"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::InitVirtualPathProcessor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 163 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::InitVirtualPathProcessor()
```

AST · строки 163–184

```
165 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
167 Вызывает PluginManager.OnNewPluginContentMounted().AddRaw(this, &FTedsAssetDataCBDataSource::OnPluginContentMounted)
168 Вызывает PluginManager.OnPluginEdited().AddRaw(this, &FTedsAssetDataCBDataSource::OnPluginContentMounted)
169 Вызывает PluginManager.OnPluginUnmounted().AddRaw(this, &FTedsAssetDataCBDataSource::OnPluginUnmounted)
171 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPluginsWithContent = PluginManager.GetEnabledPluginsWithContent();
172 Вызывает VirtualPathProcessor.PluginNameToCachedData.Reserve(EnabledPluginsWithContent.Num())
174 Перебор — for (const TSharedRef<IPlugin>& Plugin : EnabledPluginsWithContent)
176   Объявляет — FVirtualPathProcessor::FCachedPluginData& Data = VirtualPathProcessor.PluginNameToCachedData.FindOrAdd(Plugin->GetName());
177   Записывает в Data.LoadedFrom значение Plugin->GetLoadedFrom()
178   Записывает в Data.EditorCustomVirtualPath значение Plugin->GetDescriptor().EditorCustomVirtualPath
181 Объявляет — const UContentBrowserSettings* ContentBrowserSettings = GetDefault<UContentBrowserSettings>();
182 Записывает в VirtualPathProcessor.bShowAllFolder значение ContentBrowserSettings->bShowAllFolder
183 Записывает в VirtualPathProcessor.bOrganizeFolders значение ContentBrowserSettings->bOrganizeFolders
```

<a id="sym-236550"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginContentMounted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 186 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginContentMounted(IPlugin & InPlugin)
```

AST · строки 186–191

```
188 Объявляет — FVirtualPathProcessor::FCachedPluginData& Data = VirtualPathProcessor.PluginNameToCachedData.FindOrAdd(InPlugin.GetName());
189 Записывает в Data.LoadedFrom значение InPlugin.GetLoadedFrom()
190 Записывает в Data.EditorCustomVirtualPath значение InPlugin.GetDescriptor().EditorCustomVirtualPath
```

<a id="sym-236551"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginUnmounted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 193 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginUnmounted(IPlugin & InPlugin)
```

AST · строки 193–196

```
195 Вызывает VirtualPathProcessor.PluginNameToCachedData.Remove(InPlugin.GetName())
```

<a id="sym-236552"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::EnableMetadataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 198 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::EnableMetadataStorage(bool bEnable)
```

AST · строки 198–220

```
200 Если (bEnable != bPopulateMetadataColumns)
202   Записывает в bPopulateMetadataColumns значение bEnable
204   Если (bPopulateMetadataColumns)
206     Записывает в TagsMetadataCache значение MakeUnique<FTagsMetadataCache>()
207     Вызывает PrepopulateTagsMetadataCache()
209   Иначе
211     Вызывает TagsMetadataCache.Reset()
215   Вызывает CVarTEDSAssetDataCBSourceIncludeTagsAndValues.AsVariable()->Set(bEnable)
218   Вызывает Database.ActivateQueries(RepopulateAssetDataColumns)
```

<a id="sym-236553"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::GenerateVirtualPath

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 222 · function

```
bool UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::GenerateVirtualPath(const FStringView InAssetPath,FNameBuilder & OutVirtualizedPath) const
```

AST · строки 222–231

```
224 Если (!ContentBrowserDataUtils::PathPassesAttributeFilter(InAssetPath, 0, EContentBrowserItemAttributeFilter::IncludeAll))
226   Возвращает false
229 Вызывает VirtualPathProcessor.ConvertInternalPathToVirtualPath(InAssetPath, OutVirtualizedPath)
230 Возвращает true
```

<a id="sym-236554"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::AddAssetDataColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 233 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::AddAssetDataColumns(UE::Editor::DataStorage::IQueryContext & Context,DataStorage::RowHandle Row,const FAssetData & AssetData,const FAssetPackageData * OptionalPackageData) const
```

AST · строки 233–348

```
237 Объявляет — const EAssetAccessSpecifier AssetAccessSpecifier = AssetData.GetAssetAccessSpecifier();
238 Если (AssetAccessSpecifier == EAssetAccessSpecifier::Public)
240   Вызывает Context.AddColumns<FAssetTag, FPublicAssetTag>(Row)
242 Иначе
242   Если (AssetAccessSpecifier == EAssetAccessSpecifier::EpicInternal)
244     Вызывает Context.AddColumns<FAssetTag, FEpicInternalAssetTag>(Row)
246   Иначе
248     Вызывает Context.AddColumns<FAssetTag, FPrivateAssetTag>(Row)
251 Если (OptionalPackageData)
253   Объявляет — FDiskSizeColumn DiskSizeColumn;
254   Записывает в DiskSizeColumn.DiskSize значение OptionalPackageData->DiskSize
255   Вызывает Context.AddColumn(Row, MoveTemp(DiskSizeColumn))
257 Иначе
259   Вызывает Context.RemoveColumns<FDiskSizeColumn>(Row)
262 Объявляет — FAssetClassColumn AssetClassColumn;
263 Записывает в AssetClassColumn.ClassPath значение AssetData.AssetClassPath
264 Вызывает Context.AddColumn(Row, MoveTemp(AssetClassColumn))
266 Объявляет — FAssetNameColumn ItemNameColumn;
267 Записывает в ItemNameColumn.Name значение AssetData.AssetName
268 Вызывает Context.AddColumn(Row, MoveTemp(ItemNameColumn))
270 Если (bPopulateMetadataColumns)
272   Объявляет — static const FTopLevelAssetPath BlueprintAssetClass = FTopLevelAssetPath(TEXT("/Script/Engine"), TEXT("Blueprint"));
275   Объявляет — const FTagsMetadataCache::FClassPropertiesCache* ClassPropertyTagCache = TagsMetadataCache->FindCacheForClass(AssetData.AssetClassPath);
276   Объявляет — const FTagsMetadataCache::FClassPropertiesCache* ParentClassPropertyTagCache = nullptr;
278   Если (!ClassPropertyTagCache)
280     Объявляет — FCoreRedirectObjectName RedirectedName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, AssetData.AssetClassPath);
281     Если (RedirectedName.IsValid())
283       Записывает в ClassPropertyTagCache значение TagsMetadataCache->FindCacheForClass(FTopLevelAssetPath(RedirectedName.PackageName, RedirectedName.ObjectName))
288   Если (AssetData.AssetClassPath == BlueprintAssetClass)
291     Объявляет — FAssetTagValueRef ParentClassRef = AssetData.TagsAndValues.FindTag(FBlueprintTags::ParentClassPath);
292     Если (ParentClassRef.IsSet())
294       Записывает в ParentClassPropertyTagCache значение TagsMetadataCache->FindCacheForClass(ParentClassRef.AsExportPath().ToTopLevelAssetPath())
297     Если (!ParentClassPropertyTagCache)
299       Объявляет — FAssetTagValueRef NativeParentClassRef = AssetData.TagsAndValues.FindTag(FBlueprintTags::NativeParentClassPath);
300       Если (NativeParentClassRef.IsSet())
302         Записывает в ParentClassPropertyTagCache значение TagsMetadataCache->FindCacheForClass(NativeParentClassRef.AsExportPath().ToTopLevelAssetPath())
308   Перебор — for (const TPair<FName, FAssetTagValueRef>& TagAndValue : AssetData.TagsAndValues)
310     Объявляет — TSharedPtr<const UE::Editor::AssetData::FItemAttributeMetadata> AttributeMetadata;
311     Если (ParentClassPropertyTagCache)
313       Записывает в AttributeMetadata значение ParentClassPropertyTagCache->GetCacheForTag(TagAndValue.Key)
316     Если (!AttributeMetadata && ClassPropertyTagCache)
318       Записывает в AttributeMetadata значение ClassPropertyTagCache->GetCacheForTag(TagAndValue.Key)
322     Объявляет — FString TagValue = TagAndValue.Value.AsString();
323     Объявляет — bool bAddedColumn = false;
324     Если (FTextStringHelper::IsComplexText(*TagValue))
326       Объявляет — FText TmpText;
327       Если (FTextStringHelper::ReadFromBuffer(*TagValue, TmpText))
329         Объявляет — FItemTextAttributeColumn_Experimental AttributeColumn;
330         Записывает в AttributeColumn.Value значение MoveTemp(TmpText)
331         Записывает в AttributeColumn.AttributeMetadata значение MoveTemp(AttributeMetadata)
332         Вызывает Context.AddColumn(Row, TagAndValue.Key, MoveTemp(AttributeColumn))
333         Записывает в bAddedColumn значение true
337     Если (!bAddedColumn)
339       Объявляет — FItemStringAttributeColumn_Experimental AttributeColumn;
340       Записывает в AttributeColumn.Value значение MoveTemp(TagValue)
341       Записывает в AttributeColumn.AttributeMetadata значение MoveTemp(AttributeMetadata)
342       Вызывает Context.AddColumn(Row, TagAndValue.Key, MoveTemp(AttributeColumn))
```

<a id="sym-236555"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessPathQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 350 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessPathQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetPathColumn_Experimental * PathColumn) const
```

AST · строки 350–417

```
352 Объявляет — uint64 StartTime = FTedsAssetData::ProcessPathAddStartTime.load();
353 Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
357 Цикл с условием — while (CurrentTime < StartTime)
359   Если (FTedsAssetData::ProcessPathAddStartTime.compare_exchange_weak(StartTime, CurrentTime))
361     Выходит из ближайшего цикла или switch — break;
365 Объявляет — int32 NumOfRowToProcess = Context.GetRowCount();
366 Объявляет — FNameBuilder InternalPath;
367 Объявляет — FNameBuilder VirtualPath;
368 Объявляет — FString Path;
370 Цикл — for (int32 Index = 0; Index < NumOfRowToProcess; ++Index)
372   Записывает в Path значение PathColumn[Index].Path.ToString()
374   Вызывает InternalPath.Reset()
375   Вызывает InternalPath.Append(PathColumn[Index].Path.ToString())
377   Если (GenerateVirtualPath(InternalPath, VirtualPath))
379     Объявляет — FVirtualPathColumn_Experimental VirtualPathColumn;
380     Записывает в VirtualPathColumn.VirtualPath значение *VirtualPath
382     Вызывает Context.AddColumn(Rows[Index], MoveTemp(VirtualPathColumn))
384     Объявляет — FFolderTypeColumn_Experimental FolderType;
386     Если (AssetViewUtils::IsPluginFolder(Path))
388       Записывает в FolderType.FolderType значение EFolderType::PluginRoot
390     Иначе
390       Если (AssetViewUtils::IsDevelopersFolder(Path))
392         Записывает в FolderType.FolderType значение EFolderType::Developer
396       Иначе
398         Записывает в FolderType.FolderType значение EFolderType::Normal
401     Вызывает Context.AddColumn(Rows[Index], MoveTemp(FolderType))
405 Объявляет — uint64 EndTime = FTedsAssetData::ProcessPathAddEndTime.load();
406 Записывает в CurrentTime значение FPlatformTime::Cycles64()
408 Цикл с условием — while (CurrentTime > EndTime)
410   Если (FTedsAssetData::ProcessPathAddEndTime.compare_exchange_weak(EndTime, CurrentTime))
412     Выходит из ближайшего цикла или switch — break;
416 Вызывает FTedsAssetData::ProcessedAddedPathBatchSize.fetch_add(NumOfRowToProcess)
```

<a id="sym-236556"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataPathUpdateQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 419 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataPathUpdateQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetDataColumn_Experimental * AssetDataColumn) const
```

AST · строки 419–438

```
421 Объявляет — int32 NumOfRowToProcess = Context.GetRowCount();
423 Объявляет — FNameBuilder InternalPath;
424 Объявляет — FNameBuilder VirtualPath;
426 Цикл — for (int32 Index = 0; Index < NumOfRowToProcess; ++Index)
428   Вызывает InternalPath.Reset()
429   Вызывает AssetDataColumn[Index].AssetData.AppendObjectPath(InternalPath)
430   Если (GenerateVirtualPath(InternalPath, VirtualPath))
432     Объявляет — FVirtualPathColumn_Experimental VirtualPathColumn;
433     Записывает в VirtualPathColumn.VirtualPath значение *VirtualPath
435     Вызывает Context.AddColumn(Rows[Index], MoveTemp(VirtualPathColumn))
```

<a id="sym-236557"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataAndPathUpdateQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 440 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataAndPathUpdateQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetDataColumn_Experimental * AssetDataColumn) const
```

AST · строки 440–506

```
442 Объявляет — uint64 StartTime = FTedsAssetData::ProcessAssetAddStartTime.load();
443 Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
447 Цикл с условием — while (CurrentTime < StartTime)
449   Если (FTedsAssetData::ProcessAssetAddStartTime.compare_exchange_weak(StartTime, CurrentTime))
451     Выходит из ближайшего цикла или switch — break;
455 Объявляет — const int32 RowCount = Context.GetRowCount();
456 Объявляет — TArray<FName, TInlineAllocator<32>> PackageNames;
457 Объявляет — TArray<TPair<DataStorage::RowHandle, const FAssetData*>, TInlineAllocator<32>> RowsAndAssetData;
458 Вызывает PackageNames.Reserve(RowCount)
459 Вызывает RowsAndAssetData.Reserve(RowCount)
461 Объявляет — FNameBuilder InternalPath;
462 Объявляет — FNameBuilder VirtualPath;
464 Цикл — for (int32 Index = 0; Index < RowCount; ++Index)
466   Объявляет — const FAssetData& AssetData = AssetDataColumn[Index].AssetData;
468   Вызывает InternalPath.Reset()
469   Вызывает AssetData.AppendObjectPath(InternalPath)
471   Если (GenerateVirtualPath(InternalPath, VirtualPath))
473     Объявляет — const DataStorage::RowHandle Row = Rows[Index];
475     Объявляет — FVirtualPathColumn_Experimental VirtualPathColumn;
476     Записывает в VirtualPathColumn.VirtualPath значение *VirtualPath
478     Вызывает Context.AddColumn(Row, MoveTemp(VirtualPathColumn))
480     Вызывает PackageNames.Add(AssetData.PackageName)
481     Вызывает RowsAndAssetData.Emplace(Row, &AssetData)
485 Объявляет — TArray<TOptional<FAssetPackageData>> AssetPackageDatas = AssetRegistry->GetAssetPackageDatasCopy(PackageNames);
487 Цикл — for (int32 Index = 0; Index < RowsAndAssetData.Num(); ++Index)
489   Объявляет — const TPair<DataStorage::RowHandle, const FAssetData*>& Pair = RowsAndAssetData[Index];
490   Объявляет — const TOptional<FAssetPackageData>& AssetPackageData = AssetPackageDatas[Index];
491   Вызывает AddAssetDataColumns(Context, Pair.Key, *Pair.Value, AssetPackageData.GetPtrOrNull())
494 Объявляет — uint64 EndTime = FTedsAssetData::ProcessAssetAddEndTime.load();
495 Записывает в CurrentTime значение FPlatformTime::Cycles64()
497 Цикл с условием — while (CurrentTime > EndTime)
499   Если (FTedsAssetData::ProcessAssetAddEndTime.compare_exchange_weak(EndTime, CurrentTime))
501     Выходит из ближайшего цикла или switch — break;
505 Вызывает FTedsAssetData::ProcessedAddedAssetBatchSize.fetch_add(RowCount)
```

<a id="sym-236558"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataUpdateQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 508 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataUpdateQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetDataColumn_Experimental * AssetDataColumn) const
```

AST · строки 508–551

```
510 Объявляет — uint64 StartTime = FTedsAssetData::ProcessAssetUpdateStartTime.load();
511 Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
515 Цикл с условием — while (CurrentTime < StartTime)
517   Если (FTedsAssetData::ProcessAssetUpdateStartTime.compare_exchange_weak(StartTime, CurrentTime))
519     Выходит из ближайшего цикла или switch — break;
523 Объявляет — const int32 RowCount = Context.GetRowCount();
524 Объявляет — TArray<FName, TInlineAllocator<32>> PackageNames;
525 Вызывает PackageNames.Reserve(RowCount)
527 Цикл — for (int32 Index = 0; Index < RowCount; ++Index)
529   Вызывает PackageNames.Add(AssetDataColumn[Index].AssetData.PackageName)
532 Объявляет — TArray<TOptional<FAssetPackageData>> AssetPackageDatas = AssetRegistry->GetAssetPackageDatasCopy(PackageNames);
534 Цикл — for (int32 Index = 0; Index < RowCount; ++Index)
536   Вызывает AddAssetDataColumns(Context, Rows[Index], AssetDataColumn[Index].AssetData, AssetPackageDatas[Index].GetPtrOrNull())
539 Объявляет — uint64 EndTime = FTedsAssetData::ProcessAssetUpdateEndTime.load();
540 Записывает в CurrentTime значение FPlatformTime::Cycles64()
542 Цикл с условием — while (CurrentTime > EndTime)
544   Если (FTedsAssetData::ProcessAssetUpdateEndTime.compare_exchange_weak(EndTime, CurrentTime))
546     Выходит из ближайшего цикла или switch — break;
550 Вызывает FTedsAssetData::ProcessedUpdatedAssetBatchSize.fetch_add(RowCount)
```

<a id="sym-236559"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::PrepopulateTagsMetadataCache

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 553 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::PrepopulateTagsMetadataCache()
```

AST · строки 553–605

```
555 Если (FTagsMetadataCache* TagsMetadata = TagsMetadataCache.Get())
557   Объявляет — TSet<FTopLevelAssetPath> ClassesPath;
560   Объявляет — TArray<TSoftClassPtr<UObject>> ClassesWithAssetDefinition = UAssetDefinitionRegistry::Get()->GetAllRegisteredAssetClasses();
561   Вызывает ClassesPath.Reserve(ClassesWithAssetDefinition.Num())
563   Объявляет — TArray<UClass*> ChildrenClasses;
565   Перебор — for (const TSoftClassPtr<UObject>& SoftClass : ClassesWithAssetDefinition)
568     Если (UClass* Class = SoftClass.Get())
570       Если (!Class->HasAllClassFlags(EClassFlags::CLASS_Abstract))
572         Вызывает ClassesPath.Add(Class->GetClassPathName())
575       Вызывает ChildrenClasses.Reset()
576       Вызывает GetDerivedClasses(Class, ChildrenClasses)
578       Перебор — for (UClass* ChildClass : ChildrenClasses)
580         Если (!ChildClass->HasAllClassFlags(EClassFlags::CLASS_Abstract))
582           Вызывает ClassesPath.Add(ChildClass->GetClassPathName())
589   Цикл — for (TObjectIterator<UClass> It; It; ++It)
591     Объявляет — UClass* Class = *It;
592     Если (!Class->IsChildOf<UFactory>() || Class->HasAnyClassFlags(CLASS_Abstract))
594       Переходит к следующей итерации — continue;
597     Если (UClass* AssetClass = Class->GetDefaultObject<UFactory>()->GetSupportedClass())
599       Вызывает ClassesPath.Add(AssetClass->GetClassPathName())
603   Вызывает TagsMetadata->BatchCacheClasses(ClassesPath)
```

<a id="sym-236560"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FVirtualPathProcessor::ConvertInternalPathToVirtualPath

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.cpp, строка 607 · function

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FVirtualPathProcessor::ConvertInternalPathToVirtualPath(const FStringView InternalPath,FStringBuilderBase & OutVirtualPath) const
```

Границы Ctags · строки 607–662

```
609 Вызывает OutVirtualPath.Reset()
611 Если (bShowAllFolder)
613   Вызывает OutVirtualPath.Append(TEXT("/All"))
614   Если (InternalPath.Len() == 1 && InternalPath[0] == TEXT('/'))
616     Завершает вызов без значения
620 Если (bOrganizeFolders && InternalPath.Len() > 1)
622   Объявляет — const FStringView MountPoint = FPathViews::GetMountPointNameFromPath(InternalPath);
623   Объявляет — const int32 MountPointHash = GetTypeHash(MountPoint);
624   Если (const FTedsAssetDataCBDataSource::FVirtualPathProcessor::FCachedPluginData* Plugin = PluginNameToCachedData.FindByHash(MountPointHash, MountPoint))
626     Если (Plugin->LoadedFrom == EPluginLoadedFrom::Engine)
628       Вызывает OutVirtualPath.Append(TEXT("/EngineData/Plugins"))
630     Иначе
632       Вызывает OutVirtualPath.Append(TEXT("/Plugins"))
635     Если (!Plugin->EditorCustomVirtualPath.IsEmpty())
637       Объявляет — int32 NumCharsToCopy = Plugin->EditorCustomVirtualPath.Len();
638       Если (Plugin->EditorCustomVirtualPath[NumCharsToCopy - 1] == TEXT('/'))
640         Операция — --NumCharsToCopy
643       Если (NumCharsToCopy > 0)
645         Если (Plugin->EditorCustomVirtualPath[0] != TEXT('/'))
647           Вызывает OutVirtualPath.AppendChar(TEXT('/'))
650         Вызывает OutVirtualPath.Append(*Plugin->EditorCustomVirtualPath, NumCharsToCopy)
654   Иначе
654     Если (MountPoint.Equals(TEXT("Engine")))
656       Вызывает OutVirtualPath.Append(TEXT("/EngineData"))
661 Вызывает OutVirtualPath.Append(InternalPath.GetData(), InternalPath.Len())
```

<a id="sym-236561"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 33 · prototype

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FTedsAssetDataCBDataSource(UE::Editor::DataStorage::ICoreProvider & InDatabase)
```

[Разбор связанной реализации](symbols-0237.md#sym-236542)

<a id="sym-236562"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::~FTedsAssetDataCBDataSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 34 · prototype

```
UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::~FTedsAssetDataCBDataSource()
```

[Разбор связанной реализации](symbols-0237.md#sym-236548)

<a id="sym-236563"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::EnableMetadataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 37 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::EnableMetadataStorage(bool bEnable)
```

[Разбор связанной реализации](symbols-0237.md#sym-236552)

Комментарий исходника

```
Toggle the storage of the metadata from the asset registry into teds
```

<a id="sym-236564"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FVirtualPathProcessor::ConvertInternalPathToVirtualPath

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 53 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::FVirtualPathProcessor::ConvertInternalPathToVirtualPath(const FStringView InternalPath,FStringBuilderBase & OutVirtualPath) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236560)

<a id="sym-236565"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::InitVirtualPathProcessor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 56 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::InitVirtualPathProcessor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236549)

<a id="sym-236566"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::PrepopulateTagsMetadataCache

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 57 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::PrepopulateTagsMetadataCache()
```

[Разбор связанной реализации](symbols-0237.md#sym-236559)

<a id="sym-236567"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginContentMounted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 60 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginContentMounted(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0237.md#sym-236550)

<a id="sym-236568"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginUnmounted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 61 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::OnPluginUnmounted(IPlugin & InPlugin)
```

[Разбор связанной реализации](symbols-0237.md#sym-236551)

<a id="sym-236569"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::GenerateVirtualPath

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 69 · prototype

```
bool UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::GenerateVirtualPath(const FStringView InAssetPath,FNameBuilder & OutVirtualizedPath) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236553)

Комментарий исходника

```
Check if we should generate a virtual a path to the path and if so do generate a virtualized path for it.
@param InAssetPath The internal path to virtualize
@param OutVirtualizedPath The virtualized path generated if needed.
@return True if the path virtual path was generated.
```

<a id="sym-236570"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::AddAssetDataColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 71 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::AddAssetDataColumns(DataStorage::IQueryContext & Context,DataStorage::RowHandle Row,const FAssetData & AssetData,const FAssetPackageData * OptionalPackageData) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 491](symbols-0237.md#sym-236557) · [строка 536](symbols-0237.md#sym-236558)

<a id="sym-236571"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessPathQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 73 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessPathQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetPathColumn_Experimental * PathColumn) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236555)

<a id="sym-236572"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataPathUpdateQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 74 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataPathUpdateQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetDataColumn_Experimental * AssetDataColumn) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236556)

<a id="sym-236573"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataAndPathUpdateQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 75 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataAndPathUpdateQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetDataColumn_Experimental * AssetDataColumn) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236557)

<a id="sym-236574"></a>

## UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataUpdateQueryCallback

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/CB/TedsAssetDataCBDataSource.h, строка 76 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetDataCBDataSource::ProcessAssetDataUpdateQueryCallback(DataStorage::IQueryContext & Context,const DataStorage::RowHandle * Rows,const FAssetDataColumn_Experimental * AssetDataColumn) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236558)

<a id="sym-236575"></a>

## UTedsAssetDataFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 36 · function

```
void UTedsAssetDataFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 36–39

```
38 Вызывает DataStorage.RegisterTable<FUnresolvedFavoriteColumn>(UE::TedsAssetDataFactory::Private::UnresolvedFavoritesTable)
```

<a id="sym-236576"></a>

## UTedsAssetDataFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 41 · function

```
void UTedsAssetDataFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 41–185

```
43 Объявляет — using namespace UE::Editor::DataStorage;
44 Объявляет — using namespace UE::Editor::DataStorage::Columns;
45 Объявляет — using namespace UE::Editor::DataStorage::Queries;
47 Если (!UE::TedsAssetDataFactory::Private::CVarTedsAssetDataFactory.GetValueOnGameThread())
49   Завершает вызов без значения
52 Вызывает DataStorage.RegisterQuery( Select( TEXT("TedsAssetDataFactory: Sync folder color from world"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle* Rows, const FAssetPathColumn_Experimental* AssetPathColumn, FSlateColorColumn* ColorColumn) { const int32 NumOfRowToProcess = Context.GetRowCount(); for (int32 Index = 0; Index < NumOfRowToProcess; ++Index) { if (TOptional<FLinearColor> Color = UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(AssetPathColumn[Index].Path)) { ColorColumn[Index].Color = Color.GetValue(); } } } ) .Where() .All<FFolderTag, FTypedElementSyncFromWorldTag, FVirtualPathColumn_Experimental>() .Compile() )
75 Операция — struct FSetFolderColorCommand { void operator()() { UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor(FolderPath, NewFolderColor); } FName FolderPath; FLinearColor NewFolderColor;; }
86 Вызывает DataStorage.RegisterQuery( Select( TEXT("TedsAssetDataFactory: Sync folder color back to world"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, const RowHandle* Rows, const FAssetPathColumn_Experimental* PathColumn, const FSlateColorColumn* ColorColumn) { const int32 NumOfRowToProcess = Context.GetRowCount(); for (int32 Index = 0; Index < NumOfRowToProcess; ++Index) { FSlateColor FolderColor = ColorColumn[Index].Color.GetSpecifiedColor(); if (FolderColor.IsColorSpecified()) { // Defer the add because it will fire a CB delegate that UTedsAssetDataFactory::OnSetFolderColor registers to and ends up // accessing the data storage in the middle of a processor callback which is not allowed Context.PushCommand(FSetFolderColorCommand { .FolderPath = PathColumn[Index].Path, .NewFolderColor = ColorColumn[Index].Color.GetSpecifiedColor() }); } } } ) .Where() .All<FFolderTag, FTypedElementSyncBackToWorldTag, FVirtualPathColumn_Experimental>() .Compile() )
117 Операция — struct FSetFolderFavoriteCommand { void operator()() { UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite(FolderPath, bFavorite); } FString FolderPath; bool bFavorite; }
127 Вызывает DataStorage.RegisterQuery( Select( TEXT("TedsAssetDataFactory: Sync favorite folder back to world"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FAssetPathColumn_Experimental& AssetPathColumn) { // Only do work if the state in the world doesn't match TEDS already if (!UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite(FContentBrowserItemPath(AssetPathColumn.Path.ToString(), EContentBrowserPathType::Internal))) { Context.PushCommand(FSetFolderFavoriteCommand{.FolderPath = AssetPathColumn.Path.ToString(), .bFavorite = true}); } } ) .Where() .All<FFolderTag, FTypedElementSyncBackToWorldTag, FFavoriteTag>() .Compile() )
146 Вызывает DataStorage.RegisterQuery( Select( TEXT("TedsAssetDataFactory: Sync non-favorite folder back to world"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)) .SetExecutionMode(EExecutionMode::GameThread), [](IQueryContext& Context, RowHandle Row, const FAssetPathColumn_Experimental& AssetPathColumn) { // Only do work if the state in the world doesn't match TEDS already if (UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite(FContentBrowserItemPath(AssetPathColumn.Path.ToString(), EContentBrowserPathType::Internal))) { Context.PushCommand(FSetFolderFavoriteCommand{.FolderPath = AssetPathColumn.Path.ToString(), .bFavorite = false}); } } ) .Where() .All<FFolderTag, FTypedElementSyncBackToWorldTag>() .None<FFavoriteTag>() .Compile() )
168 Вызывает DataStorage.RegisterQuery( Select( TEXT("Resolve Favorites"), FProcessor(EQueryTickPhase::PostPhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage)), [](IQueryContext& Context, const RowHandle Row, const FUnresolvedFavoriteColumn& UnresolvedFavoriteColumn) { RowHandle AssetRow = Context.LookupMappedRow(UE::Editor::AssetData::MappingDomain, UnresolvedFavoriteColumn.MappingIndex); if (Context.IsRowAvailable(AssetRow)) { Context.AddColumns<FTypedElementSyncFromWorldTag>(AssetRow); Context.AddColumns<FFavoriteTag>(AssetRow); Context.RemoveRow(Row); } } ) .Compile() )
```

<a id="sym-236577"></a>

## UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 58 · function

```
UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000102(IQueryContext& Context, const RowHandle* Rows, const FAssetPathColumn_Experimental* AssetPathColumn, FSlateColorColumn* ColorColumn)
```

Лямбда AST · строки 58–68

```
57 Захват лямбды — []
59 Объявляет — const int32 NumOfRowToProcess = Context.GetRowCount();
61 Цикл — for (int32 Index = 0; Index < NumOfRowToProcess; ++Index)
63   Если (TOptional<FLinearColor> Color = UE::Editor::ContentBrowser::ExtensionUtils::GetFolderColor(AssetPathColumn[Index].Path))
65     Записывает в ColorColumn[Index].Color значение Color.GetValue()
```

<a id="sym-236578"></a>

## UTedsAssetDataFactory::RegisterQueries::FSetFolderColorCommand::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 77 · function

```
void UTedsAssetDataFactory::RegisterQueries::FSetFolderColorCommand::operator ()()
```

Передаёт управление UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor с аргументами FolderPath, NewFolderColor. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
80 Вызывает UE::Editor::ContentBrowser::ExtensionUtils::SetFolderColor(FolderPath, NewFolderColor)
```

<a id="sym-236579"></a>

## UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 92 · function

```
UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000202(IQueryContext& Context, const RowHandle* Rows, const FAssetPathColumn_Experimental* PathColumn, const FSlateColorColumn* ColorColumn)
```

Лямбда AST · строки 92–110

```
91 Захват лямбды — []
93 Объявляет — const int32 NumOfRowToProcess = Context.GetRowCount();
95 Цикл — for (int32 Index = 0; Index < NumOfRowToProcess; ++Index)
97   Объявляет — FSlateColor FolderColor = ColorColumn[Index].Color.GetSpecifiedColor();
99   Если (FolderColor.IsColorSpecified())
103     Вызывает Context.PushCommand(FSetFolderColorCommand { .FolderPath = PathColumn[Index].Path, .NewFolderColor = ColorColumn[Index].Color.GetSpecifiedColor() })
```

<a id="sym-236580"></a>

## UTedsAssetDataFactory::RegisterQueries::FSetFolderFavoriteCommand::operator ()

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 119 · function

```
void UTedsAssetDataFactory::RegisterQueries::FSetFolderFavoriteCommand::operator ()()
```

Передаёт управление UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite с аргументами FolderPath, bFavorite. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает UE::Editor::ContentBrowser::ExtensionUtils::SetFolderFavorite(FolderPath, bFavorite)
```

<a id="sym-236581"></a>

## UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 133 · function

```
UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000302(IQueryContext& Context, RowHandle Row, const FAssetPathColumn_Experimental& AssetPathColumn)
```

Лямбда AST · строки 133–139

```
132 Захват лямбды — []
135 Если (!UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite(FContentBrowserItemPath(AssetPathColumn.Path.ToString(), EContentBrowserPathType::Internal)))
137   Вызывает Context.PushCommand(FSetFolderFavoriteCommand{.FolderPath = AssetPathColumn.Path.ToString(), .bFavorite = true})
```

<a id="sym-236582"></a>

## UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 152 · function

```
UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000402(IQueryContext& Context, RowHandle Row, const FAssetPathColumn_Experimental& AssetPathColumn)
```

Лямбда AST · строки 152–158

```
151 Захват лямбды — []
154 Если (UE::Editor::ContentBrowser::ExtensionUtils::IsFolderFavorite(FContentBrowserItemPath(AssetPathColumn.Path.ToString(), EContentBrowserPathType::Internal)))
156   Вызывает Context.PushCommand(FSetFolderFavoriteCommand{.FolderPath = AssetPathColumn.Path.ToString(), .bFavorite = false})
```

<a id="sym-236583"></a>

## UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 173 · function

```
UTedsAssetDataFactory::RegisterQueries::__anon7fbf9a000502(IQueryContext& Context, const RowHandle Row, const FUnresolvedFavoriteColumn& UnresolvedFavoriteColumn)
```

Лямбда AST · строки 173–181

```
172 Захват лямбды — []
174 Объявляет — RowHandle AssetRow = Context.LookupMappedRow(UE::Editor::AssetData::MappingDomain, UnresolvedFavoriteColumn.MappingIndex);
175 Если (Context.IsRowAvailable(AssetRow))
177   Вызывает Context.AddColumns<FTypedElementSyncFromWorldTag>(AssetRow)
178   Вызывает Context.AddColumns<FFavoriteTag>(AssetRow)
179   Вызывает Context.RemoveRow(Row)
```

<a id="sym-236584"></a>

## UTedsAssetDataFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 187 · function

```
void UTedsAssetDataFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 187–201

```
189 Если (!UE::TedsAssetDataFactory::Private::CVarTedsAssetDataFactory.GetValueOnGameThread())
191   Завершает вызов без значения
194 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>("ContentBrowser"))
196   Вызывает ContentBrowserModule->GetOnSetFolderColor().AddUObject(this, &UTedsAssetDataFactory::OnSetFolderColor, &DataStorage)
199 Записывает в OnFavoritesChangedDelegateHandle значение IContentBrowserSingleton::Get().RegisterOnFavoritesChangedHandler( FOnFavoritesChanged::FDelegate::CreateUObject(this, &UTedsAssetDataFactory::OnFavoritesChanged, &DataStorage))
```

<a id="sym-236585"></a>

## UTedsAssetDataFactory::PostRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 203 · function

```
void UTedsAssetDataFactory::PostRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 203–216

```
205 Если (UE::Editor::AssetData::FTedsAssetDataModule* TedsAssetDataModule = FModuleManager::Get().GetModulePtr<UE::Editor::AssetData::FTedsAssetDataModule>("TedsAssetData"))
207   Если (TedsAssetDataModule->IsTedsAssetRegistryStorageEnabled())
209     Вызывает OnAssetDataStorageEnabled(&DataStorage)
211   Иначе
213     Вызывает TedsAssetDataModule->OnAssetRegistryStorageInit().AddUObject(this, &UTedsAssetDataFactory::OnAssetDataStorageEnabled, &DataStorage)
```

<a id="sym-236586"></a>

## UTedsAssetDataFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 218 · function

```
void UTedsAssetDataFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 218–230

```
220 Если (FContentBrowserModule* ContentBrowserModule = FModuleManager::Get().GetModulePtr<FContentBrowserModule>("ContentBrowser"))
222   Вызывает ContentBrowserModule->GetOnSetFolderColor().RemoveAll(this)
223   Вызывает IContentBrowserSingleton::Get().UnregisterOnFavoritesChangedDelegate(OnFavoritesChangedDelegateHandle)
226 Если (UE::Editor::AssetData::FTedsAssetDataModule* TedsAssetDataModule = FModuleManager::Get().GetModulePtr<UE::Editor::AssetData::FTedsAssetDataModule>("TedsAssetData"))
228   Вызывает TedsAssetDataModule->OnAssetRegistryStorageInit().RemoveAll(this)
```

<a id="sym-236587"></a>

## UTedsAssetDataFactory::OnSetFolderColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 232 · function

```
void UTedsAssetDataFactory::OnSetFolderColor(const FString & Path,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 232–241

```
234 Объявляет — const UE::Editor::DataStorage::FMapKey PathKey = UE::Editor::DataStorage::FMapKey(FName(Path));
235 Объявляет — const UE::Editor::DataStorage::RowHandle Row = DataStorage->LookupMappedRow(UE::Editor::AssetData::MappingDomain, PathKey);
237 Если (DataStorage->IsRowAvailable(Row))
239   Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
```

<a id="sym-236588"></a>

## UTedsAssetDataFactory::OnFavoritesChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 243 · function

```
void UTedsAssetDataFactory::OnFavoritesChanged(const FContentBrowserItemPath & ItemPath,bool bAdded,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 243–283

```
245 Если (ItemPath.HasInternalPath())
247   Объявляет — const UE::Editor::DataStorage::FMapKey PathKey = UE::Editor::DataStorage::FMapKey(ItemPath.GetInternalPathName());
248   Объявляет — const UE::Editor::DataStorage::RowHandle Row = DataStorage->LookupMappedRow(UE::Editor::AssetData::MappingDomain, PathKey);
250   Если (DataStorage->IsRowAvailable(Row))
254     Если (bAdded)
256       Если (!DataStorage->HasColumns<FFavoriteTag>(Row))
258         Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
259         Вызывает DataStorage->AddColumn<FFavoriteTag>(Row)
262     Иначе
264       Если (DataStorage->HasColumns<FFavoriteTag>(Row))
266         Вызывает DataStorage->AddColumn<FTypedElementSyncFromWorldTag>(Row)
267         Вызывает DataStorage->RemoveColumn<FFavoriteTag>(Row)
271   Иначе
271     Если (bAdded)
273       Объявляет — UE::Editor::DataStorage::RowHandle TempRow = DataStorage->AddRow( DataStorage->FindTable(UE::TedsAssetDataFactory::Private::UnresolvedFavoritesTable));
276       Если (FUnresolvedFavoriteColumn* Column = DataStorage->GetColumn<FUnresolvedFavoriteColumn>(TempRow))
278         Записывает в Column->MappingIndex значение PathKey
```

<a id="sym-236589"></a>

## UTedsAssetDataFactory::OnAssetDataStorageEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 285 · function

```
void UTedsAssetDataFactory::OnAssetDataStorageEnabled(UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

AST · строки 285–291

```
287 Вызывает IContentBrowserSingleton::Get().ForEachFavoriteFolder([DataStorage, this](const FContentBrowserItemPath& Path) { OnFavoritesChanged(Path, true, DataStorage); })
```

<a id="sym-236590"></a>

## UTedsAssetDataFactory::OnAssetDataStorageEnabled::__anon7fbf9a000602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.cpp, строка 288 · function

```
UTedsAssetDataFactory::OnAssetDataStorageEnabled::__anon7fbf9a000602(const FContentBrowserItemPath& Path)
```

Лямбда AST · строки 288–290

```
287 Захват лямбды — [DataStorage, this]
289 Вызывает OnFavoritesChanged(Path, true, DataStorage)
```

<a id="sym-236591"></a>

## UTedsAssetDataFactory::~UTedsAssetDataFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 35 · prototype

```
UTedsAssetDataFactory::~UTedsAssetDataFactory()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236592"></a>

## UTedsAssetDataFactory::RegisterTables

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 37 · prototype

```
void UTedsAssetDataFactory::RegisterTables(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236575)

<a id="sym-236593"></a>

## UTedsAssetDataFactory::RegisterQueries

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 38 · prototype

```
void UTedsAssetDataFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236576)

<a id="sym-236594"></a>

## UTedsAssetDataFactory::PreRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 39 · prototype

```
void UTedsAssetDataFactory::PreRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236584)

<a id="sym-236595"></a>

## UTedsAssetDataFactory::PostRegister

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 40 · prototype

```
void UTedsAssetDataFactory::PostRegister(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236585)

<a id="sym-236596"></a>

## UTedsAssetDataFactory::PreShutdown

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 41 · prototype

```
void UTedsAssetDataFactory::PreShutdown(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236586)

<a id="sym-236597"></a>

## UTedsAssetDataFactory::OnSetFolderColor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 45 · prototype

```
void UTedsAssetDataFactory::OnSetFolderColor(const FString & Path,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236587)

<a id="sym-236598"></a>

## UTedsAssetDataFactory::OnFavoritesChanged

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 46 · prototype

```
void UTedsAssetDataFactory::OnFavoritesChanged(const FContentBrowserItemPath & ItemPath,bool bAdded,UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236588)

<a id="sym-236599"></a>

## UTedsAssetDataFactory::OnAssetDataStorageEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Processors/AssetProcessors.h, строка 47 · prototype

```
void UTedsAssetDataFactory::OnAssetDataStorageEnabled(UE::Editor::DataStorage::ICoreProvider * DataStorage)
```

[Разбор связанной реализации](symbols-0237.md#sym-236589)

<a id="sym-236600"></a>

## UE::Editor::AssetData::Private::ThreadSafe_PopulateAssetDataTableRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 106 · function

```
FPopulateAssetDataRowArgs UE::Editor::AssetData::Private::ThreadSafe_PopulateAssetDataTableRow(TAssetData && InAssetData,const ICoreProvider & Database)
```

AST · строки 106–120

```
108 Объявляет — FPopulateAssetDataRowArgs Output;
109 Записывает в Output.ObjectPathKey значение FMapKey(InAssetData.GetSoftObjectPath())
111 Если (Database.IsRowAssigned(Database.LookupMappedRow(MappingDomain, Output.ObjectPathKey)))
114   Возвращает Output
117 Записывает в Output.AssetData значение Forward<TAssetData>(InAssetData)
119 Возвращает Output
```

<a id="sym-236601"></a>

## UE::Editor::AssetData::Private::PopulateAssetDataTableRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 122 · function

```
void UE::Editor::AssetData::Private::PopulateAssetDataTableRow(FPopulateAssetDataRowArgs && InAssetDataRowArgs,ICoreProvider & Database,RowHandle RowHandle)
```

AST · строки 122–125

```
124 Записывает в Database.GetColumn<FAssetDataColumn_Experimental>(RowHandle)->AssetData значение MoveTemp(InAssetDataRowArgs.AssetData)
```

<a id="sym-236602"></a>

## UE::Editor::AssetData::Private::FPopulatePathRowArgs::operator bool

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 133 · function

```
UE::Editor::AssetData::Private::FPopulatePathRowArgs::operator bool() const
```

Границы Ctags · строки 133–136

```
135 Возвращает !AssetRegistryPath.IsNone()
```

<a id="sym-236603"></a>

## UE::Editor::AssetData::Private::FPopulatePathRowArgs::MarkAsInvalid

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 138 · function

```
void UE::Editor::AssetData::Private::FPopulatePathRowArgs::MarkAsInvalid()
```

AST · строки 138–141

```
140 Записывает в AssetRegistryPath значение FName()
```

<a id="sym-236604"></a>

## UE::Editor::AssetData::Private::GetParentFolderIndex

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 144 · function

```
void UE::Editor::AssetData::Private::GetParentFolderIndex(FStringView Path,int32 & OutParentFolderIndex)
```

AST · строки 144–161

```
146 Записывает в OutParentFolderIndex значение INDEX_NONE
148 Если (Path.Len() > 1)
150   Записывает в OutParentFolderIndex значение 1
154 Цикл — for (int32 Index = 1; Index < Path.Len(); ++Index)
156   Если (Path[Index] == TEXT('/'))
158     Записывает в OutParentFolderIndex значение Index
```

<a id="sym-236605"></a>

## UE::Editor::AssetData::Private::ThreadSafe_PopulatePathRowArgs

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 164 · function

```
FPopulatePathRowArgs UE::Editor::AssetData::Private::ThreadSafe_PopulatePathRowArgs(FMapKey && AssetRegistryPathKey,FName InAssetRegistryPath,FStringView PathAsString)
```

AST · строки 164–180

```
166 Объявляет — int32 CharacterIndex;
167 Объявляет — FStringView FolderName;
168 Вызывает GetParentFolderIndex(PathAsString, CharacterIndex)
169 Если (CharacterIndex != INDEX_NONE)
171   Записывает в FolderName значение PathAsString.RightChop(CharacterIndex)
174 Объявляет — FPopulatePathRowArgs Args;
175 Записывает в Args.AssetRegistryPath значение InAssetRegistryPath
176 Записывает в Args.AssetName значение FName(FolderName)
177 Записывает в Args.AssetRegistryPathKey значение MoveTemp(AssetRegistryPathKey)
179 Возвращает Args
```

<a id="sym-236606"></a>

## UE::Editor::AssetData::Private::PopulatePathDataTableRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 182 · function

```
void UE::Editor::AssetData::Private::PopulatePathDataTableRow(FPopulatePathRowArgs && InPopulatePathRowArgs,ICoreProvider & Database,RowHandle InRowHandle)
```

AST · строки 182–186

```
184 Записывает в Database.GetColumn<FAssetPathColumn_Experimental>(InRowHandle)->Path значение InPopulatePathRowArgs.AssetRegistryPath
185 Записывает в Database.GetColumn<FAssetNameColumn>(InRowHandle)->Name значение InPopulatePathRowArgs.AssetName
```

<a id="sym-236607"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::FTedsAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 189 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::FTedsAssetData(UE::Editor::DataStorage::ICoreProvider & InDatabase)
```

AST · строки 189–203

```
190 Инициализирует — : Database(InDatabase)
192 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
194 Вызывает AssetRegistry.OnScanStarted().AddRaw(this, &FTedsAssetData::OnARScanStarted)
195 Вызывает AssetRegistry.OnScanEnded().AddRaw(this, &FTedsAssetData::OnARScanEnded)
199 Если (AssetRegistry.IsSearchAllAssets() && !AssetRegistry.IsGathering())
201   Вызывает StartProcessing()
```

<a id="sym-236608"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 205 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData()
```

AST с фрагментами · строки 205–252

```
207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::~FTedsAssetData)
209 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
210   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
214 Если (!IsEngineExitRequested())
216   Вызывает Database.UnregisterCooperativeUpdate(TEXT("ProcessAssetTasksCooperatively"))
218   Вызывает Database.OnUpdate().RemoveAll(this)
220   Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
222     Вызывает Database.UnregisterQuery(RemoveUpdatedAssetDataTagQuery)
223     Вызывает Database.UnregisterQuery(RemoveUpdatedPathTagQuery)
225     Вызывает AssetRegistry->OnScanStarted().RemoveAll(this)
226     Вызывает AssetRegistry->OnScanEnded().RemoveAll(this)
227     Вызывает AssetRegistry->OnAssetsAdded().RemoveAll(this)
228     Вызывает AssetRegistry->OnAssetsRemoved().RemoveAll(this)
229     Вызывает AssetRegistry->OnAssetsUpdated().RemoveAll(this)
230     Вызывает AssetRegistry->OnAssetsUpdatedOnDisk().RemoveAll(this)
231     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
232     Вызывает AssetRegistry->OnPathsAdded().RemoveAll(this)
233     Вызывает AssetRegistry->OnPathsRemoved().RemoveAll(this)
235     Вызывает AssetRegistry->EnumerateAllCachedPaths([this](FName InPath) { const FMapKeyView PathKey = FMapKeyView(InPath); const RowHandle Row = Database.LookupMappedRow(MappingDomain, PathKey); Database.RemoveRow(Row); return true; })
243     Вызывает AssetRegistry->EnumerateAllAssets([this](const FAssetData& InAssetData) { const FMapKey AssetPathKey = FMapKey(InAssetData.GetSoftObjectPath()); const RowHandle Row = Database.LookupMappedRow(MappingDomain, AssetPathKey); Database.RemoveRow(Row); return true; })
```

<a id="sym-236609"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData::__anon86c6e7d50102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 236 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData::__anon86c6e7d50102(FName InPath)
```

Лямбда AST · строки 236–241

```
235 Захват лямбды — [this]
237 Объявляет — const FMapKeyView PathKey = FMapKeyView(InPath);
238 Объявляет — const RowHandle Row = Database.LookupMappedRow(MappingDomain, PathKey);
239 Вызывает Database.RemoveRow(Row)
240 Возвращает true
```

<a id="sym-236610"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData::__anon86c6e7d50202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 244 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData::__anon86c6e7d50202(const FAssetData& InAssetData)
```

Лямбда AST · строки 244–249

```
243 Захват лямбды — [this]
245 Объявляет — const FMapKey AssetPathKey = FMapKey(InAssetData.GetSoftObjectPath());
246 Объявляет — const RowHandle Row = Database.LookupMappedRow(MappingDomain, AssetPathKey);
247 Вызывает Database.RemoveRow(Row)
248 Возвращает true
```

<a id="sym-236611"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 254 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::Initialize()
```

AST с фрагментами · строки 254–368

```
256 Объявляет — using namespace UE::Editor::DataStorage::Queries;
257 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::Initialize)
259 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
260   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
263 Записывает в ProcessingStartTime значение FPlatformTime::Cycles64()
266 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
268 Вызывает AssetRegistry.OnAssetsAdded().AddRaw(this, &FTedsAssetData::OnAssetsAdded)
269 Вызывает AssetRegistry.OnAssetsRemoved().AddRaw(this, &FTedsAssetData::OnAssetsRemoved)
270 Вызывает AssetRegistry.OnAssetsUpdated().AddRaw(this, &FTedsAssetData::OnAssetsUpdated)
271 Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FTedsAssetData::OnAssetRenamed)
272 Вызывает AssetRegistry.OnAssetsUpdatedOnDisk().AddRaw(this, &FTedsAssetData::OnAssetsUpdatedOnDisk)
273 Вызывает AssetRegistry.OnPathsAdded().AddRaw(this, &FTedsAssetData::OnPathsAdded)
274 Вызывает AssetRegistry.OnPathsRemoved().AddRaw(this, &FTedsAssetData::OnPathsRemoved)
276 Вызывает Database.OnUpdate().AddRaw(this, &FTedsAssetData::OnDatabaseUpdate)
278 Вызывает Database.RegisterCooperativeUpdate(TEXT("ProcessAssetTasksCooperatively"), DataStorage::ICoreProvider::ECooperativeTaskPriority::High, [this](FTimespan TimeAllowance) { ProcessTaskQueues(TimeAllowance); })
285 Записывает в PathsTable значение Database.FindTable(FName(TEXT("Editor_AssetRegistryPathsTable")))
286 Если (PathsTable == InvalidTableHandle)
288   Записывает в PathsTable значение Database.RegisterTable<FFolderTag, FAssetPathColumn_Experimental, FAssetNameColumn, FUpdatedPathTag>(FName(TEXT("Editor_AssetRegistryPathsTable")))
291 Записывает в AssetsDataTable значение Database.FindTable(FName(TEXT("Editor_AssetRegistryAssetDataTable")))
292 Если (AssetsDataTable == InvalidTableHandle)
294   Записывает в AssetsDataTable значение Database.RegisterTable<FAssetDataColumn_Experimental, FUpdatedPathTag, FUpdatedAssetDataTag>(FName(TEXT("Editor_AssetRegistryAssetDataTable")))
297 Записывает в RemoveUpdatedPathTagQuery значение Database.RegisterQuery( Select( TEXT("FTedsAssetData: Remove Updated Path Tag"), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns<FUpdatedPathTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount())); }) .Where() .All<FUpdatedPathTag>() .Compile())
309 Записывает в RemoveUpdatedAssetDataTagQuery значение Database.RegisterQuery( Select( TEXT("FTedsAssetData: Remove Updated Asset Data Tag"), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns<FUpdatedAssetDataTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount())); }) .Where() .All<FUpdatedAssetDataTag>() .Compile())
322 Вызывает UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset()
323 Объявляет — TQueue<FAssetData, EQueueMode::Mpsc> CachedAssets;
324 Объявляет — std::atomic<int32> CachedAssetsCount = 0;
326 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::Initialize_EnumerateAllAssets)
327 Вызывает AssetRegistry.EnumerateAllAssets([&CachedAssets, &CachedAssetsCount](const FAssetData& AssetData) { if (!UE::AssetRegistry::FFiltering::ShouldSkipAsset(AssetData.AssetClassPath, AssetData.PackageFlags) && ContentBrowserDataUtils::IsPrimaryAsset(AssetData)) { CachedAssets.Enqueue(AssetData); ++CachedAssetsCount; } return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::Parallel)
341 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::Initialize_DrainQueue)
342 Вызывает AddedAssets.Reserve(AddedAssets.Num() + CachedAssetsCount)
343 Объявляет — FAssetData AssetDataTemp;
344 Цикл с условием — while (CachedAssets.Dequeue(AssetDataTemp))
346   Вызывает AddedAssets.Add(MoveTemp(AssetDataTemp))
351 Объявляет — TChunkedArray<FName> CachedPaths;
353 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::Initialize_EnumerateAllCachedPaths)
354 Вызывает AssetRegistry.EnumerateAllCachedPaths([&CachedPaths](FName Name) { CachedPaths.AddElement(Name); return true; })
362 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::Initialize_CachedPaths.MoveToLinearArray)
363 Вызывает CachedPaths.MoveToLinearArray(AddedPaths)
367 Записывает в bIsInitialized значение true
```

<a id="sym-236612"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 280 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50302(FTimespan TimeAllowance)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — [this]
281 Вызывает ProcessTaskQueues(TimeAllowance)
```

<a id="sym-236613"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 302 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50402(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — []
303 Вызывает Context.RemoveColumns<FUpdatedPathTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()))
```

<a id="sym-236614"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 314 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50502(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — []
315 Вызывает Context.RemoveColumns<FUpdatedAssetDataTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()))
```

<a id="sym-236615"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 328 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50602(const FAssetData& AssetData)
```

Лямбда AST · строки 328–336

```
327 Захват лямбды — [&CachedAssets, &CachedAssetsCount]
329 Если (!UE::AssetRegistry::FFiltering::ShouldSkipAsset(AssetData.AssetClassPath, AssetData.PackageFlags) && ContentBrowserDataUtils::IsPrimaryAsset(AssetData))
332   Вызывает CachedAssets.Enqueue(AssetData)
333   Операция — ++CachedAssetsCount
335 Возвращает true
```

<a id="sym-236616"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 355 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::Initialize::__anon86c6e7d50702(FName Name)
```

Лямбда AST · строки 355–358

```
354 Захват лямбды — [&CachedPaths]
356 Вызывает CachedPaths.AddElement(Name)
357 Возвращает true
```

<a id="sym-236617"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::StartProcessing

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 370 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::StartProcessing()
```

AST · строки 370–378

```
372 Если (!bIsInitialized)
375   Вызывает Initialize()
377 Записывает в bIsPaused значение false
```

<a id="sym-236618"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::PauseProcessing

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 380 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::PauseProcessing()
```

Выполняет присваивание bIsPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 380–383

```
382 Записывает в bIsPaused значение true
```

<a id="sym-236619"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAllEvents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 385 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::ProcessAllEvents()
```

AST · строки 385–391

```
387 Если (IAssetRegistry* AssetRegistry = IAssetRegistry::Get())
389   Вызывает AssetRegistry->Tick(-1.f)
```

<a id="sym-236620"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnARScanStarted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 393 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnARScanStarted()
```

Передаёт управление PauseProcessing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 393–396

```
395 Вызывает PauseProcessing()
```

<a id="sym-236621"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnARScanEnded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 398 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnARScanEnded()
```

Передаёт управление StartProcessing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 398–401

```
400 Вызывает StartProcessing()
```

<a id="sym-236622"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 403 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsAdded(TConstArrayView<FAssetData> InAssetsAdded)
```

AST · строки 403–418

```
405 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnAssetsAdded)
407 Вызывает AddedAssets.Reserve(AddedAssets.Num() + InAssetsAdded.Num())
409 Вызывает UE::AssetRegistry::FFiltering::InitializeShouldSkipAsset()
410 Перебор — for (const FAssetData& AssetData : InAssetsAdded)
412   Если (!UE::AssetRegistry::FFiltering::ShouldSkipAsset(AssetData.AssetClassPath, AssetData.PackageFlags) && ContentBrowserDataUtils::IsPrimaryAsset(AssetData))
415     Вызывает AddedAssets.Emplace(AssetData)
```

<a id="sym-236623"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 420 · function

```
FTimespan UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets(const FTimespan & AllowedTime)
```

AST с фрагментами · строки 420–498

```
422 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::ProcessAddedAssets)
424 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
425   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
428 Если (AddedAssets.IsEmpty())
430   Записывает в LastAddedAssetBatchSize значение 0
431   Возвращает AllowedTime
434 Объявляет — int32 BatchSize = static_cast<int32>((AllowedTime / AvgTimePerProcessedAssetAdd).GetTicks());
437 Объявляет — uint32 BatchMin = FMath::Min(MinimumBatchSize, AddedAssets.Num());
438 Записывает в BatchSize значение static_cast<int32>(FMath::Clamp(BatchSize, BatchMin, AddedAssets.Num()))
440 Объявляет — uint32 BatchStartIndex = AddedAssets.Num() - BatchSize;
442 Объявляет — TConstArrayView<FAssetData> BatchView(&AddedAssets[BatchStartIndex], BatchSize);
443 Объявляет — TArray<FAssetData> AssetBatch = TSet<FAssetData>(BatchView).Array();
445 Объявляет — TArray<int32> Contexts;
446 Объявляет — TArray<FPopulateAssetDataRowArgs> PopulateRowArgs;
447 Вызывает PopulateRowArgs.AddDefaulted(AssetBatch.Num())
449 Вызывает ParallelForWithTaskContext(TEXT("Populating TEDS Asset Registry Asset Data"), Contexts, AssetBatch.Num(), ParallelForMinBatchSize, [&PopulateRowArgs, &AssetBatch, this](int32& ValidAssetCount, int32 Index) { FPopulateAssetDataRowArgs RowArgs; const FAssetData& AssetData = AssetBatch[Index]; RowArgs = ThreadSafe_PopulateAssetDataTableRow(AssetData, Database); if (RowArgs.AssetData.IsValid()) { ++ValidAssetCount; } PopulateRowArgs[Index] = MoveTemp(RowArgs); })
464 Объявляет — int32 NewRowsCount = 0;
465 Перебор — for (int32 Context : Contexts)
467   Обновляет NewRowsCount операцией += с Context
470 Объявляет — int32 Index = 0;
471 Если (NewRowsCount > 0)
473   Объявляет — TArray<TPair<FMapKey, RowHandle>> KeyToRow;
474   Вызывает KeyToRow.Reserve(NewRowsCount)
475   Вызывает Database.BatchAddRow(AssetsDataTable, NewRowsCount, [RowArgs = MoveTemp(PopulateRowArgs), Index = 0, &KeyToRow, this](RowHandle InRowHandle) mutable { FPopulateAssetDataRowArgs ARowArgs = MoveTemp(RowArgs[Index]); while (!ARowArgs.AssetData.IsValid()) { ++Index; ARowArgs = MoveTemp(RowArgs[Index]); } KeyToRow.Emplace(MoveTemp(ARowArgs.ObjectPathKey), InRowHandle); PopulateAssetDataTableRow(MoveTemp(ARowArgs), Database, InRowHandle); ++Index; })
489   Вызывает Database.BatchMapRows(MappingDomain, KeyToRow)
493 Вызывает AddedAssets.RemoveAt(BatchStartIndex, BatchSize)
495 Объявляет — FTimespan ConsumedTime(static_cast<int64>(AvgTimePerProcessedAssetAdd * BatchSize));
496 Обновляет LastAddedAssetBatchSize операцией += с BatchSize
497 Возвращает AllowedTime - ConsumedTime
```

<a id="sym-236624"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets::__anon86c6e7d50802

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 451 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets::__anon86c6e7d50802(int32& ValidAssetCount, int32 Index)
```

Лямбда AST · строки 451–461

```
450 Захват лямбды — [&PopulateRowArgs, &AssetBatch, this]
452 Объявляет — FPopulateAssetDataRowArgs RowArgs;
453 Объявляет — const FAssetData& AssetData = AssetBatch[Index];
455 Записывает в RowArgs значение ThreadSafe_PopulateAssetDataTableRow(AssetData, Database)
456 Если (RowArgs.AssetData.IsValid())
458   Операция — ++ValidAssetCount
460 Записывает в PopulateRowArgs[Index] значение MoveTemp(RowArgs)
```

<a id="sym-236625"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets::__anon86c6e7d50902

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 476 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets::__anon86c6e7d50902(RowHandle InRowHandle)
```

Лямбда AST · строки 476–487

```
475 Захват лямбды — [RowArgs = MoveTemp(PopulateRowArgs), Index = 0, &KeyToRow, this]
477 Объявляет — FPopulateAssetDataRowArgs ARowArgs = MoveTemp(RowArgs[Index]);
478 Цикл с условием — while (!ARowArgs.AssetData.IsValid())
480   Операция — ++Index
481   Записывает в ARowArgs значение MoveTemp(RowArgs[Index])
484 Вызывает KeyToRow.Emplace(MoveTemp(ARowArgs.ObjectPathKey), InRowHandle)
485 Вызывает PopulateAssetDataTableRow(MoveTemp(ARowArgs), Database, InRowHandle)
486 Операция — ++Index
```

<a id="sym-236626"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 500 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsRemoved(TConstArrayView<FAssetData> InAssetsRemoved)
```

AST с фрагментами · строки 500–524

```
502 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnAssetsRemoved)
504 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
505   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
508 Объявляет — TArray<RowHandle> RowsToRemove;
509 Вызывает RowsToRemove.Reserve(InAssetsRemoved.Num())
511 Перебор — for (const FAssetData& Asset : InAssetsRemoved)
513   Объявляет — const FMapKey AssetKey = FMapKey(Asset.GetSoftObjectPath());
514   Объявляет — const RowHandle AssetRow = Database.LookupMappedRow(MappingDomain, AssetKey);
515   Если (Database.IsRowAssigned(AssetRow))
517     Вызывает RowsToRemove.Add(AssetRow)
519   Вызывает AddedAssets.Remove(Asset)
520   Вызывает UpdatedAssets.Remove(Asset)
523 Вызывает Database.BatchRemoveRows(RowsToRemove)
```

<a id="sym-236627"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 526 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated(TConstArrayView<FAssetData> InAssetsUpdated)
```

AST · строки 526–531

```
528 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnAssetsUpdated)
530 Вызывает OnAssetsUpdated_Impl(InAssetsUpdated)
```

<a id="sym-236628"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdatedOnDisk

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 533 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdatedOnDisk(TConstArrayView<FAssetData> InAssetsUpdated)
```

AST · строки 533–538

```
535 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnAssetsUpdatedOnDisk)
537 Вызывает OnAssetsUpdated_Impl(InAssetsUpdated)
```

<a id="sym-236629"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated_Impl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 540 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated_Impl(TConstArrayView<FAssetData> InAssetsUpdated)
```

AST · строки 540–545

```
542 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnAssetsUpdated_Impl)
544 Вызывает UpdatedAssets.Append(InAssetsUpdated.GetData(), InAssetsUpdated.Num())
```

<a id="sym-236630"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessUpdatedAssets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 547 · function

```
FTimespan UE::Editor::AssetData::Private::FTedsAssetData::ProcessUpdatedAssets(const FTimespan & AllowedTime)
```

AST с фрагментами · строки 547–588

```
549 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::ProcessUpdatedAssets)
551 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
552   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
555 Если (UpdatedAssets.IsEmpty())
557   Записывает в LastUpdatedAssetBatchSize значение 0
558   Возвращает AllowedTime
561 Объявляет — int32 BatchSize = static_cast<int32>((AllowedTime / AvgTimePerProcessedAssetUpdate).GetTicks());
564 Объявляет — uint32 BatchMin = FMath::Min(MinimumBatchSize, UpdatedAssets.Num());
565 Записывает в BatchSize значение static_cast<int32>(FMath::Clamp(BatchSize, BatchMin, UpdatedAssets.Num()))
567 Объявляет — uint32 BatchStartIndex = UpdatedAssets.Num() - BatchSize;
569 Объявляет — TConstArrayView<FAssetData> AssetBatch(&UpdatedAssets[BatchStartIndex], BatchSize);
571 Перебор — for (const FAssetData& Asset : AssetBatch)
573   Объявляет — const FMapKey AssetKey = FMapKey(Asset.GetSoftObjectPath());
574   Объявляет — const RowHandle Row = Database.LookupMappedRow(MappingDomain, AssetKey);
575   Если (Database.IsRowAssigned(Row))
577     Записывает в Database.GetColumn<FAssetDataColumn_Experimental>(Row)->AssetData значение Asset
578     Вызывает Database.AddColumn<FUpdatedAssetDataTag>(Row)
583 Вызывает UpdatedAssets.RemoveAt(BatchStartIndex, BatchSize)
585 Объявляет — FTimespan ConsumedTime(static_cast<int64>(AvgTimePerProcessedAssetUpdate * BatchSize));
586 Обновляет LastUpdatedAssetBatchSize операцией += с BatchSize
587 Возвращает AllowedTime - ConsumedTime
```

<a id="sym-236631"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetRenamed

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 590 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetRenamed(const FAssetData & InAsset,const FString & InOldObjectPath)
```

AST с фрагментами · строки 590–622

```
592 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnAssetRenamed)
594 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
595   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
598 Объявляет — using namespace UE::Editor::DataStorage;
600 Объявляет — FMapKey NewAssetHash = FMapKey(InAsset.GetSoftObjectPath());
601 Объявляет — const FMapKey OldAssetHash = FMapKey(FSoftObjectPath(InOldObjectPath));
602 Объявляет — const RowHandle Row = Database.LookupMappedRow(MappingDomain, OldAssetHash);
603 Если (Database.IsRowAssigned(Row))
605   Записывает в Database.GetColumn<FAssetDataColumn_Experimental>(Row)->AssetData значение InAsset
608   Объявляет — const FMapKeyView NewFolderHash(InAsset.PackagePath);
609   Объявляет — FStringView OldPackagePath(InOldObjectPath);
612   Объявляет — int32 CharacterIndex = 0;
613   Вызывает OldPackagePath.FindLastChar(TEXT('/'), CharacterIndex)
614   Вызывает OldPackagePath.LeftInline(CharacterIndex)
617   Объявляет — const FMapKey OldFolderHash = FMapKey(FName(OldPackagePath));
619   Вызывает Database.AddColumn<FUpdatedPathTag>(Row)
620   Вызывает Database.RemapRow(MappingDomain, OldAssetHash, MoveTemp(NewAssetHash))
```

<a id="sym-236632"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnPathsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 624 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnPathsAdded(TConstArrayView<FStringView> InPathsAdded)
```

AST · строки 624–636

```
626 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnPathsAdded)
628 Объявляет — int32 AddedPathsSize = AddedPaths.Num();
629 Вызывает AddedPaths.AddDefaulted(InPathsAdded.Num())
632 Вызывает ParallelFor(TEXT("Staging TEDS Asset Registry Path"), InPathsAdded.Num(), ParallelForMinBatchSize, [&InPathsAdded, AddedPathsSize, this](int32 Index) { AddedPaths[AddedPathsSize + Index] = FName(InPathsAdded[Index]); })
```

<a id="sym-236633"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnPathsAdded::__anon86c6e7d50a02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 633 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::OnPathsAdded::__anon86c6e7d50a02(int32 Index)
```

Лямбда AST · строки 633–635

```
632 Захват лямбды — [&InPathsAdded, AddedPathsSize, this]
634 Записывает в AddedPaths[AddedPathsSize + Index] значение FName(InPathsAdded[Index])
```

<a id="sym-236634"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 638 · function

```
FTimespan UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths(const FTimespan & AllowedTime)
```

AST · строки 638–741

```
640 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::ProcessAddedPaths)
642 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
643   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
646 Если (AddedPaths.IsEmpty())
648   Записывает в LastAddedPathBatchSize значение 0
649   Возвращает AllowedTime
652 Объявляет — int32 BatchSize = static_cast<int32>((AllowedTime / AvgTimePerProcessedPathAdd).GetTicks());
655 Объявляет — uint32 BatchMin = FMath::Min(MinimumBatchSize, AddedPaths.Num());
656 Записывает в BatchSize значение static_cast<int32>(FMath::Clamp(BatchSize, BatchMin, AddedPaths.Num()))
658 Объявляет — uint32 BatchStartIndex = AddedPaths.Num() - BatchSize;
660 Объявляет — TConstArrayView<FName> PathView(&AddedPaths[BatchStartIndex], BatchSize);
661 Объявляет — TArray<FName> PathBatch(TSet<FName>(PathView).Array());
663 Объявляет — TArray<int32> PreparePathRowContexts;
664 Объявляет — TArray<FPopulatePathRowArgs> PopulateRowArgs;
665 Вызывает PopulateRowArgs.AddDefaulted(PathBatch.Num())
667 Вызывает ParallelForWithTaskContext(TEXT("Populating TEDS Asset Registry Path"), PreparePathRowContexts, PathBatch.Num(), ParallelForMinBatchSize, [&PopulateRowArgs, &PathBatch, this](int32& WorkerValidCount, int32 Index) { FName PathName = PathBatch[Index]; FNameBuilder Path; PathName.ToString(Path); FMapKey AssetRegistryPathKey = FMapKey(PathName); FPopulatePathRowArgs RowArgs; if (Database.LookupMappedRow(MappingDomain, AssetRegistryPathKey) != InvalidRowHandle) { RowArgs.MarkAsInvalid(); } else { RowArgs = ThreadSafe_PopulatePathRowArgs(MoveTemp(AssetRegistryPathKey), PathName, Path); ++WorkerValidCount; } PopulateRowArgs[Index] = MoveTemp(RowArgs); })
689 Объявляет — int32 NewRowsCount = 0;
690 Перебор — for (const int32& Context : PreparePathRowContexts)
692   Обновляет NewRowsCount операцией += с Context
695 Если (NewRowsCount > 0)
697   Объявляет — TArray<RowHandle> ReservedRow;
698   Вызывает ReservedRow.AddUninitialized(NewRowsCount)
699   Вызывает Database.BatchReserveRows(ReservedRow)
701   Объявляет — TArray<TPair<FMapKey, RowHandle>> KeysAndRows;
702   Вызывает KeysAndRows.Reserve(NewRowsCount)
704   Объявляет — int32 RowCount = 0;
705   Цикл — for (int32 Index = 0; Index < NewRowsCount; ++Index)
707     Объявляет — const FPopulatePathRowArgs* RowArgs = &PopulateRowArgs[RowCount];
708     Цикл с условием — while (!(*RowArgs))
710       Операция — ++RowCount
711       Записывает в RowArgs значение &PopulateRowArgs[RowCount]
714     Вызывает KeysAndRows.Emplace(RowArgs->AssetRegistryPathKey, ReservedRow[Index])
715     Операция — ++RowCount
718   Вызывает Database.BatchMapRows(MappingDomain, KeysAndRows)
720   Объявляет — int32 Index = 0;
721   Вызывает Database.BatchAddRow(PathsTable, ReservedRow, [&PopulateRowArgs, &Index, this](RowHandle InRowHandle) { FPopulatePathRowArgs RowArgs = MoveTemp(PopulateRowArgs[Index]); while (!RowArgs) { ++Index; RowArgs = MoveTemp(PopulateRowArgs[Index]); } PopulatePathDataTableRow(MoveTemp(RowArgs), Database, InRowHandle); ++Index; })
736 Вызывает AddedPaths.RemoveAt(BatchStartIndex, BatchSize)
738 Объявляет — FTimespan ConsumedTime(static_cast<int64>(AvgTimePerProcessedPathAdd * BatchSize));
739 Обновляет LastAddedPathBatchSize операцией += с BatchSize
740 Возвращает AllowedTime - ConsumedTime
```

<a id="sym-236635"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths::__anon86c6e7d50b02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 668 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths::__anon86c6e7d50b02(int32& WorkerValidCount, int32 Index)
```

Лямбда AST · строки 668–687

```
667 Захват лямбды — [&PopulateRowArgs, &PathBatch, this]
669 Объявляет — FName PathName = PathBatch[Index];
670 Объявляет — FNameBuilder Path;
671 Вызывает PathName.ToString(Path)
673 Объявляет — FMapKey AssetRegistryPathKey = FMapKey(PathName);
674 Объявляет — FPopulatePathRowArgs RowArgs;
676 Если (Database.LookupMappedRow(MappingDomain, AssetRegistryPathKey) != InvalidRowHandle)
678   Вызывает RowArgs.MarkAsInvalid()
680 Иначе
682   Записывает в RowArgs значение ThreadSafe_PopulatePathRowArgs(MoveTemp(AssetRegistryPathKey), PathName, Path)
683   Операция — ++WorkerValidCount
686 Записывает в PopulateRowArgs[Index] значение MoveTemp(RowArgs)
```

<a id="sym-236636"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths::__anon86c6e7d50c02

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 722 · function

```
UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths::__anon86c6e7d50c02(RowHandle InRowHandle)
```

Лямбда AST · строки 722–732

```
721 Захват лямбды — [&PopulateRowArgs, &Index, this]
723 Объявляет — FPopulatePathRowArgs RowArgs = MoveTemp(PopulateRowArgs[Index]);
724 Цикл с условием — while (!RowArgs)
726   Операция — ++Index
727   Записывает в RowArgs значение MoveTemp(PopulateRowArgs[Index])
730 Вызывает PopulatePathDataTableRow(MoveTemp(RowArgs), Database, InRowHandle)
731 Операция — ++Index
```

<a id="sym-236637"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnPathsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 743 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnPathsRemoved(TConstArrayView<FStringView> InPathsRemoved)
```

AST с фрагментами · строки 743–758

```
745 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnPathsRemoved)
747 Ветка препроцессора — #if TRACK_TEDSASSETDATA_MEMORY
748   Вызывает LLM_SCOPE_BYNAME(TEXT("FTedsAssetData"))
751 Перебор — for (const FStringView Path : InPathsRemoved)
753   Объявляет — FName PathName(Path);
754   Объявляет — FMapKey PathKey = FMapKey(PathName);
755   Вызывает Database.RemoveRow(Database.LookupMappedRow(MappingDomain, PathKey))
756   Вызывает AddedPaths.Remove(PathName)
```

<a id="sym-236638"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnDatabaseUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 760 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnDatabaseUpdate()
```

AST · строки 760–796

```
762 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::OnDatabaseUpdate)
765 Если (bIsPaused)
767   Завершает вызов без значения
770 Вызывает UpdateAvgProcessedTime(AvgTimePerProcessedPathAdd, ProcessPathAddStartTime, ProcessPathAddEndTime, LastAddedPathBatchSize)
771 Вызывает UpdateAvgProcessedTime(AvgTimePerProcessedAssetAdd, ProcessAssetAddStartTime, ProcessAssetAddEndTime, LastAddedAssetBatchSize)
772 Вызывает UpdateAvgProcessedTime(AvgTimePerProcessedAssetUpdate, ProcessAssetUpdateStartTime, ProcessAssetUpdateEndTime, LastUpdatedAssetBatchSize)
774 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
775   Вызывает RecordAssetDataStats()
778 Записывает в LastAddedPathBatchSize значение 0
779 Записывает в LastAddedAssetBatchSize значение 0
780 Записывает в LastUpdatedAssetBatchSize значение 0
782 Записывает в ProcessedAddedPathBatchSize значение 0
783 Записывает в ProcessedAddedAssetBatchSize значение 0
784 Записывает в ProcessedUpdatedAssetBatchSize значение 0
786 Вызывает ProcessTaskQueues(MaxAllowedTimePerTick)
788 Записывает в ProcessPathAddStartTime значение std::numeric_limits<uint64>::max()
789 Записывает в ProcessPathAddEndTime значение 0
791 Записывает в ProcessAssetAddStartTime значение std::numeric_limits<uint64>::max()
792 Записывает в ProcessAssetAddEndTime значение 0
794 Записывает в ProcessAssetUpdateStartTime значение std::numeric_limits<uint64>::max()
795 Записывает в ProcessAssetUpdateEndTime значение 0
```

<a id="sym-236639"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::UpdateAvgProcessedTime

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 798 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::UpdateAvgProcessedTime(double & OutAverageTime,uint64 LatestStartTime,uint64 LatestEndTime,int32 LastBatchSize)
```

AST · строки 798–814

```
800 Объявляет — constexpr double PreviousTicksWeight = 0.7;
801 Объявляет — constexpr double LatestTickWeight = 0.3;
803 Операция — static_assert(PreviousTicksWeight + LatestTickWeight == 1.0);
805 Если (LastBatchSize != 0 && LatestEndTime != 0)
807   Объявляет — FTimespan ProcessorDuration = FTimespan::FromSeconds(FPlatformTime::ToSeconds64(LatestEndTime - LatestStartTime));
808   Объявляет — double LatestTimePerUnit = static_cast<double>((ProcessorDuration / LastBatchSize).GetTicks());
809   Записывает в LatestTimePerUnit значение FMath::Max(LatestTimePerUnit, 1)
811   Записывает в OutAverageTime значение (OutAverageTime * PreviousTicksWeight) + (LatestTimePerUnit * LatestTickWeight)
812   Записывает в OutAverageTime значение FMath::Max(OutAverageTime, 1)
```

<a id="sym-236640"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessTaskQueues

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 816 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::ProcessTaskQueues(const FTimespan AllowedTime)
```

AST · строки 816–852

```
818 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::ProcessTaskQueues)
820 Если (AllowedTime.IsZero())
822   Завершает вызов без значения
825 Объявляет — int32 TaskTypeCount = AddedPaths.IsEmpty() ? 0 : 1;
826 Обновляет TaskTypeCount операцией += с AddedAssets.IsEmpty() ? 0 : 1
827 Обновляет TaskTypeCount операцией += с UpdatedAssets.IsEmpty() ? 0 : 1
829 Если (TaskTypeCount == 0)
831   Завершает вызов без значения
835 Объявляет — FTimespan AllowedTimePerTaskType = AllowedTime / TaskTypeCount;
837 Объявляет — FTimespan UnusedTime = 0;
838 Если (!AddedPaths.IsEmpty())
840   Записывает в UnusedTime значение ProcessAddedPaths(AllowedTimePerTaskType)
843 Если (!AddedAssets.IsEmpty())
845   Записывает в UnusedTime значение ProcessAddedAssets(AllowedTimePerTaskType + UnusedTime)
848 Если (!UpdatedAssets.IsEmpty())
850   Вызывает ProcessUpdatedAssets(AllowedTimePerTaskType + UnusedTime)
```

<a id="sym-236641"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::RecordAssetDataStats

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.cpp, строка 854 · function

```
void UE::Editor::AssetData::Private::FTedsAssetData::RecordAssetDataStats()
```

AST · строки 854–908

```
856 Ветка препроцессора — #if COUNTERSTRACE_ENABLED
858   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTedsAssetData::RecordAssetDataStats)
860   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_PathAddsRemaining, AddedPaths.Num())
861   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_AssetAddsRemaining, AddedAssets.Num())
862   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_AssetUpdatesRemaining, UpdatedAssets.Num())
864   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_PathAddsRemaining, AddedPaths.Num())
865   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetAddsRemaining, AddedAssets.Num())
866   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetUpdatesRemaining, UpdatedAssets.Num())
868   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_PathAddBatchSize, LastAddedPathBatchSize)
869   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_AssetAddBatchSize, LastAddedAssetBatchSize)
870   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_AssetUpdateBatchSize, LastUpdatedAssetBatchSize)
872   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_PathAddBatchSize, LastAddedPathBatchSize)
873   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetAddBatchSize, LastAddedAssetBatchSize)
874   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetUpdateBatchSize, LastUpdatedAssetBatchSize)
876   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_PathAddBatchSizeReceived, ProcessedAddedPathBatchSize.load())
877   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_AssetAddBatchSizeReceived, ProcessedAddedAssetBatchSize.load())
878   Вызывает SET_DWORD_STAT(STAT_TedsAssetData_AssetUpdateBatchSizeReceived, ProcessedUpdatedAssetBatchSize.load())
880   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_PathAddBatchSizeReceived, ProcessedAddedPathBatchSize.load())
881   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetAddBatchSizeReceived, ProcessedAddedAssetBatchSize.load())
882   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetUpdateBatchSizeReceived, ProcessedUpdatedAssetBatchSize.load())
884   Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_PathAddAvgTime, AvgTimePerProcessedPathAdd / ETimespan::TicksPerMillisecond)
885   Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_AssetAddAvgTime, AvgTimePerProcessedAssetAdd / ETimespan::TicksPerMillisecond)
886   Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_AssetUpdateAvgTime, AvgTimePerProcessedAssetUpdate / ETimespan::TicksPerMillisecond)
888   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_PathAddAvgTime, AvgTimePerProcessedPathAdd / ETimespan::TicksPerMillisecond)
889   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetAddAvgTime, AvgTimePerProcessedAssetAdd / ETimespan::TicksPerMillisecond)
890   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetUpdateAvgTime, AvgTimePerProcessedAssetUpdate / ETimespan::TicksPerMillisecond)
892   Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_PathAddBatchLastDuration, FTimespan::FromSeconds(FPlatformTime::ToSeconds64(ProcessPathAddEndTime - ProcessPathAddStartTime)).GetTotalMilliseconds())
893   Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_AssetAddBatchLastDuration, FTimespan::FromSeconds(FPlatformTime::ToSeconds64(ProcessAssetAddEndTime - ProcessAssetAddStartTime)).GetTotalMilliseconds())
894   Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_AssetUpdateBatchLastDuration, FTimespan::FromSeconds(FPlatformTime::ToSeconds64(ProcessAssetUpdateEndTime - ProcessAssetUpdateStartTime)).GetTotalMilliseconds())
896   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_PathAddBatchLastDuration, FTimespan::FromSeconds(FPlatformTime::ToSeconds64(ProcessPathAddEndTime - ProcessPathAddStartTime)).GetTotalMilliseconds())
897   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetAddBatchLastDuration, FTimespan::FromSeconds(FPlatformTime::ToSeconds64(ProcessAssetAddEndTime - ProcessAssetAddStartTime)).GetTotalMilliseconds())
898   Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_AssetUpdateBatchLastDuration, FTimespan::FromSeconds(FPlatformTime::ToSeconds64(ProcessAssetUpdateEndTime - ProcessAssetUpdateStartTime)).GetTotalMilliseconds())
900   Если ((AddedPaths.Num() + AddedAssets.Num() + UpdatedAssets.Num()) > 0)
902     Вызывает SET_FLOAT_STAT(STAT_TedsAssetData_TotalProcessingTime, FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ProcessingStartTime))
904     Вызывает TRACE_COUNTER_SET(COUNTER_TedsAssetData_TotalProcessingTime, FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ProcessingStartTime))
```

<a id="sym-236642"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::FTedsAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 26 · prototype

```
UE::Editor::AssetData::Private::FTedsAssetData::FTedsAssetData(UE::Editor::DataStorage::ICoreProvider & InDatabase)
```

[Разбор связанной реализации](symbols-0237.md#sym-236607)

<a id="sym-236643"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 28 · prototype

```
UE::Editor::AssetData::Private::FTedsAssetData::~FTedsAssetData()
```

[Разбор связанной реализации](symbols-0237.md#sym-236608)

<a id="sym-236644"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::Initialize

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 30 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::Initialize()
```

[Разбор связанной реализации](symbols-0237.md#sym-236611)

<a id="sym-236645"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::StartProcessing

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 31 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::StartProcessing()
```

[Разбор связанной реализации](symbols-0237.md#sym-236617)

<a id="sym-236646"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::PauseProcessing

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 32 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::PauseProcessing()
```

[Разбор связанной реализации](symbols-0237.md#sym-236618)

<a id="sym-236647"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAllEvents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 34 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::ProcessAllEvents()
```

[Разбор связанной реализации](symbols-0237.md#sym-236619)

<a id="sym-236648"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnARScanStarted

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 37 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnARScanStarted()
```

[Разбор связанной реализации](symbols-0237.md#sym-236620)

<a id="sym-236649"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnARScanEnded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 38 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnARScanEnded()
```

[Разбор связанной реализации](symbols-0237.md#sym-236621)

<a id="sym-236650"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 40 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsAdded(TConstArrayView<FAssetData> InAssetsAdded)
```

[Разбор связанной реализации](symbols-0237.md#sym-236622)

<a id="sym-236651"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 41 · prototype

```
FTimespan UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedAssets(const FTimespan & AllowedTime)
```

[Разбор связанной реализации](symbols-0237.md#sym-236623)

<a id="sym-236652"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 43 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsRemoved(TConstArrayView<FAssetData> InAssetsRemoved)
```

[Разбор связанной реализации](symbols-0237.md#sym-236626)

<a id="sym-236653"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 45 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated(TConstArrayView<FAssetData> InAssetsUpdated)
```

[Разбор связанной реализации](symbols-0237.md#sym-236627)

<a id="sym-236654"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdatedOnDisk

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 46 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdatedOnDisk(TConstArrayView<FAssetData> InAssetsUpdated)
```

[Разбор связанной реализации](symbols-0237.md#sym-236628)

<a id="sym-236655"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated_Impl

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 47 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetsUpdated_Impl(TConstArrayView<FAssetData> InAssetsUpdated)
```

[Разбор связанной реализации](symbols-0237.md#sym-236629)

<a id="sym-236656"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessUpdatedAssets

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 48 · prototype

```
FTimespan UE::Editor::AssetData::Private::FTedsAssetData::ProcessUpdatedAssets(const FTimespan & AllowedTime)
```

[Разбор связанной реализации](symbols-0237.md#sym-236630)

<a id="sym-236657"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnAssetRenamed

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 50 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnAssetRenamed(const FAssetData & InAsset,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0237.md#sym-236631)

<a id="sym-236658"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnPathsAdded

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 52 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnPathsAdded(TConstArrayView<FStringView> InPathsAdded)
```

[Разбор связанной реализации](symbols-0237.md#sym-236632)

<a id="sym-236659"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 53 · prototype

```
FTimespan UE::Editor::AssetData::Private::FTedsAssetData::ProcessAddedPaths(const FTimespan & AllowedTIme)
```

[Разбор связанной реализации](symbols-0237.md#sym-236634)

<a id="sym-236660"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnPathsRemoved

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 55 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnPathsRemoved(TConstArrayView<FStringView> InPathsRemoved)
```

[Разбор связанной реализации](symbols-0237.md#sym-236637)

<a id="sym-236661"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::OnDatabaseUpdate

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 57 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::OnDatabaseUpdate()
```

[Разбор связанной реализации](symbols-0237.md#sym-236638)

<a id="sym-236662"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::UpdateAvgProcessedTime

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 59 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::UpdateAvgProcessedTime(double & OutAverageTime,uint64 LatestStartTime,uint64 LatestEndTime,int32 LastBatchSize)
```

[Разбор связанной реализации](symbols-0237.md#sym-236639)

<a id="sym-236663"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::ProcessTaskQueues

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 61 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::ProcessTaskQueues(const FTimespan AllowedTime)
```

[Разбор связанной реализации](symbols-0237.md#sym-236640)

<a id="sym-236664"></a>

## UE::Editor::AssetData::Private::FTedsAssetData::RecordAssetDataStats

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetData.h, строка 63 · prototype

```
void UE::Editor::AssetData::Private::FTedsAssetData::RecordAssetDataStats()
```

[Разбор связанной реализации](symbols-0237.md#sym-236641)

<a id="sym-236665"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 16 · function

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName()
```

AST · строки 16–16

```
16 Возвращает ThumbnailStatus
```

<a id="sym-236666"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 17 · function

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName()
```

AST · строки 17–17

```
17 Возвращает ThumbnailFadeIn
```

<a id="sym-236667"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 18 · function

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName()
```

AST · строки 18–18

```
18 Возвращает ThumbnailHintText
```

<a id="sym-236668"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 19 · function

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName()
```

AST · строки 19–19

```
19 Возвращает ThumbnailRealTimeOnHovered
```

<a id="sym-236669"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailSizeOffsetMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 20 · function

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailSizeOffsetMetaDataName()
```

AST · строки 20–20

```
20 Возвращает ThumbnailSizeOffset
```

<a id="sym-236670"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailCanDisplayEditModePrimitiveTools

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 21 · function

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailCanDisplayEditModePrimitiveTools()
```

AST · строки 21–21

```
21 Возвращает ThumbnailCanDisplayEditModePrimitiveTools
```

<a id="sym-236671"></a>

## TedsAssetDataHelper::TableView::GetWidgetTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 28 · function

```
FName TedsAssetDataHelper::TableView::GetWidgetTableName()
```

AST · строки 28–28

```
28 Возвращает TableViewerWidgetTableName
```

<a id="sym-236672"></a>

## TedsAssetDataHelper::RemoveSlashFromStart

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 31 · function

```
FString TedsAssetDataHelper::RemoveSlashFromStart(const FString & InStringToModify)
```

AST · строки 31–55

```
33 Объявляет — FString StringToReturn = InStringToModify;
34 Объявляет — int32 StartingSlashToRemoveIndex = INDEX_NONE;
36 Цикл — for (int32 Index = 0; Index < StringToReturn.Len(); ++Index)
38   Если (StringToReturn[Index] == TEXT('/'))
41     Записывает в StartingSlashToRemoveIndex значение Index + 1
43   Иначе
45     Выходит из ближайшего цикла или switch — break;
49 Если (StartingSlashToRemoveIndex != INDEX_NONE)
51   Записывает в StringToReturn значение StringToReturn.RightChop(StartingSlashToRemoveIndex)
54 Возвращает StringToReturn
```

<a id="sym-236673"></a>

## TedsAssetDataHelper::RemoveAllFromLastSlash

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataHelper.cpp, строка 57 · function

```
FString TedsAssetDataHelper::RemoveAllFromLastSlash(const FString & InStringToModify)
```

AST · строки 57–68

```
59 Объявляет — int32 LastSlashToRemoveIndex = INDEX_NONE;
60 Вызывает InStringToModify.FindLastChar(TEXT('/'), LastSlashToRemoveIndex)
62 Если (LastSlashToRemoveIndex != INDEX_NONE)
64   Возвращает InStringToModify.Left(LastSlashToRemoveIndex)
67 Возвращает InStringToModify
```

<a id="sym-236674"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(UE::Editor::AssetData::FTedsAssetDataModule,TedsAssetData)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-236675"></a>

## UE::Editor::AssetData::Private::__anon4062841b0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 21 · function

```
UE::Editor::AssetData::Private::__anon4062841b0102(IConsoleVariable* Variable)
```

Лямбда AST · строки 21–33

```
20 Захват лямбды — []
22 Объявляет — const bool bIsEnabled = Variable->GetBool();
23 Объявляет — FTedsAssetDataModule& Module = FTedsAssetDataModule::GetChecked();
25 Если (bIsEnabled)
27   Вызывает Module.EnableTedsAssetRegistryStorage()
29 Иначе
31   Вызывает Module.DisableTedsAssetRegistryStorage()
```

<a id="sym-236676"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 36 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::StartupModule()
```

AST · строки 36–42

```
38 Если (Private::CVarTEDSAssetDataStorage.GetValueOnGameThread())
40   Вызывает EnableTedsAssetRegistryStorage()
```

<a id="sym-236677"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 44 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::ShutdownModule()
```

AST · строки 44–47

```
46 Вызывает UE::Editor::DataStorage::OnEditorDataStorageFeaturesEnabled().RemoveAll(this)
```

<a id="sym-236678"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::Get

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 49 · function

```
FTedsAssetDataModule * UE::Editor::AssetData::FTedsAssetDataModule::Get()
```

AST · строки 49–52

```
51 Возвращает FModuleManager::Get().LoadModulePtr<FTedsAssetDataModule>(TEXT("TedsAssetData"))
```

<a id="sym-236679"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::GetChecked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 54 · function

```
FTedsAssetDataModule & UE::Editor::AssetData::FTedsAssetDataModule::GetChecked()
```

Границы Ctags · строки 54–57

```
56 Возвращает FModuleManager::Get().LoadModuleChecked<FTedsAssetDataModule>(TEXT("TedsAssetData"))
```

<a id="sym-236680"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::EnableTedsAssetRegistryStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 59 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::EnableTedsAssetRegistryStorage()
```

AST · строки 59–79

```
61 Объявляет — using namespace UE::Editor::DataStorage;
62 Если (!AssetRegistryStorage)
64   Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("TypedElementFramework"))
65   Если (AreEditorDataStorageFeaturesEnabled())
67     Вызывает InitAssetRegistryStorage()
69   Иначе
71     Вызывает OnEditorDataStorageFeaturesEnabled().AddRaw(this, &FTedsAssetDataModule::InitAssetRegistryStorage)
74   Если (!Private::CVarTEDSAssetDataStorage.GetValueOnGameThread())
76     Вызывает Private::CVarTEDSAssetDataStorage.AsVariable()->Set(true)
```

<a id="sym-236681"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::DisableTedsAssetRegistryStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 81 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::DisableTedsAssetRegistryStorage()
```

AST · строки 81–92

```
83 Если (AssetRegistryStorage)
85   Вызывает AssetRegistryStorage.Reset()
87   Если (Private::CVarTEDSAssetDataStorage.GetValueOnGameThread())
89     Вызывает Private::CVarTEDSAssetDataStorage.AsVariable()->Set(false)
```

<a id="sym-236682"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::IsTedsAssetRegistryStorageEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 94 · function

```
bool UE::Editor::AssetData::FTedsAssetDataModule::IsTedsAssetRegistryStorageEnabled() const
```

Возвращает результат AssetRegistryStorage.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает AssetRegistryStorage.IsValid()
```

<a id="sym-236683"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::ProcessDependentEvents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 99 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::ProcessDependentEvents()
```

AST · строки 99–105

```
101 Если (Private::FTedsAssetData* Storage = AssetRegistryStorage.Get())
103   Вызывает Storage->ProcessAllEvents()
```

<a id="sym-236684"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::InitAssetRegistryStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 107 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::InitAssetRegistryStorage()
```

AST · строки 107–116

```
109 Объявляет — using namespace UE::Editor::DataStorage;
110 Объявляет — ICoreProvider& MutableDataStorage = *GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
112 Записывает в AssetDataCBDataSource значение MakeUnique<Private::FTedsAssetDataCBDataSource>(MutableDataStorage)
113 Записывает в AssetRegistryStorage значение MakeUnique<Private::FTedsAssetData>(MutableDataStorage)
115 Вызывает OnAssetRegistryStorageInitDelegate.Broadcast()
```

<a id="sym-236685"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::EnableAssetDataMetadataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 118 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::EnableAssetDataMetadataStorage()
```

AST · строки 118–124

```
120 Если (AssetDataCBDataSource)
122   Вызывает AssetDataCBDataSource->EnableMetadataStorage(true)
```

<a id="sym-236686"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::DisableAssetDataMetadataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 126 · function

```
void UE::Editor::AssetData::FTedsAssetDataModule::DisableAssetDataMetadataStorage()
```

AST · строки 126–132

```
128 Если (AssetDataCBDataSource)
130   Вызывает AssetDataCBDataSource->EnableMetadataStorage(false)
```

<a id="sym-236687"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::OnAssetRegistryStorageInit

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.cpp, строка 134 · function

```
FSimpleMulticastDelegate & UE::Editor::AssetData::FTedsAssetDataModule::OnAssetRegistryStorageInit()
```

Границы Ctags · строки 134–137

```
136 Возвращает OnAssetRegistryStorageInitDelegate
```

<a id="sym-236688"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 21 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::StartupModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236676)

<a id="sym-236689"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 22 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0237.md#sym-236677)

<a id="sym-236690"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::Get

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 24 · prototype

```
FTedsAssetDataModule * UE::Editor::AssetData::FTedsAssetDataModule::Get()
```

[Разбор связанной реализации](symbols-0237.md#sym-236678)

<a id="sym-236691"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::GetChecked

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 25 · prototype

```
FTedsAssetDataModule & UE::Editor::AssetData::FTedsAssetDataModule::GetChecked()
```

[Разбор связанной реализации](symbols-0237.md#sym-236679)

<a id="sym-236692"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::EnableTedsAssetRegistryStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 26 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::EnableTedsAssetRegistryStorage()
```

[Разбор связанной реализации](symbols-0237.md#sym-236680)

<a id="sym-236693"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::DisableTedsAssetRegistryStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 27 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::DisableTedsAssetRegistryStorage()
```

[Разбор связанной реализации](symbols-0237.md#sym-236681)

<a id="sym-236694"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::IsTedsAssetRegistryStorageEnabled

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 28 · prototype

```
bool UE::Editor::AssetData::FTedsAssetDataModule::IsTedsAssetRegistryStorageEnabled() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236682)

<a id="sym-236695"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::EnableAssetDataMetadataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 29 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::EnableAssetDataMetadataStorage()
```

[Разбор связанной реализации](symbols-0237.md#sym-236685)

<a id="sym-236696"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::DisableAssetDataMetadataStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 30 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::DisableAssetDataMetadataStorage()
```

[Разбор связанной реализации](symbols-0237.md#sym-236686)

<a id="sym-236697"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::OnAssetRegistryStorageInit

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 31 · prototype

```
FSimpleMulticastDelegate & UE::Editor::AssetData::FTedsAssetDataModule::OnAssetRegistryStorageInit()
```

[Разбор связанной реализации](symbols-0237.md#sym-236687)

<a id="sym-236698"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::ProcessDependentEvents

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 37 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::ProcessDependentEvents()
```

[Разбор связанной реализации](symbols-0237.md#sym-236683)

Комментарий исходника

```
Process now any pending event that might make the Teds database out of sync with the asset registry.
Note: This isn't needed when using the editor so it should be only called by the automation scripts that need it to avoid creating some unneeded stalls.
```

<a id="sym-236699"></a>

## UE::Editor::AssetData::FTedsAssetDataModule::InitAssetRegistryStorage

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/TedsAssetDataModule.h, строка 40 · prototype

```
void UE::Editor::AssetData::FTedsAssetDataModule::InitAssetRegistryStorage()
```

[Разбор связанной реализации](symbols-0237.md#sym-236684)

<a id="sym-236700"></a>

## UDiskSizeWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.cpp, строка 14 · function

```
void UDiskSizeWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 14–19

```
17 Объявляет — using namespace UE::Editor::DataStorage::Queries;
18 Вызывает DataStorageUi.RegisterWidgetFactory<FDiskSizeWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FDiskSizeColumn>())
```

<a id="sym-236701"></a>

## FDiskSizeWidgetConstructor::FDiskSizeWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.cpp, строка 21 · function

```
FDiskSizeWidgetConstructor::FDiskSizeWidgetConstructor()
```

AST · строки 21–24

```
22 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
23 Пустое тело функции.
```

<a id="sym-236702"></a>

## FDiskSizeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.cpp, строка 26 · function

```
TSharedPtr<SWidget> FDiskSizeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 26–43

```
30 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
32 Объявляет — static const FMargin ColumnItemPadding(5, 0, 5, 0);
34 Возвращает SNew(SBox) .Padding(ColumnItemPadding) [ SNew(STextBlock) .Text(Binder.BindData(&FDiskSizeColumn::DiskSize, [](int64 DiskSize) { return FText::AsMemory(DiskSize); })) ]
```

<a id="sym-236703"></a>

## FDiskSizeWidgetConstructor::CreateWidget::__anonf6a526750102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.cpp, строка 39 · function

```
FDiskSizeWidgetConstructor::CreateWidget::__anonf6a526750102(int64 DiskSize)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Возвращает FText::AsMemory(DiskSize)
```

<a id="sym-236704"></a>

## UDiskSizeWidgetFactory::~UDiskSizeWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.h, строка 18 · prototype

```
UDiskSizeWidgetFactory::~UDiskSizeWidgetFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236705"></a>

## UDiskSizeWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.h, строка 20 · prototype

```
void UDiskSizeWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236700)

<a id="sym-236706"></a>

## FDiskSizeWidgetConstructor::FDiskSizeWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.h, строка 31 · prototype

```
FDiskSizeWidgetConstructor::FDiskSizeWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236701)

<a id="sym-236707"></a>

## FDiskSizeWidgetConstructor::~FDiskSizeWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.h, строка 32 · prototype

```
FDiskSizeWidgetConstructor::~FDiskSizeWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236708"></a>

## FDiskSizeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataDiskSizeWidget.h, строка 34 · prototype

```
TSharedPtr<SWidget> FDiskSizeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236702)

<a id="sym-236709"></a>

## UAssetDataItemTypeWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.cpp, строка 21 · function

```
void UAssetDataItemTypeWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 21–27

```
24 Объявляет — using namespace UE::Editor::DataStorage::Queries;
25 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetDataItemTypeWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FAssetClassColumn>() || TColumn<FFolderTag>())
```

<a id="sym-236710"></a>

## FAssetDataItemTypeWidgetConstructor::FAssetDataItemTypeWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.cpp, строка 29 · function

```
FAssetDataItemTypeWidgetConstructor::FAssetDataItemTypeWidgetConstructor()
```

AST · строки 29–32

```
30 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
31 Пустое тело функции.
```

<a id="sym-236711"></a>

## FAssetDataItemTypeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.cpp, строка 34 · function

```
TSharedPtr<SWidget> FAssetDataItemTypeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 34–68

```
39 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
40 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetBinder(WidgetRow, DataStorage);
42 Объявляет — const bool bIsFolder = DataStorage->HasColumns<FFolderTag>(TargetRow);
44 Возвращает SNew(STextBlock) .Font(WidgetBinder.BindData(&FFontStyleColumn_Experimental::FontInfo, FAppStyle::GetFontStyle("NormalFont"))) .Visibility(WidgetBinder.BindData(&FWidgetVisibilityColumn_Experimental::Visibility, EVisibility::Visible)) .OverflowPolicy(WidgetBinder.BindData(&FTextOverflowPolicyColumn_Experimental::OverflowPolicy, ETextOverflowPolicy::Ellipsis).Get()) .ColorAndOpacity(WidgetBinder.BindEventAttribute(&FOnGetWidgetColorAndOpacityColumn_Experimental::OnGetWidgetColorAndOpacity, FSlateColor::UseForeground())) .Text(Binder.BindData(&FAssetClassColumn::ClassPath, [bIsFolder](FTopLevelAssetPath InClassPath) { if (bIsFolder) { return LOCTEXT("AssetClassFolder", "Folder"); } if (const UAssetDefinitionRegistry* AssetDefinitionRegistry = UAssetDefinitionRegistry::Get()) { if (const UClass* FoundClass = FindObject<UClass>(InClassPath)) { if (const UAssetDefinition* AssetDefinition = AssetDefinitionRegistry->GetAssetDefinitionForClass(FoundClass)) { return AssetDefinition->GetAssetDisplayName(); } } } return LOCTEXT("AssetClass_Invalid", "Invalid or not found"); }))
```

<a id="sym-236712"></a>

## FAssetDataItemTypeWidgetConstructor::CreateWidget::__anoncfc67c400102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.cpp, строка 50 · function

```
FAssetDataItemTypeWidgetConstructor::CreateWidget::__anoncfc67c400102(FTopLevelAssetPath InClassPath)
```

Лямбда AST · строки 50–67

```
49 Захват лямбды — [bIsFolder]
51 Если (bIsFolder)
53   Возвращает LOCTEXT("AssetClassFolder", "Folder")
56 Если (const UAssetDefinitionRegistry* AssetDefinitionRegistry = UAssetDefinitionRegistry::Get())
58   Если (const UClass* FoundClass = FindObject<UClass>(InClassPath))
60     Если (const UAssetDefinition* AssetDefinition = AssetDefinitionRegistry->GetAssetDefinitionForClass(FoundClass))
62       Возвращает AssetDefinition->GetAssetDisplayName()
66 Возвращает LOCTEXT("AssetClass_Invalid", "Invalid or not found")
```

<a id="sym-236713"></a>

## UAssetDataItemTypeWidgetFactory::~UAssetDataItemTypeWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.h, строка 16 · prototype

```
UAssetDataItemTypeWidgetFactory::~UAssetDataItemTypeWidgetFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236714"></a>

## UAssetDataItemTypeWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.h, строка 18 · prototype

```
void UAssetDataItemTypeWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236709)

<a id="sym-236715"></a>

## FAssetDataItemTypeWidgetConstructor::FAssetDataItemTypeWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.h, строка 29 · prototype

```
FAssetDataItemTypeWidgetConstructor::FAssetDataItemTypeWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236710)

<a id="sym-236716"></a>

## FAssetDataItemTypeWidgetConstructor::~FAssetDataItemTypeWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.h, строка 30 · prototype

```
FAssetDataItemTypeWidgetConstructor::~FAssetDataItemTypeWidgetConstructor()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236717"></a>

## FAssetDataItemTypeWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataItemTypeWidget.h, строка 32 · prototype

```
TSharedPtr<SWidget> FAssetDataItemTypeWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236711)

<a id="sym-236718"></a>

## UAssetDataLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 22 · function

```
void UAssetDataLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 22–29

```
25 Объявляет — using namespace UE::Editor::DataStorage::Queries;
26 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetDataLabelWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None).GeneratePurposeID()), TColumn<FAssetNameColumn>() && (TColumn<FAssetTag>() || TColumn<FAssetPathColumn_Experimental>()))
```

<a id="sym-236719"></a>

## FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 31 · function

```
FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor()
```

AST · строки 31–34

```
32 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
33 Пустое тело функции.
```

<a id="sym-236720"></a>

## FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 36 · function

```
FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor(const UScriptStruct * TypeInfo)
```

AST · строки 36–39

```
37 Инициализирует — : FSimpleWidgetConstructor(TypeInfo)
38 Пустое тело функции.
```

<a id="sym-236721"></a>

## FAssetDataLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 41 · function

```
TSharedPtr<SWidget> FAssetDataLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 41–154

```
46 Объявляет — using namespace UE::Editor::DataStorage;
47 Если (DataStorage->IsRowAvailable(TargetRow))
49   Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
51   Объявляет — bool bIsAsset = DataStorage->HasColumns<FAssetDataColumn_Experimental>(TargetRow);
53   Объявляет — TAttribute<FSlateColor> ColorAndOpacityAttribute;
54   Объявляет — TAttribute<const FSlateBrush*> FolderImage;
57   Объявляет — UE::Editor::DataStorage::RowHandle LabelPurposeName = DataStorageUi->FindPurpose(DataStorageUi->GetGeneralWidgetPurposeID());
59   Объявляет — IUiProvider::FWidgetConstructorPtr OutLabelWidgetConstructorPtr;
61   Объявляет — auto AssignLabelWidgetToColumn = [&OutLabelWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutLabelWidgetConstructorPtr = MoveTemp(WidgetConstructor); return false; };
67   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> LabelColumns = GetLabelColumns();
68   Вызывает DataStorageUi->CreateWidgetConstructors(LabelPurposeName, IUiProvider::EMatchApproach::ExactMatch, LabelColumns, Arguments, AssignLabelWidgetToColumn)
70   Объявляет — TSharedPtr<SWidget> LabelWidget = SNullWidget::NullWidget;
71   Если (OutLabelWidgetConstructorPtr)
73     Записывает в LabelWidget значение DataStorageUi->ConstructWidget(WidgetRow, *OutLabelWidgetConstructorPtr, Arguments)
76   Если (!LabelWidget.IsValid())
78     Записывает в LabelWidget значение SNullWidget::NullWidget
82   Если (bIsAsset)
84     Записывает в ColorAndOpacityAttribute значение Binder.BindData(&FAssetDataColumn_Experimental::AssetData, [](const FAssetData& AssetData) { if(const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(AssetData)) { return FSlateColor(AssetDefinition->GetAssetColor()); } return FSlateColor::UseForeground(); })
95   Иначе
97     Записывает в FolderImage значение Binder.BindData(&FFolderTypeColumn_Experimental::FolderType, [] (EFolderType InFolderType) { // Default values switch (InFolderType) { case EFolderType::Developer: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedDeveloper"))); case EFolderType::PluginRoot: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedPluginRoot"))); // TODO: Cpp and Virtual are not currently checked, see TedsAssetData PopulatePathDataTableRow for more info case EFolderType::Code: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedCode"))); case EFolderType::CustomVirtual: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedVirtual"))); case EFolderType::Normal: default: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ColumnViewFolderIcon"))); } })
121     Записывает в ColorAndOpacityAttribute значение Binder.BindData(&FSlateColorColumn::Color, FSlateColor::UseForeground())
124   Объявляет — static const FMargin ColumnItemPadding(5, 0, 5, 0);
126   Возвращает SNew(SBox) .Padding(ColumnItemPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(bIsAsset ? FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ColumnViewAssetIcon"))) : FolderImage) .ColorAndOpacity(ColorAndOpacityAttribute) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) .Size(FVector2D(5.0f, 0.0f)) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ LabelWidget.ToSharedRef() ] ]
150 Иначе
152   Возвращает SNullWidget::NullWidget
```

<a id="sym-236722"></a>

## FAssetDataLabelWidgetConstructor::CreateWidget::__anond80a972f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 62 · function

```
FAssetDataLabelWidgetConstructor::CreateWidget::__anond80a972f0102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [&OutLabelWidgetConstructorPtr]
63 Записывает в OutLabelWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
64 Возвращает false
```

<a id="sym-236723"></a>

## FAssetDataLabelWidgetConstructor::CreateWidget::__anond80a972f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 85 · function

```
FAssetDataLabelWidgetConstructor::CreateWidget::__anond80a972f0202(const FAssetData& AssetData)
```

Лямбда AST · строки 85–92

```
84 Захват лямбды — []
86 Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForAsset(AssetData))
88   Возвращает FSlateColor(AssetDefinition->GetAssetColor())
91 Возвращает FSlateColor::UseForeground()
```

<a id="sym-236724"></a>

## FAssetDataLabelWidgetConstructor::CreateWidget::__anond80a972f0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 98 · function

```
FAssetDataLabelWidgetConstructor::CreateWidget::__anond80a972f0302(EFolderType InFolderType)
```

Лямбда AST · строки 98–119

```
97 Захват лямбды — []
100 Выбор ветви — switch (InFolderType)
102   Ветка EFolderType::Developer
103     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedDeveloper")))
105   Ветка EFolderType::PluginRoot
106     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedPluginRoot")))
109   Ветка EFolderType::Code
110     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedCode")))
112   Ветка EFolderType::CustomVirtual
113     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.AssetTreeFolderClosedVirtual")))
115   Ветка EFolderType::Normal
116   Ветка default
117     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ColumnViewFolderIcon")))
```

<a id="sym-236725"></a>

## FAssetDataLabelWidgetConstructor::GetLabelColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataLabelWidget.cpp, строка 156 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetDataLabelWidgetConstructor::GetLabelColumns()
```

AST · строки 156–160

```
158 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> LabelColumns({ TWeakObjectPtr(FAssetNameColumn::StaticStruct()) });
159 Возвращает LabelColumns
```

<a id="sym-236726"></a>

## ThumbnailHelper::GetBinderForColumn

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 33 · function

```
UE::Editor::DataStorage::FAttributeBinder ThumbnailHelper::GetBinderForColumn(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::RowHandle WidgetRow,UE::Editor::DataStorage::RowHandle ParentWidgetRow)
```

AST · строки 33–41

```
38 Возвращает DataStorage->IsRowAvailable(ParentWidgetRow) && !DataStorage->GetColumn<InColumnType>(WidgetRow) ? UE::Editor::DataStorage::FAttributeBinder(ParentWidgetRow, DataStorage) : UE::Editor::DataStorage::FAttributeBinder(WidgetRow, DataStorage)
```

<a id="sym-236727"></a>

## Private::IsTopLevelFolder

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 46 · function

```
bool Private::IsTopLevelFolder(const FStringView InFolderPath)
```

AST · строки 46–61

```
48 Объявляет — int32 SlashCount = 0;
49 Перебор — for (const TCHAR PathChar : InFolderPath)
51   Если (PathChar == TEXT('/'))
53     Если (++SlashCount > 1)
55       Выходит из ближайшего цикла или switch — break;
60 Возвращает SlashCount == 1
```

<a id="sym-236728"></a>

## Private::AddToToolTipInfoBox

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 63 · function

```
void Private::AddToToolTipInfoBox(const TSharedRef<SVerticalBox> & InfoBox,const FText & Key,const FText & Value)
```

AST · строки 63–88

```
65 Операция — InfoBox->AddSlot() .Padding(0.f, 0.f, 0.f, 6.f) .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ContentBrowser.Tooltip.EntryFont")) .Text(FText::Format(NSLOCTEXT("AssetThumbnailToolTip", "AssetViewTooltipFormat", "{0}:"), Key)) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ContentBrowser.Tooltip.EntryFont")) .ColorAndOpacity(FStyleColors::White) .Text(Value) ] ]
```

<a id="sym-236729"></a>

## Private::GetFolderTooltip

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 90 · function

```
TSharedRef<SWidget> Private::GetFolderTooltip(UE::Editor::DataStorage::ICoreProvider * InDataStorage,UE::Editor::DataStorage::RowHandle InTargetRow,TAttribute<const FSlateBrush * > InFolderImage)
```

AST · строки 90–199

```
92 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(InTargetRow, InDataStorage);
95 Объявляет — TSharedRef<SVerticalBox> InfoBox = SNew(SVerticalBox);
97 Если (const FAssetPathColumn_Experimental* AssetPathColumn = InDataStorage->GetColumn<FAssetPathColumn_Experimental>(InTargetRow))
99   Объявляет — const FText FolderPath = FText::FromName(AssetPathColumn->Path);
100   Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TileViewTooltipPath", "Path"), FolderPath)
103 Если (const FAssetPathColumn_Experimental* InternalPathColumn = InDataStorage->GetColumn<FAssetPathColumn_Experimental>(InTargetRow))
105   Объявляет — const FName InternalPath = InternalPathColumn->Path;
106   Если (!InternalPath.IsNone())
108     Объявляет — FNameBuilder FolderPathBuilder(InternalPath);
109     Если (IsTopLevelFolder(FStringView(FolderPathBuilder)))
111       Объявляет — FStringView PluginName(FolderPathBuilder);
112       Вызывает PluginName.RightChopInline(1)
114       Если (TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName))
116         Если (Plugin->GetDescriptor().Description.Len() > 0)
118           Вызывает AddToToolTipInfoBox(InfoBox, LOCTEXT("TileViewTooltipPluginDescription", "Plugin Description"), FText::FromString(Plugin->GetDescriptor().Description))
125 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 0.f, 0.f, 6.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Binder.BindData(&FAssetNameColumn::Name, [] (FName InName) { return FText::FromString(TedsAssetDataHelper::RemoveSlashFromStart(InName.ToString())); })) .ColorAndOpacity(FStyleColors::White) .Font(FAppStyle::GetFontStyle("ContentBrowser.Tooltip.EntryFont")) ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0.f, 0.f, 4.f, 0.f) [ SNew(SBox) .WidthOverride(16.f) .HeightOverride(16.f) [ SNew(SImage) .ColorAndOpacity(Binder.BindData(&FSlateColorColumn::Color)) .Image(InFolderImage) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("ContentBrowser.Tooltip.EntryFont")) .Text(LOCTEXT("FolderNameBracketedLabel", "Folder")) ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.f,6.f)) .AutoHeight() [ SNew(SSeparator) .Orientation(Orient_Horizontal) .Thickness(1.f) .ColorAndOpacity(COLOR("#484848FF")) .SeparatorImage(FAppStyle::Get().GetBrush("WhiteBrush")) ] + SVerticalBox::Slot() .AutoHeight() [ InfoBox ]
```

<a id="sym-236730"></a>

## Private::GetFolderTooltip::__anon8b4041f30102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 144 · function

```
Private::GetFolderTooltip::__anon8b4041f30102(FName InName)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — []
145 Возвращает FText::FromString(TedsAssetDataHelper::RemoveSlashFromStart(InName.ToString()))
```

<a id="sym-236731"></a>

## Private::SFolderItemToolTip::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 204 · function

```
Private::SFolderItemToolTip::SLATE_BEGIN_ARGS(SFolderItemToolTip)
```

AST · строки 204–205

```
205 Пустое тело функции.
```

<a id="sym-236732"></a>

## Private::SFolderItemToolTip::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 207 · function

```
Private::SFolderItemToolTip::SLATE_ARGUMENT(UE::Editor::DataStorage::RowHandle,TargetRow)
```

Границы Ctags · строки 207–225

```
216 Записывает в DataStorage значение InArgs._DataStorage
217 Записывает в TargetRow значение InArgs._TargetRow
218 Записывает в WidgetRow значение InArgs._WidgetRow
219 Записывает в FolderImage значение InArgs._FolderImage
221 Вызывает SToolTip::Construct( SToolTip::FArguments() .TextMargin(FMargin(12.f, 8.f, 12.f, 2.f)) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.Tooltip.Border")))
```

<a id="sym-236733"></a>

## Private::SFolderItemToolTip::IsEmpty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 228 · function

```
bool Private::SFolderItemToolTip::IsEmpty() const
```

AST · строки 228–234

```
230 Возвращает TargetRow == UE::Editor::DataStorage::InvalidRowHandle || WidgetRow == UE::Editor::DataStorage::InvalidRowHandle || DataStorage == nullptr || !FolderImage.IsSet()
```

<a id="sym-236734"></a>

## Private::SFolderItemToolTip::OnOpening

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 236 · function

```
void Private::SFolderItemToolTip::OnOpening()
```

AST · строки 236–245

```
238 Вызывает SetContentWidget(Private::GetFolderTooltip(DataStorage, TargetRow, FolderImage))
241 Если (FLocalWidgetTooltipColumn_Experimental* WidgetTooltipColumn = DataStorage->GetColumn<FLocalWidgetTooltipColumn_Experimental>(WidgetRow))
243   Записывает в WidgetTooltipColumn->Tooltip значение SharedThis(this)
```

<a id="sym-236735"></a>

## Private::SFolderItemToolTip::OnClosed

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 247 · function

```
void Private::SFolderItemToolTip::OnClosed()
```

Передаёт управление ResetContentWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает ResetContentWidget()
```

<a id="sym-236736"></a>

## UAssetThumbnailWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 260 · function

```
void UAssetThumbnailWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 260–266

```
262 Вызывает DataStorageUi.RegisterWidgetPurpose( UE::Editor::DataStorage::IUiProvider::FPurposeInfo("ContentBrowser", "Thumbnail", NAME_None, UE::Editor::DataStorage::IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("CBThumbnailPurpose", "Specific purpose display thumbnails in the CB.")))
```

<a id="sym-236737"></a>

## UAssetThumbnailWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 269 · function

```
void UAssetThumbnailWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 269–276

```
272 Объявляет — using namespace UE::Editor::DataStorage::Queries;
273 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetThumbnailWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("ContentBrowser", "Thumbnail", NAME_None).GeneratePurposeID()), TColumn<FAssetTag>() || TColumn<FFolderTag>())
```

<a id="sym-236738"></a>

## FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 278 · function

```
FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor()
```

AST · строки 278–281

```
279 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
280 Пустое тело функции.
```

<a id="sym-236739"></a>

## FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 283 · function

```
FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor(const UScriptStruct * TypeInfo)
```

AST · строки 283–286

```
284 Инициализирует — : FSimpleWidgetConstructor(TypeInfo)
285 Пустое тело функции.
```

<a id="sym-236740"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 288 · function

```
TSharedPtr<SWidget> FAssetThumbnailWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 288–477

```
293 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
294 Объявляет — UE::Editor::DataStorage::FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage);
296 Объявляет — bool bIsAsset = DataStorage->HasColumns<FAssetTag>(TargetRow);
297 Объявляет — UE::Editor::DataStorage::RowHandle ParentWidgetRowHandle = UE::Editor::DataStorage::InvalidRowHandle;
298 Если (FTableRowParentColumn* ParentWidgetRow = DataStorage->GetColumn<FTableRowParentColumn>(WidgetRow))
300   Записывает в ParentWidgetRowHandle значение ParentWidgetRow->Parent
303 Объявляет — float ThumbnailSizeOffset = 0.f;
304 Объявляет — UE::Editor::DataStorage::FMetaDataEntryView ThumbnailSizeOffsetMetaData = Arguments.FindGeneric(TedsAssetDataHelper::MetaDataNames::GetThumbnailSizeOffsetMetaDataName());
305 Если (ThumbnailSizeOffsetMetaData.IsSet() && ThumbnailSizeOffsetMetaData.IsType<double>())
307   Записывает в ThumbnailSizeOffset значение (float)(*ThumbnailSizeOffsetMetaData.TryGetExact<double>())
309 Объявляет — constexpr int32 DefaultThumbnailSize = 64;
312 Объявляет — UE::Editor::DataStorage::FAttributeBinder PaddingBinder = ThumbnailHelper::GetBinderForColumn<FWidgetPaddingColumn_Experimental>(DataStorage, WidgetRow, ParentWidgetRowHandle);
313 Объявляет — UE::Editor::DataStorage::FAttributeBinder SizeBinder = ThumbnailHelper::GetBinderForColumn<FSizeValueColumn_Experimental>(DataStorage, WidgetRow, ParentWidgetRowHandle);
316 Объявляет — const TSharedRef<SBox> ThumbnailBox = SNew(SBox) .Padding(PaddingBinder.BindData(&FWidgetPaddingColumn_Experimental::Padding, FMargin(0.f))) .WidthOverride(SizeBinder.BindData(&FSizeValueColumn_Experimental::SizeValue, [DefaultThumbnailSize, ThumbnailSizeOffset] (float InSizeValue) { const float Size = FMath::IsNearlyZero(InSizeValue) ? DefaultThumbnailSize : InSizeValue; return FOptionalSize(Size + ThumbnailSizeOffset); })) .HeightOverride(SizeBinder.BindData(&FSizeValueColumn_Experimental::SizeValue, [DefaultThumbnailSize, ThumbnailSizeOffset] (float InSizeValue) { const float Size = FMath::IsNearlyZero(InSizeValue) ? DefaultThumbnailSize : InSizeValue; return FOptionalSize(Size + ThumbnailSizeOffset); }));
330 Если (bIsAsset)
333   Объявляет — FAssetData AssetDataToUse = FAssetData();
334   Если (const FAssetDataColumn_Experimental* AssetDataColumn = DataStorage->GetColumn<FAssetDataColumn_Experimental>(TargetRow))
336     Записывает в AssetDataToUse значение AssetDataColumn->AssetData
340   Объявляет — FAssetThumbnailConfig ThumbnailConfig;
341   Объявляет — UE::Editor::DataStorage::FMetaDataEntryView bAllowFadeInMeta = Arguments.FindGeneric(TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName());
342   Если (bAllowFadeInMeta.IsSet() && bAllowFadeInMeta.IsType<bool>())
344     Записывает в ThumbnailConfig.bAllowFadeIn значение *bAllowFadeInMeta.TryGetExact<bool>()
347   Объявляет — UE::Editor::DataStorage::FMetaDataEntryView bAllowHintTextMeta = Arguments.FindGeneric(TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName());
348   Если (bAllowHintTextMeta.IsSet() && bAllowHintTextMeta.IsType<bool>())
350     Записывает в ThumbnailConfig.bAllowHintText значение *bAllowHintTextMeta.TryGetExact<bool>()
353   Объявляет — UE::Editor::DataStorage::FMetaDataEntryView bAllowRealTimeOnHoveredMeta = Arguments.FindGeneric(TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName());
354   Если (bAllowRealTimeOnHoveredMeta.IsSet() && bAllowRealTimeOnHoveredMeta.IsType<bool>())
356     Записывает в ThumbnailConfig.bAllowRealTimeOnHovered значение *bAllowRealTimeOnHoveredMeta.TryGetExact<bool>()
359   Если (DataStorage->HasColumns<FOnGetWidgetSlateBrushColumn_Experimental>(WidgetRow))
361     Записывает в ThumbnailConfig.AssetBorderImageOverride значение WidgetRowBinder.BindEventAttribute(&FOnGetWidgetSlateBrushColumn_Experimental::OnGetWidgetSlateBrush, FAppStyle::GetNoBrush())
366   Записывает в ThumbnailConfig.bForceGenericThumbnail значение !AssetDataToUse.IsValid()
367   Записывает в ThumbnailConfig.AllowAssetSpecificThumbnailOverlay значение !ThumbnailConfig.bForceGenericThumbnail
368   Записывает в ThumbnailConfig.ThumbnailLabel значение EThumbnailLabel::ClassName
370   Записывает в ThumbnailConfig.GenericThumbnailSize значение SizeBinder.BindData(&FSizeValueColumn_Experimental::SizeValue, [DefaultThumbnailSize] (float InThumbnailSize) { return FMath::IsNearlyZero(InThumbnailSize) ? DefaultThumbnailSize : static_cast<int32>(InThumbnailSize); })
377   Объявляет — UE::Editor::DataStorage::FMetaDataEntryView bAllowAssetStatusThumbnailOverlayMeta = Arguments.FindGeneric(TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName());
378   Если (bAllowAssetStatusThumbnailOverlayMeta.IsSet() && bAllowAssetStatusThumbnailOverlayMeta.IsType<bool>())
380     Записывает в ThumbnailConfig.AllowAssetStatusThumbnailOverlay значение *bAllowAssetStatusThumbnailOverlayMeta.TryGetExact<bool>()
382   Записывает в ThumbnailConfig.ShowAssetColor значение true
385   Объявляет — UE::Editor::DataStorage::FMetaDataEntryView bCanDisplayEditModePrimitiveTools = Arguments.FindGeneric(TedsAssetDataHelper::MetaDataNames::GetThumbnailCanDisplayEditModePrimitiveTools());
386   Если (bCanDisplayEditModePrimitiveTools.IsSet() && bCanDisplayEditModePrimitiveTools.IsType<bool>())
388     Записывает в ThumbnailConfig.bCanDisplayEditModePrimitiveTools значение *bCanDisplayEditModePrimitiveTools.TryGetExact<bool>()
391   Объявляет — UE::Editor::DataStorage::FAttributeBinder ThumbnailEditModeBinder = ThumbnailHelper::GetBinderForColumn<FThumbnailEditModeColumn_Experimental>(DataStorage, WidgetRow, ParentWidgetRowHandle);
392   Записывает в ThumbnailConfig.IsEditModeVisible значение ThumbnailEditModeBinder.BindData(&FThumbnailEditModeColumn_Experimental::IsEditModeToggled, [] (bool IsEditModeToggled) { return IsEditModeToggled ? EVisibility::Visible : EVisibility::Collapsed; })
398   Объявляет — constexpr uint32 ThumbnailResolution = 256;
399   Объявляет — const TSharedRef<FAssetThumbnail> AssetThumbnail = MakeShared<FAssetThumbnail>(AssetDataToUse, ThumbnailResolution, ThumbnailResolution, UThumbnailManager::Get().GetSharedThumbnailPool());
401   Объявляет — TSharedRef<SWidget> ThumbnailWidget = AssetThumbnail->MakeThumbnailWidget(ThumbnailConfig);
402   Вызывает ThumbnailBox->SetContent(ThumbnailWidget)
405   Если (FLocalWidgetTooltipColumn_Experimental* WidgetTooltipColumn = DataStorage->GetColumn<FLocalWidgetTooltipColumn_Experimental>(WidgetRow))
407     Записывает в WidgetTooltipColumn->Tooltip значение ThumbnailWidget->GetToolTip()
411 Иначе
413   Объявляет — TAttribute<const FSlateBrush*> FolderImage;
415   Записывает в FolderImage значение Binder.BindData(&FFolderTypeColumn_Experimental::FolderType, [] (EFolderType InFolderType) { // Default values switch (InFolderType) { case EFolderType::Developer: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewDeveloperFolderIcon"))); case EFolderType::PluginRoot: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewPluginFolderIcon"))); // TODO: Cpp and Virtual are not currently checked, see TedsAssetData PopulatePathDataTableRow for more info case EFolderType::Code: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewCodeFolderIcon"))); case EFolderType::CustomVirtual: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewVirtualFolderIcon"))); case EFolderType::Normal: default: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewFolderIcon"))); } })
439   Объявляет — TAttribute<const FSlateBrush*> ShadowFolderImage;
441   Записывает в ShadowFolderImage значение Binder.BindData(&FFolderTypeColumn_Experimental::FolderType, [] (EFolderType InFolderType) { // Default values switch (InFolderType) { // TODO: Cpp and Virtual are not currently checked, see TedsAssetData PopulatePathDataTableRow for more info case EFolderType::CustomVirtual: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewVirtualFolderShadow"))); case EFolderType::Developer: case EFolderType::PluginRoot: case EFolderType::Code: case EFolderType::Normal: default: return FAppStyle::GetBrush(FName(TEXT("ContentBrowser.FolderItem.DropShadow"))); } })
459   Вызывает ThumbnailBox->SetContent( SNew(SBorder) .BorderImage(ShadowFolderImage) .Padding(FMargin(0,0,2.0f,2.0f)) [ SNew(SImage) .Image(FolderImage) .ColorAndOpacity(Binder.BindData(&FSlateColorColumn::Color, FSlateColor::UseForeground())) ])
469   Вызывает ThumbnailBox->SetToolTip(SNew(Private::SFolderItemToolTip) .TargetRow(TargetRow) .WidgetRow(WidgetRow) .DataStorage(DataStorage) .FolderImage(FolderImage))
476 Возвращает ThumbnailBox
```

<a id="sym-236741"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 319 · function

```
FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30202(float InSizeValue)
```

Лямбда AST · строки 319–322

```
318 Захват лямбды — [DefaultThumbnailSize, ThumbnailSizeOffset]
320 Объявляет — const float Size = FMath::IsNearlyZero(InSizeValue) ? DefaultThumbnailSize : InSizeValue;
321 Возвращает FOptionalSize(Size + ThumbnailSizeOffset)
```

<a id="sym-236742"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 324 · function

```
FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30302(float InSizeValue)
```

Лямбда AST · строки 324–327

```
323 Захват лямбды — [DefaultThumbnailSize, ThumbnailSizeOffset]
325 Объявляет — const float Size = FMath::IsNearlyZero(InSizeValue) ? DefaultThumbnailSize : InSizeValue;
326 Возвращает FOptionalSize(Size + ThumbnailSizeOffset)
```

<a id="sym-236743"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 371 · function

```
FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30402(float InThumbnailSize)
```

Лямбда AST · строки 371–373

```
370 Захват лямбды — [DefaultThumbnailSize]
372 Возвращает FMath::IsNearlyZero(InThumbnailSize) ? DefaultThumbnailSize : static_cast<int32>(InThumbnailSize)
```

<a id="sym-236744"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 393 · function

```
FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30502(bool IsEditModeToggled)
```

Лямбда AST · строки 393–395

```
392 Захват лямбды — []
394 Возвращает IsEditModeToggled ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-236745"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30602

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 416 · function

```
FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30602(EFolderType InFolderType)
```

Лямбда AST · строки 416–437

```
415 Захват лямбды — []
418 Выбор ветви — switch (InFolderType)
420   Ветка EFolderType::Developer
421     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewDeveloperFolderIcon")))
423   Ветка EFolderType::PluginRoot
424     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewPluginFolderIcon")))
427   Ветка EFolderType::Code
428     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewCodeFolderIcon")))
430   Ветка EFolderType::CustomVirtual
431     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewVirtualFolderIcon")))
433   Ветка EFolderType::Normal
434   Ветка default
435     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewFolderIcon")))
```

<a id="sym-236746"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30702

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.cpp, строка 442 · function

```
FAssetThumbnailWidgetConstructor::CreateWidget::__anon8b4041f30702(EFolderType InFolderType)
```

Лямбда AST · строки 442–457

```
441 Захват лямбды — []
444 Выбор ветви — switch (InFolderType)
447   Ветка EFolderType::CustomVirtual
448     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.ListViewVirtualFolderShadow")))
450   Ветка EFolderType::Developer
451   Ветка EFolderType::PluginRoot
452   Ветка EFolderType::Code
453   Ветка EFolderType::Normal
454   Ветка default
455     Возвращает FAppStyle::GetBrush(FName(TEXT("ContentBrowser.FolderItem.DropShadow")))
```

<a id="sym-236747"></a>

## UAssetThumbnailWidgetFactory::~UAssetThumbnailWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 20 · prototype

```
UAssetThumbnailWidgetFactory::~UAssetThumbnailWidgetFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236748"></a>

## UAssetThumbnailWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 22 · prototype

```
void UAssetThumbnailWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236736)

<a id="sym-236749"></a>

## UAssetThumbnailWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 23 · prototype

```
void UAssetThumbnailWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236737)

<a id="sym-236750"></a>

## FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 34 · prototype

```
FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236738)

<a id="sym-236751"></a>

## FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 35 · prototype

```
FAssetThumbnailWidgetConstructor::FAssetThumbnailWidgetConstructor(const UScriptStruct * TypeInfo)
```

[Разбор связанной реализации](symbols-0237.md#sym-236739)

<a id="sym-236752"></a>

## FAssetThumbnailWidgetConstructor::~FAssetThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 36 · prototype

```
FAssetThumbnailWidgetConstructor::~FAssetThumbnailWidgetConstructor()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236753"></a>

## FAssetThumbnailWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataThumbnailWidget.h, строка 38 · prototype

```
TSharedPtr<SWidget> FAssetThumbnailWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236740)

<a id="sym-236754"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 18 · function

```
int32 UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 18–28

```
20 Объявляет — FString LeftPath;
21 Объявляет — bool bLeftPathFound = ExtractString(LeftPath, Storage, Left);
22 Объявляет — FString RightPath;
23 Объявляет — bool bRightPathFound = ExtractString(RightPath, Storage, Right);
25 Возвращает (bLeftPathFound && bRightPathFound) ? LeftPath.Compare(RightPath, ESearchCase::IgnoreCase) : (static_cast<int32>(bLeftPathFound) - static_cast<int32>(bRightPathFound))
```

<a id="sym-236755"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 30 · function

```
FPrefixInfo UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 30–37

```
33 Объявляет — FString Path;
34 Возвращает ExtractString(Path, Storage, Row) ? CreateSortPrefix(ByteIndex, TSortStringView(FSortCaseInsensitive{}, Path)) : FPrefixInfo{}
```

<a id="sym-236756"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::ExtractString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 39 · function

```
bool UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::ExtractString(FString & Result,const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 39–68

```
41 Объявляет — bool bIsAsset = Storage.HasColumns<FAssetTag>(Row);
42 Если (bIsAsset)
44   Если (const FVirtualPathColumn_Experimental* VirtualPathColumn = Storage.GetColumn<FVirtualPathColumn_Experimental>(Row))
46     Если (!VirtualPathColumn->VirtualPath.IsNone())
48       Записывает в Result значение VirtualPathColumn->VirtualPath.ToString()
49       Записывает в Result значение TedsAssetDataHelper::RemoveSlashFromStart(Result)
51     Возвращает true
54 Иначе
56   Если (const FAssetPathColumn_Experimental* AssetPathColumn = Storage.GetColumn<FAssetPathColumn_Experimental>(Row))
58     Если (!AssetPathColumn->Path.IsNone())
60       Записывает в Result значение AssetPathColumn->Path.ToString()
61       Записывает в Result значение TedsAssetDataHelper::RemoveSlashFromStart(Result)
62       Записывает в Result значение TedsAssetDataHelper::RemoveAllFromLastSlash(Result)
64     Возвращает true
67 Возвращает false
```

<a id="sym-236757"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 70 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetSortType() const
```

AST · строки 70–73

```
72 Возвращает ESortType::HybridSort
```

<a id="sym-236758"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 75 · function

```
FText UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetShortName() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FText::GetEmpty()
```

<a id="sym-236759"></a>

## UAssetDataVirtualPathWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 81 · function

```
void UAssetDataVirtualPathWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 81–88

```
84 Объявляет — using namespace UE::Editor::DataStorage::Queries;
85 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetDataVirtualPathWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FVirtualPathColumn_Experimental>() || TColumn<FAssetPathColumn_Experimental>())
```

<a id="sym-236760"></a>

## FAssetDataVirtualPathWidgetConstructor::FAssetDataVirtualPathWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 90 · function

```
FAssetDataVirtualPathWidgetConstructor::FAssetDataVirtualPathWidgetConstructor()
```

AST · строки 90–93

```
91 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
92 Пустое тело функции.
```

<a id="sym-236761"></a>

## FAssetDataVirtualPathWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 95 · function

```
TSharedPtr<SWidget> FAssetDataVirtualPathWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 95–130

```
99 Объявляет — static const FMargin ColumnItemPadding(5, 0, 5, 0);
101 Объявляет — bool bIsAsset = DataStorage->HasColumns<FAssetTag>(TargetRow);
102 Объявляет — TAttribute<FText> PathText = FText::GetEmpty();
104 Если (bIsAsset)
106   Если (const FVirtualPathColumn_Experimental* VirtualPathColumn = DataStorage->GetColumn<FVirtualPathColumn_Experimental>(TargetRow))
108     Объявляет — FString VirtualPathString = VirtualPathColumn->VirtualPath.ToString();
109     Записывает в VirtualPathString значение TedsAssetDataHelper::RemoveSlashFromStart(VirtualPathString)
110     Записывает в PathText значение FText::FromString(VirtualPathString)
113 Иначе
115   Если (const FAssetPathColumn_Experimental* AssetPathColumn = DataStorage->GetColumn<FAssetPathColumn_Experimental>(TargetRow))
117     Объявляет — FString AssetPathString = AssetPathColumn->Path.ToString();
118     Записывает в AssetPathString значение TedsAssetDataHelper::RemoveSlashFromStart(AssetPathString)
119     Записывает в AssetPathString значение TedsAssetDataHelper::RemoveAllFromLastSlash(AssetPathString)
120     Записывает в PathText значение FText::FromString(AssetPathString)
124 Возвращает SNew(SBox) .Padding(ColumnItemPadding) [ SNew(STextBlock) .Text(PathText) ]
```

<a id="sym-236762"></a>

## FAssetDataVirtualPathWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.cpp, строка 132 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FAssetDataVirtualPathWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 132–142

```
137 Объявляет — using namespace UE::Editor::DataStorage;
138 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FAssetDataVirtualPathWidgetSorter>() })
```

<a id="sym-236763"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 15 · prototype

```
int32 UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236754)

<a id="sym-236764"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 16 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236755)

<a id="sym-236765"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetSortType

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 17 · prototype

```
ESortType UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetSortType() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236757)

<a id="sym-236766"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 18 · prototype

```
FText UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::GetShortName() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236758)

<a id="sym-236767"></a>

## UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::ExtractString

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 21 · prototype

```
bool UE::Editor::DataStorage::FAssetDataVirtualPathWidgetSorter::ExtractString(FString & Result,const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236756)

<a id="sym-236768"></a>

## UAssetDataVirtualPathWidgetFactory::~UAssetDataVirtualPathWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 31 · prototype

```
UAssetDataVirtualPathWidgetFactory::~UAssetDataVirtualPathWidgetFactory()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236769"></a>

## UAssetDataVirtualPathWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 33 · prototype

```
void UAssetDataVirtualPathWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236759)

<a id="sym-236770"></a>

## FAssetDataVirtualPathWidgetConstructor::FAssetDataVirtualPathWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 44 · prototype

```
FAssetDataVirtualPathWidgetConstructor::FAssetDataVirtualPathWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236760)

<a id="sym-236771"></a>

## FAssetDataVirtualPathWidgetConstructor::~FAssetDataVirtualPathWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 45 · prototype

```
FAssetDataVirtualPathWidgetConstructor::~FAssetDataVirtualPathWidgetConstructor()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236772"></a>

## FAssetDataVirtualPathWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 47 · prototype

```
TSharedPtr<SWidget> FAssetDataVirtualPathWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236761)

<a id="sym-236773"></a>

## FAssetDataVirtualPathWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetDataVirtualPathWidget.h, строка 54 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FAssetDataVirtualPathWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236762)

<a id="sym-236774"></a>

## UAssetLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.cpp, строка 14 · function

```
void UAssetLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 14–21

```
17 Объявляет — using namespace UE::Editor::DataStorage::Queries;
18 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetLabelWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("ContentBrowser", "RowLabel", NAME_None).GeneratePurposeID()), TColumn<FAssetNameColumn>())
```

<a id="sym-236775"></a>

## FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.cpp, строка 23 · function

```
FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor()
```

AST · строки 23–26

```
24 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
25 Пустое тело функции.
```

<a id="sym-236776"></a>

## FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.cpp, строка 28 · function

```
FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor(const UScriptStruct * TypeInfo)
```

AST · строки 28–31

```
29 Инициализирует — : FSimpleWidgetConstructor(TypeInfo)
30 Пустое тело функции.
```

<a id="sym-236777"></a>

## FAssetLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.cpp, строка 33 · function

```
TSharedPtr<SWidget> FAssetLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 33–63

```
38 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
40 Объявляет — TAttribute<FText> AssetName;
42 Если (const FAssetNameColumn* AssetNameColumn = DataStorage->GetColumn<FAssetNameColumn>(TargetRow))
44   Объявляет — const FString AssetNameString = TedsAssetDataHelper::RemoveSlashFromStart(AssetNameColumn->Name.ToString());
45   Записывает в AssetName значение FText::FromString(AssetNameString)
48 Возвращает SNew(STextBlock) .Text(AssetName) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) .ToolTipText(Binder.BindTextFormat( LOCTEXT("AssetLabelTooltip", "{Name}\n\nVirtual path: {VirtualPath}\n  Asset path: {AssetPath}\n  Verse path: {VersePath}")) .Arg(TEXT("Name"), &FAssetNameColumn::Name) .Arg(TEXT("VirtualPath"), &FVirtualPathColumn_Experimental::VirtualPath, LOCTEXT("PathNotSet", "<not set>")) .Arg(TEXT("AssetPath"), &FAssetPathColumn_Experimental::Path, LOCTEXT("PathNotSet", "<not set>")) .Arg(TEXT("VersePath"), &FVersePathColumn::VersePath, [](const UE::Core::FVersePath& Path) { return FText::FromStringView(Path.AsStringView()); }, LOCTEXT("PathNotSet", "<not set>")))
```

<a id="sym-236778"></a>

## FAssetLabelWidgetConstructor::CreateWidget::__anon90ef5cb50102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.cpp, строка 59 · function

```
FAssetLabelWidgetConstructor::CreateWidget::__anon90ef5cb50102(const UE::Core::FVersePath& Path)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — []
60 Возвращает FText::FromStringView(Path.AsStringView())
```

<a id="sym-236779"></a>

## UAssetLabelWidgetFactory::~UAssetLabelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.h, строка 20 · prototype

```
UAssetLabelWidgetFactory::~UAssetLabelWidgetFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236780"></a>

## UAssetLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.h, строка 22 · prototype

```
void UAssetLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236774)

<a id="sym-236781"></a>

## FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.h, строка 33 · prototype

```
FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236775)

<a id="sym-236782"></a>

## FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.h, строка 34 · prototype

```
FAssetLabelWidgetConstructor::FAssetLabelWidgetConstructor(const UScriptStruct * TypeInfo)
```

[Разбор связанной реализации](symbols-0237.md#sym-236776)

<a id="sym-236783"></a>

## FAssetLabelWidgetConstructor::~FAssetLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.h, строка 35 · prototype

```
FAssetLabelWidgetConstructor::~FAssetLabelWidgetConstructor()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236784"></a>

## FAssetLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetLabelWidget.h, строка 37 · prototype

```
TSharedPtr<SWidget> FAssetLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236777)

<a id="sym-236785"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 20 · function

```
FText UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "FAssetNameWidgetSorter_NoSlashName", "No slash". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает LOCTEXT("FAssetNameWidgetSorter_NoSlashName", "No slash")
```

<a id="sym-236786"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 25 · function

```
int32 UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::Compare(const FAssetNameColumn & Left,const FAssetNameColumn & Right) const
```

AST · строки 25–28

```
27 Возвращает TSortNameView(TSortByName<ESortByNameFlags::RemoveLeadingSlash>{}, Left.Name).Compare(Right.Name)
```

<a id="sym-236787"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 30 · function

```
FPrefixInfo UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::CalculatePrefix(const FAssetNameColumn & Column,uint32 ByteIndex) const
```

AST · строки 30–33

```
32 Возвращает CreateSortPrefix(ByteIndex, TSortNameView(TSortByName<ESortByNameFlags::RemoveLeadingSlash>{}, Column.Name))
```

<a id="sym-236788"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 39 · function

```
FText UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::GetShortName() const
```

Возвращает результат LOCTEXT с аргументами "FAssetNameWidgetSorter_WithSlashName", "With slash". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает LOCTEXT("FAssetNameWidgetSorter_WithSlashName", "With slash")
```

<a id="sym-236789"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 44 · function

```
int32 UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::Compare(const FAssetNameColumn & Left,const FAssetNameColumn & Right) const
```

AST · строки 44–47

```
46 Возвращает TSortNameView(TSortByName<>{}, Left.Name).Compare(Right.Name)
```

<a id="sym-236790"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 49 · function

```
FPrefixInfo UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::CalculatePrefix(const FAssetNameColumn & Column,uint32 ByteIndex) const
```

AST · строки 49–52

```
51 Возвращает CreateSortPrefix(ByteIndex, TSortNameView(TSortByName<>{}, Column.Name))
```

<a id="sym-236791"></a>

## UAssetNameWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 55 · function

```
void UAssetNameWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 55–62

```
58 Объявляет — using namespace UE::Editor::DataStorage::Queries;
59 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetNameWidgetConstructor>( DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FAssetNameColumn>())
```

<a id="sym-236792"></a>

## FAssetNameWidgetConstructor::FAssetNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 64 · function

```
FAssetNameWidgetConstructor::FAssetNameWidgetConstructor()
```

AST · строки 64–67

```
65 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
66 Пустое тело функции.
```

<a id="sym-236793"></a>

## FAssetNameWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 69 · function

```
TSharedPtr<SWidget> FAssetNameWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 69–78

```
73 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
75 Возвращает SNew(STextBlock) .Text(Binder.BindText(&FAssetNameColumn::Name)) .ToolTipText(Binder.BindText(&FAssetNameColumn::Name))
```

<a id="sym-236794"></a>

## FAssetNameWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetNameWidget.cpp, строка 80 · function

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FAssetNameWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 80–91

```
85 Объявляет — using namespace UE::Editor::DataStorage;
86 Возвращает TArray<TSharedPtr<const FColumnSorterInterface>>( { MakeShared<FAssetNameWidgetSorter_NoSlash>(), MakeShared<FAssetNameWidgetSorter_WithSlash>() })
```

<a id="sym-236795"></a>

## UAssetPreviewGeneralWidgetRegistrationFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/AssetPreviewGeneralWidgetRegistrationFactory.cpp, строка 11 · function

```
void UAssetPreviewGeneralWidgetRegistrationFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 11–21

```
13 Объявляет — using namespace UE::Editor::DataStorage;
15 Объявляет — const IUiProvider::FPurposeInfo AssetPreviewPurpose = IUiProvider::FPurposeInfo( "AssetPreview", "Default", NAME_None, IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralAssetPreviewDefaultPurpose", "The default widget purpose for the AssetPreview."));
20 Вызывает DataStorageUi.RegisterWidgetPurpose(AssetPreviewPurpose)
```

<a id="sym-236796"></a>

## UAssetPreviewGeneralWidgetRegistrationFactory::~UAssetPreviewGeneralWidgetRegistrationFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/AssetPreviewGeneralWidgetRegistrationFactory.h, строка 16 · prototype

```
UAssetPreviewGeneralWidgetRegistrationFactory::~UAssetPreviewGeneralWidgetRegistrationFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236797"></a>

## UAssetPreviewGeneralWidgetRegistrationFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/AssetPreviewGeneralWidgetRegistrationFactory.h, строка 18 · prototype

```
void UAssetPreviewGeneralWidgetRegistrationFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236795)

<a id="sym-236798"></a>

## STedsAssetPreviewWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 22 · function

```
void STedsAssetPreviewWidget::Construct(const FArguments & InArgs)
```

AST · строки 22–40

```
24 Записывает в WidgetPurpose значение InArgs._WidgetPurpose
25 Записывает в WidgetHeaderPurpose значение InArgs._HeaderWidgetPurpose
26 Записывает в ThumbnailWidgetPurpose значение InArgs._ThumbnailWidgetPurpose
29 Вызывает CreateTedsWidget()
32 Записывает в PreviewPanel значение SNew(SBorder)
34 Вызывает TedsWidget->SetContent(PreviewPanel.ToSharedRef())
36 Операция — ChildSlot [ TedsWidget->AsWidget() ]
```

<a id="sym-236799"></a>

## STedsAssetPreviewWidget::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 42 · function

```
UE::Editor::DataStorage::RowHandle STedsAssetPreviewWidget::GetWidgetRowHandle() const
```

Возвращает результат TedsWidget->GetRowHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TedsWidget->GetRowHandle()
```

<a id="sym-236800"></a>

## STedsAssetPreviewWidget::ReconstructTedsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 47 · function

```
void STedsAssetPreviewWidget::ReconstructTedsWidget()
```

AST · строки 47–51

```
49 Вызывает PreviewPanel->ClearContent()
50 Вызывает ConstructWidget()
```

<a id="sym-236801"></a>

## STedsAssetPreviewWidget::SetTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 53 · function

```
void STedsAssetPreviewWidget::SetTargetRow(UE::Editor::DataStorage::RowHandle InTargetRow)
```

AST · строки 53–62

```
55 Объявляет — using namespace UE::Editor::DataStorage;
57 Если (TargetRow != InTargetRow)
59   Записывает в TargetRow значение InTargetRow
60   Вызывает ReconstructTedsWidget()
```

<a id="sym-236802"></a>

## STedsAssetPreviewWidget::CreateTedsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 64 · function

```
void STedsAssetPreviewWidget::CreateTedsWidget()
```

AST · строки 64–80

```
66 Объявляет — using namespace UE::Editor::DataStorage;
68 Объявляет — IUiProvider* DataStorageUI = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
69 Записывает в TedsWidget значение DataStorageUI->CreateContainerTedsWidget(InvalidRowHandle)
71 Объявляет — const RowHandle WidgetRowHandle = TedsWidget->GetRowHandle();
72 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
74 Если (DataStorage->IsRowAvailable(WidgetRowHandle))
77   Вызывает DataStorage->AddColumn(WidgetRowHandle, FWidgetContextMenuColumn::StaticStruct())
78   Вызывает DataStorage->AddColumn(WidgetRowHandle, FThumbnailEditModeColumn_Experimental::StaticStruct())
```

<a id="sym-236803"></a>

## STedsAssetPreviewWidget::ConstructWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 82 · function

```
void STedsAssetPreviewWidget::ConstructWidget()
```

AST · строки 82–287

```
84 Объявляет — using namespace UE::Editor::DataStorage;
86 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
88 Если (!DataStorage->IsRowAvailable(TargetRow))
90   Завершает вызов без значения
93 Объявляет — RowHandle WidgetRowPreview = TedsWidget->GetRowHandle();
95 Объявляет — IUiProvider* DataStorageUi = GetMutableDataStorageFeature<IUiProvider>(UiFeatureName);
97 Объявляет — TSharedRef<SVerticalBox> PreviewPanelVerticalBox = SNew(SVerticalBox);
98 Объявляет — TSharedRef<SHorizontalBox> ThumbnailHorizontalBox = SNew(SHorizontalBox);
100 Объявляет — FLazyName NamePurposeTableName = TEXT("Editor_WidgetTable");
104 Объявляет — IUiProvider::FWidgetConstructorPtr OutHeaderButtonsWidgetConstructorPtr;
105 Объявляет — auto AssignHeaderButtonsWidgetToColumn = [&OutHeaderButtonsWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutHeaderButtonsWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
111 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> HeaderColumns = GetHeaderColumns();
112 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(WidgetHeaderPurpose), IUiProvider::EMatchApproach::LongestMatch, HeaderColumns, FMetaDataView(), AssignHeaderButtonsWidgetToColumn)
114 Объявляет — TSharedPtr<SWidget> HeaderWidget = SNullWidget::NullWidget;
115 Если (OutHeaderButtonsWidgetConstructorPtr)
117   Если (HeaderWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(HeaderWidgetRowHandle))
121     Вызывает DataStorage->AddColumn(HeaderWidgetRowHandle, FTypedElementRowReferenceColumn { .Row = TargetRow })
124     Если (FWidgetContextMenuColumn* ContextMenuWidgetRowColumn = DataStorage->GetColumn<FWidgetContextMenuColumn>(WidgetRowPreview))
126       Вызывает DataStorage->AddColumn(HeaderWidgetRowHandle, FWidgetContextMenuColumn { .OnContextMenuOpening = ContextMenuWidgetRowColumn->OnContextMenuOpening })
130     Вызывает DataStorage->AddColumn(HeaderWidgetRowHandle, FThumbnailEditModeColumn_Experimental { .IsEditModeToggled = IsEditModeEnabled })
133     Вызывает DataStorage->AddColumn(HeaderWidgetRowHandle, FExternalWidgetOnClickedColumn_Experimental { .OnClicked = MakeShared<TDelegate<void()>>(TDelegate<void()>::CreateLambda([this] () { IsEditModeEnabled = !IsEditModeEnabled; ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName); // Update ThumbnailEditMode column if (FThumbnailEditModeColumn_Experimental* ThumbnailEditModeColumn = DataStorage->GetColumn<FThumbnailEditModeColumn_Experimental>(ThumbnailWidgetRowHandle)) { ThumbnailEditModeColumn->IsEditModeToggled = IsEditModeEnabled; } })) })
148     Записывает в HeaderWidget значение DataStorageUi->ConstructWidget(HeaderWidgetRowHandle, *OutHeaderButtonsWidgetConstructorPtr, FMetaDataView())
152 Если (!HeaderWidget.IsValid())
154   Записывает в HeaderWidget значение SNullWidget::NullWidget
157 Операция — PreviewPanelVerticalBox->AddSlot() .AutoHeight() [ HeaderWidget.ToSharedRef() ]
166 Объявляет — IUiProvider::FWidgetConstructorPtr OutThumbnailWidgetConstructorPtr;
167 Объявляет — auto AssignThumbnailWidgetToColumn = [&OutThumbnailWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutThumbnailWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
173 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ThumbnailColumns = GetThumbnailColumns();
174 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(ThumbnailWidgetPurpose), IUiProvider::EMatchApproach::LongestMatch, ThumbnailColumns, FMetaDataView(), AssignThumbnailWidgetToColumn)
176 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = SNullWidget::NullWidget;
177 Если (OutThumbnailWidgetConstructorPtr)
179   Если (ThumbnailWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(ThumbnailWidgetRowHandle))
183     Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
186     Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FThumbnailEditModeColumn_Experimental{ .IsEditModeToggled = IsEditModeEnabled })
190     Записывает в ThumbnailWidget значение DataStorageUi->ConstructWidget(ThumbnailWidgetRowHandle, *OutThumbnailWidgetConstructorPtr, FMetaDataView())
194 Если (!ThumbnailWidget.IsValid())
196   Записывает в ThumbnailWidget значение SNullWidget::NullWidget
199 Операция — ThumbnailHorizontalBox->AddSlot() .AutoWidth() [ ThumbnailWidget.ToSharedRef() ]
208 Объявляет — IUiProvider::FWidgetConstructorPtr OutBasicInfoWidgetConstructorPtr;
209 Объявляет — auto AssignBasicInfoWidgetToColumn = [&OutBasicInfoWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutBasicInfoWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
215 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> BasicInfoColumns = GetBasicInfoColumns();
216 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(WidgetPurpose), IUiProvider::EMatchApproach::LongestMatch, BasicInfoColumns, FMetaDataView(), AssignBasicInfoWidgetToColumn)
218 Объявляет — TSharedPtr<SWidget> BasicInfoWidget = SNullWidget::NullWidget;
219 Если (OutBasicInfoWidgetConstructorPtr)
221   Если (BasicInfoWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(BasicInfoWidgetRowHandle))
225     Вызывает DataStorage->AddColumn(BasicInfoWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
227     Записывает в BasicInfoWidget значение DataStorageUi->ConstructWidget(BasicInfoWidgetRowHandle, *OutBasicInfoWidgetConstructorPtr, FMetaDataView())
231 Если (!BasicInfoWidget.IsValid())
233   Записывает в BasicInfoWidget значение SNullWidget::NullWidget
236 Операция — ThumbnailHorizontalBox->AddSlot() [ BasicInfoWidget.ToSharedRef() ]
241 Операция — PreviewPanelVerticalBox->AddSlot() .AutoHeight() [ ThumbnailHorizontalBox ]
250 Объявляет — IUiProvider::FWidgetConstructorPtr OutFullInfoWidgetConstructorPtr;
251 Объявляет — auto AssignFullInfoWidgetToColumn = [&OutFullInfoWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutFullInfoWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
257 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> FullInfoColumns = GetAdvancedInfoColumns();
258 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(WidgetPurpose), IUiProvider::EMatchApproach::LongestMatch, FullInfoColumns, FMetaDataView(), AssignFullInfoWidgetToColumn)
260 Объявляет — TSharedPtr<SWidget> FullInfoWidget = SNullWidget::NullWidget;
261 Если (OutFullInfoWidgetConstructorPtr)
263   Если (AdvancedInfoWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(AdvancedInfoWidgetRowHandle))
267     Вызывает DataStorage->AddColumn(AdvancedInfoWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
269     Записывает в FullInfoWidget значение DataStorageUi->ConstructWidget(AdvancedInfoWidgetRowHandle, *OutFullInfoWidgetConstructorPtr, FMetaDataView())
273 Если (!FullInfoWidget.IsValid())
275   Записывает в FullInfoWidget значение SNullWidget::NullWidget
278 Операция — PreviewPanelVerticalBox->AddSlot() .FillHeight(1.f) [ FullInfoWidget.ToSharedRef() ]
286 Вызывает PreviewPanel->SetContent(PreviewPanelVerticalBox)
```

<a id="sym-236804"></a>

## STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 106 · function

```
STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 106–109

```
105 Захват лямбды — [&OutHeaderButtonsWidgetConstructorPtr]
107 Записывает в OutHeaderButtonsWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
107 Операция — ;
108 Возвращает false
```

<a id="sym-236805"></a>

## STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 136 · function

```
STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0202()
```

Лямбда AST · строки 136–145

```
135 Захват лямбды — [this]
137 Записывает в IsEditModeEnabled значение !IsEditModeEnabled
138 Объявляет — ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName);
141 Если (FThumbnailEditModeColumn_Experimental* ThumbnailEditModeColumn = DataStorage->GetColumn<FThumbnailEditModeColumn_Experimental>(ThumbnailWidgetRowHandle))
143   Записывает в ThumbnailEditModeColumn->IsEditModeToggled значение IsEditModeEnabled
```

<a id="sym-236806"></a>

## STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 168 · function

```
STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0302(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — [&OutThumbnailWidgetConstructorPtr]
169 Записывает в OutThumbnailWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
169 Операция — ;
170 Возвращает false
```

<a id="sym-236807"></a>

## STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 210 · function

```
STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0402(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [&OutBasicInfoWidgetConstructorPtr]
211 Записывает в OutBasicInfoWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
211 Операция — ;
212 Возвращает false
```

<a id="sym-236808"></a>

## STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 252 · function

```
STedsAssetPreviewWidget::ConstructWidget::__anonac45430b0502(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 252–255

```
251 Захват лямбды — [&OutFullInfoWidgetConstructorPtr]
253 Записывает в OutFullInfoWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
253 Операция — ;
254 Возвращает false
```

<a id="sym-236809"></a>

## STedsAssetPreviewWidget::GetHeaderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 289 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetHeaderColumns()
```

AST · строки 289–297

```
291 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> HeaderColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()) });
296 Возвращает HeaderColumns
```

<a id="sym-236810"></a>

## STedsAssetPreviewWidget::GetThumbnailColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 299 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetThumbnailColumns()
```

AST · строки 299–307

```
301 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> ThumbnailColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()) });
306 Возвращает ThumbnailColumns
```

<a id="sym-236811"></a>

## STedsAssetPreviewWidget::GetBasicInfoColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 309 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetBasicInfoColumns()
```

AST · строки 309–318

```
311 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> BasicInfoColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()), TWeakObjectPtr(FAssetNameColumn::StaticStruct()) });
317 Возвращает BasicInfoColumns
```

<a id="sym-236812"></a>

## STedsAssetPreviewWidget::GetAdvancedInfoColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 320 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetAdvancedInfoColumns()
```

AST · строки 320–328

```
322 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> AdvancedInfoColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()) });
327 Возвращает AdvancedInfoColumns
```

<a id="sym-236813"></a>

## STedsAssetPreviewWidget::GetReferencedRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/STedsAssetPreviewWidget.cpp, строка 330 · function

```
UE::Editor::DataStorage::RowHandle STedsAssetPreviewWidget::GetReferencedRowHandle() const
```

AST · строки 330–333

```
332 Возвращает TargetRow
```

<a id="sym-236814"></a>

## UAssetPreviewAdvancedInfoWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.cpp, строка 20 · function

```
void UAssetPreviewAdvancedInfoWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 20–27

```
23 Объявляет — using namespace UE::Editor::DataStorage::Queries;
24 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetPreviewAdvancedInfoWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("AssetPreview", "Default", NAME_None).GeneratePurposeID()), TColumn<FAssetTag>() || TColumn<FFolderTag>())
```

<a id="sym-236815"></a>

## FAssetPreviewAdvancedInfoWidgetConstructor::FAssetPreviewAdvancedInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.cpp, строка 29 · function

```
FAssetPreviewAdvancedInfoWidgetConstructor::FAssetPreviewAdvancedInfoWidgetConstructor()
```

AST · строки 29–32

```
30 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
31 Пустое тело функции.
```

<a id="sym-236816"></a>

## FAssetPreviewAdvancedInfoWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.cpp, строка 34 · function

```
TSharedPtr<SWidget> FAssetPreviewAdvancedInfoWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 34–49

```
38 Объявляет — using namespace UE::Editor::DataStorage;
41 Объявляет — TSharedRef<SRowDetails> RowDetails = SNew(SRowDetails).ShowAllDetails(true);
42 Вызывает RowDetails->SetRow(TargetRow)
44 Возвращает SNew(SScrollBox) + SScrollBox::Slot() [ RowDetails ]
```

<a id="sym-236817"></a>

## UAssetPreviewAdvancedInfoWidgetFactory::~UAssetPreviewAdvancedInfoWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.h, строка 20 · prototype

```
UAssetPreviewAdvancedInfoWidgetFactory::~UAssetPreviewAdvancedInfoWidgetFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236818"></a>

## UAssetPreviewAdvancedInfoWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.h, строка 22 · prototype

```
void UAssetPreviewAdvancedInfoWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236814)

<a id="sym-236819"></a>

## FAssetPreviewAdvancedInfoWidgetConstructor::FAssetPreviewAdvancedInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.h, строка 33 · prototype

```
FAssetPreviewAdvancedInfoWidgetConstructor::FAssetPreviewAdvancedInfoWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236815)

<a id="sym-236820"></a>

## FAssetPreviewAdvancedInfoWidgetConstructor::~FAssetPreviewAdvancedInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.h, строка 34 · prototype

```
FAssetPreviewAdvancedInfoWidgetConstructor::~FAssetPreviewAdvancedInfoWidgetConstructor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236821"></a>

## FAssetPreviewAdvancedInfoWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/AdvancedInfo/AssetPreviewAdvancedInfoWidget.h, строка 36 · prototype

```
TSharedPtr<SWidget> FAssetPreviewAdvancedInfoWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236816)

<a id="sym-236822"></a>

## UAssetPreviewBaseInfoWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.cpp, строка 23 · function

```
void UAssetPreviewBaseInfoWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 23–31

```
26 Объявляет — using namespace UE::Editor::DataStorage::Queries;
28 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetPreviewBaseInfoWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("AssetPreview", "Default", NAME_None).GeneratePurposeID()), (TColumn<FAssetTag>() || TColumn<FFolderTag>()) && TColumn<FAssetNameColumn>())
```

<a id="sym-236823"></a>

## FAssetPreviewBaseInfoWidgetConstructor::FAssetPreviewBaseInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.cpp, строка 33 · function

```
FAssetPreviewBaseInfoWidgetConstructor::FAssetPreviewBaseInfoWidgetConstructor()
```

AST · строки 33–36

```
34 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
35 Пустое тело функции.
```

<a id="sym-236824"></a>

## FAssetPreviewBaseInfoWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.cpp, строка 38 · function

```
TSharedPtr<SWidget> FAssetPreviewBaseInfoWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 38–146

```
42 Объявляет — using namespace UE::Editor::DataStorage;
44 Объявляет — TSharedPtr<SWidget> NameWidget = SNullWidget::NullWidget;
47 Объявляет — TSharedRef<SVerticalBox> BaseInfoBox = SNew(SVerticalBox);
48 Если (DataStorage->HasColumns<FAssetNameColumn>(TargetRow))
50   Объявляет — const FName NamePurposeTableName = TEXT("Editor_WidgetTable");
52   Объявляет — IUiProvider::FWidgetConstructorPtr OutNameWidgetConstructorPtr;
53   Объявляет — auto AssignNameWidgetToColumn = [&OutNameWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutNameWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
60   Объявляет — UE::Editor::DataStorage::FMetaData NameMeta;
61   Вызывает NameMeta.AddOrSetMutableData(TEXT("OverflowPolicy"), 1)
62   Вызывает NameMeta.AddOrSetMutableData(TEXT("Font_TypeFace_Name"), TEXT("Bold"))
63   Вызывает NameMeta.AddOrSetMutableData(TEXT("Font_Size"), 15)
65   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> BasicInfoColumns = GetLabelColumns();
66   Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(DataStorageUi->GetGeneralWidgetPurposeID()), IUiProvider::EMatchApproach::ExactMatch, BasicInfoColumns, FGenericMetaDataView(NameMeta), AssignNameWidgetToColumn)
68   Объявляет — RowHandle NameWidgetRowHandle = InvalidRowHandle;
69   Если (OutNameWidgetConstructorPtr)
71     Если (NameWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(NameWidgetRowHandle))
75       Вызывает DataStorage->AddColumn(NameWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
78       Записывает в NameWidget значение DataStorageUi->ConstructWidget(NameWidgetRowHandle, *OutNameWidgetConstructorPtr, FGenericMetaDataView(NameMeta))
82   Если (!NameWidget.IsValid())
84     Записывает в NameWidget значение SNullWidget::NullWidget
88 Объявляет — FSlateIcon Icon = FSlateIcon();
89 Объявляет — FSlateColor IconColor = FSlateColor::UseForeground();
90 Объявляет — FText AssetClassName = FText::GetEmpty();
91 Если (DataStorage->HasColumns<FAssetTag>(TargetRow))
93   Если (FAssetDataColumn_Experimental* AssetDataColumn = DataStorage->GetColumn<FAssetDataColumn_Experimental>(TargetRow))
95     Объявляет — FAssetData AssetData = AssetDataColumn->AssetData;
96     Если (const UClass* AssetClass = AssetData.GetClass())
98       Записывает в AssetClassName значение AssetClass->GetDisplayNameText()
99       Записывает в Icon значение FSlateIconFinder::FindIconForClass(AssetClass)
101       Если (DataStorage->HasColumns<FSlateColorColumn>(TargetRow))
103         Записывает в IconColor значение DataStorage->GetColumn<FSlateColorColumn>(TargetRow)->Color
106       Иначе
106         Если (const UAssetDefinition* AssetDefinition = UAssetDefinitionRegistry::Get()->GetAssetDefinitionForClass(AssetClass))
108           Записывает в IconColor значение AssetDefinition->GetAssetColor()
114 Объявляет — TSharedPtr<SWidget> IconWidget = SNullWidget::NullWidget;
115 Если (Icon.IsSet())
117   Записывает в IconWidget значение SNew(SImage).Image(Icon.GetIcon()).ColorAndOpacity(IconColor)
121 Операция — BaseInfoBox->AddSlot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ IconWidget.ToSharedRef() ] + SHorizontalBox::Slot() .AutoWidth() [ NameWidget.ToSharedRef() ] ]
138 Операция — BaseInfoBox->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(AssetClassName) ]
145 Возвращает BaseInfoBox
```

<a id="sym-236825"></a>

## FAssetPreviewBaseInfoWidgetConstructor::CreateWidget::__anon637d3c6b0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.cpp, строка 54 · function

```
FAssetPreviewBaseInfoWidgetConstructor::CreateWidget::__anon637d3c6b0102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [&OutNameWidgetConstructorPtr]
55 Записывает в OutNameWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
55 Операция — ;
56 Возвращает false
```

<a id="sym-236826"></a>

## FAssetPreviewBaseInfoWidgetConstructor::GetLabelColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.cpp, строка 148 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewBaseInfoWidgetConstructor::GetLabelColumns()
```

AST · строки 148–152

```
150 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> LabelColumns({ TWeakObjectPtr(FAssetNameColumn::StaticStruct()) });
151 Возвращает LabelColumns
```

<a id="sym-236827"></a>

## UAssetPreviewBaseInfoWidgetFactory::~UAssetPreviewBaseInfoWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.h, строка 18 · prototype

```
UAssetPreviewBaseInfoWidgetFactory::~UAssetPreviewBaseInfoWidgetFactory()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236828"></a>

## UAssetPreviewBaseInfoWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.h, строка 20 · prototype

```
void UAssetPreviewBaseInfoWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236822)

<a id="sym-236829"></a>

## FAssetPreviewBaseInfoWidgetConstructor::FAssetPreviewBaseInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.h, строка 31 · prototype

```
FAssetPreviewBaseInfoWidgetConstructor::FAssetPreviewBaseInfoWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236823)

<a id="sym-236830"></a>

## FAssetPreviewBaseInfoWidgetConstructor::~FAssetPreviewBaseInfoWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.h, строка 32 · prototype

```
FAssetPreviewBaseInfoWidgetConstructor::~FAssetPreviewBaseInfoWidgetConstructor()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236831"></a>

## FAssetPreviewBaseInfoWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.h, строка 34 · prototype

```
TSharedPtr<SWidget> FAssetPreviewBaseInfoWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236824)

<a id="sym-236832"></a>

## FAssetPreviewBaseInfoWidgetConstructor::GetLabelColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/BaseInfo/AssetPreviewBaseInfoWidget.h, строка 42 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewBaseInfoWidgetConstructor::GetLabelColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236826)

<a id="sym-236833"></a>

## UAssetPreviewHeaderWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 24 · function

```
void UAssetPreviewHeaderWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 24–32

```
26 Объявляет — using namespace UE::Editor::DataStorage::Queries;
28 Вызывает DataStorageUi.RegisterWidgetPurpose( IUiProvider::FPurposeInfo("AssetPreview", "Header", "Default", IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("GeneralAssetPreviewDefaultHeaderPurpose", "The default widget purpose for the AssetPreview header.")))
```

<a id="sym-236834"></a>

## UAssetPreviewHeaderWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 34 · function

```
void UAssetPreviewHeaderWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 34–42

```
37 Объявляет — using namespace UE::Editor::DataStorage::Queries;
39 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetPreviewHeaderWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("AssetPreview", "Header", "Default").GeneratePurposeID()), TColumn<FAssetTag>() || TColumn<FFolderTag>())
```

<a id="sym-236835"></a>

## FAssetPreviewHeaderWidgetConstructor::FAssetPreviewHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 44 · function

```
FAssetPreviewHeaderWidgetConstructor::FAssetPreviewHeaderWidgetConstructor()
```

AST · строки 44–47

```
45 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
46 Пустое тело функции.
```

<a id="sym-236836"></a>

## FAssetPreviewHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 49 · function

```
TSharedPtr<SWidget> FAssetPreviewHeaderWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 49–174

```
53 Объявляет — using namespace UE::Editor::DataStorage;
55 Объявляет — const FName NamePurposeTableName = TEXT("Editor_WidgetTable");
57 Объявляет — IUiProvider::FWidgetConstructorPtr OutEditModeButtonWidgetConstructorPtr;
58 Объявляет — IUiProvider::FWidgetConstructorPtr OutContextMenuWidgetConstructorPtr;
60 Объявляет — auto AssignEditModeButtonWidgetToColumn = [&OutEditModeButtonWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutEditModeButtonWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
66 Объявляет — auto AssignContextMenuWidgetToColumn = [&OutContextMenuWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutContextMenuWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
72 Если (DataStorage->HasColumns<FAssetTag>(TargetRow))
74   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> EditModeButtonColumns = GetEditModeColumns();
75   Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose( IUiProvider::FPurposeInfo("AssetPreview", "Header", "EditMode").GeneratePurposeID()), IUiProvider::EMatchApproach::ExactMatch, EditModeButtonColumns, Arguments, AssignEditModeButtonWidgetToColumn)
83 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ContextMenuButtonColumns = GetItemContextMenuColumns();
84 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose( IUiProvider::FPurposeInfo("AssetPreview", "Header", "ContextMenu").GeneratePurposeID()), IUiProvider::EMatchApproach::ExactMatch, ContextMenuButtonColumns, Arguments, AssignContextMenuWidgetToColumn)
91 Объявляет — const FMargin ColumnItemPadding(8, 0);
92 Объявляет — constexpr float ThumbnailNameHorizontalPadding = 8.f;
94 Объявляет — TSharedPtr<SWidget> EditModeWidget = SNullWidget::NullWidget;
95 Объявляет — TSharedPtr<SWidget> ContextMenuWidget = SNullWidget::NullWidget;
97 Объявляет — RowHandle EditModeWidgetRowHandle = InvalidRowHandle;
98 Если (OutEditModeButtonWidgetConstructorPtr)
100   Если (EditModeWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(EditModeWidgetRowHandle))
104     Вызывает DataStorage->AddColumn(EditModeWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
107     Если (const FThumbnailEditModeColumn_Experimental* IsEditModeToggledColumn = DataStorage->GetColumn<FThumbnailEditModeColumn_Experimental>(WidgetRow))
109       Вызывает DataStorage->AddColumn(EditModeWidgetRowHandle, FThumbnailEditModeColumn_Experimental{ .IsEditModeToggled = IsEditModeToggledColumn->IsEditModeToggled })
113     Если (const FExternalWidgetOnClickedColumn_Experimental* OnWidgetClickedColumn = DataStorage->GetColumn<FExternalWidgetOnClickedColumn_Experimental>(WidgetRow))
115       Вызывает DataStorage->AddColumn(EditModeWidgetRowHandle, FExternalWidgetOnClickedColumn_Experimental{ .OnClicked = OnWidgetClickedColumn->OnClicked })
119     Записывает в EditModeWidget значение DataStorageUi->ConstructWidget(EditModeWidgetRowHandle, *OutEditModeButtonWidgetConstructorPtr, Arguments)
123 Объявляет — RowHandle ContextMenuWidgetRowHandle = InvalidRowHandle;
124 Если (OutContextMenuWidgetConstructorPtr)
126   Если (ContextMenuWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(ContextMenuWidgetRowHandle))
130     Вызывает DataStorage->AddColumn(ContextMenuWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
133     Если (const FWidgetContextMenuColumn* WidgetContextMenuColumn = DataStorage->GetColumn<FWidgetContextMenuColumn>(WidgetRow))
135       Вызывает DataStorage->AddColumn(ContextMenuWidgetRowHandle, FWidgetContextMenuColumn{ .OnContextMenuOpening = WidgetContextMenuColumn->OnContextMenuOpening })
139     Записывает в ContextMenuWidget значение DataStorageUi->ConstructWidget(ContextMenuWidgetRowHandle, *OutContextMenuWidgetConstructorPtr, Arguments)
143 Если (!EditModeWidget.IsValid())
145   Записывает в EditModeWidget значение SNullWidget::NullWidget
148 Если (!ContextMenuWidget.IsValid())
150   Записывает в ContextMenuWidget значение SNullWidget::NullWidget
153 Возвращает SNew(SBox) .Padding(ColumnItemPadding) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ EditModeWidget.ToSharedRef() ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() .VAlign(VAlign_Center) .Padding(ThumbnailNameHorizontalPadding, 0.f, 0.f, 0.f) [ ContextMenuWidget.ToSharedRef() ] ]
```

<a id="sym-236837"></a>

## FAssetPreviewHeaderWidgetConstructor::CreateWidget::__anondb0f252f0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 61 · function

```
FAssetPreviewHeaderWidgetConstructor::CreateWidget::__anondb0f252f0102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [&OutEditModeButtonWidgetConstructorPtr]
62 Записывает в OutEditModeButtonWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
62 Операция — ;
63 Возвращает false
```

<a id="sym-236838"></a>

## FAssetPreviewHeaderWidgetConstructor::CreateWidget::__anondb0f252f0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 67 · function

```
FAssetPreviewHeaderWidgetConstructor::CreateWidget::__anondb0f252f0202(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 67–70

```
66 Захват лямбды — [&OutContextMenuWidgetConstructorPtr]
68 Записывает в OutContextMenuWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
68 Операция — ;
69 Возвращает false
```

<a id="sym-236839"></a>

## FAssetPreviewHeaderWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 176 · function

```
TConstArrayView<const UScriptStruct * > FAssetPreviewHeaderWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 176–181

```
178 Объявляет — using namespace UE::Editor::DataStorage;
179 Объявляет — static TTypedElementColumnTypeList<FThumbnailEditModeColumn_Experimental, FExternalWidgetOnClickedColumn_Experimental, FWidgetContextMenuColumn> Columns;
180 Возвращает Columns
```

<a id="sym-236840"></a>

## FAssetPreviewHeaderWidgetConstructor::GetEditModeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 183 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewHeaderWidgetConstructor::GetEditModeColumns()
```

AST · строки 183–190

```
185 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> EditModeColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()) });
189 Возвращает EditModeColumns
```

<a id="sym-236841"></a>

## FAssetPreviewHeaderWidgetConstructor::GetItemContextMenuColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.cpp, строка 192 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewHeaderWidgetConstructor::GetItemContextMenuColumns()
```

AST · строки 192–200

```
194 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> MenuColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()) });
199 Возвращает MenuColumns
```

<a id="sym-236842"></a>

## UAssetPreviewHeaderWidgetFactory::~UAssetPreviewHeaderWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 19 · prototype

```
UAssetPreviewHeaderWidgetFactory::~UAssetPreviewHeaderWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236843"></a>

## UAssetPreviewHeaderWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 21 · prototype

```
void UAssetPreviewHeaderWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236833)

<a id="sym-236844"></a>

## UAssetPreviewHeaderWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 22 · prototype

```
void UAssetPreviewHeaderWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236834)

<a id="sym-236845"></a>

## FAssetPreviewHeaderWidgetConstructor::FAssetPreviewHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 33 · prototype

```
FAssetPreviewHeaderWidgetConstructor::FAssetPreviewHeaderWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236835)

<a id="sym-236846"></a>

## FAssetPreviewHeaderWidgetConstructor::~FAssetPreviewHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 34 · prototype

```
FAssetPreviewHeaderWidgetConstructor::~FAssetPreviewHeaderWidgetConstructor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236847"></a>

## FAssetPreviewHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 36 · prototype

```
TSharedPtr<SWidget> FAssetPreviewHeaderWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236836)

<a id="sym-236848"></a>

## FAssetPreviewHeaderWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 43 · prototype

```
TConstArrayView<const UScriptStruct * > FAssetPreviewHeaderWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236839)

<a id="sym-236849"></a>

## FAssetPreviewHeaderWidgetConstructor::GetEditModeColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 46 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewHeaderWidgetConstructor::GetEditModeColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236840)

<a id="sym-236850"></a>

## FAssetPreviewHeaderWidgetConstructor::GetItemContextMenuColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/AssetPreviewHeaderWidget.h, строка 47 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewHeaderWidgetConstructor::GetItemContextMenuColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236841)

<a id="sym-236851"></a>

## UEditModeToggleHeaderWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 19 · function

```
void UEditModeToggleHeaderWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 19–27

```
21 Объявляет — using namespace UE::Editor::DataStorage::Queries;
23 Вызывает DataStorageUi.RegisterWidgetPurpose( IUiProvider::FPurposeInfo("AssetPreview", "Header", "EditMode", IUiProvider::EPurposeType::Generic, LOCTEXT("AssetPreview_Header", "Widget that display the Header of the Preview Panel")))
```

<a id="sym-236852"></a>

## UEditModeToggleHeaderWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 29 · function

```
void UEditModeToggleHeaderWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 29–36

```
32 Объявляет — using namespace UE::Editor::DataStorage::Queries;
33 Вызывает DataStorageUi.RegisterWidgetFactory<FEditModeToggleHeaderWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("AssetPreview", "Header", "EditMode").GeneratePurposeID()), TColumn<FAssetTag>())
```

<a id="sym-236853"></a>

## FEditModeToggleHeaderWidgetConstructor::FEditModeToggleHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 38 · function

```
FEditModeToggleHeaderWidgetConstructor::FEditModeToggleHeaderWidgetConstructor()
```

AST · строки 38–41

```
39 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
40 Пустое тело функции.
```

<a id="sym-236854"></a>

## FEditModeToggleHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 43 · function

```
TSharedPtr<SWidget> FEditModeToggleHeaderWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 43–75

```
47 Объявляет — using namespace UE::Editor::DataStorage;
49 Объявляет — FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage);
51 Возвращает SNew(SButton) .Text(LOCTEXT("EditModeButton_Toggle", "Edit...")) .ButtonColorAndOpacity(WidgetRowBinder.BindData(&FThumbnailEditModeColumn_Experimental::IsEditModeToggled, [] (bool IsEditMode) { if (IsEditMode) { return FSlateColor(FLinearColor::Blue); } return FSlateColor::UseForeground(); })) .OnClicked_Lambda([WidgetRow, DataStorage] () { FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage); const TDelegate<void()> Event = WidgetRowBinder.BindEvent(&FExternalWidgetOnClickedColumn_Experimental::OnClicked); if (Event.IsBound()) { Event.Execute(); if (FThumbnailEditModeColumn_Experimental* IsEditModeToggledColumn = DataStorage->GetColumn<FThumbnailEditModeColumn_Experimental>(WidgetRow)) { IsEditModeToggledColumn->IsEditModeToggled = !IsEditModeToggledColumn->IsEditModeToggled; } } return FReply::Handled(); })
```

<a id="sym-236855"></a>

## FEditModeToggleHeaderWidgetConstructor::CreateWidget::__anonb58d93da0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 54 · function

```
FEditModeToggleHeaderWidgetConstructor::CreateWidget::__anonb58d93da0102(bool IsEditMode)
```

Лямбда AST · строки 54–60

```
53 Захват лямбды — []
55 Если (IsEditMode)
57   Возвращает FSlateColor(FLinearColor::Blue)
59 Возвращает FSlateColor::UseForeground()
```

<a id="sym-236856"></a>

## FEditModeToggleHeaderWidgetConstructor::CreateWidget::__anonb58d93da0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 62 · function

```
FEditModeToggleHeaderWidgetConstructor::CreateWidget::__anonb58d93da0202()
```

Лямбда AST · строки 62–74

```
61 Захват лямбды — [WidgetRow, DataStorage]
63 Объявляет — FAttributeBinder WidgetRowBinder(WidgetRow, DataStorage);
64 Объявляет — const TDelegate<void()> Event = WidgetRowBinder.BindEvent(&FExternalWidgetOnClickedColumn_Experimental::OnClicked);
65 Если (Event.IsBound())
67   Вызывает Event.Execute()
68   Если (FThumbnailEditModeColumn_Experimental* IsEditModeToggledColumn = DataStorage->GetColumn<FThumbnailEditModeColumn_Experimental>(WidgetRow))
70     Записывает в IsEditModeToggledColumn->IsEditModeToggled значение !IsEditModeToggledColumn->IsEditModeToggled
73 Возвращает FReply::Handled()
```

<a id="sym-236857"></a>

## FEditModeToggleHeaderWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.cpp, строка 77 · function

```
TConstArrayView<const UScriptStruct * > FEditModeToggleHeaderWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 77–82

```
79 Объявляет — using namespace UE::Editor::DataStorage;
80 Объявляет — static TTypedElementColumnTypeList<FThumbnailEditModeColumn_Experimental, FExternalWidgetOnClickedColumn_Experimental> Columns;
81 Возвращает Columns
```

<a id="sym-236858"></a>

## UEditModeToggleHeaderWidgetFactory::~UEditModeToggleHeaderWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 19 · prototype

```
UEditModeToggleHeaderWidgetFactory::~UEditModeToggleHeaderWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236859"></a>

## UEditModeToggleHeaderWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 21 · prototype

```
void UEditModeToggleHeaderWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236851)

<a id="sym-236860"></a>

## UEditModeToggleHeaderWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 22 · prototype

```
void UEditModeToggleHeaderWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236852)

<a id="sym-236861"></a>

## FEditModeToggleHeaderWidgetConstructor::FEditModeToggleHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 33 · prototype

```
FEditModeToggleHeaderWidgetConstructor::FEditModeToggleHeaderWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236853)

<a id="sym-236862"></a>

## FEditModeToggleHeaderWidgetConstructor::~FEditModeToggleHeaderWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 34 · prototype

```
FEditModeToggleHeaderWidgetConstructor::~FEditModeToggleHeaderWidgetConstructor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236863"></a>

## FEditModeToggleHeaderWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 36 · prototype

```
TSharedPtr<SWidget> FEditModeToggleHeaderWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236854)

<a id="sym-236864"></a>

## FEditModeToggleHeaderWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/EditModeToggleHeaderWidget.h, строка 43 · prototype

```
TConstArrayView<const UScriptStruct * > FEditModeToggleHeaderWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236857)

<a id="sym-236865"></a>

## UItemContextMenuWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.cpp, строка 22 · function

```
void UItemContextMenuWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 22–30

```
24 Объявляет — using namespace UE::Editor::DataStorage::Queries;
26 Вызывает DataStorageUi.RegisterWidgetPurpose( IUiProvider::FPurposeInfo("AssetPreview", "Header", "ContextMenu", IUiProvider::EPurposeType::UniqueByName, LOCTEXT("AssetPreview_Header", "Widget that display the ContextMenu of the selected Asset/Folder")))
```

<a id="sym-236866"></a>

## UItemContextMenuWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.cpp, строка 32 · function

```
void UItemContextMenuWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 32–40

```
35 Объявляет — using namespace UE::Editor::DataStorage::Queries;
37 Вызывает DataStorageUi.RegisterWidgetFactory<FItemContextMenuWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("AssetPreview", "Header", "ContextMenu").GeneratePurposeID()), TColumn<FAssetTag>() || TColumn<FFolderTag>())
```

<a id="sym-236867"></a>

## FItemContextMenuWidgetConstructor::FItemContextMenuWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.cpp, строка 42 · function

```
FItemContextMenuWidgetConstructor::FItemContextMenuWidgetConstructor()
```

AST · строки 42–45

```
43 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
44 Пустое тело функции.
```

<a id="sym-236868"></a>

## FItemContextMenuWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.cpp, строка 47 · function

```
TSharedPtr<SWidget> FItemContextMenuWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 47–73

```
51 Объявляет — TSharedRef<SButton> Button = SNew(SButton) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.EllipsisVerticalNarrow")) ];
57 Вызывает Button->SetOnClicked(FOnClicked::CreateLambda([Button, DataStorage, WidgetRow] () { if (FWidgetContextMenuColumn* ContextMenuColumn = DataStorage->GetColumn<FWidgetContextMenuColumn>(WidgetRow)) { if (ContextMenuColumn->OnContextMenuOpening && ContextMenuColumn->OnContextMenuOpening->IsBound()) { const FVector2f SummonLocation = FSlateApplication::Get().GetCursorPos(); FWidgetPath ButtonWidgetPath = FWidgetPath(); FSlateApplication::Get().FindPathToWidget(Button, ButtonWidgetPath); FSlateApplication::Get().PushMenu(Button->AsShared(), ButtonWidgetPath, ContextMenuColumn->OnContextMenuOpening->Execute().ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu)); } } return FReply::Handled(); }))
72 Возвращает Button
```

<a id="sym-236869"></a>

## FItemContextMenuWidgetConstructor::CreateWidget::__anon4543c56d0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.cpp, строка 58 · function

```
FItemContextMenuWidgetConstructor::CreateWidget::__anon4543c56d0102()
```

Лямбда AST · строки 58–70

```
57 Захват лямбды — [Button, DataStorage, WidgetRow]
59 Если (FWidgetContextMenuColumn* ContextMenuColumn = DataStorage->GetColumn<FWidgetContextMenuColumn>(WidgetRow))
61   Если (ContextMenuColumn->OnContextMenuOpening && ContextMenuColumn->OnContextMenuOpening->IsBound())
63     Объявляет — const FVector2f SummonLocation = FSlateApplication::Get().GetCursorPos();
64     Объявляет — FWidgetPath ButtonWidgetPath = FWidgetPath();
65     Вызывает FSlateApplication::Get().FindPathToWidget(Button, ButtonWidgetPath)
66     Вызывает FSlateApplication::Get().PushMenu(Button->AsShared(), ButtonWidgetPath, ContextMenuColumn->OnContextMenuOpening->Execute().ToSharedRef(), SummonLocation, FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
69 Возвращает FReply::Handled()
```

<a id="sym-236870"></a>

## FItemContextMenuWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.cpp, строка 75 · function

```
TConstArrayView<const UScriptStruct * > FItemContextMenuWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 75–80

```
77 Объявляет — using namespace UE::Editor::DataStorage;
78 Объявляет — static TTypedElementColumnTypeList<FWidgetContextMenuColumn> Columns;
79 Возвращает Columns
```

<a id="sym-236871"></a>

## UItemContextMenuWidgetFactory::~UItemContextMenuWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 19 · prototype

```
UItemContextMenuWidgetFactory::~UItemContextMenuWidgetFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236872"></a>

## UItemContextMenuWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 21 · prototype

```
void UItemContextMenuWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236865)

<a id="sym-236873"></a>

## UItemContextMenuWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 22 · prototype

```
void UItemContextMenuWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236866)

<a id="sym-236874"></a>

## FItemContextMenuWidgetConstructor::FItemContextMenuWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 33 · prototype

```
FItemContextMenuWidgetConstructor::FItemContextMenuWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236867)

<a id="sym-236875"></a>

## FItemContextMenuWidgetConstructor::~FItemContextMenuWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 34 · prototype

```
FItemContextMenuWidgetConstructor::~FItemContextMenuWidgetConstructor()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236876"></a>

## FItemContextMenuWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 36 · prototype

```
TSharedPtr<SWidget> FItemContextMenuWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236868)

<a id="sym-236877"></a>

## FItemContextMenuWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Header/ItemContextMenuWidget.h, строка 43 · prototype

```
TConstArrayView<const UScriptStruct * > FItemContextMenuWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236870)

<a id="sym-236878"></a>

## UAssetPreviewThumbnailWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 27 · function

```
void UAssetPreviewThumbnailWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 27–36

```
29 Объявляет — using namespace UE::Editor::DataStorage;
31 Вызывает DataStorageUi.RegisterWidgetPurpose( IUiProvider::FPurposeInfo("AssetPreview", "Thumbnail", NAME_None, IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("AssetPreviewThumbnailPurpose", "Specific purpose display thumbnails in the AssetPreview."), IUiProvider::FPurposeInfo("ContentBrowser", "Thumbnail", NAME_None).GeneratePurposeID()))
```

<a id="sym-236879"></a>

## UAssetPreviewThumbnailWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 39 · function

```
void UAssetPreviewThumbnailWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 39–46

```
42 Объявляет — using namespace UE::Editor::DataStorage::Queries;
43 Вызывает DataStorageUi.RegisterWidgetFactory<FAssetPreviewThumbnailWidgetConstructor>( DataStorageUi.FindPurpose(IUiProvider::FPurposeInfo("AssetPreview", "Thumbnail", NAME_None).GeneratePurposeID()), TColumn<FAssetTag>() || TColumn<FFolderTag>())
```

<a id="sym-236880"></a>

## FAssetPreviewThumbnailWidgetConstructor::FAssetPreviewThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 48 · function

```
FAssetPreviewThumbnailWidgetConstructor::FAssetPreviewThumbnailWidgetConstructor()
```

AST · строки 48–51

```
49 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
50 Пустое тело функции.
```

<a id="sym-236881"></a>

## FAssetPreviewThumbnailWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 53 · function

```
TSharedPtr<SWidget> FAssetPreviewThumbnailWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 53–181

```
58 Объявляет — using namespace UE::Editor::DataStorage;
60 Объявляет — bool bIsAsset = DataStorage->HasColumns<FAssetTag>(TargetRow);
61 Объявляет — const FName NamePurposeTableName = TEXT("Editor_WidgetTable");
63 Если (FSizeValueColumn_Experimental* SizeValueColumn = DataStorage->GetColumn<FSizeValueColumn_Experimental>(WidgetRow))
65   Записывает в SizeValueColumn->SizeValue значение bIsThumbnailExpandedGlobal ? 256.f : 128.f
68 Объявляет — IUiProvider::FWidgetConstructorPtr OutThumbnailWidgetConstructorPtr;
69 Объявляет — auto AssignThumbnailWidgetToColumn = [&OutThumbnailWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutThumbnailWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
76 Объявляет — UE::Editor::DataStorage::FMetaData ThumbnailMeta;
77 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName(), true)
78 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName(), true)
79 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName(), false)
80 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName(), false)
81 Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailCanDisplayEditModePrimitiveTools(), true)
82 Объявляет — const FGenericMetaDataView ThumbnailMetaView = FGenericMetaDataView(ThumbnailMeta);
84 Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ThumbnailColumns = GetThumbnailColumns();
85 Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose( IUiProvider::FPurposeInfo("ContentBrowser", "Thumbnail", NAME_None).GeneratePurposeID()), IUiProvider::EMatchApproach::LongestMatch, ThumbnailColumns, ThumbnailMetaView, AssignThumbnailWidgetToColumn)
92 Объявляет — TSharedPtr<SWidget> ThumbnailWidget = SNullWidget::NullWidget;
94 Объявляет — RowHandle ThumbnailWidgetRowHandle = InvalidRowHandle;
95 Если (OutThumbnailWidgetConstructorPtr)
97   Если (ThumbnailWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(NamePurposeTableName)); DataStorage->IsRowAvailable(ThumbnailWidgetRowHandle))
101     Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
104     Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FTableRowParentColumn{ .Parent = WidgetRow })
106     Записывает в ThumbnailWidget значение DataStorageUi->ConstructWidget(ThumbnailWidgetRowHandle, *OutThumbnailWidgetConstructorPtr, ThumbnailMetaView)
110 Если (!ThumbnailWidget.IsValid())
112   Записывает в ThumbnailWidget значение SNullWidget::NullWidget
116 Если (FLocalWidgetTooltipColumn_Experimental* WidgetTooltipColumn = DataStorage->GetColumn<FLocalWidgetTooltipColumn_Experimental>(WidgetRow))
118   Записывает в WidgetTooltipColumn->Tooltip значение ThumbnailWidget->GetToolTip()
122 Если (bIsAsset)
124   Возвращает SNew(SBox) [ SNew(SOverlay) + SOverlay::Slot() [ ThumbnailWidget.ToSharedRef() ] // Overlay for incrementing Thumbnail Size + SOverlay::Slot() .Padding(2.f) .HAlign(HAlign_Right) .VAlign(VAlign_Top) [ SNew(SBox) .WidthOverride(20.f) .HeightOverride(20.f) [ SNew(SButton) .ContentPadding(0.f) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton")) .OnClicked_Lambda([DataStorage, WidgetRow] () { using namespace UE::Editor::DataStorage; bIsThumbnailExpandedGlobal = !bIsThumbnailExpandedGlobal; if (FSizeValueColumn_Experimental* ThumbnailSizeValueColumn = DataStorage->GetColumn<FSizeValueColumn_Experimental>(WidgetRow)) { if (bIsThumbnailExpandedGlobal) { ThumbnailSizeValueColumn->SizeValue = 256.f; } else { ThumbnailSizeValueColumn->SizeValue = 128.f; } } return FReply::Handled(); }) [ SNew(SImage) .Image_Lambda([] () { if (bIsThumbnailExpandedGlobal) { return FAppStyle::GetBrush("Icons.Minus"); } return FAppStyle::GetBrush("Icons.Plus"); }) ] ] ] ]
180 Возвращает ThumbnailWidget
```

<a id="sym-236882"></a>

## FAssetPreviewThumbnailWidgetConstructor::CreateWidget::__anonb53512a50102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 70 · function

```
FAssetPreviewThumbnailWidgetConstructor::CreateWidget::__anonb53512a50102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [&OutThumbnailWidgetConstructorPtr]
71 Записывает в OutThumbnailWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
71 Операция — ;
72 Возвращает false
```

<a id="sym-236883"></a>

## FAssetPreviewThumbnailWidgetConstructor::CreateWidget::__anonb53512a50202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 147 · function

```
FAssetPreviewThumbnailWidgetConstructor::CreateWidget::__anonb53512a50202()
```

Лямбда AST · строки 147–163

```
146 Захват лямбды — [DataStorage, WidgetRow]
148 Объявляет — using namespace UE::Editor::DataStorage;
150 Записывает в bIsThumbnailExpandedGlobal значение !bIsThumbnailExpandedGlobal
151 Если (FSizeValueColumn_Experimental* ThumbnailSizeValueColumn = DataStorage->GetColumn<FSizeValueColumn_Experimental>(WidgetRow))
153   Если (bIsThumbnailExpandedGlobal)
155     Записывает в ThumbnailSizeValueColumn->SizeValue значение 256.f
157   Иначе
159     Записывает в ThumbnailSizeValueColumn->SizeValue значение 128.f
162 Возвращает FReply::Handled()
```

<a id="sym-236884"></a>

## FAssetPreviewThumbnailWidgetConstructor::CreateWidget::__anonb53512a50302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 167 · function

```
FAssetPreviewThumbnailWidgetConstructor::CreateWidget::__anonb53512a50302()
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — []
168 Если (bIsThumbnailExpandedGlobal)
170   Возвращает FAppStyle::GetBrush("Icons.Minus")
172 Возвращает FAppStyle::GetBrush("Icons.Plus")
```

<a id="sym-236885"></a>

## FAssetPreviewThumbnailWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 183 · function

```
TConstArrayView<const UScriptStruct * > FAssetPreviewThumbnailWidgetConstructor::GetAdditionalColumnsList() const
```

AST · строки 183–193

```
185 Объявляет — using namespace UE::Editor::DataStorage;
187 Объявляет — static const TTypedElementColumnTypeList< FSizeValueColumn_Experimental, FThumbnailEditModeColumn_Experimental, FLocalWidgetTooltipColumn_Experimental> Columns;
192 Возвращает Columns
```

<a id="sym-236886"></a>

## FAssetPreviewThumbnailWidgetConstructor::GetThumbnailColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.cpp, строка 195 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewThumbnailWidgetConstructor::GetThumbnailColumns()
```

AST · строки 195–203

```
197 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> ThumbnailColumns( { TWeakObjectPtr(FAssetTag::StaticStruct()), TWeakObjectPtr(FFolderTag::StaticStruct()) });
202 Возвращает ThumbnailColumns
```

<a id="sym-236887"></a>

## UAssetPreviewThumbnailWidgetFactory::~UAssetPreviewThumbnailWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 20 · prototype

```
UAssetPreviewThumbnailWidgetFactory::~UAssetPreviewThumbnailWidgetFactory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236888"></a>

## UAssetPreviewThumbnailWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 22 · prototype

```
void UAssetPreviewThumbnailWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236878)

<a id="sym-236889"></a>

## UAssetPreviewThumbnailWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 23 · prototype

```
void UAssetPreviewThumbnailWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236879)

<a id="sym-236890"></a>

## FAssetPreviewThumbnailWidgetConstructor::FAssetPreviewThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 34 · prototype

```
FAssetPreviewThumbnailWidgetConstructor::FAssetPreviewThumbnailWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236880)

<a id="sym-236891"></a>

## FAssetPreviewThumbnailWidgetConstructor::~FAssetPreviewThumbnailWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 35 · prototype

```
FAssetPreviewThumbnailWidgetConstructor::~FAssetPreviewThumbnailWidgetConstructor()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236892"></a>

## FAssetPreviewThumbnailWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 37 · prototype

```
TSharedPtr<SWidget> FAssetPreviewThumbnailWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236881)

<a id="sym-236893"></a>

## FAssetPreviewThumbnailWidgetConstructor::GetAdditionalColumnsList

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 44 · prototype

```
TConstArrayView<const UScriptStruct * > FAssetPreviewThumbnailWidgetConstructor::GetAdditionalColumnsList() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236885)

<a id="sym-236894"></a>

## FAssetPreviewThumbnailWidgetConstructor::GetThumbnailColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/AssetPreview/Widgets/Thumbnail/AssetPreviewThumbnailWidget.h, строка 48 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetPreviewThumbnailWidgetConstructor::GetThumbnailColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236886)

Комментарий исходника

```
Get the columns used for the Thumbnail TEDS widget
```

<a id="sym-236895"></a>

## UContentBrowserListViewNameWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 28 · function

```
void UContentBrowserListViewNameWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 28–37

```
30 Объявляет — using namespace UE::Editor::DataStorage::Queries;
32 Вызывает DataStorageUi.RegisterWidgetPurpose( IUiProvider::FPurposeInfo("ContentBrowser", "RowLabel", NAME_None, IUiProvider::EPurposeType::UniqueByNameAndColumn, LOCTEXT("ContentBrowserLabelWidget_PurposeDescription", "Widget that display a Label + Thumbnail in the Content Browser."), IUiProvider::FPurposeInfo("General", "RowLabel", NAME_None).GeneratePurposeID()))
```

<a id="sym-236896"></a>

## UContentBrowserListViewNameWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 39 · function

```
void UContentBrowserListViewNameWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 39–46

```
42 Объявляет — using namespace UE::Editor::DataStorage::Queries;
43 Вызывает DataStorageUi.RegisterWidgetFactory<FContentBrowserListViewNameWidgetConstructor>( DataStorageUi.FindPurpose(WidgetPurpose), TColumn<FAssetNameColumn>() && (TColumn<FAssetTag>() || TColumn<FFolderTag>()))
```

<a id="sym-236897"></a>

## FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 48 · function

```
FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor()
```

AST · строки 48–51

```
49 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
50 Пустое тело функции.
```

<a id="sym-236898"></a>

## FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 53 · function

```
FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor(const UScriptStruct * TypeInfo)
```

AST · строки 53–56

```
54 Инициализирует — : FSimpleWidgetConstructor(TypeInfo)
55 Пустое тело функции.
```

<a id="sym-236899"></a>

## FContentBrowserListViewNameWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 58 · function

```
TSharedPtr<SWidget> FContentBrowserListViewNameWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 58–181

```
62 Объявляет — using namespace UE::Editor::DataStorage;
64 Если (DataStorage->IsRowAvailable(TargetRow))
66   Объявляет — UE::Editor::DataStorage::RowHandle ParentWidgetRowHandle = UE::Editor::DataStorage::InvalidRowHandle;
67   Если (FTableRowParentColumn* ParentWidgetRow = DataStorage->GetColumn<FTableRowParentColumn>(WidgetRow))
69     Записывает в ParentWidgetRowHandle значение ParentWidgetRow->Parent
72   Объявляет — IUiProvider::FWidgetConstructorPtr OutThumbnailWidgetConstructorPtr;
73   Объявляет — IUiProvider::FWidgetConstructorPtr OutLabelWidgetConstructorPtr;
75   Объявляет — auto AssignThumbnailWidgetToColumn = [&OutThumbnailWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutThumbnailWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
81   Объявляет — auto AssignLabelWidgetToColumn = [&OutLabelWidgetConstructorPtr] (IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>) { OutLabelWidgetConstructorPtr = MoveTemp(WidgetConstructor);; return false; };
88   Объявляет — UE::Editor::DataStorage::FMetaData ThumbnailMeta;
89   Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName(), true)
90   Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName(), true)
91   Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName(), false)
93   Вызывает ThumbnailMeta.AddOrSetMutableData(TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName(), false)
96   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> ThumbnailColumns;
97   Вызывает DataStorage->ListColumns(TargetRow, [&ThumbnailColumns](const UScriptStruct& ColumnType) { ThumbnailColumns.Emplace(&ColumnType); return true; })
103   Объявляет — const IUiProvider::FPurposeID ThumbnailPurposeID = IUiProvider::FPurposeInfo("ContentBrowser", "Thumbnail", NAME_None).GeneratePurposeID();
104   Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(ThumbnailPurposeID), IUiProvider::EMatchApproach::LongestMatch, ThumbnailColumns, Arguments, AssignThumbnailWidgetToColumn)
106   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> LabelColumns = GetLabelColumns();
108   Объявляет — const UE::Editor::DataStorage::IUiProvider::FPurposeID ContentBrowserNameWidgetPurposeId = IUiProvider::FPurposeInfo("ContentBrowser", "RowLabel", NAME_None).GeneratePurposeID();
109   Вызывает DataStorageUi->CreateWidgetConstructors(DataStorageUi->FindPurpose(ContentBrowserNameWidgetPurposeId), IUiProvider::EMatchApproach::ExactMatch, LabelColumns, Arguments, AssignLabelWidgetToColumn)
112   Объявляет — constexpr float ThumbnailNameHorizontalPadding = 8.f;
114   Объявляет — TSharedPtr<SWidget> ThumbnailWidget = SNullWidget::NullWidget;
115   Объявляет — TSharedPtr<SWidget> LabelWidget = SNullWidget::NullWidget;
117   Объявляет — UE::Editor::DataStorage::RowHandle ThumbnailWidgetRowHandle = UE::Editor::DataStorage::InvalidRowHandle;
118   Если (OutThumbnailWidgetConstructorPtr)
120     Если (ThumbnailWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(TedsAssetDataHelper::TableView::GetWidgetTableName())); ThumbnailWidgetRowHandle != UE::Editor::DataStorage::InvalidRowHandle)
123       Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
126       Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FTableRowParentColumn{ .Parent = ParentWidgetRowHandle })
133       Если (FSizeValueColumn_Experimental* TileItemSizeColumn = DataStorage->GetColumn<FSizeValueColumn_Experimental>(WidgetRow))
135         Вызывает DataStorage->AddColumn(ThumbnailWidgetRowHandle, FSizeValueColumn_Experimental{ .SizeValue = TileItemSizeColumn->SizeValue })
138       Записывает в ThumbnailWidget значение DataStorageUi->ConstructWidget(ThumbnailWidgetRowHandle, *OutThumbnailWidgetConstructorPtr, Arguments)
142   Объявляет — UE::Editor::DataStorage::RowHandle LabelWidgetRowHandle = UE::Editor::DataStorage::InvalidRowHandle;
143   Если (OutLabelWidgetConstructorPtr)
145     Если (LabelWidgetRowHandle = DataStorage->AddRow(DataStorage->FindTable(TedsAssetDataHelper::TableView::GetWidgetTableName())); ThumbnailWidgetRowHandle != UE::Editor::DataStorage::InvalidRowHandle)
148       Вызывает DataStorage->AddColumn(LabelWidgetRowHandle, FTypedElementRowReferenceColumn{ .Row = TargetRow })
150       Записывает в LabelWidget значение DataStorageUi->ConstructWidget(LabelWidgetRowHandle, *OutLabelWidgetConstructorPtr, Arguments)
154   Если (!ThumbnailWidget.IsValid())
156     Записывает в ThumbnailWidget значение SNullWidget::NullWidget
159   Если (!LabelWidget.IsValid())
161     Записывает в LabelWidget значение SNullWidget::NullWidget
164   Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ ThumbnailWidget.ToSharedRef() ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(ThumbnailNameHorizontalPadding, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) [ LabelWidget.ToSharedRef() ]
180 Возвращает SNullWidget::NullWidget
```

<a id="sym-236900"></a>

## FContentBrowserListViewNameWidgetConstructor::CreateWidget::__anon00f485ec0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 76 · function

```
FContentBrowserListViewNameWidgetConstructor::CreateWidget::__anon00f485ec0102(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&OutThumbnailWidgetConstructorPtr]
77 Записывает в OutThumbnailWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
77 Операция — ;
78 Возвращает false
```

<a id="sym-236901"></a>

## FContentBrowserListViewNameWidgetConstructor::CreateWidget::__anon00f485ec0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 82 · function

```
FContentBrowserListViewNameWidgetConstructor::CreateWidget::__anon00f485ec0202(IUiProvider::FWidgetConstructorPtr WidgetConstructor, TConstArrayView<TWeakObjectPtr<const UScriptStruct>>)
```

Лямбда AST · строки 82–85

```
81 Захват лямбды — [&OutLabelWidgetConstructorPtr]
83 Записывает в OutLabelWidgetConstructorPtr значение MoveTemp(WidgetConstructor)
83 Операция — ;
84 Возвращает false
```

<a id="sym-236902"></a>

## FContentBrowserListViewNameWidgetConstructor::CreateWidget::__anon00f485ec0302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 98 · function

```
FContentBrowserListViewNameWidgetConstructor::CreateWidget::__anon00f485ec0302(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 98–101

```
97 Захват лямбды — [&ThumbnailColumns]
99 Вызывает ThumbnailColumns.Emplace(&ColumnType)
100 Возвращает true
```

<a id="sym-236903"></a>

## FContentBrowserListViewNameWidgetConstructor::GetLabelColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.cpp, строка 183 · function

```
TArray<TWeakObjectPtr<const UScriptStruct>> FContentBrowserListViewNameWidgetConstructor::GetLabelColumns()
```

AST · строки 183–187

```
185 Объявляет — static TArray<TWeakObjectPtr<const UScriptStruct>> LabelColumns({ TWeakObjectPtr(FAssetNameColumn::StaticStruct()) });
186 Возвращает LabelColumns
```

<a id="sym-236904"></a>

## UContentBrowserListViewNameWidgetFactory::~UContentBrowserListViewNameWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 26 · prototype

```
UContentBrowserListViewNameWidgetFactory::~UContentBrowserListViewNameWidgetFactory()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236905"></a>

## UContentBrowserListViewNameWidgetFactory::RegisterWidgetPurposes

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 28 · prototype

```
void UContentBrowserListViewNameWidgetFactory::RegisterWidgetPurposes(UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236895)

<a id="sym-236906"></a>

## UContentBrowserListViewNameWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 30 · prototype

```
void UContentBrowserListViewNameWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236896)

<a id="sym-236907"></a>

## FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 41 · prototype

```
FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236897)

<a id="sym-236908"></a>

## FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 42 · prototype

```
FContentBrowserListViewNameWidgetConstructor::FContentBrowserListViewNameWidgetConstructor(const UScriptStruct * TypeInfo)
```

[Разбор связанной реализации](symbols-0237.md#sym-236898)

<a id="sym-236909"></a>

## FContentBrowserListViewNameWidgetConstructor::~FContentBrowserListViewNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 43 · prototype

```
FContentBrowserListViewNameWidgetConstructor::~FContentBrowserListViewNameWidgetConstructor()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236910"></a>

## FContentBrowserListViewNameWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 45 · prototype

```
TSharedPtr<SWidget> FContentBrowserListViewNameWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236899)

<a id="sym-236911"></a>

## FContentBrowserListViewNameWidgetConstructor::GetLabelColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/ContentBrowserListViewNameWidget.h, строка 53 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FContentBrowserListViewNameWidgetConstructor::GetLabelColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236903)

<a id="sym-236912"></a>

## UE::DynamicColumn::Utilities::GetAssetData

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.cpp, строка 19 · function

```
FAssetData UE::DynamicColumn::Utilities::GetAssetData(const FString & InRawPath)
```

AST · строки 19–34

```
21 Объявляет — const FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
22 Объявляет — FSoftObjectPath ObjectPath = FSoftObjectPath(InRawPath);
23 Объявляет — FAssetData AssetData = AssetRegistryModule.Get().GetAssetByObjectPath(ObjectPath);
24 Если (!AssetData.IsValid())
27   Объявляет — FString ObjectPathAsString = ObjectPath.ToString();
28   Если (ObjectPathAsString.RemoveFromEnd(TEXT("_C")))
30     Записывает в AssetData значение AssetRegistryModule.Get().GetAssetByObjectPath(FSoftObjectPath(ObjectPathAsString))
33 Возвращает AssetData
```

<a id="sym-236913"></a>

## UDynamicAssetDataColumnBaseWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.cpp, строка 37 · function

```
void UDynamicAssetDataColumnBaseWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 37–47

```
40 Объявляет — using namespace UE::Editor::DataStorage::Queries;
41 Вызывает DataStorageUi.RegisterWidgetFactory<FDynamicAssetDataColumnBaseWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FItemStringAttributeColumn_Experimental>("ParentClass"))
42 Вызывает DataStorageUi.RegisterWidgetFactory<FDynamicAssetDataColumnBaseWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FItemStringAttributeColumn_Experimental>("Skeleton"))
43 Вызывает DataStorageUi.RegisterWidgetFactory<FDynamicAssetDataColumnBaseWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FItemStringAttributeColumn_Experimental>("SourceTexture"))
44 Вызывает DataStorageUi.RegisterWidgetFactory<FDynamicAssetDataColumnBaseWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FItemStringAttributeColumn_Experimental>("PhysicsAsset"))
45 Вызывает DataStorageUi.RegisterWidgetFactory<FDynamicAssetDataColumnBaseWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FItemStringAttributeColumn_Experimental>("ShadowPhysicsAsset"))
```

<a id="sym-236914"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::FDynamicAssetDataColumnBaseWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.cpp, строка 49 · function

```
FDynamicAssetDataColumnBaseWidgetConstructor::FDynamicAssetDataColumnBaseWidgetConstructor()
```

AST · строки 49–52

```
50 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
51 Пустое тело функции.
```

<a id="sym-236915"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.cpp, строка 54 · function

```
TSharedPtr<SWidget> FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 54–97

```
59 Объявляет — using namespace UE::Editor::DataStorage;
60 Объявляет — using namespace UE::Editor::DataStorage::Queries;
62 Объявляет — FAttributeBinder Binder(TargetRow, DataStorage);
64 Объявляет — FName* DynamicTemplates = MatchedDynamicTemplates.Find(FItemStringAttributeColumn_Experimental::StaticStruct());
66 Если (!DynamicTemplates)
68   Возвращает SNullWidget::NullWidget
71 Объявляет — const TAttribute<FAssetData>& AssetDataAttribute = Binder.BindData(*DynamicTemplates, &FItemStringAttributeColumn_Experimental::Value, [DataStorage] (const FString& InValue) { const FMapKey ReferencedAssetRowKey = FMapKey(FSoftObjectPath(InValue)); const RowHandle ReferencedRow = DataStorage->LookupMappedRow(UE::Editor::AssetData::MappingDomain, ReferencedAssetRowKey); if (ReferencedRow != InvalidRowHandle) { FAttributeBinder Binder(ReferencedRow, DataStorage); return Binder.BindData(&FAssetDataColumn_Experimental::AssetData, FAssetData()).Get(); } // Fallback to try to get the asset data from the Path return UE::DynamicColumn::Utilities::GetAssetData(InValue); });
84 Объявляет — const FOnNavigateAsset& OnNavigate = FOnNavigateAsset::CreateLambda([] (const FAssetData& InAssetData) { IContentBrowserSingleton::Get().SyncBrowserToAssets({ InAssetData }); });
89 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SHyperlinkAssetPreviewWidget) .AssetData(AssetDataAttribute) .OnNavigateAsset(OnNavigate) ]
```

<a id="sym-236916"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget::__anon858a7f9d0102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.cpp, строка 72 · function

```
FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget::__anon858a7f9d0102(const FString& InValue)
```

Лямбда AST · строки 72–82

```
71 Захват лямбды — [DataStorage]
73 Объявляет — const FMapKey ReferencedAssetRowKey = FMapKey(FSoftObjectPath(InValue));
74 Объявляет — const RowHandle ReferencedRow = DataStorage->LookupMappedRow(UE::Editor::AssetData::MappingDomain, ReferencedAssetRowKey);
75 Если (ReferencedRow != InvalidRowHandle)
77   Объявляет — FAttributeBinder Binder(ReferencedRow, DataStorage);
78   Возвращает Binder.BindData(&FAssetDataColumn_Experimental::AssetData, FAssetData()).Get()
81 Возвращает UE::DynamicColumn::Utilities::GetAssetData(InValue)
```

<a id="sym-236917"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget::__anon858a7f9d0202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.cpp, строка 85 · function

```
FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget::__anon858a7f9d0202(const FAssetData& InAssetData)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — []
86 Вызывает IContentBrowserSingleton::Get().SyncBrowserToAssets({ InAssetData })
```

<a id="sym-236918"></a>

## UDynamicAssetDataColumnBaseWidgetFactory::~UDynamicAssetDataColumnBaseWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.h, строка 16 · prototype

```
UDynamicAssetDataColumnBaseWidgetFactory::~UDynamicAssetDataColumnBaseWidgetFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236919"></a>

## UDynamicAssetDataColumnBaseWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.h, строка 18 · prototype

```
void UDynamicAssetDataColumnBaseWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236913)

<a id="sym-236920"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::FDynamicAssetDataColumnBaseWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.h, строка 28 · prototype

```
FDynamicAssetDataColumnBaseWidgetConstructor::FDynamicAssetDataColumnBaseWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236914)

<a id="sym-236921"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::~FDynamicAssetDataColumnBaseWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.h, строка 29 · prototype

```
FDynamicAssetDataColumnBaseWidgetConstructor::~FDynamicAssetDataColumnBaseWidgetConstructor()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236922"></a>

## FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/DynamicAssetDataColumnBaseWidget.h, строка 31 · prototype

```
TSharedPtr<SWidget> FDynamicAssetDataColumnBaseWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236915)

<a id="sym-236923"></a>

## SHyperlinkAssetToolTip::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 15 · function

```
SHyperlinkAssetToolTip::SLATE_BEGIN_ARGS(SHyperlinkAssetToolTip)
```

AST · строки 15–17

```
16 Инициализирует — : _HyperlinkAssetPreview()
17 Пустое тело функции.
```

<a id="sym-236924"></a>

## SHyperlinkAssetToolTip::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 19 · function

```
SHyperlinkAssetToolTip::SLATE_ARGUMENT(TSharedPtr<SHyperlinkAssetPreviewWidget>,HyperlinkAssetPreview)
```

Границы Ctags · строки 19–32

```
25 Записывает в HyperlinkAssetPreview значение InArgs._HyperlinkAssetPreview
27 Вызывает SToolTip::Construct( SToolTip::FArguments() .TextMargin(0.f) .BorderImage(FAppStyle::GetBrush("AssetThumbnail.Tooltip.Border")) )
```

<a id="sym-236925"></a>

## SHyperlinkAssetToolTip::IsEmpty

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 34 · function

```
bool SHyperlinkAssetToolTip::IsEmpty() const
```

AST · строки 34–37

```
36 Возвращает !HyperlinkAssetPreview.IsValid()
```

<a id="sym-236926"></a>

## SHyperlinkAssetToolTip::OnOpening

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 39 · function

```
void SHyperlinkAssetToolTip::OnOpening()
```

AST · строки 39–46

```
41 Объявляет — TSharedPtr<SHyperlinkAssetPreviewWidget> AssetViewItemPin = HyperlinkAssetPreview.Pin();
42 Если (AssetViewItemPin.IsValid())
44   Вызывает SetContentWidget(AssetViewItemPin->GetThumbnailWidget())
```

<a id="sym-236927"></a>

## SHyperlinkAssetToolTip::OnClosed

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 48 · function

```
void SHyperlinkAssetToolTip::OnClosed()
```

Передаёт управление ResetContentWidget без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает ResetContentWidget()
```

<a id="sym-236928"></a>

## SHyperlinkAssetPreviewWidget::Construct

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 57 · function

```
void SHyperlinkAssetPreviewWidget::Construct(const FArguments & InArgs)
```

AST · строки 57–72

```
59 Записывает в AssetDataAttribute значение InArgs._AssetData
60 Записывает в AssetThumbnailTooltip значение MakeShared<FAssetThumbnail>(FAssetData(), 64, 64, UThumbnailManager::Get().GetSharedThumbnailPool())
61 Записывает в OnNavigateAssetDelegate значение InArgs._OnNavigateAsset
64 Вызывает SetToolTip(SNew(SHyperlinkAssetToolTip).HyperlinkAssetPreview(SharedThis(this)))
66 Вызывает SHyperlink::Construct( SHyperlink::FArguments() .Visibility(this, &SHyperlinkAssetPreviewWidget::GetHyperlinkVisibility) .Text(this, &SHyperlinkAssetPreviewWidget::GetAssetDisplayName) .OnNavigate(this, &SHyperlinkAssetPreviewWidget::OnNavigate_Internal) .Style(FAppStyle::Get(), "Common.GotoBlueprintHyperlink"))
```

<a id="sym-236929"></a>

## SHyperlinkAssetPreviewWidget::GetThumbnailWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 74 · function

```
TSharedRef<SWidget> SHyperlinkAssetPreviewWidget::GetThumbnailWidget() const
```

AST · строки 74–99

```
76 Объявляет — FAssetData AssetData = FAssetData();
77 Если (AssetDataAttribute.IsSet())
79   Записывает в AssetData значение AssetDataAttribute.Get()
82 Объявляет — FAssetThumbnailConfig ThumbnailConfig;
83 Записывает в ThumbnailConfig.bAllowFadeIn значение true
84 Записывает в ThumbnailConfig.bAllowHintText значение false
85 Записывает в ThumbnailConfig.bAllowRealTimeOnHovered значение false
86 Записывает в ThumbnailConfig.bForceGenericThumbnail значение !AssetData.IsValid()
87 Записывает в ThumbnailConfig.AllowAssetSpecificThumbnailOverlay значение !ThumbnailConfig.bForceGenericThumbnail
88 Записывает в ThumbnailConfig.ThumbnailLabel значение EThumbnailLabel::ClassName
89 Записывает в ThumbnailConfig.GenericThumbnailSize значение 64.f
90 Записывает в ThumbnailConfig.ShowAssetColor значение true
92 Если (AssetThumbnailTooltip->GetAssetData() != AssetData)
94   Вызывает AssetThumbnailTooltip->SetAsset(AssetData)
95   Вызывает AssetThumbnailTooltip->RefreshThumbnail()
98 Возвращает AssetThumbnailTooltip->MakeThumbnailWidget(ThumbnailConfig)
```

<a id="sym-236930"></a>

## SHyperlinkAssetPreviewWidget::OnNavigate_Internal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 101 · function

```
void SHyperlinkAssetPreviewWidget::OnNavigate_Internal() const
```

AST · строки 101–111

```
103 Если (AssetDataAttribute.IsSet())
105   Объявляет — FAssetData AssetData = AssetDataAttribute.Get();
106   Если (AssetData.IsValid())
108     Вызывает OnNavigateAssetDelegate.ExecuteIfBound(AssetData)
```

<a id="sym-236931"></a>

## SHyperlinkAssetPreviewWidget::GetHyperlinkVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 113 · function

```
EVisibility SHyperlinkAssetPreviewWidget::GetHyperlinkVisibility() const
```

AST · строки 113–121

```
115 Если (AssetDataAttribute.IsSet())
117   Объявляет — FAssetData AssetData = AssetDataAttribute.Get();
118   Возвращает AssetData.IsValid() ? EVisibility::Visible : EVisibility::Collapsed
120 Возвращает EVisibility::Collapsed
```

<a id="sym-236932"></a>

## SHyperlinkAssetPreviewWidget::GetAssetDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.cpp, строка 123 · function

```
FText SHyperlinkAssetPreviewWidget::GetAssetDisplayName() const
```

AST · строки 123–134

```
125 Если (AssetDataAttribute.IsSet())
127   Объявляет — const FAssetData& AssetData = AssetDataAttribute.Get();
128   Если (AssetData.IsValid())
130     Возвращает FText::FromName(AssetData.AssetName)
133 Возвращает FText::GetEmpty()
```

<a id="sym-236933"></a>

## SHyperlinkAssetPreviewWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.h, строка 17 · function

```
SHyperlinkAssetPreviewWidget::SLATE_BEGIN_ARGS(SHyperlinkAssetPreviewWidget)
```

AST · строки 17–18

```
18 Пустое тело функции.
```

<a id="sym-236934"></a>

## SHyperlinkAssetPreviewWidget::SLATE_ATTRIBUTE

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.h, строка 20 · prototype

```
SHyperlinkAssetPreviewWidget::SLATE_ATTRIBUTE(FAssetData,AssetData)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-236935"></a>

## SHyperlinkAssetPreviewWidget::GetThumbnailWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.h, строка 30 · prototype

```
TSharedRef<SWidget> SHyperlinkAssetPreviewWidget::GetThumbnailWidget() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236929)

Комментарий исходника

```
Get the preview tooltip for the hyperlink text
```

<a id="sym-236936"></a>

## SHyperlinkAssetPreviewWidget::OnNavigate_Internal

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.h, строка 34 · prototype

```
void SHyperlinkAssetPreviewWidget::OnNavigate_Internal() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236930)

Комментарий исходника

```
Called when trying to navigate to the asset
```

<a id="sym-236937"></a>

## SHyperlinkAssetPreviewWidget::GetHyperlinkVisibility

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.h, строка 37 · prototype

```
EVisibility SHyperlinkAssetPreviewWidget::GetHyperlinkVisibility() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236931)

Комментарий исходника

```
Visible if the AssetData is valid, Collapsed otherwise
```

<a id="sym-236938"></a>

## SHyperlinkAssetPreviewWidget::GetAssetDisplayName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/SHyperlinkAssetPreviewWidget.h, строка 40 · prototype

```
FText SHyperlinkAssetPreviewWidget::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236932)

Комментарий исходника

```
Retrieve the asset name to use
```

<a id="sym-236939"></a>

## UStaticMeshTrianglesWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.cpp, строка 13 · function

```
void UStaticMeshTrianglesWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

AST · строки 13–18

```
16 Объявляет — using namespace UE::Editor::DataStorage::Queries;
17 Вызывает DataStorageUi.RegisterWidgetFactory<FStaticMeshTrianglesWidgetConstructor>(DataStorageUi.FindPurpose(DataStorageUi.GetGeneralWidgetPurposeID()), TColumn<FItemStringAttributeColumn_Experimental>("Triangles"))
```

<a id="sym-236940"></a>

## FStaticMeshTrianglesWidgetConstructor::FStaticMeshTrianglesWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.cpp, строка 20 · function

```
FStaticMeshTrianglesWidgetConstructor::FStaticMeshTrianglesWidgetConstructor()
```

AST · строки 20–23

```
21 Инициализирует — : FSimpleWidgetConstructor(StaticStruct())
22 Пустое тело функции.
```

<a id="sym-236941"></a>

## FStaticMeshTrianglesWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.cpp, строка 25 · function

```
TSharedPtr<SWidget> FStaticMeshTrianglesWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

AST · строки 25–35

```
30 Объявляет — UE::Editor::DataStorage::FAttributeBinder Binder(TargetRow, DataStorage);
32 Возвращает SNew(STextBlock) .Text(Binder.BindText(FName("Triangles"), &FItemStringAttributeColumn_Experimental::Value))
```

<a id="sym-236942"></a>

## UStaticMeshTrianglesWidgetFactory::~UStaticMeshTrianglesWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.h, строка 16 · prototype

```
UStaticMeshTrianglesWidgetFactory::~UStaticMeshTrianglesWidgetFactory()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236943"></a>

## UStaticMeshTrianglesWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.h, строка 18 · prototype

```
void UStaticMeshTrianglesWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236939)

<a id="sym-236944"></a>

## FStaticMeshTrianglesWidgetConstructor::FStaticMeshTrianglesWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.h, строка 29 · prototype

```
FStaticMeshTrianglesWidgetConstructor::FStaticMeshTrianglesWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236940)

<a id="sym-236945"></a>

## FStaticMeshTrianglesWidgetConstructor::~FStaticMeshTrianglesWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.h, строка 30 · prototype

```
FStaticMeshTrianglesWidgetConstructor::~FStaticMeshTrianglesWidgetConstructor()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236946"></a>

## FStaticMeshTrianglesWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Private/Widgets/StaticMeshTrianglesWidget.h, строка 32 · prototype

```
TSharedPtr<SWidget> FStaticMeshTrianglesWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236941)

<a id="sym-236947"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 12 · prototype

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailStatusMetaDataName()
```

[Разбор связанной реализации](symbols-0237.md#sym-236665)

<a id="sym-236948"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 13 · prototype

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailFadeInMetaDataName()
```

[Разбор связанной реализации](symbols-0237.md#sym-236666)

<a id="sym-236949"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 14 · prototype

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailHintTextMetaDataName()
```

[Разбор связанной реализации](symbols-0237.md#sym-236667)

<a id="sym-236950"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 15 · prototype

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailRealTimeOnHoveredMetaDataName()
```

[Разбор связанной реализации](symbols-0237.md#sym-236668)

<a id="sym-236951"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailSizeOffsetMetaDataName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 16 · prototype

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailSizeOffsetMetaDataName()
```

[Разбор связанной реализации](symbols-0237.md#sym-236669)

<a id="sym-236952"></a>

## TedsAssetDataHelper::MetaDataNames::GetThumbnailCanDisplayEditModePrimitiveTools

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 17 · prototype

```
FName TedsAssetDataHelper::MetaDataNames::GetThumbnailCanDisplayEditModePrimitiveTools()
```

[Разбор связанной реализации](symbols-0237.md#sym-236670)

<a id="sym-236953"></a>

## TedsAssetDataHelper::TableView::GetWidgetTableName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 22 · prototype

```
FName TedsAssetDataHelper::TableView::GetWidgetTableName()
```

[Разбор связанной реализации](symbols-0237.md#sym-236671)

<a id="sym-236954"></a>

## TedsAssetDataHelper::RemoveSlashFromStart

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 26 · prototype

```
FString TedsAssetDataHelper::RemoveSlashFromStart(const FString & InStringToModify)
```

[Разбор связанной реализации](symbols-0237.md#sym-236672)

Комментарий исходника

```
Remove all / from the start of InStringToModify
```

<a id="sym-236955"></a>

## TedsAssetDataHelper::RemoveAllFromLastSlash

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/TedsAssetDataHelper.h, строка 29 · prototype

```
FString TedsAssetDataHelper::RemoveAllFromLastSlash(const FString & InStringToModify)
```

[Разбор связанной реализации](symbols-0237.md#sym-236673)

Комментарий исходника

```
Remove Last / and successive char from InStringToModify
```

<a id="sym-236956"></a>

## UAssetDataLabelWidgetFactory::~UAssetDataLabelWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 25 · prototype

```
UAssetDataLabelWidgetFactory::~UAssetDataLabelWidgetFactory()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236957"></a>

## UAssetDataLabelWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 27 · prototype

```
void UAssetDataLabelWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236718)

<a id="sym-236958"></a>

## FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 38 · prototype

```
FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236719)

<a id="sym-236959"></a>

## FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 39 · prototype

```
FAssetDataLabelWidgetConstructor::FAssetDataLabelWidgetConstructor(const UScriptStruct * TypeInfo)
```

[Разбор связанной реализации](symbols-0237.md#sym-236720)

<a id="sym-236960"></a>

## FAssetDataLabelWidgetConstructor::~FAssetDataLabelWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 40 · prototype

```
FAssetDataLabelWidgetConstructor::~FAssetDataLabelWidgetConstructor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236961"></a>

## FAssetDataLabelWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 42 · prototype

```
TSharedPtr<SWidget> FAssetDataLabelWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236721)

<a id="sym-236962"></a>

## FAssetDataLabelWidgetConstructor::GetLabelColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetDataLabelWidget.h, строка 50 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> FAssetDataLabelWidgetConstructor::GetLabelColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236725)

<a id="sym-236963"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 21 · prototype

```
FText UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::GetShortName() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236785)

<a id="sym-236964"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 24 · prototype

```
int32 UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::Compare(const FAssetNameColumn & Left,const FAssetNameColumn & Right) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236786)

<a id="sym-236965"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 25 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FAssetNameWidgetSorter_NoSlash::CalculatePrefix(const FAssetNameColumn & Column,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236787)

<a id="sym-236966"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::GetShortName

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 31 · prototype

```
FText UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::GetShortName() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236788)

<a id="sym-236967"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::Compare

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 34 · prototype

```
int32 UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::Compare(const FAssetNameColumn & Left,const FAssetNameColumn & Right) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236789)

<a id="sym-236968"></a>

## UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::CalculatePrefix

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 35 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FAssetNameWidgetSorter_WithSlash::CalculatePrefix(const FAssetNameColumn & Column,uint32 ByteIndex) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236790)

<a id="sym-236969"></a>

## UAssetNameWidgetFactory::~UAssetNameWidgetFactory

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 45 · prototype

```
UAssetNameWidgetFactory::~UAssetNameWidgetFactory()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-236970"></a>

## UAssetNameWidgetFactory::RegisterWidgetConstructors

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 47 · prototype

```
void UAssetNameWidgetFactory::RegisterWidgetConstructors(UE::Editor::DataStorage::ICoreProvider & DataStorage,UE::Editor::DataStorage::IUiProvider & DataStorageUi) const
```

[Разбор связанной реализации](symbols-0237.md#sym-236791)

<a id="sym-236971"></a>

## FAssetNameWidgetConstructor::FAssetNameWidgetConstructor

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 58 · prototype

```
FAssetNameWidgetConstructor::FAssetNameWidgetConstructor()
```

[Разбор связанной реализации](symbols-0237.md#sym-236792)

<a id="sym-236972"></a>

## FAssetNameWidgetConstructor::CreateWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 60 · prototype

```
TSharedPtr<SWidget> FAssetNameWidgetConstructor::CreateWidget(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle TargetRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236793)

<a id="sym-236973"></a>

## FAssetNameWidgetConstructor::ConstructColumnSorters

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetNameWidget.h, строка 67 · prototype

```
TArray<TSharedPtr<const UE::Editor::DataStorage::FColumnSorterInterface>> FAssetNameWidgetConstructor::ConstructColumnSorters(UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-0237.md#sym-236794)

<a id="sym-236974"></a>

## STedsAssetPreviewWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 19 · function

```
STedsAssetPreviewWidget::SLATE_BEGIN_ARGS(STedsAssetPreviewWidget)
```

AST · строки 19–24

```
20 Инициализирует — : _WidgetPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("AssetPreview", "Default", NAME_None).GeneratePurposeID()) , _HeaderWidgetPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("AssetPreview", "Header", "Default").GeneratePurposeID()) , _ThumbnailWidgetPurpose(UE::Editor::DataStorage::IUiProvider::FPurposeInfo("AssetPreview", "Thumbnail", NAME_None).GeneratePurposeID()) , _TargetRow(UE::Editor::DataStorage::InvalidRowHandle)
24 Пустое тело функции.
```

<a id="sym-236975"></a>

## STedsAssetPreviewWidget::SLATE_ARGUMENT

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 27 · prototype

```
STedsAssetPreviewWidget::SLATE_ARGUMENT(UE::Editor::DataStorage::IUiProvider::FPurposeID,WidgetPurpose)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The widget purpose to use to create the tile widget
```

<a id="sym-236976"></a>

## STedsAssetPreviewWidget::GetWidgetRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 43 · prototype

```
UE::Editor::DataStorage::RowHandle STedsAssetPreviewWidget::GetWidgetRowHandle() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236799)

Комментарий исходника

```
Get the Widget Row Handle of this TedsWidget
```

<a id="sym-236977"></a>

## STedsAssetPreviewWidget::ReconstructTedsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 46 · prototype

```
void STedsAssetPreviewWidget::ReconstructTedsWidget()
```

[Разбор связанной реализации](symbols-0237.md#sym-236800)

Комментарий исходника

```
Reconstructs all the TedsWidget used in this widget
```

<a id="sym-236978"></a>

## STedsAssetPreviewWidget::SetTargetRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 49 · prototype

```
void STedsAssetPreviewWidget::SetTargetRow(UE::Editor::DataStorage::RowHandle InTargetRow)
```

[Разбор связанной реализации](symbols-0237.md#sym-236801)

Комментарий исходника

```
Set the current Target Row to use, needs ReconstructTedsWidget to change
```

<a id="sym-236979"></a>

## STedsAssetPreviewWidget::CreateTedsWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 53 · prototype

```
void STedsAssetPreviewWidget::CreateTedsWidget()
```

[Разбор связанной реализации](symbols-0237.md#sym-236802)

Комментарий исходника

```
Create and initialize the ITedsWidget
```

<a id="sym-236980"></a>

## STedsAssetPreviewWidget::ConstructWidget

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 56 · prototype

```
void STedsAssetPreviewWidget::ConstructWidget()
```

[Разбор связанной реализации](symbols-0237.md#sym-236803)

Комментарий исходника

```
Create all Teds widgets for this widget based on the current TargetRow
```

<a id="sym-236981"></a>

## STedsAssetPreviewWidget::GetHeaderColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 59 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetHeaderColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236809)

Комментарий исходника

```
Get the columns used for the Asset Preview Header TEDS widget
```

<a id="sym-236982"></a>

## STedsAssetPreviewWidget::GetThumbnailColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 62 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetThumbnailColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236810)

Комментарий исходника

```
Get the columns used for the Thumbnail TEDS widget
```

<a id="sym-236983"></a>

## STedsAssetPreviewWidget::GetBasicInfoColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 65 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetBasicInfoColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236811)

Комментарий исходника

```
Get the columns used for the Asset Preview BasicInfo TEDS widget
```

<a id="sym-236984"></a>

## STedsAssetPreviewWidget::GetAdvancedInfoColumns

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 68 · prototype

```
TArray<TWeakObjectPtr<const UScriptStruct>> STedsAssetPreviewWidget::GetAdvancedInfoColumns()
```

[Разбор связанной реализации](symbols-0237.md#sym-236812)

Комментарий исходника

```
Get the columns used for the Asset Preview AdvancedInfo TEDS widget
```

<a id="sym-236985"></a>

## STedsAssetPreviewWidget::GetReferencedRowHandle

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsAssetData/Public/Widgets/AssetPreview/STedsAssetPreviewWidget.h, строка 71 · prototype

```
UE::Editor::DataStorage::RowHandle STedsAssetPreviewWidget::GetReferencedRowHandle() const
```

[Разбор связанной реализации](symbols-0237.md#sym-236813)

Комментарий исходника

```
Get the current Target Row
```

<a id="sym-236986"></a>

## UE::Editor::ContentBrowser::__anoncbc7ec250102

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 41 · function

```
UE::Editor::ContentBrowser::__anoncbc7ec250102(IConsoleVariable* )
```

Лямбда AST · строки 41–54

```
40 Захват лямбды — []
42 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().GetModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
43 Объявляет — FTedsContentBrowserModule& TedsContentBrowserModule = FModuleManager::Get().GetModuleChecked<FTedsContentBrowserModule>(TEXT("TedsContentBrowser"));
45 Если (bEnableTedsContentBrowser)
47   Вызывает ContentBrowserModule.SetContentBrowserViewExtender( FContentBrowserModule::FCreateViewExtender::CreateStatic(&FTedsContentBrowserModule::CreateContentBrowserViewExtender))
50 Иначе
52   Вызывает ContentBrowserModule.SetContentBrowserViewExtender(nullptr)
```

<a id="sym-236987"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::CreateContentBrowserViewExtender

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 68 · function

```
TSharedPtr<IContentBrowserViewExtender> UE::Editor::ContentBrowser::FTedsContentBrowserModule::CreateContentBrowserViewExtender()
```

AST · строки 68–71

```
70 Возвращает MakeShared<FTedsContentBrowserViewExtender>()
```

<a id="sym-236988"></a>

## UE::Editor::ContentBrowser::__anoncbc7ec250202

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 79 · function

```
UE::Editor::ContentBrowser::__anoncbc7ec250202(IConsoleVariable* )
```

Лямбда AST · строки 79–90

```
78 Захват лямбды — []
80 Объявляет — FTedsContentBrowserModule& TedsContentBrowserModule = FModuleManager::Get().GetModuleChecked<FTedsContentBrowserModule>(TEXT("TedsContentBrowser"));
82 Если (bEnableTestContentSource)
84   Вызывает TedsContentBrowserModule.RegisterTestContentSource()
86 Иначе
88   Вызывает TedsContentBrowserModule.UnregisterTestContentSource()
```

<a id="sym-236989"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::RegisterTestContentSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 94 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::RegisterTestContentSource()
```

AST · строки 94–101

```
96 Вызывает IContentBrowserSingleton::Get().RegisterContentSourceFactory(TestContentSourceName, IContentBrowserSingleton::FContentSourceFactory::CreateLambda( []() -> TSharedRef<IContentSource> { return MakeShared<FTestContentSource>(); }))
```

<a id="sym-236990"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::RegisterTestContentSource::__anoncbc7ec250302

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 98 · function

```
TSharedRef<IContentSource> UE::Editor::ContentBrowser::FTedsContentBrowserModule::RegisterTestContentSource::__anoncbc7ec250302()
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — []
99 Возвращает MakeShared<FTestContentSource>()
```

<a id="sym-236991"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::UnregisterTestContentSource

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 103 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::UnregisterTestContentSource()
```

AST · строки 103–106

```
105 Вызывает IContentBrowserSingleton::Get().UnregisterContentSourceFactory(TestContentSourceName)
```

<a id="sym-236992"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::StartupModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 108 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::StartupModule()
```

Передаёт управление IModuleInterface::StartupModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает IModuleInterface::StartupModule()
```

<a id="sym-236993"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserModule::ShutdownModule

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 113 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserModule::ShutdownModule()
```

Передаёт управление IModuleInterface::ShutdownModule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает IModuleInterface::ShutdownModule()
```

<a id="sym-236994"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RefreshRows

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 118 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::RefreshRows(TArray<TSharedPtr<FAssetViewItem>> * InItemsSource)
```

AST · строки 118–139

```
120 Если (!InItemsSource)
122   Завершает вызов без значения
125 Вызывает RowQueryStack->GetMutableRows().Empty()
126 Вызывает ContentBrowserItemMap.Empty()
128 Перебор — for(TSharedPtr<FAssetViewItem> Item : *InItemsSource)
130   Если (!Item)
132     Переходит к следующей итерации — continue;
135   Вызывает AddRow(Item)
138 Вызывает RowQueryStack->MarkDirty()
```

<a id="sym-236995"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::AddRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 141 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::AddRow(const TSharedPtr<FAssetViewItem> & Item)
```

AST · строки 141–152

```
143 Объявляет — RowHandle RowHandle = GetRowFromAssetViewItem(Item);
145 Если (DataStorage->IsRowAssigned(RowHandle))
147   Вызывает ContentBrowserItemMap.Emplace(RowHandle, Item)
149   Объявляет — FRowHandleArray& Rows = RowQueryStack->GetMutableRows();
150   Вызывает Rows.Add(RowHandle)
```

<a id="sym-236996"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetAssetViewItemFromRow

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 154 · function

```
TSharedPtr<FAssetViewItem> UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetAssetViewItemFromRow(RowHandle Row)
```

AST · строки 154–166

```
157 Если (TWeakPtr<FAssetViewItem>* AssetViewItem = ContentBrowserItemMap.Find(Row))
159   Если (TSharedPtr<FAssetViewItem> AssetViewItemPin = AssetViewItem->Pin())
161     Возвращает AssetViewItemPin
165 Возвращает nullptr
```

<a id="sym-236997"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetRowFromAssetViewItem

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 168 · function

```
DataStorage::RowHandle UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::GetRowFromAssetViewItem(const TSharedPtr<FAssetViewItem> & Item)
```

AST · строки 168–187

```
170 Объявляет — FAssetData ItemAssetData;
171 Объявляет — FName PackagePath;
173 Объявляет — RowHandle RowHandle = InvalidRowHandle;
175 Если (Item->GetItem().Legacy_TryGetAssetData(ItemAssetData))
177   Объявляет — FMapKey Key = FMapKey(ItemAssetData.GetSoftObjectPath());
178   Записывает в RowHandle значение DataStorage->LookupMappedRow(AssetData::MappingDomain, Key)
180 Иначе
180   Если (Item->GetItem().Legacy_TryGetPackagePath(PackagePath))
182     Объявляет — FMapKeyView Key = FMapKeyView(PackagePath);
183     Записывает в RowHandle значение DataStorage->LookupMappedRow(AssetData::MappingDomain, Key)
186 Возвращает RowHandle
```

<a id="sym-236998"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 189 · function

```
void UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView()
```

AST · строки 189–254

```
193 Объявляет — const UScriptStruct* DynamicSkeletalMeshSkeletonColumn = DataStorage->GenerateDynamicColumn(FDynamicColumnDescription { .TemplateType = FItemStringAttributeColumn_Experimental::StaticStruct(), .Identifier = "Skeleton" });
199 Объявляет — const UScriptStruct* DynamicBlueprintColumn = DataStorage->GenerateDynamicColumn(FDynamicColumnDescription { .TemplateType = FItemStringAttributeColumn_Experimental::StaticStruct(), .Identifier = "ParentClass" });
205 Объявляет — const UScriptStruct* DynamicSourceTextureColumn = DataStorage->GenerateDynamicColumn(FDynamicColumnDescription { .TemplateType = FItemStringAttributeColumn_Experimental::StaticStruct(), .Identifier = "SourceTexture" });
211 Объявляет — const UScriptStruct* DynamicPhysicsAssetColumn = DataStorage->GenerateDynamicColumn(FDynamicColumnDescription { .TemplateType = FItemStringAttributeColumn_Experimental::StaticStruct(), .Identifier = "PhysicsAsset" });
217 Объявляет — const UScriptStruct* DynamicShadowPhysicsAssetColumn = DataStorage->GenerateDynamicColumn(FDynamicColumnDescription { .TemplateType = FItemStringAttributeColumn_Experimental::StaticStruct(), .Identifier = "ShadowPhysicsAsset" });
223 Записывает в CustomViewType значение ETableViewMode::List
226 Записывает в TableViewer значение SNew(STedsTableViewer) .ItemHeight_Lambda([this] () { return GetListViewItemHeight(); }) .ItemPadding_Lambda([this] () { return GetListViewItemPadding(); }) .QueryStack(RowQueryStack) .CellWidgetPurpose(IUiProvider::FPurposeInfo("ContentBrowser", "RowLabel", NAME_None).GeneratePurposeID()) .HeaderWidgetPurpose(IUiProvider::FPurposeInfo("General", "Header", NAME_None).GeneratePurposeID()) // Default list of columns to display .Columns({ FAssetNameColumn::StaticStruct(), FTedsAlertColumn::StaticStruct(), FAssetClassColumn::StaticStruct(), FAssetTag::StaticStruct(), FFolderTag::StaticStruct(), FAssetPathColumn_Experimental::StaticStruct(), FDiskSizeColumn::StaticStruct(), FVirtualPathColumn_Experimental::StaticStruct(), DynamicSkeletalMeshSkeletonColumn, DynamicBlueprintColumn, DynamicSourceTextureColumn, DynamicPhysicsAssetColumn, DynamicShadowPhysicsAssetColumn }) .ListSelectionMode(ESelectionMode::Multi) .OnSelectionChanged_Lambda([this](RowHandle Row, ESelectInfo::Type SelectInfo) { UpdateAssetPreviewTargetRow(); if(TSharedPtr<FAssetViewItem> AssetViewItem = GetAssetViewItemFromRow(Row)) { // CB 2.0 TODO: Does the CB use ESelectInfo and we need to propagate it from the table viewer? OnSelectionChangedDelegate.Execute(AssetViewItem, ESelectInfo::Direct); } })
250 Объявляет — const RowHandle TileViewRowHandle = TableViewer->GetWidgetRowHandle();
251 Вызывает DataStorage->AddColumn(TileViewRowHandle, FSizeValueColumn_Experimental{ .SizeValue = GetThumbnailSizeValue() })
253 Вызывает BindViewColumns()
```

<a id="sym-236999"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView::__anoncbc7ec250402

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 227 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView::__anoncbc7ec250402()
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [this]
227 Возвращает GetListViewItemHeight()
```

<a id="sym-237000"></a>

## UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView::__anoncbc7ec250502

Plugins/Experimental/EditorDataStorageFeatures/Source/TedsContentBrowser/Private/TedsContentBrowserModule.cpp, строка 228 · function

```
UE::Editor::ContentBrowser::FTedsContentBrowserViewExtender::CreateListView::__anoncbc7ec250502()
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — [this]
228 Возвращает GetListViewItemPadding()
```

