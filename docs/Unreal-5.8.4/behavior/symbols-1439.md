# Записи 1438001–1439000

[По модулям](README.md) · [Предыдущий том](symbols-1438.md) · [Следующий том](symbols-1440.md)

<a id="sym-1438001"></a>

## UE::Geometry::TBlockedGrid3Layout::GetBlockAndLocalIndex

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 158 · function

```
void UE::Geometry::TBlockedGrid3Layout::GetBlockAndLocalIndex(const FVector3i & IJK,int32 & BlockIndexOut,int32 & LocalIndexOut) const
```

AST · строки 158–166

```
160 Записывает в BlockIndexOut значение IJKtoBlockIndex(IJK)
162 Объявляет — const int32 LocalI = IJK.X % BlockSize;
163 Объявляет — const int32 LocalJ = IJK.Y % BlockSize;
164 Объявляет — const int32 LocalK = IJK.Z % BlockSize;
165 Записывает в LocalIndexOut значение FBlockData3Layout::ToLinear(LocalI, LocalJ, LocalK)
```

<a id="sym-1438002"></a>

## UE::Geometry::TBlockedGrid3Layout::GetBlockAndLocalIndex

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 167 · function

```
void UE::Geometry::TBlockedGrid3Layout::GetBlockAndLocalIndex(int32 I,int32 J,int32 K,int32 & BlockIndexOut,int32 & LocalIndexOut) const
```

AST · строки 167–170

```
169 Возвращает GetBlockAndLocalIndex(FVector3i(I, J, K), BlockIndexOut, LocalIndexOut)
```

<a id="sym-1438003"></a>

## UE::Geometry::TBlockedGrid3Layout::BlockIndexToBlockIJK

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 176 · function

```
FVector3i UE::Geometry::TBlockedGrid3Layout::BlockIndexToBlockIJK(const int32 BlockIndex) const
```

AST · строки 176–184

```
179 Объявляет — const int32 BlockI = BlockIndex % BlockDimensions.X;
180 Объявляет — const int32 BlockJ = (BlockIndex / BlockDimensions.X) % BlockDimensions.Y;
181 Объявляет — const int32 BlockK = BlockIndex / (BlockDimensions.X * BlockDimensions.Y);
183 Возвращает FVector3i(BlockI, BlockJ, BlockK)
```

<a id="sym-1438004"></a>

## UE::Geometry::TBlockedGrid3Layout::BlockIJKToBlockIndex

Source/Runtime/GeometryCore/Public/Spatial/BlockedLayout3.h, строка 189 · function

```
int32 UE::Geometry::TBlockedGrid3Layout::BlockIJKToBlockIndex(const FVector3i & BlockIJK) const
```

AST · строки 189–192

```
191 Возвращает BlockIJK[0] + BlockDimensions.X * (BlockIJK[1] + BlockDimensions.Y * BlockIJK[2])
```

<a id="sym-1438005"></a>

## UE::Geometry::TDenseGrid2::TDenseGrid2

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 30 · function

```
UE::Geometry::TDenseGrid2::TDenseGrid2()
```

AST · строки 30–32

```
30 Инициализирует — : Dimensions(0, 0)
31 Пустое тело функции.
```

<a id="sym-1438006"></a>

## UE::Geometry::TDenseGrid2::TDenseGrid2

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 34 · function

```
UE::Geometry::TDenseGrid2::TDenseGrid2(int32 DimX,int32 DimY)
```

AST · строки 34–38

```
35 Инициализирует — : Dimensions(DimX, DimY)
37 Вызывает Buffer.SetNumUninitialized(Num())
```

<a id="sym-1438007"></a>

## UE::Geometry::TDenseGrid2::TDenseGrid2

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 40 · function

```
UE::Geometry::TDenseGrid2::TDenseGrid2(int32 DimX,int32 DimY,ElemType InitialValue)
```

AST · строки 40–44

```
41 Инициализирует — : Dimensions(DimX, DimY)
43 Вызывает Buffer.Init(InitialValue, Num())
```

<a id="sym-1438008"></a>

## UE::Geometry::TDenseGrid2::Size

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 47 · function

```
int64 UE::Geometry::TDenseGrid2::Size() const
```

Возвращает результат Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Num()
```

<a id="sym-1438009"></a>

## UE::Geometry::TDenseGrid2::Num

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 52 · function

```
int64 UE::Geometry::TDenseGrid2::Num() const
```

AST · строки 52–55

```
54 Возвращает static_cast<int64>(Dimensions.X) * static_cast<int64>(Dimensions.Y)
```

<a id="sym-1438010"></a>

## UE::Geometry::TDenseGrid2::Width

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 57 · function

```
int32 UE::Geometry::TDenseGrid2::Width() const
```

AST · строки 57–60

```
59 Возвращает Dimensions.X
```

<a id="sym-1438011"></a>

## UE::Geometry::TDenseGrid2::Height

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 62 · function

```
int32 UE::Geometry::TDenseGrid2::Height() const
```

AST · строки 62–65

```
64 Возвращает Dimensions.Y
```

<a id="sym-1438012"></a>

## UE::Geometry::TDenseGrid2::GetDimensions

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 67 · function

```
const FVector2i & UE::Geometry::TDenseGrid2::GetDimensions() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Dimensions
```

<a id="sym-1438013"></a>

## UE::Geometry::TDenseGrid2::Resize

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 72 · function

```
void UE::Geometry::TDenseGrid2::Resize(int32 DimX,int32 DimY,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 72–76

```
74 Записывает в Dimensions значение FVector2i(DimX, DimY)
75 Вызывает Buffer.SetNumUninitialized(Num(), AllowShrinking)
```

<a id="sym-1438014"></a>

## UE::Geometry::TDenseGrid2::AssignAll

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 79 · function

```
void UE::Geometry::TDenseGrid2::AssignAll(ElemType Value)
```

Передаёт управление Assign с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает Assign(Value)
```

<a id="sym-1438015"></a>

## UE::Geometry::TDenseGrid2::Assign

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 84 · function

```
void UE::Geometry::TDenseGrid2::Assign(ElemType Value)
```

AST · строки 84–90

```
86 Цикл — for (int64 Idx = 0, N = Num(); Idx < N; ++Idx)
88   Записывает в Buffer[Idx] значение Value
```

<a id="sym-1438016"></a>

## UE::Geometry::TDenseGrid2::SetMin

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 92 · function

```
void UE::Geometry::TDenseGrid2::SetMin(const FVector2i & XY,ElemType MinValue)
```

AST · строки 92–99

```
94 Объявляет — const int64 Idx = GetIndex(XY);
95 Если (MinValue < Buffer[Idx])
97   Записывает в Buffer[Idx] значение MinValue
```

<a id="sym-1438017"></a>

## UE::Geometry::TDenseGrid2::SetMax

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 101 · function

```
void UE::Geometry::TDenseGrid2::SetMax(const FVector2i & XY,ElemType MaxValue)
```

AST · строки 101–108

```
103 Объявляет — const int64 Idx = GetIndex(XY);
104 Если (MaxValue > Buffer[Idx])
106   Записывает в Buffer[Idx] значение MaxValue
```

<a id="sym-1438018"></a>

## UE::Geometry::TDenseGrid2::IsValidIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 110 · function

```
bool UE::Geometry::TDenseGrid2::IsValidIndex(int32 X,int32 Y) const
```

AST · строки 110–113

```
112 Возвращает X >= 0 && Y >= 0 && X < Dimensions.X && Y < Dimensions.Y
```

<a id="sym-1438019"></a>

## UE::Geometry::TDenseGrid2::IsValidIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 115 · function

```
bool UE::Geometry::TDenseGrid2::IsValidIndex(const FVector2i & XY) const
```

Возвращает результат IsValidIndex с аргументами XY.X, XY.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает IsValidIndex(XY.X, XY.Y)
```

<a id="sym-1438020"></a>

## UE::Geometry::TDenseGrid2::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 120 · function

```
ElemType & UE::Geometry::TDenseGrid2::operator [](int64 Index)
```

Границы Ctags с фрагментами · строки 120–123

```
122 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid2*>(this)->operator[](Index))
```

<a id="sym-1438021"></a>

## UE::Geometry::TDenseGrid2::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 125 · function

```
const ElemType & UE::Geometry::TDenseGrid2::operator [](int64 Index) const
```

Возвращает результат индексирования Buffer значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

Границы Ctags · строки 125–128

```
127 Возвращает Buffer[Index]
```

<a id="sym-1438022"></a>

## UE::Geometry::TDenseGrid2::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 130 · function

```
ElemType & UE::Geometry::TDenseGrid2::operator [](FVector2i XY)
```

Границы Ctags с фрагментами · строки 130–133

```
132 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid2*>(this)->operator[](XY))
```

<a id="sym-1438023"></a>

## UE::Geometry::TDenseGrid2::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 135 · function

```
const ElemType & UE::Geometry::TDenseGrid2::operator [](FVector2i XY) const
```

Границы Ctags · строки 135–138

```
137 Возвращает Buffer[GetIndex(XY)]
```

<a id="sym-1438024"></a>

## UE::Geometry::TDenseGrid2::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 140 · function

```
ElemType & UE::Geometry::TDenseGrid2::At(int32 X,int32 Y)
```

Границы Ctags · строки 140–143

```
142 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid2*>(this)->At(X, Y))
```

<a id="sym-1438025"></a>

## UE::Geometry::TDenseGrid2::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 145 · function

```
const ElemType & UE::Geometry::TDenseGrid2::At(int32 X,int32 Y) const
```

Границы Ctags · строки 145–148

```
147 Возвращает Buffer[GetIndex(X, Y)]
```

<a id="sym-1438026"></a>

## UE::Geometry::TDenseGrid2::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 150 · function

```
ElemType & UE::Geometry::TDenseGrid2::At(FVector2i XY)
```

Границы Ctags · строки 150–153

```
152 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid2*>(this)->At(XY))
```

<a id="sym-1438027"></a>

## UE::Geometry::TDenseGrid2::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 155 · function

```
const ElemType & UE::Geometry::TDenseGrid2::At(FVector2i XY) const
```

Границы Ctags · строки 155–158

```
157 Возвращает Buffer[GetIndex(XY)]
```

<a id="sym-1438028"></a>

## UE::Geometry::TDenseGrid2::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 161 · function

```
ElemType & UE::Geometry::TDenseGrid2::At(int64 X,int64 Y)
```

Границы Ctags · строки 161–166

```
163 Вызывает check(static_cast<int32>(X) <= MAX_int32)
164 Вызывает check(static_cast<int32>(Y) <= MAX_int32)
165 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid2*>(this)->At(static_cast<int32>(X), static_cast<int32>(Y)))
```

<a id="sym-1438029"></a>

## UE::Geometry::TDenseGrid2::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 169 · function

```
const ElemType & UE::Geometry::TDenseGrid2::At(int64 X,int64 Y) const
```

Границы Ctags · строки 169–174

```
171 Вызывает check(static_cast<int32>(X) <= MAX_int32)
172 Вызывает check(static_cast<int32>(Y) <= MAX_int32)
173 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid2*>(this)->At(static_cast<int32>(X), static_cast<int32>(Y)))
```

<a id="sym-1438030"></a>

## UE::Geometry::TDenseGrid2::GridValues

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 176 · function

```
TArray64<ElemType> & UE::Geometry::TDenseGrid2::GridValues()
```

Границы Ctags · строки 176–179

```
178 Возвращает Buffer
```

<a id="sym-1438031"></a>

## UE::Geometry::TDenseGrid2::GridValues

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 180 · function

```
const TArray64<ElemType> & UE::Geometry::TDenseGrid2::GridValues() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Buffer
```

<a id="sym-1438032"></a>

## UE::Geometry::TDenseGrid2::Apply

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 186 · function

```
void UE::Geometry::TDenseGrid2::Apply(TFunctionRef<ElemType (ElemType)> Func)
```

AST · строки 186–192

```
188 Цикл — for (int64 Idx = 0, N = Num(); Idx < N; ++Idx)
190   Записывает в Buffer[Idx] значение Func(Buffer[Idx])
```

<a id="sym-1438033"></a>

## UE::Geometry::TDenseGrid2::Process

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 198 · function

```
void UE::Geometry::TDenseGrid2::Process(ProcessFunc Func)
```

AST · строки 198–204

```
200 Цикл — for (int64 Idx = 0, N = Num(); Idx < N; ++Idx)
202   Вызывает Func(Buffer[Idx])
```

<a id="sym-1438034"></a>

## UE::Geometry::TDenseGrid2::Process

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 210 · function

```
void UE::Geometry::TDenseGrid2::Process(int32 X,int32 Y,ProcessFunc Func)
```

AST · строки 210–213

```
212 Вызывает Func(At(X, Y))
```

<a id="sym-1438035"></a>

## UE::Geometry::TDenseGrid2::Process

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 219 · function

```
void UE::Geometry::TDenseGrid2::Process(const FVector2i & XY,ProcessFunc Func)
```

AST · строки 219–222

```
221 Вызывает Func(At(XY.X, XY.Y))
```

<a id="sym-1438036"></a>

## UE::Geometry::TDenseGrid2::GetXPair

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 224 · function

```
void UE::Geometry::TDenseGrid2::GetXPair(int32 X0,int32 Y,ElemType & AOut,ElemType & BOut) const
```

AST · строки 224–229

```
226 Объявляет — const int64 Offset = static_cast<int64>(Dimensions.X) * Y;
227 Записывает в AOut значение Buffer[Offset + X0]
228 Записывает в BOut значение Buffer[Offset + X0 + 1]
```

<a id="sym-1438037"></a>

## UE::Geometry::TDenseGrid2::Bounds

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 231 · function

```
FAxisAlignedBox2i UE::Geometry::TDenseGrid2::Bounds() const
```

Возвращает результат FAxisAlignedBox2i с аргументами {0, 0}, {Dimensions.X, Dimensions.Y}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает FAxisAlignedBox2i({0, 0}, {Dimensions.X, Dimensions.Y})
```

<a id="sym-1438038"></a>

## UE::Geometry::TDenseGrid2::BoundsInclusive

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 236 · function

```
FAxisAlignedBox2i UE::Geometry::TDenseGrid2::BoundsInclusive() const
```

Возвращает результат FAxisAlignedBox2i с аргументами {0, 0}, {Dimensions.X - 1, Dimensions.Y - 1}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FAxisAlignedBox2i({0, 0}, {Dimensions.X - 1, Dimensions.Y - 1})
```

<a id="sym-1438039"></a>

## UE::Geometry::TDenseGrid2::GetCoords

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 241 · function

```
FVector2i UE::Geometry::TDenseGrid2::GetCoords(int64 Index) const
```

AST · строки 241–247

```
243 Вызывает checkSlow(Index >= 0)
244 Объявляет — const int32 X = static_cast<int32>(Index % static_cast<int64>(Dimensions.X));
245 Объявляет — const int32 Y = static_cast<int32>(Index / static_cast<int64>(Dimensions.X));
246 Возвращает FVector2i(X, Y)
```

<a id="sym-1438040"></a>

## UE::Geometry::TDenseGrid2::GetIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 249 · function

```
int64 UE::Geometry::TDenseGrid2::GetIndex(int32 X,int32 Y) const
```

AST · строки 249–252

```
251 Возвращает X + static_cast<int64>(Dimensions.X) * Y
```

<a id="sym-1438041"></a>

## UE::Geometry::TDenseGrid2::GetIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 254 · function

```
int64 UE::Geometry::TDenseGrid2::GetIndex(const FVector2i & XY) const
```

Возвращает результат GetIndex с аргументами XY.X, XY.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает GetIndex(XY.X, XY.Y)
```

<a id="sym-1438042"></a>

## UE::Geometry::DenseGrid::AtomicIncrement

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 270 · function

```
void UE::Geometry::DenseGrid::AtomicIncrement(FDenseGrid2i & Grid,int32 i,int32 j)
```

AST · строки 270–273

```
272 Вызывает FPlatformAtomics::InterlockedIncrement(&Grid.At(i, j))
```

<a id="sym-1438043"></a>

## UE::Geometry::DenseGrid::AtomicDecrement

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 275 · function

```
void UE::Geometry::DenseGrid::AtomicDecrement(FDenseGrid2i & Grid,int32 i,int32 j)
```

AST · строки 275–278

```
277 Вызывает FPlatformAtomics::InterlockedDecrement(&Grid.At(i, j))
```

<a id="sym-1438044"></a>

## UE::Geometry::DenseGrid::AtomicIncDec

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid2.h, строка 280 · function

```
void UE::Geometry::DenseGrid::AtomicIncDec(FDenseGrid2i & Grid,int32 i,int32 j,bool bDecrement=false)
```

AST · строки 280–290

```
282 Если (bDecrement)
284   Вызывает FPlatformAtomics::InterlockedDecrement(&Grid.At(i, j))
286 Иначе
288   Вызывает FPlatformAtomics::InterlockedIncrement(&Grid.At(i, j))
```

<a id="sym-1438045"></a>

## UE::Geometry::TDenseGrid3::TDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 30 · function

```
UE::Geometry::TDenseGrid3::TDenseGrid3()
```

AST · строки 30–32

```
30 Инициализирует — : Dimensions(0,0,0)
31 Пустое тело функции.
```

<a id="sym-1438046"></a>

## UE::Geometry::TDenseGrid3::TDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 34 · function

```
UE::Geometry::TDenseGrid3::TDenseGrid3(int32 DimX,int32 DimY,int32 DimZ)
```

AST · строки 34–38

```
35 Инициализирует — : Dimensions(DimX, DimY, DimZ)
37 Вызывает Buffer.SetNumUninitialized(Num())
```

<a id="sym-1438047"></a>

## UE::Geometry::TDenseGrid3::TDenseGrid3

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 40 · function

```
UE::Geometry::TDenseGrid3::TDenseGrid3(int32 DimX,int32 DimY,int32 DimZ,ElemType InitialValue)
```

AST · строки 40–44

```
41 Инициализирует — : Dimensions(DimX, DimY, DimZ)
43 Вызывает Buffer.Init(InitialValue, Num())
```

<a id="sym-1438048"></a>

## UE::Geometry::TDenseGrid3::Size

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 47 · function

```
int64 UE::Geometry::TDenseGrid3::Size() const
```

Возвращает результат Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Num()
```

<a id="sym-1438049"></a>

## UE::Geometry::TDenseGrid3::Num

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 52 · function

```
int64 UE::Geometry::TDenseGrid3::Num() const
```

AST · строки 52–55

```
54 Возвращает static_cast<int64>(Dimensions.X) * static_cast<int64>(Dimensions.Y) * static_cast<int64>(Dimensions.Z)
```

<a id="sym-1438050"></a>

## UE::Geometry::TDenseGrid3::Width

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 57 · function

```
int32 UE::Geometry::TDenseGrid3::Width() const
```

AST · строки 57–60

```
59 Возвращает Dimensions.X
```

<a id="sym-1438051"></a>

## UE::Geometry::TDenseGrid3::Height

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 62 · function

```
int32 UE::Geometry::TDenseGrid3::Height() const
```

AST · строки 62–65

```
64 Возвращает Dimensions.Y
```

<a id="sym-1438052"></a>

## UE::Geometry::TDenseGrid3::Depth

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 67 · function

```
int32 UE::Geometry::TDenseGrid3::Depth() const
```

AST · строки 67–70

```
69 Возвращает Dimensions.Z
```

<a id="sym-1438053"></a>

## UE::Geometry::TDenseGrid3::GetDimensions

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 72 · function

```
const FVector3i & UE::Geometry::TDenseGrid3::GetDimensions() const
```

Границы Ctags · строки 72–75

```
74 Возвращает Dimensions
```

<a id="sym-1438054"></a>

## UE::Geometry::TDenseGrid3::Resize

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 77 · function

```
void UE::Geometry::TDenseGrid3::Resize(int32 DimX,int32 DimY,int32 DimZ,EAllowShrinking AllowShrinking=EAllowShrinking::Default)
```

AST · строки 77–81

```
79 Записывает в Dimensions значение FVector3i(DimX, DimY, DimZ)
80 Вызывает Buffer.SetNumUninitialized(Num(), AllowShrinking)
```

<a id="sym-1438055"></a>

## UE::Geometry::TDenseGrid3::Assign

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 83 · function

```
void UE::Geometry::TDenseGrid3::Assign(ElemType Value)
```

AST · строки 83–89

```
85 Цикл — for (int64 Idx = 0, N = Num(); Idx < N; ++Idx)
87   Записывает в Buffer[Idx] значение Value
```

<a id="sym-1438056"></a>

## UE::Geometry::TDenseGrid3::SetMin

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 91 · function

```
void UE::Geometry::TDenseGrid3::SetMin(const FVector3i & XYZ,ElemType MinValue)
```

AST · строки 91–98

```
93 Объявляет — const int64 Idx = GetIndex(XYZ);
94 Если (MinValue < Buffer[Idx])
96   Записывает в Buffer[Idx] значение MinValue
```

<a id="sym-1438057"></a>

## UE::Geometry::TDenseGrid3::SetMax

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 99 · function

```
void UE::Geometry::TDenseGrid3::SetMax(const FVector3i & XYZ,ElemType MaxValue)
```

AST · строки 99–106

```
101 Объявляет — const int64 Idx = GetIndex(XYZ);
102 Если (MaxValue > Buffer[Idx])
104   Записывает в Buffer[Idx] значение MaxValue
```

<a id="sym-1438058"></a>

## UE::Geometry::TDenseGrid3::IsValidIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 108 · function

```
bool UE::Geometry::TDenseGrid3::IsValidIndex(const FVector3i & XYZ) const
```

Возвращает результат IsValidIndex с аргументами XYZ.X, XYZ.Y, XYZ.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает IsValidIndex(XYZ.X, XYZ.Y, XYZ.Z)
```

<a id="sym-1438059"></a>

## UE::Geometry::TDenseGrid3::IsValidIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 113 · function

```
bool UE::Geometry::TDenseGrid3::IsValidIndex(int32 X,int32 Y,int32 Z) const
```

AST · строки 113–116

```
115 Возвращает X >= 0 && Y >= 0 && Z >= 0 && X < Dimensions.X && Y < Dimensions.Y && Z < Dimensions.Z
```

<a id="sym-1438060"></a>

## UE::Geometry::TDenseGrid3::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 118 · function

```
ElemType & UE::Geometry::TDenseGrid3::operator [](int64 Index)
```

Границы Ctags с фрагментами · строки 118–121

```
120 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid3*>(this)->operator[](Index))
```

<a id="sym-1438061"></a>

## UE::Geometry::TDenseGrid3::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 123 · function

```
const ElemType & UE::Geometry::TDenseGrid3::operator [](int64 Index) const
```

Возвращает результат индексирования Buffer значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

Границы Ctags · строки 123–126

```
125 Возвращает Buffer[Index]
```

<a id="sym-1438062"></a>

## UE::Geometry::TDenseGrid3::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 128 · function

```
ElemType & UE::Geometry::TDenseGrid3::operator [](FVector3i XYZ)
```

Границы Ctags с фрагментами · строки 128–131

```
130 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid3*>(this)->operator[](XYZ))
```

<a id="sym-1438063"></a>

## UE::Geometry::TDenseGrid3::operator []

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 133 · function

```
const ElemType & UE::Geometry::TDenseGrid3::operator [](FVector3i XYZ) const
```

Границы Ctags · строки 133–136

```
135 Возвращает Buffer[GetIndex(XYZ.X, XYZ.Y, XYZ.Z)]
```

<a id="sym-1438064"></a>

## UE::Geometry::TDenseGrid3::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 138 · function

```
ElemType & UE::Geometry::TDenseGrid3::At(int32 X,int32 Y,int32 Z)
```

Границы Ctags · строки 138–141

```
140 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid3*>(this)->At(X, Y, Z))
```

<a id="sym-1438065"></a>

## UE::Geometry::TDenseGrid3::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 143 · function

```
const ElemType & UE::Geometry::TDenseGrid3::At(int32 X,int32 Y,int32 Z) const
```

Границы Ctags · строки 143–146

```
145 Возвращает Buffer[GetIndex(X, Y, Z)]
```

<a id="sym-1438066"></a>

## UE::Geometry::TDenseGrid3::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 148 · function

```
ElemType & UE::Geometry::TDenseGrid3::At(FVector3i XYZ)
```

Границы Ctags · строки 148–151

```
150 Возвращает const_cast<ElemType&>(const_cast<const TDenseGrid3*>(this)->At(XYZ))
```

<a id="sym-1438067"></a>

## UE::Geometry::TDenseGrid3::At

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 153 · function

```
const ElemType & UE::Geometry::TDenseGrid3::At(FVector3i XYZ) const
```

Границы Ctags · строки 153–156

```
155 Возвращает Buffer[GetIndex(XYZ)]
```

<a id="sym-1438068"></a>

## UE::Geometry::TDenseGrid3::GridValues

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 158 · function

```
TArray64<ElemType> & UE::Geometry::TDenseGrid3::GridValues()
```

Границы Ctags · строки 158–161

```
160 Возвращает Buffer
```

<a id="sym-1438069"></a>

## UE::Geometry::TDenseGrid3::GridValues

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 162 · function

```
const TArray64<ElemType> & UE::Geometry::TDenseGrid3::GridValues() const
```

Границы Ctags · строки 162–165

```
164 Возвращает Buffer
```

<a id="sym-1438070"></a>

## UE::Geometry::TDenseGrid3::GetValue

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 167 · function

```
ElemType UE::Geometry::TDenseGrid3::GetValue(int32 X,int32 Y,int32 Z) const
```

Возвращает результат At с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает At(X, Y, Z)
```

<a id="sym-1438071"></a>

## UE::Geometry::TDenseGrid3::GetValue

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 172 · function

```
ElemType UE::Geometry::TDenseGrid3::GetValue(const FVector3i & XYZ) const
```

Возвращает результат At с аргументами XYZ. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает At(XYZ)
```

<a id="sym-1438072"></a>

## UE::Geometry::TDenseGrid3::SetValue

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 177 · function

```
void UE::Geometry::TDenseGrid3::SetValue(int32 X,int32 Y,int32 Z,ElemType NewValue)
```

AST · строки 177–180

```
179 Записывает в At(X, Y, Z) значение NewValue
```

<a id="sym-1438073"></a>

## UE::Geometry::TDenseGrid3::SetValue

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 182 · function

```
void UE::Geometry::TDenseGrid3::SetValue(const FVector3i & XYZ,ElemType NewValue)
```

AST · строки 182–185

```
184 Записывает в At(XYZ) значение NewValue
```

<a id="sym-1438074"></a>

## UE::Geometry::TDenseGrid3::ProcessValue

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 189 · function

```
void UE::Geometry::TDenseGrid3::ProcessValue(int32 X,int32 Y,int32 Z,ProcessFunc Func)
```

Передаёт управление Process с аргументами X, Y, Z, Func. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Process(X, Y, Z, Func)
```

<a id="sym-1438075"></a>

## UE::Geometry::TDenseGrid3::ProcessValue

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 196 · function

```
void UE::Geometry::TDenseGrid3::ProcessValue(const FVector3i & XYZ,ProcessFunc Func)
```

Передаёт управление Process с аргументами XYZ, Func. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает Process(XYZ, Func)
```

<a id="sym-1438076"></a>

## UE::Geometry::TDenseGrid3::Process

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 205 · function

```
void UE::Geometry::TDenseGrid3::Process(ProcessFunc Func)
```

AST · строки 205–211

```
207 Цикл — for (int64 Idx = 0, N = Num(); Idx < N; ++Idx)
209   Вызывает Func(Buffer[Idx])
```

<a id="sym-1438077"></a>

## UE::Geometry::TDenseGrid3::Process

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 217 · function

```
void UE::Geometry::TDenseGrid3::Process(int32 X,int32 Y,int32 Z,ProcessFunc Func)
```

AST · строки 217–220

```
219 Вызывает Func(At(X, Y, Z))
```

<a id="sym-1438078"></a>

## UE::Geometry::TDenseGrid3::Process

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 226 · function

```
void UE::Geometry::TDenseGrid3::Process(const FVector3i & XYZ,ProcessFunc Func)
```

AST · строки 226–229

```
228 Вызывает Func(At(XYZ))
```

<a id="sym-1438079"></a>

## UE::Geometry::TDenseGrid3::GetXPair

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 231 · function

```
void UE::Geometry::TDenseGrid3::GetXPair(int32 X0,int32 Y,int32 Z,ElemType & AOut,ElemType & BOut) const
```

AST · строки 231–236

```
233 Объявляет — const int64 Offset = static_cast<int64>(Dimensions.X) * (static_cast<int64>(Y) + static_cast<int64>(Dimensions.Y) * static_cast<int64>(Z));
234 Записывает в AOut значение Buffer[Offset + static_cast<int64>(X0)]
235 Записывает в BOut значение Buffer[Offset + static_cast<int64>(X0) + 1]
```

<a id="sym-1438080"></a>

## UE::Geometry::TDenseGrid3::Bounds

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 238 · function

```
FAxisAlignedBox3i UE::Geometry::TDenseGrid3::Bounds() const
```

Возвращает результат FAxisAlignedBox3i с аргументами {0, 0, 0}, {Dimensions.X, Dimensions.Y, Dimensions.Z}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает FAxisAlignedBox3i({0, 0, 0}, {Dimensions.X, Dimensions.Y, Dimensions.Z})
```

<a id="sym-1438081"></a>

## UE::Geometry::TDenseGrid3::BoundsInclusive

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 243 · function

```
FAxisAlignedBox3i UE::Geometry::TDenseGrid3::BoundsInclusive() const
```

Возвращает результат FAxisAlignedBox3i с аргументами {0, 0, 0}, {Dimensions.X - 1, Dimensions.Y - 1, Dimensions.Z - 1}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает FAxisAlignedBox3i({0, 0, 0}, {Dimensions.X - 1, Dimensions.Y - 1, Dimensions.Z - 1})
```

<a id="sym-1438082"></a>

## UE::Geometry::TDenseGrid3::ToIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 249 · function

```
FVector3i UE::Geometry::TDenseGrid3::ToIndex(int32 Index) const
```

Возвращает результат GetCoords с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает GetCoords(Index)
```

<a id="sym-1438083"></a>

## UE::Geometry::TDenseGrid3::GetCoords

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 254 · function

```
FVector3i UE::Geometry::TDenseGrid3::GetCoords(int64 Index) const
```

AST · строки 254–261

```
256 Вызывает checkSlow(Index >= 0)
257 Объявляет — const int32 X = static_cast<int32>(Index % static_cast<int64>(Dimensions.X));
258 Объявляет — const int32 Y = static_cast<int32>((Index / static_cast<int64>(Dimensions.X)) % static_cast<int64>(Dimensions.Y));
259 Объявляет — const int32 Z = static_cast<int32>(Index / (static_cast<int64>(Dimensions.X) * static_cast<int64>(Dimensions.Y)));
260 Возвращает FVector3i(X, Y, Z)
```

<a id="sym-1438084"></a>

## UE::Geometry::TDenseGrid3::ToLinear

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 264 · function

```
int32 UE::Geometry::TDenseGrid3::ToLinear(int32 X,int32 Y,int32 Z) const
```

Возвращает результат GetIndex с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает GetIndex(X, Y, Z)
```

<a id="sym-1438085"></a>

## UE::Geometry::TDenseGrid3::ToLinear

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 270 · function

```
int32 UE::Geometry::TDenseGrid3::ToLinear(const FVector3i & XYZ) const
```

Возвращает результат GetIndex с аргументами XYZ.X, XYZ.Y, XYZ.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает GetIndex(XYZ.X, XYZ.Y, XYZ.Z)
```

<a id="sym-1438086"></a>

## UE::Geometry::TDenseGrid3::GetIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 275 · function

```
int64 UE::Geometry::TDenseGrid3::GetIndex(int32 X,int32 Y,int32 Z) const
```

AST · строки 275–278

```
277 Возвращает X + static_cast<int64>(Dimensions.X) * (Y + static_cast<int64>(Dimensions.Y) * Z)
```

<a id="sym-1438087"></a>

## UE::Geometry::TDenseGrid3::GetIndex

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 280 · function

```
int64 UE::Geometry::TDenseGrid3::GetIndex(const FVector3i & XYZ) const
```

Возвращает результат GetIndex с аргументами XYZ.X, XYZ.Y, XYZ.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает GetIndex(XYZ.X, XYZ.Y, XYZ.Z)
```

<a id="sym-1438088"></a>

## UE::Geometry::DenseGrid::AtomicIncrement

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 295 · function

```
void UE::Geometry::DenseGrid::AtomicIncrement(FDenseGrid3i & Grid,int32 X,int32 Y,int32 Z)
```

AST · строки 295–298

```
297 Вызывает FPlatformAtomics::InterlockedIncrement(&Grid.At(X,Y,Z))
```

<a id="sym-1438089"></a>

## UE::Geometry::DenseGrid::AtomicDecrement

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 300 · function

```
void UE::Geometry::DenseGrid::AtomicDecrement(FDenseGrid3i & Grid,int32 X,int32 Y,int32 Z)
```

AST · строки 300–303

```
302 Вызывает FPlatformAtomics::InterlockedDecrement(&Grid.At(X, Y, Z))
```

<a id="sym-1438090"></a>

## UE::Geometry::DenseGrid::AtomicIncDec

Source/Runtime/GeometryCore/Public/Spatial/DenseGrid3.h, строка 305 · function

```
void UE::Geometry::DenseGrid::AtomicIncDec(FDenseGrid3i & Grid,int32 X,int32 Y,int32 Z,bool bDecrement=false)
```

AST · строки 305–315

```
307 Если (bDecrement)
309   Вызывает FPlatformAtomics::InterlockedDecrement(&Grid.At(X, Y, Z))
311 Иначе
313   Вызывает FPlatformAtomics::InterlockedIncrement(&Grid.At(X, Y, Z))
```

<a id="sym-1438091"></a>

## FastTriWinding::ComputeCoeffsSerial

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 30 · function

```
void FastTriWinding::ComputeCoeffsSerial(const TriangleMeshType & Mesh,const IterableTriangleIndices & Triangles,const FMeshTriInfoCache & TriCache,FVector3d & P,double & R,FVector3d & Order1,FMatrix3d & Order2)
```

AST · строки 30–73

```
37 Записывает в P значение FVector3d::Zero()
38 Записывает в Order1 значение FVector3d::Zero()
39 Записывает в Order2 значение FMatrix3d::Zero()
40 Записывает в R значение 0
43 Объявляет — FVector3d P0 = FVector3d::Zero(), P1 = FVector3d::Zero(), P2 = FVector3d::Zero();
44 Объявляет — double sum_area = 0;
45 Перебор — for (int tid : Triangles)
47   Объявляет — double Area = TriCache.Areas[tid];
48   Обновляет sum_area операцией += с Area
49   Обновляет P операцией += с Area * TriCache.Centroids[tid]
51 Обновляет P операцией /= с sum_area
55 Объявляет — FVector3d n, c;
56 Объявляет — double a = 0;
57 Объявляет — double RSq = 0;
58 Перебор — for (int tid : Triangles)
60   Вызывает Mesh.GetTriVertices(tid, P0, P1, P2)
61   Вызывает TriCache.GetTriInfo(tid, n, a, c)
63   Обновляет Order1 операцией += с a * n
65   Объявляет — FVector3d dcp = c - P;
66   Обновляет Order2 операцией += с a * FMatrix3d(dcp, n)
69   Объявляет — double MaxDistSq = FMath::Max3(DistanceSquared(P0,P), DistanceSquared(P1,P), DistanceSquared(P2,P));
70   Записывает в RSq значение FMath::Max(RSq, MaxDistSq)
72 Записывает в R значение FMath::Sqrt(RSq)
```

<a id="sym-1438092"></a>

## FastTriWinding::ComputeCoeffs

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 84 · function

```
void FastTriWinding::ComputeCoeffs(const TriangleMeshType & Mesh,const TArray<int> & TriangleArray,const FMeshTriInfoCache & TriCache,FVector3d & P,double & R,FVector3d & Order1,FMatrix3d & Order2,int NumTasks=16)
```

AST · строки 84–184

```
94 Объявляет — constexpr int ParallelThreshold = 3000;
95 Если (TriangleArray.Num() < ParallelThreshold)
97   Вызывает ComputeCoeffsSerial(Mesh, TriangleArray, TriCache, P, R, Order1, Order2)
98   Завершает вызов без значения
103 Операция — struct PData { FVector3d P; double Area; }
109 Объявляет — auto CentroidTransform = [&](int64 TriangleSubsetIndex) -> PData { int TID = TriangleArray[(int)TriangleSubsetIndex]; PData DataOut; DataOut.Area = TriCache.Areas[TID]; DataOut.P = DataOut.Area * TriCache.Centroids[TID]; return DataOut; };
119 Объявляет — auto CentroidReduce = [](const PData& A, const PData& B) -> PData { PData Out; Out.P = A.P + B.P; Out.Area = A.Area + B.Area; return Out; };
127 Объявляет — PData CentroidData = ParallelTransformReduce(TriangleArray.Num(), PData{ FVector3d::Zero(), 0.0}, CentroidTransform, CentroidReduce, NumTasks);
129 Обновляет CentroidData.P операцией /= с CentroidData.Area
133 Операция — struct OrderData { FVector3d Order1; FMatrix3d Order2; double RSq; }
140 Объявляет — auto ExpansionTransform = [&, P = CentroidData.P](int32 TriangleSubsetIndex) -> OrderData { int tid = TriangleArray[(int)TriangleSubsetIndex]; FVector3d P0, P1, P2; Mesh.GetTriVertices(tid, P0, P1, P2); FVector3d n, c; double a; TriCache.GetTriInfo(tid, n, a, c); OrderData DataOut; DataOut.Order1 = a * n; FVector3d dcp = c - P; DataOut.Order2 = a * FMatrix3d(dcp, n); // this is just for return value... double MaxDistSq = FMath::Max3(DistanceSquared(P0, P), DistanceSquared(P1, P), DistanceSquared(P2, P)); DataOut.RSq = MaxDistSq; return DataOut; };
163 Объявляет — auto ExpansionReduce = [](const OrderData& A, const OrderData& B) -> OrderData { OrderData Out; Out.Order1 = A.Order1 + B.Order1; Out.Order2 = A.Order2 + B.Order2; Out.RSq = FMath::Max(A.RSq, B.RSq); return Out; };
172 Объявляет — OrderData Orders = ParallelTransformReduce(TriangleArray.Num(), OrderData{ FVector3d::Zero(), FMatrix3d::Zero(), 0.0 }, ExpansionTransform, ExpansionReduce, NumTasks);
180 Записывает в P значение CentroidData.P
181 Записывает в R значение FMath::Sqrt(Orders.RSq)
182 Записывает в Order1 значение Orders.Order1
183 Записывает в Order2 значение Orders.Order2
```

<a id="sym-1438093"></a>

## FastTriWinding::ComputeCoeffs::__anonc5c6b23b0102

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 110 · function

```
PData FastTriWinding::ComputeCoeffs::__anonc5c6b23b0102(int64 TriangleSubsetIndex)
```

Лямбда AST · строки 110–117

```
109 Захват лямбды — [&]
111 Объявляет — int TID = TriangleArray[(int)TriangleSubsetIndex];
113 Объявляет — PData DataOut;
114 Записывает в DataOut.Area значение TriCache.Areas[TID]
115 Записывает в DataOut.P значение DataOut.Area * TriCache.Centroids[TID]
116 Возвращает DataOut
```

<a id="sym-1438094"></a>

## FastTriWinding::ComputeCoeffs::__anonc5c6b23b0202

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 120 · function

```
PData FastTriWinding::ComputeCoeffs::__anonc5c6b23b0202(const PData& A, const PData& B)
```

Лямбда AST · строки 120–125

```
119 Захват лямбды — []
121 Объявляет — PData Out;
122 Записывает в Out.P значение A.P + B.P
123 Записывает в Out.Area значение A.Area + B.Area
124 Возвращает Out
```

<a id="sym-1438095"></a>

## FastTriWinding::ComputeCoeffs::__anonc5c6b23b0302

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 141 · function

```
OrderData FastTriWinding::ComputeCoeffs::__anonc5c6b23b0302(int32 TriangleSubsetIndex)
```

Лямбда AST · строки 141–161

```
140 Захват лямбды — [&, P = CentroidData.P]
142 Объявляет — int tid = TriangleArray[(int)TriangleSubsetIndex];
143 Объявляет — FVector3d P0, P1, P2;
144 Вызывает Mesh.GetTriVertices(tid, P0, P1, P2)
146 Объявляет — FVector3d n, c;
147 Объявляет — double a;
148 Вызывает TriCache.GetTriInfo(tid, n, a, c)
150 Объявляет — OrderData DataOut;
151 Записывает в DataOut.Order1 значение a * n
153 Объявляет — FVector3d dcp = c - P;
154 Записывает в DataOut.Order2 значение a * FMatrix3d(dcp, n)
157 Объявляет — double MaxDistSq = FMath::Max3(DistanceSquared(P0, P), DistanceSquared(P1, P), DistanceSquared(P2, P));
158 Записывает в DataOut.RSq значение MaxDistSq
160 Возвращает DataOut
```

<a id="sym-1438096"></a>

## FastTriWinding::ComputeCoeffs::__anonc5c6b23b0402

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 164 · function

```
OrderData FastTriWinding::ComputeCoeffs::__anonc5c6b23b0402(const OrderData& A, const OrderData& B)
```

Лямбда AST · строки 164–170

```
163 Захват лямбды — []
165 Объявляет — OrderData Out;
166 Записывает в Out.Order1 значение A.Order1 + B.Order1
167 Записывает в Out.Order2 значение A.Order2 + B.Order2
168 Записывает в Out.RSq значение FMath::Max(A.RSq, B.RSq)
169 Возвращает Out
```

<a id="sym-1438097"></a>

## FastTriWinding::ComputeCoeffs

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 196 · function

```
void FastTriWinding::ComputeCoeffs(const TriangleMeshType & Mesh,const TSet<int> & TriangleSet,const FMeshTriInfoCache & TriCache,FVector3d & P,double & R,FVector3d & Order1,FMatrix3d & Order2,int NumTasks=16)
```

AST · строки 196–216

```
206 Объявляет — constexpr int ParallelThreshold = 3000;
207 Если (TriangleSet.Num() < ParallelThreshold)
209   Вызывает ComputeCoeffsSerial(Mesh, TriangleSet, TriCache, P, R, Order1, Order2)
210   Завершает вызов без значения
213 Объявляет — TArray<int> TriangleArray = TriangleSet.Array();
214 Вызывает ComputeCoeffs(Mesh, TriangleArray, TriCache, P, R, Order1, Order2, NumTasks)
```

<a id="sym-1438098"></a>

## FastTriWinding::EvaluateOrder1Approx

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 222 · function

```
double FastTriWinding::EvaluateOrder1Approx(const FVector3d & Center,const FVector3d & Order1Coeff,const FVector3d & Q)
```

AST · строки 222–228

```
224 Объявляет — FVector3d dpq = (Center - Q);
225 Объявляет — double len = dpq.Length();
227 Возвращает (1.0 / FMathd::FourPi) * Order1Coeff.Dot(dpq / (len * len * len))
```

<a id="sym-1438099"></a>

## FastTriWinding::EvaluateOrder2Approx

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 233 · function

```
double FastTriWinding::EvaluateOrder2Approx(const FVector3d & Center,const FVector3d & Order1Coeff,const FMatrix3d & Order2Coeff,const FVector3d & Q)
```

AST · строки 233–256

```
235 Объявляет — FVector3d dpq = (Center - Q);
236 Объявляет — double len = dpq.Length();
237 Объявляет — double len3 = len * len * len;
238 Объявляет — double fourPi_len3 = 1.0 / (FMathd::FourPi * len3);
240 Объявляет — double Order1 = fourPi_len3 * Order1Coeff.Dot(dpq);
243 Объявляет — double c = -3.0 / (FMathd::FourPi * len3 * len * len);
248 Объявляет — FMatrix3d hessian( fourPi_len3 + c * dpq.X * dpq.X, c * dpq.X * dpq.Y, c * dpq.X * dpq.Z, c * dpq.Y * dpq.X, fourPi_len3 + c * dpq.Y * dpq.Y, c * dpq.Y * dpq.Z, c * dpq.Z * dpq.X, c * dpq.Z * dpq.Y, fourPi_len3 + c * dpq.Z * dpq.Z);
253 Объявляет — double Order2 = Order2Coeff.InnerProduct(hessian);
255 Возвращает Order1 + Order2
```

<a id="sym-1438100"></a>

## FastTriWinding::Order1Approx

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 261 · function

```
double FastTriWinding::Order1Approx(const FTriangle3d & T,const FVector3d & P,const FVector3d & XN,double XA,const FVector3d & Q)
```

AST · строки 261–270

```
263 Объявляет — FVector3d at0 = XA * XN;
265 Объявляет — FVector3d dpq = (P - Q);
266 Объявляет — double len = dpq.Length();
267 Объявляет — double len3 = len * len * len;
269 Возвращает (1.0 / FMathd::FourPi) * at0.Dot(dpq / (len * len * len))
```

<a id="sym-1438101"></a>

## FastTriWinding::Order2Approx

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 275 · function

```
double FastTriWinding::Order2Approx(const FTriangle3d & T,const FVector3d & P,const FVector3d & XN,double XA,const FVector3d & Q)
```

AST · строки 275–299

```
277 Объявляет — FVector3d dpq = (P - Q);
279 Объявляет — double len = dpq.Length();
280 Объявляет — double len3 = len * len * len;
283 Объявляет — double Order1 = (XA / FMathd::FourPi) * XN.Dot(dpq / len3);
286 Объявляет — FMatrix3d xqxq(dpq, dpq);
287 Обновляет xqxq операцией *= с 3.0 / (FMathd::FourPi * len3 * len * len)
288 Объявляет — double diag = 1 / (FMathd::FourPi * len3);
289 Объявляет — FMatrix3d hessian = FMatrix3d(diag, diag, diag) - xqxq;
292 Объявляет — FVector3d centroid( (T.V[0].X + T.V[1].X + T.V[2].X) / 3.0, (T.V[0].Y + T.V[1].Y + T.V[2].Y) / 3.0, (T.V[0].Z + T.V[1].Z + T.V[2].Z) / 3.0);
294 Объявляет — FVector3d dcp = centroid - P;
295 Объявляет — FMatrix3d o2_lhs(dcp, XN);
296 Объявляет — double Order2 = XA * o2_lhs.InnerProduct(hessian);
298 Возвращает Order1 + Order2
```

<a id="sym-1438102"></a>

## UE::Geometry::TFastWindingTree::TFastWindingTree

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 343 · function

```
UE::Geometry::TFastWindingTree::TFastWindingTree(TMeshAABBTree3<TriangleMeshType> * TreeToRef,bool bAutoBuild=true)
```

Передаёт управление SetTree с аргументами TreeToRef, bAutoBuild. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает SetTree(TreeToRef, bAutoBuild)
```

<a id="sym-1438103"></a>

## UE::Geometry::TFastWindingTree::SetTree

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 348 · function

```
void UE::Geometry::TFastWindingTree::SetTree(TMeshAABBTree3<TriangleMeshType> * TreeToRef,bool bAutoBuild=true)
```

AST · строки 348–355

```
350 Записывает в this->Tree значение TreeToRef
351 Если (bAutoBuild)
353   Вызывает Build(true)
```

<a id="sym-1438104"></a>

## UE::Geometry::TFastWindingTree::GetTree

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 357 · function

```
TMeshAABBTree3<TriangleMeshType> * UE::Geometry::TFastWindingTree::GetTree() const
```

AST · строки 357–360

```
359 Возвращает Tree
```

<a id="sym-1438105"></a>

## UE::Geometry::TFastWindingTree::Build

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 362 · function

```
void UE::Geometry::TFastWindingTree::Build(bool bForceRebuild=true)
```

AST · строки 362–374

```
364 Вызывает check(Tree)
365 Если ( Tree->IsValid(false) == false )
367   Вызывает Tree->Build()
369 Если (bForceRebuild || FastWindingCacheMeshChangeStamp != Tree->MeshChangeStamp)
371   Вызывает build_fast_winding_cache()
372   Записывает в FastWindingCacheMeshChangeStamp значение Tree->MeshChangeStamp
```

<a id="sym-1438106"></a>

## UE::Geometry::TFastWindingTree::IsBuilt

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 376 · function

```
bool UE::Geometry::TFastWindingTree::IsBuilt() const
```

AST · строки 376–379

```
378 Возвращает Tree->IsValid(false) && FastWindingCacheMeshChangeStamp == Tree->MeshChangeStamp
```

<a id="sym-1438107"></a>

## UE::Geometry::TFastWindingTree::FastWindingNumber

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 387 · function

```
double UE::Geometry::TFastWindingTree::FastWindingNumber(const FVector3d & P)
```

AST · строки 387–392

```
389 Вызывает Build(false)
390 Объявляет — double sum = branch_fast_winding_num(Tree->RootIndex, P);
391 Возвращает sum
```

<a id="sym-1438108"></a>

## UE::Geometry::TFastWindingTree::FastWindingNumber

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 397 · function

```
double UE::Geometry::TFastWindingTree::FastWindingNumber(const FVector3d & P) const
```

AST · строки 397–402

```
399 Вызывает checkSlow(IsBuilt())
400 Объявляет — double sum = branch_fast_winding_num(Tree->RootIndex, P);
401 Возвращает sum
```

<a id="sym-1438109"></a>

## UE::Geometry::TFastWindingTree::IsInside

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 407 · function

```
bool UE::Geometry::TFastWindingTree::IsInside(const FVector3d & P,double WindingIsoThreshold=0.5) const
```

AST · строки 407–410

```
409 Возвращает FastWindingNumber(P) > WindingIsoThreshold
```

<a id="sym-1438110"></a>

## UE::Geometry::TFastWindingTree::branch_fast_winding_num

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 414 · function

```
double UE::Geometry::TFastWindingTree::branch_fast_winding_num(int IBox,FVector3d P) const
```

AST · строки 414–479

```
416 Объявляет — double branch_sum = 0;
418 Объявляет — int idx = Tree->BoxToIndex[IBox];
419 Если (idx < Tree->TrianglesEnd)
421   Объявляет — int num_tris = Tree->IndexList[idx];
422   Цикл — for (int i = 1; i <= num_tris; ++i)
424     Объявляет — FVector3d a, b, c;
425     Объявляет — int ti = Tree->IndexList[idx + i];
426     Вызывает Tree->Mesh->GetTriVertices(ti, a, b, c)
427     Объявляет — double angle = VectorUtil::TriSolidAngle(a, b, c, P);
428     Обновляет branch_sum операцией += с angle
430   Обновляет branch_sum операцией /= с FMathd::FourPi
432 Иначе
434   Объявляет — int iChild1 = Tree->IndexList[idx];
435   Если (iChild1 < 0)
437     Записывает в iChild1 значение (-iChild1) - 1
441     Объявляет — bool contained = Tree->box_contains(iChild1, P);
442     Если (contained == false && can_use_fast_winding_cache(iChild1, P))
444       Обновляет branch_sum операцией += с evaluate_box_fast_winding_cache(iChild1, P)
446     Иначе
448       Обновляет branch_sum операцией += с branch_fast_winding_num(iChild1, P)
451   Иначе
453     Записывает в iChild1 значение iChild1 - 1
454     Объявляет — int iChild2 = Tree->IndexList[idx + 1] - 1;
456     Объявляет — bool contained1 = Tree->box_contains(iChild1, P);
457     Если (contained1 == false && can_use_fast_winding_cache(iChild1, P))
459       Обновляет branch_sum операцией += с evaluate_box_fast_winding_cache(iChild1, P)
461     Иначе
463       Обновляет branch_sum операцией += с branch_fast_winding_num(iChild1, P)
466     Объявляет — bool contained2 = Tree->box_contains(iChild2, P);
467     Если (contained2 == false && can_use_fast_winding_cache(iChild2, P))
469       Обновляет branch_sum операцией += с evaluate_box_fast_winding_cache(iChild2, P)
471     Иначе
473       Обновляет branch_sum операцией += с branch_fast_winding_num(iChild2, P)
478 Возвращает branch_sum
```

<a id="sym-1438111"></a>

## UE::Geometry::TFastWindingTree::build_fast_winding_cache

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 481 · function

```
void UE::Geometry::TFastWindingTree::build_fast_winding_cache()
```

AST · строки 481–503

```
485 Объявляет — constexpr int WINDING_CACHE_THRESH = 1;
488 Объявляет — FMeshTriInfoCache TriCache = FMeshTriInfoCache::BuildTriInfoCache(*Tree->Mesh);
491 Цикл — for (FastWindingCacheOffset = 0; FastWindingCacheOffset < Tree->BoxToIndex.Num(); ++FastWindingCacheOffset)
493   Если (Tree->BoxToIndex[FastWindingCacheOffset] >= Tree->TrianglesEnd)
495     Выходит из ближайшего цикла или switch — break;
498 Объявляет — int32 CacheSize = Tree->BoxToIndex.Num() - FastWindingCacheOffset;
499 Вызывает FastWindingCache.Empty(CacheSize)
500 Вызывает FastWindingCache.Init({ .bValid = false }, CacheSize)
501 Объявляет — TOptional<TArray<int>> root_hash;
502 Вызывает build_fast_winding_cache(Tree->RootIndex, 0, WINDING_CACHE_THRESH, root_hash, TriCache)
```

<a id="sym-1438112"></a>

## UE::Geometry::TFastWindingTree::build_fast_winding_cache

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 504 · function

```
int UE::Geometry::TFastWindingTree::build_fast_winding_cache(int IBox,int Depth,int TriCountThresh,TOptional<TArray<int>> & TriArray,const FMeshTriInfoCache & TriCache)
```

AST · строки 504–576

```
506 Вызывает TriArray.Reset()
508 Объявляет — int idx = Tree->BoxToIndex[IBox];
509 Если (idx < Tree->TrianglesEnd)
511   Объявляет — int num_tris = Tree->IndexList[idx];
512   Возвращает num_tris
514 Иначе
516   Объявляет — int iChild1 = Tree->IndexList[idx];
517   Если (iChild1 < 0)
519     Записывает в iChild1 значение (-iChild1) - 1
520     Объявляет — int num_child_tris = build_fast_winding_cache(iChild1, Depth + 1, TriCountThresh, TriArray, TriCache);
523     Возвращает num_child_tris
525   Иначе
527     Записывает в iChild1 значение iChild1 - 1
528     Объявляет — int iChild2 = Tree->IndexList[idx + 1] - 1;
532     Объявляет — TOptional<TArray<int>> child2_array;
533     Объявляет — int num_tris_1 = build_fast_winding_cache(iChild1, Depth + 1, TriCountThresh, TriArray, TriCache);
534     Объявляет — int num_tris_2 = build_fast_winding_cache(iChild2, Depth + 1, TriCountThresh, child2_array, TriCache);
535     Объявляет — bool build_cache = (num_tris_1 + num_tris_2 > TriCountThresh);
537     Если (Depth == 0)
539       Возвращает num_tris_1 + num_tris_2
543     Если (TriArray.IsSet() || child2_array.IsSet() || build_cache)
545       Если (!TriArray.IsSet() && child2_array.IsSet())
547         Вызывает collect_triangles(iChild1, child2_array.GetValue())
548         Записывает в TriArray значение MoveTemp(child2_array)
550       Иначе
552         Если (!TriArray.IsSet())
554           Вызывает TriArray.Emplace()
555           Вызывает collect_triangles(iChild1, TriArray.GetValue())
557         Если (!child2_array.IsSet())
559           Вызывает collect_triangles(iChild2, TriArray.GetValue())
561         Иначе
563           Вызывает TriArray->Append(child2_array.GetValue())
567     Если (build_cache)
569       Вызывает check(TriArray.IsSet())
570       Вызывает make_box_fast_winding_cache(IBox, TriArray.GetValue(), TriCache)
573     Возвращает (num_tris_1 + num_tris_2)
```

<a id="sym-1438113"></a>

## UE::Geometry::TFastWindingTree::can_use_fast_winding_cache

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 579 · function

```
bool UE::Geometry::TFastWindingTree::can_use_fast_winding_cache(int IBox,const FVector3d & Q) const
```

AST · строки 579–596

```
581 Объявляет — int32 CacheIdx = IBox - FastWindingCacheOffset;
582 Если (CacheIdx < 0)
584   Возвращает false
587 Объявляет — const FWNInfo& CacheInfo = FastWindingCache[CacheIdx];
588 Если (!CacheInfo.bValid)
590   Возвращает false
593 Объявляет — double DistQP_Sq = DistanceSquared(CacheInfo.Center, Q);
594 Объявляет — double DistThreshold = FWNBeta * CacheInfo.R;
595 Возвращает DistQP_Sq > DistThreshold * DistThreshold
```

<a id="sym-1438114"></a>

## UE::Geometry::TFastWindingTree::make_box_fast_winding_cache

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 599 · function

```
void UE::Geometry::TFastWindingTree::make_box_fast_winding_cache(int IBox,const TArray<int> & Triangles,const FMeshTriInfoCache & TriCache)
```

AST · строки 599–609

```
601 Вызывает check(!FastWindingCache[IBox - FastWindingCacheOffset].bValid)
604 Объявляет — FWNInfo cacheInfo;
605 Вызывает FastTriWinding::ComputeCoeffs(*Tree->Mesh, Triangles, TriCache, cacheInfo.Center, cacheInfo.R, cacheInfo.Order1Vec, cacheInfo.Order2Mat)
606 Записывает в cacheInfo.bValid значение true
608 Записывает в FastWindingCache[IBox - FastWindingCacheOffset] значение cacheInfo
```

<a id="sym-1438115"></a>

## UE::Geometry::TFastWindingTree::evaluate_box_fast_winding_cache

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 612 · function

```
double UE::Geometry::TFastWindingTree::evaluate_box_fast_winding_cache(int IBox,const FVector3d & Q) const
```

AST · строки 612–624

```
614 Объявляет — const FWNInfo& cacheInfo = FastWindingCache[IBox - FastWindingCacheOffset];
616 Если (FWNApproxOrder == 2)
618   Возвращает FastTriWinding::EvaluateOrder2Approx(cacheInfo.Center, cacheInfo.Order1Vec, cacheInfo.Order2Mat, Q)
620 Иначе
622   Возвращает FastTriWinding::EvaluateOrder1Approx(cacheInfo.Center, cacheInfo.Order1Vec, Q)
```

<a id="sym-1438116"></a>

## UE::Geometry::TFastWindingTree::collect_triangles

Source/Runtime/GeometryCore/Public/Spatial/FastWinding.h, строка 627 · function

```
void UE::Geometry::TFastWindingTree::collect_triangles(int IBox,TArray<int> & Triangles)
```

AST · строки 627–651

```
629 Объявляет — int idx = Tree->BoxToIndex[IBox];
630 Если (idx < Tree->TrianglesEnd)
632   Объявляет — int num_tris = Tree->IndexList[idx];
633   Цикл — for (int i = 1; i <= num_tris; ++i)
635     Вызывает Triangles.Add(Tree->IndexList[idx + i])
638 Иначе
640   Объявляет — int iChild1 = Tree->IndexList[idx];
641   Если (iChild1 < 0)
643     Вызывает collect_triangles((-iChild1) - 1, Triangles)
645   Иначе
647     Вызывает collect_triangles(iChild1 - 1, Triangles)
648     Вызывает collect_triangles(Tree->IndexList[idx + 1] - 1, Triangles)
```

<a id="sym-1438117"></a>

## UE::Geometry::FGeometrySet3::Reset

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 34 · prototype

```
void UE::Geometry::FGeometrySet3::Reset(bool bPoints=true,bool bCurves=true)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433885)

Комментарий исходника

```
@param bPoints if true, discard all points
@param bCurves if true, discard all polycurves
```

<a id="sym-1438118"></a>

## UE::Geometry::FGeometrySet3::AddPoint

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 37 · prototype

```
void UE::Geometry::FGeometrySet3::AddPoint(int PointID,const FVector3d & Position)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433886)

Комментарий исходника

```
Add a point with given PointID at the given Position
```

<a id="sym-1438119"></a>

## UE::Geometry::FGeometrySet3::AddCurve

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 39 · prototype

```
void UE::Geometry::FGeometrySet3::AddCurve(int CurveID,const FPolyline3d & Polyline)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433887)

Комментарий исходника

```
Add a polycurve with given CurveID and the give Polyline
```

<a id="sym-1438120"></a>

## UE::Geometry::FGeometrySet3::RemovePoint

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 42 · prototype

```
void UE::Geometry::FGeometrySet3::RemovePoint(int PointID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433888)

Комментарий исходника

```
Remove a point with given PointID.
```

<a id="sym-1438121"></a>

## UE::Geometry::FGeometrySet3::RemoveCurve

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 44 · prototype

```
void UE::Geometry::FGeometrySet3::RemoveCurve(int CurveID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433889)

Комментарий исходника

```
Remove a curve with given CurveID.
```

<a id="sym-1438122"></a>

## UE::Geometry::FGeometrySet3::UpdatePoint

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 47 · prototype

```
void UE::Geometry::FGeometrySet3::UpdatePoint(int PointID,const FVector3d & Position)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433890)

Комментарий исходника

```
Update the Position of previously-added PointID
```

<a id="sym-1438123"></a>

## UE::Geometry::FGeometrySet3::UpdateCurve

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 49 · prototype

```
void UE::Geometry::FGeometrySet3::UpdateCurve(int CurveID,const FPolyline3d & Polyline)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433891)

Комментарий исходника

```
Update the Polyline of previously-added CurveID
```

<a id="sym-1438124"></a>

## UE::Geometry::FGeometrySet3::FindNearestPointToRay

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 83 · prototype

```
bool UE::Geometry::FGeometrySet3::FindNearestPointToRay(const FRay3d & Ray,FNearest & ResultOut,TFunction<bool (const FVector3d &,const FVector3d &)> PointWithinToleranceTest) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433892)

Комментарий исходника

```
@param Ray query ray
@param ResultOut populated with information about successful nearest point result
@param PointWithinToleranceTest should return true if two 3D points are "close enough" to be considered a hit
@return true if the nearest point on Ray to some point in the set passed the PointWithinToleranceTest.
@warning PointWithinToleranceTest is called in parallel and hence must be thread-safe/re-entrant!
```

<a id="sym-1438125"></a>

## UE::Geometry::FGeometrySet3::CollectPointsNearRay

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 95 · prototype

```
bool UE::Geometry::FGeometrySet3::CollectPointsNearRay(const FRay3d & Ray,TArray<FNearest> & ResultsOut,TFunction<bool (const FVector3d &,const FVector3d &)> PointWithinToleranceTest) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433894)

Комментарий исходника

```
Like FindNearestPointToRay, but gives all elements within tolerance, rather than just the closest.

@param Ray query ray
@param ResultsOut populated with information about successful nearest point results. Not cleared in advance.
@param PointWithinToleranceTest should return true if two 3D points are "close enough" to be considered a hit
@return true if at least one result was added (ie, passed PointWithinToleranceTest).
@warning PointWithinToleranceTest is called in parallel and hence must be thread-safe/re-entrant!
```

<a id="sym-1438126"></a>

## UE::Geometry::FGeometrySet3::FindNearestCurveToRay

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 105 · prototype

```
bool UE::Geometry::FGeometrySet3::FindNearestCurveToRay(const FRay3d & Ray,FNearest & ResultOut,TFunction<bool (const FVector3d &,const FVector3d &)> PointWithinToleranceTest) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433896)

Комментарий исходника

```
@param Ray query ray
@param ResultOut populated with information about successful nearest point result
@param PointWithinToleranceTest should return true if two 3D points are "close enough" to be considered a hit
@return true if the nearest point on Ray to some curve in the set passed the PointWithinToleranceTest.
@warning PointWithinToleranceTest is called in parallel and hence must be thread-safe/re-entrant!
```

<a id="sym-1438127"></a>

## UE::Geometry::FGeometrySet3::CollectCurvesNearRay

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 117 · prototype

```
bool UE::Geometry::FGeometrySet3::CollectCurvesNearRay(const FRay3d & Ray,TArray<FNearest> & ResultsOut,TFunction<bool (const FVector3d &,const FVector3d &)> PointWithinToleranceTest) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433898)

Комментарий исходника

```
Like FindNearestCurveToRay, but gives all elements within tolerance, rather than just the closest.

@param Ray query ray
@param ResultsOut populated with information about successful nearest point results. Not cleared in advance.
@param PointWithinToleranceTest should return true if two 3D points are "close enough" to be considered a hit
@return true if at least one result was added (ie, passed PointWithinToleranceTest).
@warning PointWithinToleranceTest is called in parallel and hence must be thread-safe/re-entrant!
```

<a id="sym-1438128"></a>

## UE::Geometry::FGeometrySet3::FindAllPointsSatisfying

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 128 · function

```
bool UE::Geometry::FGeometrySet3::FindAllPointsSatisfying(PredicateType Predicate,IntContainerType & PointIDsOut) const
```

AST · строки 128–139

```
130 Вызывает PointIDsOut.Reset()
131 Перебор — for (const FPoint& Point : Points)
133   Если (Invoke(Predicate, Point.Position))
135     Вызывает PointIDsOut.Add(Point.ID)
138 Возвращает !PointIDsOut.IsEmpty()
```

<a id="sym-1438129"></a>

## UE::Geometry::FGeometrySet3::ParallelFindAllPointsSatisfying

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 145 · function

```
bool UE::Geometry::FGeometrySet3::ParallelFindAllPointsSatisfying(PredicateType Predicate,IntContainerType & PointIDsOut) const
```

AST · строки 145–165

```
147 Объявляет — TArray<bool> Flags;
148 Вызывает Flags.SetNumZeroed(Points.Num())
149 Вызывает ParallelFor(Points.Num(), [this, &Predicate, &Flags](int32 i) { if (Invoke(Predicate, Points[i].Position)) { Flags[i] = true; } })
157 Цикл — for (int32 i = 0; i < Points.Num(); ++i)
159   Если (Flags[i])
161     Вызывает PointIDsOut.Add(Points[i].ID)
164 Возвращает !PointIDsOut.IsEmpty()
```

<a id="sym-1438130"></a>

## UE::Geometry::FGeometrySet3::ParallelFindAllPointsSatisfying::__anon9590dde80102

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 150 · function

```
UE::Geometry::FGeometrySet3::ParallelFindAllPointsSatisfying::__anon9590dde80102(int32 i)
```

Лямбда AST · строки 150–155

```
149 Захват лямбды — [this, &Predicate, &Flags]
151 Если (Invoke(Predicate, Points[i].Position))
153   Записывает в Flags[i] значение true
```

<a id="sym-1438131"></a>

## UE::Geometry::FGeometrySet3::FindAllCurvesSatisfying

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 175 · function

```
bool UE::Geometry::FGeometrySet3::FindAllCurvesSatisfying(PredicateType Predicate,IntContainerType & CurveIDsOut) const
```

AST · строки 175–186

```
177 Вызывает CurveIDsOut.Reset()
178 Перебор — for (const FCurve& Curve : Curves)
180   Если (Invoke(Predicate, Curve.Geometry))
182     Вызывает CurveIDsOut.Add(Curve.ID)
185 Возвращает !CurveIDsOut.IsEmpty()
```

<a id="sym-1438132"></a>

## UE::Geometry::FGeometrySet3::ParallelFindAllCurvesSatisfying

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 192 · function

```
bool UE::Geometry::FGeometrySet3::ParallelFindAllCurvesSatisfying(PredicateType Predicate,IntContainerType & CurveIDsOut) const
```

AST · строки 192–212

```
194 Объявляет — TArray<bool> Flags;
195 Вызывает Flags.SetNumZeroed(Curves.Num())
196 Вызывает ParallelFor(Curves.Num(), [this, &Predicate, &Flags](int32 i) { if (Invoke(Predicate, Curves[i].Geometry)) { Flags[i] = true; } })
204 Цикл — for (int32 i = 0; i < Curves.Num(); ++i)
206   Если (Flags[i])
208     Вызывает CurveIDsOut.Add(Curves[i].ID)
211 Возвращает !CurveIDsOut.IsEmpty()
```

<a id="sym-1438133"></a>

## UE::Geometry::FGeometrySet3::ParallelFindAllCurvesSatisfying::__anon9590dde80202

Source/Runtime/GeometryCore/Public/Spatial/GeometrySet3.h, строка 197 · function

```
UE::Geometry::FGeometrySet3::ParallelFindAllCurvesSatisfying::__anon9590dde80202(int32 i)
```

Лямбда AST · строки 197–202

```
196 Захват лямбды — [this, &Predicate, &Flags]
198 Если (Invoke(Predicate, Curves[i].Geometry))
200   Записывает в Flags[i] значение true
```

<a id="sym-1438134"></a>

## UE::Geometry::TMeshAABBTree3::MakeDefaultSplitAxisFunc

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 75 · function

```
GetSplitAxisFunc UE::Geometry::TMeshAABBTree3::MakeDefaultSplitAxisFunc()
```

AST · строки 75–81

```
77 Возвращает [](int Depth, const FAxisAlignedBox3d&) { return Depth % 3; }
```

<a id="sym-1438135"></a>

## UE::Geometry::TMeshAABBTree3::MakeDefaultSplitAxisFunc::__anona5cf83d30102

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 78 · function

```
UE::Geometry::TMeshAABBTree3::MakeDefaultSplitAxisFunc::__anona5cf83d30102(int Depth, const FAxisAlignedBox3d&)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — []
79 Возвращает Depth % 3
```

<a id="sym-1438136"></a>

## UE::Geometry::TMeshAABBTree3::TMeshAABBTree3

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 88 · function

```
UE::Geometry::TMeshAABBTree3::TMeshAABBTree3()
```

Выполняет присваивание Mesh из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в Mesh значение nullptr
```

<a id="sym-1438137"></a>

## UE::Geometry::TMeshAABBTree3::TMeshAABBTree3

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 93 · function

```
UE::Geometry::TMeshAABBTree3::TMeshAABBTree3(const TriangleMeshType * SourceMesh,bool bAutoBuild=true)
```

Передаёт управление SetMesh с аргументами SourceMesh, bAutoBuild. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает SetMesh(SourceMesh, bAutoBuild)
```

<a id="sym-1438138"></a>

## UE::Geometry::TMeshAABBTree3::SetMesh

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 98 · function

```
void UE::Geometry::TMeshAABBTree3::SetMesh(const TriangleMeshType * SourceMesh,bool bAutoBuild=true)
```

AST · строки 98–107

```
100 Записывает в Mesh значение SourceMesh
101 Записывает в MeshChangeStamp значение 0
103 Если (bAutoBuild)
105   Вызывает Build()
```

<a id="sym-1438139"></a>

## UE::Geometry::TMeshAABBTree3::GetMesh

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 109 · function

```
const TriangleMeshType * UE::Geometry::TMeshAABBTree3::GetMesh() const
```

AST · строки 109–112

```
111 Возвращает Mesh
```

<a id="sym-1438140"></a>

## UE::Geometry::TMeshAABBTree3::IsValid

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 118 · function

```
bool UE::Geometry::TMeshAABBTree3::IsValid(bool bAllowUnsafeModifiedMeshQueries) const
```

AST · строки 118–130

```
120 Вызывает checkSlow(RootIndex >= 0)
121 Если (RootIndex < 0)
123   Возвращает false
125 Если (! bAllowUnsafeModifiedMeshQueries)
127   Возвращает (MeshChangeStamp == Mesh->GetChangeStamp())
129 Возвращает true
```

<a id="sym-1438141"></a>

## UE::Geometry::TMeshAABBTree3::SetBuildOptions

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 132 · function

```
void UE::Geometry::TMeshAABBTree3::SetBuildOptions(int32 MaxBoxTriCount,GetSplitAxisFunc && GetSplitAxisIn=MakeDefaultSplitAxisFunc ())
```

AST · строки 132–136

```
134 Записывает в TopDownLeafMaxTriCount значение MaxBoxTriCount
135 Записывает в GetSplitAxis значение MoveTemp(GetSplitAxisIn)
```

<a id="sym-1438142"></a>

## UE::Geometry::TMeshAABBTree3::Build

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 138 · function

```
void UE::Geometry::TMeshAABBTree3::Build()
```

AST · строки 138–142

```
140 Вызывает BuildTopDown(false)
141 Записывает в MeshChangeStamp значение Mesh->GetChangeStamp()
```

<a id="sym-1438143"></a>

## UE::Geometry::TMeshAABBTree3::Build

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 144 · function

```
void UE::Geometry::TMeshAABBTree3::Build(const TArray<int32> & TriangleList)
```

AST · строки 144–148

```
146 Вызывает BuildTopDown(false, TriangleList, TriangleList.Num())
147 Записывает в MeshChangeStamp значение Mesh->GetChangeStamp()
```

<a id="sym-1438144"></a>

## UE::Geometry::TMeshAABBTree3::SupportsNearestTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 150 · function

```
bool UE::Geometry::TMeshAABBTree3::SupportsNearestTriangle() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–153

```
152 Возвращает true
```

<a id="sym-1438145"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 159 · function

```
int UE::Geometry::TMeshAABBTree3::FindNearestTriangle(const FVector3d & P,double & NearestDistSqr,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 159–176

```
164 Если (bValidatePerAccess)
166   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
168     Возвращает IndexConstants::InvalidID
172 Записывает в NearestDistSqr значение (Options.MaxDistance < DOUBLE_MAX) ? Options.MaxDistance * Options.MaxDistance : DOUBLE_MAX
173 Объявляет — int tNearID = IndexConstants::InvalidID;
174 Вызывает find_nearest_tri(RootIndex, P, NearestDistSqr, tNearID, Options)
175 Возвращает tNearID
```

<a id="sym-1438146"></a>

## UE::Geometry::TMeshAABBTree3::GetBoundingBox

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 181 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshAABBTree3::GetBoundingBox() const
```

AST · строки 181–191

```
183 Если (!ensure(RootIndex >= 0))
185   Возвращает FAxisAlignedBox3d::Empty()
187 Иначе
189   Возвращает GetBox(RootIndex)
```

<a id="sym-1438147"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestPoint

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 197 · function

```
FVector3d UE::Geometry::TMeshAABBTree3::FindNearestPoint(const FVector3d & Point,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 197–209

```
201 Объявляет — double NearestDistSqr;
202 Объявляет — int32 NearTriID = FindNearestTriangle(Point, NearestDistSqr, Options);
203 Если (NearTriID >= 0)
205   Объявляет — FDistPoint3Triangle3d Query = TMeshQueries<TriangleMeshType>::TriangleDistance(*Mesh, NearTriID, Point);
206   Возвращает Query.ClosestTrianglePoint
208 Возвращает Point
```

<a id="sym-1438148"></a>

## UE::Geometry::TMeshAABBTree3::IsWithinDistanceSquared

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 217 · function

```
bool UE::Geometry::TMeshAABBTree3::IsWithinDistanceSquared(const FVector3d & Point,double ThresholdDistanceSqr,int & OutTriangleID,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 217–232

```
221 Если (bValidatePerAccess)
223   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
225     Возвращает false
229 Записывает в OutTriangleID значение IndexConstants::InvalidID
230 Вызывает find_nearest_tri<true>(RootIndex, Point, ThresholdDistanceSqr, OutTriangleID, Options)
231 Возвращает OutTriangleID != IndexConstants::InvalidID
```

<a id="sym-1438149"></a>

## UE::Geometry::TMeshAABBTree3::find_nearest_tri

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 238 · function

```
bool UE::Geometry::TMeshAABBTree3::find_nearest_tri(int IBox,const FVector3d & P,double & NearestDistSqr,int & TID,const FQueryOptions & Options) const
```

AST · строки 238–327

```
240 Объявляет — int idx = BoxToIndex[IBox];
241 Если (idx < TrianglesEnd)
243   Объявляет — int num_tris = IndexList[idx];
244   Цикл — for (int i = 1; i <= num_tris; ++i)
246     Объявляет — int ti = IndexList[idx + i];
247     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
249       Переходит к следующей итерации — continue;
251     Объявляет — double fTriDistSqr = TMeshQueries<TriangleMeshType>::TriDistanceSqr(*Mesh, ti, P);
252     Если (fTriDistSqr < NearestDistSqr)
254       Записывает в NearestDistSqr значение fTriDistSqr
255       Записывает в TID значение ti
256       Если (bEarlyStop)
258         Возвращает true
263 Иначе
265   Объявляет — int iChild1 = IndexList[idx];
266   Если (iChild1 < 0)
268     Записывает в iChild1 значение (-iChild1) - 1
269     Объявляет — double fChild1DistSqr = BoxDistanceSqr(iChild1, P);
270     Если (fChild1DistSqr <= NearestDistSqr)
272       Объявляет — bool bFoundEarly = find_nearest_tri<bEarlyStop>(iChild1, P, NearestDistSqr, TID, Options);
273       Если (bEarlyStop && bFoundEarly)
275         Возвращает true
279   Иначе
281     Записывает в iChild1 значение iChild1 - 1
282     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
284     Объявляет — double fChild1DistSqr = BoxDistanceSqr(iChild1, P);
285     Объявляет — double fChild2DistSqr = BoxDistanceSqr(iChild2, P);
286     Если (fChild1DistSqr < fChild2DistSqr)
288       Если (fChild1DistSqr < NearestDistSqr)
290         Объявляет — bool bFoundEarly1 = find_nearest_tri<bEarlyStop>(iChild1, P, NearestDistSqr, TID, Options);
291         Если (bEarlyStop && bFoundEarly1)
293           Возвращает true
295         Если (fChild2DistSqr < NearestDistSqr)
297           Объявляет — bool bFoundEarly2 = find_nearest_tri<bEarlyStop>(iChild2, P, NearestDistSqr, TID, Options);
298           Если (bEarlyStop && bFoundEarly2)
300             Возвращает true
305     Иначе
307       Если (fChild2DistSqr < NearestDistSqr)
309         Объявляет — bool bFoundEarly1 = find_nearest_tri<bEarlyStop>(iChild2, P, NearestDistSqr, TID, Options);
310         Если (bEarlyStop && bFoundEarly1)
312           Возвращает true
314         Если (fChild1DistSqr < NearestDistSqr)
316           Объявляет — bool bFoundEarly2 = find_nearest_tri<bEarlyStop>(iChild1, P, NearestDistSqr, TID, Options);
317           Если (bEarlyStop && bFoundEarly2)
319             Возвращает true
326 Возвращает false
```

<a id="sym-1438150"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestVertex

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 336 · function

```
int UE::Geometry::TMeshAABBTree3::FindNearestVertex(const FVector3d & P,double & NearestDistSqr,double MaxDist=TNumericLimits<double>::Max (),const FQueryOptions & Options=FQueryOptions ())
```

AST · строки 336–351

```
339 Если (bValidatePerAccess)
341   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
343     Возвращает IndexConstants::InvalidID
347 Записывает в NearestDistSqr значение (MaxDist < DOUBLE_MAX) ? MaxDist * MaxDist : DOUBLE_MAX
348 Объявляет — int NearestVertexID = IndexConstants::InvalidID;
349 Вызывает find_nearest_vertex(RootIndex, P, NearestDistSqr, NearestVertexID, Options)
350 Возвращает NearestVertexID
```

<a id="sym-1438151"></a>

## UE::Geometry::TMeshAABBTree3::find_nearest_vertex

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 355 · function

```
void UE::Geometry::TMeshAABBTree3::find_nearest_vertex(int IBox,const FVector3d & P,double & NearestDistSqr,int & NearestVertexID,const FQueryOptions & Options)
```

AST · строки 355–424

```
358 Объявляет — int idx = BoxToIndex[IBox];
359 Если (idx < TrianglesEnd)
361   Объявляет — int num_tris = IndexList[idx];
362   Цикл — for (int i = 1; i <= num_tris; ++i)
364     Объявляет — int ti = IndexList[idx + i];
365     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
367       Переходит к следующей итерации — continue;
369     Объявляет — FIndex3i Triangle = Mesh->GetTriangle(ti);
370     Цикл — for (int j = 0; j < 3; ++j)
372       Объявляет — double VertexDistSqr = DistanceSquared((FVector3d)Mesh->GetVertex(Triangle[j]), P);
373       Если (VertexDistSqr < NearestDistSqr)
375         Записывает в NearestDistSqr значение VertexDistSqr
376         Записывает в NearestVertexID значение Triangle[j]
381 Иначе
383   Объявляет — int iChild1 = IndexList[idx];
384   Если (iChild1 < 0)
386     Записывает в iChild1 значение (-iChild1) - 1
387     Объявляет — double fChild1DistSqr = BoxDistanceSqr(iChild1, P);
388     Если (fChild1DistSqr <= NearestDistSqr)
390       Вызывает find_nearest_vertex(iChild1, P, NearestDistSqr, NearestVertexID, Options)
393   Иначе
395     Записывает в iChild1 значение iChild1 - 1
396     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
398     Объявляет — double fChild1DistSqr = BoxDistanceSqr(iChild1, P);
399     Объявляет — double fChild2DistSqr = BoxDistanceSqr(iChild2, P);
400     Если (fChild1DistSqr < fChild2DistSqr)
402       Если (fChild1DistSqr < NearestDistSqr)
404         Вызывает find_nearest_vertex(iChild1, P, NearestDistSqr, NearestVertexID, Options)
405         Если (fChild2DistSqr < NearestDistSqr)
407           Вызывает find_nearest_vertex(iChild2, P, NearestDistSqr, NearestVertexID, Options)
411     Иначе
413       Если (fChild2DistSqr < NearestDistSqr)
415         Вызывает find_nearest_vertex(iChild2, P, NearestDistSqr, NearestVertexID, Options)
416         Если (fChild1DistSqr < NearestDistSqr)
418           Вызывает find_nearest_vertex(iChild1, P, NearestDistSqr, NearestVertexID, Options)
```

<a id="sym-1438152"></a>

## UE::Geometry::TMeshAABBTree3::SupportsTriangleRayIntersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 431 · function

```
bool UE::Geometry::TMeshAABBTree3::SupportsTriangleRayIntersection() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 431–434

```
433 Возвращает true
```

<a id="sym-1438153"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 436 · function

```
int UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle(const FRay3d & Ray,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 436–444

```
439 Объявляет — double NearestT;
440 Объявляет — int TID;
441 Объявляет — FVector3d BaryCoords;
442 Вызывает FindNearestHitTriangleImpl<FRay3d>(Ray, NearestT, TID, BaryCoords, Options)
443 Возвращает TID
```

<a id="sym-1438154"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 446 · function

```
bool UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle(const FRay3d & Ray,double & NearestT,int & TID,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 446–450

```
448 Объявляет — FVector3d BaryCoords;
449 Возвращает FindNearestHitTriangleImpl<FRay3d>(Ray, NearestT, TID, BaryCoords, Options)
```

<a id="sym-1438155"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 452 · function

```
bool UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle(const FRay3d & Ray,double & NearestT,int & TID,FVector3d & BaryCoords,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 452–457

```
456 Возвращает FindNearestHitTriangleImpl<FRay3d>(Ray, NearestT, TID, BaryCoords, Options)
```

<a id="sym-1438156"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 459 · function

```
bool UE::Geometry::TMeshAABBTree3::FindNearestHitTriangle(const FWatertightRay3d & Ray,double & NearestT,int & TID,FVector3d & BaryCoords,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 459–464

```
463 Возвращает FindNearestHitTriangleImpl<FWatertightRay3d>(Ray, NearestT, TID, BaryCoords, Options)
```

<a id="sym-1438157"></a>

## UE::Geometry::TMeshAABBTree3::FindAllHitTriangles

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 466 · function

```
bool UE::Geometry::TMeshAABBTree3::FindAllHitTriangles(const FRay3d & Ray,TArray<MeshIntersection::FHitIntersectionResult> & OutHits,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 466–471

```
470 Возвращает FindAllHitTrianglesImpl<FRay3d>(Ray, OutHits, Options)
```

<a id="sym-1438158"></a>

## UE::Geometry::TMeshAABBTree3::FindAllHitTriangles

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 473 · function

```
bool UE::Geometry::TMeshAABBTree3::FindAllHitTriangles(const FWatertightRay3d & Ray,TArray<MeshIntersection::FHitIntersectionResult> & OutHits,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 473–478

```
477 Возвращает FindAllHitTrianglesImpl<FWatertightRay3d>(Ray, OutHits, Options)
```

<a id="sym-1438159"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestHitTriangleImpl

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 482 · function

```
bool UE::Geometry::TMeshAABBTree3::FindNearestHitTriangleImpl(const RayType & Ray,double & NearestT,int & TID,FVector3d & BaryCoords,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 482–504

```
486 Записывает в TID значение IndexConstants::InvalidID
487 Записывает в BaryCoords значение FVector3d::Zero()
492 Записывает в NearestT значение (Options.MaxDistance < TNumericLimits<float>::Max()) ? Options.MaxDistance : TNumericLimits<float>::Max()
494 Если (bValidatePerAccess)
496   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
498     Возвращает false
502 Вызывает FindHitTriangle(RootIndex, Ray, NearestT, TID, BaryCoords, Options)
503 Возвращает TID != IndexConstants::InvalidID
```

<a id="sym-1438160"></a>

## UE::Geometry::TMeshAABBTree3::FindAllHitTrianglesImpl

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 507 · function

```
bool UE::Geometry::TMeshAABBTree3::FindAllHitTrianglesImpl(const RayType & Ray,TArray<MeshIntersection::FHitIntersectionResult> & OutHits,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 507–535

```
511 Если (bValidatePerAccess)
513   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
515     Возвращает false
519 Операция — using HitResult = MeshIntersection::FHitIntersectionResult;
521 Вызывает FindHitTriangles(RootIndex, Ray, OutHits, Options)
523 Если (OutHits.IsEmpty())
525   Возвращает false
529 Вызывает OutHits.Sort([](const HitResult& Hit0, const HitResult& Hit1) { return Hit0.Distance < Hit1.Distance; })
534 Возвращает true
```

<a id="sym-1438161"></a>

## UE::Geometry::TMeshAABBTree3::FindAllHitTrianglesImpl::__anona5cf83d30202

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 530 · function

```
UE::Geometry::TMeshAABBTree3::FindAllHitTrianglesImpl::__anona5cf83d30202(const HitResult& Hit0, const HitResult& Hit1)
```

Лямбда AST · строки 530–532

```
529 Захват лямбды — []
531 Возвращает Hit0.Distance < Hit1.Distance
```

<a id="sym-1438162"></a>

## UE::Geometry::TMeshAABBTree3::FindHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 539 · function

```
void UE::Geometry::TMeshAABBTree3::FindHitTriangle(int IBox,const RayType & Ray,double & NearestT,int & TID,FVector3d & BaryCoords,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 539–614

```
543 Объявляет — int idx = BoxToIndex[IBox];
544 Если (idx < TrianglesEnd)
546   Объявляет — FTriangle3d Triangle;
547   Объявляет — int num_tris = IndexList[idx];
548   Цикл — for (int i = 1; i <= num_tris; ++i)
550     Объявляет — int ti = IndexList[idx + i];
551     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
553       Переходит к следующей итерации — continue;
556     Вызывает Mesh->GetTriVertices(ti, Triangle.V[0], Triangle.V[1], Triangle.V[2])
557     Объявляет — TIntrRay3Triangle3<double, RayType> Query(Ray, Triangle);
558     Если (Query.Find())
560       Если (Query.RayParameter < NearestT)
562         Записывает в NearestT значение Query.RayParameter
563         Записывает в TID значение ti
564         Записывает в BaryCoords значение Query.TriangleBaryCoords
569 Иначе
571   Объявляет — double e = FMathd::ZeroTolerance;
573   Объявляет — int iChild1 = IndexList[idx];
574   Если (iChild1 < 0)
576     Записывает в iChild1 значение (-iChild1) - 1
577     Объявляет — double fChild1T = box_ray_intersect_t(iChild1, Ray);
578     Если (fChild1T <= NearestT + e)
580       Вызывает FindHitTriangle(iChild1, Ray, NearestT, TID, BaryCoords, Options)
583   Иначе
585     Записывает в iChild1 значение iChild1 - 1
586     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
588     Объявляет — double fChild1T = box_ray_intersect_t(iChild1, Ray);
589     Объявляет — double fChild2T = box_ray_intersect_t(iChild2, Ray);
590     Если (fChild1T < fChild2T)
592       Если (fChild1T <= NearestT + e)
594         Вызывает FindHitTriangle(iChild1, Ray, NearestT, TID, BaryCoords, Options)
595         Если (fChild2T <= NearestT + e)
597           Вызывает FindHitTriangle(iChild2, Ray, NearestT, TID, BaryCoords, Options)
601     Иначе
603       Если (fChild2T <= NearestT + e)
605         Вызывает FindHitTriangle(iChild2, Ray, NearestT, TID, BaryCoords, Options)
606         Если (fChild1T <= NearestT + e)
608           Вызывает FindHitTriangle(iChild1, Ray, NearestT, TID, BaryCoords, Options)
```

<a id="sym-1438163"></a>

## UE::Geometry::TMeshAABBTree3::FindHitTriangles

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 617 · function

```
void UE::Geometry::TMeshAABBTree3::FindHitTriangles(int IBox,const RayType & Ray,TArray<MeshIntersection::FHitIntersectionResult> & Intersections,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 617–692

```
624 Объявляет — const double MaxDistance = (Options.MaxDistance < TNumericLimits<float>::Max()) ? Options.MaxDistance : TNumericLimits<float>::Max();
625 Объявляет — static constexpr double e = FMathd::ZeroTolerance;
627 Объявляет — int idx = BoxToIndex[IBox];
628 Если (idx < TrianglesEnd)
630   Объявляет — FTriangle3d Triangle;
631   Объявляет — int num_tris = IndexList[idx];
632   Цикл — for (int i = 1; i <= num_tris; ++i)
634     Объявляет — int ti = IndexList[idx + i];
635     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
637       Переходит к следующей итерации — continue;
640     Вызывает Mesh->GetTriVertices(ti, Triangle.V[0], Triangle.V[1], Triangle.V[2])
641     Объявляет — TIntrRay3Triangle3<double, RayType> Query(Ray, Triangle);
642     Если (Query.Find() && Query.RayParameter <= MaxDistance + e)
644       Объявляет — MeshIntersection::FHitIntersectionResult NewIntersection({ti, Query.RayParameter, Query.TriangleBaryCoords});
645       Вызывает Intersections.Emplace(MoveTemp(NewIntersection))
649 Иначе
651   Объявляет — int iChild1 = IndexList[idx];
652   Если (iChild1 < 0)
654     Записывает в iChild1 значение (-iChild1) - 1
655     Объявляет — double fChild1T = box_ray_intersect_t(iChild1, Ray);
656     Если (fChild1T <= MaxDistance + e)
658       Вызывает FindHitTriangles(iChild1, Ray, Intersections, Options)
661   Иначе
663     Записывает в iChild1 значение iChild1 - 1
664     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
666     Объявляет — double fChild1T = box_ray_intersect_t(iChild1, Ray);
667     Объявляет — double fChild2T = box_ray_intersect_t(iChild2, Ray);
668     Если (fChild1T < fChild2T)
670       Если (fChild1T <= MaxDistance + e)
672         Вызывает FindHitTriangles(iChild1, Ray, Intersections, Options)
673         Если (fChild2T <= MaxDistance + e)
675           Вызывает FindHitTriangles(iChild2, Ray, Intersections, Options)
679     Иначе
681       Если (fChild2T <= MaxDistance + e)
683         Вызывает FindHitTriangles(iChild2, Ray, Intersections, Options)
684         Если (fChild1T <= MaxDistance + e)
686           Вызывает FindHitTriangles(iChild1, Ray, Intersections, Options)
```

<a id="sym-1438164"></a>

## UE::Geometry::TMeshAABBTree3::TestAnyHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 698 · function

```
bool UE::Geometry::TMeshAABBTree3::TestAnyHitTriangle(const FRay3d & Ray,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 698–712

```
700 Если (bValidatePerAccess)
702   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
704     Возвращает false
708 Объявляет — double MaxDistance = (Options.MaxDistance < TNumericLimits<float>::Max()) ? Options.MaxDistance : TNumericLimits<float>::Max();
709 Объявляет — int32 HitTID = IndexConstants::InvalidID;
710 Объявляет — bool bFoundHit = TestAnyHitTriangle(RootIndex, Ray, HitTID, MaxDistance, Options);
711 Возвращает bFoundHit
```

<a id="sym-1438165"></a>

## UE::Geometry::TMeshAABBTree3::TestAnyHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 715 · function

```
bool UE::Geometry::TMeshAABBTree3::TestAnyHitTriangle(int IBox,const FRay3d & Ray,int32 & HitTIDOut,double MaxDistance,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 715–803

```
719 Объявляет — int idx = BoxToIndex[IBox];
720 Если (idx < TrianglesEnd)
722   Объявляет — FVector3d A, B, C;
723   Объявляет — int num_tris = IndexList[idx];
724   Цикл — for (int i = 1; i <= num_tris; ++i)
726     Объявляет — int ti = IndexList[idx + i];
727     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
729       Переходит к следующей итерации — continue;
731     Вызывает Mesh->GetTriVertices(ti, A, B, C)
733     Если ( IntersectionUtil::RayTriangleTest(Ray.Origin, Ray.Direction, A,B,C) )
735       Объявляет — FIntrRay3Triangle3d Query = FIntrRay3Triangle3d(Ray, FTriangle3d(A,B,C));
736       Если (Query.Find() && Query.RayParameter < Options.MaxDistance)
738         Возвращает true
743 Иначе
745   Объявляет — double e = FMathd::ZeroTolerance;
746   Объявляет — int iChild1 = IndexList[idx];
747   Если (iChild1 < 0)
749     Записывает в iChild1 значение (-iChild1) - 1
750     Объявляет — double fChild1T = box_ray_intersect_t(iChild1, Ray);
751     Если (fChild1T <= MaxDistance + e)
753       Если (TestAnyHitTriangle(iChild1, Ray, HitTIDOut, MaxDistance, Options))
755         Возвращает true
759   Иначе
761     Записывает в iChild1 значение iChild1 - 1
762     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
764     Объявляет — double fChild1T = box_ray_intersect_t(iChild1, Ray);
765     Объявляет — double fChild2T = box_ray_intersect_t(iChild2, Ray);
766     Если (fChild1T < fChild2T)
768       Если (fChild1T <= MaxDistance + e)
770         Если (TestAnyHitTriangle(iChild1, Ray, HitTIDOut, MaxDistance, Options))
772           Возвращает true
774         Если (fChild2T <= MaxDistance + e)
776           Если (TestAnyHitTriangle(iChild2, Ray, HitTIDOut, MaxDistance, Options))
778             Возвращает true
783     Иначе
785       Если (fChild2T <= MaxDistance + e)
787         Если (TestAnyHitTriangle(iChild2, Ray, HitTIDOut, MaxDistance, Options))
789           Возвращает true
791         Если (fChild1T <= MaxDistance + e)
793           Если (TestAnyHitTriangle(iChild1, Ray, HitTIDOut, MaxDistance, Options))
795             Возвращает true
802 Возвращает false
```

<a id="sym-1438166"></a>

## UE::Geometry::TMeshAABBTree3::FindNearestTriangles

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 816 · function

```
FIndex2i UE::Geometry::TMeshAABBTree3::FindNearestTriangles(TMeshAABBTree3 & OtherTree,const TFunction<FVector3d (const FVector3d &)> & TransformF,double & Distance,const FQueryOptions & Options=FQueryOptions (),const FQueryOptions & OtherTreeOptions=FQueryOptions ())
```

AST · строки 816–839

```
821 Если (bValidatePerAccess)
823   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
825     Возвращает FIndex2i::Invalid()
829 Объявляет — double NearestSqr = FMathd::MaxReal;
830 Если (Options.MaxDistance < FMathd::MaxReal)
832   Записывает в NearestSqr значение Options.MaxDistance * Options.MaxDistance
834 Объявляет — FIndex2i NearestPair = FIndex2i::Invalid();
836 Вызывает find_nearest_triangles(RootIndex, OtherTree, TransformF, OtherTree.RootIndex, 0, NearestSqr, NearestPair, Options, OtherTreeOptions)
837 Записывает в Distance значение (NearestSqr < FMathd::MaxReal) ? FMathd::Sqrt(NearestSqr) : FMathd::MaxReal
838 Возвращает NearestPair
```

<a id="sym-1438167"></a>

## UE::Geometry::TMeshAABBTree3::SupportsPointContainment

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 843 · function

```
bool UE::Geometry::TMeshAABBTree3::SupportsPointContainment() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 843–846

```
845 Возвращает false
```

<a id="sym-1438168"></a>

## UE::Geometry::TMeshAABBTree3::IsInside

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 848 · function

```
bool UE::Geometry::TMeshAABBTree3::IsInside(const FVector3d & P) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 848–851

```
850 Возвращает false
```

<a id="sym-1438169"></a>

## UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30302

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 857 · function

```
UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30302(const FAxisAlignedBox3d& Box, int Depth)
```

Лямбда AST · строки 857–857

```
857 Захват лямбды — []
857 Возвращает true
```

<a id="sym-1438170"></a>

## UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30402

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 860 · function

```
UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30402(int BoxID, int Depth)
```

Лямбда AST · строки 860–860

```
860 Захват лямбды — []
860 Пустое тело функции.
```

<a id="sym-1438171"></a>

## UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30502

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 861 · function

```
UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30502(int TriangleID)
```

Лямбда AST · строки 861–861

```
861 Захват лямбды — []
861 Пустое тело функции.
```

<a id="sym-1438172"></a>

## UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30602

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 862 · function

```
UE::Geometry::TMeshAABBTree3::FTreeTraversal::__anona5cf83d30602(int BoxID)
```

Лямбда AST · строки 862–862

```
862 Захват лямбды — []
862 Пустое тело функции.
```

<a id="sym-1438173"></a>

## UE::Geometry::TMeshAABBTree3::DoTraversal

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 868 · function

```
void UE::Geometry::TMeshAABBTree3::DoTraversal(FTreeTraversal & Traversal,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 868–882

```
870 Если (bValidatePerAccess)
872   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
874     Завершает вызов без значения
878 Если (Traversal.NextBoxF(GetBox(RootIndex), 0))
880   Вызывает TreeTraversalImpl(RootIndex, 0, Traversal, Options)
```

<a id="sym-1438174"></a>

## UE::Geometry::TMeshAABBTree3::TreeTraversalImpl

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 886 · function

```
void UE::Geometry::TMeshAABBTree3::TreeTraversalImpl(int IBox,int Depth,FTreeTraversal & Traversal,const FQueryOptions & Options) const
```

AST · строки 886–938

```
890 Объявляет — int idx = BoxToIndex[IBox];
892 Если (idx < TrianglesEnd)
894   Вызывает Traversal.BeginBoxTrianglesF(IBox, Depth)
897   Объявляет — int n = IndexList[idx];
898   Цикл — for (int i = 1; i <= n; ++i)
900     Объявляет — int ti = IndexList[idx + i];
901     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
903       Переходит к следующей итерации — continue;
905     Вызывает Traversal.NextTriangleF(ti)
908   Вызывает Traversal.EndBoxTrianglesF(IBox)
910 Иначе
912   Объявляет — int i0 = IndexList[idx];
913   Если (i0 < 0)
916     Записывает в i0 значение (-i0) - 1
917     Если (Traversal.NextBoxF(GetBox(i0), Depth + 1))
919       Вызывает TreeTraversalImpl(i0, Depth + 1, Traversal, Options)
922   Иначе
925     Записывает в i0 значение i0 - 1
926     Если (Traversal.NextBoxF(GetBox(i0), Depth + 1))
928       Вызывает TreeTraversalImpl(i0, Depth + 1, Traversal, Options)
931     Объявляет — int i1 = IndexList[idx + 1] - 1;
932     Если (Traversal.NextBoxF(GetBox(i1), Depth + 1))
934       Вызывает TreeTraversalImpl(i1, Depth + 1, Traversal, Options)
```

<a id="sym-1438175"></a>

## UE::Geometry::TMeshAABBTree3::TestIntersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 947 · function

```
bool UE::Geometry::TMeshAABBTree3::TestIntersection(const TriangleMeshType * TestMesh,FAxisAlignedBox3d TestMeshBounds=FAxisAlignedBox3d::Empty (),const TFunction<FVector3d (const FVector3d &)> & TransformF=nullptr,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 947–994

```
953 Если (bValidatePerAccess)
955   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
957     Возвращает false
961 Если (!TestMeshBounds.IsEmpty())
963   Если (TransformF != nullptr)
965     Записывает в TestMeshBounds значение FAxisAlignedBox3d(TestMeshBounds, [&](const FVector3d& P) { return TransformF(P); })
968   Если (box_box_intersect(RootIndex, TestMeshBounds) == false)
970     Возвращает false
974 Объявляет — FTriangle3d TestTri;
975 Цикл — for (int TID = 0, N = TestMesh->MaxTriangleID(); TID < N; TID++)
977   Если (TransformF != nullptr)
979     Объявляет — FIndex3i Tri = TestMesh->GetTriangle(TID);
980     Записывает в TestTri.V[0] значение TransformF((FVector3d)TestMesh->GetVertex(Tri.A))
981     Записывает в TestTri.V[1] значение TransformF((FVector3d)TestMesh->GetVertex(Tri.B))
982     Записывает в TestTri.V[2] значение TransformF((FVector3d)TestMesh->GetVertex(Tri.C))
984   Иначе
986     Вызывает TestMesh->GetTriVertices(TID, TestTri.V[0], TestTri.V[1], TestTri.V[2])
988   Если (TestIntersection(TestTri, Options))
990     Возвращает true
993 Возвращает false
```

<a id="sym-1438176"></a>

## UE::Geometry::TMeshAABBTree3::TestIntersection::__anona5cf83d30702

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 966 · function

```
UE::Geometry::TMeshAABBTree3::TestIntersection::__anona5cf83d30702(const FVector3d& P)
```

Лямбда AST · строки 966–966

```
966 Захват лямбды — [&]
966 Возвращает TransformF(P)
```

<a id="sym-1438177"></a>

## UE::Geometry::TMeshAABBTree3::TestIntersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1001 · function

```
bool UE::Geometry::TMeshAABBTree3::TestIntersection(const TMeshAABBTree3 & OtherTree,const TFunction<FVector3d (const FVector3d &)> & TransformF=nullptr,const FQueryOptions & Options=FQueryOptions (),const FQueryOptions & OtherTreeOptions=FQueryOptions ()) const
```

AST · строки 1001–1025

```
1007 Если (bValidatePerAccess)
1009   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
1011     Возвращает false
1015 Если (find_any_intersection(RootIndex, OtherTree, TransformF, OtherTree.RootIndex, 0, [this](const FTriangle3d& A, const FTriangle3d& B) { return TMeshAABBTree3<TriangleMeshType>::TriangleIntersectionFilter(A, B); }, Options, OtherTreeOptions))
1021   Возвращает true
1024 Возвращает false
```

<a id="sym-1438178"></a>

## UE::Geometry::TMeshAABBTree3::TestIntersection::__anona5cf83d30802

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1017 · function

```
UE::Geometry::TMeshAABBTree3::TestIntersection::__anona5cf83d30802(const FTriangle3d& A, const FTriangle3d& B)
```

Лямбда AST · строки 1017–1019

```
1016 Захват лямбды — [this]
1018 Возвращает TMeshAABBTree3<TriangleMeshType>::TriangleIntersectionFilter(A, B)
```

<a id="sym-1438179"></a>

## UE::Geometry::TMeshAABBTree3::TestIntersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1030 · function

```
bool UE::Geometry::TMeshAABBTree3::TestIntersection(const FTriangle3d & Triangle,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 1030–1051

```
1035 Если (bValidatePerAccess)
1037   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
1039     Возвращает false
1043 Объявляет — FAxisAlignedBox3d triBounds(Triangle.V[0], Triangle.V[1], Triangle.V[2]);
1044 Объявляет — int interTri = find_any_intersection(RootIndex, Triangle, triBounds, [](const FTriangle3d& A, const FTriangle3d& B) { return TMeshAABBTree3<TriangleMeshType>::TriangleIntersectionFilter(A, B); }, Options);
1050 Возвращает (interTri >= 0)
```

<a id="sym-1438180"></a>

## UE::Geometry::TMeshAABBTree3::TestIntersection::__anona5cf83d30902

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1046 · function

```
UE::Geometry::TMeshAABBTree3::TestIntersection::__anona5cf83d30902(const FTriangle3d& A, const FTriangle3d& B)
```

Лямбда AST · строки 1046–1048

```
1045 Захват лямбды — []
1047 Возвращает TMeshAABBTree3<TriangleMeshType>::TriangleIntersectionFilter(A, B)
```

<a id="sym-1438181"></a>

## UE::Geometry::TMeshAABBTree3::FindAllIntersections

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1060 · function

```
MeshIntersection::FIntersectionsQueryResult UE::Geometry::TMeshAABBTree3::FindAllIntersections(const TMeshAABBTree3 & OtherTree,const TFunction<FVector3d (const FVector3d &)> & TransformF=nullptr,const FQueryOptions & Options=FQueryOptions (),const FQueryOptions & OtherTreeOptions=FQueryOptions (),TFunction<bool (FIntrTriangle3Triangle3d &)> IntersectionFn=nullptr) const
```

AST · строки 1060–1085

```
1066 Если (!IntersectionFn)
1068   Записывает в IntersectionFn значение [](FIntrTriangle3Triangle3d& Intr) { return TMeshAABBTree3<TriangleMeshType>::TriangleIntersection(Intr); }
1074 Объявляет — MeshIntersection::FIntersectionsQueryResult result;
1076 Если ( ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false )
1078   Возвращает result
1081 Вызывает find_intersections(RootIndex, OtherTree, TransformF, OtherTree.RootIndex, 0, result, IntersectionFn, Options, OtherTreeOptions)
1084 Возвращает result
```

<a id="sym-1438182"></a>

## UE::Geometry::TMeshAABBTree3::FindAllIntersections::__anona5cf83d30a02

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1069 · function

```
UE::Geometry::TMeshAABBTree3::FindAllIntersections::__anona5cf83d30a02(FIntrTriangle3Triangle3d& Intr)
```

Лямбда AST · строки 1069–1071

```
1068 Захват лямбды — []
1070 Возвращает TMeshAABBTree3<TriangleMeshType>::TriangleIntersection(Intr)
```

<a id="sym-1438183"></a>

## UE::Geometry::TMeshAABBTree3::FindAllSelfIntersections

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1094 · function

```
MeshIntersection::FIntersectionsQueryResult UE::Geometry::TMeshAABBTree3::FindAllSelfIntersections(bool bIgnoreTopoConnected=true,const FQueryOptions & Options=FQueryOptions (),TFunction<bool (FIntrTriangle3Triangle3d &)> IntersectionFn=nullptr) const
```

AST · строки 1094–1121

```
1100 Если (!IntersectionFn)
1102   Записывает в IntersectionFn значение [](FIntrTriangle3Triangle3d& Intr) { return TMeshAABBTree3<TriangleMeshType>::TriangleIntersection(Intr); }
1108 Объявляет — MeshIntersection::FIntersectionsQueryResult Result;
1110 Если (bValidatePerAccess)
1112   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
1114     Возвращает Result
1118 Вызывает find_self_intersections(&Result, bIgnoreTopoConnected, IntersectionFn, Options)
1120 Возвращает Result
```

<a id="sym-1438184"></a>

## UE::Geometry::TMeshAABBTree3::FindAllSelfIntersections::__anona5cf83d30b02

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1103 · function

```
UE::Geometry::TMeshAABBTree3::FindAllSelfIntersections::__anona5cf83d30b02(FIntrTriangle3Triangle3d& Intr)
```

Лямбда AST · строки 1103–1105

```
1102 Захват лямбды — []
1104 Возвращает TMeshAABBTree3<TriangleMeshType>::TriangleIntersection(Intr)
```

<a id="sym-1438185"></a>

## UE::Geometry::TMeshAABBTree3::TestSelfIntersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1123 · function

```
bool UE::Geometry::TMeshAABBTree3::TestSelfIntersection(bool bIgnoreTopoConnected=true,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 1123–1142

```
1125 Если (bValidatePerAccess)
1127   Если (ensure(IsValid(Options.bAllowUnsafeModifiedMeshQueries)) == false)
1129     Возвращает false
1133 Возвращает find_self_intersections(nullptr, bIgnoreTopoConnected, [](FIntrTriangle3Triangle3d& Intr) { // only compute the boolean test value, and manually set result, to skip computing the actual intersection bool bIsIntersecting = TMeshAABBTree3<TriangleMeshType>::TriangleIntersectionFilter(Intr.GetTriangle0(), Intr.GetTriangle1()); Intr.SetResult(bIsIntersecting); return bIsIntersecting; }, Options)
```

<a id="sym-1438186"></a>

## UE::Geometry::TMeshAABBTree3::TestSelfIntersection::__anona5cf83d30c02

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1135 · function

```
UE::Geometry::TMeshAABBTree3::TestSelfIntersection::__anona5cf83d30c02(FIntrTriangle3Triangle3d& Intr)
```

Лямбда AST · строки 1135–1140

```
1134 Захват лямбды — []
1137 Объявляет — bool bIsIntersecting = TMeshAABBTree3<TriangleMeshType>::TriangleIntersectionFilter(Intr.GetTriangle0(), Intr.GetTriangle1());
1138 Вызывает Intr.SetResult(bIsIntersecting)
1139 Возвращает bIsIntersecting
```

<a id="sym-1438187"></a>

## UE::Geometry::TMeshAABBTree3::GetBox

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1150 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshAABBTree3::GetBox(int IBox) const
```

AST · строки 1150–1156

```
1152 Объявляет — const FVector3d& c = BoxCenters[IBox];
1153 Объявляет — const FVector3d& e = BoxExtents[IBox];
1154 Объявляет — FVector3d Min = c - e, Max = c + e;
1155 Возвращает FAxisAlignedBox3d(Min, Max)
```

<a id="sym-1438188"></a>

## UE::Geometry::TMeshAABBTree3::GetBox

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1157 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshAABBTree3::GetBox(int iBox,const TFunction<FVector3d (const FVector3d &)> & TransformF) const
```

AST · строки 1157–1169

```
1159 Если (TransformF != nullptr)
1161   Объявляет — FAxisAlignedBox3d box = GetBox(iBox);
1162   Возвращает FAxisAlignedBox3d(box, [&](const FVector3d& P) { return TransformF(P); })
1165 Иначе
1167   Возвращает GetBox(iBox)
```

<a id="sym-1438189"></a>

## UE::Geometry::TMeshAABBTree3::GetBox::__anona5cf83d30d02

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1163 · function

```
UE::Geometry::TMeshAABBTree3::GetBox::__anona5cf83d30d02(const FVector3d& P)
```

Лямбда AST · строки 1163–1163

```
1163 Захват лямбды — [&]
1163 Возвращает TransformF(P)
```

<a id="sym-1438190"></a>

## UE::Geometry::TMeshAABBTree3::GetBoxEps

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1171 · function

```
FAxisAlignedBox3d UE::Geometry::TMeshAABBTree3::GetBoxEps(int IBox,double Epsilon=FMathd::ZeroTolerance) const
```

AST · строки 1171–1180

```
1173 Объявляет — const FVector3d& c = BoxCenters[IBox];
1174 Объявляет — FVector3d e = BoxExtents[IBox];
1175 Обновляет e[0] операцией += с Epsilon
1176 Обновляет e[1] операцией += с Epsilon
1177 Обновляет e[2] операцией += с Epsilon
1178 Объявляет — FVector3d Min = c - e, Max = c + e;
1179 Возвращает FAxisAlignedBox3d(Min, Max)
```

<a id="sym-1438191"></a>

## UE::Geometry::TMeshAABBTree3::SetTolerance

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1191 · function

```
void UE::Geometry::TMeshAABBTree3::SetTolerance(double Tolerance)
```

Выполняет присваивание BoxEps из Tolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1191–1194

```
1193 Записывает в BoxEps значение Tolerance
```

<a id="sym-1438192"></a>

## UE::Geometry::TMeshAABBTree3::BoxDistanceSqr

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1196 · function

```
double UE::Geometry::TMeshAABBTree3::BoxDistanceSqr(int IBox,const FVector3d & V) const
```

AST · строки 1196–1206

```
1198 Объявляет — const FVector3d& c = BoxCenters[IBox];
1199 Объявляет — const FVector3d& e = BoxExtents[IBox];
1202 Объявляет — double dx = FMath::Max(fabs(V.X - c.X) - e.X, 0.0);
1203 Объявляет — double dy = FMath::Max(fabs(V.Y - c.Y) - e.Y, 0.0);
1204 Объявляет — double dz = FMath::Max(fabs(V.Z - c.Z) - e.Z, 0.0);
1205 Возвращает dx * dx + dy * dy + dz * dz
```

<a id="sym-1438193"></a>

## UE::Geometry::TMeshAABBTree3::box_contains

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1208 · function

```
bool UE::Geometry::TMeshAABBTree3::box_contains(int IBox,const FVector3d & P) const
```

AST · строки 1208–1212

```
1210 Объявляет — FAxisAlignedBox3d Box = GetBoxEps(IBox, BoxEps);
1211 Возвращает Box.Contains(P)
```

<a id="sym-1438194"></a>

## UE::Geometry::TMeshAABBTree3::box_ray_intersect_t

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1215 · function

```
double UE::Geometry::TMeshAABBTree3::box_ray_intersect_t(int IBox,const RayType & Ray) const
```

AST · строки 1215–1230

```
1217 Объявляет — const FVector3d& c = BoxCenters[IBox];
1218 Объявляет — FVector3d e = BoxExtents[IBox] + BoxEps;
1219 Объявляет — FAxisAlignedBox3d Box(c - e, c + e);
1221 Объявляет — double ray_t = TNumericLimits<double>::Max();
1222 Если (FIntrRay3AxisAlignedBox3d::FindIntersection(Ray.Origin, Ray.Direction, Box, ray_t))
1224   Возвращает ray_t
1226 Иначе
1228   Возвращает TNumericLimits<double>::Max()
```

<a id="sym-1438195"></a>

## UE::Geometry::TMeshAABBTree3::box_box_intersect

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1232 · function

```
bool UE::Geometry::TMeshAABBTree3::box_box_intersect(int IBox,const FAxisAlignedBox3d & TestBox) const
```

AST · строки 1232–1238

```
1235 Объявляет — FAxisAlignedBox3d Box = GetBoxEps(IBox, BoxEps);
1237 Возвращает Box.Intersects(TestBox)
```

<a id="sym-1438196"></a>

## UE::Geometry::TMeshAABBTree3::GetByteCount

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1240 · function

```
SIZE_T UE::Geometry::TMeshAABBTree3::GetByteCount() const
```

AST · строки 1240–1243

```
1242 Возвращает BoxToIndex.GetByteCount() + BoxCenters.GetByteCount() + BoxExtents.GetByteCount() + IndexList.GetByteCount()
```

<a id="sym-1438197"></a>

## UE::Geometry::TMeshAABBTree3::FBoxesSet::FBoxesSet

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1278 · function

```
UE::Geometry::TMeshAABBTree3::FBoxesSet::FBoxesSet()
```

AST · строки 1278–1282

```
1280 Записывает в IBoxCur значение 0
1281 Записывает в IIndicesCur значение 0
```

<a id="sym-1438198"></a>

## UE::Geometry::TMeshAABBTree3::BuildTopDown

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1286 · function

```
void UE::Geometry::TMeshAABBTree3::BuildTopDown(bool bSorted)
```

AST · строки 1286–1312

```
1290 Объявляет — TArray<int> Triangles;
1291 Вызывает Triangles.Reserve(Mesh->TriangleCount())
1292 Объявляет — TArray<FVector3d> Centers;
1293 Вызывает Centers.Reserve(Mesh->TriangleCount())
1294 Цикл — for (int ti = 0; ti < Mesh->MaxTriangleID(); ti++)
1296   Если (Mesh->IsTriangle(ti) == false)
1298     Переходит к следующей итерации — continue;
1300   Объявляет — FVector3d centroid = TMeshQueries<TriangleMeshType>::GetTriCentroid(*Mesh, ti);
1301   Объявляет — double d2 = centroid.SquaredLength();
1302   Объявляет — bool bInvalid = FMathd::IsNaN(d2) || (FMathd::IsFinite(d2) == false);
1303   Если (bInvalid == false)
1305     Вызывает Triangles.Add(ti)
1306     Вызывает Centers.Add(TMeshQueries<TriangleMeshType>::GetTriCentroid(*Mesh, ti))
1309 Вызывает checkSlow(Triangles.Num() == Centers.Num())
1311 Вызывает BuildTopDown(Triangles, Centers, Triangles.Num())
```

<a id="sym-1438199"></a>

## UE::Geometry::TMeshAABBTree3::BuildTopDown

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1316 · function

```
void UE::Geometry::TMeshAABBTree3::BuildTopDown(bool bSorted,TriIndexEnumerable TriangleList,int32 NumTriangles)
```

AST · строки 1316–1342

```
1320 Объявляет — TArray<int32> Triangles;
1321 Вызывает Triangles.Reserve(NumTriangles)
1322 Объявляет — TArray<FVector3d> Centers;
1323 Вызывает Centers.Reserve(NumTriangles)
1324 Перебор — for (int32 ti : TriangleList)
1326   Если ( Mesh->IsTriangle(ti) == false)
1328     Переходит к следующей итерации — continue;
1330   Объявляет — FVector3d centroid = TMeshQueries<TriangleMeshType>::GetTriCentroid(*Mesh, ti);
1331   Объявляет — double d2 = centroid.SquaredLength();
1332   Объявляет — bool bInvalid = FMathd::IsNaN(d2) || (FMathd::IsFinite(d2) == false);
1333   Если (bInvalid == false)
1335     Вызывает Triangles.Add(ti)
1336     Вызывает Centers.Add(TMeshQueries<TriangleMeshType>::GetTriCentroid(*Mesh, ti))
1339 Вызывает checkSlow(Triangles.Num() == Centers.Num())
1341 Вызывает BuildTopDown(Triangles, Centers, Triangles.Num())
```

<a id="sym-1438200"></a>

## UE::Geometry::TMeshAABBTree3::BuildTopDown

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1345 · function

```
void UE::Geometry::TMeshAABBTree3::BuildTopDown(TArray<int> & Triangles,TArray<FVector3d> & Centers,int32 NumTriangles)
```

AST · строки 1345–1391

```
1347 Объявляет — FBoxesSet Tris;
1348 Объявляет — FBoxesSet Nodes;
1349 Объявляет — FAxisAlignedBox3d rootBox;
1350 Объявляет — int rootnode = //(bSorted) ? split_tri_set_sorted(Triangles, Centers, 0, NumTriangles, 0, TopDownLeafMaxTriCount, Tris, Nodes, out rootBox) : SplitTriSetMidpoint(Triangles, Centers, 0, NumTriangles, 0, TopDownLeafMaxTriCount, Tris, Nodes, rootBox);
1354 Записывает в BoxToIndex значение Tris.BoxToIndex
1355 Записывает в BoxCenters значение Tris.BoxCenters
1356 Записывает в BoxExtents значение Tris.BoxExtents
1357 Записывает в IndexList значение Tris.IndexList
1358 Записывает в TrianglesEnd значение Tris.IIndicesCur
1359 Объявляет — int iIndexShift = TrianglesEnd;
1360 Объявляет — int iBoxShift = Tris.IBoxCur;
1363 Цикл — for (int32 i = 0; i < Nodes.IBoxCur; ++i)
1365   Объявляет — FVector3d NodeBoxCenter = Nodes.BoxCenters[i];
1366   Вызывает BoxCenters.InsertAt(NodeBoxCenter, iBoxShift + i)
1367   Объявляет — FVector3d NodeBoxExtents = Nodes.BoxExtents[i];
1368   Вызывает BoxExtents.InsertAt(NodeBoxExtents, iBoxShift + i)
1370   Объявляет — int NodeBoxIndex = Nodes.BoxToIndex[i];
1371   Вызывает BoxToIndex.InsertAt(iIndexShift + NodeBoxIndex, iBoxShift + i)
1375 Цикл — for (int32 i = 0; i < Nodes.IIndicesCur; ++i)
1377   Объявляет — int child_box = Nodes.IndexList[i];
1378   Если (child_box < 0)
1380     Записывает в child_box значение (-child_box) - 1
1382   Иначе
1384     Обновляет child_box операцией += с iBoxShift
1386   Записывает в child_box значение child_box + 1
1387   Вызывает IndexList.InsertAt(child_box, iIndexShift + i)
1390 Записывает в RootIndex значение rootnode + iBoxShift
```

<a id="sym-1438201"></a>

## UE::Geometry::TMeshAABBTree3::SplitTriSetMidpoint

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1394 · function

```
int UE::Geometry::TMeshAABBTree3::SplitTriSetMidpoint(TArray<int> & Triangles,TArray<FVector3d> & Centers,int IStart,int ICount,int Depth,int MinTriCount,FBoxesSet & Tris,FBoxesSet & Nodes,FAxisAlignedBox3d & Box)
```

AST · строки 1394–1499

```
1400 Записывает в Box значение (Triangles.Num() > 0) ? FAxisAlignedBox3d::Empty() : FAxisAlignedBox3d(FVector3d::Zero(), 0.0)
1402 Объявляет — int IBox = -1;
1404 Если (ICount <= MinTriCount)
1407   Записывает в IBox значение Tris.IBoxCur++
1408   Вызывает Tris.BoxToIndex.InsertAt(Tris.IIndicesCur, IBox)
1410   Вызывает Tris.IndexList.InsertAt(ICount, Tris.IIndicesCur++)
1411   Цикл — for (int i = 0; i < ICount; ++i)
1413     Вызывает Tris.IndexList.InsertAt(Triangles[IStart + i], Tris.IIndicesCur++)
1414     Вызывает Box.Contain(TMeshQueries<TriangleMeshType>::GetTriBounds(*Mesh, Triangles[IStart + i]))
1417   Вызывает Tris.BoxCenters.InsertAt(Box.Center(), IBox)
1418   Вызывает Tris.BoxExtents.InsertAt(Box.Extents(), IBox)
1420   Возвращает -(IBox + 1)
1424 Объявляет — int axis = GetSplitAxis(Depth, Box);
1425 Объявляет — FInterval1d interval = FInterval1d::Empty();
1426 Цикл — for (int i = 0; i < ICount; ++i)
1428   Вызывает interval.Contain(Centers[IStart + i][axis])
1430 Объявляет — double midpoint = interval.Center();
1432 Объявляет — int n0, n1;
1433 Если (interval.Length() > FMathd::ZeroTolerance)
1438   Объявляет — int l = 0;
1439   Объявляет — int r = ICount - 1;
1440   Цикл с условием — while (l < r)
1444     Цикл с условием — while (l < ICount && Centers[IStart + l][axis] <= midpoint)
1446       Операция — l++
1448     Цикл с условием — while (r >= 0 && Centers[IStart + r][axis] > midpoint)
1450       Операция — r--
1452     Если (l >= r)
1454       Выходит из ближайшего цикла или switch — break;
1457     Объявляет — FVector3d tmpc = Centers[IStart + l];
1458     Записывает в Centers[IStart + l] значение Centers[IStart + r]
1459     Записывает в Centers[IStart + r] значение tmpc
1460     Объявляет — int tmpt = Triangles[IStart + l];
1461     Записывает в Triangles[IStart + l] значение Triangles[IStart + r]
1462     Записывает в Triangles[IStart + r] значение tmpt
1465   Записывает в n0 значение l
1466   Записывает в n1 значение ICount - n0
1467   Если (n0 == 0 || n0 == ICount)
1470     Записывает в n0 значение ICount / 2
1471     Записывает в n1 значение ICount - n0
1473   Вызывает checkSlow(n0 >= 1 && n1 >= 1)
1475 Иначе
1478   Записывает в n0 значение ICount / 2
1479   Записывает в n1 значение ICount - n0
1483 Объявляет — FAxisAlignedBox3d box1;
1484 Объявляет — int child0 = SplitTriSetMidpoint(Triangles, Centers, IStart, n0, Depth + 1, MinTriCount, Tris, Nodes, Box);
1485 Объявляет — int child1 = SplitTriSetMidpoint(Triangles, Centers, IStart + n0, n1, Depth + 1, MinTriCount, Tris, Nodes, box1);
1486 Вызывает Box.Contain(box1)
1489 Записывает в IBox значение Nodes.IBoxCur++
1490 Вызывает Nodes.BoxToIndex.InsertAt(Nodes.IIndicesCur, IBox)
1492 Вызывает Nodes.IndexList.InsertAt(child0, Nodes.IIndicesCur++)
1493 Вызывает Nodes.IndexList.InsertAt(child1, Nodes.IIndicesCur++)
1495 Вызывает Nodes.BoxCenters.InsertAt(Box.Center(), IBox)
1496 Вызывает Nodes.BoxExtents.InsertAt(Box.Extents(), IBox)
1498 Возвращает IBox
```

<a id="sym-1438202"></a>

## UE::Geometry::TMeshAABBTree3::find_nearest_triangles

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1502 · function

```
void UE::Geometry::TMeshAABBTree3::find_nearest_triangles(int iBox,TMeshAABBTree3 & OtherTree,const TFunction<FVector3d (const FVector3d &)> & TransformF,int oBox,int depth,double & nearest_sqr,FIndex2i & nearest_pair,const FQueryOptions & Options,const FQueryOptions & OtherTreeOptions) const
```

AST · строки 1502–1666

```
1508 Объявляет — int idx = BoxToIndex[iBox];
1509 Объявляет — int odx = OtherTree.BoxToIndex[oBox];
1511 Если (idx < TrianglesEnd && odx < OtherTree.TrianglesEnd)
1514   Объявляет — FTriangle3d Tri, otri;
1515   Объявляет — int num_tris = IndexList[idx], onum_tris = OtherTree.IndexList[odx];
1517   Объявляет — FDistTriangle3Triangle3d dist;
1520   Цикл — for (int j = 1; j <= onum_tris; ++j)
1522     Объявляет — int tj = OtherTree.IndexList[odx + j];
1523     Если (OtherTreeOptions.TriangleFilterF != nullptr && OtherTreeOptions.TriangleFilterF(tj) == false)
1525       Переходит к следующей итерации — continue;
1527     Вызывает OtherTree.Mesh->GetTriVertices(tj, otri.V[0], otri.V[1], otri.V[2])
1528     Если (TransformF != nullptr)
1530       Записывает в otri.V[0] значение TransformF(otri.V[0])
1531       Записывает в otri.V[1] значение TransformF(otri.V[1])
1532       Записывает в otri.V[2] значение TransformF(otri.V[2])
1534     Вызывает dist.SetTriangle(0, otri)
1537     Цикл — for (int i = 1; i <= num_tris; ++i)
1539       Объявляет — int ti = IndexList[idx + i];
1540       Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
1542         Переходит к следующей итерации — continue;
1544       Вызывает Mesh->GetTriVertices(ti, Tri.V[0], Tri.V[1], Tri.V[2])
1545       Вызывает dist.SetTriangle(1, Tri)
1546       Объявляет — double dist_sqr = dist.GetSquared();
1547       Если (dist_sqr < nearest_sqr)
1549         Записывает в nearest_sqr значение dist_sqr
1550         Записывает в nearest_pair значение FIndex2i(ti, tj)
1555   Завершает вызов без значения
1563 Объявляет — bool bDescendOther = (idx < TrianglesEnd || depth % 2 == 0);
1564 Если (bDescendOther && odx < OtherTree.TrianglesEnd)
1566   Записывает в bDescendOther значение false
1569 Если (bDescendOther)
1573   Объявляет — FAxisAlignedBox3d bounds = GetBox(iBox);
1575   Объявляет — int oChild1 = OtherTree.IndexList[odx];
1576   Если (oChild1 < 0)
1578     Записывает в oChild1 значение (-oChild1) - 1
1579     Объявляет — FAxisAlignedBox3d oChild1Box = OtherTree.GetBox(oChild1, TransformF);
1580     Если (oChild1Box.DistanceSquared(bounds) < nearest_sqr)
1582       Вызывает find_nearest_triangles(iBox, OtherTree, TransformF, oChild1, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1585   Иначе
1587     Записывает в oChild1 значение oChild1 - 1
1588     Объявляет — int oChild2 = OtherTree.IndexList[odx + 1] - 1;
1590     Объявляет — FAxisAlignedBox3d oChild1Box = OtherTree.GetBox(oChild1, TransformF);
1591     Объявляет — FAxisAlignedBox3d oChild2Box = OtherTree.GetBox(oChild2, TransformF);
1594     Объявляет — double d1Sqr = oChild1Box.DistanceSquared(bounds);
1595     Объявляет — double d2Sqr = oChild2Box.DistanceSquared(bounds);
1596     Если (d2Sqr < d1Sqr)
1598       Если (d2Sqr < nearest_sqr)
1600         Вызывает find_nearest_triangles(iBox, OtherTree, TransformF, oChild2, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1602       Если (d1Sqr < nearest_sqr)
1604         Вызывает find_nearest_triangles(iBox, OtherTree, TransformF, oChild1, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1607     Иначе
1609       Если (d1Sqr < nearest_sqr)
1611         Вызывает find_nearest_triangles(iBox, OtherTree, TransformF, oChild1, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1613       Если (d2Sqr < nearest_sqr)
1615         Вызывает find_nearest_triangles(iBox, OtherTree, TransformF, oChild2, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1620 Иначе
1623   Объявляет — FAxisAlignedBox3d oBounds = OtherTree.GetBox(oBox, TransformF);
1625   Объявляет — int iChild1 = IndexList[idx];
1626   Если (iChild1 < 0)
1628     Записывает в iChild1 значение (-iChild1) - 1
1629     Если (box_box_distsqr(iChild1, oBounds) < nearest_sqr)
1631       Вызывает find_nearest_triangles(iChild1, OtherTree, TransformF, oBox, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1634   Иначе
1636     Записывает в iChild1 значение iChild1 - 1
1637     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
1640     Объявляет — double d1Sqr = box_box_distsqr(iChild1, oBounds);
1641     Объявляет — double d2Sqr = box_box_distsqr(iChild2, oBounds);
1642     Если (d2Sqr < d1Sqr)
1644       Если (d2Sqr < nearest_sqr)
1646         Вызывает find_nearest_triangles(iChild2, OtherTree, TransformF, oBox, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1648       Если (d1Sqr < nearest_sqr)
1650         Вызывает find_nearest_triangles(iChild1, OtherTree, TransformF, oBox, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1653     Иначе
1655       Если (d1Sqr < nearest_sqr)
1657         Вызывает find_nearest_triangles(iChild1, OtherTree, TransformF, oBox, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
1659       Если (d2Sqr < nearest_sqr)
1661         Вызывает find_nearest_triangles(iChild2, OtherTree, TransformF, oBox, depth + 1, nearest_sqr, nearest_pair, Options, OtherTreeOptions)
```

<a id="sym-1438203"></a>

## UE::Geometry::TMeshAABBTree3::box_box_distsqr

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1668 · function

```
double UE::Geometry::TMeshAABBTree3::box_box_distsqr(int iBox,const FAxisAlignedBox3d & testBox) const
```

AST · строки 1668–1673

```
1671 Объявляет — FAxisAlignedBox3d box = GetBoxEps(iBox, BoxEps);
1672 Возвращает box.DistanceSquared(testBox)
```

<a id="sym-1438204"></a>

## UE::Geometry::TMeshAABBTree3::TriangleIntersectionFilter

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1680 · function

```
bool UE::Geometry::TMeshAABBTree3::TriangleIntersectionFilter(const FTriangle3d & A,const FTriangle3d & B)
```

Возвращает результат FIntrTriangle3Triangle3d::Intersects с аргументами A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1680–1683

```
1682 Возвращает FIntrTriangle3Triangle3d::Intersects(A, B)
```

<a id="sym-1438205"></a>

## UE::Geometry::TMeshAABBTree3::TriangleIntersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1689 · function

```
bool UE::Geometry::TMeshAABBTree3::TriangleIntersection(FIntrTriangle3Triangle3d & Intr)
```

AST · строки 1689–1703

```
1693 Объявляет — bool bFound = Intr.Test();
1694 Если (bFound)
1696   Вызывает Intr.Find()
1697   Возвращает Intr.Result == EIntersectionResult::Intersects
1699 Иначе
1701   Возвращает false
```

<a id="sym-1438206"></a>

## UE::Geometry::TMeshAABBTree3::find_any_intersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1706 · function

```
int UE::Geometry::TMeshAABBTree3::find_any_intersection(int iBox,const FTriangle3d & Triangle,const FAxisAlignedBox3d & triBounds,TFunctionRef<bool (const FTriangle3d & A,const FTriangle3d & B)> TriangleIntersectionTest,const FQueryOptions & Options) const
```

AST · строки 1706–1762

```
1712 Объявляет — int idx = BoxToIndex[iBox];
1713 Если (idx < TrianglesEnd)
1715   Объявляет — FTriangle3d box_tri;
1716   Объявляет — int num_tris = IndexList[idx];
1717   Цикл — for (int i = 1; i <= num_tris; ++i)
1719     Объявляет — int ti = IndexList[idx + i];
1720     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
1722       Переходит к следующей итерации — continue;
1724     Вызывает Mesh->GetTriVertices(ti, box_tri.V[0], box_tri.V[1], box_tri.V[2])
1725     Если (TriangleIntersectionTest(Triangle, box_tri))
1727       Возвращает ti
1731 Иначе
1733   Объявляет — int iChild1 = IndexList[idx];
1734   Если (iChild1 < 0)
1736     Записывает в iChild1 значение (-iChild1) - 1
1737     Если (box_box_intersect(iChild1, triBounds))
1739       Возвращает find_any_intersection(iChild1, Triangle, triBounds, TriangleIntersectionTest, Options)
1743   Иначе
1745     Записывает в iChild1 значение iChild1 - 1
1746     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
1748     Объявляет — int interTri = -1;
1749     Если (box_box_intersect(iChild1, triBounds))
1751       Записывает в interTri значение find_any_intersection(iChild1, Triangle, triBounds, TriangleIntersectionTest, Options)
1753     Если (interTri == -1 && box_box_intersect(iChild2, triBounds))
1755       Записывает в interTri значение find_any_intersection(iChild2, Triangle, triBounds, TriangleIntersectionTest, Options)
1757     Возвращает interTri
1761 Возвращает -1
```

<a id="sym-1438207"></a>

## UE::Geometry::TMeshAABBTree3::find_any_intersection

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1765 · function

```
bool UE::Geometry::TMeshAABBTree3::find_any_intersection(int iBox,const TMeshAABBTree3 & OtherTree,const TFunction<FVector3d (const FVector3d &)> & TransformF,int oBox,int depth,TFunctionRef<bool (const FTriangle3d & A,const FTriangle3d & B)> TriangleIntersectionTest,const FQueryOptions & Options,const FQueryOptions & OtherTreeOptions) const
```

AST · строки 1765–1901

```
1771 Объявляет — int idx = BoxToIndex[iBox];
1772 Объявляет — int odx = OtherTree.BoxToIndex[oBox];
1774 Если (idx < TrianglesEnd && odx < OtherTree.TrianglesEnd)
1777   Объявляет — FTriangle3d Tri, otri;
1778   Объявляет — int num_tris = IndexList[idx], onum_tris = OtherTree.IndexList[odx];
1781   Цикл — for (int j = 1; j <= onum_tris; ++j)
1783     Объявляет — int tj = OtherTree.IndexList[odx + j];
1784     Если (OtherTreeOptions.TriangleFilterF != nullptr && OtherTreeOptions.TriangleFilterF(tj) == false)
1786       Переходит к следующей итерации — continue;
1788     Вызывает OtherTree.Mesh->GetTriVertices(tj, otri.V[0], otri.V[1], otri.V[2])
1789     Если (TransformF != nullptr)
1791       Записывает в otri.V[0] значение TransformF(otri.V[0])
1792       Записывает в otri.V[1] значение TransformF(otri.V[1])
1793       Записывает в otri.V[2] значение TransformF(otri.V[2])
1797     Цикл — for (int i = 1; i <= num_tris; ++i)
1799       Объявляет — int ti = IndexList[idx + i];
1800       Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
1802         Переходит к следующей итерации — continue;
1804       Вызывает Mesh->GetTriVertices(ti, Tri.V[0], Tri.V[1], Tri.V[2])
1805       Если (TriangleIntersectionTest(otri, Tri))
1807         Возвращает true
1811   Возвращает false
1819 Объявляет — bool bDescendOther = (idx < TrianglesEnd || depth % 2 == 0);
1820 Если (bDescendOther && odx < OtherTree.TrianglesEnd)
1822   Записывает в bDescendOther значение false
1825 Если (bDescendOther)
1832   Объявляет — FAxisAlignedBox3d bounds = GetBox(iBox);
1834   Объявляет — int oChild1 = OtherTree.IndexList[odx];
1835   Если (oChild1 < 0)
1837     Записывает в oChild1 значение (-oChild1) - 1
1838     Объявляет — FAxisAlignedBox3d oChild1Box = OtherTree.GetBox(oChild1, TransformF);
1839     Если (oChild1Box.Intersects(bounds))
1841       Возвращает find_any_intersection(iBox, OtherTree, TransformF, oBox, depth + 1, TriangleIntersectionTest, Options, OtherTreeOptions)
1845   Иначе
1847     Записывает в oChild1 значение oChild1 - 1
1848     Объявляет — int oChild2 = OtherTree.IndexList[odx + 1] - 1;
1850     Объявляет — bool intersects = false;
1851     Объявляет — FAxisAlignedBox3d oChild1Box = OtherTree.GetBox(oChild1, TransformF);
1852     Если (oChild1Box.Intersects(bounds))
1854       Записывает в intersects значение find_any_intersection(iBox, OtherTree, TransformF, oChild1, depth + 1, TriangleIntersectionTest, Options, OtherTreeOptions)
1857     Если (intersects == false)
1859       Объявляет — FAxisAlignedBox3d oChild2Box = OtherTree.GetBox(oChild2, TransformF);
1860       Если (oChild2Box.Intersects(bounds))
1862         Записывает в intersects значение find_any_intersection(iBox, OtherTree, TransformF, oChild2, depth + 1, TriangleIntersectionTest, Options, OtherTreeOptions)
1865     Возвращает intersects
1868 Иначе
1871   Объявляет — FAxisAlignedBox3d oBounds = OtherTree.GetBox(oBox, TransformF);
1873   Объявляет — int iChild1 = IndexList[idx];
1874   Если (iChild1 < 0)
1876     Записывает в iChild1 значение (-iChild1) - 1
1877     Если (box_box_intersect(iChild1, oBounds))
1879       Возвращает find_any_intersection(iChild1, OtherTree, TransformF, oBox, depth + 1, TriangleIntersectionTest, Options, OtherTreeOptions)
1882   Иначе
1884     Записывает в iChild1 значение iChild1 - 1
1885     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
1887     Объявляет — bool intersects = false;
1888     Если (box_box_intersect(iChild1, oBounds))
1890       Записывает в intersects значение find_any_intersection(iChild1, OtherTree, TransformF, oBox, depth + 1, TriangleIntersectionTest, Options, OtherTreeOptions)
1892     Если (intersects == false && box_box_intersect(iChild2, oBounds))
1894       Записывает в intersects значение find_any_intersection(iChild2, OtherTree, TransformF, oBox, depth + 1, TriangleIntersectionTest, Options, OtherTreeOptions)
1896     Возвращает intersects
1900 Возвращает false
```

<a id="sym-1438208"></a>

## UE::Geometry::TMeshAABBTree3::find_self_intersections_acrossboxes

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 1905 · function

```
bool UE::Geometry::TMeshAABBTree3::find_self_intersections_acrossboxes(int Box1,int Box2,MeshIntersection::FIntersectionsQueryResult * Result,bool bIgnoreTopoConnected,int depth,TFunctionRef<bool (FIntrTriangle3Triangle3d &)> IntersectFn,const FQueryOptions & Options) const
```

AST · строки 1905–2038

```
1912 Объявляет — bool bFound = false;
1913 Если (Box1 < 0)
1915   Возвращает false
1918 Объявляет — int Box1Idx = BoxToIndex[Box1];
1919 Объявляет — int Box2Idx = Box2 > -1 ? BoxToIndex[Box2] : -1;
1922 Если (Box1Idx < TrianglesEnd && Box2Idx < TrianglesEnd)
1924   Если (Box2 == -1)
1926     Возвращает false
1929   Цикл — for (int IdxA = Box1Idx + 1, Box1End = Box1Idx + 1 + IndexList[Box1Idx]; IdxA < Box1End; IdxA++)
1931     Объявляет — int TID_A = IndexList[IdxA];
1932     Записывает в bFound значение find_tri_tri_intersections(TID_A, Box2Idx + 1, Box2Idx + 1 + IndexList[Box2Idx], Result, bIgnoreTopoConnected, IntersectFn, Options) || bFound
1933     Если (!Result && bFound)
1935       Возвращает true
1938   Возвращает bFound
1943 Если (Box1Idx < TrianglesEnd || (Box2Idx >= TrianglesEnd && depth % 2 == 1))
1945   Вызывает Swap(Box1, Box2)
1946   Вызывает Swap(Box1Idx, Box2Idx)
1952 Если (Box2 > -1)
1954   Объявляет — FAxisAlignedBox3d Box2Box = GetBox(Box2);
1957   Объявляет — int iChild1 = IndexList[Box1Idx];
1958   Если (iChild1 < 0)
1960     Записывает в iChild1 значение (-iChild1) - 1
1962     Если (Box2 > -1 && box_box_intersect(iChild1, Box2Box))
1964       Записывает в bFound значение find_self_intersections_acrossboxes(iChild1, Box2, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
1965       Если (!Result && bFound)
1967         Возвращает true
1971   Иначе
1973     Записывает в iChild1 значение iChild1 - 1
1974     Объявляет — int iChild2 = IndexList[Box1Idx + 1] - 1;
1976     Если (Box2 > -1 && box_box_intersect(iChild1, Box2Box))
1978       Записывает в bFound значение find_self_intersections_acrossboxes(iChild1, Box2, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
1979       Если (!Result && bFound)
1981         Возвращает true
1984     Если (Box2 > -1 && box_box_intersect(iChild2, Box2Box))
1986       Записывает в bFound значение find_self_intersections_acrossboxes(iChild2, Box2, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
1987       Если (!Result && bFound)
1989         Возвращает true
1994 Иначе
1997   Объявляет — int iChild1 = IndexList[Box1Idx];
1998   Если (iChild1 < 0)
2000     Записывает в iChild1 значение (-iChild1) - 1
2002     Записывает в bFound значение find_self_intersections_acrossboxes(iChild1, -1, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
2003     Если (!Result && bFound)
2005       Возвращает true
2008   Иначе
2010     Записывает в iChild1 значение iChild1 - 1
2011     Объявляет — int iChild2 = IndexList[Box1Idx + 1] - 1;
2013     Записывает в bFound значение find_self_intersections_acrossboxes(iChild1, -1, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
2014     Если (!Result && bFound)
2016       Возвращает true
2018     Записывает в bFound значение find_self_intersections_acrossboxes(iChild2, -1, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
2019     Если (!Result && bFound)
2021       Возвращает true
2024     Объявляет — FAxisAlignedBox3d Child2Box = GetBox(iChild2);
2026     Если (box_box_intersect(iChild1, Child2Box))
2028       Записывает в bFound значение find_self_intersections_acrossboxes(iChild1, iChild2, Result, bIgnoreTopoConnected, depth + 1, IntersectFn, Options) || bFound
2029       Если (!Result && bFound)
2031         Возвращает true
2037 Возвращает bFound
```

<a id="sym-1438209"></a>

## UE::Geometry::TMeshAABBTree3::find_tri_tri_intersections

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2041 · function

```
bool UE::Geometry::TMeshAABBTree3::find_tri_tri_intersections(int TID_A,int IdxRangeStart,int IdxRangeEnd,MeshIntersection::FIntersectionsQueryResult * Result,bool bIgnoreTopoConnected,TFunctionRef<bool (FIntrTriangle3Triangle3d &)> IntersectFn,const FQueryOptions & Options) const
```

AST · строки 2041–2108

```
2048 Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(TID_A) == false)
2050   Возвращает false
2053 Объявляет — bool bFound = false;
2054 Объявляет — FTriangle3d TriA, TriB;
2055 Вызывает Mesh->GetTriVertices(TID_A, TriA.V[0], TriA.V[1], TriA.V[2])
2056 Объявляет — FIntrTriangle3Triangle3d Intr;
2057 Вызывает Intr.SetTriangle0(TriA)
2058 Объявляет — FIndex3i TriA_VID = Mesh->GetTriangle(TID_A);
2060 Цикл — for (int IdxB = IdxRangeStart; IdxB < IdxRangeEnd; IdxB++)
2062   Объявляет — int TID_B = IndexList[IdxB];
2063   Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(TID_B) == false)
2065     Переходит к следующей итерации — continue;
2068   Объявляет — FIndex3i TriB_VID = Mesh->GetTriangle(TID_B);
2069   Если (bIgnoreTopoConnected)
2072     Объявляет — bool bTopoConnected = false;
2073     Цикл — for (int AIdx = 0; AIdx < 3 && !bTopoConnected; AIdx++)
2075       Объявляет — int VID_A = TriA_VID[AIdx];
2076       Цикл — for (int BIdx = 0; BIdx < 3; BIdx++)
2078         Если (VID_A == TriB_VID[BIdx])
2080           Записывает в bTopoConnected значение true
2081           Выходит из ближайшего цикла или switch — break;
2085     Если (bTopoConnected)
2087       Переходит к следующей итерации — continue;
2091   Вызывает Mesh->GetTriVertices(TID_B, TriB.V[0], TriB.V[1], TriB.V[2])
2092   Вызывает Intr.SetTriangle1(TriB)
2093   Записывает в bFound значение IntersectFn(Intr)
2094   Если (bFound)
2096     Если (!Result)
2098       Возвращает true
2100     Иначе
2102       Вызывает AddTriTriIntersectionResult(Intr, TID_A, TID_B, *Result)
2107 Возвращает bFound
```

<a id="sym-1438210"></a>

## UE::Geometry::TMeshAABBTree3::AddTriTriIntersectionResult

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2113 · function

```
void UE::Geometry::TMeshAABBTree3::AddTriTriIntersectionResult(const FIntrTriangle3Triangle3d & Intr,int TID_A,int TID_B,MeshIntersection::FIntersectionsQueryResult & Result)
```

AST · строки 2113–2140

```
2115 Если (Intr.Quantity == 1)
2117   Вызывает Result.Points.Add(MeshIntersection::FPointIntersection{ {TID_A, TID_B}, Intr.Points[0] })
2119 Иначе
2119   Если (Intr.Quantity == 2)
2121     Вызывает Result.Segments.Add(MeshIntersection::FSegmentIntersection{ {TID_A, TID_B}, {Intr.Points[0], Intr.Points[1]} })
2123   Иначе
2123     Если (Intr.Quantity > 2)
2125       Если (Intr.Type == EIntersectionType::MultiSegment)
2127         Вызывает Result.Segments.Add(MeshIntersection::FSegmentIntersection{ {TID_A, TID_B}, {Intr.Points[0], Intr.Points[1]} })
2128         Вызывает Result.Segments.Add(MeshIntersection::FSegmentIntersection{ {TID_A, TID_B}, {Intr.Points[2], Intr.Points[3]} })
2129         Если (Intr.Quantity > 4)
2131           Вызывает Result.Segments.Add(MeshIntersection::FSegmentIntersection{ {TID_A, TID_B}, {Intr.Points[4], Intr.Points[5]} })
2134       Иначе
2136         Вызывает Result.Polygons.Add(MeshIntersection::FPolygonIntersection{ {TID_A, TID_B}, {Intr.Points[0],Intr.Points[1],Intr.Points[2],Intr.Points[3],Intr.Points[4],Intr.Points[5]}, Intr.Quantity })
```

<a id="sym-1438211"></a>

## UE::Geometry::TMeshAABBTree3::find_self_intersections

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2143 · function

```
bool UE::Geometry::TMeshAABBTree3::find_self_intersections(MeshIntersection::FIntersectionsQueryResult * Result,bool bIgnoreTopoConnected,TFunctionRef<bool (FIntrTriangle3Triangle3d &)> IntersectFn,const FQueryOptions & Options) const
```

AST · строки 2143–2169

```
2150 Объявляет — bool bFound = false;
2151 Цикл — for (int StartIdx = 0; StartIdx < TrianglesEnd; )
2153   Объявляет — int NumTris = IndexList[StartIdx];
2154   Объявляет — int EndIdx = StartIdx + NumTris + 1;
2155   Цикл — for (int IdxA = StartIdx + 1; IdxA + 1 < EndIdx; IdxA++)
2157     Объявляет — int TID_A = IndexList[IdxA];
2158     Записывает в bFound значение find_tri_tri_intersections(TID_A, IdxA + 1, EndIdx, Result, bIgnoreTopoConnected, IntersectFn, Options) || bFound
2159     Если (!Result && bFound)
2161       Возвращает bFound
2164   Записывает в StartIdx значение EndIdx
2168 Возвращает find_self_intersections_acrossboxes(RootIndex, -1, Result, bIgnoreTopoConnected, 0, IntersectFn, Options) || bFound
```

<a id="sym-1438212"></a>

## UE::Geometry::TMeshAABBTree3::find_intersections

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2172 · function

```
void UE::Geometry::TMeshAABBTree3::find_intersections(int iBox,const TMeshAABBTree3 & OtherTree,const TFunction<FVector3d (const FVector3d &)> & TransformF,int oBox,int depth,MeshIntersection::FIntersectionsQueryResult & result,TFunctionRef<bool (FIntrTriangle3Triangle3d &)> IntersectFn,const FQueryOptions & Options,const FQueryOptions & OtherTreeOptions) const
```

AST · строки 2172–2305

```
2179 Объявляет — int idx = BoxToIndex[iBox];
2180 Объявляет — int odx = OtherTree.BoxToIndex[oBox];
2181 Объявляет — FIntrTriangle3Triangle3d Intr;
2183 Если (idx < TrianglesEnd && odx < OtherTree.TrianglesEnd)
2186   Объявляет — FTriangle3d Tri, otri;
2187   Объявляет — int num_tris = IndexList[idx], onum_tris = OtherTree.IndexList[odx];
2190   Цикл — for (int j = 1; j <= onum_tris; ++j)
2192     Объявляет — int tj = OtherTree.IndexList[odx + j];
2193     Если (OtherTreeOptions.TriangleFilterF != nullptr && OtherTreeOptions.TriangleFilterF(tj) == false)
2195       Переходит к следующей итерации — continue;
2197     Вызывает OtherTree.Mesh->GetTriVertices(tj, otri.V[0], otri.V[1], otri.V[2])
2198     Если (TransformF != nullptr)
2200       Записывает в otri.V[0] значение TransformF(otri.V[0])
2201       Записывает в otri.V[1] значение TransformF(otri.V[1])
2202       Записывает в otri.V[2] значение TransformF(otri.V[2])
2204     Вызывает Intr.SetTriangle0(otri)
2207     Цикл — for (int i = 1; i <= num_tris; ++i)
2209       Объявляет — int ti = IndexList[idx + i];
2210       Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(ti) == false)
2212         Переходит к следующей итерации — continue;
2214       Вызывает Mesh->GetTriVertices(ti, Tri.V[0], Tri.V[1], Tri.V[2])
2215       Вызывает Intr.SetTriangle1(Tri)
2218       Если (IntersectFn(Intr))
2220         Вызывает AddTriTriIntersectionResult(Intr, ti, tj, result)
2226   Завершает вызов без значения
2234 Объявляет — bool bDescendOther = (idx < TrianglesEnd || depth % 2 == 0);
2235 Если (bDescendOther && odx < OtherTree.TrianglesEnd)
2236   Записывает в bDescendOther значение false
2238 Если (bDescendOther)
2244   Объявляет — FAxisAlignedBox3d bounds = GetBoxEps(iBox, BoxEps);
2246   Объявляет — int oChild1 = OtherTree.IndexList[odx];
2247   Если (oChild1 < 0)
2249     Записывает в oChild1 значение (-oChild1) - 1
2250     Объявляет — FAxisAlignedBox3d oChild1Box = OtherTree.GetBox(oChild1, TransformF);
2251     Если (oChild1Box.Intersects(bounds))
2252       Вызывает find_intersections(iBox, OtherTree, TransformF, oChild1, depth + 1, result, IntersectFn, Options, OtherTreeOptions)
2255   Иначе
2257     Записывает в oChild1 значение oChild1 - 1
2259     Объявляет — FAxisAlignedBox3d oChild1Box = OtherTree.GetBox(oChild1, TransformF);
2260     Если (oChild1Box.Intersects(bounds))
2262       Вызывает find_intersections(iBox, OtherTree, TransformF, oChild1, depth + 1, result, IntersectFn, Options, OtherTreeOptions)
2265     Объявляет — int oChild2 = OtherTree.IndexList[odx + 1] - 1;
2266     Объявляет — FAxisAlignedBox3d oChild2Box = OtherTree.GetBox(oChild2, TransformF);
2267     Если (oChild2Box.Intersects(bounds))
2269       Вызывает find_intersections(iBox, OtherTree, TransformF, oChild2, depth + 1, result, IntersectFn, Options, OtherTreeOptions)
2274 Иначе
2277   Объявляет — FAxisAlignedBox3d oBounds = OtherTree.GetBox(oBox, TransformF);
2279   Объявляет — int iChild1 = IndexList[idx];
2280   Если (iChild1 < 0)
2282     Записывает в iChild1 значение (-iChild1) - 1
2283     Если (box_box_intersect(iChild1, oBounds))
2285       Вызывает find_intersections(iChild1, OtherTree, TransformF, oBox, depth + 1, result, IntersectFn, Options, OtherTreeOptions)
2289   Иначе
2291     Записывает в iChild1 значение iChild1 - 1
2292     Если (box_box_intersect(iChild1, oBounds))
2294       Вызывает find_intersections(iChild1, OtherTree, TransformF, oBox, depth + 1, result, IntersectFn, Options, OtherTreeOptions)
2297     Объявляет — int iChild2 = IndexList[idx + 1] - 1;
2298     Если (box_box_intersect(iChild2, oBounds))
2300       Вызывает find_intersections(iChild2, OtherTree, TransformF, oBox, depth + 1, result, IntersectFn, Options, OtherTreeOptions)
```

<a id="sym-1438213"></a>

## UE::Geometry::TMeshAABBTree3::TestCoverage

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2313 · function

```
void UE::Geometry::TMeshAABBTree3::TestCoverage()
```

AST · строки 2313–2331

```
2315 Объявляет — TArray<int> tri_counts;
2316 Вызывает tri_counts.SetNumZeroed(Mesh->MaxTriangleID())
2318 Объявляет — TArray<int> parent_indices;
2319 Вызывает parent_indices.SetNumZeroed(BoxToIndex.GetLength())
2321 Вызывает test_coverage(tri_counts, parent_indices, RootIndex)
2323 Цикл — for (int ti = 0; ti < Mesh->MaxTriangleID(); ti++)
2325   Если (!Mesh->IsTriangle(ti))
2327     Переходит к следующей итерации — continue;
2329   Вызывает checkSlow(tri_counts[ti] == 1)
```

<a id="sym-1438214"></a>

## UE::Geometry::TMeshAABBTree3::TotalVolume

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2336 · function

```
double UE::Geometry::TMeshAABBTree3::TotalVolume()
```

AST · строки 2336–2347

```
2338 Объявляет — double volSum = 0;
2339 Объявляет — FTreeTraversal t;
2340 Записывает в t.NextBoxF значение [&](const FAxisAlignedBox3d& Box, int) { volSum += Box.Volume(); return true; }
2345 Вызывает DoTraversal(t)
2346 Возвращает volSum
```

<a id="sym-1438215"></a>

## UE::Geometry::TMeshAABBTree3::TotalVolume::__anona5cf83d30e02

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2341 · function

```
UE::Geometry::TMeshAABBTree3::TotalVolume::__anona5cf83d30e02(const FAxisAlignedBox3d& Box, int)
```

Лямбда AST · строки 2341–2344

```
2340 Захват лямбды — [&]
2342 Обновляет volSum операцией += с Box.Volume()
2343 Возвращает true
```

<a id="sym-1438216"></a>

## UE::Geometry::TMeshAABBTree3::test_coverage

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2352 · function

```
void UE::Geometry::TMeshAABBTree3::test_coverage(TArray<int> & tri_counts,TArray<int> & parent_indices,int IBox)
```

AST · строки 2352–2398

```
2354 Объявляет — int idx = BoxToIndex[IBox];
2356 Вызывает debug_check_child_tris_in_box(IBox)
2358 Если (idx < TrianglesEnd)
2361   Объявляет — int n = IndexList[idx];
2362   Объявляет — FAxisAlignedBox3d Box = GetBoxEps(IBox);
2363   Цикл — for (int i = 1; i <= n; ++i)
2365     Объявляет — int ti = IndexList[idx + i];
2366     Операция — tri_counts[ti]++
2368     Объявляет — FIndex3i tv = Mesh->GetTriangle(ti);
2369     Цикл — for (int j = 0; j < 3; ++j)
2371       Объявляет — FVector3d V = Mesh->GetVertex(tv[j]);
2372       Вызывает checkSlow(Box.Contains(V))
2376 Иначе
2378   Объявляет — int i0 = IndexList[idx];
2379   Если (i0 < 0)
2382     Записывает в i0 значение (-i0) - 1
2383     Записывает в parent_indices[i0] значение IBox
2384     Вызывает test_coverage(tri_counts, parent_indices, i0)
2386   Иначе
2389     Записывает в i0 значение i0 - 1
2390     Записывает в parent_indices[i0] значение IBox
2391     Вызывает test_coverage(tri_counts, parent_indices, i0)
2392     Объявляет — int i1 = IndexList[idx + 1];
2393     Записывает в i1 значение i1 - 1
2394     Записывает в parent_indices[i1] значение IBox
2395     Вызывает test_coverage(tri_counts, parent_indices, i1)
```

<a id="sym-1438217"></a>

## UE::Geometry::TMeshAABBTree3::debug_check_child_tri_distances

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2401 · function

```
void UE::Geometry::TMeshAABBTree3::debug_check_child_tri_distances(int IBox,const FVector3d & P)
```

AST · строки 2401–2416

```
2403 Объявляет — double fBoxDistSqr = BoxDistanceSqr(IBox, P);
2406 Объявляет — FTreeTraversal t;
2407 Записывает в t.NextTriangleF значение [&](int TID) { double fTriDistSqr = TMeshQueries<TriangleMeshType>::TriDistanceSqr(*Mesh, TID, P); if (fTriDistSqr < fBoxDistSqr) { checkSlow(fabs(fTriDistSqr - fBoxDistSqr) <= FMathd::ZeroTolerance * 100); } }
2415 Вызывает TreeTraversalImpl(IBox, 0, t, FQueryOptions())
```

<a id="sym-1438218"></a>

## UE::Geometry::TMeshAABBTree3::debug_check_child_tri_distances::__anona5cf83d30f02

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2408 · function

```
UE::Geometry::TMeshAABBTree3::debug_check_child_tri_distances::__anona5cf83d30f02(int TID)
```

Лямбда AST · строки 2408–2414

```
2407 Захват лямбды — [&]
2409 Объявляет — double fTriDistSqr = TMeshQueries<TriangleMeshType>::TriDistanceSqr(*Mesh, TID, P);
2410 Если (fTriDistSqr < fBoxDistSqr)
2412   Вызывает checkSlow(fabs(fTriDistSqr - fBoxDistSqr) <= FMathd::ZeroTolerance * 100)
```

<a id="sym-1438219"></a>

## UE::Geometry::TMeshAABBTree3::debug_check_child_tris_in_box

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2419 · function

```
void UE::Geometry::TMeshAABBTree3::debug_check_child_tris_in_box(int IBox)
```

AST · строки 2419–2433

```
2421 Объявляет — FAxisAlignedBox3d Box = GetBoxEps(IBox);
2422 Объявляет — FTreeTraversal t;
2423 Записывает в t.NextTriangleF значение [&](int TID) { FIndex3i tv = Mesh->GetTriangle(TID); for (int j = 0; j < 3; ++j) { FVector3d V = Mesh->GetVertex(tv[j]); checkSlow(Box.Contains(V)); } }
2432 Вызывает TreeTraversalImpl(IBox, 0, t, FQueryOptions())
```

<a id="sym-1438220"></a>

## UE::Geometry::TMeshAABBTree3::debug_check_child_tris_in_box::__anona5cf83d31002

Source/Runtime/GeometryCore/Public/Spatial/MeshAABBTree3.h, строка 2424 · function

```
UE::Geometry::TMeshAABBTree3::debug_check_child_tris_in_box::__anona5cf83d31002(int TID)
```

Лямбда AST · строки 2424–2431

```
2423 Захват лямбды — [&]
2425 Объявляет — FIndex3i tv = Mesh->GetTriangle(TID);
2426 Цикл — for (int j = 0; j < 3; ++j)
2428   Объявляет — FVector3d V = Mesh->GetVertex(tv[j]);
2429   Вызывает checkSlow(Box.Contains(V))
```

<a id="sym-1438221"></a>

## UE::Geometry::TMeshSpatialSort::TMeshSpatialSort

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 97 · function

```
UE::Geometry::TMeshSpatialSort::TMeshSpatialSort()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1438222"></a>

## UE::Geometry::TMeshSpatialSort::TMeshSpatialSort

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 100 · function

```
UE::Geometry::TMeshSpatialSort::TMeshSpatialSort(TArrayView<const TriangleMeshType> InputMeshesIn,TArrayView<const FAxisAlignedBox3d> MeshBoundsIn=TArrayView<const FAxisAlignedBox3d> ())
```

AST · строки 100–104

```
101 Инициализирует — : InputMeshes(InputMeshesIn)
103 Вызывает ensure(false)
```

<a id="sym-1438223"></a>

## UE::Geometry::TMeshSpatialSort::Compute

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 107 · function

```
void UE::Geometry::TMeshSpatialSort::Compute()
```

AST · строки 107–111

```
109 Вызывает ensure(false)
110 Вызывает Compute(InputMeshes)
```

<a id="sym-1438224"></a>

## UE::Geometry::TMeshSpatialSort::Compute

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 113 · function

```
void UE::Geometry::TMeshSpatialSort::Compute(TArrayView<const TriangleMeshType> InInputMeshes,TArrayView<const FAxisAlignedBox3d> MeshBoundsIn=TArrayView<const FAxisAlignedBox3d> ())
```

AST · строки 113–116

```
115 Вызывает Compute([&InInputMeshes](int32 Idx) { return &InInputMeshes[Idx]; }, InInputMeshes.Num(), MeshBoundsIn)
```

<a id="sym-1438225"></a>

## UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400102

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 115 · function

```
UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400102(int32 Idx)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&InInputMeshes]
115 Возвращает &InInputMeshes[Idx]
```

<a id="sym-1438226"></a>

## UE::Geometry::TMeshSpatialSort::Compute

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 118 · function

```
void UE::Geometry::TMeshSpatialSort::Compute(TArrayView<const TriangleMeshType * > InInputMeshes,TArrayView<const FAxisAlignedBox3d> MeshBoundsIn=TArrayView<const FAxisAlignedBox3d> ())
```

AST · строки 118–121

```
120 Вызывает Compute([&InInputMeshes](int32 Idx) { return InInputMeshes[Idx]; }, InInputMeshes.Num(), MeshBoundsIn)
```

<a id="sym-1438227"></a>

## UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400202

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 120 · function

```
UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400202(int32 Idx)
```

Лямбда AST · строки 120–120

```
120 Захват лямбды — [&InInputMeshes]
120 Возвращает InInputMeshes[Idx]
```

<a id="sym-1438228"></a>

## UE::Geometry::TMeshSpatialSort::Compute

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 123 · function

```
void UE::Geometry::TMeshSpatialSort::Compute(TArrayView<const TUniquePtr<TriangleMeshType>> InInputMeshes,TArrayView<const FAxisAlignedBox3d> MeshBoundsIn=TArrayView<const FAxisAlignedBox3d> ())
```

AST · строки 123–126

```
125 Вызывает Compute([&InInputMeshes](int32 Idx) { return InInputMeshes[Idx].Get(); }, InInputMeshes.Num(), MeshBoundsIn)
```

<a id="sym-1438229"></a>

## UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400302

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 125 · function

```
UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400302(int32 Idx)
```

Лямбда AST · строки 125–125

```
125 Захват лямбды — [&InInputMeshes]
125 Возвращает InInputMeshes[Idx].Get()
```

<a id="sym-1438230"></a>

## UE::Geometry::TMeshSpatialSort::Compute

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 128 · function

```
void UE::Geometry::TMeshSpatialSort::Compute(TFunctionRef<const TriangleMeshType * (int32)> GetInputMesh,int32 NumInputMeshes,TArrayView<const FAxisAlignedBox3d> MeshBoundsIn=TArrayView<const FAxisAlignedBox3d> ())
```

AST · строки 128–300

```
130 Вызывает MeshBounds.Reset()
132 Если (MeshBoundsIn.Num() == NumInputMeshes)
134   Вызывает MeshBounds.Append(MeshBoundsIn)
136 Иначе
138   Вызывает InitBounds(GetInputMesh, NumInputMeshes)
141 Объявляет — FAxisAlignedBox3d CombinedBounds;
142 Перебор — for (const FAxisAlignedBox3d& Bounds : MeshBounds)
144   Вызывает CombinedBounds.Contain(Bounds)
147 Вызывает Nests.Empty()
148 Вызывает SkippedMeshIndices.Empty()
150 Объявляет — int32 N = NumInputMeshes;
151 Объявляет — TArray<int> MeshIndices;
152 Вызывает MeshIndices.SetNum(N)
153 Цикл — for (int i = 0; i < N; i++)
155   Записывает в MeshIndices[i] значение i
159 Операция — struct FMeshInfo { double Volume; bool bPositiveVolume; }
164 Объявляет — TArray<FMeshInfo> Info;
165 Вызывает Info.SetNum(N)
166 Объявляет — double DimScaleFactor = 1.0 / (CombinedBounds.MaxDim() + KINDA_SMALL_NUMBER);
167 Цикл — for (int i = 0; i < N; i++)
169   Объявляет — double SignedVolume = TMeshQueries<TriangleMeshType>::GetVolumeNonWatertight(*GetInputMesh(i), DimScaleFactor);
170   Записывает в Info[i].bPositiveVolume значение SignedVolume >= 0
171   Записывает в Info[i].Volume значение FMathd::Abs(SignedVolume)
174 Вызывает MeshIndices.Sort([&Info](int Ind1, int Ind2) { return Info[Ind1].Volume > Info[Ind2].Volume; } )
180 Объявляет — TArray<int> Parent;
181 Вызывает Parent.Init(-1, N)
186 Цикл — for (int ParentCand = 0; ParentCand + 1 < N; ParentCand++)
188   Объявляет — int PIdx = MeshIndices[ParentCand];
189   Объявляет — const FMeshInfo& PInfo = Info[PIdx];
190   Объявляет — const TriangleMeshType& PMesh = *GetInputMesh(PIdx);
191   Если (NestingMethod == ENestingMethod::InLargestParent && Parent[ParentCand] != -1)
193     Переходит к следующей итерации — continue;
196   Если (!PInfo.bPositiveVolume && NestingMethod != ENestingMethod::InSmallestParent && bOnlyParentPostiveVolumes)
199     Переходит к следующей итерации — continue;
202   Объявляет — double WindingTestSign = PInfo.bPositiveVolume ? 1 : -1;
203   Объявляет — TMeshAABBTree3<TriangleMeshType> Spatial(GetInputMesh(PIdx));
204   Объявляет — TFastWindingTree<TriangleMeshType> Winding(&Spatial);
205   Цикл — for (int ChildCand = ParentCand + 1; ChildCand < N; ChildCand++)
207     Объявляет — int CIdx = MeshIndices[ChildCand];
208     Объявляет — const FMeshInfo& CInfo = Info[CIdx];
209     Объявляет — const TriangleMeshType& CMesh = *GetInputMesh(CIdx);
210     Если (CMesh.VertexCount() == 0)
212       Переходит к следующей итерации — continue;
214     Если (NestingMethod == ENestingMethod::InLargestParent)
217       Если ((bOnlyNestNegativeVolumes && CInfo.bPositiveVolume) || Parent[ChildCand] != -1)
219         Переходит к следующей итерации — continue;
222     Если (bOnlyCheckSingleVertexForNesting)
224       Объявляет — FVector3d Vert;
226       Цикл — for (int VID = 0; VID < CMesh.MaxVertexID(); VID++)
228         Если (CMesh.IsVertex(VID))
230           Записывает в Vert значение CMesh.GetVertex(VID)
231           Выходит из ближайшего цикла или switch — break;
235       Объявляет — double WindingNumber = Winding.FastWindingNumber(Vert);
236       Если (WindingNumber*WindingTestSign > .5)
238         Записывает в Parent[ChildCand] значение ParentCand
241     Иначе
243       Объявляет — bool bHasOutsideSample = false;
244       Цикл — for (int VID = 0; VID < CMesh.MaxVertexID(); VID++)
246         Если (CMesh.IsVertex(VID))
248           Объявляет — double WindingNumber = Winding.FastWindingNumber(CMesh.GetVertex(VID));
249           Если (WindingNumber * WindingTestSign < .5)
251             Записывает в bHasOutsideSample значение true
252             Выходит из ближайшего цикла или switch — break;
256       Если (!bHasOutsideSample)
258         Записывает в Parent[ChildCand] значение ParentCand
265 Объявляет — TArray<bool> Taken;
266 Вызывает Taken.SetNumZeroed(N)
267 Цикл — for (int NestCand = 0; NestCand < N; NestCand++)
269   Объявляет — int NIdx = MeshIndices[NestCand];
270   Если (Taken[NestCand])
272     Переходит к следующей итерации — continue;
274   Если (bOnlyParentPostiveVolumes && !Info[NIdx].bPositiveVolume)
276     Вызывает SkippedMeshIndices.Add(NIdx)
277     Переходит к следующей итерации — continue;
279   Объявляет — FMeshNesting& Nest = Nests.Emplace_GetRef();
280   Записывает в Nest.OuterIndex значение NIdx
282   Если (NestingMethod == ENestingMethod::InSmallestParent)
284     Объявляет — int ParentCand = Parent[NestCand];
285     Если (ParentCand > -1)
287       Записывает в Nest.ParentIndex значение MeshIndices[ParentCand]
290   Цикл — for (int HoleCand = NestCand + 1; HoleCand < N; HoleCand++)
292     Объявляет — int MIdx = MeshIndices[HoleCand];
293     Если (Parent[HoleCand] == NestCand && (!Info[MIdx].bPositiveVolume || !bOnlyNestNegativeVolumes))
295       Вызывает Nest.InnerIndices.Add(MIdx)
296       Записывает в Taken[HoleCand] значение true
```

<a id="sym-1438231"></a>

## UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400402

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 175 · function

```
UE::Geometry::TMeshSpatialSort::Compute::__anonac7b11400402(int Ind1, int Ind2)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [&Info]
176 Возвращает Info[Ind1].Volume > Info[Ind2].Volume
```

<a id="sym-1438232"></a>

## UE::Geometry::TMeshSpatialSort::InitBounds

Source/Runtime/GeometryCore/Public/Spatial/MeshSpatialSort.h, строка 304 · function

```
void UE::Geometry::TMeshSpatialSort::InitBounds(TFunctionRef<const TriangleMeshType * (int32)> GetInputMesh,int32 NumInputMeshes)
```

AST · строки 304–312

```
306 Вызывает MeshBounds.Reset()
307 Вызывает MeshBounds.Reserve(NumInputMeshes)
308 Цикл — for (int32 Idx = 0; Idx < NumInputMeshes; ++Idx)
310   Вызывает MeshBounds.Add(TMeshQueries<TriangleMeshType>::GetBounds(*GetInputMesh(Idx)))
```

<a id="sym-1438233"></a>

## UE::Geometry::TMeshWindingNumberGrid::__anon7991b7690102

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 64 · function

```
UE::Geometry::TMeshWindingNumberGrid::__anon7991b7690102()
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Возвращает false
```

<a id="sym-1438234"></a>

## UE::Geometry::TMeshWindingNumberGrid::TMeshWindingNumberGrid

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 74 · function

```
UE::Geometry::TMeshWindingNumberGrid::TMeshWindingNumberGrid(const TriangleMeshType * Mesh,TFastWindingTree<TriangleMeshType> * FastWinding,double CellSize)
```

AST · строки 74–77

```
75 Инициализирует — : Mesh(Mesh), FastWinding(FastWinding), CellSize(CellSize), MeshSDF(Mesh, (float)CellSize, FastWinding->GetTree())
76 Пустое тело функции.
```

<a id="sym-1438235"></a>

## UE::Geometry::TMeshWindingNumberGrid::Compute

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 80 · function

```
void UE::Geometry::TMeshWindingNumberGrid::Compute()
```

AST · строки 80–113

```
83 Объявляет — FAxisAlignedBox3d bounds = FastWinding->GetTree()->GetBoundingBox();
85 Если (bounds.IsEmpty())
87   Завершает вызов без значения
90 Объявляет — float fBufferWidth = (float)BufferCells * (float)CellSize;
91 Записывает в GridOrigin значение (FVector3f)bounds.Min - fBufferWidth * FVector3f::One()
92 Объявляет — FVector3f max = (FVector3f)bounds.Max + fBufferWidth * FVector3f::One();
93 Объявляет — int ni = (int)((max.X - GridOrigin.X) / (float)CellSize) + 1;
94 Объявляет — int nj = (int)((max.Y - GridOrigin.Y) / (float)CellSize) + 1;
95 Объявляет — int nk = (int)((max.Z - GridOrigin.Z) / (float)CellSize) + 1;
97 Если (ni >= 0 && nj >= 0 && nk >= 0)
99   Если (ComputeMode == EComputeModes::FullGrid)
101     Вызывает make_grid_dense(GridOrigin, (float)CellSize, ni, nj, nk, WindingGrid)
103   Иначе
105     Вызывает make_grid(GridOrigin, (float)CellSize, ni, nj, nk, WindingGrid)
109 Если (!bWantMeshSDFGrid)
111   Вызывает MeshSDF.Empty()
```

<a id="sym-1438236"></a>

## UE::Geometry::TMeshWindingNumberGrid::Dimensions

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 117 · function

```
FVector3i UE::Geometry::TMeshWindingNumberGrid::Dimensions() const
```

Возвращает результат WindingGrid.GetDimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает WindingGrid.GetDimensions()
```

<a id="sym-1438237"></a>

## UE::Geometry::TMeshWindingNumberGrid::At

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 122 · function

```
const float & UE::Geometry::TMeshWindingNumberGrid::At(int I,int J,int K) const
```

Возвращает результат WindingGrid.At с аргументами I, J, K. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает WindingGrid.At(I, J, K)
```

<a id="sym-1438238"></a>

## UE::Geometry::TMeshWindingNumberGrid::GetValue

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 127 · function

```
float UE::Geometry::TMeshWindingNumberGrid::GetValue(const FVector3i & IJK) const
```

Возвращает результат индексирования WindingGrid значением IJK. Проверка допустимости индекса внутри оператора [] зависит от типа WindingGrid.

AST · строки 127–130

```
129 Возвращает WindingGrid[IJK]
```

<a id="sym-1438239"></a>

## UE::Geometry::TMeshWindingNumberGrid::CellCenter

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 132 · function

```
FVector3f UE::Geometry::TMeshWindingNumberGrid::CellCenter(int I,int J,int K)
```

AST · строки 132–137

```
134 Возвращает FVector3f((float)I * CellSize + GridOrigin.X, (float)J * CellSize + GridOrigin.Y, (float)K * CellSize + GridOrigin.Z)
```

<a id="sym-1438240"></a>

## UE::Geometry::TMeshWindingNumberGrid::make_grid

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 141 · function

```
void UE::Geometry::TMeshWindingNumberGrid::make_grid(FVector3f origin,float dx,int ni,int nj,int nk,FDenseGrid3f & winding)
```

AST · строки 141–302

```
143 Вызывает winding.Resize(ni, nj, nk)
144 Вызывает winding.Assign(FMathf::MaxReal)
147 Вызывает FastWinding->Build(false)
156 Записывает в MeshSDF.bComputeSigns значение false
157 Записывает в MeshSDF.CancelF значение CancelF
158 Вызывает MeshSDF.Compute(FastWinding->GetTree()->GetBoundingBox())
159 Если (CancelF())
161   Завершает вызов без значения
164 Объявляет — FDenseGrid3f& distances = MeshSDF.Grid;
167 Объявляет — double ox = (double)origin[0], oy = (double)origin[1], oz = (double)origin[2];
168 Вызывает ParallelFor(nj*nk, [this, origin, dx, ni, nj, nk, &winding, &distances](int LinearJK) { if (CancelF()) { return; } int J = LinearJK % nj, K = LinearJK / nj; int StartIdx = ni * (J + nj * K); for (int I = 0; I < ni; ++I) { int LinearIdx = StartIdx + I; float dist = distances[LinearIdx]; // this could be tighter? but I don't think it matters... if (dist < CellSize) { FVector3d gx((float)I * dx + origin[0], (float)J * dx + origin[1], (float)K * dx + origin[2]); winding[LinearIdx] = (float)FastWinding->FastWindingNumber(gx); } } })
188 Если (CancelF())
190   Завершает вызов без значения
198 Объявляет — FAxisAlignedBox3i bounds = winding.Bounds();
199 Обновляет bounds.Max операцией -= с FVector3i::One()
204 Объявляет — TArray<bool> bits;
205 Вызывает check(winding.Num() <= MAX_int32)
206 Вызывает bits.SetNumZeroed(static_cast<int32>(winding.Num()))
208 Объявляет — TArray<int> cur_front;
209 Цикл — for (int32 LinearIdx = 0; LinearIdx < bits.Num(); LinearIdx++)
211   Если (winding[LinearIdx] != FMathf::MaxReal)
213     Вызывает cur_front.Add(LinearIdx)
214     Записывает в bits[LinearIdx] значение true
217 Если (CancelF())
219   Завершает вызов без значения
223 Объявляет — TSet<int> queue;
224 Объявляет — FCriticalSection QueueSection;
226 Цикл с условием — while (true)
228   Если (CancelF())
230     Завершает вызов без значения
234   Объявляет — bool abort = false;
235   Вызывает ParallelFor(cur_front.Num(), [this, origin, dx, ni, nj, nk, &winding, &distances, &bounds, &bits, &cur_front, &queue, &QueueSection, &abort](int FrontIdx) { if (FrontIdx % 100 == 0) { abort = CancelF(); } if (abort) { return; } FVector3i ijk = winding.GetCoords(cur_front[FrontIdx]); float val = winding[ijk]; // check 26-neighbours to see if we have a crossing in any direction for (int K = 0; K < 26; ++K) { FVector3i nijk = ijk + IndexUtil::GridOffsets26[K]; if (bounds.Contains(nijk) == false) { continue; } checkSlow(winding.GetIndex(nijk) <= MAX_int32); int LinearNIJK = static_cast<int32>(winding.GetIndex(nijk)); float val2 = winding[LinearNIJK]; if (val2 == FMathf::MaxReal) { FVector3d gx((float)nijk.X * dx + origin[0], (float)nijk.Y * dx + origin[1], (float)nijk.Z * dx + origin[2]); val2 = (float)FastWinding->FastWindingNumber(gx); winding[LinearNIJK] = val2; } if (bits[LinearNIJK] == false) { // this is a 'new' voxel this round. // If we have a MWN-iso-crossing, add it to the front next round bool crossing = (val <= WindingIsoValue && val2 > WindingIsoValue) || (val > WindingIsoValue && val2 <= WindingIsoValue); if (crossing) { FScopeLock QueueLock(&QueueSection); queue.Add(LinearNIJK); } } } })
277   Если (queue.Num() == 0)
279     Выходит из ближайшего цикла или switch — break;
283   Перебор — for (int LinearIdx : queue)
285     Записывает в bits[LinearIdx] значение true
287   Вызывает cur_front.Reset()
288   Перебор — for (int idx : queue)
290     Вызывает cur_front.Add(idx)
292   Вызывает queue.Reset()
295 Если (CancelF())
297   Завершает вызов без значения
301 Вызывает fill_spans(ni, nj, nk, winding)
```

<a id="sym-1438241"></a>

## UE::Geometry::TMeshWindingNumberGrid::make_grid::__anon7991b7690202

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 169 · function

```
UE::Geometry::TMeshWindingNumberGrid::make_grid::__anon7991b7690202(int LinearJK)
```

Лямбда AST · строки 169–187

```
168 Захват лямбды — [this, origin, dx, ni, nj, nk, &winding, &distances]
170 Если (CancelF())
172   Завершает вызов без значения
174 Объявляет — int J = LinearJK % nj, K = LinearJK / nj;
175 Объявляет — int StartIdx = ni * (J + nj * K);
176 Цикл — for (int I = 0; I < ni; ++I)
178   Объявляет — int LinearIdx = StartIdx + I;
179   Объявляет — float dist = distances[LinearIdx];
181   Если (dist < CellSize)
183     Объявляет — FVector3d gx((float)I * dx + origin[0], (float)J * dx + origin[1], (float)K * dx + origin[2]);
184     Записывает в winding[LinearIdx] значение (float)FastWinding->FastWindingNumber(gx)
```

<a id="sym-1438242"></a>

## UE::Geometry::TMeshWindingNumberGrid::make_grid::__anon7991b7690302

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 236 · function

```
UE::Geometry::TMeshWindingNumberGrid::make_grid::__anon7991b7690302(int FrontIdx)
```

Лямбда AST · строки 236–276

```
235 Захват лямбды — [this, origin, dx, ni, nj, nk, &winding, &distances, &bounds, &bits, &cur_front, &queue, &QueueSection, &abort]
237 Если (FrontIdx % 100 == 0)
239   Записывает в abort значение CancelF()
241 Если (abort)
243   Завершает вызов без значения
246 Объявляет — FVector3i ijk = winding.GetCoords(cur_front[FrontIdx]);
247 Объявляет — float val = winding[ijk];
250 Цикл — for (int K = 0; K < 26; ++K)
251   Объявляет — FVector3i nijk = ijk + IndexUtil::GridOffsets26[K];
252   Если (bounds.Contains(nijk) == false)
254     Переходит к следующей итерации — continue;
256   Вызывает checkSlow(winding.GetIndex(nijk) <= MAX_int32)
257   Объявляет — int LinearNIJK = static_cast<int32>(winding.GetIndex(nijk));
258   Объявляет — float val2 = winding[LinearNIJK];
259   Если (val2 == FMathf::MaxReal)
260     Объявляет — FVector3d gx((float)nijk.X * dx + origin[0], (float)nijk.Y * dx + origin[1], (float)nijk.Z * dx + origin[2]);
261     Записывает в val2 значение (float)FastWinding->FastWindingNumber(gx)
262     Записывает в winding[LinearNIJK] значение val2
264   Если (bits[LinearNIJK] == false)
267     Объявляет — bool crossing = (val <= WindingIsoValue && val2 > WindingIsoValue) || (val > WindingIsoValue && val2 <= WindingIsoValue);
269     Если (crossing)
271       Объявляет — FScopeLock QueueLock(&QueueSection);
272       Вызывает queue.Add(LinearNIJK)
```

<a id="sym-1438243"></a>

## UE::Geometry::TMeshWindingNumberGrid::make_grid_dense

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 306 · function

```
void UE::Geometry::TMeshWindingNumberGrid::make_grid_dense(FVector3f origin,float dx,int ni,int nj,int nk,FDenseGrid3f & winding)
```

AST · строки 306–330

```
308 Вызывает winding.Resize(ni, nj, nk)
311 Вызывает FastWinding->Build(false)
313 Объявляет — bool abort = false;
314 Вызывает check(winding.Num() <= MAX_int32)
315 Вызывает ParallelFor(static_cast<int32>(winding.Num()), [this, origin, dx, &winding, &abort](int LinearIdx) { if (LinearIdx % 100 == 0) { abort = CancelF(); } if (abort) { return; } FVector3i ijk = winding.GetCoords(LinearIdx); FVector3d gx((double)ijk.X * dx + origin[0], (double)ijk.Y * dx + origin[1], (double)ijk.Z * dx + origin[2]); winding[LinearIdx] = (float)FastWinding->FastWindingNumber(gx); })
```

<a id="sym-1438244"></a>

## UE::Geometry::TMeshWindingNumberGrid::make_grid_dense::__anon7991b7690402

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 316 · function

```
UE::Geometry::TMeshWindingNumberGrid::make_grid_dense::__anon7991b7690402(int LinearIdx)
```

Лямбда AST · строки 316–328

```
315 Захват лямбды — [this, origin, dx, &winding, &abort]
317 Если (LinearIdx % 100 == 0)
319   Записывает в abort значение CancelF()
321 Если (abort)
323   Завершает вызов без значения
325 Объявляет — FVector3i ijk = winding.GetCoords(LinearIdx);
326 Объявляет — FVector3d gx((double)ijk.X * dx + origin[0], (double)ijk.Y * dx + origin[1], (double)ijk.Z * dx + origin[2]);
327 Записывает в winding[LinearIdx] значение (float)FastWinding->FastWindingNumber(gx)
```

<a id="sym-1438245"></a>

## UE::Geometry::TMeshWindingNumberGrid::fill_spans

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 333 · function

```
void UE::Geometry::TMeshWindingNumberGrid::fill_spans(int ni,int nj,int nk,FDenseGrid3f & winding)
```

AST · строки 333–360

```
335 Вызывает ParallelFor(nj*nk, [this, ni, nj, nk, &winding](int LinearJK) { int J = LinearJK % nj, K = LinearJK / nj; int StartIdx = ni * (J + nj * K); float last = winding[StartIdx]; if (last == FMathf::MaxReal) { last = 0; } for (int I = 0; I < ni; ++I) { int LinearIdx = I + StartIdx; if (winding[LinearIdx] == FMathf::MaxReal) { winding[LinearIdx] = last; } else { last = winding[LinearIdx]; if (last < WindingIsoValue) // propagate zeros on outside { last = 0; } } } })
```

<a id="sym-1438246"></a>

## UE::Geometry::TMeshWindingNumberGrid::fill_spans::__anon7991b7690502

Source/Runtime/GeometryCore/Public/Spatial/MeshWindingNumberGrid.h, строка 336 · function

```
UE::Geometry::TMeshWindingNumberGrid::fill_spans::__anon7991b7690502(int LinearJK)
```

Лямбда AST · строки 336–359

```
335 Захват лямбды — [this, ni, nj, nk, &winding]
337 Объявляет — int J = LinearJK % nj, K = LinearJK / nj;
338 Объявляет — int StartIdx = ni * (J + nj * K);
339 Объявляет — float last = winding[StartIdx];
340 Если (last == FMathf::MaxReal)
342   Записывает в last значение 0
344 Цикл — for (int I = 0; I < ni; ++I)
345   Объявляет — int LinearIdx = I + StartIdx;
346   Если (winding[LinearIdx] == FMathf::MaxReal)
348     Записывает в winding[LinearIdx] значение last
350   Иначе
352     Записывает в last значение winding[LinearIdx]
353     Если (last < WindingIsoValue)
355       Записывает в last значение 0
```

<a id="sym-1438247"></a>

## UE::Geometry::FOccupancyGrid3::FOccupancyGrid3

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 30 · function

```
UE::Geometry::FOccupancyGrid3::FOccupancyGrid3(const MeshType & InMesh,const int32 InVoxelResolution)
```

AST · строки 30–102

```
36 Объявляет — TMeshAABBTree3<MeshType> Spatial(&InMesh);
37 Объявляет — TFastWindingTree FastWinding(&Spatial);
38 Объявляет — const FAxisAlignedBox3d Bounds = Spatial.GetBoundingBox();
39 Записывает в CellSize значение float(Bounds.MaxDim() / InVoxelResolution)
40 Записывает в CellMidPoint значение {CellSize / 2.0f, CellSize / 2.0f, CellSize / 2.0f}
42 Объявляет — TMeshWindingNumberGrid WindingGrid(&InMesh, &FastWinding, CellSize);
44 Вызывает WindingGrid.Compute()
47 Объявляет — const FVector3i WindingDims = WindingGrid.Dimensions();
48 Записывает в Occupancy значение {WindingDims.X - 1, WindingDims.Y - 1, WindingDims.Z - 1, EDomain::Exterior}
50 Записывает в GridOrigin значение WindingGrid.GridOrigin + CellMidPoint
52 Объявляет — static constexpr FVector3i CornerOffsets[] = { FVector3i(0, 0, 0), FVector3i(0, 0, 1), FVector3i(0, 1, 0), FVector3i(0, 1, 1), FVector3i(1, 0, 0), FVector3i(1, 0, 1), FVector3i(1, 1, 0), FVector3i(1, 1, 1), };
63 Если (!ensure(Occupancy.Num() <= (int64)MAX_int32))
66   Завершает вызов без значения
68 Вызывает ParallelFor(static_cast<int32>(Occupancy.Num()), [&](const int32 OccupancyId) { const FVector3i OccupancyIndex(Occupancy.GetCoords(OccupancyId)); const SIZE_T Count = Algo::CountIf(CornerOffsets, [&WindingGrid, OccupancyIndex](FVector3i CornerOffset) { const FVector3i CornerIndex(OccupancyIndex + CornerOffset); return WindingGrid.GetValue(CornerIndex) >= WindingGrid.WindingIsoValue; }); if (Count == 8) { Occupancy[OccupancyIndex] = EDomain::Interior; } else if (Count > 0) { Occupancy[OccupancyIndex] = EDomain::Boundary; } })
89 Цикл — for (int32 VertexIdx = 0; VertexIdx < InMesh.VertexCount(); VertexIdx++)
91   Объявляет — const FVector3d& Pos = InMesh.GetVertex(VertexIdx);
92   Объявляет — const FVector3i OccupancyIndex = GetCellIndexFromPoint(FVector(Pos));
94   Если (ensure(Occupancy.IsValidIndex(OccupancyIndex)))
96     Если (Occupancy[OccupancyIndex] == EDomain::Exterior)
98       Записывает в Occupancy[OccupancyIndex] значение EDomain::Boundary
```

<a id="sym-1438248"></a>

## UE::Geometry::FOccupancyGrid3::FOccupancyGrid3::__anon39bd8ebb0102

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 69 · function

```
UE::Geometry::FOccupancyGrid3::FOccupancyGrid3::__anon39bd8ebb0102(const int32 OccupancyId)
```

Лямбда AST · строки 69–85

```
68 Захват лямбды — [&]
70 Объявляет — const FVector3i OccupancyIndex(Occupancy.GetCoords(OccupancyId));
71 Объявляет — const SIZE_T Count = Algo::CountIf(CornerOffsets, [&WindingGrid, OccupancyIndex](FVector3i CornerOffset) { const FVector3i CornerIndex(OccupancyIndex + CornerOffset); return WindingGrid.GetValue(CornerIndex) >= WindingGrid.WindingIsoValue; });
77 Если (Count == 8)
79   Записывает в Occupancy[OccupancyIndex] значение EDomain::Interior
81 Иначе
81   Если (Count > 0)
83     Записывает в Occupancy[OccupancyIndex] значение EDomain::Boundary
```

<a id="sym-1438249"></a>

## UE::Geometry::FOccupancyGrid3::FOccupancyGrid3::__anon39bd8ebb0102::__anon39bd8ebb0202

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 72 · function

```
UE::Geometry::FOccupancyGrid3::FOccupancyGrid3::__anon39bd8ebb0102::__anon39bd8ebb0202(FVector3i CornerOffset)
```

Лямбда AST · строки 72–75

```
71 Захват лямбды — [&WindingGrid, OccupancyIndex]
73 Объявляет — const FVector3i CornerIndex(OccupancyIndex + CornerOffset);
74 Возвращает WindingGrid.GetValue(CornerIndex) >= WindingGrid.WindingIsoValue
```

<a id="sym-1438250"></a>

## UE::Geometry::FOccupancyGrid3::GetCellIndexFromPoint

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 107 · function

```
FVector3i UE::Geometry::FOccupancyGrid3::GetCellIndexFromPoint(const FVector & InPoint) const
```

AST · строки 107–115

```
109 Объявляет — FVector3f PP(InPoint);
110 Обновляет PP операцией -= с GridOrigin
112 Возвращает { FMath::FloorToInt(PP.X / CellSize), FMath::FloorToInt(PP.Y / CellSize), FMath::FloorToInt(PP.Z / CellSize) }
```

<a id="sym-1438251"></a>

## UE::Geometry::FOccupancyGrid3::GetCellCenterFromIndex

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 119 · function

```
FVector3f UE::Geometry::FOccupancyGrid3::GetCellCenterFromIndex(const FVector3i & Index) const
```

AST · строки 119–124

```
121 Возвращает {float(Index.X) * CellSize + GridOrigin.X + CellMidPoint.X, float(Index.Y) * CellSize + GridOrigin.Y + CellMidPoint.Y, float(Index.Z) * CellSize + GridOrigin.Z + CellMidPoint.Z}
```

<a id="sym-1438252"></a>

## UE::Geometry::FOccupancyGrid3::GetCellBoxFromIndex

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 128 · function

```
FBox3f UE::Geometry::FOccupancyGrid3::GetCellBoxFromIndex(const FVector3i & Index) const
```

AST · строки 128–132

```
130 Объявляет — const FVector3f P = GetCellCenterFromIndex(Index);
131 Возвращает {P - CellMidPoint, P + CellMidPoint}
```

<a id="sym-1438253"></a>

## UE::Geometry::FOccupancyGrid3::GetOccupancyStateGrid

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 135 · function

```
const TDenseGrid3<EDomain> & UE::Geometry::FOccupancyGrid3::GetOccupancyStateGrid() const
```

Границы Ctags · строки 135–138

```
137 Возвращает Occupancy
```

<a id="sym-1438254"></a>

## UE::Geometry::FOccupancyGrid3::GetCellSize

Source/Runtime/GeometryCore/Public/Spatial/OccupancyGrid3.h, строка 141 · function

```
float UE::Geometry::FOccupancyGrid3::GetCellSize() const
```

AST · строки 141–144

```
143 Возвращает CellSize
```

<a id="sym-1438255"></a>

## UE::Geometry::TPointHashGrid2::TPointHashGrid2

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 46 · function

```
UE::Geometry::TPointHashGrid2::TPointHashGrid2(RealType cellSize,PointDataType InvalidValue)
```

AST · строки 46–48

```
46 Инициализирует — : Indexer(cellSize), InvalidValue(InvalidValue)
47 Пустое тело функции.
```

<a id="sym-1438256"></a>

## UE::Geometry::TPointHashGrid2::Reserve

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 54 · function

```
void UE::Geometry::TPointHashGrid2::Reserve(int32 Num)
```

Передаёт управление Hash.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает Hash.Reserve(Num)
```

<a id="sym-1438257"></a>

## UE::Geometry::TPointHashGrid2::GetInvalidValue

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 60 · function

```
PointDataType UE::Geometry::TPointHashGrid2::GetInvalidValue() const
```

AST · строки 60–63

```
62 Возвращает InvalidValue
```

<a id="sym-1438258"></a>

## UE::Geometry::TPointHashGrid2::InsertPoint

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 70 · function

```
void UE::Geometry::TPointHashGrid2::InsertPoint(const PointDataType & Value,const TVector2<RealType> & Position)
```

AST · строки 70–77

```
72 Объявляет — FVector2i idx = Indexer.ToGrid(Position);
74 Объявляет — FScopeLock Lock(&CriticalSection);
75 Вызывает Hash.Add(idx, Value)
```

<a id="sym-1438259"></a>

## UE::Geometry::TPointHashGrid2::InsertPointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 84 · function

```
void UE::Geometry::TPointHashGrid2::InsertPointUnsafe(const PointDataType & Value,const TVector2<RealType> & Position)
```

AST · строки 84–88

```
86 Объявляет — FVector2i idx = Indexer.ToGrid(Position);
87 Вызывает Hash.Add(idx, Value)
```

<a id="sym-1438260"></a>

## UE::Geometry::TPointHashGrid2::RemovePoint

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 97 · function

```
bool UE::Geometry::TPointHashGrid2::RemovePoint(const PointDataType & Value,const TVector2<RealType> & Position)
```

AST · строки 97–104

```
99 Объявляет — FVector2i idx = Indexer.ToGrid(Position);
101 Объявляет — FScopeLock Lock(&CriticalSection);
102 Возвращает Hash.RemoveSingle(idx, Value) > 0
```

<a id="sym-1438261"></a>

## UE::Geometry::TPointHashGrid2::RemovePointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 112 · function

```
bool UE::Geometry::TPointHashGrid2::RemovePointUnsafe(const PointDataType & Value,const TVector2<RealType> & Position)
```

AST · строки 112–116

```
114 Объявляет — FVector2i idx = Indexer.ToGrid(Position);
115 Возвращает Hash.RemoveSingle(idx, Value) > 0
```

<a id="sym-1438262"></a>

## UE::Geometry::TPointHashGrid2::UpdatePoint

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 125 · function

```
void UE::Geometry::TPointHashGrid2::UpdatePoint(const PointDataType & Value,const TVector2<RealType> & OldPosition,const TVector2<RealType> & NewPosition)
```

AST · строки 125–144

```
127 Объявляет — FVector2i old_idx = Indexer.ToGrid(OldPosition);
128 Объявляет — FVector2i new_idx = Indexer.ToGrid(NewPosition);
129 Если (old_idx == new_idx)
131   Завершает вызов без значения
133 Объявляет — bool bWasAtOldPos;
135 Объявляет — FScopeLock Lock(&CriticalSection);
136 Записывает в bWasAtOldPos значение Hash.RemoveSingle(old_idx, Value) > 0
138 Вызывает check(bWasAtOldPos)
140 Объявляет — FScopeLock Lock(&CriticalSection);
141 Вызывает Hash.Add(new_idx, Value)
143 Завершает вызов без значения
```

<a id="sym-1438263"></a>

## UE::Geometry::TPointHashGrid2::UpdatePointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 153 · function

```
void UE::Geometry::TPointHashGrid2::UpdatePointUnsafe(const PointDataType & Value,const TVector2<RealType> & OldPosition,const TVector2<RealType> & NewPosition)
```

AST · строки 153–165

```
155 Объявляет — FVector2i old_idx = Indexer.ToGrid(OldPosition);
156 Объявляет — FVector2i new_idx = Indexer.ToGrid(NewPosition);
157 Если (old_idx == new_idx)
159   Завершает вызов без значения
161 Объявляет — bool bWasAtOldPos = Hash.RemoveSingle(old_idx, Value) > 0;
162 Вызывает check(bWasAtOldPos)
163 Вызывает Hash.Add(new_idx, Value)
164 Завершает вызов без значения
```

<a id="sym-1438264"></a>

## UE::Geometry::TPointHashGrid2::__anon45d23d430102

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 179 · function

```
UE::Geometry::TPointHashGrid2::__anon45d23d430102(const PointDataType& data)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — []
179 Возвращает false
```

<a id="sym-1438265"></a>

## UE::Geometry::TPointHashGrid2::FindNearestInRadius

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid2.h, строка 176 · function

```
TPair<PointDataType,RealType> UE::Geometry::TPointHashGrid2::FindNearestInRadius(const TVector2<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc,TFunctionRef<bool (const PointDataType &)> IgnoreFunc=[](const PointDataType & data){}) const
```

AST · строки 176–218

```
181 Если (!Hash.Num())
183   Возвращает TPair<PointDataType, RealType>(GetInvalidValue(), TNumericLimits<RealType>::Max())
186 Объявляет — FVector2i min_idx = Indexer.ToGrid(QueryPoint - Radius * TVector2<RealType>::One());
187 Объявляет — FVector2i max_idx = Indexer.ToGrid(QueryPoint + Radius * TVector2<RealType>::One());
189 Объявляет — RealType min_distsq = TNumericLimits<RealType>::Max();
190 Объявляет — PointDataType nearest = GetInvalidValue();
191 Объявляет — RealType RadiusSquared = Radius * Radius;
193 Объявляет — TArray<PointDataType> Values;
194 Цикл — for (int yi = min_idx.Y; yi <= max_idx.Y; yi++)
196   Цикл — for (int xi = min_idx.X; xi <= max_idx.X; xi++)
198     Объявляет — FVector2i idx(xi, yi);
199     Вызывает Values.Reset()
200     Вызывает Hash.MultiFind(idx, Values)
201     Перебор — for (PointDataType Value : Values)
203       Если (IgnoreFunc(Value))
205         Переходит к следующей итерации — continue;
207       Объявляет — RealType distsq = DistanceSqFunc(Value);
208       Если (distsq < RadiusSquared && distsq < min_distsq)
210         Записывает в nearest значение Value
211         Записывает в min_distsq значение distsq
217 Возвращает TPair<PointDataType, RealType>(nearest, min_distsq)
```

<a id="sym-1438266"></a>

## UE::Geometry::TPointHashGrid3::TPointHashGrid3

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 47 · function

```
UE::Geometry::TPointHashGrid3::TPointHashGrid3(RealType CellSize,PointDataType InvalidValue)
```

AST · строки 47–49

```
47 Инициализирует — : Indexer(FMath::Max(TMathUtil<RealType>::ZeroTolerance, CellSize)), InvalidValue(InvalidValue)
48 Пустое тело функции.
```

<a id="sym-1438267"></a>

## UE::Geometry::TPointHashGrid3::Reserve

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 55 · function

```
void UE::Geometry::TPointHashGrid3::Reserve(int32 Num)
```

Передаёт управление Hash.Reserve с аргументами Num. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Hash.Reserve(Num)
```

<a id="sym-1438268"></a>

## UE::Geometry::TPointHashGrid3::Reset

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 64 · function

```
void UE::Geometry::TPointHashGrid3::Reset(RealType NewCellSize)
```

AST · строки 64–68

```
66 Вызывает Hash.Reset()
67 Записывает в Indexer.CellSize значение FMath::Max(TMathUtil<RealType>::ZeroTolerance, NewCellSize)
```

<a id="sym-1438269"></a>

## UE::Geometry::TPointHashGrid3::GetInvalidValue

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 71 · function

```
PointDataType UE::Geometry::TPointHashGrid3::GetInvalidValue() const
```

AST · строки 71–74

```
73 Возвращает InvalidValue
```

<a id="sym-1438270"></a>

## UE::Geometry::TPointHashGrid3::InsertPoint

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 81 · function

```
void UE::Geometry::TPointHashGrid3::InsertPoint(const PointDataType & Value,const TVector<RealType> & Position)
```

AST · строки 81–88

```
83 Объявляет — FVector3i idx = Indexer.ToGrid(Position);
85 Объявляет — UE::TScopeLock Lock(Mutex);
86 Вызывает Hash.Add(idx, Value)
```

<a id="sym-1438271"></a>

## UE::Geometry::TPointHashGrid3::InsertPointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 95 · function

```
void UE::Geometry::TPointHashGrid3::InsertPointUnsafe(const PointDataType & Value,const TVector<RealType> & Position)
```

AST · строки 95–99

```
97 Объявляет — FVector3i idx = Indexer.ToGrid(Position);
98 Вызывает Hash.Add(idx, Value)
```

<a id="sym-1438272"></a>

## UE::Geometry::TPointHashGrid3::RemovePoint

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 108 · function

```
bool UE::Geometry::TPointHashGrid3::RemovePoint(const PointDataType & Value,const TVector<RealType> & Position)
```

AST · строки 108–115

```
110 Объявляет — FVector3i idx = Indexer.ToGrid(Position);
112 Объявляет — UE::TScopeLock Lock(Mutex);
113 Возвращает Hash.RemoveSingle(idx, Value) > 0
```

<a id="sym-1438273"></a>

## UE::Geometry::TPointHashGrid3::RemovePointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 123 · function

```
bool UE::Geometry::TPointHashGrid3::RemovePointUnsafe(const PointDataType & Value,const TVector<RealType> & Position)
```

AST · строки 123–127

```
125 Объявляет — FVector3i idx = Indexer.ToGrid(Position);
126 Возвращает Hash.RemoveSingle(idx, Value) > 0
```

<a id="sym-1438274"></a>

## UE::Geometry::TPointHashGrid3::IsCellEmpty

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 136 · function

```
bool UE::Geometry::TPointHashGrid3::IsCellEmpty(const TVector<RealType> & Position)
```

AST · строки 136–143

```
138 Объявляет — FVector3i Idx = Indexer.ToGrid(Position);
140 Объявляет — UE::TScopeLock Lock(Mutex);
141 Возвращает !Hash.Contains(Idx)
```

<a id="sym-1438275"></a>

## UE::Geometry::TPointHashGrid3::IsCellEmptyUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 152 · function

```
bool UE::Geometry::TPointHashGrid3::IsCellEmptyUnsafe(const TVector<RealType> & Position)
```

AST · строки 152–156

```
154 Объявляет — FVector3i Idx = Indexer.ToGrid(Position);
155 Возвращает !Hash.Contains(Idx)
```

<a id="sym-1438276"></a>

## UE::Geometry::TPointHashGrid3::UpdatePoint

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 165 · function

```
void UE::Geometry::TPointHashGrid3::UpdatePoint(const PointDataType & Value,const TVector<RealType> & OldPosition,const TVector<RealType> & NewPosition)
```

AST · строки 165–184

```
167 Объявляет — FVector3i old_idx = Indexer.ToGrid(OldPosition);
168 Объявляет — FVector3i new_idx = Indexer.ToGrid(NewPosition);
169 Если (old_idx == new_idx)
171   Завершает вызов без значения
173 Объявляет — bool bWasAtOldPos;
175 Объявляет — UE::TScopeLock Lock(Mutex);
176 Записывает в bWasAtOldPos значение Hash.RemoveSingle(old_idx, Value) > 0
178 Вызывает check(bWasAtOldPos)
180 Объявляет — UE::TScopeLock Lock(Mutex);
181 Вызывает Hash.Add(new_idx, Value)
183 Завершает вызов без значения
```

<a id="sym-1438277"></a>

## UE::Geometry::TPointHashGrid3::UpdatePointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 193 · function

```
void UE::Geometry::TPointHashGrid3::UpdatePointUnsafe(const PointDataType & Value,const TVector<RealType> & OldPosition,const TVector<RealType> & NewPosition)
```

AST · строки 193–205

```
195 Объявляет — FVector3i old_idx = Indexer.ToGrid(OldPosition);
196 Объявляет — FVector3i new_idx = Indexer.ToGrid(NewPosition);
197 Если (old_idx == new_idx)
199   Завершает вызов без значения
201 Объявляет — bool bWasAtOldPos = Hash.RemoveSingle(old_idx, Value) > 0;
202 Вызывает check(bWasAtOldPos)
203 Вызывает Hash.Add(new_idx, Value)
204 Завершает вызов без значения
```

<a id="sym-1438278"></a>

## UE::Geometry::TPointHashGrid3::FindNearestInRadius

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 216 · function

```
TPair<PointDataType,RealType> UE::Geometry::TPointHashGrid3::FindNearestInRadius(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc,TFunctionRef<bool (const PointDataType &)> IgnoreFunc) const
```

AST · строки 216–222

```
221 Возвращает FindInRadiusHelper<false>(QueryPoint, Radius, DistanceSqFunc, IgnoreFunc)
```

<a id="sym-1438279"></a>

## UE::Geometry::TPointHashGrid3::FindNearestInRadius

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 224 · function

```
TPair<PointDataType,RealType> UE::Geometry::TPointHashGrid3::FindNearestInRadius(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc) const
```

AST · строки 224–229

```
228 Возвращает FindInRadiusHelper<false>(QueryPoint, Radius, DistanceSqFunc, [](const PointDataType& data) { return false; })
```

<a id="sym-1438280"></a>

## UE::Geometry::TPointHashGrid3::FindNearestInRadius::__anon45d241840102

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 228 · function

```
UE::Geometry::TPointHashGrid3::FindNearestInRadius::__anon45d241840102(const PointDataType& data)
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — []
228 Возвращает false
```

<a id="sym-1438281"></a>

## UE::Geometry::TPointHashGrid3::FindAnyInRadius

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 240 · function

```
TPair<PointDataType,RealType> UE::Geometry::TPointHashGrid3::FindAnyInRadius(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc,TFunctionRef<bool (const PointDataType &)> IgnoreFunc) const
```

AST · строки 240–246

```
245 Возвращает FindInRadiusHelper<true>(QueryPoint, Radius, DistanceSqFunc, IgnoreFunc)
```

<a id="sym-1438282"></a>

## UE::Geometry::TPointHashGrid3::FindAnyInRadius

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 248 · function

```
TPair<PointDataType,RealType> UE::Geometry::TPointHashGrid3::FindAnyInRadius(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc) const
```

AST · строки 248–253

```
252 Возвращает FindInRadiusHelper<true>(QueryPoint, Radius, DistanceSqFunc, [](const PointDataType& data) { return false; })
```

<a id="sym-1438283"></a>

## UE::Geometry::TPointHashGrid3::FindAnyInRadius::__anon45d241840202

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 252 · function

```
UE::Geometry::TPointHashGrid3::FindAnyInRadius::__anon45d241840202(const PointDataType& data)
```

Лямбда AST · строки 252–252

```
252 Захват лямбды — []
252 Возвращает false
```

<a id="sym-1438284"></a>

## UE::Geometry::TPointHashGrid3::__anon45d241840302

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 270 · function

```
UE::Geometry::TPointHashGrid3::__anon45d241840302(const PointDataType& data)
```

Лямбда AST · строки 270–270

```
270 Захват лямбды — []
270 Возвращает false
```

<a id="sym-1438285"></a>

## UE::Geometry::TPointHashGrid3::FindPointsInBall

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 266 · function

```
int UE::Geometry::TPointHashGrid3::FindPointsInBall(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc,TArray<PointDataType> & ResultsOut,TFunctionRef<bool (const PointDataType &)> IgnoreFunc=[](const PointDataType & data){}) const
```

AST · строки 266–308

```
272 Если (!Hash.Num())
274   Возвращает 0
276 Объявляет — int32 InitialNum = ResultsOut.Num();
278 Объявляет — FVector3i min_idx = Indexer.ToGrid(QueryPoint - Radius * TVector<RealType>::One());
279 Объявляет — FVector3i max_idx = Indexer.ToGrid(QueryPoint + Radius * TVector<RealType>::One());
281 Объявляет — RealType RadiusSquared = Radius * Radius;
283 Цикл — for (int zi = min_idx.Z; zi <= max_idx.Z; zi++)
285   Цикл — for (int yi = min_idx.Y; yi <= max_idx.Y; yi++)
287     Цикл — for (int xi = min_idx.X; xi <= max_idx.X; xi++)
289       Объявляет — FVector3i idx(xi, yi, zi);
290       Цикл — for (typename TMultiMap<FVector3i, PointDataType>::TConstKeyIterator It = Hash.CreateConstKeyIterator(idx); It; ++It)
292         Объявляет — const PointDataType& Value = It.Value();
293         Если (IgnoreFunc(Value))
295           Переходит к следующей итерации — continue;
297         Объявляет — RealType distsq = DistanceSqFunc(Value);
298         Если (distsq < RadiusSquared)
300           Вызывает ResultsOut.Add(Value)
307 Возвращает ResultsOut.Num() - InitialNum
```

<a id="sym-1438286"></a>

## UE::Geometry::TPointHashGrid3::__anon45d241840402

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 323 · function

```
UE::Geometry::TPointHashGrid3::__anon45d241840402(const PointDataType& data)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — []
323 Возвращает false
```

<a id="sym-1438287"></a>

## UE::Geometry::TPointHashGrid3::EnumeratePointsInBall

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 319 · function

```
void UE::Geometry::TPointHashGrid3::EnumeratePointsInBall(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc,TFunctionRef<bool (PointDataType,double)> ProcessPointFunc,TFunctionRef<bool (const PointDataType &)> IgnoreFunc=[](const PointDataType & data){}) const
```

AST · строки 319–361

```
325 Если (!Hash.Num())
327   Завершает вызов без значения
330 Объявляет — FVector3i min_idx = Indexer.ToGrid(QueryPoint - Radius * TVector<RealType>::One());
331 Объявляет — FVector3i max_idx = Indexer.ToGrid(QueryPoint + Radius * TVector<RealType>::One());
333 Объявляет — RealType RadiusSquared = Radius * Radius;
335 Цикл — for (int zi = min_idx.Z; zi <= max_idx.Z; zi++)
337   Цикл — for (int yi = min_idx.Y; yi <= max_idx.Y; yi++)
339     Цикл — for (int xi = min_idx.X; xi <= max_idx.X; xi++)
341       Объявляет — FVector3i idx(xi, yi, zi);
342       Цикл — for (typename TMultiMap<FVector3i, PointDataType>::TConstKeyIterator It = Hash.CreateConstKeyIterator(idx); It; ++It)
344         Объявляет — const PointDataType& Value = It.Value();
345         Если (IgnoreFunc(Value))
347           Переходит к следующей итерации — continue;
349         Объявляет — RealType DistSq = DistanceSqFunc(Value);
350         Если (DistSq <= RadiusSquared)
352           Если (!ProcessPointFunc(Value, DistSq))
354             Завершает вызов без значения
```

<a id="sym-1438288"></a>

## UE::Geometry::TPointHashGrid3::FindInRadiusHelper

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 365 · function

```
TPair<PointDataType,RealType> UE::Geometry::TPointHashGrid3::FindInRadiusHelper(const TVector<RealType> & QueryPoint,RealType Radius,TFunctionRef<RealType (const PointDataType &)> DistanceSqFunc,TFunctionRef<bool (const PointDataType &)> IgnoreFunc) const
```

AST · строки 365–431

```
370 Если (!Hash.Num())
372   Возвращает TPair<PointDataType, RealType>(GetInvalidValue(), TNumericLimits<RealType>::Max())
375 Объявляет — RealType MinDistSq = Radius * Radius;
376 Объявляет — PointDataType Nearest = GetInvalidValue();
378 Объявляет — auto SearchCell = [this, &Nearest, &MinDistSq, &DistanceSqFunc, &IgnoreFunc](FVector3i CellIdx) { bool bFound = false; for (typename TMultiMap<FVector3i, PointDataType>::TConstKeyIterator It = Hash.CreateConstKeyIterator(CellIdx); It; ++It) { const PointDataType& Value = It.Value(); if (IgnoreFunc(Value)) { continue; } RealType DistSq = DistanceSqFunc(Value); if (DistSq < MinDistSq) { Nearest = Value; MinDistSq = DistSq; if (bEarlyOut) { return true; } bFound = true; } } return bFound; };
402 Объявляет — FVector3i CenterIdx = Indexer.ToGrid(QueryPoint);
403 Объявляет — RealType SearchRadius = Radius;
405 Если (SearchCell(CenterIdx))
407   Если (bEarlyOut)
409     Возвращает TPair<PointDataType, RealType>(Nearest, MinDistSq)
411   Записывает в SearchRadius значение FMath::Sqrt(MinDistSq)
414 Вызывает Indexer.IterateAcrossBounds( QueryPoint - SearchRadius * TVector<RealType>::One(), QueryPoint + SearchRadius * TVector<RealType>::One(), [&CenterIdx, &SearchCell](const FVector3i& Idx) { if (Idx == CenterIdx) { return true; // continue } bool bFound = SearchCell(Idx); return !(bEarlyOut && bFound); })
426 Если (Nearest == GetInvalidValue())
428   Записывает в MinDistSq значение TNumericLimits<RealType>::Max()
430 Возвращает TPair<PointDataType, RealType>(Nearest, MinDistSq)
```

<a id="sym-1438289"></a>

## UE::Geometry::TPointHashGrid3::FindInRadiusHelper::__anon45d241840502

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 379 · function

```
UE::Geometry::TPointHashGrid3::FindInRadiusHelper::__anon45d241840502(FVector3i CellIdx)
```

Лямбда AST · строки 379–400

```
378 Захват лямбды — [this, &Nearest, &MinDistSq, &DistanceSqFunc, &IgnoreFunc]
380 Объявляет — bool bFound = false;
381 Цикл — for (typename TMultiMap<FVector3i, PointDataType>::TConstKeyIterator It = Hash.CreateConstKeyIterator(CellIdx); It; ++It)
383   Объявляет — const PointDataType& Value = It.Value();
384   Если (IgnoreFunc(Value))
386     Переходит к следующей итерации — continue;
388   Объявляет — RealType DistSq = DistanceSqFunc(Value);
389   Если (DistSq < MinDistSq)
391     Записывает в Nearest значение Value
392     Записывает в MinDistSq значение DistSq
393     Если (bEarlyOut)
394       Возвращает true
396     Записывает в bFound значение true
399 Возвращает bFound
```

<a id="sym-1438290"></a>

## UE::Geometry::TPointHashGrid3::FindInRadiusHelper::__anon45d241840602

Source/Runtime/GeometryCore/Public/Spatial/PointHashGrid3.h, строка 417 · function

```
UE::Geometry::TPointHashGrid3::FindInRadiusHelper::__anon45d241840602(const FVector3i& Idx)
```

Лямбда AST · строки 417–424

```
416 Захват лямбды — [&CenterIdx, &SearchCell]
418 Если (Idx == CenterIdx)
420   Возвращает true
422 Объявляет — bool bFound = SearchCell(Idx);
423 Возвращает !(bEarlyOut && bFound)
```

<a id="sym-1438291"></a>

## UE::Geometry::FPointSetHashtable::FPointSetHashtable

Source/Runtime/GeometryCore/Public/Spatial/PointSetHashTable.h, строка 49 · function

```
UE::Geometry::FPointSetHashtable::FPointSetHashtable(FPointSetAdapterd * PointSetIn)
```

Выполняет присваивание Points из PointSetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в Points значение PointSetIn
```

<a id="sym-1438292"></a>

## UE::Geometry::FPointSetHashtable::Build

Source/Runtime/GeometryCore/Public/Spatial/PointSetHashTable.h, строка 59 · prototype

```
void UE::Geometry::FPointSetHashtable::Build(double CellSize,const FVector3d & Origin)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433900)

Комментарий исходника

```
Construct the spatial data structure for the current point set
@param CellSize the size of the cells/voxels in the grid.
@param Origin World origin of the grid (not strictly necessary since grid is sparse, can set to origin for example)
```

<a id="sym-1438293"></a>

## UE::Geometry::FPointSetHashtable::FindPointsInBall

Source/Runtime/GeometryCore/Public/Spatial/PointSetHashTable.h, строка 70 · prototype

```
bool UE::Geometry::FPointSetHashtable::FindPointsInBall(const FVector3d & QueryPt,double QueryRadius,TArray<int> & ResultOut)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433901)

Комментарий исходника

```
Find all points within given query distance from query point.
Note that in current implementation the distance must be less than the CellSize used in construction,
ie at most the directly adjacent neighbours next to the cell containing QueryPt can be searched
@param QueryPt center of search sphere/ball
@param QueryRadius radius of search sphere/ball. Points within this distance of QueryPt are returned.
@param ResultOut indices of discovered points are stored in this list
@return true on success
```

<a id="sym-1438294"></a>

## UE::Geometry::FPriorityOrderPoints::FPriorityOrderPoints

Source/Runtime/GeometryCore/Public/Spatial/PriorityOrderPoints.h, строка 41 · function

```
UE::Geometry::FPriorityOrderPoints::FPriorityOrderPoints(int32 SpatialLevels=10)
```

AST · строки 41–43

```
41 Инициализирует — : SpatialLevels(SpatialLevels)
42 Пустое тело функции.
```

<a id="sym-1438295"></a>

## UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced

Source/Runtime/GeometryCore/Public/Spatial/PriorityOrderPoints.h, строка 53 · prototype

```
void UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced(TArrayView<const FVector3d> Points,TArrayView<const float> ImportanceWeights,int32 EarlyStop=-1,int32 OffsetResFactor=4)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433910)

Комментарий исходника

```
Compute an ordering for the input points that attempts to keep points 'well spaced' / un-clumped

@param Points				Points to re-order
@param ImportanceWeights		Points with a higher ImportanceWeight in their local region of space will appear earlier in the ordering
@param EarlyStop				If >= 0, stop re-ordering once we've sorted this many points; beyond this the ordering will be arbitrary
@param OffsetResFactor		Factor that controls how closely the points are allowed to space, with higher values -> more clumping allowed
```

<a id="sym-1438296"></a>

## UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced

Source/Runtime/GeometryCore/Public/Spatial/PriorityOrderPoints.h, строка 54 · prototype

```
void UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced(TArrayView<const FVector3f> Points,TArrayView<const float> ImportanceWeights,int32 EarlyStop=-1,int32 OffsetResFactor=4)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433911)

<a id="sym-1438297"></a>

## UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced

Source/Runtime/GeometryCore/Public/Spatial/PriorityOrderPoints.h, строка 65 · prototype

```
void UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced(TArrayView<const FVector3d> Points,TArrayView<const float> ImportanceWeights,TArrayView<const float> SecondImportanceWeights,int32 EarlyStop=-1,int32 OffsetResFactor=4)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433912)

Комментарий исходника

```
Compute an ordering for the input points that attempts to keep points 'well spaced' / un-clumped

@param Points					Points to re-order
@param ImportanceWeights			Points with a higher ImportanceWeight in their local region of space will appear earlier in the ordering
@param SecondImportanceWeights	A second set of importance weights; we may pick an additional point from each local region to also sample points by this metric
@param EarlyStop					If >= 0, stop re-ordering once we've sorted this many points; beyond this the ordering will be arbitrary
@param OffsetResFactor			Factor that controls how closely the points are allowed to space, with higher values -> more clumping allowed
```

<a id="sym-1438298"></a>

## UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced

Source/Runtime/GeometryCore/Public/Spatial/PriorityOrderPoints.h, строка 66 · prototype

```
void UE::Geometry::FPriorityOrderPoints::ComputeUniformSpaced(TArrayView<const FVector3f> Points,TArrayView<const float> ImportanceWeights,TArrayView<const float> SecondImportanceWeights,int32 EarlyStop=-1,int32 OffsetResFactor=4)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433913)

<a id="sym-1438299"></a>

## UE::Geometry::FPriorityOrderPoints::ComputeDescendingImportance

Source/Runtime/GeometryCore/Public/Spatial/PriorityOrderPoints.h, строка 73 · prototype

```
void UE::Geometry::FPriorityOrderPoints::ComputeDescendingImportance(TArrayView<const float> ImportanceWeights)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433914)

Комментарий исходника

```
Compute an ordering that only sorts by descending ImportanceWeights, and does not attempt to spatially distribute the points

@param ImportanceWeights		Points with a higher ImportanceWeight will appear earlier in the ordering
```

<a id="sym-1438300"></a>

## UE::Geometry::TSampledScalarField2::TSampledScalarField2

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 39 · function

```
UE::Geometry::TSampledScalarField2::TSampledScalarField2()
```

AST · строки 39–44

```
41 Вызывает GridValues.Resize(2, 2)
42 Записывает в GridOrigin значение TVector2<RealType>::Zero()
43 Записывает в CellDimensions значение TVector2<RealType>::One()
```

<a id="sym-1438301"></a>

## UE::Geometry::TSampledScalarField2::CopyConfiguration

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 46 · function

```
void UE::Geometry::TSampledScalarField2::CopyConfiguration(const TSampledScalarField2<RealType,ValueType> & OtherField)
```

AST · строки 46–51

```
48 Вызывает GridValues.Resize(OtherField.GridValues.Width(), OtherField.GridValues.Height())
49 Записывает в GridOrigin значение OtherField.GridOrigin
50 Записывает в CellDimensions значение OtherField.CellDimensions
```

<a id="sym-1438302"></a>

## UE::Geometry::TSampledScalarField2::Resize

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 56 · function

```
void UE::Geometry::TSampledScalarField2::Resize(int64 Width,int64 Height,const ValueType & InitValue)
```

AST · строки 56–60

```
58 Вызывает GridValues.Resize(Width, Height)
59 Вызывает GridValues.Assign(InitValue)
```

<a id="sym-1438303"></a>

## UE::Geometry::TSampledScalarField2::Width

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 62 · function

```
int32 UE::Geometry::TSampledScalarField2::Width() const
```

AST · строки 62–65

```
64 Возвращает (int32)GridValues.Width()
```

<a id="sym-1438304"></a>

## UE::Geometry::TSampledScalarField2::Height

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 67 · function

```
int32 UE::Geometry::TSampledScalarField2::Height() const
```

AST · строки 67–70

```
69 Возвращает (int32)GridValues.Height()
```

<a id="sym-1438305"></a>

## UE::Geometry::TSampledScalarField2::Num

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 72 · function

```
int64 UE::Geometry::TSampledScalarField2::Num() const
```

Возвращает результат GridValues.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает GridValues.Num()
```

<a id="sym-1438306"></a>

## UE::Geometry::TSampledScalarField2::SetPosition

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 80 · function

```
void UE::Geometry::TSampledScalarField2::SetPosition(const TVector2<RealType> & Origin)
```

Выполняет присваивание GridOrigin из Origin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в GridOrigin значение Origin
```

<a id="sym-1438307"></a>

## UE::Geometry::TSampledScalarField2::SetCellSize

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 88 · function

```
void UE::Geometry::TSampledScalarField2::SetCellSize(RealType CellSize)
```

AST · строки 88–91

```
90 Записывает в CellDimensions.X значение CellDimensions.Y = CellSize
```

<a id="sym-1438308"></a>

## UE::Geometry::TSampledScalarField2::BilinearSampleClamped

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 98 · function

```
ValueType UE::Geometry::TSampledScalarField2::BilinearSampleClamped(const TVector2<RealType> & Position) const
```

AST · строки 98–135

```
101 Объявляет — TVector2<RealType> GridPoint( ((Position.X - GridOrigin.X) / CellDimensions.X), ((Position.Y - GridOrigin.Y) / CellDimensions.Y));
106 Объявляет — int64 x0 = (int64)GridPoint.X;
107 Объявляет — int64 x1 = x0 + 1;
108 Объявляет — int64 y0 = (int64)GridPoint.Y;
109 Объявляет — int64 y1 = y0 + 1;
112 Объявляет — int64 Width = GridValues.Width(), Height = GridValues.Height();
113 Записывает в x0 значение FMath::Clamp(x0, (int64)0, Width - 1)
114 Записывает в x1 значение FMath::Clamp(x1, (int64)0, Width - 1)
115 Записывает в y0 значение FMath::Clamp(y0, (int64)0, Height - 1)
116 Записывает в y1 значение FMath::Clamp(y1, (int64)0, Height - 1)
119 Объявляет — RealType fAx = FMath::Clamp(GridPoint.X - (RealType)x0, (RealType)0, (RealType)1);
120 Объявляет — RealType fAy = FMath::Clamp(GridPoint.Y - (RealType)y0, (RealType)0, (RealType)1);
121 Объявляет — RealType OneMinusfAx = (RealType)1 - fAx;
122 Объявляет — RealType OneMinusfAy = (RealType)1 - fAy;
125 Объявляет — const ValueType& fV00 = GridValues[y0*Width + x0];
126 Объявляет — const ValueType& fV10 = GridValues[y0*Width + x1];
127 Объявляет — const ValueType& fV01 = GridValues[y1*Width + x0];
128 Объявляет — const ValueType& fV11 = GridValues[y1*Width + x1];
130 Возвращает (OneMinusfAx * OneMinusfAy) * fV00 + (OneMinusfAx * fAy) * fV01 + (fAx * OneMinusfAy) * fV10 + (fAx * fAy) * fV11
```

<a id="sym-1438309"></a>

## UE::Geometry::TSampledScalarField2::BilinearSampleGradientClamped

Source/Runtime/GeometryCore/Public/Spatial/SampledScalarField2.h, строка 145 · function

```
void UE::Geometry::TSampledScalarField2::BilinearSampleGradientClamped(const TVector2<RealType> & Position,ValueType & GradXOut,ValueType & GradYOut) const
```

AST · строки 145–188

```
148 Объявляет — TVector2<RealType> GridPoint( ((Position.X - GridOrigin.X) / CellDimensions.X), ((Position.Y - GridOrigin.Y) / CellDimensions.Y));
153 Объявляет — int64 x0 = (int64)GridPoint.X;
154 Объявляет — int64 x1 = x0 + 1;
155 Объявляет — int64 y0 = (int64)GridPoint.Y;
156 Объявляет — int64 y1 = y0 + 1;
159 Объявляет — int64 Width = GridValues.Width(), Height = GridValues.Height();
160 Записывает в x0 значение FMath::Clamp(x0, (int64)0, Width - 1)
161 Записывает в x1 значение FMath::Clamp(x1, (int64)0, Width - 1)
162 Записывает в y0 значение FMath::Clamp(y0, (int64)0, Height - 1)
163 Записывает в y1 значение FMath::Clamp(y1, (int64)0, Height - 1)
166 Объявляет — RealType fAx = FMath::Clamp(GridPoint.X - (RealType)x0, (RealType)0, (RealType)1);
167 Объявляет — RealType fAy = FMath::Clamp(GridPoint.Y - (RealType)y0, (RealType)0, (RealType)1);
168 Объявляет — RealType OneMinusfAx = (RealType)1 - fAx;
169 Объявляет — RealType OneMinusfAy = (RealType)1 - fAy;
172 Объявляет — const ValueType& fV00 = GridValues[y0 * Width + x0];
173 Объявляет — const ValueType& fV10 = GridValues[y0 * Width + x1];
174 Объявляет — const ValueType& fV01 = GridValues[y1 * Width + x0];
175 Объявляет — const ValueType& fV11 = GridValues[y1 * Width + x1];
177 Записывает в GradXOut значение -fV00 * (OneMinusfAy) + -fV01 * (fAy) + fV10 * (OneMinusfAy) + fV11 * (fAy)
183 Записывает в GradYOut значение -fV00 * (OneMinusfAx) + fV01 * (OneMinusfAx) + -fV10 * (fAx) + fV11 * (fAx)
```

<a id="sym-1438310"></a>

## UE::Geometry::FSegmentTree3::Build

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 57 · function

```
void UE::Geometry::FSegmentTree3::Build(SegmentIDEnumerable Enumerable,GetSegmentFunc GetSegmentForID,int32 NumSegmentsHint=0)
```

AST · строки 57–80

```
59 Вызывает SegmentList.Reserve(NumSegmentsHint)
61 Перебор — for (int32 SegmentID : Enumerable)
63   Объявляет — FSegment3d Segment = GetSegmentForID(SegmentID);
64   Вызывает SegmentList.Add( FSegment{SegmentID, Segment} )
70 Объявляет — TArray<int> SegmentIndices;
71 Вызывает SegmentIndices.Reserve(SegmentList.Num())
72 Объявляет — TArray<FVector3d> Centers;
73 Вызывает Centers.Reserve(SegmentList.Num())
74 Цикл — for (int32 k = 0; k < SegmentList.Num(); ++k )
76   Вызывает SegmentIndices.Add(k)
77   Вызывает Centers.Add( SegmentList[k].Segment.Center )
79 Вызывает BuildTopDown(SegmentIndices, Centers, SegmentList.Num())
```

<a id="sym-1438311"></a>

## UE::Geometry::FSegmentTree3::Build

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 82 · function

```
void UE::Geometry::FSegmentTree3::Build(const TArray<FSegment3d> & Segments)
```

AST · строки 82–104

```
84 Вызывает SegmentList.SetNumUninitialized(Segments.Num())
85 Цикл — for (int32 SegmentID = 0; SegmentID < Segments.Num(); ++SegmentID)
87   Записывает в SegmentList[SegmentID].ID значение SegmentID
88   Записывает в SegmentList[SegmentID].Segment значение Segments[SegmentID]
94 Объявляет — TArray<int> SegmentIndices;
95 Вызывает SegmentIndices.Reserve(SegmentList.Num())
96 Объявляет — TArray<FVector3d> Centers;
97 Вызывает Centers.Reserve(SegmentList.Num())
98 Цикл — for (int32 k = 0; k < SegmentList.Num(); ++k)
100   Вызывает SegmentIndices.Add(k)
101   Вызывает Centers.Add(SegmentList[k].Segment.Center)
103 Вызывает BuildTopDown(SegmentIndices, Centers, SegmentList.Num())
```

<a id="sym-1438312"></a>

## UE::Geometry::FSegmentTree3::FindNearestSegment

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 109 · function

```
bool UE::Geometry::FSegmentTree3::FindNearestSegment(const FVector3d & P,FSegment & NearestSegmentOut,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

AST · строки 109–124

```
114 Объявляет — double NearestDistSqr = (Options.MaxDistance < TNumericLimits<double>::Max()) ? Options.MaxDistance * Options.MaxDistance : TNumericLimits<double>::Max();
116 Объявляет — int NearestSegmentIdx = IndexConstants::InvalidID;
117 Вызывает FindNearestSegmentInternal(RootBoxIndex, P, NearestDistSqr, NearestSegmentIdx, Options)
118 Если (NearestSegmentIdx != IndexConstants::InvalidID)
120   Записывает в NearestSegmentOut значение SegmentList[NearestSegmentIdx]
121   Возвращает true
123 Возвращает false
```

<a id="sym-1438313"></a>

## UE::Geometry::FSegmentTree3::FindNearestVisibleSegmentHitByRay

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 152 · function

```
bool UE::Geometry::FSegmentTree3::FindNearestVisibleSegmentHitByRay(const FRay3d & Ray,TFunctionRef<bool (int32,const FVector3d &,const FVector3d &)> WithinToleranceCheck,FSegment & NearestHitSegmentOut,FRayNearestSegmentInfo & NearestInfo,const IMeshSpatial::FQueryOptions & Options=IMeshSpatial::FQueryOptions ()) const
```

AST · строки 152–176

```
162 Записывает в NearestInfo значение FRayNearestSegmentInfo()
163 Записывает в NearestInfo.RayParam значение (Options.MaxDistance < TNumericLimits<float>::Max()) ? Options.MaxDistance : TNumericLimits<float>::Max()
164 Записывает в NearestInfo.SegmentParam значение 0.5
165 Записывает в NearestInfo.SegmentDist значение TNumericLimits<double>::Max()
166 Записывает в NearestInfo.Metric значение TNumericLimits<double>::Max()
168 Объявляет — int NearestHitSegmentIdx = IndexConstants::InvalidID;
169 Вызывает FindNearestVisibleSegmentHitByRayInternal(RootBoxIndex, Ray, WithinToleranceCheck, NearestHitSegmentIdx, NearestInfo, Options)
170 Если (NearestHitSegmentIdx != IndexConstants::InvalidID)
172   Записывает в NearestHitSegmentOut значение SegmentList[NearestHitSegmentIdx]
173   Возвращает true
175 Возвращает false
```

<a id="sym-1438314"></a>

## UE::Geometry::FSegmentTree3::MakeDefaultSplitAxisFunc

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 185 · function

```
GetSplitAxisFunc UE::Geometry::FSegmentTree3::MakeDefaultSplitAxisFunc()
```

AST · строки 185–191

```
187 Возвращает [](int Depth, const FAxisAlignedBox3d&) { return Depth % 3; }
```

<a id="sym-1438315"></a>

## UE::Geometry::FSegmentTree3::MakeDefaultSplitAxisFunc::__anon1aae94130102

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 188 · function

```
UE::Geometry::FSegmentTree3::MakeDefaultSplitAxisFunc::__anon1aae94130102(int Depth, const FAxisAlignedBox3d&)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — []
189 Возвращает Depth % 3
```

<a id="sym-1438316"></a>

## UE::Geometry::FSegmentTree3::FBoxesSet::FBoxesSet

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 236 · function

```
UE::Geometry::FSegmentTree3::FBoxesSet::FBoxesSet()
```

AST · строки 236–240

```
238 Записывает в IBoxCur значение 0
239 Записывает в IIndicesCur значение 0
```

<a id="sym-1438317"></a>

## UE::Geometry::FSegmentTree3::BuildTopDown

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 243 · function

```
void UE::Geometry::FSegmentTree3::BuildTopDown(TArray<int> & SegmentIndices,TArray<FVector3d> & SegmentCenters,int32 NumSegments)
```

AST · строки 243–302

```
245 Объявляет — FBoxesSet Tris;
246 Объявляет — FBoxesSet Nodes;
247 Объявляет — FAxisAlignedBox3d RootBox;
248 Объявляет — int SplitsRootNode = SplitSegmentSetMidpoints(SegmentIndices, SegmentCenters, 0, NumSegments, 0, TopDownLeafMaxSegmentCount, Tris, Nodes, RootBox);
251 Записывает в SegmentsEnd значение Tris.IIndicesCur
252 Объявляет — int IndexShift = SegmentsEnd;
253 Объявляет — int BoxShift = Tris.IBoxCur;
256 Объявляет — TDynamicVector<FTreeBox>& UseBoxes = Tris.Boxes;
257 Цикл — for (int32 i = 0; i < Nodes.IBoxCur; ++i)
259   Объявляет — FVector3d NodeBoxCenter = Nodes.Boxes[i].Center;
260   Объявляет — FVector3d NodeBoxExtents = Nodes.Boxes[i].Extents;
261   Объявляет — int NodeBoxIndex = Nodes.Boxes[i].BoxToIndex;
264   Вызывает UseBoxes.InsertAt( FTreeBox{ IndexShift + NodeBoxIndex, NodeBoxCenter, NodeBoxExtents }, BoxShift + i)
269 Объявляет — int32 NumBoxes = UseBoxes.Num();
270 Вызывает TreeBoxes.SetNum(NumBoxes)
271 Цикл — for (int32 k = 0; k < NumBoxes; ++k)
273   Записывает в TreeBoxes[k] значение UseBoxes[k]
277 Объявляет — TDynamicVector<int>& UseIndexList = Tris.IndexList;
278 Цикл — for (int32 i = 0; i < Nodes.IIndicesCur; ++i)
280   Объявляет — int ChildBox = Nodes.IndexList[i];
281   Если (ChildBox < 0)
284     Записывает в ChildBox значение (-ChildBox) - 1
286   Иначе
288     Обновляет ChildBox операцией += с BoxShift
290   Записывает в ChildBox значение ChildBox + 1
291   Вызывает UseIndexList.InsertAt(ChildBox, IndexShift + i)
294 Объявляет — int32 NumIndices = UseIndexList.Num();
295 Вызывает IndexList.SetNum(NumIndices)
296 Цикл — for (int32 k = 0; k < NumIndices; ++k)
298   Записывает в IndexList[k] значение UseIndexList[k]
301 Записывает в RootBoxIndex значение SplitsRootNode + BoxShift
```

<a id="sym-1438318"></a>

## UE::Geometry::FSegmentTree3::SplitSegmentSetMidpoints

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 307 · function

```
int UE::Geometry::FSegmentTree3::SplitSegmentSetMidpoints(TArray<int> & SegmentIndices,TArray<FVector3d> & SegmentCenters,int StartIdx,int Count,int Depth,int MinSegmentCount,FBoxesSet & SegmentBoxes,FBoxesSet & Nodes,FAxisAlignedBox3d & Box)
```

AST · строки 307–401

```
313 Записывает в Box значение (SegmentIndices.Num() > 0) ? FAxisAlignedBox3d::Empty() : FAxisAlignedBox3d(FVector3d::Zero(), 0.0)
315 Объявляет — int BoxIndex = -1;
317 Если (Count <= MinSegmentCount)
320   Записывает в BoxIndex значение SegmentBoxes.IBoxCur++
321   Объявляет — int32 IndexCur = SegmentBoxes.IIndicesCur;
323   Вызывает SegmentBoxes.IndexList.InsertAt(Count, SegmentBoxes.IIndicesCur++)
324   Цикл — for (int i = 0; i < Count; ++i)
326     Объявляет — int32 SegmentIdx = SegmentIndices[StartIdx + i];
327     Вызывает SegmentBoxes.IndexList.InsertAt(SegmentIdx, SegmentBoxes.IIndicesCur++)
328     Объявляет — FAxisAlignedBox3d SegmentBounds = SegmentList[SegmentIdx].Segment.GetBounds();
329     Вызывает Box.Contain(SegmentBounds)
332   Вызывает SegmentBoxes.Boxes.InsertAt( FTreeBox{IndexCur, Box.Center(), Box.Extents()}, BoxIndex )
334   Возвращает -(BoxIndex + 1)
338 Объявляет — int SplitAxis = GetSplitAxis(Depth, Box);
339 Объявляет — FInterval1d Interval = FInterval1d::Empty();
340 Цикл — for (int i = 0; i < Count; ++i)
342   Вызывает Interval.Contain(SegmentCenters[StartIdx + i][SplitAxis])
344 Объявляет — double Midpoint = Interval.Center();
346 Объявляет — int Count0, Count1;
347 Если (Interval.Length() > FMathd::ZeroTolerance)
352   Объявляет — int Left = 0;
353   Объявляет — int Right = Count - 1;
354   Цикл с условием — while (Left < Right)
359     Цикл с условием — while (SegmentCenters[StartIdx + Left][SplitAxis] <= Midpoint)
361       Операция — Left++
363     Цикл с условием — while (SegmentCenters[StartIdx + Right][SplitAxis] > Midpoint)
365       Операция — Right--
367     Если (Left >= Right)
369       Выходит из ближайшего цикла или switch — break;
372     Вызывает Swap(SegmentCenters[StartIdx + Left], SegmentCenters[StartIdx + Right])
373     Вызывает Swap(SegmentIndices[StartIdx + Left], SegmentIndices[StartIdx + Right])
376   Записывает в Count0 значение Left
377   Записывает в Count1 значение Count - Count0
378   Вызывает checkSlow(Count0 >= 1 && Count1 >= 1)
380 Иначе
383   Записывает в Count0 значение Count / 2
384   Записывает в Count1 значение Count - Count0
388 Объявляет — FAxisAlignedBox3d Child1Box;
389 Объявляет — int Child0 = SplitSegmentSetMidpoints(SegmentIndices, SegmentCenters, StartIdx, Count0, Depth + 1, MinSegmentCount, SegmentBoxes, Nodes, Box);
390 Объявляет — int Child1 = SplitSegmentSetMidpoints(SegmentIndices, SegmentCenters, StartIdx + Count0, Count1, Depth + 1, MinSegmentCount, SegmentBoxes, Nodes, Child1Box);
391 Вызывает Box.Contain(Child1Box)
394 Записывает в BoxIndex значение Nodes.IBoxCur++
395 Вызывает Nodes.Boxes.InsertAt( FTreeBox{Nodes.IIndicesCur, Box.Center(), Box.Extents()}, BoxIndex)
397 Вызывает Nodes.IndexList.InsertAt(Child0, Nodes.IIndicesCur++)
398 Вызывает Nodes.IndexList.InsertAt(Child1, Nodes.IIndicesCur++)
400 Возвращает BoxIndex
```

<a id="sym-1438319"></a>

## UE::Geometry::FSegmentTree3::SetTolerance

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 409 · function

```
void UE::Geometry::FSegmentTree3::SetTolerance(double Tolerance)
```

Выполняет присваивание BoxEps из Tolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 409–412

```
411 Записывает в BoxEps значение Tolerance
```

<a id="sym-1438320"></a>

## UE::Geometry::FSegmentTree3::GetBoxDistanceSqr

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 418 · function

```
double UE::Geometry::FSegmentTree3::GetBoxDistanceSqr(int BoxIndex,const FVector3d & V) const
```

AST · строки 418–432

```
420 Объявляет — const FTreeBox& Box = TreeBoxes[BoxIndex];
428 Объявляет — double dx = FMath::Max(FMathd::Abs(V.X - Box.Center.X) - Box.Extents.X, 0.0);
429 Объявляет — double dy = FMath::Max(FMathd::Abs(V.Y - Box.Center.Y) - Box.Extents.Y, 0.0);
430 Объявляет — double dz = FMath::Max(FMathd::Abs(V.Z - Box.Center.Z) - Box.Extents.Z, 0.0);
431 Возвращает dx * dx + dy * dy + dz * dz
```

<a id="sym-1438321"></a>

## UE::Geometry::FSegmentTree3::GetRayBoxIntersectionParam

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 434 · function

```
double UE::Geometry::FSegmentTree3::GetRayBoxIntersectionParam(int BoxIndex,const FRay3d & Ray,double Radius=0) const
```

AST · строки 434–449

```
436 Объявляет — const FTreeBox& TreeBox = TreeBoxes[BoxIndex];
437 Объявляет — FVector3d Extents = TreeBox.Extents + (Radius + BoxEps);
438 Объявляет — FAxisAlignedBox3d Box(TreeBox.Center - Extents, TreeBox.Center + Extents);
440 Объявляет — double RayParameter = TNumericLimits<double>::Max();
441 Если (FIntrRay3AxisAlignedBox3d::FindIntersection(Ray, Box, RayParameter))
443   Возвращает RayParameter
445 Иначе
447   Возвращает TNumericLimits<double>::Max()
```

<a id="sym-1438322"></a>

## UE::Geometry::FSegmentTree3::FindNearestSegmentInternal

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 454 · function

```
void UE::Geometry::FSegmentTree3::FindNearestSegmentInternal(int BoxIndex,const FVector3d & P,double & NearestDistSqr,int & NearSegmentIdx,const IMeshSpatial::FQueryOptions & Options) const
```

AST · строки 454–524

```
456 Объявляет — const FTreeBox& TreeBox = TreeBoxes[BoxIndex];
457 Если (TreeBox.BoxToIndex < SegmentsEnd)
460   Объявляет — int NumSegments = IndexList[TreeBox.BoxToIndex];
461   Цикл — for (int i = 1; i <= NumSegments; ++i)
463     Объявляет — int SegmentIdx = IndexList[TreeBox.BoxToIndex + i];
465     Если (Options.TriangleFilterF != nullptr && Options.TriangleFilterF(SegmentIdx) == false)
467       Переходит к следующей итерации — continue;
470     Объявляет — double SegmentDistSqr = SegmentList[SegmentIdx].Segment.DistanceSquared(P);
471     Если (SegmentDistSqr < NearestDistSqr)
473       Записывает в NearestDistSqr значение SegmentDistSqr
474       Записывает в NearSegmentIdx значение SegmentIdx
478 Иначе
481   Объявляет — int iChild1 = IndexList[TreeBox.BoxToIndex];
482   Если (iChild1 < 0)
485     Записывает в iChild1 значение (-iChild1) - 1
486     Объявляет — double fChild1DistSqr = GetBoxDistanceSqr(iChild1, P);
487     Если (fChild1DistSqr <= NearestDistSqr)
489       Вызывает FindNearestSegmentInternal(iChild1, P, NearestDistSqr, NearSegmentIdx, Options)
492   Иначе
495     Записывает в iChild1 значение iChild1 - 1
496     Объявляет — int iChild2 = IndexList[TreeBox.BoxToIndex + 1] - 1;
498     Объявляет — double fChild1DistSqr = GetBoxDistanceSqr(iChild1, P);
499     Объявляет — double fChild2DistSqr = GetBoxDistanceSqr(iChild2, P);
500     Если (fChild1DistSqr < fChild2DistSqr)
502       Если (fChild1DistSqr < NearestDistSqr)
504         Вызывает FindNearestSegmentInternal(iChild1, P, NearestDistSqr, NearSegmentIdx, Options)
505         Если (fChild2DistSqr < NearestDistSqr)
507           Вызывает FindNearestSegmentInternal(iChild2, P, NearestDistSqr, NearSegmentIdx, Options)
511     Иначе
513       Если (fChild2DistSqr < NearestDistSqr)
515         Вызывает FindNearestSegmentInternal(iChild2, P, NearestDistSqr, NearSegmentIdx, Options)
516         Если (fChild1DistSqr < NearestDistSqr)
518           Вызывает FindNearestSegmentInternal(iChild1, P, NearestDistSqr, NearSegmentIdx, Options)
```

<a id="sym-1438323"></a>

## UE::Geometry::FSegmentTree3::FindNearestVisibleSegmentHitByRayInternal

Source/Runtime/GeometryCore/Public/Spatial/SegmentTree3.h, строка 534 · function

```
void UE::Geometry::FSegmentTree3::FindNearestVisibleSegmentHitByRayInternal(int BoxIndex,const FRay3d & Ray,TFunctionRef<bool (int32,const FVector3d &,const FVector3d &)> WithinToleranceCheck,int & NearSegmentIdx,FRayNearestSegmentInfo & NearestInfo,const IMeshSpatial::FQueryOptions & Options) const
```

AST · строки 534–617

```
540 Объявляет — const FTreeBox& TreeBox = TreeBoxes[BoxIndex];
541 Если (TreeBox.BoxToIndex < SegmentsEnd)
544   Объявляет — int NumSegments = IndexList[TreeBox.BoxToIndex];
545   Цикл — for (int i = 1; i <= NumSegments; ++i)
547     Объявляет — int SegmentIdx = IndexList[TreeBox.BoxToIndex + i];
549     Объявляет — const FSegment3d& Segment = SegmentList[SegmentIdx].Segment;
550     Объявляет — double SegRayParam;
550     Объявляет — double SegSegParam;
551     Объявляет — double SegDistSqr = FDistRay3Segment3d::SquaredDistance(Ray, Segment, SegRayParam, SegSegParam);
552     Объявляет — FVector3d RayPoint = Ray.PointAt(SegRayParam), SegPoint = Segment.PointAt(SegSegParam);
553     Если (WithinToleranceCheck( SegmentList[SegmentIdx].ID, RayPoint, SegPoint) )
556       Объявляет — double DistanceMetric = FMathd::Abs(VectorUtil::Area(Ray.Origin, SegPoint, RayPoint));
558       Если (DistanceMetric < NearestInfo.Metric)
560         Записывает в NearSegmentIdx значение SegmentIdx
561         Записывает в NearestInfo.RayParam значение SegRayParam
562         Записывает в NearestInfo.SegmentParam значение SegSegParam
563         Записывает в NearestInfo.SegmentDist значение FMathd::Sqrt(SegDistSqr)
564         Записывает в NearestInfo.Metric значение DistanceMetric
570 Иначе
573   Объявляет — double UseBoxRadius = FMathd::Min( 2*NearestInfo.SegmentDist, (double)TNumericLimits<float>::Max() );
587   Объявляет — int iChild1 = IndexList[TreeBox.BoxToIndex];
588   Если (iChild1 < 0)
591     Записывает в iChild1 значение (-iChild1) - 1
592     Объявляет — double fChild1T = GetRayBoxIntersectionParam(iChild1, Ray, UseBoxRadius);
593     Если (fChild1T < TNumericLimits<double>::Max())
595       Вызывает FindNearestVisibleSegmentHitByRayInternal(iChild1, Ray, WithinToleranceCheck, NearSegmentIdx, NearestInfo, Options)
598   Иначе
601     Записывает в iChild1 значение iChild1 - 1
602     Объявляет — int iChild2 = IndexList[TreeBox.BoxToIndex + 1] - 1;
604     Объявляет — double fChild1T = GetRayBoxIntersectionParam(iChild1, Ray, UseBoxRadius);
605     Если (fChild1T < TNumericLimits<double>::Max())
607       Вызывает FindNearestVisibleSegmentHitByRayInternal(iChild1, Ray, WithinToleranceCheck, NearSegmentIdx, NearestInfo, Options)
610     Объявляет — double fChild2T = GetRayBoxIntersectionParam(iChild2, Ray, UseBoxRadius);
611     Если (fChild2T < TNumericLimits<double>::Max())
613       Вызывает FindNearestVisibleSegmentHitByRayInternal(iChild2, Ray, WithinToleranceCheck, NearSegmentIdx, NearestInfo, Options)
```

<a id="sym-1438324"></a>

## UE::Geometry::FDynamicFlagArray::FDynamicFlagArray

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 48 · function

```
UE::Geometry::FDynamicFlagArray::FDynamicFlagArray()
```

AST · строки 48–52

```
50 Вызывает BitArray.Init(false, GrowChunkSize)
51 Записывает в MaxIndex значение BitArray.Num()
```

<a id="sym-1438325"></a>

## UE::Geometry::FDynamicFlagArray::Set

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 54 · function

```
void UE::Geometry::FDynamicFlagArray::Set(uint32 BitIndex,bool bValue)
```

AST · строки 54–68

```
56 Если (bValue && BitIndex >= MaxIndex)
58   Объявляет — int32 ToAdd = (BitIndex - MaxIndex + 1) | GrowChunkSize;
59   Вызывает BitArray.Add(false, ToAdd)
60   Записывает в MaxIndex значение BitArray.Num()
61   Записывает в BitArray[BitIndex] значение bValue
63 Иначе
63   Если (BitIndex < MaxIndex)
65     Записывает в BitArray[BitIndex] значение bValue
```

<a id="sym-1438326"></a>

## UE::Geometry::FDynamicFlagArray::Get

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 70 · function

```
bool UE::Geometry::FDynamicFlagArray::Get(uint32 BitIndex) const
```

AST · строки 70–73

```
72 Возвращает (BitIndex < MaxIndex) ? BitArray[BitIndex] : false
```

<a id="sym-1438327"></a>

## UE::Geometry::FSparseOctreeCell::FSparseOctreeCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 99 · function

```
UE::Geometry::FSparseOctreeCell::FSparseOctreeCell()
```

AST · строки 99–104

```
100 Инициализирует — : CellID(InvalidID), Level(0), Index(FVector3i::Zero())
102 Записывает в Children[0] значение Children[1] = Children[2] = Children[3] = InvalidID
103 Записывает в Children[4] значение Children[5] = Children[6] = Children[7] = InvalidID
```

<a id="sym-1438328"></a>

## UE::Geometry::FSparseOctreeCell::FSparseOctreeCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 106 · function

```
UE::Geometry::FSparseOctreeCell::FSparseOctreeCell(uint8 LevelIn,const FVector3i & IndexIn)
```

AST · строки 106–111

```
107 Инициализирует — : CellID(InvalidID), Level(LevelIn), Index(IndexIn)
109 Записывает в Children[0] значение Children[1] = Children[2] = Children[3] = InvalidID
110 Записывает в Children[4] значение Children[5] = Children[6] = Children[7] = InvalidID
```

<a id="sym-1438329"></a>

## UE::Geometry::FSparseOctreeCell::IsExistingCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 113 · function

```
bool UE::Geometry::FSparseOctreeCell::IsExistingCell() const
```

Результат определяет оператор != для левого операнда CellID и правого операнда InvalidID.

AST · строки 113–116

```
115 Возвращает CellID != InvalidID
```

<a id="sym-1438330"></a>

## UE::Geometry::FSparseOctreeCell::HasChild

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 118 · function

```
bool UE::Geometry::FSparseOctreeCell::HasChild(int ChildIndex) const
```

AST · строки 118–121

```
120 Возвращает Children[ChildIndex] != InvalidID
```

<a id="sym-1438331"></a>

## UE::Geometry::FSparseOctreeCell::GetChildCellID

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 123 · function

```
uint32 UE::Geometry::FSparseOctreeCell::GetChildCellID(int ChildIndex) const
```

Возвращает результат индексирования Children значением ChildIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 123–126

```
125 Возвращает Children[ChildIndex]
```

<a id="sym-1438332"></a>

## UE::Geometry::FSparseOctreeCell::MakeChildCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 128 · function

```
FSparseOctreeCell UE::Geometry::FSparseOctreeCell::MakeChildCell(int ChildIndex)
```

AST · строки 128–135

```
130 Объявляет — FVector3i IndexOffset( ((ChildIndex & 1) != 0) ? 1 : 0, ((ChildIndex & 2) != 0) ? 1 : 0, ((ChildIndex & 4) != 0) ? 1 : 0);
134 Возвращает FSparseOctreeCell(Level + 1, 2*Index + IndexOffset)
```

<a id="sym-1438333"></a>

## UE::Geometry::FSparseOctreeCell::SetChild

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 137 · function

```
void UE::Geometry::FSparseOctreeCell::SetChild(uint32 ChildIndex,const FSparseOctreeCell & ChildCell)
```

AST · строки 137–140

```
139 Записывает в Children[ChildIndex] значение ChildCell.CellID
```

<a id="sym-1438334"></a>

## UE::Geometry::FSparseDynamicOctree3::GetMaxTreeDepth

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 196 · function

```
int UE::Geometry::FSparseDynamicOctree3::GetMaxTreeDepth()
```

AST · строки 196–199

```
198 Возвращает MaxTreeDepth
```

<a id="sym-1438335"></a>

## UE::Geometry::FSparseDynamicOctree3::SetMaxTreeDepth

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 203 · function

```
void UE::Geometry::FSparseDynamicOctree3::SetMaxTreeDepth(int MaxTreeDepthIn)
```

AST · строки 203–211

```
205 Если (!ensure((uint32)MaxTreeDepthIn <= MaxSupportedTreeDepth))
207   Записывает в MaxTreeDepthIn значение (int32)MaxSupportedTreeDepth
210 Записывает в MaxTreeDepth значение MaxTreeDepthIn
```

<a id="sym-1438336"></a>

## UE::Geometry::FSparseDynamicOctree3::ContainsObject

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 226 · prototype

```
bool UE::Geometry::FSparseDynamicOctree3::ContainsObject(int32 ObjectID) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433915)

Комментарий исходника

```
Test if an object is stored in the tree
@param ObjectID ID of the object
@return true if ObjectID is stored in this octree
```

<a id="sym-1438337"></a>

## UE::Geometry::FSparseDynamicOctree3::InsertObject

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 234 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::InsertObject(int32 ObjectID,const FAxisAlignedBox3d & Bounds)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433916)

Комментарий исходника

```
Insert ObjectID into the Octree
@param ObjectID ID of the object to insert
@param Bounds bounding box of the object
```

<a id="sym-1438338"></a>

## UE::Geometry::FSparseDynamicOctree3::RemoveObject

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 241 · prototype

```
bool UE::Geometry::FSparseDynamicOctree3::RemoveObject(int32 ObjectID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433921)

Комментарий исходника

```
Remove an object from the octree
@param ObjectID ID of the object
@return true if the object was in the tree and removed
```

<a id="sym-1438339"></a>

## UE::Geometry::FSparseDynamicOctree3::ReinsertObject

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 249 · prototype

```
bool UE::Geometry::FSparseDynamicOctree3::ReinsertObject(int32 ObjectID,const FAxisAlignedBox3d & NewBounds,uint32 CellIDHint=InvalidCellID)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433923)

Комментарий исходника

```
Update the position of an object in the octree. This is more efficient than doing a remove+insert
@param ObjectID ID of the object
@param NewBounds new bounding box of the object
@return true if object was reinserted, false if the object was fine in it's existing cell
```

<a id="sym-1438340"></a>

## UE::Geometry::FSparseDynamicOctree3::CheckIfObjectNeedsReinsert

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 258 · prototype

```
bool UE::Geometry::FSparseDynamicOctree3::CheckIfObjectNeedsReinsert(int32 ObjectID,const FAxisAlignedBox3d & NewBounds,uint32 & CellIDOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433922)

Комментарий исходника

```
Check if the object needs to be reinserted, if it has NewBounds. 
@param ObjectID ID of the object
@param NewBounds new bounding box of the object
@param CellIDOut returned CellID of the object, if it is in the tree. This can be passed to ReinsertObject() to save some computation.
@return false if ObjectID is already in the tree, and NewBounds fits within the cell that currently contains ObjectID
```

<a id="sym-1438341"></a>

## UE::Geometry::FSparseDynamicOctree3::FindNearestHitObject

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 269 · prototype

```
int32 UE::Geometry::FSparseDynamicOctree3::FindNearestHitObject(const FRay3d & Ray,TFunctionRef<FAxisAlignedBox3d (int)> GetObjectBoundsFunc,TFunctionRef<double (int,const FRay3d &)> HitObjectDistFunc,double MaxDistance=TNumericLimits<double>::Max ()) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433925)

Комментарий исходника

```
Find nearest ray-hit point with objects in tree
@param Ray the ray 
@param GetObjectBoundsFunc function that returns bounding box of object identified by ObjectID
@param HitObjectDistFunc function that returns distance along ray to hit-point on object identified by ObjectID (or TNumericLimits<double>::Max() on miss)
@param MaxDistance maximum hit distance
@return ObjectID of hit object, or -1 on miss
```

<a id="sym-1438342"></a>

## UE::Geometry::FSparseDynamicOctree3::ContainmentQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 279 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::ContainmentQuery(const FVector3d & Point,TFunctionRef<void (int)> ObjectIDFunc) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433932)

Комментарий исходника

```
Process ObjectIDs from all the cells with bounding boxes that contain query point
@param Point query point
@param ObjectIDFunc this function is called for each ObjectID
```

<a id="sym-1438343"></a>

## UE::Geometry::FSparseDynamicOctree3::ContainmentQueryCancellable

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 288 · prototype

```
bool UE::Geometry::FSparseDynamicOctree3::ContainmentQueryCancellable(const FVector3d & Point,TFunctionRef<bool (int)> ObjectIDFunc) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433934)

Комментарий исходника

```
Process ObjectIDs from all the cells with bounding boxes that contain query point
@param Point query point
@param ObjectIDFunc this function is called for each ObjectID. Returns true to continue query and false to abort
@return true if query finished, false if it exited
```

<a id="sym-1438344"></a>

## UE::Geometry::FSparseDynamicOctree3::RangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 296 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::RangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<void (int)> ObjectIDFunc) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433936)

Комментарий исходника

```
Process ObjectIDs from all the cells with bounding boxes that intersect Bounds
@param Bounds query box
@param ObjectIDFunc this function is called for each ObjectID
```

<a id="sym-1438345"></a>

## UE::Geometry::FSparseDynamicOctree3::RangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 304 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::RangeQuery(const FAxisAlignedBox3d & Bounds,TArray<int> & ObjectIDsOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433938)

Комментарий исходника

```
Collect ObjectIDs from all the cells with bounding boxes that intersect Bounds
@param Bounds query box
@param ObjectIDsOut collected ObjectIDs are stored here
```

<a id="sym-1438346"></a>

## UE::Geometry::FSparseDynamicOctree3::ParallelRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 313 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::ParallelRangeQuery(const FAxisAlignedBox3d & Bounds,TArray<int> & ObjectIDsOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433940)

Комментарий исходника

```
Collect ObjectIDs from all the cells with bounding boxes that intersect Bounds.
Current implementation creates a separate TArray for each thread.
@param Bounds query box
@param ObjectIDsOut collected ObjectIDs are stored here
```

<a id="sym-1438347"></a>

## UE::Geometry::FSparseDynamicOctree3::ParallelRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 325 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::ParallelRangeQuery(const FAxisAlignedBox3d & RangeBoundsHint,TFunctionRef<bool (const FAxisAlignedBox3d & CellBounds)> BoundsOverlapFn,TArray<int32> & ObjectIDs) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433942)

Комментарий исходника

```
Collect ObjectIDs from all the leaf cells that have bounding boxes that pass BoundsOverlapFn
@param RangeBoundsHint A box to potentially limit the iteration range across cells. Note that
 this might be ignored if the allocation of cells is such that trying to check for cells in that
 range would take more time than just iterating over all allocated cells.
@param BoundsOverlapFn Must be thread-safe. Used to determine if the cell is part
 of the desired range.
@param ObjectIDsOut collected ObjectIDs are stored here
```

<a id="sym-1438348"></a>

## UE::Geometry::FSparseDynamicOctree3::ParallelOverlapAnyQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 338 · prototype

```
int UE::Geometry::FSparseDynamicOctree3::ParallelOverlapAnyQuery(const FAxisAlignedBox3d & ShapeBounds,TFunctionRef<bool (int32)> ObjectOverlapFn,TFunctionRef<bool (const FAxisAlignedBox3d &)> BoundsOverlapFn) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433945)

Комментарий исходника

```
Find any overlap between a caller-defined query and any object ID. Returns the first overlap it finds.
@param ShapeBounds Overall bounds of the custom query shape
@param ObjectOverlapFn Custom function that indicates if the given ObjectID overlaps the query shape
@param BoundsOverlapFn Optional custom function that indicates if the given bounding box overlaps the query shape, used to filter the octree search.
                       Note the bounds overlap with ShapeBounds will already be called before calling this; only provide this if a more accurate overlap can be quickly checked.
@return index of overlapping ObjectID or INDEX_NONE if no overlaps are found
```

<a id="sym-1438349"></a>

## UE::Geometry::FSparseDynamicOctree3::ParallelOverlapAnyQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 348 · function

```
int UE::Geometry::FSparseDynamicOctree3::ParallelOverlapAnyQuery(const FAxisAlignedBox3d & ShapeBounds,TFunctionRef<bool (int32)> ObjectOverlapFn) const
```

AST · строки 348–356

```
351 Возвращает ParallelOverlapAnyQuery(ShapeBounds, ObjectOverlapFn, // Note a bounds vs ShapeBounds test will always be performed automatically; // the optional bounds overlap fn here can just return true to indicate no additional filtering is performed [](const FAxisAlignedBox3d&) {return true;} )
```

<a id="sym-1438350"></a>

## UE::Geometry::FSparseDynamicOctree3::ParallelOverlapAnyQuery::__anon15e54da50102

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 354 · function

```
UE::Geometry::FSparseDynamicOctree3::ParallelOverlapAnyQuery::__anon15e54da50102(const FAxisAlignedBox3d&)
```

Лямбда AST · строки 354–354

```
354 Захват лямбды — []
354 Возвращает true
```

<a id="sym-1438351"></a>

## UE::Geometry::FSparseDynamicOctree3::CheckValidity

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 367 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::CheckValidity(TFunctionRef<bool (int)> IsValidObjectIDFunc,TFunctionRef<FAxisAlignedBox3d (int)> GetObjectBoundsFunc,EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check,bool bVerbose=false,bool bFailOnMissingObjects=false) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433954)

Комментарий исходника

```
Check that the octree is internally valid
@param IsValidObjectIDFunc function that returns true if given ObjectID is valid
@param GetObjectBoundSFunc function that returns bounding box of object identified by ObjectID
@param FailMode how should validity checks fail
@param bVerbose if true, print some debug info via UE_LOG
@param bFailOnMissingObjects if true, assume ObjectIDs are dense and that all ObjectIDs must be in the tree
```

<a id="sym-1438352"></a>

## UE::Geometry::FSparseDynamicOctree3::FStatistics::ToString

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 383 · prototype

```
FString UE::Geometry::FSparseDynamicOctree3::FStatistics::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1438353"></a>

## UE::Geometry::FSparseDynamicOctree3::ComputeStatistics

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 389 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::ComputeStatistics(FStatistics & StatsOut) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433959)

Комментарий исходника

```
Populate given FStatistics with info about the octree
```

<a id="sym-1438354"></a>

## UE::Geometry::FSparseDynamicOctree3::GetCellWidth

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 418 · function

```
double UE::Geometry::FSparseDynamicOctree3::GetCellWidth(uint32 Level) const
```

AST · строки 418–424

```
420 Вызывает checkSlow(Level <= MaxSupportedTreeDepth)
421 Объявляет — double Divisor = (double)( (uint64)1 << (Level & MaxSupportedTreeDepth) );
422 Объявляет — double CellWidth = RootDimension / Divisor;
423 Возвращает CellWidth
```

<a id="sym-1438355"></a>

## UE::Geometry::FSparseDynamicOctree3::GetBox

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 427 · function

```
FAxisAlignedBox3d UE::Geometry::FSparseDynamicOctree3::GetBox(uint32 Level,const FVector3i & Index,double ExpandFactor) const
```

AST · строки 427–438

```
429 Объявляет — double CellWidth = GetCellWidth(Level);
430 Объявляет — double ExpandDelta = CellWidth * ExpandFactor;
431 Объявляет — double MinX = (CellWidth * (double)Index.X) - ExpandDelta;
432 Объявляет — double MinY = (CellWidth * (double)Index.Y) - ExpandDelta;
433 Объявляет — double MinZ = (CellWidth * (double)Index.Z) - ExpandDelta;
434 Обновляет CellWidth операцией += с 2.0 * ExpandDelta
435 Возвращает FAxisAlignedBox3d( FVector3d(MinX, MinY, MinZ), FVector3d(MinX + CellWidth, MinY + CellWidth, MinZ + CellWidth))
```

<a id="sym-1438356"></a>

## UE::Geometry::FSparseDynamicOctree3::GetCellBox

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 439 · function

```
FAxisAlignedBox3d UE::Geometry::FSparseDynamicOctree3::GetCellBox(const FSparseOctreeCell & Cell,double ExpandFactor=0) const
```

Возвращает результат GetBox с аргументами Cell.Level, Cell.Index, ExpandFactor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–442

```
441 Возвращает GetBox(Cell.Level, Cell.Index, ExpandFactor)
```

<a id="sym-1438357"></a>

## UE::Geometry::FSparseDynamicOctree3::GetCellCenter

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 443 · function

```
FVector3d UE::Geometry::FSparseDynamicOctree3::GetCellCenter(const FSparseOctreeCell & Cell) const
```

AST · строки 443–451

```
445 Объявляет — double CellWidth = GetCellWidth(Cell.Level);
446 Объявляет — double MinX = CellWidth * (double)Cell.Index.X;
447 Объявляет — double MinY = CellWidth * (double)Cell.Index.Y;
448 Объявляет — double MinZ = CellWidth * (double)Cell.Index.Z;
449 Обновляет CellWidth операцией *= с 0.5
450 Возвращает FVector3d(MinX + CellWidth, MinY + CellWidth, MinZ + CellWidth)
```

<a id="sym-1438358"></a>

## UE::Geometry::FSparseDynamicOctree3::PointToIndex

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 456 · function

```
FVector3i UE::Geometry::FSparseDynamicOctree3::PointToIndex(uint32 Level,const FVector3d & Position) const
```

AST · строки 456–474

```
458 Объявляет — double CellWidth = GetCellWidth(Level);
462 Объявляет — auto SafeDoubleToInt32Floor = [](double Value) { return static_cast<int32>(FMath::Clamp( FMathd::Floor(Value), static_cast<double>(TNumericLimits<int32>::Lowest()), static_cast<double>(TNumericLimits<int32>::Max()))); };
470 Объявляет — int32 i = SafeDoubleToInt32Floor(Position.X / CellWidth);
471 Объявляет — int32 j = SafeDoubleToInt32Floor(Position.Y / CellWidth);
472 Объявляет — int32 k = SafeDoubleToInt32Floor(Position.Z / CellWidth);
473 Возвращает FVector3i(i, j, k)
```

<a id="sym-1438359"></a>

## UE::Geometry::FSparseDynamicOctree3::PointToIndex::__anon15e54da50202

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 463 · function

```
UE::Geometry::FSparseDynamicOctree3::PointToIndex::__anon15e54da50202(double Value)
```

Лямбда AST · строки 463–468

```
462 Захват лямбды — []
464 Возвращает static_cast<int32>(FMath::Clamp( FMathd::Floor(Value), static_cast<double>(TNumericLimits<int32>::Lowest()), static_cast<double>(TNumericLimits<int32>::Max())))
```

<a id="sym-1438360"></a>

## UE::Geometry::FSparseDynamicOctree3::ToChildCellIndex

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 477 · function

```
int UE::Geometry::FSparseDynamicOctree3::ToChildCellIndex(const FSparseOctreeCell & Cell,const FVector3d & Position) const
```

AST · строки 477–485

```
479 Объявляет — FVector3d Center = GetCellCenter(Cell);
480 Объявляет — int ChildIndex = ((Position.X < Center.X) ? 0 : 1) + ((Position.Y < Center.Y) ? 0 : 2) + ((Position.Z < Center.Z) ? 0 : 4);
484 Возвращает ChildIndex
```

<a id="sym-1438361"></a>

## UE::Geometry::FSparseDynamicOctree3::CanFit

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 487 · function

```
bool UE::Geometry::FSparseDynamicOctree3::CanFit(const FSparseOctreeCell & Cell,const FAxisAlignedBox3d & Bounds) const
```

AST · строки 487–491

```
489 Объявляет — FAxisAlignedBox3d CellBox = GetCellBox(Cell, MaxExpandFactor);
490 Возвращает CellBox.Contains(Bounds)
```

<a id="sym-1438362"></a>

## UE::Geometry::FSparseDynamicOctree3::GetCellForObject

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 493 · function

```
uint32 UE::Geometry::FSparseDynamicOctree3::GetCellForObject(int32 ObjectID) const
```

AST · строки 493–500

```
495 Если (ObjectID >= 0 && static_cast<size_t>(ObjectID) < ObjectIDToCellMap.Num())
497   Возвращает ObjectIDToCellMap[ObjectID]
499 Возвращает InvalidCellID
```

<a id="sym-1438363"></a>

## UE::Geometry::FSparseDynamicOctree3::FindCurrentContainingCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 502 · prototype

```
FSparseOctreeCell UE::Geometry::FSparseDynamicOctree3::FindCurrentContainingCell(const FAxisAlignedBox3d & Bounds) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433953)

<a id="sym-1438364"></a>

## UE::Geometry::FSparseDynamicOctree3::Insert_Spill

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 505 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::Insert_Spill(int32 ObjectID,const FAxisAlignedBox3d & Bounds)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433920)

<a id="sym-1438365"></a>

## UE::Geometry::FSparseDynamicOctree3::Insert_NewRoot

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 506 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::Insert_NewRoot(int32 ObjectID,const FAxisAlignedBox3d & Bounds,FSparseOctreeCell NewRootCell)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433919)

<a id="sym-1438366"></a>

## UE::Geometry::FSparseDynamicOctree3::Insert_ToCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 507 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::Insert_ToCell(int32 ObjectID,const FAxisAlignedBox3d & Bounds,const FSparseOctreeCell & ExistingCell)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433918)

<a id="sym-1438367"></a>

## UE::Geometry::FSparseDynamicOctree3::Insert_NewChildCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 508 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::Insert_NewChildCell(int32 ObjectID,const FAxisAlignedBox3d & Bounds,int ParentCellID,FSparseOctreeCell NewChildCell,int ChildIdx)
```

[Разбор связанной реализации](symbols-1434.md#sym-1433917)

<a id="sym-1438368"></a>

## UE::Geometry::FSparseDynamicOctree3::FindNearestRayCellIntersection

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 510 · prototype

```
double UE::Geometry::FSparseDynamicOctree3::FindNearestRayCellIntersection(const FSparseOctreeCell & Cell,const FRay3d & Ray) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433924)

<a id="sym-1438369"></a>

## UE::Geometry::FSparseDynamicOctree3::BranchRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 513 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::BranchRangeQuery(const FSparseOctreeCell * ParentCell,const FAxisAlignedBox3d & Bounds,TArray<int> & ObjectIDs) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433947)

<a id="sym-1438370"></a>

## UE::Geometry::FSparseDynamicOctree3::ParallelCollectObjectsInOverlappingCells

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 519 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::ParallelCollectObjectsInOverlappingCells(TArray<const FSparseOctreeCell *,TInlineAllocator<32>> RelevantRootCells,TFunctionRef<bool (const FAxisAlignedBox3d & CellBounds)> BoundsOverlapFn,TArray<int32> & ObjectIDs) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433943)

Комментарий исходника

```
Gather objects in all cells that pass BoundsOverlapFn, starting from a set of root cells
```

<a id="sym-1438371"></a>

## UE::Geometry::FSparseDynamicOctree3::BranchRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 524 · prototype

```
void UE::Geometry::FSparseDynamicOctree3::BranchRangeQuery(const FSparseOctreeCell * ParentCell,TFunctionRef<bool (const FAxisAlignedBox3d &)> BoundsOverlapFn,TArray<int> & ObjectIDs) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433949)

Комментарий исходника

```
Go down subtree of ParentCell and collect all objects in cells that pass BoundsOverlapFn.
```

<a id="sym-1438372"></a>

## UE::Geometry::FSparseDynamicOctree3::BranchCustomOverlapAnyQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 528 · prototype

```
int UE::Geometry::FSparseDynamicOctree3::BranchCustomOverlapAnyQuery(const FSparseOctreeCell * ParentCell,const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (int32)> ObjectOverlapFn,TFunctionRef<bool (const FAxisAlignedBox3d &)> BoundsOverlapFn) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433951)

<a id="sym-1438373"></a>

## UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 543 · prototype

```
TArray<const FSparseOctreeCell *,TInlineAllocator<32>> UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue(const FAxisAlignedBox3d & RangeBounds,TFunctionRef<bool (const FAxisAlignedBox3d & CellBounds)> BoundsOverlapFn,bool bCheckOverlapFnInRangeBounds=true) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433928)

Комментарий исходника

```
Helper to find root-level cells that satisfy BoundsOverlapFn

@param RangeBounds If the allocation of cells is such that it is worth doing, only cells in these
  bounds are looked for and iterated over. May be ignored if the allocation is such that it is
  faster to iterate over all allocated root cells than to check for allocation in a big range.
@param BoundsOverlapFn Function for determining whether cell should be included in output queue
@param bCheckOverlapFnInRangeBounds If true, then BoundsOverlapFn is still checked when iterating
  over RangeBounds (i.e., RangeBounds is an optimization hint, but not sufficient for determining
  actual overlap).
```

<a id="sym-1438374"></a>

## UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 549 · function

```
TArray<const FSparseOctreeCell *,TInlineAllocator<32>> UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue(const FVector3d & Point) const
```

AST · строки 549–554

```
551 Возвращает InitializeQueryQueue(FAxisAlignedBox3d(Point, Point), [&Point](const FAxisAlignedBox3d& CellBounds) { return CellBounds.Contains(Point); }, false)
```

<a id="sym-1438375"></a>

## UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue::__anon15e54da50302

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 552 · function

```
UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue::__anon15e54da50302(const FAxisAlignedBox3d& CellBounds)
```

Лямбда AST · строки 552–552

```
552 Захват лямбды — [&Point]
552 Возвращает CellBounds.Contains(Point)
```

<a id="sym-1438376"></a>

## UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 557 · function

```
TArray<const FSparseOctreeCell *,TInlineAllocator<32>> UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue(const FAxisAlignedBox3d & Bounds) const
```

AST · строки 557–562

```
559 Возвращает InitializeQueryQueue(Bounds, [&Bounds](const FAxisAlignedBox3d& CellBounds) { return CellBounds.Intersects(Bounds); }, false)
```

<a id="sym-1438377"></a>

## UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue::__anon15e54da50402

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicOctree3.h, строка 560 · function

```
UE::Geometry::FSparseDynamicOctree3::InitializeQueryQueue::__anon15e54da50402(const FAxisAlignedBox3d& CellBounds)
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [&Bounds]
560 Возвращает CellBounds.Intersects(Bounds)
```

<a id="sym-1438378"></a>

## UE::Geometry::FSparsePointOctreeCell::FSparsePointOctreeCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 43 · function

```
UE::Geometry::FSparsePointOctreeCell::FSparsePointOctreeCell()
```

AST · строки 43–48

```
44 Инициализирует — : CellID(InvalidID), Level(0), Index(FVector3i::Zero())
46 Записывает в Children[0] значение Children[1] = Children[2] = Children[3] = InvalidID
47 Записывает в Children[4] значение Children[5] = Children[6] = Children[7] = InvalidID
```

<a id="sym-1438379"></a>

## UE::Geometry::FSparsePointOctreeCell::FSparsePointOctreeCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 50 · function

```
UE::Geometry::FSparsePointOctreeCell::FSparsePointOctreeCell(uint8 LevelIn,const FVector3i & IndexIn)
```

AST · строки 50–55

```
51 Инициализирует — : CellID(InvalidID), Level(LevelIn), Index(IndexIn)
53 Записывает в Children[0] значение Children[1] = Children[2] = Children[3] = InvalidID
54 Записывает в Children[4] значение Children[5] = Children[6] = Children[7] = InvalidID
```

<a id="sym-1438380"></a>

## UE::Geometry::FSparsePointOctreeCell::IsExistingCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 57 · function

```
bool UE::Geometry::FSparsePointOctreeCell::IsExistingCell() const
```

Результат определяет оператор != для левого операнда CellID и правого операнда InvalidID.

AST · строки 57–60

```
59 Возвращает CellID != InvalidID
```

<a id="sym-1438381"></a>

## UE::Geometry::FSparsePointOctreeCell::HasChild

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 62 · function

```
bool UE::Geometry::FSparsePointOctreeCell::HasChild(int ChildIndex) const
```

AST · строки 62–65

```
64 Возвращает Children[ChildIndex] != InvalidID
```

<a id="sym-1438382"></a>

## UE::Geometry::FSparsePointOctreeCell::GetChildCellID

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 67 · function

```
uint32 UE::Geometry::FSparsePointOctreeCell::GetChildCellID(int ChildIndex) const
```

Возвращает результат индексирования Children значением ChildIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Children.

AST · строки 67–70

```
69 Возвращает Children[ChildIndex]
```

<a id="sym-1438383"></a>

## UE::Geometry::FSparsePointOctreeCell::MakeChildCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 72 · function

```
FSparsePointOctreeCell UE::Geometry::FSparsePointOctreeCell::MakeChildCell(int ChildIndex) const
```

AST · строки 72–79

```
74 Объявляет — FVector3i IndexOffset( ((ChildIndex & 1) != 0) ? 1 : 0, ((ChildIndex & 2) != 0) ? 1 : 0, ((ChildIndex & 4) != 0) ? 1 : 0);
78 Возвращает FSparsePointOctreeCell(Level + 1, 2*Index + IndexOffset)
```

<a id="sym-1438384"></a>

## UE::Geometry::FSparsePointOctreeCell::SetChild

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 81 · function

```
void UE::Geometry::FSparsePointOctreeCell::SetChild(uint32 ChildIndex,const FSparsePointOctreeCell & ChildCell)
```

AST · строки 81–84

```
83 Записывает в Children[ChildIndex] значение ChildCell.CellID
```

<a id="sym-1438385"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ConfigureFromPointCountEstimate

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 146 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ConfigureFromPointCountEstimate(double MaxBoundsDimension,int CountEstimate)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438422)

Комментарий исходника

```
Do a rough ballpark configuration of the RootDimension, MaxTreeDepth, and MaxPointsPerCell tree config values,
given a bounding-box dimension and estimate of the total number of points that will be inserted.
This is primarily intended to be used with ParallelInsertDensePointSet()
```

<a id="sym-1438386"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ContainsPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 153 · prototype

```
bool UE::Geometry::FSparseDynamicPointOctree3::ContainsPoint(int32 PointID) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438423)

Комментарий исходника

```
Test if an Point is stored in the tree
@param PointID ID of the Point
@return true if PointID is stored in this octree
```

<a id="sym-1438387"></a>

## UE::Geometry::FSparseDynamicPointOctree3::InsertPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 162 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::InsertPoint(int32 PointID,const FVector3d & Position)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438424)

Комментарий исходника

```
Insert PointID into the Octree at maximum depth. 
Currently only expands at most one depth-level per insertion. This is sub-optimal.
@param PointID ID of the Point to insert
@param Position position of the Point
```

<a id="sym-1438388"></a>

## UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 169 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand(int32 PointID,TFunctionRef<FVector3d (int)> GetPositionFunc)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438434)

Комментарий исходника

```
Insert PointID into the Octree. Dynamically expands cells that have more than MaxPointsPerCell
@param PointID ID of the Point to insert
@param GetPositionFunc function that returns position of point (Required to reinsert points on expand)
```

<a id="sym-1438389"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 180 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet(int32 MaxPointID,TFunctionRef<FVector3d (int)> GetPositionFunc)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438429)

Комментарий исходника

```
Insert a set of dense points with IDs in range [0, MaxPointID-1], in parallel.
The points are only inserted in leaf nodes, at MaxTreeDepth level, so that value should
be set conservatively. Parallel insertion is across root cells, so if the RootDimension
is larger than the point set bounds, this will be slower than incremental construction.
ConfigureFromPointCountEstimate() provides reasonable values for large point sets.

@param GetPositionFunc function that returns position of point (Required to reinsert points on expand)
```

<a id="sym-1438390"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RemovePoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 188 · prototype

```
bool UE::Geometry::FSparseDynamicPointOctree3::RemovePoint(int32 PointID)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438437)

Комментарий исходника

```
Remove a Point from the octree
@param PointID ID of the Point
@return true if the Point was in the tree and removed
```

<a id="sym-1438391"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RemovePointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 194 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::RemovePointUnsafe(int32 PointID)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438438)

Комментарий исходника

```
Remove a Point from the octree. This function must only be called with PointIDs that are certain to be in the tree.
@param PointID ID of the Point.
```

<a id="sym-1438392"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ReinsertPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 201 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ReinsertPoint(int32 PointID,const FVector3d & NewPosition)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438439)

Комментарий исходника

```
Update the position of an Point in the octree. This is more efficient than doing a remove+insert
@param PointID ID of the Point
@param NewBounds enw bounding box of the Point
```

<a id="sym-1438393"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 210 · prototype

```
int32 UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint(const FRay3d & Ray,TFunctionRef<double (int,const FRay3d &)> HitPointDistFunc,double MaxDistance=TNumericLimits<double>::Max ()) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438441)

Комментарий исходника

```
Find nearest ray-hit point with Points in tree
@param Ray the ray 
@param HitPointDistFunc function that returns distance along ray to hit-point on Point identified by PointID (or TNumericLimits<double>::Max() on miss)
@param MaxDistance maximum hit distance
@return PointID of hit Point, or -1 on miss
```

<a id="sym-1438394"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindClosestPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 224 · prototype

```
int32 UE::Geometry::FSparseDynamicPointOctree3::FindClosestPoint(FVector3d QueryPt,double DistanceThreshold,TFunctionRef<bool (int32)> PredicateFunc,TFunctionRef<double (int32)> DistSqFunc,TArray<const FSparsePointOctreeCell * > * TempBuffer=nullptr) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433968)

Комментарий исходника

```
Find closest point in the tree, relative to a query point, within a search distance

@param QueryPt Find the point closest to this query point
@param DistanceThreshold Limit the search to this distance
@param PredicateFunc Return true if point should be included (i.e., this is a filter)
@param DistSqFunc User-provided squared distance between the point with the given ID and the QueryPt
@param TempBuffer Optional temporary buffer to store a queue of cells (to avoid memory allocations)
@return The ID of the closest point, or INDEX_NONE if no point was found
```

<a id="sym-1438395"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindKClosestPoints

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 239 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::FindKClosestPoints(FVector3d QueryPt,double DistanceThreshold,int32 NumToFind,TArray<TPair<int32,double>> & FoundPoints,TFunctionRef<bool (int32)> PredicateFunc,TFunctionRef<double (int32)> DistSqFunc,TArray<const FSparsePointOctreeCell * > * TempBuffer=nullptr) const
```

[Разбор связанной реализации](symbols-1434.md#sym-1433964)

Комментарий исходника

```
Find the K closest point in the tree, relative to a query point, within a search distance

@param QueryPt Find the points closest to this query point
@param DistanceThreshold Limit the search to this distance
@param NumToFind The maximum number of closest points to find
@param FoundPoints The found closest points will be added to this array
@param PredicateFunc Return true if point should be included (i.e., this is a filter)
@param DistSqFunc User-provided squared distance between the point with the given ID and the QueryPt
@param TempBuffer Optional temporary buffer to store a queue of cells (to avoid memory allocations)
```

<a id="sym-1438396"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 251 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::RangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (int)> PredicateFunc,TArray<int> & PointIDsOut,TArray<const FSparsePointOctreeCell * > * TempBuffer=nullptr) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438450)

Комментарий исходника

```
Collect PointIDs from all the cells with bounding boxes that intersect Bounds,
where PredicateFunc passes
@param Bounds query box
@param PredicateFunc return true if point should be included (ie this is a filter)
@param PointIDsOut collected PointIDs are stored here 
@param TempBuffer optional temporary buffer to store a queue of cells (to avoid memory allocations)
```

<a id="sym-1438397"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 265 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (int)> PredicateFunc,TArray<int> & PointIDsOut,TArray<const FSparsePointOctreeCell * > * TempBuffer=nullptr) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438452)

Комментарий исходника

```
Collect PointIDs from all the cells with bounding boxes that intersect Bounds, where PredicateFunc passes
Query is parallelized across Root cells. So if there is only one Root cell, it's actually slower
than RangeQuery() due to internal temp buffers.
@param Bounds query box
@param PredicateFunc return true if point should be included (ie this is a filter)
@param PointIDsOut collected PointIDs are stored here
@param TempBuffer optional temporary buffer to store a queue of cells (to avoid memory allocations)
```

<a id="sym-1438398"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 270 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (const FAxisAlignedBox3d & Bounds)> BoundsPredicateFunc,TFunctionRef<bool (int)> PredicateFunc,TArray<int> & PointIDsOut,TArray<const FSparsePointOctreeCell * > * TempBuffer=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1438399"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CheckValidity

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 286 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::CheckValidity(TFunctionRef<bool (int)> IsValidPointIDFunc,TFunctionRef<FVector3d (int)> GetPointFunc,EValidityCheckFailMode FailMode=EValidityCheckFailMode::Check,bool bVerbose=false,bool bFailOnMissingPoints=false) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438460)

Комментарий исходника

```
Check that the octree is internally valid
@param IsValidPointIDFunc function that returns true if given PointID is valid
@param GetPointFunc function that returns point position identified by PointID
@param FailMode how should validity checks fail
@param bVerbose if true, print some debug info via UE_LOG
@param bFailOnMissingPoints if true, assume PointIDs are dense and that all PointIDs must be in the tree
```

<a id="sym-1438400"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FStatistics::ToString

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 303 · prototype

```
FString UE::Geometry::FSparseDynamicPointOctree3::FStatistics::ToString() const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438466)

<a id="sym-1438401"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ComputeStatistics

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 309 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ComputeStatistics(FStatistics & StatsOut) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438465)

Комментарий исходника

```
Populate given FStatistics with info about the octree
```

<a id="sym-1438402"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GetCellWidth

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 332 · function

```
double UE::Geometry::FSparseDynamicPointOctree3::GetCellWidth(uint32 Level) const
```

AST · строки 332–337

```
334 Объявляет — double Divisor = (double)( (uint64)1 << (Level & 0x1F) );
335 Объявляет — double CellWidth = RootDimension / Divisor;
336 Возвращает CellWidth
```

<a id="sym-1438403"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GetCellBox

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 340 · function

```
FAxisAlignedBox3d UE::Geometry::FSparseDynamicPointOctree3::GetCellBox(uint32 Level,const FVector3i & Index) const
```

AST · строки 340–349

```
342 Объявляет — double CellWidth = GetCellWidth(Level);
343 Объявляет — double MinX = (CellWidth * (double)Index.X);
344 Объявляет — double MinY = (CellWidth * (double)Index.Y);
345 Объявляет — double MinZ = (CellWidth * (double)Index.Z);
346 Возвращает FAxisAlignedBox3d( FVector3d(MinX, MinY, MinZ), FVector3d(MinX + CellWidth, MinY + CellWidth, MinZ + CellWidth))
```

<a id="sym-1438404"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GetCellBox

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 350 · function

```
FAxisAlignedBox3d UE::Geometry::FSparseDynamicPointOctree3::GetCellBox(const FSparsePointOctreeCell & Cell) const
```

Возвращает результат GetCellBox с аргументами Cell.Level, Cell.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает GetCellBox(Cell.Level, Cell.Index)
```

<a id="sym-1438405"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GetCellCenter

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 355 · function

```
FVector3d UE::Geometry::FSparseDynamicPointOctree3::GetCellCenter(uint32 Level,const FVector3i & Index) const
```

AST · строки 355–363

```
357 Объявляет — double CellWidth = GetCellWidth(Level);
358 Объявляет — double MinX = CellWidth * (double)Index.X;
359 Объявляет — double MinY = CellWidth * (double)Index.Y;
360 Объявляет — double MinZ = CellWidth * (double)Index.Z;
361 Обновляет CellWidth операцией *= с 0.5
362 Возвращает FVector3d(MinX + CellWidth, MinY + CellWidth, MinZ + CellWidth)
```

<a id="sym-1438406"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GetCellCenter

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 364 · function

```
FVector3d UE::Geometry::FSparseDynamicPointOctree3::GetCellCenter(const FSparsePointOctreeCell & Cell) const
```

Возвращает результат GetCellCenter с аргументами Cell.Level, Cell.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает GetCellCenter(Cell.Level, Cell.Index)
```

<a id="sym-1438407"></a>

## UE::Geometry::FSparseDynamicPointOctree3::PointToIndex

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 370 · function

```
FVector3i UE::Geometry::FSparseDynamicPointOctree3::PointToIndex(uint32 Level,const FVector3d & Position) const
```

AST · строки 370–388

```
372 Объявляет — double CellWidth = GetCellWidth(Level);
376 Объявляет — auto SafeDoubleToInt32Floor = [](double Value) { return static_cast<int32>(FMath::Clamp( FMathd::Floor(Value), static_cast<double>(TNumericLimits<int32>::Lowest()), static_cast<double>(TNumericLimits<int32>::Max()))); };
384 Объявляет — int32 i = SafeDoubleToInt32Floor(Position.X / CellWidth);
385 Объявляет — int32 j = SafeDoubleToInt32Floor(Position.Y / CellWidth);
386 Объявляет — int32 k = SafeDoubleToInt32Floor(Position.Z / CellWidth);
387 Возвращает FVector3i(i, j, k)
```

<a id="sym-1438408"></a>

## UE::Geometry::FSparseDynamicPointOctree3::PointToIndex::__anon204e44cf0102

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 377 · function

```
UE::Geometry::FSparseDynamicPointOctree3::PointToIndex::__anon204e44cf0102(double Value)
```

Лямбда AST · строки 377–382

```
376 Захват лямбды — []
378 Возвращает static_cast<int32>(FMath::Clamp( FMathd::Floor(Value), static_cast<double>(TNumericLimits<int32>::Lowest()), static_cast<double>(TNumericLimits<int32>::Max())))
```

<a id="sym-1438409"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ToChildCellIndex

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 390 · function

```
int UE::Geometry::FSparseDynamicPointOctree3::ToChildCellIndex(uint32 Level,const FVector3i & Index,const FVector3d & Position) const
```

AST · строки 390–398

```
392 Объявляет — FVector3d Center = GetCellCenter(Level, Index);
393 Объявляет — int ChildIndex = ((Position.X < Center.X) ? 0 : 1) + ((Position.Y < Center.Y) ? 0 : 2) + ((Position.Z < Center.Z) ? 0 : 4);
397 Возвращает ChildIndex
```

<a id="sym-1438410"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ToChildCellIndex

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 399 · function

```
int UE::Geometry::FSparseDynamicPointOctree3::ToChildCellIndex(const FSparsePointOctreeCell & Cell,const FVector3d & Position) const
```

Возвращает результат ToChildCellIndex с аргументами Cell.Level, Cell.Index, Position. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает ToChildCellIndex(Cell.Level, Cell.Index, Position)
```

<a id="sym-1438411"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CellContains

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 404 · function

```
bool UE::Geometry::FSparseDynamicPointOctree3::CellContains(const FSparsePointOctreeCell & Cell,const FVector3d & Position) const
```

AST · строки 404–408

```
407 Возвращает PointToIndex(Cell.Level, Position) == Cell.Index
```

<a id="sym-1438412"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GetCellForPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 410 · function

```
uint32 UE::Geometry::FSparseDynamicPointOctree3::GetCellForPoint(int32 PointID) const
```

AST · строки 410–417

```
412 Если (PointID >= 0 && size_t(PointID) < PointIDToCellMap.Num())
414   Возвращает PointIDToCellMap[PointID]
416 Возвращает InvalidCellID
```

<a id="sym-1438413"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindCurrentContainingCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 419 · prototype

```
FSparsePointOctreeCell UE::Geometry::FSparseDynamicPointOctree3::FindCurrentContainingCell(const FVector3d & Position) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438459)

<a id="sym-1438414"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CreateNewRootCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 421 · prototype

```
uint32 UE::Geometry::FSparseDynamicPointOctree3::CreateNewRootCell(FSparsePointOctreeCell NewRootCell,bool bInitializeCellPointList)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438428)

<a id="sym-1438415"></a>

## UE::Geometry::FSparseDynamicPointOctree3::Insert_NewRoot

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 422 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::Insert_NewRoot(int32 PointID,const FVector3d & Position,FSparsePointOctreeCell NewRootCell)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438427)

<a id="sym-1438416"></a>

## UE::Geometry::FSparseDynamicPointOctree3::Insert_ToCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 423 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::Insert_ToCell(int32 PointID,const FVector3d & Position,const FSparsePointOctreeCell & ExistingCell)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438426)

<a id="sym-1438417"></a>

## UE::Geometry::FSparseDynamicPointOctree3::Insert_NewChildCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 424 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::Insert_NewChildCell(int32 PointID,const FVector3d & Position,int ParentCellID,FSparsePointOctreeCell NewChildCell,int ChildIdx)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438425)

<a id="sym-1438418"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindNearestRayCellIntersection

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 426 · prototype

```
double UE::Geometry::FSparseDynamicPointOctree3::FindNearestRayCellIntersection(const FSparsePointOctreeCell & Cell,const FRay3d & Ray) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438440)

<a id="sym-1438419"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 432 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds(const FAxisAlignedBox3d & Bounds,const IsInRangeFn & IsInRange,const ProcessCellFn & ProcessCell) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438444)

Комментарий исходника

```
Helper to iterate over root cells in a query range.
Calls IsInRangeFn on each candidate cell, and then ProcessCellFn on the cell if IsInRangeFn returns true.
```

<a id="sym-1438420"></a>

## UE::Geometry::FSparseDynamicPointOctree3::IterateRootsInRadius

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 437 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::IterateRootsInRadius(FVector3d QueryPt,double InitialRadius,TFunctionRef<double (double RadSq,const FSparsePointOctreeCell & Root)> RootFn) const
```

Комментарий исходника

```
Helper to iterate over the root cells within a radius. Note the RootFn can return a refined search radius squared, which will let the iteration visit fewer root cells.
RootFn is passed the current squared search radius, and returns the (possibly smaller) squared search radius.
```

<a id="sym-1438421"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 441 · prototype

```
void UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery(const FAxisAlignedBox3d & Bounds,ArrayType & OutRootCells) const
```

[Разбор связанной реализации](symbols-1439.md#sym-1438447)

Комментарий исходника

```
Helper to gather relevant root cells for a range query
```

<a id="sym-1438422"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ConfigureFromPointCountEstimate

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 446 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ConfigureFromPointCountEstimate(double MaxBoundsDimension,int CountEstimate)
```

AST · строки 446–473

```
452 Записывает в this->MaxTreeDepth значение 2
453 Объявляет — int RootCellDivisions = 6;
454 Если (CountEstimate > 500000)
456   Записывает в this->MaxTreeDepth значение 3
457   Записывает в RootCellDivisions значение 8
459 Если (CountEstimate > 5000000)
461   Записывает в this->MaxTreeDepth значение 4
462   Записывает в RootCellDivisions значение 10
464 Если (CountEstimate > 50000000)
466   Записывает в this->MaxTreeDepth значение 5
467   Записывает в RootCellDivisions значение 12
469 Записывает в this->RootDimension значение MaxBoundsDimension / (double)RootCellDivisions
472 Записывает в this->MaxPointsPerCell значение 250
```

<a id="sym-1438423"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ContainsPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 476 · function

```
bool UE::Geometry::FSparseDynamicPointOctree3::ContainsPoint(int32 PointID) const
```

AST · строки 476–480

```
478 Вызывает checkSlow(PointID >= 0)
479 Возвращает (PointID < PointIDToCellMap.Num() && PointIDToCellMap[PointID] != InvalidCellID)
```

<a id="sym-1438424"></a>

## UE::Geometry::FSparseDynamicPointOctree3::InsertPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 483 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::InsertPoint(int32 PointID,const FVector3d & Position)
```

AST · строки 483–518

```
485 Если (ContainsPoint(PointID))
487   Вызывает checkSlow(false)
488   Завершает вызов без значения
491 Объявляет — FSparsePointOctreeCell CurrentCell = FindCurrentContainingCell(Position);
492 Вызывает checkSlow(CurrentCell.Level != FSparsePointOctreeCell::InvalidLevel)
495 Если (CurrentCell.Level == 0 && CurrentCell.IsExistingCell() == false)
497   Вызывает Insert_NewRoot(PointID, Position, CurrentCell)
498   Завершает вызов без значения
501 Объявляет — int PotentialChildIdx = ToChildCellIndex(CurrentCell, Position);
503 Если (CurrentCell.HasChild(PotentialChildIdx) == false)
506   Объявляет — FSparsePointOctreeCell NewChildCell = CurrentCell.MakeChildCell(PotentialChildIdx);
507   Если (NewChildCell.Level <= MaxTreeDepth && CellContains(NewChildCell, Position))
509     Вызывает Insert_NewChildCell(PointID, Position, CurrentCell.CellID, NewChildCell, PotentialChildIdx)
510     Завершает вызов без значения
517 Вызывает Insert_ToCell(PointID, Position, CurrentCell)
```

<a id="sym-1438425"></a>

## UE::Geometry::FSparseDynamicPointOctree3::Insert_NewChildCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 521 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::Insert_NewChildCell(int32 PointID,const FVector3d & Position,int ParentCellID,FSparsePointOctreeCell NewChildCell,int ChildIdx)
```

AST · строки 521–539

```
524 Объявляет — FSparsePointOctreeCell& OrigParentCell = Cells[ParentCellID];
525 Вызывает checkSlow(OrigParentCell.HasChild(ChildIdx) == false)
527 Записывает в NewChildCell.CellID значение CellRefCounts.Allocate()
528 Вызывает Cells.InsertAt(NewChildCell, NewChildCell.CellID)
530 Вызывает PointIDToCellMap.InsertAt(NewChildCell.CellID, PointID, InvalidCellID)
532 Вызывает CellPointLists.AllocateAt(NewChildCell.CellID)
533 Вызывает CellPointLists.Insert(NewChildCell.CellID, PointID)
535 Вызывает OrigParentCell.SetChild(ChildIdx, NewChildCell)
537 Вызывает checkSlow(CellContains(NewChildCell, Position))
538 Вызывает checkSlow(PointToIndex(NewChildCell.Level, Position) == NewChildCell.Index)
```

<a id="sym-1438426"></a>

## UE::Geometry::FSparseDynamicPointOctree3::Insert_ToCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 543 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::Insert_ToCell(int32 PointID,const FVector3d & Position,const FSparsePointOctreeCell & ExistingCell)
```

AST · строки 543–553

```
545 Вызывает check(ExistingCell.CellID != InvalidCellID)
546 Вызывает checkSlow(CellRefCounts.IsValid(ExistingCell.CellID))
548 Вызывает PointIDToCellMap.InsertAt(ExistingCell.CellID, PointID, InvalidCellID)
550 Вызывает CellPointLists.Insert(ExistingCell.CellID, PointID)
552 Вызывает checkSlow(CellContains(ExistingCell, Position))
```

<a id="sym-1438427"></a>

## UE::Geometry::FSparseDynamicPointOctree3::Insert_NewRoot

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 557 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::Insert_NewRoot(int32 PointID,const FVector3d & Position,FSparsePointOctreeCell NewRootCell)
```

AST · строки 557–563

```
559 Объявляет — uint32 NewRootCellID = CreateNewRootCell(NewRootCell, true);
561 Вызывает PointIDToCellMap.InsertAt(NewRootCellID, PointID, InvalidCellID)
562 Вызывает CellPointLists.Insert(NewRootCellID, PointID)
```

<a id="sym-1438428"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CreateNewRootCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 565 · function

```
uint32 UE::Geometry::FSparseDynamicPointOctree3::CreateNewRootCell(FSparsePointOctreeCell NewRootCell,bool bInitializeCellPointList)
```

AST · строки 565–580

```
567 Вызывает checkSlow(RootCells.Has(NewRootCell.Index) == false)
569 Записывает в NewRootCell.CellID значение CellRefCounts.Allocate()
570 Вызывает Cells.InsertAt(NewRootCell, NewRootCell.CellID)
571 Объявляет — uint32* RootCellElem = RootCells.Get(NewRootCell.Index, true);
572 Записывает в *RootCellElem значение NewRootCell.CellID
574 Если (bInitializeCellPointList)
576   Вызывает CellPointLists.AllocateAt(NewRootCell.CellID)
579 Возвращает NewRootCell.CellID
```

<a id="sym-1438429"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 584 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet(int32 MaxPointID,TFunctionRef<FVector3d (int)> GetPositionFunc)
```

AST · строки 584–784

```
589 Если (ensure(Cells.IsEmpty()) == false)
591   Завершает вызов без значения
595 Операция — struct FPointInfo { int32 PointID; // ID of this point FVector3i RootCell; // index of Root cell this point is in uint32 LeafCellIndex; // index of Leaf Cell this point should go into. This is an index into the RootCell-specific LevelCells array used inside the ParallelFor below. }
603 Объявляет — TArray<FPointInfo> PointInfos;
604 Вызывает PointInfos.SetNumUninitialized(MaxPointID)
605 Вызывает ParallelFor(MaxPointID, [&](int32 k) { PointInfos[k] = FPointInfo{ k, PointToIndex(0, GetPositionFunc(k)), InvalidCellID }; })
611 Объявляет — TMap<FVector3i, int> RootCellLinearIndices;
612 Объявляет — TArray<FVector3i> RootCellIndexes;
613 Объявляет — TArray< TUniquePtr<TDynamicVector<int>> > RootCellPointIndices;
616 Объявляет — int LinearIndexCounter = 0;
617 Цикл — for (int32 k = 0; k < MaxPointID; ++k)
619   Объявляет — int UseLinearIndex = 0;
620   Объявляет — const int* FoundLinearIndex = RootCellLinearIndices.Find(PointInfos[k].RootCell);
621   Если (FoundLinearIndex == nullptr)
623     Записывает в UseLinearIndex значение LinearIndexCounter++
624     Вызывает RootCellLinearIndices.Add(PointInfos[k].RootCell, UseLinearIndex)
625     Вызывает RootCellPointIndices.Add( MakeUnique<TDynamicVector<int>>() )
626     Вызывает RootCellIndexes.Add(PointInfos[k].RootCell)
628   Иначе
630     Записывает в UseLinearIndex значение *FoundLinearIndex
634   Вызывает RootCellPointIndices[UseLinearIndex]->Add(k)
639 Объявляет — TArray<FSparsePointOctreeCell*> RootCellPtrs;
644 Вызывает RootCellPtrs.SetNumUninitialized(RootCellIndexes.Num())
645 Цикл — for (int32 Index = 0; Index < RootCellIndexes.Num(); ++Index)
647   Объявляет — FVector3i RootIndex = RootCellIndexes[Index];
648   Объявляет — FSparsePointOctreeCell NewRootCell(0, RootIndex);
649   Объявляет — int32 CellsIndex = CreateNewRootCell(NewRootCell, false);
650   Записывает в RootCellPtrs[Index] значение &Cells[CellsIndex]
652 Вызывает RootCellIndexes.Empty()
656 Вызывает PointIDToCellMap.SetNum(MaxPointID)
661 Операция — struct FParentChildCell { FVector3i ParentCellIndex; // XYZ index of parent cell FVector3i ChildCellIndex; // XYZ index of child cell that needs to exist (in it's layer)
		int ChildNum;					// index of child cell in parent cell's 8-children list int NumPoints; // number of points that will be inserted in this cell (only set for leaf cells) uint32 NewCellID; // ID of cell after it is created. This is set in the code below bool operator==(const FParentChildCell& OtherCell) const { return ChildCellIndex == OtherCell.ChildCellIndex; } }
674 Объявляет — FCriticalSection SharedDataLock, CellPointListsLock;
675 Вызывает ParallelFor(RootCellPtrs.Num(), [&](int32 Index) { FSparsePointOctreeCell& RootCell = *RootCellPtrs[Index]; // array of new child cells at each level TArray<TArray<FParentChildCell>> LevelCells; LevelCells.SetNum(MaxTreeDepth); // descend the non-existent octree cells mathematically, to determine which cells need to be instantiated TDynamicVector<int>& PointIndices = *RootCellPointIndices[Index]; for ( int32 PointIndex : PointIndices) { int32 PointID = PointInfos[PointIndex].PointID; FVector3d Position = GetPositionFunc(PointID); int32 CurLevel = 0; int32 LastInsertIndex = 0; FSparsePointOctreeCell CurrentCell = RootCell; while (CurLevel < MaxTreeDepth) { int ChildIndex = ToChildCellIndex(CurrentCell, Position); FSparsePointOctreeCell NextLevelCell = CurrentCell.MakeChildCell(ChildIndex); LastInsertIndex = LevelCells[CurLevel].AddUnique( FParentChildCell{ CurrentCell.Index, NextLevelCell.Index, ChildIndex, 0, InvalidCellID } ); CurLevel++; CurrentCell = NextLevelCell; } // keep track of which leaf cell this point needs to be inserted into, since we computed it in the last iteration of the above loop PointInfos[PointIndex].LeafCellIndex = LastInsertIndex; LevelCells[CurLevel-1][LastInsertIndex].NumPoints++; } // sorted CellIDs of all the Leaf Cells we create in the loop below TArray<uint32> LeafCellIDs; // instantiate all the cells at each level. This is a bit messy because at level/depth N+1 we // do not know our parent Cells/CellIDs, only their indices, and that our parent must be one // of the cells that were created at level N. So that takes a linear search. Unclear how to // track that mapping, except maybe a TMap? (note that in profiling this is not remotely a bottleneck...) TArray<FSparsePointOctreeCell*> LastParents, NextParents; LastParents.Add(&RootCell); for (int32 Level = 0; Level < MaxTreeDepth; ++Level) { for (FParentChildCell& ParentChild : LevelCells[Level]) { FSparsePointOctreeCell** ParentCell = LastParents.FindByPredicate( [&](FSparsePointOctreeCell* Cell) { return Cell->Index == ParentChild.ParentCellIndex; } ); checkSlow(ParentCell != nullptr); checkSlow( (*ParentCell)->HasChild(ParentChild.ChildNum) == false ); FSparsePointOctreeCell NewChildCell = (*ParentCell)->MakeChildCell( ParentChild.ChildNum ); checkSlow( NewChildCell.Index == ParentChild.ChildCellIndex ); // only this block accesses data structures shared between root cells SharedDataLock.Lock(); NewChildCell.CellID = CellRefCounts.Allocate(); Cells.InsertAt(NewChildCell, NewChildCell.CellID); if ( Level == MaxTreeDepth-1 ) { LeafCellIDs.Add(NewChildCell.CellID); } FSparsePointOctreeCell* NewCellPtr = &Cells[NewChildCell.CellID]; SharedDataLock.Unlock(); (*ParentCell)->SetChild(ParentChild.ChildNum, NewChildCell); ParentChild.NewCellID = NewChildCell.CellID; NextParents.Add(NewCellPtr); } Swap(LastParents, NextParents); NextParents.Reset(); } TArray<FParentChildCell>& LeafCells = LevelCells[MaxTreeDepth-1]; int NumLeafCells = LeafCells.Num(); TArray<TSparseListSet<int32>::FListHandle> LeafCellLists; LeafCellLists.SetNum(NumLeafCells); // initialize the cell-point-lists for each new leaf cell. This has to be thread-safe, but // it will return handles to the lists that can be used in parallel below // (remember we are in a big ParallelFor over root cells here, that are accessing CellPointLists simultaneously) CellPointListsLock.Lock(); for (int32 k = 0; k < NumLeafCells; ++k) { LeafCellLists[k] = CellPointLists.AllocateAt(LeafCellIDs[k]); } CellPointListsLock.Unlock(); // It is faster to batch-insert points into the leaf cell lists, even though we have // to build up new arrays for it. So first we collect per-leaf-cell lists, // then we send those lists to the leaf cells TArray<TArray<int32>> LeafCellPointLists; // todo could convert to a single array with offsets? LeafCellPointLists.SetNum(NumLeafCells); for (int32 k = 0; k < NumLeafCells; ++k) { LeafCellPointLists.Reserve( LeafCells[k].NumPoints ); } for ( int32 PointIndex : PointIndices) { int PointID = PointInfos[PointIndex].PointID; int LeafIndex = PointInfos[PointIndex].LeafCellIndex; LeafCellPointLists[LeafIndex].Add(PointID); PointIDToCellMap[PointID] = LeafCells[LeafIndex].NewCellID; } for ( int32 k = 0; k < NumLeafCells; ++k) { // TODO: doing this step in parallel did not help, but perhaps the entire above block could be done in parallel (with repeat iterations over PointIndices) CellPointLists.SetValues(LeafCellLists[k], LeafCellPointLists[k]); } }, EParallelForFlags::Unbalanced)
```

<a id="sym-1438430"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::__anon204e44cf0202

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 606 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::__anon204e44cf0202(int32 k)
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — [&]
607 Записывает в PointInfos[k] значение FPointInfo{ k, PointToIndex(0, GetPositionFunc(k)), InvalidCellID }
```

<a id="sym-1438431"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::FParentChildCell::operator ==

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 668 · function

```
bool UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::FParentChildCell::operator ==(const FParentChildCell & OtherCell) const
```

Результат определяет оператор == для левого операнда ChildCellIndex и правого операнда OtherCell.ChildCellIndex.

AST · строки 668–668

```
668 Возвращает ChildCellIndex == OtherCell.ChildCellIndex
```

<a id="sym-1438432"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::__anon204e44cf0302

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 676 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::__anon204e44cf0302(int32 Index)
```

Лямбда AST · строки 676–782

```
675 Захват лямбды — [&]
677 Объявляет — FSparsePointOctreeCell& RootCell = *RootCellPtrs[Index];
680 Объявляет — TArray<TArray<FParentChildCell>> LevelCells;
681 Вызывает LevelCells.SetNum(MaxTreeDepth)
684 Объявляет — TDynamicVector<int>& PointIndices = *RootCellPointIndices[Index];
685 Перебор — for ( int32 PointIndex : PointIndices)
687   Объявляет — int32 PointID = PointInfos[PointIndex].PointID;
688   Объявляет — FVector3d Position = GetPositionFunc(PointID);
690   Объявляет — int32 CurLevel = 0;
691   Объявляет — int32 LastInsertIndex = 0;
692   Объявляет — FSparsePointOctreeCell CurrentCell = RootCell;
693   Цикл с условием — while (CurLevel < MaxTreeDepth)
695     Объявляет — int ChildIndex = ToChildCellIndex(CurrentCell, Position);
696     Объявляет — FSparsePointOctreeCell NextLevelCell = CurrentCell.MakeChildCell(ChildIndex);
697     Записывает в LastInsertIndex значение LevelCells[CurLevel].AddUnique( FParentChildCell{ CurrentCell.Index, NextLevelCell.Index, ChildIndex, 0, InvalidCellID } )
698     Операция — CurLevel++
699     Записывает в CurrentCell значение NextLevelCell
702   Записывает в PointInfos[PointIndex].LeafCellIndex значение LastInsertIndex
703   Операция — LevelCells[CurLevel-1][LastInsertIndex].NumPoints++
707 Объявляет — TArray<uint32> LeafCellIDs;
713 Объявляет — TArray<FSparsePointOctreeCell*> LastParents, NextParents;
714 Вызывает LastParents.Add(&RootCell)
715 Цикл — for (int32 Level = 0; Level < MaxTreeDepth; ++Level)
717   Перебор — for (FParentChildCell& ParentChild : LevelCells[Level])
719     Объявляет — FSparsePointOctreeCell** ParentCell = LastParents.FindByPredicate( [&](FSparsePointOctreeCell* Cell) { return Cell->Index == ParentChild.ParentCellIndex; } );
720     Вызывает checkSlow(ParentCell != nullptr)
721     Вызывает checkSlow( (*ParentCell)->HasChild(ParentChild.ChildNum) == false )
722     Объявляет — FSparsePointOctreeCell NewChildCell = (*ParentCell)->MakeChildCell( ParentChild.ChildNum );
723     Вызывает checkSlow( NewChildCell.Index == ParentChild.ChildCellIndex )
726     Вызывает SharedDataLock.Lock()
727     Записывает в NewChildCell.CellID значение CellRefCounts.Allocate()
728     Вызывает Cells.InsertAt(NewChildCell, NewChildCell.CellID)
729     Если ( Level == MaxTreeDepth-1 )
731       Вызывает LeafCellIDs.Add(NewChildCell.CellID)
733     Объявляет — FSparsePointOctreeCell* NewCellPtr = &Cells[NewChildCell.CellID];
734     Вызывает SharedDataLock.Unlock()
736     Вызывает (*ParentCell)->SetChild(ParentChild.ChildNum, NewChildCell)
737     Записывает в ParentChild.NewCellID значение NewChildCell.CellID
739     Вызывает NextParents.Add(NewCellPtr)
741   Вызывает Swap(LastParents, NextParents)
742   Вызывает NextParents.Reset()
745 Объявляет — TArray<FParentChildCell>& LeafCells = LevelCells[MaxTreeDepth-1];
746 Объявляет — int NumLeafCells = LeafCells.Num();
747 Объявляет — TArray<TSparseListSet<int32>::FListHandle> LeafCellLists;
748 Вызывает LeafCellLists.SetNum(NumLeafCells)
753 Вызывает CellPointListsLock.Lock()
754 Цикл — for (int32 k = 0; k < NumLeafCells; ++k)
756   Записывает в LeafCellLists[k] значение CellPointLists.AllocateAt(LeafCellIDs[k])
758 Вызывает CellPointListsLock.Unlock()
763 Объявляет — TArray<TArray<int32>> LeafCellPointLists;
764 Вызывает LeafCellPointLists.SetNum(NumLeafCells)
765 Цикл — for (int32 k = 0; k < NumLeafCells; ++k)
767   Вызывает LeafCellPointLists.Reserve( LeafCells[k].NumPoints )
769 Перебор — for ( int32 PointIndex : PointIndices)
771   Объявляет — int PointID = PointInfos[PointIndex].PointID;
772   Объявляет — int LeafIndex = PointInfos[PointIndex].LeafCellIndex;
773   Вызывает LeafCellPointLists[LeafIndex].Add(PointID)
774   Записывает в PointIDToCellMap[PointID] значение LeafCells[LeafIndex].NewCellID
776 Цикл — for ( int32 k = 0; k < NumLeafCells; ++k)
779   Вызывает CellPointLists.SetValues(LeafCellLists[k], LeafCellPointLists[k])
```

<a id="sym-1438433"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::__anon204e44cf0302::__anon204e44cf0402

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 719 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelInsertDensePointSet::__anon204e44cf0302::__anon204e44cf0402(FSparsePointOctreeCell* Cell)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — [&]
719 Возвращает Cell->Index == ParentChild.ParentCellIndex
```

<a id="sym-1438434"></a>

## UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 787 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand(int32 PointID,TFunctionRef<FVector3d (int)> GetPositionFunc)
```

AST · строки 787–848

```
791 Если (ContainsPoint(PointID))
793   Вызывает checkSlow(false)
794   Завершает вызов без значения
797 Объявляет — FVector3d Position = GetPositionFunc(PointID);
799 Объявляет — FSparsePointOctreeCell CurrentCell = FindCurrentContainingCell(Position);
800 Вызывает checkSlow(CurrentCell.Level != FSparsePointOctreeCell::InvalidLevel)
803 Если (CurrentCell.Level == 0 && CurrentCell.IsExistingCell() == false)
805   Вызывает Insert_NewRoot(PointID, Position, CurrentCell)
806   Завершает вызов без значения
810 Объявляет — int NumPointsInCell = CellPointLists.GetCount(CurrentCell.CellID);
811 Если (NumPointsInCell + 1 < MaxPointsPerCell || CurrentCell.Level == MaxTreeDepth)
813   Вызывает Insert_ToCell(PointID, Position, CurrentCell)
814   Завершает вызов без значения
817 Объявляет — const FSparsePointOctreeCell* ParentCell = &Cells[CurrentCell.CellID];
820 Объявляет — auto InsertToChildLocalFunc = [this,&GetPositionFunc,ParentCell](int InsertPointID) { FVector3d MovePosition = GetPositionFunc(InsertPointID); int ChildIdx = this->ToChildCellIndex(*ParentCell, MovePosition); if (ParentCell->HasChild(ChildIdx)) { uint32 ChildCellID = ParentCell->GetChildCellID(ChildIdx); const FSparsePointOctreeCell* ChildCell = &Cells[ChildCellID]; this->Insert_ToCell(InsertPointID, MovePosition, *ChildCell); } else { FSparsePointOctreeCell NewChildCell = ParentCell->MakeChildCell(ChildIdx); this->Insert_NewChildCell(InsertPointID, MovePosition, ParentCell->CellID, NewChildCell, ChildIdx); } };
838 Вызывает CellPointLists.Enumerate(ParentCell->CellID, [&](int MovePointID) { InsertToChildLocalFunc(MovePointID); })
844 Вызывает CellPointLists.Clear(ParentCell->CellID)
847 Вызывает InsertToChildLocalFunc(PointID)
```

<a id="sym-1438435"></a>

## UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand::__anon204e44cf0502

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 821 · function

```
UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand::__anon204e44cf0502(int InsertPointID)
```

Лямбда AST · строки 821–835

```
820 Захват лямбды — [this,&GetPositionFunc,ParentCell]
822 Объявляет — FVector3d MovePosition = GetPositionFunc(InsertPointID);
823 Объявляет — int ChildIdx = this->ToChildCellIndex(*ParentCell, MovePosition);
824 Если (ParentCell->HasChild(ChildIdx))
826   Объявляет — uint32 ChildCellID = ParentCell->GetChildCellID(ChildIdx);
827   Объявляет — const FSparsePointOctreeCell* ChildCell = &Cells[ChildCellID];
828   Вызывает this->Insert_ToCell(InsertPointID, MovePosition, *ChildCell)
830 Иначе
832   Объявляет — FSparsePointOctreeCell NewChildCell = ParentCell->MakeChildCell(ChildIdx);
833   Вызывает this->Insert_NewChildCell(InsertPointID, MovePosition, ParentCell->CellID, NewChildCell, ChildIdx)
```

<a id="sym-1438436"></a>

## UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand::__anon204e44cf0602

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 839 · function

```
UE::Geometry::FSparseDynamicPointOctree3::InsertPoint_DynamicExpand::__anon204e44cf0602(int MovePointID)
```

Лямбда AST · строки 839–841

```
838 Захват лямбды — [&]
840 Вызывает InsertToChildLocalFunc(MovePointID)
```

<a id="sym-1438437"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RemovePoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 854 · function

```
bool UE::Geometry::FSparseDynamicPointOctree3::RemovePoint(int32 PointID)
```

AST · строки 854–872

```
856 Если (ContainsPoint(PointID) == false)
858   Возвращает false
861 Объявляет — uint32 CellID = GetCellForPoint(PointID);
862 Если (CellID == InvalidCellID)
864   Возвращает false
867 Записывает в PointIDToCellMap[PointID] значение InvalidCellID
869 Объявляет — bool bInList = CellPointLists.Remove(CellID, PointID);
870 Вызывает checkSlow(bInList)
871 Возвращает true
```

<a id="sym-1438438"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RemovePointUnsafe

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 875 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::RemovePointUnsafe(int32 PointID)
```

AST · строки 875–883

```
877 Объявляет — uint32 CellID = PointIDToCellMap[PointID];
878 Если (CellID != InvalidCellID)
880   Записывает в PointIDToCellMap[PointID] значение InvalidCellID
881   Вызывает CellPointLists.Remove(CellID, PointID)
```

<a id="sym-1438439"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ReinsertPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 888 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ReinsertPoint(int32 PointID,const FVector3d & NewPosition)
```

AST · строки 888–906

```
890 Если (ContainsPoint(PointID))
892   Объявляет — uint32 CellID = GetCellForPoint(PointID);
893   Если (CellID != InvalidCellID)
895     Объявляет — FSparsePointOctreeCell& CurrentCell = Cells[CellID];
896     Если (CellContains(CurrentCell, NewPosition))
898       Завершает вызов без значения
904 Вызывает RemovePoint(PointID)
905 Вызывает InsertPoint(PointID, NewPosition)
```

<a id="sym-1438440"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindNearestRayCellIntersection

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 913 · function

```
double UE::Geometry::FSparseDynamicPointOctree3::FindNearestRayCellIntersection(const FSparsePointOctreeCell & Cell,const FRay3d & Ray) const
```

AST · строки 913–925

```
915 Объявляет — FAxisAlignedBox3d Box = GetCellBox(Cell);
916 Объявляет — double ray_t = TNumericLimits<double>::Max();
917 Если (FIntrRay3AxisAlignedBox3d::FindIntersection(Ray, Box, ray_t))
919   Возвращает ray_t
921 Иначе
923   Возвращает TNumericLimits<double>::Max()
```

<a id="sym-1438441"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 930 · function

```
int32 UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint(const FRay3d & Ray,TFunctionRef<double (int,const FRay3d &)> HitPointDistFunc,double MaxDistance) const
```

AST · строки 930–985

```
937 Объявляет — TArray<const FSparsePointOctreeCell*> Queue;
938 Вызывает Queue.Reserve(64)
941 Вызывает RootCells.AllocatedIteration([&](const uint32* RootCellID) { const FSparsePointOctreeCell* RootCell = &Cells[*RootCellID]; double RayHitParam = FindNearestRayCellIntersection(*RootCell, Ray); if (RayHitParam < MaxDistance) { Queue.Add(&Cells[*RootCellID]); } })
952 Объявляет — int32 HitPointID = -1;
953 Цикл с условием — while (Queue.Num() > 0)
955   Объявляет — const FSparsePointOctreeCell* CurCell = Queue.Pop(EAllowShrinking::No);
958   Вызывает CellPointLists.Enumerate(CurCell->CellID, [&](int32 PointID) { double HitDist = HitPointDistFunc(PointID, Ray); if (HitDist < MaxDistance) { MaxDistance = HitDist; HitPointID = PointID; } })
970   Цикл — for (int k = 0; k < 8; ++k)
972     Если (CurCell->HasChild(k))
974       Объявляет — const FSparsePointOctreeCell* ChildCell = &Cells[CurCell->GetChildCellID(k)];
975       Объявляет — double RayHitParam = FindNearestRayCellIntersection(*ChildCell, Ray);
976       Если (RayHitParam < MaxDistance)
978         Вызывает Queue.Add(ChildCell)
984 Возвращает HitPointID
```

<a id="sym-1438442"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint::__anon204e44cf0702

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 942 · function

```
UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint::__anon204e44cf0702(const uint32* RootCellID)
```

Лямбда AST · строки 942–949

```
941 Захват лямбды — [&]
943 Объявляет — const FSparsePointOctreeCell* RootCell = &Cells[*RootCellID];
944 Объявляет — double RayHitParam = FindNearestRayCellIntersection(*RootCell, Ray);
945 Если (RayHitParam < MaxDistance)
947   Вызывает Queue.Add(&Cells[*RootCellID])
```

<a id="sym-1438443"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint::__anon204e44cf0802

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 959 · function

```
UE::Geometry::FSparseDynamicPointOctree3::FindNearestHitPoint::__anon204e44cf0802(int32 PointID)
```

Лямбда AST · строки 959–966

```
958 Захват лямбды — [&]
960 Объявляет — double HitDist = HitPointDistFunc(PointID, Ray);
961 Если (HitDist < MaxDistance)
963   Записывает в MaxDistance значение HitDist
964   Записывает в HitPointID значение PointID
```

<a id="sym-1438444"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 994 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds(const FAxisAlignedBox3d & Bounds,const IsInRangeFn & IsInRange,const ProcessCellFn & ProcessCell) const
```

AST · строки 994–1041

```
999 Объявляет — FVector3i RootMinIndex = PointToIndex(0, Bounds.Min);
1000 Объявляет — FVector3i RootMaxIndex = PointToIndex(0, Bounds.Max);
1003 Объявляет — FAxisAlignedBox3i IndexBounds = RootCells.GetBoundsInclusive();
1004 Записывает в RootMinIndex значение Max(RootMinIndex, IndexBounds.Min)
1005 Записывает в RootMaxIndex значение Min(RootMaxIndex, IndexBounds.Max)
1008 Цикл — for (int i = 0; i < 3; ++i)
1010   Если (RootMinIndex[i] > RootMaxIndex[i])
1012     Завершает вызов без значения
1018 Объявляет — FVector3d QuerySize = FVector3d(RootMaxIndex) - FVector3d(RootMinIndex) + FVector3d::One();
1019 Если (static_cast<double>(RootCells.GetCount()) < QuerySize.X * QuerySize.Y * QuerySize.Z)
1021   Вызывает RootCells.AllocatedIteration([this, &IsInRange, &ProcessCell](const uint32* RootCellID) { const FSparsePointOctreeCell& RootCell = Cells[*RootCellID]; if (IsInRange(RootCell)) { ProcessCell(RootCell); } })
1030 Иначе
1032   Вызывает RootCells.RangeIteration(RootMinIndex, RootMaxIndex, [this, &IsInRange, &ProcessCell](uint32 RootCellID) { const FSparsePointOctreeCell& RootCell = Cells[RootCellID]; if (IsInRange(RootCell)) { ProcessCell(RootCell); } })
```

<a id="sym-1438445"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds::__anon204e44cf0902

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1022 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds::__anon204e44cf0902(const uint32* RootCellID)
```

Лямбда AST · строки 1022–1028

```
1021 Захват лямбды — [this, &IsInRange, &ProcessCell]
1023 Объявляет — const FSparsePointOctreeCell& RootCell = Cells[*RootCellID];
1024 Если (IsInRange(RootCell))
1026   Вызывает ProcessCell(RootCell)
```

<a id="sym-1438446"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds::__anon204e44cf0a02

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1033 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ForEachRootCellInBounds::__anon204e44cf0a02(uint32 RootCellID)
```

Лямбда AST · строки 1033–1039

```
1032 Захват лямбды — [this, &IsInRange, &ProcessCell]
1034 Объявляет — const FSparsePointOctreeCell& RootCell = Cells[RootCellID];
1035 Если (IsInRange(RootCell))
1037   Вызывает ProcessCell(RootCell)
```

<a id="sym-1438447"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1045 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery(const FAxisAlignedBox3d & Bounds,ArrayType & OutRootCells) const
```

AST · строки 1045–1052

```
1049 Вызывает ForEachRootCellInBounds(Bounds, [this, &Bounds](const FSparsePointOctreeCell& Cell) { return GetCellBox(Cell).Intersects(Bounds); }, [&OutRootCells](const FSparsePointOctreeCell& Cell) { OutRootCells.Add(&Cell); })
```

<a id="sym-1438448"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery::__anon204e44cf0b02

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1050 · function

```
UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery::__anon204e44cf0b02(const FSparsePointOctreeCell& Cell)
```

Лямбда AST · строки 1050–1050

```
1050 Захват лямбды — [this, &Bounds]
1050 Возвращает GetCellBox(Cell).Intersects(Bounds)
```

<a id="sym-1438449"></a>

## UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery::__anon204e44cf0c02

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1051 · function

```
UE::Geometry::FSparseDynamicPointOctree3::GatherRootCellsForRangeQuery::__anon204e44cf0c02(const FSparsePointOctreeCell& Cell)
```

Лямбда AST · строки 1051–1051

```
1051 Захват лямбды — [&OutRootCells]
1051 Вызывает OutRootCells.Add(&Cell)
```

<a id="sym-1438450"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1055 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::RangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (int)> PredicateFunc,TArray<int> & PointIDs,TArray<const FSparsePointOctreeCell * > * TempBuffer) const
```

AST · строки 1055–1097

```
1061 Объявляет — TArray<const FSparsePointOctreeCell*> InternalBuffer;
1062 Объявляет — TArray<const FSparsePointOctreeCell*>& Queue = (TempBuffer == nullptr) ? InternalBuffer : *TempBuffer;
1064 Вызывает Queue.Reset()
1065 Вызывает Queue.Reserve(128)
1067 Вызывает GatherRootCellsForRangeQuery(Bounds, Queue)
1069 Цикл с условием — while (Queue.Num() > 0)
1071   Объявляет — const FSparsePointOctreeCell* CurCell = Queue.Pop(EAllowShrinking::No);
1074   Если (CellPointLists.IsAllocated(CurCell->CellID))
1076     Вызывает CellPointLists.Enumerate(CurCell->CellID, [&](int32 PointID) { if (PredicateFunc(PointID)) { PointIDs.Add(PointID); } })
1085   Цикл — for (int k = 0; k < 8; ++k)
1087     Если (CurCell->HasChild(k))
1089       Объявляет — const FSparsePointOctreeCell* ChildCell = &Cells[CurCell->GetChildCellID(k)];
1090       Если (GetCellBox(*ChildCell).Intersects(Bounds))
1092         Вызывает Queue.Add(ChildCell)
```

<a id="sym-1438451"></a>

## UE::Geometry::FSparseDynamicPointOctree3::RangeQuery::__anon204e44cf0d02

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1077 · function

```
UE::Geometry::FSparseDynamicPointOctree3::RangeQuery::__anon204e44cf0d02(int32 PointID)
```

Лямбда AST · строки 1077–1082

```
1076 Захват лямбды — [&]
1078 Если (PredicateFunc(PointID))
1080   Вызывает PointIDs.Add(PointID)
```

<a id="sym-1438452"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1104 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (int)> PredicateFunc,TArray<int> & PointIDs,TArray<const FSparsePointOctreeCell * > * TempBuffer) const
```

AST · строки 1104–1112

```
1110 Вызывает ParallelRangeQuery(Bounds, [](const FAxisAlignedBox3d&) {return true;}, PredicateFunc, PointIDs, TempBuffer)
```

<a id="sym-1438453"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf0e02

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1110 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf0e02(const FAxisAlignedBox3d&)
```

Лямбда AST · строки 1110–1110

```
1110 Захват лямбды — []
1110 Возвращает true
```

<a id="sym-1438454"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1114 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery(const FAxisAlignedBox3d & Bounds,TFunctionRef<bool (const FAxisAlignedBox3d &)> BoundsPredicateFunc,TFunctionRef<bool (int)> PredicateFunc,TArray<int> & PointIDs,TArray<const FSparsePointOctreeCell * > * TempBuffer) const
```

AST · строки 1114–1185

```
1121 Объявляет — TArray<const FSparsePointOctreeCell*> InternalBuffer;
1122 Объявляет — TArray<const FSparsePointOctreeCell*>& ProcessRootCells = (TempBuffer == nullptr) ? InternalBuffer : *TempBuffer;
1124 Вызывает ProcessRootCells.Reset()
1125 Вызывает ProcessRootCells.Reserve(128)
1127 Объявляет — FCriticalSection OutputLock;
1129 Вызывает ForEachRootCellInBounds(Bounds, [this, &Bounds, BoundsPredicateFunc](const FSparsePointOctreeCell& Cell) { FAxisAlignedBox3d CellBox = GetCellBox(Cell); return CellBox.Intersects(Bounds) && BoundsPredicateFunc(CellBox); }, [&ProcessRootCells](const FSparsePointOctreeCell& Cell) { ProcessRootCells.Add(&Cell); })
1137 Вызывает ParallelFor(ProcessRootCells.Num(), [&](int idx) { const FSparsePointOctreeCell* RootCell = ProcessRootCells[idx]; TArray<const FSparsePointOctreeCell*, TInlineAllocator<128>> Queue; Queue.Add(RootCell); TArray<int, TInlineAllocator<256>> LocalPointIDs; while (Queue.Num() > 0) { const FSparsePointOctreeCell* CurCell = Queue.Pop(EAllowShrinking::No); // process elements CellPointLists.Enumerate(CurCell->CellID, [&](int PointID) { if (PredicateFunc(PointID)) { LocalPointIDs.Add(PointID); } }); for (int k = 0; k < 8; ++k) { if (CurCell->HasChild(k)) { const FSparsePointOctreeCell* ChildCell = &Cells[CurCell->GetChildCellID(k)]; FAxisAlignedBox3d ChildCellBox = GetCellBox(*ChildCell); if (ChildCellBox.Intersects(Bounds) && BoundsPredicateFunc(ChildCellBox)) { Queue.Add(ChildCell); } } } } if (LocalPointIDs.Num() > 0) { OutputLock.Lock(); for (int ObjID : LocalPointIDs ) { PointIDs.Add(ObjID); } OutputLock.Unlock(); } })
```

<a id="sym-1438455"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf0f02

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1131 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf0f02(const FSparsePointOctreeCell& Cell)
```

Лямбда AST · строки 1131–1134

```
1130 Захват лямбды — [this, &Bounds, BoundsPredicateFunc]
1132 Объявляет — FAxisAlignedBox3d CellBox = GetCellBox(Cell);
1133 Возвращает CellBox.Intersects(Bounds) && BoundsPredicateFunc(CellBox)
```

<a id="sym-1438456"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf1002

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1135 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf1002(const FSparsePointOctreeCell& Cell)
```

Лямбда AST · строки 1135–1135

```
1135 Захват лямбды — [&ProcessRootCells]
1135 Вызывает ProcessRootCells.Add(&Cell)
```

<a id="sym-1438457"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf1102

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1138 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf1102(int idx)
```

Лямбда AST · строки 1138–1181

```
1137 Захват лямбды — [&]
1139 Объявляет — const FSparsePointOctreeCell* RootCell = ProcessRootCells[idx];
1140 Объявляет — TArray<const FSparsePointOctreeCell*, TInlineAllocator<128>> Queue;
1141 Вызывает Queue.Add(RootCell)
1143 Объявляет — TArray<int, TInlineAllocator<256>> LocalPointIDs;
1145 Цикл с условием — while (Queue.Num() > 0)
1147   Объявляет — const FSparsePointOctreeCell* CurCell = Queue.Pop(EAllowShrinking::No);
1150   Вызывает CellPointLists.Enumerate(CurCell->CellID, [&](int PointID) { if (PredicateFunc(PointID)) { LocalPointIDs.Add(PointID); } })
1158   Цикл — for (int k = 0; k < 8; ++k)
1160     Если (CurCell->HasChild(k))
1162       Объявляет — const FSparsePointOctreeCell* ChildCell = &Cells[CurCell->GetChildCellID(k)];
1163       Объявляет — FAxisAlignedBox3d ChildCellBox = GetCellBox(*ChildCell);
1164       Если (ChildCellBox.Intersects(Bounds) && BoundsPredicateFunc(ChildCellBox))
1166         Вызывает Queue.Add(ChildCell)
1172 Если (LocalPointIDs.Num() > 0)
1174   Вызывает OutputLock.Lock()
1175   Перебор — for (int ObjID : LocalPointIDs )
1177     Вызывает PointIDs.Add(ObjID)
1179   Вызывает OutputLock.Unlock()
```

<a id="sym-1438458"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf1102::__anon204e44cf1202

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1151 · function

```
UE::Geometry::FSparseDynamicPointOctree3::ParallelRangeQuery::__anon204e44cf1102::__anon204e44cf1202(int PointID)
```

Лямбда AST · строки 1151–1156

```
1150 Захват лямбды — [&]
1152 Если (PredicateFunc(PointID))
1154   Вызывает LocalPointIDs.Add(PointID)
```

<a id="sym-1438459"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FindCurrentContainingCell

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1192 · function

```
FSparsePointOctreeCell UE::Geometry::FSparseDynamicPointOctree3::FindCurrentContainingCell(const FVector3d & Position) const
```

AST · строки 1192–1232

```
1195 Объявляет — FVector3i RootIndex = PointToIndex(0, Position);
1196 Объявляет — const uint32* RootCellID = RootCells.Get(RootIndex);
1197 Если (RootCellID == nullptr)
1199   Возвращает FSparsePointOctreeCell(0, RootIndex)
1201 Вызывает checkSlow(CellRefCounts.IsValid(*RootCellID))
1205 Объявляет — const FSparsePointOctreeCell* RootCell = &Cells[*RootCellID];
1206 Если (CellContains(*RootCell, Position) == false)
1208   Возвращает FSparsePointOctreeCell(FSparsePointOctreeCell::InvalidLevel, FVector3i::Zero())
1211 Объявляет — const FSparsePointOctreeCell* CurrentCell = RootCell;
1212 Тело цикла — do
1214   Объявляет — int ChildIdx = ToChildCellIndex(*CurrentCell, Position);
1215   Если (CurrentCell->HasChild(ChildIdx))
1217     Объявляет — int32 ChildCellID = CurrentCell->GetChildCellID(ChildIdx);
1218     Вызывает checkSlow(CellRefCounts.IsValid(ChildCellID))
1219     Объявляет — const FSparsePointOctreeCell* ChildCell = &Cells[ChildCellID];
1220     Если (CellContains(*ChildCell, Position))
1222       Записывает в CurrentCell значение ChildCell
1223       Переходит к следующей итерации — continue;
1227   Возвращает *CurrentCell
1212 Условие продолжения — (true)
1231 Возвращает FSparsePointOctreeCell(FSparsePointOctreeCell::InvalidLevel, FVector3i::Zero())
```

<a id="sym-1438460"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CheckValidity

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1236 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::CheckValidity(TFunctionRef<bool (int)> IsValidPointIDFunc,TFunctionRef<FVector3d (int)> GetPointFunc,EValidityCheckFailMode FailMode,bool bVerbose,bool bFailOnMissingPoints) const
```

AST · строки 1236–1328

```
1243 Объявляет — bool is_ok = true;
1244 Объявляет — TFunction<void(bool)> CheckOrFailF = [&](bool b) { is_ok = is_ok && b; };
1248 Если (FailMode == EValidityCheckFailMode::Check)
1250   Записывает в CheckOrFailF значение [&](bool b) { checkf(b, TEXT("FSparseDynamicPointOctree3::CheckValidity failed!")); is_ok = is_ok && b; }
1256 Иначе
1256   Если (FailMode == EValidityCheckFailMode::Ensure)
1258     Записывает в CheckOrFailF значение [&](bool b) { ensureMsgf(b, TEXT("FSparseDynamicPointOctree3::CheckValidity failed!")); is_ok = is_ok && b; }
1265 Объявляет — TArray<int> CellsAtLevels, PointsAtLevel;
1266 Вызывает CellsAtLevels.Init(0, 32)
1267 Вызывает PointsAtLevel.Init(0, 32)
1268 Объявляет — uint32 MissingPointCount = 0;
1269 Объявляет — uint8 MaxLevel = 0;
1272 Перебор — for (int32 CellID : CellRefCounts.Indices())
1274   Вызывает CellPointLists.Enumerate(CellID, [&](int32 PointID) { CheckOrFailF(IsValidPointIDFunc(PointID)); })
1280 Объявляет — uint32 NumPointIDs = PointIDToCellMap.Num();
1281 Цикл — for (uint32 PointID = 0; PointID < NumPointIDs; PointID++)
1283   Объявляет — bool IsValidPointID = IsValidPointIDFunc(PointID);
1284   Если (IsValidPointID)
1286     Объявляет — FVector3d Position = GetPointFunc(PointID);
1288     Вызывает CheckOrFailF(PointID < PointIDToCellMap.Num())
1289     Объявляет — uint32 CellID = PointIDToCellMap[PointID];
1291     Если (bFailOnMissingPoints)
1293       Вызывает CheckOrFailF(CellID != InvalidCellID)
1296     Если (CellID == InvalidCellID)
1298       Операция — MissingPointCount++
1300     Иначе
1302       Вызывает CheckOrFailF(CellRefCounts.IsValid(CellID))
1303       Объявляет — FSparsePointOctreeCell Cell = Cells[CellID];
1304       Вызывает CheckOrFailF(CellContains(Cell, Position))
1305       Вызывает CheckOrFailF(CellPointLists.Contains(CellID, PointID))
1307       Операция — PointsAtLevel[Cell.Level]++
1313 Перебор — for (int32 CellID : CellRefCounts.Indices())
1315   Объявляет — const FSparsePointOctreeCell& Cell = Cells[CellID];
1316   Операция — CellsAtLevels[Cell.Level]++
1317   Записывает в MaxLevel значение FMath::Max(MaxLevel, Cell.Level)
1320 Если (bVerbose)
1322   Вызывает UE_LOGF(LogGeometry, Warning, "FSparseDynamicPointOctree3::CheckValidity: MaxLevel %d  MissingCount %d", MaxLevel, MissingPointCount)
1323   Цикл — for (uint32 k = 0; k <= MaxLevel; ++k)
1325     Вызывает UE_LOGF(LogGeometry, Warning, "    Level %4d  Cells %4d  Points %4d", k, CellsAtLevels[k], PointsAtLevel[k])
```

<a id="sym-1438461"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1302

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1245 · function

```
UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1302(bool b)
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [&]
1246 Записывает в is_ok значение is_ok && b
```

<a id="sym-1438462"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1402

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1251 · function

```
UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1402(bool b)
```

Лямбда AST · строки 1251–1254

```
1250 Захват лямбды — [&]
1252 Вызывает checkf(b, TEXT("FSparseDynamicPointOctree3::CheckValidity failed!"))
1253 Записывает в is_ok значение is_ok && b
```

<a id="sym-1438463"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1502

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1259 · function

```
UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1502(bool b)
```

Лямбда AST · строки 1259–1262

```
1258 Захват лямбды — [&]
1260 Вызывает ensureMsgf(b, TEXT("FSparseDynamicPointOctree3::CheckValidity failed!"))
1261 Записывает в is_ok значение is_ok && b
```

<a id="sym-1438464"></a>

## UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1602

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1275 · function

```
UE::Geometry::FSparseDynamicPointOctree3::CheckValidity::__anon204e44cf1602(int32 PointID)
```

Лямбда AST · строки 1275–1277

```
1274 Захват лямбды — [&]
1276 Вызывает CheckOrFailF(IsValidPointIDFunc(PointID))
```

<a id="sym-1438465"></a>

## UE::Geometry::FSparseDynamicPointOctree3::ComputeStatistics

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1333 · function

```
void UE::Geometry::FSparseDynamicPointOctree3::ComputeStatistics(FStatistics & StatsOut) const
```

AST · строки 1333–1355

```
1335 Записывает в StatsOut.Levels значение 0
1336 Перебор — for (int32 CellID : CellRefCounts.Indices())
1338   Объявляет — const FSparsePointOctreeCell& Cell = Cells[CellID];
1339   Записывает в StatsOut.Levels значение FMath::Max(StatsOut.Levels, (int32)Cell.Level)
1341 Операция — StatsOut.Levels++
1342 Вызывает StatsOut.LevelObjCounts.Init(0, StatsOut.Levels)
1343 Вызывает StatsOut.LevelMaxObjCounts.Init(0, StatsOut.Levels)
1344 Вызывает StatsOut.LevelBoxCounts.Init(0, StatsOut.Levels)
1345 Вызывает StatsOut.LevelCellSizes.Init(0, StatsOut.Levels)
1346 Перебор — for (int32 CellID : CellRefCounts.Indices())
1348   Объявляет — const FSparsePointOctreeCell& Cell = Cells[CellID];
1349   Операция — StatsOut.LevelBoxCounts[Cell.Level]++
1350   Объявляет — int ObjCount = CellPointLists.IsAllocated(CellID) ? CellPointLists.GetCount(CellID) : 0;
1351   Обновляет StatsOut.LevelObjCounts[Cell.Level] операцией += с ObjCount
1352   Записывает в StatsOut.LevelMaxObjCounts[Cell.Level] значение FMath::Max(StatsOut.LevelMaxObjCounts[Cell.Level], ObjCount)
1353   Записывает в StatsOut.LevelCellSizes[Cell.Level] значение float(GetCellWidth(Cell.Level))
```

<a id="sym-1438466"></a>

## UE::Geometry::FSparseDynamicPointOctree3::FStatistics::ToString

Source/Runtime/GeometryCore/Public/Spatial/SparseDynamicPointOctree3.h, строка 1358 · function

```
FString UE::Geometry::FSparseDynamicPointOctree3::FStatistics::ToString() const
```

Границы Ctags · строки 1358–1368

```
1360 Объявляет — FString Result = FString::Printf( TEXT("Levels %2d\r\n"), Levels);
1362 Цикл — for (int k = 0; k < Levels; ++k)
1364   Обновляет Result операцией += с FString::Printf(TEXT("  Level %2d:  Cells %8d  Objs %8d  AvgObjs %5.3f  MaxObjs %8d  Dimension %5.5f\r\n"), k, LevelBoxCounts[k], LevelObjCounts[k], ((float)LevelObjCounts[k] / (float)LevelBoxCounts[k]), LevelMaxObjCounts[k], LevelCellSizes[k] )
1367 Возвращает Result
```

<a id="sym-1438467"></a>

## UE::Geometry::TSparseGrid2::TSparseGrid2

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 39 · function

```
UE::Geometry::TSparseGrid2::TSparseGrid2()
```

AST · строки 39–42

```
41 Записывает в Bounds значение FAxisAlignedBox2i::Empty()
```

<a id="sym-1438468"></a>

## UE::Geometry::TSparseGrid2::~TSparseGrid2

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 47 · function

```
UE::Geometry::TSparseGrid2::~TSparseGrid2()
```

Передаёт управление FreeAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FreeAll()
```

<a id="sym-1438469"></a>

## UE::Geometry::TSparseGrid2::TSparseGrid2

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 53 · prototype

```
UE::Geometry::TSparseGrid2::TSparseGrid2(const TSparseGrid2 & Other)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1438470"></a>

## UE::Geometry::TSparseGrid2::operator =

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 54 · prototype

```
TSparseGrid2 & UE::Geometry::TSparseGrid2::operator =(const TSparseGrid2 & Other)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1438471"></a>

## UE::Geometry::TSparseGrid2::TSparseGrid2

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 55 · function

```
UE::Geometry::TSparseGrid2::TSparseGrid2(TSparseGrid2 && Other)
```

AST · строки 55–58

```
55 Инициализирует — : Elements(MoveTemp(Other.Elements)), Bounds(MoveTemp(Other.Bounds))
57 Вызывает Other.Elements.Reset()
```

<a id="sym-1438472"></a>

## UE::Geometry::TSparseGrid2::operator =

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 59 · function

```
TSparseGrid2 & UE::Geometry::TSparseGrid2::operator =(TSparseGrid2 && Other)
```

Границы Ctags · строки 59–68

```
61 Если (this != &Other)
63   Записывает в Elements значение MoveTemp(Other.Elements)
64   Записывает в Bounds значение MoveTemp(Other.Bounds)
65   Вызывает Other.Elements.Reset()
67 Возвращает *this
```

<a id="sym-1438473"></a>

## UE::Geometry::TSparseGrid2::Has

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 74 · function

```
bool UE::Geometry::TSparseGrid2::Has(const FVector2i & Index) const
```

Возвращает результат Elements.Contains с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Elements.Contains(Index)
```

<a id="sym-1438474"></a>

## UE::Geometry::TSparseGrid2::Get

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 85 · function

```
const ElemType * UE::Geometry::TSparseGrid2::Get(const FVector2i & Index) const
```

Возвращает результат Elements.FindRef с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Elements.FindRef(Index)
```

<a id="sym-1438475"></a>

## UE::Geometry::TSparseGrid2::Get

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 97 · function

```
ElemType * UE::Geometry::TSparseGrid2::Get(const FVector2i & Index,bool bAllocateIfMissing)
```

AST · строки 97–109

```
99 Объявляет — ElemType* result = Elements.FindRef(Index);
100 Если (result != nullptr)
102   Возвращает result
104 Если (bAllocateIfMissing == true)
106   Возвращает Allocate(Index)
108 Возвращает nullptr
```

<a id="sym-1438476"></a>

## UE::Geometry::TSparseGrid2::Free

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 116 · function

```
bool UE::Geometry::TSparseGrid2::Free(const FVector2i & Index)
```

AST · строки 116–125

```
118 Если (Elements.Contains(Index))
120   Операция — delete Elements[Index]
121   Вызывает Elements.Remove(Index)
122   Возвращает true
124 Возвращает false
```

<a id="sym-1438477"></a>

## UE::Geometry::TSparseGrid2::FreeAll

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 130 · function

```
void UE::Geometry::TSparseGrid2::FreeAll()
```

AST · строки 130–137

```
132 Перебор — for (auto pair : Elements)
134   Операция — delete pair.Value
136 Вызывает Elements.Reset()
```

<a id="sym-1438478"></a>

## UE::Geometry::TSparseGrid2::GetCount

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 142 · function

```
int UE::Geometry::TSparseGrid2::GetCount() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Elements.Num()
```

<a id="sym-1438479"></a>

## UE::Geometry::TSparseGrid2::GetDensity

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 150 · function

```
float UE::Geometry::TSparseGrid2::GetDensity() const
```

AST · строки 150–153

```
152 Возвращает (float)Elements.Num() / (float)Bounds.Area()
```

<a id="sym-1438480"></a>

## UE::Geometry::TSparseGrid2::GetBoundsInclusive

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 158 · function

```
FAxisAlignedBox2i UE::Geometry::TSparseGrid2::GetBoundsInclusive() const
```

AST · строки 158–161

```
160 Возвращает Bounds
```

<a id="sym-1438481"></a>

## UE::Geometry::TSparseGrid2::GetDimensions

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 166 · function

```
FVector2i UE::Geometry::TSparseGrid2::GetDimensions() const
```

AST · строки 166–169

```
168 Возвращает Bounds.Diagonal() + FVector2i::One()
```

<a id="sym-1438482"></a>

## UE::Geometry::TSparseGrid2::AllocatedIteration

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 176 · function

```
void UE::Geometry::TSparseGrid2::AllocatedIteration(Func ElementFunc) const
```

AST · строки 176–182

```
178 Перебор — for (auto Pair : Elements)
180   Вызывает ElementFunc(Pair.Value)
```

<a id="sym-1438483"></a>

## UE::Geometry::TSparseGrid2::RangeIteration

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 190 · function

```
void UE::Geometry::TSparseGrid2::RangeIteration(FVector2i MinIndex,FVector2i MaxIndex,Func ElementFunc) const
```

AST · строки 190–203

```
192 Цикл — for (int32 yi = MinIndex.Y; yi <= MaxIndex.Y; ++yi)
194   Цикл — for (int32 xi = MinIndex.X; xi <= MaxIndex.X; ++xi)
196     Объявляет — const ElemType* Found = Elements.FindRef(FVector2i(xi,yi));
197     Если (Found != nullptr)
199       Вызывает ElementFunc(*Found)
```

<a id="sym-1438484"></a>

## UE::Geometry::TSparseGrid2::GetAllocatedSize

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 205 · function

```
SIZE_T UE::Geometry::TSparseGrid2::GetAllocatedSize() const
```

AST · строки 205–208

```
207 Возвращает Elements.GetAllocatedSize() + GetCount() * sizeof(ElemType)
```

<a id="sym-1438485"></a>

## UE::Geometry::TSparseGrid2::Allocate

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid2.h, строка 212 · function

```
ElemType * UE::Geometry::TSparseGrid2::Allocate(const FVector2i & index)
```

AST · строки 212–218

```
214 Объявляет — ElemType* NewElem = new ElemType();
215 Вызывает Elements.Add(index, NewElem)
216 Вызывает Bounds.Contain(index)
217 Возвращает NewElem
```

<a id="sym-1438486"></a>

## UE::Geometry::TSparseGrid3::TSparseGrid3

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 39 · function

```
UE::Geometry::TSparseGrid3::TSparseGrid3()
```

AST · строки 39–42

```
41 Записывает в Bounds значение FAxisAlignedBox3i::Empty()
```

<a id="sym-1438487"></a>

## UE::Geometry::TSparseGrid3::~TSparseGrid3

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 47 · function

```
UE::Geometry::TSparseGrid3::~TSparseGrid3()
```

Передаёт управление FreeAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает FreeAll()
```

<a id="sym-1438488"></a>

## UE::Geometry::TSparseGrid3::TSparseGrid3

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 53 · prototype

```
UE::Geometry::TSparseGrid3::TSparseGrid3(const TSparseGrid3 & Other)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1438489"></a>

## UE::Geometry::TSparseGrid3::operator =

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 54 · prototype

```
TSparseGrid3 & UE::Geometry::TSparseGrid3::operator =(const TSparseGrid3 & Other)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1438490"></a>

## UE::Geometry::TSparseGrid3::TSparseGrid3

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 55 · function

```
UE::Geometry::TSparseGrid3::TSparseGrid3(TSparseGrid3 && Other)
```

AST · строки 55–58

```
55 Инициализирует — : Elements(MoveTemp(Other.Elements)), Bounds(MoveTemp(Other.Bounds))
57 Вызывает Other.Elements.Reset()
```

<a id="sym-1438491"></a>

## UE::Geometry::TSparseGrid3::operator =

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 59 · function

```
TSparseGrid3 & UE::Geometry::TSparseGrid3::operator =(TSparseGrid3 && Other)
```

Границы Ctags · строки 59–68

```
61 Если (this != &Other)
63   Записывает в Elements значение MoveTemp(Other.Elements)
64   Записывает в Bounds значение MoveTemp(Other.Bounds)
65   Вызывает Other.Elements.Reset()
67 Возвращает *this
```

<a id="sym-1438492"></a>

## UE::Geometry::TSparseGrid3::Has

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 74 · function

```
bool UE::Geometry::TSparseGrid3::Has(const FVector3i & Index) const
```

Возвращает результат Elements.Contains с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Elements.Contains(Index)
```

<a id="sym-1438493"></a>

## UE::Geometry::TSparseGrid3::Get

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 85 · function

```
const ElemType * UE::Geometry::TSparseGrid3::Get(const FVector3i & Index) const
```

Возвращает результат Elements.FindRef с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает Elements.FindRef(Index)
```

<a id="sym-1438494"></a>

## UE::Geometry::TSparseGrid3::Get

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 97 · function

```
ElemType * UE::Geometry::TSparseGrid3::Get(const FVector3i & Index,bool bAllocateIfMissing)
```

AST · строки 97–109

```
99 Объявляет — ElemType* result = Elements.FindRef(Index);
100 Если (result != nullptr)
102   Возвращает result
104 Если (bAllocateIfMissing == true)
106   Возвращает Allocate(Index)
108 Возвращает nullptr
```

<a id="sym-1438495"></a>

## UE::Geometry::TSparseGrid3::Free

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 116 · function

```
bool UE::Geometry::TSparseGrid3::Free(const FVector3i & Index)
```

AST · строки 116–125

```
118 Если (Elements.Contains(Index))
120   Операция — delete Elements[Index]
121   Вызывает Elements.Remove(Index)
122   Возвращает true
124 Возвращает false
```

<a id="sym-1438496"></a>

## UE::Geometry::TSparseGrid3::FreeAll

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 130 · function

```
void UE::Geometry::TSparseGrid3::FreeAll()
```

AST · строки 130–137

```
132 Перебор — for (auto pair : Elements)
134   Операция — delete pair.Value
136 Вызывает Elements.Reset()
```

<a id="sym-1438497"></a>

## UE::Geometry::TSparseGrid3::GetCount

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 142 · function

```
int UE::Geometry::TSparseGrid3::GetCount() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Elements.Num()
```

<a id="sym-1438498"></a>

## UE::Geometry::TSparseGrid3::GetDensity

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 150 · function

```
float UE::Geometry::TSparseGrid3::GetDensity() const
```

AST · строки 150–153

```
152 Возвращает (float)Elements.Num() / (float)Bounds.Volume()
```

<a id="sym-1438499"></a>

## UE::Geometry::TSparseGrid3::GetBoundsInclusive

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 158 · function

```
FAxisAlignedBox3i UE::Geometry::TSparseGrid3::GetBoundsInclusive() const
```

AST · строки 158–161

```
160 Возвращает Bounds
```

<a id="sym-1438500"></a>

## UE::Geometry::TSparseGrid3::GetDimensions

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 166 · function

```
FVector3i UE::Geometry::TSparseGrid3::GetDimensions() const
```

AST · строки 166–169

```
168 Возвращает Bounds.Diagonal() + FVector3i::One()
```

<a id="sym-1438501"></a>

## UE::Geometry::TSparseGrid3::AllocatedIteration

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 176 · function

```
void UE::Geometry::TSparseGrid3::AllocatedIteration(Func ElementFunc) const
```

AST · строки 176–182

```
178 Перебор — for (auto Pair : Elements)
180   Вызывает ElementFunc(Pair.Value)
```

<a id="sym-1438502"></a>

## UE::Geometry::TSparseGrid3::RangeIteration

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 190 · function

```
void UE::Geometry::TSparseGrid3::RangeIteration(FVector3i MinIndex,FVector3i MaxIndex,Func ElementFunc) const
```

AST · строки 190–206

```
192 Цикл — for (int32 zi = MinIndex.Z; zi <= MaxIndex.Z; ++zi)
194   Цикл — for (int32 yi = MinIndex.Y; yi <= MaxIndex.Y; ++yi)
196     Цикл — for (int32 xi = MinIndex.X; xi <= MaxIndex.X; ++xi)
198       Объявляет — const ElemType* Found = Elements.FindRef(FVector3i(xi,yi,zi));
199       Если (Found != nullptr)
201         Вызывает ElementFunc(*Found)
```

<a id="sym-1438503"></a>

## UE::Geometry::TSparseGrid3::Allocate

Source/Runtime/GeometryCore/Public/Spatial/SparseGrid3.h, строка 212 · function

```
ElemType * UE::Geometry::TSparseGrid3::Allocate(const FVector3i & index)
```

AST · строки 212–218

```
214 Объявляет — ElemType* NewElem = new ElemType();
215 Вызывает Elements.Add(index, NewElem)
216 Вызывает Bounds.Contain(index)
217 Возвращает NewElem
```

<a id="sym-1438504"></a>

## UE::Geometry::ISpatial::~ISpatial

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 32 · prototype

```
UE::Geometry::ISpatial::~ISpatial()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438505"></a>

## UE::Geometry::ISpatial::SupportsPointContainment

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 37 · prototype

```
bool UE::Geometry::ISpatial::SupportsPointContainment() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438506"></a>

## UE::Geometry::ISpatial::IsInside

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 42 · prototype

```
bool UE::Geometry::ISpatial::IsInside(const FVector3d & Point) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438507"></a>

## UE::Geometry::IMeshSpatial::~IMeshSpatial

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 53 · prototype

```
UE::Geometry::IMeshSpatial::~IMeshSpatial()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438508"></a>

## UE::Geometry::IMeshSpatial::FQueryOptions::FQueryOptions

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 75 · function

```
UE::Geometry::IMeshSpatial::FQueryOptions::FQueryOptions()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1438509"></a>

## UE::Geometry::IMeshSpatial::FQueryOptions::FQueryOptions

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 76 · function

```
UE::Geometry::IMeshSpatial::FQueryOptions::FQueryOptions(TFunction<bool (int)> TriangleFilterF)
```

AST · строки 76–76

```
76 Инициализирует — : TriangleFilterF(TriangleFilterF)
76 Пустое тело функции.
```

<a id="sym-1438510"></a>

## UE::Geometry::IMeshSpatial::FQueryOptions::FQueryOptions

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 77 · function

```
UE::Geometry::IMeshSpatial::FQueryOptions::FQueryOptions(double MaxDistance,TFunction<bool (int)> TriangleFilterF=nullptr)
```

AST · строки 77–77

```
77 Инициализирует — : MaxDistance(MaxDistance), TriangleFilterF(TriangleFilterF)
77 Пустое тело функции.
```

<a id="sym-1438511"></a>

## UE::Geometry::IMeshSpatial::SupportsNearestTriangle

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 83 · prototype

```
bool UE::Geometry::IMeshSpatial::SupportsNearestTriangle() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438512"></a>

## UE::Geometry::IMeshSpatial::FindNearestTriangle

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 91 · prototype

```
int UE::Geometry::IMeshSpatial::FindNearestTriangle(const FVector3d & Point,double & NearestDistSqrOut,const FQueryOptions & Options=FQueryOptions ()) const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438513"></a>

## UE::Geometry::IMeshSpatial::SupportsTriangleRayIntersection

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 97 · prototype

```
bool UE::Geometry::IMeshSpatial::SupportsTriangleRayIntersection() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438514"></a>

## UE::Geometry::IMeshSpatial::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 104 · function

```
int UE::Geometry::IMeshSpatial::FindNearestHitTriangle(const FRay3d & Ray,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 104–110

```
106 Объявляет — double NearestT;
107 Объявляет — int TID;
108 Вызывает FindNearestHitTriangle(Ray, NearestT, TID, Options)
109 Возвращает TID
```

<a id="sym-1438515"></a>

## UE::Geometry::IMeshSpatial::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 120 · function

```
bool UE::Geometry::IMeshSpatial::FindNearestHitTriangle(const FRay3d & Ray,double & NearestT,int & TID,const FQueryOptions & Options=FQueryOptions ()) const
```

AST · строки 120–124

```
122 Объявляет — FVector3d BaryCoords;
123 Возвращает FindNearestHitTriangle(Ray, NearestT, TID, BaryCoords, Options)
```

<a id="sym-1438516"></a>

## UE::Geometry::IMeshSpatial::FindNearestHitTriangle

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 135 · prototype

```
bool UE::Geometry::IMeshSpatial::FindNearestHitTriangle(const FRay3d & Ray,double & NearestT,int & TID,FVector3d & BaryCoords,const FQueryOptions & Options=FQueryOptions ()) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438517"></a>

## UE::Geometry::IMeshSpatial::FindAllHitTriangles

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 144 · prototype

```
bool UE::Geometry::IMeshSpatial::FindAllHitTriangles(const FRay3d & Ray,TArray<MeshIntersection::FHitIntersectionResult> & OutHits,const FQueryOptions & Options=FQueryOptions ()) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438518"></a>

## UE::Geometry::IProjectionTarget::~IProjectionTarget

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 155 · prototype

```
UE::Geometry::IProjectionTarget::~IProjectionTarget()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438519"></a>

## UE::Geometry::IProjectionTarget::Project

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 162 · prototype

```
FVector3d UE::Geometry::IProjectionTarget::Project(const FVector3d & Point,int Identifier=-1)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438520"></a>

## UE::Geometry::IOrientedProjectionTarget::~IOrientedProjectionTarget

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 173 · prototype

```
UE::Geometry::IOrientedProjectionTarget::~IOrientedProjectionTarget()
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438521"></a>

## UE::Geometry::IOrientedProjectionTarget::Project

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 180 · prototype

```
FVector3d UE::Geometry::IOrientedProjectionTarget::Project(const FVector3d & Point,int Identifier=-1)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438522"></a>

## UE::Geometry::IOrientedProjectionTarget::Project

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 188 · prototype

```
FVector3d UE::Geometry::IOrientedProjectionTarget::Project(const FVector3d & Point,FVector3d & ProjectNormalOut,int Identifier=-1)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438523"></a>

## UE::Geometry::IIntersectionTarget::~IIntersectionTarget

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 199 · prototype

```
UE::Geometry::IIntersectionTarget::~IIntersectionTarget()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438524"></a>

## UE::Geometry::IIntersectionTarget::HasNormal

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 204 · prototype

```
bool UE::Geometry::IIntersectionTarget::HasNormal()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438525"></a>

## UE::Geometry::IIntersectionTarget::RayIntersect

Source/Runtime/GeometryCore/Public/Spatial/SpatialInterfaces.h, строка 212 · prototype

```
bool UE::Geometry::IIntersectionTarget::RayIntersect(const FRay3d & Ray,FVector3d & HitOut,FVector3d & HitNormalOut)
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438526"></a>

## UE::Geometry::FZOrderCurvePoints::FZOrderCurvePoints

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 38 · function

```
UE::Geometry::FZOrderCurvePoints::FZOrderCurvePoints(int32 MaxTreeDepth=10)
```

AST · строки 38–40

```
38 Инициализирует — : MaxTreeDepth(MaxTreeDepth)
39 Пустое тело функции.
```

<a id="sym-1438527"></a>

## UE::Geometry::FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 49 · prototype

```
void UE::Geometry::FZOrderCurvePoints::Compute(TArrayView<const FVector2d> Points,const FAxisAlignedBox2d & Bounds=FAxisAlignedBox2d::Empty ())
```

[Разбор связанной реализации](symbols-1434.md#sym-1434000)

Комментарий исходника

```
Compute an ordering for the input points that attempts to order points so adjacent points are close together spatially
Supports both 2D and 3D points.

@param Points				Points to re-order
@param Bounds				Optional bounding box of the points; if an empty box is passed in, it will be computed for you
```

<a id="sym-1438528"></a>

## UE::Geometry::FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 50 · prototype

```
void UE::Geometry::FZOrderCurvePoints::Compute(TArrayView<const FVector2f> Points,const FAxisAlignedBox2f & Bounds=FAxisAlignedBox2f::Empty ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434001)

<a id="sym-1438529"></a>

## UE::Geometry::FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 51 · prototype

```
void UE::Geometry::FZOrderCurvePoints::Compute(TArrayView<const FVector3d> Points,const FAxisAlignedBox3d & Bounds=FAxisAlignedBox3d::Empty ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434002)

<a id="sym-1438530"></a>

## UE::Geometry::FZOrderCurvePoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 52 · prototype

```
void UE::Geometry::FZOrderCurvePoints::Compute(TArrayView<const FVector3f> Points,const FAxisAlignedBox3f & Bounds=FAxisAlignedBox3f::Empty ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434003)

<a id="sym-1438531"></a>

## UE::Geometry::FBRIOPoints::FBRIOPoints

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 74 · function

```
UE::Geometry::FBRIOPoints::FBRIOPoints(int32 MaxTreeDepth=10)
```

AST · строки 74–76

```
74 Инициализирует — : MaxTreeDepth(MaxTreeDepth)
75 Пустое тело функции.
```

<a id="sym-1438532"></a>

## UE::Geometry::FBRIOPoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 85 · prototype

```
void UE::Geometry::FBRIOPoints::Compute(TArrayView<const FVector2d> Points,const FAxisAlignedBox2d & Bounds=FAxisAlignedBox2d::Empty (),const FRandomStream & Random=FRandomStream ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434004)

Комментарий исходника

```
Compute an ordering for the input points that attempts to order points so adjacent points are close together spatially, while still keeping the order sufficiently randomized to expect to avoid worst-case orderings for Delaunay triangulation
Supports both 2D and 3D points.

@param Points				Points to re-order
@param Bounds				Optional bounding box of the points; if an empty box is passed in, it will be computed for you
```

<a id="sym-1438533"></a>

## UE::Geometry::FBRIOPoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 86 · prototype

```
void UE::Geometry::FBRIOPoints::Compute(TArrayView<const FVector2f> Points,const FAxisAlignedBox2f & Bounds=FAxisAlignedBox2f::Empty (),const FRandomStream & Random=FRandomStream ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434005)

<a id="sym-1438534"></a>

## UE::Geometry::FBRIOPoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 87 · prototype

```
void UE::Geometry::FBRIOPoints::Compute(TArrayView<const FVector3d> Points,const FAxisAlignedBox3d & Bounds=FAxisAlignedBox3d::Empty (),const FRandomStream & Random=FRandomStream ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434006)

<a id="sym-1438535"></a>

## UE::Geometry::FBRIOPoints::Compute

Source/Runtime/GeometryCore/Public/Spatial/ZOrderCurvePoints.h, строка 88 · prototype

```
void UE::Geometry::FBRIOPoints::Compute(TArrayView<const FVector3f> Points,const FAxisAlignedBox3f & Bounds=FAxisAlignedBox3f::Empty (),const FRandomStream & Random=FRandomStream ())
```

[Разбор связанной реализации](symbols-1435.md#sym-1434007)

<a id="sym-1438536"></a>

## UE::Geometry::TSphere3::TSphere3

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 27 · prototype

```
UE::Geometry::TSphere3::TSphere3()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438537"></a>

## UE::Geometry::TSphere3::TSphere3

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 29 · function

```
UE::Geometry::TSphere3::TSphere3(const TVector<T> & CenterIn,T RadiusIn)
```

AST · строки 29–30

```
30 Инициализирует — : Center(CenterIn), Radius(RadiusIn)
30 Пустое тело функции.
```

<a id="sym-1438538"></a>

## UE::Geometry::TSphere3::Diameter

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 33 · function

```
T UE::Geometry::TSphere3::Diameter() const
```

AST · строки 33–36

```
35 Возвращает (T)2 * Radius
```

<a id="sym-1438539"></a>

## UE::Geometry::TSphere3::Circumference

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 39 · function

```
T UE::Geometry::TSphere3::Circumference() const
```

AST · строки 39–42

```
41 Возвращает (T)2 * TMathUtil<T>::Pi * Radius
```

<a id="sym-1438540"></a>

## UE::Geometry::TSphere3::Area

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 45 · function

```
T UE::Geometry::TSphere3::Area() const
```

Возвращает результат Area с аргументами Radius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Area(Radius)
```

<a id="sym-1438541"></a>

## UE::Geometry::TSphere3::Volume

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 51 · function

```
T UE::Geometry::TSphere3::Volume() const
```

Возвращает результат Volume с аргументами Radius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Volume(Radius)
```

<a id="sym-1438542"></a>

## UE::Geometry::TSphere3::Contains

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 57 · function

```
bool UE::Geometry::TSphere3::Contains(const TVector<T> & Point) const
```

AST · строки 57–61

```
59 Объявляет — T DistSqr = UE::Geometry::DistanceSquared(Center, Point);
60 Возвращает DistSqr <= Radius * Radius
```

<a id="sym-1438543"></a>

## UE::Geometry::TSphere3::Contains

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 64 · function

```
bool UE::Geometry::TSphere3::Contains(const TSphere3<T> & OtherSphere) const
```

AST · строки 64–68

```
66 Объявляет — T CenterDist = Distance(Center, OtherSphere.Center);
67 Возвращает (CenterDist + OtherSphere.Radius) <= Radius
```

<a id="sym-1438544"></a>

## UE::Geometry::TSphere3::DistanceSquared

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 74 · function

```
T UE::Geometry::TSphere3::DistanceSquared(const TVector<T> & Point) const
```

AST · строки 74–78

```
76 Объявляет — const T PosDistance = TMathUtil<T>::Max(SignedDistance(Point), (T)0);
77 Возвращает PosDistance * PosDistance
```

<a id="sym-1438545"></a>

## UE::Geometry::TSphere3::SignedDistance

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 83 · function

```
T UE::Geometry::TSphere3::SignedDistance(const TVector<T> & Point) const
```

AST · строки 83–86

```
85 Возвращает UE::Geometry::Distance(Center, Point) - Radius
```

<a id="sym-1438546"></a>

## UE::Geometry::TSphere3::Area

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 94 · function

```
T UE::Geometry::TSphere3::Area(T Radius)
```

AST · строки 94–97

```
96 Возвращает (T)(4) * TMathUtil<T>::Pi * Radius * Radius
```

<a id="sym-1438547"></a>

## UE::Geometry::TSphere3::Volume

Source/Runtime/GeometryCore/Public/SphereTypes.h, строка 100 · function

```
T UE::Geometry::TSphere3::Volume(T Radius)
```

AST · строки 100–103

```
102 Возвращает (T)(4.0 / 3.0) * TMathUtil<T>::Pi * Radius * Radius * Radius
```

<a id="sym-1438548"></a>

## UE::Geometry::Spline::FKnot::FKnot

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 38 · function

```
UE::Geometry::Spline::FKnot::FKnot()
```

AST · строки 38–42

```
39 Инициализирует — : Value(0.0f) , Multiplicity(0)
41 Пустое тело функции.
```

<a id="sym-1438549"></a>

## UE::Geometry::Spline::FKnot::FKnot

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 44 · function

```
UE::Geometry::Spline::FKnot::FKnot(float InValue,uint32 InMultiplicity)
```

AST · строки 44–48

```
45 Инициализирует — : Value(InValue) , Multiplicity(InMultiplicity)
47 Пустое тело функции.
```

<a id="sym-1438550"></a>

## UE::Geometry::Spline::FKnot::ConvertPairToFlatKnots

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 55 · function

```
TArray<float> UE::Geometry::Spline::FKnot::ConvertPairToFlatKnots(const TArray<FKnot> & PairKnots)
```

AST · строки 55–66

```
57 Объявляет — TArray<float> FlatKnots;
58 Перебор — for (const FKnot& Knot : PairKnots)
60   Цикл — for (uint32 i = 0; i < Knot.Multiplicity; ++i)
62     Вызывает FlatKnots.Add(Knot.Value)
65 Возвращает FlatKnots
```

<a id="sym-1438551"></a>

## UE::Geometry::Spline::FKnot::IsValidKnotVector

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 68 · function

```
bool UE::Geometry::Spline::FKnot::IsValidKnotVector(const TArray<FKnot> & InKnots,int32 Degree)
```

AST · строки 68–87

```
70 Объявляет — TArray<float> FlatKnots = ConvertPairToFlatKnots(InKnots);
72 Если (FlatKnots.Num() < 2 * (Degree + 1))
74   Возвращает false
78 Цикл — for (int32 i = 1; i < FlatKnots.Num(); ++i)
80   Если (FlatKnots[i] < FlatKnots[i - 1])
82     Возвращает false
86 Возвращает true
```

<a id="sym-1438552"></a>

## UE::Geometry::Spline::FKnot::operator ==

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 89 · function

```
bool UE::Geometry::Spline::FKnot::operator ==(const FKnot & Other) const
```

AST · строки 89–92

```
91 Возвращает FMath::IsNearlyEqual(Value, Other.Value) && Multiplicity == Other.Multiplicity
```

<a id="sym-1438553"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 94 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,FKnot & Knot)
```

Границы Ctags · строки 94–99

```
96 Операция — Ar << Knot.Value
97 Операция — Ar << Knot.Multiplicity
98 Возвращает Ar
```

<a id="sym-1438554"></a>

## UE::Geometry::Spline::TBSpline::TBSpline

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 140 · prototype

```
UE::Geometry::Spline::TBSpline::TBSpline()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438555"></a>

## UE::Geometry::Spline::TBSpline::~TBSpline

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 141 · prototype

```
UE::Geometry::Spline::TBSpline::~TBSpline()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438556"></a>

## UE::Geometry::Spline::TBSpline::Dump

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 153 · function

```
void UE::Geometry::Spline::TBSpline::Dump() const
```

AST · строки 153–174

```
155 Если (std::is_floating_point_v<ValueType>)
157   Вызывает UE_LOGF(LogSpline, Verbose, "Values:")
158   Цикл — for (int32 Index = 0; Index < Values.Num(); ++Index)
160     Вызывает UE_LOGF(LogSpline, Verbose, "  [%d] %f", Index, Values[Index])
163 Иначе
163   Если (THasToString<ValueType>::value)
165     Вызывает UE_LOGF(LogSpline, Verbose, "Values:")
166     Цикл — for (int32 Index = 0; Index < Values.Num(); ++Index)
168       Вызывает UE_LOGF(LogSpline, Verbose, "  [%d] %ls", Index, *Values[Index].ToString())
172 Вызывает UE_LOGF(LogSpline, Verbose, "Knots:")
173 Вызывает PrintKnotVector()
```

<a id="sym-1438557"></a>

## UE::Geometry::Spline::TBSpline::Clear

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 177 · function

```
void UE::Geometry::Spline::TBSpline::Clear()
```

AST · строки 177–181

```
179 Вызывает Values.Empty()
180 Вызывает PairKnots.Empty()
```

<a id="sym-1438558"></a>

## UE::Geometry::Spline::TBSpline::IsEqual

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 183 · function

```
bool UE::Geometry::Spline::TBSpline::IsEqual(const ISplineInterface * OtherSpline) const
```

AST · строки 183–192

```
185 Если (OtherSpline->GetTypeId() == GetTypeId())
187   Объявляет — const TBSpline* Other = static_cast<const TBSpline*>(OtherSpline);
188   Возвращает operator==(*Other)
191 Возвращает false
```

<a id="sym-1438559"></a>

## UE::Geometry::Spline::TBSpline::Serialize

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 194 · function

```
bool UE::Geometry::Spline::TBSpline::Serialize(FArchive & Ar)
```

AST · строки 194–208

```
197 Если (!TSplineInterface<ValueType>::Serialize(Ar))
199   Возвращает false
202 Операция — Ar << Values
203 Операция — Ar << PairKnots
204 Операция — Ar << bIsClosedLoop
205 Операция — Ar << bClampEnds
206 Вызывает MarkFlatKnotsCacheDirty()
207 Возвращает true
```

<a id="sym-1438560"></a>

## UE::Geometry::Spline::TBSpline::operator ==

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 210 · function

```
bool UE::Geometry::Spline::TBSpline::operator ==(const TBSpline & Other) const
```

AST · строки 210–216

```
212 Возвращает Values == Other.Values && PairKnots == Other.PairKnots && bIsClosedLoop == Other.bIsClosedLoop && bClampEnds == Other.bClampEnds
```

<a id="sym-1438561"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 218 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,TBSpline & BSpline)
```

Границы Ctags · строки 218–222

```
220 Вызывает BSpline.Serialize(Ar)
221 Возвращает Ar
```

<a id="sym-1438562"></a>

## UE::Geometry::Spline::TBSpline::GetParameterSpace

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 224 · function

```
FInterval1f UE::Geometry::Spline::TBSpline::GetParameterSpace() const
```

Возвращает результат GetKnotRange без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает GetKnotRange()
```

<a id="sym-1438563"></a>

## UE::Geometry::Spline::TBSpline::SetClosedLoop

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 229 · function

```
void UE::Geometry::Spline::TBSpline::SetClosedLoop(bool bClosed)
```

Выполняет присваивание bIsClosedLoop из bClosed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в bIsClosedLoop значение bClosed
```

<a id="sym-1438564"></a>

## UE::Geometry::Spline::TBSpline::IsClosedLoop

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 234 · function

```
bool UE::Geometry::Spline::TBSpline::IsClosedLoop() const
```

AST · строки 234–237

```
236 Возвращает bIsClosedLoop
```

<a id="sym-1438565"></a>

## UE::Geometry::Spline::TBSpline::Clone

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 239 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::TBSpline::Clone() const
```

AST · строки 239–254

```
241 Объявляет — TUniquePtr<TBSpline<ValueType, Degree>> Clone = MakeUnique<TBSpline<ValueType, Degree>>();
244 Записывает в Clone->Values значение this->Values
245 Записывает в Clone->PairKnots значение this->PairKnots
246 Записывает в Clone->bIsClosedLoop значение this->bIsClosedLoop
247 Записывает в Clone->bClampEnds значение this->bClampEnds
250 Записывает в Clone->PreInfinityMode значение this->PreInfinityMode
251 Записывает в Clone->PostInfinityMode значение this->PostInfinityMode
253 Возвращает Clone
```

<a id="sym-1438566"></a>

## UE::Geometry::Spline::TBSpline::GetNumberOfSegments

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 257 · function

```
int32 UE::Geometry::Spline::TBSpline::GetNumberOfSegments() const
```

AST · строки 257–262

```
260 Вызывает ensureAlwaysMsgf(false, TEXT("TBSpline::GetNumberOfSegments is unimplemented!"))
261 Возвращает INDEX_NONE
```

<a id="sym-1438567"></a>

## UE::Geometry::Spline::TBSpline::GetSegmentParameterRange

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 269 · function

```
FInterval1f UE::Geometry::Spline::TBSpline::GetSegmentParameterRange(int32 SegmentIndex) const
```

AST · строки 269–274

```
272 Вызывает ensureAlwaysMsgf(false, TEXT("TBSpline::GetSegmentParameterRange is unimplemented!"))
273 Возвращает FInterval1f()
```

<a id="sym-1438568"></a>

## UE::Geometry::Spline::TBSpline::EvaluateImpl

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 277 · function

```
ValueType UE::Geometry::Spline::TBSpline::EvaluateImpl(float Parameter) const
```

AST · строки 277–295

```
279 Объявляет — int32 NumValues = NumKeys();
280 Если (NumValues == 0)
280   Возвращает ValueType()
281 Если (NumValues == 1)
281   Возвращает GetValue(0)
283 Объявляет — FWindow Window;
284 Объявляет — FWindowStore Scratch;
285 Вызывает FindWindow(Parameter, Window, Scratch)
288 Если (!Math::FSplineValidation::IsValidWindow<ValueType, WindowSize>(Window) || !Math::FSplineValidation::IsValidParameter(Parameter))
291   Возвращает Math::FSplineValidation::GetDefaultValue<ValueType>()
294 Возвращает InterpolateWindow(Window, Parameter)
```

<a id="sym-1438569"></a>

## UE::Geometry::Spline::TBSpline::FindNearest

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 297 · function

```
float UE::Geometry::Spline::TBSpline::FindNearest(const ValueType & Point,float & OutSquaredDistance) const
```

AST · строки 297–300

```
299 Возвращает 0
```

<a id="sym-1438570"></a>

## UE::Geometry::Spline::TBSpline::NumKeys

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 302 · function

```
int32 UE::Geometry::Spline::TBSpline::NumKeys() const
```

Возвращает результат Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает Values.Num()
```

<a id="sym-1438571"></a>

## UE::Geometry::Spline::TBSpline::GetValue

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 307 · function

```
const ValueType & UE::Geometry::Spline::TBSpline::GetValue(int32 Idx) const
```

Возвращает результат индексирования Values значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

Границы Ctags · строки 307–310

```
309 Возвращает Values[Idx]
```

<a id="sym-1438572"></a>

## UE::Geometry::Spline::TBSpline::AddValue

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 312 · function

```
int32 UE::Geometry::Spline::TBSpline::AddValue(const ValueType & NewValue)
```

Возвращает результат Values.Add с аргументами NewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает Values.Add(NewValue)
```

<a id="sym-1438573"></a>

## UE::Geometry::Spline::TBSpline::SetValue

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 317 · function

```
bool UE::Geometry::Spline::TBSpline::SetValue(int32 Idx,const ValueType & NewValue)
```

AST · строки 317–325

```
319 Если (!Values.IsValidIndex(Idx))
321   Возвращает false
323 Записывает в Values[Idx] значение NewValue
324 Возвращает true
```

<a id="sym-1438574"></a>

## UE::Geometry::Spline::TBSpline::InsertValue

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 327 · function

```
int32 UE::Geometry::Spline::TBSpline::InsertValue(int32 Idx,const ValueType & NewValue)
```

AST · строки 327–334

```
329 Если (Idx < 0 || Idx > Values.Num())
331   Возвращает Values.Add(NewValue)
333 Возвращает Values.Insert(NewValue, Idx)
```

<a id="sym-1438575"></a>

## UE::Geometry::Spline::TBSpline::RemoveValue

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 336 · function

```
bool UE::Geometry::Spline::TBSpline::RemoveValue(int32 Index)
```

AST · строки 336–344

```
338 Если (Values.IsValidIndex(Index))
340   Вызывает Values.RemoveAt(Index)
341   Возвращает true
343 Возвращает false
```

<a id="sym-1438576"></a>

## UE::Geometry::Spline::TBSpline::SetParameter

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 347 · function

```
int32 UE::Geometry::Spline::TBSpline::SetParameter(int32 Index,float NewParameter)
```

AST · строки 347–351

```
349 Вызывает UE_LOGF(LogSpline, Warning, "SetParameter is disabled. Use Reparameterize() or a linear spline if you need manual control.")
350 Возвращает INDEX_NONE
```

<a id="sym-1438577"></a>

## UE::Geometry::Spline::TBSpline::GetParameter

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 354 · function

```
float UE::Geometry::Spline::TBSpline::GetParameter(int32 Index) const
```

AST · строки 354–366

```
356 Вызывает UpdateFlatKnotsCache()
357 Если (Index < 0 || Index + Degree >= FlatKnots.Num() - 1)
358   Возвращает 0.0f
360 Объявляет — float Sum = 0.0f;
361 Цикл — for (int j = 1; j <= Degree; ++j)
363   Обновляет Sum операцией += с FlatKnots[Index + j]
365 Возвращает Sum / static_cast<float>(Degree)
```

<a id="sym-1438578"></a>

## UE::Geometry::Spline::TBSpline::FindIndexForParameter

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 369 · function

```
int32 UE::Geometry::Spline::TBSpline::FindIndexForParameter(float Parameter,float & OutLocalParam) const
```

AST · строки 369–426

```
371 Вызывает UpdateFlatKnotsCache()
372 Объявляет — const TArray<float>& Knots = FlatKnots;
374 Если (Knots.IsEmpty())
375   Возвращает INDEX_NONE
378 Объявляет — const float FirstValidKnot = Knots[Degree];
379 Объявляет — const float LastValidKnot = Knots[Knots.Num() - Degree - 1];
382 Если (FMath::IsNearlyEqual(Parameter, LastValidKnot))
384   Записывает в OutLocalParam значение 0.0f
385   Возвращает NumKeys()
388 Иначе
388   Если (Parameter >= LastValidKnot - UE_SMALL_NUMBER)
390     Записывает в OutLocalParam значение 1.0f
391     Возвращает NumKeys() - 2
394 Если (Parameter <= FirstValidKnot + UE_SMALL_NUMBER)
396   Записывает в OutLocalParam значение 0.0f
397   Возвращает 0
402 Объявляет — int32 Span = FindKnotSpan(Parameter);
403 Если (Span < Degree || Span >= Knots.Num() - 1)
404   Возвращает INDEX_NONE
406 Объявляет — int32 Index = Span - Degree;
409 Объявляет — float SpanStart = Knots[Span];
410 Объявляет — float SpanEnd = Knots[Span + 1];
411 Объявляет — float SpanLength = SpanEnd - SpanStart;
413 Если (SpanLength < UE_SMALL_NUMBER)
416   Записывает в OutLocalParam значение (Parameter - SpanStart < SpanEnd - Parameter) ? 0.0f : 1.0f
420 Иначе
422   Записывает в OutLocalParam значение (Parameter - SpanStart) / SpanLength
425 Возвращает Index
```

<a id="sym-1438579"></a>

## UE::Geometry::Spline::TBSpline::ResetKnotVector

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 428 · function

```
void UE::Geometry::Spline::TBSpline::ResetKnotVector()
```

AST · строки 428–432

```
430 Вызывает PairKnots.Reset()
431 Вызывает FlatKnots.Reset()
```

<a id="sym-1438580"></a>

## UE::Geometry::Spline::TBSpline::GetKnotMultiplicity

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 439 · function

```
int32 UE::Geometry::Spline::TBSpline::GetKnotMultiplicity(int32 KnotIndex) const
```

AST · строки 439–447

```
441 Если (PairKnots.IsValidIndex(KnotIndex))
443   Возвращает PairKnots[KnotIndex].Multiplicity
446 Возвращает 0
```

<a id="sym-1438581"></a>

## UE::Geometry::Spline::TBSpline::GetKnotVector

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 450 · function

```
TArray<FKnot> UE::Geometry::Spline::TBSpline::GetKnotVector() const
```

AST · строки 450–453

```
452 Возвращает PairKnots
```

<a id="sym-1438582"></a>

## UE::Geometry::Spline::TBSpline::ValidateKnotVector

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 455 · function

```
bool UE::Geometry::Spline::TBSpline::ValidateKnotVector(const TArray<FKnot> & InKnots) const
```

AST · строки 455–491

```
457 Объявляет — const int32 RequiredKnots = GetExpectedNumKnots();
458 Объявляет — int32 TotalExpandedKnots = 0;
461 Перебор — for (const FKnot& Knot : InKnots)
463   Если (!ensureAlwaysMsgf(Knot.Multiplicity > 0, TEXT("Invalid knot with zero multiplicity.")))
466     Возвращает false
469   Обновляет TotalExpandedKnots операцией += с Knot.Multiplicity
472 Если (!ensureAlwaysMsgf(TotalExpandedKnots >= RequiredKnots, TEXT("Invalid knot vector size. Need %d knots, got %d."), RequiredKnots, TotalExpandedKnots))
477   Возвращает false
481 Цикл — for (int32 i = 1; i < InKnots.Num(); ++i)
483   Если (!ensureAlwaysMsgf(InKnots[i].Value >= InKnots[i - 1].Value, TEXT("Invalid knot vector: knot values must be non-decreasing.")))
486     Возвращает false
490 Возвращает true
```

<a id="sym-1438583"></a>

## UE::Geometry::Spline::TBSpline::SetKnotVector

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 498 · function

```
bool UE::Geometry::Spline::TBSpline::SetKnotVector(const TArray<FKnot> & NewKnots)
```

AST · строки 498–517

```
500 Если (!ValidateKnotVector(NewKnots))
502   Возвращает false
506 Записывает в PairKnots значение NewKnots
509 Вызывает MarkFlatKnotsCacheDirty()
511 Вызывает UE_LOGF(LogSpline, Verbose, "Set knot vector (Direct) - Points: %d, Unique Knots: %d", NumKeys(), PairKnots.Num())
514 Вызывает PrintKnotVector()
516 Возвращает true
```

<a id="sym-1438584"></a>

## UE::Geometry::Spline::TBSpline::Reparameterize

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 525 · function

```
void UE::Geometry::Spline::TBSpline::Reparameterize(EParameterizationPolicy ParameterizationPolicy)
```

AST · строки 525–557

```
527 Объявляет — const TArray<ValueType>& Points = Values;
528 Объявляет — int32 NumValues = Points.Num();
529 Если (NumValues < Degree + 1)
531   Вызывает UE_LOGF(LogSpline, Warning, "Not enough points for B-spline: %d (need >= %d)", NumValues, Degree + 1)
533   Завершает вызов без значения
536 Объявляет — const int32 KnotCount = NumValues + Degree + 1;
537 Вызывает PairKnots.Reset()
539 Выбор ветви — switch (ParameterizationPolicy)
541   Ветка EParameterizationPolicy::Uniform
542     Вызывает GenerateUniformKnots(KnotCount)
543     Выходит из ближайшего цикла или switch — break;
544   Ветка EParameterizationPolicy::ChordLength
545     Вызывает GenerateChordLengthKnots(KnotCount)
546     Выходит из ближайшего цикла или switch — break;
547   Ветка EParameterizationPolicy::Centripetal
548     Вызывает GenerateCentripetalKnots(KnotCount)
549     Выходит из ближайшего цикла или switch — break;
553 Вызывает MarkFlatKnotsCacheDirty()
555 Вызывает UE_LOGF(LogSpline, Verbose, "Updated knot vector - Points: %d, Degree: %d, Knots: %d", Points.Num(), Degree, PairKnots.Num())
```

<a id="sym-1438585"></a>

## UE::Geometry::Spline::TBSpline::SetClampedEnds

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 563 · function

```
void UE::Geometry::Spline::TBSpline::SetClampedEnds(bool bInClampEnds)
```

Выполняет присваивание bClampEnds из bInClampEnds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–566

```
565 Записывает в bClampEnds значение bInClampEnds
```

<a id="sym-1438586"></a>

## UE::Geometry::Spline::TBSpline::IsClampedEnds

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 568 · function

```
bool UE::Geometry::Spline::TBSpline::IsClampedEnds() const
```

AST · строки 568–572

```
571 Возвращает bClampEnds && !bIsClosedLoop
```

<a id="sym-1438587"></a>

## UE::Geometry::Spline::TBSpline::GetKnotRange

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 575 · function

```
FInterval1f UE::Geometry::Spline::TBSpline::GetKnotRange() const
```

AST · строки 575–583

```
577 Вызывает UpdateFlatKnotsCache()
578 Если (FlatKnots.Num() - Degree - 1 < 0)
580   Возвращает FInterval1f::Empty()
582 Возвращает FInterval1f(PairKnots[0].Value, PairKnots.Last().Value)
```

<a id="sym-1438588"></a>

## UE::Geometry::Spline::TBSpline::SetKnot

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 591 · function

```
void UE::Geometry::Spline::TBSpline::SetKnot(int32 KnotIdx,float NewValue)
```

AST · строки 591–602

```
593 Если (KnotIdx < 0 || KnotIdx >= PairKnots.Num() || PairKnots[KnotIdx].Value == NewValue)
596   Завершает вызов без значения
599 Записывает в PairKnots[KnotIdx].Value значение NewValue
601 Вызывает MarkFlatKnotsCacheDirty()
```

<a id="sym-1438589"></a>

## UE::Geometry::Spline::TBSpline::RemoveKnot

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 610 · function

```
bool UE::Geometry::Spline::TBSpline::RemoveKnot(int32 KnotIdx)
```

AST · строки 610–620

```
612 Если (KnotIdx < 0 || KnotIdx >= PairKnots.Num())
614   Возвращает false
616 Вызывает PairKnots.RemoveAt(KnotIdx)
618 Вызывает MarkFlatKnotsCacheDirty()
619 Возвращает true
```

<a id="sym-1438590"></a>

## UE::Geometry::Spline::TBSpline::SwapKnots

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 628 · function

```
void UE::Geometry::Spline::TBSpline::SwapKnots(int32 KnotIdxA,int32 KnotIdxB)
```

AST · строки 628–641

```
630 Если (KnotIdxA < 0 || KnotIdxB < 0 || KnotIdxA >= PairKnots.Num() || KnotIdxB >= PairKnots.Num())
632   Завершает вызов без значения
635 Объявляет — FKnot OldA = PairKnots[KnotIdxA];
636 Записывает в PairKnots[KnotIdxA] значение PairKnots[KnotIdxB]
637 Записывает в PairKnots[KnotIdxB] значение OldA
640 Вызывает MarkFlatKnotsCacheDirty()
```

<a id="sym-1438591"></a>

## UE::Geometry::Spline::TBSpline::InsertKnot

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 648 · function

```
int32 UE::Geometry::Spline::TBSpline::InsertKnot(FKnot InKnot)
```

AST · строки 648–676

```
652 Объявляет — int32 Low = 0;
653 Объявляет — int32 High = PairKnots.Num() - 1;
655 Цикл с условием — while (Low <= High)
657   Объявляет — const int32 Mid = Low + (High - Low) / 2;
659   Если (PairKnots[Mid].Value == InKnot.Value)
661     Вызывает UE_LOGF(LogSpline, Warning, "Knot insertion failed, knot already exists!")
662     Возвращает INDEX_NONE
664   Иначе
664     Если (PairKnots[Mid].Value < InKnot.Value)
666       Записывает в Low значение Mid + 1
668     Иначе
670       Записывает в High значение Mid - 1
674 Вызывает MarkFlatKnotsCacheDirty()
675 Возвращает PairKnots.Insert(InKnot, Low)
```

<a id="sym-1438592"></a>

## UE::Geometry::Spline::TBSpline::FValidKnotSearchParams::FValidKnotSearchParams

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 680 · prototype

```
UE::Geometry::Spline::TBSpline::FValidKnotSearchParams::FValidKnotSearchParams()
```

Явное объявление · строки 680–680

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438593"></a>

## UE::Geometry::Spline::TBSpline::FValidKnotSearchParams::FValidKnotSearchParams

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 682 · function

```
UE::Geometry::Spline::TBSpline::FValidKnotSearchParams::FValidKnotSearchParams(float InDesiredParameter)
```

AST · строки 682–685

```
683 Инициализирует — : DesiredParameter(InDesiredParameter)
684 Пустое тело функции.
```

<a id="sym-1438594"></a>

## UE::Geometry::Spline::TBSpline::FKnotSearchCache::FKnotSearchCache

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 694 · function

```
UE::Geometry::Spline::TBSpline::FKnotSearchCache::FKnotSearchCache(const TArray<FKnot> & PairKnots)
```

AST · строки 694–702

```
697 Вызывает KnotValuesSet.Reserve(PairKnots.Num())
698 Перебор — for (const FKnot& Knot : PairKnots)
700   Вызывает KnotValuesSet.Add(Param::NormalizeKey(Knot.Value))
```

<a id="sym-1438595"></a>

## UE::Geometry::Spline::TBSpline::GetNearestAvailableKnotValue

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 712 · function

```
float UE::Geometry::Spline::TBSpline::GetNearestAvailableKnotValue(const FValidKnotSearchParams & InSearchParams,const FKnotSearchCache & SearchCache) const
```

AST · строки 712–827

```
714 Объявляет — const float DesiredParameter = InSearchParams.DesiredParameter;
716 Если (!ensureAlwaysMsgf(!std::isnan(DesiredParameter), TEXT("DesiredParameter is NaN!")) || !ensureAlwaysMsgf(InSearchParams.bSearchLeft || InSearchParams.bSearchRight, TEXT("Invalid search params!")) || PairKnots.Num() == 0)
720   Возвращает DesiredParameter
724 Если (!SearchCache.KnotValuesSet.Contains(Param::NormalizeKey(DesiredParameter)))
726   Возвращает DesiredParameter
730 Объявляет — float Left = DesiredParameter;
731 Объявляет — float Right = DesiredParameter;
734 Объявляет — bool bSearchLeft = InSearchParams.bSearchLeft;
735 Объявляет — bool bSearchRight = InSearchParams.bSearchRight;
738 Объявляет — int32 StepBudget = 4096;
739 Цикл — for (;;)
741   Объявляет — bool AnyProgress = false;
743   Если (bSearchLeft)
745     Объявляет — const float NewLeft = Param::PrevDistinct(Left);
746     Если (NewLeft == Left)
748       Записывает в bSearchLeft значение false
750     Иначе
752       Записывает в Left значение NewLeft
753       Записывает в AnyProgress значение true
754       Если (!SearchCache.KnotValuesSet.Contains(Param::NormalizeKey(Left)))
756         Возвращает Left
758       Если (Left <= -std::numeric_limits<float>::max())
760         Записывает в bSearchLeft значение false
765   Если (bSearchRight)
767     Объявляет — const float NewRight = Param::NextDistinct(Right);
768     Если (NewRight == Right)
770       Записывает в bSearchRight значение false
772     Иначе
774       Записывает в Right значение NewRight
775       Записывает в AnyProgress значение true
776       Если (!SearchCache.KnotValuesSet.Contains(Param::NormalizeKey(Right)))
778         Возвращает Right
780       Если (Right >= +std::numeric_limits<float>::max())
782         Записывает в bSearchRight значение false
787   Если (!bSearchLeft && !bSearchRight)
787     Выходит из ближайшего цикла или switch — break;
788   Если (!AnyProgress)
788     Выходит из ближайшего цикла или switch — break;
790   Если (--StepBudget <= 0)
793     Вызывает ensureMsgf(false, TEXT("Step budget exhausted in GetNearestAvailableKnotValue"))
794     Выходит из ближайшего цикла или switch — break;
801 Объявляет — const float Canon = Param::NormalizeKey(DesiredParameter);
802 Объявляет — const uint32 Bits = Internal::FloatToBits(Canon);
804 Объявляет — const bool bPreferRight = (InSearchParams.bSearchRight && (!InSearchParams.bSearchLeft || ((Bits & 1u) != 0)));
808 Объявляет — float Fallback = Param::Step( DesiredParameter, bPreferRight ? Param::EDir::Right : Param::EDir::Left);
813 Объявляет — float Probe = Param::NormalizeKey(Fallback);
814 Если (SearchCache.KnotValuesSet.Contains(Probe))
817   Записывает в Fallback значение Param::Step( DesiredParameter, bPreferRight ? Param::EDir::Left : Param::EDir::Right)
821   Записывает в Probe значение Param::NormalizeKey(Fallback)
824 Вызывает ensureMsgf(!SearchCache.KnotValuesSet.Contains(Probe), TEXT("Fallback still conflicts; check knot packing logic."))
825 Возвращает Fallback
```

<a id="sym-1438596"></a>

## UE::Geometry::Spline::TBSpline::GetExpectedNumKnots

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 829 · function

```
int32 UE::Geometry::Spline::TBSpline::GetExpectedNumKnots() const
```

AST · строки 829–836

```
831 Объявляет — const int32 NumValues = NumKeys();
833 Возвращает this->IsClosedLoop() ? (NumValues + (2 * Degree) + 1) // closed loop: n + 2p + 1 : (NumValues + Degree + 1)
```

<a id="sym-1438597"></a>

## UE::Geometry::Spline::TBSpline::GenerateUniformKnots

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 842 · function

```
void UE::Geometry::Spline::TBSpline::GenerateUniformKnots(int32 KnotCount)
```

AST · строки 842–897

```
844 Вызывает PairKnots.Reset()
846 Объявляет — int32 NumPoints = NumKeys();
847 Если (this->IsClosedLoop())
853   Объявляет — const int32 n = NumPoints;
854   Объявляет — const int32 d = Degree;
855   Объявляет — const int32 NumKnots = n + 2 * d + 1;
859   Цикл — for (int32 i = 0; i < NumKnots; ++i)
862     Вызывает PairKnots.Add(FKnot(static_cast<float>(i), 1))
865 Иначе
867   Цикл — for (int32 i = 0; i < KnotCount; ++i)
869     Объявляет — float Value;
870     Если (bClampEnds)
872       Если (i <= Degree)
875         Записывает в Value значение 0.0f
877       Иначе
877         Если (i >= KnotCount - Degree - 1)
880           Записывает в Value значение static_cast<float>(KnotCount - 2 * Degree)
882         Иначе
885           Записывает в Value значение static_cast<float>(i - Degree)
888     Иначе
891       Записывает в Value значение static_cast<float>(i)
893     Вызывает PairKnots.Add(FKnot(Value, 1))
896 Вызывает MarkFlatKnotsCacheDirty()
```

<a id="sym-1438598"></a>

## UE::Geometry::Spline::TBSpline::GenerateChordLengthKnots

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 903 · function

```
void UE::Geometry::Spline::TBSpline::GenerateChordLengthKnots(int32 KnotCount)
```

AST · строки 903–1004

```
905 Объявляет — const TArray<ValueType>& Points = Values;
906 Если (Points.Num() < 2)
908   Вызывает GenerateUniformKnots(KnotCount)
909   Завершает вызов без значения
912 Объявляет — const int32 n = Points.Num();
913 Объявляет — const int32 d = Degree;
914 Объявляет — const int32 NumKnots = this->IsClosedLoop() ? (n + 2 * d + 1) : KnotCount;
917 Вызывает PairKnots.Reset()
920 Объявляет — TArray<float> Chords;
921 Вызывает Chords.Reserve(Points.Num() - 1)
922 Объявляет — float TotalLength = 0.0f;
924 Цикл — for (int32 i = 1; i < Points.Num(); ++i)
926   Объявляет — const float Length = static_cast<float>(Math::Distance(Points[i], Points[i - 1]));
927   Вызывает Chords.Add(Length)
928   Обновляет TotalLength операцией += с Length
932 Если (this->IsClosedLoop() && Points.Num() > 0)
934   Объявляет — const float ClosureLength = static_cast<float>(Math::Distance(Points[0], Points.Last()));
935   Вызывает Chords.Add(ClosureLength)
936   Обновляет TotalLength операцией += с ClosureLength
939 Если (this->IsClosedLoop())
942   Цикл — for (int32 i = 0; i < NumKnots; ++i)
944     Вызывает PairKnots.Add(FKnot(static_cast<float>(i) * TotalLength / static_cast<float>(n + d), 1))
947 Иначе
947   Если (bClampEnds)
955     Вызывает PairKnots.Add(FKnot(0.0f, Degree + 1))
959     Объявляет — const int32 NumInternalKnots = KnotCount - 2 * (Degree + 1);
960     Если (NumInternalKnots > 0)
963       Объявляет — TArray<float> Params;
964       Вызывает Params.SetNum(Points.Num())
965       Записывает в Params[0] значение 0.0f
967       Объявляет — float AccumulatedLength = 0.0f;
968       Цикл — for (int32 i = 1; i < Points.Num(); ++i)
970         Обновляет AccumulatedLength операцией += с Chords[i - 1]
971         Записывает в Params[i] значение (TotalLength > UE_SMALL_NUMBER) ? (AccumulatedLength / TotalLength) : (static_cast<float>(i) / static_cast<float>(Points.Num() - 1))
977       Цикл — for (int32 i = 0; i < NumInternalKnots; ++i)
980         Объявляет — const float t = static_cast<float>(i + 1) / static_cast<float>(NumInternalKnots + 1);
982         Объявляет — const int32 LowIndex = FMath::FloorToInt(t * static_cast<float>(Points.Num() - 1));
983         Объявляет — const int32 HighIndex = FMath::Min(LowIndex + 1, Points.Num() - 1);
984         Объявляет — const float Alpha = t * static_cast<float>(Points.Num() - 1 - LowIndex);
987         Объявляет — const float KnotValue = FMath::Lerp(Params[LowIndex], Params[HighIndex], Alpha);
988         Вызывает PairKnots.Add(FKnot(KnotValue, 1))
992     Вызывает PairKnots.Add(FKnot(1.0f, Degree + 1))
994   Иначе
997     Цикл — for (int32 i = 0; i < KnotCount; ++i)
999       Объявляет — const float Param = static_cast<float>(i) / static_cast<float>(KnotCount - 1);
1000       Вызывает PairKnots.Add(FKnot(Param * TotalLength, 1))
1003 Вызывает MarkFlatKnotsCacheDirty()
```

<a id="sym-1438599"></a>

## UE::Geometry::Spline::TBSpline::GenerateCentripetalKnots

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1011 · function

```
void UE::Geometry::Spline::TBSpline::GenerateCentripetalKnots(int32 KnotCount)
```

AST · строки 1011–1108

```
1013 Объявляет — const TArray<ValueType>& Points = Values;
1014 Если (Points.Num() < 2)
1016   Вызывает GenerateUniformKnots(KnotCount)
1017   Завершает вызов без значения
1020 Объявляет — const int32 n = Points.Num();
1021 Объявляет — const int32 d = Degree;
1022 Объявляет — const int32 NumKnots = this->IsClosedLoop() ? (n + 2 * d + 1) : KnotCount;
1025 Вызывает PairKnots.Reset()
1027 Объявляет — TArray<float> Lengths;
1028 Вызывает Lengths.Reserve(Points.Num() - 1)
1029 Объявляет — float TotalLength = 0.0f;
1031 Цикл — for (int32 i = 1; i < Points.Num(); ++i)
1034   Объявляет — const float Length = static_cast<float>(Math::CentripetalDistance(Points[i], Points[i - 1]));
1035   Вызывает Lengths.Add(Length)
1036   Обновляет TotalLength операцией += с Length
1040 Если (this->IsClosedLoop() && Points.Num() > 0)
1042   Объявляет — const float ClosureLength = static_cast<float>(Math::CentripetalDistance(Points[0], Points.Last()));
1043   Вызывает Lengths.Add(ClosureLength)
1044   Обновляет TotalLength операцией += с ClosureLength
1047 Если (this->IsClosedLoop())
1050   Цикл — for (int32 i = 0; i < NumKnots; ++i)
1052     Вызывает PairKnots.Add(FKnot(static_cast<float>(i) * TotalLength / static_cast<float>(n + d), 1))
1055 Иначе
1055   Если (bClampEnds)
1060     Вызывает PairKnots.Add(FKnot(0.0f, Degree + 1))
1063     Объявляет — const int32 NumInternalKnots = KnotCount - 2 * (Degree + 1);
1064     Если (NumInternalKnots > 0)
1067       Объявляет — TArray<float> Params;
1068       Вызывает Params.SetNum(Points.Num())
1069       Записывает в Params[0] значение 0.0f
1071       Объявляет — float AccumulatedLength = 0.0f;
1072       Цикл — for (int32 i = 1; i < Points.Num(); ++i)
1074         Обновляет AccumulatedLength операцией += с Lengths[i - 1]
1075         Записывает в Params[i] значение (TotalLength > UE_SMALL_NUMBER) ? (AccumulatedLength / TotalLength) : (static_cast<float>(i) / static_cast<float>(Points.Num() - 1))
1081       Цикл — for (int32 i = 0; i < NumInternalKnots; ++i)
1084         Объявляет — const float t = static_cast<float>(i + 1) / static_cast<float>(NumInternalKnots + 1);
1086         Объявляет — const int32 LowIndex = FMath::FloorToInt(t * static_cast<float>(Points.Num() - 1));
1087         Объявляет — const int32 HighIndex = FMath::Min(LowIndex + 1, Points.Num() - 1);
1088         Объявляет — const float Alpha = t * static_cast<float>(Points.Num() - 1 - LowIndex);
1091         Объявляет — const float KnotValue = FMath::Lerp(Params[LowIndex], Params[HighIndex], Alpha);
1092         Вызывает PairKnots.Add(FKnot(KnotValue, 1))
1096     Вызывает PairKnots.Add(FKnot(1.0f, Degree + 1))
1098   Иначе
1101     Цикл — for (int32 i = 0; i < KnotCount; ++i)
1103       Объявляет — const float Param = static_cast<float>(i) / static_cast<float>(KnotCount - 1);
1104       Вызывает PairKnots.Add(FKnot(Param * TotalLength, 1))
1107 Вызывает MarkFlatKnotsCacheDirty()
```

<a id="sym-1438600"></a>

## UE::Geometry::Spline::TBSpline::ApplyClampedKnotsMultiplicity

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1115 · function

```
void UE::Geometry::Spline::TBSpline::ApplyClampedKnotsMultiplicity()
```

AST · строки 1115–1135

```
1117 Если (PairKnots.Num() == 0)
1119   Завершает вызов без значения
1122 Если (IsClampedEnds())
1125   Записывает в PairKnots[0].Multiplicity значение Degree + 1
1126   Записывает в PairKnots.Last().Multiplicity значение Degree + 1
1128 Иначе
1130   Записывает в PairKnots[0].Multiplicity значение Degree
1131   Записывает в PairKnots.Last().Multiplicity значение Degree
1134 Вызывает MarkFlatKnotsCacheDirty()
```

<a id="sym-1438601"></a>

## UE::Geometry::Spline::TBSpline::UpdateFlatKnotsCache

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1140 · function

```
void UE::Geometry::Spline::TBSpline::UpdateFlatKnotsCache() const
```

AST · строки 1140–1147

```
1142 Если (bFlatKnotsCacheDirty)
1144   Записывает в FlatKnots значение FKnot::ConvertPairToFlatKnots(PairKnots)
1145   Записывает в bFlatKnotsCacheDirty значение false
```

<a id="sym-1438602"></a>

## UE::Geometry::Spline::TBSpline::MarkFlatKnotsCacheDirty

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1152 · function

```
void UE::Geometry::Spline::TBSpline::MarkFlatKnotsCacheDirty() const
```

Выполняет присваивание bFlatKnotsCacheDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1152–1155

```
1154 Записывает в bFlatKnotsCacheDirty значение true
```

<a id="sym-1438603"></a>

## UE::Geometry::Spline::TBSpline::PrintKnotVector

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1160 · function

```
void UE::Geometry::Spline::TBSpline::PrintKnotVector() const
```

AST · строки 1160–1174

```
1162 Объявляет — TArray<FKnot> KnotVector = GetKnotVector();
1164 Цикл — for (int32 Index = 0; Index < KnotVector.Num(); ++Index)
1166   Объявляет — const FKnot& Knot = KnotVector[Index];
1167   Вызывает UE_LOGF(LogSpline, Verbose, "  [%d] Value: %f, Multiplicity: %u", Index, Knot.Value, Knot.Multiplicity)
1170 Цикл — for (int32 j = 0; j < this->FlatKnots.Num(); ++j)
1172   Вызывает UE_LOGF(LogSpline, Verbose, "  FlatKnot[%d] = %f", j, this->FlatKnots[j])
```

<a id="sym-1438604"></a>

## UE::Geometry::Spline::TBSpline::FindKnotSpan

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1178 · function

```
int32 UE::Geometry::Spline::TBSpline::FindKnotSpan(float Parameter) const
```

AST · строки 1178–1232

```
1180 Вызывает UpdateFlatKnotsCache()
1181 Объявляет — const TArray<float>& Knots = FlatKnots;
1183 Если (Knots.Num() == 0)
1185   Возвращает 0
1188 Объявляет — const int32 NumValues = NumKeys();
1189 Если (NumValues <= 0)
1191   Вызывает UE_LOGF(LogSpline, Error, "FindKnotSpan: Not enough knots to define a valid span.")
1192   Возвращает 0
1196 Если (Parameter >= Knots.Last() - UE_SMALL_NUMBER)
1198   Возвращает NumValues - 1
1201 Если (Parameter <= Knots[Degree] + UE_SMALL_NUMBER)
1203   Возвращает Degree
1207 Объявляет — int32 Low = Degree;
1208 Объявляет — int32 High = Knots.Num() - Degree - 1;
1210 Цикл с условием — while (Low <= High)
1212   Объявляет — const int32 Mid = (Low + High) / 2;
1214   Если (Parameter >= Knots[Mid] && Parameter < Knots[Mid + 1])
1216     Возвращает Mid
1219   Если (Parameter < Knots[Mid])
1221     Записывает в High значение Mid - 1
1223   Иначе
1225     Записывает в Low значение Mid + 1
1230 Вызывает UE_LOGF(LogSpline, Warning, "Fallback in FindKnotSpan for t=%f", Parameter)
1231 Возвращает Degree
```

<a id="sym-1438605"></a>

## UE::Geometry::Spline::TBSpline::FindWindow

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1234 · function

```
void UE::Geometry::Spline::TBSpline::FindWindow(float Parameter,FWindow & OutWindow,FWindowStore & Scratch) const
```

AST · строки 1234–1269

```
1236 Записывает в OutWindow значение {}
1237 Если (NumKeys() < Degree + 1)
1239   Завершает вызов без значения
1242 Объявляет — int32 Span = FindKnotSpan(Parameter);
1244 Если (this->IsClosedLoop())
1249   Объявляет — const int32 NumPoints = NumKeys();
1250   Цикл — for (int32 i = 0; i <= Degree; ++i)
1252     Объявляет — int32 Index = (Span - Degree + i) % NumPoints;
1253     Если (Index < 0)
1253       Обновляет Index операцией += с NumPoints
1254     Записывает в OutWindow[i] значение &GetValue(Index)
1257 Иначе
1260   Цикл — for (int32 i = 0; i <= Degree; ++i)
1262     Объявляет — const int32 Index = Span - Degree + i;
1263     Если (Index >= 0 && Index < NumKeys())
1265       Записывает в OutWindow[i] значение &GetValue(Index)
```

<a id="sym-1438606"></a>

## UE::Geometry::Spline::TBSpline::InterpolateWindow

Source/Runtime/GeometryCore/Public/Splines/BSpline.h, строка 1277 · function

```
ValueType UE::Geometry::Spline::TBSpline::InterpolateWindow(TArrayView<const ValueType * const> Window,float Parameter) const
```

AST · строки 1277–1292

```
1279 Объявляет — TArray<float> Basis;
1281 Если (PairKnots.IsEmpty())
1283   Возвращает ValueType()
1286 Вызывает UpdateFlatKnotsCache()
1288 Объявляет — int32 Span = FindKnotSpan(Parameter);
1290 Вызывает Math::ComputeBSplineBasisFunctions(FlatKnots, Span, Parameter, Degree, Basis)
1291 Возвращает TSplineInterpolationPolicy<ValueType>::InterpolateWithBasis(Window, Basis)
```

<a id="sym-1438607"></a>

## UE::Geometry::Spline::FFoo::FFoo

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 35 · prototype

```
UE::Geometry::Spline::FFoo::FFoo()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438608"></a>

## UE::Geometry::Spline::FFoo::FFoo

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 38 · function

```
UE::Geometry::Spline::FFoo::FFoo(float InValue)
```

AST · строки 38–38

```
38 Инициализирует — : Value(InValue)
38 Пустое тело функции.
```

<a id="sym-1438609"></a>

## UE::Geometry::Spline::FFoo::Serialize

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 41 · function

```
bool UE::Geometry::Spline::FFoo::Serialize(FArchive & Ar)
```

AST · строки 41–45

```
43 Операция — Ar << Value
44 Возвращает true
```

<a id="sym-1438610"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 47 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,FFoo & Foo)
```

Границы Ctags · строки 47–51

```
49 Вызывает Foo.Serialize(Ar)
50 Возвращает Ar
```

<a id="sym-1438611"></a>

## UE::Geometry::Spline::FFoo::operator ==

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 53 · function

```
bool UE::Geometry::Spline::FFoo::operator ==(const FFoo & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 53–56

```
55 Возвращает Value == Other.Value
```

<a id="sym-1438612"></a>

## UE::Geometry::Spline::FFoo::operator -

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 59 · function

```
FFoo UE::Geometry::Spline::FFoo::operator -(const FFoo & Other) const
```

Возвращает результат FFoo с аргументами Value - Other.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FFoo(Value - Other.Value)
```

<a id="sym-1438613"></a>

## UE::Geometry::Spline::FFoo::operator +

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 65 · function

```
FFoo UE::Geometry::Spline::FFoo::operator +(const FFoo & Other) const
```

Возвращает результат FFoo с аргументами Value + Other.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FFoo(Value + Other.Value)
```

<a id="sym-1438614"></a>

## UE::Geometry::Spline::FFoo::operator *

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 70 · function

```
FFoo UE::Geometry::Spline::FFoo::operator *(float Scale) const
```

Возвращает результат FFoo с аргументами Value * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FFoo(Value * Scale)
```

<a id="sym-1438615"></a>

## UE::Geometry::Spline::FFoo::Size

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 77 · function

```
float UE::Geometry::Spline::FFoo::Size() const
```

Возвращает результат FMath::Abs с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FMath::Abs(Value)
```

<a id="sym-1438616"></a>

## UE::Geometry::Spline::FFoo::SizeSquared

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 83 · function

```
float UE::Geometry::Spline::FFoo::SizeSquared() const
```

AST · строки 83–86

```
85 Возвращает Value * Value
```

<a id="sym-1438617"></a>

## UE::Geometry::Spline::FFoo::Dot

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 89 · function

```
float UE::Geometry::Spline::FFoo::Dot(const FFoo & Other) const
```

AST · строки 89–92

```
91 Возвращает Value * Other.Value
```

<a id="sym-1438618"></a>

## UE::Geometry::Spline::FFoo::GetSafeNormal

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 95 · function

```
FFoo UE::Geometry::Spline::FFoo::GetSafeNormal() const
```

AST · строки 95–100

```
97 Если (FMath::IsNearlyZero(Value))
98   Возвращает FFoo(0.0f)
99 Возвращает FFoo(Value > 0.0f ? 1.0f : -1.0f)
```

<a id="sym-1438619"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 117 · function

```
FFoo UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate(TArrayView<const FFoo * const> Window,float Parameter)
```

AST · строки 117–126

```
119 Если (Window.Num() < 2)
121   Возвращает Window.Num() == 1 ? *Window[0] : FFoo()
125 Возвращает FFoo(FMath::Lerp(Window[0]->Value, Window[1]->Value, Parameter))
```

<a id="sym-1438620"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 129 · function

```
FFoo UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis(TArrayView<const FFoo * const> Window,TArrayView<const float> Basis)
```

AST · строки 129–145

```
131 Если (Window.Num() == 0 || Basis.Num() == 0)
133   Возвращает FFoo()
137 Объявляет — float Result = 0.0f;
139 Цикл — for (int32 i = 0; i < FMath::Min(Window.Num(), Basis.Num()); ++i)
141   Обновляет Result операцией += с Window[i]->Value * Basis[i]
144 Возвращает FFoo(Result)
```

<a id="sym-1438621"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 149 · function

```
FFoo UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative(TArrayView<const FFoo * const> Window,float Parameter)
```

AST · строки 149–165

```
151 Если (Order == 0)
153   Возвращает Interpolate(Window, Parameter)
157 Если (Order == 1 && Window.Num() >= 2)
160   Возвращает FFoo((Window[1]->Value - Window[0]->Value))
164 Возвращает FFoo(0.0f)
```

<a id="sym-1438622"></a>

## UE::Geometry::Spline::CreatePolyBezierWithFooAttributes

Source/Runtime/GeometryCore/Public/Splines/CustomAttributeExample.h, строка 180 · function

```
void UE::Geometry::Spline::CreatePolyBezierWithFooAttributes()
```

AST · строки 180–231

```
183 Объявляет — FPolyBezierSpline3d BaseSpline = FPolyBezierSpline3d::CreateLine( FVector(0, 0, 0), FVector(100, 100, 0) );
189 Объявляет — TMultiSpline<FPolyBezierSpline3d> Spline;
190 Записывает в Spline.GetSpline() значение BaseSpline
193 Объявляет — TBSpline<FFoo, 3>* FooSpline = Spline.CreateAttributeChannel<TBSpline<FFoo, 3>>("FooValues");
194 Если (FooSpline)
197   Вызывает FooSpline->AddValue(FFoo(0.0f))
198   Вызывает FooSpline->AddValue(FFoo(1.0f))
203 Вызывает Spline.GetSpline().AppendAnchor( FPolyBezierSpline3d::FAnchor( FVector(150, -50, 0), // In Handle FVector(200, 0, 0), // Anchor Point FVector(200, 100, 0)) // Out Handle )
210 Если (FooSpline)
212   Вызывает FooSpline->AddValue(FFoo(0.5f))
215   Объявляет — int32 NumFooValues = FooSpline->NumKeys();
216   Вызывает UE_LOGF(LogTemp, Display, "Attribute channel has %d values", NumFooValues)
219   Вызывает FooSpline->Reparameterize(EParameterizationPolicy::Uniform)
223 Цикл — for (float t = 0.0f; t <= 2.0f; t += 0.1f)
225   Объявляет — FVector Position = Spline.GetSpline().Evaluate(t);
226   Объявляет — FFoo Foo = Spline.EvaluateAttribute<FFoo>("FooValues", t);
228   Вызывает UE_LOGF(LogTemp, Display, "At t=%.1f: Position=(%.1f, %.1f, %.1f), Foo=%.2f", t, Position.X, Position.Y, Position.Z, Foo.Value)
```

<a id="sym-1438623"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 43 · function

```
T UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate(TArrayView<const T * const> Window,float Parameter)
```

AST · строки 43–58

```
45 Если (Window.Num() < 2)
47   Возвращает Window.Num() == 1 ? *Window[0] : T()
49 Если (TIsMathInterpolable<T>::value)
51   Возвращает FMath::Lerp(*Window[0], *Window[1], Parameter)
53 Иначе
56   Возвращает Parameter < 0.5f ? *Window[0] : *Window[1]
```

<a id="sym-1438624"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateCubic

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 60 · function

```
T UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateCubic(TArrayView<const T * const> Window,float Parameter)
```

AST · строки 60–91

```
62 Если (Window.Num() < 4)
65   Возвращает Interpolate(Window, Parameter)
67 Если (TIsMathInterpolable<T>::value)
70   Объявляет — const float t = Parameter;
71   Объявляет — const float OneMinusT = 1.0f - t;
72   Объявляет — const float t2 = t * t;
73   Объявляет — const float OneMinusT2 = OneMinusT * OneMinusT;
76   Объявляет — const float Basis[4] = { OneMinusT * OneMinusT2, // (1-t)³ 3.0f * t * OneMinusT2, // 3t(1-t)² 3.0f * t2 * OneMinusT, // 3t²(1-t) t * t2 // t³ };
84   Возвращает TSplineInterpolationPolicy<T>::InterpolateWithBasis(Window, Basis)
86 Иначе
89   Возвращает Parameter < 0.5f ? *Window[1] : *Window[2]
```

<a id="sym-1438625"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 94 · function

```
T UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis(TArrayView<const T * const> Window,TArrayView<const float> Basis)
```

AST · строки 94–112

```
96 Если (TIsMathInterpolable<T>::value)
98   Объявляет — T Result = T();
99   Объявляет — int32 Count = FMath::Min(Window.Num(), Basis.Num());
100   Цикл — for (int32 i = 0; i < Count; ++i)
103     Записывает в Result значение Result + (*Window[i] * Basis[i])
105   Возвращает Result
107 Иначе
110   Возвращает Window.Num() > 0 ? *Window[0] : T()
```

<a id="sym-1438626"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 116 · function

```
T UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative(TArrayView<const T * const> Window,float Parameter)
```

AST · строки 116–133

```
118 Если (Order == 0)
120   Возвращает Interpolate(Window, Parameter)
122 Если (TIsMathInterpolable<T>::value)
125   Возвращает Math::TGenericDerivativeHelper<T, Order>::Compute(Window, Parameter)
127 Иначе
131   Возвращает T()
```

<a id="sym-1438627"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 141 · function

```
int32 UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate(TArrayView<const int32 * const> Window,float Parameter)
```

AST · строки 141–159

```
143 Если (Window.Num() < 2)
145   Возвращает Window.Num() == 1 ? *Window[0] : 0
149 Если (Parameter <= 0.0f)
149   Возвращает *Window[0]
150 Если (Parameter >= 1.0f)
150   Возвращает *Window[1]
153 Объявляет — const float Start = static_cast<float>(*Window[0]);
154 Объявляет — const float End = static_cast<float>(*Window[1]);
155 Объявляет — const float Result = Start + Parameter * (End - Start);
158 Возвращает FMath::RoundToInt(Result)
```

<a id="sym-1438628"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 161 · function

```
int32 UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis(TArrayView<const int32 * const> Window,TArrayView<const float> Basis)
```

AST · строки 161–169

```
163 Объявляет — float Result = 0.0f;
164 Цикл — for (int32 i = 0; i < FMath::Min(Window.Num(), Basis.Num()); ++i)
166   Обновляет Result операцией += с static_cast<float>(*Window[i]) * Basis[i]
168 Возвращает FMath::RoundToInt(Result)
```

<a id="sym-1438629"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 173 · function

```
int32 UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative(TArrayView<const int32 * const> Window,float Parameter)
```

AST · строки 173–180

```
175 Если (Order == 0)
177   Возвращает Interpolate(Window, Parameter)
179 Возвращает Math::TGenericDerivativeHelper<int32, Order>::Compute(Window, Parameter)
```

<a id="sym-1438630"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 188 · function

```
FLinearColor UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate(TArrayView<const FLinearColor * const> Window,float Parameter)
```

AST · строки 188–197

```
190 Если (Window.Num() < 2)
192   Возвращает Window.Num() == 1 ? *Window[0] : FLinearColor()
196 Возвращает FLinearColor::LerpUsingHSV(*Window[0],*Window[1], Parameter).ToFColor(true)
```

<a id="sym-1438631"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 199 · function

```
FLinearColor UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis(TArrayView<const FLinearColor * const> Window,TArrayView<const float> Basis)
```

AST · строки 199–218

```
202 Объявляет — TArray<FLinearColor> LinearColors;
203 Вызывает LinearColors.Reserve(Window.Num())
204 Перебор — for (const FLinearColor* Color : Window)
206   Вызывает LinearColors.Add(*Color)
210 Объявляет — FLinearColor Result = FLinearColor::Black;
211 Цикл — for (int32 i = 0; i < FMath::Min(Window.Num(), Basis.Num()); ++i)
213   Обновляет Result операцией += с LinearColors[i] * Basis[i]
217 Возвращает Result
```

<a id="sym-1438632"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 222 · function

```
FLinearColor UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative(TArrayView<const FLinearColor * const> Window,float Parameter)
```

AST · строки 222–229

```
224 Если (Order == 0)
226   Возвращает Interpolate(Window, Parameter)
228 Возвращает Math::TGenericDerivativeHelper<FLinearColor, Order>::Compute(Window, Parameter)
```

<a id="sym-1438633"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 239 · function

```
TQuat UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate(TArrayView<const TQuat * const> Window,float Parameter)
```

AST · строки 239–246

```
241 Если (Window.Num() < 2)
243   Возвращает Window.Num() == 1 ? *Window[0] : TQuat::Identity
245 Возвращает TQuat::Slerp(*Window[0], *Window[1], static_cast<RealType>(Parameter))
```

<a id="sym-1438634"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateCubic

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 259 · function

```
TQuat UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateCubic(TArrayView<const TQuat * const> Window,float Alpha)
```

AST · строки 259–273

```
261 Если (Window.Num() < 4)
264   Возвращает Interpolate(Window, Alpha)
267 Возвращает TQuat::Squad( *Window[0], // P0 - start point *Window[1], // C0 - out control *Window[3], // P1 - end point *Window[2], // C1 - in control Alpha)
```

<a id="sym-1438635"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 292 · function

```
TQuat UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis(TArrayView<const TQuat * const> Window,TArrayView<const float> Basis)
```

AST · строки 292–444

```
294 Объявляет — const int32 N = FMath::Min(Window.Num(), Basis.Num());
295 Если (N <= 0)
297   Возвращает TQuat::Identity
299 Если (N == 1)
301   Объявляет — TQuat q = *Window[0];
302   Вызывает q.Normalize()
303   Возвращает q
306 Если (N == 2)
308   Объявляет — const RealType W0 = static_cast<RealType>(Basis[0]);
309   Объявляет — const RealType W1 = static_cast<RealType>(Basis[1]);
310   Объявляет — const RealType Sum = W0 + W1;
312   Если (FMath::IsNearlyEqual(Sum, static_cast<RealType>(1), static_cast<RealType>(1e-4)) && W0 >= static_cast<RealType>(0) && W1 >= static_cast<RealType>(0))
316     Объявляет — TQuat Q0 = (*Window[0]);
316     Вызывает Q0.Normalize()
317     Объявляет — TQuat Q1 = (*Window[1]);
317     Вызывает Q1.Normalize()
319     Если ((Q0 | Q1) < static_cast<RealType>(0))
321       Записывает в Q1 значение Q1 * static_cast<RealType>(-1)
324     Возвращает TQuat::Slerp(Q0, Q1, W1 / Sum)
327 Объявляет — constexpr RealType DotAntipodalCut = static_cast<RealType>(-0.95);
328 Объявляет — constexpr RealType WeightBalanceTol = static_cast<RealType>(0.05);
334 Объявляет — bool bHasAntipodalBalancedPair = false;
335 Цикл — for (int32 i = 0; i < N && !bHasAntipodalBalancedPair; ++i)
337   Цикл — for (int32 j = i + 1; j < N; ++j)
339     Объявляет — const RealType wi = static_cast<RealType>(Basis[i]);
340     Объявляет — const RealType wj = static_cast<RealType>(Basis[j]);
341     Если (wi >= static_cast<RealType>(0) && wj >= static_cast<RealType>(0))
343       Объявляет — const RealType sum = wi + wj;
344       Если (sum > static_cast<RealType>(UE_KINDA_SMALL_NUMBER))
346         Объявляет — const RealType balance = FMath::Abs(wi - wj) / sum;
347         Объявляет — TQuat qi = *Window[i];
347         Вызывает qi.Normalize()
348         Объявляет — TQuat qj = *Window[j];
348         Вызывает qj.Normalize()
349         Объявляет — const RealType dot = (qi | qj);
351         Если (dot <= DotAntipodalCut && balance <= WeightBalanceTol)
353           Записывает в bHasAntipodalBalancedPair значение true
354           Выходит из ближайшего цикла или switch — break;
366 Объявляет — TQuat Qref;
367 Объявляет — int32 RefIdx = 0;
369 Если (bHasAntipodalBalancedPair)
371   Записывает в Qref значение TQuat::Identity
373 Иначе
375   Объявляет — RealType MaxAbsW = static_cast<RealType>(0);
376   Цикл — for (int32 i = 0; i < N; ++i)
378     Объявляет — const RealType aw = FMath::Abs(static_cast<RealType>(Basis[i]));
379     Если (aw > MaxAbsW)
381       Записывает в MaxAbsW значение aw
382       Записывает в RefIdx значение i
385   Записывает в Qref значение *Window[RefIdx]
386   Вызывает Qref.Normalize()
388   Если (MaxAbsW <= static_cast<RealType>(UE_KINDA_SMALL_NUMBER))
390     Возвращает Qref
394 Объявляет — const TQuat QrefInv = Qref.Inverse();
397 Объявляет — RealType SumX = 0, SumY = 0, SumZ = 0;
398 Объявляет — RealType WeightSum = 0;
399 Объявляет — RealType WeightAbsSum = 0;
400 Объявляет — bool bAllNonNegative = true;
402 Цикл — for (int32 i = 0; i < N; ++i)
404   Объявляет — const RealType Weight = static_cast<RealType>(Basis[i]);
405   Если (FMath::IsNearlyZero(Weight))
407     Переходит к следующей итерации — continue;
409   Обновляет bAllNonNegative операцией &= с (Weight >= static_cast<RealType>(0))
411   Объявляет — TQuat Qi = (*Window[i]);
412   Вызывает Qi.Normalize()
415   Если ((Qref | Qi) < static_cast<RealType>(0))
417     Записывает в Qi значение Qi * static_cast<RealType>(-1)
421   Объявляет — const TQuat Qrel = QrefInv * Qi;
422   Объявляет — const TQuat V = Qrel.Log();
424   Обновляет SumX операцией += с Weight * V.X
425   Обновляет SumY операцией += с Weight * V.Y
426   Обновляет SumZ операцией += с Weight * V.Z
427   Обновляет WeightSum операцией += с Weight
428   Обновляет WeightAbsSum операцией += с FMath::Abs(Weight)
433 Объявляет — const RealType Norm = bAllNonNegative ? WeightSum : WeightAbsSum;
434 Если (Norm <= static_cast<RealType>(UE_KINDA_SMALL_NUMBER))
436   Возвращает Qref
440 Объявляет — const TQuat D = TQuat(SumX / Norm, SumY / Norm, SumZ / Norm, static_cast<RealType>(0)).Exp();
441 Объявляет — TQuat Result = Qref * D;
442 Вызывает Result.Normalize()
443 Возвращает Result
```

<a id="sym-1438636"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 450 · function

```
TQuat UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative(TArrayView<const TQuat * const> Window,float Parameter)
```

AST · строки 450–495

```
452 Если (Order == 0)
454   Возвращает Interpolate(Window, Parameter)
458 Если (Order == 1)
461   Объявляет — RealType base_h = static_cast<RealType>(0.01);
462   Объявляет — TQuat Q0 = Interpolate(Window, Parameter);
463   Объявляет — TQuat Q1base = Interpolate(Window, Parameter + static_cast<float>(base_h));
464   Объявляет — RealType diff = Q0.AngularDistance(Q1base);
465   Объявляет — RealType h = base_h * FMath::Clamp( diff, static_cast<RealType>(0.001), static_cast<RealType>(0.1) );
471   Объявляет — TQuat Q1 = Interpolate(Window, Parameter + static_cast<float>(h));
472   Возвращает (Q1 * Q0.Inverse()).Log() * (static_cast<RealType>(1) / h)
476 Если (Order == 2)
478   Объявляет — RealType base_h = static_cast<RealType>(0.01);
479   Объявляет — TQuat Q_m1 = Interpolate(Window, Parameter - static_cast<float>(base_h));
480   Объявляет — TQuat Q_p1 = Interpolate(Window, Parameter + static_cast<float>(base_h));
481   Объявляет — RealType diff = Q_m1.AngularDistance(Q_p1);
482   Объявляет — RealType h = base_h * FMath::Clamp( diff / static_cast<RealType>(2), static_cast<RealType>(0.001), static_cast<RealType>(0.1) );
488   Объявляет — TQuat V0 = EvaluateDerivative<1>(Window, Parameter - static_cast<float>(h));
489   Объявляет — TQuat V1 = EvaluateDerivative<1>(Window, Parameter + static_cast<float>(h));
490   Возвращает (V1 * V0.Inverse()).Log() * (static_cast<RealType>(1) / (static_cast<RealType>(2) * h))
494 Возвращает TQuat::Identity
```

<a id="sym-1438637"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 503 · function

```
FTransform UE::Geometry::Spline::TSplineInterpolationPolicy::Interpolate(TArrayView<const FTransform * const> Window,float Parameter)
```

AST · строки 503–519

```
505 Если (Window.Num() < 2)
507   Возвращает Window.Num() == 1 ? *Window[0] : FTransform::Identity
510 Объявляет — const FTransform& A = *Window[0];
511 Объявляет — const FTransform& B = *Window[1];
513 Объявляет — FTransform Result;
514 Вызывает Result.SetLocation(FMath::Lerp(A.GetLocation(), B.GetLocation(), Parameter))
515 Вызывает Result.SetRotation(FQuat::Slerp(A.GetRotation(), B.GetRotation(), Parameter))
516 Вызывает Result.SetScale3D(FMath::Lerp(A.GetScale3D(), B.GetScale3D(), Parameter))
518 Возвращает Result
```

<a id="sym-1438638"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 521 · function

```
FTransform UE::Geometry::Spline::TSplineInterpolationPolicy::InterpolateWithBasis(TArrayView<const FTransform * const> Window,TArrayView<const float> Basis)
```

AST · строки 521–560

```
524 Если (Window.Num() == 0 || Basis.Num() == 0)
526   Возвращает FTransform::Identity
530 Объявляет — FVector Location = FVector::ZeroVector;
531 Объявляет — FQuat Rotation = FQuat::Identity;
532 Объявляет — FVector Scale = FVector(1.0f);
534 Объявляет — float TotalRotWeight = 0.0f;
537 Цикл — for (int32 i = 0; i < FMath::Min(Window.Num(), Basis.Num()); ++i)
539   Объявляет — const float Weight = Basis[i];
540   Если (Weight > UE_SMALL_NUMBER)
542     Обновляет Location операцией += с Window[i]->GetLocation() * Weight
543     Обновляет Scale операцией += с Window[i]->GetScale3D() * Weight
546     Объявляет — const FQuat& Q = Window[i]->GetRotation();
547     Объявляет — const double Dot = Rotation.W * Q.W + Rotation.X * Q.X + Rotation.Y * Q.Y + Rotation.Z * Q.Z;
548     Обновляет Rotation операцией += с (Dot >= 0.0f ? Q : -Q) * Weight
549     Обновляет TotalRotWeight операцией += с Weight
554 Если (TotalRotWeight > UE_SMALL_NUMBER)
556   Вызывает Rotation.Normalize()
559 Возвращает FTransform(Rotation, Location, Scale)
```

<a id="sym-1438639"></a>

## UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 563 · function

```
FTransform UE::Geometry::Spline::TSplineInterpolationPolicy::EvaluateDerivative(TArrayView<const FTransform * const> Window,float Parameter)
```

AST · строки 563–596

```
565 Если (Order == 0)
567   Возвращает Interpolate(Window, Parameter)
571 Объявляет — TArray<FVector> Translations;
572 Объявляет — TArray<FQuat> Rotations;
573 Объявляет — TArray<FVector> Scales;
575 Вызывает Translations.SetNum(Window.Num())
576 Вызывает Rotations.SetNum(Window.Num())
577 Вызывает Scales.SetNum(Window.Num())
579 Цикл — for (int32 i = 0; i < Window.Num(); ++i)
581   Записывает в Translations[i] значение Window[i]->GetTranslation()
582   Записывает в Rotations[i] значение Window[i]->GetRotation()
583   Записывает в Scales[i] значение Window[i]->GetScale3D()
587 Объявляет — TArrayView<const FVector> TransView(Translations.GetData(), Translations.Num());
588 Объявляет — TArrayView<const FQuat> RotView(Rotations.GetData(), Rotations.Num());
589 Объявляет — TArrayView<const FVector> ScaleView(Scales.GetData(), Scales.Num());
591 Объявляет — FVector TransResult = TSplineInterpolationPolicy<FVector>::EvaluateDerivative<Order>(TransView, Parameter);
592 Объявляет — FQuat RotResult = TSplineInterpolationPolicy<FQuat>::EvaluateDerivative<Order>(RotView, Parameter);
593 Объявляет — FVector ScaleResult = TSplineInterpolationPolicy<FVector>::EvaluateDerivative<Order>(ScaleView, Parameter);
595 Возвращает FTransform(RotResult, TransResult, ScaleResult)
```

<a id="sym-1438640"></a>

## UE::Geometry::Spline::TDerivativePolicy::Compute

Source/Runtime/GeometryCore/Public/Splines/InterpolationPolicies.h, строка 604 · function

```
T UE::Geometry::Spline::TDerivativePolicy::Compute(TArrayView<const T * const> Window,float Parameter)
```

AST · строки 604–607

```
606 Возвращает TSplineInterpolationPolicy<T>::template EvaluateDerivative<Order>(Window, Parameter)
```

<a id="sym-1438641"></a>

## UE::Geometry::Spline::TLinearSpline::TLinearSpline

Source/Runtime/GeometryCore/Public/Splines/LinearSpline.h, строка 23 · function

```
UE::Geometry::Spline::TLinearSpline::TLinearSpline()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1438642"></a>

## UE::Geometry::Spline::TLinearSpline::GetParameter

Source/Runtime/GeometryCore/Public/Splines/LinearSpline.h, строка 27 · function

```
float UE::Geometry::Spline::TLinearSpline::GetParameter(int32 Index) const
```

AST · строки 27–32

```
29 Возвращает (Index >= 0 && Index + 1 < this->Knots.Num()) ? this->Knots[Index + 1] : 0.0f
```

<a id="sym-1438643"></a>

## UE::Geometry::Spline::TLinearSpline::SetParameter

Source/Runtime/GeometryCore/Public/Splines/LinearSpline.h, строка 34 · function

```
bool UE::Geometry::Spline::TLinearSpline::SetParameter(int32 Index,float NewParam)
```

AST · строки 34–47

```
36 Если (Index < 0 || Index + 1 >= this->Knots.Num())
37   Возвращает false
39 Объявляет — float Prev = (Index > 0) ? this->Knots[Index] : -FLT_MAX;
40 Объявляет — float Next = (Index + 2 < this->Knots.Num()) ? this->Knots[Index + 2] : FLT_MAX;
42 Если (NewParam < Prev || NewParam > Next)
43   Возвращает false
45 Записывает в this->Knots[Index + 1] значение NewParam
46 Возвращает true
```

<a id="sym-1438644"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::FChildSpline

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 41 · prototype

```
UE::Geometry::Spline::TMultiSpline::FChildSpline::FChildSpline()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438645"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::FChildSpline

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 44 · function

```
UE::Geometry::Spline::TMultiSpline::FChildSpline::FChildSpline(const FChildSpline & Other)
```

AST · строки 44–53

```
45 Инициализирует — : MappingRangeSpace(Other.MappingRangeSpace) , MappingRange(Other.MappingRange)
49 Если (Other.Spline)
51   Записывает в Spline значение Other.Spline->Clone()
```

<a id="sym-1438646"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::FChildSpline

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 56 · prototype

```
UE::Geometry::Spline::TMultiSpline::FChildSpline::FChildSpline(FChildSpline && Other)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438647"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::operator =

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 59 · function

```
FChildSpline & UE::Geometry::Spline::TMultiSpline::FChildSpline::operator =(const FChildSpline & Other)
```

Границы Ctags · строки 59–77

```
61 Если (this != &Other)
63   Записывает в MappingRangeSpace значение Other.MappingRangeSpace
64   Записывает в MappingRange значение Other.MappingRange
67   Если (Other.Spline)
69     Записывает в Spline значение Other.Spline->Clone()
71   Иначе
73     Вызывает Spline.Reset()
76 Возвращает *this
```

<a id="sym-1438648"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::operator =

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 80 · prototype

```
FChildSpline & UE::Geometry::Spline::TMultiSpline::FChildSpline::operator =(FChildSpline && Other)
```

Явное объявление · строки 80–80

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1438649"></a>

## UE::Geometry::Spline::TMultiSpline::operator <<

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 82 · function

```
FArchive & UE::Geometry::Spline::TMultiSpline::operator <<(FArchive & Ar,FChildSpline & Child)
```

Границы Ctags · строки 82–86

```
84 Вызывает Child.Serialize(Ar)
85 Возвращает Ar
```

<a id="sym-1438650"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::Serialize

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 88 · function

```
bool UE::Geometry::Spline::TMultiSpline::FChildSpline::Serialize(FArchive & Ar)
```

AST · строки 88–117

```
90 Операция — Ar << MappingRangeSpace
91 Операция — Ar << MappingRange.Min
92 Операция — Ar << MappingRange.Max
95 Если (Ar.IsLoading())
97   Объявляет — FSplineTypeId::IdType TypeId;
101   Объявляет — const int64 Pos = Ar.Tell();
103   Объявляет — int32 Version;
104   Операция — Ar << Version
105   Операция — Ar << TypeId
107   Вызывает Ar.Seek(Pos)
109   Записывает в Spline значение FSplineTypeRegistry::CreateSpline(TypeId)
111   Вызывает ensureAlways(Spline)
114 Операция — Ar << *Spline
116 Возвращает true
```

<a id="sym-1438651"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::MapParameterToChildSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 119 · function

```
float UE::Geometry::Spline::TMultiSpline::FChildSpline::MapParameterToChildSpace(float ParentParameter,const FInterval1f & ParentSpace) const
```

AST · строки 119–137

```
121 Если (!Spline)
123   Возвращает 0.f
126 Если (FInterval1f ChildSpace = Spline->GetParameterSpace(); !ChildSpace.IsEmpty())
128   Объявляет — FInterval1f MappedParentRange = GetParentSpaceRange(ParentSpace);
130   Объявляет — float T = MappedParentRange.GetUnclampedT(ParentParameter);
131   Возвращает ChildSpace.Interpolate(T)
133 Иначе
135   Возвращает 0.f
```

<a id="sym-1438652"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::MapParameterFromChildSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 139 · function

```
float UE::Geometry::Spline::TMultiSpline::FChildSpline::MapParameterFromChildSpace(float ChildParameter,const FInterval1f & ParentSpace) const
```

AST · строки 139–157

```
141 Если (!Spline)
143   Возвращает 0.f
146 Если (FInterval1f ChildSpace = Spline->GetParameterSpace(); !ChildSpace.IsEmpty())
148   Объявляет — FInterval1f MappedParentRange = GetParentSpaceRange(ParentSpace);
150   Объявляет — float T = ChildSpace.GetUnclampedT(ChildParameter);
151   Возвращает MappedParentRange.Interpolate(T)
153 Иначе
155   Возвращает 0.f
```

<a id="sym-1438653"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::GetParentSpaceRange

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 159 · function

```
FInterval1f UE::Geometry::Spline::TMultiSpline::FChildSpline::GetParentSpaceRange(const FInterval1f & ParentSpace) const
```

AST · строки 159–172

```
161 Выбор ветви — switch(MappingRangeSpace)
163   Ветка EMappingRangeSpace::Normalized
164     Возвращает FInterval1f(ParentSpace.Interpolate(MappingRange.Min), ParentSpace.Interpolate(MappingRange.Max))
166   Ветка EMappingRangeSpace::Parent
167     Возвращает MappingRange
169   Ветка default
170     Возвращает FInterval1f::Empty()
```

<a id="sym-1438654"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::GetMappingRangeSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 174 · function

```
EMappingRangeSpace UE::Geometry::Spline::TMultiSpline::FChildSpline::GetMappingRangeSpace() const
```

AST · строки 174–177

```
176 Возвращает MappingRangeSpace
```

<a id="sym-1438655"></a>

## UE::Geometry::Spline::TMultiSpline::FChildSpline::SetMappingRangeSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 179 · function

```
void UE::Geometry::Spline::TMultiSpline::FChildSpline::SetMappingRangeSpace(EMappingRangeSpace InMappingRangeSpace,const FInterval1f & ParentSpace)
```

AST · строки 179–201

```
181 Если (MappingRangeSpace == InMappingRangeSpace)
183   Завершает вызов без значения
186 Выбор ветви — switch(InMappingRangeSpace)
188   Ветка EMappingRangeSpace::Normalized
189     Записывает в MappingRange значение FInterval1f(ParentSpace.GetT(MappingRange.Min), ParentSpace.GetT(MappingRange.Max))
190     Выходит из ближайшего цикла или switch — break;
192   Ветка EMappingRangeSpace::Parent
193     Записывает в MappingRange значение FInterval1f(ParentSpace.Interpolate(MappingRange.Min), ParentSpace.Interpolate(MappingRange.Max))
194     Выходит из ближайшего цикла или switch — break;
196   Ветка default
197     Выходит из ближайшего цикла или switch — break;
200 Записывает в MappingRangeSpace значение InMappingRangeSpace
```

<a id="sym-1438656"></a>

## UE::Geometry::Spline::TMultiSpline::GetStaticTypeId

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 213 · function

```
const FSplineTypeId::IdType & UE::Geometry::Spline::TMultiSpline::GetStaticTypeId()
```

Границы Ctags · строки 213–219

```
215 Объявляет — static const FSplineTypeId::IdType CachedTypeId = FSplineTypeId::GenerateTypeId(*GetSplineTypeName(), *TSplineValueTypeTraits<ValueType>::Name);
218 Возвращает CachedTypeId
```

<a id="sym-1438657"></a>

## UE::Geometry::Spline::TMultiSpline::GetTypeId

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 221 · function

```
FSplineTypeId::IdType UE::Geometry::Spline::TMultiSpline::GetTypeId() const
```

Возвращает результат GetStaticTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает GetStaticTypeId()
```

<a id="sym-1438658"></a>

## UE::Geometry::Spline::TMultiSpline::GetSplineTypeName

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 226 · function

```
FString UE::Geometry::Spline::TMultiSpline::GetSplineTypeName()
```

AST · строки 226–229

```
228 Возвращает FString::Printf(TEXT("MultiSpline.%s"), *SplineType::GetSplineTypeName())
```

<a id="sym-1438659"></a>

## UE::Geometry::Spline::TMultiSpline::GetImplementationName

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 231 · function

```
FString UE::Geometry::Spline::TMultiSpline::GetImplementationName() const
```

Возвращает результат GetSplineTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает GetSplineTypeName()
```

<a id="sym-1438660"></a>

## UE::Geometry::Spline::TMultiSpline::GetSpline

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 236 · function

```
SplineType & UE::Geometry::Spline::TMultiSpline::GetSpline()
```

Границы Ctags · строки 236–236

```
236 Возвращает TSplineWrapper<SPLINETYPE>::InternalSpline
```

<a id="sym-1438661"></a>

## UE::Geometry::Spline::TMultiSpline::GetSpline

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 237 · function

```
const SplineType & UE::Geometry::Spline::TMultiSpline::GetSpline() const
```

Границы Ctags · строки 237–237

```
237 Возвращает TSplineWrapper<SPLINETYPE>::InternalSpline
```

<a id="sym-1438662"></a>

## UE::Geometry::Spline::TMultiSpline::operator ==

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 239 · function

```
bool UE::Geometry::Spline::TMultiSpline::operator ==(const TMultiSpline<SplineType> & Other) const
```

AST · строки 239–271

```
241 Если (GetSpline() != Other.GetSpline())
243   Возвращает false
246 Объявляет — TArray<FName> AttributeNames = GetAllAttributeChannelNames();
247 Объявляет — TArray<FName> OtherAttributeNames = Other.GetAllAttributeChannelNames();
249 Если (AttributeNames.Num() != OtherAttributeNames.Num())
251   Возвращает false
254 Перебор — for (FName& Name : AttributeNames)
256   Если (!OtherAttributeNames.Contains(Name))
258     Возвращает false
261   Объявляет — const ISplineInterface* Child = Children[Name].Spline.Get();
262   Объявляет — const ISplineInterface* OtherChild = Other.Children[Name].Spline.Get();
264   Если (!Child || !OtherChild || !Child->IsEqual(OtherChild))
266     Возвращает false
270 Возвращает true
```

<a id="sym-1438663"></a>

## UE::Geometry::Spline::TMultiSpline::Clear

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 273 · function

```
void UE::Geometry::Spline::TMultiSpline::Clear()
```

AST · строки 273–281

```
275 Вызывает TSplineWrapper<SPLINETYPE>::Clear()
277 Перебор — for (const FName& Name : GetAllAttributeChannelNames())
279   Вызывает ClearAttributeChannel(Name)
```

<a id="sym-1438664"></a>

## UE::Geometry::Spline::TMultiSpline::IsEqual

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 283 · function

```
bool UE::Geometry::Spline::TMultiSpline::IsEqual(const ISplineInterface * OtherSpline) const
```

AST · строки 283–292

```
285 Если (OtherSpline->GetTypeId() == GetTypeId())
287   Объявляет — const TMultiSpline* Other = static_cast<const TMultiSpline*>(OtherSpline);
288   Возвращает operator==(*Other)
291 Возвращает false
```

<a id="sym-1438665"></a>

## UE::Geometry::Spline::TMultiSpline::Serialize

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 294 · function

```
bool UE::Geometry::Spline::TMultiSpline::Serialize(FArchive & Ar)
```

AST · строки 294–304

```
296 Если (!TSplineWrapper<SPLINETYPE>::Serialize(Ar))
298   Возвращает false
301 Операция — Ar << Children
303 Возвращает true
```

<a id="sym-1438666"></a>

## UE::Geometry::Spline::TMultiSpline::GetTypedAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 314 · function

```
ImplType * UE::Geometry::Spline::TMultiSpline::GetTypedAttributeChannel(FName Name) const
```

AST · строки 314–337

```
316 Если (const FChildSpline* ExistingChannel = Children.Find(Name))
318   Если (ExistingChannel->Spline.IsValid())
321     Объявляет — const FString RequestedImplName = ImplType::GetSplineTypeName();
322     Объявляет — const FString ExistingImplName = ExistingChannel->Spline->GetImplementationName();
325     Если (RequestedImplName == ExistingImplName)
328       Возвращает static_cast<ImplType*>(ExistingChannel->Spline.Get())
332     Вызывает UE_LOGF(LogSpline, Warning, "Failed to fetch attribute channel '%ls': Channel exists with implementation type '%ls', but requested type is '%ls'.", *Name.ToString(), *ExistingImplName, *RequestedImplName)
336 Возвращает nullptr
```

<a id="sym-1438667"></a>

## UE::Geometry::Spline::TMultiSpline::GetAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 345 · function

```
TSplineInterface<AttrType> * UE::Geometry::Spline::TMultiSpline::GetAttributeChannel(FName Name) const
```

AST · строки 345–366

```
347 Если (const FChildSpline* ExistingChannel = Children.Find(Name))
349   Если (ExistingChannel->Spline.IsValid())
351     Объявляет — const FString TypeName = TSplineValueTypeTraits<AttrType>::Name;
352     Объявляет — const FString ExistingTypeName = ExistingChannel->Spline->GetValueTypeName();
354     Если (TypeName == ExistingTypeName)
356       Возвращает static_cast<TSplineInterface<AttrType>*>(ExistingChannel->Spline.Get())
360     Вызывает UE_LOGF(LogSpline, Warning, "Failed to fetch attribute channel '%ls': Channel already exists with type '%ls', but requested type is '%ls'.", *Name.ToString(), *ExistingTypeName, *TypeName)
365 Возвращает nullptr
```

<a id="sym-1438668"></a>

## UE::Geometry::Spline::TMultiSpline::GetAllAttributeChannelNames

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 372 · function

```
TArray<FName> UE::Geometry::Spline::TMultiSpline::GetAllAttributeChannelNames() const
```

AST · строки 372–377

```
374 Объявляет — TArray<FName> ChannelNames;
375 Вызывает Children.GetKeys(ChannelNames)
376 Возвращает ChannelNames
```

<a id="sym-1438669"></a>

## UE::Geometry::Spline::TMultiSpline::GetAttributeChannelNamesOfType

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 386 · function

```
TArray<FName> UE::Geometry::Spline::TMultiSpline::GetAttributeChannelNamesOfType() const
```

AST · строки 386–401

```
388 Объявляет — TArray<FName> ChannelNames;
389 Объявляет — const FName TypeName = TSplineValueTypeTraits<AttrType>::Name;
391 Перебор — for (auto& Pair : Children)
393   Если (Pair.Value.Spline.IsValid() && Pair.Value.Spline->GetValueTypeName() == TypeName)
396     Вызывает ChannelNames.Add(Pair.Key)
400 Возвращает ChannelNames
```

<a id="sym-1438670"></a>

## UE::Geometry::Spline::TMultiSpline::RemoveAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 409 · function

```
bool UE::Geometry::Spline::TMultiSpline::RemoveAttributeChannel(const FName & Name)
```

AST · строки 409–412

```
411 Возвращает Children.Remove(Name) > 0
```

<a id="sym-1438671"></a>

## UE::Geometry::Spline::TMultiSpline::CloneAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 423 · function

```
bool UE::Geometry::Spline::TMultiSpline::CloneAttributeChannel(const FName & SourceName,const FName & DestName)
```

AST · строки 423–477

```
426 Если (Children.Contains(DestName))
428   Вызывает UE_LOGF(LogSpline, Warning, "Cannot clone channel: Destination channel '%ls' already exists.", *DestName.ToString())
430   Возвращает false
434 Объявляет — TSplineInterface<AttrType>* SourceChannel = GetAttributeChannel<AttrType>(SourceName);
435 Если (!SourceChannel)
437   Вызывает UE_LOGF(LogSpline, Warning, "Cannot clone channel: Source channel '%ls' not found or type mismatch.", *SourceName.ToString())
439   Возвращает false
443 Объявляет — const FString ImplName = SourceChannel->GetImplementationName();
446 Если (!CreateAttributeChannelInternal<AttrType>(DestName, ImplName))
448   Вызывает UE_LOGF(LogSpline, Error, "Failed to create destination channel '%ls'.", *DestName.ToString())
450   Возвращает false
454 Объявляет — TSplineInterface<AttrType>* DestChannel = GetAttributeChannel<AttrType>(DestName);
455 Если (!DestChannel)
458   Вызывает UE_LOGF(LogSpline, Error, "Internal error: Unable to retrieve just-created channel '%ls'.", *DestName.ToString())
460   Возвращает false
465 Объявляет — TUniquePtr<ISplineInterface> ClonedSpline = SourceChannel->Clone();
468 Объявляет — FChildSpline& DestChild = Children[DestName];
469 Записывает в DestChild.Spline значение MoveTemp(ClonedSpline)
472 Объявляет — const FChildSpline& SourceChild = *Children.Find(SourceName);
473 Записывает в DestChild.MappingRange значение SourceChild.MappingRange
474 Записывает в DestChild.MappingRangeSpace значение SourceChild.MappingRangeSpace
476 Возвращает true
```

<a id="sym-1438672"></a>

## UE::Geometry::Spline::TMultiSpline::MapParameterToChildSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 485 · function

```
float UE::Geometry::Spline::TMultiSpline::MapParameterToChildSpace(FName Name,float Parameter) const
```

AST · строки 485–493

```
487 Если (const FChildSpline* Child = Children.Find(Name))
489   Возвращает Child->MapParameterToChildSpace(Parameter, GetSpline().GetParameterSpace())
492 Возвращает 0.f
```

<a id="sym-1438673"></a>

## UE::Geometry::Spline::TMultiSpline::MapParameterFromChildSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 501 · function

```
float UE::Geometry::Spline::TMultiSpline::MapParameterFromChildSpace(FName Name,float Parameter) const
```

AST · строки 501–509

```
503 Если (const FChildSpline* Child = Children.Find(Name))
505   Возвращает Child->MapParameterFromChildSpace(Parameter, GetSpline().GetParameterSpace())
508 Возвращает 0.f
```

<a id="sym-1438674"></a>

## UE::Geometry::Spline::TMultiSpline::GetMappedChildSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 516 · function

```
FInterval1f UE::Geometry::Spline::TMultiSpline::GetMappedChildSpace(FName Name) const
```

AST · строки 516–524

```
518 Если (const FChildSpline* Child = Children.Find(Name))
520   Возвращает Child->GetParentSpaceRange(GetSpline().GetParameterSpace())
523 Возвращает FInterval1f::Empty()
```

<a id="sym-1438675"></a>

## UE::Geometry::Spline::TMultiSpline::CreateAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 534 · function

```
ImplType * UE::Geometry::Spline::TMultiSpline::CreateAttributeChannel(const FName & Name)
```

AST · строки 534–571

```
537 Операция — using AttrType = typename ImplType::ValueType;
540 Объявляет — uint32 TypeId = FSplineTypeRegistry::GetTypeId(ImplType::GetSplineTypeName(), TSplineValueTypeTraits<AttrType>::Name);
543 Если (TypeId == 0)
546   Записывает в TypeId значение ImplType::GetStaticTypeId()
547   Объявляет — FString ImplName = ImplType::GetSplineTypeName();
548   Объявляет — FString ValueName = TSplineValueTypeTraits<AttrType>::Name;
551   Объявляет — bool bSuccess = FSplineTypeRegistry::RegisterType( TypeId, ImplName, ValueName, []() { return MakeUnique<ImplType>(); } );
558   Если (!bSuccess)
560     Вызывает UE_LOGF(LogSpline, Error, "Failed to register spline type '%ls' with value type '%ls'", *ImplName, *ValueName)
562     Возвращает nullptr
567 Вызывает CreateAttributeChannelInternal<AttrType>(Name, ImplType::GetSplineTypeName())
570 Возвращает GetTypedAttributeChannel<ImplType>(Name)
```

<a id="sym-1438676"></a>

## UE::Geometry::Spline::TMultiSpline::CreateAttributeChannel::__anon930897830102

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 555 · function

```
UE::Geometry::Spline::TMultiSpline::CreateAttributeChannel::__anon930897830102()
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — []
555 Возвращает MakeUnique<ImplType>()
```

<a id="sym-1438677"></a>

## UE::Geometry::Spline::TMultiSpline::GetAttributeChannelNamesBySplineType

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 574 · function

```
TArray<FName> UE::Geometry::Spline::TMultiSpline::GetAttributeChannelNamesBySplineType() const
```

AST · строки 574–587

```
576 Объявляет — TArray<FName> Names;
578 Перебор — for (const TPair<FName, FChildSpline>& Pair : Children)
580   Если (Pair.Value.Spline->GetTypeId() == AttrSplineType::GetStaticTypeId())
582     Вызывает Names.Add(Pair.Key)
586 Возвращает Names
```

<a id="sym-1438678"></a>

## UE::Geometry::Spline::TMultiSpline::GetAttributeChannelNamesByValueType

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 590 · function

```
TArray<FName> UE::Geometry::Spline::TMultiSpline::GetAttributeChannelNamesByValueType() const
```

AST · строки 590–603

```
592 Объявляет — TArray<FName> Names;
594 Перебор — for (const TPair<FName, FChildSpline>& Pair : Children)
596   Если (Pair.Value.Spline->GetValueTypeName() == TSplineValueTypeTraits<AttrType>::Name)
598     Вызывает Names.Add(Pair.Key)
602 Возвращает Names
```

<a id="sym-1438679"></a>

## UE::Geometry::Spline::TMultiSpline::ClearAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 610 · function

```
bool UE::Geometry::Spline::TMultiSpline::ClearAttributeChannel(const FName & Name)
```

AST · строки 610–618

```
612 Если (const FChildSpline* Channel = Children.Find(Name))
614   Вызывает Channel->Spline->Clear()
615   Возвращает true
617 Возвращает false
```

<a id="sym-1438680"></a>

## UE::Geometry::Spline::TMultiSpline::HasAttributeChannel

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 625 · function

```
bool UE::Geometry::Spline::TMultiSpline::HasAttributeChannel(const FName & Name) const
```

Возвращает результат Children.Contains с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 625–628

```
627 Возвращает Children.Contains(Name)
```

<a id="sym-1438681"></a>

## UE::Geometry::Spline::TMultiSpline::EvaluateAttribute

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 637 · function

```
AttrType UE::Geometry::Spline::TMultiSpline::EvaluateAttribute(const FName & Name,float Parameter) const
```

AST · строки 637–650

```
639 Объявляет — TSplineInterface<AttrType>* Channel = GetAttributeChannel<AttrType>(Name);
640 Если (!Channel)
642   Возвращает AttrType()
646 Объявляет — float ChildParameter = MapParameterToChildSpace(Name, Parameter);
649 Возвращает Channel->Evaluate(ChildParameter)
```

<a id="sym-1438682"></a>

## UE::Geometry::Spline::TMultiSpline::SetAttributeChannelRange

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 659 · function

```
bool UE::Geometry::Spline::TMultiSpline::SetAttributeChannelRange(FName Name,const FInterval1f & Range,EMappingRangeSpace RangeSpace)
```

AST · строки 659–670

```
661 Объявляет — FChildSpline* Child = Children.Find(Name);
662 Если (!Child)
664   Возвращает false
667 Записывает в Child->MappingRange значение Range
668 Записывает в Child->MappingRangeSpace значение RangeSpace
669 Возвращает true
```

<a id="sym-1438683"></a>

## UE::Geometry::Spline::TMultiSpline::GetAttributeChannelRange

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 677 · function

```
FInterval1f UE::Geometry::Spline::TMultiSpline::GetAttributeChannelRange(FName Name)
```

AST · строки 677–686

```
679 Объявляет — FChildSpline* Child = Children.Find(Name);
680 Если (!Child)
682   Возвращает FInterval1f::Empty()
685 Возвращает Child->MappingRange
```

<a id="sym-1438684"></a>

## UE::Geometry::Spline::TMultiSpline::GetAttributeChannelRangeSpace

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 693 · function

```
EMappingRangeSpace UE::Geometry::Spline::TMultiSpline::GetAttributeChannelRangeSpace(FName Name)
```

AST · строки 693–702

```
695 Объявляет — FChildSpline* Child = Children.Find(Name);
696 Если (!Child)
698   Возвращает EMappingRangeSpace::Normalized
701 Возвращает Child->MappingRangeSpace
```

<a id="sym-1438685"></a>

## UE::Geometry::Spline::TMultiSpline::CreateAttributeChannelInternal

Source/Runtime/GeometryCore/Public/Splines/MultiSpline.h, строка 713 · function

```
bool UE::Geometry::Spline::TMultiSpline::CreateAttributeChannelInternal(const FName & Name,const FString & ImplName)
```

AST · строки 713–755

```
716 Если (Children.Contains(Name))
718   Вызывает UE_LOGF(LogSpline, Warning, "Failed to create attribute channel '%ls': Channel already exists.", *Name.ToString())
719   Возвращает false
723 Объявляет — uint32 TypeId = FSplineTypeRegistry::GetTypeId(ImplName, TSplineValueTypeTraits<AttrType>::Name);
724 Если (TypeId == 0)
726   Вызывает UE_LOGF(LogSpline, Error, "Failed to find type ID for implementation '%ls' with value type '%ls'.", *ImplName, *TSplineValueTypeTraits<AttrType>::Name)
728   Возвращает false
732 Объявляет — TUniquePtr<ISplineInterface> NewSpline = FSplineTypeRegistry::CreateSpline(TypeId);
733 Если (!NewSpline)
735   Вызывает UE_LOGF(LogSpline, Error, "Failed to create spline of type '%ls'/'%ls' (ID: 0x%08X) for attribute channel '%ls'.", *ImplName, *TSplineValueTypeTraits<AttrType>::Name, TypeId, *Name.ToString())
737   Возвращает false
741 Если (NewSpline->GetValueTypeName() != TSplineValueTypeTraits<AttrType>::Name)
743   Вызывает UE_LOGF(LogSpline, Error, "Created spline has incorrect value type. Expected '%ls', got '%ls'.", *TSplineValueTypeTraits<AttrType>::Name, *NewSpline->GetValueTypeName())
745   Возвращает false
749 Объявляет — FChildSpline& Child = Children.Add(Name);
750 Записывает в Child.Spline значение MoveTemp(NewSpline)
751 Записывает в Child.MappingRangeSpace значение EMappingRangeSpace::Normalized
752 Записывает в Child.MappingRange значение FInterval1f(0.0f, 1.0f)
754 Возвращает true
```

<a id="sym-1438686"></a>

## UE::Geometry::Spline::Private::UseFindNearestUseSplineCulling

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 17 · prototype

```
bool UE::Geometry::Spline::Private::UseFindNearestUseSplineCulling()
```

[Разбор связанной реализации](symbols-1435.md#sym-1434008)

<a id="sym-1438687"></a>

## UE::Geometry::Spline::TPolyBezierSpline::TPolyBezierSpline

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 56 · prototype

```
UE::Geometry::Spline::TPolyBezierSpline::TPolyBezierSpline()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438688"></a>

## UE::Geometry::Spline::TPolyBezierSpline::~TPolyBezierSpline

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 57 · prototype

```
UE::Geometry::Spline::TPolyBezierSpline::~TPolyBezierSpline()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438689"></a>

## UE::Geometry::Spline::TPolyBezierSpline::TPolyBezierSpline

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 71 · function

```
UE::Geometry::Spline::TPolyBezierSpline::TPolyBezierSpline(const FAnchor & Start,const FAnchor & End,EParameterizationPolicy Parameterization=EParameterizationPolicy::Uniform)
```

AST · строки 71–79

```
75 Инициализирует — : Base()
77 Вызывает AppendAnchor(Start, Parameterization)
78 Вызывает AppendAnchor(End, Parameterization)
```

<a id="sym-1438690"></a>

## UE::Geometry::Spline::TPolyBezierSpline::CreateLine

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 83 · function

```
TPolyBezierSpline<ValueType> UE::Geometry::Spline::TPolyBezierSpline::CreateLine(const ValueType & Start,const ValueType & End)
```

AST · строки 83–102

```
89 Объявляет — ValueType P0 = Start;
90 Объявляет — ValueType P3 = End;
91 Объявляет — ValueType Direction = (End - Start);
92 Объявляет — ValueType P1 = Start + Direction * 0.33f;
93 Объявляет — ValueType P2 = Start + Direction * 0.66f;
95 Объявляет — TPolyBezierSpline<ValueType> Result( FAnchor{P0, P0, P1}, FAnchor{P2, P3, P3}, EParameterizationPolicy::Uniform );
101 Возвращает Result
```

<a id="sym-1438691"></a>

## UE::Geometry::Spline::TPolyBezierSpline::CreateCircleArc

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 105 · function

```
TPolyBezierSpline<ValueType> UE::Geometry::Spline::TPolyBezierSpline::CreateCircleArc(const ValueType & Center,float Radius,float StartAngle,float EndAngle,int32 NumSegments=4)
```

AST · строки 105–195

```
113 Если (EndAngle < StartAngle)
115   Объявляет — float Temp = StartAngle;
116   Записывает в StartAngle значение EndAngle
117   Записывает в EndAngle значение Temp
121 Записывает в NumSegments значение FMath::Max(1, NumSegments)
124 Объявляет — float AngleSpan = EndAngle - StartAngle;
125 Объявляет — float AnglePerSegment = AngleSpan / static_cast<float>(NumSegments);
128 Если (AnglePerSegment > UE_PI/4)
130   Записывает в NumSegments значение FMath::CeilToInt(AngleSpan / (UE_PI/4))
131   Записывает в AnglePerSegment значение AngleSpan / static_cast<float>(NumSegments)
135 Объявляет — TArray<ValueType> Points;
136 Вызывает Points.SetNum(NumSegments + 1)
138 Цикл — for (int32 i = 0; i <= NumSegments; i++)
140   Объявляет — float Angle = StartAngle + (static_cast<float>(i) * AnglePerSegment);
141   Записывает в Points[i] значение Center + ValueType( Radius * FMath::Cos(Angle), Radius * FMath::Sin(Angle), 0)
148 Объявляет — ValueType P0 = Points[0];
149 Объявляет — ValueType P3 = Points[1];
152 Объявляет — ValueType Dir0 = Math::GetSafeNormal(P0 - Center);
153 Объявляет — ValueType Dir3 = Math::GetSafeNormal(P3 - Center);
156 Объявляет — ValueType Perp0 = ValueType(-Dir0.Y, Dir0.X, 0);
157 Объявляет — ValueType Perp3 = ValueType(-Dir3.Y, Dir3.X, 0);
160 Объявляет — float TangentScale = Radius * (4.0f / 3.0f) * FMath::Tan(AnglePerSegment / 4.0f);
164 Объявляет — ValueType P1 = P0 + Perp0 * TangentScale;
165 Объявляет — ValueType P2 = P3 - Perp3 * TangentScale;
167 Объявляет — TPolyBezierSpline<ValueType> Result( FAnchor{P0, P0, P1}, FAnchor{P2, P3, P3}, EParameterizationPolicy::Uniform );
174 Цикл — for (int32 i = 1; i < NumSegments; i++)
176   Записывает в P0 значение Points[i]
177   Записывает в P3 значение Points[i+1]
180   Записывает в Dir0 значение Math::GetSafeNormal(P0 - Center)
181   Записывает в Dir3 значение Math::GetSafeNormal(P3 - Center)
182   Записывает в Perp0 значение ValueType(-Dir0.Y, Dir0.X, 0)
183   Записывает в Perp3 значение ValueType(-Dir3.Y, Dir3.X, 0)
186   Записывает в P1 значение P0 + Perp0 * TangentScale
187   Записывает в P2 значение P3 - Perp3 * TangentScale
189   Объявляет — const int32 NewAnchorIdx = Result.AppendAnchor(FAnchor { P2, P3, P3 }, EParameterizationPolicy::Uniform);
190   Объявляет — const int32 OldAnchorIdx = NewAnchorIdx - 1;
191   Вызывает Result.SetHandleOutOfAnchor(OldAnchorIdx, P1)
194 Возвращает Result
```

<a id="sym-1438692"></a>

## UE::Geometry::Spline::TPolyBezierSpline::CreateCircle

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 198 · function

```
TPolyBezierSpline<ValueType> UE::Geometry::Spline::TPolyBezierSpline::CreateCircle(const ValueType & Center,float Radius,int32 NumSegments=4)
```

AST · строки 198–215

```
204 Записывает в NumSegments значение FMath::Max(4, NumSegments)
207 Объявляет — TPolyBezierSpline<ValueType> Result = CreateCircleArc(Center, Radius, 0.0f, 2.0f * UE_PI, NumSegments);
211 Вызывает Result.SetClosedLoop(true)
213 Вызывает Result.Reparameterize(EParameterizationPolicy::Centripetal)
214 Возвращает Result
```

<a id="sym-1438693"></a>

## UE::Geometry::Spline::TPolyBezierSpline::CreateEllipse

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 218 · function

```
TPolyBezierSpline<ValueType> UE::Geometry::Spline::TPolyBezierSpline::CreateEllipse(const ValueType & Center,float RadiusX,float RadiusY,int32 NumSegments=4)
```

AST · строки 218–291

```
225 Если (NumSegments < 4)
225   Записывает в NumSegments значение 4
228 Объявляет — const float AnglePerSegment = 2.0f * UE_PI / static_cast<float>(NumSegments);
231 Объявляет — float CurrentAngle = 0.0f;
232 Объявляет — ValueType P0 = Center + ValueType(RadiusX * FMath::Cos(CurrentAngle), RadiusY * FMath::Sin(CurrentAngle), 0);
236 Обновляет CurrentAngle операцией += с AnglePerSegment
237 Объявляет — ValueType P3 = Center + ValueType(RadiusX * FMath::Cos(CurrentAngle), RadiusY * FMath::Sin(CurrentAngle), 0);
241 Объявляет — const float TangentScale = (4.0f/3.0f) * FMath::Tan(AnglePerSegment / 4.0f);
244 Объявляет — ValueType Tangent0 = ValueType(-RadiusX * FMath::Sin(0.0f), RadiusY * FMath::Cos(0.0f), 0) * TangentScale;
246 Объявляет — ValueType Tangent3 = ValueType(-RadiusX * FMath::Sin(CurrentAngle), RadiusY * FMath::Cos(CurrentAngle), 0) * TangentScale;
249 Объявляет — ValueType P1 = P0 + Tangent0;
250 Объявляет — ValueType P2 = P3 - Tangent3;
253 Объявляет — TPolyBezierSpline<ValueType> Result( FAnchor{P0, P0, P1}, FAnchor{P2, P3, P3}, EParameterizationPolicy::Uniform );
260 Цикл — for (int32 i = 1; i < NumSegments; ++i)
262   Записывает в P0 значение P3
263   Записывает в Tangent0 значение Tangent3
266   Обновляет CurrentAngle операцией += с AnglePerSegment
267   Записывает в P3 значение Center + ValueType(RadiusX * FMath::Cos(CurrentAngle), RadiusY * FMath::Sin(CurrentAngle), 0)
271   Записывает в Tangent3 значение ValueType(-RadiusX * FMath::Sin(CurrentAngle), RadiusY * FMath::Cos(CurrentAngle), 0) * TangentScale
275   Записывает в P1 значение P0 + Tangent0
276   Записывает в P2 значение P3 - Tangent3
279   Объявляет — const int32 NewAnchorIdx = Result.AppendAnchor(P2, P3, P3);
280   Объявляет — const int32 OldAnchorIdx = NewAnchorIdx - 1;
281   Вызывает Result.SetHandleOutOfAnchor(OldAnchorIdx, P1)
285 Вызывает Result.SetClosedLoop(true)
288 Вызывает Result.Reparameterize(EParameterizationPolicy::Centripetal)
290 Возвращает Result
```

<a id="sym-1438694"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Serialize

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 293 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::Serialize(FArchive & Ar)
```

AST · строки 293–324

```
295 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
297 Если (!Base::Serialize(Ar))
299   Возвращает false
302 Если (Ar.IsLoading())
304   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PolyBezierSplineAnchorTripleLayout)
308     Вызывает MigrateLegacyBezierLayout()
312 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SplineComponentReparameterizeOnLoad)
314   Операция — Ar << LoopKnotDelta
318 Если (GetNumAnchorPoints() > 0 && Base::PairKnots.IsEmpty())
320   Вызывает Reparameterize()
323 Возвращает true
```

<a id="sym-1438695"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Clear

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 327 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::Clear()
```

Передаёт управление Base::Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–327

```
327 Вызывает Base::Clear()
```

<a id="sym-1438696"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Clone

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 328 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::TPolyBezierSpline::Clone() const
```

AST · строки 328–342

```
330 Объявляет — TUniquePtr<TPolyBezierSpline> Clone = MakeUnique<TPolyBezierSpline>();
333 Записывает в Clone->Values значение Base::Values
334 Записывает в Clone->PairKnots значение Base::PairKnots
335 Записывает в Clone->bIsClosedLoop значение Base::bIsClosedLoop
338 Записывает в Clone->PreInfinityMode значение Base::PreInfinityMode
339 Записывает в Clone->PostInfinityMode значение Base::PostInfinityMode
341 Возвращает Clone
```

<a id="sym-1438697"></a>

## UE::Geometry::Spline::TPolyBezierSpline::FindNearestOnSegment

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 344 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::FindNearestOnSegment(const ValueType & Point,int32 SegmentIndex,float & OutSquaredDistance) const
```

AST · строки 344–391

```
346 Если (!IsValidSegmentIndex(SegmentIndex))
348   Записывает в OutSquaredDistance значение TNumericLimits<float>::Max()
349   Возвращает 0.0f
353 Объявляет — TStaticArray<ValueType, 4> Coeffs = {};
355 Объявляет — const ValueType* P0Ptr = nullptr;
356 Объявляет — const ValueType* P1Ptr = nullptr;
357 Объявляет — const ValueType* P2Ptr = nullptr;
358 Объявляет — const ValueType* P3Ptr = nullptr;
360 Если (!IsClosingSegment(SegmentIndex))
362   Записывает в P0Ptr значение &Base::GetValue(P0Idx(SegmentIndex))
363   Записывает в P1Ptr значение &Base::GetValue(P1Idx(SegmentIndex))
364   Записывает в P2Ptr значение &Base::GetValue(P2Idx(SegmentIndex))
365   Записывает в P3Ptr значение &Base::GetValue(P3Idx(SegmentIndex))
367 Иначе
369   Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
372   Записывает в P0Ptr значение &Base::GetValue(Close_P0Idx(NumAnchors))
373   Записывает в P1Ptr значение &Base::GetValue(Close_P1Idx(NumAnchors))
374   Записывает в P2Ptr значение &Base::GetValue(Close_P2Idx())
375   Записывает в P3Ptr значение &Base::GetValue(Close_P3Idx())
378 Объявляет — const ValueType& P0 = *P0Ptr;
379 Объявляет — const ValueType& P1 = *P1Ptr;
380 Объявляет — const ValueType& P2 = *P2Ptr;
381 Объявляет — const ValueType& P3 = *P3Ptr;
384 Записывает в Coeffs[0] значение P0 - Point
385 Записывает в Coeffs[1] значение (P1 - P0) * 3
386 Записывает в Coeffs[2] значение (P2 - P1*2 + P0) * 3
387 Записывает в Coeffs[3] значение P3 - P2*3 + P1*3 - P0
389 Объявляет — const float LocalT = Math::FindNearestPoint_Cubic(MakeArrayView(Coeffs), 0.0f, 1.0f, OutSquaredDistance);
390 Возвращает MapLocalSegmentParameterToGlobal(SegmentIndex, LocalT)
```

<a id="sym-1438698"></a>

## UE::Geometry::Spline::TPolyBezierSpline::PointDistanceSqToSegmentBBox

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 393 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::PointDistanceSqToSegmentBBox(const ValueType & Point,int32 SegmentIndex) const
```

AST · строки 393–438

```
398 Объявляет — const ValueType* P0Ptr = nullptr;
399 Объявляет — const ValueType* P1Ptr = nullptr;
400 Объявляет — const ValueType* P2Ptr = nullptr;
401 Объявляет — const ValueType* P3Ptr = nullptr;
403 Если (!IsClosingSegment(SegmentIndex))
405   Записывает в P0Ptr значение &Base::GetValue(P0Idx(SegmentIndex))
406   Записывает в P1Ptr значение &Base::GetValue(P1Idx(SegmentIndex))
407   Записывает в P2Ptr значение &Base::GetValue(P2Idx(SegmentIndex))
408   Записывает в P3Ptr значение &Base::GetValue(P3Idx(SegmentIndex))
410 Иначе
412   Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
414   Записывает в P0Ptr значение &Base::GetValue(Close_P0Idx(NumAnchors))
415   Записывает в P1Ptr значение &Base::GetValue(Close_P1Idx(NumAnchors))
416   Записывает в P2Ptr значение &Base::GetValue(Close_P2Idx())
417   Записывает в P3Ptr значение &Base::GetValue(Close_P3Idx())
420 Объявляет — const ValueType& P0 = *P0Ptr;
421 Объявляет — const ValueType& P1 = *P1Ptr;
422 Объявляет — const ValueType& P2 = *P2Ptr;
423 Объявляет — const ValueType& P3 = *P3Ptr;
426 Объявляет — ValueType BBoxMin = P0.ComponentMin(P1);
427 Объявляет — ValueType BBoxMax = P0.ComponentMax(P1);
429 Записывает в BBoxMin значение BBoxMin.ComponentMin(P2)
430 Записывает в BBoxMax значение BBoxMax.ComponentMax(P2)
432 Записывает в BBoxMin значение BBoxMin.ComponentMin(P3)
433 Записывает в BBoxMax значение BBoxMax.ComponentMax(P3)
436 Объявляет — ValueType PtOnBox = BBoxMin.ComponentMax(BBoxMax.ComponentMin(Point));
437 Возвращает float(Math::SizeSquared(PtOnBox - Point))
```

<a id="sym-1438699"></a>

## UE::Geometry::Spline::TPolyBezierSpline::FindNearest

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 440 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::FindNearest(const ValueType & Point,float & OutSquaredDistance) const
```

AST · строки 440–487

```
442 Объявляет — const int32 NumSegments = GetNumberOfSegments();
443 Объявляет — float BestDistSq;
444 Объявляет — float BestParam = FindNearestOnSegment(Point, 0, BestDistSq);
446 Объявляет — float SegmentDistSq;
447 Если (Private::UseFindNearestUseSplineCulling())
449   Цикл — for (int32 i = 1; i < NumSegments; ++i)
454     Если (PointDistanceSqToSegmentBBox(Point, i) >= BestDistSq)
456       Переходит к следующей итерации — continue;
459     Объявляет — const float SplineParam = FindNearestOnSegment(Point, i, SegmentDistSq);
460     Если (SegmentDistSq < BestDistSq)
462       Записывает в BestDistSq значение SegmentDistSq
463       Записывает в BestParam значение SplineParam
466     Если (FMath::IsNearlyZero(BestDistSq))
468       Выходит из ближайшего цикла или switch — break;
472 Иначе
474   Цикл — for (int32 i = 1; i < NumSegments; ++i)
476     Объявляет — const float SplineParam = FindNearestOnSegment(Point, i, SegmentDistSq);
477     Если (SegmentDistSq < BestDistSq)
479       Записывает в BestDistSq значение SegmentDistSq
480       Записывает в BestParam значение SplineParam
484 Записывает в OutSquaredDistance значение BestDistSq
486 Возвращает BestParam
```

<a id="sym-1438700"></a>

## UE::Geometry::Spline::TPolyBezierSpline::EvaluateDerivative

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 496 · function

```
ValueType UE::Geometry::Spline::TPolyBezierSpline::EvaluateDerivative(float Parameter) const
```

AST · строки 496–529

```
498 Объявляет — FWindow Window;
499 Объявляет — FWindowStore Scratch;
500 Вызывает FindWindow(Parameter, Window, Scratch)
503 Если (!Math::FSplineValidation::IsValidWindow<ValueType, Base::WindowSize>(Window) || !Math::FSplineValidation::IsValidParameter(Parameter))
506   Возвращает Math::FSplineValidation::GetDefaultValue<ValueType>()
510 Если (Order == 0)
512   Возвращает InterpolateWindow(Window, Parameter)
516 Объявляет — float LocalT;
517 Объявляет — int32 SegmentIndex = FindIndexForParameter(Parameter, LocalT);
519 Если (SegmentIndex == INDEX_NONE)
521   Возвращает Math::FSplineValidation::GetDefaultValue<ValueType>()
524 Объявляет — const float SegmentScale = GetSegmentParameterRange(SegmentIndex).Length();
527 Возвращает Math::TBezierDerivativeCalculator<ValueType, Order>::Compute( Window, LocalT, SegmentScale)
```

<a id="sym-1438701"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetNumberOfSegments

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 536 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::GetNumberOfSegments() const
```

AST · строки 536–540

```
538 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
539 Возвращает HasClosingSegment() ? NumAnchors : FMath::Max(0, NumAnchors - 1)
```

<a id="sym-1438702"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetSegmentParameterRange

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 547 · function

```
FInterval1f UE::Geometry::Spline::TPolyBezierSpline::GetSegmentParameterRange(int32 SegmentIndex) const
```

AST · строки 547–581

```
549 Объявляет — FInterval1f SegmentRange;
551 Объявляет — const int32 NumSegments = GetNumberOfSegments();
552 Если (SegmentIndex < 0 || SegmentIndex >= NumSegments || Base::PairKnots.Num() == 0 || !Base::PairKnots.IsValidIndex(SegmentIndex))
554   Возвращает SegmentRange
557 Записывает в SegmentRange.Min значение Base::PairKnots[SegmentIndex].Value
559 Если (!HasClosingSegment())
562   Если (SegmentIndex + 1 < Base::PairKnots.Num())
564     Записывает в SegmentRange.Max значение Base::PairKnots[SegmentIndex + 1].Value
566   Возвращает SegmentRange
571 Если (SegmentIndex < NumSegments - 1)
573   Записывает в SegmentRange.Max значение Base::PairKnots[SegmentIndex + 1].Value
575 Иначе
577   Записывает в SegmentRange.Max значение SegmentRange.Min + LoopKnotDelta
580 Возвращает SegmentRange
```

<a id="sym-1438703"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Reparameterize

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 590 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::Reparameterize(EParameterizationPolicy Mode=EParameterizationPolicy::Centripetal)
```

AST · строки 590–601

```
592 Объявляет — const TArray<ValueType>& Points = Base::Values;
593 Объявляет — const int32 NumValues = Points.Num();
595 Вызывает GenerateDistanceKnotsForBezier(Mode)
597 Вызывает UE_LOGF(LogSpline, Verbose, "Set knot vector (Reparameterize) - Points: %d, Knots: %d, Mode: %d", NumValues, Base::PairKnots.Num(), static_cast<int32>(Mode))
600 Вызывает Base::PrintKnotVector()
```

<a id="sym-1438704"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetParameterSpace

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 603 · function

```
FInterval1f UE::Geometry::Spline::TPolyBezierSpline::GetParameterSpace() const
```

AST · строки 603–620

```
605 Если (Base::PairKnots.Num() == 0)
607   Возвращает FInterval1f::Empty()
610 Объявляет — const float Min = Base::PairKnots[0].Value;
611 Объявляет — const float LastKnot = Base::PairKnots.Last().Value;
613 Если (!HasClosingSegment())
615   Возвращает FInterval1f(Min, LastKnot)
619 Возвращает FInterval1f(Min, LastKnot + LoopKnotDelta)
```

<a id="sym-1438705"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetParameter

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 628 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::GetParameter(int32 Index) const
```

AST · строки 628–651

```
630 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
632 Если (NumAnchors <= 0)
635   Возвращает 0.f
639 Если (Index == NumAnchors && HasClosingSegment())
641   Возвращает Base::PairKnots.Last().Value + LoopKnotDelta
644 Если (Index < 0 || Index >= NumAnchors || !Base::PairKnots.IsValidIndex(Index))
647   Возвращает 0.f
650 Возвращает Base::PairKnots[Index].Value
```

<a id="sym-1438706"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetParameter

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 662 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::SetParameter(int32 Index,float NewParameter)
```

AST · строки 662–768

```
664 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
665 Объявляет — const int32 NumSegments = GetNumberOfSegments();
668 Если (NumAnchors <= 0)
670   Возвращает INDEX_NONE
674 Если (NumAnchors == 1)
676   Если (Index == 0)
678     Записывает в Base::PairKnots[Index].Value значение NewParameter
679     Возвращает 0
681   Иначе
683     Возвращает INDEX_NONE
688 Если (Index == NumAnchors && HasClosingSegment())
691   Если (NewParameter <= Base::PairKnots.Last().Value)
693     Возвращает INDEX_NONE
696   Записывает в LoopKnotDelta значение NewParameter - Base::PairKnots.Last().Value
697   Возвращает Index
701 Если (Index < 0 || Index >= NumAnchors)
703   Возвращает INDEX_NONE
706 Объявляет — const int32 SegmentIndex = Index == 0 ? 0 : Index - 1;
707 Объявляет — const int32 LocalPointIndex = Index == 0 ? 0 : 3;
709 Объявляет — float OldParameter = Base::PairKnots[Index].Value;
712 Если (OldParameter == NewParameter)
714   Возвращает Index
717 Вызывает UE_LOGF(LogSpline, Verbose, "\t")
718 Вызывает UE_LOGF(LogSpline, Verbose, "Before SetParameter(%d, %f):", Index, NewParameter)
719 Вызывает Base::Dump()
722 Объявляет — const float DesiredNewParameter = NewParameter;
723 Объявляет — FKnotSearchCache SearchCache{ Base::PairKnots };
724 Объявляет — const float ActualNewParameter = Base::GetNearestAvailableKnotValue(DesiredNewParameter, SearchCache);
726 Объявляет — const float DesiredToOldDistance = FMath::Abs(DesiredNewParameter - OldParameter);
727 Объявляет — const float DesiredToActualNewDistance = FMath::Abs(DesiredNewParameter - ActualNewParameter);
729 Если (DesiredToActualNewDistance > DesiredToOldDistance)
732   Возвращает Index
735 Объявляет — int32 ReturnIndex = Index;
736 Вызывает Base::SetKnot(Index, NewParameter)
739 Если (NewParameter < OldParameter)
741   Объявляет — int32 LeftSegmentIndex = Index - 1;
744   Цикл с условием — while (LeftSegmentIndex >= 0 && GetSegmentParameterRange(LeftSegmentIndex).Min > GetSegmentParameterRange(LeftSegmentIndex).Max)
746     Вызывает FlipSegment(LeftSegmentIndex)
747     Операция — LeftSegmentIndex--
748     Операция — ReturnIndex--
751 Иначе
751   Если (NewParameter > OldParameter)
753     Объявляет — int32 RightSegmentIndex = Index;
755     Цикл с условием — while (RightSegmentIndex <= NumSegments - 1 && !IsClosingSegment(RightSegmentIndex) && GetSegmentParameterRange(RightSegmentIndex).Min > GetSegmentParameterRange(RightSegmentIndex).Max)
757       Вызывает FlipSegment(RightSegmentIndex)
758       Операция — RightSegmentIndex++
759       Операция — ReturnIndex++
763 Вызывает UE_LOGF(LogSpline, Verbose, "\t")
764 Вызывает UE_LOGF(LogSpline, Verbose, "After SetParameter(%d, %f):", Index, NewParameter)
765 Вызывает Base::Dump()
767 Возвращает ReturnIndex
```

<a id="sym-1438707"></a>

## UE::Geometry::Spline::TPolyBezierSpline::FlipSegment

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 770 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::FlipSegment(int32 Segment)
```

AST · строки 770–853

```
772 Объявляет — const int32 NumSegments = GetNumberOfSegments();
773 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
774 Если (Segment < 0 || Segment >= NumSegments || NumAnchors < 2)
776   Завершает вызов без значения
779 Вызывает UE_LOGF(LogSpline, Verbose, "\t")
780 Вызывает UE_LOGF(LogSpline, Verbose, "Before FlipSegment(%d):", Segment)
781 Вызывает Base::Dump()
785 Объявляет — int32 Idx0, Idx1, Idx2, Idx3;
786 Вызывает GetBezierIndices(Segment, Idx0, Idx1, Idx2, Idx3)
788 Объявляет — ValueType P0 = Base::GetValue(Idx0);
789 Объявляет — ValueType P1 = Base::GetValue(Idx1);
790 Объявляет — ValueType P2 = Base::GetValue(Idx2);
791 Объявляет — ValueType P3 = Base::GetValue(Idx3);
793 Вызывает Base::SetValue(Idx0, P3)
794 Вызывает Base::SetValue(Idx1, P2)
795 Вызывает Base::SetValue(Idx2, P1)
796 Вызывает Base::SetValue(Idx3, P0)
800 Если (Segment > 0 || (HasClosingSegment() && Segment == 0))
802   Объявляет — const int32 LeftSeg = (Segment > 0) ? (Segment - 1) : (NumSegments - 1);
805   Объявляет — int32 ThisIdx0, ThisIdx1, ThisIdx2, ThisIdx3;
806   Объявляет — int32 LeftIdx0, LeftIdx1, LeftIdx2, LeftIdx3;
808   Вызывает GetBezierIndices(Segment, ThisIdx0, ThisIdx1, ThisIdx2, ThisIdx3)
809   Вызывает GetBezierIndices(LeftSeg, LeftIdx0, LeftIdx1, LeftIdx2, LeftIdx3)
811   Объявляет — const ValueType ThisP0 = Base::GetValue(ThisIdx0);
812   Объявляет — const ValueType LeftP2 = Base::GetValue(LeftIdx2);
813   Объявляет — const ValueType LeftP3 = Base::GetValue(LeftIdx3);
815   Объявляет — const ValueType Delta = LeftP3 - LeftP2;
816   Объявляет — const ValueType NewEnd = ThisP0;
817   Объявляет — const ValueType NewIn = NewEnd - Delta;
819   Вызывает Base::SetValue(LeftIdx3, NewEnd)
820   Вызывает Base::SetValue(LeftIdx2, NewIn)
824 Если (Segment < NumSegments - 1 || IsClosingSegment(Segment))
826   Объявляет — const int32 RightSeg = (Segment < NumSegments - 1) ? (Segment + 1) : 0;
829   Объявляет — int32 ThisIdx0, ThisIdx1, ThisIdx2, ThisIdx3;
830   Объявляет — int32 RightIdx0, RightIdx1, RightIdx2, RightIdx3;
832   Вызывает GetBezierIndices(Segment, ThisIdx0, ThisIdx1, ThisIdx2, ThisIdx3)
833   Вызывает GetBezierIndices(RightSeg, RightIdx0, RightIdx1, RightIdx2, RightIdx3)
835   Объявляет — const ValueType ThisP3 = Base::GetValue(ThisIdx3);
836   Объявляет — const ValueType RightP0 = Base::GetValue(RightIdx0);
837   Объявляет — const ValueType RightP1 = Base::GetValue(RightIdx1);
839   Объявляет — const ValueType Delta = RightP0 - RightP1;
840   Объявляет — const ValueType NewStart = ThisP3;
841   Объявляет — const ValueType NewOut = NewStart - Delta;
843   Вызывает Base::SetValue(RightIdx0, NewStart)
844   Вызывает Base::SetValue(RightIdx1, NewOut)
848 Вызывает Base::SwapKnots(Segment, Segment + 1)
850 Вызывает UE_LOGF(LogSpline, Verbose, "\t")
851 Вызывает UE_LOGF(LogSpline, Verbose, "After FlipSegment(%d):", Segment)
852 Вызывает Base::Dump()
```

<a id="sym-1438708"></a>

## UE::Geometry::Spline::TPolyBezierSpline::FindIndexForParameter

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 855 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::FindIndexForParameter(float Parameter,float & OutLocalParam) const
```

AST · строки 855–948

```
857 Объявляет — const int32 NumSegments = GetNumberOfSegments();
858 Объявляет — const UE::Geometry::FInterval1f ParameterSpace = GetParameterSpace();
860 Если (ParameterSpace.IsEmpty())
862   Возвращает INDEX_NONE
866 Если (Parameter <= ParameterSpace.Min)
868   Записывает в OutLocalParam значение 0.0f
869   Возвращает 0
873 Если (Parameter >= ParameterSpace.Max)
875   Записывает в OutLocalParam значение 1.0f
876   Возвращает NumSegments - 1
879 Объявляет — const float LastKnot = Base::PairKnots.Last().Value;
884 Если (Parameter >= LastKnot && ensure(HasClosingSegment()))
886   Объявляет — const float t = (Parameter - LastKnot) / FMath::Max(ParameterSpace.Max - LastKnot, UE_SMALL_NUMBER);
887   Записывает в OutLocalParam значение FMath::Clamp(t, 0.0f, 1.0f)
888   Возвращает NumSegments - 1
891 Объявляет — int32 SegmentIndex = INDEX_NONE;
894 Объявляет — constexpr bool bEnableSegmentCaching = true;
895 Если (bEnableSegmentCaching && LastEvaluatedSegment != INDEX_NONE && LastEvaluatedSegment < Base::PairKnots.Num() - 1)
897   Если (Parameter < Base::PairKnots[LastEvaluatedSegment + 1].Value && Parameter >= Base::PairKnots[LastEvaluatedSegment].Value)
900     Записывает в SegmentIndex значение LastEvaluatedSegment
904 Если (SegmentIndex == INDEX_NONE)
907   Объявляет — int32 SegmentLow = 0;
908   Объявляет — int32 SegmentHigh = Base::PairKnots.Num() - 2;
909   Записывает в SegmentIndex значение SegmentLow + (SegmentHigh - SegmentLow) / 2
911   Цикл с условием — while (SegmentLow <= SegmentHigh)
913     Объявляет — int32 Mid = SegmentLow + (SegmentHigh - SegmentLow) / 2;
914     Объявляет — const float& StartParam = Base::PairKnots[Mid].Value;
915     Объявляет — const float& EndParam = Base::PairKnots[Mid + 1].Value;
917     Если (Parameter >= StartParam && Parameter < EndParam)
919       Записывает в SegmentIndex значение Mid
920       Выходит из ближайшего цикла или switch — break;
922     Иначе
922       Если (Parameter < StartParam)
924         Записывает в SegmentHigh значение Mid - 1
926       Иначе
928         Записывает в SegmentLow значение Mid + 1
934 Записывает в LastEvaluatedSegment значение SegmentIndex
937 Объявляет — float SegmentLength = Base::PairKnots[SegmentIndex + 1].Value - Base::PairKnots[SegmentIndex].Value;
938 Если (SegmentLength > UE_SMALL_NUMBER)
940   Записывает в OutLocalParam значение (Parameter - Base::PairKnots[SegmentIndex].Value) / SegmentLength
942 Иначе
944   Записывает в OutLocalParam значение 0.0f
947 Возвращает SegmentIndex
```

<a id="sym-1438709"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetClosedLoop

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 950 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::SetClosedLoop(bool bShouldClose)
```

AST · строки 950–964

```
953 Если (bShouldClose == Base::IsClosedLoop())
955   Завершает вызов без значения
959 Вызывает Base::SetClosedLoop(bShouldClose)
962 Вызывает ApplyClampedKnotsMultiplicity()
963 Вызывает ApplyInternalKnotsMultiplicity()
```

<a id="sym-1438710"></a>

## UE::Geometry::Spline::TPolyBezierSpline::MapLocalSegmentParameterToGlobal

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 972 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::MapLocalSegmentParameterToGlobal(int32 SegmentIndex,float LocalParam) const
```

AST · строки 972–976

```
974 Объявляет — FInterval1f SegmentRange = GetSegmentParameterRange(SegmentIndex);
975 Возвращает SegmentRange.Interpolate(LocalParam)
```

<a id="sym-1438711"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetBezierIndices

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 978 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::GetBezierIndices(int32 SegmentIndex,int32 & OutP0Idx,int32 & OutP1Idx,int32 & OutP2Idx,int32 & OutP3Idx) const
```

AST · строки 978–996

```
980 Если (!IsClosingSegment(SegmentIndex))
982   Записывает в OutP0Idx значение P0Idx(SegmentIndex)
983   Записывает в OutP1Idx значение P1Idx(SegmentIndex)
984   Записывает в OutP2Idx значение P2Idx(SegmentIndex)
985   Записывает в OutP3Idx значение P3Idx(SegmentIndex)
987 Иначе
989   Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
991   Записывает в OutP0Idx значение Close_P0Idx(NumAnchors)
992   Записывает в OutP1Idx значение Close_P1Idx(NumAnchors)
993   Записывает в OutP2Idx значение Close_P2Idx()
994   Записывает в OutP3Idx значение Close_P3Idx()
```

<a id="sym-1438712"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetNumAnchorPoints

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1003 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::GetNumAnchorPoints() const
```

AST · строки 1003–1006

```
1005 Возвращает Base::Values.Num() / 3
```

<a id="sym-1438713"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetAnchorPoint

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1008 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::SetAnchorPoint(int32 AnchorIndex,const ValueType & NewPosition)
```

AST · строки 1008–1016

```
1010 Если (AnchorIndex < 0 || AnchorIndex >= GetNumAnchorPoints())
1012   Завершает вызов без значения
1014 Объявляет — const int32 AnchorValueIndex = AnchorBase(AnchorIndex) + 1;
1015 Вызывает Base::SetValue(AnchorValueIndex, NewPosition)
```

<a id="sym-1438714"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetAnchorPoint

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1018 · function

```
ValueType UE::Geometry::Spline::TPolyBezierSpline::GetAnchorPoint(int32 AnchorIndex) const
```

AST · строки 1018–1026

```
1020 Если (AnchorIndex < 0 || AnchorIndex >= GetNumAnchorPoints())
1022   Возвращает ValueType()
1024 Объявляет — const int32 AnchorValueIndex = AnchorBase(AnchorIndex) + 1;
1025 Возвращает Base::GetValue(AnchorValueIndex)
```

<a id="sym-1438715"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetHandleOutOfAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1029 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::SetHandleOutOfAnchor(int32 AnchorIdx,const ValueType & Out)
```

AST · строки 1029–1032

```
1031 Вызывает Base::SetValue(AnchorBase(AnchorIdx) + 2, Out)
```

<a id="sym-1438716"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetHandleOutOfAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1034 · function

```
const ValueType & UE::Geometry::Spline::TPolyBezierSpline::GetHandleOutOfAnchor(int32 AnchorIdx) const
```

Границы Ctags · строки 1034–1037

```
1036 Возвращает Base::GetValue(AnchorBase(AnchorIdx) + 2)
```

<a id="sym-1438717"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetHandleInOfAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1039 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::SetHandleInOfAnchor(int32 AnchorIdx,const ValueType & In)
```

AST · строки 1039–1042

```
1041 Вызывает Base::SetValue(AnchorBase(AnchorIdx) + 0, In)
```

<a id="sym-1438718"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetHandleInOfAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1044 · function

```
const ValueType & UE::Geometry::Spline::TPolyBezierSpline::GetHandleInOfAnchor(int32 AnchorIdx) const
```

Границы Ctags · строки 1044–1047

```
1046 Возвращает Base::GetValue(AnchorBase(AnchorIdx) + 0)
```

<a id="sym-1438719"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetAnchors

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1049 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::SetAnchors(const TArray<FAnchor> & InAnchors,EParameterizationPolicy ParameterizationPolicy=EParameterizationPolicy::Centripetal)
```

AST · строки 1049–1054

```
1051 Вызывает Clear()
1053 Вызывает AppendAnchors(InAnchors, ParameterizationPolicy)
```

<a id="sym-1438720"></a>

## UE::Geometry::Spline::TPolyBezierSpline::AppendAnchors

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1056 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::AppendAnchors(const TArray<FAnchor> & InAnchors,EParameterizationPolicy ParameterizationPolicy=EParameterizationPolicy::Centripetal)
```

AST · строки 1056–1067

```
1058 Объявляет — const int32 ExpectedNumAnchors = GetNumAnchorPoints() + InAnchors.Num();
1060 Вызывает Base::Values.Reserve(ExpectedNumAnchors * 3)
1061 Вызывает Base::PairKnots.Reserve(ExpectedNumAnchors * 3)
1063 Перебор — for (const FAnchor& Anchor : InAnchors)
1065   Вызывает AppendAnchor(Anchor, ParameterizationPolicy)
```

<a id="sym-1438721"></a>

## UE::Geometry::Spline::TPolyBezierSpline::PrependAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1069 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::PrependAnchor(const FAnchor & InAnchor,float Parameter)
```

AST · строки 1069–1090

```
1072 Если (Base::PairKnots.Num() > 0 && Parameter >= Base::PairKnots[0].Value)
1074   Возвращает INDEX_NONE
1077 Вызывает Base::InsertValue(0, InAnchor.InHandle)
1078 Вызывает Base::InsertValue(1, InAnchor.Anchor)
1079 Вызывает Base::InsertValue(2, InAnchor.OutHandle)
1082 Объявляет — const int32 KnotIndex = Base::InsertKnot(FKnot(Parameter, 1));
1084 Вызывает ensureAlwaysMsgf(KnotIndex == 0, TEXT("Unexpected knot insertion index when prepending an anchor!"))
1086 Вызывает ApplyClampedKnotsMultiplicity()
1087 Вызывает ApplyInternalKnotsMultiplicity()
1089 Возвращает 0
```

<a id="sym-1438722"></a>

## UE::Geometry::Spline::TPolyBezierSpline::PrependAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1092 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::PrependAnchor(const FAnchor & InAnchor,EParameterizationPolicy ParameterizationPolicy=EParameterizationPolicy::Centripetal)
```

AST · строки 1092–1113

```
1094 Объявляет — float NewParameter;
1096 Если (GetNumAnchorPoints() <= 0)
1098   Записывает в NewParameter значение 0.f
1100 Иначе
1102   Объявляет — const ValueType OldAnchor = GetAnchorPoint(0);
1103   Объявляет — const float OldParameter = GetParameter(0);
1105   Объявляет — const float SegmentLength = ComputeSegmentLength(InAnchor.Anchor, OldAnchor, ParameterizationPolicy);
1106   Объявляет — const float NewParamByLength = OldParameter - SegmentLength;
1107   Объявляет — const float NewParamByStep = Param::PrevDistinct(OldParameter);
1109   Записывает в NewParameter значение FMath::Min(NewParamByLength, NewParamByStep)
1112 Возвращает PrependAnchor(InAnchor, NewParameter)
```

<a id="sym-1438723"></a>

## UE::Geometry::Spline::TPolyBezierSpline::AppendAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1115 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::AppendAnchor(const FAnchor & InAnchor,float Parameter)
```

AST · строки 1115–1138

```
1118 Если (Base::PairKnots.Num() > 0 && Parameter <= Base::PairKnots.Last().Value)
1120   Возвращает INDEX_NONE
1123 Объявляет — const int32 InsertIndex = GetNumAnchorPoints();
1125 Вызывает Base::AddValue(InAnchor.InHandle)
1126 Вызывает Base::AddValue(InAnchor.Anchor)
1127 Вызывает Base::AddValue(InAnchor.OutHandle)
1130 Объявляет — const int32 KnotIndex = Base::InsertKnot(FKnot(Parameter, 1));
1132 Вызывает ensureAlwaysMsgf(KnotIndex == InsertIndex, TEXT("Unexpected knot insertion index when appending an anchor!"))
1134 Вызывает ApplyClampedKnotsMultiplicity()
1135 Вызывает ApplyInternalKnotsMultiplicity()
1137 Возвращает InsertIndex
```

<a id="sym-1438724"></a>

## UE::Geometry::Spline::TPolyBezierSpline::AppendAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1140 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::AppendAnchor(const FAnchor & InAnchor,EParameterizationPolicy ParameterizationPolicy=EParameterizationPolicy::Centripetal)
```

AST · строки 1140–1163

```
1142 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
1144 Объявляет — float NewParameter;
1146 Если (NumAnchors <= 0)
1148   Записывает в NewParameter значение 0.f
1150 Иначе
1152   Объявляет — const ValueType OldAnchor = GetAnchorPoint(NumAnchors - 1);
1153   Объявляет — const float OldParameter = GetParameter(NumAnchors - 1);
1155   Объявляет — const float SegmentLength = ComputeSegmentLength(InAnchor.Anchor, OldAnchor, ParameterizationPolicy);
1156   Объявляет — const float NewParamByLength = OldParameter + SegmentLength;
1157   Объявляет — const float NewParamByStep = Param::NextDistinct(OldParameter);
1159   Записывает в NewParameter значение FMath::Max(NewParamByLength, NewParamByStep)
1162 Возвращает AppendAnchor(InAnchor, NewParameter)
```

<a id="sym-1438725"></a>

## UE::Geometry::Spline::TPolyBezierSpline::InsertAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1166 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::InsertAnchor(const FAnchor & InAnchor,float Parameter)
```

AST · строки 1166–1236

```
1168 Если (GetNumAnchorPoints() <= 0)
1170   Возвращает PrependAnchor(InAnchor, Parameter)
1173 Объявляет — const FInterval1f ParameterSpace = GetParameterSpace();
1175 Если (!ensureAlwaysMsgf(!ParameterSpace.IsEmpty(), TEXT("Parameter space is empty but we do not have an empty spline!")))
1177   Возвращает INDEX_NONE
1179 Иначе
1179   Если (Parameter < ParameterSpace.Min)
1181     Возвращает PrependAnchor(InAnchor, Parameter)
1183   Иначе
1183     Если (Parameter > ParameterSpace.Max)
1185       Возвращает AppendAnchor(InAnchor, Parameter)
1188 Объявляет — float LocalT;
1189 Объявляет — const int32 SegmentIndex = FindIndexForParameter(Parameter, LocalT);
1191 Если (SegmentIndex < 0 || SegmentIndex >= GetNumberOfSegments())
1195   Возвращает INDEX_NONE
1200 Если (IsClosingSegment(SegmentIndex))
1202   Возвращает AppendAnchor(InAnchor, Parameter)
1208 Объявляет — FInterval1f SegmentRange = GetSegmentParameterRange(SegmentIndex);
1210 Если (Parameter == SegmentRange.Min)
1212   Записывает в Parameter значение Param::NextDistinct(Parameter)
1214 Иначе
1214   Если (Parameter == SegmentRange.Max)
1216     Записывает в Parameter значение Param::PrevDistinct(Parameter)
1220 Если (Parameter <= SegmentRange.Min || Parameter >= SegmentRange.Max)
1222   Вызывает ensureAlways(false)
1223   Возвращает INDEX_NONE
1226 Объявляет — const int32 InsertIndex = SegmentIndex + 1;
1227 Вызывает Base::InsertValue(AnchorBase(InsertIndex) + 0, InAnchor.InHandle)
1228 Вызывает Base::InsertValue(AnchorBase(InsertIndex) + 1, InAnchor.Anchor)
1229 Вызывает Base::InsertValue(AnchorBase(InsertIndex) + 2, InAnchor.OutHandle)
1232 Объявляет — const int32 KnotIndex = Base::InsertKnot(FKnot(Parameter, Degree));
1233 Вызывает ensureAlways(InsertIndex == KnotIndex)
1235 Возвращает InsertIndex
```

<a id="sym-1438726"></a>

## UE::Geometry::Spline::TPolyBezierSpline::RemoveAnchor

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1243 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::RemoveAnchor(int32 PointIndex)
```

AST · строки 1243–1261

```
1245 Если (PointIndex < 0 || PointIndex >= GetNumAnchorPoints())
1247   Возвращает false
1250 Объявляет — const int32 BaseIdx = AnchorBase(PointIndex);
1251 Вызывает Base::RemoveValue(BaseIdx + 2)
1252 Вызывает Base::RemoveValue(BaseIdx + 1)
1253 Вызывает Base::RemoveValue(BaseIdx + 0)
1255 Вызывает Base::RemoveKnot(PointIndex)
1257 Вызывает ApplyClampedKnotsMultiplicity()
1258 Вызывает ApplyInternalKnotsMultiplicity()
1260 Возвращает true
```

<a id="sym-1438727"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SplitSegment

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1264 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::SplitSegment(int32 SegmentIndex,float SegmentT)
```

AST · строки 1264–1327

```
1266 Если (SegmentIndex < 0 || SegmentIndex >= GetNumberOfSegments())
1268   Возвращает false
1271 Объявляет — FInterval1f SegmentRange = GetSegmentParameterRange(SegmentIndex);
1272 Объявляет — float Parameter = SegmentRange.Interpolate(SegmentT);
1274 Если (Parameter == SegmentRange.Min)
1276   Записывает в Parameter значение Param::NextDistinct(Parameter)
1278 Иначе
1278   Если (Parameter == SegmentRange.Max)
1280     Записывает в Parameter значение Param::PrevDistinct(Parameter)
1284 Если (Parameter <= SegmentRange.Min || Parameter >= SegmentRange.Max)
1286   Возвращает false
1289 Объявляет — ValueType Position = Base::Evaluate(Parameter);
1291 Объявляет — FWindow Window;
1292 Если (!BuildRawWindowForSegment(SegmentIndex, Window))
1295   Возвращает false
1298 Объявляет — ValueType P0 = *Window[0];
1299 Объявляет — ValueType P1 = *Window[1];
1300 Объявляет — ValueType P2 = *Window[2];
1301 Объявляет — ValueType P3 = *Window[3];
1304 Объявляет — const float t = SegmentT;
1305 Объявляет — const float mt = 1.0f - t;
1308 Объявляет — ValueType Q0 = P0;
1309 Объявляет — ValueType Q1 = P0 * mt + P1 * t;
1310 Объявляет — ValueType Q2 = (P0 * mt + P1 * t) * mt + (P1 * mt + P2 * t) * t;
1311 Объявляет — ValueType Q3 = Position;
1313 Объявляет — ValueType R0 = Position;
1314 Объявляет — ValueType R1 = (P1 * mt + P2 * t) * mt + (P2 * mt + P3 * t) * t;
1315 Объявляет — ValueType R2 = P2 * mt + P3 * t;
1316 Объявляет — ValueType R3 = P3;
1319 Объявляет — TPair<int32, int32> SegmentAnchors = GetSegmentAnchors(SegmentIndex);
1320 Вызывает SetHandleOutOfAnchor(SegmentAnchors.Key, Q1)
1321 Вызывает SetHandleInOfAnchor(SegmentAnchors.Value, R2)
1324 Вызывает InsertAnchor(FAnchor { Q2, Q3, R1 }, Parameter)
1326 Возвращает true
```

<a id="sym-1438728"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetExpectedNumKnots

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1329 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::GetExpectedNumKnots() const
```

AST · строки 1329–1365

```
1331 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
1332 Объявляет — const int32 NumSegments = GetNumberOfSegments();
1334 Если (NumAnchors == 0)
1336   Возвращает 0
1338 Иначе
1338   Если (NumAnchors == 1)
1340     Если (Base::IsClosedLoop())
1342       Возвращает 3
1344     Иначе
1346       Возвращает 4
1350 Если (!HasClosingSegment())
1355   Возвращает 4 + (NumSegments - 1) * 3 + 4
1357 Иначе
1363   Возвращает 3 * (NumSegments + 1)
```

<a id="sym-1438729"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetKnotVector

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1367 · function

```
TArray<FKnot> UE::Geometry::Spline::TPolyBezierSpline::GetKnotVector() const
```

AST · строки 1367–1377

```
1369 Объявляет — TArray<FKnot> KnotVector = Base::GetKnotVector();
1371 Если (HasClosingSegment() && ensureAlwaysMsgf(KnotVector.Num() > 0, TEXT("Knot vector is empty, cannot compute the closing knot.")))
1373   Вызывает KnotVector.Add(FKnot(KnotVector.Last().Value + LoopKnotDelta, Degree))
1376 Возвращает KnotVector
```

<a id="sym-1438730"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetKnotVector

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1379 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::SetKnotVector(const TArray<FKnot> & NewKnots)
```

AST · строки 1379–1409

```
1381 Если (!Base::ValidateKnotVector(NewKnots))
1383   Возвращает false
1386 Записывает в Base::PairKnots значение NewKnots
1388 Если (HasClosingSegment())
1390   Объявляет — const int32 LastIdx = Base::PairKnots.Num() - 1;
1391   Объявляет — const float ClosingKnot = Base::PairKnots[LastIdx].Value;
1392   Объявляет — const float PrevKnot = Base::PairKnots[LastIdx - 1].Value;
1395   Записывает в LoopKnotDelta значение ClosingKnot - PrevKnot
1396   Вызывает ensure(LoopKnotDelta > 0.f)
1398   Вызывает Base::PairKnots.RemoveAt(LastIdx, 1, EAllowShrinking::Yes)
1401 Вызывает Base::MarkFlatKnotsCacheDirty()
1403 Вызывает UE_LOGF(LogSpline, Verbose, "Set knot vector (Direct) - Unique Knots: %d", Base::PairKnots.Num())
1406 Вызывает Base::PrintKnotVector()
1408 Возвращает true
```

<a id="sym-1438731"></a>

## UE::Geometry::Spline::TPolyBezierSpline::SetFindWindowOverride

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1411 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::SetFindWindowOverride(FFindWindowOverride Fn)
```

Выполняет присваивание FindWindowOverrideFn из Fn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1411–1411

```
1411 Записывает в FindWindowOverrideFn значение Fn
```

<a id="sym-1438732"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GetSegmentAnchors

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1416 · function

```
TPair<int32,int32> UE::Geometry::Spline::TPolyBezierSpline::GetSegmentAnchors(int32 SegmentIndex)
```

AST · строки 1416–1429

```
1418 Если (SegmentIndex < 0 || SegmentIndex >= GetNumberOfSegments())
1420   Возвращает { INDEX_NONE, INDEX_NONE }
1423 Если (IsClosingSegment(SegmentIndex))
1425   Возвращает { SegmentIndex, 0 }
1428 Возвращает { SegmentIndex, SegmentIndex + 1 }
```

<a id="sym-1438733"></a>

## UE::Geometry::Spline::TPolyBezierSpline::AnchorBase

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1431 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::AnchorBase(int32 i)
```

AST · строки 1431–1431

```
1431 Возвращает 3*i
```

<a id="sym-1438734"></a>

## UE::Geometry::Spline::TPolyBezierSpline::P0Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1433 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::P0Idx(int32 s)
```

AST · строки 1433–1433

```
1433 Возвращает AnchorBase(s) + 1
```

<a id="sym-1438735"></a>

## UE::Geometry::Spline::TPolyBezierSpline::P1Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1434 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::P1Idx(int32 s)
```

AST · строки 1434–1434

```
1434 Возвращает AnchorBase(s) + 2
```

<a id="sym-1438736"></a>

## UE::Geometry::Spline::TPolyBezierSpline::P2Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1435 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::P2Idx(int32 s)
```

Возвращает результат AnchorBase с аргументами s + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1435–1435

```
1435 Возвращает AnchorBase(s + 1)
```

<a id="sym-1438737"></a>

## UE::Geometry::Spline::TPolyBezierSpline::P3Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1436 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::P3Idx(int32 s)
```

AST · строки 1436–1436

```
1436 Возвращает AnchorBase(s + 1) + 1
```

<a id="sym-1438738"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Close_P0Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1438 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::Close_P0Idx(int32 NumAnchors)
```

AST · строки 1438–1438

```
1438 Возвращает AnchorBase(NumAnchors - 1) + 1
```

<a id="sym-1438739"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Close_P1Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1439 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::Close_P1Idx(int32 NumAnchors)
```

AST · строки 1439–1439

```
1439 Возвращает AnchorBase(NumAnchors - 1) + 2
```

<a id="sym-1438740"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Close_P2Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1440 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::Close_P2Idx()
```

Возвращает результат AnchorBase с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1440–1440

```
1440 Возвращает AnchorBase(0)
```

<a id="sym-1438741"></a>

## UE::Geometry::Spline::TPolyBezierSpline::Close_P3Idx

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1441 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::Close_P3Idx()
```

AST · строки 1441–1441

```
1441 Возвращает AnchorBase(0) + 1
```

<a id="sym-1438742"></a>

## UE::Geometry::Spline::TPolyBezierSpline::BuildRawWindowForSegment

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1448 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::BuildRawWindowForSegment(int32 SegmentIndex,FWindow & OutWindow) const
```

AST · строки 1448–1482

```
1450 Записывает в OutWindow значение {}
1452 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
1453 Если (NumAnchors < 2)
1455   Возвращает false
1458 Объявляет — const int32 NumSegments = GetNumberOfSegments();
1459 Если (SegmentIndex < 0 || SegmentIndex >= NumSegments)
1461   Возвращает false
1464 Объявляет — auto I = [this](int32 idx){ return &Base::Values[idx]; };
1466 Если (!IsClosingSegment(SegmentIndex))
1468   Записывает в OutWindow[0] значение I(P0Idx(SegmentIndex))
1469   Записывает в OutWindow[1] значение I(P1Idx(SegmentIndex))
1470   Записывает в OutWindow[2] значение I(P2Idx(SegmentIndex))
1471   Записывает в OutWindow[3] значение I(P3Idx(SegmentIndex))
1473 Иначе
1475   Записывает в OutWindow[0] значение I(Close_P0Idx(NumAnchors))
1476   Записывает в OutWindow[1] значение I(Close_P1Idx(NumAnchors))
1477   Записывает в OutWindow[2] значение I(Close_P2Idx())
1478   Записывает в OutWindow[3] значение I(Close_P3Idx())
1481 Возвращает Math::FSplineValidation::IsValidWindow<ValueType, Base::WindowSize>(OutWindow)
```

<a id="sym-1438743"></a>

## UE::Geometry::Spline::TPolyBezierSpline::BuildRawWindowForSegment::__anona419509d0102

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1464 · function

```
UE::Geometry::Spline::TPolyBezierSpline::BuildRawWindowForSegment::__anona419509d0102(int32 idx)
```

Лямбда AST · строки 1464–1464

```
1464 Захват лямбды — [this]
1464 Возвращает &Base::Values[idx]
```

<a id="sym-1438744"></a>

## UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1484 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout()
```

AST · строки 1484–1652

```
1486 Объявляет — const int32 NumValues = Base::Values.Num();
1489 Если (NumValues == 0)
1491   Завершает вызов без значения
1495 Выбор ветви — switch (NumValues)
1498   Ветка 1
1498     Операция — [[fallthrough]];
1499   Ветка 2
1499     Операция — [[fallthrough]];
1500   Ветка 3
1502     Объявляет — ValueType In(ForceInitToZero);
1503     Объявляет — ValueType A = Base::Values[0];
1504     Объявляет — ValueType Out(ForceInitToZero);
1506     Записывает в Base::Values значение { In, A, Out }
1507     Записывает в Base::PairKnots значение { FKnot( 0, GetExpectedNumKnots())}
1509     Вызывает Base::MarkFlatKnotsCacheDirty()
1511     Завершает вызов без значения
1514   Ветка default
1515     Выходит из ближайшего цикла или switch — break;
1526 Вызывает checkf(NumValues >= 4, TEXT("Legacy PolyBezier must have at least 1 segment (4 values minimum)"))
1529 Вызывает checkf(NumValues % 4 == 0, TEXT("Legacy PolyBezier layout mismatch (NumValues = %d)"), NumValues)
1532 Объявляет — const bool bClosed = Base::IsClosedLoop();
1534 Объявляет — const int32 NumSegments = NumValues / 4;
1536 Объявляет — const TArray<ValueType>& Legacy = Base::Values;
1539 Объявляет — const int32 NumAnchors = bClosed ? NumSegments : (NumSegments + 1);
1541 Объявляет — TArray<ValueType> NewValues;
1542 Вызывает NewValues.SetNumUninitialized(NumAnchors * 3)
1545 Объявляет — auto IndexP = [](int32 j) -> int32 { // P0 is at index 0. // For j > 0, P_j is the end of the (j-1)-th segment. return (j == 0) ? 0 : (3 + 4 * (j - 1)); };
1553 Объявляет — auto IndexC0 = [](int32 segIdx) -> int32 { // Segment segIdx starts at 4*segIdx: // [ P_j_or_dup, C0_j, C1_j, P_{j+1} ] return 1 + 4 * segIdx; };
1561 Объявляет — auto IndexC1 = [](int32 segIdx) -> int32 { return 2 + 4 * segIdx; };
1566 Цикл — for (int32 AnchorIdx = 0; AnchorIdx < NumAnchors; ++AnchorIdx)
1568   Объявляет — ValueType In(ForceInitToZero);
1569   Объявляет — ValueType A(ForceInitToZero);
1570   Объявляет — ValueType Out(ForceInitToZero);
1573   Объявляет — const int32 PIndex = IndexP(AnchorIdx);
1574   Вызывает check(Legacy.IsValidIndex(PIndex))
1575   Записывает в A значение Legacy[PIndex]
1578   Если (!bClosed)
1580     Если (AnchorIdx == 0)
1583       Записывает в In значение A
1585     Иначе
1588       Объявляет — const int32 PrevSeg = AnchorIdx - 1;
1589       Объявляет — const int32 C1Index = IndexC1(PrevSeg);
1590       Вызывает check(Legacy.IsValidIndex(C1Index))
1591       Записывает в In значение Legacy[C1Index]
1594   Иначе
1597     Объявляет — const int32 PrevSeg = (AnchorIdx == 0) ? (NumSegments - 1) : (AnchorIdx - 1);
1598     Объявляет — const int32 C1Index = IndexC1(PrevSeg);
1599     Вызывает check(Legacy.IsValidIndex(C1Index))
1600     Записывает в In значение Legacy[C1Index]
1604   Если (!bClosed)
1606     Если (AnchorIdx < NumSegments)
1608       Объявляет — const int32 C0Index = IndexC0(AnchorIdx);
1609       Вызывает check(Legacy.IsValidIndex(C0Index))
1610       Записывает в Out значение Legacy[C0Index]
1612     Иначе
1615       Записывает в Out значение A
1618   Иначе
1621     Объявляет — const int32 Seg = AnchorIdx;
1622     Объявляет — const int32 C0Index = IndexC0(Seg);
1623     Вызывает check(Legacy.IsValidIndex(C0Index))
1624     Записывает в Out значение Legacy[C0Index]
1627   Объявляет — const int32 NewBase = AnchorIdx * 3;
1628   Записывает в NewValues[NewBase + 0] значение In
1629   Записывает в NewValues[NewBase + 1] значение A
1630   Записывает в NewValues[NewBase + 2] значение Out
1633 Записывает в Base::Values значение MoveTemp(NewValues)
1638 Если (bClosed && Base::PairKnots.Num() > 2)
1640   Объявляет — const int32 LastIdx = Base::PairKnots.Num() - 1;
1641   Объявляет — const float ClosingKnot = Base::PairKnots[LastIdx].Value;
1642   Объявляет — const float PrevKnot = Base::PairKnots[LastIdx - 1].Value;
1645   Записывает в LoopKnotDelta значение ClosingKnot - PrevKnot
1647   Вызывает Base::PairKnots.RemoveAt(LastIdx, 1, EAllowShrinking::Yes)
1651 Вызывает Base::MarkFlatKnotsCacheDirty()
```

<a id="sym-1438745"></a>

## UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout::__anona419509d0202

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1546 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout::__anona419509d0202(int32 j)
```

Лямбда AST · строки 1546–1550

```
1545 Захват лямбды — []
1549 Возвращает (j == 0) ? 0 : (3 + 4 * (j - 1))
```

<a id="sym-1438746"></a>

## UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout::__anona419509d0302

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1554 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout::__anona419509d0302(int32 segIdx)
```

Лямбда AST · строки 1554–1558

```
1553 Захват лямбды — []
1557 Возвращает 1 + 4 * segIdx
```

<a id="sym-1438747"></a>

## UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout::__anona419509d0402

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1562 · function

```
int32 UE::Geometry::Spline::TPolyBezierSpline::MigrateLegacyBezierLayout::__anona419509d0402(int32 segIdx)
```

Лямбда AST · строки 1562–1564

```
1561 Захват лямбды — []
1563 Возвращает 2 + 4 * segIdx
```

<a id="sym-1438748"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GenerateDistanceKnotsForBezier

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1659 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::GenerateDistanceKnotsForBezier(EParameterizationPolicy Mode)
```

AST · строки 1659–1813

```
1661 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GenerateDistanceKnotsForBezier)
1668 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
1670 Если (NumAnchors <= 0)
1672   Вызывает Base::PairKnots.Reset()
1673   Вызывает Base::MarkFlatKnotsCacheDirty()
1674   Завершает вызов без значения
1676 Иначе
1676   Если (NumAnchors == 1)
1679     Записывает в Base::PairKnots значение { FKnot(0.f, GetExpectedNumKnots()) }
1680     Вызывает Base::MarkFlatKnotsCacheDirty()
1681     Завершает вызов без значения
1685 Объявляет — const int32 NumSegments = GetNumberOfSegments();
1686 Вызывает ensureAlways(NumSegments > 0)
1688 Объявляет — TArray<float> SegmentLengths;
1689 Вызывает SegmentLengths.Reserve(NumSegments)
1694 Объявляет — const bool bClosed = HasClosingSegment();
1696 Цикл — for (int32 i = 0; i < NumSegments; ++i)
1698   Объявляет — const int32 StartAnchorIdx = i;
1699   Объявляет — const int32 EndAnchorIdx = bClosed ? (i + 1) % NumAnchors : (i + 1);
1703   Объявляет — const ValueType& P0 = Base::Values[AnchorBase(StartAnchorIdx) + 1];
1704   Объявляет — const ValueType& P3 = Base::Values[AnchorBase(EndAnchorIdx) + 1];
1706   Вызывает SegmentLengths.Add(ComputeSegmentLength(P0, P3, Mode))
1715 Объявляет — auto SafeAdd = [](float Val, float Offset) -> float { if (Offset == 0.f) return Val; const float Result = Val + Offset; if (Result != Val) return Result; // Guaranteed one-step progress even under FTZ/DAZ: return UE::Geometry::Spline::Param::Step( Val, Offset > 0.f ? UE::Geometry::Spline::Param::EDir::Right : UE::Geometry::Spline::Param::EDir::Left); };
1729 Вызывает Base::PairKnots.Reset()
1731 Объявляет — FValidKnotSearchParams SearchParams;
1732 Записывает в SearchParams.bSearchLeft значение false
1734 Объявляет — FKnotSearchCache SearchCache{ Base::PairKnots };
1736 Объявляет — const auto InsertKnotAndUpdateCache = [this, &SearchCache, &SearchParams](uint32 InMultiplicity) { const float KnotValue = Base::GetNearestAvailableKnotValue(SearchParams, SearchCache); SearchCache.KnotValuesSet.Add(Param::NormalizeKey(KnotValue)); Base::InsertKnot(FKnot(KnotValue, InMultiplicity)); };
1743 Объявляет — constexpr int32 EndMult = Degree + 1;
1744 Объявляет — constexpr int32 InteriorMult = Degree;
1745 Если (!bClosed)
1751   Записывает в SearchParams.DesiredParameter значение 0.f
1752   Вызывает InsertKnotAndUpdateCache(EndMult)
1755   Объявляет — float AccumLength = 0.0f;
1756   Цикл — for (int32 i = 0; i < NumSegments - 1; ++i)
1758     Если (i < SegmentLengths.Num())
1760       Записывает в AccumLength значение SafeAdd(AccumLength, SegmentLengths[i])
1763       Записывает в SearchParams.DesiredParameter значение AccumLength
1766       Вызывает InsertKnotAndUpdateCache(InteriorMult)
1771   Записывает в SearchParams.DesiredParameter значение SafeAdd( AccumLength, SegmentLengths.Num() > 0 ? SegmentLengths.Last() : 0.0f)
1775   Вызывает InsertKnotAndUpdateCache(EndMult)
1777 Иначе
1785   Объявляет — float AccumLength = 0.0f;
1788   Цикл — for (int32 BoundaryIdx = 0; BoundaryIdx < NumSegments; ++BoundaryIdx)
1790     Записывает в SearchParams.DesiredParameter значение AccumLength
1791     Вызывает InsertKnotAndUpdateCache(InteriorMult)
1793     Если (BoundaryIdx < SegmentLengths.Num())
1796       Если (BoundaryIdx == NumSegments - 1)
1798         Записывает в LoopKnotDelta значение SegmentLengths[BoundaryIdx]
1801       Записывает в AccumLength значение SafeAdd(AccumLength, SegmentLengths[BoundaryIdx])
1804   Если (NumSegments == 0 || SegmentLengths.Num() == 0)
1806     Записывает в LoopKnotDelta значение 0.0f
1812 Вызывает Base::MarkFlatKnotsCacheDirty()
```

<a id="sym-1438749"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GenerateDistanceKnotsForBezier::__anona419509d0502

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1716 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::GenerateDistanceKnotsForBezier::__anona419509d0502(float Val, float Offset)
```

Лямбда AST · строки 1716–1726

```
1715 Захват лямбды — []
1717 Если (Offset == 0.f)
1717   Возвращает Val
1719 Объявляет — const float Result = Val + Offset;
1720 Если (Result != Val)
1720   Возвращает Result
1723 Возвращает UE::Geometry::Spline::Param::Step( Val, Offset > 0.f ? UE::Geometry::Spline::Param::EDir::Right : UE::Geometry::Spline::Param::EDir::Left)
```

<a id="sym-1438750"></a>

## UE::Geometry::Spline::TPolyBezierSpline::GenerateDistanceKnotsForBezier::__anona419509d0602

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1737 · function

```
UE::Geometry::Spline::TPolyBezierSpline::GenerateDistanceKnotsForBezier::__anona419509d0602(uint32 InMultiplicity)
```

Лямбда AST · строки 1737–1741

```
1736 Захват лямбды — [this, &SearchCache, &SearchParams]
1738 Объявляет — const float KnotValue = Base::GetNearestAvailableKnotValue(SearchParams, SearchCache);
1739 Вызывает SearchCache.KnotValuesSet.Add(Param::NormalizeKey(KnotValue))
1740 Вызывает Base::InsertKnot(FKnot(KnotValue, InMultiplicity))
```

<a id="sym-1438751"></a>

## UE::Geometry::Spline::TPolyBezierSpline::FindWindow

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1815 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::FindWindow(float Parameter,FWindow & OutWindow,FWindowStore & Scratch) const
```

AST · строки 1815–1842

```
1817 Записывает в OutWindow значение {}
1818 Объявляет — const int32 NumAnchors = GetNumAnchorPoints();
1819 Если (NumAnchors < 2)
1821   Завершает вызов без значения
1824 Объявляет — float LocalT;
1825 Объявляет — int32 SegmentIndex = FindIndexForParameter(Parameter, LocalT);
1827 Если (SegmentIndex == INDEX_NONE)
1829   Завершает вызов без значения
1832 Если (!BuildRawWindowForSegment(SegmentIndex, OutWindow))
1834   Завершает вызов без значения
1837 Если (FindWindowOverrideFn)
1839   Объявляет — const FInterval1f SegmentRange = GetSegmentParameterRange(SegmentIndex);
1840   Вызывает FindWindowOverrideFn(OutWindow, SegmentIndex, SegmentRange, Scratch)
```

<a id="sym-1438752"></a>

## UE::Geometry::Spline::TPolyBezierSpline::InterpolateWindow

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1844 · function

```
ValueType UE::Geometry::Spline::TPolyBezierSpline::InterpolateWindow(TArrayView<const ValueType * const> Window,float Parameter) const
```

AST · строки 1844–1860

```
1846 Если (Window.Num() < 4)
1848   Возвращает Math::FSplineValidation::GetDefaultValue<ValueType>()
1851 Объявляет — float LocalT;
1852 Объявляет — int32 SegmentIndex = FindIndexForParameter(Parameter, LocalT);
1854 Если (SegmentIndex == INDEX_NONE)
1856   Возвращает Math::FSplineValidation::GetDefaultValue<ValueType>()
1859 Возвращает TSplineInterpolationPolicy<ValueType>::InterpolateCubic(Window, LocalT)
```

<a id="sym-1438753"></a>

## UE::Geometry::Spline::TPolyBezierSpline::FindLocalParameterNearestToPosition

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1870 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::FindLocalParameterNearestToPosition(int32 SegmentIndex,const ValueType & Position,float & OutSquaredDistance) const
```

AST · строки 1870–1894

```
1875 Объявляет — int32 NumSegments = GetNumberOfSegments();
1877 Если (SegmentIndex < 0 || SegmentIndex >= NumSegments)
1879   Записывает в OutSquaredDistance значение TNumericLimits<float>::Max()
1880   Возвращает 0.0f
1884 Объявляет — float GlobalParam = FindNearestOnSegment(Position, SegmentIndex, OutSquaredDistance);
1887 Объявляет — FInterval1f SegmentRange = GetSegmentParameterRange(SegmentIndex);
1888 Объявляет — float SegmentLength = SegmentRange.Max - SegmentRange.Min;
1890 Если (SegmentLength == 0.f)
1891   Возвращает 0.0f
1893 Возвращает (GlobalParam - SegmentRange.Min) / SegmentLength
```

<a id="sym-1438754"></a>

## UE::Geometry::Spline::TPolyBezierSpline::HasClosingSegment

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1899 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::HasClosingSegment() const
```

AST · строки 1899–1902

```
1901 Возвращает Base::IsClosedLoop() && GetNumAnchorPoints() > 1
```

<a id="sym-1438755"></a>

## UE::Geometry::Spline::TPolyBezierSpline::IsClosingSegment

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1909 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::IsClosingSegment(int32 SegmentIndex) const
```

AST · строки 1909–1912

```
1911 Возвращает HasClosingSegment() && (SegmentIndex == GetNumAnchorPoints() - 1)
```

<a id="sym-1438756"></a>

## UE::Geometry::Spline::TPolyBezierSpline::IsValidSegmentIndex

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1919 · function

```
bool UE::Geometry::Spline::TPolyBezierSpline::IsValidSegmentIndex(int32 Index) const
```

AST · строки 1919–1923

```
1921 Объявляет — int32 NumSegments = GetNumberOfSegments();
1922 Возвращает Index >= 0 && Index < NumSegments
```

<a id="sym-1438757"></a>

## UE::Geometry::Spline::TPolyBezierSpline::ComputeSegmentLength

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1928 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::ComputeSegmentLength(const ValueType & P0,const ValueType & P3,EParameterizationPolicy ParameterizationPolicy)
```

AST · строки 1928–1943

```
1933 Выбор ветви — switch (ParameterizationPolicy)
1935   Ветка EParameterizationPolicy::ChordLength
1936     Возвращает static_cast<float>(Math::Distance(P0, P3))
1937   Ветка EParameterizationPolicy::Centripetal
1938     Возвращает static_cast<float>(Math::CentripetalDistance(P0, P3))
1939   Ветка EParameterizationPolicy::Uniform
1940   Ветка default
1941     Возвращает 1.0f
```

<a id="sym-1438758"></a>

## UE::Geometry::Spline::TPolyBezierSpline::ApplyInternalKnotsMultiplicity

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1948 · function

```
void UE::Geometry::Spline::TPolyBezierSpline::ApplyInternalKnotsMultiplicity()
```

AST · строки 1948–1955

```
1951 Цикл — for (int32 i = 1; i < Base::PairKnots.Num() - 1; ++i)
1953   Записывает в Base::PairKnots[i].Multiplicity значение Degree
```

<a id="sym-1438759"></a>

## UE::Geometry::Spline::TPolyBezierSpline::PointDistanceSqToSegmentBBox

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1971 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::PointDistanceSqToSegmentBBox(const ValueType & Point,int32 SegmentIndex) const
```

AST · строки 1971–1974

```
1973 Возвращает 0
```

<a id="sym-1438760"></a>

## UE::Geometry::Spline::TPolyBezierSpline::PointDistanceSqToSegmentBBox

Source/Runtime/GeometryCore/Public/Splines/PolyBezierSpline.h, строка 1977 · function

```
float UE::Geometry::Spline::TPolyBezierSpline::PointDistanceSqToSegmentBBox(const ValueType & Point,int32 SegmentIndex) const
```

AST · строки 1977–1980

```
1979 Возвращает 0
```

<a id="sym-1438761"></a>

## UE::Geometry::Spline::TSplineWrapper::~TSplineWrapper

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 29 · prototype

```
UE::Geometry::Spline::TSplineWrapper::~TSplineWrapper()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438762"></a>

## UE::Geometry::Spline::TSplineWrapper::Clear

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 32 · function

```
void UE::Geometry::Spline::TSplineWrapper::Clear()
```

Передаёт управление InternalSpline.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–32

```
32 Вызывает InternalSpline.Clear()
```

<a id="sym-1438763"></a>

## UE::Geometry::Spline::TSplineWrapper::IsEqual

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 33 · function

```
bool UE::Geometry::Spline::TSplineWrapper::IsEqual(const ISplineInterface * OtherSpline) const
```

Возвращает результат InternalSpline.IsEqual с аргументами OtherSpline. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает InternalSpline.IsEqual(OtherSpline)
```

<a id="sym-1438764"></a>

## UE::Geometry::Spline::TSplineWrapper::GetNumberOfSegments

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 34 · function

```
int32 UE::Geometry::Spline::TSplineWrapper::GetNumberOfSegments() const
```

Возвращает результат InternalSpline.GetNumberOfSegments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает InternalSpline.GetNumberOfSegments()
```

<a id="sym-1438765"></a>

## UE::Geometry::Spline::TSplineWrapper::GetSegmentParameterRange

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 35 · function

```
FInterval1f UE::Geometry::Spline::TSplineWrapper::GetSegmentParameterRange(int32 SegmentIndex) const
```

Возвращает результат InternalSpline.GetSegmentParameterRange с аргументами SegmentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает InternalSpline.GetSegmentParameterRange(SegmentIndex)
```

<a id="sym-1438766"></a>

## UE::Geometry::Spline::TSplineWrapper::Serialize

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 36 · function

```
bool UE::Geometry::Spline::TSplineWrapper::Serialize(FArchive & Ar)
```

AST · строки 36–45

```
39 Если (!TSplineInterface<ValueType>::Serialize(Ar))
41   Возвращает false
44 Возвращает InternalSpline.Serialize(Ar)
```

<a id="sym-1438767"></a>

## UE::Geometry::Spline::TSplineWrapper::GetValueTypeName

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 46 · function

```
FString UE::Geometry::Spline::TSplineWrapper::GetValueTypeName() const
```

Возвращает результат InternalSpline.GetValueTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает InternalSpline.GetValueTypeName()
```

<a id="sym-1438768"></a>

## UE::Geometry::Spline::TSplineWrapper::GetImplementationName

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 47 · function

```
FString UE::Geometry::Spline::TSplineWrapper::GetImplementationName() const
```

Возвращает результат InternalSpline.GetImplementationName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает InternalSpline.GetImplementationName()
```

<a id="sym-1438769"></a>

## UE::Geometry::Spline::TSplineWrapper::GetParameterSpace

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 48 · function

```
FInterval1f UE::Geometry::Spline::TSplineWrapper::GetParameterSpace() const
```

Возвращает результат InternalSpline.GetParameterSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает InternalSpline.GetParameterSpace()
```

<a id="sym-1438770"></a>

## UE::Geometry::Spline::TSplineWrapper::SetClosedLoop

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 49 · function

```
void UE::Geometry::Spline::TSplineWrapper::SetClosedLoop(bool bClosed)
```

Передаёт управление InternalSpline.SetClosedLoop с аргументами bClosed. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает InternalSpline.SetClosedLoop(bClosed)
```

<a id="sym-1438771"></a>

## UE::Geometry::Spline::TSplineWrapper::IsClosedLoop

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 50 · function

```
bool UE::Geometry::Spline::TSplineWrapper::IsClosedLoop() const
```

Возвращает результат InternalSpline.IsClosedLoop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает InternalSpline.IsClosedLoop()
```

<a id="sym-1438772"></a>

## UE::Geometry::Spline::TSplineWrapper::SetPreInfinityMode

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 55 · function

```
void UE::Geometry::Spline::TSplineWrapper::SetPreInfinityMode(EOutOfBoundsHandlingMode InMode)
```

AST · строки 55–59

```
57 Вызывает InternalSpline.SetPreInfinityMode(InMode)
58 Записывает в TSplineInterface<ValueType>::PreInfinityMode значение InMode
```

<a id="sym-1438773"></a>

## UE::Geometry::Spline::TSplineWrapper::SetPostInfinityMode

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 62 · function

```
void UE::Geometry::Spline::TSplineWrapper::SetPostInfinityMode(EOutOfBoundsHandlingMode InMode)
```

AST · строки 62–66

```
64 Вызывает InternalSpline.SetPostInfinityMode(InMode)
65 Записывает в TSplineInterface<ValueType>::PostInfinityMode значение InMode
```

<a id="sym-1438774"></a>

## UE::Geometry::Spline::TSplineWrapper::GetPreInfinityMode

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 68 · function

```
EOutOfBoundsHandlingMode UE::Geometry::Spline::TSplineWrapper::GetPreInfinityMode() const
```

Возвращает результат InternalSpline.GetPreInfinityMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает InternalSpline.GetPreInfinityMode()
```

<a id="sym-1438775"></a>

## UE::Geometry::Spline::TSplineWrapper::GetPostInfinityMode

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 69 · function

```
EOutOfBoundsHandlingMode UE::Geometry::Spline::TSplineWrapper::GetPostInfinityMode() const
```

Возвращает результат InternalSpline.GetPostInfinityMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает InternalSpline.GetPostInfinityMode()
```

<a id="sym-1438776"></a>

## UE::Geometry::Spline::TSplineWrapper::EvaluateImpl

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 71 · function

```
ValueType UE::Geometry::Spline::TSplineWrapper::EvaluateImpl(float Parameter) const
```

Возвращает результат InternalSpline.EvaluateImpl с аргументами Parameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает InternalSpline.EvaluateImpl(Parameter)
```

<a id="sym-1438777"></a>

## UE::Geometry::Spline::TSplineWrapper::FindNearest

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 72 · function

```
float UE::Geometry::Spline::TSplineWrapper::FindNearest(const ValueType & Point,float & OutSquaredDistance) const
```

Возвращает результат InternalSpline.FindNearest с аргументами Point, OutSquaredDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает InternalSpline.FindNearest(Point, OutSquaredDistance)
```

<a id="sym-1438778"></a>

## UE::Geometry::Spline::TSplineWrapper::Clone

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 74 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::TSplineWrapper::Clone() const
```

AST · строки 74–86

```
76 Объявляет — TUniquePtr<TSplineWrapper<SplineType>> ClonedWrapper = MakeUnique<TSplineWrapper<SplineType>>();
79 Записывает в ClonedWrapper->InternalSpline значение InternalSpline
82 Записывает в ClonedWrapper->PreInfinityMode значение this->PreInfinityMode
83 Записывает в ClonedWrapper->PostInfinityMode значение this->PostInfinityMode
85 Возвращает ClonedWrapper
```

<a id="sym-1438779"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 87 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,TSplineWrapper & SplineWrapper)
```

Границы Ctags · строки 87–91

```
89 Вызывает SplineWrapper.Serialize(Ar)
90 Возвращает Ar
```

<a id="sym-1438780"></a>

## UE::Geometry::Spline::CreateSplineFromArchive

Source/Runtime/GeometryCore/Public/Splines/Spline.h, строка 99 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::CreateSplineFromArchive(FArchive & Ar)
```

AST · строки 99–134

```
102 Объявляет — int64 OriginalPos = Ar.Tell();
105 Объявляет — int32 Version;
106 Операция — Ar << Version
108 Если (Version < 1)
110   Вызывает UE_LOGF(LogSpline, Error, "Unsupported spline serialization version: %d", Version)
111   Возвращает nullptr
115 Объявляет — FSplineTypeRegistry::TypeId TypeId;
116 Операция — Ar << TypeId
119 Объявляет — TUniquePtr<ISplineInterface> Result = FSplineTypeRegistry::CreateSpline(TypeId);
121 Если (!Result)
123   Вызывает UE_LOGF(LogSpline, Error, "Failed to create spline type 0x%08X", TypeId)
124   Возвращает nullptr
128 Вызывает Ar.Seek(OriginalPos)
131 Вызывает Result->Serialize(Ar)
133 Возвращает Result
```

<a id="sym-1438781"></a>

## UE::Geometry::Spline::ISplineInterface::~ISplineInterface

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 37 · prototype

```
UE::Geometry::Spline::ISplineInterface::~ISplineInterface()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438782"></a>

## UE::Geometry::Spline::ISplineInterface::Clear

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 39 · prototype

```
void UE::Geometry::Spline::ISplineInterface::Clear()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438783"></a>

## UE::Geometry::Spline::ISplineInterface::Clone

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 40 · prototype

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::ISplineInterface::Clone() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438784"></a>

## UE::Geometry::Spline::ISplineInterface::IsEqual

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 41 · prototype

```
bool UE::Geometry::Spline::ISplineInterface::IsEqual(const ISplineInterface * OtherSpline) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438785"></a>

## UE::Geometry::Spline::ISplineInterface::GetValueTypeName

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 43 · prototype

```
FString UE::Geometry::Spline::ISplineInterface::GetValueTypeName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438786"></a>

## UE::Geometry::Spline::ISplineInterface::GetImplementationName

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 44 · prototype

```
FString UE::Geometry::Spline::ISplineInterface::GetImplementationName() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438787"></a>

## UE::Geometry::Spline::ISplineInterface::GetParameterSpace

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 45 · prototype

```
FInterval1f UE::Geometry::Spline::ISplineInterface::GetParameterSpace() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438788"></a>

## UE::Geometry::Spline::ISplineInterface::SetClosedLoop

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 46 · prototype

```
void UE::Geometry::Spline::ISplineInterface::SetClosedLoop(bool bClosed)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438789"></a>

## UE::Geometry::Spline::ISplineInterface::IsClosedLoop

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 47 · prototype

```
bool UE::Geometry::Spline::ISplineInterface::IsClosedLoop() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438790"></a>

## UE::Geometry::Spline::ISplineInterface::GetTypeId

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 52 · prototype

```
FSplineTypeId::IdType UE::Geometry::Spline::ISplineInterface::GetTypeId() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438791"></a>

## UE::Geometry::Spline::ISplineInterface::GetNumberOfSegments

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 54 · prototype

```
int32 UE::Geometry::Spline::ISplineInterface::GetNumberOfSegments() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438792"></a>

## UE::Geometry::Spline::ISplineInterface::GetSegmentParameterRange

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 55 · prototype

```
FInterval1f UE::Geometry::Spline::ISplineInterface::GetSegmentParameterRange(int32 SegmentIndex) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438793"></a>

## UE::Geometry::Spline::ISplineInterface::Serialize

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 57 · function

```
bool UE::Geometry::Spline::ISplineInterface::Serialize(FArchive & Ar)
```

AST · строки 57–77

```
60 Объявляет — int32 Version = 1;
61 Операция — Ar << Version
63 Если (Ar.IsSaving())
66   Объявляет — FSplineTypeId::IdType TypeId = GetTypeId();
67   Операция — Ar << TypeId
69 Иначе
72   Объявляет — FSplineTypeId::IdType TypeId;
73   Операция — Ar << TypeId
76 Возвращает true
```

<a id="sym-1438794"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 79 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,ISplineInterface & Spline)
```

Границы Ctags · строки 79–83

```
81 Вызывает Spline.Serialize(Ar)
82 Возвращает Ar
```

<a id="sym-1438795"></a>

## UE::Geometry::Spline::TSplineInterface::TSplineInterface

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 101 · function

```
UE::Geometry::Spline::TSplineInterface::TSplineInterface()
```

AST · строки 101–108

```
104 Если (TypeName.IsEmpty())
106   Записывает в TypeName значение TSplineValueTypeTraits<ValueType>::Name
```

<a id="sym-1438796"></a>

## UE::Geometry::Spline::TSplineInterface::~TSplineInterface

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 110 · prototype

```
UE::Geometry::Spline::TSplineInterface::~TSplineInterface()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438797"></a>

## UE::Geometry::Spline::TSplineInterface::Evaluate

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 117 · function

```
ValueType UE::Geometry::Spline::TSplineInterface::Evaluate(float Parameter) const
```

AST · строки 117–125

```
119 Если (GetParameterSpace().IsEmpty())
121   Возвращает ValueType()
124 Возвращает EvaluateImpl(HandleOutOfBounds(Parameter))
```

<a id="sym-1438798"></a>

## UE::Geometry::Spline::TSplineInterface::FindNearest

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 133 · prototype

```
float UE::Geometry::Spline::TSplineInterface::FindNearest(const ValueType & Point,float & OutSquaredDistance) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438799"></a>

## UE::Geometry::Spline::TSplineInterface::Serialize

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 138 · function

```
bool UE::Geometry::Spline::TSplineInterface::Serialize(FArchive & Ar)
```

AST · строки 138–157

```
141 Если (!ISplineInterface::Serialize(Ar))
143   Возвращает false
146 Объявляет — uint8 PreMode = static_cast<uint8>(PreInfinityMode);
147 Объявляет — uint8 PostMode = static_cast<uint8>(PostInfinityMode);
148 Операция — Ar << PreMode
149 Операция — Ar << PostMode
151 Если (Ar.IsLoading())
153   Записывает в PreInfinityMode значение static_cast<EOutOfBoundsHandlingMode>(PreMode)
154   Записывает в PostInfinityMode значение static_cast<EOutOfBoundsHandlingMode>(PostMode)
156 Возвращает true
```

<a id="sym-1438800"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 159 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,TSplineInterface & Spline)
```

Границы Ctags · строки 159–163

```
161 Вызывает Spline.Serialize(Ar)
162 Возвращает Ar
```

<a id="sym-1438801"></a>

## UE::Geometry::Spline::TSplineInterface::GetTypeId

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 168 · function

```
FSplineTypeId::IdType UE::Geometry::Spline::TSplineInterface::GetTypeId() const
```

AST · строки 168–168

```
168 Возвращает 0
```

<a id="sym-1438802"></a>

## UE::Geometry::Spline::TSplineInterface::SetTypeName

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 173 · function

```
void UE::Geometry::Spline::TSplineInterface::SetTypeName(const FString & InTypeName)
```

Выполняет присваивание TypeName из InTypeName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в TypeName значение InTypeName
```

<a id="sym-1438803"></a>

## UE::Geometry::Spline::TSplineInterface::GetValueTypeName

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 174 · function

```
FString UE::Geometry::Spline::TSplineInterface::GetValueTypeName() const
```

AST · строки 174–174

```
174 Возвращает TypeName
```

<a id="sym-1438804"></a>

## UE::Geometry::Spline::TSplineInterface::SetPreInfinityMode

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 177 · function

```
void UE::Geometry::Spline::TSplineInterface::SetPreInfinityMode(EOutOfBoundsHandlingMode InMode)
```

Выполняет присваивание PreInfinityMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в PreInfinityMode значение InMode
```

<a id="sym-1438805"></a>

## UE::Geometry::Spline::TSplineInterface::SetPostInfinityMode

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 180 · function

```
void UE::Geometry::Spline::TSplineInterface::SetPostInfinityMode(EOutOfBoundsHandlingMode InMode)
```

Выполняет присваивание PostInfinityMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в PostInfinityMode значение InMode
```

<a id="sym-1438806"></a>

## UE::Geometry::Spline::TSplineInterface::GetPreInfinityMode

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 183 · function

```
EOutOfBoundsHandlingMode UE::Geometry::Spline::TSplineInterface::GetPreInfinityMode() const
```

AST · строки 183–183

```
183 Возвращает PreInfinityMode
```

<a id="sym-1438807"></a>

## UE::Geometry::Spline::TSplineInterface::GetPostInfinityMode

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 186 · function

```
EOutOfBoundsHandlingMode UE::Geometry::Spline::TSplineInterface::GetPostInfinityMode() const
```

AST · строки 186–186

```
186 Возвращает PostInfinityMode
```

<a id="sym-1438808"></a>

## UE::Geometry::Spline::TSplineInterface::HandleOutOfBounds

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 194 · function

```
float UE::Geometry::Spline::TSplineInterface::HandleOutOfBounds(float Parameter) const
```

AST · строки 194–228

```
196 Объявляет — FInterval1f ParentSpaceRange = GetParameterSpace();
197 Если (Parameter < ParentSpaceRange.Min)
199   Выбор ветви — switch (PreInfinityMode)
201     Ветка EOutOfBoundsHandlingMode::Zero
202       Возвращает 0.0f
203     Ветка EOutOfBoundsHandlingMode::Constant
204       Возвращает ParentSpaceRange.Min
205     Ветка EOutOfBoundsHandlingMode::Cycle
207       Объявляет — const float Range = ParentSpaceRange.Length();
208       Возвращает FMath::Fmod(Parameter - ParentSpaceRange.Min, Range) + ParentSpaceRange.Min
212 Иначе
212   Если (Parameter > ParentSpaceRange.Max)
214     Выбор ветви — switch (PostInfinityMode)
216       Ветка EOutOfBoundsHandlingMode::Zero
217         Возвращает 0.0f
218       Ветка EOutOfBoundsHandlingMode::Constant
219         Возвращает ParentSpaceRange.Max
220       Ветка EOutOfBoundsHandlingMode::Cycle
222         Объявляет — const float Range = ParentSpaceRange.Length();
223         Возвращает FMath::Fmod(Parameter - ParentSpaceRange.Min, Range) + ParentSpaceRange.Min
227 Возвращает Parameter
```

<a id="sym-1438809"></a>

## UE::Geometry::Spline::TSplineInterface::EvaluateImpl

Source/Runtime/GeometryCore/Public/Splines/SplineInterfaces.h, строка 233 · prototype

```
ValueType UE::Geometry::Spline::TSplineInterface::EvaluateImpl(float Parameter) const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1438810"></a>

## UE::Geometry::Spline::Internal::FloatToBits

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 23 · function

```
uint32 UE::Geometry::Spline::Internal::FloatToBits(float f)
```

AST · строки 23–28

```
25 Объявляет — uint32 u;
26 Вызывает FMemory::Memcpy(&u, &f, sizeof(float))
27 Возвращает u
```

<a id="sym-1438811"></a>

## UE::Geometry::Spline::Internal::BitsToFloat

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 30 · function

```
float UE::Geometry::Spline::Internal::BitsToFloat(uint32 u)
```

AST · строки 30–35

```
32 Объявляет — float f;
33 Вызывает FMemory::Memcpy(&f, &u, sizeof(float))
34 Возвращает f
```

<a id="sym-1438812"></a>

## UE::Geometry::Spline::Internal::ToOrdered

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 38 · function

```
uint32 UE::Geometry::Spline::Internal::ToOrdered(float f)
```

AST · строки 38–45

```
40 Объявляет — const uint32 u = FloatToBits(f);
41 Объявляет — const bool neg = (u & 0x80000000u) != 0;
42 Возвращает neg ? ~u : (u ^ 0x80000000u)
```

<a id="sym-1438813"></a>

## UE::Geometry::Spline::Internal::FromOrdered

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 47 · function

```
float UE::Geometry::Spline::Internal::FromOrdered(uint32 ordered)
```

AST · строки 47–53

```
49 Объявляет — const uint32 u = (ordered & 0x80000000u) ? (ordered ^ 0x80000000u) : ~ordered;
52 Возвращает BitsToFloat(u)
```

<a id="sym-1438814"></a>

## UE::Geometry::Spline::Internal::NextafterNoSubnormal

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 58 · function

```
float UE::Geometry::Spline::Internal::NextafterNoSubnormal(float from,bool bStepRight)
```

AST · строки 58–107

```
60 Если (FMath::IsNaN(from) || !FMath::IsFinite(from))
62   Возвращает from
64 Если (from == 0.0f)
66   Объявляет — const float minNorm = std::numeric_limits<float>::min();
67   Возвращает bStepRight ? +minNorm : -minNorm
72 Объявляет — uint32 ordered = ToOrdered(from);
73 Если (bStepRight)
75   Операция — ++ordered
77 Иначе
79   Операция — --ordered
81 Объявляет — float y = FromOrdered(ordered);
83 Объявляет — const float minNorm = std::numeric_limits<float>::min();
84 Объявляет — const float ay = FMath::Abs(y);
85 Если (ay > 0.0f && ay < minNorm)
88   Объявляет — const float snapped = std::copysign(minNorm, y);
90   Если (snapped == from)
93     Записывает в y значение std::copysign(0.0f, y)
95   Иначе
97     Записывает в y значение snapped
100 Если (!FMath::IsFinite(y))
102   Записывает в y значение bStepRight ? +std::numeric_limits<float>::max() : -std::numeric_limits<float>::max()
106 Возвращает y
```

<a id="sym-1438815"></a>

## UE::Geometry::Spline::Internal::NormalizeZeroForKey

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 110 · function

```
float UE::Geometry::Spline::Internal::NormalizeZeroForKey(float v)
```

AST · строки 110–115

```
112 Возвращает (v == 0.0f) ? 0.0f : v
```

<a id="sym-1438816"></a>

## UE::Geometry::Spline::Param::NextDistinct

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 124 · function

```
float UE::Geometry::Spline::Param::NextDistinct(float t)
```

Возвращает результат Internal::NextafterNoSubnormal с аргументами t, /*right=*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Internal::NextafterNoSubnormal(t, /*right=*/true)
```

<a id="sym-1438817"></a>

## UE::Geometry::Spline::Param::PrevDistinct

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 129 · function

```
float UE::Geometry::Spline::Param::PrevDistinct(float t)
```

Возвращает результат Internal::NextafterNoSubnormal с аргументами t, /*right=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает Internal::NextafterNoSubnormal(t, /*right=*/false)
```

<a id="sym-1438818"></a>

## UE::Geometry::Spline::Param::Step

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 135 · function

```
float UE::Geometry::Spline::Param::Step(float t,EDir d)
```

Возвращает результат Internal::NextafterNoSubnormal с аргументами t, d == EDir::Right. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает Internal::NextafterNoSubnormal(t, d == EDir::Right)
```

<a id="sym-1438819"></a>

## UE::Geometry::Spline::Param::StepInside

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 141 · function

```
float UE::Geometry::Spline::Param::StepInside(float t,EDir d,const FInterval1f & bounds)
```

AST · строки 141–144

```
143 Возвращает FMath::Clamp(Internal::NextafterNoSubnormal(t, d == EDir::Right), bounds.Min, bounds.Max)
```

<a id="sym-1438820"></a>

## UE::Geometry::Spline::Param::NormalizeKey

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 147 · function

```
float UE::Geometry::Spline::Param::NormalizeKey(float t)
```

Возвращает результат Internal::NormalizeZeroForKey с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Internal::NormalizeZeroForKey(t)
```

<a id="sym-1438821"></a>

## UE::Geometry::Spline::Math::Size

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 159 · function

```
double UE::Geometry::Spline::Math::Size(const T & Value)
```

AST · строки 159–167

```
161 Если (THasSizeMethod<T>::value)
162   Возвращает static_cast<double>(Value.Size())
163 Иначе
163   Если (std::is_arithmetic_v<T>)
164     Возвращает FMath::Abs(static_cast<double>(Value))
165   Иначе
166     Возвращает 1.0
```

<a id="sym-1438822"></a>

## UE::Geometry::Spline::Math::SizeSquared

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 173 · function

```
double UE::Geometry::Spline::Math::SizeSquared(const T & Value)
```

AST · строки 173–181

```
175 Если (THasSizeSquaredMethod<T>::value)
176   Возвращает static_cast<double>(Value.SizeSquared())
177 Иначе
177   Если (std::is_arithmetic_v<T>)
178     Возвращает static_cast<double>(Value * Value)
179   Иначе
180     Возвращает Size(Value) * Size(Value)
```

<a id="sym-1438823"></a>

## UE::Geometry::Spline::Math::Distance

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 187 · function

```
double UE::Geometry::Spline::Math::Distance(const T & A,const T & B)
```

AST · строки 187–193

```
189 Если (THasSubtractionOperator<T>::value)
190   Возвращает Size(B - A)
191 Иначе
192   Возвращает 1.0
```

<a id="sym-1438824"></a>

## UE::Geometry::Spline::Math::CentripetalDistance

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 199 · function

```
double UE::Geometry::Spline::Math::CentripetalDistance(const T & A,const T & B)
```

AST · строки 199–202

```
201 Возвращает FMath::Sqrt(Distance(A, B))
```

<a id="sym-1438825"></a>

## UE::Geometry::Spline::Math::Dot

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 208 · function

```
double UE::Geometry::Spline::Math::Dot(const T & A,const T & B)
```

AST · строки 208–216

```
210 Если (THasDotMethod<T>::value)
211   Возвращает static_cast<double>(A.Dot(B))
212 Иначе
212   Если (std::is_arithmetic_v<T>)
213     Возвращает static_cast<double>(A * B)
214   Иначе
215     Возвращает 0.0
```

<a id="sym-1438826"></a>

## UE::Geometry::Spline::Math::GetSafeNormal

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 222 · function

```
T UE::Geometry::Spline::Math::GetSafeNormal(const T & Value)
```

AST · строки 222–237

```
224 Если (THasGetSafeNormalMethod<T>::value)
225   Возвращает Value.GetSafeNormal()
226 Иначе
226   Если (std::is_arithmetic_v<T>)
228     Объявляет — const double AbsValue = FMath::Abs(static_cast<double>(Value));
229     Возвращает AbsValue < UE_KINDA_SMALL_NUMBER ? T(0) : (Value > 0 ? T(1) : T(-1))
235   Иначе
236     Возвращает Value
```

<a id="sym-1438827"></a>

## UE::Geometry::Spline::Math::Equals

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 243 · function

```
bool UE::Geometry::Spline::Math::Equals(const T & A,const T & B,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 243–253

```
245 Если (THasEqualsMethod<T>::value)
246   Возвращает A.Equals(B, Tolerance)
247 Иначе
247   Если (std::is_arithmetic_v<T>)
248     Возвращает FMath::Abs(static_cast<float>(A - B)) <= Tolerance
249   Иначе
249     Если (THasSubtractionOperator<T>::value)
250       Возвращает Distance(A, B) <= Tolerance
251     Иначе
252       Возвращает false
```

<a id="sym-1438828"></a>

## UE::Geometry::Spline::Math::FSplineValidation::GetDefaultValue

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 261 · function

```
T UE::Geometry::Spline::Math::FSplineValidation::GetDefaultValue()
```

AST · строки 261–271

```
263 Если (TIsConstructible<T, EForceInit>::Value)
265   Возвращает T(ForceInit)
267 Иначе
269   Возвращает T()
```

<a id="sym-1438829"></a>

## UE::Geometry::Spline::Math::FSplineValidation::IsValidWindow

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 274 · function

```
bool UE::Geometry::Spline::Math::FSplineValidation::IsValidWindow(const TArrayView<const T * const> & Window)
```

AST · строки 274–284

```
276 Цикл — for (int32 i = 0; i < N; ++i)
278   Если (!Window.IsValidIndex(i) || Window[i] == nullptr)
280     Возвращает false
283 Возвращает true
```

<a id="sym-1438830"></a>

## UE::Geometry::Spline::Math::FSplineValidation::IsValidParameter

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 286 · function

```
bool UE::Geometry::Spline::Math::FSplineValidation::IsValidParameter(float Parameter)
```

AST · строки 286–290

```
288 Возвращает !FPlatformMath::IsNaN(Parameter) && FPlatformMath::IsFinite(Parameter)
```

<a id="sym-1438831"></a>

## UE::Geometry::Spline::Math::FSplineValidation::IsValidGeometry

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 293 · function

```
bool UE::Geometry::Spline::Math::FSplineValidation::IsValidGeometry(TArrayView<const T * const> Window,float Tolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 293–307

```
295 Если (Window.Num() < 2)
295   Возвращает false
298 Цикл — for (int32 i = 1; i < Window.Num(); ++i)
300   Если (DistanceSquared(*Window[i], *Window[i - 1]) < Tolerance)
302     Возвращает false
306 Возвращает true
```

<a id="sym-1438832"></a>

## UE::Geometry::Spline::Math::GetFactorialTable

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 312 · function

```
const TArray<double> & UE::Geometry::Spline::Math::GetFactorialTable()
```

Границы Ctags · строки 312–325

```
314 Объявляет — static TArray<double> Table;
315 Если (Table.Num() == 0)
317   Вызывает Table.SetNum(N + 1)
318   Записывает в Table[0] значение 1.0
319   Цикл — for (int32 i = 1; i <= N; ++i)
321     Записывает в Table[i] значение Table[i - 1] * i
324 Возвращает Table
```

<a id="sym-1438833"></a>

## UE::Geometry::Spline::Math::GetBinomialTable

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 329 · function

```
const TArray<TArray<double>> & UE::Geometry::Spline::Math::GetBinomialTable()
```

Границы Ctags · строки 329–346

```
331 Объявляет — static TArray<TArray<double>> Table;
332 Если (Table.Num() == 0)
334   Вызывает Table.SetNum(N + 1)
335   Цикл — for (int32 i = 0; i <= N; ++i)
337     Вызывает Table[i].SetNum(i + 1)
338     Записывает в Table[i][0] значение Table[i][i] = 1.0
339     Цикл — for (int32 j = 1; j < i; ++j)
341       Записывает в Table[i][j] значение Table[i - 1][j - 1] + Table[i - 1][j]
345 Возвращает Table
```

<a id="sym-1438834"></a>

## UE::Geometry::Spline::Math::ComputeBezierBasis

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 350 · function

```
void UE::Geometry::Spline::Math::ComputeBezierBasis(float t,TArray<float> & OutBasis)
```

AST · строки 350–388

```
352 Вызывает OutBasis.SetNumZeroed(4)
354 Объявляет — const float mt = 1.0f - t;
356 Если (Order == 0)
359   Записывает в OutBasis[0] значение mt * mt * mt
360   Записывает в OutBasis[1] значение 3.0f * mt * mt * t
361   Записывает в OutBasis[2] значение 3.0f * mt * t * t
362   Записывает в OutBasis[3] значение t * t * t
364 Иначе
364   Если (Order == 1)
367     Записывает в OutBasis[0] значение -3.0f * mt * mt
368     Записывает в OutBasis[1] значение 3.0f * mt * (1.0f - 3.0f * t)
369     Записывает в OutBasis[2] значение 3.0f * t * (2.0f - 3.0f * t)
370     Записывает в OutBasis[3] значение 3.0f * t * t
372   Иначе
372     Если (Order == 2)
375       Записывает в OutBasis[0] значение 6.0f * mt
376       Записывает в OutBasis[1] значение -12.0f + 18.0f * t
377       Записывает в OutBasis[2] значение 6.0f - 18.0f * t
378       Записывает в OutBasis[3] значение 6.0f * t
380     Иначе
380       Если (Order == 3)
383         Записывает в OutBasis[0] значение -6.0f
384         Записывает в OutBasis[1] значение 18.0f
385         Записывает в OutBasis[2] значение -18.0f
386         Записывает в OutBasis[3] значение 6.0f
```

<a id="sym-1438835"></a>

## UE::Geometry::Spline::Math::ComputeBSplineBasisFunctions

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 391 · function

```
void UE::Geometry::Spline::Math::ComputeBSplineBasisFunctions(const TArray<float> & KnotVector,int32 Span,float Parameter,int32 Degree,TArray<float> & OutBasis)
```

AST · строки 391–446

```
398 Вызывает OutBasis.SetNum(Degree + 1)
399 Объявляет — TArray<float> Left;
400 Объявляет — TArray<float> Right;
401 Вызывает Left.SetNum(Degree + 1)
402 Вызывает Right.SetNum(Degree + 1)
404 Записывает в OutBasis[0] значение 1.0f
406 Цикл — for (int32 j = 1; j <= Degree; ++j)
408   Объявляет — const int32 LeftIndex = Span + 1 - j;
409   Объявляет — const int32 RightIndex = Span + j;
411   Если (LeftIndex < 0 || LeftIndex >= KnotVector.Num() || RightIndex < 0 || RightIndex >= KnotVector.Num())
414     Вызывает UE_LOGF(LogTemp, Warning, "Invalid knot indices in ComputeBasisFunctions: LeftIndex=%d, RightIndex=%d", LeftIndex, RightIndex)
417     Вызывает OutBasis.SetNumZeroed(Degree + 1)
418     Завершает вызов без значения
421   Записывает в Left[j] значение Parameter - KnotVector[LeftIndex]
422   Записывает в Right[j] значение KnotVector[RightIndex] - Parameter
424   Объявляет — float Saved = 0.0f;
426   Цикл — for (int32 r = 0; r < j; ++r)
428     Объявляет — float Temp;
429     Объявляет — const float Denominator = Right[r + 1] + Left[j - r];
431     Если (FMath::IsNearlyZero(Denominator))
433       Записывает в Temp значение 0.0f
435     Иначе
437       Записывает в Temp значение OutBasis[r] / Denominator
440     Записывает в OutBasis[r] значение Saved + Right[r + 1] * Temp
441     Записывает в Saved значение Left[j - r] * Temp
444   Записывает в OutBasis[j] значение Saved
```

<a id="sym-1438836"></a>

## UE::Geometry::Spline::Math::TGenericDerivativeHelper::Compute

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 454 · function

```
T UE::Geometry::Spline::Math::TGenericDerivativeHelper::Compute(TArrayView<const T * const> Window,float Parameter)
```

AST · строки 454–525

```
457 Если (!FSplineValidation::IsValidWindow<T, Order+1>(Window))
459   Возвращает FSplineValidation::GetDefaultValue<T>()
462 Если (!FSplineValidation::IsValidParameter(Parameter))
464   Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
465     Вызывает logOrEnsureNanError(TEXT("Invalid parameter in derivative calculation"))
467   Возвращает FSplineValidation::GetDefaultValue<T>()
471 Объявляет — static const TArray<TArray<double>>& BinomialTable = GetBinomialTable<20>();
472 Объявляет — static const TArray<double>& FactorialTable = GetFactorialTable<20>();
474 Объявляет — const int32 WindowSize = Window.Num();
475 Если (Order >= WindowSize || Order >= BinomialTable.Num())
477   Возвращает FSplineValidation::GetDefaultValue<T>()
481 Если (Order > 1 && !FSplineValidation::IsValidGeometry(Window))
483   Возвращает FSplineValidation::GetDefaultValue<T>()
486 Объявляет — T Result = FSplineValidation::GetDefaultValue<T>();
487 Объявляет — const float t = Parameter;
488 Объявляет — const float mt = 1.0f - t;
491 Цикл — for (int32 i = 0; i <= WindowSize - Order - 1; ++i)
493   Объявляет — double Coeff = BinomialTable[WindowSize - 1][i];
496   Если (Coeff > DBL_MAX / (WindowSize - 1))
498     Возвращает FSplineValidation::GetDefaultValue<T>()
502   Обновляет Coeff операцией *= с FactorialTable[WindowSize - 1] / FactorialTable[WindowSize - Order - 1]
505   Если (mt > 0.0f)
507     Объявляет — const float PowMT = FMath::Pow(mt, WindowSize - Order - 1 - i);
508     Если (FPlatformMath::IsFinite(PowMT))
510       Обновляет Coeff операцией *= с PowMT
513   Если (t > 0.0f)
515     Объявляет — const float PowT = FMath::Pow(t, i);
516     Если (FPlatformMath::IsFinite(PowT))
518       Обновляет Coeff операцией *= с PowT
522   Обновляет Result операцией += с *Window[i] * Coeff
524 Возвращает Result
```

<a id="sym-1438837"></a>

## UE::Geometry::Spline::Math::TBSplineDerivativeCalculator::Compute

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 545 · function

```
T UE::Geometry::Spline::Math::TBSplineDerivativeCalculator::Compute(TArrayView<const T * const> Window,const TArray<float> & Knots,int32 Span,float Parameter,int32 Degree)
```

AST · строки 545–653

```
553 Если (Window.Num() < Degree + 1 || DerivOrder > Degree)
555   Возвращает T()
558 Объявляет — TArray<T> DerivControlPoints;
559 Вызывает DerivControlPoints.SetNum(Degree)
560 Объявляет — const int32 KnotStart = Span - Degree;
563 Объявляет — bool bIsUniform = true;
564 Объявляет — const float h = Knots[1] - Knots[0];
565 Цикл — for (int32 i = 2; i < Knots.Num(); ++i)
567   Если (!FMath::IsNearlyEqual(Knots[i] - Knots[i - 1], h, UE_KINDA_SMALL_NUMBER))
569     Записывает в bIsUniform значение false
570     Выходит из ближайшего цикла или switch — break;
575 Цикл — for (int32 i = 0; i < Degree; ++i)
577   Объявляет — const int32 KnotDenom = KnotStart + i + Degree - DerivOrder + 2;
578   Объявляет — const int32 KnotNum = KnotStart + i + 1;
580   Если (KnotDenom >= Knots.Num() || KnotNum >= Knots.Num() || KnotDenom < 0 || KnotNum < 0)
583     Возвращает T()
586   Объявляет — const float Denom = Knots[KnotDenom] - Knots[KnotNum];
589   Если (bIsUniform)
592     Записывает в DerivControlPoints[i] значение ((*Window[i + 1] - *Window[i])) * (static_cast<float>(Degree) / h)
595   Иначе
597     Записывает в DerivControlPoints[i] значение ((*Window[i + 1] - *Window[i])) * (static_cast<float>(Degree) / Denom)
604 Объявляет — float ScaleFactor = 1.0;
607 Если (DerivOrder > 1)
610   Объявляет — TArray<const T*> DerivWindow;
611   Вызывает DerivWindow.SetNum(DerivControlPoints.Num())
612   Цикл — for (int32 i = 0; i < DerivControlPoints.Num(); ++i)
614     Записывает в DerivWindow[i] значение &DerivControlPoints[i]
618   Объявляет — TArray<float> TrimmedKnots;
619   Если (bIsUniform)
621     Вызывает TrimmedKnots.Reserve(Knots.Num() - 2)
622     Цикл — for (int32 i = 1; i < Knots.Num() - 1; ++i)
624       Вызывает TrimmedKnots.Add(Knots[i])
627   Иначе
629     Записывает в TrimmedKnots значение Knots
632   Возвращает TBSplineDerivativeCalculator<T, DerivOrder - 1>::Compute( DerivWindow, //Reduced degree control points TrimmedKnots, //Remove the first and the last knot as the degree is now p-1 Span, // Keep Span the same for uniform knots Parameter, //Same parameter Degree - 1 //Reduce the degree ) * ScaleFactor
640 Иначе
643   Объявляет — TArray<float> Basis;
644   Вызывает Math::ComputeBSplineBasisFunctions(Knots, Span, Parameter, Degree - 1, Basis)
646   Объявляет — T Result = T();
647   Цикл — for (int32 i = 0; i < Degree; ++i)
649     Обновляет Result операцией += с DerivControlPoints[i] * Basis[i]
651   Возвращает Result * ScaleFactor
```

<a id="sym-1438838"></a>

## UE::Geometry::Spline::Math::TBSplineDerivativeCalculator::Compute

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 671 · function

```
T UE::Geometry::Spline::Math::TBSplineDerivativeCalculator::Compute(TArrayView<const T * const> Window,const TArray<float> & Knots,int32 Span,float Parameter,int32 Degree)
```

AST · строки 671–688

```
679 Объявляет — TArray<float> Basis;
680 Вызывает ComputeBSplineBasisFunctions(Knots, Span, Parameter, Degree, Basis)
682 Объявляет — T Result = T();
683 Цикл — for (int32 i = 0; i <= Degree; ++i)
685   Обновляет Result операцией += с *Window[i] * Basis[i]
687 Возвращает Result
```

<a id="sym-1438839"></a>

## UE::Geometry::Spline::Math::TBezierDerivativeCalculator::Compute

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 702 · function

```
T UE::Geometry::Spline::Math::TBezierDerivativeCalculator::Compute(TArrayView<const T * const> Window,float Parameter,float SegmentScale)
```

AST · строки 702–746

```
704 Если (Order > 3)
706   Возвращает FSplineValidation::GetDefaultValue<T>()
709 Если (!FSplineValidation::IsValidWindow<T, 4>(Window) || // Cubic Bezier needs 4 points !FSplineValidation::IsValidParameter(Parameter))
712   Возвращает FSplineValidation::GetDefaultValue<T>()
716 Объявляет — TArray<float> Basis;
717 Вызывает ComputeBezierBasis<Order>(Parameter, Basis)
720 Объявляет — T Result = FSplineValidation::GetDefaultValue<T>();
721 Цикл — for (int32 i = 0; i < Window.Num(); ++i)
723   Обновляет Result операцией += с *Window[i] * Basis[i]
729 Если (Order > 0)
733   Если (SegmentScale == 0.0f)
735     Возвращает FSplineValidation::GetDefaultValue<T>()
739   Объявляет — float ScalingFactor = FMath::Pow(1.0f / SegmentScale, static_cast<float>(Order));
740   Возвращает Result * ScalingFactor
742 Иначе
744   Возвращает Result
```

<a id="sym-1438840"></a>

## UE::Geometry::Spline::Math::FindNearestPoint_Cubic

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 760 · function

```
float UE::Geometry::Spline::Math::FindNearestPoint_Cubic(const TArrayView<ValueType> Coeffs,float StartParam,float EndParam,float & OutSquaredDistance)
```

AST · строки 760–817

```
767 Объявляет — const ValueType& P0 = Coeffs[0];
768 Объявляет — const ValueType At1 = P0 + Coeffs[1] + Coeffs[2] + Coeffs[3];
770 Объявляет — float BestDistSq = static_cast<float>(Math::SizeSquared(P0));
771 Объявляет — float BestParam = StartParam;
773 Объявляет — const float EndDistSq = static_cast<float>(Math::SizeSquared(At1));
774 Если (EndDistSq < BestDistSq)
776   Записывает в BestDistSq значение EndDistSq
777   Записывает в BestParam значение EndParam
781 Объявляет — const ValueType& P1 = Coeffs[1];
782 Объявляет — const ValueType& P2 = Coeffs[2];
783 Объявляет — const ValueType& P3 = Coeffs[3];
785 Объявляет — TStaticArray<double, 6> RootCoeffs;
786 Записывает в RootCoeffs[5] значение 3.0 * Dot(P3, P3)
787 Записывает в RootCoeffs[4] значение 5.0 * Dot(P3, P2)
788 Записывает в RootCoeffs[3] значение 4.0 * Dot(P3, P1) + 2.0 * Dot(P2, P2)
789 Записывает в RootCoeffs[2] значение 3.0 * Dot(P2, P1) + 3.0 * Dot(P3, P0)
790 Записывает в RootCoeffs[1] значение Dot(P1, P1) + 2.0 * Dot(P2, P0)
791 Записывает в RootCoeffs[0] значение Dot(P1, P0)
794 Объявляет — UE::Math::TPolynomialRootSolver<double, 5> RootSolver(RootCoeffs, 0, 1);
797 Цикл — for (int32 RootIdx = 0; RootIdx < RootSolver.Roots.Num(); ++RootIdx)
799   Объявляет — const float t = static_cast<float>(RootSolver.Roots[RootIdx]);
800   Объявляет — const float Param = FMath::Lerp(StartParam, EndParam, t);
802   Объявляет — const ValueType Point = P0 + P1 * t + P2 * (t * t) + P3 * (t * t * t);
807   Объявляет — const float DistSq = static_cast<float>(Math::SizeSquared(Point));
808   Если (DistSq < BestDistSq)
810     Записывает в BestDistSq значение DistSq
811     Записывает в BestParam значение Param
815 Записывает в OutSquaredDistance значение BestDistSq
816 Возвращает BestParam
```

<a id="sym-1438841"></a>

## UE::Geometry::Spline::Math::ComputeFirstDerivativeCentralDifference

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 820 · function

```
ValueType UE::Geometry::Spline::Math::ComputeFirstDerivativeCentralDifference(const TSplineInterface<ValueType> & Spline,double Param,double Step=UE_KINDA_SMALL_NUMBER)
```

AST · строки 820–833

```
823 Объявляет — FInterval1f ParameterSpace = Spline.GetParameterSpace();
824 Записывает в Step значение FMath::Max(Step, UE_KINDA_SMALL_NUMBER)
826 Объявляет — const double ParamRight = FMath::Clamp(Param + Step, ParameterSpace.Min, ParameterSpace.Max);
827 Объявляет — const double ParamLeft = FMath::Clamp(Param - Step, ParameterSpace.Min, ParameterSpace.Max);
829 Объявляет — const ValueType ValueRight = Spline.Evaluate(ParamRight);
830 Объявляет — const ValueType ValueLeft = Spline.Evaluate(ParamLeft);
832 Возвращает (ValueRight - ValueLeft) / (2.0 * Step)
```

<a id="sym-1438842"></a>

## UE::Geometry::Spline::Math::ComputeSecondDerivativeCentralDifference

Source/Runtime/GeometryCore/Public/Splines/SplineMath.h, строка 836 · function

```
ValueType UE::Geometry::Spline::Math::ComputeSecondDerivativeCentralDifference(const TSplineInterface<ValueType> & Spline,double Param,double Step=0.1)
```

AST · строки 836–850

```
838 Объявляет — FInterval1f ParameterSpace = Spline.GetParameterSpace();
839 Записывает в Step значение FMath::Max(Step, UE_KINDA_SMALL_NUMBER)
841 Объявляет — const double ParamRight = FMath::Clamp(Param + Step, ParameterSpace.Min, ParameterSpace.Max);
842 Записывает в Param значение FMath::Clamp(Param, ParameterSpace.Min, ParameterSpace.Max)
843 Объявляет — const double ParamLeft = FMath::Clamp(Param - Step, ParameterSpace.Min, ParameterSpace.Max);
845 Объявляет — const ValueType ValueRight = Spline.Evaluate(ParamRight);
846 Объявляет — const ValueType Value = Spline.Evaluate(Param);
847 Объявляет — const ValueType ValueLeft = Spline.Evaluate(ParamLeft);
849 Возвращает (ValueRight - 2.0 * Value + ValueLeft) / (Step * Step)
```

<a id="sym-1438843"></a>

## UE::Geometry::Spline::DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/GeometryCore/Public/Splines/SplineTypeId.h, строка 14 · prototype

```
UE::Geometry::Spline::DECLARE_LOG_CATEGORY_EXTERN(LogSpline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1438844"></a>

## UE::Geometry::Spline::FSplineTypeId::GenerateTypeId

Source/Runtime/GeometryCore/Public/Splines/SplineTypeId.h, строка 44 · function

```
IdType UE::Geometry::Spline::FSplineTypeId::GenerateTypeId(const TCHAR * ImplName,const TCHAR * ValueTypeName)
```

AST · строки 44–54

```
49 Объявляет — uint16 ImplHash = CompileTimeHash(ImplName) & 0xFFFF;
50 Объявляет — uint16 ValueHash = CompileTimeHash(ValueTypeName) & 0xFFFF;
53 Возвращает ((IdType)ImplHash << 16) | ValueHash
```

<a id="sym-1438845"></a>

## UE::Geometry::Spline::FSplineTypeId::CompileTimeHash

Source/Runtime/GeometryCore/Public/Splines/SplineTypeId.h, строка 60 · function

```
uint32 UE::Geometry::Spline::FSplineTypeId::CompileTimeHash(const TCHAR * Str)
```

AST · строки 60–75

```
62 Объявляет — uint32 Result = 2166136261u;
64 Цикл с условием — while (*Str)
67   Объявляет — TCHAR C = *Str++;
70   Обновляет Result операцией ^= с (uint32)C
71   Обновляет Result операцией *= с 16777619u
74 Возвращает Result
```

<a id="sym-1438846"></a>

## UE::Geometry::Spline::FSplineTypeId::GetImplHash

Source/Runtime/GeometryCore/Public/Splines/SplineTypeId.h, строка 80 · function

```
uint16 UE::Geometry::Spline::FSplineTypeId::GetImplHash(IdType TypeId)
```

AST · строки 80–83

```
82 Возвращает (TypeId >> 16) & 0xFFFF
```

<a id="sym-1438847"></a>

## UE::Geometry::Spline::FSplineTypeId::GetValueHash

Source/Runtime/GeometryCore/Public/Splines/SplineTypeId.h, строка 88 · function

```
uint16 UE::Geometry::Spline::FSplineTypeId::GetValueHash(IdType TypeId)
```

AST · строки 88–91

```
90 Возвращает TypeId & 0xFFFF
```

<a id="sym-1438848"></a>

## UE::Geometry::Spline::FSplineTypeId::CheckTypeIdConflict

Source/Runtime/GeometryCore/Public/Splines/SplineTypeId.h, строка 97 · function

```
bool UE::Geometry::Spline::FSplineTypeId::CheckTypeIdConflict(IdType TypeId,const FString & ImplName,const FString & ValueTypeName,const FString & ExistingImplName,const FString & ExistingValueTypeName)
```

AST · строки 97–116

```
101 Объявляет — bool bImplNameMismatch = (ImplName != ExistingImplName);
102 Объявляет — bool bValueNameMismatch = (ValueTypeName != ExistingValueTypeName);
104 Если (bImplNameMismatch || bValueNameMismatch)
106   Вызывает UE_LOGF(LogSpline, Error, " HASH COLLISION in SplineTypeId!! ️")
107   Вызывает UE_LOGF(LogSpline, Error, "  TypeId: 0x%08X", TypeId)
108   Вызывает UE_LOGF(LogSpline, Error, "  Attempted registration: Impl=%ls, Value=%ls", *ImplName, *ValueTypeName)
110   Вызывает UE_LOGF(LogSpline, Error, "  Existing registration: Impl=%ls, Value=%ls", *ExistingImplName, *ExistingValueTypeName)
112   Возвращает true
115 Возвращает false
```

<a id="sym-1438849"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::RegisterType

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 42 · function

```
bool UE::Geometry::Spline::FSplineTypeRegistry::RegisterType(TypeId TypeId,const FString & ImplName,const FString & ValueTypeName,FactoryFunction Factory)
```

AST · строки 42–82

```
49 Объявляет — TPair<FString, FString> NamePair(ImplName, ValueTypeName);
50 Объявляет — UE::TScopeLock Lock(GetRegistryLock());
53 Если (const TPair<FString, FString>* ExistingNames = GetIdToNames().Find(TypeId))
55   Если (FSplineTypeId::CheckTypeIdConflict(TypeId, ImplName, ValueTypeName, ExistingNames->Key, ExistingNames->Value))
59     Возвращает false
63   Если (!GetFactories().Contains(TypeId))
66     Вызывает GetFactories().Add(TypeId, MoveTemp(Factory))
70   Возвращает true
74 Вызывает GetIdToNames().Add(TypeId, NamePair)
75 Вызывает GetNamesToId().Add(NamePair, TypeId)
76 Вызывает GetFactories().Add(TypeId, MoveTemp(Factory))
78 Вызывает UE_LOGF(LogSpline, Log, "Registered spline type: TypeId=0x%08X, Impl=%ls, Value=%ls", TypeId, *ImplName, *ValueTypeName)
81 Возвращает true
```

<a id="sym-1438850"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::CreateSpline

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 90 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::FSplineTypeRegistry::CreateSpline(TypeId TypeId)
```

AST · строки 90–113

```
92 Объявляет — UE::TScopeLock Lock(GetRegistryLock());
94 Объявляет — const FactoryFunction* Factory = GetFactories().Find(TypeId);
95 Если (Factory)
97   Возвращает (*Factory)()
101 Объявляет — const TPair<FString, FString>* Names = GetIdToNames().Find(TypeId);
102 Если (Names)
104   Вызывает UE_LOGF(LogSpline, Warning, "No factory for type ID 0x%08X (Impl=%ls, Value=%ls)", TypeId, *Names->Key, *Names->Value)
107 Иначе
109   Вызывает UE_LOGF(LogSpline, Warning, "Unknown type ID 0x%08X", TypeId)
112 Возвращает nullptr
```

<a id="sym-1438851"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::CreateSpline

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 122 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::FSplineTypeRegistry::CreateSpline(const FString & ImplName,const FString & ValueTypeName)
```

AST · строки 122–139

```
126 Объявляет — TPair<FString, FString> NamePair(ImplName, ValueTypeName);
128 Объявляет — UE::TScopeLock Lock(GetRegistryLock());
130 Объявляет — const TypeId* TypeId = GetNamesToId().Find(NamePair);
131 Если (TypeId && *TypeId != 0)
133   Возвращает CreateSpline(*TypeId)
136 Вызывает UE_LOGF(LogSpline, Warning, "No registered type for Impl=%ls, Value=%ls", *ImplName, *ValueTypeName)
138 Возвращает nullptr
```

<a id="sym-1438852"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::GetTypeNames

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 149 · function

```
bool UE::Geometry::Spline::FSplineTypeRegistry::GetTypeNames(TypeId TypeId,FString & OutImplName,FString & OutValueTypeName)
```

AST · строки 149–164

```
154 Объявляет — UE::TScopeLock Lock(GetRegistryLock());
156 Объявляет — const TPair<FString, FString>* Names = GetIdToNames().Find(TypeId);
157 Если (Names)
159   Записывает в OutImplName значение Names->Key
160   Записывает в OutValueTypeName значение Names->Value
161   Возвращает true
163 Возвращает false
```

<a id="sym-1438853"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::GetTypeId

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 173 · function

```
TypeId UE::Geometry::Spline::FSplineTypeRegistry::GetTypeId(const FString & ImplName,const FString & ValueTypeName)
```

AST · строки 173–187

```
177 Объявляет — TPair<FString, FString> NamePair(ImplName, ValueTypeName);
179 Объявляет — UE::TScopeLock Lock(GetRegistryLock());
181 Объявляет — const TypeId* Id = GetNamesToId().Find(NamePair);
182 Если (Id)
184   Возвращает *Id
186 Возвращает 0
```

<a id="sym-1438854"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::GetRegistryLock

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 193 · function

```
FTransactionallySafeCriticalSection & UE::Geometry::Spline::FSplineTypeRegistry::GetRegistryLock()
```

Границы Ctags · строки 193–197

```
195 Объявляет — static FTransactionallySafeCriticalSection RegistryLock;
196 Возвращает RegistryLock
```

<a id="sym-1438855"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::GetIdToNames

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 202 · function

```
TMap<TypeId,TPair<FString,FString>> & UE::Geometry::Spline::FSplineTypeRegistry::GetIdToNames()
```

Границы Ctags · строки 202–206

```
204 Объявляет — static TMap<TypeId, TPair<FString, FString>> IdToNames;
205 Возвращает IdToNames
```

<a id="sym-1438856"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::GetNamesToId

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 211 · function

```
TMap<TPair<FString,FString>,TypeId> & UE::Geometry::Spline::FSplineTypeRegistry::GetNamesToId()
```

Границы Ctags · строки 211–215

```
213 Объявляет — static TMap<TPair<FString, FString>, TypeId> NamesToId;
214 Возвращает NamesToId
```

<a id="sym-1438857"></a>

## UE::Geometry::Spline::FSplineTypeRegistry::GetFactories

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 220 · function

```
TMap<TypeId,FactoryFunction> & UE::Geometry::Spline::FSplineTypeRegistry::GetFactories()
```

Границы Ctags · строки 220–224

```
222 Объявляет — static TMap<TypeId, FactoryFunction> Factories;
223 Возвращает Factories
```

<a id="sym-1438858"></a>

## UE::Geometry::Spline::TSelfRegisteringSpline::TSelfRegisteringSpline

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 239 · function

```
UE::Geometry::Spline::TSelfRegisteringSpline::TSelfRegisteringSpline()
```

AST · строки 239–247

```
241 Объявляет — static bool bRegistered = false;
242 Если (!bRegistered)
244   Записывает в bRegistered значение true
245   Вызывает RegisterType()
```

<a id="sym-1438859"></a>

## UE::Geometry::Spline::TSelfRegisteringSpline::~TSelfRegisteringSpline

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 250 · prototype

```
UE::Geometry::Spline::TSelfRegisteringSpline::~TSelfRegisteringSpline()
```

Явное объявление · строки 250–250

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438860"></a>

## UE::Geometry::Spline::TSelfRegisteringSpline::RegisterType

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 254 · function

```
void UE::Geometry::Spline::TSelfRegisteringSpline::RegisterType()
```

AST · строки 254–268

```
257 Объявляет — FSplineTypeRegistry::TypeId TypeId = DerivedType::GetStaticTypeId();
258 Объявляет — FString ImplName = DerivedType::GetSplineTypeName();
259 Объявляет — FString ValueName = TSplineValueTypeTraits<ValueType>::Name;
262 Вызывает FSplineTypeRegistry::RegisterType( TypeId, ImplName, ValueName, []() { return MakeUnique<DerivedType>(); } )
```

<a id="sym-1438861"></a>

## UE::Geometry::Spline::TSelfRegisteringSpline::RegisterType::__anonf9de57730102

Source/Runtime/GeometryCore/Public/Splines/SplineTypeRegistry.h, строка 266 · function

```
UE::Geometry::Spline::TSelfRegisteringSpline::RegisterType::__anonf9de57730102()
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Возвращает MakeUnique<DerivedType>()
```

<a id="sym-1438862"></a>

## UE::Geometry::Spline::TTangentBezierControlPoint::TTangentBezierControlPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 72 · function

```
UE::Geometry::Spline::TTangentBezierControlPoint::TTangentBezierControlPoint()
```

AST · строки 72–78

```
73 Инициализирует — : Position(ValueType()) , TangentIn(ValueType()) , TangentOut(ValueType()) , TangentMode(ETangentMode::Auto)
77 Пустое тело функции.
```

<a id="sym-1438863"></a>

## UE::Geometry::Spline::TTangentBezierControlPoint::TTangentBezierControlPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 81 · function

```
UE::Geometry::Spline::TTangentBezierControlPoint::TTangentBezierControlPoint(const ValueType & InPosition)
```

AST · строки 81–87

```
82 Инициализирует — : Position(InPosition) , TangentIn(ValueType()) , TangentOut(ValueType()) , TangentMode(ETangentMode::Auto)
86 Пустое тело функции.
```

<a id="sym-1438864"></a>

## UE::Geometry::Spline::TTangentBezierControlPoint::TTangentBezierControlPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 90 · function

```
UE::Geometry::Spline::TTangentBezierControlPoint::TTangentBezierControlPoint(const ValueType & InPosition,const ValueType & InTangentIn,const ValueType & InTangentOut,ETangentMode InTangentMode)
```

AST · строки 90–100

```
95 Инициализирует — : Position(InPosition) , TangentIn(InTangentIn) , TangentOut(InTangentOut) , TangentMode(InTangentMode)
99 Пустое тело функции.
```

<a id="sym-1438865"></a>

## UE::Geometry::Spline::TTangentBezierControlPoint::Serialize

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 102 · function

```
void UE::Geometry::Spline::TTangentBezierControlPoint::Serialize(FArchive & Ar)
```

AST · строки 102–116

```
104 Операция — Ar << Position
105 Операция — Ar << TangentIn
106 Операция — Ar << TangentOut
108 Объявляет — uint8 TangentModeValue = static_cast<uint8>(TangentMode);
109 Операция — Ar << TangentModeValue
111 Если (Ar.IsLoading())
113   Записывает в TangentMode значение static_cast<ETangentMode>(TangentModeValue)
```

<a id="sym-1438866"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 118 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,TTangentBezierControlPoint & Point)
```

Границы Ctags · строки 118–122

```
120 Вызывает Point.Serialize(Ar)
121 Возвращает Ar
```

<a id="sym-1438867"></a>

## UE::Geometry::Spline::TTangentBezierControlPoint::operator ==

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 124 · function

```
bool UE::Geometry::Spline::TTangentBezierControlPoint::operator ==(const TTangentBezierControlPoint & Other) const
```

AST · строки 124–130

```
126 Возвращает Position == Other.Position && TangentIn == Other.TangentIn && TangentOut == Other.TangentOut && TangentMode == Other.TangentMode
```

<a id="sym-1438868"></a>

## UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 158 · function

```
UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline()
```

Передаёт управление InstallFindWindowOverride без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает InstallFindWindowOverride()
```

<a id="sym-1438869"></a>

## UE::Geometry::Spline::TTangentBezierSpline::~TTangentBezierSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 163 · prototype

```
UE::Geometry::Spline::TTangentBezierSpline::~TTangentBezierSpline()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1438870"></a>

## UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 166 · function

```
UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline(const ValueType & StartPoint,const ValueType & EndPoint)
```

AST · строки 166–173

```
167 Инициализирует — : TTangentBezierSpline()
170 Записывает в Tension значение 0.f
171 Записывает в TangentModes значение {ETangentMode::Auto, ETangentMode::Auto}
172 Вызывает AssignInternalSpline(Base::CreateLine(StartPoint, EndPoint))
```

<a id="sym-1438871"></a>

## UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 176 · function

```
UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline(const TTangentBezierSpline & Other)
```

AST · строки 176–182

```
177 Инициализирует — : TTangentBezierSpline()
179 Записывает в Tension значение Other.Tension
180 Записывает в TangentModes значение Other.TangentModes
181 Вызывает AssignInternalSpline(Other.InternalSpline)
```

<a id="sym-1438872"></a>

## UE::Geometry::Spline::TTangentBezierSpline::operator =

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 185 · function

```
TTangentBezierSpline & UE::Geometry::Spline::TTangentBezierSpline::operator =(const TTangentBezierSpline & Other)
```

Границы Ctags · строки 185–195

```
187 Если (this != &Other)
189   Записывает в Tension значение Other.Tension
190   Записывает в TangentModes значение Other.TangentModes
191   Записывает в bStationaryEndpoint значение Other.bStationaryEndpoint
192   Вызывает AssignInternalSpline(Other.InternalSpline)
194 Возвращает *this
```

<a id="sym-1438873"></a>

## UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 198 · function

```
UE::Geometry::Spline::TTangentBezierSpline::TTangentBezierSpline(TTangentBezierSpline && Other)
```

AST · строки 198–205

```
199 Инициализирует — : TTangentBezierSpline()
201 Записывает в Tension значение Other.Tension
202 Записывает в TangentModes значение MoveTemp(Other.TangentModes)
203 Записывает в bStationaryEndpoint значение Other.bStationaryEndpoint
204 Вызывает AssignInternalSpline(MoveTemp(Other.InternalSpline))
```

<a id="sym-1438874"></a>

## UE::Geometry::Spline::TTangentBezierSpline::operator =

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 207 · function

```
TTangentBezierSpline & UE::Geometry::Spline::TTangentBezierSpline::operator =(TTangentBezierSpline && Other)
```

Границы Ctags · строки 207–217

```
209 Если (this != &Other)
211   Записывает в Tension значение Other.Tension
212   Записывает в TangentModes значение MoveTemp(Other.TangentModes)
213   Записывает в bStationaryEndpoint значение Other.bStationaryEndpoint
214   Вызывает AssignInternalSpline(MoveTemp(Other.InternalSpline))
216 Возвращает *this
```

<a id="sym-1438875"></a>

## UE::Geometry::Spline::TTangentBezierSpline::IsEqual

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 219 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::IsEqual(const ISplineInterface * OtherSpline) const
```

AST · строки 219–228

```
221 Если (OtherSpline->GetTypeId() == GetTypeId())
223   Объявляет — const TTangentBezierSpline* Other = static_cast<const TTangentBezierSpline*>(OtherSpline);
224   Возвращает operator==(*Other)
227 Возвращает false
```

<a id="sym-1438876"></a>

## UE::Geometry::Spline::TTangentBezierSpline::Serialize

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 230 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::Serialize(FArchive & Ar)
```

AST · строки 230–283

```
233 Если (!TSplineWrapper<TPolyBezierSpline<ValueType>>::Serialize(Ar))
235   Возвращает false
238 Операция — Ar << Tension
240 Объявляет — int32 NumTangentModes = TangentModes.Num();
241 Операция — Ar << NumTangentModes
243 Если (Ar.IsLoading())
245   Вызывает TangentModes.SetNum(NumTangentModes)
247   Вызывает InstallFindWindowOverride()
250 Цикл — for (int32 i = 0; i < NumTangentModes; ++i)
252   Объявляет — uint8 TangentModeValue = static_cast<uint8>(TangentModes[i]);
253   Операция — Ar << TangentModeValue
255   Если (Ar.IsLoading())
257     Записывает в TangentModes[i] значение static_cast<ETangentMode>(TangentModeValue)
261 Операция — Ar << bStationaryEndpoint
263 Если (Ar.IsLoading())
265   Объявляет — const int32 OldNumTangentModes = TangentModes.Num();
266   Объявляет — const int32 NumPoints = GetNumPoints();
268   Если (OldNumTangentModes != NumPoints)
270     Вызывает UE_LOGF(LogSpline, Display, "Incorrect number of tangent modes loaded (loaded %d, expected %d), fixing up.", OldNumTangentModes, NumPoints)
272     Вызывает TangentModes.SetNum(NumPoints)
273     Объявляет — const int32 NewNumTangentModes = TangentModes.Num();
275     Цикл — for (int32 TangentModeIdx = OldNumTangentModes; TangentModeIdx < NewNumTangentModes; ++TangentModeIdx)
277       Записывает в TangentModes[TangentModeIdx] значение ETangentMode::Auto
282 Возвращает true
```

<a id="sym-1438877"></a>

## UE::Geometry::Spline::operator <<

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 285 · function

```
FArchive & UE::Geometry::Spline::operator <<(FArchive & Ar,TTangentBezierSpline & Spline)
```

Границы Ctags · строки 285–289

```
287 Вызывает Spline.Serialize(Ar)
288 Возвращает Ar
```

<a id="sym-1438878"></a>

## UE::Geometry::Spline::TTangentBezierSpline::operator ==

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 291 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::operator ==(const TTangentBezierSpline<ValueType> & Other) const
```

AST · строки 291–297

```
293 Возвращает InternalSpline == Other.InternalSpline && Tension == Other.Tension && TangentModes == Other.TangentModes && bStationaryEndpoint == Other.bStationaryEndpoint
```

<a id="sym-1438879"></a>

## UE::Geometry::Spline::TTangentBezierSpline::AnchorFromControlPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 299 · function

```
Base::FAnchor UE::Geometry::Spline::TTangentBezierSpline::AnchorFromControlPoint(const FTangentBezierControlPoint & InPoint)
```

AST · строки 299–306

```
301 Возвращает { TangentOps::TangentInToP2(InPoint.Position, InPoint.TangentIn), InPoint.Position, TangentOps::TangentOutToP1(InPoint.Position, InPoint.TangentOut) }
```

<a id="sym-1438880"></a>

## UE::Geometry::Spline::TTangentBezierSpline::CreateLine

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 316 · function

```
TTangentBezierSpline UE::Geometry::Spline::TTangentBezierSpline::CreateLine(const ValueType & StartPoint,const ValueType & EndPoint)
```

AST · строки 316–328

```
321 Объявляет — TTangentBezierSpline Result;
324 Вызывает Result.AssignInternalSpline(Base::CreateLine(StartPoint, EndPoint))
326 Вызывает Result.Reparameterize(EParameterizationPolicy::Uniform)
327 Возвращает Result
```

<a id="sym-1438881"></a>

## UE::Geometry::Spline::TTangentBezierSpline::CreateCircleArc

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 339 · function

```
TTangentBezierSpline UE::Geometry::Spline::TTangentBezierSpline::CreateCircleArc(const ValueType & Center,float Radius,float StartAngle,float EndAngle,int32 NumSegments=4)
```

AST · строки 339–361

```
347 Объявляет — TTangentBezierSpline Result;
350 Вызывает Result.AssignInternalSpline(Base::CreateCircleArc( Center, Radius, StartAngle, EndAngle, NumSegments))
354 Вызывает Result.TangentModes.Init(ETangentMode::Auto, Result.GetNumPoints())
358 Вызывает Result.Reparameterize(EParameterizationPolicy::Uniform)
360 Возвращает Result
```

<a id="sym-1438882"></a>

## UE::Geometry::Spline::TTangentBezierSpline::CreateCircle

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 370 · function

```
TTangentBezierSpline UE::Geometry::Spline::TTangentBezierSpline::CreateCircle(const ValueType & Center,float Radius,int32 NumSegments=4)
```

AST · строки 370–387

```
376 Объявляет — TTangentBezierSpline Result;
377 Вызывает Result.AssignInternalSpline(Base::CreateCircle( ValueType(Center), Radius, NumSegments))
381 Вызывает Result.TangentModes.Init(ETangentMode::Auto, Result.GetNumPoints())
384 Вызывает Result.Reparameterize(EParameterizationPolicy::Uniform)
386 Возвращает Result
```

<a id="sym-1438883"></a>

## UE::Geometry::Spline::TTangentBezierSpline::CreateEllipse

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 397 · function

```
TTangentBezierSpline UE::Geometry::Spline::TTangentBezierSpline::CreateEllipse(const ValueType & Center,float RadiusX,float RadiusY,int32 NumSegments=4)
```

AST · строки 397–415

```
404 Объявляет — TTangentBezierSpline Result;
405 Вызывает Result.AssignInternalSpline(Base::CreateEllipse( Center, RadiusX, RadiusY, NumSegments))
409 Вызывает Result.TangentModes.Init(ETangentMode::Auto, Result.GetNumPoints())
412 Вызывает Result.Reparameterize(EParameterizationPolicy::Uniform)
414 Возвращает Result
```

<a id="sym-1438884"></a>

## UE::Geometry::Spline::TTangentBezierSpline::Clone

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 417 · function

```
TUniquePtr<ISplineInterface> UE::Geometry::Spline::TTangentBezierSpline::Clone() const
```

AST · строки 417–434

```
419 Объявляет — TUniquePtr<TTangentBezierSpline<ValueType>> Clone = MakeUnique<TTangentBezierSpline<ValueType>>();
422 Вызывает Clone->AssignInternalSpline(this->InternalSpline)
425 Записывает в Clone->Tension значение this->Tension
426 Записывает в Clone->TangentModes значение this->TangentModes
427 Записывает в Clone->bStationaryEndpoint значение this->bStationaryEndpoint
430 Записывает в Clone->PreInfinityMode значение this->PreInfinityMode
431 Записывает в Clone->PostInfinityMode значение this->PostInfinityMode
433 Возвращает Clone
```

<a id="sym-1438885"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetPoints

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 442 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::SetPoints(const TArray<FTangentBezierControlPoint> & Points,EParameterizationPolicy Policy)
```

AST · строки 442–453

```
444 Вызывает Clear()
445 Вызывает TangentModes.Reset(Points.Num())
447 Перебор — for (const FTangentBezierControlPoint& Point : Points)
449   Вызывает AppendPoint(Point, Policy)
452 Возвращает true
```

<a id="sym-1438886"></a>

## UE::Geometry::Spline::TTangentBezierSpline::AppendPoints

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 461 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::AppendPoints(const TArray<FTangentBezierControlPoint> & Points,EParameterizationPolicy Policy)
```

AST · строки 461–523

```
463 Объявляет — const int32 NumPoints = Points.Num();
466 Если (NumPoints < 2)
468   Вызывает UE_LOGF(LogSpline, Warning, "AppendPoints requires at least 2 points to add a valid segment. Got %d points.", NumPoints)
469   Возвращает false
474 Если (GetNumPoints() == 0)
476   Возвращает SetPoints(Points, Policy)
480 Цикл — for (int32 i = 0; i < NumPoints; ++i)
484   Если (i == 0)
486     Объявляет — const int32 ExistingNumPoints = GetNumPoints();
487     Объявляет — const ValueType LastExistingPoint = GetValue(ExistingNumPoints - 1);
490     Объявляет — constexpr double ConnectionTolerance = 1e-4;
491     Объявляет — bool bSameEndpoint;
493     Если (Math::TIsQuaternionType<ValueType>::value)
496       Объявляет — const double dot = Math::Dot(LastExistingPoint, Points[0].Position);
497       Объявляет — const double ang = FMath::Acos(FMath::Clamp(dot, -1.0, 1.0));
498       Записывает в bSameEndpoint значение (ang <= ConnectionTolerance)
500     Иначе
502       Объявляет — const double DistanceSquared = Math::SizeSquared(LastExistingPoint - Points[0].Position);
503       Записывает в bSameEndpoint значение (DistanceSquared <= ConnectionTolerance)
506     Если (bSameEndpoint)
510       Если (Points[0].TangentMode != ETangentMode::User && Points[0].TangentMode != ETangentMode::Broken)
512         Вызывает SetPointTangentMode(ExistingNumPoints - 1, Points[0].TangentMode)
514       Переходит к следующей итерации — continue;
519   Вызывает AppendPoint(Points[i], Policy)
522 Возвращает true
```

<a id="sym-1438887"></a>

## UE::Geometry::Spline::TTangentBezierSpline::PrependPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 531 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::PrependPoint(const FTangentBezierControlPoint & Point,float Parameter)
```

AST · строки 531–544

```
534 Объявляет — int32 NewIndex = InternalSpline.PrependAnchor(AnchorFromControlPoint(Point), Parameter);
536 Если (NewIndex != INDEX_NONE)
539   Вызывает TangentModes.InsertDefaulted(NewIndex)
540   Вызывает SetPointTangentMode(NewIndex, Point.TangentMode)
543 Возвращает NewIndex
```

<a id="sym-1438888"></a>

## UE::Geometry::Spline::TTangentBezierSpline::PrependPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 552 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::PrependPoint(const FTangentBezierControlPoint & Point,EParameterizationPolicy Policy)
```

AST · строки 552–565

```
555 Объявляет — int32 NewIndex = InternalSpline.PrependAnchor(AnchorFromControlPoint(Point), Policy);
557 Если (NewIndex != INDEX_NONE)
560   Вызывает TangentModes.InsertDefaulted(NewIndex)
561   Вызывает SetPointTangentMode(NewIndex, Point.TangentMode)
564 Возвращает NewIndex
```

<a id="sym-1438889"></a>

## UE::Geometry::Spline::TTangentBezierSpline::AppendPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 573 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::AppendPoint(const FTangentBezierControlPoint & Point,float Parameter)
```

AST · строки 573–586

```
576 Объявляет — int32 NewIndex = InternalSpline.AppendAnchor(AnchorFromControlPoint(Point), Parameter);
578 Если (NewIndex != INDEX_NONE)
581   Вызывает TangentModes.InsertDefaulted(NewIndex)
582   Вызывает SetPointTangentMode(NewIndex, Point.TangentMode)
585 Возвращает NewIndex
```

<a id="sym-1438890"></a>

## UE::Geometry::Spline::TTangentBezierSpline::AppendPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 594 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::AppendPoint(const FTangentBezierControlPoint & Point,EParameterizationPolicy Policy)
```

AST · строки 594–606

```
597 Объявляет — int32 NewIndex = InternalSpline.AppendAnchor(AnchorFromControlPoint(Point), Policy);
598 Если (NewIndex != INDEX_NONE)
601   Вызывает TangentModes.InsertDefaulted(NewIndex)
602   Вызывает SetPointTangentMode(NewIndex, Point.TangentMode)
605 Возвращает NewIndex
```

<a id="sym-1438891"></a>

## UE::Geometry::Spline::TTangentBezierSpline::InsertPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 614 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::InsertPoint(const FTangentBezierControlPoint & Point,float Parameter)
```

AST · строки 614–627

```
617 Объявляет — int32 NewIndex = InternalSpline.InsertAnchor(AnchorFromControlPoint(Point), Parameter);
619 Если (NewIndex != INDEX_NONE)
622   Вызывает TangentModes.InsertDefaulted(NewIndex)
623   Вызывает SetPointTangentMode(NewIndex, Point.TangentMode)
626 Возвращает NewIndex
```

<a id="sym-1438892"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 634 · function

```
FTangentBezierControlPoint UE::Geometry::Spline::TTangentBezierSpline::GetPoint(int32 Index) const
```

AST · строки 634–657

```
636 Если (Index < 0 || Index >= GetNumPoints())
638   Возвращает FTangentBezierControlPoint()
641 Объявляет — FTangentBezierControlPoint Result;
642 Записывает в Result.Position значение GetValue(Index)
643 Записывает в Result.TangentIn значение GetTangentIn(Index)
644 Записывает в Result.TangentOut значение GetTangentOut(Index)
647 Если (TangentModes.IsValidIndex(Index))
649   Записывает в Result.TangentMode значение TangentModes[Index]
651 Иначе
653   Записывает в Result.TangentMode значение ETangentMode::Auto
656 Возвращает Result
```

<a id="sym-1438893"></a>

## UE::Geometry::Spline::TTangentBezierSpline::RemovePoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 663 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::RemovePoint(int32 Index)
```

AST · строки 663–684

```
665 Если (Index < 0 || Index >= GetNumPoints())
667   Завершает вызов без значения
671 Если (ensureAlwaysMsgf(TangentModes.IsValidIndex(Index), TEXT("Incorrect number of tangent modes!")))
673   Вызывает TangentModes.RemoveAt(Index)
677 Вызывает InternalSpline.RemoveAnchor(Index)
680 Если (TangentModes.Num() > GetNumPoints())
682   Вызывает TangentModes.SetNum(GetNumPoints())
```

<a id="sym-1438894"></a>

## UE::Geometry::Spline::TTangentBezierSpline::ModifyPoint

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 691 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::ModifyPoint(int32 Index,const FTangentBezierControlPoint & Point)
```

AST · строки 691–715

```
693 Если (Index < 0 || Index >= GetNumPoints())
695   Завершает вызов без значения
698 Вызывает SetPointTangentMode(Index, Point.TangentMode)
701 Вызывает InternalSpline.SetAnchorPoint(Index, Point.Position)
704 Если (Point.TangentMode != ETangentMode::Auto && Point.TangentMode != ETangentMode::AutoClamped && Point.TangentMode != ETangentMode::LegacyAuto && Point.TangentMode != ETangentMode::LegacyAutoClamped && Point.TangentMode != ETangentMode::Linear && Point.TangentMode != ETangentMode::LegacyLinear && Point.TangentMode != ETangentMode::Constant)
712   Вызывает SetTangentIn(Index, Point.TangentIn)
713   Вызывает SetTangentOut(Index, Point.TangentOut)
```

<a id="sym-1438895"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetValue

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 717 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetValue(int32 Index,const ValueType & NewValue)
```

AST · строки 717–722

```
719 Объявляет — FTangentBezierControlPoint NewPoint = GetPoint(Index);
720 Записывает в NewPoint.Position значение NewValue
721 Вызывает ModifyPoint(Index, NewPoint)
```

<a id="sym-1438896"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetValue

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 725 · function

```
ValueType UE::Geometry::Spline::TTangentBezierSpline::GetValue(float Parameter) const
```

Возвращает результат InternalSpline.Evaluate с аргументами Parameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает InternalSpline.Evaluate(Parameter)
```

<a id="sym-1438897"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetValue

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 731 · function

```
ValueType UE::Geometry::Spline::TTangentBezierSpline::GetValue(int32 Index) const
```

AST · строки 731–741

```
733 Объявляет — const int32 NumPoints = GetNumPoints();
735 Если (NumPoints == 0 || Index < 0 || Index > GetNumPoints())
737   Возвращает ValueType()
740 Возвращает InternalSpline.GetAnchorPoint(Index)
```

<a id="sym-1438898"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetTangent

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 744 · function

```
ValueType UE::Geometry::Spline::TTangentBezierSpline::GetTangent(float Parameter) const
```

AST · строки 744–747

```
746 Возвращает InternalSpline.template EvaluateDerivative<1>(Parameter)
```

<a id="sym-1438899"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetTangentIn

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 750 · function

```
ValueType UE::Geometry::Spline::TTangentBezierSpline::GetTangentIn(int32 Index) const
```

AST · строки 750–762

```
752 Объявляет — const int32 NumPoints = GetNumPoints();
754 Если (Index < 0 || Index >= NumPoints)
756   Возвращает ValueType()
759 Объявляет — const ValueType P3 = GetValue(Index);
760 Объявляет — const ValueType P2 = InternalSpline.GetHandleInOfAnchor(Index);
761 Возвращает TangentOps::P2ToTangentIn(P3, P2)
```

<a id="sym-1438900"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetTangentOut

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 765 · function

```
ValueType UE::Geometry::Spline::TTangentBezierSpline::GetTangentOut(int32 Index) const
```

AST · строки 765–776

```
767 Объявляет — const int32 NumPoints = GetNumPoints();
768 Если (Index < 0 || Index >= NumPoints)
770   Возвращает ValueType()
772 Объявляет — const ValueType P0 = GetValue(Index);
773 Объявляет — const ValueType P1 = InternalSpline.GetHandleOutOfAnchor(Index);
775 Возвращает TangentOps::P1ToTangentOut(P0, P1)
```

<a id="sym-1438901"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetTangentIn

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 779 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetTangentIn(int32 Index,const ValueType & NewTangent)
```

AST · строки 779–790

```
781 Если (Index < 0 || Index >= GetNumPoints())
783   Завершает вызов без значения
786 Объявляет — ValueType P3 = GetValue(Index);
787 Объявляет — ValueType P2 = TangentOps::TangentInToP2(P3, NewTangent);
789 Вызывает InternalSpline.SetHandleInOfAnchor(Index, P2)
```

<a id="sym-1438902"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetTangentOut

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 793 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetTangentOut(int32 Index,const ValueType & NewTangent)
```

AST · строки 793–804

```
795 Если (Index < 0 || Index >= GetNumPoints())
797   Завершает вызов без значения
800 Объявляет — ValueType P0 = GetValue(Index);
801 Объявляет — ValueType P1 = TangentOps::TangentOutToP1(P0, NewTangent);
803 Вызывает InternalSpline.SetHandleOutOfAnchor(Index, P1)
```

<a id="sym-1438903"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetNumPoints

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 807 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::GetNumPoints() const
```

Возвращает результат InternalSpline.GetNumAnchorPoints без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает InternalSpline.GetNumAnchorPoints()
```

<a id="sym-1438904"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetNumberOfSegments

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 812 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::GetNumberOfSegments() const
```

Возвращает результат InternalSpline.GetNumberOfSegments без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–815

```
814 Возвращает InternalSpline.GetNumberOfSegments()
```

<a id="sym-1438905"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetSegmentParameterRange

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 817 · function

```
FInterval1f UE::Geometry::Spline::TTangentBezierSpline::GetSegmentParameterRange(int32 SegmentIndex) const
```

Возвращает результат InternalSpline.GetSegmentParameterRange с аргументами SegmentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает InternalSpline.GetSegmentParameterRange(SegmentIndex)
```

<a id="sym-1438906"></a>

## UE::Geometry::Spline::TTangentBezierSpline::IsAutoTangent

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 823 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::IsAutoTangent(int32 Index) const
```

AST · строки 823–829

```
825 Возвращает TangentModes.IsValidIndex(Index) && (TangentModes[Index] == ETangentMode::Auto || TangentModes[Index] == ETangentMode::AutoClamped || TangentModes[Index] == ETangentMode::LegacyAuto || TangentModes[Index] == ETangentMode::LegacyAutoClamped)
```

<a id="sym-1438907"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetPointTangentMode

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 836 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetPointTangentMode(int32 Index,ETangentMode Mode)
```

AST · строки 836–862

```
838 Объявляет — const int32 NumPoints = GetNumPoints();
840 Если (Index < 0 || Index >= NumPoints)
842   Завершает вызов без значения
845 Если (!TangentModes.IsValidIndex(Index))
849   Вызывает UE_LOGF(LogSpline, Warning, "Index %d is an invalid index into TangentModes for %ls spline with %d points.", Index, this->IsClosedLoop() ? TEXT("a closed") : TEXT("an open"), NumPoints)
851   Объявляет — const int32 OldTangentModesNum = TangentModes.Num();
852   Вызывает TangentModes.SetNum(NumPoints)
853   Объявляет — const int32 NewTangentModesNum = TangentModes.Num();
855   Цикл — for (int32 TangentModesIdx = OldTangentModesNum; TangentModesIdx < NewTangentModesNum; ++TangentModesIdx)
857     Записывает в TangentModes[TangentModesIdx] значение ETangentMode::Auto
861 Записывает в TangentModes[Index] значение Mode
```

<a id="sym-1438908"></a>

## UE::Geometry::Spline::TTangentBezierSpline::Clear

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 864 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::Clear()
```

AST · строки 864–868

```
866 Вызывает InternalSpline.Clear()
867 Вызывает TangentModes.Empty()
```

<a id="sym-1438909"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetParameter

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 871 · function

```
float UE::Geometry::Spline::TTangentBezierSpline::GetParameter(int32 Index) const
```

Возвращает результат InternalSpline.GetParameter с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 871–874

```
873 Возвращает InternalSpline.GetParameter(Index)
```

<a id="sym-1438910"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetParameter

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 877 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::SetParameter(int32 Index,float NewParameter)
```

Возвращает результат InternalSpline.SetParameter с аргументами Index, NewParameter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает InternalSpline.SetParameter(Index, NewParameter)
```

<a id="sym-1438911"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetParameterSpace

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 882 · function

```
FInterval1f UE::Geometry::Spline::TTangentBezierSpline::GetParameterSpace() const
```

Возвращает результат InternalSpline.GetParameterSpace без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–885

```
884 Возвращает InternalSpline.GetParameterSpace()
```

<a id="sym-1438912"></a>

## UE::Geometry::Spline::TTangentBezierSpline::FindSegmentIndex

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 887 · function

```
int32 UE::Geometry::Spline::TTangentBezierSpline::FindSegmentIndex(float Parameter,float & OutLocalParam) const
```

Возвращает результат InternalSpline.FindIndexForParameter с аргументами Parameter, OutLocalParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–890

```
889 Возвращает InternalSpline.FindIndexForParameter(Parameter, OutLocalParam)
```

<a id="sym-1438913"></a>

## UE::Geometry::Spline::TTangentBezierSpline::UpdateTangents

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 895 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::UpdateTangents()
```

AST · строки 895–910

```
897 Объявляет — const int32 NumPoints = GetNumPoints();
899 Если (NumPoints < 2)
901   Завершает вызов без значения
903 Вызывает check(TangentModes.Num() == NumPoints)
906 Цикл — for (int32 i = 0; i < NumPoints; ++i)
908   Вызывает UpdateTangent(i)
```

<a id="sym-1438914"></a>

## UE::Geometry::Spline::TTangentBezierSpline::UpdateTangent

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 916 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::UpdateTangent(int32 Index)
```

AST · строки 916–1094

```
918 Объявляет — const int32 NumPoints = GetNumPoints();
919 Объявляет — const int32 NumSegments = GetNumberOfSegments();
921 Если (Index < 0 || Index >= NumPoints || !ensureAlwaysMsgf(TangentModes.IsValidIndex(Index), TEXT("No tangent mode for point!")))
923   Завершает вызов без значения
926 Объявляет — const ETangentMode Mode = TangentModes[Index];
928 Если (Mode == ETangentMode::User || Mode == ETangentMode::Broken)
930   Завершает вызов без значения
933 Если (Math::TIsQuaternionType<ValueType>::value)
935   Если (Mode == ETangentMode::Linear || Mode == ETangentMode::LegacyLinear)
937     Объявляет — const ValueType Q = GetValue(Index).GetNormalized();
938     Вызывает SetTangentIn(Index, Q)
939     Вызывает SetTangentOut(Index, Q)
940     Завершает вызов без значения
945 Объявляет — const ValueType& Current = GetValue(Index);
948 Объявляет — const int32 PrevIndex = (Index > 0) ? (Index - 1) : (this->IsClosedLoop() ? NumPoints - 1 : Index);
949 Объявляет — const int32 NextIndex = (Index < NumPoints - 1) ? (Index + 1) : (this->IsClosedLoop() ? 0 : Index);
950 Объявляет — const ValueType& Prev = GetValue(PrevIndex);
951 Объявляет — const ValueType& Next = GetValue(NextIndex);
954 Объявляет — float PrevParam = GetParameter(PrevIndex);
955 Объявляет — float CurrentParam = GetParameter(Index);
956 Объявляет — float NextParam = GetParameter(NextIndex);
961 Если (this->IsClosedLoop())
963   Если (Index == 0 && PrevIndex == NumPoints - 1)
967     Записывает в PrevParam значение CurrentParam - GetSegmentParameterRange(NumSegments - 1).Length()
969   Иначе
969     Если (Index == NumPoints - 1 && NextIndex == 0)
972       Записывает в NextParam значение CurrentParam + GetSegmentParameterRange(NumSegments - 1).Length()
976 Объявляет — const float dTL = FMath::Max(UE_KINDA_SMALL_NUMBER, CurrentParam - PrevParam);
977 Объявляет — const float dTR = FMath::Max(UE_KINDA_SMALL_NUMBER, NextParam - CurrentParam );
980 Объявляет — ValueType InTangent = GetTangentIn(Index);
981 Объявляет — ValueType OutTangent = GetTangentOut(Index);
983 Выбор ветви — switch (Mode)
985   Ветка ETangentMode::Auto
986   Ветка ETangentMode::AutoClamped
988     Объявляет — const bool bIsStationaryEndpoint = bStationaryEndpoint && (Index == 0 || Index == NumPoints - 1) && !this->IsClosedLoop();
992     Если (bIsStationaryEndpoint)
994       Если (Math::TIsQuaternionType<ValueType>::value)
996         Записывает в InTangent значение Current
997         Записывает в OutTangent значение Current
999       Иначе
1002         Записывает в InTangent значение ValueType(0)
1003         Записывает в OutTangent значение ValueType(0)
1006     Иначе
1008       Объявляет — const bool bWantClamping = (Mode == ETangentMode::AutoClamped);
1009       Вызывает TangentOps::ComputeAutoTangent( PrevParam, Prev, CurrentParam, Current, NextParam, Next, Tension, bWantClamping, InTangent)
1012       Записывает в OutTangent значение InTangent
1015     Выходит из ближайшего цикла или switch — break;
1017   Ветка ETangentMode::Linear
1019     Записывает в InTangent значение Current - Prev
1020     Записывает в OutTangent значение Next - Current
1022     Выходит из ближайшего цикла или switch — break;
1024   Ветка ETangentMode::LegacyLinear
1027     Записывает в OutTangent значение Next - Current
1028     Записывает в InTangent значение IsCurveKey(TangentModes[PrevIndex]) ? InTangent = OutTangent : (Current - Prev)
1030     Выходит из ближайшего цикла или switch — break;
1031   Ветка ETangentMode::LegacyAuto
1032   Ветка ETangentMode::LegacyAutoClamped
1034     Если (bStationaryEndpoint && (Index == 0 || Index == NumPoints - 1) && !this->IsClosedLoop())
1037       Записывает в InTangent значение ValueType(0)
1038       Записывает в OutTangent значение ValueType(0)
1040     Иначе
1040       Если (IsCurveKey(TangentModes[PrevIndex]))
1043         Объявляет — const bool bWantClamping = (Mode == ETangentMode::LegacyAutoClamped);
1044         Вызывает TangentOps::ComputeAutoTangent( PrevParam, Prev, CurrentParam, Current, NextParam, Next, Tension, bWantClamping, InTangent)
1051         Записывает в OutTangent значение InTangent
1053       Иначе
1056         Записывает в InTangent значение GetTangentIn(PrevIndex)
1057         Записывает в OutTangent значение GetTangentOut(PrevIndex)
1060     Выходит из ближайшего цикла или switch — break;
1062   Ветка ETangentMode::Constant
1065     Записывает в InTangent значение ValueType()
1066     Записывает в OutTangent значение ValueType()
1068     Выходит из ближайшего цикла или switch — break;
1070   Ветка ETangentMode::User
1071     Выходит из ближайшего цикла или switch — break;
1073   Ветка ETangentMode::Unknown
1074   Ветка default
1077     Объявляет — ValueType Tangent;
1078     Вызывает TangentOps::ComputeAutoTangent( PrevParam, Prev, CurrentParam, Current, NextParam, Next, Tension, false, Tangent)
1085     Записывает в InTangent значение Tangent
1086     Записывает в OutTangent значение Tangent
1088     Выходит из ближайшего цикла или switch — break;
1092 Вызывает SetTangentIn(Index, InTangent)
1093 Вызывает SetTangentOut(Index, OutTangent)
```

<a id="sym-1438915"></a>

## UE::Geometry::Spline::TTangentBezierSpline::EvaluateImpl

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1096 · function

```
ValueType UE::Geometry::Spline::TTangentBezierSpline::EvaluateImpl(float Parameter) const
```

AST · строки 1096–1104

```
1098 Если (GetNumPoints() == 1)
1100   Возвращает GetValue(0)
1103 Возвращает InternalSpline.EvaluateImpl(Parameter)
```

<a id="sym-1438916"></a>

## UE::Geometry::Spline::TTangentBezierSpline::FindNearest

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1106 · function

```
float UE::Geometry::Spline::TTangentBezierSpline::FindNearest(const ValueType & Point,float & OutSquaredDistance) const
```

Возвращает результат InternalSpline.FindNearest с аргументами Point, OutSquaredDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1110

```
1109 Возвращает InternalSpline.FindNearest(Point, OutSquaredDistance)
```

<a id="sym-1438917"></a>

## UE::Geometry::Spline::TTangentBezierSpline::Reparameterize

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1112 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::Reparameterize(EParameterizationPolicy Policy=EParameterizationPolicy::Uniform)
```

Передаёт управление InternalSpline.Reparameterize с аргументами Policy. Сам вызов записан как отдельная инструкция.

AST · строки 1112–1115

```
1114 Вызывает InternalSpline.Reparameterize(Policy)
```

<a id="sym-1438918"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetKnotVector

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1117 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetKnotVector(const TArray<FKnot> & InKnots)
```

Передаёт управление InternalSpline.SetKnotVector с аргументами InKnots. Сам вызов записан как отдельная инструкция.

AST · строки 1117–1120

```
1119 Вызывает InternalSpline.SetKnotVector(InKnots)
```

<a id="sym-1438919"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetKnotVector

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1122 · function

```
TArray<FKnot> UE::Geometry::Spline::TTangentBezierSpline::GetKnotVector() const
```

Возвращает результат InternalSpline.GetKnotVector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1122–1125

```
1124 Возвращает InternalSpline.GetKnotVector()
```

<a id="sym-1438920"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetInternalSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1128 · function

```
const Base & UE::Geometry::Spline::TTangentBezierSpline::GetInternalSpline() const
```

Границы Ctags · строки 1128–1131

```
1130 Возвращает InternalSpline
```

<a id="sym-1438921"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetTension

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1133 · function

```
float UE::Geometry::Spline::TTangentBezierSpline::GetTension() const
```

AST · строки 1133–1136

```
1135 Возвращает Tension
```

<a id="sym-1438922"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetTension

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1138 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetTension(const float InTension)
```

Выполняет присваивание this->Tension из InTension. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1138–1141

```
1140 Записывает в this->Tension значение InTension
```

<a id="sym-1438923"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetTangentMode

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1143 · function

```
ETangentMode UE::Geometry::Spline::TTangentBezierSpline::GetTangentMode(int32 Index) const
```

AST · строки 1143–1150

```
1145 Если (Index < 0 || Index >= GetNumPoints())
1147   Возвращает ETangentMode::Unknown
1149 Возвращает TangentModes[Index]
```

<a id="sym-1438924"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetTangentModes

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1152 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetTangentModes(const TArray<ETangentMode> & InTangentModes)
```

Выполняет присваивание TangentModes из InTangentModes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1152–1155

```
1154 Записывает в TangentModes значение InTangentModes
```

<a id="sym-1438925"></a>

## UE::Geometry::Spline::TTangentBezierSpline::GetTangentModes

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1157 · function

```
const TArray<ETangentMode> & UE::Geometry::Spline::TTangentBezierSpline::GetTangentModes() const
```

Границы Ctags · строки 1157–1160

```
1159 Возвращает TangentModes
```

<a id="sym-1438926"></a>

## UE::Geometry::Spline::TTangentBezierSpline::SetStationaryEndpoints

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1162 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::SetStationaryEndpoints(bool bInStationaryEndpoints)
```

Выполняет присваивание bStationaryEndpoint из bInStationaryEndpoints. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1162–1165

```
1164 Записывает в bStationaryEndpoint значение bInStationaryEndpoints
```

<a id="sym-1438927"></a>

## UE::Geometry::Spline::TTangentBezierSpline::IsStationaryEndpoints

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1167 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::IsStationaryEndpoints() const
```

AST · строки 1167–1170

```
1169 Возвращает bStationaryEndpoint
```

<a id="sym-1438928"></a>

## UE::Geometry::Spline::TTangentBezierSpline::FindNearestOnSegment

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1172 · function

```
float UE::Geometry::Spline::TTangentBezierSpline::FindNearestOnSegment(const ValueType & Point,int32 SegmentIndex,float & OutSquaredDistance) const
```

Возвращает результат InternalSpline.FindNearestOnSegment с аргументами Point, SegmentIndex, OutSquaredDistance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1172–1173

```
1173 Возвращает InternalSpline.FindNearestOnSegment(Point, SegmentIndex, OutSquaredDistance)
```

<a id="sym-1438929"></a>

## UE::Geometry::Spline::TTangentBezierSpline::InstallFindWindowOverride

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1177 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::InstallFindWindowOverride()
```

Передаёт управление InternalSpline.SetFindWindowOverride с аргументами &RescaleNormalizedHandlesForSegment. Сам вызов записан как отдельная инструкция.

AST · строки 1177–1180

```
1179 Вызывает InternalSpline.SetFindWindowOverride(&RescaleNormalizedHandlesForSegment)
```

<a id="sym-1438930"></a>

## UE::Geometry::Spline::TTangentBezierSpline::RescaleNormalizedHandlesForSegment

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1183 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::RescaleNormalizedHandlesForSegment(FWindow & Window,int32 SegmentIndex,const FInterval1f & SegRange,FWindowStore & Scratch)
```

AST · строки 1183–1204

```
1186 Если (!Math::FSplineValidation::IsValidWindow<ValueType, 4>(Window))
1188   Завершает вызов без значения
1190 Объявляет — const float L = SegRange.Length();
1191 Объявляет — const ValueType& P0 = *Window[0];
1192 Объявляет — const ValueType& P1 = *Window[1];
1193 Объявляет — const ValueType& P2 = *Window[2];
1194 Объявляет — const ValueType& P3 = *Window[3];
1196 Объявляет — ValueType TOut = TangentOps::P1ToTangentOut(P0, P1);
1197 Объявляет — ValueType TIn = TangentOps::P2ToTangentIn(P3, P2);
1200 Записывает в Scratch[1] значение TangentOps::TangentOutToP1(P0, TOut * L)
1201 Записывает в Scratch[2] значение TangentOps::TangentInToP2(P3, TIn * L)
1202 Записывает в Window[1] значение &Scratch[1]
1203 Записывает в Window[2] значение &Scratch[2]
```

<a id="sym-1438931"></a>

## UE::Geometry::Spline::TTangentBezierSpline::IsCurveKey

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1206 · function

```
bool UE::Geometry::Spline::TTangentBezierSpline::IsCurveKey(ETangentMode Mode)
```

AST · строки 1206–1214

```
1208 Возвращает Mode == ETangentMode::Auto || Mode == ETangentMode::AutoClamped || Mode == ETangentMode::LegacyAuto || Mode == ETangentMode::LegacyAutoClamped || Mode == ETangentMode::User || Mode == ETangentMode::Broken
```

<a id="sym-1438932"></a>

## UE::Geometry::Spline::TTangentBezierSpline::AssignInternalSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1216 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::AssignInternalSpline(const Base & NewSpline)
```

AST · строки 1216–1220

```
1218 Записывает в InternalSpline значение NewSpline
1219 Вызывает InstallFindWindowOverride()
```

<a id="sym-1438933"></a>

## UE::Geometry::Spline::TTangentBezierSpline::AssignInternalSpline

Source/Runtime/GeometryCore/Public/Splines/TangentBezierSpline.h, строка 1222 · function

```
void UE::Geometry::Spline::TTangentBezierSpline::AssignInternalSpline(Base && NewSpline)
```

AST · строки 1222–1226

```
1224 Записывает в InternalSpline значение MoveTemp(NewSpline)
1225 Вызывает InstallFindWindowOverride()
```

<a id="sym-1438934"></a>

## UE::Geometry::Spline::Math::AutoCalcTangent

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 21 · function

```
void UE::Geometry::Spline::Math::AutoCalcTangent(const T & PrevP,const T & P,const T & NextP,const U & Tension,T & OutTan)
```

AST · строки 21–24

```
23 Записывает в OutTan значение (1.f - Tension) * ( (P - PrevP) + (NextP - P) )
```

<a id="sym-1438935"></a>

## UE::Geometry::Spline::Math::AutoCalcTangent

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 31 · function

```
void UE::Geometry::Spline::Math::AutoCalcTangent(const FQuat & PrevP,const FQuat & P,const FQuat & NextP,const U & Tension,FQuat & OutTan)
```

Передаёт управление FQuat::CalcTangents с аргументами PrevP, P, NextP, Tension, OutTan. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FQuat::CalcTangents(PrevP, P, NextP, Tension, OutTan)
```

<a id="sym-1438936"></a>

## UE::Geometry::Spline::Math::ComputeClampableTangent

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 66 · function

```
std::enable_if_t<TIsContiguousFloat<T>::value,void> UE::Geometry::Spline::Math::ComputeClampableTangent(float PrevTime,const T & PrevPoint,float CurTime,const T & CurPoint,float NextTime,const T & NextPoint,float Tension,bool bWantClamping,T & OutTangent)
```

AST · строки 66–101

```
74 Если (bWantClamping)
76   Операция — static_assert(std::is_trivially_copyable_v<T>, "Type must be trivially copyable.");
77   Операция — static_assert(sizeof(T) % sizeof(float) == 0, "Type size must be a multiple of float.");
79   Объявляет — const float* Prev = reinterpret_cast<const float*>(&PrevPoint);
80   Объявляет — const float* Cur = reinterpret_cast<const float*>(&CurPoint);
81   Объявляет — const float* Next = reinterpret_cast<const float*>(&NextPoint);
82   Объявляет — float* Out = reinterpret_cast<float*>(&OutTangent);
84   Объявляет — constexpr int32 N = int32(sizeof(T) / sizeof(float));
85   Цикл — for (int32 i = 0; i < N; ++i)
87     Объявляет — const float Clamped = ClampFloatTangent( Prev[i], PrevTime, Cur[i], CurTime, Next[i], NextTime);
92     Записывает в Out[i] значение (1.0f - Tension) * Clamped
95 Иначе
97   Вызывает AutoCalcTangent(PrevPoint, CurPoint, NextPoint, Tension, OutTangent)
98   Объявляет — const float PrevToNext = FMath::Max(UE_KINDA_SMALL_NUMBER, NextTime - PrevTime);
99   Обновляет OutTangent операцией /= с PrevToNext
```

<a id="sym-1438937"></a>

## UE::Geometry::Spline::Math::TTangentOps::ComputeAutoTangent

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 114 · function

```
void UE::Geometry::Spline::Math::TTangentOps::ComputeAutoTangent(float PrevTime,const T & Prev,float CurTime,const T & Cur,float NextTime,const T & Next,float Tension,bool bClamp,T & Out)
```

AST · строки 114–121

```
119 Операция — static_assert(bContig && !bQuat, "Vector path only");
120 Вызывает ComputeClampableTangent(PrevTime, Prev, CurTime, Cur, NextTime, Next, Tension, bClamp, Out)
```

<a id="sym-1438938"></a>

## UE::Geometry::Spline::Math::TTangentOps::TangentOutToP1

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 124 · function

```
T UE::Geometry::Spline::Math::TTangentOps::TangentOutToP1(const T & P0,const T & Tout)
```

AST · строки 124–128

```
126 Операция — static_assert(bContig && !bQuat, "Vector path only");
127 Возвращает P0 + (Tout / 3.0f)
```

<a id="sym-1438939"></a>

## UE::Geometry::Spline::Math::TTangentOps::TangentInToP2

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 131 · function

```
T UE::Geometry::Spline::Math::TTangentOps::TangentInToP2(const T & P3,const T & Tin)
```

AST · строки 131–135

```
133 Операция — static_assert(bContig && !bQuat, "Vector path only");
134 Возвращает P3 - (Tin / 3.0f)
```

<a id="sym-1438940"></a>

## UE::Geometry::Spline::Math::TTangentOps::P1ToTangentOut

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 138 · function

```
T UE::Geometry::Spline::Math::TTangentOps::P1ToTangentOut(const T & P0,const T & P1)
```

AST · строки 138–142

```
140 Операция — static_assert(bContig && !bQuat, "Vector path only");
141 Возвращает (P1 - P0) * 3.0f
```

<a id="sym-1438941"></a>

## UE::Geometry::Spline::Math::TTangentOps::P2ToTangentIn

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 145 · function

```
T UE::Geometry::Spline::Math::TTangentOps::P2ToTangentIn(const T & P3,const T & P2)
```

AST · строки 145–149

```
147 Операция — static_assert(bContig && !bQuat, "Vector path only");
148 Возвращает (P3 - P2) * 3.0f
```

<a id="sym-1438942"></a>

## UE::Geometry::Spline::Math::TTangentOps::ComputeAutoTangent

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 159 · function

```
void UE::Geometry::Spline::Math::TTangentOps::ComputeAutoTangent(float PrevTime,const Quat & Prev,float CurTime,const Quat & Cur,float NextTime,const Quat & Next,float Tension,bool,Quat & OutControl)
```

AST · строки 159–170

```
164 Объявляет — Quat P = Prev, C = Cur, N = Next;
166 Вызывает AutoCalcTangent(P, C, N, Tension, OutControl)
167 Объявляет — const float PrevToNextTimeDiff = FMath::Max< float >( UE_KINDA_SMALL_NUMBER, NextTime - PrevTime );
169 Обновляет OutControl операцией /= с PrevToNextTimeDiff
```

<a id="sym-1438943"></a>

## UE::Geometry::Spline::Math::TTangentOps::TangentOutToP1

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 173 · function

```
Quat UE::Geometry::Spline::Math::TTangentOps::TangentOutToP1(const Quat & P0,const Quat & Tout)
```

AST · строки 173–177

```
176 Возвращает Tout
```

<a id="sym-1438944"></a>

## UE::Geometry::Spline::Math::TTangentOps::TangentInToP2

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 180 · function

```
Quat UE::Geometry::Spline::Math::TTangentOps::TangentInToP2(const Quat & P3,const Quat & Tin)
```

AST · строки 180–184

```
183 Возвращает Tin
```

<a id="sym-1438945"></a>

## UE::Geometry::Spline::Math::TTangentOps::P1ToTangentOut

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 187 · function

```
Quat UE::Geometry::Spline::Math::TTangentOps::P1ToTangentOut(const Quat & P0,const Quat & P1)
```

AST · строки 187–190

```
189 Возвращает P1
```

<a id="sym-1438946"></a>

## UE::Geometry::Spline::Math::TTangentOps::P2ToTangentIn

Source/Runtime/GeometryCore/Public/Splines/TangentsPolicy.h, строка 193 · function

```
Quat UE::Geometry::Spline::Math::TTangentOps::P2ToTangentIn(const Quat & P3,const Quat & P2)
```

AST · строки 193–196

```
195 Возвращает P2
```

<a id="sym-1438947"></a>

## UE::Geometry::TessellationUtil::CalculateUVBounds

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveMetrics.h, строка 26 · function

```
void UE::Geometry::TessellationUtil::CalculateUVBounds(const FVector3f Barycentrics[3],const FVector2f VertexUVs[3],FVector2f OutUVBounds[2])
```

AST · строки 26–44

```
31 Записывает в OutUVBounds[0] значение FVector2f( std::numeric_limits<float>::max(), std::numeric_limits<float>::max())
32 Записывает в OutUVBounds[1] значение FVector2f(-std::numeric_limits<float>::max(), -std::numeric_limits<float>::max())
34 Цикл — for (int k = 0; k < 3; k++)
36   Объявляет — FVector2f UV;
37   Записывает в UV значение VertexUVs[0] * Barycentrics[k].X
38   Обновляет UV операцией += с VertexUVs[1] * Barycentrics[k].Y
39   Обновляет UV операцией += с VertexUVs[2] * Barycentrics[k].Z
41   Записывает в OutUVBounds[0] значение FVector2f::Min(OutUVBounds[0], UV)
42   Записывает в OutUVBounds[1] значение FVector2f::Max(OutUVBounds[1], UV)
```

<a id="sym-1438948"></a>

## UE::Geometry::TessellationUtil::CalculateErrorBounds

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveMetrics.h, строка 62 · function

```
UE::Math::TVector2<T> UE::Geometry::TessellationUtil::CalculateErrorBounds(const UE::Math::TVector<T> Barycentrics[3],const UE::Math::TVector<T> VertexNormals[3],const FVector2f UVBounds[2],const UE::Math::TVector<T> Displacements[3],const FDisplacementMap & DisplacementMap,const float Center,const FVector2f MagnitudeBounds,const int32 DisplacementBoundsRefinements)
```

AST · строки 62–103

```
72 Объявляет — T MinBarycentric0 = FMath::Min3(Barycentrics[0].X, Barycentrics[1].X, Barycentrics[2].X);
73 Объявляет — T MaxBarycentric0 = FMath::Max3(Barycentrics[0].X, Barycentrics[1].X, Barycentrics[2].X);
75 Объявляет — T MinBarycentric1 = FMath::Min3(Barycentrics[0].Y, Barycentrics[1].Y, Barycentrics[2].Y);
76 Объявляет — T MaxBarycentric1 = FMath::Max3(Barycentrics[0].Y, Barycentrics[1].Y, Barycentrics[2].Y);
78 Объявляет — TAffine<T, 2> Barycentric0(MinBarycentric0, MaxBarycentric0, 0);
79 Объявляет — TAffine<T, 2> Barycentric1(MinBarycentric1, MaxBarycentric1, 1);
80 Объявляет — TAffine<T, 2> Barycentric2 = TAffine<T, 2 >(1.0) - Barycentric0 - Barycentric1;
82 Объявляет — TAffine<UE::Math::TVector<T>, 2> LerpedDisplacement;
83 Записывает в LerpedDisplacement значение TAffine<UE::Math::TVector<T>, 2>(Displacements[0]) * Barycentric0
84 Обновляет LerpedDisplacement операцией += с TAffine<UE::Math::TVector<T>, 2>(Displacements[1]) * Barycentric1
85 Обновляет LerpedDisplacement операцией += с TAffine<UE::Math::TVector<T>, 2>(Displacements[2]) * Barycentric2
87 Объявляет — TAffine<UE::Math::TVector<T>, 2> Normal;
88 Записывает в Normal значение TAffine<UE::Math::TVector<T>, 2>(VertexNormals[0]) * Barycentric0
89 Обновляет Normal операцией += с TAffine<UE::Math::TVector<T>, 2>(VertexNormals[1]) * Barycentric1
90 Обновляет Normal операцией += с TAffine<UE::Math::TVector<T>, 2>(VertexNormals[2]) * Barycentric2
91 Записывает в Normal значение Normalize(Normal)
93 Объявляет — const FVector2f DisplacementBounds = DisplacementMap.SampleHierarchical(UVBounds[0], UVBounds[1], DisplacementBoundsRefinements) - FVector2f(Center);
96 Объявляет — const FVector2f ScaledDisplacementBounds( FMath::Min(MagnitudeBounds[0]*DisplacementBounds[0], MagnitudeBounds[1]*DisplacementBounds[0]), FMath::Max(MagnitudeBounds[0]*DisplacementBounds[1], MagnitudeBounds[1]*DisplacementBounds[1]));
99 Объявляет — TAffine<T, 2> Displacement( ScaledDisplacementBounds[0], ScaledDisplacementBounds[1] );
100 Объявляет — TAffine<T, 2> Error = (Normal * Displacement - LerpedDisplacement).SizeSquared();
102 Возвращает UE::Math::TVector2<T>(Error.GetMin(), Error.GetMax())
```

<a id="sym-1438949"></a>

## UE::Geometry::TessellationUtil::GetNumSamples

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveMetrics.h, строка 117 · function

```
int32 UE::Geometry::TessellationUtil::GetNumSamples(const UE::Math::TVector<T> Barycentrics[3],const FVector2f VertexUVs[3],const FVector2f MapRes)
```

AST · строки 117–145

```
122 Объявляет — FVector2f UVs[3];
123 Цикл — for (int k = 0; k < 3; k++)
125   Записывает в UVs[k] значение VertexUVs[0] * static_cast<float>(Barycentrics[k].X)
126   Обновляет UVs[k] операцией += с VertexUVs[1] * static_cast<float>(Barycentrics[k].Y)
127   Обновляет UVs[k] операцией += с VertexUVs[2] * static_cast<float>(Barycentrics[k].Z)
129   Обновляет UVs[k].X операцией *= с MapRes[0]
130   Обновляет UVs[k].Y операцией *= с MapRes[1]
133 Объявляет — FVector2f Edge01 = UVs[1] - UVs[0];
134 Объявляет — FVector2f Edge12 = UVs[2] - UVs[1];
135 Объявляет — FVector2f Edge20 = UVs[0] - UVs[2];
137 Объявляет — T MaxEdgeLength = FMath::Sqrt(FMath::Max3( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared()));
142 Объявляет — T AreaInTexels = FMath::Abs(0.5 * (Edge01 ^ Edge12));
144 Возвращает static_cast<int32>(FMath::CeilToInt(FMath::Max(MaxEdgeLength, AreaInTexels)))
```

<a id="sym-1438950"></a>

## UE::Geometry::TAdaptiveTessellator::HashPosition

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 97 · function

```
uint32 UE::Geometry::TAdaptiveTessellator::HashPosition(const FVector3f & Position)
```

AST · строки 97–112

```
99 Объявляет — union { float f; uint32 i; } x;
100 Объявляет — union { float f; uint32 i; } y;
101 Объявляет — union { float f; uint32 i; } z;
103 Записывает в x.f значение Position.X
104 Записывает в y.f значение Position.Y
105 Записывает в z.f значение Position.Z
107 Возвращает Murmur32({ Position.X == 0.0f ? 0u : x.i, Position.Y == 0.0f ? 0u : y.i, Position.Z == 0.0f ? 0u : z.i })
```

<a id="sym-1438951"></a>

## UE::Geometry::TAdaptiveTessellator::HashPosition

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 114 · function

```
uint32 UE::Geometry::TAdaptiveTessellator::HashPosition(const FVector3d & Position)
```

AST · строки 114–129

```
116 Объявляет — union { double f; uint64 i; } x;
117 Объявляет — union { double f; uint64 i; } y;
118 Объявляет — union { double f; uint64 i; } z;
120 Записывает в x.f значение Position.X
121 Записывает в y.f значение Position.Y
122 Записывает в z.f значение Position.Z
124 Возвращает static_cast<uint32>(Murmur64({ Position.X == 0.0 ? 0u : x.i, Position.Y == 0.0 ? 0u : y.i, Position.Z == 0.0 ? 0u : z.i }))
```

<a id="sym-1438952"></a>

## UE::Geometry::TAdaptiveTessellator::SubtriangleBarycentrics

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 133 · function

```
void UE::Geometry::TAdaptiveTessellator::SubtriangleBarycentrics(uint32 TriX,uint32 TriY,uint32 FlipTri,uint32 NumSubdivisions,UE::Math::TVector<T> Barycentrics[3])
```

AST · строки 133–160

```
144 Объявляет — uint32 VertXY[3][2] = { { TriX, TriY }, { TriX, TriY + 1}, { TriX + 1, TriY }, };
150 Обновляет VertXY[0][1] операцией += с FlipTri
151 Обновляет VertXY[1][0] операцией += с FlipTri
153 Цикл — for (int Corner = 0; Corner < 3; Corner++)
155   Записывает в Barycentrics[Corner][0] значение static_cast<T>(VertXY[Corner][0])
156   Записывает в Barycentrics[Corner][1] значение static_cast<T>(VertXY[Corner][1])
157   Записывает в Barycentrics[Corner][2] значение static_cast<T>(NumSubdivisions - VertXY[Corner][0] - VertXY[Corner][1])
158   Обновляет Barycentrics[Corner] операцией /= с static_cast<T>(NumSubdivisions)
```

<a id="sym-1438953"></a>

## UE::Geometry::TAdaptiveTessellator::EquilateralArea

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 163 · function

```
T UE::Geometry::TAdaptiveTessellator::EquilateralArea(T EdgeLength)
```

AST · строки 163–167

```
165 Объявляет — constexpr T sqrt3_4 = T(0.4330127018922193);
166 Возвращает sqrt3_4 * FMath::Square( EdgeLength * EdgeLength )
```

<a id="sym-1438954"></a>

## UE::Geometry::TAdaptiveTessellator::SubtriangleArea

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 170 · function

```
T UE::Geometry::TAdaptiveTessellator::SubtriangleArea(const UE::Math::TVector<T> & Barycentrics0,const UE::Math::TVector<T> & Barycentrics1,const UE::Math::TVector<T> & Barycentrics2,T TriangleArea)
```

AST · строки 170–174

```
173 Возвращает TriangleArea * FMath::Abs( Barycentrics0 | ( Barycentrics1 ^ Barycentrics2 ) )
```

<a id="sym-1438955"></a>

## UE::Geometry::TAdaptiveTessellator::DistanceToEdge

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 178 · function

```
T UE::Geometry::TAdaptiveTessellator::DistanceToEdge(T Barycentric,T EdgeLength,T TriangleArea)
```

AST · строки 178–181

```
180 Возвращает T(2.) * Barycentric * TriangleArea / EdgeLength
```

<a id="sym-1438956"></a>

## UE::Geometry::TAdaptiveTessellator::NextEdge

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 186 · function

```
int32 UE::Geometry::TAdaptiveTessellator::NextEdge(int32 e)
```

AST · строки 186–186

```
186 Возвращает (e+1)%3
```

<a id="sym-1438957"></a>

## UE::Geometry::TAdaptiveTessellator::PrevEdge

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 187 · function

```
int32 UE::Geometry::TAdaptiveTessellator::PrevEdge(int32 e)
```

AST · строки 187–187

```
187 Возвращает (e+2)%3
```

<a id="sym-1438958"></a>

## UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 195 · function

```
UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator(MeshT & InMesh,DisplacementPolicyT & InDisplacementPolicy,const FAdaptiveTessellatorOptions & InOptions)
```

AST · строки 195–355

```
199 Инициализирует — : Mesh(InMesh) , DisplacementPolicy(InDisplacementPolicy) , Options(InOptions)
203 Объявляет — const EParallelForFlags ParallelForFlags = Options.bSingleThreaded ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None;
205 Вызывает TriSplitRecords.AddUninitialized( Mesh.MaxTriID() )
206 Вызывает Displacements.Init( VecType( std::numeric_limits<RealType>::signaling_NaN(), std::numeric_limits<RealType>::signaling_NaN(), std::numeric_limits<RealType>::signaling_NaN() ), Mesh.MaxVertexID() )
210 Цикл — for( int32 TriIndex = 0; TriIndex < Mesh.MaxTriID(); ++TriIndex )
212   Если (!Mesh.IsValidTri(TriIndex))
214     Переходит к следующей итерации — continue;
216   Цикл — for( int k = 0; k < 3; k++ )
218     Объявляет — const uint32 VID = Mesh.GetVertexIndex(TriIndex, k);
219     Вызывает check(Mesh.IsValidVertex(VID))
220     Если (!VectorUtil::IsFinite(Displacements[VID]))
222       Записывает в Displacements[VID] значение DisplacementPolicy.GetVertexDisplacement(VID, TriIndex)
223       Если (!ensure(UE::Geometry::VectorUtil::IsFinite(Displacements[VID])))
225         Записывает в Displacements[VID] значение VecType(0., 0., 0.)
231 Вызывает SplitRequests.SetNum( TriSplitRecords.Num() )
232 Записывает в NumSplits значение 0
234 Вызывает NumNewTriangles.store(0)
236 Если ( static_cast<uint32>(Mesh.MaxTriID()) >= Options.MaxTriangles )
238   Завершает вызов без значения
241 Вызывает ParallelFor( TEXT("TAdaptiveTessellator.FindSplitBVH.PF"), TriSplitRecords.Num(), 32, [&]( uint32 TriIndex ) { CheckSplitAndEnqueue( TriIndex, 0 ); }, ParallelForFlags )
247 Объявляет — int32 Iter = 0;
248 Цикл с условием — while( NumSplits )
252   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("TAdaptiveTessellator.SortSplits.SF")
253   Вызывает SplitRequests.SetNum( NumSplits, EAllowShrinking::No )
254   Вызывает SplitRequests.Sort()
257   Цикл — for( int32 i = 0; i < SplitRequests.Num(); i++ )
259     Записывает в TriSplitRecords[ SplitRequests[i] ].RequestIndex значение i
263   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT("TAdaptiveTessellator.SplitTriangles.SF")
264   Цикл с условием — while( SplitRequests.Num() )
266     Вызывает SplitTriangle( SplitRequests.Pop() )
270   Если ( static_cast<uint32>(Mesh.MaxTriID()) >= Options.MaxTriangles)
272     Выходит из ближайшего цикла или switch — break;
275   Вызывает SplitRequests.SetNum( TriSplitRecords.Num() )
276   Записывает в NumSplits значение 0
278   Вызывает NumNewTriangles.store(0)
280   Вызывает ParallelFor( TEXT("TAdaptiveTessellator.FindSplitBVH.PF"), FindRequests.Num(), 32, [&]( uint32 i ) { CheckSplitAndEnqueue( FindRequests[i], Iter ); }, ParallelForFlags)
286   Вызывает FindRequests.Reset()
288   Операция — Iter++
291 Если ( Options.bCrackFree && Mesh.IsTriangleSoup())
293   Объявляет — TArray<VecType> OldDisplacements;
294   Вызывает OldDisplacements.AddUninitialized( Displacements.Num() )
295   Вызывает Swap( Displacements, OldDisplacements )
297   Объявляет — FHashTable HashTable( 1 << FMath::FloorLog2( Mesh.MaxVertexID() ), Mesh.MaxVertexID() );
298   Вызывает ParallelFor( TEXT("TAdaptiveTessellator.HashVerts.PF"), Mesh.MaxVertexID(), 4096, [&]( int32 i ) { if (Mesh.IsValidVertex(i)) { // HashTable expects 32bit HashTable.Add_Concurrent( static_cast<uint32>(HashPosition(Mesh.GetVertexPosition(i))), i ); } }, ParallelForFlags )
308   Вызывает ParallelFor( TEXT("TAdaptiveTessellator.HashVerts.PF"), Mesh.MaxVertexID(), 4096, [&]( int32 VID ) { if (!Mesh.IsValidVertex(VID)) { return; } VecType Average( 0.0 ); int32 Count = 0; uint32 Hash = static_cast<uint32>(HashPosition( Mesh.GetVertexPosition(VID) )); for( uint32 OtherIndex = HashTable.First( Hash ); HashTable.IsValid( OtherIndex ); OtherIndex = HashTable.Next( OtherIndex ) ) { if( Mesh.GetVertexPosition(VID) == Mesh.GetVertexPosition(OtherIndex) ) { Average += OldDisplacements[ OtherIndex ]; Count++; } } Displacements[VID] = Average / Count; }, ParallelForFlags )
333 Если (Options.bFinalDisplace)
335   Вызывает ParallelFor(TEXT("TAdaptiveTessellator.Displace.PF"), Mesh.MaxVertexID(), 4096, [&](int32 VID) { if (Mesh.IsValidVertex(VID)) { if (ensure(VectorUtil::IsFinite(Displacements[VID]))) { Mesh.SetVertexPosition(VID, Mesh.GetVertexPosition(VID) + Displacements[VID]); } } }, ParallelForFlags)
349 Вызывает Displacements.Empty()
350 Вызывает check(Displacements.Max() == 0)
352 Вызывает TriSplitRecords.Empty()
353 Вызывает FindRequests.Empty()
354 Вызывает SplitRequests.Empty()
```

<a id="sym-1438959"></a>

## UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460702

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 243 · function

```
UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460702( uint32 TriIndex )
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [&]
244 Вызывает CheckSplitAndEnqueue( TriIndex, 0 )
```

<a id="sym-1438960"></a>

## UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460802

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 282 · function

```
UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460802( uint32 i )
```

Лямбда AST · строки 282–284

```
281 Захват лямбды — [&]
283 Вызывает CheckSplitAndEnqueue( FindRequests[i], Iter )
```

<a id="sym-1438961"></a>

## UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460902

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 300 · function

```
UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460902( int32 i )
```

Лямбда AST · строки 300–306

```
299 Захват лямбды — [&]
301 Если (Mesh.IsValidVertex(i))
304   Вызывает HashTable.Add_Concurrent( static_cast<uint32>(HashPosition(Mesh.GetVertexPosition(i))), i )
```

<a id="sym-1438962"></a>

## UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460a02

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 310 · function

```
UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460a02( int32 VID )
```

Лямбда AST · строки 310–330

```
309 Захват лямбды — [&]
311 Если (!Mesh.IsValidVertex(VID))
313   Завершает вызов без значения
316 Объявляет — VecType Average( 0.0 );
317 Объявляет — int32 Count = 0;
319 Объявляет — uint32 Hash = static_cast<uint32>(HashPosition( Mesh.GetVertexPosition(VID) ));
320 Цикл — for( uint32 OtherIndex = HashTable.First( Hash ); HashTable.IsValid( OtherIndex ); OtherIndex = HashTable.Next( OtherIndex ) )
322   Если ( Mesh.GetVertexPosition(VID) == Mesh.GetVertexPosition(OtherIndex) )
324     Обновляет Average операцией += с OldDisplacements[ OtherIndex ]
325     Операция — Count++
329 Записывает в Displacements[VID] значение Average / Count
```

<a id="sym-1438963"></a>

## UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460b02

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 337 · function

```
UE::Geometry::TAdaptiveTessellator::TAdaptiveTessellator::__anondbcb89460b02(int32 VID)
```

Лямбда AST · строки 337–345

```
336 Захват лямбды — [&]
338 Если (Mesh.IsValidVertex(VID))
340   Если (ensure(VectorUtil::IsFinite(Displacements[VID])))
342     Вызывает Mesh.SetVertexPosition(VID, Mesh.GetVertexPosition(VID) + Displacements[VID])
```

<a id="sym-1438964"></a>

## UE::Geometry::TAdaptiveTessellator::CouldFlipEdge

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 358 · function

```
bool UE::Geometry::TAdaptiveTessellator::CouldFlipEdge(int32 TriIndex,int32 TriEdgeIndex) const
```

AST · строки 358–381

```
361 Объявляет — const int32 AdjTriIndex = Mesh.GetAdjTriangle(TriIndex, TriEdgeIndex);
362 Если (AdjTriIndex < 0)
364   Возвращает false
367 Если (!Mesh.EdgeManifoldCheck(TriIndex, TriEdgeIndex))
369   Возвращает false
372 Если (!Mesh.AllowEdgeFlip(TriIndex, TriEdgeIndex, AdjTriIndex))
374   Возвращает false
377 Объявляет — const VecType TriNormal = Mesh.GetTriangleNormal( TriIndex );
378 Объявляет — const VecType AdjNormal = Mesh.GetTriangleNormal( AdjTriIndex );
380 Возвращает ( TriNormal | AdjNormal ) > RealType(Options.CosineThreshold)
```

<a id="sym-1438965"></a>

## UE::Geometry::TAdaptiveTessellator::FindSplitBVH

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 383 · prototype

```
void UE::Geometry::TAdaptiveTessellator::FindSplitBVH(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438974)

<a id="sym-1438966"></a>

## UE::Geometry::TAdaptiveTessellator::SplitTriangle

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 385 · prototype

```
void UE::Geometry::TAdaptiveTessellator::SplitTriangle(uint32 TriIndex)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438977)

<a id="sym-1438967"></a>

## UE::Geometry::TAdaptiveTessellator::SetDisplacementAt

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 387 · function

```
void UE::Geometry::TAdaptiveTessellator::SetDisplacementAt(int32 VertexIndex,VecType Displacement)
```

AST · строки 387–395

```
389 Если (VertexIndex >= Displacements.Num())
392   Вызывает Displacements.AddUninitialized(1 + VertexIndex - Displacements.Num())
394 Записывает в Displacements[VertexIndex] значение Displacement
```

<a id="sym-1438968"></a>

## UE::Geometry::TAdaptiveTessellator::GrowTriRecords

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 397 · function

```
void UE::Geometry::TAdaptiveTessellator::GrowTriRecords(int32 Num)
```

AST · строки 397–403

```
399 Если (Num > TriSplitRecords.Num())
401   Вызывает TriSplitRecords.AddDefaulted(Num - TriSplitRecords.Num())
```

<a id="sym-1438969"></a>

## UE::Geometry::TAdaptiveTessellator::AddFindRequest

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 411 · prototype

```
void UE::Geometry::TAdaptiveTessellator::AddFindRequest(int32 TriIndex)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438978)

<a id="sym-1438970"></a>

## UE::Geometry::TAdaptiveTessellator::CheckSplitAndEnqueue

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 413 · prototype

```
void UE::Geometry::TAdaptiveTessellator::CheckSplitAndEnqueue(int32 TriIndex,int32 Level)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438979)

<a id="sym-1438971"></a>

## UE::Geometry::TAdaptiveTessellator::EnqueueSplitRequest

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 415 · prototype

```
void UE::Geometry::TAdaptiveTessellator::EnqueueSplitRequest(int32 TriIndex,VecType Barycentrics)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438980)

<a id="sym-1438972"></a>

## UE::Geometry::TAdaptiveTessellator::RemoveSplitRequest

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 417 · prototype

```
void UE::Geometry::TAdaptiveTessellator::RemoveSplitRequest(int32 TriIndex)
```

[Разбор связанной реализации](symbols-1439.md#sym-1438981)

<a id="sym-1438973"></a>

## UE::Geometry::TAdaptiveTessellator::TryDelaunayFlip

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 419 · prototype

```
void UE::Geometry::TAdaptiveTessellator::TryDelaunayFlip(int32 TriIndex,int TriEdgeIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 752](symbols-1439.md#sym-1438977)

<a id="sym-1438974"></a>

## UE::Geometry::TAdaptiveTessellator::FindSplitBVH

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 435 · function

```
void UE::Geometry::TAdaptiveTessellator::FindSplitBVH(uint32 TriIndex)
```

AST · строки 435–691

```
437 Объявляет — const VecType P0 = Mesh.GetVertexPosition(TriIndex, 0);
438 Объявляет — const VecType P1 = Mesh.GetVertexPosition(TriIndex, 1);
439 Объявляет — const VecType P2 = Mesh.GetVertexPosition(TriIndex, 2);
441 Объявляет — const VecType Edge01 = P1 - P0;
442 Объявляет — const VecType Edge12 = P2 - P1;
443 Объявляет — const VecType Edge20 = P0 - P2;
445 Объявляет — const VecType EdgeLengths( Edge01.Length(), Edge12.Length(), Edge20.Length() );
447 Если ( EdgeLengths[0] < Options.SampleRate && EdgeLengths[1] < Options.SampleRate && EdgeLengths[2] < Options.SampleRate )
451   Завершает вызов без значения
454 Объявляет — const RealType TriArea = RealType(0.5) * ( Edge01 ^ Edge20 ).Size();
457 Объявляет — const RealType SampleArea = static_cast<RealType>(EquilateralArea( Options.SampleRate ));
459 Объявляет — const FIndex3i Triangle = Mesh.GetTriangle(TriIndex);
461 Объявляет — const VecType& Displacement0 = Displacements[ Triangle.A ];
462 Объявляет — const VecType& Displacement1 = Displacements[ Triangle.B ];
463 Объявляет — const VecType& Displacement2 = Displacements[ Triangle.C ];
465 Объявляет — bool bCouldFlipEdge[3];
466 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
467   Записывает в bCouldFlipEdge[ EdgeIndex ] значение CouldFlipEdge( TriIndex, EdgeIndex )
469 Объявляет — VecType BestSplit = VecType::ZeroVector;
470 Объявляет — RealType BestError = -1.0f;
472 Операция — struct FNode { RealType ErrorMin; RealType ErrorMax; uint32 TriX : 13; uint32 TriY : 13; uint32 FlipTri : 1; uint32 Level : 4; }
482 Объявляет — TArray<FNode, TInlineAllocator<256>> Candidates;
484 Объявляет — FNode Node;
485 Записывает в Node.ErrorMin значение 0.0f
486 Записывает в Node.ErrorMax значение MAX_flt
487 Записывает в Node.TriX значение 0
488 Записывает в Node.TriY значение 0
489 Записывает в Node.FlipTri значение 0
490 Записывает в Node.Level значение 0
493 Объявляет — VecType Barycentrics[3] = { { 1.0f, 0.0f, 0.0f }, { 0.0f, 1.0f, 0.0f }, { 0.0f, 0.0f, 1.0f }, };
500 Объявляет — const UE::Math::TVector2<RealType> ErrorBounds = DisplacementPolicy.GetErrorBounds( Barycentrics, Displacement0, Displacement1, Displacement2, TriIndex );
507 Записывает в Node.ErrorMin значение ErrorBounds.X
508 Записывает в Node.ErrorMax значение ErrorBounds.Y
511 Объявляет — RealType ErrorMinimum = Options.TargetError;
513 Цикл с условием — while( Node.ErrorMax >= ErrorMinimum && Node.ErrorMax > BestError * 1.25f + Options.TargetError )
516   Цикл — for( uint32 ChildIndex = 0; ChildIndex < 4; ChildIndex++ )
518     Объявляет — FNode ChildNode;
519     Записывает в ChildNode.Level значение Node.Level + 1
520     Записывает в ChildNode.FlipTri значение Node.FlipTri
527     Записывает в ChildNode.TriX значение Node.TriX * 2 + ( ChildIndex & 1 )
528     Записывает в ChildNode.TriY значение Node.TriY * 2 + ( ChildIndex >> 1 )
530     Если ( Node.FlipTri )
532       Обновляет ChildNode.TriX операцией ^= с 1
533       Обновляет ChildNode.TriY операцией ^= с 1
536     Если ( ChildIndex == 3 )
538       Обновляет ChildNode.TriX операцией ^= с 1
539       Обновляет ChildNode.TriY операцией ^= с 1
540       Обновляет ChildNode.FlipTri операцией ^= с 1
543     Объявляет — VecType Barycentrics[3];
544     Вызывает SubtriangleBarycentrics<RealType>( ChildNode.TriX, ChildNode.TriY, ChildNode.FlipTri, 1 << ChildNode.Level, Barycentrics )
548     Объявляет — UE::Math::TVector2<RealType> ErrorBounds = DisplacementPolicy.GetErrorBounds( Barycentrics, Displacement0, Displacement1, Displacement2, TriIndex );
555     Записывает в ChildNode.ErrorMin значение ErrorBounds.X
556     Записывает в ChildNode.ErrorMax значение ErrorBounds.Y
559     Записывает в ChildNode.ErrorMin значение FMath::Max( ChildNode.ErrorMin, Node.ErrorMin )
560     Записывает в ChildNode.ErrorMax значение FMath::Min( ChildNode.ErrorMax, Node.ErrorMax )
564     Если ( ErrorMinimum > ChildNode.ErrorMax )
565       Переходит к следующей итерации — continue;
567     Если ( ErrorMinimum < ChildNode.ErrorMin )
568       Записывает в ErrorMinimum значение ChildNode.ErrorMin
570     Если ( ChildNode.ErrorMax > BestError * 1.25f + Options.TargetError )
572       Объявляет — int32 NumSamples = 64;
574       Объявляет — bool bStopTraversal = ChildNode.Level == 12 || ChildNode.ErrorMax - ChildNode.ErrorMin < Options.TargetError;
575       Если ( !bStopTraversal )
577         Объявляет — RealType ChildArea = SubtriangleArea<RealType>( Barycentrics[0], Barycentrics[1], Barycentrics[2], TriArea );
579         Объявляет — const bool bSmallEnough = ChildArea < SampleArea * RealType(16.);
580         Записывает в NumSamples значение FMath::Min( NumSamples, static_cast<int32>(FMath::CeilToInt( ChildArea / SampleArea )) )
582         Записывает в bStopTraversal значение bSmallEnough
585       Если ( !bStopTraversal )
587         Записывает в NumSamples значение FMath::Min( NumSamples, DisplacementPolicy.GetNumSamples(Barycentrics, Triangle, TriIndex))
588         Записывает в bStopTraversal значение NumSamples <= 16
591       Если ( bStopTraversal )
593         Цикл — for( int32 i = 0; i < NumSamples; i++ )
596           Объявляет — uint32 Reverse = ReverseBits< uint32 >( i + 1 );
597           Записывает в Reverse значение Reverse ^ (Reverse >> 1)
599           Объявляет — UE::Math::TVector2<RealType> Random;
602           Записывает в Random.X значение RealType( i + 1 ) / RealType( NumSamples + 1 )
603           Записывает в Random.Y значение RealType( Reverse >> 8 ) * 0x1p-24f
606           Если ( Random.X < Random.Y )
608             Обновляет Random.X операцией *= с 0.5f
609             Обновляет Random.Y операцией -= с Random.X
611           Иначе
613             Обновляет Random.Y операцией *= с 0.5f
614             Обновляет Random.X операцией -= с Random.Y
617           Объявляет — VecType Split;
618           Записывает в Split.X значение Random.X
619           Записывает в Split.Y значение Random.Y
620           Записывает в Split.Z значение 1.0f - Split.X - Split.Y
622           Объявляет — RealType DistToEdge[3];
623           Записывает в DistToEdge[0] значение DistanceToEdge<RealType>( Split[2], EdgeLengths[0], TriArea )
624           Записывает в DistToEdge[1] значение DistanceToEdge<RealType>( Split[0], EdgeLengths[1], TriArea )
625           Записывает в DistToEdge[2] значение DistanceToEdge<RealType>( Split[1], EdgeLengths[2], TriArea )
627           Объявляет — uint32 e0 = FMath::Min3Index( DistToEdge[0], DistToEdge[1], DistToEdge[2] );
628           Объявляет — uint32 e1 = (1 << e0) & 3;
629           Объявляет — uint32 e2 = (1 << e1) & 3;
631           Вызывает CA_ASSUME(e1 <= 2)
632           Вызывает CA_ASSUME(e2 <= 2)
634           Объявляет — bool bTooCloseToEdge = DistToEdge[ e0 ] < 0.5f * Options.SampleRate;
635           Если ( bTooCloseToEdge && !bCouldFlipEdge[ e0 ] )
637             Записывает в Split[ e0 ] значение Split[ e0 ] / ( Split[ e0 ] + Split[ e1 ] )
638             Записывает в Split[ e1 ] значение 1.0f - Split[ e0 ]
639             Записывает в Split[ e2 ] значение 0.0f
641             Объявляет — bool bTooCloseToEdge1 = !bCouldFlipEdge[ e1 ] && DistanceToEdge<RealType>( Split[ e0 ], EdgeLengths[ e1 ], TriArea ) < 0.5f * Options.SampleRate;
642             Объявляет — bool bTooCloseToEdge2 = !bCouldFlipEdge[ e2 ] && DistanceToEdge<RealType>( Split[ e1 ], EdgeLengths[ e2 ], TriArea ) < 0.5f * Options.SampleRate;
643             Записывает в bTooCloseToEdge значение bTooCloseToEdge1 || bTooCloseToEdge2
646           Если ( !bTooCloseToEdge )
648             Объявляет — const VecType NewDisplacement = DisplacementPolicy.GetDisplacement(Split, TriIndex);
650             Объявляет — VecType LerpedDisplacement;
651             Записывает в LerpedDisplacement значение Displacement0 * Split.X
652             Обновляет LerpedDisplacement операцией += с Displacement1 * Split.Y
653             Обновляет LerpedDisplacement операцией += с Displacement2 * Split.Z
655             Объявляет — const RealType Error = ( NewDisplacement - LerpedDisplacement ).SizeSquared();
657             Если ( BestError < Error )
659               Записывает в BestSplit значение Split
660               Записывает в BestError значение Error
665       Иначе
668         Вызывает Candidates.HeapPush( ChildNode, [&]( const FNode& Node0, const FNode& Node1 ) { return Node0.ErrorMax > Node1.ErrorMax; } )
677   Если ( Candidates.IsEmpty() )
678     Выходит из ближайшего цикла или switch — break;
680   Вызывает Candidates.HeapPop( Node, [&]( const FNode& Node0, const FNode& Node1 ) { return Node0.ErrorMax > Node1.ErrorMax; }, EAllowShrinking::No )
687 Если ( BestError > Options.TargetError )
689   Вызывает EnqueueSplitRequest( TriIndex, BestSplit )
```

<a id="sym-1438975"></a>

## UE::Geometry::TAdaptiveTessellator::FindSplitBVH::__anondbcb89460c02

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 670 · function

```
UE::Geometry::TAdaptiveTessellator::FindSplitBVH::__anondbcb89460c02( const FNode& Node0, const FNode& Node1 )
```

Лямбда AST · строки 670–672

```
669 Захват лямбды — [&]
671 Возвращает Node0.ErrorMax > Node1.ErrorMax
```

<a id="sym-1438976"></a>

## UE::Geometry::TAdaptiveTessellator::FindSplitBVH::__anondbcb89460d02

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 682 · function

```
UE::Geometry::TAdaptiveTessellator::FindSplitBVH::__anondbcb89460d02( const FNode& Node0, const FNode& Node1 )
```

Лямбда AST · строки 682–684

```
681 Захват лямбды — [&]
683 Возвращает Node0.ErrorMax > Node1.ErrorMax
```

<a id="sym-1438977"></a>

## UE::Geometry::TAdaptiveTessellator::SplitTriangle

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 694 · function

```
void UE::Geometry::TAdaptiveTessellator::SplitTriangle(uint32 TriIndex)
```

AST · строки 694–782

```
696 Объявляет — const VecType Barycentrics = TriSplitRecords[ TriIndex ].SplitBarycentrics;
697 Записывает в TriSplitRecords[ TriIndex ].RequestIndex значение -1
700 Цикл — for( uint32 EdgeIndex = 0; EdgeIndex < 3; EdgeIndex++ )
702   Если ( Barycentrics[ ( EdgeIndex + 2 ) % 3 ] == RealType(0) )
704     Если (!Mesh.AllowEdgeSplit(TriIndex, EdgeIndex))
706       Завершает вызов без значения
709     Объявляет — const FEdgeSplitInfo SplitInfo = Mesh.SplitEdge( TriIndex, EdgeIndex, Barycentrics[EdgeIndex] );
711     Если (SplitInfo.NewTriIndex[0] == IndexConstants::InvalidID)
713       Завершает вызов без значения
716     Объявляет — int NumNewTris = 0;
719     Цикл — for( int32 j = 0; j < 2; j++ )
721       Если (SplitInfo.OldTriIndex[j] >= 0)
723         Объявляет — const VecType NewDisplacement = DisplacementPolicy.GetVertexDisplacement(SplitInfo.NewVertIndex[j], SplitInfo.OldTriIndex[j]);
726         Если (j == 1 && SplitInfo.NewVertIndex[1] == SplitInfo.NewVertIndex[0])
728           Объявляет — VecType& D = Displacements[SplitInfo.NewVertIndex[1]];
729           Записывает в D значение 0.5f * (D + NewDisplacement)
731         Иначе
733           Вызывает SetDisplacementAt(SplitInfo.NewVertIndex[j], NewDisplacement)
736         Операция — ++NumNewTris
740     Вызывает GrowTriRecords(FMath::Max(SplitInfo.NewTriIndex[0], SplitInfo.NewTriIndex[1])+1)
741     Вызывает check(TriSplitRecords.Num() <= Mesh.MaxTriID())
743     Цикл — for( int32 j = 0; j < 2; j++ )
745       Если (SplitInfo.OldTriIndex[j] >= 0)
747         Вызывает RemoveSplitRequest( SplitInfo.OldTriIndex[j] )
749         Вызывает AddFindRequest( SplitInfo.OldTriIndex[j] )
750         Вызывает AddFindRequest( SplitInfo.NewTriIndex[j] )
752         Вызывает TryDelaunayFlip( SplitInfo.OldTriIndex[j], 1 )
753         Вызывает TryDelaunayFlip( SplitInfo.NewTriIndex[j], 2 )
758     Завершает вызов без значения
763 Объявляет — const VecType NewDisplacement = DisplacementPolicy.GetDisplacement(Barycentrics, TriIndex);
764 Объявляет — const FPokeInfo pokeInfo = Mesh.PokeTriangle(TriIndex, Barycentrics);
766 Если (pokeInfo.NewTriIndex[0] != IndexConstants::InvalidID)
768   Вызывает check(pokeInfo.NewTriIndex[0] == TriIndex)
770   Вызывает GrowTriRecords(FMath::Max(pokeInfo.NewTriIndex[1], pokeInfo.NewTriIndex[2]) + 1)
771   Вызывает check(pokeInfo.NewTriIndex[1] < Mesh.MaxTriID())
772   Вызывает check(pokeInfo.NewTriIndex[2] < Mesh.MaxTriID())
774   Вызывает SetDisplacementAt(pokeInfo.NewVertIndex, NewDisplacement)
776   Цикл — for (uint32 LocalTriIndex = 0; LocalTriIndex < 3; ++LocalTriIndex)
778     Вызывает AddFindRequest(pokeInfo.NewTriIndex[LocalTriIndex])
779     Вызывает TryDelaunayFlip(pokeInfo.NewTriIndex[LocalTriIndex], pokeInfo.EdgeIndex[LocalTriIndex])
```

<a id="sym-1438978"></a>

## UE::Geometry::TAdaptiveTessellator::AddFindRequest

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 785 · function

```
void UE::Geometry::TAdaptiveTessellator::AddFindRequest(int32 TriIndex)
```

AST · строки 785–795

```
787 Вызывает check(TriIndex < TriSplitRecords.Num())
788 Объявляет — int32& RequestIndex = TriSplitRecords[ TriIndex ].RequestIndex;
789 Если ( RequestIndex != -2 )
791   Вызывает check( RequestIndex == -1 )
792   Вызывает FindRequests.Add( TriIndex )
793   Записывает в RequestIndex значение -2
```

<a id="sym-1438979"></a>

## UE::Geometry::TAdaptiveTessellator::CheckSplitAndEnqueue

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 798 · function

```
void UE::Geometry::TAdaptiveTessellator::CheckSplitAndEnqueue(const int32 TriIndex,const int32 Level)
```

AST · строки 798–814

```
800 Записывает в TriSplitRecords[ TriIndex ].RequestIndex значение -1
802 Если ( Options.RefinementMethod == EAdaptiveTessellationRefinementMethod::HierarchicalSplit )
804   Вызывает FindSplitBVH( TriIndex )
806 Иначе
808   Объявляет — VecType SplitVertexBary;
809   Если (DisplacementPolicy.ShouldRefine( TriIndex, Displacements, SplitVertexBary, Level ))
811     Вызывает EnqueueSplitRequest( TriIndex, SplitVertexBary )
```

<a id="sym-1438980"></a>

## UE::Geometry::TAdaptiveTessellator::EnqueueSplitRequest

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 817 · function

```
void UE::Geometry::TAdaptiveTessellator::EnqueueSplitRequest(int32 TriIndex,VecType Barycentrics)
```

AST · строки 817–831

```
819 Объявляет — uint32 AddTrianglesPerRefine = 3;
820 Если (Barycentrics[0] == RealType(0) || Barycentrics[1] == RealType(0) || Barycentrics[2] == RealType(0) )
822   Записывает в AddTrianglesPerRefine значение 2
825 Если ( NumNewTriangles.fetch_add(AddTrianglesPerRefine) < Options.MaxTriangles - Mesh.MaxTriID() )
827   Записывает в TriSplitRecords[ TriIndex ].SplitBarycentrics значение Barycentrics
828   Записывает в TriSplitRecords[ TriIndex ].RequestIndex значение NumSplits++
829   Записывает в SplitRequests[ TriSplitRecords[ TriIndex ].RequestIndex ] значение TriIndex
```

<a id="sym-1438981"></a>

## UE::Geometry::TAdaptiveTessellator::RemoveSplitRequest

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 834 · function

```
void UE::Geometry::TAdaptiveTessellator::RemoveSplitRequest(int32 TriIndex)
```

AST · строки 834–843

```
836 Объявляет — int32& RequestIndex = TriSplitRecords[ TriIndex ].RequestIndex;
837 Если ( RequestIndex >= 0 )
839   Записывает в TriSplitRecords[ SplitRequests.Last() ].RequestIndex значение RequestIndex
840   Вызывает SplitRequests.RemoveAtSwap( RequestIndex, EAllowShrinking::No )
841   Записывает в RequestIndex значение -1
```

<a id="sym-1438982"></a>

## UE::Geometry::TAdaptiveTessellator::TryDelaunayFlip

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 846 · function

```
void UE::Geometry::TAdaptiveTessellator::TryDelaunayFlip(int32 TriIndex,int32 TriEdgeIndex)
```

AST · строки 846–904

```
848 Если ( !CouldFlipEdge( TriIndex, TriEdgeIndex ) )
849   Завершает вызов без значения
851 Объявляет — auto ComputeCotangent = [this]( uint32 TriIndex, int TriEdgeIndex ) -> RealType { const uint32 e0 = TriEdgeIndex; const uint32 e1 = NextEdge(TriEdgeIndex); const uint32 e2 = PrevEdge(TriEdgeIndex); const VecType P0 = Mesh.GetVertexPosition(TriIndex, e0); const VecType P1 = Mesh.GetVertexPosition(TriIndex, e1); const VecType P2 = Mesh.GetVertexPosition(TriIndex, e2); const VecType Edge01 = P1 - P0; const VecType Edge12 = P2 - P1; const VecType Edge20 = P0 - P2; VecType EdgeLengthsSqr( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared() ); const RealType TriArea = RealType(0.5) * ( Edge01 ^ Edge20 ).Size(); return RealType(0.25) * ( -EdgeLengthsSqr.X + EdgeLengthsSqr.Y + EdgeLengthsSqr.Z ) / TriArea; };
874 Объявляет — const TPair<int32, int32> OppositeEdge = Mesh.GetAdjEdge(TriIndex, TriEdgeIndex);
876 Объявляет — const RealType LaplacianWeight = RealType(0.5) * (ComputeCotangent( TriIndex, TriEdgeIndex ) + ComputeCotangent( OppositeEdge.Get<0>(), OppositeEdge.Get<1>() ));
879 Объявляет — const bool bFlipEdge = LaplacianWeight < RealType(-1e-6);
880 Если ( bFlipEdge )
882   Объявляет — const FFlipEdgeInfo FlipEdgeInfo = Mesh.FlipEdge(TriIndex, TriEdgeIndex);
884   Если (FlipEdgeInfo.Triangles[0] != IndexConstants::InvalidID)
886     Вызывает check(FlipEdgeInfo.Triangles[1] != IndexConstants::InvalidID)
888     Объявляет — const int32 AdjTriIndex = OppositeEdge.Get<0>();
889     Объявляет — const int32 AdjTriEdgeIndex = OppositeEdge.Get<1>();
891     Вызывает RemoveSplitRequest(TriIndex)
892     Вызывает RemoveSplitRequest(AdjTriIndex)
894     Вызывает AddFindRequest(TriIndex)
895     Вызывает AddFindRequest(AdjTriIndex)
897     Вызывает TryDelaunayFlip(FlipEdgeInfo.Triangles[0], NextEdge(FlipEdgeInfo.SharedEdge[0]))
898     Вызывает TryDelaunayFlip(FlipEdgeInfo.Triangles[0], PrevEdge(FlipEdgeInfo.SharedEdge[0]))
900     Вызывает TryDelaunayFlip(FlipEdgeInfo.Triangles[1], PrevEdge(FlipEdgeInfo.SharedEdge[1]))
901     Вызывает TryDelaunayFlip(FlipEdgeInfo.Triangles[1], NextEdge(FlipEdgeInfo.SharedEdge[1]))
```

<a id="sym-1438983"></a>

## UE::Geometry::TAdaptiveTessellator::TryDelaunayFlip::__anondbcb89460e02

Source/Runtime/GeometryCore/Public/Tessellation/AdaptiveTessellator.h, строка 852 · function

```
RealType UE::Geometry::TAdaptiveTessellator::TryDelaunayFlip::__anondbcb89460e02( uint32 TriIndex, int TriEdgeIndex )
```

Лямбда AST · строки 852–872

```
851 Захват лямбды — [this]
853 Объявляет — const uint32 e0 = TriEdgeIndex;
854 Объявляет — const uint32 e1 = NextEdge(TriEdgeIndex);
855 Объявляет — const uint32 e2 = PrevEdge(TriEdgeIndex);
857 Объявляет — const VecType P0 = Mesh.GetVertexPosition(TriIndex, e0);
858 Объявляет — const VecType P1 = Mesh.GetVertexPosition(TriIndex, e1);
859 Объявляет — const VecType P2 = Mesh.GetVertexPosition(TriIndex, e2);
861 Объявляет — const VecType Edge01 = P1 - P0;
862 Объявляет — const VecType Edge12 = P2 - P1;
863 Объявляет — const VecType Edge20 = P0 - P2;
865 Объявляет — VecType EdgeLengthsSqr( Edge01.SizeSquared(), Edge12.SizeSquared(), Edge20.SizeSquared() );
870 Объявляет — const RealType TriArea = RealType(0.5) * ( Edge01 ^ Edge20 ).Size();
871 Возвращает RealType(0.25) * ( -EdgeLengthsSqr.X + EdgeLengthsSqr.Y + EdgeLengthsSqr.Z ) / TriArea
```

<a id="sym-1438984"></a>

## UE::Geometry::Affine::Abs

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 19 · function

```
T UE::Geometry::Affine::Abs(const T A)
```

Возвращает результат FMath::Abs с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает FMath::Abs(A)
```

<a id="sym-1438985"></a>

## UE::Geometry::Affine::Abs

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 20 · function

```
TVector2<T> UE::Geometry::Affine::Abs(const TVector2<T> & V)
```

AST · строки 20–20

```
20 Возвращает TVector2<T>(FMath::Abs(V.X), FMath::Abs(V.Y))
```

<a id="sym-1438986"></a>

## UE::Geometry::Affine::Abs

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 21 · function

```
TVector<T> UE::Geometry::Affine::Abs(const TVector<T> & V)
```

AST · строки 21–21

```
21 Возвращает TVector <T>(FMath::Abs(V.X), FMath::Abs(V.Y), FMath::Abs(V.Z))
```

<a id="sym-1438987"></a>

## UE::Geometry::Affine::Abs

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 22 · function

```
TVector4<T> UE::Geometry::Affine::Abs(const TVector4<T> & V)
```

AST · строки 22–22

```
22 Возвращает TVector4<T>(FMath::Abs(V.X), FMath::Abs(V.Y), FMath::Abs(V.Z), FMath::Abs(V.W))
```

<a id="sym-1438988"></a>

## UE::Geometry::TAffine::TAffine

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 40 · function

```
UE::Geometry::TAffine::TAffine()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1438989"></a>

## UE::Geometry::TAffine::TAffine

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 41 · function

```
UE::Geometry::TAffine::TAffine(T Constant)
```

Границы Ctags · строки 41–47

```
45 Цикл — for( uint32 i = 0; i < Num; i++ )
46   Записывает в e[i] значение T( 0.0f )
```

<a id="sym-1438990"></a>

## UE::Geometry::TAffine::TAffine

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 49 · function

```
UE::Geometry::TAffine::TAffine(T Min,T Max)
```

Границы Ctags · строки 49–55

```
53 Цикл — for( uint32 i = 0; i < Num; i++ )
54   Записывает в e[i] значение T( 0.0f )
```

<a id="sym-1438991"></a>

## UE::Geometry::TAffine::TAffine

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 57 · function

```
UE::Geometry::TAffine::TAffine(T Min,T Max,uint32 Index)
```

Границы Ctags · строки 57–64

```
61 Цикл — for( uint32 i = 0; i < Num; i++ )
62   Записывает в e[i] значение T( 0.0f )
63 Записывает в e[ Index ] значение 0.5f * ( Max - Min )
```

<a id="sym-1438992"></a>

## UE::Geometry::TAffine::operator +=

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 66 · function

```
TAffine<T,Num> & UE::Geometry::TAffine::operator +=(const TAffine<T,Num> & Other)
```

Границы Ctags · строки 66–74

```
68 Обновляет c операцией += с Other.c
69 Обновляет K операцией += с Other.K
70 Цикл — for( uint32 i = 0; i < Num; i++ )
71   Обновляет e[i] операцией += с Other.e[i]
73 Возвращает *this
```

<a id="sym-1438993"></a>

## UE::Geometry::TAffine::operator +

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 76 · function

```
TAffine<T,Num> UE::Geometry::TAffine::operator +(const TAffine<T,Num> & Other) const
```

AST · строки 76–79

```
78 Возвращает TAffine< T, Num >(*this) += Other
```

<a id="sym-1438994"></a>

## UE::Geometry::TAffine::operator -=

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 81 · function

```
TAffine<T,Num> & UE::Geometry::TAffine::operator -=(const TAffine<T,Num> & Other)
```

Границы Ctags · строки 81–89

```
83 Обновляет c операцией -= с Other.c
84 Обновляет K операцией += с Other.K
85 Цикл — for( uint32 i = 0; i < Num; i++ )
86   Обновляет e[i] операцией -= с Other.e[i]
88 Возвращает *this
```

<a id="sym-1438995"></a>

## UE::Geometry::TAffine::operator -

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 91 · function

```
TAffine<T,Num> UE::Geometry::TAffine::operator -(const TAffine<T,Num> & Other) const
```

AST · строки 91–94

```
93 Возвращает TAffine< T, Num >(*this) -= Other
```

<a id="sym-1438996"></a>

## UE::Geometry::TAffine::GetMin

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 96 · function

```
T UE::Geometry::TAffine::GetMin() const
```

AST · строки 96–103

```
98 Объявляет — T Result = c - Affine::Abs(K);
99 Цикл — for( uint32 i = 0; i < Num; i++ )
100   Обновляет Result операцией -= с Affine::Abs( e[i] )
102 Возвращает Result
```

<a id="sym-1438997"></a>

## UE::Geometry::TAffine::GetMax

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 105 · function

```
T UE::Geometry::TAffine::GetMax() const
```

AST · строки 105–112

```
107 Объявляет — T Result = c + Affine::Abs(K);
108 Цикл — for( uint32 i = 0; i < Num; i++ )
109   Обновляет Result операцией += с Affine::Abs( e[i] )
111 Возвращает Result
```

<a id="sym-1438998"></a>

## UE::Geometry::TAffine::SizeSquared

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 118 · function

```
requires (UE::CFloatingPoint<typename Q::FReal> && std::is_member_function_pointer_v<decltype(& Q::SizeSquared) >)TAffine<typename Q::FReal,Num> UE::Geometry::TAffine::SizeSquared() const
```

AST · строки 118–137

```
120 Операция — using FReal = typename Q::FReal;
122 Объявляет — TAffine< FReal, Num > Result;
123 Записывает в Result.c значение c.SizeSquared()
124 Записывает в Result.K значение FReal(2.0) * Affine::Abs( c | K )
126 Объявляет — T Extent = K;
127 Цикл — for( uint32 i = 0; i < Num; i++ )
129   Обновляет Extent операцией += с Affine::Abs( e[i] )
130   Записывает в Result.e[i] значение FReal(2.0) * ( c | e[i] )
133 Обновляет Result.c операцией += с FReal(0.5) * Extent.SizeSquared()
134 Обновляет Result.K операцией += с FReal(0.5) * Extent.SizeSquared()
136 Возвращает Result
```

<a id="sym-1438999"></a>

## UE::Geometry::operator *

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 141 · function

```
TAffine<T,Num> UE::Geometry::operator *(const TAffine<T,Num> & A,const TAffine<U,Num> & B)
```

AST · строки 141–160

```
143 Объявляет — TAffine< T, Num > Result;
144 Записывает в Result.c значение A.c * B.c
145 Записывает в Result.K значение Affine::Abs( A.K * B.c ) + Affine::Abs( A.c * B.K )
149 Объявляет — T AK = A.K;
150 Объявляет — U BK = B.K;
151 Цикл — for( uint32 i = 0; i < Num; i++ )
153   Записывает в Result.e[i] значение A.e[i] * B.c + A.c * B.e[i]
154   Обновляет AK операцией += с Affine::Abs( A.e[i] )
155   Обновляет BK операцией += с Affine::Abs( B.e[i] )
157 Обновляет Result.K операцией += с AK * BK
159 Возвращает Result
```

<a id="sym-1439000"></a>

## UE::Geometry::operator |

Source/Runtime/GeometryCore/Public/Tessellation/Affine.h, строка 163 · function

```
TAffine<float,Num> UE::Geometry::operator |(const TAffine<T,Num> & A,const TAffine<T,Num> & B)
```

AST · строки 163–182

```
165 Объявляет — TAffine< float, Num > Result;
166 Записывает в Result.c значение A.c | B.c
167 Записывает в Result.K значение Affine::Abs( A.K | B.c ) + Affine::Abs( A.c | B.K )
171 Объявляет — T AK = A.K;
172 Объявляет — T BK = B.K;
173 Цикл — for( uint32 i = 0; i < Num; i++ )
175   Записывает в Result.e[i] значение ( A.e[i] | B.c ) + ( A.c | B.e[i] )
176   Обновляет AK операцией += с Affine::Abs( A.e[i] )
177   Обновляет BK операцией += с Affine::Abs( B.e[i] )
179 Обновляет Result.K операцией += с AK | BK
181 Возвращает Result
```

