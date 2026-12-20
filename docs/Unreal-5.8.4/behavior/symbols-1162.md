# Записи 1161001–1162000

[По модулям](README.md) · [Предыдущий том](symbols-1161.md) · [Следующий том](symbols-1163.md)

<a id="sym-1161001"></a>

## FSimpleIndexedHandleBase::FSimpleIndexedHandleBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 26 · prototype

```
FSimpleIndexedHandleBase::FSimpleIndexedHandleBase()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161002"></a>

## FSimpleIndexedHandleBase::FSimpleIndexedHandleBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 29 · function

```
FSimpleIndexedHandleBase::FSimpleIndexedHandleBase(int32 InIndex)
```

AST · строки 29–31

```
29 Инициализирует — : Index(InIndex)
30 Пустое тело функции.
```

<a id="sym-1161003"></a>

## FSimpleIndexedHandleBase::operator ==

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 33 · function

```
bool FSimpleIndexedHandleBase::operator ==(const FSimpleIndexedHandleBase & Other) const
```

Результат определяет оператор == для левого операнда Index и правого операнда Other.Index.

AST · строки 33–36

```
35 Возвращает Index == Other.Index
```

<a id="sym-1161004"></a>

## FSimpleIndexedHandleBase::operator !=

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 38 · function

```
bool FSimpleIndexedHandleBase::operator !=(const FSimpleIndexedHandleBase & Other) const
```

AST · строки 38–41

```
40 Возвращает !operator==(Other)
```

<a id="sym-1161005"></a>

## FSimpleIndexedHandleBase::GetIndex

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 44 · function

```
int32 FSimpleIndexedHandleBase::GetIndex() const
```

AST · строки 44–44

```
44 Возвращает Index
```

<a id="sym-1161006"></a>

## FSimpleIndexedHandleBase::IsValid

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 47 · function

```
bool FSimpleIndexedHandleBase::IsValid() const
```

Результат определяет оператор >= для левого операнда Index и правого операнда 0.

AST · строки 47–47

```
47 Возвращает Index >= 0
```

<a id="sym-1161007"></a>

## FSimpleIndexedHandleBase::operator bool

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 54 · function

```
FSimpleIndexedHandleBase::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–54

```
54 Возвращает IsValid()
```

<a id="sym-1161008"></a>

## FSimpleIndexedHandleBase::Invalidate

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 57 · function

```
void FSimpleIndexedHandleBase::Invalidate()
```

Выполняет присваивание Index из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в Index значение INDEX_NONE
```

<a id="sym-1161009"></a>

## FSimpleIndexedHandleBase::SetIndex

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 60 · function

```
void FSimpleIndexedHandleBase::SetIndex(int32 InIndex)
```

Выполняет присваивание Index из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в Index значение InIndex
```

<a id="sym-1161010"></a>

## GetTypeHash

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 65 · function

```
uint32 GetTypeHash(const FSimpleIndexedHandleBase & Handle)
```

AST · строки 65–68

```
67 Возвращает static_cast<uint32>(Handle.GetIndex())
```

<a id="sym-1161011"></a>

## FIndexedHandleBase::FIndexedHandleBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 80 · prototype

```
FIndexedHandleBase::FIndexedHandleBase()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161012"></a>

## FIndexedHandleBase::FIndexedHandleBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 83 · function

```
FIndexedHandleBase::FIndexedHandleBase(int32 InIndex,uint32 InSerialNumber)
```

AST · строки 83–85

```
83 Инициализирует — : FSimpleIndexedHandleBase(InIndex), SerialNumber(InSerialNumber)
84 Пустое тело функции.
```

<a id="sym-1161013"></a>

## FIndexedHandleBase::operator ==

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 87 · function

```
bool FIndexedHandleBase::operator ==(const FIndexedHandleBase & Other) const
```

AST · строки 87–90

```
89 Возвращает FSimpleIndexedHandleBase::operator==(Other) && SerialNumber == Other.SerialNumber
```

<a id="sym-1161014"></a>

## FIndexedHandleBase::operator !=

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 92 · function

```
bool FIndexedHandleBase::operator !=(const FIndexedHandleBase & Other) const
```

AST · строки 92–95

```
94 Возвращает !operator==(Other)
```

<a id="sym-1161015"></a>

## FIndexedHandleBase::GetSerialNumber

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 97 · function

```
uint32 FIndexedHandleBase::GetSerialNumber() const
```

AST · строки 97–97

```
97 Возвращает SerialNumber
```

<a id="sym-1161016"></a>

## FIndexedHandleBase::SetSerialNumber

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 98 · function

```
void FIndexedHandleBase::SetSerialNumber(uint32 InSerialNumber)
```

Выполняет присваивание SerialNumber из InSerialNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–98

```
98 Записывает в SerialNumber значение InSerialNumber
```

<a id="sym-1161017"></a>

## GetTypeHash

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 100 · function

```
uint32 GetTypeHash(const FIndexedHandleBase & Handle)
```

AST · строки 100–103

```
102 Возвращает HashCombine(static_cast<uint32>(Handle.GetIndex()), Handle.GetSerialNumber())
```

<a id="sym-1161018"></a>

## FCompactIndexedHandleBase::FCompactIndexedHandleBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 120 · prototype

```
FCompactIndexedHandleBase::FCompactIndexedHandleBase()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161019"></a>

## FCompactIndexedHandleBase::FCompactIndexedHandleBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 123 · function

```
FCompactIndexedHandleBase::FCompactIndexedHandleBase(const int32 InIndex,const uint32 InSerialNumber)
```

AST · строки 123–130

```
125 Вызывает check(InIndex <= (int32)MAX_int16)
126 Записывает в Index значение (int16)InIndex
128 Вызывает check(InSerialNumber <= (uint32)MAX_uint16)
129 Записывает в SerialNumber значение (uint16)InSerialNumber
```

<a id="sym-1161020"></a>

## FCompactIndexedHandleBase::operator ==

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 132 · function

```
bool FCompactIndexedHandleBase::operator ==(const FCompactIndexedHandleBase & Other) const
```

AST · строки 132–135

```
134 Возвращает Index == Other.Index && SerialNumber == Other.SerialNumber
```

<a id="sym-1161021"></a>

## FCompactIndexedHandleBase::operator !=

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 137 · function

```
bool FCompactIndexedHandleBase::operator !=(const FCompactIndexedHandleBase & Other) const
```

AST · строки 137–140

```
139 Возвращает !operator==(Other)
```

<a id="sym-1161022"></a>

## FCompactIndexedHandleBase::GetIndex

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 143 · function

```
int16 FCompactIndexedHandleBase::GetIndex() const
```

AST · строки 143–143

```
143 Возвращает Index
```

<a id="sym-1161023"></a>

## FCompactIndexedHandleBase::IsValid

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 146 · function

```
bool FCompactIndexedHandleBase::IsValid() const
```

Результат определяет оператор >= для левого операнда Index и правого операнда 0.

AST · строки 146–146

```
146 Возвращает Index >= 0
```

<a id="sym-1161024"></a>

## FCompactIndexedHandleBase::operator bool

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 153 · function

```
FCompactIndexedHandleBase::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–153

```
153 Возвращает IsValid()
```

<a id="sym-1161025"></a>

## FCompactIndexedHandleBase::Invalidate

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 156 · function

```
void FCompactIndexedHandleBase::Invalidate()
```

Выполняет присваивание Index из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в Index значение INDEX_NONE
```

<a id="sym-1161026"></a>

## FCompactIndexedHandleBase::SetIndex

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 159 · function

```
void FCompactIndexedHandleBase::SetIndex(int16 InIndex)
```

Выполняет присваивание Index из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 159–162

```
161 Записывает в Index значение InIndex
```

<a id="sym-1161027"></a>

## FCompactIndexedHandleBase::GetSerialNumber

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 164 · function

```
uint16 FCompactIndexedHandleBase::GetSerialNumber() const
```

AST · строки 164–164

```
164 Возвращает SerialNumber
```

<a id="sym-1161028"></a>

## FCompactIndexedHandleBase::SetSerialNumber

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 165 · function

```
void FCompactIndexedHandleBase::SetSerialNumber(int16 InSerialNumber)
```

Выполняет присваивание SerialNumber из InSerialNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–165

```
165 Записывает в SerialNumber значение InSerialNumber
```

<a id="sym-1161029"></a>

## GetTypeHash

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 167 · function

```
uint32 GetTypeHash(const FCompactIndexedHandleBase & Handle)
```

AST · строки 167–170

```
169 Возвращает (static_cast<uint32>(Handle.GetIndex()) << 16) + static_cast<uint32>(Handle.GetSerialNumber())
```

<a id="sym-1161030"></a>

## FIndexedHandleManagerBase::FIndexedHandleManagerBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 194 · function

```
FIndexedHandleManagerBase::FIndexedHandleManagerBase()
```

AST · строки 194–199

```
196 Ветка препроцессора — #if UE_DO_INDEXED_HANDLE_MANAGER_ID
197   Записывает в ManagerID значение ManagerIDCounter.fetch_add(1)
```

<a id="sym-1161031"></a>

## FIndexedHandleManagerBase::GetNextHandle

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 201 · function

```
TIndexedHandle FIndexedHandleManagerBase::GetNextHandle()
```

AST · строки 201–225

```
203 Объявляет — TIndexedHandle* Handle = nullptr;
206 Если (FreeHandleIndices.Num() == 0)
208   Вызывает checkf(Handles.Num() <= static_cast<typename FHandleArray::SizeType>(TNumericLimits<TIndexType>::Max()), TEXT("Handles are overflowing the numeric limits of the handle TIndexType!"))
209   Записывает в Handle значение &Handles.Emplace_GetRef(Handles.Num(), SerialNumberCounter.fetch_add(1))
211 Иначе
213   Объявляет — const TIndexType Idx = FreeHandleIndices.Pop();
214   Записывает в Handle значение &Handles[Idx]
215   Вызывает checkf(!Handle->IsValid(), TEXT("Free handle must be set invalid before reuse"))
216   Вызывает Handle->SetIndex(Idx)
217   Вызывает Handle->SetSerialNumber(SerialNumberCounter.fetch_add(1))
220 Ветка препроцессора — #if UE_DO_INDEXED_HANDLE_MANAGER_ID
221   Записывает в Handle->ManagerID значение ManagerID
224 Возвращает *Handle
```

<a id="sym-1161032"></a>

## FIndexedHandleManagerBase::RemoveHandle

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 227 · function

```
bool FIndexedHandleManagerBase::RemoveHandle(TIndexedHandle IndexedHandle)
```

AST · строки 227–251

```
229 Объявляет — const bool bIsValid = IsValidHandle(IndexedHandle);
231 Если (ensureMsgf(bIsValid, TEXT("Trying to Remove Invalid Handle with Index %d, Serial Number %d"), IndexedHandle.GetIndex(), IndexedHandle.GetSerialNumber()))
233   Если (bOptimizeHandleReuse)
235     Объявляет — const TIndexType Idx = IndexedHandle.GetIndex();
236     Объявляет — const int32 InsertPosition = Algo::LowerBound(FreeHandleIndices, Idx, [](const TIndexType& Lhs, const TIndexType& Rhs) {return Lhs > Rhs;});
237     Вызывает FreeHandleIndices.Insert(Idx, InsertPosition)
239   Иначе
241     Вызывает FreeHandleIndices.Add(IndexedHandle.GetIndex())
244   Вызывает Handles[IndexedHandle.GetIndex()].Invalidate()
247   Вызывает Handles[IndexedHandle.GetIndex()].SetSerialNumber(SerialNumberCounter.fetch_add(1))
250 Возвращает bIsValid
```

<a id="sym-1161033"></a>

## FIndexedHandleManagerBase::RemoveHandle::__anon1e76db680102

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 236 · function

```
FIndexedHandleManagerBase::RemoveHandle::__anon1e76db680102(const TIndexType& Lhs, const TIndexType& Rhs)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — []
236 Возвращает Lhs > Rhs
```

<a id="sym-1161034"></a>

## FIndexedHandleManagerBase::IsValidHandle

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 253 · function

```
bool FIndexedHandleManagerBase::IsValidHandle(TIndexedHandle IndexedHandle) const
```

AST · строки 253–265

```
255 Ветка препроцессора — #if UE_DO_INDEXED_HANDLE_MANAGER_ID
256   Если (!ensureMsgf(ManagerID == IndexedHandle.ManagerID, TEXT("ManagerID %d does not match IndexedHandle.ManagerID %d, handles must only be used by the same manager they were created by!"), ManagerID, IndexedHandle.ManagerID))
258     Возвращает false
262 Возвращает ((IndexedHandle.GetIndex() >= 0) && (IndexedHandle.GetIndex() < Handles.Num()) && (IndexedHandle.GetSerialNumber() == Handles[IndexedHandle.GetIndex()].GetSerialNumber()) && (IndexedHandle.GetIndex() == Handles[IndexedHandle.GetIndex()].GetIndex()))
```

<a id="sym-1161035"></a>

## FIndexedHandleManagerBase::GetHandles

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 267 · function

```
const TArray<TIndexedHandle> & FIndexedHandleManagerBase::GetHandles() const
```

Границы Ctags · строки 267–267

```
267 Возвращает Handles
```

<a id="sym-1161036"></a>

## FIndexedHandleManagerBase::CalcNumUsedHandles

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 270 · function

```
int32 FIndexedHandleManagerBase::CalcNumUsedHandles() const
```

AST · строки 270–270

```
270 Возвращает Handles.Num() - FreeHandleIndices.Num()
```

<a id="sym-1161037"></a>

## FIndexedHandleManagerBase::FIndexedHandleManagerBase

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 273 · prototype

```
FIndexedHandleManagerBase::FIndexedHandleManagerBase(const FIndexedHandleManagerBase & Other)
```

Явное объявление · строки 273–273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161038"></a>

## FIndexedHandleManagerBase::operator =

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 275 · function

```
FIndexedHandleManagerBase & FIndexedHandleManagerBase::operator =(const FIndexedHandleManagerBase & Other)
```

Границы Ctags · строки 275–286

```
277 Записывает в Handles значение Other.Handles
278 Записывает в FreeHandleIndices значение Other.FreeHandleIndices
281 Ветка препроцессора — #if UE_DO_INDEXED_HANDLE_MANAGER_ID
283   Записывает в ManagerID значение ManagerIDCounter.fetch_add(1)
285 Возвращает *this
```

<a id="sym-1161039"></a>

## FIndexedHandleManagerBase::ShrinkHandles

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 291 · function

```
int32 FIndexedHandleManagerBase::ShrinkHandles()
```

AST · строки 291–299

```
293 Цикл с условием — while (Handles.Num() > 0 && FreeHandleIndices.Num() > 0 && FreeHandleIndices.Remove(Handles.Num() - 1))
295   Вызывает Handles.Pop(EAllowShrinking::No)
298 Возвращает Handles.Num()
```

<a id="sym-1161040"></a>

## FIndexedHandleManagerBase::Reset

Source/Runtime/AIModule/Public/IndexedHandle.h, строка 302 · function

```
void FIndexedHandleManagerBase::Reset()
```

AST · строки 302–307

```
304 Вызывает Handles.Reset()
305 Вызывает FreeHandleIndices.Reset()
```

<a id="sym-1161041"></a>

## FSequentialIDBase::FSequentialIDBase

Source/Runtime/AIModule/Public/SequentialID.h, строка 12 · prototype

```
FSequentialIDBase::FSequentialIDBase()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161042"></a>

## FSequentialIDBase::FSequentialIDBase

Source/Runtime/AIModule/Public/SequentialID.h, строка 14 · function

```
FSequentialIDBase::FSequentialIDBase(uint32 InID)
```

AST · строки 14–14

```
14 Инициализирует — : Value(InID)
14 Пустое тело функции.
```

<a id="sym-1161043"></a>

## FSequentialIDBase::operator ==

Source/Runtime/AIModule/Public/SequentialID.h, строка 16 · function

```
bool FSequentialIDBase::operator ==(const FSequentialIDBase & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 16–16

```
16 Возвращает Value == Other.Value
```

<a id="sym-1161044"></a>

## FSequentialIDBase::operator !=

Source/Runtime/AIModule/Public/SequentialID.h, строка 17 · function

```
bool FSequentialIDBase::operator !=(const FSequentialIDBase & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 17–17

```
17 Возвращает Value != Other.Value
```

<a id="sym-1161045"></a>

## FSequentialIDBase::IsValid

Source/Runtime/AIModule/Public/SequentialID.h, строка 19 · function

```
bool FSequentialIDBase::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidID.

AST · строки 19–19

```
19 Возвращает Value != InvalidID
```

<a id="sym-1161046"></a>

## FSequentialIDBase::IsInvalid

Source/Runtime/AIModule/Public/SequentialID.h, строка 20 · function

```
bool FSequentialIDBase::IsInvalid() const
```

Результат определяет оператор == для левого операнда Value и правого операнда InvalidID.

AST · строки 20–20

```
20 Возвращает Value == InvalidID
```

<a id="sym-1161047"></a>

## FSequentialIDBase::Invalidate

Source/Runtime/AIModule/Public/SequentialID.h, строка 22 · function

```
void FSequentialIDBase::Invalidate()
```

Выполняет присваивание Value из InvalidID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в Value значение InvalidID
```

<a id="sym-1161048"></a>

## FSequentialIDBase::GetValue

Source/Runtime/AIModule/Public/SequentialID.h, строка 24 · function

```
uint32 FSequentialIDBase::GetValue() const
```

AST · строки 24–24

```
24 Возвращает Value
```

<a id="sym-1161049"></a>

## FSequentialIDBase::Describe

Source/Runtime/AIModule/Public/SequentialID.h, строка 26 · function

```
FString FSequentialIDBase::Describe() const
```

AST · строки 26–26

```
26 Возвращает FString::Printf(TEXT("Id[%d]"), Value)
```

<a id="sym-1161050"></a>

## GetTypeHash

Source/Runtime/AIModule/Public/SequentialID.h, строка 28 · function

```
uint32 GetTypeHash(const FSequentialIDBase & SequentialID)
```

Возвращает результат SequentialID.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает SequentialID.GetValue()
```

<a id="sym-1161051"></a>

## FGridSize2D::FGridSize2D

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 14 · function

```
FGridSize2D::FGridSize2D(uint32 InWidth=0,uint32 InHeight=0)
```

AST · строки 14–17

```
15 Инициализирует — : Width(InWidth), Height(InHeight)
16 Пустое тело функции.
```

<a id="sym-1161052"></a>

## FGridSize2D::operator ==

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 19 · function

```
bool FGridSize2D::operator ==(const FGridSize2D & Other) const
```

AST · строки 19–22

```
21 Возвращает Width == Other.Width && Height == Other.Height
```

<a id="sym-1161053"></a>

## TSimpleCellGrid::TSimpleCellGrid

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 41 · function

```
TSimpleCellGrid::TSimpleCellGrid()
```

AST · строки 41–47

```
42 Инициализирует — : GridCellSize(0.0f) , WorldBounds(ForceInitToZero) , Origin(FLT_MAX) , BoundsSize(0)
46 Пустое тело функции.
```

<a id="sym-1161054"></a>

## TSimpleCellGrid::Init

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 54 · function

```
bool TSimpleCellGrid::Init(const float InCellSize,const FBox & Bounds)
```

AST · строки 54–75

```
56 Если (InCellSize <= 0.0f || !Bounds.IsValid)
58   Возвращает false
61 Записывает в GridCellSize значение InCellSize
63 Объявляет — const FVector RealBoundsSize = Bounds.GetSize();
64 Записывает в GridSize значение FGridSize2D(IntCastChecked<uint32>(FMath::CeilToInt(RealBoundsSize.X / InCellSize)), IntCastChecked<uint32>(FMath::CeilToInt(RealBoundsSize.Y / InCellSize)))
65 Записывает в BoundsSize значение FVector(GridSize.Width * InCellSize, GridSize.Height * InCellSize, RealBoundsSize.Z)
66 Записывает в Origin значение FVector(Bounds.Min.X, Bounds.Min.Y, (Bounds.Min.Z + Bounds.Max.Z) * 0.5f)
67 Вызывает UpdateWorldBounds()
69 Объявляет — const uint64 TempCellCount = GridSize.Width * GridSize.Height;
70 Объявляет — const typename TArray<FCellType>::SizeType CellCount = FMath::Min(TempCellCount, (uint64)TNumericLimits<typename TArray<FCellType>::SizeType>::Max());
71 Вызывает ensureMsgf(CellCount == TempCellCount, TEXT("Grid width and height are too big."))
72 Вызывает Cells.AddDefaulted(CellCount)
74 Возвращает true
```

<a id="sym-1161055"></a>

## TSimpleCellGrid::Init

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 84 · function

```
bool TSimpleCellGrid::Init(const float InCellSize,const FGridSize2D & InGridSize,const FVector & InOrigin,const float VerticalBoundSize)
```

AST · строки 84–103

```
86 Если (InCellSize < 0 || InGridSize.Height == 0 || InGridSize.Width == 0 || VerticalBoundSize < 0)
88   Возвращает false
91 Записывает в GridCellSize значение InCellSize
92 Записывает в GridSize значение InGridSize
93 Записывает в BoundsSize значение FVector(GridSize.Width * InCellSize, GridSize.Height * InCellSize, VerticalBoundSize)
94 Записывает в Origin значение InOrigin
95 Вызывает UpdateWorldBounds()
97 Объявляет — const uint64 TempCellCount = GridSize.Width * GridSize.Height;
98 Объявляет — const typename TArray<FCellType>::SizeType CellCount = FMath::Min(TempCellCount, (uint64)TNumericLimits<typename TArray<FCellType>::SizeType>::Max());
99 Вызывает ensureMsgf(CellCount == TempCellCount, TEXT("Grid width and height are too big."))
100 Вызывает Cells.AddDefaulted(CellCount)
102 Возвращает true
```

<a id="sym-1161056"></a>

## TSimpleCellGrid::SetVerticalInterval

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 106 · function

```
void TSimpleCellGrid::SetVerticalInterval(const FFloatInterval & VerticalInterval)
```

AST · строки 106–114

```
108 Если (VerticalInterval.IsValid())
110   Записывает в BoundsSize.Z значение VerticalInterval.Size()
111   Записывает в Origin.Z значение VerticalInterval.Interpolate(0.5)
112   Вызывает UpdateWorldBounds()
```

<a id="sym-1161057"></a>

## TSimpleCellGrid::UpdateWorldBounds

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 116 · function

```
void TSimpleCellGrid::UpdateWorldBounds()
```

AST · строки 116–119

```
118 Записывает в WorldBounds значение FBox(Origin - FVector(0, 0, BoundsSize.Z / 2), Origin + FVector(BoundsSize.X, BoundsSize.Y, BoundsSize.Z / 2))
```

<a id="sym-1161058"></a>

## TSimpleCellGrid::IsValid

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 121 · function

```
bool TSimpleCellGrid::IsValid() const
```

AST · строки 121–124

```
123 Возвращает Cells.Num() && GridCellSize > 0
```

<a id="sym-1161059"></a>

## TSimpleCellGrid::IsValidIndex

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 126 · function

```
bool TSimpleCellGrid::IsValidIndex(const int32 CellIndex) const
```

Возвращает результат Cells.IsValidIndex с аргументами CellIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Cells.IsValidIndex(CellIndex)
```

<a id="sym-1161060"></a>

## TSimpleCellGrid::IsValidCoord

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 131 · function

```
bool TSimpleCellGrid::IsValidCoord(int32 LocationX,int32 LocationY) const
```

AST · строки 131–134

```
133 Возвращает (LocationX >= 0) && (LocationX < (int32)GridSize.Width) && (LocationY >= 0) && (LocationY < (int32)GridSize.Height)
```

<a id="sym-1161061"></a>

## TSimpleCellGrid::IsValidCoord

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 136 · function

```
bool TSimpleCellGrid::IsValidCoord(const FIntVector & CellCoords) const
```

Возвращает результат IsValidCoord с аргументами CellCoords.X, CellCoords.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает IsValidCoord(CellCoords.X, CellCoords.Y)
```

<a id="sym-1161062"></a>

## TSimpleCellGrid::GetAllocatedSize

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 141 · function

```
uint32 TSimpleCellGrid::GetAllocatedSize() const
```

AST · строки 141–144

```
143 Возвращает IntCastChecked<uint32>(Cells.GetAllocatedSize())
```

<a id="sym-1161063"></a>

## TSimpleCellGrid::GetCellCoordsUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 147 · function

```
FIntVector TSimpleCellGrid::GetCellCoordsUnsafe(const FVector & WorldLocation) const
```

AST · строки 147–153

```
149 Возвращает FIntVector( IntCastChecked<int32>(FMath::TruncToInt((WorldLocation.X - Origin.X) / GridCellSize)), IntCastChecked<int32>(FMath::TruncToInt((WorldLocation.Y - Origin.Y) / GridCellSize)), 0)
```

<a id="sym-1161064"></a>

## TSimpleCellGrid::GetCellCoords

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 156 · function

```
FIntVector TSimpleCellGrid::GetCellCoords(const FVector & WorldLocation) const
```

AST · строки 156–160

```
158 Объявляет — const FIntVector UnsafeCoords = GetCellCoordsUnsafe(WorldLocation);
159 Возвращает FIntVector(FMath::Clamp(UnsafeCoords.X, 0, (int32)GridSize.Width - 1), FMath::Clamp(UnsafeCoords.Y, 0, (int32)GridSize.Height - 1), 0)
```

<a id="sym-1161065"></a>

## TSimpleCellGrid::GetCellCoordX

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 163 · function

```
int32 TSimpleCellGrid::GetCellCoordX(int32 CellIndex) const
```

AST · строки 163–166

```
165 Возвращает CellIndex / GridSize.Height
```

<a id="sym-1161066"></a>

## TSimpleCellGrid::GetCellCoordY

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 169 · function

```
int32 TSimpleCellGrid::GetCellCoordY(int32 CellIndex) const
```

AST · строки 169–172

```
171 Возвращает CellIndex % GridSize.Height
```

<a id="sym-1161067"></a>

## TSimpleCellGrid::GetCellCoords

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 175 · function

```
FIntVector TSimpleCellGrid::GetCellCoords(int32 CellIndex) const
```

AST · строки 175–178

```
177 Возвращает FIntVector(GetCellCoordX(CellIndex), GetCellCoordY(CellIndex), 0)
```

<a id="sym-1161068"></a>

## TSimpleCellGrid::GetCellIndexUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 181 · function

```
int32 TSimpleCellGrid::GetCellIndexUnsafe(const FVector & WorldLocation) const
```

AST · строки 181–185

```
183 Объявляет — const FIntVector CellCoords = GetCellCoordsUnsafe(WorldLocation);
184 Возвращает GetCellIndexUnsafe(CellCoords.X, CellCoords.Y)
```

<a id="sym-1161069"></a>

## TSimpleCellGrid::GetCellIndexUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 188 · function

```
int32 TSimpleCellGrid::GetCellIndexUnsafe(const FIntVector & CellCoords) const
```

Возвращает результат GetCellIndexUnsafe с аргументами CellCoords.X, CellCoords.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает GetCellIndexUnsafe(CellCoords.X, CellCoords.Y)
```

<a id="sym-1161070"></a>

## TSimpleCellGrid::GetCellIndexUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 194 · function

```
int32 TSimpleCellGrid::GetCellIndexUnsafe(int32 LocationX,int32 LocationY) const
```

AST · строки 194–197

```
196 Возвращает (LocationX * GridSize.Height) + LocationY
```

<a id="sym-1161071"></a>

## TSimpleCellGrid::GetCellIndex

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 200 · function

```
int32 TSimpleCellGrid::GetCellIndex(int32 LocationX,int32 LocationY) const
```

AST · строки 200–203

```
202 Возвращает IsValidCoord(LocationX, LocationY) ? GetCellIndexUnsafe(LocationX, LocationY) : INDEX_NONE
```

<a id="sym-1161072"></a>

## TSimpleCellGrid::GetCellIndex

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 206 · function

```
int32 TSimpleCellGrid::GetCellIndex(const FVector & WorldLocation) const
```

AST · строки 206–210

```
208 Объявляет — const FIntVector CellCoords = GetCellCoordsUnsafe(WorldLocation);
209 Возвращает GetCellIndex(CellCoords.X, CellCoords.Y)
```

<a id="sym-1161073"></a>

## TSimpleCellGrid::GetWorldCellBox

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 213 · function

```
FBox TSimpleCellGrid::GetWorldCellBox(int32 CellIndex) const
```

AST · строки 213–216

```
215 Возвращает GetWorldCellBox(GetCellCoordX(CellIndex), GetCellCoordY(CellIndex))
```

<a id="sym-1161074"></a>

## TSimpleCellGrid::GetWorldCellBox

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 219 · function

```
FBox TSimpleCellGrid::GetWorldCellBox(int32 LocationX,int32 LocationY) const
```

AST · строки 219–225

```
221 Возвращает FBox( Origin + FVector(LocationX * GridCellSize, LocationY * GridCellSize, -BoundsSize.Z * 0.5f), Origin + FVector((LocationX + 1) * GridCellSize, (LocationY + 1) * GridCellSize, BoundsSize.Z * 0.5f) )
```

<a id="sym-1161075"></a>

## TSimpleCellGrid::GetWorldCellBox2D

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 228 · function

```
FBox2D TSimpleCellGrid::GetWorldCellBox2D(int32 CellIndex) const
```

AST · строки 228–231

```
230 Возвращает GetWorldCellBox2D(GetCellCoordX(CellIndex), GetCellCoordY(CellIndex))
```

<a id="sym-1161076"></a>

## TSimpleCellGrid::GetWorldCellBox2D

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 234 · function

```
FBox2D TSimpleCellGrid::GetWorldCellBox2D(int32 LocationX,int32 LocationY) const
```

AST · строки 234–240

```
236 Возвращает FBox2D( FVector2D(Origin) + FVector2D(LocationX * GridCellSize, LocationY * GridCellSize), FVector2D(Origin) + FVector2D((LocationX + 1) * GridCellSize, (LocationY + 1) * GridCellSize) )
```

<a id="sym-1161077"></a>

## TSimpleCellGrid::GetWorldCellRectangleBox

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 243 · function

```
FBox TSimpleCellGrid::GetWorldCellRectangleBox(const FIntRect & CellRect) const
```

AST · строки 243–249

```
245 Возвращает FBox( Origin + FVector(CellRect.Min.X * GridCellSize, CellRect.Min.Y * GridCellSize, -BoundsSize.Z * 0.5f), Origin + FVector((CellRect.Max.X+1) * GridCellSize, (CellRect.Max.Y+1) * GridCellSize, BoundsSize.Z * 0.5f) )
```

<a id="sym-1161078"></a>

## TSimpleCellGrid::GetCellRectangleFromBox

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 252 · function

```
FIntRect TSimpleCellGrid::GetCellRectangleFromBox(const FBox & WorldBox) const
```

AST · строки 252–262

```
254 Если (!WorldBox.IsValid)
256   Возвращает FIntRect()
259 Объявляет — const FIntVector CellMin = GetCellCoordsUnsafe(WorldBox.Min);
260 Объявляет — const FIntVector CellMax = GetCellCoordsUnsafe(WorldBox.Max);
261 Возвращает FIntRect(CellMin.X, CellMin.Y, CellMax.X, CellMax.Y)
```

<a id="sym-1161079"></a>

## TSimpleCellGrid::GetGridRectangle

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 265 · function

```
FIntRect TSimpleCellGrid::GetGridRectangle() const
```

Возвращает результат FIntRect с аргументами 0, 0, GridSize.Width-1, GridSize.Height-1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает FIntRect(0, 0, GridSize.Width-1, GridSize.Height-1)
```

<a id="sym-1161080"></a>

## TSimpleCellGrid::GetWorldCellCenter

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 270 · function

```
FVector TSimpleCellGrid::GetWorldCellCenter(int32 CellIndex) const
```

AST · строки 270–273

```
272 Возвращает GetWorldCellCenter(GetCellCoordX(CellIndex), GetCellCoordY(CellIndex))
```

<a id="sym-1161081"></a>

## TSimpleCellGrid::GetWorldCellCenter

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 275 · function

```
FVector TSimpleCellGrid::GetWorldCellCenter(int32 LocationX,int32 LocationY) const
```

AST · строки 275–278

```
277 Возвращает Origin + FVector((LocationX + 0.5f) * GridCellSize, (LocationY + 0.5f) * GridCellSize, 0)
```

<a id="sym-1161082"></a>

## TSimpleCellGrid::GetCellAtWorldLocationUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 280 · function

```
const FCellType & TSimpleCellGrid::GetCellAtWorldLocationUnsafe(const FVector & WorldLocation) const
```

Границы Ctags · строки 280–284

```
282 Объявляет — const int32 CellIndex = GetCellIndexUnsafe(WorldLocation);
283 Возвращает Cells[CellIndex]
```

<a id="sym-1161083"></a>

## TSimpleCellGrid::GetCellAtWorldLocation

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 286 · function

```
const FCellType & TSimpleCellGrid::GetCellAtWorldLocation(const FVector & WorldLocation) const
```

Границы Ctags · строки 286–291

```
288 Объявляет — static FCellType InvalidCellInstance = FCellType(InvalidCellValue);
289 Объявляет — const int32 CellIndex = GetCellIndex(WorldLocation);
290 Возвращает (CellIndex == INDEX_NONE) ? InvalidCellInstance : Cells[CellIndex]
```

<a id="sym-1161084"></a>

## TSimpleCellGrid::operator []

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 293 · function

```
FCellType & TSimpleCellGrid::operator [](int32 CellIndex)
```

Возвращает результат индексирования Cells значением CellIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Cells.

Границы Ctags · строки 293–293

```
293 Возвращает Cells[CellIndex]
```

<a id="sym-1161085"></a>

## TSimpleCellGrid::operator []

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 294 · function

```
const FCellType & TSimpleCellGrid::operator [](int32 CellIndex) const
```

Возвращает результат индексирования Cells значением CellIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Cells.

Границы Ctags · строки 294–294

```
294 Возвращает Cells[CellIndex]
```

<a id="sym-1161086"></a>

## TSimpleCellGrid::GetCellAtIndexUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 296 · function

```
FCellType & TSimpleCellGrid::GetCellAtIndexUnsafe(int32 CellIndex)
```

Границы Ctags · строки 296–296

```
296 Возвращает Cells.GetData()[CellIndex]
```

<a id="sym-1161087"></a>

## TSimpleCellGrid::GetCellAtIndexUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 297 · function

```
const FCellType & TSimpleCellGrid::GetCellAtIndexUnsafe(int32 CellIndex) const
```

Границы Ctags · строки 297–297

```
297 Возвращает Cells.GetData()[CellIndex]
```

<a id="sym-1161088"></a>

## TSimpleCellGrid::GetCellAtCoordsUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 299 · function

```
FCellType & TSimpleCellGrid::GetCellAtCoordsUnsafe(int32 LocationX,int32 LocationY)
```

Границы Ctags · строки 299–299

```
299 Возвращает GetCellAtIndexUnsafe(GetCellIndexUnsafe(LocationX, LocationY))
```

<a id="sym-1161089"></a>

## TSimpleCellGrid::GetCellAtCoordsUnsafe

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 300 · function

```
const FCellType & TSimpleCellGrid::GetCellAtCoordsUnsafe(int32 LocationX,int32 LocationY) const
```

Границы Ctags · строки 300–300

```
300 Возвращает GetCellAtIndexUnsafe(GetCellIndexUnsafe(LocationX, LocationY))
```

<a id="sym-1161090"></a>

## TSimpleCellGrid::GetCellsCount

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 302 · function

```
int32 TSimpleCellGrid::GetCellsCount() const
```

Возвращает результат Cells.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает Cells.Num()
```

<a id="sym-1161091"></a>

## TSimpleCellGrid::Num

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 307 · function

```
int32 TSimpleCellGrid::Num() const
```

Возвращает результат Cells.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает Cells.Num()
```

<a id="sym-1161092"></a>

## TSimpleCellGrid::Serialize

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 312 · function

```
void TSimpleCellGrid::Serialize(FArchive & Ar)
```

AST · строки 312–363

```
314 Объявляет — uint32 VersionNum = MAX_uint32;
315 Операция — Ar << VersionNum
317 Если (Ar.IsLoading())
319   Если (VersionNum == MAX_uint32)
321     Операция — Ar << GridCellSize
323   Иначе
325     Записывает в GridCellSize значение VersionNum * 1.0f
328 Иначе
330   Операция — Ar << GridCellSize
333 Операция — Ar << Origin
334 Операция — Ar << BoundsSize
335 Операция — Ar << GridSize.Width << GridSize.Height
337 Вызывает UpdateWorldBounds()
339 Если (VersionNum == MAX_uint32)
341   Операция — Ar << Cells
343 Иначе
345   Объявляет — uint32 DataBytesCount = GetAllocatedSize();
346   Операция — Ar << DataBytesCount
348   Если (DataBytesCount > 0)
350     Если (Ar.IsLoading())
352       Объявляет — const uint64 TempCellCount = GridSize.Width * GridSize.Height;
353       Объявляет — const typename TArray<FCellType>::SizeType CellCount = FMath::Min(TempCellCount, (uint64)TNumericLimits<typename TArray<FCellType>::SizeType>::Max());
354       Вызывает ensureMsgf(CellCount == TempCellCount, TEXT("Grid width and height are too big."))
355       Вызывает Cells.SetNum(CellCount)
357       Записывает в DataBytesCount значение FMath::Clamp(DataBytesCount, 0, CellCount * sizeof(FCellType))
360     Вызывает Ar.Serialize(Cells.GetData(), DataBytesCount)
```

<a id="sym-1161093"></a>

## TSimpleCellGrid::AllocateMemory

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 365 · function

```
void TSimpleCellGrid::AllocateMemory()
```

Передаёт управление Cells.SetNum с аргументами GridSize.Width * GridSize.Height. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает Cells.SetNum(GridSize.Width * GridSize.Height)
```

<a id="sym-1161094"></a>

## TSimpleCellGrid::FreeMemory

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 370 · function

```
void TSimpleCellGrid::FreeMemory()
```

Передаёт управление Cells.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает Cells.Empty()
```

<a id="sym-1161095"></a>

## TSimpleCellGrid::Zero

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 375 · function

```
void TSimpleCellGrid::Zero()
```

AST · строки 375–379

```
377 Вызывает Cells.Reset()
378 Вызывает Cells.AddZeroed(GridSize.Width * GridSize.Height)
```

<a id="sym-1161096"></a>

## TSimpleCellGrid::CleanUp

Source/Runtime/AIModule/Public/SimpleCellGrid.h, строка 381 · function

```
void TSimpleCellGrid::CleanUp()
```

AST · строки 381–386

```
383 Вызывает Cells.Empty()
384 Записывает в GridCellSize значение 0
385 Записывает в Origin значение FVector(FLT_MAX)
```

<a id="sym-1161097"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AVEncoder/Private/AVEncoder.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogAVEncoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1161098"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/AVEncoder/Private/AVEncoder.cpp, строка 5 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(AVEncoder)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1161099"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/AVEncoder/Private/AVEncoder.cpp, строка 6 · prototype

```
CSV_DEFINE_CATEGORY(AVEncoder,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1161100"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AVEncoder/Private/AVEncoder.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAVEncoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1161101"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/AVEncoder/Private/AVEncoder.h, строка 9 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(AVEncoder)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1161102"></a>

## AVEncoder::FAudioEncoder::RegisterListener

Source/Runtime/AVEncoder/Private/AudioEncoder.cpp, строка 9 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoder::RegisterListener(IAudioEncoderListener & Listener)
```

AST · строки 9–15

```
12 Объявляет — FScopeLock lock{ &ListenersMutex };
13 Вызывает check(Listeners.Find(&Listener) == INDEX_NONE)
14 Вызывает Listeners.AddUnique(&Listener)
```

<a id="sym-1161103"></a>

## AVEncoder::FAudioEncoder::UnregisterListener

Source/Runtime/AVEncoder/Private/AudioEncoder.cpp, строка 18 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoder::UnregisterListener(IAudioEncoderListener & Listener)
```

AST · строки 18–24

```
21 Объявляет — FScopeLock lock{ &ListenersMutex };
22 Объявляет — int32 Count = Listeners.Remove(&Listener);
23 Вызывает check(Count == 1)
```

<a id="sym-1161104"></a>

## AVEncoder::FAudioEncoder::OnEncodedAudioFrame

Source/Runtime/AVEncoder/Private/AudioEncoder.cpp, строка 27 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoder::OnEncodedAudioFrame(const FMediaPacket & Packet)
```

AST с фрагментами · строки 27–38

```
30 Объявляет — FScopeLock lock{ &ListenersMutex };
31 Перебор — for (auto&& L : Listeners)
33   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS L->OnEncodedAudioFrame(Packet);
35   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161105"></a>

## AVEncoder::RegisterDefaultFactories

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 13 · prototype

```
void AVEncoder::RegisterDefaultFactories()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161111)

<a id="sym-1161106"></a>

## AVEncoder::DoDefaultRegistration

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 15 · function

```
void AVEncoder::DoDefaultRegistration()
```

AST · строки 15–20

```
17 Если (GDefaultFactoriesRegistered)
18   Завершает вызов без значения
19 Вызывает RegisterDefaultFactories()
```

<a id="sym-1161107"></a>

## AVEncoder::FAudioEncoderFactory::RegisterFactory

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 27 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoderFactory::RegisterFactory(FAudioEncoderFactory & Factory)
```

AST · строки 27–33

```
30 Вызывает DoDefaultRegistration()
32 Вызывает Factories.AddUnique(&Factory)
```

<a id="sym-1161108"></a>

## AVEncoder::FAudioEncoderFactory::UnregisterFactory

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 36 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoderFactory::UnregisterFactory(FAudioEncoderFactory & Factory)
```

Передаёт управление Factories.Remove с аргументами &Factory. Сам вызов записан как отдельная инструкция.

AST · строки 36–40

```
39 Вызывает Factories.Remove(&Factory)
```

<a id="sym-1161109"></a>

## AVEncoder::FAudioEncoderFactory::FindFactory

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 43 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioEncoderFactory * AVEncoder::FAudioEncoderFactory::FindFactory(const FString & Codec)
```

AST · строки 43–57

```
46 Вызывает DoDefaultRegistration()
48 Перебор — for (auto&& Factory : Factories)
50   Если (Factory->GetSupportedCodecs().Find(Codec) != INDEX_NONE)
52     Возвращает Factory
56 Возвращает nullptr
```

<a id="sym-1161110"></a>

## AVEncoder::FAudioEncoderFactory::GetAllFactories

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 60 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FAudioEncoderFactory * > AVEncoder::FAudioEncoderFactory::GetAllFactories()
```

AST · строки 60–66

```
63 Вызывает DoDefaultRegistration()
65 Возвращает Factories
```

<a id="sym-1161111"></a>

## AVEncoder::RegisterDefaultFactories

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 68 · function

```
void AVEncoder::RegisterDefaultFactories()
```

AST с фрагментами · строки 68–109

```
71 Записывает в GDefaultFactoriesRegistered значение true
73 Ветка препроцессора — #if PLATFORM_WINDOWS
75   Объявляет — static FWmfAudioEncoderFactory WmfAudioEncoderFactory;
76   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioEncoderFactory::RegisterFactory(WmfAudioEncoderFactory);
78   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
84 Объявляет — auto CodecsInfo = [&](auto&& Factories) -> FString { FString Str; for (auto&& Factory : Factories) { PRAGMA_DISABLE_DEPRECATION_WARNINGS Str += FString::Printf(TEXT(", %s(%s) "), Factory->GetName(), *FString::Join(Factory->GetSupportedCodecs(), TEXT("/"))); PRAGMA_ENABLE_DEPRECATION_WARNINGS } if (Str.IsEmpty()) { return FString("None"); } else { return Str; } };
104 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(LogAVEncoder, Log, "Available audio encoders: %ls ", *CodecsInfo(FAudioEncoderFactory::GetAllFactories()));
106 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161112"></a>

## AVEncoder::RegisterDefaultFactories::__anon306d1d430102

Source/Runtime/AVEncoder/Private/AudioEncoderFactory.cpp, строка 85 · function

```
FString AVEncoder::RegisterDefaultFactories::__anon306d1d430102()
```

Лямбда AST с фрагментами · строки 85–102

```
84 Захват лямбды — [&]
86 Объявляет — FString Str;
87 Перебор — for (auto&& Factory : Factories)
89   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Str += FString::Printf(TEXT(", %s(%s) "), Factory->GetName(), *FString::Join(Factory->GetSupportedCodecs(), TEXT("/")));
91   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
94 Если (Str.IsEmpty())
96   Возвращает FString("None")
98 Иначе
100   Возвращает Str
```

<a id="sym-1161113"></a>

## __anona9d956cf0111::FDataCopyDeleter::operator ()

Source/Runtime/AVEncoder/Private/CodecPacket.cpp, строка 10 · function

```
void __anona9d956cf0111::FDataCopyDeleter::operator ()(uint8 * p)
```

Передаёт управление FMemory::Free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает FMemory::Free(p)
```

<a id="sym-1161114"></a>

## __anona9d956cf0111::DataCopyDeleter

Source/Runtime/AVEncoder/Private/CodecPacket.cpp, строка 16 · function

```
void __anona9d956cf0111::DataCopyDeleter(uint8 * p)
```

Передаёт управление FMemory::Free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FMemory::Free(p)
```

<a id="sym-1161115"></a>

## AVEncoder::FCodecPacket::Create

Source/Runtime/AVEncoder/Private/CodecPacket.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCodecPacket AVEncoder::FCodecPacket::Create(const uint8 * InData,uint32 InDataSize)
```

AST · строки 25–37

```
28 Объявляет — uint8* DataCopy = static_cast<uint8*>(FMemory::Malloc(InDataSize));
29 Вызывает FMemory::BigBlockMemcpy(DataCopy, InData, InDataSize)
31 Объявляет — TSharedPtr<uint8> Data(DataCopy, [](uint8* Obj){ DataCopyDeleter(Obj); });
33 Объявляет — FCodecPacket Packet;
34 Записывает в Packet.Data значение Data
35 Записывает в Packet.DataSize значение InDataSize
36 Возвращает Packet
```

<a id="sym-1161116"></a>

## AVEncoder::FCodecPacket::Create::__anona9d956cf0202

Source/Runtime/AVEncoder/Private/CodecPacket.cpp, строка 31 · function

```
AVEncoder::FCodecPacket::Create::__anona9d956cf0202(uint8* Obj)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Вызывает DataCopyDeleter(Obj)
```

<a id="sym-1161117"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoder.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogVideoDecoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1161118"></a>

## AVEncoder::FVideoDecoder::~FVideoDecoder

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoder.cpp, строка 21 · function

```
AVEncoder::FVideoDecoder::~FVideoDecoder()
```

Передаёт управление check с аргументами PlatformDecoderAllocInterface == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 21–25

```
24 Вызывает check(PlatformDecoderAllocInterface == nullptr)
```

<a id="sym-1161119"></a>

## AVEncoder::FVideoDecoder::CreateDecoderAllocationInterface

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoder.cpp, строка 27 · function

```
bool AVEncoder::FVideoDecoder::CreateDecoderAllocationInterface()
```

AST с фрагментами · строки 27–58

```
29 Если (!PlatformDecoderAllocInterface)
31   Вызывает check(PlatformDecoderAllocInterface == nullptr)
33   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FPlatformDecoderAllocInterface* Interface = new FPlatformDecoderAllocInterface {};
36   Записывает в Interface->AllocMethods.MagicCookie значение 0x57696e58
37   Записывает в Interface->AllocMethods.This значение nullptr
38   Записывает в Interface->AllocMethods.GetD3DDevice значение nullptr
39   Записывает в Interface->AllocMethods.AllocateFrameBuffer значение nullptr
40   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Call into the client to set up the allocation interface. CreateDecoderAllocationInterfaceFN(&Interface->AllocMethods, &Interface->ClientData);
46   Если (Interface->ClientData)
48     Записывает в PlatformDecoderAllocInterface значение Interface
49     Возвращает true
51   Иначе
53     Операция — delete Interface
54     Возвращает false
57 Возвращает true
```

<a id="sym-1161120"></a>

## AVEncoder::FVideoDecoder::ReleaseDecoderAllocationInterface

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoder.cpp, строка 61 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoder::ReleaseDecoderAllocationInterface()
```

AST · строки 61–70

```
63 Если (PlatformDecoderAllocInterface)
65   Объявляет — void* NoReturnValue = nullptr;
66   Вызывает ReleaseDecoderAllocationInterfaceFN(PlatformDecoderAllocInterface->ClientData, &NoReturnValue)
67   Операция — delete PlatformDecoderAllocInterface
68   Записывает в PlatformDecoderAllocInterface значение nullptr
```

<a id="sym-1161121"></a>

## AVEncoder::FVideoDecoder::GetAllocationInterfaceMethods

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoder.cpp, строка 74 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS void * AVEncoder::FVideoDecoder::GetAllocationInterfaceMethods()
```

AST с фрагментами · строки 74–78

```
76 Возвращает PlatformDecoderAllocInterface ? &PlatformDecoderAllocInterface->AllocMethods : nullptr
77 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161122"></a>

## AVEncoder::FVideoDecoder::AllocateOutputFrameBuffer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoder.cpp, строка 82 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EFrameBufferAllocReturn AVEncoder::FVideoDecoder::AllocateOutputFrameBuffer(FVideoDecoderAllocFrameBufferResult * OutBuffer,const FVideoDecoderAllocFrameBufferParams * InAllocParams)
```

AST с фрагментами · строки 82–94

```
85 Вызывает check(InAllocParams)
86 Вызывает check(OutBuffer)
87 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (PlatformDecoderAllocInterface && PlatformDecoderAllocInterface->AllocMethods.AllocateFrameBuffer.IsBound())
90 Возвращает PlatformDecoderAllocInterface->AllocMethods.AllocateFrameBuffer.Execute(PlatformDecoderAllocInterface->AllocMethods.This, InAllocParams, OutBuffer)
92 Возвращает EFrameBufferAllocReturn::CODEC_Failure
93 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161123"></a>

## AVEncoder::FVideoDecoderOutputDummy::FVideoDecoderOutputDummy

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 17 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderOutputDummy::FVideoDecoderOutputDummy(int32 w,int32 h,int64 pts)
```

AST · строки 17–19

```
18 Инициализирует — : Width(w), Height(h), PTS(pts)
19 Пустое тело функции.
```

<a id="sym-1161124"></a>

## AVEncoder::FVideoDecoderOutputDummy::~FVideoDecoderOutputDummy

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 23 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderOutputDummy::~FVideoDecoderOutputDummy()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1161125"></a>

## AVEncoder::FVideoDecoderOutputDummy::AddRef

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 28 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 AVEncoder::FVideoDecoderOutputDummy::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-1161126"></a>

## AVEncoder::FVideoDecoderOutputDummy::Release

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 33 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::Release()
```

AST · строки 33–44

```
35 Объявляет — int32 c = FPlatformAtomics::InterlockedDecrement(&RefCount);
39 Если (c == 0)
41   Операция — delete this
43 Возвращает c
```

<a id="sym-1161127"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetWidth

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 46 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetWidth() const
```

AST · строки 46–49

```
48 Возвращает Width
```

<a id="sym-1161128"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetHeight

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 50 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetHeight() const
```

AST · строки 50–53

```
52 Возвращает Height
```

<a id="sym-1161129"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetPTS

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 54 · function

```
int64 AVEncoder::FVideoDecoderOutputDummy::GetPTS() const
```

AST · строки 54–57

```
56 Возвращает PTS
```

<a id="sym-1161130"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetAllocatedBuffer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 60 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutputDummy::GetAllocatedBuffer() const
```

Применяет унарный оператор & к Buffer и возвращает результат.

Границы Ctags · строки 60–64

```
63 Возвращает &Buffer
```

<a id="sym-1161131"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetCropLeft

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 66 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetCropLeft() const
```

AST · строки 66–69

```
68 Возвращает 0
```

<a id="sym-1161132"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetCropRight

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 70 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetCropRight() const
```

AST · строки 70–73

```
72 Возвращает 0
```

<a id="sym-1161133"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetCropTop

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 74 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetCropTop() const
```

AST · строки 74–77

```
76 Возвращает 0
```

<a id="sym-1161134"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetCropBottom

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 78 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetCropBottom() const
```

AST · строки 78–81

```
80 Возвращает 0
```

<a id="sym-1161135"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetAspectX

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 82 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetAspectX() const
```

AST · строки 82–85

```
84 Возвращает 1
```

<a id="sym-1161136"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetAspectY

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 86 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetAspectY() const
```

AST · строки 86–89

```
88 Возвращает 1
```

<a id="sym-1161137"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetPitchX

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 90 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetPitchX() const
```

AST · строки 90–93

```
92 Возвращает Width
```

<a id="sym-1161138"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetPitchY

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 94 · function

```
int32 AVEncoder::FVideoDecoderOutputDummy::GetPitchY() const
```

AST · строки 94–97

```
96 Возвращает Height
```

<a id="sym-1161139"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetColorFormat

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 98 · function

```
uint32 AVEncoder::FVideoDecoderOutputDummy::GetColorFormat() const
```

AST · строки 98–101

```
100 Возвращает 0
```

<a id="sym-1161140"></a>

## AVEncoder::FVideoDecoderOutputDummy::GetBuffer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 105 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutputDummy::GetBuffer()
```

Применяет унарный оператор & к Buffer и возвращает результат.

Границы Ctags · строки 105–109

```
108 Возвращает &Buffer
```

<a id="sym-1161141"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 125 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Dummy::Register(FVideoDecoderFactory & InFactory)
```

AST с фрагментами · строки 125–140

```
128 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderInfo DecoderInfo;
130 Записывает в DecoderInfo.CodecType значение ECodecType::H264
131 Записывает в DecoderInfo.MaxWidth значение 1920
132 Записывает в DecoderInfo.MaxHeight значение 1088
133 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS InFactory.Register(DecoderInfo, []() { return new FVideoDecoderH264_Dummy(); });
139 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161142"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Register::__anon17ca9a0d0102

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 136 · function

```
AVEncoder::FVideoDecoderH264_Dummy::Register::__anon17ca9a0d0102()
```

Лямбда AST · строки 136–138

```
136 Захват лямбды — []
137 Возвращает new FVideoDecoderH264_Dummy()
```

<a id="sym-1161143"></a>

## AVEncoder::FVideoDecoderH264_Dummy::FVideoDecoderH264_Dummy

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 143 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderH264_Dummy::FVideoDecoderH264_Dummy()
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1161144"></a>

## AVEncoder::FVideoDecoderH264_Dummy::~FVideoDecoderH264_Dummy

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 149 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderH264_Dummy::~FVideoDecoderH264_Dummy()
```

AST · строки 149–151

```
150 Пустое тело функции.
```

<a id="sym-1161145"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 155 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoDecoderH264_Dummy::Setup(const FVideoDecoder::FInit & InInit)
```

AST с фрагментами · строки 155–163

```
158 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CreateDecoderAllocationInterfaceFN = InInit.CreateDecoderAllocationInterface;
160 Записывает в ReleaseDecoderAllocationInterfaceFN значение InInit.ReleaseDecoderAllocationInterface
161 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1161146"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 165 · function

```
void AVEncoder::FVideoDecoderH264_Dummy::Shutdown()
```

AST · строки 165–175

```
167 Если (bIsInitialized)
169   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReleaseDecoderAllocationInterface();
171   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bIsInitialized = false;
174 Операция — delete this
```

<a id="sym-1161147"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.cpp, строка 179 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoder::EDecodeResult AVEncoder::FVideoDecoderH264_Dummy::Decode(const FVideoDecoderInput * InInput)
```

AST с фрагментами · строки 179–267

```
183 Если (!bIsInitialized)
185   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsInitialized = CreateDecoderAllocationInterface();
187   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
192 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
260 Операция — else { // With no registered callback that's interested in the result we can presume we would have been successful. PRAGMA_DISABLE_DEPRECATION_WARNINGS return FVideoDecoder::EDecodeResult::Success; PRAGMA_ENABLE_DEPRECATION_WARNINGS }
```

<a id="sym-1161148"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.h, строка 22 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Dummy::Register(FVideoDecoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161141)

<a id="sym-1161149"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.h, строка 23 · prototype

```
bool AVEncoder::FVideoDecoderH264_Dummy::Setup(const FInit & InInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1161150"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.h, строка 24 · prototype

```
EDecodeResult AVEncoder::FVideoDecoderH264_Dummy::Decode(const FVideoDecoderInput * InInput)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161147)

<a id="sym-1161151"></a>

## AVEncoder::FVideoDecoderH264_Dummy::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.h, строка 27 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Dummy::Shutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161146)

<a id="sym-1161152"></a>

## AVEncoder::FVideoDecoderH264_Dummy::FVideoDecoderH264_Dummy

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.h, строка 36 · prototype

```
AVEncoder::FVideoDecoderH264_Dummy::FVideoDecoderH264_Dummy()
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается FVideoDecoderH264_Dummy(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1161153"></a>

## AVEncoder::FVideoDecoderH264_Dummy::~FVideoDecoderH264_Dummy

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Dummy.h, строка 37 · prototype

```
AVEncoder::FVideoDecoderH264_Dummy::~FVideoDecoderH264_Dummy()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161144)

<a id="sym-1161154"></a>

## AVEncoder::FVideoDecoderH264_Impl::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Impl.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Impl::Register(FVideoDecoderFactory & InFactory)
```

Передаёт управление FVideoDecoderH264_Windows::Register с аргументами InFactory. Сам вызов записан как отдельная инструкция.

AST · строки 25–29

```
28 Вызывает FVideoDecoderH264_Windows::Register(InFactory)
```

<a id="sym-1161155"></a>

## AVEncoder::FVideoDecoderH264_Impl::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Impl.h, строка 18 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Impl::Register(FVideoDecoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161154)

<a id="sym-1161156"></a>

## AVEncoder::FVideoDecoderH264_Impl::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Impl.h, строка 19 · prototype

```
bool AVEncoder::FVideoDecoderH264_Impl::Setup(const FInit & InInit)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161157"></a>

## AVEncoder::FVideoDecoderH264_Impl::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Impl.h, строка 20 · prototype

```
EDecodeResult AVEncoder::FVideoDecoderH264_Impl::Decode(const FVideoDecoderInput * InInput)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161158"></a>

## AVEncoder::FVideoDecoderH264_Impl::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Impl.h, строка 23 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Impl::Shutdown()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161159"></a>

## AVEncoder::FVideoDecoderH264_Impl::~FVideoDecoderH264_Impl

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderH264_Impl.h, строка 27 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderH264_Impl::~FVideoDecoderH264_Impl()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161160"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::FVideoDecoderOutputMPEG4

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderOutputMPEG4::FVideoDecoderOutputMPEG4(int32 w,int32 h,int64 pts)
```

AST · строки 26–28

```
27 Инициализирует — : Width(w), Height(h), PTS(pts)
28 Пустое тело функции.
```

<a id="sym-1161161"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::~FVideoDecoderOutputMPEG4

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 32 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderOutputMPEG4::~FVideoDecoderOutputMPEG4()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1161162"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::AddRef

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 37 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 AVEncoder::FVideoDecoderOutputMPEG4::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-1161163"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::Release

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 42 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::Release()
```

AST · строки 42–53

```
44 Объявляет — int32 c = FPlatformAtomics::InterlockedDecrement(&RefCount);
48 Если (c == 0)
50   Операция — delete this
52 Возвращает c
```

<a id="sym-1161164"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetWidth

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 55 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetWidth() const
```

AST · строки 55–58

```
57 Возвращает Width
```

<a id="sym-1161165"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetHeight

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 59 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetHeight() const
```

AST · строки 59–62

```
61 Возвращает Height
```

<a id="sym-1161166"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetPTS

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 63 · function

```
int64 AVEncoder::FVideoDecoderOutputMPEG4::GetPTS() const
```

AST · строки 63–66

```
65 Возвращает PTS
```

<a id="sym-1161167"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetAllocatedBuffer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 69 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutputMPEG4::GetAllocatedBuffer() const
```

Применяет унарный оператор & к Buffer и возвращает результат.

Границы Ctags · строки 69–73

```
72 Возвращает &Buffer
```

<a id="sym-1161168"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetCropLeft

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 75 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetCropLeft() const
```

AST · строки 75–78

```
77 Возвращает 0
```

<a id="sym-1161169"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetCropRight

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 79 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetCropRight() const
```

AST · строки 79–82

```
81 Возвращает 0
```

<a id="sym-1161170"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetCropTop

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 83 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetCropTop() const
```

AST · строки 83–86

```
85 Возвращает 0
```

<a id="sym-1161171"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetCropBottom

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 87 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetCropBottom() const
```

AST · строки 87–90

```
89 Возвращает 0
```

<a id="sym-1161172"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetAspectX

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 91 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetAspectX() const
```

AST · строки 91–94

```
93 Возвращает 1
```

<a id="sym-1161173"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetAspectY

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 95 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetAspectY() const
```

AST · строки 95–98

```
97 Возвращает 1
```

<a id="sym-1161174"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::SetPitchX

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 99 · function

```
void AVEncoder::FVideoDecoderOutputMPEG4::SetPitchX(int32 InPitchX)
```

Выполняет присваивание Pitch из InPitchX. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в Pitch значение InPitchX
```

<a id="sym-1161175"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetPitchX

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 103 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetPitchX() const
```

AST · строки 103–106

```
105 Возвращает Pitch
```

<a id="sym-1161176"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetPitchY

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 107 · function

```
int32 AVEncoder::FVideoDecoderOutputMPEG4::GetPitchY() const
```

AST · строки 107–110

```
109 Возвращает Height
```

<a id="sym-1161177"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetColorFormat

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 111 · function

```
uint32 AVEncoder::FVideoDecoderOutputMPEG4::GetColorFormat() const
```

AST · строки 111–114

```
113 Возвращает 0
```

<a id="sym-1161178"></a>

## AVEncoder::FVideoDecoderOutputMPEG4::GetBuffer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 118 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutputMPEG4::GetBuffer()
```

Применяет унарный оператор & к Buffer и возвращает результат.

Границы Ctags · строки 118–122

```
121 Возвращает &Buffer
```

<a id="sym-1161179"></a>

## AVEncoder::Actives

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 142 · function

```
TMap<void *,uint32> & AVEncoder::Actives()
```

Границы Ctags · строки 142–146

```
144 Объявляет — static TMap<void*, uint32> a;
145 Возвращает a
```

<a id="sym-1161180"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 151 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoDecoderMPEG4_Impl::Setup(const FInit & InInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1161181"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 153 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderMPEG4_Impl::Shutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161197)

<a id="sym-1161182"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 156 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDecodeResult AVEncoder::FVideoDecoderMPEG4_Impl::Decode(const FVideoDecoderInput * InInput)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161203)

<a id="sym-1161183"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::FVideoDecoderMPEG4_Impl

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 159 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderMPEG4_Impl::FVideoDecoderMPEG4_Impl()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161194)

<a id="sym-1161184"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::~FVideoDecoderMPEG4_Impl

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 160 · prototype

```
AVEncoder::FVideoDecoderMPEG4_Impl::~FVideoDecoderMPEG4_Impl()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161195)

<a id="sym-1161185"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::vidMalloc

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 163 · function

```
void * AVEncoder::FVideoDecoderMPEG4_Impl::vidMalloc(uint32_t size,uint32_t alignment)
```

AST · строки 163–169

```
165 Объявляет — void* Addr = FMemory::MallocZeroed(size, alignment);
166 Вызывает Actives().Emplace(Addr, size)
167 Обновляет sAllocSize операцией += с size
168 Возвращает Addr
```

<a id="sym-1161186"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::vidFree

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 170 · function

```
void AVEncoder::FVideoDecoderMPEG4_Impl::vidFree(void * block)
```

AST · строки 170–178

```
172 Если (block)
174   Объявляет — uint32 s = Actives().FindAndRemoveChecked(block);
175   Обновляет sAllocSize операцией -= с s
176   Вызывает FMemory::Free(block)
```

<a id="sym-1161187"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::vidReport

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 179 · function

```
void AVEncoder::FVideoDecoderMPEG4_Impl::vidReport(const char * pMessage)
```

AST · строки 179–183

```
181 Объявляет — FString m(ANSI_TO_TCHAR(pMessage));
182 Вызывает UE_LOGF(LogVideoDecoder, Log, "%ls", *m)
```

<a id="sym-1161188"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::FoundVideoObjectLayer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 185 · prototype

```
void AVEncoder::FVideoDecoderMPEG4_Impl::FoundVideoObjectLayer(const VOLInfo & volInfo)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161199)

<a id="sym-1161189"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Read

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 186 · prototype

```
vdecmpeg4::VIDStreamResult AVEncoder::FVideoDecoderMPEG4_Impl::Read(uint8_t * pRequestedDataBuffer,uint32_t requestedDataBytes,uint32_t & actualDataBytes)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161200)

<a id="sym-1161190"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::IsEof

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 187 · prototype

```
bool AVEncoder::FVideoDecoderMPEG4_Impl::IsEof()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161201)

<a id="sym-1161191"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::FirstUseInit

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 189 · prototype

```
bool AVEncoder::FVideoDecoderMPEG4_Impl::FirstUseInit()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161198)

<a id="sym-1161192"></a>

## AVEncoder::FVideoDecoderMPEG4::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 216 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderMPEG4::Register(FVideoDecoderFactory & InFactory)
```

AST с фрагментами · строки 216–231

```
219 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderInfo DecoderInfo;
221 Записывает в DecoderInfo.CodecType значение ECodecType::MPEG4
222 Записывает в DecoderInfo.MaxWidth значение 1920
223 Записывает в DecoderInfo.MaxHeight значение 1088
224 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS InFactory.Register(DecoderInfo, []() { return new FVideoDecoderMPEG4_Impl(); });
230 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161193"></a>

## AVEncoder::FVideoDecoderMPEG4::Register::__anon830a8e9b0102

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 227 · function

```
AVEncoder::FVideoDecoderMPEG4::Register::__anon830a8e9b0102()
```

Лямбда AST · строки 227–229

```
227 Захват лямбды — []
228 Возвращает new FVideoDecoderMPEG4_Impl()
```

<a id="sym-1161194"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::FVideoDecoderMPEG4_Impl

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 235 · function

```
AVEncoder::FVideoDecoderMPEG4_Impl::FVideoDecoderMPEG4_Impl()
```

AST · строки 235–242

```
237 Записывает в DecoderSetup значение {}
238 Записывает в DecoderHandle значение nullptr
239 Записывает в LastDecoderError значение vdecmpeg4::VID_OK
240 Записывает в bIsInitialized значение false
241 Записывает в bDataReaderAttached значение false
```

<a id="sym-1161195"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::~FVideoDecoderMPEG4_Impl

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 244 · function

```
AVEncoder::FVideoDecoderMPEG4_Impl::~FVideoDecoderMPEG4_Impl()
```

Передаёт управление check с аргументами !DecoderHandle. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает check(!DecoderHandle)
```

<a id="sym-1161196"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 250 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoDecoderMPEG4_Impl::Setup(const FVideoDecoder::FInit & InInit)
```

AST с фрагментами · строки 250–258

```
253 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CreateDecoderAllocationInterfaceFN = InInit.CreateDecoderAllocationInterface;
255 Записывает в ReleaseDecoderAllocationInterfaceFN значение InInit.ReleaseDecoderAllocationInterface
256 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1161197"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 260 · function

```
void AVEncoder::FVideoDecoderMPEG4_Impl::Shutdown()
```

AST · строки 260–275

```
262 Если (bIsInitialized)
264   Если (DecoderHandle)
266     Вызывает vdecmpeg4::VIDDestroyDecoder(DecoderHandle)
267     Записывает в DecoderHandle значение nullptr
269   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReleaseDecoderAllocationInterface();
271   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bIsInitialized = false;
274 Операция — delete this
```

<a id="sym-1161198"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::FirstUseInit

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 277 · function

```
bool AVEncoder::FVideoDecoderMPEG4_Impl::FirstUseInit()
```

AST · строки 277–306

```
279 Если (!bIsInitialized)
281   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bIsInitialized = CreateDecoderAllocationInterface();
283   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
305 Возвращает bIsInitialized
```

<a id="sym-1161199"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::FoundVideoObjectLayer

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 309 · function

```
void AVEncoder::FVideoDecoderMPEG4_Impl::FoundVideoObjectLayer(const VOLInfo & volInfo)
```

AST · строки 309–312

```
310 Пустое тело функции.
```

<a id="sym-1161200"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Read

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 314 · function

```
vdecmpeg4::VIDStreamResult AVEncoder::FVideoDecoderMPEG4_Impl::Read(uint8_t * pRequestedDataBuffer,uint32_t requestedDataBytes,uint32_t & actualDataBytes)
```

AST · строки 314–350

```
316 Записывает в actualDataBytes значение 0
317 Если (CurrentAU.IsValid())
319   Объявляет — const uint8* Base = CurrentAU->Data.GetData();
320   Объявляет — int32 Size = CurrentAU->Data.Num();
321   Объявляет — int32& Offset = CurrentAU->DataOffset;
323   Если (Offset >= Size)
325     Возвращает vdecmpeg4::VID_STREAM_EOF
327   Иначе
327     Если ((int32)requestedDataBytes <= Size - Offset)
329       Вызывает FMemory::Memcpy(pRequestedDataBuffer, Base + Offset, requestedDataBytes)
330       Записывает в actualDataBytes значение requestedDataBytes
331       Обновляет Offset операцией += с requestedDataBytes
332       Возвращает vdecmpeg4::VID_STREAM_OK
334     Иначе
337       Объявляет — uint32 remain = Size - Offset;
338       Объявляет — uint32 numPadding = (4 - (remain & 3)) & 3;
339       Вызывает FMemory::Memcpy(pRequestedDataBuffer, Base + Offset, remain)
340       Если (numPadding)
342         Вызывает FMemory::Memzero(pRequestedDataBuffer + remain, numPadding)
344       Записывает в actualDataBytes значение remain + numPadding
345       Записывает в Offset значение Size
346       Возвращает vdecmpeg4::VID_STREAM_OK
349 Возвращает vdecmpeg4::VID_STREAM_ERROR
```

<a id="sym-1161201"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::IsEof

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 352 · function

```
bool AVEncoder::FVideoDecoderMPEG4_Impl::IsEof()
```

AST · строки 352–355

```
354 Возвращает CurrentAU.IsValid() ? CurrentAU->DataOffset >= CurrentAU->Data.Num() : false
```

<a id="sym-1161202"></a>

## AVEncoder::CopyI420ToNV12

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 359 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::CopyI420ToNV12(const FVideoDecoderAllocFrameBufferResult * OutBuf,const vdecmpeg4::VIDImage * vid)
```

AST с фрагментами · строки 359–418

```
362 Объявляет — int32 Width = vid->width;
363 Объявляет — int32 Height = vid->height;
365 Объявляет — const uint8_t* srcY = vid->y;
366 Объявляет — const uint8_t* srcU = vid->u;
367 Объявляет — const uint8_t* srcV = vid->v;
370 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(OutBuf->AllocatedPlanesNum == 3);
373 Объявляет — uint8* OutBufferBase = (uint8*)OutBuf->AllocatedBuffer;
375 Вызывает check(OutBuf->AllocatedPlaneDesc[0].BytesPerPixel == 1)
376 Вызывает check(OutBuf->AllocatedPlaneDesc[0].ByteOffsetBetweenPixels == 1)
377 Объявляет — uint8* dstY = OutBufferBase + OutBuf->AllocatedPlaneDesc[0].ByteOffsetToFirstPixel;
378 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Need to copy the Y plane row by row. for(int32 y=0;
380 Операция — y<Height
380 Фрагмент с неоднозначным синтаксисом — ++y)
382 Вызывает FMemory::Memcpy(dstY, srcY, Width)
383 Обновляет srcY операцией += с vid->texWidth
384 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS dstY += OutBuf->AllocatedPlaneDesc[0].ByteOffsetBetweenRows;
386 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
392 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(OutBuf->AllocatedPlaneDesc[1].BytesPerPixel == 1);
394 Вызывает check(OutBuf->AllocatedPlaneDesc[2].BytesPerPixel == 1)
395 Объявляет — uint8* dstU = OutBufferBase + OutBuf->AllocatedPlaneDesc[1].ByteOffsetToFirstPixel;
396 Объявляет — uint8* dstV = OutBufferBase + OutBuf->AllocatedPlaneDesc[2].ByteOffsetToFirstPixel;
397 Объявляет — const int32 uOffCol = OutBuf->AllocatedPlaneDesc[1].ByteOffsetBetweenPixels;
398 Объявляет — const int32 vOffCol = OutBuf->AllocatedPlaneDesc[2].ByteOffsetBetweenPixels;
399 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for(int32 v=0, vMax=Height/2;
400 Операция — v<vMax
400 Фрагмент с неоднозначным синтаксисом — ++v)
402 Объявляет — uint8* U = dstU;
403 Объявляет — uint8* V = dstV;
404 Цикл — for(int32 u=0, uMax=Width/2; u<uMax; ++u)
406   Записывает в *U значение *srcU++
407   Записывает в *V значение *srcV++
408   Обновляет U операцией += с uOffCol
409   Обновляет V операцией += с vOffCol
411 Обновляет srcU операцией += с (vid->texWidth - vid->width) / 2
412 Обновляет srcV операцией += с (vid->texWidth - vid->width) / 2
413 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS dstU += OutBuf->AllocatedPlaneDesc[1].ByteOffsetBetweenRows;
415 Обновляет dstV операцией += с OutBuf->AllocatedPlaneDesc[2].ByteOffsetBetweenRows
416 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161203"></a>

## AVEncoder::FVideoDecoderMPEG4_Impl::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.cpp, строка 422 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoder::EDecodeResult AVEncoder::FVideoDecoderMPEG4_Impl::Decode(const FVideoDecoderInput * InInput)
```

AST с фрагментами · строки 422–575

```
426 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!OnDecodedFrame)
429 Возвращает FVideoDecoder::EDecodeResult::Success
431 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Initialize decoder on first decode call. if (!FirstUseInit())
435 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FVideoDecoder::EDecodeResult::Failure;
437 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Setup an access unit to run through the decoder. TUniquePtr<FInDecoderData> AU = MakeUnique<FInDecoderData>();
442 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InInput->GetDataSize() <= 0)
445 Возвращает FVideoDecoder::EDecodeResult::Failure
447 Вызывает AU->Data.AddUninitialized(InInput->GetDataSize())
448 Вызывает FMemory::Memcpy(AU->Data.GetData(), InInput->GetData(), InInput->GetDataSize())
449 Записывает в AU->DataOffset значение 0
450 Записывает в AU->PTS значение InInput->GetPTS()
451 Записывает в AU->Width значение InInput->GetWidth()
452 Записывает в AU->Height значение InInput->GetHeight()
453 Записывает в AU->bIsKeyframe значение InInput->IsKeyframe()
454 Записывает в AU->bIsComplete значение InInput->IsCompleteFrame()
455 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PendingDecodeData.Enqueue(MoveTemp(AU));
459 Цикл с условием — while(1)
462   Если (!CurrentAU.IsValid() && !PendingDecodeData.Dequeue(CurrentAU))
464     Выходит из ближайшего цикла или switch — break;
468   Объявляет — const vdecmpeg4::VIDImage* frame = nullptr;
469   Если (!bDataReaderAttached)
471     Если ((LastDecoderError = vdecmpeg4::VIDStreamSet(DecoderHandle, this, this)) == vdecmpeg4::VID_OK)
473       Записывает в bDataReaderAttached значение true
475     Иначе
477       Вызывает UE_LOGF(LogVideoDecoder, Error, "VIDCreateDecoder() failed with %d", (int)LastDecoderError)
478       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FVideoDecoder::EDecodeResult::Failure;
480       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
486   Записывает в LastDecoderError значение vdecmpeg4::VIDStreamDecode(DecoderHandle, 0.0f, &frame)
487   Если (LastDecoderError == vdecmpeg4::VID_OK)
489     Если (frame)
491       Объявляет — int32_t Width = frame->width;
492       Объявляет — int32_t Height = frame->height;
494       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FVideoDecoderOutputMPEG4> pNew(new FVideoDecoderOutputMPEG4(Width, Height, InInput->GetPTS()));
498       Объявляет — FVideoDecoderAllocFrameBufferParams ap {};
499       Объявляет — EFrameBufferAllocReturn ar;
500       Записывает в ap.FrameBufferType значение EFrameBufferType::CODEC_RawBuffer
501       Записывает в ap.AllocSize значение Width * Height * 3 / 2
502       Записывает в ap.AllocAlignment значение 16
503       Записывает в ap.AllocFlags значение 0
504       Записывает в ap.Width значение Width
505       Записывает в ap.Height значение Height
506       Записывает в ap.BytesPerPixel значение 1
508       Если (Width <= 0 || Height <= 0 || ap.AllocSize <= 0)
510         Возвращает FVideoDecoder::EDecodeResult::Failure
512       Записывает в ar значение AllocateOutputFrameBuffer(pNew->GetBuffer(), &ap)
513       Если (ar == EFrameBufferAllocReturn::CODEC_Success)
516         Вызывает check(pNew->GetBuffer()->AllocatedBuffer)
518       Иначе
518         Если (ar == EFrameBufferAllocReturn::CODEC_TryAgainLater)
521           Возвращает FVideoDecoder::EDecodeResult::Failure
523         Иначе
526           Возвращает FVideoDecoder::EDecodeResult::Failure
529       Если (pNew->GetBuffer()->AllocatedPlanesNum >= 1)
531         Вызывает pNew->SetPitchX(pNew->GetBuffer()->AllocatedPlaneDesc[0].Width)
533       Иначе
535         Вызывает pNew->SetPitchX(ap.Width)
537       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Copy the image across, converting it into NV12 format. CopyI420ToNV12(pNew->GetBuffer(), frame);
541       Вызывает frame->Release()
543       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnDecodedFrame(pNew.Release());
545       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
548   Иначе
548     Если (LastDecoderError == vdecmpeg4::VID_ERROR_STREAM_UNDERFLOW)
552     Иначе
552       Если (LastDecoderError == vdecmpeg4::VID_ERROR_STREAM_EOF)
556       Иначе
559         Вызывает UE_LOGF(LogVideoDecoder, Error, "VIDStreamDecode() failed with %d", (int)LastDecoderError)
561         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FVideoDecoder::EDecodeResult::Failure;
563         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
567   Если (CurrentAU->DataOffset >= CurrentAU->Data.Num())
569     Вызывает CurrentAU.Reset()
572 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return FVideoDecoder::EDecodeResult::Success;
574 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161204"></a>

## AVEncoder::FVideoDecoderMPEG4::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.h, строка 18 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderMPEG4::Register(FVideoDecoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161192)

<a id="sym-1161205"></a>

## AVEncoder::FVideoDecoderMPEG4::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.h, строка 19 · prototype

```
bool AVEncoder::FVideoDecoderMPEG4::Setup(const FInit & InInit)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161206"></a>

## AVEncoder::FVideoDecoderMPEG4::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.h, строка 20 · prototype

```
EDecodeResult AVEncoder::FVideoDecoderMPEG4::Decode(const FVideoDecoderInput * InInput)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161207"></a>

## AVEncoder::FVideoDecoderMPEG4::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.h, строка 23 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderMPEG4::Shutdown()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161208"></a>

## AVEncoder::FVideoDecoderMPEG4::~FVideoDecoderMPEG4

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.h, строка 28 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderMPEG4::~FVideoDecoderMPEG4()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161209"></a>

## AVEncoder::FVideoDecoderMPEG4::FVideoDecoderMPEG4

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderMpeg4.h, строка 29 · prototype

```
AVEncoder::FVideoDecoderMPEG4::FVideoDecoderMPEG4()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161210"></a>

## AVEncoder::FVideoDecoderVP8::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderVP8.cpp, строка 20 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderVP8::Register(FVideoDecoderFactory & InFactory)
```

AST · строки 20–23

```
22 Пустое тело функции.
```

<a id="sym-1161211"></a>

## AVEncoder::FVideoDecoderVP8::Register

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderVP8.h, строка 18 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderVP8::Register(FVideoDecoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161210)

<a id="sym-1161212"></a>

## AVEncoder::FVideoDecoderVP8::Setup

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderVP8.h, строка 19 · prototype

```
bool AVEncoder::FVideoDecoderVP8::Setup(const FInit & InInit)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161213"></a>

## AVEncoder::FVideoDecoderVP8::Decode

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderVP8.h, строка 20 · prototype

```
EDecodeResult AVEncoder::FVideoDecoderVP8::Decode(const FVideoDecoderInput * InInput)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161214"></a>

## AVEncoder::FVideoDecoderVP8::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderVP8.h, строка 23 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderVP8::Shutdown()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161215"></a>

## AVEncoder::FVideoDecoderVP8::~FVideoDecoderVP8

Source/Runtime/AVEncoder/Private/Decoders/VideoDecoderVP8.h, строка 26 · prototype

```
AVEncoder::FVideoDecoderVP8::~FVideoDecoderVP8()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161216"></a>

## AVEncoder::Electra::IsWindows8Plus

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 49 · function

```
bool AVEncoder::Electra::IsWindows8Plus()
```

Возвращает результат FPlatformMisc::VerifyWindowsVersion с аргументами 6, 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FPlatformMisc::VerifyWindowsVersion(6, 2)
```

<a id="sym-1161217"></a>

## AVEncoder::Electra::IsWindows7Plus

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 54 · function

```
bool AVEncoder::Electra::IsWindows7Plus()
```

Возвращает результат FPlatformMisc::VerifyWindowsVersion с аргументами 6, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FPlatformMisc::VerifyWindowsVersion(6, 1)
```

<a id="sym-1161218"></a>

## AVEncoder::IDecoderOutputOwner::~IDecoderOutputOwner

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 70 · prototype

```
AVEncoder::IDecoderOutputOwner::~IDecoderOutputOwner()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161219"></a>

## AVEncoder::IDecoderOutputOwner::SampleReleasedToPool

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 71 · prototype

```
void AVEncoder::IDecoderOutputOwner::SampleReleasedToPool(IDecoderOutput * InDecoderOutput)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161220"></a>

## AVEncoder::FNativeVideoDecoderOutput::~FNativeVideoDecoderOutput

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 77 · prototype

```
AVEncoder::FNativeVideoDecoderOutput::~FNativeVideoDecoderOutput()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161221"></a>

## AVEncoder::FNativeVideoDecoderOutput::SetOwner

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 79 · prototype

```
void AVEncoder::FNativeVideoDecoderOutput::SetOwner(const TSharedPtr<IDecoderOutputOwner,ESPMode::ThreadSafe> & Renderer)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161222"></a>

## AVEncoder::FNativeVideoDecoderOutput::InitializePoolable

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 80 · function

```
void AVEncoder::FNativeVideoDecoderOutput::InitializePoolable()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1161223"></a>

## AVEncoder::FNativeVideoDecoderOutput::ShutdownPoolable

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 81 · function

```
void AVEncoder::FNativeVideoDecoderOutput::ShutdownPoolable()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-1161224"></a>

## AVEncoder::FNativeVideoDecoderOutput::GetDim

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 83 · prototype

```
FIntPoint AVEncoder::FNativeVideoDecoderOutput::GetDim() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161225"></a>

## AVEncoder::FNativeVideoDecoderOutput::GetDuration

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 84 · function

```
FTimespan AVEncoder::FNativeVideoDecoderOutput::GetDuration() const
```

AST · строки 84–87

```
86 Возвращает 0
```

<a id="sym-1161226"></a>

## AVEncoder::FVideoDecoderOutputDX::~FVideoDecoderOutputDX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 93 · prototype

```
AVEncoder::FVideoDecoderOutputDX::~FVideoDecoderOutputDX()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161227"></a>

## AVEncoder::FVideoDecoderOutputDX::GetOutputType

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 104 · prototype

```
EOutputType AVEncoder::FVideoDecoderOutputDX::GetOutputType() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161228"></a>

## AVEncoder::FVideoDecoderOutputDX::GetMFSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 106 · prototype

```
TRefCountPtr<IMFSample> AVEncoder::FVideoDecoderOutputDX::GetMFSample() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161229"></a>

## AVEncoder::FVideoDecoderOutputDX::GetBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 108 · prototype

```
const TArray<uint8> & AVEncoder::FVideoDecoderOutputDX::GetBuffer() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161230"></a>

## AVEncoder::FVideoDecoderOutputDX::GetStride

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 109 · prototype

```
uint32 AVEncoder::FVideoDecoderOutputDX::GetStride() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161231"></a>

## AVEncoder::FVideoDecoderOutputDX::GetTexture

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 111 · prototype

```
TRefCountPtr<ID3D11Texture2D> AVEncoder::FVideoDecoderOutputDX::GetTexture() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161232"></a>

## AVEncoder::FVideoDecoderOutputDX::GetDevice

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 112 · prototype

```
TRefCountPtr<ID3D11Device> AVEncoder::FVideoDecoderOutputDX::GetDevice() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161233"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::FF5PlayerVideoDecoderOutputDX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 118 · function

```
AVEncoder::FF5PlayerVideoDecoderOutputDX::FF5PlayerVideoDecoderOutputDX()
```

AST · строки 118–123

```
119 Инициализирует — : OutputType(EOutputType::Unknown) , SampleDim(0,0) , Stride(0)
122 Пустое тело функции.
```

<a id="sym-1161234"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::~FF5PlayerVideoDecoderOutputDX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 125 · function

```
AVEncoder::FF5PlayerVideoDecoderOutputDX::~FF5PlayerVideoDecoderOutputDX()
```

Передаёт управление ShutdownPoolable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–129

```
128 Вызывает ShutdownPoolable()
```

<a id="sym-1161235"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 132 · prototype

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithBuffer(uint32 InStride,FIntPoint Dim)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161249)

Комментарий исходника

```
Hardware decode to buffer (DX9 and DX12)
```

<a id="sym-1161236"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithTextureBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 135 · prototype

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithTextureBuffer(uint32 InStride,FIntPoint Dim)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161250)

Комментарий исходника

```
Software decode to buffer (Win8+ DX11)
```

<a id="sym-1161237"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithSharedTexture

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 138 · prototype

```
bool AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithSharedTexture(const TRefCountPtr<ID3D11Device> & InD3D11Device,const TRefCountPtr<ID3D11DeviceContext> InDeviceContext,const TRefCountPtr<IMFSample> & MFSample,const FIntPoint & OutputDim)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161251)

Комментарий исходника

```
Hardware decode to shared DX11 texture (Win8+ DX11)
```

<a id="sym-1161238"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::PreInitForSoftwareDecode

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 141 · prototype

```
bool AVEncoder::FF5PlayerVideoDecoderOutputDX::PreInitForSoftwareDecode(FIntPoint OutputDim,ID3D11Texture2D * TextureBuffer)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161248)

Комментарий исходника

```
Software decode (into a buffer via a temporary MFCreateMemoryBuffer and MFSample _or_ application created texture and MFSample)
```

<a id="sym-1161239"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::SetOwner

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 143 · function

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::SetOwner(const TSharedPtr<IDecoderOutputOwner,ESPMode::ThreadSafe> & InOwningRenderer)
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1161240"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::ShutdownPoolable

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 147 · prototype

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::ShutdownPoolable()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161252)

<a id="sym-1161241"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetOutputType

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 149 · function

```
EOutputType AVEncoder::FF5PlayerVideoDecoderOutputDX::GetOutputType() const
```

AST · строки 149–152

```
151 Возвращает OutputType
```

<a id="sym-1161242"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetMFSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 154 · function

```
TRefCountPtr<IMFSample> AVEncoder::FF5PlayerVideoDecoderOutputDX::GetMFSample() const
```

AST · строки 154–158

```
156 Вызывает check(OutputType == EOutputType::SoftwareWin8Plus || OutputType == EOutputType::SoftwareWin7)
157 Возвращает MFSample
```

<a id="sym-1161243"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 160 · function

```
const TArray<uint8> & AVEncoder::FF5PlayerVideoDecoderOutputDX::GetBuffer() const
```

Границы Ctags · строки 160–165

```
162 Вызывает check(!"Should not be called!")
163 Объявляет — static TArray<uint8> Buffer;
164 Возвращает Buffer
```

<a id="sym-1161244"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetStride

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 167 · function

```
uint32 AVEncoder::FF5PlayerVideoDecoderOutputDX::GetStride() const
```

AST · строки 167–170

```
169 Возвращает Stride
```

<a id="sym-1161245"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetTexture

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 172 · function

```
TRefCountPtr<ID3D11Texture2D> AVEncoder::FF5PlayerVideoDecoderOutputDX::GetTexture() const
```

AST · строки 172–176

```
174 Вызывает check(OutputType == EOutputType::SoftwareWin8Plus || OutputType == EOutputType::HardwareWin8Plus)
175 Возвращает SharedTexture
```

<a id="sym-1161246"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetDevice

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 178 · function

```
TRefCountPtr<ID3D11Device> AVEncoder::FF5PlayerVideoDecoderOutputDX::GetDevice() const
```

AST · строки 178–182

```
180 Вызывает check(OutputType == EOutputType::SoftwareWin8Plus || OutputType == EOutputType::HardwareWin8Plus)
181 Возвращает D3D11Device
```

<a id="sym-1161247"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::GetDim

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 184 · function

```
FIntPoint AVEncoder::FF5PlayerVideoDecoderOutputDX::GetDim() const
```

AST · строки 184–187

```
186 Возвращает SampleDim
```

<a id="sym-1161248"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::PreInitForSoftwareDecode

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 207 · function

```
bool AVEncoder::FF5PlayerVideoDecoderOutputDX::PreInitForSoftwareDecode(FIntPoint OutputDim,ID3D11Texture2D * TextureBuffer)
```

AST · строки 207–260

```
209 Объявляет — FIntPoint Dim;
210 Записывает в Dim.X значение OutputDim.X
211 Записывает в Dim.Y значение OutputDim.Y * 3 / 2
213 Объявляет — EOutputType NewOutputType = TextureBuffer ? EOutputType::SoftwareWin8Plus : EOutputType::SoftwareWin7;
215 Объявляет — bool bNeedNew = !MFSample.IsValid() || SampleDim != Dim || NewOutputType != OutputType;
216 Записывает в OutputType значение NewOutputType
218 Записывает в SharedTexture значение nullptr
219 Если (bNeedNew)
221   Объявляет — TRefCountPtr<IMFMediaBuffer> MediaBuffer;
223   Если (TextureBuffer)
225     Объявляет — TRefCountPtr<ID3D11Texture2D> ApplicationTexture(TextureBuffer, true);
227     Если (FAILED(MFCreateDXGISurfaceBuffer(__uuidof(ID3D11Texture2D), ApplicationTexture, 0, false, MediaBuffer.GetInitReference())))
229       Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to create decoder surface buffer from texture")
230       Возвращает false
233   Иначе
235     Записывает в SampleDim значение Dim
236     Записывает в MFSample значение nullptr
238     Если (MFCreateMemoryBuffer(Dim.X * Dim.Y * sizeof(uint8), MediaBuffer.GetInitReference()) != S_OK)
240       Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to create a decoder memory buffer")
241       Возвращает false
245   Если (MFCreateSample(MFSample.GetInitReference()) == S_OK)
247     Если (FAILED(MFSample->AddBuffer(MediaBuffer)))
249       Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to add buffer to decoder output media sample")
250       Возвращает false
253   Иначе
255     Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to create a decoder media sample")
256     Возвращает false
259 Возвращает true
```

<a id="sym-1161249"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 262 · function

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithBuffer(uint32 InStride,FIntPoint Dim)
```

AST · строки 262–267

```
264 Записывает в OutputType значение EOutputType::HardwareDX9_DX12
265 Записывает в SampleDim значение Dim
266 Записывает в Stride значение InStride
```

<a id="sym-1161250"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithTextureBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 269 · function

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithTextureBuffer(uint32 InStride,FIntPoint Dim)
```

AST · строки 269–274

```
271 Записывает в OutputType значение EOutputType::SoftwareWin8Plus
272 Записывает в SampleDim значение Dim
273 Записывает в Stride значение InStride
```

<a id="sym-1161251"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithSharedTexture

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 276 · function

```
bool AVEncoder::FF5PlayerVideoDecoderOutputDX::InitializeWithSharedTexture(const TRefCountPtr<ID3D11Device> & InD3D11Device,const TRefCountPtr<ID3D11DeviceContext> InDeviceContext,const TRefCountPtr<IMFSample> & InMFSample,const FIntPoint & OutputDim)
```

AST · строки 276–365

```
278 Объявляет — HRESULT Result = S_OK;
279 Записывает в OutputType значение EOutputType::HardwareWin8Plus
281 Объявляет — bool bNeedsNew = !SharedTexture.IsValid() || (SampleDim.X != OutputDim.X || SampleDim.Y != OutputDim.Y);
283 Если (bNeedsNew)
285   Записывает в SampleDim значение OutputDim
288   Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
289   Записывает в TextureDesc.Width значение SampleDim.X
290   Записывает в TextureDesc.Height значение SampleDim.Y
291   Записывает в TextureDesc.MipLevels значение 1
292   Записывает в TextureDesc.ArraySize значение 1
293   Записывает в TextureDesc.Format значение DXGI_FORMAT_NV12
294   Записывает в TextureDesc.SampleDesc.Count значение 1
295   Записывает в TextureDesc.SampleDesc.Quality значение 0
296   Записывает в TextureDesc.Usage значение D3D11_USAGE_DEFAULT
297   Записывает в TextureDesc.BindFlags значение 0
298   Записывает в TextureDesc.CPUAccessFlags значение 0
299   Записывает в TextureDesc.MiscFlags значение D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX
300   Если (FAILED(Result = InD3D11Device->CreateTexture2D(&TextureDesc, nullptr, SharedTexture.GetInitReference())))
302     Вызывает UE_LOGF(LogVideoDecoder, Error, "ID3D11Device::CreateTexture2D() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
303     Возвращает false
305   Записывает в D3D11Device значение InD3D11Device
309 Если (SharedTexture)
312   Объявляет — TRefCountPtr<IMFMediaBuffer> MediaBuffer;
313   Если (FAILED(Result = InMFSample->GetBufferByIndex(0, MediaBuffer.GetInitReference())))
315     Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFSample::GetBufferByIndex() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
316     Возвращает false
318   Объявляет — TRefCountPtr<IMFDXGIBuffer> DXGIBuffer;
319   Если (FAILED(Result = MediaBuffer->QueryInterface(__uuidof(IMFDXGIBuffer), (void**)DXGIBuffer.GetInitReference())))
321     Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::QueryInterface(IMFDXGIBuffer) failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
322     Возвращает false
324   Объявляет — TRefCountPtr<ID3D11Texture2D> DecoderTexture;
325   Если (FAILED(Result = DXGIBuffer->GetResource(IID_PPV_ARGS(DecoderTexture.GetInitReference()))))
327     Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFDXGIBuffer::GetResource() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
328     Возвращает false
330   Объявляет — uint32 ViewIndex = 0;
331   Если (FAILED(Result = DXGIBuffer->GetSubresourceIndex(&ViewIndex)))
333     Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFDXGIBuffer::GetSubresourceIndex() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
334     Возвращает false
338   Объявляет — D3D11_BOX SrcBox;
339   Записывает в SrcBox.left значение 0
340   Записывает в SrcBox.top значение 0
341   Записывает в SrcBox.front значение 0
342   Записывает в SrcBox.right значение OutputDim.X
343   Записывает в SrcBox.bottom значение OutputDim.Y
344   Записывает в SrcBox.back значение 1
346   Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
347   Записывает в Result значение SharedTexture->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
348   Если (KeyedMutex)
351     Если (SUCCEEDED(Result = KeyedMutex->AcquireSync(0, 0)))
354       Вызывает InDeviceContext->CopySubresourceRegion(SharedTexture, 0, 0, 0, 0, DecoderTexture, ViewIndex, &SrcBox)
357       Вызывает KeyedMutex->ReleaseSync(1)
362   Вызывает InDeviceContext->Flush()
364 Возвращает true
```

<a id="sym-1161252"></a>

## AVEncoder::FF5PlayerVideoDecoderOutputDX::ShutdownPoolable

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 367 · function

```
void AVEncoder::FF5PlayerVideoDecoderOutputDX::ShutdownPoolable()
```

AST · строки 367–408

```
369 Если (OutputType == EOutputType::HardwareWin8Plus)
372   Объявляет — TRefCountPtr<IDXGIResource> OtherResource(nullptr);
373   Если (SharedTexture)
375     Вызывает SharedTexture->QueryInterface(__uuidof(IDXGIResource), (void**)&OtherResource)
378   Если (OtherResource)
380     Объявляет — HANDLE SharedHandle = nullptr;
381     Если (SUCCEEDED(OtherResource->GetSharedHandle(&SharedHandle)))
383       Объявляет — TRefCountPtr<ID3D11Resource> SharedResource;
384       Вызывает D3D11Device->OpenSharedResource(SharedHandle, __uuidof(ID3D11Texture2D), (void**)&SharedResource)
385       Если (SharedResource)
387         Объявляет — TRefCountPtr<IDXGIKeyedMutex> KeyedMutex;
388         Вызывает OtherResource->QueryInterface(_uuidof(IDXGIKeyedMutex), (void**)&KeyedMutex)
390         Если (KeyedMutex)
393           Если (SUCCEEDED(KeyedMutex->AcquireSync(1, 0)))
396             Вызывает KeyedMutex->ReleaseSync(0)
398           Иначе
398             Если (SUCCEEDED(KeyedMutex->AcquireSync(2, 0)))
401               Вызывает KeyedMutex->ReleaseSync(0)
```

<a id="sym-1161253"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::FVideoDecoderOutputH264_Windows

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 426 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderOutputH264_Windows::FVideoDecoderOutputH264_Windows()
```

AST · строки 426–427

```
427 Пустое тело функции.
```

<a id="sym-1161254"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::~FVideoDecoderOutputH264_Windows

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 431 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderOutputH264_Windows::~FVideoDecoderOutputH264_Windows()
```

AST · строки 431–432

```
432 Пустое тело функции.
```

<a id="sym-1161255"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::AddRef

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 435 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 AVEncoder::FVideoDecoderOutputH264_Windows::AddRef()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-1161256"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::Release

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 440 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::Release()
```

AST · строки 440–453

```
442 Объявляет — int32 c = FPlatformAtomics::InterlockedDecrement(&RefCount);
446 Если (c == 0)
448   Операция — delete NativeDecoderOutput
449   Записывает в NativeDecoderOutput значение nullptr
450   Операция — delete this
452 Возвращает c
```

<a id="sym-1161257"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetIsValid

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 455 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetIsValid(bool bInIsValid)
```

Выполняет присваивание bIsValid из bInIsValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 455–458

```
457 Записывает в bIsValid значение bInIsValid
```

<a id="sym-1161258"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetIsValid

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 459 · function

```
bool AVEncoder::FVideoDecoderOutputH264_Windows::GetIsValid() const
```

AST · строки 459–462

```
461 Возвращает bIsValid
```

<a id="sym-1161259"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetWidth

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 464 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetWidth(int32 InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 464–467

```
466 Записывает в Width значение InWidth
```

<a id="sym-1161260"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetWidth

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 468 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetWidth() const
```

AST · строки 468–471

```
470 Возвращает Width
```

<a id="sym-1161261"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetHeight

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 472 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetHeight(int32 InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 472–475

```
474 Записывает в Height значение InHeight
```

<a id="sym-1161262"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetHeight

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 476 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetHeight() const
```

AST · строки 476–479

```
478 Возвращает Height
```

<a id="sym-1161263"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetPTS

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 480 · function

```
int64 AVEncoder::FVideoDecoderOutputH264_Windows::GetPTS() const
```

AST · строки 480–483

```
482 Возвращает PTS
```

<a id="sym-1161264"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetPTS

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 484 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetPTS(int64 InPTS)
```

Выполняет присваивание PTS из InPTS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 484–487

```
486 Записывает в PTS значение InPTS
```

<a id="sym-1161265"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetAllocatedBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 490 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutputH264_Windows::GetAllocatedBuffer() const
```

Применяет унарный оператор & к Buffer и возвращает результат.

Границы Ctags · строки 490–494

```
493 Возвращает &Buffer
```

<a id="sym-1161266"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetCropLeft

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 496 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetCropLeft(int32 InCrop)
```

Выполняет присваивание CropLeft из InCrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 496–499

```
498 Записывает в CropLeft значение InCrop
```

<a id="sym-1161267"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetCropLeft

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 500 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetCropLeft() const
```

AST · строки 500–503

```
502 Возвращает CropLeft
```

<a id="sym-1161268"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetCropRight

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 504 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetCropRight(int32 InCrop)
```

Выполняет присваивание CropRight из InCrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 504–507

```
506 Записывает в CropRight значение InCrop
```

<a id="sym-1161269"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetCropRight

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 508 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetCropRight() const
```

AST · строки 508–511

```
510 Возвращает CropRight
```

<a id="sym-1161270"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetCropTop

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 512 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetCropTop(int32 InCrop)
```

Выполняет присваивание CropTop из InCrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 512–515

```
514 Записывает в CropTop значение InCrop
```

<a id="sym-1161271"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetCropTop

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 516 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetCropTop() const
```

AST · строки 516–519

```
518 Возвращает CropTop
```

<a id="sym-1161272"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetCropBottom

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 520 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetCropBottom(int32 InCrop)
```

Выполняет присваивание CropBottom из InCrop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 520–523

```
522 Записывает в CropBottom значение InCrop
```

<a id="sym-1161273"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetCropBottom

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 524 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetCropBottom() const
```

AST · строки 524–527

```
526 Возвращает CropBottom
```

<a id="sym-1161274"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetAspectX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 528 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetAspectX(int32 InAspect)
```

Выполняет присваивание AspectX из InAspect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 528–531

```
530 Записывает в AspectX значение InAspect
```

<a id="sym-1161275"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetAspectX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 532 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetAspectX() const
```

AST · строки 532–535

```
534 Возвращает AspectX
```

<a id="sym-1161276"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetAspectY

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 536 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetAspectY(int32 InAspect)
```

Выполняет присваивание AspectY из InAspect. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 536–539

```
538 Записывает в AspectY значение InAspect
```

<a id="sym-1161277"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetAspectY

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 540 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetAspectY() const
```

AST · строки 540–543

```
542 Возвращает AspectY
```

<a id="sym-1161278"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetPitchX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 544 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetPitchX(int32 InPitch)
```

Выполняет присваивание PitchX из InPitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–547

```
546 Записывает в PitchX значение InPitch
```

<a id="sym-1161279"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetPitchX

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 548 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetPitchX() const
```

AST · строки 548–551

```
550 Возвращает PitchX
```

<a id="sym-1161280"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetPitchY

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 552 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetPitchY(int32 InPitch)
```

Выполняет присваивание PitchY из InPitch. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 552–555

```
554 Записывает в PitchY значение InPitch
```

<a id="sym-1161281"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetPitchY

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 556 · function

```
int32 AVEncoder::FVideoDecoderOutputH264_Windows::GetPitchY() const
```

AST · строки 556–559

```
558 Возвращает PitchY
```

<a id="sym-1161282"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetColorFormat

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 560 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetColorFormat(uint32 InColorFormat)
```

Выполняет присваивание ColorFormat из InColorFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в ColorFormat значение InColorFormat
```

<a id="sym-1161283"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetColorFormat

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 564 · function

```
uint32 AVEncoder::FVideoDecoderOutputH264_Windows::GetColorFormat() const
```

AST · строки 564–567

```
566 Возвращает ColorFormat
```

<a id="sym-1161284"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::GetBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 571 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutputH264_Windows::GetBuffer()
```

Применяет унарный оператор & к Buffer и возвращает результат.

Границы Ctags · строки 571–575

```
574 Возвращает &Buffer
```

<a id="sym-1161285"></a>

## AVEncoder::FVideoDecoderOutputH264_Windows::SetNativeDecoderOutput

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 577 · function

```
void AVEncoder::FVideoDecoderOutputH264_Windows::SetNativeDecoderOutput(FNativeVideoDecoderOutput * InNativeDecoderOutput)
```

AST · строки 577–581

```
579 Операция — delete NativeDecoderOutput
580 Записывает в NativeDecoderOutput значение InNativeDecoderOutput
```

<a id="sym-1161286"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FVideoDecoderH264_WindowsImpl

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 612 · prototype

```
AVEncoder::FVideoDecoderH264_WindowsImpl::FVideoDecoderH264_WindowsImpl()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161356)

<a id="sym-1161287"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::~FVideoDecoderH264_WindowsImpl

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 614 · prototype

```
AVEncoder::FVideoDecoderH264_WindowsImpl::~FVideoDecoderH264_WindowsImpl()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161357)

<a id="sym-1161288"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Setup

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 617 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoDecoderH264_WindowsImpl::Setup(const FInit & InInit)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161358)

<a id="sym-1161289"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 619 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_WindowsImpl::Shutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161360)

<a id="sym-1161290"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Decode

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 622 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDecodeResult AVEncoder::FVideoDecoderH264_WindowsImpl::Decode(const FVideoDecoderInput * InInput)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161362)

<a id="sym-1161291"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::FDecoderOutputBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 640 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::FDecoderOutputBuffer()
```

AST · строки 640–644

```
642 Записывает в OutputStreamInfo значение {}
643 Записывает в OutputBuffer значение {}
```

<a id="sym-1161292"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::~FDecoderOutputBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 645 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::~FDecoderOutputBuffer()
```

AST · строки 645–652

```
647 Вызывает UnprepareAfterProcess()
648 Если (OutputBuffer.pSample)
650   Вызывает OutputBuffer.pSample->Release()
```

<a id="sym-1161293"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::DetachOutputSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 653 · function

```
TRefCountPtr<IMFSample> AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::DetachOutputSample()
```

AST · строки 653–662

```
655 Объявляет — TRefCountPtr<IMFSample> pOutputSample;
656 Если (OutputBuffer.pSample)
658   Записывает в pOutputSample значение TRefCountPtr<IMFSample>(OutputBuffer.pSample, false)
659   Записывает в OutputBuffer.pSample значение nullptr
661 Возвращает pOutputSample
```

<a id="sym-1161294"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::PrepareForProcess

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 663 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::PrepareForProcess()
```

AST · строки 663–668

```
665 Записывает в OutputBuffer.dwStatus значение 0
666 Записывает в OutputBuffer.dwStreamID значение 0
667 Записывает в OutputBuffer.pEvents значение nullptr
```

<a id="sym-1161295"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::UnprepareAfterProcess

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 669 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::FDecoderOutputBuffer::UnprepareAfterProcess()
```

AST · строки 669–678

```
671 Если (OutputBuffer.pEvents)
675   Вызывает OutputBuffer.pEvents->Release()
676   Записывает в OutputBuffer.pEvents значение nullptr
```

<a id="sym-1161296"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::IsWindows8Plus

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 684 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::IsWindows8Plus()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 684–685

```
685 Возвращает true
```

<a id="sym-1161297"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StaticInitializeResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 687 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::StaticInitializeResources()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161330)

<a id="sym-1161298"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StaticReleaseResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 688 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::StaticReleaseResources()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161331)

<a id="sym-1161299"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateD3DResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 690 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CreateD3DResources()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161332)

<a id="sym-1161300"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ReleaseD3DResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 691 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::ReleaseD3DResources()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161333)

<a id="sym-1161301"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::SetupFirstUseResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 693 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::SetupFirstUseResources()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161361)

<a id="sym-1161302"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderInstance

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 695 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderInstance()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161343)

<a id="sym-1161303"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ProcessDecoding

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 697 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::ProcessDecoding(FInputToDecode * InInput)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161351)

<a id="sym-1161304"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CopyTexture

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 698 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CopyTexture(const TRefCountPtr<IMFSample> & DecodedOutputSample,FF5PlayerVideoDecoderOutputDX * DecoderOutput,FIntPoint OutputDim,FIntPoint NativeDim)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161352)

<a id="sym-1161305"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ConvertDecodedImage

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 699 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::ConvertDecodedImage(const TRefCountPtr<IMFSample> & DecodedOutputSample)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161353)

<a id="sym-1161306"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 701 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSample()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161347)

<a id="sym-1161307"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSampleBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 702 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSampleBuffer(int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161348)

<a id="sym-1161308"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ReturnUnusedApplicationOutputSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 703 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::ReturnUnusedApplicationOutputSample()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161349)

<a id="sym-1161309"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::PurgeAllPendingOutput

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 704 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::PurgeAllPendingOutput()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161355)

<a id="sym-1161310"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderOutputBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 707 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderOutputBuffer()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161350)

<a id="sym-1161311"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateWorkerThread

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 710 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::CreateWorkerThread()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161344)

<a id="sym-1161312"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StopWorkerThread

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 711 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::StopWorkerThread()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161346)

<a id="sym-1161313"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::WorkerThreadFN

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 712 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::WorkerThreadFN()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161354)

<a id="sym-1161314"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::PerformAsyncShutdown

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 713 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::PerformAsyncShutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161359)

<a id="sym-1161315"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FallbackToSwDecoding

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 716 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::FallbackToSwDecoding(FString Reason)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161334)

<a id="sym-1161316"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ReconfigureForSwDecoding

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 717 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::ReconfigureForSwDecoding(FString Reason)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161335)

<a id="sym-1161317"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderCreate

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 718 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderCreate()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161336)

<a id="sym-1161318"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Configure

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 719 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::Configure()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161337)

<a id="sym-1161319"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StartStreaming

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 720 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::StartStreaming()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161338)

<a id="sym-1161320"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetInputType

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 721 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetInputType()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161339)

<a id="sym-1161321"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetOutputType

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 722 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetOutputType()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161340)

<a id="sym-1161322"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderVerifyStatus

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 723 · prototype

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderVerifyStatus()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161341)

<a id="sym-1161323"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderDestroy

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 724 · prototype

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderDestroy()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161342)

<a id="sym-1161324"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDXDeviceInfo::FDXDeviceInfo

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 729 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::FDXDeviceInfo::FDXDeviceInfo()
```

AST · строки 729–730

```
729 Инициализирует — : DxVersion(ED3DVersion::VersionUnknown)
730 Пустое тело функции.
```

<a id="sym-1161325"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDXDeviceInfo::~FDXDeviceInfo

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 731 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::FDXDeviceInfo::~FDXDeviceInfo()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает Reset()
```

<a id="sym-1161326"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FDXDeviceInfo::Reset

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 735 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::FDXDeviceInfo::Reset()
```

AST · строки 735–744

```
738 Записывает в DxDevice значение nullptr
739 Записывает в DxDeviceContext значение nullptr
740 Записывает в DxDeviceManager значение nullptr
741 Записывает в DxVersion значение ED3DVersion::VersionUnknown
742 Записывает в DxMainAppDevice11 значение nullptr
743 Записывает в DxMainAppDevice12 значение nullptr
```

<a id="sym-1161327"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::AsyncShutdownProc

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 808 · function

```
DWORD WINAPI AVEncoder::FVideoDecoderH264_WindowsImpl::AsyncShutdownProc(LPVOID lpParameter)
```

AST · строки 808–812

```
810 Вызывает static_cast<FVideoDecoderH264_WindowsImpl*>(lpParameter)->PerformAsyncShutdown()
811 Возвращает 0
```

<a id="sym-1161328"></a>

## AVEncoder::FVideoDecoderH264_Windows::Register

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 825 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Windows::Register(FVideoDecoderFactory & InFactory)
```

AST с фрагментами · строки 825–838

```
828 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderInfo DecoderInfo;
830 Записывает в DecoderInfo.CodecType значение ECodecType::H264
831 Записывает в DecoderInfo.MaxWidth значение 1920
832 Записывает в DecoderInfo.MaxHeight значение 1088
834 Вызывает InFactory.Register(DecoderInfo, []() { return new FVideoDecoderH264_WindowsImpl(); })
837 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161329"></a>

## AVEncoder::FVideoDecoderH264_Windows::Register::__anonca5ebf260202

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 834 · function

```
AVEncoder::FVideoDecoderH264_Windows::Register::__anonca5ebf260202()
```

Лямбда AST · строки 834–836

```
834 Захват лямбды — []
835 Возвращает new FVideoDecoderH264_WindowsImpl()
```

<a id="sym-1161330"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StaticInitializeResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 845 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::StaticInitializeResources()
```

AST · строки 845–881

```
847 Объявляет — FScopeLock Lock(&GlobalLock);
848 Если (GlobalInitCount++ == 0)
851   Если (FWindowsPlatformMisc::VerifyWindowsVersion(6, 2))
854     Объявляет — bool bOk = FPlatformProcess::GetDllHandle(TEXT("mf.dll")) && FPlatformProcess::GetDllHandle(TEXT("mfplat.dll")) && FPlatformProcess::GetDllHandle(TEXT("msmpeg2vdec.dll"));
857     Если (bOk)
860       Объявляет — HRESULT Result = MFStartup(MF_VERSION);
861       Если (SUCCEEDED(Result))
863         Записывает в bGlobalMFStartedUp значение true
865       Иначе
867         Вызывает UE_LOGF(LogVideoDecoder, Error, "MFStartup() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
870     Иначе
872       Вызывает UE_LOGF(LogVideoDecoder, Error, "Not all required DLLs were loaded")
875   Иначе
877     Вызывает UE_LOGF(LogVideoDecoder, Error, "Windows versions less than Windows 8 are not supported")
880 Возвращает bGlobalMFStartedUp
```

<a id="sym-1161331"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StaticReleaseResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 887 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::StaticReleaseResources()
```

AST · строки 887–898

```
889 Объявляет — FScopeLock Lock(&GlobalLock);
890 Если (--GlobalInitCount == 0)
892   Если (bGlobalMFStartedUp)
894     Вызывает MFShutdown()
895     Записывает в bGlobalMFStartedUp значение false
```

<a id="sym-1161332"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateD3DResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 904 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CreateD3DResources()
```

AST с фрагментами · строки 904–1078

```
907 Объявляет — void* ApplicationD3DDevice = nullptr;
908 Объявляет — int32_t ApplicationD3DDeviceVersion = 0;
909 Объявляет — bool bOk = false;
910 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderMethodsWindows* AllocationMethods = reinterpret_cast<FVideoDecoderMethodsWindows*>(GetAllocationInterfaceMethods());
912 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
946 Операция — else { PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(LogVideoDecoder, Error, "Incorrect video decoder allocation interface is set. Is %08x, should be %08x", AllocationMethods->MagicCookie, 0x57696e58)
950 Фрагмент с неоднозначным синтаксисом — PRAGMA_ENABLE_DEPRECATION_WARNINGS }
```

<a id="sym-1161333"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ReleaseD3DResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1084 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::ReleaseD3DResources()
```

Передаёт управление DXDeviceInfo.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1084–1087

```
1086 Вызывает DXDeviceInfo.Reset()
```

<a id="sym-1161334"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FallbackToSwDecoding

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1093 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::FallbackToSwDecoding(FString Reason)
```

AST · строки 1093–1137

```
1095 Ветка препроцессора — #if PLATFORM_WINDOWS
1096   Если (!bIsHardwareAccelerated)
1098     Возвращает false
1101   Вызывает UE_LOGF(LogVideoDecoder, Display, "FallbackToSwDecoding: %ls", *Reason)
1103   Записывает в bIsHardwareAccelerated значение false
1105   Если (IsWindows8Plus())
1109     Объявляет — HRESULT Result = S_OK;
1110     Объявляет — TRefCountPtr<ID3D10Multithread> DxMultithread;
1111     Если (DXDeviceInfo.DxMainAppDevice11.IsValid())
1113       Записывает в Result значение DXDeviceInfo.DxMainAppDevice11->QueryInterface(__uuidof(ID3D10Multithread), (void**)DxMultithread.GetInitReference())
1115     Иначе
1115       Если (DXDeviceInfo.DxMainAppDevice12.IsValid())
1117         Записывает в Result значение DXDeviceInfo.DxMainAppDevice12->QueryInterface(__uuidof(ID3D10Multithread), (void**)DxMultithread.GetInitReference())
1119       Иначе
1121         Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to set video decoder into software mode (main D3D device multithread protect). No application D3D device set")
1122         Возвращает false
1124     Если (SUCCEEDED(Result) && DxMultithread.IsValid())
1126       Вызывает DxMultithread->SetMultithreadProtected(1)
1127       Возвращает true
1129     Иначе
1131       Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to set video decoder into software mode (main D3D device multithread protect) with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1132       Возвращает false
1136 Возвращает false
```

<a id="sym-1161335"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ReconfigureForSwDecoding

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1143 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::ReconfigureForSwDecoding(FString Reason)
```

AST · строки 1143–1166

```
1145 Записывает в bRequiresReconfigurationForSW значение true
1146 Если (!FallbackToSwDecoding(MoveTemp(Reason)))
1148   Возвращает false
1152 Если (DecoderTransform.GetReference())
1154   Объявляет — HRESULT Result;
1155   Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, 0)
1156   Если (SUCCEEDED(Result))
1158     Возвращает true
1160   Иначе
1162     Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to set video decoder into software mode (unset D3D manager) with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1165 Возвращает false
```

<a id="sym-1161336"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderCreate

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1172 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderCreate()
```

AST с фрагментами · строки 1172–1265

```
1174 Объявляет — TRefCountPtr<IMFAttributes> Attributes;
1175 Объявляет — TRefCountPtr<IMFTransform> Decoder;
1176 Объявляет — HRESULT Result;
1178 Если (Electra::IsWindows8Plus())
1181   Записывает в Result значение DXDeviceInfo.DxDevice->GetDeviceRemovedReason()
1182   Если (Result != S_OK)
1184     Вызывает UE_LOGF(LogVideoDecoder, Error, "D3D device loss detected. Reason 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1185     Возвращает false
1189 Записывает в Result значение CoCreateInstance(MFTmsH264Decoder, nullptr, CLSCTX_INPROC_SERVER, IID_IMFTransform, reinterpret_cast<void**>(&Decoder))
1190 Если (FAILED(Result))
1192   Вызывает UE_LOGF(LogVideoDecoder, Error, "CoCreateInstance() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1193   Возвращает false
1195 Записывает в Result значение Decoder->GetAttributes(Attributes.GetInitReference())
1196 Если (FAILED(Result))
1198   Вызывает UE_LOGF(LogVideoDecoder, Error, "GetAttributes() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1199   Возвращает false
1202 Ветка препроцессора — #if PLATFORM_WINDOWS
1204   Если ((0))
1206     Вызывает FallbackToSwDecoding(FString::Printf(TEXT("Windows %s"), *FWindowsPlatformMisc::GetOSVersion()))
1208   Фрагмент с неоднозначным синтаксисом — else
1212 Если (IsWindows8Plus())
1214   Объявляет — uint32 IsDX11Aware = 0;
1215   Записывает в Result значение Attributes->GetUINT32(MF_SA_D3D11_AWARE, &IsDX11Aware)
1216   Если (FAILED(Result))
1218     Вызывает FallbackToSwDecoding(TEXT("Failed to get MF_SA_D3D11_AWARE"))
1220   Иначе
1220     Если (IsDX11Aware == 0)
1222       Вызывает FallbackToSwDecoding(TEXT("Not MF_SA_D3D11_AWARE"))
1224     Иначе
1224       Если (FAILED(Result = Decoder->ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, reinterpret_cast<ULONG_PTR>(DXDeviceInfo.DxDeviceManager.GetReference()))))
1226         Вызывает FallbackToSwDecoding(FString::Printf(TEXT("Failed to set MFT_MESSAGE_SET_D3D_MANAGER: 0x%X %s"), (uint32)Result, *GetComErrorDescription(Result)))
1229 Ветка препроцессора — #if 0 // PLATFORM_WINDOWS
1231   Операция — else // Windows 7 { if (!DXDeviceInfo->Dx9Device || !DXDeviceInfo->Dx9DeviceManager) { FallbackToSwDecoding(TEXT("Failed to create DirectX 9 device / device manager")); } uint32 IsD3DAware = 0; Result = Attributes->GetUINT32(MF_SA_D3D_AWARE, &IsD3DAware)
1240   Если (FAILED(Result))
1242     Вызывает FallbackToSwDecoding(TEXT("Failed to get MF_SA_D3D_AWARE"))
1244   Иначе
1244     Если (IsD3DAware == 0)
1246       Вызывает FallbackToSwDecoding(TEXT("Not MF_SA_D3D_AWARE"))
1248     Иначе
1248       Если (FAILED(Result = Decoder->ProcessMessage(MFT_MESSAGE_SET_D3D_MANAGER, reinterpret_cast<ULONG_PTR>(DXDeviceInfo->Dx9DeviceManager.GetReference()))))
1250         Вызывает FallbackToSwDecoding(FString::Printf(TEXT("Failed to set MFT_MESSAGE_SET_D3D_MANAGER: 0x%08x %s"), Result, *GetComErrorDescription(Result)))
1252   Фрагмент с неоднозначным синтаксисом — }
1257 Если (FAILED(Result = Attributes->SetUINT32(CODECAPI_AVLowLatencyMode, 1)))
1262 Записывает в DecoderTransform значение Decoder
1264 Возвращает true
```

<a id="sym-1161337"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Configure

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1271 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::Configure()
```

AST · строки 1271–1303

```
1274 Если (!DecoderSetInputType())
1276   Возвращает false
1278 Если (bRequiresReconfigurationForSW)
1280   Возвращает false
1284 Если (!DecoderSetOutputType())
1286   Возвращает false
1288 Если (bRequiresReconfigurationForSW)
1290   Возвращает false
1294 Если (!DecoderVerifyStatus())
1296   Возвращает false
1298 Если (bRequiresReconfigurationForSW)
1300   Возвращает false
1302 Возвращает true
```

<a id="sym-1161338"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StartStreaming

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1309 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::StartStreaming()
```

AST · строки 1309–1325

```
1311 Объявляет — HRESULT Result;
1312 Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0)
1313 Если (FAILED(Result))
1315   Вызывает UE_LOGF(LogVideoDecoder, Error, "MFT_MESSAGE_NOTIFY_BEGIN_STREAMING failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1316   Возвращает false
1318 Записывает в Result значение DecoderTransform->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0)
1319 Если (FAILED(Result))
1321   Вызывает UE_LOGF(LogVideoDecoder, Error, "MFT_MESSAGE_NOTIFY_START_OF_STREAM failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1322   Возвращает false
1324 Возвращает true
```

<a id="sym-1161339"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetInputType

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1331 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetInputType()
```

AST с фрагментами · строки 1331–1383

```
1333 Объявляет — TRefCountPtr<IMFMediaType> InputMediaType;
1334 Объявляет — HRESULT Result;
1337 Записывает в Result значение MFCreateMediaType(InputMediaType.GetInitReference())
1338 Если (FAILED(Result))
1340   Вызывает UE_LOGF(LogVideoDecoder, Error, "MFCreateMediaType() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1341   Возвращает false
1343 Записывает в Result значение InputMediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)
1344 Если (SUCCEEDED(Result))
1346   Записывает в Result значение InputMediaType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_H264)
1348 Если (FAILED(Result))
1350   Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to set input media type with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1351   Возвращает false
1355 Объявляет — int32 configW, configH;
1356 Записывает в configW значение 1920
1357 Записывает в configH значение 1088
1359 Записывает в Result значение MFSetAttributeSize(InputMediaType, MF_MT_FRAME_SIZE, configW, configH)
1360 Если (FAILED(Result))
1362   Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to set video decoder input media type resolution of %d*%d with 0x%08x (%ls)", configW, configH, Result, *GetComErrorDescription(Result))
1363   Возвращает false
1366 Записывает в Result значение DecoderTransform->SetInputType(0, InputMediaType, 0)
1368 Ветка препроцессора — #if PLATFORM_WINDOWS
1369   Если (bIsHardwareAccelerated && Result == MF_E_UNSUPPORTED_D3D_TYPE)
1372     Возвращает ReconfigureForSwDecoding(TEXT("MF_E_UNSUPPORTED_D3D_TYPE"))
1374   Фрагмент с неоднозначным синтаксисом — else
1376 Если (FAILED(Result))
1378   Вызывает UE_LOGF(LogVideoDecoder, Error, "SetInputType() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1379   Возвращает false
1382 Возвращает true
```

<a id="sym-1161340"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetOutputType

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1389 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderSetOutputType()
```

AST · строки 1389–1431

```
1391 Объявляет — TRefCountPtr<IMFMediaType> OutputMediaType;
1392 Объявляет — GUID OutputMediaMajorType;
1393 Объявляет — GUID OutputMediaSubtype;
1394 Объявляет — HRESULT Result;
1398 Цикл — for(int32 TypeIndex=0; ; ++TypeIndex)
1400   Записывает в Result значение DecoderTransform->GetOutputAvailableType(0, TypeIndex, OutputMediaType.GetInitReference())
1401   Если (FAILED(Result))
1403     Вызывает UE_LOGF(LogVideoDecoder, Error, "GetOutputAvailableType() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1404     Возвращает false
1406   Записывает в Result значение OutputMediaType->GetGUID(MF_MT_MAJOR_TYPE, &OutputMediaMajorType)
1407   Если (SUCCEEDED(Result))
1409     Записывает в Result значение OutputMediaType->GetGUID(MF_MT_SUBTYPE, &OutputMediaSubtype)
1411   Если (FAILED(Result))
1413     Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to get video decoder available output media (sub-)type with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1414     Возвращает false
1416   Если (OutputMediaMajorType == MFMediaType_Video && OutputMediaSubtype == MFVideoFormat_NV12)
1418     Записывает в Result значение DecoderTransform->SetOutputType(0, OutputMediaType, 0)
1419     Если (SUCCEEDED(Result))
1421       Записывает в CurrentOutputMediaType значение OutputMediaType
1422       Возвращает true
1424     Иначе
1426       Вызывает UE_LOGF(LogVideoDecoder, Error, "SetOutputType() failed  with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1427       Возвращает false
```

<a id="sym-1161341"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderVerifyStatus

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1437 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::DecoderVerifyStatus()
```

AST · строки 1437–1492

```
1439 Объявляет — HRESULT Result;
1440 Объявляет — DWORD NumInputStreams;
1441 Объявляет — DWORD NumOutputStreams;
1443 Записывает в Result значение DecoderTransform->GetStreamCount(&NumInputStreams, &NumOutputStreams)
1444 Если (FAILED(Result))
1446   Вызывает UE_LOGF(LogVideoDecoder, Error, "GetStreamCount() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1447   Возвращает false
1449 Если (NumInputStreams != 1 || NumOutputStreams != 1)
1451   Вызывает UE_LOGF(LogVideoDecoder, Error, "Unexpected number of streams: input %d, output %d", (int32)NumInputStreams, (int32)NumOutputStreams)
1452   Возвращает false
1455 Объявляет — DWORD DecoderStatus = 0;
1456 Записывает в Result значение DecoderTransform->GetInputStatus(0, &DecoderStatus)
1457 Если (FAILED(Result))
1459   Вызывает UE_LOGF(LogVideoDecoder, Error, "GetInputStatus() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1460   Возвращает false
1462 Если (MFT_INPUT_STATUS_ACCEPT_DATA != DecoderStatus)
1464   Вызывает UE_LOGF(LogVideoDecoder, Error, "Decoder doesn't accept data, status %d", (int32)DecoderStatus)
1465   Возвращает false
1468 Записывает в Result значение DecoderTransform->GetOutputStreamInfo(0, &DecoderOutputStreamInfo)
1469 Если (FAILED(Result))
1471   Вызывает UE_LOGF(LogVideoDecoder, Error, "GetOutputStreamInfo() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1472   Возвращает false
1474 Если (!(DecoderOutputStreamInfo.dwFlags & MFT_OUTPUT_STREAM_FIXED_SAMPLE_SIZE))
1476   Возвращает ReconfigureForSwDecoding(TEXT("Incompatible H.264 decoder: Fixed sample size expected"))
1478 Если (!(DecoderOutputStreamInfo.dwFlags & MFT_OUTPUT_STREAM_WHOLE_SAMPLES))
1480   Возвращает ReconfigureForSwDecoding(TEXT("Incompatible H.264 decoder: Whole samples expected"))
1482 Если (bIsHardwareAccelerated && !(DecoderOutputStreamInfo.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES))
1484   Возвращает ReconfigureForSwDecoding(TEXT("Incompatible H.264 decoder: H/W accelerated decoder is expected to provide output samples"))
1486 Если (!bIsHardwareAccelerated && (DecoderOutputStreamInfo.dwFlags & MFT_OUTPUT_STREAM_PROVIDES_SAMPLES))
1488   Вызывает UE_LOGF(LogVideoDecoder, Error, "Incompatible H.264 decoder: s/w decoder is expected to require preallocated output samples")
1489   Возвращает false
1491 Возвращает true
```

<a id="sym-1161342"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderDestroy

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1501 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::InternalDecoderDestroy()
```

AST · строки 1501–1511

```
1503 Записывает в DecodeMode значение EDecodeMode::Undefined
1504 Записывает в DecoderTransform значение nullptr
1505 Записывает в CurrentOutputMediaType значение nullptr
1506 Записывает в NumFramesInDecoder значение 0
1507 Записывает в DecoderOutputStreamInfo значение {}
1508 Записывает в bIsHardwareAccelerated значение true
1509 Записывает в bRequiresReconfigurationForSW значение false
1510 Вызывает CurrentDecoderOutputBuffer.Reset()
```

<a id="sym-1161343"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderInstance

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1517 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderInstance()
```

AST · строки 1517–1594

```
1519 Записывает в NumFramesInDecoder значение 0
1520 Объявляет — bool bOk = true;
1523 Записывает в bIsHardwareAccelerated значение true
1524 Если (InternalDecoderCreate())
1527   Записывает в bRequiresReconfigurationForSW значение false
1528   Вызывает Configure()
1529   Если (bRequiresReconfigurationForSW)
1532     Вызывает check(!bIsHardwareAccelerated)
1534     Записывает в bRequiresReconfigurationForSW значение false
1535     Вызывает Configure()
1537     Если (bRequiresReconfigurationForSW)
1539       Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to switch H.264 decoder transform to software decoding")
1540       Записывает в bOk значение false
1545   Выбор ветви — switch(DXDeviceInfo.DxVersion)
1547     Ветка default
1549       Вызывает UE_LOGF(LogVideoDecoder, Error, "Unsupported version of DirectX")
1550       Записывает в DecodeMode значение EDecodeMode::Undefined
1551       Записывает в bOk значение false
1552       Выходит из ближайшего цикла или switch — break;
1554     Ветка FDXDeviceInfo::ED3DVersion::Version9Win7
1556       Вызывает UE_LOGF(LogVideoDecoder, Error, "DirectX9 is not supported!")
1557       Записывает в DecodeMode значение EDecodeMode::Undefined
1558       Записывает в bOk значение false
1559       Выходит из ближайшего цикла или switch — break;
1561     Ветка FDXDeviceInfo::ED3DVersion::Version11Win8
1563       Записывает в DecodeMode значение bIsHardwareAccelerated ? EDecodeMode::Win8HW : EDecodeMode::Win8SW
1564       Выходит из ближайшего цикла или switch — break;
1566     Ветка FDXDeviceInfo::ED3DVersion::Version11XB1
1568       Записывает в DecodeMode значение EDecodeMode::XB1
1569       Выходит из ближайшего цикла или switch — break;
1571     Ветка FDXDeviceInfo::ED3DVersion::Version12Win10
1573       Записывает в DecodeMode значение bIsHardwareAccelerated ? EDecodeMode::Win10HW : EDecodeMode::Win10SW
1574       Выходит из ближайшего цикла или switch — break;
1578   Если (bOk)
1580     Записывает в bOk значение StartStreaming()
1583   Если (!bOk)
1585     Вызывает InternalDecoderDestroy()
1588 Иначе
1591   Записывает в bOk значение false
1593 Возвращает bOk
```

<a id="sym-1161344"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateWorkerThread

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1597 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::CreateWorkerThread()
```

AST · строки 1597–1602

```
1600 Записывает в bTerminateWorkerThread значение false
1601 Записывает в WorkerThread значение MakeUnique<FThread>(TEXT("AVEncoder::WindowsH264DecoderMFT"), [this]() { WorkerThreadFN(); })
```

<a id="sym-1161345"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateWorkerThread::__anonca5ebf260302

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1601 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::CreateWorkerThread::__anonca5ebf260302()
```

Лямбда AST · строки 1601–1601

```
1601 Захват лямбды — [this]
1601 Вызывает WorkerThreadFN()
```

<a id="sym-1161346"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::StopWorkerThread

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1604 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::StopWorkerThread()
```

AST · строки 1604–1610

```
1606 Записывает в bTerminateWorkerThread значение true
1607 Вызывает WorkerThreadSignalHaveWork.Signal()
1608 Вызывает WorkerThread->Join()
1609 Вызывает WorkerThread.Reset()
```

<a id="sym-1161347"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1613 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSample()
```

AST · строки 1613–1619

```
1615 Если (!CurrentApplicationOutputSample)
1617   Записывает в CurrentApplicationOutputSample значение new FVideoDecoderOutputH264_Windows
```

<a id="sym-1161348"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSampleBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1621 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::AllocateApplicationOutputSampleBuffer(int32 Width,int32 Height)
```

AST с фрагментами · строки 1621–1705

```
1623 Вызывает check(CurrentApplicationOutputSample)
1627 Вызывает CurrentApplicationOutputSample->SetWidth(Width)
1628 Вызывает CurrentApplicationOutputSample->SetHeight(Height)
1632 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderAllocFrameBufferParams ap {};
1634 Объявляет — EFrameBufferAllocReturn ar;
1635 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (DecodeMode == EDecodeMode::Win8HW)
1639 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ap.FrameBufferType = EFrameBufferType::CODEC_TextureHandle;
1641 Записывает в ap.AllocSize значение sizeof(ID3D11Texture2D*)
1642 Записывает в ap.AllocAlignment значение alignof(ID3D11Texture2D*)
1643 Записывает в ap.AllocFlags значение 0
1645 Записывает в ap.Width значение Width
1646 Записывает в ap.Height значение Height
1647 Записывает в ap.BytesPerPixel значение 1
1648 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1650 Объявляет — else if (DecodeMode == EDecodeMode::Win10HW || DecodeMode == EDecodeMode::Win10SW || DecodeMode == EDecodeMode::XB1)
1653 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ap.FrameBufferType = EFrameBufferType::CODEC_RawBuffer;
1655 Записывает в ap.AllocSize значение Width * Height * 3 / 2
1656 Записывает в ap.AllocAlignment значение 1
1657 Записывает в ap.AllocFlags значение 0
1658 Записывает в ap.Width значение Width
1659 Записывает в ap.Height значение Height
1660 Записывает в ap.BytesPerPixel значение 1
1661 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1663 Объявляет — else if (DecodeMode == EDecodeMode::Win8SW)
1666 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ap.FrameBufferType = EFrameBufferType::CODEC_TextureObject;
1668 Записывает в ap.AllocSize значение sizeof(ID3D11Texture2D*)
1669 Записывает в ap.AllocAlignment значение alignof(ID3D11Texture2D*)
1670 Записывает в ap.AllocFlags значение 0
1671 Записывает в ap.Width значение Width
1672 Записывает в ap.Height значение Height
1673 Записывает в ap.BytesPerPixel значение 1
1674 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
1676 Операция — else { UE_LOGF(LogVideoDecoder, Error, "Unsupported decoding mode")
1679 Возвращает false
```

<a id="sym-1161349"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ReturnUnusedApplicationOutputSample

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1707 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::ReturnUnusedApplicationOutputSample()
```

AST с фрагментами · строки 1707–1722

```
1709 Если (CurrentApplicationOutputSample)
1711   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1716   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CurrentApplicationOutputSample->Release();
1718   Записывает в CurrentApplicationOutputSample значение nullptr
1720 Операция — delete CurrentSoftwareDecoderOutput
1721 Записывает в CurrentSoftwareDecoderOutput значение nullptr
```

<a id="sym-1161350"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderOutputBuffer

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1725 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CreateDecoderOutputBuffer()
```

AST с фрагментами · строки 1725–1754

```
1727 Объявляет — TUniquePtr<FDecoderOutputBuffer> NewDecoderOutputBuffer(new FDecoderOutputBuffer());
1728 Объявляет — HRESULT Result;
1730 Вызывает VERIFY_HR(DecoderTransform->GetOutputStreamInfo(0, &NewDecoderOutputBuffer->OutputStreamInfo), TEXT("Failed to get video decoder output stream information"))
1732 Если ((NewDecoderOutputBuffer->OutputStreamInfo.dwFlags & (MFT_OUTPUT_STREAM_PROVIDES_SAMPLES | MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES)) == 0)
1734   Вызывает check(bIsHardwareAccelerated == false)
1735   Ветка препроцессора — #if PLATFORM_WINDOWS
1736     Вызывает check(CurrentSoftwareDecoderOutput)
1737     Если (CurrentSoftwareDecoderOutput)
1739       Записывает в NewDecoderOutputBuffer->OutputBuffer.pSample значение CurrentSoftwareDecoderOutput->GetMFSample().GetReference()
1740       Если (NewDecoderOutputBuffer->OutputBuffer.pSample)
1743         Вызывает NewDecoderOutputBuffer->OutputBuffer.pSample->AddRef()
1746     Фрагмент с неоднозначным синтаксисом — else
1749   Возвращает false
1752 Записывает в CurrentDecoderOutputBuffer значение MoveTemp(NewDecoderOutputBuffer)
1753 Возвращает true
```

<a id="sym-1161351"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ProcessDecoding

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1757 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::ProcessDecoding(FInputToDecode * InInput)
```

AST с фрагментами · строки 1757–1884

```
1759 Если (DecoderTransform.GetReference() && InInput)
1762   Объявляет — TRefCountPtr<IMFSample> InputSample;
1763   Объявляет — TRefCountPtr<IMFMediaBuffer> InputSampleBuffer;
1764   Объявляет — BYTE* pbNewBuffer = nullptr;
1765   Объявляет — DWORD dwMaxBufferSize = 0;
1766   Объявляет — DWORD dwSize = 0;
1767   Объявляет — LONGLONG llSampleTime = 0;
1768   Объявляет — HRESULT Result;
1770   Вызывает VERIFY_HR(MFCreateSample(InputSample.GetInitReference()), TEXT("Failed to create video decoder input sample"))
1771   Вызывает VERIFY_HR(MFCreateMemoryBuffer((DWORD)InInput->Data.Num(), InputSampleBuffer.GetInitReference()), TEXT("Failed to create video decoder input sample memory buffer"))
1772   Вызывает VERIFY_HR(InputSample->AddBuffer(InputSampleBuffer.GetReference()), TEXT("Failed to set video decoder input buffer with sample"))
1773   Вызывает VERIFY_HR(InputSampleBuffer->Lock(&pbNewBuffer, &dwMaxBufferSize, &dwSize), TEXT("Failed to lock video decoder input sample buffer"))
1774   Вызывает FMemory::Memcpy(pbNewBuffer, InInput->Data.GetData(), InInput->Data.Num())
1775   Вызывает VERIFY_HR(InputSampleBuffer->Unlock(), TEXT("Failed to unlock video decoder input sample buffer"))
1776   Вызывает VERIFY_HR(InputSampleBuffer->SetCurrentLength((DWORD) InInput->Data.Num()), TEXT("Failed to set video decoder input sample buffer length"))
1778   Записывает в llSampleTime значение InInput->PTS
1779   Вызывает VERIFY_HR(InputSample->SetSampleTime(llSampleTime), TEXT("Failed to set video decoder input sample presentation time"))
1780   Вызывает VERIFY_HR(InputSample->SetUINT32(MFSampleExtension_CleanPoint, InInput->bIsKeyframe ? 1 : 0), TEXT("Failed to set video decoder input sample clean point"))
1783   Объявляет — int32 InWidth = (InInput->Width + 15) & ~15;
1784   Объявляет — int32 InHeight = (InInput->Height + 15) & ~15;
1787   Цикл с условием — while(!bTerminateWorkerThread && InputSample.IsValid())
1790     Вызывает AllocateApplicationOutputSample()
1792     Если (DecodeMode == EDecodeMode::Win8SW || DecodeMode == EDecodeMode::Win10SW)
1795       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1804       Если (!CurrentSoftwareDecoderOutput)
1806         Записывает в CurrentSoftwareDecoderOutput значение new FF5PlayerVideoDecoderOutputDX
1808       Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1817     Если (!CurrentDecoderOutputBuffer.Get())
1819       Если (!CreateDecoderOutputBuffer())
1821         Возвращает false
1825     Вызывает CurrentDecoderOutputBuffer->PrepareForProcess()
1826     Объявляет — DWORD dwStatus = 0;
1827     Записывает в Result значение DecoderTransform->ProcessOutput(0, 1, &CurrentDecoderOutputBuffer->OutputBuffer, &dwStatus)
1828     Вызывает CurrentDecoderOutputBuffer->UnprepareAfterProcess()
1830     Если (Result == MF_E_TRANSFORM_NEED_MORE_INPUT)
1832       Если (InputSample.IsValid())
1835         Вызывает VERIFY_HR(DecoderTransform->ProcessInput(0, InputSample.GetReference(), 0), TEXT("Failed to process video decoder input"))
1837         Записывает в InputSample значение nullptr
1838         Операция — ++NumFramesInDecoder
1840       Иначе
1843         Возвращает true
1846     Иначе
1846       Если (Result == MF_E_TRANSFORM_STREAM_CHANGE)
1849         Если (!DecoderSetOutputType())
1851           Возвращает false
1854       Иначе
1854         Если (SUCCEEDED(Result))
1856           Объявляет — TRefCountPtr<IMFSample> DecodedOutputSample = CurrentDecoderOutputBuffer->DetachOutputSample();
1857           Вызывает CurrentDecoderOutputBuffer.Reset()
1858           Операция — --NumFramesInDecoder
1859           Если (DecodedOutputSample)
1861             Если (ConvertDecodedImage(DecodedOutputSample))
1863               Вызывает OutputQueue.Enqueue(CurrentApplicationOutputSample)
1864               Записывает в CurrentApplicationOutputSample значение nullptr
1866             Иначе
1868               Возвращает false
1872         Иначе
1874           Если (FAILED(Result))
1876             Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to process video decoder output with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1878           Возвращает false
1881   Возвращает true
1883 Возвращает false
```

<a id="sym-1161352"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::CopyTexture

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 1888 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::CopyTexture(const TRefCountPtr<IMFSample> & DecodedOutputSample,FF5PlayerVideoDecoderOutputDX * DecoderOutput,FIntPoint OutputDim,FIntPoint NativeDim)
```

AST с фрагментами · строки 1888–2057

```
1890 Ветка препроцессора — #if PLATFORM_WINDOWS
1891   Объявляет — HRESULT Result;
1892   Объявляет — DWORD BuffersNum = 0;
1893   Записывает в Result значение DecodedOutputSample->GetBufferCount(&BuffersNum)
1894   Если (FAILED(Result))
1896     Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFSample::GetBufferCount() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1897     Возвращает false
1899   Иначе
1899     Если (BuffersNum != 1)
1901       Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFSample::GetBufferCount() returned %d buffers instead of 1", (int32)BuffersNum)
1902       Возвращает false
1905   Объявляет — TRefCountPtr<IMFMediaBuffer> Buffer;
1906   Записывает в Result значение DecodedOutputSample->GetBufferByIndex(0, Buffer.GetInitReference())
1907   Если (FAILED(Result))
1909     Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFSample::GetBufferByIndex() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1910     Возвращает false
1913   Если (DecodeMode == EDecodeMode::Win8HW)
1915     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer == nullptr);
1917     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!AllocateApplicationOutputSampleBuffer(OutputDim.X, OutputDim.Y))
1920     Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to get a decode output buffer from the application!")
1921     Возвращает false
1923     Вызывает DecoderOutput->InitializeWithSharedTexture(DXDeviceInfo.DxDevice, DXDeviceInfo.DxDeviceContext, DecodedOutputSample, OutputDim)
1925   Иначе
1925     Если (DecodeMode == EDecodeMode::Win8SW)
1927       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer != nullptr);
1929       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS DecoderOutput->InitializeWithTextureBuffer(OutputDim.X, FIntPoint(OutputDim.X, OutputDim.Y));
1932     Иначе
1932       Если (DecodeMode == EDecodeMode::Win10SW)
1934         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer == nullptr);
1936         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!AllocateApplicationOutputSampleBuffer(NativeDim.X, NativeDim.Y))
1939         Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to get a decode output buffer from the application!")
1940         Возвращает false
1943         Объявляет — DWORD BufferSize = 0;
1944         Записывает в Result значение Buffer->GetCurrentLength(&BufferSize)
1945         Если (FAILED(Result))
1947           Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::GetCurrentLength() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1948           Возвращает false
1951         Объявляет — uint8* Data = nullptr;
1952         Записывает в Result значение Buffer->Lock(&Data, NULL, NULL)
1953         Если (FAILED(Result))
1955           Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::Lock() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1956           Возвращает false
1959         Вызывает DecoderOutput->InitializeWithBuffer(OutputDim.X, FIntPoint(OutputDim.X, OutputDim.Y * 3 / 2))
1962         Вызывает check(CurrentApplicationOutputSample)
1963         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check((DWORD)CurrentApplicationOutputSample->GetBuffer()->AllocatedSize >= BufferSize);
1965         Вызывает FMemory::Memcpy(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer, Data, BufferSize)
1966         Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Result = Buffer->Unlock();
1969         Если (FAILED(Result))
1971           Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::Unlock() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1972           Возвращает false
1975         Возвращает true
1977       Иначе
1977         Если (DecodeMode == EDecodeMode::Win10HW)
1979           Объявляет — TRefCountPtr<IMFDXGIBuffer> DXGIBuffer;
1980           Записывает в Result значение Buffer->QueryInterface(__uuidof(IMFDXGIBuffer), (void**)DXGIBuffer.GetInitReference())
1981           Если (FAILED(Result))
1983             Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::QueryInterface(IMFDXGIBuffer) failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1984             Возвращает false
1986           Объявляет — TRefCountPtr<ID3D11Texture2D> Texture2D;
1987           Записывает в Result значение DXGIBuffer->GetResource(IID_PPV_ARGS(Texture2D.GetInitReference()))
1988           Если (FAILED(Result))
1990             Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFDXGIBuffer::QueryInterface(ID3D11Texture2D) failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
1991             Возвращает false
1993           Объявляет — D3D11_TEXTURE2D_DESC TextureDesc;
1994           Вызывает Texture2D->GetDesc(&TextureDesc)
1995           Если (TextureDesc.Format != DXGI_FORMAT_NV12)
1997             Вызывает UE_LOGF(LogVideoDecoder, Error, "FVideoDecoderH264_WindowsImpl::CopyTexture(): Decoded texture is not in NV12 format")
1998             Возвращает false
2001           Объявляет — TRefCountPtr<IMF2DBuffer> Buffer2D;
2002           Записывает в Result значение Buffer->QueryInterface(__uuidof(IMF2DBuffer), (void**)Buffer2D.GetInitReference())
2003           Если (FAILED(Result))
2005             Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFDXGIBuffer::QueryInterface(IMF2DBuffer) failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
2006             Возвращает false
2009           Объявляет — uint8* Data = nullptr;
2010           Объявляет — LONG Pitch;
2011           Записывает в Result значение Buffer2D->Lock2D(&Data, &Pitch)
2012           Если (FAILED(Result))
2014             Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::Lock2D() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
2015             Возвращает false
2018           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer == nullptr);
2020           Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!AllocateApplicationOutputSampleBuffer(Pitch, TextureDesc.Height))
2023           Вызывает UE_LOGF(LogVideoDecoder, Error, "Failed to get a decode output buffer from the application!")
2024           Возвращает false
2026           Вызывает CurrentApplicationOutputSample->SetWidth(OutputDim.X)
2028           Вызывает CurrentApplicationOutputSample->SetHeight(TextureDesc.Height)
2029           Вызывает CurrentApplicationOutputSample->SetPitchX(Pitch)
2031           Объявляет — DWORD BufferSize = Pitch * (TextureDesc.Height * 3 / 2);
2032           Вызывает DecoderOutput->InitializeWithBuffer(Pitch, FIntPoint(TextureDesc.Width, TextureDesc.Height * 3 / 2))
2035           Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS check((DWORD)CurrentApplicationOutputSample->GetBuffer()->AllocatedSize >= BufferSize);
2037           Вызывает FMemory::Memcpy(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer, Data, BufferSize)
2038           Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Result = Buffer2D->Unlock2D();
2041           Если (FAILED(Result))
2043             Вызывает UE_LOGF(LogVideoDecoder, Error, "IMFMediaBuffer::Unlock2D() failed with 0x%08x (%ls)", Result, *GetComErrorDescription(Result))
2044             Возвращает false
2047           Возвращает true
2049         Иначе
2051           Вызывает UE_LOGF(LogVideoDecoder, Error, "FVideoDecoderH264::CopyTexture(): Unhandled D3D version")
2052           Возвращает false
2056 Возвращает true
```

<a id="sym-1161353"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::ConvertDecodedImage

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2060 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::ConvertDecodedImage(const TRefCountPtr<IMFSample> & DecodedOutputSample)
```

AST с фрагментами · строки 2060–2143

```
2062 Объявляет — HRESULT Result;
2063 Объявляет — LONGLONG llTimeStamp = 0;
2064 Объявляет — MFVideoArea videoArea {};
2065 Объявляет — UINT32 uiPanScanEnabled = 0;
2066 Объявляет — UINT32 dwInputWidth = 0;
2067 Объявляет — UINT32 dwInputHeight = 0;
2068 Объявляет — UINT32 stride = 0;
2069 Объявляет — UINT32 num=0, denom=0;
2072 Если (SUCCEEDED(Result = CurrentOutputMediaType->GetUINT32(MF_MT_PAN_SCAN_ENABLED, &uiPanScanEnabled)) && uiPanScanEnabled)
2074   Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_PAN_SCAN_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
2076 Записывает в Result значение MFGetAttributeSize(CurrentOutputMediaType.GetReference(), MF_MT_FRAME_SIZE, &dwInputWidth, &dwInputHeight)
2077 Вызывает check(SUCCEEDED(Result))
2078 Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_MINIMUM_DISPLAY_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
2079 Если (FAILED(Result))
2081   Записывает в Result значение CurrentOutputMediaType->GetBlob(MF_MT_GEOMETRIC_APERTURE, (UINT8*)&videoArea, sizeof(MFVideoArea), nullptr)
2084 Вызывает check(CurrentApplicationOutputSample)
2085 Вызывает CurrentApplicationOutputSample->SetCropLeft(0)
2086 Вызывает CurrentApplicationOutputSample->SetCropTop(0)
2087 Вызывает CurrentApplicationOutputSample->SetCropRight(dwInputWidth - videoArea.Area.cx)
2088 Вызывает CurrentApplicationOutputSample->SetCropBottom(dwInputHeight - videoArea.Area.cy)
2091 Записывает в stride значение MFGetAttributeUINT32(CurrentOutputMediaType, MF_MT_DEFAULT_STRIDE, 0)
2092 Вызывает CurrentApplicationOutputSample->SetPitchX(stride)
2095 Операция — num=0, denom=0
2096 Вызывает MFGetAttributeRatio(CurrentOutputMediaType, MF_MT_PIXEL_ASPECT_RATIO, &num, &denom)
2097 Если (!num || !denom)
2099   Записывает в num значение 1
2100   Записывает в denom значение 1
2102 Вызывает CurrentApplicationOutputSample->SetAspectX(num)
2103 Вызывает CurrentApplicationOutputSample->SetAspectY(denom)
2105 Вызывает VERIFY_HR(DecodedOutputSample->GetSampleTime(&llTimeStamp), TEXT("Failed to get video decoder output sample timestamp"))
2106 Вызывает CurrentApplicationOutputSample->SetPTS((int64) llTimeStamp)
2108 Объявляет — FF5PlayerVideoDecoderOutputDX* DecoderOutput = new FF5PlayerVideoDecoderOutputDX;
2109 Вызывает CopyTexture(DecodedOutputSample, DecoderOutput, FIntPoint(videoArea.Area.cx, videoArea.Area.cy), FIntPoint(dwInputWidth, dwInputHeight))
2110 Вызывает CurrentApplicationOutputSample->SetNativeDecoderOutput(DecoderOutput)
2111 Если (DecodeMode == EDecodeMode::Win8HW)
2113   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ID3D11Texture2D** ApplicationTexturePtr = reinterpret_cast<ID3D11Texture2D**>(CurrentApplicationOutputSample->GetBuffer()->AllocatedBuffer);
2115   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // We set the texture in the user provided buffer. Note that we do NOT add the ref count here. This is ok because we have the // DecoderOutput stored in CurrentApplicationOutputSample where it is held. If the user application code uses the texture it // will/shall attach it to a ref counter pointer to retain it. *ApplicationTexturePtr = DecoderOutput->GetTexture().GetReference();
2121 Операция — delete CurrentSoftwareDecoderOutput
2122 Записывает в CurrentSoftwareDecoderOutput значение nullptr
2124 Выбор ветви — switch(DecoderOutput->GetOutputType())
2126   Ветка default
2127     Вызывает CurrentApplicationOutputSample->SetColorFormat(0)
2128     Выходит из ближайшего цикла или switch — break;
2129   Ветка FVideoDecoderOutputDX::EOutputType::SoftwareWin7
2130     Вызывает CurrentApplicationOutputSample->SetColorFormat(1)
2131     Выходит из ближайшего цикла или switch — break;
2132   Ветка FVideoDecoderOutputDX::EOutputType::SoftwareWin8Plus
2133     Вызывает CurrentApplicationOutputSample->SetColorFormat(2)
2134     Выходит из ближайшего цикла или switch — break;
2135   Ветка FVideoDecoderOutputDX::EOutputType::HardwareWin8Plus
2136     Вызывает CurrentApplicationOutputSample->SetColorFormat(3)
2137     Выходит из ближайшего цикла или switch — break;
2138   Ветка FVideoDecoderOutputDX::EOutputType::HardwareDX9_DX12
2139     Вызывает CurrentApplicationOutputSample->SetColorFormat(4)
2140     Выходит из ближайшего цикла или switch — break;
2142 Возвращает true
```

<a id="sym-1161354"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::WorkerThreadFN

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2147 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::WorkerThreadFN()
```

AST · строки 2147–2197

```
2149 Цикл с условием — while(!bTerminateWorkerThread)
2151   Вызывает WorkerThreadSignalHaveWork.WaitAndReset()
2152   Если (bTerminateWorkerThread)
2154     Выходит из ближайшего цикла или switch — break;
2158   Объявляет — TUniquePtr<FInputToDecode> Input;
2159   Цикл с условием — while(!bTerminateWorkerThread && InputQueue.Dequeue(Input))
2161     Объявляет — bool bOk = false;
2163     Если (!DecoderTransform.GetReference())
2165       Если (Input->bIsKeyframe)
2167         Записывает в bOk значение CreateDecoderInstance()
2168         Вызывает check(bOk)
2173     Если (!bTerminateWorkerThread && DecoderTransform.GetReference())
2175       Записывает в bOk значение ProcessDecoding(Input.Get())
2176       Если (!bOk)
2178         Вызывает InternalDecoderDestroy()
2179         Вызывает PurgeAllPendingOutput()
2180         Вызывает InputQueue.Empty()
2181         Объявляет — FVideoDecoderOutputH264_Windows* FailedOutput = new FVideoDecoderOutputH264_Windows;
2182         Вызывает FailedOutput->SetIsValid(false)
2183         Вызывает OutputQueue.Enqueue(FailedOutput)
2187   Вызывает Input.Reset()
2191 Вызывает InternalDecoderDestroy()
2193 Вызывает PurgeAllPendingOutput()
2195 Вызывает InputQueue.Empty()
2196 Записывает в bTerminateWorkerThread значение false
```

<a id="sym-1161355"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::PurgeAllPendingOutput

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2200 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::PurgeAllPendingOutput()
```

AST с фрагментами · строки 2200–2215

```
2202 Вызывает ReturnUnusedApplicationOutputSample()
2203 Объявляет — FVideoDecoderOutputH264_Windows* Output = nullptr;
2204 Цикл с условием — while(OutputQueue.Dequeue(Output))
2206   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2211   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Output->Release();
2213   Записывает в Output значение nullptr
```

<a id="sym-1161356"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::FVideoDecoderH264_WindowsImpl

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2227 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::FVideoDecoderH264_WindowsImpl()
```

AST · строки 2227–2238

```
2229 Записывает в bIsInitialized значение false
2230 Записывает в DecodeMode значение EDecodeMode::Undefined
2231 Записывает в bTerminateWorkerThread значение false
2232 Записывает в DecoderOutputStreamInfo значение {}
2233 Записывает в bIsHardwareAccelerated значение false
2234 Записывает в bRequiresReconfigurationForSW значение false
2235 Записывает в CurrentApplicationOutputSample значение nullptr
2236 Записывает в CurrentSoftwareDecoderOutput значение nullptr
2237 Записывает в NumFramesInDecoder значение 0
```

<a id="sym-1161357"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::~FVideoDecoderH264_WindowsImpl

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2245 · function

```
AVEncoder::FVideoDecoderH264_WindowsImpl::~FVideoDecoderH264_WindowsImpl()
```

AST · строки 2245–2247

```
2246 Пустое тело функции.
```

<a id="sym-1161358"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Setup

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2254 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoDecoderH264_WindowsImpl::Setup(const FInit & InInit)
```

AST · строки 2254–2265

```
2258 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CreateDecoderAllocationInterfaceFN = InInit.CreateDecoderAllocationInterface;
2260 Записывает в ReleaseDecoderAllocationInterfaceFN значение InInit.ReleaseDecoderAllocationInterface
2261 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // [...] CreateWorkerThread();
2264 Возвращает true
```

<a id="sym-1161359"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::PerformAsyncShutdown

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2269 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::PerformAsyncShutdown()
```

AST · строки 2269–2282

```
2271 Вызывает StopWorkerThread()
2272 Если (bIsInitialized)
2274   Вызывает ReleaseD3DResources()
2275   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ReleaseDecoderAllocationInterface();
2277   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS StaticReleaseResources();
2279   Записывает в bIsInitialized значение false
2281 Операция — delete this
```

<a id="sym-1161360"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2285 · function

```
void AVEncoder::FVideoDecoderH264_WindowsImpl::Shutdown()
```

AST · строки 2285–2296

```
2291 Объявляет — HANDLE th = CreateThread(NULL, 1<<20, &FVideoDecoderH264_WindowsImpl::AsyncShutdownProc, this, 0, NULL);
2292 Если (th)
2294   Вызывает CloseHandle(th)
```

<a id="sym-1161361"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::SetupFirstUseResources

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2299 · function

```
bool AVEncoder::FVideoDecoderH264_WindowsImpl::SetupFirstUseResources()
```

AST с фрагментами · строки 2299–2313

```
2301 Если (!bIsInitialized)
2303   Если (StaticInitializeResources() && PRAGMA_DISABLE_DEPRECATION_WARNINGS CreateDecoderAllocationInterface() && PRAGMA_ENABLE_DEPRECATION_WARNINGS CreateD3DResources())
2309     Записывает в bIsInitialized значение true
2312 Возвращает bIsInitialized
```

<a id="sym-1161362"></a>

## AVEncoder::FVideoDecoderH264_WindowsImpl::Decode

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.cpp, строка 2321 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoder::EDecodeResult AVEncoder::FVideoDecoderH264_WindowsImpl::Decode(const FVideoDecoderInput * InInput)
```

Текст тела в диапазоне Ctags · строки 2321–2378

```
2324 Строка реализации — bool bOk = SetupFirstUseResources();
2325 Условие в исходнике — if (bOk)
2327 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2328 Условие в исходнике — if (!InInput->GetData() || InInput->GetDataSize() <= 0)
2330 Возвращает — return FVideoDecoder::EDecodeResult::Failure;
2332 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2336 Строка реализации — TUniquePtr<FInputToDecode> Input = MakeUnique<FInputToDecode>();
2337 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2338 Строка реализации — Input->PTS = InInput->GetPTS();
2339 Строка реализации — Input->Width = InInput->GetWidth();
2340 Строка реализации — Input->Height = InInput->GetHeight();
2341 Строка реализации — Input->bIsKeyframe = InInput->IsKeyframe();
2342 Строка реализации — Input->Data.AddUninitialized(InInput->GetDataSize());
2343 Строка реализации — FMemory::Memcpy(Input->Data.GetData(), InInput->GetData(), InInput->GetDataSize());
2344 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2345 Строка реализации — InputQueue.Enqueue(MoveTemp(Input));
2347 Строка реализации — WorkerThreadSignalHaveWork.Signal();
2350 Строка реализации — FVideoDecoderOutputH264_Windows* Output = nullptr;
2351 Условие цикла — while(OutputQueue.Dequeue(Output))
2353 Условие в исходнике — if (Output->GetIsValid())
2355 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2356 Строка реализации — OnDecodedFrame(Output);
2357 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2360 Альтернативная ветвь — else
2362 Строка реализации — delete Output;
2363 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2364 Возвращает — return FVideoDecoder::EDecodeResult::Failure;
2365 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2368 Строка реализации — Output = nullptr;
2370 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2371 Возвращает — return FVideoDecoder::EDecodeResult::Success;
2372 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
2375 Строка реализации — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2376 Возвращает — return FVideoDecoder::EDecodeResult::Failure;
2377 Строка реализации — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161363"></a>

## AVEncoder::FVideoDecoderH264_Windows::Register

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.h, строка 16 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Windows::Register(FVideoDecoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161328)

<a id="sym-1161364"></a>

## AVEncoder::FVideoDecoderH264_Windows::Setup

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.h, строка 17 · prototype

```
bool AVEncoder::FVideoDecoderH264_Windows::Setup(const FInit & InInit)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161365"></a>

## AVEncoder::FVideoDecoderH264_Windows::Decode

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.h, строка 18 · prototype

```
EDecodeResult AVEncoder::FVideoDecoderH264_Windows::Decode(const FVideoDecoderInput * InInput)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161366"></a>

## AVEncoder::FVideoDecoderH264_Windows::Shutdown

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.h, строка 21 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderH264_Windows::Shutdown()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161367"></a>

## AVEncoder::FVideoDecoderH264_Windows::~FVideoDecoderH264_Windows

Source/Runtime/AVEncoder/Private/Decoders/Windows/VideoDecoderH264_Windows.h, строка 24 · prototype

```
AVEncoder::FVideoDecoderH264_Windows::~FVideoDecoderH264_Windows()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161368"></a>

## vdecmpeg4::XSWAP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 12 · function

```
uint32 vdecmpeg4::XSWAP(uint32 value)
```

AST · строки 12–15

```
14 Возвращает (value << 24) | ((value & 0xff00) << 8) | ((value >> 8) & 0xff00) | (value >> 24)
```

<a id="sym-1161369"></a>

## vdecmpeg4::M4Bitstream::M4Bitstream

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 25 · prototype

```
vdecmpeg4::M4Bitstream::M4Bitstream()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161392)

Комментарий исходника

```
! Construction of bitstream object
```

<a id="sym-1161370"></a>

## vdecmpeg4::M4Bitstream::~M4Bitstream

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 28 · prototype

```
vdecmpeg4::M4Bitstream::~M4Bitstream()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161393)

Комментарий исходника

```
! Destructor
```

<a id="sym-1161371"></a>

## vdecmpeg4::M4Bitstream::setMemoryHook

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 31 · prototype

```
void vdecmpeg4::M4Bitstream::setMemoryHook(M4MemHandler & memSys)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161394)

Комментарий исходника

```
! Set memory allocator
```

<a id="sym-1161372"></a>

## vdecmpeg4::M4Bitstream::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 34 · prototype

```
void vdecmpeg4::M4Bitstream::init(const uint8 * bitstream,uint32 length)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161395)

Комментарий исходника

```
! Link bitstream to provided byte sequence
```

<a id="sym-1161373"></a>

## vdecmpeg4::M4Bitstream::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 37 · prototype

```
void vdecmpeg4::M4Bitstream::init(VIDStreamIO * pStream,uint32 streamBufferBytes)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161397)

Комментарий исходника

```
! Link bitstream to stream interface
```

<a id="sym-1161374"></a>

## vdecmpeg4::M4Bitstream::show

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 40 · prototype

```
uint32 vdecmpeg4::M4Bitstream::show(const uint32 bits)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161398)

Комментарий исходника

```
! Show indicated bit from stream without moving file position
```

<a id="sym-1161375"></a>

## vdecmpeg4::M4Bitstream::skip

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 43 · prototype

```
void vdecmpeg4::M4Bitstream::skip(const uint32 bits)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161399)

Комментарий исходника

```
! Skip indicated bits in stream
```

<a id="sym-1161376"></a>

## vdecmpeg4::M4Bitstream::align

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 46 · prototype

```
void vdecmpeg4::M4Bitstream::align()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161401)

Комментарий исходника

```
! Align bitstream to next byte boundary
```

<a id="sym-1161377"></a>

## vdecmpeg4::M4Bitstream::nextStartCode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 49 · prototype

```
void vdecmpeg4::M4Bitstream::nextStartCode()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161402)

Комментарий исходника

```
! implements next_start_code()
```

<a id="sym-1161378"></a>

## vdecmpeg4::M4Bitstream::nextResyncMarker

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 50 · prototype

```
void vdecmpeg4::M4Bitstream::nextResyncMarker()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161403)

<a id="sym-1161379"></a>

## vdecmpeg4::M4Bitstream::skipResyncMarker

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 51 · prototype

```
void vdecmpeg4::M4Bitstream::skipResyncMarker()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161404)

<a id="sym-1161380"></a>

## vdecmpeg4::M4Bitstream::showBitsByteAligned

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 54 · prototype

```
uint32 vdecmpeg4::M4Bitstream::showBitsByteAligned(const uint32 bits)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161405)

Комментарий исходника

```
! implements nextbits_bytealigned()
```

<a id="sym-1161381"></a>

## vdecmpeg4::M4Bitstream::validStuffingBits

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 56 · prototype

```
bool vdecmpeg4::M4Bitstream::validStuffingBits()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161406)

<a id="sym-1161382"></a>

## vdecmpeg4::M4Bitstream::getBits

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 59 · prototype

```
uint32 vdecmpeg4::M4Bitstream::getBits(const uint32 bits)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161407)

Комментарий исходника

```
! Return indicated # of bits from stream
```

<a id="sym-1161383"></a>

## vdecmpeg4::M4Bitstream::getBit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 62 · prototype

```
uint32 vdecmpeg4::M4Bitstream::getBit()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161408)

Комментарий исходника

```
! Return 1 bit from stream
```

<a id="sym-1161384"></a>

## vdecmpeg4::M4Bitstream::isEof

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 65 · prototype

```
bool vdecmpeg4::M4Bitstream::isEof()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161400)

Комментарий исходника

```
! Check eof
```

<a id="sym-1161385"></a>

## vdecmpeg4::M4Bitstream::totalBitsClear

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 68 · prototype

```
void vdecmpeg4::M4Bitstream::totalBitsClear()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161391)

Комментарий исходника

```
! Clear the byte counter
```

<a id="sym-1161386"></a>

## vdecmpeg4::M4Bitstream::totalBitsGet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 71 · prototype

```
uint32 vdecmpeg4::M4Bitstream::totalBitsGet() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161409)

Комментарий исходника

```
! Read the byte counter
```

<a id="sym-1161387"></a>

## vdecmpeg4::M4Bitstream::getBaseAddr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 74 · prototype

```
const uint32 * vdecmpeg4::M4Bitstream::getBaseAddr() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161410)

Комментарий исходника

```
! Return memory base addres of stream
```

<a id="sym-1161388"></a>

## vdecmpeg4::M4Bitstream::ReadStreamBuffered

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 78 · prototype

```
VIDError vdecmpeg4::M4Bitstream::ReadStreamBuffered(uint32 & value)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161396)

Комментарий исходника

```
! Read from stream in buffered way
```

<a id="sym-1161389"></a>

## vdecmpeg4::M4Bitstream::M4Bitstream

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 81 · prototype

```
vdecmpeg4::M4Bitstream::M4Bitstream(const M4Bitstream & pObj)
```

Комментарий исходника

```
! Copy-constructor is private to prevent usage
```

<a id="sym-1161390"></a>

## vdecmpeg4::M4Bitstream::operator =

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 84 · prototype

```
const M4Bitstream & vdecmpeg4::M4Bitstream::operator =(const M4Bitstream & pObj)
```

Комментарий исходника

```
! Assignment operator is private to prevent usage
```

<a id="sym-1161391"></a>

## vdecmpeg4::M4Bitstream::totalBitsClear

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 118 · function

```
void vdecmpeg4::M4Bitstream::totalBitsClear()
```

Выполняет присваивание mTotalBits из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в mTotalBits значение 0
```

<a id="sym-1161392"></a>

## vdecmpeg4::M4Bitstream::M4Bitstream

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 130 · function

```
vdecmpeg4::M4Bitstream::M4Bitstream()
```

AST · строки 130–142

```
131 Инициализирует — : mTail(nullptr) , mLength(0) , mStart(nullptr) , mpStreamIO(nullptr) , mpInternalBuffer(nullptr) , mInternalBufferBytes(0) , mInternalBufferCurrentBytes(0) , mInternalBufferIndex(0) , mpMemSys(nullptr) , mTotalBits(0)
141 Пустое тело функции.
```

<a id="sym-1161393"></a>

## vdecmpeg4::M4Bitstream::~M4Bitstream

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 149 · function

```
vdecmpeg4::M4Bitstream::~M4Bitstream()
```

AST · строки 149–155

```
151 Если (mpInternalBuffer && mpMemSys)
153   Вызывает mpMemSys->free(mpInternalBuffer)
```

<a id="sym-1161394"></a>

## vdecmpeg4::M4Bitstream::setMemoryHook

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 166 · function

```
void vdecmpeg4::M4Bitstream::setMemoryHook(M4MemHandler & memSys)
```

AST · строки 166–169

```
168 Записывает в mpMemSys значение &memSys
```

<a id="sym-1161395"></a>

## vdecmpeg4::M4Bitstream::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 180 · function

```
void vdecmpeg4::M4Bitstream::init(const uint8 * bitstream,uint32 length)
```

AST · строки 180–197

```
182 Записывает в mStart значение mTail = (uint32*)bitstream
184 Записывает в mAWord значение XSWAP(mStart[0])
185 Записывает в mBWord значение XSWAP(mStart[1])
186 Записывает в mPos значение 0
188 Записывает в mLength значение length
190 Записывает в mpStreamIO значение nullptr
191 Если (mpInternalBuffer)
193   Вызывает mpMemSys->free(mpInternalBuffer)
195 Записывает в mpInternalBuffer значение nullptr
196 Вызывает totalBitsClear()
```

<a id="sym-1161396"></a>

## vdecmpeg4::M4Bitstream::ReadStreamBuffered

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 206 · function

```
VIDError vdecmpeg4::M4Bitstream::ReadStreamBuffered(uint32 & value)
```

AST · строки 206–229

```
208 Если (mInternalBufferIndex >= mInternalBufferCurrentBytes)
210   Записывает в mInternalBufferIndex значение 0
211   Объявляет — VIDStreamResult result = mpStreamIO->Read(mpInternalBuffer, mInternalBufferBytes, mInternalBufferCurrentBytes);
212   Если (result != VID_STREAM_OK)
214     Записывает в value значение 0
215     Записывает в mInternalBufferCurrentBytes значение 0
216     Возвращает result == VID_STREAM_EOF ? VID_ERROR_STREAM_EOF : VID_ERROR_STREAM_ERROR
218   Иначе
221     Вызывает M4CHECK((mInternalBufferCurrentBytes & 0x3) == 0 )
223     Вызывает M4CHECK( mInternalBufferCurrentBytes > 0 )
226 Записывает в value значение *((uint32*)(mpInternalBuffer + mInternalBufferIndex))
227 Обновляет mInternalBufferIndex операцией += с 4
228 Возвращает VID_OK
```

<a id="sym-1161397"></a>

## vdecmpeg4::M4Bitstream::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 239 · function

```
void vdecmpeg4::M4Bitstream::init(VIDStreamIO * pStreamIO,uint32 streamBufferBytes)
```

AST · строки 239–268

```
241 Вызывает M4CHECK(streamBufferBytes > 0)
243 Записывает в mpStreamIO значение pStreamIO
245 Если (mpInternalBuffer)
247   Вызывает mpMemSys->free(mpInternalBuffer)
249 Записывает в mInternalBufferBytes значение streamBufferBytes
250 Записывает в mpInternalBuffer значение (uint8*)mpMemSys->malloc(mInternalBufferBytes)
251 Записывает в mInternalBufferCurrentBytes значение 0
252 Записывает в mInternalBufferIndex значение 0
255 Объявляет — uint32 value;
256 Вызывает ReadStreamBuffered(value)
257 Записывает в mAWord значение XSWAP(value)
259 Вызывает ReadStreamBuffered(value)
260 Записывает в mBWord значение XSWAP(value)
263 Записывает в mPos значение 0
264 Записывает в mLength значение 0
266 Записывает в mStart значение mTail = nullptr
267 Вызывает totalBitsClear()
```

<a id="sym-1161398"></a>

## vdecmpeg4::M4Bitstream::show

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 279 · function

```
uint32 vdecmpeg4::M4Bitstream::show(const uint32 bits)
```

AST · строки 279–293

```
281 Вызывает M4CHECK(bits>0 && bits<=32)
282 Объявляет — uint32 res2;
283 Объявляет — int32 nbit = (int32)bits + int32(mPos - 32);
284 Если (nbit > 0)
286   Записывает в res2 значение ((mAWord & (0xffffffff >> mPos)) << nbit) | (mBWord >> (32 - nbit))
288 Иначе
290   Записывает в res2 значение (mAWord & (0xffffffff >> mPos)) >> (32 - mPos - bits)
292 Возвращает res2
```

<a id="sym-1161399"></a>

## vdecmpeg4::M4Bitstream::skip

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 302 · function

```
void vdecmpeg4::M4Bitstream::skip(uint32 bits)
```

AST · строки 302–323

```
304 Вызывает M4CHECK(bits>0 && bits<=32)
305 Обновляет mPos операцией += с bits
306 Обновляет mTotalBits операцией += с bits
307 Если (mPos >= 32)
309   Записывает в mAWord значение mBWord
310   Если (mpStreamIO)
312     Объявляет — uint32 value;
313     Вызывает ReadStreamBuffered(value)
314     Записывает в mBWord значение XSWAP(value)
316   Иначе
318     Записывает в mBWord значение XSWAP(*(mTail+2))
319     Операция — mTail++
321   Обновляет mPos операцией -= с 32
```

<a id="sym-1161400"></a>

## vdecmpeg4::M4Bitstream::isEof

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 332 · function

```
bool vdecmpeg4::M4Bitstream::isEof()
```

AST · строки 332–335

```
334 Возвращает mpStreamIO ? mpStreamIO->IsEof() : ((8 * 4 * (mTail - mStart) + mPos)>>3) >= mLength
```

<a id="sym-1161401"></a>

## vdecmpeg4::M4Bitstream::align

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 342 · function

```
void vdecmpeg4::M4Bitstream::align()
```

AST · строки 342–349

```
344 Объявляет — uint32 remainder = mPos & 7;
345 Если (remainder)
347   Вызывает skip(8 - remainder)
```

<a id="sym-1161402"></a>

## vdecmpeg4::M4Bitstream::nextStartCode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 356 · function

```
void vdecmpeg4::M4Bitstream::nextStartCode()
```

AST · строки 356–367

```
358 Объявляет — uint32 zeroBit = getBit();
359 Операция — (void)zeroBit
360 Вызывает M4CHECK(zeroBit == 0)
361 Цикл с условием — while((mPos & 7) != 0)
363   Объявляет — uint32 oneBit = getBit();
364   Операция — (void)oneBit
365   Вызывает M4CHECK(oneBit == 1)
```

<a id="sym-1161403"></a>

## vdecmpeg4::M4Bitstream::nextResyncMarker

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 369 · function

```
void vdecmpeg4::M4Bitstream::nextResyncMarker()
```

Передаёт управление nextStartCode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 369–373

```
372 Вызывает nextStartCode()
```

<a id="sym-1161404"></a>

## vdecmpeg4::M4Bitstream::skipResyncMarker

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 375 · function

```
void vdecmpeg4::M4Bitstream::skipResyncMarker()
```

AST · строки 375–383

```
380 Цикл с условием — while(getBit() == 0)
```

<a id="sym-1161405"></a>

## vdecmpeg4::M4Bitstream::showBitsByteAligned

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 394 · function

```
uint32 vdecmpeg4::M4Bitstream::showBitsByteAligned(const uint32 bits)
```

AST · строки 394–418

```
396 Вызывает M4CHECK(bits>0 && bits<=23)
398 Объявляет — uint32 rem = mPos & 7;
399 Если (rem == 0)
402   Если (show(8) == 0x7f)
405     Объявляет — uint32 v = show(8 + bits);
406     Возвращает v & (0xffffffff >> (32 - bits))
408   Иначе
410     Возвращает show(bits)
413 Иначе
415   Объявляет — uint32 v = show(8 - (mPos & 7) + bits);
416   Возвращает v & (0xffffffff >> (32 - bits))
```

<a id="sym-1161406"></a>

## vdecmpeg4::M4Bitstream::validStuffingBits

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 426 · function

```
bool vdecmpeg4::M4Bitstream::validStuffingBits()
```

AST · строки 426–439

```
428 Объявляет — static const uint8 stuffing[8] = { 0x7f, 0x3f, 0x1f, 0x0f, 0x07, 0x03, 0x01, 0x00 };
429 Объявляет — uint32 rb = mPos & 7;
430 Если (rb == 0)
432   Возвращает show(8) == 0x7f
434 Иначе
436   Объявляет — uint32 rem = show(8 - rb);
437   Возвращает rem == stuffing[rb]
```

<a id="sym-1161407"></a>

## vdecmpeg4::M4Bitstream::getBits

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 451 · function

```
uint32 vdecmpeg4::M4Bitstream::getBits(const uint32 bits)
```

AST · строки 451–456

```
453 Объявляет — uint32 ret = show(bits);
454 Вызывает skip(bits)
455 Возвращает ret
```

<a id="sym-1161408"></a>

## vdecmpeg4::M4Bitstream::getBit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 463 · function

```
uint32 vdecmpeg4::M4Bitstream::getBit()
```

Возвращает результат getBits с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает getBits(1)
```

<a id="sym-1161409"></a>

## vdecmpeg4::M4Bitstream::totalBitsGet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 474 · function

```
uint32 vdecmpeg4::M4Bitstream::totalBitsGet() const
```

AST · строки 474–477

```
476 Возвращает mTotalBits
```

<a id="sym-1161410"></a>

## vdecmpeg4::M4Bitstream::getBaseAddr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Bitstream.h, строка 483 · function

```
const uint32 * vdecmpeg4::M4Bitstream::getBaseAddr() const
```

AST · строки 483–486

```
485 Возвращает (const uint32*)mStart
```

<a id="sym-1161411"></a>

## vdecmpeg4::M4BitstreamParser::M4BitstreamParser

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 127 · function

```
vdecmpeg4::M4BitstreamParser::M4BitstreamParser()
```

AST · строки 127–131

```
129 Вызывает FMemory::Memzero(&mHeaderInfo, sizeof(mHeaderInfo))
130 Записывает в mBitstream значение nullptr
```

<a id="sym-1161412"></a>

## vdecmpeg4::M4BitstreamParser::~M4BitstreamParser

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 133 · function

```
vdecmpeg4::M4BitstreamParser::~M4BitstreamParser()
```

AST · строки 133–137

```
135 Вызывает mDecoder->mMemSys.free(mHeaderInfo.mInvQuantIntra)
136 Вызывает mDecoder->mMemSys.free(mHeaderInfo.mInvQuantInter)
```

<a id="sym-1161413"></a>

## vdecmpeg4::M4BitstreamParser::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 148 · function

```
VIDError vdecmpeg4::M4BitstreamParser::init(M4Decoder * decoder,M4Bitstream * bitstream)
```

AST · строки 148–172

```
150 Объявляет — VIDError error = VID_ERROR_OUT_OF_MEMORY;
152 Записывает в mDecoder значение decoder
153 Записывает в mBitstream значение bitstream
155 Записывает в mScanTable[0] значение mScanTableInput[0]
156 Записывает в mScanTable[1] значение mScanTableInput[1]
157 Записывает в mScanTable[2] значение mScanTableInput[2]
159 Если ((mHeaderInfo.mInvQuantIntra = (uint8*)mDecoder->mMemSys.malloc(sizeof(uint8) * 64)) != nullptr)
161   Если ((mHeaderInfo.mInvQuantInter = (uint8*)mDecoder->mMemSys.malloc(sizeof(uint8) * 64)) != nullptr)
163     Вызывает mVLCDecoder.init()
164     Вызывает reset()
165     Возвращает VID_OK
168 Вызывает mDecoder->mMemSys.free(mHeaderInfo.mInvQuantIntra)
169 Вызывает mDecoder->mMemSys.free(mHeaderInfo.mInvQuantInter)
170 Вызывает FMemory::Memzero(&mHeaderInfo, sizeof(mHeaderInfo))
171 Возвращает error
```

<a id="sym-1161414"></a>

## vdecmpeg4::M4BitstreamParser::reset

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 181 · function

```
VIDError vdecmpeg4::M4BitstreamParser::reset()
```

AST · строки 181–226

```
183 Записывает в mTicksPerSecond значение mVopTime = 0.0
184 Записывает в mLastTimeBase значение mTimeBase = 0
185 Записывает в mLastNonBTime значение mTime = 0
186 Записывает в mTimePP значение mTimeBP = 0
188 Записывает в mVOLfound значение false
189 Записывает в mVOLCounter значение 0
191 Вызывает FMemory::Memzero(&mVOLInfo, sizeof(mVOLInfo))
193 Записывает в mLowDelay значение 0
194 Записывает в mShape значение 0
195 Записывает в mVopTimeIncrementBits значение 0
196 Записывает в mVopTimeIncrementResolution значение 0
197 Записывает в mbVopTimeFixedRate значение false
198 Записывает в mVopTimeFixedIncrement значение 0
200 Записывает в mResyncMacroblockNumber значение 0
202 Записывает в mTicksPerSecond значение 0.0
203 Записывает в mSpriteUsage значение 0
204 Записывает в mQuantBits значение 5
206 Вызывает setMatrix(mHeaderInfo.mInvQuantIntra, mDefaultIntraMatrix)
207 Вызывает setMatrix(mHeaderInfo.mInvQuantInter, mDefaultInterMatrix)
209 Записывает в mQuarterpel значение 0
210 Записывает в mScalability значение 0
211 Записывает в mNewPredEnable значение 0
213 Записывает в mRefVop[0].x значение 0
214 Записывает в mRefVop[0].y значение 0
216 Записывает в mRefVop[1].x значение 0
217 Записывает в mRefVop[1].y значение 0
219 Записывает в mRefVop[2].x значение 0
220 Записывает в mRefVop[2].y значение 0
222 Записывает в mRefVop[3].x значение 0
223 Записывает в mRefVop[3].y значение 0
225 Возвращает VID_OK
```

<a id="sym-1161415"></a>

## vdecmpeg4::M4BitstreamParser::initFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 236 · function

```
void vdecmpeg4::M4BitstreamParser::initFrame(int16 width,int16 height)
```

AST · строки 236–252

```
238 Вызывает M4CHECK(mVOLInfo.mWidth == width)
239 Вызывает M4CHECK(mVOLInfo.mHeight == height)
240 Операция — (void)width
240 Операция — (void)height
242 Записывает в mRefVop[0].x значение mRefVop[0].y = 0
244 Записывает в mRefVop[1].x значение mVOLInfo.mWidth
245 Записывает в mRefVop[1].y значение 0
247 Записывает в mRefVop[2].x значение 0
248 Записывает в mRefVop[2].y значение mVOLInfo.mHeight
250 Записывает в mRefVop[3].x значение mVOLInfo.mWidth
251 Записывает в mRefVop[3].y значение mVOLInfo.mHeight
```

<a id="sym-1161416"></a>

## vdecmpeg4::M4BitstreamParser::getTrajaPoint

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 261 · function

```
int32 vdecmpeg4::M4BitstreamParser::getTrajaPoint()
```

AST · строки 261–425

```
263 Объявляет — int32 code = (int32) mBitstream->show(12);
264 Если (code <= 1023)
267   Вызывает mBitstream->skip(2)
268   Возвращает 0
270 Иначе
270   Если (code <= 1535)
273     Вызывает mBitstream->skip(3)
274     Записывает в code значение (int32) mBitstream->getBit()
275     Если (code < 1)
277       Обновляет code операцией -= с 1
279     Возвращает code
281   Иначе
281     Если (code <= 2047)
284       Вызывает mBitstream->skip(3)
285       Записывает в code значение (int32) mBitstream->getBits(2)
286       Если (code < 2)
288         Обновляет code операцией -= с 3
290       Возвращает code
292     Иначе
292       Если (code <= 2559)
295         Вызывает mBitstream->skip(3)
296         Записывает в code значение (int32) mBitstream->getBits(3)
297         Если (code < 4)
299           Обновляет code операцией -= с 7
301         Возвращает code
303       Иначе
303         Если (code <= 3071)
306           Вызывает mBitstream->skip(3)
307           Записывает в code значение (int32) mBitstream->getBits(4)
308           Если (code < 8)
310             Обновляет code операцией -= с 15
312           Возвращает code
314         Иначе
314           Если (code <= 3583)
317             Вызывает mBitstream->skip(3)
318             Записывает в code значение (int32) mBitstream->getBits(5)
319             Если (code < 16)
321               Обновляет code операцией -= с 31
323             Возвращает code
325           Иначе
325             Если (code <= 3839)
328               Вызывает mBitstream->skip(4)
329               Записывает в code значение (int32) mBitstream->getBits(6)
330               Если (code < 32)
332                 Обновляет code операцией -= с 63
334               Возвращает code
336             Иначе
336               Если (code <= 3967)
339                 Вызывает mBitstream->skip(5)
340                 Записывает в code значение (int32) mBitstream->getBits(7)
341                 Если (code < 64)
343                   Обновляет code операцией -= с 127
345                 Возвращает code
347               Иначе
347                 Если (code <= 4031)
350                   Вызывает mBitstream->skip(6)
351                   Записывает в code значение (int32) mBitstream->getBits(8)
352                   Если (code < 128)
354                     Обновляет code операцией -= с 255
356                   Возвращает code
358                 Иначе
358                   Если (code <= 4063)
361                     Вызывает mBitstream->skip(7)
362                     Записывает в code значение (int32) mBitstream->getBits(9)
363                     Если (code < 256)
365                       Обновляет code операцией -= с 511
367                     Возвращает code
369                   Иначе
369                     Если (code <= 4079)
372                       Вызывает mBitstream->skip(8)
373                       Записывает в code значение (int32) mBitstream->getBits(10)
374                       Если (code < 512)
376                         Обновляет code операцией -= с 1023
378                       Возвращает code
380                     Иначе
380                       Если (code <= 4087)
383                         Вызывает mBitstream->skip(9)
384                         Записывает в code значение (int32) mBitstream->getBits(11)
385                         Если (code < 1024)
387                           Обновляет code операцией -= с 2047
389                         Возвращает code
391                       Иначе
391                         Если (code <= 4091)
394                           Вызывает mBitstream->skip(10)
395                           Записывает в code значение (int32) mBitstream->getBits(12)
396                           Если (code < 2048)
398                             Обновляет code операцией -= с 4095
400                           Возвращает code
402                         Иначе
402                           Если (code <= 4093)
405                             Вызывает mBitstream->skip(11)
406                             Записывает в code значение (int32) mBitstream->getBits(13)
407                             Если (code < 4096)
409                               Обновляет code операцией -= с 8191
411                             Возвращает code
413                           Иначе
413                             Если (code == 4094)
416                               Вызывает mBitstream->skip(12)
417                               Записывает в code значение (int32) mBitstream->getBits(14)
418                               Если (code < 8192)
420                                 Обновляет code операцией -= с 16383
422                               Возвращает code
424 Возвращает 0
```

<a id="sym-1161417"></a>

## vdecmpeg4::M4BitstreamParser::parseMPEG4ES

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 436 · function

```
VIDError vdecmpeg4::M4BitstreamParser::parseMPEG4ES(M4PictureType & pictureType)
```

AST · строки 436–1105

```
438 Вызывает M4CHECK(mBitstream)
440 Объявляет — uint32 startCode;
441 Объявляет — uint32 vol_ver_id = 1;
443 Тело цикла — do
445   Вызывает mBitstream->align()
446   Записывает в startCode значение mBitstream->show(32)
451   Если (startCode == VISOBJSEQ_START_CODE)
453     Вызывает mBitstream->skip(32)
454     Записывает в mVOLInfo.mProfileLevel значение (uint8)mBitstream->getBits(8)
456   Иначе
456     Если (startCode == VISOBJSEQ_STOP_CODE)
459       Вызывает mBitstream->skip(32)
465     Иначе
465       Если (startCode == VISOBJ_START_CODE)
467         Вызывает mBitstream->skip(32)
469         Если (mBitstream->getBit())
471           Записывает в vol_ver_id значение mBitstream->getBits(4)
472           Вызывает mBitstream->skip(3)
474         Иначе
476           Записывает в vol_ver_id значение 1
479         Если (mBitstream->show(4) != VISOBJ_TYPE_VIDEO)
481           Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: visual_object_type is not video! (See ISO/IEC 14496-2:2001-6.3.2)\n")
482           Возвращает VID_ERROR_NOT_VIDEO_STREAM
484         Вызывает mBitstream->skip(4)
487         Если (mBitstream->getBit())
489           Вызывает mBitstream->skip(3)
490           Вызывает mBitstream->skip(1)
491           Если (mBitstream->getBit())
493             Вызывает mBitstream->skip(8)
494             Вызывает mBitstream->skip(8)
495             Вызывает mBitstream->skip(8)
498         Вызывает mBitstream->nextStartCode()
500       Иначе
500         Если ((startCode & ~0x1fU) == VIDOBJ_START_CODE)
502           Вызывает mBitstream->skip(32)
508         Иначе
508           Если ((startCode & ~0xfU) == VIDOBJLAY_START_CODE)
510             Операция — mVOLCounter++
511             Записывает в mVOLfound значение true
513             Вызывает mBitstream->skip(32)
514             Вызывает mBitstream->skip(1)
517             Объявляет — uint32 voType = mBitstream->getBits(8);
519             Выбор ветви — switch(voType)
521               Ветка 0
522               Ветка VIDOBJLAY_TYPE_SIMPLE
523               Ветка VIDOBJLAY_TYPE_CORE
524               Ветка VIDOBJLAY_TYPE_MAIN
525               Ветка VIDOBJLAY_DIVX_UNKNOWN1
527                 Выходит из ближайшего цикла или switch — break;
529               Ветка default
531                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: found unknown video_object_type_indication %d. (See ISO/IEC 14496-2:2001-6.3.3)\n", voType)
532                 Возвращает VID_ERROR_BAD_VIDEO_OBJECT
536             Если (mBitstream->getBit())
538               Записывает в vol_ver_id значение mBitstream->getBits(4)
539               Вызывает mBitstream->skip(3)
541             Иначе
543               Записывает в vol_ver_id значение 1
546             Записывает в mVOLInfo.mAspectRatio значение (uint8)mBitstream->getBits(4)
548             Если (mVOLInfo.mAspectRatio == VIDOBJLAY_AR_EXTPAR)
550               Записывает в mVOLInfo.mAspectRatioPARwidth значение (uint8)mBitstream->getBits(8)
551               Записывает в mVOLInfo.mAspectRatioPARheight значение (uint8)mBitstream->getBits(8)
554             Если (mBitstream->getBit())
556               Вызывает mBitstream->skip(2)
559               Записывает в mLowDelay значение (uint16)mBitstream->getBit()
561               Если (mBitstream->getBit())
563                 Вызывает mBitstream->skip(15)
564                 Вызывает SKIP_MARKER()
565                 Вызывает mBitstream->skip(15)
566                 Вызывает SKIP_MARKER()
567                 Вызывает mBitstream->skip(15)
568                 Вызывает SKIP_MARKER()
569                 Вызывает mBitstream->skip(3)
570                 Вызывает mBitstream->skip(11)
571                 Вызывает SKIP_MARKER()
572                 Вызывает mBitstream->skip(15)
573                 Вызывает SKIP_MARKER()
577             Записывает в mShape значение mBitstream->getBits(2)
579             Если (mShape != M4_SHAPE_RECT)
581               Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: video_object_layer_shape != \"rectangular\". (See ISO/IEC 14496-2:2001, page 112).\n")
582               Возвращает VID_ERROR_STREAM_VOL_INVALID_SHAPE
585             Если (mShape == M4_SHAPE_GRAY && vol_ver_id != 1)
587               Вызывает mBitstream->skip(4)
590             Вызывает SKIP_MARKER()
596             Записывает в mVopTimeIncrementResolution значение (uint16)mBitstream->getBits(16)
597             Записывает в mVopTimeIncrementBits значение (uint16) log2bin(mVopTimeIncrementResolution - 1)
598             Если (mVopTimeIncrementBits < 1)
600               Записывает в mVopTimeIncrementBits значение 1
604             Записывает в mTicksPerSecond значение 1.0 / mVopTimeIncrementResolution
606             Вызывает SKIP_MARKER()
608             Записывает в mbVopTimeFixedRate значение mBitstream->getBit() != 0
609             Если (mbVopTimeFixedRate)
611               Записывает в mVopTimeFixedIncrement значение mBitstream->getBits(mVopTimeIncrementBits)
613               Записывает в mVOLInfo.mFPSNumerator значение mVopTimeIncrementResolution
614               Записывает в mVOLInfo.mFPSDenominator значение (uint16) mVopTimeFixedIncrement
617             Если (mShape != M4_SHAPE_BIN_ONLY)
619               Если (mShape == M4_SHAPE_RECT)
621                 Объявляет — int16 width, height;
623                 Вызывает SKIP_MARKER()
624                 Записывает в width значение (int16) mBitstream->getBits(13)
625                 Вызывает SKIP_MARKER()
626                 Записывает в height значение (int16) mBitstream->getBits(13)
627                 Вызывает SKIP_MARKER()
629                 Если ((width&0xf) != 0)
631                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: width %d not multiple of 16 pixel!\n", width)
635                 Если ((height&0xf) != 0)
637                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: height %d not multiple of 16 pixel!\n", height)
641                 Записывает в mVOLInfo.mCodedWidth значение width
642                 Записывает в mVOLInfo.mCodedHeight значение height
644                 Записывает в mVOLInfo.mHeight значение (height + 15) & ~15
645                 Записывает в mVOLInfo.mWidth значение (width + 15) & ~ 15
649               Объявляет — bool interlace = mBitstream->getBit() ? true : false;
650               Если (interlace)
652                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: interlaced == 1 not supported!\n")
653                 Возвращает VID_ERROR_INTERLACED_NOT_SUPPORTED
657               Если (!mBitstream->getBit())
659                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: obmc_disable == 0 ignored. (See ISO/IEC 14496-2:2001, page 113).\n")
662               Записывает в mSpriteUsage значение mBitstream->getBits((vol_ver_id == 1 ? 1 : 2))
664               Если (mSpriteUsage == M4_SPRITE_STATIC || mSpriteUsage == M4_SPRITE_GMC)
666                 Если (mSpriteUsage != M4_SPRITE_GMC)
668                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: sprite_enable != \"GMC\". (See ISO/IEC 14496-2:2001, page 113).\n")
669                   Возвращает VID_ERROR_GENERIC
672                 Если (mSpriteUsage != M4_SPRITE_GMC)
674                   Вызывает mBitstream->skip(13)
675                   Вызывает SKIP_MARKER()
676                   Вызывает mBitstream->skip(13)
677                   Вызывает SKIP_MARKER()
678                   Вызывает mBitstream->skip(13)
679                   Вызывает SKIP_MARKER()
680                   Вызывает mBitstream->skip(13)
681                   Вызывает SKIP_MARKER()
684                 Записывает в mSpriteWarpingPoints значение (uint16)mBitstream->getBits(6)
685                 Если (mSpriteWarpingPoints > 3)
687                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: no_of_sprite_warping_points > 3 not valid for GMC sprites! (See ISO/IEC 14496-2:2001, page 114).\n")
688                   Возвращает VID_ERROR_GENERIC
691                 Записывает в mSpriteWarpingAccuracy значение (int16)mBitstream->getBits(2)
693                 Объявляет — uint32 spriteBrightnessChange = mBitstream->getBits(1);
694                 Если (spriteBrightnessChange)
696                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: sprite_brightness_change != 0 not supported! (See ISO/IEC 14496-2:2001, page 114).\n")
697                   Возвращает VID_ERROR_GENERIC
700                 Если (mSpriteUsage != M4_SPRITE_GMC)
702                   Вызывает mBitstream->skip(1)
706               Если (vol_ver_id != 1 && mShape != M4_SHAPE_RECT)
708                 Вызывает mBitstream->skip(1)
711               Если (mBitstream->getBit())
713                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: IGNORED: not_8_bit == 1!\n")
714                 Записывает в mQuantBits значение mBitstream->getBits(4)
715                 Вызывает mBitstream->skip(4)
717               Иначе
719                 Записывает в mQuantBits значение 5
722               Если (mShape == M4_SHAPE_GRAY)
724                 Вызывает mBitstream->skip(1)
725                 Вызывает mBitstream->skip(1)
726                 Вызывает mBitstream->skip(1)
729               Записывает в mHeaderInfo.mFlags.mQuantType значение (uint16)mBitstream->getBit()
732               Если (mHeaderInfo.mFlags.mQuantType)
734                 Записывает в mLoadIntraQuant значение mBitstream->getBit()?true:false
735                 Если (mLoadIntraQuant)
737                   Объявляет — uint8 matrix[64];
738                   Вызывает getMatrix(matrix)
740                   Вызывает setMatrix(mHeaderInfo.mInvQuantIntra, matrix)
742                 Иначе
744                   Вызывает setMatrix(mHeaderInfo.mInvQuantIntra, mDefaultIntraMatrix)
747                 Записывает в mLoadInterQuant значение mBitstream->getBit()?true:false
748                 Если (mLoadInterQuant)
750                   Объявляет — uint8 matrix[64];
751                   Вызывает getMatrix(matrix)
753                   Вызывает setMatrix(mHeaderInfo.mInvQuantInter, matrix)
755                 Иначе
757                   Вызывает setMatrix(mHeaderInfo.mInvQuantInter, mDefaultInterMatrix)
761               Если (vol_ver_id != 1)
765                 Записывает в mQuarterpel значение mBitstream->getBit()
766                 Если (mQuarterpel)
768                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: quarter sample mode not supported! (See ISO/IEC 14496-2:2001, page 116).\n")
769                   Возвращает VID_ERROR_GENERIC
772               Иначе
774                 Записывает в mQuarterpel значение 0
779               Если (!mBitstream->getBit())
781                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: complexity_estimation_disable == 0 not supported. (See ISO/IEC 14496-2:2001, page 117).\n")
782                 Возвращает VID_ERROR_GENERIC
786               Если (!mBitstream->getBit())
793               Объявляет — uint32 partitioned = mBitstream->getBit();
794               Если (partitioned)
796                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: data_partitioned == 1 not supported. (See ISO/IEC 14496-2:2001, page 118).\n")
797                 Возвращает VID_ERROR_GENERIC
800               Если (vol_ver_id != 1)
802                 Записывает в mNewPredEnable значение mBitstream->getBit()
803                 Если (mNewPredEnable)
805                   Вызывает mBitstream->skip(2)
806                   Вызывает mBitstream->skip(1)
807                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: newpred_enable == 1 not supported. (See ISO/IEC 14496-2:2001, page 118).\n")
808                   Возвращает VID_ERROR_GENERIC
812                 Если (mBitstream->getBit())
814                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: reduced_resolution_vop_enable == 1 not supported! (See ISO/IEC 14496-2:2001, page 118).\n")
815                   Возвращает VID_ERROR_GENERIC
819               Записывает в mScalability значение mBitstream->getBit()
820               Если (mScalability)
822                 Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: scalability == 1 not supported! (See ISO/IEC 14496-2:2001, page 118).\n")
823                 Возвращает VID_ERROR_GENERIC
826             Иначе
828               Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: video_object_layer_shape == \"binary only\" not supported!\n")
829               Возвращает VID_ERROR_STREAM_VOL_INVALID_SHAPE
832             Вызывает mBitstream->nextStartCode()
835             Записывает в pictureType значение M4PIC_VOL
837             Возвращает VID_OK
843           Иначе
843             Если (startCode == GRPOFVOP_START_CODE)
846               Вызывает mBitstream->skip(32)
849               Объявляет — uint32 hours = mBitstream->getBits(5);
850               Объявляет — uint32 minutes = mBitstream->getBits(6);
851               Вызывает SKIP_MARKER()
852               Объявляет — uint32 seconds = mBitstream->getBits(6);
854               Записывает в mTimeBase значение seconds + 60*(minutes + 60*hours)
856               Вызывает mBitstream->skip(1)
857               Вызывает mBitstream->skip(1)
859               Вызывает mBitstream->nextStartCode()
865             Иначе
865               Если (startCode == VOP_START_CODE)
867                 Вызывает mBitstream->totalBitsClear()
869                 Вызывает mBitstream->skip(32)
870                 Записывает в pictureType значение (M4PictureType)mBitstream->getBits(2)
873                 Если (mVOLCounter == 0)
875                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: found %s without preceeding VOL header.\n", M4PictureTypeNames[pictureType])
876                   Возвращает VID_ERROR_STREAM_VOP_WITHOUT_VOL
880                 Если (pictureType == M4PIC_B_VOP && mLowDelay)
882                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: low_delay == 1 and vop_coding_type == \"B\" is invalid! (See ISO/IEC 14496-2:2001, page 111)\n")
883                   Возвращает VID_ERROR_STREAM_ERROR
886                 Объявляет — uint32 moduloTimeBase = 0;
887                 Цикл с условием — while(mBitstream->getBit())
889                   Операция — ++moduloTimeBase
892                 Вызывает SKIP_MARKER()
894                 Объявляет — uint32 timeIncrement = mVopTimeIncrementBits > 0 ? mBitstream->getBits(mVopTimeIncrementBits) : 0;
895                 Если (pictureType != M4PIC_B_VOP)
897                   Записывает в mLastTimeBase значение mTimeBase
898                   Обновляет mTimeBase операцией += с moduloTimeBase
899                   Записывает в mTime значение mTimeBase * mVopTimeIncrementResolution + timeIncrement
901                   Если (mTime < mLastNonBTime)
904                     Операция — mTimeBase++
905                     Обновляет mTime операцией += с mVopTimeIncrementResolution
908                   Записывает в mTimePP значение mTime - mLastNonBTime
909                   Записывает в mLastNonBTime значение mTime
911                 Иначе
913                   Записывает в mTime значение (mLastTimeBase + moduloTimeBase) * mVopTimeIncrementResolution + timeIncrement
914                   Записывает в mTimeBP значение mTimePP - (mLastNonBTime - mTime)
915                   Если (mTimePP <= mTimeBP || mTimePP <= mTimePP - mTimeBP || mTimePP <=0)
917                     Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: frame skipped (seeking?)\n")
918                     Возвращает VID_ERROR_STREAM_VOP_NOT_CODED
922                 Записывает в mVopTime значение mTime * mTicksPerSecond
924                 Вызывает SKIP_MARKER()
926                 Если (!mBitstream->getBit())
928                   Вызывает mBitstream->nextStartCode()
932                   Возвращает VID_ERROR_STREAM_VOP_NOT_CODED
939                 Записывает в mHeaderInfo.mFlags.mRounding значение mShape != M4_SHAPE_BIN_ONLY && ((pictureType == M4PIC_P_VOP) || (pictureType == M4PIC_S_VOP && mSpriteUsage == M4_SPRITE_GMC)) ? mBitstream->getBit() : 0
946                 Если (mShape != M4_SHAPE_RECT)
948                   Если (mSpriteUsage != M4_SPRITE_STATIC || pictureType != M4PIC_I_VOP)
950                     Вызывает mBitstream->skip(13)
951                     Вызывает SKIP_MARKER()
952                     Вызывает mBitstream->skip(13)
953                     Вызывает SKIP_MARKER()
954                     Вызывает mBitstream->skip(13)
955                     Вызывает SKIP_MARKER()
956                     Вызывает mBitstream->skip(13)
957                     Вызывает SKIP_MARKER()
968                   Вызывает mBitstream->skip(1)
969                   Если (mBitstream->getBit())
971                     Вызывает mBitstream->skip(8)
975                 Если (mShape != M4_SHAPE_BIN_ONLY)
981                   Записывает в mIntraDCThreshold значение mIntraDCThresholdTable[ mBitstream->getBits(3) ]
987                 Если (pictureType == M4PIC_S_VOP && (mSpriteUsage == M4_SPRITE_STATIC || mSpriteUsage == M4_SPRITE_GMC))
989                   Если (mSpriteUsage == M4_SPRITE_STATIC)
991                     Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: static sprite in SVOP not supported\n")
992                     Возвращает VID_ERROR_STREAM_ERROR
994                   Вызывает FMemory::Memzero(mSprite, sizeof(mSprite))
996                   Цикл — for(uint32 i = 0; i < mSpriteWarpingPoints; i++)
998                     Объявляет — int32 x, y;
1000                     Записывает в x значение getTrajaPoint()
1001                     Вызывает SKIP_MARKER()
1002                     Записывает в y значение getTrajaPoint()
1003                     Вызывает SKIP_MARKER()
1005                     Вызывает M4CHECK(x > -16383 && x < 16383)
1006                     Вызывает M4CHECK(y > -16383 && y < 16383)
1008                     Записывает в mSprite[i].x значение (int16)x
1009                     Записывает в mSprite[i].y значение (int16)y
1012                   Вызывает decodeGMCSprite()
1015                 Если (mShape != M4_SHAPE_BIN_ONLY)
1017                   Записывает в mHeaderInfo.mQuant значение (uint16)mBitstream->getBits(mQuantBits)
1018                   Если (mHeaderInfo.mQuant < 1 || mHeaderInfo.mQuant > 31)
1020                     Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: vop_quant value invalid! (See ISO/IEC 14496-2:2001, page 123).\n")
1021                     Возвращает VID_ERROR_GENERIC
1024                   Если (mShape == M4_SHAPE_GRAY)
1026                     Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: gray shape not supported.\n")
1027                     Возвращает VID_ERROR_GENERIC
1034                   Если (pictureType != M4PIC_I_VOP)
1036                     Записывает в mFcodeForward значение (uint16)mBitstream->getBits(3)
1037                     Если (mFcodeForward < 1 || mFcodeForward > 7)
1039                       Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: vop_fcode_forward value invalid! (See ISO/IEC 14496-2:2001, page 123).\n")
1040                       Возвращает VID_ERROR_GENERIC
1044                   Если (pictureType == M4PIC_B_VOP)
1046                     Записывает в mFcodeBackward значение (uint16)mBitstream->getBits(3)
1047                     Если (mFcodeBackward < 1 || mFcodeBackward > 7)
1049                       Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: vop_fcode_backward value invalid! (See ISO/IEC 14496-2:2001, page 123).\n")
1050                       Возвращает VID_ERROR_GENERIC
1054                   Если (!mScalability)
1056                     Если ((mShape != M4_SHAPE_RECT) && (pictureType != M4PIC_I_VOP))
1058                       Вызывает mBitstream->skip(1)
1061                   Иначе
1064                     Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: scalability == 1 not supported! (See ISO/IEC 14496-2:2001, page 118).\n")
1065                     Возвращает VID_ERROR_STREAM_VOP_INVALID_SCALABILITY
1069                 Иначе
1071                   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::parseMPEG4ES: video_object_layer_shape == \"binary only\" not supported!\n")
1072                   Возвращает VID_ERROR_STREAM_VOL_INVALID_SHAPE
1075                 Возвращает VID_OK
1081               Иначе
1081                 Если (startCode == USERDATA_START_CODE)
1083                   Вызывает mBitstream->skip(32)
1084                   Цикл с условием — while(!mBitstream->isEof() && mBitstream->show(24) != 0x000001)
1086                     Вызывает mBitstream->skip(8)
1089                 Иначе
1092                   Если (mBitstream->show(24) == 0x000001)
1095                     Вызывает mDecoder->VIDPrintf("*** M4BitstreamParser::parseMPEG4ES: unknown start_code: 0x%x\n", mBitstream->show(32))
1099                   Вызывает mBitstream->skip(8)
443 Условие продолжения — (!mBitstream->isEof())
1104 Возвращает VID_ERROR_STREAM_EOF
```

<a id="sym-1161418"></a>

## vdecmpeg4::M4BitstreamParser::videoPacketHeader

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1116 · function

```
VIDError vdecmpeg4::M4BitstreamParser::videoPacketHeader()
```

AST · строки 1116–1181

```
1118 Вызывает mBitstream->nextResyncMarker()
1119 Вызывает mBitstream->skipResyncMarker()
1120 Если (mShape != M4_SHAPE_RECT)
1122   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::videoPacketHeader(): video_object_layer_shape != \"rectangular\" not supported!\n")
1123   Возвращает VID_ERROR_STREAM_VOL_INVALID_SHAPE
1126 Записывает в mResyncMacroblockNumber значение mBitstream->getBits(log2bin(mVOLInfo.mWidth * mVOLInfo.mHeight / 256 - 1))
1128 Если (mShape != M4_SHAPE_BIN_ONLY)
1130   Записывает в mHeaderInfo.mQuant значение (uint16)mBitstream->getBits(mQuantBits)
1132 Объявляет — bool header_extension_code = false;
1133 Если (mShape == M4_SHAPE_RECT)
1135   Записывает в header_extension_code значение !!mBitstream->getBit()
1137 Если (header_extension_code)
1139   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::videoPacketHeader(): header_extension_code == 1 not supported!\n")
1140   Возвращает VID_ERROR_STREAM_ERROR
1167 Если (mNewPredEnable)
1170   Вызывает mDecoder->VIDPrintf("M4BitstreamParser::videoPacketHeader(): newpred_enable == 1 not supported.\n")
1171   Возвращает VID_ERROR_STREAM_ERROR
1180 Возвращает VID_OK
```

<a id="sym-1161419"></a>

## vdecmpeg4::M4BitstreamParser::readGMCSprite

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1189 · function

```
void vdecmpeg4::M4BitstreamParser::readGMCSprite()
```

AST · строки 1189–1209

```
1191 Вызывает M4CHECK(mSpriteWarpingPoints < 4)
1194 Вызывает FMemory::Memzero(mSprite, sizeof(mSprite))
1195 Объявляет — M4_VECTOR* d = mSprite;
1196 Цикл — for(uint32 i = 0; i < mSpriteWarpingPoints; i++)
1198   Записывает в d[i].x значение (int32) mBitstream->getBits(14)
1199   Если (mBitstream->getBit())
1201     Записывает в d[i].x значение -d[i].x
1203   Записывает в d[i].y значение (int32) mBitstream->getBits(14)
1204   Если (mBitstream->getBit())
1206     Записывает в d[i].y значение -d[i].y
```

<a id="sym-1161420"></a>

## vdecmpeg4::M4BitstreamParser::decodeGMCSprite

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1217 · function

```
void vdecmpeg4::M4BitstreamParser::decodeGMCSprite()
```

AST · строки 1217–1412

```
1219 Объявляет — M4_VECTOR refSprite[4];
1220 Объявляет — M4_VECTOR refVirtual[4];
1221 Объявляет — M4_VECTOR* d = mSprite;
1224 Объявляет — int32 width = mVOLInfo.mWidth;
1225 Объявляет — int32 height = mVOLInfo.mHeight;
1228 Вызывает M4CHECK(width > 0 && height > 0)
1230 Объявляет — int32 rho= 3 - mSpriteWarpingAccuracy;
1231 Объявляет — int32 alpha = 0, beta = 0;
1232 Цикл с условием — while((1 << alpha) < width)
1234   Операция — alpha++
1236 Цикл с условием — while((1 << beta) < height)
1238   Операция — beta++
1240 Объявляет — int32 w2 = 1<<alpha;
1241 Объявляет — int32 h2 = 1<<beta;
1244 Объявляет — int32 accuracy = 2 << mSpriteWarpingAccuracy;
1245 Объявляет — int32 a1 = accuracy >> 1;
1246 Записывает в refSprite[0].x значение a1 * (2 * mRefVop[0].x + d[0].x)
1247 Записывает в refSprite[0].y значение a1 * (2 * mRefVop[0].y + d[0].y)
1249 Записывает в refSprite[1].x значение a1 * (2 * mRefVop[1].x + d[0].x + d[1].x)
1250 Записывает в refSprite[1].y значение a1 * (2 * mRefVop[1].y + d[0].y + d[1].y)
1252 Записывает в refSprite[2].x значение a1 * (2 * mRefVop[2].x + d[0].x + d[2].x)
1253 Записывает в refSprite[2].y значение a1 * (2 * mRefVop[2].y + d[0].y + d[2].y)
1257 Объявляет — int32 r = 16 / accuracy;
1259 Объявляет — int32 tmp = (width - w2) * (r*refSprite[0].x - 16*mRefVop[0].x) + w2 * (r*refSprite[1].x - 16*mRefVop[1].x);
1260 Записывает в refVirtual[0].x значение 16*(mRefVop[0].x + w2) + ROUNDED_DIV(tmp, width)
1262 Записывает в tmp значение (width - w2) * (r*refSprite[0].y - 16*mRefVop[0].y) + w2 * (r*refSprite[1].y - 16*mRefVop[1].y)
1263 Записывает в refVirtual[0].y значение 16*mRefVop[0].y + ROUNDED_DIV(tmp ,width)
1265 Записывает в tmp значение (height - h2) * (r*refSprite[0].x - 16*mRefVop[0].x) + h2*(r*refSprite[2].x - 16*mRefVop[2].x)
1266 Записывает в refVirtual[1].x значение 16*mRefVop[0].x + ROUNDED_DIV(tmp, height)
1268 Записывает в tmp значение (height - h2) * (r*refSprite[0].y - 16*mRefVop[0].y) + h2 * (r*refSprite[2].y - 16*mRefVop[2].y)
1269 Записывает в refVirtual[1].y значение 16*(mRefVop[0].y + h2) + ROUNDED_DIV(tmp ,height)
1271 Вызывает FMemory::Memzero(mSpriteDelta, sizeof(mSpriteDelta))
1272 Вызывает FMemory::Memzero(&mSpriteShift, sizeof(mSpriteShift))
1274 Выбор ветви — switch (mSpriteWarpingPoints)
1276   Ветка 0
1278     Записывает в mSpriteOffset[0].x значение 0
1279     Записывает в mSpriteOffset[0].y значение 0
1280     Записывает в mSpriteOffset[1].x значение 0
1281     Записывает в mSpriteOffset[1].y значение 0
1283     Записывает в mSpriteDelta[0].x значение accuracy
1284     Записывает в mSpriteDelta[0].y значение 0
1286     Записывает в mSpriteDelta[1].x значение 0
1287     Записывает в mSpriteDelta[1].y значение accuracy
1289     Записывает в mSpriteShift.x значение 0
1290     Записывает в mSpriteShift.y значение 0
1291     Выходит из ближайшего цикла или switch — break;
1294   Ветка 1
1296     Записывает в mSpriteOffset[0].x значение refSprite[0].x - accuracy * mRefVop[0].x
1297     Записывает в mSpriteOffset[0].y значение refSprite[0].y - accuracy * mRefVop[0].y
1299     Записывает в mSpriteOffset[1].x значение ((refSprite[0].x>>1) | (refSprite[0].x&1)) - accuracy*( mRefVop[0].x / 2 )
1300     Записывает в mSpriteOffset[1].y значение ((refSprite[0].y>>1) | (refSprite[0].y&1)) - accuracy*( mRefVop[0].y / 2 )
1302     Записывает в mSpriteDelta[0].x значение accuracy
1303     Записывает в mSpriteDelta[0].y значение 0
1304     Записывает в mSpriteDelta[1].x значение 0
1305     Записывает в mSpriteDelta[1].y значение accuracy
1306     Записывает в mSpriteShift.x значение 0
1307     Записывает в mSpriteShift.y значение 0
1308     Выходит из ближайшего цикла или switch — break;
1311   Ветка 2
1313     Записывает в mSpriteOffset[0].x значение (refSprite[0].x<<(alpha+rho)) + (-r*refSprite[0].x + refVirtual[0].x)*(-mRefVop[0].x) + ( r*refSprite[0].y - refVirtual[0].y)*(-mRefVop[0].y) + (1<<(alpha+rho-1))
1317     Записывает в mSpriteOffset[0].y значение (refSprite[0].y<<(alpha+rho)) + (-r*refSprite[0].y + refVirtual[0].y)*(-mRefVop[0].x) + (-r*refSprite[0].x + refVirtual[0].x)*(-mRefVop[0].y) + (1<<(alpha+rho-1))
1321     Записывает в mSpriteOffset[1].x значение ( (-r*refSprite[0].x + refVirtual[0].x)*(-2*mRefVop[0].x + 1) +( r*refSprite[0].y - refVirtual[0].y)*(-2*mRefVop[0].y + 1) +2*w2*r*refSprite[0].x - 16*w2 + (1<<(alpha+rho+1)))
1325     Записывает в mSpriteOffset[1].y значение ( (-r*refSprite[0].y + refVirtual[0].y)*(-2*mRefVop[0].x + 1) +(-r*refSprite[0].x + refVirtual[0].x)*(-2*mRefVop[0].y + 1) +2*w2*r*refSprite[0].y - 16*w2 + (1<<(alpha+rho+1)))
1330     Записывает в mSpriteDelta[0].x значение (-r*refSprite[0].x + refVirtual[0].x)
1331     Записывает в mSpriteDelta[0].y значение ( r*refSprite[0].y - refVirtual[0].y)
1332     Записывает в mSpriteDelta[1].x значение (-r*refSprite[0].y + refVirtual[0].y)
1333     Записывает в mSpriteDelta[1].y значение (-r*refSprite[0].x + refVirtual[0].x)
1335     Записывает в mSpriteShift.x значение alpha+rho
1336     Записывает в mSpriteShift.y значение alpha+rho+2
1337     Выходит из ближайшего цикла или switch — break;
1340   Ветка 3
1342     Объявляет — int32 min_ab = M4MIN(alpha, beta);
1343     Объявляет — int32 w3 = w2>>min_ab;
1344     Объявляет — int32 h3 = h2>>min_ab;
1345     Записывает в mSpriteOffset[0].x значение (refSprite[0].x<<(alpha+beta+rho-min_ab)) + (-r*refSprite[0].x + refVirtual[0].x)*h3*(-mRefVop[0].x) + (-r*refSprite[0].x + refVirtual[1].x)*w3*(-mRefVop[0].y) + (1<<(alpha+beta+rho-min_ab-1))
1349     Записывает в mSpriteOffset[0].y значение (refSprite[0].y<<(alpha+beta+rho-min_ab)) + (-r*refSprite[0].y + refVirtual[0].y)*h3*(-mRefVop[0].x) + (-r*refSprite[0].y + refVirtual[1].y)*w3*(-mRefVop[0].y) + (1<<(alpha+beta+rho-min_ab-1))
1353     Записывает в mSpriteOffset[1].x значение (-r*refSprite[0].x + refVirtual[0].x)*h3*(-2*mRefVop[0].x + 1) + (-r*refSprite[0].x + refVirtual[1].x)*w3*(-2*mRefVop[0].y + 1) + 2*w2*h3*r*refSprite[0].x - 16*w2*h3 + (1<<(alpha+beta+rho-min_ab+1))
1358     Записывает в mSpriteOffset[1].y значение (-r*refSprite[0].y + refVirtual[0].y)*h3*(-2*mRefVop[0].x + 1) + (-r*refSprite[0].y + refVirtual[1].y)*w3*(-2*mRefVop[0].y + 1) + 2*w2*h3*r*refSprite[0].y - 16*w2*h3 + (1<<(alpha+beta+rho-min_ab+1))
1363     Записывает в mSpriteDelta[0].x значение (-r*refSprite[0].x + refVirtual[0].x)*h3
1364     Записывает в mSpriteDelta[0].y значение (-r*refSprite[0].x + refVirtual[1].x)*w3
1365     Записывает в mSpriteDelta[1].x значение (-r*refSprite[0].y + refVirtual[0].y)*h3
1366     Записывает в mSpriteDelta[1].y значение (-r*refSprite[0].y + refVirtual[1].y)*w3
1368     Записывает в mSpriteShift.x значение alpha + beta + rho - min_ab
1369     Записывает в mSpriteShift.y значение alpha + beta + rho - min_ab + 2
1370     Выходит из ближайшего цикла или switch — break;
1374 Если (mSpriteDelta[0].x == accuracy<<mSpriteShift.x && mSpriteDelta[0].y == 0 && mSpriteDelta[1].x == 0 && mSpriteDelta[1].y == accuracy<<mSpriteShift.x)
1377   Обновляет mSpriteOffset[0].x операцией >>= с mSpriteShift.x
1378   Обновляет mSpriteOffset[0].y операцией >>= с mSpriteShift.x
1379   Обновляет mSpriteOffset[1].x операцией >>= с mSpriteShift.y
1380   Обновляет mSpriteOffset[1].y операцией >>= с mSpriteShift.y
1381   Записывает в mSpriteDelta[0].x значение accuracy
1382   Записывает в mSpriteDelta[0].y значение 0
1383   Записывает в mSpriteDelta[1].x значение 0
1384   Записывает в mSpriteDelta[1].y значение accuracy
1385   Записывает в mSpriteShift.x значение 0
1386   Записывает в mSpriteShift.y значение 0
1388   Записывает в mSpriteWarpingPointsUsed значение 1
1390 Иначе
1392   Объявляет — int32 shift_y = 16 - mSpriteShift.x;
1393   Объявляет — int32 shift_c = 16 - mSpriteShift.y;
1395   Обновляет mSpriteOffset[0].x операцией <<= с shift_y
1396   Обновляет mSpriteOffset[0].y операцией <<= с shift_y
1398   Обновляет mSpriteOffset[1].x операцией <<= с shift_c
1399   Обновляет mSpriteOffset[1].y операцией <<= с shift_c
1401   Обновляет mSpriteDelta[0].x операцией <<= с shift_y
1402   Обновляет mSpriteDelta[0].y операцией <<= с shift_y
1404   Обновляет mSpriteDelta[1].x операцией <<= с shift_y
1405   Обновляет mSpriteDelta[1].y операцией <<= с shift_y
1407   Записывает в mSpriteShift.x значение 16
1408   Записывает в mSpriteShift.y значение 16
1410   Записывает в mSpriteWarpingPointsUsed значение mSpriteWarpingPoints
```

<a id="sym-1161421"></a>

## vdecmpeg4::M4BitstreamCache::M4BitstreamCache

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1419 · function

```
vdecmpeg4::M4BitstreamCache::M4BitstreamCache()
```

AST · строки 1419–1422

```
1420 Инициализирует — : mpCacheEntry(nullptr)
1421 Пустое тело функции.
```

<a id="sym-1161422"></a>

## vdecmpeg4::M4BitstreamCache::~M4BitstreamCache

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1424 · function

```
vdecmpeg4::M4BitstreamCache::~M4BitstreamCache()
```

AST · строки 1424–1426

```
1425 Пустое тело функции.
```

<a id="sym-1161423"></a>

## vdecmpeg4::M4BitstreamCache::Init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1428 · function

```
VIDError vdecmpeg4::M4BitstreamCache::Init(M4MemHandler & memSys)
```

AST · строки 1428–1435

```
1430 Если ((mpCacheEntry = (M4BitstreamCacheEntry*)memSys.malloc(sizeof(M4BitstreamCacheEntry), 128)) != nullptr)
1432   Возвращает VID_OK
1434 Возвращает VID_ERROR_OUT_OF_MEMORY
```

<a id="sym-1161424"></a>

## vdecmpeg4::M4BitstreamCache::Exit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.cpp, строка 1437 · function

```
void vdecmpeg4::M4BitstreamCache::Exit(M4MemHandler & memSys)
```

Передаёт управление memSys.free с аргументами mpCacheEntry. Сам вызов записан как отдельная инструкция.

AST · строки 1437–1440

```
1439 Вызывает memSys.free(mpCacheEntry)
```

<a id="sym-1161425"></a>

## vdecmpeg4::M4BitstreamParser::M4BitstreamParser

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 42 · prototype

```
vdecmpeg4::M4BitstreamParser::M4BitstreamParser()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161411)

Комментарий исходника

```
! Default constructor
```

<a id="sym-1161426"></a>

## vdecmpeg4::M4BitstreamParser::~M4BitstreamParser

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 45 · prototype

```
vdecmpeg4::M4BitstreamParser::~M4BitstreamParser()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161412)

Комментарий исходника

```
!	Destructor
```

<a id="sym-1161427"></a>

## vdecmpeg4::M4BitstreamParser::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 48 · prototype

```
VIDError vdecmpeg4::M4BitstreamParser::init(M4Decoder * decoder,M4Bitstream * bitstream)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161413)

Комментарий исходника

```
! Perform initialization of data structures
```

<a id="sym-1161428"></a>

## vdecmpeg4::M4BitstreamParser::reset

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 51 · prototype

```
VIDError vdecmpeg4::M4BitstreamParser::reset()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161414)

Комментарий исходника

```
! Attach parser to new stream
```

<a id="sym-1161429"></a>

## vdecmpeg4::M4BitstreamParser::initFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 54 · prototype

```
void vdecmpeg4::M4BitstreamParser::initFrame(int16 width,int16 height)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161415)

Комментарий исходника

```
! Handle change/update of frame parameters
```

<a id="sym-1161430"></a>

## vdecmpeg4::M4BitstreamParser::parseMPEG4ES

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 57 · prototype

```
VIDError vdecmpeg4::M4BitstreamParser::parseMPEG4ES(M4PictureType & pictureType)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161417)

Комментарий исходника

```
! Parsing of full MPEG4-ES
```

<a id="sym-1161431"></a>

## vdecmpeg4::M4BitstreamParser::findNextStartCode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 60 · prototype

```
VIDError vdecmpeg4::M4BitstreamParser::findNextStartCode(uint32 & absolutePos)
```

Комментарий исходника

```
! Scan stream for next valid startcode
```

<a id="sym-1161432"></a>

## vdecmpeg4::M4BitstreamParser::getCbpCIntra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 62 · function

```
int32 vdecmpeg4::M4BitstreamParser::getCbpCIntra()
```

AST · строки 62–72

```
64 Объявляет — uint32 index;
65 Цикл с условием — while((index = mBitstream->show(9)) == 1)
67   Вызывает mBitstream->skip(9)
69 Обновляет index операцией >>= с 3
70 Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mTabCbpCIntra[index]))
71 Возвращает VLC_CODE(mVLCDecoder.mTabCbpCIntra[index])
```

<a id="sym-1161433"></a>

## vdecmpeg4::M4BitstreamParser::getCbpCInter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 74 · function

```
int32 vdecmpeg4::M4BitstreamParser::getCbpCInter()
```

AST · строки 74–83

```
76 Объявляет — uint32 index;
77 Цикл с условием — while((index = M4_CLIP(mBitstream->show(9), 256)) == 1)
79   Вызывает mBitstream->skip(9)
81 Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mTabCbpCInter[index]))
82 Возвращает VLC_CODE(mVLCDecoder.mTabCbpCInter[index])
```

<a id="sym-1161434"></a>

## vdecmpeg4::M4BitstreamParser::getMBType

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 85 · function

```
uint8 vdecmpeg4::M4BitstreamParser::getMBType()
```

AST · строки 85–97

```
87 Объявляет — uint8 type;
88 Цикл — for(type = 0; type <= 3; type++)
90   Если (mBitstream->getBit())
92     Выходит из ближайшего цикла или switch — break;
95 Вызывает M4CHECK(type <= 3)
96 Возвращает type
```

<a id="sym-1161435"></a>

## vdecmpeg4::M4BitstreamParser::getCbpy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 108 · function

```
uint32 vdecmpeg4::M4BitstreamParser::getCbpy(bool intra)
```

AST · строки 108–114

```
110 Объявляет — uint32 index = mBitstream->show(6);
111 Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mTabCbpY[index]))
112 Объявляет — uint32 cbpy = VLC_CODE(mVLCDecoder.mTabCbpY[index]);
113 Возвращает intra ? cbpy : 15 - cbpy
```

<a id="sym-1161436"></a>

## vdecmpeg4::M4BitstreamParser::getDCScaler

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 117 · function

```
uint16 vdecmpeg4::M4BitstreamParser::getDCScaler(uint8 quant,bool luminance)
```

AST · строки 117–136

```
119 Если (quant > 0 && quant < 5)
121   Возвращает 8
123 Если (quant < 25 && !luminance)
125   Возвращает (quant + 13) >> 1
127 Если (quant < 9)
129   Возвращает (uint16)(quant << 1)
131 Если (quant < 25)
133   Возвращает quant + 8
135 Возвращает luminance ? (uint16)(quant << 1) - 16 : quant - 6
```

<a id="sym-1161437"></a>

## vdecmpeg4::M4BitstreamParser::getDCSize

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 138 · function

```
int32 vdecmpeg4::M4BitstreamParser::getDCSize(bool luminance)
```

AST · строки 138–171

```
140 Объявляет — uint32 code, i;
142 Если (luminance)
144   Записывает в code значение mBitstream->show(11)
145   Цикл — for (i = 11; i > 3; i--)
147     Если (code == 1)
149       Вызывает mBitstream->skip(i)
150       Возвращает (int32)(i + 1)
152     Обновляет code операцией >>= с 1
154   Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mDCLumTab[code]))
155   Возвращает VLC_CODE(mVLCDecoder.mDCLumTab[code])
157 Иначе
159   Записывает в code значение mBitstream->show(12)
160   Цикл — for(i = 12; i > 2; i--)
162     Если (code == 1)
164       Вызывает mBitstream->skip(i)
165       Возвращает (int32)i
167     Обновляет code операцией >>= с 1
169   Возвращает 3 - (int32)mBitstream->getBits(2)
```

<a id="sym-1161438"></a>

## vdecmpeg4::M4BitstreamParser::getDCDiff

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 173 · function

```
int32 vdecmpeg4::M4BitstreamParser::getDCDiff(uint32 dc_size)
```

AST · строки 173–179

```
175 Вызывает M4CHECK(dc_size < 32U)
176 Объявляет — int32 code = (int32)mBitstream->getBits(dc_size);
177 Объявляет — int32 msb = code >> (dc_size - 1);
178 Возвращает msb == 0 ? -1 * (code^((1<<dc_size) - 1)) : code
```

<a id="sym-1161439"></a>

## vdecmpeg4::M4BitstreamParser::decodeInterBlock

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 181 · function

```
void vdecmpeg4::M4BitstreamParser::decodeInterBlock(int16 * block)
```

Передаёт управление getInterBlockNoAsm с аргументами block. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает getInterBlockNoAsm(block)
```

<a id="sym-1161440"></a>

## vdecmpeg4::M4BitstreamParser::decodeIntraBlock

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 186 · function

```
void vdecmpeg4::M4BitstreamParser::decodeIntraBlock(int16 * block,uint32 direction,uint32 startCoeff)
```

Передаёт управление getIntraBlockNoAsm с аргументами block, direction, startCoeff. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает getIntraBlockNoAsm(block, direction, startCoeff)
```

<a id="sym-1161441"></a>

## vdecmpeg4::M4BitstreamParser::getQuantiserChange

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 191 · function

```
int32 vdecmpeg4::M4BitstreamParser::getQuantiserChange()
```

AST · строки 191–205

```
193 Если ( !mBitstream->getBit() )
195   Возвращает 0
197 Иначе
197   Если (!mBitstream->getBit() )
199     Возвращает -2
201   Иначе
203     Возвращает 2
```

<a id="sym-1161442"></a>

## vdecmpeg4::M4BitstreamParser::getIntraBlockNoAsm

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 223 · function

```
void vdecmpeg4::M4BitstreamParser::getIntraBlockNoAsm(int16 * block,uint32 direction,uint32 startCoeff)
```

AST · строки 223–240

```
225 Объявляет — const uint8* scan = mScanTable[direction];
226 Объявляет — int32 last, run;
228 Тело цикла — do
230   Объявляет — int32 level = mVLCDecoder.getCoeffIntraNoAsm(run, last, *mBitstream);
231   Вызывает M4CHECK((level >= -2047) && (level <= 2047) && "getIntraBlock: intra_overflow!!")
232   Вызывает M4CHECK(run != -1 && "getIntraBlock: invalid run")
233   Вызывает M4CHECK(run >= 0 && "getIntraBlock: invalid run")
234   Обновляет startCoeff операцией += с (uint32)run
235   Вызывает M4CHECK(startCoeff<64)
236   Записывает в block[ scan[startCoeff] ] значение (int16)level
237   Операция — startCoeff++
228 Условие продолжения — (!last)
```

<a id="sym-1161443"></a>

## vdecmpeg4::M4BitstreamParser::getInterBlockNoAsm

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 242 · function

```
void vdecmpeg4::M4BitstreamParser::getInterBlockNoAsm(int16 * block)
```

AST · строки 242–259

```
244 Объявляет — const uint8* scan = mScanTable[0];
245 Объявляет — int32 run, last;
246 Объявляет — int32 p = 0;
248 Тело цикла — do
250   Объявляет — int32 level = mVLCDecoder.getCoeffInterNoAsm(run, last, *mBitstream);
251   Вызывает M4CHECK((level >= -2047) && (level <= 2047) && "getInterBlock: level overflow!!")
252   Вызывает M4CHECK(run != -1 && "getInterBlock: invalid run")
253   Обновляет p операцией += с run
254   Вызывает M4CHECK(p<64)
255   Записывает в block[ scan[p] ] значение (int16)level
256   Операция — p++
248 Условие продолжения — (!last)
```

<a id="sym-1161444"></a>

## vdecmpeg4::M4BitstreamParser::getMv

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 261 · function

```
int32 vdecmpeg4::M4BitstreamParser::getMv(const uint16 code)
```

AST · строки 261–280

```
263 Объявляет — int32 res;
264 Объявляет — int32 mv;
265 Объявляет — int32 scale_fac = 1 << (code - 1);
267 Объявляет — int32 codeMagnitude = getMvVlc();
269 Если (scale_fac == 1 || codeMagnitude == 0)
271   Возвращает codeMagnitude
275 Вызывает M4CHECK(code <= 32U)
276 Записывает в res значение (int32)mBitstream->getBits(code - 1)
277 Записывает в mv значение ((M4_ABS(codeMagnitude) - 1) * scale_fac) + res + 1
279 Возвращает codeMagnitude < 0 ? -mv : mv
```

<a id="sym-1161445"></a>

## vdecmpeg4::M4BitstreamParser::GetWidth

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 282 · function

```
int16 vdecmpeg4::M4BitstreamParser::GetWidth() const
```

AST · строки 282–285

```
284 Возвращает mVOLInfo.mWidth
```

<a id="sym-1161446"></a>

## vdecmpeg4::M4BitstreamParser::GetHeight

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 287 · function

```
int16 vdecmpeg4::M4BitstreamParser::GetHeight() const
```

AST · строки 287–290

```
289 Возвращает mVOLInfo.mHeight
```

<a id="sym-1161447"></a>

## vdecmpeg4::M4BitstreamParser::GetLastVopTime

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 292 · function

```
double vdecmpeg4::M4BitstreamParser::GetLastVopTime() const
```

AST · строки 292–295

```
294 Возвращает mVopTime
```

<a id="sym-1161448"></a>

## vdecmpeg4::M4BitstreamParser::GetVOLInfo

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 297 · function

```
const VIDStreamEvents::VOLInfo & vdecmpeg4::M4BitstreamParser::GetVOLInfo() const
```

Границы Ctags · строки 297–300

```
299 Возвращает mVOLInfo
```

<a id="sym-1161449"></a>

## vdecmpeg4::M4BitstreamParser::videoPacketHeader

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 302 · prototype

```
VIDError vdecmpeg4::M4BitstreamParser::videoPacketHeader()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161418)

<a id="sym-1161450"></a>

## vdecmpeg4::M4BitstreamParser::readGMCSprite

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 306 · prototype

```
void vdecmpeg4::M4BitstreamParser::readGMCSprite()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161419)

Комментарий исходника

```
! Read the data from the vidConv stream
```

<a id="sym-1161451"></a>

## vdecmpeg4::M4BitstreamParser::decodeGMCSprite

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 309 · prototype

```
void vdecmpeg4::M4BitstreamParser::decodeGMCSprite()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161420)

Комментарий исходника

```
! Decode GMC sprite
```

<a id="sym-1161452"></a>

## vdecmpeg4::M4BitstreamParser::setMatrix

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 312 · function

```
void vdecmpeg4::M4BitstreamParser::setMatrix(uint8 * matrixOut,const uint8 * matrixIn)
```

AST · строки 312–318

```
314 Цикл — for(uint32 i=0; i<64; ++i)
316   Записывает в matrixOut[i] значение matrixIn[i]
```

<a id="sym-1161453"></a>

## vdecmpeg4::M4BitstreamParser::log2bin

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 321 · function

```
uint32 vdecmpeg4::M4BitstreamParser::log2bin(uint32 value)
```

AST · строки 321–330

```
323 Объявляет — uint32 n = 0;
324 Цикл с условием — while(value)
326   Обновляет value операцией >>= с 1
327   Операция — ++n
329 Возвращает n
```

<a id="sym-1161454"></a>

## vdecmpeg4::M4BitstreamParser::getMatrix

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 333 · function

```
void vdecmpeg4::M4BitstreamParser::getMatrix(uint8 * matrix)
```

AST · строки 333–352

```
335 Объявляет — uint32 last;
336 Объявляет — uint32 i = 0;
337 Объявляет — uint32 value = 0;
338 Тело цикла — do
340   Записывает в last значение value
341   Записывает в value значение mBitstream->getBits(8)
342   Записывает в matrix[mScanTable[0][i++]] значение (uint8)value
338 Условие продолжения — (value != 0 && i < 64)
347 Операция — i--
348 Цикл с условием — while(i < 64)
350   Записывает в matrix[mScanTable[0][i++] ] значение (uint8)last
```

<a id="sym-1161455"></a>

## vdecmpeg4::M4BitstreamParser::getTrajaPoint

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 354 · prototype

```
int32 vdecmpeg4::M4BitstreamParser::getTrajaPoint()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161416)

<a id="sym-1161456"></a>

## vdecmpeg4::M4BitstreamParser::getMvVlc

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 355 · function

```
int32 vdecmpeg4::M4BitstreamParser::getMvVlc()
```

AST · строки 355–383

```
357 Объявляет — uint32 index;
359 Если (mBitstream->getBit())
361   Возвращает 0
364 Записывает в index значение mBitstream->show(12)
366 Если (index >= 512)
368   Записывает в index значение (index >> 8) - 2
369   Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mTabTMNMV0[index]))
370   Возвращает (int16)(VLC_CODE(mVLCDecoder.mTabTMNMV0[index]))
373 Если (index >= 128)
375   Записывает в index значение (index >> 2) - 32
376   Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mTabTMNMV1[index]))
377   Возвращает (int16)VLC_CODE(mVLCDecoder.mTabTMNMV1[index])
380 Обновляет index операцией -= с 4
381 Вызывает mBitstream->skip(VLC_LEN(mVLCDecoder.mTabTMNMV2[index]))
382 Возвращает (int16)VLC_CODE(mVLCDecoder.mTabTMNMV2[index])
```

<a id="sym-1161457"></a>

## vdecmpeg4::M4BitstreamParser::M4BitstreamParser

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 386 · prototype

```
vdecmpeg4::M4BitstreamParser::M4BitstreamParser(const M4BitstreamParser & pObj)
```

Комментарий исходника

```
! Copy-constructor not implemented
```

<a id="sym-1161458"></a>

## vdecmpeg4::M4BitstreamParser::operator =

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 389 · prototype

```
const M4BitstreamParser & vdecmpeg4::M4BitstreamParser::operator =(const M4BitstreamParser & pObj)
```

Комментарий исходника

```
! Assignment operator not implemented
```

<a id="sym-1161459"></a>

## vdecmpeg4::M4BitstreamCache::M4BitstreamCache

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 478 · prototype

```
vdecmpeg4::M4BitstreamCache::M4BitstreamCache()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161421)

<a id="sym-1161460"></a>

## vdecmpeg4::M4BitstreamCache::~M4BitstreamCache

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 479 · prototype

```
vdecmpeg4::M4BitstreamCache::~M4BitstreamCache()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161422)

<a id="sym-1161461"></a>

## vdecmpeg4::M4BitstreamCache::Init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 481 · prototype

```
VIDError vdecmpeg4::M4BitstreamCache::Init(M4MemHandler & memSys)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161423)

<a id="sym-1161462"></a>

## vdecmpeg4::M4BitstreamCache::Exit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 482 · prototype

```
void vdecmpeg4::M4BitstreamCache::Exit(M4MemHandler & memSys)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161424)

<a id="sym-1161463"></a>

## vdecmpeg4::M4BitstreamCache::Alloc

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4BitstreamParser.h, строка 484 · function

```
M4BitstreamCacheEntry & vdecmpeg4::M4BitstreamCache::Alloc()
```

Границы Ctags · строки 484–488

```
486 Вызывает FMemory::Memzero(mpCacheEntry->mDctFromBitstream, sizeof(mpCacheEntry->mDctFromBitstream))
487 Возвращает *mpCacheEntry
```

<a id="sym-1161464"></a>

## vdecmpeg4::M4Decoder::create

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 36 · function

```
M4Decoder * vdecmpeg4::M4Decoder::create(M4MemHandler & memHandler)
```

AST · строки 36–39

```
38 Возвращает new(memHandler) M4Decoder(memHandler)
```

<a id="sym-1161465"></a>

## vdecmpeg4::M4Decoder::destroy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 49 · function

```
void vdecmpeg4::M4Decoder::destroy(M4Decoder * & pDecoder,M4MemHandler & memHandler)
```

AST · строки 49–57

```
51 Если (pDecoder)
53   Вызывает pDecoder->~M4Decoder()
54   Вызывает memHandler.free(pDecoder)
55   Записывает в pDecoder значение nullptr
```

<a id="sym-1161466"></a>

## vdecmpeg4::M4Decoder::VIDPrintf

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 60 · function

```
void vdecmpeg4::M4Decoder::VIDPrintf(const char * pFormat,...)
```

AST · строки 60–72

```
62 Если (mCbPrintf)
64   Объявляет — char buffer[512];
65   Объявляет — va_list args;
66   Вызывает va_start(args, pFormat)
67   Вызывает vsnprintf(buffer, 512, pFormat, args)
68   Вызывает va_end(args)
69   Записывает в buffer[511] значение '\0'
70   Вызывает mCbPrintf(buffer)
```

<a id="sym-1161467"></a>

## vdecmpeg4::M4Decoder::M4Decoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 81 · function

```
vdecmpeg4::M4Decoder::M4Decoder(M4MemHandler & memHandler)
```

AST · строки 81–102

```
82 Инициализирует — : mDecoderFlags(0) , mIPMacroblocks(0) , mBMacroblocks(0) , mMotVecMgr(0) , mpStreamIO(nullptr) , mpStreamEvents(nullptr) , mMemSys(memHandler)
90 Операция — static_assert(sizeof(M4_MB) == 256, "Size mismatch");
91 Записывает в mCurrent значение mTempImage[0] = mTempImage[1] = mReference[0] = mReference[1] = 0
93 Записывает в mpVidImage значение nullptr
94 Записывает в mNumVidImages значение 0
97 Вызывает mBitstream.setMemoryHook(mMemSys)
99 Ветка препроцессора — #ifdef _M4_ENABLE_BMP_OUT
100   Записывает в mBaseName[0] значение '\0'
```

<a id="sym-1161468"></a>

## vdecmpeg4::M4Decoder::~M4Decoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 109 · function

```
vdecmpeg4::M4Decoder::~M4Decoder()
```

AST · строки 109–113

```
111 Вызывает mXCommand.Exit()
112 Вызывает freeStuff()
```

<a id="sym-1161469"></a>

## vdecmpeg4::M4Decoder::freeBuffers

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 120 · function

```
void vdecmpeg4::M4Decoder::freeBuffers()
```

AST · строки 120–150

```
122 Цикл — for(uint32 i=0; i<2; ++i)
124   Если (mReference[i])
126     Вызывает mReference[i]->RefRemove()
127     Записывает в mReference[i] значение nullptr
131 Записывает в mCurrent значение nullptr
133 Если (mpVidImage)
135   Цикл — for(uint32 i=0; i<mNumVidImages; ++i)
137     Вызывает mpVidImage[i]->RefRemove()
139   Вызывает mMemSys.free(mpVidImage)
140   Записывает в mpVidImage значение nullptr
143 Вызывает M4Image::destroy(mTempImage[0], this)
144 Вызывает M4Image::destroy(mTempImage[1], this)
146 Вызывает mMemSys.free(mIPMacroblocks)
147 Записывает в mIPMacroblocks значение nullptr
148 Вызывает mMemSys.free(mBMacroblocks)
149 Записывает в mBMacroblocks значение nullptr
```

<a id="sym-1161470"></a>

## vdecmpeg4::M4Decoder::freeStuff

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 157 · function

```
void vdecmpeg4::M4Decoder::freeStuff()
```

AST · строки 157–162

```
159 Вызывает freeBuffers()
160 Вызывает mBitstreamCache.Exit(mMemSys)
161 Вызывает M4MotionVectorMgr::destroy(mMotVecMgr, mMemSys)
```

<a id="sym-1161471"></a>

## vdecmpeg4::M4Decoder::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 173 · function

```
VIDError vdecmpeg4::M4Decoder::init(const VIDDecoderSetup * setup)
```

AST · строки 173–214

```
175 Вызывает M4CHECK(setup)
177 Объявляет — VIDError error = VID_OK;
179 Записывает в mFrameCounter значение 0
180 Записывает в mWidth значение 0
181 Записывает в mHeight значение 0
182 Записывает в mDecoderFlags значение setup->flags
185 Записывает в mNumVidImages значение mDecoderFlags & VID_DECODER_VID_BUFFERS ? setup->numOfVidBuffers : 3
186 Если (mNumVidImages < 3)
188   Возвращает VID_ERROR_SETUP_NUMBER_OF_VID_BUFFERS_INVALID
192 Записывает в error значение mBitstreamParser.init(this, &mBitstream)
193 Если (error == VID_OK)
195   Записывает в error значение mBitstreamCache.Init(mMemSys)
196   Если (error == VID_OK)
198     Записывает в error значение VID_ERROR_OUT_OF_MEMORY
199     Записывает в mMotVecMgr значение M4MotionVectorMgr::create(this, mMemSys)
200     Если (mMotVecMgr)
202       Записывает в error значение mXCommand.Init(this)
203       Если (error == VID_OK)
205         Возвращает VID_OK
212 Вызывает freeStuff()
213 Возвращает error
```

<a id="sym-1161472"></a>

## vdecmpeg4::M4Decoder::initBuffers

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 226 · function

```
VIDError vdecmpeg4::M4Decoder::initBuffers(int16 width,int16 height)
```

AST · строки 226–301

```
229 Вызывает M4CHECK(width>=32 && height>=32)
231 Вызывает M4CHECK((width &0xf)==0)
232 Вызывает M4CHECK((height&0xf)==0)
235 Если (mpVidImage != nullptr && width == mWidth && height == mHeight)
238   Если (mBitstreamParser.GetLastVopTime() > 0.0)
241     Возвращает VID_OK
243   Иначе
246     Возвращает VID_OK
250 Записывает в mWidth значение width
251 Записывает в mHeight значение height
254 Вызывает freeBuffers()
257 Записывает в mpVidImage значение (M4Image**)mMemSys.malloc(sizeof(M4Image*) * mNumVidImages)
258 Цикл — for(uint32 i=0; i < mNumVidImages; ++i)
260   Записывает в mpVidImage[i] значение M4Image::create(this, mWidth, mHeight)
261   Если (!mpVidImage[i])
263     Вызывает freeBuffers()
264     Возвращает VID_ERROR_OUT_OF_MEMORY
269 Записывает в mCurrent значение mpVidImage[0]
271 Записывает в mReference[0] значение mpVidImage[1]
272 Вызывает mReference[0]->RefAdd()
274 Записывает в mReference[1] значение mpVidImage[2]
275 Вызывает mReference[1]->RefAdd()
277 Вызывает mBitstreamParser.initFrame(mWidth, mHeight)
280 Записывает в mMBWidth значение (uint16)((mWidth +15)>>4)
281 Записывает в mMBHeight значение (uint16)((mHeight+15)>>4)
283 Записывает в mIPMacroblocks значение (M4_MB*)mMemSys.malloc(mMBWidth * mMBHeight * sizeof(M4_MB))
284 Если (!mIPMacroblocks)
286   Вызывает freeBuffers()
287   Возвращает VID_ERROR_OUT_OF_MEMORY
290 Записывает в mTempImage[0] значение M4Image::create(this, mWidth, mHeight)
291 Записывает в mTempImage[1] значение M4Image::create(this, mWidth, mHeight)
292 Записывает в mBMacroblocks значение (M4_MB*)mMemSys.malloc(mMBWidth * mMBHeight * sizeof(M4_MB))
293 Если (!mTempImage[0] || !mTempImage[1] || !mBMacroblocks)
295   Вызывает freeBuffers()
296   Возвращает VID_ERROR_OUT_OF_MEMORY
299 Записывает в mCurrent значение nullptr
300 Возвращает VID_OK
```

<a id="sym-1161473"></a>

## vdecmpeg4::M4Decoder::AllocVidFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 310 · function

```
M4Image * vdecmpeg4::M4Decoder::AllocVidFrame()
```

AST · строки 310–327

```
312 Цикл — for(uint32 i=0; i<mNumVidImages; ++i)
314   Вызывает M4CHECKF(mpVidImage[i]->RefGet() >= 1, TEXT("Refcount error! Someone decremented twice %d"), mpVidImage[i]->RefGet())
315   Вызывает M4CHECKF(mpVidImage[i]->RefGet() <= 3, TEXT("Refcount error! Someone incremented too often (todo!) %d"), mpVidImage[i]->RefGet())
318 Цикл — for(uint32 i=0; i<mNumVidImages; ++i)
321   Если (mpVidImage[i]->RefGet() == 1)
323     Возвращает mpVidImage[i]
326 Возвращает nullptr
```

<a id="sym-1161474"></a>

## vdecmpeg4::M4Decoder::StreamSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 341 · function

```
VIDError vdecmpeg4::M4Decoder::StreamSet(VIDStreamIO * pStreamIO,VIDStreamEvents * pEvents)
```

AST · строки 341–352

```
343 Записывает в mpStreamIO значение pStreamIO
345 Если (mpStreamIO)
347   Вызывает mBitstream.init(mpStreamIO, DEFAULT_STREAM_BUFFER_BYTES)
348   Вызывает mBitstreamParser.reset()
350 Записывает в mpStreamEvents значение pEvents
351 Возвращает VID_OK
```

<a id="sym-1161475"></a>

## vdecmpeg4::M4Decoder::StreamDecode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 363 · function

```
VIDError vdecmpeg4::M4Decoder::StreamDecode(float,const VIDImage ** result)
```

AST · строки 363–526

```
365 Если (mpStreamIO == nullptr && mBitstream.getBaseAddr() == nullptr)
367   Возвращает VID_ERROR_STREAM_NOT_SET
370 Записывает в *result значение nullptr
372 Объявляет — VIDImageInfo* pImageInfo;
373 Объявляет — VIDError error = VID_OK;
374 Объявляет — M4Image* pReturnedImage;
376 Объявляет — M4PictureType type;
380 Объявляет — M4Image* pFinishedImage = nullptr;
381 Если (mpVidImage)
383   Записывает в pFinishedImage значение AllocVidFrame()
384   Если (pFinishedImage == nullptr)
386     Возвращает VID_ERROR_DECODE_NO_VID_BUFFER_AVAILABLE
390 Тело цикла — do
393   Тело цикла — do
395     Записывает в error значение mBitstreamParser.parseMPEG4ES(type)
393   Условие продолжения — (error == VID_ERROR_STREAM_VOP_NOT_CODED)
400   Если (error != VID_OK)
402     Возвращает error
406   Если (type == M4PIC_VOL)
409     Если (mpStreamEvents)
411       Вызывает mpStreamEvents->FoundVideoObjectLayer(mBitstreamParser.GetVOLInfo())
414     Записывает в error значение initBuffers(mBitstreamParser.GetWidth(), mBitstreamParser.GetHeight())
415     Если (error != VID_OK)
417       Возвращает error
420     Записывает в pFinishedImage значение AllocVidFrame()
421     Если (pFinishedImage == nullptr)
423       Возвращает VID_ERROR_DECODE_NO_VID_BUFFER_AVAILABLE
390 Условие продолжения — (type == M4PIC_VOL)
431 Если (type < M4PIC_I_VOP || type > M4PIC_S_VOP)
433   Возвращает VID_ERROR_DECODE_INVALID_VOP
437 Вызывает M4CHECK(pFinishedImage)
438 Записывает в mCurrent значение pFinishedImage
439 Записывает в pFinishedImage значение nullptr
442 Вызывает mXCommand.FrameBegin(mCurrent, &mBitstreamParser.mHeaderInfo, mReference)
444 Если (type == M4PIC_P_VOP)
446   Записывает в error значение pFrame(false)
448 Иначе
448   Если (type == M4PIC_I_VOP)
450     Записывает в error значение iFrame()
452   Иначе
452     Если (type == M4PIC_B_VOP)
454       Записывает в error значение bFrame()
456     Иначе
458       Записывает в error значение pFrame(true)
460 Если (error != VID_OK)
462   Возвращает error
465 Записывает в pImageInfo значение &mCurrent->mImageInfo
466 Записывает в pImageInfo->mFrameNumber значение mFrameCounter
468 Записывает в mCurrent->mImage.time значение mBitstreamParser.GetLastVopTime()
472 Если (type != M4PIC_B_VOP)
476   Записывает в *result значение &mReference[0]->mImage
479   Вызывает mReference[0]->RefAdd()
482   Вызывает mCurrent->RefAdd()
485   Вызывает mReference[1]->RefRemove()
487   Записывает в mReference[1] значение mReference[0]
488   Записывает в mReference[0] значение mCurrent
490 Иначе
493   Записывает в *result значение &mCurrent->mImage
495   Вызывает mCurrent->RefAdd()
497 Записывает в mCurrent значение nullptr
498 Операция — mFrameCounter++
500 Вызывает mXCommand.FrameEnd()
503 Записывает в pImageInfo->mFrameBytes значение mBitstream.totalBitsGet()>>3
504 Записывает в pImageInfo->mMacroblockInfo значение mXCommand.GetMacroblockInfo()
507 Записывает в pReturnedImage значение (M4Image*)(*result)->_private
508 Вызывает M4CHECK(pReturnedImage)
509 Если (pReturnedImage->mImageInfo.mFrameType == VID_IMAGEINFO_FRAMETYPE_UNKNOWN)
511   Вызывает pReturnedImage->RefRemove()
512   Возвращает VID_ERROR_STREAM_UNDERFLOW
514 Иначе
517   Ветка препроцессора — #ifdef _M4_ENABLE_BMP_OUT
518     Если (mBaseName[0] && pReturnedImage)
521       Вызывает pReturnedImage->saveBMP(mBaseName, mFrameCounter-1)
524   Возвращает VID_OK
```

<a id="sym-1161476"></a>

## vdecmpeg4::M4Decoder::StreamSeekNotify

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 537 · function

```
VIDError vdecmpeg4::M4Decoder::StreamSeekNotify()
```

AST · строки 537–557

```
539 Если (mpStreamIO)
541   Вызывает mBitstream.init(mpStreamIO, DEFAULT_STREAM_BUFFER_BYTES)
543 Вызывает mBitstreamParser.reset()
546 Если (mpVidImage)
549   Цикл — for(uint32 i=0; i < mNumVidImages; ++i)
551     Записывает в mpVidImage[i]->mImageInfo.mFrameType значение VID_IMAGEINFO_FRAMETYPE_UNKNOWN
552     Вызывает mpVidImage[i]->Black()
554   Вызывает freeBuffers()
556 Возвращает VID_OK
```

<a id="sym-1161477"></a>

## vdecmpeg4::M4Decoder::iFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 566 · function

```
VIDError vdecmpeg4::M4Decoder::iFrame()
```

AST · строки 566–642

```
568 Записывает в mCurrent->mImageInfo.mFrameType значение VID_IMAGEINFO_FRAMETYPE_I
570 Объявляет — uint16 quant = mBitstreamParser.mHeaderInfo.mQuant;
571 Объявляет — M4_MB* mb = mIPMacroblocks;
572 Цикл — for(int32 y=0; y<mMBHeight; ++y)
574   Цикл — for(int32 x=0; x<mMBWidth; ++x, ++mb)
578     Записывает в mb->mFlags значение 0
579     Объявляет — int32 mbcbpc = mBitstreamParser.getCbpCIntra();
580     Записывает в mb->mMode значение (uint8)(mbcbpc & 7)
581     Записывает в mb->mModeIntra значение mIntraMacroBlocks[mb->mMode]
582     Вызывает M4CHECK(mb->mMode != M4_MBMODE_STUFFING)
583     Если (mb->mMode == M4_MBMODE_STUFFING)
585       Вызывает VIDPrintf("M4Decoder::iFrame(): Stuffing not supported!\n")
586       Возвращает VID_ERROR_DECODE_STUFFING_NOT_SUPPORTED
589     Объявляет — uint32 cbpc = (uint32)(mbcbpc >> 4);
593     Объявляет — bool useACPredition = !!mBitstream.getBit();
597     Записывает в mb->mCbp значение (uint8)((mBitstreamParser.getCbpy(true) << 2) | cbpc)
599     Если (mb->mMode == M4_MBMODE_INTRA_Q)
602       Обновляет quant операцией += с (int16)mDequantTable[mBitstream.getBits(2)]
603       Если (quant > 31)
605         Записывает в quant значение 31
607       Иначе
607         Если (quant < 1)
609           Записывает в quant значение 1
612     Записывает в mb->mQuant значение (uint8)quant
614     Вызывает mbIntra(mb, x, y, useACPredition, mb->mCbp, (uint8)quant)
617     Если (mBitstream.showBitsByteAligned(17) == 1 && mBitstream.validStuffingBits())
619       Объявляет — VIDError err = mBitstreamParser.videoPacketHeader();
620       Если (err != VID_OK)
622         Возвращает err
625       Вызывает M4CHECK(mBitstreamParser.mResyncMacroblockNumber == y * mMBWidth + x + 1)
640 Вызывает mBitstream.nextStartCode()
641 Возвращает VID_OK
```

<a id="sym-1161478"></a>

## vdecmpeg4::M4Decoder::pFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 653 · function

```
VIDError vdecmpeg4::M4Decoder::pFrame(bool gmc)
```

AST · строки 653–790

```
655 Записывает в mCurrent->mImageInfo.mFrameType значение gmc ? VID_IMAGEINFO_FRAMETYPE_S : VID_IMAGEINFO_FRAMETYPE_P
658 Вызывает mMotVecMgr->init()
661 Вызывает mXCommand.XCreatePadding(&mReference[0]->mImage)
663 Объявляет — uint8 quant = (uint8)mBitstreamParser.mHeaderInfo.mQuant;
664 Объявляет — M4_MB* mb = mIPMacroblocks;
665 Цикл — for(int32 mby=0; mby<mMBHeight; ++mby)
667   Цикл — for(int32 mbx=0; mbx<mMBWidth; ++mbx, ++mb)
669     Записывает в mb->mFlags значение 0
673     Если (mBitstream.getBit())
676       Если (!gmc)
678         Записывает в mb->mMode значение M4_MBMODE_NOT_CODED_PVOP
679         Записывает в mb->mModeIntra значение 0
681         Вызывает M4MotionVectorClear(mb)
682         Вызывает mXCommand.XCopyMB(mbx, mby)
684       Иначе
686         Возвращает VID_ERROR_DECODE_GMC_NOT_ENABLED
689     Иначе
691       Объявляет — int32 mbcbpc = mBitstreamParser.getCbpCInter();
692       Записывает в mb->mMode значение (uint8)(mbcbpc & 7)
693       Записывает в mb->mModeIntra значение mIntraMacroBlocks[mb->mMode]
694       Вызывает M4CHECKF(mb->mMode != M4_MBMODE_STUFFING, TEXT("*** M4Decoder::pFrame: STUFFING currently not supported!\n"))
695       Если (mb->mMode == M4_MBMODE_STUFFING)
697         Вызывает VIDPrintf("M4Decoder::pFrame(): Stuffing not supported!\n")
698         Возвращает VID_ERROR_DECODE_STUFFING_NOT_SUPPORTED
701       Объявляет — uint32 cbpc = (uint32)(mbcbpc >> 4);
704       Если (mb->mModeIntra)
706         Объявляет — bool useACPredition = !!mBitstream.getBit();
709         Объявляет — uint32 cbpy = mBitstreamParser.getCbpy(true);
710         Записывает в mb->mCbp значение (uint8)((cbpy << 2) | cbpc)
712         Если (mb->mMode == M4_MBMODE_INTRA_Q)
714           Обновляет quant операцией += с (int8)mDequantTable[mBitstream.getBits(2)]
715           Если (quant > 31)
717             Записывает в quant значение 31
719           Иначе
719             Если (quant < 1)
721               Записывает в quant значение 1
724         Записывает в mb->mQuant значение quant
726         Вызывает mbIntra(mb, mbx, mby, useACPredition, mb->mCbp , quant)
728       Иначе
731         Объявляет — uint32 mcsel = gmc && ( mb->mMode == M4_MBMODE_INTER || mb->mMode == M4_MBMODE_INTER_Q ) ? mBitstream.getBit() : 0;
733         Объявляет — uint32 cbpy = mBitstreamParser.getCbpy(false);
734         Записывает в mb->mCbp значение (uint8)((cbpy << 2) | cbpc)
737         Если (mb->mMode == M4_MBMODE_INTER_Q)
739           Обновляет quant операцией += с (int8)mDequantTable[mBitstream.getBits(2)]
740           Если (quant > 31)
742             Записывает в quant значение 31
744           Иначе
744             Если (quant < 1)
746               Записывает в quant значение 1
749         Записывает в mb->mQuant значение quant
751         Если (!mcsel || mb->mMode == M4_MBMODE_INTER4V /* new: this overwrites mcsel */)
753           Вызывает mMotVecMgr->readMvForward(mb)
754           Вызывает mMotVecMgr->predictAddForward(mb, mbx, mby)
755           Вызывает mbInter(mb, mbx, mby, mb->mCbp, MV_PREDICTION_P_FORWARD, 0)
757         Иначе
759           Возвращает VID_ERROR_DECODE_GMC_NOT_ENABLED
765     Если (mBitstream.showBitsByteAligned(16 + mBitstreamParser.mFcodeForward) == 1 && mBitstream.validStuffingBits())
767       Объявляет — VIDError err = mBitstreamParser.videoPacketHeader();
768       Если (err != VID_OK)
770         Возвращает err
773       Вызывает M4CHECK(mBitstreamParser.mResyncMacroblockNumber == mby * mMBWidth + mbx + 1)
788 Вызывает mBitstream.nextStartCode()
789 Возвращает VID_OK
```

<a id="sym-1161479"></a>

## vdecmpeg4::M4Decoder::bFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 799 · function

```
VIDError vdecmpeg4::M4Decoder::bFrame()
```

AST с фрагментами · строки 799–988

```
801 Записывает в mCurrent->mImageInfo.mFrameType значение VID_IMAGEINFO_FRAMETYPE_B
804 Вызывает mMotVecMgr->init()
809 Вызывает mXCommand.XCreatePadding(&mReference[0]->mImage)
811 Объявляет — bool hasMotionVec;
812 Объявляет — uint16 mbLastIdx = 0;
813 Объявляет — M4_MB* mbLast = mIPMacroblocks;
814 Объявляет — M4_MB* mb = mBMacroblocks;
815 Объявляет — uint8 quant = (uint8)mBitstreamParser.mHeaderInfo.mQuant;
817 Объявляет — int32 TRD = (int32)mBitstreamParser.mTimePP;
818 Объявляет — int32 TRB = (int32)mBitstreamParser.mTimeBP;
819 Объявляет — M4_VECTOR mMvForwardPred;
820 Объявляет — M4_VECTOR mMvBackwardPred;
822 Цикл — for(int32 mby=0; mby<mMBHeight; ++mby)
825   Записывает в mMvForwardPred значение mMvBackwardPred = M4MotionVectorMgr::MV_ZERO
827   Цикл — for(int32 mbx=0; mbx<mMBWidth; ++mbx, ++mb, ++mbLast, ++mbLastIdx)
829     Объявляет — M4_VECTOR deltaMv = M4MotionVectorMgr::MV_ZERO;
830     Записывает в mb->mMode значение M4_MBMODE_INTER
831     Записывает в mb->mModeIntra значение 0
834     Если (mbLast->mMode == M4_MBMODE_NOT_CODED_PVOP)
838       Записывает в mb->mFlags значение M4_MBFLAG_MVTYPE_FORWARD
839       Записывает в mb->mCbp значение 0
840       Записывает в mb->mQuant значение mbLast->mQuant
841       Вызывает M4MotionVectorClear(mb)
842       Вызывает mbInter(mb, mbx, mby, mb->mCbp, MV_PREDICTION_NONE, 1)
843       Переходит к следующей итерации — continue;
846     Если (mBitstream.getBit())
849       Записывает в hasMotionVec значение false
851       Записывает в mb->mFlags значение M4_MBFLAG_MVTYPE_DIRECT
852       Записывает в mb->mCbp значение 0
853       Записывает в deltaMv значение M4MotionVectorMgr::MV_ZERO
855     Иначе
857       Записывает в hasMotionVec значение true
860       Объявляет — uint8 modb1 = (uint8)mBitstream.getBit();
863       Записывает в mb->mFlags значение mBitstreamParser.getMBType() | M4_MBFLAG_HAS_MOTION_VECTOR
865       Записывает в mb->mCbp значение (uint8)(modb1 ? 0 : mBitstream.getBits(6))
867       Если ( ((mb->mFlags & M4_MBFLAG_MVTYPE_MASK) != M4_MBFLAG_MVTYPE_DIRECT) && !modb1 )
869         Обновляет quant операцией += с (int8)mBitstreamParser.getQuantiserChange()
870         Если (quant > 31)
872           Записывает в quant значение 31
874         Иначе
874           Если (quant < 1)
876             Записывает в quant значение 1
882     Записывает в mb->mQuant значение quant
886     Выбор ветви — switch(mb->mFlags & M4_MBFLAG_MVTYPE_MASK)
888       Ветка M4_MBFLAG_MVTYPE_DIRECT
890         Если (hasMotionVec)
892           Вызывает mMotVecMgr->readMv(deltaMv, 1)
893           Вызывает mMotVecMgr->addMv(deltaMv, 1, deltaMv, M4MotionVectorMgr::MV_ZERO)
897         Цикл — for(uint32 i = 0; i < 4; i++)
899           Записывает в mb->mFMv[i].x значение TRB * mbLast->mFMv[i].x / TRD + deltaMv.x
900           Записывает в mb->mFMv[i].y значение TRB * mbLast->mFMv[i].y / TRD + deltaMv.y
902           Записывает в mb->mBMv[i].x значение deltaMv.x == 0 ? (TRB - TRD) * mbLast->mFMv[i].x / TRD : mb->mFMv[i].x - mbLast->mFMv[i].x
906           Записывает в mb->mBMv[i].y значение deltaMv.y == 0 ? (TRB - TRD) * mbLast->mFMv[i].y / TRD : mb->mFMv[i].y - mbLast->mFMv[i].y
911         Записывает в mb->mMode значение M4_MBMODE_INTER4V
912         Записывает в mb->mModeIntra значение 0
914         Вызывает mbInterpolate(1, 0, mb, mbx, mby, mb->mCbp, mbLastIdx)
915         Выходит из ближайшего цикла или switch — break;
918       Ветка M4_MBFLAG_MVTYPE_INTERPOLATE
920         Вызывает mMotVecMgr->readMv(mb->mFMv[0], mBitstreamParser.mFcodeForward)
921         Вызывает mMotVecMgr->addMv(mb->mFMv[0], mBitstreamParser.mFcodeForward, mb->mFMv[0], mMvForwardPred)
922         Записывает в mMvForwardPred значение mb->mFMv[1] = mb->mFMv[2] = mb->mFMv[3] = mb->mFMv[0]
924         Вызывает mMotVecMgr->readMv(mb->mBMv[0], mBitstreamParser.mFcodeBackward)
925         Вызывает mMotVecMgr->addMv(mb->mBMv[0], mBitstreamParser.mFcodeBackward, mb->mBMv[0], mMvBackwardPred)
926         Записывает в mMvBackwardPred значение mb->mBMv[1] = mb->mBMv[2] = mb->mBMv[3] = mb->mBMv[0]
928         Вызывает mbInterpolate(1, 0, mb, mbx, mby, mb->mCbp)
929         Выходит из ближайшего цикла или switch — break;
932       Ветка M4_MBFLAG_MVTYPE_BACKWARD
934         Вызывает mMotVecMgr->readMv(mb->mFMv[0], mBitstreamParser.mFcodeBackward)
935         Вызывает mMotVecMgr->addMv(mb->mFMv[0], mBitstreamParser.mFcodeBackward, mb->mFMv[0], mMvBackwardPred)
936         Записывает в mMvBackwardPred значение mb->mFMv[1] = mb->mFMv[2] = mb->mFMv[3] = mb->mFMv[0]
938         Вызывает mbInter(mb, mbx, mby, mb->mCbp, MV_PREDICTION_B_BACKWARD, 0)
939         Выходит из ближайшего цикла или switch — break;
942       Ветка M4_MBFLAG_MVTYPE_FORWARD
944         Вызывает mMotVecMgr->readMv(mb->mFMv[0], mBitstreamParser.mFcodeForward)
946         Вызывает mMotVecMgr->addMv(mb->mFMv[0], mBitstreamParser.mFcodeForward, mb->mFMv[0], mMvForwardPred)
947         Записывает в mMvForwardPred значение mb->mFMv[1] = mb->mFMv[2] = mb->mFMv[3] = mb->mFMv[0]
949         Вызывает mbInter(mb, mbx, mby, mb->mCbp, MV_PREDICTION_B_FORWARD, 1)
950         Выходит из ближайшего цикла или switch — break;
953       Ветка default
955         Вызывает M4CHECK(false && "Invalid B-frame type\n")
956         Выходит из ближайшего цикла или switch — break;
959     Ветка препроцессора — #if 0
961       Объявляет — uint32 resyncMarkerLen = max(15 + mBitstreamParser.mFcodeForward + mBitstreamParser.mFcodeBackward, 17) + 1;
962       Если (mBitstream.showBitsByteAligned(resyncMarkerLen == 1 && mBitstream.validStuffingBits())
964         Объявляет — VIDError err = mBitstreamParser.videoPacketHeader();
965         Если (err != VID_OK)
967           Возвращает err
970         Вызывает M4CHECK(mBitstreamParser.mResyncMacroblockNumber == mby * mMBWidth + mbx + 1)
986 Вызывает mBitstream.nextStartCode()
987 Возвращает VID_OK
```

<a id="sym-1161480"></a>

## vdecmpeg4::M4Decoder::mbIntra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 1002 · function

```
void vdecmpeg4::M4Decoder::mbIntra(M4_MB * mb,int32 mbx,int32 mby,bool useACPredition,uint32 cbp,uint8 quant)
```

AST · строки 1002–1056

```
1004 Вызывает M4CHECK(mb->mMode == M4_MBMODE_INTRA || mb->mMode == M4_MBMODE_INTRA_Q)
1005 Вызывает M4CHECK(mb->mModeIntra)
1008 Объявляет — M4BitstreamCacheEntry& cacheEntry = mBitstreamCache.Alloc();
1010 Объявляет — int16* pDctBitstream = cacheEntry.mDctFromBitstream;
1011 Объявляет — uint16* iDcScaler = cacheEntry.mDcScaler;
1014 Вызывает M4MotionVectorClear(mb)
1016 Объявляет — int16 predictionValues[8];
1018 Объявляет — uint32 dctOffset = 0;
1019 Объявляет — uint32 cbpMask = 32;
1020 Цикл — for(uint32 i=0; i<6; ++i, dctOffset += 64, cbpMask >>=1)
1023   Записывает в iDcScaler[i] значение mBitstreamParser.getDCScaler(mb->mQuant, i < 4)
1025   Вызывает M4PredictionInit(mIPMacroblocks, mbx, mby, mMBWidth, i, mb->mQuant, iDcScaler[i], predictionValues)
1027   Если (!useACPredition)
1029     Записывает в mb->mACPredDirections[i] значение 0
1032   Объявляет — uint32 startCoeff = 0;
1033   Если (quant < mBitstreamParser.mIntraDCThreshold)
1035     Объявляет — int32 dcSize = mBitstreamParser.getDCSize(i < 4);
1036     Объявляет — int32 dcDif = dcSize ? mBitstreamParser.getDCDiff((uint32) dcSize) : 0;
1038     Если (dcSize > 8)
1040       Вызывает mBitstream.skip(1)
1043     Записывает в pDctBitstream[dctOffset] значение (int16)dcDif
1045     Записывает в startCoeff значение 1
1048   Если (cbp & cbpMask)
1050     Вызывает mBitstreamParser.decodeIntraBlock(pDctBitstream+dctOffset, mb->mACPredDirections[i], startCoeff)
1053   Вызывает M4PredictionAdd(mb, pDctBitstream+dctOffset, i, iDcScaler[i], predictionValues)
1055 Вызывает mXCommand.XUpdateIntraMB(mb, mbx, mby, &cacheEntry)
```

<a id="sym-1161481"></a>

## vdecmpeg4::M4Decoder::mbInter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 1072 · function

```
void vdecmpeg4::M4Decoder::mbInter(M4_MB * mb,int32 mbx,int32 mby,uint32 cbp,MV_PREDICTION mvPrediction,uint32 refImgNo)
```

AST · строки 1072–1096

```
1074 Вызывает M4CHECK(refImgNo < 2)
1075 Вызывает M4CHECK(mb->mMode == M4_MBMODE_INTER || mb->mMode == M4_MBMODE_INTER_Q || mb->mMode == M4_MBMODE_INTER4V )
1077 Объявляет — M4BitstreamCacheEntry* pCacheEntry = nullptr;
1080 Если (cbp)
1082   Записывает в pCacheEntry значение &mBitstreamCache.Alloc()
1083   Объявляет — int16* pDctBitstream = pCacheEntry->mDctFromBitstream;
1085   Цикл — for(uint32 i=0; i<6; ++i)
1088     Если (cbp & (1 << (5-i)))
1090       Объявляет — uint32 dctOffset = i<<6;
1091       Вызывает mBitstreamParser.decodeInterBlock(pDctBitstream+dctOffset)
1095 Вызывает mXCommand.XUpdateInterMB(mb, mbx, mby, pCacheEntry, mvPrediction, refImgNo)
```

<a id="sym-1161482"></a>

## vdecmpeg4::M4Decoder::mbInterpolate

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 1111 · function

```
void vdecmpeg4::M4Decoder::mbInterpolate(uint32 refImgForward,uint32 refImgBackward,M4_MB * mb,int32 mbx,int32 mby,uint32 cbp,uint16 mbLastIdx)
```

AST · строки 1111–1131

```
1113 Объявляет — M4BitstreamCacheEntry* pCacheEntry = nullptr;
1115 Если (cbp)
1117   Записывает в pCacheEntry значение &mBitstreamCache.Alloc()
1118   Объявляет — int16* pDctBitstream = pCacheEntry->mDctFromBitstream;
1120   Цикл — for(uint32 i=0; i<6; ++i)
1123     Если (cbp & (1 << (5-i)))
1125       Объявляет — uint32 dctOffset = i<<6;
1126       Вызывает mBitstreamParser.decodeInterBlock(pDctBitstream+dctOffset)
1130 Вызывает mXCommand.XInterpolateMB(mb, mbx, mby, pCacheEntry, refImgForward, refImgBackward, mbLastIdx)
```

<a id="sym-1161483"></a>

## vdecmpeg4::M4Decoder::SetVideoOutToBMP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.cpp, строка 1142 · function

```
void vdecmpeg4::M4Decoder::SetVideoOutToBMP(const char * pFileBaseName)
```

AST · строки 1142–1153

```
1144 Если (pFileBaseName)
1146   Вызывает strncpy(mBaseName, pFileBaseName, sizeof(mBaseName))
1147   Записывает в mBaseName[sizeof(mBaseName)-1] значение '\0'
1149 Иначе
1151   Записывает в mBaseName[0] значение '\0'
```

<a id="sym-1161484"></a>

## vdecmpeg4::M4Decoder::create

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 33 · prototype

```
M4Decoder * vdecmpeg4::M4Decoder::create(M4MemHandler & memHandler)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161464)

Комментарий исходника

```
! Static creation
```

<a id="sym-1161485"></a>

## vdecmpeg4::M4Decoder::destroy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 36 · prototype

```
void vdecmpeg4::M4Decoder::destroy(M4Decoder * & pDecoder,M4MemHandler & memHandler)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161465)

Комментарий исходника

```
! Static destruction
```

<a id="sym-1161486"></a>

## vdecmpeg4::M4Decoder::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 39 · prototype

```
VIDError vdecmpeg4::M4Decoder::init(const VIDDecoderSetup * setup)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161471)

Комментарий исходника

```
! Initialize decoder
```

<a id="sym-1161487"></a>

## vdecmpeg4::M4Decoder::initBuffers

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 42 · prototype

```
VIDError vdecmpeg4::M4Decoder::initBuffers(int16 width,int16 height)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161472)

Комментарий исходника

```
! Init decoder for indicated image res
```

<a id="sym-1161488"></a>

## vdecmpeg4::M4Decoder::StreamSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 48 · prototype

```
VIDError vdecmpeg4::M4Decoder::StreamSet(VIDStreamIO * pStream,VIDStreamEvents * pEvents)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161474)

Комментарий исходника

```
! Attach a new stream interface
```

<a id="sym-1161489"></a>

## vdecmpeg4::M4Decoder::StreamDecode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 51 · prototype

```
VIDError vdecmpeg4::M4Decoder::StreamDecode(float time,const VIDImage ** result)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161475)

Комментарий исходника

```
! Handle Stream
```

<a id="sym-1161490"></a>

## vdecmpeg4::M4Decoder::StreamEventsSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 58 · function

```
VIDError vdecmpeg4::M4Decoder::StreamEventsSet(VIDStreamEvents * pEvents)
```

AST · строки 58–62

```
60 Записывает в mpStreamEvents значение pEvents
61 Возвращает VID_OK
```

<a id="sym-1161491"></a>

## vdecmpeg4::M4Decoder::StreamSeekNotify

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 68 · prototype

```
VIDError vdecmpeg4::M4Decoder::StreamSeekNotify()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161476)

Комментарий исходника

```
! Do some reset stuff if seeking happens
```

<a id="sym-1161492"></a>

## vdecmpeg4::M4Decoder::M4Decoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 72 · prototype

```
vdecmpeg4::M4Decoder::M4Decoder(M4MemHandler & memHandler)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161467)

Комментарий исходника

```
! Default constructor
```

<a id="sym-1161493"></a>

## vdecmpeg4::M4Decoder::~M4Decoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 75 · prototype

```
vdecmpeg4::M4Decoder::~M4Decoder()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161468)

Комментарий исходника

```
! Destructor
```

<a id="sym-1161494"></a>

## vdecmpeg4::M4Decoder::iFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 78 · prototype

```
VIDError vdecmpeg4::M4Decoder::iFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161477)

Комментарий исходника

```
! Decode I-frame
```

<a id="sym-1161495"></a>

## vdecmpeg4::M4Decoder::pFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 81 · prototype

```
VIDError vdecmpeg4::M4Decoder::pFrame(bool gmc)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161478)

Комментарий исходника

```
! Decode p-frame
```

<a id="sym-1161496"></a>

## vdecmpeg4::M4Decoder::bFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 84 · prototype

```
VIDError vdecmpeg4::M4Decoder::bFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161479)

Комментарий исходника

```
! Decode B-frame
```

<a id="sym-1161497"></a>

## vdecmpeg4::M4Decoder::mbIntra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 87 · prototype

```
void vdecmpeg4::M4Decoder::mbIntra(M4_MB * mb,int32 x,int32 y,bool useACPredition,uint32 cbp,uint8 quant)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161480)

Комментарий исходника

```
! Decode INTRA macroblock
```

<a id="sym-1161498"></a>

## vdecmpeg4::M4Decoder::mbInter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 90 · prototype

```
void vdecmpeg4::M4Decoder::mbInter(M4_MB * mb,int32 x,int32 y,uint32 cbp,MV_PREDICTION mvPrediction,uint32 refImgNo)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161481)

Комментарий исходника

```
! Decode INTER macroblock
```

<a id="sym-1161499"></a>

## vdecmpeg4::M4Decoder::mbInterpolate

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 93 · prototype

```
void vdecmpeg4::M4Decoder::mbInterpolate(uint32 refImgForward,uint32 refImgBackward,M4_MB * mb,int32 mbx,int32 mby,uint32 cbp,uint16 mbLastIdx=0)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161482)

Комментарий исходника

```
! Decode INTER macroblock using interpolation for B frames
```

<a id="sym-1161500"></a>

## vdecmpeg4::M4Decoder::M4Decoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 96 · prototype

```
vdecmpeg4::M4Decoder::M4Decoder()
```

Комментарий исходника

```
! Block usage of default constructor
```

<a id="sym-1161501"></a>

## vdecmpeg4::M4Decoder::M4Decoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 99 · prototype

```
vdecmpeg4::M4Decoder::M4Decoder(const M4Decoder & pObj)
```

Комментарий исходника

```
! Copy-constructor is private to prevent usage!
```

<a id="sym-1161502"></a>

## vdecmpeg4::M4Decoder::freeStuff

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 102 · prototype

```
void vdecmpeg4::M4Decoder::freeStuff()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161470)

Комментарий исходника

```
! Helper to free resources
```

<a id="sym-1161503"></a>

## vdecmpeg4::M4Decoder::freeBuffers

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 105 · prototype

```
void vdecmpeg4::M4Decoder::freeBuffers()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161469)

Комментарий исходника

```
! Just release buffer stuff
```

<a id="sym-1161504"></a>

## vdecmpeg4::M4Decoder::AllocVidFrame

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 108 · prototype

```
M4Image * vdecmpeg4::M4Decoder::AllocVidFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161473)

Комментарий исходника

```
! Try to allocate a free frame buffer
```

<a id="sym-1161505"></a>

## vdecmpeg4::M4Decoder::operator =

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 111 · prototype

```
const M4Decoder & vdecmpeg4::M4Decoder::operator =(const M4Decoder & pObj)
```

Комментарий исходника

```
! Assignment operator is private to prevent usage!
```

<a id="sym-1161506"></a>

## vdecmpeg4::M4Decoder::operator new

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 158 · function

```
void * vdecmpeg4::M4Decoder::operator new(size_t sz,M4MemHandler & memSys)
```

Возвращает результат memSys.malloc с аргументами sz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает memSys.malloc(sz)
```

<a id="sym-1161507"></a>

## vdecmpeg4::M4Decoder::operator delete

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 162 · function

```
void vdecmpeg4::M4Decoder::operator delete(void * ptr)
```

AST · строки 162–165

```
164 Вызывает ((M4Decoder*)ptr)->mMemSys.free(ptr)
```

<a id="sym-1161508"></a>

## vdecmpeg4::M4Decoder::SetVideoOutToBMP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 178 · prototype

```
M4_MEMORY_HANDLER void vdecmpeg4::M4Decoder::SetVideoOutToBMP(const char * pFileBaseName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1161509"></a>

## vdecmpeg4::M4Decoder::VIDPrintf

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Decoder.h, строка 185 · prototype

```
void vdecmpeg4::M4Decoder::VIDPrintf(const char * pFormat,...)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161466)

<a id="sym-1161510"></a>

## vdecmpeg4::calcPixelOffset

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 22 · function

```
int32 vdecmpeg4::calcPixelOffset(int32 x,int32 y,int32 stride,int32 width,int32 height,bool isUV=false)
```

AST · строки 22–33

```
27 Объявляет — int32 result = y * stride + x;
32 Возвращает result
```

<a id="sym-1161511"></a>

## vdecmpeg4::VIDImage::Release

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 59 · function

```
void vdecmpeg4::VIDImage::Release() const
```

AST · строки 59–63

```
61 Объявляет — M4Image *pImage = (M4Image*)_private;
62 Вызывает pImage->RefRemove()
```

<a id="sym-1161512"></a>

## vdecmpeg4::M4Image::create

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 80 · function

```
M4Image * vdecmpeg4::M4Image::create(M4Decoder * decoder,int16 width,int16 height,bool)
```

AST · строки 80–115

```
82 Объявляет — M4Image* img = new(decoder->mMemSys) M4Image;
83 Если (img == nullptr)
85   Возвращает nullptr
88 Вызывает M4CHECK(decoder)
89 Записывает в img->mDecoder значение decoder
92 Записывает в img->mRefCount значение 1
94 Записывает в img->mImage._private значение img
95 Записывает в img->mImage.width значение width
96 Записывает в img->mImage.height значение height
100 Записывает в img->mImage.texWidth значение ((width +15)&~15) + 2*EDGE_SIZE
101 Записывает в img->mImage.texHeight значение ((height+15)&~15) + 2*EDGE_SIZE
103 Объявляет — int32 memReq = img->mImage.texWidth*img->mImage.texHeight + ALIGNMENT_TRASH + 2*(((img->mImage.texWidth*img->mImage.texHeight)>>2) + ALIGNMENT_TRASH);
106 Записывает в img->mBaseMem значение (uint8*)img->mDecoder->mMemSys.malloc((uint32) memReq, 64)
107 Вызывает M4CHECK((uint64(img->mBaseMem)&0x3f) == 0)
108 Если (img->mBaseMem == nullptr)
110   Операция — delete img
111   Возвращает nullptr
113 Вызывает img->setup(img->mBaseMem, 0)
114 Возвращает img
```

<a id="sym-1161513"></a>

## vdecmpeg4::M4Image::destroy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 124 · function

```
void vdecmpeg4::M4Image::destroy(M4Image * & pImage,M4Decoder *)
```

AST · строки 124–131

```
126 Если (pImage)
128   Вызывает pImage->RefRemove()
129   Записывает в pImage значение nullptr
```

<a id="sym-1161514"></a>

## vdecmpeg4::M4Image::~M4Image

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 138 · function

```
vdecmpeg4::M4Image::~M4Image()
```

AST · строки 138–145

```
140 Если (mBaseMem)
142   Вызывает mDecoder->mMemSys.free(mBaseMem)
143   Записывает в mBaseMem значение nullptr
```

<a id="sym-1161515"></a>

## vdecmpeg4::M4Image::Black

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 152 · function

```
void vdecmpeg4::M4Image::Black()
```

AST · строки 152–160

```
154 Вызывает M4CHECK(mImage.texture.y && mImage.texture.u && mImage.texture.v)
155 Вызывает M4CHECK(mImage.texWidth > 0 && mImage.texHeight > 0)
157 Вызывает FMemory::Memset(mImage.texture.y, 16, (size_t)( (size_t)mImage.texWidth*(size_t)mImage.texHeight))
158 Вызывает FMemory::Memset(mImage.texture.u, 128, (size_t)(((size_t)mImage.texWidth*(size_t)mImage.texHeight)>>2))
159 Вызывает FMemory::Memset(mImage.texture.v, 128, (size_t)(((size_t)mImage.texWidth*(size_t)mImage.texHeight)>>2))
```

<a id="sym-1161516"></a>

## vdecmpeg4::M4Image::poolMemCb

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 171 · function

```
void vdecmpeg4::M4Image::poolMemCb(void * memPtr,uint32,uint32 poolFlags,void * userData)
```

AST · строки 171–175

```
173 Объявляет — M4Image* image = (M4Image *)userData;
174 Вызывает image->setup((uint8*)memPtr, poolFlags)
```

<a id="sym-1161517"></a>

## vdecmpeg4::M4Image::setup

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 184 · function

```
void vdecmpeg4::M4Image::setup(uint8 * ptr,uint32)
```

AST · строки 184–201

```
186 Записывает в mImage.texture.y значение ptr
187 Записывает в mImage.texture.u значение mImage.texture.y + mImage.texWidth*mImage.texHeight + ALIGNMENT_TRASH
188 Записывает в mImage.texture.v значение mImage.texture.u + ((mImage.texWidth*mImage.texHeight)>>2) + ALIGNMENT_TRASH
190 Вызывает M4CHECKF((((size_t)mImage.texture.y)&0x3f)==0, TEXT("mImage.texture.y not 64b aligned\n"))
191 Вызывает M4CHECKF((((size_t)mImage.texture.u)&0x3f)==0, TEXT("mImage.texture.u not 64b aligned\n"))
192 Вызывает M4CHECKF((((size_t)mImage.texture.v)&0x3f)==0, TEXT("mImage.texture.v not 64b aligned\n"))
195 Записывает в mImage.y значение mImage.texture.y + EDGE_SIZE * mImage.texWidth + EDGE_SIZE
196 Записывает в mImage.u значение mImage.texture.u + EDGE_SIZE2 * (mImage.texWidth>>1) + EDGE_SIZE2
197 Записывает в mImage.v значение mImage.texture.v + EDGE_SIZE2 * (mImage.texWidth>>1) + EDGE_SIZE2
200 Вызывает Black()
```

<a id="sym-1161518"></a>

## vdecmpeg4::M4Image::saveBMP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 216 · function

```
void vdecmpeg4::M4Image::saveBMP(const char * pBaseName,uint32 frameCounter)
```

AST · строки 216–275

```
218 Если (pBaseName == nullptr)
220   Вызывает M4CHECK(false && "No basename specified")
221   Завершает вызов без значения
224 Объявляет — int32 size = mImage.height * mImage.width * 3;
225 Объявляет — char* rgb = (char*)mDecoder->mMemSys.malloc((size_t) size);
226 Вызывает getRGB((uint8*)rgb, mImage.width)
229 Объявляет — char header[14]={ 'B', 'M', // short int type 0, 0, 0, 0, // int size: File size in bytes 0, 0, 0, 0, // short int reserved1, reserved2 14+40, 0, 0, 0 };
234 Вызывает SET_LE_32(header+2, size + 14 + 40)
236 Объявляет — char infoHeader[40];
237 Вызывает SET_LE_32(infoHeader, 40)
238 Вызывает SET_LE_32(infoHeader+4, mImage.width)
239 Вызывает SET_LE_32(infoHeader+8, mImage.height)
240 Вызывает SET_LE_16(infoHeader+12, 1)
241 Вызывает SET_LE_16(infoHeader+14, 24)
242 Вызывает SET_LE_32(infoHeader+16, 0)
243 Вызывает SET_LE_32(infoHeader+20, 0)
244 Вызывает SET_LE_32(infoHeader+24, 0)
245 Вызывает SET_LE_32(infoHeader+28, 0)
246 Вызывает SET_LE_32(infoHeader+32, 0)
247 Вызывает SET_LE_32(infoHeader+36, 0)
249 Объявляет — char fName[256+8];
250 Вызывает snprintf(fName, sizeof(fName), "%s\\decoded_%05d.bmp", pBaseName, frameCounter)
251 Объявляет — FILE* handle = fopen(fName, "wb");
252 Если (handle)
254   Вызывает printf("M4Image::saveBMP: Saving: '%s'...\n", fName)
255   Если (fwrite(header, 1, 14, handle) != 14)
257     Вызывает printf("M4Image::saveBMP: Write error on file: '%s'\n", fName)
259   Если (fwrite(infoHeader, 1, 40, hande) != 40)
261     Вызывает printf("M4Image::saveBMP: Write error on file: '%s'\n", fName)
263   Если (fwrite(rgb, 1, (size_t)size, handle) != size)
265     Вызывает printf("M4Image::saveBMP: Write error on file: '%s'\n", fName)
267   Вызывает fclose(handle)
269 Иначе
271   Вызывает printf("M4Image::saveBMP: Cannot open file: '%s'\n", fName)
274 Вызывает mDecoder->mMemSys.free(rgb)
```

<a id="sym-1161519"></a>

## vdecmpeg4::M4Image::getRGB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 287 · function

```
void vdecmpeg4::M4Image::getRGB(uint8 * dst,int32 dstStride)
```

AST · строки 287–360

```
290 Объявляет — int32 width = mImage.width;
291 Объявляет — int32 height = mImage.height;
293 Объявляет — int32 yStride = mImage.texWidth;
294 Объявляет — int32 uvStride = yStride/2;
296 Вызывает initImageSave()
298 Объявляет — const int32 dstDif = 2 * 3 * dstStride + 3 * width;
300 Обновляет dst операцией += с 3 * dstStride * (mImage.height-1)
301 Объявляет — uint8 *dst2 = dst - 3 * dstStride;
303 Цикл — for(int32 y=0; y<height/2; ++y)
305   Цикл — for(int32 x=0; x<width/2; ++x)
307     Объявляет — int32 b_u, g_uv, r_v, rgb_y;
308     Объявляет — int32 r, g, b;
311     Ветка препроцессора — #if 1
312       Объявляет — uint8 u = mImage.u[calcPixelOffset(x,y,uvStride,width,height,true)];
313       Объявляет — uint8 v = mImage.v[calcPixelOffset(x,y,uvStride,width,height,true)];
314       Ветка препроцессора — #else
315         Объявляет — uint8 u = 128;
316         Объявляет — uint8 v = 128;
318     Записывает в b_u значение mTabBU[u]
319     Записывает в g_uv значение mTabGU[u] + mTabGV[v]
320     Записывает в r_v значение mTabRV[v]
322     Записывает в rgb_y значение mTabRgbY[ mImage.y[calcPixelOffset(x*2,y*2,yStride,width,height)] ]
323     Записывает в b значение (rgb_y + b_u) >> SCALEBITS_OUT
324     Записывает в g значение (rgb_y - g_uv) >> SCALEBITS_OUT
325     Записывает в r значение (rgb_y + r_v) >> SCALEBITS_OUT
326     Записывает в dst[0] значение (uint8)M4MAX(0,M4MIN(255, b))
327     Записывает в dst[1] значение (uint8)M4MAX(0,M4MIN(255, g))
328     Записывает в dst[2] значение (uint8)M4MAX(0,M4MIN(255, r))
330     Записывает в rgb_y значение mTabRgbY[ mImage.y[calcPixelOffset(x*2+1,y*2,yStride,width,height)] ]
331     Записывает в b значение (rgb_y + b_u) >> SCALEBITS_OUT
332     Записывает в g значение (rgb_y - g_uv) >> SCALEBITS_OUT
333     Записывает в r значение (rgb_y + r_v) >> SCALEBITS_OUT
334     Записывает в dst[3] значение (uint8)M4MAX(0,M4MIN(255, b))
335     Записывает в dst[4] значение (uint8)M4MAX(0,M4MIN(255, g))
336     Записывает в dst[5] значение (uint8)M4MAX(0,M4MIN(255, r))
338     Записывает в rgb_y значение mTabRgbY[ mImage.y[calcPixelOffset(x*2,y*2+1,yStride,width,height)] ]
339     Записывает в b значение (rgb_y + b_u) >> SCALEBITS_OUT
340     Записывает в g значение (rgb_y - g_uv) >> SCALEBITS_OUT
341     Записывает в r значение (rgb_y + r_v) >> SCALEBITS_OUT
342     Записывает в dst2[0] значение (uint8)M4MAX(0,M4MIN(255, b))
343     Записывает в dst2[1] значение (uint8)M4MAX(0,M4MIN(255, g))
344     Записывает в dst2[2] значение (uint8)M4MAX(0,M4MIN(255, r))
346     Записывает в rgb_y значение mTabRgbY[ mImage.y[calcPixelOffset(x*2+1,y*2+1,yStride,width,height)] ]
347     Записывает в b значение (rgb_y + b_u) >> SCALEBITS_OUT
348     Записывает в g значение (rgb_y - g_uv) >> SCALEBITS_OUT
349     Записывает в r значение (rgb_y + r_v) >> SCALEBITS_OUT
350     Записывает в dst2[3] значение (uint8)M4MAX(0,M4MIN(255, b))
351     Записывает в dst2[4] значение (uint8)M4MAX(0,M4MIN(255, g))
352     Записывает в dst2[5] значение (uint8)M4MAX(0,M4MIN(255, r))
354     Обновляет dst операцией += с 6
355     Обновляет dst2 операцией += с 6
357   Обновляет dst операцией -= с dstDif
358   Обновляет dst2 операцией -= с dstDif
```

<a id="sym-1161520"></a>

## vdecmpeg4::M4Image::initImageSave

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 367 · function

```
void vdecmpeg4::M4Image::initImageSave()
```

AST · строки 367–381

```
369 Если (!mInitImageSave)
371   Записывает в mInitImageSave значение true
372   Цикл — for(uint32 i=0; i<256; ++i)
374     Записывает в mTabRgbY[i] значение (int32)(FIX_OUT(RGB_Y_OUT) * (i - Y_ADD_OUT))
375     Записывает в mTabBU[i] значение (int32)(FIX_OUT(B_U_OUT) * (i - U_ADD_OUT))
376     Записывает в mTabGU[i] значение (int32)(FIX_OUT(G_U_OUT) * (i - U_ADD_OUT))
377     Записывает в mTabGV[i] значение (int32)(FIX_OUT(G_V_OUT) * (i - V_ADD_OUT))
378     Записывает в mTabRV[i] значение (int32)(FIX_OUT(R_V_OUT) * (i - V_ADD_OUT))
```

<a id="sym-1161521"></a>

## vdecmpeg4::M4ImageCreatePadding

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.cpp, строка 392 · function

```
void vdecmpeg4::M4ImageCreatePadding(void * img)
```

AST · строки 392–500

```
394 Объявляет — const M4Image* that = (const M4Image*)img;
398 Объявляет — uint8* dst = that->mImage.texture.y;
399 Объявляет — uint8* src = that->mImage.y;
402 Цикл — for(uint16 i=0; i<EDGE_SIZE; ++i)
404   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE)
405   Вызывает FMemory::Memcpy(dst + EDGE_SIZE, src, (size_t)that->mImage.width)
406   Вызывает FMemory::Memset(dst + EDGE_SIZE + that->mImage.width, *(src + that->mImage.width - 1), EDGE_SIZE)
407   Обновляет dst операцией += с that->mImage.texWidth
411 Цикл — for(uint16 i=0; i<that->mImage.height; ++i)
413   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE)
414   Вызывает FMemory::Memset(dst + EDGE_SIZE + that->mImage.width, *(src + that->mImage.width - 1), EDGE_SIZE)
415   Обновляет dst операцией += с that->mImage.texWidth
416   Обновляет src операцией += с that->mImage.texWidth
420 Обновляет src операцией -= с that->mImage.texWidth
421 Цикл — for(uint16 i=0; i<EDGE_SIZE; ++i)
423   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE)
424   Вызывает FMemory::Memcpy(dst + EDGE_SIZE, src, (size_t)that->mImage.width)
425   Вызывает FMemory::Memset(dst + EDGE_SIZE + that->mImage.width, *(src + that->mImage.width - 1), EDGE_SIZE)
426   Обновляет dst операцией += с that->mImage.texWidth
434 Записывает в dst значение that->mImage.texture.u
435 Записывает в src значение that->mImage.u
436 Объявляет — int32 width2 = that->mImage.width/2;
437 Объявляет — int32 stride = that->mImage.texWidth/2;
439 Цикл — for(uint16 i=0; i<EDGE_SIZE2; ++i)
441   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE2)
442   Вызывает FMemory::Memcpy(dst + EDGE_SIZE2, src, (size_t)width2)
443   Вызывает FMemory::Memset(dst + EDGE_SIZE2 + width2, *(src + width2 - 1), EDGE_SIZE2)
444   Обновляет dst операцией += с stride
448 Цикл — for(uint16 i=0; i<(that->mImage.height/2); ++i)
450   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE2)
451   Вызывает FMemory::Memset(dst + EDGE_SIZE2 + width2, *(src + width2 - 1), EDGE_SIZE2)
452   Обновляет dst операцией += с stride
453   Обновляет src операцией += с stride
457 Обновляет src операцией -= с stride
458 Цикл — for(uint16 i=0; i<EDGE_SIZE2; ++i)
460   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE2)
461   Вызывает FMemory::Memcpy(dst + EDGE_SIZE2, src, (size_t)width2)
462   Вызывает FMemory::Memset(dst + EDGE_SIZE2 + width2, *(src + width2 - 1), EDGE_SIZE2)
463   Обновляет dst операцией += с stride
471 Записывает в dst значение that->mImage.texture.v
472 Записывает в src значение that->mImage.v
474 Цикл — for(uint16 i=0; i<EDGE_SIZE2; ++i)
476   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE2)
477   Вызывает FMemory::Memcpy(dst + EDGE_SIZE2, src, (size_t)width2)
478   Вызывает FMemory::Memset(dst + EDGE_SIZE2 + width2, *(src + width2 - 1), EDGE_SIZE2)
479   Обновляет dst операцией += с stride
483 Цикл — for(uint16 i=0; i<(that->mImage.height/2); ++i)
485   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE2)
486   Вызывает FMemory::Memset(dst + EDGE_SIZE2 + width2, *(src + width2 - 1), EDGE_SIZE2)
487   Обновляет dst операцией += с stride
488   Обновляет src операцией += с stride
492 Обновляет src операцией -= с stride
493 Цикл — for(uint16 i=0; i<EDGE_SIZE2; ++i)
495   Вызывает FMemory::Memset(dst, *src, EDGE_SIZE2)
496   Вызывает FMemory::Memcpy(dst + EDGE_SIZE2, src, (size_t)width2)
497   Вызывает FMemory::Memset(dst + EDGE_SIZE2 + width2, *(src + width2 - 1), EDGE_SIZE2)
498   Обновляет dst операцией += с stride
```

<a id="sym-1161522"></a>

## vdecmpeg4::M4Image::M4Image

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 32 · function

```
vdecmpeg4::M4Image::M4Image()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1161523"></a>

## vdecmpeg4::M4Image::create

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 42 · prototype

```
M4Image * vdecmpeg4::M4Image::create(M4Decoder * decoder,int16 width,int16 height,bool poolMem=true)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161512)

Комментарий исходника

```
! Construction and allocation of image helper
```

<a id="sym-1161524"></a>

## vdecmpeg4::M4Image::destroy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 45 · prototype

```
void vdecmpeg4::M4Image::destroy(M4Image * & pImage,M4Decoder * decoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161513)

Комментарий исходника

```
! Destruction
```

<a id="sym-1161525"></a>

## vdecmpeg4::M4Image::Black

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 48 · prototype

```
void vdecmpeg4::M4Image::Black()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161515)

Комментарий исходника

```
! Clear buffer
```

<a id="sym-1161526"></a>

## vdecmpeg4::M4Image::RefAdd

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 51 · function

```
void vdecmpeg4::M4Image::RefAdd()
```

AST · строки 51–54

```
53 Операция — ++mRefCount
```

<a id="sym-1161527"></a>

## vdecmpeg4::M4Image::RefRemove

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 57 · function

```
void vdecmpeg4::M4Image::RefRemove()
```

AST · строки 57–67

```
59 Если (--mRefCount == 0)
63   Объявляет — M4Decoder* pDecoder = mDecoder;
64   Вызывает this->~M4Image()
65   Вызывает pDecoder->mMemSys.free(this)
```

<a id="sym-1161528"></a>

## vdecmpeg4::M4Image::RefGet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 70 · function

```
int32 vdecmpeg4::M4Image::RefGet() const
```

AST · строки 70–73

```
72 Возвращает mRefCount
```

<a id="sym-1161529"></a>

## vdecmpeg4::M4Image::getDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 76 · function

```
M4Decoder & vdecmpeg4::M4Image::getDecoder() const
```

Границы Ctags · строки 76–79

```
78 Возвращает *mDecoder
```

<a id="sym-1161530"></a>

## vdecmpeg4::M4Image::poolMemCb

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 82 · prototype

```
void vdecmpeg4::M4Image::poolMemCb(void * memPtr,uint32 size,uint32 poolFlags,void * userData)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161516)

Комментарий исходника

```
! Pool mem allocation callback
```

<a id="sym-1161531"></a>

## vdecmpeg4::M4Image::operator new

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 84 · function

```
void * vdecmpeg4::M4Image::operator new(size_t sz,M4MemHandler & memSys)
```

AST · строки 84–92

```
86 Объявляет — void* pAddr = memSys.malloc(sz, 16);
87 Если (pAddr)
89   Вызывает FMemory::Memzero(pAddr, sz)
91 Возвращает pAddr
```

<a id="sym-1161532"></a>

## vdecmpeg4::M4Image::operator delete

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 94 · function

```
void vdecmpeg4::M4Image::operator delete(void * ptr)
```

AST · строки 94–97

```
96 Вызывает ((M4Image*)ptr)->mDecoder->mMemSys.free(ptr)
```

<a id="sym-1161533"></a>

## vdecmpeg4::M4Image::~M4Image

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 111 · prototype

```
vdecmpeg4::M4Image::~M4Image()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161514)

Комментарий исходника

```
!	Destructor. Regular destruction happens from static method
```

<a id="sym-1161534"></a>

## vdecmpeg4::M4Image::setup

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 114 · prototype

```
void vdecmpeg4::M4Image::setup(uint8 * ptr,uint32 flags)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161517)

Комментарий исходника

```
! Perform memory ptr setup and initialization
```

<a id="sym-1161535"></a>

## vdecmpeg4::M4Image::M4Image

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 117 · prototype

```
vdecmpeg4::M4Image::M4Image(const M4Image & pObj)
```

Комментарий исходника

```
! Copy Constructor [not implemented]
```

<a id="sym-1161536"></a>

## vdecmpeg4::M4Image::operator =

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 120 · prototype

```
const M4Image & vdecmpeg4::M4Image::operator =(const M4Image & pObj)
```

Комментарий исходника

```
! Assignment operator [not implemented]
```

<a id="sym-1161537"></a>

## vdecmpeg4::M4Image::saveBMP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 131 · prototype

```
void vdecmpeg4::M4Image::saveBMP(const char * pBaseName,uint32 frameCounter)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161518)

Комментарий исходника

```
! Save image to file on host
```

<a id="sym-1161538"></a>

## vdecmpeg4::M4Image::getRGB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 135 · prototype

```
void vdecmpeg4::M4Image::getRGB(uint8 * dst,int32 dstStride)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161519)

Комментарий исходника

```
! get image as bgr
```

<a id="sym-1161539"></a>

## vdecmpeg4::M4Image::initImageSave

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 138 · prototype

```
void vdecmpeg4::M4Image::initImageSave()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161520)

Комментарий исходника

```
! init image save routines
```

<a id="sym-1161540"></a>

## vdecmpeg4::swapM4Image

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Image.h, строка 153 · function

```
void vdecmpeg4::swapM4Image(M4Image * & img1,M4Image * & img2)
```

AST · строки 153–158

```
155 Объявляет — M4Image* tmp = img1;
156 Записывает в img1 значение img2
157 Записывает в img2 значение tmp
```

<a id="sym-1161541"></a>

## vdecmpeg4::M4InvQuantType0Intra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4InvQuant.h, строка 9 · prototype

```
void vdecmpeg4::M4InvQuantType0Intra(int16 * output,const int16 * input,uint8 quantiserScale,uint16 DCScaler)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161564)

<a id="sym-1161542"></a>

## vdecmpeg4::M4InvQuantType0Inter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4InvQuant.h, строка 10 · prototype

```
void vdecmpeg4::M4InvQuantType0Inter(int16 * output,const int16 * input,uint8 quantiserScale)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161565)

<a id="sym-1161543"></a>

## vdecmpeg4::M4InvQuantType1Intra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4InvQuant.h, строка 11 · prototype

```
void vdecmpeg4::M4InvQuantType1Intra(int16 * output,const int16 * input,uint8 quantiserScale,uint16 DCScaler,const uint8 * dequantMtx)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161627)

<a id="sym-1161544"></a>

## vdecmpeg4::M4InvQuantType1Inter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4InvQuant.h, строка 12 · prototype

```
void vdecmpeg4::M4InvQuantType1Inter(int16 * output,const int16 * input,uint8 quantiserScale,const uint8 * dequantMtx)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161628)

<a id="sym-1161545"></a>

## vdecmpeg4::M4MemOpIntraMBAll

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 9 · prototype

```
void vdecmpeg4::M4MemOpIntraMBAll(void * mCurrent,int32 mbx,int32 mby,void * dct)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161563)

<a id="sym-1161546"></a>

## vdecmpeg4::M4MemOpInterMBCopyAll

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 10 · prototype

```
void vdecmpeg4::M4MemOpInterMBCopyAll(void * mCurrent,int32 x,int32 y,void * mReference)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161562)

<a id="sym-1161547"></a>

## vdecmpeg4::M4MemOpInterMBAdd

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 11 · prototype

```
void vdecmpeg4::M4MemOpInterMBAdd(void * mCurrent,int32 x,int32 y,void * dctData,uint32 cpb)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161566)

<a id="sym-1161548"></a>

## vdecmpeg4::M4MemHalfPelInterpolate

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 12 · prototype

```
void vdecmpeg4::M4MemHalfPelInterpolate(void * dst,void * src,int32 stride,int32 xpos,int32 ypos,void * mv,uint32 rounding,bool b4x4=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161578)

<a id="sym-1161549"></a>

## vdecmpeg4::M4MemOpInterpolateAll

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 13 · prototype

```
void vdecmpeg4::M4MemOpInterpolateAll(void * mCurrent,int32 mbx,int32 mby,void * mReference)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161581)

<a id="sym-1161550"></a>

## vdecmpeg4::MemOpOffsets::MemOpOffsets

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 19 · function

```
vdecmpeg4::MemOpOffsets::MemOpOffsets()
```

AST · строки 19–20

```
19 Инициализирует — : mCurrentPitch(0)
20 Пустое тело функции.
```

<a id="sym-1161551"></a>

## vdecmpeg4::MemOpOffsets::~MemOpOffsets

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 21 · prototype

```
vdecmpeg4::MemOpOffsets::~MemOpOffsets()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161552"></a>

## vdecmpeg4::MemOpOffsets::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps.h, строка 23 · prototype

```
void vdecmpeg4::MemOpOffsets::init(int32 pitch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1161553"></a>

## ADVANCE_POINTER

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 13 · function

```
T ADVANCE_POINTER(T pPointer,C numBytes)
```

AST · строки 13–16

```
15 Возвращает T(size_t(pPointer) + size_t(numBytes))
```

<a id="sym-1161554"></a>

## vdecmpeg4::CLIPinitializer::CLIPinitializer

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 33 · function

```
vdecmpeg4::CLIPinitializer::CLIPinitializer()
```

AST · строки 33–40

```
35 Записывает в iclp значение iclip + 512
36 Цикл — for(int32 i= -512; i<512; i++)
38   Записывает в iclp[i] значение IntCastChecked<int16>(i < -256 ? -256 : i > 255 ? 255 : i)
```

<a id="sym-1161555"></a>

## vdecmpeg4::clampToUINT8

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 46 · function

```
uint8 vdecmpeg4::clampToUINT8(int16 In)
```

AST · строки 46–49

```
48 Возвращает (uint8)(In < 0 ? 0 : In > 255 ? 255 : In)
```

<a id="sym-1161556"></a>

## vdecmpeg4::_memTrans8to8Y

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 52 · function

```
void vdecmpeg4::_memTrans8to8Y(uint8 * dst,const uint8 * src,int32 stride)
```

AST · строки 52–62

```
54 Объявляет — const uint64 * src64 = (const uint64 *)src;
55 Объявляет — uint64 * dst64 = (uint64 *)dst;
56 Цикл — for(uint32 i=8; i; --i)
58   Записывает в *dst64 значение *src64
59   Записывает в src64 значение ADVANCE_POINTER(src64, stride)
60   Записывает в dst64 значение ADVANCE_POINTER(dst64, stride)
```

<a id="sym-1161557"></a>

## vdecmpeg4::_memTrans8to8Yx4

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 64 · function

```
void vdecmpeg4::_memTrans8to8Yx4(uint8 * dst,const uint8 * src,int32 stride)
```

AST · строки 64–75

```
66 Объявляет — const uint64 * src64 = (const uint64 *)src;
67 Объявляет — uint64 * dst64 = (uint64 *)dst;
68 Цикл — for(uint32 i=16; i; --i)
70   Записывает в dst64[0] значение src64[0]
71   Записывает в dst64[1] значение src64[1]
72   Записывает в src64 значение ADVANCE_POINTER(src64, stride)
73   Записывает в dst64 значение ADVANCE_POINTER(dst64, stride)
```

<a id="sym-1161558"></a>

## vdecmpeg4::_memTrans16to8Y

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 78 · function

```
void vdecmpeg4::_memTrans16to8Y(uint8 * dst,const int16 * src,const int32 stride)
```

AST · строки 78–92

```
80 Цикл — for(uint32 i=8; i; --i)
82   Записывает в dst[0] значение clampToUINT8(*src++)
83   Записывает в dst[1] значение clampToUINT8(*src++)
84   Записывает в dst[2] значение clampToUINT8(*src++)
85   Записывает в dst[3] значение clampToUINT8(*src++)
86   Записывает в dst[4] значение clampToUINT8(*src++)
87   Записывает в dst[5] значение clampToUINT8(*src++)
88   Записывает в dst[6] значение clampToUINT8(*src++)
89   Записывает в dst[7] значение clampToUINT8(*src++)
90   Обновляет dst операцией += с stride
```

<a id="sym-1161559"></a>

## vdecmpeg4::_memTrans16to8Yx4

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 94 · function

```
void vdecmpeg4::_memTrans16to8Yx4(uint8 * dst,const int16 * src,const int32 stride)
```

AST · строки 94–142

```
96 Объявляет — const int16 *srcA = src;
97 Объявляет — const int16 *srcB = src + 64;
98 Цикл — for(uint32 i=8; i; --i)
100   Записывает в dst[ 0] значение clampToUINT8(*srcA++)
101   Записывает в dst[ 1] значение clampToUINT8(*srcA++)
102   Записывает в dst[ 2] значение clampToUINT8(*srcA++)
103   Записывает в dst[ 3] значение clampToUINT8(*srcA++)
104   Записывает в dst[ 4] значение clampToUINT8(*srcA++)
105   Записывает в dst[ 5] значение clampToUINT8(*srcA++)
106   Записывает в dst[ 6] значение clampToUINT8(*srcA++)
107   Записывает в dst[ 7] значение clampToUINT8(*srcA++)
109   Записывает в dst[ 8] значение clampToUINT8(*srcB++)
110   Записывает в dst[ 9] значение clampToUINT8(*srcB++)
111   Записывает в dst[10] значение clampToUINT8(*srcB++)
112   Записывает в dst[11] значение clampToUINT8(*srcB++)
113   Записывает в dst[12] значение clampToUINT8(*srcB++)
114   Записывает в dst[13] значение clampToUINT8(*srcB++)
115   Записывает в dst[14] значение clampToUINT8(*srcB++)
116   Записывает в dst[15] значение clampToUINT8(*srcB++)
117   Обновляет dst операцией += с stride
120 Записывает в srcA значение srcB + 64
121 Цикл — for(uint32 i=8; i; --i)
123   Записывает в dst[ 0] значение clampToUINT8(*srcB++)
124   Записывает в dst[ 1] значение clampToUINT8(*srcB++)
125   Записывает в dst[ 2] значение clampToUINT8(*srcB++)
126   Записывает в dst[ 3] значение clampToUINT8(*srcB++)
127   Записывает в dst[ 4] значение clampToUINT8(*srcB++)
128   Записывает в dst[ 5] значение clampToUINT8(*srcB++)
129   Записывает в dst[ 6] значение clampToUINT8(*srcB++)
130   Записывает в dst[ 7] значение clampToUINT8(*srcB++)
132   Записывает в dst[ 8] значение clampToUINT8(*srcA++)
133   Записывает в dst[ 9] значение clampToUINT8(*srcA++)
134   Записывает в dst[10] значение clampToUINT8(*srcA++)
135   Записывает в dst[11] значение clampToUINT8(*srcA++)
136   Записывает в dst[12] значение clampToUINT8(*srcA++)
137   Записывает в dst[13] значение clampToUINT8(*srcA++)
138   Записывает в dst[14] значение clampToUINT8(*srcA++)
139   Записывает в dst[15] значение clampToUINT8(*srcA++)
140   Обновляет dst операцией += с stride
```

<a id="sym-1161560"></a>

## vdecmpeg4::_memTrans16to8AddY

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 145 · function

```
void vdecmpeg4::_memTrans16to8AddY(uint8 * dst,const int16 * src,const int32 stride)
```

AST · строки 145–159

```
147 Цикл — for(uint32 i=8; i; --i)
149   Записывает в dst[0] значение clampToUINT8((int16)dst[0] + *src++)
150   Записывает в dst[1] значение clampToUINT8((int16)dst[1] + *src++)
151   Записывает в dst[2] значение clampToUINT8((int16)dst[2] + *src++)
152   Записывает в dst[3] значение clampToUINT8((int16)dst[3] + *src++)
153   Записывает в dst[4] значение clampToUINT8((int16)dst[4] + *src++)
154   Записывает в dst[5] значение clampToUINT8((int16)dst[5] + *src++)
155   Записывает в dst[6] значение clampToUINT8((int16)dst[6] + *src++)
156   Записывает в dst[7] значение clampToUINT8((int16)dst[7] + *src++)
157   Обновляет dst операцией += с stride
```

<a id="sym-1161561"></a>

## vdecmpeg4::_memTrans16to8AddYx4

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 162 · function

```
void vdecmpeg4::_memTrans16to8AddYx4(uint8 * dst,const int16 * src,const int32 stride)
```

AST · строки 162–210

```
164 Объявляет — const int16 *srcA = src;
165 Объявляет — const int16 *srcB = src + 64;
166 Цикл — for(uint32 i=8; i; --i)
168   Записывает в dst[ 0] значение clampToUINT8((int16)dst[ 0] + *srcA++)
169   Записывает в dst[ 1] значение clampToUINT8((int16)dst[ 1] + *srcA++)
170   Записывает в dst[ 2] значение clampToUINT8((int16)dst[ 2] + *srcA++)
171   Записывает в dst[ 3] значение clampToUINT8((int16)dst[ 3] + *srcA++)
172   Записывает в dst[ 4] значение clampToUINT8((int16)dst[ 4] + *srcA++)
173   Записывает в dst[ 5] значение clampToUINT8((int16)dst[ 5] + *srcA++)
174   Записывает в dst[ 6] значение clampToUINT8((int16)dst[ 6] + *srcA++)
175   Записывает в dst[ 7] значение clampToUINT8((int16)dst[ 7] + *srcA++)
177   Записывает в dst[ 8] значение clampToUINT8((int16)dst[ 8] + *srcB++)
178   Записывает в dst[ 9] значение clampToUINT8((int16)dst[ 9] + *srcB++)
179   Записывает в dst[10] значение clampToUINT8((int16)dst[10] + *srcB++)
180   Записывает в dst[11] значение clampToUINT8((int16)dst[11] + *srcB++)
181   Записывает в dst[12] значение clampToUINT8((int16)dst[12] + *srcB++)
182   Записывает в dst[13] значение clampToUINT8((int16)dst[13] + *srcB++)
183   Записывает в dst[14] значение clampToUINT8((int16)dst[14] + *srcB++)
184   Записывает в dst[15] значение clampToUINT8((int16)dst[15] + *srcB++)
185   Обновляет dst операцией += с stride
188 Записывает в srcA значение srcB + 64
189 Цикл — for(uint32 i=8; i; --i)
191   Записывает в dst[ 0] значение clampToUINT8((int16)dst[ 0] + *srcB++)
192   Записывает в dst[ 1] значение clampToUINT8((int16)dst[ 1] + *srcB++)
193   Записывает в dst[ 2] значение clampToUINT8((int16)dst[ 2] + *srcB++)
194   Записывает в dst[ 3] значение clampToUINT8((int16)dst[ 3] + *srcB++)
195   Записывает в dst[ 4] значение clampToUINT8((int16)dst[ 4] + *srcB++)
196   Записывает в dst[ 5] значение clampToUINT8((int16)dst[ 5] + *srcB++)
197   Записывает в dst[ 6] значение clampToUINT8((int16)dst[ 6] + *srcB++)
198   Записывает в dst[ 7] значение clampToUINT8((int16)dst[ 7] + *srcB++)
200   Записывает в dst[ 8] значение clampToUINT8((int16)dst[ 8] + *srcA++)
201   Записывает в dst[ 9] значение clampToUINT8((int16)dst[ 9] + *srcA++)
202   Записывает в dst[10] значение clampToUINT8((int16)dst[10] + *srcA++)
203   Записывает в dst[11] значение clampToUINT8((int16)dst[11] + *srcA++)
204   Записывает в dst[12] значение clampToUINT8((int16)dst[12] + *srcA++)
205   Записывает в dst[13] значение clampToUINT8((int16)dst[13] + *srcA++)
206   Записывает в dst[14] значение clampToUINT8((int16)dst[14] + *srcA++)
207   Записывает в dst[15] значение clampToUINT8((int16)dst[15] + *srcA++)
208   Обновляет dst операцией += с stride
```

<a id="sym-1161562"></a>

## vdecmpeg4::M4MemOpInterMBCopyAll

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 215 · function

```
void vdecmpeg4::M4MemOpInterMBCopyAll(void * _current,int32 mbx,int32 mby,void * _reference)
```

AST · строки 215–241

```
217 Объявляет — M4Image* current = (M4Image*)_current;
218 Объявляет — M4Image* reference = (M4Image*)_reference;
220 Объявляет — uint8* currentY = current->mImage.y;
221 Объявляет — uint8* referenceY = reference->mImage.y;
222 Объявляет — int32 edgedWidth = current->mImage.texWidth;
224 Объявляет — int32 stride = current->mImage.texWidth;
226 Операция — static_assert(M4_MEM_SHIFT_MB_TO_Y == M4_MEM_SHIFT_MB_TO_UV+1, "Constant mismatch");
227 Операция — static_assert(M4_MEM_OFFSET_LEFT_BLOCK == 8, "Constant mismatch");
228 Объявляет — int32 commonOffset = ( mbx + edgedWidth * mby) << 4;
229 Объявляет — int32 commonOffsetUV = ((mbx << 1) + edgedWidth * mby) << 2;
231 Ветка препроцессора — #if 1
232   Вызывает _memTrans8to8Yx4(currentY + commonOffset, referenceY + commonOffset, stride)
233   Ветка препроцессора — #else
234     Вызывает _memTrans8to8Y(currentY + commonOffset, referenceY + commonOffset, stride)
235     Вызывает _memTrans8to8Y(currentY + commonOffset + M4_MEM_OFFSET_LEFT_BLOCK, referenceY + commonOffset + M4_MEM_OFFSET_LEFT_BLOCK, stride)
236     Вызывает _memTrans8to8Y(currentY + commonOffset + (edgedWidth << 3), referenceY + commonOffset + (edgedWidth << 3), stride)
237     Вызывает _memTrans8to8Y(currentY + commonOffset + M4_MEM_OFFSET_LEFT_BLOCK + (edgedWidth << 3), referenceY + commonOffset + M4_MEM_OFFSET_LEFT_BLOCK + (edgedWidth << 3), stride)
239 Вызывает _memTrans8to8Y(current->mImage.u + commonOffsetUV, reference->mImage.u + commonOffsetUV, stride >> 1)
240 Вызывает _memTrans8to8Y(current->mImage.v + commonOffsetUV, reference->mImage.v + commonOffsetUV, stride >> 1)
```

<a id="sym-1161563"></a>

## vdecmpeg4::M4MemOpIntraMBAll

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 245 · function

```
void vdecmpeg4::M4MemOpIntraMBAll(void * _current,int32 mbx,int32 mby,void * _dct)
```

AST · строки 245–267

```
247 Объявляет — M4Image* current = (M4Image*)_current;
248 Объявляет — const int16* dct = (const int16*)_dct;
250 Объявляет — int32 stride = current->mImage.texWidth;
251 Объявляет — int32 stride2 = stride >> 1;
252 Объявляет — uint8* pY_Cur = current->mImage.y + (mby << 4) * stride + (mbx << M4_MEM_SHIFT_MB_TO_Y);
253 Объявляет — uint8* pU_Cur = current->mImage.u + (mby << 3) * stride2 + (mbx << M4_MEM_SHIFT_MB_TO_UV);
254 Объявляет — uint8* pV_Cur = current->mImage.v + (mby << 3) * stride2 + (mbx << M4_MEM_SHIFT_MB_TO_UV);
256 Ветка препроцессора — #if 1
257   Вызывает _memTrans16to8Yx4(pY_Cur, dct, stride)
258   Ветка препроцессора — #else
259     Объявляет — int32 next_block = stride << 3;
260     Вызывает _memTrans16to8Y(pY_Cur, &dct[0 * 64], stride)
261     Вызывает _memTrans16to8Y(pY_Cur + M4_MEM_OFFSET_LEFT_BLOCK, &dct[1 * 64], stride)
262     Вызывает _memTrans16to8Y(pY_Cur + next_block, &dct[2 * 64], stride)
263     Вызывает _memTrans16to8Y(pY_Cur + M4_MEM_OFFSET_LEFT_BLOCK + next_block, &dct[3 * 64], stride)
265 Вызывает _memTrans16to8Y(pU_Cur, &dct[4 * 64], stride2)
266 Вызывает _memTrans16to8Y(pV_Cur, &dct[5 * 64], stride2)
```

<a id="sym-1161564"></a>

## vdecmpeg4::M4InvQuantType0Intra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 271 · function

```
void vdecmpeg4::M4InvQuantType0Intra(int16 * data,const int16 * coeff,uint8 quant,uint16 dcscalar)
```

AST · строки 271–325

```
273 Ветка препроцессора — #if 0
274   Объявляет — const int32 quant_m_2 = quant << 1;
275   Объявляет — const int32 quant_add = quant & ~1;
277   Записывает в data[0] значение __ssat(coeff[0] * dcscalar, 12)
278   Цикл — for(uint32 i=63; i>0; --i)
280     Объявляет — int32 acLevel = coeff[i];
281     Если (acLevel == 0)
283       Записывает в data[i] значение 0
285     Иначе
287       Записывает в data[i] значение int16(__ssat(quant_m_2 * acLevel + (acLevel > 0 ? quant_add : -quant_add), 12))
290   Ветка препроцессора — #else
291     Объявляет — const int32 quant_m_2 = quant << 1;
292     Объявляет — const int32 quant_add = (quant & 1 ? quant : quant - 1);
294     Записывает в data[0] значение coeff[0] * dcscalar
296     Если (data[0] < -2048)
298       Записывает в data[0] значение -2048
300     Иначе
300       Если (data[0] > 2047)
302         Записывает в data[0] значение 2047
305     Цикл — for(uint32 i=1; i<64; ++i)
307       Объявляет — int32 acLevel = coeff[i];
309       Если (acLevel == 0)
311         Записывает в data[i] значение 0
313       Иначе
313         Если (acLevel < 0)
315           Записывает в acLevel значение quant_m_2 * -acLevel + quant_add
316           Записывает в data[i] значение (int16)(acLevel <= 2048 ? -acLevel : -2048)
318         Иначе
320           Записывает в acLevel значение quant_m_2 * acLevel + quant_add
321           Записывает в data[i] значение (int16)(acLevel <= 2047 ? acLevel : 2047)
```

<a id="sym-1161565"></a>

## vdecmpeg4::M4InvQuantType0Inter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 328 · function

```
void vdecmpeg4::M4InvQuantType0Inter(int16 * data,const int16 * coeff,const uint8 quant)
```

AST · строки 328–352

```
330 Объявляет — const uint16 quant_m_2 = (uint16)(quant << 1);
331 Объявляет — const uint16 quant_add = (quant & 1 ? quant : quant - 1);
333 Цикл — for(uint32 i=0; i<64; ++i)
335   Объявляет — int16 acLevel = coeff[i];
337   Если (acLevel == 0)
339     Записывает в data[i] значение 0
341   Иначе
341     Если (acLevel < 0)
343       Записывает в acLevel значение acLevel * quant_m_2 - quant_add
344       Записывает в data[i] значение (acLevel >= -2048 ? acLevel : -2048)
346     Иначе
348       Записывает в acLevel значение acLevel * quant_m_2 + quant_add
349       Записывает в data[i] значение (acLevel <= 2047 ? acLevel : 2047)
```

<a id="sym-1161566"></a>

## vdecmpeg4::M4MemOpInterMBAdd

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 356 · function

```
void vdecmpeg4::M4MemOpInterMBAdd(void * _current,int32 mbx,int32 mby,void * _dct,uint32 cbp)
```

AST · строки 356–382

```
358 Объявляет — M4Image* current = (M4Image*)_current;
359 Объявляет — const int16* dct = (const int16*)_dct;
361 Объявляет — int32 stride = current->mImage.texWidth;
362 Объявляет — int32 stride2 = stride / 2;
363 Объявляет — int32 next_block = stride * 8;
364 Объявляет — uint8* pY_Cur = current->mImage.y + (mby << 4) * stride + (mbx << M4_MEM_SHIFT_MB_TO_Y);
365 Объявляет — uint8* pU_Cur = current->mImage.u + (mby << 3) * stride2 + (mbx << M4_MEM_SHIFT_MB_TO_UV);
366 Объявляет — uint8* pV_Cur = current->mImage.v + (mby << 3) * stride2 + (mbx << M4_MEM_SHIFT_MB_TO_UV);
368 Если ((cbp & 60) == 60)
370   Вызывает _memTrans16to8AddYx4(pY_Cur, dct, stride)
372 Иначе
374   Если (cbp & 32)
374     Вызывает _memTrans16to8AddY(pY_Cur, &dct[0 * 64], stride)
375   Если (cbp & 16)
375     Вызывает _memTrans16to8AddY(pY_Cur + M4_MEM_OFFSET_LEFT_BLOCK, &dct[1 * 64], stride)
376   Если (cbp & 8)
376     Вызывает _memTrans16to8AddY(pY_Cur + next_block, &dct[2 * 64], stride)
377   Если (cbp & 4)
377     Вызывает _memTrans16to8AddY(pY_Cur + M4_MEM_OFFSET_LEFT_BLOCK + next_block, &dct[3 * 64], stride)
380 Если (cbp & 2)
380   Вызывает _memTrans16to8AddY(pU_Cur, &dct[4 * 64], stride2)
381 Если (cbp & 1)
381   Вызывает _memTrans16to8AddY(pV_Cur, &dct[5 * 64], stride2)
```

<a id="sym-1161567"></a>

## vdecmpeg4::M4idct

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 388 · function

```
void vdecmpeg4::M4idct(int16 * block)
```

AST · строки 388–519

```
390 Операция — #define W1 2841 /* 2048*sqrt(2)*cos(1*pi/16) */
391 Операция — #define W2 2676 /* 2048*sqrt(2)*cos(2*pi/16) */
392 Операция — #define W3 2408 /* 2048*sqrt(2)*cos(3*pi/16) */
393 Операция — #define W5 1609 /* 2048*sqrt(2)*cos(5*pi/16) */
394 Операция — #define W6 1108 /* 2048*sqrt(2)*cos(6*pi/16) */
395 Операция — #define W7 565 /* 2048*sqrt(2)*cos(7*pi/16) */
397 Объявляет — int16* blk;
398 Объявляет — int32 X0, X1, X2, X3, X4, X5, X6, X7;
399 Объявляет — int32 tmp0;
401 Цикл — for(int32 i=7; i>=0; --i) // idct rows
403   Записывает в blk значение block + (i << 3)
404   Записывает в X4 значение blk[1]
405   Записывает в X3 значение blk[2]
406   Записывает в X7 значение blk[3]
407   Записывает в X1 значение blk[4] << 11
408   Записывает в X6 значение blk[5]
409   Записывает в X2 значение blk[6]
410   Записывает в X5 значение blk[7]
412   Если (! (X1 | X2 | X3 | X4 | X5 | X6 | X7) )
414     Записывает в blk[0] значение blk[1] = blk[2] = blk[3] = blk[4] = blk[5] = blk[6] = blk[7] = (int16)(blk[0] << 3)
415     Переходит к следующей итерации — continue;
418   Записывает в X0 значение (blk[0] << 11) + 128
421   Записывает в tmp0 значение W7 * (X4 + X5)
422   Записывает в X4 значение tmp0 + (W1 - W7) * X4
423   Записывает в X5 значение tmp0 - (W1 + W7) * X5
425   Записывает в tmp0 значение W6 * (X3 + X2)
426   Записывает в X2 значение tmp0 - (W2 + W6) * X2
427   Записывает в X3 значение tmp0 + (W2 - W6) * X3
429   Записывает в tmp0 значение W3 * (X6 + X7)
430   Записывает в X6 значение tmp0 - (W3 - W5) * X6
431   Записывает в X7 значение tmp0 - (W3 + W5) * X7
435   Записывает в tmp0 значение X0 + X1
436   Обновляет X0 операцией -= с X1
438   Записывает в X1 значение X4 + X6
439   Обновляет X4 операцией -= с X6
440   Записывает в X6 значение X5 + X7
441   Обновляет X5 операцией -= с X7
444   Записывает в X7 значение tmp0 + X3
445   Обновляет tmp0 операцией -= с X3
446   Записывает в X3 значение X0 + X2
447   Обновляет X0 операцией -= с X2
448   Записывает в X2 значение (181 * (X4 + X5) + 128) >> 8
449   Записывает в X4 значение (181 * (X4 - X5) + 128) >> 8
452   Записывает в blk[0] значение (int16)((X7 + X1) >> 8)
453   Записывает в blk[1] значение (int16)((X3 + X2) >> 8)
454   Записывает в blk[2] значение (int16)((X0 + X4) >> 8)
455   Записывает в blk[3] значение (int16)((tmp0 + X6) >> 8)
456   Записывает в blk[4] значение (int16)((tmp0 - X6) >> 8)
457   Записывает в blk[5] значение (int16)((X0 - X4) >> 8)
458   Записывает в blk[6] значение (int16)((X3 - X2) >> 8)
459   Записывает в blk[7] значение (int16)((X7 - X1) >> 8)
462 Цикл — for(int32 i=7; i>=0; --i) // idct columns
464   Записывает в blk значение block + i
465   Записывает в X1 значение blk[8 * 4] << 8
466   Записывает в X2 значение blk[8 * 6]
467   Записывает в X3 значение blk[8 * 2]
468   Записывает в X4 значение blk[8 * 1]
469   Записывает в X5 значение blk[8 * 7]
470   Записывает в X6 значение blk[8 * 5]
471   Записывает в X7 значение blk[8 * 3]
473   Если (! (X1 | X2 | X3 | X4 | X5 | X6 | X7) )
475     Записывает в blk[8 * 0] значение blk[8 * 1] = blk[8 * 2] = blk[8 * 3] = blk[8 * 4] = blk[8 * 5] = blk[8 * 6] = blk[8 * 7] = iclp[(blk[8 * 0] + 32) >> 6]
477     Переходит к следующей итерации — continue;
480   Записывает в X0 значение (blk[8 * 0] << 8) + 8192
483   Записывает в tmp0 значение W7 * (X4 + X5) + 4
484   Записывает в X4 значение (tmp0 + (W1 - W7) * X4) >> 3
485   Записывает в X5 значение (tmp0 - (W1 + W7) * X5) >> 3
486   Записывает в tmp0 значение W3 * (X6 + X7) + 4
487   Записывает в X6 значение (tmp0 - (W3 - W5) * X6) >> 3
488   Записывает в X7 значение (tmp0 - (W3 + W5) * X7) >> 3
489   Записывает в tmp0 значение W6 * (X3 + X2) + 4
490   Записывает в X2 значение (tmp0 - (W2 + W6) * X2) >> 3
491   Записывает в X3 значение (tmp0 + (W2 - W6) * X3) >> 3
494   Записывает в tmp0 значение X0 + X1
495   Обновляет X0 операцией -= с X1
496   Записывает в X1 значение X4 + X6
497   Обновляет X4 операцией -= с X6
498   Записывает в X6 значение X5 + X7
499   Обновляет X5 операцией -= с X7
502   Записывает в X7 значение tmp0 + X3
503   Обновляет tmp0 операцией -= с X3
504   Записывает в X3 значение X0 + X2
505   Обновляет X0 операцией -= с X2
506   Записывает в X2 значение (181 * (X4 + X5) + 128) >> 8
507   Записывает в X4 значение (181 * (X4 - X5) + 128) >> 8
510   Записывает в blk[8 * 0] значение iclp[(X7 + X1) >> 14]
511   Записывает в blk[8 * 1] значение iclp[(X3 + X2) >> 14]
512   Записывает в blk[8 * 2] значение iclp[(X0 + X4) >> 14]
513   Записывает в blk[8 * 3] значение iclp[(tmp0 + X6) >> 14]
514   Записывает в blk[8 * 4] значение iclp[(tmp0 - X6) >> 14]
515   Записывает в blk[8 * 5] значение iclp[(X0 - X4) >> 14]
516   Записывает в blk[8 * 6] значение iclp[(X3 - X2) >> 14]
517   Записывает в blk[8 * 7] значение iclp[(X7 - X1) >> 14]
```

<a id="sym-1161568"></a>

## vdecmpeg4::_mbBlendSrcDst8x8

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 523 · function

```
void vdecmpeg4::_mbBlendSrcDst8x8(uint8 * Dest,const uint8 * Src,int32 Stride)
```

AST · строки 523–540

```
525 Объявляет — const int32 blkSize = 8;
526 Цикл — for(int32 j=blkSize; j>0; --j)
528   Объявляет — const uint8* pS = Src;
529   Объявляет — uint8* pD = Dest;
531   Цикл — for(int32 i=blkSize; i>0; --i)
533     Объявляет — int32 tot = (*pS++ + *pD + 1) >> 1;
534     Записывает в *pD++ значение (uint8)tot
537   Обновляет Src операцией += с Stride
538   Обновляет Dest операцией += с Stride
```

<a id="sym-1161569"></a>

## vdecmpeg4::_mbBlendSrcDst16x16

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 542 · function

```
void vdecmpeg4::_mbBlendSrcDst16x16(uint8 * Dest,const uint8 * Src,int32 Stride)
```

AST · строки 542–559

```
544 Объявляет — const int32 blkSize = 16;
545 Цикл — for(int32 j=blkSize; j>0; --j)
547   Объявляет — const uint8* pS = Src;
548   Объявляет — uint8* pD = Dest;
550   Цикл — for(int32 i=blkSize; i>0; --i)
552     Объявляет — int32 tot = (*pS++ + *pD + 1) >> 1;
553     Записывает в *pD++ значение (uint8)tot
556   Обновляет Src операцией += с Stride
557   Обновляет Dest операцией += с Stride
```

<a id="sym-1161570"></a>

## vdecmpeg4::_mbCopy8x8

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 562 · function

```
void vdecmpeg4::_mbCopy8x8(uint8 * Dest,const uint8 * Src,int32 Stride)
```

Передаёт управление _memTrans8to8Y с аргументами Dest, Src, Stride. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает _memTrans8to8Y(Dest, Src, Stride)
```

<a id="sym-1161571"></a>

## vdecmpeg4::_mbCopy16x16

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 567 · function

```
void vdecmpeg4::_mbCopy16x16(uint8 * Dest,const uint8 * Src,int32 Stride)
```

Передаёт управление _memTrans8to8Yx4 с аргументами Dest, Src, Stride. Сам вызов записан как отдельная инструкция.

AST · строки 567–570

```
569 Вызывает _memTrans8to8Yx4(Dest, Src, Stride)
```

<a id="sym-1161572"></a>

## vdecmpeg4::_mbInterpolateHorizontal8x8

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 572 · function

```
void vdecmpeg4::_mbInterpolateHorizontal8x8(uint8 * Dest,const uint8 * Src,int32 Rounding,int32 Stride)
```

AST · строки 572–608

```
574 Ветка препроцессора — #if ENABLE_OPTIMIZATION
575   Объявляет — uint64 R = 0;
576   Цикл — for(uint32 v=8; v; --v)
581     Объявляет — uint64 A8 = *reinterpret_cast<const uint64*>(Src + 1);
582     Объявляет — uint64 B8 = (A8 << 8) | Src[0];
583     Цикл — for(uint32 u=8; u; --u)
585       Объявляет — int32 V = ((A8 & 255) + (B8 & 255) + Rounding) >> 1;
586       Записывает в R значение (R >> 8) | ((uint64)V << 56)
587       Обновляет A8 операцией >>= с 8
588       Обновляет B8 операцией >>= с 8
590     Записывает в *reinterpret_cast<uint64*>(Dest) значение R
591     Записывает в Src значение ADVANCE_POINTER(Src, Stride)
592     Записывает в Dest значение ADVANCE_POINTER(Dest, Stride)
595   Ветка препроцессора — #else
596     Объявляет — const int32 blkSize = 8;
597     Цикл — for(int32 v=0; v<blkSize; ++v)
599       Цикл — for(int32 u=0; u<blkSize; ++u)
601         Объявляет — int32 sum = (Src[u] + Src[u + 1] + Rounding) / 2;
602         Записывает в Dest[u] значение (uint8)sum
604       Обновляет Src операцией += с Stride
605       Обновляет Dest операцией += с Stride
```

<a id="sym-1161573"></a>

## vdecmpeg4::_mbInterpolateHorizontal16x16

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 610 · function

```
void vdecmpeg4::_mbInterpolateHorizontal16x16(uint8 * Dest,const uint8 * Src,int32 Rounding,int32 Stride)
```

AST · строки 610–653

```
612 Ветка препроцессора — #if ENABLE_OPTIMIZATION
613   Объявляет — uint64 R0 = 0;
614   Объявляет — uint64 R1 = 0;
615   Цикл — for(uint32 v=16; v; --v)
618     Объявляет — uint64 A8R = *reinterpret_cast<const uint64*>(Src + 1);
619     Объявляет — uint64 A8L = *reinterpret_cast<const uint64*>(Src + 9);
620     Объявляет — uint64 B8R = (A8R << 8) | Src[0];
621     Объявляет — uint64 B8L = (A8L << 8) | (A8R >> 56);
622     Цикл — for(uint32 u=8; u; --u)
624       Объявляет — int32 V0 = ((A8R & 255) + (B8R & 255) + Rounding) >> 1;
625       Объявляет — int32 V1 = ((A8L & 255) + (B8L & 255) + Rounding) >> 1;
626       Записывает в R0 значение (R0 >> 8) | ((uint64)V0 << 56)
627       Записывает в R1 значение (R1 >> 8) | ((uint64)V1 << 56)
628       Обновляет A8L операцией >>= с 8
629       Обновляет A8R операцией >>= с 8
630       Обновляет B8L операцией >>= с 8
631       Обновляет B8R операцией >>= с 8
633     Записывает в *reinterpret_cast<uint64*>(Dest ) значение R0
634     Записывает в *reinterpret_cast<uint64*>(Dest + 8) значение R1
635     Записывает в Src значение ADVANCE_POINTER(Src, Stride)
636     Записывает в Dest значение ADVANCE_POINTER(Dest, Stride)
639   Ветка препроцессора — #else
640     Объявляет — const int32 blkSize = 16;
641     Цикл — for(int32 v=0; v<blkSize; ++v)
643       Цикл — for(int32 u=0; u<blkSize; ++u)
645         Объявляет — int32 sum = (Src[u] + Src[u + 1] + Rounding) / 2;
646         Вызывает M4CHECK(sum <= 255)
647         Записывает в Dest[u] значение (uint8)sum
649       Обновляет Src операцией += с Stride
650       Обновляет Dest операцией += с Stride
```

<a id="sym-1161574"></a>

## vdecmpeg4::_mbInterpolateVertical8x8

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 655 · function

```
void vdecmpeg4::_mbInterpolateVertical8x8(uint8 * Dest,const uint8 * Src,int32 Rounding,int32 Stride)
```

AST · строки 655–692

```
657 Ветка препроцессора — #if ENABLE_OPTIMIZATION
659   Объявляет — uint64 R = 0;
660   Объявляет — uint64 A8 = *reinterpret_cast<const uint64*>(Src);
661   Цикл — for(uint32 v=8; v; --v)
663     Объявляет — uint64 NextRow = *reinterpret_cast<const uint64*>(Src + Stride);
664     Объявляет — uint64 B8 = NextRow;
665     Цикл — for(uint32 u=8; u; --u)
667       Объявляет — int32 V = ((A8 & 255) + (B8 & 255) + Rounding) >> 1;
668       Записывает в R значение (R >> 8) | ((uint64)V << 56)
669       Обновляет A8 операцией >>= с 8
670       Обновляет B8 операцией >>= с 8
672     Записывает в *reinterpret_cast<uint64*>(Dest) значение R
673     Записывает в A8 значение NextRow
674     Записывает в Src значение ADVANCE_POINTER(Src, Stride)
675     Записывает в Dest значение ADVANCE_POINTER(Dest, Stride)
678   Ветка препроцессора — #else
679     Объявляет — const int32 blkSize = 8;
680     Цикл — for(int32 v=0; v<blkSize; ++v)
682       Цикл — for(int32 u=0; u<blkSize; ++u)
684         Объявляет — int32 sum = (Src[u] + Src[u + Stride] + Rounding) / 2;
685         Вызывает M4CHECK(sum <= 255)
686         Записывает в Dest[u] значение (uint8)sum
688       Обновляет Src операцией += с Stride
689       Обновляет Dest операцией += с Stride
```

<a id="sym-1161575"></a>

## vdecmpeg4::_mbInterpolateVertical16x16

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 694 · function

```
void vdecmpeg4::_mbInterpolateVertical16x16(uint8 * Dest,const uint8 * Src,int32 Rounding,int32 Stride)
```

AST · строки 694–741

```
696 Ветка препроцессора — #if ENABLE_OPTIMIZATION
698   Объявляет — uint64 R0 = 0;
699   Объявляет — uint64 R1 = 0;
700   Объявляет — uint64 A8R = *reinterpret_cast<const uint64*>(Src);
701   Объявляет — uint64 A8L = *reinterpret_cast<const uint64*>(Src + 8);
702   Цикл — for(uint32 v=16; v; --v)
704     Объявляет — uint64 NextRowR = *reinterpret_cast<const uint64*>(Src + Stride);
705     Объявляет — uint64 NextRowL = *reinterpret_cast<const uint64*>(Src + Stride + 8);
706     Объявляет — uint64 B8R = NextRowR;
707     Объявляет — uint64 B8L = NextRowL;
708     Цикл — for(uint32 u=8; u; --u)
710       Объявляет — int32 V0 = ((A8R & 255) + (B8R & 255) + Rounding) >> 1;
711       Объявляет — int32 V1 = ((A8L & 255) + (B8L & 255) + Rounding) >> 1;
712       Записывает в R0 значение (R0 >> 8) | ((uint64)V0 << 56)
713       Записывает в R1 значение (R1 >> 8) | ((uint64)V1 << 56)
714       Обновляет A8L операцией >>= с 8
715       Обновляет A8R операцией >>= с 8
716       Обновляет B8L операцией >>= с 8
717       Обновляет B8R операцией >>= с 8
719     Записывает в *reinterpret_cast<uint64*>(Dest ) значение R0
720     Записывает в *reinterpret_cast<uint64*>(Dest + 8) значение R1
721     Записывает в A8R значение NextRowR
722     Записывает в A8L значение NextRowL
723     Записывает в Src значение ADVANCE_POINTER(Src, Stride)
724     Записывает в Dest значение ADVANCE_POINTER(Dest, Stride)
727   Ветка препроцессора — #else
728     Объявляет — const int32 blkSize = 16;
729     Цикл — for(int32 v=0; v<blkSize; ++v)
731       Цикл — for(int32 u=0; u<blkSize; ++u)
733         Объявляет — int32 sum = (Src[u] + Src[u + Stride] + Rounding) / 2;
734         Вызывает M4CHECK(sum <= 255)
735         Записывает в Dest[u] значение (uint8)sum
737       Обновляет Src операцией += с Stride
738       Обновляет Dest операцией += с Stride
```

<a id="sym-1161576"></a>

## vdecmpeg4::_mbInterpolateBoth8x8

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 743 · function

```
void vdecmpeg4::_mbInterpolateBoth8x8(uint8 * Dest,const uint8 * Src,int32 Rounding,int32 Stride)
```

AST · строки 743–787

```
745 Ветка препроцессора — #if ENABLE_OPTIMIZATION
747   Объявляет — uint64 R = 0;
748   Объявляет — uint64 R0C0 = *reinterpret_cast<const uint64*>(Src + 1);
749   Объявляет — uint64 R0C1 = (R0C0 << 8) | Src[0];
750   Записывает в Src значение ADVANCE_POINTER(Src, Stride)
751   Цикл — for(uint32 v=8; v; --v)
753     Объявляет — uint64 NextRow0 = *reinterpret_cast<const uint64*>(Src + 1);
754     Объявляет — uint64 NextRow1 = (NextRow0 << 8) | Src[0];
755     Объявляет — uint64 R1C0 = NextRow0;
756     Объявляет — uint64 R1C1 = NextRow1;
757     Цикл — for(uint32 u=8; u; --u)
759       Объявляет — int32 V = ((R0C0 & 255) + (R0C1 & 255) + (R1C0 & 255) + (R1C1 & 255) + Rounding) >> 2;
760       Записывает в R значение (R >> 8) | ((uint64)V << 56)
761       Обновляет R0C0 операцией >>= с 8
762       Обновляет R0C1 операцией >>= с 8
763       Обновляет R1C0 операцией >>= с 8
764       Обновляет R1C1 операцией >>= с 8
766     Записывает в *reinterpret_cast<uint64*>(Dest) значение R
767     Записывает в R0C0 значение NextRow0
768     Записывает в R0C1 значение NextRow1
769     Записывает в Src значение ADVANCE_POINTER(Src, Stride)
770     Записывает в Dest значение ADVANCE_POINTER(Dest, Stride)
773   Ветка препроцессора — #else
774     Объявляет — const int32 blkSize = 8;
775     Цикл — for(int32 v=0; v<blkSize; ++v)
777       Цикл — for(int32 u=0; u<blkSize; ++u)
779         Объявляет — int32 sum = (Src[u] + Src[u + 1] + Src[u + Stride] + Src[u + Stride + 1] + Rounding) / 4;
780         Вызывает M4CHECK(sum <= 255)
781         Записывает в Dest[u] значение (uint8)sum
783       Обновляет Src операцией += с Stride
784       Обновляет Dest операцией += с Stride
```

<a id="sym-1161577"></a>

## vdecmpeg4::_mbInterpolateBoth16x16

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 789 · function

```
void vdecmpeg4::_mbInterpolateBoth16x16(uint8 * Dest,const uint8 * Src,int32 Rounding,int32 Stride)
```

AST · строки 789–849

```
791 Ветка препроцессора — #if ENABLE_OPTIMIZATION
793   Объявляет — uint64 R0 = 0;
794   Объявляет — uint64 R1 = 0;
795   Объявляет — uint64 R0C1 = *reinterpret_cast<const uint64*>(Src + 1);
796   Объявляет — uint64 R0C2 = *reinterpret_cast<const uint64*>(Src + 9);
797   Объявляет — uint64 R0C1S = (R0C1 << 8) | Src[0];
798   Объявляет — uint64 R0C2S = (R0C2 << 8) | (R0C1 >> 56);
799   Записывает в Src значение ADVANCE_POINTER(Src, Stride)
800   Цикл — for(uint32 v=16; v; --v)
802     Объявляет — uint64 R1C1 = *reinterpret_cast<const uint64*>(Src + 1);
803     Объявляет — uint64 R1C2 = *reinterpret_cast<const uint64*>(Src + 9);
804     Объявляет — uint64 R1C1S = (R1C1 << 8) | Src[0];
805     Объявляет — uint64 R1C2S = (R1C2 << 8) | (R1C1 >> 56);
806     Объявляет — uint64 n0 = R1C1;
807     Объявляет — uint64 n1 = R1C2;
808     Объявляет — uint64 n2 = R1C1S;
809     Объявляет — uint64 n3 = R1C2S;
810     Цикл — for(uint32 u=8; u; --u)
812       Объявляет — int32 V0 = ((R0C1 & 255) + (R0C1S & 255) + (R1C1 & 255) + (R1C1S & 255) + Rounding) >> 2;
813       Объявляет — int32 V1 = ((R0C2 & 255) + (R0C2S & 255) + (R1C2 & 255) + (R1C2S & 255) + Rounding) >> 2;
814       Записывает в R0 значение (R0 >> 8) | ((uint64)V0 << 56)
815       Записывает в R1 значение (R1 >> 8) | ((uint64)V1 << 56)
816       Обновляет R0C1 операцией >>= с 8
817       Обновляет R0C2 операцией >>= с 8
818       Обновляет R0C1S операцией >>= с 8
819       Обновляет R0C2S операцией >>= с 8
820       Обновляет R1C1 операцией >>= с 8
821       Обновляет R1C2 операцией >>= с 8
822       Обновляет R1C1S операцией >>= с 8
823       Обновляет R1C2S операцией >>= с 8
825     Записывает в *reinterpret_cast<uint64*>(Dest ) значение R0
826     Записывает в *reinterpret_cast<uint64*>(Dest + 8) значение R1
827     Записывает в R0C1 значение n0
828     Записывает в R0C2 значение n1
829     Записывает в R0C1S значение n2
830     Записывает в R0C2S значение n3
831     Записывает в Src значение ADVANCE_POINTER(Src, Stride)
832     Записывает в Dest значение ADVANCE_POINTER(Dest, Stride)
835   Ветка препроцессора — #else
836     Объявляет — const int32 blkSize = 16;
837     Цикл — for(int32 v=0; v<blkSize; ++v)
839       Цикл — for(int32 u=0; u<blkSize; ++u)
841         Объявляет — int32 sum = (Src[u] + Src[u + 1] + Src[u + Stride] + Src[u + Stride + 1] + Rounding) / 4;
842         Вызывает M4CHECK(sum <= 255)
843         Записывает в Dest[u] значение (uint8)sum
845       Обновляет Src операцией += с Stride
846       Обновляет Dest операцией += с Stride
```

<a id="sym-1161578"></a>

## vdecmpeg4::M4MemHalfPelInterpolate

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 853 · function

```
void vdecmpeg4::M4MemHalfPelInterpolate(void * dst,void * src,int32 stride,int32 x,int32 y,void * mv,uint32 rounding,bool b4x4)
```

AST · строки 853–962

```
855 Вызывает M4CHECK(((size_t)dst & 3) == 0)
857 Объявляет — uint8* cur = (uint8*)dst;
858 Объявляет — const uint8* refn = (const uint8*)src;
859 Объявляет — const M4_VECTOR* delta = (const M4_VECTOR*)mv;
861 Объявляет — int32 ddx, ddy;
864 Выбор ветви — switch(((delta->x & 1) << 1) + (delta->y & 1))
866   Ветка 0
870     Записывает в ddx значение delta->x / 2
871     Записывает в ddy значение delta->y / 2
873     Обновляет refn операцией += с x + ddx + (y + ddy) * stride
874     Обновляет cur операцией += с x + y * stride
876     Если (b4x4)
878       Вызывает _mbCopy16x16(cur, refn, stride)
880     Иначе
882       Вызывает _mbCopy8x8(cur, refn, stride)
884     Выходит из ближайшего цикла или switch — break;
887   Ветка 1
893     Записывает в ddx значение delta->x / 2
894     Записывает в ddy значение (delta->y - 1) / 2
896     Обновляет refn операцией += с x + ddx + (y + ddy) * stride
897     Обновляет cur операцией += с x + y * stride
899     Объявляет — int32 r = 1 - rounding;
901     Если (b4x4)
903       Вызывает _mbInterpolateVertical16x16(cur, refn, r, stride)
905     Иначе
907       Вызывает _mbInterpolateVertical8x8(cur, refn, r, stride)
909     Выходит из ближайшего цикла или switch — break;
912   Ветка 2
918     Записывает в ddx значение (delta->x-1)/2
919     Записывает в ddy значение delta->y/2
921     Обновляет refn операцией += с x + ddx + (y + ddy) * stride
922     Обновляет cur операцией += с x + y * stride
924     Объявляет — int32 r = 1 - rounding;
926     Если (b4x4)
928       Вызывает _mbInterpolateHorizontal16x16(cur, refn, r, stride)
930     Иначе
932       Вызывает _mbInterpolateHorizontal8x8(cur, refn, r, stride)
934     Выходит из ближайшего цикла или switch — break;
937   Ветка default
943     Записывает в ddx значение (delta->x - 1) / 2
944     Записывает в ddy значение (delta->y - 1) / 2
946     Обновляет refn операцией += с x + ddx + (y + ddy) * stride
947     Обновляет cur операцией += с x + y * stride
949     Объявляет — int32 r = 2 - rounding;
951     Если (b4x4)
953       Вызывает _mbInterpolateBoth16x16(cur, refn, r, stride)
955     Иначе
957       Вызывает _mbInterpolateBoth8x8(cur, refn, r, stride)
959     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1161579"></a>

## vdecmpeg4::_interpolate8x8Simple

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 968 · function

```
void vdecmpeg4::_interpolate8x8Simple(uint8 * dst,const uint8 * src,const int32 x,const int32 y,const int32 stride)
```

AST · строки 968–974

```
970 Объявляет — int32 off = x + y * stride;
971 Обновляет src операцией += с off
972 Обновляет dst операцией += с off
973 Вызывает _mbBlendSrcDst8x8(dst, src, stride)
```

<a id="sym-1161580"></a>

## vdecmpeg4::_interpolate16x16Simple

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 976 · function

```
void vdecmpeg4::_interpolate16x16Simple(uint8 * dst,const uint8 * src,const int32 x,const int32 y,const int32 stride)
```

AST · строки 976–982

```
978 Объявляет — int32 off = x + y * stride;
979 Обновляет src операцией += с off
980 Обновляет dst операцией += с off
981 Вызывает _mbBlendSrcDst16x16(dst, src, stride)
```

<a id="sym-1161581"></a>

## vdecmpeg4::M4MemOpInterpolateAll

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MemOps_Generic.cpp, строка 985 · function

```
void vdecmpeg4::M4MemOpInterpolateAll(void * _current,int32 mbx,int32 mby,void * _reference)
```

AST · строки 985–1002

```
987 Объявляет — M4Image* current = (M4Image*)_current;
988 Объявляет — const M4Image* reference = (const M4Image*)_reference;
989 Объявляет — int32 stridex = current->mImage.texWidth;
990 Объявляет — int32 stride2x = stridex / 2;
991 Объявляет — int32 pmbx = mbx << 4;
992 Объявляет — int32 pmby = mby << 4;
993 Объявляет — int32 pmbx2 = mbx << 3;
994 Объявляет — int32 pmby2 = mby << 3;
997 Объявляет — uint8* curx = current->mImage.y;
998 Объявляет — uint8* refx = reference->mImage.y;
999 Вызывает _interpolate16x16Simple(curx, refx, pmbx, pmby, stridex)
1000 Вызывает _interpolate8x8Simple(current->mImage.u, reference->mImage.u, pmbx2, pmby2, stride2x)
1001 Вызывает _interpolate8x8Simple(current->mImage.v, reference->mImage.v, pmbx2, pmby2, stride2x)
```

<a id="sym-1161582"></a>

## vdecmpeg4::M4MemHandler::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Memory.h, строка 37 · function

```
void vdecmpeg4::M4MemHandler::init(VIDAllocator cbMem,VIDDeallocator cbFree)
```

AST · строки 37–41

```
39 Записывает в mAllocCB значение cbMem
40 Записывает в mFreeCB значение cbFree
```

<a id="sym-1161583"></a>

## vdecmpeg4::M4MemHandler::malloc

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Memory.h, строка 44 · function

```
void * vdecmpeg4::M4MemHandler::malloc(size_t size,size_t alignment=32)
```

AST · строки 44–49

```
46 Вызывает M4CHECK(mAllocCB)
47 Объявляет — void* ptr = (*mAllocCB)((uint32)size, (uint32)alignment);
48 Возвращает ptr
```

<a id="sym-1161584"></a>

## vdecmpeg4::M4MemHandler::free

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Memory.h, строка 52 · function

```
void vdecmpeg4::M4MemHandler::free(void * ptr)
```

AST · строки 52–59

```
54 Вызывает M4CHECK(mFreeCB)
55 Если (ptr)
57   Вызывает (*mFreeCB)(ptr)
```

<a id="sym-1161585"></a>

## vdecmpeg4::M4MotionVectorMgr::operator new

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 25 · function

```
void * vdecmpeg4::M4MotionVectorMgr::operator new(size_t sz,M4MemHandler & memSys)
```

Возвращает результат memSys.malloc с аргументами sz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает memSys.malloc(sz)
```

<a id="sym-1161586"></a>

## vdecmpeg4::M4MotionVectorMgr::operator delete

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 37 · function

```
void vdecmpeg4::M4MotionVectorMgr::operator delete(void * ptr)
```

AST · строки 37–40

```
39 Вызывает ((M4MotionVectorMgr*)ptr)->mDecoder->mMemSys.free(ptr)
```

<a id="sym-1161587"></a>

## vdecmpeg4::M4MotionVectorMgr::create

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 52 · function

```
M4MotionVectorMgr * vdecmpeg4::M4MotionVectorMgr::create(M4Decoder * pDecoder,M4MemHandler & memSys)
```

AST · строки 52–55

```
54 Возвращает new(memSys) M4MotionVectorMgr(pDecoder)
```

<a id="sym-1161588"></a>

## vdecmpeg4::M4MotionVectorMgr::destroy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 65 · function

```
void vdecmpeg4::M4MotionVectorMgr::destroy(M4MotionVectorMgr * & pMgr,M4MemHandler & memSys)
```

AST · строки 65–73

```
67 Если (pMgr)
69   Вызывает pMgr->~M4MotionVectorMgr()
70   Вызывает memSys.free(pMgr)
71   Записывает в pMgr значение nullptr
```

<a id="sym-1161589"></a>

## vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 82 · function

```
vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr(M4Decoder * decoder)
```

AST · строки 82–85

```
83 Инициализирует — : mDecoder(decoder)
84 Пустое тело функции.
```

<a id="sym-1161590"></a>

## vdecmpeg4::M4MotionVectorMgr::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 92 · function

```
void vdecmpeg4::M4MotionVectorMgr::init()
```

AST · строки 92–99

```
95 Объявляет — int32 scale_fac = 1<<(mDecoder->mBitstreamParser.mFcodeForward - 1);
96 Записывает в mMvClipHigh значение (32 * scale_fac) - 1
97 Записывает в mMvClipLow значение (-32 * scale_fac)
98 Записывает в mMvClipRange значение (64 * scale_fac)
```

<a id="sym-1161591"></a>

## vdecmpeg4::M4MotionVectorMgr::readMvForward

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 108 · function

```
void vdecmpeg4::M4MotionVectorMgr::readMvForward(M4_MB * mb)
```

AST · строки 108–130

```
110 Объявляет — uint16 fcode = mDecoder->mBitstreamParser.mFcodeForward;
112 Записывает в mb->mMvResidual значение 1
114 Если (mb->mMode != M4_MBMODE_INTER4V)
118   Вызывает readMv(mb->mFMv[0], fcode)
120 Иначе
123   Вызывает M4CHECK((mb->mFlags & M4_MBFLAG_FIELD_PREDICTION_BIT) == 0)
125   Вызывает readMv(mb->mFMv[0], fcode)
126   Вызывает readMv(mb->mFMv[1], fcode)
127   Вызывает readMv(mb->mFMv[2], fcode)
128   Вызывает readMv(mb->mFMv[3], fcode)
```

<a id="sym-1161592"></a>

## vdecmpeg4::M4MotionVectorMgr::predictAddForward

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 141 · function

```
void vdecmpeg4::M4MotionVectorMgr::predictAddForward(M4_MB * mb,int32 mbx,int32 mby)
```

AST · строки 141–171

```
144 Вызывает M4CHECK(mb->mMvResidual != 0)
147 Объявляет — M4_VECTOR prediction;
148 Вызывает _predictMv(prediction, mbx, mby, 0)
150 Если (mb->mMode != M4_MBMODE_INTER4V)
154   Вызывает addMvForward(mb->mFMv[0], mb->mFMv[0], prediction)
157   Записывает в mb->mFMv[3] значение mb->mFMv[2] = mb->mFMv[1] = mb->mFMv[0]
158   Завершает вызов без значения
164 Вызывает addMvForward(mb->mFMv[0], mb->mFMv[0], prediction)
165 Вызывает _predictMv(prediction, mbx, mby, 1)
166 Вызывает addMvForward(mb->mFMv[1], mb->mFMv[1], prediction)
167 Вызывает _predictMv(prediction, mbx, mby, 2)
168 Вызывает addMvForward(mb->mFMv[2], mb->mFMv[2], prediction)
169 Вызывает _predictMv(prediction, mbx, mby, 3)
170 Вызывает addMvForward(mb->mFMv[3], mb->mFMv[3], prediction)
```

<a id="sym-1161593"></a>

## vdecmpeg4::M4MotionVectorMgr::_predictMv

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.cpp, строка 183 · function

```
void vdecmpeg4::M4MotionVectorMgr::_predictMv(M4_VECTOR & res,int32 mbx,int32 mby,uint32 block)
```

AST · строки 183–272

```
185 Объявляет — int32 lx, ly, lz;
186 Объявляет — int32 tx, ty, tz;
187 Объявляет — int32 rx, ry, rz;
189 Выбор ветви — switch (block)
191   Ветка 0
193     Записывает в lx значение mbx-1
193     Записывает в ly значение mby
193     Записывает в lz значение 1
194     Записывает в tx значение mbx
194     Записывает в ty значение mby-1
194     Записывает в tz значение 2
195     Записывает в rx значение mbx+1
195     Записывает в ry значение mby-1
195     Записывает в rz значение 2
196     Выходит из ближайшего цикла или switch — break;
198   Ветка 1
200     Записывает в lx значение mbx
200     Записывает в ly значение mby
200     Записывает в lz значение 0
201     Записывает в tx значение mbx
201     Записывает в ty значение mby - 1
201     Записывает в tz значение 3
202     Записывает в rx значение mbx+1
202     Записывает в ry значение mby - 1
202     Записывает в rz значение 2
203     Выходит из ближайшего цикла или switch — break;
205   Ветка 2
207     Записывает в lx значение mbx-1
207     Записывает в ly значение mby
207     Записывает в lz значение 3
208     Записывает в tx значение mbx
208     Записывает в ty значение mby
208     Записывает в tz значение 0
209     Записывает в rx значение mbx
209     Записывает в ry значение mby
209     Записывает в rz значение 1
210     Выходит из ближайшего цикла или switch — break;
212   Ветка default
214     Записывает в lx значение mbx
214     Записывает в ly значение mby
214     Записывает в lz значение 2
215     Записывает в tx значение mbx
215     Записывает в ty значение mby
215     Записывает в tz значение 0
216     Записывает в rx значение mbx
216     Записывает в ry значение mby
216     Записывает в rz значение 1
217     Выходит из ближайшего цикла или switch — break;
221 Объявляет — int32 lpos = lx + ly * mDecoder->mMBWidth;
222 Объявляет — int32 rpos = rx + ry * mDecoder->mMBWidth;
223 Объявляет — int32 tpos = tx + ty * mDecoder->mMBWidth;
225 Объявляет — uint32 num = 0;
226 Объявляет — uint32 last = 0;
227 Объявляет — M4_VECTOR mv[3];
229 Если (lpos >= 0 && lx >= 0)
231   Операция — ++num
232   Записывает в last значение 0
233   Записывает в mv[0] значение mDecoder->mIPMacroblocks[lpos].mFMv[lz]
235 Иначе
237   Записывает в mv[0] значение MV_ZERO
240 Если (tpos >= 0)
242   Операция — ++num
243   Записывает в last значение 1
244   Записывает в mv[1] значение mDecoder->mIPMacroblocks[tpos].mFMv[tz]
246 Иначе
248   Записывает в mv[1] значение MV_ZERO
251 Если (rpos >= 0 && rx < (int32)mDecoder->mMBWidth)
253   Операция — ++num
254   Записывает в last значение 2
255   Записывает в mv[2] значение mDecoder->mIPMacroblocks[rpos].mFMv[rz]
257 Иначе
259   Записывает в mv[2] значение MV_ZERO
262 Если (num != 1)
265   Записывает в res.x значение M4MIN(M4MAX(mv[0].x, mv[1].x), M4MIN(M4MAX(mv[1].x, mv[2].x), M4MAX(mv[0].x, mv[2].x)))
266   Записывает в res.y значение M4MIN(M4MAX(mv[0].y, mv[1].y), M4MIN(M4MAX(mv[1].y, mv[2].y), M4MAX(mv[0].y, mv[2].y)))
268 Иначе
270   Записывает в res значение mv[last]
```

<a id="sym-1161594"></a>

## vdecmpeg4::M4MotionVectorMgr::create

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 17 · prototype

```
M4MotionVectorMgr * vdecmpeg4::M4MotionVectorMgr::create(M4Decoder * pDecoder,M4MemHandler & memSys)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161587)

Комментарий исходника

```
! Creation
```

<a id="sym-1161595"></a>

## vdecmpeg4::M4MotionVectorMgr::destroy

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 20 · prototype

```
void vdecmpeg4::M4MotionVectorMgr::destroy(M4MotionVectorMgr * & pMgr,M4MemHandler & memSys)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161588)

Комментарий исходника

```
! Destruction
```

<a id="sym-1161596"></a>

## vdecmpeg4::M4MotionVectorMgr::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 25 · prototype

```
void vdecmpeg4::M4MotionVectorMgr::init()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161590)

Комментарий исходника

```
!	Init members for current frame
```

<a id="sym-1161597"></a>

## vdecmpeg4::M4MotionVectorMgr::readMvForward

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 28 · prototype

```
void vdecmpeg4::M4MotionVectorMgr::readMvForward(M4_MB * mb)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161591)

Комментарий исходника

```
! Read the motion vector residual from the bitstream
```

<a id="sym-1161598"></a>

## vdecmpeg4::M4MotionVectorMgr::predictAddForward

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 31 · prototype

```
void vdecmpeg4::M4MotionVectorMgr::predictAddForward(M4_MB * mb,int32 mbx,int32 mby)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161592)

Комментарий исходника

```
! Add the residual to the prediction
```

<a id="sym-1161599"></a>

## vdecmpeg4::M4MotionVectorMgr::addMv

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 34 · function

```
void vdecmpeg4::M4MotionVectorMgr::addMv(M4_VECTOR & res,uint16 code,const M4_VECTOR & inputMv,const M4_VECTOR & predictor)
```

AST · строки 34–61

```
36 Объявляет — int32 scale_fac = 1 << (code - 1);
37 Объявляет — int32 high = (32 * scale_fac) - 1;
38 Объявляет — int32 low = (-32 * scale_fac);
39 Объявляет — int32 range = (64 * scale_fac);
41 Записывает в res.x значение predictor.x + inputMv.x
42 Записывает в res.y значение predictor.y + inputMv.y
44 Если (res.x < low)
46   Обновляет res.x операцией += с range
48 Иначе
48   Если (res.x > high)
50     Обновляет res.x операцией -= с range
53 Если (res.y < low)
55   Обновляет res.y операцией += с range
57 Иначе
57   Если (res.y > high)
59     Обновляет res.y операцией -= с range
```

<a id="sym-1161600"></a>

## vdecmpeg4::M4MotionVectorMgr::addMvForward

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 64 · function

```
void vdecmpeg4::M4MotionVectorMgr::addMvForward(M4_VECTOR & res,const M4_VECTOR & inputMv,const M4_VECTOR & predictor)
```

AST · строки 64–88

```
67 Записывает в res.x значение inputMv.x + predictor.x
68 Записывает в res.y значение inputMv.y + predictor.y
71 Если (res.x < mMvClipLow)
73   Обновляет res.x операцией += с mMvClipRange
75 Иначе
75   Если (res.x > mMvClipHigh)
77     Обновляет res.x операцией -= с mMvClipRange
80 Если (res.y < mMvClipLow)
82   Обновляет res.y операцией += с mMvClipRange
84 Иначе
84   Если (res.y > mMvClipHigh)
86     Обновляет res.y операцией -= с mMvClipRange
```

<a id="sym-1161601"></a>

## vdecmpeg4::M4MotionVectorMgr::readMv

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 91 · function

```
void vdecmpeg4::M4MotionVectorMgr::readMv(M4_VECTOR & res,uint16 code)
```

AST · строки 91–96

```
94 Записывает в res.x значение mDecoder->mBitstreamParser.getMv(code)
95 Записывает в res.y значение mDecoder->mBitstreamParser.getMv(code)
```

<a id="sym-1161602"></a>

## vdecmpeg4::M4MotionVectorMgr::operator new

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 101 · prototype

```
void * vdecmpeg4::M4MotionVectorMgr::operator new(size_t sz,M4MemHandler & memSys)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161585)

<a id="sym-1161603"></a>

## vdecmpeg4::M4MotionVectorMgr::operator delete

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 102 · prototype

```
void vdecmpeg4::M4MotionVectorMgr::operator delete(void * ptr)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161586)

<a id="sym-1161604"></a>

## vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 107 · prototype

```
vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr(M4Decoder * decoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161589)

Комментарий исходника

```
! Default constructor
```

<a id="sym-1161605"></a>

## vdecmpeg4::M4MotionVectorMgr::~M4MotionVectorMgr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 110 · prototype

```
vdecmpeg4::M4MotionVectorMgr::~M4MotionVectorMgr()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161606"></a>

## vdecmpeg4::M4MotionVectorMgr::_predictMv

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 113 · prototype

```
void vdecmpeg4::M4MotionVectorMgr::_predictMv(M4_VECTOR & res,int32 mbx,int32 mby,uint32 block)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161593)

Комментарий исходника

```
! motion vector prediction
```

<a id="sym-1161607"></a>

## vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 116 · prototype

```
vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr()
```

Комментарий исходника

```
! Default constructor
```

<a id="sym-1161608"></a>

## vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 119 · prototype

```
vdecmpeg4::M4MotionVectorMgr::M4MotionVectorMgr(const M4MotionVectorMgr & pObj)
```

Комментарий исходника

```
! Copy-constructor not implemented
```

<a id="sym-1161609"></a>

## vdecmpeg4::M4MotionVectorMgr::operator =

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 122 · prototype

```
const M4MotionVectorMgr & vdecmpeg4::M4MotionVectorMgr::operator =(const M4MotionVectorMgr & pObj)
```

Комментарий исходника

```
! Assignment operator not implemented
```

<a id="sym-1161610"></a>

## vdecmpeg4::M4MotionVectorClear

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4MotionVectorMgr.h, строка 136 · function

```
void vdecmpeg4::M4MotionVectorClear(M4_MB * mb)
```

AST · строки 136–140

```
138 Вызывает FMemory::Memzero(mb->mFMv, sizeof(M4_VECTOR)*4)
139 Записывает в mb->mMvResidual значение 0
```

<a id="sym-1161611"></a>

## vdecmpeg4::XDIV_DIV

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.cpp, строка 16 · function

```
int32 vdecmpeg4::XDIV_DIV(int32 a,int32 b)
```

AST · строки 16–39

```
18 Объявляет — float A = float(a);
19 Объявляет — float B = float(b);
20 Объявляет — float B2 = float(b >> 1);
21 Объявляет — float R;
22 Если (a > 0)
24   Записывает в R значение (A + B2) / B
26 Иначе
28   Записывает в R значение (A - B2) / B
30 Объявляет — int32 r = int32(R);
38 Возвращает r
```

<a id="sym-1161612"></a>

## vdecmpeg4::rescaleF32

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.cpp, строка 41 · function

```
int32 vdecmpeg4::rescaleF32(int32 predictQuant,int32 currentQuant,int32 coeff)
```

AST · строки 41–51

```
43 Если (coeff)
45   Возвращает XDIV_DIV(coeff * predictQuant, currentQuant)
47 Иначе
49   Возвращает 0
```

<a id="sym-1161613"></a>

## vdecmpeg4::M4PredictionInit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.cpp, строка 68 · function

```
void vdecmpeg4::M4PredictionInit(M4_MB * macroblocks,int32 mbx,int32 mby,int32 pMBWidth,uint32 block,uint8 currentQuant,uint16 iDcScaler,int16 * pPredictionOut)
```

AST · строки 68–238

```
70 Объявляет — int32 index = mbx + mby * pMBWidth;
72 Объявляет — int32 leftQuant = currentQuant;
73 Объявляет — int32 topQuant = currentQuant;
75 Объявляет — const int16* pLeft = defaultACDCValues;
76 Объявляет — const int16* pTop = defaultACDCValues;
77 Объявляет — const int16* pDiag = defaultACDCValues;
79 Объявляет — int16* left = nullptr;
80 Объявляет — int16* top = nullptr;
81 Объявляет — int16* diag = nullptr;
82 Объявляет — int16* current = nullptr;
85 Если (mbx && (macroblocks[index-1].mMode == M4_MBMODE_INTRA || macroblocks[index-1].mMode == M4_MBMODE_INTRA_Q))
87   Записывает в left значение macroblocks[index-1].mPredictedValues[0]
88   Записывает в leftQuant значение macroblocks[index-1].mQuant
92 Если (mby && (macroblocks[index-pMBWidth].mMode == M4_MBMODE_INTRA || macroblocks[index-pMBWidth].mMode == M4_MBMODE_INTRA_Q))
94   Записывает в top значение macroblocks[index - pMBWidth].mPredictedValues[0]
95   Записывает в topQuant значение macroblocks[index - pMBWidth].mQuant
99 Если (mbx && mby && (macroblocks[index-1-pMBWidth].mMode == M4_MBMODE_INTRA || macroblocks[index-1-pMBWidth].mMode == M4_MBMODE_INTRA_Q))
101   Записывает в diag значение macroblocks[index - 1 - pMBWidth].mPredictedValues[0]
104 Записывает в current значение macroblocks[index].mPredictedValues[0]
108 Выбор ветви — switch (block)
110   Ветка 0
112     Если (left)
114       Записывает в pLeft значение left + M4_MBPRED_SIZE
117     Если (top)
119       Записывает в pTop значение top + (M4_MBPRED_SIZE << 1)
122     Если (diag)
124       Записывает в pDiag значение diag + 3 * M4_MBPRED_SIZE
126     Выходит из ближайшего цикла или switch — break;
129   Ветка 1
131     Записывает в pLeft значение current
132     Записывает в leftQuant значение currentQuant
134     Если (top)
136       Записывает в pTop значение top + 3 * M4_MBPRED_SIZE
137       Записывает в pDiag значение top + (M4_MBPRED_SIZE << 1)
139     Выходит из ближайшего цикла или switch — break;
142   Ветка 2
144     Если (left)
146       Записывает в pLeft значение left + 3 * M4_MBPRED_SIZE
147       Записывает в pDiag значение left + M4_MBPRED_SIZE
149     Записывает в pTop значение current
150     Записывает в topQuant значение currentQuant
151     Выходит из ближайшего цикла или switch — break;
154   Ветка 3
156     Записывает в pLeft значение current + (M4_MBPRED_SIZE << 1)
157     Записывает в leftQuant значение currentQuant
158     Записывает в pTop значение current + M4_MBPRED_SIZE
159     Записывает в topQuant значение currentQuant
160     Записывает в pDiag значение current
161     Выходит из ближайшего цикла или switch — break;
164   Ветка 4
166     Если (left)
168       Записывает в pLeft значение left + (M4_MBPRED_SIZE << 2)
170     Если (top)
172       Записывает в pTop значение top + (M4_MBPRED_SIZE << 2)
174     Если (diag)
176       Записывает в pDiag значение diag + (M4_MBPRED_SIZE << 2)
178     Выходит из ближайшего цикла или switch — break;
181   Ветка 5
183     Если (left)
185       Записывает в pLeft значение left + 5 * M4_MBPRED_SIZE
187     Если (top)
189       Записывает в pTop значение top + 5 * M4_MBPRED_SIZE
191     Если (diag)
193       Записывает в pDiag значение diag + 5 * M4_MBPRED_SIZE
195     Выходит из ближайшего цикла или switch — break;
202 Объявляет — uint8* acPredDirection = &macroblocks[index].mACPredDirections[block];
204 Если (M4ABS(pLeft[0] - pDiag[0]) < M4ABS(pDiag[0] - pTop[0]))
209   Записывает в *acPredDirection значение 1
212   Записывает в pPredictionOut[0] значение M4DIVDIV(pTop[0], iDcScaler)
215   Цикл — for(uint32 i=1; i<8; ++i)
217     Записывает в pPredictionOut[i] значение (int16)rescaleF32(topQuant, currentQuant, pTop[i])
221 Иначе
226   Записывает в *acPredDirection значение 2
229   Записывает в pPredictionOut[0] значение M4DIVDIV(pLeft[0], iDcScaler)
232   Цикл — for(uint32 i=1; i<8; ++i)
234     Записывает в pPredictionOut[i] значение (int16)rescaleF32(leftQuant, currentQuant, pLeft[i + 7])
```

<a id="sym-1161614"></a>

## vdecmpeg4::M4PredictionAdd

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.cpp, строка 251 · function

```
void vdecmpeg4::M4PredictionAdd(M4_MB * mb,int16 * dctBlock,uint32 block,uint16 iDcScaler,const int16 * pPrediction)
```

AST · строки 251–292

```
253 Объявляет — int16* pCurrent = mb->mPredictedValues[block];
256 Обновляет dctBlock[0] операцией += с pPrediction[0]
257 Записывает в pCurrent[0] значение dctBlock[0] * iDcScaler
259 Объявляет — uint8 acPredDirection = mb->mACPredDirections[block];
260 Если (acPredDirection == 1)
263   Цикл — for(uint32 i=1; i<8; ++i)
265     Объявляет — int16 level = dctBlock[i] + pPrediction[i];
266     Записывает в dctBlock[i] значение level
267     Записывает в pCurrent[i] значение level
268     Записывает в pCurrent[i+7] значение dctBlock[i*8]
271 Иначе
271   Если (acPredDirection == 2)
274     Цикл — for(uint32 i=1; i<8; ++i)
276       Объявляет — int16 level = dctBlock[i*8] + pPrediction[i];
277       Записывает в dctBlock[i*8] значение level
278       Записывает в pCurrent[i+7] значение level
279       Записывает в pCurrent[i] значение dctBlock[i]
282   Иначе
286     Цикл — for(uint32 i=1; i<8; ++i)
288       Записывает в pCurrent[i] значение dctBlock[i]
289       Записывает в pCurrent[i+7] значение dctBlock[i*8]
```

<a id="sym-1161615"></a>

## vdecmpeg4::M4PredictionInit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.h, строка 15 · prototype

```
void vdecmpeg4::M4PredictionInit(M4_MB * macroblocks,int32 mbx,int32 mby,int32 pMBWidth,uint32 block,uint8 currentQuant,uint16 iDcScaler,int16 * output)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161613)

<a id="sym-1161616"></a>

## vdecmpeg4::M4PredictionAdd

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.h, строка 16 · prototype

```
void vdecmpeg4::M4PredictionAdd(M4_MB * mb,int16 * dctBlock,uint32 block,uint16 iDcScaler,const int16 * pPrediction)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161614)

<a id="sym-1161617"></a>

## vdecmpeg4::rescale

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Prediction.h, строка 18 · function

```
int32 vdecmpeg4::rescale(int32 predictQuant,int32 currentQuant,int32 coeff)
```

AST · строки 18–21

```
20 Возвращает coeff != 0 ? M4DIVDIV((coeff) * (predictQuant), (currentQuant)) : 0
```

<a id="sym-1161618"></a>

## vdecmpeg4::VIDCreateDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 20 · function

```
VIDError vdecmpeg4::VIDCreateDecoder(const VIDDecoderSetup * setup,VIDDecoder * pNewDecoder)
```

AST · строки 20–76

```
22 Вызывает M4CHECK(pNewDecoder)
23 Вызывает M4CHECK(setup)
24 Вызывает M4CHECK(setup->cbMemAlloc)
25 Вызывает M4CHECK(setup->cbMemFree)
27 Объявляет — M4MemHandler tmpHandler;
29 Объявляет — M4Decoder* decoder;
30 Объявляет — VIDError error = VID_OK;
31 Записывает в *pNewDecoder значение nullptr
33 Объявляет — int16 sw = setup->width;
34 Объявляет — int16 sh = setup->height;
37 Если (((sw & 0xf) != 0) || ((sh & 0xf) != 0))
39   Возвращает VID_ERROR_WIDTH_OR_HEIGHT_NOT_MULTIPLE_OF_16
41 Если ((sw>0 && sw<32) || (sh>0 && sh<32))
43   Возвращает VID_ERROR_WIDTH_OR_HEIGHT_LESS_THAN_32
45 Если (sw>1920 || sh>1088)
47   Возвращает VID_ERROR_INVALID_WIDTH_OR_HEIGHT
50 Вызывает tmpHandler.init(setup->cbMemAlloc, setup->cbMemFree)
52 Если ((decoder = M4Decoder::create(tmpHandler)) == nullptr)
54   Возвращает VID_ERROR_OUT_OF_MEMORY
56 Записывает в decoder->mCbPrintf значение setup->cbReport
59 Записывает в error значение decoder->init(setup)
60 Если (error == VID_OK)
64   Если (sw != 0 && sh != 0)
66     Записывает в error значение decoder->initBuffers(sw, sh)
68   Если (error == VID_OK)
70     Записывает в *pNewDecoder значение decoder
71     Возвращает VID_OK
74 Вызывает M4Decoder::destroy(decoder, tmpHandler)
75 Возвращает error
```

<a id="sym-1161619"></a>

## vdecmpeg4::VIDDestroyDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 85 · function

```
void vdecmpeg4::VIDDestroyDecoder(VIDDecoder dec)
```

AST · строки 85–92

```
87 Вызывает M4CHECK(dec)
88 Объявляет — M4Decoder* decoder = (M4Decoder*)dec;
90 Объявляет — M4MemHandler tmpHandler = decoder->mMemSys;
91 Вызывает M4Decoder::destroy(decoder, tmpHandler)
```

<a id="sym-1161620"></a>

## vdecmpeg4::VIDGetFrameInfo

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 102 · function

```
const VIDImageInfo * vdecmpeg4::VIDGetFrameInfo(const VIDImage * _pImage)
```

AST · строки 102–107

```
104 Вызывает M4CHECK(_pImage)
105 Объявляет — M4Image* pImage = (M4Image*)_pImage->_private;
106 Возвращает &pImage->mImageInfo
```

<a id="sym-1161621"></a>

## vdecmpeg4::VIDDebugVideoOutToBMP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 117 · function

```
void vdecmpeg4::VIDDebugVideoOutToBMP(VIDDecoder dec,const char * pBaseName)
```

AST · строки 117–127

```
119 Ветка препроцессора — #ifdef _M4_ENABLE_BMP_OUT
120   Вызывает M4CHECK(dec)
121   Объявляет — M4Decoder* decoder = (M4Decoder*)dec;
122   Вызывает decoder->SetVideoOutToBMP(pBaseName)
123   Ветка препроцессора — #else
124     Операция — (void)dec
125     Операция — (void)pBaseName
```

<a id="sym-1161622"></a>

## vdecmpeg4::VIDStreamSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 140 · function

```
VIDError vdecmpeg4::VIDStreamSet(VIDDecoder decoder,VIDStreamIO * pStream,VIDStreamEvents * pEvents)
```

AST · строки 140–145

```
142 Объявляет — M4Decoder* pDecoder = (M4Decoder*)decoder;
143 Вызывает M4CHECK(pDecoder)
144 Возвращает pDecoder->StreamSet(pStream, pEvents)
```

<a id="sym-1161623"></a>

## vdecmpeg4::VIDStreamDecode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 158 · function

```
VIDError vdecmpeg4::VIDStreamDecode(VIDDecoder decoder,float time,const VIDImage ** result)
```

AST · строки 158–163

```
160 Объявляет — M4Decoder* pDecoder = (M4Decoder*)decoder;
161 Вызывает M4CHECK(pDecoder)
162 Возвращает pDecoder->StreamDecode(time, result)
```

<a id="sym-1161624"></a>

## vdecmpeg4::VIDStreamEventsSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 175 · function

```
VIDError vdecmpeg4::VIDStreamEventsSet(VIDDecoder decoder,VIDStreamEvents * pEvents)
```

AST · строки 175–180

```
177 Объявляет — M4Decoder* pDecoder = (M4Decoder*)decoder;
178 Вызывает M4CHECK(pDecoder)
179 Возвращает pDecoder->StreamEventsSet(pEvents)
```

<a id="sym-1161625"></a>

## vdecmpeg4::VIDStreamSeekNotify

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4Vid.cpp, строка 191 · function

```
VIDError vdecmpeg4::VIDStreamSeekNotify(VIDDecoder decoder)
```

AST · строки 191–196

```
193 Объявляет — M4Decoder* pDecoder = (M4Decoder*)decoder;
194 Вызывает M4CHECK(pDecoder)
195 Возвращает pDecoder->StreamSeekNotify()
```

<a id="sym-1161626"></a>

## vdecmpeg4::M4VlcDecoder::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.cpp, строка 15 · function

```
void vdecmpeg4::M4VlcDecoder::init()
```

AST · строки 15–27

```
17 Записывает в mIntraCodeTab.mVlcCodeTab[0] значение mTabDCT3D3
18 Записывает в mIntraCodeTab.mVlcCodeTab[1] значение mTabDCT3D4
19 Записывает в mIntraCodeTab.mVlcCodeTab[2] значение mTabDCT3D5
21 Записывает в mInterCodeTab.mVlcCodeTab[0] значение mTabDCT3D0
22 Записывает в mInterCodeTab.mVlcCodeTab[1] значение mTabDCT3D1
23 Записывает в mInterCodeTab.mVlcCodeTab[2] значение mTabDCT3D2
25 Записывает в mInterCodeTab.mMaxLevel значение mIntraCodeTab.mMaxLevel = mMaxLevel
26 Записывает в mInterCodeTab.mMaxRun значение mIntraCodeTab.mMaxRun = mMaxRun
```

<a id="sym-1161627"></a>

## vdecmpeg4::M4InvQuantType1Intra

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.cpp, строка 31 · function

```
void vdecmpeg4::M4InvQuantType1Intra(int16 * output,const int16 * input,uint8 quantiserScale,uint16 DCScaler,const uint8 * dequantMtx)
```

AST · строки 31–62

```
33 Записывает в output[0] значение input[0] * DCScaler
34 Если (output[0] < -2048)
36   Записывает в output[0] значение -2048
38 Иначе
38   Если (output[0] > 2047)
40     Записывает в output[0] значение 2047
43 Цикл — for(uint32 i=1; i<64; ++i)
45   Если (input[i] == 0)
47     Записывает в output[i] значение 0
49   Иначе
49     Если (input[i] < 0)
51       Объявляет — int32 level = -input[i];
52       Записывает в level значение (level * dequantMtx[i] * quantiserScale) >> 3
53       Записывает в output[i] значение (level <= 2048 ? -(int16)level : -2048)
55     Иначе
57       Объявляет — int32 level = input[i];
58       Записывает в level значение (level * dequantMtx[i] * quantiserScale) >> 3
59       Записывает в output[i] значение (int16)(level <= 2047 ? level : 2047)
```

<a id="sym-1161628"></a>

## vdecmpeg4::M4InvQuantType1Inter

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.cpp, строка 64 · function

```
void vdecmpeg4::M4InvQuantType1Inter(int16 * output,const int16 * input,uint8 quantiserScale,const uint8 * dequantMtx)
```

AST · строки 64–95

```
66 Объявляет — uint32 sum = 0;
67 Объявляет — uint32 i;
68 Цикл — for(i = 0; i < 64; i++)
70   Если (input[i] == 0)
72     Записывает в output[i] значение 0
74   Иначе
74     Если (input[i] < 0)
76       Объявляет — int32 level = -input[i];
77       Записывает в level значение ((2 * level + 1) * dequantMtx[i] * quantiserScale) >> 4
78       Записывает в output[i] значение (int16)(level <= 2048 ? -level : -2048)
80     Иначе
82       Объявляет — int32 level = input[i];
83       Записывает в level значение ((2 * level + 1) * dequantMtx[i] * quantiserScale) >> 4
84       Записывает в output[i] значение (int16)(level <= 2047 ? level : 2047)
86   Вызывает M4CHECK(false && "check type cast")
87   Обновляет sum операцией ^= с (uint32)output[i]
91 Если ((sum & 1) == 0)
93   Обновляет output[63] операцией ^= с 1
```

<a id="sym-1161629"></a>

## vdecmpeg4::M4VlcDecoder::M4VlcDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 39 · function

```
vdecmpeg4::M4VlcDecoder::M4VlcDecoder()
```

AST · строки 39–40

```
40 Пустое тело функции.
```

<a id="sym-1161630"></a>

## vdecmpeg4::M4VlcDecoder::~M4VlcDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 43 · prototype

```
vdecmpeg4::M4VlcDecoder::~M4VlcDecoder()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161631"></a>

## vdecmpeg4::M4VlcDecoder::init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 46 · prototype

```
void vdecmpeg4::M4VlcDecoder::init()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161626)

Комментарий исходника

```
! Init vlc tables
```

<a id="sym-1161632"></a>

## vdecmpeg4::M4VlcDecoder::getCoeffIntraNoAsm

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 49 · function

```
int32 vdecmpeg4::M4VlcDecoder::getCoeffIntraNoAsm(int32 & run,int32 & last,M4Bitstream & bs)
```

AST · строки 49–115

```
51 Объявляет — uint32 bits = bs.show(12);
52 Вызывает M4CHECK(bits >= 8)
54 Объявляет — M4_VLC vlc = getIntraVlcTab(bits);
55 Вызывает M4CHECK(vlc != VLC_ERROR)
57 Вызывает bs.skip(VLC_LEN(vlc))
59 Объявляет — int32 level;
60 Объявляет — uint32 code = VLC_CODE(vlc);
61 Если (code != VLC_ESCAPE)
63   Записывает в run значение (code >> 8) & 255
64   Записывает в level значение code & 255
65   Записывает в last значение (code >> 16) & 1
66   Объявляет — int32 ret = bs.getBit() ? -level : level;
67   Возвращает ret
70 Объявляет — uint32 escMode = bs.show(2);
71 Если (escMode < 3)
73   Вызывает bs.skip((escMode == 2) ? 2 : 1)
75   Записывает в bits значение bs.show(12)
76   Вызывает M4CHECK(bits >= 8)
78   Записывает в vlc значение getIntraVlcTab(bits)
79   Вызывает M4CHECK(vlc != VLC_ERROR)
81   Вызывает bs.skip(VLC_LEN(vlc))
83   Записывает в code значение VLC_CODE(vlc)
84   Записывает в run значение (code >> 8) & 255
85   Записывает в level значение code & 255
86   Записывает в last значение (code >> 16) & 1
88   Если (escMode < 2)
90     Обновляет level операцией += с mMaxLevel[last][run]
92   Иначе
92     Если (escMode == 2)
94       Обновляет run операцией += с mMaxRun[last][level] + 1
96     Иначе
98       Вызывает M4CHECK(0)
101   Объявляет — int32 ret = bs.getBit() ? -level : level;
102   Возвращает ret
106 Вызывает bs.skip(2)
107 Записывает в last значение (int32) bs.getBits(1)
108 Записывает в run значение (int32) bs.getBits(6)
110 Вызывает bs.skip(1)
111 Записывает в level значение (int32) bs.getBits(12)
112 Вызывает bs.skip(1)
114 Возвращает (level & 0x800) ? (level | (-1 ^ 0xfff)) : level
```

<a id="sym-1161633"></a>

## vdecmpeg4::M4VlcDecoder::getCoeffInterNoAsm

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 118 · function

```
int32 vdecmpeg4::M4VlcDecoder::getCoeffInterNoAsm(int32 & run,int32 & last,M4Bitstream & bs)
```

AST · строки 118–186

```
121 Объявляет — uint32 bits = bs.show(12);
122 Вызывает M4CHECK(bits >= 8)
124 Объявляет — M4_VLC vlc = getInterVlcTab(bits);
125 Вызывает M4CHECK(vlc != VLC_ERROR)
127 Вызывает bs.skip(VLC_LEN(vlc))
129 Объявляет — int32 level;
130 Объявляет — uint32 code = VLC_CODE(vlc);
131 Если (code != VLC_ESCAPE)
133   Записывает в run значение (code >> 4) & 255
134   Записывает в level значение code & 15
135   Записывает в last значение (code >> 12) & 1
136   Объявляет — int32 ret = bs.getBit() ? -level : level;
137   Возвращает ret
140 Объявляет — uint32 escMode = bs.show(2);
141 Если (escMode < 3)
143   Вызывает bs.skip((escMode == 2) ? 2 : 1)
145   Записывает в bits значение bs.show(12)
146   Вызывает M4CHECK(bits >= 8)
148   Записывает в vlc значение getInterVlcTab(bits)
149   Вызывает M4CHECK(vlc != VLC_ERROR)
151   Вызывает bs.skip(VLC_LEN(vlc))
153   Записывает в code значение VLC_CODE(vlc)
154   Записывает в run значение (code >> 4) & 255
155   Записывает в level значение code & 15
156   Записывает в last значение (code >> 12) & 1
158   Если (escMode < 2)
160     Обновляет level операцией += с mMaxLevel[last + 2][run]
162   Иначе
162     Если (escMode == 2)
164       Обновляет run операцией += с mMaxRun[last + 2][level] + 1
166     Иначе
168       Вызывает M4CHECK(0)
171   Объявляет — int32 ret = bs.getBit() ? -level : level;
172   Возвращает ret
176 Вызывает bs.skip(2)
177 Записывает в last значение (int32) bs.getBits(1)
179 Записывает в run значение (int32) bs.getBits(6)
180 Вызывает bs.skip(1)
182 Записывает в level значение (int32) bs.getBits(12)
183 Вызывает bs.skip(1)
185 Возвращает (level & 0x800) ? (level | (-1 ^ 0xfff)) : level
```

<a id="sym-1161634"></a>

## vdecmpeg4::M4VlcDecoder::getIntraVlcTab

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 190 · function

```
M4_VLC vdecmpeg4::M4VlcDecoder::getIntraVlcTab(uint32 bits)
```

AST · строки 190–204

```
192 Если (bits >=512)
194   Возвращает mIntraCodeTab.mVlcCodeTab[0][(bits >> 5) - 16]
196 Иначе
196   Если (bits >= 128)
198     Возвращает mIntraCodeTab.mVlcCodeTab[1][(bits >> 2) - 32]
200   Иначе
202     Возвращает mIntraCodeTab.mVlcCodeTab[2][bits - 8]
```

<a id="sym-1161635"></a>

## vdecmpeg4::M4VlcDecoder::getInterVlcTab

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 207 · function

```
M4_VLC vdecmpeg4::M4VlcDecoder::getInterVlcTab(uint32 bits)
```

AST · строки 207–221

```
209 Если (bits >=512)
211   Возвращает mInterCodeTab.mVlcCodeTab[0][(bits >> 5) - 16]
213 Иначе
213   Если (bits >= 128)
215     Возвращает mInterCodeTab.mVlcCodeTab[1][(bits >> 2) - 32]
217   Иначе
219     Возвращает mInterCodeTab.mVlcCodeTab[2][bits - 8]
```

<a id="sym-1161636"></a>

## vdecmpeg4::M4VlcDecoder::M4VlcDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 224 · prototype

```
vdecmpeg4::M4VlcDecoder::M4VlcDecoder(const M4VlcDecoder & pObj)
```

Комментарий исходника

```
! Copy-constructor not implemented
```

<a id="sym-1161637"></a>

## vdecmpeg4::M4VlcDecoder::operator =

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4VlcDecoder.h, строка 227 · prototype

```
const M4VlcDecoder & vdecmpeg4::M4VlcDecoder::operator =(const M4VlcDecoder & pObj)
```

Комментарий исходника

```
! Assignment operator not implemented
```

<a id="sym-1161638"></a>

## vdecmpeg4::M4XCmdSingleThread::M4XCmdSingleThread

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 21 · function

```
vdecmpeg4::M4XCmdSingleThread::M4XCmdSingleThread()
```

AST · строки 21–25

```
23 Записывает в mpDctWorkData значение nullptr
24 Записывает в mpDecoder значение nullptr
```

<a id="sym-1161639"></a>

## vdecmpeg4::M4XCmdSingleThread::~M4XCmdSingleThread

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 31 · function

```
vdecmpeg4::M4XCmdSingleThread::~M4XCmdSingleThread()
```

Передаёт управление M4CHECK с аргументами mpDctWorkData == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает M4CHECK(mpDctWorkData == nullptr)
```

<a id="sym-1161640"></a>

## vdecmpeg4::M4XCmdSingleThread::Init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 44 · function

```
VIDError vdecmpeg4::M4XCmdSingleThread::Init(M4Decoder * pDecoder)
```

AST · строки 44–59

```
46 Вызывает M4CHECK(mpDctWorkData == nullptr)
47 Вызывает M4CHECK(pDecoder)
49 Записывает в mpDecoder значение pDecoder
50 Объявляет — M4MemHandler& memSys = mpDecoder->mMemSys;
52 Записывает в mpDctWorkData значение (int16*)memSys.malloc(64*6*sizeof(int16))
53 Если (!mpDctWorkData)
55   Записывает в mpDecoder значение nullptr
56   Возвращает VID_ERROR_OUT_OF_MEMORY
58 Возвращает VID_OK
```

<a id="sym-1161641"></a>

## vdecmpeg4::M4XCmdSingleThread::Exit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 65 · function

```
void vdecmpeg4::M4XCmdSingleThread::Exit()
```

AST · строки 65–78

```
68 Если (!mpDecoder)
70   Завершает вызов без значения
73 Объявляет — M4MemHandler& memSys = mpDecoder->mMemSys;
74 Вызывает memSys.free(mpDctWorkData)
76 Записывает в mpDctWorkData значение nullptr
77 Записывает в mpDecoder значение nullptr
```

<a id="sym-1161642"></a>

## vdecmpeg4::M4XCmdSingleThread::FrameBegin

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 88 · function

```
void vdecmpeg4::M4XCmdSingleThread::FrameBegin(M4Image * pOutput,M4BitstreamHeaderInfo * pHeaderInfo,M4Image * pRefImage[2])
```

AST · строки 88–94

```
90 Записывает в mpOutput значение pOutput
91 Записывает в mpHeaderInfo значение pHeaderInfo
92 Записывает в mpRefImage[0] значение pRefImage[0]
93 Записывает в mpRefImage[1] значение pRefImage[1]
```

<a id="sym-1161643"></a>

## vdecmpeg4::M4XCmdSingleThread::XUpdateIntraMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 100 · function

```
void vdecmpeg4::M4XCmdSingleThread::XUpdateIntraMB(M4_MB * pMB,int32 mbx,int32 mby,M4BitstreamCacheEntry * pCacheEntry)
```

AST · строки 100–122

```
102 Объявляет — int16* pDctFromStream = pCacheEntry->mDctFromBitstream;
103 Объявляет — uint16* pDcScaler = pCacheEntry->mDcScaler;
105 Объявляет — uint32 dctOffset = 0;
106 Цикл — for(uint32 i=0; i<6; i++, dctOffset += 64)
108   Если (mpHeaderInfo->mFlags.mQuantType == 0)
110     Вызывает M4InvQuantType0Intra(mpDctWorkData+dctOffset, pDctFromStream+dctOffset, pMB->mQuant, pDcScaler[i])
112   Иначе
114     Вызывает M4InvQuantType1Intra(mpDctWorkData+dctOffset, pDctFromStream+dctOffset, pMB->mQuant, pDcScaler[i], mpHeaderInfo->mInvQuantIntra)
116   Вызывает M4idct(mpDctWorkData+dctOffset)
119 Записывает в pCacheEntry->mState значение 0
121 Вызывает M4MemOpIntraMBAll(mpOutput, mbx, mby, mpDctWorkData)
```

<a id="sym-1161644"></a>

## vdecmpeg4::M4XCmdSingleThread::XUpdateInterMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 135 · function

```
void vdecmpeg4::M4XCmdSingleThread::XUpdateInterMB(M4_MB * pMB,int32 mbx,int32 mby,M4BitstreamCacheEntry * pCacheEntry,MV_PREDICTION,uint32 refImageNo)
```

AST · строки 135–212

```
137 Вызывает M4CHECK(mpDctWorkData)
139 Объявляет — M4_VECTOR d_uv;
140 Если (pMB->mMode == M4_MBMODE_INTER || pMB->mMode == M4_MBMODE_INTER_Q)
142   Записывает в d_uv значение pMB->mFMv[0]
143   Записывает в d_uv.x значение (d_uv.x & 3) ? (d_uv.x >> 1) | 1 : d_uv.x / 2
144   Записывает в d_uv.y значение (d_uv.y & 3) ? (d_uv.y >> 1) | 1 : d_uv.y / 2
146 Иначе
149   Объявляет — int32 sum = pMB->mFMv[0].x + pMB->mFMv[1].x + pMB->mFMv[2].x + pMB->mFMv[3].x;
150   Записывает в d_uv.x значение (sum == 0 ? 0 : M4SIGN(sum) * ((int32)M4Decoder::mRoundtab[M4ABS(sum) % 16] + (M4ABS(sum) / 16) * 2) )
152   Записывает в sum значение pMB->mFMv[0].y + pMB->mFMv[1].y + pMB->mFMv[2].y + pMB->mFMv[3].y
153   Записывает в d_uv.y значение (sum == 0 ? 0 : M4SIGN(sum) * ((int32)M4Decoder::mRoundtab[M4ABS(sum) % 16] + (M4ABS(sum) / 16) * 2) )
156 Объявляет — int32 stride = mpOutput->mImage.texWidth;
157 Объявляет — uint8* cur = mpOutput->mImage.y;
158 Объявляет — uint8* ref = mpRefImage[refImageNo]->mImage.y;
160 Объявляет — int32 x = mbx<<4;
161 Объявляет — int32 y = mby<<4;
163 Объявляет — int32 tx = pMB->mFMv[0].x;
164 Объявляет — int32 ty = pMB->mFMv[0].y;
165 Если (pMB->mFMv[1].x != tx || pMB->mFMv[1].y != ty || pMB->mFMv[2].x != tx || pMB->mFMv[2].y != ty || pMB->mFMv[3].x != tx || pMB->mFMv[3].y != ty)
169   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y, &(pMB->mFMv[0]), mpHeaderInfo->mFlags.mRounding)
170   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x+8, y, &(pMB->mFMv[1]), mpHeaderInfo->mFlags.mRounding)
171   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y+8, &(pMB->mFMv[2]), mpHeaderInfo->mFlags.mRounding)
172   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x+8, y+8, &(pMB->mFMv[3]), mpHeaderInfo->mFlags.mRounding)
174 Иначе
176   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y, &(pMB->mFMv[0]), mpHeaderInfo->mFlags.mRounding, true)
179 Записывает в x значение mbx<<3
180 Записывает в y значение mby<<3
181 Объявляет — int32 stride2 = stride>>1;
182 Вызывает M4MemHalfPelInterpolate(mpOutput->mImage.u, mpRefImage[refImageNo]->mImage.u, stride2, x, y, &d_uv, mpHeaderInfo->mFlags.mRounding)
183 Вызывает M4MemHalfPelInterpolate(mpOutput->mImage.v, mpRefImage[refImageNo]->mImage.v, stride2, x, y, &d_uv, mpHeaderInfo->mFlags.mRounding)
185 Если (pMB->mCbp)
187   Вызывает M4CHECK(pCacheEntry)
188   Объявляет — const int16* pDctFromStream = pCacheEntry->mDctFromBitstream;
190   Объявляет — uint32 dctOffset = 0;
191   Объявляет — uint32 mask = 1 << 5;
192   Цикл — for(uint32 i = 0; i < 6; i++, dctOffset+=64, mask>>=1)
195     Если (pMB->mCbp & mask)
197       Если (mpHeaderInfo->mFlags.mQuantType == 0)
199         Вызывает M4InvQuantType0Inter(mpDctWorkData+dctOffset, pDctFromStream+dctOffset, pMB->mQuant)
201       Иначе
203         Вызывает M4InvQuantType1Inter(mpDctWorkData+dctOffset, pDctFromStream+dctOffset, pMB->mQuant, mpHeaderInfo->mInvQuantInter)
205       Вызывает M4idct(mpDctWorkData+dctOffset)
209   Записывает в pCacheEntry->mState значение 0
210   Вызывает M4MemOpInterMBAdd(mpOutput, mbx, mby, mpDctWorkData, pMB->mCbp)
```

<a id="sym-1161645"></a>

## vdecmpeg4::M4XCmdSingleThread::XInterpolateMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.cpp, строка 226 · function

```
void vdecmpeg4::M4XCmdSingleThread::XInterpolateMB(M4_MB * mb,int32 mbx,int32 mby,M4BitstreamCacheEntry * pCacheEntry,uint32 refImageForward,uint32 refImageBackward,uint16)
```

AST · строки 226–344

```
228 Объявляет — M4Image* imgForward = mpRefImage[refImageForward];
229 Объявляет — M4Image* imgBackward = mpRefImage[refImageBackward];
230 Объявляет — M4Image* pTmpImage = mpDecoder->mTempImage[0];
232 Объявляет — M4_VECTOR f_uv, b_uv;
233 Если (mb->mMode == M4_MBMODE_INTER || mb->mMode == M4_MBMODE_INTER_Q)
236   Записывает в f_uv значение mb->mFMv[0]
237   Записывает в f_uv.x значение (f_uv.x & 3) ? (f_uv.x >> 1) | 1 : f_uv.x / 2
238   Записывает в f_uv.y значение (f_uv.y & 3) ? (f_uv.y >> 1) | 1 : f_uv.y / 2
240   Записывает в b_uv значение mb->mBMv[0]
241   Записывает в b_uv.x значение (b_uv.x & 3) ? (b_uv.x >> 1) | 1 : b_uv.x / 2
242   Записывает в b_uv.y значение (b_uv.y & 3) ? (b_uv.y >> 1) | 1 : b_uv.y / 2
244 Иначе
247   Объявляет — int32 sum;
248   Записывает в sum значение mb->mFMv[0].x + mb->mFMv[1].x + mb->mFMv[2].x + mb->mFMv[3].x
249   Записывает в f_uv.x значение (sum == 0 ? 0 : M4SIGN(sum) * ((int32)M4Decoder::mRoundtab[M4ABS(sum) % 16] + (M4ABS(sum) / 16) * 2) )
251   Записывает в sum значение mb->mFMv[0].y + mb->mFMv[1].y + mb->mFMv[2].y + mb->mFMv[3].y
252   Записывает в f_uv.y значение (sum == 0 ? 0 : M4SIGN(sum) * ((int32)M4Decoder::mRoundtab[M4ABS(sum) % 16] + (M4ABS(sum) / 16) * 2) )
254   Записывает в sum значение mb->mBMv[0].x + mb->mBMv[1].x + mb->mBMv[2].x + mb->mBMv[3].x
255   Записывает в b_uv.x значение (sum == 0 ? 0 : M4SIGN(sum) * ((int32)M4Decoder::mRoundtab[M4ABS(sum) % 16] + (M4ABS(sum) / 16) * 2) )
257   Записывает в sum значение mb->mBMv[0].y + mb->mBMv[1].y + mb->mBMv[2].y + mb->mBMv[3].y
258   Записывает в b_uv.y значение (sum == 0 ? 0 : M4SIGN(sum) * ((int32)M4Decoder::mRoundtab[M4ABS(sum) % 16] + (M4ABS(sum) / 16) * 2) )
263 Объявляет — int32 stride = mpOutput->mImage.texWidth;
264 Объявляет — uint8* cur = mpOutput->mImage.y;
265 Объявляет — uint8* ref = imgForward->mImage.y;
266 Объявляет — int32 x = mbx<<4;
267 Объявляет — int32 y = mby<<4;
269 Объявляет — int32 tx = mb->mFMv[0].x;
270 Объявляет — int32 ty = mb->mFMv[0].y;
271 Если (mb->mFMv[1].x != tx || mb->mFMv[1].y != ty || mb->mFMv[2].x != tx || mb->mFMv[2].y != ty || mb->mFMv[3].x != tx || mb->mFMv[3].y != ty)
275   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y, &(mb->mFMv[0]), mpHeaderInfo->mFlags.mRounding)
276   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x+8, y, &(mb->mFMv[1]), mpHeaderInfo->mFlags.mRounding)
277   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y+8, &(mb->mFMv[2]), mpHeaderInfo->mFlags.mRounding)
278   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x+8, y+8, &(mb->mFMv[3]), mpHeaderInfo->mFlags.mRounding)
280 Иначе
282   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y, &(mb->mFMv[0]), mpHeaderInfo->mFlags.mRounding, true)
285 Объявляет — int32 x2 = mbx<<3;
286 Объявляет — int32 y2 = mby<<3;
287 Объявляет — int32 stride2 = stride>>1;
288 Вызывает M4MemHalfPelInterpolate(mpOutput->mImage.u, imgForward->mImage.u, stride2, x2, y2, &f_uv, mpHeaderInfo->mFlags.mRounding)
289 Вызывает M4MemHalfPelInterpolate(mpOutput->mImage.v, imgForward->mImage.v, stride2, x2, y2, &f_uv, mpHeaderInfo->mFlags.mRounding)
292 Записывает в cur значение pTmpImage->mImage.y
293 Записывает в ref значение imgBackward->mImage.y
295 Записывает в tx значение mb->mBMv[0].x
296 Записывает в ty значение mb->mBMv[0].y
297 Если (mb->mBMv[1].x != tx || mb->mBMv[1].y != ty || mb->mBMv[2].x != tx || mb->mBMv[2].y != ty || mb->mBMv[3].x != tx || mb->mBMv[3].y != ty)
301   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y, &(mb->mBMv[0]), mpHeaderInfo->mFlags.mRounding)
302   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x+8, y, &(mb->mBMv[1]), mpHeaderInfo->mFlags.mRounding)
303   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y+8, &(mb->mBMv[2]), mpHeaderInfo->mFlags.mRounding)
304   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x+8, y+8, &(mb->mBMv[3]), mpHeaderInfo->mFlags.mRounding)
306 Иначе
308   Вызывает M4MemHalfPelInterpolate(cur, ref, stride, x, y, &(mb->mBMv[0]), mpHeaderInfo->mFlags.mRounding, true)
311 Вызывает M4MemHalfPelInterpolate(pTmpImage->mImage.u, imgBackward->mImage.u, stride2, x2, y2, &b_uv, mpHeaderInfo->mFlags.mRounding)
312 Вызывает M4MemHalfPelInterpolate(pTmpImage->mImage.v, imgBackward->mImage.v, stride2, x2, y2, &b_uv, mpHeaderInfo->mFlags.mRounding)
315 Вызывает M4MemOpInterpolateAll(mpOutput, mbx, mby, pTmpImage)
317 Если (mb->mCbp)
319   Вызывает M4CHECK(pCacheEntry)
320   Объявляет — const int16* pDctFromStream = pCacheEntry->mDctFromBitstream;
322   Объявляет — uint32 dctOffset = 0;
323   Объявляет — uint32 mask = 1 << 5;
324   Цикл — for(uint32 i=0; i<6; i++, dctOffset += 64, mask>>=1)
327     Если (mb->mCbp & mask)
329       Если (mpHeaderInfo->mFlags.mQuantType == 0)
331         Вызывает M4InvQuantType0Inter(mpDctWorkData+dctOffset, pDctFromStream+dctOffset, mb->mQuant)
333       Иначе
335         Вызывает M4InvQuantType1Inter(mpDctWorkData+dctOffset, pDctFromStream+dctOffset, mb->mQuant, mpHeaderInfo->mInvQuantInter)
337       Вызывает M4idct(mpDctWorkData+dctOffset)
341   Записывает в pCacheEntry->mState значение 0
342   Вызывает M4MemOpInterMBAdd(mpOutput, mbx, mby, mpDctWorkData, mb->mCbp)
```

<a id="sym-1161646"></a>

## vdecmpeg4::M4ImageCreatePadding

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 20 · prototype

```
void vdecmpeg4::M4ImageCreatePadding(void * image)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161521)

<a id="sym-1161647"></a>

## vdecmpeg4::M4XCmdSingleThread::M4XCmdSingleThread

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 28 · prototype

```
vdecmpeg4::M4XCmdSingleThread::M4XCmdSingleThread()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161638)

Комментарий исходника

```
! Ctor
```

<a id="sym-1161648"></a>

## vdecmpeg4::M4XCmdSingleThread::~M4XCmdSingleThread

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 30 · prototype

```
vdecmpeg4::M4XCmdSingleThread::~M4XCmdSingleThread()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161639)

Комментарий исходника

```
! Dtor
```

<a id="sym-1161649"></a>

## vdecmpeg4::M4XCmdSingleThread::Init

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 33 · prototype

```
VIDError vdecmpeg4::M4XCmdSingleThread::Init(M4Decoder * pDecoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161640)

Комментарий исходника

```
! Allocate resources
```

<a id="sym-1161650"></a>

## vdecmpeg4::M4XCmdSingleThread::Exit

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 35 · prototype

```
void vdecmpeg4::M4XCmdSingleThread::Exit()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161641)

Комментарий исходника

```
! Release resources
```

<a id="sym-1161651"></a>

## vdecmpeg4::M4XCmdSingleThread::FrameBegin

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 39 · prototype

```
void vdecmpeg4::M4XCmdSingleThread::FrameBegin(M4Image * pOutput,M4BitstreamHeaderInfo * pHeaderInfo,M4Image * pRefImage[2])
```

[Разбор связанной реализации](symbols-1162.md#sym-1161642)

<a id="sym-1161652"></a>

## vdecmpeg4::M4XCmdSingleThread::FrameEnd

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 40 · function

```
void vdecmpeg4::M4XCmdSingleThread::FrameEnd()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1161653"></a>

## vdecmpeg4::M4XCmdSingleThread::XCreatePadding

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 46 · function

```
void vdecmpeg4::M4XCmdSingleThread::XCreatePadding(VIDImage * pImage)
```

Передаёт управление M4ImageCreatePadding с аргументами pImage->_private. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает M4ImageCreatePadding(pImage->_private)
```

<a id="sym-1161654"></a>

## vdecmpeg4::M4XCmdSingleThread::XCopyMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 50 · function

```
void vdecmpeg4::M4XCmdSingleThread::XCopyMB(int32 mbx,int32 mby)
```

Передаёт управление M4MemOpInterMBCopyAll с аргументами mpOutput, mbx, mby, mpRefImage[0]. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает M4MemOpInterMBCopyAll(mpOutput, mbx, mby, mpRefImage[0])
```

<a id="sym-1161655"></a>

## vdecmpeg4::M4XCmdSingleThread::XUpdateIntraMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 54 · prototype

```
void vdecmpeg4::M4XCmdSingleThread::XUpdateIntraMB(M4_MB * pMB,int32 mbx,int32 mby,M4BitstreamCacheEntry * pCacheEntry)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161643)

<a id="sym-1161656"></a>

## vdecmpeg4::M4XCmdSingleThread::XUpdateInterMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 55 · prototype

```
void vdecmpeg4::M4XCmdSingleThread::XUpdateInterMB(M4_MB * pMB,int32 mbx,int32 mby,M4BitstreamCacheEntry * pCacheEntry,MV_PREDICTION mvDir,uint32 refImageNo)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161644)

<a id="sym-1161657"></a>

## vdecmpeg4::M4XCmdSingleThread::XInterpolateMB

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 56 · prototype

```
void vdecmpeg4::M4XCmdSingleThread::XInterpolateMB(M4_MB * pMb,int32 mbx,int32 mby,M4BitstreamCacheEntry * pCacheEntry,uint32 refImageForward,uint32 refImageBackward,uint16 mbLastIdx)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161645)

<a id="sym-1161658"></a>

## vdecmpeg4::M4XCmdSingleThread::GetDctWorkArea

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 60 · function

```
int16 * vdecmpeg4::M4XCmdSingleThread::GetDctWorkArea() const
```

AST · строки 60–63

```
62 Возвращает mpDctWorkData
```

<a id="sym-1161659"></a>

## vdecmpeg4::M4XCmdSingleThread::GetMacroblockInfo

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4XCmdSingleThread.h, строка 65 · function

```
const VIDImageMacroblockInfo & vdecmpeg4::M4XCmdSingleThread::GetMacroblockInfo() const
```

Границы Ctags · строки 65–68

```
67 Возвращает mMacroblockInfo
```

<a id="sym-1161660"></a>

## vdecmpeg4::M4idct

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/M4idct.h, строка 10 · prototype

```
void vdecmpeg4::M4idct(int16 * block)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161567)

Комментарий исходника

```
! Inverse DCT on 8x8 block
```

<a id="sym-1161661"></a>

## vdecmpeg4::VIDCreateDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 78 · prototype

```
VIDError vdecmpeg4::VIDCreateDecoder(const VIDDecoderSetup * setup,VIDDecoder * pNewDecoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161618)

Комментарий исходника

```
Create decoder

Used to create and initialize the decoder instance. All memory allocations
happen inside this method and the amount of required memory is determined
by inspecting the values inside the ::VIDDecoderSetup.

@param[in]	setup			pointer to ::VIDDecoderSetup. Can be deleted after this method returns.
@param[out]	pNewDecoder		pointer to ::VIDDecoder variable which get.

@return		::VIDError result
```

<a id="sym-1161662"></a>

## vdecmpeg4::VIDDestroyDecoder

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 91 · prototype

```
void vdecmpeg4::VIDDestroyDecoder(VIDDecoder decoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161619)

Комментарий исходника

```
Destroy decoder

Used to destroy the decoder instance and free all the memory

@param[in]	decoder		handle to decoder.

@return		none
```

<a id="sym-1161663"></a>

## vdecmpeg4::VIDGetFrameInfo

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 109 · prototype

```
const VIDImageInfo * vdecmpeg4::VIDGetFrameInfo(const VIDImage * pImage)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161620)

Комментарий исходника

```
Extract image information from frame.

Some additional paramters about the decoded frame are stored in the
::VIDImageInfo struct which can be extracted from a decoder returned
::VIDImage result by calling this function.

@param[in]	pImage		pointer to decoder created image.

@return		pointer to ::VIDImageInfo containing extended results.
```

<a id="sym-1161664"></a>

## vdecmpeg4::VIDDebugVideoOutToBMP

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 125 · prototype

```
void vdecmpeg4::VIDDebugVideoOutToBMP(VIDDecoder decoder,const char * pBaseName)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161621)

Комментарий исходника

```
Automatic output of decoded images to disk.

If available (see note below), this function activates the automatic output
of the decoded images as BMP files to disk. The supplied base name is
prepended to the generated file name.

@param[in]	decoder			handle to decoder.
@param[in]	pBaseName		ptr to filename base to prepend to images.

@return		none (even no error if write fails!)
```

<a id="sym-1161665"></a>

## vdecmpeg4::VIDStreamSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 140 · prototype

```
VIDError vdecmpeg4::VIDStreamSet(VIDDecoder decoder,VIDStreamIO * pStream,VIDStreamEvents * pEvents)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161622)

Комментарий исходника

```
Set current stream for playback

The stream is 'attached' to the decoder and processing
happens in the VIDStreamDecode function.

@param[in]	decoder			handle to decoder.
@param[in]	pStream			ptr to stream to play.

@return		::VIDError result
```

<a id="sym-1161666"></a>

## vdecmpeg4::VIDStreamDecode

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 155 · prototype

```
VIDError vdecmpeg4::VIDStreamDecode(VIDDecoder decoder,float time,const VIDImage ** result)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161623)

Комментарий исходника

```
Perform decoding of stream

This initiates the processing of all stream.
TODO: Check: Callbacks?

@param[in]	decoder			handle to decoder.
@param[in]	time			TODO: deltaTime or

@return		::VIDError result
```

<a id="sym-1161667"></a>

## vdecmpeg4::VIDStreamEventsSet

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 168 · prototype

```
VIDError vdecmpeg4::VIDStreamEventsSet(VIDDecoder decoder,VIDStreamEvents * pEvents)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161624)

Комментарий исходника

```
Set stream event interface explicitly

@param[in]	decoder			handle to decoder.
@param[in]	pEvents			which event sink to use

@return		::VIDError result
```

<a id="sym-1161668"></a>

## vdecmpeg4::VIDStreamSeekNotify

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4.h, строка 181 · prototype

```
VIDError vdecmpeg4::VIDStreamSeekNotify(VIDDecoder decoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161625)

Комментарий исходника

```
Inform decoder about seeking

@param[in]	decoder			handle to decoder.

@return		::VIDError result
```

<a id="sym-1161669"></a>

## vdecmpeg4::VIDImage::Release

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4_Image.h, строка 49 · prototype

```
void vdecmpeg4::VIDImage::Release() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161511)

<a id="sym-1161670"></a>

## vdecmpeg4::VIDStreamIO::Read

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4_Stream.h, строка 40 · prototype

```
VIDStreamResult vdecmpeg4::VIDStreamIO::Read(uint8 * pRequestedDataBuffer,uint32 requestedDataBytes,uint32 & actualDataBytes)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161671"></a>

## vdecmpeg4::VIDStreamIO::IsEof

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4_Stream.h, строка 48 · prototype

```
bool vdecmpeg4::VIDStreamIO::IsEof()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161672"></a>

## vdecmpeg4::VIDStreamEvents::FoundVideoObjectLayer

Source/Runtime/AVEncoder/Private/Decoders/vdecmpeg4/vdecmpeg4_Stream.h, строка 99 · prototype

```
void vdecmpeg4::VIDStreamEvents::FoundVideoObjectLayer(const VOLInfo & volInfo)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161673"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Register

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 13 · function

```
void AVEncoder::FVideoEncoderH264_Dummy::Register(FVideoEncoderFactory & InFactory)
```

AST · строки 13–25

```
15 Объявляет — FVideoEncoderInfo EncoderInfo;
16 Записывает в EncoderInfo.CodecType значение ECodecType::H264
17 Записывает в EncoderInfo.MaxWidth значение 1920
18 Записывает в EncoderInfo.MaxHeight значение 1088
19 Записывает в EncoderInfo.H264.MaxLevel значение 31
20 Записывает в EncoderInfo.H264.SupportedProfiles значение AVEncoder::H264Profile_ConstrainedBaseline | AVEncoder::H264Profile_Baseline
22 Вызывает InFactory.Register(EncoderInfo, []() { return TUniquePtr<FVideoEncoder>(new FVideoEncoderH264_Dummy()); })
```

<a id="sym-1161674"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Register::__anonce2363610102

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 22 · function

```
AVEncoder::FVideoEncoderH264_Dummy::Register::__anonce2363610102()
```

Лямбда AST · строки 22–24

```
22 Захват лямбды — []
23 Возвращает TUniquePtr<FVideoEncoder>(new FVideoEncoderH264_Dummy())
```

<a id="sym-1161675"></a>

## AVEncoder::FVideoEncoderH264_Dummy::FVideoEncoderH264_Dummy

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 28 · function

```
AVEncoder::FVideoEncoderH264_Dummy::FVideoEncoderH264_Dummy()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1161676"></a>

## AVEncoder::FVideoEncoderH264_Dummy::~FVideoEncoderH264_Dummy

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 32 · function

```
AVEncoder::FVideoEncoderH264_Dummy::~FVideoEncoderH264_Dummy()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1161677"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Setup

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 36 · function

```
bool AVEncoder::FVideoEncoderH264_Dummy::Setup(TSharedRef<FVideoEncoderInput> InInput,const FInit & InInit)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1161678"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Shutdown

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 41 · function

```
void AVEncoder::FVideoEncoderH264_Dummy::Shutdown()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1161679"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Encode

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.cpp, строка 45 · function

```
void AVEncoder::FVideoEncoderH264_Dummy::Encode(const FVideoEncoderInputFrame * InFrame,const FEncodeOptions & InOptions)
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1161680"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Register

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.h, строка 18 · prototype

```
void AVEncoder::FVideoEncoderH264_Dummy::Register(FVideoEncoderFactory & InFactory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161673)

<a id="sym-1161681"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Setup

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.h, строка 20 · prototype

```
bool AVEncoder::FVideoEncoderH264_Dummy::Setup(TSharedRef<FVideoEncoderInput> InInput,const FInit & InInit)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161677)

<a id="sym-1161682"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Shutdown

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.h, строка 21 · prototype

```
void AVEncoder::FVideoEncoderH264_Dummy::Shutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161678)

<a id="sym-1161683"></a>

## AVEncoder::FVideoEncoderH264_Dummy::Encode

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.h, строка 22 · prototype

```
void AVEncoder::FVideoEncoderH264_Dummy::Encode(const FVideoEncoderInputFrame * InFrame,const FEncodeOptions & InOptions)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161679)

<a id="sym-1161684"></a>

## AVEncoder::FVideoEncoderH264_Dummy::FVideoEncoderH264_Dummy

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.h, строка 24 · prototype

```
AVEncoder::FVideoEncoderH264_Dummy::FVideoEncoderH264_Dummy()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161675)

<a id="sym-1161685"></a>

## AVEncoder::FVideoEncoderH264_Dummy::~FVideoEncoderH264_Dummy

Source/Runtime/AVEncoder/Private/Encoders/VideoEncoderH264_Dummy.h, строка 25 · prototype

```
AVEncoder::FVideoEncoderH264_Dummy::~FVideoEncoderH264_Dummy()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161676)

<a id="sym-1161686"></a>

## AVEncoder::FWmfAudioEncoder::FWmfAudioEncoder

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 26 · prototype

```
AVEncoder::FWmfAudioEncoder::FWmfAudioEncoder(ECodecType CodecType)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161699)

<a id="sym-1161687"></a>

## AVEncoder::FWmfAudioEncoder::GetName

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 29 · prototype

```
const TCHAR * AVEncoder::FWmfAudioEncoder::GetName() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161701)

<a id="sym-1161688"></a>

## AVEncoder::FWmfAudioEncoder::GetType

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 30 · prototype

```
const TCHAR * AVEncoder::FWmfAudioEncoder::GetType() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161702)

<a id="sym-1161689"></a>

## AVEncoder::FWmfAudioEncoder::Initialize

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 32 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FWmfAudioEncoder::Initialize(const FAudioConfig & InConfig)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161704)

<a id="sym-1161690"></a>

## AVEncoder::FWmfAudioEncoder::Encode

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 33 · prototype

```
void AVEncoder::FWmfAudioEncoder::Encode(const FAudioFrame & Frame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161710)

<a id="sym-1161691"></a>

## AVEncoder::FWmfAudioEncoder::GetConfig

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 34 · prototype

```
FAudioConfig AVEncoder::FWmfAudioEncoder::GetConfig() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161714)

<a id="sym-1161692"></a>

## AVEncoder::FWmfAudioEncoder::Shutdown

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 36 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FWmfAudioEncoder::Shutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161709)

<a id="sym-1161693"></a>

## AVEncoder::FWmfAudioEncoder::SetInputType

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 39 · prototype

```
bool AVEncoder::FWmfAudioEncoder::SetInputType()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161705)

<a id="sym-1161694"></a>

## AVEncoder::FWmfAudioEncoder::SetOutputType

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 40 · prototype

```
bool AVEncoder::FWmfAudioEncoder::SetOutputType()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161706)

<a id="sym-1161695"></a>

## AVEncoder::FWmfAudioEncoder::RetrieveStreamInfo

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 41 · prototype

```
bool AVEncoder::FWmfAudioEncoder::RetrieveStreamInfo()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161707)

<a id="sym-1161696"></a>

## AVEncoder::FWmfAudioEncoder::StartStreaming

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 42 · prototype

```
bool AVEncoder::FWmfAudioEncoder::StartStreaming()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161708)

<a id="sym-1161697"></a>

## AVEncoder::FWmfAudioEncoder::CreateInputSample

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 45 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper AVEncoder::FWmfAudioEncoder::CreateInputSample(const uint8 * SampleData,uint32 Size,FTimespan Timestamp,FTimespan Duration)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161712)

<a id="sym-1161698"></a>

## AVEncoder::FWmfAudioEncoder::GetOutputSample

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 46 · prototype

```
FIMFSampleWrapper AVEncoder::FWmfAudioEncoder::GetOutputSample()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161713)

<a id="sym-1161699"></a>

## AVEncoder::FWmfAudioEncoder::FWmfAudioEncoder

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 70 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FWmfAudioEncoder::FWmfAudioEncoder(ECodecType CodecType)
```

AST · строки 70–82

```
71 Инициализирует — : CodecType(CodecType)
73 Выбор ветви — switch (CodecType)
75   Ветка ECodecType::AAC
76     Записывает в Name значение "aac.wmf"
77     Записывает в Type значение "aac"
78     Выходит из ближайшего цикла или switch — break;
79   Ветка default
80     Вызывает checkNoEntry()
```

<a id="sym-1161700"></a>

## AVEncoder::FWmfAudioEncoder::~FWmfAudioEncoder

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 86 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FWmfAudioEncoder::~FWmfAudioEncoder()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1161701"></a>

## AVEncoder::FWmfAudioEncoder::GetName

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 91 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TCHAR * AVEncoder::FWmfAudioEncoder::GetName() const
```

AST · строки 91–94

```
93 Возвращает *Name
```

<a id="sym-1161702"></a>

## AVEncoder::FWmfAudioEncoder::GetType

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 96 · function

```
const TCHAR * AVEncoder::FWmfAudioEncoder::GetType() const
```

AST · строки 96–99

```
98 Возвращает *Type
```

<a id="sym-1161703"></a>

## AVEncoder::__anonde59e3d70111::ValidateValue

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 107 · function

```
bool AVEncoder::__anonde59e3d70111::ValidateValue(const TCHAR * Name,uint32 Value,const TArray<uint32> & SupportedValues,FString & OutErr)
```

AST · строки 107–127

```
109 Перебор — for(uint32 V : SupportedValues)
111   Если (Value == V)
113     Возвращает true
117 Записывает в OutErr значение FString(Name) + TEXT(" must be (")
118 Перебор — for(uint32 V : SupportedValues)
120   Обновляет OutErr операцией += с FString::Printf( TEXT("%s%u"), OutErr.IsEmpty() ? TEXT("") : TEXT(", "), V)
125 Обновляет OutErr операцией += с FString::Printf(TEXT("). %u was specified."), Value)
126 Возвращает false
```

<a id="sym-1161704"></a>

## AVEncoder::FWmfAudioEncoder::Initialize

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 131 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FWmfAudioEncoder::Initialize(const FAudioConfig & InConfig)
```

AST с фрагментами · строки 131–189

```
138 Если (CodecType == ECodecType::AAC)
141   Объявляет — FString ErrorStr;
142   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ( !ValidateValue(TEXT("AAC Bitrate"), InConfig.Bitrate, {12000*8, 16000*8, 20000*8, 24000*8}, ErrorStr) || !ValidateValue(TEXT("AAC Samplerate"), InConfig.Samplerate, { 44100, 48000, 0 }, ErrorStr) || !ValidateValue(TEXT("AAC NumChannels"), InConfig.NumChannels, {1,2,6}, ErrorStr))
147   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { UE_LOGF(LogAVEncoder, Error, "%ls", *ErrorStr)
150   Возвращает false
```

<a id="sym-1161705"></a>

## AVEncoder::FWmfAudioEncoder::SetInputType

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 192 · function

```
bool AVEncoder::FWmfAudioEncoder::SetInputType()
```

AST · строки 192–208

```
194 Объявляет — TRefCountPtr<IMFMediaType> MediaType;
195 Вызывает CHECK_HR(MFCreateMediaType(MediaType.GetInitReference()))
196 Вызывает CHECK_HR(MediaType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio))
197 Вызывает CHECK_HR(MediaType->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_PCM))
198 Вызывает CHECK_HR(MediaType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16))
200 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CHECK_HR(MediaType->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, Config.Samplerate));
202 Вызывает CHECK_HR(MediaType->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, Config.NumChannels))
203 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CHECK_HR(Encoder->SetInputType(0, MediaType, 0));
207 Возвращает true
```

<a id="sym-1161706"></a>

## AVEncoder::FWmfAudioEncoder::SetOutputType

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 210 · function

```
bool AVEncoder::FWmfAudioEncoder::SetOutputType()
```

AST с фрагментами · строки 210–235

```
212 Вызывает CHECK_HR(MFCreateMediaType(OutputType.GetInitReference()))
213 Вызывает CHECK_HR(OutputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Audio))
215 Если (CodecType == ECodecType::AAC)
217   Вызывает CHECK_HR(OutputType->SetGUID(MF_MT_SUBTYPE, MFAudioFormat_AAC))
218   Вызывает CHECK_HR(OutputType->SetUINT32(MF_MT_AUDIO_BITS_PER_SAMPLE, 16))
220   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CHECK_HR(OutputType->SetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, Config.Samplerate));
222   Вызывает CHECK_HR(OutputType->SetUINT32(MF_MT_AUDIO_NUM_CHANNELS, Config.NumChannels))
223   Вызывает CHECK_HR(OutputType->SetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, Config.Bitrate / 8))
224   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
226 Иначе
228   Вызывает checkNoEntry()
229   Возвращает false
232 Вызывает CHECK_HR(Encoder->SetOutputType(0, OutputType, 0))
234 Возвращает true
```

<a id="sym-1161707"></a>

## AVEncoder::FWmfAudioEncoder::RetrieveStreamInfo

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 237 · function

```
bool AVEncoder::FWmfAudioEncoder::RetrieveStreamInfo()
```

AST · строки 237–243

```
239 Вызывает CHECK_HR(Encoder->GetInputStreamInfo(0, &InputStreamInfo))
240 Вызывает CHECK_HR(Encoder->GetOutputStreamInfo(0, &OutputStreamInfo))
242 Возвращает true
```

<a id="sym-1161708"></a>

## AVEncoder::FWmfAudioEncoder::StartStreaming

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 245 · function

```
bool AVEncoder::FWmfAudioEncoder::StartStreaming()
```

AST · строки 245–251

```
247 Вызывает CHECK_HR(Encoder->ProcessMessage(MFT_MESSAGE_NOTIFY_BEGIN_STREAMING, 0))
248 Вызывает CHECK_HR(Encoder->ProcessMessage(MFT_MESSAGE_NOTIFY_START_OF_STREAM, 0))
250 Возвращает true
```

<a id="sym-1161709"></a>

## AVEncoder::FWmfAudioEncoder::Shutdown

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 253 · function

```
void AVEncoder::FWmfAudioEncoder::Shutdown()
```

AST · строки 253–256

```
254 Пустое тело функции.
```

<a id="sym-1161710"></a>

## AVEncoder::FWmfAudioEncoder::Encode

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 260 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FWmfAudioEncoder::Encode(const FAudioFrame & Frame)
```

AST с фрагментами · строки 260–318

```
263 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(LogAVEncoder, Verbose, "Audio input: time %.3f, duration %.3f, %d samples", Frame.Timestamp.GetTotalSeconds(), Frame.Duration.GetTotalSeconds(), Frame.Data.GetNumSamples());
265 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Convert float audio data to PCM PRAGMA_DISABLE_DEPRECATION_WARNINGS PCM16 = Frame.Data;
270 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper InputSample = CreateInputSample( reinterpret_cast<const uint8*>(PCM16.GetData()), PCM16.GetNumSamples()*sizeof(*PCM16.GetData()), Frame.Timestamp, Frame.Duration);
279 Если (!InputSample.IsValid())
281   Завершает вызов без значения
283 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS CHECK_HR_VOID(Encoder->ProcessInput(0, InputSample.GetSample(), 0));
287 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS while (true)
291 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper OutputSample = GetOutputSample();
293 Если (!OutputSample.IsValid())
295   Выходит из ближайшего цикла или switch — break;
298 Объявляет — DWORD OutputSize;
299 Вызывает CHECK_HR_VOID(OutputSample.GetSample()->GetTotalLength(&OutputSize))
301 Вызывает UE_LOGF(LogAVEncoder, Verbose, "Audio encoded: time %.3f, duration %.3f, size %d", OutputSample.GetTime().GetTotalSeconds(), OutputSample.GetDuration().GetTotalSeconds(), OutputSize)
303 Объявляет — FMediaPacket Packet(EPacketType::Audio);
304 Записывает в Packet.Timestamp значение OutputSample.GetTime()
305 Записывает в Packet.Duration значение OutputSample.GetDuration()
306 Вызывает OutputSample.IterateBuffers([&Packet](int BufferIdx, TArrayView<uint8> Data) { Packet.Data.Append(Data.GetData(), Data.Num()); return false; // Terminate, because we only want 1 buffer })
311 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS OnEncodedAudioFrame(Packet);
315 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161711"></a>

## AVEncoder::FWmfAudioEncoder::Encode::__anonde59e3d70202

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 307 · function

```
AVEncoder::FWmfAudioEncoder::Encode::__anonde59e3d70202(int BufferIdx, TArrayView<uint8> Data)
```

Лямбда AST · строки 307–310

```
306 Захват лямбды — [&Packet]
308 Вызывает Packet.Data.Append(Data.GetData(), Data.Num())
309 Возвращает false
```

<a id="sym-1161712"></a>

## AVEncoder::FWmfAudioEncoder::CreateInputSample

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 321 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper AVEncoder::FWmfAudioEncoder::CreateInputSample(const uint8 * SampleData,uint32 Size,FTimespan Timestamp,FTimespan Duration)
```

AST с фрагментами · строки 321–350

```
324 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper Sample = { EPacketType::Audio };
327 Если (!Sample.CreateSample())
329   Возвращает {}
332 Объявляет — int32 BufferSize = FMath::Max<int32>(InputStreamInfo.cbSize, Size);
333 Объявляет — uint32 Alignment = InputStreamInfo.cbAlignment > 1 ? InputStreamInfo.cbAlignment - 1 : 0;
334 Объявляет — TRefCountPtr<IMFMediaBuffer> WmfBuffer;
335 Вызывает CHECK_HR_DEFAULT(MFCreateAlignedMemoryBuffer(BufferSize, Alignment, WmfBuffer.GetInitReference()))
337 Объявляет — uint8* Dst = nullptr;
338 Вызывает CHECK_HR_DEFAULT(WmfBuffer->Lock(&Dst, nullptr, nullptr))
339 Вызывает FMemory::Memcpy(Dst, SampleData, Size)
340 Вызывает CHECK_HR_DEFAULT(WmfBuffer->Unlock())
342 Вызывает CHECK_HR_DEFAULT(WmfBuffer->SetCurrentLength(Size))
344 Вызывает CHECK_HR_DEFAULT(Sample.GetSample()->AddBuffer(WmfBuffer))
345 Вызывает Sample.SetTime(Timestamp)
346 Вызывает Sample.SetDuration(Duration)
348 Возвращает Sample
349 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161713"></a>

## AVEncoder::FWmfAudioEncoder::GetOutputSample

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 353 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper AVEncoder::FWmfAudioEncoder::GetOutputSample()
```

AST с фрагментами · строки 353–409

```
356 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS bool bFlag1 = OutputStreamInfo.dwFlags&MFT_OUTPUT_STREAM_PROVIDES_SAMPLES;
358 Объявляет — bool bFlag2 = OutputStreamInfo.dwFlags&MFT_OUTPUT_STREAM_CAN_PROVIDE_SAMPLES;
361 Вызывает verify((bFlag1 == false && bFlag2 == false) || (bFlag1 == false && bFlag2 == true))
363 Объявляет — FIMFSampleWrapper Sample{ EPacketType::Audio };
369 Если (!Sample.CreateSample())
371   Возвращает {}
374 Объявляет — TRefCountPtr<IMFMediaBuffer> Buffer = nullptr;
375 Объявляет — uint32 Alignment = OutputStreamInfo.cbAlignment > 1 ? OutputStreamInfo.cbAlignment - 1 : 0;
376 Вызывает CHECK_HR_DEFAULT(MFCreateAlignedMemoryBuffer(OutputStreamInfo.cbSize, Alignment, Buffer.GetInitReference()))
377 Вызывает CHECK_HR_DEFAULT(Sample.GetSample()->AddBuffer(Buffer))
381 Объявляет — MFT_OUTPUT_DATA_BUFFER Output = {};
382 Записывает в Output.pSample значение Sample.GetSample()
384 Объявляет — DWORD Status = 0;
385 Объявляет — HRESULT Res = Encoder->ProcessOutput(0, 1, &Output, &Status);
386 Объявляет — TRefCountPtr<IMFCollection> Events = Output.pEvents;
387 Если (Res == MF_E_TRANSFORM_NEED_MORE_INPUT || !Sample.IsValid())
389   Возвращает {}
391 Иначе
391   Если (Res == MF_E_TRANSFORM_STREAM_CHANGE)
393     Если (!SetOutputType())
395       Возвращает {}
398     Возвращает GetOutputSample()
400   Иначе
400     Если (SUCCEEDED(Res))
402       Возвращает Sample
404     Иначе
406       Возвращает {}
408 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161714"></a>

## AVEncoder::FWmfAudioEncoder::GetConfig

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 412 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAudioConfig AVEncoder::FWmfAudioEncoder::GetConfig() const
```

AST · строки 412–415

```
414 Возвращает Config
```

<a id="sym-1161715"></a>

## AVEncoder::FWmfAudioEncoderFactory::FWmfAudioEncoderFactory

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 423 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FWmfAudioEncoderFactory::FWmfAudioEncoderFactory()
```

AST · строки 423–425

```
424 Пустое тело функции.
```

<a id="sym-1161716"></a>

## AVEncoder::FWmfAudioEncoderFactory::~FWmfAudioEncoderFactory

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 429 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FWmfAudioEncoderFactory::~FWmfAudioEncoderFactory()
```

AST · строки 429–431

```
430 Пустое тело функции.
```

<a id="sym-1161717"></a>

## AVEncoder::FWmfAudioEncoderFactory::GetName

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 435 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const TCHAR * AVEncoder::FWmfAudioEncoderFactory::GetName() const
```

Возвращает результат TEXT с аргументами "wmf". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает TEXT("wmf")
```

<a id="sym-1161718"></a>

## AVEncoder::FWmfAudioEncoderFactory::GetSupportedCodecs

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 440 · function

```
TArray<FString> AVEncoder::FWmfAudioEncoderFactory::GetSupportedCodecs() const
```

AST · строки 440–445

```
442 Объявляет — TArray<FString> Codecs;
443 Вызывает Codecs.Add(TEXT("aac"))
444 Возвращает Codecs
```

<a id="sym-1161719"></a>

## AVEncoder::FWmfAudioEncoderFactory::CreateEncoder

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.cpp, строка 448 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FAudioEncoder> AVEncoder::FWmfAudioEncoderFactory::CreateEncoder(const FString & Codec)
```

AST · строки 448–460

```
450 Если (Codec == "aac")
452   Возвращает TUniquePtr<FAudioEncoder>(new FWmfAudioEncoder(FWmfAudioEncoder::ECodecType::AAC))
455 Иначе
457   Вызывает UE_LOGF(LogAVEncoder, Error, "FWmfAudioEncoderFactory doesn't support the %ls codec", *Codec)
458   Возвращает nullptr
```

<a id="sym-1161720"></a>

## AVEncoder::FWmfAudioEncoderFactory::FWmfAudioEncoderFactory

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.h, строка 18 · prototype

```
AVEncoder::FWmfAudioEncoderFactory::FWmfAudioEncoderFactory()
```

Вхождение вызова · строки 18–18

```
18 В теле другой функции вызывается FWmfAudioEncoderFactory(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1161721"></a>

## AVEncoder::FWmfAudioEncoderFactory::GetName

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.h, строка 20 · prototype

```
const TCHAR * AVEncoder::FWmfAudioEncoderFactory::GetName() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161717)

<a id="sym-1161722"></a>

## AVEncoder::FWmfAudioEncoderFactory::GetSupportedCodecs

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.h, строка 21 · prototype

```
TArray<FString> AVEncoder::FWmfAudioEncoderFactory::GetSupportedCodecs() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161718)

<a id="sym-1161723"></a>

## AVEncoder::FWmfAudioEncoderFactory::CreateEncoder

Source/Runtime/AVEncoder/Private/Encoders/WmfAudioEncoder.h, строка 23 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FAudioEncoder> AVEncoder::FWmfAudioEncoderFactory::CreateEncoder(const FString & Codec)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161719)

<a id="sym-1161724"></a>

## AVEncoder::__anon9d8a95780111::CloneMediaBuffer

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 15 · function

```
TRefCountPtr<IMFMediaBuffer> AVEncoder::__anon9d8a95780111::CloneMediaBuffer(const TRefCountPtr<IMFMediaBuffer> & Src)
```

AST · строки 15–33

```
17 Объявляет — uint8* SrcByteBuffer = nullptr;
18 Объявляет — DWORD SrcMaxLen = 0;
19 Объявляет — DWORD SrcCurrLen = 0;
20 Вызывает verify(SUCCEEDED(Src->Lock(&SrcByteBuffer, &SrcMaxLen, &SrcCurrLen)))
22 Объявляет — TRefCountPtr<IMFMediaBuffer> Dest;
23 Вызывает verify(SUCCEEDED(MFCreateMemoryBuffer(SrcCurrLen, Dest.GetInitReference())))
25 Объявляет — uint8* DestByteBuffer = nullptr;
26 Вызывает verify(SUCCEEDED(Dest->Lock(&DestByteBuffer, nullptr, nullptr)))
27 Вызывает FMemory::Memcpy(DestByteBuffer, SrcByteBuffer, SrcCurrLen)
28 Вызывает verify(SUCCEEDED(Dest->Unlock()))
29 Вызывает verify(SUCCEEDED(Src->Unlock()))
31 Вызывает verify(SUCCEEDED(Dest->SetCurrentLength(SrcCurrLen)))
32 Возвращает Dest
```

<a id="sym-1161725"></a>

## AVEncoder::FIMFSampleWrapper::CreateSample

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 41 · function

```
bool AVEncoder::FIMFSampleWrapper::CreateSample()
```

AST · строки 41–46

```
43 Записывает в Sample значение nullptr
44 Вызывает CHECK_HR(MFCreateSample(Sample.GetInitReference()))
45 Возвращает true
```

<a id="sym-1161726"></a>

## AVEncoder::FIMFSampleWrapper::GetTime

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 48 · function

```
FTimespan AVEncoder::FIMFSampleWrapper::GetTime() const
```

AST · строки 48–54

```
50 Объявляет — int64 Time;
51 Объявляет — HRESULT hr = Sample->GetSampleTime(&Time);
52 Вызывает verifyf(SUCCEEDED(hr), TEXT("%s"), *GetComErrorDescription(hr))
53 Возвращает Time
```

<a id="sym-1161727"></a>

## AVEncoder::FIMFSampleWrapper::SetTime

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 56 · function

```
void AVEncoder::FIMFSampleWrapper::SetTime(FTimespan Time)
```

AST · строки 56–59

```
58 Вызывает verify(SUCCEEDED(Sample->SetSampleTime(Time.GetTicks())))
```

<a id="sym-1161728"></a>

## AVEncoder::FIMFSampleWrapper::GetDuration

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 61 · function

```
FTimespan AVEncoder::FIMFSampleWrapper::GetDuration() const
```

AST · строки 61–67

```
63 Объявляет — int64 Duration;
64 Объявляет — HRESULT hr = Sample->GetSampleDuration(&Duration);
65 Вызывает verifyf(SUCCEEDED(hr), TEXT("%s"), *GetComErrorDescription(hr))
66 Возвращает Duration
```

<a id="sym-1161729"></a>

## AVEncoder::FIMFSampleWrapper::SetDuration

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 69 · function

```
void AVEncoder::FIMFSampleWrapper::SetDuration(FTimespan Duration)
```

AST · строки 69–72

```
71 Вызывает verify(SUCCEEDED(Sample->SetSampleDuration(Duration.GetTicks())))
```

<a id="sym-1161730"></a>

## AVEncoder::FIMFSampleWrapper::SetIsKeyFrame

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 74 · function

```
void AVEncoder::FIMFSampleWrapper::SetIsKeyFrame()
```

AST · строки 74–77

```
76 Вызывает verify(SUCCEEDED(Sample->SetUINT32(MFSampleExtension_CleanPoint, 1)))
```

<a id="sym-1161731"></a>

## AVEncoder::FIMFSampleWrapper::IsVideoKeyFrame

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 79 · function

```
bool AVEncoder::FIMFSampleWrapper::IsVideoKeyFrame() const
```

AST с фрагментами · строки 79–84

```
81 Фрагмент с неоднозначным синтаксисом — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MediaType == EPacketType::Video && MFGetAttributeUINT32(Sample, MFSampleExtension_CleanPoint, 0) != 0; PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161732"></a>

## AVEncoder::FIMFSampleWrapper::GetBufferCount

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 86 · function

```
int AVEncoder::FIMFSampleWrapper::GetBufferCount() const
```

AST · строки 86–91

```
88 Объявляет — DWORD BufferCount = 0;
89 Вызывает verify(SUCCEEDED(Sample->GetBufferCount(&BufferCount)))
90 Возвращает BufferCount
```

<a id="sym-1161733"></a>

## AVEncoder::FIMFSampleWrapper::Clone

Source/Runtime/AVEncoder/Private/IMFSampleWrapper.cpp, строка 94 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper AVEncoder::FIMFSampleWrapper::Clone() const
```

Границы Ctags с фрагментами · строки 94–131

```
97 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FIMFSampleWrapper Res{ MediaType };
99 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (!Sample)
102 Возвращает Res
105 Вызывает verify(Res.CreateSample())
107 Объявляет — DWORD Flags = 0;
108 Вызывает verify(SUCCEEDED(Sample->GetSampleFlags(&Flags)))
109 Вызывает verify(SUCCEEDED(Res.GetSample()->SetSampleFlags(Flags)))
111 Вызывает Res.SetTime(GetTime())
112 Вызывает Res.SetDuration(GetDuration())
114 Если (IsVideoKeyFrame())
116   Вызывает verify(SUCCEEDED(Res.GetSample()->SetUINT32(MFSampleExtension_CleanPoint, 1)))
119 Объявляет — DWORD BufferCount = GetBufferCount();
121 Цикл — for (DWORD i = 0; i != BufferCount; ++i)
123   Объявляет — TRefCountPtr<IMFMediaBuffer> SrcBuf;
124   Вызывает verify(SUCCEEDED(Sample->GetBufferByIndex(i, SrcBuf.GetInitReference())))
126   Объявляет — TRefCountPtr<IMFMediaBuffer> DestBuf = CloneMediaBuffer(SrcBuf);
127   Вызывает verify(SUCCEEDED(Res.GetSample()->AddBuffer(DestBuf)))
130 Возвращает Res
```

<a id="sym-1161734"></a>

## AVEncoder::GetComErrorDescription

Source/Runtime/AVEncoder/Private/MicrosoftCommon.h, строка 13 · function

```
const FString AVEncoder::GetComErrorDescription(HRESULT Res)
```

AST · строки 13–31

```
15 Объявляет — const uint32 BufSize = 4096;
16 Объявляет — WIDECHAR buffer[4096];
17 Если (::FormatMessageW(FORMAT_MESSAGE_FROM_SYSTEM, nullptr, Res, MAKELANGID(LANG_NEUTRAL, SUBLANG_NEUTRAL), buffer, sizeof(buffer) / sizeof(*buffer), nullptr))
25   Возвращает buffer
27 Иначе
29   Возвращает TEXT("[cannot find error description]")
```

<a id="sym-1161735"></a>

## AVEncoder::DebugSetD3D11ObjectName

Source/Runtime/AVEncoder/Private/VideoCommon.cpp, строка 10 · function

```
void AVEncoder::DebugSetD3D11ObjectName(ID3D11DeviceChild * InD3DObject,const char * InName)
```

AST · строки 10–17

```
12 Объявляет — static GUID _D3DDebugObjectName = { 0x429b8c22, 0x9188, 0x4b0c, {0x87, 0x42, 0xac, 0xb0, 0xbf, 0x85, 0xc2, 0x00} };
13 Если (InD3DObject)
15   Вызывает InD3DObject->SetPrivateData(_D3DDebugObjectName, strlen(InName), InName)
```

<a id="sym-1161736"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AVEncoder/Private/VideoDecoderCommon.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVideoDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1161737"></a>

## AVEncoder::FVideoDecoderFactory::Get

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 27 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoderFactory & AVEncoder::FVideoDecoderFactory::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FVideoDecoderFactory Singleton;
30 Возвращает Singleton
```

<a id="sym-1161738"></a>

## AVEncoder::FVideoDecoderFactory::FVideoDecoderFactory

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 34 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderFactory::FVideoDecoderFactory()
```

AST · строки 34–40

```
36 Если (!bDebugDontRegisterDefaultCodecs)
38   Вызывает RegisterDefaultCodecs()
```

<a id="sym-1161739"></a>

## AVEncoder::FVideoDecoderFactory::~FVideoDecoderFactory

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 42 · function

```
AVEncoder::FVideoDecoderFactory::~FVideoDecoderFactory()
```

AST · строки 42–46

```
44 Вызывает AvailableDecoders.Empty()
45 Вызывает CreateDecoders.Empty()
```

<a id="sym-1161740"></a>

## AVEncoder::FVideoDecoderFactory::Debug_SetDontRegisterDefaultCodecs

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 49 · function

```
void AVEncoder::FVideoDecoderFactory::Debug_SetDontRegisterDefaultCodecs()
```

Выполняет присваивание bDebugDontRegisterDefaultCodecs из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bDebugDontRegisterDefaultCodecs значение true
```

<a id="sym-1161741"></a>

## AVEncoder::FVideoDecoderFactory::Register

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 56 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoderFactory::Register(const FVideoDecoderInfo & InInfo,const CreateDecoderCallback & InCreateEncoder)
```

AST с фрагментами · строки 56–64

```
59 Вызывает AvailableDecoders.Push(InInfo)
60 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AvailableDecoders.Last().ID = NextID.Increment();
62 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CreateDecoders.Push(InCreateEncoder);
```

<a id="sym-1161742"></a>

## AVEncoder::FVideoDecoderFactory::RegisterDefaultCodecs

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 67 · function

```
void AVEncoder::FVideoDecoderFactory::RegisterDefaultCodecs()
```

AST · строки 67–82

```
72 Ветка препроцессора — #if PLATFORM_WINDOWS
73   Вызывает FVideoDecoderH264_Impl::Register(*this)
74   Вызывает FVideoDecoderVP8::Register(*this)
75   Вызывает FVideoDecoderMPEG4::Register(*this)
79 Ветка препроцессора — #if defined(AVENCODER_VIDEO_DECODER_AVAILABLE_H264_DUMMY)
80   Вызывает FVideoDecoderH264_Dummy::Register(*this)
```

<a id="sym-1161743"></a>

## AVEncoder::FVideoDecoderFactory::GetInfo

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 85 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoDecoderFactory::GetInfo(uint32 InID,FVideoDecoderInfo & OutInfo) const
```

AST с фрагментами · строки 85–99

```
88 Цикл — for (int32 Index = 0; Index < AvailableDecoders.Num(); ++Index)
90   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
98 Возвращает false
```

<a id="sym-1161744"></a>

## AVEncoder::FVideoDecoderFactory::Create

Source/Runtime/AVEncoder/Private/VideoDecoderFactory.cpp, строка 102 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoder * AVEncoder::FVideoDecoderFactory::Create(uint32 InID,const FVideoDecoder::FInit & InInit)
```

AST с фрагментами · строки 102–126

```
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoDecoder* Result = nullptr;
107 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (int32 Index = 0;
108 Операция — Index < AvailableDecoders.Num()
108 Фрагмент с неоднозначным синтаксисом — ++Index)
110 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
125 Возвращает Result
```

<a id="sym-1161745"></a>

## AVEncoder::FVideoDecoderInputImpl::~FVideoDecoderInputImpl

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 14 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderInputImpl::~FVideoDecoderInputImpl()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161746"></a>

## AVEncoder::FVideoDecoderInputImpl::FVideoDecoderInputImpl

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 15 · prototype

```
AVEncoder::FVideoDecoderInputImpl::FVideoDecoderInputImpl(const FInputData & InInputData)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161758)

<a id="sym-1161747"></a>

## AVEncoder::FVideoDecoderInputImpl::GetWidth

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 18 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 AVEncoder::FVideoDecoderInputImpl::GetWidth() const
```

AST · строки 18–19

```
19 Возвращает Width
```

<a id="sym-1161748"></a>

## AVEncoder::FVideoDecoderInputImpl::GetHeight

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 20 · function

```
int32 AVEncoder::FVideoDecoderInputImpl::GetHeight() const
```

AST · строки 20–21

```
21 Возвращает Height
```

<a id="sym-1161749"></a>

## AVEncoder::FVideoDecoderInputImpl::GetPTS

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 22 · function

```
int64 AVEncoder::FVideoDecoderInputImpl::GetPTS() const
```

AST · строки 22–23

```
23 Возвращает PTS
```

<a id="sym-1161750"></a>

## AVEncoder::FVideoDecoderInputImpl::GetData

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 24 · function

```
const void * AVEncoder::FVideoDecoderInputImpl::GetData() const
```

AST · строки 24–25

```
25 Возвращает AccessUnit
```

<a id="sym-1161751"></a>

## AVEncoder::FVideoDecoderInputImpl::GetDataSize

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 26 · function

```
int32 AVEncoder::FVideoDecoderInputImpl::GetDataSize() const
```

AST · строки 26–27

```
27 Возвращает AccessUnitSize
```

<a id="sym-1161752"></a>

## AVEncoder::FVideoDecoderInputImpl::IsKeyframe

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 28 · function

```
bool AVEncoder::FVideoDecoderInputImpl::IsKeyframe() const
```

AST · строки 28–29

```
29 Возвращает bIsKeyframe
```

<a id="sym-1161753"></a>

## AVEncoder::FVideoDecoderInputImpl::IsCompleteFrame

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 30 · function

```
bool AVEncoder::FVideoDecoderInputImpl::IsCompleteFrame() const
```

AST · строки 30–31

```
31 Возвращает bIsCompleteFrame
```

<a id="sym-1161754"></a>

## AVEncoder::FVideoDecoderInputImpl::HasMissingFrames

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 32 · function

```
bool AVEncoder::FVideoDecoderInputImpl::HasMissingFrames() const
```

AST · строки 32–33

```
33 Возвращает bMissingFrames
```

<a id="sym-1161755"></a>

## AVEncoder::FVideoDecoderInputImpl::GetRotation

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 34 · function

```
int32 AVEncoder::FVideoDecoderInputImpl::GetRotation() const
```

AST · строки 34–35

```
35 Возвращает Rotation
```

<a id="sym-1161756"></a>

## AVEncoder::FVideoDecoderInputImpl::GetContentType

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 36 · function

```
int32 AVEncoder::FVideoDecoderInputImpl::GetContentType() const
```

AST · строки 36–37

```
37 Возвращает ContentType
```

<a id="sym-1161757"></a>

## AVEncoder::FVideoDecoderInput::Create

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 53 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoDecoderInput> AVEncoder::FVideoDecoderInput::Create(const FInputData & InInputData)
```

AST · строки 53–56

```
55 Возвращает MakeShared<FVideoDecoderInputImpl>(InInputData)
```

<a id="sym-1161758"></a>

## AVEncoder::FVideoDecoderInputImpl::FVideoDecoderInputImpl

Source/Runtime/AVEncoder/Private/VideoDecoderInput.cpp, строка 60 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoDecoderInputImpl::FVideoDecoderInputImpl(const FInputData & InInputData)
```

AST · строки 60–72

```
62 Записывает в AccessUnit значение InInputData.EncodedData
63 Записывает в AccessUnitSize значение InInputData.EncodedDataSize
64 Записывает в PTS значение InInputData.PTS
65 Записывает в Width значение InInputData.Width
66 Записывает в Height значение InInputData.Height
67 Записывает в Rotation значение InInputData.Rotation
68 Записывает в ContentType значение InInputData.ContentType
69 Записывает в bIsKeyframe значение InInputData.bIsKeyframe
70 Записывает в bIsCompleteFrame значение InInputData.bIsComplete
71 Записывает в bMissingFrames значение InInputData.bMissingFrames
```

<a id="sym-1161759"></a>

## AVEncoder::DecoderUtilities::FEventSignal::FEventSignal

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 19 · function

```
AVEncoder::DecoderUtilities::FEventSignal::FEventSignal()
```

AST · строки 19–20

```
19 Инициализирует — : Event(FPlatformProcess::GetSynchEventFromPool(true))
20 Пустое тело функции.
```

<a id="sym-1161760"></a>

## AVEncoder::DecoderUtilities::FEventSignal::FEventSignal

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 23 · prototype

```
AVEncoder::DecoderUtilities::FEventSignal::FEventSignal(const FEventSignal &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1161761"></a>

## AVEncoder::DecoderUtilities::FEventSignal::operator =

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 24 · prototype

```
FEventSignal & AVEncoder::DecoderUtilities::FEventSignal::operator =(const FEventSignal &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1161762"></a>

## AVEncoder::DecoderUtilities::FEventSignal::~FEventSignal

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 26 · function

```
AVEncoder::DecoderUtilities::FEventSignal::~FEventSignal()
```

AST · строки 26–30

```
28 Вызывает Event->Trigger()
29 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1161763"></a>

## AVEncoder::DecoderUtilities::FEventSignal::Wait

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 35 · function

```
void AVEncoder::DecoderUtilities::FEventSignal::Wait()
```

Передаёт управление Event->Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Event->Wait()
```

<a id="sym-1161764"></a>

## AVEncoder::DecoderUtilities::FEventSignal::WaitAndReset

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 43 · function

```
void AVEncoder::DecoderUtilities::FEventSignal::WaitAndReset()
```

AST · строки 43–47

```
45 Вызывает Event->Wait()
46 Вызывает Event->Reset()
```

<a id="sym-1161765"></a>

## AVEncoder::DecoderUtilities::FEventSignal::Signal

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 52 · function

```
void AVEncoder::DecoderUtilities::FEventSignal::Signal()
```

Передаёт управление Event->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Event->Trigger()
```

<a id="sym-1161766"></a>

## AVEncoder::DecoderUtilities::FEventSignal::Reset

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 60 · function

```
void AVEncoder::DecoderUtilities::FEventSignal::Reset()
```

Передаёт управление Event->Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Event->Reset()
```

<a id="sym-1161767"></a>

## AVEncoder::DecoderUtilities::FEventSignal::IsSignaled

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 68 · function

```
bool AVEncoder::DecoderUtilities::FEventSignal::IsSignaled() const
```

Возвращает результат Event->Wait с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Event->Wait(0)
```

<a id="sym-1161768"></a>

## AVEncoder::DecoderUtilities::FEventSignal::WaitTimeout

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 78 · function

```
bool AVEncoder::DecoderUtilities::FEventSignal::WaitTimeout(int64 InMicroSeconds)
```

AST · строки 78–81

```
80 Возвращает Event->Wait(FTimespan::FromMicroseconds((double)InMicroSeconds))
```

<a id="sym-1161769"></a>

## AVEncoder::DecoderUtilities::FEventSignal::WaitTimeoutAndReset

Source/Runtime/AVEncoder/Private/VideoDecoderUtilities.h, строка 88 · function

```
bool AVEncoder::DecoderUtilities::FEventSignal::WaitTimeoutAndReset(int64 InMicroSeconds)
```

AST · строки 88–97

```
90 Вызывает check(InMicroSeconds > 0)
91 Если (Event->Wait(FTimespan::FromMicroseconds((double)InMicroSeconds)))
93   Вызывает Event->Reset()
94   Возвращает true
96 Возвращает false
```

<a id="sym-1161770"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AVEncoder/Private/VideoEncoder.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogVideoEncoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1161771"></a>

## AVEncoder::FVideoEncoder::~FVideoEncoder

Source/Runtime/AVEncoder/Private/VideoEncoder.cpp, строка 11 · function

```
AVEncoder::FVideoEncoder::~FVideoEncoder()
```

AST · строки 11–23

```
15 Перебор — for (auto&& layer : Layers)
17   Если (layer)
19     Вызывает UE_LOGF(LogVideoEncoder, Warning, "Encoder layer may not have been cleaned up!")
20     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1161772"></a>

## AVEncoder::FVideoEncoder::AddLayer

Source/Runtime/AVEncoder/Private/VideoEncoder.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoder::AddLayer(FLayerConfig const & config)
```

AST · строки 26–42

```
29 Если (GetNumLayers() >= GetMaxLayers())
31   Вызывает UE_LOGF(LogVideoEncoder, Error, "Encoder does not support more than %d layers.", GetMaxLayers())
32   Возвращает false
35 Объявляет — auto const newLayer = CreateLayer(Layers.Num(), config);
36 Если (nullptr != newLayer)
38   Вызывает Layers.Push(newLayer)
39   Возвращает true
41 Возвращает false
```

<a id="sym-1161773"></a>

## AVEncoder::FVideoEncoder::GetLayerConfig

Source/Runtime/AVEncoder/Private/VideoEncoder.cpp, строка 45 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoder::FLayerConfig AVEncoder::FVideoEncoder::GetLayerConfig(uint32 layerIdx) const
```

AST с фрагментами · строки 45–57

```
48 Если (layerIdx >= GetNumLayers())
50   Вызывает UE_LOGF(LogVideoEncoder, Error, "FVideoEncoder::GetLayerConfig: Layer index %d out of range.", layerIdx)
51   Возвращает {}
54 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Layers[layerIdx]->GetConfig();
56 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161774"></a>

## AVEncoder::FVideoEncoder::UpdateLayerConfig

Source/Runtime/AVEncoder/Private/VideoEncoder.cpp, строка 61 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoder::UpdateLayerConfig(uint32 layerIdx,FLayerConfig const & config)
```

AST с фрагментами · строки 61–73

```
64 Если (layerIdx >= GetNumLayers())
66   Вызывает UE_LOGF(LogVideoEncoder, Error, "FVideoEncoder::UpdateLayerConfig: Layer index %d out of range.", layerIdx)
67   Завершает вызов без значения
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Layers[layerIdx]->UpdateConfig(config);
72 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161775"></a>

## AVEncoder::FVideoEncoderFactory::Get

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 28 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderFactory & AVEncoder::FVideoEncoderFactory::Get()
```

Границы Ctags · строки 28–45

```
31 Если (!Singleton.bWasSetup)
33   Вызывает ProtectSingleton.Lock()
34   Если (!Singleton.bWasSetup)
36     Записывает в Singleton.bWasSetup значение true
37     Если (!Singleton.bDebugDontRegisterDefaultCodecs)
39       Вызывает Singleton.RegisterDefaultCodecs()
42   Вызывает ProtectSingleton.Unlock()
44 Возвращает Singleton
```

<a id="sym-1161776"></a>

## AVEncoder::FVideoEncoderFactory::Shutdown

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 47 · function

```
void AVEncoder::FVideoEncoderFactory::Shutdown()
```

AST · строки 47–62

```
49 Объявляет — FScopeLock Guard(&ProtectSingleton);
50 Если (Singleton.bWasSetup)
52   Записывает в Singleton.bWasSetup значение false
53   Записывает в Singleton.bDebugDontRegisterDefaultCodecs значение false
54   Вызывает Singleton.AvailableEncoders.Empty()
55   Вызывает Singleton.CreateEncoders.Empty()
58   Ветка препроцессора — #if defined(AVENCODER_VIDEO_ENCODER_AVAILABLE_NVENC)
59     Вызывает FNVENCCommon::Shutdown()
```

<a id="sym-1161777"></a>

## AVEncoder::FVideoEncoderFactory::Debug_SetDontRegisterDefaultCodecs

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 64 · function

```
void AVEncoder::FVideoEncoderFactory::Debug_SetDontRegisterDefaultCodecs()
```

AST · строки 64–68

```
66 Вызывает check(!Singleton.bWasSetup)
67 Записывает в Singleton.bDebugDontRegisterDefaultCodecs значение true
```

<a id="sym-1161778"></a>

## AVEncoder::FVideoEncoderFactory::Register

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 71 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderFactory::Register(const FVideoEncoderInfo & InInfo,const CreateEncoderCallback & InCreateEncoder)
```

AST с фрагментами · строки 71–79

```
74 Вызывает AvailableEncoders.Push(InInfo)
75 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AvailableEncoders.Last().ID = NextID.Increment();
77 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CreateEncoders.Push(InCreateEncoder);
```

<a id="sym-1161779"></a>

## AVEncoder::FVideoEncoderFactory::RegisterDefaultCodecs

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 81 · function

```
void AVEncoder::FVideoEncoderFactory::RegisterDefaultCodecs()
```

AST · строки 81–88

```
84 Ветка препроцессора — #if defined(AVENCODER_VIDEO_ENCODER_AVAILABLE_H264_DUMMY)
85   Вызывает FVideoEncoderH264_Dummy::Register(*this)
```

<a id="sym-1161780"></a>

## AVEncoder::FVideoEncoderFactory::GetInfo

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 91 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderFactory::GetInfo(uint32 InID,FVideoEncoderInfo & OutInfo) const
```

AST с фрагментами · строки 91–107

```
94 Цикл — for (int32 Index = 0; Index < AvailableEncoders.Num(); ++Index)
96   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
106 Возвращает false
```

<a id="sym-1161781"></a>

## AVEncoder::FVideoEncoderFactory::HasEncoderForCodec

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 110 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderFactory::HasEncoderForCodec(ECodecType CodecType) const
```

AST с фрагментами · строки 110–125

```
113 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
124 Возвращает false
```

<a id="sym-1161782"></a>

## AVEncoder::FVideoEncoderFactory::Create

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 128 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FVideoEncoder> AVEncoder::FVideoEncoderFactory::Create(uint32 InID,const FVideoEncoder::FLayerConfig & config)
```

AST · строки 128–179

```
131 Цикл — for (int32 Index = 0; Index < AvailableEncoders.Num(); ++Index)
133   Если (AvailableEncoders[Index].ID == InID)
135     Объявляет — TUniquePtr<FVideoEncoder> Result = CreateEncoders[Index]();
136     Объявляет — TSharedPtr<FVideoEncoderInput> Input;
138     Выбор ветви — switch (RHIGetInterfaceType())
140       Ветка препроцессора — #if PLATFORM_WINDOWS
141         Ветка ERHIInterfaceType::D3D11
142           Записывает в Input значение FVideoEncoderInput::CreateForD3D11(GetID3D11DynamicRHI()->RHIGetDevice(), true, IsRHIDeviceAMD()).ToSharedRef()
143           Выходит из ближайшего цикла или switch — break;
145         Ветка ERHIInterfaceType::D3D12
146           Записывает в Input значение FVideoEncoderInput::CreateForD3D12(GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU(), true, IsRHIDeviceNVIDIA()).ToSharedRef()
147           Выходит из ближайшего цикла или switch — break;
150       Ветка препроцессора — #if PLATFORM_DESKTOP || PLATFORM_UNIX
151         Ветка ERHIInterfaceType::Vulkan
153           Объявляет — IVulkanDynamicRHI* VulkanRHI = GetIVulkanDynamicRHI();
155           Объявляет — AVEncoder::FVulkanDataStruct VulkanData = { VulkanRHI->RHIGetVkInstance(), VulkanRHI->RHIGetVkPhysicalDevice(), VulkanRHI->RHIGetVkDevice() };
162           Записывает в Input значение FVideoEncoderInput::CreateForVulkan(&VulkanData, true).ToSharedRef()
164           Выходит из ближайшего цикла или switch — break;
167       Ветка default
168         Переходит к следующей итерации — continue;
171     Если (Result && Input && Result->Setup(Input.ToSharedRef(), config))
173       Возвращает Result
178 Возвращает nullptr
```

<a id="sym-1161783"></a>

## AVEncoder::FVideoEncoderFactory::Create

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 184 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FVideoEncoder> AVEncoder::FVideoEncoderFactory::Create(uint32 InID,TSharedPtr<FVideoEncoderInput> InInput,const FVideoEncoder::FLayerConfig & config)
```

AST с фрагментами · строки 184–213

```
187 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FVideoEncoder> Result;
189 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
212 Возвращает Result
```

<a id="sym-1161784"></a>

## AVEncoder::FVideoEncoderFactory::Create::__anon0c22ea080102

Source/Runtime/AVEncoder/Private/VideoEncoderFactory.cpp, строка 205 · function

```
AVEncoder::FVideoEncoderFactory::Create::__anon0c22ea080102()
```

Передаёт управление Result.Reset без аргументов. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 205–207

```
206 Вызывает Result.Reset()
```

<a id="sym-1161785"></a>

## GetGUID

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 17 · function

```
FString GetGUID()
```

AST · строки 17–26

```
19 Объявляет — static FGuid id;
20 Если (!id.IsValid())
22   Записывает в id значение FGuid::NewGuid()
25 Возвращает id.ToString()
```

<a id="sym-1161786"></a>

## AVEncoder::FVideoEncoderInput::CreateDummy

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 34 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateDummy(bool bIsResizable)
```

AST · строки 34–45

```
37 Объявляет — TSharedPtr<FVideoEncoderInputImpl> Input = MakeShared<FVideoEncoderInputImpl>();
38 Записывает в Input->bIsResizable значение bIsResizable
40 Если (!Input->SetupForDummy())
42   Вызывает Input.Reset()
44 Возвращает Input
```

<a id="sym-1161787"></a>

## AVEncoder::FVideoEncoderInput::CreateForYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 48 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForYUV420P(uint32 InWidth,uint32 InHeight,bool bIsResizable)
```

AST · строки 48–59

```
51 Объявляет — TSharedPtr<FVideoEncoderInputImpl> Input = MakeShared<FVideoEncoderInputImpl>();
52 Записывает в Input->bIsResizable значение bIsResizable
54 Если (!Input->SetupForYUV420P(InWidth, InHeight))
56   Вызывает Input.Reset()
58 Возвращает Input
```

<a id="sym-1161788"></a>

## AVEncoder::FVideoEncoderInput::CreateForD3D11

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 62 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForD3D11(void * InApplicationD3DDevice,bool bIsResizable,bool IsShared)
```

AST · строки 62–88

```
65 Объявляет — TSharedPtr<FVideoEncoderInputImpl> Input = MakeShared<FVideoEncoderInputImpl>();
67 Ветка препроцессора — #if PLATFORM_WINDOWS
68   Записывает в Input->bIsResizable значение bIsResizable
70   Если (IsShared)
72     Если (!Input->SetupForD3D11Shared(static_cast<ID3D11Device*>(InApplicationD3DDevice)))
74       Вызывает Input.Reset()
77   Иначе
79     Если (!Input->SetupForD3D11(static_cast<ID3D11Device*>(InApplicationD3DDevice)))
81       Вызывает Input.Reset()
87 Возвращает Input
```

<a id="sym-1161789"></a>

## AVEncoder::FVideoEncoderInput::CreateForD3D12

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 92 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForD3D12(void * InApplicationD3DDevice,bool bIsResizable,bool IsShared)
```

AST · строки 92–118

```
95 Объявляет — TSharedPtr<FVideoEncoderInputImpl> Input = MakeShared<FVideoEncoderInputImpl>();
97 Ветка препроцессора — #if PLATFORM_WINDOWS
98   Записывает в Input->bIsResizable значение bIsResizable
100   Если (IsShared)
102     Если (!Input->SetupForD3D12Shared(static_cast<ID3D12Device*>(InApplicationD3DDevice)))
104       Вызывает Input.Reset()
107   Иначе
109     Если (!Input->SetupForD3D12(static_cast<ID3D12Device*>(InApplicationD3DDevice)))
111       Вызывает Input.Reset()
117 Возвращает Input
```

<a id="sym-1161790"></a>

## AVEncoder::FVideoEncoderInput::CreateForCUDA

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 121 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForCUDA(void * InApplicationContext,bool bIsResizable)
```

AST · строки 121–132

```
124 Объявляет — TSharedPtr<FVideoEncoderInputImpl> Input = MakeShared<FVideoEncoderInputImpl>();
125 Записывает в Input->bIsResizable значение bIsResizable
127 Если (!Input->SetupForCUDA(reinterpret_cast<CUcontext>(InApplicationContext)))
129   Вызывает Input.Reset()
131 Возвращает Input
```

<a id="sym-1161791"></a>

## AVEncoder::FVideoEncoderInput::CreateForVulkan

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 136 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForVulkan(void * InApplicationVulkanData,bool bIsResizable)
```

AST с фрагментами · строки 136–154

```
139 Объявляет — TSharedPtr<FVideoEncoderInputImpl> Input = MakeShared<FVideoEncoderInputImpl>();
140 Записывает в Input->bIsResizable значение bIsResizable
142 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FVulkanDataStruct* VulkanData = static_cast<FVulkanDataStruct*>(InApplicationVulkanData);
144 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!Input->SetupForVulkan(VulkanData->VulkanInstance, VulkanData->VulkanPhysicalDevice, VulkanData->VulkanDevice))
148 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { Input.Reset()
```

<a id="sym-1161792"></a>

## AVEncoder::FVideoEncoderInput::SetMaxNumBuffers

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 158 · function

```
void AVEncoder::FVideoEncoderInput::SetMaxNumBuffers(uint32 InMaxNumBuffers)
```

Выполняет присваивание MaxNumBuffers из InMaxNumBuffers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в MaxNumBuffers значение InMaxNumBuffers
```

<a id="sym-1161793"></a>

## AVEncoder::FVideoEncoderInputImpl::~FVideoEncoderInputImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 170 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderInputImpl::~FVideoEncoderInputImpl()
```

AST · строки 170–184

```
173 Объявляет — FScopeLock Guard(&ProtectFrames);
174 Если (ActiveFrames.Num() > 0)
176   Вызывает UE_LOGF(LogVideoEncoder, Error, "There are still %d active input frames.", ActiveFrames.Num())
179 Вызывает check(ActiveFrames.Num() == 0)
181 Ветка препроцессора — #if PLATFORM_WINDOWS
```

<a id="sym-1161794"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForDummy

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 187 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderInputImpl::SetupForDummy()
```

AST с фрагментами · строки 187–193

```
189 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::Undefined;
191 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1161795"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 195 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForYUV420P(uint32 InWidth,uint32 InHeight)
```

AST с фрагментами · строки 195–206

```
197 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::YUV420P;
199 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FrameInfoYUV420P.StrideY = InWidth;
201 Записывает в FrameInfoYUV420P.StrideU значение (InWidth + 1) / 2
202 Записывает в FrameInfoYUV420P.StrideV значение (InWidth + 1) / 2
204 Вызывает CollectAvailableEncoders()
205 Возвращает true
```

<a id="sym-1161796"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D11

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 208 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D11(void * InApplicationD3DDevice)
```

AST · строки 208–257

```
210 Ветка препроцессора — #if PLATFORM_WINDOWS
211   Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
212   Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
214   Объявляет — HRESULT Result = static_cast<ID3D11Device*>(InApplicationD3DDevice)->QueryInterface(__uuidof(IDXGIDevice), (void**)DXGIDevice.GetInitReference());
215   Если (Result != S_OK)
217     Вызывает UE_LOGF(LogVideoEncoder, Error, "ID3D11Device::QueryInterface() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
218     Возвращает false
220   Иначе
220     Если ((Result = DXGIDevice->GetAdapter(Adapter.GetInitReference())) != S_OK)
222       Вызывает UE_LOGF(LogVideoEncoder, Error, "DXGIDevice::GetAdapter() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
223       Возвращает false
226   Объявляет — uint32 DeviceFlags = 0;
227   Объявляет — D3D_FEATURE_LEVEL FeatureLevel = D3D_FEATURE_LEVEL_11_0;
228   Объявляет — D3D_FEATURE_LEVEL ActualFeatureLevel;
230   Если ((Result = D3D11CreateDevice( Adapter, D3D_DRIVER_TYPE_UNKNOWN, NULL, DeviceFlags, &FeatureLevel, 1, D3D11_SDK_VERSION, FrameInfoD3D.EncoderDeviceD3D11.GetInitReference(), &ActualFeatureLevel, FrameInfoD3D.EncoderDeviceContextD3D11.GetInitReference())) != S_OK)
242     Вызывает UE_LOGF(LogVideoEncoder, Error, "D3D11CreateDevice() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
243     Возвращает false
245   Вызывает DEBUG_SET_D3D11_OBJECT_NAME(FrameInfoD3D.EncoderDeviceD3D11, "FVideoEncoderInputImpl")
246   Вызывает DEBUG_SET_D3D11_OBJECT_NAME(FrameInfoD3D.EncoderDeviceContextD3D11, "FVideoEncoderInputImpl")
248   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::D3D11_R8G8B8A8_UNORM;
250   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectAvailableEncoders();
253   Возвращает true
256 Возвращает false
```

<a id="sym-1161797"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D11Shared

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 259 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D11Shared(void * InApplicationD3DDevice)
```

AST · строки 259–309

```
261 Ветка препроцессора — #if PLATFORM_WINDOWS
263   Объявляет — TRefCountPtr<IDXGIDevice> DXGIDevice;
264   Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
266   Объявляет — HRESULT Result = static_cast<ID3D11Device*>(InApplicationD3DDevice)->QueryInterface(__uuidof(IDXGIDevice), (void**)DXGIDevice.GetInitReference());
267   Если (Result != S_OK)
269     Вызывает UE_LOGF(LogVideoEncoder, Error, "ID3D11Device::QueryInterface() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
270     Возвращает false
272   Иначе
272     Если ((Result = DXGIDevice->GetAdapter(Adapter.GetInitReference())) != S_OK)
274       Вызывает UE_LOGF(LogVideoEncoder, Error, "DXGIDevice::GetAdapter() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
275       Возвращает false
278   Объявляет — uint32 DeviceFlags = 0;
279   Объявляет — D3D_FEATURE_LEVEL FeatureLevel = D3D_FEATURE_LEVEL_11_1;
280   Объявляет — D3D_FEATURE_LEVEL ActualFeatureLevel;
282   Если ((Result = D3D11CreateDevice( Adapter, D3D_DRIVER_TYPE_UNKNOWN, NULL, DeviceFlags, &FeatureLevel, 1, D3D11_SDK_VERSION, FrameInfoD3D.EncoderDeviceD3D11.GetInitReference(), &ActualFeatureLevel, FrameInfoD3D.EncoderDeviceContextD3D11.GetInitReference())) != S_OK)
294     Вызывает UE_LOGF(LogVideoEncoder, Error, "D3D11CreateDevice() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
295     Возвращает false
297   Вызывает DEBUG_SET_D3D11_OBJECT_NAME(FrameInfoD3D.EncoderDeviceD3D11, "FVideoEncoderInputImpl")
298   Вызывает DEBUG_SET_D3D11_OBJECT_NAME(FrameInfoD3D.EncoderDeviceContextD3D11, "FVideoEncoderInputImpl")
300   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::D3D11_R8G8B8A8_UNORM;
302   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectAvailableEncoders();
305   Возвращает true
308 Возвращает false
```

<a id="sym-1161798"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D12

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 311 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D12(void * InApplicationD3DDevice)
```

AST · строки 311–349

```
313 Ветка препроцессора — #if PLATFORM_WINDOWS
315   Объявляет — LUID AdapterLuid = static_cast<ID3D12Device*>(InApplicationD3DDevice)->GetAdapterLuid();
316   Объявляет — TRefCountPtr<IDXGIFactory4> DXGIFactory;
317   Объявляет — HRESULT Result;
318   Если ((Result = CreateDXGIFactory(IID_PPV_ARGS(DXGIFactory.GetInitReference()))) != S_OK)
320     Вызывает UE_LOGF(LogVideoEncoder, Error, "CreateDXGIFactory() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
321     Возвращает false
324   Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
325   Если ((Result = DXGIFactory->EnumAdapterByLuid(AdapterLuid, IID_PPV_ARGS(Adapter.GetInitReference()))) != S_OK)
327     Вызывает UE_LOGF(LogVideoEncoder, Error, "DXGIFactory::EnumAdapterByLuid() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
328     Возвращает false
331   Объявляет — uint32 DeviceFlags = 0;
332   Объявляет — D3D_FEATURE_LEVEL FeatureLevel = D3D_FEATURE_LEVEL_12_0;
333   Если ((Result = D3D12CreateDevice(Adapter, FeatureLevel, IID_PPV_ARGS(FrameInfoD3D.EncoderDeviceD3D12.GetInitReference()))) != S_OK)
335     Вызывает UE_LOGF(LogVideoEncoder, Error, "D3D11CreateDevice() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
336     Возвращает false
339   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::D3D12_R8G8B8A8_UNORM;
341   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectAvailableEncoders();
344   Возвращает true
348 Возвращает false
```

<a id="sym-1161799"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D12Shared

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 351 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D12Shared(void * InApplicationD3DDevice)
```

AST · строки 351–411

```
353 Ветка препроцессора — #if PLATFORM_WINDOWS
355   Объявляет — LUID AdapterLuid = static_cast<ID3D12Device*>(InApplicationD3DDevice)->GetAdapterLuid();
356   Объявляет — TRefCountPtr<IDXGIFactory4> DXGIFactory;
357   Объявляет — HRESULT Result;
358   Если ((Result = CreateDXGIFactory(IID_PPV_ARGS(DXGIFactory.GetInitReference()))) != S_OK)
360     Вызывает UE_LOGF(LogVideoEncoder, Error, "CreateDXGIFactory() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
361     Возвращает false
364   Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
365   Если ((Result = DXGIFactory->EnumAdapterByLuid(AdapterLuid, IID_PPV_ARGS(Adapter.GetInitReference()))) != S_OK)
367     Вызывает UE_LOGF(LogVideoEncoder, Error, "DXGIFactory::EnumAdapterByLuid() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
368     Возвращает false
371   Объявляет — uint32 DeviceFlags = 0;
372   Объявляет — D3D_FEATURE_LEVEL FeatureLevel = D3D_FEATURE_LEVEL_11_1;
373   Объявляет — D3D_FEATURE_LEVEL ActualFeatureLevel;
374   Если ((Result = D3D11CreateDevice( Adapter, D3D_DRIVER_TYPE_UNKNOWN, NULL, DeviceFlags, &FeatureLevel, 1, D3D11_SDK_VERSION, FrameInfoD3D.EncoderDeviceD3D11.GetInitReference(), &ActualFeatureLevel, FrameInfoD3D.EncoderDeviceContextD3D11.GetInitReference())) != S_OK)
386     Вызывает UE_LOGF(LogVideoEncoder, Error, "D3D11CreateDevice() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
387     Возвращает false
390   Если (ActualFeatureLevel != D3D_FEATURE_LEVEL_11_1)
392     Вызывает UE_LOGF(LogVideoEncoder, Error, "D3D11CreateDevice() - failed to create device w/ feature level 11.1 - needed to encode textures from D3D12.")
393     Вызывает FrameInfoD3D.EncoderDeviceD3D11.SafeRelease()
394     Вызывает FrameInfoD3D.EncoderDeviceContextD3D11.SafeRelease()
395     Возвращает false
398   Вызывает DEBUG_SET_D3D11_OBJECT_NAME(FrameInfoD3D.EncoderDeviceD3D11, "FVideoEncoderInputImpl")
399   Вызывает DEBUG_SET_D3D11_OBJECT_NAME(FrameInfoD3D.EncoderDeviceContextD3D11, "FVideoEncoderInputImpl")
401   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::D3D11_R8G8B8A8_UNORM;
403   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectAvailableEncoders();
406   Возвращает true
410 Возвращает false
```

<a id="sym-1161800"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForCUDA

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 414 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForCUDA(void * InApplicationContext)
```

AST · строки 414–424

```
416 Записывает в FrameInfoCUDA.EncoderContextCUDA значение static_cast<CUcontext>(InApplicationContext)
418 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameFormat = EVideoFrameFormat::CUDA_R8G8B8A8_UNORM;
420 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectAvailableEncoders();
423 Возвращает true
```

<a id="sym-1161801"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForVulkan

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 427 · function

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForVulkan(VkInstance InApplicationVulkanInstance,VkPhysicalDevice InApplicationVulkanPhysicalDevice,VkDevice InApplicationVulkanDevice)
```

AST с фрагментами · строки 427–439

```
429 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrameInfoVulkan.VulkanInstance = InApplicationVulkanInstance;
431 Записывает в FrameInfoVulkan.VulkanPhysicalDevice значение InApplicationVulkanPhysicalDevice
432 Записывает в FrameInfoVulkan.VulkanDevice значение InApplicationVulkanDevice
434 Записывает в FrameFormat значение EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM
435 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CollectAvailableEncoders();
438 Возвращает true
```

<a id="sym-1161802"></a>

## AVEncoder::FVideoEncoderInputImpl::CollectAvailableEncoders

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 444 · function

```
void AVEncoder::FVideoEncoderInputImpl::CollectAvailableEncoders()
```

AST с фрагментами · строки 444–456

```
446 Вызывает AvailableEncoders.Empty()
447 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
455 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161803"></a>

## AVEncoder::FVideoEncoderInputImpl::GetAvailableEncoders

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 459 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FVideoEncoderInfo> & AVEncoder::FVideoEncoderInputImpl::GetAvailableEncoders()
```

Границы Ctags · строки 459–463

```
462 Возвращает AvailableEncoders
```

<a id="sym-1161804"></a>

## AVEncoder::FVideoEncoderInputImpl::IsUserManagedFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 468 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoderInputImpl::IsUserManagedFrame(const FVideoEncoderInputFrame * InBuffer) const
```

AST · строки 468–481

```
471 Объявляет — const FVideoEncoderInputFrameImpl* Frame = static_cast<const FVideoEncoderInputFrameImpl*>(InBuffer);
472 Объявляет — FScopeLock Guard(&ProtectFrames);
473 Цикл — for (int32 Index = UserManagedFrames.Num() - 1; Index >= 0; --Index)
475   Если (UserManagedFrames[Index].Key == Frame)
477     Возвращает true
480 Возвращает false
```

<a id="sym-1161805"></a>

## AVEncoder::FVideoEncoderInputImpl::CreateBuffer

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 485 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInputImpl::CreateBuffer(OnFrameReleasedCallback InOnFrameReleased)
```

AST · строки 485–495

```
488 Объявляет — FVideoEncoderInputFrameImpl* Frame = CreateFrame();
489 Если (Frame)
491   Объявляет — FScopeLock Guard(&ProtectFrames);
492   Вызывает UserManagedFrames.Emplace(Frame, MoveTemp(InOnFrameReleased))
494 Возвращает Frame
```

<a id="sym-1161806"></a>

## AVEncoder::FVideoEncoderInputImpl::DestroyBuffer

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 499 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputImpl::DestroyBuffer(FVideoEncoderInputFrame * InBuffer)
```

AST · строки 499–517

```
502 Объявляет — FVideoEncoderInputFrameImpl* Frame = static_cast<FVideoEncoderInputFrameImpl*>(InBuffer);
503 Объявляет — FScopeLock Guard(&ProtectFrames);
504 Объявляет — bool bAnythingRemoved = false;
505 Цикл — for (int32 Index = UserManagedFrames.Num() - 1; Index >= 0; --Index)
507   Если (UserManagedFrames[Index].Key == Frame)
509     Вызывает UserManagedFrames.RemoveAt(Index)
510     Записывает в bAnythingRemoved значение true
513 Если (bAnythingRemoved)
515   Операция — delete Frame
```

<a id="sym-1161807"></a>

## AVEncoder::FVideoEncoderInputImpl::ObtainInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 522 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FVideoEncoderInputFrame> AVEncoder::FVideoEncoderInputImpl::ObtainInputFrame()
```

AST с фрагментами · строки 522–556

```
525 Объявляет — TSharedPtr<FVideoEncoderInputFrameImpl> Frame;
526 Объявляет — FScopeLock Guard(&ProtectFrames);
528 Если (!AvailableFrames.IsEmpty())
531   Вызывает AvailableFrames.Dequeue(Frame)
534 Иначе
536   Записывает в Frame значение MakeShareable(CreateFrame())
537   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_LOGF(LogVideoEncoder, Verbose, "Created new frame total frames: %d", NumBuffers);
539   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
543 Вызывает ActiveFrames.Push(Frame)
545 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frame->SetFrameID(NextFrameID++);
548 Если (NextFrameID == 0)
550   Операция — ++NextFrameID
553 Вызывает Frame->Obtain()
554 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Frame;
```

<a id="sym-1161808"></a>

## AVEncoder::FVideoEncoderInputImpl::CreateFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 558 · function

```
FVideoEncoderInputFrameImpl * AVEncoder::FVideoEncoderInputImpl::CreateFrame()
```

AST с фрагментами · строки 558–589

```
560 Объявляет — FVideoEncoderInputFrameImpl* Frame = new FVideoEncoderInputFrameImpl(this);
561 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NumBuffers++;
563 Выбор ветви — switch (FrameFormat)
565   Ветка EVideoFrameFormat::Undefined
566     Вызывает UE_LOGF(LogVideoEncoder, Error, "Got undefined frame format!")
567     Выходит из ближайшего цикла или switch — break;
568   Ветка EVideoFrameFormat::YUV420P
569     Вызывает SetupFrameYUV420P(Frame)
570     Выходит из ближайшего цикла или switch — break;
571   Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
572     Вызывает SetupFrameD3D11(Frame)
573     Выходит из ближайшего цикла или switch — break;
574   Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
575     Вызывает SetupFrameD3D12(Frame)
576     Выходит из ближайшего цикла или switch — break;
577   Ветка EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM
578     Вызывает SetupFrameVulkan(Frame)
579     Выходит из ближайшего цикла или switch — break;
580   Ветка EVideoFrameFormat::CUDA_R8G8B8A8_UNORM
581     Вызывает SetupFrameCUDA(Frame)
582     Выходит из ближайшего цикла или switch — break;
583   Ветка default
584     Вызывает check(false)
585     Выходит из ближайшего цикла или switch — break;
587 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Frame;
```

<a id="sym-1161809"></a>

## AVEncoder::FVideoEncoderInputImpl::ReleaseInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 592 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputImpl::ReleaseInputFrame(FVideoEncoderInputFrame * InFrame)
```

AST с фрагментами · строки 592–641

```
595 Объявляет — FVideoEncoderInputFrameImpl* InFrameImpl = static_cast<FVideoEncoderInputFrameImpl*>(InFrame);
597 Объявляет — FScopeLock Guard(&ProtectFrames);
599 Перебор — for (const UserManagedFrame& Frame : UserManagedFrames)
601   Если (Frame.Key == InFrameImpl)
603     Вызывает Frame.Value(InFrameImpl)
604     Завершает вызов без значения
608 Объявляет — TSharedPtr<FVideoEncoderInputFrameImpl>* InFramePtrPtr = ActiveFrames.FindByPredicate([InFrameImpl](TSharedPtr<FVideoEncoderInputFrameImpl> ActiveFrame) { return ActiveFrame.Get() == InFrameImpl; });
609 Если (!InFramePtrPtr)
612   Завершает вызов без значения
615 Объявляет — TSharedPtr<FVideoEncoderInputFrameImpl> InFramePtr = *InFramePtrPtr;
616 Объявляет — int32 NumRemoved = ActiveFrames.Remove(InFramePtr);
617 Вызывает check(NumRemoved == 1)
618 Если (NumRemoved > 0)
621   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (InFrame->GetFormat() != FrameFormat)
624   Вызывает ProtectFrames.Unlock()
625   Операция — NumBuffers--
626   Вызывает UE_LOGF(LogVideoEncoder, Verbose, "Deleted buffer (format mismatch) total remaining: %d", NumBuffers)
627   Завершает вызов без значения
630   Если (!AvailableFrames.IsEmpty() && NumBuffers > MaxNumBuffers)
632     Вызывает ProtectFrames.Unlock()
633     Операция — NumBuffers--
634     Вызывает UE_LOGF(LogVideoEncoder, Verbose, "Deleted buffer (too many) total frames: %d", NumBuffers)
635     Завершает вызов без значения
637   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AvailableFrames.Enqueue(InFramePtr);
```

<a id="sym-1161810"></a>

## AVEncoder::FVideoEncoderInputImpl::ReleaseInputFrame::__anond3ee2dc00102

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 608 · function

```
AVEncoder::FVideoEncoderInputImpl::ReleaseInputFrame::__anond3ee2dc00102(TSharedPtr<FVideoEncoderInputFrameImpl> ActiveFrame)
```

Лямбда AST · строки 608–608

```
608 Захват лямбды — [InFrameImpl]
608 Возвращает ActiveFrame.Get() == InFrameImpl
```

<a id="sym-1161811"></a>

## AVEncoder::FVideoEncoderInputImpl::Flush

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 643 · function

```
void AVEncoder::FVideoEncoderInputImpl::Flush()
```

AST с фрагментами · строки 643–650

```
645 Объявляет — FScopeLock ScopeLock(&ProtectFrames);
646 Вызывает AvailableFrames.Empty()
647 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NumBuffers = 0;
649 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161812"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 653 · function

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameYUV420P(FVideoEncoderInputFrameImpl * Frame)
```

AST с фрагментами · строки 653–663

```
655 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frame->SetFormat(EVideoFrameFormat::YUV420P);
657 Объявляет — FVideoEncoderInputFrame::FYUV420P& YUV420P = Frame->GetYUV420P();
658 Записывает в YUV420P.StrideY значение FrameInfoYUV420P.StrideY
659 Записывает в YUV420P.StrideU значение FrameInfoYUV420P.StrideU
660 Записывает в YUV420P.StrideV значение FrameInfoYUV420P.StrideV
661 Записывает в YUV420P.Data[0] значение YUV420P.Data[1] = YUV420P.Data[2] = nullptr
662 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161813"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D11

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 665 · function

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D11(FVideoEncoderInputFrameImpl * Frame)
```

AST с фрагментами · строки 665–675

```
667 Ветка препроцессора — #if PLATFORM_WINDOWS
668   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frame->SetFormat(FrameFormat);
671   Объявляет — FVideoEncoderInputFrame::FD3D11& Data = Frame->GetD3D11();
672   Записывает в Data.EncoderDevice значение FrameInfoD3D.EncoderDeviceD3D11
673   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161814"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D12

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 677 · function

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D12(FVideoEncoderInputFrameImpl * Frame)
```

AST с фрагментами · строки 677–695

```
679 Ветка препроцессора — #if PLATFORM_WINDOWS
680   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frame->SetFormat(FrameFormat);
683   Если (FrameFormat == EVideoFrameFormat::D3D11_R8G8B8A8_UNORM)
685     Объявляет — FVideoEncoderInputFrame::FD3D11& Data = Frame->GetD3D11();
686     Записывает в Data.EncoderDevice значение FrameInfoD3D.EncoderDeviceD3D11
688   Иначе
690     Объявляет — FVideoEncoderInputFrame::FD3D12& Data = Frame->GetD3D12();
691     Записывает в Data.EncoderDevice значение FrameInfoD3D.EncoderDeviceD3D12
693   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161815"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameVulkan

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 697 · function

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameVulkan(FVideoEncoderInputFrameImpl * Frame)
```

AST с фрагментами · строки 697–707

```
699 Ветка препроцессора — #if PLATFORM_DESKTOP && !PLATFORM_APPLE
700   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frame->SetFormat(FrameFormat);
703   Объявляет — FVideoEncoderInputFrame::FVulkan& Data = Frame->GetVulkan();
704   Записывает в Data.EncoderDevice значение FrameInfoVulkan.VulkanDevice
705   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161816"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameCUDA

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 709 · function

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameCUDA(FVideoEncoderInputFrameImpl * Frame)
```

AST с фрагментами · строки 709–717

```
711 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Frame->SetFormat(FrameFormat);
714 Объявляет — FVideoEncoderInputFrame::FCUDA& Data = Frame->GetCUDA();
715 Записывает в Data.EncoderDevice значение FrameInfoCUDA.EncoderContextCUDA
716 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161817"></a>

## AVEncoder::FVideoEncoderInputImpl::GetD3D11EncoderDevice

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 722 · function

```
TRefCountPtr<ID3D11Device> AVEncoder::FVideoEncoderInputImpl::GetD3D11EncoderDevice() const
```

AST · строки 722–725

```
724 Возвращает FrameInfoD3D.EncoderDeviceD3D11
```

<a id="sym-1161818"></a>

## AVEncoder::FVideoEncoderInputImpl::GetD3D12EncoderDevice

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 727 · function

```
TRefCountPtr<ID3D12Device> AVEncoder::FVideoEncoderInputImpl::GetD3D12EncoderDevice() const
```

AST · строки 727–730

```
729 Возвращает FrameInfoD3D.EncoderDeviceD3D12
```

<a id="sym-1161819"></a>

## AVEncoder::FVideoEncoderInputImpl::GetCUDAEncoderContext

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 733 · function

```
CUcontext AVEncoder::FVideoEncoderInputImpl::GetCUDAEncoderContext() const
```

AST · строки 733–736

```
735 Возвращает FrameInfoCUDA.EncoderContextCUDA
```

<a id="sym-1161820"></a>

## AVEncoder::FVideoEncoderInputImpl::GetVulkanEncoderDevice

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 739 · function

```
void * AVEncoder::FVideoEncoderInputImpl::GetVulkanEncoderDevice() const
```

AST · строки 739–742

```
741 Возвращает (void*)&FrameInfoVulkan
```

<a id="sym-1161821"></a>

## AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 747 · function

```
AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame()
```

AST · строки 747–759

```
748 Инициализирует — : FrameID(0) , TimestampUs(0) , TimestampRTP(0) , NumReferences(0) , Width(0) , Height(0) , bFreeYUV420PData(false) PRAGMA_DISABLE_DEPRECATION_WARNINGS , Format(EVideoFrameFormat::Undefined)
758 Пустое тело функции.
```

<a id="sym-1161822"></a>

## AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 762 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame(const FVideoEncoderInputFrame & CloneFrom)
```

AST с фрагментами · строки 762–795

```
764 Инициализирует — : FrameID(CloneFrom.FrameID) , TimestampUs(CloneFrom.TimestampUs) , TimestampRTP(CloneFrom.TimestampRTP) , NumReferences(0) , Width(CloneFrom.Width) , Height(CloneFrom.Height) , bFreeYUV420PData(false) , Format(CloneFrom.Format)
773 Ветка препроцессора — #if PLATFORM_WINDOWS
774   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS D3D11.EncoderDevice = CloneFrom.D3D11.EncoderDevice;
776   Записывает в D3D11.Texture значение CloneFrom.D3D11.Texture
777   Если ((D3D11.EncoderTexture = CloneFrom.D3D11.EncoderTexture) != nullptr)
779     Вызывает D3D11.EncoderTexture->AddRef()
782   Записывает в D3D12.EncoderDevice значение CloneFrom.D3D12.EncoderDevice
783   Записывает в D3D12.Texture значение CloneFrom.D3D12.Texture
784   Если ((D3D12.EncoderTexture = CloneFrom.D3D12.EncoderTexture) != nullptr)
786     Вызывает D3D12.EncoderTexture->AddRef()
788   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
791 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS CUDA.EncoderDevice = CloneFrom.CUDA.EncoderDevice;
793 Записывает в CUDA.EncoderTexture значение CloneFrom.CUDA.EncoderTexture
794 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161823"></a>

## AVEncoder::FVideoEncoderInputFrame::~FVideoEncoderInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 797 · function

```
AVEncoder::FVideoEncoderInputFrame::~FVideoEncoderInputFrame()
```

AST с фрагментами · строки 797–891

```
799 Если (bFreeYUV420PData)
801   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS delete[]
802   Операция — YUV420P.Data[0]
803   Операция — delete[] YUV420P.Data[1]
804   Операция — delete[] YUV420P.Data[2]
805   Записывает в YUV420P.Data[0] значение YUV420P.Data[1] = YUV420P.Data[2] = nullptr
806   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bFreeYUV420PData = false;
810 Ветка препроцессора — #if PLATFORM_WINDOWS
811   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
830   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (D3D11.SharedHandle)
833   Вызывает CloseHandle(D3D11.SharedHandle)
834   Записывает в D3D11.SharedHandle значение nullptr
836   Если (D3D11.Texture && OnReleaseD3D11Texture)
838     Вызывает OnReleaseD3D11Texture(D3D11.Texture)
840   Если (D3D12.EncoderTexture)
843     Объявляет — auto NumRef = D3D12.EncoderTexture->AddRef();
844     Если (NumRef > 2)
846       Вызывает UE_LOGF(LogVideoEncoder, Warning, "VideoEncoderFame - D3D12 input texture still holds %d references.", NumRef)
849     Вызывает D3D12.EncoderTexture->Release()
850     Вызывает D3D12.EncoderTexture->Release()
851     Записывает в D3D12.EncoderTexture значение nullptr
853   Если (D3D12.Texture && OnReleaseD3D12Texture)
855     Вызывает OnReleaseD3D12Texture(D3D12.Texture)
856     Записывает в D3D12.Texture значение nullptr
858   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // D3D12 specific handle atm PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CUDA.SharedHandle)
864   Вызывает CloseHandle(CUDA.SharedHandle)
865   Записывает в CUDA.SharedHandle значение nullptr
867   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
870 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (CUDA.EncoderTexture)
873 Вызывает OnReleaseCUDATexture(CUDA.EncoderTexture)
874 Записывает в CUDA.EncoderTexture значение nullptr
876 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
878 Ветка препроцессора — #if PLATFORM_DESKTOP && !PLATFORM_APPLE
879   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Vulkan.EncoderTexture != VK_NULL_HANDLE)
882   Вызывает OnReleaseVulkanTexture(Vulkan.EncoderTexture)
885   Если (Vulkan.EncoderSurface)
887     Вызывает OnReleaseVulkanSurface(Vulkan.EncoderSurface)
889   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161824"></a>

## AVEncoder::FVideoEncoderInputFrame::AllocateYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 893 · function

```
void AVEncoder::FVideoEncoderInputFrame::AllocateYUV420P()
```

AST с фрагментами · строки 893–907

```
895 Если (!bFreeYUV420PData)
897   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS YUV420P.StrideY = Width;
899   Записывает в YUV420P.StrideU значение (Width + 1) / 2
900   Записывает в YUV420P.StrideV значение (Width + 1) / 2
900   Операция — ;
901   Записывает в YUV420P.Data[0] значение new uint8[Height * YUV420P.StrideY]
902   Записывает в YUV420P.Data[1] значение new uint8[(Height + 1) / 2 * YUV420P.StrideU]
903   Записывает в YUV420P.Data[2] значение new uint8[(Height + 1) / 2 * YUV420P.StrideV]
904   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bFreeYUV420PData = true;
```

<a id="sym-1161825"></a>

## AVEncoder::FVideoEncoderInputFrame::SetYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 909 · function

```
void AVEncoder::FVideoEncoderInputFrame::SetYUV420P(const uint8 * InDataY,const uint8 * InDataU,const uint8 * InDataV,uint32 InStrideY,uint32 InStrideU,uint32 InStrideV)
```

AST с фрагментами · строки 909–933

```
911 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161826"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 939 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrame::SetTexture(ID3D11Texture2D * InTexture,FReleaseD3D11TextureCallback InOnReleaseTexture)
```

AST с фрагментами · строки 939–985

```
942 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
975 Операция — else { PRAGMA_DISABLE_DEPRECATION_WARNINGS DEBUG_SET_D3D11_OBJECT_NAME(D3D11.EncoderTexture, "FVideoEncoderInputFrame::SetTexture()")
979 Записывает в D3D11.Texture значение InTexture
980 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OnReleaseD3D11Texture = InOnReleaseTexture;
```

<a id="sym-1161827"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 988 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrame::SetTexture(ID3D12Resource * InTexture,FReleaseD3D12TextureCallback InOnReleaseTexture)
```

AST с фрагментами · строки 988–1056

```
991 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1015 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
1021 Операция — else { TRefCountPtr <ID3D11Device1> Device1
1024 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if ((Result = D3D11.EncoderDevice->QueryInterface(IID_PPV_ARGS(Device1.GetInitReference()))) != S_OK)
1026 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { UE_LOGF(LogVideoEncoder, Error, "ID3D11Device::QueryInterface() failed 0x%X - %ls.", Result, *GetComErrorDescription(Result))
```

<a id="sym-1161828"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1060 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrame::SetTexture(CUarray InTexture,EUnderlyingRHI UnderlyingRHI,void * SharedHandle,FReleaseCUDATextureCallback InOnReleaseTexture)
```

AST с фрагментами · строки 1060–1078

```
1063 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161829"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1083 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrame::SetTexture(VkImage InTexture,FReleaseVulkanTextureCallback InOnReleaseTexture)
```

AST с фрагментами · строки 1083–1099

```
1086 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161830"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1102 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrame::SetTexture(VkImage InTexture,VkDeviceMemory InTextureDeviceMemory,uint64 InTextureMemorySize,FReleaseVulkanTextureCallback InOnReleaseTexture)
```

AST с фрагментами · строки 1102–1121

```
1105 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161831"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1127 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl(FVideoEncoderInputImpl * InInput)
```

AST · строки 1127–1130

```
1128 Инициализирует — : Input(InInput)
1129 Пустое тело функции.
```

<a id="sym-1161832"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1134 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl(const FVideoEncoderInputFrameImpl & InCloneFrom,FCloneDestroyedCallback InCloneDestroyedCallback)
```

AST · строки 1134–1140

```
1135 Инициализирует — : FVideoEncoderInputFrame(InCloneFrom) , Input(InCloneFrom.Input) , ClonedReference(InCloneFrom.Obtain()) , OnCloneDestroyed(MoveTemp(InCloneDestroyedCallback))
1139 Пустое тело функции.
```

<a id="sym-1161833"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::~FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1144 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderInputFrameImpl::~FVideoEncoderInputFrameImpl()
```

AST · строки 1144–1153

```
1146 Если (ClonedReference)
1148   Вызывает ClonedReference->Release()
1150 Иначе
```

<a id="sym-1161834"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::Release

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1156 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrameImpl::Release() const
```

AST с фрагментами · строки 1156–1177

```
1159 Если (Input->IsUserManagedFrame(this))
1161   Вызывает Input->ReleaseInputFrame(const_cast<FVideoEncoderInputFrameImpl*>(this))
1163 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161835"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::Clone

Source/Runtime/AVEncoder/Private/VideoEncoderInput.cpp, строка 1181 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInputFrameImpl::Clone(FCloneDestroyedCallback InCloneDestroyedCallback) const
```

AST · строки 1181–1186

```
1184 Объявляет — FVideoEncoderInputFrameImpl* ClonedFrame = new FVideoEncoderInputFrameImpl(*this, MoveTemp(InCloneDestroyedCallback));
1185 Возвращает ClonedFrame
```

<a id="sym-1161836"></a>

## AVEncoder::FVideoEncoderInputImpl::FVideoEncoderInputImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 24 · prototype

```
AVEncoder::FVideoEncoderInputImpl::FVideoEncoderInputImpl()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161837"></a>

## AVEncoder::FVideoEncoderInputImpl::~FVideoEncoderInputImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 25 · prototype

```
AVEncoder::FVideoEncoderInputImpl::~FVideoEncoderInputImpl()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161793)

<a id="sym-1161838"></a>

## AVEncoder::FVideoEncoderInputImpl::GetNumActiveFrames

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 29 · function

```
uint32 AVEncoder::FVideoEncoderInputImpl::GetNumActiveFrames() const
```

AST · строки 29–29

```
29 Объявляет — FScopeLock Guard(&ProtectFrames);
29 Возвращает ActiveFrames.Num()
```

<a id="sym-1161839"></a>

## AVEncoder::FVideoEncoderInputImpl::GetHasFreeFrames

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 30 · function

```
bool AVEncoder::FVideoEncoderInputImpl::GetHasFreeFrames() const
```

AST · строки 30–30

```
30 Объявляет — FScopeLock Guard(&ProtectFrames);
30 Возвращает !AvailableFrames.IsEmpty()
```

<a id="sym-1161840"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForDummy

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 34 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForDummy()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161794)

<a id="sym-1161841"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 35 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForYUV420P(uint32 InWidth,uint32 InHeight)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161795)

<a id="sym-1161842"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D11

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 38 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D11(void * InApplicationD3DDevice)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161796)

Комментарий исходника

```
set up for an encoder that encodes a D3D11 texture (nvenc)
```

<a id="sym-1161843"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D11Shared

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 41 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D11Shared(void * InApplicationD3DDevice)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161797)

Комментарий исходника

```
set up for an encoder that encodes a D3D11 texture within a feature level 11.1 D3D11 device (amf)
```

<a id="sym-1161844"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D12

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 44 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D12(void * InApplicationD3DDevice)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161798)

Комментарий исходника

```
set up for an encoder that encodes a D3D12 texture (amf)
```

<a id="sym-1161845"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForD3D12Shared

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 47 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForD3D12Shared(void * InApplicationD3DDevice)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161799)

Комментарий исходника

```
set up for an encoder that encodes a D3D12 texture in the context of a D3D11 device (i.e. nvenc)
```

<a id="sym-1161846"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForCUDA

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 50 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForCUDA(void * InApplicationContext)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161800)

Комментарий исходника

```
set up an encoder that encodes a CUArray in a CUDA context
```

<a id="sym-1161847"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupForVulkan

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 54 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::SetupForVulkan(VkInstance InApplicationVulkanInstance,VkPhysicalDevice InApplicationVulkanPhysicalDevice,VkDevice InApplicationVulkanDevice)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161801)

Комментарий исходника

```
set up an encoder that encodes a VkImage in the context of a VkDevice
```

<a id="sym-1161848"></a>

## AVEncoder::FVideoEncoderInputImpl::GetAvailableEncoders

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 60 · prototype

```
const TArray<FVideoEncoderInfo> & AVEncoder::FVideoEncoderInputImpl::GetAvailableEncoders()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161803)

Комментарий исходника

```
get a list of supported video encoders
```

<a id="sym-1161849"></a>

## AVEncoder::FVideoEncoderInputImpl::CreateBuffer

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 65 · prototype

```
FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInputImpl::CreateBuffer(OnFrameReleasedCallback InOnFrameReleased)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161805)

Комментарий исходника

```
create a user managed buffer
```

<a id="sym-1161850"></a>

## AVEncoder::FVideoEncoderInputImpl::DestroyBuffer

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 67 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::DestroyBuffer(FVideoEncoderInputFrame * Buffer)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161806)

Комментарий исходника

```
destroy user managed buffer
```

<a id="sym-1161851"></a>

## AVEncoder::FVideoEncoderInputImpl::ObtainInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 72 · prototype

```
TSharedPtr<FVideoEncoderInputFrame> AVEncoder::FVideoEncoderInputImpl::ObtainInputFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161807)

Комментарий исходника

```
obtain a video frame that can be used as a buffer for input to a video encoder
```

<a id="sym-1161852"></a>

## AVEncoder::FVideoEncoderInputImpl::ReleaseInputFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 75 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::ReleaseInputFrame(FVideoEncoderInputFrame * InFrame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161809)

Комментарий исходника

```
release (free) an input frame and make it available for future use
```

<a id="sym-1161853"></a>

## AVEncoder::FVideoEncoderInputImpl::Flush

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 78 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::Flush()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161811)

Комментарий исходника

```
destroy/release any frames that are not currently in use
```

<a id="sym-1161854"></a>

## AVEncoder::FVideoEncoderInputImpl::IsUserManagedFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 81 · prototype

```
bool AVEncoder::FVideoEncoderInputImpl::IsUserManagedFrame(const FVideoEncoderInputFrame * InBuffer) const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161804)

Комментарий исходника

```
indicates whether a given frame is a user managed frame or not
```

<a id="sym-1161855"></a>

## AVEncoder::FVideoEncoderInputImpl::GetD3D11EncoderDevice

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 86 · prototype

```
TRefCountPtr<ID3D11Device> AVEncoder::FVideoEncoderInputImpl::GetD3D11EncoderDevice() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161817)

<a id="sym-1161856"></a>

## AVEncoder::FVideoEncoderInputImpl::GetD3D12EncoderDevice

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 87 · prototype

```
TRefCountPtr<ID3D12Device> AVEncoder::FVideoEncoderInputImpl::GetD3D12EncoderDevice() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161818)

<a id="sym-1161857"></a>

## AVEncoder::FVideoEncoderInputImpl::GetCUDAEncoderContext

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 90 · prototype

```
CUcontext AVEncoder::FVideoEncoderInputImpl::GetCUDAEncoderContext() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161819)

<a id="sym-1161858"></a>

## AVEncoder::FVideoEncoderInputImpl::GetVulkanEncoderDevice

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 93 · prototype

```
void * AVEncoder::FVideoEncoderInputImpl::GetVulkanEncoderDevice() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161820)

<a id="sym-1161859"></a>

## AVEncoder::FVideoEncoderInputImpl::CollectAvailableEncoders

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 99 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::CollectAvailableEncoders()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161802)

Комментарий исходника

```
collect any encoder that can handle frame format
```

<a id="sym-1161860"></a>

## AVEncoder::FVideoEncoderInputImpl::CreateFrame

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 103 · prototype

```
FVideoEncoderInputFrameImpl * AVEncoder::FVideoEncoderInputImpl::CreateFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161808)

<a id="sym-1161861"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameYUV420P

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 104 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameYUV420P(FVideoEncoderInputFrameImpl * Frame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161812)

<a id="sym-1161862"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D11

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 105 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D11(FVideoEncoderInputFrameImpl * Frame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161813)

<a id="sym-1161863"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D12

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 106 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameD3D12(FVideoEncoderInputFrameImpl * Frame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161814)

<a id="sym-1161864"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameVulkan

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 107 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameVulkan(FVideoEncoderInputFrameImpl * Frame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161815)

<a id="sym-1161865"></a>

## AVEncoder::FVideoEncoderInputImpl::SetupFrameCUDA

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 108 · prototype

```
void AVEncoder::FVideoEncoderInputImpl::SetupFrameCUDA(FVideoEncoderInputFrameImpl * Frame)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161816)

<a id="sym-1161866"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 149 · prototype

```
AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl(FVideoEncoderInputImpl * InInput)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161831)

<a id="sym-1161867"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 150 · prototype

```
AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl(const FVideoEncoderInputFrameImpl & InCloneFrom)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1161868"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 151 · prototype

```
AVEncoder::FVideoEncoderInputFrameImpl::FVideoEncoderInputFrameImpl(const FVideoEncoderInputFrameImpl & InCloneFrom,FCloneDestroyedCallback InCloneDestroyedCallback)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161832)

<a id="sym-1161869"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::~FVideoEncoderInputFrameImpl

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 152 · prototype

```
AVEncoder::FVideoEncoderInputFrameImpl::~FVideoEncoderInputFrameImpl()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161833)

<a id="sym-1161870"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::Clone

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 155 · prototype

```
const FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInputFrameImpl::Clone(FCloneDestroyedCallback InCloneDestroyedCallback) const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161835)

Комментарий исходника

```
Clone frame - this will create a copy that references the original until destroyed
```

<a id="sym-1161871"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::Release

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 158 · prototype

```
void AVEncoder::FVideoEncoderInputFrameImpl::Release() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161834)

Комментарий исходника

```
Release (decrease reference count) of this input frame
```

<a id="sym-1161872"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::SetFormat

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 160 · function

```
void AVEncoder::FVideoEncoderInputFrameImpl::SetFormat(EVideoFrameFormat InFormat)
```

Выполняет присваивание Format из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в Format значение InFormat
```

<a id="sym-1161873"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::SetWidth

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 161 · function

```
void AVEncoder::FVideoEncoderInputFrameImpl::SetWidth(uint32 InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в Width значение InWidth
```

<a id="sym-1161874"></a>

## AVEncoder::FVideoEncoderInputFrameImpl::SetHeight

Source/Runtime/AVEncoder/Private/VideoEncoderInputImpl.h, строка 162 · function

```
void AVEncoder::FVideoEncoderInputFrameImpl::SetHeight(uint32 InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в Height значение InHeight
```

<a id="sym-1161875"></a>

## FAVEncoderModule::ShutdownModule

Source/Runtime/AVEncoder/Private/VideoEncoderModule.cpp, строка 12 · function

```
void FAVEncoderModule::ShutdownModule()
```

AST с фрагментами · строки 12–17

```
14 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoderFactory::Shutdown();
16 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161876"></a>

## IMPLEMENT_MODULE

Source/Runtime/AVEncoder/Private/VideoEncoderModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FAVEncoderModule,AVEncoder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1161877"></a>

## AVEncoder::IAudioEncoderListener::OnEncodedAudioFrame

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 26 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::IAudioEncoderListener::OnEncodedAudioFrame(const FMediaPacket & Packet)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161878"></a>

## AVEncoder::FAudioEncoder::~FAudioEncoder

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 33 · function

```
AVEncoder::FAudioEncoder::~FAudioEncoder()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1161879"></a>

## AVEncoder::FAudioEncoder::GetName

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 34 · prototype

```
const TCHAR * AVEncoder::FAudioEncoder::GetName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161880"></a>

## AVEncoder::FAudioEncoder::GetType

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 35 · prototype

```
const TCHAR * AVEncoder::FAudioEncoder::GetType() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161881"></a>

## AVEncoder::FAudioEncoder::Initialize

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FAudioEncoder::Initialize(const FAudioConfig & Config)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161882"></a>

## AVEncoder::FAudioEncoder::Shutdown

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 43 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoder::Shutdown()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161883"></a>

## AVEncoder::FAudioEncoder::Encode

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 46 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoder::Encode(const FAudioFrame & Frame)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161884"></a>

## AVEncoder::FAudioEncoder::GetConfig

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 47 · prototype

```
FAudioConfig AVEncoder::FAudioEncoder::GetConfig() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161885"></a>

## AVEncoder::FAudioEncoder::RegisterListener

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 49 · prototype

```
void AVEncoder::FAudioEncoder::RegisterListener(IAudioEncoderListener & Listener)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161102)

<a id="sym-1161886"></a>

## AVEncoder::FAudioEncoder::UnregisterListener

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 50 · prototype

```
void AVEncoder::FAudioEncoder::UnregisterListener(IAudioEncoderListener & Listener)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161103)

<a id="sym-1161887"></a>

## AVEncoder::FAudioEncoder::OnEncodedAudioFrame

Source/Runtime/AVEncoder/Public/AudioEncoder.h, строка 55 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoder::OnEncodedAudioFrame(const FMediaPacket & Packet)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161104)

<a id="sym-1161888"></a>

## AVEncoder::FAudioEncoderFactory::~FAudioEncoderFactory

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 17 · function

```
AVEncoder::FAudioEncoderFactory::~FAudioEncoderFactory()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1161889"></a>

## AVEncoder::FAudioEncoderFactory::GetName

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 18 · prototype

```
const TCHAR * AVEncoder::FAudioEncoderFactory::GetName() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161890"></a>

## AVEncoder::FAudioEncoderFactory::GetSupportedCodecs

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 19 · prototype

```
TArray<FString> AVEncoder::FAudioEncoderFactory::GetSupportedCodecs() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161891"></a>

## AVEncoder::FAudioEncoderFactory::CreateEncoder

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TUniquePtr<FAudioEncoder> AVEncoder::FAudioEncoderFactory::CreateEncoder(const FString & Codec)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161892"></a>

## AVEncoder::FAudioEncoderFactory::RegisterFactory

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 24 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FAudioEncoderFactory::RegisterFactory(FAudioEncoderFactory & Factory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161107)

<a id="sym-1161893"></a>

## AVEncoder::FAudioEncoderFactory::UnregisterFactory

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 25 · prototype

```
void AVEncoder::FAudioEncoderFactory::UnregisterFactory(FAudioEncoderFactory & Factory)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161108)

<a id="sym-1161894"></a>

## AVEncoder::FAudioEncoderFactory::FindFactory

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 26 · prototype

```
FAudioEncoderFactory * AVEncoder::FAudioEncoderFactory::FindFactory(const FString & Codec)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161109)

<a id="sym-1161895"></a>

## AVEncoder::FAudioEncoderFactory::GetAllFactories

Source/Runtime/AVEncoder/Public/AudioEncoderFactory.h, строка 27 · prototype

```
const TArray<FAudioEncoderFactory * > AVEncoder::FAudioEncoderFactory::GetAllFactories()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161110)

<a id="sym-1161896"></a>

## AVEncoder::FCodecPacket::~FCodecPacket

Source/Runtime/AVEncoder/Public/CodecPacket.h, строка 15 · prototype

```
AVEncoder::FCodecPacket::~FCodecPacket()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161897"></a>

## AVEncoder::FCodecPacket::Create

Source/Runtime/AVEncoder/Public/CodecPacket.h, строка 17 · prototype

```
FCodecPacket AVEncoder::FCodecPacket::Create(const uint8 * InData,uint32 InDataSize)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161115)

<a id="sym-1161898"></a>

## AVEncoder::FCodecPacket::FCodecPacket

Source/Runtime/AVEncoder/Public/CodecPacket.h, строка 36 · prototype

```
AVEncoder::FCodecPacket::FCodecPacket()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161899"></a>

## LibRtc::FConfiguration::Get

Source/Runtime/AVEncoder/Public/Configuration.h, строка 27 · function

```
FData & LibRtc::FConfiguration::Get()
```

Границы Ctags с фрагментами · строки 27–33

```
29 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS static FData Instance;
31 Возвращает Instance
32 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161900"></a>

## AVEncoder::FIMFSampleWrapper::FIMFSampleWrapper

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 22 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FIMFSampleWrapper::FIMFSampleWrapper(EPacketType InMediaType=EPacketType::Invalid,IMFSample * InSample=nullptr)
```

AST · строки 22–26

```
23 Инициализирует — : MediaType(InMediaType) , Sample(InSample)
25 Пустое тело функции.
```

<a id="sym-1161901"></a>

## AVEncoder::FIMFSampleWrapper::GetSample

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 29 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const IMFSample * AVEncoder::FIMFSampleWrapper::GetSample() const
```

AST · строки 29–32

```
31 Возвращает Sample
```

<a id="sym-1161902"></a>

## AVEncoder::FIMFSampleWrapper::GetSample

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 34 · function

```
IMFSample * AVEncoder::FIMFSampleWrapper::GetSample()
```

AST · строки 34–37

```
36 Возвращает Sample
```

<a id="sym-1161903"></a>

## AVEncoder::FIMFSampleWrapper::CreateSample

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 39 · prototype

```
bool AVEncoder::FIMFSampleWrapper::CreateSample()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161725)

<a id="sym-1161904"></a>

## AVEncoder::FIMFSampleWrapper::GetTime

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 41 · prototype

```
FTimespan AVEncoder::FIMFSampleWrapper::GetTime() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161726)

<a id="sym-1161905"></a>

## AVEncoder::FIMFSampleWrapper::SetTime

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 43 · prototype

```
void AVEncoder::FIMFSampleWrapper::SetTime(FTimespan Time)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161727)

<a id="sym-1161906"></a>

## AVEncoder::FIMFSampleWrapper::GetDuration

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 45 · prototype

```
FTimespan AVEncoder::FIMFSampleWrapper::GetDuration() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161728)

<a id="sym-1161907"></a>

## AVEncoder::FIMFSampleWrapper::SetDuration

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 47 · prototype

```
void AVEncoder::FIMFSampleWrapper::SetDuration(FTimespan Duration)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161729)

<a id="sym-1161908"></a>

## AVEncoder::FIMFSampleWrapper::SetIsKeyFrame

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 49 · prototype

```
void AVEncoder::FIMFSampleWrapper::SetIsKeyFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161730)

<a id="sym-1161909"></a>

## AVEncoder::FIMFSampleWrapper::IsVideoKeyFrame

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 51 · prototype

```
bool AVEncoder::FIMFSampleWrapper::IsVideoKeyFrame() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161731)

<a id="sym-1161910"></a>

## AVEncoder::FIMFSampleWrapper::GetBufferCount

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 53 · prototype

```
int AVEncoder::FIMFSampleWrapper::GetBufferCount() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161732)

<a id="sym-1161911"></a>

## AVEncoder::FIMFSampleWrapper::IterateBuffers

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 66 · function

```
bool AVEncoder::FIMFSampleWrapper::IterateBuffers(T && Func)
```

AST · строки 66–86

```
68 Объявляет — int BufferCount = GetBufferCount();
69 Цикл — for (int Idx = 0; Idx < BufferCount; ++Idx)
71   Объявляет — TRefCountPtr<IMFMediaBuffer> MediaBuffer = nullptr;
72   Вызывает verify(SUCCEEDED(Sample->GetBufferByIndex(0, MediaBuffer.GetInitReference())))
74   Объявляет — BYTE* SrcData = nullptr;
75   Объявляет — DWORD MaxLength = 0;
76   Объявляет — DWORD CurrentLength = 0;
77   Вызывает verify(SUCCEEDED(MediaBuffer->Lock(&SrcData, &MaxLength, &CurrentLength)))
78   Объявляет — bool res = Func(Idx, TArrayView<uint8>(SrcData, CurrentLength));
79   Вызывает verify(SUCCEEDED(MediaBuffer->Unlock()))
80   Если (!res)
82     Возвращает false
85 Возвращает true
```

<a id="sym-1161912"></a>

## AVEncoder::FIMFSampleWrapper::IsValid

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 88 · function

```
bool AVEncoder::FIMFSampleWrapper::IsValid() const
```

Возвращает результат Sample.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Sample.IsValid()
```

<a id="sym-1161913"></a>

## AVEncoder::FIMFSampleWrapper::Reset

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 93 · function

```
void AVEncoder::FIMFSampleWrapper::Reset()
```

Выполняет присваивание Sample из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в Sample значение nullptr
```

<a id="sym-1161914"></a>

## AVEncoder::FIMFSampleWrapper::Clone

Source/Runtime/AVEncoder/Public/IMFSampleWrapper.h, строка 98 · prototype

```
FIMFSampleWrapper AVEncoder::FIMFSampleWrapper::Clone() const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161733)

<a id="sym-1161915"></a>

## AVEncoder::FMediaPacket::FMediaPacket

Source/Runtime/AVEncoder/Public/MediaPacket.h, строка 58 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FMediaPacket::FMediaPacket(EPacketType TypeIn)
```

AST с фрагментами · строки 58–73

```
61 Записывает в Type значение TypeIn
62 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
67 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161916"></a>

## AVEncoder::FMediaPacket::IsVideoKeyFrame

Source/Runtime/AVEncoder/Public/MediaPacket.h, строка 75 · function

```
bool AVEncoder::FMediaPacket::IsVideoKeyFrame() const
```

AST с фрагментами · строки 75–80

```
77 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (Type == EPacketType::Video && Video.bKeyFrame) ? true : false;
79 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1161917"></a>

## AVEncoder::ToString

Source/Runtime/AVEncoder/Public/VideoCommon.h, строка 71 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FString AVEncoder::ToString(EVideoFrameFormat Format)
```

AST · строки 71–89

```
73 Выбор ветви — switch (Format)
75   Ветка EVideoFrameFormat::YUV420P
76     Возвращает FString("EVideoFrameFormat::YUV420P")
77   Ветка EVideoFrameFormat::D3D11_R8G8B8A8_UNORM
78     Возвращает FString("EVideoFrameFormat::D3D11_R8G8B8A8_UNORM")
79   Ветка EVideoFrameFormat::D3D12_R8G8B8A8_UNORM
80     Возвращает FString("EVideoFrameFormat::D3D12_R8G8B8A8_UNORM")
81   Ветка EVideoFrameFormat::CUDA_R8G8B8A8_UNORM
82     Возвращает FString("EVideoFrameFormat::CUDA_R8G8B8A8_UNORM")
83   Ветка EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM
84     Возвращает FString("EVideoFrameFormat::VULKAN_R8G8B8A8_UNORM")
85   Ветка EVideoFrameFormat::Undefined
86   Ветка default
87     Возвращает FString("EVideoFrameFormat::Undefined")
```

<a id="sym-1161918"></a>

## AVEncoder::DebugSetD3D11ObjectName

Source/Runtime/AVEncoder/Public/VideoCommon.h, строка 138 · prototype

```
void AVEncoder::DebugSetD3D11ObjectName(ID3D11DeviceChild * InD3DObject,const char * InName)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161735)

<a id="sym-1161919"></a>

## AVEncoder::FVideoDecoder::Setup

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 34 · prototype

```
bool AVEncoder::FVideoDecoder::Setup(const FInit & InInit)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161920"></a>

## AVEncoder::FVideoDecoder::Shutdown

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 36 · prototype

```
void AVEncoder::FVideoDecoder::Shutdown()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161921"></a>

## AVEncoder::FVideoDecoder::Decode

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 46 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EDecodeResult AVEncoder::FVideoDecoder::Decode(const FVideoDecoderInput * InInput)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161922"></a>

## AVEncoder::FVideoDecoder::SetOnDecodedFrame

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 51 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoDecoder::SetOnDecodedFrame(OnDecodedFrameCallback InCallback)
```

AST · строки 51–51

```
51 Записывает в OnDecodedFrame значение MoveTemp(InCallback)
```

<a id="sym-1161923"></a>

## AVEncoder::FVideoDecoder::ClearOnDecodedFrame

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 52 · function

```
void AVEncoder::FVideoDecoder::ClearOnDecodedFrame()
```

Выполняет присваивание OnDecodedFrame из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в OnDecodedFrame значение nullptr
```

<a id="sym-1161924"></a>

## AVEncoder::FVideoDecoder::FVideoDecoder

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 55 · prototype

```
AVEncoder::FVideoDecoder::FVideoDecoder()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161925"></a>

## AVEncoder::FVideoDecoder::~FVideoDecoder

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 56 · prototype

```
AVEncoder::FVideoDecoder::~FVideoDecoder()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161118)

<a id="sym-1161926"></a>

## AVEncoder::FVideoDecoder::CreateDecoderAllocationInterface

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 59 · prototype

```
bool AVEncoder::FVideoDecoder::CreateDecoderAllocationInterface()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161119)

<a id="sym-1161927"></a>

## AVEncoder::FVideoDecoder::ReleaseDecoderAllocationInterface

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 60 · prototype

```
void AVEncoder::FVideoDecoder::ReleaseDecoderAllocationInterface()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161120)

<a id="sym-1161928"></a>

## AVEncoder::FVideoDecoder::GetAllocationInterfaceMethods

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 61 · prototype

```
void * AVEncoder::FVideoDecoder::GetAllocationInterfaceMethods()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161121)

<a id="sym-1161929"></a>

## AVEncoder::FVideoDecoder::AllocateOutputFrameBuffer

Source/Runtime/AVEncoder/Public/VideoDecoder.h, строка 63 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EFrameBufferAllocReturn AVEncoder::FVideoDecoder::AllocateOutputFrameBuffer(FVideoDecoderAllocFrameBufferResult * OutBuffer,const FVideoDecoderAllocFrameBufferParams * InAllocParams)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161122)

<a id="sym-1161930"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 62 · prototype

```
DECLARE_DELEGATE_TwoParams(FRetainFrameBuffer,void *,void *)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FRetainFrameBuffer,void *,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1161931"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 67 · prototype

```
DECLARE_DELEGATE_TwoParams(FReleaseFrameBuffer,void *,void *)
```

Явное объявление · строки 67–67

```
Объявляет одноадресный делегат. Аргументы объявления — (FReleaseFrameBuffer,void *,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1161932"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 120 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS DECLARE_DELEGATE_RetVal_ThreeParams(EFrameBufferAllocReturn,FAllocFrameBuffer,void *,const FVideoDecoderAllocFrameBufferParams *,FVideoDecoderAllocFrameBufferResult *)
```

Явное объявление · строки 120–120

```
Объявляет одноадресный делегат. Аргументы объявления — (EFrameBufferAllocReturn,FAllocFrameBuffer,void *,const FVideoDecoderAllocFrameBufferParams *,FVideoDecoderAllocFrameBufferResult *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1161933"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 128 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS DECLARE_DELEGATE_RetVal_ThreeParams(int32_t,FGetD3DDevice,void *,void **,int32_t *)
```

Явное объявление · строки 128–128

```
Объявляет одноадресный делегат. Аргументы объявления — (int32_t,FGetD3DDevice,void *,void **,int32_t *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1161934"></a>

## DECLARE_DELEGATE_RetVal_FiveParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 144 · prototype

```
DECLARE_DELEGATE_RetVal_FiveParams(int32_t,FMemAlloc,void *,void **,int32_t,int32_t,int32_t)
```

Явное объявление · строки 144–144

```
Объявляет одноадресный делегат. Аргументы объявления — (int32_t,FMemAlloc,void *,void **,int32_t,int32_t,int32_t). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:90  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1161935"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 145 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(int32_t,FMemFree,void *,void **,int32_t)
```

Явное объявление · строки 145–145

```
Объявляет одноадресный делегат. Аргументы объявления — (int32_t,FMemFree,void *,void **,int32_t). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1161936"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/AVEncoder/Public/VideoDecoderAllocationTypes.h, строка 146 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(int32_t,FConfigQuery,void *,void **,void **)
```

Явное объявление · строки 146–146

```
Объявляет одноадресный делегат. Аргументы объявления — (int32_t,FConfigQuery,void *,void **,void **). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1161937"></a>

## AVEncoder::FVideoDecoderFactory::Get

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 21 · prototype

```
FVideoDecoderFactory & AVEncoder::FVideoDecoderFactory::Get()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161737)

<a id="sym-1161938"></a>

## AVEncoder::FVideoDecoderFactory::Debug_SetDontRegisterDefaultCodecs

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 22 · prototype

```
void AVEncoder::FVideoDecoderFactory::Debug_SetDontRegisterDefaultCodecs()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161740)

<a id="sym-1161939"></a>

## AVEncoder::FVideoDecoderFactory::Register

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 31 · prototype

```
void AVEncoder::FVideoDecoderFactory::Register(const FVideoDecoderInfo & InInfo,const CreateDecoderCallback & InCreateDecoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161741)

Комментарий исходника

```
register a decoder so that it can be iterated and created
```

<a id="sym-1161940"></a>

## AVEncoder::FVideoDecoderFactory::GetAvailable

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 34 · function

```
const TArray<FVideoDecoderInfo> & AVEncoder::FVideoDecoderFactory::GetAvailable() const
```

Границы Ctags · строки 34–34

```
34 Возвращает AvailableDecoders
```

<a id="sym-1161941"></a>

## AVEncoder::FVideoDecoderFactory::GetInfo

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 35 · prototype

```
bool AVEncoder::FVideoDecoderFactory::GetInfo(uint32 InID,FVideoDecoderInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161743)

<a id="sym-1161942"></a>

## AVEncoder::FVideoDecoderFactory::Create

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 39 · prototype

```
FVideoDecoder * AVEncoder::FVideoDecoderFactory::Create(uint32 InID,const FVideoDecoder::FInit & InInit)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161744)

Комментарий исходника

```
--- decoder creation
create a decoder instance. If not nullptr it must be destroyed through invoking its Shutdown() method!
```

<a id="sym-1161943"></a>

## AVEncoder::FVideoDecoderFactory::FVideoDecoderFactory

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 43 · prototype

```
AVEncoder::FVideoDecoderFactory::FVideoDecoderFactory()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161738)

<a id="sym-1161944"></a>

## AVEncoder::FVideoDecoderFactory::~FVideoDecoderFactory

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 44 · prototype

```
AVEncoder::FVideoDecoderFactory::~FVideoDecoderFactory()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161739)

<a id="sym-1161945"></a>

## AVEncoder::FVideoDecoderFactory::FVideoDecoderFactory

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 45 · prototype

```
AVEncoder::FVideoDecoderFactory::FVideoDecoderFactory(const FVideoDecoderFactory &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1161946"></a>

## AVEncoder::FVideoDecoderFactory::operator =

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 46 · prototype

```
FVideoDecoderFactory & AVEncoder::FVideoDecoderFactory::operator =(const FVideoDecoderFactory &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1161947"></a>

## AVEncoder::FVideoDecoderFactory::RegisterDefaultCodecs

Source/Runtime/AVEncoder/Public/VideoDecoderFactory.h, строка 48 · prototype

```
void AVEncoder::FVideoDecoderFactory::RegisterDefaultCodecs()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161742)

<a id="sym-1161948"></a>

## AVEncoder::FVideoDecoderInput::Create

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 35 · prototype

```
TSharedPtr<FVideoDecoderInput> AVEncoder::FVideoDecoderInput::Create(const FInputData & InInputData)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161757)

<a id="sym-1161949"></a>

## AVEncoder::FVideoDecoderInput::GetWidth

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 37 · prototype

```
int32 AVEncoder::FVideoDecoderInput::GetWidth() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161950"></a>

## AVEncoder::FVideoDecoderInput::GetHeight

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 38 · prototype

```
int32 AVEncoder::FVideoDecoderInput::GetHeight() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161951"></a>

## AVEncoder::FVideoDecoderInput::GetPTS

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 39 · prototype

```
int64 AVEncoder::FVideoDecoderInput::GetPTS() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161952"></a>

## AVEncoder::FVideoDecoderInput::GetData

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 40 · prototype

```
const void * AVEncoder::FVideoDecoderInput::GetData() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161953"></a>

## AVEncoder::FVideoDecoderInput::GetDataSize

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 41 · prototype

```
int32 AVEncoder::FVideoDecoderInput::GetDataSize() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161954"></a>

## AVEncoder::FVideoDecoderInput::IsKeyframe

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 42 · prototype

```
bool AVEncoder::FVideoDecoderInput::IsKeyframe() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161955"></a>

## AVEncoder::FVideoDecoderInput::IsCompleteFrame

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 43 · prototype

```
bool AVEncoder::FVideoDecoderInput::IsCompleteFrame() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161956"></a>

## AVEncoder::FVideoDecoderInput::HasMissingFrames

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 44 · prototype

```
bool AVEncoder::FVideoDecoderInput::HasMissingFrames() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161957"></a>

## AVEncoder::FVideoDecoderInput::GetRotation

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 45 · prototype

```
int32 AVEncoder::FVideoDecoderInput::GetRotation() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161958"></a>

## AVEncoder::FVideoDecoderInput::GetContentType

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 46 · prototype

```
int32 AVEncoder::FVideoDecoderInput::GetContentType() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161959"></a>

## AVEncoder::FVideoDecoderInput::FVideoDecoderInput

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 49 · prototype

```
AVEncoder::FVideoDecoderInput::FVideoDecoderInput()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161960"></a>

## AVEncoder::FVideoDecoderInput::~FVideoDecoderInput

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 50 · prototype

```
AVEncoder::FVideoDecoderInput::~FVideoDecoderInput()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161961"></a>

## AVEncoder::FVideoDecoderInput::FVideoDecoderInput

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 51 · prototype

```
AVEncoder::FVideoDecoderInput::FVideoDecoderInput(const FVideoDecoderInput &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1161962"></a>

## AVEncoder::FVideoDecoderInput::operator =

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 52 · prototype

```
FVideoDecoderInput & AVEncoder::FVideoDecoderInput::operator =(const FVideoDecoderInput &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1161963"></a>

## AVEncoder::FVideoDecoderOutput::AddRef

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 60 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::AddRef()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161964"></a>

## AVEncoder::FVideoDecoderOutput::Release

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 61 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::Release()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161965"></a>

## AVEncoder::FVideoDecoderOutput::GetWidth

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 62 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetWidth() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161966"></a>

## AVEncoder::FVideoDecoderOutput::GetHeight

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 63 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetHeight() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161967"></a>

## AVEncoder::FVideoDecoderOutput::GetPTS

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 64 · prototype

```
int64 AVEncoder::FVideoDecoderOutput::GetPTS() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161968"></a>

## AVEncoder::FVideoDecoderOutput::GetAllocatedBuffer

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 67 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FVideoDecoderAllocFrameBufferResult * AVEncoder::FVideoDecoderOutput::GetAllocatedBuffer() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161969"></a>

## AVEncoder::FVideoDecoderOutput::GetCropLeft

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 70 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS int32 AVEncoder::FVideoDecoderOutput::GetCropLeft() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161970"></a>

## AVEncoder::FVideoDecoderOutput::GetCropRight

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 71 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetCropRight() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161971"></a>

## AVEncoder::FVideoDecoderOutput::GetCropTop

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 72 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetCropTop() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161972"></a>

## AVEncoder::FVideoDecoderOutput::GetCropBottom

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 73 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetCropBottom() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161973"></a>

## AVEncoder::FVideoDecoderOutput::GetAspectX

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 74 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetAspectX() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161974"></a>

## AVEncoder::FVideoDecoderOutput::GetAspectY

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 75 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetAspectY() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161975"></a>

## AVEncoder::FVideoDecoderOutput::GetPitchX

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 76 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetPitchX() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161976"></a>

## AVEncoder::FVideoDecoderOutput::GetPitchY

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 77 · prototype

```
int32 AVEncoder::FVideoDecoderOutput::GetPitchY() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161977"></a>

## AVEncoder::FVideoDecoderOutput::GetColorFormat

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 78 · prototype

```
uint32 AVEncoder::FVideoDecoderOutput::GetColorFormat() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1161978"></a>

## AVEncoder::FVideoDecoderOutput::~FVideoDecoderOutput

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 81 · prototype

```
AVEncoder::FVideoDecoderOutput::~FVideoDecoderOutput()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161979"></a>

## AVEncoder::FVideoDecoderOutput::FVideoDecoderOutput

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 82 · prototype

```
AVEncoder::FVideoDecoderOutput::FVideoDecoderOutput()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161980"></a>

## AVEncoder::FVideoDecoderOutput::FVideoDecoderOutput

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 83 · prototype

```
AVEncoder::FVideoDecoderOutput::FVideoDecoderOutput(const FVideoDecoderOutput &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1161981"></a>

## AVEncoder::FVideoDecoderOutput::operator =

Source/Runtime/AVEncoder/Public/VideoDecoderInput.h, строка 84 · prototype

```
FVideoDecoderOutput & AVEncoder::FVideoDecoderOutput::operator =(const FVideoDecoderOutput &)
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1161982"></a>

## AVEncoder::FVideoEncoder::FLayerConfig::operator ==

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 43 · function

```
bool AVEncoder::FVideoEncoder::FLayerConfig::operator ==(FLayerConfig const & other) const
```

AST · строки 43–56

```
45 Возвращает Width == other.Width && Height == other.Height && MaxFramerate == other.MaxFramerate && MaxBitrate == other.MaxBitrate && TargetBitrate == other.TargetBitrate && QPMax == other.QPMax && QPMin == other.QPMin && RateControlMode == other.RateControlMode && MultipassMode == other.MultipassMode && FillData == other.FillData && H264Profile == other.H264Profile
```

<a id="sym-1161983"></a>

## AVEncoder::FVideoEncoder::FLayerConfig::operator !=

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 58 · function

```
bool AVEncoder::FVideoEncoder::FLayerConfig::operator !=(FLayerConfig const & other) const
```

AST · строки 58–61

```
60 Возвращает !(*this == other)
```

<a id="sym-1161984"></a>

## AVEncoder::FVideoEncoder::~FVideoEncoder

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 64 · prototype

```
AVEncoder::FVideoEncoder::~FVideoEncoder()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161771)

<a id="sym-1161985"></a>

## AVEncoder::FVideoEncoder::Setup

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 67 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool AVEncoder::FVideoEncoder::Setup(TSharedRef<FVideoEncoderInput> input,FLayerConfig const & config)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1161986"></a>

## AVEncoder::FVideoEncoder::Shutdown

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 69 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoder::Shutdown()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1161987"></a>

## AVEncoder::FVideoEncoder::AddLayer

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 71 · prototype

```
bool AVEncoder::FVideoEncoder::AddLayer(FLayerConfig const & config)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161772)

<a id="sym-1161988"></a>

## AVEncoder::FVideoEncoder::GetNumLayers

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 72 · function

```
uint32 AVEncoder::FVideoEncoder::GetNumLayers() const
```

AST · строки 72–72

```
72 Возвращает static_cast<uint32>(Layers.Num())
```

<a id="sym-1161989"></a>

## AVEncoder::FVideoEncoder::GetMaxLayers

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 73 · function

```
uint32 AVEncoder::FVideoEncoder::GetMaxLayers() const
```

AST · строки 73–73

```
73 Возвращает 1
```

<a id="sym-1161990"></a>

## AVEncoder::FVideoEncoder::GetLayerConfig

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 75 · prototype

```
FLayerConfig AVEncoder::FVideoEncoder::GetLayerConfig(uint32 layerIdx) const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161773)

<a id="sym-1161991"></a>

## AVEncoder::FVideoEncoder::UpdateLayerConfig

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 76 · prototype

```
void AVEncoder::FVideoEncoder::UpdateLayerConfig(uint32 layerIdx,FLayerConfig const & config)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161774)

<a id="sym-1161992"></a>

## AVEncoder::FVideoEncoder::SetOnEncodedPacket

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 89 · function

```
void AVEncoder::FVideoEncoder::SetOnEncodedPacket(OnEncodedPacketCallback callback)
```

AST · строки 89–89

```
89 Записывает в OnEncodedPacket значение MoveTemp(callback)
```

<a id="sym-1161993"></a>

## AVEncoder::FVideoEncoder::ClearOnEncodedPacket

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 90 · function

```
void AVEncoder::FVideoEncoder::ClearOnEncodedPacket()
```

Выполняет присваивание OnEncodedPacket из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в OnEncodedPacket значение nullptr
```

<a id="sym-1161994"></a>

## AVEncoder::FVideoEncoder::Encode

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 93 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoder::Encode(const TSharedPtr<FVideoEncoderInputFrame> frame,FEncodeOptions const & options)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1161995"></a>

## AVEncoder::FVideoEncoder::FVideoEncoder

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 97 · prototype

```
AVEncoder::FVideoEncoder::FVideoEncoder()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161996"></a>

## AVEncoder::FVideoEncoder::FLayer::FLayer

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 102 · function

```
AVEncoder::FVideoEncoder::FLayer::FLayer(FLayerConfig const & layerConfig)
```

AST · строки 102–105

```
103 Инициализирует — : CurrentConfig(layerConfig) , NeedsReconfigure(false)
105 Пустое тело функции.
```

<a id="sym-1161997"></a>

## AVEncoder::FVideoEncoder::FLayer::~FLayer

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 106 · prototype

```
AVEncoder::FVideoEncoder::FLayer::~FLayer()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1161998"></a>

## AVEncoder::FVideoEncoder::FLayer::GetConfig

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 108 · function

```
FLayerConfig const & AVEncoder::FVideoEncoder::FLayer::GetConfig() const
```

Границы Ctags · строки 108–108

```
108 Возвращает CurrentConfig
```

<a id="sym-1161999"></a>

## AVEncoder::FVideoEncoder::FLayer::UpdateConfig

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 109 · function

```
void AVEncoder::FVideoEncoder::FLayer::UpdateConfig(FLayerConfig const & config)
```

AST · строки 109–114

```
111 Объявляет — FScopeLock lock(&ConfigMutex);
112 Записывает в CurrentConfig значение config
113 Записывает в NeedsReconfigure значение true
```

<a id="sym-1162000"></a>

## AVEncoder::FVideoEncoder::CreateLayer

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 122 · function

```
FLayer * AVEncoder::FVideoEncoder::CreateLayer(uint32 layerIdx,FLayerConfig const & config)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–122

```
122 Возвращает nullptr
```

