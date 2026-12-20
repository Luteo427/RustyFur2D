# Записи 234001–235000

[По модулям](README.md) · [Предыдущий том](symbols-0234.md) · [Следующий том](symbols-0236.md)

<a id="sym-234001"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 51 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetBatchRows() const
```

[Разбор связанной реализации](symbols-0234.md#sym-233983)

<a id="sym-234002"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 52 · prototype

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

[Разбор связанной реализации](symbols-0234.md#sym-233984)

<a id="sym-234003"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 53 · prototype

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-0234.md#sym-233985)

<a id="sym-234004"></a>

## UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/DirectContextEnvironment.h, строка 54 · prototype

```
void UE::Editor::DataStorage::Queries::FConstDirectContextEnvironment::SetCurrentRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0234.md#sym-233986)

<a id="sym-234005"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::FProcessorContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 13 · function

```
UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::FProcessorContextEnvironment(FEnvironment & Environment,FMassExecutionContext & MassContext)
```

AST · строки 13–17

```
14 Инициализирует — : Environment(Environment) , MassContext(MassContext)
16 Пустое тело функции.
```

<a id="sym-234006"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 19 · function

```
FEnvironment * UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment()
```

Применяет унарный оператор & к Environment и возвращает результат.

AST · строки 19–22

```
21 Возвращает &Environment
```

<a id="sym-234007"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 24 · function

```
const FEnvironment * UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment() const
```

Применяет унарный оператор & к Environment и возвращает результат.

AST · строки 24–27

```
26 Возвращает &Environment
```

<a id="sym-234008"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 29 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetBatchRows() const
```

AST · строки 29–37

```
31 Объявляет — TConstArrayView<RowHandle> Rows = MassEntitiesToRowsConversion(MassContext.GetEntities());
32 Если (HasSubRange())
34   Записывает в Rows значение Rows.Mid(SubRangeStart, SubRangeLength)
36 Возвращает FRowHandleArrayView(Rows, FRowHandleArrayView::EFlags::IsUnique)
```

<a id="sym-234009"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 39 · function

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

AST · строки 39–53

```
42 Вызывает checkfSlow(ColumnsData.Num() >= ColumnTypes.Num(), TEXT("The list size of requested const column types (%i) doesn't match the " "available space for the results (%i)"), ColumnTypes.Num(), ColumnsData.Num())
45 Объявляет — const void** ColumnsDataIt = ColumnsData.GetData();
46 Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
48   Вызывает checkfSlow(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Unable to retrieve const column data for a column type without data: %s"), *ColumnType->GetFullName())
50   Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(MassContext.GetFragmentView(ColumnType).GetData());
51   Записывает в *ColumnsDataIt++ значение HasSubRange() ? Base + SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-234010"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 55 · function

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 55–69

```
58 Вызывает checkfSlow(ColumnsData.Num() >= ColumnTypes.Num(), TEXT("The list size of requested mutable column types (%i) doesn't match the " "available space for the results (%i)"), ColumnTypes.Num(), ColumnsData.Num())
61 Объявляет — void** ColumnsDataIt = ColumnsData.GetData();
62 Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
64   Вызывает checkfSlow(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Unable to retrieve mutable column data for a column type without data: %s"), *ColumnType->GetFullName())
66   Объявляет — uint8* Base = reinterpret_cast<uint8*>(MassContext.GetMutableFragmentView(ColumnType).GetData());
67   Записывает в *ColumnsDataIt++ значение HasSubRange() ? Base + SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-234011"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 71 · function

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::SetCurrentRow(RowHandle Row)
```

Выполняет присваивание CurrentRow из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в CurrentRow значение Row
```

<a id="sym-234012"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::FConstProcessorContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 81 · function

```
UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::FConstProcessorContextEnvironment(const FEnvironment & Environment,const FMassExecutionContext & MassContext)
```

AST · строки 81–86

```
83 Инициализирует — : Environment(Environment) , MassContext(MassContext)
85 Пустое тело функции.
```

<a id="sym-234013"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 88 · function

```
FEnvironment * UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment()
```

AST · строки 88–92

```
90 Вызывает checkf(false, TEXT("Calling a mutable version of the environment is not supported by a const environment."))
91 Возвращает nullptr
```

<a id="sym-234014"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 94 · function

```
const FEnvironment * UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment() const
```

Применяет унарный оператор & к Environment и возвращает результат.

AST · строки 94–97

```
96 Возвращает &Environment
```

<a id="sym-234015"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 99 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetBatchRows() const
```

AST · строки 99–107

```
101 Объявляет — TConstArrayView<RowHandle> Rows = MassEntitiesToRowsConversion(MassContext.GetEntities());
102 Если (HasSubRange())
104   Записывает в Rows значение Rows.Mid(SubRangeStart, SubRangeLength)
106 Возвращает FRowHandleArrayView(Rows, FRowHandleArrayView::EFlags::IsUnique)
```

<a id="sym-234016"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 109 · function

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

AST · строки 109–123

```
112 Вызывает checkfSlow(ColumnsData.Num() >= ColumnTypes.Num(), TEXT("The list size of requested const column types (%i) doesn't match the " "available space for the results (%i)"), ColumnTypes.Num(), ColumnsData.Num())
115 Объявляет — const void** ColumnsDataIt = ColumnsData.GetData();
116 Перебор — for (const UScriptStruct* ColumnType : ColumnTypes)
118   Вызывает checkfSlow(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Unable to retrieve const column data for a column type without data: %s"), *ColumnType->GetFullName())
120   Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(MassContext.GetFragmentView(ColumnType).GetData());
121   Записывает в *ColumnsDataIt++ значение HasSubRange() ? Base + SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-234017"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 125 · function

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

AST · строки 125–130

```
128 Вызывает checkf(false, TEXT("Retrieving mutable columns is not supported from a const environment."))
129 Вызывает FMemory::Memzero(ColumnsData.GetData(), ColumnsData.NumBytes())
```

<a id="sym-234018"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.cpp, строка 132 · function

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::SetCurrentRow(RowHandle Row)
```

Выполняет присваивание CurrentRow из Row. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в CurrentRow значение Row
```

<a id="sym-234019"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::FProcessorContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 19 · prototype

```
UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::FProcessorContextEnvironment(FEnvironment & Environment,FMassExecutionContext & MassContext)
```

[Разбор связанной реализации](symbols-0235.md#sym-234005)

<a id="sym-234020"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 21 · prototype

```
FEnvironment * UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment()
```

[Разбор связанной реализации](symbols-0235.md#sym-234006)

<a id="sym-234021"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 22 · prototype

```
const FEnvironment * UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetEnvironment() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234007)

<a id="sym-234022"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 24 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetBatchRows() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234008)

<a id="sym-234023"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 25 · prototype

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234009)

<a id="sym-234024"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 26 · prototype

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-0235.md#sym-234010)

<a id="sym-234025"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 27 · prototype

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::SetCurrentRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234011)

<a id="sym-234026"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::SetSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 29 · function

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::SetSubRange(int32 InStart,int32 InLength)
```

AST · строки 29–29

```
29 Записывает в SubRangeStart значение InStart
29 Записывает в SubRangeLength значение InLength
```

<a id="sym-234027"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::ClearSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 30 · function

```
void UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::ClearSubRange()
```

AST · строки 30–30

```
30 Записывает в SubRangeStart значение 0
30 Записывает в SubRangeLength значение -1
```

<a id="sym-234028"></a>

## UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::HasSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 31 · function

```
bool UE::Editor::DataStorage::Queries::FProcessorContextEnvironment::HasSubRange() const
```

Результат определяет оператор >= для левого операнда SubRangeLength и правого операнда 0.

AST · строки 31–31

```
31 Возвращает SubRangeLength >= 0
```

<a id="sym-234029"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::FConstProcessorContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 42 · prototype

```
UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::FConstProcessorContextEnvironment(const FEnvironment & Environment,const FMassExecutionContext & MassContext)
```

[Разбор связанной реализации](symbols-0235.md#sym-234012)

<a id="sym-234030"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 44 · prototype

```
FEnvironment * UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment()
```

[Разбор связанной реализации](symbols-0235.md#sym-234013)

<a id="sym-234031"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 45 · prototype

```
const FEnvironment * UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetEnvironment() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234014)

<a id="sym-234032"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetBatchRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 47 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetBatchRows() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234015)

<a id="sym-234033"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetConstColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 48 · prototype

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234016)

<a id="sym-234034"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetMutableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 49 · prototype

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-0235.md#sym-234017)

<a id="sym-234035"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::SetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 50 · prototype

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::SetCurrentRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234018)

<a id="sym-234036"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::SetSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 52 · function

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::SetSubRange(int32 InStart,int32 InLength)
```

AST · строки 52–52

```
52 Записывает в SubRangeStart значение InStart
52 Записывает в SubRangeLength значение InLength
```

<a id="sym-234037"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::ClearSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 53 · function

```
void UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::ClearSubRange()
```

AST · строки 53–53

```
53 Записывает в SubRangeStart значение 0
53 Записывает в SubRangeLength значение -1
```

<a id="sym-234038"></a>

## UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::HasSubRange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/ProcessorContextEnvironment.h, строка 54 · function

```
bool UE::Editor::DataStorage::Queries::FConstProcessorContextEnvironment::HasSubRange() const
```

Результат определяет оператор >= для левого операнда SubRangeLength и правого операнда 0.

AST · строки 54–54

```
54 Возвращает SubRangeLength >= 0
```

<a id="sym-234039"></a>

## UE::Editor::DataStorage::Queries::IContextEnvironment::~IContextEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/ContextEnvironment.h, строка 17 · prototype

```
UE::Editor::DataStorage::Queries::IContextEnvironment::~IContextEnvironment()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234040"></a>

## UE::Editor::DataStorage::Queries::IContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/ContextEnvironment.h, строка 19 · prototype

```
FEnvironment * UE::Editor::DataStorage::Queries::IContextEnvironment::GetEnvironment()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-234041"></a>

## UE::Editor::DataStorage::Queries::IContextEnvironment::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/ContextEnvironment.h, строка 20 · prototype

```
const FEnvironment * UE::Editor::DataStorage::Queries::IContextEnvironment::GetEnvironment() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-234042"></a>

## UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::FindDynamicColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/EditorDataStorageDynamicColumnInfo.cpp, строка 9 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::FindDynamicColumnType(const IContextEnvironment & Environment,const UScriptStruct & TemplateType,const FName & Identifier)
```

AST · строки 9–13

```
12 Возвращает Environment.GetEnvironment()->FindDynamicColumn(TemplateType, Identifier)
```

<a id="sym-234043"></a>

## UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::ForEachDynamicColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/EditorDataStorageDynamicColumnInfo.cpp, строка 15 · function

```
void UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::ForEachDynamicColumnType(const IContextEnvironment & Environment,const UScriptStruct & TemplateType,TFunctionRef<void (const UScriptStruct & Type)> Callback)
```

AST · строки 15–19

```
18 Вызывает Environment.GetEnvironment()->ForEachDynamicColumn(TemplateType, Callback)
```

<a id="sym-234044"></a>

## UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::FindDynamicColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/EditorDataStorageDynamicColumnInfo.h, строка 25 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::FindDynamicColumnType(const IContextEnvironment & Environment,const UScriptStruct & TemplateType,const FName & Identifier)
```

[Разбор связанной реализации](symbols-0235.md#sym-234042)

<a id="sym-234045"></a>

## UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::ForEachDynamicColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/EditorDataStorageDynamicColumnInfo.h, строка 27 · prototype

```
void UE::Editor::DataStorage::Queries::FDynamicColumnInfoContextCapability::ForEachDynamicColumnType(const IContextEnvironment & Environment,const UScriptStruct & TemplateType,TFunctionRef<void (const UScriptStruct & Type)> Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234043)

<a id="sym-234046"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 18 · function

```
uint32 UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowCount(const IContextEnvironment & Environment)
```

AST · строки 18–21

```
20 Возвращает Environment.GetBatchRows().Num()
```

<a id="sym-234047"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowHandles

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 23 · function

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowHandles(const IContextEnvironment & Environment)
```

Возвращает результат Environment.GetBatchRows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Environment.GetBatchRows()
```

<a id="sym-234048"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 28 · function

```
bool UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns(const IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

Возвращает результат FCurrentTableInfoContextCapability::CurrentTableHasColumns с аргументами Environment, Columns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–32

```
31 Возвращает FCurrentTableInfoContextCapability::CurrentTableHasColumns(Environment, Columns)
```

<a id="sym-234049"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 41 · function

```
bool UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns(const FProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

Возвращает результат FCurrentTableInfoContextCapability::CurrentTableHasColumns с аргументами Environment, Columns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–45

```
44 Возвращает FCurrentTableInfoContextCapability::CurrentTableHasColumns(Environment, Columns)
```

<a id="sym-234050"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 47 · function

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FProcessorContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

AST · строки 47–54

```
50 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to retrieve a data pointer for column '%s' which doesn't have data."), ColumnType ? *ColumnType->GetName() : TEXT("<null>"))
52 Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(Environment.MassContext.GetFragmentView(ColumnType).GetData());
53 Возвращает Environment.HasSubRange() ? Base + Environment.SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-234051"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 56 · function

```
void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress(FProcessorContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

AST · строки 56–63

```
59 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to retrieve a data pointer for column '%s' which doesn't have data."), ColumnType ? *ColumnType->GetName() : TEXT("<null>"))
61 Объявляет — uint8* Base = reinterpret_cast<uint8*>(Environment.MassContext.GetMutableFragmentView(ColumnType).GetData());
62 Возвращает Environment.HasSubRange() ? Base + Environment.SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-234052"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 71 · function

```
bool UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns(const FConstProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

Возвращает результат FCurrentTableInfoContextCapability::CurrentTableHasColumns с аргументами Environment, Columns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–75

```
74 Возвращает FCurrentTableInfoContextCapability::CurrentTableHasColumns(Environment, Columns)
```

<a id="sym-234053"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 77 · function

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FConstProcessorContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

AST · строки 77–84

```
80 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to retrieve a data pointer for column '%s' which doesn't have data."), ColumnType ? *ColumnType->GetName() : TEXT("<null>"))
82 Объявляет — const uint8* Base = reinterpret_cast<const uint8*>(Environment.MassContext.GetFragmentView(ColumnType).GetData());
83 Возвращает Environment.HasSubRange() ? Base + Environment.SubRangeStart * ColumnType->GetStructureSize() : Base
```

<a id="sym-234054"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 92 · function

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FDirectContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

AST · строки 92–100

```
94 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to retrieve a data pointer for column '%s' which doesn't have data."), ColumnType ? *ColumnType->GetName() : TEXT("<null>"))
97 Возвращает !Environment.Rows.IsEmpty() ? Environment.DirectContext->GetColumnData(*Environment.Rows.GetData(), ColumnType) : nullptr
```

<a id="sym-234055"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 102 · function

```
void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress(FDirectContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

AST · строки 102–109

```
104 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to retrieve a data pointer for column '%s' which doesn't have data."), ColumnType ? *ColumnType->GetName() : TEXT("<null>"))
106 Возвращает !Environment.Rows.IsEmpty() ? Environment.DirectContext->GetColumnData(*Environment.Rows.GetData(), ColumnType) : nullptr
```

<a id="sym-234056"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.cpp, строка 116 · function

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FConstDirectContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

AST · строки 116–123

```
118 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to retrieve a data pointer for column '%s' which doesn't have data."), ColumnType ? *ColumnType->GetName() : TEXT("<null>"))
120 Возвращает !Environment.Rows.IsEmpty() ? Environment.DirectContext->GetColumnData(*Environment.Rows.GetData(), ColumnType) : nullptr
```

<a id="sym-234057"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 20 · prototype

```
uint32 UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowCount(const IContextEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234046)

<a id="sym-234058"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowHandles

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 21 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetBatchRowHandles(const IContextEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234047)

<a id="sym-234059"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 22 · prototype

```
bool UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns(const IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234048)

<a id="sym-234060"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 24 · prototype

```
bool UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns(const FProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234049)

<a id="sym-234061"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 25 · prototype

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FProcessorContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234050)

<a id="sym-234062"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 26 · prototype

```
void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress(FProcessorContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234051)

<a id="sym-234063"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 28 · prototype

```
bool UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::CurrentBatchTableHasColumns(const FConstProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234052)

<a id="sym-234064"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 29 · prototype

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FConstProcessorContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234053)

<a id="sym-234065"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 31 · prototype

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FDirectContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234054)

<a id="sym-234066"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 32 · prototype

```
void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetMutableColumnBatchAddress(FDirectContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234055)

<a id="sym-234067"></a>

## UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/RowBatch.h, строка 34 · prototype

```
const void * UE::Editor::DataStorage::Queries::FRowBatchInfoContextCapability::GetColumnBatchAddress(const FConstDirectContextEnvironment & Environment,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234056)

<a id="sym-234068"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.cpp, строка 11 · function

```
bool UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns(const IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

Возвращает результат FCurrentTableInfoContextCapability::CurrentTableHasColumns с аргументами Environment, Columns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–15

```
14 Возвращает FCurrentTableInfoContextCapability::CurrentTableHasColumns(Environment, Columns)
```

<a id="sym-234069"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.cpp, строка 17 · function

```
bool UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns(const FProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

Возвращает результат FCurrentTableInfoContextCapability::CurrentTableHasColumns с аргументами Environment, Columns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
20 Возвращает FCurrentTableInfoContextCapability::CurrentTableHasColumns(Environment, Columns)
```

<a id="sym-234070"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.cpp, строка 23 · function

```
bool UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns(const FConstProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

Возвращает результат FCurrentTableInfoContextCapability::CurrentTableHasColumns с аргументами Environment, Columns. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–27

```
26 Возвращает FCurrentTableInfoContextCapability::CurrentTableHasColumns(Environment, Columns)
```

<a id="sym-234071"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.h, строка 25 · prototype

```
bool UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns(const IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234068)

<a id="sym-234072"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.h, строка 26 · prototype

```
bool UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns(const FProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234069)

<a id="sym-234073"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.h, строка 27 · prototype

```
bool UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::CurrentRowHasColumns(const FConstProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234070)

<a id="sym-234074"></a>

## UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::GetCurrentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/SingleRow.h, строка 30 · function

```
RowHandle UE::Editor::DataStorage::Queries::FSingleRowInfoContextCapability::GetCurrentRow(const EnvironmentType & Environment)
```

AST · строки 30–33

```
32 Возвращает Environment.CurrentRow
```

<a id="sym-234075"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::IsTableValid

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 17 · function

```
bool UE::Editor::DataStorage::Queries::FTableInfoContextCapability::IsTableValid(const IContextEnvironment & Environment,TableHandle Table)
```

AST · строки 17–20

```
19 Возвращает Environment.GetEnvironment()->GetTableManager().IsTableValid(Table)
```

<a id="sym-234076"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 22 · function

```
TableHandle UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable(const IContextEnvironment & Environment,const FName & TableName)
```

AST · строки 22–25

```
24 Возвращает Environment.GetEnvironment()->GetTableManager().Find(TableName)
```

<a id="sym-234077"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 27 · function

```
TableHandle UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable(const IContextEnvironment & Environment,RowHandle Row)
```

AST · строки 27–30

```
29 Возвращает Environment.GetEnvironment()->GetTableManager().Find(Row)
```

<a id="sym-234078"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 32 · function

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables(const IContextEnvironment & Environment,TFunctionRef<void (TableHandle)> Callback)
```

AST · строки 32–36

```
35 Возвращает Environment.GetEnvironment()->GetTableManager().List(Callback)
```

<a id="sym-234079"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 38 · function

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables(const IContextEnvironment & Environment,ETableType TableType,TFunctionRef<void (TableHandle)> Callback)
```

AST · строки 38–42

```
41 Возвращает Environment.GetEnvironment()->GetTableManager().List(TableType, Callback)
```

<a id="sym-234080"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 44 · function

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableColumns(const IContextEnvironment & Environment,TableHandle Table,TFunctionRef<bool (const UScriptStruct *)> Callback)
```

AST · строки 44–48

```
47 Возвращает Environment.GetEnvironment()->GetTableManager().ListColumns(Table, Callback)
```

<a id="sym-234081"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::TableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 50 · function

```
bool UE::Editor::DataStorage::Queries::FTableInfoContextCapability::TableHasColumns(const IContextEnvironment & Environment,TableHandle Table,TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 50–54

```
53 Возвращает Environment.GetEnvironment()->GetTableManager().HasColumns(Table, Columns)
```

<a id="sym-234082"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTableInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 56 · function

```
FTableInfoView UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTableInfo(const IContextEnvironment & Environment,TableHandle Table)
```

AST · строки 56–59

```
58 Возвращает Environment.GetEnvironment()->GetTableManager().GetInfo(Table)
```

<a id="sym-234083"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 61 · function

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableRows(const IContextEnvironment & Environment,TableHandle Table,TFunctionRef<void (FRowHandleArrayView)> Callback)
```

AST · строки 61–65

```
64 Возвращает Environment.GetEnvironment()->GetTableManager().ListRows(Table, Callback)
```

<a id="sym-234084"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableForeignKeyDomains

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 67 · function

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableForeignKeyDomains(const IContextEnvironment & Environment,TableHandle Table,bool bIncludeParents,TFunctionRef<void (const FName &)> Callback)
```

AST · строки 67–71

```
70 Возвращает Environment.GetEnvironment()->GetTableManager().ListForeignKeyDomains(Table, bIncludeParents, Callback)
```

<a id="sym-234085"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTagForTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 73 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTagForTable(const IContextEnvironment & Environment,TableHandle Table)
```

AST · строки 73–76

```
75 Возвращает Environment.GetEnvironment()->GetTableManager().GetTagForTable(Table)
```

<a id="sym-234086"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 84 · function

```
TableHandle UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable(const IContextEnvironment & Environment)
```

AST · строки 84–90

```
86 Объявляет — FRowHandleArrayView Rows = Environment.GetBatchRows();
87 Возвращает !Rows.IsEmpty() ? FTableInfoContextCapability::FindTable(Environment, Rows.First()) : InvalidTableHandle
```

<a id="sym-234087"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 92 · function

```
TableHandle UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable(const FProcessorContextEnvironment & Environment)
```

AST · строки 92–95

```
94 Возвращает Environment.GetEnvironment()->GetTableManager().Find(Environment.MassContext.GetEntityCollection().GetArchetype())
```

<a id="sym-234088"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 97 · function

```
TableHandle UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable(const FConstProcessorContextEnvironment & Environment)
```

AST · строки 97–100

```
99 Возвращает Environment.GetEnvironment()->GetTableManager().Find(Environment.MassContext.GetEntityCollection().GetArchetype())
```

<a id="sym-234089"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 102 · function

```
bool UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns(const IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 102–107

```
105 Объявляет — TableHandle Table = GetCurrentTable(Environment);
106 Возвращает Table != InvalidTableHandle ? FTableInfoContextCapability::TableHasColumns(Environment, Table, Columns) : false
```

<a id="sym-234090"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 109 · function

```
bool UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns(const FProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 109–121

```
112 Объявляет — const FMassExecutionContext& Context = Environment.MassContext;
113 Перебор — for (const UScriptStruct* Column : Columns)
115   Если (!Context.DoesArchetypeHaveElement(Column))
117     Возвращает false
120 Возвращает true
```

<a id="sym-234091"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 123 · function

```
bool UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns(const FConstProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 123–135

```
126 Объявляет — const FMassExecutionContext& Context = Environment.MassContext;
127 Перебор — for (const UScriptStruct* Column : Columns)
129   Если (!Context.DoesArchetypeHaveElement(Column))
131     Возвращает false
134 Возвращает true
```

<a id="sym-234092"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 143 · function

```
TableHandle UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable(IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns,const FName & TableName)
```

AST · строки 143–147

```
146 Возвращает Environment.GetEnvironment()->GetTableManager().Register(Columns, TableName)
```

<a id="sym-234093"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 149 · function

```
TableHandle UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable(IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns,const FName & TableName,FTableRegistrationOptions Options)
```

AST · строки 149–153

```
152 Возвращает Environment.GetEnvironment()->GetTableManager().Register(Columns, TableName, Options)
```

<a id="sym-234094"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 155 · function

```
void UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey(IContextEnvironment & Environment,TableHandle Table,const FName & Domain,const Queries::TConstQueryFunction<FForeignKey> & KeyConstructor)
```

AST · строки 155–159

```
158 Возвращает Environment.GetEnvironment()->GetTableManager().RegisterForeignKey(Table, Domain, KeyConstructor)
```

<a id="sym-234095"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 161 · function

```
void UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey(IContextEnvironment & Environment,TableHandle Table,const FName & Domain,Queries::TConstQueryFunction<FForeignKey> && KeyConstructor)
```

AST · строки 161–165

```
164 Возвращает Environment.GetEnvironment()->GetTableManager().RegisterForeignKey(Table, Domain, MoveTemp(KeyConstructor))
```

<a id="sym-234096"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 167 · function

```
FForeignKey UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey(const FConstDirectContextEnvironment & Environment,const FName & Domain,RowHandle Row)
```

AST · строки 167–171

```
170 Возвращает BuildForeignKey(Environment.GetEnvironment(), Environment.DirectContext, Domain, Row)
```

<a id="sym-234097"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 173 · function

```
FForeignKey UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey(const FDirectContextEnvironment & Environment,const FName & Domain,RowHandle Row)
```

AST · строки 173–177

```
176 Возвращает BuildForeignKey(Environment.GetEnvironment(), Environment.DirectContext, Domain, Row)
```

<a id="sym-234098"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.cpp, строка 179 · function

```
FForeignKey UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey(const FEnvironment * Environment,const UEditorDataStorage * DirectContext,const FName & Domain,RowHandle Row)
```

AST · строки 179–192

```
182 Вызывает checkf(Environment, TEXT("Unable to build foreign key because the TEDS environment doesn't exist."))
183 Вызывает checkf(DirectContext, TEXT("Unable to build foreign key because TEDS Core hasn't been instantiated."))
185 Объявляет — FConstDirectContextEnvironment LocalContextEnvironment(*Environment, *DirectContext);
186 Объявляет — QueryContext_ConstDirectApi Context(LocalContextEnvironment);
187 Вызывает LocalContextEnvironment.SetBatch(FRowHandleArrayView(&Row, 1, FRowHandleArrayView::EFlags::IsSorted | FRowHandleArrayView::EFlags::IsUnique))
189 Объявляет — FForeignKey Result;
190 Вызывает Environment->GetTableManager().BuildForeignKeys(TArrayView<FForeignKey>(&Result, 1), Domain, Context, LocalContextEnvironment)
191 Возвращает Result
```

<a id="sym-234099"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::IsTableValid

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 26 · prototype

```
bool UE::Editor::DataStorage::Queries::FTableInfoContextCapability::IsTableValid(const IContextEnvironment & Environment,TableHandle Table)
```

[Разбор связанной реализации](symbols-0235.md#sym-234075)

<a id="sym-234100"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 27 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable(const IContextEnvironment & Environment,const FName & TableName)
```

[Разбор связанной реализации](symbols-0235.md#sym-234076)

<a id="sym-234101"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 28 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FTableInfoContextCapability::FindTable(const IContextEnvironment & Environment,RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234077)

<a id="sym-234102"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 29 · prototype

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables(const IContextEnvironment & Environment,TFunctionRef<void (TableHandle)> Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234078)

<a id="sym-234103"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 30 · prototype

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTables(const IContextEnvironment & Environment,ETableType TableType,TFunctionRef<void (TableHandle)> Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234079)

<a id="sym-234104"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 31 · prototype

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableColumns(const IContextEnvironment & Environment,TableHandle Table,TFunctionRef<bool (const UScriptStruct *)> Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234080)

<a id="sym-234105"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::TableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 34 · prototype

```
bool UE::Editor::DataStorage::Queries::FTableInfoContextCapability::TableHasColumns(const IContextEnvironment & Environment,TableHandle Table,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234081)

<a id="sym-234106"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTableInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 36 · prototype

```
FTableInfoView UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTableInfo(const IContextEnvironment & Environment,TableHandle Table)
```

[Разбор связанной реализации](symbols-0235.md#sym-234082)

<a id="sym-234107"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 37 · prototype

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableRows(const IContextEnvironment & Environment,TableHandle Table,TFunctionRef<void (FRowHandleArrayView)> Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234083)

<a id="sym-234108"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableForeignKeyDomains

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 40 · prototype

```
void UE::Editor::DataStorage::Queries::FTableInfoContextCapability::ListTableForeignKeyDomains(const IContextEnvironment & Environment,TableHandle Table,bool bIncludeParents,TFunctionRef<void (const FName &)> Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234084)

<a id="sym-234109"></a>

## UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTagForTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 43 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::FTableInfoContextCapability::GetTagForTable(const IContextEnvironment & Environment,TableHandle Table)
```

[Разбор связанной реализации](symbols-0235.md#sym-234085)

<a id="sym-234110"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 49 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable(const IContextEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234086)

<a id="sym-234111"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 50 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable(const FProcessorContextEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234087)

<a id="sym-234112"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 51 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetCurrentTable(const FConstProcessorContextEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234088)

<a id="sym-234113"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 53 · prototype

```
bool UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns(const IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234089)

<a id="sym-234114"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 55 · prototype

```
bool UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns(const FProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234090)

<a id="sym-234115"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 57 · prototype

```
bool UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::CurrentTableHasColumns(const FConstProcessorContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234091)

<a id="sym-234116"></a>

## UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetTagForCurrentTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 61 · function

```
requires (TIsDerivedFrom<EnvironmentContextType,IContextEnvironment>::Value)const UScriptStruct * UE::Editor::DataStorage::Queries::FCurrentTableInfoContextCapability::GetTagForCurrentTable(const EnvironmentContextType & Environment)
```

AST · строки 61–68

```
63 Объявляет — TableHandle CurrentTable = GetCurrentTable(Environment);
64 Вызывает checkf(CurrentTable != InvalidTableHandle, TEXT("If this function is reachable there should be a valid table."))
65 Объявляет — const UScriptStruct* Tag = FTableInfoContextCapability::GetTagForTable(Environment, CurrentTable);
66 Вызывает checkf(Tag, TEXT("The current table doesn't have a tag associated with it."))
67 Возвращает Tag
```

<a id="sym-234117"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 74 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable(IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns,const FName & TableName)
```

[Разбор связанной реализации](symbols-0235.md#sym-234092)

<a id="sym-234118"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 76 · prototype

```
TableHandle UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTable(IContextEnvironment & Environment,TConstArrayView<const UScriptStruct * > Columns,const FName & TableName,FTableRegistrationOptions Options)
```

[Разбор связанной реализации](symbols-0235.md#sym-234093)

<a id="sym-234119"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 78 · prototype

```
void UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey(IContextEnvironment & Environment,TableHandle Table,const FName & Domain,const Queries::TConstQueryFunction<FForeignKey> & KeyConstructor)
```

[Разбор связанной реализации](symbols-0235.md#sym-234094)

<a id="sym-234120"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 80 · prototype

```
void UE::Editor::DataStorage::Queries::FTableManagementContextCapability::RegisterTableForeignKey(IContextEnvironment & Environment,TableHandle Table,const FName & Domain,Queries::TConstQueryFunction<FForeignKey> && KeyConstructor)
```

[Разбор связанной реализации](symbols-0235.md#sym-234095)

<a id="sym-234121"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 82 · prototype

```
FForeignKey UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey(const FDirectContextEnvironment & Environment,const FName & Domain,RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234097)

<a id="sym-234122"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 83 · prototype

```
FForeignKey UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey(const FConstDirectContextEnvironment & Environment,const FName & Domain,RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234096)

<a id="sym-234123"></a>

## UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/QueryContextCapabilities/TableCapabilities.h, строка 86 · prototype

```
FForeignKey UE::Editor::DataStorage::Queries::FTableManagementContextCapability::BuildForeignKey(const FEnvironment * Environment,const UEditorDataStorage * DirectContext,const FName & Domain,RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234098)

<a id="sym-234124"></a>

## UTedsVisibilityFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TedsVisibilityQueries.cpp, строка 8 · function

```
void UTedsVisibilityFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 8–24

```
10 Объявляет — using namespace UE::Editor::DataStorage::Queries;
12 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove 'visibility change' tag"), FProcessor(EQueryTickPhase::FrameEnd, DataStorage.GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal)), [](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns<FVisibilityChangedTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount())); } ) .Where() .All<FVisibilityChangedTag>() .Compile())
```

<a id="sym-234125"></a>

## UTedsVisibilityFactory::RegisterQueries::__anona85b3b5e0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TedsVisibilityQueries.cpp, строка 17 · function

```
UTedsVisibilityFactory::RegisterQueries::__anona85b3b5e0102(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — []
18 Вызывает Context.RemoveColumns<FVisibilityChangedTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()))
```

<a id="sym-234126"></a>

## UTedsVisibilityFactory::~UTedsVisibilityFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TedsVisibilityQueries.h, строка 19 · prototype

```
UTedsVisibilityFactory::~UTedsVisibilityFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234127"></a>

## UTedsVisibilityFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TedsVisibilityQueries.h, строка 21 · prototype

```
void UTedsVisibilityFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0235.md#sym-234124)

<a id="sym-234128"></a>

## UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::FEnvironmentQueryConditionCompileContext

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 27 · function

```
UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::FEnvironmentQueryConditionCompileContext(FEnvironment & InEnvironment)
```

AST · строки 27–29

```
28 Инициализирует — : Environment(InEnvironment)
29 Пустое тело функции.
```

<a id="sym-234129"></a>

## UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::FEnvironmentQueryConditionCompileContext

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 30 · prototype

```
UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::FEnvironmentQueryConditionCompileContext(const FEnvironmentQueryConditionCompileContext &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-234130"></a>

## UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::FEnvironmentQueryConditionCompileContext

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 31 · prototype

```
UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::FEnvironmentQueryConditionCompileContext(FEnvironmentQueryConditionCompileContext &&)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-234131"></a>

## UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::operator =

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 32 · prototype

```
FEnvironmentQueryConditionCompileContext & UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::operator =(const FEnvironmentQueryConditionCompileContext &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-234132"></a>

## UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::operator =

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 33 · prototype

```
FEnvironmentQueryConditionCompileContext & UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::operator =(FEnvironmentQueryConditionCompileContext &&)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-234133"></a>

## UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::GenerateDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 35 · function

```
const UScriptStruct * UE::Editor::DataStorage::FEnvironmentQueryConditionCompileContext::GenerateDynamicColumn(const FDynamicColumnDescription & Description) const
```

Возвращает результат Environment.GenerateDynamicColumn с аргументами *Description.TemplateType, Description.Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает Environment.GenerateDynamicColumn(*Description.TemplateType, Description.Identifier)
```

<a id="sym-234134"></a>

## UE::Editor::DataStorage::FTedsQueryArchetypeMatchOverride::Match

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 45 · prototype

```
bool UE::Editor::DataStorage::FTedsQueryArchetypeMatchOverride::Match(const FMassArchetypeCompositionDescriptor & CompositionDescriptor) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234136)

<a id="sym-234135"></a>

## UE::Editor::DataStorage::PrintQueryCompositionToLog

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 51 · function

```
void FORCENOINLINE UE::Editor::DataStorage::PrintQueryCompositionToLog(const FMassArchetypeCompositionDescriptor & CompositionDescriptor)
```

AST · строки 51–87

```
53 Объявляет — TStringBuilder<512> StringBuilder;
54 Вызывает StringBuilder.Append( TEXT("Composition Descriptor:\nColumns: {"))
56 Объявляет — int32 FragmentsProcessed = 0;
57 Объявляет — const FMassFragmentBitSet FragmentBitSet = CompositionDescriptor.Get<FMassFragmentBitSet>();
58 Объявляет — const int32 FragmentCount = FragmentBitSet.CountStoredTypes();
59 Цикл — for(auto IndexIterator = FragmentBitSet.GetIndexIterator(); IndexIterator; ++IndexIterator)
61   Вызывает StringBuilder.Append(FragmentBitSet.GetTypeAtIndex(*IndexIterator)->GetName())
62   Если (FragmentsProcessed != FragmentCount - 1)
64     Вызывает StringBuilder.Append(TEXT(", "))
66   Операция — ++FragmentsProcessed
68 Вызывает StringBuilder.Append(TEXT("}\n"))
71 Объявляет — int32 TagsProcessed = 0;
72 Объявляет — const FMassTagBitSet TagBitSet = CompositionDescriptor.Get<FMassTagBitSet>();
73 Объявляет — const int32 TagsCount = TagBitSet.CountStoredTypes();
74 Вызывает StringBuilder.Append(TEXT("Tags: {"))
75 Цикл — for(auto IndexIterator = TagBitSet.GetIndexIterator(); IndexIterator; ++IndexIterator)
77   Вызывает StringBuilder.Append(TagBitSet.GetTypeAtIndex(*IndexIterator)->GetName())
78   Если (TagsProcessed != TagsCount - 1)
80     Вызывает StringBuilder.Append(TEXT(", "))
82   Операция — ++TagsProcessed
84 Вызывает StringBuilder.Append(TEXT("}"))
86 Вызывает UE_LOGF(LogEditorDataStorage, Error, "%ls", StringBuilder.ToString())
```

<a id="sym-234136"></a>

## UE::Editor::DataStorage::FTedsQueryArchetypeMatchOverride::Match

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 89 · function

```
bool UE::Editor::DataStorage::FTedsQueryArchetypeMatchOverride::Match(const FMassArchetypeCompositionDescriptor & CompositionDescriptor) const
```

AST · строки 89–143

```
91 Объявляет — FExtendedQuery* Query = Environment.GetQueryStore().Get(QueryHandle);
92 Если (UNLIKELY(!ensureAlwaysMsgf(Query != nullptr, TEXT("Invalid query discovered in Match function"))))
94   Вызывает PrintQueryCompositionToLog(CompositionDescriptor)
96   Возвращает false
98 Если (Query->Description.Conditions)
100   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>, TInlineAllocator<64>> ColumnTypes;
101   Объявляет — FMassFragmentBitSet FragmentBitSet = CompositionDescriptor.Get<FMassFragmentBitSet>();
102   Объявляет — auto FragmentIterator = FragmentBitSet.GetIndexIterator(true);
103   Цикл с условием — while (FragmentIterator)
105     Объявляет — const UScriptStruct* FragmentStruct = FragmentBitSet.GetTypeAtIndex(*FragmentIterator);
106     Вызывает ColumnTypes.Add(FragmentStruct)
107     Операция — ++FragmentIterator
111   Цикл — for (int32 Index = 0, SelectionTypesCount = Query->Description.SelectionTypes.Num(); Index < SelectionTypesCount; ++Index)
113     Если (Query->Description.SelectionAccessTypes[Index] != EQueryAccessType::OptionalReadOnly)
115       Если (!ColumnTypes.Contains(Query->Description.SelectionTypes[Index]))
118         Возвращает false
124   Объявляет — const FMassTagBitSet TagBitSet = CompositionDescriptor.Get<FMassTagBitSet>();
125   Объявляет — auto TagIterator = TagBitSet.GetIndexIterator(true);
126   Цикл с условием — while (TagIterator)
128     Объявляет — const UScriptStruct* TagStruct = TagBitSet.GetTypeAtIndex(*TagIterator);
129     Вызывает ColumnTypes.Add(TagStruct)
130     Операция — ++TagIterator
133   Объявляет — constexpr bool bAvailableColumnsAreSorted = false;
134   Объявляет — const bool bMatchesQueryConditions = Query->Description.Conditions->Verify(MakeArrayView(ColumnTypes.GetData(), ColumnTypes.Num()), bAvailableColumnsAreSorted);
136   Возвращает bMatchesQueryConditions
138 Иначе
140   Возвращает Query->GetQuery()->DoesArchetypeMatchRequirements(CompositionDescriptor)
```

<a id="sym-234137"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::FExtendedQueryStore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 145 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::FExtendedQueryStore(FDynamicColumnGenerator & InDynamicColumnGenerator)
```

AST · строки 145–148

```
146 Инициализирует — : DynamicColumnGenerator(&InDynamicColumnGenerator)
147 Пустое тело функции.
```

<a id="sym-234138"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 150 · function

```
FExtendedQueryStore::Handle UE::Editor::DataStorage::FExtendedQueryStore::RegisterQuery(FQueryDescription Query,FEnvironment & Environment,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

AST · строки 150–192

```
156 Объявляет — FExtendedQueryStore::Handle Result = Queries.Emplace();
157 Объявляет — FExtendedQuery& StoredQuery = GetMutableChecked(Result);
158 Записывает в StoredQuery.Description значение MoveTemp(Query)
160 Объявляет — FMassEntityQuery& NativeQuery = SetupNativeQuery(StoredQuery.Description, StoredQuery, Environment);
162 Объявляет — bool bContinueSetup = SetupDynamicColumns(StoredQuery.Description, Environment);
163 Записывает в bContinueSetup значение bContinueSetup && SetupHierarchyDependencies(StoredQuery.Description, Environment)
164 Записывает в bContinueSetup значение bContinueSetup && SetupSelectedColumns(StoredQuery.Description, NativeQuery)
165 Записывает в bContinueSetup значение bContinueSetup && SetupChunkFilters(Result, StoredQuery.Description, Environment, NativeQuery)
166 Записывает в bContinueSetup значение bContinueSetup && SetupConditions(StoredQuery.Description, Environment, NativeQuery)
167 Записывает в bContinueSetup значение bContinueSetup && SetupDependencies(StoredQuery.Description, NativeQuery)
168 Записывает в bContinueSetup значение bContinueSetup && SetupTickGroupDefaults(StoredQuery.Description)
169 Записывает в bContinueSetup значение bContinueSetup && SetupProcessors(Result, StoredQuery, Environment, EntityManager, PhaseManager)
170 Записывает в bContinueSetup значение bContinueSetup && SetupActivatable(Result, StoredQuery)
172 Если (!bContinueSetup)
175   Вызывает Queries.Remove(Result)
177 Иначе
179   Если (Private::bUseTedsMatchFunction)
181     Объявляет — const FTedsQueryArchetypeMatchOverride Context { .QueryHandle = Result, .Environment = Environment };
187     Вызывает NativeQuery.SetArchetypeMatchOverride(Context)
191 Возвращает Result
```

<a id="sym-234139"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 194 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQuery(Handle Query,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

AST · строки 194–201

```
196 Если (FExtendedQuery* QueryData = Get(Query))
198   Вызывает UnregisterQueryData(Query, *QueryData, EntityManager, PhaseManager)
199   Вызывает Queries.Remove(Query)
```

<a id="sym-234140"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Clear

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 203 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::Clear(FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

AST · строки 203–216

```
205 Вызывает TickGroupDescriptions.Empty()
207 Вызывает Queries.ListAliveEntries([this, &EntityManager, &PhaseManager](Handle Query, FExtendedQuery& QueryData) { if (QueryData.Processor && QueryData.Processor->IsA<UTypedElementQueryObserverCallbackAdapterProcessorBase>()) { // Observers can't be unregistered at this point, so skip these for now. return; } UnregisterQueryData(Query, QueryData, EntityManager, PhaseManager); })
```

<a id="sym-234141"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Clear::__anon02155c6c0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 208 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::Clear::__anon02155c6c0102(Handle Query, FExtendedQuery& QueryData)
```

Лямбда AST · строки 208–215

```
207 Захват лямбды — [this, &EntityManager, &PhaseManager]
209 Если (QueryData.Processor && QueryData.Processor->IsA<UTypedElementQueryObserverCallbackAdapterProcessorBase>())
212   Завершает вызов без значения
214 Вызывает UnregisterQueryData(Query, QueryData, EntityManager, PhaseManager)
```

<a id="sym-234142"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 218 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::RegisterTickGroup(FName GroupName,EQueryTickPhase Phase,FName BeforeGroup,FName AfterGroup,EExecutionMode ExecutionMode)
```

AST · строки 218–234

```
221 Объявляет — FTickGroupDescription& Group = TickGroupDescriptions.FindOrAdd({ GroupName, Phase });
223 Если (!BeforeGroup.IsNone() && Group.BeforeGroups.Find(BeforeGroup) == INDEX_NONE)
225   Вызывает Group.BeforeGroups.Add(BeforeGroup)
228 Если (!AfterGroup.IsNone() && Group.AfterGroups.Find(AfterGroup) == INDEX_NONE)
230   Вызывает Group.AfterGroups.Add(AfterGroup)
233 Записывает в Group.ExecutionMode значение ExecutionMode
```

<a id="sym-234143"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 236 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterTickGroup(FName GroupName,EQueryTickPhase Phase)
```

Передаёт управление TickGroupDescriptions.Remove с аргументами { GroupName, Phase }. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает TickGroupDescriptions.Remove({ GroupName, Phase })
```

<a id="sym-234144"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 241 · function

```
FExtendedQuery * UE::Editor::DataStorage::FExtendedQueryStore::Get(Handle Entry)
```

AST · строки 241–244

```
243 Возвращает IsAlive(Entry) ? &Queries.Get(Entry) : nullptr
```

<a id="sym-234145"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetMutable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 246 · function

```
FExtendedQuery * UE::Editor::DataStorage::FExtendedQueryStore::GetMutable(Handle Entry)
```

AST · строки 246–249

```
248 Возвращает IsAlive(Entry) ? &Queries.GetMutable(Entry) : nullptr
```

<a id="sym-234146"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 251 · function

```
const FExtendedQuery * UE::Editor::DataStorage::FExtendedQueryStore::Get(Handle Entry) const
```

AST · строки 251–254

```
253 Возвращает IsAlive(Entry) ? &Queries.Get(Entry) : nullptr
```

<a id="sym-234147"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetChecked

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 256 · function

```
FExtendedQuery & UE::Editor::DataStorage::FExtendedQueryStore::GetChecked(Handle Entry)
```

Возвращает результат Queries.Get с аргументами Entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–259

```
258 Возвращает Queries.Get(Entry)
```

<a id="sym-234148"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetMutableChecked

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 261 · function

```
FExtendedQuery & UE::Editor::DataStorage::FExtendedQueryStore::GetMutableChecked(Handle Entry)
```

Возвращает результат Queries.GetMutable с аргументами Entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–264

```
263 Возвращает Queries.GetMutable(Entry)
```

<a id="sym-234149"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetChecked

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 266 · function

```
const FExtendedQuery & UE::Editor::DataStorage::FExtendedQueryStore::GetChecked(Handle Entry) const
```

Возвращает результат Queries.Get с аргументами Entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 266–269

```
268 Возвращает Queries.Get(Entry)
```

<a id="sym-234150"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetQueryDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 271 · function

```
const FQueryDescription & UE::Editor::DataStorage::FExtendedQueryStore::GetQueryDescription(Handle Query) const
```

Границы Ctags · строки 271–275

```
273 Объявляет — const FExtendedQuery* QueryData = Get(Query);
274 Возвращает QueryData ? QueryData->Description : EmptyDescription
```

<a id="sym-234151"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::CalculateQueryTablesTopologyHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 277 · function

```
uint64 UE::Editor::DataStorage::FExtendedQueryStore::CalculateQueryTablesTopologyHash(Handle Query) const
```

AST · строки 277–286

```
279 Объявляет — const FExtendedQuery* QueryData = Get(Query);
282 Возвращает QueryData ? const_cast<FExtendedQuery*>(QueryData)->NativeQuery.CalculateArchetypeVersionHash() : 0
```

<a id="sym-234152"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::IsAlive

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 288 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::IsAlive(Handle Entry) const
```

Возвращает результат Queries.IsAlive с аргументами Entry. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает Queries.IsAlive(Entry)
```

<a id="sym-234153"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ListAliveEntries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 293 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::ListAliveEntries(const ListAliveEntriesConstCallback & Callback) const
```

Передаёт управление Queries.ListAliveEntries с аргументами Callback. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает Queries.ListAliveEntries(Callback)
```

<a id="sym-234154"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UpdateActivatableQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 298 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::UpdateActivatableQueries()
```

AST · строки 298–328

```
301 Перебор — for (Handle Query : ActiveActivatables)
303   Объявляет — FExtendedQuery& QueryData = Queries.GetMutable(Query);
304   Записывает в QueryData.Description.Callback.Active значение false
306 Вызывает ActiveActivatables.Reset()
309 Перебор — for (Handle Query : PendingActivatables)
311   Объявляет — FExtendedQuery& QueryData = Queries.GetMutable(Query);
312   Если (!QueryData.Description.Callback.Active)
314     Записывает в QueryData.Description.Callback.Active значение true
315     Вызывает ActiveActivatables.Add(Query)
317     Если (QueryData.Description.Callback.Type != EQueryCallbackType::PhasePreparation && QueryData.Description.Callback.Type != EQueryCallbackType::PhaseFinalization)
320       Если (ensure(QueryData.Processor.IsValid()))
322         Вызывает QueryData.Processor->MakeOneShot()
327 Вызывает PendingActivatables.Reset()
```

<a id="sym-234155"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 330 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::ActivateQueries(FName ActivationName)
```

AST · строки 330–345

```
332 Цикл — for (TMultiMap<FName, Handle>::TKeyIterator QueryIt = ActivatableMapping.CreateKeyIterator(ActivationName); QueryIt; ++QueryIt)
334   Объявляет — Handle Query = QueryIt.Value();
335   Если (Queries.IsAlive(Query))
337     Ветка препроцессора — #if DO_ENSURE
338       Объявляет — FExtendedQuery& QueryData = Queries.GetMutable(Query);
339       Вызывает checkf(!QueryData.Description.Callback.ActivationName.IsNone(), TEXT("Attempting to enable the query '%s' which isn't activatable."), *QueryData.Description.Callback.Name.ToString())
342     Вызывает PendingActivatables.AddUnique(Query)
```

<a id="sym-234156"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 348 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,Handle Query)
```

AST · строки 348–379

```
350 Операция — using ActionType = FQueryDescription::EActionType;
351 Операция — using CompletionType = FQueryResult::ECompletion;
353 Объявляет — FQueryResult Result;
355 Если (FExtendedQuery* QueryData = Get(Query))
357   Выбор ветви — switch (QueryData->Description.Action)
359     Ветка ActionType::None
360       Записывает в Result.Completed значение CompletionType::Fully
361       Выходит из ближайшего цикла или switch — break;
362     Ветка ActionType::Select
364     Ветка ActionType::Count
365       Записывает в Result.Count значение QueryData->NativeQuery.GetNumMatchingEntities()
366       Записывает в Result.Completed значение CompletionType::Fully
367       Выходит из ближайшего цикла или switch — break;
368     Ветка default
369       Записывает в Result.Completed значение CompletionType::Unsupported
370       Выходит из ближайшего цикла или switch — break;
373 Иначе
375   Записывает в Result.Completed значение CompletionType::Unavailable
378 Возвращает Result
```

<a id="sym-234157"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 382 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext * ParentContext,Handle Query,ExecutionFlagsType ExecutionFlags,CallbackReference Callback)
```

AST · строки 382–449

```
390 Объявляет — FQueryResult Result;
391 Если (FExtendedQuery* QueryData = Get(Query))
393   Выбор ветви — switch (QueryData->Description.Action)
395     Ветка FQueryDescription::EActionType::None
396       Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
397       Выходит из ближайшего цикла или switch — break;
398     Ветка FQueryDescription::EActionType::Select
399       Если (!QueryData->Processor.IsValid())
401         Если (std::is_same_v<CallbackReference, DirectQueryCallbackRef>)
403           Операция — static_assert(std::is_same_v<ExecutionFlagsType, EDirectQueryExecutionFlags>, "Running a direct query requires 'EDirectQueryExecutionFlags' flags.");
405           Записывает в Result значение FTypedElementQueryProcessorData::Execute( Callback, QueryData->Description, QueryData->NativeQuery, EntityManager, Environment, ExecutionFlags)
408         Иначе
408           Если (std::is_same_v<CallbackReference, Queries::TQueryFunction<void>>)
410             Если (CheckCompatibility(QueryData->Description, Callback))
412               Операция — static_assert(std::is_same_v<ExecutionFlagsType, ERunQueryFlags>, "Calling run query requires 'ERunQueryFlags' flags.");
414               Записывает в Result значение FTypedElementQueryProcessorData::Execute( Callback, QueryData->Description, QueryData->NativeQuery, EntityManager, Environment, ExecutionFlags)
417             Иначе
419               Записывает в Result.Completed значение FQueryResult::ECompletion::Incompatible
422           Иначе
424             Записывает в Result значение FTypedElementQueryProcessorData::Execute( Callback, QueryData->Description, QueryData->NativeQuery, EntityManager, Environment, *ParentContext)
428       Иначе
430         Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
432       Выходит из ближайшего цикла или switch — break;
433     Ветка FQueryDescription::EActionType::Count
435       Записывает в Result.Count значение QueryData->NativeQuery.GetNumMatchingEntities()
436       Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
437       Выходит из ближайшего цикла или switch — break;
438     Ветка default
439       Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
440       Выходит из ближайшего цикла или switch — break;
443 Иначе
445   Записывает в Result.Completed значение FQueryResult::ECompletion::Unavailable
448 Возвращает Result
```

<a id="sym-234158"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 451 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext * ParentContext,Handle Query,ERunQueryFlags ExecutionFlags,const Queries::TConstQueryFunction<void> & Callback) const
```

AST · строки 451–501

```
459 Объявляет — FQueryResult Result;
460 Если (const FExtendedQuery* QueryData = Get(Query))
462   Выбор ветви — switch (QueryData->Description.Action)
464     Ветка FQueryDescription::EActionType::None
465       Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
466       Выходит из ближайшего цикла или switch — break;
467     Ветка FQueryDescription::EActionType::Select
468       Если (!QueryData->Processor.IsValid())
470         Если (CheckCompatibility(QueryData->Description, Callback))
472           Записывает в Result значение FTypedElementQueryProcessorData::Execute( Callback, QueryData->Description, QueryData->NativeQuery, EntityManager, Environment, ExecutionFlags)
475         Иначе
477           Записывает в Result.Completed значение FQueryResult::ECompletion::Incompatible
480       Иначе
482         Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
484       Выходит из ближайшего цикла или switch — break;
485     Ветка FQueryDescription::EActionType::Count
487       Записывает в Result.Count значение QueryData->NativeQuery.GetNumMatchingEntities()
488       Записывает в Result.Completed значение FQueryResult::ECompletion::Fully
489       Выходит из ближайшего цикла или switch — break;
490     Ветка default
491       Записывает в Result.Completed значение FQueryResult::ECompletion::Unsupported
492       Выходит из ближайшего цикла или switch — break;
495 Иначе
497   Записывает в Result.Completed значение FQueryResult::ECompletion::Unavailable
500 Возвращает Result
```

<a id="sym-234159"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 503 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,Handle Query,EDirectQueryExecutionFlags DirectExecutionFlags,DirectQueryCallbackRef Callback)
```

Возвращает результат RunQueryCallbackCommon с аргументами EntityManager, Environment, nullptr, Query, DirectExecutionFlags, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 503–508

```
507 Возвращает RunQueryCallbackCommon(EntityManager, Environment, nullptr, Query, DirectExecutionFlags, Callback)
```

<a id="sym-234160"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 510 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,Handle Query,ERunQueryFlags Flags,const Queries::TQueryFunction<void> & Callback)
```

Возвращает результат RunQueryCallbackCommon с аргументами EntityManager, Environment, nullptr, Query, Flags, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–515

```
514 Возвращает RunQueryCallbackCommon(EntityManager, Environment, nullptr, Query, Flags, Callback)
```

<a id="sym-234161"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 517 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,Handle Query,ERunQueryFlags Flags,const Queries::TConstQueryFunction<void> & Callback) const
```

Возвращает результат RunQueryCallbackCommon с аргументами EntityManager, Environment, nullptr, Query, Flags, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–522

```
521 Возвращает RunQueryCallbackCommon(EntityManager, Environment, nullptr, Query, Flags, Callback)
```

<a id="sym-234162"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 524 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext & ParentContext,Handle Query,SubqueryCallbackRef Callback)
```

Возвращает результат RunQueryCallbackCommon с аргументами EntityManager, Environment, &ParentContext, Query, EDirectQueryExecutionFlags::Default, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–530

```
528 Возвращает RunQueryCallbackCommon(EntityManager, Environment, &ParentContext, Query, EDirectQueryExecutionFlags::Default, Callback)
```

<a id="sym-234163"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 532 · function

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext & ParentContext,Handle Query,RowHandle Row,SubqueryCallbackRef Callback)
```

AST · строки 532–575

```
536 Операция — using ActionType = FQueryDescription::EActionType;
537 Операция — using CompletionType = FQueryResult::ECompletion;
539 Объявляет — FQueryResult Result;
541 Если (FExtendedQuery* QueryData = Get(Query))
543   Выбор ветви — switch (QueryData->Description.Action)
545     Ветка ActionType::None
546       Записывает в Result.Completed значение CompletionType::Fully
547       Выходит из ближайшего цикла или switch — break;
548     Ветка ActionType::Select
549       Если (!QueryData->Processor.IsValid())
551         Записывает в Result значение FTypedElementQueryProcessorData::Execute( Callback, QueryData->Description, Row, QueryData->NativeQuery, EntityManager, Environment, ParentContext)
554       Иначе
556         Записывает в Result.Completed значение CompletionType::Unsupported
558       Выходит из ближайшего цикла или switch — break;
559     Ветка ActionType::Count
561       Записывает в Result.Count значение 1
562       Записывает в Result.Completed значение CompletionType::Fully
563       Выходит из ближайшего цикла или switch — break;
564     Ветка default
565       Записывает в Result.Completed значение CompletionType::Unsupported
566       Выходит из ближайшего цикла или switch — break;
569 Иначе
571   Записывает в Result.Completed значение CompletionType::Unavailable
574 Возвращает Result
```

<a id="sym-234164"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreambleQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 576 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreambleQueries(FMassEntityManager & EntityManager,FEnvironment & Environment,EQueryTickPhase Phase,float DeltaTime)
```

AST · строки 576–581

```
579 Вызывает RunPhasePreOrPostAmbleQueries(EntityManager, Environment, Phase, DeltaTime, PhasePreparationQueries[static_cast<QueryTickPhaseType>(Phase)])
```

<a id="sym-234165"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePostambleQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 583 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePostambleQueries(FMassEntityManager & EntityManager,FEnvironment & Environment,EQueryTickPhase Phase,float DeltaTime)
```

AST · строки 583–588

```
586 Вызывает RunPhasePreOrPostAmbleQueries(EntityManager, Environment, Phase, DeltaTime, PhaseFinalizationQueries[static_cast<QueryTickPhaseType>(Phase)])
```

<a id="sym-234166"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::NotifyNewDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 590 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::NotifyNewDynamicColumn(const FDynamicColumnGeneratorInfo & GeneratedColumnInfo)
```

AST · строки 590–652

```
592 Если (!Private::bUseTedsMatchFunction)
594   Завершает вызов без значения
598 Вызывает Queries.ListAliveEntries([&](QueryStore::Handle Handle, FExtendedQuery& Query) { if (!Query.Description.Conditions.IsSet()) { // Generic dynamic column template queries only supported for when query conditions used return; } // Handle dynamic Selected columns for (int32 Index = 0, End = Query.Description.DynamicSelectionTypes.Num(); Index < End; ++Index) { // Only consider query descriptions that have a dynamic selection type that is supposed to match all // columns const bool bIsTemplateSelectionType = Query.Description.DynamicSelectionTypes[Index].Identifier.IsNone(); const bool bTemplateMatches = Query.Description.DynamicSelectionTypes[Index].TemplateType == GeneratedColumnInfo.Template; if (bIsTemplateSelectionType && bTemplateMatches) { const UScriptStruct* GeneratedColumnType = GeneratedColumnInfo.Type; const EMassFragmentAccess AccessMode = ConvertToNativeAccessType(Query.Description.DynamicSelectionAccessTypes[Index]); const EMassFragmentPresence PresenceMode = EMassFragmentPresence::Any; if (GeneratedColumnType->IsChildOf<FEditorDataStorageColumn>()) { Query.GetQuery()->AddRequirement(GeneratedColumnType, AccessMode, PresenceMode); } else if (GeneratedColumnType->IsChildOf<FEditorDataStorageTag>()) { Query.GetQuery()->AddTagRequirement(*GeneratedColumnType, PresenceMode); } } } // Handle dynamic conditional columns for (int32 Index = 0, End = Query.Description.DynamicConditionDescriptions.Num(); Index < End; ++Index) { // Only consider query descriptions that have a dynamic selection type that is supposed to match all // columns const bool bIsTemplateSelectionType = Query.Description.DynamicConditionDescriptions[Index].Identifier.IsNone(); const bool bTemplateMatches = Query.Description.DynamicConditionDescriptions[Index].TemplateType == GeneratedColumnInfo.Template; if (bIsTemplateSelectionType && bTemplateMatches) { const UScriptStruct* GeneratedColumnType = GeneratedColumnInfo.Type; const EMassFragmentAccess AccessMode = EMassFragmentAccess::None; const EMassFragmentPresence PresenceMode = EMassFragmentPresence::Any; if (GeneratedColumnType->IsChildOf<FEditorDataStorageColumn>()) { Query.GetQuery()->AddRequirement(GeneratedColumnType, AccessMode, PresenceMode); } else if (GeneratedColumnType->IsChildOf<FEditorDataStorageTag>()) { Query.GetQuery()->AddTagRequirement(*GeneratedColumnType, PresenceMode); } } } })
```

<a id="sym-234167"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::NotifyNewDynamicColumn::__anon02155c6c0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 599 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::NotifyNewDynamicColumn::__anon02155c6c0202(QueryStore::Handle Handle, FExtendedQuery& Query)
```

Лямбда AST · строки 599–651

```
598 Захват лямбды — [&]
600 Если (!Query.Description.Conditions.IsSet())
603   Завершает вызов без значения
606 Цикл — for (int32 Index = 0, End = Query.Description.DynamicSelectionTypes.Num(); Index < End; ++Index)
610   Объявляет — const bool bIsTemplateSelectionType = Query.Description.DynamicSelectionTypes[Index].Identifier.IsNone();
611   Объявляет — const bool bTemplateMatches = Query.Description.DynamicSelectionTypes[Index].TemplateType == GeneratedColumnInfo.Template;
612   Если (bIsTemplateSelectionType && bTemplateMatches)
614     Объявляет — const UScriptStruct* GeneratedColumnType = GeneratedColumnInfo.Type;
615     Объявляет — const EMassFragmentAccess AccessMode = ConvertToNativeAccessType(Query.Description.DynamicSelectionAccessTypes[Index]);
616     Объявляет — const EMassFragmentPresence PresenceMode = EMassFragmentPresence::Any;
617     Если (GeneratedColumnType->IsChildOf<FEditorDataStorageColumn>())
619       Вызывает Query.GetQuery()->AddRequirement(GeneratedColumnType, AccessMode, PresenceMode)
621     Иначе
621       Если (GeneratedColumnType->IsChildOf<FEditorDataStorageTag>())
623         Вызывает Query.GetQuery()->AddTagRequirement(*GeneratedColumnType, PresenceMode)
629 Цикл — for (int32 Index = 0, End = Query.Description.DynamicConditionDescriptions.Num(); Index < End; ++Index)
633   Объявляет — const bool bIsTemplateSelectionType = Query.Description.DynamicConditionDescriptions[Index].Identifier.IsNone();
634   Объявляет — const bool bTemplateMatches = Query.Description.DynamicConditionDescriptions[Index].TemplateType == GeneratedColumnInfo.Template;
635   Если (bIsTemplateSelectionType && bTemplateMatches)
637     Объявляет — const UScriptStruct* GeneratedColumnType = GeneratedColumnInfo.Type;
638     Объявляет — const EMassFragmentAccess AccessMode = EMassFragmentAccess::None;
639     Объявляет — const EMassFragmentPresence PresenceMode = EMassFragmentPresence::Any;
641     Если (GeneratedColumnType->IsChildOf<FEditorDataStorageColumn>())
643       Вызывает Query.GetQuery()->AddRequirement(GeneratedColumnType, AccessMode, PresenceMode)
645     Иначе
645       Если (GeneratedColumnType->IsChildOf<FEditorDataStorageTag>())
647         Вызывает Query.GetQuery()->AddTagRequirement(*GeneratedColumnType, PresenceMode)
```

<a id="sym-234168"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::DebugPrintQueryCallbacks

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 654 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::DebugPrintQueryCallbacks(FOutputDevice & Output) const
```

AST · строки 654–683

```
656 Вызывает Output.Log(TEXT("The Typed Elements Data Storage has the following query callbacks:"))
657 Вызывает Queries.ListAliveEntries( [&Output](Handle QueryHandle, const FExtendedQuery& Query) { if (Query.Processor) { Output.Logf(TEXT("    [%s] %s"), IsValid(Query.Processor.Get()) ? TEXT("Valid") : TEXT("Invalid"), *(Query.Processor->GetProcessorName())); } })
668 Цикл — for (QueryTickPhaseType PhaseId = 0; PhaseId < static_cast<QueryTickPhaseType>(MaxTickPhase); ++PhaseId)
670   Перебор — for (Handle QueryHandle : PhasePreparationQueries[PhaseId])
672     Объявляет — const FExtendedQuery& QueryData = GetChecked(QueryHandle);
673     Вызывает Output.Logf(TEXT("    [Valid] %s [Editor Phase Preamble]"), *QueryData.Description.Callback.Name.ToString())
675   Перебор — for (Handle QueryHandle : PhaseFinalizationQueries[PhaseId])
677     Объявляет — const FExtendedQuery& QueryData = GetChecked(QueryHandle);
678     Вызывает Output.Logf(TEXT("    [Valid] %s [Editor Phase Postamble]"), *QueryData.Description.Callback.Name.ToString())
682 Вызывает Output.Log(TEXT("End of Typed Elements Data Storage query callback list."))
```

<a id="sym-234169"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::DebugPrintQueryCallbacks::__anon02155c6c0302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 659 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::DebugPrintQueryCallbacks::__anon02155c6c0302(Handle QueryHandle, const FExtendedQuery& Query)
```

Лямбда AST · строки 659–666

```
658 Захват лямбды — [&Output]
660 Если (Query.Processor)
662   Вызывает Output.Logf(TEXT("    [%s] %s"), IsValid(Query.Processor.Get()) ? TEXT("Valid") : TEXT("Invalid"), *(Query.Processor->GetProcessorName()))
```

<a id="sym-234170"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 685 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns(FQueryDescription & Query,FEnvironment & Environment)
```

AST · строки 685–746

```
687 Объявляет — auto IsDynamicColumnTemplate = [](const UScriptStruct& Struct, const FName& Identifier)->bool { return Identifier.IsNone(); };
692 Объявляет — const int32 SelectionCount = Query.DynamicSelectionTypes.Num();
694 Цикл — for (int32 Index = 0, End = SelectionCount; Index < End; ++Index)
697   Объявляет — const FDynamicColumnDescription& Description = Query.DynamicSelectionTypes[Index];
698   Если (!ensureMsgf(Description.TemplateType, TEXT("Null template type for dynamic column")))
700     Переходит к следующей итерации — continue;
702   Объявляет — const UScriptStruct* DynamicColumnType = Environment.GenerateDynamicColumn(*Description.TemplateType, Description.Identifier);
704   Объявляет — const EQueryAccessType AccessType = Query.DynamicSelectionAccessTypes[Index];
705   Объявляет — const FColumnMetaData::EFlags MetadataFlags = Query.DynamicSelectionMetaData[Index];
706   Если (ensureMsgf(DynamicColumnType, TEXT("Provided query selection type can not be null.")))
708     Вызывает Query.SelectionTypes.Emplace(DynamicColumnType)
709     Вызывает Query.SelectionAccessTypes.Emplace(AccessType)
710     Вызывает Query.SelectionMetaData.Emplace(FColumnMetaData(DynamicColumnType, MetadataFlags))
714 Цикл — for (int32 Index = 0, End = Query.DynamicConditionDescriptions.Num(); Index < End; ++Index)
716   Объявляет — const FDynamicColumnDescription& Description = Query.DynamicConditionDescriptions[Index];
717   Если (!ensureMsgf(Description.TemplateType, TEXT("Null template type for dynamic column")))
719     Переходит к следующей итерации — continue;
721   Если (IsDynamicColumnTemplate(*Description.TemplateType, Description.Identifier))
723     Объявляет — FQueryDescription::EOperatorType Operation = Query.DynamicConditionOperations[Index];
724     Вызывает DynamicColumnGenerator->ForEachDynamicColumn(*Description.TemplateType, [&Query, Operation](const FDynamicColumnGeneratorInfo& Info) { Query.ConditionTypes.Add(Operation); Query.ConditionOperators.Add(FQueryDescription::FOperator { .Type = Info.Type }); })
733   Иначе
735     Объявляет — const UScriptStruct* DynamicColumnType = DynamicColumnGenerator->GenerateColumn(*Description.TemplateType, Description.Identifier).Type;
736     Объявляет — FQueryDescription::EOperatorType Operation = Query.DynamicConditionOperations[Index];
737     Вызывает Query.ConditionTypes.Add(Operation)
738     Вызывает Query.ConditionOperators.Add(FQueryDescription::FOperator { .Type = DynamicColumnType })
745 Возвращает true
```

<a id="sym-234171"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns::__anon02155c6c0402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 688 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns::__anon02155c6c0402(const UScriptStruct& Struct, const FName& Identifier)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — []
689 Возвращает Identifier.IsNone()
```

<a id="sym-234172"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns::__anon02155c6c0502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 725 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns::__anon02155c6c0502(const FDynamicColumnGeneratorInfo& Info)
```

Лямбда AST · строки 725–731

```
724 Захват лямбды — [&Query, Operation]
726 Вызывает Query.ConditionTypes.Add(Operation)
727 Вызывает Query.ConditionOperators.Add(FQueryDescription::FOperator { .Type = Info.Type })
```

<a id="sym-234173"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupHierarchyDependencies

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 748 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupHierarchyDependencies(FQueryDescription & Query,FEnvironment & Environment)
```

AST · строки 748–775

```
750 Если (!Query.Hierarchy.IsNone())
752   Объявляет — FHierarchyHandle Handle = Environment.GetHierarchyRegistrar().FindHierarchyByName(Query.Hierarchy);
753   Объявляет — const FTedsHierarchyAccessInterface* HierarchyAccessInterface = Environment.GetHierarchyRegistrar().GetAccessInterface(Handle);
754   Вызывает ensureMsgf( HierarchyAccessInterface, TEXT("Hierarchy named '%s' not registered. Query will return no hierarchy information. Register query after registering hierarchy"), *Query.Hierarchy.ToString())
758   Если (HierarchyAccessInterface)
765     Объявляет — const UScriptStruct* DataColumnType = HierarchyAccessInterface->GetHierarchyDataColumnType();
766     Если (DataColumnType)
768       Вызывает Query.SelectionTypes.Emplace(DataColumnType)
769       Вызывает Query.SelectionAccessTypes.Emplace(EQueryAccessType::OptionalReadOnly)
770       Вызывает Query.SelectionMetaData.Emplace(FColumnMetaData(DataColumnType, FColumnMetaData::EFlags::None))
774 Возвращает true
```

<a id="sym-234174"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupNativeQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 777 · function

```
FMassEntityQuery & UE::Editor::DataStorage::FExtendedQueryStore::SetupNativeQuery(FQueryDescription & Query,FExtendedQuery & StoredQuery,FEnvironment & Environment)
```

Границы Ctags · строки 777–895

```
788 Записывает в StoredQuery.QueryReference значение nullptr
790 Если (Query.Action == FQueryDescription::EActionType::Select)
792   Выбор ветви — switch (Query.Callback.Type)
794     Ветка EQueryCallbackType::None
795       Выходит из ближайшего цикла или switch — break;
796     Ветка EQueryCallbackType::Processor
798       Объявляет — UTypedElementQueryProcessorCallbackAdapterProcessorBase* Processor;
799       Выбор ветви — switch (Query.Subqueries.Num())
801         Ветка 0
802           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessor>()
803           Выходит из ближайшего цикла или switch — break;
804         Ветка 1
805           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith1Subquery>()
806           Выходит из ближайшего цикла или switch — break;
807         Ветка 2
808           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith2Subqueries>()
809           Выходит из ближайшего цикла или switch — break;
810         Ветка 3
811           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith3Subqueries>()
812           Выходит из ближайшего цикла или switch — break;
813         Ветка 4
814           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith4Subqueries>()
815           Выходит из ближайшего цикла или switch — break;
816         Ветка 5
817           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith5Subqueries>()
818           Выходит из ближайшего цикла или switch — break;
819         Ветка 6
820           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith6Subqueries>()
821           Выходит из ближайшего цикла или switch — break;
822         Ветка 7
823           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith7Subqueries>()
824           Выходит из ближайшего цикла или switch — break;
825         Ветка 8
826           Записывает в Processor значение NewObject<UTypedElementQueryProcessorCallbackAdapterProcessorWith8Subqueries>()
827           Выходит из ближайшего цикла или switch — break;
828         Ветка default
829           Вызывает checkf(false, TEXT("The current Typed Elements Data Storage backend doesn't support %i subqueries per processor query."), Query.Subqueries.Num())
831           Вызывает StoredQuery.NativeQuery.Initialize(Environment.GetMassEntityManager().AsShared())
832           Возвращает StoredQuery.NativeQuery
834       Вызывает StoredQuery.Processor.Reset(Processor)
835       Записывает в StoredQuery.QueryReference значение &Processor->GetQuery()
836       Вызывает StoredQuery.QueryReference->Initialize(Environment.GetMassEntityManager().AsShared())
837       Возвращает Processor->GetQuery()
839     Ветка EQueryCallbackType::ObserveAdd
841     Ветка EQueryCallbackType::ObserveRemove
843       Объявляет — UTypedElementQueryObserverCallbackAdapterProcessorBase* Observer;
844       Выбор ветви — switch (Query.Subqueries.Num())
846         Ветка 0
847           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessor>()
848           Выходит из ближайшего цикла или switch — break;
849         Ветка 1
850           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith1Subquery>()
851           Выходит из ближайшего цикла или switch — break;
852         Ветка 2
853           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith2Subqueries>()
854           Выходит из ближайшего цикла или switch — break;
855         Ветка 3
856           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith3Subqueries>()
857           Выходит из ближайшего цикла или switch — break;
858         Ветка 4
859           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith4Subqueries>()
860           Выходит из ближайшего цикла или switch — break;
861         Ветка 5
862           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith5Subqueries>()
863           Выходит из ближайшего цикла или switch — break;
864         Ветка 6
865           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith6Subqueries>()
866           Выходит из ближайшего цикла или switch — break;
867         Ветка 7
868           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith7Subqueries>()
869           Выходит из ближайшего цикла или switch — break;
870         Ветка 8
871           Записывает в Observer значение NewObject<UTypedElementQueryObserverCallbackAdapterProcessorWith8Subqueries>()
872           Выходит из ближайшего цикла или switch — break;
873         Ветка default
874           Вызывает checkf(false, TEXT("The current Typed Elements Data Storage backend doesn't support %i subqueries per observer query."), Query.Subqueries.Num())
876           Возвращает StoredQuery.NativeQuery
878       Вызывает StoredQuery.Processor.Reset(Observer)
879       Записывает в StoredQuery.QueryReference значение &Observer->GetQuery()
880       Вызывает StoredQuery.QueryReference->Initialize(Environment.GetMassEntityManager().AsShared())
881       Возвращает Observer->GetQuery()
883     Ветка EQueryCallbackType::PhasePreparation
884       Выходит из ближайшего цикла или switch — break;
885     Ветка EQueryCallbackType::PhaseFinalization
886       Выходит из ближайшего цикла или switch — break;
887     Ветка default
888       Вызывает checkf(false, TEXT("Unsupported query callback type %i."), static_cast<int>(Query.Callback.Type))
889       Выходит из ближайшего цикла или switch — break;
893 Вызывает StoredQuery.NativeQuery.Initialize(Environment.GetMassEntityManager().AsShared())
894 Возвращает StoredQuery.NativeQuery
```

<a id="sym-234175"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupSelectedColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 897 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupSelectedColumns(FQueryDescription & Query,FMassEntityQuery & NativeQuery)
```

AST · строки 897–944

```
899 Выбор ветви — switch (Query.Action)
901   Ветка FQueryDescription::EActionType::None
902     Возвращает true
903   Ветка FQueryDescription::EActionType::Select
905     Объявляет — const int32 SelectionCount = Query.SelectionTypes.Num();
906     Если (ensureMsgf(SelectionCount == Query.SelectionAccessTypes.Num(), TEXT("The number of query selection types (%i) doesn't match the number of selection access types (%i)."), SelectionCount, Query.SelectionAccessTypes.Num()))
910       Цикл — for (int SelectionIndex = 0; SelectionIndex < SelectionCount; ++SelectionIndex)
912         Объявляет — TWeakObjectPtr<const UScriptStruct>& Type = Query.SelectionTypes[SelectionIndex];
913         Объявляет — EQueryAccessType AccessType = Query.SelectionAccessTypes[SelectionIndex];
914         Если (ensureMsgf(Type.IsValid(), TEXT("Provided query selection type can not be null.")) && ensureMsgf( Type->IsChildOf(FColumn::StaticStruct()) || UE::Mass::IsA<FMassFragment>(Type.Get()), TEXT("Provided query selection type '%s' is not based on FColumn or another supported base type."), *Type->GetStructPathName().ToString()))
921           Вызывает NativeQuery.AddRequirement(Type.Get(), ConvertToNativeAccessType(AccessType), ConvertToNativePresenceType(AccessType))
923         Иначе
925           Возвращает false
928       Возвращает true
930     Возвращает false
932   Ветка FQueryDescription::EActionType::Count
934     Объявляет — bool bIsSelectionEmpty = Query.SelectionTypes.IsEmpty();
935     Объявляет — bool bIsAccessTypesEmpty = Query.SelectionAccessTypes.IsEmpty();
936     Вызывает checkf(bIsSelectionEmpty, TEXT("Count queries for the Typed Elements Data Storage can't have entries for selection."))
937     Вызывает checkf(bIsAccessTypesEmpty, TEXT("Count queries for the Typed Elements Data Storage can't have entries for selection."))
938     Возвращает bIsSelectionEmpty && bIsAccessTypesEmpty
940   Ветка default
941     Вызывает checkf(false, TEXT("Unexpected query action: %i."), static_cast<int32>(Query.Action))
942     Возвращает false
```

<a id="sym-234176"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupConditions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 946 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupConditions(FQueryDescription & Query,FEnvironment & Environment,FMassEntityQuery & NativeQuery)
```

AST · строки 946–1033

```
948 Если (Private::bUseTedsMatchFunction && Query.Conditions.IsSet())
951   Вызывает ensureAlwaysMsgf(Query.ConditionTypes.IsEmpty(), TEXT("Queries do not support using both QueryConditions and All/Any/None conditions"))
954   Объявляет — Queries::FConditions& Conditions = *Query.Conditions;
955   Объявляет — const FEnvironmentQueryConditionCompileContext CompileContext(Environment);
956   Вызывает Conditions.Compile(CompileContext)
958   Объявляет — const TConstArrayView<TWeakObjectPtr<const UScriptStruct>>& Columns = Conditions.GetColumns();
961   Объявляет — TSet<const UScriptStruct*, DefaultKeyFuncs<const UScriptStruct*>, TInlineSetAllocator<128>> DedupedColumns;
962   Перебор — for (const TWeakObjectPtr<const UScriptStruct>& Column : Columns)
965     Если (DynamicColumnGenerator->IsDynamicTemplate(*Column.Get()))
967       Вызывает DynamicColumnGenerator->ForEachDynamicColumn(*Column.Get(), [&DedupedColumns ](const FDynamicColumnGeneratorInfo& Info) { DedupedColumns.Add(Info.Type); })
972     Иначе
974       Вызывает DedupedColumns.Add(Column.Get())
980   Объявляет — const EMassFragmentPresence Presence = EMassFragmentPresence::Any;
981   Перебор — for (const UScriptStruct* Column : DedupedColumns)
983     Если (Column->IsChildOf(FEditorDataStorageTag::StaticStruct()))
985       Вызывает NativeQuery.AddTagRequirement(*Column, Presence)
987     Иначе
987       Если (Column->IsChildOf(FEditorDataStorageColumn::StaticStruct()))
990         Объявляет — const bool IsSelected = Query.SelectionTypes.Contains(Column);
991         Если (ensureMsgf(!IsSelected, TEXT("Cannot add '%s' as a condition if it is a selected column"), *Column->GetName()))
993           Вызывает NativeQuery.AddRequirement(Column, EMassFragmentAccess::None, Presence)
995         Иначе
997           Возвращает false
1001   Возвращает true
1003 Иначе
1005   Если (Query.ConditionTypes.IsEmpty())
1007     Возвращает true
1010   Если (ensureMsgf(Query.ConditionTypes.Num() == Query.ConditionOperators.Num(), TEXT("The types and operators for a typed element query have gone out of sync.")))
1013     Объявляет — const FQueryDescription::FOperator* Operand = Query.ConditionOperators.GetData();
1014     Перебор — for (FQueryDescription::EOperatorType Type : Query.ConditionTypes)
1016       Объявляет — const EMassFragmentPresence Presence = ConvertToNativePresenceType(Type);
1018       Если (UE::Mass::IsA<FMassTag>(Operand->Type.Get()))
1020         Вызывает NativeQuery.AddTagRequirement(*(Operand->Type), Presence)
1022       Иначе
1022         Если (UE::Mass::IsA<FMassFragment>(Operand->Type.Get()))
1024           Вызывает NativeQuery.AddRequirement(Operand->Type.Get(), EMassFragmentAccess::None, Presence)
1027       Операция — ++Operand
1029     Возвращает true
1031   Возвращает false
```

<a id="sym-234177"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupConditions::__anon02155c6c0602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 968 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::SetupConditions::__anon02155c6c0602(const FDynamicColumnGeneratorInfo& Info)
```

Лямбда AST · строки 968–970

```
967 Захват лямбды — [&DedupedColumns ]
969 Вызывает DedupedColumns.Add(Info.Type)
```

<a id="sym-234178"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1035 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters(Handle QueryHandle,FQueryDescription & Query,FEnvironment & Environment,FMassEntityQuery & NativeQuery)
```

AST · строки 1035–1113

```
1041 Если (Query.ValueTags.IsEmpty())
1043   Возвращает true
1046 Вызывает Algo::SortBy(Query.ValueTags, [](const FQueryDescription::FValueTagData& ValueTagData) { return ValueTagData.Tag.GetName(); }, FNameFastLess())
1051 Объявляет — FValueTag PreviousTag = Query.ValueTags[0].Tag;
1052 Цикл — for (int32 Index = 1, End = Query.ValueTags.Num(); Index < End; ++Index)
1054   Если (Query.ValueTags[Index].Tag == PreviousTag)
1056     Возвращает false
1058   Записывает в PreviousTag значение Query.ValueTags[Index].Tag
1061 Операция — struct FGroupTagPair { const UScriptStruct* ColumnType; FName Value; }
1067 Объявляет — TArray<FGroupTagPair> GroupTagPairsTemp;
1068 Вызывает GroupTagPairsTemp.Reserve(Query.ValueTags.Num())
1069 Цикл — for (int32 Index = 0, End = Query.ValueTags.Num(); Index < End; ++Index)
1071   Объявляет — const UScriptStruct* ColumnType = Environment.GenerateColumnType(Query.ValueTags[Index].Tag);
1072   Вызывает GroupTagPairsTemp.Emplace(FGroupTagPair { .ColumnType = ColumnType, .Value = Query.ValueTags[Index].MatchValue })
1079 Вызывает check(!GroupTagPairsTemp.IsEmpty())
1081 Перебор — for (const FGroupTagPair& Element : GroupTagPairsTemp)
1083   Вызывает NativeQuery.AddConstSharedRequirement(Element.ColumnType)
1086 Объявляет — auto ChunkFilterFunction = [GroupTagPairs = MoveTemp(GroupTagPairsTemp)](const FMassExecutionContext& MassContext) -> bool { for (const FGroupTagPair& GroupTagPair : GroupTagPairs) { const void* SharedFragmentData = MassContext.GetConstSharedFragmentPtr(*GroupTagPair.ColumnType); if (SharedFragmentData) { const FValueTagColumn* TagOverlay = static_cast<const FValueTagColumn*>(SharedFragmentData); // NAME_None will match any presence of the shared fragment // otherwise, match the specific tag only if (GroupTagPair.Value != NAME_None && TagOverlay->Value != GroupTagPair.Value) { return false; } } else { return false; } } return true; };
1111 Вызывает NativeQuery.SetChunkFilter(ChunkFilterFunction)
1112 Возвращает true
```

<a id="sym-234179"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters::__anon02155c6c0702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1047 · function

```
UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters::__anon02155c6c0702(const FQueryDescription::FValueTagData& ValueTagData)
```

Лямбда AST · строки 1047–1049

```
1046 Захват лямбды — []
1048 Возвращает ValueTagData.Tag.GetName()
```

<a id="sym-234180"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters::__anon02155c6c0802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1087 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters::__anon02155c6c0802(const FMassExecutionContext& MassContext)
```

Лямбда AST · строки 1087–1109

```
1086 Захват лямбды — [GroupTagPairs = MoveTemp(GroupTagPairsTemp)]
1088 Перебор — for (const FGroupTagPair& GroupTagPair : GroupTagPairs)
1090   Объявляет — const void* SharedFragmentData = MassContext.GetConstSharedFragmentPtr(*GroupTagPair.ColumnType);
1092   Если (SharedFragmentData)
1094     Объявляет — const FValueTagColumn* TagOverlay = static_cast<const FValueTagColumn*>(SharedFragmentData);
1097     Если (GroupTagPair.Value != NAME_None && TagOverlay->Value != GroupTagPair.Value)
1099       Возвращает false
1102   Иначе
1104     Возвращает false
1108 Возвращает true
```

<a id="sym-234181"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupDependencies

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1115 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupDependencies(FQueryDescription & Query,FMassEntityQuery & NativeQuery)
```

AST · строки 1115–1144

```
1118 Объявляет — const int32 DependencyCount = Query.DependencyTypes.Num();
1119 Если (ensureMsgf(DependencyCount == Query.DependencyFlags.Num() && DependencyCount == Query.CachedDependencies.Num(), TEXT("The number of query dependencies (%i) doesn't match the number of dependency access types (%i) and/or cached dependencies count (%i)."), DependencyCount, Query.DependencyFlags.Num(), Query.CachedDependencies.Num()))
1123   Цикл — for (int32 DependencyIndex = 0; DependencyIndex < DependencyCount; ++DependencyIndex)
1125     Объявляет — TWeakObjectPtr<const UClass>& Type = Query.DependencyTypes[DependencyIndex];
1126     Если (ensureMsgf(Type.IsValid(), TEXT("Provided query dependency type can not be null.")) && ensureMsgf(Type->IsChildOf<USubsystem>(), TEXT("Provided query dependency type '%s' is not based on USubSystem."), *Type->GetStructPathName().ToString()))
1130       Объявляет — EQueryDependencyFlags Flags = Query.DependencyFlags[DependencyIndex];
1131       Вызывает NativeQuery.AddSubsystemRequirement( const_cast<UClass*>(Type.Get()), EnumHasAllFlags(Flags, EQueryDependencyFlags::ReadOnly) ? EMassFragmentAccess::ReadOnly : EMassFragmentAccess::ReadWrite, EnumHasAllFlags(Flags, EQueryDependencyFlags::GameThreadBound))
1136     Иначе
1138       Возвращает false
1141   Возвращает true
1143 Возвращает false
```

<a id="sym-234182"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupTickGroupDefaults

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1146 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupTickGroupDefaults(FQueryDescription & Query)
```

AST · строки 1146–1175

```
1148 Объявляет — const FTickGroupDescription* TickGroup = TickGroupDescriptions.Find({ Query.Callback.Group, Query.Callback.Phase });
1149 Если (TickGroup)
1151   Цикл — for (auto It = Query.Callback.BeforeGroups.CreateIterator(); It; ++It)
1153     Если (TickGroup->BeforeGroups.Contains(*It))
1155       Вызывает It.RemoveCurrentSwap()
1158   Вызывает Query.Callback.BeforeGroups.Append(TickGroup->BeforeGroups)
1160   Цикл — for (auto It = Query.Callback.AfterGroups.CreateIterator(); It; ++It)
1162     Если (TickGroup->AfterGroups.Contains(*It))
1164       Вызывает It.RemoveCurrentSwap()
1167   Вызывает Query.Callback.AfterGroups.Append(TickGroup->AfterGroups)
1169   Если (Query.Callback.ExecutionMode == EExecutionMode::Default)
1171     Записывает в Query.Callback.ExecutionMode значение TickGroup->ExecutionMode
1174 Возвращает true
```

<a id="sym-234183"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupProcessors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1177 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupProcessors(Handle QueryHandle,FExtendedQuery & StoredQuery,FEnvironment & Environment,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

AST · строки 1177–1227

```
1181 Выбор ветви — switch (StoredQuery.Description.Callback.Type)
1183   Ветка EQueryCallbackType::PhasePreparation
1184     Вызывает RegisterPreambleQuery(StoredQuery.Description.Callback.Phase, QueryHandle)
1185     Выходит из ближайшего цикла или switch — break;
1186   Ветка EQueryCallbackType::PhaseFinalization
1187     Вызывает RegisterPostambleQuery(StoredQuery.Description.Callback.Phase, QueryHandle)
1188     Выходит из ближайшего цикла или switch — break;
1192 Если (StoredQuery.Processor)
1194   Если (StoredQuery.Processor->IsA<UTypedElementQueryProcessorCallbackAdapterProcessorBase>())
1196     Если (static_cast<UTypedElementQueryProcessorCallbackAdapterProcessorBase*>(StoredQuery.Processor.Get())-> ConfigureQueryCallback(StoredQuery, QueryHandle, *this, Environment))
1199       Вызывает PhaseManager.RegisterDynamicProcessor(*StoredQuery.Processor)
1201     Иначе
1203       Возвращает false
1206   Иначе
1206     Если (StoredQuery.Processor->IsA<UTypedElementQueryObserverCallbackAdapterProcessorBase>())
1208       Если (UTypedElementQueryObserverCallbackAdapterProcessorBase* Observer = static_cast<UTypedElementQueryObserverCallbackAdapterProcessorBase*>(StoredQuery.Processor.Get()))
1211         Вызывает Observer->ConfigureQueryCallback(StoredQuery, QueryHandle, *this, Environment)
1212         Вызывает EntityManager.GetObserverManager().AddObserverInstance(Observer->GetObservedType(), Observer->GetObservedOperations(), Observer)
1214       Иначе
1216         Возвращает false
1219     Иначе
1221       Вызывает checkf(false, TEXT("Query processor %s is of unsupported type %s."), *StoredQuery.Description.Callback.Name.ToString(), *StoredQuery.Processor->GetSparseClassDataStruct()->GetName())
1223       Возвращает false
1226 Возвращает true
```

<a id="sym-234184"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupActivatable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1229 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupActivatable(Handle QueryHandle,FExtendedQuery & StoredQuery)
```

AST · строки 1229–1245

```
1231 Если (!StoredQuery.Description.Callback.ActivationName.IsNone())
1233   Вызывает ActivatableMapping.Add(StoredQuery.Description.Callback.ActivationName, QueryHandle)
1235   Если (StoredQuery.Description.Callback.Type != EQueryCallbackType::PhasePreparation && StoredQuery.Description.Callback.Type != EQueryCallbackType::PhaseFinalization)
1238     Если (ensure(StoredQuery.Processor.IsValid()))
1240       Вызывает StoredQuery.Processor->MakeInactive()
1244 Возвращает true
```

<a id="sym-234185"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativeAccessType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1247 · function

```
EMassFragmentAccess UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativeAccessType(EQueryAccessType AccessType)
```

AST · строки 1247–1261

```
1249 Выбор ветви — switch (AccessType)
1251   Ветка EQueryAccessType::ReadOnly
1253   Ветка EQueryAccessType::OptionalReadOnly
1254     Возвращает EMassFragmentAccess::ReadOnly
1255   Ветка EQueryAccessType::ReadWrite
1256     Возвращает EMassFragmentAccess::ReadWrite
1257   Ветка default
1258     Вызывает checkf(false, TEXT("Invalid query access type: %i."), static_cast<uint32>(AccessType))
1259     Возвращает EMassFragmentAccess::MAX
```

<a id="sym-234186"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1263 · function

```
EMassFragmentPresence UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType(EQueryAccessType AccessType)
```

AST · строки 1263–1277

```
1265 Выбор ветви — switch (AccessType)
1267   Ветка EQueryAccessType::ReadOnly
1268     Возвращает EMassFragmentPresence::All
1269   Ветка EQueryAccessType::OptionalReadOnly
1270     Возвращает EMassFragmentPresence::Optional
1271   Ветка EQueryAccessType::ReadWrite
1272     Возвращает EMassFragmentPresence::All
1273   Ветка default
1274     Вызывает checkf(false, TEXT("Invalid query access type: %i."), static_cast<uint32>(AccessType))
1275     Возвращает EMassFragmentPresence::MAX
```

<a id="sym-234187"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1279 · function

```
EMassFragmentPresence UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType(FQueryDescription::EOperatorType OperatorType)
```

AST · строки 1279–1298

```
1281 Объявляет — EMassFragmentPresence Presence;
1282 Выбор ветви — switch (OperatorType)
1284   Ветка FQueryDescription::EOperatorType::SimpleAll
1285     Записывает в Presence значение EMassFragmentPresence::All
1286     Выходит из ближайшего цикла или switch — break;
1287   Ветка FQueryDescription::EOperatorType::SimpleAny
1288     Записывает в Presence значение EMassFragmentPresence::Any
1289     Выходит из ближайшего цикла или switch — break;
1290   Ветка FQueryDescription::EOperatorType::SimpleNone
1291     Записывает в Presence значение EMassFragmentPresence::None
1292     Выходит из ближайшего цикла или switch — break;
1293   Ветка default
1294     Записывает в Presence значение EMassFragmentPresence::Any
1295     Вызывает ensureAlwaysMsgf(false, TEXT("OperatorType '%d' cannot be converted to native type"), static_cast<int32>(OperatorType))
1297 Возвращает Presence
```

<a id="sym-234188"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterPreambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1300 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::RegisterPreambleQuery(EQueryTickPhase Phase,Handle Query)
```

AST · строки 1300–1303

```
1302 Вызывает PhasePreparationQueries[static_cast<QueryTickPhaseType>(Phase)].Add(Query)
```

<a id="sym-234189"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterPostambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1305 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::RegisterPostambleQuery(EQueryTickPhase Phase,Handle Query)
```

AST · строки 1305–1308

```
1307 Вызывает PhaseFinalizationQueries[static_cast<QueryTickPhaseType>(Phase)].Add(Query)
```

<a id="sym-234190"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPreambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1310 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPreambleQuery(EQueryTickPhase Phase,Handle Query)
```

AST · строки 1310–1317

```
1312 Объявляет — int32 Index;
1313 Если (PhasePreparationQueries[static_cast<QueryTickPhaseType>(Phase)].Find(Query, Index))
1315   Вызывает PhasePreparationQueries[static_cast<QueryTickPhaseType>(Phase)].RemoveAt(Index)
```

<a id="sym-234191"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPostambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1319 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPostambleQuery(EQueryTickPhase Phase,Handle Query)
```

AST · строки 1319–1326

```
1321 Объявляет — int32 Index;
1322 Если (PhaseFinalizationQueries[static_cast<QueryTickPhaseType>(Phase)].Find(Query, Index))
1324   Вызывает PhaseFinalizationQueries[static_cast<QueryTickPhaseType>(Phase)].RemoveAt(Index)
```

<a id="sym-234192"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreOrPostAmbleQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1328 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreOrPostAmbleQueries(FMassEntityManager & EntityManager,FEnvironment & Environment,EQueryTickPhase Phase,float DeltaTime,TArray<Handle> & QueryHandles)
```

AST · строки 1328–1341

```
1332 Если (!QueryHandles.IsEmpty())
1334   Объявляет — FPhasePreOrPostAmbleExecutor Executor(EntityManager, DeltaTime);
1335   Перебор — for (Handle Query : QueryHandles)
1337     Объявляет — FExtendedQuery& QueryData = Queries.Get(Query);
1338     Вызывает Executor.ExecuteQuery(QueryData.Description, *this, Environment, QueryData.NativeQuery, QueryData.Description.Callback.Function)
```

<a id="sym-234193"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQueryData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1343 · function

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQueryData(Handle Query,FExtendedQuery & QueryData,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

AST · строки 1343–1385

```
1345 Если (!QueryData.Description.Callback.ActivationName.IsNone())
1347   Вызывает ActivatableMapping.RemoveSingle(QueryData.Description.Callback.ActivationName, Query)
1348   Вызывает ActiveActivatables.RemoveSingleSwap(Query)
1349   Вызывает PendingActivatables.RemoveSingleSwap(Query)
1352 Если (QueryData.Processor)
1354   Если (QueryData.Processor->IsA<UTypedElementQueryProcessorCallbackAdapterProcessorBase>())
1356     Вызывает PhaseManager.UnregisterDynamicProcessor(*QueryData.Processor)
1358   Иначе
1358     Если (QueryData.Processor->IsA<UTypedElementQueryObserverCallbackAdapterProcessorBase>())
1360       Объявляет — UTypedElementQueryObserverCallbackAdapterProcessorBase* Observer = static_cast<UTypedElementQueryObserverCallbackAdapterProcessorBase*>(QueryData.Processor.Get());
1362       Если (ensure(Observer))
1364         Вызывает EntityManager.GetObserverManager().RemoveObserverInstance(Observer->GetObservedType(), Observer->GetObservedOperations(), Observer)
1367     Иначе
1369       Вызывает checkf(false, TEXT("Query processor %s is of unsupported type %s."), *QueryData.Description.Callback.Name.ToString(), *QueryData.Processor->GetSparseClassDataStruct()->GetName())
1373 Иначе
1373   Если (QueryData.Description.Callback.Type == EQueryCallbackType::PhasePreparation)
1375     Вызывает UnregisterPreambleQuery(QueryData.Description.Callback.Phase, Query)
1377   Иначе
1377     Если (QueryData.Description.Callback.Type == EQueryCallbackType::PhaseFinalization)
1379       Вызывает UnregisterPostambleQuery(QueryData.Description.Callback.Phase, Query)
1381     Иначе
1383       Вызывает QueryData.NativeQuery.Clear()
```

<a id="sym-234194"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1387 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility(const FQueryDescription & QueryDescription,const Queries::TQueryFunction<void> QueryCallback) const
```

AST · строки 1387–1407

```
1389 Перебор — for (const UScriptStruct* Column : QueryCallback.ConstColumnTypes)
1391   Если (int32 Index = QueryDescription.SelectionTypes.Find(Column); Index == INDEX_NONE || QueryDescription.SelectionAccessTypes[Index] == EQueryAccessType::OptionalReadOnly)
1394     Возвращает false
1398 Перебор — for (const UScriptStruct* Column : QueryCallback.MutableColumnTypes)
1400   Если (int32 Index = QueryDescription.SelectionTypes.Find(Column); Index == INDEX_NONE || QueryDescription.SelectionAccessTypes[Index] != EQueryAccessType::ReadWrite)
1403     Возвращает false
1406 Возвращает true
```

<a id="sym-234195"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.cpp, строка 1409 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility(const FQueryDescription & QueryDescription,const Queries::TConstQueryFunction<void> QueryCallback) const
```

AST · строки 1409–1420

```
1411 Перебор — for (const UScriptStruct* Column : QueryCallback.ConstColumnTypes)
1413   Если (int32 Index = QueryDescription.SelectionTypes.Find(Column); Index == INDEX_NONE || QueryDescription.SelectionAccessTypes[Index] == EQueryAccessType::OptionalReadOnly)
1416     Возвращает false
1419 Возвращает true
```

<a id="sym-234196"></a>

## UE::Editor::DataStorage::FExtendedQuery::GetQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 29 · function

```
FMassEntityQuery * UE::Editor::DataStorage::FExtendedQuery::GetQuery()
```

AST · строки 29–39

```
31 Если (Processor)
33   Возвращает QueryReference
35 Иначе
37   Возвращает &NativeQuery
```

<a id="sym-234197"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::FExtendedQueryStore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 54 · prototype

```
UE::Editor::DataStorage::FExtendedQueryStore::FExtendedQueryStore(FDynamicColumnGenerator & InDynamicColumnGenerator)
```

[Разбор связанной реализации](symbols-0235.md#sym-234137)

<a id="sym-234198"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 62 · prototype

```
Handle UE::Editor::DataStorage::FExtendedQueryStore::RegisterQuery(FQueryDescription Query,FEnvironment & Environment,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

[Разбор связанной реализации](symbols-0235.md#sym-234138)

Комментарий исходника

```
Adds a new query to the store and initializes the query with the provided arguments.
```

<a id="sym-234199"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 68 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQuery(Handle Query,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

[Разбор связанной реализации](symbols-0235.md#sym-234139)

Комментарий исходника

```
Removes the query at the given handle if still alive and otherwise does nothing.
```

<a id="sym-234200"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Clear

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 71 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::Clear(FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

[Разбор связанной реализации](symbols-0235.md#sym-234140)

Комментарий исходника

```
Removes all data in the query store.
```

<a id="sym-234201"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 74 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::RegisterTickGroup(FName GroupName,EQueryTickPhase Phase,FName BeforeGroup,FName AfterGroup,EExecutionMode ExecutionMode)
```

[Разбор связанной реализации](symbols-0235.md#sym-234142)

Комментарий исходника

```
Register the defaults for a tick group. These will be applied on top of any settings provided with a query registration.
```

<a id="sym-234202"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 77 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterTickGroup(FName GroupName,EQueryTickPhase Phase)
```

[Разбор связанной реализации](symbols-0235.md#sym-234143)

Комментарий исходника

```
Removes a previously registered set of tick group defaults.
```

<a id="sym-234203"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 85 · prototype

```
FExtendedQuery * UE::Editor::DataStorage::FExtendedQueryStore::Get(Handle Entry)
```

[Разбор связанной реализации](symbols-0235.md#sym-234144)

Комментарий исходника

```
Retrieves the query at the provided handle, if still alive or otherwise returns a nullptr.
```

<a id="sym-234204"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetMutable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 87 · prototype

```
FExtendedQuery * UE::Editor::DataStorage::FExtendedQueryStore::GetMutable(Handle Entry)
```

[Разбор связанной реализации](symbols-0235.md#sym-234145)

Комментарий исходника

```
Retrieves the query at the provided handle, if still alive or otherwise returns a nullptr.
```

<a id="sym-234205"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::Get

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 89 · prototype

```
const FExtendedQuery * UE::Editor::DataStorage::FExtendedQueryStore::Get(Handle Entry) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234146)

Комментарий исходника

```
Retrieves the query at the provided handle, if still alive or otherwise returns a nullptr.
```

<a id="sym-234206"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetChecked

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 92 · prototype

```
FExtendedQuery & UE::Editor::DataStorage::FExtendedQueryStore::GetChecked(Handle Entry)
```

[Разбор связанной реализации](symbols-0235.md#sym-234147)

Комментарий исходника

```
Retrieves the query at the provided handle, if still alive. It's up to the caller to guarantee the query is still alive.
```

<a id="sym-234207"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetMutableChecked

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 94 · prototype

```
FExtendedQuery & UE::Editor::DataStorage::FExtendedQueryStore::GetMutableChecked(Handle Entry)
```

[Разбор связанной реализации](symbols-0235.md#sym-234148)

Комментарий исходника

```
Retrieves the query at the provided handle, if still alive. It's up to the caller to guarantee the query is still alive.
```

<a id="sym-234208"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetChecked

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 96 · prototype

```
const FExtendedQuery & UE::Editor::DataStorage::FExtendedQueryStore::GetChecked(Handle Entry) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234149)

Комментарий исходника

```
Retrieves the query at the provided handle, if still alive. It's up to the caller to guarantee the query is still alive.
```

<a id="sym-234209"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetQueryDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 99 · prototype

```
const FQueryDescription & UE::Editor::DataStorage::FExtendedQueryStore::GetQueryDescription(Handle Query) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234150)

Комментарий исходника

```
Gets the original description used to create an extended query or an empty default if the provided query isn't alive.
```

<a id="sym-234210"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::CalculateQueryTablesTopologyHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 105 · prototype

```
uint64 UE::Editor::DataStorage::FExtendedQueryStore::CalculateQueryTablesTopologyHash(Handle Query) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234151)

Комментарий исходника

```
Calculates a hash based on the topology revision id of the tables associated with the provided query. If this value changes
it indicates that one or more tables has new rows added, had rows removed and/or rows have been reordered.
```

<a id="sym-234211"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::IsAlive

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 108 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::IsAlive(Handle Entry) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234152)

Комментарий исходника

```
Checks to see if a query is still available or has been removed.
```

<a id="sym-234212"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ListAliveEntries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 111 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::ListAliveEntries(const ListAliveEntriesConstCallback & Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234153)

Комментарий исходника

```
Calls the provided callback for each query that's available.
```

<a id="sym-234213"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UpdateActivatableQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 119 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::UpdateActivatableQueries()
```

[Разбор связанной реализации](symbols-0235.md#sym-234154)

Комментарий исходника

```
Update the active activatable queries. In practice this means decrementing any active queries that automatically decrement.
```

<a id="sym-234214"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 121 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::ActivateQueries(FName ActivationName)
```

[Разбор связанной реализации](symbols-0235.md#sym-234155)

Комментарий исходника

```
Triggers a query to run for a single update cycle.
```

<a id="sym-234215"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 128 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,Handle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234156)

<a id="sym-234216"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 129 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,Handle Query,EDirectQueryExecutionFlags DirectExecutionFlags,DirectQueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234159)

<a id="sym-234217"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 135 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,Handle Query,ERunQueryFlags Flags,const Queries::TQueryFunction<void> & Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234160)

<a id="sym-234218"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 141 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,Handle Query,ERunQueryFlags Flags,const Queries::TConstQueryFunction<void> & Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234161)

<a id="sym-234219"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 147 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext & ParentContext,Handle Query,SubqueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234162)

<a id="sym-234220"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 153 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQuery(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext & ParentContext,Handle Query,RowHandle Row,SubqueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234163)

<a id="sym-234221"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreambleQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 160 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreambleQueries(FMassEntityManager & EntityManager,FEnvironment & Environment,EQueryTickPhase Phase,float DeltaTime)
```

[Разбор связанной реализации](symbols-0235.md#sym-234164)

<a id="sym-234222"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePostambleQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 165 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePostambleQueries(FMassEntityManager & EntityManager,FEnvironment & Environment,EQueryTickPhase Phase,float DeltaTime)
```

[Разбор связанной реализации](symbols-0235.md#sym-234165)

<a id="sym-234223"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::NotifyNewDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 171 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::NotifyNewDynamicColumn(const FDynamicColumnGeneratorInfo & GeneratedColumnInfo)
```

[Разбор связанной реализации](symbols-0235.md#sym-234166)

<a id="sym-234224"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::DebugPrintQueryCallbacks

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 173 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::DebugPrintQueryCallbacks(FOutputDevice & Output) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234168)

<a id="sym-234225"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::GetTypeHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 184 · function

```
uint32 UE::Editor::DataStorage::FExtendedQueryStore::GetTypeHash(const FTickGroupId & Id)
```

AST · строки 184–184

```
184 Возвращает HashCombine(GetTypeHash(Id.Name), GetTypeHash(Id.Phase))
```

<a id="sym-234226"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::operator ==

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 185 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::operator ==(const FTickGroupId & Lhs,const FTickGroupId & Rhs)
```

AST · строки 185–185

```
185 Возвращает Lhs.Phase == Rhs.Phase && Lhs.Name == Rhs.Name
```

<a id="sym-234227"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::operator !=

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 186 · function

```
bool UE::Editor::DataStorage::FExtendedQueryStore::operator !=(const FTickGroupId & Lhs,const FTickGroupId & Rhs)
```

AST · строки 186–186

```
186 Возвращает Lhs.Phase != Rhs.Phase || Lhs.Name != Rhs.Name
```

<a id="sym-234228"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 197 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext * ParentContext,Handle Query,ExecutionFlagsType ExecutionFlags,CallbackReference Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234157)

<a id="sym-234229"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 204 · prototype

```
FQueryResult UE::Editor::DataStorage::FExtendedQueryStore::RunQueryCallbackCommon(FMassEntityManager & EntityManager,FEnvironment & Environment,FMassExecutionContext * ParentContext,Handle Query,ERunQueryFlags ExecutionFlags,const Queries::TConstQueryFunction<void> & Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234158)

<a id="sym-234230"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupNativeQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 212 · prototype

```
FMassEntityQuery & UE::Editor::DataStorage::FExtendedQueryStore::SetupNativeQuery(FQueryDescription & Query,FExtendedQuery & StoredQuery,FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234174)

<a id="sym-234231"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 213 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupDynamicColumns(FQueryDescription & Query,FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234170)

<a id="sym-234232"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupHierarchyDependencies

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 214 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupHierarchyDependencies(FQueryDescription & Query,FEnvironment & Environment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234173)

<a id="sym-234233"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupSelectedColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 215 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupSelectedColumns(FQueryDescription & Query,FMassEntityQuery & NativeQuery)
```

[Разбор связанной реализации](symbols-0235.md#sym-234175)

<a id="sym-234234"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupConditions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 216 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupConditions(FQueryDescription & Query,FEnvironment & Environment,FMassEntityQuery & NativeQuery)
```

[Разбор связанной реализации](symbols-0235.md#sym-234176)

<a id="sym-234235"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 217 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupChunkFilters(Handle QueryHandle,FQueryDescription & Query,FEnvironment & Environment,FMassEntityQuery & NativeQuery)
```

[Разбор связанной реализации](symbols-0235.md#sym-234178)

<a id="sym-234236"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupDependencies

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 218 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupDependencies(FQueryDescription & Query,FMassEntityQuery & NativeQuery)
```

[Разбор связанной реализации](symbols-0235.md#sym-234181)

<a id="sym-234237"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupTickGroupDefaults

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 219 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupTickGroupDefaults(FQueryDescription & Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234182)

<a id="sym-234238"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupProcessors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 220 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupProcessors(Handle QueryHandle,FExtendedQuery & StoredQuery,FEnvironment & Environment,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

[Разбор связанной реализации](symbols-0235.md#sym-234183)

<a id="sym-234239"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::SetupActivatable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 222 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::SetupActivatable(Handle QueryHandle,FExtendedQuery & StoredQuery)
```

[Разбор связанной реализации](symbols-0235.md#sym-234184)

<a id="sym-234240"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativeAccessType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 224 · prototype

```
EMassFragmentAccess UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativeAccessType(EQueryAccessType AccessType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234185)

<a id="sym-234241"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 225 · prototype

```
EMassFragmentPresence UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType(EQueryAccessType AccessType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234186)

<a id="sym-234242"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 226 · prototype

```
EMassFragmentPresence UE::Editor::DataStorage::FExtendedQueryStore::ConvertToNativePresenceType(FQueryDescription::EOperatorType OperatorType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234187)

<a id="sym-234243"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterPreambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 228 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::RegisterPreambleQuery(EQueryTickPhase Phase,Handle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234188)

<a id="sym-234244"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RegisterPostambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 229 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::RegisterPostambleQuery(EQueryTickPhase Phase,Handle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234189)

<a id="sym-234245"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPreambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 230 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPreambleQuery(EQueryTickPhase Phase,Handle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234190)

<a id="sym-234246"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPostambleQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 231 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterPostambleQuery(EQueryTickPhase Phase,Handle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234191)

<a id="sym-234247"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreOrPostAmbleQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 232 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::RunPhasePreOrPostAmbleQueries(FMassEntityManager & EntityManager,FEnvironment & Environment,EQueryTickPhase Phase,float DeltaTime,TArray<Handle> & QueryHandles)
```

[Разбор связанной реализации](symbols-0235.md#sym-234192)

<a id="sym-234248"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQueryData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 235 · prototype

```
void UE::Editor::DataStorage::FExtendedQueryStore::UnregisterQueryData(Handle Query,FExtendedQuery & QueryData,FMassEntityManager & EntityManager,FMassProcessingPhaseManager & PhaseManager)
```

[Разбор связанной реализации](symbols-0235.md#sym-234193)

<a id="sym-234249"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 237 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility(const FQueryDescription & QueryDescription,const Queries::TQueryFunction<void> QueryCallback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234194)

<a id="sym-234250"></a>

## UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementExtendedQueryStore.h, строка 238 · prototype

```
bool UE::Editor::DataStorage::FExtendedQueryStore::CheckCompatibility(const FQueryDescription & QueryDescription,const Queries::TConstQueryFunction<void> QueryCallback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234195)

<a id="sym-234251"></a>

## UTypedElementHiearchyQueriesFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementHierarchyQueries.cpp, строка 10 · function

```
void UTypedElementHiearchyQueriesFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 10–28

```
12 Объявляет — using namespace UE::Editor::DataStorage::Queries;
14 Вызывает DataStorage.RegisterQuery( Select( TEXT("Resolve hierarchy rows"), FProcessor(EQueryTickPhase::PrePhysics, DataStorage.GetQueryTickGroupName(EQueryTickGroups::Default)), [](IQueryContext& Context, RowHandle Row, const FUnresolvedTableRowParentColumn& UnresolvedParent) { RowHandle ParentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, UnresolvedParent.ParentIdKey); if (Context.IsRowAvailable(ParentRow)) { Context.RemoveColumns<FUnresolvedTableRowParentColumn>(Row); Context.AddColumn(Row, FTableRowParentColumn{ .Parent = ParentRow }); } }) .Compile())
```

<a id="sym-234252"></a>

## UTypedElementHiearchyQueriesFactory::RegisterQueries::__anon6cd9d5350102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementHierarchyQueries.cpp, строка 19 · function

```
UTypedElementHiearchyQueriesFactory::RegisterQueries::__anon6cd9d5350102(IQueryContext& Context, RowHandle Row, const FUnresolvedTableRowParentColumn& UnresolvedParent)
```

Лямбда AST · строки 19–26

```
18 Захват лямбды — []
20 Объявляет — RowHandle ParentRow = Context.LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, UnresolvedParent.ParentIdKey);
21 Если (Context.IsRowAvailable(ParentRow))
23   Вызывает Context.RemoveColumns<FUnresolvedTableRowParentColumn>(Row)
24   Вызывает Context.AddColumn(Row, FTableRowParentColumn{ .Parent = ParentRow })
```

<a id="sym-234253"></a>

## UTypedElementHiearchyQueriesFactory::~UTypedElementHiearchyQueriesFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementHierarchyQueries.h, строка 19 · prototype

```
UTypedElementHiearchyQueriesFactory::~UTypedElementHiearchyQueriesFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234254"></a>

## UTypedElementHiearchyQueriesFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementHierarchyQueries.h, строка 21 · prototype

```
void UTypedElementHiearchyQueriesFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0235.md#sym-234251)

<a id="sym-234255"></a>

## UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementMiscQueries.cpp, строка 10 · function

```
void UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

AST · строки 10–39

```
12 Объявляет — using namespace UE::Editor::DataStorage::Queries;
14 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove 'sync to world' tag"), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns<FTypedElementSyncBackToWorldTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount())); } ) .Where() .All<FTypedElementSyncBackToWorldTag>() .Compile())
27 Вызывает DataStorage.RegisterQuery( Select( TEXT("Remove 'sync from world' tag"), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns<FTypedElementSyncFromWorldTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount())); } ) .Where() .All<FTypedElementSyncFromWorldTag>() .Compile())
```

<a id="sym-234256"></a>

## UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries::__anon66574a420102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementMiscQueries.cpp, строка 19 · function

```
UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries::__anon66574a420102(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 19–21

```
18 Захват лямбды — []
20 Вызывает Context.RemoveColumns<FTypedElementSyncBackToWorldTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()))
```

<a id="sym-234257"></a>

## UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries::__anon66574a420202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementMiscQueries.cpp, строка 32 · function

```
UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries::__anon66574a420202(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — []
33 Вызывает Context.RemoveColumns<FTypedElementSyncFromWorldTag>(TConstArrayView<RowHandle>(Rows, Context.GetRowCount()))
```

<a id="sym-234258"></a>

## UTypedElementRemoveSyncToWorldTagFactory::~UTypedElementRemoveSyncToWorldTagFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementMiscQueries.h, строка 19 · prototype

```
UTypedElementRemoveSyncToWorldTagFactory::~UTypedElementRemoveSyncToWorldTagFactory()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234259"></a>

## UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Queries/TypedElementMiscQueries.h, строка 21 · prototype

```
void UTypedElementRemoveSyncToWorldTagFactory::RegisterQueries(UE::Editor::DataStorage::ICoreProvider & DataStorage)
```

[Разбор связанной реализации](symbols-0235.md#sym-234255)

<a id="sym-234260"></a>

## UE::Editor::DataStorage::IsIntervalDescendant

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 40 · function

```
bool UE::Editor::DataStorage::IsIntervalDescendant(int64 TestLeft,int64 TestRight,int64 AncestorLeft,int64 AncestorRight)
```

AST · строки 40–43

```
42 Возвращает AncestorLeft < TestLeft && TestRight < AncestorRight
```

<a id="sym-234261"></a>

## UE::Editor::DataStorage::CalculateDescendantInterval

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 45 · function

```
FIntervalResult UE::Editor::DataStorage::CalculateDescendantInterval(int64 AncestorLeft,int64 AncestorRight,int64 ExistingSiblingRight,int64 InitialGap)
```

AST · строки 45–78

```
51 Объявляет — FIntervalResult Result;
53 Объявляет — const int64 AvailableStart = ExistingSiblingRight + 1;
54 Объявляет — const int64 AvailableEnd = AncestorRight - 1;
55 Объявляет — const int64 AvailableSpace = AvailableEnd - AvailableStart;
57 Если (AvailableSpace < MinimumIntervalGap * 2 + 1)
59   Записывает в Result.bNeedsRebalance значение true
60   Записывает в Result.Left значение AvailableStart
61   Записывает в Result.Right значение AvailableStart + 1
62   Возвращает Result
66 Объявляет — const int64 DesiredGap = FMath::Min(InitialGap, AvailableSpace / 3);
67 Записывает в Result.Left значение AvailableStart + DesiredGap
68 Записывает в Result.Right значение Result.Left + DesiredGap
70 Если (Result.Right >= AvailableEnd)
72   Записывает в Result.bNeedsRebalance значение true
73   Записывает в Result.Left значение AvailableStart + 1
74   Записывает в Result.Right значение AvailableEnd - 1
77 Возвращает Result
```

<a id="sym-234262"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::RegisterRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 85 · function

```
RelationTypeHandle UE::Editor::DataStorage::FTedsRelationAdapter::RegisterRelationType(FMassEntityManager & EntityManager,FTableManager & TableManager,const FRelationRegistrationParams & Params)
```

AST · строки 85–170

```
90 Если (const RelationTypeHandle* ExistingHandle = NameToHandle.Find(Params.Name))
92   Возвращает *ExistingHandle
97 Объявляет — const FName TagName = FName(*FString::Printf(TEXT("TedsRelation_%s"), *Params.Name.ToString()));
99 Объявляет — UScriptStruct* NewRelationTag = NewObject<UScriptStruct>(GetTransientPackage(), TagName);
100 Вызывает NewRelationTag->AddToRoot()
101 Вызывает NewRelationTag->SetSuperStruct(FMassRelation::StaticStruct())
102 Вызывает NewRelationTag->Bind()
103 Вызывает NewRelationTag->PrepareCppStructOps()
104 Вызывает NewRelationTag->StaticLink(true)
106 Объявляет — UE::Mass::Relations::FRelationTypeTraits MassTraits(NewRelationTag);
107 Записывает в MassTraits.RelationName значение Params.Name
108 Записывает в MassTraits.bHierarchical значение (Params.Traits.HierarchyMode != EHierarchyMode::Disabled)
110 Объявляет — auto MapRoleTraits = [](const FTedsRelationRoleTraits& TedsRole) -> UE::Mass::Relations::FRoleTraits { UE::Mass::Relations::FRoleTraits MassRole; MassRole.bExclusive = TedsRole.bExclusive; // Mass's observer infrastructure and RoleMap (used by GetRelationSubjects/Objects, // GatherHierarchy, etc.) require RequiresExternalMapping = Yes. Without it, // observers crash when accessing the RoleMap. Setting Element = nullptr avoids // adding tags to participants but the RoleMap is still maintained. MassRole.Element = nullptr; MassRole.RequiresExternalMapping = UE::Mass::Relations::EExternalMappingRequired::Yes; switch (TedsRole.DestructionPolicy) { case FTedsRelationRoleTraits::EDestructionPolicy::CleanUp: MassRole.DestructionPolicy = UE::Mass::Relations::ERemovalPolicy::CleanUp; break; case FTedsRelationRoleTraits::EDestructionPolicy::Cascade: MassRole.DestructionPolicy = UE::Mass::Relations::ERemovalPolicy::Destroy; break; case FTedsRelationRoleTraits::EDestructionPolicy::Orphan: // Orphan uses Custom policy; TEDS handles the observer MassRole.DestructionPolicy = UE::Mass::Relations::ERemovalPolicy::Custom; break; } return MassRole; };
139 Записывает в MassTraits.RoleTraits[static_cast<uint8>(UE::Mass::Relations::ERelationRole::Subject)] значение MapRoleTraits(Params.Traits.Subject)
141 Записывает в MassTraits.RoleTraits[static_cast<uint8>(UE::Mass::Relations::ERelationRole::Object)] значение MapRoleTraits(Params.Traits.Object)
146 Объявляет — UE::Mass::FTypeHandle MassHandle = EntityManager.GetTypeManager().RegisterType(MoveTemp(MassTraits));
148 Объявляет — const RelationTypeHandle TedsHandle = static_cast<RelationTypeHandle>(RegisteredTypes.Num());
150 Объявляет — FRegisteredType& NewType = RegisteredTypes.AddDefaulted_GetRef();
151 Записывает в NewType.Name значение Params.Name
152 Записывает в NewType.TedsTraits значение Params.Traits
153 Записывает в NewType.MassHandle значение MassHandle
154 Вызывает NewType.DynamicRelationTag.Reset(NewRelationTag)
159 Объявляет — const FName RelationTableName = FName(*FString::Printf(TEXT("TedsRelation_%s"), *Params.Name.ToString()));
160 Объявляет — const UScriptStruct* RelationTag = NewRelationTag;
162 Объявляет — FTableRegistrationOptions Options;
163 Записывает в Options.SourceTable значение TableManager.Find(TEXT("TEDSRelations"))
164 Вызывает ensureMsgf(Options.SourceTable != InvalidTableHandle, TEXT("RegisterRelationType: 'TEDSRelations' base table not found"))
165 Вызывает TableManager.Register({&RelationTag, 1}, RelationTableName, Options)
168 Вызывает NameToHandle.Add(Params.Name, TedsHandle)
169 Возвращает TedsHandle
```

<a id="sym-234263"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::RegisterRelationType::__anonefca6b080102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 111 · function

```
UE::Mass::Relations::FRoleTraits UE::Editor::DataStorage::FTedsRelationAdapter::RegisterRelationType::__anonefca6b080102(const FTedsRelationRoleTraits& TedsRole)
```

Лямбда AST · строки 111–137

```
110 Захват лямбды — []
112 Объявляет — UE::Mass::Relations::FRoleTraits MassRole;
113 Записывает в MassRole.bExclusive значение TedsRole.bExclusive
119 Записывает в MassRole.Element значение nullptr
120 Записывает в MassRole.RequiresExternalMapping значение UE::Mass::Relations::EExternalMappingRequired::Yes
122 Выбор ветви — switch (TedsRole.DestructionPolicy)
124   Ветка FTedsRelationRoleTraits::EDestructionPolicy::CleanUp
125     Записывает в MassRole.DestructionPolicy значение UE::Mass::Relations::ERemovalPolicy::CleanUp
126     Выходит из ближайшего цикла или switch — break;
127   Ветка FTedsRelationRoleTraits::EDestructionPolicy::Cascade
128     Записывает в MassRole.DestructionPolicy значение UE::Mass::Relations::ERemovalPolicy::Destroy
129     Выходит из ближайшего цикла или switch — break;
130   Ветка FTedsRelationRoleTraits::EDestructionPolicy::Orphan
132     Записывает в MassRole.DestructionPolicy значение UE::Mass::Relations::ERemovalPolicy::Custom
133     Выходит из ближайшего цикла или switch — break;
136 Возвращает MassRole
```

<a id="sym-234264"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::FindRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 172 · function

```
RelationTypeHandle UE::Editor::DataStorage::FTedsRelationAdapter::FindRelationType(const FName & Name) const
```

AST · строки 172–179

```
174 Если (const RelationTypeHandle* Handle = NameToHandle.Find(Name))
176   Возвращает *Handle
178 Возвращает InvalidRelationTypeHandle
```

<a id="sym-234265"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::IsValidRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 181 · function

```
bool UE::Editor::DataStorage::FTedsRelationAdapter::IsValidRelationType(RelationTypeHandle Type) const
```

AST · строки 181–185

```
183 Возвращает Type != InvalidRelationTypeHandle && static_cast<int32>(Type) < RegisteredTypes.Num()
```

<a id="sym-234266"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetTraits

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 187 · function

```
const FTedsRelationTraits * UE::Editor::DataStorage::FTedsRelationAdapter::GetTraits(RelationTypeHandle Type) const
```

AST · строки 187–194

```
189 Если (!IsValidRelationType(Type))
191   Возвращает nullptr
193 Возвращает &RegisteredTypes[static_cast<int32>(Type)].TedsTraits
```

<a id="sym-234267"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetMassHandle

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 196 · function

```
UE::Mass::FTypeHandle UE::Editor::DataStorage::FTedsRelationAdapter::GetMassHandle(RelationTypeHandle TedsHandle) const
```

AST · строки 196–203

```
198 Если (!IsValidRelationType(TedsHandle))
200   Возвращает UE::Mass::FTypeHandle()
202 Возвращает RegisteredTypes[static_cast<int32>(TedsHandle)].MassHandle
```

<a id="sym-234268"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetSubjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 205 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationAdapter::GetSubjectChangedColumn(RelationTypeHandle Type) const
```

AST · строки 205–212

```
207 Если (!IsValidRelationType(Type))
209   Возвращает nullptr
211 Возвращает RegisteredTypes[static_cast<int32>(Type)].SubjectChangedColumn
```

<a id="sym-234269"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetObjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 214 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationAdapter::GetObjectChangedColumn(RelationTypeHandle Type) const
```

AST · строки 214–221

```
216 Если (!IsValidRelationType(Type))
218   Возвращает nullptr
220 Возвращает RegisteredTypes[static_cast<int32>(Type)].ObjectChangedColumn
```

<a id="sym-234270"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::SetChangedColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 223 · function

```
void UE::Editor::DataStorage::FTedsRelationAdapter::SetChangedColumns(RelationTypeHandle Type,const UScriptStruct * SubjectChanged,const UScriptStruct * ObjectChanged)
```

AST · строки 223–232

```
225 Если (!IsValidRelationType(Type))
227   Завершает вызов без значения
229 Объявляет — FRegisteredType& Entry = RegisteredTypes[static_cast<int32>(Type)];
230 Записывает в Entry.SubjectChangedColumn значение SubjectChanged
231 Записывает в Entry.ObjectChangedColumn значение ObjectChanged
```

<a id="sym-234271"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetTypeName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 234 · function

```
FName UE::Editor::DataStorage::FTedsRelationAdapter::GetTypeName(RelationTypeHandle Type) const
```

AST · строки 234–241

```
236 Если (!IsValidRelationType(Type))
238   Возвращает NAME_None
240 Возвращает RegisteredTypes[static_cast<int32>(Type)].Name
```

<a id="sym-234272"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::IsHierarchical

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 243 · function

```
bool UE::Editor::DataStorage::FTedsRelationAdapter::IsHierarchical(RelationTypeHandle Type) const
```

AST · строки 243–250

```
245 Если (!IsValidRelationType(Type))
247   Возвращает false
249 Возвращает RegisteredTypes[static_cast<int32>(Type)].TedsTraits.HierarchyMode != EHierarchyMode::Disabled
```

<a id="sym-234273"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetRelationTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 253 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationAdapter::GetRelationTag(RelationTypeHandle Type) const
```

AST · строки 253–260

```
255 Если (!IsValidRelationType(Type))
257   Возвращает nullptr
259 Возвращает RegisteredTypes[static_cast<int32>(Type)].DynamicRelationTag.Get()
```

<a id="sym-234274"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::HasMassRelationData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 262 · function

```
bool UE::Editor::DataStorage::FTedsRelationAdapter::HasMassRelationData(RelationTypeHandle Type) const
```

AST · строки 262–269

```
264 Если (!IsValidRelationType(Type))
266   Возвращает false
268 Возвращает RegisteredTypes[static_cast<int32>(Type)].bHasMassRelationData
```

<a id="sym-234275"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::SetHasMassRelationData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 271 · function

```
void UE::Editor::DataStorage::FTedsRelationAdapter::SetHasMassRelationData(RelationTypeHandle Type)
```

AST · строки 271–277

```
273 Если (IsValidRelationType(Type))
275   Записывает в RegisteredTypes[static_cast<int32>(Type)].bHasMassRelationData значение true
```

<a id="sym-234276"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::ListTypes

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 279 · function

```
void UE::Editor::DataStorage::FTedsRelationAdapter::ListTypes(TFunctionRef<void (RelationTypeHandle,const FName &)> Callback) const
```

AST · строки 279–285

```
281 Цикл — for (int32 Index = 0; Index < RegisteredTypes.Num(); ++Index)
283   Вызывает Callback(static_cast<RelationTypeHandle>(Index), RegisteredTypes[Index].Name)
```

<a id="sym-234277"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RegisterHierarchyMode

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 291 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RegisterHierarchyMode(RelationTypeHandle Type,EHierarchyMode Mode,int64 InitialGap)
```

AST · строки 291–298

```
293 Вызывает TypeSettings.Add(Type, { Mode, InitialGap })
294 Если (Mode == EHierarchyMode::IntervalEncoded)
296   Вызывает TypeVersions.Add(Type, 1u)
```

<a id="sym-234278"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::FindRelationRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 300 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchicalRelationManager::FindRelationRow(RelationTypeHandle Type,RowHandle Subject) const
```

AST · строки 300–310

```
302 Если (const TMap<RowHandle, RowHandle>* TypeMap = SubjectToRelationRow.Find(Type))
304   Если (const RowHandle* FoundRelationRow = TypeMap->Find(Subject))
306     Возвращает *FoundRelationRow
309 Возвращает InvalidRowHandle
```

<a id="sym-234279"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadDepth

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 312 · function

```
int32 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadDepth(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle RelationRow) const
```

AST · строки 312–339

```
315 Объявляет — const FHierarchySettings* SettingsPtr = TypeSettings.Find(Type);
316 Если (!SettingsPtr)
318   Возвращает 0
320 Объявляет — const FHierarchySettings& Settings = *SettingsPtr;
321 Объявляет — const EHierarchyMode Mode = Settings.Mode;
322 Если (Mode == EHierarchyMode::IntervalEncoded)
324   Если (const auto* Metadata = static_cast<const FIntervalEncodedHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FIntervalEncodedHierarchyMetadata::StaticStruct())))
327     Возвращает Metadata->Depth
330 Иначе
332   Если (const auto* Metadata = static_cast<const FWalkOnlyHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FWalkOnlyHierarchyMetadata::StaticStruct())))
335     Возвращает Metadata->Depth
338 Возвращает 0
```

<a id="sym-234280"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadRoot

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 341 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadRoot(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle RelationRow) const
```

AST · строки 341–368

```
344 Объявляет — const FHierarchySettings* SettingsPtr = TypeSettings.Find(Type);
345 Если (!SettingsPtr)
347   Возвращает InvalidRowHandle
349 Объявляет — const FHierarchySettings& Settings = *SettingsPtr;
350 Объявляет — const EHierarchyMode Mode = Settings.Mode;
351 Если (Mode == EHierarchyMode::IntervalEncoded)
353   Если (const auto* Metadata = static_cast<const FIntervalEncodedHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FIntervalEncodedHierarchyMetadata::StaticStruct())))
356     Возвращает Metadata->Root
359 Иначе
361   Если (const auto* Metadata = static_cast<const FWalkOnlyHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FWalkOnlyHierarchyMetadata::StaticStruct())))
364     Возвращает Metadata->Root
367 Возвращает InvalidRowHandle
```

<a id="sym-234281"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadata

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 370 · function

```
const FIntervalEncodedHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadata(const ICoreProvider & Provider,RowHandle RelationRow) const
```

AST · строки 370–375

```
373 Возвращает static_cast<const FIntervalEncodedHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FIntervalEncodedHierarchyMetadata::StaticStruct()))
```

<a id="sym-234282"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadataMutable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 377 · function

```
FIntervalEncodedHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadataMutable(ICoreProvider & Provider,RowHandle RelationRow) const
```

AST · строки 377–382

```
380 Возвращает static_cast<FIntervalEncodedHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FIntervalEncodedHierarchyMetadata::StaticStruct()))
```

<a id="sym-234283"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadWalkOnlyMetadataMutable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 384 · function

```
FWalkOnlyHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadWalkOnlyMetadataMutable(ICoreProvider & Provider,RowHandle RelationRow) const
```

AST · строки 384–389

```
387 Возвращает static_cast<FWalkOnlyHierarchyMetadata*>( Provider.GetColumnData(RelationRow, FWalkOnlyHierarchyMetadata::StaticStruct()))
```

<a id="sym-234284"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::InitializeHierarchyMetadata

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 391 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::InitializeHierarchyMetadata(ICoreProvider & Provider,RelationTypeHandle Type,RowHandle RelationRow,RowHandle Subject,RowHandle Object)
```

AST · строки 391–507

```
400 Если (Subject == Object)
402   Вызывает ensureMsgf(false, TEXT("InitializeHierarchyMetadata: self-relation (Subject == Object) is not supported for hierarchical types."))
403   Завершает вызов без значения
406 Вызывает SubjectToRelationRow.FindOrAdd(Type).Add(Subject, RelationRow)
408 Объявляет — const FHierarchySettings* SettingsPtr = TypeSettings.Find(Type);
409 Если (!SettingsPtr)
411   Завершает вызов без значения
413 Объявляет — const EHierarchyMode Mode = SettingsPtr->Mode;
417 Объявляет — int32 AncestorDepth = 0;
418 Объявляет — RowHandle Root = Object;
420 Объявляет — const RowHandle AncestorRelationRow = FindRelationRow(Type, Object);
421 Если (AncestorRelationRow != InvalidRowHandle)
423   Записывает в AncestorDepth значение ReadDepth(Provider, Type, AncestorRelationRow)
424   Объявляет — RowHandle AncestorRoot = ReadRoot(Provider, Type, AncestorRelationRow);
425   Если (AncestorRoot != InvalidRowHandle)
427     Записывает в Root значение AncestorRoot
431 Если (Mode == EHierarchyMode::WalkOnly)
433   Объявляет — FWalkOnlyHierarchyMetadata* Metadata = ReadWalkOnlyMetadataMutable(Provider, RelationRow);
434   Если (!Metadata)
436     Завершает вызов без значения
438   Записывает в Metadata->Depth значение AncestorDepth + 1
439   Записывает в Metadata->Root значение Root
440   Завершает вызов без значения
444 Объявляет — FIntervalEncodedHierarchyMetadata* Metadata = ReadIntervalMetadataMutable(Provider, RelationRow);
445 Если (!Metadata)
447   Завершает вызов без значения
450 Записывает в Metadata->Depth значение AncestorDepth + 1
451 Записывает в Metadata->Root значение Root
453 Объявляет — int64 AncestorLeft = 0;
454 Объявляет — int64 AncestorRight = MaxInterval;
456 Если (AncestorRelationRow != InvalidRowHandle)
458   Если (const FIntervalEncodedHierarchyMetadata* AncestorIntervalMeta = ReadIntervalMetadata(Provider, AncestorRelationRow))
460     Записывает в AncestorLeft значение AncestorIntervalMeta->IntervalLeft
461     Записывает в AncestorRight значение AncestorIntervalMeta->IntervalRight
466 Объявляет — int64 MaxSiblingRight = AncestorLeft;
467 Вызывает Provider.ForEachRelationSubject(Type, Object, [&](RowHandle SiblingRow) { if (SiblingRow == Subject) { return; } const RowHandle SiblingRelationRow = FindRelationRow(Type, SiblingRow); if (SiblingRelationRow != InvalidRowHandle) { if (const FIntervalEncodedHierarchyMetadata* SiblingMetadata = ReadIntervalMetadata(Provider, SiblingRelationRow)) { MaxSiblingRight = FMath::Max(MaxSiblingRight, SiblingMetadata->IntervalRight); } } })
483 Объявляет — FIntervalResult Interval = CalculateDescendantInterval( AncestorLeft, AncestorRight, MaxSiblingRight, SettingsPtr->InitialGap);
486 Записывает в Metadata->IntervalLeft значение Interval.Left
487 Записывает в Metadata->IntervalRight значение Interval.Right
492 Если (Provider.HasRelationSubjects(Type, Subject))
494   Операция — ++TypeVersions.FindOrAdd(Type)
495   Вызывает MarkForRebalance(Type)
497 Записывает в Metadata->IntervalVersion значение TypeVersions.FindRef(Type)
499 Если (Interval.bNeedsRebalance)
504   Операция — ++TypeVersions.FindOrAdd(Type)
505   Вызывает MarkForRebalance(Type)
```

<a id="sym-234285"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::InitializeHierarchyMetadata::__anonefca6b080202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 468 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::InitializeHierarchyMetadata::__anonefca6b080202(RowHandle SiblingRow)
```

Лямбда AST · строки 468–481

```
467 Захват лямбды — [&]
469 Если (SiblingRow == Subject)
471   Завершает вызов без значения
473 Объявляет — const RowHandle SiblingRelationRow = FindRelationRow(Type, SiblingRow);
474 Если (SiblingRelationRow != InvalidRowHandle)
476   Если (const FIntervalEncodedHierarchyMetadata* SiblingMetadata = ReadIntervalMetadata(Provider, SiblingRelationRow))
478     Записывает в MaxSiblingRight значение FMath::Max(MaxSiblingRight, SiblingMetadata->IntervalRight)
```

<a id="sym-234286"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RemoveHierarchyMetadata

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 509 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RemoveHierarchyMetadata(RelationTypeHandle Type,RowHandle Subject)
```

AST · строки 509–515

```
511 Если (TMap<RowHandle, RowHandle>* TypeMap = SubjectToRelationRow.Find(Type))
513   Вызывает TypeMap->Remove(Subject)
```

<a id="sym-234287"></a>

## UE::Editor::DataStorage::TryIntervalDescendantCheck

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 527 · function

```
TOptional<bool> UE::Editor::DataStorage::TryIntervalDescendantCheck(RowHandle DescendantRelationRow,RowHandle AncestorRelationRow,EHierarchyMode Mode,uint32 CurrentTypeVersion,ReadMetadataFunctionType && ReadMetadataFunction)
```

AST · строки 527–583

```
534 Если (Mode != EHierarchyMode::IntervalEncoded)
538   Возвращает {}
541 Если (DescendantRelationRow == InvalidRowHandle)
543   Возвращает false
546 Объявляет — const FIntervalEncodedHierarchyMetadata* DescendantMetadata = ReadMetadataFunction(DescendantRelationRow);
547 Если (!DescendantMetadata)
549   Возвращает false
552 Объявляет — const FIntervalEncodedHierarchyMetadata* AncestorMetadata = (AncestorRelationRow != InvalidRowHandle) ? ReadMetadataFunction(AncestorRelationRow) : nullptr;
557 Если (AncestorRelationRow != InvalidRowHandle && !AncestorMetadata)
559   Возвращает false
564 Если (Mode == EHierarchyMode::IntervalEncoded && AncestorMetadata != nullptr)
566   Объявляет — const bool bDescendantValid = DescendantMetadata->IntervalLeft != 0 && DescendantMetadata->IntervalVersion == CurrentTypeVersion;
569   Объявляет — const bool bAncestorValid = AncestorMetadata->IntervalLeft != 0 && AncestorMetadata->IntervalVersion == CurrentTypeVersion;
573   Если (bDescendantValid && bAncestorValid)
575     Возвращает IsIntervalDescendant( DescendantMetadata->IntervalLeft, DescendantMetadata->IntervalRight, AncestorMetadata->IntervalLeft, AncestorMetadata->IntervalRight)
582 Возвращает {}
```

<a id="sym-234288"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 585 · function

```
bool UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Descendant,RowHandle Ancestor,bool bIncludeSelf) const
```

AST · строки 585–636

```
592 Если (Ancestor == InvalidRowHandle || Descendant == InvalidRowHandle)
594   Возвращает false
597 Если (Descendant == Ancestor)
599   Возвращает bIncludeSelf
602 Объявляет — const FHierarchySettings* SettingsPtr = TypeSettings.Find(Type);
603 Если (!SettingsPtr)
605   Возвращает false
607 Объявляет — const FHierarchySettings& Settings = *SettingsPtr;
608 Объявляет — const EHierarchyMode Mode = Settings.Mode;
609 Объявляет — const uint32 CurrentTypeVersion = TypeVersions.FindRef(Type);
611 Объявляет — auto ReadMetadataViaProvider = [this, &Provider](RowHandle RelationRow) -> const FIntervalEncodedHierarchyMetadata* { return ReadIntervalMetadata(Provider, RelationRow); };
616 Объявляет — TOptional<bool> IntervalResult = TryIntervalDescendantCheck( FindRelationRow(Type, Descendant), FindRelationRow(Type, Ancestor), Mode, CurrentTypeVersion, ReadMetadataViaProvider);
621 Если (IntervalResult.IsSet())
623   Возвращает IntervalResult.GetValue()
627 Объявляет — RowHandle CurrentRow = Descendant;
628 Объявляет — int32 WalkDepth = 0;
629 Цикл с условием — while (CurrentRow != InvalidRowHandle && CurrentRow != Ancestor && ++WalkDepth < MaxHierarchyWalkDepth)
631   Записывает в CurrentRow значение Provider.GetRelationObject(Type, CurrentRow)
633 Вызывает ensureMsgf(WalkDepth < MaxHierarchyWalkDepth, TEXT("IsDescendantOf: parent-chain depth exceeded limit, possible hierarchy cycle"))
635 Возвращает CurrentRow == Ancestor
```

<a id="sym-234289"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf::__anonefca6b080302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 612 · function

```
const FIntervalEncodedHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf::__anonefca6b080302(RowHandle RelationRow)
```

Лямбда AST · строки 612–614

```
611 Захват лямбды — [this, &Provider]
613 Возвращает ReadIntervalMetadata(Provider, RelationRow)
```

<a id="sym-234290"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 638 · function

```
bool UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf(FMassEntityManager & EntityManager,const FTedsRelationAdapter & RelationAdapter,RelationTypeHandle Type,RowHandle Descendant,RowHandle Ancestor,bool bIncludeSelf) const
```

AST · строки 638–704

```
646 Если (Ancestor == InvalidRowHandle || Descendant == InvalidRowHandle)
648   Возвращает false
651 Если (Descendant == Ancestor)
653   Возвращает bIncludeSelf
656 Объявляет — const FHierarchySettings* SettingsPtr = TypeSettings.Find(Type);
657 Если (!SettingsPtr)
659   Возвращает false
661 Объявляет — const FHierarchySettings& Settings = *SettingsPtr;
662 Объявляет — const EHierarchyMode Mode = Settings.Mode;
663 Объявляет — const uint32 CurrentTypeVersion = TypeVersions.FindRef(Type);
666 Объявляет — auto ReadMetadataFromMass = [&EntityManager](RowHandle RelationRow) -> const FIntervalEncodedHierarchyMetadata* { const FMassEntityHandle Entity = FMassEntityHandle::FromNumber(RelationRow); if (!EntityManager.IsEntityActive(Entity)) { return nullptr; } FStructView View = EntityManager.GetFragmentDataStruct(Entity, FIntervalEncodedHierarchyMetadata::StaticStruct()); if (!View.IsValid()) { return nullptr; } return reinterpret_cast<const FIntervalEncodedHierarchyMetadata*>(View.GetMemory()); };
681 Объявляет — TOptional<bool> IntervalResult = TryIntervalDescendantCheck( FindRelationRow(Type, Descendant), FindRelationRow(Type, Ancestor), Mode, CurrentTypeVersion, ReadMetadataFromMass);
686 Если (IntervalResult.IsSet())
688   Возвращает IntervalResult.GetValue()
692 Объявляет — const UE::Mass::FTypeHandle MassHandle = RelationAdapter.GetMassHandle(Type);
693 Объявляет — RowHandle CurrentRow = Descendant;
694 Объявляет — int32 WalkDepth = 0;
695 Цикл с условием — while (CurrentRow != InvalidRowHandle && CurrentRow != Ancestor && ++WalkDepth < MaxHierarchyWalkDepth)
697   Объявляет — const TArray<FMassEntityHandle> AncestorHandles = EntityManager.GetRelationManager().GetRelationObjects( MassHandle, FMassEntityHandle::FromNumber(CurrentRow));
699   Записывает в CurrentRow значение AncestorHandles.Num() > 0 ? AncestorHandles[0].AsNumber() : InvalidRowHandle
701 Вызывает ensureMsgf(WalkDepth < MaxHierarchyWalkDepth, TEXT("IsDescendantOf(EntityManager): ancestor-chain depth exceeded limit, possible hierarchy cycle"))
703 Возвращает CurrentRow == Ancestor
```

<a id="sym-234291"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf::__anonefca6b080402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 667 · function

```
const FIntervalEncodedHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf::__anonefca6b080402(RowHandle RelationRow)
```

Лямбда AST · строки 667–679

```
666 Захват лямбды — [&EntityManager]
668 Объявляет — const FMassEntityHandle Entity = FMassEntityHandle::FromNumber(RelationRow);
669 Если (!EntityManager.IsEntityActive(Entity))
671   Возвращает nullptr
673 Объявляет — FStructView View = EntityManager.GetFragmentDataStruct(Entity, FIntervalEncodedHierarchyMetadata::StaticStruct());
674 Если (!View.IsValid())
676   Возвращает nullptr
678 Возвращает reinterpret_cast<const FIntervalEncodedHierarchyMetadata*>(View.GetMemory())
```

<a id="sym-234292"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyRoot

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 706 · function

```
RowHandle UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyRoot(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row) const
```

AST · строки 706–738

```
714 Объявляет — const RowHandle RelationRow = FindRelationRow(Type, Row);
715 Если (RelationRow == InvalidRowHandle)
717   Возвращает Row
720 Объявляет — const RowHandle Root = ReadRoot(Provider, Type, RelationRow);
721 Если (Root != InvalidRowHandle)
723   Возвращает Root
727 Объявляет — RowHandle CurrentRow = Row;
728 Объявляет — RowHandle AncestorRow = Provider.GetRelationObject(Type, CurrentRow);
729 Объявляет — int32 WalkDepth = 0;
730 Цикл с условием — while (AncestorRow != InvalidRowHandle && ++WalkDepth < MaxHierarchyWalkDepth)
732   Записывает в CurrentRow значение AncestorRow
733   Записывает в AncestorRow значение Provider.GetRelationObject(Type, CurrentRow)
735 Вызывает ensureMsgf(WalkDepth < MaxHierarchyWalkDepth, TEXT("GetHierarchyRoot: ancestor-chain depth exceeded limit, possible hierarchy cycle"))
737 Возвращает CurrentRow
```

<a id="sym-234293"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyDepth

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 740 · function

```
int32 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyDepth(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row) const
```

AST · строки 740–754

```
747 Объявляет — const RowHandle RelationRow = FindRelationRow(Type, Row);
748 Если (RelationRow == InvalidRowHandle)
750   Возвращает 0
753 Возвращает ReadDepth(Provider, Type, RelationRow)
```

<a id="sym-234294"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ComputeDescendantCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 756 · function

```
int32 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ComputeDescendantCount(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row) const
```

AST · строки 756–769

```
762 Объявляет — int32 Count = 0;
763 Вызывает TraverseDescendants(Provider, Type, Row, [&Count](RowHandle, RowHandle, int32) { ++Count; })
768 Возвращает Count
```

<a id="sym-234295"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ComputeDescendantCount::__anonefca6b080502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 765 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ComputeDescendantCount::__anonefca6b080502(RowHandle, RowHandle, int32)
```

Лямбда AST · строки 765–767

```
764 Захват лямбды — [&Count]
766 Операция — ++Count
```

<a id="sym-234296"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 771 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetDescendants(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,TArray<RowHandle> & OutDescendants) const
```

AST · строки 771–780

```
778 Вызывает OutDescendants.Reset()
779 Вызывает GatherDescendants(Provider, Type, Row, OutDescendants)
```

<a id="sym-234297"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 782 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,TArray<RowHandle> & OutDescendants) const
```

AST · строки 782–807

```
789 Объявляет — FMemMark Mark(FMemStack::Get());
790 Объявляет — TSet<RowHandle, DefaultKeyFuncs<RowHandle>, FMemStackSetAllocator> VisitedRows;
791 Объявляет — TArray<RowHandle, TMemStackAllocator<>> WorkStack;
792 Вызывает Provider.ForEachRelationSubject(Type, Row, [&WorkStack](RowHandle DescendantRow) { WorkStack.Add(DescendantRow); })
794 Цикл с условием — while (!WorkStack.IsEmpty())
796   Объявляет — const RowHandle CurrentRow = WorkStack.Pop();
797   Если (VisitedRows.Contains(CurrentRow))
799     Вызывает ensureMsgf(false, TEXT("GatherDescendants: cycle detected in hierarchy"))
800     Переходит к следующей итерации — continue;
802   Вызывает VisitedRows.Add(CurrentRow)
803   Вызывает OutDescendants.Add(CurrentRow)
805   Вызывает Provider.ForEachRelationSubject(Type, CurrentRow, [&WorkStack](RowHandle DescendantRow) { WorkStack.Add(DescendantRow); })
```

<a id="sym-234298"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants::__anonefca6b080602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 792 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants::__anonefca6b080602(RowHandle DescendantRow)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — [&WorkStack]
792 Вызывает WorkStack.Add(DescendantRow)
```

<a id="sym-234299"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants::__anonefca6b080702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 805 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants::__anonefca6b080702(RowHandle DescendantRow)
```

Лямбда AST · строки 805–805

```
805 Захват лямбды — [&WorkStack]
805 Вызывает WorkStack.Add(DescendantRow)
```

<a id="sym-234300"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetAncestors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 809 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetAncestors(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,TArray<RowHandle> & OutAncestors) const
```

AST · строки 809–827

```
816 Вызывает OutAncestors.Reset()
818 Объявляет — RowHandle CurrentRow = Provider.GetRelationObject(Type, Row);
819 Объявляет — int32 WalkDepth = 0;
820 Цикл с условием — while (CurrentRow != InvalidRowHandle && ++WalkDepth < MaxHierarchyWalkDepth)
822   Вызывает OutAncestors.Add(CurrentRow)
823   Записывает в CurrentRow значение Provider.GetRelationObject(Type, CurrentRow)
825 Вызывает ensureMsgf(WalkDepth < MaxHierarchyWalkDepth, TEXT("GetAncestors: parent-chain depth exceeded limit, possible hierarchy cycle"))
```

<a id="sym-234301"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraverseDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 829 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraverseDescendants(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,ICoreProvider::FRelationTraversalCallback Callback,ICoreProvider::ETraversalOrder Order,int32 MaxDepth) const
```

AST · строки 829–847

```
839 Если (Order == ICoreProvider::ETraversalOrder::PreOrder)
841   Вызывает TraversePreOrder(Provider, Type, Row, MaxDepth, Callback)
843 Иначе
845   Вызывает TraversePostOrder(Provider, Type, Row, MaxDepth, Callback)
```

<a id="sym-234302"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePreOrder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 849 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePreOrder(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle StartRow,int32 MaxDepth,ICoreProvider::FRelationTraversalCallback & Callback) const
```

AST · строки 849–890

```
856 Операция — struct FTraversalEntry { RowHandle Row; RowHandle AncestorRow; int32 Depth; }
863 Объявляет — TSet<RowHandle> VisitedRows;
864 Объявляет — TArray<FTraversalEntry, TInlineAllocator<64>> Stack;
865 Вызывает Stack.Push({StartRow, InvalidRowHandle, 0})
867 Цикл с условием — while (!Stack.IsEmpty())
869   Объявляет — const FTraversalEntry Entry = Stack.Pop();
871   Если (Entry.Depth > 0)
873     Если (VisitedRows.Contains(Entry.Row))
875       Вызывает ensureMsgf(false, TEXT("TraversePreOrder: cycle detected in hierarchy"))
876       Переходит к следующей итерации — continue;
878     Вызывает VisitedRows.Add(Entry.Row)
879     Вызывает Callback(Entry.Row, Entry.AncestorRow, Entry.Depth)
882   Если (Entry.Depth < MaxDepth)
884     Вызывает Provider.ForEachRelationSubject(Type, Entry.Row, [&Stack, &Entry](RowHandle DescendantRow) { Stack.Push({DescendantRow, Entry.Row, Entry.Depth + 1}); })
```

<a id="sym-234303"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePreOrder::__anonefca6b080802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 885 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePreOrder::__anonefca6b080802(RowHandle DescendantRow)
```

Лямбда AST · строки 885–887

```
884 Захват лямбды — [&Stack, &Entry]
886 Вызывает Stack.Push({DescendantRow, Entry.Row, Entry.Depth + 1})
```

<a id="sym-234304"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePostOrder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 892 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePostOrder(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle StartRow,int32 MaxDepth,ICoreProvider::FRelationTraversalCallback & Callback) const
```

AST · строки 892–946

```
900 Операция — struct FTraversalEntry { RowHandle Row; RowHandle AncestorRow; int32 Depth; bool bExiting; }
908 Объявляет — TSet<RowHandle> VisitedRows;
909 Объявляет — TArray<FTraversalEntry, TInlineAllocator<64>> Stack;
910 Вызывает Stack.Push({StartRow, InvalidRowHandle, 0, false})
912 Цикл с условием — while (!Stack.IsEmpty())
914   Объявляет — const FTraversalEntry Entry = Stack.Pop();
916   Если (Entry.bExiting)
918     Если (Entry.Depth > 0)
920       Вызывает Callback(Entry.Row, Entry.AncestorRow, Entry.Depth)
922     Переходит к следующей итерации — continue;
925   Если (Entry.Depth > 0)
927     Если (VisitedRows.Contains(Entry.Row))
929       Вызывает ensureMsgf(false, TEXT("TraversePostOrder: cycle detected in hierarchy"))
930       Переходит к следующей итерации — continue;
932     Вызывает VisitedRows.Add(Entry.Row)
936   Вызывает Stack.Push({Entry.Row, Entry.AncestorRow, Entry.Depth, true})
938   Если (Entry.Depth < MaxDepth)
940     Вызывает Provider.ForEachRelationSubject(Type, Entry.Row, [&Stack, &Entry](RowHandle DescendantRow) { Stack.Push({DescendantRow, Entry.Row, Entry.Depth + 1, false}); })
```

<a id="sym-234305"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePostOrder::__anonefca6b080902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 941 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePostOrder::__anonefca6b080902(RowHandle DescendantRow)
```

Лямбда AST · строки 941–943

```
940 Захват лямбды — [&Stack, &Entry]
942 Вызывает Stack.Push({DescendantRow, Entry.Row, Entry.Depth + 1, false})
```

<a id="sym-234306"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::MarkForRebalance

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 948 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::MarkForRebalance(RelationTypeHandle Type)
```

Передаёт управление TypesNeedingRebalance.Add с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 948–951

```
950 Вызывает TypesNeedingRebalance.Add(Type)
```

<a id="sym-234307"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ProcessRebalancing

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 953 · function

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ProcessRebalancing(ICoreProvider & Provider)
```

AST · строки 953–1001

```
957 Если (TypesNeedingRebalance.IsEmpty())
959   Завершает вызов без значения
962 Перебор — for (RelationTypeHandle Type : TypesNeedingRebalance)
965   Объявляет — TSet<RowHandle> RootsToRebalance;
967   Если (const TMap<RowHandle, RowHandle>* SubjectMap = SubjectToRelationRow.Find(Type))
969     Перебор — for (const auto& [SubjectRow, SubjectRelationRow] : *SubjectMap)
971       Если (!Provider.IsRowAvailable(SubjectRow))
973         Переходит к следующей итерации — continue;
975       Объявляет — const RowHandle RootRow = GetHierarchyRoot(Provider, Type, SubjectRow);
976       Если (RootRow != InvalidRowHandle && Provider.IsRowAvailable(RootRow))
978         Вызывает RootsToRebalance.Add(RootRow)
983   Перебор — for (RowHandle RootRow : RootsToRebalance)
985     Объявляет — const int32 DescendantCount = ComputeDescendantCount(Provider, Type, RootRow);
986     Если (DescendantCount == 0)
988       Переходит к следующей итерации — continue;
992     Объявляет — const int64 Gap = FMath::Max<int64>( MinimumIntervalGap, MaxInterval / (DescendantCount * 2 + 2));
996     Вызывает AssignIntervals(Provider, Type, RootRow, 0, Gap)
1000 Вызывает TypesNeedingRebalance.Empty()
```

<a id="sym-234308"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::AssignIntervals

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 1003 · function

```
int64 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::AssignIntervals(ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,int64 StartInterval,int64 Gap)
```

AST · строки 1003–1083

```
1013 Операция — struct FIntervalEntry { RowHandle Row; bool bExiting; }
1020 Объявляет — const uint32* TypeVersion = TypeVersions.Find(Type);
1022 Объявляет — int64 CurrentInterval = StartInterval;
1023 Объявляет — FMemMark Mark(FMemStack::Get());
1024 Объявляет — TSet<RowHandle, DefaultKeyFuncs<RowHandle>, FMemStackSetAllocator> VisitedRows;
1025 Объявляет — TArray<FIntervalEntry, TMemStackAllocator<>> Stack;
1026 Вызывает Stack.Push({Row, false})
1028 Цикл с условием — while (!Stack.IsEmpty())
1030   Объявляет — const auto [CurrentRow, bExiting] = Stack.Pop();
1033   Если (bExiting)
1035     Объявляет — const RowHandle RelationRow = FindRelationRow(Type, CurrentRow);
1036     Если (RelationRow != InvalidRowHandle)
1038       Если (FIntervalEncodedHierarchyMetadata* Metadata = ReadIntervalMetadataMutable(Provider, RelationRow))
1040         Обновляет CurrentInterval операцией += с Gap
1041         Записывает в Metadata->IntervalRight значение CurrentInterval
1043         Если (TypeVersion)
1045           Записывает в Metadata->IntervalVersion значение *TypeVersion
1049     Переходит к следующей итерации — continue;
1053   Если (VisitedRows.Contains(CurrentRow))
1055     Вызывает ensureMsgf(false, TEXT("AssignIntervals: cycle detected in hierarchy"))
1056     Переходит к следующей итерации — continue;
1058   Вызывает VisitedRows.Add(CurrentRow)
1061   Объявляет — const RowHandle RelationRow = FindRelationRow(Type, CurrentRow);
1062   Если (RelationRow != InvalidRowHandle)
1064     Если (FIntervalEncodedHierarchyMetadata* Metadata = ReadIntervalMetadataMutable(Provider, RelationRow))
1066       Обновляет CurrentInterval операцией += с Gap
1067       Записывает в Metadata->IntervalLeft значение CurrentInterval
1072   Вызывает Stack.Push({CurrentRow, true})
1074   Объявляет — TArray<RowHandle, TInlineAllocator<16>> DescendantRows;
1075   Вызывает Provider.ForEachRelationSubject(Type, CurrentRow, [&DescendantRows](RowHandle DescendantRow) { DescendantRows.Add(DescendantRow); })
1076   Цикл — for (int32 Index = DescendantRows.Num() - 1; Index >= 0; --Index)
1078     Вызывает Stack.Push({DescendantRows[Index], false})
1082 Возвращает CurrentInterval
```

<a id="sym-234309"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::AssignIntervals::__anonefca6b080a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.cpp, строка 1075 · function

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::AssignIntervals::__anonefca6b080a02(RowHandle DescendantRow)
```

Лямбда AST · строки 1075–1075

```
1075 Захват лямбды — [&DescendantRows]
1075 Вызывает DescendantRows.Add(DescendantRow)
```

<a id="sym-234310"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::FTedsRelationAdapter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 24 · prototype

```
UE::Editor::DataStorage::FTedsRelationAdapter::FTedsRelationAdapter()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234311"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::~FTedsRelationAdapter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 25 · prototype

```
UE::Editor::DataStorage::FTedsRelationAdapter::~FTedsRelationAdapter()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234312"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::FTedsRelationAdapter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 28 · prototype

```
UE::Editor::DataStorage::FTedsRelationAdapter::FTedsRelationAdapter(const FTedsRelationAdapter &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-234313"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::operator =

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 29 · prototype

```
FTedsRelationAdapter & UE::Editor::DataStorage::FTedsRelationAdapter::operator =(const FTedsRelationAdapter &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-234314"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::RegisterRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 32 · prototype

```
RelationTypeHandle UE::Editor::DataStorage::FTedsRelationAdapter::RegisterRelationType(FMassEntityManager & EntityManager,FTableManager & TableManager,const FRelationRegistrationParams & Params)
```

[Разбор связанной реализации](symbols-0235.md#sym-234262)

Комментарий исходника

```
Register a new relation type. Returns the handle, or InvalidRelationTypeHandle on failure.
```

<a id="sym-234315"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::FindRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 38 · prototype

```
RelationTypeHandle UE::Editor::DataStorage::FTedsRelationAdapter::FindRelationType(const FName & Name) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234264)

Комментарий исходника

```
Find a relation type by name. Returns InvalidRelationTypeHandle if not found.
```

<a id="sym-234316"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::IsValidRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 40 · prototype

```
bool UE::Editor::DataStorage::FTedsRelationAdapter::IsValidRelationType(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234265)

<a id="sym-234317"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetTraits

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 41 · prototype

```
const FTedsRelationTraits * UE::Editor::DataStorage::FTedsRelationAdapter::GetTraits(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234266)

<a id="sym-234318"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetMassHandle

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 42 · prototype

```
UE::Mass::FTypeHandle UE::Editor::DataStorage::FTedsRelationAdapter::GetMassHandle(RelationTypeHandle TedsHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234267)

<a id="sym-234319"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetTypeName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 43 · prototype

```
FName UE::Editor::DataStorage::FTedsRelationAdapter::GetTypeName(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234271)

<a id="sym-234320"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::IsHierarchical

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 44 · prototype

```
bool UE::Editor::DataStorage::FTedsRelationAdapter::IsHierarchical(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234272)

<a id="sym-234321"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetRelationTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 45 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationAdapter::GetRelationTag(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234273)

<a id="sym-234322"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetSubjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 46 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationAdapter::GetSubjectChangedColumn(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234268)

<a id="sym-234323"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::GetObjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 47 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTedsRelationAdapter::GetObjectChangedColumn(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234269)

<a id="sym-234324"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::SetChangedColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 48 · prototype

```
void UE::Editor::DataStorage::FTedsRelationAdapter::SetChangedColumns(RelationTypeHandle Type,const UScriptStruct * SubjectChanged,const UScriptStruct * ObjectChanged)
```

[Разбор связанной реализации](symbols-0235.md#sym-234270)

<a id="sym-234325"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::HasMassRelationData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 49 · prototype

```
bool UE::Editor::DataStorage::FTedsRelationAdapter::HasMassRelationData(RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234274)

<a id="sym-234326"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::SetHasMassRelationData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 50 · prototype

```
void UE::Editor::DataStorage::FTedsRelationAdapter::SetHasMassRelationData(RelationTypeHandle Type)
```

[Разбор связанной реализации](symbols-0235.md#sym-234275)

<a id="sym-234327"></a>

## UE::Editor::DataStorage::FTedsRelationAdapter::ListTypes

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 51 · prototype

```
void UE::Editor::DataStorage::FTedsRelationAdapter::ListTypes(TFunctionRef<void (RelationTypeHandle,const FName &)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234276)

<a id="sym-234328"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::FTedsHierarchicalRelationManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 73 · prototype

```
UE::Editor::DataStorage::FTedsHierarchicalRelationManager::FTedsHierarchicalRelationManager()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234329"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::InitializeHierarchyMetadata

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 76 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::InitializeHierarchyMetadata(ICoreProvider & Provider,RelationTypeHandle Type,RowHandle RelationRow,RowHandle Subject,RowHandle Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234284)

Комментарий исходника

```
Initialize hierarchy metadata for a newly created relation row.
```

<a id="sym-234330"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RemoveHierarchyMetadata

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 84 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RemoveHierarchyMetadata(RelationTypeHandle Type,RowHandle Subject)
```

[Разбор связанной реализации](symbols-0235.md#sym-234286)

Комментарий исходника

```
Clean up hierarchy metadata when a relation is destroyed.
```

<a id="sym-234331"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 87 · prototype

```
bool UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Descendant,RowHandle Ancestor,bool bIncludeSelf=false) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234288)

Комментарий исходника

```
Check if Descendant is anywhere below Ancestor in the hierarchy.
```

<a id="sym-234332"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 95 · prototype

```
bool UE::Editor::DataStorage::FTedsHierarchicalRelationManager::IsDescendantOf(FMassEntityManager & EntityManager,const FTedsRelationAdapter & RelationAdapter,RelationTypeHandle Type,RowHandle Descendant,RowHandle Ancestor,bool bIncludeSelf=false) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234290)

Комментарий исходника

```
IsDescendantOf overload for use inside query contexts (reads Mass fragments directly).
```

<a id="sym-234333"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyRoot

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 104 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyRoot(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234292)

Комментарий исходника

```
Get the root of the hierarchy containing the given row.
```

<a id="sym-234334"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyDepth

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 110 · prototype

```
int32 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetHierarchyDepth(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234293)

Комментарий исходника

```
Get the depth of a row in its hierarchy. Roots are depth 0.
```

<a id="sym-234335"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ComputeDescendantCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 116 · prototype

```
int32 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ComputeDescendantCount(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234294)

Комментарий исходника

```
Count descendants by walking the tree. Not cached.
```

<a id="sym-234336"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 122 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetDescendants(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,TArray<RowHandle> & OutDescendants) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234296)

Комментарий исходника

```
Get all descendants of a row.
```

<a id="sym-234337"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetAncestors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 129 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GetAncestors(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,TArray<RowHandle> & OutAncestors) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234300)

Комментарий исходника

```
Get all ancestors of a row, ordered parent to root.
```

<a id="sym-234338"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraverseDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 136 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraverseDescendants(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,ICoreProvider::FRelationTraversalCallback Callback,ICoreProvider::ETraversalOrder Order=ICoreProvider::ETraversalOrder::PreOrder,int32 MaxDepth=TNumericLimits<int32>::Max ()) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234301)

Комментарий исходника

```
Traverse all descendants depth-first.
```

<a id="sym-234339"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::MarkForRebalance

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 145 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::MarkForRebalance(RelationTypeHandle Type)
```

[Разбор связанной реализации](symbols-0235.md#sym-234306)

Комментарий исходника

```
Schedule interval rebalancing for this type at the next ProcessRebalancing call.
```

<a id="sym-234340"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ProcessRebalancing

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 148 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ProcessRebalancing(ICoreProvider & Provider)
```

[Разбор связанной реализации](symbols-0235.md#sym-234307)

Комментарий исходника

```
Rebalance intervals for all marked types. Called at frame end.
```

<a id="sym-234341"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RegisterHierarchyMode

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 151 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::RegisterHierarchyMode(RelationTypeHandle Type,EHierarchyMode Mode,int64 InitialGap)
```

[Разбор связанной реализации](symbols-0235.md#sym-234277)

Комментарий исходника

```
Register the hierarchy mode and initial gap for a relation type.
```

<a id="sym-234342"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::FindRelationRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 154 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchicalRelationManager::FindRelationRow(RelationTypeHandle Type,RowHandle Subject) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234278)

<a id="sym-234343"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadDepth

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 157 · prototype

```
int32 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadDepth(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle RelationRow) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234279)

Комментарий исходника

```
Metadata accessors that dispatch based on the hierarchy mode (WalkOnly vs IntervalEncoded).
```

<a id="sym-234344"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadRoot

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 158 · prototype

```
RowHandle UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadRoot(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle RelationRow) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234280)

<a id="sym-234345"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadata

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 159 · prototype

```
const FIntervalEncodedHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadata(const ICoreProvider & Provider,RowHandle RelationRow) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234281)

<a id="sym-234346"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadataMutable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 160 · prototype

```
FIntervalEncodedHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadIntervalMetadataMutable(ICoreProvider & Provider,RowHandle RelationRow) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234282)

<a id="sym-234347"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadWalkOnlyMetadataMutable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 161 · prototype

```
FWalkOnlyHierarchyMetadata * UE::Editor::DataStorage::FTedsHierarchicalRelationManager::ReadWalkOnlyMetadataMutable(ICoreProvider & Provider,RowHandle RelationRow) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234283)

<a id="sym-234348"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePreOrder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 163 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePreOrder(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle StartRow,int32 MaxDepth,ICoreProvider::FRelationTraversalCallback & Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234302)

<a id="sym-234349"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePostOrder

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 170 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::TraversePostOrder(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle StartRow,int32 MaxDepth,ICoreProvider::FRelationTraversalCallback & Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234304)

<a id="sym-234350"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 177 · prototype

```
void UE::Editor::DataStorage::FTedsHierarchicalRelationManager::GatherDescendants(const ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,TArray<RowHandle> & OutDescendants) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234297)

<a id="sym-234351"></a>

## UE::Editor::DataStorage::FTedsHierarchicalRelationManager::AssignIntervals

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Relations/EditorDataStorageRelationsImplementation.h, строка 184 · prototype

```
int64 UE::Editor::DataStorage::FTedsHierarchicalRelationManager::AssignIntervals(ICoreProvider & Provider,RelationTypeHandle Type,RowHandle Row,int64 StartInterval,int64 Gap)
```

[Разбор связанной реализации](symbols-0235.md#sym-234308)

Комментарий исходника

```
Assign interval [Left, Right] values to all nodes in a subtree via DFS. Returns the next available interval.
```

<a id="sym-234352"></a>

## UE::Editor::DataStorage::FScopeSystem::FScopeSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 18 · function

```
UE::Editor::DataStorage::FScopeSystem::FScopeSystem(ICoreProvider & InDataStorage)
```

AST · строки 18–21

```
19 Инициализирует — : DataStorage(InDataStorage)
20 Пустое тело функции.
```

<a id="sym-234353"></a>

## UE::Editor::DataStorage::FScopeSystem::GetOrCreateScopeTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 23 · function

```
TableHandle UE::Editor::DataStorage::FScopeSystem::GetOrCreateScopeTable()
```

AST · строки 23–32

```
25 Объявляет — TableHandle Table = DataStorage.FindTable(GScopeTableName);
26 Если (Table == InvalidTableHandle)
28   Записывает в Table значение DataStorage.RegisterTable<FDataStorageScopeDataTag, FScopeRowSourceInfo, FScopeDataVersionColumn, FTypedElementLabelColumn>( GScopeTableName)
31 Возвращает Table
```

<a id="sym-234354"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 38 · function

```
RowHandle UE::Editor::DataStorage::FScopeSystem::AddScopeRow()
```

AST · строки 38–41

```
40 Возвращает AddScopeRow(FStringView())
```

<a id="sym-234355"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 43 · function

```
RowHandle UE::Editor::DataStorage::FScopeSystem::AddScopeRow(FStringView Label)
```

AST · строки 43–65

```
45 Объявляет — RowHandle Row = DataStorage.AddRow(GetOrCreateScopeTable());
48 Объявляет — FScopeRowSourceInfo SourceInfo;
49 Записывает в SourceInfo.CallstackDepth значение FPlatformStackWalk::CaptureStackBackTrace( SourceInfo.Callstack, FScopeRowSourceInfo::MaxCallstackDepth)
51 Вызывает DataStorage.SetScopeData<FScopeRowSourceInfo>(Row, MoveTemp(SourceInfo))
53 Объявляет — const FString LabelString = Label.IsEmpty() ? LexToString(Row) : FString(Label);
54 Вызывает SetScopeData(Row, FTypedElementLabelColumn::StaticStruct(), [&LabelString](void* ColumnData, const UScriptStruct&) { new(ColumnData) FTypedElementLabelColumn{ .Label = LabelString }; }, [](const UScriptStruct&, void* Destination, void* Source) { *static_cast<FTypedElementLabelColumn*>(Destination) = MoveTemp(*static_cast<FTypedElementLabelColumn*>(Source)); })
64 Возвращает Row
```

<a id="sym-234356"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow::__anonfa2254d30102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 56 · function

```
UE::Editor::DataStorage::FScopeSystem::AddScopeRow::__anonfa2254d30102(void* ColumnData, const UScriptStruct&)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [&LabelString]
57 Операция — new(ColumnData) FTypedElementLabelColumn{ .Label = LabelString }
```

<a id="sym-234357"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow::__anonfa2254d30202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 60 · function

```
UE::Editor::DataStorage::FScopeSystem::AddScopeRow::__anonfa2254d30202(const UScriptStruct&, void* Destination, void* Source)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — []
61 Записывает в *static_cast<FTypedElementLabelColumn*>(Destination) значение MoveTemp(*static_cast<FTypedElementLabelColumn*>(Source))
```

<a id="sym-234358"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 67 · function

```
RowHandle UE::Editor::DataStorage::FScopeSystem::AddScopeRow(FStringView Label,RowHandle Parent)
```

AST · строки 67–72

```
69 Объявляет — RowHandle Row = AddScopeRow(Label);
70 Вызывает SetParentScope(Row, Parent)
71 Возвращает Row
```

<a id="sym-234359"></a>

## UE::Editor::DataStorage::FScopeSystem::RemoveScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 74 · function

```
void UE::Editor::DataStorage::FScopeSystem::RemoveScopeRow(RowHandle Row)
```

Передаёт управление DataStorage.RemoveRow с аргументами Row. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает DataStorage.RemoveRow(Row)
```

<a id="sym-234360"></a>

## UE::Editor::DataStorage::FScopeSystem::SetParentScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 79 · function

```
void UE::Editor::DataStorage::FScopeSystem::SetParentScope(RowHandle Child,RowHandle Parent)
```

AST · строки 79–82

```
81 Вызывает DataStorage.SetParentRow(GetScopeHierarchy(), Child, Parent)
```

<a id="sym-234361"></a>

## UE::Editor::DataStorage::FScopeSystem::GetParentScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 84 · function

```
RowHandle UE::Editor::DataStorage::FScopeSystem::GetParentScope(RowHandle Row)
```

AST · строки 84–87

```
86 Возвращает DataStorage.GetParentRow(GetScopeHierarchy(), Row)
```

<a id="sym-234362"></a>

## UE::Editor::DataStorage::FScopeSystem::GetScopeDataRaw

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 93 · function

```
const void * UE::Editor::DataStorage::FScopeSystem::GetScopeDataRaw(RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 93–107

```
95 Объявляет — RowHandle Current = Row;
96 Цикл с условием — while (DataStorage.IsRowAvailable(Current))
98   Объявляет — const void* Data = DataStorage.GetColumnData(Current, ColumnType);
99   Если (Data != nullptr)
101     Возвращает Data
103   Записывает в Current значение GetParentScope(Current)
106 Возвращает nullptr
```

<a id="sym-234363"></a>

## UE::Editor::DataStorage::FScopeSystem::GetAllVisibleScopeColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 113 · function

```
TArray<const UScriptStruct * > UE::Editor::DataStorage::FScopeSystem::GetAllVisibleScopeColumns(RowHandle Row)
```

AST · строки 113–132

```
115 Объявляет — TArray<const UScriptStruct*> Result;
116 Объявляет — TSet<const UScriptStruct*> SeenTypes;
118 Объявляет — RowHandle Current = Row;
119 Цикл с условием — while (DataStorage.IsRowAvailable(Current))
121   Вызывает DataStorage.ListColumns(Current, [&](const UScriptStruct& ColumnType) { if (!SeenTypes.Contains(&ColumnType)) { SeenTypes.Add(&ColumnType); Result.Add(&ColumnType); } })
129   Записывает в Current значение GetParentScope(Current)
131 Возвращает Result
```

<a id="sym-234364"></a>

## UE::Editor::DataStorage::FScopeSystem::GetAllVisibleScopeColumns::__anonfa2254d30302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 122 · function

```
UE::Editor::DataStorage::FScopeSystem::GetAllVisibleScopeColumns::__anonfa2254d30302(const UScriptStruct& ColumnType)
```

Лямбда AST · строки 122–128

```
121 Захват лямбды — [&]
123 Если (!SeenTypes.Contains(&ColumnType))
125   Вызывает SeenTypes.Add(&ColumnType)
126   Вызывает Result.Add(&ColumnType)
```

<a id="sym-234365"></a>

## UE::Editor::DataStorage::FScopeSystem::SetScopeData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 138 · function

```
Scope::FScopeDataVersion UE::Editor::DataStorage::FScopeSystem::SetScopeData(RowHandle Row,const UScriptStruct * ColumnType,ColumnCreationCallbackRef Initializer,ColumnCopyOrMoveCallback Relocator)
```

AST · строки 138–151

```
142 Вызывает DataStorage.AddColumnData(Row, ColumnType, Initializer, Relocator)
144 Объявляет — FScopeDataVersionColumn* VersionCol = DataStorage.GetColumn<FScopeDataVersionColumn>(Row);
145 Если (!VersionCol)
147   Возвращает Scope::FScopeDataVersion()
150 Возвращает Scope::FScopeDataVersion::Make(Row, ++VersionCol->Version)
```

<a id="sym-234366"></a>

## UE::Editor::DataStorage::FScopeSystem::RemoveScopeData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 153 · function

```
bool UE::Editor::DataStorage::FScopeSystem::RemoveScopeData(RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 153–168

```
155 Если (!DataStorage.HasColumns(Row, TConstArrayView<const UScriptStruct*>(&ColumnType, 1)))
157   Возвращает false
160 Вызывает DataStorage.RemoveColumn(Row, ColumnType)
162 Если (FScopeDataVersionColumn* VersionCol = DataStorage.GetColumn<FScopeDataVersionColumn>(Row))
164   Операция — ++VersionCol->Version
167 Возвращает true
```

<a id="sym-234367"></a>

## UE::Editor::DataStorage::FScopeSystem::GetScopeDataVersion

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 174 · function

```
Scope::FScopeDataVersion UE::Editor::DataStorage::FScopeSystem::GetScopeDataVersion(RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 174–192

```
177 Объявляет — RowHandle Current = Row;
178 Цикл с условием — while (DataStorage.IsRowAvailable(Current))
180   Если (DataStorage.GetColumnData(Current, ColumnType) != nullptr)
182     Если (const FScopeDataVersionColumn* VersionCol = DataStorage.GetColumn<FScopeDataVersionColumn>(Current))
185       Возвращает Scope::FScopeDataVersion::Make(Current, VersionCol->Version)
188   Записывает в Current значение GetParentScope(Current)
191 Возвращает Scope::FScopeDataVersion()
```

<a id="sym-234368"></a>

## UE::Editor::DataStorage::FScopeSystem::GetScopeHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 198 · function

```
FHierarchyHandle UE::Editor::DataStorage::FScopeSystem::GetScopeHierarchy()
```

AST · строки 198–209

```
200 Объявляет — FHierarchyHandle Handle = DataStorage.FindHierarchyByName(GScopeHierarchyName);
201 Если (!DataStorage.IsValidHierarchyHandle(Handle))
203   Объявляет — FHierarchyRegistrationParams Params;
204   Записывает в Params.Name значение GScopeHierarchyName
205   Записывает в Params.bEnableParentChangedColumn значение true
206   Записывает в Handle значение DataStorage.RegisterHierarchy(Params)
208 Возвращает Handle
```

<a id="sym-234369"></a>

## UE::Editor::DataStorage::FScopeSystem::GetRootScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 215 · function

```
RowHandle UE::Editor::DataStorage::FScopeSystem::GetRootScope() const
```

AST · строки 215–218

```
217 Возвращает RootScopeRow
```

<a id="sym-234370"></a>

## UE::Editor::DataStorage::FScopeSystem::InitRootScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.cpp, строка 220 · function

```
void UE::Editor::DataStorage::FScopeSystem::InitRootScope()
```

AST · строки 220–228

```
222 Если (RootScopeRow != InvalidRowHandle)
224   Завершает вызов без значения
226 Записывает в RootScopeRow значение AddScopeRow(TEXT("Root"))
227 Вызывает Scope::SetCurrentScope(RootScopeRow)
```

<a id="sym-234371"></a>

## UE::Editor::DataStorage::FScopeSystem::FScopeSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 19 · prototype

```
UE::Editor::DataStorage::FScopeSystem::FScopeSystem(ICoreProvider & InDataStorage)
```

[Разбор связанной реализации](symbols-0235.md#sym-234352)

<a id="sym-234372"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 21 · prototype

```
RowHandle UE::Editor::DataStorage::FScopeSystem::AddScopeRow()
```

[Разбор связанной реализации](symbols-0235.md#sym-234354)

<a id="sym-234373"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 22 · prototype

```
RowHandle UE::Editor::DataStorage::FScopeSystem::AddScopeRow(FStringView Label)
```

[Разбор связанной реализации](symbols-0235.md#sym-234355)

<a id="sym-234374"></a>

## UE::Editor::DataStorage::FScopeSystem::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 23 · prototype

```
RowHandle UE::Editor::DataStorage::FScopeSystem::AddScopeRow(FStringView Label,RowHandle Parent)
```

[Разбор связанной реализации](symbols-0235.md#sym-234358)

<a id="sym-234375"></a>

## UE::Editor::DataStorage::FScopeSystem::RemoveScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 24 · prototype

```
void UE::Editor::DataStorage::FScopeSystem::RemoveScopeRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234359)

<a id="sym-234376"></a>

## UE::Editor::DataStorage::FScopeSystem::SetParentScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 25 · prototype

```
void UE::Editor::DataStorage::FScopeSystem::SetParentScope(RowHandle Child,RowHandle Parent)
```

[Разбор связанной реализации](symbols-0235.md#sym-234360)

<a id="sym-234377"></a>

## UE::Editor::DataStorage::FScopeSystem::GetParentScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 26 · prototype

```
RowHandle UE::Editor::DataStorage::FScopeSystem::GetParentScope(RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234361)

<a id="sym-234378"></a>

## UE::Editor::DataStorage::FScopeSystem::GetScopeDataRaw

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 27 · prototype

```
const void * UE::Editor::DataStorage::FScopeSystem::GetScopeDataRaw(RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234362)

<a id="sym-234379"></a>

## UE::Editor::DataStorage::FScopeSystem::GetScopeDataVersion

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 28 · prototype

```
Scope::FScopeDataVersion UE::Editor::DataStorage::FScopeSystem::GetScopeDataVersion(RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234367)

<a id="sym-234380"></a>

## UE::Editor::DataStorage::FScopeSystem::SetScopeData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 29 · prototype

```
Scope::FScopeDataVersion UE::Editor::DataStorage::FScopeSystem::SetScopeData(RowHandle Row,const UScriptStruct * ColumnType,ColumnCreationCallbackRef Initializer,ColumnCopyOrMoveCallback Relocator)
```

[Разбор связанной реализации](symbols-0235.md#sym-234365)

<a id="sym-234381"></a>

## UE::Editor::DataStorage::FScopeSystem::RemoveScopeData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 31 · prototype

```
bool UE::Editor::DataStorage::FScopeSystem::RemoveScopeData(RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234366)

<a id="sym-234382"></a>

## UE::Editor::DataStorage::FScopeSystem::GetAllVisibleScopeColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 32 · prototype

```
TArray<const UScriptStruct * > UE::Editor::DataStorage::FScopeSystem::GetAllVisibleScopeColumns(RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234363)

<a id="sym-234383"></a>

## UE::Editor::DataStorage::FScopeSystem::GetScopeHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 33 · prototype

```
FHierarchyHandle UE::Editor::DataStorage::FScopeSystem::GetScopeHierarchy()
```

[Разбор связанной реализации](symbols-0235.md#sym-234368)

<a id="sym-234384"></a>

## UE::Editor::DataStorage::FScopeSystem::GetRootScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 34 · prototype

```
RowHandle UE::Editor::DataStorage::FScopeSystem::GetRootScope() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234369)

<a id="sym-234385"></a>

## UE::Editor::DataStorage::FScopeSystem::InitRootScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 35 · prototype

```
void UE::Editor::DataStorage::FScopeSystem::InitRootScope()
```

[Разбор связанной реализации](symbols-0235.md#sym-234370)

<a id="sym-234386"></a>

## UE::Editor::DataStorage::FScopeSystem::GetOrCreateScopeTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/Scope/TypedElementScopeSystem.h, строка 38 · prototype

```
TableHandle UE::Editor::DataStorage::FScopeSystem::GetOrCreateScopeTable()
```

[Разбор связанной реализации](symbols-0235.md#sym-234353)

<a id="sym-234387"></a>

## UE::Editor::DataStorage::FTableManager::FTableManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 17 · function

```
UE::Editor::DataStorage::FTableManager::FTableManager(FMassEntityManager & InMassEntityManager,FDynamicColumnGenerator & InDynamicColumns)
```

AST · строки 17–22

```
18 Инициализирует — : MassEntityManager(InMassEntityManager) , DynamicColumns(InDynamicColumns)
21 Записывает в OnNewArchetypeEventHandle значение InMassEntityManager.GetOnNewArchetypeEvent().AddRaw(this, &FTableManager::OnNewArchetype)
```

<a id="sym-234388"></a>

## UE::Editor::DataStorage::FTableManager::~FTableManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 24 · function

```
UE::Editor::DataStorage::FTableManager::~FTableManager()
```

AST · строки 24–28

```
26 Вызывает MassEntityManager.GetOnNewArchetypeEvent().Remove(OnNewArchetypeEventHandle)
27 Вызывает Clear()
```

<a id="sym-234389"></a>

## UE::Editor::DataStorage::FTableManager::Clear

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 30 · function

```
void UE::Editor::DataStorage::FTableManager::Clear()
```

AST · строки 30–35

```
32 Вызывает Tables.Reset()
33 Вызывает NameLookup.Reset()
34 Вызывает MassLookup.Reset()
```

<a id="sym-234390"></a>

## UE::Editor::DataStorage::FTableManager::IsTableValid

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 37 · function

```
bool UE::Editor::DataStorage::FTableManager::IsTableValid(TableHandle Table) const
```

AST · строки 37–40

```
39 Возвращает Table != InvalidTableHandle && Table < Tables.Num()
```

<a id="sym-234391"></a>

## UE::Editor::DataStorage::FTableManager::Register

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 42 · function

```
TableHandle UE::Editor::DataStorage::FTableManager::Register(TConstArrayView<const UScriptStruct * > ColumnList,const FName & TableName)
```

Возвращает результат Register с аргументами ColumnList, TableName, {}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Register(ColumnList, TableName, {})
```

<a id="sym-234392"></a>

## UE::Editor::DataStorage::FTableManager::Register

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 47 · function

```
TableHandle UE::Editor::DataStorage::FTableManager::Register(TConstArrayView<const UScriptStruct * > ColumnList,const FName & TableName,FTableRegistrationOptions Options)
```

AST · строки 47–104

```
50 Вызывает checkf(!NameLookup.Contains(TableName), TEXT("Table '%s' has already been registered with the editor data storage."), *TableName.ToString())
52 Объявляет — TableHandle Result = Tables.Num();
54 Объявляет — ETableType Type;
55 Объявляет — FMassArchetypeCompositionDescriptor Composition;
56 Если (IsTableValid(Options.SourceTable))
58   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Options.SourceTable);
59   Объявляет — FTableInfo& TableInfo = Tables[TableHandleAsIndex];
60   Вызывает TableInfo.Derivatives.Add(Result)
61   Записывает в Composition значение MassEntityManager.GetArchetypeComposition(TableInfo.Archetype)
62   Вызывает RemoveTableTag(Composition)
63   Записывает в Type значение ETableType::Derivative
65   Вызывает UE_LOGF(LogEditorDataStorage, VeryVerbose, "New table derivative '%ls' from template '%ls", *TableName.ToString(), *TableInfo.Name.ToString())
69 Иначе
71   Записывает в Type значение ETableType::Declared
73   Вызывает UE_LOGF(LogEditorDataStorage, VeryVerbose, "New table declared '%ls'", *TableName.ToString())
76 Объявляет — FMassArchetypeCreationParams ArchetypeCreationParams;
77 Записывает в ArchetypeCreationParams.DebugName значение TableName
78 Записывает в ArchetypeCreationParams.ChunkMemorySize значение Options.MemorySize == 0 ? GetTableChunkSize(TableName) : Options.MemorySize
80 Перебор — for (const UScriptStruct* Column : ColumnList)
82   Вызывает Composition.Add(Column)
85 Объявляет — const UScriptStruct* TableTag = DynamicColumns.GenerateColumn(*FTableDynamicTag::StaticStruct(), TableName).Type;
86 Вызывает checkf(TableTag, TEXT("Failed to generate table tag for table '%s'"), *TableName.ToString())
87 Вызывает Composition.Add(TableTag)
89 Записывает в bRegisteringNewTable значение true
90 Объявляет — FMassArchetypeHandle Archetype = MassEntityManager.CreateArchetype(Composition, ArchetypeCreationParams);
91 Записывает в bRegisteringNewTable значение false
93 Вызывает Tables.Emplace(FTableInfo { .Archetype = Archetype, .Name = TableName, .Type = Type, .Tag = TNonNullPtr<const UScriptStruct>(TableTag), .Parent = Options.SourceTable, })
101 Вызывает NameLookup.Add(TableName, Result)
102 Вызывает MassLookup.Add(Archetype, Result)
103 Возвращает Result
```

<a id="sym-234393"></a>

## UE::Editor::DataStorage::FTableManager::Find

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 106 · function

```
TableHandle UE::Editor::DataStorage::FTableManager::Find(const FName & Name) const
```

AST · строки 106–110

```
108 Объявляет — const TableHandle* TableHandle = NameLookup.Find(Name);
109 Возвращает TableHandle ? *TableHandle : InvalidTableHandle
```

<a id="sym-234394"></a>

## UE::Editor::DataStorage::FTableManager::Find

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 112 · function

```
TableHandle UE::Editor::DataStorage::FTableManager::Find(const FMassArchetypeHandle & Archetype) const
```

AST · строки 112–116

```
114 Объявляет — const TableHandle* TableHandle = MassLookup.Find(Archetype);
115 Возвращает TableHandle ? *TableHandle : InvalidTableHandle
```

<a id="sym-234395"></a>

## UE::Editor::DataStorage::FTableManager::Find

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 118 · function

```
TableHandle UE::Editor::DataStorage::FTableManager::Find(RowHandle Row) const
```

AST · строки 118–121

```
120 Возвращает Find(MassEntityManager.GetArchetypeForEntity(FMassEntityHandle::FromNumber(Row)))
```

<a id="sym-234396"></a>

## UE::Editor::DataStorage::FTableManager::GetTagForTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 123 · function

```
const UScriptStruct * UE::Editor::DataStorage::FTableManager::GetTagForTable(TableHandle Table) const
```

AST · строки 123–134

```
125 Если (IsTableValid(Table))
127   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
128   Возвращает Tables[TableHandleAsIndex].Tag
130 Иначе
132   Возвращает nullptr
```

<a id="sym-234397"></a>

## UE::Editor::DataStorage::FTableManager::List

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 136 · function

```
void UE::Editor::DataStorage::FTableManager::List(TFunctionRef<void (TableHandle)> Callback) const
```

AST · строки 136–143

```
138 Объявляет — int32 TableCount = Tables.Num();
139 Цикл — for (int32 Table = 0; Table < TableCount; Table++)
141   Вызывает Callback(Table)
```

<a id="sym-234398"></a>

## UE::Editor::DataStorage::FTableManager::List

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 145 · function

```
void UE::Editor::DataStorage::FTableManager::List(ETableType TableType,TFunctionRef<void (TableHandle)> Callback) const
```

AST · строки 145–156

```
147 Объявляет — int32 Table = 0;
148 Перебор — for (const FTableInfo& TableInfo : Tables)
150   Если (TableInfo.Type == TableType)
152     Вызывает Callback(Table)
154   Операция — Table++
```

<a id="sym-234399"></a>

## UE::Editor::DataStorage::FTableManager::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 158 · function

```
void UE::Editor::DataStorage::FTableManager::ListColumns(TableHandle Table,TFunctionRef<bool (const UScriptStruct *)> Callback) const
```

AST · строки 158–165

```
160 Если (IsTableValid(Table))
162   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
163   Вызывает MassEntityManager.ForEachArchetypeElementType(Tables[TableHandleAsIndex].Archetype, Callback)
```

<a id="sym-234400"></a>

## UE::Editor::DataStorage::FTableManager::HasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 167 · function

```
bool UE::Editor::DataStorage::FTableManager::HasColumns(TableHandle Table,TConstArrayView<const UScriptStruct * > Columns) const
```

AST · строки 167–186

```
169 Если (IsTableValid(Table))
171   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
172   Объявляет — FMassArchetypeCompositionDescriptor Composition = MassEntityManager.GetArchetypeComposition(Tables[TableHandleAsIndex].Archetype);
173   Перебор — for (const UScriptStruct* Column : Columns)
175     Если (!Composition.Contains(Column))
177       Возвращает false
180   Возвращает true
182 Иначе
184   Возвращает false
```

<a id="sym-234401"></a>

## UE::Editor::DataStorage::FTableManager::GetInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 188 · function

```
FTableInfoView UE::Editor::DataStorage::FTableManager::GetInfo(TableHandle Table) const
```

AST · строки 188–207

```
190 Если (IsTableValid(Table))
192   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
193   Объявляет — const FTableInfo& Info = Tables[TableHandleAsIndex];
194   Возвращает FTableInfoView { .Variants = Info.Variants, .Derivatives = Info.Derivatives, .Name = Info.Name, .Type = Info.Type, .Parent = Info.Parent }
203 Иначе
205   Возвращает FTableInfoView()
```

<a id="sym-234402"></a>

## UE::Editor::DataStorage::FTableManager::ListRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 209 · function

```
void UE::Editor::DataStorage::FTableManager::ListRows(TableHandle Table,TFunctionRef<void (FRowHandleArrayView)> Callback) const
```

AST · строки 209–219

```
211 Если (FMassArchetypeHandle Archetype = GetArchetype(Table); Archetype.IsValid())
213   Вызывает MassEntityManager.ForEachArchetypeChunkEntityList(Archetype, [&Callback](TConstArrayView<FMassEntityHandle> EntityHandles) { Callback(FRowHandleArrayView(MassEntitiesToRowsConversion(EntityHandles), FRowHandleArrayView::EFlags::IsUnique)); })
```

<a id="sym-234403"></a>

## UE::Editor::DataStorage::FTableManager::ListRows::__anon0537fa5e0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 215 · function

```
UE::Editor::DataStorage::FTableManager::ListRows::__anon0537fa5e0102(TConstArrayView<FMassEntityHandle> EntityHandles)
```

Лямбда AST · строки 215–217

```
214 Захват лямбды — [&Callback]
216 Вызывает Callback(FRowHandleArrayView(MassEntitiesToRowsConversion(EntityHandles), FRowHandleArrayView::EFlags::IsUnique))
```

<a id="sym-234404"></a>

## UE::Editor::DataStorage::FTableManager::RegisterForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 221 · function

```
void UE::Editor::DataStorage::FTableManager::RegisterForeignKey(TableHandle Table,const FName & Domain,Queries::TConstQueryFunction<FForeignKey> KeyConstructor)
```

AST · строки 221–228

```
223 Если (IsTableValid(Table))
225   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
226   Записывает в Tables[TableHandleAsIndex].ForeignKeyConstructors.FindOrAdd(Domain) значение MoveTemp(KeyConstructor)
```

<a id="sym-234405"></a>

## UE::Editor::DataStorage::FTableManager::BuildForeignKeys

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 230 · function

```
Queries::EFlowControl UE::Editor::DataStorage::FTableManager::BuildForeignKeys(TArrayView<FForeignKey> Results,const FName & Domain,Queries::TForwardingConstQueryContext<Queries::CurrentTableInfo> Contract,Queries::IQueryFunctionResponse & Response) const
```

AST с фрагментами · строки 230–279

```
233 Объявляет — using namespace UE::Editor::DataStorage::Queries;
235 Операция — struct FQueryResult : TResult<FForeignKey> { TArrayView<FForeignKey> Results; int32 Index = 0; virtual void Add(RowHandle, FForeignKey Key) override { Results[Index++] = MoveTemp(Key); } }
245 Объявляет — FQueryResult QueryResult;
246 Записывает в QueryResult.Results значение Results
248 Объявляет — TableHandle Table = Contract.GetCurrentTable();
249 Если (IsTableValid(Table))
251   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
252   Объявляет — const FTableInfo* TableInfo = &Tables[TableHandleAsIndex];
253   Объявляет — const TConstQueryFunction<FForeignKey>* KeyConstructor = TableInfo->ForeignKeyConstructors.Find(Domain);
254   Цикл с условием — while(true)
256     Если (KeyConstructor)
258       Возвращает KeyConstructor->Call< EFunctionCallConfig::VerifyCapabilityCompatibility | EFunctionCallConfig::ReportCapabilityCompatibility | EFunctionCallConfig::VerifyColumns >(QueryResult, Contract, Response)
264     Иначе
264       Если (IsTableValid(TableInfo->Parent))
266         Записывает в TableHandleAsIndex значение ConvertTableHandleToIndex(TableInfo->Parent)
267         Вызывает checkf(TableHandleAsIndex < Tables.Num(), TEXT("Unable to retrieve internal archetype in editor storage because table handle %" PRIu64 " is invalid."), Table)
269         Записывает в TableInfo значение &Tables[TableHandleAsIndex]
270         Записывает в KeyConstructor значение TableInfo->ForeignKeyConstructors.Find(Domain)
272       Иначе
274         Выходит из ближайшего цикла или switch — break;
278 Возвращает Queries::EFlowControl::Break
```

<a id="sym-234406"></a>

## UE::Editor::DataStorage::FTableManager::BuildForeignKeys::FQueryResult::Add

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 239 · function

```
void UE::Editor::DataStorage::FTableManager::BuildForeignKeys::FQueryResult::Add(RowHandle,FForeignKey Key)
```

AST · строки 239–242

```
241 Записывает в Results[Index++] значение MoveTemp(Key)
```

<a id="sym-234407"></a>

## UE::Editor::DataStorage::FTableManager::ListForeignKeyDomains

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 281 · function

```
void UE::Editor::DataStorage::FTableManager::ListForeignKeyDomains(TableHandle Table,bool bIncludeParents,TFunctionRef<void (const FName &)> Callback) const
```

AST · строки 281–296

```
283 Операция — using ForeignKeyMapConstIterator = FTableInfo::ForeignKeyMap::TConstIterator;
285 Цикл с условием — while (IsTableValid(Table))
287   Объявляет — int32 TableHandleAsIndex = ConvertTableHandleToIndex(Table);
288   Объявляет — const FTableInfo& TableInfo = Tables[TableHandleAsIndex];
289   Цикл — for (ForeignKeyMapConstIterator It = TableInfo.ForeignKeyConstructors.CreateConstIterator(); It; ++It)
291     Вызывает Callback(It.Key())
294   Записывает в Table значение bIncludeParents ? TableInfo.Parent : InvalidTableHandle
```

<a id="sym-234408"></a>

## UE::Editor::DataStorage::FTableManager::GetArchetype

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 298 · function

```
FMassArchetypeHandle UE::Editor::DataStorage::FTableManager::GetArchetype(TableHandle Table) const
```

AST · строки 298–303

```
300 Возвращает IsTableValid(Table) ? Tables[ConvertTableHandleToIndex(Table)].Archetype : FMassArchetypeHandle()
```

<a id="sym-234409"></a>

## UE::Editor::DataStorage::FTableManager::OnNewArchetype

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 305 · function

```
void UE::Editor::DataStorage::FTableManager::OnNewArchetype(const FMassArchetypeHandle & Archetype)
```

AST · строки 305–371

```
307 Если (!bRegisteringNewTable)
309   Объявляет — const UScriptStruct* TableTag = nullptr;
310   Объявляет — const UScriptStruct* RelationTag = nullptr;
312   Объявляет — FMassArchetypeCompositionDescriptor Composition = MassEntityManager.GetArchetypeComposition(Archetype);
313   Объявляет — const FMassElementBitSet& Columns = Composition.GetElementsBitSet();
314   Вызывает Columns.ExportTypes([&TableTag, &RelationTag](const UScriptStruct* Type) { if (Type->IsChildOf(FTableDynamicTag::StaticStruct())) { TableTag = Type; return false; } if (Type->IsChildOf(FMassRelation::StaticStruct())) { RelationTag = Type; } return true; })
332   Если (!TableTag && RelationTag)
334     Объявляет — FName ParentFName = FName(RelationTag->GetName());
335     Объявляет — TableHandle Parent = Find(ParentFName);
336     Если (IsTableValid(Parent))
338       Объявляет — int32 NewTable = Tables.Emplace(FTableInfo { .Archetype = Archetype, .Name = ParentFName, .Type = ETableType::Variant, .Tag = RelationTag, .Parent = Parent });
346       Вызывает MassLookup.Add(Archetype, NewTable)
347       Вызывает Tables[ConvertTableHandleToIndex(Parent)].Variants.Add(NewTable)
348       Вызывает UE_LOGF(LogEditorDataStorage, VeryVerbose, "New relation table variant for '%ls'", *ParentFName.ToString())
350     Завершает вызов без значения
353   Вызывает checkf(TableTag, TEXT("Expected a table tag to be on a variant archetype. This function shouldn't be called on new archetypes."))
354   Объявляет — const FString& ParentName = TableTag->GetMetaData(TEXT("EditorDataStorage_DerivedFromDynamicTemplate"));
355   Объявляет — FName ParentFName = FName(ParentName);
356   Объявляет — TableHandle Parent = Find(ParentFName);
357   Вызывает checkf(IsTableValid(Parent), TEXT("Unable to register a table variant because parent table '%s' wasn't found."), *ParentName)
358   Объявляет — int32 NewTable = Tables.Emplace(FTableInfo { .Archetype = Archetype, .Name = ParentFName, .Type = ETableType::Variant, .Tag = TNonNullPtr<const UScriptStruct>(TableTag), .Parent = Parent, });
366   Объявляет — TableHandle Variant = MassLookup.Add(Archetype, NewTable);
367   Вызывает Tables[ConvertTableHandleToIndex(Parent)].Variants.Add(NewTable)
369   Вызывает UE_LOGF(LogEditorDataStorage, VeryVerbose, "New table variant for '%ls'", *ParentName)
```

<a id="sym-234410"></a>

## UE::Editor::DataStorage::FTableManager::OnNewArchetype::__anon0537fa5e0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 315 · function

```
UE::Editor::DataStorage::FTableManager::OnNewArchetype::__anon0537fa5e0202(const UScriptStruct* Type)
```

Лямбда AST · строки 315–326

```
314 Захват лямбды — [&TableTag, &RelationTag]
316 Если (Type->IsChildOf(FTableDynamicTag::StaticStruct()))
318   Записывает в TableTag значение Type
319   Возвращает false
321 Если (Type->IsChildOf(FMassRelation::StaticStruct()))
323   Записывает в RelationTag значение Type
325 Возвращает true
```

<a id="sym-234411"></a>

## UE::Editor::DataStorage::FTableManager::ConvertTableHandleToIndex

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 373 · function

```
int32 UE::Editor::DataStorage::FTableManager::ConvertTableHandleToIndex(const TableHandle InTableHandle) const
```

AST с фрагментами · строки 373–381

```
375 Вызывает checkf( InTableHandle != InvalidTableHandle && (InTableHandle <= static_cast<TableHandle>(std::numeric_limits<int32>::max()) && InTableHandle >= 0), TEXT("Invalid editor data storage table handle: %" PRIu64 "."), InTableHandle)
380 Возвращает static_cast<int32>(InTableHandle)
```

<a id="sym-234412"></a>

## UE::Editor::DataStorage::FTableManager::GetTableChunkSize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 383 · function

```
int32 UE::Editor::DataStorage::FTableManager::GetTableChunkSize(const FName & TableName) const
```

AST · строки 383–390

```
385 Объявляет — const UEditorDataStorageSettings* Settings = GetDefault<UEditorDataStorageSettings>();
386 Объявляет — const EChunkMemorySize* TableSpecificSize = Settings->TableSpecificChunkMemorySize.Find(TableName);
387 Возвращает TableSpecificSize ? static_cast<int32>(*TableSpecificSize) : static_cast<int32>(Settings->ChunkMemorySize)
```

<a id="sym-234413"></a>

## UE::Editor::DataStorage::FTableManager::RemoveTableTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 392 · function

```
void UE::Editor::DataStorage::FTableManager::RemoveTableTag(FMassArchetypeCompositionDescriptor & Composition)
```

AST · строки 392–404

```
394 Объявляет — FMassElementBitSet& Columns = Composition.GetElementsBitSet();
395 Вызывает Columns.ExportTypes([&Columns](const UScriptStruct* TagType) { if (TagType->IsChildOf(FTableDynamicTag::StaticStruct())) { Columns.Remove(TagType); return false; } return true; })
```

<a id="sym-234414"></a>

## UE::Editor::DataStorage::FTableManager::RemoveTableTag::__anon0537fa5e0302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.cpp, строка 396 · function

```
UE::Editor::DataStorage::FTableManager::RemoveTableTag::__anon0537fa5e0302(const UScriptStruct* TagType)
```

Лямбда AST · строки 396–403

```
395 Захват лямбды — [&Columns]
397 Если (TagType->IsChildOf(FTableDynamicTag::StaticStruct()))
399   Вызывает Columns.Remove(TagType)
400   Возвращает false
402 Возвращает true
```

<a id="sym-234415"></a>

## UE::Editor::DataStorage::FTableManager::FTableManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 41 · prototype

```
UE::Editor::DataStorage::FTableManager::FTableManager(FMassEntityManager & InMassEntityManager,FDynamicColumnGenerator & InDynamicColumns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234387)

<a id="sym-234416"></a>

## UE::Editor::DataStorage::FTableManager::~FTableManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 42 · prototype

```
UE::Editor::DataStorage::FTableManager::~FTableManager()
```

[Разбор связанной реализации](symbols-0235.md#sym-234388)

<a id="sym-234417"></a>

## UE::Editor::DataStorage::FTableManager::Clear

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 44 · prototype

```
void UE::Editor::DataStorage::FTableManager::Clear()
```

[Разбор связанной реализации](symbols-0235.md#sym-234389)

<a id="sym-234418"></a>

## UE::Editor::DataStorage::FTableManager::Register

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 46 · prototype

```
TableHandle UE::Editor::DataStorage::FTableManager::Register(TConstArrayView<const UScriptStruct * > ColumnList,const FName & TableName)
```

[Разбор связанной реализации](symbols-0235.md#sym-234391)

<a id="sym-234419"></a>

## UE::Editor::DataStorage::FTableManager::Register

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 47 · prototype

```
TableHandle UE::Editor::DataStorage::FTableManager::Register(TConstArrayView<const UScriptStruct * > ColumnList,const FName & TableName,FTableRegistrationOptions Options)
```

[Разбор связанной реализации](symbols-0235.md#sym-234392)

<a id="sym-234420"></a>

## UE::Editor::DataStorage::FTableManager::IsTableValid

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 50 · prototype

```
bool UE::Editor::DataStorage::FTableManager::IsTableValid(TableHandle Table) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234390)

<a id="sym-234421"></a>

## UE::Editor::DataStorage::FTableManager::Find

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 52 · prototype

```
TableHandle UE::Editor::DataStorage::FTableManager::Find(const FName & TableName) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234393)

<a id="sym-234422"></a>

## UE::Editor::DataStorage::FTableManager::Find

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 53 · prototype

```
TableHandle UE::Editor::DataStorage::FTableManager::Find(const FMassArchetypeHandle & Archetype) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234394)

<a id="sym-234423"></a>

## UE::Editor::DataStorage::FTableManager::Find

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 54 · prototype

```
TableHandle UE::Editor::DataStorage::FTableManager::Find(RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234395)

<a id="sym-234424"></a>

## UE::Editor::DataStorage::FTableManager::GetTagForTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 56 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FTableManager::GetTagForTable(TableHandle Table) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234396)

<a id="sym-234425"></a>

## UE::Editor::DataStorage::FTableManager::List

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 58 · prototype

```
void UE::Editor::DataStorage::FTableManager::List(TFunctionRef<void (TableHandle)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234397)

<a id="sym-234426"></a>

## UE::Editor::DataStorage::FTableManager::List

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 59 · prototype

```
void UE::Editor::DataStorage::FTableManager::List(ETableType TableType,TFunctionRef<void (TableHandle)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234398)

<a id="sym-234427"></a>

## UE::Editor::DataStorage::FTableManager::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 61 · prototype

```
void UE::Editor::DataStorage::FTableManager::ListColumns(TableHandle Table,TFunctionRef<bool (const UScriptStruct *)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234399)

<a id="sym-234428"></a>

## UE::Editor::DataStorage::FTableManager::HasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 62 · prototype

```
bool UE::Editor::DataStorage::FTableManager::HasColumns(TableHandle Table,TConstArrayView<const UScriptStruct * > Columns) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234400)

<a id="sym-234429"></a>

## UE::Editor::DataStorage::FTableManager::GetInfo

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 64 · prototype

```
FTableInfoView UE::Editor::DataStorage::FTableManager::GetInfo(TableHandle Table) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234401)

<a id="sym-234430"></a>

## UE::Editor::DataStorage::FTableManager::ListRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 65 · prototype

```
void UE::Editor::DataStorage::FTableManager::ListRows(TableHandle Table,TFunctionRef<void (FRowHandleArrayView)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234402)

<a id="sym-234431"></a>

## UE::Editor::DataStorage::FTableManager::RegisterForeignKey

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 67 · prototype

```
void UE::Editor::DataStorage::FTableManager::RegisterForeignKey(TableHandle Table,const FName & Domain,Queries::TConstQueryFunction<FForeignKey> KeyConstructor)
```

[Разбор связанной реализации](symbols-0235.md#sym-234404)

<a id="sym-234432"></a>

## UE::Editor::DataStorage::FTableManager::BuildForeignKeys

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 68 · prototype

```
Queries::EFlowControl UE::Editor::DataStorage::FTableManager::BuildForeignKeys(TArrayView<FForeignKey> Results,const FName & Domain,Queries::TForwardingConstQueryContext<Queries::CurrentTableInfo> Contract,Queries::IQueryFunctionResponse & Response) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234405)

<a id="sym-234433"></a>

## UE::Editor::DataStorage::FTableManager::ListForeignKeyDomains

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 70 · prototype

```
void UE::Editor::DataStorage::FTableManager::ListForeignKeyDomains(TableHandle Table,bool bIncludeParents,TFunctionRef<void (const FName &)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234407)

<a id="sym-234434"></a>

## UE::Editor::DataStorage::FTableManager::GetArchetype

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 72 · prototype

```
FMassArchetypeHandle UE::Editor::DataStorage::FTableManager::GetArchetype(TableHandle Table) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234408)

<a id="sym-234435"></a>

## UE::Editor::DataStorage::FTableManager::OnNewArchetype

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 89 · prototype

```
void UE::Editor::DataStorage::FTableManager::OnNewArchetype(const FMassArchetypeHandle & Archetype)
```

[Разбор связанной реализации](symbols-0235.md#sym-234409)

<a id="sym-234436"></a>

## UE::Editor::DataStorage::FTableManager::ConvertTableHandleToIndex

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 91 · prototype

```
int32 UE::Editor::DataStorage::FTableManager::ConvertTableHandleToIndex(const TableHandle InTableHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234411)

<a id="sym-234437"></a>

## UE::Editor::DataStorage::FTableManager::GetTableChunkSize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 92 · prototype

```
int32 UE::Editor::DataStorage::FTableManager::GetTableChunkSize(const FName & TableName) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234412)

<a id="sym-234438"></a>

## UE::Editor::DataStorage::FTableManager::RemoveTableTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TableManager.h, строка 93 · prototype

```
void UE::Editor::DataStorage::FTableManager::RemoveTableTag(FMassArchetypeCompositionDescriptor & Composition)
```

[Разбор связанной реализации](symbols-0235.md#sym-234413)

<a id="sym-234439"></a>

## __anon402f5ca00102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 56 · function

```
__anon402f5ca00102(FOutputDevice& Output)
```

Лямбда AST · строки 56–62

```
55 Захват лямбды — []
57 Объявляет — using namespace UE::Editor::DataStorage;
58 Если (ICoreProvider* DataStorage = GetMutableDataStorageFeature<ICoreProvider>(StorageFeatureName))
60   Вызывает DataStorage->DebugPrintQueryCallbacks(Output)
```

<a id="sym-234440"></a>

## __anon402f5ca00202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 68 · function

```
__anon402f5ca00202(FOutputDevice& Output)
```

Лямбда AST · строки 68–91

```
67 Захват лямбды — []
69 Вызывает Output.Log(TEXT("The Editor Data Storage supports the following columns:"))
71 Цикл — for (TObjectIterator<const UScriptStruct> It; It; ++It)
73   Если (UE::Mass::IsA<FMassFragment>(*It) || UE::Mass::IsA<FMassTag>(*It))
75     Объявляет — int32 StructureSize = It->GetStructureSize();
76     Если (StructureSize >= 1024 * 1024)
78       Вызывает Output.Logf(TEXT("    [%6.2f mib] %s"), static_cast<float>(StructureSize) / (1024.0f * 1024.0f), *It->GetFullName())
80     Иначе
80       Если (StructureSize >= 1024)
82         Вызывает Output.Logf(TEXT("    [%6.2f kib] %s"), static_cast<float>(StructureSize) / 1024.0f, *It->GetFullName())
84       Иначе
86         Вызывает Output.Logf(TEXT("    [%6i b  ] %s"), StructureSize, *It->GetFullName())
90 Вызывает Output.Log(TEXT("End of Typed Elements Data Storage supported column list."))
```

<a id="sym-234441"></a>

## UE::Editor::DataStorage::Private::ColumnsToBitSetsResult::MustUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 118 · function

```
bool UE::Editor::DataStorage::Private::ColumnsToBitSetsResult::MustUpdate() const
```

AST · строки 118–118

```
118 Возвращает bMustUpdateFragments || bMustUpdateTags
```

<a id="sym-234442"></a>

## UE::Editor::DataStorage::Private::ColumnsToBitSets

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 121 · function

```
void UE::Editor::DataStorage::Private::ColumnsToBitSets(TConstArrayView<const UScriptStruct * > Columns,FMassElementBitSet & Elements)
```

AST · строки 121–127

```
123 Перебор — for (const UScriptStruct* ColumnType : Columns)
125   Вызывает Elements.Add(ColumnType)
```

<a id="sym-234443"></a>

## UE::Editor::DataStorage::Private::ColumnsToBitSets

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 129 · function

```
FMassElementBitSet UE::Editor::DataStorage::Private::ColumnsToBitSets(TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 129–134

```
131 Объявляет — FMassElementBitSet Result;
132 Вызывает ColumnsToBitSets(Columns, Result)
133 Возвращает Result
```

<a id="sym-234444"></a>

## UE::Editor::DataStorage::Private::ColumnsToBitSets

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 136 · function

```
ColumnsToBitSetsResult UE::Editor::DataStorage::Private::ColumnsToBitSets(TConstArrayView<const UScriptStruct * > Columns,FMassFragmentBitSet & Fragments,FMassTagBitSet & Tags)
```

AST · строки 136–154

```
138 Объявляет — ColumnsToBitSetsResult Result;
140 Перебор — for (const UScriptStruct* ColumnType : Columns)
142   Если (UE::Mass::IsA<FMassFragment>(ColumnType))
144     Вызывает Fragments.Add(ColumnType)
145     Записывает в Result.bMustUpdateFragments значение true
147   Иначе
147     Если (UE::Mass::IsA<FMassTag>(ColumnType))
149       Вызывает Tags.Add(ColumnType)
150       Записывает в Result.bMustUpdateTags значение true
153 Возвращает Result
```

<a id="sym-234445"></a>

## UEditorDataStorage::FActiveCallScope::FActiveCallScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 157 · function

```
UEditorDataStorage::FActiveCallScope::FActiveCallScope(const UEditorDataStorage & Owner)
```

Границы Ctags · строки 157–161

```
160 Операция — Owner.ActiveCallsCount++
```

<a id="sym-234446"></a>

## UEditorDataStorage::FActiveCallScope::~FActiveCallScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 163 · function

```
UEditorDataStorage::FActiveCallScope::~FActiveCallScope()
```

Границы Ctags · строки 163–170

```
165 Операция — Owner.ActiveCallsCount--
166 Если (Owner.ActiveCallsCount == 0)
168   Вызывает Owner.Environment->FlushCommands()
```

<a id="sym-234447"></a>

## UEditorDataStorage::~UEditorDataStorage

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 172 · function

```
UEditorDataStorage::~UEditorDataStorage()
```

Передаёт управление UE_LOGF с аргументами LogEditorDataStorage, Log, "Destroyed TEDS Core.". Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Destroyed TEDS Core.")
```

<a id="sym-234448"></a>

## UEditorDataStorage::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 177 · function

```
void UEditorDataStorage::Initialize()
```

AST · строки 177–248

```
179 Объявляет — using namespace UE::Editor::DataStorage;
181 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Initializing TEDS Core.")
183 Объявляет — UMassEntityEditorSubsystem* Mass = UMassEntityEditorSubsystem::Get();
184 Вызывает check(Mass)
185 Записывает в OnPreMassTickHandle значение Mass->GetOnPreTickDelegate().AddUObject(this, &UEditorDataStorage::OnPreMassTick)
186 Записывает в OnPostMassTickHandle значение Mass->GetOnPostTickDelegate().AddUObject(this, &UEditorDataStorage::OnPostMassTick)
188 Записывает в ActiveEditorEntityManager значение Mass->GetMutableEntityManager()
189 Записывает в ActiveEditorPhaseManager значение Mass->GetMutablePhaseManager()
190 Если (ActiveEditorEntityManager && ActiveEditorPhaseManager)
192   Записывает в Environment значение MakeShared<FEnvironment>(*this, *ActiveEditorEntityManager, *ActiveEditorPhaseManager)
193   Записывает в ContextEnvironment.Environment значение Environment.Get()
194   Записывает в ContextEnvironment.DirectContext значение this
196   Операция — using PhaseType = std::underlying_type_t<EQueryTickPhase>;
197   Цикл — for (PhaseType PhaseId = 0; PhaseId < static_cast<PhaseType>(EQueryTickPhase::Max); ++PhaseId)
199     Объявляет — EQueryTickPhase Phase = static_cast<EQueryTickPhase>(PhaseId);
200     Объявляет — EMassProcessingPhase MassPhase = FTypedElementQueryProcessorData::MapToMassProcessingPhase(Phase);
202     Вызывает ActiveEditorPhaseManager->GetOnPhaseStart(MassPhase).AddLambda( [this, Phase](float DeltaTime) { PreparePhase(Phase, DeltaTime); })
208     Вызывает ActiveEditorPhaseManager->GetOnPhaseEnd(MassPhase).AddLambda( [this, Phase](float DeltaTime) { FinalizePhase(Phase, DeltaTime); })
215     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage), Phase, {}, {}, EExecutionMode::Threaded)
219     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::Default), Phase, {}, GetQueryTickGroupName(EQueryTickGroups::SyncExternalToDataStorage), EExecutionMode::Threaded)
223     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::PreUpdate), Phase, {}, GetQueryTickGroupName(EQueryTickGroups::Default), EExecutionMode::Threaded)
225     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::Update), Phase, {}, GetQueryTickGroupName(EQueryTickGroups::PreUpdate), EExecutionMode::Threaded)
227     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::PostUpdate), Phase, {}, GetQueryTickGroupName(EQueryTickGroups::Update), EExecutionMode::Threaded)
231     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::SyncDataStorageToExternal), Phase, {}, GetQueryTickGroupName(EQueryTickGroups::PostUpdate), EExecutionMode::Threaded)
235     Вызывает RegisterTickGroup(GetQueryTickGroupName(EQueryTickGroups::SyncWidgets), Phase, {}, GetQueryTickGroupName(EQueryTickGroups::PostUpdate), EExecutionMode::GameThread /* Needs main thread*/)
243 Объявляет — const UScriptStruct* RelationFragment = FMassRelationFragment::StaticStruct();
244 Вызывает Environment->GetTableManager().Register({&RelationFragment, 1}, TEXT("TEDSRelations"))
247 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Initialized TEDS Core.")
```

<a id="sym-234449"></a>

## UEditorDataStorage::Initialize::__anon402f5ca00302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 204 · function

```
UEditorDataStorage::Initialize::__anon402f5ca00302(float DeltaTime)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this, Phase]
205 Вызывает PreparePhase(Phase, DeltaTime)
```

<a id="sym-234450"></a>

## UEditorDataStorage::Initialize::__anon402f5ca00402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 210 · function

```
UEditorDataStorage::Initialize::__anon402f5ca00402(float DeltaTime)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this, Phase]
211 Вызывает FinalizePhase(Phase, DeltaTime)
```

<a id="sym-234451"></a>

## UEditorDataStorage::PostInitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 250 · function

```
void UEditorDataStorage::PostInitialize()
```

AST · строки 250–252

```
251 Пустое тело функции.
```

<a id="sym-234452"></a>

## UEditorDataStorage::SetFactories

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 254 · function

```
void UEditorDataStorage::SetFactories(TConstArrayView<UClass * > FactoryClasses)
```

AST · строки 254–288

```
256 Вызывает Factories.Reserve(FactoryClasses.Num())
258 Объявляет — UClass* BaseFactoryType = UEditorDataStorageFactory::StaticClass();
260 Перебор — for (UClass* FactoryClass : FactoryClasses)
262   Если (FactoryClass->HasAnyClassFlags(CLASS_Abstract))
264     Переходит к следующей итерации — continue;
266   Если (!FactoryClass->IsChildOf(BaseFactoryType))
268     Переходит к следующей итерации — continue;
270   Объявляет — UEditorDataStorageFactory* Factory = NewObject<UEditorDataStorageFactory>(this, FactoryClass, NAME_None, EObjectFlags::RF_Transient);
271   Вызывает Factories.Add(FFactoryTypePair { .Type = FactoryClass, .Instance = Factory })
278 Вызывает Factories.StableSort( [](const FFactoryTypePair& Lhs, const FFactoryTypePair& Rhs) { return Lhs.Instance->GetOrder() < Rhs.Instance->GetOrder(); })
284 Перебор — for (FFactoryTypePair& Factory : Factories)
286   Вызывает Factory.Instance->PreRegister(*this)
```

<a id="sym-234453"></a>

## UEditorDataStorage::SetFactories::__anon402f5ca00502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 280 · function

```
UEditorDataStorage::SetFactories::__anon402f5ca00502(const FFactoryTypePair& Lhs, const FFactoryTypePair& Rhs)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — []
281 Возвращает Lhs.Instance->GetOrder() < Rhs.Instance->GetOrder()
```

<a id="sym-234454"></a>

## UEditorDataStorage::ResetFactories

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 290 · function

```
void UEditorDataStorage::ResetFactories()
```

AST · строки 290–298

```
292 Цикл — for (int32 Index = Factories.Num() - 1; Index >= 0; --Index)
294   Объявляет — const FFactoryTypePair& Factory = Factories[Index];
295   Вызывает Factory.Instance->PreShutdown(*this)
297 Вызывает Factories.Empty()
```

<a id="sym-234455"></a>

## UEditorDataStorage::CreateFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 300 · function

```
UEditorDataStorage::FactoryIterator UEditorDataStorage::CreateFactoryIterator()
```

Возвращает результат UEditorDataStorage::FactoryIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает UEditorDataStorage::FactoryIterator(this)
```

<a id="sym-234456"></a>

## UEditorDataStorage::CreateFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 305 · function

```
UEditorDataStorage::FactoryConstIterator UEditorDataStorage::CreateFactoryIterator() const
```

Возвращает результат UEditorDataStorage::FactoryConstIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает UEditorDataStorage::FactoryConstIterator(this)
```

<a id="sym-234457"></a>

## UEditorDataStorage::FindFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 310 · function

```
const UEditorDataStorageFactory * UEditorDataStorage::FindFactory(const UClass * FactoryType) const
```

AST · строки 310–320

```
312 Перебор — for (const FFactoryTypePair& Factory : Factories)
314   Если (Factory.Type == FactoryType)
316     Возвращает Factory.Instance
319 Возвращает nullptr
```

<a id="sym-234458"></a>

## UEditorDataStorage::FindFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 322 · function

```
UEditorDataStorageFactory * UEditorDataStorage::FindFactory(const UClass * FactoryType)
```

AST · строки 322–325

```
324 Возвращает const_cast<UEditorDataStorageFactory*>(static_cast<const UEditorDataStorage*>(this)->FindFactory(FactoryType))
```

<a id="sym-234459"></a>

## UEditorDataStorage::Deinitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 327 · function

```
void UEditorDataStorage::Deinitialize()
```

AST · строки 327–336

```
329 Вызывает UE_LOGF(LogEditorDataStorage, Log, "De-initializing TEDS Core.")
331 Вызывает checkf(Factories.IsEmpty(), TEXT("ResetFactories should have been called before deinitialized"))
333 Вызывает Reset()
335 Вызывает UE_LOGF(LogEditorDataStorage, Log, "De-initialized TEDS Core.")
```

<a id="sym-234460"></a>

## UEditorDataStorage::OnPreMassTick

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 338 · function

```
void UEditorDataStorage::OnPreMassTick(float DeltaTime)
```

AST · строки 338–347

```
340 Вызывает checkf(IsAvailable(), TEXT("Typed Element Database was ticked while it's not ready."))
342 Операция — ActiveCallsCount++
343 Вызывает OnUpdateDelegate.Broadcast()
346 Вызывает Environment->GetDirectDeferredCommands().ProcessCommands()
```

<a id="sym-234461"></a>

## UEditorDataStorage::OnPostMassTick

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 349 · function

```
void UEditorDataStorage::OnPostMassTick(float DeltaTime)
```

AST · строки 349–359

```
351 Вызывает checkf(IsAvailable(), TEXT("Typed Element Database was ticked while it's not ready."))
353 Вызывает Environment->NextUpdateCycle()
354 Операция — ActiveCallsCount--
356 Вызывает OnUpdateCompletedDelegate.Broadcast()
358 Вызывает TickCooperativeTasks()
```

<a id="sym-234462"></a>

## UEditorDataStorage::GetActiveMutableEditorEntityManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 361 · function

```
TSharedPtr<FMassEntityManager> UEditorDataStorage::GetActiveMutableEditorEntityManager()
```

AST · строки 361–364

```
363 Возвращает ActiveEditorEntityManager
```

<a id="sym-234463"></a>

## UEditorDataStorage::GetActiveEditorEntityManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 366 · function

```
TSharedPtr<const FMassEntityManager> UEditorDataStorage::GetActiveEditorEntityManager() const
```

AST · строки 366–369

```
368 Возвращает ActiveEditorEntityManager
```

<a id="sym-234464"></a>

## UEditorDataStorage::ReserveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 373 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::ReserveRow()
```

AST · строки 373–378

```
375 Возвращает ActiveEditorEntityManager ? ActiveEditorEntityManager->ReserveEntity().AsNumber() : UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-234465"></a>

## UEditorDataStorage::BatchReserveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 380 · function

```
void UEditorDataStorage::BatchReserveRows(int32 Count,TFunctionRef<void (UE::Editor::DataStorage::RowHandle)> ReservationCallback)
```

AST · строки 380–392

```
382 Если (ActiveEditorEntityManager)
384   Объявляет — TArrayView<FMassEntityHandle> ReservedEntities = Environment->GetScratchBuffer().AllocateZeroInitializedArray<FMassEntityHandle>(Count);
385   Вызывает ActiveEditorEntityManager->BatchReserveEntities(ReservedEntities)
387   Перебор — for (FMassEntityHandle ReservedEntity : ReservedEntities)
389     Вызывает ReservationCallback(ReservedEntity.AsNumber())
```

<a id="sym-234466"></a>

## UEditorDataStorage::BatchReserveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 394 · function

```
void UEditorDataStorage::BatchReserveRows(TArrayView<UE::Editor::DataStorage::RowHandle> ReservedRows)
```

AST · строки 394–402

```
396 Объявляет — using namespace UE::Editor::DataStorage;
398 Если (ActiveEditorEntityManager)
400   Вызывает ActiveEditorEntityManager->BatchReserveEntities(RowsToMassEntitiesConversion(ReservedRows))
```

<a id="sym-234467"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 404 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddRow(UE::Editor::DataStorage::TableHandle Table)
```

AST · строки 404–413

```
406 Вызывает checkf(ActiveEditorEntityManager.IsValid() && Environment.IsValid(), TEXT("Attempting to add a row to the editor data storage before it has been fully initialized."))
408 Вызывает checkf(IsTableValid(Table), TEXT("Attempting to add a row to a non-existing table."))
409 Объявляет — FActiveCallScope Scope(*this);
410 Возвращает ActiveEditorEntityManager->CreateEntity(Environment->GetTableManager().GetArchetype(Table)).AsNumber()
```

<a id="sym-234468"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 415 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddRow(UE::Editor::DataStorage::TableHandle Table,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

AST · строки 415–435

```
418 Объявляет — using namespace UE::Editor::DataStorage;
420 Вызывает checkf(ActiveEditorEntityManager.IsValid() && Environment.IsValid(), TEXT("Attempting to add a row to the editor data storage before it has been fully initialized."))
422 Вызывает checkf(IsTableValid(Table), TEXT("Attempting to a row to a non-existing table."))
424 Объявляет — FActiveCallScope Scope(*this);
426 Объявляет — TArray<FMassEntityHandle> Entity;
427 Вызывает Entity.Reserve(1)
428 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> Context = ActiveEditorEntityManager->BatchCreateEntities(Environment->GetTableManager().GetArchetype(Table), 1, Entity);
431 Вызывает checkf(!Entity.IsEmpty(), TEXT("Add row tried to create a new row but none were provided by the backend."))
432 Объявляет — RowHandle Result = Entity[0].AsNumber();
433 Вызывает OnCreated(Entity[0].AsNumber())
434 Возвращает Result
```

<a id="sym-234469"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 437 · function

```
bool UEditorDataStorage::AddRow(UE::Editor::DataStorage::RowHandle ReservedRow,UE::Editor::DataStorage::TableHandle Table)
```

AST · строки 437–450

```
439 Вызывает checkf(ActiveEditorEntityManager.IsValid() && Environment.IsValid(), TEXT("Attempting to add a row to the editor data storage before it has been fully initialized."))
441 Вызывает checkf(IsTableValid(Table), TEXT("Attempting to add a row to a non-existing table."))
442 Вызывает checkf(!IsRowAssigned(ReservedRow), TEXT("Attempting to assign a table to row that already has a table assigned."))
444 Объявляет — FActiveCallScope Scope(*this);
445 Вызывает ActiveEditorEntityManager->BuildEntity( FMassEntityHandle::FromNumber(ReservedRow), Environment->GetTableManager().GetArchetype(Table))
449 Возвращает true
```

<a id="sym-234470"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 452 · function

```
bool UEditorDataStorage::AddRow(UE::Editor::DataStorage::RowHandle ReservedRow,UE::Editor::DataStorage::TableHandle Table,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

AST · строки 452–467

```
455 Вызывает checkf(ActiveEditorEntityManager.IsValid() && Environment.IsValid(), TEXT("Attempting to add a row to the editor data storage before it has been fully initialized."))
457 Вызывает checkf(IsTableValid(Table), TEXT("Attempting to add a row to a non-existing table."))
459 Объявляет — FActiveCallScope Scope(*this);
460 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> Context = ActiveEditorEntityManager->BatchCreateReservedEntities( Environment->GetTableManager().GetArchetype(Table), { FMassEntityHandle::FromNumber(ReservedRow) });
465 Вызывает OnCreated(ReservedRow)
466 Возвращает true
```

<a id="sym-234471"></a>

## UEditorDataStorage::BatchAddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 469 · function

```
bool UEditorDataStorage::BatchAddRow(UE::Editor::DataStorage::TableHandle Table,int32 Count,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

AST · строки 469–489

```
472 Вызывает checkf(ActiveEditorEntityManager.IsValid() && Environment.IsValid(), TEXT("Attempting to batch add rows to the editor data storage before it has been fully initialized."))
474 Вызывает checkf(IsTableValid(Table), TEXT("Attempting to add rows to a non-existing table."))
476 Объявляет — FActiveCallScope Scope(*this);
478 Объявляет — TArray<FMassEntityHandle> Entities;
479 Вызывает Entities.Reserve(Count)
480 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> Context = ActiveEditorEntityManager->BatchCreateEntities(Environment->GetTableManager().GetArchetype(Table), Count, Entities);
483 Перебор — for (FMassEntityHandle Entity : Entities)
485   Вызывает OnCreated(Entity.AsNumber())
488 Возвращает true
```

<a id="sym-234472"></a>

## UEditorDataStorage::BatchAddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 491 · function

```
bool UEditorDataStorage::BatchAddRow(UE::Editor::DataStorage::TableHandle Table,TConstArrayView<UE::Editor::DataStorage::RowHandle> ReservedHandles,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

AST · строки 491–513

```
494 Объявляет — using namespace UE::Editor::DataStorage;
496 Вызывает checkf(ActiveEditorEntityManager.IsValid() && Environment.IsValid(), TEXT("Attempting to batch add rows to the editor data storage before it has been fully initialized."))
498 Вызывает checkf(IsTableValid(Table), TEXT("Attempting to add rows to a non-existing table."))
500 Объявляет — FActiveCallScope Scope(*this);
502 Объявляет — TSharedRef<FMassEntityManager::FEntityCreationContext> Context = ActiveEditorEntityManager->BatchCreateReservedEntities( Environment->GetTableManager().GetArchetype(Table), RowsToMassEntitiesConversion(ReservedHandles));
507 Перебор — for (RowHandle Entity : ReservedHandles)
509   Вызывает OnCreated(Entity)
512 Возвращает true
```

<a id="sym-234473"></a>

## UEditorDataStorage::RemoveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 516 · function

```
void UEditorDataStorage::RemoveRow(UE::Editor::DataStorage::RowHandle Row)
```

AST · строки 516–532

```
518 Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
519 Если (ActiveEditorEntityManager && ActiveEditorEntityManager->IsEntityValid(Entity))
521   Если (ActiveEditorEntityManager->IsEntityBuilt(FMassEntityHandle::FromNumber(Row)))
523     Объявляет — FActiveCallScope Scope(*this);
524     Вызывает ActiveEditorEntityManager->DestroyEntity(FMassEntityHandle::FromNumber(Row))
526   Иначе
528     Вызывает ActiveEditorEntityManager->ReleaseReservedEntity(FMassEntityHandle::FromNumber(Row))
530   Вызывает Environment->GetMappingTable().MarkDirty()
```

<a id="sym-234474"></a>

## UEditorDataStorage::BatchRemoveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 534 · function

```
void UEditorDataStorage::BatchRemoveRows(TConstArrayView<UE::Editor::DataStorage::RowHandle> Rows)
```

AST · строки 534–544

```
536 Объявляет — using namespace UE::Editor::DataStorage;
538 Если (ActiveEditorEntityManager)
540   Объявляет — FActiveCallScope Scope(*this);
541   Вызывает ActiveEditorEntityManager->BatchDestroyEntities(RowsToMassEntitiesConversion(Rows))
542   Вызывает Environment->GetMappingTable().MarkDirty()
```

<a id="sym-234475"></a>

## UEditorDataStorage::RemoveAllRowsWithColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 546 · function

```
void UEditorDataStorage::RemoveAllRowsWithColumns(TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 546–587

```
548 Если (ActiveEditorEntityManager)
550   Объявляет — FMassFragmentRequirements Requirements;
551   Вызывает Requirements.Initialize(ActiveEditorEntityManager.ToSharedRef())
552   Перебор — for (const UScriptStruct* Column : Columns)
554     Если (Column)
556       Если (Column->IsChildOf(FEditorDataStorageTag::StaticStruct()))
558         Вызывает Requirements.AddTagRequirement(*Column, EMassFragmentPresence::All)
560       Иначе
562         Вызывает Requirements.AddRequirement(Column, EMassFragmentAccess::None, EMassFragmentPresence::All)
567   Объявляет — TArray<FMassArchetypeHandle> MatchingArchetypes;
568   Вызывает ActiveEditorEntityManager->GetMatchingArchetypes(Requirements, MatchingArchetypes)
570   Если (!MatchingArchetypes.IsEmpty())
572     Объявляет — FActiveCallScope Scope(*this);
574     Объявляет — TArray<FMassArchetypeEntityCollection> Collections;
575     Вызывает Collections.Reserve(MatchingArchetypes.Num())
576     Перебор — for (FMassArchetypeHandle& Archetype : MatchingArchetypes)
578       Объявляет — FMassArchetypeEntityCollection Collection(Archetype);
579       Вызывает Collections.Add(MoveTemp(Collection))
582     Вызывает ActiveEditorEntityManager->BatchDestroyEntityChunks(Collections)
584     Вызывает Environment->GetMappingTable().MarkDirty()
```

<a id="sym-234476"></a>

## UEditorDataStorage::IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 589 · function

```
bool UEditorDataStorage::IsRowAvailable(UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 589–592

```
591 Возвращает ActiveEditorEntityManager ? UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable(*ActiveEditorEntityManager, Row) : false
```

<a id="sym-234477"></a>

## UEditorDataStorage::IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 594 · function

```
bool UEditorDataStorage::IsRowAssigned(UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 594–597

```
596 Возвращает ActiveEditorEntityManager ? UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned(*ActiveEditorEntityManager, Row) : false
```

<a id="sym-234478"></a>

## UEditorDataStorage::IsRowAvailableUnsafe

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 599 · function

```
bool UEditorDataStorage::IsRowAvailableUnsafe(UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable с аргументами *ActiveEditorEntityManager, Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable(*ActiveEditorEntityManager, Row)
```

<a id="sym-234479"></a>

## UEditorDataStorage::IsRowAssignedUnsafe

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 604 · function

```
bool UEditorDataStorage::IsRowAssignedUnsafe(UE::Editor::DataStorage::RowHandle Row) const
```

Возвращает результат UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned с аргументами *ActiveEditorEntityManager, Row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–607

```
606 Возвращает UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned(*ActiveEditorEntityManager, Row)
```

<a id="sym-234480"></a>

## UEditorDataStorage::FilterRowsBy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 609 · function

```
void UEditorDataStorage::FilterRowsBy(UE::Editor::DataStorage::FRowHandleArray & Result,UE::Editor::DataStorage::FRowHandleArrayView Input,EFilterOptions Options,UE::Editor::DataStorage::Queries::TConstQueryFunction<bool> & Filter) const
```

AST · строки 609–656

```
612 Объявляет — using namespace UE::Editor::DataStorage;
613 Объявляет — using namespace UE::Editor::DataStorage::Queries;
615 Если (ActiveEditorEntityManager && Environment && !Input.IsEmpty())
617   Операция — struct FQueryResult : TResult<bool> { FRowHandleArray& Result; bool bAcceptedResult; explicit FQueryResult(FRowHandleArray& Result, bool bAcceptedResult) : Result(Result) , bAcceptedResult(bAcceptedResult) {} virtual void Add(RowHandle Row, bool bResultValue) override { if (bResultValue == bAcceptedResult) { Result.Add(Row); } } }
636   Объявляет — const bool bAcceptedResult = !EnumHasAnyFlags(Options, EFilterOptions::InvertFilter);
637   Объявляет — constexpr EFunctionCallConfig CallingFlags = EFunctionCallConfig::VerifyColumns | EFunctionCallConfig::ContinueOnIncompleteRow | EFunctionCallConfig::VerifyCapabilityCompatibility | EFunctionCallConfig::ReportCapabilityCompatibility;
643   Объявляет — FConstDirectContextEnvironment LocalContextEnvironment(*Environment, *this);
644   Объявляет — QueryContext_ConstDirectApi Context(LocalContextEnvironment);
645   Перебор — for (RowHandle Row : Input)
647     Вызывает LocalContextEnvironment.SetBatch(FRowHandleArrayView(&Row, 1, FRowHandleArrayView::EFlags::IsSorted | FRowHandleArrayView::EFlags::IsUnique))
649     Объявляет — FQueryResult QueryResult(Result, bAcceptedResult);
650     Если (Filter.Call<CallingFlags>(QueryResult, Context, LocalContextEnvironment) == EFlowControl::Break)
652       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-234481"></a>

## UEditorDataStorage::FilterRowsBy::FQueryResult::FQueryResult

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 622 · function

```
UEditorDataStorage::FilterRowsBy::FQueryResult::FQueryResult(FRowHandleArray & Result,bool bAcceptedResult)
```

AST · строки 622–625

```
623 Инициализирует — : Result(Result) , bAcceptedResult(bAcceptedResult)
625 Пустое тело функции.
```

<a id="sym-234482"></a>

## UEditorDataStorage::FilterRowsBy::FQueryResult::Add

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 627 · function

```
void UEditorDataStorage::FilterRowsBy::FQueryResult::Add(RowHandle Row,bool bResultValue)
```

AST · строки 627–633

```
629 Если (bResultValue == bAcceptedResult)
631   Вызывает Result.Add(Row)
```

<a id="sym-234483"></a>

## UEditorDataStorage::AddColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 658 · function

```
void UEditorDataStorage::AddColumn(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 658–672

```
660 Если (ColumnType && ActiveEditorEntityManager)
662   Если (IsRowAssigned(Row))
664     Объявляет — FActiveCallScope Scope(*this);
665     Вызывает UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnCommand(*ActiveEditorEntityManager, Row, ColumnType)
667   Иначе
669     Вызывает Environment->GetDirectDeferredCommands().Queue_AddColumnCommand(Row, ColumnType)
```

<a id="sym-234484"></a>

## UEditorDataStorage::AddColumnData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 674 · function

```
void UEditorDataStorage::AddColumnData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType,const UE::Editor::DataStorage::ColumnCreationCallbackRef Initializer,UE::Editor::DataStorage::ColumnCopyOrMoveCallback Relocator)
```

AST · строки 674–700

```
678 Если (ActiveEditorEntityManager && UE::Mass::IsA<FMassFragment>(ColumnType))
680   Если (IsRowAssigned(Row))
682     Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
683     Объявляет — FStructView Column = ActiveEditorEntityManager->GetFragmentDataStruct(Entity, ColumnType);
684     Если (!Column.IsValid())
686       Объявляет — FActiveCallScope Scope(*this);
687       Вызывает ActiveEditorEntityManager->AddFragmentToEntity(Entity, ColumnType, Initializer)
689     Иначе
691       Вызывает Initializer(Column.GetMemory(), *ColumnType)
694   Иначе
696     Объявляет — void* Column = Environment->GetDirectDeferredCommands().Queue_AddDataColumnCommandUnitialized(Row, ColumnType, Relocator);
697     Вызывает Initializer(Column, *ColumnType)
```

<a id="sym-234485"></a>

## UEditorDataStorage::RemoveColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 702 · function

```
void UEditorDataStorage::RemoveColumn(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 702–716

```
704 Если (ColumnType && ActiveEditorEntityManager)
706   Если (IsRowAssigned(Row))
708     Объявляет — FActiveCallScope Scope(*this);
709     Вызывает UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnCommand(*ActiveEditorEntityManager, Row, ColumnType)
711   Иначе
713     Вызывает Environment->GetDirectDeferredCommands().Queue_RemoveColumnCommand(Row, ColumnType)
```

<a id="sym-234486"></a>

## UEditorDataStorage::GetColumnData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 718 · function

```
const void * UEditorDataStorage::GetColumnData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType) const
```

AST · строки 718–737

```
720 Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
721 Если (ActiveEditorEntityManager && UE::Mass::IsA<FMassFragment>(ColumnType))
723   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
725     Объявляет — FStructView Column = ActiveEditorEntityManager->GetFragmentDataStruct(Entity, ColumnType);
726     Если (Column.IsValid())
728       Возвращает Column.GetMemory()
731   Иначе
731     Если (ActiveEditorEntityManager->IsEntityValid(Entity) && ActiveEditorEntityManager->IsEntityReserved(Entity))
733       Возвращает Environment->GetDirectDeferredCommands().GetQueuedDataColumn(Row, ColumnType)
736 Возвращает nullptr
```

<a id="sym-234487"></a>

## UEditorDataStorage::GetColumnData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 739 · function

```
void * UEditorDataStorage::GetColumnData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 739–742

```
741 Возвращает const_cast<void*>(static_cast<const UEditorDataStorage*>(this)->GetColumnData(Row, ColumnType))
```

<a id="sym-234488"></a>

## UEditorDataStorage::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 744 · function

```
void UEditorDataStorage::AddColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 744–766

```
746 Объявляет — using namespace UE::Editor::DataStorage;
747 Если (ActiveEditorEntityManager)
749   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
750   Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
752   Объявляет — FMassFragmentBitSet FragmentsToAdd;
753   Объявляет — FMassTagBitSet TagsToAdd;
754   Если (Private::ColumnsToBitSets(Columns, FragmentsToAdd, TagsToAdd).MustUpdate())
756     Если (ActiveEditorEntityManager->IsEntityActive(Entity))
758       Вызывает Legacy::FCommandBuffer::Execute_AddColumnsCommand(*ActiveEditorEntityManager, Row, FragmentsToAdd, TagsToAdd)
760     Иначе
762       Вызывает Environment->GetDirectDeferredCommands().Queue_AddColumnsCommand(Row, FragmentsToAdd, TagsToAdd)
```

<a id="sym-234489"></a>

## UEditorDataStorage::AddColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 768 · function

```
void UEditorDataStorage::AddColumn(UE::Editor::DataStorage::RowHandle Row,const UE::Editor::DataStorage::FValueTag & Tag,const FName & InValue)
```

AST · строки 768–781

```
770 Если (ActiveEditorEntityManager)
772   Объявляет — const FConstSharedStruct SharedStruct = Environment->GenerateValueTag(Tag, InValue);
774   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
775   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
777     Объявляет — FActiveCallScope Scope(*this);
778     Вызывает UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddSharedColumnCommand(*ActiveEditorEntityManager, Row, SharedStruct)
```

<a id="sym-234490"></a>

## UEditorDataStorage::RemoveColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 783 · function

```
void UEditorDataStorage::RemoveColumn(UE::Editor::DataStorage::RowHandle Row,const UE::Editor::DataStorage::FValueTag & Tag)
```

AST · строки 783–795

```
785 Если (ActiveEditorEntityManager)
787   Объявляет — const UScriptStruct* ValueTagType = Environment->GenerateColumnType(Tag);
788   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
789   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
791     Объявляет — FActiveCallScope Scope(*this);
792     Вызывает UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveSharedColumnCommand(*ActiveEditorEntityManager, Row, *ValueTagType)
```

<a id="sym-234491"></a>

## UEditorDataStorage::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 797 · function

```
void UEditorDataStorage::RemoveColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > Columns)
```

AST · строки 797–821

```
799 Объявляет — using namespace UE::Editor::DataStorage;
801 Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
802 Если (ActiveEditorEntityManager)
804   Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
806   Объявляет — FMassFragmentBitSet FragmentsToRemove;
807   Объявляет — FMassTagBitSet TagsToRemove;
808   Если (Private::ColumnsToBitSets(Columns, FragmentsToRemove, TagsToRemove).MustUpdate())
810     Если (ActiveEditorEntityManager->IsEntityActive(Entity))
812       Объявляет — FActiveCallScope Scope(*this);
813       Вызывает Legacy::FCommandBuffer::Execute_RemoveColumnsCommand(*ActiveEditorEntityManager, Row, FragmentsToRemove, TagsToRemove)
815     Иначе
817       Вызывает Environment->GetDirectDeferredCommands().Queue_RemoveColumnsCommand(Row, FragmentsToRemove, TagsToRemove)
```

<a id="sym-234492"></a>

## UEditorDataStorage::AddRemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 823 · function

```
void UEditorDataStorage::AddRemoveColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

AST · строки 823–864

```
826 Объявляет — using namespace UE::Editor::DataStorage;
827 Если (ActiveEditorEntityManager)
829   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
830   Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
832   Объявляет — FMassFragmentBitSet FragmentsToAdd;
833   Объявляет — FMassTagBitSet TagsToAdd;
834   Объявляет — FMassTagBitSet TagsToRemove;
835   Объявляет — FMassFragmentBitSet FragmentsToRemove;
837   Объявляет — bool bMustAddColumns = Private::ColumnsToBitSets(ColumnsToAdd, FragmentsToAdd, TagsToAdd).MustUpdate();
838   Объявляет — bool bMustRemoveColumns = Private::ColumnsToBitSets(ColumnsToRemove, FragmentsToRemove, TagsToRemove).MustUpdate();
840   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
842     Объявляет — FActiveCallScope Scope(*this);
843     Если (bMustAddColumns)
845       Вызывает Legacy::FCommandBuffer::Execute_AddColumnsCommand(*ActiveEditorEntityManager, Row, FragmentsToAdd, TagsToAdd)
847     Если (bMustRemoveColumns)
849       Вызывает Legacy::FCommandBuffer::Execute_RemoveColumnsCommand(*ActiveEditorEntityManager, Row, FragmentsToRemove, TagsToRemove)
852   Иначе
854     Если (bMustAddColumns)
856       Вызывает Environment->GetDirectDeferredCommands().Queue_AddColumnsCommand(Row, FragmentsToAdd, TagsToAdd)
858     Если (bMustRemoveColumns)
860       Вызывает Environment->GetDirectDeferredCommands().Queue_RemoveColumnsCommand(Row, FragmentsToRemove, TagsToRemove)
```

<a id="sym-234493"></a>

## UEditorDataStorage::BatchAddRemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 866 · function

```
void UEditorDataStorage::BatchAddRemoveColumns(TConstArrayView<UE::Editor::DataStorage::RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

AST · строки 866–921

```
869 Объявляет — using namespace UE::Editor::DataStorage;
871 Операция — using RowHandleArray = TArray<RowHandle, TInlineAllocator<32>>;
872 Операция — using EntityHandleArray = TArray<FMassEntityHandle, TInlineAllocator<32>>;
873 Операция — using EntityArchetypeLookup = TMap<FMassArchetypeHandle, EntityHandleArray, TInlineSetAllocator<32>>;
874 Операция — using ArchetypeEntityArray = TArray<FMassArchetypeEntityCollection, TInlineAllocator<32>>;
876 Если (ActiveEditorEntityManager && !Rows.IsEmpty() && (!ColumnsToAdd.IsEmpty() || !ColumnsToRemove.IsEmpty()))
878   Объявляет — FMassElementBitSet ElementsToAdd = Private::ColumnsToBitSets(ColumnsToAdd);
879   Объявляет — FMassElementBitSet ElementsToRemove = Private::ColumnsToBitSets(ColumnsToRemove);
883   Объявляет — EntityArchetypeLookup LookupTable;
884   Объявляет — RowHandleArray DelayedRows;
885   Перебор — for (RowHandle EntityId : Rows)
887     Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(EntityId);
888     Если (ActiveEditorEntityManager->IsEntityActive(Entity))
890       Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
891       Объявляет — EntityHandleArray& EntityCollection = LookupTable.FindOrAdd(Archetype);
892       Вызывает EntityCollection.Add(Entity)
894     Иначе
896       Вызывает DelayedRows.Add(EntityId)
900   Если (!LookupTable.IsEmpty())
902     Объявляет — FActiveCallScope Scope(*this);
905     Объявляет — ArchetypeEntityArray EntityCollections;
906     Вызывает EntityCollections.Reserve(LookupTable.Num())
907     Цикл — for (auto It = LookupTable.CreateConstIterator(); It; ++It)
909       Вызывает EntityCollections.Emplace(It.Key(), It.Value(), FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates)
912     Вызывает ActiveEditorEntityManager->BatchChangeCompositionForEntities(EntityCollections, ElementsToAdd, ElementsToRemove)
915   Если (!DelayedRows.IsEmpty())
917     Объявляет — Legacy::FCommandBuffer& CommandBuffer = Environment->GetDirectDeferredCommands();
918     Вызывает CommandBuffer.Queue_AddRemoveColumnsCommand(DelayedRows, ElementsToAdd, ElementsToRemove)
```

<a id="sym-234494"></a>

## UEditorDataStorage::HasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 923 · function

```
bool UEditorDataStorage::HasColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

AST · строки 923–961

```
925 Если (ActiveEditorEntityManager)
927   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
928   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
930     Объявляет — bool bHasAllColumns = true;
931     Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
932     Объявляет — const FMassArchetypeCompositionDescriptor& Composition = ActiveEditorEntityManager->GetArchetypeComposition(Archetype);
934     Объявляет — const UScriptStruct* const* ColumnTypesEnd = ColumnTypes.end();
935     Цикл — for (const UScriptStruct* const* ColumnType = ColumnTypes.begin(); ColumnType != ColumnTypesEnd && bHasAllColumns; ++ColumnType)
937       Если (UE::Mass::IsA<FMassFragment>(*ColumnType) || UE::Mass::IsA<FMassTag>(*ColumnType))
939         Записывает в bHasAllColumns значение Composition.GetElementsBitSet().Contains(*ColumnType)
941       Иначе
943         Возвращает false
946     Возвращает bHasAllColumns
948   Иначе
948     Если (ActiveEditorEntityManager->IsEntityValid(Entity) && ActiveEditorEntityManager->IsEntityReserved(Entity))
950       Объявляет — bool bHasAllColumns = true;
951       Объявляет — const UE::Editor::DataStorage::Legacy::FCommandBuffer& CommandBuffer = Environment->GetDirectDeferredCommands();
952       Объявляет — const UScriptStruct* const* ColumnTypesEnd = ColumnTypes.end();
953       Цикл — for (const UScriptStruct* const* ColumnType = ColumnTypes.begin(); ColumnType != ColumnTypesEnd && bHasAllColumns; ++ColumnType)
955         Записывает в bHasAllColumns значение CommandBuffer.HasColumn(Row, *ColumnType)
957       Возвращает bHasAllColumns
960 Возвращает false
```

<a id="sym-234495"></a>

## UEditorDataStorage::HasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 963 · function

```
bool UEditorDataStorage::HasColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes) const
```

AST · строки 963–1007

```
965 Если (ActiveEditorEntityManager)
967   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
968   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
970     Объявляет — bool bHasAllColumns = true;
971     Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
972     Объявляет — const FMassArchetypeCompositionDescriptor& Composition = ActiveEditorEntityManager->GetArchetypeComposition(Archetype);
974     Объявляет — const TWeakObjectPtr<const UScriptStruct>* ColumnTypesEnd = ColumnTypes.end();
975     Цикл — for (const TWeakObjectPtr<const UScriptStruct>* WeakColumnType = ColumnTypes.begin(); WeakColumnType != ColumnTypesEnd && bHasAllColumns; ++WeakColumnType)
977       Если (const UScriptStruct* ColumnType = WeakColumnType->Get())
979         Если (UE::Mass::IsA<FMassFragment>(ColumnType) || UE::Mass::IsA<FMassTag>(ColumnType))
981           Записывает в bHasAllColumns значение Composition.GetElementsBitSet().Contains(ColumnType)
982           Переходит к следующей итерации — continue;
985       Возвращает false
987     Возвращает bHasAllColumns
989   Иначе
989     Если (ActiveEditorEntityManager->IsEntityValid(Entity) && ActiveEditorEntityManager->IsEntityReserved(Entity))
991       Объявляет — bool bHasAllColumns = true;
992       Объявляет — const UE::Editor::DataStorage::Legacy::FCommandBuffer& CommandBuffer = Environment->GetDirectDeferredCommands();
993       Объявляет — const TWeakObjectPtr<const UScriptStruct>* ColumnTypesEnd = ColumnTypes.end();
994       Цикл — for (const TWeakObjectPtr<const UScriptStruct>* ColumnType = ColumnTypes.begin(); ColumnType != ColumnTypesEnd && bHasAllColumns; ++ColumnType)
997         Записывает в bHasAllColumns значение CommandBuffer.HasColumn(Row, ColumnType->Get())
999       Возвращает bHasAllColumns
1001     Иначе
1003       Возвращает false
1006 Возвращает false
```

<a id="sym-234496"></a>

## UEditorDataStorage::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1009 · function

```
void UEditorDataStorage::ListColumns(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ColumnListCallbackRef Callback) const
```

AST · строки 1009–1034

```
1011 Если (ActiveEditorEntityManager)
1013   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
1014   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
1016     Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
1017     Объявляет — const FMassArchetypeCompositionDescriptor& Composition = ActiveEditorEntityManager->GetArchetypeComposition(Archetype);
1019     Объявляет — auto CallbackWrapper = [&Callback](const UScriptStruct* ColumnType) { if (ColumnType) { Callback(*ColumnType); } return true; };
1027     Вызывает Composition.GetElementsBitSet().ExportTypes(CallbackWrapper)
1029   Иначе
1029     Если (ActiveEditorEntityManager->IsEntityValid(Entity) && ActiveEditorEntityManager->IsEntityReserved(Entity))
1031       Вызывает Environment->GetDirectDeferredCommands().ListColumns(Row, Callback)
```

<a id="sym-234497"></a>

## UEditorDataStorage::ListColumns::__anon402f5ca00602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1020 · function

```
UEditorDataStorage::ListColumns::__anon402f5ca00602(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 1020–1026

```
1019 Захват лямбды — [&Callback]
1021 Если (ColumnType)
1023   Вызывает Callback(*ColumnType)
1025 Возвращает true
```

<a id="sym-234498"></a>

## UEditorDataStorage::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1036 · function

```
void UEditorDataStorage::ListColumns(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ColumnListWithDataCallbackRef Callback)
```

AST · строки 1036–1072

```
1038 Если (ActiveEditorEntityManager)
1040   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
1041   Если (ActiveEditorEntityManager->IsEntityActive(Entity))
1043     Объявляет — FMassArchetypeHandle Archetype = ActiveEditorEntityManager->GetArchetypeForEntity(Entity);
1044     Объявляет — const FMassArchetypeCompositionDescriptor& Composition = ActiveEditorEntityManager->GetArchetypeComposition(Archetype);
1047     Вызывает Composition.Get<FMassFragmentBitSet>().ExportTypes( [this, &Callback, Entity](const UScriptStruct* ColumnType) { if (ColumnType) { Callback(ActiveEditorEntityManager->GetFragmentDataStruct(Entity, ColumnType).GetMemory(), *ColumnType); } return true; })
1056     Вызывает Composition.Get<FMassTagBitSet>().ExportTypes( [&Callback](const UScriptStruct* ColumnType) { if (ColumnType) { Callback(nullptr, *ColumnType); } return true; })
1067   Иначе
1067     Если (ActiveEditorEntityManager->IsEntityValid(Entity) && ActiveEditorEntityManager->IsEntityReserved(Entity))
1069       Вызывает Environment->GetDirectDeferredCommands().ListColumns(Row, Callback)
```

<a id="sym-234499"></a>

## UEditorDataStorage::ListColumns::__anon402f5ca00702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1049 · function

```
UEditorDataStorage::ListColumns::__anon402f5ca00702(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 1049–1055

```
1048 Захват лямбды — [this, &Callback, Entity]
1050 Если (ColumnType)
1052   Вызывает Callback(ActiveEditorEntityManager->GetFragmentDataStruct(Entity, ColumnType).GetMemory(), *ColumnType)
1054 Возвращает true
```

<a id="sym-234500"></a>

## UEditorDataStorage::ListColumns::__anon402f5ca00802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1058 · function

```
UEditorDataStorage::ListColumns::__anon402f5ca00802(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 1058–1064

```
1057 Захват лямбды — [&Callback]
1059 Если (ColumnType)
1061   Вызывает Callback(nullptr, *ColumnType)
1063 Возвращает true
```

<a id="sym-234501"></a>

## UEditorDataStorage::MatchesColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1074 · function

```
bool UEditorDataStorage::MatchesColumns(UE::Editor::DataStorage::RowHandle Row,const UE::Editor::DataStorage::Queries::FConditions & Conditions) const
```

AST · строки 1074–1090

```
1076 Если (ActiveEditorEntityManager)
1078   Вызывает checkf(Conditions.IsCompiled(), TEXT("Query Conditions must be compiled before they can be used"))
1080   Объявляет — TArray<TWeakObjectPtr<const UScriptStruct>> Columns;
1082   Вызывает ListColumns(Row, [&Columns](const UScriptStruct& InColumn) { Columns.Add(&InColumn); })
1087   Возвращает Conditions.Verify(Columns)
1089 Возвращает false
```

<a id="sym-234502"></a>

## UEditorDataStorage::MatchesColumns::__anon402f5ca00902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1083 · function

```
UEditorDataStorage::MatchesColumns::__anon402f5ca00902(const UScriptStruct& InColumn)
```

Лямбда AST · строки 1083–1085

```
1082 Захват лямбды — [&Columns]
1084 Вызывает Columns.Add(&InColumn)
```

<a id="sym-234503"></a>

## UEditorDataStorage::GenerateDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1092 · function

```
const UScriptStruct * UEditorDataStorage::GenerateDynamicColumn(const UE::Editor::DataStorage::FDynamicColumnDescription & Description)
```

Возвращает результат Environment->GenerateDynamicColumn с аргументами *Description.TemplateType, Description.Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1095

```
1094 Возвращает Environment->GenerateDynamicColumn(*Description.TemplateType, Description.Identifier)
```

<a id="sym-234504"></a>

## UEditorDataStorage::ForEachDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1097 · function

```
void UEditorDataStorage::ForEachDynamicColumn(const UScriptStruct & Template,TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

Возвращает результат Environment->ForEachDynamicColumn с аргументами Template, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1097–1100

```
1099 Возвращает Environment->ForEachDynamicColumn(Template, Callback)
```

<a id="sym-234505"></a>

## UEditorDataStorage::RegisterHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1102 · function

```
UE::Editor::DataStorage::FHierarchyHandle UEditorDataStorage::RegisterHierarchy(const UE::Editor::DataStorage::FHierarchyRegistrationParams & Params)
```

AST · строки 1102–1106

```
1105 Возвращает Environment->GetHierarchyRegistrar().RegisterHierarchy(this, Params)
```

<a id="sym-234506"></a>

## UEditorDataStorage::FindHierarchyByName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1108 · function

```
UE::Editor::DataStorage::FHierarchyHandle UEditorDataStorage::FindHierarchyByName(const FName & InName) const
```

AST · строки 1108–1111

```
1110 Возвращает Environment->GetHierarchyRegistrar().FindHierarchyByName(InName)
```

<a id="sym-234507"></a>

## UEditorDataStorage::IsValidHierarchyHandle

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1113 · function

```
bool UEditorDataStorage::IsValidHierarchyHandle(UE::Editor::DataStorage::FHierarchyHandle Handle) const
```

AST · строки 1113–1116

```
1115 Возвращает Environment->GetHierarchyRegistrar().GetAccessInterface(Handle) != nullptr
```

<a id="sym-234508"></a>

## UEditorDataStorage::GetChildTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1118 · function

```
const UScriptStruct * UEditorDataStorage::GetChildTagType(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle) const
```

AST · строки 1118–1125

```
1120 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1122   Возвращает AccessInterface->GetChildTagType()
1124 Возвращает nullptr
```

<a id="sym-234509"></a>

## UEditorDataStorage::GetParentTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1127 · function

```
const UScriptStruct * UEditorDataStorage::GetParentTagType(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle) const
```

AST · строки 1127–1134

```
1129 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1131   Возвращает AccessInterface->GetParentTagType()
1133 Возвращает nullptr
```

<a id="sym-234510"></a>

## UEditorDataStorage::GetHierarchyDataColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1136 · function

```
const UScriptStruct * UEditorDataStorage::GetHierarchyDataColumnType(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle) const
```

AST · строки 1136–1143

```
1138 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1140   Возвращает AccessInterface->GetHierarchyDataColumnType()
1142 Возвращает nullptr
```

<a id="sym-234511"></a>

## UEditorDataStorage::GetParentChangedColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1145 · function

```
const UScriptStruct * UEditorDataStorage::GetParentChangedColumnType(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle) const
```

AST · строки 1145–1152

```
1147 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1149   Возвращает AccessInterface->GetParentChangedColumnType()
1151 Возвращает nullptr
```

<a id="sym-234512"></a>

## UEditorDataStorage::ResolveHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1154 · function

```
void UEditorDataStorage::ResolveHierarchy(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle)
```

AST · строки 1154–1157

```
1156 Вызывает Environment->GetHierarchyRegistrar().ResolveHierarchy(*this, InHierarchyHandle)
```

<a id="sym-234513"></a>

## UEditorDataStorage::ListHierarchyNames

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1159 · function

```
void UEditorDataStorage::ListHierarchyNames(TFunctionRef<void (const FName & HierarchyName)> Callback) const
```

AST · строки 1159–1162

```
1161 Вызывает Environment->GetHierarchyRegistrar().ListHierarchyNames(Callback)
```

<a id="sym-234514"></a>

## UEditorDataStorage::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1164 · function

```
void UEditorDataStorage::SetParentRow(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Target,UE::Editor::DataStorage::RowHandle Parent)
```

AST · строки 1164–1171

```
1167 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1169   Вызывает AccessInterface->SetParentRow(this, Target, Parent)
```

<a id="sym-234515"></a>

## UEditorDataStorage::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1173 · function

```
void UEditorDataStorage::SetUnresolvedParent(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Target,UE::Editor::DataStorage::FMapKey ParentId,FName MappingDomain)
```

AST · строки 1173–1180

```
1176 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1178   Вызывает AccessInterface->SetUnresolvedParent(this, Target, ParentId, MappingDomain)
```

<a id="sym-234516"></a>

## UEditorDataStorage::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1182 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetParentRow(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Target) const
```

AST · строки 1182–1190

```
1185 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1187   Возвращает AccessInterface->GetParentRow(this, Target)
1189 Возвращает UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-234517"></a>

## UEditorDataStorage::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1192 · function

```
TFunction<UE::Editor::DataStorage::RowHandle (const void *,const UScriptStruct *)> UEditorDataStorage::CreateParentExtractionFunction(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle) const
```

AST · строки 1192–1200

```
1195 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1197   Возвращает AccessInterface->CreateParentExtractionFunction()
1199 Возвращает [](const void*, const UScriptStruct*) { return UE::Editor::DataStorage::InvalidRowHandle; }
```

<a id="sym-234518"></a>

## UEditorDataStorage::CreateParentExtractionFunction::__anon402f5ca00a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1199 · function

```
UEditorDataStorage::CreateParentExtractionFunction::__anon402f5ca00a02(const void*, const UScriptStruct*)
```

Лямбда AST · строки 1199–1199

```
1199 Захват лямбды — []
1199 Возвращает UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-234519"></a>

## UEditorDataStorage::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1202 · function

```
bool UEditorDataStorage::HasChildren(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 1202–1209

```
1204 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1206   Возвращает AccessInterface->HasChildren(*this, Row)
1208 Возвращает false
```

<a id="sym-234520"></a>

## UEditorDataStorage::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1211 · function

```
void UEditorDataStorage::WalkDepthFirst(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Row,FHierarchyIterationCallback VisitFn,ETraversalOrder TraversalOrder) const
```

AST · строки 1211–1221

```
1217 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1219   Возвращает AccessInterface->WalkDepthFirst(*this, Row, MoveTemp(VisitFn), TraversalOrder)
```

<a id="sym-234521"></a>

## UEditorDataStorage::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1223 · function

```
bool UEditorDataStorage::IterateChildren(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,UE::Editor::DataStorage::RowHandle Child)> VisitFn) const
```

AST · строки 1223–1233

```
1228 Если (const UE::Editor::DataStorage::FTedsHierarchyAccessInterface* AccessInterface = Environment->GetHierarchyRegistrar().GetAccessInterface(InHierarchyHandle))
1230   Возвращает AccessInterface->IterateChildren(*this, Row, MoveTemp(VisitFn))
1232 Возвращает false
```

<a id="sym-234522"></a>

## UEditorDataStorage::RegisterRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1239 · function

```
UE::Editor::DataStorage::RelationTypeHandle UEditorDataStorage::RegisterRelationType(const UE::Editor::DataStorage::FRelationRegistrationParams & Params)
```

AST · строки 1239–1308

```
1242 Объявляет — using namespace UE::Editor::DataStorage;
1244 Если (!ActiveEditorEntityManager)
1246   Возвращает InvalidRelationTypeHandle
1249 Объявляет — const RelationTypeHandle Handle = Environment->GetRelationAdapter().RegisterRelationType( *ActiveEditorEntityManager, Environment->GetTableManager(), Params);
1252 Если (Handle == InvalidRelationTypeHandle)
1254   Возвращает InvalidRelationTypeHandle
1257 Если (Params.Traits.HierarchyMode != EHierarchyMode::Disabled)
1259   Вызывает Environment->GetHierarchicalRelationManager().RegisterHierarchyMode(Handle, Params.Traits.HierarchyMode, Params.Traits.IntervalGap)
1263 Объявляет — auto GenerateAndRegisterCleanup = [this, Handle](bool bEnable, const UScriptStruct* TemplateType, const FName& Identifier) -> const UScriptStruct* { if (!bEnable) { return nullptr; } using namespace UE::Editor::DataStorage::Queries; FDynamicColumnDescription Desc{ .TemplateType = TemplateType, .Identifier = Identifier }; const UScriptStruct* Column = GenerateDynamicColumn(Desc); if (Column) { // Remove the change column from all matching rows at FrameEnd. RegisterQuery( Select( *FString::Printf(TEXT("Cleanup RelationChanged %s"), *Identifier.ToString()), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [Column](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns( TConstArrayView<RowHandle>(Rows, Context.GetRowCount()), {Column}); }) .Where() .All(Column) .Compile()); } return Column; };
1293 Объявляет — const UScriptStruct* SubjectChanged = GenerateAndRegisterCleanup( Params.bEnableSubjectChangedColumn, FTedsRelationSubjectChanged_Template::StaticStruct(), Params.Name);
1297 Объявляет — const UScriptStruct* ObjectChanged = GenerateAndRegisterCleanup( Params.bEnableObjectChangedColumn, FTedsRelationObjectChanged_Template::StaticStruct(), Params.Name);
1302 Если (SubjectChanged || ObjectChanged)
1304   Вызывает Environment->GetRelationAdapter().SetChangedColumns(Handle, SubjectChanged, ObjectChanged)
1307 Возвращает Handle
```

<a id="sym-234523"></a>

## UEditorDataStorage::RegisterRelationType::__anon402f5ca00b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1265 · function

```
const UScriptStruct * UEditorDataStorage::RegisterRelationType::__anon402f5ca00b02(bool bEnable, const UScriptStruct* TemplateType, const FName& Identifier)
```

Лямбда AST · строки 1265–1291

```
1263 Захват лямбды — [this, Handle]
1266 Если (!bEnable)
1268   Возвращает nullptr
1270 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1271 Объявляет — FDynamicColumnDescription Desc{ .TemplateType = TemplateType, .Identifier = Identifier };
1272 Объявляет — const UScriptStruct* Column = GenerateDynamicColumn(Desc);
1273 Если (Column)
1276   Вызывает RegisterQuery( Select( *FString::Printf(TEXT("Cleanup RelationChanged %s"), *Identifier.ToString()), FPhaseAmble(FPhaseAmble::ELocation::Postamble, EQueryTickPhase::FrameEnd), [Column](IQueryContext& Context, const RowHandle* Rows) { Context.RemoveColumns( TConstArrayView<RowHandle>(Rows, Context.GetRowCount()), {Column}); }) .Where() .All(Column) .Compile())
1290 Возвращает Column
```

<a id="sym-234524"></a>

## UEditorDataStorage::RegisterRelationType::__anon402f5ca00b02::__anon402f5ca00c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1281 · function

```
UEditorDataStorage::RegisterRelationType::__anon402f5ca00b02::__anon402f5ca00c02(IQueryContext& Context, const RowHandle* Rows)
```

Лямбда AST · строки 1281–1285

```
1280 Захват лямбды — [Column]
1282 Вызывает Context.RemoveColumns( TConstArrayView<RowHandle>(Rows, Context.GetRowCount()), {Column})
```

<a id="sym-234525"></a>

## UEditorDataStorage::FindRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1310 · function

```
UE::Editor::DataStorage::RelationTypeHandle UEditorDataStorage::FindRelationType(const FName & InName) const
```

AST · строки 1310–1320

```
1312 Объявляет — using namespace UE::Editor::DataStorage;
1314 Если (!ActiveEditorEntityManager)
1316   Возвращает InvalidRelationTypeHandle
1319 Возвращает Environment->GetRelationAdapter().FindRelationType(InName)
```

<a id="sym-234526"></a>

## UEditorDataStorage::IsValidRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1322 · function

```
bool UEditorDataStorage::IsValidRelationType(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

AST · строки 1322–1330

```
1324 Если (!ActiveEditorEntityManager)
1326   Возвращает false
1329 Возвращает Environment->GetRelationAdapter().IsValidRelationType(Type)
```

<a id="sym-234527"></a>

## UEditorDataStorage::GetRelationTypeTraits

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1332 · function

```
const UE::Editor::DataStorage::FTedsRelationTraits * UEditorDataStorage::GetRelationTypeTraits(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

AST · строки 1332–1341

```
1335 Если (!ActiveEditorEntityManager)
1337   Возвращает nullptr
1340 Возвращает Environment->GetRelationAdapter().GetTraits(Type)
```

<a id="sym-234528"></a>

## UEditorDataStorage::ListRelationTypes

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1343 · function

```
void UEditorDataStorage::ListRelationTypes(TFunctionRef<void (UE::Editor::DataStorage::RelationTypeHandle,const FName &)> Callback) const
```

AST · строки 1343–1350

```
1346 Если (ActiveEditorEntityManager)
1348   Вызывает Environment->GetRelationAdapter().ListTypes(Callback)
```

<a id="sym-234529"></a>

## UEditorDataStorage::GetRelationSubjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1352 · function

```
const UScriptStruct * UEditorDataStorage::GetRelationSubjectChangedColumn(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

AST · строки 1352–1356

```
1355 Возвращает Environment ? Environment->GetRelationAdapter().GetSubjectChangedColumn(Type) : nullptr
```

<a id="sym-234530"></a>

## UEditorDataStorage::GetRelationObjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1358 · function

```
const UScriptStruct * UEditorDataStorage::GetRelationObjectChangedColumn(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

AST · строки 1358–1362

```
1361 Возвращает Environment ? Environment->GetRelationAdapter().GetObjectChangedColumn(Type) : nullptr
```

<a id="sym-234531"></a>

## UEditorDataStorage::CreateRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1364 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::CreateRelation(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,UE::Editor::DataStorage::RowHandle Object)
```

AST · строки 1364–1449

```
1369 Объявляет — using namespace UE::Editor::DataStorage;
1371 Если (!ActiveEditorEntityManager || !Environment->GetRelationAdapter().IsValidRelationType(Type) || !IsRowAssigned(Subject) || !IsRowAssigned(Object))
1376   Возвращает InvalidRowHandle
1379 Если (Subject == Object)
1381   Вызывает ensureMsgf(false, TEXT("CreateRelation: self-relations (Subject == Object) are not supported."))
1382   Возвращает InvalidRowHandle
1385 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1388 Объявляет — const FTedsRelationTraits* Traits = Environment->GetRelationAdapter().GetTraits(Type);
1389 Если (Traits)
1391   Если (Traits->Subject.bExclusive)
1395     Если (HasRelationObject(Type, Subject))
1397       Возвращает InvalidRowHandle
1406 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1408   Вызывает ActiveEditorEntityManager->OnNewTypeRegistered(MassHandle)
1409   Вызывает Environment->GetRelationAdapter().SetHasMassRelationData(Type)
1413 Объявляет — const FMassEntityHandle MassRelationEntity = ActiveEditorEntityManager->GetRelationManager() .CreateRelationInstance(MassHandle, FMassEntityHandle::FromNumber(Subject), FMassEntityHandle::FromNumber(Object));
1416 Объявляет — const RowHandle RelationRow = MassRelationEntity.AsNumber();
1426 Если (RelationRow != InvalidRowHandle && Traits && Traits->HierarchyMode != EHierarchyMode::Disabled )
1428   Объявляет — const UScriptStruct* MetadataStruct = (Traits->HierarchyMode == EHierarchyMode::IntervalEncoded) ? FIntervalEncodedHierarchyMetadata::StaticStruct() : FWalkOnlyHierarchyMetadata::StaticStruct();
1431   Вызывает AddColumn(RelationRow, MetadataStruct)
1432   Вызывает Environment->GetHierarchicalRelationManager().InitializeHierarchyMetadata(*this, Type, RelationRow, Subject, Object)
1436 Если (RelationRow != InvalidRowHandle)
1438   Если (const UScriptStruct* SubjectChanged = Environment->GetRelationAdapter().GetSubjectChangedColumn(Type))
1440     Вызывает AddColumn(Subject, SubjectChanged)
1442   Если (const UScriptStruct* ObjectChanged = Environment->GetRelationAdapter().GetObjectChangedColumn(Type))
1444     Вызывает AddColumn(Object, ObjectChanged)
1448 Возвращает RelationRow
```

<a id="sym-234532"></a>

## UEditorDataStorage::BatchCreateRelations

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1451 · function

```
void UEditorDataStorage::BatchCreateRelations(UE::Editor::DataStorage::RelationTypeHandle Type,TConstArrayView<UE::Editor::DataStorage::RowHandle> Subjects,TConstArrayView<UE::Editor::DataStorage::RowHandle> Objects,TArray<UE::Editor::DataStorage::RowHandle> * OutRelationRows)
```

AST · строки 1451–1531

```
1457 Объявляет — using namespace UE::Editor::DataStorage;
1459 Если (!ActiveEditorEntityManager || Subjects.IsEmpty() || Objects.IsEmpty() || !Environment->GetRelationAdapter().IsValidRelationType(Type))
1462   Если (OutRelationRows)
1464     Вызывает OutRelationRows->Reset()
1466   Завершает вызов без значения
1469 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1472 Объявляет — TArray<FMassEntityHandle> MassSubjects;
1473 Объявляет — TArray<FMassEntityHandle> MassObjects;
1474 Вызывает MassSubjects.Reserve(Subjects.Num())
1475 Вызывает MassObjects.Reserve(Objects.Num())
1477 Перебор — for (RowHandle Row : Subjects)
1479   Вызывает MassSubjects.Add(FMassEntityHandle::FromNumber(Row))
1481 Перебор — for (RowHandle Row : Objects)
1483   Вызывает MassObjects.Add(FMassEntityHandle::FromNumber(Row))
1487 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1489   Вызывает ActiveEditorEntityManager->OnNewTypeRegistered(MassHandle)
1490   Вызывает Environment->GetRelationAdapter().SetHasMassRelationData(Type)
1494 Объявляет — TArray<FMassEntityHandle> MassRelationEntities = ActiveEditorEntityManager->GetRelationManager().CreateRelationInstances( MassHandle, MassSubjects, MassObjects);
1499 Объявляет — const FTedsRelationTraits* Traits = Environment->GetRelationAdapter().GetTraits(Type);
1500 Объявляет — const bool bIsHierarchical = Traits && Traits->HierarchyMode != EHierarchyMode::Disabled;
1501 Объявляет — const UScriptStruct* MetadataStruct = nullptr;
1502 Если (bIsHierarchical)
1504   Записывает в MetadataStruct значение (Traits->HierarchyMode == EHierarchyMode::IntervalEncoded) ? FIntervalEncodedHierarchyMetadata::StaticStruct() : FWalkOnlyHierarchyMetadata::StaticStruct()
1509 Если (OutRelationRows)
1511   Вызывает OutRelationRows->Reset(MassRelationEntities.Num())
1514 Цикл — for (int32 Index = 0; Index < MassRelationEntities.Num(); ++Index)
1516   Объявляет — const RowHandle RelationRow = MassRelationEntities[Index].AsNumber();
1517   Если (OutRelationRows)
1519     Вызывает OutRelationRows->Add(RelationRow)
1522   Если (bIsHierarchical && RelationRow != InvalidRowHandle)
1524     Вызывает AddColumn(RelationRow, MetadataStruct)
1526     Объявляет — const RowHandle SubjectRow = Subjects[FMath::Min(Subjects.Num() - 1, Index)];
1527     Объявляет — const RowHandle ObjectRow = Objects[FMath::Min(Objects.Num() - 1, Index)];
1528     Вызывает Environment->GetHierarchicalRelationManager().InitializeHierarchyMetadata(*this, Type, RelationRow, SubjectRow, ObjectRow)
```

<a id="sym-234533"></a>

## UEditorDataStorage::DestroyRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1533 · function

```
bool UEditorDataStorage::DestroyRelation(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,UE::Editor::DataStorage::RowHandle Object)
```

AST · строки 1533–1574

```
1538 Если (!ActiveEditorEntityManager || !Environment->GetRelationAdapter().HasMassRelationData(Type))
1540   Возвращает false
1543 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1546 Если (Environment->GetRelationAdapter().IsHierarchical(Type))
1548   Вызывает Environment->GetHierarchicalRelationManager().RemoveHierarchyMetadata(Type, Subject)
1551 Объявляет — const bool bDestroyed = ActiveEditorEntityManager->GetRelationManager().DestroyRelationInstance( MassHandle, FMassEntityHandle::FromNumber(Subject), FMassEntityHandle::FromNumber(Object));
1555 Если (bDestroyed)
1557   Если (const UScriptStruct* SubjectChanged = Environment->GetRelationAdapter().GetSubjectChangedColumn(Type))
1559     Если (IsRowAssigned(Subject))
1561       Вызывает AddColumn(Subject, SubjectChanged)
1564   Если (const UScriptStruct* ObjectChanged = Environment->GetRelationAdapter().GetObjectChangedColumn(Type))
1566     Если (IsRowAssigned(Object))
1568       Вызывает AddColumn(Object, ObjectChanged)
1573 Возвращает bDestroyed
```

<a id="sym-234534"></a>

## UEditorDataStorage::HasRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1576 · function

```
bool UEditorDataStorage::HasRelation(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,UE::Editor::DataStorage::RowHandle Object) const
```

AST · строки 1576–1594

```
1581 Если (!ActiveEditorEntityManager)
1583   Возвращает false
1587 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1589   Возвращает false
1591 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1592 Возвращает ActiveEditorEntityManager->GetRelationManager().IsSubjectOfRelation( MassHandle, FMassEntityHandle::FromNumber(Subject), FMassEntityHandle::FromNumber(Object))
```

<a id="sym-234535"></a>

## UEditorDataStorage::HasRelationObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1596 · function

```
bool UEditorDataStorage::HasRelationObject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject) const
```

AST · строки 1596–1608

```
1600 Объявляет — using namespace UE::Editor::DataStorage;
1601 Если (!ActiveEditorEntityManager || !Environment->GetRelationAdapter().HasMassRelationData(Type))
1603   Возвращает false
1605 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1606 Возвращает ActiveEditorEntityManager->GetRelationManager().HasRelationObjects( MassHandle, FMassEntityHandle::FromNumber(Subject))
```

<a id="sym-234536"></a>

## UEditorDataStorage::HasRelationSubject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1610 · function

```
bool UEditorDataStorage::HasRelationSubject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object) const
```

AST · строки 1610–1622

```
1614 Объявляет — using namespace UE::Editor::DataStorage;
1615 Если (!ActiveEditorEntityManager || !Environment->GetRelationAdapter().HasMassRelationData(Type))
1617   Возвращает false
1619 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1620 Возвращает ActiveEditorEntityManager->GetRelationManager().HasRelationSubjects( MassHandle, FMassEntityHandle::FromNumber(Object))
```

<a id="sym-234537"></a>

## UEditorDataStorage::GetRelationObjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1624 · function

```
void UEditorDataStorage::GetRelationObjects(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,TArray<UE::Editor::DataStorage::RowHandle> & OutObjects) const
```

AST · строки 1624–1650

```
1629 Объявляет — using namespace UE::Editor::DataStorage;
1630 Вызывает OutObjects.Reset()
1632 Если (!ActiveEditorEntityManager)
1634   Завершает вызов без значения
1637 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1639   Завершает вызов без значения
1641 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1642 Объявляет — TArray<FMassEntityHandle> MassObjects = ActiveEditorEntityManager->GetRelationManager().GetRelationObjects( MassHandle, FMassEntityHandle::FromNumber(Subject));
1645 Вызывает OutObjects.Reserve(MassObjects.Num())
1646 Перебор — for (const FMassEntityHandle& Handle : MassObjects)
1648   Вызывает OutObjects.Add(Handle.AsNumber())
```

<a id="sym-234538"></a>

## UEditorDataStorage::GetRelationSubjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1652 · function

```
void UEditorDataStorage::GetRelationSubjects(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object,TArray<UE::Editor::DataStorage::RowHandle> & OutSubjects) const
```

AST · строки 1652–1678

```
1657 Объявляет — using namespace UE::Editor::DataStorage;
1658 Вызывает OutSubjects.Reset()
1660 Если (!ActiveEditorEntityManager)
1662   Завершает вызов без значения
1665 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1667   Завершает вызов без значения
1669 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1670 Объявляет — TArray<FMassEntityHandle> MassSubjects = ActiveEditorEntityManager->GetRelationManager().GetRelationSubjects( MassHandle, FMassEntityHandle::FromNumber(Object));
1673 Вызывает OutSubjects.Reserve(MassSubjects.Num())
1674 Перебор — for (const FMassEntityHandle& Handle : MassSubjects)
1676   Вызывает OutSubjects.Add(Handle.AsNumber())
```

<a id="sym-234539"></a>

## UEditorDataStorage::GetRelationObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1680 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetRelationObject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject) const
```

AST · строки 1680–1691

```
1684 Объявляет — using namespace UE::Editor::DataStorage;
1686 Объявляет — TArray<RowHandle> Objects;
1687 Вызывает GetRelationObjects(Type, Subject, Objects)
1690 Возвращает Objects.Num() > 0 ? Objects[0] : InvalidRowHandle
```

<a id="sym-234540"></a>

## UEditorDataStorage::GetRelationSubject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1693 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetRelationSubject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object) const
```

AST · строки 1693–1704

```
1697 Объявляет — using namespace UE::Editor::DataStorage;
1699 Объявляет — TArray<RowHandle> Subjects;
1700 Вызывает GetRelationSubjects(Type, Object, Subjects)
1703 Возвращает Subjects.Num() > 0 ? Subjects[0] : InvalidRowHandle
```

<a id="sym-234541"></a>

## UEditorDataStorage::IsDescendantOf

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1706 · function

```
bool UEditorDataStorage::IsDescendantOf(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Descendant,UE::Editor::DataStorage::RowHandle Ancestor,bool bIncludeSelf) const
```

AST · строки 1706–1718

```
1712 Если (!ActiveEditorEntityManager)
1714   Возвращает false
1717 Возвращает Environment->GetHierarchicalRelationManager().IsDescendantOf(*this, Type, Descendant, Ancestor, bIncludeSelf)
```

<a id="sym-234542"></a>

## UEditorDataStorage::GetHierarchyRoot

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1720 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetHierarchyRoot(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 1720–1730

```
1724 Если (!ActiveEditorEntityManager)
1726   Возвращает UE::Editor::DataStorage::InvalidRowHandle
1729 Возвращает Environment->GetHierarchicalRelationManager().GetHierarchyRoot(*this, Type, Row)
```

<a id="sym-234543"></a>

## UEditorDataStorage::GetHierarchyDepth

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1732 · function

```
int32 UEditorDataStorage::GetHierarchyDepth(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 1732–1742

```
1736 Если (!ActiveEditorEntityManager)
1738   Возвращает 0
1741 Возвращает Environment->GetHierarchicalRelationManager().GetHierarchyDepth(*this, Type, Row)
```

<a id="sym-234544"></a>

## UEditorDataStorage::GetDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1744 · function

```
void UEditorDataStorage::GetDescendants(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Ancestor,TArray<UE::Editor::DataStorage::RowHandle> & OutDescendants) const
```

AST · строки 1744–1756

```
1749 Если (!ActiveEditorEntityManager)
1751   Вызывает OutDescendants.Reset()
1752   Завершает вызов без значения
1755 Вызывает Environment->GetHierarchicalRelationManager().GetDescendants(*this, Type, Ancestor, OutDescendants)
```

<a id="sym-234545"></a>

## UEditorDataStorage::GetAncestors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1758 · function

```
void UEditorDataStorage::GetAncestors(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Descendant,TArray<UE::Editor::DataStorage::RowHandle> & OutAncestors) const
```

AST · строки 1758–1770

```
1763 Если (!ActiveEditorEntityManager)
1765   Вызывает OutAncestors.Reset()
1766   Завершает вызов без значения
1769 Вызывает Environment->GetHierarchicalRelationManager().GetAncestors(*this, Type, Descendant, OutAncestors)
```

<a id="sym-234546"></a>

## UEditorDataStorage::TraverseDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1772 · function

```
void UEditorDataStorage::TraverseDescendants(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle StartRow,FRelationTraversalCallback Callback,ETraversalOrder Order,int32 MaxDepth) const
```

AST · строки 1772–1785

```
1779 Если (!ActiveEditorEntityManager)
1781   Завершает вызов без значения
1784 Вызывает Environment->GetHierarchicalRelationManager().TraverseDescendants(*this, Type, StartRow, Callback, Order, MaxDepth)
```

<a id="sym-234547"></a>

## UEditorDataStorage::ForEachRelationObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1787 · function

```
void UEditorDataStorage::ForEachRelationObject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,TFunctionRef<void (UE::Editor::DataStorage::RowHandle)> Callback) const
```

AST · строки 1787–1811

```
1792 Объявляет — using namespace UE::Editor::DataStorage;
1794 Если (!ActiveEditorEntityManager)
1796   Завершает вызов без значения
1799 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1801   Завершает вызов без значения
1804 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1805 Вызывает ActiveEditorEntityManager->GetRelationManager().ForEachRelationObject( MassHandle, FMassEntityHandle::FromNumber(Subject), [&Callback](FMassEntityHandle MassHandle) { Callback(MassHandle.AsNumber()); })
```

<a id="sym-234548"></a>

## UEditorDataStorage::ForEachRelationObject::__anon402f5ca00d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1808 · function

```
UEditorDataStorage::ForEachRelationObject::__anon402f5ca00d02(FMassEntityHandle MassHandle)
```

Лямбда AST · строки 1808–1810

```
1807 Захват лямбды — [&Callback]
1809 Вызывает Callback(MassHandle.AsNumber())
```

<a id="sym-234549"></a>

## UEditorDataStorage::ForEachRelationSubject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1813 · function

```
void UEditorDataStorage::ForEachRelationSubject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object,TFunctionRef<void (UE::Editor::DataStorage::RowHandle)> Callback) const
```

AST · строки 1813–1837

```
1818 Объявляет — using namespace UE::Editor::DataStorage;
1820 Если (!ActiveEditorEntityManager)
1822   Завершает вызов без значения
1825 Если (!Environment->GetRelationAdapter().HasMassRelationData(Type))
1827   Завершает вызов без значения
1830 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1831 Вызывает ActiveEditorEntityManager->GetRelationManager().ForEachRelationSubject( MassHandle, FMassEntityHandle::FromNumber(Object), [&Callback](FMassEntityHandle MassHandle) { Callback(MassHandle.AsNumber()); })
```

<a id="sym-234550"></a>

## UEditorDataStorage::ForEachRelationSubject::__anon402f5ca00e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1834 · function

```
UEditorDataStorage::ForEachRelationSubject::__anon402f5ca00e02(FMassEntityHandle MassHandle)
```

Лямбда AST · строки 1834–1836

```
1833 Захват лямбды — [&Callback]
1835 Вызывает Callback(MassHandle.AsNumber())
```

<a id="sym-234551"></a>

## UEditorDataStorage::TraverseAncestors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1839 · function

```
void UEditorDataStorage::TraverseAncestors(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Descendant,TFunctionRef<bool (UE::Editor::DataStorage::RowHandle,int32)> Callback) const
```

AST · строки 1839–1858

```
1844 Объявляет — using namespace UE::Editor::DataStorage;
1846 Объявляет — constexpr int32 MaxAncestorWalkDepth = 65536;
1847 Объявляет — RowHandle Current = GetRelationObject(Type, Descendant);
1848 Объявляет — int32 Depth = 1;
1849 Цикл с условием — while (Current != InvalidRowHandle && Depth < MaxAncestorWalkDepth)
1851   Если (!Callback(Current, Depth))
1853     Выходит из ближайшего цикла или switch — break;
1855   Записывает в Current значение GetRelationObject(Type, Current)
1856   Операция — ++Depth
```

<a id="sym-234552"></a>

## UEditorDataStorage::ComputeDescendantCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1860 · function

```
int32 UEditorDataStorage::ComputeDescendantCount(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Ancestor) const
```

AST · строки 1860–1871

```
1864 Объявляет — int32 Count = 0;
1865 Вызывает TraverseDescendants(Type, Ancestor, [&Count](UE::Editor::DataStorage::RowHandle, UE::Editor::DataStorage::RowHandle, int32) { ++Count; })
1870 Возвращает Count
```

<a id="sym-234553"></a>

## UEditorDataStorage::ComputeDescendantCount::__anon402f5ca00f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1867 · function

```
UEditorDataStorage::ComputeDescendantCount::__anon402f5ca00f02(UE::Editor::DataStorage::RowHandle, UE::Editor::DataStorage::RowHandle, int32)
```

Лямбда AST · строки 1867–1869

```
1866 Захват лямбды — [&Count]
1868 Операция — ++Count
```

<a id="sym-234554"></a>

## UEditorDataStorage::HasRelationSubjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1873 · function

```
bool UEditorDataStorage::HasRelationSubjects(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object) const
```

AST · строки 1873–1887

```
1877 Объявляет — using namespace UE::Editor::DataStorage;
1879 Если (!ActiveEditorEntityManager || !Environment->GetRelationAdapter().HasMassRelationData(Type))
1881   Возвращает false
1884 Объявляет — const UE::Mass::FTypeHandle MassHandle = Environment->GetRelationAdapter().GetMassHandle(Type);
1885 Возвращает ActiveEditorEntityManager->GetRelationManager().HasRelationSubjects( MassHandle, FMassEntityHandle::FromNumber(Object))
```

<a id="sym-234555"></a>

## UEditorDataStorage::RegisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1889 · function

```
void UEditorDataStorage::RegisterTickGroup(FName GroupName,UE::Editor::DataStorage::EQueryTickPhase Phase,FName BeforeGroup,FName AfterGroup,UE::Editor::DataStorage::EExecutionMode ExecutionMode)
```

AST · строки 1889–1893

```
1892 Вызывает Environment->GetQueryStore().RegisterTickGroup(GroupName, Phase, BeforeGroup, AfterGroup, ExecutionMode)
```

<a id="sym-234556"></a>

## UEditorDataStorage::UnregisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1895 · function

```
void UEditorDataStorage::UnregisterTickGroup(FName GroupName,UE::Editor::DataStorage::EQueryTickPhase Phase)
```

AST · строки 1895–1898

```
1897 Вызывает Environment->GetQueryStore().UnregisterTickGroup(GroupName, Phase)
```

<a id="sym-234557"></a>

## UEditorDataStorage::RegisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1900 · function

```
UE::Editor::DataStorage::QueryHandle UEditorDataStorage::RegisterQuery(UE::Editor::DataStorage::FQueryDescription && Query)
```

AST · строки 1900–1905

```
1902 Возвращает (ActiveEditorEntityManager && ActiveEditorPhaseManager) ? Environment->GetQueryStore().RegisterQuery(MoveTemp(Query), *Environment, *ActiveEditorEntityManager, *ActiveEditorPhaseManager).Packed() : UE::Editor::DataStorage::InvalidQueryHandle
```

<a id="sym-234558"></a>

## UEditorDataStorage::UnregisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1907 · function

```
void UEditorDataStorage::UnregisterQuery(UE::Editor::DataStorage::QueryHandle Query)
```

AST · строки 1907–1914

```
1909 Если (ActiveEditorEntityManager && ActiveEditorPhaseManager)
1911   Объявляет — const UE::Editor::DataStorage::FExtendedQueryStore::Handle StorageHandle(Query);
1912   Вызывает Environment->GetQueryStore().UnregisterQuery(StorageHandle, *ActiveEditorEntityManager, *ActiveEditorPhaseManager)
```

<a id="sym-234559"></a>

## UEditorDataStorage::GetQueryDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1916 · function

```
const UE::Editor::DataStorage::FQueryDescription & UEditorDataStorage::GetQueryDescription(UE::Editor::DataStorage::QueryHandle Query) const
```

Границы Ctags · строки 1916–1920

```
1918 Объявляет — const UE::Editor::DataStorage::FExtendedQueryStore::Handle StorageHandle(Query);
1919 Возвращает Environment->GetQueryStore().GetQueryDescription(StorageHandle)
```

<a id="sym-234560"></a>

## UEditorDataStorage::CalculateQueryTablesTopologyHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1922 · function

```
uint64 UEditorDataStorage::CalculateQueryTablesTopologyHash(UE::Editor::DataStorage::QueryHandle Query) const
```

AST · строки 1922–1926

```
1924 Объявляет — const UE::Editor::DataStorage::FExtendedQueryStore::Handle StorageHandle(Query);
1925 Возвращает Environment->GetQueryStore().CalculateQueryTablesTopologyHash(StorageHandle)
```

<a id="sym-234561"></a>

## UEditorDataStorage::GetQueryTickGroupName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1928 · function

```
FName UEditorDataStorage::GetQueryTickGroupName(UE::Editor::DataStorage::EQueryTickGroups Group) const
```

AST · строки 1928–1952

```
1930 Объявляет — using namespace UE::Editor::DataStorage;
1932 Выбор ветви — switch (Group)
1934   Ветка EQueryTickGroups::Default
1935     Возвращает TickGroupName_Default
1936   Ветка EQueryTickGroups::PreUpdate
1937     Возвращает TickGroupName_PreUpdate
1938   Ветка EQueryTickGroups::Update
1939     Возвращает TickGroupName_Update
1940   Ветка EQueryTickGroups::PostUpdate
1941     Возвращает TickGroupName_PostUpdate
1942   Ветка EQueryTickGroups::SyncExternalToDataStorage
1943     Возвращает TickGroupName_SyncExternalToDataStorage
1944   Ветка EQueryTickGroups::SyncDataStorageToExternal
1945     Возвращает TickGroupName_SyncDataStorageToExternal
1946   Ветка EQueryTickGroups::SyncWidgets
1947     Возвращает TickGroupName_SyncWidget
1948   Ветка default
1949     Вызывает checkf(false, TEXT("EQueryTickGroups value %i can't be translated to a group name by this Data Storage backend."), static_cast<int>(Group))
1950     Возвращает NAME_None
```

<a id="sym-234562"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1954 · function

```
UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query)
```

AST · строки 1954–1969

```
1956 Объявляет — using namespace UE::Editor::DataStorage;
1957 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.RunQuery)
1959 Если (ActiveEditorEntityManager)
1962   Объявляет — const FExtendedQueryStore::Handle StorageHandle(Query);
1963   Возвращает Environment->GetQueryStore().RunQuery(*ActiveEditorEntityManager, StorageHandle)
1965 Иначе
1967   Возвращает FQueryResult()
```

<a id="sym-234563"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1971 · function

```
UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::DirectQueryCallbackRef Callback)
```

AST · строки 1971–1989

```
1974 Объявляет — using namespace UE::Editor::DataStorage;
1976 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.RunQuery)
1978 Если (ActiveEditorEntityManager)
1980   Объявляет — FActiveCallScope Scope(*this);
1981   Объявляет — const FExtendedQueryStore::Handle StorageHandle(Query);
1982   Возвращает Environment->GetQueryStore().RunQuery(*ActiveEditorEntityManager, *Environment, StorageHandle, EDirectQueryExecutionFlags::Default, Callback)
1985 Иначе
1987   Возвращает FQueryResult()
```

<a id="sym-234564"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 1991 · function

```
UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::EDirectQueryExecutionFlags InFlags,UE::Editor::DataStorage::DirectQueryCallbackRef Callback)
```

AST · строки 1991–2009

```
1995 Объявляет — using namespace UE::Editor::DataStorage;
1997 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.RunQuery)
1999 Если (ActiveEditorEntityManager)
2001   Объявляет — FActiveCallScope Scope(*this);
2002   Объявляет — const FExtendedQueryStore::Handle StorageHandle(Query);
2003   Возвращает Environment->GetQueryStore().RunQuery(*ActiveEditorEntityManager, *Environment, StorageHandle, InFlags, Callback)
2005 Иначе
2007   Возвращает FQueryResult()
```

<a id="sym-234565"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2011 · function

```
UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::ERunQueryFlags InFlags,const UE::Editor::DataStorage::Queries::TQueryFunction<void> & Callback)
```

AST · строки 2011–2030

```
2016 Объявляет — using namespace UE::Editor::DataStorage;
2018 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.RunQuery)
2020 Если (ActiveEditorEntityManager)
2022   Объявляет — FActiveCallScope Scope(*this);
2023   Возвращает Environment->GetQueryStore().RunQuery(*ActiveEditorEntityManager, *Environment, FExtendedQueryStore::Handle(Query), InFlags, Callback)
2026 Иначе
2028   Возвращает FQueryResult()
```

<a id="sym-234566"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2032 · function

```
UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::ERunQueryFlags InFlags,const UE::Editor::DataStorage::Queries::TConstQueryFunction<void> & Callback) const
```

AST · строки 2032–2051

```
2037 Объявляет — using namespace UE::Editor::DataStorage;
2039 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TEDS.RunQuery)
2041 Если (ActiveEditorEntityManager)
2043   Объявляет — FActiveCallScope Scope(*this);
2044   Возвращает Environment->GetQueryStore().RunQuery(*ActiveEditorEntityManager, *Environment, FExtendedQueryStore::Handle(Query), InFlags, Callback)
2047 Иначе
2049   Возвращает FQueryResult()
```

<a id="sym-234567"></a>

## UEditorDataStorage::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2053 · function

```
void UEditorDataStorage::ActivateQueries(FName ActivationName)
```

AST · строки 2053–2059

```
2055 Если (ActiveEditorEntityManager)
2057   Вызывает Environment->GetQueryStore().ActivateQueries(ActivationName)
```

<a id="sym-234568"></a>

## UEditorDataStorage::LookupMappedRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2061 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorage::LookupMappedRow(const FName & Domain,const UE::Editor::DataStorage::FMapKeyView & Key) const
```

AST · строки 2061–2065

```
2064 Возвращает Environment->GetMappingTable().Lookup(UE::Editor::DataStorage::EGlobalLockScope::Public, Domain, Key)
```

<a id="sym-234569"></a>

## UEditorDataStorage::MapRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2067 · function

```
void UEditorDataStorage::MapRow(const FName & Domain,UE::Editor::DataStorage::FMapKey Key,UE::Editor::DataStorage::RowHandle Row)
```

AST · строки 2067–2070

```
2069 Вызывает Environment->GetMappingTable().Map(UE::Editor::DataStorage::EGlobalLockScope::Public, Domain, MoveTemp(Key), Row)
```

<a id="sym-234570"></a>

## UEditorDataStorage::BatchMapRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2072 · function

```
void UEditorDataStorage::BatchMapRows(const FName & Domain,TArrayView<TPair<UE::Editor::DataStorage::FMapKey,UE::Editor::DataStorage::RowHandle>> MapRowPairs)
```

AST · строки 2072–2076

```
2075 Вызывает Environment->GetMappingTable().BatchMap(UE::Editor::DataStorage::EGlobalLockScope::Public, Domain, MapRowPairs)
```

<a id="sym-234571"></a>

## UEditorDataStorage::RemapRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2078 · function

```
void UEditorDataStorage::RemapRow(const FName & Domain,const UE::Editor::DataStorage::FMapKeyView & OriginalKey,UE::Editor::DataStorage::FMapKey NewKey)
```

AST · строки 2078–2082

```
2081 Вызывает Environment->GetMappingTable().Remap(UE::Editor::DataStorage::EGlobalLockScope::Public, Domain, OriginalKey, MoveTemp(NewKey))
```

<a id="sym-234572"></a>

## UEditorDataStorage::RemoveRowMapping

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2084 · function

```
void UEditorDataStorage::RemoveRowMapping(const FName & Domain,const UE::Editor::DataStorage::FMapKeyView & Key)
```

AST · строки 2084–2088

```
2087 Вызывает Environment->GetMappingTable().Remove(UE::Editor::DataStorage::EGlobalLockScope::Public, Domain, Key)
```

<a id="sym-234573"></a>

## UEditorDataStorage::OnUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2090 · function

```
UE::Editor::DataStorage::FTypedElementOnDataStorageUpdate & UEditorDataStorage::OnUpdate()
```

Границы Ctags · строки 2090–2093

```
2092 Возвращает OnUpdateDelegate
```

<a id="sym-234574"></a>

## UEditorDataStorage::OnUpdateCompleted

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2095 · function

```
UE::Editor::DataStorage::FTypedElementOnDataStorageUpdate & UEditorDataStorage::OnUpdateCompleted()
```

Границы Ctags · строки 2095–2098

```
2097 Возвращает OnUpdateCompletedDelegate
```

<a id="sym-234575"></a>

## UEditorDataStorage::RegisterCooperativeUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2100 · function

```
void UEditorDataStorage::RegisterCooperativeUpdate(const FName & TaskName,ECooperativeTaskPriority Priority,FOnCooperativeUpdate Callback)
```

AST · строки 2100–2141

```
2102 Вызывает checkf(!bRunningCooperativeUpdate, TEXT("Cooperative tasks can't be added to TEDS during the cooperative task update."))
2104 Объявляет — uint8 OrderValue;
2115 Выбор ветви — switch (Priority)
2117   Ветка ECooperativeTaskPriority::High
2120     Записывает в OrderValue значение 2
2121     Выходит из ближайшего цикла или switch — break;
2122   Ветка ECooperativeTaskPriority::Medium
2123     Записывает в OrderValue значение 4
2124     Выходит из ближайшего цикла или switch — break;
2125   Ветка ECooperativeTaskPriority::Low
2126     Операция — [[fallthrough]];
2127   Ветка default
2128     Записывает в OrderValue значение 8
2129     Выходит из ближайшего цикла или switch — break;
2134 Вызывает CooperativeTasks.Add(FCooperativeTask { .Callback = MoveTemp(Callback), .Name = TaskName, .OrderResetValue = OrderValue, .Order = OrderValue })
```

<a id="sym-234576"></a>

## UEditorDataStorage::UnregisterCooperativeUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2143 · function

```
void UEditorDataStorage::UnregisterCooperativeUpdate(const FName & TaskName)
```

AST · строки 2143–2153

```
2145 Вызывает checkf(!bRunningCooperativeUpdate, TEXT("Cooperative tasks can't be removed from TEDS during the cooperative task update."))
2147 Если (uint32 Index = CooperativeTasks.IndexOfByPredicate([&TaskName](const FCooperativeTask& Task) { return Task.Name == TaskName; }); Index != INDEX_NONE)
2151   Вызывает CooperativeTasks.RemoveAt(Index)
```

<a id="sym-234577"></a>

## UEditorDataStorage::UnregisterCooperativeUpdate::__anon402f5ca01002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2147 · function

```
UEditorDataStorage::UnregisterCooperativeUpdate::__anon402f5ca01002(const FCooperativeTask& Task)
```

Лямбда AST · строки 2147–2147

```
2147 Захват лямбды — [&TaskName]
2147 Возвращает Task.Name == TaskName
```

<a id="sym-234578"></a>

## UEditorDataStorage::TickCooperativeTasks

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2155 · function

```
void UEditorDataStorage::TickCooperativeTasks()
```

AST · строки 2155–2288

```
2161 Объявляет — const FTimespan MinTimePerTick = FTimespan::FromMilliseconds(CooperativeTasks_MinTimePerFrameMs.GetValueOnGameThread());
2165 Объявляет — const FTimespan MinTimePerTask = FTimespan::FromMilliseconds(CooperativeTasks_MinTimePerTaskMs.GetValueOnGameThread());
2167 Объявляет — int64 TargetFrameRate = FMath::Clamp(CooperativeTasks_TargetFrameRate.GetValueOnGameThread(), 16, 120);
2168 Объявляет — const FTimespan TargetFrameDuration = FTimespan::FromMilliseconds(1000.0 / static_cast<double>(TargetFrameRate));
2170 Объявляет — const FTimespan OverBudgetReportThreshold = FTimespan::FromMilliseconds(CooperativeTasks_ReportThresholdMs.GetValueOnGameThread());
2172 Если (!CooperativeTasks.IsEmpty())
2174   Вызывает TEDS_EVENT_SCOPE("Tick time sliced tasks")
2176   Записывает в bRunningCooperativeUpdate значение true
2180   Объявляет — FTimespan LastFrameDuration( FTimespan::FromSeconds(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - CooperativeTickStartTime)) + LastFrameCooperativeTickDuration);
2184   Объявляет — FTimespan RemainingTime;
2185   Если (LastFrameDuration < (TargetFrameDuration - MinTimePerTick))
2188     Записывает в RemainingTime значение TargetFrameDuration - LastFrameDuration
2189     Записывает в CooperativeTaskIdleFrameCount значение 0
2191   Иначе
2194     Если (CooperativeTaskIdleFrameCount < CooperativeTasks_MaxIdleFrames.GetValueOnGameThread())
2196       Ветка препроцессора — #if COUNTERSTRACE_ENABLED
2197         Вызывает SET_FLOAT_STAT(STAT_TedsCore_CoopTaskTimeMs, 0.0)
2198         Вызывает TRACE_COUNTER_SET(COUNTER_TedsCore_CoopTaskTimeMs, 0.0)
2200       Записывает в LastFrameCooperativeTickDuration значение 0
2201       Записывает в bRunningCooperativeUpdate значение false
2202       Записывает в CooperativeTickStartTime значение FPlatformTime::Cycles64()
2203       Операция — CooperativeTaskIdleFrameCount++
2204       Завершает вызов без значения
2206     Иначе
2208       Записывает в RemainingTime значение MinTimePerTick
2212   Ветка препроцессора — #if COUNTERSTRACE_ENABLED
2213     Объявляет — double RemainingTimeMs = RemainingTime.GetTotalMilliseconds();
2214     Вызывает SET_FLOAT_STAT(STAT_TedsCore_CoopTaskTimeMs, RemainingTimeMs)
2215     Вызывает TRACE_COUNTER_SET(COUNTER_TedsCore_CoopTaskTimeMs, RemainingTimeMs)
2220   Перебор — for (FCooperativeTask& Task : CooperativeTasks)
2222     Записывает в Task.Order значение Task.Order > 0 ? Task.Order - 1 : Task.Order
2223     Записывает в Task.bHasRun значение false
2226   Объявляет — int32 CurrentTaskIndex = 0;
2228   Объявляет — uint64 ProcessingStartTime = FPlatformTime::Cycles64();
2229   Цикл с условием — while (CurrentTaskIndex < CooperativeTasks.Num())
2231     Объявляет — FCooperativeTask& CurrentTask = CooperativeTasks[CurrentTaskIndex];
2233     Если (!CurrentTask.bHasRun)
2235       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT( *FString::Printf(TEXT("[TEDS] Tick time sliced tasks: '%s'"), *CurrentTask.Name.ToString()))
2241       Объявляет — uint64 TaskStartTime = FPlatformTime::Cycles64();
2243       Вызывает CurrentTask.Callback(RemainingTime)
2244       Записывает в CurrentTask.Order значение CurrentTask.OrderResetValue
2245       Записывает в CurrentTask.bHasRun значение true
2247       Объявляет — FTimespan TaskDuration(FTimespan::FromSeconds(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - TaskStartTime)));
2248       Если (TaskDuration > RemainingTime + OverBudgetReportThreshold)
2254         Вызывает UE_LOGF(LogEditorDataStorage, Verbose, "Time sliced task: '%ls' took %.2fms, but was allotted %.2fms", *CurrentTask.Name.ToString(), TaskDuration.GetTotalMilliseconds(), RemainingTime.GetTotalMilliseconds())
2260       Цикл — for (int32 Index = CurrentTaskIndex + 1; Index < CooperativeTasks.Num(); Index++)
2262         Если (CooperativeTasks[Index - 1].Order >= CooperativeTasks[Index].Order)
2264           Вызывает Swap(CooperativeTasks[Index - 1], CooperativeTasks[Index])
2266         Иначе
2268           Выходит из ближайшего цикла или switch — break;
2272     Иначе
2274       Операция — CurrentTaskIndex++
2277     Записывает в LastFrameCooperativeTickDuration значение FTimespan::FromSeconds(FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - ProcessingStartTime))
2278     Если (LastFrameCooperativeTickDuration >= RemainingTime)
2280       Выходит из ближайшего цикла или switch — break;
2284   Записывает в bRunningCooperativeUpdate значение false
2286   Записывает в CooperativeTickStartTime значение FPlatformTime::Cycles64()
```

<a id="sym-234579"></a>

## UEditorDataStorage::IsAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2290 · function

```
bool UEditorDataStorage::IsAvailable() const
```

Возвращает результат bool с аргументами ActiveEditorEntityManager. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2290–2293

```
2292 Возвращает bool(ActiveEditorEntityManager)
```

<a id="sym-234580"></a>

## UEditorDataStorage::GetExternalSystemAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2295 · function

```
void * UEditorDataStorage::GetExternalSystemAddress(UClass * Target)
```

AST · строки 2295–2302

```
2297 Если (Target && Target->IsChildOf<USubsystem>())
2299   Возвращает FMassSubsystemAccess::FetchSubsystemInstance(/*World=*/nullptr, Target)
2301 Возвращает nullptr
```

<a id="sym-234581"></a>

## UEditorDataStorage::SupportsExtension

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2304 · function

```
bool UEditorDataStorage::SupportsExtension(FName Extension) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2304–2307

```
2306 Возвращает false
```

<a id="sym-234582"></a>

## UEditorDataStorage::ListExtensions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2309 · function

```
void UEditorDataStorage::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

AST · строки 2309–2311

```
2310 Пустое тело функции.
```

<a id="sym-234583"></a>

## UEditorDataStorage::PreparePhase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2313 · function

```
void UEditorDataStorage::PreparePhase(UE::Editor::DataStorage::EQueryTickPhase Phase,float DeltaTime)
```

AST · строки 2313–2331

```
2315 Объявляет — using namespace UE::Editor::DataStorage;
2317 Если (ActiveEditorEntityManager)
2323   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
2324   Вызывает Environment->GetQueryStore().RunPhasePreambleQueries(*ActiveEditorEntityManager, *Environment, Phase, DeltaTime)
```

<a id="sym-234584"></a>

## UEditorDataStorage::FinalizePhase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2333 · function

```
void UEditorDataStorage::FinalizePhase(UE::Editor::DataStorage::EQueryTickPhase Phase,float DeltaTime)
```

AST · строки 2333–2364

```
2335 Объявляет — using namespace UE::Editor::DataStorage;
2337 Если (ActiveEditorEntityManager)
2348   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
2349   Вызывает Environment->GetQueryStore().RunPhasePostambleQueries(*ActiveEditorEntityManager, *Environment, Phase, DeltaTime)
2353   Если (Phase == EQueryTickPhase::FrameEnd )
2355     Вызывает Environment->GetHierarchicalRelationManager().ProcessRebalancing(*this)
2359   Операция — ActiveCallsCount--
2360   Вызывает checkf(ActiveCallsCount == 0, TEXT("During phase finalization there should be no TEDS running."))
2361   Вызывает Environment->FlushCommands()
2362   Операция — ActiveCallsCount++
```

<a id="sym-234585"></a>

## UEditorDataStorage::Reset

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2366 · function

```
void UEditorDataStorage::Reset()
```

AST · строки 2366–2391

```
2368 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Resetting TEDS Core.")
2370 Если (UMassEntityEditorSubsystem* Mass = UMassEntityEditorSubsystem::Get())
2372   Вызывает Mass->GetOnPostTickDelegate().Remove(OnPostMassTickHandle)
2373   Вызывает Mass->GetOnPreTickDelegate().Remove(OnPreMassTickHandle)
2375 Вызывает OnPostMassTickHandle.Reset()
2376 Вызывает OnPreMassTickHandle.Reset()
2378 Если (ActiveEditorEntityManager && ActiveEditorPhaseManager)
2380   Вызывает Environment->GetQueryStore().Clear(*ActiveEditorEntityManager.Get(), *ActiveEditorPhaseManager.Get())
2381   Вызывает Environment->GetTableManager().Clear()
2384 Вызывает checkf(Environment.IsUnique(), TEXT("UEditorDataStorage should hold the last reference to the Environment and be the one to delete it."))
2385 Вызывает Environment.Reset()
2387 Вызывает ActiveEditorPhaseManager.Reset()
2388 Вызывает ActiveEditorEntityManager.Reset()
2390 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Reset TEDS Core.")
```

<a id="sym-234586"></a>

## UEditorDataStorage::GetEnvironmentPtr

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2393 · function

```
TSharedPtr<UE::Editor::DataStorage::FEnvironment> UEditorDataStorage::GetEnvironmentPtr()
```

AST · строки 2393–2396

```
2395 Возвращает Environment
```

<a id="sym-234587"></a>

## UEditorDataStorage::GetEnvironmentPtr

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2398 · function

```
TSharedPtr<const UE::Editor::DataStorage::FEnvironment> UEditorDataStorage::GetEnvironmentPtr() const
```

AST · строки 2398–2401

```
2400 Возвращает Environment
```

<a id="sym-234588"></a>

## UEditorDataStorage::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2403 · function

```
UE::Editor::DataStorage::FEnvironment & UEditorDataStorage::GetEnvironment()
```

Границы Ctags · строки 2403–2407

```
2405 Вызывает checkf(Environment, TEXT("Unable to retrieve the environment before TEDS Core has been initialized."))
2406 Возвращает *Environment
```

<a id="sym-234589"></a>

## UEditorDataStorage::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2409 · function

```
const UE::Editor::DataStorage::FEnvironment & UEditorDataStorage::GetEnvironment() const
```

Границы Ctags · строки 2409–2413

```
2411 Вызывает checkf(Environment, TEXT("Unable to retrieve the environment before TEDS Core has been initialized."))
2412 Возвращает *Environment
```

<a id="sym-234590"></a>

## UEditorDataStorage::DebugPrintQueryCallbacks

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2415 · function

```
void UEditorDataStorage::DebugPrintQueryCallbacks(FOutputDevice & Output)
```

AST · строки 2415–2418

```
2417 Вызывает Environment->GetQueryStore().DebugPrintQueryCallbacks(Output)
```

<a id="sym-234591"></a>

## UEditorDataStorage::AddReferencedObjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.cpp, строка 2420 · function

```
void UEditorDataStorage::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 2420–2431

```
2422 Вызывает Super::AddReferencedObjects(InThis, Collector)
2424 Объявляет — UEditorDataStorage* Database = static_cast<UEditorDataStorage*>(InThis);
2426 Перебор — for (auto& FactoryPair : Database->Factories)
2428   Вызывает Collector.AddReferencedObject(FactoryPair.Instance)
2429   Вызывает Collector.AddReferencedObject(FactoryPair.Type)
```

<a id="sym-234592"></a>

## UEditorDataStorage::TFactoryIterator::TFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 55 · prototype

```
UEditorDataStorage::TFactoryIterator::TFactoryIterator()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-234593"></a>

## UEditorDataStorage::TFactoryIterator::TFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 56 · prototype

```
UEditorDataStorage::TFactoryIterator::TFactoryIterator(DatabasePtr InDatabase)
```

[Разбор связанной реализации](symbols-0235.md#sym-234744)

<a id="sym-234594"></a>

## UEditorDataStorage::TFactoryIterator::operator *

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 58 · prototype

```
FactoryPtr UEditorDataStorage::TFactoryIterator::operator *() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234745)

<a id="sym-234595"></a>

## UEditorDataStorage::TFactoryIterator::operator ++

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 59 · prototype

```
ThisType & UEditorDataStorage::TFactoryIterator::operator ++()
```

[Разбор связанной реализации](symbols-0235.md#sym-234746)

<a id="sym-234596"></a>

## UEditorDataStorage::TFactoryIterator::operator bool

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 60 · prototype

```
UEditorDataStorage::TFactoryIterator::operator bool() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234747)

<a id="sym-234597"></a>

## UEditorDataStorage::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 73 · prototype

```
UE_API void UEditorDataStorage::Initialize()
```

[Разбор связанной реализации](symbols-0235.md#sym-234448)

<a id="sym-234598"></a>

## UEditorDataStorage::PostInitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 74 · prototype

```
UE_API void UEditorDataStorage::PostInitialize()
```

[Разбор связанной реализации](symbols-0235.md#sym-234451)

<a id="sym-234599"></a>

## UEditorDataStorage::SetFactories

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 76 · prototype

```
UE_API void UEditorDataStorage::SetFactories(TConstArrayView<UClass * > InFactories)
```

[Разбор связанной реализации](symbols-0235.md#sym-234452)

<a id="sym-234600"></a>

## UEditorDataStorage::ResetFactories

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 77 · prototype

```
UE_API void UEditorDataStorage::ResetFactories()
```

[Разбор связанной реализации](symbols-0235.md#sym-234454)

<a id="sym-234601"></a>

## UEditorDataStorage::CreateFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 80 · prototype

```
UE_API FactoryIterator UEditorDataStorage::CreateFactoryIterator()
```

[Разбор связанной реализации](symbols-0235.md#sym-234455)

Комментарий исходника

```
An iterator which allows traversal of factory instances. Ordered lowest->highest of GetOrder()
```

<a id="sym-234602"></a>

## UEditorDataStorage::CreateFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 82 · prototype

```
UE_API FactoryConstIterator UEditorDataStorage::CreateFactoryIterator() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234456)

Комментарий исходника

```
An iterator which allows traversal of factory instances. Ordered lowest->highest of GetOrder()
```

<a id="sym-234603"></a>

## UEditorDataStorage::FindFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 85 · prototype

```
UE_API const UEditorDataStorageFactory * UEditorDataStorage::FindFactory(const UClass * FactoryType) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234457)

Комментарий исходника

```
Returns factory instance given the type of factory
```

<a id="sym-234604"></a>

## UEditorDataStorage::FindFactory

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 87 · prototype

```
UE_API UEditorDataStorageFactory * UEditorDataStorage::FindFactory(const UClass * FactoryType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234458)

<a id="sym-234605"></a>

## UEditorDataStorage::Deinitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 89 · prototype

```
UE_API void UEditorDataStorage::Deinitialize()
```

[Разбор связанной реализации](symbols-0235.md#sym-234459)

<a id="sym-234606"></a>

## UEditorDataStorage::OnPreMassTick

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 92 · prototype

```
UE_API void UEditorDataStorage::OnPreMassTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0235.md#sym-234460)

Комментарий исходника

```
Triggered at the start of the underlying Mass' tick cycle.
```

<a id="sym-234607"></a>

## UEditorDataStorage::OnPostMassTick

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 94 · prototype

```
UE_API void UEditorDataStorage::OnPostMassTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0235.md#sym-234461)

Комментарий исходника

```
Triggered just before underlying Mass processing completes it's tick cycle.
```

<a id="sym-234608"></a>

## UEditorDataStorage::GetActiveMutableEditorEntityManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 96 · prototype

```
UE_API TSharedPtr<FMassEntityManager> UEditorDataStorage::GetActiveMutableEditorEntityManager()
```

[Разбор связанной реализации](symbols-0235.md#sym-234462)

<a id="sym-234609"></a>

## UEditorDataStorage::GetActiveEditorEntityManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 97 · prototype

```
UE_API TSharedPtr<const FMassEntityManager> UEditorDataStorage::GetActiveEditorEntityManager() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234463)

<a id="sym-234610"></a>

## UEditorDataStorage::ReserveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 100 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::ReserveRow()
```

[Разбор связанной реализации](symbols-0235.md#sym-234464)

<a id="sym-234611"></a>

## UEditorDataStorage::BatchReserveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 101 · prototype

```
UE_API void UEditorDataStorage::BatchReserveRows(int32 Count,TFunctionRef<void (UE::Editor::DataStorage::RowHandle)> ReservationCallback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234465)

<a id="sym-234612"></a>

## UEditorDataStorage::BatchReserveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 102 · prototype

```
UE_API void UEditorDataStorage::BatchReserveRows(TArrayView<UE::Editor::DataStorage::RowHandle> ReservedRows)
```

[Разбор связанной реализации](symbols-0235.md#sym-234466)

<a id="sym-234613"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 103 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddRow(UE::Editor::DataStorage::TableHandle Table,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

[Разбор связанной реализации](symbols-0235.md#sym-234468)

<a id="sym-234614"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 105 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddRow(UE::Editor::DataStorage::TableHandle Table)
```

[Разбор связанной реализации](symbols-0235.md#sym-234467)

<a id="sym-234615"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 106 · prototype

```
UE_API bool UEditorDataStorage::AddRow(UE::Editor::DataStorage::RowHandle ReservedRow,UE::Editor::DataStorage::TableHandle Table)
```

[Разбор связанной реализации](symbols-0235.md#sym-234469)

<a id="sym-234616"></a>

## UEditorDataStorage::AddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 107 · prototype

```
UE_API bool UEditorDataStorage::AddRow(UE::Editor::DataStorage::RowHandle ReservedRow,UE::Editor::DataStorage::TableHandle Table,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

[Разбор связанной реализации](symbols-0235.md#sym-234470)

<a id="sym-234617"></a>

## UEditorDataStorage::BatchAddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 109 · prototype

```
UE_API bool UEditorDataStorage::BatchAddRow(UE::Editor::DataStorage::TableHandle Table,int32 Count,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

[Разбор связанной реализации](symbols-0235.md#sym-234471)

<a id="sym-234618"></a>

## UEditorDataStorage::BatchAddRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 111 · prototype

```
UE_API bool UEditorDataStorage::BatchAddRow(UE::Editor::DataStorage::TableHandle Table,TConstArrayView<UE::Editor::DataStorage::RowHandle> ReservedHandles,UE::Editor::DataStorage::RowCreationCallbackRef OnCreated)
```

[Разбор связанной реализации](symbols-0235.md#sym-234472)

<a id="sym-234619"></a>

## UEditorDataStorage::RemoveRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 113 · prototype

```
UE_API void UEditorDataStorage::RemoveRow(UE::Editor::DataStorage::RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234473)

<a id="sym-234620"></a>

## UEditorDataStorage::BatchRemoveRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 114 · prototype

```
UE_API void UEditorDataStorage::BatchRemoveRows(TConstArrayView<UE::Editor::DataStorage::RowHandle> Rows)
```

[Разбор связанной реализации](symbols-0235.md#sym-234474)

<a id="sym-234621"></a>

## UEditorDataStorage::RemoveAllRowsWithColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 115 · prototype

```
UE_API void UEditorDataStorage::RemoveAllRowsWithColumns(TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234475)

<a id="sym-234622"></a>

## UEditorDataStorage::IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 116 · prototype

```
UE_API bool UEditorDataStorage::IsRowAvailable(UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234476)

<a id="sym-234623"></a>

## UEditorDataStorage::IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 117 · prototype

```
UE_API bool UEditorDataStorage::IsRowAssigned(UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234477)

<a id="sym-234624"></a>

## UEditorDataStorage::IsRowAvailableUnsafe

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 119 · prototype

```
UE_API bool UEditorDataStorage::IsRowAvailableUnsafe(UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234478)

Комментарий исходника

```
Same as IsRowAvailable, but doesn't check if the data storage has been initialized.
```

<a id="sym-234625"></a>

## UEditorDataStorage::IsRowAssignedUnsafe

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 121 · prototype

```
UE_API bool UEditorDataStorage::IsRowAssignedUnsafe(UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234479)

Комментарий исходника

```
Same as IsRowAssigned, but doesn't check if the data storage has been initialized.
```

<a id="sym-234626"></a>

## UEditorDataStorage::FilterRowsBy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 122 · prototype

```
void UEditorDataStorage::FilterRowsBy(UE::Editor::DataStorage::FRowHandleArray & Result,UE::Editor::DataStorage::FRowHandleArrayView Input,EFilterOptions Options,UE::Editor::DataStorage::Queries::TConstQueryFunction<bool> & Filter) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234480)

<a id="sym-234627"></a>

## UEditorDataStorage::AddColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 125 · prototype

```
UE_API void UEditorDataStorage::AddColumn(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234483)

<a id="sym-234628"></a>

## UEditorDataStorage::AddColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 126 · prototype

```
UE_API void UEditorDataStorage::AddColumn(UE::Editor::DataStorage::RowHandle Row,const UE::Editor::DataStorage::FValueTag & Tag,const FName & InValue)
```

[Разбор связанной реализации](symbols-0235.md#sym-234489)

<a id="sym-234629"></a>

## UEditorDataStorage::AddColumnData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 127 · prototype

```
UE_API void UEditorDataStorage::AddColumnData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType,const UE::Editor::DataStorage::ColumnCreationCallbackRef Initializer,UE::Editor::DataStorage::ColumnCopyOrMoveCallback Relocator)
```

[Разбор связанной реализации](symbols-0235.md#sym-234484)

<a id="sym-234630"></a>

## UEditorDataStorage::RemoveColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 130 · prototype

```
UE_API void UEditorDataStorage::RemoveColumn(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234485)

<a id="sym-234631"></a>

## UEditorDataStorage::RemoveColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 131 · prototype

```
UE_API void UEditorDataStorage::RemoveColumn(UE::Editor::DataStorage::RowHandle Row,const UE::Editor::DataStorage::FValueTag & Tag)
```

[Разбор связанной реализации](symbols-0235.md#sym-234490)

<a id="sym-234632"></a>

## UEditorDataStorage::GetColumnData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 132 · prototype

```
UE_API void * UEditorDataStorage::GetColumnData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234487)

<a id="sym-234633"></a>

## UEditorDataStorage::GetColumnData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 133 · prototype

```
UE_API const void * UEditorDataStorage::GetColumnData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234486)

<a id="sym-234634"></a>

## UEditorDataStorage::AddColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 134 · prototype

```
UE_API void UEditorDataStorage::AddColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234488)

<a id="sym-234635"></a>

## UEditorDataStorage::RemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 135 · prototype

```
UE_API void UEditorDataStorage::RemoveColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > Columns)
```

[Разбор связанной реализации](symbols-0235.md#sym-234491)

<a id="sym-234636"></a>

## UEditorDataStorage::AddRemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 136 · prototype

```
UE_API void UEditorDataStorage::AddRemoveColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

[Разбор связанной реализации](symbols-0235.md#sym-234492)

<a id="sym-234637"></a>

## UEditorDataStorage::BatchAddRemoveColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 138 · prototype

```
UE_API void UEditorDataStorage::BatchAddRemoveColumns(TConstArrayView<UE::Editor::DataStorage::RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnsToAdd,TConstArrayView<const UScriptStruct * > ColumnsToRemove)
```

[Разбор связанной реализации](symbols-0235.md#sym-234493)

<a id="sym-234638"></a>

## UEditorDataStorage::HasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 140 · prototype

```
UE_API bool UEditorDataStorage::HasColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234494)

<a id="sym-234639"></a>

## UEditorDataStorage::HasColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 141 · prototype

```
UE_API bool UEditorDataStorage::HasColumns(UE::Editor::DataStorage::RowHandle Row,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234495)

<a id="sym-234640"></a>

## UEditorDataStorage::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 142 · prototype

```
UE_API void UEditorDataStorage::ListColumns(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ColumnListCallbackRef Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234496)

<a id="sym-234641"></a>

## UEditorDataStorage::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 143 · prototype

```
UE_API void UEditorDataStorage::ListColumns(UE::Editor::DataStorage::RowHandle Row,UE::Editor::DataStorage::ColumnListWithDataCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234498)

<a id="sym-234642"></a>

## UEditorDataStorage::MatchesColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 144 · prototype

```
UE_API bool UEditorDataStorage::MatchesColumns(UE::Editor::DataStorage::RowHandle Row,const UE::Editor::DataStorage::Queries::FConditions & Conditions) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234501)

<a id="sym-234643"></a>

## UEditorDataStorage::GenerateDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 146 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GenerateDynamicColumn(const UE::Editor::DataStorage::FDynamicColumnDescription & Description)
```

[Разбор связанной реализации](symbols-0235.md#sym-234503)

<a id="sym-234644"></a>

## UEditorDataStorage::ForEachDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 147 · prototype

```
UE_API void UEditorDataStorage::ForEachDynamicColumn(const UScriptStruct & Template,TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234504)

<a id="sym-234645"></a>

## UEditorDataStorage::RegisterHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 149 · prototype

```
UE_API UE::Editor::DataStorage::FHierarchyHandle UEditorDataStorage::RegisterHierarchy(const UE::Editor::DataStorage::FHierarchyRegistrationParams & Params)
```

[Разбор связанной реализации](symbols-0235.md#sym-234505)

<a id="sym-234646"></a>

## UEditorDataStorage::FindHierarchyByName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 150 · prototype

```
UE_API UE::Editor::DataStorage::FHierarchyHandle UEditorDataStorage::FindHierarchyByName(const FName & Name) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234506)

<a id="sym-234647"></a>

## UEditorDataStorage::IsValidHierarchyHandle

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 151 · prototype

```
UE_API bool UEditorDataStorage::IsValidHierarchyHandle(UE::Editor::DataStorage::FHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234507)

<a id="sym-234648"></a>

## UEditorDataStorage::GetChildTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 152 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GetChildTagType(UE::Editor::DataStorage::FHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234508)

<a id="sym-234649"></a>

## UEditorDataStorage::GetParentTagType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 154 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GetParentTagType(UE::Editor::DataStorage::FHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234509)

<a id="sym-234650"></a>

## UEditorDataStorage::GetHierarchyDataColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 156 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GetHierarchyDataColumnType(UE::Editor::DataStorage::FHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234510)

<a id="sym-234651"></a>

## UEditorDataStorage::GetParentChangedColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 158 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GetParentChangedColumnType(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234511)

<a id="sym-234652"></a>

## UEditorDataStorage::ResolveHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 160 · prototype

```
UE_API void UEditorDataStorage::ResolveHierarchy(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle)
```

[Разбор связанной реализации](symbols-0235.md#sym-234512)

<a id="sym-234653"></a>

## UEditorDataStorage::ListHierarchyNames

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 161 · prototype

```
UE_API void UEditorDataStorage::ListHierarchyNames(TFunctionRef<void (const FName & HierarchyName)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234513)

<a id="sym-234654"></a>

## UEditorDataStorage::SetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 162 · prototype

```
UE_API void UEditorDataStorage::SetParentRow(UE::Editor::DataStorage::FHierarchyHandle,UE::Editor::DataStorage::RowHandle Target,UE::Editor::DataStorage::RowHandle Parent)
```

[Разбор связанной реализации](symbols-0235.md#sym-234514)

<a id="sym-234655"></a>

## UEditorDataStorage::SetUnresolvedParent

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 164 · prototype

```
void UEditorDataStorage::SetUnresolvedParent(UE::Editor::DataStorage::FHierarchyHandle InHierarchyHandle,UE::Editor::DataStorage::RowHandle Target,UE::Editor::DataStorage::FMapKey ParentId,FName MappingDomain)
```

[Разбор связанной реализации](symbols-0235.md#sym-234515)

<a id="sym-234656"></a>

## UEditorDataStorage::GetParentRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 167 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetParentRow(UE::Editor::DataStorage::FHierarchyHandle,UE::Editor::DataStorage::RowHandle Target) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234516)

<a id="sym-234657"></a>

## UEditorDataStorage::CreateParentExtractionFunction

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 169 · prototype

```
UE_API TFunction<UE::Editor::DataStorage::RowHandle (const void *,const UScriptStruct *)> UEditorDataStorage::CreateParentExtractionFunction(UE::Editor::DataStorage::FHierarchyHandle) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234517)

<a id="sym-234658"></a>

## UEditorDataStorage::HasChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 171 · prototype

```
UE_API bool UEditorDataStorage::HasChildren(UE::Editor::DataStorage::FHierarchyHandle,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234519)

<a id="sym-234659"></a>

## UEditorDataStorage::WalkDepthFirst

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 173 · prototype

```
UE_API void UEditorDataStorage::WalkDepthFirst(UE::Editor::DataStorage::FHierarchyHandle,UE::Editor::DataStorage::RowHandle Row,TFunction<void (const ICoreProvider & Context,UE::Editor::DataStorage::RowHandle Owner,UE::Editor::DataStorage::RowHandle Target)> VisitFn,ETraversalOrder TraversalOrder=ETraversalOrder::PreOrder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-234660"></a>

## UEditorDataStorage::IterateChildren

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 178 · prototype

```
UE_API bool UEditorDataStorage::IterateChildren(UE::Editor::DataStorage::FHierarchyHandle,UE::Editor::DataStorage::RowHandle Row,TFunctionRef<bool (const ICoreProvider & Context,UE::Editor::DataStorage::RowHandle Child)> VisitFn) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234521)

<a id="sym-234661"></a>

## UEditorDataStorage::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 184 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddScopeRow()
```

[Разбор связанной реализации](symbols-0236.md#sym-235340)

Комментарий исходника

```
Scope
```

<a id="sym-234662"></a>

## UEditorDataStorage::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 185 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddScopeRow(FStringView Label)
```

[Разбор связанной реализации](symbols-0236.md#sym-235341)

<a id="sym-234663"></a>

## UEditorDataStorage::AddScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 186 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::AddScopeRow(FStringView Label,UE::Editor::DataStorage::RowHandle Parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-234664"></a>

## UEditorDataStorage::RemoveScopeRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 187 · prototype

```
UE_API void UEditorDataStorage::RemoveScopeRow(UE::Editor::DataStorage::RowHandle Row)
```

Реализация для этой записи пока не установлена.

<a id="sym-234665"></a>

## UEditorDataStorage::SetParentScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 188 · prototype

```
UE_API void UEditorDataStorage::SetParentScope(UE::Editor::DataStorage::RowHandle Child,UE::Editor::DataStorage::RowHandle Parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-234666"></a>

## UEditorDataStorage::GetParentScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 189 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetParentScope(UE::Editor::DataStorage::RowHandle Row)
```

Реализация для этой записи пока не установлена.

<a id="sym-234667"></a>

## UEditorDataStorage::GetScopeDataRaw

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 190 · prototype

```
UE_API const void * UEditorDataStorage::GetScopeDataRaw(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

Реализация для этой записи пока не установлена.

<a id="sym-234668"></a>

## UEditorDataStorage::GetScopeDataVersion

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 191 · prototype

```
UE_API UE::Editor::DataStorage::Scope::FScopeDataVersion UEditorDataStorage::GetScopeDataVersion(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

Реализация для этой записи пока не установлена.

<a id="sym-234669"></a>

## UEditorDataStorage::SetScopeData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 193 · prototype

```
UE_API UE::Editor::DataStorage::Scope::FScopeDataVersion UEditorDataStorage::SetScopeData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType,UE::Editor::DataStorage::ColumnCreationCallbackRef Initializer,UE::Editor::DataStorage::ColumnCopyOrMoveCallback Relocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-234670"></a>

## UEditorDataStorage::RemoveScopeData

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 196 · prototype

```
UE_API bool UEditorDataStorage::RemoveScopeData(UE::Editor::DataStorage::RowHandle Row,const UScriptStruct * ColumnType)
```

Реализация для этой записи пока не установлена.

<a id="sym-234671"></a>

## UEditorDataStorage::GetAllVisibleScopeColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 197 · prototype

```
UE_API TArray<const UScriptStruct * > UEditorDataStorage::GetAllVisibleScopeColumns(UE::Editor::DataStorage::RowHandle Row)
```

Реализация для этой записи пока не установлена.

<a id="sym-234672"></a>

## UEditorDataStorage::GetRootScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 199 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetRootScope() const
```

[Разбор связанной реализации](symbols-0236.md#sym-235352)

<a id="sym-234673"></a>

## UEditorDataStorage::GetScopeHierarchy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 200 · prototype

```
UE_API UE::Editor::DataStorage::FHierarchyHandle UEditorDataStorage::GetScopeHierarchy()
```

[Разбор связанной реализации](symbols-0236.md#sym-235351)

<a id="sym-234674"></a>

## UEditorDataStorage::RegisterRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 203 · prototype

```
UE_API UE::Editor::DataStorage::RelationTypeHandle UEditorDataStorage::RegisterRelationType(const UE::Editor::DataStorage::FRelationRegistrationParams & Params)
```

[Разбор связанной реализации](symbols-0235.md#sym-234522)

Комментарий исходника

```
Relations Interface - Relation Type Management
```

<a id="sym-234675"></a>

## UEditorDataStorage::FindRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 205 · prototype

```
UE_API UE::Editor::DataStorage::RelationTypeHandle UEditorDataStorage::FindRelationType(const FName & InName) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234525)

<a id="sym-234676"></a>

## UEditorDataStorage::IsValidRelationType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 207 · prototype

```
UE_API bool UEditorDataStorage::IsValidRelationType(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234526)

<a id="sym-234677"></a>

## UEditorDataStorage::GetRelationTypeTraits

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 209 · prototype

```
UE_API const UE::Editor::DataStorage::FTedsRelationTraits * UEditorDataStorage::GetRelationTypeTraits(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234527)

<a id="sym-234678"></a>

## UEditorDataStorage::ListRelationTypes

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 211 · prototype

```
UE_API void UEditorDataStorage::ListRelationTypes(TFunctionRef<void (UE::Editor::DataStorage::RelationTypeHandle,const FName &)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234528)

<a id="sym-234679"></a>

## UEditorDataStorage::GetRelationSubjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 213 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GetRelationSubjectChangedColumn(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234529)

<a id="sym-234680"></a>

## UEditorDataStorage::GetRelationObjectChangedColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 215 · prototype

```
UE_API const UScriptStruct * UEditorDataStorage::GetRelationObjectChangedColumn(UE::Editor::DataStorage::RelationTypeHandle Type) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234530)

<a id="sym-234681"></a>

## UEditorDataStorage::CreateRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 219 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::CreateRelation(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,UE::Editor::DataStorage::RowHandle Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234531)

Комментарий исходника

```
Relations Interface - Relation Instance Management
```

<a id="sym-234682"></a>

## UEditorDataStorage::BatchCreateRelations

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 223 · prototype

```
UE_API void UEditorDataStorage::BatchCreateRelations(UE::Editor::DataStorage::RelationTypeHandle Type,TConstArrayView<UE::Editor::DataStorage::RowHandle> Subjects,TConstArrayView<UE::Editor::DataStorage::RowHandle> Objects,TArray<UE::Editor::DataStorage::RowHandle> * OutRelationRows=nullptr)
```

[Разбор связанной реализации](symbols-0235.md#sym-234532)

<a id="sym-234683"></a>

## UEditorDataStorage::DestroyRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 228 · prototype

```
UE_API bool UEditorDataStorage::DestroyRelation(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,UE::Editor::DataStorage::RowHandle Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234533)

<a id="sym-234684"></a>

## UEditorDataStorage::HasRelation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 232 · prototype

```
UE_API bool UEditorDataStorage::HasRelation(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,UE::Editor::DataStorage::RowHandle Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234534)

<a id="sym-234685"></a>

## UEditorDataStorage::HasRelationObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 236 · prototype

```
UE_API bool UEditorDataStorage::HasRelationObject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234535)

<a id="sym-234686"></a>

## UEditorDataStorage::HasRelationSubject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 239 · prototype

```
UE_API bool UEditorDataStorage::HasRelationSubject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234536)

<a id="sym-234687"></a>

## UEditorDataStorage::GetRelationObjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 244 · prototype

```
UE_API void UEditorDataStorage::GetRelationObjects(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,TArray<UE::Editor::DataStorage::RowHandle> & OutObjects) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234537)

Комментарий исходника

```
Relations Interface - Relation Queries
```

<a id="sym-234688"></a>

## UEditorDataStorage::GetRelationObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 248 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetRelationObject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234539)

<a id="sym-234689"></a>

## UEditorDataStorage::GetRelationSubjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 251 · prototype

```
UE_API void UEditorDataStorage::GetRelationSubjects(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object,TArray<UE::Editor::DataStorage::RowHandle> & OutSubjects) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234538)

<a id="sym-234690"></a>

## UEditorDataStorage::GetRelationSubject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 255 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetRelationSubject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234540)

<a id="sym-234691"></a>

## UEditorDataStorage::IsDescendantOf

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 260 · prototype

```
UE_API bool UEditorDataStorage::IsDescendantOf(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Descendant,UE::Editor::DataStorage::RowHandle Ancestor,bool bIncludeSelf=false) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234541)

Комментарий исходника

```
Relations Interface - Hierarchical Queries
```

<a id="sym-234692"></a>

## UEditorDataStorage::GetHierarchyRoot

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 265 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::GetHierarchyRoot(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234542)

<a id="sym-234693"></a>

## UEditorDataStorage::GetHierarchyDepth

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 268 · prototype

```
UE_API int32 UEditorDataStorage::GetHierarchyDepth(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234543)

<a id="sym-234694"></a>

## UEditorDataStorage::GetDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 271 · prototype

```
UE_API void UEditorDataStorage::GetDescendants(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Ancestor,TArray<UE::Editor::DataStorage::RowHandle> & OutDescendants) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234544)

<a id="sym-234695"></a>

## UEditorDataStorage::GetAncestors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 275 · prototype

```
UE_API void UEditorDataStorage::GetAncestors(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Descendant,TArray<UE::Editor::DataStorage::RowHandle> & OutAncestors) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234545)

<a id="sym-234696"></a>

## UEditorDataStorage::TraverseDescendants

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 279 · prototype

```
UE_API void UEditorDataStorage::TraverseDescendants(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle StartRow,FRelationTraversalCallback Callback,ETraversalOrder Order=ETraversalOrder::PreOrder,int32 MaxDepth=TNumericLimits<int32>::Max ()) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234546)

<a id="sym-234697"></a>

## UEditorDataStorage::ForEachRelationObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 287 · prototype

```
UE_API void UEditorDataStorage::ForEachRelationObject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Subject,TFunctionRef<void (UE::Editor::DataStorage::RowHandle)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234547)

Комментарий исходника

```
Relations Interface - Callback-Based Enumeration
```

<a id="sym-234698"></a>

## UEditorDataStorage::ForEachRelationSubject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 290 · prototype

```
UE_API void UEditorDataStorage::ForEachRelationSubject(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object,TFunctionRef<void (UE::Editor::DataStorage::RowHandle)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234549)

<a id="sym-234699"></a>

## UEditorDataStorage::TraverseAncestors

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 293 · prototype

```
UE_API void UEditorDataStorage::TraverseAncestors(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Descendant,TFunctionRef<bool (UE::Editor::DataStorage::RowHandle,int32)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234551)

<a id="sym-234700"></a>

## UEditorDataStorage::ComputeDescendantCount

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 296 · prototype

```
UE_API int32 UEditorDataStorage::ComputeDescendantCount(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Ancestor) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234552)

<a id="sym-234701"></a>

## UEditorDataStorage::HasRelationSubjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 298 · prototype

```
UE_API bool UEditorDataStorage::HasRelationSubjects(UE::Editor::DataStorage::RelationTypeHandle Type,UE::Editor::DataStorage::RowHandle Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234554)

<a id="sym-234702"></a>

## UEditorDataStorage::RegisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 301 · prototype

```
UE_API void UEditorDataStorage::RegisterTickGroup(FName GroupName,UE::Editor::DataStorage::EQueryTickPhase Phase,FName BeforeGroup,FName AfterGroup,UE::Editor::DataStorage::EExecutionMode ExecutionMode)
```

[Разбор связанной реализации](symbols-0235.md#sym-234555)

<a id="sym-234703"></a>

## UEditorDataStorage::UnregisterTickGroup

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 302 · prototype

```
UE_API void UEditorDataStorage::UnregisterTickGroup(FName GroupName,UE::Editor::DataStorage::EQueryTickPhase Phase)
```

[Разбор связанной реализации](symbols-0235.md#sym-234556)

<a id="sym-234704"></a>

## UEditorDataStorage::RegisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 304 · prototype

```
UE_API UE::Editor::DataStorage::QueryHandle UEditorDataStorage::RegisterQuery(UE::Editor::DataStorage::FQueryDescription && Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234557)

<a id="sym-234705"></a>

## UEditorDataStorage::UnregisterQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 305 · prototype

```
UE_API void UEditorDataStorage::UnregisterQuery(UE::Editor::DataStorage::QueryHandle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234558)

<a id="sym-234706"></a>

## UEditorDataStorage::GetQueryDescription

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 306 · prototype

```
UE_API const UE::Editor::DataStorage::FQueryDescription & UEditorDataStorage::GetQueryDescription(UE::Editor::DataStorage::QueryHandle Query) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234559)

<a id="sym-234707"></a>

## UEditorDataStorage::CalculateQueryTablesTopologyHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 307 · prototype

```
UE_API uint64 UEditorDataStorage::CalculateQueryTablesTopologyHash(UE::Editor::DataStorage::QueryHandle Query) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234560)

<a id="sym-234708"></a>

## UEditorDataStorage::GetQueryTickGroupName

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 308 · prototype

```
UE_API FName UEditorDataStorage::GetQueryTickGroupName(UE::Editor::DataStorage::EQueryTickGroups Group) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234561)

<a id="sym-234709"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 309 · prototype

```
UE_API UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query)
```

[Разбор связанной реализации](symbols-0235.md#sym-234562)

<a id="sym-234710"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 310 · prototype

```
UE_API UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::DirectQueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234563)

<a id="sym-234711"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 311 · prototype

```
UE_API UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::EDirectQueryExecutionFlags Flags,UE::Editor::DataStorage::DirectQueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234564)

<a id="sym-234712"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 313 · prototype

```
UE_API UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::ERunQueryFlags Flags,const UE::Editor::DataStorage::Queries::TQueryFunction<void> & Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234565)

<a id="sym-234713"></a>

## UEditorDataStorage::RunQuery

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 315 · prototype

```
UE_API UE::Editor::DataStorage::FQueryResult UEditorDataStorage::RunQuery(UE::Editor::DataStorage::QueryHandle Query,UE::Editor::DataStorage::ERunQueryFlags Flags,const UE::Editor::DataStorage::Queries::TConstQueryFunction<void> & Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234566)

<a id="sym-234714"></a>

## UEditorDataStorage::ActivateQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 317 · prototype

```
UE_API void UEditorDataStorage::ActivateQueries(FName ActivationName)
```

[Разбор связанной реализации](symbols-0235.md#sym-234567)

<a id="sym-234715"></a>

## UEditorDataStorage::LookupMappedRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 319 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorage::LookupMappedRow(const FName & Domain,const UE::Editor::DataStorage::FMapKeyView & Key) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234568)

<a id="sym-234716"></a>

## UEditorDataStorage::MapRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 321 · prototype

```
UE_API void UEditorDataStorage::MapRow(const FName & Domain,UE::Editor::DataStorage::FMapKey Key,UE::Editor::DataStorage::RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234569)

<a id="sym-234717"></a>

## UEditorDataStorage::BatchMapRows

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 323 · prototype

```
UE_API void UEditorDataStorage::BatchMapRows(const FName & Domain,TArrayView<TPair<UE::Editor::DataStorage::FMapKey,UE::Editor::DataStorage::RowHandle>> MapRowPairs)
```

[Разбор связанной реализации](symbols-0235.md#sym-234570)

<a id="sym-234718"></a>

## UEditorDataStorage::RemapRow

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 325 · prototype

```
UE_API void UEditorDataStorage::RemapRow(const FName & Domain,const UE::Editor::DataStorage::FMapKeyView & OriginalKey,UE::Editor::DataStorage::FMapKey NewKey)
```

[Разбор связанной реализации](symbols-0235.md#sym-234571)

<a id="sym-234719"></a>

## UEditorDataStorage::RemoveRowMapping

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 327 · prototype

```
UE_API void UEditorDataStorage::RemoveRowMapping(const FName & Domain,const UE::Editor::DataStorage::FMapKeyView & Key)
```

[Разбор связанной реализации](symbols-0235.md#sym-234572)

<a id="sym-234720"></a>

## UEditorDataStorage::OnUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 330 · prototype

```
UE_API UE::Editor::DataStorage::FTypedElementOnDataStorageUpdate & UEditorDataStorage::OnUpdate()
```

[Разбор связанной реализации](symbols-0235.md#sym-234573)

<a id="sym-234721"></a>

## UEditorDataStorage::OnUpdateCompleted

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 331 · prototype

```
UE_API UE::Editor::DataStorage::FTypedElementOnDataStorageUpdate & UEditorDataStorage::OnUpdateCompleted()
```

[Разбор связанной реализации](symbols-0235.md#sym-234574)

<a id="sym-234722"></a>

## UEditorDataStorage::RegisterCooperativeUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 332 · prototype

```
UE_API void UEditorDataStorage::RegisterCooperativeUpdate(const FName & TaskName,ECooperativeTaskPriority Priority,FOnCooperativeUpdate Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234575)

<a id="sym-234723"></a>

## UEditorDataStorage::UnregisterCooperativeUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 333 · prototype

```
UE_API void UEditorDataStorage::UnregisterCooperativeUpdate(const FName & TaskName)
```

[Разбор связанной реализации](symbols-0235.md#sym-234576)

<a id="sym-234724"></a>

## UEditorDataStorage::IsAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 334 · prototype

```
UE_API bool UEditorDataStorage::IsAvailable() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234579)

<a id="sym-234725"></a>

## UEditorDataStorage::GetExternalSystemAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 335 · prototype

```
UE_API void * UEditorDataStorage::GetExternalSystemAddress(UClass * Target)
```

[Разбор связанной реализации](symbols-0235.md#sym-234580)

<a id="sym-234726"></a>

## UEditorDataStorage::SupportsExtension

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 337 · prototype

```
UE_API bool UEditorDataStorage::SupportsExtension(FName Extension) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234581)

<a id="sym-234727"></a>

## UEditorDataStorage::ListExtensions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 338 · prototype

```
UE_API void UEditorDataStorage::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234582)

<a id="sym-234728"></a>

## UEditorDataStorage::GetEnvironmentPtr

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 340 · prototype

```
UE_API TSharedPtr<UE::Editor::DataStorage::FEnvironment> UEditorDataStorage::GetEnvironmentPtr()
```

[Разбор связанной реализации](symbols-0235.md#sym-234586)

<a id="sym-234729"></a>

## UEditorDataStorage::GetEnvironmentPtr

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 341 · prototype

```
UE_API TSharedPtr<const UE::Editor::DataStorage::FEnvironment> UEditorDataStorage::GetEnvironmentPtr() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234587)

<a id="sym-234730"></a>

## UEditorDataStorage::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 343 · prototype

```
UE::Editor::DataStorage::FEnvironment & UEditorDataStorage::GetEnvironment()
```

[Разбор связанной реализации](symbols-0235.md#sym-234588)

<a id="sym-234731"></a>

## UEditorDataStorage::GetEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 344 · prototype

```
const UE::Editor::DataStorage::FEnvironment & UEditorDataStorage::GetEnvironment() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234589)

<a id="sym-234732"></a>

## UEditorDataStorage::DebugPrintQueryCallbacks

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 346 · prototype

```
UE_API void UEditorDataStorage::DebugPrintQueryCallbacks(FOutputDevice & Output)
```

[Разбор связанной реализации](symbols-0235.md#sym-234590)

<a id="sym-234733"></a>

## UEditorDataStorage::AddReferencedObjects

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 348 · prototype

```
UE_API void UEditorDataStorage::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0235.md#sym-234591)

<a id="sym-234734"></a>

## UEditorDataStorage::PreparePhase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 351 · prototype

```
void UEditorDataStorage::PreparePhase(UE::Editor::DataStorage::EQueryTickPhase Phase,float DeltaTime)
```

[Разбор связанной реализации](symbols-0235.md#sym-234583)

<a id="sym-234735"></a>

## UEditorDataStorage::FinalizePhase

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 352 · prototype

```
void UEditorDataStorage::FinalizePhase(UE::Editor::DataStorage::EQueryTickPhase Phase,float DeltaTime)
```

[Разбор связанной реализации](symbols-0235.md#sym-234584)

<a id="sym-234736"></a>

## UEditorDataStorage::Reset

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 353 · prototype

```
void UEditorDataStorage::Reset()
```

[Разбор связанной реализации](symbols-0235.md#sym-234585)

<a id="sym-234737"></a>

## UEditorDataStorage::TickCooperativeTasks

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 355 · prototype

```
void UEditorDataStorage::TickCooperativeTasks()
```

[Разбор связанной реализации](symbols-0235.md#sym-234578)

<a id="sym-234738"></a>

## UEditorDataStorage::FActiveCallScope::FActiveCallScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 368 · prototype

```
UEditorDataStorage::FActiveCallScope::FActiveCallScope(const UEditorDataStorage & Owner)
```

[Разбор связанной реализации](symbols-0235.md#sym-234445)

<a id="sym-234739"></a>

## UEditorDataStorage::FActiveCallScope::~FActiveCallScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 369 · prototype

```
UEditorDataStorage::FActiveCallScope::~FActiveCallScope()
```

[Разбор связанной реализации](symbols-0235.md#sym-234446)

<a id="sym-234740"></a>

## UEditorDataStorage::FActiveCallScope::FActiveCallScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 371 · prototype

```
UEditorDataStorage::FActiveCallScope::FActiveCallScope(const FActiveCallScope &)
```

Явное объявление · строки 371–371

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-234741"></a>

## UEditorDataStorage::FActiveCallScope::FActiveCallScope

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 372 · prototype

```
UEditorDataStorage::FActiveCallScope::FActiveCallScope(FActiveCallScope &&)
```

Явное объявление · строки 372–372

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-234742"></a>

## UEditorDataStorage::FActiveCallScope::operator =

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 373 · prototype

```
FActiveCallScope & UEditorDataStorage::FActiveCallScope::operator =(const FActiveCallScope &)
```

Явное объявление · строки 373–373

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-234743"></a>

## UEditorDataStorage::FActiveCallScope::operator =

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 374 · prototype

```
FActiveCallScope & UEditorDataStorage::FActiveCallScope::operator =(FActiveCallScope &&)
```

Явное объявление · строки 374–374

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-234744"></a>

## UEditorDataStorage::TFactoryIterator::TFactoryIterator

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 423 · function

```
UEditorDataStorage::TFactoryIterator::TFactoryIterator(DatabasePtr InDatabase)
```

Границы Ctags · строки 423–424

```
424 Пустое тело функции.
```

<a id="sym-234745"></a>

## UEditorDataStorage::TFactoryIterator::operator *

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 427 · function

```
UEditorDataStorage::TFactoryIterator<FactoryType,DatabaseType>::FactoryPtr UEditorDataStorage::TFactoryIterator::operator *() const
```

Границы Ctags · строки 427–430

```
429 Возвращает Database->Factories[Index].Instance
```

<a id="sym-234746"></a>

## UEditorDataStorage::TFactoryIterator::operator ++

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 433 · function

```
UEditorDataStorage::TFactoryIterator<FactoryType,DatabaseType>::ThisType & UEditorDataStorage::TFactoryIterator::operator ++()
```

Границы Ctags · строки 433–440

```
435 Если (Database != nullptr && Index < Database->Factories.Num())
437   Операция — ++Index
439 Возвращает *this
```

<a id="sym-234747"></a>

## UEditorDataStorage::TFactoryIterator::operator bool

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabase.h, строка 443 · function

```
UEditorDataStorage::TFactoryIterator::operator bool() const
```

Границы Ctags · строки 443–446

```
445 Возвращает Database != nullptr && Index < Database->Factories.Num()
```

<a id="sym-234748"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::FCommandBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 16 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::FCommandBuffer(FEnvironment & InEnvironment)
```

AST · строки 16–19

```
17 Инициализирует — : Environment(InEnvironment)
18 Пустое тело функции.
```

<a id="sym-234749"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::GetQueuedDataColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 21 · function

```
void * UE::Editor::DataStorage::Legacy::FCommandBuffer::GetQueuedDataColumn(RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 21–51

```
24 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to get the column '%s' which isn't a data column."), *ColumnType->GetName())
27 Объявляет — void* const* StoredData = PendingColumns.Find(PendingColumnMappingKey(Row, ColumnType));
28 Если (StoredData)
30   Если (*StoredData != nullptr)
32     Возвращает *StoredData
34   Иначе
39     Объявляет — void* Result = Queue_AddDataColumnCommandUnitialized(Row, ColumnType, [](const UScriptStruct& ColumnType, void* Destination, void* Source) { ColumnType.CopyScriptStruct(Destination, Source); });
44     Возвращает Result
47 Иначе
49   Возвращает nullptr
```

<a id="sym-234750"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::GetQueuedDataColumn::__anon3145b6f90102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 41 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::GetQueuedDataColumn::__anon3145b6f90102(const UScriptStruct& ColumnType, void* Destination, void* Source)
```

Лямбда AST · строки 41–43

```
40 Захват лямбды — []
42 Вызывает ColumnType.CopyScriptStruct(Destination, Source)
```

<a id="sym-234751"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 53 · function

```
bool UE::Editor::DataStorage::Legacy::FCommandBuffer::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

AST · строки 53–56

```
55 Возвращает PendingColumns.Contains(PendingColumnMappingKey(Row, ColumnType))
```

<a id="sym-234752"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 58 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns(RowHandle Row,ColumnListCallbackRef Callback) const
```

AST · строки 58–70

```
60 Перебор — for (const TPair<PendingColumnMappingKey, void*>& Column : PendingColumns)
62   Если (Column.Key.Key == Row)
64     Если (const UScriptStruct* ColumnType = Column.Key.Value.Get())
66       Вызывает Callback(*ColumnType)
```

<a id="sym-234753"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 72 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns(RowHandle Row,ColumnListWithDataCallbackRef Callback)
```

AST · строки 72–84

```
74 Перебор — for (const TPair<PendingColumnMappingKey, void*>& Column : PendingColumns)
76   Если (Column.Key.Key == Row)
78     Если (const UScriptStruct* ColumnType = Column.Key.Value.Get())
80       Вызывает Callback(Column.Value, *ColumnType)
```

<a id="sym-234754"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::FAddDataColumnCommand::~FAddDataColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 86 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::FAddDataColumnCommand::~FAddDataColumnCommand()
```

Границы Ctags · строки 86–92

```
88 Если (ColumnType.IsValid() && (ColumnType->StructFlags & (STRUCT_IsPlainOldData | STRUCT_NoDestructor)) == 0)
90   Вызывает ColumnType->DestroyStruct(Data)
```

<a id="sym-234755"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 98 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnCommand(RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 98–106

```
100 Вызывает AddCommand(FAddColumnCommand { .Row = Row, .ColumnType = ColumnType })
105 Вызывает PendingColumns.FindOrAdd(PendingColumnMappingKey(Row, ColumnType), nullptr)
```

<a id="sym-234756"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddDataColumnCommandUnitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 108 · function

```
void * UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddDataColumnCommandUnitialized(RowHandle Row,const UScriptStruct * ColumnType,ColumnCopyOrMoveCallback Relocator)
```

AST · строки 108–133

```
111 Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to queue a data column creation for '%s' which isn't a data column."), *ColumnType->GetName())
114 Объявляет — PendingColumnMappingKey Key(Row, ColumnType);
115 Если (void** StoredData = PendingColumns.Find(Key); StoredData == nullptr || *StoredData == nullptr)
118   Объявляет — void* Data = Environment.GetScratchBuffer().AllocateZeroInitialized(ColumnType->GetStructureSize(), ColumnType->GetMinAlignment());
119   Вызывает PendingColumns.Add(PendingColumnMappingKey(Row, ColumnType), Data)
120   Вызывает AddCommand(FAddDataColumnCommand { .Row = Row, .ColumnType = ColumnType, .Relocator = Relocator, .Data = Data })
127   Возвращает Data
129 Иначе
131   Возвращает *StoredData
```

<a id="sym-234757"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 135 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnsCommand(RowHandle Row,FMassFragmentBitSet FragmentsToAdd,FMassTagBitSet TagsToAdd)
```

AST · строки 135–152

```
138 Объявляет — auto AddColumn = [this, Row](const UScriptStruct* ColumnType) { PendingColumns.FindOrAdd(PendingColumnMappingKey(Row, ColumnType), nullptr); return true; };
143 Вызывает FragmentsToAdd.ExportTypes(AddColumn)
144 Вызывает TagsToAdd.ExportTypes(AddColumn)
146 Вызывает AddCommand(FAddColumnsCommand { .Row = Row, .FragmentsToAdd = MoveTemp(FragmentsToAdd), .TagsToAdd = MoveTemp(TagsToAdd) })
```

<a id="sym-234758"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnsCommand::__anon3145b6f90202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 139 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnsCommand::__anon3145b6f90202(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 139–142

```
138 Захват лямбды — [this, Row]
140 Вызывает PendingColumns.FindOrAdd(PendingColumnMappingKey(Row, ColumnType), nullptr)
141 Возвращает true
```

<a id="sym-234759"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 154 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnCommand(RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 154–162

```
156 Вызывает AddCommand(FRemoveColumnCommand { .Row = Row, .ColumnType = ColumnType })
161 Вызывает PendingColumns.Remove(PendingColumnMappingKey(Row, ColumnType))
```

<a id="sym-234760"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 164 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnsCommand(RowHandle Row,FMassFragmentBitSet FragmentsToRemove,FMassTagBitSet TagsToRemove)
```

AST · строки 164–180

```
166 Объявляет — auto RemoveColumn = [this, Row](const UScriptStruct* ColumnType) { PendingColumns.Remove(PendingColumnMappingKey(Row, ColumnType)); return true; };
171 Вызывает FragmentsToRemove.ExportTypes(RemoveColumn)
172 Вызывает TagsToRemove.ExportTypes(RemoveColumn)
174 Вызывает AddCommand(FRemoveColumnsCommand { .Row = Row, .FragmentsToRemove = MoveTemp(FragmentsToRemove), .TagsToRemove = MoveTemp(TagsToRemove) })
```

<a id="sym-234761"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnsCommand::__anon3145b6f90302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 167 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnsCommand::__anon3145b6f90302(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 167–170

```
166 Захват лямбды — [this, Row]
168 Вызывает PendingColumns.Remove(PendingColumnMappingKey(Row, ColumnType))
169 Возвращает true
```

<a id="sym-234762"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 182 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand(TConstArrayView<RowHandle> Rows,FMassElementBitSet ColumnsToAdd,FMassElementBitSet ColumnsToRemove)
```

AST · строки 182–211

```
184 Перебор — for (RowHandle Row : Rows)
186   Объявляет — auto AddColumn = [this, Row](const UScriptStruct* ColumnType) { PendingColumns.FindOrAdd(PendingColumnMappingKey(Row, ColumnType), nullptr); return true; };
191   Вызывает ColumnsToAdd.ExportTypes(AddColumn)
193   Объявляет — auto RemoveColumn = [this, Row](const UScriptStruct* ColumnType) { PendingColumns.Remove(PendingColumnMappingKey(Row, ColumnType)); return true; };
198   Вызывает ColumnsToRemove.ExportTypes(RemoveColumn)
201 Объявляет — int32 RowCount = Rows.Num();
202 Объявляет — TArrayView<RowHandle> LocalRows = Environment.GetScratchBuffer().AllocateUninitializedArray<RowHandle>(RowCount);
203 Вызывает FMemory::Memcpy(LocalRows.GetData(), Rows.GetData(), RowCount * sizeof(RowHandle))
205 Вызывает AddCommand(FAddRemoveColumnsCommand { .Rows = LocalRows, .ElementsToAdd = MoveTemp(ColumnsToAdd), .ElementsToRemove = MoveTemp(ColumnsToRemove) })
```

<a id="sym-234763"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand::__anon3145b6f90402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 187 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand::__anon3145b6f90402(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 187–190

```
186 Захват лямбды — [this, Row]
188 Вызывает PendingColumns.FindOrAdd(PendingColumnMappingKey(Row, ColumnType), nullptr)
189 Возвращает true
```

<a id="sym-234764"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand::__anon3145b6f90502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 194 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand::__anon3145b6f90502(const UScriptStruct* ColumnType)
```

Лямбда AST · строки 194–197

```
193 Захват лямбды — [this, Row]
195 Вызывает PendingColumns.Remove(PendingColumnMappingKey(Row, ColumnType))
196 Возвращает true
```

<a id="sym-234765"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 217 · function

```
bool UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable(const FMassEntityManager & MassEntityManager,RowHandle Row)
```

AST · строки 217–220

```
219 Возвращает MassEntityManager.IsEntityValid(FMassEntityHandle::FromNumber(Row))
```

<a id="sym-234766"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 222 · function

```
bool UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned(const FMassEntityManager & MassEntityManager,RowHandle Row)
```

AST · строки 222–225

```
224 Возвращает MassEntityManager.IsEntityActive(FMassEntityHandle::FromNumber(Row))
```

<a id="sym-234767"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 227 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 227–249

```
232 Если (ColumnType && Execute_IsRowAssigned(MassEntityManager, Row))
234   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
235   Если (UE::Mass::IsA<FMassTag>(ColumnType))
237     Вызывает MassEntityManager.AddTagToEntity(Entity, ColumnType)
239   Иначе
239     Если (UE::Mass::IsA<FMassFragment>(ColumnType))
241       Объявляет — FStructView Column = MassEntityManager.GetFragmentDataStruct(Entity, ColumnType);
243       Если (!Column.IsValid())
245         Вызывает MassEntityManager.AddFragmentToEntity(Entity, ColumnType)
```

<a id="sym-234768"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddDataColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 251 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddDataColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct * ColumnType,void * Data,ColumnCopyOrMoveCallback Relocator)
```

AST · строки 251–276

```
255 Если (ColumnType && Execute_IsRowAssigned(MassEntityManager, Row))
257   Вызывает checkf(UE::Mass::IsA<FMassFragment>(ColumnType), TEXT("Trying to create a data column for '%s' from a deferred command that isn't a data column."), *ColumnType->GetName())
260   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
261   Объявляет — FStructView Column = MassEntityManager.GetFragmentDataStruct(Entity, ColumnType);
263   Если (!Column.IsValid())
265     Вызывает MassEntityManager.AddFragmentToEntity(Entity, ColumnType, [Data, Relocator](void* Fragment, const UScriptStruct& FragmentType) { Relocator(FragmentType, Fragment, Data); })
271   Иначе
273     Вызывает Relocator(*ColumnType, Column.GetMemory(), Data)
```

<a id="sym-234769"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddDataColumnCommand::__anon3145b6f90602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 267 · function

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddDataColumnCommand::__anon3145b6f90602(void* Fragment, const UScriptStruct& FragmentType)
```

Лямбда AST · строки 267–269

```
266 Захват лямбды — [Data, Relocator]
268 Вызывает Relocator(FragmentType, Fragment, Data)
```

<a id="sym-234770"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddSharedColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 278 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddSharedColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const FConstSharedStruct & SharedColumn)
```

AST · строки 278–285

```
280 Если (SharedColumn.IsValid() && Execute_IsRowAssigned(MassEntityManager, Row))
282   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
283   Вызывает MassEntityManager.AddConstSharedFragmentToEntity(Entity, SharedColumn)
```

<a id="sym-234771"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveSharedColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 287 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveSharedColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct & ColumnType)
```

AST · строки 287–294

```
289 Если (ColumnType.IsChildOf(FTedsSharedColumn::StaticStruct()) && Execute_IsRowAssigned(MassEntityManager, Row))
291   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
292   Вызывает MassEntityManager.RemoveConstSharedFragmentFromEntity(Entity, &ColumnType)
```

<a id="sym-234772"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 296 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnsCommand(FMassEntityManager & MassEntityManager,RowHandle Row,FMassFragmentBitSet FragmentsToAdd,FMassTagBitSet TagsToAdd)
```

AST · строки 296–308

```
302 Если (Execute_IsRowAssigned(MassEntityManager, Row))
304   Объявляет — FMassArchetypeCompositionDescriptor AddComposition( MoveTemp(FragmentsToAdd), MoveTemp(TagsToAdd), FMassChunkFragmentBitSet(), FMassSharedFragmentBitSet(), FMassConstSharedFragmentBitSet());
306   Вызывает MassEntityManager.AddCompositionToEntity_GetDelta(FMassEntityHandle::FromNumber(Row), AddComposition)
```

<a id="sym-234773"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 310 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct * ColumnType)
```

AST · строки 310–327

```
315 Если (ColumnType && Execute_IsRowAssigned(MassEntityManager, Row))
317   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(Row);
318   Если (UE::Mass::IsA<FMassTag>(ColumnType))
320     Вызывает MassEntityManager.RemoveTagFromEntity(Entity, ColumnType)
322   Иначе
322     Если (UE::Mass::IsA<FMassFragment>(ColumnType))
324       Вызывает MassEntityManager.RemoveFragmentFromEntity(Entity, ColumnType)
```

<a id="sym-234774"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 329 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnsCommand(FMassEntityManager & MassEntityManager,RowHandle Row,FMassFragmentBitSet FragmentsToRemove,FMassTagBitSet TagsToRemove)
```

AST · строки 329–341

```
335 Если (Execute_IsRowAssigned(MassEntityManager, Row))
337   Объявляет — FMassArchetypeCompositionDescriptor RemoveComposition( MoveTemp(FragmentsToRemove), MoveTemp(TagsToRemove), FMassChunkFragmentBitSet(), FMassSharedFragmentBitSet(), FMassConstSharedFragmentBitSet());
339   Вызывает MassEntityManager.RemoveCompositionFromEntity(FMassEntityHandle::FromNumber(Row), RemoveComposition)
```

<a id="sym-234775"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddRemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 343 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddRemoveColumnsCommand(FMassEntityManager & MassEntityManager,TArrayView<RowHandle> Rows,FMassElementBitSet ElementsToAdd,FMassElementBitSet ElementsToRemove)
```

AST · строки 343–374

```
346 Операция — using EntityHandleArray = TArray<FMassEntityHandle, TInlineAllocator<32>>;
347 Операция — using EntityArchetypeLookup = TMap<FMassArchetypeHandle, EntityHandleArray, TInlineSetAllocator<32>>;
348 Операция — using ArchetypeEntityArray = TArray<FMassArchetypeEntityCollection, TInlineAllocator<32>>;
350 Объявляет — EntityArchetypeLookup LookupTable;
351 Перебор — for (RowHandle EntityId : Rows)
353   Объявляет — FMassEntityHandle Entity = FMassEntityHandle::FromNumber(EntityId);
354   Если (MassEntityManager.IsEntityActive(Entity))
356     Объявляет — FMassArchetypeHandle Archetype = MassEntityManager.GetArchetypeForEntity(Entity);
357     Объявляет — EntityHandleArray& EntityCollection = LookupTable.FindOrAdd(Archetype);
358     Вызывает EntityCollection.Add(Entity)
362 Если (!LookupTable.IsEmpty())
365   Объявляет — ArchetypeEntityArray EntityCollections;
366   Вызывает EntityCollections.Reserve(LookupTable.Num())
367   Цикл — for (auto It = LookupTable.CreateConstIterator(); It; ++It)
369     Вызывает EntityCollections.Emplace(It.Key(), It.Value(), FMassArchetypeEntityCollection::EDuplicatesHandling::FoldDuplicates)
372   Вызывает MassEntityManager.BatchChangeCompositionForEntities(EntityCollections, ElementsToAdd, ElementsToRemove)
```

<a id="sym-234776"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 376 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands()
```

AST · строки 376–416

```
378 Операция — struct FProcessor { FMassEntityManager& EntityManager; void operator()(FAddColumnCommand&& Command) { Execute_AddColumnCommand(EntityManager, Command.Row, Command.ColumnType.Get()); } void operator()(FAddDataColumnCommand&& Command) { Execute_AddDataColumnCommand(EntityManager, Command.Row, Command.ColumnType.Get(), Command.Data, Command.Relocator); } void operator()(FAddColumnsCommand&& Command) { Execute_AddColumnsCommand(EntityManager, Command.Row, MoveTemp(Command.FragmentsToAdd), MoveTemp(Command.TagsToAdd)); } void operator()(FRemoveColumnCommand&& Command) { Execute_RemoveColumnCommand(EntityManager, Command.Row, Command.ColumnType.Get()); } void operator()(FRemoveColumnsCommand&& Command) { Execute_RemoveColumnsCommand(EntityManager, Command.Row, MoveTemp(Command.FragmentsToRemove), MoveTemp(Command.TagsToRemove)); } void operator()(FAddRemoveColumnsCommand&& Command) { Execute_AddRemoveColumnsCommand(EntityManager, Command.Rows, MoveTemp(Command.ElementsToAdd), MoveTemp(Command.ElementsToRemove)); } }
407 Объявляет — FMassEntityManager& EntityManager = Environment.GetMassEntityManager();
408 Объявляет — FProcessor Processor{ .EntityManager = EntityManager };
409 Перебор — for (CommandData& Command : Commands)
411   Вызывает Visit(Processor, MoveTemp(Command))
414 Вызывает PendingColumns.Reset()
415 Вызывает Commands.Reset()
```

<a id="sym-234777"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 381 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()(FAddColumnCommand && Command)
```

AST · строки 381–384

```
383 Вызывает Execute_AddColumnCommand(EntityManager, Command.Row, Command.ColumnType.Get())
```

<a id="sym-234778"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 385 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()(FAddDataColumnCommand && Command)
```

AST · строки 385–388

```
387 Вызывает Execute_AddDataColumnCommand(EntityManager, Command.Row, Command.ColumnType.Get(), Command.Data, Command.Relocator)
```

<a id="sym-234779"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 389 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()(FAddColumnsCommand && Command)
```

AST · строки 389–392

```
391 Вызывает Execute_AddColumnsCommand(EntityManager, Command.Row, MoveTemp(Command.FragmentsToAdd), MoveTemp(Command.TagsToAdd))
```

<a id="sym-234780"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 393 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()(FRemoveColumnCommand && Command)
```

AST · строки 393–396

```
395 Вызывает Execute_RemoveColumnCommand(EntityManager, Command.Row, Command.ColumnType.Get())
```

<a id="sym-234781"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 397 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()(FRemoveColumnsCommand && Command)
```

AST · строки 397–400

```
399 Вызывает Execute_RemoveColumnsCommand(EntityManager, Command.Row, MoveTemp(Command.FragmentsToRemove), MoveTemp(Command.TagsToRemove))
```

<a id="sym-234782"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 401 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands::FProcessor::operator ()(FAddRemoveColumnsCommand && Command)
```

AST · строки 401–404

```
403 Вызывает Execute_AddRemoveColumnsCommand(EntityManager, Command.Rows, MoveTemp(Command.ElementsToAdd), MoveTemp(Command.ElementsToRemove))
```

<a id="sym-234783"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ClearCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 418 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ClearCommands()
```

AST · строки 418–422

```
420 Вызывает PendingColumns.Reset()
421 Вызывает Commands.Reset()
```

<a id="sym-234784"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.cpp, строка 429 · function

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::AddCommand(T && Args)
```

AST · строки 429–434

```
431 Объявляет — CommandData Command;
432 Вызывает Command.Emplace<T>(Forward<T>(Args))
433 Вызывает Commands.Add(MoveTemp(Command))
```

<a id="sym-234785"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::FCommandBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 25 · prototype

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::FCommandBuffer(FEnvironment & InEnvironment)
```

[Разбор связанной реализации](symbols-0235.md#sym-234748)

<a id="sym-234786"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::GetQueuedDataColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 28 · prototype

```
void * UE::Editor::DataStorage::Legacy::FCommandBuffer::GetQueuedDataColumn(RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234749)

Комментарий исходника

```
Returns a pointer to the queued data column, if it exists and hasn't been processed yet. Otherwise null is returned.
```

<a id="sym-234787"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::HasColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 30 · prototype

```
bool UE::Editor::DataStorage::Legacy::FCommandBuffer::HasColumn(RowHandle Row,const UScriptStruct * ColumnType) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234751)

Комментарий исходника

```
Returns if the column on the provided row is pending processing.
```

<a id="sym-234788"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 32 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns(RowHandle Row,ColumnListCallbackRef Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234752)

Комментарий исходника

```
Returns a list of columns pending processing for a row..
```

<a id="sym-234789"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 34 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ListColumns(RowHandle Row,ColumnListWithDataCallbackRef Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234753)

Комментарий исходника

```
Returns a list of columns and their data addresses (can be null for tags) pending processing for a row..
```

<a id="sym-234790"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 40 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnCommand(RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234755)

Комментарий исходника

```
@section Queue_* functions create a command that can be stored for later execution in the provided command buffer.
Typically the Execute_* counter part will be called for execution.
```

<a id="sym-234791"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddDataColumnCommandUnitialized

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 41 · prototype

```
void * UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddDataColumnCommandUnitialized(RowHandle Row,const UScriptStruct * ColumnType,ColumnCopyOrMoveCallback Relocator)
```

[Разбор связанной реализации](symbols-0235.md#sym-234756)

<a id="sym-234792"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 43 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddColumnsCommand(RowHandle Row,FMassFragmentBitSet FragmentsToAdd,FMassTagBitSet TagsToAdd)
```

[Разбор связанной реализации](symbols-0235.md#sym-234757)

<a id="sym-234793"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 45 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnCommand(RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234759)

<a id="sym-234794"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 46 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_RemoveColumnsCommand(RowHandle Row,FMassFragmentBitSet FragmentsToRemove,FMassTagBitSet TagsToRemove)
```

[Разбор связанной реализации](symbols-0235.md#sym-234760)

<a id="sym-234795"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 48 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Queue_AddRemoveColumnsCommand(TConstArrayView<RowHandle> Rows,FMassElementBitSet ColumnsToAdd,FMassElementBitSet ColumnsToRemove)
```

[Разбор связанной реализации](symbols-0235.md#sym-234762)

<a id="sym-234796"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 54 · prototype

```
bool UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAvailable(const FMassEntityManager & MassEntityManager,RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234765)

<a id="sym-234797"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 55 · prototype

```
bool UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_IsRowAssigned(const FMassEntityManager & MassEntityManager,RowHandle Row)
```

[Разбор связанной реализации](symbols-0235.md#sym-234766)

<a id="sym-234798"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 57 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234767)

<a id="sym-234799"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddDataColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 59 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddDataColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct * ColumnType,void * Data,ColumnCopyOrMoveCallback Relocator)
```

[Разбор связанной реализации](symbols-0235.md#sym-234768)

<a id="sym-234800"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddSharedColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 62 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddSharedColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const FConstSharedStruct & SharedColumn)
```

[Разбор связанной реализации](symbols-0235.md#sym-234770)

<a id="sym-234801"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveSharedColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 64 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveSharedColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct & ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234771)

<a id="sym-234802"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 66 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddColumnsCommand(FMassEntityManager & MassEntityManager,RowHandle Row,FMassFragmentBitSet FragmentsToAdd,FMassTagBitSet TagsToAdd)
```

[Разбор связанной реализации](symbols-0235.md#sym-234772)

<a id="sym-234803"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 69 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnCommand(FMassEntityManager & MassEntityManager,RowHandle Row,const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-0235.md#sym-234773)

<a id="sym-234804"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 71 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_RemoveColumnsCommand(FMassEntityManager & MassEntityManager,RowHandle Row,FMassFragmentBitSet FragmentsToRemove,FMassTagBitSet TagsToRemove)
```

[Разбор связанной реализации](symbols-0235.md#sym-234774)

<a id="sym-234805"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddRemoveColumnsCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 74 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::Execute_AddRemoveColumnsCommand(FMassEntityManager & MassEntityManager,TArrayView<RowHandle> Rows,FMassElementBitSet ElementsToAdd,FMassElementBitSet ElementsToRemove)
```

[Разбор связанной реализации](symbols-0235.md#sym-234775)

<a id="sym-234806"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 78 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ProcessCommands()
```

[Разбор связанной реализации](symbols-0235.md#sym-234776)

<a id="sym-234807"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::ClearCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 79 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::ClearCommands()
```

[Разбор связанной реализации](symbols-0235.md#sym-234783)

<a id="sym-234808"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::FAddDataColumnCommand::~FAddDataColumnCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 94 · prototype

```
UE::Editor::DataStorage::Legacy::FCommandBuffer::FAddDataColumnCommand::~FAddDataColumnCommand()
```

[Разбор связанной реализации](symbols-0235.md#sym-234754)

<a id="sym-234809"></a>

## UE::Editor::DataStorage::Legacy::FCommandBuffer::AddCommand

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCommandBuffer.h, строка 128 · prototype

```
void UE::Editor::DataStorage::Legacy::FCommandBuffer::AddCommand(T && Args)
```

[Разбор связанной реализации](symbols-0235.md#sym-234784)

<a id="sym-234810"></a>

## UE::Editor::DataStorage::Private::GetAsyncLoadStrategy

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 89 · function

```
EAsyncUObjectLoadStrategy UE::Editor::DataStorage::Private::GetAsyncLoadStrategy()
```

AST · строки 89–93

```
91 Вызывает checkf(AsyncLoadedUObjectStrategy >= 0 && AsyncLoadedUObjectStrategy < static_cast<int32>(EAsyncUObjectLoadStrategy::END), TEXT("Invalid value for TEDS.Feature.AsyncLoadedUObjectStrategy [%d]"), AsyncLoadedUObjectStrategy)
92 Возвращает static_cast<EAsyncUObjectLoadStrategy>(AsyncLoadedUObjectStrategy)
```

<a id="sym-234811"></a>

## UEditorDataStorageCompatibility::~UEditorDataStorageCompatibility

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 101 · function

```
UEditorDataStorageCompatibility::~UEditorDataStorageCompatibility()
```

Передаёт управление UE_LOGF с аргументами LogEditorDataStorage, Log, "Destroyed TEDS Compatibility.". Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Destroyed TEDS Compatibility.")
```

<a id="sym-234812"></a>

## UEditorDataStorageCompatibility::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 106 · function

```
void UEditorDataStorageCompatibility::Initialize(UEditorDataStorage * InStorage)
```

AST · строки 106–131

```
108 Объявляет — using namespace UE::Editor::DataStorage;
110 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Initializing TEDS Compatibility.")
111 Вызывает checkf(InStorage, TEXT("TEDS Compatibility is being initialized with an invalid storage target."))
113 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
115 Записывает в Storage значение InStorage
116 Записывает в Environment значение InStorage->GetEnvironmentPtr()
117 Вызывает QueuedCommands.Initialize(Environment->GetScratchBuffer())
119 Вызывает Prepare()
121 Вызывает InStorage->OnUpdate().AddUObject(this, &UEditorDataStorageCompatibility::Tick)
123 Записывает в PreEditChangePropertyDelegateHandle значение FCoreUObjectDelegates::OnPreObjectPropertyChanged.AddUObject(this, &UEditorDataStorageCompatibility::OnPrePropertyChanged)
124 Записывает в PostEditChangePropertyDelegateHandle значение FCoreUObjectDelegates::OnObjectPropertyChanged.AddUObject(this, &UEditorDataStorageCompatibility::OnPostEditChangeProperty)
125 Записывает в ObjectModifiedDelegateHandle значение FCoreUObjectDelegates::OnObjectModified.AddUObject(this, &UEditorDataStorageCompatibility::OnObjectModified)
126 Записывает в ObjectReinstancedDelegateHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddUObject(this, &UEditorDataStorageCompatibility::OnObjectReinstanced)
128 Записывает в PostGcUnreachableAnalysisHandle значение FCoreUObjectDelegates::PostReachabilityAnalysis.AddUObject(this, &UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis)
130 Вызывает UE_LOGF(LogEditorDataStorage, Log, "Initialized TEDS Compatibility.")
```

<a id="sym-234813"></a>

## UEditorDataStorageCompatibility::PostInitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 133 · function

```
void UEditorDataStorageCompatibility::PostInitialize(UEditorDataStorage * InStorage)
```

AST · строки 133–135

```
134 Пустое тело функции.
```

<a id="sym-234814"></a>

## UEditorDataStorageCompatibility::Deinitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 137 · function

```
void UEditorDataStorageCompatibility::Deinitialize()
```

AST · строки 137–170

```
139 Объявляет — using namespace UE::Editor::DataStorage;
141 Вызывает UE_LOGF(LogEditorDataStorage, Log, "De-initializing TEDS Compatibility.")
143 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
145 Вызывает FCoreUObjectDelegates::PostReachabilityAnalysis.Remove(PostGcUnreachableAnalysisHandle)
147 Вызывает FCoreUObjectDelegates::OnObjectsReinstanced.Remove(ObjectReinstancedDelegateHandle)
148 Вызывает FCoreUObjectDelegates::OnObjectModified.Remove(ObjectModifiedDelegateHandle)
149 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Remove(PostEditChangePropertyDelegateHandle)
150 Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Remove(PreEditChangePropertyDelegateHandle)
152 Если (Storage)
154   Вызывает Storage->OnUpdate().RemoveAll(this)
157 Вызывает Environment.Reset()
158 Записывает в Storage значение nullptr
160 Вызывает ObjectRegistrationFilters.Reset()
161 Вызывает ObjectToRowDialiasers.Reset()
162 Вызывает TypeToTableMap.Reset()
163 Вызывает ObjectAddedCallbackList.Reset()
164 Вызывает PreObjectRemovedCallbackList.Reset()
166 Записывает в StandardUObjectTable значение InvalidTableHandle
167 Записывает в StandardExternalObjectTable значение InvalidTableHandle
169 Вызывает UE_LOGF(LogEditorDataStorage, Log, "De-initialized TEDS Compatibility.")
```

<a id="sym-234815"></a>

## UEditorDataStorageCompatibility::RegisterRegistrationFilter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 172 · function

```
void UEditorDataStorageCompatibility::RegisterRegistrationFilter(ObjectRegistrationFilter Filter)
```

AST · строки 172–178

```
174 Объявляет — using namespace UE::Editor::DataStorage;
176 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
177 Вызывает ObjectRegistrationFilters.Add(MoveTemp(Filter))
```

<a id="sym-234816"></a>

## UEditorDataStorageCompatibility::RegisterDealiaserCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 180 · function

```
void UEditorDataStorageCompatibility::RegisterDealiaserCallback(ObjectToRowDealiaser Dealiaser)
```

AST · строки 180–186

```
182 Объявляет — using namespace UE::Editor::DataStorage;
184 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
185 Вызывает ObjectToRowDialiasers.Add(MoveTemp(Dealiaser))
```

<a id="sym-234817"></a>

## UEditorDataStorageCompatibility::RegisterTypeTableAssociation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 188 · function

```
void UEditorDataStorageCompatibility::RegisterTypeTableAssociation(TWeakObjectPtr<UStruct> TypeInfo,UE::Editor::DataStorage::TableHandle Table)
```

AST с фрагментами · строки 188–207

```
191 Объявляет — using namespace UE::Editor::DataStorage;
193 Если (Storage)
195   Вызывает checkf(Storage->IsTableValid(Table), TEXT("Attempting to associate invalid table %" PRIu64 " with object type %s"), Table, TypeInfo.IsValid() ? *TypeInfo->GetName() : TEXT("<unknown>"))
197   Если (Private::bUseCommandBuffer)
199     Вызывает QueuedCommands.AddCommand(UE::Editor::DataStorage::FRegisterTypeTableAssociation{ .TypeInfo = TypeInfo, .Table = Table })
201   Иначе
203     Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
204     Вызывает TypeToTableMap.Add(TypeInfo, Table)
```

<a id="sym-234818"></a>

## UEditorDataStorageCompatibility::RegisterObjectAddedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 209 · function

```
FDelegateHandle UEditorDataStorageCompatibility::RegisterObjectAddedCallback(UE::Editor::DataStorage::ObjectAddedCallback && OnObjectAdded)
```

AST · строки 209–224

```
211 Объявляет — using namespace UE::Editor::DataStorage;
213 Объявляет — FDelegateHandle Handle(FDelegateHandle::GenerateNewHandle);
214 Если (Private::bUseCommandBuffer)
216   Вызывает QueuedCommands.AddCommand(UE::Editor::DataStorage::FRegisterObjectAddedCallback{ .Callback = MoveTemp(OnObjectAdded), .Handle = Handle })
218 Иначе
220   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
221   Вызывает ObjectAddedCallbackList.Emplace(MoveTemp(OnObjectAdded), Handle)
223 Возвращает Handle
```

<a id="sym-234819"></a>

## UEditorDataStorageCompatibility::UnregisterObjectAddedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 226 · function

```
void UEditorDataStorageCompatibility::UnregisterObjectAddedCallback(FDelegateHandle Handle)
```

AST · строки 226–243

```
228 Объявляет — using namespace UE::Editor::DataStorage;
230 Если (Private::bUseCommandBuffer)
232   Вызывает QueuedCommands.AddCommand(UE::Editor::DataStorage::FUnregisterObjectAddedCallback{ .Handle = Handle })
234 Иначе
236   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
237   Вызывает ObjectAddedCallbackList.RemoveAll( [Handle](const TPair<UE::Editor::DataStorage::ObjectAddedCallback, FDelegateHandle>& Element)->bool { return Element.Value == Handle; })
```

<a id="sym-234820"></a>

## UEditorDataStorageCompatibility::UnregisterObjectAddedCallback::__anon42fcb6fa0102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 239 · function

```
bool UEditorDataStorageCompatibility::UnregisterObjectAddedCallback::__anon42fcb6fa0102(const TPair<UE::Editor::DataStorage::ObjectAddedCallback, FDelegateHandle>& Element)
```

Лямбда AST · строки 239–241

```
238 Захват лямбды — [Handle]
240 Возвращает Element.Value == Handle
```

<a id="sym-234821"></a>

## UEditorDataStorageCompatibility::RegisterObjectRemovedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 245 · function

```
FDelegateHandle UEditorDataStorageCompatibility::RegisterObjectRemovedCallback(UE::Editor::DataStorage::ObjectRemovedCallback && OnObjectAdded)
```

AST · строки 245–255

```
247 Объявляет — using namespace UE::Editor::DataStorage;
249 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
252 Объявляет — FDelegateHandle Handle(FDelegateHandle::GenerateNewHandle);
253 Вызывает PreObjectRemovedCallbackList.Emplace(MoveTemp(OnObjectAdded), Handle)
254 Возвращает Handle
```

<a id="sym-234822"></a>

## UEditorDataStorageCompatibility::UnregisterObjectRemovedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 257 · function

```
void UEditorDataStorageCompatibility::UnregisterObjectRemovedCallback(FDelegateHandle Handle)
```

AST · строки 257–268

```
259 Объявляет — using namespace UE::Editor::DataStorage;
262 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
264 Вызывает PreObjectRemovedCallbackList.RemoveAll([Handle](const TPair<ObjectRemovedCallback, FDelegateHandle>& Element)->bool { return Element.Value == Handle; })
```

<a id="sym-234823"></a>

## UEditorDataStorageCompatibility::UnregisterObjectRemovedCallback::__anon42fcb6fa0202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 265 · function

```
bool UEditorDataStorageCompatibility::UnregisterObjectRemovedCallback::__anon42fcb6fa0202(const TPair<ObjectRemovedCallback, FDelegateHandle>& Element)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [Handle]
266 Возвращает Element.Value == Handle
```

<a id="sym-234824"></a>

## UEditorDataStorageCompatibility::AddCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 270 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::AddCompatibleObjectExplicit(UObject * Object)
```

AST · строки 270–279

```
274 Объявляет — bool bCanAddObject = ensureMsgf(Storage, TEXT("Trying to add a UObject to the editor's Data Storage before it's available.")) && Object != nullptr && ShouldAddObject(Object);
278 Возвращает bCanAddObject ? AddCompatibleObjectExplicitTransactionable<true>(Object) : UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-234825"></a>

## UEditorDataStorageCompatibility::AddCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 282 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::AddCompatibleObjectExplicit(void * Object,TWeakObjectPtr<const UScriptStruct> TypeInfo)
```

AST · строки 282–316

```
284 Объявляет — using namespace UE::Editor::DataStorage;
286 Если (Object == nullptr)
288   Возвращает InvalidRowHandle
291 Вызывает checkf(Storage, TEXT("Trying to add an object to the editor's Data Storage before it's available."))
292 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
294 Объявляет — RowHandle Result = FindRowWithCompatibleObjectExplicit(Object);
295 Если (!Storage->IsRowAvailable(Result))
297   Если (const UScriptStruct* TypeInfoPtr = TypeInfo.Get(true))
299     Записывает в Result значение Storage->ReserveRow()
300     Вызывает Storage->MapRow(ICompatibilityProvider::ObjectMappingDomain, FMapKey(Object), Result)
301     Если (ImmediateModeTracker)
303       Вызывает FObjectCompatibilityImmediateScopeWriteAccess::RegisterObject(*ImmediateModeTracker, Object, TypeInfo.Get(true), Result)
305     Иначе
305       Если (Private::bUseCommandBuffer)
307         Вызывает QueuedCommands.AddCommand(FAddCompatibleExternalObject{ .Object = Object, .TypeInfo = TypeInfo, .Row = Result })
309       Иначе
311         Вызывает ExternalObjectsPendingRegistration.Add(Result, ExternalObjectRegistration{ .Object = Object, .TypeInfo = TypeInfo })
315 Возвращает Result
```

<a id="sym-234826"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 318 · function

```
void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit(UObject * Object)
```

AST · строки 318–321

```
320 Вызывает RemoveCompatibleObjectExplicitTransactionable<true>(Object)
```

<a id="sym-234827"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 323 · function

```
void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit(void * Object)
```

AST · строки 323–348

```
325 Объявляет — using namespace UE::Editor::DataStorage;
327 Вызывает checkf(Storage, TEXT("Removing compatible objects is not supported before Typed Element's Database compatibility manager has been initialized."))
329 Если (Private::bUseCommandBuffer && Private::bUseDeferredRemovesInCompat)
331   Вызывает QueuedCommands.AddCommand(FRemoveCompatibleExternalObject{ .Object = Object })
333 Иначе
335   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
337   Объявляет — RowHandle Row = Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Object));
338   Если (Storage->IsRowAvailable(Row))
340     Объявляет — const FTypedElementScriptStructTypeInfoColumn* TypeInfoColumn = Storage->GetColumn<FTypedElementScriptStructTypeInfoColumn>(Row);
341     Если (Storage->IsRowAssigned(Row) && ensureMsgf(TypeInfoColumn, TEXT("Missing type information for removed void* object at ptr 0x%p"), Object))
343       Вызывает TriggerOnPreObjectRemoved(Object, TypeInfoColumn->TypeInfo.Get(), Row)
345     Вызывает Storage->RemoveRow(Row)
```

<a id="sym-234828"></a>

## UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 350 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit(const UObject * Object) const
```

AST · строки 350–362

```
352 Объявляет — using namespace UE::Editor::DataStorage;
354 Если (Object && Storage && Storage->IsAvailable())
356   Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
358   Объявляет — RowHandle Row = Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Object));
359   Возвращает Storage->IsRowAvailable(Row) ? Row : DealiasObject(Object)
361 Возвращает InvalidRowHandle
```

<a id="sym-234829"></a>

## UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 364 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit(const void * Object) const
```

AST · строки 364–373

```
368 Объявляет — using namespace UE::Editor::DataStorage;
370 Возвращает (Object && Storage && Storage->IsAvailable()) ? Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Object)) : InvalidRowHandle
```

<a id="sym-234830"></a>

## UEditorDataStorageCompatibility::SupportsExtension

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 375 · function

```
bool UEditorDataStorageCompatibility::SupportsExtension(FName Extension) const
```

AST · строки 375–393

```
379 Объявляет — using namespace UE::Editor::DataStorage;
381 Если (Extension == Private::IntegrateWithGCName)
383   Возвращает Private::bIntegrateWithGC
385 Иначе
385   Если (Extension == Private::CompatibilityUsesCommandBufferExtensionName)
387     Возвращает Private::bUseCommandBuffer
389   Иначе
391     Возвращает false
```

<a id="sym-234831"></a>

## UEditorDataStorageCompatibility::ListExtensions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 395 · function

```
void UEditorDataStorageCompatibility::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

AST · строки 395–409

```
399 Объявляет — using namespace UE::Editor::DataStorage;
401 Если (Private::bIntegrateWithGC)
403   Вызывает Callback(Private::IntegrateWithGCName)
405 Если (Private::bUseCommandBuffer)
407   Вызывает Callback(Private::CompatibilityUsesCommandBufferExtensionName)
```

<a id="sym-234832"></a>

## UEditorDataStorageCompatibility::EnterImmediateMode

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 411 · function

```
void UEditorDataStorageCompatibility::EnterImmediateMode(UE::Editor::DataStorage::FObjectCompatibilityImmediateScope & Scope)
```

AST · строки 411–415

```
413 Вызывает FObjectCompatibilityImmediateScopeWriteAccess::SetPrevious(Scope, ImmediateModeTracker)
414 Записывает в ImmediateModeTracker значение &Scope
```

<a id="sym-234833"></a>

## UEditorDataStorageCompatibility::LeaveImmediateMode

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 417 · function

```
void UEditorDataStorageCompatibility::LeaveImmediateMode(UE::Editor::DataStorage::FObjectCompatibilityImmediateScope & Scope)
```

AST с фрагментами · строки 417–458

```
419 Объявляет — using namespace UE::Editor::DataStorage;
421 Объявляет — FObjectCompatibilityImmediateScope* CurrentTracker = ImmediateModeTracker;
422 Вызывает checkf(CurrentTracker, TEXT("Attempting to leave immediate mode in the editor data storage's compatibility layer, but immediate was never entered."))
424 Вызывает checkf(CurrentTracker == &Scope, TEXT("Attempting to leave immediate mode in the editor data storage's compatibility ") TEXT("layer, but the active scope doesn't match the provided scope."))
427 Если (Scope.GetObjectCount() > 0)
429   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
431   Вызывает FObjectCompatibilityImmediateScopeWriteAccess::ListUObjects(*CurrentTracker, [this](RowHandle Row, UObject* Object, const UClass* TypeInfo) { TableHandle Table = FindBestMatchingTable(TypeInfo); checkf(Table != InvalidTableHandle, TEXT("Unable to find a matching table in the compatibility layer for the editor's data storage for type '%s'"), *Object->GetClass()->GetName()); Storage->AddRow(Row, Table, [this, Object](RowHandle Row) { FCommandProcessor::SetupRow(*Storage, *this, Row, Object); }); })
445   Вызывает FObjectCompatibilityImmediateScopeWriteAccess::ListExternalObjects(*CurrentTracker, [this](RowHandle Row, void* Object, const UScriptStruct* TypeInfo) { TableHandle Table = FindBestMatchingTable(TypeInfo); Table = (Table != InvalidTableHandle) ? Table : StandardExternalObjectTable; Storage->AddRow(Row, Table, [this, Object, TypeInfo](RowHandle Row) { FCommandProcessor::SetupRow(*Storage, *this, Row, Object, TypeInfo); }); })
457 Записывает в ImmediateModeTracker значение FObjectCompatibilityImmediateScopeWriteAccess::GetPrevious(*CurrentTracker)
```

<a id="sym-234834"></a>

## UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 433 · function

```
UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0302(RowHandle Row, UObject* Object, const UClass* TypeInfo)
```

Лямбда AST · строки 433–443

```
432 Захват лямбды — [this]
434 Объявляет — TableHandle Table = FindBestMatchingTable(TypeInfo);
435 Вызывает checkf(Table != InvalidTableHandle, TEXT("Unable to find a matching table in the compatibility layer for the editor's data storage for type '%s'"), *Object->GetClass()->GetName())
439 Вызывает Storage->AddRow(Row, Table, [this, Object](RowHandle Row) { FCommandProcessor::SetupRow(*Storage, *this, Row, Object); })
```

<a id="sym-234835"></a>

## UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0302::__anon42fcb6fa0402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 440 · function

```
UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0302::__anon42fcb6fa0402(RowHandle Row)
```

Лямбда AST · строки 440–442

```
439 Захват лямбды — [this, Object]
441 Вызывает FCommandProcessor::SetupRow(*Storage, *this, Row, Object)
```

<a id="sym-234836"></a>

## UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0502

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 447 · function

```
UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0502(RowHandle Row, void* Object, const UScriptStruct* TypeInfo)
```

Лямбда AST · строки 447–454

```
446 Захват лямбды — [this]
448 Объявляет — TableHandle Table = FindBestMatchingTable(TypeInfo);
449 Записывает в Table значение (Table != InvalidTableHandle) ? Table : StandardExternalObjectTable
450 Вызывает Storage->AddRow(Row, Table, [this, Object, TypeInfo](RowHandle Row) { FCommandProcessor::SetupRow(*Storage, *this, Row, Object, TypeInfo); })
```

<a id="sym-234837"></a>

## UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0502::__anon42fcb6fa0602

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 451 · function

```
UEditorDataStorageCompatibility::LeaveImmediateMode::__anon42fcb6fa0502::__anon42fcb6fa0602(RowHandle Row)
```

Лямбда AST · строки 451–453

```
450 Захват лямбды — [this, Object, TypeInfo]
452 Вызывает FCommandProcessor::SetupRow(*Storage, *this, Row, Object, TypeInfo)
```

<a id="sym-234838"></a>

## UEditorDataStorageCompatibility::Prepare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 460 · function

```
void UEditorDataStorageCompatibility::Prepare()
```

AST · строки 460–465

```
463 Вызывает CreateStandardArchetypes()
464 Вызывает RegisterTypeInformationQueries()
```

<a id="sym-234839"></a>

## UEditorDataStorageCompatibility::CreateStandardArchetypes

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 467 · function

```
void UEditorDataStorageCompatibility::CreateStandardArchetypes()
```

AST · строки 467–508

```
469 Объявляет — using namespace UE::Editor::DataStorage::Queries;
472 Объявляет — using namespace UE::Editor::DataStorage;
473 Записывает в StandardUObjectTable значение Storage->RegisterTable< FTypedElementUObjectColumn, FTypedElementUObjectIdColumn, FUObjectIdNameColumn, FTypedElementClassTypeInfoColumn, FTypedElementSyncFromWorldTag> (FName("Editor_StandardUObjectTable"))
478 Вызывает Storage->RegisterTableForeignKey(StandardUObjectTable, FName("Serialization"), [](TConstQueryContext<RowBatchInfo> Context, TResult<FForeignKey>& Result, TConstBatch<FTypedElementUObjectColumn> Objects) { Context.ForEachRow([&Result](RowHandle Row, const FTypedElementUObjectColumn& Object) { const UObject* ObjectPtr = Object.Object.Get(true); Result.Add(Row, ObjectPtr ? FForeignKey(ObjectPtr->GetPathName()) : FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid UObject."))) ); }, Objects); })
490 Вызывает Storage->RegisterTableForeignKey(StandardUObjectTable, FName("Memento"), [](TConstQueryContext<RowBatchInfo> Context, TResult<FForeignKey>& Result, TConstBatch<FTypedElementUObjectColumn> Objects) { Context.ForEachRow([&Result](RowHandle Row, const FTypedElementUObjectColumn& Object) { const UObject* ObjectPtr = Object.Object.Get(true); Result.Add(Row, ObjectPtr ? FForeignKey(ObjectPtr) : FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid UObject."))) ); }, Objects); })
502 Вызывает RegisterTypeTableAssociation(UObject::StaticClass(), StandardUObjectTable)
504 Записывает в StandardExternalObjectTable значение Storage->RegisterTable< FTypedElementExternalObjectColumn, FTypedElementScriptStructTypeInfoColumn, FTypedElementSyncFromWorldTag> (FName("Editor_StandardExternalObjectTable"))
```

<a id="sym-234840"></a>

## UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0702

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 480 · function

```
UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0702(TConstQueryContext<RowBatchInfo> Context, TResult<FForeignKey>& Result, TConstBatch<FTypedElementUObjectColumn> Objects)
```

Лямбда AST · строки 480–489

```
479 Захват лямбды — []
481 Вызывает Context.ForEachRow([&Result](RowHandle Row, const FTypedElementUObjectColumn& Object) { const UObject* ObjectPtr = Object.Object.Get(true); Result.Add(Row, ObjectPtr ? FForeignKey(ObjectPtr->GetPathName()) : FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid UObject."))) ); }, Objects)
```

<a id="sym-234841"></a>

## UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0702::__anon42fcb6fa0802

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 482 · function

```
UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0702::__anon42fcb6fa0802(RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 482–488

```
481 Захват лямбды — [&Result]
483 Объявляет — const UObject* ObjectPtr = Object.Object.Get(true);
484 Вызывает Result.Add(Row, ObjectPtr ? FForeignKey(ObjectPtr->GetPathName()) : FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid UObject."))) )
```

<a id="sym-234842"></a>

## UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0902

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 492 · function

```
UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0902(TConstQueryContext<RowBatchInfo> Context, TResult<FForeignKey>& Result, TConstBatch<FTypedElementUObjectColumn> Objects)
```

Лямбда AST · строки 492–501

```
491 Захват лямбды — []
493 Вызывает Context.ForEachRow([&Result](RowHandle Row, const FTypedElementUObjectColumn& Object) { const UObject* ObjectPtr = Object.Object.Get(true); Result.Add(Row, ObjectPtr ? FForeignKey(ObjectPtr) : FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid UObject."))) ); }, Objects)
```

<a id="sym-234843"></a>

## UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0902::__anon42fcb6fa0a02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 494 · function

```
UEditorDataStorageCompatibility::CreateStandardArchetypes::__anon42fcb6fa0902::__anon42fcb6fa0a02(RowHandle Row, const FTypedElementUObjectColumn& Object)
```

Лямбда AST · строки 494–500

```
493 Захват лямбды — [&Result]
495 Объявляет — const UObject* ObjectPtr = Object.Object.Get(true);
496 Вызывает Result.Add(Row, ObjectPtr ? FForeignKey(ObjectPtr) : FForeignKey(FKeyIssue(TEXT("Row doesn't contain a valid UObject."))) )
```

<a id="sym-234844"></a>

## UEditorDataStorageCompatibility::RegisterTypeInformationQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 510 · function

```
void UEditorDataStorageCompatibility::RegisterTypeInformationQueries()
```

AST · строки 510–530

```
514 Объявляет — using namespace UE::Editor::DataStorage::Queries;
516 Записывает в ClassTypeInfoQuery значение Storage->RegisterQuery( Select() .ReadWrite<FTypedElementClassTypeInfoColumn>() .Compile())
521 Записывает в ScriptStructTypeInfoQuery значение Storage->RegisterQuery( Select() .ReadWrite<FTypedElementScriptStructTypeInfoColumn>() .Compile())
526 Записывает в UObjectQuery значение Storage->RegisterQuery( Select() .ReadWrite<FTypedElementUObjectIdColumn>() .Compile())
```

<a id="sym-234845"></a>

## UEditorDataStorageCompatibility::ShouldAddObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 532 · function

```
bool UEditorDataStorageCompatibility::ShouldAddObject(const UObject * Object) const
```

AST · строки 532–549

```
534 Объявляет — using namespace UE::Editor::DataStorage;
536 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
538 Объявляет — bool Include = true;
539 Если (!Storage->IsRowAvailable(Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Object))))
541   Объявляет — const ObjectRegistrationFilter* Filter = ObjectRegistrationFilters.GetData();
542   Объявляет — const ObjectRegistrationFilter* FilterEnd = Filter + ObjectRegistrationFilters.Num();
543   Цикл — for (; Include && Filter != FilterEnd; ++Filter)
545     Записывает в Include значение (*Filter)(*this, Object)
548 Возвращает Include
```

<a id="sym-234846"></a>

## UEditorDataStorageCompatibility::FindBestMatchingTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 551 · function

```
UE::Editor::DataStorage::TableHandle UEditorDataStorageCompatibility::FindBestMatchingTable(const UStruct * TypeInfo) const
```

AST с фрагментами · строки 551–568

```
553 Объявляет — using namespace UE::Editor::DataStorage;
555 Объявляет — FScopedSharedLock Lock(EGlobalLockScope::Public);
557 Цикл с условием — while (TypeInfo)
559   Если (const TableHandle* Table = TypeToTableMap.Find(TypeInfo))
561     Вызывает checkf(Storage && Storage->IsTableValid(*Table), TEXT("A previously registered table (%" PRIu64 ") has become invalid."), *Table)
562     Возвращает *Table
564   Записывает в TypeInfo значение TypeInfo->GetSuperStruct()
567 Возвращает InvalidTableHandle
```

<a id="sym-234847"></a>

## UEditorDataStorageCompatibility::AddCompatibleObjectExplicitTransactionable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 571 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::AddCompatibleObjectExplicitTransactionable(UObject * Object)
```

AST · строки 571–623

```
573 Объявляет — using namespace UE::Editor::DataStorage;
575 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
577 Объявляет — RowHandle Result = FindRowWithCompatibleObjectExplicit(Object);
578 Если (!Storage->IsRowAvailable(Result))
580   Если (ImmediateModeTracker)
582     Вызывает checkf( !(Object->GetInternalFlags() & EInternalObjectFlags_AsyncLoading), TEXT("Cannot add object '%s' as it's being asynchronously loaded to the editor's data storage while in immediate mode."), *Object->GetName())
587     Записывает в Result значение Storage->ReserveRow()
588     Вызывает Storage->MapRow(ICompatibilityProvider::ObjectMappingDomain, FMapKey(Object), Result)
589     Вызывает FObjectCompatibilityImmediateScopeWriteAccess::RegisterObject(*ImmediateModeTracker, Object, nullptr, Result)
591   Иначе
593     Если (Private::GetAsyncLoadStrategy() == Private::EAsyncUObjectLoadStrategy::Assert)
595       Объявляет — EInternalObjectFlags Flags = Object->GetInternalFlags();
596       Вызывает ensureMsgf( !(Flags & EInternalObjectFlags_AsyncLoading), TEXT("Cannot add object that is being asynchronously loaded to TEDS"))
599       Возвращает InvalidRowHandle
601     Записывает в Result значение Storage->ReserveRow()
602     Вызывает Storage->MapRow(ICompatibilityProvider::ObjectMappingDomain, FMapKey(Object), Result)
604     Если (Private::bUseCommandBuffer)
606       Вызывает QueuedCommands.AddCommand(FAddCompatibleUObject{ .Object = Object, .Row = Result })
608     Иначе
610       Вызывает UObjectsPendingRegistration.Add(Result, Object)
614   Если (bEnableTransactions)
616     Если (IsInGameThread() && GUndo)
618       Вызывает GUndo->StoreUndo(this, MakeUnique<FRegistrationCommandChange>(this, Object))
622 Возвращает Result
```

<a id="sym-234848"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 626 · function

```
void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable(const UObject * Object)
```

AST · строки 626–652

```
628 Объявляет — using namespace UE::Editor::DataStorage;
630 Вызывает checkf(Storage, TEXT("Removing compatible objects is not supported before Typed Element's Database compatibility manager has been initialized."))
633 Если (!bEnableTransactions)
635   Если (Private::bUseCommandBuffer && Private::bUseDeferredRemovesInCompat)
638     Вызывает QueuedCommands.AddCommand(FRemoveCompatibleUObject{ .Object = Object })
639     Завершает вызов без значения
647 Объявляет — RowHandle Row = Storage->LookupMappedRow(ICompatibilityProvider::ObjectMappingDomain, FMapKeyView(Object));
648 Если (Storage->IsRowAvailable(Row))
650   Вызывает RemoveCompatibleObjectExplicitTransactionable<bEnableTransactions>(Object, Row)
```

<a id="sym-234849"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 655 · function

```
void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable(const UObject * Object,UE::Editor::DataStorage::RowHandle ObjectRow)
```

AST · строки 655–695

```
658 Объявляет — using namespace UE::Editor::DataStorage;
660 Вызывает checkf(Storage, TEXT("Removing compatible objects is not supported before Typed Element's Database compatibility manager has been initialized."))
663 Если (Private::bUseCommandBuffer && Private::bUseDeferredRemovesInCompat)
665   Если (bEnableTransactions)
667     Если (IsInGameThread() && GUndo)
669       Вызывает GUndo->StoreUndo(this, MakeUnique<FDeregistrationCommandChange>(this, const_cast<UObject*>(Object)))
672   Вызывает QueuedCommands.AddCommand(FRemoveCompatibleUObject{ .Object = Object, .ObjectRow = ObjectRow })
674 Иначе
676   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
678   Объявляет — const FTypedElementClassTypeInfoColumn* TypeInfoColumn = Storage->GetColumn<FTypedElementClassTypeInfoColumn>(ObjectRow);
679   Если (Storage->IsRowAssigned(ObjectRow) && ensureMsgf(TypeInfoColumn, TEXT("Missing type information for removed UObject at ptr 0x%p [%s]"), Object, *Object->GetName()))
682     Вызывает TriggerOnPreObjectRemoved(Object, TypeInfoColumn->TypeInfo.Get(), ObjectRow)
684     Если (bEnableTransactions)
686       Если (IsInGameThread() && GUndo)
688         Вызывает GUndo->StoreUndo(this, MakeUnique<FDeregistrationCommandChange>(this, const_cast<UObject*>(Object)))
693   Вызывает Storage->RemoveRow(ObjectRow)
```

<a id="sym-234850"></a>

## UEditorDataStorageCompatibility::DealiasObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 697 · function

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::DealiasObject(const UObject * Object) const
```

AST · строки 697–709

```
701 Перебор — for (const ObjectToRowDealiaser& Dealiaser : ObjectToRowDialiasers)
703   Если (UE::Editor::DataStorage::RowHandle Row = Dealiaser(*this, Object); Storage->IsRowAvailable(Row))
705     Возвращает Row
708 Возвращает UE::Editor::DataStorage::InvalidRowHandle
```

<a id="sym-234851"></a>

## UEditorDataStorageCompatibility::Tick

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 711 · function

```
void UEditorDataStorageCompatibility::Tick()
```

AST с фрагментами · строки 711–734

```
713 Объявляет — using namespace UE::Editor::DataStorage;
715 Вызывает TEDS_EVENT_SCOPE(TEXT("Compatibility Tick"))
717 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
720 Если (Storage && Storage->IsAvailable())
722   Если (Private::bUseCommandBuffer)
724     Вызывает TickPendingCommands()
726   Иначе
728     Вызывает PendingTypeInformationUpdate.Process(*this)
729     Вызывает TickPendingUObjectRegistration()
730     Вызывает TickPendingExternalObjectRegistration()
731     Вызывает TickObjectSync()
```

<a id="sym-234852"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::FPendingTypeInformationUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 742 · function

```
UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::FPendingTypeInformationUpdate()
```

Границы Ctags · строки 742–745

```
745 Пустое тело функции.
```

<a id="sym-234853"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::AddTypeInformation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 747 · function

```
void UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::AddTypeInformation(const TMap<UObject *,UObject * > & ReplacedObjects)
```

Границы Ctags · строки 747–759

```
749 Объявляет — UE::TUniqueLock Lock(Safeguard);
751 Цикл — for (TMap<UObject*, UObject*>::TConstIterator It = ReplacedObjects.CreateConstIterator(); It; ++It)
753   Если (It->Key->IsA<UStruct>())
755     Вызывает PendingTypeInformationUpdatesActive->Add(*It)
756     Записывает в bHasPendingUpdate значение true
```

<a id="sym-234854"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 761 · function

```
void UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process(UEditorDataStorageCompatibility & Compatibility)
```

Границы Ctags · строки 761–830

```
763 Объявляет — using namespace UE::Editor::DataStorage::Queries;
765 Если (bHasPendingUpdate)
769   Объявляет — UE::TUniqueLock Lock(Safeguard);
770   Вызывает std::swap(PendingTypeInformationUpdatesActive, PendingTypeInformationUpdatesSwapped)
771   Записывает в bHasPendingUpdate значение false
774   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
776   Цикл — for (TypeToTableMapType::TIterator It = Compatibility.TypeToTableMap.CreateIterator(); It; ++It)
778     Если (TOptional<TWeakObjectPtr<UObject>> NewObject = ProcessResolveTypeRecursively(It.Key()); NewObject.IsSet())
780       Вызывает UpdatedTypeInfoScratchBuffer.Emplace(Cast<UStruct>(*NewObject), It.Value())
781       Вызывает It.RemoveCurrent()
784   Перебор — for (TPair<TWeakObjectPtr<UStruct>, TableHandle>& UpdatedEntry : UpdatedTypeInfoScratchBuffer)
786     Вызывает checkf(UpdatedEntry.Key.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without type information"))
788     Вызывает Compatibility.TypeToTableMap.Add(UpdatedEntry)
790   Вызывает UpdatedTypeInfoScratchBuffer.Reset()
792   Вызывает Compatibility.Storage->RunQuery(Compatibility.ClassTypeInfoQuery, CreateDirectQueryCallbackBinding( [this](IDirectQueryContext& Context, FTypedElementClassTypeInfoColumn& Type) { if (TOptional<TWeakObjectPtr<UObject>> NewObject = // Using reintpret_Cast as TWeakObjectPtr<const UClass> and TWeakObjectPtr<UClass> are considered separate types by // the compiler. ProcessResolveTypeRecursively(reinterpret_cast<TWeakObjectPtr<UClass>&>(Type.TypeInfo)); NewObject.IsSet()) { Type.TypeInfo = Cast<UClass>(*NewObject); checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without class type information")); } }))
805   Вызывает Compatibility.Storage->RunQuery(Compatibility.ScriptStructTypeInfoQuery, CreateDirectQueryCallbackBinding( [this](IDirectQueryContext& Context, FTypedElementScriptStructTypeInfoColumn& Type) { if (TOptional<TWeakObjectPtr<UObject>> NewObject = ProcessResolveTypeRecursively(reinterpret_cast<TWeakObjectPtr<const UScriptStruct>&>(Type.TypeInfo)); NewObject.IsSet()) { Type.TypeInfo = Cast<const UScriptStruct>(*NewObject); checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without struct type information")); } }))
817   Вызывает Compatibility.ExternalObjectsPendingRegistration.ForEachAddress( [this](ExternalObjectRegistration& Entry) { if (TOptional<TWeakObjectPtr<UObject>> NewObject = ProcessResolveTypeRecursively(Entry.TypeInfo); NewObject.IsSet()) { Entry.TypeInfo = Cast<const UScriptStruct>(*NewObject); checkf(Entry.TypeInfo.Get(), TEXT("Type info pending processing in data storage has been re-instanced to an object without struct type information")); } })
828   Вызывает PendingTypeInformationUpdatesSwapped->Reset()
```

<a id="sym-234855"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process::__anon42fcb6fa0b02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 794 · function

```
UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process::__anon42fcb6fa0b02(IDirectQueryContext& Context, FTypedElementClassTypeInfoColumn& Type)
```

Лямбда AST · строки 794–804

```
793 Захват лямбды — [this]
795 Если (TOptional<TWeakObjectPtr<UObject>> NewObject = // Using reintpret_Cast as TWeakObjectPtr<const UClass> and TWeakObjectPtr<UClass> are considered separate types by // the compiler. ProcessResolveTypeRecursively(reinterpret_cast<TWeakObjectPtr<UClass>&>(Type.TypeInfo)); NewObject.IsSet())
800   Записывает в Type.TypeInfo значение Cast<UClass>(*NewObject)
801   Вызывает checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without class type information"))
```

<a id="sym-234856"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process::__anon42fcb6fa0c02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 807 · function

```
UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process::__anon42fcb6fa0c02(IDirectQueryContext& Context, FTypedElementScriptStructTypeInfoColumn& Type)
```

Лямбда AST · строки 807–815

```
806 Захват лямбды — [this]
808 Если (TOptional<TWeakObjectPtr<UObject>> NewObject = ProcessResolveTypeRecursively(reinterpret_cast<TWeakObjectPtr<const UScriptStruct>&>(Type.TypeInfo)); NewObject.IsSet())
811   Записывает в Type.TypeInfo значение Cast<const UScriptStruct>(*NewObject)
812   Вызывает checkf(Type.TypeInfo.IsValid(), TEXT("Type info column in data storage has been re-instanced to an object without struct type information"))
```

<a id="sym-234857"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process::__anon42fcb6fa0d02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 819 · function

```
UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process::__anon42fcb6fa0d02(ExternalObjectRegistration& Entry)
```

Лямбда AST · строки 819–826

```
818 Захват лямбды — [this]
820 Если (TOptional<TWeakObjectPtr<UObject>> NewObject = ProcessResolveTypeRecursively(Entry.TypeInfo); NewObject.IsSet())
822   Записывает в Entry.TypeInfo значение Cast<const UScriptStruct>(*NewObject)
823   Вызывает checkf(Entry.TypeInfo.Get(), TEXT("Type info pending processing in data storage has been re-instanced to an object without struct type information"))
```

<a id="sym-234858"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::ProcessResolveTypeRecursively

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 832 · function

```
TOptional<TWeakObjectPtr<UObject>> UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::ProcessResolveTypeRecursively(const TWeakObjectPtr<const UObject> & Target)
```

Границы Ctags · строки 832–847

```
837 Если (const TWeakObjectPtr<UObject>* NewObject = PendingTypeInformationUpdatesSwapped->Find(Target))
839   Объявляет — TWeakObjectPtr<UObject> LastNewObject = *NewObject;
840   Цикл с условием — while (const TWeakObjectPtr<UObject>* NextNewObject = PendingTypeInformationUpdatesSwapped->Find(LastNewObject))
842     Записывает в LastNewObject значение *NextNewObject
844   Возвращает LastNewObject
846 Возвращает TOptional<TWeakObjectPtr<UObject>>()
```

<a id="sym-234859"></a>

## UEditorDataStorageCompatibility::PendingRegistration::Add

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 857 · function

```
void UEditorDataStorageCompatibility::PendingRegistration::Add(UE::Editor::DataStorage::RowHandle ReservedRowHandle,AddressType Address)
```

Передаёт управление Entries.Emplace с аргументами FEntry{ .Address = Address, .Row = ReservedRowHandle }. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 857–861

```
860 Вызывает Entries.Emplace(FEntry{ .Address = Address, .Row = ReservedRowHandle })
```

<a id="sym-234860"></a>

## UEditorDataStorageCompatibility::PendingRegistration::IsEmpty

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 864 · function

```
bool UEditorDataStorageCompatibility::PendingRegistration::IsEmpty() const
```

Возвращает результат Entries.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 864–868

```
867 Возвращает Entries.IsEmpty()
```

<a id="sym-234861"></a>

## UEditorDataStorageCompatibility::PendingRegistration::Num

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 871 · function

```
int32 UEditorDataStorageCompatibility::PendingRegistration::Num() const
```

Возвращает результат Entries.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 871–875

```
874 Возвращает Entries.Num()
```

<a id="sym-234862"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ForEachAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 878 · function

```
void UEditorDataStorageCompatibility::PendingRegistration::ForEachAddress(const TFunctionRef<void (AddressType &)> & Callback)
```

Границы Ctags · строки 878–885

```
881 Перебор — for (FEntry& Entry : Entries)
883   Вызывает Callback(Entry.Address)
```

<a id="sym-234863"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 888 · function

```
void UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries(UE::Editor::DataStorage::ICoreProvider & StorageInterface,UEditorDataStorageCompatibility & Compatibility,const TFunctionRef<void (UE::Editor::DataStorage::RowHandle,const AddressType &)> & SetupRowCallback)
```

Границы Ctags с фрагментами · строки 888–1078

```
892 Объявляет — using namespace UE::Editor::DataStorage;
896 Вызывает Swap(Entries, ProcessingEntries)
899 Цикл — for (auto It = ProcessingEntries.CreateIterator(); It; ++It)
901   Объявляет — bool bIsValid = StorageInterface.IsRowAvailable(It->Row);
902   Если (std::is_same_v<AddressType, TWeakObjectPtr<UObject>>)
904     Записывает в bIsValid значение bIsValid && It->Address.IsValid()
905     Если (bIsValid && Private::GetAsyncLoadStrategy() == Private::EAsyncUObjectLoadStrategy::Assert)
909       Вызывает ensureMsgf( !It->Address->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading), TEXT("UObject that is currently being asynchronously loaded has been queued to be registered with TEDS. Cannot process this entry"))
912       Записывает в bIsValid значение false
915   Иначе
915     Если (std::is_same_v<AddressType, ExternalObjectRegistration>)
917       Записывает в bIsValid значение bIsValid && (It->Address.Object != nullptr)
919     Иначе
921       Операция — static_assert(sizeof(AddressType) == 0, "Unsupported type for pending object registration in data storage compatibility.");
924   Если (!bIsValid)
926     Вызывает It.RemoveCurrentSwap()
932 Если (!ProcessingEntries.IsEmpty())
935   Перебор — for (FEntry& Entry : ProcessingEntries)
937     Если (std::is_same_v<AddressType, TWeakObjectPtr<UObject>>)
939       Выбор ветви — switch (Private::GetAsyncLoadStrategy())
941         Ветка Private::EAsyncUObjectLoadStrategy::Assert
943           Записывает в Entry.Table значение Compatibility.FindBestMatchingTable(Entry.Address->GetClass())
944           Вызывает checkf(Entry.Table != InvalidTableHandle, TEXT("The data storage could not find any matching tables for object of type '%s'. " "This can mean that the object doesn't derive from UObject or that a table for UObject is no longer registered."), *Entry.Address->GetClass()->GetFName().ToString())
948           Вызывает checkf(StorageInterface.IsTableValid(Entry.Table), TEXT("Retrieved table (%" PRIu64 ") for object %s of type %s is invalid."), Entry.Table, *Entry.Address->GetName(), *Entry.Address->GetClass()->GetFName().ToString())
951           Выходит из ближайшего цикла или switch — break;
953         Ветка Private::EAsyncUObjectLoadStrategy::DeferRegistration
955           Если (Entry.Address->HasAnyInternalFlags(EInternalObjectFlags_AsyncLoading))
958             Записывает в Entry.Table значение InvalidTableHandle
960           Иначе
962             Записывает в Entry.Table значение Compatibility.FindBestMatchingTable(Entry.Address->GetClass())
963             Вызывает checkf(Entry.Table != InvalidTableHandle, TEXT("The data storage could not find any matching tables for object of type '%s'. " "This can mean that the object doesn't derive from UObject or that a table for UObject is no longer registered."), *Entry.Address->GetClass()->GetFName().ToString())
967             Вызывает checkf(StorageInterface.IsTableValid(Entry.Table), TEXT("Retrieved table (%" PRIu64 ") for object %s of type %s is invalid."), Entry.Table, *Entry.Address->GetName(), *Entry.Address->GetClass()->GetFName().ToString())
971           Выходит из ближайшего цикла или switch — break;
973         Ветка default
975           Вызывает checkf(false, TEXT("Unhandled async uobject load strategy"))
979     Иначе
979       Если (std::is_same_v<AddressType, ExternalObjectRegistration>)
981         Записывает в Entry.Table значение Compatibility.FindBestMatchingTable(Entry.Address.TypeInfo.Get())
982         Записывает в Entry.Table значение (Entry.Table != InvalidTableHandle) ? Entry.Table : Compatibility.StandardExternalObjectTable
984       Иначе
986         Операция — static_assert(sizeof(AddressType) == 0, "Unsupported type for pending object registration in data storage compatibility.");
991   Вызывает ProcessingEntries.Sort( [](const FEntry& Lhs, const FEntry& Rhs) { if (Lhs.Table < Rhs.Table) { return true; } else if (Lhs.Table > Rhs.Table) { return false; } else { return Lhs.Row < Rhs.Row; } })
1009   Объявляет — FEntry* Current = ProcessingEntries.GetData();
1010   Объявляет — FEntry* End = Current + ProcessingEntries.Num();
1012   Объявляет — FEntry* TableFront = Current;
1017   Операция — static_assert(InvalidTableHandle == TNumericLimits<TableHandle>::Max());
1018   Если (ProcessingEntries[0].Table == InvalidTableHandle)
1020     Вызывает Entries.Append(ProcessingEntries)
1021     Вызывает ProcessingEntries.Reset()
1022     Завершает вызов без значения
1024   Объявляет — TableHandle CurrentTable = ProcessingEntries[0].Table;
1025   Вызывает checkf(CurrentTable == InvalidTableHandle || StorageInterface.IsTableValid(CurrentTable), TEXT("The table (%" PRIu64 ") starting the processing queue has an unsupported value."), CurrentTable)
1028   Вызывает Compatibility.RowScratchBuffer.Reset()
1030   Цикл — for (; Current != End; ++Current)
1032     Если (Current->Table != CurrentTable)
1034       Вызывает StorageInterface.BatchAddRow(CurrentTable, Compatibility.RowScratchBuffer, [&SetupRowCallback, &TableFront](RowHandle Row) { SetupRowCallback(Row, TableFront->Address); ++TableFront; })
1041       Записывает в CurrentTable значение Current->Table
1042       Вызывает checkf(CurrentTable == InvalidTableHandle || StorageInterface.IsTableValid(CurrentTable), TEXT("The next table (%" PRIu64 ") in the processing queue is invalid."), CurrentTable)
1044       Вызывает Compatibility.RowScratchBuffer.Reset()
1046       Если (CurrentTable == InvalidTableHandle)
1048         Выходит из ближайшего цикла или switch — break;
1051     Вызывает Compatibility.RowScratchBuffer.Add(Current->Row)
1053   Если (CurrentTable != InvalidTableHandle)
1055     Вызывает StorageInterface.BatchAddRow(CurrentTable, Compatibility.RowScratchBuffer, [&SetupRowCallback, &TableFront](RowHandle Row) { SetupRowCallback(Row, TableFront->Address); ++TableFront; })
1064   Иначе
1068     Объявляет — const int32 RemainingEntries = static_cast<int32>(End - Current);
1069     Вызывает Entries.Reserve(Entries.Num() + RemainingEntries)
1070     Цикл — for (; Current != End; ++Current)
1072       Вызывает Entries.Add(*Current)
1075   Вызывает ProcessingEntries.Reset()
1076   Вызывает Compatibility.RowScratchBuffer.Reset()
```

<a id="sym-234864"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries::__anon42fcb6fa0e02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 993 · function

```
UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries::__anon42fcb6fa0e02(const FEntry& Lhs, const FEntry& Rhs)
```

Лямбда AST · строки 993–1006

```
992 Захват лямбды — []
994 Если (Lhs.Table < Rhs.Table)
996   Возвращает true
998 Иначе
998   Если (Lhs.Table > Rhs.Table)
1000     Возвращает false
1002   Иначе
1004     Возвращает Lhs.Row < Rhs.Row
```

<a id="sym-234865"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries::__anon42fcb6fa0f02

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1036 · function

```
UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries::__anon42fcb6fa0f02(RowHandle Row)
```

Лямбда AST · строки 1036–1039

```
1035 Захват лямбды — [&SetupRowCallback, &TableFront]
1037 Вызывает SetupRowCallback(Row, TableFront->Address)
1038 Операция — ++TableFront
```

<a id="sym-234866"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries::__anon42fcb6fa1002

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1057 · function

```
UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries::__anon42fcb6fa1002(RowHandle Row)
```

Лямбда AST · строки 1057–1060

```
1056 Захват лямбды — [&SetupRowCallback, &TableFront]
1058 Вызывает SetupRowCallback(Row, TableFront->Address)
1059 Операция — ++TableFront
```

<a id="sym-234867"></a>

## UEditorDataStorageCompatibility::TickPendingCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1080 · function

```
void UEditorDataStorageCompatibility::TickPendingCommands()
```

AST с фрагментами · строки 1080–1124

```
1082 Объявляет — using namespace UE::Editor::DataStorage;
1085 Объявляет — SIZE_T CommandCount = QueuedCommands.Collect(PendingCommands);
1088 Если (FPatchData::IsPatchingRequired(PendingCommands))
1090   Вызывает TEDS_EVENT_SCOPE(TEXT("Compatibility Tick - Patching"))
1091   Вызывает FPatchData::RunPatch(PendingCommands, *this, Environment->GetScratchBuffer())
1092   Записывает в CommandCount значение PendingCommands.GetTotalCommandCount()
1095 Если (CommandCount > 0)
1097   Вызывает TEDS_EVENT_SCOPE(TEXT("Compatibility Tick - Preparation"))
1099   Вызывает FPrepareCommands::RunPreparation(*Storage, *this, PendingCommands)
1100   Записывает в CommandCount значение PendingCommands.GetTotalCommandCount()
1103 Если (CommandCount > 0)
1105   Если (Private::bOptimizeCommandBuffer)
1107     Вызывает TEDS_EVENT_SCOPE(TEXT("Compatibility Tick - Optimization"))
1108     Вызывает FSorter::SortCommands(PendingCommands)
1109     Вызывает FCommandOptimizer::Run(PendingCommands, Environment->GetScratchBuffer())
1112   Если (Private::PrintCompatCommandBuffer > 0 )
1114     Вызывает TEDS_EVENT_SCOPE(TEXT("Compatibility Tick - Logging"))
1115     Объявляет — FString CommandsAsString = FRecordCommands::PrintToString(PendingCommands, Private::PrintCompatCommandBuffer == 2);
1116     Вызывает UE_LOGF(LogEditorDataStorage, Log, "Pending Commands:\n%ls%u Nops", *CommandsAsString, PendingCommands.GetCommandCount<FNopCommand>())
1120   Вызывает TEDS_EVENT_SCOPE(TEXT("Compatibility Tick - Processing"))
1121   Вызывает PendingCommands.Process(FCommandProcessor(*Storage, *this))
1123 Вызывает PendingCommands.Reset()
```

<a id="sym-234868"></a>

## UEditorDataStorageCompatibility::TickPendingUObjectRegistration

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1126 · function

```
void UEditorDataStorageCompatibility::TickPendingUObjectRegistration()
```

AST · строки 1126–1141

```
1128 Объявляет — using namespace UE::Editor::DataStorage;
1132 Если (Storage && !UObjectsPendingRegistration.IsEmpty())
1134   Вызывает checkf(Storage->IsTableValid(StandardUObjectTable), TEXT("Default UObject table has become invalid."))
1135   Вызывает UObjectsPendingRegistration.ProcessEntries(*Storage, *this, [this](UE::Editor::DataStorage::RowHandle Row, const TWeakObjectPtr<UObject>& Object) { FCommandProcessor::SetupRow(*Storage, *this, Row, Object.Get()); })
```

<a id="sym-234869"></a>

## UEditorDataStorageCompatibility::TickPendingUObjectRegistration::__anon42fcb6fa1102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1137 · function

```
UEditorDataStorageCompatibility::TickPendingUObjectRegistration::__anon42fcb6fa1102(UE::Editor::DataStorage::RowHandle Row, const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 1137–1139

```
1136 Захват лямбды — [this]
1138 Вызывает FCommandProcessor::SetupRow(*Storage, *this, Row, Object.Get())
```

<a id="sym-234870"></a>

## UEditorDataStorageCompatibility::TickPendingExternalObjectRegistration

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1143 · function

```
void UEditorDataStorageCompatibility::TickPendingExternalObjectRegistration()
```

AST · строки 1143–1158

```
1145 Объявляет — using namespace UE::Editor::DataStorage;
1149 Если (Storage && !ExternalObjectsPendingRegistration.IsEmpty())
1151   Вызывает checkf(Storage->IsTableValid(StandardExternalObjectTable), TEXT("Default external object table has become invalid."))
1152   Вызывает ExternalObjectsPendingRegistration.ProcessEntries(*Storage, *this, [this](UE::Editor::DataStorage::RowHandle Row, const ExternalObjectRegistration& Object) { FCommandProcessor::SetupRow(*Storage, *this, Row, Object.Object, Object.TypeInfo); })
```

<a id="sym-234871"></a>

## UEditorDataStorageCompatibility::TickPendingExternalObjectRegistration::__anon42fcb6fa1202

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1154 · function

```
UEditorDataStorageCompatibility::TickPendingExternalObjectRegistration::__anon42fcb6fa1202(UE::Editor::DataStorage::RowHandle Row, const ExternalObjectRegistration& Object)
```

Лямбда AST · строки 1154–1156

```
1153 Захват лямбды — [this]
1155 Вызывает FCommandProcessor::SetupRow(*Storage, *this, Row, Object.Object, Object.TypeInfo)
```

<a id="sym-234872"></a>

## UEditorDataStorageCompatibility::TickObjectSync

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1160 · function

```
void UEditorDataStorageCompatibility::TickObjectSync()
```

AST · строки 1160–1202

```
1162 Объявляет — using namespace UE::Editor::DataStorage;
1166 Если (!ObjectsNeedingSyncTags.IsEmpty())
1168   Вызывает TEDS_EVENT_SCOPE(TEXT("Process ObjectsNeedingSyncTags"))
1170   Операция — using ColumnArray = TArray<const UScriptStruct*, TInlineAllocator<MaxExpectedTagsForObjectSync>>;
1171   Объявляет — ColumnArray ColumnsToAdd;
1172   Объявляет — ColumnArray ColumnsToRemove;
1173   Объявляет — ColumnArray* ColumnsToAddPtr = &ColumnsToAdd;
1174   Объявляет — ColumnArray* ColumnsToRemovePtr = &ColumnsToRemove;
1175   Объявляет — bool bHasUpdates = false;
1176   Перебор — for (TPair<ObjectsNeedingSyncTagsMapKey, ObjectsNeedingSyncTagsMapValue>& ObjectToSync : ObjectsNeedingSyncTags)
1178     Объявляет — const RowHandle Row = FindRowWithCompatibleObject(ObjectToSync.Key);
1179     Если (Storage->IsRowAvailable(Row))
1181       Перебор — for (FSyncTagInfo& Column : ObjectToSync.Value)
1183         Если (Column.ColumnType.IsValid())
1185           Объявляет — ColumnArray* TargetColumn = Column.bAddColumn ? ColumnsToAddPtr : ColumnsToRemovePtr;
1186           Вызывает TargetColumn->Add(Column.ColumnType.Get())
1187           Записывает в bHasUpdates значение true
1190       Если (bHasUpdates)
1192         Вызывает Storage->AddRemoveColumns(Row, ColumnsToAdd, ColumnsToRemove)
1195     Записывает в bHasUpdates значение false
1196     Вызывает ColumnsToAdd.Reset()
1197     Вызывает ColumnsToRemove.Reset()
1200   Вызывает ObjectsNeedingSyncTags.Reset()
```

<a id="sym-234873"></a>

## UEditorDataStorageCompatibility::OnPrePropertyChanged

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1204 · function

```
void UEditorDataStorageCompatibility::OnPrePropertyChanged(UObject * Object,const FEditPropertyChain & PropertyChain)
```

AST · строки 1204–1218

```
1206 Объявляет — using namespace UE::Editor::DataStorage;
1208 Если (Private::bUseCommandBuffer)
1210   Вызывает QueuedCommands.AddCommand(FAddInteractiveSyncFromWorldTag{ .Target = Object })
1212 Иначе
1214   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1215   Вызывает ObjectsNeedingSyncTags.FindOrAdd(Object).AddUnique( FSyncTagInfo{ .ColumnType = FTypedElementSyncFromWorldInteractiveTag::StaticStruct(), .bAddColumn = true })
```

<a id="sym-234874"></a>

## UEditorDataStorageCompatibility::OnPostEditChangeProperty

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1220 · function

```
void UEditorDataStorageCompatibility::OnPostEditChangeProperty(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1220–1247

```
1224 Объявляет — using namespace UE::Editor::DataStorage;
1226 Если (Private::bUseCommandBuffer)
1228   Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1230     Вызывает QueuedCommands.AddCommand(FRemoveInteractiveSyncFromWorldTag{ .Target = Object })
1233 Иначе
1235   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1240   Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
1242     Объявляет — ObjectsNeedingSyncTagsMapValue& SyncValue = ObjectsNeedingSyncTags.FindOrAdd(Object);
1243     Вызывает SyncValue.AddUnique(FSyncTagInfo{ .ColumnType = FTypedElementSyncFromWorldTag::StaticStruct(), .bAddColumn = true })
1244     Вызывает SyncValue.AddUnique(FSyncTagInfo{ .ColumnType = FTypedElementSyncFromWorldInteractiveTag::StaticStruct(), .bAddColumn = false })
```

<a id="sym-234875"></a>

## UEditorDataStorageCompatibility::OnObjectModified

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1249 · function

```
void UEditorDataStorageCompatibility::OnObjectModified(UObject * Object)
```

AST · строки 1249–1267

```
1251 Объявляет — using namespace UE::Editor::DataStorage;
1253 Если (Private::bUseCommandBuffer)
1255   Вызывает QueuedCommands.AddCommand(FAddSyncFromWorldTag{ .Target = Object })
1257 Иначе
1259   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1264   Вызывает ObjectsNeedingSyncTags.FindOrAdd(Object).AddUnique( FSyncTagInfo{ .ColumnType = FTypedElementSyncFromWorldTag::StaticStruct(), .bAddColumn = true })
```

<a id="sym-234876"></a>

## UEditorDataStorageCompatibility::TriggerOnObjectAdded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1269 · function

```
void UEditorDataStorageCompatibility::TriggerOnObjectAdded(const void * Object,UE::Editor::DataStorage::FObjectTypeInfo TypeInfo,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 1269–1281

```
1272 Объявляет — using namespace UE::Editor::DataStorage;
1276 Перебор — for (const TPair<ObjectAddedCallback, FDelegateHandle>& CallbackPair : ObjectAddedCallbackList)
1278   Объявляет — const ObjectAddedCallback& Callback = CallbackPair.Key;
1279   Вызывает Callback(Object, TypeInfo, Row)
```

<a id="sym-234877"></a>

## UEditorDataStorageCompatibility::TriggerOnPreObjectRemoved

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1283 · function

```
void UEditorDataStorageCompatibility::TriggerOnPreObjectRemoved(const void * Object,UE::Editor::DataStorage::FObjectTypeInfo TypeInfo,UE::Editor::DataStorage::RowHandle Row) const
```

AST · строки 1283–1295

```
1286 Объявляет — using namespace UE::Editor::DataStorage;
1290 Перебор — for (const TPair<ObjectRemovedCallback, FDelegateHandle>& CallbackPair : PreObjectRemovedCallbackList)
1292   Объявляет — const ObjectRemovedCallback& Callback = CallbackPair.Key;
1293   Вызывает Callback(Object, TypeInfo, Row)
```

<a id="sym-234878"></a>

## UEditorDataStorageCompatibility::OnObjectReinstanced

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1297 · function

```
void UEditorDataStorageCompatibility::OnObjectReinstanced(const FCoreUObjectDelegates::FReplacementObjectMap & ReplacedObjects)
```

AST · строки 1297–1320

```
1299 Объявляет — using namespace UE::Editor::DataStorage;
1301 Если (Private::bUseCommandBuffer)
1303   Объявляет — bool bHasUpdatedTypeInformation = false;
1304   Цикл — for (TMap<UObject*, UObject*>::TConstIterator It = ReplacedObjects.CreateConstIterator(); It; ++It)
1306     Объявляет — UStruct* Original = Cast<UStruct>(It->Key);
1307     Объявляет — UStruct* Reinstanced = Cast<UStruct>(It->Value);
1308     Если (Original && Reinstanced)
1310       Вызывает QueuedCommands.AddCommand(FTypeInfoReinstanced{ .Original = Original, .Reinstanced = Reinstanced })
1311       Записывает в bHasUpdatedTypeInformation значение true
1315 Иначе
1317   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1318   Вызывает PendingTypeInformationUpdate.AddTypeInformation(ReplacedObjects)
```

<a id="sym-234879"></a>

## UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1322 · function

```
void UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis()
```

AST · строки 1322–1382

```
1324 Объявляет — using namespace UE::Editor::DataStorage::Queries;
1325 Объявляет — using namespace UE::Editor::DataStorage::Private;
1327 Если (bIntegrateWithGC)
1329   Вызывает TEDS_EVENT_SCOPE(TEXT("Post GC clean up"))
1330   Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1332   Если (bUseCommandBuffer)
1334     Вызывает Storage->RunQuery(UObjectQuery, CreateDirectQueryCallbackBinding( [this](RowHandle Row, const FTypedElementUObjectIdColumn& ObjectId) { FUObjectItem* Description = GUObjectArray.IndexToObject(ObjectId.Id); if (ensureMsgf(Description && Description->GetSerialNumber() == ObjectId.SerialNumber, TEXT("The UObject found in TEDS no longer exists. TEDS was likely not informed in an earlier GC pass."))) // Unable to provide additional information such as the UObject's name as the UObject will not be valid.
					{
						if (Description->HasAnyFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable))
						{
							if (UObject* Object = static_cast<UObject*>(Description->GetObject())) // No need to delete if this isn't a full UObject. { QueuedCommands.AddCommand(FRemoveCompatibleUObject{ .Object = Object, .ObjectRow = Row }); } } } }))
1353     Вызывает TickPendingCommands()
1355   Иначе
1357     Объявляет — TArray<TPair<FUObjectItem*, RowHandle>> DeletedObjects;
1358     Вызывает Storage->RunQuery(UObjectQuery, CreateDirectQueryCallbackBinding( [&DeletedObjects](RowHandle Row, const FTypedElementUObjectIdColumn& ObjectId) { FUObjectItem* Description = GUObjectArray.IndexToObject(ObjectId.Id); if (ensureMsgf(Description && Description->GetSerialNumber() == ObjectId.SerialNumber, TEXT("The UObject found in TEDS no longer exists. TEDS was likely not informed in an earlier GC pass."))) // Unable to provide additional information such as the UObject's name as the UObject will not be valid. { if (Description->HasAnyFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable)) { DeletedObjects.Emplace(Description, Row); } } }))
1373     Перебор — for (TPair<FUObjectItem*, RowHandle>& ObjectItem : DeletedObjects)
1375       Если (UObject* Object = static_cast<UObject*>(ObjectItem.Key->GetObject()))
1377         Вызывает RemoveCompatibleObjectExplicitTransactionable<false>(Object, ObjectItem.Value)
```

<a id="sym-234880"></a>

## UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis::__anon42fcb6fa1302

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1336 · function

```
UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis::__anon42fcb6fa1302(RowHandle Row, const FTypedElementUObjectIdColumn& ObjectId)
```

Лямбда AST · строки 1336–1350

```
1335 Захват лямбды — [this]
1337 Объявляет — FUObjectItem* Description = GUObjectArray.IndexToObject(ObjectId.Id);
1338 Если (ensureMsgf(Description && Description->GetSerialNumber() == ObjectId.SerialNumber, TEXT("The UObject found in TEDS no longer exists. TEDS was likely not informed in an earlier GC pass.")))
1342   Если (Description->HasAnyFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable))
1344     Если (UObject* Object = static_cast<UObject*>(Description->GetObject()))
1346       Вызывает QueuedCommands.AddCommand(FRemoveCompatibleUObject{ .Object = Object, .ObjectRow = Row })
```

<a id="sym-234881"></a>

## UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis::__anon42fcb6fa1402

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1360 · function

```
UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis::__anon42fcb6fa1402(RowHandle Row, const FTypedElementUObjectIdColumn& ObjectId)
```

Лямбда AST · строки 1360–1371

```
1359 Захват лямбды — [&DeletedObjects]
1361 Объявляет — FUObjectItem* Description = GUObjectArray.IndexToObject(ObjectId.Id);
1362 Если (ensureMsgf(Description && Description->GetSerialNumber() == ObjectId.SerialNumber, TEXT("The UObject found in TEDS no longer exists. TEDS was likely not informed in an earlier GC pass.")))
1366   Если (Description->HasAnyFlags(EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable))
1368     Вызывает DeletedObjects.Emplace(Description, Row)
```

<a id="sym-234882"></a>

## GetTypeHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1384 · function

```
SIZE_T GetTypeHash(const UEditorDataStorageCompatibility::FSyncTagInfo & Column)
```

AST · строки 1384–1388

```
1387 Возвращает HashCombine(Column.ColumnType.GetWeakPtrTypeHash(), Column.bAddColumn)
```

<a id="sym-234883"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::FRegistrationCommandChange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1394 · function

```
UEditorDataStorageCompatibility::FRegistrationCommandChange::FRegistrationCommandChange(UEditorDataStorageCompatibility * InOwner,UObject * InTargetObject)
```

Границы Ctags · строки 1394–1399

```
1398 Пустое тело функции.
```

<a id="sym-234884"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::~FRegistrationCommandChange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1401 · function

```
UEditorDataStorageCompatibility::FRegistrationCommandChange::~FRegistrationCommandChange()
```

Границы Ctags · строки 1401–1419

```
1404 Объявляет — using namespace UE::Editor::DataStorage;
1407 Если (UEditorDataStorageCompatibility* DataStorageCompat = Owner.Get(); DataStorageCompat && DataStorageCompat->Storage && DataStorageCompat->Storage->IsRowAvailable(MementoRow))
1410   Если (Private::bUseCommandBuffer)
1412     Вызывает DataStorageCompat->QueuedCommands.AddCommand(UE::Editor::DataStorage::FDestroyMemento{ .MementoRow = MementoRow})
1414   Иначе
1416     Вызывает DataStorageCompat->Environment->GetMementoSystem().DestroyMemento(MementoRow)
```

<a id="sym-234885"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::Apply

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1421 · function

```
void UEditorDataStorageCompatibility::FRegistrationCommandChange::Apply(UObject * Object)
```

Границы Ctags · строки 1421–1443

```
1423 Объявляет — using namespace UE::Editor::DataStorage;
1425 Вызывает checkf(Owner.IsValid() && Owner.Get() == Object, TEXT("Applying registration transaction command within TEDS Compat was called after TEDS is not longer available."))
1427 Объявляет — UEditorDataStorageCompatibility* DataStorageCompat = Owner.Get();
1428 Если (UObject* TargetRetrieved = TargetObject.Get(/*bEvenIfPendingKill=*/ true))
1430   Если (Private::bUseCommandBuffer)
1432     Объявляет — RowHandle ObjectRow = DataStorageCompat->AddCompatibleObjectExplicitTransactionable<false>(TargetRetrieved);
1433     Вызывает DataStorageCompat->QueuedCommands.AddCommand(FRestoreMemento{ .MementoRow = MementoRow, .TargetRow = ObjectRow })
1435   Иначе
1438     Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1439     Объявляет — RowHandle ObjectRow = DataStorageCompat->AddCompatibleObjectExplicitTransactionable<false>(TargetRetrieved);
1440     Вызывает DataStorageCompat->Environment->GetMementoSystem().RestoreMemento(MementoRow, ObjectRow)
```

<a id="sym-234886"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::Revert

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1445 · function

```
void UEditorDataStorageCompatibility::FRegistrationCommandChange::Revert(UObject * Object)
```

Границы Ctags · строки 1445–1473

```
1447 Объявляет — using namespace UE::Editor::DataStorage;
1449 Вызывает checkf(Owner.IsValid() && Owner.Get() == Object, TEXT("Reverting registration transaction command within TEDS Compat was called after TEDS is not longer available."))
1452 Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1453 Если (UObject* TargetRetrieved = TargetObject.Get(/*bEvenIfPendingKill=*/ true))
1455   Объявляет — UEditorDataStorageCompatibility* DataStorageCompat = Owner.Get();
1456   Объявляет — ICoreProvider* DataStorage = DataStorageCompat->Storage;
1458   Объявляет — RowHandle ObjectRow = DataStorageCompat->FindRowWithCompatibleObjectExplicit(TargetRetrieved);
1459   Если (DataStorage->IsRowAvailable(ObjectRow))
1461     Если (Private::bUseCommandBuffer && Private::bUseDeferredRemovesInCompat)
1463       Записывает в MementoRow значение DataStorage->ReserveRow()
1464       Вызывает DataStorageCompat->QueuedCommands.AddCommand(FCreateMemento{ .ReservedMementoRow = MementoRow, .TargetRow = ObjectRow })
1466     Иначе
1468       Записывает в MementoRow значение DataStorageCompat->Environment->GetMementoSystem().CreateMemento(ObjectRow)
1470     Операция — DataStorageCompat->RemoveCompatibleObjectExplicitTransactionable<false>(TargetRetrieved, ObjectRow)
```

<a id="sym-234887"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::ToString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1475 · function

```
FString UEditorDataStorageCompatibility::FRegistrationCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "Typed Element Data Storage Compatibility - Registration". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1475–1478

```
1477 Возвращает TEXT("Typed Element Data Storage Compatibility - Registration")
```

<a id="sym-234888"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::FDeregistrationCommandChange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1485 · function

```
UEditorDataStorageCompatibility::FDeregistrationCommandChange::FDeregistrationCommandChange(UEditorDataStorageCompatibility * InOwner,UObject * InTargetObject)
```

Границы Ctags · строки 1485–1507

```
1490 Объявляет — using namespace UE::Editor::DataStorage;
1492 Объявляет — ICoreProvider* DataStorage = InOwner->Storage;
1494 Объявляет — RowHandle ObjectRow = InOwner->FindRowWithCompatibleObjectExplicit(InTargetObject);
1495 Если (DataStorage->IsRowAvailable(ObjectRow))
1497   Если (Private::bUseCommandBuffer && Private::bUseDeferredRemovesInCompat)
1499     Записывает в MementoRow значение DataStorage->ReserveRow()
1500     Вызывает InOwner->QueuedCommands.AddCommand(FCreateMemento{ .ReservedMementoRow = MementoRow, .TargetRow = ObjectRow })
1502   Иначе
1504     Записывает в MementoRow значение InOwner->Environment->GetMementoSystem().CreateMemento(ObjectRow)
```

<a id="sym-234889"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::~FDeregistrationCommandChange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1509 · function

```
UEditorDataStorageCompatibility::FDeregistrationCommandChange::~FDeregistrationCommandChange()
```

Границы Ctags · строки 1509–1526

```
1511 Объявляет — using namespace UE::Editor::DataStorage;
1514 Если (UEditorDataStorageCompatibility* DataStorageCompat = Owner.Get(); DataStorageCompat && DataStorageCompat->Storage && DataStorageCompat->Storage->IsRowAvailable(MementoRow))
1517   Если (Private::bUseCommandBuffer)
1519     Вызывает DataStorageCompat->QueuedCommands.AddCommand(FDestroyMemento{ .MementoRow = MementoRow })
1521   Иначе
1523     Вызывает DataStorageCompat->Environment->GetMementoSystem().DestroyMemento(MementoRow)
```

<a id="sym-234890"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::Apply

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1528 · function

```
void UEditorDataStorageCompatibility::FDeregistrationCommandChange::Apply(UObject * Object)
```

Границы Ctags · строки 1528–1539

```
1532 Вызывает checkf(Owner.IsValid() && Owner.Get() == Object, TEXT("Applying deregistration transaction command within TEDS Compat was called after TEDS is not longer available."))
1534 Объявляет — UEditorDataStorageCompatibility* DataStorageCompat = Owner.Get();
1535 Если (UObject* TargetRetrieved = TargetObject.Get(/*bEvenIfPendingKill=*/ true))
1537   Операция — DataStorageCompat->RemoveCompatibleObjectExplicitTransactionable<false>(TargetRetrieved)
```

<a id="sym-234891"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::Revert

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1541 · function

```
void UEditorDataStorageCompatibility::FDeregistrationCommandChange::Revert(UObject * Object)
```

Границы Ctags · строки 1541–1564

```
1543 Объявляет — using namespace UE::Editor::DataStorage;
1545 Вызывает checkf(Owner.IsValid() && Owner.Get() == Object, TEXT("Reverting deregistration transaction command within TEDS Compat was called after TEDS is not longer available."))
1548 Объявляет — UEditorDataStorageCompatibility* DataStorageCompat = Owner.Get();
1549 Если (UObject* TargetRetrieved = TargetObject.Get(/*bEvenIfPendingKill=*/ true))
1551   Если (Private::bUseCommandBuffer)
1553     Объявляет — RowHandle ObjectRow = DataStorageCompat->AddCompatibleObjectExplicitTransactionable<false>(TargetRetrieved);
1554     Вызывает DataStorageCompat->QueuedCommands.AddCommand(FRestoreMemento{ .MementoRow = MementoRow, .TargetRow = ObjectRow })
1556   Иначе
1559     Объявляет — FScopedExclusiveLock Lock(EGlobalLockScope::Public);
1560     Объявляет — RowHandle ObjectRow = DataStorageCompat->AddCompatibleObjectExplicitTransactionable<false>(TargetRetrieved);
1561     Вызывает DataStorageCompat->Environment->GetMementoSystem().RestoreMemento(MementoRow, ObjectRow)
```

<a id="sym-234892"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::ToString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.cpp, строка 1566 · function

```
FString UEditorDataStorageCompatibility::FDeregistrationCommandChange::ToString() const
```

Возвращает результат TEXT с аргументами "Typed Element Data Storage Compatibility - Deregistration". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1566–1569

```
1568 Возвращает TEXT("Typed Element Data Storage Compatibility - Deregistration")
```

<a id="sym-234893"></a>

## UEditorDataStorageCompatibility::Initialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 46 · prototype

```
UE_API void UEditorDataStorageCompatibility::Initialize(UEditorDataStorage * InStorage)
```

[Разбор связанной реализации](symbols-0235.md#sym-234812)

<a id="sym-234894"></a>

## UEditorDataStorageCompatibility::PostInitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 47 · prototype

```
UE_API void UEditorDataStorageCompatibility::PostInitialize(UEditorDataStorage * InStorage)
```

[Разбор связанной реализации](symbols-0235.md#sym-234813)

<a id="sym-234895"></a>

## UEditorDataStorageCompatibility::Deinitialize

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 48 · prototype

```
UE_API void UEditorDataStorageCompatibility::Deinitialize()
```

[Разбор связанной реализации](symbols-0235.md#sym-234814)

<a id="sym-234896"></a>

## UEditorDataStorageCompatibility::RegisterRegistrationFilter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 50 · prototype

```
UE_API void UEditorDataStorageCompatibility::RegisterRegistrationFilter(ObjectRegistrationFilter Filter)
```

[Разбор связанной реализации](symbols-0235.md#sym-234815)

<a id="sym-234897"></a>

## UEditorDataStorageCompatibility::RegisterDealiaserCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 51 · prototype

```
UE_API void UEditorDataStorageCompatibility::RegisterDealiaserCallback(ObjectToRowDealiaser Dealiaser)
```

[Разбор связанной реализации](symbols-0235.md#sym-234816)

<a id="sym-234898"></a>

## UEditorDataStorageCompatibility::RegisterTypeTableAssociation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 52 · prototype

```
UE_API void UEditorDataStorageCompatibility::RegisterTypeTableAssociation(TWeakObjectPtr<UStruct> TypeInfo,UE::Editor::DataStorage::TableHandle Table)
```

[Разбор связанной реализации](symbols-0235.md#sym-234817)

<a id="sym-234899"></a>

## UEditorDataStorageCompatibility::RegisterObjectAddedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 53 · prototype

```
UE_API FDelegateHandle UEditorDataStorageCompatibility::RegisterObjectAddedCallback(UE::Editor::DataStorage::ObjectAddedCallback && OnObjectAdded)
```

[Разбор связанной реализации](symbols-0235.md#sym-234818)

<a id="sym-234900"></a>

## UEditorDataStorageCompatibility::UnregisterObjectAddedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 54 · prototype

```
UE_API void UEditorDataStorageCompatibility::UnregisterObjectAddedCallback(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0235.md#sym-234819)

<a id="sym-234901"></a>

## UEditorDataStorageCompatibility::RegisterObjectRemovedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 55 · prototype

```
UE_API FDelegateHandle UEditorDataStorageCompatibility::RegisterObjectRemovedCallback(UE::Editor::DataStorage::ObjectRemovedCallback && OnObjectRemoved)
```

[Разбор связанной реализации](symbols-0235.md#sym-234821)

<a id="sym-234902"></a>

## UEditorDataStorageCompatibility::UnregisterObjectRemovedCallback

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 56 · prototype

```
UE_API void UEditorDataStorageCompatibility::UnregisterObjectRemovedCallback(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0235.md#sym-234822)

<a id="sym-234903"></a>

## UEditorDataStorageCompatibility::AddCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 58 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::AddCompatibleObjectExplicit(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234824)

<a id="sym-234904"></a>

## UEditorDataStorageCompatibility::AddCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 59 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::AddCompatibleObjectExplicit(void * Object,TWeakObjectPtr<const UScriptStruct> TypeInfo)
```

[Разбор связанной реализации](symbols-0235.md#sym-234825)

<a id="sym-234905"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 61 · prototype

```
UE_API void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234826)

<a id="sym-234906"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 62 · prototype

```
UE_API void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicit(void * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234827)

<a id="sym-234907"></a>

## UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 64 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234828)

<a id="sym-234908"></a>

## UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 65 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::FindRowWithCompatibleObjectExplicit(const void * Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234829)

<a id="sym-234909"></a>

## UEditorDataStorageCompatibility::SupportsExtension

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 67 · prototype

```
UE_API bool UEditorDataStorageCompatibility::SupportsExtension(FName Extension) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234830)

<a id="sym-234910"></a>

## UEditorDataStorageCompatibility::ListExtensions

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 68 · prototype

```
UE_API void UEditorDataStorageCompatibility::ListExtensions(TFunctionRef<void (FName)> Callback) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234831)

<a id="sym-234911"></a>

## UEditorDataStorageCompatibility::EnterImmediateMode

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 71 · prototype

```
UE_API void UEditorDataStorageCompatibility::EnterImmediateMode(UE::Editor::DataStorage::FObjectCompatibilityImmediateScope & Scope)
```

[Разбор связанной реализации](symbols-0235.md#sym-234832)

<a id="sym-234912"></a>

## UEditorDataStorageCompatibility::LeaveImmediateMode

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 72 · prototype

```
UE_API void UEditorDataStorageCompatibility::LeaveImmediateMode(UE::Editor::DataStorage::FObjectCompatibilityImmediateScope & Scope)
```

[Разбор связанной реализации](symbols-0235.md#sym-234833)

<a id="sym-234913"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::FRegistrationCommandChange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 81 · prototype

```
UEditorDataStorageCompatibility::FRegistrationCommandChange::FRegistrationCommandChange(UEditorDataStorageCompatibility * InOwner,UObject * InTargetObject)
```

[Разбор связанной реализации](symbols-0235.md#sym-234883)

<a id="sym-234914"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::Apply

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 84 · prototype

```
void UEditorDataStorageCompatibility::FRegistrationCommandChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234885)

<a id="sym-234915"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::Revert

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 85 · prototype

```
void UEditorDataStorageCompatibility::FRegistrationCommandChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234886)

<a id="sym-234916"></a>

## UEditorDataStorageCompatibility::FRegistrationCommandChange::ToString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 86 · prototype

```
FString UEditorDataStorageCompatibility::FRegistrationCommandChange::ToString() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234887)

<a id="sym-234917"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::FDeregistrationCommandChange

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 96 · prototype

```
UEditorDataStorageCompatibility::FDeregistrationCommandChange::FDeregistrationCommandChange(UEditorDataStorageCompatibility * InOwner,UObject * InTargetObject)
```

[Разбор связанной реализации](symbols-0235.md#sym-234888)

<a id="sym-234918"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::Apply

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 99 · prototype

```
void UEditorDataStorageCompatibility::FDeregistrationCommandChange::Apply(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234890)

<a id="sym-234919"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::Revert

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 100 · prototype

```
void UEditorDataStorageCompatibility::FDeregistrationCommandChange::Revert(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234891)

<a id="sym-234920"></a>

## UEditorDataStorageCompatibility::FDeregistrationCommandChange::ToString

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 101 · prototype

```
FString UEditorDataStorageCompatibility::FDeregistrationCommandChange::ToString() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234892)

<a id="sym-234921"></a>

## UEditorDataStorageCompatibility::Prepare

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 109 · prototype

```
UE_API void UEditorDataStorageCompatibility::Prepare()
```

[Разбор связанной реализации](symbols-0235.md#sym-234838)

<a id="sym-234922"></a>

## UEditorDataStorageCompatibility::CreateStandardArchetypes

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 110 · prototype

```
UE_API void UEditorDataStorageCompatibility::CreateStandardArchetypes()
```

[Разбор связанной реализации](symbols-0235.md#sym-234839)

<a id="sym-234923"></a>

## UEditorDataStorageCompatibility::RegisterTypeInformationQueries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 111 · prototype

```
UE_API void UEditorDataStorageCompatibility::RegisterTypeInformationQueries()
```

[Разбор связанной реализации](symbols-0235.md#sym-234844)

<a id="sym-234924"></a>

## UEditorDataStorageCompatibility::ShouldAddObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 113 · prototype

```
UE_API bool UEditorDataStorageCompatibility::ShouldAddObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234845)

<a id="sym-234925"></a>

## UEditorDataStorageCompatibility::FindBestMatchingTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 114 · prototype

```
UE_API UE::Editor::DataStorage::TableHandle UEditorDataStorageCompatibility::FindBestMatchingTable(const UStruct * TypeInfo) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234846)

<a id="sym-234926"></a>

## UEditorDataStorageCompatibility::AddCompatibleObjectExplicitTransactionable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 116 · prototype

```
UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::AddCompatibleObjectExplicitTransactionable(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234847)

<a id="sym-234927"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 118 · prototype

```
void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable(const UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234848)

<a id="sym-234928"></a>

## UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 120 · prototype

```
void UEditorDataStorageCompatibility::RemoveCompatibleObjectExplicitTransactionable(const UObject * Object,UE::Editor::DataStorage::RowHandle ObjectRow)
```

[Разбор связанной реализации](symbols-0235.md#sym-234849)

<a id="sym-234929"></a>

## UEditorDataStorageCompatibility::DealiasObject

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 121 · prototype

```
UE_API UE::Editor::DataStorage::RowHandle UEditorDataStorageCompatibility::DealiasObject(const UObject * Object) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234850)

<a id="sym-234930"></a>

## UEditorDataStorageCompatibility::Tick

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 123 · prototype

```
UE_API void UEditorDataStorageCompatibility::Tick()
```

[Разбор связанной реализации](symbols-0235.md#sym-234851)

<a id="sym-234931"></a>

## UEditorDataStorageCompatibility::TickPendingCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 124 · prototype

```
UE_API void UEditorDataStorageCompatibility::TickPendingCommands()
```

[Разбор связанной реализации](symbols-0235.md#sym-234867)

<a id="sym-234932"></a>

## UEditorDataStorageCompatibility::TickPendingUObjectRegistration

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 125 · prototype

```
UE_API void UEditorDataStorageCompatibility::TickPendingUObjectRegistration()
```

[Разбор связанной реализации](symbols-0235.md#sym-234868)

<a id="sym-234933"></a>

## UEditorDataStorageCompatibility::TickPendingExternalObjectRegistration

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 126 · prototype

```
UE_API void UEditorDataStorageCompatibility::TickPendingExternalObjectRegistration()
```

[Разбор связанной реализации](symbols-0235.md#sym-234870)

<a id="sym-234934"></a>

## UEditorDataStorageCompatibility::TickObjectSync

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 127 · prototype

```
UE_API void UEditorDataStorageCompatibility::TickObjectSync()
```

[Разбор связанной реализации](symbols-0235.md#sym-234872)

<a id="sym-234935"></a>

## UEditorDataStorageCompatibility::OnPrePropertyChanged

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 129 · prototype

```
UE_API void UEditorDataStorageCompatibility::OnPrePropertyChanged(UObject * Object,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-0235.md#sym-234873)

<a id="sym-234936"></a>

## UEditorDataStorageCompatibility::OnPostEditChangeProperty

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 130 · prototype

```
UE_API void UEditorDataStorageCompatibility::OnPostEditChangeProperty(UObject * Object,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0235.md#sym-234874)

<a id="sym-234937"></a>

## UEditorDataStorageCompatibility::OnObjectModified

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 131 · prototype

```
UE_API void UEditorDataStorageCompatibility::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0235.md#sym-234875)

<a id="sym-234938"></a>

## UEditorDataStorageCompatibility::TriggerOnObjectAdded

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 132 · prototype

```
UE_API void UEditorDataStorageCompatibility::TriggerOnObjectAdded(const void * Object,UE::Editor::DataStorage::FObjectTypeInfo TypeInfo,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234876)

<a id="sym-234939"></a>

## UEditorDataStorageCompatibility::TriggerOnPreObjectRemoved

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 133 · prototype

```
UE_API void UEditorDataStorageCompatibility::TriggerOnPreObjectRemoved(const void * Object,UE::Editor::DataStorage::FObjectTypeInfo TypeInfo,UE::Editor::DataStorage::RowHandle Row) const
```

[Разбор связанной реализации](symbols-0235.md#sym-234877)

<a id="sym-234940"></a>

## UEditorDataStorageCompatibility::OnObjectReinstanced

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 134 · prototype

```
UE_API void UEditorDataStorageCompatibility::OnObjectReinstanced(const FCoreUObjectDelegates::FReplacementObjectMap & ReplacedObjects)
```

[Разбор связанной реализации](symbols-0235.md#sym-234878)

<a id="sym-234941"></a>

## UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 136 · prototype

```
UE_API void UEditorDataStorageCompatibility::OnPostGcUnreachableAnalysis()
```

[Разбор связанной реализации](symbols-0235.md#sym-234879)

<a id="sym-234942"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::FPendingTypeInformationUpdate

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 141 · prototype

```
UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::FPendingTypeInformationUpdate()
```

[Разбор связанной реализации](symbols-0235.md#sym-234852)

<a id="sym-234943"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::AddTypeInformation

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 143 · prototype

```
void UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::AddTypeInformation(const TMap<UObject *,UObject * > & ReplacedObjects)
```

[Разбор связанной реализации](symbols-0235.md#sym-234853)

<a id="sym-234944"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 144 · prototype

```
void UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::Process(UEditorDataStorageCompatibility & Compatibility)
```

[Разбор связанной реализации](symbols-0235.md#sym-234854)

<a id="sym-234945"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::ProcessResolveTypeRecursively

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 147 · prototype

```
TOptional<TWeakObjectPtr<UObject>> UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::ProcessResolveTypeRecursively(const TWeakObjectPtr<const UObject> & Target)
```

[Разбор связанной реализации](symbols-0235.md#sym-234858)

<a id="sym-234946"></a>

## UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::FTypeInfoEntryKeyFuncs::Matches

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 151 · function

```
bool UEditorDataStorageCompatibility::FPendingTypeInformationUpdate::FTypeInfoEntryKeyFuncs::Matches(KeyInitType Lhs,KeyInitType Rhs)
```

Возвращает результат Lhs.HasSameIndexAndSerialNumber с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает Lhs.HasSameIndexAndSerialNumber(Rhs)
```

<a id="sym-234947"></a>

## UEditorDataStorageCompatibility::PendingRegistration::Add

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 184 · prototype

```
void UEditorDataStorageCompatibility::PendingRegistration::Add(UE::Editor::DataStorage::RowHandle ReservedRowHandle,AddressType Address)
```

[Разбор связанной реализации](symbols-0235.md#sym-234859)

<a id="sym-234948"></a>

## UEditorDataStorageCompatibility::PendingRegistration::IsEmpty

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 185 · prototype

```
bool UEditorDataStorageCompatibility::PendingRegistration::IsEmpty() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234860)

<a id="sym-234949"></a>

## UEditorDataStorageCompatibility::PendingRegistration::Num

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 186 · prototype

```
int32 UEditorDataStorageCompatibility::PendingRegistration::Num() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234861)

<a id="sym-234950"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ForEachAddress

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 188 · prototype

```
void UEditorDataStorageCompatibility::PendingRegistration::ForEachAddress(const TFunctionRef<void (AddressType &)> & Callback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234862)

<a id="sym-234951"></a>

## UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 191 · prototype

```
void UEditorDataStorageCompatibility::PendingRegistration::ProcessEntries(UE::Editor::DataStorage::ICoreProvider & Storage,UEditorDataStorageCompatibility & Compatibility,const TFunctionRef<void (UE::Editor::DataStorage::RowHandle,const AddressType &)> & SetupRowCallback)
```

[Разбор связанной реализации](symbols-0235.md#sym-234863)

Комментарий исходника

```
Processes the entries and return the entries remaining in the list. They will be at the back of the list
Once this returns, the list will contain only entries that were not processed
```

<a id="sym-234952"></a>

## UEditorDataStorageCompatibility::FSyncTagInfo::operator ==

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 223 · prototype

```
bool UEditorDataStorageCompatibility::FSyncTagInfo::operator ==(const FSyncTagInfo & Rhs) const
```

Явное объявление · строки 223–223

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-234953"></a>

## UEditorDataStorageCompatibility::FSyncTagInfo::operator !=

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 224 · prototype

```
bool UEditorDataStorageCompatibility::FSyncTagInfo::operator !=(const FSyncTagInfo & Rhs) const
```

Явное объявление · строки 224–224

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-234954"></a>

## GetTypeHash

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseCompatibility.h, строка 245 · prototype

```
SIZE_T GetTypeHash(const UEditorDataStorageCompatibility::FSyncTagInfo & Column)
```

[Разбор связанной реализации](symbols-0235.md#sym-234882)

<a id="sym-234955"></a>

## UE::Editor::DataStorage::FEnvironment::FEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 10 · function

```
UE::Editor::DataStorage::FEnvironment::FEnvironment(UEditorDataStorage & InDataStorage,FMassEntityManager & InMassEntityManager,FMassProcessingPhaseManager & InMassPhaseManager)
```

AST · строки 10–25

```
12 Инициализирует — : DirectDeferredCommands(*this) , TableManager(InMassEntityManager, DynamicColumnGenerator) , MappingTable(InDataStorage) , Queries(DynamicColumnGenerator) , MementoSystem(InDataStorage, TableManager) , ScopeSystem(InDataStorage) , ValueTagManager(InMassEntityManager, DynamicColumnGenerator) , ActiveCommandQueue(CommandQueues) , MassEntityManager(InMassEntityManager) , MassPhaseManager(InMassPhaseManager) , SharedMassCommandBuffer(MakeShared<FMassCommandBuffer>())
24 Вызывает DynamicColumnGenerator.SetQueryStore(Queries)
```

<a id="sym-234956"></a>

## UE::Editor::DataStorage::FEnvironment::~FEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 27 · function

```
UE::Editor::DataStorage::FEnvironment::~FEnvironment()
```

Передаёт управление DirectDeferredCommands.ClearCommands без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает DirectDeferredCommands.ClearCommands()
```

<a id="sym-234957"></a>

## UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 32 · function

```
Legacy::FCommandBuffer & UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands()
```

Границы Ctags · строки 32–35

```
34 Возвращает DirectDeferredCommands
```

<a id="sym-234958"></a>

## UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 37 · function

```
const Legacy::FCommandBuffer & UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands() const
```

Границы Ctags · строки 37–40

```
39 Возвращает DirectDeferredCommands
```

<a id="sym-234959"></a>

## UE::Editor::DataStorage::FEnvironment::GetMappingTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 42 · function

```
FMappingTable & UE::Editor::DataStorage::FEnvironment::GetMappingTable()
```

Границы Ctags · строки 42–45

```
44 Возвращает MappingTable
```

<a id="sym-234960"></a>

## UE::Editor::DataStorage::FEnvironment::GetMappingTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 47 · function

```
const FMappingTable & UE::Editor::DataStorage::FEnvironment::GetMappingTable() const
```

Границы Ctags · строки 47–50

```
49 Возвращает MappingTable
```

<a id="sym-234961"></a>

## UE::Editor::DataStorage::FEnvironment::GetScratchBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 52 · function

```
FScratchBuffer & UE::Editor::DataStorage::FEnvironment::GetScratchBuffer()
```

Границы Ctags · строки 52–55

```
54 Возвращает ScratchBuffer
```

<a id="sym-234962"></a>

## UE::Editor::DataStorage::FEnvironment::GetScratchBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 57 · function

```
const FScratchBuffer & UE::Editor::DataStorage::FEnvironment::GetScratchBuffer() const
```

Границы Ctags · строки 57–60

```
59 Возвращает ScratchBuffer
```

<a id="sym-234963"></a>

## UE::Editor::DataStorage::FEnvironment::GetQueryStore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 62 · function

```
FExtendedQueryStore & UE::Editor::DataStorage::FEnvironment::GetQueryStore()
```

Границы Ctags · строки 62–65

```
64 Возвращает Queries
```

<a id="sym-234964"></a>

## UE::Editor::DataStorage::FEnvironment::GetQueryStore

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 67 · function

```
const FExtendedQueryStore & UE::Editor::DataStorage::FEnvironment::GetQueryStore() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Queries
```

<a id="sym-234965"></a>

## UE::Editor::DataStorage::FEnvironment::GetMementoSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 72 · function

```
FMementoSystem & UE::Editor::DataStorage::FEnvironment::GetMementoSystem()
```

Границы Ctags · строки 72–75

```
74 Возвращает MementoSystem
```

<a id="sym-234966"></a>

## UE::Editor::DataStorage::FEnvironment::GetMementoSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 77 · function

```
const FMementoSystem & UE::Editor::DataStorage::FEnvironment::GetMementoSystem() const
```

Границы Ctags · строки 77–80

```
79 Возвращает MementoSystem
```

<a id="sym-234967"></a>

## UE::Editor::DataStorage::FEnvironment::GetScopeSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 82 · function

```
FScopeSystem & UE::Editor::DataStorage::FEnvironment::GetScopeSystem()
```

Границы Ctags · строки 82–85

```
84 Возвращает ScopeSystem
```

<a id="sym-234968"></a>

## UE::Editor::DataStorage::FEnvironment::GetScopeSystem

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 87 · function

```
const FScopeSystem & UE::Editor::DataStorage::FEnvironment::GetScopeSystem() const
```

Границы Ctags · строки 87–90

```
89 Возвращает ScopeSystem
```

<a id="sym-234969"></a>

## UE::Editor::DataStorage::FEnvironment::GetMassEntityManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 92 · function

```
FMassEntityManager & UE::Editor::DataStorage::FEnvironment::GetMassEntityManager()
```

Границы Ctags · строки 92–95

```
94 Возвращает MassEntityManager
```

<a id="sym-234970"></a>

## UE::Editor::DataStorage::FEnvironment::GetMassEntityManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 97 · function

```
const FMassEntityManager & UE::Editor::DataStorage::FEnvironment::GetMassEntityManager() const
```

Границы Ctags · строки 97–100

```
99 Возвращает MassEntityManager
```

<a id="sym-234971"></a>

## UE::Editor::DataStorage::FEnvironment::GetHierarchyRegistrar

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 102 · function

```
FTedsHierarchyRegistrar & UE::Editor::DataStorage::FEnvironment::GetHierarchyRegistrar()
```

Границы Ctags · строки 102–105

```
104 Возвращает HierarchyInterface
```

<a id="sym-234972"></a>

## UE::Editor::DataStorage::FEnvironment::GetHierarchyRegistrar

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 107 · function

```
const FTedsHierarchyRegistrar & UE::Editor::DataStorage::FEnvironment::GetHierarchyRegistrar() const
```

Границы Ctags · строки 107–110

```
109 Возвращает HierarchyInterface
```

<a id="sym-234973"></a>

## UE::Editor::DataStorage::FEnvironment::GetRelationAdapter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 112 · function

```
FTedsRelationAdapter & UE::Editor::DataStorage::FEnvironment::GetRelationAdapter()
```

Границы Ctags · строки 112–115

```
114 Возвращает RelationAdapter
```

<a id="sym-234974"></a>

## UE::Editor::DataStorage::FEnvironment::GetRelationAdapter

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 117 · function

```
const FTedsRelationAdapter & UE::Editor::DataStorage::FEnvironment::GetRelationAdapter() const
```

Границы Ctags · строки 117–120

```
119 Возвращает RelationAdapter
```

<a id="sym-234975"></a>

## UE::Editor::DataStorage::FEnvironment::GetHierarchicalRelationManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 122 · function

```
FTedsHierarchicalRelationManager & UE::Editor::DataStorage::FEnvironment::GetHierarchicalRelationManager()
```

Границы Ctags · строки 122–125

```
124 Возвращает HierarchicalRelationManager
```

<a id="sym-234976"></a>

## UE::Editor::DataStorage::FEnvironment::GetHierarchicalRelationManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 127 · function

```
const FTedsHierarchicalRelationManager & UE::Editor::DataStorage::FEnvironment::GetHierarchicalRelationManager() const
```

Границы Ctags · строки 127–130

```
129 Возвращает HierarchicalRelationManager
```

<a id="sym-234977"></a>

## UE::Editor::DataStorage::FEnvironment::GetMassPhaseManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 132 · function

```
FMassProcessingPhaseManager & UE::Editor::DataStorage::FEnvironment::GetMassPhaseManager()
```

Границы Ctags · строки 132–135

```
134 Возвращает MassPhaseManager
```

<a id="sym-234978"></a>

## UE::Editor::DataStorage::FEnvironment::GetMassPhaseManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 137 · function

```
const FMassProcessingPhaseManager & UE::Editor::DataStorage::FEnvironment::GetMassPhaseManager() const
```

Границы Ctags · строки 137–140

```
139 Возвращает MassPhaseManager
```

<a id="sym-234979"></a>

## UE::Editor::DataStorage::FEnvironment::GetSharedMassCommandBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 142 · function

```
TSharedPtr<FMassCommandBuffer> UE::Editor::DataStorage::FEnvironment::GetSharedMassCommandBuffer()
```

AST · строки 142–145

```
144 Возвращает SharedMassCommandBuffer
```

<a id="sym-234980"></a>

## UE::Editor::DataStorage::FEnvironment::GetSharedMassCommandBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 147 · function

```
TSharedPtr<const FMassCommandBuffer> UE::Editor::DataStorage::FEnvironment::GetSharedMassCommandBuffer() const
```

AST · строки 147–150

```
149 Возвращает SharedMassCommandBuffer
```

<a id="sym-234981"></a>

## UE::Editor::DataStorage::FEnvironment::GetTableManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 152 · function

```
FTableManager & UE::Editor::DataStorage::FEnvironment::GetTableManager()
```

Границы Ctags · строки 152–155

```
154 Возвращает TableManager
```

<a id="sym-234982"></a>

## UE::Editor::DataStorage::FEnvironment::GetTableManager

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 157 · function

```
const FTableManager & UE::Editor::DataStorage::FEnvironment::GetTableManager() const
```

Границы Ctags · строки 157–160

```
159 Возвращает TableManager
```

<a id="sym-234983"></a>

## UE::Editor::DataStorage::FEnvironment::FindDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 162 · function

```
const UScriptStruct * UE::Editor::DataStorage::FEnvironment::FindDynamicColumn(const UScriptStruct & Template,const FName & Identifier) const
```

Возвращает результат DynamicColumnGenerator.FindByTemplateId с аргументами Template, Identifier. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает DynamicColumnGenerator.FindByTemplateId(Template, Identifier)
```

<a id="sym-234984"></a>

## UE::Editor::DataStorage::FEnvironment::GenerateDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 167 · function

```
const UScriptStruct * UE::Editor::DataStorage::FEnvironment::GenerateDynamicColumn(const UScriptStruct & Template,const FName & Identifier)
```

AST · строки 167–170

```
169 Возвращает DynamicColumnGenerator.GenerateColumn(Template, Identifier).Type
```

<a id="sym-234985"></a>

## UE::Editor::DataStorage::FEnvironment::GenerateValueTag

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 172 · function

```
FConstSharedStruct UE::Editor::DataStorage::FEnvironment::GenerateValueTag(const FValueTag & Tag,const FName & Value)
```

Возвращает результат ValueTagManager.GenerateValueTag с аргументами Tag, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает ValueTagManager.GenerateValueTag(Tag, Value)
```

<a id="sym-234986"></a>

## UE::Editor::DataStorage::FEnvironment::GenerateColumnType

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 177 · function

```
const UScriptStruct * UE::Editor::DataStorage::FEnvironment::GenerateColumnType(const FValueTag & Tag)
```

Возвращает результат ValueTagManager.GenerateColumnType с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает ValueTagManager.GenerateColumnType(Tag)
```

<a id="sym-234987"></a>

## UE::Editor::DataStorage::FEnvironment::ForEachDynamicColumn

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 182 · function

```
void UE::Editor::DataStorage::FEnvironment::ForEachDynamicColumn(const UScriptStruct & Template,TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

AST · строки 182–191

```
184 Вызывает DynamicColumnGenerator.ForEachDynamicColumn(Template, [Callback](const FDynamicColumnGeneratorInfo& Info) { if (Info.Type) { Callback(*Info.Type); } })
```

<a id="sym-234988"></a>

## UE::Editor::DataStorage::FEnvironment::ForEachDynamicColumn::__anon603585f50102

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 185 · function

```
UE::Editor::DataStorage::FEnvironment::ForEachDynamicColumn::__anon603585f50102(const FDynamicColumnGeneratorInfo& Info)
```

Лямбда AST · строки 185–190

```
184 Захват лямбды — [Callback]
186 Если (Info.Type)
188   Вызывает Callback(*Info.Type)
```

<a id="sym-234989"></a>

## UE::Editor::DataStorage::FEnvironment::NextUpdateCycle

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 193 · function

```
void UE::Editor::DataStorage::FEnvironment::NextUpdateCycle()
```

AST · строки 193–200

```
195 Вызывает Queries.UpdateActivatableQueries()
196 Вызывает FlushCommands()
197 Вызывает ScratchBuffer.BatchDelete()
199 Операция — UpdateCycleId++
```

<a id="sym-234990"></a>

## UE::Editor::DataStorage::FEnvironment::GetUpdateCycleId

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 202 · function

```
uint64 UE::Editor::DataStorage::FEnvironment::GetUpdateCycleId() const
```

AST · строки 202–205

```
204 Возвращает UpdateCycleId
```

<a id="sym-234991"></a>

## UE::Editor::DataStorage::FEnvironment::PushCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 207 · function

```
void UE::Editor::DataStorage::FEnvironment::PushCommands(TConstArrayView<const FEnvironmentCommand> Commands)
```

AST · строки 207–211

```
209 Объявляет — TUniqueLock<FMutex> Lock(CommandQueueMutex);
210 Вызывает ActiveCommandQueue->Append(Commands)
```

<a id="sym-234992"></a>

## UE::Editor::DataStorage::FEnvironment::FlushCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.cpp, строка 213 · function

```
void UE::Editor::DataStorage::FEnvironment::FlushCommands()
```

AST · строки 213–243

```
215 Цикл с условием — while (true)
217   Объявляет — TSharedPtr<FMassCommandBuffer> MassCommandBuffer = GetSharedMassCommandBuffer();
218   Объявляет — bool bFlushMassCommandBuffer = MassCommandBuffer.IsValid() && MassCommandBuffer->HasPendingCommands();
220   Объявляет — TArray<FEnvironmentCommand>* ProcessingQueue;
222   Объявляет — TUniqueLock<FMutex> Lock(CommandQueueMutex);
223   Если (!bFlushMassCommandBuffer && ActiveCommandQueue->IsEmpty())
225     Завершает вызов без значения
227   Записывает в ProcessingQueue значение ActiveCommandQueue
228   Записывает в ActiveCommandQueue значение (ActiveCommandQueue == &(CommandQueues[0])) ? &(CommandQueues[1]) : &(CommandQueues[0])
233   Если (bFlushMassCommandBuffer)
235     Вызывает MassEntityManager.FlushCommands(GetSharedMassCommandBuffer())
237   Перебор — for (FEnvironmentCommand& Command : *ProcessingQueue)
239     Вызывает Command.CommandFunction(Command.CommandData)
241   Вызывает ProcessingQueue->SetNum(0, EAllowShrinking::No)
```

<a id="sym-234993"></a>

## UE::Editor::DataStorage::FEnvironment::FEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 28 · prototype

```
UE::Editor::DataStorage::FEnvironment::FEnvironment(UEditorDataStorage & InDataStorage,FMassEntityManager & InMassEntityManager,FMassProcessingPhaseManager & InMassPhaseManager)
```

[Разбор связанной реализации](symbols-0235.md#sym-234955)

<a id="sym-234994"></a>

## UE::Editor::DataStorage::FEnvironment::~FEnvironment

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 31 · prototype

```
UE::Editor::DataStorage::FEnvironment::~FEnvironment()
```

[Разбор связанной реализации](symbols-0235.md#sym-234956)

<a id="sym-234995"></a>

## UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 33 · prototype

```
Legacy::FCommandBuffer & UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands()
```

[Разбор связанной реализации](symbols-0235.md#sym-234957)

<a id="sym-234996"></a>

## UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 34 · prototype

```
const Legacy::FCommandBuffer & UE::Editor::DataStorage::FEnvironment::GetDirectDeferredCommands() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234958)

<a id="sym-234997"></a>

## UE::Editor::DataStorage::FEnvironment::GetMappingTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 36 · prototype

```
FMappingTable & UE::Editor::DataStorage::FEnvironment::GetMappingTable()
```

[Разбор связанной реализации](symbols-0235.md#sym-234959)

<a id="sym-234998"></a>

## UE::Editor::DataStorage::FEnvironment::GetMappingTable

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 37 · prototype

```
const FMappingTable & UE::Editor::DataStorage::FEnvironment::GetMappingTable() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234960)

<a id="sym-234999"></a>

## UE::Editor::DataStorage::FEnvironment::GetScratchBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 39 · prototype

```
FScratchBuffer & UE::Editor::DataStorage::FEnvironment::GetScratchBuffer()
```

[Разбор связанной реализации](symbols-0235.md#sym-234961)

<a id="sym-235000"></a>

## UE::Editor::DataStorage::FEnvironment::GetScratchBuffer

Plugins/Experimental/EditorDataStorage/Source/TedsCore/Private/TypedElementDatabaseEnvironment.h, строка 40 · prototype

```
const FScratchBuffer & UE::Editor::DataStorage::FEnvironment::GetScratchBuffer() const
```

[Разбор связанной реализации](symbols-0235.md#sym-234962)

