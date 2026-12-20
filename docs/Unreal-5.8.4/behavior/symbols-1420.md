# Записи 1419001–1420000

[По модулям](README.md) · [Предыдущий том](symbols-1419.md) · [Следующий том](symbols-1421.md)

<a id="sym-1419001"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::~FDefaultSpatialPartitionCollection

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 30 · prototype

```
Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::~FDefaultSpatialPartitionCollection()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419002"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 32 · prototype

```
FDefaultSpatialPartitionCollection & Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::operator =(FDefaultSpatialPartitionCollection &&)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419003"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 34 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418835)

<a id="sym-1419004"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 35 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418836)

<a id="sym-1419005"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 36 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Remove(FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418837)

<a id="sym-1419006"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 38 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Overlap(const FOverlapQueryData & QueryData,FOverlapVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418838)

<a id="sym-1419007"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 39 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Raycast(const FRaycastQueryData & QueryData,FRaycastVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418839)

<a id="sym-1419008"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 40 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Sweep(const FSweepQueryData & QueryData,FSweepVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418840)

<a id="sym-1419009"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::NeedsRebuilding

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 42 · prototype

```
bool Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::NeedsRebuilding() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418841)

<a id="sym-1419010"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Rebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 43 · prototype

```
ERebuildStatus Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Rebuild()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418842)

<a id="sym-1419011"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 59 · prototype

```
Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FRIEND_ENUM_CLASS_FLAGS(EInternalCategory)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1419012"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::TInternalVisitor::TInternalVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 74 · function

```
Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::TInternalVisitor::TInternalVisitor(const FDefaultSpatialPartitionCollection * Collection,const ESpatialCategoryMask QueryCategoryMask,InternalVisitorType & ExternalVisitor)
```

AST · строки 74–79

```
75 Инициализирует — : Collection(Collection) , ExternalVisitor(ExternalVisitor) , QueryCategoryMask(QueryCategoryMask)
78 Пустое тело функции.
```

<a id="sym-1419013"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::TInternalVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 81 · function

```
EVisitResult Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::TInternalVisitor::Visit(const FUserDataType & UserData,QueryRuntimeDataType & QueryRuntimeData)
```

AST · строки 81–91

```
83 Объявляет — const FEntry& Entry = *Collection->GetEntryFromHandleValue(UserData);
84 Объявляет — const ESpatialCategoryMask EntryCategoryMask = ToCategoryMask(Entry.Category);
86 Если (EnumHasAnyFlags(EntryCategoryMask, QueryCategoryMask) && QueryRuntimeData.Test(Entry.Aabb))
88   Возвращает ExternalVisitor.Visit(Entry.UserData, QueryRuntimeData)
90 Возвращает EVisitResult::Continue
```

<a id="sym-1419014"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 103 · function

```
EVisitResult Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Query(const SpatialPartitionType & SpatialPartition,FOverlapQueryRuntimeData & QueryRuntimeData,FOverlapVisitor & Visitor)
```

Возвращает результат SpatialPartition.Overlap с аргументами QueryRuntimeData, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает SpatialPartition.Overlap(QueryRuntimeData, Visitor)
```

<a id="sym-1419015"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 109 · function

```
EVisitResult Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Query(const SpatialPartitionType & SpatialPartition,FRaycastQueryRuntimeData & QueryRuntimeData,FRaycastVisitor & Visitor)
```

Возвращает результат SpatialPartition.Raycast с аргументами QueryRuntimeData, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает SpatialPartition.Raycast(QueryRuntimeData, Visitor)
```

<a id="sym-1419016"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 115 · function

```
EVisitResult Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Query(const SpatialPartitionType & SpatialPartition,FSweepQueryRuntimeData & QueryRuntimeData,FSweepVisitor & Visitor)
```

Возвращает результат SpatialPartition.Sweep с аргументами QueryRuntimeData, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает SpatialPartition.Sweep(QueryRuntimeData, Visitor)
```

<a id="sym-1419017"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::QueryInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 121 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::QueryInternal(const ESpatialCategoryMask QueryCategoryMask,QueryRuntimeDataType & QueryRuntimeData,VisitorType & Visitor) const
```

AST · строки 121–146

```
123 Если (EnumHasAnyFlags(QueryCategoryMask, ESpatialCategoryMask::Static))
125   Если (EVisitResult::Stop == Query(StaticTree, QueryRuntimeData, Visitor))
127     Завершает вызов без значения
129   Если (EVisitResult::Stop == Query(StaticDirty, QueryRuntimeData, Visitor))
131     Завершает вызов без значения
133   Если (EVisitResult::Stop == Query(StaticGlobal, QueryRuntimeData, Visitor))
135     Завершает вызов без значения
138 Если (EnumHasAnyFlags(QueryCategoryMask, ESpatialCategoryMask::Dynamic | ESpatialCategoryMask::Kinematic))
140   Если (EVisitResult::Stop == Query(DynamicTree, QueryRuntimeData, Visitor))
142     Завершает вызов без значения
144   Вызывает Query(DynamicGlobal, QueryRuntimeData, Visitor)
```

<a id="sym-1419018"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsGlobal

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 148 · prototype

```
bool Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsGlobal(const FAABB3 & Aabb) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418843)

<a id="sym-1419019"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::ToInternalCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 149 · prototype

```
EInternalCategory Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::ToInternalCategory(const ESpatialCategory & Category,const bool bDirty,const bool bGlobal)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418844)

<a id="sym-1419020"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::SetOrClearFlag

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 150 · prototype

```
EInternalCategory Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::SetOrClearFlag(const EInternalCategory Flags,const EInternalCategory Flag,bool bState)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418845)

<a id="sym-1419021"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::GetEntryFromHandleValue

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 151 · prototype

```
const FEntry * Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::GetEntryFromHandleValue(uint32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1419022"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsRebuilding

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 152 · prototype

```
bool Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsRebuilding() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418847)

<a id="sym-1419023"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::InsertInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 154 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::InsertInternal(const FEntryHandle & EntryHandle,const FAABB3 & Aabb,const EInternalCategory Category,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418848)

<a id="sym-1419024"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::UpdateInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 155 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::UpdateInternal(const FEntryHandle & EntryHandle,const FAABB3 & Aabb,const EInternalCategory Category,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418849)

<a id="sym-1419025"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::RemoveInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 156 · prototype

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::RemoveInternal(const EInternalCategory Category,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418850)

<a id="sym-1419026"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::~FNSquaredAabbCollection

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 19 · prototype

```
Chaos::SpatialPartition::FNSquaredAabbCollection::~FNSquaredAabbCollection()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419027"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 21 · prototype

```
FNSquaredAabbCollection & Chaos::SpatialPartition::FNSquaredAabbCollection::operator =(const FNSquaredAabbCollection &)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419028"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 22 · prototype

```
FNSquaredAabbCollection & Chaos::SpatialPartition::FNSquaredAabbCollection::operator =(FNSquaredAabbCollection &&)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419029"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 24 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418851)

<a id="sym-1419030"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 25 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418852)

<a id="sym-1419031"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 26 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Remove(FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418853)

<a id="sym-1419032"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 28 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Overlap(const FOverlapQueryData & QueryData,FOverlapVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418854)

<a id="sym-1419033"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 29 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Raycast(const FRaycastQueryData & QueryData,FRaycastVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418855)

<a id="sym-1419034"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 30 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Sweep(const FSweepQueryData & QueryData,FSweepVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418856)

<a id="sym-1419035"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 44 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabbCollection::Query(int32 CategoryIndex,FOverlapQueryRuntimeData & QueryRuntimeData,FOverlapVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418857)

<a id="sym-1419036"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 45 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabbCollection::Query(int32 CategoryIndex,FRaycastQueryRuntimeData & QueryRuntimeData,FRaycastVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418858)

<a id="sym-1419037"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 46 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabbCollection::Query(int32 CategoryIndex,FSweepQueryRuntimeData & QueryRuntimeData,FSweepVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418859)

<a id="sym-1419038"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::RunQueries

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 49 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::RunQueries(ESpatialCategoryMask CategoryMask,ArgTypes...Args) const
```

AST · строки 49–63

```
51 Цикл — for (int32 I = 0; I < SpatialPartitionCount; ++I)
53   Объявляет — const ESpatialCategoryMask TestCategory = (ESpatialCategoryMask)(1 << I);
54   Если (EnumHasAnyFlags(CategoryMask, TestCategory))
56     Объявляет — const EVisitResult VisitResult = Query(I, Args...);
57     Если (VisitResult == EVisitResult::Stop)
59       Завершает вызов без значения
```

<a id="sym-1419039"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::ValidateCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.h, строка 65 · prototype

```
bool Chaos::SpatialPartition::FNSquaredAabbCollection::ValidateCategory(const ESpatialCategory Category) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418860)

<a id="sym-1419040"></a>

## Chaos::SpatialPartition::ISpatialPartition::~ISpatialPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 15 · prototype

```
Chaos::SpatialPartition::ISpatialPartition::~ISpatialPartition()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419041"></a>

## Chaos::SpatialPartition::ISpatialPartition::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 17 · prototype

```
void Chaos::SpatialPartition::ISpatialPartition::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & OutHandle)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1419042"></a>

## Chaos::SpatialPartition::ISpatialPartition::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 18 · prototype

```
void Chaos::SpatialPartition::ISpatialPartition::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & InOutHandle)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1419043"></a>

## Chaos::SpatialPartition::ISpatialPartition::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 19 · prototype

```
void Chaos::SpatialPartition::ISpatialPartition::Remove(FSpatialHandle & InOutHandle)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1419044"></a>

## Chaos::SpatialPartition::ISpatialPartition::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 21 · prototype

```
void Chaos::SpatialPartition::ISpatialPartition::Overlap(const FOverlapQueryData & QueryData,FOverlapVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1419045"></a>

## Chaos::SpatialPartition::ISpatialPartition::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 22 · prototype

```
void Chaos::SpatialPartition::ISpatialPartition::Raycast(const FRaycastQueryData & QueryData,FRaycastVisitor & Visitor,ESpatialCategoryMask CategCategoryMaskory=ESpatialCategoryMask::All) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1419046"></a>

## Chaos::SpatialPartition::ISpatialPartition::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 23 · prototype

```
void Chaos::SpatialPartition::ISpatialPartition::Sweep(const FSweepQueryData & QueryData,FSweepVisitor & Visitor,ESpatialCategoryMask CategoryMask=ESpatialCategoryMask::All) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1419047"></a>

## Chaos::SpatialPartition::ISpatialPartition::NeedsRebuilding

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 30 · function

```
bool Chaos::SpatialPartition::ISpatialPartition::NeedsRebuilding() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-1419048"></a>

## Chaos::SpatialPartition::ISpatialPartition::Rebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/ISpatialPartition.h, строка 31 · function

```
ERebuildStatus Chaos::SpatialPartition::ISpatialPartition::Rebuild()
```

AST · строки 31–31

```
31 Возвращает ERebuildStatus::Finished
```

<a id="sym-1419049"></a>

## Chaos::SpatialPartition::FAabbTreeLeafElement::GetCenter

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/AabbTreeLeaf.h, строка 12 · prototype

```
FVec3 Chaos::SpatialPartition::FAabbTreeLeafElement::GetCenter() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418861)

<a id="sym-1419050"></a>

## Chaos::SpatialPartition::FAabbTreeLeafElement::GetAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/AabbTreeLeaf.h, строка 13 · prototype

```
const FAABB3 & Chaos::SpatialPartition::FAabbTreeLeafElement::GetAabb() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418862)

<a id="sym-1419051"></a>

## Chaos::SpatialPartition::FAabbTreeLeaf::Build

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/AabbTreeLeaf.h, строка 21 · prototype

```
void Chaos::SpatialPartition::FAabbTreeLeaf::Build(const TArrayView<const FAabbTreeLeafElement> & InElements,const int32 InNodeIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418863)

<a id="sym-1419052"></a>

## Chaos::SpatialPartition::FAabbTreeLeaf::RecomputeAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/AabbTreeLeaf.h, строка 22 · prototype

```
void Chaos::SpatialPartition::FAabbTreeLeaf::RecomputeAabb()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418864)

<a id="sym-1419053"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 30 · prototype

```
Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419054"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 31 · prototype

```
Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree(const FConfig & Config)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418865)

<a id="sym-1419055"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 32 · prototype

```
Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree(const FDynamicAabbTree &)
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419056"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 33 · prototype

```
Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree(FDynamicAabbTree &&)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419057"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 35 · prototype

```
FDynamicAabbTree & Chaos::SpatialPartition::FDynamicAabbTree::operator =(const FDynamicAabbTree &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419058"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 36 · prototype

```
FDynamicAabbTree & Chaos::SpatialPartition::FDynamicAabbTree::operator =(FDynamicAabbTree &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419059"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 39 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418866)

Комментарий исходника

```
Inserts an object with the given aabb. The aabb will be expanded by the PaddingFactor of the config.
```

<a id="sym-1419060"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 41 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FAABB3 & ExpandedAabb,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418867)

Комментарий исходника

```
Inserts an object with the given aabb and expanded aabb. The expanded aabb is used to determine the true node size.
```

<a id="sym-1419061"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 43 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::Update(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418868)

Комментарий исходника

```
Updates an object in the tree, possibly performing a rebalance.
```

<a id="sym-1419062"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 46 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FAABB3 & ExpandedAabb,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418869)

Комментарий исходника

```
Updates an object in the tree. If the given aabb is contained within the old aabb, no work will be done.
Otherwise rebalancing will happen using the expanded aabb.
```

<a id="sym-1419063"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 47 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::Remove(FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418870)

<a id="sym-1419064"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::CheckNeedsUpdate

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 50 · prototype

```
bool Chaos::SpatialPartition::FDynamicAabbTree::CheckNeedsUpdate(const FAABB3 & Aabb,const FSpatialHandle & InHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418871)

Комментарий исходника

```
Checks if an update is needed. An update is needed if the handle's node does not fully contains the given aabb.
```

<a id="sym-1419065"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 52 · prototype

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Overlap(FOverlapQueryRuntimeData & QueryData,FOverlapVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418872)

<a id="sym-1419066"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 53 · prototype

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Raycast(FRaycastQueryRuntimeData & QueryData,FRaycastVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418874)

<a id="sym-1419067"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 54 · prototype

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Sweep(FSweepQueryRuntimeData & QueryData,FSweepVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418876)

<a id="sym-1419068"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 55 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery(FSelfQueryVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418878)

<a id="sym-1419069"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Dump

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 57 · prototype

```
UE_INTERNAL void Chaos::SpatialPartition::FDynamicAabbTree::Dump(TArray<FAabbTreeNode> & OutData,int32 & OutRootIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1419070"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Expand

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 60 · prototype

```
FAABB3 Chaos::SpatialPartition::FDynamicAabbTree::Expand(const FAABB3 & Aabb) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418880)

<a id="sym-1419071"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::InsertLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 61 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::InsertLeaf(int32 LeafIndex,bool bDoRotation)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418881)

<a id="sym-1419072"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::RemoveLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 62 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::RemoveLeaf(int32 LeafIndex,bool bDoRotation)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418882)

<a id="sym-1419073"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 64 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery(FSelfQueryVisitor & Visitor,const int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418883)

<a id="sym-1419074"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/DynamicAabbTree.h, строка 65 · prototype

```
void Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery(FSelfQueryVisitor & Visitor,const int32 NodeIndex0,const int32 NodeIndex1) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418884)

<a id="sym-1419075"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 18 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabb::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418885)

<a id="sym-1419076"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 19 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabb::Update(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418886)

<a id="sym-1419077"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 20 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabb::Remove(FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418887)

<a id="sym-1419078"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 22 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::Overlap(FOverlapQueryRuntimeData & QueryData,FOverlapVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418888)

<a id="sym-1419079"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 23 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::Raycast(FRaycastQueryRuntimeData & QueryData,FRaycastVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418889)

<a id="sym-1419080"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 24 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::Sweep(FSweepQueryRuntimeData & QueryData,FSweepVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418890)

<a id="sym-1419081"></a>

## Chaos::SpatialPartition::FNSquaredAabb::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 25 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabb::SelfQuery(FSelfQueryVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418891)

<a id="sym-1419082"></a>

## Chaos::SpatialPartition::FNSquaredAabb::AllocateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 35 · prototype

```
int32 Chaos::SpatialPartition::FNSquaredAabb::AllocateEntry()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418896)

<a id="sym-1419083"></a>

## Chaos::SpatialPartition::FNSquaredAabb::DeallocateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 36 · prototype

```
void Chaos::SpatialPartition::FNSquaredAabb::DeallocateEntry(int32 Index)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418897)

<a id="sym-1419084"></a>

## Chaos::SpatialPartition::FNSquaredAabb::QueryImpl

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 39 · prototype

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::QueryImpl(QueryDataType & QueryData,VisitorType & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418892)

<a id="sym-1419085"></a>

## Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 40 · prototype

```
bool Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry(const FEntry & Entry,const FOverlapQueryRuntimeData & QueryData) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418893)

<a id="sym-1419086"></a>

## Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 41 · prototype

```
bool Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry(const FEntry & Entry,const FRaycastQueryRuntimeData & QueryData) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418894)

<a id="sym-1419087"></a>

## Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/NSquaredAabb.h, строка 42 · prototype

```
bool Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry(const FEntry & Entry,const FSweepQueryRuntimeData & QueryData) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418895)

<a id="sym-1419088"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 41 · prototype

```
Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418898)

<a id="sym-1419089"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 42 · prototype

```
Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext(const FStaticAabbTree * OwningTree,AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer && TimeSlicer)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418899)

<a id="sym-1419090"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 44 · prototype

```
ERebuildStatus Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::Run()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418900)

<a id="sym-1419091"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 53 · prototype

```
Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418901)

<a id="sym-1419092"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 54 · prototype

```
Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree(const FConfig & Config)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418902)

<a id="sym-1419093"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 55 · prototype

```
Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree(const FStaticAabbTree &)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419094"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 56 · prototype

```
Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree(FStaticAabbTree &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419095"></a>

## Chaos::SpatialPartition::FStaticAabbTree::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 58 · prototype

```
FStaticAabbTree & Chaos::SpatialPartition::FStaticAabbTree::operator =(const FStaticAabbTree &)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419096"></a>

## Chaos::SpatialPartition::FStaticAabbTree::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 59 · prototype

```
FStaticAabbTree & Chaos::SpatialPartition::FStaticAabbTree::operator =(FStaticAabbTree &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419097"></a>

## Chaos::SpatialPartition::FStaticAabbTree::InsertDeferred

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 62 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::InsertDeferred(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & OutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418903)

Комментарий исходника

```
Inserts an object such that it will be included the next time the tree is built. This object will not be returned in any queries.
```

<a id="sym-1419098"></a>

## Chaos::SpatialPartition::FStaticAabbTree::UpdateIfWithinLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 65 · prototype

```
bool Chaos::SpatialPartition::FStaticAabbTree::UpdateIfWithinLeaf(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418904)

Комментарий исходника

```
Updates only if the object stays within the old leaf node.
```

<a id="sym-1419099"></a>

## Chaos::SpatialPartition::FStaticAabbTree::UpdateDeferred

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 68 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::UpdateDeferred(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418905)

Комментарий исходника

```
Updates the object such that its new aabb will be reflected in the next build.
Any changes to the user data will be immediate, however changes to the aabb will be deferred.
```

<a id="sym-1419100"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RemoveMinimal

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 73 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::RemoveMinimal(FSpatialHandle & InOutHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418906)

Комментарий исходника

```
Does the minimal work to remove an entry so it won't be returned from any queries.
This will not shrink any aabbs or remove empty nodes.
The quality of the tree will deteriorate over time if it is not periodically rebuilt.
```

<a id="sym-1419101"></a>

## Chaos::SpatialPartition::FStaticAabbTree::BeginRebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 75 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::BeginRebuild(FRebuildContext & Context) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418907)

<a id="sym-1419102"></a>

## Chaos::SpatialPartition::FStaticAabbTree::CommitRebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 80 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::CommitRebuild(FRebuildContext & Context)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418908)

Комментарий исходника

```
Commits the result of a tree rebuild. The context must be from this same tree.
The only change guaranteed to be observed correctly during a rebuild is a remove.
Insert and Update will typically be treated like a deferred operation, but some combined operations (e.g. remove + insert) will be caught in an in-between state.
A subsequent rebuild is necessary to pickup inserts/updates.
```

<a id="sym-1419103"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 82 · prototype

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Overlap(FOverlapQueryRuntimeData & QueryData,FOverlapVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418909)

<a id="sym-1419104"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 83 · prototype

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Raycast(FRaycastQueryRuntimeData & QueryData,FRaycastVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418911)

<a id="sym-1419105"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 84 · prototype

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Sweep(FSweepQueryRuntimeData & QueryData,FSweepVisitor & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418913)

<a id="sym-1419106"></a>

## Chaos::SpatialPartition::FStaticAabbTree::ComputeStats

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 97 · prototype

```
UE_INTERNAL FStats Chaos::SpatialPartition::FStaticAabbTree::ComputeStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1419107"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Dump

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 100 · prototype

```
UE_INTERNAL void Chaos::SpatialPartition::FStaticAabbTree::Dump(TArray<FAabbTreeNode> & OutNodes,int32 & OutRootNodeIndex,TArray<FAabbTreeLeaf> & OutLeaves) const
```

Комментарий исходника

```
Returns the structure of the tree, mostly for tests. The leaf elements will have the user data in the Index field.
```

<a id="sym-1419108"></a>

## Chaos::SpatialPartition::FStaticAabbTree::AllocateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 110 · prototype

```
int32 Chaos::SpatialPartition::FStaticAabbTree::AllocateEntry()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418917)

<a id="sym-1419109"></a>

## Chaos::SpatialPartition::FStaticAabbTree::UpdateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 111 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::UpdateEntry(const int32 EntryIndex,const FUserDataType & UserData,const FAABB3 & Aabb)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418918)

<a id="sym-1419110"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FreeEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 112 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::FreeEntry(const int32 EntryIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418919)

<a id="sym-1419111"></a>

## Chaos::SpatialPartition::FStaticAabbTree::AllocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 113 · prototype

```
int32 Chaos::SpatialPartition::FStaticAabbTree::AllocateNode()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418920)

<a id="sym-1419112"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FreeNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 114 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::FreeNode(const int32 NodeIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418921)

<a id="sym-1419113"></a>

## Chaos::SpatialPartition::FStaticAabbTree::AllocateLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 115 · prototype

```
int32 Chaos::SpatialPartition::FStaticAabbTree::AllocateLeaf()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418922)

<a id="sym-1419114"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FreeLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 116 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::FreeLeaf(const int32 LeafIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418923)

<a id="sym-1419115"></a>

## Chaos::SpatialPartition::FStaticAabbTree::ComputeStats

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 118 · prototype

```
FStats Chaos::SpatialPartition::FStaticAabbTree::ComputeStats(const int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418924)

<a id="sym-1419116"></a>

## Chaos::SpatialPartition::FStaticAabbTree::GatherUsedElements

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 120 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::GatherUsedElements(TArray<FAabbTreeLeafElement> & Elements) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418925)

<a id="sym-1419117"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RecomputeElementLeafIndices

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 121 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::RecomputeElementLeafIndices()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418926)

<a id="sym-1419118"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RemoveEntryFromLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 123 · prototype

```
void Chaos::SpatialPartition::FStaticAabbTree::RemoveEntryFromLeaf(const int32 EntryIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418928)

<a id="sym-1419119"></a>

## Chaos::SpatialPartition::FStaticAabbTree::CastLeafCallback

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Library/StaticAabbTree.h, строка 126 · prototype

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::CastLeafCallback(const FAabbTreeNode & Node,QueryDataType & QueryData,VisitorType & Visitor) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418930)

<a id="sym-1419120"></a>

## Chaos::SpatialPartition::FQueryRuntimeData::FQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 32 · prototype

```
Chaos::SpatialPartition::FQueryRuntimeData::FQueryRuntimeData()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419121"></a>

## Chaos::SpatialPartition::FQueryRuntimeData::FQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 33 · prototype

```
Chaos::SpatialPartition::FQueryRuntimeData::FQueryRuntimeData(const FVec3 & Dir,const FReal Length)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418933)

<a id="sym-1419122"></a>

## Chaos::SpatialPartition::FQueryRuntimeData::SetLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 35 · prototype

```
void Chaos::SpatialPartition::FQueryRuntimeData::SetLength(const FReal Length)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418934)

<a id="sym-1419123"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 47 · prototype

```
Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData(const FOverlapQueryData & InputData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418935)

<a id="sym-1419124"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 48 · prototype

```
Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData(const FAABB3 & Aabb)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418936)

<a id="sym-1419125"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 50 · prototype

```
Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData(const FOverlapQueryRuntimeData &)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419126"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 51 · prototype

```
Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData(FOverlapQueryRuntimeData &&)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419127"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 52 · prototype

```
FOverlapQueryRuntimeData & Chaos::SpatialPartition::FOverlapQueryRuntimeData::operator =(const FOverlapQueryRuntimeData &)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419128"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 53 · prototype

```
FOverlapQueryRuntimeData & Chaos::SpatialPartition::FOverlapQueryRuntimeData::operator =(FOverlapQueryRuntimeData &&)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419129"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::GetInputData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 55 · prototype

```
const FOverlapQueryData & Chaos::SpatialPartition::FOverlapQueryRuntimeData::GetInputData() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418937)

<a id="sym-1419130"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 57 · prototype

```
bool Chaos::SpatialPartition::FOverlapQueryRuntimeData::Test(const FAABB3 & Aabb) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418938)

<a id="sym-1419131"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 65 · prototype

```
Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData(const FRaycastQueryData & InputData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418939)

<a id="sym-1419132"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 67 · prototype

```
Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData(const FRaycastQueryRuntimeData &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419133"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 68 · prototype

```
Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData(FRaycastQueryRuntimeData &&)
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419134"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 69 · prototype

```
FRaycastQueryRuntimeData & Chaos::SpatialPartition::FRaycastQueryRuntimeData::operator =(const FRaycastQueryRuntimeData &)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419135"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 70 · prototype

```
FRaycastQueryRuntimeData & Chaos::SpatialPartition::FRaycastQueryRuntimeData::operator =(FRaycastQueryRuntimeData &&)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419136"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetInputData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 72 · prototype

```
const FRaycastQueryData & Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetInputData() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418940)

<a id="sym-1419137"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 73 · prototype

```
FReal Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetCurrentLength() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418941)

<a id="sym-1419138"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::SetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 74 · prototype

```
void Chaos::SpatialPartition::FRaycastQueryRuntimeData::SetCurrentLength(const FReal InLength)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418942)

<a id="sym-1419139"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 76 · prototype

```
bool Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test(const FAABB3 & Aabb) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418943)

<a id="sym-1419140"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 77 · prototype

```
bool Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test(const FAABB3 & Aabb,FReal & OutTime) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418944)

<a id="sym-1419141"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 86 · prototype

```
Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData(const FSweepQueryData & InputData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418945)

<a id="sym-1419142"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 88 · prototype

```
Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData(const FSweepQueryRuntimeData &)
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419143"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 89 · prototype

```
Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData(FSweepQueryRuntimeData &&)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419144"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 90 · prototype

```
FSweepQueryRuntimeData & Chaos::SpatialPartition::FSweepQueryRuntimeData::operator =(const FSweepQueryRuntimeData &)
```

Явное объявление · строки 90–90

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419145"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 91 · prototype

```
FSweepQueryRuntimeData & Chaos::SpatialPartition::FSweepQueryRuntimeData::operator =(FSweepQueryRuntimeData &&)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419146"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::GetInputData

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 93 · prototype

```
const FSweepQueryData & Chaos::SpatialPartition::FSweepQueryRuntimeData::GetInputData() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418946)

<a id="sym-1419147"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::GetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 94 · prototype

```
FReal Chaos::SpatialPartition::FSweepQueryRuntimeData::GetCurrentLength() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418947)

<a id="sym-1419148"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::SetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 95 · prototype

```
void Chaos::SpatialPartition::FSweepQueryRuntimeData::SetCurrentLength(const FReal InLength)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418948)

<a id="sym-1419149"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 97 · prototype

```
bool Chaos::SpatialPartition::FSweepQueryRuntimeData::Test(const FAABB3 & Aabb) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418949)

<a id="sym-1419150"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/QueryData.h, строка 98 · prototype

```
bool Chaos::SpatialPartition::FSweepQueryRuntimeData::Test(const FAABB3 & Aabb,FReal & OutTime) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418950)

<a id="sym-1419151"></a>

## Chaos::SpatialPartition::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 30 · prototype

```
Chaos::SpatialPartition::ENUM_CLASS_FLAGS(ESpatialCategoryMask)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1419152"></a>

## Chaos::SpatialPartition::ToString

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 32 · prototype

```
FString Chaos::SpatialPartition::ToString(ESpatialCategory Category)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418951)

<a id="sym-1419153"></a>

## Chaos::SpatialPartition::ToString

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 33 · prototype

```
FString Chaos::SpatialPartition::ToString(ESpatialCategoryMask Mask)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418952)

<a id="sym-1419154"></a>

## Chaos::SpatialPartition::ToCategoryMask

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 34 · prototype

```
ESpatialCategoryMask Chaos::SpatialPartition::ToCategoryMask(const ESpatialCategory Category)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418953)

<a id="sym-1419155"></a>

## Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 40 · prototype

```
Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419156"></a>

## Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 41 · prototype

```
Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification(ESpatialCategory InCategory)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418954)

<a id="sym-1419157"></a>

## Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 42 · prototype

```
Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification(const FSpatialClassification &)
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419158"></a>

## Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 43 · prototype

```
Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification(FSpatialClassification &&)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419159"></a>

## Chaos::SpatialPartition::FSpatialClassification::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 45 · prototype

```
FSpatialClassification & Chaos::SpatialPartition::FSpatialClassification::operator =(const FSpatialClassification &)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419160"></a>

## Chaos::SpatialPartition::FSpatialClassification::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 46 · prototype

```
FSpatialClassification & Chaos::SpatialPartition::FSpatialClassification::operator =(FSpatialClassification &&)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419161"></a>

## Chaos::SpatialPartition::FSpatialClassification::GetCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 48 · prototype

```
ESpatialCategory Chaos::SpatialPartition::FSpatialClassification::GetCategory() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418955)

<a id="sym-1419162"></a>

## Chaos::SpatialPartition::FSpatialClassification::SetCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialClassification.h, строка 49 · prototype

```
void Chaos::SpatialPartition::FSpatialClassification::SetCategory(ESpatialCategory InCategory)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418956)

<a id="sym-1419163"></a>

## Chaos::SpatialPartition::FSpatialHandle::GetValue

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialHandle.h, строка 16 · prototype

```
UE_INTERNAL int64 Chaos::SpatialPartition::FSpatialHandle::GetValue() const
```

Комментарий исходника

```
Note: These methods should only be used by a spatial partition.
```

<a id="sym-1419164"></a>

## Chaos::SpatialPartition::FSpatialHandle::SetValue

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/SpatialHandle.h, строка 17 · prototype

```
UE_INTERNAL void Chaos::SpatialPartition::FSpatialHandle::SetValue(int64 InValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419165"></a>

## Chaos::SpatialPartition::FOverlapVisitor::FOverlapVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 18 · prototype

```
Chaos::SpatialPartition::FOverlapVisitor::FOverlapVisitor(FCallbackType Callback,void * CallbackData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418959)

<a id="sym-1419166"></a>

## Chaos::SpatialPartition::FOverlapVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 20 · prototype

```
EVisitResult Chaos::SpatialPartition::FOverlapVisitor::Visit(const FUserDataType & UserData,FOverlapQueryRuntimeData & QueryRuntimeData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418960)

<a id="sym-1419167"></a>

## Chaos::SpatialPartition::FRaycastVisitor::FRaycastVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 32 · prototype

```
Chaos::SpatialPartition::FRaycastVisitor::FRaycastVisitor(FCallbackType Callback,void * CallbackData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418961)

<a id="sym-1419168"></a>

## Chaos::SpatialPartition::FRaycastVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 34 · prototype

```
EVisitResult Chaos::SpatialPartition::FRaycastVisitor::Visit(const FUserDataType & UserData,FRaycastQueryRuntimeData & QueryRuntimeData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418962)

<a id="sym-1419169"></a>

## Chaos::SpatialPartition::FSweepVisitor::FSweepVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 46 · prototype

```
Chaos::SpatialPartition::FSweepVisitor::FSweepVisitor(FCallbackType Callback,void * CallbackData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418963)

<a id="sym-1419170"></a>

## Chaos::SpatialPartition::FSweepVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 48 · prototype

```
EVisitResult Chaos::SpatialPartition::FSweepVisitor::Visit(const FUserDataType & UserData,FSweepQueryRuntimeData & QueryRuntimeData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418964)

<a id="sym-1419171"></a>

## Chaos::SpatialPartition::FSelfQueryVisitor::FSelfQueryVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 60 · prototype

```
Chaos::SpatialPartition::FSelfQueryVisitor::FSelfQueryVisitor(FCallbackType Callback,void * CallbackData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418965)

<a id="sym-1419172"></a>

## Chaos::SpatialPartition::FSelfQueryVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 62 · prototype

```
void Chaos::SpatialPartition::FSelfQueryVisitor::Visit(const FUserDataType & UserData0,const FUserDataType & UserData1)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418966)

<a id="sym-1419173"></a>

## Chaos::SpatialPartition::TVisitorAdapter::TVisitorAdapter

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 74 · function

```
Chaos::SpatialPartition::TVisitorAdapter::TVisitorAdapter()
```

AST · строки 74–77

```
75 Инициализирует — : InternalVisitor(&Callback, this)
76 Пустое тело функции.
```

<a id="sym-1419174"></a>

## Chaos::SpatialPartition::TVisitorAdapter::operator InternalVisitorType&

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 80 · function

```
Chaos::SpatialPartition::TVisitorAdapter::operator InternalVisitorType&()
```

Границы Ctags · строки 80–83

```
82 Возвращает InternalVisitor
```

<a id="sym-1419175"></a>

## Chaos::SpatialPartition::TVisitorAdapter::Callback

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 85 · function

```
EVisitResult Chaos::SpatialPartition::TVisitorAdapter::Callback(void * CallbackData,const FUserDataType & UserData,QueryRuntimeDataType & QueryData)
```

AST · строки 85–89

```
87 Объявляет — SelfType* Self = static_cast<SelfType*>(CallbackData);
88 Возвращает Self->Visit(UserData, QueryData)
```

<a id="sym-1419176"></a>

## Chaos::SpatialPartition::TSelfQueryVisitorAdapter::TSelfQueryVisitorAdapter

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 107 · function

```
Chaos::SpatialPartition::TSelfQueryVisitorAdapter::TSelfQueryVisitorAdapter()
```

AST · строки 107–110

```
108 Инициализирует — : InternalVisitor(&Callback, this)
109 Пустое тело функции.
```

<a id="sym-1419177"></a>

## Chaos::SpatialPartition::TSelfQueryVisitorAdapter::operator FSelfQueryVisitor&

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 112 · function

```
Chaos::SpatialPartition::TSelfQueryVisitorAdapter::operator FSelfQueryVisitor&()
```

Границы Ctags · строки 112–115

```
114 Возвращает InternalVisitor
```

<a id="sym-1419178"></a>

## Chaos::SpatialPartition::TSelfQueryVisitorAdapter::Callback

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Visitors.h, строка 117 · function

```
void Chaos::SpatialPartition::TSelfQueryVisitorAdapter::Callback(void * CallbackData,const FUserDataType & UserData0,const FUserDataType & UserData1)
```

AST · строки 117–121

```
119 Объявляет — SelfType* Self = static_cast<SelfType*>(CallbackData);
120 Вызывает Self->Visit(UserData0, UserData1)
```

<a id="sym-1419179"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 35 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419180"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 46 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419181"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 64 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419182"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 78 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419183"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 92 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419184"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 106 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419185"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 120 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419186"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 137 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419187"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 151 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419188"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 165 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419189"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 179 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419190"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 193 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419191"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 212 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419192"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 237 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419193"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 254 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419194"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 271 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419195"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 288 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419196"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 328 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(ActualNodes,Parent01,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419197"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 329 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ActualRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419198"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 342 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(ActualNodes,Parent01,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419199"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 344 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419200"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 357 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(ActualNodes,Parent01,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419201"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 359 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419202"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 374 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(ActualNodes,Parent01,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419203"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 375 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419204"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 389 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(ActualNodes,Parent01,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419205"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 390 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419206"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 409 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(ActualNodes,Parent23,true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419207"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 410 · prototype

```
Chaos::SpatialPartition::LowLevelTest::Compare(ExpectedNodes,ExpectedRoot,ActualNodes,ActualRoot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419208"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 515 · prototype

```
CHECK (0==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419209"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 516 · prototype

```
CHECK (0==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419210"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 519 · prototype

```
CHECK (1==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419211"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 520 · prototype

```
CHECK (1==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419212"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 523 · prototype

```
CHECK (2==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419213"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 524 · prototype

```
CHECK (2==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419214"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 527 · prototype

```
CHECK (3==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419215"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 528 · prototype

```
CHECK (3==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419216"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 537 · prototype

```
CHECK (3==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419217"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 538 · prototype

```
CHECK (3==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419218"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 555 · prototype

```
CHECK (0==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419219"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 556 · prototype

```
CHECK (0==) Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes,RootIndex,TestAabb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419220"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildNodeList

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithmTests.cpp, строка 705 · prototype

```
Chaos::SpatialPartition::LowLevelTest::BuildNodeList(Nodes,Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419221"></a>

## Chaos::SpatialPartition::LowLevelTest::CheckArraySplit

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 14 · function

```
void Chaos::SpatialPartition::LowLevelTest::CheckArraySplit(const TArray<FTestObject> & Objects,const int32 SplitAxis,const int32 SplitIndex,const FReal SplitValue)
```

AST · строки 14–24

```
16 Цикл — for (int32 I = 0; I < SplitIndex; ++I)
18   Вызывает CHECK(Objects[I].GetCenter()[SplitAxis] < SplitValue)
20 Цикл — for (int32 I = SplitIndex; I < Objects.Num(); ++I)
22   Вызывает CHECK(Objects[I].GetCenter()[SplitAxis] >= SplitValue)
```

<a id="sym-1419222"></a>

## Chaos::SpatialPartition::LowLevelTest::CheckObjectOrdering

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 29 · function

```
void Chaos::SpatialPartition::LowLevelTest::CheckObjectOrdering(const TArray<FTestObject> & Objects,const TArray<bool> & ExpectedLessThanValues,const int32 PivotIndex)
```

AST · строки 29–47

```
31 Вызывает check(Objects.Num() == ExpectedLessThanValues.Num())
34 Объявляет — TArray<int32> InputToOutputIndices;
35 Вызывает InputToOutputIndices.SetNum(Objects.Num())
36 Цикл — for (int32 I = 0; I < Objects.Num(); ++I)
38   Вызывает REQUIRE(InputToOutputIndices.IsValidIndex(Objects[I].UserData))
39   Записывает в InputToOutputIndices[Objects[I].UserData] значение I
43 Цикл — for (int32 I = 0; I < ExpectedLessThanValues.Num(); ++I)
45   Вызывает CHECK((InputToOutputIndices[I] < PivotIndex) == ExpectedLessThanValues[I])
```

<a id="sym-1419223"></a>

## Chaos::SpatialPartition::LowLevelTest::SetNum

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 59 · prototype

```
Bins. Chaos::SpatialPartition::LowLevelTest::SetNum(BinCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419224"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 65 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin(Aabb,Axis,BinsLowerBound,BinBoundsInvSize,Bins,ResultBinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419225"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 73 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin(Aabb,Axis,BinsLowerBound,BinBoundsInvSize,Bins,ResultBinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419226"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 83 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin(Aabb,Axis,BinsLowerBound,BinBoundsInvSize,Bins,ResultBinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419227"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 93 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin(Aabb,Axis,BinsLowerBound,BinBoundsInvSize,Bins,ResultBinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419228"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 103 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeBin(Aabb,Axis,BinsLowerBound,BinBoundsInvSize,Bins,ResultBinIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419229"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 120 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419230"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 125 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419231"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 126 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419232"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 141 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(1), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419233"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 142 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419234"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 143 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-1), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419235"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 144 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-1), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419236"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 145 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419237"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 146 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(1), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419238"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 147 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419239"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 172 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419240"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 173 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419241"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 174 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419242"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 175 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419243"></a>

## Chaos::SpatialPartition::LowLevelTest::__anon8dff5a260102

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 199 · function

```
Chaos::SpatialPartition::LowLevelTest::__anon8dff5a260102(const TArray<FTestObject>& Objects, const FReal BinSize, TArray<int32>& Bins)
```

Лямбда AST · строки 199–204

```
198 Захват лямбды — []
200 Перебор — for (const FTestObject& Obj : Objects)
202   Вызывает Bins.Add((int32)(Obj.GetCenter()[0] / BinSize))
```

<a id="sym-1419244"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 208 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419245"></a>

## Chaos::SpatialPartition::LowLevelTest::BinsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 209 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinsView(Bins)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419246"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 214 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419247"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 216 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419248"></a>

## Chaos::SpatialPartition::LowLevelTest::BinsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 217 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinsView(Bins)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419249"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 232 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(2.5), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419250"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 233 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419251"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 234 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-3.5), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419252"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 235 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-2.5), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419253"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 236 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3::Zero(), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419254"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 237 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(3.5), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419255"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 239 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419256"></a>

## Chaos::SpatialPartition::LowLevelTest::BinsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 240 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinsView(Bins)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419257"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 272 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(0), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419258"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 273 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(1), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419259"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 274 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(1.9), Extents) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419260"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 276 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419261"></a>

## Chaos::SpatialPartition::LowLevelTest::BinsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 277 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinsView(Bins)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419262"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 307 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419263"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeSplitPlaneWithSpatialMedianHeuristic

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 308 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeSplitPlaneWithSpatialMedianHeuristic(View,SplitAxis,SplitPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419264"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 330 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419265"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeSplitPlaneWithSpatialMedianHeuristic

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 331 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeSplitPlaneWithSpatialMedianHeuristic(View,SplitAxis,SplitPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419266"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 344 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-5, 0, 0), AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419267"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 345 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(5, 0, 0), AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419268"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 346 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(0, -5, 0), AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419269"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 347 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(0, 5, 0), AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419270"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 348 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(0, 0, -5), AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419271"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 349 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(0, 0, 5), AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419272"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 359 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(Center, AabbSize) })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419273"></a>

## Chaos::SpatialPartition::LowLevelTest::View

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 363 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::View(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419274"></a>

## Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeSplitPlaneWithMedianVarianceHeuristic

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 364 · prototype

```
Chaos::SpatialPartition::LowLevelTest::AabbTreeAlgorithm::ComputeSplitPlaneWithMedianVarianceHeuristic(View,SplitAxis,SplitPosition)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419275"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 381 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-5, 0, 0), FVec3(1)), .UserData = 0 })
```

Комментарий исходника

```
Setup objects that are furthest spread on the x-axis. The objects are somewhat evenly spaced, so a SA heuristic should produce an even split.
```

<a id="sym-1419276"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 382 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(5, 0, 0), FVec3(1)), .UserData = 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419277"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 383 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(3, 1, 0), FVec3(1)), .UserData = 2 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419278"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 384 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-3, -1, 0), FVec3(1)), .UserData = 3 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419279"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 385 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-1, 0, 1), FVec3(1)), .UserData = 4 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419280"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 386 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(1, 0, -1), FVec3(1)), .UserData = 5 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419281"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 390 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419282"></a>

## Chaos::SpatialPartition::LowLevelTest::BinIndicesView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 391 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinIndicesView(BinIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419283"></a>

## Chaos::SpatialPartition::LowLevelTest::CheckObjectOrdering

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 395 · prototype

```
Chaos::SpatialPartition::LowLevelTest::CheckObjectOrdering(Objects,ExpectedOrders,SplitIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419284"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 400 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-5, 0, 0), FVec3(1)), .UserData = 0 })
```

Комментарий исходника

```
Setup objects 0 and 4 to be really close together, such that we end up with [0, 4], [1, 2, 3, 5] as the splits.
```

<a id="sym-1419285"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 401 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(5, -1, 0), FVec3(1)), .UserData = 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419286"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 402 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(2, 1, -1), FVec3(1)), .UserData = 2 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419287"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 403 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(4, 0, 0), FVec3(1)), .UserData = 3 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419288"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 404 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(-5, 1, 0), FVec3(1)), .UserData = 4 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419289"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 405 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(3, 0, 1), FVec3(1)), .UserData = 5 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419290"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 409 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419291"></a>

## Chaos::SpatialPartition::LowLevelTest::BinIndicesView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 410 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinIndicesView(BinIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419292"></a>

## Chaos::SpatialPartition::LowLevelTest::CheckObjectOrdering

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 414 · prototype

```
Chaos::SpatialPartition::LowLevelTest::CheckObjectOrdering(Objects,ExpectedOrders,SplitIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419293"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 424 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(4, 2, 0), FVec3(1)), .UserData = 0 })
```

Комментарий исходника

```
Setup boxes:
03
4
152
With a bin count of 3, this must choose between [1524,03] and [15,2403] and will choose the first.
With a bin count of 6 this can now build an even split which will generate [152, 403]
```

<a id="sym-1419294"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 425 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(0, 0, 0), FVec3(1)), .UserData = 1 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419295"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 426 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(2, 0, 0), FVec3(1)), .UserData = 2 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419296"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 427 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(5, 2, 0), FVec3(1)), .UserData = 3 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419297"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 428 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(3, 1, 0), FVec3(1)), .UserData = 4 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419298"></a>

## Chaos::SpatialPartition::LowLevelTest::Add

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 429 · prototype

```
Objects. Chaos::SpatialPartition::LowLevelTest::Add(FTestObject{ .Aabb = BuildAabbCenterExtents(FVec3(1, 0, 0), FVec3(1)), .UserData = 5 })
```

Реализация для этой записи пока не установлена.

<a id="sym-1419299"></a>

## Chaos::SpatialPartition::LowLevelTest::ObjectsView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 431 · prototype

```
TArrayView<const FTestObject> Chaos::SpatialPartition::LowLevelTest::ObjectsView(Objects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419300"></a>

## Chaos::SpatialPartition::LowLevelTest::BinIndicesView

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithmsTests.cpp, строка 432 · prototype

```
TArrayView<int32> Chaos::SpatialPartition::LowLevelTest::BinIndicesView(BinIndices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419301"></a>

## Chaos::SpatialPartition::LowLevelTest::IsValidNodeIndex

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/AabbTreeTestHelpers.h, строка 16 · function

```
bool Chaos::SpatialPartition::LowLevelTest::IsValidNodeIndex(int32 NodeIndex)
```

Результат определяет оператор != для левого операнда NodeIndex и правого операнда INDEX_NONE.

AST · строки 16–19

```
18 Возвращает NodeIndex != INDEX_NONE
```

<a id="sym-1419302"></a>

## Chaos::SpatialPartition::LowLevelTest::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/AabbTreeTestHelpers.h, строка 21 · function

```
void Chaos::SpatialPartition::LowLevelTest::Compare(const TArray<FAabbTreeNode> & ExpectedNodes,const int32 ExpectedIndex,const TArray<FAabbTreeNode> & ActualNodes,const int32 ActualIndex)
```

AST · строки 21–40

```
23 Объявляет — const FAabbTreeNode& ExpectedNode = ExpectedNodes[ExpectedIndex];
24 Объявляет — const FAabbTreeNode& ActualNode = ActualNodes[ActualIndex];
26 Вызывает CHECK(ExpectedNode.UserData == ActualNode.UserData)
27 Вызывает CHECK_THAT(ExpectedNode.Aabb, Catch::Equal(ActualNode.Aabb))
29 Вызывает CHECK(IsValidNodeIndex(ExpectedNode.Left) == IsValidNodeIndex(ActualNode.Left))
30 Если (IsValidNodeIndex(ExpectedNode.Left) && IsValidNodeIndex(ActualNode.Left))
32   Вызывает Compare(ExpectedNodes, ExpectedNode.Left, ActualNodes, ActualNode.Left)
35 Вызывает CHECK(IsValidNodeIndex(ExpectedNode.Right) == IsValidNodeIndex(ActualNode.Right))
36 Если (IsValidNodeIndex(ExpectedNode.Right) && IsValidNodeIndex(ActualNode.Right))
38   Вызывает Compare(ExpectedNodes, ExpectedNode.Right, ActualNodes, ActualNode.Right)
```

<a id="sym-1419303"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildNodeList

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/AabbTreeTestHelpers.h, строка 42 · function

```
void Chaos::SpatialPartition::LowLevelTest::BuildNodeList(TArray<FAabbTreeNode> & Nodes,const int32 CountX=1,const int32 CountY=1,const int32 CountZ=1,const FVec3 & Spacing=FVec3 (1),const FVec3 & AabbSize=FVec3 (1))
```

AST · строки 42–63

```
44 Объявляет — const FVec3 ScaleFactors = AabbSize + Spacing;
45 Вызывает Nodes.SetNum(CountX * CountY * CountZ)
46 Цикл — for (int32 Z = 0; Z < CountZ; ++Z)
48   Цикл — for (int32 Y = 0; Y < CountY; ++Y)
50     Цикл — for (int32 X = 0; X < CountX; ++X)
52       Объявляет — const int32 I = GetIndex(X, Y, Z, CountX, CountY, CountZ);
54       Объявляет — const FVec3 Min = FVec3(X, Y, Z) * ScaleFactors;
55       Записывает в Nodes[I].Aabb значение FAABB3(Min, Min + AabbSize)
56       Записывает в Nodes[I].UserData значение I
57       Ветка препроцессора — #ifdef UE_ENABLE_CHAOS_AABBTREE_VISUALIZER
58         Записывает в Nodes[I].DebugNodeList значение &Nodes
```

<a id="sym-1419304"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildAndAppendNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/AabbTreeTestHelpers.h, строка 67 · function

```
int32 Chaos::SpatialPartition::LowLevelTest::BuildAndAppendNode(TArray<FAabbTreeNode> & Nodes,const int32 LeftIndex,const int32 RightIndex)
```

AST · строки 67–83

```
69 Объявляет — const int32 ParentIndex = Nodes.Emplace();
71 Объявляет — FAabbTreeNode& LeftNode = Nodes[LeftIndex];
72 Объявляет — FAabbTreeNode& RightNode = Nodes[RightIndex];
73 Объявляет — FAabbTreeNode& ParentNode = Nodes[ParentIndex];
74 Записывает в ParentNode.Left значение LeftIndex
75 Записывает в ParentNode.Right значение RightIndex
76 Записывает в ParentNode.Aabb значение AabbTreeAlgorithm::Union(RightNode.Aabb, LeftNode.Aabb)
77 Записывает в LeftNode.Parent значение ParentIndex
78 Записывает в RightNode.Parent значение ParentIndex
79 Ветка препроцессора — #ifdef UE_ENABLE_CHAOS_AABBTREE_VISUALIZER
80   Записывает в ParentNode.DebugNodeList значение &Nodes
82 Возвращает ParentIndex
```

<a id="sym-1419305"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildSimpleTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/AabbTreeTestHelpers.h, строка 85 · function

```
int32 Chaos::SpatialPartition::LowLevelTest::BuildSimpleTree(TArray<FAabbTreeNode> & Nodes)
```

AST · строки 85–116

```
87 Если (Nodes.IsEmpty())
89   Возвращает INDEX_NONE
93 Объявляет — TArray<int32> NodeIndices;
94 Цикл — for (int32 I = 0; I < Nodes.Num(); ++I)
96   Вызывает NodeIndices.Add(I)
100 Цикл с условием — while (NodeIndices.Num() != 1)
102   Объявляет — TArray<int32> NewNodeIndices;
103   Цикл — for (int32 I = 1; I < NodeIndices.Num(); I += 2)
105     Объявляет — int32 NewNodeIndex = BuildAndAppendNode(Nodes, NodeIndices[I - 1], NodeIndices[I]);
106     Вызывает NewNodeIndices.Add(NewNodeIndex)
109   Если (NodeIndices.Num() % 2 == 1)
111     Вызывает NewNodeIndices.Add(NodeIndices.Last())
113   Записывает в NodeIndices значение NewNodeIndices
115 Возвращает Nodes.Num() - 1
```

<a id="sym-1419306"></a>

## Catch::FVectorEqualityMatcher::FVectorEqualityMatcher

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 19 · function

```
Catch::FVectorEqualityMatcher::FVectorEqualityMatcher(const FVector & InTarget,const T InEpsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 19–23

```
20 Инициализирует — : Target(InTarget) , Epsilon(InEpsilon)
22 Пустое тело функции.
```

<a id="sym-1419307"></a>

## Catch::FVectorEqualityMatcher::match

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 26 · function

```
bool Catch::FVectorEqualityMatcher::match(const FVector & ToCompare) const
```

Возвращает результат FVector::PointsAreNear с аргументами ToCompare, Target, Epsilon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FVector::PointsAreNear(ToCompare, Target, Epsilon)
```

<a id="sym-1419308"></a>

## Catch::FVectorEqualityMatcher::describe

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 35 · function

```
std::string Catch::FVectorEqualityMatcher::describe() const
```

AST · строки 35–40

```
37 Объявляет — std::ostringstream Stream;
38 Операция — Stream << "is equal to (" << Catch::StringMaker<FVector>::convert(Target) << ") with epsilon " << Epsilon
39 Возвращает Stream.str()
```

<a id="sym-1419309"></a>

## Catch::ApproxEq

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 44 · function

```
FVectorEqualityMatcher<T,D> Catch::ApproxEq(const Chaos::TVector<T,D> & Target,const T Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 44–47

```
46 Возвращает FVectorEqualityMatcher<T, D>(Target, Epsilon)
```

<a id="sym-1419310"></a>

## Catch::TAABBEqualityMatcher::TAABBEqualityMatcher

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 57 · function

```
Catch::TAABBEqualityMatcher::TAABBEqualityMatcher(const FAABB & InTarget,const T InEpsilon=static_cast<T> (UE_KINDA_SMALL_NUMBER))
```

AST · строки 57–61

```
58 Инициализирует — : Target(InTarget) , Epsilon(InEpsilon)
60 Пустое тело функции.
```

<a id="sym-1419311"></a>

## Catch::TAABBEqualityMatcher::match

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 64 · function

```
bool Catch::TAABBEqualityMatcher::match(const FAABB & ToCompare) const
```

AST · строки 64–71

```
66 Если (Epsilon == 0)
68   Возвращает ToCompare.Min() == Target.Min() && ToCompare.Max() == Target.Max()
70 Возвращает FVector::PointsAreNear(ToCompare.Min(), Target.Min(), Epsilon) && FVector::PointsAreNear(ToCompare.Max(), Target.Max(), Epsilon)
```

<a id="sym-1419312"></a>

## Catch::TAABBEqualityMatcher::describe

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 77 · function

```
std::string Catch::TAABBEqualityMatcher::describe() const
```

AST · строки 77–82

```
79 Объявляет — std::ostringstream Stream;
80 Операция — Stream << "is equal to (" << Catch::StringMaker<FAABB>::convert(Target) << ") with epsilon " << Epsilon
81 Возвращает Stream.str()
```

<a id="sym-1419313"></a>

## Catch::Equal

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 86 · function

```
TAABBEqualityMatcher<T,D> Catch::Equal(const Chaos::TAABB<T,D> & Target)
```

AST · строки 86–89

```
88 Возвращает TAABBEqualityMatcher<T, D>(Target, 0)
```

<a id="sym-1419314"></a>

## Catch::ApproxEq

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/Matchers.h, строка 92 · function

```
TAABBEqualityMatcher<T,D> Catch::ApproxEq(const Chaos::TAABB<T,D> & Target,const T Epsilon=static_cast<T> (UE_KINDA_SMALL_NUMBER))
```

AST · строки 92–95

```
94 Возвращает TAABBEqualityMatcher<T, D>(Target, Epsilon)
```

<a id="sym-1419315"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 18 · function

```
std::string Catch::StringMaker::convert(Chaos::FRotation3 const & Value)
```

AST · строки 18–18

```
18 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-1419316"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 24 · function

```
std::string Catch::StringMaker::convert(Chaos::FRotation3f const & Value)
```

AST · строки 24–24

```
24 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-1419317"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 30 · function

```
std::string Catch::StringMaker::convert(Chaos::FVec3 const & Value)
```

AST · строки 30–30

```
30 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-1419318"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 36 · function

```
std::string Catch::StringMaker::convert(Chaos::FVec3f const & Value)
```

AST · строки 36–36

```
36 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-1419319"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 42 · function

```
std::string Catch::StringMaker::convert(FVector3d const & Value)
```

AST · строки 42–42

```
42 Возвращает StringMaker<Chaos::FVec3>::convert(Chaos::FVec3(Value))
```

<a id="sym-1419320"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 48 · function

```
std::string Catch::StringMaker::convert(FVector3f const & Value)
```

AST · строки 48–48

```
48 Возвращает StringMaker<Chaos::FVec3f>::convert(Chaos::FVec3f(Value))
```

<a id="sym-1419321"></a>

## Catch::StringMaker::convert

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/StringMakers.h, строка 54 · function

```
std::string Catch::StringMaker::convert(Chaos::TAABB<T,d> const & Value)
```

AST · строки 54–54

```
54 Возвращает StringMaker<FString>::convert(Value.ToString())
```

<a id="sym-1419322"></a>

## Chaos::SpatialPartition::LowLevelTest::FTestObject::GetCenter

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/TestObject.h, строка 17 · function

```
FVec3 Chaos::SpatialPartition::LowLevelTest::FTestObject::GetCenter() const
```

Возвращает результат Aabb.Center без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает Aabb.Center()
```

<a id="sym-1419323"></a>

## Chaos::SpatialPartition::LowLevelTest::FTestObject::GetAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/TestObject.h, строка 18 · function

```
const FAABB3 & Chaos::SpatialPartition::LowLevelTest::FTestObject::GetAabb() const
```

Границы Ctags · строки 18–18

```
18 Возвращает Aabb
```

<a id="sym-1419324"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildAabbMinExtents

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/TestObject.h, строка 26 · function

```
FAABB3 Chaos::SpatialPartition::LowLevelTest::BuildAabbMinExtents(const FVec3 & Min,const FVec3 & Extents)
```

Возвращает результат FAABB3 с аргументами Min, Min + Extents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FAABB3(Min, Min + Extents)
```

<a id="sym-1419325"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildAabbCenterExtents

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/TestObject.h, строка 31 · function

```
FAABB3 Chaos::SpatialPartition::LowLevelTest::BuildAabbCenterExtents(const FVec3 & Center,const FVec3 & Extents)
```

AST · строки 31–36

```
33 Объявляет — const FVec3 Min = Center - Extents * 0.5f;
34 Объявляет — const FVec3 Max = Center + Extents * 0.5f;
35 Возвращает FAABB3(Min, Max)
```

<a id="sym-1419326"></a>

## Chaos::SpatialPartition::LowLevelTest::GetIndex

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/TestObject.h, строка 39 · function

```
int32 Chaos::SpatialPartition::LowLevelTest::GetIndex(const int32 X,const int32 Y,const int32 Z,const int32 CountX,const int32 CountY,const int32)
```

AST · строки 39–43

```
41 Объявляет — const int32 Index = X + Y * CountX + Z * (CountX * CountY);
42 Возвращает Index
```

<a id="sym-1419327"></a>

## Chaos::SpatialPartition::LowLevelTest::BuildObjectList

Source/Runtime/Experimental/ChaosSpatialPartitions/Tests/ChaosSpatialPartitions/TestHarness/TestObject.h, строка 45 · function

```
void Chaos::SpatialPartition::LowLevelTest::BuildObjectList(TArray<FTestObject> & Objects,const int32 CountX=1,const int32 CountY=1,const int32 CountZ=1,const FVec3 & Spacing=FVec3 (1),const FVec3 & AabbSize=FVec3 (1))
```

AST · строки 45–63

```
47 Объявляет — const FVec3 ScaleFactors = AabbSize + Spacing;
48 Вызывает Objects.SetNum(CountX * CountY * CountZ)
49 Цикл — for (int32 Z = 0; Z < CountZ; ++Z)
51   Цикл — for (int32 Y = 0; Y < CountY; ++Y)
53     Цикл — for (int32 X = 0; X < CountX; ++X)
55       Объявляет — const int32 I = GetIndex(X, Y, Z, CountX, CountY, CountZ);
57       Объявляет — const FVec3 Min = FVec3(X, Y, Z) * ScaleFactors;
58       Записывает в Objects[I].Aabb значение FAABB3(Min, Min + AabbSize)
59       Записывает в Objects[I].UserData значение I
```

<a id="sym-1419328"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDDataModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FChaosVDDataModule,ChaosVDData)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1419329"></a>

## FChaosVDCustomUserDataHandle::GetTypeName

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 9 · function

```
FName FChaosVDCustomUserDataHandle::GetTypeName() const
```

AST · строки 9–18

```
11 Объявляет — const UStruct* Struct = DataStruct->GetStruct();
12 Если (ensure(Struct != nullptr))
14   Возвращает Struct->GetFName()
17 Возвращает NAME_Name
```

<a id="sym-1419330"></a>

## FChaosVDCustomFrameData::AddData

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 20 · function

```
void FChaosVDCustomFrameData::AddData(const FChaosVDCustomUserDataHandle & InData)
```

AST · строки 20–23

```
22 Вызывает CustomDataHandlesByType.Add(InData.GetTypeName(), InData)
```

<a id="sym-1419331"></a>

## FChaosVDRecording::FChaosVDRecording

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 25 · function

```
FChaosVDRecording::FChaosVDRecording()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1419332"></a>

## FChaosVDRecording::GetAvailableGameFramesNumber

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 29 · function

```
int32 FChaosVDRecording::GetAvailableGameFramesNumber() const
```

AST · строки 29–34

```
31 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
33 Возвращает GetAvailableGameFramesNumber_AssumesLocked()
```

<a id="sym-1419333"></a>

## FChaosVDRecording::GetAvailableGameFramesNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 36 · function

```
int32 FChaosVDRecording::GetAvailableGameFramesNumber_AssumesLocked() const
```

Возвращает результат GameFrames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает GameFrames.Num()
```

<a id="sym-1419334"></a>

## FChaosVDRecording::GetAvailableSolverFramesNumber

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 41 · function

```
int32 FChaosVDRecording::GetAvailableSolverFramesNumber(const int32 SolverID) const
```

AST · строки 41–46

```
43 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
45 Возвращает GetAvailableSolverFramesNumber_AssumesLocked(SolverID)
```

<a id="sym-1419335"></a>

## FChaosVDRecording::GetAvailableSolverFramesNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 48 · function

```
int32 FChaosVDRecording::GetAvailableSolverFramesNumber_AssumesLocked(int32 SolverID) const
```

AST · строки 48–56

```
50 Если (const TArray<FChaosVDSolverFrameData>* SolverData = RecordedFramesDataPerSolver.Find(SolverID))
52   Возвращает SolverData->Num()
55 Возвращает INDEX_NONE
```

<a id="sym-1419336"></a>

## FChaosVDRecording::GetSolverFName

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 58 · function

```
FName FChaosVDRecording::GetSolverFName(int32 SolverID)
```

AST · строки 58–63

```
60 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
62 Возвращает GetSolverFName_AssumedLocked(SolverID)
```

<a id="sym-1419337"></a>

## FChaosVDRecording::GetSolverFName_AssumedLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 65 · function

```
FName FChaosVDRecording::GetSolverFName_AssumedLocked(int32 SolverID)
```

AST · строки 65–80

```
67 Объявляет — static FName DefaultName("Invalid");
71 Если (TArray<FChaosVDSolverFrameData>* SolverFramesData = RecordedFramesDataPerSolver.Find(SolverID))
73   Если (!SolverFramesData->IsEmpty())
75     Возвращает (*SolverFramesData)[0].DebugFName
79 Возвращает DefaultName
```

<a id="sym-1419338"></a>

## FChaosVDRecording::IsServerSolver_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 82 · function

```
bool FChaosVDRecording::IsServerSolver_AssumesLocked(int32 SolverID)
```

AST · строки 82–85

```
84 Возвращает GetSolverFName_AssumedLocked(SolverID).ToString().Contains(TEXT("Server"))
```

<a id="sym-1419339"></a>

## FChaosVDRecording::IsServerSolver

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 87 · function

```
bool FChaosVDRecording::IsServerSolver(int32 SolverID)
```

AST · строки 87–91

```
89 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
90 Возвращает IsServerSolver_AssumesLocked(SolverID)
```

<a id="sym-1419340"></a>

## FChaosVDRecording::GetSolverFrameData_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 93 · function

```
FChaosVDSolverFrameData * FChaosVDRecording::GetSolverFrameData_AssumesLocked(const int32 SolverID,const int32 FrameNumber,bool bKeyFrameOnly)
```

AST · строки 93–119

```
95 Если (TArray<FChaosVDSolverFrameData>* SolverFrames = RecordedFramesDataPerSolver.Find(SolverID))
98   Если (FChaosVDSolverFrameData* FoundFrame = SolverFrames->IsValidIndex(FrameNumber) ? &(*SolverFrames)[FrameNumber] : nullptr)
100     Если (!FoundFrame->bIsKeyFrame && bKeyFrameOnly)
102       Если (TMap<int32, FChaosVDSolverFrameData>* GenerateSolverFrameByNumber = GeneratedKeyFrameDataPerSolver.Find(SolverID))
104         Если (FChaosVDSolverFrameData* GeneratedKeyFrame = GenerateSolverFrameByNumber->Find(FrameNumber))
106           Возвращает GeneratedKeyFrame
109       Вызывает ensureMsgf(false, TEXT("Failed to find generated KeyFrame [%d] for Solver [%d]"), FrameNumber, SolverID)
111     Иначе
113       Возвращает FoundFrame
118 Возвращает nullptr
```

<a id="sym-1419341"></a>

## FChaosVDRecording::GetSolverFrameDataAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 121 · function

```
FChaosVDSolverFrameData * FChaosVDRecording::GetSolverFrameDataAtCycle_AssumesLocked(int32 SolverID,uint64 Cycle)
```

AST · строки 121–131

```
123 Если (TArray<FChaosVDSolverFrameData>* SolverFramesPtr = RecordedFramesDataPerSolver.Find(SolverID))
125   Объявляет — TArray<FChaosVDSolverFrameData>& SolverFrames = *SolverFramesPtr;
126   Объявляет — int32 FrameIndex = Algo::BinarySearchBy(SolverFrames, Cycle, &FChaosVDSolverFrameData::FrameCycle);
127   Возвращает SolverFrames.IsValidIndex(FrameIndex) ? &SolverFrames[FrameIndex] : nullptr
130 Возвращает nullptr
```

<a id="sym-1419342"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberAtCycle

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 133 · function

```
int32 FChaosVDRecording::GetLowestSolverFrameNumberAtCycle(int32 SolverID,uint64 Cycle)
```

AST · строки 133–138

```
135 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
137 Возвращает GetLowestSolverFrameNumberAtCycle_AssumesLocked(SolverID, Cycle)
```

<a id="sym-1419343"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 140 · function

```
int32 FChaosVDRecording::GetLowestSolverFrameNumberAtCycle_AssumesLocked(int32 SolverID,uint64 Cycle)
```

AST · строки 140–149

```
142 Если (TArray<FChaosVDSolverFrameData>* SolverFramesPtr = RecordedFramesDataPerSolver.Find(SolverID))
144   Объявляет — TArray<FChaosVDSolverFrameData>& SolverFrames = *SolverFramesPtr;
145   Возвращает Algo::LowerBoundBy(SolverFrames, Cycle, &FChaosVDSolverFrameData::FrameCycle)
148 Возвращает INDEX_NONE
```

<a id="sym-1419344"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberAtNetworkFrameNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 152 · function

```
int32 FChaosVDRecording::GetLowestSolverFrameNumberAtNetworkFrameNumber_AssumesLocked(int32 SolverID,int32 NetworkFrameNumber)
```

AST · строки 152–162

```
154 Если (TArray<FChaosVDSolverFrameData>* SolverFramesPtr = RecordedFramesDataPerSolver.Find(SolverID))
156   Объявляет — TArray<FChaosVDSolverFrameData>& SolverFrames = *SolverFramesPtr;
158   Возвращает Algo::LowerBoundBy(SolverFrames, NetworkFrameNumber, &FChaosVDSolverFrameData::InternalFrameNumber)
161 Возвращает INDEX_NONE
```

<a id="sym-1419345"></a>

## FChaosVDRecording::FindFirstSolverKeyFrameNumberFromFrame_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 164 · function

```
int32 FChaosVDRecording::FindFirstSolverKeyFrameNumberFromFrame_AssumesLocked(int32 SolverID,int32 StartFrameNumber)
```

AST · строки 164–200

```
166 Если (TArray<int32>* KeyFrameNumbersPtr = RecordedKeyFramesNumberPerSolver.Find(SolverID))
168   Объявляет — TArray<int32>& KeyFrameNumbers = *KeyFrameNumbersPtr;
170   Объявляет — const int32 IndexFound = Algo::LowerBound(KeyFrameNumbers, StartFrameNumber);
174   Если (IndexFound >= KeyFrameNumbers.Num())
176     Возвращает KeyFrameNumbers.Last()
179   Если (KeyFrameNumbers.IsValidIndex(IndexFound))
183     Объявляет — const int32 FoundKeyFrame = KeyFrameNumbers[IndexFound];
184     Если (FoundKeyFrame == StartFrameNumber)
186       Возвращает FoundKeyFrame
191     Объявляет — const int32 PrevKeyFrameIndex = IndexFound - 1;
192     Если (KeyFrameNumbers.IsValidIndex(PrevKeyFrameIndex))
194       Возвращает KeyFrameNumbers[PrevKeyFrameIndex]
199 Возвращает INDEX_NONE
```

<a id="sym-1419346"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberGameFrame

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 202 · function

```
int32 FChaosVDRecording::GetLowestSolverFrameNumberGameFrame(int32 SolverID,int32 GameFrame)
```

AST · строки 202–206

```
204 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
205 Возвращает GetLowestSolverFrameNumberGameFrame_AssumesLocked(SolverID, GameFrame)
```

<a id="sym-1419347"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberGameFrame_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 208 · function

```
int32 FChaosVDRecording::GetLowestSolverFrameNumberGameFrame_AssumesLocked(int32 SolverID,int32 GameFrame)
```

AST · строки 208–223

```
210 Если (!GameFrames.IsValidIndex(GameFrame))
212   Возвращает INDEX_NONE
215 Если (TArray<FChaosVDSolverFrameData>* SolverFramesPtr = RecordedFramesDataPerSolver.Find(SolverID))
217   Объявляет — TArray<FChaosVDSolverFrameData>& SolverFrames = *SolverFramesPtr;
219   Возвращает Algo::LowerBoundBy(SolverFrames, GameFrames[GameFrame].FirstCycle, &FChaosVDSolverFrameData::FrameCycle)
222 Возвращает INDEX_NONE
```

<a id="sym-1419348"></a>

## FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 225 · function

```
int32 FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber(int32 SolverID,int32 SolverFrame)
```

AST · строки 225–229

```
227 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
228 Возвращает GetLowestGameFrameAtSolverFrameNumber_AssumesLocked(SolverID, SolverFrame)
```

<a id="sym-1419349"></a>

## FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 231 · function

```
int32 FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber_AssumesLocked(int32 SolverID,int32 SolverFrame)
```

AST · строки 231–244

```
233 Если (TArray<FChaosVDSolverFrameData>* SolverFramesPtr = RecordedFramesDataPerSolver.Find(SolverID))
235   Объявляет — TArray<FChaosVDSolverFrameData>& SolverFrames = *SolverFramesPtr;
237   Если (SolverFrames.IsValidIndex(SolverFrame))
239     Возвращает Algo::LowerBoundBy(GameFrames, SolverFrames[SolverFrame].FrameCycle, &FChaosVDGameFrameData::FirstCycle)
243 Возвращает INDEX_NONE
```

<a id="sym-1419350"></a>

## FChaosVDRecording::AddKeyFrameNumberForSolver

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 247 · function

```
void FChaosVDRecording::AddKeyFrameNumberForSolver(const int32 SolverID,int32 FrameNumber)
```

AST · строки 247–251

```
249 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
250 Вызывает AddKeyFrameNumberForSolver_AssumesLocked(SolverID, FrameNumber)
```

<a id="sym-1419351"></a>

## FChaosVDRecording::AddKeyFrameNumberForSolver_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 253 · function

```
void FChaosVDRecording::AddKeyFrameNumberForSolver_AssumesLocked(int32 SolverID,int32 FrameNumber)
```

AST · строки 253–263

```
255 Если (TArray<int32>* KeyFrameNumber = RecordedKeyFramesNumberPerSolver.Find(SolverID))
257   Вызывает KeyFrameNumber->Add(FrameNumber)
259 Иначе
261   Вызывает RecordedKeyFramesNumberPerSolver.Add(SolverID, { FrameNumber })
```

<a id="sym-1419352"></a>

## FChaosVDRecording::GenerateAndStoreKeyframeForSolver_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 265 · function

```
void FChaosVDRecording::GenerateAndStoreKeyframeForSolver_AssumesLocked(const int32 SolverID,int32 CurrentFrameNumber,const int32 LastKeyFrameNumber)
```

AST · строки 265–283

```
267 Объявляет — FChaosVDSolverFrameData GeneratedKeyFrame;
268 Вызывает CollapseSolverFramesRange_AssumesLocked(SolverID, LastKeyFrameNumber, CurrentFrameNumber, GeneratedKeyFrame)
273 Если (TMap<int32, FChaosVDSolverFrameData>* GenerateSolverFrameByNumber = GeneratedKeyFrameDataPerSolver.Find(SolverID))
275   Вызывает GenerateSolverFrameByNumber->Add(CurrentFrameNumber, GeneratedKeyFrame)
277 Иначе
279   Объявляет — TMap<int32, FChaosVDSolverFrameData> GeneratedSolverFramesByNumber;
280   Вызывает GeneratedSolverFramesByNumber.Add(CurrentFrameNumber, GeneratedKeyFrame)
281   Вызывает GeneratedKeyFrameDataPerSolver.Add(SolverID, GeneratedSolverFramesByNumber)
```

<a id="sym-1419353"></a>

## FChaosVDRecording::AddFrameForSolver

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 285 · function

```
void FChaosVDRecording::AddFrameForSolver(const int32 SolverID,FChaosVDSolverFrameData && InFrameData)
```

AST · строки 285–342

```
287 Объявляет — int32 CurrentFrameNumber;
288 Объявляет — bool bIsKeyFrame = InFrameData.bIsKeyFrame;
291 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
293 Объявляет — auto FindLastKeyFrameNumberForSolver = [this](int32 SolverID)-> int32 { if (TArray<int32>* KeyFrameNumber = RecordedKeyFramesNumberPerSolver.Find(SolverID)) { return KeyFrameNumber->Num() ? KeyFrameNumber->Last() : INDEX_NONE; } return INDEX_NONE; };
302 Если (TArray<FChaosVDSolverFrameData>* SolverFrames = RecordedFramesDataPerSolver.Find(SolverID))
304   Записывает в CurrentFrameNumber значение SolverFrames->Num()
306   Вызывает SolverFrames->Add(MoveTemp(InFrameData))
308   Если (!bIsKeyFrame)
313     Объявляет — const int32 LastKeyFrameNumber = FindLastKeyFrameNumberForSolver(SolverID);
314     Если (LastKeyFrameNumber != INDEX_NONE)
316       Объявляет — constexpr int32 MaxDeltaBetweenKeyframes = 5;
317       Объявляет — const int32 FrameDiffSinceLastKeyframe = FMath::Abs(CurrentFrameNumber - LastKeyFrameNumber);
319       Если (FrameDiffSinceLastKeyframe > MaxDeltaBetweenKeyframes)
321         Вызывает GenerateAndStoreKeyframeForSolver_AssumesLocked(SolverID, CurrentFrameNumber, LastKeyFrameNumber)
322         Вызывает AddKeyFrameNumberForSolver_AssumesLocked(SolverID, CurrentFrameNumber)
327 Иначе
329   Записывает в CurrentFrameNumber значение 0
330   Вызывает RecordedFramesDataPerSolver.Add(SolverID, {}).Emplace(MoveTemp(InFrameData))
332   Вызывает CommitSolverID_AssumesLocked(SolverID)
336 Если (bIsKeyFrame)
338   Вызывает AddKeyFrameNumberForSolver(SolverID, CurrentFrameNumber)
341 Записывает в LastUpdatedTimeAsCycle значение FPlatformTime::Cycles64()
```

<a id="sym-1419354"></a>

## FChaosVDRecording::AddFrameForSolver::__anon56386dc60102

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 294 · function

```
int32 FChaosVDRecording::AddFrameForSolver::__anon56386dc60102(int32 SolverID)
```

Лямбда AST · строки 294–300

```
293 Захват лямбды — [this]
295 Если (TArray<int32>* KeyFrameNumber = RecordedKeyFramesNumberPerSolver.Find(SolverID))
297   Возвращает KeyFrameNumber->Num() ? KeyFrameNumber->Last() : INDEX_NONE
299 Возвращает INDEX_NONE
```

<a id="sym-1419355"></a>

## FChaosVDRecording::AddGameFrameData

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 344 · function

```
void FChaosVDRecording::AddGameFrameData(const FChaosVDGameFrameData & InFrameData)
```

AST · строки 344–348

```
346 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
347 Вызывает GameFrames.Add(InFrameData)
```

<a id="sym-1419356"></a>

## FChaosVDRecording::GetGameFrameDataAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 350 · function

```
FChaosVDGameFrameData * FChaosVDRecording::GetGameFrameDataAtCycle_AssumesLocked(uint64 Cycle)
```

AST · строки 350–360

```
352 Объявляет — int32 FrameIndex = Algo::BinarySearchBy(GameFrames, Cycle, &FChaosVDGameFrameData::FirstCycle);
354 Если (FrameIndex != INDEX_NONE)
356   Возвращает &GameFrames[FrameIndex]
359 Возвращает nullptr
```

<a id="sym-1419357"></a>

## FChaosVDRecording::GetGameFrameData_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 362 · function

```
FChaosVDGameFrameData * FChaosVDRecording::GetGameFrameData_AssumesLocked(int32 FrameNumber)
```

AST · строки 362–365

```
364 Возвращает GameFrames.IsValidIndex(FrameNumber) ? &GameFrames[FrameNumber] : nullptr
```

<a id="sym-1419358"></a>

## FChaosVDRecording::GetLastGameFrameData_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 367 · function

```
FChaosVDGameFrameData * FChaosVDRecording::GetLastGameFrameData_AssumesLocked()
```

AST · строки 367–370

```
369 Возвращает GameFrames.Num() > 0 ? &GameFrames.Last() : nullptr
```

<a id="sym-1419359"></a>

## FChaosVDRecording::GetLowestGameFrameNumberAtCycle

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 372 · function

```
int32 FChaosVDRecording::GetLowestGameFrameNumberAtCycle(uint64 Cycle)
```

AST · строки 372–377

```
374 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
375 Возвращает GetLowestGameFrameNumberAtCycle_AssumesLocked(Cycle)
```

<a id="sym-1419360"></a>

## FChaosVDRecording::GetLowestGameFrameNumberAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 379 · function

```
int32 FChaosVDRecording::GetLowestGameFrameNumberAtCycle_AssumesLocked(uint64 Cycle)
```

Возвращает результат Algo::LowerBoundBy с аргументами GameFrames, Cycle, &FChaosVDGameFrameData::FirstCycle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает Algo::LowerBoundBy(GameFrames, Cycle, &FChaosVDGameFrameData::FirstCycle)
```

<a id="sym-1419361"></a>

## FChaosVDRecording::GetLowestGameFrameNumberAtTime

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 384 · function

```
int32 FChaosVDRecording::GetLowestGameFrameNumberAtTime(double Time)
```

AST · строки 384–388

```
386 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
387 Возвращает Algo::LowerBoundBy(GameFrames, Time, &FChaosVDGameFrameData::StartTime)
```

<a id="sym-1419362"></a>

## FChaosVDRecording::CollapseSolverFramesRange_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 390 · function

```
void FChaosVDRecording::CollapseSolverFramesRange_AssumesLocked(int32 SolverID,int32 StartFrame,int32 EndFrame,FChaosVDSolverFrameData & OutCollapsedFrameData)
```

AST · строки 390–462

```
393 Вызывает ParticlesOnCurrentGeneratedKeyframe.Reset()
395 Цикл — for (int32 CurrentFrameNumber = StartFrame; CurrentFrameNumber <= EndFrame; CurrentFrameNumber++)
397   Объявляет — auto ProcessDestroyedParticles = [](const TSet<int32>& InDestroyedParticleIDs, TMap<int32, TSharedPtr<FChaosVDParticleDataWrapper>>& InOutParticlesMap) { for (int32 DestroyedPArticleID : InDestroyedParticleIDs) { InOutParticlesMap.Remove(DestroyedPArticleID); } };
405   Объявляет — const bool bRequestingKeyFrameOnly = CurrentFrameNumber == StartFrame;
406   Если (const FChaosVDSolverFrameData* SolverFrameData = GetSolverFrameData_AssumesLocked(SolverID, CurrentFrameNumber, bRequestingKeyFrameOnly))
408     Если (SolverFrameData->SolverSteps.Num() > 0)
410       Перебор — for (const FChaosVDFrameStageData& SolverStageData : SolverFrameData->SolverSteps)
412         Перебор — for (const TSharedPtr<FChaosVDParticleDataWrapper>& ParticleData : SolverStageData.RecordedParticlesData)
414           Если (!ParticleData)
416             Переходит к следующей итерации — continue;
419           Если (TSharedPtr<FChaosVDParticleDataWrapper>* FoundParticleData = ParticlesOnCurrentGeneratedKeyframe.Find(ParticleData->ParticleIndex))
421             Записывает в (*FoundParticleData) значение ParticleData
423           Иначе
425             Вызывает ParticlesOnCurrentGeneratedKeyframe.Add(ParticleData->ParticleIndex, ParticleData)
429           Вызывает ProcessDestroyedParticles(SolverStageData.ParticlesDestroyedIDs, ParticlesOnCurrentGeneratedKeyframe)
435     Вызывает ProcessDestroyedParticles(SolverFrameData->ParticlesDestroyedIDs, ParticlesOnCurrentGeneratedKeyframe)
438     Если (CurrentFrameNumber == EndFrame)
440       Записывает в OutCollapsedFrameData.EndTime значение SolverFrameData->EndTime
441       Записывает в OutCollapsedFrameData.StartTime значение SolverFrameData->StartTime
442       Записывает в OutCollapsedFrameData.FrameCycle значение SolverFrameData->FrameCycle
443       Записывает в OutCollapsedFrameData.bIsKeyFrame значение true
444       Записывает в OutCollapsedFrameData.SolverID значение SolverFrameData->SolverID
445       Записывает в OutCollapsedFrameData.SimulationTransform значение SolverFrameData->SimulationTransform
446       Записывает в OutCollapsedFrameData.DebugFName значение SolverFrameData->DebugFName
448       Объявляет — FChaosVDFrameStageData CollapsedStageData;
449       Записывает в CollapsedStageData.StepName значение TEXT("Auto Generated Stage")
452       Вызывает EnumAddFlags(CollapsedStageData.StageFlags, EChaosVDSolverStageFlags::ExplicitStage)
454       Вызывает ParticlesOnCurrentGeneratedKeyframe.GenerateValueArray(CollapsedStageData.RecordedParticlesData)
456       Вызывает ParticlesOnCurrentGeneratedKeyframe.Reset()
458       Вызывает OutCollapsedFrameData.SolverSteps.Add(MoveTemp(CollapsedStageData))
```

<a id="sym-1419363"></a>

## FChaosVDRecording::CollapseSolverFramesRange_AssumesLocked::__anon56386dc60202

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 398 · function

```
FChaosVDRecording::CollapseSolverFramesRange_AssumesLocked::__anon56386dc60202(const TSet<int32>& InDestroyedParticleIDs, TMap<int32, TSharedPtr<FChaosVDParticleDataWrapper>>& InOutParticlesMap)
```

Лямбда AST · строки 398–403

```
397 Захват лямбды — []
399 Перебор — for (int32 DestroyedPArticleID : InDestroyedParticleIDs)
401   Вызывает InOutParticlesMap.Remove(DestroyedPArticleID)
```

<a id="sym-1419364"></a>

## FChaosVDRecording::AddImplicitObject

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 464 · function

```
void FChaosVDRecording::AddImplicitObject(const uint32 ID,const Chaos::FImplicitObjectPtr & InImplicitObject)
```

AST · строки 464–471

```
466 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
467 Если (!ImplicitObjects.Contains(ID))
469   Вызывает AddImplicitObject_Internal(ID, Chaos::FConstImplicitObjectPtr(InImplicitObject))
```

<a id="sym-1419365"></a>

## FChaosVDRecording::IsEmpty

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 473 · function

```
bool FChaosVDRecording::IsEmpty() const
```

AST · строки 473–477

```
475 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
476 Возвращает GetAvailableSolversNumber_AssumesLocked() == 0 && GetAvailableGameFrames_AssumesLocked().Num() == 0 && ImplicitObjects.Num() == 0
```

<a id="sym-1419366"></a>

## FChaosVDRecording::SetCollisionChannelsInfoContainer

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 479 · function

```
void FChaosVDRecording::SetCollisionChannelsInfoContainer(const TSharedPtr<FChaosVDCollisionChannelsInfoContainer> & InCollisionChannelsInfo)
```

Выполняет присваивание CollisionChannelsInfoContainer из InCollisionChannelsInfo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 479–482

```
481 Записывает в CollisionChannelsInfoContainer значение InCollisionChannelsInfo
```

<a id="sym-1419367"></a>

## FChaosVDRecording::HasSolverID

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 484 · function

```
bool FChaosVDRecording::HasSolverID(int32 SolverID)
```

AST · строки 484–488

```
486 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
487 Возвращает HasSolverID_AssumesLocked(SolverID)
```

<a id="sym-1419368"></a>

## FChaosVDRecording::HasSolverID_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 490 · function

```
bool FChaosVDRecording::HasSolverID_AssumesLocked(int32 SolverID)
```

AST · строки 490–493

```
492 Возвращает SolverIDs.Contains(SolverID) || ReservedSolverIDs.Contains(SolverID)
```

<a id="sym-1419369"></a>

## FChaosVDRecording::ReserveSolverID

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 495 · function

```
void FChaosVDRecording::ReserveSolverID(int32 SolverID)
```

AST · строки 495–499

```
497 Объявляет — FWriteScopeLock ReadLock(RecordingDataLock);
498 Вызывает ReserveSolverID_AssumesLocked(SolverID)
```

<a id="sym-1419370"></a>

## FChaosVDRecording::ReserveSolverID_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 501 · function

```
void FChaosVDRecording::ReserveSolverID_AssumesLocked(int32 SolverID)
```

Передаёт управление ReservedSolverIDs.Emplace с аргументами SolverID. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает ReservedSolverIDs.Emplace(SolverID)
```

<a id="sym-1419371"></a>

## FChaosVDRecording::CommitSolverID

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 506 · function

```
void FChaosVDRecording::CommitSolverID(int32 SolverID)
```

AST · строки 506–510

```
508 Объявляет — FWriteScopeLock ReadLock(RecordingDataLock);
509 Вызывает CommitSolverID_AssumesLocked(SolverID)
```

<a id="sym-1419372"></a>

## FChaosVDRecording::CommitSolverID_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 512 · function

```
void FChaosVDRecording::CommitSolverID_AssumesLocked(int32 SolverID)
```

AST · строки 512–516

```
514 Вызывает SolverIDs.Emplace(SolverID)
515 Вызывает ReservedSolverIDs.Remove(SolverID)
```

<a id="sym-1419373"></a>

## FChaosVDRecording::AddImplicitObject

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 518 · function

```
void FChaosVDRecording::AddImplicitObject(const uint32 ID,const Chaos::FImplicitObject * InImplicitObject)
```

AST · строки 518–527

```
520 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
521 Если (!ImplicitObjects.Contains(ID))
524   Объявляет — const Chaos::FConstImplicitObjectPtr ImplicitObjectPtr(InImplicitObject);
525   Вызывает AddImplicitObject_Internal(ID, ImplicitObjectPtr)
```

<a id="sym-1419374"></a>

## FChaosVDRecording::AddImplicitObject_Internal

Source/Runtime/Experimental/ChaosVDData/Private/ChaosVDRecording.cpp, строка 529 · function

```
void FChaosVDRecording::AddImplicitObject_Internal(uint32 ID,const Chaos::FConstImplicitObjectPtr & InImplicitObject)
```

AST · строки 529–533

```
531 Вызывает ImplicitObjects.Add(ID, InImplicitObject)
532 Вызывает GeometryDataLoaded.Broadcast(InImplicitObject, ID)
```

<a id="sym-1419375"></a>

## FChaosVDCustomUserDataHandle::MakeHandle

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 43 · prototype

```
FChaosVDCustomUserDataHandle FChaosVDCustomUserDataHandle::MakeHandle(const TSharedRef<DataStructType> & DataPtr)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419381)

Комментарий исходника

```
Creates a handle for the provided data instance. This handle will hold a reference to the data
@param DataPtr Shared ref pointer to the data we want to rpovide access to
```

<a id="sym-1419376"></a>

## FChaosVDCustomUserDataHandle::GetTypeName

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 46 · prototype

```
UE_API FName FChaosVDCustomUserDataHandle::GetTypeName() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419329)

Комментарий исходника

```
Returns the FName of the UStruct type that this handle represents
```

<a id="sym-1419377"></a>

## FChaosVDCustomUserDataHandle::GetData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 50 · prototype

```
DataStructType * FChaosVDCustomUserDataHandle::GetData() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419382)

Комментарий исходника

```
Returns a raw ptr to the data this handle provides access to.
```

<a id="sym-1419378"></a>

## FChaosVDCustomUserDataHandle::GetDataAsShared

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 54 · prototype

```
TSharedPtr<DataStructType> FChaosVDCustomUserDataHandle::GetDataAsShared() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419380)

Комментарий исходника

```
Returns a shared ptr to the data this handle provides access to
```

<a id="sym-1419379"></a>

## FChaosVDCustomUserDataHandle::IsA_Internal

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 59 · prototype

```
bool FChaosVDCustomUserDataHandle::IsA_Internal(const TSharedPtr<FStructOnScope> & InStructOnScope) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419383)

Комментарий исходника

```
Checks if this handle is of another type, using the UStruct data we parsed on creation
```

<a id="sym-1419380"></a>

## FChaosVDCustomUserDataHandle::GetDataAsShared

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 66 · function

```
TSharedPtr<DataStructType> FChaosVDCustomUserDataHandle::GetDataAsShared() const
```

AST · строки 66–73

```
68 Если (IsA_Internal<DataStructType>(DataStruct))
70   Возвращает StaticCastSharedPtr<DataStructType>(DataSharedPtr)
72 Возвращает nullptr
```

<a id="sym-1419381"></a>

## FChaosVDCustomUserDataHandle::MakeHandle

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 76 · function

```
FChaosVDCustomUserDataHandle FChaosVDCustomUserDataHandle::MakeHandle(const TSharedRef<DataStructType> & DataPtr)
```

AST · строки 76–84

```
78 Объявляет — FChaosVDCustomUserDataHandle NewCustomDataHandle;
80 Записывает в NewCustomDataHandle.DataStruct значение MakeShared<FStructOnScope>(DataStructType::StaticStruct(), reinterpret_cast<uint8*>(&DataPtr.Get()))
81 Записывает в NewCustomDataHandle.DataSharedPtr значение DataPtr
83 Возвращает NewCustomDataHandle
```

<a id="sym-1419382"></a>

## FChaosVDCustomUserDataHandle::GetData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 87 · function

```
DataStructType * FChaosVDCustomUserDataHandle::GetData() const
```

AST · строки 87–95

```
89 Если (IsA_Internal<DataStructType>(DataStruct))
91   Возвращает reinterpret_cast<DataStructType*>(DataStruct->GetStructMemory())
94 Возвращает nullptr
```

<a id="sym-1419383"></a>

## FChaosVDCustomUserDataHandle::IsA_Internal

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 98 · function

```
bool FChaosVDCustomUserDataHandle::IsA_Internal(const TSharedPtr<FStructOnScope> & InStructOnScope) const
```

AST · строки 98–107

```
100 Если (InStructOnScope)
102   Объявляет — const UStruct* HandleStruct = InStructOnScope->GetStruct();
103   Возвращает HandleStruct && (DataStructType::StaticStruct() == HandleStruct || HandleStruct->IsChildOf(DataStructType::StaticStruct()))
106 Возвращает false
```

<a id="sym-1419384"></a>

## FChaosVDCustomFrameData::AddData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 111 · prototype

```
UE_API void FChaosVDCustomFrameData::AddData(const FChaosVDCustomUserDataHandle & InData)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419330)

<a id="sym-1419385"></a>

## FChaosVDCustomFrameData::GetData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 117 · prototype

```
TSharedPtr<DataType> FChaosVDCustomFrameData::GetData() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419479)

Комментарий исходника

```
Returns the shared ptr to a custom data instance, if such data type was added to this frame.
If the data type was not loaded, the ptr will be null
```

<a id="sym-1419386"></a>

## FChaosVDCustomFrameData::GetOrAddDefaultData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 123 · prototype

```
TSharedPtr<DataType> FChaosVDCustomFrameData::GetOrAddDefaultData()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419480)

Комментарий исходника

```
Returns the shared ptr to a custom data instance, if such data type was added to this frame.
If the data type was not loaded, a new instance will be created and automatically added to the frame's data.
```

<a id="sym-1419387"></a>

## FChaosVDFrameStageData::GetCustomDataHandler

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 157 · function

```
FChaosVDCustomFrameData & FChaosVDFrameStageData::GetCustomDataHandler()
```

Границы Ctags · строки 157–160

```
159 Возвращает CustomData
```

<a id="sym-1419388"></a>

## FChaosVDFrameStageData::GetCustomDataHandler

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 162 · function

```
const FChaosVDCustomFrameData & FChaosVDFrameStageData::GetCustomDataHandler() const
```

Границы Ctags · строки 162–165

```
164 Возвращает CustomData
```

<a id="sym-1419389"></a>

## FChaosVDSolverFrameData::FChaosVDSolverFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 213 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDSolverFrameData::FChaosVDSolverFrameData()
```

Явное объявление · строки 213–213

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419390"></a>

## FChaosVDSolverFrameData::FChaosVDSolverFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 214 · prototype

```
FChaosVDSolverFrameData::FChaosVDSolverFrameData(const FChaosVDSolverFrameData & Other)
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419391"></a>

## FChaosVDSolverFrameData::FChaosVDSolverFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 215 · prototype

```
FChaosVDSolverFrameData::FChaosVDSolverFrameData(FChaosVDSolverFrameData && Other)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419392"></a>

## FChaosVDSolverFrameData::operator =

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 216 · prototype

```
FChaosVDSolverFrameData & FChaosVDSolverFrameData::operator =(const FChaosVDSolverFrameData & Other)
```

Явное объявление · строки 216–216

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419393"></a>

## FChaosVDSolverFrameData::operator =

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 217 · prototype

```
FChaosVDSolverFrameData & FChaosVDSolverFrameData::operator =(FChaosVDSolverFrameData && Other)
```

Явное объявление · строки 217–217

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419394"></a>

## FChaosVDSolverFrameData::GetFrameTime

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 240 · function

```
double FChaosVDSolverFrameData::GetFrameTime() const
```

AST · строки 240–248

```
242 Если (StartTime < 0 || EndTime < 0)
244   Возвращает -1.0
247 Возвращает EndTime - StartTime
```

<a id="sym-1419395"></a>

## FChaosVDSolverFrameData::HasNetworkSyncData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 251 · function

```
bool FChaosVDSolverFrameData::HasNetworkSyncData(EChaosVDNetworkSyncDataRequirements Requirements=EChaosVDNetworkSyncDataRequirements::All) const
```

AST · строки 251–265

```
253 Объявляет — bool bHasRequiredSyncData = true;
254 Если (EnumHasAnyFlags(Requirements, EChaosVDNetworkSyncDataRequirements::InternalFrameNumber))
256   Обновляет bHasRequiredSyncData операцией &= с InternalFrameNumber != INDEX_NONE
259 Если (EnumHasAnyFlags(Requirements, EChaosVDNetworkSyncDataRequirements::NetworkTickOffset))
261   Обновляет bHasRequiredSyncData операцией &= с NetworkTickOffset != INDEX_NONE
264 Возвращает bHasRequiredSyncData
```

<a id="sym-1419396"></a>

## FChaosVDSolverFrameData::GetClampedNetworkTickOffset

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 269 · function

```
int32 FChaosVDSolverFrameData::GetClampedNetworkTickOffset() const
```

AST · строки 269–272

```
271 Возвращает NetworkTickOffset >= 0 ? NetworkTickOffset : 0
```

<a id="sym-1419397"></a>

## FChaosVDSolverFrameData::GetCustomData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 274 · function

```
FChaosVDCustomFrameData & FChaosVDSolverFrameData::GetCustomData()
```

Границы Ctags · строки 274–277

```
276 Возвращает CustomData
```

<a id="sym-1419398"></a>

## FChaosVDSolverFrameData::GetCustomData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 279 · function

```
const FChaosVDCustomFrameData & FChaosVDSolverFrameData::GetCustomData() const
```

Границы Ctags · строки 279–282

```
281 Возвращает CustomData
```

<a id="sym-1419399"></a>

## FChaosVDSolverFrameData::GetAttributes

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 284 · function

```
EChaosVDSolverFrameAttributes FChaosVDSolverFrameData::GetAttributes() const
```

AST · строки 284–287

```
286 Возвращает FrameAttributes
```

<a id="sym-1419400"></a>

## FChaosVDSolverFrameData::AddAttributes

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 289 · function

```
void FChaosVDSolverFrameData::AddAttributes(EChaosVDSolverFrameAttributes NewAttributes)
```

Передаёт управление EnumAddFlags с аргументами FrameAttributes, NewAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает EnumAddFlags(FrameAttributes, NewAttributes)
```

<a id="sym-1419401"></a>

## FChaosVDSolverFrameData::RemoveAttributes

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 294 · function

```
void FChaosVDSolverFrameData::RemoveAttributes(EChaosVDSolverFrameAttributes AttributesToRemove)
```

Передаёт управление EnumRemoveFlags с аргументами FrameAttributes, AttributesToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает EnumRemoveFlags(FrameAttributes, AttributesToRemove)
```

<a id="sym-1419402"></a>

## FChaosVDGameFrameData::FChaosVDGameFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 309 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FChaosVDGameFrameData::FChaosVDGameFrameData()
```

Явное объявление · строки 309–309

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419403"></a>

## FChaosVDGameFrameData::FChaosVDGameFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 310 · prototype

```
FChaosVDGameFrameData::FChaosVDGameFrameData(const FChaosVDGameFrameData & Other)
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419404"></a>

## FChaosVDGameFrameData::FChaosVDGameFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 311 · prototype

```
FChaosVDGameFrameData::FChaosVDGameFrameData(FChaosVDGameFrameData && Other)
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419405"></a>

## FChaosVDGameFrameData::operator =

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 312 · prototype

```
FChaosVDGameFrameData & FChaosVDGameFrameData::operator =(const FChaosVDGameFrameData & Other)
```

Явное объявление · строки 312–312

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419406"></a>

## FChaosVDGameFrameData::operator =

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 313 · prototype

```
FChaosVDGameFrameData & FChaosVDGameFrameData::operator =(FChaosVDGameFrameData && Other)
```

Явное объявление · строки 313–313

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419407"></a>

## FChaosVDGameFrameData::GetFrameTime

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 324 · function

```
double FChaosVDGameFrameData::GetFrameTime() const
```

AST · строки 324–332

```
326 Если (StartTime < 0 || EndTime < 0)
328   Возвращает -1.0
331 Возвращает EndTime - StartTime
```

<a id="sym-1419408"></a>

## FChaosVDGameFrameData::IsDirty

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 334 · function

```
bool FChaosVDGameFrameData::IsDirty() const
```

AST · строки 334–337

```
336 Возвращает bIsDirty
```

<a id="sym-1419409"></a>

## FChaosVDGameFrameData::MarkDirty

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 339 · function

```
void FChaosVDGameFrameData::MarkDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 339–342

```
341 Записывает в bIsDirty значение true
```

<a id="sym-1419410"></a>

## FChaosVDGameFrameData::GetCustomDataHandler

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 370 · function

```
FChaosVDCustomFrameData & FChaosVDGameFrameData::GetCustomDataHandler()
```

Границы Ctags · строки 370–373

```
372 Возвращает CustomData
```

<a id="sym-1419411"></a>

## FChaosVDGameFrameData::GetCustomDataHandler

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 375 · function

```
const FChaosVDCustomFrameData & FChaosVDGameFrameData::GetCustomDataHandler() const
```

Границы Ctags · строки 375–378

```
377 Возвращает CustomData
```

<a id="sym-1419412"></a>

## FChaosVDRecording::FChaosVDRecording

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 417 · prototype

```
UE_API FChaosVDRecording::FChaosVDRecording()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419331)

<a id="sym-1419413"></a>

## FChaosVDRecording::GetAvailableSolversNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 424 · function

```
int32 FChaosVDRecording::GetAvailableSolversNumber_AssumesLocked() const
```

Возвращает результат RecordedFramesDataPerSolver.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–427

```
426 Возвращает RecordedFramesDataPerSolver.Num()
```

<a id="sym-1419414"></a>

## FChaosVDRecording::GetAvailableGameFramesNumber

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 430 · prototype

```
UE_API int32 FChaosVDRecording::GetAvailableGameFramesNumber() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419332)

Комментарий исходника

```
Returns the current available Game Frames
```

<a id="sym-1419415"></a>

## FChaosVDRecording::GetAvailableGameFramesNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 431 · prototype

```
UE_API int32 FChaosVDRecording::GetAvailableGameFramesNumber_AssumesLocked() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419333)

<a id="sym-1419416"></a>

## FChaosVDRecording::GetAvailableGameFrames_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 434 · function

```
const TArray<FChaosVDGameFrameData> & FChaosVDRecording::GetAvailableGameFrames_AssumesLocked() const
```

Границы Ctags · строки 434–437

```
436 Возвращает GameFrames
```

<a id="sym-1419417"></a>

## FChaosVDRecording::GetAvailableSolvers_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 440 · function

```
const TMap<int32,TArray<FChaosVDSolverFrameData>> & FChaosVDRecording::GetAvailableSolvers_AssumesLocked() const
```

Границы Ctags · строки 440–443

```
442 Возвращает RecordedFramesDataPerSolver
```

<a id="sym-1419418"></a>

## FChaosVDRecording::GetAvailableSolverFramesNumber

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 449 · prototype

```
UE_API int32 FChaosVDRecording::GetAvailableSolverFramesNumber(int32 SolverID) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419334)

Комментарий исходника

```
Returns the number of available frame data for the specified solver ID
@param SolverID ID of the solver
```

<a id="sym-1419419"></a>

## FChaosVDRecording::GetAvailableSolverFramesNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 450 · prototype

```
UE_API int32 FChaosVDRecording::GetAvailableSolverFramesNumber_AssumesLocked(int32 SolverID) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419335)

<a id="sym-1419420"></a>

## FChaosVDRecording::GetSolverFName

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 456 · prototype

```
UE_API FName FChaosVDRecording::GetSolverFName(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419336)

Комментарий исходника

```
Returns the name of the specified solver id
@param SolverID ID of the solver
```

<a id="sym-1419421"></a>

## FChaosVDRecording::GetSolverName

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 459 · function

```
FString FChaosVDRecording::GetSolverName(int32 SolverID)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает TEXT("")
```

<a id="sym-1419422"></a>

## FChaosVDRecording::GetSolverFName_AssumedLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 468 · prototype

```
UE_API FName FChaosVDRecording::GetSolverFName_AssumedLocked(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419337)

Комментарий исходника

```
Returns the name of the specified solver id. Must be called from within a ReadLock
@param SolverID ID of the solver
```

<a id="sym-1419423"></a>

## FChaosVDRecording::IsServerSolver_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 470 · prototype

```
UE_API bool FChaosVDRecording::IsServerSolver_AssumesLocked(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419338)

<a id="sym-1419424"></a>

## FChaosVDRecording::IsServerSolver

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 471 · prototype

```
UE_API bool FChaosVDRecording::IsServerSolver(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419339)

<a id="sym-1419425"></a>

## FChaosVDRecording::GetSolverName_AssumedLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 474 · function

```
FString FChaosVDRecording::GetSolverName_AssumedLocked(int32 SolverID)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–477

```
476 Возвращает TEXT("")
```

<a id="sym-1419426"></a>

## FChaosVDRecording::GetSolverFrameData_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 486 · prototype

```
UE_API FChaosVDSolverFrameData * FChaosVDRecording::GetSolverFrameData_AssumesLocked(int32 SolverID,int32 FrameNumber,bool bKeyFrameOnly=false)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419340)

Комментарий исходника

```
Return a ptr to the existing solver frame data from the specified ID and Frame number
@param SolverID ID of the solver
@param FrameNumber Frame number
@param bKeyFrameOnly True if we should return a keyframe (real or generated) for the provided frame number if available or nothing
@return Ptr to the existing solver frame data from the specified ID and Frame number - It is a ptr to the array element, Do not store
```

<a id="sym-1419427"></a>

## FChaosVDRecording::GetSolverFrameDataAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 494 · prototype

```
UE_API FChaosVDSolverFrameData * FChaosVDRecording::GetSolverFrameDataAtCycle_AssumesLocked(int32 SolverID,uint64 Cycle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419341)

Комментарий исходника

```
Return a ptr to the existing solver frame data from the specified ID and Frame number
@param SolverID ID if the solver
@param Cycle Platform cycle at which the solver frame was recorded
@return Ptr to the existing solver frame data from the specified ID and Frame number - It is a ptr to the array element, Do not store
```

<a id="sym-1419428"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberAtCycle

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 502 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestSolverFrameNumberAtCycle(int32 SolverID,uint64 Cycle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419342)

Комментарий исходника

```
Searches and returns the lowest frame number of a solver at the specified cycle
@param SolverID ID if the solver
@param Cycle Platform cycle to use as lower bound
@return Found frame number. INDEX_NONE if no frame is found for the specified cycle
```

<a id="sym-1419429"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 503 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestSolverFrameNumberAtCycle_AssumesLocked(int32 SolverID,uint64 Cycle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419343)

<a id="sym-1419430"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberAtNetworkFrameNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 505 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestSolverFrameNumberAtNetworkFrameNumber_AssumesLocked(int32 SolverID,int32 NetworkFrameNumber)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419344)

<a id="sym-1419431"></a>

## FChaosVDRecording::FindFirstSolverKeyFrameNumberFromFrame_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 507 · prototype

```
UE_API int32 FChaosVDRecording::FindFirstSolverKeyFrameNumberFromFrame_AssumesLocked(int32 SolverID,int32 StartFrameNumber)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419345)

<a id="sym-1419432"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberGameFrame

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 515 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestSolverFrameNumberGameFrame(int32 SolverID,int32 GameFrame)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419346)

Комментарий исходника

```
Searches and returns the lowest frame number of a solver at the specified cycle
@param SolverID ID if the solver
@param GameFrame Platform cycle to use as lower bound
@return Found frame number. INDEX_NONE if no frame is found for the specified cycle
```

<a id="sym-1419433"></a>

## FChaosVDRecording::GetLowestSolverFrameNumberGameFrame_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 516 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestSolverFrameNumberGameFrame_AssumesLocked(int32 SolverID,int32 GameFrame)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419347)

<a id="sym-1419434"></a>

## FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 524 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber(int32 SolverID,int32 SolverFrame)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419348)

Комментарий исходника

```
Searches and returns the lowest game frame number at the specified solver frame
@param SolverID ID if the solver to evaluate
@param SolverFrame Frame number of the solver to evaluate
@return Found Game frame number. INDEX_NONE if no frame is found for the specified cycle
```

<a id="sym-1419435"></a>

## FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 525 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestGameFrameAtSolverFrameNumber_AssumesLocked(int32 SolverID,int32 SolverFrame)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419349)

<a id="sym-1419436"></a>

## FChaosVDRecording::AddFrameForSolver

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 532 · prototype

```
UE_API void FChaosVDRecording::AddFrameForSolver(const int32 SolverID,FChaosVDSolverFrameData && InFrameData)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419353)

Комментарий исходника

```
Adds a Solver Frame Data entry for a specific Solver ID. Creates a solver entry if it does not exist 
@param SolverID ID of the solver to add
@param InFrameData Reference to the frame data we want to add
```

<a id="sym-1419437"></a>

## FChaosVDRecording::AddGameFrameData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 538 · prototype

```
UE_API void FChaosVDRecording::AddGameFrameData(const FChaosVDGameFrameData & InFrameData)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419355)

Комментарий исходника

```
Adds a Game Frame Data entry. Creates a solver entry if it does not exist 
@param InFrameData Reference to the frame data we want to add
```

<a id="sym-1419438"></a>

## FChaosVDRecording::OnGeometryDataLoaded

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 541 · function

```
FChaosVDGeometryDataLoaded & FChaosVDRecording::OnGeometryDataLoaded()
```

Границы Ctags · строки 541–544

```
543 Возвращает GeometryDataLoaded
```

<a id="sym-1419439"></a>

## FChaosVDRecording::GetGameFrameDataAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 551 · prototype

```
UE_API FChaosVDGameFrameData * FChaosVDRecording::GetGameFrameDataAtCycle_AssumesLocked(uint64 Cycle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419356)

Комментарий исходника

```
Searches for a recorded Game frame at the specified cycle 
@param Cycle Platform Cycle to be used in the search
@return A ptr to the recorded game frame data - This is a ptr to the array element. Do not store
```

<a id="sym-1419440"></a>

## FChaosVDRecording::GetGameFrameData_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 558 · prototype

```
UE_API FChaosVDGameFrameData * FChaosVDRecording::GetGameFrameData_AssumesLocked(int32 FrameNumber)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419357)

Комментарий исходника

```
Searches for a recorded Game frame at the specified cycle 
@param FrameNumber Frame Number
@return A ptr to the recorded game frame data - This is a ptr to the array element. Do not store
```

<a id="sym-1419441"></a>

## FChaosVDRecording::GetLastGameFrameData_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 561 · prototype

```
UE_API FChaosVDGameFrameData * FChaosVDRecording::GetLastGameFrameData_AssumesLocked()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419358)

Комментарий исходника

```
Returns a ptr to the last recorded game frame - This is a ptr to the array element. Do not store
```

<a id="sym-1419442"></a>

## FChaosVDRecording::GetLowestGameFrameNumberAtCycle

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 568 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestGameFrameNumberAtCycle(uint64 Cycle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419359)

Комментарий исходника

```
Searches and returns the lowest game frame number at the specified cycle
@param Cycle Platform Cycle to be used in the search as lower bound
@return Found Game frame number. INDEX_NONE if no frame is found for the specified cycle
```

<a id="sym-1419443"></a>

## FChaosVDRecording::GetLowestGameFrameNumberAtCycle_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 569 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestGameFrameNumberAtCycle_AssumesLocked(uint64 Cycle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419360)

<a id="sym-1419444"></a>

## FChaosVDRecording::GetLowestGameFrameNumberAtTime

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 576 · prototype

```
UE_API int32 FChaosVDRecording::GetLowestGameFrameNumberAtTime(double Time)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419361)

Комментарий исходника

```
Searches and returns the lowest game frame number at the specified cycle
@param Time Platform Time to be used in the search as lower bound
@return Found Game frame number. INDEX_NONE if no frame is found for the specified cycle
```

<a id="sym-1419445"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 584 · prototype

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber(int32 FrameNumber,TArray<int32,TAllocator> & OutSolversID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419481)

Комментарий исходника

```
Gathers all available solvers IDs at the given Game frame number
@param FrameNumber Game Frame number to evaluate
@param OutSolversID Solver's ID array to be filled with any IDs found
```

<a id="sym-1419446"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 586 · prototype

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked(int32 FrameNumber,TArray<int32,TAllocator> & OutSolversID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419482)

<a id="sym-1419447"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrame

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 588 · prototype

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrame(const FChaosVDGameFrameData & GameFrameData,TArray<int32,TAllocator> & OutSolversID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419483)

<a id="sym-1419448"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrame_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 590 · prototype

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrame_AssumesLocked(const FChaosVDGameFrameData & GameFrameData,TArray<int32,TAllocator> & OutSolversID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419484)

<a id="sym-1419449"></a>

## FChaosVDRecording::CollapseSolverFramesRange_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 593 · prototype

```
UE_API void FChaosVDRecording::CollapseSolverFramesRange_AssumesLocked(int32 SolverID,int32 StartFrame,int32 EndFrame,FChaosVDSolverFrameData & OutCollapsedFrameData)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419362)

Комментарий исходника

```
Collapses the most important frame data from a range of solver frames into a single solver frame data
```

<a id="sym-1419450"></a>

## FChaosVDRecording::GetGeometryMap

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 596 · function

```
const TMap<uint32,Chaos::FConstImplicitObjectPtr> & FChaosVDRecording::GetGeometryMap() const
```

Границы Ctags · строки 596–599

```
598 Возвращает ImplicitObjects
```

<a id="sym-1419451"></a>

## FChaosVDRecording::GetGeometryDataMap

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 602 · function

```
const TMap<uint32,TSharedPtr<const Chaos::FImplicitObject>> & FChaosVDRecording::GetGeometryDataMap() const
```

Границы Ctags · строки 602–607

```
604 Вызывает check(false)
605 Объявляет — static TMap<uint32, TSharedPtr<const Chaos::FImplicitObject>> DummyMap;
606 Возвращает DummyMap
```

<a id="sym-1419452"></a>

## FChaosVDRecording::AddImplicitObject

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 610 · prototype

```
UE_API void FChaosVDRecording::AddImplicitObject(const uint32 ID,const Chaos::FImplicitObjectPtr & InImplicitObject)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419364)

Комментарий исходника

```
Adds a shared Implicit Object to the recording
```

<a id="sym-1419453"></a>

## FChaosVDRecording::AddImplicitObject

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 613 · prototype

```
UE_API void FChaosVDRecording::AddImplicitObject(const uint32 ID,const TSharedPtr<Chaos::FImplicitObject> & InImplicitObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419454"></a>

## FChaosVDRecording::GetRecordingDataLock

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 618 · function

```
FRWLock & FChaosVDRecording::GetRecordingDataLock()
```

Границы Ctags · строки 618–621

```
620 Возвращает RecordingDataLock
```

<a id="sym-1419455"></a>

## FChaosVDRecording::IsLive

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 624 · function

```
bool FChaosVDRecording::IsLive() const
```

Возвращает результат EnumHasAnyFlags с аргументами RecordingAttributes, EChaosVDRecordingAttributes::Live. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает EnumHasAnyFlags(RecordingAttributes, EChaosVDRecordingAttributes::Live)
```

<a id="sym-1419456"></a>

## FChaosVDRecording::SetIsLive

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 630 · function

```
void FChaosVDRecording::SetIsLive(bool bNewIsLive)
```

AST · строки 630–640

```
632 Если (bNewIsLive)
634   Вызывает EnumAddFlags(RecordingAttributes, EChaosVDRecordingAttributes::Live)
636 Иначе
638   Вызывает EnumRemoveFlags(RecordingAttributes, EChaosVDRecordingAttributes::Live)
```

<a id="sym-1419457"></a>

## FChaosVDRecording::AddAttributes

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 642 · function

```
void FChaosVDRecording::AddAttributes(EChaosVDRecordingAttributes Attributes)
```

AST · строки 642–646

```
644 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
645 Вызывает EnumAddFlags(RecordingAttributes, Attributes)
```

<a id="sym-1419458"></a>

## FChaosVDRecording::RemoveAttributes

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 648 · function

```
void FChaosVDRecording::RemoveAttributes(EChaosVDRecordingAttributes Attributes)
```

AST · строки 648–652

```
650 Объявляет — FWriteScopeLock WriteLock(RecordingDataLock);
651 Вызывает EnumAddFlags(RecordingAttributes, Attributes)
```

<a id="sym-1419459"></a>

## FChaosVDRecording::GetAttributes

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 654 · function

```
EChaosVDRecordingAttributes FChaosVDRecording::GetAttributes() const
```

AST · строки 654–658

```
656 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
657 Возвращает GetAttributes_AssumesLocked()
```

<a id="sym-1419460"></a>

## FChaosVDRecording::GetAttributes_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 660 · function

```
EChaosVDRecordingAttributes FChaosVDRecording::GetAttributes_AssumesLocked() const
```

AST · строки 660–663

```
662 Возвращает RecordingAttributes
```

<a id="sym-1419461"></a>

## FChaosVDRecording::IsEmpty

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 666 · prototype

```
UE_API bool FChaosVDRecording::IsEmpty() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419365)

Комментарий исходника

```
Returns true if this recording does not have any usable data
```

<a id="sym-1419462"></a>

## FChaosVDRecording::GetLastUpdatedTimeAsCycle

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 669 · function

```
uint64 FChaosVDRecording::GetLastUpdatedTimeAsCycle()
```

AST · строки 669–672

```
671 Возвращает LastUpdatedTimeAsCycle
```

<a id="sym-1419463"></a>

## FChaosVDRecording::GetCollisionChannelsInfoContainer

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 674 · function

```
TSharedPtr<FChaosVDCollisionChannelsInfoContainer> FChaosVDRecording::GetCollisionChannelsInfoContainer()
```

AST · строки 674–677

```
676 Возвращает CollisionChannelsInfoContainer
```

<a id="sym-1419464"></a>

## FChaosVDRecording::SetCollisionChannelsInfoContainer

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 679 · prototype

```
UE_API void FChaosVDRecording::SetCollisionChannelsInfoContainer(const TSharedPtr<FChaosVDCollisionChannelsInfoContainer> & InCollisionChannelsInfo)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419366)

<a id="sym-1419465"></a>

## FChaosVDRecording::HasSolverID

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 681 · prototype

```
UE_API bool FChaosVDRecording::HasSolverID(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419367)

<a id="sym-1419466"></a>

## FChaosVDRecording::HasSolverID_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 682 · prototype

```
UE_API bool FChaosVDRecording::HasSolverID_AssumesLocked(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419368)

<a id="sym-1419467"></a>

## FChaosVDRecording::ReserveSolverID

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 684 · prototype

```
UE_API void FChaosVDRecording::ReserveSolverID(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419369)

<a id="sym-1419468"></a>

## FChaosVDRecording::ReserveSolverID_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 685 · prototype

```
UE_API void FChaosVDRecording::ReserveSolverID_AssumesLocked(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419370)

<a id="sym-1419469"></a>

## FChaosVDRecording::CommitSolverID

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 687 · prototype

```
UE_API void FChaosVDRecording::CommitSolverID(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419371)

<a id="sym-1419470"></a>

## FChaosVDRecording::CommitSolverID_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 688 · prototype

```
UE_API void FChaosVDRecording::CommitSolverID_AssumesLocked(int32 SolverID)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419372)

<a id="sym-1419471"></a>

## FChaosVDRecording::GetAvailableTrackIDForRemapping

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 690 · function

```
int32 FChaosVDRecording::GetAvailableTrackIDForRemapping()
```

AST · строки 690–693

```
692 Возвращает AvailableTrackIDForRemapping++
```

<a id="sym-1419472"></a>

## FChaosVDRecording::GetCustomDataHandler

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 695 · function

```
FChaosVDCustomFrameData & FChaosVDRecording::GetCustomDataHandler()
```

Границы Ctags · строки 695–698

```
697 Возвращает CustomData
```

<a id="sym-1419473"></a>

## FChaosVDRecording::GetCustomDataHandler

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 700 · function

```
const FChaosVDCustomFrameData & FChaosVDRecording::GetCustomDataHandler() const
```

Границы Ctags · строки 700–703

```
702 Возвращает CustomData
```

<a id="sym-1419474"></a>

## FChaosVDRecording::AddImplicitObject

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 711 · prototype

```
UE_API void FChaosVDRecording::AddImplicitObject(const uint32 ID,const Chaos::FImplicitObject * InImplicitObject)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419373)

Комментарий исходника

```
Adds an Implicit Object to the recording and takes ownership of it
```

<a id="sym-1419475"></a>

## FChaosVDRecording::AddImplicitObject_Internal

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 713 · prototype

```
UE_API void FChaosVDRecording::AddImplicitObject_Internal(const uint32 ID,const Chaos::FConstImplicitObjectPtr & InImplicitObject)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419374)

<a id="sym-1419476"></a>

## FChaosVDRecording::AddKeyFrameNumberForSolver

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 718 · prototype

```
UE_API void FChaosVDRecording::AddKeyFrameNumberForSolver(int32 SolverID,int32 FrameNumber)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419350)

Комментарий исходника

```
Stores a frame number of a solver that is a Key Frame -
These are used when scrubbing to make sure the visualization is in sync with what was recorded
```

<a id="sym-1419477"></a>

## FChaosVDRecording::AddKeyFrameNumberForSolver_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 719 · prototype

```
UE_API void FChaosVDRecording::AddKeyFrameNumberForSolver_AssumesLocked(int32 SolverID,int32 FrameNumber)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419351)

<a id="sym-1419478"></a>

## FChaosVDRecording::GenerateAndStoreKeyframeForSolver_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 720 · prototype

```
UE_API void FChaosVDRecording::GenerateAndStoreKeyframeForSolver_AssumesLocked(int32 SolverID,int32 CurrentFrameNumber,int32 LastKeyFrameNumber)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419352)

<a id="sym-1419479"></a>

## FChaosVDCustomFrameData::GetData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 754 · function

```
TSharedPtr<DataType> FChaosVDCustomFrameData::GetData() const
```

AST · строки 754–762

```
756 Если (const FChaosVDCustomUserDataHandle* FoundDataHandle = CustomDataHandlesByType.Find(DataType::StaticStruct()->GetFName()))
758   Возвращает FoundDataHandle->GetDataAsShared<DataType>()
761 Возвращает nullptr
```

<a id="sym-1419480"></a>

## FChaosVDCustomFrameData::GetOrAddDefaultData

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 765 · function

```
TSharedPtr<DataType> FChaosVDCustomFrameData::GetOrAddDefaultData()
```

AST · строки 765–780

```
767 Объявляет — TSharedPtr<DataType> DataSharedPtr = GetData<DataType>();
768 Если (!DataSharedPtr)
770   Объявляет — TSharedPtr<DataType> CustomData = nullptr;
772   Записывает в CustomData значение MakeShared<DataType>()
774   Вызывает AddData(FChaosVDCustomUserDataHandle::MakeHandle<DataType>(CustomData.ToSharedRef()))
776   Возвращает CustomData
779 Возвращает DataSharedPtr
```

<a id="sym-1419481"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 783 · function

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber(int32 FrameNumber,TArray<int32,TAllocator> & OutSolversID)
```

AST · строки 783–787

```
785 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
786 Возвращает GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked(FrameNumber, OutSolversID)
```

<a id="sym-1419482"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 790 · function

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrameNumber_AssumesLocked(int32 FrameNumber,TArray<int32,TAllocator> & OutSolversID)
```

AST · строки 790–798

```
792 Если (!GameFrames.IsValidIndex(FrameNumber))
794   Завершает вызов без значения
797 Вызывает GetAvailableSolverIDsAtGameFrame_AssumesLocked(GameFrames[FrameNumber], OutSolversID)
```

<a id="sym-1419483"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrame

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 801 · function

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrame(const FChaosVDGameFrameData & GameFrameData,TArray<int32,TAllocator> & OutSolversID)
```

AST · строки 801–805

```
803 Объявляет — FReadScopeLock ReadLock(RecordingDataLock);
804 Вызывает GetAvailableSolverIDsAtGameFrame_AssumesLocked(GameFrameData, OutSolversID)
```

<a id="sym-1419484"></a>

## FChaosVDRecording::GetAvailableSolverIDsAtGameFrame_AssumesLocked

Source/Runtime/Experimental/ChaosVDData/Public/ChaosVDRecording.h, строка 808 · function

```
void FChaosVDRecording::GetAvailableSolverIDsAtGameFrame_AssumesLocked(const FChaosVDGameFrameData & GameFrameData,TArray<int32,TAllocator> & OutSolversID)
```

AST · строки 808–831

```
810 Вызывает OutSolversID.Reserve(RecordedFramesDataPerSolver.Num())
812 Перебор — for (const TPair<int32, TArray<FChaosVDSolverFrameData>>& SolverFramesWithIDPair : RecordedFramesDataPerSolver)
814   Если (SolverFramesWithIDPair.Value.IsEmpty())
816     Переходит к следующей итерации — continue;
819   Если (SolverFramesWithIDPair.Value.Num() == 1 && SolverFramesWithIDPair.Value[0].FrameCycle < GameFrameData.FirstCycle)
821     Вызывает OutSolversID.Add(SolverFramesWithIDPair.Key)
823   Иначе
825     Если (GameFrameData.FirstCycle > SolverFramesWithIDPair.Value[0].FrameCycle && GameFrameData.FirstCycle < SolverFramesWithIDPair.Value.Last().FrameCycle)
827       Вызывает OutSolversID.Add(SolverFramesWithIDPair.Key)
```

<a id="sym-1419485"></a>

## Chaos::FSimpleAerodynamicsSim::FSimpleAerodynamicsSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerodynamicsSystem.cpp, строка 12 · function

```
Chaos::FSimpleAerodynamicsSim::FSimpleAerodynamicsSim(const FSimpleAerodynamicsConfig * SetupIn)
```

AST · строки 12–20

```
12 Инициализирует — : TVehicleSystem< FSimpleAerodynamicsConfig>(SetupIn) , DownforceCoefficient(SetupIn->DownforceCoefficient) , DragCoefficient(SetupIn->DragCoefficient) , DensityOfMedium(RealWorldConsts::AirDensity())
18 Записывает в EffectiveDragConstant значение 0.5f * Setup().AreaMetresSquared * DragCoefficient
19 Записывает в EffectiveLiftConstant значение 0.5f * Setup().AreaMetresSquared * DownforceCoefficient
```

<a id="sym-1419486"></a>

## Chaos::FSimpleAerodynamicsSim::GetCombinedForces

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerodynamicsSystem.cpp, строка 22 · function

```
FVector Chaos::FSimpleAerodynamicsSim::GetCombinedForces(float VelocityIn)
```

AST · строки 22–29

```
25 Объявляет — float Sign = (VelocityIn < 0.0f) ? 1.0f : -1.0f;
26 Объявляет — float CommonSum = DensityOfMedium * VelocityIn * VelocityIn * Sign;
27 Объявляет — FVector CombinedForces(EffectiveDragConstant * CommonSum, 0.f, EffectiveLiftConstant * CommonSum);
28 Возвращает CombinedForces
```

<a id="sym-1419487"></a>

## Chaos::FAerofoil::FAerofoil

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 12 · function

```
Chaos::FAerofoil::FAerofoil(const FAerofoilConfig * SetupIn)
```

AST · строки 12–20

```
12 Инициализирует — : TVehicleSystem<FAerofoilConfig>(SetupIn) , CurrentAirDensity(RealWorldConsts::AirDensity()) , AngleOfAttack(0.f) , ControlSurfaceAngle(0.f) , AirflowNormal(FVector::ZeroVector) , AerofoilId(0)
18 Пустое тело функции.
```

<a id="sym-1419488"></a>

## Chaos::FAerofoil::CalcAngleOfAttackDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 22 · function

```
float Chaos::FAerofoil::CalcAngleOfAttackDegrees(const FVector & UpAxis,const FVector & InAirflowVector)
```

AST · строки 22–26

```
24 Объявляет — float fMag = FVector::DotProduct(UpAxis, InAirflowVector);
25 Возвращает RadToDeg(FMath::Asin(fMag))
```

<a id="sym-1419489"></a>

## Chaos::FAerofoil::CalcLiftCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 28 · function

```
float Chaos::FAerofoil::CalcLiftCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

AST · строки 28–39

```
30 Объявляет — float PeakValue = 2.0f;
31 Объявляет — float TotalAngle = InAngleOfAttack + InControlSurfaceAngle;
33 Если (FMath::Abs(TotalAngle) > (Setup().StallAngle * 2.0f))
35   Возвращает 0.0f
38 Возвращает FMath::Sin(TotalAngle * (PI * 0.5f) / Setup().StallAngle) * PeakValue
```

<a id="sym-1419490"></a>

## Chaos::FAerofoil::CalcDragCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 41 · function

```
float Chaos::FAerofoil::CalcDragCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

AST · строки 41–55

```
43 Если (InAngleOfAttack > 90.f)
45   Записывает в InAngleOfAttack значение 180.f - InAngleOfAttack
48 Если (InAngleOfAttack < -90.f)
50   Записывает в InAngleOfAttack значение -180.f - InAngleOfAttack
53 Объявляет — float Value = (InAngleOfAttack + InControlSurfaceAngle) / (Setup().StallAngle + FMath::Abs(InControlSurfaceAngle));
54 Возвращает (0.05f + Value * Value)
```

<a id="sym-1419491"></a>

## Chaos::FAerofoil::CalcCentreOfLift

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 57 · function

```
float Chaos::FAerofoil::CalcCentreOfLift()
```

AST · строки 57–67

```
60 Если (AngleOfAttack > Setup().StallAngle)
62   Возвращает (AngleOfAttack - Setup().StallAngle) * 10.0f + 20.0f
66 Возвращает (Setup().StallAngle - AngleOfAttack) * 20.0f / Setup().StallAngle + 20.0f
```

<a id="sym-1419492"></a>

## Chaos::FAerofoil::CalcDynamicPressure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 69 · function

```
float Chaos::FAerofoil::CalcDynamicPressure(float VelocitySqr,float InAltitude)
```

AST · строки 69–85

```
71 Объявляет — float AltitudeMultiplierEffect = 1.0f;
84 Возвращает AltitudeMultiplierEffect * 0.5f * CurrentAirDensity * VelocitySqr
```

<a id="sym-1419493"></a>

## Chaos::FAerofoil::GetCenterOfLiftOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 87 · function

```
FVector Chaos::FAerofoil::GetCenterOfLiftOffset()
```

AST · строки 87–97

```
89 Объявляет — float X = 0.0f;
91 Если (Setup().Type == EAerofoilType::Wing)
93   Записывает в X значение (CalcCentreOfLift() - 50.0f) / 100.0f
96 Возвращает Setup().Offset + FVector(X, 0.0f, 0.0f)
```

<a id="sym-1419494"></a>

## Chaos::FAerofoil::GetForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/AerofoilSystem.cpp, строка 99 · function

```
FVector Chaos::FAerofoil::GetForce(FTransform & BodyTransform,const FVector & v,float Altitude,float DeltaTime)
```

AST · строки 99–132

```
101 Объявляет — FVector Force(0.0f, 0.0f, 0.0f);
103 Объявляет — float AirflowMagnitudeSqr = v.SizeSquared();
106 Если (FMath::Abs(AirflowMagnitudeSqr) < SMALL_NUMBER)
108   Возвращает Force
112 Записывает в AirflowNormal значение -v
113 Вызывает AirflowNormal.Normalize()
116 Записывает в AngleOfAttack значение CalcAngleOfAttackDegrees(Setup().UpAxis, AirflowNormal)
119 Объявляет — float TotalControlAngle = ControlSurfaceAngle + Setup().Camber;
122 Объявляет — float Common = Setup().Area * CalcDynamicPressure(AirflowMagnitudeSqr, Altitude);
125 Объявляет — float LiftCoef = CalcLiftCoefficient(AngleOfAttack, TotalControlAngle) * Setup().LiftMultiplier;
126 Объявляет — float DragCoef = CalcDragCoefficient(AngleOfAttack, TotalControlAngle) * Setup().DragMultiplier;
129 Записывает в Force значение Setup().UpAxis * (Common * LiftCoef) + AirflowNormal * (Common * DragCoef)
131 Возвращает Force
```

<a id="sym-1419495"></a>

## Chaos::FTorqueControlSim::FTorqueControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ArcadeSystem.cpp, строка 12 · function

```
Chaos::FTorqueControlSim::FTorqueControlSim(const FTorqueControlConfig * SetupIn)
```

AST · строки 12–16

```
13 Инициализирует — : TVehicleSystem<FTorqueControlConfig>(SetupIn)
14 Пустое тело функции.
```

<a id="sym-1419496"></a>

## Chaos::FTargetRotationControlSim::FTargetRotationControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ArcadeSystem.cpp, строка 18 · function

```
Chaos::FTargetRotationControlSim::FTargetRotationControlSim(const FTargetRotationControlConfig * SetupIn)
```

AST · строки 18–22

```
19 Инициализирует — : TVehicleSystem<FTargetRotationControlConfig>(SetupIn)
20 Пустое тело функции.
```

<a id="sym-1419497"></a>

## Chaos::FStabilizeControlSim::FStabilizeControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ArcadeSystem.cpp, строка 24 · function

```
Chaos::FStabilizeControlSim::FStabilizeControlSim(const FStabilizeControlConfig * SetupIn)
```

AST · строки 24–28

```
25 Инициализирует — : TVehicleSystem<FStabilizeControlConfig>(SetupIn)
26 Пустое тело функции.
```

<a id="sym-1419498"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ChaosVehiclesCoreModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FChaosVehiclesCoreModule,ChaosVehiclesCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1419499"></a>

## Chaos::FSimpleEngineSim::FSimpleEngineSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/EngineSystem.cpp, строка 13 · function

```
Chaos::FSimpleEngineSim::FSimpleEngineSim(const FSimpleEngineConfig * StaticDataIn)
```

AST · строки 13–27

```
13 Инициализирует — : TVehicleSystem<FSimpleEngineConfig>(StaticDataIn) , MaxTorque(Setup().MaxTorque) , ThrottlePosition(0.f) , TargetSpeed(0.f) , CurrentRPM(0.f) , DriveTorque(0.f) , EngineIdleSpeed(RPMToOmega(Setup().EngineIdleRPM)) , MaxEngineSpeed(RPMToOmega(Setup().MaxRPM)) , EngineStarted(true) , FreeRunning(false) , Omega(0.f) , RevRate(0.)
25 Пустое тело функции.
```

<a id="sym-1419500"></a>

## Chaos::FSimpleEngineSim::GetTorqueFromRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/EngineSystem.cpp, строка 29 · function

```
float Chaos::FSimpleEngineSim::GetTorqueFromRPM(float RPM,bool LimitToIdle)
```

AST · строки 29–42

```
31 Если (!EngineStarted || (FMath::Abs(RPM - Setup().MaxRPM) < 1.0f) || Setup().MaxRPM == 0)
33   Возвращает 0.f
36 Если (LimitToIdle)
38   Записывает в RPM значение FMath::Clamp(RPM, (float)Setup().EngineIdleRPM, (float)Setup().MaxRPM)
41 Возвращает Setup().TorqueCurve.GetValue(RPM, Setup().MaxRPM, MaxTorque)
```

<a id="sym-1419501"></a>

## Chaos::FSimpleEngineSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/EngineSystem.cpp, строка 44 · function

```
void Chaos::FSimpleEngineSim::Simulate(float DeltaTime)
```

AST · строки 44–76

```
46 Если (!EngineStarted)
48   Завершает вызов без значения
51 Если (FreeRunning)
53   Объявляет — float PrevOmega = Omega;
54   Обновляет Omega операцией += с GetEngineTorque() * DeltaTime / Setup().EngineRevUpMOI
56   Объявляет — float Decel = Setup().EngineRevDownRate * Sqr((Omega - 0.5f*EngineIdleSpeed) / MaxEngineSpeed);
57   Обновляет Omega операцией -= с Decel * DeltaTime
59   Записывает в RevRate значение (Omega - PrevOmega) / DeltaTime
61 Иначе
63   Объявляет — float PrevOmega = Omega;
64   Обновляет Omega операцией += с (TargetSpeed - Omega) * 4.0f * DeltaTime
65   Записывает в RevRate значение (Omega - PrevOmega) / DeltaTime
69 Если (Omega < EngineIdleSpeed)
71   Записывает в Omega значение EngineIdleSpeed
75 Записывает в CurrentRPM значение OmegaToRPM(Omega)
```

<a id="sym-1419502"></a>

## Chaos::FAerofoilSimModule::FAerofoilSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 13 · function

```
Chaos::FAerofoilSimModule::FAerofoilSimModule(const FAerofoilSettings & Settings)
```

AST · строки 13–20

```
13 Инициализирует — : TSimModuleSettings<FAerofoilSettings>(Settings) , CurrentAirDensity(RealWorldConsts::AirDensity()) , AngleOfAttack(0.f) , ControlSurfaceAngle(0.f) , AirflowNormal(FVector::ZeroVector) , AerofoilId(0)
19 Пустое тело функции.
```

<a id="sym-1419503"></a>

## Chaos::FAerofoilSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 22 · function

```
void Chaos::FAerofoilSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 22–46

```
24 Объявляет — float Altitude = Inputs.VehicleWorldTransform.GetLocation().Z;
26 Выбор ветви — switch (Setup().Type)
28   Ветка EAerofoil::Elevator
29     Записывает в ControlSurfaceAngle значение Inputs.GetControls().GetMagnitude(PitchControlName) * Setup().MaxControlAngle
30     Выходит из ближайшего цикла или switch — break;
32   Ветка EAerofoil::Rudder
33     Записывает в ControlSurfaceAngle значение Inputs.GetControls().GetMagnitude(YawControlName) * Setup().MaxControlAngle
34     Выходит из ближайшего цикла или switch — break;
36   Ветка EAerofoil::Wing
37     Записывает в ControlSurfaceAngle значение Inputs.GetControls().GetMagnitude(RollControlName) * Setup().MaxControlAngle
38     Выходит из ближайшего цикла или switch — break;
42 Объявляет — FVector LocalForce = GetForce(LocalLinearVelocity * CmToMScaling(), CmToM(Altitude), DeltaTime);
43 Объявляет — FVector LocalOffset = GetCenterOfLiftOffset() * MToCmScaling();
45 Вызывает AddLocalForceAtPosition(LocalForce * MToCmScaling(), LocalOffset, true, false, false, FColor::Yellow)
```

<a id="sym-1419504"></a>

## Chaos::FAerofoilSimModule::CalcAngleOfAttackDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 48 · function

```
float Chaos::FAerofoilSimModule::CalcAngleOfAttackDegrees(const FVector & UpAxis,const FVector & InAirflowVector)
```

AST · строки 48–52

```
50 Объявляет — float fMag = FVector::DotProduct(UpAxis, InAirflowVector);
51 Возвращает RadToDeg(FMath::Asin(fMag))
```

<a id="sym-1419505"></a>

## Chaos::FAerofoilSimModule::CalcLiftCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 54 · function

```
float Chaos::FAerofoilSimModule::CalcLiftCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

AST · строки 54–65

```
56 Объявляет — float PeakValue = 2.0f;
57 Объявляет — float TotalAngle = InAngleOfAttack + InControlSurfaceAngle;
59 Если (FMath::Abs(TotalAngle) > (Setup().StallAngle * 2.0f))
61   Возвращает 0.0f
64 Возвращает FMath::Sin(TotalAngle * (PI * 0.5f) / Setup().StallAngle) * PeakValue
```

<a id="sym-1419506"></a>

## Chaos::FAerofoilSimModule::CalcDragCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 67 · function

```
float Chaos::FAerofoilSimModule::CalcDragCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

AST · строки 67–81

```
69 Если (InAngleOfAttack > 90.f)
71   Записывает в InAngleOfAttack значение 180.f - InAngleOfAttack
74 Если (InAngleOfAttack < -90.f)
76   Записывает в InAngleOfAttack значение -180.f - InAngleOfAttack
79 Объявляет — float Value = (InAngleOfAttack + InControlSurfaceAngle) / (Setup().StallAngle + FMath::Abs(InControlSurfaceAngle));
80 Возвращает (0.05f + Value * Value)
```

<a id="sym-1419507"></a>

## Chaos::FAerofoilSimModule::CalcCentreOfLift

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 83 · function

```
float Chaos::FAerofoilSimModule::CalcCentreOfLift()
```

AST · строки 83–93

```
86 Если (AngleOfAttack > Setup().StallAngle)
88   Возвращает (AngleOfAttack - Setup().StallAngle) * 10.0f + 20.0f
92 Возвращает (Setup().StallAngle - AngleOfAttack) * 20.0f / Setup().StallAngle + 20.0f
```

<a id="sym-1419508"></a>

## Chaos::FAerofoilSimModule::CalcDynamicPressure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 95 · function

```
float Chaos::FAerofoilSimModule::CalcDynamicPressure(float VelocitySqr,float InAltitude)
```

AST · строки 95–100

```
97 Объявляет — float AltitudeMultiplierEffect = 1.0f;
99 Возвращает AltitudeMultiplierEffect * 0.5f * CurrentAirDensity * VelocitySqr
```

<a id="sym-1419509"></a>

## Chaos::FAerofoilSimModule::GetCenterOfLiftOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 102 · function

```
FVector Chaos::FAerofoilSimModule::GetCenterOfLiftOffset()
```

AST · строки 102–112

```
104 Объявляет — float X = 0.0f;
106 Если (Setup().Type == EAerofoil::Wing)
108   Записывает в X значение (CalcCentreOfLift() - 50.0f) / 100.0f
111 Возвращает Setup().Offset + FVector(X, 0.0f, 0.0f)
```

<a id="sym-1419510"></a>

## Chaos::FAerofoilSimModule::GetForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 114 · function

```
FVector Chaos::FAerofoilSimModule::GetForce(const FVector & v,float Altitude,float DeltaTime)
```

AST · строки 114–147

```
116 Объявляет — FVector Force(0.0f, 0.0f, 0.0f);
118 Объявляет — float AirflowMagnitudeSqr = v.SizeSquared();
121 Если (FMath::Abs(AirflowMagnitudeSqr) < SMALL_NUMBER)
123   Возвращает Force
127 Записывает в AirflowNormal значение -v
128 Вызывает AirflowNormal.Normalize()
131 Записывает в AngleOfAttack значение CalcAngleOfAttackDegrees(Setup().ForceAxis, AirflowNormal)
134 Объявляет — float TotalControlAngle = ControlSurfaceAngle + Setup().Camber;
137 Объявляет — float Common = Setup().Area * CalcDynamicPressure(AirflowMagnitudeSqr, Altitude);
140 Объявляет — float LiftCoef = CalcLiftCoefficient(AngleOfAttack, TotalControlAngle) * Setup().LiftMultiplier;
141 Объявляет — float DragCoef = CalcDragCoefficient(AngleOfAttack, TotalControlAngle) * Setup().DragMultiplier;
144 Записывает в Force значение Setup().ForceAxis * (Common * LiftCoef) + AirflowNormal * (Common * DragCoef)
146 Возвращает Force
```

<a id="sym-1419511"></a>

## Chaos::FAerofoilSimModule::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 149 · function

```
void Chaos::FAerofoilSimModule::Animate()
```

AST · строки 149–165

```
151 Записывает в AnimationData.AnimFlags значение EAnimationFlags::AnimateRotation
152 Записывает в AnimationData.CombinedRotation значение FQuat(Setup().ControlRotationAxis, FMath::DegreesToRadians(ControlSurfaceAngle) * Setup().AnimationMagnitudeMultiplier)
154 Выбор ветви — switch (Setup().Type)
156   Ветка EAerofoil::Wing
157   Ветка EAerofoil::Elevator
158     Записывает в AnimationData.AnimationRotOffset.Pitch значение ControlSurfaceAngle * Setup().AnimationMagnitudeMultiplier
159     Выходит из ближайшего цикла или switch — break;
161   Ветка EAerofoil::Rudder
162     Записывает в AnimationData.AnimationRotOffset.Yaw значение ControlSurfaceAngle * Setup().AnimationMagnitudeMultiplier
163     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1419512"></a>

## Chaos::FAerofoilOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 168 · function

```
void Chaos::FAerofoilOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

AST · строки 168–173

```
170 Вызывает check(SimModule->IsSimType<class FAerofoilSimModule>())
172 Вызывает FSimOutputData::FillOutputState(SimModule)
```

<a id="sym-1419513"></a>

## Chaos::FAerofoilOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 175 · function

```
void Chaos::FAerofoilOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

Передаёт управление FSimOutputData::Lerp с аргументами InCurrent, InNext, Alpha. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает FSimOutputData::Lerp(InCurrent, InNext, Alpha)
```

<a id="sym-1419514"></a>

## Chaos::FAerofoilOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AerofoilModule.cpp, строка 181 · function

```
FString Chaos::FAerofoilOutputData::ToString()
```

AST · строки 181–185

```
183 Возвращает FString::Printf(TEXT("%s") , *DebugString)
```

<a id="sym-1419515"></a>

## Chaos::FAxleSimModule::FAxleSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AxleModule.cpp, строка 14 · function

```
Chaos::FAxleSimModule::FAxleSimModule(const FAxleSettings & Settings)
```

AST · строки 14–18

```
15 Инициализирует — : TSimModuleSettings<FAxleSettings>(Settings)
16 Пустое тело функции.
```

<a id="sym-1419516"></a>

## Chaos::FAxleSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/AxleModule.cpp, строка 20 · function

```
void Chaos::FAxleSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 20–25

```
22 Объявляет — float BrakeTorque = 0.0f;
23 Вызывает TransmitTorque(VehicleModuleSystem, DriveTorque, BrakeTorque)
24 Вызывает IntegrateAngularVelocity(DeltaTime, Setup().AxleInertia)
```

<a id="sym-1419517"></a>

## Chaos::FChassisSimModule::FChassisSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ChassisModule.cpp, строка 13 · function

```
Chaos::FChassisSimModule::FChassisSimModule(const FChassisSettings & Settings)
```

AST · строки 13–17

```
14 Инициализирует — : TSimModuleSettings<FChassisSettings>(Settings)
15 Пустое тело функции.
```

<a id="sym-1419518"></a>

## Chaos::FChassisSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ChassisModule.cpp, строка 19 · function

```
void Chaos::FChassisSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 19–31

```
21 Объявляет — FVector VelocityMs = Chaos::CmToM(LocalLinearVelocity);
22 Объявляет — float DragForceMagnitude = -VelocityMs.SizeSquared() * Setup().DensityOfMedium * 0.5f * Setup().AreaMetresSquared * Setup().DragCoefficient * Chaos::MToCmScaling();
23 Объявляет — FVector ForceVector = LocalLinearVelocity.GetSafeNormal() * DragForceMagnitude;
24 Обновляет ForceVector.X операцией *= с Setup().XAxisMultiplier
25 Обновляет ForceVector.Y операцией *= с Setup().YAxisMultiplier
26 Вызывает AddLocalForce(ForceVector)
28 Объявляет — float Value = Setup().AngularDamping * Chaos::MToCmScaling();
29 Объявляет — FVector Torque = LocalAngularVelocity * -Value;
30 Вызывает AddLocalTorque(Torque)
```

<a id="sym-1419519"></a>

## Chaos::FClutchSimModule::FClutchSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ClutchModule.cpp, строка 13 · function

```
Chaos::FClutchSimModule::FClutchSimModule(const FClutchSettings & Settings)
```

AST · строки 13–16

```
13 Инициализирует — : TSimModuleSettings<FClutchSettings>(Settings) , ClutchValue(0.f)
15 Пустое тело функции.
```

<a id="sym-1419520"></a>

## Chaos::FClutchSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ClutchModule.cpp, строка 18 · function

```
void Chaos::FClutchSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 18–49

```
30 Записывает в ClutchValue значение (1.0f - Inputs.GetControls().GetMagnitude(ClutchControlName)) * Setup().ClutchStrength
32 Объявляет — FTorqueSimModule* Parent = static_cast<FTorqueSimModule*>(GetParent());
33 Объявляет — FTorqueSimModule* Child = static_cast<FTorqueSimModule*>(GetFirstChild());
35 Если (Parent && Child)
37   Объявляет — float EngineSpeed = Parent->GetAngularVelocity();
38   Объявляет — float TransmissionSpeed = Child->GetAngularVelocity();
41   Объявляет — float AngularVelocityDifference = EngineSpeed - TransmissionSpeed;
43   Вызывает Parent->AddAngularVelocity(-AngularVelocityDifference * 0.1f)
44   Вызывает Child->AddAngularVelocity(AngularVelocityDifference * 0.1f)
46   Объявляет — float BrakeTorque = 0.0f;
47   Вызывает TransmitTorque(VehicleModuleSystem, DriveTorque, BrakeTorque, 1.0f, ClutchValue)
```

<a id="sym-1419521"></a>

## Chaos::FClutchSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ClutchModule.cpp, строка 51 · function

```
bool Chaos::FClutchSimModule::GetDebugString(FString & StringOut) const
```

AST · строки 51–58

```
53 Вызывает FTorqueSimModule::GetDebugString(StringOut)
54 Обновляет StringOut операцией += с FString::Format(TEXT("Value {0}") , { ClutchValue })
56 Возвращает true
```

<a id="sym-1419522"></a>

## FDeferredForcesModular::GetParticleFromUniqueIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 24 · function

```
Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticleFromUniqueIndex(int32 ParticleUniqueIdx,const TArray<Chaos::FPBDRigidParticleHandle * > & Particles) const
```

AST · строки 24–38

```
26 Перебор — for (Chaos::FPBDRigidParticleHandle* Particle : Particles)
28   Если (Particle && Particle->UniqueIdx().IsValid())
30     Если (ParticleUniqueIdx == Particle->UniqueIdx().Idx)
32       Возвращает Particle
37 Возвращает nullptr
```

<a id="sym-1419523"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 41 · function

```
Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(FGeometryCollectionPhysicsProxy * Proxy,int TransformIndex,int32 ParticleIdx,const FVector & PositionalOffset,const TManagedArray<FTransform> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent,FTransform & TransformOut)
```

AST · строки 41–69

```
51 Объявляет — Chaos::FPBDRigidParticleHandle* SimParticle = Proxy->GetParticle_Internal(TransformIndex);
52 Объявляет — Chaos::FPBDRigidClusteredParticleHandle* SimClusterParticle = Proxy->GetSolverClusterHandle_Internal(TransformIndex);
54 Если (SimParticle && !SimParticle->Disabled())
56   Записывает в TransformOut значение FTransform::Identity
57   Вызывает TransformOut.AddToTranslation(PositionalOffset)
58   Возвращает SimParticle
60 Иначе
60   Если (SimClusterParticle && !SimClusterParticle->Disabled())
62     Вызывает TransformOut.SetLocation(CollectionMassToLocal[Parent[TransformIndex]].InverseTransformPosition(Transforms[TransformIndex].GetLocation() + PositionalOffset))
63     Вызывает TransformOut.SetRotation(Transforms[TransformIndex].GetRotation())
65     Возвращает SimClusterParticle
68 Возвращает nullptr
```

<a id="sym-1419524"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 72 · function

```
Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(FGeometryCollectionPhysicsProxy * Proxy,int TransformIndex,int32 ParticleIdx,const FVector & PositionalOffset,const FTransform & Transform,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent,FTransform & TransformOut)
```

AST · строки 72–100

```
82 Объявляет — Chaos::FPBDRigidParticleHandle* SimParticle = Proxy->GetParticle_Internal(TransformIndex);
83 Объявляет — Chaos::FPBDRigidClusteredParticleHandle* SimClusterParticle = Proxy->GetSolverClusterHandle_Internal(TransformIndex);
85 Если (SimParticle && !SimParticle->Disabled())
87   Записывает в TransformOut значение FTransform::Identity
88   Вызывает TransformOut.AddToTranslation(PositionalOffset)
89   Возвращает SimParticle
91 Иначе
91   Если (SimClusterParticle && !SimClusterParticle->Disabled())
93     Вызывает TransformOut.SetLocation(CollectionMassToLocal[Parent[TransformIndex]].InverseTransformPosition(Transform.GetLocation() + PositionalOffset))
94     Вызывает TransformOut.SetRotation(Transform.GetRotation())
96     Возвращает SimClusterParticle
99 Возвращает nullptr
```

<a id="sym-1419525"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 102 · function

```
Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(const FTransform & OffsetTransform,FGeometryCollectionPhysicsProxy * Proxy,int TransformIndex,const FVector & PositionalOffset,FTransform & TransformOut)
```

AST · строки 102–142

```
108 Объявляет — using namespace Chaos;
110 Объявляет — const int SingleChassisIndex = 0;
111 Записывает в TransformOut значение FTransform::Identity
113 Объявляет — Chaos::FPBDRigidClusteredParticleHandle* ClusterParticle = Proxy->GetSolverClusterHandle_Internal(SingleChassisIndex);
114 Объявляет — Chaos::FPBDRigidParticleHandle* Child = Proxy->GetParticle_Internal(TransformIndex);
115 Объявляет — FRigidTransform3 Frame = FRigidTransform3::Identity;
117 Если (ClusterParticle != nullptr && Child != nullptr)
119   Объявляет — const FRigidTransform3 ClusterWorldTM(ClusterParticle->GetX(), ClusterParticle->GetR());
121   Вызывает Proxy->GetParticle_Internal(TransformIndex)
123   Если (FPBDRigidClusteredParticleHandle* ClusterChild = Child->CastToClustered(); ClusterChild && ClusterChild->IsChildToParentLocked())
125     Записывает в Frame значение ClusterChild->ChildToParent()
127   Иначе
131     Объявляет — const FRigidTransform3 ChildWorldTM(Child->GetX(), Child->GetR());
132     Записывает в Frame значение ChildWorldTM.GetRelativeTransform(ClusterWorldTM)
133     Вызывает Frame.SetLocation(Frame.GetLocation() + OffsetTransform.TransformVector(PositionalOffset))
140 Вызывает TransformOut.SetTranslation(Frame.GetTranslation())
141 Возвращает ClusterParticle
```

<a id="sym-1419526"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 144 · function

```
Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(const FTransform & OffsetTransform,TArray<Chaos::FPBDRigidParticleHandle * > & Particles,TArray<Chaos::FPBDRigidClusteredParticleHandle * > & ClusterParticles,int32 ParticleIdx,const FVector & PositionalOffset,FTransform & TransformOut)
```

AST · строки 144–179

```
151 Объявляет — using namespace Chaos;
153 Вызывает ensure(ClusterParticles.Num() == 1)
154 Объявляет — const int SingleChassisIndex = 0;
155 Записывает в TransformOut значение FTransform::Identity
157 Объявляет — const FRigidTransform3 ClusterWorldTM(ClusterParticles[SingleChassisIndex]->GetX(), ClusterParticles[SingleChassisIndex]->GetR());
158 Объявляет — FRigidTransform3 Frame = FRigidTransform3::Identity;
160 Если (Chaos::FPBDRigidParticleHandle* Child = GetParticleFromUniqueIndex(ParticleIdx, Particles))
162   Если (FPBDRigidClusteredParticleHandle* ClusterChild = Child->CastToClustered(); ClusterChild && ClusterChild->IsChildToParentLocked())
164     Записывает в Frame значение ClusterChild->ChildToParent()
166   Иначе
170     Объявляет — const FRigidTransform3 ChildWorldTM(Child->GetX(), Child->GetR());
171     Записывает в Frame значение ChildWorldTM.GetRelativeTransform(ClusterWorldTM)
172     Вызывает Frame.SetLocation(Frame.GetLocation() + OffsetTransform.TransformVector(PositionalOffset))
177 Вызывает TransformOut.SetTranslation(Frame.GetTranslation())
178 Возвращает ClusterParticles[SingleChassisIndex]
```

<a id="sym-1419527"></a>

## FDeferredForcesModular::GetClusterParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 181 · function

```
Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetClusterParticle(TArray<Chaos::FPBDRigidClusteredParticleHandle * > & ClusterParticles)
```

AST · строки 181–187

```
183 Объявляет — using namespace Chaos;
184 Вызывает ensure(ClusterParticles.Num() == 1)
185 Объявляет — const int SingleChassisIndex = 0;
186 Возвращает ClusterParticles[SingleChassisIndex]
```

<a id="sym-1419528"></a>

## FDeferredForcesModular::ApplyTemplate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 190 · function

```
void FDeferredForcesModular::ApplyTemplate(FGeometryCollectionPhysicsProxy * Proxy,const TManagedArray<TransformType> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent)
```

AST · строки 190–229

```
195 Если (!GCoreModularVehicleDebugParams.DisableForces)
197   Объявляет — FTransform RelativeTransform;
198   Перебор — for (const FApplyForceData& Data : ApplyForceDatas)
200     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Proxy, Data.TransformIndex, Data.ParticleIdx, FVector::ZeroVector, FTransform(Transforms[Data.TransformIndex]), CollectionMassToLocal, Parent, RelativeTransform);
201     Если (RigidHandle)
203       Вызывает AddForce(RigidHandle, Data, RelativeTransform)
207   Перебор — for (const FApplyForceAtPositionData& Data : ApplyForceAtPositionDatas)
209     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Proxy, Data.TransformIndex, Data.ParticleIdx, Data.Position, FTransform(Transforms[Data.TransformIndex]), CollectionMassToLocal, Parent, RelativeTransform);
210     Если (RigidHandle)
212       Вызывает AddForceAtPosition(RigidHandle, Data, RelativeTransform)
216   Перебор — for (const FAddTorqueInRadiansData& Data : ApplyTorqueDatas)
218     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Proxy, Data.TransformIndex, Data.ParticleIdx, FVector::ZeroVector, FTransform(Transforms[Data.TransformIndex]), CollectionMassToLocal, Parent, RelativeTransform);
219     Если (RigidHandle)
221       Вызывает AddTorque(RigidHandle, Data, RelativeTransform)
226 Вызывает ApplyForceDatas.Empty()
227 Вызывает ApplyForceAtPositionDatas.Empty()
228 Вызывает ApplyTorqueDatas.Empty()
```

<a id="sym-1419529"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 231 · function

```
void FDeferredForcesModular::Apply(FGeometryCollectionPhysicsProxy * Proxy,const TManagedArray<FTransform> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent)
```

Передаёт управление ApplyTemplate с аргументами Proxy, Transforms, CollectionMassToLocal, Parent. Сам вызов записан как отдельная инструкция.

AST · строки 231–237

```
236 Вызывает ApplyTemplate(Proxy, Transforms, CollectionMassToLocal, Parent)
```

<a id="sym-1419530"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 239 · function

```
void FDeferredForcesModular::Apply(FGeometryCollectionPhysicsProxy * Proxy,const TManagedArray<FTransform3f> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent)
```

Передаёт управление ApplyTemplate с аргументами Proxy, Transforms, CollectionMassToLocal, Parent. Сам вызов записан как отдельная инструкция.

AST · строки 239–245

```
244 Вызывает ApplyTemplate(Proxy, Transforms, CollectionMassToLocal, Parent)
```

<a id="sym-1419531"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 248 · function

```
void FDeferredForcesModular::Apply(FGeometryCollectionPhysicsProxy * Proxy)
```

AST · строки 248–284

```
250 Если (!GCoreModularVehicleDebugParams.DisableForces)
252   Объявляет — FTransform RelativeTransform;
253   Перебор — for (const FApplyForceData& Data : ApplyForceDatas)
255     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Data.OffsetTransform, Proxy, Data.TransformIndex, FVector::ZeroVector, RelativeTransform);
256     Если (RigidHandle)
258       Вызывает AddForce(RigidHandle, Data, RelativeTransform)
262   Перебор — for (const FApplyForceAtPositionData& Data : ApplyForceAtPositionDatas)
264     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Data.OffsetTransform, Proxy, Data.TransformIndex, Data.Position, RelativeTransform);
265     Если (RigidHandle)
267       Вызывает AddForceAtPosition(RigidHandle, Data, RelativeTransform)
271   Перебор — for (const FAddTorqueInRadiansData& Data : ApplyTorqueDatas)
273     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Data.OffsetTransform, Proxy, Data.TransformIndex, FVector::ZeroVector, RelativeTransform);
274     Если (RigidHandle)
276       Вызывает AddTorque(RigidHandle, Data, RelativeTransform)
281 Вызывает ApplyForceDatas.Empty()
282 Вызывает ApplyForceAtPositionDatas.Empty()
283 Вызывает ApplyTorqueDatas.Empty()
```

<a id="sym-1419532"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 286 · function

```
void FDeferredForcesModular::Apply(TArray<Chaos::FPBDRigidParticleHandle * > & Particles,TArray<Chaos::FPBDRigidClusteredParticleHandle * > & ClusterParticles)
```

AST · строки 286–334

```
289 Если (!GCoreModularVehicleDebugParams.DisableForces)
291   Объявляет — FTransform RelativeTransform;
292   Перебор — for (const FApplyForceData& Data : ApplyForceDatas)
294     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Data.OffsetTransform, Particles, ClusterParticles, Data.ParticleIdx, FVector::ZeroVector, RelativeTransform);
295     Если (RigidHandle)
297       Вызывает AddForce(RigidHandle, Data, RelativeTransform)
301   Перебор — for (const FApplyForceAtPositionData& Data : ApplyForceAtCOMDatas)
303     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetClusterParticle(ClusterParticles);
304     Если (RigidHandle)
306       Вызывает AddForceAtCOM(RigidHandle, Data)
311   Перебор — for (const FApplyForceAtPositionData& Data : ApplyForceAtPositionDatas)
313     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Data.OffsetTransform, Particles, ClusterParticles, Data.ParticleIdx, Data.Position, RelativeTransform);
314     Если (RigidHandle)
316       Вызывает AddForceAtPosition(RigidHandle, Data, RelativeTransform)
320   Перебор — for (const FAddTorqueInRadiansData& Data : ApplyTorqueDatas)
322     Объявляет — Chaos::FPBDRigidParticleHandle* RigidHandle = GetParticle(Data.OffsetTransform, Particles, ClusterParticles, Data.ParticleIdx, FVector::ZeroVector, RelativeTransform);
323     Если (RigidHandle)
325       Вызывает AddTorque(RigidHandle, Data, RelativeTransform)
330 Вызывает ApplyForceDatas.Empty()
331 Вызывает ApplyForceAtCOMDatas.Empty()
332 Вызывает ApplyForceAtPositionDatas.Empty()
333 Вызывает ApplyTorqueDatas.Empty()
```

<a id="sym-1419533"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 336 · function

```
void FDeferredForcesModular::Apply(Chaos::FPBDRigidParticleHandle * RigidHandle)
```

AST · строки 336–379

```
338 Если (!GCoreModularVehicleDebugParams.DisableForces)
340   Объявляет — FTransform RelativeTransform;
342   Перебор — for (const FApplyForceData& Data : ApplyForceDatas)
344     Если (RigidHandle)
346       Вызывает AddForce(RigidHandle, Data, RelativeTransform)
350   Перебор — for (const FApplyForceAtPositionData& Data : ApplyForceAtCOMDatas)
352     Если (RigidHandle)
354       Вызывает AddForceAtCOM(RigidHandle, Data)
358   Перебор — for (const FApplyForceAtPositionData& Data : ApplyForceAtPositionDatas)
360     Если (RigidHandle)
362       Вызывает AddForceAtPosition(RigidHandle, Data, RelativeTransform)
366   Перебор — for (const FAddTorqueInRadiansData& Data : ApplyTorqueDatas)
368     Если (RigidHandle)
370       Вызывает AddTorque(RigidHandle, Data, RelativeTransform)
375 Вызывает ApplyForceDatas.Empty()
376 Вызывает ApplyForceAtCOMDatas.Empty()
377 Вызывает ApplyForceAtPositionDatas.Empty()
378 Вызывает ApplyTorqueDatas.Empty()
```

<a id="sym-1419534"></a>

## AddForce_Implementation

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 381 · function

```
void AddForce_Implementation(Chaos::FPBDRigidParticleHandle * RigidHandle,const FTransform & ParticleOffsetTransform,const FVector & LocalForce,const FTransform & OffsetTransform,bool bLevelSlope,const FColor & DebugColor)
```

AST · строки 381–428

```
383 Объявляет — const Chaos::FVec3 WorldCOM = Chaos::FParticleUtilitiesGT::GetCoMWorldPosition(RigidHandle);
386 Объявляет — const FTransform WorldTM(RigidHandle->GetR(), RigidHandle->GetX());
387 Объявляет — Chaos::FVec3 Position = WorldTM.TransformPosition(OffsetTransform.GetLocation());
388 Объявляет — Chaos::FVec3 Force = WorldTM.TransformVector(ParticleOffsetTransform.TransformVector(OffsetTransform.TransformVector(LocalForce)));
391 Если (bLevelSlope && WorldTM.GetUnitAxis(EAxis::Z).Z > GCoreModularVehicleDebugParams.LevelSlopeThreshold)
393   Объявляет — static float ValueToUse = 0.5f;
394   Записывает в Force.X значение ValueToUse
395   Записывает в Force.Y значение ValueToUse
398 Объявляет — Chaos::FVec3 Arm = Position - WorldCOM;
400 Объявляет — Chaos::FVec3 WorldTorque = Chaos::FVec3::CrossProduct(Arm, Force);
401 Объявляет — Chaos::FPBDRigidParticleHandle *RP = RigidHandle->CastToRigidParticle();
402 Если (RP)
404   Вызывает RP->AddForce(Force)
405   Вызывает RP->AddTorque(WorldTorque)
410   Ветка препроцессора — #if CHAOS_DEBUG_DRAW
411     Если (GCoreModularVehicleDebugParams.ShowMass)
413       Объявляет — FString OutputText = FString::Format(TEXT("{0} {1}"), { RP->M(), RP->I().ToString() });
414       Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugString(RigidHandle->GetX() + FVector(0,0,200), OutputText, nullptr, FColor::White, -1, false, -1.0f)
419 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
420   Если (GCoreModularVehicleDebugParams.ShowForces)
423     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugLine(Position, Position + Force * GCoreModularVehicleDebugParams.DrawForceScaling, DebugColor, false, -1.f, 0, 5.f)
424     Вызывает Chaos::FDebugDrawQueue::GetInstance().DrawDebugSphere(Position, 5, 8, FColor::White, false, -1.f, 0, 5.f)
```

<a id="sym-1419535"></a>

## AddTorque_Implementation

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 430 · function

```
void AddTorque_Implementation(Chaos::FPBDRigidParticleHandle * RigidHandle,const FTransform & ParticleOffsetTransform,const FVector & LocalTorque,const FTransform & OffsetTransform,const FColor & DebugColor)
```

AST · строки 430–443

```
432 Объявляет — Chaos::FPBDRigidParticleHandle* RP = RigidHandle->CastToRigidParticle();
433 Если (RP)
436   Объявляет — const FTransform WorldTM(RigidHandle->GetR(), RigidHandle->GetX());
437   Объявляет — FVector T1 = OffsetTransform.TransformVector(LocalTorque);
438   Объявляет — FVector T2 = ParticleOffsetTransform.TransformVector(T1);
439   Объявляет — Chaos::FVec3 WorldTorque = WorldTM.TransformVector(T2);
440   Вызывает RP->AddTorque(WorldTorque)
```

<a id="sym-1419536"></a>

## FDeferredForcesModular::AddForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 445 · function

```
void FDeferredForcesModular::AddForce(Chaos::FPBDRigidParticleHandle * RigidHandle,const FApplyForceData & DataIn,const FTransform & OffsetTransform)
```

AST · строки 445–452

```
447 Если (ensure(RigidHandle))
449   Вызывает AddForce_Implementation(RigidHandle, DataIn.OffsetTransform, DataIn.Force, OffsetTransform, (DataIn.Flags & EForceFlags::LevelSlope) == EForceFlags::LevelSlope, DataIn.DebugColor)
```

<a id="sym-1419537"></a>

## FDeferredForcesModular::AddForceAtCOM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 454 · function

```
void FDeferredForcesModular::AddForceAtCOM(Chaos::FPBDRigidParticleHandle * RigidHandle,const FApplyForceAtPositionData & DataIn)
```

AST · строки 454–462

```
456 Если (ensure(RigidHandle))
458   Объявляет — FTransform OffsetTransform = FTransform::Identity;
459   Вызывает OffsetTransform.SetTranslation(RigidHandle->CenterOfMass() + DataIn.Position)
460   Вызывает AddForce_Implementation(RigidHandle, FTransform::Identity, DataIn.Force, OffsetTransform, (DataIn.Flags & EForceFlags::LevelSlope) == EForceFlags::LevelSlope, DataIn.DebugColor)
```

<a id="sym-1419538"></a>

## FDeferredForcesModular::AddForceAtPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 464 · function

```
void FDeferredForcesModular::AddForceAtPosition(Chaos::FPBDRigidParticleHandle * RigidHandle,const FApplyForceAtPositionData & DataIn,const FTransform & OffsetTransform)
```

AST · строки 464–472

```
466 Если (ensure(RigidHandle))
468   Объявляет — FTransform FinalOffsetTransform = OffsetTransform;
469   Вызывает FinalOffsetTransform.AddToTranslation(DataIn.Position)
470   Вызывает AddForce_Implementation(RigidHandle, DataIn.OffsetTransform, DataIn.Force, FinalOffsetTransform, (DataIn.Flags & EForceFlags::LevelSlope) == EForceFlags::LevelSlope, DataIn.DebugColor)
```

<a id="sym-1419539"></a>

## FDeferredForcesModular::AddTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/DeferredForcesModular.cpp, строка 474 · function

```
void FDeferredForcesModular::AddTorque(Chaos::FPBDRigidParticleHandle * RigidHandle,const FAddTorqueInRadiansData & DataIn,const FTransform & OffsetTransform)
```

Передаёт управление AddTorque_Implementation с аргументами RigidHandle, DataIn.OffsetTransform, DataIn.Torque, OffsetTransform, DataIn.DebugColor. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает AddTorque_Implementation(RigidHandle, DataIn.OffsetTransform, DataIn.Torque, OffsetTransform, DataIn.DebugColor)
```

<a id="sym-1419540"></a>

## Chaos::FEngineSimModule::FEngineSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 13 · function

```
Chaos::FEngineSimModule::FEngineSimModule(const FEngineSettings & Settings)
```

AST · строки 13–18

```
13 Инициализирует — : TSimModuleSettings<FEngineSettings>(Settings) , EngineIdleSpeed(RPMToOmega(Setup().IdleRPM)) , MaxEngineSpeed(RPMToOmega(Setup().MaxRPM)) , EngineStarted(true)
17 Пустое тело функции.
```

<a id="sym-1419541"></a>

## Chaos::FEngineSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 20 · function

```
void Chaos::FEngineSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 20–50

```
22 Если (!EngineStarted)
24   Завершает вызов без значения
28 Записывает в DriveTorque значение GetEngineTorque(Inputs.GetControls().GetMagnitude(ThrottleControlName), GetRPM())
30 Если (DriveTorque < SMALL_NUMBER)
32   Записывает в BrakingTorque значение Setup().EngineBrakeEffect
34 Иначе
36   Записывает в BrakingTorque значение 0.0f
38 Вызывает TransmitTorque(VehicleModuleSystem, DriveTorque, BrakingTorque)
39 Вызывает IntegrateAngularVelocity(DeltaTime, Setup().EngineInertia)
42 Записывает в AngularVelocity значение FMath::Clamp(AngularVelocity, -MaxEngineSpeed, MaxEngineSpeed)
45 Если (AngularVelocity < EngineIdleSpeed)
47   Записывает в AngularVelocity значение EngineIdleSpeed
```

<a id="sym-1419542"></a>

## Chaos::FEngineSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 52 · function

```
bool Chaos::FEngineSimModule::GetDebugString(FString & StringOut) const
```

AST · строки 52–57

```
54 Вызывает FTorqueSimModule::GetDebugString(StringOut)
55 Обновляет StringOut операцией += с FString::Format(TEXT("Drive {0}, Brake {1}, Load {2} RPM {3}"), { DriveTorque, BrakingTorque, LoadTorque, GetRPM() })
56 Возвращает true
```

<a id="sym-1419543"></a>

## Chaos::FEngineSimModule::GetEngineTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 60 · function

```
float Chaos::FEngineSimModule::GetEngineTorque(float ThrottlePosition,float EngineRPM)
```

AST · строки 60–68

```
62 Если (EngineStarted)
64   Возвращает ThrottlePosition * GetTorqueFromRPM(EngineRPM)
67 Возвращает 0.f
```

<a id="sym-1419544"></a>

## Chaos::FEngineSimModule::GetTorqueFromRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 70 · function

```
float Chaos::FEngineSimModule::GetTorqueFromRPM(float RPM,bool LimitToIdle)
```

AST · строки 70–83

```
72 Если (!EngineStarted || (FMath::Abs(RPM - Setup().MaxRPM) < 1.0f) || Setup().MaxRPM == 0)
74   Возвращает 0.0f
77 Если (LimitToIdle)
79   Записывает в RPM значение FMath::Clamp(RPM, (float)Setup().IdleRPM, (float)Setup().MaxRPM)
82 Возвращает Setup().TorqueCurve.GetValue(RPM, Setup().MaxRPM, Setup().MaxTorque)
```

<a id="sym-1419545"></a>

## Chaos::FEngineOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 85 · function

```
void Chaos::FEngineOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

AST · строки 85–96

```
87 Вызывает check(SimModule->IsSimType<class FEngineSimModule>())
89 Вызывает FSimOutputData::FillOutputState(SimModule)
91 Если (const FEngineSimModule* Sim = static_cast<const FEngineSimModule*>(SimModule))
93   Записывает в RPM значение Sim->GetRPM()
94   Записывает в Torque значение Sim->GetDriveTorque()
```

<a id="sym-1419546"></a>

## Chaos::FEngineOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 98 · function

```
void Chaos::FEngineOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

AST · строки 98–107

```
100 Вызывает FSimOutputData::Lerp(InCurrent, InNext, Alpha)
102 Объявляет — const FEngineOutputData& Current = static_cast<const FEngineOutputData&>(InCurrent);
103 Объявляет — const FEngineOutputData& Next = static_cast<const FEngineOutputData&>(InNext);
105 Записывает в RPM значение FMath::Lerp(Current.RPM, Next.RPM, Alpha)
106 Записывает в Torque значение FMath::Lerp(Current.Torque, Next.Torque, Alpha)
```

<a id="sym-1419547"></a>

## Chaos::FEngineOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/EngineModule.cpp, строка 110 · function

```
FString Chaos::FEngineOutputData::ToString()
```

AST · строки 110–114

```
112 Возвращает FString::Printf(TEXT("%s, RPM=%3.3f, Torque=%3.3f") , *DebugString, RPM, Torque)
```

<a id="sym-1419548"></a>

## Chaos::FModuleFactoryRegister::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 9 · function

```
FModuleFactoryRegister & Chaos::FModuleFactoryRegister::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FModuleFactoryRegister Instance;
12 Возвращает Instance
```

<a id="sym-1419549"></a>

## Chaos::FModuleFactoryRegister::RegisterFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 15 · function

```
void Chaos::FModuleFactoryRegister::RegisterFactory(const FName TypeName,TWeakPtr<IFactoryModule> InFactory)
```

AST · строки 15–18

```
17 Вызывает RegisterFactory(GetModuleHash(TypeName), InFactory)
```

<a id="sym-1419550"></a>

## Chaos::FModuleFactoryRegister::RegisterFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 20 · function

```
void Chaos::FModuleFactoryRegister::RegisterFactory(const uint32 TypeNameHash,TWeakPtr<IFactoryModule> InFactory)
```

AST · строки 20–26

```
22 Если (!ContainsFactory(TypeNameHash))
24   Вызывает RegisteredFactoriesByName.Add(TypeNameHash, InFactory)
```

<a id="sym-1419551"></a>

## Chaos::FModuleFactoryRegister::RemoveFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 28 · function

```
void Chaos::FModuleFactoryRegister::RemoveFactory(TWeakPtr<IFactoryModule> InFactory)
```

AST · строки 28–39

```
30 Перебор — for (TPair<uint32, TWeakPtr<IFactoryModule>> Pair : RegisteredFactoriesByName)
32   Если (Pair.Value == InFactory)
34     Вызывает RegisteredFactoriesByName.Remove(Pair.Key)
36     Завершает вызов без значения
```

<a id="sym-1419552"></a>

## Chaos::FModuleFactoryRegister::Reset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 41 · function

```
void Chaos::FModuleFactoryRegister::Reset()
```

Передаёт управление RegisteredFactoriesByName.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает RegisteredFactoriesByName.Reset()
```

<a id="sym-1419553"></a>

## Chaos::FModuleFactoryRegister::ContainsFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 46 · function

```
bool Chaos::FModuleFactoryRegister::ContainsFactory(const FName TypeName) const
```

AST · строки 46–49

```
48 Возвращает ContainsFactory(GetModuleHash(TypeName))
```

<a id="sym-1419554"></a>

## Chaos::FModuleFactoryRegister::ContainsFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 51 · function

```
bool Chaos::FModuleFactoryRegister::ContainsFactory(const uint32 TypeNameHash) const
```

Возвращает результат RegisteredFactoriesByName.Contains с аргументами TypeNameHash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает RegisteredFactoriesByName.Contains(TypeNameHash)
```

<a id="sym-1419555"></a>

## Chaos::FModuleFactoryRegister::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleFactoryRegister.cpp, строка 56 · function

```
TSharedPtr<Chaos::FModuleNetData> Chaos::FModuleFactoryRegister::GenerateNetData(const uint32 TypeNameHash,const int32 SimArrayIndex)
```

AST · строки 56–75

```
58 Объявляет — using namespace Chaos;
60 Если (RegisteredFactoriesByName.Contains(TypeNameHash))
62   Объявляет — TSharedPtr<IFactoryModule> PinnedFactory = RegisteredFactoriesByName[TypeNameHash].Pin();
64   Если (PinnedFactory.IsValid())
66     Возвращает PinnedFactory->GenerateNetData(SimArrayIndex)
69 Иначе
71   Вызывает UE_LOGF(LogTemp, Error, "No factory registered for hashed type %d", TypeNameHash)
74 Возвращает nullptr
```

<a id="sym-1419556"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogModularInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1419557"></a>

## UInt8Quantize::Compress

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 25 · function

```
uint8 UInt8Quantize::Compress(const double InValue)
```

AST · строки 25–29

```
27 Объявляет — const double Result = FMath::RoundToDouble(128.0 + FMath::FloatSelect(InValue, FMath::Min(127 * InValue, 127.0), FMath::Max(128 * InValue, -128.0)));
28 Возвращает static_cast<uint8>(Result)
```

<a id="sym-1419558"></a>

## UInt8Quantize::UnCompress

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 31 · function

```
double UInt8Quantize::UnCompress(const uint8 InValue)
```

AST · строки 31–35

```
33 Объявляет — const double Result = (InValue < 128) ? (InValue - 128.0) / 128.0 : (InValue - 128.0) / 127.0;
34 Возвращает Result
```

<a id="sym-1419559"></a>

## UInt8Quantize::Quantize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 37 · function

```
void UInt8Quantize::Quantize(double & InOutValue)
```

AST · строки 37–41

```
39 Объявляет — const uint8 CompressedValue = Compress(InOutValue);
40 Записывает в InOutValue значение UnCompress(CompressedValue)
```

<a id="sym-1419560"></a>

## UInt8Quantize::WriteCompressed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 43 · function

```
bool UInt8Quantize::WriteCompressed(const double Value,FArchive & Ar)
```

AST · строки 43–48

```
45 Объявляет — uint8 CompressedValue = Compress(Value);
46 Операция — Ar << CompressedValue
47 Возвращает true
```

<a id="sym-1419561"></a>

## UInt8Quantize::ReadCompressed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 50 · function

```
bool UInt8Quantize::ReadCompressed(double & Value,FArchive & Ar)
```

AST · строки 50–56

```
52 Объявляет — uint8 CompressedValue;
53 Операция — Ar << CompressedValue
54 Записывает в Value значение UnCompress(CompressedValue)
55 Возвращает true
```

<a id="sym-1419562"></a>

## UInt8Quantize::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 58 · function

```
bool UInt8Quantize::Serialize(double & InOutValue,FArchive & Ar)
```

AST · строки 58–66

```
60 Если (Ar.IsSaving())
62   Возвращает WriteCompressed(InOutValue, Ar)
65 Возвращает ReadCompressed(InOutValue, Ar)
```

<a id="sym-1419563"></a>

## FModuleInputValue::IsNonZero

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 69 · function

```
bool FModuleInputValue::IsNonZero(float Tolerance) const
```

AST · строки 69–85

```
71 Выбор ветви — switch (ValueType)
73   Ветка EModuleInputValueType::MBoolean
74   Ветка EModuleInputValueType::MInteger
75     Возвращает ValueInt != 0
77   Ветка EModuleInputValueType::MAxis2D
78   Ветка EModuleInputValueType::MAxis1D
79   Ветка EModuleInputValueType::MAxis3D
80     Возвращает Value.SizeSquared() >= Tolerance * Tolerance
83 Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
84 Возвращает false
```

<a id="sym-1419564"></a>

## FModuleInputValue::GetMagnitudeSq

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 86 · function

```
float FModuleInputValue::GetMagnitudeSq() const
```

AST · строки 86–104

```
88 Выбор ветви — switch (GetValueType())
90   Ветка EModuleInputValueType::MBoolean
91   Ветка EModuleInputValueType::MInteger
92     Возвращает ValueInt * ValueInt
94   Ветка EModuleInputValueType::MAxis1D
95     Возвращает Value.X * Value.X
96   Ветка EModuleInputValueType::MAxis2D
97     Возвращает Value.SizeSquared2D()
98   Ветка EModuleInputValueType::MAxis3D
99     Возвращает Value.SizeSquared()
102 Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
103 Возвращает 0.f
```

<a id="sym-1419565"></a>

## FModuleInputValue::GetMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 106 · function

```
float FModuleInputValue::GetMagnitude() const
```

AST · строки 106–123

```
108 Выбор ветви — switch (GetValueType())
110   Ветка EModuleInputValueType::MBoolean
111   Ветка EModuleInputValueType::MInteger
112     Возвращает ValueInt
113   Ветка EModuleInputValueType::MAxis1D
114     Возвращает Value.X
115   Ветка EModuleInputValueType::MAxis2D
116     Возвращает Value.Size2D()
117   Ветка EModuleInputValueType::MAxis3D
118     Возвращает Value.Size()
121 Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
122 Возвращает 0.f
```

<a id="sym-1419566"></a>

## FModuleInputValue::GetMagnitudeInt

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 125 · function

```
int32 FModuleInputValue::GetMagnitudeInt() const
```

AST · строки 125–144

```
127 Объявляет — float Tolerance = KINDA_SMALL_NUMBER;
129 Выбор ветви — switch (GetValueType())
131   Ветка EModuleInputValueType::MBoolean
132   Ветка EModuleInputValueType::MInteger
133     Возвращает ValueInt
135   Ветка EModuleInputValueType::MAxis2D
136   Ветка EModuleInputValueType::MAxis1D
137   Ветка EModuleInputValueType::MAxis3D
138     Возвращает Value.SizeSquared() >= Tolerance * Tolerance
142 Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
143 Возвращает 0.f
```

<a id="sym-1419567"></a>

## FModuleInputValue::SetMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 146 · function

```
void FModuleInputValue::SetMagnitude(float NewSize)
```

AST · строки 146–168

```
148 Выбор ветви — switch (GetValueType())
150   Ветка EModuleInputValueType::MBoolean
151   Ветка EModuleInputValueType::MInteger
152     Записывает в ValueInt значение (int32)(NewSize)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка EModuleInputValueType::MAxis1D
155     Записывает в Value.X значение NewSize
156     Выходит из ближайшего цикла или switch — break;
157   Ветка EModuleInputValueType::MAxis2D
158     Записывает в Value значение Value.GetSafeNormal2D(UE_SMALL_NUMBER,FVector::UnitX()) * NewSize
159     Выходит из ближайшего цикла или switch — break;
160   Ветка EModuleInputValueType::MAxis3D
161     Записывает в Value значение Value.GetSafeNormal(UE_SMALL_NUMBER,FVector::UnitX())* NewSize
162     Выходит из ближайшего цикла или switch — break;
163   Ветка default
164     Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
165     Выходит из ближайшего цикла или switch — break;
167 Записывает в bHasValue значение true
```

<a id="sym-1419568"></a>

## FModuleInputValue::Quantize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 170 · function

```
void FModuleInputValue::Quantize(double & InOutValue,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 170–191

```
172 Если (ChaosModularVehicleCVars::bEnableCustomInputQuantization == false)
174   Вызывает ModularQuantize::QuantizeValue<1, 16>(InOutValue)
175   Завершает вызов без значения
178 Выбор ветви — switch (InInputQuantizationType)
180   Ветка EModuleInputQuantizationType::Default_16Bits
181     Вызывает ModularQuantize::QuantizeValue<1, 16>(InOutValue)
182     Выходит из ближайшего цикла или switch — break;
184   Ветка EModuleInputQuantizationType::Custom_8Bits
185     Вызывает UInt8Quantize::Quantize(InOutValue)
186     Выходит из ближайшего цикла или switch — break;
188   Ветка default
189     Вызывает checkf(false, TEXT("Unsupported value type for input quantization type!"))
```

<a id="sym-1419569"></a>

## FModuleInputValue::SerializeQuantized

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 193 · function

```
bool FModuleInputValue::SerializeQuantized(double & InOutValue,FArchive & Ar,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 193–212

```
195 Если (ChaosModularVehicleCVars::bEnableCustomInputQuantization == false)
197   Возвращает ModularQuantize::SerializeFixedFloat<1, 16>(InOutValue, Ar)
200 Выбор ветви — switch (InInputQuantizationType)
202   Ветка EModuleInputQuantizationType::Default_16Bits
203     Возвращает ModularQuantize::SerializeFixedFloat<1, 16>(InOutValue, Ar)
205   Ветка EModuleInputQuantizationType::Custom_8Bits
206     Возвращает UInt8Quantize::Serialize(InOutValue, Ar)
208   Ветка default
209     Вызывает checkf(false, TEXT("Unsupported value type for input quantization type!"))
210     Возвращает false
```

<a id="sym-1419570"></a>

## FModuleInputValue::ReturnQuantized

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 214 · function

```
FModuleInputValue FModuleInputValue::ReturnQuantized(EModuleInputQuantizationType InInputQuantizationType) const
```

AST · строки 214–246

```
216 Объявляет — FModuleInputValue OutValue = FModuleInputValue(ValueType);
217 Вызывает OutValue.Set(*this)
218 Выбор ветви — switch (ValueType)
220   Ветка EModuleInputValueType::MInteger
221   Ветка EModuleInputValueType::MBoolean
222     Выходит из ближайшего цикла или switch — break;
223   Ветка EModuleInputValueType::MAxis1D
224     Вызывает Quantize(OutValue.Value.X, InInputQuantizationType)
225     Выходит из ближайшего цикла или switch — break;
227   Ветка EModuleInputValueType::MAxis2D
228     Вызывает Quantize(OutValue.Value.X, InInputQuantizationType)
229     Вызывает Quantize(OutValue.Value.Y, InInputQuantizationType)
230     Выходит из ближайшего цикла или switch — break;
232   Ветка EModuleInputValueType::MAxis3D
233     Вызывает Quantize(OutValue.Value.X, InInputQuantizationType)
234     Вызывает Quantize(OutValue.Value.Y, InInputQuantizationType)
235     Вызывает Quantize(OutValue.Value.Z, InInputQuantizationType)
236     Выходит из ближайшего цикла или switch — break;
238   Ветка default
239     Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
240     Выходит из ближайшего цикла или switch — break;
245 Возвращает OutValue
```

<a id="sym-1419571"></a>

## FModuleInputValue::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 248 · function

```
void FModuleInputValue::Serialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 248–301

```
252 Объявляет — bool bIsNonZero = Ar.IsLoading() ? false : IsQuantizedNonZero(InInputQuantizationType);
253 Вызывает Ar.SerializeBits(&bIsNonZero, 1)
254 Вызывает Ar.SerializeBits(&ValueType, 3)
255 Вызывает Ar.SerializeBits(&bApplyInputDecay, 1)
256 Вызывает Ar.SerializeBits(&bInverseInputDecay, 1)
257 Вызывает Ar.SerializeBits(&bClearAfterConsumed, 1)
258 Вызывает Ar.SerializeBits(&bHasValue, 1)
261 Если (bIsNonZero)
263   Выбор ветви — switch (GetValueType())
265     Ветка EModuleInputValueType::MBoolean
267       Объявляет — bool bState = (ValueInt != 0);
268       Вызывает Ar.SerializeBits(&bState, 1)
269       Если (Ar.IsLoading())
271         Записывает в ValueInt значение bState ? 1 : 0
274       Выходит из ближайшего цикла или switch — break;
276     Ветка EModuleInputValueType::MInteger
278       Вызывает Ar.SerializeIntPacked((uint32&)ValueInt)
280       Выходит из ближайшего цикла или switch — break;
283     Ветка EModuleInputValueType::MAxis3D
284       Вызывает SerializeQuantized(Value.Z, Ar, InInputQuantizationType)
285     Ветка EModuleInputValueType::MAxis2D
286       Вызывает SerializeQuantized(Value.Y, Ar, InInputQuantizationType)
287     Ветка EModuleInputValueType::MAxis1D
288       Вызывает SerializeQuantized(Value.X, Ar, InInputQuantizationType)
289       Выходит из ближайшего цикла или switch — break;
291     Ветка default
292       Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
293       Выходит из ближайшего цикла или switch — break;
296 Иначе
298   Вызывает Reset()
300 Записывает в bOutSuccess значение true
```

<a id="sym-1419572"></a>

## FModuleInputValue::NetSerialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 303 · function

```
void FModuleInputValue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 303–355

```
305 Объявляет — bool bIsNonZero = Ar.IsLoading() ? false : IsQuantizedNonZero(InInputQuantizationType);
306 Вызывает Ar.SerializeBits(&bIsNonZero, 1)
307 Вызывает Ar.SerializeBits(&bHasValue, 1)
308 Если (ChaosModularVehicleCVars::bEnableInputSendingTypeInfo)
310   Вызывает Ar.SerializeBits(&ValueType, 3)
311   Вызывает Ar.SerializeBits(&bApplyInputDecay, 1)
312   Вызывает Ar.SerializeBits(&bInverseInputDecay, 1)
313   Вызывает Ar.SerializeBits(&bClearAfterConsumed, 1)
316 Если (bIsNonZero)
318   Выбор ветви — switch (GetValueType())
320     Ветка EModuleInputValueType::MBoolean
322       Объявляет — bool bState = (ValueInt != 0);
323       Вызывает Ar.SerializeBits(&bState, 1)
324       Если (Ar.IsLoading())
326         Записывает в ValueInt значение bState ? 1 : 0
329       Выходит из ближайшего цикла или switch — break;
331     Ветка EModuleInputValueType::MInteger
333       Вызывает Ar.SerializeIntPacked((uint32&)ValueInt)
335       Выходит из ближайшего цикла или switch — break;
337     Ветка EModuleInputValueType::MAxis3D
338       Вызывает SerializeQuantized(Value.Z, Ar, InInputQuantizationType)
339     Ветка EModuleInputValueType::MAxis2D
340       Вызывает SerializeQuantized(Value.Y, Ar, InInputQuantizationType)
341     Ветка EModuleInputValueType::MAxis1D
342       Вызывает SerializeQuantized(Value.X, Ar, InInputQuantizationType)
343       Выходит из ближайшего цикла или switch — break;
345     Ветка default
346       Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
347       Выходит из ближайшего цикла или switch — break;
350 Иначе
352   Вызывает Reset()
354 Записывает в bOutSuccess значение true
```

<a id="sym-1419573"></a>

## FModuleInputValue::DeltaNetSerialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 357 · function

```
void FModuleInputValue::DeltaNetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,const FModuleInputValue & PreviousInputValue,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 357–383

```
359 Объявляет — bool bHasSamePreviousValue = Value == PreviousInputValue.Value;
360 Объявляет — bool bHasSamePreviousType = ValueType == PreviousInputValue.ValueType;
361 Объявляет — bool bHasSamePreviousValueInt = ValueInt == PreviousInputValue.ValueInt;
362 Объявляет — bool bIsSameAsPrevious = bHasSamePreviousValue && bHasSamePreviousType && bHasSamePreviousValueInt;
363 Вызывает Ar.SerializeBits(&bIsSameAsPrevious, 1)
364 Если (bIsSameAsPrevious)
366   Записывает в bOutSuccess значение true
367   Если (Ar.IsSaving())
369     Завершает вызов без значения
372   Вызывает ConvertToType(PreviousInputValue.ValueType)
373   Записывает в Value значение PreviousInputValue.Value
374   Записывает в ValueInt значение PreviousInputValue.ValueInt
375   Записывает в bApplyInputDecay значение PreviousInputValue.bApplyInputDecay
376   Записывает в bInverseInputDecay значение PreviousInputValue.bInverseInputDecay
377   Записывает в bClearAfterConsumed значение PreviousInputValue.bClearAfterConsumed
378   Записывает в bHasValue значение PreviousInputValue.bHasValue
379   Завершает вызов без значения
382 Вызывает NetSerialize(Ar, Map, bOutSuccess, InInputQuantizationType)
```

<a id="sym-1419574"></a>

## FModuleInputValue::Set

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 386 · function

```
void FModuleInputValue::Set(const FModuleInputValue & In)
```

AST · строки 386–391

```
388 Записывает в ValueInt значение In.ValueInt
389 Записывает в Value значение In.Value
390 Записывает в bHasValue значение In.bHasValue
```

<a id="sym-1419575"></a>

## FModuleInputValue::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 393 · function

```
void FModuleInputValue::Lerp(const FModuleInputValue & Min,const FModuleInputValue & Max,float Alpha)
```

AST · строки 393–407

```
395 Выбор ветви — switch (GetValueType())
397   Ветка EModuleInputValueType::MBoolean
398   Ветка EModuleInputValueType::MInteger
399     Записывает в ValueInt значение Max.ValueInt
400     Выходит из ближайшего цикла или switch — break;
402   Ветка default
403     Записывает в Value значение FMath::Lerp(Min.Value, Max.Value, Alpha)
404     Выходит из ближайшего цикла или switch — break;
406 Записывает в bHasValue значение true
```

<a id="sym-1419576"></a>

## FModuleInputValue::Merge

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 409 · function

```
void FModuleInputValue::Merge(const FModuleInputValue & From)
```

AST · строки 409–433

```
411 Выбор ветви — switch (GetValueType())
413   Ветка EModuleInputValueType::MBoolean
415     Обновляет ValueInt операцией |= с From.ValueInt
416     Выходит из ближайшего цикла или switch — break;
418   Ветка EModuleInputValueType::MInteger
420     Выходит из ближайшего цикла или switch — break;
422   Ветка EModuleInputValueType::MAxis1D
423   Ветка EModuleInputValueType::MAxis2D
424   Ветка EModuleInputValueType::MAxis3D
426     Записывает в Value значение (Value + From.Value) * 0.5
427     Выходит из ближайшего цикла или switch — break;
428   Ветка default
429     Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
430     Выходит из ближайшего цикла или switch — break;
432 Записывает в bHasValue значение true
```

<a id="sym-1419577"></a>

## FModuleInputValue::Combine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 435 · function

```
void FModuleInputValue::Combine(const FModuleInputValue & With)
```

AST · строки 435–461

```
437 Выбор ветви — switch (GetValueType())
439   Ветка EModuleInputValueType::MBoolean
441     Если (FMath::Abs(With.ValueInt) >= FMath::Abs(ValueInt))
443       Записывает в ValueInt значение With.ValueInt
445     Выходит из ближайшего цикла или switch — break;
447   Ветка EModuleInputValueType::MInteger
448     Обновляет ValueInt операцией += с With.ValueInt
449     Выходит из ближайшего цикла или switch — break;
451   Ветка EModuleInputValueType::MAxis1D
452   Ветка EModuleInputValueType::MAxis2D
453   Ветка EModuleInputValueType::MAxis3D
454     Обновляет Value операцией += с With.Value
455     Выходит из ближайшего цикла или switch — break;
456   Ветка default
457     Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
458     Выходит из ближайшего цикла или switch — break;
460 Записывает в bHasValue значение true
```

<a id="sym-1419578"></a>

## FModuleInputValue::Average

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 463 · function

```
void FModuleInputValue::Average(const FModuleInputValue & With)
```

AST · строки 463–496

```
465 Если (!bHasValue)
467   Вызывает Set(With)
468   Завершает вызов без значения
470 Выбор ветви — switch (GetValueType())
472   Ветка EModuleInputValueType::MBoolean
474     Если (FMath::Abs(With.ValueInt) >= FMath::Abs(ValueInt))
476       Записывает в ValueInt значение With.ValueInt
478     Выходит из ближайшего цикла или switch — break;
480   Ветка EModuleInputValueType::MInteger
481     Обновляет ValueInt операцией += с With.ValueInt
482     Обновляет ValueInt операцией *= с 0.5f
483     Выходит из ближайшего цикла или switch — break;
485   Ветка EModuleInputValueType::MAxis1D
486   Ветка EModuleInputValueType::MAxis2D
487   Ветка EModuleInputValueType::MAxis3D
488     Обновляет Value операцией += с With.Value
489     Обновляет Value операцией *= с 0.5f
490     Выходит из ближайшего цикла или switch — break;
491   Ветка default
492     Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
493     Выходит из ближайшего цикла или switch — break;
495 Записывает в bHasValue значение true
```

<a id="sym-1419579"></a>

## FModuleInputValue::Decay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 498 · function

```
void FModuleInputValue::Decay(const float DecayAmount)
```

AST · строки 498–526

```
500 Если (!ShouldApplyInputDecay())
502   Завершает вызов без значения
506 Объявляет — const float DecayMultiplier = bInverseInputDecay ? DecayAmount : (1.0f - DecayAmount);
508 Выбор ветви — switch (GetValueType())
510   Ветка EModuleInputValueType::MBoolean
512     Выходит из ближайшего цикла или switch — break;
513   Ветка EModuleInputValueType::MInteger
515     Выходит из ближайшего цикла или switch — break;
516   Ветка EModuleInputValueType::MAxis1D
517   Ветка EModuleInputValueType::MAxis2D
518   Ветка EModuleInputValueType::MAxis3D
520     Обновляет Value операцией *= с DecayMultiplier
521     Выходит из ближайшего цикла или switch — break;
522   Ветка default
523     Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
524     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1419580"></a>

## FModuleInputValue::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 528 · function

```
FString FModuleInputValue::ToString() const
```

AST · строки 528–546

```
530 Выбор ветви — switch (GetValueType())
532   Ветка EModuleInputValueType::MBoolean
533     Возвращает FString(IsNonZero() ? TEXT("true") : TEXT("false"))
534   Ветка EModuleInputValueType::MInteger
535     Возвращает FString(TEXT("%d"), ValueInt)
536   Ветка EModuleInputValueType::MAxis1D
537     Возвращает FString::Printf(TEXT("%3.3f"), Value.X)
538   Ветка EModuleInputValueType::MAxis2D
539     Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f"), Value.X, Value.Y)
540   Ветка EModuleInputValueType::MAxis3D
541     Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f Z=%3.3f"), Value.X, Value.Y, Value.Z)
544 Вызывает checkf(false, TEXT("Unsupported value type for module input value!"))
545 Возвращает FString{}
```

<a id="sym-1419581"></a>

## UDefaultModularVehicleInputModifier::InterpInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 550 · function

```
FModuleInputValue UDefaultModularVehicleInputModifier::InterpInputValue(float DeltaTime,const FModuleInputValue & CurrentValue,const FModuleInputValue & NewValue) const
```

AST · строки 550–564

```
552 Объявляет — const FModuleInputValue DeltaValue = NewValue - CurrentValue;
556 Объявляет — const bool bRising = ((DeltaValue.GetMagnitude() > 0.0f) == (CurrentValue.GetMagnitude() > 0.0f)) || ((DeltaValue.GetMagnitude() != 0.f) && (CurrentValue.GetMagnitude() == 0.f));
559 Объявляет — const float MaxMagnitude = DeltaTime * (bRising ? RiseRate : FallRate);
561 Объявляет — const FModuleInputValue ClampedDeltaValue = FModuleInputValue::Clamp(DeltaValue, -MaxMagnitude, MaxMagnitude);
563 Возвращает CurrentValue + ClampedDeltaValue
```

<a id="sym-1419582"></a>

## UDefaultModularVehicleInputModifier::CalcControlFunction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 566 · function

```
float UDefaultModularVehicleInputModifier::CalcControlFunction(float InputValue)
```

AST · строки 566–604

```
569 Вызывает check(false)
570 Возвращает 0.0f
```

<a id="sym-1419583"></a>

## FModuleInputContainer::Initialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 607 · function

```
void FModuleInputContainer::Initialize(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut)
```

AST · строки 607–620

```
609 Вызывает NameMapOut.Reset()
610 Вызывает InputValues.Reset()
612 Перебор — for (FModuleInputSetup& Setup : SetupData)
614   Объявляет — int Index = AddInput(Setup.Type);
615   Вызывает InputValues[Index].SetApplyInputDecay(Setup.bApplyInputDecay)
616   Вызывает InputValues[Index].SetInverseInputDecay(Setup.bInverseInputDecay)
617   Вызывает InputValues[Index].SetClearAfterConsumed(Setup.bClearAfterConsumed)
618   Вызывает NameMapOut.Add(Setup.Name, Index)
```

<a id="sym-1419584"></a>

## FModuleInputContainer::ZeroValues

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 622 · function

```
void FModuleInputContainer::ZeroValues()
```

AST · строки 622–628

```
624 Цикл — for (int I = 0; I < InputValues.Num(); I++)
626   Вызывает InputValues[I].Reset()
```

<a id="sym-1419585"></a>

## FModuleInputContainer::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 630 · function

```
void FModuleInputContainer::Serialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 630–649

```
632 Объявляет — using namespace UE::Net;
634 Записывает в bOutSuccess значение true
636 Объявляет — uint32 Number = InputValues.Num();
637 Вызывает Ar.SerializeIntPacked(Number)
639 Если (Ar.IsLoading())
641   Вызывает InputValues.SetNum(Number)
644 Цикл — for (uint32 I = 0; I < Number; I++)
646   Вызывает InputValues[I].Serialize(Ar, Map, bOutSuccess, InInputQuantizationType)
648 Завершает вызов без значения
```

<a id="sym-1419586"></a>

## FModuleInputContainer::AddInput

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 651 · function

```
int FModuleInputContainer::AddInput(EModuleInputValueType Type)
```

AST · строки 651–655

```
653 Вызывает InputValues.Add(FModuleInputValue(Type))
654 Возвращает InputValues.Num() - 1
```

<a id="sym-1419587"></a>

## FModuleInputContainer::RemoveAllInputs

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 657 · function

```
void FModuleInputContainer::RemoveAllInputs()
```

Передаёт управление InputValues.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 657–660

```
659 Вызывает InputValues.Reset()
```

<a id="sym-1419588"></a>

## FModuleInputContainer::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 662 · function

```
void FModuleInputContainer::Lerp(const FModuleInputContainer & Min,const FModuleInputContainer & Max,float Alpha)
```

AST · строки 662–668

```
664 Цикл — for (int I = 0; I < FMath::Min3(InputValues.Num(), Min.InputValues.Num(), Max.InputValues.Num()); I++)
666   Вызывает InputValues[I].Lerp(Min.InputValues[I], Max.InputValues[I], Alpha)
```

<a id="sym-1419589"></a>

## FModuleInputContainer::Merge

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 670 · function

```
void FModuleInputContainer::Merge(const FModuleInputContainer & From)
```

AST · строки 670–677

```
672 Объявляет — int Num = FMath::Min(InputValues.Num(), From.InputValues.Num());
673 Цикл — for (int I = 0; I < Num; I++)
675   Вызывает InputValues[I].Merge(From.InputValues[I])
```

<a id="sym-1419590"></a>

## FModuleInputContainer::Combine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 679 · function

```
void FModuleInputContainer::Combine(const FModuleInputContainer & With)
```

AST · строки 679–686

```
681 Объявляет — int Num = FMath::Min(InputValues.Num(), With.InputValues.Num());
682 Цикл — for (int I = 0; I < Num; I++)
684   Вызывает InputValues[I].Combine(With.InputValues[I])
```

<a id="sym-1419591"></a>

## FModuleInputContainer::Decay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 688 · function

```
void FModuleInputContainer::Decay(const float DecayAmount)
```

AST · строки 688–694

```
690 Цикл — for (int I = 0; I < InputValues.Num(); I++)
692   Вызывает InputValues[I].Decay(DecayAmount)
```

<a id="sym-1419592"></a>

## FModuleInputContainer::ClearConsumedInputs

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 696 · function

```
void FModuleInputContainer::ClearConsumedInputs()
```

AST · строки 696–705

```
698 Цикл — for (int I = 0; I < InputValues.Num(); I++)
700   Если (InputValues[I].ShouldClearAfterConsumed())
702     Вызывает InputValues[I].Reset()
```

<a id="sym-1419593"></a>

## FInputInterface::SetValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 707 · function

```
void FInputInterface::SetValue(const FName & InName,const FModuleInputValue & InValue,bool Quantize)
```

AST · строки 707–720

```
709 Если (ValueContainer.GetNumInputs() > 0)
711   Если (const int* Index = NameMap.Find(InName))
713     Вызывает ValueContainer.SetValueAtIndex(*Index, InValue, InputQuantizationType, Quantize)
715   Иначе
717     Вызывает UE_LOGF(LogModularInput, Warning, "Trying to set the value of an undefined control input %ls", *InName.ToString())
```

<a id="sym-1419594"></a>

## FInputInterface::CombineValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 722 · function

```
void FInputInterface::CombineValue(const FName & InName,const FModuleInputValue & InValue)
```

AST · строки 722–735

```
724 Если (ValueContainer.GetNumInputs() > 0)
726   Если (const int* Index = NameMap.Find(InName))
728     Вызывает ValueContainer.CombineValueAtIndex(*Index, InValue, InputQuantizationType)
730   Иначе
732     Вызывает UE_LOGF(LogModularInput, Warning, "Trying to set the value of an undefined control input %ls", *InName.ToString())
```

<a id="sym-1419595"></a>

## FInputInterface::AverageValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 737 · function

```
void FInputInterface::AverageValue(const FName & InName,const FModuleInputValue & InValue)
```

AST · строки 737–750

```
739 Если (ValueContainer.GetNumInputs() > 0)
741   Если (const int* Index = NameMap.Find(InName))
743     Вызывает ValueContainer.AverageValueAtIndex(*Index, InValue, InputQuantizationType)
745   Иначе
747     Вызывает UE_LOGF(LogModularInput, Warning, "Trying to set the value of an undefined control input %ls", *InName.ToString())
```

<a id="sym-1419596"></a>

## FInputInterface::MergeValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 752 · function

```
void FInputInterface::MergeValue(const FName & InName,const FModuleInputValue & InValue)
```

AST · строки 752–765

```
754 Если (ValueContainer.GetNumInputs() > 0)
756   Если (const int* Index = NameMap.Find(InName))
758     Вызывает ValueContainer.MergeValueAtIndex(*Index, InValue, InputQuantizationType)
760   Иначе
762     Вызывает UE_LOGF(LogModularInput, Warning, "Trying to set the value of an undefined control input %ls", *InName.ToString())
```

<a id="sym-1419597"></a>

## FInputInterface::GetValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 768 · function

```
FModuleInputValue FInputInterface::GetValue(const FName & InName) const
```

AST · строки 768–783

```
770 Если (ValueContainer.GetNumInputs() > 0)
772   Если (const int* Index = NameMap.Find(InName))
774     Возвращает ValueContainer.GetValueAtIndex(*Index)
776   Иначе
778     Вызывает UE_LOGF(LogModularInput, Warning, "Trying to get the value of an undefined control input %ls", *InName.ToString())
782 Возвращает FModuleInputValue(false)
```

<a id="sym-1419598"></a>

## FInputInterface::GetValueType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 785 · function

```
EModuleInputValueType FInputInterface::GetValueType(const FName & InName) const
```

AST · строки 785–800

```
787 Если (ValueContainer.GetNumInputs() > 0)
789   Если (const int* Index = NameMap.Find(InName))
791     Возвращает ValueContainer.GetValueAtIndex(*Index).GetValueType()
793   Иначе
795     Вызывает UE_LOGF(LogModularInput, Warning, "Trying to get the value type of an undefined control input %ls", *InName.ToString())
799 Возвращает EModuleInputValueType::MBoolean
```

<a id="sym-1419599"></a>

## FInputInterface::GetMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 803 · function

```
float FInputInterface::GetMagnitude(const FName & InName) const
```

AST · строки 803–814

```
805 Если (ValueContainer.GetNumInputs() > 0)
807   Если (const int* Index = NameMap.Find(InName))
809     Возвращает ValueContainer.GetValueAtIndex(*Index).GetMagnitude()
813 Возвращает 0.0f
```

<a id="sym-1419600"></a>

## FInputInterface::GetMagnitudeInt

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 816 · function

```
int32 FInputInterface::GetMagnitudeInt(const FName & InName) const
```

AST · строки 816–827

```
818 Если (ValueContainer.GetNumInputs() > 0)
820   Если (const int* Index = NameMap.Find(InName))
822     Возвращает ValueContainer.GetValueAtIndex(*Index).GetMagnitudeInt()
826 Возвращает 0
```

<a id="sym-1419601"></a>

## FInputInterface::InputsNonZero

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ModuleInput.cpp, строка 829 · function

```
bool FInputInterface::InputsNonZero() const
```

AST · строки 829–840

```
831 Цикл — for (int I = 0; I < ValueContainer.GetNumInputs(); I++)
833   Если (ValueContainer.GetValueAtIndex(I).IsNonZero())
835     Возвращает true
839 Возвращает false
```

<a id="sym-1419602"></a>

## Chaos::FMotorSimModule::FMotorSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/MotorModule.cpp, строка 14 · function

```
Chaos::FMotorSimModule::FMotorSimModule(const FMotorSettings & Settings)
```

AST · строки 14–17

```
15 Инициализирует — : TSimModuleSettings<FMotorSettings>(Settings)
16 Пустое тело функции.
```

<a id="sym-1419603"></a>

## Chaos::FMotorSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/MotorModule.cpp, строка 19 · function

```
void Chaos::FMotorSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 19–45

```
21 Объявляет — float MaxRPM = Setup().MaxRPM;
24 Если (MaxRPM > SMALL_NUMBER)
26   Объявляет — float NormalizedRPM = GetRPM() / Setup().MaxRPM;
28   Объявляет — float NormalizedTorque = 0.0f;
29   Если (NormalizedRPM > 0.0f)
31     Записывает в NormalizedTorque значение 1.0f - FMath::Square(1.0f - 2.0f * NormalizedRPM) * 0.5f
33   Иначе
35     Записывает в NormalizedTorque значение -1.0f - FMath::Square(1.0f + 2.0f * NormalizedRPM)
38   Записывает в DriveTorque значение NormalizedTorque * Setup().MaxTorque * Inputs.GetControls().GetMagnitude(ThrottleControlName)
40   Объявляет — float BrakeTorque = 0.f;
41   Вызывает TransmitTorque(VehicleModuleSystem, DriveTorque, BrakeTorque)
42   Вызывает IntegrateAngularVelocity(DeltaTime, Setup().EngineInertia)
```

<a id="sym-1419604"></a>

## Chaos::FSimModuleTree::AddRoot

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 35 · function

```
int Chaos::FSimModuleTree::AddRoot(ISimulationModuleBase * SimModule)
```

Возвращает результат AddNodeBelow с аргументами -1, SimModule. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает AddNodeBelow(-1, SimModule)
```

<a id="sym-1419605"></a>

## Chaos::FSimModuleTree::Reparent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 40 · function

```
void Chaos::FSimModuleTree::Reparent(int AtIndex,int ParentIndex)
```

AST · строки 40–61

```
42 Вызывает check(AtIndex < SimulationModuleTree.Num())
43 Вызывает check(ParentIndex < SimulationModuleTree.Num())
45 Вызывает UE_LOGF(LogSimulationModule, Log, "Reparent %ls To %ls" , *SimulationModuleTree[AtIndex].SimModule->GetDebugName() , *SimulationModuleTree[ParentIndex].SimModule->GetDebugName())
49 Объявляет — int OrginalParent = SimulationModuleTree[AtIndex].Parent;
50 Если (OrginalParent != ParentIndex)
52   Записывает в SimulationModuleTree[AtIndex].Parent значение ParentIndex
53   Вызывает SimulationModuleTree[ParentIndex].Children.Add(AtIndex)
56   Если (OrginalParent != -1)
58     Вызывает SimulationModuleTree[OrginalParent].Children.Remove(AtIndex)
```

<a id="sym-1419606"></a>

## Chaos::FSimModuleTree::AddNodeBelow

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 63 · function

```
int Chaos::FSimModuleTree::AddNodeBelow(int AtIndex,ISimulationModuleBase * SimModule)
```

AST · строки 63–80

```
65 Объявляет — int NewIndex = GetNextIndex();
66 Объявляет — FSimModuleNode& Node = SimulationModuleTree[NewIndex];
67 Вызывает SimModule->SetTreeIndex(NewIndex)
68 Записывает в Node.SimModule значение SimModule
69 Записывает в Node.Parent значение AtIndex
70 Если (AtIndex >= 0)
72   Вызывает SimulationModuleTree[AtIndex].Children.Add(NewIndex)
74 Иначе
76   Записывает в Node.Parent значение FSimModuleNode::INVALID_IDX
79 Возвращает NewIndex
```

<a id="sym-1419607"></a>

## Chaos::FSimModuleTree::AppendTreeUpdates

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 82 · function

```
void Chaos::FSimModuleTree::AppendTreeUpdates(const FSimTreeUpdates & TreeUpdates)
```

AST · строки 82–139

```
84 Вызывает SCOPE_CYCLE_COUNTER(STAT_ModularVehicle_AppendTreeUpdates)
86 Объявляет — int TreeIndex = -1;
87 Объявляет — TMap<int, int> SimTreeMapping;
98 Объявляет — int LocalIndex = 0;
99 Перебор — for (const FPendingModuleAdds& TreeUpdate : TreeUpdates.GetNewModules())
101   Объявляет — int AddIndex = -1;
102   Если (LocalIndex == 0)
105     Записывает в AddIndex значение TreeUpdate.ParentIndex
107   Иначе
110     Если (int* AddIndexPtr = SimTreeMapping.Find(TreeUpdate.ParentIndex))
112       Записывает в AddIndex значение *AddIndexPtr
116   Записывает в TreeIndex значение AddNodeBelow(AddIndex, TreeUpdate.NewSimModule)
117   Вызывает SimTreeMapping.Add(LocalIndex, TreeIndex)
118   Операция — LocalIndex++
121 Если (!SimulationModuleTree.IsEmpty())
123   Перебор — for (const FPendingModuleDeletions& TreeUpdate : TreeUpdates.GetDeletedModules())
125     Цикл — for (int Index = 0; Index < SimulationModuleTree.Num(); Index++)
127       Если (Chaos::ISimulationModuleBase* SimModule = GetNode(Index).SimModule)
129         Если (SimModule->GetGuid() == TreeUpdate.Guid)
131           Вызывает DeleteNode(Index)
132           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1419608"></a>

## Chaos::FSimModuleTree::GetNextIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 142 · function

```
int Chaos::FSimModuleTree::GetNextIndex()
```

AST · строки 142–158

```
144 Объявляет — int NewIndex = FSimModuleNode::INVALID_IDX;
145 Если (FreeList.IsEmpty())
147   Записывает в NewIndex значение SimulationModuleTree.Num()
148   Вызывает SimulationModuleTree.AddZeroed(1)
149   Записывает в SimulationModuleTree[NewIndex].Parent значение FSimModuleNode::INVALID_IDX
150   Записывает в SimulationModuleTree[NewIndex].SimModule значение nullptr
152 Иначе
154   Записывает в NewIndex значение FreeList.Pop()
157 Возвращает NewIndex
```

<a id="sym-1419609"></a>

## Chaos::FSimModuleTree::InsertNodeAbove

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 160 · function

```
int Chaos::FSimModuleTree::InsertNodeAbove(int AtIndex,ISimulationModuleBase * SimModule)
```

AST · строки 160–184

```
162 Объявляет — int NewIndex = FSimModuleNode::INVALID_IDX;
164 Если (ensure(AtIndex < SimulationModuleTree.Num()))
166   Записывает в NewIndex значение GetNextIndex()
167   Объявляет — FSimModuleNode& Node = SimulationModuleTree[NewIndex];
169   Объявляет — int OriginalParentIdx = SimulationModuleTree[AtIndex].Parent;
172   Вызывает SimulationModuleTree[OriginalParentIdx].Children.Remove(AtIndex)
173   Вызывает SimulationModuleTree[OriginalParentIdx].Children.Add(NewIndex)
175   Записывает в SimulationModuleTree[AtIndex].Parent значение NewIndex
177   Записывает в Node.SimModule значение SimModule
178   Записывает в Node.Parent значение OriginalParentIdx
179   Вызывает Node.Children.Add(AtIndex)
180   Вызывает SimModule->SetTreeIndex(NewIndex)
183 Возвращает NewIndex
```

<a id="sym-1419610"></a>

## Chaos::FSimModuleTree::DeleteNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 186 · function

```
void Chaos::FSimModuleTree::DeleteNode(int AtIndex)
```

AST · строки 186–221

```
189 Если (bModularVehicle_DisableAllSimulationAfterDestruction_Enable)
191   Вызывает SetSimulationEnabled(false)
196 Объявляет — int ParentIndex = SimulationModuleTree[AtIndex].Parent;
198 Если (ParentIndex >= 0)
201   Вызывает SimulationModuleTree[ParentIndex].Children.Remove(AtIndex)
205 Перебор — for (int ChildIndex : SimulationModuleTree[AtIndex].Children)
207   Если (ParentIndex >= 0)
209     Вызывает SimulationModuleTree[ParentIndex].Children.Add(ChildIndex)
211   Записывает в SimulationModuleTree[ChildIndex].Parent значение ParentIndex
214 Записывает в SimulationModuleTree[AtIndex].Parent значение FSimModuleNode::INVALID_IDX
215 Вызывает SimulationModuleTree[AtIndex].Children.Empty()
216 Операция — delete SimulationModuleTree[AtIndex].SimModule
217 Записывает в SimulationModuleTree[AtIndex].SimModule значение nullptr
219 Вызывает FreeList.Push(AtIndex)
```

<a id="sym-1419611"></a>

## Chaos::FSimModuleTree::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 224 · function

```
void Chaos::FSimModuleTree::Simulate(float DeltaTime,FAllInputs & Inputs,IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * RootParticle)
```

AST · строки 224–254

```
226 Вызывает SCOPE_CYCLE_COUNTER(STAT_ModularVehicle_SimulateTree)
228 Если (IsSimulationEnabled())
230   Если (PhysicsProxy && RootParticle)
232     Вызывает UpdateVehicleState(RootParticle)
234     Вызывает UpdateModuleVelocites(PhysicsProxy, RootParticle, Inputs.GetControls().InputsNonZero() || Inputs.bKeepVehicleAwake)
237   Объявляет — TArray<int> RootNodes;
238   Вызывает GetRootNodes(RootNodes)
240   Если (SimTreeProcessingOrder == ESimTreeProcessingOrder::LeafFirstBFS)
242     Вызывает SimulateNodeBFS(DeltaTime, Inputs, RootNodes, PhysicsProxy, RootParticle)
244   Иначе
244     Если (SimTreeProcessingOrder != ESimTreeProcessingOrder::ManualOverride)
246       Перебор — for (int RootIndex : RootNodes)
248         Вызывает SimulateNode(DeltaTime, Inputs, RootIndex, PhysicsProxy, RootParticle)
```

<a id="sym-1419612"></a>

## Chaos::FSimModuleTree::OnContactModification

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 256 · function

```
void Chaos::FSimModuleTree::OnContactModification(FCollisionContactModifier & Modifier,IPhysicsProxyBase * PhysicsProxy)
```

AST · строки 256–264

```
258 Объявляет — TArray<int> RootNodes;
259 Вызывает GetRootNodes(RootNodes)
260 Перебор — for (int RootIndex : RootNodes)
262   Вызывает OnContactModificationInternal(RootIndex, Modifier, PhysicsProxy)
```

<a id="sym-1419613"></a>

## Chaos::FSimModuleTree::SimulateNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 266 · function

```
void Chaos::FSimModuleTree::SimulateNode(float DeltaTime,FAllInputs & Inputs,int NodeIndex,IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * ParticleHandle)
```

AST · строки 266–307

```
268 Если (ISimulationModuleBase* Module = AccessSimModule(NodeIndex))
270   Если (SimTreeProcessingOrder == ESimTreeProcessingOrder::RootFirst || SimTreeProcessingOrder == ESimTreeProcessingOrder::ManualOverride)
272     Если (Module->IsEnabled())
274       Вызывает Module->Simulate(PhysicsProxy, ParticleHandle, DeltaTime, Inputs, *this)
276       Если (IsAnimationEnabled() && Module->IsAnimationEnabled())
278         Вызывает Module->Animate()
279         Вызывает UpdateClusterUnionTransformsIfRequired(PhysicsProxy, Module)
284   Если (SimTreeProcessingOrder != ESimTreeProcessingOrder::ManualOverride)
286     Перебор — for (int ChildIdx : GetChildren(NodeIndex))
288       Вызывает SimulateNode(DeltaTime, Inputs, ChildIdx, PhysicsProxy, ParticleHandle)
292   Если (SimTreeProcessingOrder == ESimTreeProcessingOrder::LeafFirst)
294     Если (Module->IsEnabled())
296       Вызывает Module->Simulate(PhysicsProxy, ParticleHandle, DeltaTime, Inputs, *this)
298       Если (IsAnimationEnabled() && Module->IsAnimationEnabled())
300         Вызывает Module->Animate()
301         Вызывает UpdateClusterUnionTransformsIfRequired(PhysicsProxy, Module)
```

<a id="sym-1419614"></a>

## Chaos::FSimModuleTree::UpdateClusterUnionTransformsIfRequired

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 310 · function

```
void Chaos::FSimModuleTree::UpdateClusterUnionTransformsIfRequired(IPhysicsProxyBase * PhysicsProxy,ISimulationModuleBase * Module)
```

AST · строки 310–335

```
312 Если (PhysicsProxy && Module && PhysicsProxy->GetType() == EPhysicsProxyType::ClusterUnionProxy)
314   Если (FClusterUnionPhysicsProxy* CUProxy = static_cast<FClusterUnionPhysicsProxy*>(PhysicsProxy))
316     Если (FPBDRigidClusteredParticleHandle* Particle = Module->GetClusterParticle(CUProxy))
318       Объявляет — const FSimModuleAnimationData& AnimData = Module->GetAnimationData();
319       Объявляет — uint16 AnimFlags = AnimData.AnimFlags;
320       Если (AnimFlags == Chaos::EAnimationFlags::AnimateRotation)
322         Объявляет — const FQuat& RestRotation = Module->GetInitialParticleTransform().GetRotation();
323         Вызывает Particle->ChildToParent().SetRotation(RestRotation * AnimData.CombinedRotation)
326       Если (AnimFlags == Chaos::EAnimationFlags::AnimatePosition)
328         Объявляет — FVector Movement = Module->GetComponentTransform().TransformVector(AnimData.AnimationLocOffset);
329         Объявляет — FVector RestPos = Module->GetInitialParticleTransform().GetTranslation();
330         Вызывает Particle->ChildToParent().SetTranslation(RestPos + Movement)
```

<a id="sym-1419615"></a>

## Chaos::FSimModuleTree::SimulateNodeBFS

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 337 · function

```
void Chaos::FSimModuleTree::SimulateNodeBFS(float DeltaTime,FAllInputs & Inputs,const TArray<int> & RootNodes,IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * ParticleHandle)
```

AST · строки 337–384

```
339 Объявляет — TQueue<int> Queue;
340 Объявляет — TArray<int> Stack;
342 Перебор — for (int Idx : RootNodes)
344   Если (AccessSimModule(Idx))
346     Вызывает Queue.Enqueue(Idx)
350 Цикл с условием — while (!Queue.IsEmpty())
352   Объявляет — int OutNode = -1;
353   Вызывает Queue.Dequeue(OutNode)
354   Если (OutNode >= 0)
356     Вызывает Stack.Push(OutNode)
357     Перебор — for (int Idx : GetChildren(OutNode))
359       Если (AccessSimModule(Idx))
361         Вызывает Queue.Enqueue(Idx)
367 Цикл с условием — while (!Stack.IsEmpty())
369   Объявляет — int Node = Stack.Pop();
370   Если (ISimulationModuleBase* Module = AccessSimModule(Node))
372     Если (Module->IsEnabled())
374       Вызывает Module->Simulate(PhysicsProxy, ParticleHandle, DeltaTime, Inputs, *this)
376       Если (IsAnimationEnabled() && Module->IsAnimationEnabled())
378         Вызывает Module->Animate()
379         Вызывает UpdateClusterUnionTransformsIfRequired(PhysicsProxy, Module)
```

<a id="sym-1419616"></a>

## Chaos::FSimModuleTree::OnContactModificationInternal

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 386 · function

```
void Chaos::FSimModuleTree::OnContactModificationInternal(int NodeIndex,FCollisionContactModifier & Modifier,IPhysicsProxyBase * PhysicsProxy)
```

AST · строки 386–396

```
388 Если (ISimulationModuleBase* Module = AccessSimModule(NodeIndex))
390   Вызывает Module->OnContactModification(Modifier, PhysicsProxy)
392 Перебор — for (int ChildIdx : GetChildren(NodeIndex))
394   Вызывает OnContactModificationInternal(ChildIdx, Modifier, PhysicsProxy)
```

<a id="sym-1419617"></a>

## Chaos::FSimModuleTree::DeleteNodesBelow

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 399 · function

```
void Chaos::FSimModuleTree::DeleteNodesBelow(int AtIndex)
```

AST · строки 399–416

```
401 Если (IsValidNode(AtIndex))
403   Перебор — for (int ChildIdx : GetChildren(AtIndex))
405     Вызывает DeleteNodesBelow(ChildIdx)
408   Операция — delete SimulationModuleTree[AtIndex].SimModule
409   Записывает в SimulationModuleTree[AtIndex].SimModule значение nullptr
410   Вызывает SimulationModuleTree[AtIndex].Children.Empty()
411   Записывает в SimulationModuleTree[AtIndex].Parent значение FSimModuleNode ::INVALID_IDX
413   Вызывает FreeList.Push(AtIndex)
```

<a id="sym-1419618"></a>

## Chaos::FSimModuleTree::GetRootNodes

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 419 · function

```
void Chaos::FSimModuleTree::GetRootNodes(TArray<int> & RootNodesOut)
```

AST · строки 419–431

```
421 Вызывает RootNodesOut.Empty()
424 Цикл — for (int i = 0; i < SimulationModuleTree.Num(); i++)
426   Если (SimulationModuleTree[i].SimModule != nullptr && SimulationModuleTree[i].Parent == FSimModuleNode::INVALID_IDX)
428     Вызывает RootNodesOut.Add(i)
```

<a id="sym-1419619"></a>

## Chaos::FSimModuleTree::UpdateModuleVelocites

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 433 · function

```
void Chaos::FSimModuleTree::UpdateModuleVelocites(IPhysicsProxyBase * PhysicsProxy,Chaos::FPBDRigidParticleHandle * RootParticle,bool bWake)
```

AST · строки 433–517

```
435 Вызывает check(RootParticle)
436 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
438 Если (PhysicsProxy && bWake && !SimulationModuleTree.IsEmpty())
440   Если (PhysicsProxy->GetType() == EPhysicsProxyType::ClusterUnionProxy)
442     Если (FClusterUnionPhysicsProxy* CUProxy = static_cast<FClusterUnionPhysicsProxy*>(PhysicsProxy))
444       Если (bWake && !SimulationModuleTree.IsEmpty())
446         Объявляет — const FPhysicsObjectHandle& PhysicsObject = CUProxy->GetPhysicsObjectHandle();
448         Объявляет — Chaos::FWritePhysicsObjectInterface_Internal WriteInterface = Chaos::FPhysicsObjectInternalInterface::GetWrite();
449         Вызывает WriteInterface.WakeUp({ &PhysicsObject, 1 })
455   Если (PhysicsProxy->GetType() == EPhysicsProxyType::SingleParticleProxy)
457     Если (FSingleParticlePhysicsProxy* ParticleProxy = static_cast<FSingleParticlePhysicsProxy*>(PhysicsProxy))
459       Объявляет — const FPhysicsObjectHandle& PhysicsObject = ParticleProxy->GetPhysicsObject();
461       Объявляет — Chaos::FWritePhysicsObjectInterface_Internal WriteInterface = Chaos::FPhysicsObjectInternalInterface::GetWrite();
462       Вызывает WriteInterface.WakeUp({ &PhysicsObject, 1 })
468 Если (RootParticle)
471   Цикл — for (int i = 0; i < SimulationModuleTree.Num(); i++)
473     Если (ISimulationModuleBase* Module = SimulationModuleTree[i].SimModule)
475       Объявляет — const FTransform BodyTransform(RootParticle->GetR(), RootParticle->GetX());
477       Если (Module->IsBehaviourType(eSimModuleTypeFlags::Velocity))
479         Объявляет — Chaos::FPBDRigidParticleHandle* Particle = RootParticle;
480         Если (Particle)
482           Объявляет — const FTransform& OffsetTransform = Module->GetComponentTransform();
483           Объявляет — FVector LocalPos = Module->GetParentRelativeTransform().GetLocation();
484           Объявляет — FVector WorldLocation = BodyTransform.TransformPosition(LocalPos);
485           Объявляет — const Chaos::FVec3 Arm = WorldLocation - Particle->GetX();
488           Объявляет — Chaos::FPBDRigidParticleHandle* GroundParticle = nullptr;
489           Объявляет — FVector GroundVel = FVector::ZeroVector;
490           Если (FWheelBaseInterface* Wheel = Module->Cast<FWheelBaseInterface>())
492             Записывает в GroundParticle значение Wheel->GetGroundBody()
493             Если (GroundParticle && GroundParticle != RootParticle)
495               Объявляет — const Chaos::FVec3 GroundArm = WorldLocation - GroundParticle->GetX();
496               Записывает в GroundVel значение GroundParticle->GetV() - Chaos::FVec3::CrossProduct(GroundArm, GroundParticle->GetW())
500           Объявляет — FVector WorldVelocity = Particle->GetV() - Chaos::FVec3::CrossProduct(Arm, Particle->GetW()) - GroundVel;
501           Объявляет — FVector LocalVelocity = OffsetTransform.InverseTransformVector(BodyTransform.InverseTransformVector(WorldVelocity));
503           Объявляет — FVector LocalAngular = BodyTransform.InverseTransformVector(Particle->GetW());
504           Записывает в LocalAngular значение Module->GetClusteredTransform().InverseTransformVector(LocalAngular)
506           Вызывает Module->SetLocalLinearVelocity(LocalVelocity)
507           Вызывает Module->SetLocalAngularVelocity(LocalAngular)
```

<a id="sym-1419620"></a>

## Chaos::FSimModuleTree::UpdateVehicleState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 519 · function

```
void Chaos::FSimModuleTree::UpdateVehicleState(Chaos::FPBDRigidParticleHandle * RootParticle)
```

AST · строки 519–538

```
521 Вызывает check(RootParticle)
522 Вызывает Chaos::EnsureIsInPhysicsThreadContext()
524 Если (RootParticle)
526   Объявляет — const FTransform BodyTransform(RootParticle->GetR(), RootParticle->GetX());
528   Записывает в VehicleState.Position значение RootParticle->GetX()
529   Записывает в VehicleState.Rotation значение RootParticle->GetR()
530   Записывает в VehicleState.ForwardDir значение BodyTransform.GetUnitAxis(EAxis::X)
531   Записывает в VehicleState.UpDir значение BodyTransform.GetUnitAxis(EAxis::Z)
532   Записывает в VehicleState.RightDir значение BodyTransform.GetUnitAxis(EAxis::Y)
533   Записывает в VehicleState.ForwardSpeedKmh значение Chaos::CmSToKmH(FVector::DotProduct(RootParticle->GetV(), VehicleState.ForwardDir))
534   Записывает в VehicleState.AngularVelocityRad значение RootParticle->GetW()
535   Записывает в VehicleState.LinearVelocity значение RootParticle->GetV()
```

<a id="sym-1419621"></a>

## Chaos::FSimModuleTree::GenerateReplicationStructure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 540 · function

```
void Chaos::FSimModuleTree::GenerateReplicationStructure(Chaos::FModuleNetDataArray & NetData)
```

AST · строки 540–563

```
542 Вызывает SCOPE_CYCLE_COUNTER(STAT_ModularVehicle_GenerateReplicationStructure)
544 Если (!bModularVehicle_NetworkData_Enable)
546   Завершает вызов без значения
549 Объявляет — const TArray<FSimModuleNode>& Tree = SimulationModuleTree;
550 Вызывает NetData.Reset(Tree.Num())
551 Цикл — for (int Index = 0; Index < Tree.Num(); Index++)
553   Если (ISimulationModuleBase* SimModule = Tree[Index].SimModule)
555     Объявляет — TSharedPtr<FModuleNetData>&& Data = SimModule->GenerateNetData(Index);
557     Если (Data)
559       Вызывает NetData.Emplace(Data)
```

<a id="sym-1419622"></a>

## Chaos::FSimModuleTree::SetNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 565 · function

```
void Chaos::FSimModuleTree::SetNetState(Chaos::FModuleNetDataArray & ModuleDatas)
```

AST · строки 565–589

```
567 Вызывает SCOPE_CYCLE_COUNTER(STAT_ModularVehicle_SetNetState)
569 Если (!bModularVehicle_NetworkData_Enable)
571   Завершает вызов без значения
576 Вызывает GenerateReplicationStructure(ModuleDatas)
579 Перебор — for (TSharedPtr<FModuleNetData>& DataElement : ModuleDatas)
581   Если (!SimulationModuleTree.IsEmpty() && DataElement && DataElement->SimArrayIndex < SimulationModuleTree.Num())
583     Если (ISimulationModuleBase* SimModule = SimulationModuleTree[DataElement->SimArrayIndex].SimModule)
585       Вызывает DataElement->FillNetState(SimModule)
```

<a id="sym-1419623"></a>

## Chaos::FSimModuleTree::SetSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 591 · function

```
void Chaos::FSimModuleTree::SetSimState(const Chaos::FModuleNetDataArray & ModuleDatas)
```

AST · строки 591–610

```
593 Вызывает SCOPE_CYCLE_COUNTER(STAT_ModularVehicle_SetSimState)
595 Если (!bModularVehicle_NetworkData_Enable)
597   Завершает вызов без значения
600 Перебор — for (const TSharedPtr<FModuleNetData>& DataElement : ModuleDatas)
602   Если (!SimulationModuleTree.IsEmpty() && DataElement && DataElement->SimArrayIndex < SimulationModuleTree.Num())
604     Если (ISimulationModuleBase* SimModule = SimulationModuleTree[DataElement->SimArrayIndex].SimModule)
606       Вызывает DataElement->FillSimState(SimModule)
```

<a id="sym-1419624"></a>

## Chaos::FSimModuleTree::InterpolateState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimModuleTree.cpp, строка 613 · function

```
void Chaos::FSimModuleTree::InterpolateState(const float LerpFactor,Chaos::FModuleNetDataArray & LerpDatas,const Chaos::FModuleNetDataArray & MinDatas,const Chaos::FModuleNetDataArray & MaxDatas)
```

AST · строки 613–616

```
614 Пустое тело функции.
```

<a id="sym-1419625"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogSimulationModule)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1419626"></a>

## Chaos::ISimulationModuleBase::AddLocalForceAtPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 13 · function

```
void Chaos::ISimulationModuleBase::AddLocalForceAtPosition(const FVector & Force,const FVector & Position,bool bAllowSubstepping,bool bIsLocalForce,bool bLevelSlope,const FColor & DebugColorIn)
```

AST · строки 13–20

```
15 Записывает в AppliedForce значение Force
16 Если (SimModuleTree)
18   Вызывает SimModuleTree->AccessDeferredForces().Add(FDeferredForcesModular::FApplyForceAtPositionData(ComponentTransform, TransformIndex, ParticleIdx.Idx, Force, GetParentRelativeTransform().GetTranslation()+Position, bAllowSubstepping, bIsLocalForce, bLevelSlope, DebugColorIn))
```

<a id="sym-1419627"></a>

## Chaos::ISimulationModuleBase::AddForceAtCOMPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 22 · function

```
void Chaos::ISimulationModuleBase::AddForceAtCOMPosition(const FVector & Force,const FVector & OffsetFromCOM,bool bAllowSubstepping,bool bLevelSlope,const FColor & DebugColorIn)
```

AST · строки 22–29

```
24 Записывает в AppliedForce значение Force
25 Если (SimModuleTree)
27   Вызывает SimModuleTree->AccessDeferredForces().AddCOM(FDeferredForcesModular::FApplyForceAtPositionData(ComponentTransform, TransformIndex, ParticleIdx.Idx, Force, OffsetFromCOM, bAllowSubstepping, false, bLevelSlope, DebugColorIn))
```

<a id="sym-1419628"></a>

## Chaos::ISimulationModuleBase::AddLocalForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 31 · function

```
void Chaos::ISimulationModuleBase::AddLocalForce(const FVector & Force,bool bAllowSubstepping,bool bIsLocalForce,bool bLevelSlope,const FColor & DebugColorIn)
```

AST · строки 31–38

```
33 Записывает в AppliedForce значение Force
34 Если (SimModuleTree)
36   Вызывает SimModuleTree->AccessDeferredForces().Add(FDeferredForcesModular::FApplyForceAtPositionData(ComponentTransform, TransformIndex, ParticleIdx.Idx, Force, GetParentRelativeTransform().GetTranslation(), bAllowSubstepping, bIsLocalForce, bLevelSlope, DebugColorIn))
```

<a id="sym-1419629"></a>

## Chaos::ISimulationModuleBase::AddLocalTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 40 · function

```
void Chaos::ISimulationModuleBase::AddLocalTorque(const FVector & Torque,bool bAllowSubstepping,bool bAccelChangeIn,const FColor & DebugColorIn)
```

AST · строки 40–46

```
42 Если (SimModuleTree)
44   Вызывает SimModuleTree->AccessDeferredForces().Add(FDeferredForcesModular::FAddTorqueInRadiansData(ComponentTransform, TransformIndex, ParticleIdx.Idx, Torque, bAllowSubstepping, bAccelChangeIn, DebugColorIn))
```

<a id="sym-1419630"></a>

## Chaos::ISimulationModuleBase::GetParent

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 48 · function

```
ISimulationModuleBase * Chaos::ISimulationModuleBase::GetParent()
```

AST · строки 48–51

```
50 Возвращает (SimModuleTree != nullptr) ? SimModuleTree->AccessSimModule(SimModuleTree->GetParent(SimTreeIndex)) : nullptr
```

<a id="sym-1419631"></a>

## Chaos::ISimulationModuleBase::GetFirstChild

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 53 · function

```
ISimulationModuleBase * Chaos::ISimulationModuleBase::GetFirstChild()
```

AST · строки 53–64

```
55 Если (SimModuleTree)
57   Объявляет — const TSet<int32>& Children = SimModuleTree->GetChildren(SimTreeIndex);
58   Если (const auto It = Children.CreateConstIterator(); It)
60     Возвращает SimModuleTree->AccessSimModule(*It)
63 Возвращает nullptr
```

<a id="sym-1419632"></a>

## Chaos::ISimulationModuleBase::GetSimBlackboard

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 66 · function

```
FVehicleBlackboard * Chaos::ISimulationModuleBase::GetSimBlackboard()
```

AST · строки 66–69

```
68 Возвращает SimModuleTree ? SimModuleTree->GetSimBlackboard() : nullptr
```

<a id="sym-1419633"></a>

## Chaos::ISimulationModuleBase::GetClusterParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 71 · function

```
FPBDRigidClusteredParticleHandle * Chaos::ISimulationModuleBase::GetClusterParticle(FClusterUnionPhysicsProxy * Proxy)
```

AST · строки 71–97

```
79 Записывает в CachedParticle значение nullptr
81 Объявляет — FPBDRigidsEvolutionGBF& Evolution = *static_cast<FPBDRigidsSolver*>(Proxy->GetSolver<FPBDRigidsSolver>())->GetEvolution();
82 Объявляет — FClusterUnionManager& ClusterUnionManager = Evolution.GetRigidClustering().GetClusterUnionManager();
83 Объявляет — const FClusterUnionIndex& CUI = Proxy->GetClusterUnionIndex();
85 Если (FClusterUnion* ClusterUnion = ClusterUnionManager.FindClusterUnion(CUI))
87   Объявляет — FPBDRigidClusteredParticleHandle* ClusterHandle = ClusterUnion->InternalCluster;
88   Объявляет — TArray<FPBDRigidParticleHandle*> Particles = ClusterUnion->ChildParticles;
90   Если (FPBDRigidParticleHandle* Particle = GetParticleFromUniqueIndex(ParticleIdx.Idx, Particles))
92     Записывает в CachedParticle значение Particle->CastToClustered()
96 Возвращает CachedParticle
```

<a id="sym-1419634"></a>

## Chaos::ISimulationModuleBase::GetParticleFromUniqueIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 99 · function

```
FPBDRigidParticleHandle * Chaos::ISimulationModuleBase::GetParticleFromUniqueIndex(int32 ParticleUniqueIdx,TArray<FPBDRigidParticleHandle * > & Particles)
```

AST · строки 99–113

```
101 Перебор — for (FPBDRigidParticleHandle* Particle : Particles)
103   Если (Particle && Particle->UniqueIdx().IsValid())
105     Если (ParticleUniqueIdx == Particle->UniqueIdx().Idx)
107       Возвращает Particle
112 Возвращает nullptr
```

<a id="sym-1419635"></a>

## Chaos::ISimulationModuleBase::SetAnimationData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 115 · function

```
void Chaos::ISimulationModuleBase::SetAnimationData(const FName & BoneNameIn,const FVector & AnimationOffsetIn,int AnimationSetupIndexIn)
```

AST · строки 115–120

```
117 Записывает в AnimationData.BoneName значение BoneNameIn
118 Записывает в AnimationData.AnimationSetupIndex значение AnimationSetupIndexIn
119 Записывает в AnimationOffset значение AnimationOffsetIn
```

<a id="sym-1419636"></a>

## Chaos::ISimulationModuleBase::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 122 · function

```
bool Chaos::ISimulationModuleBase::GetDebugString(FString & StringOut) const
```

AST · строки 122–128

```
124 Обновляет StringOut операцией += с FString::Format(TEXT("{0}: TreeIndex {1}, Enabled {2}, InCluster {3}, TFormIdx {4}, ") , { GetDebugName(), GetTreeIndex(), IsEnabled(), IsClustered(), GetTransformIndex() })
127 Возвращает true
```

<a id="sym-1419637"></a>

## Chaos::ISimulationModuleBase::GetParentRelativeTransform

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 130 · function

```
const FTransform & Chaos::ISimulationModuleBase::GetParentRelativeTransform() const
```

Границы Ctags · строки 130–140

```
132 Если (bClustered)
134   Возвращает GetClusteredTransform()
136 Иначе
138   Возвращает GetIntactTransform()
```

<a id="sym-1419638"></a>

## Chaos::FSimOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 143 · function

```
void Chaos::FSimOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

AST · строки 143–159

```
145 Если (SimModule)
147   Записывает в AnimationData значение SimModule->GetAnimationData()
148   Обновляет AnimationData.AnimationLocOffset операцией += с SimModule->GetAnimationOffset()
149   Записывает в ModuleGuid значение SimModule->GetGuid()
152 Ветка препроцессора — #if UE_BUILD_DEBUG
153   Если (SimModule)
155     Вызывает DebugString.Empty()
156     Вызывает SimModule->GetDebugString(DebugString)
```

<a id="sym-1419639"></a>

## Chaos::FSimOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SimulationModuleBase.cpp, строка 161 · function

```
void Chaos::FSimOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

AST · строки 161–178

```
163 Записывает в bEnabled значение InNext.bEnabled
164 Записывает в ModuleGuid значение InNext.ModuleGuid
166 Записывает в AnimationData.AnimationSetupIndex значение InNext.AnimationData.AnimationSetupIndex
167 Записывает в AnimationData.AnimFlags значение InNext.AnimationData.AnimFlags
168 Записывает в AnimationData.CombinedRotation значение InNext.AnimationData.CombinedRotation
169 Если (AnimationData.AnimFlags & EAnimationFlags::AnimatePosition)
171   Записывает в AnimationData.AnimationLocOffset значение FMath::Lerp(InCurrent.AnimationData.AnimationLocOffset, InNext.AnimationData.AnimationLocOffset, Alpha)
174 Если (AnimationData.AnimFlags & EAnimationFlags::AnimateRotation)
176   Записывает в AnimationData.AnimationRotOffset значение FMath::Lerp(InCurrent.AnimationData.AnimationRotOffset, InNext.AnimationData.AnimationRotOffset, Alpha)
```

<a id="sym-1419640"></a>

## Chaos::FSuspensionBaseInterface::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SuspensionBaseInterface.cpp, строка 8 · function

```
bool Chaos::FSuspensionBaseInterface::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 8–11

```
10 Возвращает (InType & Raycast)
```

<a id="sym-1419641"></a>

## Chaos::FSuspensionBaseInterface::SetTargetPoint

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/SuspensionBaseInterface.cpp, строка 13 · function

```
void Chaos::FSuspensionBaseInterface::SetTargetPoint(const FSuspensionTargetPoint & InTargetPoint)
```

Выполняет присваивание TargetPoint из InTargetPoint. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в TargetPoint значение InTargetPoint
```

<a id="sym-1419642"></a>

## Chaos::FThrusterSimModule::FThrusterSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ThrusterModule.cpp, строка 14 · function

```
Chaos::FThrusterSimModule::FThrusterSimModule(const FThrusterSettings & Settings)
```

AST · строки 14–18

```
15 Инициализирует — : TSimModuleSettings<FThrusterSettings>(Settings)
16 Пустое тело функции.
```

<a id="sym-1419643"></a>

## Chaos::FThrusterSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ThrusterModule.cpp, строка 20 · function

```
void Chaos::FThrusterSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 20–33

```
22 Записывает в SteerAngleDegrees значение 0.0f
23 Если (Setup().SteeringEnabled)
25   Записывает в SteerAngleDegrees значение Setup().SteeringEnabled ? Inputs.GetControls().GetMagnitude(TEXT("Steering")) * Setup().MaxSteeringAngle : 0.0f
29 Объявляет — float BoostEffect = Inputs.GetControls().GetMagnitude(BoostControlName) * Setup().BoostMultiplier;
30 Объявляет — FVector Force = Setup().ForceAxis * Setup().MaxThrustForce * Inputs.GetControls().GetMagnitude(ThrottleControlName) * (1.0f + BoostEffect);
31 Объявляет — FQuat Steer = FQuat(Setup().SteeringAxis, FMath::DegreesToRadians(SteerAngleDegrees) * Setup().SteeringForceEffect);
32 Вызывает AddLocalForceAtPosition(Steer.RotateVector(Force), Setup().ForceOffset, true, false, false, FColor::Magenta)
```

<a id="sym-1419644"></a>

## Chaos::FThrusterSimModule::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/ThrusterModule.cpp, строка 35 · function

```
void Chaos::FThrusterSimModule::Animate()
```

AST · строки 35–39

```
37 Записывает в AnimationData.AnimFlags значение EAnimationFlags::AnimateRotation
38 Записывает в AnimationData.AnimationRotOffset.Yaw значение SteerAngleDegrees
```

<a id="sym-1419645"></a>

## Chaos::FTorqueSimModule::TransmitTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TorqueSimModule.cpp, строка 15 · function

```
void Chaos::FTorqueSimModule::TransmitTorque(const FSimModuleTree & ModuleTree,float PushedTorque,float BrakeTorque,float GearingRatio,float ClutchSlip)
```

AST · строки 15–61

```
17 Если (FMath::Abs(GearingRatio) > SMALL_NUMBER && !ModuleTree.IsEmpty())
19   Объявляет — int ParentIndex = ModuleTree.GetParent(SimTreeIndex);
21   Объявляет — const TSet<int>& Children = ModuleTree.GetChildren(SimTreeIndex);
23   Записывает в LoadTorque значение 0
24   Записывает в BrakingTorque значение BrakeTorque
25   Объявляет — float AverageChildVelocity = 0.0f;
26   Объявляет — int NumVelocities = 0;
27   Перебор — for (int ChildIndex : Children)
30     Если (ModuleTree.GetSimModule(SimTreeIndex)->GetSimType() == ModuleTree.GetSimModule(ChildIndex)->GetSimType())
32       Переходит к следующей итерации — continue;
35     Объявляет — ISimulationModuleBase* Module = ModuleTree.AccessSimModule(ChildIndex);
36     Если (FTorqueSimModule* Interface = Module->Cast<FTorqueSimModule>())
40       Вызывает Interface->SetDriveTorque(PushedTorque * GearingRatio * ClutchSlip / Children.Num())
43       Обновляет BrakingTorque операцией += с Interface->GetBrakingTorque() * ClutchSlip
46       Обновляет AverageChildVelocity операцией += с (Interface->AngularVelocity * GearingRatio)
48       Операция — NumVelocities++
52   Если (NumVelocities > 0)
54     Объявляет — float DiffVelocity = (AverageChildVelocity / NumVelocities) - AngularVelocity;
55     Обновляет AngularVelocity операцией += с DiffVelocity * ClutchSlip
58   Обновляет BrakingTorque операцией /= с FMath::Abs(GearingRatio)
```

<a id="sym-1419646"></a>

## Chaos::FTorqueSimModule::IntegrateAngularVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TorqueSimModule.cpp, строка 67 · function

```
void Chaos::FTorqueSimModule::IntegrateAngularVelocity(float DeltaTime,float Inertia,float MaxRotationVel)
```

AST · строки 67–104

```
69 Вызывает ensure(BrakingTorque >= 0.0f)
72 Обновляет AngularVelocity операцией += с ((DriveTorque + LoadTorque) * DeltaTime) / Inertia
76 Если (AngularVelocity > 0.0f)
78   Обновляет AngularVelocity операцией -= с (BrakingTorque * DeltaTime) / Inertia
79   Если (AngularVelocity < 0.0f)
81     Записывает в AngularVelocity значение 0.0f
84 Иначе
86   Обновляет AngularVelocity операцией += с (BrakingTorque * DeltaTime) / Inertia
87   Если (AngularVelocity > 0.0f)
89     Записывает в AngularVelocity значение 0.0f
94 Записывает в AngularVelocity значение FMath::Clamp(AngularVelocity, -MaxRotationVel, MaxRotationVel)
97 Обновляет AngularPosition операцией += с AngularVelocity * DeltaTime
99 Объявляет — int ExcessRotations = (int)(AngularPosition / TWO_PI);
100 Обновляет AngularPosition операцией -= с ExcessRotations * TWO_PI
102 Вызывает UE_LOGF(LogSimulationModule, Log, "%ls: DriveTorque %4.2f, BrakingTorque %4.2f, LoadTorque %4.2f, Speed %4.2f rad/sec, RPM %4.2f, AngularPosition %4.2f, Inertia %4.2f" , *GetDebugName(), DriveTorque, BrakingTorque, LoadTorque, AngularVelocity, GetRPM(), AngularPosition, Inertia)
```

<a id="sym-1419647"></a>

## Chaos::FTorqueSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TorqueSimModule.cpp, строка 106 · function

```
void Chaos::FTorqueSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

AST · строки 106–113

```
108 Если (FTorqueSimModule* Sim = static_cast<FTorqueSimModule*>(SimModule))
110   Записывает в Sim->AngularVelocity значение AngularVelocity
111   Записывает в Sim->AngularPosition значение AngularPosition
```

<a id="sym-1419648"></a>

## Chaos::FTorqueSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TorqueSimModule.cpp, строка 115 · function

```
void Chaos::FTorqueSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

AST · строки 115–122

```
117 Если (const FTorqueSimModule* Sim = static_cast<const FTorqueSimModule*>(SimModule))
119   Записывает в AngularVelocity значение Sim->AngularVelocity
120   Записывает в AngularPosition значение Sim->AngularPosition
```

<a id="sym-1419649"></a>

## Chaos::FTorqueSimModuleData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TorqueSimModule.cpp, строка 124 · function

```
void Chaos::FTorqueSimModuleData::Lerp(const float LerpFactor,const FModuleNetData & Min,const FModuleNetData & Max)
```

AST · строки 124–134

```
126 Объявляет — const FTorqueSimModuleData& MinData = static_cast<const FTorqueSimModuleData&>(Min);
127 Объявляет — const FTorqueSimModuleData& MaxData = static_cast<const FTorqueSimModuleData&>(Max);
129 Записывает в AngularVelocity значение FMath::Lerp(MinData.AngularVelocity, MaxData.AngularVelocity, LerpFactor)
130 Записывает в AngularPosition значение FMath::Lerp(MinData.AngularPosition, MaxData.AngularPosition, LerpFactor)
131 Записывает в DriveTorque значение FMath::Lerp(MinData.DriveTorque, MaxData.DriveTorque, LerpFactor)
132 Записывает в LoadTorque значение FMath::Lerp(MinData.LoadTorque, MaxData.LoadTorque, LerpFactor)
133 Записывает в BrakingTorque значение FMath::Lerp(MinData.BrakingTorque, MaxData.BrakingTorque, LerpFactor)
```

<a id="sym-1419650"></a>

## Chaos::FTorqueSimModuleData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TorqueSimModule.cpp, строка 138 · function

```
FString Chaos::FTorqueSimModuleData::ToString() const
```

AST · строки 138–142

```
140 Возвращает FString::Printf(TEXT("Module:%s AngularVelocity:%f AngularPosition:%f"), *DebugString, AngularVelocity, AngularPosition)
```

<a id="sym-1419651"></a>

## Chaos::FTransmissionSimModule::FTransmissionSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 14 · function

```
Chaos::FTransmissionSimModule::FTransmissionSimModule(const FTransmissionSettings & Settings)
```

AST · строки 14–23

```
15 Инициализирует — : TSimModuleSettings<FTransmissionSettings>(Settings) , CurrentGear(1) , TargetGear(1) , CurrentGearChangeTime(0.f) , PreviousGear(1) , AllowedToChangeGear(true) , GearHysteresisTimer(0.f)
22 Пустое тело функции.
```

<a id="sym-1419652"></a>

## Chaos::FTransmissionSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 25 · function

```
void Chaos::FTransmissionSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 25–126

```
28 Если (Setup().AutoReverse)
30   Если (Inputs.GetControls().GetMagnitude(ReverseControlName))
33     Если (TargetGear > 0)
35       Записывает в TargetGear значение -1
38   Иначе
41     Если (TargetGear < 0)
43       Записывает в TargetGear значение 1
48 Если (Setup().TransmissionType == FTransmissionSettings::ETransType::AutomaticType)
50   Если (AllowedToChangeGear == false)
52     Обновляет GearHysteresisTimer операцией -= с DeltaTime
53     Если (GearHysteresisTimer <= 0.0f)
55       Записывает в AllowedToChangeGear значение true
59   Если (!IsCurrentlyChangingGear() && AllowedToChangeGear)
62     Если (CurrentGear == 0)
64       Вызывает ChangeUp()
67     Объявляет — float EngineRPM = GetRPM();
69     Если (EngineRPM >= Setup().ChangeUpRPM)
71       Если (CurrentGear > 0)
73         Вызывает ChangeUp()
74         Записывает в AllowedToChangeGear значение false
75         Записывает в GearHysteresisTimer значение Setup().GearHysteresisTime
77       Иначе
79         Вызывает ChangeDown()
82     Иначе
82       Если (EngineRPM <= Setup().ChangeDownRPM && FMath::Abs(CurrentGear) > 1)
84         Если (CurrentGear > 0)
86           Вызывает ChangeDown()
88         Иначе
90           Вызывает ChangeUp()
95 Иначе
97   Если (Inputs.GetControls().GetMagnitude(ChangeUpControlName))
99     Вызывает ChangeUp()
101   Иначе
101     Если (Inputs.GetControls().GetMagnitude(ChangeDownControlName))
103       Вызывает ChangeDown()
107 Если (CurrentGear != TargetGear)
109   Обновляет CurrentGearChangeTime операцией -= с DeltaTime
110   Если (CurrentGearChangeTime <= 0.f)
112     Записывает в CurrentGearChangeTime значение 0.f
113     Записывает в CurrentGear значение TargetGear
117 Объявляет — float GearRatio = GetGearRatio(CurrentGear);
120 Если (FMath::Abs(GearRatio) > SMALL_NUMBER)
122   Объявляет — float BrakeTorque = 0.0f;
123   Вызывает TransmitTorque(VehicleModuleSystem, DriveTorque, BrakeTorque, GearRatio)
```

<a id="sym-1419653"></a>

## Chaos::FTransmissionSimModule::GetGearRatio

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 128 · function

```
float Chaos::FTransmissionSimModule::GetGearRatio(int32 InGear) const
```

AST · строки 128–144

```
130 Вызывает CorrectGearInputRange(InGear)
132 Если (InGear > 0)
134   Возвращает Setup().ForwardRatios[InGear - 1] * Setup().FinalDriveRatio
136 Иначе
136   Если (InGear < 0)
138     Возвращает -Setup().ReverseRatios[FMath::Abs(InGear) - 1] * Setup().FinalDriveRatio
140   Иначе
142     Возвращает 0.f
```

<a id="sym-1419654"></a>

## Chaos::FTransmissionSimModule::SetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 146 · function

```
void Chaos::FTransmissionSimModule::SetGear(int32 InGear,bool Immediate)
```

AST · строки 146–164

```
148 Вызывает CorrectGearInputRange(InGear)
150 Записывает в TargetGear значение InGear
152 Если (TargetGear != CurrentGear)
154   Если (Immediate || Setup().GearChangeTime == 0.f)
156     Записывает в CurrentGear значение TargetGear
158   Иначе
160     Записывает в CurrentGear значение 0
161     Записывает в CurrentGearChangeTime значение Setup().GearChangeTime
```

<a id="sym-1419655"></a>

## Chaos::FTransmissionSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 166 · function

```
bool Chaos::FTransmissionSimModule::GetDebugString(FString & StringOut) const
```

AST · строки 166–172

```
168 Вызывает FTorqueSimModule::GetDebugString(StringOut)
169 Обновляет StringOut операцией += с FString::Format(TEXT("CurrentGear {0}, Ratio {1}") , { CurrentGear, GetGearRatio(CurrentGear) })
171 Возвращает true
```

<a id="sym-1419656"></a>

## Chaos::FTransmissionSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 174 · function

```
void Chaos::FTransmissionSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

AST · строки 174–182

```
176 Если (FTransmissionSimModule* Sim = SimModule->Cast<FTransmissionSimModule>())
178   Записывает в Sim->CurrentGear значение CurrentGear
179   Записывает в Sim->TargetGear значение TargetGear
180   Записывает в Sim->CurrentGearChangeTime значение CurrentGearChangeTime
```

<a id="sym-1419657"></a>

## Chaos::FTransmissionSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 184 · function

```
void Chaos::FTransmissionSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

AST · строки 184–192

```
186 Если (const FTransmissionSimModule* Sim = SimModule->Cast<const FTransmissionSimModule>())
188   Записывает в CurrentGear значение Sim->CurrentGear
189   Записывает в TargetGear значение Sim->TargetGear
190   Записывает в CurrentGearChangeTime значение Sim->CurrentGearChangeTime
```

<a id="sym-1419658"></a>

## Chaos::FTransmissionSimModuleData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 194 · function

```
void Chaos::FTransmissionSimModuleData::Lerp(const float LerpFactor,const FModuleNetData & Min,const FModuleNetData & Max)
```

AST · строки 194–202

```
196 Объявляет — const FTransmissionSimModuleData& MinData = static_cast<const FTransmissionSimModuleData&>(Min);
197 Объявляет — const FTransmissionSimModuleData& MaxData = static_cast<const FTransmissionSimModuleData&>(Max);
199 Записывает в CurrentGear значение LerpFactor < 0.5 ? MinData.CurrentGear : MaxData.CurrentGear
200 Записывает в TargetGear значение LerpFactor < 0.5 ? MinData.TargetGear : MaxData.TargetGear
201 Записывает в CurrentGearChangeTime значение FMath::Lerp(MinData.CurrentGearChangeTime, MaxData.CurrentGearChangeTime, LerpFactor)
```

<a id="sym-1419659"></a>

## Chaos::FTransmissionSimModuleData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 205 · function

```
FString Chaos::FTransmissionSimModuleData::ToString() const
```

AST · строки 205–209

```
207 Возвращает FString::Printf(TEXT("Module:%s CurrentGear:%d TargetGear:%d CurrentGearChangeTime:%f"), *DebugString, CurrentGear, TargetGear, CurrentGearChangeTime)
```

<a id="sym-1419660"></a>

## Chaos::FTransmissionOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 212 · function

```
void Chaos::FTransmissionOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

AST · строки 212–226

```
214 Вызывает FSimOutputData::FillOutputState(SimModule)
216 Если (const FTransmissionSimModule* Sim = SimModule->Cast<const FTransmissionSimModule>())
218   Записывает в CurrentGear значение Sim->CurrentGear
220   Если (Sim->CurrentGear != Sim->PreviousGear)
222     Вызывает GearChangeEvents.Add(FGearChangeEvent(CurrentGear))
223     Записывает в Sim->PreviousGear значение Sim->CurrentGear
```

<a id="sym-1419661"></a>

## Chaos::FTransmissionOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 228 · function

```
void Chaos::FTransmissionOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

AST · строки 228–237

```
230 Вызывает FSimOutputData::Lerp(InCurrent, InNext, Alpha)
232 Объявляет — const FTransmissionOutputData& Current = static_cast<const FTransmissionOutputData&>(InCurrent);
233 Объявляет — const FTransmissionOutputData& Next = static_cast<const FTransmissionOutputData&>(InNext);
235 Записывает в CurrentGear значение Current.CurrentGear
236 Записывает в GearChangeEvents значение Next.GearChangeEvents
```

<a id="sym-1419662"></a>

## Chaos::FTransmissionOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/TransmissionModule.cpp, строка 240 · function

```
FString Chaos::FTransmissionOutputData::ToString()
```

AST · строки 240–244

```
242 Возвращает FString::Printf(TEXT("%s CurrentGear=%d") , *DebugString, CurrentGear)
```

<a id="sym-1419663"></a>

## FVehicleBlackboard::Invalidate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/VehicleBlackboard.cpp, строка 7 · function

```
void FVehicleBlackboard::Invalidate(FName ObjName)
```

Передаёт управление ObjectsByName.Remove с аргументами ObjName. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает ObjectsByName.Remove(ObjName)
```

<a id="sym-1419664"></a>

## FVehicleBlackboard::Invalidate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/VehicleBlackboard.cpp, строка 12 · function

```
void FVehicleBlackboard::Invalidate(EInvalidationReason Reason)
```

AST · строки 12–23

```
14 Выбор ветви — switch (Reason)
16   Ветка default
17   Ветка EInvalidationReason::FullReset
18     Вызывает ObjectsByName.Empty()
19     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1419665"></a>

## Chaos::FWheelSimModule::FWheelSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 21 · function

```
Chaos::FWheelSimModule::FWheelSimModule(const FWheelSettings & Settings)
```

AST · строки 21–31

```
22 Инициализирует — : TSimModuleSettings<FWheelSettings>(Settings) , BrakeTorque(0.0f) , ForceFromFriction(FVector::ZeroVector) , MassPerWheel(500.0f) , SteerAngleDegrees(0.0f) , bTouchingGround(false) , bPrevTouchingGround(false) , SlipAngle(0.0f)
30 Пустое тело функции.
```

<a id="sym-1419666"></a>

## Chaos::FWheelSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 33 · function

```
void Chaos::FWheelSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

AST · строки 33–245

```
35 Объявляет — float Re = Setup().Radius;
36 Объявляет — float K = 0.4f;
37 Объявляет — float TorqueScaling = 1.0f;
38 Объявляет — float TractionControlAndABSScaling = 0.98f;
40 Объявляет — float HandbrakeTorque = Setup().HandbrakeEnabled ? Inputs.GetControls().GetMagnitude(HandbrakeControlName) * Setup().HandbrakeTorque : 0.0f;
41 Записывает в SteerAngleDegrees значение Setup().SteeringEnabled ? Inputs.GetControls().GetMagnitude(SteeringControlName) * Setup().MaxSteeringAngle : 0.0f
42 Записывает в BrakeTorque значение Inputs.GetControls().GetMagnitude(BrakeControlName) * Setup().MaxBrakeTorque + HandbrakeTorque
43 Записывает в LoadTorque значение 0.0f
44 Записывает в ForceFromFriction значение FVector::ZeroVector
45 Объявляет — float TorqueFromGroundInteraction = 0.0f;
46 Объявляет — float AvailableGrip = 0.0f;
50 Если (Setup().AutoHandbrakeEnabled && LocalLinearVelocity.X < Setup().AutoHandbrakeVelocityThreshold && (Inputs.GetControls().GetMagnitude(BrakeControlName) < SMALL_NUMBER && Inputs.GetControls().GetMagnitude(ThrottleControlName) < SMALL_NUMBER))
52   Записывает в BrakeTorque значение Setup().HandbrakeTorque
55 Записывает в bTouchingGround значение ForceIntoSurface > SMALL_NUMBER
57 Если (bTouchingGround)
59   Объявляет — FRotator SteeringRotator(0.f, SteerAngleDegrees, 0.f);
60   Объявляет — FVector Vel = SteeringRotator.UnrotateVector(LocalLinearVelocity);
61   Объявляет — FVector LocalWheelVelocity = (Setup().Axis == EWheelAxis::X) ? FVector(Vel.X, Vel.Y, Vel.Z) : FVector(Vel.Y, Vel.X, Vel.Z);
62   Записывает в LocalWheelVelocity значение Setup().ReverseDirection ? -LocalWheelVelocity : LocalWheelVelocity
64   Объявляет — float GroundAngularVelocity = LocalWheelVelocity.X / Re;
65   Объявляет — float Delta = GroundAngularVelocity - AngularVelocity;
66   Записывает в TorqueFromGroundInteraction значение Delta * Setup().WheelInertia / DeltaTime
69   Записывает в SlipAngle значение FVehicleUtility::CalculateSlipAngle(LocalWheelVelocity.Y, LocalWheelVelocity.X)
71   Объявляет — float AppliedLinearDriveForce = DriveTorque / Re;
72   Объявляет — float AppliedLinearBrakeForce = FMath::Abs(BrakeTorque) / Re;
75   Записывает в AvailableGrip значение ForceIntoSurface * SurfaceFriction * Setup().FrictionMultiplier
77   Объявляет — float FinalLongitudinalForce = 0.f;
78   Объявляет — float FinalLateralForce = 0.f;
81   Объявляет — bool Braking = (BrakeTorque > FMath::Abs(DriveTorque));
82   Объявляет — bool WheelLocked = false;
85   Если (ForceIntoSurface > SMALL_NUMBER)
88     Если (Setup().ABSEnabled && Braking && FMath::Abs(AppliedLinearBrakeForce) > AvailableGrip)
90       Если ((Braking && Setup().ABSEnabled) || (!Braking && Setup().TractionControlEnabled))
92         Объявляет — float Sign = (AppliedLinearBrakeForce > 0.0f) ? 1.0f : -1.0f;
93         Записывает в AppliedLinearBrakeForce значение AvailableGrip * TractionControlAndABSScaling * Sign
98     Если (Setup().TractionControlEnabled && !Braking && FMath::Abs(AppliedLinearDriveForce) > AvailableGrip)
100       Объявляет — float Sign = (AppliedLinearDriveForce > 0.0f) ? 1.0f : -1.0f;
101       Записывает в AppliedLinearDriveForce значение AvailableGrip * TractionControlAndABSScaling * Sign
104     Если (Braking)
108       Объявляет — float ForceRequiredToBringToStop = MassPerWheel * K * (LocalWheelVelocity.X) / DeltaTime;
109       Записывает в FinalLongitudinalForce значение AppliedLinearBrakeForce
113       Записывает в FinalLongitudinalForce значение FMath::Clamp(FinalLongitudinalForce, -FMath::Abs(ForceRequiredToBringToStop), FMath::Abs(ForceRequiredToBringToStop))
116       Если (LocalWheelVelocity.X > 0.0f)
118         Записывает в FinalLongitudinalForce значение -FinalLongitudinalForce
122     Иначе
124       Записывает в FinalLongitudinalForce значение AppliedLinearDriveForce
127     Объявляет — float ForceRequiredToBringToStop = (MassPerWheel * K * LocalWheelVelocity.Y) / DeltaTime;
130     Если (Setup().LateralSlipGraph.IsEmpty())
132       Объявляет — float AngleLimit = FMath::DegreesToRadians(Setup().SlipAngleLimit);
133       Объявляет — float ClippedAngle = FMath::Clamp(SlipAngle, -AngleLimit, AngleLimit);
134       Записывает в FinalLateralForce значение FMath::Abs(SlipAngle) * Setup().CorneringStiffness
136     Иначе
138       Записывает в FinalLateralForce значение Setup().LateralSlipGraph.EvaluateY(FMath::RadiansToDegrees(SlipAngle)) * Setup().LateralSlipGraphMultiplier
141     Если (FinalLateralForce > FMath::Abs(ForceRequiredToBringToStop))
143       Записывает в FinalLateralForce значение FMath::Abs(ForceRequiredToBringToStop)
145     Если (LocalWheelVelocity.Y > 0.0f)
147       Записывает в FinalLateralForce значение -FinalLateralForce
150     Объявляет — float LengthSquared = FinalLongitudinalForce * FinalLongitudinalForce + FinalLateralForce * FinalLateralForce;
151     Объявляет — bool bClipping = false;
152     Если (LengthSquared > 0.05f)
154       Объявляет — float Length = FMath::Sqrt(LengthSquared);
156       Объявляет — float Clip = (AvailableGrip) / Length;
157       Если (Clip < 1.0f)
159         Если (Braking /*&& !bEngineBraking*/)
161           Записывает в WheelLocked значение true
164         Записывает в bClipping значение true
165         Обновляет FinalLongitudinalForce операцией *= с Clip
166         Обновляет FinalLateralForce операцией *= с Clip
169         Обновляет FinalLongitudinalForce операцией *= с Setup().SlipModifier
170         Обновляет FinalLateralForce операцией *= с Setup().SlipModifier
178   Если (Setup().Axis == EWheelAxis::X)
180     Записывает в ForceFromFriction.X значение FinalLongitudinalForce
181     Записывает в ForceFromFriction.Y значение FinalLateralForce
183   Иначе
185     Вызывает check(Setup().Axis == EWheelAxis::Y)
186     Записывает в ForceFromFriction.Y значение FinalLongitudinalForce
187     Записывает в ForceFromFriction.X значение FinalLateralForce
191   Объявляет — FVector AppliedWorldForce = -ForceFromFriction;
193   Если (Setup().ReverseDirection)
195     Записывает в ForceFromFriction значение -ForceFromFriction
198   Вызывает AddLocalForceAtPosition(SteeringRotator.RotateVector(ForceFromFriction), Setup().ForceOffset)
200   Если (bModularVehicle_ApplyWheelForceToGroundBody && GroundBody && GroundBody->IsDynamic())
202     Объявляет — const Chaos::FVec3 WorldCOM = Chaos::FParticleUtilitiesXR::GetCoMWorldPosition(GroundBody);
204     Объявляет — const FTransform VehicleTransform = Inputs.VehicleWorldTransform;
205     Объявляет — FTransform WheelRelativeTransform = GetParentRelativeTransform();
207     Записывает в AppliedWorldForce значение SteeringRotator.RotateVector(AppliedWorldForce)
208     Объявляет — Chaos::FVec3 WorldForce = WheelRelativeTransform.TransformVector(AppliedWorldForce);
209     Записывает в WorldForce значение VehicleTransform.TransformVector(WorldForce)
210     Обновляет WorldForce операцией *= с bModularVehicle_WheelForceToGroundBodyScaling
211     Объявляет — Chaos::FVec3 Arm = ImpactPoint - WorldCOM;
212     Объявляет — Chaos::FVec3 WorldTorque = Chaos::FVec3::CrossProduct(Arm, WorldForce);
214     Вызывает GroundBody->AddForce(WorldForce)
215     Вызывает GroundBody->AddTorque(WorldTorque)
224 Вызывает TransmitTorque(VehicleModuleSystem, DriveTorque, BrakeTorque)
226 Обновляет DriveTorque операцией -= с AvailableGrip
227 Если (DriveTorque < 0.0f)
229   Записывает в DriveTorque значение 0.0f
232 Обновляет DriveTorque операцией *= с TorqueScaling
234 Обновляет BrakingTorque операцией -= с AvailableGrip
235 Если (BrakingTorque < 0.0f)
237   Записывает в BrakingTorque значение 0.0f
240 Обновляет BrakingTorque операцией *= с TorqueScaling
242 Записывает в LoadTorque значение TorqueFromGroundInteraction
244 Вызывает IntegrateAngularVelocity(DeltaTime, Setup().WheelInertia, Setup().MaxRotationVel)
```

<a id="sym-1419667"></a>

## Chaos::FWheelSimModule::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 247 · function

```
void Chaos::FWheelSimModule::Animate()
```

AST · строки 247–261

```
249 Объявляет — float Direction = Setup().ReverseDirection ? -1.0f : 1.0f;
250 Объявляет — FQuat Rot = (Setup().Axis == Chaos::EWheelAxis::Y) ? FQuat(FVector(1, 0, 0), -GetAngularPosition() * Direction) : FQuat(FVector(0, 1, 0), GetAngularPosition() * Direction);
251 Объявляет — FQuat Steer = FQuat(FVector(0, 0, 1), FMath::DegreesToRadians(GetSteerAngleDegrees()));
253 Объявляет — float AngularPositionDegrees = -AngularPosition * 180.0f / PI;
254 Объявляет — float SteeringAngleDegrees = SteerAngleDegrees;
256 Записывает в AnimationData.AnimFlags значение EAnimationFlags::AnimateRotation
257 Записывает в AnimationData.AnimationRotOffset.Pitch значение AngularPositionDegrees
258 Записывает в AnimationData.AnimationRotOffset.Yaw значение SteeringAngleDegrees
259 Записывает в AnimationData.CombinedRotation значение (Steer * Rot)
```

<a id="sym-1419668"></a>

## Chaos::FWheelSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 263 · function

```
bool Chaos::FWheelSimModule::GetDebugString(FString & StringOut) const
```

AST · строки 263–269

```
265 Вызывает FTorqueSimModule::GetDebugString(StringOut)
266 Обновляет StringOut операцией += с FString::Format(TEXT("Drive {0}, Brake {1}, Load {2} RPM {3}  AngVel {4} LongitudinalForce {5}") , { DriveTorque, BrakingTorque, LoadTorque, GetRPM(), AngularVelocity, ForceFromFriction.X })
268 Возвращает true
```

<a id="sym-1419669"></a>

## Chaos::FWheelOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 272 · function

```
void Chaos::FWheelOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

AST · строки 272–293

```
274 Вызывает check(SimModule->IsSimType<class FWheelSimModule>())
276 Вызывает FSimOutputData::FillOutputState(SimModule)
278 Если (const FWheelSimModule* Sim = static_cast<const FWheelSimModule*>(SimModule))
280   Записывает в bTouchingGround значение Sim->bTouchingGround
281   Записывает в ForceIntoSurface значение Sim->ForceIntoSurface
282   Записывает в SlipAngle значение Sim->SlipAngle
283   Записывает в RPM значение Sim->GetRPM()
284   Записывает в AngularPositionDegrees значение -Sim->AngularPosition * 180.0f / PI
285   Записывает в SteeringAngleDegrees значение Sim->SteerAngleDegrees
287   Если (Sim->bPrevTouchingGround != Sim->bTouchingGround)
289     Вызывает WheelTouchEvents.Add(FWheelTouchChangeEvent(bTouchingGround))
290     Записывает в Sim->bPrevTouchingGround значение Sim->bTouchingGround
```

<a id="sym-1419670"></a>

## Chaos::FWheelOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 295 · function

```
void Chaos::FWheelOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

AST · строки 295–308

```
297 Вызывает FSimOutputData::Lerp(InCurrent, InNext, Alpha)
299 Объявляет — const FWheelOutputData& Current = static_cast<const FWheelOutputData&>(InCurrent);
300 Объявляет — const FWheelOutputData& Next = static_cast<const FWheelOutputData&>(InNext);
302 Записывает в bTouchingGround значение Current.bTouchingGround
303 Записывает в ForceIntoSurface значение FMath::Lerp(Current.ForceIntoSurface, Next.ForceIntoSurface, Alpha)
304 Записывает в SlipAngle значение FMath::Lerp(Current.SlipAngle, Next.SlipAngle, Alpha)
305 Записывает в RPM значение FMath::Lerp(Current.RPM, Next.RPM, Alpha)
307 Записывает в WheelTouchEvents значение Next.WheelTouchEvents
```

<a id="sym-1419671"></a>

## Chaos::FWheelOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SimModule/WheelModule.cpp, строка 311 · function

```
FString Chaos::FWheelOutputData::ToString()
```

AST · строки 311–315

```
313 Возвращает FString::Printf(TEXT("%s, bTouchingGround=%d, ForceIntoSurface=%3.3f, SlipAngle=%3.3f, RPM=%3.3f") , *DebugString, bTouchingGround, ForceIntoSurface, SlipAngle, RPM)
```

<a id="sym-1419672"></a>

## Chaos::FAckermannSim::CalculateAkermannAngle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SteeringSystem.cpp, строка 8 · function

```
void Chaos::FAckermannSim::CalculateAkermannAngle(float Input,float & OutSteerLeft,float & OutSteerRight)
```

AST · строки 8–15

```
10 Вызывает FSteeringUtility::CalculateAkermannAngle(true, Input * SteerInputScaling, C2, R1, R2, OutSteerLeft, LeftRodPt, LeftPivot)
11 Вызывает FSteeringUtility::CalculateAkermannAngle(false, Input * SteerInputScaling, C2, R1, R2, OutSteerRight, RightRodPt, RightPivot)
13 Обновляет OutSteerLeft операцией -= с RestAngle
14 Обновляет OutSteerRight операцией -= с RestAngle
```

<a id="sym-1419673"></a>

## Chaos::FAckermannSim::GetRightHingeLocations

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SteeringSystem.cpp, строка 17 · function

```
void Chaos::FAckermannSim::GetRightHingeLocations(FVector2D & OutC1,FVector2D & OutP,FVector2D & OutC2)
```

AST · строки 17–22

```
19 Записывает в OutC1 значение RightRodPt
20 Записывает в OutP значение RightPivot
21 Записывает в OutC2 значение C2
```

<a id="sym-1419674"></a>

## Chaos::FAckermannSim::GetLeftHingeLocations

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SteeringSystem.cpp, строка 24 · function

```
void Chaos::FAckermannSim::GetLeftHingeLocations(FVector2D & OutC1,FVector2D & OutP,FVector2D & OutC2)
```

AST · строки 24–32

```
26 Записывает в OutC1 значение LeftRodPt
27 Записывает в OutP значение LeftPivot
28 Записывает в OutC2 значение C2
29 Записывает в OutC1.X значение -OutC1.X
30 Записывает в OutP.X значение -OutP.X
31 Записывает в OutC2.X значение -OutC2.X
```

<a id="sym-1419675"></a>

## Chaos::FAckermannSim::FAckermannSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SteeringSystem.cpp, строка 34 · function

```
Chaos::FAckermannSim::FAckermannSim(const FSimpleSteeringConfig * SetupIn)
```

AST · строки 34–52

```
34 Инициализирует — : TVehicleSystem<FSimpleSteeringConfig>(SetupIn)
36 Объявляет — float TrackWidth = Setup().TrackWidth;
37 Объявляет — float WheelBase = Setup().WheelBase;
39 Объявляет — float Beta = FSteeringUtility::CalculateBetaDegrees(TrackWidth, WheelBase);
41 Вызывает FSteeringUtility::CalcJointPositions(TrackWidth, Beta, TrackWidth/8.f, C1, R1, C2, R2)
43 Вызывает FSteeringUtility::CalculateAkermannAngle(false, 0.0f, C2, R1, R2, RestAngle, LeftRodPt, RightPivot)
46 Записывает в SteerInputScaling значение 10.0f
48 Объявляет — float SteerLHS;
48 Объявляет — float SteerRHS;
49 Вызывает CalculateAkermannAngle(1.0f, SteerLHS, SteerRHS)
51 Записывает в MaxAckermanAngle значение FMath::Max(FMath::Abs(SteerLHS), FMath::Abs(SteerRHS))
```

<a id="sym-1419676"></a>

## Chaos::FSimpleSuspensionSim::GetSpringLength

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SuspensionSystem.cpp, строка 8 · function

```
float Chaos::FSimpleSuspensionSim::GetSpringLength()
```

AST · строки 8–41

```
10 Если (Setup().SuspensionSmoothing)
14   Объявляет — float NewValue = SpringDisplacement - Setup().MaxLength;
16   Если (AveragingNum < Setup().SuspensionSmoothing)
18     Операция — AveragingNum++
21   Записывает в AveragingLength[AveragingCount++] значение NewValue
23   Если (AveragingCount >= Setup().SuspensionSmoothing)
25     Записывает в AveragingCount значение 0
28   Объявляет — float Total = 0.0f;
29   Цикл — for (int i = 0; i < AveragingNum; i++)
31     Обновляет Total операцией += с AveragingLength[i]
33   Объявляет — float Average = Total / AveragingNum;
35   Возвращает Average
37 Иначе
39   Возвращает (SpringDisplacement - Setup().MaxLength)
```

<a id="sym-1419677"></a>

## Chaos::FSimpleSuspensionSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SuspensionSystem.cpp, строка 43 · function

```
void Chaos::FSimpleSuspensionSim::Simulate(float DeltaTime)
```

AST · строки 43–52

```
45 Объявляет — float Damping = (SpringDisplacement < LastDisplacement) ? Setup().CompressionDamping : Setup().ReboundDamping;
46 Объявляет — float SpringSpeed = (LastDisplacement - SpringDisplacement) / DeltaTime;
48 Объявляет — const float StiffnessForce = SpringDisplacement * Setup().SpringRate;
49 Объявляет — const float DampingForce = SpringSpeed * Damping;
50 Записывает в SuspensionForce значение StiffnessForce - DampingForce
51 Записывает в LastDisplacement значение SpringDisplacement
```

<a id="sym-1419678"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SuspensionUtility.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogVehicleUtility)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1419679"></a>

## FSuspensionUtility::ComputeSprungMasses

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SuspensionUtility.cpp, строка 7 · function

```
bool FSuspensionUtility::ComputeSprungMasses(const TArray<FVector> & MassSpringPositions,const float TotalMass,TArray<float> & OutSprungMasses)
```

AST · строки 7–236

```
24 Объявляет — const uint32 Count = MassSpringPositions.Num();
25 Вызывает OutSprungMasses.Init(0, Count)
28 Если (!ensureMsgf(Count > 0, TEXT("Must have at least one spring to compute sprung masses.")))
30   Возвращает false
33 Если (!ensureMsgf(TotalMass > SMALL_NUMBER, TEXT("Total mass must be greater than zero to compute sprung masses.")))
35   Возвращает false
39 Если (Count == 1)
41   Записывает в OutSprungMasses[0] значение TotalMass
42   Возвращает true
44 Иначе
44   Если (Count == 2)
68     Объявляет — const float AX = MassSpringPositions[0].X;
69     Объявляет — const float AY = MassSpringPositions[0].Y;
70     Объявляет — const float DiffX = MassSpringPositions[1].X - AX;
71     Объявляет — const float DiffY = MassSpringPositions[1].Y - AY;
74     Объявляет — const float DistSquared = (DiffX * DiffX) + (DiffY * DiffY);
75     Объявляет — const float Dist = FMath::Sqrt(DistSquared);
76     Если (Dist <= SMALL_NUMBER)
78       Записывает в OutSprungMasses[0] значение OutSprungMasses[1] = TotalMass * .5f
79       Возвращает true
83     Объявляет — const float DistInv = 1.f / Dist;
84     Объявляет — const float DirX = DiffX * DistInv;
85     Объявляет — const float DirY = DiffY * DistInv;
86     Объявляет — const float DirDotA = (DirX * AX) + (DirY * AY);
87     Записывает в OutSprungMasses[0] значение -TotalMass * DirDotA * DistInv
88     Записывает в OutSprungMasses[1] значение TotalMass - OutSprungMasses[0]
89     Если (ensureMsgf(OutSprungMasses[0] >= 0.f, TEXT("Spring configuration is invalid! Please make sure the center of mass is located between the springs.")) && ensureMsgf(OutSprungMasses[1] >= 0.f, TEXT("Spring configuration is invalid! Please make sure the center of mass is located between the springs.")))
92       Возвращает true
94     Возвращает false
162 Объявляет — const float CountN = (float)Count;
163 Объявляет — const float CountInverse = 1.f / CountN;
164 Объявляет — const float AverageMass = TotalMass * CountInverse;
165 Объявляет — float SumX = 0.f;
166 Объявляет — float SumY = 0.f;
167 Объявляет — float XDotX = 0.f;
168 Объявляет — float YDotY = 0.f;
169 Объявляет — float XDotY = 0.f;
170 Объявляет — float B0 = 0.f;
171 Объявляет — float B1 = 0.f;
172 Объявляет — float B2 = 0.f;
173 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
175   Объявляет — const float X = MassSpringPositions[Index].X;
176   Объявляет — const float Y = MassSpringPositions[Index].Y;
177   Обновляет SumX операцией += с X
178   Обновляет SumY операцией += с Y
179   Обновляет XDotX операцией += с X * X
180   Обновляет YDotY операцией += с Y * Y
181   Обновляет XDotY операцией += с X * Y
185 Объявляет — const float DetLL = (XDotX * YDotY * Count) + (2.f * XDotY * SumX * SumY) - (YDotY * SumX * SumX) - (XDotX * SumY * SumY) - (XDotY * Count);
193 Если (!(DetLL > SMALL_NUMBER || DetLL < -SMALL_NUMBER))
195   Вызывает UE_LOGF(LogVehicleUtility, Warning, "Spring configuration is invalid! Please make sure no two springs are at the same location.")
196   Возвращает false
200 Объявляет — const float DetLLInv = 1.f / DetLL;
201 Объявляет — const float InvLL00 = ((Count * YDotY) - (SumY * SumY)) * DetLLInv;
202 Объявляет — const float InvLL01 = ((SumX * SumY) - (Count * XDotY)) * DetLLInv;
203 Объявляет — const float InvLL02 = ((SumY * XDotY) - (SumX * YDotY)) * DetLLInv;
204 Объявляет — const float InvLL10 = InvLL01;
205 Объявляет — const float InvLL11 = ((Count * XDotX) - (SumX * SumX)) * DetLLInv;
206 Объявляет — const float InvLL12 = ((SumX * XDotY) - (SumY * XDotX)) * DetLLInv;
207 Объявляет — const float InvLL20 = InvLL02;
208 Объявляет — const float InvLL21 = InvLL12;
209 Объявляет — const float InvLL22 = ((XDotX * YDotY) - (XDotY * XDotY)) * DetLLInv;
212 Объявляет — const float LambdaB0 = 2.f * AverageMass * SumX;
213 Объявляет — const float LambdaB1 = 2.f * AverageMass * SumY;
214 Объявляет — const float LambdaB2 = (2.f * AverageMass * CountN) - (2.f * TotalMass);
215 Объявляет — const float Lambda0 = (InvLL00 * LambdaB0) + (InvLL01 * LambdaB1) + (InvLL02 * LambdaB2);
216 Объявляет — const float Lambda1 = (InvLL10 * LambdaB0) + (InvLL11 * LambdaB1) + (InvLL12 * LambdaB2);
217 Объявляет — const float Lambda2 = (InvLL20 * LambdaB0) + (InvLL21 * LambdaB1) + (InvLL22 * LambdaB2);
220 Цикл — for (uint32 Index = 0; Index < Count; ++Index)
222   Объявляет — const float X = MassSpringPositions[Index].X;
223   Объявляет — const float Y = MassSpringPositions[Index].Y;
224   Объявляет — const float LLambda = (X * Lambda0) + (Y * Lambda1) + Lambda2;
225   Записывает в OutSprungMasses[Index] значение AverageMass - (0.5f * LLambda)
226   Если (OutSprungMasses[Index] < 0.f)
230     Вызывает UE_LOGF(LogVehicleUtility, Warning, "Spring configuration is invalid! Please make sure the center of mass is located inside the area covered by the springs.")
231     Возвращает false
235 Возвращает true
```

<a id="sym-1419680"></a>

## FSuspensionUtility::ComputeSprungMasses

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/SuspensionUtility.cpp, строка 238 · function

```
bool FSuspensionUtility::ComputeSprungMasses(const TArray<FVector> & LocalSpringPositions,const FVector & LocalCenterOfMass,const float TotalMass,TArray<float> & OutSprungMasses)
```

AST · строки 238–251

```
241 Объявляет — const int32 SpringCount = LocalSpringPositions.Num();
242 Объявляет — TArray<FVector> MassSpringPositions;
243 Вызывает MassSpringPositions.SetNum(SpringCount)
244 Цикл — for (int32 Index = 0; Index < SpringCount; ++Index)
246   Записывает в MassSpringPositions[Index] значение LocalSpringPositions[Index] - LocalCenterOfMass
250 Возвращает ComputeSprungMasses(MassSpringPositions, TotalMass, OutSprungMasses)
```

<a id="sym-1419681"></a>

## Chaos::FSimpleThrustSim::FSimpleThrustSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ThrustSystem.cpp, строка 12 · function

```
Chaos::FSimpleThrustSim::FSimpleThrustSim(const FSimpleThrustConfig * SetupIn)
```

AST · строки 12–23

```
12 Инициализирует — : TVehicleSystem<FSimpleThrustConfig>(SetupIn) , ThrottlePosition(0.f) , ThrustForce(FVector::ZeroVector) , ThrustDirection(FVector::ZeroVector) , ThrusterStarted(false) , WorldVelocity(FVector::ZeroVector) , Pitch(0.f) , Roll(0.f) , Yaw(0.f)
21 Пустое тело функции.
```

<a id="sym-1419682"></a>

## Chaos::FSimpleThrustSim::GetThrustLocation

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ThrustSystem.cpp, строка 25 · function

```
const FVector Chaos::FSimpleThrustSim::GetThrustLocation() const
```

AST · строки 25–35

```
27 Объявляет — FVector Location = Setup().Offset;
34 Возвращает Location
```

<a id="sym-1419683"></a>

## Chaos::FSimpleThrustSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/ThrustSystem.cpp, строка 37 · function

```
void Chaos::FSimpleThrustSim::Simulate(float DeltaTime)
```

AST · строки 37–47

```
39 Записывает в ThrustDirection значение Setup().Axis
46 Записывает в ThrustForce значение ThrustDirection * (ThrottlePosition * Setup().MaxThrustForce)
```

<a id="sym-1419684"></a>

## Chaos::FSimpleTransmissionSim::FSimpleTransmissionSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionSystem.cpp, строка 11 · function

```
Chaos::FSimpleTransmissionSim::FSimpleTransmissionSim(const FSimpleTransmissionConfig * SetupIn)
```

AST · строки 11–19

```
11 Инициализирует — : TVehicleSystem<FSimpleTransmissionConfig>(SetupIn) , CurrentGear(0) , TargetGear(0) , CurrentGearChangeTime(0.f) , EngineRPM(0) , AllowedToChangeGear(true)
17 Пустое тело функции.
```

<a id="sym-1419685"></a>

## Chaos::FSimpleTransmissionSim::SetGear

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionSystem.cpp, строка 21 · function

```
void Chaos::FSimpleTransmissionSim::SetGear(int32 InGear,bool Immediate)
```

AST · строки 21–39

```
23 Вызывает CorrectGearInputRange(InGear)
25 Записывает в TargetGear значение InGear
27 Если (TargetGear != CurrentGear)
29   Если (Immediate || Setup().GearChangeTime == 0.f)
31     Записывает в CurrentGear значение TargetGear
33   Иначе
35     Записывает в CurrentGear значение 0
36     Записывает в CurrentGearChangeTime значение Setup().GearChangeTime
```

<a id="sym-1419686"></a>

## Chaos::FSimpleTransmissionSim::GetGearRatio

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionSystem.cpp, строка 41 · function

```
float Chaos::FSimpleTransmissionSim::GetGearRatio(int32 InGear)
```

AST · строки 41–57

```
43 Вызывает CorrectGearInputRange(InGear)
45 Если (InGear > 0)
47   Возвращает Setup().ForwardRatios[InGear - 1] * Setup().FinalDriveRatio
49 Иначе
49   Если (InGear < 0)
51     Возвращает -Setup().ReverseRatios[FMath::Abs(InGear) - 1] * Setup().FinalDriveRatio
53   Иначе
55     Возвращает 0.f
```

<a id="sym-1419687"></a>

## Chaos::FSimpleTransmissionSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionSystem.cpp, строка 59 · function

```
void Chaos::FSimpleTransmissionSim::Simulate(float DeltaTime)
```

AST · строки 59–100

```
61 Если (Setup().TransmissionType == ETransmissionType::Automatic)
64   Если (!IsCurrentlyChangingGear() && AllowedToChangeGear)
66     Если (EngineRPM >= Setup().ChangeUpRPM)
68       Если (CurrentGear > 0)
70         Вызывает ChangeUp()
72       Иначе
74         Вызывает ChangeDown()
77     Иначе
77       Если (EngineRPM <= Setup().ChangeDownRPM && FMath::Abs(CurrentGear) > 1)
79         Если (CurrentGear > 0)
81           Вызывает ChangeDown()
83         Иначе
85           Вызывает ChangeUp()
91 Если (CurrentGear != TargetGear)
93   Обновляет CurrentGearChangeTime операцией -= с DeltaTime
94   Если (CurrentGearChangeTime <= 0.f)
96     Записывает в CurrentGearChangeTime значение 0.f
97     Записывает в CurrentGear значение TargetGear
```

<a id="sym-1419688"></a>

## Chaos::FTransmissionUtility::IsWheelPowered

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionUtility.cpp, строка 8 · function

```
bool Chaos::FTransmissionUtility::IsWheelPowered(const EDifferentialType DifferentialType,const FSimpleWheelConfig::EAxleType AxleType,const bool EngineEnabled)
```

AST · строки 8–34

```
10 Объявляет — bool IsWheelPowered = false;
12 Если ((DifferentialType == EDifferentialType::UndefinedDrive) || (AxleType == FSimpleWheelConfig::UndefinedAxle))
14   Записывает в IsWheelPowered значение EngineEnabled
16 Иначе
16   Если (DifferentialType == EDifferentialType::AllWheelDrive)
18     Записывает в IsWheelPowered значение true
20   Иначе
20     Если (DifferentialType == EDifferentialType::FrontWheelDrive)
22       Записывает в IsWheelPowered значение (AxleType == FSimpleWheelConfig::EAxleType::Front)
24     Иначе
24       Если (DifferentialType == EDifferentialType::RearWheelDrive)
26         Записывает в IsWheelPowered значение (AxleType == FSimpleWheelConfig::EAxleType::Rear)
28       Иначе
30         Записывает в IsWheelPowered значение EngineEnabled
33 Возвращает IsWheelPowered
```

<a id="sym-1419689"></a>

## Chaos::FTransmissionUtility::GetNumWheelsOnAxle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionUtility.cpp, строка 36 · function

```
int Chaos::FTransmissionUtility::GetNumWheelsOnAxle(FSimpleWheelConfig::EAxleType AxleType,const TArray<FSimpleWheelSim> & Wheels)
```

AST · строки 36–50

```
38 Объявляет — int Count = 0;
40 Цикл — for (int WheelIdx = 0; WheelIdx < Wheels.Num(); WheelIdx++)
42   Объявляет — const FSimpleWheelSim& PWheel = Wheels[WheelIdx];
43   Если (PWheel.Setup().AxleType == AxleType)
45     Операция — Count++
49 Возвращает Count
```

<a id="sym-1419690"></a>

## Chaos::FTransmissionUtility::GetNumDrivenWheels

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionUtility.cpp, строка 52 · function

```
int Chaos::FTransmissionUtility::GetNumDrivenWheels(const TArray<FSimpleWheelSim> & Wheels)
```

AST · строки 52–66

```
54 Объявляет — int Count = 0;
56 Цикл — for (int WheelIdx = 0; WheelIdx < Wheels.Num(); WheelIdx++)
58   Объявляет — const FSimpleWheelSim& PWheel = Wheels[WheelIdx];
59   Если (PWheel.EngineEnabled)
61     Операция — Count++
65 Возвращает Count
```

<a id="sym-1419691"></a>

## Chaos::FTransmissionUtility::GetTorqueRatioForWheel

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/TransmissionUtility.cpp, строка 68 · function

```
float Chaos::FTransmissionUtility::GetTorqueRatioForWheel(const FSimpleDifferentialSim & PDifferential,const int WheelIndex,const TArray<FSimpleWheelSim> & Wheels)
```

AST · строки 68–123

```
70 Объявляет — float TorqueRatio = 0;
72 Объявляет — const FSimpleWheelSim& PWheel = Wheels[WheelIndex];
73 Объявляет — const EDifferentialType DifferentialType = PDifferential.Setup().DifferentialType;
76 Если ((DifferentialType == EDifferentialType::UndefinedDrive) || (PWheel.Setup().AxleType == FSimpleWheelConfig::EAxleType::UndefinedAxle))
78   Если (PWheel.EngineEnabled)
80     Записывает в TorqueRatio значение 1.f / FTransmissionUtility::GetNumDrivenWheels(Wheels)
82   Иначе
84     Записывает в TorqueRatio значение 0.f
87 Иначе
87   Если (DifferentialType == EDifferentialType::AllWheelDrive)
89     Если (Wheels.Num() > 0)
91       Объявляет — float SplitTorque = 1.0f;
93       Если (PWheel.Setup().AxleType == FSimpleWheelConfig::EAxleType::Front)
95         Записывает в SplitTorque значение (1.0f - PDifferential.FrontRearSplit)
97       Иначе
99         Записывает в SplitTorque значение PDifferential.FrontRearSplit
102       Объявляет — int NumWheelsOnAxle = FTransmissionUtility::GetNumWheelsOnAxle(PWheel.Setup().AxleType, Wheels);
104       Записывает в TorqueRatio значение SplitTorque / (float)NumWheelsOnAxle
106     Иначе
108       Записывает в TorqueRatio значение 0
111   Иначе
111     Если (DifferentialType == EDifferentialType::FrontWheelDrive && PWheel.Setup().AxleType == FSimpleWheelConfig::EAxleType::Front)
114       Записывает в TorqueRatio значение 1.0f / FTransmissionUtility::GetNumWheelsOnAxle(FSimpleWheelConfig::EAxleType::Front, Wheels)
116     Иначе
116       Если (DifferentialType == EDifferentialType::RearWheelDrive && PWheel.Setup().AxleType == FSimpleWheelConfig::EAxleType::Rear)
119         Записывает в TorqueRatio значение 1.0f / FTransmissionUtility::GetNumWheelsOnAxle(FSimpleWheelConfig::EAxleType::Rear, Wheels)
122 Возвращает TorqueRatio
```

<a id="sym-1419692"></a>

## Chaos::FTimeAndDistanceMeasure::FTimeAndDistanceMeasure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 12 · function

```
Chaos::FTimeAndDistanceMeasure::FTimeAndDistanceMeasure(const FString & DescriptionIn,float InitialVelocityIn,float TargetVelocityIn,float TargetDistanceIn)
```

AST · строки 12–19

```
14 Записывает в Description значение DescriptionIn
15 Записывает в InitialVelocityMPH значение InitialVelocityIn
16 Записывает в FinalTargetVelocityMPH значение TargetVelocityIn
17 Записывает в FinalTargetDistanceMiles значение TargetDistanceIn
18 Вызывает Reset()
```

<a id="sym-1419693"></a>

## Chaos::FTimeAndDistanceMeasure::Reset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 21 · function

```
void Chaos::FTimeAndDistanceMeasure::Reset()
```

AST · строки 21–29

```
23 Записывает в PreStartConditionsMet значение false
24 Записывает в StartConditionsMet значение false
25 Записывает в MeasurementComplete значение false
26 Записывает в VelocityResultMPH значение 0.f
27 Записывает в DistanceResultMiles значение 0.f
28 Записывает в TimeResultSeconds значение 0.f
```

<a id="sym-1419694"></a>

## Chaos::FTimeAndDistanceMeasure::Update

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 31 · function

```
void Chaos::FTimeAndDistanceMeasure::Update(float DeltaTime,const FVector & CurrentLocation,float CurrentVelocity)
```

AST · строки 31–118

```
33 Если (MeasurementComplete)
35   Завершает вызов без значения
38 Объявляет — float CurrentVelocityMPH = CmSToMPH(CurrentVelocity);
39 Объявляет — float Tolerance = 0.1f;
41 Если (!PreStartConditionsMet)
43   Если (FinalTargetDistanceMiles || FinalTargetVelocityMPH > InitialVelocityMPH)
45     Если (CurrentVelocityMPH < (InitialVelocityMPH + Tolerance))
47       Записывает в PreStartConditionsMet значение true
50   Иначе
52     Если (CurrentVelocityMPH >= InitialVelocityMPH)
54       Записывает в PreStartConditionsMet значение true
58   Завершает вызов без значения
61 Если (!StartConditionsMet)
63   Если (FinalTargetDistanceMiles || FinalTargetVelocityMPH > InitialVelocityMPH)
65     Если (CurrentVelocityMPH >= (InitialVelocityMPH + Tolerance))
67       Записывает в StartConditionsMet значение true
68       Записывает в InitialTime значение FPlatformTime::Seconds()
69       Записывает в InitialLocation значение CurrentLocation
72   Иначе
74     Если (CurrentVelocityMPH < InitialVelocityMPH)
76       Записывает в StartConditionsMet значение true
77       Записывает в InitialTime значение FPlatformTime::Seconds()
78       Записывает в InitialLocation значение CurrentLocation
82   Завершает вызов без значения
85 Если (FinalTargetDistanceMiles)
88   Объявляет — float DistanceTravelledMiles = CmToMiles((CurrentLocation - InitialLocation).Size());
89   Если (DistanceTravelledMiles > FinalTargetDistanceMiles)
91     Записывает в MeasurementComplete значение true
94 Иначе
94   Если (FinalTargetVelocityMPH > InitialVelocityMPH)
97     Если (CurrentVelocityMPH >= FinalTargetVelocityMPH)
99       Записывает в MeasurementComplete значение true
102   Иначе
105     Если (CurrentVelocityMPH <= FinalTargetVelocityMPH)
107       Записывает в MeasurementComplete значение true
112 Если (MeasurementComplete)
114   Записывает в VelocityResultMPH значение CurrentVelocityMPH
115   Записывает в DistanceResultMiles значение CmToMiles((CurrentLocation - InitialLocation).Size())
116   Записывает в TimeResultSeconds значение (float)(FPlatformTime::Seconds() - InitialTime)
```

<a id="sym-1419695"></a>

## Chaos::FTimeAndDistanceMeasure::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 120 · function

```
FString Chaos::FTimeAndDistanceMeasure::ToString() const
```

AST · строки 120–124

```
122 Возвращает FString::Printf(TEXT("%s   Time: %1.2f Sec,   Dist: %1.3f Miles,   Speed: %3.1f MPH") , *Description, TimeResultSeconds, DistanceResultMiles, VelocityResultMPH)
```

<a id="sym-1419696"></a>

## Chaos::FPerformanceMeasure::FPerformanceMeasure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 126 · function

```
Chaos::FPerformanceMeasure::FPerformanceMeasure()
```

AST · строки 126–142

```
126 Инициализирует — : IsEnabledThisFrame(false)
128 Объявляет — FTimeAndDistanceMeasure ZeroToThirtyMPH("0 to 30 MPH", 0.f, 30.f, 0.f);
129 Вызывает PerformanceMeasure.Add(ZeroToThirtyMPH)
131 Объявляет — FTimeAndDistanceMeasure ZeroToSixtyMPH("0 to 60 MPH", 0.f, 60.f, 0.f);
132 Вызывает PerformanceMeasure.Add(ZeroToSixtyMPH)
134 Объявляет — FTimeAndDistanceMeasure QuarterMile("Quarter Mile Drag", 0.f, 0.f, 0.25f);
135 Вызывает PerformanceMeasure.Add(QuarterMile)
137 Объявляет — FTimeAndDistanceMeasure ThirtyToZeroMPH("30 to 0 MPH", 30.f, 0.f, 0.f);
138 Вызывает PerformanceMeasure.Add(ThirtyToZeroMPH)
140 Объявляет — FTimeAndDistanceMeasure SixtyToZeroMPH("60 to 0 MPH", 60.f, 0.f, 0.f);
141 Вызывает PerformanceMeasure.Add(SixtyToZeroMPH)
```

<a id="sym-1419697"></a>

## Chaos::FVehicleUtility::TurnRadiusFromThreePoints

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 144 · function

```
float Chaos::FVehicleUtility::TurnRadiusFromThreePoints(const FVector & PtA,const FVector & PtB,const FVector & PtC)
```

AST · строки 144–167

```
146 Объявляет — float Radius = 0.f;
148 Объявляет — FVector VecA = (PtB - PtA);
149 Объявляет — FVector VecB = (PtC - PtB);
150 Объявляет — FVector VecC = (PtA - PtC);
152 Объявляет — float CosAlpha = VecB.CosineAngle2D(VecC);
153 Объявляет — float Alpha = FMath::Acos(CosAlpha);
155 Объявляет — float A = VecA.Size();
156 Объявляет — float B = VecB.Size();
157 Объявляет — float C = VecC.Size();
159 Объявляет — float K = 0.5f * B * C * FMath::Sin(Alpha);
161 Если (K > SMALL_NUMBER)
163   Записывает в Radius значение (A * B * C) / (4.0f * K)
166 Возвращает Radius
```

<a id="sym-1419698"></a>

## Chaos::FGraph::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 169 · function

```
void Chaos::FGraph::Add(const FVec2 & Value)
```

AST · строки 169–189

```
171 Вызывает Graph.Add(Value)
173 Если (Value.X < BoundsX.X)
175   Записывает в BoundsX.X значение Value.X
177 Если (Value.X > BoundsX.Y)
179   Записывает в BoundsX.Y значение Value.X
181 Если (Value.X < BoundsY.X)
183   Записывает в BoundsY.X значение Value.X
185 Если (Value.X > BoundsY.Y)
187   Записывает в BoundsY.Y значение Value.X
```

<a id="sym-1419699"></a>

## Chaos::FGraph::EvaluateY

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/VehicleUtility.cpp, строка 191 · function

```
float Chaos::FGraph::EvaluateY(float InX) const
```

AST · строки 191–223

```
193 Объявляет — float Result = 0.0f;
195 Если (!Graph.IsEmpty())
197   Объявляет — float RangeX = BoundsX.Y - BoundsX.X;
198   Объявляет — float Step = (RangeX) / (Graph.Num() - 1);
199   Объявляет — float Start = (InX - BoundsX.X) / Step;
201   Если (InX <= BoundsX.X || Start < 0.f)
203     Возвращает Graph[0].Y
205   Иначе
205     Если (InX >= BoundsX.Y)
207       Возвращает Graph[Graph.Num() - 1].Y
210   Объявляет — int StartIndex = (int)Start;
212   Если (StartIndex >= Graph.Num() - 1)
214     Возвращает Graph[Graph.Num() - 1].Y
217   Объявляет — float NormalisedRamp = (InX - Graph[StartIndex].X) / Step;
219   Записывает в Result значение Graph[StartIndex].Y * (1.f - NormalisedRamp) + Graph[StartIndex + 1].Y * NormalisedRamp
222 Возвращает Result
```

<a id="sym-1419700"></a>

## Chaos::FSimpleWheelSim::FSimpleWheelSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/WheelSystem.cpp, строка 11 · function

```
Chaos::FSimpleWheelSim::FSimpleWheelSim(const FSimpleWheelConfig * SetupIn)
```

AST · строки 11–52

```
11 Инициализирует — : TVehicleSystem<FSimpleWheelConfig>(SetupIn) , BrakeEnabled(SetupIn->BrakeEnabled) , HandbrakeEnabled(SetupIn->HandbrakeEnabled) , SteeringEnabled(SetupIn->SteeringEnabled) , EngineEnabled(SetupIn->EngineEnabled) , TractionControlEnabled(SetupIn->TractionControlEnabled) , ABSEnabled(SetupIn->ABSEnabled) , FrictionMultiplier(SetupIn->FrictionMultiplier) , LateralSlipGraphMultiplier(SetupIn->LateralSlipGraphMultiplier) , CorneringStiffness(SetupIn->CorneringStiffness) , MaxSteeringAngle(SetupIn->MaxSteeringAngle) , MaxBrakeTorque(SetupIn->MaxBrakeTorque) , HandbrakeTorque(SetupIn->HandbrakeTorque) , ExternalTorqueCombineMethod(SetupIn->ExternalTorqueCombineMethod) , Re(SetupIn->WheelRadius) , Omega(0.f) , Sx(0.f) , Inertia(0.5f * SetupIn->WheelMass * SetupIn->WheelRadius * SetupIn->WheelRadius) , DriveTorque(0.f) , BrakeTorque(0.f) , ForceIntoSurface(0.f) , GroundVelocityVector(FVector::ZeroVector) , AngularPosition(0.f) , SteeringAngle(0.f) , SurfaceFriction(1.f) , ExternalDriveTorque(0.0f) , ExternalBrakeTorque(0.0f) , ForceFromFriction(FVector::ZeroVector) , MassPerWheel(250.f) , SlipVelocity(0.f) , SlipAngle(0.f) , bInContact(false) , WheelIndex(0) , bEngineBraking(false) , Spin(0.f) , AvailableGrip(0.f) , InputForces(FVector::ZeroVector) , bClipping(false) , bABSActivated(false)
50 Пустое тело функции.
```

<a id="sym-1419701"></a>

## Chaos::FSimpleWheelSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/WheelSystem.cpp, строка 54 · function

```
void Chaos::FSimpleWheelSim::Simulate(float DeltaTime)
```

AST · строки 54–247

```
56 Объявляет — float K = 0.4f;
57 Объявляет — float TractionControlAndABSScaling = 0.98f;
60 Записывает в SlipAngle значение FVehicleUtility::CalculateSlipAngle(GroundVelocityVector.Y, GroundVelocityVector.X)
62 Если (ExternalTorqueCombineMethod == FSimpleWheelConfig::EExternalTorqueCombineMethod::Override)
65   Записывает в DriveTorque значение ExternalDriveTorque
66   Записывает в BrakeTorque значение ExternalBrakeTorque
68 Иначе
68   Если (ExternalTorqueCombineMethod == FSimpleWheelConfig::EExternalTorqueCombineMethod::Additive)
71     Обновляет DriveTorque операцией += с ExternalDriveTorque
72     Обновляет BrakeTorque операцией += с ExternalBrakeTorque
73     Записывает в ExternalDriveTorque значение 0.0f
74     Записывает в ExternalBrakeTorque значение 0.0f
80 Записывает в AppliedLinearDriveForce значение DriveTorque / Re
81 Записывает в AppliedLinearBrakeForce значение BrakeTorque / Re
84 Записывает в AvailableGrip значение ForceIntoSurface * SurfaceFriction * FrictionMultiplier
86 Объявляет — float FinalLongitudinalForce = 0.f;
87 Объявляет — float ExcessTorque = 0.0f;
88 Объявляет — float FinalLateralForce = 0.f;
89 Объявляет — float ABSGripThresholdSpeed = 5.0f;
92 Объявляет — bool Braking = BrakeTorque > FMath::Abs(DriveTorque);
93 Объявляет — bool WheelLocked = false;
94 Объявляет — float SlipOmega = 0.0f;
95 Записывает в bABSActivated значение 0.0f
98 Если (ForceIntoSurface > SMALL_NUMBER)
101   Если (ABSEnabled && Braking && FMath::Abs(AppliedLinearBrakeForce) > AvailableGrip)
103     Если ((Braking && ABSEnabled) || (!Braking && TractionControlEnabled))
105       Объявляет — float Sign = (AppliedLinearBrakeForce > 0.0f) ? 1.0f : -1.0f;
106       Записывает в AppliedLinearBrakeForce значение AvailableGrip * TractionControlAndABSScaling * Sign
107       Если (FMath::Abs(GroundVelocityVector.X) > ABSGripThresholdSpeed)
109         Записывает в bABSActivated значение true
114   Если (FMath::Abs(AppliedLinearDriveForce) > AvailableGrip)
116     Объявляет — float SignTorque = AppliedLinearDriveForce < 0.0f ? -1.0f : 1.0f;
117     Записывает в ExcessTorque значение (FMath::Abs(AppliedLinearDriveForce) - AvailableGrip) * Re * SignTorque
120     Если (TractionControlEnabled && !Braking)
122       Объявляет — float Sign = (AppliedLinearDriveForce > 0.0f) ? 1.0f : -1.0f;
123       Записывает в AppliedLinearDriveForce значение AvailableGrip * TractionControlAndABSScaling * Sign
127   Если (Braking)
131     Объявляет — float ForceRequiredToBringToStop = MassPerWheel * K * (GroundVelocityVector.X) / DeltaTime;
132     Записывает в FinalLongitudinalForce значение AppliedLinearBrakeForce
136     Записывает в FinalLongitudinalForce значение FMath::Clamp(FinalLongitudinalForce, -FMath::Abs(ForceRequiredToBringToStop), FMath::Abs(ForceRequiredToBringToStop))
139     Если (GroundVelocityVector.X > 0.0f)
141       Записывает в FinalLongitudinalForce значение -FinalLongitudinalForce
145   Иначе
147     Записывает в FinalLongitudinalForce значение AppliedLinearDriveForce
150   Объявляет — float ForceRequiredToBringToStop = -(MassPerWheel * K * GroundVelocityVector.Y) / DeltaTime;
153   Если (Setup().LateralSlipGraph.IsEmpty())
155     Объявляет — float AngleLimit = FMath::DegreesToRadians(8.0f);
156     Объявляет — float ClippedAngle = FMath::Clamp(SlipAngle, -AngleLimit, AngleLimit);
157     Записывает в FinalLateralForce значение FMath::Abs(SlipAngle) * CorneringStiffness
159   Иначе
161     Записывает в FinalLateralForce значение Setup().LateralSlipGraph.EvaluateY(FMath::RadiansToDegrees(SlipAngle)) * LateralSlipGraphMultiplier
164   Если (FinalLateralForce > FMath::Abs(ForceRequiredToBringToStop))
166     Записывает в FinalLateralForce значение FMath::Abs(ForceRequiredToBringToStop)
168   Если (GroundVelocityVector.Y > 0.0f)
170     Записывает в FinalLateralForce значение -FinalLateralForce
174   Записывает в InputForces.X значение FinalLongitudinalForce
175   Записывает в InputForces.Y значение FinalLateralForce
177   Объявляет — float LengthSquared = FinalLongitudinalForce * FinalLongitudinalForce + FinalLateralForce * FinalLateralForce;
178   Записывает в bClipping значение false
179   Если (LengthSquared > 0.05f)
181     Объявляет — float Length = FMath::Sqrt(LengthSquared);
183     Объявляет — float Clip = (AvailableGrip) / Length;
184     Если (Clip < 1.0f)
186       Если (Braking && !bEngineBraking)
188         Записывает в WheelLocked значение true
191       Записывает в bClipping значение true
192       Обновляет FinalLongitudinalForce операцией *= с Clip
193       Обновляет FinalLateralForce операцией *= с Clip
195       Обновляет FinalLongitudinalForce операцией *= с Setup().SideSlipModifier
196       Обновляет FinalLateralForce операцией *= с Setup().SideSlipModifier
200 Иначе
203   Если (FMath::Abs(Omega) < Setup().MaxSpinRotation)
205     Записывает в ExcessTorque значение DriveTorque
209 Записывает в SlipOmega значение ExcessTorque / Inertia * DeltaTime
210 Записывает в SlipOmega значение FMath::Clamp(SlipOmega, -Setup().MaxSpinRotation, Setup().MaxSpinRotation)
212 Если (WheelLocked)
214   Обновляет Omega операцией *= с 0.9f
216 Иначе
218   Если (bInContact)
220     Объявляет — float GroundOmega = GroundVelocityVector.X / FMath::Max(Re, KINDA_SMALL_NUMBER);
221     Обновляет Omega операцией += с ((GroundOmega - Omega + SlipOmega))
223   Иначе
225     Обновляет Omega операцией += с SlipOmega
230 Обновляет AngularPosition операцией += с Omega * DeltaTime
233 Объявляет — float IntegerPart = 0.f;
234 Записывает в AngularPosition значение FMath::Modf(AngularPosition / TWO_PI, &IntegerPart) * TWO_PI
236 Если (!bInContact)
238   Записывает в ForceFromFriction значение FVector::ZeroVector
240 Иначе
242   Записывает в ForceFromFriction.X значение FinalLongitudinalForce
243   Записывает в ForceFromFriction.Y значение FinalLateralForce
246 Завершает вызов без значения
```

<a id="sym-1419702"></a>

## Chaos::FAxleSim::FAxleSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Private/WheelSystem.cpp, строка 251 · function

```
Chaos::FAxleSim::FAxleSim()
```

AST · строки 251–253

```
251 Инициализирует — : TVehicleSystem<FAxleConfig>(&Setup)
252 Пустое тело функции.
```

<a id="sym-1419703"></a>

## Chaos::FSimpleAerodynamicsConfig::FSimpleAerodynamicsConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 24 · function

```
Chaos::FSimpleAerodynamicsConfig::FSimpleAerodynamicsConfig()
```

AST · строки 24–30

```
25 Инициализирует — : AreaMetresSquared(2.0f) , DragCoefficient(0.1f) , DownforceCoefficient(0.1f)
28 Пустое тело функции.
```

<a id="sym-1419704"></a>

## Chaos::FSimpleAerodynamicsSim::FSimpleAerodynamicsSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 43 · prototype

```
Chaos::FSimpleAerodynamicsSim::FSimpleAerodynamicsSim(const FSimpleAerodynamicsConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419485)

<a id="sym-1419705"></a>

## Chaos::FSimpleAerodynamicsSim::SetDensityOfMedium

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 46 · function

```
void Chaos::FSimpleAerodynamicsSim::SetDensityOfMedium(float DensityIn)
```

Выполняет присваивание DensityOfMedium из DensityIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в DensityOfMedium значение DensityIn
```

<a id="sym-1419706"></a>

## Chaos::FSimpleAerodynamicsSim::SetDragCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 51 · function

```
void Chaos::FSimpleAerodynamicsSim::SetDragCoefficient(float InCoeffient)
```

AST · строки 51–55

```
53 Записывает в DragCoefficient значение InCoeffient
54 Записывает в EffectiveDragConstant значение 0.5f * Setup().AreaMetresSquared * DragCoefficient
```

<a id="sym-1419707"></a>

## Chaos::FSimpleAerodynamicsSim::SetDownforceCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 57 · function

```
void Chaos::FSimpleAerodynamicsSim::SetDownforceCoefficient(float InCoeffient)
```

AST · строки 57–61

```
59 Записывает в DownforceCoefficient значение InCoeffient
60 Записывает в EffectiveLiftConstant значение 0.5f * Setup().AreaMetresSquared * DownforceCoefficient
```

<a id="sym-1419708"></a>

## Chaos::FSimpleAerodynamicsSim::GetDragForceFromVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 64 · function

```
float Chaos::FSimpleAerodynamicsSim::GetDragForceFromVelocity(float VelocityIn)
```

AST · строки 64–67

```
66 Возвращает -EffectiveDragConstant * DensityOfMedium * VelocityIn * VelocityIn
```

<a id="sym-1419709"></a>

## Chaos::FSimpleAerodynamicsSim::GetLiftForceFromVelocity

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 70 · function

```
float Chaos::FSimpleAerodynamicsSim::GetLiftForceFromVelocity(float VelocityIn)
```

AST · строки 70–73

```
72 Возвращает -EffectiveLiftConstant * DensityOfMedium * VelocityIn * VelocityIn
```

<a id="sym-1419710"></a>

## Chaos::FSimpleAerodynamicsSim::GetCombinedForces

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerodynamicsSystem.h, строка 76 · prototype

```
FVector Chaos::FSimpleAerodynamicsSim::GetCombinedForces(float VelocityIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419486)

Комментарий исходника

```
Get the drag and down forces combined in a 3D vector, drag on X-axis, down-force on Z-axis
```

<a id="sym-1419711"></a>

## Chaos::FAerofoilConfig::FAerofoilConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 27 · function

```
Chaos::FAerofoilConfig::FAerofoilConfig()
```

AST · строки 27–41

```
28 Инициализирует — : Offset(FVector(0.f, 0.f, 0.0f)) , UpAxis(FVector(0.f, 0.f, 1.f)) , Area(5.0f) , Camber(3.0f) , MaxControlAngle(1.f) , StallAngle(16.0f) , MaxCeiling(1E30f) , MinCeiling(-1E30f) , Type(EAerofoilType::Fixed) , LiftMultiplier(1.0f) , DragMultiplier(1.0f)
39 Пустое тело функции.
```

<a id="sym-1419712"></a>

## Chaos::FAerofoil::FAerofoil

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 61 · function

```
Chaos::FAerofoil::FAerofoil()
```

AST · строки 61–62

```
62 Пустое тело функции.
```

<a id="sym-1419713"></a>

## Chaos::FAerofoil::FAerofoil

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 64 · prototype

```
Chaos::FAerofoil::FAerofoil(const FAerofoilConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419487)

<a id="sym-1419714"></a>

## Chaos::FAerofoil::SetAerofoilId

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 67 · function

```
void Chaos::FAerofoil::SetAerofoilId(int Id)
```

Выполняет присваивание AerofoilId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в AerofoilId значение Id
```

<a id="sym-1419715"></a>

## Chaos::FAerofoil::SetControlSurface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 72 · function

```
void Chaos::FAerofoil::SetControlSurface(float CtrlSurfaceInput)
```

AST · строки 72–75

```
74 Записывает в ControlSurfaceAngle значение CtrlSurfaceInput * Setup().MaxControlAngle
```

<a id="sym-1419716"></a>

## Chaos::FAerofoil::SetDensityOfMedium

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 77 · function

```
void Chaos::FAerofoil::SetDensityOfMedium(float InDensity)
```

Выполняет присваивание CurrentAirDensity из InDensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в CurrentAirDensity значение InDensity
```

<a id="sym-1419717"></a>

## Chaos::FAerofoil::GetAxis

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 82 · function

```
FVector Chaos::FAerofoil::GetAxis()
```

AST · строки 82–85

```
84 Возвращает Setup().UpAxis
```

<a id="sym-1419718"></a>

## Chaos::FAerofoil::GetOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 87 · function

```
FVector Chaos::FAerofoil::GetOffset()
```

AST · строки 87–90

```
89 Возвращает Setup().Offset
```

<a id="sym-1419719"></a>

## Chaos::FAerofoil::GetCenterOfLiftOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 92 · prototype

```
FVector Chaos::FAerofoil::GetCenterOfLiftOffset()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419493)

<a id="sym-1419720"></a>

## Chaos::FAerofoil::GetForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 96 · prototype

```
FVector Chaos::FAerofoil::GetForce(FTransform & BodyTransform,const FVector & v,float Altitude,float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419494)

Комментарий исходника

```
returns the combined force of lift and drag at an aerofoil in world coordinates
for direct application to the aircrafts rigid body.
```

<a id="sym-1419721"></a>

## Chaos::FAerofoil::CalcDynamicPressure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 104 · prototype

```
float Chaos::FAerofoil::CalcDynamicPressure(float VelocitySqr,float InAltitude)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419492)

Комментарий исходника

```
Dynamic air pressure = 0.5 * AirDensity * Vsqr
This function reduces the dynamic pressure in a linear fashion with altitude between 
MinCeiling & MaxCeiling in order to limit the aircrafts altitude with a 'natural feel'
without having a hard limit
```

<a id="sym-1419722"></a>

## Chaos::FAerofoil::CalcCentreOfLift

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 107 · prototype

```
float Chaos::FAerofoil::CalcCentreOfLift()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419491)

Комментарий исходника

```
Center of lift moves fore/aft based on current AngleOfAttack
```

<a id="sym-1419723"></a>

## Chaos::FAerofoil::CalcDragCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 110 · prototype

```
float Chaos::FAerofoil::CalcDragCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419490)

Комментарий исходника

```
Returns drag coefficient for the current angle of attack of the aerofoil surface
```

<a id="sym-1419724"></a>

## Chaos::FAerofoil::CalcLiftCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 116 · prototype

```
float Chaos::FAerofoil::CalcLiftCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419489)

Комментарий исходника

```
Returns lift coefficient for the current angle of attack of the aerofoil surface
Cheating by making control surface part of entire aerofoil movement
```

<a id="sym-1419725"></a>

## Chaos::FAerofoil::CalcAngleOfAttackDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/AerofoilSystem.h, строка 119 · prototype

```
float Chaos::FAerofoil::CalcAngleOfAttackDegrees(const FVector & UpAxis,const FVector & InAirflowVector)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419488)

Комментарий исходника

```
Angle of attack is the angle between the aerofoil and the airflow vector
```

<a id="sym-1419726"></a>

## Chaos::FTorqueControlConfig::InitDefaults

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 38 · function

```
void Chaos::FTorqueControlConfig::InitDefaults()
```

AST · строки 38–48

```
40 Записывает в Enabled значение false
41 Записывает в YawTorqueScaling значение 0.0f
42 Записывает в YawFromSteering значение 0.0f
43 Записывает в YawFromRollTorqueScaling значение 0.0f
44 Записывает в PitchTorqueScaling значение 0.0f
45 Записывает в RollTorqueScaling значение 0.0f
46 Записывает в RollFromSteering значение 0.0f
47 Записывает в RotationDamping значение 0.02f
```

<a id="sym-1419727"></a>

## Chaos::FTargetRotationControlConfig::InitDefaults

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 82 · function

```
void Chaos::FTargetRotationControlConfig::InitDefaults()
```

AST · строки 82–100

```
84 Записывает в Enabled значение false
86 Записывает в bRollVsSpeedEnabled значение false
88 Записывает в RollControlScaling значение 0.f
89 Записывает в RollMaxAngle значение 0.f
90 Записывает в PitchControlScaling значение 0.f
91 Записывает в PitchMaxAngle значение 0.f
93 Записывает в RotationStiffness значение 0.f
94 Записывает в RotationDamping значение 0.2f
95 Записывает в MaxAccel значение 0.f
97 Записывает в AutoCentreRollStrength значение 0.f
98 Записывает в AutoCentrePitchStrength значение 0.f
99 Записывает в AutoCentreYawStrength значение 0.f
```

<a id="sym-1419728"></a>

## Chaos::FStabilizeControlConfig::InitDefaults

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 114 · function

```
void Chaos::FStabilizeControlConfig::InitDefaults()
```

AST · строки 114–119

```
116 Записывает в Enabled значение false
117 Записывает в AltitudeHoldZ значение 4.0f
118 Записывает в PositionHoldXY значение 8.0f
```

<a id="sym-1419729"></a>

## Chaos::FTorqueControlSim::FTorqueControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 137 · function

```
Chaos::FTorqueControlSim::FTorqueControlSim()
```

AST · строки 137–138

```
138 Пустое тело функции.
```

<a id="sym-1419730"></a>

## Chaos::FTorqueControlSim::FTorqueControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 140 · prototype

```
Chaos::FTorqueControlSim::FTorqueControlSim(const FTorqueControlConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419495)

<a id="sym-1419731"></a>

## Chaos::FTargetRotationControlSim::FTargetRotationControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 148 · function

```
Chaos::FTargetRotationControlSim::FTargetRotationControlSim()
```

AST · строки 148–149

```
149 Пустое тело функции.
```

<a id="sym-1419732"></a>

## Chaos::FTargetRotationControlSim::FTargetRotationControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 151 · prototype

```
Chaos::FTargetRotationControlSim::FTargetRotationControlSim(const FTargetRotationControlConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419496)

<a id="sym-1419733"></a>

## Chaos::FStabilizeControlSim::FStabilizeControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 159 · function

```
Chaos::FStabilizeControlSim::FStabilizeControlSim()
```

AST · строки 159–160

```
160 Пустое тело функции.
```

<a id="sym-1419734"></a>

## Chaos::FStabilizeControlSim::FStabilizeControlSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ArcadeSystem.h, строка 162 · prototype

```
Chaos::FStabilizeControlSim::FStabilizeControlSim(const FStabilizeControlConfig * SetupIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419497)

<a id="sym-1419735"></a>

## FChaosVehiclesCoreModule::StartupModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ChaosVehiclesCoreModule.h, строка 11 · function

```
void FChaosVehiclesCoreModule::StartupModule()
```

Границы Ctags · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1419736"></a>

## FChaosVehiclesCoreModule::ShutdownModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/ChaosVehiclesCoreModule.h, строка 12 · function

```
void FChaosVehiclesCoreModule::ShutdownModule()
```

Границы Ctags · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1419737"></a>

## Chaos::FSimpleEngineConfig::FSimpleEngineConfig

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 28 · function

```
Chaos::FSimpleEngineConfig::FSimpleEngineConfig()
```

AST · строки 28–38

```
29 Инициализирует — : MaxTorque(0.f) , MaxRPM(6000) , EngineIdleRPM(1200) , EngineBrakeEffect(0.2f) , EngineRevUpMOI(1.0f) , EngineRevDownRate(1.0f)
35 Пустое тело функции.
```

<a id="sym-1419738"></a>

## Chaos::FSimpleEngineSim::FSimpleEngineSim

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 56 · prototype

```
Chaos::FSimpleEngineSim::FSimpleEngineSim(const FSimpleEngineConfig * StaticDataIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419499)

<a id="sym-1419739"></a>

## Chaos::FSimpleEngineSim::StartEngine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 59 · function

```
void Chaos::FSimpleEngineSim::StartEngine()
```

Выполняет присваивание EngineStarted из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–64

```
61 Записывает в EngineStarted значение true
```

<a id="sym-1419740"></a>

## Chaos::FSimpleEngineSim::StopEngine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 67 · function

```
void Chaos::FSimpleEngineSim::StopEngine()
```

Выполняет присваивание EngineStarted из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–72

```
69 Записывает в EngineStarted значение false
```

<a id="sym-1419741"></a>

## Chaos::FSimpleEngineSim::SetThrottle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 75 · function

```
void Chaos::FSimpleEngineSim::SetThrottle(float InThrottle)
```

AST · строки 75–79

```
77 Вызывает FVehicleUtility::ClampNormalRange(InThrottle)
78 Записывает в ThrottlePosition значение InThrottle
```

<a id="sym-1419742"></a>

## Chaos::FSimpleEngineSim::SetEngineRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 85 · function

```
void Chaos::FSimpleEngineSim::SetEngineRPM(bool FreeRunningIn,float InEngineRPM)
```

AST · строки 85–92

```
87 Записывает в FreeRunning значение FreeRunningIn
88 Если (!FreeRunning)
90   Записывает в TargetSpeed значение RPMToOmega(FMath::Clamp(FMath::Abs(InEngineRPM), (float)Setup().EngineIdleRPM, (float)Setup().MaxRPM))
```

<a id="sym-1419743"></a>

## Chaos::FSimpleEngineSim::SetMaxTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 94 · function

```
void Chaos::FSimpleEngineSim::SetMaxTorque(float InTorque)
```

Выполняет присваивание MaxTorque из InTorque. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в MaxTorque значение InTorque
```

<a id="sym-1419744"></a>

## Chaos::FSimpleEngineSim::GetEngineTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 99 · function

```
float Chaos::FSimpleEngineSim::GetEngineTorque()
```

AST · строки 99–107

```
101 Если (EngineStarted)
103   Возвращает ThrottlePosition * GetTorqueFromRPM()
106 Возвращает 0.f
```

<a id="sym-1419745"></a>

## Chaos::FSimpleEngineSim::GetEngineRevRate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 109 · function

```
float Chaos::FSimpleEngineSim::GetEngineRevRate()
```

AST · строки 109–112

```
111 Возвращает RevRate
```

<a id="sym-1419746"></a>

## Chaos::FSimpleEngineSim::GetTorqueFromRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 114 · function

```
float Chaos::FSimpleEngineSim::GetTorqueFromRPM(bool LimitToIdle=true)
```

Возвращает результат GetTorqueFromRPM с аргументами CurrentRPM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает GetTorqueFromRPM(CurrentRPM)
```

<a id="sym-1419747"></a>

## Chaos::FSimpleEngineSim::GetTorqueFromRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 120 · prototype

```
float Chaos::FSimpleEngineSim::GetTorqueFromRPM(float RPM,bool LimitToIdle=true)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419500)

Комментарий исходника

```
get torque value from torque curve based on input RPM
```

<a id="sym-1419748"></a>

## Chaos::FSimpleEngineSim::GetEngineRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 124 · function

```
float Chaos::FSimpleEngineSim::GetEngineRPM() const
```

AST · строки 124–132

```
126 Если (EngineStarted)
128   Возвращает CurrentRPM
131 Возвращает 0.f
```

<a id="sym-1419749"></a>

## Chaos::FSimpleEngineSim::GetEngineOmega

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 135 · function

```
float Chaos::FSimpleEngineSim::GetEngineOmega() const
```

AST · строки 135–138

```
137 Возвращает Omega
```

<a id="sym-1419750"></a>

## Chaos::FSimpleEngineSim::SetEngineOmega

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 141 · function

```
void Chaos::FSimpleEngineSim::SetEngineOmega(const float EngineOmega)
```

Выполняет присваивание Omega из EngineOmega. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в Omega значение EngineOmega
```

<a id="sym-1419751"></a>

## Chaos::FSimpleEngineSim::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/EngineSystem.h, строка 149 · prototype

```
void Chaos::FSimpleEngineSim::Simulate(float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419501)

Комментарий исходника

```
Simulate - NOP at the moment
```

<a id="sym-1419752"></a>

## Chaos::FAerofoilOutputData::MakeNewData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 27 · function

```
FSimOutputData * Chaos::FAerofoilOutputData::MakeNewData()
```

Возвращает результат FAerofoilOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает FAerofoilOutputData::MakeNew()
```

<a id="sym-1419753"></a>

## Chaos::FAerofoilOutputData::MakeNew

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 28 · function

```
FSimOutputData * Chaos::FAerofoilOutputData::MakeNew()
```

AST · строки 28–28

```
28 Возвращает new FAerofoilOutputData()
```

<a id="sym-1419754"></a>

## Chaos::FAerofoilOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 30 · prototype

```
UE_API void Chaos::FAerofoilOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419512)

<a id="sym-1419755"></a>

## Chaos::FAerofoilOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 31 · prototype

```
UE_API void Chaos::FAerofoilOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419513)

<a id="sym-1419756"></a>

## Chaos::FAerofoilOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 34 · prototype

```
UE_API FString Chaos::FAerofoilOutputData::ToString()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419514)

<a id="sym-1419757"></a>

## Chaos::FAerofoilSettings::FAerofoilSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 40 · function

```
Chaos::FAerofoilSettings::FAerofoilSettings()
```

AST · строки 40–53

```
41 Инициализирует — : Offset(FVector::ZeroVector) , ForceAxis(FVector(0.f, 0.f, 1.f)) , ControlRotationAxis(FVector(0.f, 1.f, 0.f)) , Area(5.0f) , Camber(3.0f) , MaxControlAngle(1.f) , StallAngle(16.0f) , Type(EAerofoil::Fixed) , LiftMultiplier(1.0f) , DragMultiplier(1.0f) , AnimationMagnitudeMultiplier(1.0f)
52 Пустое тело функции.
```

<a id="sym-1419758"></a>

## Chaos::FAerofoilSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 75 · prototype

```
Chaos::FAerofoilSimModule::DEFINE_CHAOSSIMTYPENAME(FAerofoilSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1419759"></a>

## Chaos::FAerofoilSimModule::FAerofoilSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 76 · prototype

```
UE_API Chaos::FAerofoilSimModule::FAerofoilSimModule(const FAerofoilSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419502)

<a id="sym-1419760"></a>

## Chaos::FAerofoilSimModule::~FAerofoilSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 78 · prototype

```
Chaos::FAerofoilSimModule::~FAerofoilSimModule()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419761"></a>

## Chaos::FAerofoilSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 80 · function

```
TSharedPtr<FModuleNetData> Chaos::FAerofoilSimModule::GenerateNetData(const int32 NodeArrayIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 80–80

```
80 Возвращает nullptr
```

<a id="sym-1419762"></a>

## Chaos::FAerofoilSimModule::GenerateOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 82 · function

```
FSimOutputData * Chaos::FAerofoilSimModule::GenerateOutputData() const
```

Возвращает результат FAerofoilOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает FAerofoilOutputData::MakeNew()
```

<a id="sym-1419763"></a>

## Chaos::FAerofoilSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 87 · function

```
const FString Chaos::FAerofoilSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Aerofoil". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TEXT("Aerofoil")
```

<a id="sym-1419764"></a>

## Chaos::FAerofoilSimModule::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 89 · function

```
bool Chaos::FAerofoilSimModule::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 89–89

```
89 Возвращает (InType & Velocity)
```

<a id="sym-1419765"></a>

## Chaos::FAerofoilSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 91 · prototype

```
UE_API void Chaos::FAerofoilSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419503)

<a id="sym-1419766"></a>

## Chaos::FAerofoilSimModule::Animate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 93 · prototype

```
UE_API void Chaos::FAerofoilSimModule::Animate()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419511)

<a id="sym-1419767"></a>

## Chaos::FAerofoilSimModule::SetDensityOfMedium

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 95 · function

```
void Chaos::FAerofoilSimModule::SetDensityOfMedium(float InDensity)
```

Выполняет присваивание CurrentAirDensity из InDensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в CurrentAirDensity значение InDensity
```

<a id="sym-1419768"></a>

## Chaos::FAerofoilSimModule::SetControlSurface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 100 · function

```
void Chaos::FAerofoilSimModule::SetControlSurface(float CtrlSurfaceInput)
```

AST · строки 100–103

```
102 Записывает в ControlSurfaceAngle значение CtrlSurfaceInput * Setup().MaxControlAngle
```

<a id="sym-1419769"></a>

## Chaos::FAerofoilSimModule::GetCenterOfLiftOffset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 105 · prototype

```
UE_API FVector Chaos::FAerofoilSimModule::GetCenterOfLiftOffset()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419509)

<a id="sym-1419770"></a>

## Chaos::FAerofoilSimModule::GetForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 109 · prototype

```
UE_API FVector Chaos::FAerofoilSimModule::GetForce(const FVector & v,float Altitude,float DeltaTime)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419510)

Комментарий исходника

```
returns the combined force of lift and drag at an aerofoil in local coordinates
for direct application to the aircrafts rigid body.
```

<a id="sym-1419771"></a>

## Chaos::FAerofoilSimModule::CalcDynamicPressure

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 114 · prototype

```
UE_API float Chaos::FAerofoilSimModule::CalcDynamicPressure(float VelocitySqr,float InAltitude)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419508)

Комментарий исходника

```
Dynamic air pressure = 0.5 * AirDensity * Vsqr
```

<a id="sym-1419772"></a>

## Chaos::FAerofoilSimModule::CalcCentreOfLift

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 117 · prototype

```
UE_API float Chaos::FAerofoilSimModule::CalcCentreOfLift()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419507)

Комментарий исходника

```
Center of lift moves fore/aft based on current AngleOfAttack
```

<a id="sym-1419773"></a>

## Chaos::FAerofoilSimModule::CalcDragCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 120 · prototype

```
UE_API float Chaos::FAerofoilSimModule::CalcDragCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419506)

Комментарий исходника

```
Returns drag coefficient for the current angle of attack of the aerofoil surface
```

<a id="sym-1419774"></a>

## Chaos::FAerofoilSimModule::CalcLiftCoefficient

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 126 · prototype

```
UE_API float Chaos::FAerofoilSimModule::CalcLiftCoefficient(float InAngleOfAttack,float InControlSurfaceAngle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419505)

Комментарий исходника

```
Returns lift coefficient for the current angle of attack of the aerofoil surface
Cheating by making control surface part of entire aerofoil movement
```

<a id="sym-1419775"></a>

## Chaos::FAerofoilSimModule::CalcAngleOfAttackDegrees

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AerofoilModule.h, строка 129 · prototype

```
UE_API float Chaos::FAerofoilSimModule::CalcAngleOfAttackDegrees(const FVector & UpAxis,const FVector & InAirflowVector)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419504)

Комментарий исходника

```
Angle of attack is the angle between the aerofoil and the airflow vector
```

<a id="sym-1419776"></a>

## Chaos::FAxleSettings::FAxleSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AxleModule.h, строка 20 · function

```
Chaos::FAxleSettings::FAxleSettings()
```

AST · строки 20–24

```
21 Инициализирует — : AxleInertia(1.f)
22 Пустое тело функции.
```

<a id="sym-1419777"></a>

## Chaos::FAxleSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AxleModule.h, строка 36 · prototype

```
Chaos::FAxleSimModule::DEFINE_CHAOSSIMTYPENAME(FAxleSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1419778"></a>

## Chaos::FAxleSimModule::FAxleSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AxleModule.h, строка 37 · prototype

```
UE_API Chaos::FAxleSimModule::FAxleSimModule(const FAxleSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419515)

<a id="sym-1419779"></a>

## Chaos::FAxleSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AxleModule.h, строка 39 · function

```
const FString Chaos::FAxleSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Axle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает TEXT("Axle")
```

<a id="sym-1419780"></a>

## Chaos::FAxleSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/AxleModule.h, строка 41 · prototype

```
UE_API void Chaos::FAxleSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419516)

<a id="sym-1419781"></a>

## Chaos::FChassisSettings::FChassisSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 21 · function

```
Chaos::FChassisSettings::FChassisSettings()
```

AST · строки 21–29

```
22 Инициализирует — : AreaMetresSquared(2.0f) , DragCoefficient(0.5f) , DensityOfMedium(RealWorldConsts::AirDensity()) , XAxisMultiplier(1.0f) , YAxisMultiplier(1.0f) , AngularDamping(100000.0f)
28 Пустое тело функции.
```

<a id="sym-1419782"></a>

## Chaos::FChassisSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 45 · prototype

```
Chaos::FChassisSimModule::DEFINE_CHAOSSIMTYPENAME(FChassisSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1419783"></a>

## Chaos::FChassisSimModule::FChassisSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 46 · prototype

```
UE_API Chaos::FChassisSimModule::FChassisSimModule(const FChassisSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419517)

<a id="sym-1419784"></a>

## Chaos::FChassisSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 48 · function

```
TSharedPtr<FModuleNetData> Chaos::FChassisSimModule::GenerateNetData(const int32 NodeArrayIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 48–48

```
48 Возвращает nullptr
```

<a id="sym-1419785"></a>

## Chaos::FChassisSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 50 · function

```
const FString Chaos::FChassisSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Chassis". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает TEXT("Chassis")
```

<a id="sym-1419786"></a>

## Chaos::FChassisSimModule::IsBehaviourType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 52 · function

```
bool Chaos::FChassisSimModule::IsBehaviourType(eSimModuleTypeFlags InType) const
```

AST · строки 52–52

```
52 Возвращает (InType & Velocity)
```

<a id="sym-1419787"></a>

## Chaos::FChassisSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ChassisModule.h, строка 54 · prototype

```
UE_API void Chaos::FChassisSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419518)

<a id="sym-1419788"></a>

## Chaos::FClutchSettings::FClutchSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 17 · function

```
Chaos::FClutchSettings::FClutchSettings()
```

AST · строки 17–21

```
18 Инициализирует — : ClutchStrength(1.f)
19 Пустое тело функции.
```

<a id="sym-1419789"></a>

## Chaos::FClutchSimModuleData::FClutchSimModuleData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 30 · function

```
Chaos::FClutchSimModuleData::FClutchSimModuleData(int NodeArrayIndex,const FString & InDebugString)
```

AST · строки 30–30

```
30 Инициализирует — : FTorqueSimModuleData(NodeArrayIndex, InDebugString)
30 Пустое тело функции.
```

<a id="sym-1419790"></a>

## Chaos::FClutchSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 35 · function

```
void Chaos::FClutchSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

AST · строки 35–39

```
37 Вызывает check(SimModule->IsSimType<class FClutchSimModule>())
38 Вызывает FTorqueSimModuleData::FillSimState(SimModule)
```

<a id="sym-1419791"></a>

## Chaos::FClutchSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 41 · function

```
void Chaos::FClutchSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

AST · строки 41–45

```
43 Вызывает check(SimModule->IsSimType<class FClutchSimModule>())
44 Вызывает FTorqueSimModuleData::FillNetState(SimModule)
```

<a id="sym-1419792"></a>

## Chaos::FClutchSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 62 · prototype

```
Chaos::FClutchSimModule::DEFINE_CHAOSSIMTYPENAME(FClutchSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1419793"></a>

## Chaos::FClutchSimModule::FClutchSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 63 · prototype

```
UE_API Chaos::FClutchSimModule::FClutchSimModule(const FClutchSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419519)

<a id="sym-1419794"></a>

## Chaos::FClutchSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 65 · function

```
TSharedPtr<FModuleNetData> Chaos::FClutchSimModule::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 65–73

```
67 Возвращает MakeShared<FClutchSimModuleData>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , GetDebugName() #endif )
```

<a id="sym-1419795"></a>

## Chaos::FClutchSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 75 · function

```
const FString Chaos::FClutchSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Clutch". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает TEXT("Clutch")
```

<a id="sym-1419796"></a>

## Chaos::FClutchSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 77 · prototype

```
UE_API bool Chaos::FClutchSimModule::GetDebugString(FString & StringOut) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419521)

<a id="sym-1419797"></a>

## Chaos::FClutchSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 79 · prototype

```
UE_API void Chaos::FClutchSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419520)

<a id="sym-1419798"></a>

## Chaos::FClutchSimFactory::FClutchSimFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ClutchModule.h, строка 93 · function

```
Chaos::FClutchSimFactory::FClutchSimFactory()
```

AST · строки 93–93

```
93 Инициализирует — : FSimFactoryModule(TEXT("ClutchFactory"))
93 Пустое тело функции.
```

<a id="sym-1419799"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EForceFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1419800"></a>

## FDeferredForcesModular::FApplyForceData::FApplyForceData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 33 · function

```
FDeferredForcesModular::FApplyForceData::FApplyForceData(const FTransform & OffsetTransformIn,int TransformIndexIn,int ParticleIndexIn,const FVector & ForceIn,bool bAllowSubsteppingIn,bool bAccelChangeIn,bool bLevelSlope,const FColor & ColorIn)
```

AST · строки 33–44

```
34 Инициализирует — : OffsetTransform(OffsetTransformIn) , TransformIndex(TransformIndexIn) , ParticleIdx(ParticleIndexIn) , Force(ForceIn) , Flags(EForceFlags::None) , DebugColor(ColorIn)
41 Обновляет Flags операцией |= с bAllowSubsteppingIn ? EForceFlags::AllowSubstepping : EForceFlags::None
42 Обновляет Flags операцией |= с bAccelChangeIn ? EForceFlags::AccelChange : EForceFlags::None
43 Обновляет Flags операцией |= с bLevelSlope ? EForceFlags::LevelSlope : EForceFlags::None
```

<a id="sym-1419801"></a>

## FDeferredForcesModular::FApplyForceAtPositionData::FApplyForceAtPositionData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 56 · function

```
FDeferredForcesModular::FApplyForceAtPositionData::FApplyForceAtPositionData(const FTransform & OffsetTransformIn,int TransformIndexIn,int ParticleIndexIn,const FVector & ForceIn,const FVector & PositionIn,bool bAllowSubsteppingIn,bool bIsLocalForceIn,bool bLevelSlope,const FColor & ColorIn)
```

AST · строки 56–68

```
57 Инициализирует — : OffsetTransform(OffsetTransformIn) , TransformIndex(TransformIndexIn) , ParticleIdx(ParticleIndexIn) , Force(ForceIn) , Position(PositionIn) , Flags(EForceFlags::None) , DebugColor(ColorIn)
65 Обновляет Flags операцией |= с bAllowSubsteppingIn ? EForceFlags::AllowSubstepping : EForceFlags::None
66 Обновляет Flags операцией |= с bIsLocalForceIn ? EForceFlags::IsLocalForce : EForceFlags::None
67 Обновляет Flags операцией |= с bLevelSlope ? EForceFlags::LevelSlope : EForceFlags::None
```

<a id="sym-1419802"></a>

## FDeferredForcesModular::FAddTorqueInRadiansData::FAddTorqueInRadiansData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 81 · function

```
FDeferredForcesModular::FAddTorqueInRadiansData::FAddTorqueInRadiansData(const FTransform & OffsetTransformIn,int TransformIndexIn,int ParticleIndexIn,const FVector & TorqueIn,bool bAllowSubsteppingIn,bool bAccelChangeIn,const FColor & ColorIn)
```

AST · строки 81–91

```
82 Инициализирует — : OffsetTransform(OffsetTransformIn) , TransformIndex(TransformIndexIn) , ParticleIdx(ParticleIndexIn) , Torque(TorqueIn) , Flags(EForceFlags::None) , DebugColor(ColorIn)
89 Обновляет Flags операцией |= с bAllowSubsteppingIn ? EForceFlags::AllowSubstepping : EForceFlags::None
90 Обновляет Flags операцией |= с bAccelChangeIn ? EForceFlags::AccelChange : EForceFlags::None
```

<a id="sym-1419803"></a>

## FDeferredForcesModular::FAddImpulseData::FAddImpulseData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 103 · function

```
FDeferredForcesModular::FAddImpulseData::FAddImpulseData(const FTransform & OffsetTransformIn,int TransformIndexIn,int ParticleIndexIn,const FVector & ImpulseIn,const bool bVelChangeIn)
```

AST · строки 103–111

```
104 Инициализирует — : OffsetTransform(OffsetTransformIn) , TransformIndex(TransformIndexIn) , ParticleIdx(ParticleIndexIn) , Impulse(ImpulseIn) , Flags(EForceFlags::None)
110 Обновляет Flags операцией |= с bVelChangeIn ? EForceFlags::VelChange : EForceFlags::None
```

<a id="sym-1419804"></a>

## FDeferredForcesModular::FAddImpulseAtPositionData::FAddImpulseAtPositionData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 122 · function

```
FDeferredForcesModular::FAddImpulseAtPositionData::FAddImpulseAtPositionData(const FTransform & OffsetTransformIn,int TransformIndexIn,int ParticleIndexIn,const FVector & ImpulseIn,const FVector & PositionIn)
```

AST · строки 122–130

```
123 Инициализирует — : OffsetTransform(OffsetTransformIn) , TransformIndex(TransformIndexIn) , ParticleIdx(ParticleIndexIn) , Impulse(ImpulseIn) , Position(PositionIn)
128 Пустое тело функции.
```

<a id="sym-1419805"></a>

## FDeferredForcesModular::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 139 · function

```
void FDeferredForcesModular::Add(const FApplyForceData & ApplyForceDataIn)
```

Передаёт управление ApplyForceDatas.Add с аргументами ApplyForceDataIn. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает ApplyForceDatas.Add(ApplyForceDataIn)
```

<a id="sym-1419806"></a>

## FDeferredForcesModular::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 144 · function

```
void FDeferredForcesModular::Add(const FApplyForceAtPositionData & ApplyForceAtPositionDataIn)
```

Передаёт управление ApplyForceAtPositionDatas.Add с аргументами ApplyForceAtPositionDataIn. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает ApplyForceAtPositionDatas.Add(ApplyForceAtPositionDataIn)
```

<a id="sym-1419807"></a>

## FDeferredForcesModular::AddCOM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 149 · function

```
void FDeferredForcesModular::AddCOM(const FApplyForceAtPositionData & ApplyForceAtPositionDataIn)
```

Передаёт управление ApplyForceAtCOMDatas.Add с аргументами ApplyForceAtPositionDataIn. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает ApplyForceAtCOMDatas.Add(ApplyForceAtPositionDataIn)
```

<a id="sym-1419808"></a>

## FDeferredForcesModular::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 154 · function

```
void FDeferredForcesModular::Add(const FAddTorqueInRadiansData & ApplyTorqueDataIn)
```

Передаёт управление ApplyTorqueDatas.Add с аргументами ApplyTorqueDataIn. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает ApplyTorqueDatas.Add(ApplyTorqueDataIn)
```

<a id="sym-1419809"></a>

## FDeferredForcesModular::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 159 · function

```
void FDeferredForcesModular::Add(const FAddImpulseData & ApplyImpulseDataIn)
```

Передаёт управление ApplyImpulseDatas.Add с аргументами ApplyImpulseDataIn. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает ApplyImpulseDatas.Add(ApplyImpulseDataIn)
```

<a id="sym-1419810"></a>

## FDeferredForcesModular::Add

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 164 · function

```
void FDeferredForcesModular::Add(const FAddImpulseAtPositionData & ApplyImpulseAtPositionDataIn)
```

Передаёт управление ApplyImpulseAtPositionDatas.Add с аргументами ApplyImpulseAtPositionDataIn. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает ApplyImpulseAtPositionDatas.Add(ApplyImpulseAtPositionDataIn)
```

<a id="sym-1419811"></a>

## FDeferredForcesModular::GetParticleFromUniqueIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 169 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticleFromUniqueIndex(int32 ParticleUniqueIdx,const TArray<Chaos::FPBDRigidParticleHandle * > & Particles) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419522)

<a id="sym-1419812"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 171 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(FGeometryCollectionPhysicsProxy * Proxy,int TransformIndex,int32 ParticleIdx,const FVector & PositionalOffset,const TManagedArray<FTransform> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent,FTransform & TransformOut)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419523)

<a id="sym-1419813"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 180 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(FGeometryCollectionPhysicsProxy * Proxy,int TransformIndex,int32 ParticleIdx,const FVector & PositionalOffset,const FTransform & Transform,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent,FTransform & TransformOut)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419524)

<a id="sym-1419814"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 189 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(const FTransform & OffsetTransform,FGeometryCollectionPhysicsProxy * Proxy,int32 ParticleIdx,const FVector & PositionalOffset,FTransform & TransformOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1419815"></a>

## FDeferredForcesModular::GetParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 195 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetParticle(const FTransform & OffsetTransform,TArray<Chaos::FPBDRigidParticleHandle * > & Particles,TArray<Chaos::FPBDRigidClusteredParticleHandle * > & ClusterParticles,int32 ParticleIdx,const FVector & PositionalOffset,FTransform & TransformOut)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419526)

<a id="sym-1419816"></a>

## FDeferredForcesModular::GetClusterParticle

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 202 · prototype

```
UE_API Chaos::FPBDRigidParticleHandle * FDeferredForcesModular::GetClusterParticle(TArray<Chaos::FPBDRigidClusteredParticleHandle * > & ClusterParticles)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419527)

<a id="sym-1419817"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 204 · prototype

```
UE_API void FDeferredForcesModular::Apply(FGeometryCollectionPhysicsProxy * Proxy,const TManagedArray<FTransform> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419529)

<a id="sym-1419818"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 209 · prototype

```
UE_API void FDeferredForcesModular::Apply(FGeometryCollectionPhysicsProxy * Proxy,const TManagedArray<FTransform3f> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419530)

<a id="sym-1419819"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 214 · prototype

```
UE_API void FDeferredForcesModular::Apply(FGeometryCollectionPhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419531)

<a id="sym-1419820"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 216 · prototype

```
UE_API void FDeferredForcesModular::Apply(TArray<Chaos::FPBDRigidParticleHandle * > & Particles,TArray<Chaos::FPBDRigidClusteredParticleHandle * > & ClusterParticles)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419532)

<a id="sym-1419821"></a>

## FDeferredForcesModular::Apply

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 219 · prototype

```
UE_API void FDeferredForcesModular::Apply(Chaos::FPBDRigidParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419533)

<a id="sym-1419822"></a>

## FDeferredForcesModular::ApplyTemplate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 224 · prototype

```
void FDeferredForcesModular::ApplyTemplate(FGeometryCollectionPhysicsProxy * Proxy,const TManagedArray<TransformType> & Transforms,const TManagedArray<FTransform> & CollectionMassToLocal,const TManagedArray<int32> & Parent)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419528)

<a id="sym-1419823"></a>

## FDeferredForcesModular::AddForceAtPosition

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 229 · prototype

```
UE_API void FDeferredForcesModular::AddForceAtPosition(Chaos::FPBDRigidParticleHandle * RigidHandle,const FApplyForceAtPositionData & DataIn,const FTransform & OffsetTransform)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419538)

<a id="sym-1419824"></a>

## FDeferredForcesModular::AddTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 230 · prototype

```
UE_API void FDeferredForcesModular::AddTorque(Chaos::FPBDRigidParticleHandle * RigidHandle,const FAddTorqueInRadiansData & DataIn,const FTransform & OffsetTransform)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419539)

<a id="sym-1419825"></a>

## FDeferredForcesModular::AddForce

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 231 · prototype

```
UE_API void FDeferredForcesModular::AddForce(Chaos::FPBDRigidParticleHandle * RigidHandle,const FApplyForceData & DataIn,const FTransform & OffsetTransform)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419536)

<a id="sym-1419826"></a>

## FDeferredForcesModular::AddForceAtCOM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/DeferredForcesModular.h, строка 232 · prototype

```
UE_API void FDeferredForcesModular::AddForceAtCOM(Chaos::FPBDRigidParticleHandle * RigidHandle,const FApplyForceAtPositionData & DataIn)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419537)

<a id="sym-1419827"></a>

## Chaos::FEngineSimModuleData::FEngineSimModuleData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 20 · function

```
Chaos::FEngineSimModuleData::FEngineSimModuleData(int NodeArrayIndex,const FString & InDebugString)
```

AST · строки 20–20

```
20 Инициализирует — : FTorqueSimModuleData(NodeArrayIndex, InDebugString)
20 Пустое тело функции.
```

<a id="sym-1419828"></a>

## Chaos::FEngineSimModuleData::FillSimState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 25 · function

```
void Chaos::FEngineSimModuleData::FillSimState(ISimulationModuleBase * SimModule)
```

AST · строки 25–29

```
27 Вызывает check(SimModule->IsSimType<class FEngineSimModule>())
28 Вызывает FTorqueSimModuleData::FillSimState(SimModule)
```

<a id="sym-1419829"></a>

## Chaos::FEngineSimModuleData::FillNetState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 31 · function

```
void Chaos::FEngineSimModuleData::FillNetState(const ISimulationModuleBase * SimModule)
```

AST · строки 31–35

```
33 Вызывает check(SimModule->IsSimType<class FEngineSimModule>())
34 Вызывает FTorqueSimModuleData::FillNetState(SimModule)
```

<a id="sym-1419830"></a>

## Chaos::FEngineOutputData::MakeNewData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 43 · function

```
FSimOutputData * Chaos::FEngineOutputData::MakeNewData()
```

Возвращает результат FEngineOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает FEngineOutputData::MakeNew()
```

<a id="sym-1419831"></a>

## Chaos::FEngineOutputData::MakeNew

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 44 · function

```
FSimOutputData * Chaos::FEngineOutputData::MakeNew()
```

AST · строки 44–44

```
44 Возвращает new FEngineOutputData()
```

<a id="sym-1419832"></a>

## Chaos::FEngineOutputData::FillOutputState

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 46 · prototype

```
UE_API void Chaos::FEngineOutputData::FillOutputState(const ISimulationModuleBase * SimModule)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419545)

<a id="sym-1419833"></a>

## Chaos::FEngineOutputData::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 47 · prototype

```
UE_API void Chaos::FEngineOutputData::Lerp(const FSimOutputData & InCurrent,const FSimOutputData & InNext,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419546)

<a id="sym-1419834"></a>

## Chaos::FEngineOutputData::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 49 · prototype

```
UE_API FString Chaos::FEngineOutputData::ToString()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419547)

<a id="sym-1419835"></a>

## Chaos::FEngineSettings::FEngineSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 58 · function

```
Chaos::FEngineSettings::FEngineSettings()
```

AST · строки 58–77

```
59 Инициализирует — : MaxTorque(300.f) , MaxRPM(6000) , IdleRPM(1200) , EngineBrakeEffect(50.0f) , EngineInertia(100.0f)
65 Вызывает TorqueCurve.AddNormalized(0.5f)
66 Вызывает TorqueCurve.AddNormalized(0.5f)
67 Вызывает TorqueCurve.AddNormalized(0.5f)
68 Вызывает TorqueCurve.AddNormalized(0.5f)
69 Вызывает TorqueCurve.AddNormalized(0.6f)
70 Вызывает TorqueCurve.AddNormalized(0.7f)
71 Вызывает TorqueCurve.AddNormalized(0.8f)
72 Вызывает TorqueCurve.AddNormalized(0.9f)
73 Вызывает TorqueCurve.AddNormalized(1.0f)
74 Вызывает TorqueCurve.AddNormalized(0.9f)
75 Вызывает TorqueCurve.AddNormalized(0.7f)
76 Вызывает TorqueCurve.AddNormalized(0.5f)
```

<a id="sym-1419836"></a>

## Chaos::FEngineSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 91 · prototype

```
Chaos::FEngineSimModule::DEFINE_CHAOSSIMTYPENAME(FEngineSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1419837"></a>

## Chaos::FEngineSimModule::FEngineSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 92 · prototype

```
UE_API Chaos::FEngineSimModule::FEngineSimModule(const FEngineSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419540)

<a id="sym-1419838"></a>

## Chaos::FEngineSimModule::~FEngineSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 94 · prototype

```
Chaos::FEngineSimModule::~FEngineSimModule()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419839"></a>

## Chaos::FEngineSimModule::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 96 · function

```
TSharedPtr<FModuleNetData> Chaos::FEngineSimModule::GenerateNetData(const int32 SimArrayIndex) const
```

AST с фрагментами · строки 96–104

```
98 Возвращает MakeShared<FEngineSimModuleData>( SimArrayIndex #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) , GetDebugName() #endif )
```

<a id="sym-1419840"></a>

## Chaos::FEngineSimModule::GenerateOutputData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 105 · function

```
FSimOutputData * Chaos::FEngineSimModule::GenerateOutputData() const
```

Возвращает результат FEngineOutputData::MakeNew без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает FEngineOutputData::MakeNew()
```

<a id="sym-1419841"></a>

## Chaos::FEngineSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 110 · function

```
const FString Chaos::FEngineSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Engine". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает TEXT("Engine")
```

<a id="sym-1419842"></a>

## Chaos::FEngineSimModule::GetDebugString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 112 · prototype

```
UE_API bool Chaos::FEngineSimModule::GetDebugString(FString & StringOut) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419542)

<a id="sym-1419843"></a>

## Chaos::FEngineSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 114 · prototype

```
UE_API void Chaos::FEngineSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419541)

<a id="sym-1419844"></a>

## Chaos::FEngineSimModule::GetEngineIdleSpeed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 116 · function

```
float Chaos::FEngineSimModule::GetEngineIdleSpeed() const
```

AST · строки 116–116

```
116 Возвращает EngineIdleSpeed
```

<a id="sym-1419845"></a>

## Chaos::FEngineSimModule::GetEngineTorque

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 117 · prototype

```
float Chaos::FEngineSimModule::GetEngineTorque(float ThrottlePosition,float EngineRPM)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419543)

<a id="sym-1419846"></a>

## Chaos::FEngineSimModule::GetTorqueFromRPM

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 118 · prototype

```
float Chaos::FEngineSimModule::GetTorqueFromRPM(float RPM,bool LimitToIdle=true)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419544)

<a id="sym-1419847"></a>

## Chaos::FEngineSimFactory::FEngineSimFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/EngineModule.h, строка 135 · function

```
Chaos::FEngineSimFactory::FEngineSimFactory()
```

AST · строки 135–135

```
135 Инициализирует — : FSimFactoryModule(TEXT("EngineSimFactory"))
135 Пустое тело функции.
```

<a id="sym-1419848"></a>

## Chaos::FModuleFactoryRegister::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 20 · prototype

```
UE_API FModuleFactoryRegister & Chaos::FModuleFactoryRegister::Get()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419548)

<a id="sym-1419849"></a>

## Chaos::FModuleFactoryRegister::RegisterFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 22 · prototype

```
UE_API void Chaos::FModuleFactoryRegister::RegisterFactory(const FName TypeName,TWeakPtr<IFactoryModule> InFactory)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419549)

<a id="sym-1419850"></a>

## Chaos::FModuleFactoryRegister::RegisterFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 23 · prototype

```
UE_API void Chaos::FModuleFactoryRegister::RegisterFactory(const uint32 TypeNameHash,TWeakPtr<IFactoryModule> InFactory)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419550)

<a id="sym-1419851"></a>

## Chaos::FModuleFactoryRegister::RemoveFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 24 · prototype

```
UE_API void Chaos::FModuleFactoryRegister::RemoveFactory(TWeakPtr<IFactoryModule> InFactory)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419551)

<a id="sym-1419852"></a>

## Chaos::FModuleFactoryRegister::Reset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 25 · prototype

```
UE_API void Chaos::FModuleFactoryRegister::Reset()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419552)

<a id="sym-1419853"></a>

## Chaos::FModuleFactoryRegister::ContainsFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 26 · prototype

```
UE_API bool Chaos::FModuleFactoryRegister::ContainsFactory(const FName TypeName) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419553)

<a id="sym-1419854"></a>

## Chaos::FModuleFactoryRegister::ContainsFactory

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 27 · prototype

```
UE_API bool Chaos::FModuleFactoryRegister::ContainsFactory(const uint32 TypeNameHash) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419554)

<a id="sym-1419855"></a>

## Chaos::FModuleFactoryRegister::GenerateNetData

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 28 · prototype

```
UE_API TSharedPtr<Chaos::FModuleNetData> Chaos::FModuleFactoryRegister::GenerateNetData(const uint32 TypeNameHash,const int32 SimArrayIndex)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419555)

<a id="sym-1419856"></a>

## Chaos::FModuleFactoryRegister::GetModuleHash

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 30 · function

```
uint32 Chaos::FModuleFactoryRegister::GetModuleHash(const FName TypeName)
```

AST · строки 30–34

```
32 Объявляет — uint32 Hash = CityHash32((const char*)TypeName.ToString().GetCharArray().GetData(), sizeof(FString::ElementType) * TypeName.GetStringLength());
33 Возвращает Hash
```

<a id="sym-1419857"></a>

## Chaos::FModuleFactoryRegister::FModuleFactoryRegister

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 37 · prototype

```
Chaos::FModuleFactoryRegister::FModuleFactoryRegister()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419858"></a>

## Chaos::RegisterFactoryHelper

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleFactoryRegister.h, строка 45 · function

```
bool Chaos::RegisterFactoryHelper(Args...args)
```

AST · строки 45–64

```
47 Объявляет — FName SimTypeName = T::StaticSimType();
48 Если (SimTypeName.IsValid() == false)
50   Возвращает false
52 Объявляет — uint32 SimTypeNameHash = FModuleFactoryRegister::GetModuleHash(SimTypeName);
53 Если (FModuleFactoryRegister::Get().ContainsFactory(SimTypeNameHash))
55   Возвращает true
57 Объявляет — static TSharedPtr<T> SharedFactory = MakeShared<T>(args...);
58 Если (SharedFactory.IsValid())
60   Вызывает FModuleFactoryRegister::Get().RegisterFactory(SimTypeNameHash, SharedFactory)
61   Возвращает true
63 Возвращает false
```

<a id="sym-1419859"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogModularInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1419860"></a>

## ModularQuantize::ToCompressedFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 69 · function

```
bool ModularQuantize::ToCompressedFloat(const T InValue,uint32 & OutCompressedFloat)
```

AST · строки 69–99

```
71 Операция — using Details = ModularQuantize::TCompressedFloatDetails<MaxValue, NumBits>;
73 Объявляет — bool clamp = false;
74 Объявляет — int64 ScaledValue;
75 Если (MaxValue > Details::MaxBitValue)
78   Объявляет — const T Scale = T(Details::MaxBitValue) / MaxValue;
79   Записывает в ScaledValue значение FMath::TruncToInt(Scale * InValue)
81 Иначе
84   Объявляет — constexpr int32 Scale = Details::MaxBitValue / MaxValue;
85   Записывает в ScaledValue значение FMath::RoundToInt(Scale * InValue)
88 Объявляет — uint32 Delta = static_cast<uint32>(ScaledValue + Details::Bias);
90 Если (Delta > Details::MaxDelta)
92   Записывает в clamp значение true
93   Записывает в Delta значение static_cast<int32>(Delta) > 0 ? Details::MaxDelta : 0
96 Записывает в OutCompressedFloat значение Delta
98 Возвращает !clamp
```

<a id="sym-1419861"></a>

## ModularQuantize::FromCompressedFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 102 · function

```
bool ModularQuantize::FromCompressedFloat(const uint32 InCompressed,T & OutValue)
```

AST · строки 102–124

```
104 Операция — using Details = ModularQuantize::TCompressedFloatDetails<MaxValue, NumBits>;
106 Объявляет — uint32 Delta = InCompressed;
107 Объявляет — T UnscaledValue = static_cast<T>(static_cast<int32>(Delta) - Details::Bias);
109 Если (MaxValue > Details::MaxBitValue)
112   Объявляет — constexpr T InvScale = MaxValue / (T)Details::MaxBitValue;
113   Записывает в OutValue значение UnscaledValue * InvScale
115 Иначе
117   Объявляет — constexpr int32 Scale = Details::MaxBitValue / MaxValue;
118   Объявляет — constexpr T InvScale = T(1) / (T)Scale;
120   Записывает в OutValue значение UnscaledValue * InvScale
123 Возвращает true
```

<a id="sym-1419862"></a>

## ModularQuantize::WriteCompressedFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 127 · function

```
bool ModularQuantize::WriteCompressedFloat(const T Value,FArchive & Ar)
```

AST · строки 127–137

```
129 Операция — using Details = ModularQuantize::TCompressedFloatDetails<MaxValue, NumBits>;
131 Объявляет — uint32 CompressedValue;
132 Объявляет — bool clamp = ModularQuantize::ToCompressedFloat<MaxValue, NumBits>(Value, CompressedValue);
134 Вызывает Ar.SerializeInt(CompressedValue, Details::SerIntMax)
136 Возвращает !clamp
```

<a id="sym-1419863"></a>

## ModularQuantize::ReadCompressedFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 140 · function

```
bool ModularQuantize::ReadCompressedFloat(T & Value,FArchive & Ar)
```

AST · строки 140–150

```
142 Операция — using Details = ModularQuantize::TCompressedFloatDetails<MaxValue, NumBits>;
144 Объявляет — uint32 CompressedValue;
145 Вызывает Ar.SerializeInt(CompressedValue, Details::SerIntMax)
147 Вызывает ModularQuantize::FromCompressedFloat<MaxValue, NumBits>(CompressedValue, Value)
149 Возвращает true
```

<a id="sym-1419864"></a>

## ModularQuantize::SerializeFixedFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 154 · function

```
bool ModularQuantize::SerializeFixedFloat(double & InOutValue,FArchive & Ar)
```

AST · строки 154–165

```
156 Если (Ar.IsSaving())
158   Объявляет — bool success = true;
159   Обновляет success операцией &= с ModularQuantize::WriteCompressedFloat<MaxValue, NumBits>(InOutValue, Ar)
160   Возвращает success
163 Вызывает ModularQuantize::ReadCompressedFloat<MaxValue, NumBits>(InOutValue, Ar)
164 Возвращает true
```

<a id="sym-1419865"></a>

## ModularQuantize::QuantizeValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 168 · function

```
void ModularQuantize::QuantizeValue(T & Value)
```

AST · строки 168–173

```
170 Объявляет — uint32 CompressedValue = 0;
171 Вызывает ModularQuantize::ToCompressedFloat<MaxValue, NumBits>(Value, CompressedValue)
172 Вызывает ModularQuantize::FromCompressedFloat<MaxValue, NumBits>(CompressedValue, Value)
```

<a id="sym-1419866"></a>

## ModularQuantize::QuantizedIsNearlyEqual

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 176 · function

```
bool ModularQuantize::QuantizedIsNearlyEqual(const T & Left,const T & Right)
```

AST · строки 176–185

```
178 Объявляет — uint32 CompressedValue = 0;
179 Объявляет — T QuantLeft, QuantRight;
180 Вызывает ModularQuantize::ToCompressedFloat<MaxValue, NumBits>(Left, CompressedValue)
181 Вызывает ModularQuantize::FromCompressedFloat<MaxValue, NumBits>(CompressedValue, QuantLeft)
182 Вызывает ModularQuantize::ToCompressedFloat<MaxValue, NumBits>(Right, CompressedValue)
183 Вызывает ModularQuantize::FromCompressedFloat<MaxValue, NumBits>(CompressedValue, QuantRight)
184 Возвращает FMath::IsNearlyEqual(QuantLeft, QuantRight)
```

<a id="sym-1419867"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 200 · prototype

```
FModuleInputValue::FModuleInputValue()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419868"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 201 · prototype

```
FModuleInputValue::FModuleInputValue(const FModuleInputValue &)
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1419869"></a>

## FModuleInputValue::operator =

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 202 · prototype

```
FModuleInputValue & FModuleInputValue::operator =(const FModuleInputValue &)
```

Явное объявление · строки 202–202

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1419870"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 206 · function

```
FModuleInputValue::FModuleInputValue(bool bInValue)
```

AST · строки 206–206

```
206 Инициализирует — : bHasValue(true), Value(FVector::ZeroVector), ValueInt(bInValue), ValueType(EModuleInputValueType::MBoolean)
206 Пустое тело функции.
```

<a id="sym-1419871"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 207 · function

```
FModuleInputValue::FModuleInputValue(MInteger InValue)
```

AST · строки 207–207

```
207 Инициализирует — : bHasValue(true), Value(FVector::ZeroVector), ValueInt(InValue), ValueType(EModuleInputValueType::MInteger)
207 Пустое тело функции.
```

<a id="sym-1419872"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 208 · function

```
FModuleInputValue::FModuleInputValue(MAxis1D InValue)
```

AST · строки 208–208

```
208 Инициализирует — : bHasValue(true), Value(InValue, 0.f, 0.f), ValueInt(0), ValueType(EModuleInputValueType::MAxis1D)
208 Пустое тело функции.
```

<a id="sym-1419873"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 209 · function

```
FModuleInputValue::FModuleInputValue(MAxis2D InValue)
```

AST · строки 209–209

```
209 Инициализирует — : bHasValue(true), Value(InValue.X, InValue.Y, 0.f), ValueInt(0), ValueType(EModuleInputValueType::MAxis2D)
209 Пустое тело функции.
```

<a id="sym-1419874"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 210 · function

```
FModuleInputValue::FModuleInputValue(MAxis3D InValue)
```

AST · строки 210–210

```
210 Инициализирует — : bHasValue(true), Value(InValue), ValueInt(0), ValueType(EModuleInputValueType::MAxis3D)
210 Пустое тело функции.
```

<a id="sym-1419875"></a>

## FModuleInputValue::ReturnQuantized

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 212 · prototype

```
FModuleInputValue FModuleInputValue::ReturnQuantized(EModuleInputQuantizationType InInputQuantizationType) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419570)

<a id="sym-1419876"></a>

## FModuleInputValue::Quantize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 214 · prototype

```
void FModuleInputValue::Quantize(double & InOutValue,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419568)

<a id="sym-1419877"></a>

## FModuleInputValue::SerializeQuantized

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 216 · prototype

```
bool FModuleInputValue::SerializeQuantized(double & InOutValue,FArchive & Ar,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419569)

<a id="sym-1419878"></a>

## FModuleInputValue::FModuleInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 219 · function

```
FModuleInputValue::FModuleInputValue(EModuleInputValueType InValueType)
```

AST · строки 219–224

```
221 Записывает в ValueType значение InValueType
222 Записывает в ValueInt значение 0.0f
223 Записывает в Value значение FVector::ZeroVector
```

<a id="sym-1419879"></a>

## FModuleInputValue::Reset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 227 · function

```
void FModuleInputValue::Reset()
```

AST · строки 227–232

```
229 Записывает в Value значение FVector::ZeroVector
230 Записывает в ValueInt значение 0
231 Записывает в bHasValue значение false
```

<a id="sym-1419880"></a>

## FModuleInputValue::operator +=

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 234 · function

```
FModuleInputValue & FModuleInputValue::operator +=(const FModuleInputValue & Rhs)
```

Границы Ctags · строки 234–242

```
236 Вызывает ensure(ValueType == Rhs.ValueType)
238 Обновляет Value операцией += с Rhs.Value
240 Записывает в ValueType значение FMath::Max(ValueType, Rhs.ValueType)
241 Возвращает *this
```

<a id="sym-1419881"></a>

## operator +

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 244 · function

```
FModuleInputValue operator +(const FModuleInputValue & Lhs,const FModuleInputValue & Rhs)
```

AST · строки 244–251

```
246 Вызывает ensure(Lhs.ValueType == Rhs.ValueType)
248 Объявляет — FModuleInputValue Result(Lhs);
249 Обновляет Result операцией += с Rhs
250 Возвращает Result
```

<a id="sym-1419882"></a>

## FModuleInputValue::operator -=

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 253 · function

```
FModuleInputValue & FModuleInputValue::operator -=(const FModuleInputValue & Rhs)
```

Границы Ctags · строки 253–261

```
255 Вызывает ensure(ValueType == Rhs.ValueType)
257 Обновляет Value операцией -= с Rhs.Value
259 Записывает в ValueType значение FMath::Max(ValueType, Rhs.ValueType)
260 Возвращает *this
```

<a id="sym-1419883"></a>

## operator -

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 263 · function

```
FModuleInputValue operator -(const FModuleInputValue & Lhs,const FModuleInputValue & Rhs)
```

AST · строки 263–270

```
265 Вызывает ensure(Lhs.ValueType == Rhs.ValueType)
267 Объявляет — FModuleInputValue Result(Lhs);
268 Обновляет Result операцией -= с Rhs
269 Возвращает Result
```

<a id="sym-1419884"></a>

## FModuleInputValue::operator *=

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 273 · function

```
FModuleInputValue & FModuleInputValue::operator *=(float Scalar)
```

Границы Ctags · строки 273–280

```
275 Вызывает ensure(ValueType != EModuleInputValueType::MBoolean)
276 Вызывает ensure(ValueType != EModuleInputValueType::MInteger)
278 Обновляет Value операцией *= с Scalar
279 Возвращает *this
```

<a id="sym-1419885"></a>

## operator *

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 282 · function

```
FModuleInputValue operator *(const FModuleInputValue & Lhs,const float Rhs)
```

AST · строки 282–290

```
284 Вызывает ensure(Lhs.GetValueType() != EModuleInputValueType::MBoolean)
285 Вызывает ensure(Lhs.GetValueType() != EModuleInputValueType::MInteger)
287 Объявляет — FModuleInputValue Result(Lhs);
288 Обновляет Result операцией *= с Rhs
289 Возвращает Result
```

<a id="sym-1419886"></a>

## FModuleInputValue::Clamp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 292 · function

```
FModuleInputValue FModuleInputValue::Clamp(const FModuleInputValue & InValue,const float InMin,const float InMax)
```

AST · строки 292–307

```
294 Объявляет — FModuleInputValue OutValue = InValue;
295 Объявляет — float Mag = InValue.GetMagnitude();
297 Если (Mag < InMin)
299   Вызывает OutValue.SetMagnitude(InMin)
301 Иначе
301   Если (Mag > InMax)
303     Вызывает OutValue.SetMagnitude(InMax)
306 Возвращает OutValue
```

<a id="sym-1419887"></a>

## FModuleInputValue::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 311 · function

```
T FModuleInputValue::Get() const
```

AST · строки 311–311

```
311 Операция — static_assert(sizeof(T) == 0, "Unsupported conversion for type");
```

<a id="sym-1419888"></a>

## FModuleInputValue::operator []

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 314 · function

```
float FModuleInputValue::operator [](int32 Index) const
```

Возвращает результат индексирования Value значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Value.

AST · строки 314–314

```
314 Возвращает Value[Index]
```

<a id="sym-1419889"></a>

## FModuleInputValue::IsQuantizedNonZero

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 316 · function

```
bool FModuleInputValue::IsQuantizedNonZero(EModuleInputQuantizationType InInputQuantizationType,float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 316–316

```
316 Возвращает ReturnQuantized(InInputQuantizationType).IsNonZero(Tolerance)
```

<a id="sym-1419890"></a>

## FModuleInputValue::IsNonZero

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 317 · prototype

```
UE_API bool FModuleInputValue::IsNonZero(float Tolerance=KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419563)

<a id="sym-1419891"></a>

## FModuleInputValue::ConvertToType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 320 · function

```
FModuleInputValue & FModuleInputValue::ConvertToType(EModuleInputValueType Type)
```

Границы Ctags · строки 320–328

```
322 Если (ValueType != Type)
324   Вызывает Reset()
325   Записывает в ValueType значение Type
327 Возвращает *this
```

<a id="sym-1419892"></a>

## FModuleInputValue::ConvertToType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 329 · function

```
FModuleInputValue & FModuleInputValue::ConvertToType(const FModuleInputValue & Other)
```

Границы Ctags · строки 329–329

```
329 Возвращает ConvertToType(Other.GetValueType())
```

<a id="sym-1419893"></a>

## FModuleInputValue::GetValueType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 331 · function

```
EModuleInputValueType FModuleInputValue::GetValueType() const
```

AST · строки 331–331

```
331 Возвращает ValueType
```

<a id="sym-1419894"></a>

## FModuleInputValue::GetMagnitudeSq

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 333 · prototype

```
UE_API float FModuleInputValue::GetMagnitudeSq() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419564)

<a id="sym-1419895"></a>

## FModuleInputValue::GetMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 334 · prototype

```
UE_API float FModuleInputValue::GetMagnitude() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419565)

<a id="sym-1419896"></a>

## FModuleInputValue::GetMagnitudeInt

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 335 · prototype

```
UE_API int32 FModuleInputValue::GetMagnitudeInt() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419566)

<a id="sym-1419897"></a>

## FModuleInputValue::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 338 · prototype

```
UE_API void FModuleInputValue::Serialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419571)

Комментарий исходника

```
Serialize values
```

<a id="sym-1419898"></a>

## FModuleInputValue::NetSerialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 339 · prototype

```
UE_API void FModuleInputValue::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419572)

<a id="sym-1419899"></a>

## FModuleInputValue::DeltaNetSerialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 340 · prototype

```
UE_API void FModuleInputValue::DeltaNetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,const FModuleInputValue & PreviousInputValue,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419573)

<a id="sym-1419900"></a>

## FModuleInputValue::Set

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 342 · prototype

```
UE_API void FModuleInputValue::Set(const FModuleInputValue & In)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419574)

<a id="sym-1419901"></a>

## FModuleInputValue::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 344 · prototype

```
UE_API void FModuleInputValue::Lerp(const FModuleInputValue & Min,const FModuleInputValue & Max,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419575)

<a id="sym-1419902"></a>

## FModuleInputValue::Merge

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 346 · prototype

```
UE_API void FModuleInputValue::Merge(const FModuleInputValue & From)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419576)

<a id="sym-1419903"></a>

## FModuleInputValue::Combine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 347 · prototype

```
UE_API void FModuleInputValue::Combine(const FModuleInputValue & With)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419577)

<a id="sym-1419904"></a>

## FModuleInputValue::Average

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 348 · prototype

```
UE_API void FModuleInputValue::Average(const FModuleInputValue & With)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419578)

<a id="sym-1419905"></a>

## FModuleInputValue::Decay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 350 · prototype

```
UE_API void FModuleInputValue::Decay(const float DecayAmount)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419579)

<a id="sym-1419906"></a>

## FModuleInputValue::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 353 · prototype

```
UE_API FString FModuleInputValue::ToString() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419580)

Комментарий исходника

```
Type sensitive debug stringify
```

<a id="sym-1419907"></a>

## FModuleInputValue::SetApplyInputDecay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 356 · function

```
void FModuleInputValue::SetApplyInputDecay(const bool bInApplyInputDecay)
```

Выполняет присваивание bApplyInputDecay из bInApplyInputDecay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–356

```
356 Записывает в bApplyInputDecay значение bInApplyInputDecay
```

<a id="sym-1419908"></a>

## FModuleInputValue::ShouldApplyInputDecay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 357 · function

```
bool FModuleInputValue::ShouldApplyInputDecay() const
```

AST · строки 357–357

```
357 Возвращает bApplyInputDecay
```

<a id="sym-1419909"></a>

## FModuleInputValue::SetInverseInputDecay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 360 · function

```
void FModuleInputValue::SetInverseInputDecay(const bool bInInverseInputDecay)
```

Выполняет присваивание bInverseInputDecay из bInInverseInputDecay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 360–360

```
360 Записывает в bInverseInputDecay значение bInInverseInputDecay
```

<a id="sym-1419910"></a>

## FModuleInputValue::ShouldInverseInputDecay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 361 · function

```
bool FModuleInputValue::ShouldInverseInputDecay() const
```

AST · строки 361–361

```
361 Возвращает bInverseInputDecay
```

<a id="sym-1419911"></a>

## FModuleInputValue::SetClearAfterConsumed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 364 · function

```
void FModuleInputValue::SetClearAfterConsumed(const bool bInClearAfterConsumed)
```

Выполняет присваивание bClearAfterConsumed из bInClearAfterConsumed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–364

```
364 Записывает в bClearAfterConsumed значение bInClearAfterConsumed
```

<a id="sym-1419912"></a>

## FModuleInputValue::ShouldClearAfterConsumed

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 365 · function

```
bool FModuleInputValue::ShouldClearAfterConsumed() const
```

AST · строки 365–365

```
365 Возвращает bClearAfterConsumed
```

<a id="sym-1419913"></a>

## FModuleInputValue::SetMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 368 · prototype

```
void FModuleInputValue::SetMagnitude(float NewSize)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419567)

<a id="sym-1419914"></a>

## FModuleInputValue::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 397 · function

```
bool FModuleInputValue::Get() const
```

Возвращает результат IsNonZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–401

```
400 Возвращает IsNonZero()
```

<a id="sym-1419915"></a>

## FModuleInputValue::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 404 · function

```
FModuleInputValue::MAxis1D FModuleInputValue::Get() const
```

AST · строки 404–407

```
406 Возвращает Value.X
```

<a id="sym-1419916"></a>

## FModuleInputValue::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 410 · function

```
FModuleInputValue::MAxis2D FModuleInputValue::Get() const
```

Возвращает результат MAxis2D с аргументами Value.X, Value.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает MAxis2D(Value.X, Value.Y)
```

<a id="sym-1419917"></a>

## FModuleInputValue::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 416 · function

```
FModuleInputValue::MAxis3D FModuleInputValue::Get() const
```

AST · строки 416–419

```
418 Возвращает Value
```

<a id="sym-1419918"></a>

## FModuleInputValue::Get

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 422 · function

```
FModuleInputValue::MInteger FModuleInputValue::Get() const
```

AST · строки 422–425

```
424 Возвращает ValueInt
```

<a id="sym-1419919"></a>

## FModuleInputConversion::ToBool

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 432 · function

```
bool FModuleInputConversion::ToBool(FModuleInputValue & InValue)
```

AST · строки 432–436

```
434 Вызывает ensure(InValue.GetValueType() == EModuleInputValueType::MBoolean)
435 Возвращает InValue.Get<bool>()
```

<a id="sym-1419920"></a>

## FModuleInputConversion::ToAxis1D

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 438 · function

```
float FModuleInputConversion::ToAxis1D(FModuleInputValue & InValue)
```

AST · строки 438–442

```
440 Вызывает ensure(InValue.GetValueType() == EModuleInputValueType::MAxis1D)
441 Возвращает static_cast<float>(InValue.Get<FModuleInputValue::MAxis1D>())
```

<a id="sym-1419921"></a>

## FModuleInputConversion::ToAxis2D

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 444 · function

```
FVector2D FModuleInputConversion::ToAxis2D(FModuleInputValue & InValue)
```

AST · строки 444–448

```
446 Вызывает ensure(InValue.GetValueType() == EModuleInputValueType::MAxis2D)
447 Возвращает InValue.Get<FModuleInputValue::MAxis2D>()
```

<a id="sym-1419922"></a>

## FModuleInputConversion::ToAxis3D

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 450 · function

```
FVector FModuleInputConversion::ToAxis3D(FModuleInputValue & InValue)
```

AST · строки 450–454

```
452 Вызывает ensure(InValue.GetValueType() == EModuleInputValueType::MAxis3D)
453 Возвращает InValue.Get<FModuleInputValue::MAxis3D>()
```

<a id="sym-1419923"></a>

## FModuleInputConversion::ToInteger

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 456 · function

```
int32 FModuleInputConversion::ToInteger(FModuleInputValue & InValue)
```

AST · строки 456–460

```
458 Вызывает ensure(InValue.GetValueType() == EModuleInputValueType::MInteger)
459 Возвращает InValue.Get<FModuleInputValue::MInteger>()
```

<a id="sym-1419924"></a>

## FModuleInputConversion::ToString

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 462 · function

```
FString FModuleInputConversion::ToString(FModuleInputValue & ActionValue)
```

Возвращает результат ActionValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 462–465

```
464 Возвращает ActionValue.ToString()
```

<a id="sym-1419925"></a>

## UDefaultModularVehicleInputModifier::UDefaultModularVehicleInputModifier

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 475 · function

```
UDefaultModularVehicleInputModifier::UDefaultModularVehicleInputModifier(const class FObjectInitializer & ObjectInitializer)
```

AST · строки 475–477

```
476 Инициализирует — : Super(ObjectInitializer) , RiseRate(5.0f), FallRate(5.0f), InputCurveFunction(EFunctionType::LinearFunction)
477 Пустое тело функции.
```

<a id="sym-1419926"></a>

## UDefaultModularVehicleInputModifier::~UDefaultModularVehicleInputModifier

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 479 · function

```
UDefaultModularVehicleInputModifier::~UDefaultModularVehicleInputModifier()
```

AST · строки 479–481

```
480 Пустое тело функции.
```

<a id="sym-1419927"></a>

## UDefaultModularVehicleInputModifier::InterpInputValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 509 · prototype

```
UE_API FModuleInputValue UDefaultModularVehicleInputModifier::InterpInputValue(float DeltaTime,const FModuleInputValue & CurrentValue,const FModuleInputValue & NewValue) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419581)

Комментарий исходника

```
Change an output value using max rise and fall rates
```

<a id="sym-1419928"></a>

## UDefaultModularVehicleInputModifier::CalcControlFunction

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 510 · prototype

```
UE_API float UDefaultModularVehicleInputModifier::CalcControlFunction(float InputValue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419582)

<a id="sym-1419929"></a>

## FModuleInputSetup::FModuleInputSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 518 · function

```
FModuleInputSetup::FModuleInputSetup()
```

AST · строки 518–524

```
520 Записывает в Type значение EModuleInputValueType::MBoolean
521 Записывает в bApplyInputDecay значение false
522 Записывает в bInverseInputDecay значение false
523 Записывает в bClearAfterConsumed значение false
```

<a id="sym-1419930"></a>

## FModuleInputSetup::FModuleInputSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 526 · function

```
FModuleInputSetup::FModuleInputSetup(const FName & InName,const EModuleInputValueType & InType)
```

AST · строки 526–533

```
527 Инициализирует — : Name(InName) , Type(InType) , bApplyInputDecay(false) , bInverseInputDecay(false) , bClearAfterConsumed(false)
532 Пустое тело функции.
```

<a id="sym-1419931"></a>

## FModuleInputSetup::operator ==

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 535 · function

```
bool FModuleInputSetup::operator ==(const FModuleInputSetup & Rhs) const
```

AST · строки 535–538

```
537 Возвращает (Name == Rhs.Name)
```

<a id="sym-1419932"></a>

## FScopedModuleInputInitializer::FScopedModuleInputInitializer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 561 · function

```
FScopedModuleInputInitializer::FScopedModuleInputInitializer(TArray<struct FModuleInputSetup> & InSetupData)
```

AST · строки 561–564

```
563 Записывает в InitSetupData значение &InSetupData
```

<a id="sym-1419933"></a>

## FScopedModuleInputInitializer::~FScopedModuleInputInitializer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 566 · function

```
FScopedModuleInputInitializer::~FScopedModuleInputInitializer()
```

Выполняет присваивание InitSetupData из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 566–569

```
568 Записывает в InitSetupData значение nullptr
```

<a id="sym-1419934"></a>

## FScopedModuleInputInitializer::HasSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 571 · function

```
bool FScopedModuleInputInitializer::HasSetup()
```

Результат определяет оператор != для левого операнда InitSetupData и правого операнда nullptr.

AST · строки 571–571

```
571 Возвращает InitSetupData != nullptr
```

<a id="sym-1419935"></a>

## FScopedModuleInputInitializer::GetSetup

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 572 · function

```
TArray<struct FModuleInputSetup> * FScopedModuleInputInitializer::GetSetup()
```

AST · строки 572–572

```
572 Возвращает InitSetupData
```

<a id="sym-1419936"></a>

## FModuleInputContainer::FModuleInputContainer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 589 · function

```
FModuleInputContainer::FModuleInputContainer()
```

AST · строки 589–596

```
591 Если (FScopedModuleInputInitializer::HasSetup())
593   Объявляет — FInputNameMap NameMapOut;
594   Вызывает Initialize(*FScopedModuleInputInitializer::GetSetup(), NameMapOut)
```

<a id="sym-1419937"></a>

## FModuleInputContainer::GetNumInputs

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 598 · function

```
int FModuleInputContainer::GetNumInputs() const
```

Возвращает результат InputValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–598

```
598 Возвращает InputValues.Num()
```

<a id="sym-1419938"></a>

## FModuleInputContainer::GetValueAtIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 600 · function

```
FModuleInputValue FModuleInputContainer::GetValueAtIndex(int Index) const
```

Возвращает результат индексирования InputValues значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InputValues.

AST · строки 600–600

```
600 Возвращает InputValues[Index]
```

<a id="sym-1419939"></a>

## FModuleInputContainer::SetValueAtIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 602 · function

```
void FModuleInputContainer::SetValueAtIndex(int Index,const FModuleInputValue & InValue,EModuleInputQuantizationType InInputQuantizationType,bool Quantize=true)
```

AST · строки 602–612

```
604 Если (Quantize)
606   Вызывает InputValues[Index].Set(InValue.ReturnQuantized(InInputQuantizationType))
608 Иначе
610   Вызывает InputValues[Index].Set(InValue)
```

<a id="sym-1419940"></a>

## FModuleInputContainer::AverageValueAtIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 614 · function

```
void FModuleInputContainer::AverageValueAtIndex(int Index,const FModuleInputValue & InValue,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 614–617

```
616 Вызывает InputValues[Index].Average(InValue.ReturnQuantized(InInputQuantizationType))
```

<a id="sym-1419941"></a>

## FModuleInputContainer::MergeValueAtIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 618 · function

```
void FModuleInputContainer::MergeValueAtIndex(int Index,const FModuleInputValue & InValue,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 618–621

```
620 Вызывает InputValues[Index].Merge(InValue.ReturnQuantized(InInputQuantizationType))
```

<a id="sym-1419942"></a>

## FModuleInputContainer::CombineValueAtIndex

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 623 · function

```
void FModuleInputContainer::CombineValueAtIndex(int Index,const FModuleInputValue & InValue,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 623–626

```
625 Вызывает InputValues[Index].Combine(InValue.ReturnQuantized(InInputQuantizationType))
```

<a id="sym-1419943"></a>

## FModuleInputContainer::operator =

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 628 · function

```
FModuleInputContainer & FModuleInputContainer::operator =(const FModuleInputContainer & Other)
```

Границы Ctags · строки 628–640

```
630 Если (&Other != this)
632   Вызывает InputValues.Reset()
634   Если (Other.InputValues.Num())
636     Записывает в InputValues значение Other.InputValues
639 Возвращает *this
```

<a id="sym-1419944"></a>

## FModuleInputContainer::Initialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 642 · prototype

```
UE_API void FModuleInputContainer::Initialize(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419583)

<a id="sym-1419945"></a>

## FModuleInputContainer::ZeroValues

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 644 · prototype

```
UE_API void FModuleInputContainer::ZeroValues()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419584)

<a id="sym-1419946"></a>

## FModuleInputContainer::Serialize

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 646 · prototype

```
UE_API void FModuleInputContainer::Serialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess,EModuleInputQuantizationType InInputQuantizationType)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419585)

<a id="sym-1419947"></a>

## FModuleInputContainer::AddInput

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 648 · prototype

```
UE_API int FModuleInputContainer::AddInput(EModuleInputValueType Type)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419586)

<a id="sym-1419948"></a>

## FModuleInputContainer::RemoveAllInputs

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 650 · prototype

```
UE_API void FModuleInputContainer::RemoveAllInputs()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419587)

<a id="sym-1419949"></a>

## FModuleInputContainer::Lerp

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 652 · prototype

```
UE_API void FModuleInputContainer::Lerp(const FModuleInputContainer & Min,const FModuleInputContainer & Max,float Alpha)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419588)

<a id="sym-1419950"></a>

## FModuleInputContainer::Merge

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 654 · prototype

```
UE_API void FModuleInputContainer::Merge(const FModuleInputContainer & From)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419589)

<a id="sym-1419951"></a>

## FModuleInputContainer::Combine

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 656 · prototype

```
UE_API void FModuleInputContainer::Combine(const FModuleInputContainer & With)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419590)

<a id="sym-1419952"></a>

## FModuleInputContainer::Decay

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 659 · prototype

```
UE_API void FModuleInputContainer::Decay(const float DecayAmount)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419591)

Комментарий исходника

```
Decay input during resimulation by DecayAmount which increases over resimulation frames from 0.0 -> 1.0 when the input is being reused
```

<a id="sym-1419953"></a>

## FModuleInputContainer::ClearConsumedInputs

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 662 · prototype

```
UE_API void FModuleInputContainer::ClearConsumedInputs()
```

[Разбор связанной реализации](symbols-1420.md#sym-1419592)

Комментарий исходника

```
Clear input once it has been consumed if input is marked as sutch. Prevents same input being fed into simulation when the PT tick is running multiple times per GT tick
```

<a id="sym-1419954"></a>

## FModuleInputContainer::AccessInputValues

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 664 · function

```
TArray<FModuleInputValue> & FModuleInputContainer::AccessInputValues()
```

Границы Ctags · строки 664–664

```
664 Возвращает InputValues
```

<a id="sym-1419955"></a>

## FInputInterface::FInputInterface

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 679 · function

```
FInputInterface::FInputInterface(const FInputNameMap & InNameMap,FModuleInputContainer & InValueContainer,EModuleInputQuantizationType InInputQuantizationType)
```

AST · строки 679–684

```
680 Инициализирует — : NameMap(InNameMap) , ValueContainer(InValueContainer) , InputQuantizationType(InInputQuantizationType)
683 Пустое тело функции.
```

<a id="sym-1419956"></a>

## FInputInterface::SetValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 686 · prototype

```
UE_API void FInputInterface::SetValue(const FName & InName,const FModuleInputValue & InValue,bool Quantize=true)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419593)

<a id="sym-1419957"></a>

## FInputInterface::CombineValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 687 · prototype

```
UE_API void FInputInterface::CombineValue(const FName & InName,const FModuleInputValue & InValue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419594)

<a id="sym-1419958"></a>

## FInputInterface::AverageValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 688 · prototype

```
UE_API void FInputInterface::AverageValue(const FName & InName,const FModuleInputValue & InValue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419595)

<a id="sym-1419959"></a>

## FInputInterface::MergeValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 689 · prototype

```
UE_API void FInputInterface::MergeValue(const FName & InName,const FModuleInputValue & InValue)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419596)

<a id="sym-1419960"></a>

## FInputInterface::GetValue

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 690 · prototype

```
UE_API FModuleInputValue FInputInterface::GetValue(const FName & InName) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419597)

<a id="sym-1419961"></a>

## FInputInterface::GetValueType

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 691 · prototype

```
UE_API EModuleInputValueType FInputInterface::GetValueType(const FName & InName) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419598)

<a id="sym-1419962"></a>

## FInputInterface::GetMagnitude

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 692 · prototype

```
UE_API float FInputInterface::GetMagnitude(const FName & InName) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419599)

<a id="sym-1419963"></a>

## FInputInterface::GetMagnitudeInt

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 693 · prototype

```
UE_API int32 FInputInterface::GetMagnitudeInt(const FName & InName) const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419600)

<a id="sym-1419964"></a>

## FInputInterface::InputsNonZero

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 694 · prototype

```
UE_API bool FInputInterface::InputsNonZero() const
```

[Разбор связанной реализации](symbols-1420.md#sym-1419601)

<a id="sym-1419965"></a>

## FInputInterface::GetBool

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 697 · function

```
bool FInputInterface::GetBool(const FName & InName) const
```

AST · строки 697–701

```
699 Объявляет — FModuleInputValue Value = GetValue(InName);
700 Возвращает FModuleInputConversion::ToBool(Value)
```

<a id="sym-1419966"></a>

## FInputInterface::GetInteger

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 702 · function

```
int32 FInputInterface::GetInteger(const FName & InName) const
```

AST · строки 702–706

```
704 Объявляет — FModuleInputValue Value = GetValue(InName);
705 Возвращает FModuleInputConversion::ToInteger(Value)
```

<a id="sym-1419967"></a>

## FInputInterface::GetFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 707 · function

```
double FInputInterface::GetFloat(const FName & InName) const
```

AST · строки 707–711

```
709 Объявляет — FModuleInputValue Value = GetValue(InName);
710 Возвращает FModuleInputConversion::ToAxis1D(Value)
```

<a id="sym-1419968"></a>

## FInputInterface::GetVector2D

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 712 · function

```
FVector2D FInputInterface::GetVector2D(const FName & InName) const
```

AST · строки 712–716

```
714 Объявляет — FModuleInputValue Value = GetValue(InName);
715 Возвращает FModuleInputConversion::ToAxis2D(Value)
```

<a id="sym-1419969"></a>

## FInputInterface::GetVector

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 717 · function

```
FVector FInputInterface::GetVector(const FName & InName) const
```

AST · строки 717–721

```
719 Объявляет — FModuleInputValue Value = GetValue(InName);
720 Возвращает FModuleInputConversion::ToAxis3D(Value)
```

<a id="sym-1419970"></a>

## FInputInterface::SetBool

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 723 · function

```
void FInputInterface::SetBool(const FName & InName,bool InBool)
```

AST · строки 723–728

```
725 Вызывает ensure(GetValueType(InName) == EModuleInputValueType::MBoolean)
726 Объявляет — FModuleInputValue Value(InBool);
727 Вызывает SetValue(InName, Value)
```

<a id="sym-1419971"></a>

## FInputInterface::SetInteger

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 729 · function

```
void FInputInterface::SetInteger(const FName & InName,int32 InInteger)
```

AST · строки 729–734

```
731 Вызывает ensure(GetValueType(InName) == EModuleInputValueType::MInteger)
732 Объявляет — FModuleInputValue Value(InInteger);
733 Вызывает SetValue(InName, Value)
```

<a id="sym-1419972"></a>

## FInputInterface::SetFloat

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 735 · function

```
void FInputInterface::SetFloat(const FName & InName,double InFloat,bool Quantize=false)
```

AST · строки 735–740

```
737 Вызывает ensure(GetValueType(InName) == EModuleInputValueType::MAxis1D)
738 Объявляет — FModuleInputValue Value(InFloat);
739 Вызывает SetValue(InName, Value, Quantize)
```

<a id="sym-1419973"></a>

## FInputInterface::SetVector2D

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 741 · function

```
void FInputInterface::SetVector2D(const FName & InName,const FVector2D & InVector2D,bool Quantize=false)
```

AST · строки 741–745

```
743 Вызывает ensure(GetValueType(InName) == EModuleInputValueType::MAxis2D)
744 Вызывает SetValue(InName, FModuleInputValue(InVector2D), Quantize)
```

<a id="sym-1419974"></a>

## FInputInterface::SetVector

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 746 · function

```
void FInputInterface::SetVector(const FName & InName,const FVector & InVector,bool Quantize=false)
```

AST · строки 746–750

```
748 Вызывает ensure(GetValueType(InName) == EModuleInputValueType::MAxis3D)
749 Вызывает SetValue(InName, FModuleInputValue(InVector), Quantize)
```

<a id="sym-1419975"></a>

## UVehicleInputProducerBase::InitializeContainer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 767 · function

```
void UVehicleInputProducerBase::InitializeContainer(TArray<FModuleInputSetup> & SetupData,FInputNameMap & NameMapOut,EModuleInputQuantizationType InInputQuantizationType)
```

Выполняет присваивание InputQuantizationType из InInputQuantizationType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 767–770

```
769 Записывает в InputQuantizationType значение InInputQuantizationType
```

<a id="sym-1419976"></a>

## UVehicleInputProducerBase::BufferInput

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 773 · function

```
void UVehicleInputProducerBase::BufferInput(const FInputNameMap & InNameMap,const FName InName,const FModuleInputValue & InValue,EModuleInputBufferActionType BufferAction=EModuleInputBufferActionType::Override)
```

AST · строки 773–773

```
773 Пустое тело функции.
```

<a id="sym-1419977"></a>

## UVehicleInputProducerBase::ProduceInput

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 776 · function

```
void UVehicleInputProducerBase::ProduceInput(int32 PhysicsStep,int32 NumSteps,const FInputNameMap & InNameMap,FModuleInputContainer & InOutContainer)
```

AST · строки 776–776

```
776 Пустое тело функции.
```

<a id="sym-1419978"></a>

## UVehicleInputProducerBase::GetTestInputBuffer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 779 · function

```
TArray<FModuleInputContainer> * UVehicleInputProducerBase::GetTestInputBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 779–779

```
779 Возвращает nullptr
```

<a id="sym-1419979"></a>

## UVehicleInputProducerBase::IsLoopingTestInputBuffer

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 782 · function

```
bool UVehicleInputProducerBase::IsLoopingTestInputBuffer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 782–782

```
782 Возвращает false
```

<a id="sym-1419980"></a>

## UVehicleInputProducerBase::GetTestInputStartFrame

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/ModuleInput.h, строка 785 · function

```
int32 UVehicleInputProducerBase::GetTestInputStartFrame()
```

AST · строки 785–785

```
785 Возвращает -1
```

<a id="sym-1419981"></a>

## Chaos::FMotorSettings::FMotorSettings

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/MotorModule.h, строка 19 · function

```
Chaos::FMotorSettings::FMotorSettings()
```

AST · строки 19–25

```
20 Инициализирует — : MaxRPM(1.0f) , MaxTorque(100.0f) , EngineInertia(1.0f)
23 Пустое тело функции.
```

<a id="sym-1419982"></a>

## Chaos::FMotorSimModule::DEFINE_CHAOSSIMTYPENAME

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/MotorModule.h, строка 38 · prototype

```
Chaos::FMotorSimModule::DEFINE_CHAOSSIMTYPENAME(FMotorSimModule)
```

[Одноимённые определения макроса](macros.md#macro-394)

<a id="sym-1419983"></a>

## Chaos::FMotorSimModule::FMotorSimModule

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/MotorModule.h, строка 39 · prototype

```
UE_API Chaos::FMotorSimModule::FMotorSimModule(const FMotorSettings & Settings)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419602)

<a id="sym-1419984"></a>

## Chaos::FMotorSimModule::GetDebugName

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/MotorModule.h, строка 41 · function

```
const FString Chaos::FMotorSimModule::GetDebugName() const
```

Возвращает результат TEXT с аргументами "Motor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает TEXT("Motor")
```

<a id="sym-1419985"></a>

## Chaos::FMotorSimModule::Simulate

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/MotorModule.h, строка 43 · prototype

```
UE_API void Chaos::FMotorSimModule::Simulate(float DeltaTime,const FAllInputs & Inputs,FSimModuleTree & VehicleModuleSystem)
```

[Разбор связанной реализации](symbols-1420.md#sym-1419603)

<a id="sym-1419986"></a>

## Chaos::FPendingModuleAdds::FPendingModuleAdds

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 34 · function

```
Chaos::FPendingModuleAdds::FPendingModuleAdds(int ParentIndexIn,ISimulationModuleBase * NewSimModuleIn)
```

AST · строки 34–35

```
35 Инициализирует — : ParentIndex(ParentIndexIn), NewSimModule(NewSimModuleIn)
35 Пустое тело функции.
```

<a id="sym-1419987"></a>

## Chaos::FPendingModuleDeletions::FPendingModuleDeletions

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 43 · function

```
Chaos::FPendingModuleDeletions::FPendingModuleDeletions(int GuidIn)
```

AST · строки 43–43

```
43 Инициализирует — : Guid(GuidIn)
43 Пустое тело функции.
```

<a id="sym-1419988"></a>

## Chaos::FSimTreeUpdates::AddRoot

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 51 · function

```
int Chaos::FSimTreeUpdates::AddRoot(ISimulationModuleBase * NewSimModuleIn)
```

AST · строки 51–55

```
53 Вызывает NewModules.Add(FPendingModuleAdds(-1, NewSimModuleIn))
54 Возвращает NewModules.Num()-1
```

<a id="sym-1419989"></a>

## Chaos::FSimTreeUpdates::AddNodeBelow

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 57 · function

```
int Chaos::FSimTreeUpdates::AddNodeBelow(int ParentIndex,ISimulationModuleBase * NewSimModuleIn)
```

AST · строки 57–61

```
59 Вызывает NewModules.Add(FPendingModuleAdds(ParentIndex, NewSimModuleIn))
60 Возвращает NewModules.Num() - 1
```

<a id="sym-1419990"></a>

## Chaos::FSimTreeUpdates::RemoveNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 63 · function

```
void Chaos::FSimTreeUpdates::RemoveNode(int Guid)
```

AST · строки 63–66

```
65 Вызывает DeletedModules.Add(FPendingModuleDeletions(Guid))
```

<a id="sym-1419991"></a>

## Chaos::FSimTreeUpdates::ClearUpdates

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 68 · function

```
void Chaos::FSimTreeUpdates::ClearUpdates()
```

AST · строки 68–72

```
70 Вызывает NewModules.Empty()
71 Вызывает DeletedModules.Empty()
```

<a id="sym-1419992"></a>

## Chaos::FSimTreeUpdates::GetNewModules

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 74 · function

```
const TArray<FPendingModuleAdds> & Chaos::FSimTreeUpdates::GetNewModules() const
```

Границы Ctags · строки 74–74

```
74 Возвращает NewModules
```

<a id="sym-1419993"></a>

## Chaos::FSimTreeUpdates::GetDeletedModules

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 75 · function

```
const TArray<FPendingModuleDeletions> & Chaos::FSimTreeUpdates::GetDeletedModules() const
```

Границы Ctags · строки 75–75

```
75 Возвращает DeletedModules
```

<a id="sym-1419994"></a>

## Chaos::FSimTreeUpdates::AccessNewModules

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 77 · function

```
TArray<FPendingModuleAdds> & Chaos::FSimTreeUpdates::AccessNewModules()
```

Границы Ctags · строки 77–77

```
77 Возвращает NewModules
```

<a id="sym-1419995"></a>

## Chaos::FSimTreeUpdates::AccessDeletedModules

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 78 · function

```
TArray<FPendingModuleDeletions> & Chaos::FSimTreeUpdates::AccessDeletedModules()
```

Границы Ctags · строки 78–78

```
78 Возвращает DeletedModules
```

<a id="sym-1419996"></a>

## Chaos::FSimModuleTree::FSimModuleNode::FSimModuleNode

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 104 · function

```
Chaos::FSimModuleTree::FSimModuleNode::FSimModuleNode()
```

AST · строки 104–108

```
105 Инициализирует — : SimModule(nullptr) , Parent(INVALID_IDX)
107 Пустое тело функции.
```

<a id="sym-1419997"></a>

## Chaos::FSimModuleTree::FSimModuleNode::IsValid

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 110 · function

```
bool Chaos::FSimModuleTree::FSimModuleNode::IsValid() const
```

AST · строки 110–110

```
110 Возвращает (SimModule != nullptr)
```

<a id="sym-1419998"></a>

## Chaos::FSimModuleTree::FSimModuleTree

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 120 · function

```
Chaos::FSimModuleTree::FSimModuleTree()
```

AST · строки 120–126

```
122 Записывает в bAnimationEnabled значение true
123 Записывает в bSimulationEnabled значение true
124 Записывает в SimTreeProcessingOrder значение ESimTreeProcessingOrder::LeafFirst
125 Записывает в SimBlackboard значение MakeUnique<FVehicleBlackboard>()
```

<a id="sym-1419999"></a>

## Chaos::FSimModuleTree::~FSimModuleTree

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 128 · function

```
Chaos::FSimModuleTree::~FSimModuleTree()
```

AST · строки 128–132

```
130 Вызывает SimBlackboard.Reset()
131 Вызывает DeleteNodesBelow(0)
```

<a id="sym-1420000"></a>

## Chaos::FSimModuleTree::Reset

Source/Runtime/Experimental/ChaosVehicles/ChaosVehiclesCore/Public/SimModule/SimModuleTree.h, строка 134 · function

```
void Chaos::FSimModuleTree::Reset()
```

Передаёт управление DeleteNodesBelow с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает DeleteNodesBelow(0)
```

